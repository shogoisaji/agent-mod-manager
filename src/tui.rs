use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;
use crate::app::{App, CurrentScreen};
use crate::ui::ui;

pub fn run(app: &mut App) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| ui(f, app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    
                    match app.current_screen {
                        CurrentScreen::EditingSourcePath | CurrentScreen::AddingTag => {
                             match key.code {
                                 KeyCode::Enter => {
                                     if app.current_screen == CurrentScreen::EditingSourcePath {
                                         app.finish_editing_source();
                                     } else if app.current_screen == CurrentScreen::AddingTag {
                                         app.finish_adding_tag();
                                     }
                                 },
                                 KeyCode::Esc => app.cancel_editing(),
                                 KeyCode::Backspace => app.handle_backspace(),
                                 KeyCode::Char(c) => app.handle_input_char(c),
                                 _ => {}
                             }
                        },
                        CurrentScreen::SelectingTags => {
                             match key.code {
                                 KeyCode::Esc => app.cancel_editing(),
                                 KeyCode::Enter => app.finish_selecting_tags(),
                                 KeyCode::Up | KeyCode::Char('k') => app.prev_item(),
                                 KeyCode::Down | KeyCode::Char('j') => app.next_item(),
                                 KeyCode::Char(' ') => app.toggle_current(),
                                 _ => {}
                             }
                        },
                        CurrentScreen::Home => {
                             match key.code {
                                 KeyCode::Char('q') | KeyCode::Esc => break,
                                 KeyCode::Char('s') => app.enter_settings(),
                                 KeyCode::Char('t') => app.start_selecting_tags(), 
                                 KeyCode::Down | KeyCode::Char('j') => app.next_item(),
                                 KeyCode::Up | KeyCode::Char('k') => app.prev_item(),
                                 KeyCode::Left | KeyCode::Char('h') => app.prev_home_tab(),
                                 KeyCode::Right | KeyCode::Char('l') => app.next_home_tab(),
                                 KeyCode::Char(' ') => app.toggle_current(),
                                 KeyCode::Enter => app.request_apply(),
                                 _ => {}
                             }
                        },
                        CurrentScreen::Settings => {
                             match key.code {
                                 KeyCode::Esc | KeyCode::Char('s') => app.exit_settings(),
                                 KeyCode::Left | KeyCode::Char('h') => app.prev_settings_tab(),
                                 KeyCode::Right | KeyCode::Char('l') => app.next_settings_tab(),
                                 KeyCode::Down | KeyCode::Char('j') => app.next_item(),
                                 KeyCode::Up | KeyCode::Char('k') => app.prev_item(),
                                 KeyCode::Enter | KeyCode::Char(' ') => app.toggle_current(),
                                 _ => {}
                             }
                        }
                        CurrentScreen::Confirmation => {
                             match key.code {
                                 KeyCode::Enter => {
                                     let confirmed = app.confirmation_selection;
                                     app.confirm_action();
                                     if confirmed {
                                         break;
                                     }
                                 }
                                 KeyCode::Esc | KeyCode::Char('n') => app.cancel_confirmation(),
                                 KeyCode::Left | KeyCode::Right | KeyCode::Char('h') | KeyCode::Char('l') | KeyCode::Tab => app.toggle_confirmation(),
                                 _ => {}
                             }
                        }

                    }
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
