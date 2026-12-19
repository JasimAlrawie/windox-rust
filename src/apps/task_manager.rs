use eframe::egui::{self, Color32, FontFamily, FontId, RichText, ScrollArea, Sense, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::state::{OsEvent, WindowSummary};
use crate::theme::Palette;

pub fn render(
    ui: &mut Ui,
    selected_pid: &mut Option<u32>,
    windows: &[WindowSummary],
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    let mono = FontId::new(14.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    let avail_h = ui.available_height();
    let footer_h = 38.0;

    // Header
    ui.horizontal(|ui| {
        let col_w = (ui.available_width() / 2.0).max(80.0);
        ui.add_sized(
            [col_w, 26.0],
            egui::Label::new(RichText::new("Name").font(mono.clone()).color(Color32::WHITE).strong()),
        );
        ui.add_sized(
            [col_w, 26.0],
            egui::Label::new(RichText::new("PID").font(mono.clone()).color(Color32::WHITE).strong()),
        );
    });

    ui.add_space(2.0);

    // Rows
    let list_h = (avail_h - 32.0 - footer_h).max(40.0);
    ScrollArea::vertical()
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for win in windows {
                let is_selected = *selected_pid == Some(win.pid);
                let row_bg = if is_selected {
                    palette.c1
                } else {
                    Color32::TRANSPARENT
                };

                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 28.0),
                    Sense::click(),
                );
                if response.clicked() {
                    *selected_pid = Some(win.pid);
                }

                ui.painter().rect_filled(rect, 0.0, row_bg);
                let mid = rect.left() + rect.width() / 2.0;

                ui.painter().text(
                    egui::pos2(rect.left() + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &win.name,
                    mono.clone(),
                    Color32::WHITE,
                );
                ui.painter().text(
                    egui::pos2(mid + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    win.pid.to_string(),
                    mono.clone(),
                    Color32::WHITE,
                );
            }
        });

    // Clear stale selection
    if let Some(sel) = *selected_pid {
        if !windows.iter().any(|w| w.pid == sel) {
            *selected_pid = None;
        }
    }

    // Footer bar matching src/lib/apps/Task Manager/index.svelte
    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        egui::Frame::none()
            .fill(palette.c2)
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let enabled = selected_pid.is_some();
                let btn = egui::Button::new(
                    RichText::new("Terminate")
                        .font(mono.clone())
                        .color(Color32::WHITE),
                )
                .fill(if enabled {
                    palette.c1
                } else {
                    Color32::from_rgb(0x44, 0x44, 0x44)
                })
                .rounding(egui::Rounding::same(4.0));

                if ui.add_enabled(enabled, btn).clicked() {
                    if let Some(pid) = *selected_pid {
                        events.push(OsEvent::KillApp {
                            pid_arg: pid.to_string(),
                        });
                        *selected_pid = None;
                    }
                }
            });
    });
}
