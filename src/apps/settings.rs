use eframe::egui::{self, Color32, RichText, ScrollArea, Sense, Ui};

use crate::audio;
use crate::state::{OsEvent, SettingsState, WallpaperKind};
use crate::theme::{Palette, ThemeKind};

pub fn render(
    ui: &mut Ui,
    settings: &mut SettingsState,
    palette: Palette,
    open_windows: usize,
    events: &mut Vec<OsEvent>,
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            section_header(ui, "Appearance", palette);
            theme_dropmenu(ui, "Theme", &mut settings.theme, palette);
            wallpaper_dropmenu(ui, "Wallpaper", &mut settings.wallpaper, palette);
            opacity_slider(ui, "Window Opacity", &mut settings.window_opacity, palette);
            toggle_widget(ui, "Show Desktop Icons", &mut settings.show_desktop_icons, palette);
            toggle_widget(ui, "Watermark", &mut settings.watermark, palette);

            section_header(ui, "Display & Windowing", palette);
            let prev_fs = settings.fullscreen;
            toggle_widget(ui, "Fullscreen (F11)", &mut settings.fullscreen, palette);
            if settings.fullscreen != prev_fs {
                events.push(OsEvent::SetFullscreen(settings.fullscreen));
            }

            section_header(ui, "System & Audio", palette);
            let prev_snd = settings.sound_enabled;
            toggle_widget(ui, "Sound Effects", &mut settings.sound_enabled, palette);
            if settings.sound_enabled != prev_snd {
                audio::set_enabled(settings.sound_enabled);
            }
            toggle_widget(ui, "24-Hour Clock", &mut settings.clock_24h, palette);
            toggle_widget(ui, "Debug Mode", &mut settings.debug_mode, palette);

            section_header(ui, "About Windox", palette);
            egui::Frame::none()
                .fill(palette.c1)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::same(12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width() - 16.0);
                    ui.label(
                        RichText::new("Windox Native Rust Edition v0.2.0")
                            .color(Color32::WHITE)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!(
                            "OS: {}  |  Arch: {}  |  Open Windows: {}",
                            std::env::consts::OS,
                            std::env::consts::ARCH,
                            open_windows
                        ))
                        .color(palette.c4)
                        .size(13.0),
                    );
                    ui.add_space(8.0);
                    if ui.button("Reset All Settings").clicked() {
                        *settings = SettingsState::default();
                        audio::set_enabled(settings.sound_enabled);
                        events.push(OsEvent::SetFullscreen(false));
                        events.push(OsEvent::PushNoti {
                            title: "Settings".to_owned(),
                            content: "All settings reset to defaults".to_owned(),
                        });
                    }
                });
            ui.add_space(12.0);
        });
}

fn section_header(ui: &mut Ui, title: &str, palette: Palette) {
    ui.add_space(8.0);
    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(title).color(palette.c5).size(13.0).strong());
        });
}

fn toggle_widget(ui: &mut Ui, label: &str, state: &mut bool, palette: Palette) {
    let desired = egui::vec2(ui.available_width(), 44.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if response.clicked() {
        *state = !*state;
    }
    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.c1);
    }

    let track_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 8.0, rect.center().y - 12.0),
        egui::vec2(56.0, 24.0),
    );
    let track_color = if *state { palette.c2 } else { palette.c1 };
    ui.painter()
        .rect_filled(track_rect, egui::Rounding::same(10.0), track_color);

    let ball_x = if *state {
        track_rect.right() - 12.0
    } else {
        track_rect.left() + 12.0
    };
    ui.painter()
        .circle_filled(egui::pos2(ball_x, track_rect.center().y), 10.0, palette.c4);

    ui.painter().text(
        egui::pos2(rect.right() - 10.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        label,
        egui::FontId::proportional(15.0),
        Color32::WHITE,
    );
}

fn opacity_slider(ui: &mut Ui, label: &str, value: &mut f32, palette: Palette) {
    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(value, 0.75..=1.0)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(label).color(palette.c5).size(15.0));
                });
            });
        });
}

fn theme_dropmenu(ui: &mut Ui, label: &str, theme: &mut ThemeKind, palette: Palette) {
    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.visuals_mut().widgets.inactive.bg_fill = palette.c2;
                ui.visuals_mut().widgets.hovered.bg_fill = palette.c3;
                ui.visuals_mut().widgets.active.bg_fill = palette.c1;

                egui::ComboBox::from_id_salt("windox_theme_select")
                    .selected_text(RichText::new(theme.label()).color(Color32::WHITE))
                    .show_ui(ui, |ui| {
                        for candidate in ThemeKind::ALL {
                            ui.selectable_value(theme, candidate, candidate.label());
                        }
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(label).color(Color32::WHITE).size(15.0));
                });
            });
        });
}

fn wallpaper_dropmenu(ui: &mut Ui, label: &str, wp: &mut WallpaperKind, palette: Palette) {
    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.visuals_mut().widgets.inactive.bg_fill = palette.c2;
                ui.visuals_mut().widgets.hovered.bg_fill = palette.c3;
                ui.visuals_mut().widgets.active.bg_fill = palette.c1;

                egui::ComboBox::from_id_salt("windox_wallpaper_select")
                    .selected_text(RichText::new(wp.label()).color(Color32::WHITE))
                    .show_ui(ui, |ui| {
                        for candidate in WallpaperKind::ALL {
                            ui.selectable_value(wp, candidate, candidate.label());
                        }
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(label).color(Color32::WHITE).size(15.0));
                });
            });
        });
}
