use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use chrono::Local;
use eframe::egui::{self, Color32, FontFamily, FontId, Key, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::audio;
use crate::state::{OsEvent, WindowSummary};
use crate::theme::{Palette, ThemeKind};

#[derive(Clone, Copy)]
enum LogKind {
    Normal,
    Info,
    Success,
    Warn,
    Error,
    Prompt,
}

impl LogKind {
    fn color(self) -> Color32 {
        match self {
            LogKind::Normal => Color32::WHITE,
            LogKind::Info => Color32::from_rgb(0x7f, 0xdb, 0xff),
            LogKind::Success => Color32::from_rgb(0xad, 0xdb, 0x67),
            LogKind::Warn => Color32::from_rgb(0xff, 0xcb, 0x6b),
            LogKind::Error => Color32::from_rgb(0xff, 0x58, 0x74),
            LogKind::Prompt => Color32::from_rgb(0xc7, 0x92, 0xea),
        }
    }
}

struct LogLine {
    text: String,
    kind: LogKind,
}

struct CommandDef {
    help: &'static str,
}

pub struct TerminalState {
    pub pid: u32,
    pub cwd: PathBuf,
    pub input: String,
    logs: Vec<LogLine>,
    pub history: Vec<String>,
    pub history_index: isize,
    pub vars: HashMap<String, String>,
    pub focus_requested: bool,
    pub pending_curl: Vec<Receiver<Result<String, String>>>,
    commands: HashMap<&'static str, CommandDef>,
}

impl TerminalState {
    pub fn new(pid: u32) -> Self {
        let mut commands = HashMap::new();
        commands.insert("help", CommandDef { help: "help [command]" });
        commands.insert("ls", CommandDef { help: "list files in current directory" });
        commands.insert("dir", CommandDef { help: "alias for ls" });
        commands.insert("cd", CommandDef { help: "cd <path>" });
        commands.insert("pwd", CommandDef { help: "print working directory" });
        commands.insert("cat", CommandDef { help: "cat <file>" });
        commands.insert("mkdir", CommandDef { help: "mkdir <folder>" });
        commands.insert("touch", CommandDef { help: "touch <file>" });
        commands.insert("rm", CommandDef { help: "rm <path> (moves to Bin)" });
        commands.insert("ps", CommandDef { help: "list running Windox windows" });
        commands.insert("kill", CommandDef { help: "kill <PID|*>" });
        commands.insert("get-pid", CommandDef { help: "get terminal PID" });
        commands.insert("eval", CommandDef { help: "eval <expr> (arithmetic)" });
        commands.insert("calc", CommandDef { help: "alias for eval" });
        commands.insert("echo", CommandDef { help: "echo <text>" });
        commands.insert("exit", CommandDef { help: "close the Terminal" });
        commands.insert("clear", CommandDef { help: "clear terminal logs" });
        commands.insert("toggle-debug", CommandDef { help: "toggle debug mode ON/OFF" });
        commands.insert("fullscreen", CommandDef { help: "toggle fullscreen window" });
        commands.insert("theme", CommandDef { help: "theme <default|night-owl>" });
        commands.insert("run", CommandDef { help: "run <appName>" });
        commands.insert("open", CommandDef { help: "alias for run <appName>" });
        commands.insert("noti", CommandDef { help: "noti <title> <message>" });
        commands.insert("dispatch", CommandDef { help: "dispatch <Event> [key=value...]" });
        commands.insert("curl", CommandDef { help: "curl <url>" });
        commands.insert("def", CommandDef { help: "def <key> <value>" });
        commands.insert("vars", CommandDef { help: "print defined variables" });
        commands.insert("date", CommandDef { help: "show current date & time" });
        commands.insert("whoami", CommandDef { help: "show current user" });
        commands.insert("uname", CommandDef { help: "show OS & architecture" });
        commands.insert("history", CommandDef { help: "show command history" });
        commands.insert("beep", CommandDef { help: "play notification sound" });

        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        Self {
            pid,
            cwd,
            input: String::new(),
            logs: vec![
                LogLine {
                    text: "Windox Terminal v2.0 (Native Rust)".to_owned(),
                    kind: LogKind::Info,
                },
                LogLine {
                    text: "Copyright (C) jasimdev Corporation. Type 'help' for commands.".to_owned(),
                    kind: LogKind::Normal,
                },
            ],
            history: Vec::new(),
            history_index: -1,
            vars: HashMap::new(),
            focus_requested: true,
            pending_curl: Vec::new(),
            commands,
        }
    }

    fn log(&mut self, text: impl Into<String>, kind: LogKind) {
        self.logs.push(LogLine {
            text: text.into(),
            kind,
        });
    }

    pub fn poll_background(&mut self) {
        let mut remaining = Vec::new();
        for rx in std::mem::take(&mut self.pending_curl) {
            match rx.try_recv() {
                Ok(Ok(body)) => {
                    self.log("request completed", LogKind::Success);
                    let preview = if body.len() > 2500 {
                        format!("{}...\n[truncated {} bytes]", &body[..2500], body.len())
                    } else {
                        body
                    };
                    self.log(preview, LogKind::Normal);
                }
                Ok(Err(err)) => {
                    self.log(format!("curl error: {err}"), LogKind::Error);
                }
                Err(mpsc::TryRecvError::Empty) => remaining.push(rx),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.log("request failed", LogKind::Error);
                }
            }
        }
        self.pending_curl = remaining;
    }

    fn autocomplete(&mut self) {
        let trimmed = self.input.trim_start();
        if trimmed.is_empty() {
            return;
        }
        if !trimmed.contains(' ') {
            let mut matches: Vec<&str> = self
                .commands
                .keys()
                .copied()
                .filter(|c| c.starts_with(trimmed))
                .collect();
            matches.sort_unstable();
            if matches.len() == 1 {
                self.input = format!("{} ", matches[0]);
            } else if matches.len() > 1 {
                self.log(matches.join("  "), LogKind::Info);
            }
        } else if let Some((prefix, partial)) = trimmed.rsplit_once(' ') {
            if let Ok(rd) = fs::read_dir(&self.cwd) {
                let mut matches: Vec<String> = rd
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.starts_with(partial))
                    .collect();
                matches.sort();
                if matches.len() == 1 {
                    self.input = format!("{prefix} {}", matches[0]);
                } else if matches.len() > 1 {
                    self.log(matches.join("  "), LogKind::Info);
                }
            }
        }
    }

    fn short_cwd(&self) -> String {
        self.cwd
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.cwd.to_string_lossy().into_owned())
    }

    fn execute(&mut self, raw: &str, windows: &[WindowSummary], events: &mut Vec<OsEvent>) {
        if raw.trim().is_empty() {
            return;
        }
        let prompt_echo = format!("Windox:{}> {raw}", self.short_cwd());
        self.log(prompt_echo, LogKind::Prompt);

        let tokens = tokenize_args(raw);
        if tokens.is_empty() {
            return;
        }

        let expanded: Vec<String> = tokens
            .into_iter()
            .map(|t| {
                if let Some(var_name) = t.strip_prefix('$') {
                    self.vars.get(var_name).cloned().unwrap_or_default()
                } else {
                    t
                }
            })
            .collect();

        let cmd = expanded[0].as_str();
        let args = &expanded[1..];

        match cmd {
            "help" => {
                if let Some(target) = args.first() {
                    if let Some(def) = self.commands.get(target.as_str()) {
                        self.log(format!("{target} - {}", def.help), LogKind::Info);
                    } else {
                        self.log("unknown command", LogKind::Error);
                    }
                } else {
                    let mut keys: Vec<&str> = self.commands.keys().copied().collect();
                    keys.sort_unstable();
                    for k in keys {
                        if let Some(def) = self.commands.get(k) {
                            self.log(format!("* {k:<13} - {}", def.help), LogKind::Normal);
                        }
                    }
                }
            }
            "ls" | "dir" => match fs::read_dir(&self.cwd) {
                Ok(rd) => {
                    let mut rows = Vec::new();
                    for entry in rd.flatten() {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        let is_dir = entry.metadata().map(|m| m.is_dir()).unwrap_or(false);
                        rows.push((is_dir, name));
                    }
                    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                    for (is_dir, name) in rows {
                        if is_dir {
                            self.log(format!("[DIR] {name}"), LogKind::Info);
                        } else {
                            self.log(format!("      {name}"), LogKind::Normal);
                        }
                    }
                }
                Err(e) => self.log(format!("ls error: {e}"), LogKind::Error),
            },
            "pwd" => {
                let s = self.cwd.display().to_string();
                self.log(s, LogKind::Info);
            }
            "cd" => {
                let target = if let Some(arg) = args.first() {
                    if arg == ".." {
                        self.cwd.parent().map(PathBuf::from).unwrap_or_else(|| self.cwd.clone())
                    } else {
                        let p = PathBuf::from(arg);
                        if p.is_absolute() {
                            p
                        } else {
                            self.cwd.join(p)
                        }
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
                    self.log(format!("cd: directory not found: {}", target.display()), LogKind::Error);
                }
            }
            "cat" => {
                if let Some(name) = args.first() {
                    let p = self.cwd.join(name);
                    match fs::read_to_string(&p) {
                        Ok(content) => {
                            let preview = if content.len() > 4000 {
                                format!("{}...\n[truncated]", &content[..4000])
                            } else {
                                content
                            };
                            self.log(preview, LogKind::Normal);
                        }
                        Err(e) => self.log(format!("cat error: {e}"), LogKind::Error),
                    }
                } else {
                    self.log("usage: cat <file>", LogKind::Warn);
                }
            }
            "mkdir" => {
                if let Some(name) = args.first() {
                    match fs::create_dir_all(self.cwd.join(name)) {
                        Ok(()) => self.log(format!("created directory {name}"), LogKind::Success),
                        Err(e) => self.log(format!("mkdir error: {e}"), LogKind::Error),
                    }
                }
            }
            "touch" => {
                if let Some(name) = args.first() {
                    match fs::write(self.cwd.join(name), "") {
                        Ok(()) => self.log(format!("created file {name}"), LogKind::Success),
                        Err(e) => self.log(format!("touch error: {e}"), LogKind::Error),
                    }
                }
            }
            "rm" => {
                if let Some(name) = args.first() {
                    events.push(OsEvent::MoveToBin {
                        path: self.cwd.join(name),
                    });
                    self.log(format!("sent {name} to Bin"), LogKind::Warn);
                }
            }
            "ps" => {
                self.log("PID    STATUS      NAME", LogKind::Info);
                for w in windows {
                    let st = if w.minimized {
                        "Minimized"
                    } else if w.maximized {
                        "Maximized"
                    } else {
                        "Active"
                    };
                    self.log(format!("{:<6} {:<11} {}", w.pid, st, w.name), LogKind::Normal);
                }
            }
            "kill" => {
                if let Some(apid) = args.first() {
                    events.push(OsEvent::KillApp {
                        pid_arg: apid.clone(),
                    });
                    self.log(format!("terminate signal sent for {apid}"), LogKind::Warn);
                }
            }
            "get-pid" => self.log(self.pid.to_string(), LogKind::Info),
            "eval" | "calc" => {
                let expr = args.join(" ");
                match eval_simple_expr(&expr) {
                    Some(v) => self.log(v, LogKind::Success),
                    None => self.log(
                        format!("unable to evaluate '{expr}' (supports +, -, *, /, %)"),
                        LogKind::Error,
                    ),
                }
            }
            "echo" => {
                self.log(args.join(" "), LogKind::Normal);
            }
            "exit" => events.push(OsEvent::KillApp {
                pid_arg: self.pid.to_string(),
            }),
            "clear" => self.logs.clear(),
            "toggle-debug" => {
                events.push(OsEvent::ToggleDebug);
                self.log("debug mode toggled", LogKind::Success);
            }
            "fullscreen" => {
                events.push(OsEvent::ToggleFullscreen);
                self.log("fullscreen toggled", LogKind::Success);
            }
            "theme" => {
                if let Some(t) = args.first() {
                    if let Some(kind) = ThemeKind::from_str(t) {
                        events.push(OsEvent::SetTheme(kind));
                        self.log(format!("theme set to {}", kind.label()), LogKind::Success);
                    } else {
                        self.log("themes: default, night-owl", LogKind::Warn);
                    }
                } else {
                    self.log("usage: theme <default|night-owl>", LogKind::Warn);
                }
            }
            "run" | "open" => {
                if let Some(name) = args.first() {
                    events.push(OsEvent::RunApp { name: args.join(" ") });
                    self.log(format!("launching {name}..."), LogKind::Info);
                }
            }
            "noti" => {
                let title = args.first().cloned().unwrap_or_else(|| "Windox".to_owned());
                let content = if args.len() > 1 {
                    args[1..].join(" ")
                } else {
                    "Notification from Terminal".to_owned()
                };
                events.push(OsEvent::PushNoti { title, content });
            }
            "dispatch" => {
                if let Some(eve_name) = args.first() {
                    let mut details = HashMap::new();
                    let props = &args[1..];
                    for p in props {
                        if let Some((k, v)) = p.split_once('=') {
                            details.insert(k.to_owned(), v.to_owned());
                        }
                    }
                    if eve_name == "push-noti" {
                        events.push(OsEvent::PushNoti {
                            title: details
                                .get("title")
                                .cloned()
                                .unwrap_or_else(|| "Windox".to_owned()),
                            content: details.get("content").cloned().unwrap_or_default(),
                        });
                    } else if eve_name == "run-app" {
                        if let Some(name) = details.get("name") {
                            events.push(OsEvent::RunApp { name: name.clone() });
                        }
                    } else if eve_name == "kill-app" {
                        if let Some(pid_arg) = details.get("pid") {
                            events.push(OsEvent::KillApp {
                                pid_arg: pid_arg.clone(),
                            });
                        }
                    } else {
                        events.push(OsEvent::Custom {
                            name: eve_name.clone(),
                            details,
                        });
                    }
                    self.log(
                        format!("event dispatched {eve_name} details{{{}}}", props.join(", ")),
                        LogKind::Success,
                    );
                }
            }
            "curl" => {
                if let Some(url) = args.first().cloned() {
                    self.log("fetching data...", LogKind::Info);
                    let (tx, rx) = mpsc::channel();
                    self.pending_curl.push(rx);
                    thread::spawn(move || {
                        let result = ureq::get(&url)
                            .call()
                            .and_then(|resp| resp.into_string().map_err(ureq::Error::from))
                            .map_err(|e| e.to_string());
                        let _ = tx.send(result);
                    });
                }
            }
            "def" => {
                if let (Some(k), Some(v)) = (args.first(), args.get(1)) {
                    self.vars.insert(k.clone(), v.clone());
                    self.log(format!("{k} = {v}"), LogKind::Success);
                }
            }
            "vars" => {
                let mut lines: Vec<(String, String)> = self
                    .vars
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                lines.sort_by(|a, b| a.0.cmp(&b.0));
                for (k, v) in lines {
                    self.log(format!("{k} = {v}"), LogKind::Info);
                }
            }
            "date" => {
                let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                self.log(now, LogKind::Info);
            }
            "whoami" => {
                let user = std::env::var("USERNAME")
                    .or_else(|_| std::env::var("USER"))
                    .unwrap_or_else(|_| "windox-user".to_owned());
                self.log(user, LogKind::Info);
            }
            "uname" => {
                self.log(
                    format!("Windox {} ({})", std::env::consts::OS, std::env::consts::ARCH),
                    LogKind::Info,
                );
            }
            "history" => {
                let hist: Vec<String> = self
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, h)| format!("{:>3}  {h}", i + 1))
                    .collect();
                for line in hist {
                    self.log(line, LogKind::Normal);
                }
            }
            "beep" => {
                audio::play_notification();
                self.log("beep!", LogKind::Success);
            }
            _ => self.log(format!("unknown command: {cmd} (try 'help')"), LogKind::Error),
        }

        self.history.push(raw.to_owned());
        self.history_index = self.history.len() as isize - 1;
    }
}

fn tokenize_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in input.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

fn eval_simple_expr(expr: &str) -> Option<String> {
    let trimmed = expr.trim();
    if let Ok(n) = trimmed.parse::<f64>() {
        return Some(format_num(n));
    }
    for op in ['+', '-', '*', '/', '%'] {
        if let Some((a, b)) = trimmed.split_once(op) {
            if let (Ok(lhs), Ok(rhs)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                let res = match op {
                    '+' => lhs + rhs,
                    '-' => lhs - rhs,
                    '*' => lhs * rhs,
                    '/' => lhs / rhs,
                    '%' => lhs % rhs,
                    _ => unreachable!(),
                };
                return Some(format_num(res));
            }
        }
    }
    None
}

fn format_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

pub fn render(
    ui: &mut Ui,
    state: &mut TerminalState,
    palette: Palette,
    windows: &[WindowSummary],
    events: &mut Vec<OsEvent>,
) {
    state.poll_background();

    let mono_font = FontId::new(14.5, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    let bg = Color32::from_rgb(0x0c, 0x0c, 0x0c);

    let frame = egui::Frame::none()
        .fill(bg)
        .inner_margin(egui::Margin::same(8.0));

    frame.show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("cwd: {}", state.cwd.display()))
                    .size(11.5)
                    .color(Color32::from_rgb(0x6c, 0x75, 0x7d)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Copy").clicked() {
                    let all_text: String = state
                        .logs
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(all_text);
                }
                if ui.small_button("Clear").clicked() {
                    state.logs.clear();
                }
            });
        });

        let scroll_h = (ui.available_height() - 6.0).max(80.0);
        ScrollArea::vertical()
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &state.logs {
                    ui.label(
                        RichText::new(&line.text)
                            .font(mono_font.clone())
                            .color(line.kind.color()),
                    );
                }

                ui.horizontal(|ui| {
                    let prompt = format!("Windox:{}>", state.short_cwd());
                    ui.label(
                        RichText::new(prompt)
                            .font(mono_font.clone())
                            .color(palette.c5),
                    );

                    let response = ui.add_sized(
                        [ui.available_width().max(120.0), 22.0],
                        TextEdit::singleline(&mut state.input)
                            .font(mono_font.clone())
                            .frame(false)
                            .text_color(Color32::WHITE),
                    );

                    if state.focus_requested {
                        response.request_focus();
                        state.focus_requested = false;
                    }

                    if response.has_focus() {
                        if ui.input(|i| i.key_pressed(Key::Tab)) {
                            state.autocomplete();
                        }
                        if ui.input(|i| i.key_pressed(Key::ArrowUp)) && !state.history.is_empty() {
                            if state.history_index >= 0 {
                                if let Some(h) = state.history.get(state.history_index as usize) {
                                    state.input = h.clone();
                                }
                                state.history_index = (state.history_index - 1).max(0);
                            }
                        }
                        if ui.input(|i| i.key_pressed(Key::ArrowDown)) && !state.history.is_empty()
                        {
                            let next = (state.history_index + 1)
                                .min(state.history.len() as isize - 1);
                            if let Some(h) = state.history.get(next as usize) {
                                state.input = h.clone();
                            }
                            state.history_index = next;
                        }
                    }

                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        let cmd = std::mem::take(&mut state.input);
                        state.execute(&cmd, windows, events);
                        response.request_focus();
                    }
                });
            });
    });
}
