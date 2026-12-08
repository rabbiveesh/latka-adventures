//! The Temple level's band: Kankanim (traditional, from Veesh's lead sheet), with the "kan-ka-NIM" answers.
//! band's horns on N163-style wavetable voices, heating up with every Torah scroll found; tune 1 is
//! the wrong cave's Bar Yochai (a stand-in until Veesh sends the real tune). The page makes one Band
//! per tune and fills only the one sounding, so the dreidel tune waits where it stopped.

use bandstand::{
    Frame,
    live::{
        Engine, EngineConfig, Input, SongFile,
        arranger::{Melody, UpperRole},
        chorus::{Call, Chorus},
        feel::Feel,
        horns::{Horn, Horns},
        voice::{NoteEvent, Sound},
    },
};
use wasm_bindgen::prelude::*;

const TUNES: [&str; 2] = [include_str!("../music/kankanim.song"), include_str!("../music/kankanim.song")];
const INTRO: &str = include_str!("../music/temple-tag.song");
const TAG: &str = include_str!("../music/temple-tag.song");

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

/// `loud`: the crowd's answers, at their own level (past the heat's gains).
struct Voice { e: NoteEvent, h: Horn, phases: [f32; 8], arp_phase: f32, loud: Option<f32> }

/// The crowd's "kan-ka-NIM!" on the chorus's long notes (Veesh 2026-12-08): kan on 2, ka the
/// last triplet of 2, NIM a half note on 3, the whole horn line out front. Song bars (0-based)
/// with the chord for kan-ka and for NIM: (root, triad).
const ANSWERS: [(usize, (u8, [u8; 3]), (u8, [u8; 3])); 6] = [
    (17, (56, [63, 68, 72]), (56, [63, 68, 72])),
    (19, (58, [65, 70, 73]), (58, [65, 70, 73])),
    (23, (56, [63, 68, 72]), (51, [63, 67, 70])),
    (25, (56, [63, 68, 72]), (56, [63, 68, 72])),
    (27, (58, [65, 70, 73]), (58, [65, 70, 73])),
    (31, (53, [65, 68, 72]), (53, [65, 68, 72])),
];
/// The answers' rhythm, in beats from the bar line: (start, length, 0 kan-ka's chord | 1 NIM's).
/// 0: kan = two triplet 8ths on 2, ka = the third, NIM on 3 (a half).
/// 1: kan = a dotted triplet 8th (half a beat) on 2, ka = a triplet 8th, a breath, NIM on 3.
const RHYTHMS: [[(f64, f64, usize); 3]; 2] = [
    [(1.0, 2.0 / 3.0, 0), (1.0 + 2.0 / 3.0, 1.0 / 3.0, 0), (2.0, 2.0, 1)],
    [(1.0, 0.5, 0), (1.5, 1.0 / 3.0, 0), (2.0, 2.0, 1)],
];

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
            self.voices.push(Voice { e, h, phases: [0.0; 8], arp_phase: 0.0, loud: None });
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
                let g = if v.loud.is_some() { 1.0 } else { self.gains[e.ch as usize] };
                let end = e.end + if e.slur_out { 0 } else { rel };
                if g == 0.0 || e.start >= t1 || end <= t0 { continue; }
                let tab = &self.tables[v.h as usize];
                let (lvl, pan) = Self::level(v.h);
                let amp = v.loud.unwrap_or(lvl * (e.volume as f32 / 15.0 * e.gain).min(1.2) * g);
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

#[wasm_bindgen(js_name = TempleBand)]
pub struct Band { answers: Option<usize>, answer_loud: f32, answered: Vec<(u64, usize)>, parts: Vec<Part>, main: usize, rate: u32, seed: u32, heat: u32, wave: Wavetable, t: u64, buf: Vec<Frame>, log: Vec<f64>, logging: bool, tagged: bool }

impl Band {
    fn e(&mut self) -> &mut Engine { &mut self.parts[self.main].e }
    fn gains_to(e: &mut Engine, g: &[f32; 12]) {
        for ch in [4usize, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11] { e.post(Input::SetChannelGain { ch: ch as u8, gain: g[ch] }); }
    }
}

#[wasm_bindgen(js_class = TempleBand)]
impl Band {
    /// `intro`: open with the tag (else the tune from the top); `tune`: 0 the dreidel, 1 Bar Yochai.
    #[wasm_bindgen(constructor)]
    pub fn new(rate: u32, seed: u32, intro: bool, tune: u32) -> Result<Band, JsValue> {
        Self::with_song(TUNES[(tune as usize).min(1)], rate, seed, intro)
    }
}

impl Band {
    /// The crowd's answers: `None` off (the engine's own horn answers only), else a [`RHYTHMS`]
    /// index; `loud`: each horn's level in them.
    pub fn set_answers(&mut self, rhythm: Option<usize>, loud: f32) { self.answers = rhythm; self.answer_loud = loud; }

    /// Queue the answer for the bar whose first note `e` is (tapped ahead of playing), once.
    fn answer(&mut self, e: &NoteEvent, spb: f64) {
        let Some(r) = self.answers else { return };
        let song_bar = (e.beat / 4.0).floor() as usize;
        let Some(&(_, kan, nim)) = ANSWERS.iter().find(|a| a.0 == song_bar) else { return };
        let key = (e.loop_start, song_bar);
        if self.answered.contains(&key) { return; }
        self.answered.push(key);
        if self.answered.len() > 16 { self.answered.remove(0); }
        let bar0 = e.loop_start as f64 + song_bar as f64 * 4.0 * spb;
        for &(at, len, which) in &RHYTHMS[r.min(RHYTHMS.len() - 1)] {
            let (root, triad) = if which == 0 { kan } else { nim };
            let start = (bar0 + at * spb).round() as u64;
            let end = (bar0 + (at + len) * spb - 0.06 * spb).round() as u64;
            // Trumpets on top, altos and tenors under, the bone on the root.
            for (ch, n) in [(9u8, triad[2]), (10, triad[1]), (11, triad[0]), (5, root)] {
                let h = Horn::from_ch(ch).unwrap();
                let lvl = if ch == 5 { self.answer_loud * 1.4 } else { self.answer_loud };
                self.wave.voices.push(Voice { e: NoteEvent { ch, start, end, sound: Sound::Note(n), volume: 15, gain: 1.0, tie: false, slur_out: false, ..*e }, h, phases: [0.0; 8], arp_phase: 0.0, loud: Some(lvl) });
            }
        }
    }

    /// [`Band::new`] on any song text (for renders of chart drafts).
    pub fn with_song(text: &str, rate: u32, seed: u32, intro: bool) -> Result<Band, JsValue> {
        let file = SongFile::parse(text).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let config = EngineConfig { seed: seed as u64, horns: Horns::ALL, drift_bpm: 0.0, ..EngineConfig::default() };
        let mut e = Engine::with_config(&file, rate, config).map_err(|e| JsValue::from_str(&e))?;
        e.tap(true);
        e.post(Input::LevelStart);
        e.post(Input::ForceMelody(Some(Melody::Lead)));
        e.post(Input::ForceFeel(Some(Feel::Swing)));
        // The horns answer in the staccato's gaps (Veesh 2026-11-26).
        e.post(Input::ForceUpper(Some(UpperRole::Answers)));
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
        let mut b = Band { answers: Some(0), answer_loud: 0.16, answered: Vec::new(), parts, main, rate, seed, heat: 0, wave: Wavetable { rate: rate as f32, tables, voices: Vec::new(), gains: [0.0; 12] }, t: 0, buf: Vec::new(), log: Vec::new(), logging: false, tagged: false };
        b.set_heat(0);
        Ok(b)
    }
}

#[wasm_bindgen(js_class = TempleBand)]
impl Band {

    /// How many scrolls found, 0-8: the band heats up.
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
            for pi in 0..self.parts.len() {
                let p = &mut self.parts[pi];
                if p.at >= t1 || p.stop.is_some_and(|s| s + FADE <= t0) { continue; }
                let from = p.at.saturating_sub(t0) as usize;
                part.clear();
                part.resize(m - from, Frame::ZERO);
                p.e.fill(&mut part);
                let (at, stop, spb) = (p.at, p.stop, p.e.shape().samples_per_beat);
                let tapped = p.e.take_tapped();
                let main = pi == self.main && self.answers.is_some();
                for mut e in tapped {
                    e.start += at;
                    e.end += at;
                    if let Some(s) = stop { if e.start >= s { continue; } e.end = e.end.min(s + FADE); }
                    if main && stop.is_none() {
                        // The crowd answers: the engine's own horn answers make room.
                        let song_bar = (e.beat / 4.0).floor() as usize;
                        let in_bar = e.beat - song_bar as f64 * 4.0;
                        if ANSWERS.iter().any(|a| a.0 == song_bar) {
                            let mut first = e;
                            first.loop_start += at;
                            self.answer(&first, spb);
                            if in_bar >= 0.9 && Horn::from_ch(e.ch).is_some() { continue; }
                        }
                    }
                    if self.logging { self.log.extend([e.ch as f64, e.bar as f64, e.start as f64, e.end as f64, e.sound.notes().first().copied().unwrap_or(0) as f64]); }
                    self.wave.push(e);
                }
                for (i, f) in part.iter().enumerate() {
                    let t = t0 + (from + i) as u64;
                    let g = stop.map_or(1.0, |s| if t < s { 1.0 } else { 1.0 - ((t - s) as f32 / FADE as f32).min(1.0) });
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
    use super::*;
    #[test]
    fn songs_parse() {
        for s in TUNES.into_iter().chain([TAG]) { SongFile::parse(s).unwrap(); }
        Band::new(48000, 3, false, 0).ok().unwrap();
        Band::new(48000, 3, true, 1).ok().unwrap();
    }
}
