use eframe::egui::{self, Color32, RichText, TextEdit, Ui};

use crate::assets::app_icon_image;
use crate::state::{AppKind, OsEvent};
use crate::theme::Palette;

#[derive(Default)]
pub struct KeloGramState {
    pub username: String,
    pub password: String,
}

pub fn render(
    ui: &mut Ui,
    state: &mut KeloGramState,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    ui.vertical_centered(|ui| {
        ui.add_space(16.0);
        ui.add(app_icon_image(AppKind::KeloGram, 96.0));
        ui.add_space(8.0);
        ui.label(
            RichText::new("KeloGram")
                .size(28.0)
                .strong()
                .color(palette.c5),
        );
        ui.add_space(12.0);

        let field_w = 240.0;

        ui.add_sized(
            [field_w, 32.0],
            TextEdit::singleline(&mut state.username)
                .hint_text("Uername")
                .text_color(Color32::WHITE),
        );
        ui.add_space(8.0);

        ui.add_sized(
            [field_w, 32.0],
            TextEdit::singleline(&mut state.password)
                .hint_text("Password")
                .password(true)
                .text_color(Color32::WHITE),
        );
        ui.add_space(12.0);

        let login_btn = egui::Button::new(RichText::new("LOGIN").color(palette.c5))
            .fill(palette.c2)
            .rounding(egui::Rounding::same(8.0));
        if ui.add_sized([field_w, 34.0], login_btn).clicked() {
            events.push(OsEvent::PushNoti {
                title: "KeloGram".to_owned(),
                content: if state.username.is_empty() {
                    "Enter a username to log in".to_owned()
                } else {
                    format!("Signed in as {}", state.username)
                },
            });
        }

        ui.add_space(8.0);

        let reg_btn = egui::Button::new(RichText::new("Register").color(palette.c5))
            .fill(palette.c2)
            .rounding(egui::Rounding::same(8.0));
        if ui.add_sized([field_w, 34.0], reg_btn).clicked() {
            events.push(OsEvent::PushNoti {
                title: "KeloGram".to_owned(),
                content: "Registration is not connected to a backend".to_owned(),
            });
        }
    });
}
