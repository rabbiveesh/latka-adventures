//! What a level is to the app: it updates on the pad and the band's clock in fixed steps, and
//! says when it's won (and when the win card has been tapped away). Its look is a separate view
//! (Bevy entities that follow the level's state).

use adapt_engine::AssistLevers;

use crate::audio::{Heard, Music};
use crate::canvas::Canvas;
use crate::latke::Pad;

/// Something the adaptive engine hears about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LevelEvent {
    Died,
    Checkpoint,
}

pub struct Ctx<'a> {
    pub pad: Pad,
    /// A key or tap went down this frame (cards, starting).
    pub pressed: bool,
    pub heard: Heard,
    pub music: &'a mut Music,
    pub assists: AssistLevers,
    pub events: Vec<LevelEvent>,
}

pub trait Level: Send + Sync + 'static {
    /// The tempo its clock runs at with no band playing.
    fn bpm(&self) -> f64;
    /// The screen's height while it's up (384 wide; most levels 224 tall).
    fn screen_h(&self) -> i32 {
        crate::canvas::H
    }
    /// Its keys and touch zones.
    fn controls(&self) -> crate::latke::Controls {
        crate::latke::Controls::Simple
    }
    /// A dev hook (`?try=<word>`): start somewhere to look at.
    fn try_out(&mut self, _word: &str) {}
    /// Start its band (the music is awake).
    fn start_music(&mut self, music: &mut Music);
    /// R: back to the last checkpoint.
    fn restart(&mut self);
    fn update(&mut self, cx: &mut Ctx, dt: f32);
    /// For its view, which knows the concrete level.
    fn as_any(&self) -> &dyn std::any::Any;
    /// Won, and the card up long enough: a tap goes back to the select (a clear is saved on the win).
    fn done(&self) -> bool;
    fn won(&self) -> bool;
}

/// A tiny xorshift for sparks (the JS's Math.random).
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A spark.
#[derive(Clone, Debug)]
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub t: f32,
    pub c: crate::canvas::Rgba,
}

pub fn update_parts(parts: &mut Vec<Part>, dt: f32) {
    for p in parts.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.vy += 200.0 * dt;
        p.t -= dt;
    }
    parts.retain(|p| p.t > 0.0);
}

/// The JS's flame flicker at time `t` for a flame at x.
pub fn flicker(x: f32, t: f32) -> f32 {
    1.0 + (t * 17.0 + x).sin() * 0.12
}

/// A candle-ish flame (the JS's `flame`), at flicker `f`.
pub fn flame(cv: &mut Canvas, x: f32, y: f32, s: f32, f: f32) {
    use crate::canvas::c;
    cv.ellipse(x, y - 3.0 * s * f, 2.2 * s, 4.0 * s * f, 0.0, c("#ffb53a"));
    cv.ellipse(x, y - 2.2 * s * f, 1.1 * s, 2.2 * s * f, 0.0, c("#fff3c0"));
}

/// Aish's flame (the fire level's `flame`): a red edge round the candle flame, at flicker `f`.
pub fn fire_flame(cv: &mut Canvas, x: f32, y: f32, s: f32, f: f32) {
    use crate::canvas::c;
    cv.ellipse(x, y - 3.4 * s * f, 3.0 * s, 5.0 * s * f, 0.0, c("#e8501a"));
    cv.ellipse(x, y - 3.0 * s * f, 2.2 * s, 4.0 * s * f, 0.0, c("#ffb53a"));
    cv.ellipse(x, y - 2.2 * s * f, 1.1 * s, 2.2 * s * f, 0.0, c("#fff3c0"));
}
