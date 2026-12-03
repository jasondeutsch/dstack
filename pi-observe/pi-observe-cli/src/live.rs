use crate::{
    atomic_write,
    journal::Store,
    report::{self, SessionSummary},
};
use anyhow::{bail, Result};
use serde_json::Value;
use std::io::{self, IsTerminal, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::path::Path;

const TASKS_TAB: usize = 6;
const SESSIONS_TAB: usize = 7;
const TABS: [&str; 8] = [
    "Runs",
    "Tools",
    "Context",
    "Skills",
    "Events",
    "Diagnostics",
    "Tasks",
    "Sessions",
];

struct Terminal {
    fd: RawFd,
    saved: libc::termios,
}

impl Terminal {
    fn enter(fd: RawFd) -> Result<Self> {
        // SAFETY: termios is initialized by tcgetattr before it is read.
        let saved = unsafe {
            let mut buffer = std::mem::MaybeUninit::<libc::termios>::uninit();
            if libc::tcgetattr(fd, buffer.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error().into());
            }
            buffer.assume_init()
        };
        let mut input = saved;
        input.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        input.c_cc[libc::VMIN] = 0;
        input.c_cc[libc::VTIME] = 0;
        // SAFETY: fd is the tty and input is a valid local termios.
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &input) } != 0 {
            return Err(io::Error::last_os_error().into());
        }
        let terminal = Self { fd, saved };
        let mut output = io::stdout().lock();
        write!(output, "\x1b[?1049h\x1b[?25l")?;
        output.flush()?;
        Ok(terminal)
    }

    fn size(&self) -> (usize, usize) {
        let mut dimensions = libc::winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: dimensions has the layout required for TIOCGWINSZ.
        if unsafe { libc::ioctl(self.fd, libc::TIOCGWINSZ, &mut dimensions) } != 0
            || dimensions.ws_col == 0
            || dimensions.ws_row == 0
        {
            return (80, 24);
        }
        (dimensions.ws_col.into(), dimensions.ws_row.into())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // SAFETY: saved belongs to the same descriptor and lives through the call.
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.saved);
        }
        let mut output = io::stdout().lock();
        let _ = write!(output, "\x1b[?25h\x1b[?1049l");
        let _ = output.flush();
    }
}

#[derive(Default)]
struct View {
    tab: usize,
    offset: usize,
    paused: bool,
    message: String,
    scope: Option<(&'static str, String)>,
}

impl View {
    fn select_tab(&mut self, tab: usize, sessions: &[SessionSummary]) {
        self.tab = tab;
        self.offset = if tab == SESSIONS_TAB {
            self.session_index(sessions).unwrap_or(0)
        } else {
            0
        };
    }

    fn session_index(&self, sessions: &[SessionSummary]) -> Option<usize> {
        let ("session", id) = self.scope.as_ref()? else {
            return None;
        };
        sessions.iter().position(|session| &session.id == id)
    }

    fn switch_session(&mut self, sessions: &[SessionSummary], forward: bool) -> bool {
        if sessions.is_empty() {
            return false;
        }
        let index = match (self.session_index(sessions), forward) {
            (Some(current), true) => (current + 1) % sessions.len(),
            (Some(0) | None, false) => sessions.len() - 1,
            (Some(current), false) => current - 1,
            (None, true) => 0,
        };
        self.scope = Some(("session", sessions[index].id.clone()));
        self.offset = if self.tab == SESSIONS_TAB { index } else { 0 };
        true
    }
}

fn session_rows(view: &View, sessions: &[SessionSummary]) -> Vec<String> {
    let selected = view.session_index(sessions);
    sessions
        .iter()
        .enumerate()
        .map(|(index, session)| {
            let last_activity = session
                .last_activity
                .get(..16)
                .map(|minute| format!("{minute}Z"))
                .unwrap_or_else(|| String::from("unknown"));
            format!(
                "{} {:<7}  {}  {} runs  {}  {}",
                if Some(index) == selected { "*" } else { " " },
                session.status,
                session.id,
                session.runs,
                last_activity,
                session.model.as_deref().unwrap_or(""),
            )
        })
        .collect()
}

fn line(output: &mut impl Write, text: &str, width: usize) -> io::Result<()> {
    let text: String = text
        .chars()
        .filter(|c| !c.is_control())
        .take(width.saturating_sub(1))
        .collect();
    writeln!(output, "{text}")
}

fn rows(tab: usize, data: &Value) -> Vec<String> {
    let d = report::display;
    match tab {
        0 => report::array(data, "runs")
            .iter()
            .map(|r| {
                format!(
                    "{}  {}  {}  {}  parent {}",
                    d(&r["status"]),
                    d(&r["id"]),
                    d(&r["model"]),
                    d(&r["phase"]),
                    d(&r["parent_run_id"])
                )
            })
            .collect(),
        1 => data["tools"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(tool, r)| {
                format!(
                    "{tool}  calls {} errors {} p95 {} ms exposure {}",
                    d(&r["calls"]),
                    d(&r["errors"]),
                    d(&r["p95_ms"]),
                    d(&r["observed_exposure_tokens"])
                )
            })
            .collect(),
        2 => context_rows(data),
        3 => report::array(data, "skill_evidence")
            .iter()
            .rev()
            .map(|r| {
                format!(
                    "{}  {}  {}",
                    d(&r["type"]),
                    d(&r["payload"]["name"]),
                    d(&r["payload"]["evidence"])
                )
            })
            .collect(),
        4 => report::array(data, "recent_events")
            .iter()
            .map(|r| {
                format!(
                    "{}  {}  {}  {}",
                    d(&r["occurred_at"]),
                    d(&r["type"]),
                    d(&r["tool"]),
                    d(&r["status"])
                )
            })
            .collect(),
        5 => {
            let diag = &data["diagnostics"];
            let mut rows = vec![format!(
                "Producers {}  Sequence gaps {}  Dropped {}  Unresolved child sessions {}",
                d(&diag["producer_count"]),
                d(&diag["sequence_gaps"]),
                d(&diag["producer_reported_loss"]),
                d(&diag["unresolved_child_sessions"])
            )];
            rows.extend(report::array(diag, "producers").iter().map(|r| {
                let id = d(&r["producer_id"]);
                format!(
                    "{}  Pi {}  observer {}  last {}",
                    id,
                    d(&r["pi_version"]),
                    d(&r["producer_version"]),
                    d(&diag["last_event_at"][&id])
                )
            }));
            rows.extend(
                report::array(diag, "records")
                    .iter()
                    .map(|r| format!("{}  {}", d(&r["code"]), d(&r["producer_id"]))),
            );
            rows
        }
        _ => report::array(data, "tasks")
            .iter()
            .map(|r| {
                format!(
                    "{}  runs {}  active {}  incomplete {}",
                    d(&r["task_id"]),
                    d(&r["runs"]),
                    d(&r["active_runs"]),
                    d(&r["incomplete_runs"])
                )
            })
            .collect(),
    }
}

fn context_rows(data: &Value) -> Vec<String> {
    let mut rows = Vec::new();
    for context in report::array(data, "context_snapshots").iter().rev() {
        let request = report::display(&context["snapshot"]["request_id"]);
        let short: String = request.chars().take(12).collect();
        let diff = &context["tool_result_diff"];
        let status = if let Some(delta) = diff["estimated_tool_token_delta"].as_i64() {
            format!(
                "tool delta {delta:+} / retained {}",
                report::display(&diff["retained_count"])
            )
        } else {
            report::context_diff_status(diff).to_owned()
        };
        let compaction = diff["compactions_between"]
            .as_u64()
            .filter(|count| *count > 0)
            .map(|count| format!(" / compacted {count}"))
            .unwrap_or_default();
        rows.push(format!(
            "{short}  {} est. tokens  {status}{compaction}",
            report::display(&context["estimated_text_tokens"]),
        ));
        for change in report::array(diff, "changes") {
            let delta = change["estimated_token_delta"].as_i64().unwrap_or_default();
            rows.push(format!(
                "  {} {} {delta:+}  call {}",
                report::display(&change["kind"]),
                report::display(&change["tool"]),
                report::display(&change["tool_call_id"])
            ));
        }
    }
    let exposure = report::array(data, "tool_result_exposure");
    if !exposure.is_empty() {
        rows.push(String::from(
            "Tool result exposure across observed requests",
        ));
        rows.extend(exposure.iter().map(|result| {
            format!(
                "  {} {}  requests {}  est. tokens {}",
                report::display(&result["tool"]),
                report::display(&result["tool_call_id"]),
                report::display(&result["request_count"]),
                report::display(&result["estimated_exposure_tokens"])
            )
        }));
    }
    rows
}

fn draw(
    terminal: &Terminal,
    view: &mut View,
    data: &Value,
    sessions: &[SessionSummary],
) -> Result<()> {
    let (width, height) = terminal.size();
    let mut output = io::stdout().lock();
    write!(output, "\x1b[H\x1b[2J")?;
    line(
        &mut output,
        &format!(
            "PI OBSERVE  {}  {}",
            if view.paused { "PAUSED" } else { "LIVE" },
            if data["partial"] == true {
                "PARTIAL"
            } else {
                ""
            }
        ),
        width,
    )?;
    let summary = &data["summary"];
    let d = report::display;
    line(
        &mut output,
        &format!(
            "Runs {}  Turns {}  Usage {}/{}  Tools {}  Input {}",
            d(&summary["run_count"]),
            d(&summary["turn_count"]),
            d(&summary["requests_with_usage"]),
            d(&summary["logical_request_count"]),
            d(&summary["tool_call_count"]),
            d(&summary["input_tokens"])
        ),
        width,
    )?;
    let scope = &data["scope"];
    line(
        &mut output,
        &if scope.is_null() {
            "Scope  All telemetry".into()
        } else {
            format!("Scope  {} {}", d(&scope["kind"]), d(&scope["id"]))
        },
        width,
    )?;
    let tabs: Vec<_> = TABS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if view.tab == i {
                format!("[{}{name}]", i + 1)
            } else {
                format!("{}{name}", i + 1)
            }
        })
        .collect();
    line(&mut output, &tabs.join(" "), width)?;
    line(
        &mut output,
        "8/s sessions | j/k move | Enter select | n/p switch session | a all sessions",
        width,
    )?;
    line(&mut output, "Space pause | e HTML | E JSON | q quit", width)?;
    line(&mut output, &view.message, width)?;
    let rows = if view.tab == SESSIONS_TAB {
        session_rows(view, sessions)
    } else {
        rows(view.tab, data)
    };
    view.offset = view.offset.min(rows.len().saturating_sub(1));
    if rows.is_empty() {
        let empty = if view.tab == SESSIONS_TAB {
            "Waiting for Pi sessions in this journal root"
        } else {
            "Waiting for telemetry in this scope"
        };
        line(&mut output, empty, width)?;
    }
    let visible_rows = height.saturating_sub(9);
    let top = if view.tab == SESSIONS_TAB {
        view.offset.saturating_sub(visible_rows.saturating_sub(1))
    } else {
        view.offset
    };
    for (i, row) in rows.iter().enumerate().skip(top).take(visible_rows) {
        let prefix = if i == view.offset { "> " } else { "  " };
        line(&mut output, &format!("{prefix}{row}"), width)?;
    }
    output.flush()?;
    Ok(())
}

pub fn run(root: &Path, store: &mut Store, scope: Option<&(&'static str, String)>) -> Result<()> {
    let mut input = io::stdin().lock();
    if !input.is_terminal() || !io::stdout().is_terminal() {
        bail!("live requires a terminal. Use tasks or report for scripted output");
    }
    let terminal = Terminal::enter(input.as_raw_fd())?;
    let mut view = View {
        tab: if scope.is_none() { SESSIONS_TAB } else { 0 },
        scope: scope.cloned(),
        ..View::default()
    };
    store.ingest(root)?;
    let (mut data, mut sessions) = report::live_snapshot(store, view.scope.as_ref())?;
    loop {
        draw(&terminal, &mut view, &data, &sessions)?;
        let mut descriptor = libc::pollfd {
            fd: terminal.fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: descriptor points to one live pollfd for the duration of poll.
        let polled = unsafe { libc::poll(&mut descriptor, 1, 500) };
        if polled < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(io::Error::last_os_error().into());
        }
        if descriptor.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
            return Ok(());
        }
        let mut changed_scope = false;
        let mut export = [false; 2];
        if polled > 0 && descriptor.revents & libc::POLLIN != 0 {
            let mut keys = [0_u8; 64];
            let count = input.read(&mut keys)?;
            for key in &keys[..count] {
                match *key {
                    b'q' | 3 | 4 => return Ok(()),
                    b'1'..=b'8' => view.select_tab(usize::from(*key - b'1'), &sessions),
                    b's' => view.select_tab(SESSIONS_TAB, &sessions),
                    b'n' | b'p' => changed_scope |= view.switch_session(&sessions, *key == b'n'),
                    b'j' if view.tab == SESSIONS_TAB => {
                        view.offset = (view.offset + 1).min(sessions.len().saturating_sub(1));
                    }
                    b'j' => view.offset = view.offset.saturating_add(1),
                    b'k' => view.offset = view.offset.saturating_sub(1),
                    b' ' => view.paused = !view.paused,
                    b'a' => {
                        view.scope = None;
                        changed_scope = true;
                    }
                    b'\r' | b'\n' if view.tab == SESSIONS_TAB => {
                        if let Some(session) = sessions.get(view.offset) {
                            view.scope = Some(("session", session.id.clone()));
                            view.select_tab(0, &sessions);
                            changed_scope = true;
                        }
                    }
                    b'\r' | b'\n' if view.tab == TASKS_TAB => {
                        if let Some(task) = report::array(&data, "tasks")
                            .get(view.offset)
                            .and_then(|r| r["task_id"].as_str())
                        {
                            view.scope = Some(("task", task.to_owned()));
                            view.select_tab(0, &sessions);
                            changed_scope = true;
                        }
                    }
                    b'e' => export[0] = true,
                    b'E' => export[1] = true,
                    _ => {}
                }
            }
        }
        let mut refreshed = false;
        match store.ingest(root) {
            Ok(()) if !view.paused || changed_scope => {
                match report::live_snapshot(store, view.scope.as_ref()) {
                    Ok((snapshot, discovered)) => {
                        if view.tab == SESSIONS_TAB {
                            if let Some(highlighted) = sessions.get(view.offset) {
                                if let Some(index) = discovered
                                    .iter()
                                    .position(|session| session.id == highlighted.id)
                                {
                                    view.offset = index;
                                }
                            }
                        }
                        data = snapshot;
                        sessions = discovered;
                        refreshed = true;
                    }
                    Err(_) => view.message = "Snapshot unavailable. Retrying.".into(),
                }
            }
            Ok(()) => {}
            Err(_) => view.message = "Ingestion unavailable. Retrying.".into(),
        }
        if !changed_scope || refreshed {
            for (enabled, format) in export.into_iter().zip(["html", "json"]) {
                if !enabled {
                    continue;
                }
                let filename = format!(
                    "pi-observe-{}.{format}",
                    data["as_of_unix_ms"].as_u64().unwrap_or(0)
                );
                let body = if format == "html" {
                    report::html(&data)
                } else {
                    serde_json::to_string_pretty(&data)? + "\n"
                };
                view.message = match atomic_write(Path::new(&filename), body.as_bytes(), false) {
                    Ok(()) => format!("Exported {filename}"),
                    Err(_) => {
                        "Export failed. Check write permissions or use report with an output path."
                            .into()
                    }
                };
            }
        }
    }
}
