use eframe::egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    Default,
    NightOwl,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 2] = [ThemeKind::Default, ThemeKind::NightOwl];

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Default => "Default",
            ThemeKind::NightOwl => "Night-Owl",
        }
    }

    pub fn from_str(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "default" => Some(ThemeKind::Default),
            "night-owl" | "nightowl" | "night owl" => Some(ThemeKind::NightOwl),
            _ => None,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            // Exact tokens from src/lib/sass/theme.scss (@mixin default)
            ThemeKind::Default => Palette {
                c0: Color32::from_rgb(0x19, 0x0e, 0x38), // #190e38
                c1: Color32::from_rgb(0x23, 0x19, 0x42), // #231942
                c2: Color32::from_rgb(0x5e, 0x54, 0x8e), // #5e548e
                c3: Color32::from_rgb(0x9f, 0x86, 0xc0), // #9f86c0
                c4: Color32::from_rgb(0xbe, 0x95, 0xc4), // #be95c4
                c5: Color32::from_rgb(0xe0, 0xb1, 0xcb), // #e0b1cb
            },
            // Exact tokens from src/lib/sass/theme.scss (@mixin owl)
            ThemeKind::NightOwl => Palette {
                c0: Color32::from_rgb(0x01, 0x16, 0x27), // #011627
                c1: Color32::from_rgb(0x1d, 0x3b, 0x53), // #1D3B53
                c2: Color32::from_rgb(0x5f, 0x7e, 0x97), // #5F7E97
                c3: Color32::from_rgb(0x80, 0xa4, 0xc2), // #80A4C2
                c4: Color32::from_rgb(0xd6, 0xde, 0xeb), // #D6DEEB
                c5: Color32::from_rgb(0xff, 0xff, 0xff), // #fff
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub c0: Color32,
    pub c1: Color32,
    pub c2: Color32,
    pub c3: Color32,
    pub c4: Color32,
    pub c5: Color32,
}
