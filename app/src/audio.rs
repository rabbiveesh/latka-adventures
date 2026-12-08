//! The music: each level's band (the `latka` crate's, the same bands the JS game played) as one
//! kira sound. The band is built on the audio thread at the device's rate; the game talks to it
//! with closures over a lock-free ring ([`Music::send`]) and reads its clock back ([`Heard`]).
//! With no audio device (headless tests, before the first tap on the web) the clock runs on
//! game time at the level's tempo, so the levels play the same.

use std::any::Any;
use std::sync::{Arc, Mutex};

use bevy::platform::time::Instant;
use bevy::prelude::*;
use kira::sound::{Sound, SoundData};
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, Frame, info::Info};

/// A level's band, as the audio thread sees it.
pub trait Tune: Send + 'static {
    fn fill(&mut self, left: &mut [f32], right: &mut [f32]);
    /// `[beat in bar, beats per bar, bpm, finale, samples, bar, ...]` as the bands' `clock()`.
    fn clock(&self) -> Vec<f64>;
    fn as_any(&mut self) -> &mut dyn Any;
}

type Build = Box<dyn FnOnce(u32) -> Option<Box<dyn Tune>> + Send>;
type Do = Box<dyn FnOnce(&mut dyn Any) + Send>;

enum Command {
    Start(Build),
    Do(Do),
    Stop,
}

#[derive(Clone, Default)]
struct Published {
    clock: Vec<f64>,
    /// Seconds of audio the last block covered (the clock is at its end).
    block: f64,
    at: Option<Instant>,
}

struct BandSound {
    commands: rtrb::Consumer<Command>,
    tune: Option<Box<dyn Tune>>,
    shared: Arc<Mutex<Published>>,
    l: Vec<f32>,
    r: Vec<f32>,
}

impl Sound for BandSound {
    fn process(&mut self, out: &mut [Frame], dt: f64, _info: &Info) {
        while let Ok(c) = self.commands.pop() {
            match c {
                Command::Start(b) => self.tune = b((1.0 / dt).round() as u32),
                Command::Do(f) => {
                    if let Some(t) = &mut self.tune {
                        f(t.as_any());
                    }
                }
                Command::Stop => self.tune = None,
            }
        }
        let n = out.len();
        if self.l.len() < n {
            self.l.resize(n, 0.0);
            self.r.resize(n, 0.0);
        }
        match &mut self.tune {
            Some(t) => {
                t.fill(&mut self.l[..n], &mut self.r[..n]);
                for (i, f) in out.iter_mut().enumerate() {
                    *f = Frame { left: self.l[i] * 0.8, right: self.r[i] * 0.8 };
                }
                if let Ok(mut p) = self.shared.try_lock() {
                    p.clock = t.clock();
                    p.block = n as f64 * dt;
                    p.at = Some(Instant::now());
                }
            }
            None => out.fill(Frame::ZERO),
        }
    }

    fn finished(&self) -> bool {
        self.commands.is_abandoned()
    }
}

struct BandSoundData {
    sound: BandSound,
    handle: (rtrb::Producer<Command>, Arc<Mutex<Published>>),
}

impl SoundData for BandSoundData {
    type Error = ();
    type Handle = (rtrb::Producer<Command>, Arc<Mutex<Published>>);
    fn into_sound(self) -> Result<(Box<dyn Sound>, Self::Handle), Self::Error> {
        Ok((Box::new(self.sound), self.handle))
    }
}

/// The game's side of the music (a non-send resource: the audio manager stays on the main thread).
#[derive(Default)]
pub struct Music {
    manager: Option<AudioManager<DefaultBackend>>,
    tx: Option<rtrb::Producer<Command>>,
    shared: Option<Arc<Mutex<Published>>>,
    /// Tried to open the device (once; the web needs a tap first).
    tried: bool,
    pub muted: bool,
}

impl Music {
    /// Open the audio device (after a key or tap on the web). Quietly stays silent on failure.
    pub fn wake(&mut self) {
        if self.tried {
            return;
        }
        self.tried = true;
        let Ok(mut manager) = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) else { return };
        let (tx, rx) = rtrb::RingBuffer::new(256);
        let shared = Arc::new(Mutex::new(Published::default()));
        let data = BandSoundData {
            sound: BandSound { commands: rx, tune: None, shared: shared.clone(), l: Vec::new(), r: Vec::new() },
            handle: (tx, shared.clone()),
        };
        if let Ok((tx, shared)) = manager.play(data) {
            self.tx = Some(tx);
            self.shared = Some(shared);
            self.manager = Some(manager);
        }
    }

    pub fn playing(&self) -> bool {
        self.tx.is_some()
    }

    /// Start a band (built on the audio thread at the device's rate).
    pub fn start<T: Tune>(&mut self, build: impl FnOnce(u32) -> Option<T> + Send + 'static) {
        if let Some(tx) = &mut self.tx {
            let _ = tx.push(Command::Start(Box::new(move |rate| build(rate).map(|t| Box::new(t) as Box<dyn Tune>))));
        }
    }

    pub fn stop(&mut self) {
        if let Some(tx) = &mut self.tx {
            let _ = tx.push(Command::Stop);
        }
        if let Some(s) = &self.shared && let Ok(mut p) = s.lock() {
            *p = Published::default();
        }
    }

    /// Call the band playing (if it's a `T`).
    pub fn send<T: 'static>(&mut self, f: impl FnOnce(&mut T) + Send + 'static) {
        if let Some(tx) = &mut self.tx {
            let _ = tx.push(Command::Do(Box::new(move |a: &mut dyn Any| {
                if let Some(t) = a.downcast_mut::<T>() {
                    f(t)
                }
            })));
        }
    }

    /// The band's clock as heard now: (bar, beat, beats per bar, bpm, finale), backed off by
    /// what's still in the speaker. None before the band has played a block.
    pub fn heard(&self) -> Option<Heard> {
        let p = self.shared.as_ref()?.lock().ok()?.clone();
        let at = p.at?;
        if p.clock.len() < 6 {
            return None;
        }
        let ahead = (p.block - at.elapsed().as_secs_f64()).max(0.0);
        let (bpb, bpm) = (p.clock[1], p.clock[2]);
        let (mut bar, mut beat) = (p.clock[5], p.clock[0] - ahead * bpm / 60.0);
        while beat < 0.0 {
            beat += bpb;
            bar -= 1.0;
        }
        Some(Heard { bar: bar as i64, beat, bpb, bpm, finale: p.clock[3] > 0.0, raw: p.clock })
    }
}

/// What the band is playing now, as heard.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub bar: i64,
    pub beat: f64,
    pub bpb: f64,
    pub bpm: f64,
    pub finale: bool,
    /// The band's whole clock (levels read their own extra fields).
    pub raw: Vec<f64>,
}

impl Heard {
    /// A clock on game time, `t` seconds in at `bpm` in four (no band playing).
    pub fn fake(t: f64, bpm: f64) -> Heard {
        let b = t * bpm / 60.0;
        Heard { bar: (b / 4.0).floor() as i64, beat: b.rem_euclid(4.0), bpb: 4.0, bpm, finale: false, raw: Vec::new() }
    }
}

/// A fresh seed for a band: each time a level (or the title) starts its music, the band plays it
/// its own way. Taken from how long the game has been up when the music starts (the player's own
/// timing) and a count, through splitmix.
pub fn seed() -> u32 {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering};
    static UP: OnceLock<Instant> = OnceLock::new();
    static N: AtomicU64 = AtomicU64::new(0);
    let up = UP.get_or_init(Instant::now).elapsed().as_nanos() as u64;
    let mut z = up ^ N.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) as u32).max(1)
}
