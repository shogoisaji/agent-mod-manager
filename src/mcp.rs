use anyhow::{anyhow, Context, Result};
use directories::UserDirs;
use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStatus {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone)]
pub struct McpServer {
    pub name: String,
    pub description: Option<String>,
    pub config: Value,
    pub status: McpStatus,
}

#[derive(Debug, Clone)]
pub struct ClaudeConfigSnapshot {
    existed: bool,
    content: Option<String>,
}

pub fn list_mcp_servers(configured_servers: &Map<String, Value>) -> Result<Vec<McpServer>> {
    let claude_servers = load_claude_mcp_servers()?;
    let mut servers = Vec::new();

    for (name, value) in configured_servers {
        let description = value
            .as_object()
            .and_then(|object| object.get("description"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);

        servers.push(McpServer {
            name: name.clone(),
            description,
            config: unwrap_config(value.clone())?,
            status: if claude_servers.contains_key(name) {
                McpStatus::Enabled
            } else {
                McpStatus::Disabled
            },
        });
    }

    servers.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(servers)
}

pub fn sync_mcp_servers(servers: &[McpServer]) -> Result<()> {
    let mut root = load_claude_root()?;
    let mut applied = match root.remove("mcpServers") {
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err(anyhow!(
                "Claude config field `mcpServers` must be a JSON object"
            ))
        }
        None => Map::new(),
    };

    for server in servers {
        if server.status == McpStatus::Enabled {
            applied.insert(server.name.clone(), server.config.clone());
        } else {
            applied.remove(&server.name);
        }
    }

    root.insert("mcpServers".to_string(), Value::Object(applied));
    save_claude_root(root)
}

pub fn merge_mcp_servers_into_claude(servers: &Map<String, Value>) -> Result<()> {
    if servers.is_empty() {
        return Ok(());
    }

    let mut root = load_claude_root()?;
    let mut applied = match root.remove("mcpServers") {
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err(anyhow!(
                "Claude config field `mcpServers` must be a JSON object"
            ))
        }
        None => Map::new(),
    };

    for (name, value) in servers {
        if applied.contains_key(name) {
            continue;
        }

        applied.insert(name.clone(), unwrap_config(value.clone())?);
    }

    root.insert("mcpServers".to_string(), Value::Object(applied));
    save_claude_root(root)
}

pub fn load_claude_mcp_servers() -> Result<Map<String, Value>> {
    let mut root = load_claude_root()?;
    match root.remove("mcpServers") {
        Some(Value::Object(map)) => Ok(map),
        Some(_) => Err(anyhow!(
            "Claude config field `mcpServers` must be a JSON object"
        )),
        None => Ok(Map::new()),
    }
}

pub fn capture_claude_config() -> Result<ClaudeConfigSnapshot> {
    let settings_path = claude_config_path()?;
    if !settings_path.exists() {
        return Ok(ClaudeConfigSnapshot {
            existed: false,
            content: None,
        });
    }

    let content = fs::read_to_string(&settings_path)
        .with_context(|| format!("Failed to read Claude config: {}", settings_path.display()))?;

    Ok(ClaudeConfigSnapshot {
        existed: true,
        content: Some(content),
    })
}

pub fn restore_claude_config(snapshot: &ClaudeConfigSnapshot) -> Result<()> {
    let settings_path = claude_config_path()?;
    if snapshot.existed {
        if let Some(parent) = settings_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = snapshot.content.as_deref().unwrap_or("{}");
        fs::write(&settings_path, content).with_context(|| {
            format!(
                "Failed to restore Claude config: {}",
                settings_path.display()
            )
        })?;
    } else if settings_path.exists() {
        fs::remove_file(&settings_path).with_context(|| {
            format!(
                "Failed to remove Claude config: {}",
                settings_path.display()
            )
        })?;
    }

    Ok(())
}

fn unwrap_config(value: Value) -> Result<Value> {
    let Value::Object(mut object) = value else {
        return Err(anyhow!("MCP definition must be a JSON object"));
    };

    let config = if let Some(config) = object.remove("config") {
        config
    } else {
        object.remove("name");
        object.remove("description");
        Value::Object(object)
    };

    if !config.is_object() {
        return Err(anyhow!("MCP config must be a JSON object"));
    }

    Ok(config)
}

fn load_claude_root() -> Result<Map<String, Value>> {
    let settings_path = claude_config_path()?;
    if !settings_path.exists() {
        return Ok(Map::new());
    }

    let content = fs::read_to_string(&settings_path)
        .with_context(|| format!("Failed to read Claude config: {}", settings_path.display()))?;
    let value: Value = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse Claude config: {}", settings_path.display()))?;

    match value {
        Value::Object(map) => Ok(map),
        _ => Err(anyhow!("Claude config root must be a JSON object")),
    }
}

fn save_claude_root(root: Map<String, Value>) -> Result<()> {
    let settings_path = claude_config_path()?;
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(&Value::Object(root))?;
    fs::write(&settings_path, content)
        .with_context(|| format!("Failed to write Claude config: {}", settings_path.display()))?;
    Ok(())
}

fn claude_config_path() -> Result<PathBuf> {
    let user_dirs = UserDirs::new().ok_or_else(|| anyhow!("Failed to determine home directory"))?;
    Ok(user_dirs.home_dir().join(".claude.json"))
}
