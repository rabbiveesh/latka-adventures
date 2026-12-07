//! The shamash level's band, live: the chip with the big band's horns on N163-style
//! wavetable voices (arpeggiated), Maoz Tzur in four, a player added per candle on a bar
//! line; the finale switches to Maoz Tzur in five, a shout chorus, at a bar line.

use bandstand::{
    Frame,
    live::{
        Engine, EngineConfig, Input, SongFile,
        arranger::Melody,
        chorus::{Call, Chorus},
        feel::Feel,
        horns::{Horn, Horns, UpperRole},
        voice::NoteEvent,
    },
};
use wasm_bindgen::prelude::*;

const TUNE: &str = include_str!("../music/maoz_tzur_44.song");
const MAOZ: &str = include_str!("../music/maoz_tzur.song");
const SUB: usize = 128;

#[derive(Clone, Copy, PartialEq)]
struct Plan { gains: [f32; 12], upper: Option<UpperRole>, freedom: f32 }

/// Channels: 0 lead 1 piano 2 bass 3 drums 4 tenor 5 bone 6 bari 7 tuba 8 guitar 9 trumpets 10 altos 11 tenors.
fn big(step: u32) -> Plan {
    let mut g = [0f32; 12];
    g[2] = 1.0;
    g[3] = if step <= 1 { 0.3 } else { 1.0 };
    let mut upper = Some(UpperRole::Tacet);
    if step >= 3 { g[1] = 1.0; }
    if step >= 4 { g[8] = 4.0; }
    if step >= 5 { g[5] = 1.0; g[6] = 1.0; g[7] = 1.0; }
    if step >= 6 { g[10] = 1.0; g[11] = 1.0; upper = Some(UpperRole::Soli); }
    if step >= 7 { g[9] = 1.0; upper = Some(UpperRole::Tutti); }
    if step >= 8 { g[0] = 1.0; g[4] = 1.0; upper = Some(UpperRole::Answers); }
    if step == 0 { g = [0.0; 12]; g[3] = 0.25; }
    // The eighth candle: the lead lets go.
    Plan { gains: g, upper, freedom: if step >= 9 { 0.85 } else { 0.5 } }
}

fn finale_plan() -> Plan {
    let mut g = [1f32; 12];
    g[8] = 4.0;
    Plan { gains: g, upper: None, freedom: 0.8 }
}

struct Deck { e: Engine, plan: Plan, pending: Option<(Plan, u64)> }

impl Deck {
    fn new(text: &str, rate: u32, seed: u64, plan: Plan) -> Result<Deck, String> {
        let file = SongFile::parse(text).map_err(|e| e.to_string())?;
        let config = EngineConfig { seed, horns: Horns::ALL, drift_bpm: 0.0, ..EngineConfig::default() };
        let mut e = Engine::with_config(&file, rate, config)?;
        e.tap(true);
        e.post(Input::LevelStart);
        e.post(Input::ForceMelody(Some(Melody::Lead)));
        e.post(Input::ForceFeel(Some(Feel::Swing)));
        let mut d = Deck { e, plan, pending: None };
        d.roles(&plan);
        d.gains(&plan);
        Ok(d)
    }
    fn roles(&mut self, p: &Plan) {
        let f = p.freedom;
        self.e.post(Input::SetFreedom { lead: f, comp: f, bass: f, drums: f, dynamics: 0.5 });
        self.e.post(Input::ForceUpper(p.upper));
    }
    fn gains(&mut self, p: &Plan) {
        for ch in [4usize, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11] {
            self.e.post(Input::SetChannelGain { ch: ch as u8, gain: p.gains[ch] });
        }
    }
    fn bar(&self) -> u64 { self.e.beat_clock().position.bar }
    fn set_plan(&mut self, next: Plan) {
        let target = self.pending.map_or(self.plan, |(p, _)| p);
        if next == target { return; }
        let roles_change = (next.upper, next.freedom) != (target.upper, target.freedom);
        if roles_change { self.roles(&next); }
        let committed = self.e.state().upcoming.last().map_or(self.bar(), |b| b.slot.index);
        let at = if roles_change { committed + 1 } else { self.bar() + 1 };
        self.pending = Some((next, at));
    }
    fn land(&mut self) -> bool {
        if let Some((p, at)) = self.pending && self.bar() >= at {
            self.gains(&p);
            self.plan = p;
            self.pending = None;
            return true;
        }
        false
    }
}

/// 32-step, 4-bit wavetables (N163-style), one per horn.
fn table(h: Horn) -> [f32; 32] {
    let mut t = [0f32; 32];
    for (i, v) in t.iter_mut().enumerate() {
        let x = i as f32 / 32.0 * std::f32::consts::TAU;
        *v = match h {
            // Brassy: a saw's upper partials, so it reads above the triangle bass it doubles.
            Horn::BassTrombone => (1..=10).map(|k| (k as f32 * x).sin() / (k as f32).powf(0.7)).sum::<f32>(),
            Horn::Tuba => x.sin() + 0.35 * (2.0 * x).sin() + 0.12 * (3.0 * x).sin(),
            // Reedy: a narrow pulse.
            Horn::Bari => (if i < 7 { 1.0 } else { -0.3 }) + 0.2 * (3.0 * x).sin(),
            Horn::Guitar => (1..=9).map(|k| (k as f32 * x).sin() / (k as f32).powf(0.8)).sum::<f32>() + 0.3 * (2.0 * x).cos(),
            Horn::Trumpets => (1..=7).map(|k| (k as f32 * x).sin() / k as f32).sum::<f32>(),
            Horn::Altos => (if i < 10 { 1.0 } else { -0.45 }) + 0.3 * x.sin(),
            Horn::Tenors => (if i < 16 { 0.8 } else { -0.8 }) + 0.4 * (2.0 * x).sin(),
        };
    }
    let m = t.iter().fold(0f32, |m, v| m.max(v.abs()));
    for v in &mut t { *v = ((*v / m * 7.5 + 7.5).round() - 7.5) / 7.5; }
    t
}

struct Voice { e: NoteEvent, h: Horn, phases: [f32; 8], arp_phase: f32 }

struct Wavetable { rate: f32, tables: [[f32; 32]; 7], voices: Vec<Voice>, gains: [f32; 12] }

impl Wavetable {
    fn level(h: Horn) -> (f32, f32) {
        match h {
            Horn::BassTrombone => (0.42, -0.3), Horn::Bari => (0.34, 0.2), Horn::Tuba => (0.26, 0.0),
            Horn::Guitar => (0.32, 0.45), Horn::Trumpets => (0.20, 0.25), Horn::Altos => (0.18, -0.4), Horn::Tenors => (0.18, 0.15),
        }
    }
    fn push(&mut self, e: NoteEvent) {
        if let Some(h) = Horn::from_ch(e.ch) && !e.sound.notes().is_empty() {
            self.voices.push(Voice { e, h, phases: [0.0; 8], arp_phase: 0.0 });
        }
    }
    /// Add samples `t0..t0 + out.len()` into `out` (when `sound`), and drop the voices done.
    fn render(&mut self, out: &mut [Frame], t0: u64, sound: bool, arp: bool) {
        let rel = (0.04 * self.rate) as u64;
        let att = 0.008 * self.rate;
        let step = (self.rate / 30.0) as u64;
        let t1 = t0 + out.len() as u64;
        if sound {
            for v in &mut self.voices {
                let e = &v.e;
                let g = self.gains[e.ch as usize];
                let end = e.end + if e.slur_out { 0 } else { rel };
                if g == 0.0 || e.start >= t1 || end <= t0 { continue; }
                let tab = &self.tables[v.h as usize];
                let (lvl, pan) = Self::level(v.h);
                let amp = lvl * (e.volume as f32 / 15.0 * e.gain).min(1.2) * g;
                let notes = e.sound.notes();
                let per = 1.0 / (notes.len() as f32).sqrt();
                for t in e.start.max(t0)..end.min(t1) {
                    let k = (t - e.start) as f32;
                    let a = if e.tie { 1.0 } else { (k / att).min(1.0) };
                    let tail = if t >= e.end { 1.0 - (t - e.end) as f32 / rel.max(1) as f32 } else { 1.0 };
                    let pluck = if v.h == Horn::Guitar { (-k / (0.2 * self.rate)).exp() } else { 1.0 };
                    let mut s = 0.0;
                    if arp {
                        let n = notes[((t - e.start) / step) as usize % notes.len()];
                        let f = 440.0 * 2f32.powf((n as f32 - 69.0) / 12.0);
                        v.arp_phase = (v.arp_phase + f / self.rate).fract();
                        s = tab[(v.arp_phase * 32.0) as usize % 32];
                    } else {
                        for (p, &n) in v.phases.iter_mut().zip(notes) {
                            let f = 440.0 * 2f32.powf((n as f32 - 69.0) / 12.0);
                            *p = (*p + f / self.rate).fract();
                            s += tab[(*p * 32.0) as usize % 32] * per;
                        }
                    }
                    let x = s * a * tail * pluck * amp;
                    let o = &mut out[(t - t0) as usize];
                    o.left += x * (1.0 - pan).min(1.0);
                    o.right += x * (1.0 + pan).min(1.0);
                }
            }
        }
        self.voices.retain(|v| v.e.end + rel > t1);
    }
}

#[wasm_bindgen(js_name = ShamashBand)]
pub struct Band {
    deck: Deck,
    next: Option<Deck>,
    finale_at: Option<u64>,
    in_finale: bool,
    wave: Wavetable,
    t: u64,
    rate: u32,
    seed: u64,
    buf: Vec<Frame>,
}

#[wasm_bindgen(js_class = ShamashBand)]
impl Band {
    #[wasm_bindgen(constructor)]
    pub fn new(rate: u32, seed: u32) -> Result<Band, JsValue> {
        let err = |e: String| JsValue::from_str(&e);
        let deck = Deck::new(TUNE, rate, seed as u64, big(0)).map_err(err)?;
        let tables = Horn::ALL.map(table);
        let wave = Wavetable { rate: rate as f32, tables, voices: Vec::new(), gains: big(0).gains };
        Ok(Band { deck, next: None, finale_at: None, in_finale: false, wave, t: 0, rate, seed: seed as u64, buf: Vec::new() })
    }

    /// 0: drums alone in the dark; 1: the shamash found (bass + soft drums); 2..=8 a player per candle; 9 the lead lets go.
    pub fn set_step(&mut self, step: u32) {
        if self.in_finale || self.finale_at.is_some() { return; }
        self.deck.set_plan(big(step.min(9)));
    }

    /// Maoz Tzur in five, from the next bar line.
    pub fn finale(&mut self) -> Result<(), JsValue> {
        if self.in_finale || self.finale_at.is_some() { return Ok(()); }
        let mut d = Deck::new(MAOZ, self.rate, self.seed + 1, finale_plan()).map_err(|e| JsValue::from_str(&e))?;
        // In five, a shout chorus: the whole band on the tune.
        d.e.post(Input::ForceChorus(Some(Call { chorus: Chorus::Shout, key_up: false })));
        self.next = Some(d);
        self.finale_at = Some(self.deck.bar() + 1);
        Ok(())
    }

    /// The ending (a last chord).
    pub fn end(&mut self) { self.deck.e.post(Input::End); }

    /// `beat in bar, beats per bar, bpm, finale (0/1), samples rendered, bar` at the end of the last fill.
    pub fn clock(&self) -> Vec<f64> {
        let c = self.deck.e.beat_clock();
        vec![c.position.beat, c.beats_per_bar, c.bpm as f64, if self.in_finale { 1.0 } else { 0.0 }, self.t as f64, c.position.bar as f64]
    }

    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let mut pos = 0;
        while pos < n {
            let m = (n - pos).min(SUB);
            if let Some(at) = self.finale_at && self.deck.bar() >= at && let Some(d) = self.next.take() {
                self.deck = d;
                self.in_finale = true;
                self.finale_at = None;
                self.wave.gains = self.deck.plan.gains;
                self.wave.voices.clear();
            }
            if self.deck.land() { self.wave.gains = self.deck.plan.gains; }
            self.buf.clear();
            self.buf.resize(m, Frame::ZERO);
            self.deck.e.fill(&mut self.buf);
            for e in self.deck.e.take_tapped() { self.wave.push(e); }
            let t0 = self.t;
            self.wave.render(&mut self.buf, t0, true, true);
            for (i, f) in self.buf.iter().enumerate() {
                left[pos + i] = f.left.clamp(-1.0, 1.0);
                right[pos + i] = f.right.clamp(-1.0, 1.0);
            }
            self.t += m as u64;
            pos += m;
        }
    }
}
