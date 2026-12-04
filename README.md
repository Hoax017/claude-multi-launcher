<p align="center">
  <a href="https://hoax017.github.io/claude-multi-launcher/"><img src="docs/logo.svg" alt="Claude Launcher logo" width="96" height="96" /></a>
</p>

<h1 align="center">Claude Launcher: run multiple Claude accounts at the same time</h1>

<p align="center">
  Free, open source launcher to use several <strong>Claude Desktop</strong> and <strong>Claude Code</strong> accounts side by side on <strong>Windows</strong>, <strong>macOS</strong> and <strong>Linux</strong>, each in its own isolated profile.
</p>

<p align="center">
  <a href="https://github.com/Hoax017/claude-multi-launcher/releases/latest"><img src="https://img.shields.io/github/v/release/Hoax017/claude-multi-launcher?label=download&color=D97757" alt="Latest release" /></a>
  <a href="https://github.com/Hoax017/claude-multi-launcher/releases"><img src="https://img.shields.io/github/downloads/Hoax017/claude-multi-launcher/total?color=7C3AED" alt="Downloads" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2563EB" alt="Windows, macOS and Linux" />
  <img src="https://img.shields.io/badge/price-free-059669" alt="Free" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-D97706" alt="License: GPL-3.0" /></a>
  <a href="https://github.com/Hoax017/claude-multi-launcher/stargazers"><img src="https://img.shields.io/github/stars/Hoax017/claude-multi-launcher?style=social" alt="GitHub stars" /></a>
</p>

<p align="center">
  <a href="https://hoax017.github.io/claude-multi-launcher/"><strong>Website</strong></a> ·
  <a href="https://github.com/Hoax017/claude-multi-launcher/releases/latest"><strong>Download</strong></a> ·
  <a href="#faq"><strong>FAQ</strong></a>
</p>

<p align="center">
  <img src="docs/screenshots/en/app.webp" alt="Claude Launcher main window with four Claude profiles running side by side" width="820" />
</p>

## Why

Personal, work, client: switching between Claude accounts means logging out and back in every time. Claude Launcher starts the **official** Claude Desktop app and Claude Code CLI with an isolated data folder per profile, so every account stays signed in and several can be open at once. No proxy, no token interception, no subscription.

## Features

- **Several Claude Desktop accounts open at the same time**, each in its own window with its own chats and login.
- **Claude Code per profile**: open a terminal already signed in to the right account through `CLAUDE_CONFIG_DIR`.
- **Terminal command**: type `claude-launcher` in any folder to pick a profile and start Claude Code right there, without leaving the terminal.
- **Usage at a glance**: 5-hour and 7-day usage for every profile.
- **System tray and menu bar**: launch or switch profiles in one click, plus "Switch to next profile".
- **Import an existing account** already signed in on your machine, without logging in again.
- **Shared config**: sync `CLAUDE.md`, MCP servers, skills and commands from a master profile. Authentication stays isolated.
- **Environment variables per profile** (model, proxy, options) for the CLI and the Desktop app.
- **A color and badge per profile**, so you always know which account you are on.
- **Updates in one click**: new versions download and install from the app, with the list of changes. Updates are signed.
- **Lightweight**: built with Tauri and Rust, a few MB, almost no RAM in the background.
- **Private**: no account, no telemetry, no server. The only network calls are the optional update check and download, on GitHub.

<p align="center">
  <img src="docs/screenshots/en/tray.webp" alt="Claude Launcher tray popup listing profiles and their usage" width="480" />
</p>

## Download

| Platform | File |
| --- | --- |
| Windows 10 / 11 (x64) | [Installer (.exe)](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-windows-setup.exe) · [MSI](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-windows.msi) · [Portable](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-windows-portable.exe) |
| macOS (Apple Silicon and Intel) | [Universal DMG](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-macos.dmg) |
| Linux (x64) | [.deb](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-linux.deb) (Debian, Ubuntu) · [.rpm](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-linux.rpm) (Fedora, openSUSE) · [AppImage](https://github.com/Hoax017/claude-multi-launcher/releases/latest/download/Claude-Launcher-linux.AppImage) |

The Windows installer needs no admin rights, and a new version installs over the old one. On macOS the app is not notarized by Apple yet. The quickest install, with no warning at all:

```bash
curl -fsSL https://raw.githubusercontent.com/Hoax017/claude-multi-launcher/main/install.sh | bash
```

With the `.dmg` instead, macOS blocks the first launch: open **System Settings > Privacy & Security** and click **Open Anyway**. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine "/Applications/Claude Launcher.app"`.

On Linux, the `.deb` and `.rpm` packages also install the `claude-launcher` command in `/usr/bin`. The AppImage runs on any distribution: `chmod +x` it, then open it.

After that, new versions install from the app itself (**Install and restart**).

## Terminal command

The installers add `claude-launcher` to your PATH. On macOS and with the AppImage, the app adds it when it starts (removing it in **Settings > Terminal command** keeps it off). Open a new terminal, go to a project folder, then:

```bash
claude-launcher                  # interactive menu: pick or create a profile
claude-launcher start "Work"     # start Claude Code with this profile, here
claude-launcher start Work -- --continue   # extra arguments go to claude
claude-launcher list             # list profiles (--json for scripts)
```

Claude Code runs in the same terminal, signed in to the profile's account, and its exit code is passed back. In the menu, `t` and `b` change the colors and the usage bar style; your choice is remembered. An unknown profile name prints the list of profiles and exits with an error.

## FAQ

**Is it really free?** Yes. No price, no subscription, no hidden paid version.

**Are these the real Claude apps?** Yes. Claude Launcher launches the official Claude Desktop app and Claude Code CLI you already have, with a different data folder per profile.

**Does this comply with Anthropic's terms?** The app runs no proxy and intercepts no token. It only launches the official binary with per-profile environment variables. Each account must be yours and follow its plan's terms.

**What about Linux?** Supported: `.deb`, `.rpm` and AppImage builds are published with every release.

**How do updates work?** The app checks GitHub releases (it can be turned off in Settings). When a new version is out, **Install and restart** downloads it, checks its signature and installs it. **Release notes** shows the list of changes first.

## Development

Requirements: Node.js 20+, `pnpm`, Rust (stable toolchain) and the Tauri v2 system dependencies.

```bash
pnpm install
pnpm tauri dev
pnpm tauri build
```

The terminal command in development:

```bash
pnpm cli -- list
```

Rust backend unit tests:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Issues and pull requests are welcome.

## License

Claude Launcher is free software released under the [GNU General Public License v3.0](LICENSE). You can use, study, share and modify it; modified versions you distribute must stay under the same license.

---

Independent project, not affiliated with Anthropic. Claude is a trademark of Anthropic.
