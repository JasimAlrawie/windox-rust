use std::process::Command;

use eframe::egui::{self, Color32, FontFamily, FontId, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::theme::Palette;

pub struct PyPlaygroundState {
    pub code: String,
    pub output: String,
}

impl Default for PyPlaygroundState {
    fn default() -> Self {
        Self {
            code: "print(\"Hello from Windox Python Playground\")".to_owned(),
            output: String::new(),
        }
    }
}

pub fn render(ui: &mut Ui, state: &mut PyPlaygroundState, palette: Palette) {
    let mono = FontId::new(14.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));

    egui::Frame::none()
        .fill(palette.c0)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());

            let editor_h = (ui.available_height() - 120.0).max(80.0);
            ScrollArea::vertical()
                .id_salt("py_editor_scroll")
                .max_height(editor_h)
                .show(ui, |ui| {
                    ui.add_sized(
                        [ui.available_width(), editor_h],
                        TextEdit::multiline(&mut state.code)
                            .font(mono.clone())
                            .code_editor()
                            .text_color(Color32::WHITE),
                    );
                });

            ui.add_space(6.0);
            if !state.output.is_empty() {
                ScrollArea::vertical()
                    .id_salt("py_out_scroll")
                    .max_height(60.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&state.output)
                                .font(mono.clone())
                                .color(palette.c5),
                        );
                    });
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.horizontal(|ui| {
                    let run_btn = egui::Button::new(RichText::new("Run").color(Color32::WHITE))
                        .fill(palette.c1)
                        .rounding(egui::Rounding::same(4.0));
                    if ui.add_sized([72.0, 32.0], run_btn).clicked() {
                        state.output = run_python(&state.code);
                    }

                    let repl_btn =
                        egui::Button::new(RichText::new("Open PyScript REPL").color(palette.c5))
                            .fill(palette.c2)
                            .rounding(egui::Rounding::same(4.0));
                    if ui.add_sized([150.0, 32.0], repl_btn).clicked() {
                        let _ = open::that("https://pyscript.net/examples/repl.html");
                    }
                });
            });
        });
}

fn run_python(code: &str) -> String {
    for bin in ["python", "python3"] {
        if let Ok(out) = Command::new(bin).arg("-c").arg(code).output() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let combined = format!("{stdout}{stderr}");
            return if combined.trim().is_empty() {
                "(no output)".to_owned()
            } else {
                combined.trim().to_owned()
            };
        }
    }
    "Python not found on PATH. Install Python to execute scripts locally.".to_owned()
}
