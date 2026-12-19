# Windox (Native Rust Edition)

A 1:1 native Rust rewrite of the **Windox** Svelte desktop web application using `eframe`/`egui` (`0.29`). All original assets (Ubuntu/UbuntuMono fonts, wallpapers, sounds, logo, and all 17 app SVG icons) are embedded directly into the executable via `include_bytes!`, producing a single standalone Windows 64-bit binary (`windox.exe`).

## What's Included

- **OS Shell & Window Manager** (`src/app.rs`): Boot screen with pulsing logo glow & startup audio, wallpapers (`Mystery.png` / `Stormy.jpg`), desktop grid with 4 pinned apps (`Store`, `Minecraft`, `Settings`, `RedAlert 2`), `Activate Windox` watermark, draggable/resizable/minimizable/maximizable/closable windows with animated title bars and optional `PID` badge, bottom taskbar with live 12-hour clock, Start Menu with live search filter across all 17 apps, right-click Context Menu (`open`, `remove`, `properties`), and Notification Center with audio & 5s auto-dismiss.
- **Themes** (`src/theme.rs`): Exact `Default` and `Night-Owl` palettes from `src/lib/sass/theme.scss`.
- **All 17 Apps** (`src/apps/`):
  - **Terminal**: All 13 commands (`help`, `kill`, `get-pid`, `eval`, `echo`, `exit`, `clear`, `toggle-debug`, `run`, `dispatch`, `curl`, `def`, `vars`), `$var` substitution, quoted args, `ArrowUp`/`ArrowDown` history, and background HTTP `curl`.
  - **Task Manager**: Process list (`Name`, `PID`), selection highlight, `Terminate` button.
  - **Settings**: `Watermark` toggle, `Debug Mode` toggle, `theme` dropdown (`Default`, `Night-Owl`).
  - **Krome**: Navigation bar (`home`, back, forward, URL bar), live HTTP fetch preview, and `Open` in system browser button.
  - **KeloGram**: Icon, heading, `Username`/`Password` inputs (masked), `LOGIN`/`Register` buttons.
  - **Javascript playground**: Night-Owl editor with default snippet and `Run` button (executes via local `node` if installed).
  - **python playground**: Editor with `Run` button (executes via local `python`/`python3` if installed) and `Open PyScript REPL` launcher.
  - **VSCode, Minecraft, RedAlert 2**: Native browser launchers pointing to the original iframe URLs.
  - **Alarm, Bin, File Explorer, Home, Movies, Store, Voice**: Empty window shells matching the original Svelte source.

## Building Locally (Windows 64-bit)

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

The standalone executable will be generated at:
`target/x86_64-pc-windows-msvc/release/windox.exe`

## GitHub Actions (Automated Windows 64-bit Build)

Push this folder to a GitHub repository. The included workflow at `.github/workflows/build-windows.yml` runs on `windows-latest`, builds the optimized release `windox.exe` for `x86_64-pc-windows-msvc`, uploads both `windox.exe` and `windox-windows-x64.zip` as build artifacts, and automatically attaches them to a GitHub Release when pushing a `v*` tag.
