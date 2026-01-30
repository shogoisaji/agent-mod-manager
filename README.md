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
2.  **Navigate**: Use `↑` / `↓` arrows or `j` / `k` keys.
3.  **Toggle**: Press `Space` to enable or disable a skill.
4.  **Save & Sync**: Press `Enter` to apply changes. This will update the symlinks for all configured tools.
5.  **Quit**: Press `q` or `Esc`.

## Configuration

On the first run, `amm` will create a default configuration file.

**Config Locations:**

- **macOS / Linux**: `~/.config/agent-mod-manager/settings.json`
- **Windows**: `%APPDATA%\agent-mod-manager\settings.json`

**Example `settings.json`:**

```json
{
  // Default path varies by OS:
  // macOS / Linux: "~/.config/agent-mod-manager/skills"
  // Windows:       "%APPDATA%\\agent-mod-manager\\skills"
  "source_dir": "~/.config/agent-mod-manager/skills",

  "tools": ["claude", "opencode", "antigravity", "codex"],
  "enabled_skills": ["git-helper", "python-utils"]
}
```

- `source_dir`: The directory where you keep your actual skill files. The default location is inside the configuration directory.
- `tools`: List of AI tools you want to manage.
- `enabled_skills`: (Managed automatically) List of currently enabled skills.

## Supported Tools

Currently supports configuration paths for:

- **Claude Code**
- **OpenCode**
- **Antigravity**
- **Codex**

_Note: You can customize tool paths in the source code or request support for new tools._

## License

MIT
