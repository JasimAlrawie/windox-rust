use std::process::Command;
use std::time::{Duration, Instant};

pub struct AlarmState {
    pub sw_running: bool,
    pub sw_elapsed: Duration,
    pub sw_last: Option<Instant>,
    pub timer_remaining: f32,
    pub timer_running: bool,
    pub timer_last: Option<Instant>,
}

impl Default for AlarmState {
    fn default() -> Self {
        Self {
            sw_running: false,
            sw_elapsed: Duration::ZERO,
            sw_last: None,
            timer_remaining: 60.0,
            timer_running: false,
            timer_last: None,
        }
    }
}

impl AlarmState {
    pub fn tick(&mut self) -> bool {
        let now = Instant::now();
        if self.sw_running {
            if let Some(prev) = self.sw_last {
                self.sw_elapsed += now.duration_since(prev);
            }
            self.sw_last = Some(now);
        }
        let mut finished = false;
        if self.timer_running {
            if let Some(prev) = self.timer_last {
                self.timer_remaining -= now.duration_since(prev).as_secs_f32();
                if self.timer_remaining <= 0.0 {
                    self.timer_remaining = 0.0;
                    self.timer_running = false;
                    finished = true;
                }
            }
            self.timer_last = Some(now);
        }
        finished
    }
}

pub struct PlaygroundState {
    pub code: String,
    pub output: String,
    pub is_python: bool,
}

impl PlaygroundState {
    pub fn new_python() -> Self {
        Self {
            code: "print(\"Hello from Windox Python!\")".to_owned(),
            output: String::new(),
            is_python: true,
        }
    }

    pub fn new_js() -> Self {
        Self {
            code: "console.log(\"Hello from Windox JS!\")".to_owned(),
            output: String::new(),
            is_python: false,
        }
    }

    pub fn run(&mut self) {
        let res = if self.is_python {
            Command::new("python")
                .arg("-c")
                .arg(&self.code)
                .output()
                .or_else(|_| Command::new("python3").arg("-c").arg(&self.code).output())
        } else {
            Command::new("node").arg("-e").arg(&self.code).output()
        };

        self.output = match res {
            Ok(out) => {
                let s = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                if s.trim().is_empty() { "(no output)".to_owned() } else { s.trim().to_owned() }
            }
            Err(_) => {
                if self.is_python {
                    "Python not found on PATH.".to_owned()
                } else {
                    "Node.js not found on PATH.".to_owned()
                }
            }
        };
    }
}
