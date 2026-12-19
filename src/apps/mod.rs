pub mod external_apps;
pub mod js_playground;
pub mod kelogram;
pub mod krome;
pub mod py_playground;
pub mod settings;
pub mod task_manager;
pub mod terminal;

use eframe::egui::Ui;

use crate::state::{AppKind, AppState, OsEvent, SettingsState, WindowSummary};
use crate::theme::Palette;

pub fn render_app(
    ui: &mut Ui,
    kind: AppKind,
    state: &mut AppState,
    settings: &mut SettingsState,
    palette: Palette,
    window_summaries: &[WindowSummary],
    events: &mut Vec<OsEvent>,
) {
    match (kind, state) {
        (AppKind::Terminal, AppState::Terminal(st)) => terminal::render(ui, st, palette, events),
        (AppKind::Krome, AppState::Krome(st)) => krome::render(ui, st, palette),
        (AppKind::KeloGram, AppState::KeloGram(st)) => kelogram::render(ui, st, palette, events),
        (AppKind::TaskManager, AppState::TaskManager { selected_pid }) => {
            task_manager::render(ui, selected_pid, window_summaries, palette, events)
        }
        (AppKind::Settings, AppState::Settings) => settings::render(ui, settings, palette),
        (AppKind::JsPlayground, AppState::JsPlayground(st)) => {
            js_playground::render(ui, st, palette)
        }
        (AppKind::PythonPlayground, AppState::PythonPlayground(st)) => {
            py_playground::render(ui, st, palette)
        }
        (AppKind::VSCode, _) => external_apps::render_launcher(
            ui,
            "VS Code",
            "https://vscode.dev/",
            "Opens vscode.dev in your default browser.",
            palette,
        ),
        (AppKind::Minecraft, _) => external_apps::render_launcher(
            ui,
            "Minecraft Classic",
            "http://classic.minecraft.net",
            "Opens Minecraft Classic in your default browser.",
            palette,
        ),
        (AppKind::RedAlert2, _) => external_apps::render_launcher(
            ui,
            "RedAlert 2",
            "https://emupedia.net/emupedia-game-ra2/",
            "Opens Emupedia Red Alert 2 in your default browser.",
            palette,
        ),
        _ => external_apps::render_empty(ui, kind, palette),
    }
}
