use super::{selected_context, transcript::Inspection, Focus, Page, View};
use crate::report::{array, context_diff_status, display, SessionSummary};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, Cell, Clear, HighlightSpacing, Paragraph, Row, Sparkline, Table,
    TableState, Wrap,
};
use ratatui::Frame;
use serde_json::Value;

const ACCENT: Color = Color::Rgb(108, 217, 224);
const BACKGROUND: Color = Color::Rgb(17, 24, 34);
const PANEL: Color = Color::Rgb(23, 33, 46);
const SELECTED: Color = Color::Rgb(38, 65, 79);
const TEXT: Color = Color::Rgb(226, 235, 244);
const SECONDARY: Color = Color::Rgb(157, 174, 192);
const BORDER: Color = Color::Rgb(63, 82, 103);
const WIDE_WIDTH: u16 = 104;

fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

fn muted() -> Style {
    Style::default().fg(SECONDARY)
}

fn status_style(status: &str) -> Style {
    match status {
        "running" | "active" | "added" => Style::default().fg(ACCENT),
        "error" | "failed" | "removed" => Style::default().fg(Color::LightRed),
        "stale" | "incomplete" | "changed" => Style::default().fg(Color::LightYellow),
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
        .header(Row::new(header).style(muted().bg(PANEL).add_modifier(Modifier::BOLD)))
        .column_spacing(1)
        .highlight_spacing(HighlightSpacing::Always)
        .highlight_symbol("› ")
        .row_highlight_style(bold().bg(SELECTED))
}

fn empty(frame: &mut Frame, area: Rect, message: &'static str) {
    let widget = Paragraph::new(Line::styled(message, muted())).wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

pub(super) fn draw(frame: &mut Frame, view: &mut View, data: &Value, sessions: &[SessionSummary]) {
    let area = frame.area();
    frame.render_widget(
        Block::new().style(Style::default().fg(TEXT).bg(BACKGROUND)),
        area,
    );
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(area);
    draw_header(frame, header, view, data, sessions);

    if area.width >= WIDE_WIDTH {
        let [sidebar, main] = Layout::horizontal([Constraint::Length(37), Constraint::Fill(1)])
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
        Focus::Sessions => "↑↓ Move   Enter Open   i Location   Tab Focus   n/p Switch   ? Help",
        Focus::Detail if matches!(view.page, Page::Tools | Page::Context) => {
            "↑↓ Move   Enter Inspect   Tab Focus   s Sessions   e/E Export   ? Help"
        }
        Focus::Detail => "↑↓ Move   Tab Focus   s Sessions   f Failures   e/E Export   ? Help",
    };
    let footer_widget = Paragraph::new(vec![
        Line::styled(keys, muted()),
        Line::from(view.message.as_str()),
    ]);
    frame.render_widget(footer_widget, footer);
    if view.help {
        draw_help(frame, area);
    }
    if let Some(inspection) = &mut view.inspection {
        draw_inspection(frame, area, inspection);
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
    frame.render_widget(Block::new().style(Style::default().bg(PANEL)), area);
    let session_label = if sessions.len() == 1 {
        "session"
    } else {
        "sessions"
    };
    let [title, state] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(34)]).areas(area);
    frame.render_widget(
        Paragraph::new(Line::styled("  PI OBSERVE", bold().fg(ACCENT))),
        title,
    );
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
    let session = scope["id"]
        .as_str()
        .filter(|_| scope["kind"] == "session")
        .and_then(|id| sessions.iter().find(|session| session.id == id));
    let caption = match scope["kind"].as_str() {
        Some(kind) => {
            let label = match kind {
                "session" => "Session",
                "run" => "Run",
                "workspace" => "Workspace",
                "task" => "Task",
                _ => "Scope",
            };
            format!("  {label} {}", display(&scope["id"]))
        }
        None => String::from("  All sessions"),
    };
    if title.height > 1 {
        frame.render_widget(
            Paragraph::new(Line::styled(caption, muted())),
            Rect::new(title.x, title.y + 1, title.width, 1),
        );
    }
    if let Some(session) = session.filter(|_| area.height > 2) {
        let git = session_git(session);
        let location = format!(
            "  {}{}",
            session
                .workspace
                .as_deref()
                .unwrap_or("Workspace unavailable"),
            if git == "—" {
                String::new()
            } else {
                format!("  ·  {git}")
            },
        );
        frame.render_widget(
            Paragraph::new(Line::styled(location, muted())),
            Rect::new(area.x, area.y + 2, area.width, 1),
        );
    }
}

fn session_git(session: &SessionSummary) -> String {
    let mut label = match (&session.git_ref, session.detached) {
        (Some(reference), true) => format!("detached {reference}"),
        (Some(reference), false) => reference.clone(),
        _ => String::from("—"),
    };
    if let Some(worktree) = &session.worktree {
        label.push_str(" · ");
        label.push_str(worktree);
    }
    label
}

fn draw_sessions(frame: &mut Frame, area: Rect, view: &mut View, sessions: &[SessionSummary]) {
    let focused = view.focus == Focus::Sessions;
    let pane = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Line::styled(
            format!(" (8) Sessions · {} ", sessions.len()),
            bold(),
        ))
        .border_style(Style::default().fg(if focused { ACCENT } else { BORDER }))
        .style(Style::default().bg(PANEL));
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
        let active = if selected == Some(index) { "* " } else { "" };
        let workspace = session
            .workspace
            .clone()
            .unwrap_or_else(|| format!("Session {}", short_id(&session.id)));
        let git = session_git(session);
        let model = session.model.as_deref().unwrap_or("—");
        let seen = seen_at(&session.last_activity);
        let identity = if full {
            session.id.clone()
        } else {
            format!("{} · {seen}", short_id(&session.id))
        };
        let workspace = Cell::from(Text::from(vec![
            Line::styled(format!("{active}{workspace}"), bold()),
            Line::styled(
                if full || git == "—" {
                    identity.clone()
                } else {
                    git.clone()
                },
                muted(),
            ),
        ]));
        let status = Cell::from(Text::from(vec![
            Line::styled(session.status, status_style(session.status)),
            Line::styled(
                if full {
                    format!("{} runs", session.runs)
                } else {
                    short_id(&session.id)
                },
                muted(),
            ),
        ]));
        if full {
            Row::new(vec![
                workspace,
                Cell::from(Text::from(vec![
                    Line::from(git),
                    Line::styled(model, muted()),
                ])),
                status,
                Cell::from(seen).style(muted()),
            ])
            .height(2)
        } else {
            Row::new(vec![workspace, status]).height(2)
        }
    });
    let widths = if full {
        vec![
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Length(10),
            Constraint::Length(11),
        ]
    } else {
        vec![Constraint::Fill(1), Constraint::Length(9)]
    };
    let labels = if full {
        vec!["Workspace", "Git / model", "Status", "Seen UTC"]
    } else {
        vec!["Workspace / Git", "Status"]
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
    for (y, pages) in [0..4, 4..7].into_iter().enumerate() {
        if y >= usize::from(navigation.height) {
            break;
        }
        let tabs = pages
            .map(|index| {
                let (page, label) = Page::ALL[index];
                let style = if view.page == page {
                    bold().fg(ACCENT).bg(SELECTED)
                } else {
                    muted()
                };
                Span::styled(format!(" ({}) {label} ", index + 1), style)
            })
            .collect::<Vec<_>>();
        frame.render_widget(
            Paragraph::new(Line::from(tabs)),
            Rect::new(navigation.x, navigation.y + y as u16, navigation.width, 1),
        );
    }
    match view.page {
        Page::Overview => draw_overview(frame, content, &mut view.detail_table, data),
        Page::Context if view.showing_exposure() => {
            draw_exposure(frame, content, &mut view.exposure_table, data);
        }
        Page::Context => draw_context(frame, content, &mut view.detail_table, data),
        Page::Tools => draw_tools(frame, content, view, data),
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
        Paragraph::new(Line::styled(
            "Enter  Inspect request     x  Tool result exposure",
            muted(),
        )),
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

fn draw_tools(frame: &mut Frame, area: Rect, view: &mut View, data: &Value) {
    let [toolbar, body] =
        Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(area);
    let title = if view.show_tool_summary {
        "Tool summary"
    } else if view.failed_tools_only {
        "Failed tool calls"
    } else {
        "Recent tool calls"
    };
    let actions = if view.show_tool_summary {
        "x  Calls    f  Failed calls"
    } else {
        "Enter  Inspect call    f  Toggle failures    x  Summary"
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(title, bold()),
            Line::styled(actions, muted()),
        ]),
        toolbar,
    );
    if view.detail_rows(data) == 0 {
        empty(
            frame,
            body,
            if view.failed_tools_only {
                "No failed tool calls in this scope"
            } else {
                "No tools observed in this scope"
            },
        );
        return;
    }
    if view.show_tool_summary {
        let widget = table(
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
        );
        frame.render_stateful_widget(widget, body, &mut view.detail_table);
    } else {
        let rows = view.tool_calls(data).map(|call| {
            let raw_status = call["status"].as_str().unwrap_or("pending");
            let status = match raw_status {
                "not_executed" => "skipped",
                "success" if call["finished"]["domain_outcome"] == "failure" => "failed",
                other => other,
            };
            let time = call["finished_at"]
                .as_str()
                .or_else(|| call["requested_at"].as_str())
                .unwrap_or("");
            Row::new(vec![
                cell(&call["tool"]),
                Cell::from(status).style(status_style(status)),
                cell(&call["call_id"]),
                cell(&call["finished"]["duration_ms"]),
                Cell::from(seen_at(time)).style(muted()),
            ])
        });
        let widget = table(
            rows,
            [
                Constraint::Fill(1),
                Constraint::Length(8),
                Constraint::Fill(2),
                Constraint::Length(8),
                Constraint::Length(11),
            ],
            ["Tool", "Status", "Call", "Time ms", "Seen UTC"],
        );
        frame.render_stateful_widget(widget, body, &mut view.detail_table);
    }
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
        Page::Overview | Page::Context | Page::Tools | Page::Diagnostics => unreachable!(),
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

fn draw_inspection(frame: &mut Frame, area: Rect, inspection: &mut Inspection) {
    let modal = area.inner(Margin {
        horizontal: if area.width >= 90 { 5 } else { 1 },
        vertical: 1,
    });
    frame.render_widget(Clear, area);
    frame.render_widget(
        Block::new().style(Style::default().fg(TEXT).bg(BACKGROUND)),
        area,
    );
    let frame_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(TEXT).bg(PANEL))
        .border_style(Style::default().fg(ACCENT))
        .title(Line::styled(format!(" {} ", inspection.title), bold()));
    let inside = frame_block.inner(modal).inner(Margin {
        horizontal: 1,
        vertical: 0,
    });
    frame.render_widget(frame_block, modal);
    let [navigation, content, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(inside);
    let labels = inspection
        .sections
        .iter()
        .enumerate()
        .map(|(index, (label, _))| {
            Span::styled(
                format!(" {label} "),
                if inspection.selected == index {
                    bold().fg(ACCENT).bg(SELECTED)
                } else {
                    muted()
                },
            )
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(Line::from(labels)), navigation);
    let text = &inspection.sections[inspection.selected].1;
    let lines = transcript_lines(text, usize::from(content.width.max(1)));
    inspection.scroll = inspection.scroll.min(
        lines
            .len()
            .saturating_sub(usize::from(content.height))
            .min(u16::MAX as usize) as u16,
    );
    frame.render_widget(
        Paragraph::new(lines).scroll((inspection.scroll, 0)),
        content,
    );
    frame.render_widget(
        Paragraph::new(Line::styled(
            "←/→ or Tab  Section    ↑/↓  Scroll    Esc  Close    ·    Local transcript",
            muted(),
        )),
        footer,
    );
}

// Wrap at terminal columns while preserving indentation and allowing exact scrolling.
fn transcript_lines(text: &str, width: usize) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    for row in text.split('\n') {
        let mut start = 0;
        let mut columns = 0;
        for (index, character) in row.char_indices() {
            let character_width = if character.is_ascii() {
                1
            } else {
                Span::raw(character.to_string()).width()
            };
            if columns + character_width > width && index > start {
                lines.push(Line::from(&row[start..index]));
                start = index;
                columns = 0;
            }
            columns += character_width;
        }
        lines.push(Line::from(&row[start..]));
    }
    lines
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
        Constraint::Length(area.height.min(16)),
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
        Line::from("1–7          Open the matching numbered view"),
        Line::from("Enter        Inspect a tool call or model request"),
        Line::from("f            Toggle failed calls in Tools"),
        Line::from("x            Tool result exposure in Context"),
        Line::from("Space        Pause the displayed snapshot"),
        Line::from("e / E        Export HTML / JSON   ·   q Quit"),
    ])
    .block(Block::bordered().title(Line::styled(" Keyboard shortcuts · Esc closes ", bold())))
    .wrap(Wrap { trim: false });
    frame.render_widget(help, modal);
}
