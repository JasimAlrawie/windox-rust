use std::path::PathBuf;
use std::time::Instant;

use crate::theme::ThemeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppKind {
    Files,
    VSCode,
    Terminal,
    Minecraft,
    TaskManager,
    Settings,
    Krome,
    Store,
    Home,
    Alarm,
    Bin,
    Movies,
    Voice,
    KeloGram,
    RedAlert2,
    PythonPlayground,
    JsPlayground,
}

impl AppKind {
    pub const ALL: [AppKind; 17] = [
        AppKind::Files,
        AppKind::VSCode,
        AppKind::Terminal,
        AppKind::Minecraft,
        AppKind::TaskManager,
        AppKind::Settings,
        AppKind::Krome,
        AppKind::Store,
        AppKind::Home,
        AppKind::Alarm,
        AppKind::Bin,
        AppKind::Movies,
        AppKind::Voice,
        AppKind::KeloGram,
        AppKind::RedAlert2,
        AppKind::PythonPlayground,
        AppKind::JsPlayground,
    ];

    pub const DESKTOP_ICONS: [AppKind; 6] = [
        AppKind::Files,
        AppKind::VSCode,
        AppKind::Terminal,
        AppKind::Minecraft,
        AppKind::Store,
        AppKind::Settings,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AppKind::Files => "Files",
            AppKind::VSCode => "Code Editor",
            AppKind::Terminal => "Terminal",
            AppKind::Minecraft => "Minecraft",
            AppKind::TaskManager => "Task Manager",
            AppKind::Settings => "Settings",
            AppKind::Krome => "Krome",
            AppKind::Store => "Store",
            AppKind::Home => "Home",
            AppKind::Alarm => "Alarm",
            AppKind::Bin => "Bin",
            AppKind::Movies => "Movies",
            AppKind::Voice => "Voice",
            AppKind::KeloGram => "KeloGram",
            AppKind::RedAlert2 => "RedAlert 2",
            AppKind::PythonPlayground => "Python",
            AppKind::JsPlayground => "JavaScript",
        }
    }

    pub fn icon_path(self) -> &'static str {
        match self {
            AppKind::Files => "apps/Files/icon.svg",
            AppKind::VSCode => "apps/VSCode/icon.svg",
            AppKind::Terminal => "apps/Terminal/icon.svg",
            AppKind::Minecraft => "apps/Minecraft/icon.svg",
            AppKind::TaskManager => "apps/Task Manager/icon.svg",
            AppKind::Settings => "apps/Settings/icon.svg",
            AppKind::Krome => "apps/Krome/icon.svg",
            AppKind::Store => "apps/Store/icon.svg",
            AppKind::Home => "apps/Home/icon.svg",
            AppKind::Alarm => "apps/Alarm/icon.svg",
            AppKind::Bin => "apps/Bin/icon.svg",
            AppKind::Movies => "apps/Movies/icon.svg",
            AppKind::Voice => "apps/Voice/icon.svg",
            AppKind::KeloGram => "apps/KeloGram/icon.svg",
            AppKind::RedAlert2 => "apps/RedAlert 2/icon.svg",
            AppKind::PythonPlayground => "apps/python playground/icon.svg",
            AppKind::JsPlayground => "apps/Javascript playground/icon.svg",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            AppKind::Files => "Browse, create, open, and delete real files",
            AppKind::VSCode => "Native multi-tab code editor with line numbers",
            AppKind::Terminal => "Modern shell with filesystem & OS commands",
            AppKind::Minecraft => "Playable 2D block sandbox game",
            AppKind::TaskManager => "Process manager & performance overview",
            AppKind::Settings => "Themes, wallpapers, fullscreen, opacity & audio",
            AppKind::Krome => "Live HTTP viewer and browser launcher",
            AppKind::Store => "Browse and launch all built-in Windox apps",
            AppKind::Home => "Dashboard with clock and quick-launch tiles",
            AppKind::Alarm => "Stopwatch and countdown timer with chime",
            AppKind::Bin => "Recycle bin for deleted files",
            AppKind::Movies => "Open local videos or media URLs",
            AppKind::Voice => "Test system audio chimes and notifications",
            AppKind::KeloGram => "Modern chat client sign-in view",
            AppKind::RedAlert2 => "Launch Emupedia Red Alert 2 in browser",
            AppKind::PythonPlayground => "Write and run Python scripts locally",
            AppKind::JsPlayground => "Write and run JavaScript via Node.js",
        }
    }

    pub fn default_size(self) -> (f32, f32) {
        match self {
            AppKind::Minecraft => (820.0, 520.0),
            AppKind::VSCode => (820.0, 520.0),
            AppKind::Files => (740.0, 470.0),
            AppKind::Terminal => (720.0, 440.0),
            AppKind::TaskManager => (700.0, 460.0),
            AppKind::Settings => (640.0, 500.0),
            AppKind::Store => (720.0, 460.0),
            AppKind::Home => (660.0, 420.0),
            _ => (620.0, 420.0),
        }
    }

    pub fn from_name(input: &str) -> Option<Self> {
        let q = input.trim().to_ascii_lowercase();
        match q.as_str() {
            "files" | "explorer" | "file explorer" => Some(Self::Files),
            "vscode" | "code" | "editor" | "code editor" => Some(Self::VSCode),
            "terminal" | "term" | "shell" => Some(Self::Terminal),
            "minecraft" | "mc" => Some(Self::Minecraft),
            "task manager" | "taskmgr" | "tasks" => Some(Self::TaskManager),
            "settings" | "prefs" => Some(Self::Settings),
            "krome" | "browser" => Some(Self::Krome),
            "store" => Some(Self::Store),
            "home" => Some(Self::Home),
            "alarm" | "timer" => Some(Self::Alarm),
            "bin" | "trash" => Some(Self::Bin),
            "movies" | "media" => Some(Self::Movies),
            "voice" | "sound" | "audio" => Some(Self::Voice),
            "kelogram" => Some(Self::KeloGram),
            "redalert 2" | "redalert2" | "ra2" => Some(Self::RedAlert2),
            "python" | "python playground" | "py" => Some(Self::PythonPlayground),
            "javascript" | "javascript playground" | "js" => Some(Self::JsPlayground),
            _ => None,
        }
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
        Self::Auto,
        Self::Mystery,
        Self::Stormy,
        Self::Berry,
        Self::Dreamy,
        Self::Misty,
        Self::Peachy,
        Self::Fizzy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Mystery => "Mystery",
            Self::Stormy => "Stormy",
            Self::Berry => "Berry",
            Self::Dreamy => "Dreamy",
            Self::Misty => "Misty",
            Self::Peachy => "Peachy",
            Self::Fizzy => "Fizzy",
        }
    }

    pub fn asset_path(self, theme: ThemeKind) -> &'static str {
        match self {
            Self::Auto => match theme {
                ThemeKind::Default => "backs/Mystery.png",
                ThemeKind::NightOwl => "backs/Stormy.jpg",
            },
            Self::Mystery => "backs/Mystery.png",
            Self::Stormy => "backs/Stormy.jpg",
            Self::Berry => "backs/Berry.jpg",
            Self::Dreamy => "backs/Dreamy.jpg",
            Self::Misty => "backs/Misty.jpg",
            Self::Peachy => "backs/Peachy.jpg",
            Self::Fizzy => "backs/Fizzy.jpg",
        }
    }
}

pub struct SettingsState {
    pub theme: ThemeKind,
    pub wallpaper: WallpaperKind,
    pub watermark: bool,
    pub debug_mode: bool,
    pub sound_enabled: bool,
    pub clock_24h: bool,
    pub show_desktop_icons: bool,
    pub window_opacity: f32,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Default,
            wallpaper: WallpaperKind::Auto,
            watermark: false,
            debug_mode: false,
            sound_enabled: true,
            clock_24h: false,
            show_desktop_icons: true,
            window_opacity: 0.94,
        }
    }
}

pub struct Notification {
    pub id: u64,
    pub title: String,
    pub content: String,
    pub created_at: Instant,
}

pub struct RecycleItem {
    pub name: String,
    pub original_path: PathBuf,
    pub is_dir: bool,
}

pub struct WindowSummary {
    pub pid: u32,
    pub name: &'static str,
    pub minimized: bool,
    pub maximized: bool,
    pub width: f32,
    pub height: f32,
    pub uptime_secs: u64,
}
