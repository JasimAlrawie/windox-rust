use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub const SOUND_STARTUP_MP3: &[u8] = include_bytes!("../assets/sounds/startup.mp3");
pub const SOUND_NOTI_MP3: &[u8] = include_bytes!("../assets/sounds/noti.mp3");

pub struct WindoxAssets;

impl AssetSource for WindoxAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "logo.png" => Some(include_bytes!("../assets/logo.png")),
            "backs/Mystery.png" => Some(include_bytes!("../assets/backs/Mystery.png")),
            "backs/Stormy.jpg" => Some(include_bytes!("../assets/backs/Stormy.jpg")),
            "backs/Berry.jpg" => Some(include_bytes!("../assets/backs/Berry.jpg")),
            "backs/Dreamy.jpg" => Some(include_bytes!("../assets/backs/Dreamy.jpg")),
            "backs/Misty.jpg" => Some(include_bytes!("../assets/backs/Misty.jpg")),
            "backs/Peachy.jpg" => Some(include_bytes!("../assets/backs/Peachy.jpg")),
            "backs/Fizzy.jpg" => Some(include_bytes!("../assets/backs/Fizzy.jpg")),
            "apps/Alarm/icon.svg" => Some(include_bytes!("../assets/apps/Alarm/icon.svg")),
            "apps/Bin/icon.svg" => Some(include_bytes!("../assets/apps/Bin/icon.svg")),
            "apps/Files/icon.svg" => Some(include_bytes!("../assets/apps/Files/icon.svg")),
            "apps/Home/icon.svg" => Some(include_bytes!("../assets/apps/Home/icon.svg")),
            "apps/Krome/icon.svg" => Some(include_bytes!("../assets/apps/Krome/icon.svg")),
            "apps/Krome/home.svg" => Some(include_bytes!("../assets/apps/Krome/home.svg")),
            "apps/Krome/arrow.svg" => Some(include_bytes!("../assets/apps/Krome/arrow.svg")),
            "apps/Movies/icon.svg" => Some(include_bytes!("../assets/apps/Movies/icon.svg")),
            "apps/Store/icon.svg" => Some(include_bytes!("../assets/apps/Store/icon.svg")),
            "apps/Terminal/icon.svg" => Some(include_bytes!("../assets/apps/Terminal/icon.svg")),
            "apps/Voice/icon.svg" => Some(include_bytes!("../assets/apps/Voice/icon.svg")),
            "apps/KeloGram/icon.svg" => Some(include_bytes!("../assets/apps/KeloGram/icon.svg")),
            "apps/Task Manager/icon.svg" => Some(include_bytes!("../assets/apps/Task Manager/icon.svg")),
            "apps/VSCode/icon.svg" => Some(include_bytes!("../assets/apps/VSCode/icon.svg")),
            "apps/Minecraft/icon.svg" => Some(include_bytes!("../assets/apps/Minecraft/icon.svg")),
            "apps/RedAlert 2/icon.svg" => Some(include_bytes!("../assets/apps/RedAlert 2/icon.svg")),
            "apps/Settings/icon.svg" => Some(include_bytes!("../assets/apps/Settings/icon.svg")),
            "apps/python playground/icon.svg" => {
                Some(include_bytes!("../assets/apps/python playground/icon.svg"))
            }
            "apps/Javascript playground/icon.svg" => {
                Some(include_bytes!("../assets/apps/Javascript playground/icon.svg"))
            }
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
