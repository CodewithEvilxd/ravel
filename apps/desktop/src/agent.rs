use crate::models::{AgentMode, ProviderRow};
use crate::workspace::hidden_cmd;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, Sender},
    Arc, Mutex,
};
use std::collections::HashMap;
use std::thread;

#[derive(Debug)]
pub enum AgentEvent {
    Start {
        tab_id: usize,
        model: String,
        repo_files: usize,
        repo_symbols: usize,
        session_id: Option<String>,
    },
    Text {
        tab_id: usize,
        content: String,
    },
    Reasoning {
        tab_id: usize,
        content: String,
    },
    ToolCall {
        tab_id: usize,
        tool: String,
        summary: String,
    },
    ToolResult {
        tab_id: usize,
        tool: String,
        summary: String,
    },
    Step {
        tab_id: usize,
        tokens_in: u64,
        tokens_out: u64,
    },
    Done {
        tab_id: usize,
        output: String,
        tokens_in: u64,
        tokens_out: u64,
        files_edited: Vec<String>,
        duration_ms: u64,
        error: Option<String>,
    },
    Warning {
        tab_id: usize,
        message: String,
    },
    Error {
        tab_id: usize,
        error: String,
    },
    Finished {
        tab_id: usize,
    },
    ProvidersLoaded(Vec<ProviderRow>),
    AddonsLoaded(String),
    TerminalOutput {
        cmd: String,
        output: String,
        ok: bool,
    },
}

pub struct AgentBridge {
    tx: Sender<AgentEvent>,
    pub rx: Receiver<AgentEvent>,
    active_pids: Arc<Mutex<HashMap<usize, u32>>>,
    cancelled: Arc<Mutex<HashMap<usize, Arc<AtomicBool>>>>,
}

impl AgentBridge {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            active_pids: Arc::new(Mutex::new(HashMap::new())),
            cancelled: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn stop_tab(&self, tab_id: usize) {
        if let Ok(mut flags) = self.cancelled.lock() {
            if let Some(f) = flags.remove(&tab_id) {
                f.store(true, Ordering::Relaxed);
            }
        }
        if let Ok(mut pids) = self.active_pids.lock() {
            if let Some(pid) = pids.remove(&tab_id) {
                #[cfg(windows)]
                {
                    let _ = hidden_cmd("taskkill")
                        .args(["/F", "/T", "/PID", &pid.to_string()])
                        .output();
                }
                #[cfg(not(windows))]
                {
                    let _ = hidden_cmd("kill").args(["-9", &pid.to_string()]).output();
                }
            }
        }
    }

    pub fn run_terminal_cmd(&self, cwd: PathBuf, cmd_line: String) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            #[cfg(windows)]
            let res = hidden_cmd("cmd")
                .args(["/d", "/s", "/c", &cmd_line])
                .current_dir(&cwd)
                .output();
            #[cfg(not(windows))]
            let res = hidden_cmd("sh")
                .args(["-c", &cmd_line])
                .current_dir(&cwd)
                .output();

            match res {
                Ok(out) => {
                    let mut combined = String::new();
                    combined.push_str(&strip_ansi(&String::from_utf8_lossy(&out.stdout)));
                    let err = strip_ansi(&String::from_utf8_lossy(&out.stderr));
                    if !err.trim().is_empty() {
                        if !combined.is_empty() {
                            combined.push('\n');
                        }
                        combined.push_str(&err);
                    }
                    let _ = tx.send(AgentEvent::TerminalOutput {
                        cmd: cmd_line,
                        output: combined.trim_end().to_string(),
                        ok: out.status.success(),
                    });
                }
                Err(e) => {
                    let _ = tx.send(AgentEvent::TerminalOutput {
                        cmd: cmd_line,
                        output: format!("Failed to execute: {e}"),
                        ok: false,
                    });
                }
            }
        });
    }

    pub fn load_providers_async(&self, engine_dir: PathBuf) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            let rows = list_providers(&engine_dir);
            let _ = tx.send(AgentEvent::ProvidersLoaded(rows));
        });
    }

    pub fn load_addons_async(&self, engine_dir: PathBuf) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            let boot = engine_boot_path(&engine_dir);
            if !boot.exists() {
                return;
            }
            if let Ok(out) = hidden_cmd("bun")
                .args(["run"])
                .arg(&boot)
                .args(["addon", "list"])
                .output()
            {
                let text = strip_ansi(&String::from_utf8_lossy(&out.stdout))
                    .trim()
                    .to_string();
                let _ = tx.send(AgentEvent::AddonsLoaded(text));
            }
        });
    }

    pub fn run_prompt(
        &self,
        tab_id: usize,
        engine_dir: PathBuf,
        cwd: PathBuf,
        prompt: String,
        mode: AgentMode,
        model: String,
        session_id: Option<String>,
    ) {
        let tx = self.tx.clone();
        let pids = Arc::clone(&self.active_pids);
        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut m) = self.cancelled.lock() {
            m.insert(tab_id, Arc::clone(&cancel_flag));
        }
        thread::spawn(move || {
            let boot = engine_boot_path(&engine_dir);
            if !boot.exists() {
                let _ = tx.send(AgentEvent::Error {
                    tab_id,
                    error: format!(
                        "Ravel engine not found at {}. Set the engine folder in Settings.",
                        boot.display()
                    ),
                });
                let _ = tx.send(AgentEvent::Finished { tab_id });
                return;
            }

            let mut cmd = hidden_cmd("bun");
            cmd.arg("run")
                .arg(&boot)
                .arg("--headless")
                .arg("--events")
                .arg("--save-session")
                .arg("--cwd")
                .arg(&cwd)
                .arg("--mode")
                .arg(mode.as_cli());

            if !model.trim().is_empty() {
                cmd.arg("--model").arg(model.trim());
            }
            if let Some(sid) = session_id {
                cmd.arg("--session").arg(sid);
            }
            cmd.arg(&prompt);
            cmd.stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(AgentEvent::Error {
                        tab_id,
                        error: format!("Failed to spawn bun: {e}"),
                    });
                    let _ = tx.send(AgentEvent::Finished { tab_id });
                    return;
                }
            };
            if let Ok(mut m) = pids.lock() {
                m.insert(tab_id, child.id());
            }

            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim();
                    if !trimmed.starts_with('{') {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                        if let Some(ev) = parse_event(tab_id, &val) {
                            let _ = tx.send(ev);
                        }
                    }
                }
            }

            let stderr_text = child
                .stderr
                .take()
                .map(|s| {
                    BufReader::new(s)
                        .lines()
                        .map_while(Result::ok)
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default();

            let status = child.wait();
            if let Ok(mut m) = pids.lock() {
                m.remove(&tab_id);
            }
            if cancel_flag.load(Ordering::Relaxed) {
                let _ = tx.send(AgentEvent::Warning {
                    tab_id,
                    message: "Generation stopped by user.".into(),
                });
            } else if let Ok(st) = status {
                if !st.success() && !stderr_text.trim().is_empty() {
                    let _ = tx.send(AgentEvent::Error {
                        tab_id,
                        error: strip_ansi(&stderr_text).trim().to_string(),
                    });
                }
            }
            let _ = tx.send(AgentEvent::Finished { tab_id });
        });
    }
}

fn parse_event(tab_id: usize, v: &Value) -> Option<AgentEvent> {
    let ty = v.get("type")?.as_str()?;
    match ty {
        "start" => {
            let rm = v.get("repoMap");
            Some(AgentEvent::Start {
                tab_id,
                model: v
                    .get("model")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                repo_files: rm
                    .and_then(|r| r.get("files"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0) as usize,
                repo_symbols: rm
                    .and_then(|r| r.get("symbols"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0) as usize,
                session_id: v
                    .get("session")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            })
        }
        "text" => Some(AgentEvent::Text {
            tab_id,
            content: v
                .get("content")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        "reasoning" => Some(AgentEvent::Reasoning {
            tab_id,
            content: v
                .get("content")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        "tool-call" => {
            let tool = v
                .get("tool")
                .and_then(|x| x.as_str())
                .unwrap_or("tool")
                .to_string();
            let summary = v
                .get("input")
                .map(|i| {
                    let s = i.to_string();
                    if s.len() > 110 {
                        format!("{}…", &s[..109])
                    } else {
                        s
                    }
                })
                .unwrap_or_default();
            Some(AgentEvent::ToolCall {
                tab_id,
                tool,
                summary,
            })
        }
        "tool-result" => Some(AgentEvent::ToolResult {
            tab_id,
            tool: v
                .get("tool")
                .and_then(|x| x.as_str())
                .unwrap_or("tool")
                .to_string(),
            summary: v
                .get("summary")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        "step" => {
            let t = v.get("tokens");
            Some(AgentEvent::Step {
                tab_id,
                tokens_in: t
                    .and_then(|x| x.get("input"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0),
                tokens_out: t
                    .and_then(|x| x.get("output"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0),
            })
        }
        "done" | "turn-done" => {
            let t = v.get("tokens");
            let files_edited = v
                .get("filesEdited")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|i| i.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            Some(AgentEvent::Done {
                tab_id,
                output: v
                    .get("output")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                tokens_in: t
                    .and_then(|x| x.get("input"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0),
                tokens_out: t
                    .and_then(|x| x.get("output"))
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0),
                files_edited,
                duration_ms: v.get("duration").and_then(|x| x.as_u64()).unwrap_or(0),
                error: v
                    .get("error")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            })
        }
        "warning" => Some(AgentEvent::Warning {
            tab_id,
            message: v
                .get("message")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        "error" => Some(AgentEvent::Error {
            tab_id,
            error: v
                .get("error")
                .and_then(|x| x.as_str())
                .unwrap_or("Unknown error")
                .to_string(),
        }),
        _ => None,
    }
}

fn engine_boot_path(engine_dir: &Path) -> PathBuf {
    let mono = engine_dir
        .join("apps")
        .join("cli")
        .join("src")
        .join("boot.tsx");
    if mono.exists() {
        mono
    } else {
        engine_dir.join("src").join("boot.tsx")
    }
}

pub fn list_providers(engine_dir: &Path) -> Vec<ProviderRow> {
    let boot = engine_boot_path(engine_dir);
    if !boot.exists() {
        return Vec::new();
    }
    let Ok(out) = hidden_cmd("bun")
        .args(["run"])
        .arg(&boot)
        .arg("--list-providers")
        .output()
    else {
        return Vec::new();
    };
    let text = strip_ansi(&String::from_utf8_lossy(&out.stdout));
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            let id = parts.first()?.to_string();
            let rest = parts[1..].join(" ");
            let (status, env_hint) = if let Some(idx) = rest.find('(') {
                (
                    rest[..idx].trim().to_string(),
                    rest[idx..].trim_matches(|c| c == '(' || c == ')').to_string(),
                )
            } else {
                (rest, String::new())
            };
            Some(ProviderRow {
                id,
                status,
                env_hint,
            })
        })
        .collect()
}

pub fn save_provider_key(engine_dir: &Path, provider: &str, key: &str) -> Result<String, String> {
    let boot = engine_boot_path(engine_dir);
    let out = hidden_cmd("bun")
        .args(["run"])
        .arg(&boot)
        .args(["--set-key", provider.trim(), key.trim()])
        .output()
        .map_err(|e| format!("Failed to invoke bun: {e}"))?;
    if out.status.success() {
        Ok(format!("Saved key for {provider}"))
    } else {
        Err(strip_ansi(&String::from_utf8_lossy(&out.stderr))
            .trim()
            .to_string())
    }
}

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if let Some(next) = chars.next() {
                if next == '[' {
                    for cc in chars.by_ref() {
                        if ('@'..='~').contains(&cc) {
                            break;
                        }
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
