use anyhow::{Context, Result};
use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub source_dir: String,  // Stored as ~/... format
    pub tools: Vec<String>,
    pub enabled_skills: Vec<String>,
    #[serde(default)]
    pub skill_tags: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub extra_tags: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        // Updated Logic:
        // macOS: Force ~/.config/agent-mod-manager/skills (User Preference)
        // Windows/Linux: Use standard XDG/AppData paths via ProjectDirs
        let default_source_dir = if cfg!(target_os = "macos") {
             "~/.config/agent-mod-manager/skills".to_string()
        } else if let Some(proj_dirs) = directories::ProjectDirs::from("", "", "agent-mod-manager") {
            let path = proj_dirs.config_dir().join("skills");
            collapse_tilde(&path)
        } else {
            "~/agent-mod-manager/skills".to_string()
        };

        Self {
            source_dir: default_source_dir,
            tools: vec![
                "claude".to_string(),
                "opencode".to_string(),
                "antigravity".to_string(),
                "gemini".to_string(),
                "codex".to_string(),
            ],
            enabled_skills: Vec::new(),
            skill_tags: HashMap::new(),
            extra_tags: Vec::new(),
        }
    }
}

/// Expand ~ to home directory
pub fn expand_tilde(path: &str) -> PathBuf {
    if path.starts_with("~/") {
        if let Some(user_dirs) = UserDirs::new() {
            return user_dirs.home_dir().join(&path[2..]);
        }
    } else if path == "~" {
        if let Some(user_dirs) = UserDirs::new() {
            return user_dirs.home_dir().to_path_buf();
        }
    }
    PathBuf::from(path)
}

/// Collapse home directory to ~
pub fn collapse_tilde(path: &PathBuf) -> String {
    if let Some(user_dirs) = UserDirs::new() {
        let home = user_dirs.home_dir();
        if let Ok(relative) = path.strip_prefix(home) {
            return format!("~/{}", relative.display());
        }
    }
    path.to_string_lossy().to_string()
}

impl Config {
    pub fn get_config_dir() -> Result<PathBuf> {
        if cfg!(target_os = "macos") {
            if let Some(user_dirs) = UserDirs::new() {
                return Ok(user_dirs.home_dir().join(".config").join("agent-mod-manager"));
            }
        }
        
        let proj_dirs = directories::ProjectDirs::from("", "", "agent-mod-manager")
             .ok_or_else(|| anyhow::anyhow!("Failed to determine project directories"))?;
        Ok(proj_dirs.config_dir().to_path_buf())
    }

    pub fn load() -> Result<Self> {
        let config_dir = Self::get_config_dir()?;
        let config_path = config_dir.join("settings.json");

        if !config_path.exists() {
            // Check for legacy/alternative locations only if main one is missing
            // But with the new change, macOS main IS ~/.config, so no conflict there.
            
            let config = Self::default();
            config.save().context("Failed to create default config file")?;
            return Ok(config);
        }

        let content = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;
        let config: Config = serde_json::from_str(&content)
            .context("Failed to parse config file")?;
            
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let config_dir = Self::get_config_dir()?;
        
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)
                .context("Failed to create config directory")?;
        }
        
        let config_path = config_dir.join("settings.json");
        let content = serde_json::to_string_pretty(self)?;
        fs::write(config_path, content)
            .context("Failed to write config file")?;
        Ok(())
    }
    
    /// Get source_dir as expanded PathBuf
    pub fn get_source_dir(&self) -> PathBuf {
        expand_tilde(&self.source_dir)
    }
    
    /// Set source_dir from PathBuf (will collapse to tilde notation)
    pub fn set_source_dir(&mut self, path: PathBuf) {
        self.source_dir = collapse_tilde(&path);
    }
    
    pub fn is_skill_enabled(&self, skill_name: &str) -> bool {
        self.enabled_skills.iter().any(|s| s == skill_name)
    }
    
    pub fn toggle_skill(&mut self, skill_name: &str) {
        if let Some(index) = self.enabled_skills.iter().position(|s| s == skill_name) {
            self.enabled_skills.remove(index);
        } else {
            self.enabled_skills.push(skill_name.to_string());
        }
    }

    pub fn get_tags_for_skill(&self, skill_name: &str) -> Vec<String> {
        self.skill_tags.get(skill_name).cloned().unwrap_or_default()
    }

    pub fn set_tags_for_skill(&mut self, skill_name: &str, tags: Vec<String>) {
        if tags.is_empty() {
            self.skill_tags.remove(skill_name);
        } else {
            self.skill_tags.insert(skill_name.to_string(), tags);
        }
    }
    
    pub fn add_extra_tag(&mut self, tag: String) {
        if !tag.trim().is_empty() && !self.extra_tags.contains(&tag) {
            self.extra_tags.push(tag);
        }
    }
    
    pub fn get_all_unique_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self.skill_tags.values()
            .flatten()
            .cloned()
            .collect();
        // Add extra persistent tags
        tags.extend(self.extra_tags.clone());
        
        tags.sort();
        tags.dedup();
        tags
    }
}

