use anyhow::{Context, Result};
use directories::UserDirs;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub path: PathBuf,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SkillLinkSnapshot {
    target: PathBuf,
    state: SkillLinkState,
}

#[derive(Debug, Clone)]
enum SkillLinkState {
    Missing,
    Managed(PathBuf),
    Other,
}

pub fn list_skills(source_dir: &Path) -> Result<Vec<Skill>> {
    let mut skills = Vec::new();
    if !source_dir.exists() {
        return Ok(skills);
    }

    for entry in fs::read_dir(source_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        if name.starts_with('.') {
            continue;
        }

        let description = read_skill_description(&path.join("SKILL.md"));
        skills.push(Skill {
            name: name.to_string(),
            path,
            description,
        });
    }

    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
}

pub fn sync_skills(config: &crate::config::Config, skills: &[Skill]) -> Result<()> {
    let target_root = claude_skills_dir()?;
    fs::create_dir_all(&target_root).with_context(|| {
        format!(
            "Failed to create Claude skills dir: {}",
            target_root.display()
        )
    })?;

    for skill in skills {
        let target = target_root.join(&skill.name);
        if config.is_skill_enabled(&skill.name) {
            create_symlink(&skill.path, &target)
                .with_context(|| format!("Failed to create symlink for {}", skill.name))?;
        } else {
            remove_symlink(&target)
                .with_context(|| format!("Failed to remove symlink for {}", skill.name))?;
        }
    }

    Ok(())
}

pub fn capture_skill_links(skills: &[Skill]) -> Result<Vec<SkillLinkSnapshot>> {
    let target_root = claude_skills_dir()?;
    let mut snapshots = Vec::with_capacity(skills.len());

    for skill in skills {
        let target = target_root.join(&skill.name);
        snapshots.push(SkillLinkSnapshot {
            state: capture_skill_link_state(&target)?,
            target,
        });
    }

    Ok(snapshots)
}

pub fn restore_skill_links(snapshots: &[SkillLinkSnapshot]) -> Result<()> {
    for snapshot in snapshots {
        match &snapshot.state {
            SkillLinkState::Missing => {
                remove_symlink(&snapshot.target).with_context(|| {
                    format!(
                        "Failed to remove restored skill link: {}",
                        snapshot.target.display()
                    )
                })?;
            }
            SkillLinkState::Managed(source) => {
                create_symlink(source, &snapshot.target).with_context(|| {
                    format!(
                        "Failed to restore skill link: {}",
                        snapshot.target.display()
                    )
                })?;
            }
            SkillLinkState::Other => {}
        }
    }

    Ok(())
}

fn read_skill_description(skill_md_path: &Path) -> Option<String> {
    if !skill_md_path.exists() {
        return None;
    }

    let content = fs::read_to_string(skill_md_path).ok()?;
    for line in content.lines() {
        if let Some(description) = line.trim().strip_prefix("description:") {
            let description = description
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();
            if !description.is_empty() {
                return Some(description);
            }
        }
    }

    None
}

fn claude_skills_dir() -> Result<PathBuf> {
    let user_dirs =
        UserDirs::new().ok_or_else(|| anyhow::anyhow!("Failed to determine home directory"))?;
    Ok(user_dirs.home_dir().join(".claude").join("skills"))
}

fn capture_skill_link_state(target: &Path) -> Result<SkillLinkState> {
    let Ok(metadata) = fs::symlink_metadata(target) else {
        return Ok(SkillLinkState::Missing);
    };

    if !is_link_metadata(target, &metadata) {
        return Ok(SkillLinkState::Other);
    }

    Ok(SkillLinkState::Managed(resolve_link_source(target)?))
}

fn create_symlink(source: &Path, target: &Path) -> Result<()> {
    if source == target {
        return Ok(());
    }

    if let Ok(metadata) = fs::symlink_metadata(target) {
        let is_link;
        #[cfg(windows)]
        {
            is_link =
                metadata.file_type().is_symlink() || junction::exists(target).unwrap_or(false);
        }
        #[cfg(not(windows))]
        {
            is_link = metadata.file_type().is_symlink();
        }

        if is_link {
            #[cfg(unix)]
            fs::remove_file(target)?;

            #[cfg(windows)]
            if metadata.is_dir() {
                fs::remove_dir(target).or_else(|_| fs::remove_file(target))?;
            } else {
                fs::remove_file(target)?;
            }
        } else {
            return Err(anyhow::anyhow!(
                "Target exists and is not a symlink: {}",
                target.display()
            ));
        }
    }

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(source, target)?;
    }

    #[cfg(windows)]
    {
        junction::create(source, target)
            .context("Failed to create directory junction on Windows")?;
    }

    Ok(())
}

fn is_link_metadata(target: &Path, metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        metadata.file_type().is_symlink() || junction::exists(target).unwrap_or(false)
    }

    #[cfg(not(windows))]
    {
        let _ = target;
        metadata.file_type().is_symlink()
    }
}

fn resolve_link_source(target: &Path) -> Result<PathBuf> {
    if let Ok(path) = fs::read_link(target) {
        return Ok(if path.is_absolute() {
            path
        } else {
            target.parent().unwrap_or_else(|| Path::new(".")).join(path)
        });
    }

    fs::canonicalize(target)
        .with_context(|| format!("Failed to resolve link target: {}", target.display()))
}

fn remove_symlink(target: &Path) -> Result<()> {
    let Ok(metadata) = fs::symlink_metadata(target) else {
        return Ok(());
    };

    #[cfg(unix)]
    if metadata.file_type().is_symlink() {
        fs::remove_file(target)?;
    }

    #[cfg(windows)]
    {
        if is_link_metadata(target, &metadata) {
            if metadata.is_dir() {
                fs::remove_dir(target).or_else(|_| fs::remove_file(target))?;
            } else {
                fs::remove_file(target)?;
            }
        }
    }

    Ok(())
}
