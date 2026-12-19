#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod assets;
mod audio;
mod shell;
mod state;
mod theme;

use assets::WindoxAssets;
use gpui::{
    px, size, App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};
use shell::WindoxShell;

fn main() {
    gpui_platform::application()
        .with_assets(WindoxAssets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(720.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Windox".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_window, cx| cx.new(WindoxShell::new),
            )
            .expect("failed to open Windox window");
            cx.activate(true);
        });
}
