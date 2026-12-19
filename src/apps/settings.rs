use eframe::egui::{self, Color32, RichText, Sense, Ui};

use crate::state::SettingsState;
use crate::theme::{Palette, ThemeKind};

pub fn render(ui: &mut Ui, settings: &mut SettingsState, palette: Palette) {
    ui.vertical(|ui| {
        ui.set_width(ui.available_width());
        toggle_widget(ui, "Watermark", &mut settings.watermark, palette);
        toggle_widget(ui, "Debug Mode", &mut settings.debug_mode, palette);
        theme_dropmenu(ui, "theme", &mut settings.theme, palette);
    });
}

/// Custom toggle switch matching src/lib/widgets/trigger.svelte
fn toggle_widget(ui: &mut Ui, label: &str, state: &mut bool, palette: Palette) {
    let desired = egui::vec2(ui.available_width(), 50.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if response.clicked() {
        *state = !*state;
    }

    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.c1);
    }

    // Track
    let track_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 8.0, rect.center().y - 12.0),
        egui::vec2(60.0, 24.0),
    );
    let track_color = if *state { palette.c2 } else { palette.c1 };
    ui.painter()
        .rect_filled(track_rect, egui::Rounding::same(10.0), track_color);

    // Ball
    let ball_x = if *state {
        track_rect.right() - 12.0
    } else {
        track_rect.left() + 12.0
    };
    ui.painter().circle_filled(
        egui::pos2(ball_x, track_rect.center().y),
        12.0,
        palette.c4,
    );

    // Label on the right (matching trigger.svelte layout)
    ui.painter().text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        label,
        egui::FontId::proportional(16.0),
        Color32::WHITE,
    );
}

/// Custom dropdown matching src/lib/widgets/dropmenu.svelte
fn theme_dropmenu(ui: &mut Ui, label: &str, theme: &mut ThemeKind, palette: Palette) {
    egui::Frame::none()
        .inner_margin(egui::Margin::same(8.0))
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
                    ui.label(RichText::new(label).color(Color32::WHITE).size(16.0));
                });
            });
        });
}
