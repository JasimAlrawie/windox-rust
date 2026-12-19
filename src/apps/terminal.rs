use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui::{self, Color32, FontFamily, FontId, Key, RichText, ScrollArea, TextEdit, Ui};

use crate::assets::UBUNTU_MONO_FAMILY;
use crate::state::OsEvent;
use crate::theme::Palette;

struct CommandDef {
    help: &'static str,
}

pub struct TerminalState {
    pub pid: u32,
    pub input: String,
    pub logs: Vec<String>,
    pub history: Vec<String>,
    pub history_index: isize,
    pub vars: HashMap<String, String>,
    pub focus_requested: bool,
    pub pending_curl: Vec<Receiver<String>>,
    commands: HashMap<&'static str, CommandDef>,
}

impl TerminalState {
    pub fn new(pid: u32) -> Self {
        let mut commands = HashMap::new();
        commands.insert("help", CommandDef { help: "help <command>" });
        commands.insert("kill", CommandDef { help: "kill <PID>" });
        commands.insert("get-pid", CommandDef { help: "get pid" });
        commands.insert("eval", CommandDef { help: "eval <expr>" });
        commands.insert("echo", CommandDef { help: "echo <something>" });
        commands.insert("exit", CommandDef { help: "close the Terminal" });
        commands.insert("clear", CommandDef { help: "clear logs" });
        commands.insert(
            "toggle-debug",
            CommandDef {
                help: "toggle debuging ON/OFF",
            },
        );
        commands.insert("run", CommandDef { help: "run <appName>" });
        commands.insert(
            "dispatch",
            CommandDef {
                help: "dispatch <Event> <details[key=value]...>",
            },
        );
        commands.insert("curl", CommandDef { help: "url <url>" });
        commands.insert("def", CommandDef { help: "define <key> <value>" });
        commands.insert(
            "vars",
            CommandDef {
                help: "print all varibles you defined",
            },
        );

        Self {
            pid,
            input: String::new(),
            logs: vec![
                "Windox Terminal".to_owned(),
                "Copyright (C) jasimdev Corporation. All rights reserved.".to_owned(),
            ],
            history: Vec::new(),
            history_index: -1,
            vars: HashMap::new(),
            focus_requested: true,
            pending_curl: Vec::new(),
            commands,
        }
    }

    pub fn poll_background(&mut self) {
        let mut remaining = Vec::new();
        for rx in self.pending_curl.drain(..) {
            match rx.try_recv() {
                Ok(msg) => {
                    self.logs.push("request completed".to_owned());
                    self.logs.push(msg);
                }
                Err(mpsc::TryRecvError::Empty) => remaining.push(rx),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.logs.push("request completed".to_owned());
                    self.logs.push("something went wrong".to_owned());
                }
            }
        }
        self.pending_curl = remaining;
    }

    fn execute(&mut self, raw: &str, events: &mut Vec<OsEvent>) {
        if raw.trim().is_empty() {
            return;
        }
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
                        self.logs.push(def.help.to_owned());
                    } else {
                        self.logs.push("unknowen command".to_owned());
                    }
                } else {
                    let mut keys: Vec<&str> = self.commands.keys().copied().collect();
                    keys.sort_unstable();
                    for k in keys {
                        if let Some(def) = self.commands.get(k) {
                            self.logs.push(format!("*{k} - {}", def.help));
                        }
                    }
                }
            }
            "kill" => {
                if let Some(apid) = args.first() {
                    events.push(OsEvent::KillApp {
                        pid_arg: apid.clone(),
                    });
                }
            }
            "get-pid" => {
                self.logs.push(self.pid.to_string());
            }
            "eval" => {
                let expr = args.join(" ");
                match eval_simple_expr(&expr) {
                    Some(v) => self.logs.push(v),
                    None => self.logs.push(format!(
                        "eval (native): unable to evaluate '{expr}' (basic arithmetic supported)"
                    )),
                }
            }
            "echo" => {
                if let Some(arg) = args.first() {
                    self.logs.push(arg.clone());
                } else {
                    self.logs.push(String::new());
                }
            }
            "exit" => {
                events.push(OsEvent::KillApp {
                    pid_arg: self.pid.to_string(),
                });
            }
            "clear" => {
                self.logs.clear();
            }
            "toggle-debug" => {
                events.push(OsEvent::ToggleDebug);
                self.logs.push("debug toggled".to_owned());
            }
            "run" => {
                if let Some(name) = args.first() {
                    events.push(OsEvent::RunApp { name: name.clone() });
                }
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
                    self.logs.push(format!(
                        "event dispatched {eve_name} detials{{{}}}",
                        props.join(", ")
                    ));
                }
            }
            "curl" => {
                if let Some(url) = args.first().cloned() {
                    self.logs.push("fetching data...".to_owned());
                    let (tx, rx) = mpsc::channel();
                    self.pending_curl.push(rx);
                    thread::spawn(move || {
                        let result = ureq::get(&url)
                            .call()
                            .and_then(|resp| resp.into_string().map_err(ureq::Error::from));
                        let body = match result {
                            Ok(text) => text,
                            Err(err) => format!("error: {err}"),
                        };
                        let _ = tx.send(body);
                    });
                }
            }
            "def" => {
                if let (Some(k), Some(v)) = (args.first(), args.get(1)) {
                    self.vars.insert(k.clone(), v.clone());
                    self.logs.push(format!("{k} = {v}"));
                }
            }
            "vars" => {
                let mut pairs: Vec<(&String, &String)> = self.vars.iter().collect();
                pairs.sort_by_key(|(k, _)| *k);
                for (k, v) in pairs {
                    self.logs.push(format!("{k} = {v}"));
                }
            }
            _ => {
                self.logs.push("unknowen command".to_owned());
            }
        }

        self.history.push(raw.to_owned());
        self.history_index = self.history.len() as isize - 1;
    }
}

/// Tokenizes whitespace-separated arguments with double-quote support
fn tokenize_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
            }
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

/// Lightweight safe arithmetic evaluator for Terminal `eval`
fn eval_simple_expr(expr: &str) -> Option<String> {
    let trimmed = expr.trim();
    if let Ok(n) = trimmed.parse::<f64>() {
        return Some(format_num(n));
    }
    for op in ['+', '-', '*', '/'] {
        if let Some((a, b)) = trimmed.split_once(op) {
            if let (Ok(lhs), Ok(rhs)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                let res = match op {
                    '+' => lhs + rhs,
                    '-' => lhs - rhs,
                    '*' => lhs * rhs,
                    '/' => lhs / rhs,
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
    events: &mut Vec<OsEvent>,
) {
    state.poll_background();

    let mono_font = FontId::new(16.0, FontFamily::Name(UBUNTU_MONO_FAMILY.into()));
    let bg = Color32::from_rgb(0x0c, 0x0c, 0x0c);

    let frame = egui::Frame::none()
        .fill(bg)
        .inner_margin(egui::Margin::same(8.0));

    frame.show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        ui.visuals_mut().widgets.inactive.bg_fill = palette.c1;
        ui.visuals_mut().widgets.hovered.bg_fill = palette.c2;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &state.logs {
                    ui.label(
                        RichText::new(line)
                            .font(mono_font.clone())
                            .color(Color32::WHITE),
                    );
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Windox>")
                            .font(mono_font.clone())
                            .color(Color32::WHITE),
                    );

                    let response = ui.add_sized(
                        [ui.available_width().max(120.0), 24.0],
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
                        if ui.input(|i| i.key_pressed(Key::ArrowUp)) && !state.history.is_empty() {
                            if state.history_index >= 0 {
                                let idx = state.history_index as usize;
                                if let Some(h) = state.history.get(idx) {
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
                        state.execute(&cmd, events);
                        response.request_focus();
                    }
                });
            });
    });
}
