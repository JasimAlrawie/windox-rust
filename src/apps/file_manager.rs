use std::fs;
use std::path::{Path, PathBuf};

pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
}

pub struct FileManagerState {
    pub current_dir: PathBuf,
    pub filter: String,
    pub selected: Option<PathBuf>,
    pub status: String,
    pub entries: Vec<FileEntry>,
}

impl FileManagerState {
    pub fn new() -> Self {
        let start = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut s = Self {
            current_dir: start,
            filter: String::new(),
            selected: None,
            status: String::new(),
            entries: Vec::new(),
        };
        s.refresh();
        s
    }

    pub fn navigate(&mut self, dir: PathBuf) {
        if dir.is_dir() {
            self.current_dir = dir;
            self.selected = None;
            self.refresh();
        }
    }

    pub fn go_up(&mut self) {
        if let Some(parent) = self.current_dir.parent().map(Path::to_path_buf) {
            self.navigate(parent);
        }
    }

    pub fn go_home(&mut self) {
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        self.navigate(home);
    }

    pub fn create_file(&mut self, name: &str) {
        let target = self.current_dir.join(name);
        match fs::write(&target, "") {
            Ok(()) => {
                self.status = format!("Created {name}");
                self.refresh();
            }
            Err(e) => self.status = format!("Error: {e}"),
        }
    }

    pub fn create_folder(&mut self, name: &str) {
        let target = self.current_dir.join(name);
        match fs::create_dir(&target) {
            Ok(()) => {
                self.status = format!("Created folder {name}");
                self.refresh();
            }
            Err(e) => self.status = format!("Error: {e}"),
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
                    items.push(FileEntry {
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
            Err(err) => self.status = format!("Error: {err}"),
        }
        self.entries = items;
    }
}

pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

pub fn is_text_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "rs" | "js" | "ts" | "py" | "txt" | "md" | "toml" | "json" | "yaml" | "yml" | "html"
            | "css" | "scss" | "svelte" | "xml" | "ini" | "sh" | "bat" | "ps1" | "c" | "cpp"
            | "h" | "go" | "java" | "sql" | "csv" | "log" | ""
    )
}
