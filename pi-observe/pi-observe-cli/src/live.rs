use crate::{atomic_write, journal::Store, report};
use anyhow::{bail, Result};
use serde_json::Value;
use std::io::{self, IsTerminal, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::path::Path;

const TABS: [&str; 7] = [
    "Runs",
    "Tools",
    "Context",
    "Skills",
    "Events",
    "Diagnostics",
    "Tasks",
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
    task: Option<(&'static str, String)>,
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
        2 => report::array(data, "context_snapshots")
            .iter()
            .rev()
            .map(|r| {
                format!(
                    "{}  {} est. tokens  opaque {}  truncated {}",
                    d(&r["snapshot"]["request_id"]),
                    d(&r["estimated_text_tokens"]),
                    d(&r["opaque_blocks"]),
                    d(&r["snapshot"]["truncated"])
                )
            })
            .collect(),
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

fn draw(terminal: &Terminal, view: &mut View, data: &Value) -> Result<()> {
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
        "j/k scroll · Space pause · Enter select task · a clear · e HTML · E JSON · q quit",
        width,
    )?;
    line(&mut output, &view.message, width)?;
    let rows = rows(view.tab, data);
    view.offset = view.offset.min(rows.len().saturating_sub(1));
    if rows.is_empty() {
        line(&mut output, "Waiting for telemetry in this scope", width)?;
    }
    for (i, row) in rows
        .iter()
        .enumerate()
        .skip(view.offset)
        .take(height.saturating_sub(8))
    {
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
        task: scope.cloned(),
        ..View::default()
    };
    store.ingest(root)?;
    let mut data = report::snapshot(store, view.task.as_ref())?;
    loop {
        draw(&terminal, &mut view, &data)?;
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
                    b'1'..=b'7' => {
                        view.tab = usize::from(*key - b'1');
                        view.offset = 0;
                    }
                    b'j' => view.offset = view.offset.saturating_add(1),
                    b'k' => view.offset = view.offset.saturating_sub(1),
                    b' ' => view.paused = !view.paused,
                    b'a' => {
                        view.task = None;
                        changed_scope = true;
                    }
                    b'\r' | b'\n' if view.tab == 6 => {
                        if let Some(task) = report::array(&data, "tasks")
                            .get(view.offset)
                            .and_then(|r| r["task_id"].as_str())
                        {
                            view.task = Some(("task", task.to_owned()));
                            view.tab = 0;
                            view.offset = 0;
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
                match report::snapshot(store, view.task.as_ref()) {
                    Ok(snapshot) => {
                        data = snapshot;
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
