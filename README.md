<div align="center">

<img src="apps/rustcord/assets/icon-256.png" width="128" height="128" alt="reddogs">

# reddogs

**A fast, lightweight native Discord desktop client written in Rust — no Electron, no Chromium, low memory usage.**

*Developed by reddogs Team*

[![Language](https://img.shields.io/badge/Rust-native-orange?logo=rust)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe-blue)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/License-PolyForm%20Noncommercial%201.0.0-lightgrey)](#license--attribution)

</div>

---

## Why reddogs?

**reddogs** replaces the heavy Electron/browser stack with a native Rust GUI (`eframe`/`egui`), direct HTTP/Gateway/Voice transport, and tight memory limits so chat, servers, media, themes, plugins, and voice calls run with a fraction of the RAM.

### Highlights

- **Low Memory Footprint** — Tight image/animation texture caches, aggressive TTLs, bounded per-channel message retention, and automatic idle working-set trimming (`mimalloc` + Windows working-set trim).
- **Crystal-Clear Voice & Video Calls** — WebRTC AEC3 echo cancellation, Opus audio, DAVE E2EE voice support, **Voice Activity** and **Push to Talk** input modes, mic test loopback, camera preview, and screen sharing.
- **Voice Channel Management** — Drag and drop members between voice channels in the sidebar or right-click and use **Move to** (`MOVE_MEMBERS`).
- **Full Profile Customization** — Edit Display Name, Pronouns, About Me, Avatar, Nitro Profile Banner, Banner Color, and two-tone Profile Theme Colors with a live profile card preview under **Settings → Profiles**.
- **Built-in Rencord Mod System (15 Native Plugins)** — Native Rust equivalents of popular Vencord & BetterDiscord plugins, toggled directly in **Settings → reddogs → Rencord Plugins**.
- **Vencord / BetterDiscord Themes & QuickCSS** — Apply built-in presets (*Catppuccin Mocha*, *Tokyo Night*, *Dracula*, *Nord*, *Midnight OLED*, *Reddogs Crimson*), load any `.theme.css` URL or local `.css` file, and customize CSS variables live in **Settings → reddogs → Themes**.
- **Rich Desktop Experience** — Server icons and sender avatars on Windows notifications, **Wave to say hi!** button on join messages, OS keyring token storage, QR & credential login, Spam Warnings, and live Request Log.
- **Try Without an Account** — Launch with `--demo` to preview channels, embeds, markdown, themes, and plugins offline.

---

## Built-in Rencord Plugins

Because **reddogs** has no Chromium/JavaScript runtime, plugins are compiled natively in Rust for speed and safety:

| Plugin | What It Does |
| :--- | :--- |
| **MessageLogger** | Keeps deleted messages visible and logs message edit history. |
| **ClearURLs** | Strips tracking query parameters (`utm_*`, `fbclid`, etc.) from outgoing links. |
| **MessageSelect** | Multi-select and copy messages via `Ctrl+Shift+Click`. |
| **SilentTyping** | Suppresses outgoing typing indicators (with per-channel exceptions). |
| **NoReplyMention** | Starts message replies with `@` mention toggled off by default. |
| **TextReplace** | Configurable find-and-replace rules for outgoing messages. |
| **WriteUpperCase** | Auto-capitalizes the first letter of outgoing messages and sentences. |
| **FreeEmojis** | Converts `<:name:id>` / `<a:name:id>` custom emojis into Discord CDN links. |
| **FakeDeafen** | Reports deafened & muted state in voice calls while keeping local audio/mic active (or right-click Deafen). |
| **ReadAllNotificationsButton** | Adds a **Read All** button above the server rail to mark all servers & DMs read at once. |
| **PinDMs** | Locally pins extra Direct Messages to the top of your DM list via right-click. |
| **Translator** | Adds **Translate** to message context menus and shows translations inline. |
| **PermissionsViewer** | Displays a member's resolved server permissions inside their profile popout. |
| **ChannelsPreview** | Hover any text channel in the sidebar to preview recent loaded messages. |
| **BetterAnimations** | Adjusts popout, menu, and modal transition pacing (`0.6x` / `1.0x` / `1.5x`). |

> **Note:** Raw BetterDiscord `.plugin.js` and Vencord `.tsx` files require a browser DOM/React bundle and cannot run as-is; native ports live in `crates/rencord/src/plugins/`.

---

## Project Structure

```text
apps/
  rustcord/   # Main reddogs desktop application & UI
  setup/      # Windows installer / packager / uninstaller
crates/
  discord/    # Discord REST, Gateway, auth, cache, and protocol models
  rencord/    # Native Rencord plugin system & Vencord/BD CSS theme translator
  voice/      # Audio capture/playback, WebRTC AEC3, Opus, DAVE E2EE, screen share
```

---

## Building from Source (Windows)

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (stable MSVC on Windows)
- Visual Studio C++ Build Tools / Windows SDK (required for Win32, WASAPI, and WebRTC/Opus bindings)

### Run in Demo Mode

```powershell
cargo run -p rustcord -- --demo
```

### Build Release Executable (`reddogs.exe`)

```powershell
cargo build --release -p rustcord
Copy-Item target\release\rustcord.exe target\release\reddogs.exe -Force
```

The compiled executable embeds the custom **reddogs** icon and Windows version metadata (`apps/rustcord/rustcord.rc`).

### Run Tests

```powershell
cargo test -p discord -p rencord -p rustcord
```

---

## License & Attribution

This project is licensed under the **PolyForm Noncommercial License 1.0.0**. See [`LICENSE`](LICENSE) for full terms.

- Built on [RustCord](https://github.com/VRonGitHub/RustCord).
- **Required Notice**: `Copyright (c) 2026 VRonGitHub (https://github.com/VRonGitHub/RustCord)`
- Customized and maintained as **reddogs** by **reddogs Team**.
