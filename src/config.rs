use anyhow::{Context, Result};
use directories::UserDirs;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    #[serde(default = "Config::default_skills_source_dir", alias = "source_dir")]
    pub skills_source_dir: String,
    #[serde(default)]
    pub enabled_skills: Vec<String>,
    #[serde(
        default = "Config::default_mcp_servers_store",
        alias = "mcp_server_store",
        alias = "mcpServers"
    )]
    pub mcp_servers_store: Map<String, Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skills_source_dir: Self::default_skills_source_dir(),
            enabled_skills: Vec::new(),
            mcp_servers_store: Self::default_mcp_servers_store(),
        }
    }
}

impl Config {
    pub fn default_skills_source_dir() -> String {
        "~/.config/amm/skill-store".to_string()
    }

    fn default_mcp_servers_store() -> Map<String, Value> {
        Map::new()
    }

    pub fn get_config_dir() -> Result<PathBuf> {
        let user_dirs =
            UserDirs::new().ok_or_else(|| anyhow::anyhow!("Failed to determine home directory"))?;
        Ok(user_dirs.home_dir().join(".config").join("amm"))
    }

    pub fn config_path() -> Result<PathBuf> {
        Ok(Self::get_config_dir()?.join("settings.json"))
    }

    fn legacy_config_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(user_dirs) = UserDirs::new() {
            paths.push(
                user_dirs
                    .home_dir()
                    .join(".claude")
                    .join("amm")
                    .join("settings.json"),
            );
            paths.push(
                user_dirs
                    .home_dir()
                    .join(".config")
                    .join("agent-mod-manager")
                    .join("settings.json"),
            );
        }
        paths
    }

    fn load_from_path(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to deserialize config file: {}", path.display()))
    }

    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        if config_path.exists() {
            let config = Self::load_from_path(&config_path)?;
            config.ensure_managed_storage_exists()?;
            return Ok(config);
        }

        for legacy_path in Self::legacy_config_paths() {
            if legacy_path.exists() {
                let config = Self::load_from_path(&legacy_path)?;
                config.ensure_managed_storage_exists()?;
                config
                    .save()
                    .context("Failed to migrate legacy config file")?;
                return Ok(config);
            }
        }

        let config = Self::default();
        config.ensure_managed_storage_exists()?;
        config
            .save()
            .context("Failed to create default config file")?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        self.ensure_managed_storage_exists()?;

        let config_dir = Self::get_config_dir()?;
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir).with_context(|| {
                format!(
                    "Failed to create config directory: {}",
                    config_dir.display()
                )
            })?;
        }

        let config_path = config_dir.join("settings.json");
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&config_path, content)
            .with_context(|| format!("Failed to write config file: {}", config_path.display()))?;
        Ok(())
    }

    pub fn get_skills_source_dir(&self) -> PathBuf {
        expand_tilde(&self.skills_source_dir)
    }

    pub fn get_mcp_servers(&self) -> Map<String, Value> {
        self.mcp_servers_store.clone()
    }

    pub fn is_skill_enabled(&self, skill_name: &str) -> bool {
        self.enabled_skills.iter().any(|skill| skill == skill_name)
    }

    pub fn toggle_skill(&mut self, skill_name: &str) {
        if let Some(index) = self
            .enabled_skills
            .iter()
            .position(|skill| skill == skill_name)
        {
            self.enabled_skills.remove(index);
        } else {
            self.enabled_skills.push(skill_name.to_string());
        }
    }

    fn ensure_managed_storage_exists(&self) -> Result<()> {
        let config_dir = Self::get_config_dir()?;
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir).with_context(|| {
                format!(
                    "Failed to create config directory: {}",
                    config_dir.display()
                )
            })?;
        }

        let skills_dir = self.get_skills_source_dir();
        if !skills_dir.exists() {
            fs::create_dir_all(&skills_dir).with_context(|| {
                format!("Failed to create skill store: {}", skills_dir.display())
            })?;
        }

        Ok(())
    }
}
pub fn expand_tilde(path: &str) -> PathBuf {
    if path == "~" {
        if let Some(user_dirs) = UserDirs::new() {
            return user_dirs.home_dir().to_path_buf();
        }
    }

    if let Some(stripped) = path.strip_prefix("~/") {
        if let Some(user_dirs) = UserDirs::new() {
            return user_dirs.home_dir().join(stripped);
        }
    }

    PathBuf::from(path)
}

pub fn collapse_tilde(path: &Path) -> String {
    if let Some(user_dirs) = UserDirs::new() {
        let home = user_dirs.home_dir();
        if let Ok(relative) = path.strip_prefix(home) {
            return format!("~/{}", relative.display());
        }
    }

    path.to_string_lossy().to_string()
}
