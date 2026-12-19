use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, FontFamily, FontId, Key, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::state::OsEvent;
use crate::theme::Palette;

pub struct EditorTab {
    pub title: String,
    pub path: Option<PathBuf>,
    pub content: String,
    pub dirty: bool,
}

pub struct CodeEditorState {
    pub tabs: Vec<EditorTab>,
    pub active: usize,
    pub path_bar: String,
    pub font_size: f32,
    pub status: String,
}

impl CodeEditorState {
    pub fn new() -> Self {
        Self {
            tabs: vec![EditorTab {
                title: "welcome.rs".to_owned(),
                path: None,
                content: "// Welcome to Windox Code Editor\n// Open a file from File Explorer or type a path above.\n\nfn main() {\n    println!(\"Hello, Windox!\");\n}\n".to_owned(),
                dirty: false,
            }],
            active: 0,
            path_bar: String::new(),
            font_size: 14.0,
            status: "Ready".to_owned(),
        }
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Some(idx) = self
            .tabs
            .iter()
            .position(|t| t.path.as_ref() == Some(&path))
        {
            self.active = idx;
            return;
        }
        match fs::read_to_string(&path) {
            Ok(content) => {
                let title = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "untitled".to_owned());
                self.path_bar = path.to_string_lossy().into_owned();
                self.tabs.push(EditorTab {
                    title,
                    path: Some(path),
                    content,
                    dirty: false,
                });
                self.active = self.tabs.len() - 1;
                self.status = "File opened".to_owned();
            }
            Err(err) => {
                self.status = format!("Open error: {err}");
            }
        }
    }

    fn save_active(&mut self, events: &mut Vec<OsEvent>) {
        if self.tabs.is_empty() {
            return;
        }
        let target_path = self.tabs[self.active]
            .path
            .clone()
            .or_else(|| {
                let trimmed = self.path_bar.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(trimmed))
                }
            });

        let Some(path) = target_path else {
            self.status = "Enter a file path in the bar above before saving.".to_owned();
            return;
        };

        let content = self.tabs[self.active].content.clone();
        match fs::write(&path, content) {
            Ok(()) => {
                let tab = &mut self.tabs[self.active];
                tab.path = Some(path.clone());
                tab.title = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "saved".to_owned());
                tab.dirty = false;
                self.status = format!("Saved {}", path.display());
                events.push(OsEvent::PushNoti {
                    title: "VSCode".to_owned(),
                    content: format!("Saved {}", tab.title),
                });
            }
            Err(err) => {
                self.status = format!("Save error: {err}");
            }
        }
    }
}

fn detect_language(title: &str) -> &'static str {
    let ext = Path::new(title)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "rs" => "Rust",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "py" => "Python",
        "html" | "htm" => "HTML",
        "css" | "scss" => "CSS/SCSS",
        "svelte" => "Svelte",
        "json" => "JSON",
        "toml" => "TOML",
        "md" => "Markdown",
        "yaml" | "yml" => "YAML",
        "c" | "h" => "C",
        "cpp" | "hpp" => "C++",
        _ => "Plain Text",
    }
}

pub fn render(
    ui: &mut Ui,
    state: &mut CodeEditorState,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    let editor_bg = Color32::from_rgb(0x01, 0x16, 0x27);
    let gutter_bg = Color32::from_rgb(0x0b, 0x22, 0x36);

    // Ctrl+S shortcut
    if ui.input(|i| i.modifiers.command && i.key_pressed(Key::S)) {
        state.save_active(events);
    }

    // Top file bar
    egui::Frame::none()
        .fill(palette.c2)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("New").clicked() {
                    let n = state.tabs.len() + 1;
                    state.tabs.push(EditorTab {
                        title: format!("untitled_{n}.txt"),
                        path: None,
                        content: String::new(),
                        dirty: false,
                    });
                    state.active = state.tabs.len() - 1;
                }
                if ui.small_button("Save").clicked() {
                    state.save_active(events);
                }

                let bar_w = (ui.available_width() - 170.0).max(90.0);
                ui.add_sized(
                    [bar_w, 22.0],
                    TextEdit::singleline(&mut state.path_bar)
                        .hint_text("Path to open/save...")
                        .text_color(Color32::WHITE),
                );

                if ui.small_button("Open").clicked() && !state.path_bar.trim().is_empty() {
                    let p = PathBuf::from(state.path_bar.trim());
                    state.open_file(p);
                }
                if ui.small_button("vscode.dev").clicked() {
                    let _ = open::that("https://vscode.dev/");
                }
            });
        });

    // Tab strip
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(4.0, 2.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut close_idx = None;
                for (i, tab) in state.tabs.iter().enumerate() {
                    let active = i == state.active;
                    let label = if tab.dirty {
                        format!("{} *", tab.title)
                    } else {
                        tab.title.clone()
                    };
                    let btn = egui::Button::new(RichText::new(label).color(if active {
                        Color32::WHITE
                    } else {
                        palette.c4
                    }))
                    .fill(if active { editor_bg } else { palette.c1 })
                    .rounding(egui::Rounding::same(3.0));
                    if ui.add(btn).clicked() {
                        state.active = i;
                        if let Some(p) = &tab.path {
                            state.path_bar = p.to_string_lossy().into_owned();
                        }
                    }
                    if state.tabs.len() > 1 && ui.small_button("x").clicked() {
                        close_idx = Some(i);
                    }
                }
                if let Some(idx) = close_idx {
                    state.tabs.remove(idx);
                    if state.active >= state.tabs.len() {
                        state.active = state.tabs.len() - 1;
                    }
                }
            });
        });

    // Editor area with line numbers
    let mono = FontId::new(state.font_size, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    let avail_h = (ui.available_height() - 28.0).max(80.0);

    if let Some(tab) = state.tabs.get_mut(state.active) {
        let line_count = tab.content.lines().count().max(1);
        let char_count = tab.content.chars().count();
        let lang = detect_language(&tab.title);

        ScrollArea::vertical()
            .id_salt("code_editor_scroll")
            .max_height(avail_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // Line number gutter
                    egui::Frame::none()
                        .fill(gutter_bg)
                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                        .show(ui, |ui| {
                            let nums: String = (1..=line_count)
                                .map(|n| format!("{n:>3}"))
                                .collect::<Vec<_>>()
                                .join("\n");
                            ui.label(
                                RichText::new(nums)
                                    .font(mono.clone())
                                    .color(Color32::from_rgb(0x5f, 0x7e, 0x97)),
                            );
                        });

                    // Code text area
                    let edit = egui::Frame::none()
                        .fill(editor_bg)
                        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                        .show(ui, |ui| {
                            ui.add_sized(
                                [ui.available_width().max(200.0), avail_h - 8.0],
                                TextEdit::multiline(&mut tab.content)
                                    .font(mono.clone())
                                    .code_editor()
                                    .frame(false)
                                    .text_color(Color32::from_rgb(0xd6, 0xde, 0xeb)),
                            )
                        })
                        .inner;

                    if edit.changed() {
                        tab.dirty = true;
                    }
                });
            });

        // Status bar
        egui::Frame::none()
            .fill(palette.c1)
            .inner_margin(egui::Margin::symmetric(8.0, 3.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{lang}  |  Lines: {line_count}  |  Chars: {char_count}  |  {}",
                            state.status
                        ))
                        .color(palette.c5)
                        .size(12.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Slider::new(&mut state.font_size, 11.0..=24.0)
                                .show_value(true)
                                .text("pt"),
                        );
                    });
                });
            });
    }
}
