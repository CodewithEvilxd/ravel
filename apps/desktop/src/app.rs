use crate::agent::{save_provider_key, AgentBridge, AgentEvent};
use crate::assets::BrandAssets;
use crate::fonts::install_fonts;
use crate::graph::RepoGraph;
use crate::icons::{icon_button, paint_brand_mark, paint_icon, paint_woven_constellation, Icon};
use crate::markdown::{highlight_line_job, render_markdown};
use crate::models::{
    file_badge_color, AgentMode, CenterView, ChatMessage, ChatTab, DiffRowKind, FileNode,
    GitChange, ProviderRow, Role, SearchHit, SidebarTab, ToolCallEntry,
};
use crate::storage::{load_state, record_recent, save_state, DesktopState};
use crate::theme::{Palette, ThemeKind};
use crate::workspace::{
    git_branch, git_commit, git_diff, git_stage, git_status, git_unstage, list_saved_sessions,
    parse_split_diff, read_file_preview, scan_tree, search_in_workspace, SavedSession,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Key, Layout, Margin, Rect, RichText, ScrollArea,
    Sense, Stroke, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;

pub struct RavelApp {
    theme_kind: ThemeKind,
    engine_dir: PathBuf,
    workspace_dir: PathBuf,
    sidebar_open: bool,
    right_panel_open: bool,
    terminal_open: bool,
    command_palette_open: bool,
    palette_query: String,
    sidebar_tab: SidebarTab,
    center_view: CenterView,
    file_tree: Vec<FileNode>,
    expanded_dirs: HashSet<PathBuf>,
    file_filter: String,
    search_query: String,
    search_hits: Vec<SearchHit>,
    branch: Option<String>,
    git_changes: Vec<GitChange>,
    file_preview: Option<(PathBuf, String, usize)>,
    file_preview_err: Option<String>,
    editing_file: bool,
    edit_buffer: String,
    edit_dirty: bool,
    edit_feedback: Option<(bool, String)>,
    diff_preview: String,
    diff_label: String,
    split_diff: bool,
    repo_graph: RepoGraph,
    tabs: Vec<ChatTab>,
    active_tab: usize,
    next_tab_id: usize,
    bridge: AgentBridge,
    providers: Vec<ProviderRow>,
    terminal_input: String,
    terminal_log: Vec<(String, String, bool)>,
    terminal_running: bool,
    show_settings: bool,
    key_provider: String,
    key_value: String,
    key_status: Option<(bool, String)>,
    engine_input: String,
    show_ambient_art: bool,
    restore_last_folder: bool,
    assets: BrandAssets,
    state: DesktopState,
    commit_msg: String,
    git_feedback: Option<(bool, String)>,
    saved_sessions: Vec<SavedSession>,
    addons_info: String,
    prompt_history: Vec<String>,
    prompt_history_idx: Option<usize>,
    default_model_input: String,
    profile_name: String,
}

impl RavelApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let state = load_state();
        let theme_kind = state.theme;
        Palette::for_kind(theme_kind).apply(&cc.egui_ctx);
        let assets = BrandAssets::load(&cc.egui_ctx);

        let exe_parent = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let engine_dir = state
            .engine_dir
            .as_ref()
            .map(PathBuf::from)
            .filter(|p| {
                p.join("apps").join("cli").join("src").join("boot.tsx").exists()
                    || p.join("src").join("boot.tsx").exists()
            })
            .unwrap_or_else(|| detect_engine_dir(&exe_parent));

        let workspace_dir = if state.restore_last_folder {
            state
                .recent_folders
                .first()
                .map(PathBuf::from)
                .filter(|p| p.exists())
                .unwrap_or_else(|| engine_dir.clone())
        } else {
            engine_dir.clone()
        };

        let file_tree = scan_tree(&workspace_dir);
        let branch = git_branch(&workspace_dir);
        let git_changes = git_status(&workspace_dir);
        let repo_graph = RepoGraph::build(&workspace_dir);
        let saved_sessions = list_saved_sessions(&workspace_dir);

        let bridge = AgentBridge::new();
        bridge.load_providers_async(engine_dir.clone());
        bridge.load_addons_async(engine_dir.clone());

        let mut expanded_dirs = HashSet::new();
        expanded_dirs.insert(workspace_dir.join("src"));

        let engine_input = engine_dir.to_string_lossy().to_string();
        let show_ambient_art = state.show_ambient_art;
        let restore_last_folder = state.restore_last_folder;
        let default_model_input = state.last_model.clone();
        let profile_name = if state.profile.trim().is_empty() {
            "Default".into()
        } else {
            state.profile.clone()
        };
        let mut initial_tab = ChatTab::new(1, "New chat".into());
        initial_tab.model = default_model_input.clone();
        let initial_view = if restore_last_folder && !state.recent_folders.is_empty() {
            CenterView::Chat
        } else {
            CenterView::Welcome
        };

        Self {
            theme_kind,
            engine_dir,
            workspace_dir,
            sidebar_open: true,
            right_panel_open: false,
            terminal_open: false,
            command_palette_open: false,
            palette_query: String::new(),
            sidebar_tab: SidebarTab::Files,
            center_view: initial_view,
            file_tree,
            expanded_dirs,
            file_filter: String::new(),
            search_query: String::new(),
            search_hits: Vec::new(),
            branch,
            git_changes,
            file_preview: None,
            file_preview_err: None,
            editing_file: false,
            edit_buffer: String::new(),
            edit_dirty: false,
            edit_feedback: None,
            diff_preview: String::new(),
            diff_label: "Workspace diff".into(),
            split_diff: true,
            repo_graph,
            tabs: vec![initial_tab],
            active_tab: 0,
            next_tab_id: 2,
            bridge,
            providers: Vec::new(),
            terminal_input: String::new(),
            terminal_log: Vec::new(),
            terminal_running: false,
            show_settings: false,
            key_provider: "anthropic".into(),
            key_value: String::new(),
            key_status: None,
            engine_input,
            show_ambient_art,
            restore_last_folder,
            assets,
            state,
            commit_msg: String::new(),
            git_feedback: None,
            saved_sessions,
            addons_info: String::new(),
            prompt_history: Vec::new(),
            prompt_history_idx: None,
            default_model_input,
            profile_name,
        }
    }

    fn persist(&mut self) {
        self.state.theme = self.theme_kind;
        self.state.engine_dir = Some(self.engine_dir.to_string_lossy().to_string());
        self.state.show_ambient_art = self.show_ambient_art;
        self.state.restore_last_folder = self.restore_last_folder;
        self.state.last_model = self.default_model_input.trim().to_string();
        self.state.profile = self.profile_name.clone();
        save_state(&self.state);
    }

    fn switch_workspace(&mut self, dir: PathBuf) {
        self.workspace_dir = dir;
        self.expanded_dirs.clear();
        self.expanded_dirs.insert(self.workspace_dir.join("src"));
        self.search_hits.clear();
        record_recent(&mut self.state, &self.workspace_dir);
        self.refresh_workspace();
        self.center_view = CenterView::Chat;
    }

    fn refresh_workspace(&mut self) {
        self.file_tree = scan_tree(&self.workspace_dir);
        self.branch = git_branch(&self.workspace_dir);
        self.git_changes = git_status(&self.workspace_dir);
        self.repo_graph = RepoGraph::build(&self.workspace_dir);
        self.saved_sessions = list_saved_sessions(&self.workspace_dir);
    }

    fn open_folder_dialog(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.switch_workspace(dir);
        }
    }

    fn open_file(&mut self, path: PathBuf) {
        self.editing_file = false;
        self.edit_dirty = false;
        self.edit_feedback = None;
        match read_file_preview(&path) {
            Ok((content, lines)) => {
                self.edit_buffer = content.clone();
                self.file_preview = Some((path.clone(), content, lines));
                self.file_preview_err = None;
            }
            Err(e) => {
                self.edit_buffer.clear();
                self.file_preview = None;
                self.file_preview_err = Some(e);
            }
        }
        self.center_view = CenterView::File(path);
    }

    fn save_current_file(&mut self) {
        if let CenterView::File(ref path) = self.center_view {
            match std::fs::write(path, &self.edit_buffer) {
                Ok(()) => {
                    let lines = self.edit_buffer.lines().count();
                    self.file_preview = Some((path.clone(), self.edit_buffer.clone(), lines));
                    self.edit_dirty = false;
                    self.edit_feedback = Some((true, "Saved".into()));
                    self.git_changes = git_status(&self.workspace_dir);
                }
                Err(e) => self.edit_feedback = Some((false, format!("Save failed: {e}"))),
            }
        }
    }

    fn export_chat_markdown(&self) {
        let tab = &self.tabs[self.active_tab];
        if tab.messages.is_empty() {
            return;
        }
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name("ravel-chat.md")
            .save_file()
        {
            let mut md = format!("# {}\n\n", tab.title);
            for m in &tab.messages {
                let role = match m.role {
                    Role::User => "## You",
                    Role::Assistant => "## Ravel",
                    Role::System => "> System:",
                    Role::Error => "> Error:",
                };
                md.push_str(role);
                md.push('\n');
                md.push_str(&m.content);
                md.push_str("\n\n");
            }
            let _ = std::fs::write(dest, md);
        }
    }

    fn open_diff(&mut self, rel: Option<String>) {
        self.diff_label = rel
            .clone()
            .unwrap_or_else(|| "All unstaged changes".to_string());
        self.diff_preview = git_diff(&self.workspace_dir, rel.as_deref());
        self.center_view = CenterView::Diff(self.diff_label.clone());
    }

    fn new_tab(&mut self) {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let mut tab = ChatTab::new(id, "New chat".into());
        tab.model = self.default_model_input.trim().to_string();
        tab.mode = match self.profile_name.as_str() {
            "Fast" => AgentMode::Auto,
            "Deep" => AgentMode::Architect,
            _ => AgentMode::Default,
        };
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.center_view = CenterView::Chat;
    }

    fn send_prompt(&mut self, prompt: String) {
        let trimmed = prompt.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let tab = &mut self.tabs[self.active_tab];
        if tab.is_streaming {
            return;
        }
        if self.prompt_history.last().map(|s| s.as_str()) != Some(trimmed.as_str()) {
            self.prompt_history.push(trimmed.clone());
            if self.prompt_history.len() > 50 {
                self.prompt_history.remove(0);
            }
        }
        self.prompt_history_idx = None;
        if tab.title == "New chat" {
            tab.title = truncate(&trimmed, 24);
        }
        tab.messages.push(ChatMessage::user(trimmed.clone()));
        tab.messages.push(ChatMessage::assistant());
        tab.input.clear();
        tab.is_streaming = true;
        tab.status_note = "Thinking…".into();

        self.bridge.run_prompt(
            tab.id,
            self.engine_dir.clone(),
            self.workspace_dir.clone(),
            trimmed,
            tab.mode,
            tab.model.clone(),
            tab.session_id.clone(),
        );
        self.center_view = CenterView::Chat;
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::K)) {
            self.command_palette_open = !self.command_palette_open;
            self.palette_query.clear();
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.command_palette_open = false;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::T)) {
            self.new_tab();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::B)) {
            self.sidebar_open = !self.sidebar_open;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::J)) {
            self.terminal_open = !self.terminal_open;
        }
        if self.editing_file && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::S)) {
            self.save_current_file();
        }
    }

    fn poll_agent_events(&mut self, ctx: &egui::Context) {
        let mut any = false;
        while let Ok(ev) = self.bridge.rx.try_recv() {
            any = true;
            match ev {
                AgentEvent::Start {
                    tab_id,
                    model,
                    repo_files,
                    repo_symbols,
                    session_id,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !model.is_empty() {
                            tab.model = model;
                        }
                        tab.repo_files = repo_files;
                        tab.repo_symbols = repo_symbols;
                        if session_id.is_some() {
                            tab.session_id = session_id;
                        }
                        tab.status_note = "Streaming…".into();
                    }
                }
                AgentEvent::Text { tab_id, content } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.ensure_assistant_message().content.push_str(&content);
                    }
                }
                AgentEvent::Reasoning { tab_id, content } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.ensure_assistant_message().reasoning.push_str(&content);
                    }
                }
                AgentEvent::ToolCall {
                    tab_id,
                    tool,
                    summary,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.status_note = format!("Running {tool}…");
                        tab.tool_trace.push(ToolCallEntry {
                            tool: tool.clone(),
                            summary: summary.clone(),
                            done: false,
                        });
                        tab.ensure_assistant_message().tool_calls.push(ToolCallEntry {
                            tool,
                            summary,
                            done: false,
                        });
                    }
                }
                AgentEvent::ToolResult {
                    tab_id,
                    tool,
                    summary,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if let Some(tr) = tab
                            .tool_trace
                            .iter_mut()
                            .rev()
                            .find(|tc| tc.tool == tool && !tc.done)
                        {
                            tr.done = true;
                            if !summary.is_empty() {
                                tr.summary = summary.clone();
                            }
                        }
                        let msg = tab.ensure_assistant_message();
                        if let Some(tc) = msg
                            .tool_calls
                            .iter_mut()
                            .rev()
                            .find(|tc| tc.tool == tool && !tc.done)
                        {
                            tc.done = true;
                            if !summary.is_empty() {
                                tc.summary = summary;
                            }
                        }
                    }
                }
                AgentEvent::Step {
                    tab_id,
                    tokens_in,
                    tokens_out,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.tokens_in = tokens_in;
                        tab.tokens_out = tokens_out;
                    }
                }
                AgentEvent::Done {
                    tab_id,
                    output,
                    tokens_in,
                    tokens_out,
                    files_edited,
                    duration_ms,
                    error,
                } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.tokens_in = tokens_in;
                        tab.tokens_out = tokens_out;
                        for f in &files_edited {
                            if !tab.all_edited_files.contains(f) {
                                tab.all_edited_files.push(f.clone());
                            }
                        }
                        let msg = tab.ensure_assistant_message();
                        if msg.content.trim().is_empty() && !output.trim().is_empty() {
                            msg.content = output;
                        }
                        msg.files_edited = files_edited;
                        msg.duration_ms = Some(duration_ms);
                        if let Some(err) = error {
                            tab.messages.push(ChatMessage::error(err));
                        }
                        tab.status_note = format!("Done · {:.1}s", duration_ms as f64 / 1000.0);
                    }
                    self.git_changes = git_status(&self.workspace_dir);
                }
                AgentEvent::Warning { tab_id, message } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.messages.push(ChatMessage::system(message));
                    }
                }
                AgentEvent::Error { tab_id, error } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.messages.push(ChatMessage::error(error));
                        tab.status_note = "Error".into();
                    }
                }
                AgentEvent::Finished { tab_id } => {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.is_streaming = false;
                        if tab.status_note == "Thinking…" || tab.status_note == "Streaming…" {
                            tab.status_note = "Ready".into();
                        }
                    }
                }
                AgentEvent::ProvidersLoaded(rows) => {
                    self.providers = rows;
                }
                AgentEvent::AddonsLoaded(info) => {
                    self.addons_info = info;
                }
                AgentEvent::TerminalOutput { cmd, output, ok } => {
                    self.terminal_running = false;
                    self.terminal_log.push((cmd, output, ok));
                    if self.terminal_log.len() > 60 {
                        self.terminal_log.remove(0);
                    }
                }
            }
        }
        if any || self.terminal_running || self.tabs.iter().any(|t| t.is_streaming) {
            ctx.request_repaint_after(std::time::Duration::from_millis(55));
        }
    }

    // ── Far-left 48px vertical Activity Rail ────────────────────────────
    fn render_activity_rail(&mut self, ctx: &egui::Context, p: Palette) {
        let mut cycle_theme = false;
        egui::SidePanel::left("activity_rail")
            .resizable(false)
            .exact_width(48.0)
            .frame(
                Frame::new()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(0, 10)),
            )
            .show(ctx, |ui| {
                // Draw subtle right hairline divider
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(r.right(), r.top() - 10.0),
                        egui::pos2(r.right(), r.bottom() + 10.0),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );

                ui.vertical_centered(|ui| {
                    // Nano Banana origami Ravel mascot emblem
                    let (logo_rect, logo_resp) =
                        ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                    if let Some(tex) = &self.assets.mascot {
                        ui.painter().image(
                            tex.id(),
                            logo_rect,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        paint_brand_mark(ui.painter(), logo_rect, p.brand, p.accent);
                    }
                    if logo_resp.on_hover_text("Ravel Home").clicked() {
                        self.center_view = CenterView::Welcome;
                    }

                    ui.add_space(16.0);

                    let items = [
                        (Icon::Home, None, 2u8, "Home"),
                        (Icon::Files, Some(SidebarTab::Files), 0, "Files (Ctrl+B)"),
                        (Icon::Search, Some(SidebarTab::Search), 0, "Search"),
                        (Icon::Git, Some(SidebarTab::Git), 0, "Source Control"),
                        (Icon::History, Some(SidebarTab::Sessions), 0, "Saved Sessions"),
                        (Icon::Graph, None, 1, "Dependency Graph"),
                        (Icon::Key, Some(SidebarTab::Providers), 0, "Providers & Keys"),
                    ];

                    for (ic, st, kind, tip) in items {
                        let active = if kind == 1 {
                            self.center_view == CenterView::Graph
                        } else if kind == 2 {
                            self.center_view == CenterView::Welcome
                        } else {
                            self.sidebar_open && st == Some(self.sidebar_tab)
                        };
                        let resp = icon_button(
                            ui,
                            ic,
                            34.0,
                            active,
                            p.brand.gamma_multiply(0.14),
                            p.brand,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            tip,
                        );
                        if active {
                            let ir = resp.rect;
                            ui.painter().rect_filled(
                                Rect::from_min_max(
                                    egui::pos2(r.left(), ir.top() + 7.0),
                                    egui::pos2(r.left() + 2.5, ir.bottom() - 7.0),
                                ),
                                2.0,
                                p.brand,
                            );
                        }
                        if resp.clicked() {
                            if kind == 1 {
                                self.center_view = if self.center_view == CenterView::Graph {
                                    CenterView::Chat
                                } else {
                                    CenterView::Graph
                                };
                            } else if kind == 2 {
                                self.center_view = CenterView::Welcome;
                            } else if let Some(target) = st {
                                if self.sidebar_open && self.sidebar_tab == target {
                                    self.sidebar_open = false;
                                } else {
                                    self.sidebar_open = true;
                                    self.sidebar_tab = target;
                                    if target == SidebarTab::Git {
                                        self.git_changes = git_status(&self.workspace_dir);
                                    } else if target == SidebarTab::Sessions {
                                        self.saved_sessions =
                                            list_saved_sessions(&self.workspace_dir);
                                    } else if target == SidebarTab::Providers {
                                        self.bridge.load_providers_async(self.engine_dir.clone());
                                    }
                                }
                            }
                        }
                        ui.add_space(4.0);
                    }

                    // Bottom utilities pinned to rail floor
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        if icon_button(
                            ui,
                            Icon::Settings,
                            34.0,
                            self.show_settings,
                            p.brand.gamma_multiply(0.14),
                            p.brand,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            "Settings",
                        )
                        .clicked()
                        {
                            self.show_settings = !self.show_settings;
                            if self.show_settings {
                                self.bridge.load_providers_async(self.engine_dir.clone());
                            }
                        }
                        ui.add_space(4.0);
                        if icon_button(
                            ui,
                            Icon::Theme,
                            34.0,
                            false,
                            p.bg_elevated,
                            p.brand,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            &format!("Theme: {} (click to switch)", self.theme_kind.label()),
                        )
                        .clicked()
                        {
                            cycle_theme = true;
                        }
                        ui.add_space(4.0);
                        if icon_button(
                            ui,
                            Icon::Terminal,
                            34.0,
                            self.terminal_open,
                            p.brand.gamma_multiply(0.14),
                            p.brand,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            "Terminal (Ctrl+J)",
                        )
                        .clicked()
                        {
                            self.terminal_open = !self.terminal_open;
                        }
                    });
                });
            });

        if cycle_theme {
            self.theme_kind = self.theme_kind.next();
            Palette::for_kind(self.theme_kind).apply(ctx);
            self.persist();
        }
    }

    // ── Clean Minimalist Top Bar ────────────────────────────────────────
    fn render_top_bar(&mut self, ctx: &egui::Context, p: Palette) {
        let mut open_folder = false;
        let mut do_new_tab = false;

        egui::TopBottomPanel::top("top_bar")
            .exact_height(44.0)
            .frame(
                Frame::new()
                    .fill(p.bg_sidebar)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(bar_rect.left() - 14.0, bar_rect.bottom()),
                        egui::pos2(bar_rect.right() + 14.0, bar_rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );

                ui.horizontal_centered(|ui| {
                    // Workspace selector pill
                    let folder_name = self
                        .workspace_dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("workspace");
                    let ws_resp = Frame::new()
                        .fill(p.bg_panel)
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(9, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ir, _) =
                                    ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                paint_icon(ui.painter(), ir, Icon::Folder, p.brand_soft);
                                ui.label(RichText::new(folder_name).size(12.2).color(p.text));
                            });
                        });
                    if ui
                        .interact(ws_resp.response.rect, ui.id().with("ws"), Sense::click())
                        .on_hover_text("Change workspace folder")
                        .clicked()
                    {
                        open_folder = true;
                    }

                    if let Some(br) = &self.branch {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (ir, _) =
                                ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                            paint_icon(ui.painter(), ir, Icon::Git, p.info);
                            ui.label(RichText::new(br).size(11.5).color(p.text_sec));
                        });
                    }

                    ui.add_space(16.0);

                    // Clean underline tabs
                    let mut switch_to = None;
                    let mut close_idx = None;
                    for (idx, tab) in self.tabs.iter().enumerate() {
                        let active = idx == self.active_tab && self.center_view == CenterView::Chat;
                        let resp = Frame::new()
                            .fill(if active { p.bg_app } else { Color32::TRANSPARENT })
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if tab.is_streaming {
                                        let (dr, _) =
                                            ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                        ui.painter().circle_filled(dr.center(), 3.2, p.accent);
                                    }
                                    let lbl = ui.add(
                                        egui::Label::new(
                                            RichText::new(&tab.title).size(12.2).color(if active {
                                                p.text
                                            } else {
                                                p.text_muted
                                            }),
                                        )
                                        .sense(Sense::click()),
                                    );
                                    if lbl.clicked() {
                                        switch_to = Some(idx);
                                    }
                                    if self.tabs.len() > 1 {
                                        let (xr, xresp) =
                                            ui.allocate_exact_size(Vec2::splat(14.0), Sense::click());
                                        paint_icon(
                                            ui.painter(),
                                            xr,
                                            Icon::Close,
                                            if xresp.hovered() {
                                                p.text
                                            } else {
                                                p.text_muted
                                            },
                                        );
                                        if xresp.clicked() {
                                            close_idx = Some(idx);
                                        }
                                    }
                                });
                            });
                        if active {
                            let r = resp.response.rect;
                            ui.painter().line_segment(
                                [
                                    egui::pos2(r.left() + 8.0, r.bottom()),
                                    egui::pos2(r.right() - 8.0, r.bottom()),
                                ],
                                Stroke::new(2.0_f32, p.brand),
                            );
                        }
                    }
                    if let Some(idx) = switch_to {
                        self.active_tab = idx;
                        self.center_view = CenterView::Chat;
                    }
                    if let Some(idx) = close_idx {
                        self.tabs.remove(idx);
                        if self.active_tab >= self.tabs.len() {
                            self.active_tab = self.tabs.len() - 1;
                        }
                    }

                    if icon_button(
                        ui,
                        Icon::Plus,
                        26.0,
                        false,
                        p.bg_elevated,
                        p.text,
                        p.text_muted,
                        p.bg_hover,
                        p.text,
                        "New chat (Ctrl+T)",
                    )
                    .clicked()
                    {
                        do_new_tab = true;
                    }

                    // Right side minimal actions
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(
                            ui,
                            Icon::PanelRight,
                            28.0,
                            self.right_panel_open,
                            p.brand.gamma_multiply(0.14),
                            p.brand,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            "Toggle Inspector",
                        )
                        .clicked()
                        {
                            self.right_panel_open = !self.right_panel_open;
                        }

                        ui.add_space(4.0);

                        // Sleek command palette trigger
                        let cp = Frame::new()
                            .fill(p.bg_panel)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                    paint_icon(ui.painter(), ir, Icon::Command, p.text_muted);
                                    ui.label(
                                        RichText::new("Commands").size(11.5).color(p.text_sec),
                                    );
                                    ui.label(
                                        RichText::new("Ctrl+K")
                                            .monospace()
                                            .size(10.0)
                                            .color(p.text_muted),
                                    );
                                });
                            });
                        if ui
                            .interact(cp.response.rect, ui.id().with("cmd_btn"), Sense::click())
                            .clicked()
                        {
                            self.command_palette_open = !self.command_palette_open;
                            self.palette_query.clear();
                        }
                    });
                });
            });

        if open_folder {
            self.open_folder_dialog();
        }
        if do_new_tab {
            self.new_tab();
        }
    }

    // ── Sleek Borderless Sidebar Panel ──────────────────────────────────
    fn render_sidebar(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.sidebar_open {
            return;
        }
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(256.0)
            .width_range(200.0..=400.0)
            .frame(
                Frame::new()
                    .fill(p.bg_sidebar)
                    .inner_margin(Margin::symmetric(10, 12)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(r.right(), r.top() - 12.0),
                        egui::pos2(r.right(), r.bottom() + 12.0),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );

                // Section title + refresh
                let heading = match self.sidebar_tab {
                    SidebarTab::Files => "EXPLORER",
                    SidebarTab::Search => "SEARCH",
                    SidebarTab::Git => "SOURCE CONTROL",
                    SidebarTab::Sessions => "SAVED SESSIONS",
                    SidebarTab::Providers => "PROVIDERS",
                };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(heading)
                            .strong()
                            .size(10.8)
                            .color(p.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(
                            ui,
                            Icon::Refresh,
                            22.0,
                            false,
                            p.bg_elevated,
                            p.text,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            "Refresh workspace",
                        )
                        .clicked()
                        {
                            self.refresh_workspace();
                        }
                    });
                });
                ui.add_space(8.0);

                match self.sidebar_tab {
                    SidebarTab::Files => {
                        Frame::new()
                            .fill(p.bg_input)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.file_filter)
                                        .hint_text("Filter files…")
                                        .desired_width(f32::INFINITY)
                                        .frame(false),
                                );
                            });
                        ui.add_space(8.0);
                        let filter = self.file_filter.trim().to_ascii_lowercase();
                        let mut clicked_file = None;
                        let nodes = self.file_tree.clone();
                        ScrollArea::vertical().show(ui, |ui| {
                            self.render_tree_nodes(
                                ui,
                                &nodes,
                                0,
                                &filter,
                                p,
                                &mut clicked_file,
                            );
                        });
                        if let Some(path) = clicked_file {
                            self.open_file(path);
                        }
                    }
                    SidebarTab::Search => {
                        Frame::new()
                            .fill(p.bg_input)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.search_query)
                                        .hint_text("Search text… (Enter)")
                                        .desired_width(f32::INFINITY)
                                        .frame(false),
                                );
                                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                    self.search_hits = search_in_workspace(
                                        &self.workspace_dir,
                                        &self.search_query,
                                    );
                                }
                            });
                        ui.add_space(8.0);
                        let mut open_path = None;
                        ScrollArea::vertical().show(ui, |ui| {
                            if self.search_hits.is_empty() {
                                ui.label(
                                    RichText::new("Press Enter to search across project files.")
                                        .size(11.5)
                                        .color(p.text_muted),
                                );
                            }
                            for hit in &self.search_hits {
                                let card = Frame::new()
                                    .fill(p.bg_panel)
                                    .corner_radius(CornerRadius::same(7))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new(format!("{}:{}", hit.rel, hit.line_num))
                                                .monospace()
                                                .size(10.5)
                                                .color(p.brand_soft),
                                        );
                                        ui.label(
                                            RichText::new(&hit.preview)
                                                .monospace()
                                                .size(10.5)
                                                .color(p.text_sec),
                                        );
                                    });
                                if ui
                                    .interact(
                                        card.response.rect,
                                        ui.id().with((&hit.rel, hit.line_num)),
                                        Sense::click(),
                                    )
                                    .clicked()
                                {
                                    open_path = Some(hit.path.clone());
                                }
                                ui.add_space(3.0);
                            }
                        });
                        if let Some(fp) = open_path {
                            self.open_file(fp);
                        }
                    }
                    SidebarTab::Git => {
                        // Stage / Commit composer
                        Frame::new()
                            .fill(p.bg_input)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.commit_msg)
                                        .hint_text("Commit message…")
                                        .desired_width(f32::INFINITY)
                                        .frame(false),
                                );
                            });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Commit")
                                            .size(11.5)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(p.brand)
                                    .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                match git_commit(&self.workspace_dir, &self.commit_msg) {
                                    Ok(msg) => {
                                        self.commit_msg.clear();
                                        self.git_feedback = Some((true, msg));
                                        self.git_changes = git_status(&self.workspace_dir);
                                    }
                                    Err(err) => self.git_feedback = Some((false, err)),
                                }
                            }
                            if ui.small_button("Stage All").clicked() {
                                if let Err(e) = git_stage(&self.workspace_dir, None) {
                                    self.git_feedback = Some((false, e));
                                } else {
                                    self.git_changes = git_status(&self.workspace_dir);
                                    self.git_feedback = Some((true, "All changes staged.".into()));
                                }
                            }
                            if ui.small_button("Diff").clicked() {
                                self.open_diff(None);
                            }
                        });
                        if let Some((ok, msg)) = &self.git_feedback {
                            ui.label(
                                RichText::new(msg)
                                    .size(10.5)
                                    .color(if *ok { p.success } else { p.error }),
                            );
                        }
                        ui.add_space(8.0);
                        if self.git_changes.is_empty() {
                            ui.label(
                                RichText::new("Working tree is clean.")
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                        } else {
                            let mut open_rel = None;
                            let mut stage_one = None;
                            let mut unstage_one = None;
                            ScrollArea::vertical().show(ui, |ui| {
                                for ch in &self.git_changes {
                                    let c = match ch.status.as_str() {
                                        "M" => p.warning,
                                        "A" | "??" => p.success,
                                        "D" => p.error,
                                        _ => p.info,
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{:>2}", ch.status))
                                                .monospace()
                                                .size(10.8)
                                                .color(c),
                                        );
                                        let lbl = ui.add(
                                            egui::Label::new(
                                                RichText::new(&ch.path)
                                                    .size(11.6)
                                                    .color(p.text_sec),
                                            )
                                            .truncate()
                                            .sense(Sense::click()),
                                        );
                                        if lbl.clicked() {
                                            open_rel = Some(ch.path.clone());
                                        }
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui.small_button("−").on_hover_text("Unstage").clicked() {
                                                unstage_one = Some(ch.path.clone());
                                            }
                                            if ui.small_button("+").on_hover_text("Stage").clicked() {
                                                stage_one = Some(ch.path.clone());
                                            }
                                        });
                                    });
                                }
                            });
                            if let Some(p_str) = stage_one {
                                let _ = git_stage(&self.workspace_dir, Some(&p_str));
                                self.git_changes = git_status(&self.workspace_dir);
                            }
                            if let Some(p_str) = unstage_one {
                                let _ = git_unstage(&self.workspace_dir, Some(&p_str));
                                self.git_changes = git_status(&self.workspace_dir);
                            }
                            if let Some(rel) = open_rel {
                                self.open_diff(Some(rel));
                            }
                        }
                    }
                    SidebarTab::Sessions => {
                        let mut resume_session: Option<(String, String)> = None;
                        ScrollArea::vertical().show(ui, |ui| {
                            if self.saved_sessions.is_empty() {
                                ui.label(
                                    RichText::new("No saved sessions yet.\nStart a chat and Ravel will save it here.")
                                        .size(11.8)
                                        .color(p.text_muted),
                                );
                            }
                            for s in &self.saved_sessions {
                                let card = Frame::new()
                                    .fill(p.bg_panel)
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::same(9))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new(truncate(&s.title, 28))
                                                .strong()
                                                .size(12.2)
                                                .color(p.text),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} msgs · {}",
                                                s.msg_count, s.modified
                                            ))
                                            .size(10.5)
                                            .color(p.text_muted),
                                        );
                                    });
                                if ui
                                    .interact(
                                        card.response.rect,
                                        ui.id().with(&s.id),
                                        Sense::click(),
                                    )
                                    .clicked()
                                {
                                    resume_session = Some((s.id.clone(), s.title.clone()));
                                }
                                ui.add_space(4.0);
                            }
                        });
                        if let Some((sid, title)) = resume_session {
                            let id = self.next_tab_id;
                            self.next_tab_id += 1;
                            let mut tab = ChatTab::new(id, truncate(&title, 20));
                            tab.session_id = Some(sid.clone());
                            tab.messages.push(ChatMessage::system(format!(
                                "Resumed session {sid}. Send a message to continue."
                            )));
                            self.tabs.push(tab);
                            self.active_tab = self.tabs.len() - 1;
                            self.center_view = CenterView::Chat;
                        }
                    }
                    SidebarTab::Providers => {
                        ScrollArea::vertical().show(ui, |ui| {
                            if self.providers.is_empty() {
                                ui.label(
                                    RichText::new("Loading providers…")
                                        .size(12.0)
                                        .color(p.text_muted),
                                );
                            }
                            for row in &self.providers {
                                let ready = row.status.contains("ready");
                                ui.horizontal(|ui| {
                                    let (dr, _) =
                                        ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                                    ui.painter().circle_filled(
                                        dr.center(),
                                        3.2,
                                        if ready { p.success } else { p.text_muted.gamma_multiply(0.5) },
                                    );
                                    ui.label(RichText::new(&row.id).size(12.2).color(p.text))
                                        .on_hover_text(if row.env_hint.is_empty() {
                                            row.status.as_str()
                                        } else {
                                            row.env_hint.as_str()
                                        });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(if ready { "Ready" } else { "Add key" })
                                                .size(10.5)
                                                .color(if ready { p.success } else { p.text_muted }),
                                        );
                                    });
                                });
                                ui.add_space(3.0);
                            }
                            ui.add_space(10.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new("Configure API keys")
                                        .fill(p.brand)
                                        .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                self.show_settings = true;
                            }
                        });
                    }
                }
            });
    }

    // ── Sleek Tonal Right Inspector ─────────────────────────────────────
    fn render_right_inspector(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.right_panel_open {
            return;
        }
        let mut open_file_req = None;
        let mut ask_about_req = None;
        let mut open_diff_req = None;
        let mut do_clear = false;
        let mut do_graph = false;

        egui::SidePanel::right("inspector")
            .resizable(true)
            .default_width(250.0)
            .width_range(200.0..=360.0)
            .frame(
                Frame::new()
                    .fill(p.bg_sidebar)
                    .inner_margin(Margin::symmetric(12, 12)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(r.left(), r.top() - 12.0),
                        egui::pos2(r.left(), r.bottom() + 12.0),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );

                ui.label(
                    RichText::new("INSPECTOR")
                        .strong()
                        .size(10.8)
                        .color(p.text_muted),
                );
                ui.add_space(8.0);

                ScrollArea::vertical().show(ui, |ui| {
                    if self.center_view == CenterView::Graph {
                        if let Some(sel) = self.repo_graph.selected {
                            let node = self.repo_graph.nodes[sel].clone();
                            let inc = self.repo_graph.incoming(sel);
                            let out = self.repo_graph.outgoing(sel);
                            Frame::new()
                                .fill(p.bg_panel)
                                .corner_radius(CornerRadius::same(9))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new(&node.name)
                                            .strong()
                                            .size(13.0)
                                            .color(p.text),
                                    );
                                    ui.label(
                                        RichText::new(&node.rel)
                                            .monospace()
                                            .size(10.0)
                                            .color(p.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("Open").clicked() {
                                            open_file_req = Some(node.path.clone());
                                        }
                                        if ui
                                            .add(
                                                egui::Button::new("Ask Ravel")
                                                    .fill(p.brand.gamma_multiply(0.25)),
                                            )
                                            .clicked()
                                        {
                                            ask_about_req = Some(format!(
                                                "Explain `{}` and how its imports/callers interact.",
                                                node.rel
                                            ));
                                        }
                                    });
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(format!("Imported by ({})", inc.len()))
                                            .size(10.8)
                                            .color(p.info),
                                    );
                                    for i in inc.into_iter().take(8) {
                                        ui.label(
                                            RichText::new(self.repo_graph.nodes[i].name.clone())
                                                .monospace()
                                                .size(10.5)
                                                .color(p.text_sec),
                                        );
                                    }
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(format!("Imports ({})", out.len()))
                                            .size(10.8)
                                            .color(p.brand_soft),
                                    );
                                    for i in out.into_iter().take(8) {
                                        ui.label(
                                            RichText::new(self.repo_graph.nodes[i].name.clone())
                                                .monospace()
                                                .size(10.5)
                                                .color(p.text_sec),
                                        );
                                    }
                                });
                            ui.add_space(10.0);
                        }
                    }

                    let tab = &self.tabs[self.active_tab];
                    Frame::new()
                        .fill(p.bg_panel)
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::same(11))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                RichText::new("SESSION")
                                    .strong()
                                    .size(9.8)
                                    .color(p.text_muted),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(format!("Mode  ·  {}", tab.mode.label()))
                                    .size(12.2)
                                    .color(p.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "Graph  ·  {} files, {} edges",
                                    self.repo_graph.nodes.len(),
                                    self.repo_graph.edges.len()
                                ))
                                .size(11.5)
                                .color(p.text_sec),
                            );
                            let total_tok = tab.tokens_in + tab.tokens_out;
                            if total_tok > 0 {
                                let frac = (total_tok as f32 / 200_000.0).clamp(0.0, 1.0);
                                ui.add_space(6.0);
                                ui.add(
                                    egui::ProgressBar::new(frac)
                                        .fill(if frac < 0.55 {
                                            p.success
                                        } else if frac < 0.8 {
                                            p.warning
                                        } else {
                                            p.error
                                        })
                                        .text(format!("{:.1}k / 200k", total_tok as f32 / 1000.0)),
                                );
                            }
                        });

                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format!("EDITED FILES ({})", tab.all_edited_files.len()))
                            .strong()
                            .size(9.8)
                            .color(p.text_muted),
                    );
                    if tab.all_edited_files.is_empty() {
                        ui.label(
                            RichText::new("No edits yet")
                                .size(11.5)
                                .color(p.text_muted),
                        );
                    } else {
                        for f in &tab.all_edited_files {
                            if ui
                                .button(RichText::new(f).monospace().size(11.0).color(p.success))
                                .clicked()
                            {
                                open_diff_req = Some(f.clone());
                            }
                        }
                    }

                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format!("TOOL TRACE ({})", tab.tool_trace.len()))
                            .strong()
                            .size(9.8)
                            .color(p.text_muted),
                    );
                    if tab.tool_trace.is_empty() {
                        ui.label(
                            RichText::new("No tool calls yet")
                                .size(11.5)
                                .color(p.text_muted),
                        );
                    } else {
                        for tc in tab.tool_trace.iter().rev().take(12) {
                            ui.horizontal(|ui| {
                                let (dr, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(
                                    dr.center(),
                                    2.8,
                                    if tc.done { p.success } else { p.warning },
                                );
                                ui.label(
                                    RichText::new(&tc.tool)
                                        .monospace()
                                        .size(11.0)
                                        .color(p.brand_soft),
                                )
                                .on_hover_text(&tc.summary);
                            });
                        }
                    }

                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("ACTIONS")
                            .strong()
                            .size(9.8)
                            .color(p.text_muted),
                    );
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new("Open Repo Graph"),
                        )
                        .clicked()
                    {
                        do_graph = true;
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new("View Workspace Diff"),
                        )
                        .clicked()
                    {
                        open_diff_req = Some(String::new());
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new("Export Chat (.md)"),
                        )
                        .clicked()
                    {
                        self.export_chat_markdown();
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new("Clear Current Tab"),
                        )
                        .clicked()
                    {
                        do_clear = true;
                    }
                });
            });

        if let Some(fp) = open_file_req {
            self.open_file(fp);
        }
        if let Some(prompt) = ask_about_req {
            self.send_prompt(prompt);
        }
        if let Some(f) = open_diff_req {
            self.open_diff(if f.is_empty() { None } else { Some(f) });
        }
        if do_graph {
            self.center_view = CenterView::Graph;
        }
        if do_clear {
            let tab = &mut self.tabs[self.active_tab];
            tab.messages.clear();
            tab.tool_trace.clear();
            tab.all_edited_files.clear();
            tab.title = "New chat".into();
        }
    }

    // ── Bottom Terminal Drawer ──────────────────────────────────────────
    fn render_terminal_drawer(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.terminal_open {
            return;
        }
        let mut run_cmd: Option<String> = None;
        egui::TopBottomPanel::bottom("terminal_drawer")
            .resizable(true)
            .default_height(180.0)
            .height_range(100.0..=360.0)
            .frame(
                Frame::new()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(r.left() - 14.0, r.top() - 10.0),
                        egui::pos2(r.right() + 14.0, r.top() - 10.0),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("TERMINAL")
                            .strong()
                            .size(10.5)
                            .color(p.text_muted),
                    );
                    if self.terminal_running {
                        ui.label(RichText::new("running…").size(10.5).color(p.warning));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(
                            ui,
                            Icon::Close,
                            20.0,
                            false,
                            p.bg_elevated,
                            p.text,
                            p.text_muted,
                            p.bg_hover,
                            p.text,
                            "Close terminal",
                        )
                        .clicked()
                        {
                            self.terminal_open = false;
                        }
                        if ui.small_button("Clear").clicked() {
                            self.terminal_log.clear();
                        }
                    });
                });
                ui.add_space(4.0);
                ScrollArea::vertical()
                    .id_salt("term_scroll")
                    .stick_to_bottom(true)
                    .max_height(ui.available_height() - 34.0)
                    .show(ui, |ui| {
                        for (cmd, out, ok) in &self.terminal_log {
                            ui.label(
                                RichText::new(format!("$ {cmd}"))
                                    .monospace()
                                    .size(11.5)
                                    .color(if *ok { p.success } else { p.error }),
                            );
                            if !out.is_empty() {
                                ui.label(
                                    RichText::new(out)
                                        .monospace()
                                        .size(11.2)
                                        .color(p.text_sec),
                                );
                            }
                        }
                    });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("$").monospace().color(p.brand_soft));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.terminal_input)
                            .hint_text("Type a command… (git status, bun test, cargo check)")
                            .desired_width(ui.available_width() - 60.0)
                            .frame(false),
                    );
                    if (resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                        || ui.small_button("Run").clicked()
                    {
                        let c = self.terminal_input.trim().to_string();
                        if !c.is_empty() && !self.terminal_running {
                            run_cmd = Some(c);
                            self.terminal_input.clear();
                        }
                    }
                });
            });
        if let Some(c) = run_cmd {
            self.terminal_running = true;
            self.bridge
                .run_terminal_cmd(self.workspace_dir.clone(), c);
        }
    }

    // ── File Tree with Indent Guides & Hover Highlight ──────────────────
    fn render_tree_nodes(
        &mut self,
        ui: &mut egui::Ui,
        nodes: &[FileNode],
        depth: usize,
        filter: &str,
        p: Palette,
        clicked_file: &mut Option<PathBuf>,
    ) {
        for node in nodes {
            if node.is_dir {
                let expanded = !filter.is_empty() || self.expanded_dirs.contains(&node.path);
                if filter.is_empty() || tree_matches(node, filter) {
                    let row = Frame::new()
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(Margin::symmetric(4, 2))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.add_space((depth as f32) * 12.0);
                                let (cr, _) =
                                    ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
                                paint_icon(
                                    ui.painter(),
                                    cr,
                                    if expanded {
                                        Icon::ChevronDown
                                    } else {
                                        Icon::ChevronRight
                                    },
                                    p.text_muted,
                                );
                                ui.label(
                                    RichText::new(&node.name).size(12.3).color(p.text_sec),
                                );
                            });
                        });
                    let resp = ui.interact(
                        row.response.rect,
                        ui.id().with(&node.path),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.painter()
                            .rect_filled(row.response.rect, 5.0, p.bg_hover.gamma_multiply(0.45));
                    }
                    if resp.clicked() {
                        if self.expanded_dirs.contains(&node.path) {
                            self.expanded_dirs.remove(&node.path);
                        } else {
                            self.expanded_dirs.insert(node.path.clone());
                        }
                    }
                    if expanded {
                        self.render_tree_nodes(
                            ui,
                            &node.children,
                            depth + 1,
                            filter,
                            p,
                            clicked_file,
                        );
                    }
                }
            } else if filter.is_empty() || node.name.to_ascii_lowercase().contains(filter) {
                let (badge_color, badge) = file_badge_color(&node.path);
                let is_open = matches!(&self.center_view, CenterView::File(fp) if fp == &node.path);
                let row = Frame::new()
                    .fill(if is_open {
                        p.brand.gamma_multiply(0.16)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(4, 2))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.add_space((depth as f32) * 12.0 + 13.0);
                            ui.label(
                                RichText::new(badge)
                                    .monospace()
                                    .size(9.5)
                                    .color(badge_color),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&node.name).size(12.2).color(if is_open {
                                        p.text
                                    } else {
                                        p.text_sec
                                    }),
                                )
                                .truncate(),
                            );
                        });
                    });
                let resp = ui.interact(
                    row.response.rect,
                    ui.id().with(&node.path),
                    Sense::click(),
                );
                if resp.hovered() && !is_open {
                    ui.painter()
                        .rect_filled(row.response.rect, 5.0, p.bg_hover.gamma_multiply(0.45));
                }
                if resp.clicked() {
                    *clicked_file = Some(node.path.clone());
                }
            }
        }
    }

    // ── Whisper-quiet Status Bar ────────────────────────────────────────
    fn render_bottom_bar(&mut self, ctx: &egui::Context, p: Palette) {
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .frame(
                Frame::new()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(12, 0)),
            )
            .show(ctx, |ui| {
                let tab = &self.tabs[self.active_tab];
                ui.horizontal_centered(|ui| {
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(
                        dr.center(),
                        3.0,
                        if tab.is_streaming { p.accent } else { p.success },
                    );
                    ui.label(RichText::new(&tab.status_note).size(10.8).color(p.text_muted));

                    if !self.git_changes.is_empty() {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!("{} modified", self.git_changes.len()))
                                .size(10.8)
                                .color(p.warning),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("ravel.vercel.app")
                                .size(10.5)
                                .color(p.text_muted),
                        );
                        if tab.tokens_in > 0 || tab.tokens_out > 0 {
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format!(
                                    "{:.1}k / {:.1}k tok",
                                    tab.tokens_in as f64 / 1000.0,
                                    tab.tokens_out as f64 / 1000.0
                                ))
                                .monospace()
                                .size(10.2)
                                .color(p.info),
                            );
                        }
                        if !tab.model.is_empty() {
                            ui.add_space(10.0);
                            ui.label(RichText::new(&tab.model).size(10.5).color(p.brand_soft));
                        }
                    });
                });
            });
    }

    // ── Floating Centered Composer Pill ─────────────────────────────────
    fn render_composer(&mut self, ctx: &egui::Context, p: Palette) {
        if self.center_view != CenterView::Chat {
            return;
        }
        let mut trigger_send: Option<String> = None;
        let mut trigger_stop: Option<usize> = None;

        egui::TopBottomPanel::bottom("composer")
            .frame(
                Frame::new()
                    .fill(p.bg_app)
                    .inner_margin(Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| {
                let col_w = ui.available_width().min(780.0);
                let pad_x = ((ui.available_width() - col_w) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(pad_x);
                    ui.allocate_ui(Vec2::new(col_w, 0.0), |ui| {
                        let tab = &mut self.tabs[self.active_tab];
                        Frame::new()
                            .fill(p.bg_input)
                            .stroke(Stroke::new(
                                1.2_f32,
                                if tab.is_streaming { p.brand } else { p.border },
                            ))
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::from(Vec2::new(14.0, 10.0)))
                            .show(ui, |ui| {
                                let enter_send = ui.input(|i| {
                                    !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(Key::Enter)
                                });
                                let up_hist = ui.input(|i| {
                                    i.modifiers.ctrl && i.key_pressed(Key::ArrowUp)
                                });
                                let down_hist = ui.input(|i| {
                                    i.modifiers.ctrl && i.key_pressed(Key::ArrowDown)
                                });
                                let te = egui::TextEdit::multiline(&mut tab.input)
                                    .hint_text("Ask Ravel to explain, edit, or refactor… (Ctrl+↑/↓ history)")
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .frame(false);
                                let resp = ui.add(te);
                                if resp.has_focus() && !self.prompt_history.is_empty() {
                                    if up_hist {
                                        let next_idx = match self.prompt_history_idx {
                                            None => self.prompt_history.len() - 1,
                                            Some(0) => 0,
                                            Some(i) => i - 1,
                                        };
                                        self.prompt_history_idx = Some(next_idx);
                                        tab.input = self.prompt_history[next_idx].clone();
                                    } else if down_hist {
                                        match self.prompt_history_idx {
                                            Some(i) if i + 1 < self.prompt_history.len() => {
                                                self.prompt_history_idx = Some(i + 1);
                                                tab.input = self.prompt_history[i + 1].clone();
                                            }
                                            Some(_) => {
                                                self.prompt_history_idx = None;
                                                tab.input.clear();
                                            }
                                            None => {}
                                        }
                                    }
                                }
                                if resp.has_focus() && enter_send && !tab.is_streaming {
                                    let clean = tab.input.trim_end_matches('\n').to_string();
                                    if !clean.trim().is_empty() {
                                        trigger_send = Some(clean);
                                    }
                                }

                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    for mode in AgentMode::all() {
                                        let active = tab.mode == *mode;
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(mode.label()).size(11.0).color(
                                                        if active {
                                                            p.brand_soft
                                                        } else {
                                                            p.text_muted
                                                        },
                                                    ),
                                                )
                                                .fill(if active {
                                                    p.brand.gamma_multiply(0.18)
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .stroke(Stroke::NONE),
                                            )
                                            .clicked()
                                        {
                                            tab.mode = *mode;
                                        }
                                    }

                                    ui.add_space(8.0);
                                    ui.add(
                                        egui::TextEdit::singleline(&mut tab.model)
                                            .hint_text("default model")
                                            .desired_width(150.0)
                                            .frame(false),
                                    );

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if tab.is_streaming {
                                            if icon_button(
                                                ui,
                                                Icon::Stop,
                                                30.0,
                                                true,
                                                p.error,
                                                Color32::WHITE,
                                                Color32::WHITE,
                                                p.error,
                                                Color32::WHITE,
                                                "Stop generation",
                                            )
                                            .clicked()
                                            {
                                                trigger_stop = Some(tab.id);
                                            }
                                        } else {
                                            let can_send = !tab.input.trim().is_empty();
                                            let (br, bresp) = ui.allocate_exact_size(
                                                Vec2::splat(30.0),
                                                Sense::click(),
                                            );
                                            ui.painter().rect_filled(
                                                br,
                                                8.0,
                                                if can_send { p.brand } else { p.bg_elevated },
                                            );
                                            paint_icon(
                                                ui.painter(),
                                                br,
                                                Icon::Send,
                                                if can_send {
                                                    Color32::WHITE
                                                } else {
                                                    p.text_muted
                                                },
                                            );
                                            if bresp
                                                .on_hover_text("Send (Enter)")
                                                .clicked()
                                                && can_send
                                            {
                                                trigger_send = Some(tab.input.clone());
                                            }
                                        }
                                    });
                                });
                            });
                    });
                });
            });

        if let Some(tid) = trigger_stop {
            self.bridge.stop_tab(tid);
        }
        if let Some(prompt) = trigger_send {
            self.send_prompt(prompt);
        }
    }

    // ── Center Editorial Workspace ──────────────────────────────────────
    fn render_center(&mut self, ctx: &egui::Context, p: Palette) {
        let mut quick_prompt: Option<String> = None;
        let mut open_diff_file: Option<String> = None;
        let mut open_graph = false;
        let mut open_file_req: Option<PathBuf> = None;
        let mut back_to_chat = false;

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.bg_app)
                    .inner_margin(Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| match self.center_view.clone() {
                CenterView::Welcome => {}
                CenterView::Graph => {
                    ui.horizontal(|ui| {
                        if ui.button("← Chat").clicked() {
                            back_to_chat = true;
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("Dependency Graph")
                                .strong()
                                .size(14.0)
                                .color(p.text),
                        );
                        ui.add_space(10.0);
                        Frame::new()
                            .fill(p.bg_input)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.repo_graph.filter)
                                        .hint_text("Filter nodes…")
                                        .desired_width(150.0)
                                        .frame(false),
                                );
                            });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Reset").clicked() {
                                self.repo_graph.pan = Vec2::ZERO;
                                self.repo_graph.zoom = 1.0;
                            }
                            if ui.button("Rescan").clicked() {
                                self.repo_graph = RepoGraph::build(&self.workspace_dir);
                            }
                            for (lbl, col) in [
                                ("PY", Color32::from_rgb(74, 222, 128)),
                                ("JS", Color32::from_rgb(250, 204, 21)),
                                ("RS", Color32::from_rgb(249, 115, 22)),
                                ("TS", Color32::from_rgb(56, 189, 248)),
                            ] {
                                ui.label(RichText::new(format!("● {lbl}")).size(10.0).color(col));
                            }
                        });
                    });
                    ui.add_space(8.0);
                    if let Some(fp) = self.repo_graph.render(
                        ui,
                        p.brand,
                        p.info,
                        p.bg_sidebar,
                        p.border,
                        p.text,
                        p.text_muted,
                    ) {
                        open_file_req = Some(fp);
                    }
                }
                CenterView::File(path) => {
                    let mut do_save = false;
                    ui.horizontal(|ui| {
                        if ui.button("← Chat").clicked() {
                            back_to_chat = true;
                        }
                        ui.add_space(6.0);
                        let dirty_mark = if self.edit_dirty { " ●" } else { "" };
                        ui.label(
                            RichText::new(format!("{}{}", path.to_string_lossy(), dirty_mark))
                                .monospace()
                                .size(12.2)
                                .color(p.text),
                        );
                        if let Some((ok, msg)) = &self.edit_feedback {
                            ui.label(
                                RichText::new(msg)
                                    .size(10.5)
                                    .color(if *ok { p.success } else { p.error }),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new("Ask Ravel")
                                        .fill(p.brand.gamma_multiply(0.24)),
                                )
                                .clicked()
                            {
                                quick_prompt = Some(format!(
                                    "Review `{}` and explain how it works.",
                                    path.display()
                                ));
                            }
                            if self.editing_file {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Save (Ctrl+S)").color(Color32::WHITE),
                                        )
                                        .fill(p.brand),
                                    )
                                    .clicked()
                                {
                                    do_save = true;
                                }
                                if ui.button("Preview").clicked() {
                                    self.editing_file = false;
                                }
                            } else if self.file_preview.is_some() && ui.button("Edit").clicked() {
                                self.editing_file = true;
                            }
                            if ui.button("Copy path").clicked() {
                                ctx.copy_text(path.to_string_lossy().to_string());
                            }
                            if let Some((_, _, lines)) = &self.file_preview {
                                ui.label(
                                    RichText::new(format!("{lines} lines"))
                                        .size(11.0)
                                        .color(p.text_muted),
                                );
                            }
                        });
                    });
                    ui.add_space(8.0);
                    if let Some(err) = &self.file_preview_err {
                        ui.label(RichText::new(err).color(p.warning));
                    } else if self.editing_file {
                        ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                            let te = egui::TextEdit::multiline(&mut self.edit_buffer)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(32);
                            if ui.add(te).changed() {
                                self.edit_dirty = true;
                                self.edit_feedback = None;
                            }
                        });
                    } else if let Some((_, content, _)) = &self.file_preview {
                        ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                            Frame::new()
                                .fill(p.bg_sidebar)
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    for (i, line) in content.lines().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("{:>4}", i + 1))
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(p.text_muted.gamma_multiply(0.65)),
                                            );
                                            ui.add_space(6.0);
                                            ui.label(highlight_line_job(line, p, 12.2));
                                        });
                                    }
                                });
                        });
                    }
                    if do_save {
                        self.save_current_file();
                    }
                }
                CenterView::Diff(_) => {
                    ui.horizontal(|ui| {
                        if ui.button("← Chat").clicked() {
                            back_to_chat = true;
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("Diff  ·  {}", self.diff_label))
                                .strong()
                                .size(13.0)
                                .color(p.text),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .button(if self.split_diff {
                                    "Unified view"
                                } else {
                                    "Split view"
                                })
                                .clicked()
                            {
                                self.split_diff = !self.split_diff;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        Frame::new()
                            .fill(p.bg_sidebar)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                if self.split_diff {
                                    let rows = parse_split_diff(&self.diff_preview);
                                    let half = (ui.available_width() * 0.5 - 8.0).max(160.0);
                                    for row in rows {
                                        if row.kind == DiffRowKind::Header {
                                            ui.label(
                                                RichText::new(row.left.unwrap_or_default())
                                                    .monospace()
                                                    .size(11.2)
                                                    .color(p.info),
                                            );
                                        } else {
                                            ui.horizontal(|ui| {
                                                let (lbg, lfg) =
                                                    if row.kind == DiffRowKind::Removed {
                                                        (p.diff_del_bg, p.error)
                                                    } else {
                                                        (Color32::TRANSPARENT, p.text_sec)
                                                    };
                                                Frame::new().fill(lbg).show(ui, |ui| {
                                                    ui.set_width(half);
                                                    ui.label(
                                                        RichText::new(row.left.unwrap_or_default())
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(lfg),
                                                    );
                                                });
                                                let (rbg, rfg) =
                                                    if row.kind == DiffRowKind::Added {
                                                        (p.diff_add_bg, p.success)
                                                    } else {
                                                        (Color32::TRANSPARENT, p.text_sec)
                                                    };
                                                Frame::new().fill(rbg).show(ui, |ui| {
                                                    ui.set_width(half);
                                                    ui.label(
                                                        RichText::new(row.right.unwrap_or_default())
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(rfg),
                                                    );
                                                });
                                            });
                                        }
                                    }
                                } else {
                                    for line in self.diff_preview.lines() {
                                        let (bg, fg) = if line.starts_with('+')
                                            && !line.starts_with("+++")
                                        {
                                            (p.diff_add_bg, p.success)
                                        } else if line.starts_with('-') && !line.starts_with("---")
                                        {
                                            (p.diff_del_bg, p.error)
                                        } else if line.starts_with("@@") {
                                            (Color32::TRANSPARENT, p.info)
                                        } else {
                                            (Color32::TRANSPARENT, p.text_sec)
                                        };
                                        Frame::new()
                                            .fill(bg)
                                            .inner_margin(Margin::symmetric(8, 1))
                                            .show(ui, |ui| {
                                                ui.set_min_width(ui.available_width());
                                                ui.label(
                                                    RichText::new(line)
                                                        .monospace()
                                                        .size(11.8)
                                                        .color(fg),
                                                );
                                            });
                                    }
                                }
                            });
                    });
                }
                CenterView::Chat => {
                    let tab = &mut self.tabs[self.active_tab];
                    let col_w = ui.available_width().min(780.0);
                    let pad_x = ((ui.available_width() - col_w) * 0.5).max(0.0);

                    if tab.messages.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space((ui.available_height() * 0.2).max(28.0));

                            // Gently floating Nano Banana origami Ravel mascot
                            let t = ctx.input(|i| i.time) as f32;
                            let bob = (t * 1.8).sin() * 4.0;
                            let (lr, _) = ui.allocate_exact_size(Vec2::splat(78.0), Sense::hover());
                            let draw_rect = lr.translate(Vec2::new(0.0, bob));
                            if let Some(tex) = &self.assets.mascot {
                                ui.painter().image(
                                    tex.id(),
                                    draw_rect,
                                    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            } else {
                                paint_brand_mark(ui.painter(), draw_rect, p.brand, p.accent);
                            }
                            ctx.request_repaint_after(std::time::Duration::from_millis(33));

                            ui.add_space(16.0);
                            ui.label(
                                RichText::new("What are we building?")
                                    .strong()
                                    .size(28.0)
                                    .color(p.text),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Graph-aware coding agent · Pure Rust · Instant & light")
                                    .size(13.5)
                                    .color(p.text_muted),
                            );
                            ui.add_space(28.0);

                            // Clean borderless tonal 2x2 starter cards
                            let cards = [
                                (
                                    Icon::Graph,
                                    "Explore Repo Graph",
                                    "Visualize imports, hubs & callers",
                                    true,
                                    "",
                                ),
                                (
                                    Icon::Sparkle,
                                    "Summarize Architecture",
                                    "Map out folders & runtime flow",
                                    false,
                                    "Give me a concise architecture overview of this repository.",
                                ),
                                (
                                    Icon::Diff,
                                    "Audit Code & Risks",
                                    "Spot bugs, edge cases & security gaps",
                                    false,
                                    "Review the key modules for bugs, edge cases, or security risks.",
                                ),
                                (
                                    Icon::Files,
                                    "Plan a Feature",
                                    "Design clean edits step-by-step",
                                    false,
                                    "Help me plan the cleanest way to add a new feature here.",
                                ),
                            ];

                            let grid_w = 500.0_f32.min(ui.available_width() - 20.0);
                            let card_w = (grid_w - 14.0) * 0.5;
                            ui.allocate_ui(Vec2::new(grid_w, 160.0), |ui| {
                                egui::Grid::new("hero_cards")
                                    .spacing(Vec2::new(14.0, 14.0))
                                    .show(ui, |ui| {
                                        for (i, (ic, title, sub, is_graph, prompt)) in
                                            cards.into_iter().enumerate()
                                        {
                                            let card = Frame::new()
                                                .fill(p.bg_panel)
                                                .stroke(Stroke::new(1.0_f32, p.border_soft))
                                                .corner_radius(CornerRadius::same(11))
                                                .inner_margin(Margin::same(14))
                                                .show(ui, |ui| {
                                                    ui.set_width(card_w - 28.0);
                                                    ui.horizontal(|ui| {
                                                        let (ir, _) = ui.allocate_exact_size(
                                                            Vec2::splat(16.0),
                                                            Sense::hover(),
                                                        );
                                                        paint_icon(
                                                            ui.painter(),
                                                            ir,
                                                            ic,
                                                            p.brand_soft,
                                                        );
                                                        ui.label(
                                                            RichText::new(title)
                                                                .strong()
                                                                .size(13.0)
                                                                .color(p.text),
                                                        );
                                                    });
                                                    ui.add_space(3.0);
                                                    ui.label(
                                                        RichText::new(sub)
                                                            .size(11.5)
                                                            .color(p.text_muted),
                                                    );
                                                });
                                            let resp = ui.interact(
                                                card.response.rect,
                                                ui.id().with(title),
                                                Sense::click(),
                                            );
                                            if resp.hovered() {
                                                ui.painter().rect_stroke(
                                                    card.response.rect,
                                                    11.0,
                                                    Stroke::new(1.0_f32, p.brand),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }
                                            if resp.clicked() {
                                                if is_graph {
                                                    open_graph = true;
                                                } else {
                                                    quick_prompt = Some(prompt.to_string());
                                                }
                                            }
                                            if i == 1 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            });
                        });
                    } else {
                        ScrollArea::vertical()
                            .stick_to_bottom(true)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_space(pad_x);
                                    ui.allocate_ui(Vec2::new(col_w, 0.0), |ui| {
                                        for (mi, msg) in tab.messages.iter_mut().enumerate() {
                                            match msg.role {
                                                Role::User => {
                                                    // Sleek subtle right-tinted user prompt
                                                    Frame::new()
                                                        .fill(p.bg_user)
                                                        .corner_radius(CornerRadius::same(12))
                                                        .inner_margin(Margin::from(Vec2::new(
                                                            16.0, 12.0,
                                                        )))
                                                        .show(ui, |ui| {
                                                            ui.set_min_width(ui.available_width());
                                                            ui.label(
                                                                RichText::new(&msg.content)
                                                                    .size(13.8)
                                                                    .color(p.text),
                                                            );
                                                        });
                                                }
                                                Role::Assistant => {
                                                    // Clean borderless editorial stream
                                                    ui.add_space(4.0);
                                                    ui.horizontal(|ui| {
                                                        let (lr, _) = ui.allocate_exact_size(
                                                            Vec2::splat(16.0),
                                                            Sense::hover(),
                                                        );
                                                        paint_brand_mark(
                                                            ui.painter(),
                                                            lr,
                                                            p.brand,
                                                            p.accent,
                                                        );
                                                        ui.label(
                                                            RichText::new("Ravel")
                                                                .strong()
                                                                .size(12.2)
                                                                .color(p.text),
                                                        );
                                                        if let Some(ms) = msg.duration_ms {
                                                            ui.label(
                                                                RichText::new(format!(
                                                                    "{:.1}s",
                                                                    ms as f64 / 1000.0
                                                                ))
                                                                .size(10.8)
                                                                .color(p.text_muted),
                                                            );
                                                        }
                                                        if !msg.content.is_empty() {
                                                            ui.with_layout(
                                                                Layout::right_to_left(Align::Center),
                                                                |ui| {
                                                                    if ui
                                                                        .small_button(
                                                                            RichText::new("Copy")
                                                                                .size(10.2)
                                                                                .color(p.text_muted),
                                                                        )
                                                                        .clicked()
                                                                    {
                                                                        ctx.copy_text(
                                                                            msg.content.clone(),
                                                                        );
                                                                    }
                                                                },
                                                            );
                                                        }
                                                    });
                                                    ui.add_space(6.0);

                                                    if !msg.reasoning.trim().is_empty() {
                                                        let lbl = if msg.show_reasoning {
                                                            "Hide reasoning"
                                                        } else {
                                                            "Show reasoning"
                                                        };
                                                        if ui
                                                            .small_button(
                                                                RichText::new(lbl)
                                                                    .color(p.text_muted),
                                                            )
                                                            .clicked()
                                                        {
                                                            msg.show_reasoning =
                                                                !msg.show_reasoning;
                                                        }
                                                        if msg.show_reasoning {
                                                            Frame::new()
                                                                .fill(p.bg_sidebar)
                                                                .corner_radius(CornerRadius::same(8))
                                                                .inner_margin(Margin::same(10))
                                                                .show(ui, |ui| {
                                                                    ui.label(
                                                                        RichText::new(
                                                                            &msg.reasoning,
                                                                        )
                                                                        .italics()
                                                                        .size(12.0)
                                                                        .color(p.text_sec),
                                                                    );
                                                                });
                                                        }
                                                    }

                                                    for tc in &msg.tool_calls {
                                                        Frame::new()
                                                            .fill(p.bg_panel)
                                                            .corner_radius(CornerRadius::same(7))
                                                            .inner_margin(Margin::symmetric(10, 5))
                                                            .show(ui, |ui| {
                                                                ui.horizontal(|ui| {
                                                                    let (dr, _) =
                                                                        ui.allocate_exact_size(
                                                                            Vec2::splat(8.0),
                                                                            Sense::hover(),
                                                                        );
                                                                    ui.painter().circle_filled(
                                                                        dr.center(),
                                                                        2.8,
                                                                        if tc.done {
                                                                            p.success
                                                                        } else {
                                                                            p.warning
                                                                        },
                                                                    );
                                                                    ui.label(
                                                                        RichText::new(&tc.tool)
                                                                            .monospace()
                                                                            .size(11.5)
                                                                            .color(p.brand_soft),
                                                                    );
                                                                    ui.label(
                                                                        RichText::new(&tc.summary)
                                                                            .monospace()
                                                                            .size(10.8)
                                                                            .color(p.text_muted),
                                                                    );
                                                                });
                                                            });
                                                        ui.add_space(3.0);
                                                    }

                                                    if !msg.content.is_empty() {
                                                        ui.add_space(2.0);
                                                        render_markdown(ui, &msg.content, p, mi);
                                                    } else if tab.is_streaming {
                                                        ui.label(
                                                            RichText::new("Thinking…")
                                                                .italics()
                                                                .size(13.0)
                                                                .color(p.text_muted),
                                                        );
                                                    }

                                                    if !msg.files_edited.is_empty() {
                                                        ui.add_space(8.0);
                                                        ui.horizontal_wrapped(|ui| {
                                                            for f in &msg.files_edited {
                                                                if ui
                                                                    .button(
                                                                        RichText::new(f)
                                                                            .monospace()
                                                                            .size(11.0)
                                                                            .color(p.success),
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    open_diff_file =
                                                                        Some(f.clone());
                                                                }
                                                            }
                                                        });
                                                    }
                                                }
                                                Role::System => {
                                                    ui.label(
                                                        RichText::new(&msg.content)
                                                            .size(11.8)
                                                            .color(p.text_muted),
                                                    );
                                                }
                                                Role::Error => {
                                                    Frame::new()
                                                        .fill(p.diff_del_bg)
                                                        .corner_radius(CornerRadius::same(9))
                                                        .inner_margin(Margin::same(12))
                                                        .show(ui, |ui| {
                                                            ui.set_min_width(ui.available_width());
                                                            ui.label(
                                                                RichText::new(&msg.content)
                                                                    .size(12.2)
                                                                    .color(p.error),
                                                            );
                                                        });
                                                }
                                            }
                                            ui.add_space(16.0);
                                        }
                                    });
                                });
                            });
                    }
                }
            });

        if back_to_chat {
            self.center_view = CenterView::Chat;
        }
        if open_graph {
            self.center_view = CenterView::Graph;
        }
        if let Some(fp) = open_file_req {
            self.open_file(fp);
        }
        if let Some(p_str) = quick_prompt {
            self.send_prompt(p_str);
        }
        if let Some(f) = open_diff_file {
            self.open_diff(Some(f));
        }
    }

    // ── Sleek Command Palette Modal ─────────────────────────────────────
    fn render_command_palette(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.command_palette_open {
            return;
        }
        let mut chosen: Option<&'static str> = None;
        let mut chosen_file: Option<PathBuf> = None;

        egui::Window::new("Command Palette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .default_width(500.0)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 96.0))
            .frame(
                Frame::new()
                    .fill(p.bg_panel)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.palette_query)
                        .hint_text("Type a command or file name…")
                        .desired_width(f32::INFINITY)
                        .frame(false),
                );
                te.request_focus();
                ui.add_space(8.0);
                ui.painter().line_segment(
                    [
                        egui::pos2(ui.max_rect().left(), ui.cursor().top()),
                        egui::pos2(ui.max_rect().right(), ui.cursor().top()),
                    ],
                    Stroke::new(1.0_f32, p.border_soft),
                );
                ui.add_space(6.0);

                let q = self.palette_query.trim().to_ascii_lowercase();
                let actions = [
                    ("new_tab", "New Chat Tab", "Ctrl+T"),
                    ("graph", "Open Dependency Graph", "Graph"),
                    ("diff", "View Workspace Diff", "Git"),
                    ("terminal", "Toggle Terminal", "Ctrl+J"),
                    ("sidebar", "Toggle Left Sidebar", "Ctrl+B"),
                    ("inspector", "Toggle Right Inspector", "Panel"),
                    ("theme", "Switch Color Theme", self.theme_kind.label()),
                    ("folder", "Open Workspace Folder…", "Open"),
                    ("settings", "Settings & API Keys", "Keys"),
                ];

                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for (id, label, hint) in actions {
                        if !q.is_empty() && !label.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        let row = ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(13.0).color(p.text));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(hint)
                                        .monospace()
                                        .size(10.5)
                                        .color(p.text_muted),
                                );
                            });
                        });
                        let resp = ui.interact(row.response.rect, ui.id().with(id), Sense::click());
                        if resp.hovered() {
                            ui.painter()
                                .rect_filled(row.response.rect.expand2(Vec2::new(6.0, 3.0)), 6.0, p.bg_hover);
                        }
                        if resp.clicked() {
                            chosen = Some(id);
                        }
                        ui.add_space(4.0);
                    }
                    if !q.is_empty() {
                        ui.add_space(4.0);
                        for node in self.repo_graph.nodes.iter().take(40) {
                            if node.rel.to_ascii_lowercase().contains(&q) {
                                if ui
                                    .button(
                                        RichText::new(&node.rel)
                                            .monospace()
                                            .size(11.0)
                                            .color(p.brand_soft),
                                    )
                                    .clicked()
                                {
                                    chosen_file = Some(node.path.clone());
                                }
                            }
                        }
                    }
                });
            });

        if let Some(id) = chosen {
            self.command_palette_open = false;
            match id {
                "new_tab" => self.new_tab(),
                "graph" => self.center_view = CenterView::Graph,
                "diff" => self.open_diff(None),
                "terminal" => self.terminal_open = !self.terminal_open,
                "sidebar" => self.sidebar_open = !self.sidebar_open,
                "inspector" => self.right_panel_open = !self.right_panel_open,
                "theme" => {
                    self.theme_kind = self.theme_kind.next();
                    Palette::for_kind(self.theme_kind).apply(ctx);
                }
                "folder" => self.open_folder_dialog(),
                "settings" => {
                    self.show_settings = true;
                    self.bridge.load_providers_async(self.engine_dir.clone());
                }
                _ => {}
            }
        }
        if let Some(fp) = chosen_file {
            self.command_palette_open = false;
            self.open_file(fp);
        }
    }

    // ── Airy 2-Column Welcome Launcher (Mist Light Editorial) ───────────
    fn render_welcome(&mut self, ctx: &egui::Context, p: Palette) {
        let mut do_open_folder = false;
        let mut do_enter_workspace = false;
        let mut do_open_recent: Option<PathBuf> = None;
        let mut do_open_graph = false;
        let mut do_open_settings = false;
        let mut do_cycle_theme = false;
        let mut persist_flags = false;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg_app).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let split_x = full.left() + full.width() * 0.42;
                let t = ctx.input(|i| i.time) as f32;

                // Left artistic column: Nano Banana hero art + gentle live breathing overlay
                if self.show_ambient_art {
                    let left_rect =
                        Rect::from_min_max(full.min, egui::pos2(split_x + 28.0, full.bottom()));
                    if let Some(tex) = &self.assets.hero {
                        // Fit hero image covering bottom-anchored left canvas seamlessly
                        let tint = if self.theme_kind == ThemeKind::Mist {
                            Color32::WHITE
                        } else {
                            Color32::from_rgba_unmultiplied(200, 210, 230, 52)
                        };
                        ui.painter().image(
                            tex.id(),
                            left_rect,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            tint,
                        );
                        // Gentle live floating rose/slate orbs echoing the illustration
                        let pulse = 0.65 + 0.35 * (t * 1.4).sin();
                        for (fx, fy, spd, rad, is_rose) in [
                            (0.49_f32, 0.36_f32, 1.1_f32, 4.5_f32, true),
                            (0.35, 0.48, 0.8, 3.5, false),
                            (0.64, 0.42, 1.3, 4.0, false),
                            (0.57, 0.56, 0.9, 3.5, true),
                        ] {
                            let ox = left_rect.left() + fx * left_rect.width() + (t * spd).cos() * 5.0;
                            let oy = left_rect.top() + fy * left_rect.height() + (t * spd * 1.1).sin() * 7.0;
                            let c = if is_rose { p.accent } else { p.brand };
                            ui.painter().circle_filled(
                                egui::pos2(ox, oy),
                                rad * 2.4,
                                c.gamma_multiply(0.14 * pulse),
                            );
                            ui.painter().circle_filled(
                                egui::pos2(ox, oy),
                                rad,
                                c.gamma_multiply(0.65 * pulse),
                            );
                        }
                        ctx.request_repaint_after(std::time::Duration::from_millis(33));
                    } else {
                        paint_woven_constellation(ui.painter(), left_rect, p.brand, p.accent);
                    }
                }

                // Left brand identity pinned top-left (with floating origami bird mascot)
                let brand_pos = full.min + Vec2::new(40.0, 38.0);
                let bob = if self.show_ambient_art {
                    (t * 1.5).sin() * 2.5
                } else {
                    0.0
                };
                let logo_rect = Rect::from_min_size(brand_pos + Vec2::new(0.0, bob), Vec2::splat(58.0));
                if let Some(tex) = &self.assets.mascot {
                    ui.painter().image(
                        tex.id(),
                        logo_rect,
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    paint_brand_mark(ui.painter(), logo_rect, p.brand, p.accent);
                }
                ui.painter().text(
                    brand_pos + Vec2::new(68.0, 29.0),
                    egui::Align2::LEFT_CENTER,
                    "Ravel",
                    egui::FontId::proportional(29.0),
                    p.text,
                );
                let tag_pos = brand_pos + Vec2::new(4.0, 74.0);
                let tag_galley = ui.painter().layout_no_wrap(
                    "Code in Graph".to_string(),
                    egui::FontId::proportional(14.5),
                    p.text_sec,
                );
                let tag_w = tag_galley.size().x;
                ui.painter().galley(tag_pos, tag_galley, p.text_sec);
                ui.painter().line_segment(
                    [
                        tag_pos + Vec2::new(0.0, 22.0),
                        tag_pos + Vec2::new(tag_w, 22.0),
                    ],
                    Stroke::new(3.0_f32, p.brand.gamma_multiply(0.32)),
                );

                // Quiet version label bottom-left
                ui.painter().text(
                    egui::pos2(full.left() + 44.0, full.bottom() - 32.0),
                    egui::Align2::LEFT_BOTTOM,
                    "v1.0.0  ·  Pure Rust",
                    egui::FontId::proportional(11.5),
                    p.text_muted,
                );

                // Subtle theme toggle top-right corner
                let theme_btn_rect = Rect::from_min_size(
                    egui::pos2(full.right() - 48.0, full.top() + 18.0),
                    Vec2::splat(30.0),
                );
                let tresp = ui.interact(theme_btn_rect, ui.id().with("wl_theme"), Sense::click());
                if tresp.hovered() {
                    ui.painter().rect_filled(theme_btn_rect, 8.0, p.bg_hover);
                }
                paint_icon(ui.painter(), theme_btn_rect, Icon::Theme, p.text_muted);
                if tresp
                    .on_hover_text(format!("Switch theme ({})", self.theme_kind.label()))
                    .clicked()
                {
                    do_cycle_theme = true;
                }

                // Right elevated pure-white floating card
                let card_rect = Rect::from_min_max(
                    egui::pos2(split_x, full.top() + 34.0),
                    egui::pos2(full.right() - 34.0, full.bottom() - 34.0),
                );
                let shadow = p.card_shadow();
                let shadow_rect = Rect::from_min_size(
                    card_rect.min + Vec2::new(shadow.offset[0] as f32, shadow.offset[1] as f32),
                    card_rect.size(),
                );
                ui.painter()
                    .rect_filled(shadow_rect.expand(4.0), 20.0, shadow.color);
                ui.painter().rect_filled(card_rect, 18.0, p.bg_panel);
                ui.painter().rect_stroke(
                    card_rect,
                    18.0,
                    Stroke::new(1.0_f32, p.border_soft),
                    egui::StrokeKind::Inside,
                );

                let inner = card_rect.shrink2(Vec2::new(34.0, 30.0));
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.label(
                        RichText::new("Start working")
                            .strong()
                            .size(22.0)
                            .color(p.text),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "Pick up a session where you left off, or start a new one in a folder.",
                        )
                        .size(13.0)
                        .color(p.text_muted),
                    );

                    ui.add_space(24.0);
                    ui.label(
                        RichText::new("Start a new session")
                            .strong()
                            .size(13.5)
                            .color(p.text),
                    );
                    ui.add_space(1.0);
                    ui.label(
                        RichText::new("Open a project folder to map files, imports, and code.")
                            .size(12.2)
                            .color(p.text_muted),
                    );

                    ui.add_space(14.0);

                    // Primary full-width calm steel-slate button
                    let (btn_rect, btn_resp) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
                    let btn_fill = if btn_resp.hovered() {
                        p.brand_soft
                    } else {
                        p.brand
                    };
                    ui.painter().rect_filled(btn_rect, 9.0, btn_fill);
                    let content_center = btn_rect.center();
                    let icon_rect = Rect::from_center_size(
                        content_center + Vec2::new(-44.0, 0.0),
                        Vec2::splat(16.0),
                    );
                    paint_icon(ui.painter(), icon_rect, Icon::Folder, Color32::WHITE);
                    ui.painter().text(
                        content_center + Vec2::new(8.0, 0.0),
                        egui::Align2::CENTER_CENTER,
                        "Add folder…",
                        egui::FontId::proportional(13.5),
                        Color32::WHITE,
                    );
                    if btn_resp.clicked() {
                        do_open_folder = true;
                    }

                    ui.add_space(20.0);

                    // Clean option rows
                    let ws_name = self
                        .workspace_dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("workspace")
                        .to_string();
                    let ws_path = self.workspace_dir.to_string_lossy().to_string();

                    for (id, icon_k, title, sub, badge, action_kind) in [
                        (
                            "row_ws",
                            Icon::Folder,
                            ws_name.as_str(),
                            ws_path.as_str(),
                            Some("Current"),
                            0u8,
                        ),
                        (
                            "row_graph",
                            Icon::Graph,
                            "Explore Dependency Graph",
                            "Visualize file imports, hubs & callers",
                            None,
                            1u8,
                        ),
                        (
                            "row_keys",
                            Icon::Key,
                            "Configure AI Providers",
                            "Add API keys securely via OS keychain",
                            None,
                            2u8,
                        ),
                        (
                            "row_remote",
                            Icon::Monitor,
                            "Work on another computer",
                            "Connect via Ravel Hearth bridge",
                            Some("Hearth"),
                            3u8,
                        ),
                    ] {
                        let (rrect, rresp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 54.0),
                            Sense::click(),
                        );
                        if rresp.hovered() {
                            ui.painter().rect_filled(rrect, 10.0, p.bg_elevated);
                        }
                        let ic_bg = Rect::from_min_size(
                            rrect.min + Vec2::new(6.0, 10.0),
                            Vec2::splat(34.0),
                        );
                        ui.painter().rect_filled(ic_bg, 8.0, p.bg_hover);
                        paint_icon(ui.painter(), ic_bg, icon_k, p.text_sec);

                        let tx = rrect.left() + 52.0;
                        let title_gal = ui.painter().layout_no_wrap(
                            title.to_string(),
                            egui::FontId::proportional(13.2),
                            p.text,
                        );
                        let tw = title_gal.size().x;
                        ui.painter().galley(
                            egui::pos2(tx, rrect.top() + 10.0),
                            title_gal,
                            p.text,
                        );

                        if let Some(b) = badge {
                            let bgal = ui.painter().layout_no_wrap(
                                b.to_string(),
                                egui::FontId::proportional(10.0),
                                p.text_sec,
                            );
                            let brect = Rect::from_min_size(
                                egui::pos2(tx + tw + 10.0, rrect.top() + 10.0),
                                bgal.size() + Vec2::new(12.0, 4.0),
                            );
                            ui.painter().rect_filled(brect, 6.0, p.bg_hover);
                            ui.painter().galley(
                                brect.min + Vec2::new(6.0, 2.0),
                                bgal,
                                p.text_sec,
                            );
                        }

                        ui.painter().text(
                            egui::pos2(tx, rrect.top() + 30.0),
                            egui::Align2::LEFT_TOP,
                            sub,
                            egui::FontId::proportional(11.5),
                            p.text_muted,
                        );

                        let chev_rect = Rect::from_center_size(
                            egui::pos2(rrect.right() - 16.0, rrect.center().y),
                            Vec2::splat(16.0),
                        );
                        paint_icon(ui.painter(), chev_rect, Icon::ChevronRight, p.text_muted);

                        let _ = id;
                        if rresp.clicked() {
                            match action_kind {
                                0 => do_enter_workspace = true,
                                1 => do_open_graph = true,
                                2 => do_open_settings = true,
                                _ => {
                                    do_enter_workspace = true;
                                }
                            }
                        }
                        ui.add_space(4.0);
                    }

                    // Real Recent Folders section
                    let recent_list: Vec<PathBuf> = self
                        .state
                        .recent_folders
                        .iter()
                        .take(3)
                        .map(PathBuf::from)
                        .filter(|rp| rp.exists() && rp != &self.workspace_dir)
                        .collect();
                    if !recent_list.is_empty() {
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new("RECENT FOLDERS")
                                .strong()
                                .size(9.8)
                                .color(p.text_muted),
                        );
                        ui.add_space(4.0);
                        for rp in recent_list {
                            let name = rp
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("folder")
                                .to_string();
                            let path_str = rp.to_string_lossy().to_string();
                            let (rrect, rresp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 44.0),
                                Sense::click(),
                            );
                            if rresp.hovered() {
                                ui.painter().rect_filled(rrect, 9.0, p.bg_elevated);
                            }
                            ui.painter().text(
                                egui::pos2(rrect.left() + 10.0, rrect.top() + 8.0),
                                egui::Align2::LEFT_TOP,
                                name,
                                egui::FontId::proportional(12.5),
                                p.text,
                            );
                            ui.painter().text(
                                egui::pos2(rrect.left() + 10.0, rrect.top() + 25.0),
                                egui::Align2::LEFT_TOP,
                                path_str,
                                egui::FontId::proportional(10.5),
                                p.text_muted,
                            );
                            if rresp.clicked() {
                                do_open_recent = Some(rp);
                            }
                        }
                    }

                    // Bottom-anchored calm checkboxes
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .checkbox(
                                    &mut self.restore_last_folder,
                                    RichText::new("Restore last folder")
                                        .size(12.0)
                                        .color(p.text_sec),
                                )
                                .changed()
                            {
                                persist_flags = true;
                            }
                            ui.add_space(16.0);
                            if ui
                                .checkbox(
                                    &mut self.show_ambient_art,
                                    RichText::new("Show graph artwork")
                                        .size(12.0)
                                        .color(p.text_sec),
                                )
                                .changed()
                            {
                                persist_flags = true;
                            }
                        });
                    });
                });
            });

        if do_open_folder {
            self.open_folder_dialog();
        }
        if let Some(rp) = do_open_recent {
            self.switch_workspace(rp);
        }
        if do_enter_workspace {
            self.center_view = CenterView::Chat;
        }
        if do_open_graph {
            self.center_view = CenterView::Graph;
        }
        if do_open_settings {
            self.show_settings = true;
            self.bridge.load_providers_async(self.engine_dir.clone());
        }
        if do_cycle_theme {
            self.theme_kind = self.theme_kind.next();
            Palette::for_kind(self.theme_kind).apply(ctx);
            persist_flags = true;
        }
        if persist_flags {
            self.persist();
        }
    }

    // ── Settings Modal ──────────────────────────────────────────────────
    fn render_settings_modal(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.show_settings {
            return;
        }
        let mut open = self.show_settings;
        egui::Window::new("Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(450.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new("Engine Directory").strong().color(p.text));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.engine_input).desired_width(320.0),
                    );
                    if ui.button("Apply").clicked() {
                        let candidate = PathBuf::from(self.engine_input.trim());
                        if candidate.join("apps").join("cli").join("src").join("boot.tsx").exists()
                            || candidate.join("src").join("boot.tsx").exists()
                        {
                            self.engine_dir = candidate;
                            self.bridge.load_providers_async(self.engine_dir.clone());
                            self.key_status = Some((true, "Engine updated".into()));
                        } else {
                            self.key_status =
                                Some((false, "src/boot.tsx not found in that folder".into()));
                        }
                    }
                });

                ui.add_space(12.0);
                ui.label(RichText::new("Provider API Key").strong().color(p.text));
                ui.label(
                    RichText::new("Saved securely in OS keychain / Windows DPAPI store.")
                        .size(11.5)
                        .color(p.text_muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Provider");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.key_provider).desired_width(150.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("API Key ");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.key_value)
                            .password(true)
                            .desired_width(260.0),
                    );
                });
                ui.add_space(6.0);
                if ui
                    .add(egui::Button::new("Save API Key").fill(p.brand))
                    .clicked()
                {
                    if self.key_provider.trim().is_empty() || self.key_value.trim().is_empty() {
                        self.key_status = Some((false, "Provider and API key required".into()));
                    } else {
                        match save_provider_key(
                            &self.engine_dir,
                            &self.key_provider,
                            &self.key_value,
                        ) {
                            Ok(msg) => {
                                self.key_status = Some((true, msg));
                                self.key_value.clear();
                                self.bridge.load_providers_async(self.engine_dir.clone());
                            }
                            Err(err) => self.key_status = Some((false, err)),
                        }
                    }
                }
                if let Some((ok, msg)) = &self.key_status {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(msg)
                            .size(12.0)
                            .color(if *ok { p.success } else { p.error }),
                    );
                }

                ui.add_space(12.0);
                ui.label(RichText::new("Profile & Default Model").strong().color(p.text));
                ui.add_space(4.0);
                let mut profile_changed = false;
                ui.horizontal(|ui| {
                    for (name, desc, mode) in [
                        ("Default", "Balanced mode", AgentMode::Default),
                        ("Fast", "Auto mode for speed", AgentMode::Auto),
                        ("Deep", "Architect mode for planning", AgentMode::Architect),
                    ] {
                        let active = self.profile_name == name;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(name)
                                        .size(11.5)
                                        .color(if active { Color32::WHITE } else { p.text }),
                                )
                                .fill(if active { p.brand } else { p.bg_elevated }),
                            )
                            .on_hover_text(desc)
                            .clicked()
                        {
                            self.profile_name = name.into();
                            self.tabs[self.active_tab].mode = mode;
                            profile_changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Default model");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.default_model_input)
                                .hint_text("provider/model (optional)")
                                .desired_width(220.0),
                        )
                        .changed()
                    {
                        self.tabs[self.active_tab].model =
                            self.default_model_input.trim().to_string();
                        profile_changed = true;
                    }
                });
                if profile_changed {
                    self.persist();
                }

                ui.add_space(12.0);
                ui.label(RichText::new("Installed Addons").strong().color(p.text));
                if self.addons_info.is_empty() {
                    ui.label(
                        RichText::new("Checking addons…")
                            .size(11.0)
                            .color(p.text_muted),
                    );
                } else {
                    Frame::new()
                        .fill(p.bg_input)
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                RichText::new(&self.addons_info)
                                    .monospace()
                                    .size(10.5)
                                    .color(p.text_sec),
                            );
                        });
                }

                ui.add_space(12.0);
                ui.label(
                    RichText::new("Ravel Desktop · Pure Rust eframe/egui · Zero WebView")
                        .size(10.8)
                        .color(p.text_muted),
                );
            });
        self.show_settings = open;
    }
}

impl eframe::App for RavelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        self.poll_agent_events(ctx);
        let p = Palette::for_kind(self.theme_kind);
        if self.center_view == CenterView::Welcome {
            self.render_welcome(ctx, p);
            self.render_command_palette(ctx, p);
            self.render_settings_modal(ctx, p);
            return;
        }
        self.render_activity_rail(ctx, p);
        self.render_top_bar(ctx, p);
        self.render_bottom_bar(ctx, p);
        self.render_terminal_drawer(ctx, p);
        self.render_sidebar(ctx, p);
        self.render_right_inspector(ctx, p);
        self.render_composer(ctx, p);
        self.render_center(ctx, p);
        self.render_command_palette(ctx, p);
        self.render_settings_modal(ctx, p);
    }
}

fn tree_matches(node: &FileNode, filter: &str) -> bool {
    if node.name.to_ascii_lowercase().contains(filter) {
        return true;
    }
    node.children.iter().any(|c| tree_matches(c, filter))
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn detect_engine_dir(start: &PathBuf) -> PathBuf {
    let mut cur = start.clone();
    for _ in 0..4 {
        if cur.join("apps").join("cli").join("src").join("boot.tsx").exists()
            || cur.join("src").join("boot.tsx").exists()
        {
            return cur;
        }
        if let Some(parent) = cur.parent() {
            cur = parent.to_path_buf();
        } else {
            break;
        }
    }
    start.clone()
}
