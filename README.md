# Agent Mod Manager (AMM)

<div align="center">

![Build Status](https://github.com/shogoisaji/agent-mod-manager/actions/workflows/ci.yml/badge.svg)
![Release](https://img.shields.io/github/v/release/shogoisaji/agent-mod-manager)
![License](https://img.shields.io/github/license/shogoisaji/agent-mod-manager)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)

**A powerful TUI tool to manage and synchronize AI coding assistant skills**

[Features](#features) • [Installation](#installation) • [Usage](#usage) • [Configuration](#configuration) • [Contributing](#contributing)

</div>

---

## 📖 Overview

**Agent Mod Manager (AMM)** is a Terminal User Interface (TUI) tool designed to manage and synchronize "skills" (mods/extensions) for various AI coding assistants. It acts as a central hub for your AI skills, allowing you to easily toggle them on or off across different tools like Claude Code, OpenCode, and others using simple symlinks.

### 🎯 Why AMM?

- **Unified Management**: Control all your AI assistant skills from one place
- **Instant Sync**: Changes are immediately reflected across all configured tools via symlinks
- **Platform Agnostic**: Works seamlessly on macOS, Linux, and Windows
- **Keyboard-Driven**: Fast, efficient navigation designed for power users

---

## ✨ Features

<details>
<summary><strong>📦 Centralized Skill Management</strong></summary>

Store all your AI skills in one master directory. No more scattered configuration files across multiple tools.
</details>

<details>
<summary><strong>🔗 Symlink Synchronization</strong></summary>

Automatically creates or removes symlinks in each target tool's configuration directory based on your selection. Clean and efficient.
</details>

<details>
<summary><strong>🌍 Cross-Platform Support</strong></summary>

Works on macOS, Windows, and Linux with consistent behavior across platforms.
</details>

<details>
<summary><strong>⌨️ TUI Interface</strong></summary>

Simple, keyboard-driven interface inspired by vim-style navigation for maximum efficiency.
</details>

---

## 📸 Screenshots

> **Note:** Screenshots will be added soon. This is a placeholder for the demo.

<!-- TODO: Add actual screenshots
### Main Interface
![Main Interface](screenshots/main.png)

### Skill Toggle
![Toggle Skill](screenshots/toggle.png)

### Configuration
![Configuration](screenshots/config.png)
-->

---

## 🚀 Installation

### Option 1: Quick Install (Recommended)

**macOS / Linux:**

```bash
curl -fsSL https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/shogoisaji/agent-mod-manager/main/install.ps1 | iex
```

### Option 2: Manual Download

Download precompiled binaries from the [GitHub Releases](https://github.com/shogoisaji/agent-mod-manager/releases) page.

### Option 3: Build from Source

If you have the Rust toolchain installed:

```bash
# Install via cargo
cargo install --path .

# Or build manually
cargo build --release
```

**Requirements:**
- Rust 1.70 or higher
- Cargo

---

## 📖 Usage

### Quick Start

1. **Launch the application:**
   ```bash
   amm
   ```

2. **Navigate** through skills:
   - `↑` / `↓` or `j` / `k` - Move up/down

3. **Toggle** skills on/off:
   - `Space` - Enable/disable selected skill

4. **Save & Sync** changes:
   - `Enter` - Apply changes and update symlinks

5. **Quit**:
   - `q` or `Esc` - Exit application

### Key Reference

| Key | Action |
|-----|--------|
| `↑` / `k` | Move up |
| `↓` / `j` | Move down |
| `Space` | Toggle skill |
| `Enter` | Save & sync |
| `q` / `Esc` | Quit |

---

## ⚙️ Configuration

On the first run, `amm` creates a default configuration file.

### Config Locations

| Platform | Path |
|----------|------|
| **macOS / Linux** | `~/.config/agent-mod-manager/settings.json` |
| **Windows** | `%APPDATA%\agent-mod-manager\settings.json` |

### Configuration File

**Example `settings.json`:**

```json
{
  "_comment": "Default path varies by OS",
  "_macos_linux": "~/.config/agent-mod-manager/skills",
  "_windows": "%APPDATA%\\agent-mod-manager\\skills",

  "source_dir": "~/.config/agent-mod-manager/skills",

  "tools": ["claude", "opencode", "antigravity", "codex"],
  "enabled_skills": ["git-helper", "python-utils"]
}
```

### Configuration Options

| Option | Type | Description |
|--------|------|-------------|
| `source_dir` | string | Directory containing your skill files |
| `tools` | array | List of AI tools to manage |
| `enabled_skills` | array | *(Auto-managed)* Currently enabled skills |

---

## 🛠️ Supported Tools

Currently supports configuration paths for:

| Tool | Description |
|------|-------------|
| **Claude Code** | Anthropic's Claude coding assistant |
| **OpenCode** | OpenAI-powered coding assistant |
| **Antigravity** | AI development tool |
| **Codex** | OpenAI Codex integration |

> **Note:** You can customize tool paths in the source code or [request support](../../issues) for new tools.

---

## 🤝 Contributing

Contributions are welcome! Here's how you can help:

### Reporting Issues

- [Bug Reports](../../issues/new?template=bug_report.md)
- [Feature Requests](../../issues/new?template=feature_request.md)

### Development

1. Fork the repository
2. Create a feature branch:
   ```bash
   git checkout -b feature/amazing-feature
   ```
3. Make your changes
4. Run tests:
   ```bash
   cargo test
   ```
5. Commit your changes:
   ```bash
   git commit -m "Add amazing feature"
   ```
6. Push to the branch:
   ```bash
   git push origin feature/amazing-feature
   ```
7. Open a Pull Request

### Development Setup

```bash
# Clone the repository
git clone https://github.com/shogoisaji/agent-mod-manager.git
cd agent-mod-manager

# Install dependencies
cargo build

# Run tests
cargo test

# Run locally
cargo run
```

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- TUI powered by various Rust ecosystem libraries
- Inspired by the need for better AI assistant tool management

---

## 📞 Support

- 📧 [Issues](../../issues)
- 💬 [Discussions](../../discussions)
- 📖 [Documentation](https://github.com/shogoisaji/agent-mod-manager/wiki)

---

<div align="center">

**⭐ Star this repo if it helped you!**

Made with ❤️ by [shogoisaji](https://github.com/shogoisaji)

</div>
