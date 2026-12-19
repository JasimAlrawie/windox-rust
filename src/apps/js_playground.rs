use std::process::Command;

use eframe::egui::{self, Color32, FontFamily, FontId, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::theme::Palette;

pub struct JsPlaygroundState {
    pub code: String,
    pub output: String,
}

impl Default for JsPlaygroundState {
    fn default() -> Self {
        Self {
            code: "const fun = ()=>{console.log(123)}".to_owned(),
            output: String::new(),
        }
    }
}

pub fn render(ui: &mut Ui, state: &mut JsPlaygroundState, palette: Palette) {
    let mono = FontId::new(14.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    let night_owl_bg = Color32::from_rgb(0x01, 0x16, 0x27);

    egui::Frame::none()
        .fill(night_owl_bg)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());

            let editor_h = (ui.available_height() - 120.0).max(80.0);
            ScrollArea::vertical()
                .id_salt("js_editor_scroll")
                .max_height(editor_h)
                .show(ui, |ui| {
                    ui.add_sized(
                        [ui.available_width(), editor_h],
                        TextEdit::multiline(&mut state.code)
                            .font(mono.clone())
                            .code_editor()
                            .text_color(Color32::from_rgb(0xd6, 0xde, 0xeb)),
                    );
                });

            ui.add_space(6.0);
            if !state.output.is_empty() {
                ScrollArea::vertical()
                    .id_salt("js_out_scroll")
                    .max_height(60.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&state.output)
                                .font(mono.clone())
                                .color(Color32::from_rgb(0xad, 0xdb, 0x67)),
                        );
                    });
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                let run_btn = egui::Button::new(RichText::new("Run").color(Color32::WHITE))
                    .fill(palette.c1)
                    .rounding(egui::Rounding::same(4.0));
                if ui.add_sized([72.0, 32.0], run_btn).clicked() {
                    state.output = run_js_with_node(&state.code);
                }
            });
        });
}

fn run_js_with_node(code: &str) -> String {
    match Command::new("node").arg("-e").arg(code).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let combined = format!("{stdout}{stderr}");
            if combined.trim().is_empty() {
                "(no output)".to_owned()
            } else {
                combined.trim().to_owned()
            }
        }
        Err(_) => "Node.js not found on PATH. Install Node.js to execute JS code.".to_owned(),
    }
}
