use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use gpui::{
    div, img, prelude::*, px, rgb, rgba, svg, Context, Div, FocusHandle, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, Point, Pixels,
    SharedString, Stateful, Window,
};

use crate::apps::code_editor::CodeEditorState;
use crate::apps::extras::{AlarmState, PlaygroundState};
use crate::apps::file_manager::{format_size, is_text_file, FileManagerState};
use crate::apps::krome::KromeState;
use crate::apps::minecraft::{Block, MinecraftState, WORLD_H, WORLD_W};
use crate::apps::task_manager::{TaskManagerState, TaskTab};
use crate::apps::terminal::{TermAction, TerminalState};
use crate::audio;
use crate::state::{
    AppKind, Notification, RecycleItem, SettingsState, WallpaperKind, WindowSummary,
};
use crate::theme::{Palette, ThemeKind};

const NOTI_TTL: Duration = Duration::from_secs(5);
const BOOT_DURATION: Duration = Duration::from_millis(1200);

enum AppState {
    Files(FileManagerState),
    CodeEditor(CodeEditorState),
    Terminal(TerminalState),
    Minecraft(MinecraftState),
    TaskManager(TaskManagerState),
    Krome(KromeState),
    Alarm(AlarmState),
    Python(PlaygroundState),
    Js(PlaygroundState),
    Simple,
}

impl AppState {
    fn new(kind: AppKind, pid: u32) -> Self {
        match kind {
            AppKind::Files => Self::Files(FileManagerState::new()),
            AppKind::VSCode => Self::CodeEditor(CodeEditorState::new()),
            AppKind::Terminal => Self::Terminal(TerminalState::new(pid)),
            AppKind::Minecraft => Self::Minecraft(MinecraftState::new()),
            AppKind::TaskManager => Self::TaskManager(TaskManagerState::default()),
            AppKind::Krome => Self::Krome(KromeState::new()),
            AppKind::Alarm => Self::Alarm(AlarmState::default()),
            AppKind::PythonPlayground => Self::Python(PlaygroundState::new_python()),
            AppKind::JsPlayground => Self::Js(PlaygroundState::new_js()),
            _ => Self::Simple,
        }
    }
}

struct Win {
    pid: u32,
    kind: AppKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    minimized: bool,
    maximized: bool,
    opened_at: Instant,
    state: AppState,
}

struct DragState {
    pid: u32,
    start_mouse: Point<Pixels>,
    orig_x: f32,
    orig_y: f32,
}

pub struct WindoxShell {
    focus: FocusHandle,
    booted_at: Instant,
    boot_done: bool,
    welcome_sent: bool,

    next_pid: u32,
    next_noti_id: u64,
    windows: Vec<Win>,
    focused_pid: Option<u32>,
    notifications: Vec<Notification>,
    recycle_bin: Vec<RecycleItem>,
    settings: SettingsState,

    start_open: bool,
    start_search: String,
    drag: Option<DragState>,
}

impl WindoxShell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        audio::play_startup();

        // Background ticker for clock, boot screen, alarm stopwatch/timer, and notification TTL
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        app.tick();
                        cx.notify();
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        Self {
            focus,
            booted_at: Instant::now(),
            boot_done: false,
            welcome_sent: false,
            next_pid: 0,
            next_noti_id: 0,
            windows: Vec::new(),
            focused_pid: None,
            notifications: Vec::new(),
            recycle_bin: Vec::new(),
            settings: SettingsState::default(),
            start_open: false,
            start_search: String::new(),
            drag: None,
        }
    }

    fn tick(&mut self) {
        let elapsed = self.booted_at.elapsed();
        if !self.boot_done && elapsed >= BOOT_DURATION {
            self.boot_done = true;
        }
        if !self.welcome_sent && elapsed >= Duration::from_secs(4) {
            self.welcome_sent = true;
            self.push_noti("Windox", "Welcome to Windox 3.0 (GPUI)");
        }
        self.notifications
            .retain(|n| n.created_at.elapsed() < NOTI_TTL);

        let mut finished_alarms = 0usize;
        for win in &mut self.windows {
            if let AppState::Alarm(alarm) = &mut win.state {
                if alarm.tick() {
                    finished_alarms += 1;
                }
            }
        }
        for _ in 0..finished_alarms {
            self.push_noti("Alarm", "Countdown timer finished!");
        }
    }

    fn spawn_app(&mut self, kind: AppKind) {
        let pid = self.next_pid;
        self.next_pid += 1;
        let (w, h) = kind.default_size();
        let off = ((pid % 6) as f32) * 26.0;
        self.windows.push(Win {
            pid,
            kind,
            x: 110.0 + off,
            y: 44.0 + off,
            w,
            h,
            minimized: false,
            maximized: false,
            opened_at: Instant::now(),
            state: AppState::new(kind, pid),
        });
        self.focused_pid = Some(pid);
        self.start_open = false;
        self.start_search.clear();
    }

    fn focus_window(&mut self, pid: u32) {
        if let Some(idx) = self.windows.iter().position(|w| w.pid == pid) {
            let win = self.windows.remove(idx);
            self.windows.push(win);
            self.focused_pid = Some(pid);
        }
    }

    fn close_window(&mut self, pid: u32) {
        self.windows.retain(|w| w.pid != pid);
        self.focused_pid = self.windows.last().map(|w| w.pid);
    }

    fn open_in_editor(&mut self, path: PathBuf) {
        if let Some(idx) = self.windows.iter().position(|w| w.kind == AppKind::VSCode) {
            let win = &mut self.windows[idx];
            win.minimized = false;
            if let AppState::CodeEditor(ed) = &mut win.state {
                ed.open_file(path);
            }
            let pid = win.pid;
            self.focus_window(pid);
        } else {
            self.spawn_app(AppKind::VSCode);
            if let Some(win) = self.windows.last_mut() {
                if let AppState::CodeEditor(ed) = &mut win.state {
                    ed.open_file(path);
                }
            }
        }
    }

    fn move_to_bin(&mut self, path: PathBuf) {
        let is_dir = path.is_dir();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let bin_dir = std::env::temp_dir().join("windox_recycle_bin");
        let _ = fs::create_dir_all(&bin_dir);
        let dest = bin_dir.join(&name);
        if fs::rename(&path, &dest).is_ok() {
            self.recycle_bin.push(RecycleItem {
                name,
                original_path: path,
                is_dir,
            });
            self.push_noti("Bin", "Item moved to Recycle Bin");
        } else {
            self.push_noti("Bin", format!("Could not move {name} to Bin"));
        }
    }

    fn restore_from_bin(&mut self, index: usize) {
        if index < self.recycle_bin.len() {
            let item = self.recycle_bin.remove(index);
            let src = std::env::temp_dir()
                .join("windox_recycle_bin")
                .join(&item.name);
            if fs::rename(&src, &item.original_path).is_ok() {
                self.push_noti("Bin", format!("Restored {}", item.name));
            }
        }
    }

    fn empty_bin(&mut self) {
        let bin_dir = std::env::temp_dir().join("windox_recycle_bin");
        for item in self.recycle_bin.drain(..) {
            let t = bin_dir.join(&item.name);
            if item.is_dir {
                let _ = fs::remove_dir_all(t);
            } else {
                let _ = fs::remove_file(t);
            }
        }
        self.push_noti("Bin", "Recycle Bin emptied");
    }

    fn push_noti(&mut self, title: impl Into<String>, content: impl Into<String>) {
        let id = self.next_noti_id;
        self.next_noti_id += 1;
        self.notifications.push(Notification {
            id,
            title: title.into(),
            content: content.into(),
            created_at: Instant::now(),
        });
        audio::play_notification();
    }

    fn summaries(&self) -> Vec<WindowSummary> {
        self.windows
            .iter()
            .map(|w| WindowSummary {
                pid: w.pid,
                name: w.kind.name(),
                minimized: w.minimized,
                maximized: w.maximized,
                width: w.w,
                height: w.h,
                uptime_secs: w.opened_at.elapsed().as_secs(),
            })
            .collect()
    }

    fn apply_terminal_actions(&mut self, actions: Vec<TermAction>, window: &mut Window) {
        for act in actions {
            match act {
                TermAction::RunApp(name) => {
                    if let Some(kind) = AppKind::from_name(&name) {
                        self.spawn_app(kind);
                    }
                }
                TermAction::KillApp(pid_arg) => {
                    if pid_arg.trim() == "*" {
                        self.windows.clear();
                        self.focused_pid = None;
                    } else if let Ok(pid) = pid_arg.trim().parse::<u32>() {
                        self.close_window(pid);
                    }
                }
                TermAction::ToggleDebug => self.settings.debug_mode = !self.settings.debug_mode,
                TermAction::ToggleFullscreen => window.toggle_fullscreen(),
                TermAction::SetTheme(t) => self.settings.theme = t,
                TermAction::PushNoti(t, c) => self.push_noti(t, c),
                TermAction::MoveToBin(p) => self.move_to_bin(p),
            }
        }
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;

        if key == "f11" {
            window.toggle_fullscreen();
            cx.notify();
            return;
        }

        if self.start_open {
            match key {
                "escape" => self.start_open = false,
                "backspace" => {
                    self.start_search.pop();
                }
                "enter" => {
                    let q = self.start_search.to_ascii_lowercase();
                    if let Some(&first) = AppKind::ALL
                        .iter()
                        .find(|k| k.name().to_ascii_lowercase().contains(&q))
                    {
                        self.spawn_app(first);
                    }
                }
                _ => {
                    if let Some(ch) = &ev.keystroke.key_char {
                        self.start_search.push_str(ch);
                    }
                }
            }
            cx.notify();
            return;
        }

        let Some(fpid) = self.focused_pid else {
            return;
        };
        let summaries = self.summaries();
        let mut pending_actions = Vec::new();
        let mut save_msg: Option<Result<String, String>> = None;

        if let Some(win) = self.windows.iter_mut().find(|w| w.pid == fpid && !w.minimized) {
            match &mut win.state {
                AppState::Terminal(term) => match key {
                    "enter" => pending_actions = term.execute_current(&summaries),
                    "backspace" => {
                        term.input.pop();
                    }
                    "up" => term.history_up(),
                    "down" => term.history_down(),
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            term.input.push_str(ch);
                        }
                    }
                },
                AppState::CodeEditor(ed) => {
                    if ctrl && key == "s" {
                        save_msg = Some(ed.save_active());
                    } else if key == "enter" {
                        ed.push_str("\n");
                    } else if key == "tab" {
                        ed.push_str("    ");
                    } else if key == "backspace" {
                        ed.backspace();
                    } else if let Some(ch) = &ev.keystroke.key_char {
                        ed.push_str(ch);
                    }
                }
                AppState::Minecraft(mc) => match key {
                    "a" | "left" => mc.move_player(-1, false),
                    "d" | "right" => mc.move_player(1, false),
                    "w" | "up" | "space" => mc.move_player(0, true),
                    "1" => mc.selected_slot = 0,
                    "2" => mc.selected_slot = 1,
                    "3" => mc.selected_slot = 2,
                    "4" => mc.selected_slot = 3,
                    "5" => mc.selected_slot = 4,
                    "6" => mc.selected_slot = 5,
                    "7" => mc.selected_slot = 6,
                    "8" => mc.selected_slot = 7,
                    "9" => mc.selected_slot = 8,
                    _ => {}
                },
                _ => {}
            }
        }

        if !pending_actions.is_empty() {
            self.apply_terminal_actions(pending_actions, window);
        }
        if let Some(res) = save_msg {
            match res {
                Ok(msg) => self.push_noti("Code Editor", msg),
                Err(err) => self.push_noti("Code Editor", format!("Save error: {err}")),
            }
        }
        cx.notify();
    }

    fn render_boot(&self) -> Div {
        div()
            .size_full()
            .bg(rgb(0x09080f))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(18.0))
            .child(
                img(SharedString::from("logo.png"))
                    .w(px(120.0))
                    .h(px(120.0))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .text_size(px(30.0))
                    .text_color(rgb(0xf4f2fb))
                    .child("Windox"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(0xa78bfa))
                    .child("Starting GPU desktop..."),
            )
    }

    fn pill_button(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        bg: gpui::Rgba,
        hover_bg: gpui::Rgba,
        text_col: gpui::Rgba,
    ) -> Stateful<Div> {
        div()
            .id(id.into())
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(7.0))
            .bg(bg)
            .text_color(text_col)
            .text_size(px(12.0))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .child(label.into())
    }

    fn render_window_body(
        &self,
        win: &Win,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let pid = win.pid;
        let base = div().flex_1().flex().flex_col().overflow_hidden().size_full();

        match &win.state {
            AppState::Files(fm) => self.render_files(base, pid, fm, pal, cx),
            AppState::CodeEditor(ed) => self.render_code_editor(base, pid, ed, pal, cx),
            AppState::Terminal(term) => self.render_terminal(base, term, pal),
            AppState::Minecraft(mc) => self.render_minecraft(base, pid, mc, pal, cx),
            AppState::TaskManager(tm) => self.render_task_manager(base, pid, tm, pal, cx),
            AppState::Krome(kr) => self.render_krome(base, pid, kr, pal, cx),
            AppState::Alarm(al) => self.render_alarm(base, pid, al, pal, cx),
            AppState::Python(pg) | AppState::Js(pg) => self.render_playground(base, pid, pg, pal, cx),
            AppState::Simple => match win.kind {
                AppKind::Settings => self.render_settings(base, pal, cx),
                AppKind::Bin => self.render_bin(base, pal, cx),
                AppKind::Store => self.render_store(base, pal, cx),
                AppKind::Home => self.render_home(base, pal, cx),
                AppKind::KeloGram => self.render_kelogram(base, pal, cx),
                AppKind::Movies => self.render_movies(base, pal),
                AppKind::Voice => self.render_voice(base, pal, cx),
                AppKind::RedAlert2 => self.render_launcher(
                    base,
                    "RedAlert 2",
                    "https://emupedia.net/emupedia-game-ra2/",
                    pal,
                ),
                _ => base,
            },
        }
    }

    fn render_files(
        &self,
        base: Div,
        pid: u32,
        fm: &FileManagerState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut list = div().flex_1().flex().flex_col().gap(px(2.0)).p(px(8.0)).overflow_hidden();
        for (i, entry) in fm.entries.iter().take(24).enumerate() {
            let is_sel = fm.selected.as_ref() == Some(&entry.path);
            let row_bg = if is_sel { pal.accent_soft } else { rgba(0x00000000) };
            let entry_path = entry.path.clone();
            let is_dir = entry.is_dir;
            let row = div()
                .id(SharedString::from(format!("fm-row-{pid}-{i}")))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(row_bg)
                .cursor_pointer()
                .hover(move |s| s.bg(pal.surface_hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_dir {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.navigate(entry_path.clone());
                            }
                        }
                    } else if is_text_file(&entry_path) {
                        this.open_in_editor(entry_path.clone());
                    } else {
                        let _ = open::that(&entry_path);
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(if is_dir { pal.accent } else { pal.muted })
                                .child(if is_dir { "DIR" } else { "FILE" }),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(pal.text)
                                .child(entry.name.clone()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(pal.muted)
                        .child(if is_dir { String::new() } else { format_size(entry.size) }),
                );
            list = list.child(row);
        }

        base.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(7.0))
                .bg(pal.surface)
                .child(
                    Self::pill_button(
                        format!("fm-up-{pid}"),
                        "Up",
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.text,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.go_up();
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("fm-home-{pid}"),
                        "Home",
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.text,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.go_home();
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("fm-ref-{pid}"),
                        "Refresh",
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.text,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.refresh();
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("fm-nf-{pid}"),
                        "+File",
                        pal.accent_soft,
                        pal.surface_hover,
                        pal.accent,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.create_file("new_file.txt");
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("fm-nd-{pid}"),
                        "+Dir",
                        pal.accent_soft,
                        pal.surface_hover,
                        pal.accent,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Files(f) = &mut w.state {
                                f.create_folder("new_folder");
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.0))
                        .text_color(pal.muted)
                        .overflow_hidden()
                        .child(fm.current_dir.display().to_string()),
                ),
        )
        .child(list)
        .child(
            div()
                .px(px(10.0))
                .py(px(5.0))
                .bg(pal.surface)
                .text_size(px(11.0))
                .text_color(pal.muted)
                .child(fm.status.clone()),
        )
    }

    fn render_code_editor(
        &self,
        base: Div,
        pid: u32,
        ed: &CodeEditorState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut tab_bar = div().flex().flex_row().items_center().gap(px(4.0)).px(px(8.0)).py(px(5.0)).bg(pal.surface);
        for (i, tab) in ed.tabs.iter().enumerate() {
            let active = i == ed.active;
            let lbl = if tab.dirty {
                format!("{} *", tab.title)
            } else {
                tab.title.clone()
            };
            tab_bar = tab_bar.child(
                Self::pill_button(
                    format!("ed-tab-{pid}-{i}"),
                    lbl,
                    if active { rgb(0x011627) } else { pal.surface },
                    pal.surface_hover,
                    if active { pal.accent } else { pal.muted },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                        if let AppState::CodeEditor(e) = &mut w.state {
                            e.active = i;
                        }
                    }
                    cx.notify();
                })),
            );
        }

        let active_tab = &ed.tabs[ed.active];
        let lines: Vec<String> = active_tab.content.lines().map(ToOwned::to_owned).collect();
        let line_count = lines.len().max(1);
        let lang = CodeEditorState::language(&active_tab.title);

        let mut code_view = div().flex_1().flex().flex_col().gap(px(2.0)).p(px(12.0)).bg(rgb(0x011627)).overflow_hidden();
        for (idx, line) in lines.iter().take(28).enumerate() {
            code_view = code_view.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(14.0))
                    .child(
                        div()
                            .w(px(28.0))
                            .text_size(px(13.0))
                            .text_color(rgb(0x4a6984))
                            .child(format!("{:>3}", idx + 1)),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(0xd6deeb))
                            .child(if line.is_empty() { " ".to_owned() } else { line.clone() }),
                    ),
            );
        }

        base.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(8.0))
                .py(px(6.0))
                .bg(pal.titlebar_bg)
                .child(
                    Self::pill_button(
                        format!("ed-new-{pid}"),
                        "New",
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.text,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::CodeEditor(e) = &mut w.state {
                                e.new_tab();
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("ed-save-{pid}"),
                        "Save (Ctrl+S)",
                        pal.accent_soft,
                        pal.surface_hover,
                        pal.accent,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let res = this
                            .windows
                            .iter_mut()
                            .find(|w| w.pid == pid)
                            .and_then(|w| match &mut w.state {
                                AppState::CodeEditor(e) => Some(e.save_active()),
                                _ => None,
                            });
                        if let Some(Ok(msg)) = res {
                            this.push_noti("Code Editor", msg);
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("ed-close-{pid}"),
                        "Close Tab",
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.muted,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::CodeEditor(e) = &mut w.state {
                                e.close_tab(e.active);
                            }
                        }
                        cx.notify();
                    })),
                ),
        )
        .child(tab_bar)
        .child(code_view)
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .px(px(10.0))
                .py(px(4.0))
                .bg(pal.surface)
                .text_size(px(11.0))
                .text_color(pal.muted)
                .child(format!("{lang}  •  {line_count} lines  •  {}", ed.status)),
        )
    }

    fn render_terminal(&self, base: Div, term: &TerminalState, pal: Palette) -> Div {
        let mut lines_div = div()
            .flex_1()
            .flex()
            .flex_col()
            .justify_end()
            .gap(px(3.0))
            .p(px(12.0))
            .bg(rgb(0x0b0b12))
            .overflow_hidden();

        for l in term.logs.iter().rev().take(20).rev() {
            lines_div = lines_div.child(
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(l.kind.hex()))
                    .child(l.text.clone()),
            );
        }

        let prompt = format!("windox:{}> {}_", term.short_cwd(), term.input);
        base.child(lines_div).child(
            div()
                .px(px(12.0))
                .py(px(8.0))
                .bg(rgb(0x12121d))
                .text_size(px(13.0))
                .text_color(pal.accent)
                .child(prompt),
        )
    }

    fn render_minecraft(
        &self,
        base: Div,
        pid: u32,
        mc: &MinecraftState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let sky = if mc.day_mode { rgb(0x74c0fc) } else { rgb(0x0b132b) };
        let mut grid = div().flex_1().flex().flex_col().bg(sky).p(px(4.0)).gap(px(0.0));

        for y in 0..WORLD_H {
            let mut row = div().flex().flex_row().flex_1();
            for x in 0..WORLD_W {
                let is_player = x == mc.player_x && y == mc.player_y;
                let block = mc.blocks[y][x];
                let cell_bg = if is_player {
                    rgb(0x00b4d8)
                } else if block == Block::Air {
                    rgba(0x00000000)
                } else {
                    rgb(block.hex())
                };
                let cell = div()
                    .id(SharedString::from(format!("mc-{pid}-{x}-{y}")))
                    .flex_1()
                    .h_full()
                    .bg(cell_bg)
                    .border_1()
                    .border_color(rgba(0x00000014))
                    .cursor_pointer()
                    .hover(|s| s.border_color(rgb(0xffffff)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Minecraft(m) = &mut w.state {
                                if m.blocks[y][x] != Block::Air {
                                    m.break_block(x, y);
                                } else {
                                    m.place_block(x, y);
                                }
                            }
                        }
                        cx.notify();
                    }));
                row = row.child(cell);
            }
            grid = grid.child(row);
        }

        let mut hotbar = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px(px(10.0))
            .py(px(6.0))
            .bg(pal.surface);

        let mut slots = div().flex().flex_row().gap(px(5.0));
        for (i, &b) in Block::HOTBAR.iter().enumerate() {
            let sel = i == mc.selected_slot;
            slots = slots.child(
                div()
                    .id(SharedString::from(format!("mc-slot-{pid}-{i}")))
                    .w(px(28.0))
                    .h(px(28.0))
                    .rounded(px(5.0))
                    .bg(rgb(b.hex()))
                    .border_1()
                    .border_color(if sel { rgb(0xffffff) } else { pal.border })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Minecraft(m) = &mut w.state {
                                m.selected_slot = i;
                            }
                        }
                        cx.notify();
                    })),
            );
        }

        hotbar = hotbar.child(slots).child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(pal.text)
                        .child(Block::HOTBAR[mc.selected_slot].name()),
                )
                .child(
                    Self::pill_button(
                        format!("mc-day-{pid}"),
                        if mc.day_mode { "Day" } else { "Night" },
                        pal.surface_hover,
                        pal.accent_soft,
                        pal.text,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Minecraft(m) = &mut w.state {
                                m.day_mode = !m.day_mode;
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Self::pill_button(
                        format!("mc-new-{pid}"),
                        "New World",
                        pal.accent_soft,
                        pal.surface_hover,
                        pal.accent,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            if let AppState::Minecraft(m) = &mut w.state {
                                m.seed = m.seed.wrapping_add(13);
                                m.generate();
                            }
                        }
                        cx.notify();
                    })),
                ),
        );

        base.child(grid).child(hotbar)
    }

    fn render_task_manager(
        &self,
        base: Div,
        pid: u32,
        tm: &TaskManagerState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut summaries = self.summaries();
        if tm.sort_by_pid {
            summaries.sort_by_key(|s| s.pid);
        } else {
            summaries.sort_by(|a, b| a.name.cmp(b.name));
        }

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .px(px(10.0))
            .py(px(7.0))
            .bg(pal.surface)
            .child(
                Self::pill_button(
                    format!("tm-p-{pid}"),
                    "Processes",
                    if tm.tab == TaskTab::Processes { pal.accent_soft } else { pal.surface },
                    pal.surface_hover,
                    pal.text,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                        if let AppState::TaskManager(t) = &mut w.state {
                            t.tab = TaskTab::Processes;
                        }
                    }
                    cx.notify();
                })),
            )
            .child(
                Self::pill_button(
                    format!("tm-perf-{pid}"),
                    "Performance",
                    if tm.tab == TaskTab::Performance { pal.accent_soft } else { pal.surface },
                    pal.surface_hover,
                    pal.text,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                        if let AppState::TaskManager(t) = &mut w.state {
                            t.tab = TaskTab::Performance;
                        }
                    }
                    cx.notify();
                })),
            )
            .child(
                Self::pill_button(
                    format!("tm-sort-{pid}"),
                    if tm.sort_by_pid { "Sort: PID" } else { "Sort: Name" },
                    pal.surface_hover,
                    pal.accent_soft,
                    pal.muted,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                        if let AppState::TaskManager(t) = &mut w.state {
                            t.sort_by_pid = !t.sort_by_pid;
                        }
                    }
                    cx.notify();
                })),
            );

        let body = match tm.tab {
            TaskTab::Processes => {
                let mut rows = div().flex_1().flex().flex_col().gap(px(3.0)).p(px(10.0)).overflow_hidden();
                for s in &summaries {
                    let spid = s.pid;
                    let selected = tm.selected_pid == Some(spid);
                    let status = if s.minimized { "Minimized" } else if s.maximized { "Maximized" } else { "Active" };
                    rows = rows.child(
                        div()
                            .id(SharedString::from(format!("tm-row-{pid}-{spid}")))
                            .flex()
                            .flex_row()
                            .justify_between()
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(6.0))
                            .bg(if selected { pal.accent_soft } else { pal.surface })
                            .cursor_pointer()
                            .hover(move |st| st.bg(pal.surface_hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                    if let AppState::TaskManager(t) = &mut w.state {
                                        t.selected_pid = Some(spid);
                                    }
                                }
                                cx.notify();
                            }))
                            .child(div().text_size(px(13.0)).text_color(pal.text).child(format!("{}  (PID {})", s.name, s.pid)))
                            .child(div().text_size(px(12.0)).text_color(if s.minimized { pal.muted } else { pal.success }).child(format!("{status}  •  {:.0}×{:.0}  •  {}s", s.width, s.height, s.uptime_secs))),
                    );
                }
                rows
            }
            TaskTab::Performance => {
                let active = summaries.iter().filter(|s| !s.minimized).count();
                let uptime = self.booted_at.elapsed().as_secs();
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .p(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(10.0))
                            .child(self.stat_card("Windows", summaries.len().to_string(), pal))
                            .child(self.stat_card("Active", active.to_string(), pal))
                            .child(self.stat_card("Bin Items", self.recycle_bin.len().to_string(), pal))
                            .child(self.stat_card("Uptime", format!("{}s", uptime), pal)),
                    )
                    .child(
                        div()
                            .p(px(14.0))
                            .rounded(px(8.0))
                            .bg(pal.surface)
                            .text_size(px(13.0))
                            .text_color(pal.muted)
                            .child(format!(
                                "Renderer: GPUI 0.3 (DirectX / Metal / WGPU)  •  Host: {} ({})",
                                std::env::consts::OS,
                                std::env::consts::ARCH
                            )),
                    )
            }
        };

        let footer = div()
            .flex()
            .flex_row()
            .justify_between()
            .px(px(10.0))
            .py(px(7.0))
            .bg(pal.surface)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(6.0))
                    .child(
                        Self::pill_button(
                            format!("tm-kill-{pid}"),
                            "Terminate",
                            rgba(0xf8717133),
                            rgba(0xf8717155),
                            pal.danger,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let target = this.windows.iter().find(|w| w.pid == pid).and_then(|w| {
                                match &w.state {
                                    AppState::TaskManager(t) => t.selected_pid,
                                    _ => None,
                                }
                            });
                            if let Some(tpid) = target {
                                this.close_window(tpid);
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            format!("tm-killall-{pid}"),
                            "Terminate All",
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.windows.clear();
                            this.focused_pid = None;
                            cx.notify();
                        })),
                    ),
            );

        base.child(header).child(body).child(footer)
    }

    fn stat_card(&self, label: &'static str, value: String, pal: Palette) -> Div {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .bg(pal.surface)
            .border_1()
            .border_color(pal.border)
            .child(div().text_size(px(11.0)).text_color(pal.muted).child(label))
            .child(div().text_size(px(22.0)).text_color(pal.text).child(value))
    }

    fn render_settings(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        let mut wp_row = div().flex().flex_row().flex_wrap().gap(px(6.0));
        for wp in WallpaperKind::ALL {
            let active = self.settings.wallpaper == wp;
            wp_row = wp_row.child(
                Self::pill_button(
                    format!("set-wp-{}", wp.label()),
                    wp.label(),
                    if active { pal.accent_soft } else { pal.surface_hover },
                    pal.accent_soft,
                    if active { pal.accent } else { pal.text },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.wallpaper = wp;
                    cx.notify();
                })),
            );
        }

        let mut theme_row = div().flex().flex_row().gap(px(6.0));
        for th in ThemeKind::ALL {
            let active = self.settings.theme == th;
            theme_row = theme_row.child(
                Self::pill_button(
                    format!("set-th-{}", th.label()),
                    th.label(),
                    if active { pal.accent_soft } else { pal.surface_hover },
                    pal.accent_soft,
                    if active { pal.accent } else { pal.text },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.theme = th;
                    cx.notify();
                })),
            );
        }

        base.p(px(16.0))
            .gap(px(12.0))
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .bg(pal.surface)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(div().text_size(px(12.0)).text_color(pal.muted).child("Theme"))
                    .child(theme_row),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .bg(pal.surface)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(div().text_size(px(12.0)).text_color(pal.muted).child("Wallpaper"))
                    .child(wp_row),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .bg(pal.surface)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        Self::pill_button(
                            "set-fs",
                            "Toggle Fullscreen (F11)",
                            pal.accent_soft,
                            pal.surface_hover,
                            pal.accent,
                        )
                        .on_click(cx.listener(|_, _, window, cx| {
                            window.toggle_fullscreen();
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-snd",
                            if self.settings.sound_enabled { "Sound: ON" } else { "Sound: OFF" },
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.sound_enabled = !this.settings.sound_enabled;
                            audio::set_enabled(this.settings.sound_enabled);
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-clk",
                            if self.settings.clock_24h { "Clock: 24h" } else { "Clock: 12h" },
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.clock_24h = !this.settings.clock_24h;
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-ico",
                            if self.settings.show_desktop_icons { "Icons: ON" } else { "Icons: OFF" },
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.show_desktop_icons = !this.settings.show_desktop_icons;
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-dbg",
                            if self.settings.debug_mode { "Debug: ON" } else { "Debug: OFF" },
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.debug_mode = !this.settings.debug_mode;
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-wm",
                            if self.settings.watermark { "Watermark: ON" } else { "Watermark: OFF" },
                            pal.surface_hover,
                            pal.accent_soft,
                            pal.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.watermark = !this.settings.watermark;
                            cx.notify();
                        })),
                    )
                    .child(
                        Self::pill_button(
                            "set-rst",
                            "Reset Defaults",
                            rgba(0xf8717133),
                            rgba(0xf8717155),
                            pal.danger,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings = SettingsState::default();
                            audio::set_enabled(true);
                            cx.notify();
                        })),
                    ),
            )
    }

    fn render_krome(
        &self,
        base: Div,
        pid: u32,
        kr: &KromeState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let url_open = kr.url.clone();
        base.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(7.0))
                .bg(pal.surface)
                .child(div().flex_1().text_size(px(13.0)).text_color(pal.text).child(kr.url.clone()))
                .child(
                    Self::pill_button(format!("kr-f-{pid}"), "Fetch", pal.accent_soft, pal.surface_hover, pal.accent)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                if let AppState::Krome(k) = &mut w.state {
                                    k.fetch();
                                }
                            }
                            cx.notify();
                        })),
                )
                .child(
                    Self::pill_button(format!("kr-o-{pid}"), "Open", pal.surface_hover, pal.accent_soft, pal.text)
                        .on_click(cx.listener(move |_, _, _, _| {
                            let _ = open::that(&url_open);
                        })),
                ),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(12.0))
                .overflow_hidden()
                .child(div().text_size(px(12.0)).text_color(pal.muted).child(kr.status.clone()))
                .child(div().text_size(px(12.0)).text_color(pal.text).child(kr.body.clone())),
        )
    }

    fn render_alarm(
        &self,
        base: Div,
        pid: u32,
        al: &AlarmState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let s = al.sw_elapsed.as_secs();
        let ms = al.sw_elapsed.subsec_millis() / 10;
        let rem = al.timer_remaining.ceil() as u64;

        base.items_center()
            .justify_center()
            .gap(px(16.0))
            .child(div().text_size(px(12.0)).text_color(pal.muted).child("STOPWATCH"))
            .child(div().text_size(px(34.0)).text_color(pal.text).child(format!("{:02}:{:02}.{:02}", s / 60, s % 60, ms)))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Self::pill_button(format!("al-sw-{pid}"), if al.sw_running { "Pause" } else { "Start" }, pal.accent_soft, pal.surface_hover, pal.accent)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                    if let AppState::Alarm(a) = &mut w.state {
                                        a.sw_running = !a.sw_running;
                                        a.sw_last = Some(Instant::now());
                                    }
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Self::pill_button(format!("al-swr-{pid}"), "Reset", pal.surface_hover, pal.accent_soft, pal.text)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                    if let AppState::Alarm(a) = &mut w.state {
                                        a.sw_running = false;
                                        a.sw_elapsed = Duration::ZERO;
                                        a.sw_last = None;
                                    }
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(div().text_size(px(12.0)).text_color(pal.muted).child("COUNTDOWN TIMER"))
            .child(div().text_size(px(34.0)).text_color(pal.text).child(format!("{:02}:{:02}", rem / 60, rem % 60)))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Self::pill_button(format!("al-tm-{pid}"), if al.timer_running { "Pause" } else { "Start 60s" }, pal.accent_soft, pal.surface_hover, pal.accent)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                    if let AppState::Alarm(a) = &mut w.state {
                                        if a.timer_remaining <= 0.0 {
                                            a.timer_remaining = 60.0;
                                        }
                                        a.timer_running = !a.timer_running;
                                        a.timer_last = Some(Instant::now());
                                    }
                                }
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_playground(
        &self,
        base: Div,
        pid: u32,
        pg: &PlaygroundState,
        pal: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        base.p(px(12.0))
            .gap(px(10.0))
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .bg(rgb(0x011627))
                    .text_size(px(13.0))
                    .text_color(rgb(0xd6deeb))
                    .child(pg.code.clone()),
            )
            .child(
                Self::pill_button(format!("pg-run-{pid}"), "Run Script", pal.accent_soft, pal.surface_hover, pal.accent)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                            match &mut w.state {
                                AppState::Python(p) | AppState::Js(p) => p.run(),
                                _ => {}
                            }
                        }
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .bg(pal.surface)
                    .text_size(px(13.0))
                    .text_color(pal.success)
                    .child(pg.output.clone()),
            )
    }

    fn render_bin(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        let mut rows = div().flex_1().flex().flex_col().gap(px(4.0)).p(px(12.0));
        for (i, item) in self.recycle_bin.iter().enumerate() {
            rows = rows.child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .bg(pal.surface)
                    .child(div().text_size(px(13.0)).text_color(pal.text).child(item.name.clone()))
                    .child(
                        Self::pill_button(format!("bin-res-{i}"), "Restore", pal.accent_soft, pal.surface_hover, pal.accent)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.restore_from_bin(i);
                                cx.notify();
                            })),
                    ),
            );
        }
        base.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .px(px(12.0))
                .py(px(8.0))
                .bg(pal.surface)
                .child(div().text_size(px(13.0)).text_color(pal.text).child(format!("{} item(s) in Bin", self.recycle_bin.len())))
                .child(
                    Self::pill_button("bin-empty", "Empty Bin", rgba(0xf8717133), rgba(0xf8717155), pal.danger)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.empty_bin();
                            cx.notify();
                        })),
                ),
        )
        .child(rows)
    }

    fn render_store(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        let mut grid = div().flex_1().flex().flex_row().flex_wrap().gap(px(10.0)).p(px(14.0)).overflow_hidden();
        for &kind in &AppKind::ALL {
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("store-{}", kind.name())))
                    .w(px(210.0))
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .bg(pal.surface)
                    .border_1()
                    .border_color(pal.border)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(pal.surface_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.spawn_app(kind);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg().path(kind.icon_path()).size(px(22.0)).text_color(pal.accent))
                            .child(div().text_size(px(14.0)).text_color(pal.text).child(kind.name())),
                    )
                    .child(div().text_size(px(11.0)).text_color(pal.muted).child(kind.description())),
            );
        }
        base.child(grid)
    }

    fn render_home(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        let now = Local::now();
        let mut quick = div().flex().flex_row().flex_wrap().gap(px(10.0));
        for &kind in &AppKind::DESKTOP_ICONS {
            quick = quick.child(
                Self::pill_button(format!("home-q-{}", kind.name()), kind.name(), pal.surface, pal.surface_hover, pal.text)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.spawn_app(kind);
                        cx.notify();
                    })),
            );
        }
        base.p(px(22.0))
            .gap(px(14.0))
            .child(div().text_size(px(26.0)).text_color(pal.text).child("Welcome to Windox"))
            .child(div().text_size(px(14.0)).text_color(pal.muted).child(format!(
                "{}  •  {} open window(s)",
                now.format("%A, %B %d  %H:%M"),
                self.windows.len()
            )))
            .child(quick)
    }

    fn render_kelogram(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        base.items_center()
            .justify_center()
            .gap(px(12.0))
            .child(svg().path(AppKind::KeloGram.icon_path()).size(px(64.0)).text_color(pal.accent))
            .child(div().text_size(px(24.0)).text_color(pal.text).child("KeloGram"))
            .child(
                Self::pill_button("kg-login", "Sign In", pal.accent_soft, pal.surface_hover, pal.accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.push_noti("KeloGram", "Demo login — no backend connected");
                        cx.notify();
                    })),
            )
    }

    fn render_movies(&self, base: Div, pal: Palette) -> Div {
        base.items_center()
            .justify_center()
            .gap(px(10.0))
            .child(div().text_size(px(22.0)).text_color(pal.text).child("Movies"))
            .child(div().text_size(px(13.0)).text_color(pal.muted).child("Drop media files or launch via File Explorer"))
    }

    fn render_voice(&self, base: Div, pal: Palette, cx: &mut Context<Self>) -> Div {
        base.items_center()
            .justify_center()
            .gap(px(10.0))
            .child(div().text_size(px(22.0)).text_color(pal.text).child("Voice & Audio"))
            .child(
                Self::pill_button("vc-s", "Play Startup Chime", pal.accent_soft, pal.surface_hover, pal.accent)
                    .on_click(cx.listener(|_, _, _, _| audio::play_startup())),
            )
            .child(
                Self::pill_button("vc-n", "Play Notification Chime", pal.surface_hover, pal.accent_soft, pal.text)
                    .on_click(cx.listener(|_, _, _, _| audio::play_notification())),
            )
    }

    fn render_launcher(&self, base: Div, title: &'static str, url: &'static str, pal: Palette) -> Div {
        base.items_center()
            .justify_center()
            .gap(px(12.0))
            .child(div().text_size(px(22.0)).text_color(pal.text).child(title))
            .child(div().text_size(px(12.0)).text_color(pal.muted).child(url))
            .child(
                Self::pill_button(format!("ln-{title}"), "Launch in Browser", pal.accent_soft, pal.surface_hover, pal.accent)
                    .on_click(move |_, _, _| {
                        let _ = open::that(url);
                    }),
            )
    }
}

impl Render for WindoxShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.boot_done {
            return self.render_boot().into_any_element();
        }

        let pal = self.settings.theme.palette(self.settings.window_opacity);
        let wp_path = self.settings.wallpaper.asset_path(self.settings.theme);
        let viewport = window.viewport_size();
        let vw = f32::from(viewport.width);
        let vh = f32::from(viewport.height);

        let mut root = div()
            .id("windox-root")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if let Some(drag) = &this.drag {
                    let dx = f32::from(ev.position.x - drag.start_mouse.x);
                    let dy = f32::from(ev.position.y - drag.start_mouse.y);
                    let dpid = drag.pid;
                    let nx = drag.orig_x + dx;
                    let ny = (drag.orig_y + dy).max(0.0);
                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == dpid) {
                        w.x = nx;
                        w.y = ny;
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, _| {
                this.drag = None;
            }))
            .child(
                img(SharedString::from(wp_path))
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            );

        // Desktop icons
        if self.settings.show_desktop_icons {
            let mut icons = div()
                .absolute()
                .top(px(16.0))
                .left(px(16.0))
                .flex()
                .flex_col()
                .gap(px(10.0));
            for &kind in &AppKind::DESKTOP_ICONS {
                icons = icons.child(
                    div()
                        .id(SharedString::from(format!("desk-{}", kind.name())))
                        .w(px(78.0))
                        .py(px(8.0))
                        .rounded(px(10.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba(0xffffff22)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.spawn_app(kind);
                            cx.notify();
                        }))
                        .child(svg().path(kind.icon_path()).size(px(30.0)).text_color(pal.text))
                        .child(div().text_size(px(11.0)).text_color(rgb(0xffffff)).child(kind.name())),
                );
            }
            root = root.child(icons);
        }

        // Optional watermark
        if self.settings.watermark {
            root = root.child(
                div()
                    .absolute()
                    .right(px(20.0))
                    .bottom(px(78.0))
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(div().text_size(px(20.0)).text_color(rgba(0xffffff80)).child("Activate Windox"))
                    .child(div().text_size(px(12.0)).text_color(rgba(0xffffff66)).child("Open Settings to configure")),
            );
        }

        // Floating windows
        let win_count = self.windows.len();
        for idx in 0..win_count {
            if self.windows[idx].minimized {
                continue;
            }
            let pid = self.windows[idx].pid;
            let kind = self.windows[idx].kind;
            let maximized = self.windows[idx].maximized;
            let wx = if maximized { 8.0 } else { self.windows[idx].x };
            let wy = if maximized { 8.0 } else { self.windows[idx].y };
            let ww = if maximized { (vw - 16.0).max(400.0) } else { self.windows[idx].w };
            let wh = if maximized { (vh - 76.0).max(300.0) } else { self.windows[idx].h };

            let body = self.render_window_body(&self.windows[idx], pal, cx);
            let title_text = if self.settings.debug_mode {
                format!("{}  •  PID {}", kind.name(), pid)
            } else {
                kind.name().to_owned()
            };

            let titlebar = div()
                .id(SharedString::from(format!("tb-{pid}")))
                .h(px(38.0))
                .px(px(12.0))
                .bg(pal.titlebar_bg)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.focus_window(pid);
                    if let Some(w) = this.windows.iter().find(|w| w.pid == pid) {
                        if !w.maximized {
                            this.drag = Some(DragState {
                                pid,
                                start_mouse: ev.position,
                                orig_x: w.x,
                                orig_y: w.y,
                            });
                        }
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(svg().path(kind.icon_path()).size(px(16.0)).text_color(pal.accent))
                        .child(div().text_size(px(13.0)).text_color(pal.text).child(title_text)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .child(
                            Self::pill_button(format!("min-{pid}"), "_", pal.surface_hover, pal.accent_soft, pal.text)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                        w.minimized = true;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Self::pill_button(format!("max-{pid}"), "□", pal.surface_hover, pal.accent_soft, pal.text)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(w) = this.windows.iter_mut().find(|w| w.pid == pid) {
                                        w.maximized = !w.maximized;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Self::pill_button(format!("cls-{pid}"), "×", pal.surface_hover, pal.danger, pal.text)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.close_window(pid);
                                    cx.notify();
                                })),
                        ),
                );

            root = root.child(
                div()
                    .absolute()
                    .left(px(wx))
                    .top(px(wy))
                    .w(px(ww))
                    .h(px(wh))
                    .flex()
                    .flex_col()
                    .rounded(px(12.0))
                    .bg(pal.window_bg)
                    .border_1()
                    .border_color(if self.focused_pid == Some(pid) { pal.accent } else { pal.border })
                    .shadow_lg()
                    .overflow_hidden()
                    .child(titlebar)
                    .child(body),
            );
        }

        // Start Menu / Spotlight Launcher
        if self.start_open {
            let q = self.start_search.to_ascii_lowercase();
            let mut app_grid = div().flex().flex_row().flex_wrap().gap(px(8.0));
            for &kind in &AppKind::ALL {
                if !q.is_empty() && !kind.name().to_ascii_lowercase().contains(&q) {
                    continue;
                }
                app_grid = app_grid.child(
                    div()
                        .id(SharedString::from(format!("sm-{}", kind.name())))
                        .w(px(92.0))
                        .py(px(10.0))
                        .rounded(px(10.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(pal.surface_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.spawn_app(kind);
                            cx.notify();
                        }))
                        .child(svg().path(kind.icon_path()).size(px(26.0)).text_color(pal.accent))
                        .child(div().text_size(px(11.0)).text_color(pal.text).child(kind.name())),
                );
            }

            root = root.child(
                div()
                    .absolute()
                    .bottom(px(72.0))
                    .left(px((vw * 0.5 - 270.0).max(16.0)))
                    .w(px(540.0))
                    .p(px(18.0))
                    .rounded(px(16.0))
                    .bg(pal.dock_bg)
                    .border_1()
                    .border_color(pal.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(9.0))
                            .rounded(px(10.0))
                            .bg(pal.surface)
                            .border_1()
                            .border_color(pal.border)
                            .text_size(px(13.0))
                            .text_color(if self.start_search.is_empty() { pal.muted } else { pal.text })
                            .child(if self.start_search.is_empty() {
                                "Search apps...".to_owned()
                            } else {
                                self.start_search.clone()
                            }),
                    )
                    .child(app_grid),
            );
        }

        // Notifications stack
        if !self.notifications.is_empty() {
            let mut stack = div()
                .absolute()
                .top(px(16.0))
                .right(px(16.0))
                .w(px(280.0))
                .flex()
                .flex_col()
                .gap(px(8.0));
            for noti in &self.notifications {
                let nid = noti.id;
                stack = stack.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(12.0))
                        .bg(pal.dock_bg)
                        .border_1()
                        .border_color(pal.border)
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .child(div().text_size(px(13.0)).text_color(pal.accent).child(noti.title.clone()))
                                .child(
                                    Self::pill_button(format!("n-cls-{nid}"), "×", rgba(0x00000000), pal.surface_hover, pal.muted)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.notifications.retain(|n| n.id != nid);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(div().text_size(px(12.0)).text_color(pal.text).child(noti.content.clone())),
                );
            }
            root = root.child(stack);
        }

        // Modern floating pill dock
        let now = Local::now();
        let clock = if self.settings.clock_24h {
            format!("{:02}:{:02}", now.hour(), now.minute())
        } else {
            let h12 = (now.hour() + 11) % 12 + 1;
            format!("{h12}:{:02}{}", now.minute(), if now.hour() >= 12 { "pm" } else { "am" })
        };

        let mut dock_apps = div().flex().flex_row().items_center().gap(px(6.0));
        for w in &self.windows {
            let wpid = w.pid;
            let minimized = w.minimized;
            dock_apps = dock_apps.child(
                div()
                    .id(SharedString::from(format!("dock-{wpid}")))
                    .w(px(36.0))
                    .h(px(36.0))
                    .rounded(px(9.0))
                    .bg(if minimized { rgba(0x00000000) } else { pal.accent_soft })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(pal.surface_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(win) = this.windows.iter_mut().find(|win| win.pid == wpid) {
                            win.minimized = !win.minimized;
                        }
                        this.focus_window(wpid);
                        cx.notify();
                    }))
                    .child(svg().path(w.kind.icon_path()).size(px(20.0)).text_color(pal.text)),
            );
        }

        let dock = div()
            .absolute()
            .bottom(px(12.0))
            .left(px(16.0))
            .right(px(16.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(16.0))
            .bg(pal.dock_bg)
            .border_1()
            .border_color(pal.border)
            .shadow_lg()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("dock-start")
                            .w(px(36.0))
                            .h(px(36.0))
                            .rounded(px(10.0))
                            .bg(pal.accent_soft)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(pal.surface_hover))
                            .on_click(cx.listener(|this, _, window, cx| {
                                window.focus(&this.focus, cx);
                                this.start_open = !this.start_open;
                                this.start_search.clear();
                                cx.notify();
                            }))
                            .child(
                                img(SharedString::from("logo.png"))
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                    .child(dock_apps),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Self::pill_button("dock-fs", "Full (F11)", pal.surface_hover, pal.accent_soft, pal.text)
                            .on_click(cx.listener(|_, _, window, cx| {
                                window.toggle_fullscreen();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(8.0))
                            .bg(pal.surface)
                            .text_size(px(13.0))
                            .text_color(pal.text)
                            .child(clock),
                    ),
            );

        root.child(dock).into_any_element()
    }
}
