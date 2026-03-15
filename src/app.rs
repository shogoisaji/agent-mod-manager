use crate::config::{collapse_tilde, expand_tilde, Config};
use crate::mcp::{
    capture_claude_config, list_mcp_servers, restore_claude_config, sync_mcp_servers, McpServer,
    McpStatus,
};
use crate::skills::{capture_skill_links, list_skills, restore_skill_links, sync_skills, Skill};
use anyhow::Result;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum CurrentScreen {
    Home,
    Settings,
    EditingSkillsSourcePath,
    Confirmation,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum HomeSection {
    Skills,
    McpServers,
}

impl HomeSection {
    fn next(self) -> Self {
        match self {
            HomeSection::Skills => HomeSection::McpServers,
            HomeSection::McpServers => HomeSection::Skills,
        }
    }

    fn prev(self) -> Self {
        self.next()
    }
}

pub struct App {
    pub config: Config,
    pub skills: Vec<Skill>,
    pub mcp_servers: Vec<McpServer>,
    pub selected_index: usize,
    pub message: Option<String>,
    pub current_screen: CurrentScreen,
    pub home_section: HomeSection,
    pub input_buffer: String,
    pub confirm_apply_yes: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let skills = list_skills(&config.get_skills_source_dir())?;
        let mcp_servers = list_mcp_servers(&config.get_mcp_servers())?;

        Ok(Self {
            config,
            skills,
            mcp_servers,
            selected_index: 0,
            message: None,
            current_screen: CurrentScreen::Home,
            home_section: HomeSection::Skills,
            input_buffer: String::new(),
            confirm_apply_yes: true,
        })
    }

    pub fn reload_data(&mut self) -> Result<()> {
        self.skills = list_skills(&self.config.get_skills_source_dir())?;
        self.mcp_servers = list_mcp_servers(&self.config.get_mcp_servers())?;
        self.clamp_selection();
        Ok(())
    }

    pub fn next_home_section(&mut self) {
        self.home_section = self.home_section.next();
        self.selected_index = 0;
        self.clamp_selection();
    }

    pub fn prev_home_section(&mut self) {
        self.home_section = self.home_section.prev();
        self.selected_index = 0;
        self.clamp_selection();
    }

    pub fn next_item(&mut self) {
        if self.current_screen != CurrentScreen::Home {
            return;
        }

        let len = self.current_item_count();
        if len == 0 {
            return;
        }

        self.selected_index = (self.selected_index + 1) % len;
    }

    pub fn prev_item(&mut self) {
        if self.current_screen != CurrentScreen::Home {
            return;
        }

        let len = self.current_item_count();
        if len == 0 {
            return;
        }

        if self.selected_index == 0 {
            self.selected_index = len - 1;
        } else {
            self.selected_index -= 1;
        }
    }

    pub fn toggle_current(&mut self) {
        match self.current_screen {
            CurrentScreen::Home => match self.home_section {
                HomeSection::Skills => {
                    if let Some(skill) = self.skills.get(self.selected_index) {
                        self.config.toggle_skill(&skill.name);
                        let enabled = self.config.is_skill_enabled(&skill.name);
                        self.message = Some(format!(
                            "Skill {} {}",
                            skill.name,
                            if enabled { "enabled" } else { "disabled" }
                        ));
                    }
                }
                HomeSection::McpServers => {
                    if let Some(server) = self.mcp_servers.get_mut(self.selected_index) {
                        server.status = match server.status {
                            McpStatus::Enabled => McpStatus::Disabled,
                            McpStatus::Disabled => McpStatus::Enabled,
                        };
                    }
                }
            },
            CurrentScreen::Settings => self.start_editing_skills_source(),
            CurrentScreen::Confirmation => {
                self.confirm_apply_yes = !self.confirm_apply_yes;
            }
            _ => {}
        }
    }

    pub fn request_apply(&mut self) {
        self.current_screen = CurrentScreen::Confirmation;
        self.confirm_apply_yes = true;
        self.message = None;
    }

    pub fn execute_apply(&mut self) -> Result<()> {
        let claude_snapshot = capture_claude_config()?;
        let skill_snapshots = capture_skill_links(&self.skills)?;

        match sync_mcp_servers(&self.mcp_servers)
            .and_then(|_| sync_skills(&self.config, &self.skills))
            .and_then(|_| self.config.save())
        {
            Ok(_) => {
                self.current_screen = CurrentScreen::Home;
                self.message = Some("Changes applied successfully".to_string());
                Ok(())
            }
            Err(error) => {
                let rollback_result = restore_claude_config(&claude_snapshot)
                    .and_then(|_| restore_skill_links(&skill_snapshots));
                self.current_screen = CurrentScreen::Home;
                self.message = Some(match rollback_result {
                    Ok(_) => format!("Error: {}", error),
                    Err(rollback_error) => {
                        format!("Error: {}; rollback failed: {}", error, rollback_error)
                    }
                });
                Err(error)
            }
        }
    }

    pub fn confirm_apply(&mut self) -> bool {
        if self.confirm_apply_yes {
            return self.execute_apply().is_ok();
        } else {
            self.cancel_confirmation();
        }

        false
    }

    pub fn cancel_confirmation(&mut self) {
        self.current_screen = CurrentScreen::Home;
        self.message = Some("Apply canceled".to_string());
    }

    pub fn enter_settings(&mut self) {
        self.current_screen = CurrentScreen::Settings;
        self.message = None;
    }

    pub fn exit_settings(&mut self) {
        self.current_screen = CurrentScreen::Home;
    }

    pub fn start_editing_skills_source(&mut self) {
        self.current_screen = CurrentScreen::EditingSkillsSourcePath;
        self.input_buffer = self.config.skills_source_dir.clone();
    }

    pub fn finish_editing_path(&mut self) {
        if self.current_screen != CurrentScreen::EditingSkillsSourcePath {
            return;
        }

        let trimmed = self.input_buffer.trim();
        if trimmed.is_empty() {
            self.message = Some("Skill store path cannot be empty".to_string());
            return;
        }

        let previous_path = self.config.skills_source_dir.clone();
        self.config.skills_source_dir = collapse_tilde(&expand_tilde(trimmed));
        self.input_buffer.clear();
        self.current_screen = CurrentScreen::Settings;
        if let Err(error) = self.config.save().and_then(|_| self.reload_data()) {
            self.config.skills_source_dir = previous_path;
            let rollback_result = self.config.save().and_then(|_| self.reload_data());
            self.message = Some(match rollback_result {
                Ok(_) => format!("Error reloading data: {}", error),
                Err(rollback_error) => {
                    format!(
                        "Error reloading data: {}; rollback failed: {}",
                        error, rollback_error
                    )
                }
            });
        } else {
            self.message = Some("Skill store path updated".to_string());
        }
    }

    pub fn cancel_editing(&mut self) {
        self.input_buffer.clear();
        self.current_screen = CurrentScreen::Settings;
    }

    pub fn handle_input_char(&mut self, c: char) {
        self.input_buffer.push(c);
    }

    pub fn handle_backspace(&mut self) {
        self.input_buffer.pop();
    }

    fn current_item_count(&self) -> usize {
        match self.home_section {
            HomeSection::Skills => self.skills.len(),
            HomeSection::McpServers => self.mcp_servers.len(),
        }
    }

    fn clamp_selection(&mut self) {
        let len = self.current_item_count();
        if len == 0 {
            self.selected_index = 0;
        } else if self.selected_index >= len {
            self.selected_index = len - 1;
        }
    }
}
