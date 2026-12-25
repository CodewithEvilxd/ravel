use crate::models::{default_ignored_dirs, file_badge_color};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_NODES: usize = 70;
const MAX_DEPTH: usize = 5;

#[derive(Clone, Debug)]
pub struct GraphNode {
    pub path: PathBuf,
    pub rel: String,
    pub name: String,
    pub pos: Pos2,
    pub in_deg: usize,
    pub out_deg: usize,
    pub color: Color32,
}

#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub from: usize,
    pub to: usize,
}

#[derive(Default)]
pub struct RepoGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub selected: Option<usize>,
    pub hovered: Option<usize>,
    pub pan: Vec2,
    pub zoom: f32,
    pub filter: String,
}

impl RepoGraph {
    pub fn build(root: &Path) -> Self {
        let ignored = default_ignored_dirs();
        let mut files = Vec::new();
        collect_code_files(root, root, 0, &ignored, &mut files);
        if files.len() > MAX_NODES {
            files.truncate(MAX_NODES);
        }

        let mut stem_map: HashMap<String, usize> = HashMap::new();
        let mut rel_map: HashMap<String, usize> = HashMap::new();
        let mut nodes = Vec::with_capacity(files.len());

        for (idx, (abs, rel)) in files.iter().enumerate() {
            let name = abs
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let (color, _) = file_badge_color(abs);
            let stem = abs
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if !stem.is_empty() && stem != "index" && stem != "mod" && stem != "main" {
                stem_map.entry(stem).or_insert(idx);
            }
            rel_map.insert(rel.clone(), idx);
            if let Some(no_ext) = strip_ext(rel) {
                rel_map.insert(no_ext.to_string(), idx);
            }
            nodes.push(GraphNode {
                path: abs.clone(),
                rel: rel.clone(),
                name,
                pos: Pos2::ZERO,
                in_deg: 0,
                out_deg: 0,
                color,
            });
        }

        // Parse local import/use edges
        let mut edge_set: HashSet<(usize, usize)> = HashSet::new();
        for (idx, (abs, rel)) in files.iter().enumerate() {
            let Ok(text) = fs::read_to_string(abs) else {
                continue;
            };
            let dir = Path::new(rel).parent().unwrap_or_else(|| Path::new(""));
            for target in extract_imports(&text) {
                let resolved = resolve_import(dir, &target, &rel_map, &stem_map);
                if let Some(to) = resolved {
                    if to != idx {
                        edge_set.insert((idx, to));
                    }
                }
            }
        }

        let mut edges = Vec::with_capacity(edge_set.len());
        for (from, to) in edge_set {
            nodes[from].out_deg += 1;
            nodes[to].in_deg += 1;
            edges.push(GraphEdge { from, to });
        }

        // Radial force-inspired placement: highest-degree hubs near center
        let mut order: Vec<usize> = (0..nodes.len()).collect();
        order.sort_by(|a, b| {
            let da = nodes[*a].in_deg * 2 + nodes[*a].out_deg;
            let db = nodes[*b].in_deg * 2 + nodes[*b].out_deg;
            db.cmp(&da)
        });

        let total = order.len().max(1);
        for (rank, node_idx) in order.into_iter().enumerate() {
            let ring_t = (rank as f32 / total as f32).sqrt();
            let radius = if rank == 0 && total > 3 {
                0.0
            } else {
                65.0 + ring_t * 240.0
            };
            let angle = (rank as f32) * 2.3999632; // golden angle
            nodes[node_idx].pos = Pos2::new(angle.cos() * radius, angle.sin() * radius);
        }

        // Normalize angles subtly + light force relaxation so nodes never collide
        let _ = TAU;
        let n_len = nodes.len();
        for _ in 0..45 {
            let mut disp = vec![Vec2::ZERO; n_len];
            for i in 0..n_len {
                for j in (i + 1)..n_len {
                    let d = nodes[i].pos - nodes[j].pos;
                    let dist = d.length().max(1.0);
                    let min_dist = 78.0;
                    if dist < min_dist {
                        let push = (d / dist) * ((min_dist - dist) * 0.25);
                        disp[i] += push;
                        disp[j] -= push;
                    }
                }
            }
            for e in &edges {
                let d = nodes[e.to].pos - nodes[e.from].pos;
                let dist = d.length().max(1.0);
                if dist > 110.0 {
                    let pull = (d / dist) * ((dist - 110.0) * 0.04);
                    disp[e.from] += pull;
                    disp[e.to] -= pull;
                }
            }
            for i in 0..n_len {
                nodes[i].pos += disp[i];
            }
        }

        Self {
            nodes,
            edges,
            selected: None,
            hovered: None,
            pan: Vec2::ZERO,
            zoom: 1.0,
            filter: String::new(),
        }
    }

    pub fn incoming(&self, idx: usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter(|e| e.to == idx)
            .map(|e| e.from)
            .collect()
    }

    pub fn outgoing(&self, idx: usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter(|e| e.from == idx)
            .map(|e| e.to)
            .collect()
    }

    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        brand: Color32,
        info: Color32,
        bg: Color32,
        border: Color32,
        text: Color32,
        text_muted: Color32,
    ) -> Option<PathBuf> {
        let mut double_clicked = None;
        let available = ui.available_size();
        let (rect, resp) = ui.allocate_exact_size(available, Sense::click_and_drag());

        if resp.dragged() {
            self.pan += resp.drag_delta();
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                let factor = if scroll > 0.0 { 1.1 } else { 0.91 };
                self.zoom = (self.zoom * factor).clamp(0.35, 2.8);
            }
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 8.0, bg);
        painter.rect_stroke(
            rect,
            8.0,
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        );

        // Subtle dot grid backdrop
        let grid_step = (28.0 * self.zoom).max(16.0);
        let offset_x = (rect.center().x + self.pan.x).rem_euclid(grid_step);
        let offset_y = (rect.center().y + self.pan.y).rem_euclid(grid_step);
        let dot_color = border.gamma_multiply(0.45);
        let mut gx = rect.left() + offset_x;
        while gx < rect.right() {
            let mut gy = rect.top() + offset_y;
            while gy < rect.bottom() {
                painter.circle_filled(Pos2::new(gx, gy), 1.0, dot_color);
                gy += grid_step;
            }
            gx += grid_step;
        }

        let center = rect.center() + self.pan;
        let to_screen = |p: Pos2| Pos2::new(center.x + p.x * self.zoom, center.y + p.y * self.zoom);

        // Hit-test hovered node
        self.hovered = None;
        if let Some(pointer) = resp.hover_pos() {
            for (idx, n) in self.nodes.iter().enumerate() {
                let sp = to_screen(n.pos);
                let r = node_radius(n) * self.zoom + 4.0;
                if sp.distance(pointer) <= r {
                    self.hovered = Some(idx);
                    break;
                }
            }
        }

        if resp.clicked() {
            self.selected = self.hovered;
        }
        if resp.double_clicked() {
            if let Some(idx) = self.hovered {
                double_clicked = Some(self.nodes[idx].path.clone());
            }
        }

        let focus = self.hovered.or(self.selected);
        let fq = self.filter.trim().to_ascii_lowercase();

        // Draw curved quadratic bezier edges
        for edge in &self.edges {
            let from = to_screen(self.nodes[edge.from].pos);
            let to = to_screen(self.nodes[edge.to].pos);
            let mid = Pos2::new((from.x + to.x) * 0.5, (from.y + to.y) * 0.5);
            let dx = to.x - from.x;
            let dy = to.y - from.y;
            let ctrl = Pos2::new(mid.x - dy * 0.14, mid.y + dx * 0.14);
            let (col, width) = match focus {
                Some(f) if edge.from == f => (brand.gamma_multiply(0.95), 2.1_f32),
                Some(f) if edge.to == f => (info.gamma_multiply(0.95), 2.1_f32),
                Some(_) => (border.gamma_multiply(0.2), 0.7_f32),
                None if !fq.is_empty() => (border.gamma_multiply(0.22), 0.75_f32),
                None => (border.gamma_multiply(0.52), 1.0_f32),
            };
            let curve = egui::epaint::QuadraticBezierShape::from_points_stroke(
                [from, ctrl, to],
                false,
                Color32::TRANSPARENT,
                Stroke::new(width, col),
            );
            painter.add(curve);
        }

        // Draw nodes + labels
        for (idx, n) in self.nodes.iter().enumerate() {
            let sp = to_screen(n.pos);
            let r = node_radius(n) * self.zoom;
            let is_focus = focus == Some(idx);
            let matches_filter =
                fq.is_empty() || n.name.to_ascii_lowercase().contains(&fq) || n.rel.to_ascii_lowercase().contains(&fq);
            let is_connected = focus.is_some_and(|f| {
                self.edges
                    .iter()
                    .any(|e| (e.from == f && e.to == idx) || (e.to == f && e.from == idx))
            });
            let dim = (focus.is_some() && !is_focus && !is_connected) || !matches_filter;

            if is_focus {
                painter.circle_filled(sp, r + 6.0, n.color.gamma_multiply(0.22));
            }
            let fill = if dim {
                n.color.gamma_multiply(0.25)
            } else {
                n.color
            };
            painter.circle_filled(sp, r, fill);
            if is_focus {
                painter.circle_stroke(sp, r + 1.5, Stroke::new(2.0_f32, Color32::WHITE));
            } else if is_connected {
                painter.circle_stroke(sp, r + 1.0, Stroke::new(1.2_f32, brand));
            }

            // Pill label for crisp legibility
            let deg = n.in_deg + n.out_deg;
            if !dim && (self.zoom >= 0.72 || deg >= 3 || is_focus || is_connected) {
                let lc = if is_focus { text } else { text_muted };
                let galley = painter.layout_no_wrap(
                    n.name.clone(),
                    egui::FontId::proportional(if is_focus { 11.5 } else { 10.2 }),
                    lc,
                );
                let lpos = Pos2::new(sp.x - galley.size().x * 0.5, sp.y + r + 5.0);
                let pill = Rect::from_min_size(lpos, galley.size()).expand2(Vec2::new(5.0, 2.0));
                painter.rect_filled(pill, 4.0, bg.gamma_multiply(if is_focus { 0.94 } else { 0.78 }));
                painter.galley(lpos, galley, lc);
            }
        }

        // Corner legend
        let legend_rect = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0), Vec2::new(235.0, 26.0));
        painter.rect_filled(legend_rect, 6.0, bg.gamma_multiply(0.88));
        painter.text(
            legend_rect.left_center() + Vec2::new(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            format!(
                "{} files · {} edges · drag/scroll",
                self.nodes.len(),
                self.edges.len()
            ),
            egui::FontId::proportional(10.5),
            text_muted,
        );

        double_clicked
    }
}

fn node_radius(n: &GraphNode) -> f32 {
    let deg = (n.in_deg * 2 + n.out_deg) as f32;
    (5.5 + deg.sqrt() * 2.2).min(16.0)
}

fn collect_code_files(
    root: &Path,
    dir: &Path,
    depth: usize,
    ignored: &HashSet<&'static str>,
    out: &mut Vec<(PathBuf, String)>,
) {
    if depth >= MAX_DEPTH || out.len() >= MAX_NODES {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if out.len() >= MAX_NODES {
            return;
        }
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            if !ignored.contains(name) {
                collect_code_files(root, &p, depth + 1, ignored, out);
            }
        } else {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(
                ext.as_str(),
                "ts" | "tsx" | "js" | "jsx" | "mjs" | "rs" | "py" | "go"
            ) {
                if let Ok(rel) = p.strip_prefix(root) {
                    out.push((p.clone(), rel.to_string_lossy().replace('\\', "/")));
                }
            }
        }
    }
}

fn strip_ext(s: &str) -> Option<&str> {
    let dot = s.rfind('.')?;
    let slash = s.rfind('/').unwrap_or(0);
    if dot > slash {
        Some(&s[..dot])
    } else {
        None
    }
}

fn extract_imports(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines().take(120) {
        let l = line.trim();
        // JS/TS: from "./foo" or import "./foo"
        if let Some(idx) = l.find("from ") {
            if let Some(q) = extract_quoted(&l[idx + 5..]) {
                if q.starts_with('.') {
                    out.push(q);
                }
            }
        } else if l.starts_with("import ") {
            if let Some(q) = extract_quoted(&l[7..]) {
                if q.starts_with('.') {
                    out.push(q);
                }
            }
        } else if let Some(rest) = l.strip_prefix("mod ") {
            let name = rest.trim_end_matches(';').trim();
            if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                out.push(name.to_string());
            }
        } else if let Some(rest) = l.strip_prefix("use crate::") {
            let seg = rest.split("::").next().unwrap_or("").trim_end_matches(';');
            if !seg.is_empty() {
                out.push(seg.to_string());
            }
        }
    }
    out
}

fn extract_quoted(s: &str) -> Option<String> {
    let s = s.trim_start();
    let quote = s.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &s[1..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

fn resolve_import(
    dir: &Path,
    target: &str,
    rel_map: &HashMap<String, usize>,
    stem_map: &HashMap<String, usize>,
) -> Option<usize> {
    if target.starts_with('.') {
        let cleaned = target.replace('\\', "/");
        let base = if dir.as_os_str().is_empty() {
            cleaned.clone()
        } else {
            format!("{}/{}", dir.to_string_lossy().replace('\\', "/"), cleaned)
        };
        let norm = normalize_rel(&base);
        if let Some(&i) = rel_map.get(&norm) {
            return Some(i);
        }
        for ext in [".ts", ".tsx", ".js", ".jsx", ".mjs"] {
            if let Some(no_js) = norm.strip_suffix(".js") {
                if let Some(&i) = rel_map.get(&format!("{no_js}{ext}")) {
                    return Some(i);
                }
            }
            if let Some(&i) = rel_map.get(&format!("{norm}{ext}")) {
                return Some(i);
            }
        }
        for idx_name in ["/index.ts", "/index.tsx", "/index.js"] {
            if let Some(&i) = rel_map.get(&format!("{norm}{idx_name}")) {
                return Some(i);
            }
        }
        return None;
    }
    stem_map.get(target).copied()
}

fn normalize_rel(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}
