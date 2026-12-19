use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::assets::{SOUND_NOTI_MP3, SOUND_STARTUP_MP3};

static SOUND_ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_enabled(enabled: bool) {
    SOUND_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn play_startup() {
    play_mp3(SOUND_STARTUP_MP3);
}

pub fn play_notification() {
    play_mp3(SOUND_NOTI_MP3);
}

fn play_mp3(bytes: &'static [u8]) {
    if !SOUND_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    thread::spawn(move || {
        let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
            return;
        };
        let Ok(sink) = rodio::Sink::try_new(&handle) else {
            return;
        };
        if let Ok(source) = rodio::Decoder::new(Cursor::new(bytes)) {
            sink.append(source);
            sink.sleep_until_end();
        }
    });
}
