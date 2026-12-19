pub mod code_editor;
pub mod external_apps;
pub mod extra_apps;
pub mod file_manager;
pub mod js_playground;
pub mod kelogram;
pub mod krome;
pub mod minecraft;
pub mod py_playground;
pub mod settings;
pub mod task_manager;
pub mod terminal;

use eframe::egui::Ui;

use crate::state::{AppKind, AppState, OsEvent, SettingsState, SystemMetrics, WindowSummary};
use crate::theme::Palette;

pub fn render_app(
    ui: &mut Ui,
    kind: AppKind,
    state: &mut AppState,
    settings: &mut SettingsState,
    palette: Palette,
    window_summaries: &[WindowSummary],
    metrics: &SystemMetrics<'_>,
    events: &mut Vec<OsEvent>,
) {
    match (kind, state) {
        (AppKind::Files, AppState::Files(st)) => file_manager::render(ui, st, palette, events),
        (AppKind::VSCode, AppState::CodeEditor(st)) => code_editor::render(ui, st, palette, events),
        (AppKind::Minecraft, AppState::Minecraft(st)) => minecraft::render(ui, st, palette),
        (AppKind::Terminal, AppState::Terminal(st)) => {
            terminal::render(ui, st, palette, window_summaries, events)
        }
        (AppKind::Krome, AppState::Krome(st)) => krome::render(ui, st, palette),
        (AppKind::KeloGram, AppState::KeloGram(st)) => kelogram::render(ui, st, palette, events),
        (AppKind::TaskManager, AppState::TaskManager(st)) => {
            task_manager::render(ui, st, window_summaries, metrics, palette, events)
        }
        (AppKind::Settings, AppState::Settings) => {
            settings::render(ui, settings, palette, window_summaries.len(), events)
        }
        (AppKind::JsPlayground, AppState::JsPlayground(st)) => {
            js_playground::render(ui, st, palette)
        }
        (AppKind::PythonPlayground, AppState::PythonPlayground(st)) => {
            py_playground::render(ui, st, palette)
        }
        (AppKind::Alarm, AppState::Alarm(st)) => {
            extra_apps::render_alarm(ui, st, palette, events)
        }
        (AppKind::Bin, _) => extra_apps::render_bin(ui, metrics.bin_items, palette, events),
        (AppKind::Store, _) => extra_apps::render_store(ui, palette, events),
        (AppKind::Home, _) => {
            extra_apps::render_home(ui, palette, window_summaries.len(), events)
        }
        (AppKind::Movies, AppState::Movies(st)) => extra_apps::render_movies(ui, st, palette),
        (AppKind::Voice, _) => extra_apps::render_voice(ui, palette, events),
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
