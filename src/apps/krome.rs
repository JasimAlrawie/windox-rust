use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui::{self, Color32, FontFamily, FontId, Image, Key, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::{KROME_ARROW_SVG, KROME_HOME_SVG, UBUNTU_MONO_FAMILY};
use crate::theme::Palette;

pub struct KromeState {
    pub url: String,
    pub history: Vec<String>,
    pub history_pos: usize,
    pub content: String,
    pub status: String,
    pub loading: bool,
    pub pending: Option<Receiver<Result<String, String>>>,
}

impl KromeState {
    pub fn new() -> Self {
        let mut s = Self {
            url: "http://www.bing.com".to_owned(),
            history: vec!["http://www.bing.com".to_owned()],
            history_pos: 0,
            content: String::new(),
            status: "Ready".to_owned(),
            loading: false,
            pending: None,
        };
        s.start_fetch("http://www.bing.com");
        s
    }

    pub fn navigate(&mut self, raw: &str) {
        let normalized = if raw.starts_with("http://") || raw.starts_with("https://") {
            raw.to_owned()
        } else {
            format!("https://{raw}")
        };
        self.url = normalized.clone();
        if self.history_pos + 1 < self.history.len() {
            self.history.truncate(self.history_pos + 1);
        }
        if self.history.last().map(String::as_str) != Some(normalized.as_str()) {
            self.history.push(normalized.clone());
            self.history_pos = self.history.len() - 1;
        }
        self.start_fetch(&normalized);
    }

    fn start_fetch(&mut self, url: &str) {
        self.loading = true;
        self.status = format!("Loading {url}...");
        let target = url.to_owned();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        thread::spawn(move || {
            let res = ureq::get(&target)
                .call()
                .and_then(|r| r.into_string().map_err(ureq::Error::from))
                .map_err(|e| e.to_string());
            let _ = tx.send(res);
        });
    }

    fn poll(&mut self) {
        if let Some(rx) = self.pending.take() {
            match rx.try_recv() {
                Ok(Ok(body)) => {
                    self.loading = false;
                    self.status = format!("Loaded {} bytes", body.len());
                    self.content = body;
                }
                Ok(Err(err)) => {
                    self.loading = false;
                    self.status = format!("Fetch error: {err}");
                    self.content = format!("Could not fetch page: {err}");
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.pending = Some(rx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.loading = false;
                    self.status = "Request cancelled".to_owned();
                }
            }
        }
    }
}

pub fn render(ui: &mut Ui, state: &mut KromeState, palette: Palette) {
    state.poll();

    // Header bar matching src/lib/apps/Krome/index.svelte
    egui::Frame::none()
        .fill(palette.c2)
        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let home_btn = ui.add(
                    egui::ImageButton::new(
                        Image::from_bytes("bytes://krome_home.svg", KROME_HOME_SVG)
                            .fit_to_exact_size(egui::vec2(18.0, 18.0))
                            .tint(palette.c5),
                    )
                    .frame(false),
                );
                if home_btn.clicked() {
                    state.navigate("http://www.bing.com");
                }

                let back_btn = ui.add(
                    egui::ImageButton::new(
                        Image::from_bytes("bytes://krome_bw.svg", KROME_ARROW_SVG)
                            .fit_to_exact_size(egui::vec2(18.0, 18.0))
                            .uv(egui::Rect::from_min_max(
                                egui::pos2(1.0, 0.0),
                                egui::pos2(0.0, 1.0),
                            ))
                            .tint(palette.c5),
                    )
                    .frame(false),
                );
                if back_btn.clicked() && state.history_pos > 0 {
                    state.history_pos -= 1;
                    let target = state.history[state.history_pos].clone();
                    state.url = target.clone();
                    state.start_fetch(&target);
                }

                let fw_btn = ui.add(
                    egui::ImageButton::new(
                        Image::from_bytes("bytes://krome_fw.svg", KROME_ARROW_SVG)
                            .fit_to_exact_size(egui::vec2(18.0, 18.0))
                            .tint(palette.c5),
                    )
                    .frame(false),
                );
                if fw_btn.clicked() && state.history_pos + 1 < state.history.len() {
                    state.history_pos += 1;
                    let target = state.history[state.history_pos].clone();
                    state.url = target.clone();
                    state.start_fetch(&target);
                }

                let input_w = (ui.available_width() - 120.0).max(80.0);
                let resp = ui.add_sized(
                    [input_w, 24.0],
                    TextEdit::singleline(&mut state.url)
                        .hint_text("Search...")
                        .text_color(Color32::WHITE),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    let target = state.url.clone();
                    state.navigate(&target);
                }

                if ui
                    .add(
                        egui::Button::new(RichText::new("Open").color(palette.c5))
                            .fill(palette.c1)
                            .rounding(egui::Rounding::same(4.0)),
                    )
                    .clicked()
                {
                    let _ = open::that(&state.url);
                }
            });
        });

    // Status + fetched preview body
    let mono = FontId::new(12.5, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    egui::Frame::none()
        .fill(palette.c0)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.label(
                RichText::new(&state.status)
                    .color(palette.c4)
                    .size(12.5),
            );
            ui.separator();
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let preview = if state.content.len() > 16_000 {
                        &state.content[..16_000]
                    } else {
                        &state.content
                    };
                    ui.label(RichText::new(preview).font(mono).color(palette.c5));
                });
        });
}
