//! The look of the palette: colours, fonts, icons and the small pieces.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2,
    Rect, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, epaint, pos2, vec2,
};
use std::sync::Arc;

pub const RADIUS: u8 = 16;
pub const TEXT: Color32 = Color32::from_rgb(238, 238, 240);
pub const ACCENT: Color32 = Color32::from_rgb(255, 170, 100);
pub const GREEN: Color32 = Color32::from_rgb(82, 214, 138);

/// White at the given opacity, for layering on the glass.
pub fn white(alpha: u8) -> Color32 {
    Color32::from_white_alpha(alpha)
}

pub fn muted() -> Color32 {
    white(125)
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    fonts
        .families
        .insert(FontFamily::Name("medium".into()), fallback);
    // The Mac's interface font, in two weights from the one variable file.
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        for (name, weight, family) in [
            ("system", 420.0, FontFamily::Proportional),
            ("system-medium", 560.0, FontFamily::Name("medium".into())),
        ] {
            let tweak = egui::FontTweak {
                coords: egui::epaint::text::VariationCoords::new([(b"wght", weight)]),
                ..Default::default()
            };
            let data = FontData::from_owned(bytes.clone()).tweak(tweak);
            fonts.font_data.insert(name.into(), Arc::new(data));
            if let Some(list) = fonts.families.get_mut(&family) {
                list.insert(0, name.into());
            }
        }
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(0.0, 0.0);
        style.visuals.selection.bg_fill = white(60);
        // Used for the search placeholder.
        style.visuals.weak_text_color = Some(white(150));
        style.visuals.text_cursor.stroke = Stroke::new(1.5, TEXT);
        style.interaction.selectable_labels = false;
    });
}

/// Fine film grain, which keeps the glass from looking like flat grey.
pub fn grain(ctx: &egui::Context) -> TextureHandle {
    let mut seed = 0x2545_f491u32;
    let pixels = (0..128 * 128)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            white((seed % 9) as u8)
        })
        .collect();
    let image = egui::ColorImage::new([128, 128], pixels);
    ctx.load_texture("grain", image, TextureOptions::NEAREST_REPEAT)
}

pub fn glass_background(painter: &Painter, rect: Rect, grain: &TextureHandle) {
    let radius = CornerRadius::same(RADIUS);
    painter.rect_filled(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(48, 48, 54, 115),
    );
    let tiles = rect.size() / 64.0;
    let uv = Rect::from_min_size(Pos2::ZERO, tiles);
    painter
        .add(epaint::RectShape::filled(rect, radius, Color32::WHITE).with_texture(grain.id(), uv));
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, white(28)),
        StrokeKind::Inside,
    );
}

/// The same glass for a window floating over the panel, dense enough that the
/// rows beneath don't read through.
pub fn popover(painter: &Painter, rect: Rect, grain: &TextureHandle) {
    let radius = CornerRadius::same(RADIUS);
    let shadow = epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(70),
    };
    painter.add(shadow.as_shape(rect, radius));
    painter.rect_filled(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(82, 82, 88, 250),
    );
    glass_background(painter, rect, grain);
}

pub fn divider(painter: &Painter, rect: Rect, y: f32) {
    painter.hline(rect.x_range(), y, Stroke::new(1.0, white(22)));
}

/// A rounded tag whose right edge is at `right`. Returns its left edge.
pub fn badge(painter: &Painter, right: f32, y: f32, text: &str, color: Color32) -> f32 {
    let galley = painter.layout_no_wrap(text.to_owned(), medium(12.5), color);
    let width = (galley.size().x + 16.0).max(26.0);
    let rect = Rect::from_min_size(pos2(right - width, y - 12.0), vec2(width, 24.0));
    painter.rect_filled(rect, CornerRadius::same(7), white(16));
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    rect.left()
}

#[derive(Clone, Copy)]
pub enum Icon {
    Search,
    Switch,
    Power,
    Volume,
    Wave,
    Keyboard,
    Gear,
    Play,
    Folder,
    Reset,
    Lock,
    Up,
    Down,
    Left,
    Right,
    Return,
    Update,
    Clock,
}

/// Line icons drawn in a 16-point square around `c`.
pub fn icon(painter: &Painter, c: Pos2, which: Icon, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    let p = |x: f32, y: f32| c + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| p(x, y)).collect(),
            stroke,
        ));
    };
    let ring = |x: f32, y: f32, r: f32| {
        painter.circle_stroke(p(x, y), r, stroke);
    };
    let boxed = |x: f32, y: f32, w: f32, h: f32, r: u8| {
        let rect = Rect::from_min_size(p(x, y), vec2(w, h));
        painter.rect_stroke(rect, CornerRadius::same(r), stroke, StrokeKind::Middle);
    };
    match which {
        Icon::Search => {
            ring(-1.0, -1.0, 6.0);
            line(&[(3.4, 3.4), (7.5, 7.5)]);
        }
        Icon::Switch => {
            boxed(-7.0, -7.0, 14.0, 14.0, 4);
            line(&[(-3.0, 0.0), (3.0, 0.0)]);
            line(&[(0.0, -3.0), (0.0, 3.0)]);
        }
        Icon::Power => {
            let arc: Vec<(f32, f32)> = (0..=20)
                .map(|i| {
                    let a = (-55.0 + 14.5 * i as f32).to_radians();
                    (6.5 * a.cos(), 1.0 + 6.5 * a.sin())
                })
                .collect();
            line(&arc);
            line(&[(0.0, -8.0), (0.0, -1.0)]);
        }
        Icon::Volume => {
            line(&[
                (-7.0, -3.0),
                (-4.0, -3.0),
                (0.0, -6.5),
                (0.0, 6.5),
                (-4.0, 3.0),
                (-7.0, 3.0),
                (-7.0, -3.0),
            ]);
            line(&[(3.0, -3.0), (4.2, 0.0), (3.0, 3.0)]);
            line(&[(5.5, -5.5), (7.8, 0.0), (5.5, 5.5)]);
        }
        Icon::Wave => {
            boxed(-7.0, 0.0, 3.5, 7.0, 1);
            boxed(-1.75, -7.0, 3.5, 14.0, 1);
            boxed(3.5, -3.0, 3.5, 10.0, 1);
        }
        Icon::Keyboard => {
            boxed(-8.0, -5.5, 16.0, 11.0, 2);
            for x in [-4.5, -1.5, 1.5, 4.5] {
                painter.circle_filled(p(x, -2.0), 0.9, color);
            }
            line(&[(-3.5, 2.0), (3.5, 2.0)]);
        }
        Icon::Gear => {
            line(&[(-7.0, -3.5), (7.0, -3.5)]);
            line(&[(-7.0, 3.5), (7.0, 3.5)]);
            ring(-2.5, -3.5, 2.2);
            ring(2.5, 3.5, 2.2);
        }
        Icon::Play => line(&[(-4.0, -6.5), (6.0, 0.0), (-4.0, 6.5), (-4.0, -6.5)]),
        Icon::Folder => line(&[
            (-7.5, -5.5),
            (-2.5, -5.5),
            (-0.5, -3.0),
            (7.5, -3.0),
            (7.5, 6.0),
            (-7.5, 6.0),
            (-7.5, -5.5),
        ]),
        Icon::Reset => {
            let arc: Vec<(f32, f32)> = (0..=20)
                .map(|i| {
                    let a = (-160.0 + 15.0 * i as f32).to_radians();
                    (6.5 * a.cos(), 6.5 * a.sin())
                })
                .collect();
            line(&arc);
            line(&[(-7.5, -6.5), (-6.3, -2.0), (-2.0, -3.3)]);
        }
        Icon::Lock => {
            boxed(-6.0, -1.0, 12.0, 8.0, 2);
            line(&[
                (-3.5, -1.0),
                (-3.5, -4.0),
                (-1.5, -6.5),
                (1.5, -6.5),
                (3.5, -4.0),
                (3.5, -1.0),
            ]);
        }
        Icon::Up => {
            line(&[(0.0, 6.0), (0.0, -6.0)]);
            line(&[(-4.5, -1.5), (0.0, -6.0), (4.5, -1.5)]);
        }
        Icon::Down => {
            line(&[(0.0, -6.0), (0.0, 6.0)]);
            line(&[(-4.5, 1.5), (0.0, 6.0), (4.5, 1.5)]);
        }
        Icon::Left => {
            line(&[(6.0, 0.0), (-6.0, 0.0)]);
            line(&[(-1.5, -4.5), (-6.0, 0.0), (-1.5, 4.5)]);
        }
        Icon::Right => {
            line(&[(-6.0, 0.0), (6.0, 0.0)]);
            line(&[(1.5, -4.5), (6.0, 0.0), (1.5, 4.5)]);
        }
        Icon::Update => {
            line(&[(0.0, -7.0), (0.0, 2.5)]);
            line(&[(-4.0, -1.5), (0.0, 2.5), (4.0, -1.5)]);
            line(&[(-7.0, 3.0), (-7.0, 6.5), (7.0, 6.5), (7.0, 3.0)]);
        }
        Icon::Clock => {
            ring(0.0, 0.0, 7.0);
            line(&[(0.0, -4.0), (0.0, 0.0), (3.0, 2.0)]);
        }
        Icon::Return => {
            line(&[
                (-6.0, 2.0),
                (3.0, 2.0),
                (5.5, 0.5),
                (6.0, -2.0),
                (5.0, -4.5),
                (2.0, -5.0),
            ]);
            line(&[(-2.5, -1.5), (-6.0, 2.0), (-2.5, 5.5)]);
        }
    }
}

/// Roughly the colour of each switch's stem or housing.
pub fn stem_color(id: &str) -> Color32 {
    let (r, g, b) = match id {
        "alpaca" => (240, 170, 185),
        "blackink" | "mxblack" | "mxblack-abs" | "mxblack-pbt" => (40, 40, 44),
        "mxred" => (215, 55, 55),
        "oreo" => (235, 235, 230),
        "crystalpurple" | "toprepurple" => (150, 100, 215),
        "cream" => (240, 228, 196),
        "redink" => (225, 75, 70),
        "turquoise" => (64, 205, 195),
        "holypanda" => (245, 150, 60),
        "mxbrown" | "mxbrown-abs" | "mxbrown-pbt" => (160, 108, 70),
        "topre" => (170, 140, 220),
        "bluealps" | "mxblue" | "mxblue-abs" | "mxblue-pbt" => (70, 140, 235),
        "boxnavy" => (65, 85, 160),
        "buckling" => (190, 195, 200),
        _ => (146, 146, 156),
    };
    Color32::from_rgb(r, g, b)
}
