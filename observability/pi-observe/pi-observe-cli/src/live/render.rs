use super::{tool_failed, transcript::Inspection, Focus, Page, View};
use crate::report::{array, context_diff_status, display, SessionSummary};
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Cell, Clear, HighlightSpacing, Paragraph, Row, Sparkline, Table, TableState,
    Wrap,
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
        "running" | "active" => Style::default().fg(ACCENT),
        "error" | "failed" => Style::default().fg(Color::LightRed),
        "stale" | "incomplete" | "skipped" => Style::default().fg(Color::LightYellow),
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
    draw_header(frame, header, data, sessions);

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

    let keys = match (view.focus, view.page) {
        (Focus::Sessions, _) => "↑↓ Move  Enter Open  i Location  n/p Switch  q Quit",
        (_, Page::Overview) => "↑↓ Move  n/p Switch  f Failed calls  Esc Sessions  q Quit",
        (_, Page::Context) => "↑↓ Move  Enter Inspect request  n/p Switch  Esc Sessions  q Quit",
        (_, Page::Tools) => {
            "↑↓ Move  Enter Inspect call  f Filter  n/p Switch  Esc Sessions  q Quit"
        }
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(keys, muted()),
            if view.message.is_empty() {
                Line::styled("Tab Focus  a All sessions", muted())
            } else {
                Line::from(view.message.as_str())
            },
        ]),
        footer,
    );
    if let Some(inspection) = &mut view.inspection {
        draw_inspection(frame, area, inspection);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, data: &Value, sessions: &[SessionSummary]) {
    let scope = &data["scope"];
    let session = scope["id"]
        .as_str()
        .filter(|_| scope["kind"] == "session")
        .and_then(|id| sessions.iter().find(|session| session.id == id));
    let caption = match scope["kind"].as_str() {
        Some(kind) => format!("  {kind}: {}", display(&scope["id"])),
        None => String::from("  All sessions"),
    };
    let mut lines = vec![
        Line::from(vec![
            Span::styled("  PI OBSERVE", bold().fg(ACCENT)),
            Span::styled(format!("   {} sessions", sessions.len()), muted()),
        ]),
        Line::styled(caption, muted()),
    ];
    if data["partial"] == true {
        lines[0].spans.push(Span::styled(
            "   Partial data",
            Style::default().fg(Color::Yellow),
        ));
    }
    if let Some(session) = session {
        let workspace = session
            .workspace
            .as_deref()
            .unwrap_or("Workspace unavailable");
        lines.push(Line::styled(
            format!("  {workspace}  ·  {}", session_git(session)),
            muted(),
        ));
    }
    frame.render_widget(
        Paragraph::new(lines).style(Style::default().bg(PANEL)),
        area,
    );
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
            format!(" Sessions · {} ", sessions.len()),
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
    let tabs = Page::ALL.iter().enumerate().map(|(index, (page, label))| {
        let style = if view.page == *page {
            bold().fg(ACCENT).bg(SELECTED)
        } else {
            muted()
        };
        Span::styled(format!(" ({}) {label} ", index + 1), style)
    });
    frame.render_widget(Paragraph::new(Line::from_iter(tabs)), navigation);
    match view.page {
        Page::Overview => draw_overview(frame, content, &mut view.detail_table, data),
        Page::Context => draw_context(frame, content, &mut view.detail_table, data),
        Page::Tools => draw_tools(frame, content, view, data),
    }
}

fn draw_overview(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let [metrics, body] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
    let summary = &data["summary"];
    let failures = array(data, "tool_calls")
        .iter()
        .filter(|call| tool_failed(call))
        .count();
    let lines = vec![
        Line::from(format!(
            "Requests {}   ·   Tool calls {}   ·   Failed or skipped {failures}",
            display(&summary["logical_request_count"]),
            display(&summary["tool_call_count"]),
        )),
        Line::from(format!(
            "Input tokens {}   ·   Peak context {} est. tokens",
            display(&summary["input_tokens"]),
            display(&summary["estimated_context_peak_tokens"]),
        )),
    ];
    frame.render_widget(Paragraph::new(lines), metrics);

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

fn draw_context(frame: &mut Frame, area: Rect, state: &mut TableState, data: &Value) {
    let snapshots = array(data, "context_snapshots");
    if snapshots.is_empty() {
        empty(frame, area, "No context snapshots in this scope yet");
        return;
    }
    let [trend_label, trend_plot, history] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(area);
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
}

fn draw_tools(frame: &mut Frame, area: Rect, view: &mut View, data: &Value) {
    let [toolbar, body] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
    let title = if view.failed_tools_only {
        "Failed tool calls"
    } else {
        "Recent tool calls"
    };
    frame.render_widget(Paragraph::new(Line::styled(title, bold())), toolbar);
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
