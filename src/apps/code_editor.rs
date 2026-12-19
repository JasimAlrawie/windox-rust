use std::fs;
use std::path::{Path, PathBuf};

pub struct EditorTab {
    pub title: String,
    pub path: Option<PathBuf>,
    pub content: String,
    pub dirty: bool,
}

pub struct CodeEditorState {
    pub tabs: Vec<EditorTab>,
    pub active: usize,
    pub status: String,
}

impl CodeEditorState {
    pub fn new() -> Self {
        Self {
            tabs: vec![EditorTab {
                title: "welcome.rs".to_owned(),
                path: None,
                content: "// Windox Code Editor (GPUI)\n// Open files from File Explorer or type directly here.\n\nfn main() {\n    println!(\"Hello from Windox!\");\n}\n".to_owned(),
                dirty: false,
            }],
            active: 0,
            status: "Ready".to_owned(),
        }
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Some(i) = self.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
            self.active = i;
            return;
        }
        match fs::read_to_string(&path) {
            Ok(content) => {
                let title = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "untitled".to_owned());
                self.tabs.push(EditorTab {
                    title,
                    path: Some(path),
                    content,
                    dirty: false,
                });
                self.active = self.tabs.len() - 1;
                self.status = "Opened".to_owned();
            }
            Err(e) => self.status = format!("Open error: {e}"),
        }
    }

    pub fn new_tab(&mut self) {
        let n = self.tabs.len() + 1;
        self.tabs.push(EditorTab {
            title: format!("untitled_{n}.txt"),
            path: None,
            content: String::new(),
            dirty: false,
        });
        self.active = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 || idx >= self.tabs.len() {
            return;
        }
        self.tabs.remove(idx);
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
    }

    pub fn save_active(&mut self) -> Result<String, String> {
        let tab = &mut self.tabs[self.active];
        let path = tab
            .path
            .clone()
            .unwrap_or_else(|| PathBuf::from(&tab.title));
        fs::write(&path, &tab.content).map_err(|e| e.to_string())?;
        tab.path = Some(path.clone());
        tab.dirty = false;
        let msg = format!("Saved {}", tab.title);
        self.status = msg.clone();
        Ok(msg)
    }

    pub fn push_str(&mut self, s: &str) {
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.content.push_str(s);
            tab.dirty = true;
        }
    }

    pub fn backspace(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active) {
            tab.content.pop();
            tab.dirty = true;
        }
    }

    pub fn language(title: &str) -> &'static str {
        let ext = Path::new(title)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match ext.as_str() {
            "rs" => "Rust",
            "js" | "mjs" => "JavaScript",
            "ts" | "tsx" => "TypeScript",
            "py" => "Python",
            "html" => "HTML",
            "css" | "scss" => "CSS",
            "json" => "JSON",
            "toml" => "TOML",
            "md" => "Markdown",
            _ => "Plain Text",
        }
    }
}
