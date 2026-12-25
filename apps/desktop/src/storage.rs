use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_RECENT: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopState {
    pub theme: ThemeKind,
    pub engine_dir: Option<String>,
    pub recent_folders: Vec<String>,
    pub last_model: String,
    pub profile: String,
    pub restore_last_folder: bool,
    pub show_ambient_art: bool,
}

impl Default for DesktopState {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Mist,
            engine_dir: None,
            recent_folders: Vec::new(),
            last_model: String::new(),
            profile: "Default".into(),
            restore_last_folder: false,
            show_ambient_art: true,
        }
    }
}

pub fn state_file_path() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("Ravel").join("desktop.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".ravel").join("desktop.json");
    }
    PathBuf::from("desktop.json")
}

pub fn load_state() -> DesktopState {
    let path = state_file_path();
    let Ok(text) = fs::read_to_string(path) else {
        return DesktopState::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_state(state: &DesktopState) {
    let path = state_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn record_recent(state: &mut DesktopState, folder: &std::path::Path) {
    let s = folder.to_string_lossy().to_string();
    state.recent_folders.retain(|x| x != &s);
    state.recent_folders.insert(0, s);
    state.recent_folders.truncate(MAX_RECENT);
    save_state(state);
}
