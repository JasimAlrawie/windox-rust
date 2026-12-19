use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

use eframe::egui::{Pos2, Vec2};

use crate::apps::code_editor::CodeEditorState;
use crate::apps::extra_apps::{AlarmState, MoviesState};
use crate::apps::file_manager::FileManagerState;
use crate::apps::js_playground::JsPlaygroundState;
use crate::apps::kelogram::KeloGramState;
use crate::apps::krome::KromeState;
use crate::apps::minecraft::MinecraftState;
use crate::apps::py_playground::PyPlaygroundState;
use crate::apps::task_manager::TaskManagerState;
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
    pub const DESKTOP_ICONS: [AppKind; 6] = [
        AppKind::Files,
        AppKind::VSCode,
        AppKind::Terminal,
        AppKind::Minecraft,
        AppKind::Store,
        AppKind::Settings,
    ];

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
            AppKind::VSCode => "VSCode",
            AppKind::Minecraft => "Minecraft",
            AppKind::RedAlert2 => "RedAlert 2",
            AppKind::Settings => "Settings",
            AppKind::PythonPlayground => "Python Playground",
            AppKind::JsPlayground => "Javascript Playground",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            AppKind::Alarm => "Stopwatch & countdown timer with sound alert",
            AppKind::Bin => "Recycle bin for deleted files from File Explorer",
            AppKind::Files => "Browse, create, open, and manage real files",
            AppKind::Home => "Windox dashboard and quick launcher",
            AppKind::Krome => "HTTP web viewer with browser launch",
            AppKind::Movies => "Open local videos or media URLs",
            AppKind::Store => "Catalog of all built-in Windox apps",
            AppKind::Terminal => "Enhanced shell with filesystem & OS commands",
            AppKind::Voice => "Sound effect tester & audio controls",
            AppKind::KeloGram => "Messaging client login interface",
            AppKind::TaskManager => "Process manager & live performance monitor",
            AppKind::VSCode => "Multi-tab native code editor",
            AppKind::Minecraft => "Playable 2D block sandbox game",
            AppKind::RedAlert2 => "Launch Emupedia Red Alert 2",
            AppKind::Settings => "Themes, wallpapers, fullscreen, audio & more",
            AppKind::PythonPlayground => "Write and execute Python scripts locally",
            AppKind::JsPlayground => "Write and execute JavaScript via Node.js",
        }
    }

    pub fn default_size(self) -> Vec2 {
        match self {
            AppKind::Minecraft => Vec2::new(780.0, 500.0),
            AppKind::VSCode => Vec2::new(780.0, 500.0),
            AppKind::Files => Vec2::new(720.0, 460.0),
            AppKind::TaskManager => Vec2::new(660.0, 440.0),
            AppKind::Terminal => Vec2::new(680.0, 420.0),
            AppKind::Settings => Vec2::new(580.0, 470.0),
            AppKind::Store => Vec2::new(680.0, 440.0),
            AppKind::Home => Vec2::new(640.0, 420.0),
            _ => Vec2::new(600.0, 400.0),
        }
    }

    pub fn from_name(input: &str) -> Option<Self> {
        let lower = input.trim().to_ascii_lowercase();
        if lower == "editor" || lower == "code" {
            return Some(AppKind::VSCode);
        }
        if lower == "explorer" || lower == "file explorer" {
            return Some(AppKind::Files);
        }
        if lower == "taskmgr" {
            return Some(AppKind::TaskManager);
        }
        if lower == "mc" {
            return Some(AppKind::Minecraft);
        }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperKind {
    Auto,
    Mystery,
    Stormy,
    Berry,
    Dreamy,
    Misty,
    Peachy,
    Fizzy,
}

impl WallpaperKind {
    pub const ALL: [WallpaperKind; 8] = [
        WallpaperKind::Auto,
        WallpaperKind::Mystery,
        WallpaperKind::Stormy,
        WallpaperKind::Berry,
        WallpaperKind::Dreamy,
        WallpaperKind::Misty,
        WallpaperKind::Peachy,
        WallpaperKind::Fizzy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WallpaperKind::Auto => "Auto (Theme)",
            WallpaperKind::Mystery => "Mystery",
            WallpaperKind::Stormy => "Stormy",
            WallpaperKind::Berry => "Berry",
            WallpaperKind::Dreamy => "Dreamy",
            WallpaperKind::Misty => "Misty",
            WallpaperKind::Peachy => "Peachy",
            WallpaperKind::Fizzy => "Fizzy",
        }
    }
}

pub enum AppState {
    Empty,
    Files(FileManagerState),
    CodeEditor(CodeEditorState),
    Minecraft(MinecraftState),
    Terminal(TerminalState),
    Krome(KromeState),
    KeloGram(KeloGramState),
    TaskManager(TaskManagerState),
    JsPlayground(JsPlaygroundState),
    PythonPlayground(PyPlaygroundState),
    Alarm(AlarmState),
    Movies(MoviesState),
    Settings,
}

impl AppState {
    pub fn new(kind: AppKind, pid: u32) -> Self {
        match kind {
            AppKind::Files => AppState::Files(FileManagerState::new()),
            AppKind::VSCode => AppState::CodeEditor(CodeEditorState::new()),
            AppKind::Minecraft => AppState::Minecraft(MinecraftState::new()),
            AppKind::Terminal => AppState::Terminal(TerminalState::new(pid)),
            AppKind::Krome => AppState::Krome(KromeState::new()),
            AppKind::KeloGram => AppState::KeloGram(KeloGramState::default()),
            AppKind::TaskManager => AppState::TaskManager(TaskManagerState::default()),
            AppKind::JsPlayground => AppState::JsPlayground(JsPlaygroundState::default()),
            AppKind::PythonPlayground => AppState::PythonPlayground(PyPlaygroundState::default()),
            AppKind::Alarm => AppState::Alarm(AlarmState::default()),
            AppKind::Movies => AppState::Movies(MoviesState::default()),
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

#[derive(Debug, Clone)]
pub struct RecycleItem {
    pub name: String,
    pub original_path: PathBuf,
    pub is_dir: bool,
}

pub struct SettingsState {
    pub watermark: bool,
    pub debug_mode: bool,
    pub theme: ThemeKind,
    pub wallpaper: WallpaperKind,
    pub fullscreen: bool,
    pub sound_enabled: bool,
    pub clock_24h: bool,
    pub show_desktop_icons: bool,
    pub window_opacity: f32,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            watermark: true,
            debug_mode: false,
            theme: ThemeKind::Default,
            wallpaper: WallpaperKind::Auto,
            fullscreen: false,
            sound_enabled: true,
            clock_24h: false,
            show_desktop_icons: true,
            window_opacity: 0.96,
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

#[derive(Debug, Clone)]
pub enum OsEvent {
    RunApp { name: String },
    OpenInEditor { path: PathBuf },
    KillApp { pid_arg: String },
    KillAll,
    ShowApp { pid: u32 },
    MinimizeApp { pid: u32 },
    RestoreApp { pid: u32 },
    PushNoti { title: String, content: String },
    ToggleDebug,
    ToggleFullscreen,
    SetFullscreen(bool),
    SetTheme(ThemeKind),
    MoveToBin { path: PathBuf },
    RestoreFromBin { index: usize },
    EmptyBin,
    Custom { name: String, details: HashMap<String, String> },
}

pub struct WindowSummary {
    pub pid: u32,
    pub name: String,
    pub title: String,
    pub minimized: bool,
    pub maximized: bool,
    pub width: f32,
    pub height: f32,
    pub uptime_secs: u64,
}

pub struct SystemMetrics<'a> {
    pub fps_history: &'a [f32],
    pub current_fps: f32,
    pub uptime_secs: u64,
    pub bin_items: &'a [RecycleItem],
    pub clock_24h: bool,
}
