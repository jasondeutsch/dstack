mod render;
mod transcript;

use crate::{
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
use transcript::Inspection;

const REFRESH: Duration = Duration::from_millis(500);
type Scope = (&'static str, String);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Context,
    Tools,
}

impl Page {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Overview, "Overview"),
        (Self::Context, "Context"),
        (Self::Tools, "Tools"),
    ];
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
    failed_tools_only: bool,
    inspection: Option<Inspection>,
    scope: Option<Scope>,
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
            failed_tools_only: false,
            inspection: None,
            scope,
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

    fn tool_calls<'a>(&self, data: &'a Value) -> impl Iterator<Item = &'a Value> + use<'a> {
        let failed_only = self.failed_tools_only;
        report::array(data, "tool_calls")
            .iter()
            .rev()
            .filter(move |call| !failed_only || tool_failed(call))
    }

    fn detail_rows(&self, data: &Value) -> usize {
        match self.page {
            Page::Overview => report::array(data, "runs").len(),
            Page::Context => report::array(data, "context_snapshots").len(),
            Page::Tools => self.tool_calls(data).count(),
        }
    }

    fn move_cursor(&mut self, movement: KeyCode, data: &Value, sessions: &[SessionSummary]) {
        let detail_len = self.detail_rows(data);
        let (table, len) = match self.focus {
            Focus::Sessions => (&mut self.session_table, sessions.len()),
            Focus::Detail => (&mut self.detail_table, detail_len),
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
        } else if self.page == Page::Tools {
            if let Some(call) = self
                .detail_table
                .selected()
                .and_then(|index| self.tool_calls(data).nth(index))
            {
                self.inspection = Some(Inspection::tool(call));
            }
        } else if self.page == Page::Context {
            let request_id = self
                .detail_table
                .selected()
                .and_then(|index| selected_context(data, index))
                .and_then(|snapshot| snapshot["snapshot"]["request_id"].as_str());
            if let Some(request) = request_id.and_then(|id| {
                report::array(data, "requests")
                    .iter()
                    .find(|request| request["request"]["request_id"].as_str() == Some(id))
            }) {
                self.inspection = Some(Inspection::request(request));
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

        let new_index = self
            .detail_table
            .selected()
            .filter(|_| !scope_changed)
            .and_then(|index| match self.page {
                Page::Context => {
                    let id = selected_context(data, index)?["snapshot"]["request_id"].as_str()?;
                    report::array(updated, "context_snapshots")
                        .iter()
                        .rev()
                        .position(|snapshot| {
                            snapshot["snapshot"]["request_id"].as_str() == Some(id)
                        })
                }
                Page::Tools => {
                    let old = self.tool_calls(data).nth(index)?;
                    self.tool_calls(updated).position(|call| {
                        call["run_id"] == old["run_id"] && call["call_id"] == old["call_id"]
                    })
                }
                _ => None,
            });
        let rows = self.detail_rows(updated);
        sync_table(&mut self.detail_table, rows, new_index);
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
        if let Some(view) = &mut self.inspection {
            match key.code {
                KeyCode::Esc => self.inspection = None,
                KeyCode::Tab | KeyCode::Right => {
                    view.select((view.selected + 1) % view.sections.len())
                }
                KeyCode::BackTab | KeyCode::Left => {
                    view.select((view.selected + view.sections.len() - 1) % view.sections.len())
                }
                KeyCode::Down | KeyCode::Char('j') => view.scroll = view.scroll.saturating_add(1),
                KeyCode::Up | KeyCode::Char('k') => view.scroll = view.scroll.saturating_sub(1),
                KeyCode::PageDown => view.scroll = view.scroll.saturating_add(10),
                KeyCode::PageUp => view.scroll = view.scroll.saturating_sub(10),
                KeyCode::Home => view.scroll = 0,
                _ => {}
            }
            return Action::Redraw;
        }
        match key.code {
            KeyCode::Char('s') | KeyCode::Esc => self.focus = Focus::Sessions,
            KeyCode::Char('i') => {
                let index = if self.focus == Focus::Sessions {
                    self.session_table.selected()
                } else {
                    self.selected_session(sessions)
                };
                if let Some(session) = index.and_then(|index| sessions.get(index)) {
                    self.inspection = Some(Inspection::session(&session.id));
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Sessions => Focus::Detail,
                    Focus::Detail => Focus::Sessions,
                };
            }
            KeyCode::Char(number @ '1'..='3') => {
                self.open_page(Page::ALL[(number as usize) - ('1' as usize)].0);
            }
            KeyCode::Left | KeyCode::Right if self.focus == Focus::Detail => {
                let current = Page::ALL
                    .iter()
                    .position(|(page, _)| *page == self.page)
                    .unwrap_or(0);
                let step = if key.code == KeyCode::Right {
                    1
                } else {
                    Page::ALL.len() - 1
                };
                self.open_page(Page::ALL[(current + step) % Page::ALL.len()].0);
            }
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
            KeyCode::Char('f') => {
                self.failed_tools_only = self.page != Page::Tools || !self.failed_tools_only;
                self.open_page(Page::Tools);
                self.detail_table = TableState::default();
            }
            _ => return Action::None,
        }
        Action::Redraw
    }
}

fn tool_failed(call: &Value) -> bool {
    matches!(call["status"].as_str(), Some("error" | "not_executed"))
        || call["finished"]["domain_outcome"] == "failure"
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
    Quit,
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
    let initial_rows = view.detail_rows(&data);
    sync_table(&mut view.detail_table, initial_rows, None);

    ratatui::run(|terminal| -> Result<()> {
        let mut next_refresh = Instant::now() + REFRESH;
        let mut redraw = true;
        loop {
            if redraw {
                terminal.draw(|frame| render::draw(frame, &mut view, &data, &sessions))?;
                redraw = false;
            }
            let prior_scope = view.scope.clone();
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
            if scope_changed || tick {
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
                let rows = view.detail_rows(&data);
                sync_table(&mut view.detail_table, rows, None);
            }
        }
    })
}
