//! The fire level's band, live: the folk Sevivon on the chip with the big band's horns on
//! N163-style wavetable voices; it heats up as Aish burns the house down (the horns come in,
//! the players let go), and every new fire is a band hit. Veesh's tag opens it (the intro) and
//! closes it (the win): two short written songs played around the tune, each by its own engine,
//! the tune's starting on the intro's last bar line and the tag on the tune's next one.

use bandstand::{
    Frame,
    live::{
        Engine, EngineConfig, Input, SongFile,
        arranger::{Melody, UpperRole},
        chorus::{Call, Chorus, TURNS},
        feel::Feel,
        horns::{Horn, Horns},
        voice::NoteEvent,
    },
};
use wasm_bindgen::prelude::*;

const TUNE: &str = include_str!("../music/sevivon.song");
const INTRO: &str = include_str!("../music/sevivon-intro.song");
const TAG: &str = include_str!("../music/sevivon-tag.song");
/// The tune's signature turnaround: the tag's last two bars (`chorus::TURNS`, "i II7b9 V7").
const SIGNATURE: u8 = 30;
const SUB: usize = 128;

/// Channels: 0 lead 1 piano 2 bass 3 drums 4 tenor 5 bone 6 bari 7 tuba 8 guitar 9 trumpets 10 altos 11 tenors.
fn gains(heat: u32) -> [f32; 12] {
    let h = heat.min(8) as f32 / 8.0;
    let mut g = [1f32; 12];
    g[8] = 2.0 + 2.0 * h;
    // Hotter: the sections come in, trumpets last.
    for ch in [5, 6, 7] { g[ch] = 0.55 + 0.45 * h; }   // the saxes answer from the start
    for ch in [10, 11] { g[ch] = (0.5 + h * 0.5).min(0.9); }   // the trumpets answer too
    g[9] = (h * 2.0 - 1.0).clamp(0.0, 0.9);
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

/// One engine on the timeline: it starts at absolute sample `at` and, once `stop` is set, fades
/// out from there.
struct Part { e: Engine, at: u64, stop: Option<u64> }

const FADE: u64 = 1200;

fn one_shot(text: &str, rate: u32, seed: u32) -> Result<Engine, JsValue> {
    let file = SongFile::parse(text).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let config = EngineConfig { seed: seed as u64, horns: Horns::ALL, drift_bpm: 0.0, ..EngineConfig::default() };
    let mut e = Engine::with_config(&file, rate, config).map_err(|e| JsValue::from_str(&e))?;
    e.tap(true);
    e.post(Input::LevelStart);
    e.post(Input::ForceMelody(Some(Melody::Lead)));
    e.post(Input::ForceFeel(Some(Feel::Swing)));
    // Written out: the whole band on the line, nobody playing with it (at no freedom a one-shot
    // gets no Basie ending of its own either).
    e.post(Input::ForceUpper(Some(UpperRole::Tutti)));
    e.post(Input::SetFreedom { lead: 0.0, comp: 0.0, bass: 0.0, drums: 0.0, dynamics: 0.7 });
    Ok(e)
}

#[wasm_bindgen(js_name = FireBand)]
pub struct Band { parts: Vec<Part>, main: usize, rate: u32, seed: u32, heat: u32, wave: Wavetable, t: u64, buf: Vec<Frame>, log: Vec<f64>, logging: bool, tagged: bool }

/// The tune with Veesh's tag between choruses: each pass plays the 16 bars, then the tag's first
/// four (the held last bar left off, the tune's top is where it lands), then round again.
fn with_tag(tune: &str, tag: &str) -> String {
    fn sections(text: &str) -> Vec<(String, Vec<&str>)> {
        let mut out: Vec<(String, Vec<&str>)> = vec![(String::new(), Vec::new())];
        for line in text.lines() {
            let t = line.trim_start();
            if t.starts_with('[') && t.contains(']') {
                out.push((t[1..t.find(']').unwrap()].to_string(), vec![line]));
            } else {
                out.last_mut().unwrap().1.push(line);
            }
        }
        out
    }
    let tag_secs = sections(tag);
    let tag_bars = |name: &str| -> Vec<String> {
        let lines = &tag_secs.iter().find(|(n, _)| n == name).expect("tag section").1;
        let body: Vec<&str> = lines[1..].iter().map(|l| l.split(';').next().unwrap()).collect();
        body.join(" ").split('|').map(|b| b.trim().to_string()).filter(|b| !b.is_empty()).take(4).collect()
    };
    let mut out = String::new();
    for (name, lines) in sections(tune) {
        let mut lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        if ["chords", "pulse1", "pulse2", "triangle", "noise"].contains(&name.as_str()) {
            let mut bars = tag_bars(&name);
            // the tag's last note ties into its held bar: here it stops at the bar line
            if let Some(last) = bars.last_mut() { *last = last.replace("e2&e1", "e2"); }
            let line = if name == "chords" { format!("| {} |   ; the tag", bars.join(" | ")) } else { format!("{} |   ; the tag", bars.join(" | ")) };
            let at = lines.iter().rposition(|l| !l.trim().is_empty()).map_or(lines.len(), |i| i + 1);
            lines.insert(at, line);
        }
        for l in lines { out.push_str(&l); out.push('\n'); }
    }
    out
}

impl Band {
    fn e(&mut self) -> &mut Engine { &mut self.parts[self.main].e }
    fn gains_to(e: &mut Engine, g: &[f32; 12]) {
        for ch in [4usize, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11] { e.post(Input::SetChannelGain { ch: ch as u8, gain: g[ch] }); }
    }
}

#[wasm_bindgen(js_class = FireBand)]
impl Band {
    /// `intro`: open with the tag (else the tune from the top).
    #[wasm_bindgen(constructor)]
    pub fn new(rate: u32, seed: u32, intro: bool) -> Result<Band, JsValue> {
        let file = SongFile::parse(&with_tag(TUNE, TAG)).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let config = EngineConfig { seed: seed as u64, horns: Horns::ALL, drift_bpm: 0.0, ..EngineConfig::default() };
        let mut e = Engine::with_config(&file, rate, config).map_err(|e| JsValue::from_str(&e))?;
        e.tap(true);
        e.post(Input::LevelStart);
        e.post(Input::ForceMelody(Some(Melody::Lead)));
        e.post(Input::ForceFeel(Some(Feel::Swing)));
        // The horns answer in the staccato's gaps (Veesh 2026-11-26).
        e.post(Input::ForceUpper(Some(UpperRole::Answers)));
        // The tag's turnaround is the performance's: at the tune's own turnarounds (where it fits).
        e.post(Input::ForceTurn(Some(SIGNATURE % TURNS.len() as u8)));
        e.post(Input::ForceSpots(Some(true)));
        let mut parts = Vec::new();
        let mut at = 0;
        if intro {
            let mut i = one_shot(INTRO, rate, seed)?;
            Self::gains_to(&mut i, &gains(8));
            at = i.shape().len;
            parts.push(Part { e: i, at: 0, stop: None });
        }
        parts.push(Part { e, at, stop: None });
        let main = parts.len() - 1;
        let tables = Horn::ALL.map(table);
        let mut b = Band { parts, main, rate, seed, heat: 0, wave: Wavetable { rate: rate as f32, tables, voices: Vec::new(), gains: [0.0; 12] }, t: 0, buf: Vec::new(), log: Vec::new(), logging: false, tagged: false };
        b.set_heat(0);
        Ok(b)
    }

    /// How much Aish has burnt, 0-8: the band heats up.
    pub fn set_heat(&mut self, w: u32) {
        self.heat = w;
        let f = 0.35 + 0.07 * w.min(8) as f32;
        self.e().post(Input::SetFreedom { lead: f, comp: f, bass: f, drums: f, dynamics: 0.3 + 0.06 * w.min(8) as f32 });
        let g = gains(w);
        Self::gains_to(self.e(), &g);
    }

    /// A band hit on the next beat.
    pub fn hit(&mut self) {
        let e = self.e();
        let p = e.beat_clock().position;
        let bpb = e.beat_clock().beats_per_bar as u32;
        let (mut bar, mut beat) = (p.bar, p.beat.floor() as u32 + 1);
        if beat >= bpb { beat = 0; bar += 1; }
        e.post(Input::Hit { bar, beat });
    }

    /// The win: the tune stops at its next bar line and the band plays the tag.
    pub fn end(&mut self) -> Result<(), JsValue> {
        if self.tagged { return Ok(()); }
        self.tagged = true;
        let (t, main_at) = (self.t, self.parts[self.main].at);
        let at = if t < main_at {
            main_at
        } else {
            let c = self.e().beat_clock();
            let left = ((c.beats_per_bar - c.position.beat) * 60.0 / c.bpm as f64 * self.rate as f64).round() as u64;
            t + left.max(1)
        };
        self.parts[self.main].stop = Some(at);
        // The tune's horns already sent stop at the bar line too.
        self.wave.voices.retain(|v| v.e.start < at);
        for v in &mut self.wave.voices { v.e.end = v.e.end.min(at + FADE); }
        let mut e = one_shot(TAG, self.rate, self.seed)?;
        Self::gains_to(&mut e, &gains(8));
        self.parts.push(Part { e, at, stop: None });
        Ok(())
    }

    /// For tests: log every note the band plays (ch, bar, start, end, first pitch), five numbers each.
    pub fn log_notes(&mut self, on: bool) { self.logging = on; }
    pub fn take_log(&mut self) -> Vec<f64> { std::mem::take(&mut self.log) }


    /// The kitchen: a shout chorus.
    pub fn shout(&mut self) {
        let e = self.e();
        e.post(Input::SetFreedom { lead: 0.9, comp: 0.9, bass: 0.9, drums: 0.9, dynamics: 0.8 });
        e.post(Input::ForceUpper(None));
        e.post(Input::ForceChorus(Some(Call { chorus: Chorus::Shout, key_up: false })));
    }

    /// `beat in bar, beats per bar, bpm, 0, samples rendered, bar`: the part sounding now's
    /// (the tune's bars counted on from the intro's; the tag's from a million).
    pub fn clock(&self) -> Vec<f64> {
        let k = self.parts.iter().rposition(|p| p.at <= self.t).unwrap_or(0);
        let c = self.parts[k].e.beat_clock();
        let before: usize = if k > self.main { 1_000_000 } else { self.parts[..k].iter().map(|p| p.e.shape().bars).sum() };
        vec![c.position.beat, c.beats_per_bar, c.bpm as f64, 0.0, self.t as f64, (before as u64 + c.position.bar) as f64]
    }

    pub fn fill(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let mut pos = 0;
        let mut part = Vec::new();
        while pos < n {
            let m = (n - pos).min(SUB);
            self.buf.clear();
            self.buf.resize(m, Frame::ZERO);
            let (t0, t1) = (self.t, self.t + m as u64);
            // The written intro and tag: the whole band, full out (the tune's horns come in with the heat).
            let k = self.parts.iter().rposition(|p| p.at <= t0).unwrap_or(0);
            self.wave.gains = gains(if k == self.main { self.heat } else { 8 });
            for p in &mut self.parts {
                if p.at >= t1 || p.stop.is_some_and(|s| s + FADE <= t0) { continue; }
                let from = p.at.saturating_sub(t0) as usize;
                part.clear();
                part.resize(m - from, Frame::ZERO);
                p.e.fill(&mut part);
                for mut e in p.e.take_tapped() {
                    e.start += p.at;
                    e.end += p.at;
                    if let Some(s) = p.stop { if e.start >= s { continue; } e.end = e.end.min(s + FADE); }
                    if self.logging { self.log.extend([e.ch as f64, e.bar as f64, e.start as f64, e.end as f64, e.sound.notes().first().copied().unwrap_or(0) as f64]); }
                    self.wave.push(e);
                }
                for (i, f) in part.iter().enumerate() {
                    let t = t0 + (from + i) as u64;
                    let g = p.stop.map_or(1.0, |s| if t < s { 1.0 } else { 1.0 - ((t - s) as f32 / FADE as f32).min(1.0) });
                    self.buf[from + i].left += f.left * g;
                    self.buf[from + i].right += f.right * g;
                }
            }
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


#[cfg(test)]
mod tests {
    #[test]
    fn the_tag_goes_between_choruses() {
        let text = super::with_tag(super::TUNE, super::TAG);
        let file = bandstand::live::SongFile::parse(&text).expect("parses");
        let e = bandstand::live::Engine::with_config(&file, 48000, Default::default()).expect("builds");
        assert_eq!(e.shape().bars, 20, "16 bars of tune + 4 of tag");
    }
}
