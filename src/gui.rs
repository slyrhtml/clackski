//! Settings window and menu bar item.

use crate::{
    config::{self, Settings},
    engine::Engine,
    keyboard, login,
    sounds::{self, Feel, SwitchInfo},
    tray::Tray,
    widgets::{self, ACCENT, GOOD, MUTED, percent},
};
use eframe::egui::{self, Margin, RichText};
use std::{sync::Arc, time::Duration};
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};

pub fn run(engine: Arc<Engine>, hidden: bool) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Clackski")
            .with_inner_size([440.0, 700.0])
            .with_min_inner_size([400.0, 480.0])
            .with_active(!hidden),
        // Live in the menu bar, not the Dock.
        event_loop_builder: Some(Box::new(|builder| {
            builder.with_activation_policy(ActivationPolicy::Accessory);
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Clackski",
        options,
        Box::new(move |cc| {
            widgets::install(&cc.egui_ctx);
            let ctx = cc.egui_ctx.clone();
            engine.on_change(move || ctx.request_repaint());
            let switches = sounds::list();
            let tray = Tray::new(&engine, &switches, &cc.egui_ctx)
                .inspect_err(|e| eprintln!("clackski: no menu bar item: {e}"))
                .ok();
            Ok(Box::new(App {
                // Without a menu bar item a hidden window couldn't be reopened.
                hide_on_start: hidden && tray.is_some(),
                engine,
                switches,
                tray,
                login: login::is_enabled(),
                error: None,
                scratch: String::new(),
                tab: Tab::Switches,
            }))
        }),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Switches,
    Sound,
    Behavior,
}

struct App {
    engine: Arc<Engine>,
    switches: Vec<SwitchInfo>,
    tray: Option<Tray>,
    hide_on_start: bool,
    login: bool,
    error: Option<String>,
    /// The "try it" box. Never saved.
    scratch: String,
    tab: Tab,
}

impl eframe::App for App {
    /// Runs even while the window is hidden.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.hide_on_start) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        // Closing the window keeps the app running in the menu bar.
        if self.tray.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if let Some(tray) = &self.tray {
            tray.sync(&self.engine.settings());
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // So the permission banner clears on its own.
        if !keyboard::is_listening() {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
        let before = self.engine.settings();
        let mut s = before.clone();
        let mut preview = false;
        let frame = |top, bottom| {
            egui::Frame::new()
                .fill(widgets::BACKGROUND)
                .inner_margin(Margin {
                    left: 18,
                    right: 18,
                    top,
                    bottom,
                })
        };

        egui::Panel::top("header")
            .frame(frame(14, 8))
            .show_separator_line(false)
            .show_inside(ui, |ui| self.header(ui, &mut s));
        egui::Panel::bottom("try")
            .frame(frame(8, 14))
            .show_separator_line(false)
            .show_inside(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.scratch)
                        .hint_text("Type here to try it")
                        .margin(Margin::symmetric(12, 9))
                        .desired_width(f32::INFINITY),
                );
            });
        egui::CentralPanel::default()
            .frame(frame(0, 0))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| match self.tab {
                        Tab::Switches => preview = self.switches_tab(ui, &mut s),
                        Tab::Sound => sound_tab(ui, &mut s),
                        Tab::Behavior => self.behavior_tab(ui, &mut s),
                    });
            });

        // Only write when a control here changed something, so this never
        // overwrites a change that came from the menu bar or the file.
        if s != before {
            self.engine.update(|current| *current = s);
        }
        // After saving, so the preview uses the new choice.
        if preview {
            self.engine.preview();
        }
    }
}

impl App {
    fn header(&mut self, ui: &mut egui::Ui, s: &mut Settings) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new("Clackski").size(22.0).strong());
                let (color, status) = if !keyboard::is_listening() {
                    (ACCENT, "Waiting for keyboard access")
                } else if s.enabled {
                    (GOOD, "Listening to your keyboard")
                } else {
                    (MUTED, "Muted")
                };
                ui.label(RichText::new(status).small().color(color));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::switch(ui, &mut s.enabled, "Sounds on");
            });
        });
        if !keyboard::is_listening() {
            permission_banner(ui);
        }
        ui.add_space(4.0);
        widgets::slider(ui, &mut s.volume, 0.0..=1.0, "Volume", percent);
        ui.add_space(4.0);
        widgets::tabs(
            ui,
            &mut self.tab,
            &[
                (Tab::Switches, "Switches"),
                (Tab::Sound, "Sound"),
                (Tab::Behavior, "Behavior"),
            ],
        );
    }

    /// Returns true when the chosen switch should be played.
    fn switches_tab(&mut self, ui: &mut egui::Ui, s: &mut Settings) -> bool {
        let mut preview = false;
        let gap = ui.spacing().item_spacing.x;
        let width = (ui.available_width() - gap) / 2.0;
        for feel in Feel::ALL {
            let group: Vec<_> = self.switches.iter().filter(|i| i.feel == feel).collect();
            if group.is_empty() {
                continue;
            }
            ui.add_space(4.0);
            ui.label(RichText::new(feel.label()).small().strong().color(MUTED));
            for pair in group.chunks(2) {
                ui.horizontal(|ui| {
                    for info in pair {
                        let color = widgets::stem_color(&info.id);
                        let selected = s.switch == info.id;
                        if widgets::switch_tile(ui, width, &info.name, color, selected).clicked() {
                            s.switch = info.id.clone();
                            preview = true;
                        }
                    }
                });
            }
        }
        preview
    }

    fn behavior_tab(&mut self, ui: &mut egui::Ui, s: &mut Settings) {
        widgets::card(ui, "Keys", |ui| {
            widgets::toggle(ui, &mut s.release_sounds, "Key release sounds");
            ui.add_enabled_ui(s.release_sounds, |ui| {
                widgets::slider(
                    ui,
                    &mut s.release_volume,
                    0.0..=1.0,
                    "Release volume",
                    percent,
                );
            });
            widgets::toggle(ui, &mut s.modifier_sounds, "Modifier keys make sound");
            widgets::toggle(ui, &mut s.repeat_sounds, "Sound while a key repeats");
        });
        widgets::card(ui, "App", |ui| {
            widgets::toggle(
                ui,
                &mut s.toggle_hotkey,
                "Mute shortcut (⌘ + Ctrl + Option + K)",
            );
            if widgets::toggle(ui, &mut self.login, "Open at login").changed() {
                self.error = login::set_enabled(self.login).err().map(|e| e.to_string());
                self.login = login::is_enabled();
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Open settings folder").clicked() {
                let _ = std::process::Command::new("open")
                    .arg(config::data_dir())
                    .spawn();
            }
            if ui.button("Reset to defaults").clicked() {
                *s = Settings::default();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Quit").clicked() {
                    std::process::exit(0);
                }
            });
        });
    }
}

fn sound_tab(ui: &mut egui::Ui, s: &mut Settings) {
    widgets::card(ui, "Tone", |ui| {
        widgets::slider(ui, &mut s.pitch, 0.5..=1.6, "Pitch", |v| format!("{v:.2}×"));
        widgets::slider(ui, &mut s.stereo_width, 0.0..=1.0, "Stereo width", percent);
        widgets::toggle(
            ui,
            &mut s.match_loudness,
            "Even out loudness between switches",
        );
    });
    widgets::card(ui, "Natural variation", |ui| {
        widgets::slider(ui, &mut s.pitch_variation, 0.0..=0.2, "Pitch", percent);
        widgets::slider(ui, &mut s.volume_variation, 0.0..=0.5, "Volume", percent);
    });
}

fn permission_banner(ui: &mut egui::Ui) {
    widgets::card(ui, "Permission needed", |ui| {
        ui.label("Turn on Clackski under Input Monitoring, then quit and reopen it.");
        if ui.button("Open Input Monitoring settings").clicked() {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
                .spawn();
        }
    });
}
