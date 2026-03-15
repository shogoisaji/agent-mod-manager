use crate::app::{App, CurrentScreen, HomeSection};
use crate::mcp::McpStatus;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Tabs, Wrap},
    Frame,
};
use serde_json::Value;

const C_ORANGE: Color = Color::Rgb(255, 165, 0);
const C_YELLOW: Color = Color::Rgb(255, 255, 0);
const C_GREEN: Color = Color::Rgb(154, 205, 50);

pub fn ui(f: &mut Frame, app: &App) {
    match app.current_screen {
        CurrentScreen::Settings | CurrentScreen::EditingSkillsSourcePath => {
            render_settings_screen(f, app, f.area())
        }
        _ => render_home_screen(f, app, f.area()),
    }

    if app.current_screen == CurrentScreen::Confirmation {
        render_confirmation_dialog(f, app, f.area());
    }
}

fn render_home_screen(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let header_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(0)])
        .split(chunks[0]);

    let tabs = Tabs::new(vec![Line::from("Skills"), Line::from("MCP Servers")])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Sections")
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_ORANGE)),
        )
        .select(match app.home_section {
            HomeSection::Skills => 0,
            HomeSection::McpServers => 1,
        })
        .highlight_style(Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD))
        .divider(Span::raw("|"));
    f.render_widget(tabs, header_chunks[0]);

    let guide = Paragraph::new(home_guide_line(app))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Guide")
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_ORANGE)),
        );
    f.render_widget(guide, header_chunks[1]);

    let lines = match app.home_section {
        HomeSection::Skills => build_skill_lines(app),
        HomeSection::McpServers => build_mcp_lines(app),
    };

    let title = match app.home_section {
        HomeSection::Skills => "Agent Skills",
        HomeSection::McpServers => "MCP Servers",
    };

    let content = if lines.is_empty() {
        vec![Line::from(Span::styled(
            match app.home_section {
                HomeSection::Skills => "No items found in the configured store.",
                HomeSection::McpServers => "No MCP servers found in ~/.config/amm/settings.json.",
            },
            Style::default().fg(Color::DarkGray),
        ))]
    } else {
        lines
    };

    let list = Paragraph::new(content).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(C_ORANGE)),
    );
    f.render_widget(list, chunks[1]);
}

fn build_skill_lines(app: &App) -> Vec<Line<'static>> {
    app.skills
        .iter()
        .enumerate()
        .map(|(index, skill)| {
            let enabled = app.config.is_skill_enabled(&skill.name);
            let cursor = if index == app.selected_index {
                ">"
            } else {
                " "
            };
            let marker = if enabled { "●" } else { "-" };
            let description = skill.description.as_deref().unwrap_or("");
            let base_style = if index == app.selected_index {
                Style::default().bg(Color::Rgb(50, 50, 50)).fg(C_YELLOW)
            } else if enabled {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::Gray)
            };
            let marker_style = if enabled {
                Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD)
            } else if index == app.selected_index {
                Style::default().bg(Color::Rgb(50, 50, 50)).fg(C_YELLOW)
            } else {
                Style::default().fg(Color::Gray)
            };

            let mut spans = vec![
                Span::styled(format!("{} ", cursor), base_style),
                Span::styled(format!("{} ", marker), marker_style),
                Span::styled(
                    format!("{:<22}", skill.name),
                    base_style.add_modifier(Modifier::BOLD),
                ),
            ];

            if !description.is_empty() {
                spans.push(Span::styled(
                    format!(" {}", description),
                    Style::default().fg(Color::DarkGray),
                ));
            }

            Line::from(spans)
        })
        .collect()
}

fn build_mcp_lines(app: &App) -> Vec<Line<'static>> {
    app.mcp_servers
        .iter()
        .enumerate()
        .map(|(index, server)| {
            let cursor = if index == app.selected_index {
                ">"
            } else {
                " "
            };
            let summary = server
                .description
                .clone()
                .unwrap_or_else(|| summarize_mcp_command(&server.config));
            let name_style = if index == app.selected_index {
                Style::default().bg(Color::Rgb(50, 50, 50)).fg(C_YELLOW)
            } else if server.status == McpStatus::Enabled {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::Gray)
            };
            let marker = if server.status == McpStatus::Enabled {
                "●"
            } else {
                "-"
            };
            let marker_style = if server.status == McpStatus::Enabled {
                Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD)
            } else if index == app.selected_index {
                Style::default().bg(Color::Rgb(50, 50, 50)).fg(C_YELLOW)
            } else {
                Style::default().fg(Color::Gray)
            };

            let mut spans = vec![
                Span::styled(format!("{} ", cursor), name_style),
                Span::styled(format!("{} ", marker), marker_style),
                Span::styled(
                    format!("{:<22}", server.name),
                    name_style.add_modifier(Modifier::BOLD),
                ),
            ];

            if !summary.is_empty() {
                spans.push(Span::styled(
                    format!(" {}", summary),
                    Style::default().fg(Color::DarkGray),
                ));
            }

            Line::from(spans)
        })
        .collect()
}

fn summarize_mcp_command(config: &Value) -> String {
    let Some(object) = config.as_object() else {
        return String::new();
    };

    let command = object.get("command").and_then(Value::as_str).unwrap_or("");
    let args = object
        .get("args")
        .and_then(Value::as_array)
        .map(|args| {
            args.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();

    match (command.is_empty(), args.is_empty()) {
        (true, true) => String::new(),
        (false, true) => command.to_string(),
        (true, false) => args,
        (false, false) => format!("{} {}", command, args),
    }
}

fn render_settings_screen(f: &mut Frame, app: &App, area: Rect) {
    let value = if app.current_screen == CurrentScreen::EditingSkillsSourcePath {
        format!("{}|", app.input_buffer)
    } else {
        app.config.skills_source_dir.clone()
    };

    let content = Paragraph::new(vec![
        Line::from(value),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Apply target: ",
                Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD),
            ),
            Span::raw("~/.claude/skills"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "MCP list: ",
                Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD),
            ),
            Span::raw("~/.config/amm/settings.json -> mcp_servers_store"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "MCP apply: ",
                Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD),
            ),
            Span::raw("~/.claude.json -> mcpServers"),
        ]),
    ])
    .wrap(Wrap { trim: true })
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Skill Store Directory")
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(C_ORANGE)),
    );
    f.render_widget(content, area);
}

fn home_guide_line(app: &App) -> Line<'static> {
    let mut spans = vec![
        Span::styled("←/→", Style::default().fg(Color::Cyan)),
        Span::raw(" Section  "),
        Span::styled("↑/↓", Style::default().fg(Color::Cyan)),
        Span::raw(" Move  "),
    ];

    match app.home_section {
        HomeSection::Skills => {
            spans.extend([
                Span::styled("Space", Style::default().fg(Color::Cyan)),
                Span::raw(" Toggle  "),
            ]);
        }
        HomeSection::McpServers => {
            spans.extend([
                Span::styled("Space", Style::default().fg(Color::Cyan)),
                Span::raw(" Toggle  "),
            ]);
        }
    }

    spans.extend([
        Span::styled("Enter", Style::default().fg(Color::Cyan)),
        Span::raw(" Apply  "),
        Span::styled("Esc", Style::default().fg(Color::Cyan)),
        Span::raw(" Quit"),
    ]);

    Line::from(spans)
}

fn render_confirmation_dialog(f: &mut Frame, app: &App, area: Rect) {
    let popup = centered_rect(area, 50, 7);
    let popup_style = Style::default().bg(Color::Rgb(18, 18, 18)).fg(Color::White);
    let yes_style = if app.confirm_apply_yes {
        Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    let no_style = if app.confirm_apply_yes {
        Style::default().fg(Color::Gray)
    } else {
        Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD)
    };

    let content = Paragraph::new(vec![
        Line::from("Apply changes ?"),
        Line::from(""),
        Line::from(vec![
            Span::raw("["),
            Span::styled("Yes", yes_style),
            Span::raw("]   ["),
            Span::styled("No", no_style),
            Span::raw("]"),
        ]),
    ])
    .style(popup_style)
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .style(popup_style)
            .borders(Borders::ALL)
            .title("Confirm")
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(C_ORANGE)),
    );
    f.render_widget(Clear, popup);
    f.render_widget(content, popup);
}

fn centered_rect(area: Rect, width_percent: u16, height: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(height),
            Constraint::Min(0),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - width_percent) / 2),
            Constraint::Percentage(width_percent),
            Constraint::Percentage((100 - width_percent) / 2),
        ])
        .split(vertical[1]);
    horizontal[1]
}
