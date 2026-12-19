use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::state::{OsEvent, SystemMetrics, WindowSummary};
use crate::theme::Palette;

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum TaskTab {
    #[default]
    Processes,
    Performance,
}

#[derive(Default)]
pub struct TaskManagerState {
    pub tab: TaskTab,
    pub selected_pid: Option<u32>,
    pub filter: String,
    pub sort_by_pid: bool,
}

pub fn render(
    ui: &mut Ui,
    state: &mut TaskManagerState,
    windows: &[WindowSummary],
    metrics: &SystemMetrics<'_>,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    let mono = FontId::new(13.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));

    // Top tab bar
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.tab, TaskTab::Processes, "Processes");
                ui.selectable_value(&mut state.tab, TaskTab::Performance, "Performance");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Windows: {}  |  FPS: {:.0}",
                            windows.len(),
                            metrics.current_fps
                        ))
                        .color(palette.c4)
                        .size(12.0),
                    );
                });
            });
        });

    match state.tab {
        TaskTab::Processes => render_processes(ui, state, windows, mono, palette, events),
        TaskTab::Performance => render_performance(ui, windows, metrics, palette),
    }
}

fn render_processes(
    ui: &mut Ui,
    state: &mut TaskManagerState,
    windows: &[WindowSummary],
    mono: FontId,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    // Filter + sort bar
    egui::Frame::none()
        .fill(palette.c0)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [200.0, 22.0],
                    TextEdit::singleline(&mut state.filter)
                        .hint_text("Search processes...")
                        .text_color(Color32::WHITE),
                );
                let sort_lbl = if state.sort_by_pid {
                    "Sort: PID"
                } else {
                    "Sort: Name"
                };
                if ui.small_button(sort_lbl).clicked() {
                    state.sort_by_pid = !state.sort_by_pid;
                }
            });
        });

    // Header
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.label(RichText::new("Name").font(mono.clone()).color(palette.c4).strong());
        ui.add_space(130.0);
        ui.label(RichText::new("PID").font(mono.clone()).color(palette.c4).strong());
        ui.add_space(34.0);
        ui.label(RichText::new("Status").font(mono.clone()).color(palette.c4).strong());
        ui.add_space(44.0);
        ui.label(RichText::new("Size").font(mono.clone()).color(palette.c4).strong());
        ui.add_space(54.0);
        ui.label(RichText::new("Uptime").font(mono.clone()).color(palette.c4).strong());
    });

    let mut rows: Vec<&WindowSummary> = windows
        .iter()
        .filter(|w| {
            state.filter.is_empty()
                || w.name
                    .to_ascii_lowercase()
                    .contains(&state.filter.to_ascii_lowercase())
        })
        .collect();

    if state.sort_by_pid {
        rows.sort_by_key(|w| w.pid);
    } else {
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    let list_h = (ui.available_height() - 48.0).max(60.0);
    ScrollArea::vertical()
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for win in rows {
                let is_selected = state.selected_pid == Some(win.pid);
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 26.0),
                    Sense::click(),
                );
                if is_selected {
                    ui.painter().rect_filled(rect, 0.0, palette.c2);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 0.0, palette.c1);
                }

                let status = if win.minimized {
                    "Minimized"
                } else if win.maximized {
                    "Maximized"
                } else {
                    "Active"
                };
                let status_col = if win.minimized {
                    palette.c3
                } else {
                    Color32::from_rgb(0xad, 0xdb, 0x67)
                };

                let x = rect.left() + 8.0;
                let y = rect.center().y;
                ui.painter().text(
                    Pos2::new(x, y),
                    egui::Align2::LEFT_CENTER,
                    &win.name,
                    mono.clone(),
                    Color32::WHITE,
                );
                ui.painter().text(
                    Pos2::new(x + 170.0, y),
                    egui::Align2::LEFT_CENTER,
                    win.pid.to_string(),
                    mono.clone(),
                    Color32::WHITE,
                );
                ui.painter().text(
                    Pos2::new(x + 228.0, y),
                    egui::Align2::LEFT_CENTER,
                    status,
                    mono.clone(),
                    status_col,
                );
                ui.painter().text(
                    Pos2::new(x + 322.0, y),
                    egui::Align2::LEFT_CENTER,
                    format!("{:.0}x{:.0}", win.width, win.height),
                    mono.clone(),
                    palette.c4,
                );
                ui.painter().text(
                    Pos2::new(x + 414.0, y),
                    egui::Align2::LEFT_CENTER,
                    format_uptime(win.uptime_secs),
                    mono.clone(),
                    palette.c4,
                );

                if resp.clicked() {
                    state.selected_pid = Some(win.pid);
                }
            }
        });

    if let Some(sel) = state.selected_pid {
        if !windows.iter().any(|w| w.pid == sel) {
            state.selected_pid = None;
        }
    }

    // Footer actions
    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        egui::Frame::none()
            .fill(palette.c2)
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let has_sel = state.selected_pid.is_some();

                    let term_btn = egui::Button::new(RichText::new("Terminate").color(Color32::WHITE))
                        .fill(if has_sel {
                            Color32::from_rgb(0xc9, 0x2a, 0x2a)
                        } else {
                            Color32::from_rgb(0x44, 0x44, 0x44)
                        })
                        .rounding(egui::Rounding::same(4.0));
                    if ui.add_enabled(has_sel, term_btn).clicked() {
                        if let Some(pid) = state.selected_pid.take() {
                            events.push(OsEvent::KillApp {
                                pid_arg: pid.to_string(),
                            });
                        }
                    }

                    if ui.add_enabled(has_sel, egui::Button::new("Restore")).clicked() {
                        if let Some(pid) = state.selected_pid {
                            events.push(OsEvent::RestoreApp { pid });
                        }
                    }

                    if ui.add_enabled(has_sel, egui::Button::new("Minimize")).clicked() {
                        if let Some(pid) = state.selected_pid {
                            events.push(OsEvent::MinimizeApp { pid });
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Terminate All").clicked() {
                            events.push(OsEvent::KillAll);
                            state.selected_pid = None;
                        }
                    });
                });
            });
    });
}

fn render_performance(
    ui: &mut Ui,
    windows: &[WindowSummary],
    metrics: &SystemMetrics<'_>,
    palette: Palette,
) {
    let active = windows.iter().filter(|w| !w.minimized).count();
    let minimized = windows.len().saturating_sub(active);

    egui::Frame::none()
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            // Stat cards row
            ui.horizontal(|ui| {
                stat_card(ui, "Open Windows", &windows.len().to_string(), palette);
                stat_card(ui, "Active", &active.to_string(), palette);
                stat_card(ui, "Minimized", &minimized.to_string(), palette);
                stat_card(ui, "Uptime", &format_uptime(metrics.uptime_secs), palette);
            });

            ui.add_space(14.0);
            ui.label(
                RichText::new(format!("Frame Rate History  ({:.1} FPS)", metrics.current_fps))
                    .color(palette.c5)
                    .strong(),
            );
            ui.add_space(4.0);
            draw_sparkline(ui, metrics.fps_history, 120.0, palette);

            ui.add_space(14.0);
            ui.label(
                RichText::new(format!(
                    "Host: {} ({})   |   Recycle Bin: {} item(s)",
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    metrics.bin_items.len()
                ))
                .color(palette.c4)
                .size(13.0),
            );
        });
}

fn stat_card(ui: &mut Ui, label: &str, value: &str, palette: Palette) {
    egui::Frame::none()
        .fill(palette.c1)
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(115.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(label).color(palette.c4).size(12.0));
                ui.label(RichText::new(value).color(Color32::WHITE).size(22.0).strong());
            });
        });
}

fn draw_sparkline(ui: &mut Ui, values: &[f32], max_val: f32, palette: Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 120.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, palette.c1);
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0_f32, palette.c2));

    // Grid lines
    for i in 1..4 {
        let y = rect.top() + rect.height() * (i as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 30)),
        );
    }

    if values.len() < 2 {
        return;
    }
    let step = rect.width() / (values.len() - 1) as f32;
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let norm = (v / max_val).clamp(0.0, 1.0);
            Pos2::new(
                rect.left() + i as f32 * step,
                rect.bottom() - norm * (rect.height() - 8.0) - 4.0,
            )
        })
        .collect();

    painter.add(egui::Shape::line(pts, Stroke::new(2.0_f32, Color32::from_rgb(0xad, 0xdb, 0x67))));
}

fn format_uptime(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}
