use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use eframe::egui::{
    self, Align2, Area, Color32, Context, Id, Key, Order, Pos2, Rect, RichText, Sense, Stroke,
    TextureHandle, Vec2, ViewportCommand,
};

use crate::apps;
use crate::assets::{
    app_icon_image, load_texture_from_bytes, LOGO_PNG, WALLPAPER_BERRY, WALLPAPER_DREAMY,
    WALLPAPER_FIZZY, WALLPAPER_MISTY, WALLPAPER_MYSTERY, WALLPAPER_PEACHY, WALLPAPER_STORMY,
};
use crate::audio;
use crate::state::{
    AppKind, AppState, ContextMenuState, Notification, OsEvent, RecycleItem, SettingsState,
    SystemMetrics, WallpaperKind, WindowInstance, WindowSummary,
};
use crate::theme::{Palette, ThemeKind};

const TASKBAR_HEIGHT: f32 = 52.0;
const TITLEBAR_HEIGHT: f32 = 32.0;
const MIN_WIN_WIDTH: f32 = 400.0;
const MIN_WIN_HEIGHT: f32 = 200.0;
const BOOT_DURATION: Duration = Duration::from_millis(1500);
const WELCOME_NOTI_DELAY: Duration = Duration::from_secs(5);
const NOTI_TTL: Duration = Duration::from_secs(5);
const FPS_HISTORY_CAP: usize = 60;

pub struct WindoxApp {
    booted_at: Instant,
    welcome_sent: bool,
    boot_finished: bool,

    next_pid: u32,
    next_noti_id: u64,
    windows: Vec<WindowInstance>,
    notifications: Vec<Notification>,
    recycle_bin: Vec<RecycleItem>,
    settings: SettingsState,
    start_menu_open: bool,
    start_search: String,
    context_menu: ContextMenuState,
    events: Vec<OsEvent>,

    active_drag_pid: Option<u32>,
    active_resize_pid: Option<u32>,

    fps_history: VecDeque<f32>,
    last_fps_sample: Instant,
    current_fps: f32,

    logo_tex: Option<TextureHandle>,
    wp_mystery: Option<TextureHandle>,
    wp_stormy: Option<TextureHandle>,
    wp_berry: Option<TextureHandle>,
    wp_dreamy: Option<TextureHandle>,
    wp_misty: Option<TextureHandle>,
    wp_peachy: Option<TextureHandle>,
    wp_fizzy: Option<TextureHandle>,
}

impl WindoxApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::assets::install_fonts(&cc.egui_ctx);

        let logo_tex = load_texture_from_bytes(&cc.egui_ctx, "windox_logo", LOGO_PNG);
        let wp_mystery = load_texture_from_bytes(&cc.egui_ctx, "wp_mystery", WALLPAPER_MYSTERY);
        let wp_stormy = load_texture_from_bytes(&cc.egui_ctx, "wp_stormy", WALLPAPER_STORMY);
        let wp_berry = load_texture_from_bytes(&cc.egui_ctx, "wp_berry", WALLPAPER_BERRY);
        let wp_dreamy = load_texture_from_bytes(&cc.egui_ctx, "wp_dreamy", WALLPAPER_DREAMY);
        let wp_misty = load_texture_from_bytes(&cc.egui_ctx, "wp_misty", WALLPAPER_MISTY);
        let wp_peachy = load_texture_from_bytes(&cc.egui_ctx, "wp_peachy", WALLPAPER_PEACHY);
        let wp_fizzy = load_texture_from_bytes(&cc.egui_ctx, "wp_fizzy", WALLPAPER_FIZZY);

        audio::play_startup();

        Self {
            booted_at: Instant::now(),
            welcome_sent: false,
            boot_finished: false,
            next_pid: 0,
            next_noti_id: 0,
            windows: Vec::new(),
            notifications: Vec::new(),
            recycle_bin: Vec::new(),
            settings: SettingsState::default(),
            start_menu_open: false,
            start_search: String::new(),
            context_menu: ContextMenuState::default(),
            events: Vec::new(),
            active_drag_pid: None,
            active_resize_pid: None,
            fps_history: VecDeque::with_capacity(FPS_HISTORY_CAP),
            last_fps_sample: Instant::now(),
            current_fps: 60.0,
            logo_tex,
            wp_mystery,
            wp_stormy,
            wp_berry,
            wp_dreamy,
            wp_misty,
            wp_peachy,
            wp_fizzy,
        }
    }

    fn process_events(&mut self, ctx: &Context) {
        let queued = std::mem::take(&mut self.events);
        for ev in queued {
            match ev {
                OsEvent::RunApp { name } => {
                    if let Some(kind) = AppKind::from_name(&name) {
                        self.spawn_app(kind);
                    }
                }
                OsEvent::OpenInEditor { path } => {
                    if let Some(win) = self
                        .windows
                        .iter_mut()
                        .find(|w| w.kind == AppKind::VSCode)
                    {
                        win.minimized = false;
                        if let AppState::CodeEditor(ed) = &mut win.state {
                            ed.open_file(path);
                        }
                    } else {
                        self.spawn_app(AppKind::VSCode);
                        if let Some(win) = self.windows.last_mut() {
                            if let AppState::CodeEditor(ed) = &mut win.state {
                                ed.open_file(path);
                            }
                        }
                    }
                }
                OsEvent::KillApp { pid_arg } => {
                    if pid_arg.trim() == "*" {
                        self.windows.clear();
                    } else if let Ok(pid) = pid_arg.trim().parse::<u32>() {
                        self.windows.retain(|w| w.pid != pid);
                    }
                }
                OsEvent::KillAll => {
                    self.windows.clear();
                }
                OsEvent::ShowApp { pid } => {
                    if let Some(win) = self.windows.iter_mut().find(|w| w.pid == pid) {
                        win.minimized = !win.minimized;
                    }
                }
                OsEvent::MinimizeApp { pid } => {
                    if let Some(win) = self.windows.iter_mut().find(|w| w.pid == pid) {
                        win.minimized = true;
                    }
                }
                OsEvent::RestoreApp { pid } => {
                    if let Some(win) = self.windows.iter_mut().find(|w| w.pid == pid) {
                        win.minimized = false;
                    }
                }
                OsEvent::PushNoti { title, content } => {
                    self.push_notification(title, content);
                }
                OsEvent::ToggleDebug => {
                    self.settings.debug_mode = !self.settings.debug_mode;
                }
                OsEvent::ToggleFullscreen => {
                    self.settings.fullscreen = !self.settings.fullscreen;
                    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.settings.fullscreen));
                }
                OsEvent::SetFullscreen(enabled) => {
                    self.settings.fullscreen = enabled;
                    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(enabled));
                }
                OsEvent::SetTheme(theme) => {
                    self.settings.theme = theme;
                }
                OsEvent::MoveToBin { path } => {
                    let is_dir = path.is_dir();
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    let bin_dir = Self::bin_storage_dir();
                    let _ = fs::create_dir_all(&bin_dir);
                    let dest = bin_dir.join(&name);
                    if fs::rename(&path, &dest).is_ok() {
                        self.recycle_bin.push(RecycleItem {
                            name,
                            original_path: path,
                            is_dir,
                        });
                    } else {
                        self.push_notification(
                            "Bin".to_owned(),
                            format!("Could not move {name} to Bin"),
                        );
                    }
                }
                OsEvent::RestoreFromBin { index } => {
                    if index < self.recycle_bin.len() {
                        let item = self.recycle_bin.remove(index);
                        let src = Self::bin_storage_dir().join(&item.name);
                        if fs::rename(&src, &item.original_path).is_ok() {
                            self.push_notification(
                                "Bin".to_owned(),
                                format!("Restored {}", item.name),
                            );
                        } else {
                            self.push_notification(
                                "Bin".to_owned(),
                                format!("Failed to restore {}", item.name),
                            );
                        }
                    }
                }
                OsEvent::EmptyBin => {
                    let bin_dir = Self::bin_storage_dir();
                    for item in self.recycle_bin.drain(..) {
                        let target = bin_dir.join(&item.name);
                        if item.is_dir {
                            let _ = fs::remove_dir_all(target);
                        } else {
                            let _ = fs::remove_file(target);
                        }
                    }
                    self.push_notification("Bin".to_owned(), "Recycle Bin emptied".to_owned());
                }
                OsEvent::Custom { .. } => {}
            }
        }
    }

    fn bin_storage_dir() -> PathBuf {
        std::env::temp_dir().join("windox_recycle_bin")
    }

    fn spawn_app(&mut self, kind: AppKind) {
        let pid = self.next_pid;
        self.next_pid += 1;
        let offset = ((pid % 6) as f32) * 24.0;
        let pos = Pos2::new(70.0 + offset, 40.0 + offset);
        let size = kind.default_size();

        self.windows.push(WindowInstance {
            pid,
            kind,
            pos,
            size,
            saved_pos: pos,
            saved_size: size,
            minimized: false,
            maximized: false,
            open_time: Instant::now(),
            state: AppState::new(kind, pid),
        });
    }

    fn push_notification(&mut self, title: String, content: String) {
        let id = self.next_noti_id;
        self.next_noti_id += 1;
        self.notifications.push(Notification {
            id,
            title,
            content,
            created_at: Instant::now(),
        });
        audio::play_notification();
    }

    fn draw_boot_screen(&self, ctx: &Context, screen: Rect) {
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            Id::new("boot_screen"),
        ));
        painter.rect_filled(screen, 0.0, Color32::BLACK);

        let center = screen.center();
        painter.text(
            Pos2::new(center.x, center.y - 170.0),
            Align2::CENTER_CENTER,
            "Windox",
            egui::FontId::proportional(36.0),
            Color32::WHITE,
        );

        if let Some(tex) = &self.logo_tex {
            let t = self.booted_at.elapsed().as_secs_f32();
            let pulse = 1.0 + 0.08 * (t * std::f32::consts::PI).sin();
            let glow_rect = Rect::from_center_size(center, Vec2::splat(256.0 * pulse));
            painter.image(
                tex.id(),
                glow_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::from_rgba_unmultiplied(255, 255, 255, 90),
            );
            let logo_rect = Rect::from_center_size(center, Vec2::splat(256.0));
            painter.image(
                tex.id(),
                logo_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        painter.text(
            Pos2::new(center.x, center.y + 170.0),
            Align2::CENTER_CENTER,
            "Booting...",
            egui::FontId::proportional(22.0),
            Color32::WHITE,
        );
    }

    fn draw_wallpaper(&self, ctx: &Context, screen: Rect) {
        let tex = match self.settings.wallpaper {
            WallpaperKind::Auto => match self.settings.theme {
                ThemeKind::Default => self.wp_mystery.as_ref(),
                ThemeKind::NightOwl => self.wp_stormy.as_ref(),
            },
            WallpaperKind::Mystery => self.wp_mystery.as_ref(),
            WallpaperKind::Stormy => self.wp_stormy.as_ref(),
            WallpaperKind::Berry => self.wp_berry.as_ref(),
            WallpaperKind::Dreamy => self.wp_dreamy.as_ref(),
            WallpaperKind::Misty => self.wp_misty.as_ref(),
            WallpaperKind::Peachy => self.wp_peachy.as_ref(),
            WallpaperKind::Fizzy => self.wp_fizzy.as_ref(),
        };

        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Background,
            Id::new("windox_wallpaper"),
        ));

        if let Some(tex) = tex {
            let img_size = tex.size_vec2();
            let screen_aspect = screen.width() / screen.height().max(1.0);
            let img_aspect = img_size.x / img_size.y.max(1.0);
            let uv = if screen_aspect > img_aspect {
                let scale = img_aspect / screen_aspect;
                let pad = (1.0 - scale) * 0.5;
                Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
            } else {
                let scale = screen_aspect / img_aspect;
                let pad = (1.0 - scale) * 0.5;
                Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
            };
            painter.image(tex.id(), screen, uv, Color32::WHITE);
        } else {
            painter.rect_filled(screen, 0.0, self.settings.theme.palette().c0);
        }
    }

    fn draw_desktop_icons(&mut self, ctx: &Context, palette: Palette) {
        if !self.settings.show_desktop_icons {
            return;
        }
        Area::new(Id::new("desktop_icons"))
            .fixed_pos(Pos2::new(10.0, 10.0))
            .order(Order::Background)
            .show(ctx, |ui| {
                egui::Grid::new("desktop_grid")
                    .spacing([10.0, 10.0])
                    .show(ui, |ui| {
                        for (i, &kind) in AppKind::DESKTOP_ICONS.iter().enumerate() {
                            let (clicked, right_clicked, pos) =
                                draw_icon_tile(ui, kind, palette, 86.0, 74.0);
                            if clicked {
                                self.spawn_app(kind);
                                self.start_menu_open = false;
                            }
                            if right_clicked {
                                self.context_menu = ContextMenuState {
                                    visible: true,
                                    pos,
                                    target_app: Some(kind),
                                };
                            }
                            if (i + 1) % 1 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
    }

    fn draw_watermark(&self, ctx: &Context, screen: Rect) {
        if !self.settings.watermark {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Middle,
            Id::new("windox_watermark"),
        ));
        let alpha_white = Color32::from_rgba_unmultiplied(255, 255, 255, 128);
        let right = screen.right() - 14.0;
        let bottom = screen.bottom() - 80.0;
        painter.text(
            Pos2::new(right, bottom - 22.0),
            Align2::RIGHT_BOTTOM,
            "Activate Windox",
            egui::FontId::proportional(22.0),
            alpha_white,
        );
        painter.text(
            Pos2::new(right, bottom),
            Align2::RIGHT_BOTTOM,
            "go to settings to activate windox",
            egui::FontId::proportional(14.0),
            alpha_white,
        );
    }

    fn draw_windows(&mut self, ctx: &Context, screen: Rect, palette: Palette) {
        let summaries: Vec<WindowSummary> = self
            .windows
            .iter()
            .map(|w| WindowSummary {
                pid: w.pid,
                name: w.kind.app_name().to_owned(),
                title: w.kind.window_title().to_owned(),
                minimized: w.minimized,
                maximized: w.maximized,
                width: w.size.x,
                height: w.size.y,
                uptime_secs: w.open_time.elapsed().as_secs(),
            })
            .collect();

        let fps_slice: Vec<f32> = self.fps_history.iter().copied().collect();
        let metrics = SystemMetrics {
            fps_history: &fps_slice,
            current_fps: self.current_fps,
            uptime_secs: self.booted_at.elapsed().as_secs(),
            bin_items: &self.recycle_bin,
            clock_24h: self.settings.clock_24h,
        };

        let pointer_delta = ctx.input(|i| i.pointer.delta());
        let pointer_released = ctx.input(|i| !i.pointer.primary_down());
        if pointer_released {
            self.active_drag_pid = None;
            self.active_resize_pid = None;
        }

        let mut new_events = Vec::new();
        let debug_mode = self.settings.debug_mode;
        let alpha = (self.settings.window_opacity.clamp(0.75, 1.0) * 255.0) as u8;
        let bg_fill = Color32::from_rgba_unmultiplied(palette.c0.r(), palette.c0.g(), palette.c0.b(), alpha);

        let work_area = Rect::from_min_max(
            screen.min,
            Pos2::new(screen.right(), screen.bottom() - TASKBAR_HEIGHT),
        );

        for win in &mut self.windows {
            if win.minimized {
                continue;
            }

            if self.active_drag_pid == Some(win.pid) && !win.maximized {
                win.pos += pointer_delta;
            }
            if self.active_resize_pid == Some(win.pid) && !win.maximized {
                win.size.x = (win.size.x + pointer_delta.x).max(MIN_WIN_WIDTH);
                win.size.y = (win.size.y + pointer_delta.y).max(MIN_WIN_HEIGHT);
            }

            let title = win.kind.window_title();
            let anim_t = (win.open_time.elapsed().as_secs_f32() / 0.35).clamp(0.0, 1.0);
            let char_count = ((title.len() as f32) * anim_t).ceil() as usize;
            let animated_title: String = title.chars().take(char_count.max(1)).collect();

            let win_pos = if win.maximized {
                work_area.min
            } else {
                win.pos
            };
            let win_size = if win.maximized {
                work_area.size()
            } else {
                win.size
            };

            let area_id = Id::new(("windox_win", win.pid));
            Area::new(area_id)
                .fixed_pos(win_pos)
                .order(Order::Middle)
                .show(ctx, |ui| {
                    let frame = egui::Frame::none()
                        .fill(bg_fill)
                        .rounding(egui::Rounding::same(8.0))
                        .stroke(Stroke::new(1.0_f32, palette.c2));

                    frame.show(ui, |ui| {
                        ui.set_min_size(win_size);
                        ui.set_max_size(win_size);

                        let (bar_rect, bar_resp) = ui.allocate_exact_size(
                            Vec2::new(win_size.x, TITLEBAR_HEIGHT),
                            Sense::drag(),
                        );
                        if bar_resp.drag_started() && !win.maximized {
                            self.active_drag_pid = Some(win.pid);
                        }

                        ui.painter().rect_filled(
                            bar_rect,
                            egui::Rounding {
                                nw: 8.0,
                                ne: 8.0,
                                sw: 0.0,
                                se: 0.0,
                            },
                            palette.c2,
                        );

                        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
                            ui.horizontal_centered(|ui| {
                                ui.add_space(8.0);
                                ui.add(app_icon_image(win.kind, 16.0));
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(&animated_title)
                                        .color(palette.c5)
                                        .size(14.0),
                                );
                                if debug_mode {
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(format!("PID: {}", win.pid))
                                            .color(palette.c5)
                                            .size(12.0),
                                    );
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_rect = ui.allocate_exact_size(
                                            Vec2::new(32.0, 32.0),
                                            Sense::click(),
                                        );
                                        if close_rect.1.hovered() {
                                            ui.painter().rect_filled(
                                                close_rect.0,
                                                egui::Rounding {
                                                    nw: 0.0,
                                                    ne: 8.0,
                                                    sw: 0.0,
                                                    se: 0.0,
                                                },
                                                Color32::from_rgb(255, 65, 65),
                                            );
                                        }
                                        ui.painter().text(
                                            close_rect.0.center(),
                                            Align2::CENTER_CENTER,
                                            "X",
                                            egui::FontId::proportional(14.0),
                                            palette.c5,
                                        );
                                        if close_rect.1.clicked() {
                                            new_events.push(OsEvent::KillApp {
                                                pid_arg: win.pid.to_string(),
                                            });
                                        }

                                        let max_rect = ui.allocate_exact_size(
                                            Vec2::new(32.0, 32.0),
                                            Sense::click(),
                                        );
                                        if max_rect.1.hovered() {
                                            ui.painter().rect_filled(max_rect.0, 0.0, palette.c1);
                                        }
                                        ui.painter().text(
                                            max_rect.0.center(),
                                            Align2::CENTER_CENTER,
                                            "[]",
                                            egui::FontId::proportional(13.0),
                                            palette.c5,
                                        );
                                        if max_rect.1.clicked() {
                                            if !win.maximized {
                                                win.saved_pos = win.pos;
                                                win.saved_size = win.size;
                                                win.maximized = true;
                                            } else {
                                                win.pos = win.saved_pos;
                                                win.size = win.saved_size;
                                                win.maximized = false;
                                            }
                                        }

                                        let min_rect = ui.allocate_exact_size(
                                            Vec2::new(32.0, 32.0),
                                            Sense::click(),
                                        );
                                        if min_rect.1.hovered() {
                                            ui.painter().rect_filled(min_rect.0, 0.0, palette.c1);
                                        }
                                        ui.painter().text(
                                            min_rect.0.center(),
                                            Align2::CENTER_CENTER,
                                            "_",
                                            egui::FontId::proportional(14.0),
                                            palette.c5,
                                        );
                                        if min_rect.1.clicked() {
                                            win.minimized = true;
                                        }
                                    },
                                );
                            });
                        });

                        let body_rect = Rect::from_min_max(
                            Pos2::new(bar_rect.left(), bar_rect.bottom()),
                            Pos2::new(bar_rect.right(), bar_rect.top() + win_size.y),
                        );
                        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                            ui.set_clip_rect(body_rect);
                            apps::render_app(
                                ui,
                                win.kind,
                                &mut win.state,
                                &mut self.settings,
                                palette,
                                &summaries,
                                &metrics,
                                &mut new_events,
                            );
                        });

                        if !win.maximized {
                            let grip_rect = Rect::from_min_size(
                                Pos2::new(body_rect.right() - 16.0, body_rect.bottom() - 16.0),
                                Vec2::splat(16.0),
                            );
                            let grip_resp = ui.interact(
                                grip_rect,
                                Id::new(("resize_grip", win.pid)),
                                Sense::drag(),
                            );
                            if grip_resp.hovered() || grip_resp.dragged() {
                                ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                            }
                            if grip_resp.drag_started() {
                                self.active_resize_pid = Some(win.pid);
                            }
                        }
                    });
                });
        }

        self.events.extend(new_events);
    }

    fn draw_startbar(&mut self, ctx: &Context, screen: Rect, palette: Palette) {
        let bar_rect = Rect::from_min_size(
            Pos2::new(0.0, screen.bottom() - TASKBAR_HEIGHT),
            Vec2::new(screen.width(), TASKBAR_HEIGHT),
        );

        Area::new(Id::new("windox_startbar"))
            .fixed_pos(bar_rect.min)
            .order(Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(palette.c1)
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(screen.width() - 20.0, 32.0));
                        ui.set_max_size(Vec2::new(screen.width() - 20.0, 32.0));

                        ui.horizontal_centered(|ui| {
                            // Start ring button
                            let (btn_rect, btn_resp) =
                                ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                            let stroke_w = if btn_resp.is_pointer_button_down_on() {
                                4.0_f32
                            } else {
                                6.0_f32
                            };
                            if btn_resp.hovered() {
                                ui.painter().circle_stroke(
                                    btn_rect.center(),
                                    16.0,
                                    Stroke::new(
                                        3.0_f32,
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 90),
                                    ),
                                );
                            }
                            ui.painter().circle_stroke(
                                btn_rect.center(),
                                13.0,
                                Stroke::new(stroke_w, palette.c5),
                            );
                            if btn_resp.clicked() {
                                self.start_menu_open = !self.start_menu_open;
                                if self.start_menu_open {
                                    self.start_search.clear();
                                }
                            }

                            ui.add_space(8.0);

                            // Open app icons
                            let open_list: Vec<(u32, AppKind, bool)> = self
                                .windows
                                .iter()
                                .map(|w| (w.pid, w.kind, w.minimized))
                                .collect();
                            for (pid, kind, minimized) in open_list {
                                let (icon_rect, icon_resp) =
                                    ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                                if icon_resp.hovered() {
                                    ui.painter().rect_filled(
                                        icon_rect,
                                        egui::Rounding::same(4.0),
                                        palette.c2,
                                    );
                                }
                                let img_rect = icon_rect.shrink(5.0);
                                ui.put(img_rect, app_icon_image(kind, 22.0));
                                if !minimized {
                                    ui.painter().line_segment(
                                        [
                                            Pos2::new(icon_rect.left() + 6.0, icon_rect.bottom() - 1.0),
                                            Pos2::new(icon_rect.right() - 6.0, icon_rect.bottom() - 1.0),
                                        ],
                                        Stroke::new(2.0_f32, palette.c5),
                                    );
                                }
                                if icon_resp.clicked() {
                                    self.events.push(OsEvent::ShowApp { pid });
                                }
                                ui.add_space(4.0);
                            }

                            // Right tray: Clock + Fullscreen toggle button
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(8.0);
                                    let now = Local::now();
                                    let clock_str = if self.settings.clock_24h {
                                        format!("{:02}:{:02}", now.hour(), now.minute())
                                    } else {
                                        let h12 = (now.hour() + 11) % 12 + 1;
                                        let suffix = if now.hour() >= 12 { "pm" } else { "am" };
                                        format!("{h12}:{:02}{suffix}", now.minute())
                                    };
                                    ui.label(
                                        RichText::new(clock_str)
                                            .color(Color32::WHITE)
                                            .size(15.0),
                                    );

                                    ui.add_space(10.0);
                                    let fs_lbl = if self.settings.fullscreen {
                                        "Exit FS"
                                    } else {
                                        "Full"
                                    };
                                    let fs_btn = egui::Button::new(
                                        RichText::new(fs_lbl).color(palette.c5).size(12.0),
                                    )
                                    .fill(palette.c2)
                                    .rounding(egui::Rounding::same(4.0));
                                    if ui
                                        .add(fs_btn)
                                        .on_hover_text("Toggle Fullscreen (F11)")
                                        .clicked()
                                    {
                                        self.events.push(OsEvent::ToggleFullscreen);
                                    }
                                },
                            );
                        });
                    });
            });
    }

    fn draw_startmenu(&mut self, ctx: &Context, screen: Rect, palette: Palette) {
        if !self.start_menu_open {
            return;
        }

        let menu_w = (screen.width() * 0.44).max(480.0);
        let menu_h = (screen.height() * 0.58).max(330.0);
        let menu_pos = Pos2::new(2.0, screen.bottom() - TASKBAR_HEIGHT - menu_h - 8.0);

        Area::new(Id::new("windox_startmenu"))
            .fixed_pos(menu_pos)
            .order(Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(palette.c0)
                    .rounding(egui::Rounding::same(4.0))
                    .stroke(Stroke::new(1.0_f32, palette.c2))
                    .inner_margin(egui::Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(menu_w, menu_h));
                        ui.set_max_size(Vec2::new(menu_w, menu_h));

                        ui.vertical_centered(|ui| {
                            ui.add_sized(
                                [menu_w * 0.9, 28.0],
                                egui::TextEdit::singleline(&mut self.start_search)
                                    .hint_text("Search...")
                                    .text_color(palette.c5),
                            );
                            ui.add_space(12.0);
                        });

                        let query = self.start_search.to_ascii_lowercase();
                        let filtered: Vec<AppKind> = AppKind::ALL
                            .iter()
                            .copied()
                            .filter(|k| {
                                query.is_empty()
                                    || k.app_name().to_ascii_lowercase().contains(&query)
                            })
                            .collect();

                        let cols = 6;
                        egui::Grid::new("startmenu_grid")
                            .spacing([6.0, 10.0])
                            .show(ui, |ui| {
                                for (idx, kind) in filtered.iter().copied().enumerate() {
                                    let (clicked, right_clicked, pos) =
                                        draw_icon_tile(ui, kind, palette, 74.0, 68.0);
                                    if clicked {
                                        self.spawn_app(kind);
                                        self.start_menu_open = false;
                                    }
                                    if right_clicked {
                                        self.context_menu = ContextMenuState {
                                            visible: true,
                                            pos,
                                            target_app: Some(kind),
                                        };
                                    }
                                    if (idx + 1) % cols == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            });
    }

    fn draw_notifications(&mut self, ctx: &Context, screen: Rect, palette: Palette) {
        self.notifications
            .retain(|n| n.created_at.elapsed() < NOTI_TTL);

        if self.notifications.is_empty() {
            return;
        }

        let noti_w = (screen.width() * 0.22).clamp(220.0, 320.0);
        let start_x = screen.right() - noti_w - 20.0;
        let mut to_close = Vec::new();

        Area::new(Id::new("windox_notifications"))
            .fixed_pos(Pos2::new(start_x, 12.0))
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                ui.set_min_width(noti_w);
                ui.set_max_width(noti_w);

                for noti in &self.notifications {
                    egui::Frame::none()
                        .fill(palette.c2)
                        .rounding(egui::Rounding::same(4.0))
                        .show(ui, |ui| {
                            ui.set_width(noti_w);
                            let (hdr_rect, _) =
                                ui.allocate_exact_size(Vec2::new(noti_w, 22.0), Sense::hover());
                            ui.painter().rect_filled(
                                hdr_rect,
                                egui::Rounding {
                                    nw: 4.0,
                                    ne: 4.0,
                                    sw: 0.0,
                                    se: 0.0,
                                },
                                palette.c1,
                            );
                            ui.painter().text(
                                Pos2::new(hdr_rect.left() + 8.0, hdr_rect.center().y),
                                Align2::LEFT_CENTER,
                                &noti.title,
                                egui::FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                            let close_rect = Rect::from_min_size(
                                Pos2::new(hdr_rect.right() - 22.0, hdr_rect.top()),
                                Vec2::new(22.0, 22.0),
                            );
                            let close_resp = ui.interact(
                                close_rect,
                                Id::new(("noti_close", noti.id)),
                                Sense::click(),
                            );
                            ui.painter().text(
                                close_rect.center(),
                                Align2::CENTER_CENTER,
                                "X",
                                egui::FontId::proportional(12.0),
                                Color32::WHITE,
                            );
                            if close_resp.clicked() {
                                to_close.push(noti.id);
                            }

                            egui::Frame::none()
                                .inner_margin(egui::Margin::symmetric(8.0, 12.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(&noti.content)
                                            .color(Color32::WHITE)
                                            .size(14.0),
                                    );
                                });
                        });
                    ui.add_space(8.0);
                }
            });

        if !to_close.is_empty() {
            self.notifications.retain(|n| !to_close.contains(&n.id));
        }
    }

    fn draw_context_menu(&mut self, ctx: &Context, screen: Rect, palette: Palette) {
        if !self.context_menu.visible {
            return;
        }

        let menu_size = Vec2::new(150.0, 96.0);
        let mut pos = self.context_menu.pos;
        if pos.x + menu_size.x > screen.right() {
            pos.x -= menu_size.x;
        }
        if pos.y + menu_size.y > screen.bottom() {
            pos.y -= menu_size.y;
        }

        let area_resp = Area::new(Id::new("windox_context_menu"))
            .fixed_pos(pos)
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(palette.c2)
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(0.0))
                    .show(ui, |ui| {
                        ui.set_min_width(150.0);
                        ui.set_max_width(150.0);

                        for option in ["open", "remove", "properties"] {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(150.0, 32.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 0.0, palette.c1);
                            }
                            ui.painter().text(
                                Pos2::new(rect.left() + 10.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                option,
                                egui::FontId::proportional(14.0),
                                Color32::WHITE,
                            );
                            if resp.clicked() {
                                if option == "open" {
                                    if let Some(kind) = self.context_menu.target_app {
                                        self.spawn_app(kind);
                                        self.start_menu_open = false;
                                    }
                                } else if option == "properties" {
                                    if let Some(kind) = self.context_menu.target_app {
                                        self.push_notification(
                                            kind.window_title().to_owned(),
                                            kind.description().to_owned(),
                                        );
                                    }
                                }
                                self.context_menu.visible = false;
                            }
                        }
                    });
            });

        if ctx.input(|i| i.pointer.primary_clicked()) {
            if let Some(pointer_pos) = ctx.input(|i| i.pointer.hover_pos()) {
                if !area_resp.response.rect.contains(pointer_pos) {
                    self.context_menu.visible = false;
                }
            }
        }
    }
}

fn draw_icon_tile(
    ui: &mut egui::Ui,
    kind: AppKind,
    palette: Palette,
    w: f32,
    h: f32,
) -> (bool, bool, Pos2) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(4.0), palette.c2);
    }

    let icon_rect =
        Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 24.0), Vec2::splat(32.0));
    ui.put(icon_rect, app_icon_image(kind, 32.0));

    ui.painter().text(
        Pos2::new(rect.center().x, rect.top() + 48.0),
        Align2::CENTER_TOP,
        kind.app_name(),
        egui::FontId::proportional(12.0),
        palette.c5,
    );

    let click_pos = resp.interact_pointer_pos().unwrap_or(rect.center());
    (resp.clicked(), resp.secondary_clicked(), click_pos)
}

impl eframe::App for WindoxApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Sample FPS for Task Manager Performance tab
        let dt = ctx.input(|i| i.unstable_dt).max(0.0001);
        self.current_fps = (1.0 / dt).clamp(0.0, 240.0);
        if self.last_fps_sample.elapsed() >= Duration::from_millis(250) {
            if self.fps_history.len() >= FPS_HISTORY_CAP {
                self.fps_history.pop_front();
            }
            self.fps_history.push_back(self.current_fps);
            self.last_fps_sample = Instant::now();
        }

        // Global F11 fullscreen shortcut
        if ctx.input(|i| i.key_pressed(Key::F11)) {
            self.events.push(OsEvent::ToggleFullscreen);
        }

        let screen = ctx.screen_rect();
        let palette = self.settings.theme.palette();

        let elapsed = self.booted_at.elapsed();
        if !self.boot_finished {
            if elapsed >= BOOT_DURATION {
                self.boot_finished = true;
            } else {
                self.draw_boot_screen(ctx, screen);
                ctx.request_repaint_after(Duration::from_millis(33));
                return;
            }
        }

        if !self.welcome_sent && elapsed >= WELCOME_NOTI_DELAY {
            self.welcome_sent = true;
            self.push_notification("Windox".to_owned(), "Welcome to Windox".to_owned());
        }

        self.process_events(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |_ui| {});

        self.draw_wallpaper(ctx, screen);
        self.draw_desktop_icons(ctx, palette);
        self.draw_watermark(ctx, screen);
        self.draw_windows(ctx, screen, palette);
        self.draw_notifications(ctx, screen, palette);
        self.draw_startbar(ctx, screen, palette);
        self.draw_startmenu(ctx, screen, palette);
        self.draw_context_menu(ctx, screen, palette);

        ctx.request_repaint_after(Duration::from_millis(200));
    }
}
