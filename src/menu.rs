//! What the palette lists: its pages, rows and adjustable settings.

use crate::{
    config::{Settings, Tone},
    sounds::{Feel, SwitchInfo},
    update::Status,
    widgets::Icon,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Home,
    Switches,
    Sound,
    Keys,
    App,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Switches => "Switches",
            Page::Sound => "Sound",
            Page::Keys => "Keys",
            Page::App => "App",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flag {
    Enabled,
    ReleaseSounds,
    ModifierSounds,
    RepeatSounds,
    MatchLoudness,
    Hotkey,
    AutoUpdate,
}

impl Flag {
    pub fn get(self, s: &mut Settings) -> &mut bool {
        match self {
            Flag::Enabled => &mut s.enabled,
            Flag::ReleaseSounds => &mut s.release_sounds,
            Flag::ModifierSounds => &mut s.modifier_sounds,
            Flag::RepeatSounds => &mut s.repeat_sounds,
            Flag::MatchLoudness => &mut s.match_loudness,
            Flag::Hotkey => &mut s.toggle_hotkey,
            Flag::AutoUpdate => &mut s.auto_update_check,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Volume,
    Pitch,
    Stereo,
    ReleaseVolume,
    PitchVariation,
    VolumeVariation,
}

impl Level {
    pub fn get(self, s: &mut Settings) -> &mut f32 {
        match self {
            Level::Volume => &mut s.volume,
            Level::Pitch => &mut s.pitch,
            Level::Stereo => &mut s.stereo_width,
            Level::ReleaseVolume => &mut s.release_volume,
            Level::PitchVariation => &mut s.pitch_variation,
            Level::VolumeVariation => &mut s.volume_variation,
        }
    }

    /// Lowest, highest, and how far one arrow press moves.
    pub fn range(self) -> (f32, f32, f32) {
        match self {
            Level::Volume | Level::Stereo | Level::ReleaseVolume => (0.0, 1.0, 0.05),
            Level::Pitch => (0.5, 1.6, 0.05),
            Level::PitchVariation => (0.0, 0.2, 0.01),
            Level::VolumeVariation => (0.0, 0.5, 0.02),
        }
    }

    pub fn format(self, v: f32) -> String {
        match self {
            Level::Pitch => format!("{v:.2}×"),
            _ => format!("{:.0}%", v * 100.0),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    Permission,
    Switch(String),
    Go(Page),
    Toggle(Flag),
    Slide(Level),
    Tone(Tone),
    Login,
    Update,
    ReleaseNotes,
    Preview,
    OpenFolder,
    Credits,
    Reset,
    Quit,
}

pub struct Item {
    pub icon: Icon,
    pub label: String,
    pub action: Action,
}

pub struct Section {
    pub title: Option<String>,
    /// Shows a "Clear" button beside the title.
    pub clearable: bool,
    pub items: Vec<Item>,
}

fn item(icon: Icon, label: impl Into<String>, action: Action) -> Item {
    Item {
        icon,
        label: label.into(),
        action,
    }
}

fn section(title: Option<&str>, items: Vec<Item>) -> Section {
    Section {
        title: title.map(Into::into),
        clearable: false,
        items,
    }
}

fn switch_item(info: &SwitchInfo) -> Item {
    item(Icon::Switch, &info.name, Action::Switch(info.id.clone()))
}

fn switch_sections(switches: &[SwitchInfo]) -> Vec<Section> {
    Feel::ALL
        .into_iter()
        .map(|feel| {
            let items = switches.iter().filter(|i| i.feel == feel).map(switch_item);
            section(Some(feel.label()), items.collect())
        })
        .filter(|s| !s.items.is_empty())
        .collect()
}

fn sound_items() -> Vec<Item> {
    use Level::*;
    vec![
        item(Icon::Volume, "Volume", Action::Slide(Volume)),
        item(Icon::Wave, "Pitch", Action::Slide(Pitch)),
        item(Icon::Wave, "Stereo width", Action::Slide(Stereo)),
        item(Icon::Wave, "Pitch variation", Action::Slide(PitchVariation)),
        item(
            Icon::Wave,
            "Volume variation",
            Action::Slide(VolumeVariation),
        ),
        item(
            Icon::Volume,
            "Even out loudness",
            Action::Toggle(Flag::MatchLoudness),
        ),
    ]
}

fn tone_items() -> Vec<Item> {
    Tone::ALL
        .into_iter()
        .map(|t| item(Icon::Wave, t.label(), Action::Tone(t)))
        .collect()
}

fn key_items() -> Vec<Item> {
    vec![
        item(
            Icon::Keyboard,
            "Key release sounds",
            Action::Toggle(Flag::ReleaseSounds),
        ),
        item(
            Icon::Volume,
            "Release volume",
            Action::Slide(Level::ReleaseVolume),
        ),
        item(
            Icon::Keyboard,
            "Modifier key sounds",
            Action::Toggle(Flag::ModifierSounds),
        ),
        item(
            Icon::Keyboard,
            "Sound on key repeat",
            Action::Toggle(Flag::RepeatSounds),
        ),
    ]
}

fn update_items(update: &Status) -> Vec<Item> {
    let mut items = vec![item(Icon::Reset, update.label(), Action::Update)];
    if let Status::Available(version) = update {
        let label = format!("What's new in {version}");
        items.push(item(Icon::Folder, label, Action::ReleaseNotes));
    }
    items
}

fn app_items() -> Vec<Item> {
    vec![
        item(
            Icon::Keyboard,
            "Mute shortcut ⌃⌥⌘K",
            Action::Toggle(Flag::Hotkey),
        ),
        item(Icon::Power, "Open at login", Action::Login),
        item(
            Icon::Reset,
            "Check for updates automatically",
            Action::Toggle(Flag::AutoUpdate),
        ),
        item(Icon::Folder, "Open settings folder", Action::OpenFolder),
        item(Icon::Reset, "Reset to defaults", Action::Reset),
        item(Icon::Folder, "Sound credits", Action::Credits),
        item(Icon::Power, "Quit Clackski", Action::Quit),
    ]
}

/// The rows to show. A search looks through every page at once.
pub fn sections(
    page: Page,
    query: &str,
    settings: &Settings,
    switches: &[SwitchInfo],
    listening: bool,
    update: &Status,
) -> Vec<Section> {
    let enabled = || item(Icon::Power, "Sounds", Action::Toggle(Flag::Enabled));
    let preview = || item(Icon::Play, "Play a preview", Action::Preview);
    let query = query.trim().to_lowercase();
    if !query.is_empty() {
        let mut all = switch_sections(switches);
        let mut commands = vec![enabled(), preview()];
        commands.extend(tone_items());
        commands.extend(sound_items());
        commands.extend(key_items());
        commands.extend(app_items());
        commands.extend(update_items(update));
        all.push(section(Some("Settings"), commands));
        for s in &mut all {
            let title = s.title.clone().unwrap_or_default().to_lowercase();
            s.items
                .retain(|i| i.label.to_lowercase().contains(&query) || title.contains(&query));
        }
        all.retain(|s| !s.items.is_empty());
        return all;
    }

    match page {
        Page::Home => {
            let mut out = Vec::new();
            if !listening {
                let ask = item(Icon::Lock, "Allow keyboard access", Action::Permission);
                out.push(section(None, vec![ask]));
            }
            let recent: Vec<Item> = settings
                .recent
                .iter()
                .filter_map(|id| switches.iter().find(|i| &i.id == id))
                .take(3)
                .map(switch_item)
                .collect();
            let mut top = Vec::new();
            if !recent.is_empty() {
                out.push(Section {
                    title: Some("Recent".into()),
                    clearable: true,
                    items: recent,
                });
            }
            top.push(enabled());
            out.push(section(None, top));
            out.push(section(
                None,
                vec![
                    item(Icon::Switch, "Choose switch", Action::Go(Page::Switches)),
                    item(Icon::Volume, "Volume", Action::Slide(Level::Volume)),
                    item(Icon::Wave, "Sound", Action::Go(Page::Sound)),
                    item(Icon::Keyboard, "Keys", Action::Go(Page::Keys)),
                    item(Icon::Gear, "App", Action::Go(Page::App)),
                    preview(),
                ],
            ));
            out
        }
        Page::Switches => switch_sections(switches),
        Page::Sound => vec![
            section(Some("Tone"), tone_items()),
            section(Some("Sound"), sound_items()),
        ],
        Page::Keys => vec![section(Some("Keys"), key_items())],
        Page::App => vec![section(Some("App"), app_items())],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sounds;

    fn labels(page: Page, query: &str) -> Vec<String> {
        let update = Status::Idle;
        let settings = Settings::default();
        sections(page, query, &settings, &sounds::list(), true, &update)
            .into_iter()
            .flat_map(|s| s.items)
            .map(|i| i.label)
            .collect()
    }

    #[test]
    fn search_reaches_every_page() {
        assert!(labels(Page::Home, "topre").contains(&"Topre".into()));
        assert!(labels(Page::Home, "login").contains(&"Open at login".into()));
        assert!(labels(Page::Keys, "clicky").contains(&"Cherry MX Blue".into()));
        assert!(labels(Page::Home, "zzzz").is_empty());
        assert!(labels(Page::Home, "creamy").contains(&"Creamy".into()));
    }

    #[test]
    fn switch_page_lists_them_all() {
        assert!(labels(Page::Switches, "").len() >= 13);
    }
}
