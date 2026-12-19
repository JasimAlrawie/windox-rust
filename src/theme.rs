use gpui::{rgb, rgba, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    Default,
    NightOwl,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 2] = [ThemeKind::Default, ThemeKind::NightOwl];

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Default => "Obsidian Violet",
            ThemeKind::NightOwl => "Night Owl",
        }
    }

    pub fn parse(input: &str) -> Option<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "default" | "violet" | "obsidian" => Some(ThemeKind::Default),
            "night-owl" | "nightowl" | "owl" => Some(ThemeKind::NightOwl),
            _ => None,
        }
    }

    pub fn palette(self, opacity: f32) -> Palette {
        let alpha = (opacity.clamp(0.75, 1.0) * 255.0) as u32;
        match self {
            ThemeKind::Default => Palette {
                window_bg: rgba((0x13111c << 8) | alpha),
                surface: rgb(0x1b1828),
                surface_hover: rgb(0x28233a),
                border: rgba(0x4a3f68aa),
                accent: rgb(0xa78bfa),
                accent_soft: rgba(0xa78bfa33),
                text: rgb(0xf4f2fb),
                muted: rgb(0x9f98b8),
                danger: rgb(0xf87171),
                success: rgb(0x4ade80),
                dock_bg: rgba(0x13111cd8),
                titlebar_bg: rgba(0x1a1726ee),
            },
            ThemeKind::NightOwl => Palette {
                window_bg: rgba((0x011627 << 8) | alpha),
                surface: rgb(0x0b253a),
                surface_hover: rgb(0x1d3b53),
                border: rgba(0x3a607eaa),
                accent: rgb(0x7fdbca),
                accent_soft: rgba(0x7fdbca33),
                text: rgb(0xf1f5f9),
                muted: rgb(0x8aa7c0),
                danger: rgb(0xff5874),
                success: rgb(0xaddb67),
                dock_bg: rgba(0x011627d8),
                titlebar_bg: rgba(0x082032ee),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub window_bg: Rgba,
    pub surface: Rgba,
    pub surface_hover: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub danger: Rgba,
    pub success: Rgba,
    pub dock_bg: Rgba,
    pub titlebar_bg: Rgba,
}
