mod render;

use crate::{
    atomic_write,
    journal::Store,
    report::{self, SessionSummary},
};
use anyhow::{bail, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::widgets::TableState;
use serde_json::Value;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_millis(500);
type Scope = (&'static str, String);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Context,
    Tools,
    Events,
    Skills,
    Diagnostics,
    Tasks,
}

impl Page {
    const ALL: [(Self, &'static str); 7] = [
        (Self::Overview, "Overview"),
        (Self::Context, "Context"),
        (Self::Tools, "Tools"),
        (Self::Events, "Events"),
        (Self::Skills, "Skills"),
        (Self::Diagnostics, "Diagnostics"),
        (Self::Tasks, "Tasks"),
    ];

    fn rows(self, data: &Value) -> usize {
        let key = match self {
            Self::Overview => "runs",
            Self::Context => "context_snapshots",
            Self::Events => "recent_events",
            Self::Skills => "skill_evidence",
            Self::Tasks => "tasks",
            Self::Tools => return data["tools"].as_object().map_or(0, |tools| tools.len()),
            Self::Diagnostics => {
                return report::array(&data["diagnostics"], "producers").len()
                    + report::array(&data["diagnostics"], "records").len();
            }
        };
        report::array(data, key).len()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Sessions,
    Detail,
}

struct View {
    focus: Focus,
    page: Page,
    session_table: TableState,
    detail_table: TableState,
    exposure_table: TableState,
    show_exposure: bool,
    scope: Option<Scope>,
    paused: bool,
    help: bool,
    message: String,
}

impl View {
    fn new(scope: Option<Scope>) -> Self {
        Self {
            focus: if scope.is_none() {
                Focus::Sessions
            } else {
                Focus::Detail
            },
            page: Page::Overview,
            session_table: TableState::default(),
            detail_table: TableState::default(),
            exposure_table: TableState::default(),
            show_exposure: false,
            scope,
            paused: false,
            help: false,
            message: String::new(),
        }
    }

    fn selected_session(&self, sessions: &[SessionSummary]) -> Option<usize> {
        let ("session", id) = self.scope.as_ref()? else {
            return None;
        };
        sessions.iter().position(|session| &session.id == id)
    }

    fn select_session(&mut self, index: usize, sessions: &[SessionSummary]) {
        self.session_table.select(Some(index));
        self.set_scope(Some(("session", sessions[index].id.clone())));
    }

    fn set_scope(&mut self, scope: Option<Scope>) {
        self.scope = scope;
        self.detail_table = TableState::default();
        self.exposure_table = TableState::default();
    }

    fn open_page(&mut self, page: Page) {
        self.focus = Focus::Detail;
        if self.page != page {
            self.page = page;
            self.detail_table = TableState::default();
        }
    }

    fn switch_session(&mut self, sessions: &[SessionSummary], forward: bool) {
        if sessions.is_empty() {
            return;
        }
        let index = match (self.selected_session(sessions), forward) {
            (Some(index), true) => (index + 1) % sessions.len(),
            (Some(0) | None, false) => sessions.len() - 1,
            (Some(index), false) => index - 1,
            (None, true) => 0,
        };
        self.select_session(index, sessions);
    }

    fn showing_exposure(&self) -> bool {
        self.page == Page::Context && self.show_exposure
    }

    fn sync_exposure(&mut self, data: &Value) {
        sync_table(
            &mut self.exposure_table,
            report::array(data, "tool_result_exposure").len(),
            None,
        );
    }

    fn move_cursor(&mut self, movement: KeyCode, data: &Value, sessions: &[SessionSummary]) {
        let (table, len) = match self.focus {
            Focus::Sessions => (&mut self.session_table, sessions.len()),
            Focus::Detail if self.showing_exposure() => (
                &mut self.exposure_table,
                report::array(data, "tool_result_exposure").len(),
            ),
            Focus::Detail => (&mut self.detail_table, self.page.rows(data)),
        };
        if len == 0 {
            return;
        }
        let current = table.selected().unwrap_or(0);
        let index = match movement {
            KeyCode::Up | KeyCode::Char('k') => current.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => current.saturating_add(1),
            KeyCode::PageUp => current.saturating_sub(10),
            KeyCode::PageDown => current.saturating_add(10),
            KeyCode::Home => 0,
            KeyCode::End => len - 1,
            _ => unreachable!(),
        };
        table.select(Some(index.min(len - 1)));
    }

    fn activate(&mut self, data: &Value, sessions: &[SessionSummary]) {
        if self.focus == Focus::Sessions {
            if let Some(index) = self
                .session_table
                .selected()
                .filter(|index| *index < sessions.len())
            {
                self.select_session(index, sessions);
                self.focus = Focus::Detail;
            }
        } else if self.page == Page::Tasks {
            if let Some(id) = self
                .detail_table
                .selected()
                .and_then(|index| report::array(data, "tasks").get(index))
                .and_then(|task| task["task_id"].as_str())
            {
                self.set_scope(Some(("task", id.to_owned())));
                self.open_page(Page::Overview);
            }
        }
    }

    fn refresh_selection(
        &mut self,
        data: &Value,
        updated: &Value,
        sessions: &[SessionSummary],
        discovered: &[SessionSummary],
        scope_changed: bool,
    ) {
        let highlighted_session = self
            .session_table
            .selected()
            .and_then(|index| sessions.get(index));
        let new_index = highlighted_session
            .and_then(|old| discovered.iter().position(|session| session.id == old.id))
            .or_else(|| self.selected_session(discovered));
        sync_table(&mut self.session_table, discovered.len(), new_index);

        let new_index = (self.page == Page::Context && !scope_changed)
            .then(|| selected_context(data, self.detail_table.selected()?))
            .flatten()
            .and_then(|old| {
                let id = old["snapshot"]["request_id"].as_str()?;
                report::array(updated, "context_snapshots")
                    .iter()
                    .rev()
                    .position(|snapshot| snapshot["snapshot"]["request_id"].as_str() == Some(id))
            });
        sync_table(&mut self.detail_table, self.page.rows(updated), new_index);
        self.sync_exposure(updated);
    }

    fn key(&mut self, key: KeyEvent, data: &Value, sessions: &[SessionSummary]) -> Action {
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if matches!(key.code, KeyCode::Char('q'))
            || (key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('c' | 'd')))
        {
            return Action::Quit;
        }
        if self.help {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                self.help = false;
            }
            return Action::Redraw;
        }
        match key.code {
            KeyCode::Char('?') => self.help = true,
            KeyCode::Char('8' | 's') | KeyCode::Esc => self.focus = Focus::Sessions,
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Sessions => Focus::Detail,
                    Focus::Detail => Focus::Sessions,
                };
            }
            KeyCode::Char('1') => self.open_page(Page::Overview),
            KeyCode::Char('2') => self.open_page(Page::Tools),
            KeyCode::Char('3') => self.open_page(Page::Context),
            KeyCode::Char('4') => self.open_page(Page::Skills),
            KeyCode::Char('5') => self.open_page(Page::Events),
            KeyCode::Char('6') => self.open_page(Page::Diagnostics),
            KeyCode::Char('7') => self.open_page(Page::Tasks),
            KeyCode::Char('n' | 'p') => {
                self.switch_session(sessions, key.code == KeyCode::Char('n'))
            }
            KeyCode::Up
            | KeyCode::Down
            | KeyCode::Char('j' | 'k')
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown => self.move_cursor(key.code, data, sessions),
            KeyCode::Enter => self.activate(data, sessions),
            KeyCode::Char('a') => self.set_scope(None),
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('x') if self.focus == Focus::Detail && self.page == Page::Context => {
                self.show_exposure = !self.show_exposure;
                self.sync_exposure(data);
            }
            KeyCode::Char('e') => return Action::Export("html"),
            KeyCode::Char('E') => return Action::Export("json"),
            _ => return Action::None,
        }
        Action::Redraw
    }
}

fn sync_table(table: &mut TableState, rows: usize, preferred: Option<usize>) {
    let index = preferred.or(table.selected()).unwrap_or(0);
    table.select(rows.checked_sub(1).map(|last| index.min(last)));
}

fn selected_context(data: &Value, index: usize) -> Option<&Value> {
    let snapshots = report::array(data, "context_snapshots");
    snapshots.get(snapshots.len().checked_sub(index + 1)?)
}

enum Action {
    None,
    Redraw,
    Export(&'static str),
    Quit,
}

fn export(data: &Value, format: &str) -> Result<String> {
    let filename = format!(
        "pi-observe-{}.{format}",
        data["as_of_unix_ms"].as_u64().unwrap_or(0)
    );
    let body = if format == "html" {
        report::html(data)
    } else {
        serde_json::to_string_pretty(data)? + "\n"
    };
    atomic_write(Path::new(&filename), body.as_bytes(), false)?;
    Ok(filename)
}

pub fn run(root: &Path, store: &mut Store, scope: Option<&Scope>) -> Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        bail!("live requires a terminal. Use tasks or report for scripted output");
    }
    let mut view = View::new(scope.cloned());
    store.ingest(root)?;
    let (mut data, mut sessions) = report::live_snapshot(store, view.scope.as_ref())?;
    let initial_session = view.selected_session(&sessions);
    sync_table(&mut view.session_table, sessions.len(), initial_session);
    sync_table(&mut view.detail_table, view.page.rows(&data), None);

    ratatui::run(|terminal| -> Result<()> {
        let mut next_refresh = Instant::now() + REFRESH;
        let mut redraw = true;
        loop {
            if redraw {
                terminal.draw(|frame| render::draw(frame, &mut view, &data, &sessions))?;
                redraw = false;
            }
            let prior_scope = view.scope.clone();
            let was_paused = view.paused;
            let action = if event::poll(next_refresh.saturating_duration_since(Instant::now()))? {
                match event::read()? {
                    Event::Key(key) => view.key(key, &data, &sessions),
                    Event::Resize(..) => Action::Redraw,
                    _ => Action::None,
                }
            } else {
                Action::None
            };
            match action {
                Action::Quit => return Ok(()),
                Action::Redraw => redraw = true,
                Action::Export(format) => {
                    view.message = if data["scope"]["kind"].as_str()
                        != view.scope.as_ref().map(|s| s.0)
                        || data["scope"]["id"].as_str() != view.scope.as_ref().map(|s| s.1.as_str())
                    {
                        String::from("Selected scope is still loading")
                    } else {
                        match export(&data, format) {
                            Ok(path) => format!("Exported {path}"),
                            Err(_) => String::from(
                                "Export failed. Check the output directory or use report.",
                            ),
                        }
                    };
                    redraw = true;
                }
                Action::None => {}
            }

            let scope_changed = view.scope != prior_scope;
            let tick = Instant::now() >= next_refresh;
            if tick {
                next_refresh = Instant::now() + REFRESH;
                if store.ingest(root).is_err() {
                    view.message = String::from("Ingestion unavailable. Retrying.");
                    redraw = true;
                    continue;
                }
            }
            if scope_changed || (!view.paused && (tick || was_paused)) {
                match report::live_snapshot(store, view.scope.as_ref()) {
                    Ok((snapshot, discovered)) => {
                        view.refresh_selection(
                            &data,
                            &snapshot,
                            &sessions,
                            &discovered,
                            scope_changed,
                        );
                        data = snapshot;
                        sessions = discovered;
                        if matches!(
                            view.message.as_str(),
                            "Snapshot unavailable. Retrying." | "Ingestion unavailable. Retrying."
                        ) {
                            view.message.clear();
                        }
                    }
                    Err(_) => view.message = String::from("Snapshot unavailable. Retrying."),
                }
                redraw = true;
            } else if redraw {
                sync_table(&mut view.detail_table, view.page.rows(&data), None);
            }
        }
    })
}
