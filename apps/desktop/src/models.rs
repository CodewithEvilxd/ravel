use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct ToolCallEntry {
    pub tool: String,
    pub summary: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    System,
    Error,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    pub reasoning: String,
    pub show_reasoning: bool,
    pub tool_calls: Vec<ToolCallEntry>,
    pub files_edited: Vec<String>,
    pub duration_ms: Option<u64>,
}

impl ChatMessage {
    pub fn user(text: String) -> Self {
        Self {
            role: Role::User,
            content: text,
            reasoning: String::new(),
            show_reasoning: false,
            tool_calls: Vec::new(),
            files_edited: Vec::new(),
            duration_ms: None,
        }
    }

    pub fn assistant() -> Self {
        Self {
            role: Role::Assistant,
            content: String::new(),
            reasoning: String::new(),
            show_reasoning: false,
            tool_calls: Vec::new(),
            files_edited: Vec::new(),
            duration_ms: None,
        }
    }

    pub fn system(text: String) -> Self {
        Self {
            role: Role::System,
            content: text,
            reasoning: String::new(),
            show_reasoning: false,
            tool_calls: Vec::new(),
            files_edited: Vec::new(),
            duration_ms: None,
        }
    }

    pub fn error(text: String) -> Self {
        Self {
            role: Role::Error,
            content: text,
            reasoning: String::new(),
            show_reasoning: false,
            tool_calls: Vec::new(),
            files_edited: Vec::new(),
            duration_ms: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentMode {
    Default,
    Plan,
    Architect,
    Auto,
}

impl AgentMode {
    pub fn as_cli(self) -> &'static str {
        match self {
            AgentMode::Default => "default",
            AgentMode::Plan => "plan",
            AgentMode::Architect => "architect",
            AgentMode::Auto => "auto",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AgentMode::Default => "Default",
            AgentMode::Plan => "Plan",
            AgentMode::Architect => "Architect",
            AgentMode::Auto => "Auto",
        }
    }

    pub fn all() -> &'static [AgentMode] {
        &[
            AgentMode::Default,
            AgentMode::Plan,
            AgentMode::Architect,
            AgentMode::Auto,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarTab {
    Files,
    Search,
    Git,
    Sessions,
    Providers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CenterView {
    Welcome,
    Chat,
    File(PathBuf),
    Diff(String),
    Graph,
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: PathBuf,
    pub rel: String,
    pub line_num: usize,
    pub preview: String,
}

#[derive(Clone, Debug)]
pub struct SplitDiffRow {
    pub left: Option<String>,
    pub right: Option<String>,
    pub kind: DiffRowKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffRowKind {
    Context,
    Added,
    Removed,
    Header,
}

#[derive(Clone, Debug)]
pub struct FileNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
}

#[derive(Clone, Debug)]
pub struct GitChange {
    pub status: String,
    pub path: String,
}

#[derive(Clone, Debug)]
pub struct ProviderRow {
    pub id: String,
    pub status: String,
    pub env_hint: String,
}

pub struct ChatTab {
    pub id: usize,
    pub title: String,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub mode: AgentMode,
    pub model: String,
    pub is_streaming: bool,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub repo_files: usize,
    pub repo_symbols: usize,
    pub status_note: String,
    pub session_id: Option<String>,
    pub tool_trace: Vec<ToolCallEntry>,
    pub all_edited_files: Vec<String>,
}

impl ChatTab {
    pub fn new(id: usize, title: String) -> Self {
        Self {
            id,
            title,
            messages: Vec::new(),
            input: String::new(),
            mode: AgentMode::Default,
            model: String::new(),
            is_streaming: false,
            tokens_in: 0,
            tokens_out: 0,
            repo_files: 0,
            repo_symbols: 0,
            status_note: "Ready".into(),
            session_id: None,
            tool_trace: Vec::new(),
            all_edited_files: Vec::new(),
        }
    }

    pub fn ensure_assistant_message(&mut self) -> &mut ChatMessage {
        let needs_new = !matches!(self.messages.last().map(|m| &m.role), Some(Role::Assistant));
        if needs_new {
            self.messages.push(ChatMessage::assistant());
        }
        self.messages.last_mut().expect("assistant message exists")
    }
}

pub fn default_ignored_dirs() -> HashSet<&'static str> {
    [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "bin",
        ".next",
        ".ravel",
        ".cache",
        "__pycache__",
        ".venv",
        "venv",
    ]
    .into_iter()
    .collect()
}

pub fn file_badge_color(path: &Path) -> (eframe::egui::Color32, &'static str) {
    use eframe::egui::Color32;
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "rs" => (Color32::from_rgb(249, 115, 22), "RS"),
        "ts" | "tsx" => (Color32::from_rgb(56, 189, 248), "TS"),
        "js" | "jsx" | "mjs" | "cjs" => (Color32::from_rgb(250, 204, 21), "JS"),
        "json" | "toml" | "yaml" | "yml" => (Color32::from_rgb(167, 139, 250), "{}"),
        "md" | "mdx" | "txt" => (Color32::from_rgb(148, 163, 184), "MD"),
        "py" => (Color32::from_rgb(74, 222, 128), "PY"),
        "css" | "scss" => (Color32::from_rgb(244, 114, 182), "CS"),
        "html" => (Color32::from_rgb(251, 146, 60), "HT"),
        _ => (Color32::from_rgb(113, 113, 138), "· "),
    }
}
