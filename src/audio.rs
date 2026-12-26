//! A small low-latency mixer. Every keystroke is a "voice" mixed into the
//! output, so fast typing overlaps naturally.

use crate::sounds::Sample;
use cpal::{
    BufferSize, ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig,
    SupportedBufferSize,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender},
    },
    thread,
    time::Duration,
};

const MAX_VOICES: usize = 48;
/// How long without a keystroke before the output stream is stopped.
const IDLE: Duration = Duration::from_secs(30);

pub struct Voice {
    pub sample: Arc<Sample>,
    pub gain_left: f32,
    pub gain_right: f32,
    /// Playback speed; 1.0 is as recorded.
    pub pitch: f32,
    /// One-pole filter: corner frequency and mix, as in `Tone::filter`.
    pub filter: (f32, f32),
}

struct Playing {
    voice: Voice,
    position: f64,
    /// The filter's running low-passed value.
    low: f32,
}

#[derive(Default)]
pub struct Mixer {
    playing: Vec<Playing>,
}

impl Mixer {
    fn add(&mut self, voice: Voice) {
        if self.playing.len() >= MAX_VOICES {
            self.playing.remove(0);
        }
        self.playing.push(Playing {
            voice,
            position: 0.0,
            low: 0.0,
        });
    }

    /// Returns the next stereo frame at the given output rate.
    fn next(&mut self, out_rate: u32) -> (f32, f32) {
        let (mut left, mut right) = (0.0, 0.0);
        self.playing.retain_mut(|p| {
            let data = &p.voice.sample.data;
            let i = p.position as usize;
            if i >= data.len() {
                return false;
            }
            let t = p.position.fract() as f32;
            let next = data.get(i + 1).copied().unwrap_or(0.0);
            let mut value = data[i] + (next - data[i]) * t;
            let (corner, mix) = p.voice.filter;
            if mix != 0.0 {
                let step = 1.0 - (-std::f32::consts::TAU * corner / out_rate as f32).exp();
                p.low += step * (value - p.low);
                value += mix * (p.low - value);
            }
            left += value * p.voice.gain_left;
            right += value * p.voice.gain_right;
            p.position += p.voice.sample.rate as f64 / out_rate as f64 * p.voice.pitch as f64;
            true
        });
        (soft_clip(left), soft_clip(right))
    }
}

/// Transparent below 0.8, then eases toward 1.0 instead of crackling.
fn soft_clip(v: f32) -> f32 {
    let a = v.abs();
    if a <= 0.8 {
        v
    } else {
        v.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh())
    }
}

enum Message {
    Play(Voice),
    Rebuild,
}

#[derive(Clone)]
pub struct Audio {
    tx: Sender<Message>,
}

impl Audio {
    /// Starts the audio thread, which owns the output stream and reopens it
    /// if the device changes.
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel();
        let errors = tx.clone();
        thread::Builder::new()
            .name("audio".into())
            .spawn(move || run(rx, errors))
            .expect("spawn audio thread");
        Self { tx }
    }

    pub fn play(&self, voice: Voice) {
        let _ = self.tx.send(Message::Play(voice));
    }
}

fn run(rx: Receiver<Message>, errors: Sender<Message>) {
    let mut output: Option<(cpal::Stream, SyncSender<Voice>)> = None;
    let mut paused = false;
    loop {
        if output.is_none() {
            match open(errors.clone()) {
                Ok(o) => {
                    output = Some(o);
                    paused = false;
                }
                Err(e) => eprintln!("clackski: audio output unavailable: {e}"),
            }
        }
        // With no device, wake up periodically to try again.
        let wait = match &output {
            None => Duration::from_secs(2),
            Some(_) if paused => Duration::from_secs(3600),
            Some(_) => IDLE,
        };
        match rx.recv_timeout(wait) {
            Ok(Message::Play(voice)) => {
                if let Some((stream, voices)) = &output {
                    // Drop the keystroke rather than queue it up to play late.
                    // Queued before resuming, so the first callback has it.
                    let _ = voices.try_send(voice);
                    if paused {
                        match stream.play() {
                            Ok(()) => paused = false,
                            Err(e) => {
                                eprintln!("clackski: could not resume audio: {e}");
                                output = None;
                            }
                        }
                    }
                }
            }
            Ok(Message::Rebuild) => {
                output = None;
                thread::sleep(Duration::from_millis(200));
                // Several errors can arrive for one device change.
                while rx.try_recv().is_ok() {}
            }
            // A running stream keeps the Mac from sleeping, even when silent.
            Err(RecvTimeoutError::Timeout) => {
                if let Some((stream, _)) = &output
                    && !paused
                {
                    match stream.pause() {
                        Ok(()) => paused = true,
                        Err(e) => eprintln!("clackski: could not pause audio: {e}"),
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn open(errors: Sender<Message>) -> Result<(cpal::Stream, SyncSender<Voice>), String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let mut config: StreamConfig = supported.config();
    // About 3 ms at 48 kHz, within what the device allows.
    if let SupportedBufferSize::Range { min, max } = *supported.buffer_size() {
        config.buffer_size = BufferSize::Fixed(128.clamp(min, max));
    }
    match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, errors),
        SampleFormat::I16 => build::<i16>(&device, config, errors),
        SampleFormat::I32 => build::<i32>(&device, config, errors),
        other => Err(format!("unsupported sample format {other}")),
    }
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    errors: Sender<Message>,
) -> Result<(cpal::Stream, SyncSender<Voice>), String> {
    let (tx, rx) = mpsc::sync_channel::<Voice>(64);
    let mut mixer = Mixer {
        playing: Vec::with_capacity(MAX_VOICES),
    };
    let channels = config.channels as usize;
    let rate = config.sample_rate;
    let stream = device
        .build_output_stream(
            config,
            move |out: &mut [T], _| {
                while let Ok(voice) = rx.try_recv() {
                    mixer.add(voice);
                }
                for frame in out.chunks_mut(channels) {
                    let (left, right) = mixer.next(rate);
                    match frame {
                        [mono] => *mono = T::from_sample((left + right) * 0.5),
                        [l, r, rest @ ..] => {
                            *l = T::from_sample(left);
                            *r = T::from_sample(right);
                            rest.fill(T::from_sample(0.0));
                        }
                        [] => {}
                    }
                }
            },
            move |error| {
                if matches!(
                    error.kind(),
                    ErrorKind::DeviceChanged
                        | ErrorKind::DeviceNotAvailable
                        | ErrorKind::StreamInvalidated
                ) {
                    let _ = errors.send(Message::Rebuild);
                }
            },
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, tx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voices_mix_pan_and_finish() {
        let sample = Arc::new(Sample {
            data: vec![0.25; 4],
            rate: 48_000,
        });
        let mut mixer = Mixer::default();
        for _ in 0..2 {
            mixer.add(Voice {
                sample: sample.clone(),
                gain_left: 1.0,
                gain_right: 0.5,
                pitch: 1.0,
                filter: (0.0, 0.0),
            });
        }
        assert_eq!(mixer.next(48_000), (0.5, 0.25));
        for _ in 0..4 {
            mixer.next(48_000);
        }
        assert!(mixer.playing.is_empty());
        assert!(soft_clip(5.0) <= 1.0 && soft_clip(-5.0) >= -1.0);
    }
}
