//! The menu bar item: quick toggle, switch picker, settings, quit.

use crate::{
    config::Settings,
    engine::Engine,
    sounds::{Feel, SwitchInfo},
    update,
};
use eframe::egui;
use std::sync::Arc;
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
};

const ENABLED: &str = "enabled";
const OPEN: &str = "open";
const QUIT: &str = "quit";
const SWITCH: &str = "switch:";
const VOLUME: &str = "volume:";
const PREVIEW: &str = "preview";
const UPDATE: &str = "update";
const VOLUMES: [u8; 4] = [25, 50, 75, 100];

pub struct Tray {
    icon: TrayIcon,
    enabled: CheckMenuItem,
    update: MenuItem,
    switches: Vec<(String, CheckMenuItem)>,
    volumes: Vec<(u8, CheckMenuItem)>,
}

impl Tray {
    pub fn new(
        engine: &Arc<Engine>,
        switches: &[SwitchInfo],
        ctx: &egui::Context,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = engine.settings();
        let menu = Menu::new();
        let enabled = CheckMenuItem::with_id(ENABLED, "Sounds on", true, settings.enabled, None);
        let submenu = Submenu::new("Switch", true);
        let mut items = Vec::new();
        for feel in Feel::ALL {
            let group: Vec<_> = switches.iter().filter(|i| i.feel == feel).collect();
            if group.is_empty() {
                continue;
            }
            if !items.is_empty() {
                submenu.append(&PredefinedMenuItem::separator())?;
            }
            submenu.append(&MenuItem::new(feel.label(), false, None))?;
            for info in group {
                let id = format!("{SWITCH}{}", info.id);
                let checked = info.id == settings.switch;
                let item = CheckMenuItem::with_id(id, &info.name, true, checked, None);
                submenu.append(&item)?;
                items.push((info.id.clone(), item));
            }
        }
        let volume_menu = Submenu::new("Volume", true);
        let mut volumes = Vec::new();
        for level in VOLUMES {
            let id = format!("{VOLUME}{level}");
            let checked = percent_of(&settings) == level;
            let item = CheckMenuItem::with_id(id, format!("{level}%"), true, checked, None);
            volume_menu.append(&item)?;
            volumes.push((level, item));
        }
        let update_item = MenuItem::with_id(UPDATE, update::status().label(), true, None);
        menu.append_items(&[
            &enabled,
            &PredefinedMenuItem::separator(),
            &submenu,
            &volume_menu,
            &MenuItem::with_id(PREVIEW, "Play a preview", true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(OPEN, "Open Clackski", true, None),
            &update_item,
            &MenuItem::with_id(QUIT, "Quit Clackski", true, None),
        ])?;

        let (engine, ctx) = (engine.clone(), ctx.clone());
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            match event.id.as_ref() {
                ENABLED => engine.update(|s| s.enabled = !s.enabled),
                OPEN => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                QUIT => std::process::exit(0),
                UPDATE => update::activate(),
                PREVIEW => {
                    engine.preview();
                }
                id => {
                    if let Some(level) = id.strip_prefix(VOLUME).and_then(|v| v.parse::<u8>().ok())
                    {
                        engine.update(|s| s.volume = f32::from(level) / 100.0);
                        engine.preview();
                    }
                    if let Some(switch) = id.strip_prefix(SWITCH) {
                        engine.update(|s| s.switch = switch.to_string());
                        engine.preview();
                    }
                }
            }
            ctx.request_repaint();
        })));

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon_templated(keycap_icon()?)
            .with_tooltip("Clackski")
            .build()?;
        Ok(Self {
            icon,
            enabled,
            update: update_item,
            switches: items,
            volumes,
        })
    }

    pub fn sync(&self, settings: &Settings) {
        self.enabled.set_checked(settings.enabled);
        self.update.set_text(update::status().label());
        for (id, item) in &self.switches {
            item.set_checked(*id == settings.switch);
        }
        for (level, item) in &self.volumes {
            item.set_checked(percent_of(settings) == *level);
        }
        self.icon
            .set_title(Some(if settings.enabled { "" } else { "off" }));
    }
}

fn percent_of(settings: &Settings) -> u8 {
    (settings.volume * 100.0).round() as u8
}

/// A single keycap seen from the front. As a template image, macOS colours it
/// to suit the menu bar.
fn keycap_icon() -> Result<Icon, tray_icon::BadIcon> {
    Icon::from_rgba(keycap_pixels(), ICON, ICON)
}

const ICON: u32 = 36;

fn keycap_pixels() -> Vec<u8> {
    // Corners of the whole cap and of its top face, clockwise, before rounding.
    const CAP: [(f32, f32); 4] = [(10.0, 7.0), (26.0, 7.0), (31.0, 29.0), (5.0, 29.0)];
    const TOP: [(f32, f32); 4] = [(13.0, 9.0), (23.0, 9.0), (24.5, 19.5), (11.5, 19.5)];

    let mut pixels = Vec::with_capacity((ICON * ICON * 4) as usize);
    for y in 0..ICON {
        for x in 0..ICON {
            // 4×4 samples per pixel smooth the edges.
            let mut covered = 0;
            for sample in 0..16 {
                let point = (
                    x as f32 + (sample % 4) as f32 * 0.25 + 0.125,
                    y as f32 + (sample / 4) as f32 * 0.25 + 0.125,
                );
                let top = distance(point, &TOP);
                // A clear groove around the top face sets it apart from the sides.
                let groove = top > 2.5 && top <= 5.0;
                covered += u32::from(distance(point, &CAP) <= 3.5 && !groove);
            }
            pixels.extend([0, 0, 0, (covered * 255 / 16) as u8]);
        }
    }
    pixels
}

/// How far a point is outside a clockwise convex shape; 0 when inside.
fn distance((px, py): (f32, f32), corners: &[(f32, f32)]) -> f32 {
    let mut inside = true;
    let mut nearest = f32::MAX;
    for (i, &(ax, ay)) in corners.iter().enumerate() {
        let (bx, by) = corners[(i + 1) % corners.len()];
        let (ex, ey) = (bx - ax, by - ay);
        inside &= ex * (py - ay) - ey * (px - ax) >= 0.0;
        let t = (((px - ax) * ex + (py - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        nearest = nearest.min((px - ax - t * ex).hypot(py - ay - t * ey));
    }
    if inside { 0.0 } else { nearest }
}
