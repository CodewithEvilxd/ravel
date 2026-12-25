use crate::models::{default_ignored_dirs, DiffRowKind, FileNode, GitChange, SearchHit, SplitDiffRow};
use std::fs;
use std::path::Path;
use std::process::Command;

const MAX_DEPTH: usize = 5;
const MAX_ENTRIES: usize = 600;
const MAX_FILE_BYTES: u64 = 512 * 1024;

pub fn scan_tree(root: &Path) -> Vec<FileNode> {
    let ignored = default_ignored_dirs();
    let mut budget = MAX_ENTRIES;
    scan_dir(root, 0, &ignored, &mut budget)
}

fn scan_dir(
    dir: &Path,
    depth: usize,
    ignored: &std::collections::HashSet<&'static str>,
    budget: &mut usize,
) -> Vec<FileNode> {
    if depth >= MAX_DEPTH || *budget == 0 {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') && name != ".github" {
            continue;
        }
        let path = item.path();
        let is_dir = path.is_dir();
        if is_dir && ignored.contains(name.as_str()) {
            continue;
        }
        entries.push((is_dir, name.to_lowercase(), name, path));
    }
    // Directories first, then alphabetical
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut nodes = Vec::new();
    for (is_dir, _, name, path) in entries {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        let children = if is_dir && depth + 1 < MAX_DEPTH {
            scan_dir(&path, depth + 1, ignored, budget)
        } else {
            Vec::new()
        };
        nodes.push(FileNode {
            path,
            name,
            is_dir,
            children,
        });
    }
    nodes
}

pub fn read_file_preview(path: &Path) -> Result<(String, usize), String> {
    let meta = fs::metadata(path).map_err(|e| format!("Cannot read metadata: {e}"))?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!(
            "File too large for inline preview ({:.1} KB > 512 KB)",
            meta.len() as f64 / 1024.0
        ));
    }
    let bytes = fs::read(path).map_err(|e| format!("Cannot read file: {e}"))?;
    if bytes.iter().take(1024).any(|b| *b == 0) {
        return Err("Binary file — preview disabled".into());
    }
    let text = String::from_utf8_lossy(&bytes).to_string();
    let lines = text.lines().count();
    Ok((text, lines))
}

pub fn git_branch(root: &Path) -> Option<String> {
    let out = hidden_cmd("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn git_status(root: &Path) -> Vec<GitChange> {
    let Ok(out) = hidden_cmd("git")
        .args(["status", "--short"])
        .current_dir(root)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            if line.len() < 4 {
                return None;
            }
            let status = line[..2].trim().to_string();
            let path = line[3..].trim().to_string();
            Some(GitChange { status, path })
        })
        .collect()
}

pub fn git_diff(root: &Path, rel_path: Option<&str>) -> String {
    let mut cmd = hidden_cmd("git");
    cmd.args(["diff", "--no-color"]);
    if let Some(p) = rel_path {
        cmd.args(["--", p]);
    }
    match cmd.current_dir(root).output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            if text.trim().is_empty() {
                "No unstaged diff changes.".into()
            } else {
                text
            }
        }
        Ok(out) => String::from_utf8_lossy(&out.stderr).to_string(),
        Err(e) => format!("git diff failed: {e}"),
    }
}

pub fn search_in_workspace(root: &Path, query: &str) -> Vec<SearchHit> {
    let q = query.trim().to_ascii_lowercase();
    if q.len() < 2 {
        return Vec::new();
    }
    let ignored = default_ignored_dirs();
    let mut hits = Vec::new();
    search_dir(root, root, 0, &ignored, &q, &mut hits);
    hits
}

fn search_dir(
    root: &Path,
    dir: &Path,
    depth: usize,
    ignored: &std::collections::HashSet<&'static str>,
    query: &str,
    hits: &mut Vec<SearchHit>,
) {
    if depth >= MAX_DEPTH || hits.len() >= 80 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for item in rd.flatten() {
        if hits.len() >= 80 {
            return;
        }
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = item.path();
        if path.is_dir() {
            if !ignored.contains(name.as_str()) {
                search_dir(root, &path, depth + 1, ignored, query, hits);
            }
        } else if let Ok(meta) = fs::metadata(&path) {
            if meta.len() > 256 * 1024 {
                continue;
            }
            if let Ok(bytes) = fs::read(&path) {
                if bytes.iter().take(512).any(|b| *b == 0) {
                    continue;
                }
                let text = String::from_utf8_lossy(&bytes);
                for (li, line) in text.lines().enumerate() {
                    if line.to_ascii_lowercase().contains(query) {
                        let rel = path
                            .strip_prefix(root)
                            .unwrap_or(&path)
                            .to_string_lossy()
                            .replace('\\', "/");
                        hits.push(SearchHit {
                            path: path.clone(),
                            rel,
                            line_num: li + 1,
                            preview: line.trim().chars().take(90).collect(),
                        });
                        if hits.len() >= 80 {
                            return;
                        }
                    }
                }
            }
        }
    }
}

pub fn parse_split_diff(diff: &str) -> Vec<SplitDiffRow> {
    let mut rows = Vec::new();
    for line in diff.lines() {
        if line.starts_with("@@") || line.starts_with("diff ") || line.starts_with("index ") {
            rows.push(SplitDiffRow {
                left: Some(line.to_string()),
                right: Some(String::new()),
                kind: DiffRowKind::Header,
            });
        } else if line.starts_with('+') && !line.starts_with("+++") {
            rows.push(SplitDiffRow {
                left: None,
                right: Some(line[1..].to_string()),
                kind: DiffRowKind::Added,
            });
        } else if line.starts_with('-') && !line.starts_with("---") {
            rows.push(SplitDiffRow {
                left: Some(line[1..].to_string()),
                right: None,
                kind: DiffRowKind::Removed,
            });
        } else if !line.starts_with("---") && !line.starts_with("+++") {
            let content = line.strip_prefix(' ').unwrap_or(line).to_string();
            rows.push(SplitDiffRow {
                left: Some(content.clone()),
                right: Some(content),
                kind: DiffRowKind::Context,
            });
        }
    }
    rows
}

pub fn git_stage(root: &Path, path: Option<&str>) -> Result<(), String> {
    let mut cmd = hidden_cmd("git");
    match path {
        Some(p) => {
            cmd.args(["add", "--", p]);
        }
        None => {
            cmd.args(["add", "-A"]);
        }
    }
    let out = cmd
        .current_dir(root)
        .output()
        .map_err(|e| format!("git add failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn git_unstage(root: &Path, path: Option<&str>) -> Result<(), String> {
    let mut cmd = hidden_cmd("git");
    match path {
        Some(p) => {
            cmd.args(["reset", "HEAD", "--", p]);
        }
        None => {
            cmd.args(["reset", "HEAD"]);
        }
    }
    let out = cmd
        .current_dir(root)
        .output()
        .map_err(|e| format!("git reset failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn git_commit(root: &Path, message: &str) -> Result<String, String> {
    let msg = message.trim();
    if msg.is_empty() {
        return Err("Commit message cannot be empty.".into());
    }
    let out = hidden_cmd("git")
        .args(["commit", "-m", msg])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git commit failed: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("Committed.")
            .to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Err(if !err.is_empty() { err } else { stdout })
    }
}

#[derive(Clone, Debug)]
pub struct SavedSession {
    pub id: String,
    pub title: String,
    pub msg_count: usize,
    pub modified: String,
}

pub fn list_saved_sessions(root: &Path) -> Vec<SavedSession> {
    let mut dirs = vec![root.join(".ravel").join("sessions")];
    #[cfg(windows)]
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(Path::new(&local).join("Ravel").join("sessions"));
    }
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(Path::new(&home).join(".ravel").join("sessions"));
    }
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let id = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() || !seen.insert(id.clone()) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&p) else {
                continue;
            };
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let title = val
                .get("title")
                .or_else(|| val.get("name"))
                .and_then(|x| x.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| id.clone());
            let msg_count = val
                .get("messages")
                .and_then(|x| x.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.elapsed().ok())
                .map(|d| {
                    let mins = d.as_secs() / 60;
                    if mins < 60 {
                        format!("{mins}m ago")
                    } else if mins < 1440 {
                        format!("{}h ago", mins / 60)
                    } else {
                        format!("{}d ago", mins / 1440)
                    }
                })
                .unwrap_or_default();
            out.push(SavedSession {
                id,
                title,
                msg_count,
                modified,
            });
        }
    }
    out.truncate(30);
    out
}

pub fn hidden_cmd(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
