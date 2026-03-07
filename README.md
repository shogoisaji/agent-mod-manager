# Agent Mod Manager (AMM)

![Build Status](https://github.com/shogoisaji/agent-mod-manager/actions/workflows/ci.yml/badge.svg)
![Release](https://img.shields.io/github/v/release/shogoisaji/agent-mod-manager)

**Agent Mod Manager** is a Terminal User Interface (TUI) tool designed to manage and synchronize "skills" (mods/extensions) for various AI coding assistants.

It acts as a central hub for your AI skills, allowing you to easily toggle them on or off across different tools like Claude Code, OpenCode, and others using simple symlinks.

## Features

- **Centralized Skill Management**: Store all your AI skills in one master directory.
- **Symlink Synchronization**: Automatically creates or removes symlinks in each target tool's configuration directory based on your selection.
- **Cross-Platform**: Works on macOS, Windows, and Linux.
- **TUI Interface**: Simple, keyboard-driven interface to manage your skills efficiently.
- **Settings TUI**: A built-in settings interface to easily configure the source directory, active coding agents, and manage tags.
- **Tagging System**: Organize and filter your skills using tags.
- **Skill Metadata**: Display descriptions for your skills within the TUI by providing a `SKILL.md` file.

## Installation

### Option 1: Quick Install (Recommended)

**macOS / Linux:**

```sh
curl -fsSL https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.ps1 | iex
```

### Option 2: Manual Download

You can download the compiled binaries manually from the [GitHub Releases](https://github.com/shogoisaji/agent-mod-manager/releases) page.

### Option 3: Build from Source

If you have the Rust toolchain installed:

```sh
cargo install --path .
```

## Usage

1.  **Start the application**:
    ```sh
    amm
    ```
2.  **Navigate Lists**: Use `↑` / `↓` arrows or `j` / `k` keys.
3.  **Navigate Tabs**: Use `←` / `→` arrows or `h` / `l` keys.
4.  **Toggle**: Press `Space` to enable or disable a skill.
5.  **Settings**: Press `s` to enter or exit the settings menu.
6.  **Assign Tags**: Press `t` to assign tags to a skill while in the main view.
7.  **Save & Sync**: Press `Enter` to apply changes. This will update the symlinks for all configured tools.
8.  **Quit**: Press `q` or `Esc`.

## Configuration

On the first run, `amm` will create a default configuration file.

**Config Locations:**

- **macOS**: `~/.config/agent-mod-manager/settings.json`
- **Linux**: `~/.config/agent-mod-manager/settings.json` (or your XDG config home)
- **Windows**: `%APPDATA%\agent-mod-manager\settings.json`

**Example `settings.json`:**

```json
{
  "source_dir": "~/.config/agent-mod-manager/skills",
  "tools": ["claude", "opencode", "antigravity", "gemini", "codex"],
  "enabled_skills": ["git-helper", "python-utils"],
  "skill_tags": {
    "git-helper": ["git", "utility"]
  },
  "extra_tags": ["git", "utility", "python"]
}
```

- `source_dir`: The directory where you keep your actual skill files. The default location is inside the configuration directory.
- `tools`: List of AI tools you want to manage.
- `enabled_skills`: (Managed automatically) List of currently enabled skills.
- `skill_tags`: (Managed automatically) Maps skills to their assigned tags.
- `extra_tags`: (Managed automatically) List of custom tags you have created.

### Tag System

You can organize your skills using tags.
- **Creating Tags**: Enter the Settings menu (`s`), navigate to the "Tags" tab (`←`/`→`), select "+ Add New Tag", and enter the tag name.
- **Assigning Tags**: In the Home screen, select a skill and press `t` to assign existing tags to it.
- **Filtering**: In the Home screen, use the left and right arrow keys (`←`/`→`) to navigate through your tags and filter the visible skills.

### Skill Metadata

You can provide a description for your skills that will appear in the TUI next to the skill name.

Inside the directory of a skill, create a file named `SKILL.md`. In this file, you can specify a description using the prefix `description:`.

**Example `SKILL.md`:**

```md
description: "A set of utilities for git operations."
```

## Supported Tools

Currently supports configuration paths for:

- **Claude Code**
- **OpenCode**
- **Antigravity**
- **Gemini**
- **Codex**

_Note: You can customize tool paths in the source code or request support for new tools._

## License

MIT