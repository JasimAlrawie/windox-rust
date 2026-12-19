# Windox 3.0 (GPUI Edition)

A modern, GPU-accelerated native Rust desktop OS environment built on **GPUI `0.3.0`** + **`gpui_platform 0.3.0`**. All dead code has been removed, every asset is embedded via `AssetSource` (`include_bytes!`), and the UI has been redesigned with a sleek dark glassmorphic aesthetic.

## Highlights
- **GPUI `0.3.0` Rendering**: Hardware-accelerated GPU UI (DirectX 11 on Windows, Metal on macOS, WGPU/Wayland/X11 on Linux) with a Tailwind-inspired fluent layout engine.
- **Modern UI Revamp**:
  - Floating pill-shaped dock with active-window highlight, Start launcher button, `Full (F11)` toggle, and live `12h`/`24h` clock.
  - Spotlight-style centered Start Menu with instant keyboard search (`Escape` to close, `Enter` to launch top match).
  - Rounded floating windows (`12px`) with focus accent border, drop shadows, draggable title bars, minimize/maximize/close pills, and optional `PID` debug badge.
  - Two modern themes: **Obsidian Violet** and **Night Owl**, plus 7 embedded wallpapers (`Auto`, `Mystery`, `Stormy`, `Berry`, `Dreamy`, `Misty`, `Peachy`, `Fizzy`).
- **Built-in Apps (17)**: File Explorer (real disk browsing, create file/folder, open text files in Code Editor), Multi-tab Code Editor (`Ctrl+S` save, line numbers, language detection), Terminal v3 (real filesystem + OS commands, colored logs, history), playable 2D Minecraft sandbox (`WASD`/Arrows/Space, click to break/place, 9-slot hotbar, Day/Night, New World), Task Manager (`Processes` + `Performance`), Settings, Alarm (stopwatch + timer), Recycle Bin (`Restore` / `Empty Bin`), Store, Home dashboard, Krome HTTP preview, Python & JS Playgrounds, Movies, Voice, KeloGram, and RedAlert 2 launcher.

## Building for Windows 64-bit
Push this folder to GitHub—`.github/workflows/build-windows.yml` runs on `windows-latest`, installs latest stable Rust, builds `x86_64-pc-windows-msvc` in release mode, and uploads `windox.exe` + `windox-windows-x64.zip`.

Local build:
```bash
cargo build --release --target x86_64-pc-windows-msvc
```
