//! User settings, stored as TOML so they can also be edited by hand.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

/// A character laid over whichever switch is selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    #[default]
    Natural,
    Creamy,
    Thocky,
    Clacky,
}

impl Tone {
    pub const ALL: [Tone; 4] = [Tone::Natural, Tone::Creamy, Tone::Thocky, Tone::Clacky];

    pub fn label(self) -> &'static str {
        match self {
            Tone::Natural => "Natural",
            Tone::Creamy => "Creamy",
            Tone::Thocky => "Thocky",
            Tone::Clacky => "Clacky",
        }
    }

    /// Filter corner in Hz, and how far to move toward the filtered sound.
    /// Positive softens the highs; negative brings them forward.
    pub fn filter(self) -> (f32, f32) {
        match self {
            Tone::Natural => (0.0, 0.0),
            Tone::Creamy => (3800.0, 0.85),
            Tone::Thocky => (1500.0, 0.9),
            Tone::Clacky => (2500.0, -0.7),
        }
    }

    /// Pitch and gain that go with the filter.
    pub fn pitch_and_gain(self) -> (f32, f32) {
        match self {
            Tone::Natural => (1.0, 1.0),
            Tone::Creamy => (0.95, 1.15),
            Tone::Thocky => (0.84, 1.5),
            Tone::Clacky => (1.07, 0.9),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub switch: String,
    pub tone: Tone,
    /// Master volume, 0..=1.
    pub volume: f32,
    pub release_sounds: bool,
    /// Volume of the key-up sound relative to the key-down sound, 0..=1.
    pub release_volume: f32,
    /// Shift, control, option, command, fn and caps lock.
    pub modifier_sounds: bool,
    /// Keep clacking while a held key auto-repeats.
    pub repeat_sounds: bool,
    /// 1.0 is as recorded. Lower is deeper, higher is brighter.
    pub pitch: f32,
    /// Random pitch change per keystroke, so repeats don't sound identical.
    pub pitch_variation: f32,
    pub volume_variation: f32,
    /// 0 is mono. 1 pans hard left/right by key position.
    pub stereo_width: f32,
    /// Level the switches so changing switch doesn't jump in volume.
    pub match_loudness: bool,
    /// Control+Option+Command+K mutes and unmutes.
    pub toggle_hotkey: bool,
    /// Look for new versions on GitHub.
    pub auto_update_check: bool,
    /// A version answered with "Later", so it isn't announced again.
    pub dismissed_update: String,
    /// Recently chosen switches, newest first.
    pub recent: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            switch: "cream".into(),
            tone: Tone::Natural,
            volume: 0.6,
            release_sounds: true,
            release_volume: 0.7,
            modifier_sounds: true,
            repeat_sounds: false,
            pitch: 1.0,
            pitch_variation: 0.04,
            volume_variation: 0.1,
            stereo_width: 0.3,
            match_loudness: true,
            toggle_hotkey: true,
            auto_update_check: true,
            dismissed_update: String::new(),
            recent: Vec::new(),
        }
    }
}

impl Settings {
    pub fn clamped(mut self) -> Self {
        let fix = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { lo };
        self.volume = fix(self.volume, 0.0, 1.0);
        self.release_volume = fix(self.release_volume, 0.0, 1.0);
        self.pitch = fix(self.pitch, 0.5, 1.6);
        self.pitch_variation = fix(self.pitch_variation, 0.0, 0.2);
        self.volume_variation = fix(self.volume_variation, 0.0, 0.5);
        self.stereo_width = fix(self.stereo_width, 0.0, 1.0);
        self
    }

    /// Sets one field from its text form, as used by `clackski set`.
    pub fn with(&self, key: &str, value: &str) -> Result<Self, String> {
        let mut table = toml::Table::try_from(self).map_err(|e| e.to_string())?;
        let new = match table.get(key) {
            None => return Err(format!("unknown setting '{key}'")),
            Some(toml::Value::Boolean(_)) => match value {
                "true" | "on" | "yes" | "1" => toml::Value::Boolean(true),
                "false" | "off" | "no" | "0" => toml::Value::Boolean(false),
                _ => return Err(format!("'{key}' takes on or off")),
            },
            Some(toml::Value::Float(_)) => toml::Value::Float(
                value
                    .parse()
                    .map_err(|_| format!("'{key}' takes a number"))?,
            ),
            Some(_) => toml::Value::String(value.into()),
        };
        table.insert(key.into(), new);
        let settings: Settings = table
            .try_into()
            .map_err(|e: toml::de::Error| e.to_string())?;
        Ok(settings.clamped())
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("settings always serialize")
    }
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CLACKSKI_HOME") {
        return dir.into();
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("clackski")
}

pub fn path() -> PathBuf {
    data_dir().join("config.toml")
}

pub fn packs_dir() -> PathBuf {
    data_dir().join("packs")
}

/// Reads the config file. `Ok(None)` means there isn't one yet.
pub fn read() -> Result<Option<Settings>, String> {
    match fs::read_to_string(path()) {
        Ok(text) => toml::from_str::<Settings>(&text)
            .map(|s| Some(s.clamped()))
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Loads the settings, creating the file on first run. A file that can't be
/// parsed is copied aside so that a later save doesn't destroy it.
pub fn load() -> Settings {
    let _ = fs::create_dir_all(packs_dir());
    match read() {
        Ok(Some(s)) => s,
        Ok(None) => {
            let s = Settings::default();
            save(&s);
            s
        }
        Err(e) => {
            let backup = path().with_extension("toml.bad");
            let _ = fs::copy(path(), &backup);
            eprintln!(
                "clackski: could not read config, using defaults (copy kept at {}): {e}",
                backup.display()
            );
            Settings::default()
        }
    }
}

pub fn save(settings: &Settings) {
    let write = || -> io::Result<()> {
        fs::create_dir_all(data_dir())?;
        let tmp = path().with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, settings.to_toml())?;
        fs::rename(tmp, path())
    };
    if let Err(e) = write() {
        eprintln!("clackski: could not save settings: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_fills_missing_fields() {
        let s = Settings::default();
        assert_eq!(toml::from_str::<Settings>(&s.to_toml()).unwrap(), s);
        let partial: Settings = toml::from_str("switch = \"mxblue\"").unwrap();
        assert_eq!(partial.switch, "mxblue");
        assert_eq!(partial.volume, s.volume);
    }

    #[test]
    fn set_parses_by_type_and_clamps() {
        let s = Settings::default();
        assert_eq!(s.with("volume", "9").unwrap().volume, 1.0);
        assert!(!s.with("release_sounds", "off").unwrap().release_sounds);
        assert_eq!(s.with("switch", "topre").unwrap().switch, "topre");
        assert_eq!(s.with("tone", "creamy").unwrap().tone, Tone::Creamy);
        assert!(s.with("tone", "soggy").is_err());
        assert!(s.with("nope", "1").is_err());
        assert!(s.with("volume", "loud").is_err());
    }
}
