# Agent Mod Manager

A terminal user interface (TUI) tool to manage skills for various AI coding assistants (Claude Code, OpenCode, Antigravity, Codex).

## Features

- **Centralized Management**: Keep all your skills in one source directory.
- **Symlink syncing**: Automatically creates or removes symlinks in each tool's configuration directory.
- **TUI Interface**: Easy to use checklist interface to enable/disable skills.

## Configuration

The configuration file is located at `~/.config/agent-mod-manager/settings.json`.
It is automatically created on first run.

```json
{
  "source_dir": "~/agent-mod-manager/skills",
  "tools": ["claude", "opencode", "antigravity", "codex"],
  "enabled_skills": []
}
```

## Usage

1. Run the application: `cargo run`
2. Use **Up/Down** or **j/k** to navigate.
3. Use **Space** to toggle a skill.
4. Use **Enter** to apply changes (sync symlinks).
5. Press **q** to quit.

## Requirements

- Rust toolchain
