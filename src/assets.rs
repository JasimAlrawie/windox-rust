use crate::state::AppKind;
use eframe::egui::{
    self, ColorImage, FontData, FontDefinitions, FontFamily, IconData, Image, TextureHandle,
    TextureOptions,
};

pub const FONT_UBUNTU: &[u8] = include_bytes!("../assets/fonts/Ubuntu-R.ttf");
pub const FONT_UBUNTU_MONO: &[u8] = include_bytes!("../assets/fonts/UbuntuMono-R.ttf");

pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
pub const WALLPAPER_MYSTERY: &[u8] = include_bytes!("../assets/backs/Mystery.png");
pub const WALLPAPER_STORMY: &[u8] = include_bytes!("../assets/backs/Stormy.jpg");
pub const WALLPAPER_BERRY: &[u8] = include_bytes!("../assets/backs/Berry.jpg");
pub const WALLPAPER_DREAMY: &[u8] = include_bytes!("../assets/backs/Dreamy.jpg");
pub const WALLPAPER_MISTY: &[u8] = include_bytes!("../assets/backs/Misty.jpg");
pub const WALLPAPER_PEACHY: &[u8] = include_bytes!("../assets/backs/Peachy.jpg");
pub const WALLPAPER_FIZZY: &[u8] = include_bytes!("../assets/backs/Fizzy.jpg");

pub const SOUND_STARTUP_MP3: &[u8] = include_bytes!("../assets/sounds/startup.mp3");
pub const SOUND_NOTI_MP3: &[u8] = include_bytes!("../assets/sounds/noti.mp3");

pub const KROME_HOME_SVG: &[u8] = include_bytes!("../assets/apps/Krome/home.svg");
pub const KROME_ARROW_SVG: &[u8] = include_bytes!("../assets/apps/Krome/arrow.svg");

pub const UBUNTU_MONO_FAMILY: &str = "ubu-mono";

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts
        .font_data
        .insert("ubu".to_owned(), FontData::from_static(FONT_UBUNTU));
    fonts.font_data.insert(
        UBUNTU_MONO_FAMILY.to_owned(),
        FontData::from_static(FONT_UBUNTU_MONO),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "ubu".to_owned());

    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, UBUNTU_MONO_FAMILY.to_owned());

    fonts.families.insert(
        FontFamily::Name(UBUNTU_MONO_FAMILY.into()),
        vec![UBUNTU_MONO_FAMILY.to_owned()],
    );

    ctx.set_fonts(fonts);
}

pub fn load_window_icon() -> Option<IconData> {
    let img = image::load_from_memory(LOGO_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

pub fn load_texture_from_bytes(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color_image, TextureOptions::LINEAR))
}

pub fn app_icon_bytes(kind: AppKind) -> (&'static str, &'static [u8]) {
    match kind {
        AppKind::Alarm => ("bytes://alarm.svg", include_bytes!("../assets/apps/Alarm/icon.svg")),
        AppKind::Bin => ("bytes://bin.svg", include_bytes!("../assets/apps/Bin/icon.svg")),
        AppKind::Files => ("bytes://files.svg", include_bytes!("../assets/apps/Files/icon.svg")),
        AppKind::Home => ("bytes://home.svg", include_bytes!("../assets/apps/Home/icon.svg")),
        AppKind::Krome => ("bytes://krome.svg", include_bytes!("../assets/apps/Krome/icon.svg")),
        AppKind::Movies => ("bytes://movies.svg", include_bytes!("../assets/apps/Movies/icon.svg")),
        AppKind::Store => ("bytes://store.svg", include_bytes!("../assets/apps/Store/icon.svg")),
        AppKind::Terminal => ("bytes://terminal.svg", include_bytes!("../assets/apps/Terminal/icon.svg")),
        AppKind::Voice => ("bytes://voice.svg", include_bytes!("../assets/apps/Voice/icon.svg")),
        AppKind::KeloGram => ("bytes://kelogram.svg", include_bytes!("../assets/apps/KeloGram/icon.svg")),
        AppKind::TaskManager => ("bytes://task_manager.svg", include_bytes!("../assets/apps/Task Manager/icon.svg")),
        AppKind::VSCode => ("bytes://vscode.svg", include_bytes!("../assets/apps/VSCode/icon.svg")),
        AppKind::Minecraft => ("bytes://minecraft.svg", include_bytes!("../assets/apps/Minecraft/icon.svg")),
        AppKind::RedAlert2 => ("bytes://redalert2.svg", include_bytes!("../assets/apps/RedAlert 2/icon.svg")),
        AppKind::Settings => ("bytes://settings.svg", include_bytes!("../assets/apps/Settings/icon.svg")),
        AppKind::PythonPlayground => ("bytes://python_playground.svg", include_bytes!("../assets/apps/python playground/icon.svg")),
        AppKind::JsPlayground => ("bytes://javascript_playground.svg", include_bytes!("../assets/apps/Javascript playground/icon.svg")),
    }
}

pub fn app_icon_image(kind: AppKind, size: f32) -> Image<'static> {
    let (uri, bytes) = app_icon_bytes(kind);
    Image::from_bytes(uri, bytes).fit_to_exact_size(egui::vec2(size, size))
}
