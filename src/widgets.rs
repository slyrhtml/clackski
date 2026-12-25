//! The look of the settings window: colours, fonts and custom controls.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo, WidgetType, pos2,
    vec2,
};
use std::{ops::RangeInclusive, sync::Arc};

pub const ACCENT: Color32 = Color32::from_rgb(255, 149, 72);
pub const BACKGROUND: Color32 = Color32::from_rgb(22, 22, 25);
pub const CARD: Color32 = Color32::from_rgb(33, 33, 38);
const CARD_HOVER: Color32 = Color32::from_rgb(43, 43, 49);
const TRACK: Color32 = Color32::from_rgb(62, 62, 70);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 240);
pub const MUTED: Color32 = Color32::from_rgb(146, 146, 156);
pub const GOOD: Color32 = Color32::from_rgb(92, 200, 128);

pub fn install(ctx: &egui::Context) {
    // Use the Mac's own interface font when it's there.
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("system".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "system".into());
        }
        ctx.set_fonts(fonts);
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
    ctx.all_styles_mut(|style| {
        for (kind, size) in [
            (TextStyle::Body, 14.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Small, 11.5),
        ] {
            style.text_styles.insert(kind, FontId::proportional(size));
        }
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
        let v = &mut style.visuals;
        v.panel_fill = BACKGROUND;
        v.extreme_bg_color = CARD;
        v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.inactive.bg_fill = TRACK;
        v.widgets.inactive.weak_bg_fill = CARD_HOVER;
    });
}

/// A titled, rounded group of controls.
pub fn card(ui: &mut Ui, title: &str, contents: impl FnOnce(&mut Ui)) {
    ui.add_space(4.0);
    ui.label(RichText::new(title).small().strong().color(MUTED));
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui);
        });
}

/// An on/off pill.
pub fn switch(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, name));
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), TRACK.lerp_to_gamma(ACCENT, t));
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    painter.circle_filled(pos2(x, rect.center().y), 8.5, Color32::WHITE);
    response
}

/// A full-width row: label on the left, switch on the right.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            switch(ui, on, label)
        })
        .inner
    })
    .inner
}

/// Label and value above a full-width slider.
pub fn slider(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    label: &str,
    format: impl Fn(f32) -> String,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format(*value)).color(MUTED));
        });
    });
    ui.spacing_mut().slider_width = ui.available_width();
    ui.add(
        egui::Slider::new(value, range)
            .show_value(false)
            .trailing_fill(true),
    );
}

pub fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

/// Equal-width segmented control.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, current: &mut T, options: &[(T, &str)]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), CARD);
    let width = rect.width() / options.len() as f32;
    for (i, &(value, label)) in options.iter().enumerate() {
        let min = pos2(rect.left() + width * i as f32, rect.top());
        let cell = Rect::from_min_size(min, vec2(width, rect.height())).shrink(3.0);
        let response = ui.interact(cell, ui.id().with(label), Sense::click());
        if response.clicked() {
            *current = value;
        }
        let selected = *current == value;
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, label)
        });
        if selected || response.hovered() {
            let fill = if selected { TRACK } else { CARD_HOVER };
            ui.painter().rect_filled(cell, CornerRadius::same(8), fill);
        }
        ui.painter().text(
            cell.center(),
            egui::Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.5),
            if selected { TEXT } else { MUTED },
        );
    }
}

/// A selectable tile for one keyboard switch, with a dot in its stem colour.
pub fn switch_tile(ui: &mut Ui, width: f32, name: &str, dot: Color32, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 40.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, name));
    let fill = if selected {
        CARD.lerp_to_gamma(ACCENT, 0.18)
    } else if response.hovered() {
        CARD_HOVER
    } else {
        CARD
    };
    let border = if selected {
        ACCENT
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(10),
        fill,
        Stroke::new(1.5, border),
        StrokeKind::Inside,
    );
    painter.circle_filled(pos2(rect.left() + 17.0, rect.center().y), 5.0, dot);
    painter.text(
        pos2(rect.left() + 31.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.5),
        TEXT,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Roughly the colour of each switch's stem or housing.
pub fn stem_color(id: &str) -> Color32 {
    let (r, g, b) = match id {
        "alpaca" => (240, 170, 185),
        "blackink" | "mxblack" => (105, 105, 112),
        "cream" => (240, 228, 196),
        "redink" => (225, 75, 70),
        "turquoise" => (64, 205, 195),
        "holypanda" => (245, 150, 60),
        "mxbrown" => (160, 108, 70),
        "topre" => (170, 140, 220),
        "bluealps" | "mxblue" => (70, 140, 235),
        "boxnavy" => (65, 85, 160),
        "buckling" => (190, 195, 200),
        _ => (146, 146, 156),
    };
    Color32::from_rgb(r, g, b)
}
