//! The donut level's band, live: Oy Chanukah on the chip with the big band's horns on
//! N163-style wavetable voices; the low brass gets heavier with every donut, and bounces and
//! broken floors are band hits.

use bandstand::{
    Frame,
    live::{
        Engine, EngineConfig, Input, SongFile,
        arranger::Melody,
        chorus::{Call, Chorus},
        feel::Feel,
        horns::{Horn, Horns},
        voice::NoteEvent,
    },
};
use wasm_bindgen::prelude::*;

const TUNE: &str = include_str!("../music/oy_chanukah.song");
const SUB: usize = 128;

/// Channels: 0 lead 1 piano 2 bass 3 drums 4 tenor 5 bone 6 bari 7 tuba 8 guitar 9 trumpets 10 altos 11 tenors.
fn gains(weight: u32) -> [f32; 12] {
    let w = weight.min(6) as f32;
    let mut g = [1f32; 12];
    g[8] = 4.0;
    for ch in [9, 10, 11] { g[ch] = 0.8; }
    // Heavier: the low brass from a whisper to leaning on it.
    for ch in [5, 6, 7] { g[ch] = 0.15 + 0.22 * w; }
    g[2] = 1.0 + 0.08 * w;
    g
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

#[wasm_bindgen(js_name = DonutBand)]
pub struct Band { e: Engine, wave: Wavetable, t: u64, buf: Vec<Frame> }

#[wasm_bindgen(js_class = DonutBand)]
impl Band {
    #[wasm_bindgen(constructor)]
    pub fn new(rate: u32, seed: u32) -> Result<Band, JsValue> {
        let file = SongFile::parse(TUNE).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let config = EngineConfig { seed: seed as u64, horns: Horns::ALL, drift_bpm: 0.0, ..EngineConfig::default() };
        let mut e = Engine::with_config(&file, rate, config).map_err(|e| JsValue::from_str(&e))?;
        e.tap(true);
        e.post(Input::LevelStart);
        e.post(Input::ForceMelody(Some(Melody::Lead)));
        e.post(Input::ForceFeel(Some(Feel::Swing)));
        e.post(Input::SetFreedom { lead: 0.6, comp: 0.6, bass: 0.6, drums: 0.6, dynamics: 0.5 });
        let tables = Horn::ALL.map(table);
        let mut b = Band { e, wave: Wavetable { rate: rate as f32, tables, voices: Vec::new(), gains: [0.0; 12] }, t: 0, buf: Vec::new() };
        b.set_weight(0);
        Ok(b)
    }

    /// Donuts eaten.
    pub fn set_weight(&mut self, w: u32) {
        let g = gains(w);
        for ch in [4usize, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11] { self.e.post(Input::SetChannelGain { ch: ch as u8, gain: g[ch] }); }
        self.wave.gains = g;
    }

    /// A band hit on the next beat.
    pub fn hit(&mut self) {
        let p = self.e.beat_clock().position;
        let bpb = self.e.beat_clock().beats_per_bar as u32;
        let (mut bar, mut beat) = (p.bar, p.beat.floor() as u32 + 1);
        if beat >= bpb { beat = 0; bar += 1; }
        self.e.post(Input::Hit { bar, beat });
    }

    pub fn end(&mut self) { self.e.post(Input::End); }

    /// The last floor: a shout chorus.
    pub fn shout(&mut self) {
        self.e.post(Input::SetFreedom { lead: 0.9, comp: 0.9, bass: 0.9, drums: 0.9, dynamics: 0.8 });
        self.e.post(Input::ForceChorus(Some(Call { chorus: Chorus::Shout, key_up: false })));
    }

    /// `beat in bar, beats per bar, bpm, 0, samples rendered, bar`.
    pub fn clock(&self) -> Vec<f64> {
        let c = self.e.beat_clock();
        vec![c.position.beat, c.beats_per_bar, c.bpm as f64, 0.0, self.t as f64, c.position.bar as f64]
    }

    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let mut pos = 0;
        while pos < n {
            let m = (n - pos).min(SUB);
            self.buf.clear();
            self.buf.resize(m, Frame::ZERO);
            self.e.fill(&mut self.buf);
            for e in self.e.take_tapped() { self.wave.push(e); }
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
