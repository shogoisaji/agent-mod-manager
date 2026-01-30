use crate::config::Config;
use crate::skills::{Skill, list_skills, sync_skills};
use anyhow::Result;
use std::collections::HashSet;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum CurrentScreen {
    Home,
    Settings,
    EditingSourcePath,
    AddingTag,
    SelectingTags,
    Confirmation,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum SettingsTab {
    Source,
    Tools,
    Tabs,
}

impl SettingsTab {
    fn next(&self) -> Self {
        match self {
            SettingsTab::Source => SettingsTab::Tools,
            SettingsTab::Tools => SettingsTab::Tabs,
            SettingsTab::Tabs => SettingsTab::Source,
        }
    }
    
    fn prev(&self) -> Self {
        match self {
            SettingsTab::Source => SettingsTab::Tabs,
            SettingsTab::Tools => SettingsTab::Source,
            SettingsTab::Tabs => SettingsTab::Tools,
        }
    }
}

pub struct App {
    pub config: Config,
    pub skills: Vec<Skill>,
    pub filtered_skills: Vec<Skill>,
    
    pub selected_index: usize,
    pub message: Option<String>,
    
    // Navigation
    pub current_screen: CurrentScreen,
    pub available_tabs: Vec<String>, // Includes ALL
    pub current_home_tab_index: usize,
    
    pub settings_tab: SettingsTab,
    pub settings_tool_index: usize,
    pub settings_tab_list_index: usize,
    
    // Tag Selection State
    pub all_known_tags: Vec<String>, // For selection list
    pub selected_tags_indices: HashSet<usize>, // Selected indices in all_known_tags
    pub selecting_tag_index: usize, // Cursor in the popup list
    
    // Input
    pub input_buffer: String,
    pub editing_skill_index: Option<usize>,
    
    pub confirmation_selection: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let skills = list_skills(&config.get_source_dir()).unwrap_or_default();
        let mut app = Self {
            config,
            skills: skills.clone(),
            filtered_skills: skills,
            selected_index: 0,
            message: None,
            current_screen: CurrentScreen::Home,
            available_tabs: vec!["ALL".to_string()],
            current_home_tab_index: 0,
            settings_tab: SettingsTab::Source,
            settings_tool_index: 0,
            settings_tab_list_index: 0,
            input_buffer: String::new(),
            editing_skill_index: None,
            all_known_tags: Vec::new(),
            selected_tags_indices: HashSet::new(),
            selecting_tag_index: 0,
            confirmation_selection: true,
        };
        app.refresh_tabs(); 
        Ok(app)
    }
    
    pub fn refresh_tabs(&mut self) {
        let mut tags = self.config.get_all_unique_tags();
        let mut tabs = vec!["ALL".to_string()];
        tabs.append(&mut tags);
        self.available_tabs = tabs;
        
        if self.current_home_tab_index >= self.available_tabs.len() {
            self.current_home_tab_index = 0;
        }
        self.filter_skills();
    }
    
    pub fn filter_skills(&mut self) {
        if self.current_home_tab_index == 0 {
            self.filtered_skills = self.skills.clone();
        } else {
            let tag = &self.available_tabs[self.current_home_tab_index];
            self.filtered_skills = self.skills.iter()
                .filter(|s| self.config.get_tags_for_skill(&s.name).contains(tag))
                .cloned()
                .collect();
        }
        if self.selected_index >= self.filtered_skills.len() && !self.filtered_skills.is_empty() {
             self.selected_index = self.filtered_skills.len() - 1;
        }
    }
    
    pub fn reload_skills(&mut self) -> Result<()> {
        self.skills = list_skills(&self.config.get_source_dir()).unwrap_or_default();
        self.refresh_tabs();
        Ok(())
    }
    
    // --- Navigation ---
    
    pub fn next_home_tab(&mut self) {
        if self.current_home_tab_index < self.available_tabs.len() - 1 {
            self.current_home_tab_index += 1;
        } else {
            self.current_home_tab_index = 0;
        }
        self.selected_index = 0;
        self.filter_skills();
    }
    
    pub fn prev_home_tab(&mut self) {
        if self.current_home_tab_index > 0 {
            self.current_home_tab_index -= 1;
        } else {
            self.current_home_tab_index = self.available_tabs.len() - 1;
        }
        self.selected_index = 0;
        self.filter_skills();
    }
    
    pub fn next_settings_tab(&mut self) {
        self.settings_tab = self.settings_tab.next();
        self.settings_tool_index = 0;
        self.settings_tab_list_index = 0;
    }
    
    pub fn prev_settings_tab(&mut self) {
        self.settings_tab = self.settings_tab.prev();
        self.settings_tool_index = 0;
        self.settings_tab_list_index = 0;
    }
    
    pub fn next_item(&mut self) {
        match self.current_screen {
            CurrentScreen::Home => {
                 if self.filtered_skills.is_empty() { return; }
                 if self.selected_index < self.filtered_skills.len() - 1 {
                     self.selected_index += 1;
                 } else {
                     self.selected_index = 0;
                 }
            },
            CurrentScreen::Settings => {
                match self.settings_tab {
                    SettingsTab::Source => {}, 
                    SettingsTab::Tools => {
                         let tool_count = 5;
                         if self.settings_tool_index < tool_count - 1 {
                             self.settings_tool_index += 1;
                         } else {
                             self.settings_tool_index = 0;
                         }
                    },
                    SettingsTab::Tabs => {
                        let tags = self.config.get_all_unique_tags(); // Get REAL tags, excluding ALL
                        let limit = tags.len(); // List + Add button
                        if self.settings_tab_list_index < limit {
                            self.settings_tab_list_index += 1;
                        } else {
                            self.settings_tab_list_index = 0;
                        }
                    }
                }
            },
            CurrentScreen::SelectingTags => {
                if !self.all_known_tags.is_empty() {
                    if self.selecting_tag_index < self.all_known_tags.len() - 1 {
                        self.selecting_tag_index += 1;
                    } else {
                        self.selecting_tag_index = 0;
                    }
                }
            },
            _ => {}
        }
    }
    
    pub fn prev_item(&mut self) {
        match self.current_screen {
            CurrentScreen::Home => {
                 if self.filtered_skills.is_empty() { return; }
                 if self.selected_index > 0 {
                     self.selected_index -= 1;
                 } else {
                     self.selected_index = self.filtered_skills.len() - 1;
                 }
            },
            CurrentScreen::Settings => {
                 match self.settings_tab {
                    SettingsTab::Source => {},
                    SettingsTab::Tools => {
                        let tool_count = 5;
                        if self.settings_tool_index > 0 {
                            self.settings_tool_index -= 1;
                        } else {
                            self.settings_tool_index = tool_count - 1;
                        }
                    },
                    SettingsTab::Tabs => {
                        let tags = self.config.get_all_unique_tags();
                        let limit = tags.len();
                        if self.settings_tab_list_index > 0 {
                            self.settings_tab_list_index -= 1;
                        } else {
                            self.settings_tab_list_index = limit;
                        }
                    }
                }
            },
            CurrentScreen::SelectingTags => {
                if !self.all_known_tags.is_empty() {
                    if self.selecting_tag_index > 0 {
                        self.selecting_tag_index -= 1;
                    } else {
                        self.selecting_tag_index = self.all_known_tags.len() - 1;
                    }
                }
            },
            _ => {}
        }
    }
    
    // --- Actions ---
    
    pub fn toggle_current(&mut self) {
        if self.current_screen == CurrentScreen::Home {
            if let Some(skill) = self.filtered_skills.get(self.selected_index) {
                self.config.toggle_skill(&skill.name);
            }
        } else if self.current_screen == CurrentScreen::Settings {
            match self.settings_tab {
                SettingsTab::Source => {
                     self.start_editing_source();
                },
                SettingsTab::Tools => {
                     let supported = vec!["claude", "opencode", "antigravity", "gemini", "codex"];
                     if let Some(tool) = supported.get(self.settings_tool_index) {
                         let tool_str = tool.to_string();
                         if self.config.tools.contains(&tool_str) {
                             self.config.tools.retain(|t| t != &tool_str);
                         } else {
                             self.config.tools.push(tool_str);
                         }
                     }
                },
                SettingsTab::Tabs => {
                    let tags = self.config.get_all_unique_tags();
                    if self.settings_tab_list_index == tags.len() {
                        self.start_adding_tag();
                    }
                }
            }
        } else if self.current_screen == CurrentScreen::SelectingTags {
            if self.selected_tags_indices.contains(&self.selecting_tag_index) {
                self.selected_tags_indices.remove(&self.selecting_tag_index);
            } else {
                self.selected_tags_indices.insert(self.selecting_tag_index);
            }
        }
    }
    
    pub fn execute_apply(&mut self) {
        match sync_skills(&self.config, &self.skills) {
            Ok(_) => {
                if let Err(e) = self.config.save() {
                     self.message = Some(format!("Applied but failed to save config: {}", e));
                } else {
                     self.message = Some("Changes applied successfully".to_string());
                }
            }
            Err(e) => {
                self.message = Some(format!("Error: {}", e));
            }
        }
    }

    pub fn request_apply(&mut self) {
        self.confirmation_selection = true; // Default to Yes
        self.current_screen = CurrentScreen::Confirmation;
    }

    pub fn confirm_action(&mut self) {
        if self.confirmation_selection {
            self.execute_apply();
        }
        self.current_screen = CurrentScreen::Home;
    }
    
    pub fn cancel_confirmation(&mut self) {
        self.current_screen = CurrentScreen::Home;
    }

    pub fn toggle_confirmation(&mut self) {
        self.confirmation_selection = !self.confirmation_selection;
    }
    
    // --- Input Modes ---
    
    pub fn enter_settings(&mut self) {
        self.current_screen = CurrentScreen::Settings;
        self.settings_tab = SettingsTab::Source; 
        self.message = None;
    }
    
    pub fn exit_settings(&mut self) {
        self.current_screen = CurrentScreen::Home;
        if let Err(e) = self.reload_skills() {
            self.message = Some(format!("Error reloading skills: {}", e));
        }
        let _ = self.config.save();
    }
    
    pub fn start_editing_source(&mut self) {
        self.current_screen = CurrentScreen::EditingSourcePath;
        self.input_buffer = self.config.source_dir.clone();
    }
    
    pub fn finish_editing_source(&mut self) {
        self.config.source_dir = self.input_buffer.clone();
        self.current_screen = CurrentScreen::Settings;
        self.input_buffer.clear();
    }
    
    pub fn start_selecting_tags(&mut self) {
        if let Some(skill) = self.filtered_skills.get(self.selected_index) {
            if let Some(real_idx) = self.skills.iter().position(|s| s.name == skill.name) {
                self.editing_skill_index = Some(real_idx);
                self.all_known_tags = self.config.get_all_unique_tags();
                let current_skill_tags = self.config.get_tags_for_skill(&skill.name);
                
                self.selected_tags_indices.clear();
                for (i, tag) in self.all_known_tags.iter().enumerate() {
                    if current_skill_tags.contains(tag) {
                        self.selected_tags_indices.insert(i);
                    }
                }
                
                self.selecting_tag_index = 0;
                self.current_screen = CurrentScreen::SelectingTags;
            }
        }
    }
    
    pub fn finish_selecting_tags(&mut self) {
        if let Some(idx) = self.editing_skill_index {
            if let Some(skill) = self.skills.get(idx).cloned() { // Clone to avoid borrow conflict
                let mut new_tags = Vec::new();
                for i in &self.selected_tags_indices {
                    if let Some(tag) = self.all_known_tags.get(*i) {
                        new_tags.push(tag.clone());
                    }
                }
                new_tags.sort(); // Sort for consistency
                self.config.set_tags_for_skill(&skill.name, new_tags);
                self.refresh_tabs();
            }
        }
        self.current_screen = CurrentScreen::Home;
        self.editing_skill_index = None;
        self.selected_tags_indices.clear();
        self.all_known_tags.clear();
    }
    
    pub fn start_adding_tag(&mut self) {
        self.current_screen = CurrentScreen::AddingTag;
        self.input_buffer.clear();
    }
    
    pub fn finish_adding_tag(&mut self) {
        let tag = self.input_buffer.trim().to_string();
        if !tag.is_empty() {
            self.config.add_extra_tag(tag);
            self.refresh_tabs();
        }
        self.current_screen = CurrentScreen::Settings;
        self.input_buffer.clear();
    }
    
    pub fn cancel_editing(&mut self) {
        if self.current_screen == CurrentScreen::EditingSourcePath || self.current_screen == CurrentScreen::AddingTag {
            self.current_screen = CurrentScreen::Settings;
        } else {
            self.current_screen = CurrentScreen::Home;
        }
        self.input_buffer.clear();
        self.editing_skill_index = None;
    }
    
    pub fn handle_input_char(&mut self, c: char) {
        self.input_buffer.push(c);
    }
    
    pub fn handle_backspace(&mut self) {
        self.input_buffer.pop();
    }
}
