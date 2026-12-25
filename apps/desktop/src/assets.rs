use eframe::egui::{self, ColorImage, IconData, TextureHandle, TextureOptions};

const MASCOT_PNG: &[u8] = include_bytes!("../assets/ravel-mascot.png");
const HERO_PNG: &[u8] = include_bytes!("../assets/ravel-hero.png");
const ICON_64_PNG: &[u8] = include_bytes!("../assets/ravel-icon-64.png");

pub struct BrandAssets {
    pub mascot: Option<TextureHandle>,
    pub hero: Option<TextureHandle>,
}

impl BrandAssets {
    pub fn load(ctx: &egui::Context) -> Self {
        let mascot = decode_texture(ctx, "ravel_mascot", MASCOT_PNG);
        let hero = decode_texture(ctx, "ravel_hero", HERO_PNG);
        Self { mascot, hero }
    }
}

fn decode_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = img.into_raw();
    let ci = ColorImage::from_rgba_unmultiplied(size, &pixels);
    Some(ctx.load_texture(name, ci, TextureOptions::LINEAR))
}

pub fn load_window_icon() -> Option<IconData> {
    let img = image::load_from_memory(ICON_64_PNG).ok()?.into_rgba8();
    let width = img.width();
    let height = img.height();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}
