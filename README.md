# Agent Mod Manager (AMM)

![Build Status](https://github.com/shogoisaji/agent-mod-manager/actions/workflows/ci.yml/badge.svg)
![Release](https://img.shields.io/github/v/release/shogoisaji/agent-mod-manager)

**Agent Mod Manager** is a Terminal User Interface (TUI) for managing **Claude Code** agent skills and MCP servers.

AMM stores skill configuration in `~/.config/amm/settings.json`, then applies the selected items into Claude Code's live locations:

- Skills -> `~/.claude/skills`
- MCP server list source -> `~/.config/amm/settings.json` (`mcp_servers_store`)
- MCP apply target -> `~/.claude.json` (`mcpServers`)

Unmanaged keys in `~/.claude.json` are preserved.

## Features

- Claude Code only
- Skill store directory: `~/.config/amm/skill-store`
- MCP server list is read from `~/.config/amm/settings.json`
- MCP enabled state is applied to `~/.claude.json`
- Apply skills and MCP servers from one TUI

## Installation

### Option 1: Quick Install

**macOS / Linux:**

```sh
curl -fsSL https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.ps1 | iex
```

### Option 2: Build from Source

```sh
cargo install --path .
```

## Usage

1. Start the application:

```sh
 amm
```

2. Switch between `Skills` and `MCP Servers` with `←` / `→`.
3. Move with `↑` / `↓` or `j` / `k`.
4. Toggle the current item with `Space`.
5. Press `Enter` to open confirm, then choose `Yes` / `No`. On `Yes`, changes are applied and AMM exits.
6. Open settings with `s` to change the skill store path.

## Managed Paths

On first run, AMM creates:

- Config: `~/.config/amm/settings.json`
- Skill store: `~/.config/amm/skill-store/`

Claude Code target paths:

- Skills target: `~/.claude/skills`
- MCP target: `~/.claude.json`

## Config Example

```json
{
  "skills_source_dir": "~/.config/amm/skill-store",
  "enabled_skills": ["app-orchestrator", "skill-creator"],
  "mcp_servers_store": {}
}
```

## Skill Store Format

Place one skill directory per skill inside `~/.config/amm/skill-store`.

Example:

```text
~/.config/amm/skill-store/
  git-helper/
    SKILL.md
  rust-reviewer/
    SKILL.md
```

## MCP Location

Manage MCP servers directly in `~/.claude.json`.

Display rules in the TUI:

- `●` = server currently present in `~/.claude.json`

Example:

```json
{
  "mcp_servers_store": {
    "maestro": {
      "command": "maestro",
      "args": ["mcp"]
    }
  }
}
```

## License

MIT
