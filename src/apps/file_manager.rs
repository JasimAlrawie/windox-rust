use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, FontFamily, FontId, RichText, ScrollArea, Sense, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::state::OsEvent;
use crate::theme::Palette;

#[derive(Clone)]
struct DirEntryInfo {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

pub struct FileManagerState {
    pub current_dir: PathBuf,
    pub path_input: String,
    pub search: String,
    pub selected: Option<PathBuf>,
    pub new_item_name: String,
    pub show_new_dialog: Option<NewItemKind>,
    pub status: String,
    entries: Vec<DirEntryInfo>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewItemKind {
    File,
    Folder,
}

impl FileManagerState {
    pub fn new() -> Self {
        let start = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut s = Self {
            path_input: start.to_string_lossy().into_owned(),
            current_dir: start,
            search: String::new(),
            selected: None,
            new_item_name: String::new(),
            show_new_dialog: None,
            status: String::new(),
            entries: Vec::new(),
        };
        s.refresh();
        s
    }

    pub fn navigate(&mut self, dir: PathBuf) {
        if dir.is_dir() {
            self.current_dir = dir.clone();
            self.path_input = dir.to_string_lossy().into_owned();
            self.selected = None;
            self.refresh();
        } else {
            self.status = format!("Not a directory: {}", dir.display());
        }
    }

    pub fn refresh(&mut self) {
        let mut items = Vec::new();
        match fs::read_dir(&self.current_dir) {
            Ok(rd) => {
                for entry in rd.flatten() {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let meta = entry.metadata().ok();
                    let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                    let size = if is_dir {
                        0
                    } else {
                        meta.as_ref().map(|m| m.len()).unwrap_or(0)
                    };
                    items.push(DirEntryInfo {
                        name,
                        path,
                        is_dir,
                        size,
                    });
                }
                items.sort_by(|a, b| {
                    b.is_dir
                        .cmp(&a.is_dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                self.status = format!("{} items", items.len());
            }
            Err(err) => {
                self.status = format!("Error: {err}");
            }
        }
        self.entries = items;
    }
}

fn is_text_like(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "rs" | "js"
            | "ts"
            | "tsx"
            | "jsx"
            | "py"
            | "txt"
            | "md"
            | "toml"
            | "json"
            | "yaml"
            | "yml"
            | "html"
            | "css"
            | "scss"
            | "svelte"
            | "xml"
            | "ini"
            | "cfg"
            | "sh"
            | "bat"
            | "ps1"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "go"
            | "java"
            | "sql"
            | "csv"
            | "log"
            | "gitignore"
            | ""
    )
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn render(
    ui: &mut Ui,
    state: &mut FileManagerState,
    palette: Palette,
    events: &mut Vec<OsEvent>,
) {
    let mono = FontId::new(13.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));

    // Toolbar
    egui::Frame::none()
        .fill(palette.c2)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("Up").clicked() {
                    if let Some(parent) = state.current_dir.parent().map(Path::to_path_buf) {
                        state.navigate(parent);
                    }
                }
                if ui.small_button("Home").clicked() {
                    state.navigate(home_dir());
                }
                if ui.small_button("Refresh").clicked() {
                    state.refresh();
                }

                let path_w = (ui.available_width() - 160.0).max(100.0);
                let resp = ui.add_sized(
                    [path_w, 22.0],
                    TextEdit::singleline(&mut state.path_input)
                        .font(mono.clone())
                        .text_color(Color32::WHITE),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let p = PathBuf::from(state.path_input.trim());
                    state.navigate(p);
                }

                if ui.small_button("Go").clicked() {
                    let p = PathBuf::from(state.path_input.trim());
                    state.navigate(p);
                }
                if ui.small_button("+File").clicked() {
                    state.show_new_dialog = Some(NewItemKind::File);
                    state.new_item_name.clear();
                }
                if ui.small_button("+Dir").clicked() {
                    state.show_new_dialog = Some(NewItemKind::Folder);
                    state.new_item_name.clear();
                }
            });
        });

    // Optional new file/folder inline bar
    if let Some(kind) = state.show_new_dialog {
        egui::Frame::none()
            .fill(palette.c1)
            .inner_margin(egui::Margin::symmetric(8.0, 4.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let label = match kind {
                        NewItemKind::File => "New file:",
                        NewItemKind::Folder => "New folder:",
                    };
                    ui.label(RichText::new(label).color(palette.c5).size(13.0));
                    ui.add(
                        TextEdit::singleline(&mut state.new_item_name)
                            .desired_width(220.0)
                            .text_color(Color32::WHITE),
                    );
                    if ui.small_button("Create").clicked() && !state.new_item_name.trim().is_empty()
                    {
                        let target = state.current_dir.join(state.new_item_name.trim());
                        let res = match kind {
                            NewItemKind::File => fs::write(&target, ""),
                            NewItemKind::Folder => fs::create_dir(&target),
                        };
                        match res {
                            Ok(()) => {
                                state.status = format!("Created {}", state.new_item_name.trim());
                                state.show_new_dialog = None;
                                state.refresh();
                            }
                            Err(e) => state.status = format!("Create failed: {e}"),
                        }
                    }
                    if ui.small_button("Cancel").clicked() {
                        state.show_new_dialog = None;
                    }
                });
            });
    }

    // Search + action row
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [190.0, 20.0],
                    TextEdit::singleline(&mut state.search)
                        .hint_text("Filter files...")
                        .text_color(Color32::WHITE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_sel = state.selected.is_some();
                    if ui
                        .add_enabled(has_sel, egui::Button::new("Delete"))
                        .clicked()
                    {
                        if let Some(sel) = state.selected.take() {
                            events.push(OsEvent::MoveToBin { path: sel });
                            state.status = "Moved to Bin".to_owned();
                            state.refresh();
                        }
                    }
                    if ui
                        .add_enabled(has_sel, egui::Button::new("Edit in VSCode"))
                        .clicked()
                    {
                        if let Some(sel) = state.selected.clone() {
                            if sel.is_file() {
                                events.push(OsEvent::OpenInEditor { path: sel });
                            }
                        }
                    }
                    if ui
                        .add_enabled(has_sel, egui::Button::new("Open"))
                        .clicked()
                    {
                        if let Some(sel) = state.selected.clone() {
                            if sel.is_dir() {
                                state.navigate(sel);
                            } else if is_text_like(&sel) {
                                events.push(OsEvent::OpenInEditor { path: sel });
                            } else {
                                let _ = open::that(&sel);
                            }
                        }
                    }
                });
            });
        });

    // File list
    let q = state.search.to_ascii_lowercase();
    let list_h = (ui.available_height() - 26.0).max(60.0);
    let mut nav_target = None;

    ScrollArea::vertical()
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in &state.entries {
                if !q.is_empty() && !entry.name.to_ascii_lowercase().contains(&q) {
                    continue;
                }
                let is_sel = state.selected.as_ref() == Some(&entry.path);
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 24.0),
                    Sense::click(),
                );
                if is_sel {
                    ui.painter().rect_filled(rect, 2.0, palette.c2);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 2.0, palette.c1);
                }

                let badge = if entry.is_dir { "[DIR]" } else { "     " };
                let color = if entry.is_dir { palette.c4 } else { Color32::WHITE };

                ui.painter().text(
                    egui::pos2(rect.left() + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    format!("{badge}  {}", entry.name),
                    mono.clone(),
                    color,
                );
                if !entry.is_dir {
                    ui.painter().text(
                        egui::pos2(rect.right() - 10.0, rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        format_size(entry.size),
                        mono.clone(),
                        palette.c3,
                    );
                }

                if resp.clicked() {
                    state.selected = Some(entry.path.clone());
                }
                if resp.double_clicked() {
                    if entry.is_dir {
                        nav_target = Some(entry.path.clone());
                    } else if is_text_like(&entry.path) {
                        events.push(OsEvent::OpenInEditor {
                            path: entry.path.clone(),
                        });
                    } else {
                        let _ = open::that(&entry.path);
                    }
                }
            }
        });

    if let Some(dir) = nav_target {
        state.navigate(dir);
    }

    // Status bar
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(&state.status)
                    .color(palette.c5)
                    .size(12.0),
            );
        });
}
