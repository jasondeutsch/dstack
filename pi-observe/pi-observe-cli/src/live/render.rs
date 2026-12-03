use super::{selected_context, Focus, Page, View};
use crate::report::{array, context_diff_status, display, SessionSummary};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, Paragraph, Row, Sparkline, Table, TableState, Tabs, Wrap,
};
use ratatui::Frame;
use serde_json::Value;

const ACCENT: Color = Color::Cyan;
const WIDE_WIDTH: u16 = 104;

fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

fn muted() -> Style {
    Style::default().add_modifier(Modifier::DIM)
}

fn status_style(status: &str) -> Style {
    match status {
        "running" | "active" | "added" => Style::default().fg(ACCENT),
        "error" | "failed" | "removed" => Style::default().fg(Color::Red),
        "stale" | "incomplete" | "changed" => Style::default().fg(Color::Yellow),
        _ => Style::default(),
    }
}

fn short_id(id: &str) -> String {
    let suffix: String = id.chars().rev().take(8).collect();
    suffix.chars().rev().collect()
}

fn seen_at(value: &str) -> String {
    match (value.get(5..10), value.get(11..16)) {
        (Some(date), Some(time)) => format!("{date} {time}"),
        _ => String::from("unknown"),
    }
}

fn cell(value: &Value) -> Cell<'static> {
    Cell::from(display(value))
}

fn signed(value: &Value) -> String {
    value
        .as_i64()
        .map_or_else(|| String::from("—"), |n| format!("{n:+}"))
}

fn table<'a>(
    rows: impl IntoIterator<Item = Row<'a>>,
    widths: impl IntoIterator<Item = Constraint>,
    header: impl IntoIterator<Item = &'static str>,
) -> Table<'a> {
    Table::new(rows, widths)
        .header(Row::new(header).style(muted().add_modifier(Modifier::BOLD)))
        .column_spacing(1)
        .highlight_symbol("› ")
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD))
}

fn empty(frame: &mut Frame, area: Rect, message: &'static str) {
    let widget = Paragraph::new(Line::styled(message, muted())).wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

pub(super) fn draw(frame: &mut Frame, view: &mut View, data: &Value, sessions: &[SessionSummary]) {
    let area = frame.area();
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(area);
    draw_header(frame, header, view, data, sessions);

    if area.width >= WIDE_WIDTH {
        let [sidebar, main] = Layout::horizontal([Constraint::Length(35), Constraint::Fill(1)])
            .spacing(1)
            .areas(body);
        draw_sessions(frame, sidebar, view, sessions);
        draw_detail(frame, main, view, data);
    } else if view.focus == Focus::Sessions {
        draw_sessions(frame, body, view, sessions);
    } else {
        draw_detail(frame, body, view, data);
    }

    let keys = match view.focus {
        Focus::Sessions => "↑↓ Move   Enter Open   Tab Focus   n/p Switch   a All   ? Help",
        Focus::Detail => "↑↓ Move   Tab Focus   s Sessions   n/p Switch   e/E Export   ? Help",
    };
    let footer_widget = Paragraph::new(vec![
        Line::styled(keys, muted()),
        Line::from(view.message.as_str()),
    ]);
    frame.render_widget(footer_widget, footer);
    if view.help {
        draw_help(frame, area);
    }
}

fn draw_header(
    frame: &mut Frame,
    area: Rect,
    view: &View,
    data: &Value,
    sessions: &[SessionSummary],
) {
    let running = sessions.iter().filter(|s| s.status == "running").count();
    let session_label = if sessions.len() == 1 {
        "session"
    } else {
        "sessions"
    };
    let [title, state] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(34)]).areas(area);
    frame.render_widget(Paragraph::new(Line::styled(" PI OBSERVE", bold())), title);
    let label = if view.paused { "PAUSED" } else { "LIVE" };
    let partial = if data["partial"] == true {
        "  PARTIAL"
    } else {
        ""
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(label, bold().fg(ACCENT)),
                Span::styled(partial, bold().fg(Color::Yellow)),
            ]),
            Line::styled(
                format!("{running} running / {} {session_label}", sessions.len()),
                muted(),
            ),
        ])
        .alignment(Alignment::Right),
        state,
    );

    let scope = &data["scope"];
    let caption = match scope["kind"].as_str() {
        Some(kind) => {
            let label = match kind {
                "session" => "Session",
                "run" => "Run",
                "workspace" => "Workspace",
                "task" => "Task",
                _ => "Scope",
            };
            format!(" {label} {}", display(&scope["id"]))
        }
        None => String::from(" All sessions"),
    };
    if title.height > 1 {
        frame.render_widget(
            Paragraph::new(Line::styled(caption, muted())),
            Rect::new(title.x, title.y + 1, title.width, 1),
        );
    }
}

fn draw_sessions(frame: &mut Frame, area: Rect, view: &mut View, sessions: &[SessionSummary]) {
    let focused = view.focus == Focus::Sessions;
    let pane = Block::bordered()
        .title(Line::styled(
            format!(" Sessions ({}) ", sessions.len()),
            bold(),
        ))
        .border_style(if focused {
            Style::default().fg(ACCENT)
        } else {
            muted()
        });
    let inside = pane.inner(area);
    frame.render_widget(pane, area);
    if sessions.is_empty() {
        empty(
            frame,
            inside,
            "Waiting for Pi sessions in this journal root",
        );
        return;
    }

    let selected = view.selected_session(sessions);
    let full = inside.width >= 60;
    let rows = sessions.iter().enumerate().map(|(index, session)| {
        let id = if full {
            session.id.clone()
        } else {
            short_id(&session.id)
        };
        let id = if selected == Some(index) {
            format!("*{id}")
        } else {
            format!(" {id}")
        };
        let mut values = vec![
            Cell::from(id),
            Cell::from(session.status).style(status_style(session.status)),
        ];
        if full {
            values.push(Cell::from(session.runs.to_string()));
        }
        values.push(Cell::from(seen_at(&session.last_activity)).style(muted()));
        if full {
            values.push(Cell::from(session.model.as_deref().unwrap_or("—")));
        }
        Row::new(values)
    });
    let widths = if full {
        vec![
            Constraint::Fill(3),
            Constraint::Length(8),
            Constraint::Length(5),
            Constraint::Length(11),
            Constraint::Fill(1),
        ]
    } else {
        vec![
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Fill(1),
        ]
    };
    let labels = if full {
        vec!["Session", "Status", "Runs", "Seen UTC", "Model"]
    } else {
        vec!["Session", "Status", "Seen UTC"]
    };
    frame.render_stateful_widget(table(rows, widths, labels), inside, &mut view.session_table);
}

fn draw_detail(frame: &mut Frame, area: Rect, view: &mut View, data: &Value) {
    let area = area.inner(Margin {
        horizontal: 1,
        vertical: 0,
    });
    let [navigation, content] =
        Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(area);
    let labels = Page::ALL.map(|(_, label)| label);
    let selected = Page::ALL
        .iter()
        .position(|(page, _)| *page == view.page)
        .unwrap_or(0);
    let highlight = if view.focus == Focus::Detail {
        bold().fg(ACCENT)
    } else {
        bold()
    };
    let tabs = Tabs::new(labels)
        .select(selected)
        .padding("", "")
        .divider("  ")
        .highlight_style(highlight.add_modifier(Modifier::UNDERLINED));
    frame.render_widget(tabs, navigation);
    match view.page {
        Page::Overview => draw_overview(frame, content, &mut view.detail_table, data),
        Page::Context if view.showing_exposure() => {
            draw_exposure(frame, content, &mut view.exposure_table, data);
        }
        Page::Context => draw_context(frame, content, &mut view.detail_table, data),
        Page::Diagnostics => draw_diagnostics(frame, content, &mut view.detail_table, data),
        page => draw_table_page(frame, content, &mut view.detail_table, data, page),
    }
}

fn draw_overview(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let [metrics, body] = Layout::vertical([
        Constraint::Length(if area.width >= 56 { 3 } else { 5 }),
        Constraint::Fill(1),
    ])
    .areas(area);
    let summary = &data["summary"];
    let metric = |label, value: String| {
        Line::from(vec![
            Span::styled(label, muted()),
            Span::styled(value, bold()),
        ])
    };
    let columns = metric_columns(metrics);
    for (index, lines) in [
        [
            metric("Runs ", display(&summary["run_count"])),
            metric("Turns ", display(&summary["turn_count"])),
        ],
        [
            metric("Requests ", display(&summary["logical_request_count"])),
            metric(
                "Usage ",
                format!(
                    "{}/{}",
                    display(&summary["requests_with_usage"]),
                    display(&summary["logical_request_count"])
                ),
            ),
        ],
        [
            metric("Tool calls ", display(&summary["tool_call_count"])),
            metric("Tool errors ", display(&summary["tool_errors"])),
        ],
        [
            metric("Input tokens ", display(&summary["input_tokens"])),
            metric(
                "Peak context ",
                display(&summary["estimated_context_peak_tokens"]),
            ),
        ],
    ]
    .into_iter()
    .enumerate()
    {
        frame.render_widget(Paragraph::new(Vec::from(lines)), columns[index]);
    }

    let runs = array(data, "runs");
    if runs.is_empty() {
        empty(
            frame,
            body,
            "No runs in this scope yet. Select a session to inspect its activity.",
        );
        return;
    }
    let rows = runs.iter().map(|r| {
        let status = r["status"].as_str().unwrap_or("unknown");
        Row::new(vec![
            Cell::from(r["id"].as_str().map_or_else(|| String::from("—"), short_id)),
            Cell::from(status).style(status_style(status)),
            cell(&r["model"]),
            cell(&r["phase"]),
            Cell::from(
                r["parent_run_id"]
                    .as_str()
                    .map_or_else(|| String::from("—"), short_id),
            ),
        ])
    });
    frame.render_stateful_widget(
        table(
            rows,
            [
                Constraint::Length(9),
                Constraint::Length(10),
                Constraint::Fill(2),
                Constraint::Fill(1),
                Constraint::Length(8),
            ],
            ["Run", "Status", "Model", "Phase", "Parent"],
        ),
        body,
        state,
    );
}

fn metric_columns(area: Rect) -> [Rect; 4] {
    if area.width >= 56 {
        Layout::horizontal([Constraint::Fill(1); 4]).areas(area)
    } else {
        let [top, bottom] =
            Layout::vertical([Constraint::Length(2), Constraint::Length(2)]).areas(area);
        let [a, b] = Layout::horizontal([Constraint::Fill(1); 2]).areas(top);
        let [c, d] = Layout::horizontal([Constraint::Fill(1); 2]).areas(bottom);
        [a, b, c, d]
    }
}

fn draw_context(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let snapshots = array(data, "context_snapshots");
    if snapshots.is_empty() {
        empty(frame, area, "No context snapshots in this scope yet");
        return;
    }
    let [trend, history, inspector] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length((area.height / 3).clamp(4, 9)),
    ])
    .areas(area);
    let [trend_label, trend_plot, trend_hint] =
        Layout::vertical([Constraint::Length(1); 3]).areas(trend);
    frame.render_widget(
        Paragraph::new(Line::styled("x  Tool result exposure", muted())),
        trend_hint,
    );
    let samples: Vec<_> = snapshots
        .iter()
        .rev()
        .take(trend_plot.width.into())
        .rev()
        .filter_map(|snapshot| snapshot["estimated_text_tokens"].as_u64())
        .collect();
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Recent context ", bold()),
            Span::styled(
                format!(
                    "{} estimated tokens in latest request",
                    display(&snapshots[snapshots.len() - 1]["estimated_text_tokens"])
                ),
                muted(),
            ),
        ])),
        trend_label,
    );
    frame.render_widget(
        Sparkline::default()
            .data(&samples)
            .style(Style::default().fg(ACCENT)),
        trend_plot,
    );

    let rows = snapshots.iter().rev().map(|snapshot| {
        let diff = &snapshot["tool_result_diff"];
        let marker = match diff["compactions_between"].as_u64() {
            Some(count) if count > 0 => {
                format!("{count} compaction{}", if count == 1 { "" } else { "s" })
            }
            _ => context_diff_status(diff).to_owned(),
        };
        Row::new(vec![
            Cell::from(
                snapshot["snapshot"]["request_id"]
                    .as_str()
                    .map_or_else(|| String::from("—"), short_id),
            ),
            cell(&snapshot["estimated_text_tokens"]),
            Cell::from(signed(&diff["estimated_tool_token_delta"])),
            Cell::from(marker),
        ])
    });
    frame.render_stateful_widget(
        table(
            rows,
            [
                Constraint::Length(10),
                Constraint::Length(12),
                Constraint::Length(11),
                Constraint::Fill(1),
            ],
            ["Request", "Est. tokens", "Tool delta", "Comparison"],
        ),
        history,
        state,
    );
    if let Some(snapshot) = state
        .selected()
        .and_then(|index| selected_context(data, index))
    {
        draw_request(frame, inspector, snapshot);
    }
}

fn draw_request(frame: &mut Frame, area: Rect, snapshot: &Value) {
    let block = Block::new().borders(Borders::TOP).border_style(muted());
    let inside = block.inner(area);
    frame.render_widget(block, area);
    let diff = &snapshot["tool_result_diff"];
    let mut lines = vec![
        Line::styled(
            format!("Request {}", display(&snapshot["snapshot"]["request_id"])),
            bold(),
        ),
        Line::from(format!(
            "{} estimated tokens  ·  {}  ·  retained {}",
            display(&snapshot["estimated_text_tokens"]),
            context_diff_status(diff),
            display(&diff["retained_count"]),
        )),
    ];
    if snapshot["snapshot"]["truncated"] == true
        || snapshot["opaque_blocks"].as_u64().unwrap_or(0) > 0
    {
        lines.push(Line::styled(
            "Context estimate is partial",
            Style::default().fg(Color::Yellow),
        ));
    }
    if let Some(count) = diff["compactions_between"].as_u64().filter(|n| *n > 0) {
        lines.push(Line::styled(
            format!("Compaction since previous request ({count})"),
            muted(),
        ));
    }
    let changes = array(diff, "changes");
    let space = usize::from(inside.height).saturating_sub(lines.len());
    let limit = if changes.len() > space {
        space.saturating_sub(1)
    } else {
        space
    };
    for change in changes.iter().take(limit) {
        let kind = change["kind"].as_str().unwrap_or("unknown");
        lines.push(Line::from(vec![
            Span::styled(format!("{kind:<7} "), status_style(kind)),
            Span::raw(format!(
                "{}  {} tokens  call {}",
                display(&change["tool"]),
                signed(&change["estimated_token_delta"]),
                display(&change["tool_call_id"])
            )),
        ]));
    }
    if changes.len() > limit && space > 0 {
        lines.push(Line::styled(
            format!("{} more changes in export", changes.len() - limit),
            muted(),
        ));
    } else if changes.is_empty() && diff["status"] == "compared" {
        lines.push(Line::styled("No observed tool result changes", muted()));
    }
    frame.render_widget(Paragraph::new(lines), inside);
}

fn draw_table_page(
    frame: &mut Frame,
    area: Rect,
    state: &mut TableState,
    data: &Value,
    page: Page,
) {
    if page.rows(data) == 0 {
        empty(
            frame,
            area,
            "No telemetry for this view in the selected scope",
        );
        return;
    }
    let widget = match page {
        Page::Tools => table(
            data["tools"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(name, tool)| {
                    Row::new(vec![
                        Cell::from(name.as_str()),
                        cell(&tool["calls"]),
                        cell(&tool["errors"]),
                        cell(&tool["p95_ms"]),
                        cell(&tool["observed_exposure_tokens"]),
                    ])
                }),
            [
                Constraint::Fill(2),
                Constraint::Length(6),
                Constraint::Length(7),
                Constraint::Length(9),
                Constraint::Fill(1),
            ],
            ["Tool", "Calls", "Errors", "p95 ms", "Exposure tokens"],
        ),
        Page::Events => table(
            array(data, "recent_events").iter().map(|r| {
                Row::new(vec![
                    Cell::from(seen_at(r["occurred_at"].as_str().unwrap_or_default())),
                    cell(&r["type"]),
                    cell(&r["tool"]),
                    cell(&r["status"]),
                ])
            }),
            [
                Constraint::Length(11),
                Constraint::Fill(2),
                Constraint::Fill(1),
                Constraint::Length(12),
            ],
            ["Time UTC", "Event", "Tool", "Status"],
        ),
        Page::Skills => table(
            array(data, "skill_evidence").iter().rev().map(|r| {
                Row::new(vec![
                    cell(&r["payload"]["name"]),
                    cell(&r["type"]),
                    cell(&r["payload"]["evidence"]),
                ])
            }),
            [
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ],
            ["Skill", "Event", "Evidence"],
        ),
        Page::Tasks => table(
            array(data, "tasks").iter().map(|r| {
                Row::new(vec![
                    cell(&r["task_id"]),
                    cell(&r["runs"]),
                    cell(&r["active_runs"]),
                    cell(&r["incomplete_runs"]),
                ])
            }),
            [
                Constraint::Fill(1),
                Constraint::Length(8),
                Constraint::Length(8),
                Constraint::Length(12),
            ],
            ["Task", "Runs", "Active", "Incomplete"],
        ),
        Page::Overview | Page::Context | Page::Diagnostics => unreachable!(),
    };
    frame.render_stateful_widget(widget, area, state);
}

fn draw_exposure(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let [header, body] = Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled("Tool result exposure", bold()),
            Line::styled("x  Request history", muted()),
        ]),
        header,
    );
    let exposure = array(data, "tool_result_exposure");
    if exposure.is_empty() {
        empty(frame, body, "No tool result exposure in this scope yet");
        return;
    }
    let rows = exposure.iter().map(|result| {
        Row::new(vec![
            cell(&result["tool"]),
            cell(&result["tool_call_id"]),
            cell(&result["request_count"]),
            cell(&result["estimated_exposure_tokens"]),
        ])
    });
    frame.render_stateful_widget(
        table(
            rows,
            [
                Constraint::Fill(1),
                Constraint::Fill(2),
                Constraint::Length(10),
                Constraint::Length(18),
            ],
            ["Tool", "Call", "Requests", "Estimated tokens"],
        ),
        body,
        state,
    );
}

fn draw_diagnostics(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let [summary, body] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
    let diag = &data["diagnostics"];
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(
                format!(
                    "Producers {}  ·  Sequence gaps {}",
                    display(&diag["producer_count"]),
                    display(&diag["sequence_gaps"])
                ),
                muted(),
            ),
            Line::styled(
                format!(
                    "Dropped {}  ·  Unresolved child sessions {}",
                    display(&diag["producer_reported_loss"]),
                    display(&diag["unresolved_child_sessions"])
                ),
                muted(),
            ),
        ]),
        summary,
    );
    if Page::Diagnostics.rows(data) == 0 {
        empty(frame, body, "No producers in this journal root yet");
        return;
    }
    let producers = array(diag, "producers").iter().map(|r| {
        let id = r["producer_id"].as_str().unwrap_or_default();
        Row::new(vec![
            Cell::from(short_id(id)),
            Cell::from("Producer"),
            Cell::from(format!(
                "Pi {}  observer {}",
                display(&r["pi_version"]),
                display(&r["producer_version"])
            )),
            Cell::from(seen_at(
                diag["last_event_at"][id].as_str().unwrap_or_default(),
            )),
        ])
    });
    let issues = array(diag, "records").iter().map(|r| {
        Row::new(vec![
            Cell::from(short_id(r["producer_id"].as_str().unwrap_or_default())),
            Cell::from("Journal"),
            cell(&r["code"]),
            cell(&r["segment"]),
        ])
    });
    frame.render_stateful_widget(
        table(
            producers.chain(issues),
            [
                Constraint::Length(9),
                Constraint::Length(9),
                Constraint::Fill(1),
                Constraint::Length(16),
            ],
            ["Producer", "Source", "Diagnostic", "Seen UTC / file"],
        ),
        body,
        state,
    );
}

fn draw_help(frame: &mut Frame, area: Rect) {
    let [_, center, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(area.width.min(66)),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, modal, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(area.height.min(15)),
        Constraint::Fill(1),
    ])
    .areas(center);
    frame.render_widget(Clear, modal);
    let help = Paragraph::new(vec![
        Line::from("↑↓ or j/k    Move the highlight"),
        Line::from("PgUp/PgDn    Move ten rows"),
        Line::from("Enter        Open the highlighted session or task"),
        Line::from("Tab         Switch focus between sessions and details"),
        Line::from("s / Esc      Focus the session browser"),
        Line::from("n/p          Next / previous session"),
        Line::from("a            Show all sessions"),
        Line::from("1–7          Overview, Tools, Context, Skills, Events,"),
        Line::from("             Diagnostics, Tasks"),
        Line::from("x            Tool result exposure in Context"),
        Line::from("Space        Pause the displayed snapshot"),
        Line::from("e / E        Export HTML / JSON   ·   q Quit"),
    ])
    .block(Block::bordered().title(Line::styled(" Keyboard shortcuts · Esc closes ", bold())))
    .wrap(Wrap { trim: false });
    frame.render_widget(help, modal);
}
