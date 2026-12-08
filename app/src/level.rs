//! What a level is to the app: it updates on the pad and the band's clock, draws into the
//! canvas, and says when it's won (and when the win card has been tapped away).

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
    /// Start its band (the music is awake).
    fn start_music(&mut self, music: &mut Music);
    /// R: back to the last checkpoint.
    fn restart(&mut self);
    fn update(&mut self, cx: &mut Ctx, dt: f32);
    fn draw(&self, cv: &mut Canvas, heard: &Heard);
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

/// The JS's speech bubble.
pub fn bubble(cv: &mut Canvas, text: &str, x: f32, y: f32) {
    use crate::canvas::{W, c};
    let (ox, oy) = (cv.ox, cv.oy);
    cv.ox = 0.0;
    cv.oy = 0.0;
    let w = (W as f32 - 8.0).min(Canvas::text_width(text) + 10.0);
    let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
    let by = (y - 14.0).max(4.0).round();
    cv.fill_rect(bx, by, w, 14.0, c("#f5f2ff"));
    cv.fill_rect(x.round() - 2.0, by + 14.0, 4.0, 3.0, c("#f5f2ff"));
    cv.text(text, bx + 5.0, by + 3.0, c("#1b1d3a"));
    cv.ox = ox;
    cv.oy = oy;
}

/// The JS's card: a box of centred lines, the first in gold.
pub fn card(cv: &mut Canvas, lines: &[&str]) {
    use crate::canvas::{H, W, c};
    let (ox, oy) = (cv.ox, cv.oy);
    cv.ox = 0.0;
    cv.oy = 0.0;
    cv.fill_rect(40.0, 30.0, W as f32 - 80.0, H as f32 - 60.0, c("#080614d1"));
    cv.stroke_rect(40.0, 30.0, W as f32 - 80.0, H as f32 - 60.0, c("#f0c35a"));
    for (i, l) in lines.iter().enumerate() {
        cv.text_mid(l, W as f32 / 2.0, 44.0 + i as f32 * 15.0, if i == 0 { c("#f0c35a") } else { c("#ecebf7") });
    }
    cv.ox = ox;
    cv.oy = oy;
}

/// A candle-ish flame (the JS's `flame`).
pub fn flame(cv: &mut Canvas, x: f32, y: f32, s: f32, t: f32) {
    use crate::canvas::c;
    let f = 1.0 + (t * 17.0 + x).sin() * 0.12;
    cv.ellipse(x, y - 3.0 * s * f, 2.2 * s, 4.0 * s * f, 0.0, c("#ffb53a"));
    cv.ellipse(x, y - 2.2 * s * f, 1.1 * s, 2.2 * s * f, 0.0, c("#fff3c0"));
}
