use eframe::egui::{self, Color32, RichText, Ui};

use crate::state::AppKind;
use crate::theme::Palette;

pub fn render_launcher(ui: &mut Ui, title: &str, url: &str, subtitle: &str, palette: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(RichText::new(title).size(24.0).strong().color(palette.c5));
        ui.add_space(8.0);
        ui.label(RichText::new(subtitle).size(14.0).color(palette.c4));
        ui.add_space(4.0);
        ui.label(RichText::new(url).size(12.0).color(palette.c3));
        ui.add_space(18.0);

        let btn = egui::Button::new(RichText::new("Launch in Browser").color(Color32::WHITE).size(15.0))
            .fill(palette.c2)
            .rounding(egui::Rounding::same(6.0));
        if ui.add_sized([180.0, 38.0], btn).clicked() {
            let _ = open::that(url);
        }
    });
}

pub fn render_empty(ui: &mut Ui, kind: AppKind, palette: Palette) {
    // Matches Alarm, Bin, File Explorer, Home, Movies, Store, Voice in the original Svelte repo
    ui.vertical_centered(|ui| {
        ui.add_space(64.0);
        ui.label(
            RichText::new(kind.window_title())
                .size(20.0)
                .color(palette.c4),
        );
    });
}
