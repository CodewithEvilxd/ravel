use eframe::egui::{self, Color32, Painter, Pos2, Rect, Response, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug)]
pub enum Icon {
    Files,
    Search,
    Git,
    Graph,
    Key,
    Terminal,
    Settings,
    PanelRight,
    Theme,
    Plus,
    Close,
    Send,
    Stop,
    Folder,
    Refresh,
    Sparkle,
    ChevronRight,
    ChevronDown,
    Diff,
    Command,
    Home,
    Monitor,
    History,
}

/// Draw a crisp 1.5px stroke vector icon inside `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.36;
    let st = Stroke::new(1.5_f32, color);
    let thin = Stroke::new(1.25_f32, color);

    let pt = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);

    match icon {
        Icon::Files => {
            // Clean document stack
            let r = Rect::from_min_max(pt(-0.65, -0.85), pt(0.55, 0.85));
            painter.rect_stroke(r, 2.0, st, egui::StrokeKind::Inside);
            painter.line_segment([pt(-0.35, -0.25), pt(0.25, -0.25)], thin);
            painter.line_segment([pt(-0.35, 0.2), pt(0.25, 0.2)], thin);
        }
        Icon::Search => {
            painter.circle_stroke(pt(-0.18, -0.18), s * 0.62, st);
            painter.line_segment([pt(0.28, 0.28), pt(0.82, 0.82)], st);
        }
        Icon::Git => {
            // Branch glyph
            painter.circle_stroke(pt(-0.45, -0.58), s * 0.24, thin);
            painter.circle_stroke(pt(-0.45, 0.58), s * 0.24, thin);
            painter.circle_stroke(pt(0.5, -0.2), s * 0.24, thin);
            painter.line_segment([pt(-0.45, -0.34), pt(-0.45, 0.34)], st);
            painter.line_segment([pt(-0.45, 0.28), pt(0.32, -0.04)], st);
        }
        Icon::Graph => {
            // 3-node connected network
            painter.line_segment([pt(0.0, -0.65), pt(-0.65, 0.48)], thin);
            painter.line_segment([pt(0.0, -0.65), pt(0.65, 0.48)], thin);
            painter.line_segment([pt(-0.65, 0.48), pt(0.65, 0.48)], thin);
            painter.circle_filled(pt(0.0, -0.65), s * 0.25, color);
            painter.circle_filled(pt(-0.65, 0.48), s * 0.23, color);
            painter.circle_filled(pt(0.65, 0.48), s * 0.23, color);
        }
        Icon::Key => {
            painter.circle_stroke(pt(-0.42, 0.0), s * 0.4, st);
            painter.line_segment([pt(-0.02, 0.0), pt(0.82, 0.0)], st);
            painter.line_segment([pt(0.48, 0.0), pt(0.48, 0.4)], st);
            painter.line_segment([pt(0.76, 0.0), pt(0.76, 0.3)], st);
        }
        Icon::Terminal => {
            painter.line_segment([pt(-0.68, -0.45), pt(-0.15, 0.0)], st);
            painter.line_segment([pt(-0.15, 0.0), pt(-0.68, 0.45)], st);
            painter.line_segment([pt(0.08, 0.45), pt(0.72, 0.45)], st);
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.36, st);
            for i in 0..6 {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                let p1 = Pos2::new(c.x + a.cos() * s * 0.52, c.y + a.sin() * s * 0.52);
                let p2 = Pos2::new(c.x + a.cos() * s * 0.85, c.y + a.sin() * s * 0.85);
                painter.line_segment([p1, p2], st);
            }
        }
        Icon::History => {
            painter.circle_stroke(c, s * 0.68, thin);
            painter.line_segment([c, pt(0.0, -0.38)], st);
            painter.line_segment([c, pt(0.32, 0.14)], st);
        }
        Icon::Home => {
            painter.line_segment([pt(-0.8, 0.0), pt(0.0, -0.75)], st);
            painter.line_segment([pt(0.0, -0.75), pt(0.8, 0.0)], st);
            painter.line_segment([pt(-0.55, -0.1), pt(-0.55, 0.72)], st);
            painter.line_segment([pt(0.55, -0.1), pt(0.55, 0.72)], st);
            painter.line_segment([pt(-0.55, 0.72), pt(0.55, 0.72)], st);
        }
        Icon::Monitor => {
            let r = Rect::from_min_max(pt(-0.82, -0.62), pt(0.82, 0.38));
            painter.rect_stroke(r, 2.0, st, egui::StrokeKind::Inside);
            painter.line_segment([pt(0.0, 0.38), pt(0.0, 0.7)], thin);
            painter.line_segment([pt(-0.42, 0.7), pt(0.42, 0.7)], st);
        }
        Icon::PanelRight => {
            let r = Rect::from_min_max(pt(-0.85, -0.7), pt(0.85, 0.7));
            painter.rect_stroke(r, 2.0, st, egui::StrokeKind::Inside);
            painter.line_segment([pt(0.28, -0.7), pt(0.28, 0.7)], st);
        }
        Icon::Theme => {
            painter.circle_stroke(c, s * 0.72, st);
            painter.circle_filled(pt(-0.18, 0.0), s * 0.38, color);
        }
        Icon::Plus => {
            painter.line_segment([pt(0.0, -0.68), pt(0.0, 0.68)], st);
            painter.line_segment([pt(-0.68, 0.0), pt(0.68, 0.0)], st);
        }
        Icon::Close => {
            painter.line_segment([pt(-0.55, -0.55), pt(0.55, 0.55)], st);
            painter.line_segment([pt(0.55, -0.55), pt(-0.55, 0.55)], st);
        }
        Icon::Send => {
            painter.line_segment([pt(0.0, 0.65), pt(0.0, -0.65)], st);
            painter.line_segment([pt(-0.55, -0.1), pt(0.0, -0.65)], st);
            painter.line_segment([pt(0.55, -0.1), pt(0.0, -0.65)], st);
        }
        Icon::Stop => {
            let r = Rect::from_min_max(pt(-0.52, -0.52), pt(0.52, 0.52));
            painter.rect_filled(r, 2.0, color);
        }
        Icon::Folder => {
            let body = Rect::from_min_max(pt(-0.85, -0.35), pt(0.85, 0.68));
            painter.rect_stroke(body, 2.0, st, egui::StrokeKind::Inside);
            painter.line_segment([pt(-0.85, -0.35), pt(-0.85, -0.62)], st);
            painter.line_segment([pt(-0.85, -0.62), pt(-0.15, -0.62)], st);
            painter.line_segment([pt(-0.15, -0.62), pt(0.05, -0.35)], st);
        }
        Icon::Refresh => {
            painter.circle_stroke(c, s * 0.65, thin);
            painter.line_segment([pt(0.45, -0.55), pt(0.75, -0.2)], st);
        }
        Icon::Sparkle => {
            painter.line_segment([pt(0.0, -0.82), pt(0.0, 0.82)], st);
            painter.line_segment([pt(-0.82, 0.0), pt(0.82, 0.0)], st);
            painter.circle_filled(c, s * 0.22, color);
        }
        Icon::ChevronRight => {
            painter.line_segment([pt(-0.25, -0.5), pt(0.3, 0.0)], st);
            painter.line_segment([pt(0.3, 0.0), pt(-0.25, 0.5)], st);
        }
        Icon::ChevronDown => {
            painter.line_segment([pt(-0.5, -0.2), pt(0.0, 0.3)], st);
            painter.line_segment([pt(0.0, 0.3), pt(0.5, -0.2)], st);
        }
        Icon::Diff => {
            painter.line_segment([pt(-0.45, -0.55), pt(-0.45, 0.1)], st);
            painter.line_segment([pt(-0.78, -0.22), pt(-0.12, -0.22)], st);
            painter.line_segment([pt(0.1, 0.48), pt(0.78, 0.48)], st);
        }
        Icon::Command => {
            let r = Rect::from_min_max(pt(-0.32, -0.32), pt(0.32, 0.32));
            painter.rect_stroke(r, 1.0, thin, egui::StrokeKind::Inside);
            painter.circle_stroke(pt(-0.56, -0.56), s * 0.24, thin);
            painter.circle_stroke(pt(0.56, -0.56), s * 0.24, thin);
            painter.circle_stroke(pt(-0.56, 0.56), s * 0.24, thin);
            painter.circle_stroke(pt(0.56, 0.56), s * 0.24, thin);
        }
    }
}

/// Interactive square icon button with clean hover background and optional active pill.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    active: bool,
    active_bg: Color32,
    active_fg: Color32,
    idle_fg: Color32,
    hover_bg: Color32,
    hover_fg: Color32,
    tooltip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if active {
        ui.painter().rect_filled(rect, 8.0, active_bg);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, hover_bg);
    }
    let col = if active {
        active_fg
    } else if resp.hovered() {
        hover_fg
    } else {
        idle_fg
    };
    paint_icon(ui.painter(), rect, icon, col);
    resp.on_hover_text(tooltip)
}

/// Draw Ravel's original minimal geometric monogram mark (crisp folded ribbon + accent node).
pub fn paint_brand_mark(painter: &Painter, rect: Rect, bg: Color32, accent: Color32) {
    painter.rect_filled(rect, rect.width() * 0.28, bg);
    let c = rect.center();
    let s = rect.width() * 0.24;
    let st = Stroke::new((rect.width() * 0.085).max(1.8), Color32::WHITE);
    let p = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);
    painter.line_segment([p(-0.62, -0.82), p(-0.62, 0.82)], st);
    painter.line_segment([p(-0.62, -0.82), p(0.32, -0.82)], st);
    painter.line_segment([p(0.32, -0.82), p(0.62, -0.34)], st);
    painter.line_segment([p(0.62, -0.34), p(0.24, 0.08)], st);
    painter.line_segment([p(-0.62, 0.08), p(0.24, 0.08)], st);
    painter.line_segment([p(0.06, 0.08), p(0.68, 0.82)], st);
    painter.circle_filled(p(0.68, 0.82), s * 0.26, accent);
}

/// Draw subtle original Ravel woven-constellation artwork for the Welcome screen.
/// Clean architectural curves and connected nodes representing a code dependency graph.
pub fn paint_woven_constellation(
    painter: &Painter,
    rect: Rect,
    primary: Color32,
    accent: Color32,
) {
    let w = rect.width();
    let h = rect.height();
    let pt = |fx: f32, fy: f32| Pos2::new(rect.left() + fx * w, rect.top() + fy * h);

    // Soft sweeping ribbon threads across lower canvas
    let ribbon_col = primary.gamma_multiply(0.14);
    let thread_col = primary.gamma_multiply(0.28);
    let faint_col = primary.gamma_multiply(0.09);

    for (i, offset) in [-0.03_f32, -0.01, 0.01, 0.03].into_iter().enumerate() {
        let curve = egui::epaint::QuadraticBezierShape::from_points_stroke(
            [
                pt(-0.08, 0.88 + offset),
                pt(0.42, 0.72 - offset * 0.8),
                pt(1.06, 0.60 + offset * 1.2),
            ],
            false,
            Color32::TRANSPARENT,
            Stroke::new(if i == 1 { 2.0_f32 } else { 1.1_f32 }, if i == 1 { thread_col } else { ribbon_col }),
        );
        painter.add(curve);
    }

    for offset in [-0.02_f32, 0.0, 0.02] {
        let curve = egui::epaint::QuadraticBezierShape::from_points_stroke(
            [
                pt(-0.06, 0.56 + offset),
                pt(0.46, 0.66 - offset),
                pt(1.05, 0.34 + offset),
            ],
            false,
            Color32::TRANSPARENT,
            Stroke::new(1.2_f32, faint_col),
        );
        painter.add(curve);
    }

    // Minimal geometric graph nodes (hexagonal / circular — clean & original)
    let nodes: &[(f32, f32, f32, bool)] = &[
        (0.28, 0.44, 24.0, false),
        (0.62, 0.34, 15.0, false),
        (0.68, 0.56, 20.0, true),
        (0.32, 0.68, 12.0, false),
        (0.50, 0.49, 7.0, true),
        (0.79, 0.44, 8.0, false),
        (0.18, 0.59, 6.0, false),
        (0.46, 0.30, 5.0, false),
        (0.56, 0.72, 6.0, true),
    ];

    let links: &[(usize, usize)] = &[
        (0, 1),
        (0, 4),
        (0, 3),
        (1, 2),
        (1, 5),
        (4, 2),
        (3, 4),
        (3, 8),
        (6, 0),
        (7, 1),
        (2, 5),
    ];

    for &(a, b) in links {
        let pa = pt(nodes[a].0, nodes[a].1);
        let pb = pt(nodes[b].0, nodes[b].1);
        let mid = Pos2::new((pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5);
        let ctrl = Pos2::new(mid.x - (pb.y - pa.y) * 0.14, mid.y + (pb.x - pa.x) * 0.14);
        painter.add(egui::epaint::QuadraticBezierShape::from_points_stroke(
            [pa, ctrl, pb],
            false,
            Color32::TRANSPARENT,
            Stroke::new(1.3_f32, primary.gamma_multiply(0.24)),
        ));
    }

    for &(fx, fy, r, is_accent) in nodes {
        let p = pt(fx, fy);
        if r >= 12.0 {
            // Subtle outer halo + crisp thin ring + delicate inner core
            painter.circle_filled(p, r + 6.0, primary.gamma_multiply(0.05));
            painter.circle_filled(p, r, Color32::WHITE.gamma_multiply(0.55));
            painter.circle_stroke(p, r, Stroke::new(1.6_f32, primary.gamma_multiply(0.48)));
            let core_c = if is_accent {
                accent.gamma_multiply(0.75)
            } else {
                primary.gamma_multiply(0.55)
            };
            painter.circle_filled(p, r * 0.34, core_c);
        } else {
            let dot_c = if is_accent {
                accent.gamma_multiply(0.65)
            } else {
                primary.gamma_multiply(0.38)
            };
            painter.circle_filled(p, r, dot_c);
        }
    }
}
