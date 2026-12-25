use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    Mist,
    Obsidian,
    Coffee,
    Water,
}

impl ThemeKind {
    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Mist => "Mist",
            ThemeKind::Obsidian => "Obsidian",
            ThemeKind::Coffee => "Espresso",
            ThemeKind::Water => "Glacier",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeKind::Mist => ThemeKind::Obsidian,
            ThemeKind::Obsidian => ThemeKind::Coffee,
            ThemeKind::Coffee => ThemeKind::Water,
            ThemeKind::Water => ThemeKind::Mist,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub is_light: bool,
    pub bg_rail: Color32,
    pub bg_app: Color32,
    pub bg_sidebar: Color32,
    pub bg_panel: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_input: Color32,
    pub bg_user: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub brand: Color32,
    pub brand_soft: Color32,
    pub accent: Color32,
    pub text: Color32,
    pub text_sec: Color32,
    pub text_muted: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub info: Color32,
    pub diff_add_bg: Color32,
    pub diff_del_bg: Color32,
    pub shadow_color: Color32,
}

impl Palette {
    pub fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            // Calm airy cool-mist editorial light theme (default)
            ThemeKind::Mist => Self {
                is_light: true,
                bg_rail: Color32::from_rgb(235, 239, 243),
                bg_sidebar: Color32::from_rgb(241, 244, 247),
                bg_app: Color32::from_rgb(236, 240, 244),
                bg_panel: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(246, 248, 250),
                bg_hover: Color32::from_rgb(231, 236, 241),
                bg_input: Color32::from_rgb(248, 250, 252),
                bg_user: Color32::from_rgb(232, 238, 245),
                border: Color32::from_rgb(214, 221, 228),
                border_soft: Color32::from_rgb(225, 230, 236),
                brand: Color32::from_rgb(63, 98, 120),      // calm steel-slate
                brand_soft: Color32::from_rgb(82, 124, 150),
                accent: Color32::from_rgb(186, 78, 108),    // muted dusty rose
                text: Color32::from_rgb(20, 26, 33),
                text_sec: Color32::from_rgb(79, 92, 106),
                text_muted: Color32::from_rgb(122, 134, 147),
                success: Color32::from_rgb(22, 140, 96),
                warning: Color32::from_rgb(186, 114, 14),
                error: Color32::from_rgb(198, 52, 74),
                info: Color32::from_rgb(48, 114, 168),
                diff_add_bg: Color32::from_rgb(226, 246, 236),
                diff_del_bg: Color32::from_rgb(252, 231, 235),
                shadow_color: Color32::from_rgba_unmultiplied(15, 23, 42, 18),
            },
            ThemeKind::Obsidian => Self {
                is_light: false,
                bg_rail: Color32::from_rgb(11, 11, 16),
                bg_sidebar: Color32::from_rgb(14, 14, 21),
                bg_app: Color32::from_rgb(17, 17, 24),
                bg_panel: Color32::from_rgb(22, 22, 31),
                bg_elevated: Color32::from_rgb(29, 29, 42),
                bg_hover: Color32::from_rgb(35, 35, 51),
                bg_input: Color32::from_rgb(23, 23, 33),
                bg_user: Color32::from_rgb(31, 28, 52),
                border: Color32::from_rgb(38, 38, 54),
                border_soft: Color32::from_rgb(28, 28, 41),
                brand: Color32::from_rgb(124, 92, 255),
                brand_soft: Color32::from_rgb(165, 145, 255),
                accent: Color32::from_rgb(244, 63, 94),
                text: Color32::from_rgb(238, 239, 245),
                text_sec: Color32::from_rgb(166, 169, 189),
                text_muted: Color32::from_rgb(110, 114, 136),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
                error: Color32::from_rgb(248, 113, 113),
                info: Color32::from_rgb(96, 165, 250),
                diff_add_bg: Color32::from_rgb(14, 38, 28),
                diff_del_bg: Color32::from_rgb(44, 18, 26),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            },
            ThemeKind::Coffee => Self {
                is_light: false,
                bg_rail: Color32::from_rgb(13, 11, 9),
                bg_sidebar: Color32::from_rgb(17, 14, 12),
                bg_app: Color32::from_rgb(20, 17, 14),
                bg_panel: Color32::from_rgb(27, 23, 19),
                bg_elevated: Color32::from_rgb(36, 30, 24),
                bg_hover: Color32::from_rgb(44, 36, 28),
                bg_input: Color32::from_rgb(26, 22, 18),
                bg_user: Color32::from_rgb(43, 33, 22),
                border: Color32::from_rgb(48, 39, 30),
                border_soft: Color32::from_rgb(35, 28, 21),
                brand: Color32::from_rgb(245, 158, 11),
                brand_soft: Color32::from_rgb(252, 211, 77),
                accent: Color32::from_rgb(251, 146, 60),
                text: Color32::from_rgb(244, 239, 231),
                text_sec: Color32::from_rgb(180, 169, 154),
                text_muted: Color32::from_rgb(122, 111, 97),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 146, 60),
                error: Color32::from_rgb(248, 113, 113),
                info: Color32::from_rgb(96, 165, 250),
                diff_add_bg: Color32::from_rgb(16, 38, 22),
                diff_del_bg: Color32::from_rgb(46, 20, 18),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            },
            ThemeKind::Water => Self {
                is_light: false,
                bg_rail: Color32::from_rgb(8, 13, 19),
                bg_sidebar: Color32::from_rgb(11, 18, 26),
                bg_app: Color32::from_rgb(13, 22, 32),
                bg_panel: Color32::from_rgb(18, 29, 42),
                bg_elevated: Color32::from_rgb(25, 39, 55),
                bg_hover: Color32::from_rgb(31, 48, 67),
                bg_input: Color32::from_rgb(17, 27, 39),
                bg_user: Color32::from_rgb(21, 43, 62),
                border: Color32::from_rgb(31, 49, 68),
                border_soft: Color32::from_rgb(22, 36, 51),
                brand: Color32::from_rgb(56, 189, 248),
                brand_soft: Color32::from_rgb(125, 211, 252),
                accent: Color32::from_rgb(45, 212, 191),
                text: Color32::from_rgb(235, 245, 252),
                text_sec: Color32::from_rgb(148, 176, 198),
                text_muted: Color32::from_rgb(92, 122, 146),
                success: Color32::from_rgb(45, 212, 191),
                warning: Color32::from_rgb(251, 191, 36),
                error: Color32::from_rgb(248, 113, 113),
                info: Color32::from_rgb(125, 211, 252),
                diff_add_bg: Color32::from_rgb(10, 38, 34),
                diff_del_bg: Color32::from_rgb(44, 18, 26),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            },
        }
    }

    pub fn card_shadow(self) -> Shadow {
        Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: self.shadow_color,
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let mut visuals = if self.is_light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        visuals.panel_fill = self.bg_app;
        visuals.window_fill = self.bg_panel;
        visuals.window_stroke = Stroke::new(1.0_f32, self.border);
        visuals.window_corner_radius = CornerRadius::same(14);
        visuals.window_shadow = self.card_shadow();
        visuals.extreme_bg_color = self.bg_input;
        visuals.faint_bg_color = self.bg_elevated;
        visuals.code_bg_color = self.bg_input;
        visuals.override_text_color = Some(self.text);

        visuals.widgets.noninteractive.bg_fill = self.bg_panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_soft);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_sec);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

        visuals.widgets.inactive.bg_fill = self.bg_elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_sec);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

        visuals.widgets.hovered.bg_fill = self.bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

        visuals.widgets.active.bg_fill = self.brand;
        visuals.widgets.active.bg_stroke = Stroke::NONE;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);

        visuals.selection.bg_fill = self.brand.gamma_multiply(0.22);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.brand);

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(7.0, 5.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.window_margin = egui::Margin::same(18);
        style.spacing.scroll.bar_width = 5.0;
        style.spacing.scroll.floating = true;
        ctx.set_style(style);
    }
}
