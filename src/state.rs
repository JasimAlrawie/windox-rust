use std::collections::HashMap;
use std::time::Instant;

use eframe::egui::{Pos2, Vec2};

use crate::apps::js_playground::JsPlaygroundState;
use crate::apps::kelogram::KeloGramState;
use crate::apps::krome::KromeState;
use crate::apps::py_playground::PyPlaygroundState;
use crate::apps::terminal::TerminalState;
use crate::theme::ThemeKind;

/// All 17 apps in exact order from src/lib/apps.json
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppKind {
    Alarm,
    Bin,
    Files,
    Home,
    Krome,
    Movies,
    Store,
    Terminal,
    Voice,
    KeloGram,
    TaskManager,
    VSCode,
    Minecraft,
    RedAlert2,
    Settings,
    PythonPlayground,
    JsPlayground,
}

impl AppKind {
    pub const ALL: [AppKind; 17] = [
        AppKind::Alarm,
        AppKind::Bin,
        AppKind::Files,
        AppKind::Home,
        AppKind::Krome,
        AppKind::Movies,
        AppKind::Store,
        AppKind::Terminal,
        AppKind::Voice,
        AppKind::KeloGram,
        AppKind::TaskManager,
        AppKind::VSCode,
        AppKind::Minecraft,
        AppKind::RedAlert2,
        AppKind::Settings,
        AppKind::PythonPlayground,
        AppKind::JsPlayground,
    ];

    /// Pinned desktop icons matching src/main.svelte
    pub const DESKTOP_ICONS: [AppKind; 4] = [
        AppKind::Store,
        AppKind::Minecraft,
        AppKind::Settings,
        AppKind::RedAlert2,
    ];

    /// Display label in Start Menu & Desktop icons (matches apps.json)
    pub fn app_name(self) -> &'static str {
        match self {
            AppKind::Alarm => "Alarm",
            AppKind::Bin => "Bin",
            AppKind::Files => "Files",
            AppKind::Home => "Home",
            AppKind::Krome => "Krome",
            AppKind::Movies => "Movies",
            AppKind::Store => "Store",
            AppKind::Terminal => "Terminal",
            AppKind::Voice => "Voice",
            AppKind::KeloGram => "KeloGram",
            AppKind::TaskManager => "Task Manager",
            AppKind::VSCode => "VSCode",
            AppKind::Minecraft => "Minecraft",
            AppKind::RedAlert2 => "RedAlert 2",
            AppKind::Settings => "Settings",
            AppKind::PythonPlayground => "python playground",
            AppKind::JsPlayground => "Javascript playground",
        }
    }

    /// Window title bar text (matches <AppWrapper title="..."> in each Svelte app)
    pub fn window_title(self) -> &'static str {
        match self {
            AppKind::Alarm => "Alarm",
            AppKind::Bin => "Bin",
            AppKind::Files => "File Explorer",
            AppKind::Home => "Home",
            AppKind::Krome => "Krome",
            AppKind::Movies => "Movies",
            AppKind::Store => "Store",
            AppKind::Terminal => "Terminal",
            AppKind::Voice => "Voice",
            AppKind::KeloGram => "KeloGram",
            AppKind::TaskManager => "Task Manager",
            AppKind::VSCode => "VScode",
            AppKind::Minecraft => "Minecraft",
            AppKind::RedAlert2 => "RedAlert 2",
            AppKind::Settings => "Settings",
            AppKind::PythonPlayground => "Python Playground",
            AppKind::JsPlayground => "Javascript Playground",
        }
    }

    pub fn from_name(input: &str) -> Option<Self> {
        let lower = input.trim().to_ascii_lowercase();
        for &kind in &Self::ALL {
            if kind.app_name().to_ascii_lowercase() == lower
                || kind.window_title().to_ascii_lowercase() == lower
            {
                return Some(kind);
            }
        }
        None
    }
}

pub enum AppState {
    Empty,
    Terminal(TerminalState),
    Krome(KromeState),
    KeloGram(KeloGramState),
    TaskManager { selected_pid: Option<u32> },
    JsPlayground(JsPlaygroundState),
    PythonPlayground(PyPlaygroundState),
    Settings,
}

impl AppState {
    pub fn new(kind: AppKind, pid: u32) -> Self {
        match kind {
            AppKind::Terminal => AppState::Terminal(TerminalState::new(pid)),
            AppKind::Krome => AppState::Krome(KromeState::new()),
            AppKind::KeloGram => AppState::KeloGram(KeloGramState::default()),
            AppKind::TaskManager => AppState::TaskManager { selected_pid: None },
            AppKind::JsPlayground => AppState::JsPlayground(JsPlaygroundState::default()),
            AppKind::PythonPlayground => AppState::PythonPlayground(PyPlaygroundState::default()),
            AppKind::Settings => AppState::Settings,
            _ => AppState::Empty,
        }
    }
}

pub struct WindowInstance {
    pub pid: u32,
    pub kind: AppKind,
    pub pos: Pos2,
    pub size: Vec2,
    pub saved_pos: Pos2,
    pub saved_size: Vec2,
    pub minimized: bool,
    pub maximized: bool,
    pub open_time: Instant,
    pub state: AppState,
}

pub struct Notification {
    pub id: u64,
    pub title: String,
    pub content: String,
    pub created_at: Instant,
}

pub struct SettingsState {
    pub watermark: bool,
    pub debug_mode: bool,
    pub theme: ThemeKind,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            watermark: true,
            debug_mode: true,
            theme: ThemeKind::Default,
        }
    }
}

pub struct ContextMenuState {
    pub visible: bool,
    pub pos: Pos2,
    pub target_app: Option<AppKind>,
}

impl Default for ContextMenuState {
    fn default() -> Self {
        Self {
            visible: false,
            pos: Pos2::ZERO,
            target_app: None,
        }
    }
}

/// Custom OS events mirroring src/utils.js `eve` bus
#[derive(Debug, Clone)]
pub enum OsEvent {
    RunApp { name: String },
    KillApp { pid_arg: String },
    ShowApp { pid: u32 },
    PushNoti { title: String, content: String },
    ToggleDebug,
    Custom { name: String, details: HashMap<String, String> },
}

pub struct WindowSummary {
    pub pid: u32,
    pub name: String,
}
