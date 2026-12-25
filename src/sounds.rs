//! Switch recordings: the built-in set plus any user packs on disk.

use crate::config;
use include_dir::{Dir, include_dir};
use std::{fs, io::Cursor, path::Path, sync::Arc};
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream,
    meta::MetadataOptions, probe::Hint,
};

static BUILTIN: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets/sounds");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feel {
    Linear,
    Tactile,
    Clicky,
    Custom,
}

impl Feel {
    pub const ALL: [Feel; 4] = [Feel::Linear, Feel::Tactile, Feel::Clicky, Feel::Custom];

    pub fn label(self) -> &'static str {
        match self {
            Feel::Linear => "Linear",
            Feel::Tactile => "Tactile",
            Feel::Clicky => "Clicky",
            Feel::Custom => "Your packs",
        }
    }
}

const NAMES: &[(&str, &str, Feel)] = &[
    ("alpaca", "Alpaca", Feel::Linear),
    ("blackink", "Gateron Black Ink", Feel::Linear),
    ("cream", "NovelKeys Cream", Feel::Linear),
    ("mxblack", "Cherry MX Black", Feel::Linear),
    ("redink", "Gateron Red Ink", Feel::Linear),
    ("turquoise", "Turquoise Tealios", Feel::Linear),
    ("mxblack-abs", "Cherry MX Black ABS", Feel::Linear),
    ("mxblack-pbt", "Cherry MX Black PBT", Feel::Linear),
    ("mxred", "Cherry MX Red", Feel::Linear),
    ("holypanda", "Holy Panda", Feel::Tactile),
    ("mxbrown", "Cherry MX Brown", Feel::Tactile),
    ("topre", "Topre", Feel::Tactile),
    ("toprepurple", "Topre Purple Hybrid", Feel::Tactile),
    ("mxbrown-abs", "Cherry MX Brown ABS", Feel::Tactile),
    ("mxbrown-pbt", "Cherry MX Brown PBT", Feel::Tactile),
    ("oreo", "Everglide Oreo", Feel::Tactile),
    ("crystalpurple", "Everglide Crystal Purple", Feel::Tactile),
    ("bluealps", "SKCM Blue Alps", Feel::Clicky),
    ("boxnavy", "Kailh Box Navy", Feel::Clicky),
    ("buckling", "Buckling Spring", Feel::Clicky),
    ("mxblue", "Cherry MX Blue", Feel::Clicky),
    ("mxblue-abs", "Cherry MX Blue ABS", Feel::Clicky),
    ("mxblue-pbt", "Cherry MX Blue PBT", Feel::Clicky),
];

#[derive(Clone, Debug)]
pub struct SwitchInfo {
    pub id: String,
    pub name: String,
    pub feel: Feel,
}

/// Every selectable switch. A user pack with a built-in name replaces it.
pub fn list() -> Vec<SwitchInfo> {
    let mut out: Vec<SwitchInfo> = NAMES
        .iter()
        .map(|&(id, name, feel)| SwitchInfo {
            id: id.into(),
            name: name.into(),
            feel,
        })
        .collect();
    if let Ok(entries) = fs::read_dir(config::packs_dir()) {
        let mut custom: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().join("press").is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| !out.iter().any(|s| &s.id == n))
            .collect();
        custom.sort();
        out.extend(custom.into_iter().map(|id| SwitchInfo {
            name: id.clone(),
            id,
            feel: Feel::Custom,
        }));
    }
    out
}

/// Mono audio at its recorded sample rate.
pub struct Sample {
    pub data: Vec<f32>,
    pub rate: u32,
}

pub type Sound = Option<Arc<Sample>>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KeyKind {
    Generic,
    Space,
    Enter,
    Backspace,
}

#[derive(Default)]
pub struct Pack {
    /// One sound per keyboard row, top to bottom.
    rows: [Sound; 5],
    space: Sound,
    enter: Sound,
    backspace: Sound,
    release: Sound,
    release_space: Sound,
    release_enter: Sound,
    release_backspace: Sound,
    /// Gain that brings this pack to a common level.
    pub level: f32,
}

impl Pack {
    pub fn load(id: &str) -> Result<Self, String> {
        let custom = config::packs_dir().join(id);
        let custom = custom.join("press").is_dir().then_some(custom);
        if custom.is_none() && BUILTIN.get_dir(id).is_none() {
            return Err(format!("no switch called '{id}'"));
        }
        let get = |part: &str, name: &str| -> Sound {
            let (bytes, ext) = read_file(custom.as_deref(), id, part, name)?;
            match decode(bytes, ext) {
                Ok(s) => Some(Arc::new(s)),
                Err(e) => {
                    eprintln!("clackski: skipping {id}/{part}/{name}: {e}");
                    None
                }
            }
        };
        let mut pack = Pack {
            rows: std::array::from_fn(|i| get("press", &format!("GENERIC_R{i}"))),
            space: get("press", "SPACE"),
            enter: get("press", "ENTER"),
            backspace: get("press", "BACKSPACE"),
            release: get("release", "GENERIC"),
            release_space: get("release", "SPACE"),
            release_enter: get("release", "ENTER"),
            release_backspace: get("release", "BACKSPACE"),
            level: 1.0,
        };
        // A custom pack may supply just one generic press sound.
        let fallback =
            get("press", "GENERIC").or_else(|| pack.rows.iter().flatten().next().cloned());
        for row in &mut pack.rows {
            if row.is_none() {
                *row = fallback.clone();
            }
        }
        if pack.rows[0].is_none() {
            return Err(format!("'{id}' has no press sounds"));
        }
        let peaks: Vec<f32> = pack.rows.iter().flatten().map(|s| peak(&s.data)).collect();
        let mean = peaks.iter().sum::<f32>() / peaks.len() as f32;
        pack.level = (0.6 / mean.max(0.001)).clamp(0.3, 12.0);
        Ok(pack)
    }

    pub fn press(&self, kind: KeyKind, row: usize) -> Sound {
        let special = match kind {
            KeyKind::Generic => &None,
            KeyKind::Space => &self.space,
            KeyKind::Enter => &self.enter,
            KeyKind::Backspace => &self.backspace,
        };
        special.clone().or_else(|| self.rows[row.min(4)].clone())
    }

    pub fn release(&self, kind: KeyKind) -> Sound {
        let special = match kind {
            KeyKind::Generic => &None,
            KeyKind::Space => &self.release_space,
            KeyKind::Enter => &self.release_enter,
            KeyKind::Backspace => &self.release_backspace,
        };
        special.clone().or_else(|| self.release.clone())
    }
}

fn read_file(
    custom: Option<&Path>,
    id: &str,
    part: &str,
    name: &str,
) -> Option<(Vec<u8>, &'static str)> {
    for ext in ["wav", "mp3", "ogg", "flac"] {
        let file = format!("{name}.{ext}");
        let bytes = match custom {
            Some(dir) => fs::read(dir.join(part).join(&file)).ok(),
            None => BUILTIN
                .get_file(format!("{id}/{part}/{file}"))
                .map(|f| f.contents().to_vec()),
        };
        if let Some(bytes) = bytes {
            return Some((bytes, ext));
        }
    }
    None
}

fn peak(data: &[f32]) -> f32 {
    data.iter().fold(0.0, |m, v| m.max(v.abs()))
}

fn decode(bytes: Vec<u8>, ext: &str) -> Result<Sample, String> {
    let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(ext);
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let mut format = symphonia::default::get_probe()
        .format(&hint, stream, &options, &MetadataOptions::default())
        .map_err(|e| e.to_string())?
        .format;
    let track = format.default_track().ok_or("no audio track")?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| e.to_string())?;

    let mut data = Vec::new();
    let mut rate = 0;
    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = decoder.decode(&packet).map_err(|e| e.to_string())?;
        let spec = *decoded.spec();
        rate = spec.rate;
        let channels = spec.channels.count();
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        data.extend(
            buffer
                .samples()
                .chunks(channels)
                .map(|f| f.iter().sum::<f32>() / channels as f32),
        );
        // Keystrokes are short; this stops a stray song in a pack eating memory.
        if data.len() > rate as usize * 5 {
            break;
        }
    }
    trim_leading_silence(&mut data, rate);
    if data.is_empty() || rate == 0 {
        return Err("no audio".into());
    }
    Ok(Sample { data, rate })
}

/// Leading silence is heard as input lag, so cut it down to about 1 ms.
fn trim_leading_silence(data: &mut Vec<f32>, rate: u32) {
    let threshold = peak(data) * 0.04;
    if let Some(start) = data.iter().position(|v| v.abs() > threshold) {
        data.drain(..start.saturating_sub(rate as usize / 1000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_switch_loads_and_is_prompt() {
        for (id, ..) in NAMES {
            let pack = Pack::load(id).unwrap_or_else(|e| panic!("{id}: {e}"));
            for row in 0..5 {
                let s = pack.press(KeyKind::Generic, row).expect(id);
                assert!(peak(&s.data) > 0.01, "{id} row {row} is silent");
                let limit = peak(&s.data) * 0.04;
                let onset = s.data.iter().position(|v| v.abs() > limit).unwrap();
                assert!(onset <= s.rate as usize / 500, "{id} row {row} starts late");
            }
            assert!(pack.release(KeyKind::Space).is_some(), "{id}");
        }
        assert_eq!(
            BUILTIN.dirs().count(),
            NAMES.len(),
            "sound folder not listed in NAMES"
        );
    }

    #[test]
    fn unknown_switch_is_an_error() {
        assert!(Pack::load("does-not-exist").is_err());
    }
}
