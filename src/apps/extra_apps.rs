use std::time::{Duration, Instant};

use chrono::Local;
use eframe::egui::{self, Color32, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::app_icon_image;
use crate::audio;
use crate::state::{AppKind, OsEvent, RecycleItem};
use crate::theme::Palette;

// --- Alarm (Stopwatch + Timer) ---
pub struct AlarmState {
    pub sw_running: bool,
    pub sw_elapsed: Duration,
    pub sw_last_tick: Option<Instant>,
    pub timer_secs: u64,
    pub timer_running: bool,
    pub timer_last_tick: Option<Instant>,
    pub timer_remaining: f32,
}

impl Default for AlarmState {
    fn default() -> Self {
        Self {
            sw_running: false,
            sw_elapsed: Duration::ZERO,
            sw_last_tick: None,
            timer_secs: 60,
            timer_running: false,
            timer_last_tick: None,
            timer_remaining: 60.0,
        }
    }
}

pub fn render_alarm(
    ui: &mut Ui,
    state: &mut AlarmState,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    let now = Instant::now();
    if state.sw_running {
        if let Some(prev) = state.sw_last_tick {
            state.sw_elapsed += now.duration_since(prev);
        }
        state.sw_last_tick = Some(now);
        ui.ctx().request_repaint();
    }
    if state.timer_running {
        if let Some(prev) = state.timer_last_tick {
            state.timer_remaining -= now.duration_since(prev).as_secs_f32();
            if state.timer_remaining <= 0.0 {
                state.timer_remaining = 0.0;
                state.timer_running = false;
                events.push(OsEvent::PushNoti {
                    title: "Alarm".to_owned(),
                    content: "Countdown timer finished!".to_owned(),
                });
            }
        }
        state.timer_last_tick = Some(now);
        ui.ctx().request_repaint();
    }

    egui::Frame::none()
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Stopwatch").color(palette.c4).size(16.0));
                let s = state.sw_elapsed.as_secs();
                let ms = (state.sw_elapsed.subsec_millis() / 10) as u64;
                ui.label(
                    RichText::new(format!("{:02}:{:02}.{:02}", s / 60, s % 60, ms))
                        .color(Color32::WHITE)
                        .size(34.0)
                        .strong(),
                );
                ui.horizontal(|ui| {
                    if ui
                        .button(if state.sw_running { "Pause" } else { "Start" })
                        .clicked()
                    {
                        state.sw_running = !state.sw_running;
                        state.sw_last_tick = Some(Instant::now());
                    }
                    if ui.button("Reset").clicked() {
                        state.sw_running = false;
                        state.sw_elapsed = Duration::ZERO;
                        state.sw_last_tick = None;
                    }
                });

                ui.add_space(24.0);
                ui.separator();
                ui.add_space(12.0);

                ui.label(RichText::new("Countdown Timer").color(palette.c4).size(16.0));
                let rem = state.timer_remaining.ceil() as u64;
                ui.label(
                    RichText::new(format!("{:02}:{:02}", rem / 60, rem % 60))
                        .color(Color32::WHITE)
                        .size(34.0)
                        .strong(),
                );
                ui.add(egui::Slider::new(&mut state.timer_secs, 5..=600).suffix("s"));
                ui.horizontal(|ui| {
                    if ui
                        .button(if state.timer_running { "Pause" } else { "Start Timer" })
                        .clicked()
                    {
                        if !state.timer_running && state.timer_remaining <= 0.0 {
                            state.timer_remaining = state.timer_secs as f32;
                        }
                        state.timer_running = !state.timer_running;
                        state.timer_last_tick = Some(Instant::now());
                    }
                    if ui.button("Set & Reset").clicked() {
                        state.timer_running = false;
                        state.timer_remaining = state.timer_secs as f32;
                        state.timer_last_tick = None;
                    }
                });
            });
        });
}

// --- Bin (Recycle Bin) ---
pub fn render_bin(
    ui: &mut Ui,
    items: &[RecycleItem],
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} item(s) in Bin", items.len()))
                        .color(palette.c5)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!items.is_empty(), egui::Button::new("Empty Bin"))
                        .clicked()
                    {
                        events.push(OsEvent::EmptyBin);
                    }
                });
            });
        });

    if items.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(64.0);
            ui.label(RichText::new("Bin is empty").color(palette.c4).size(18.0));
        });
        return;
    }

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, item) in items.iter().enumerate() {
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let tag = if item.is_dir { "[DIR]" } else { "[FILE]" };
                            ui.label(RichText::new(tag).color(palette.c4));
                            ui.label(RichText::new(&item.name).color(Color32::WHITE));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Restore").clicked() {
                                        events.push(OsEvent::RestoreFromBin { index: idx });
                                    }
                                },
                            );
                        });
                    });
            }
        });
}

// --- Store (App Catalog) ---
pub fn render_store(ui: &mut Ui, palette: Palette, events: &mut Vec<OsEvent>) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::none()
                .inner_margin(egui::Margin::same(12.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Windox Store").color(palette.c5).size(20.0).strong());
                    ui.label(
                        RichText::new("All built-in native apps ready to launch")
                            .color(palette.c4)
                            .size(13.0),
                    );
                    ui.add_space(10.0);

                    for &kind in &AppKind::ALL {
                        egui::Frame::none()
                            .fill(palette.c1)
                            .rounding(egui::Rounding::same(6.0))
                            .inner_margin(egui::Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.add(app_icon_image(kind, 28.0));
                                    ui.add_space(8.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(kind.window_title())
                                                .color(Color32::WHITE)
                                                .strong(),
                                        );
                                        ui.label(
                                            RichText::new(kind.description())
                                                .color(palette.c4)
                                                .size(12.0),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.button("Open").clicked() {
                                                events.push(OsEvent::RunApp {
                                                    name: kind.app_name().to_owned(),
                                                });
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(6.0);
                    }
                });
        });
}

// --- Home Dashboard ---
pub fn render_home(ui: &mut Ui, palette: Palette, open_windows: usize, events: &mut Vec<OsEvent>) {
    let now = Local::now();
    egui::Frame::none()
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Welcome to Windox")
                    .color(palette.c5)
                    .size(26.0)
                    .strong(),
            );
            ui.label(
                RichText::new(format!(
                    "{}  |  {} window(s) open",
                    now.format("%A, %B %d, %Y  %H:%M"),
                    open_windows
                ))
                .color(palette.c4)
                .size(14.0),
            );
            ui.add_space(18.0);
            ui.label(RichText::new("Quick Launch").color(palette.c5).strong());
            ui.add_space(8.0);

            let quick = [
                AppKind::Files,
                AppKind::VSCode,
                AppKind::Terminal,
                AppKind::Minecraft,
                AppKind::TaskManager,
                AppKind::Settings,
            ];
            ui.horizontal_wrapped(|ui| {
                for kind in quick {
                    let btn = egui::Button::new(
                        RichText::new(kind.window_title()).color(Color32::WHITE),
                    )
                    .fill(palette.c2)
                    .rounding(egui::Rounding::same(6.0));
                    if ui.add_sized([150.0, 44.0], btn).clicked() {
                        events.push(OsEvent::RunApp {
                            name: kind.app_name().to_owned(),
                        });
                    }
                }
            });
        });
}

// --- Movies ---
pub struct MoviesState {
    pub path_or_url: String,
}

impl Default for MoviesState {
    fn default() -> Self {
        Self {
            path_or_url: String::new(),
        }
    }
}

pub fn render_movies(ui: &mut Ui, state: &mut MoviesState, palette: Palette) {
    egui::Frame::none()
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(RichText::new("Movies").color(palette.c5).size(24.0).strong());
                ui.label(
                    RichText::new("Open a local video file or URL in your system player")
                        .color(palette.c4),
                );
                ui.add_space(14.0);
                ui.add_sized(
                    [360.0, 30.0],
                    TextEdit::singleline(&mut state.path_or_url)
                        .hint_text("C:\\Videos\\movie.mp4 or https://...")
                        .text_color(Color32::WHITE),
                );
                ui.add_space(10.0);
                if ui.button("Play in System Player").clicked()
                    && !state.path_or_url.trim().is_empty()
                {
                    let _ = open::that(state.path_or_url.trim());
                }
            });
        });
}

// --- Voice / Audio Tester ---
pub fn render_voice(ui: &mut Ui, palette: Palette, events: &mut Vec<OsEvent>) {
    egui::Frame::none()
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(
                    RichText::new("Voice & Sound")
                        .color(palette.c5)
                        .size(24.0)
                        .strong(),
                );
                ui.label(
                    RichText::new("Test Windox system audio chimes")
                        .color(palette.c4),
                );
                ui.add_space(16.0);
                if ui.add_sized([200.0, 36.0], egui::Button::new("Play Startup Chime")).clicked() {
                    audio::play_startup();
                }
                ui.add_space(8.0);
                if ui
                    .add_sized([200.0, 36.0], egui::Button::new("Play Notification Chime"))
                    .clicked()
                {
                    audio::play_notification();
                }
                ui.add_space(8.0);
                if ui
                    .add_sized([200.0, 36.0], egui::Button::new("Send Test Notification"))
                    .clicked()
                {
                    events.push(OsEvent::PushNoti {
                        title: "Voice".to_owned(),
                        content: "Audio test notification working!".to_owned(),
                    });
                }
            });
        });
}
