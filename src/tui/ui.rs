//! TUI 画面渲染。

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Row, Table, TableState};

use crate::mirror::{Group, OFFICIAL, ProbeStatus};
use crate::tui::app::{App, Mode};

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(frame.area());

    let title = format!(
        "{}  |  protocol: {}",
        app.system.summary(),
        app.protocol.as_str()
    );
    frame.render_widget(
        Paragraph::new(title).block(Block::default().borders(Borders::ALL).title(" System ")),
        chunks[0],
    );

    let tabs = Group::all()
        .iter()
        .map(|group| {
            if *group == app.group {
                format!("[{}]", group.label())
            } else {
                format!(" {} ", group.label())
            }
        })
        .collect::<Vec<_>>()
        .join("  ");
    frame.render_widget(
        Paragraph::new(format!("Group: {tabs}   (Tab to switch)")),
        chunks[1],
    );

    if app.pending_probe.is_some() {
        let text = format!(
            "Testing mirrors in group '{}', please wait...",
            app.group.label()
        );
        frame.render_widget(
            Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" Mirrors ")),
            chunks[2],
        );
    } else {
        render_table(frame, app, chunks[2]);
    }

    let hints = if app.mode == Mode::Confirm {
        "y/Enter: confirm   n/Esc: cancel"
    } else {
        "Up/Down or j/k: select   Enter: apply   p: protocol   r: re-test   Tab: group   q: quit"
    };
    frame.render_widget(
        Paragraph::new(format!("{}\n{}", app.status, hints)),
        chunks[3],
    );

    if app.mode == Mode::Confirm {
        render_confirm(frame, app);
    }
}

fn render_table(frame: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec!["Mirror", "Provider", "Status", "Latency"])
        .style(Style::default().add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = app
        .rows
        .iter()
        .map(|row| {
            let (status, score) = if row.host == OFFICIAL {
                ("official".to_string(), "-".to_string())
            } else {
                let status = match row.status {
                    ProbeStatus::Verified => "verified",
                    ProbeStatus::Reachable => "reachable",
                    ProbeStatus::Unreachable => "unreachable",
                };
                let latency = if row.status == ProbeStatus::Unreachable {
                    None
                } else {
                    row.latency_ms
                }
                .map(|ms| format!("{ms} ms"))
                .unwrap_or_else(|| "-".to_string());
                (status.to_string(), latency)
            };
            Row::new(vec![row.host.clone(), row.label.clone(), status, score])
        })
        .collect();
    let widths = [
        Constraint::Percentage(45),
        Constraint::Percentage(25),
        Constraint::Length(12),
        Constraint::Length(10),
    ];
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Mirrors (verified first, lowest latency) "),
        )
        .row_highlight_style(
            Style::default()
                .add_modifier(Modifier::REVERSED)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");
    let mut state = TableState::default().with_selected(if app.rows.is_empty() {
        None
    } else {
        Some(app.selected)
    });
    frame.render_stateful_widget(table, area, &mut state);
}

fn render_confirm(frame: &mut Frame, app: &App) {
    let area = centered_rect(60, 7, frame.area());
    frame.render_widget(Clear, area);
    let host = app
        .rows
        .get(app.selected)
        .map(|row| row.host.clone())
        .unwrap_or_default();
    let provider = app
        .rows
        .get(app.selected)
        .map(|row| row.label.clone())
        .unwrap_or_default();
    let text = format!(
        "Mirror: {host} ({provider})\nProtocol: {}\n\n[y/Enter] confirm    [n/Esc] cancel",
        app.protocol.as_str()
    );
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" Confirm ")),
        area,
    );
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let width = (area.width * percent_x / 100).min(area.width);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height.min(area.height))
}
