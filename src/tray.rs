//! The menu bar item: quick toggle, switch picker, settings, quit.

use crate::{
    config::Settings,
    engine::Engine,
    sounds::{Feel, SwitchInfo},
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
const VOLUMES: [u8; 4] = [25, 50, 75, 100];

pub struct Tray {
    icon: TrayIcon,
    enabled: CheckMenuItem,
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
        menu.append_items(&[
            &enabled,
            &PredefinedMenuItem::separator(),
            &submenu,
            &volume_menu,
            &MenuItem::with_id(PREVIEW, "Play a preview", true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(OPEN, "Open Clackski", true, None),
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
            .with_icon_templated(keyboard_icon()?)
            .with_tooltip("Clackski")
            .build()?;
        Ok(Self {
            icon,
            enabled,
            switches: items,
            volumes,
        })
    }

    pub fn sync(&self, settings: &Settings) {
        self.enabled.set_checked(settings.enabled);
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

/// A little keyboard. As a template image, macOS colours it to suit the bar.
fn keyboard_icon() -> Result<Icon, tray_icon::BadIcon> {
    const W: u32 = 44;
    const H: u32 = 32;
    let inside = |x: u32, y: u32, left: u32, top: u32, w: u32, h: u32| {
        (left..left + w).contains(&x) && (top..top + h).contains(&y)
    };
    let mut pixels = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let body =
                inside(x, y, 2, 4, 40, 24) && !(!(4..40).contains(&x) && !(6..26).contains(&y));
            let small_keys = (0..5)
                .any(|i| inside(x, y, 7 + i * 7, 9, 4, 4) || inside(x, y, 7 + i * 7, 15, 4, 4));
            let space = inside(x, y, 13, 21, 18, 4);
            let alpha = if body && !small_keys && !space {
                255
            } else {
                0
            };
            pixels.extend([0, 0, 0, alpha]);
        }
    }
    Icon::from_rgba(pixels, W, H)
}
