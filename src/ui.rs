use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Tabs, Wrap},
    Frame,
};
use crate::app::{App, CurrentScreen, SettingsTab};

// Theme Constants
const C_ORANGE: Color = Color::Rgb(255, 165, 0);
const C_YELLOW: Color = Color::Rgb(255, 255, 0);
const C_YELLOW_GREEN: Color = Color::Rgb(154, 205, 50);

pub fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Main Body
            Constraint::Length(3), // Footer
        ])
        .split(f.area());

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(32), // Sidebar (Fixed Width 32)
            Constraint::Length(1),  // Spacer (1 char gap)
            Constraint::Min(0),     // Main Content (Flex)
        ])
        .split(chunks[0]);

    let sidebar_area = body_chunks[0];
    let main_area = body_chunks[2]; // Index 2 is now Main Content due to spacer

    // Render Sidebar
    render_sidebar(f, app, sidebar_area);

    // Render Main Content
    if app.current_screen == CurrentScreen::Settings || app.current_screen == CurrentScreen::EditingSourcePath || app.current_screen == CurrentScreen::AddingTag {
        render_settings_screen(f, app, main_area);
    } else {
        render_home_screen(f, app, main_area);
    }
    
    // Popups
    if app.current_screen == CurrentScreen::SelectingTags {
        render_tag_selection_popup(f, app);
    } else if app.current_screen == CurrentScreen::AddingTag {
        render_text_input_popup(f, app, "Add New Tag Name");
    }
    
    // Footer
    render_footer(f, app, chunks[1]);
}

fn render_sidebar(f: &mut Frame, app: &App, area: Rect) {
    // Split sidebar into Top (Title), Middle (Gap), and Bottom (Active Tools)
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),  // ASCII Title Height (Exact fit for 6 lines)
            Constraint::Length(1),  // Gap
            Constraint::Min(0),     // Active Tools Box (Flex, fills remaining)
        ])
        .split(area);

    let title_area = chunks[0];
    let tools_area = chunks[2];

    // --- Top: ASCII Title ---
    let ascii_art = vec![
        " █████╗ ███╗   ███╗███╗   ███╗",
        "██╔══██╗████╗ ████║████╗ ████║",
        "███████║██╔████╔██║██╔████╔██║",
        "██╔══██║██║╚██╔╝██║██║╚██╔╝██║",
        "██║  ██║██║ ╚═╝ ██║██║ ╚═╝ ██║",
        "╚═╝  ╚═╝╚═╝     ╚═╝╚═╝     ╚═╝",
    ];

    let mut styled_art = Vec::new();
    for (i, line) in ascii_art.iter().enumerate() {
        let t = i as f32 / (ascii_art.len() as f32 - 1.0);
        let (r1, g1, b1) = get_rgb_tuple(C_ORANGE);
        let (r2, g2, b2) = get_rgb_tuple(C_YELLOW);
        let r = lerp(r1, r2, t);
        let g = lerp(g1, g2, t);
        let b = lerp(b1, b2, t);
        
        styled_art.push(Line::from(Span::styled(*line, Style::default().fg(Color::Rgb(r, g, b)))));
    }
    
    f.render_widget(Paragraph::new(styled_art).alignment(Alignment::Center), title_area);

    // --- Bottom: Coding Agent Box ---
    // No centering needed anymore as sidebar width is fixed tight (32)
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Coding Agent")
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(C_ORANGE));
        
    let inner_area = block.inner(tools_area);
    f.render_widget(block, tools_area);

    let supported = vec!["claude", "opencode", "antigravity", "gemini", "codex"];
    let mut tool_items = Vec::new();
    
    for tool in supported {
        let is_active = app.config.tools.contains(&tool.to_string());
        if is_active {
            tool_items.push(ListItem::new(Line::from(vec![
                Span::styled(" ● ", Style::default().fg(C_YELLOW_GREEN)),
                Span::styled(tool, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            ])));
        } else {
             tool_items.push(ListItem::new(Line::from(vec![
                Span::styled(" - ", Style::default().fg(Color::DarkGray)),
                Span::styled(tool, Style::default().fg(Color::DarkGray)),
            ])));
        }
    }
    
    f.render_widget(
        List::new(tool_items).block(Block::default().borders(Borders::NONE)),
        inner_area
    );
}

fn render_home_screen(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tabs
            Constraint::Min(0),    // List
        ])
        .split(area);

    // Tabs
    let titles: Vec<Line> = app.available_tabs.iter().map(|t| {
        Line::from(Span::styled(t, Style::default().fg(Color::DarkGray)))
    }).collect();
    
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("Tags").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)))
        .select(app.current_home_tab_index)
        .highlight_style(Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD))
        .divider(Span::raw("|"));
    f.render_widget(tabs, chunks[0]);
    
    // Skills List
    let items: Vec<ListItem> = app.filtered_skills.iter().enumerate().map(|(i, skill)| {
        let is_enabled = app.config.is_skill_enabled(&skill.name);
        
        let description = skill.description.as_deref().unwrap_or("");
        
        let check_symbol = if is_enabled { " ● " } else { " - " };
        let check_color = if is_enabled { C_YELLOW_GREEN } else { Color::DarkGray };
        
        // Use full width for description if possible
        let name_width = 25;
        let mut spans = vec![
            Span::styled(check_symbol, Style::default().fg(check_color)),
            Span::raw(" "),
            Span::styled(format!("{:<width$}", &skill.name, width = name_width), Style::default().fg(if is_enabled { Color::White } else { Color::Gray })),
        ];
        
        if !description.is_empty() {
             spans.push(Span::raw(" "));
             spans.push(Span::styled(description, Style::default().fg(Color::DarkGray)));
        }

        let content = Line::from(spans);
        
        let style = if i == app.selected_index {
             Style::default().bg(Color::Rgb(50, 50, 50)).fg(C_YELLOW).add_modifier(Modifier::BOLD)
        } else {
             Style::default()
        };
        ListItem::new(content).style(style)
    }).collect();
    
    // Removed "Enabled: ..." from title as moved to sidebar
    let list_title = "Skills"; 

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(list_title).border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)));
    f.render_widget(list, chunks[1]);
}

fn render_settings_screen(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Headers
            Constraint::Min(0),    // Content
        ])
        .split(area);

    let tab_titles = vec!["Source Path", "Coding Agent", "Tags"];
    let titles: Vec<Line> = tab_titles.iter().map(|t| Line::from(*t)).collect();
    
    let active_tab_idx = match app.settings_tab {
        SettingsTab::Source => 0,
        SettingsTab::Tools => 1,
        SettingsTab::Tabs => 2,
    };
    
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("Settings Navigation").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)))
        .select(active_tab_idx)
        .highlight_style(Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD))
        .divider(Span::raw("|"));
    f.render_widget(tabs, chunks[0]);
    
    let data_chunk = chunks[1];

    match app.settings_tab {
        SettingsTab::Source => {
             let path_text = if app.current_screen == CurrentScreen::EditingSourcePath {
                format!("{}|", app.input_buffer)
            } else {
                app.config.source_dir.clone()
            };
            
            let block = Paragraph::new(path_text)
                .block(Block::default().borders(Borders::ALL).title("Source Directory").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)))
                .wrap(Wrap { trim: true });
            f.render_widget(block, data_chunk);
        },
        SettingsTab::Tools => {
             let supported = vec!["claude", "opencode", "antigravity", "gemini", "codex"];
             let tool_items: Vec<ListItem> = supported.iter().enumerate().map(|(i, t)| {
                let is_active = app.config.tools.contains(&t.to_string());
                let check = if is_active { "[x]" } else { "[ ]" };
                
                let style = if i == app.settings_tool_index {
                    Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                
                ListItem::new(format!("{} {}", check, t)).style(style)
            }).collect();
            
            let list = List::new(tool_items)
                .block(Block::default().borders(Borders::ALL).title("Toggle Coding Agent").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)));
            f.render_widget(list, data_chunk);
        },
        SettingsTab::Tabs => {
             let tags = app.config.get_all_unique_tags();
             
             let mut items: Vec<ListItem> = tags.iter().enumerate().map(|(i, t)| {
                 let content = format!(" {}", t);
                 let style = if i == app.settings_tab_list_index {
                     Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
                 } else {
                     Style::default()
                 };
                 ListItem::new(content).style(style)
             }).collect();
             
             let add_style = if app.settings_tab_list_index == tags.len() {
                 Style::default().fg(Color::Green).bg(Color::DarkGray).add_modifier(Modifier::BOLD)
             } else {
                 Style::default().fg(Color::Green)
             };
             items.push(ListItem::new("+ Add New Tag").style(add_style));
             
             let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("Tags").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)));
             f.render_widget(list, data_chunk);
        }
    }
}

fn render_tag_selection_popup(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 60, f.area());
    f.render_widget(Clear, area);
    
    let items: Vec<ListItem> = app.all_known_tags.iter().enumerate().map(|(i, t)| {
        let is_selected = app.selected_tags_indices.contains(&i);
        let check = if is_selected { "[x]" } else { "[ ]" };
        let content = format!("{} {}", check, t);
        
        let style = if i == app.selecting_tag_index {
            Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        ListItem::new(content).style(style)
    }).collect();
    
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Select Tags").border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE)));
    f.render_widget(list, area);
}

fn render_text_input_popup(f: &mut Frame, app: &App, title: &str) {
    let area = centered_rect(60, 20, f.area());
    f.render_widget(Clear, area);
    
    let block = Block::default().borders(Borders::ALL).title(title).border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE));
    let input = Paragraph::new(format!("> {}", app.input_buffer))
        .block(block)
        .wrap(Wrap { trim: true });
    f.render_widget(input, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn lerp(start: u8, end: u8, t: f32) -> u8 {
    (start as f32 + (end as f32 - start as f32) * t) as u8
}

fn get_rgb_tuple(c: Color) -> (u8, u8, u8) {
    match c {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (255, 255, 255),
    }
}



fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    if app.current_screen == CurrentScreen::Confirmation {
        let yes_style = if app.confirmation_selection { 
            Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD) 
        } else { 
            Style::default().fg(Color::Green) 
        };
        
        let no_style = if !app.confirmation_selection { 
            Style::default().bg(Color::Red).fg(Color::Black).add_modifier(Modifier::BOLD) 
        } else { 
            Style::default().fg(Color::Red) 
        };

        let spans = vec![
            Span::styled("Are you sure you want to apply changes?   ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled(" YES ", yes_style),
            Span::raw("     "),
            Span::styled(" NO ", no_style),
        ];
        
        f.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::TOP).border_style(Style::default().fg(C_ORANGE))), 
            area
        );
    } else {
        let help_msg = match app.current_screen {
            CurrentScreen::Home => vec![
                Span::styled("s", Style::default().fg(Color::Cyan)), Span::raw(" Settings "),
                Span::styled("t", Style::default().fg(Color::Cyan)), Span::raw(" Assign Tags "),
                Span::styled("←/→", Style::default().fg(Color::Cyan)), Span::raw(" Tabs "),
                Span::styled("SPACE", Style::default().fg(Color::Cyan)), Span::raw(" Toggle "),
                Span::styled("ENTER", Style::default().fg(Color::Cyan)), Span::raw(" Apply "),
            ],
            CurrentScreen::Settings => vec![
                Span::styled("ESC/s", Style::default().fg(Color::Red)), Span::raw(" Back "),
                Span::styled("←/→", Style::default().fg(Color::Cyan)), Span::raw(" Page "),
                Span::styled("ENTER", Style::default().fg(Color::Cyan)), Span::raw(" Select "),
            ],
            CurrentScreen::EditingSourcePath | CurrentScreen::AddingTag => vec![
                Span::styled("ENTER", Style::default().fg(Color::Green)), Span::raw(" Save "),
                Span::styled("ESC", Style::default().fg(Color::Red)), Span::raw(" Cancel "),
            ],
            CurrentScreen::SelectingTags => vec![
                Span::styled("SPACE", Style::default().fg(Color::Cyan)), Span::raw(" Toggle "),
                Span::styled("ENTER", Style::default().fg(Color::Green)), Span::raw(" Done "),
                Span::styled("ESC", Style::default().fg(Color::Red)), Span::raw(" Cancel "),
            ],
            _ => vec![],
        };
        
        f.render_widget(Paragraph::new(Line::from(help_msg))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(C_ORANGE))), area);
    }
}
