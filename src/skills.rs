use anyhow::{Result, Context};
use directories::UserDirs;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub path: PathBuf,
    pub description: Option<String>,
}

pub fn list_skills(source_dir: &Path) -> Result<Vec<Skill>> {
    let mut skills = Vec::new();
    if !source_dir.exists() {
        return Ok(skills);
    }
    
    for entry in fs::read_dir(source_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if !name.starts_with('.') { // ignore hidden dirs
                    let mut description = None;
                    let skill_md_path = path.join("SKILL.md");
                    if skill_md_path.exists() {
                        if let Ok(content) = fs::read_to_string(&skill_md_path) {
                            // Simple parsing for "description: ..."
                            for line in content.lines() {
                                if let Some(desc) = line.trim().strip_prefix("description:") {
                                    let d = desc.trim().trim_matches('"').trim_matches('\'').to_string();
                                    // Remove potential trailing comma or brackets/braces if it's too raw
                                    if !d.is_empty() {
                                        description = Some(d);
                                        break; 
                                    }
                                }
                            }
                        }
                    }
                
                    skills.push(Skill {
                        name: name.to_string(),
                        path,
                        description,
                    });
                }
            }
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
}

pub fn get_tool_skill_path(tool: &str, skill_name: &str) -> Option<PathBuf> {
    let user_dirs = UserDirs::new()?;
    let home = user_dirs.home_dir();
    
    let path = match tool {
        "claude" => home.join(".claude").join("skills").join(skill_name),
        "opencode" => home.join(".config").join("opencode").join("skill").join(skill_name),
        "antigravity" => home.join(".gemini").join("antigravity").join("global_skills").join(skill_name),
        "gemini" => home.join(".gemini").join("skills").join(skill_name),
        "codex" => home.join(".codex").join("skills").join(skill_name),
        _ => return None,
    };
    
    Some(path)
}

pub fn sync_skills(config: &crate::config::Config, skills: &[Skill]) -> Result<()> {
    // For each tool
    for tool in &config.tools {
        // For each skill in source
        for skill in skills {
            let target_path = get_tool_skill_path(tool, &skill.name);
            if let Some(target) = target_path {
                 if config.is_skill_enabled(&skill.name) {
                     // Ensure link exists
                     create_symlink(&skill.path, &target)
                        .with_context(|| format!("Failed to create symlink for {} in {}", skill.name, tool))?;
                 } else {
                     // Ensure link does not exist
                     remove_symlink(&target)
                        .with_context(|| format!("Failed to remove symlink for {} in {}", skill.name, tool))?;
                 }
            }
        }
    }
    Ok(())
}

fn create_symlink(source: &Path, target: &Path) -> Result<()> {
    if target.exists() {
        let is_link;
        #[cfg(windows)]
        {
            is_link = target.is_symlink() || junction::exists(target).unwrap_or(false);
        }
        #[cfg(not(windows))]
        {
            is_link = target.is_symlink();
        }

        if is_link {
             // For simplicity, just remove and recreate if it exists as a link
             // Checking exact target for Junction is slightly complex (read_link might work but need verification)
             
             #[cfg(unix)]
             fs::remove_file(target)?;
             
             #[cfg(windows)]
             if target.is_dir() {
                 fs::remove_dir(target).or_else(|_| fs::remove_file(target))?;
             } else {
                 fs::remove_file(target)?;
             }
        } else {
             // It exists and is not a symlink. 
             // We do NOT want to overwrite real directories/files without warning.
             // For now, we skip and log error? Or just return error?
             return Err(anyhow::anyhow!("Target exists and is not a symlink: {:?}", target));
        }
    }
    
    // Ensure parent dir exists
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(source, target)?;
    }

    #[cfg(windows)]
    {
        // Use NTFS Junction instead of SymlinkDir to avoid Admin privilege requirement
        junction::create(source, target)
            .context("Failed to create directory junction on Windows.")?;
    }
    
    Ok(())
}

fn remove_symlink(target: &Path) -> Result<()> {
    if target.exists() {
        // On Windows, a junction is a directory. On Unix, a symlink is a file (mostly).
        #[cfg(unix)]
        if target.is_symlink() {
            fs::remove_file(target)?;
        }

        #[cfg(windows)]
        {
            // Check if it's a junction or symlink
            if target.is_symlink() || junction::exists(target).unwrap_or(false) {
                // Junctions are removed with remove_dir, symlinks with remove_file (often),
                // but std::fs::remove_dir works for junctions.
                if target.is_dir() {
                     fs::remove_dir(target).or_else(|_| fs::remove_file(target))?;
                } else {
                     fs::remove_file(target)?;
                }
            }
        }
    }
    Ok(())
}
