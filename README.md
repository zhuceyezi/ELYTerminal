# ELYTerminal

[![Release](https://img.shields.io/github/v/release/ELY-Open-Source/ELYTerminal?style=flat-square&color=24292f)](https://github.com/ELY-Open-Source/ELYTerminal/releases/latest)
[![License](https://img.shields.io/badge/license-MIT-3da639?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.100-dea584?style=flat-square)](https://www.rust-lang.org)
[![GPUI](https://img.shields.io/badge/GPUI-0.3-5b4cff?style=flat-square)](https://crates.io/crates/gpui-pre)
[![Ely](https://img.shields.io/badge/Ely-components-6d28d9?style=flat-square)](https://github.com/ELY-Open-Source/Ely-GPUI-Components)
[![alacritty](https://img.shields.io/badge/alacritty-0.26-f46d01?style=flat-square)](https://github.com/alacritty/alacritty)

English / [中文](README_zh.md)

A terminal for macOS, Windows and Linux, in Rust on GPUI and Ely components. Sessions sit on the left, the terminal in the middle, Git or Files on the right. Every setting has a control in the settings window.

Linux window-reuse fork on the `linux-window-reuse` branch, based on upstream v0.2.9. The `main` branch remains available for upstream synchronization. See [UPSTREAM.md](UPSTREAM.md) for preserving history and merging upstream updates.

## Linux window reuse

On Linux, launching ELYTerminal again adds a session to the most recently active terminal window.
The first invocation owns a socket in a private directory under `XDG_RUNTIME_DIR`.
An invocation waits for the owner to create its session and reports a failed launch to stderr.
Windows and macOS keep their existing startup behavior.

A first launch without an explicit folder, command or title restores the saved sessions when enabled.
Sessions from all terminal windows are saved together and restored into one window, preserving groups, pane layouts and each session’s focused pane.
The first non-empty saved window supplies the selected session; window positions are not restored separately.
An explicit folder, command or title neither restores nor overwrites saved sessions for that owner process.
Later launches reuse the owner without loading the saved sessions again.

```sh
elyterminal                                      # restore, or a session in the caller's directory
elyterminal --working-directory '/path/to/folder' # an explicit directory
elyterminal --new-window                         # a separate window\nelyterminal -T "Build" /path/to/project           # a named session in the active window
elyterminal -e htop                               # a program in the reused window
elyterminal -e 'printf hello; sleep 5'             # one string runs through /bin/sh -c
```

`--workdir` and `--directory` are aliases for `--working-directory`; each accepts `=PATH` too.
With `-e` or `--command`, multiple arguments name a program and its literal arguments.
The program's exit closes its session. The in-window new-session shortcut still follows Settings › Terminal › Start in.
Desktop activation tokens travel with each request, so KDE Wayland can raise the existing window.
The desktop entry and Dolphin can call the binary directly; no fish startup hook is required.

## Detachable sessions

Drag a session row from the left sidebar beyond any edge of its window to give
that live session a window of its own. The process, output history, working
directory and session name stay with it. When the source loses its last
session, its old window closes after the move. Press Escape before crossing the edge to cancel;
releasing inside the window keeps the session there. The close button and
in-place rename field keep their existing behavior.


## Install

A [release on GitHub](https://github.com/ELY-Open-Source/ELYTerminal/releases) carries builds for each platform.

- macOS 11 or later, Apple silicon: open `ELYTerminal-VERSION.dmg` and drag ELYTerminal into Applications. The app is signed with Developer ID and notarized. With Homebrew: `brew install --cask ely-open-source/tap/elyterminal`.
- Windows 10 or later, x86_64, or Windows 11 on ARM64: run the installer, `ELYTerminal-VERSION-windows-x86_64-setup.exe` or `-windows-aarch64-setup.exe`, or unzip `ELYTerminal-VERSION-windows-x86_64.zip`, or `-windows-aarch64.zip`, and run `elyterminal.exe`, the zip's other files kept beside it. With winget, once Microsoft's catalog holds it: `winget install ELYOpenSource.ELYTerminal`. It is unsigned; SmartScreen and Defender are told apart in [Windows](docs/en_us/install.md#windows).
- Linux, x86_64: [packages](docs/en_us/install.md).

## What it does

- Sessions sit on the left, the terminal in the middle, Git or Files on the right.
- Shell integration for zsh, bash, fish and PowerShell, so Files and Git follow the session's folder.
- A session splits into panes, right or down, each its own terminal; a drag resizes them and a key swaps them.
- Sessions gather in named groups and open again at the next start.
- Profiles beside +: your own command lines, and the shells this system holds, WSL distributions and Git Bash among them.
- Ely peeks over the window's edge and follows the session you are in.
- Every shortcut can be changed, and `elyterminal ctl` lets scripts and agents list, read and type into the running sessions, once Settings turns it on.
- Images through kitty's graphics protocol, animations too, and the clipboard through kitty's OSC 5522, which asks you before a program reads what it holds, unless you allowed that program for the session or it answers a paste.
- Background opacity from 0% and blur on macOS, Windows, Wayland and X11, and Mica on Windows 11; a background picture under the terminal or the whole window, sized, placed and tiled as CSS does, with a gradient over it, its own opacity and a mask.

The rest is in [docs/en_us/features.md](docs/en_us/features.md).

## Keys

Settings › Shortcuts lists them all, as this platform binds them. The table is in [docs/en_us/keys.md](docs/en_us/keys.md).

## Settings

The settings window saves each change at once to `settings.json` in the platform's config folder:

- macOS: `~/Library/Application Support/ELYTerminal/settings.json`
- Linux: `$XDG_CONFIG_HOME/ELYTerminal/settings.json`, else `~/.config/ELYTerminal/settings.json`
- Windows: `%APPDATA%\ELYTerminal\settings.json`

To keep settings with the app, create a folder named `data` beside the executable: ELYTerminal then keeps `settings.json`, saved sessions and its shell-integration scripts there instead of in the platform's config and data folders. The update download cache stays in the platform's cache folder; see [docs/en_us/install.md](docs/en_us/install.md#portable-data-folder) for macOS, Linux and removal details.

A file that does not parse, or holds a value out of range, stops the start with an error naming the file and the field. The app never overwrites it.

Settings › General › Language shows the interface in English or 简体中文.

Settings › General checks for a newer release at start and once a day, or at once with Check now; a newer one shows Update, which downloads and installs it in the app, its SHA-256 checked, then Restart. The check and the download run `curl`, which macOS and Windows ship.

## Build

Rust 1.100.1, which `rust-toolchain.toml` pins; rustup installs it on the first build.

```sh
cargo run --release
```

Release scripts, Linux libraries and the log are in [docs/en_us/develop.md](docs/en_us/develop.md).

## License

MIT, in `LICENSE`. Box drawing and key encoding follow Ghostty's code, MIT, in `LICENSE-GHOSTTY`. The theme files come from iTerm2-Color-Schemes, MIT, with its license in `assets/themes`. JetBrains Mono and its Nerd Font build are under the SIL Open Font License, in `assets/fonts`. The compound text decoder's tables come from libX11, under SunSoft's and Bruno Haible's notice, in `vendor/xim-ctext/tables/LICENSE`. Microsoft's ConPTY, `conpty.dll` and `OpenConsole.exe`, is MIT, in `vendor/conpty/LICENSE`.
