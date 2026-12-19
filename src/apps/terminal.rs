use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::Local;

use crate::audio;
use crate::state::WindowSummary;
use crate::theme::ThemeKind;

#[derive(Clone, Copy)]
pub enum LogKind {
    Normal,
    Info,
    Success,
    Warn,
    Error,
    Prompt,
}

impl LogKind {
    pub fn hex(self) -> u32 {
        match self {
            LogKind::Normal => 0xe2e8f0,
            LogKind::Info => 0x7fdbff,
            LogKind::Success => 0x4ade80,
            LogKind::Warn => 0xfbbf24,
            LogKind::Error => 0xf87171,
            LogKind::Prompt => 0xa78bfa,
        }
    }
}

pub struct LogLine {
    pub text: String,
    pub kind: LogKind,
}

pub enum TermAction {
    RunApp(String),
    KillApp(String),
    ToggleDebug,
    ToggleFullscreen,
    SetTheme(ThemeKind),
    PushNoti(String, String),
    MoveToBin(PathBuf),
}

pub struct TerminalState {
    pub pid: u32,
    pub cwd: PathBuf,
    pub input: String,
    pub logs: Vec<LogLine>,
    pub history: Vec<String>,
    pub history_index: isize,
    vars: HashMap<String, String>,
}

impl TerminalState {
    pub fn new(pid: u32) -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            pid,
            cwd,
            input: String::new(),
            logs: vec![
                LogLine {
                    text: "Windox Terminal v3.0 (GPUI)".to_owned(),
                    kind: LogKind::Info,
                },
                LogLine {
                    text: "Type 'help' for commands. Use Enter to run, Up/Down for history.".to_owned(),
                    kind: LogKind::Normal,
                },
            ],
            history: Vec::new(),
            history_index: -1,
            vars: HashMap::new(),
        }
    }

    pub fn short_cwd(&self) -> String {
        self.cwd
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.cwd.to_string_lossy().into_owned())
    }

    fn log(&mut self, text: impl Into<String>, kind: LogKind) {
        self.logs.push(LogLine {
            text: text.into(),
            kind,
        });
        if self.logs.len() > 200 {
            self.logs.remove(0);
        }
    }

    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.history_index >= 0 {
            if let Some(h) = self.history.get(self.history_index as usize) {
                self.input = h.clone();
            }
            self.history_index = (self.history_index - 1).max(0);
        }
    }

    pub fn history_down(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let next = (self.history_index + 1).min(self.history.len() as isize - 1);
        if let Some(h) = self.history.get(next as usize) {
            self.input = h.clone();
        }
        self.history_index = next;
    }

    pub fn execute_current(&mut self, windows: &[WindowSummary]) -> Vec<TermAction> {
        let raw = std::mem::take(&mut self.input);
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return vec![];
        }

        self.log(format!("windox:{}> {trimmed}", self.short_cwd()), LogKind::Prompt);

        let expanded: Vec<String> = tokenize(trimmed)
            .into_iter()
            .map(|t| {
                if let Some(k) = t.strip_prefix('$') {
                    self.vars.get(k).cloned().unwrap_or_default()
                } else {
                    t
                }
            })
            .collect();

        let cmd = expanded[0].as_str();
        let args = &expanded[1..];
        let mut actions = Vec::new();

        match cmd {
            "help" => {
                for line in [
                    "ls/dir, cd, pwd, cat, mkdir, touch, rm",
                    "ps, kill <pid|*>, open/run <app>, exit",
                    "theme <default|night-owl>, fullscreen, toggle-debug",
                    "echo, def <k> <v>, vars, calc/eval <expr>, noti <title> <msg>",
                    "date, whoami, uname, history, curl <url>, beep, clear",
                ] {
                    self.log(line, LogKind::Info);
                }
            }
            "ls" | "dir" => match fs::read_dir(&self.cwd) {
                Ok(rd) => {
                    let mut rows: Vec<(bool, String)> = rd
                        .flatten()
                        .map(|e| {
                            let is_dir = e.metadata().map(|m| m.is_dir()).unwrap_or(false);
                            (is_dir, e.file_name().to_string_lossy().into_owned())
                        })
                        .collect();
                    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                    for (is_dir, name) in rows {
                        self.log(
                            if is_dir {
                                format!("[DIR] {name}")
                            } else {
                                format!("      {name}")
                            },
                            if is_dir { LogKind::Info } else { LogKind::Normal },
                        );
                    }
                }
                Err(e) => self.log(format!("ls error: {e}"), LogKind::Error),
            },
            "pwd" => self.log(self.cwd.display().to_string(), LogKind::Info),
            "cd" => {
                let target = if let Some(arg) = args.first() {
                    if arg == ".." {
                        self.cwd.parent().map(PathBuf::from).unwrap_or_else(|| self.cwd.clone())
                    } else {
                        let p = PathBuf::from(arg);
                        if p.is_absolute() { p } else { self.cwd.join(p) }
                    }
                } else {
                    std::env::var_os("USERPROFILE")
                        .or_else(|| std::env::var_os("HOME"))
                        .map(PathBuf::from)
                        .unwrap_or_else(|| self.cwd.clone())
                };
                if target.is_dir() {
                    self.cwd = target.canonicalize().unwrap_or(target);
                } else {
                    self.log("directory not found", LogKind::Error);
                }
            }
            "cat" => {
                if let Some(name) = args.first() {
                    match fs::read_to_string(self.cwd.join(name)) {
                        Ok(body) => {
                            let snippet = if body.len() > 2000 { &body[..2000] } else { &body };
                            self.log(snippet.to_owned(), LogKind::Normal);
                        }
                        Err(e) => self.log(format!("cat error: {e}"), LogKind::Error),
                    }
                }
            }
            "mkdir" => {
                if let Some(name) = args.first() {
                    match fs::create_dir_all(self.cwd.join(name)) {
                        Ok(()) => self.log(format!("created {name}"), LogKind::Success),
                        Err(e) => self.log(format!("mkdir error: {e}"), LogKind::Error),
                    }
                }
            }
            "touch" => {
                if let Some(name) = args.first() {
                    match fs::write(self.cwd.join(name), "") {
                        Ok(()) => self.log(format!("created {name}"), LogKind::Success),
                        Err(e) => self.log(format!("touch error: {e}"), LogKind::Error),
                    }
                }
            }
            "rm" => {
                if let Some(name) = args.first() {
                    actions.push(TermAction::MoveToBin(self.cwd.join(name)));
                    self.log(format!("moved {name} to Bin"), LogKind::Warn);
                }
            }
            "ps" => {
                self.log("PID    STATUS      NAME", LogKind::Info);
                for w in windows {
                    let st = if w.minimized { "Minimized" } else if w.maximized { "Maximized" } else { "Active" };
                    self.log(format!("{:<6} {:<11} {}", w.pid, st, w.name), LogKind::Normal);
                }
            }
            "kill" => {
                if let Some(pid_arg) = args.first() {
                    actions.push(TermAction::KillApp(pid_arg.clone()));
                }
            }
            "exit" => actions.push(TermAction::KillApp(self.pid.to_string())),
            "run" | "open" => {
                if !args.is_empty() {
                    actions.push(TermAction::RunApp(args.join(" ")));
                }
            }
            "theme" => {
                if let Some(t) = args.first().and_then(|s| ThemeKind::parse(s)) {
                    actions.push(TermAction::SetTheme(t));
                    self.log(format!("theme -> {}", t.label()), LogKind::Success);
                } else {
                    self.log("usage: theme <default|night-owl>", LogKind::Warn);
                }
            }
            "fullscreen" => {
                actions.push(TermAction::ToggleFullscreen);
                self.log("fullscreen toggled", LogKind::Success);
            }
            "toggle-debug" => {
                actions.push(TermAction::ToggleDebug);
                self.log("debug toggled", LogKind::Success);
            }
            "noti" => {
                let title = args.first().cloned().unwrap_or_else(|| "Windox".to_owned());
                let content = if args.len() > 1 { args[1..].join(" ") } else { "Hello!".to_owned() };
                actions.push(TermAction::PushNoti(title, content));
            }
            "echo" => self.log(args.join(" "), LogKind::Normal),
            "clear" => self.logs.clear(),
            "def" => {
                if let (Some(k), Some(v)) = (args.first(), args.get(1)) {
                    self.vars.insert(k.clone(), v.clone());
                    self.log(format!("{k} = {v}"), LogKind::Success);
                }
            }
            "vars" => {
                let mut pairs: Vec<(String, String)> = self
                    .vars
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                pairs.sort_by(|a, b| a.0.cmp(&b.0));
                for (k, v) in pairs {
                    self.log(format!("{k} = {v}"), LogKind::Info);
                }
            }
            "calc" | "eval" => {
                match eval_expr(&args.join(" ")) {
                    Some(v) => self.log(v, LogKind::Success),
                    None => self.log("invalid expression", LogKind::Error),
                }
            }
            "date" => self.log(Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), LogKind::Info),
            "whoami" => {
                let u = std::env::var("USERNAME")
                    .or_else(|_| std::env::var("USER"))
                    .unwrap_or_else(|_| "windox-user".to_owned());
                self.log(u, LogKind::Info);
            }
            "uname" => self.log(
                format!("Windox {} ({})", std::env::consts::OS, std::env::consts::ARCH),
                LogKind::Info,
            ),
            "history" => {
                let lines: Vec<String> = self
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, h)| format!("{:>3}  {h}", i + 1))
                    .collect();
                for l in lines {
                    self.log(l, LogKind::Normal);
                }
            }
            "curl" => {
                if let Some(url) = args.first() {
                    match ureq::get(url).call().and_then(|r| r.into_string().map_err(ureq::Error::from)) {
                        Ok(body) => {
                            let s = if body.len() > 1500 { &body[..1500] } else { &body };
                            self.log(s.to_owned(), LogKind::Normal);
                        }
                        Err(e) => self.log(format!("curl error: {e}"), LogKind::Error),
                    }
                }
            }
            "beep" => {
                audio::play_notification();
                self.log("beep!", LogKind::Success);
            }
            _ => self.log(format!("unknown command: {cmd}"), LogKind::Error),
        }

        self.history.push(trimmed.to_owned());
        self.history_index = self.history.len() as isize - 1;
        actions
    }
}

fn tokenize(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for ch in input.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn eval_expr(expr: &str) -> Option<String> {
    let t = expr.trim();
    if let Ok(n) = t.parse::<f64>() {
        return Some(format!("{n}"));
    }
    for op in ['+', '-', '*', '/', '%'] {
        if let Some((a, b)) = t.split_once(op) {
            if let (Ok(x), Ok(y)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                let r = match op {
                    '+' => x + y,
                    '-' => x - y,
                    '*' => x * y,
                    '/' => x / y,
                    '%' => x % y,
                    _ => unreachable!(),
                };
                return Some(if r.fract() == 0.0 && r.abs() < 1e15 {
                    format!("{}", r as i64)
                } else {
                    format!("{r}")
                });
            }
        }
    }
    None
}
