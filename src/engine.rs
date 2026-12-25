//! Turns key events into sounds according to the current settings.

use crate::{
    audio::{Audio, Voice},
    config::{self, Settings},
    keys::{self, KeyEvent},
    sounds::{KeyKind, Pack, Sound},
};
use std::{
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

type Listener = Box<dyn Fn() + Send + Sync>;

struct State {
    settings: Settings,
    pack: Arc<Pack>,
}

pub struct Engine {
    state: Mutex<State>,
    audio: Audio,
    random: AtomicU64,
    listener: OnceLock<Listener>,
}

impl Engine {
    pub fn new(mut settings: Settings) -> Arc<Self> {
        let pack = Pack::load(&settings.switch).unwrap_or_else(|e| {
            eprintln!("clackski: {e}; using the default switch");
            settings.switch = Settings::default().switch;
            Pack::load(&settings.switch).expect("built-in switch loads")
        });
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Arc::new(Self {
            state: Mutex::new(State {
                settings,
                pack: Arc::new(pack),
            }),
            audio: Audio::start(),
            random: AtomicU64::new(seed | 1),
            listener: OnceLock::new(),
        })
    }

    /// Called whenever settings change, from any thread.
    pub fn on_change(&self, listener: impl Fn() + Send + Sync + 'static) {
        let _ = self.listener.set(Box::new(listener));
    }

    pub fn settings(&self) -> Settings {
        self.state.lock().unwrap().settings.clone()
    }

    /// Applies new settings without writing them to disk.
    pub fn apply(&self, mut settings: Settings) {
        let current = self.settings();
        if current == settings {
            return;
        }
        let pack = (current.switch != settings.switch).then(|| Pack::load(&settings.switch));
        {
            let mut state = self.state.lock().unwrap();
            match pack {
                Some(Ok(pack)) => state.pack = Arc::new(pack),
                Some(Err(e)) => {
                    eprintln!("clackski: {e}");
                    settings.switch = state.settings.switch.clone();
                }
                None => {}
            }
            state.settings = settings;
        }
        if let Some(listener) = self.listener.get() {
            listener();
        }
    }

    /// Changes settings and saves them.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings();
        let previous = settings.switch.clone();
        change(&mut settings);
        if settings.switch != previous {
            let chosen = settings.switch.clone();
            settings
                .recent
                .retain(|id| *id != chosen && *id != previous);
            settings.recent.splice(0..0, [chosen, previous]);
            settings.recent.truncate(3);
        }
        let settings = settings.clamped();
        if settings != self.settings() {
            self.apply(settings);
            config::save(&self.settings());
        }
    }

    /// Picks up edits made to the config file by hand or by `clackski set`.
    pub fn watch_config(self: &Arc<Self>) {
        let engine = self.clone();
        thread::spawn(move || {
            let modified = || {
                std::fs::metadata(config::path())
                    .and_then(|m| m.modified())
                    .ok()
            };
            let mut last = modified();
            loop {
                thread::sleep(Duration::from_millis(500));
                let now = modified();
                if now == last {
                    continue;
                }
                last = now;
                match config::read() {
                    Ok(Some(settings)) => engine.apply(settings),
                    Ok(None) => {}
                    Err(e) => eprintln!("clackski: ignoring config change: {e}"),
                }
            }
        });
    }

    pub fn handle(&self, event: KeyEvent) {
        let settings = self.settings();
        if settings.toggle_hotkey && event.is_toggle_hotkey() {
            self.update(|s| s.enabled = !s.enabled);
            return;
        }
        if !settings.enabled
            || (event.repeat && !settings.repeat_sounds)
            || (keys::is_modifier(event.code) && !settings.modifier_sounds)
            || (!event.down && !settings.release_sounds)
        {
            return;
        }
        let key = keys::layout(event.code);
        self.play(key.kind, key.row, key.x, event.down);
    }

    fn play(&self, kind: KeyKind, row: usize, x: f32, down: bool) {
        let (settings, pack) = {
            let state = self.state.lock().unwrap();
            (state.settings.clone(), state.pack.clone())
        };
        let sound: Sound = if down {
            pack.press(kind, row)
        } else {
            pack.release(kind)
        };
        let Some(sample) = sound else { return };

        // Squared so the slider feels even across its range.
        let mut gain = settings.volume * settings.volume;
        if settings.match_loudness {
            gain *= pack.level;
        }
        if !down {
            gain *= settings.release_volume;
        }
        gain *= 1.0 + self.jitter() * settings.volume_variation;
        let (tone_pitch, tone_gain) = settings.tone.pitch_and_gain();
        gain *= tone_gain;
        let pan = (x * 2.0 - 1.0) * settings.stereo_width;
        self.audio.play(Voice {
            sample,
            gain_left: gain * (1.0 - pan).min(1.0),
            gain_right: gain * (1.0 + pan).min(1.0),
            pitch: settings.pitch * tone_pitch * (1.0 + self.jitter() * settings.pitch_variation),
            filter: settings.tone.filter(),
        });
    }

    /// A random value in -1..1 (xorshift).
    fn jitter(&self) -> f32 {
        let mut x = self.random.load(Ordering::Relaxed);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.random.store(x, Ordering::Relaxed);
        (x >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }

    /// Plays a short burst of "typing" so a switch can be auditioned.
    pub fn preview(self: &Arc<Self>) -> thread::JoinHandle<()> {
        let engine = self.clone();
        thread::spawn(move || {
            // key code, gap before the next key in ms
            const KEYS: [(u16, u64); 9] = [
                (4, 110),
                (14, 90),
                (37, 120),
                (37, 100),
                (31, 150),
                (49, 160),
                (13, 100),
                (51, 180),
                (36, 100),
            ];
            for (code, gap) in KEYS {
                let key = keys::layout(code);
                engine.play(key.kind, key.row, key.x, true);
                thread::sleep(Duration::from_millis(70));
                if engine.settings().release_sounds {
                    engine.play(key.kind, key.row, key.x, false);
                }
                thread::sleep(Duration::from_millis(gap));
            }
        })
    }
}
