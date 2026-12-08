//! The title's medley (`web/medley.js`, written by `scripts/medley.py`): eight bars of each level
//! tune stitched into one 64-bar song, played as a soli on the Al HaNissim level's band, which
//! lets go more with each level cleared.

use crate::audio::{Music, Tune};

impl Tune for latka::bars::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::bars::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::bars::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

const JS: &str = include_str!("../../web/medley.js");

/// The medley's song text and bar count, read out of `web/medley.js`.
pub fn song() -> Option<(String, u32)> {
    let bars = JS.split("\"bars\": ").nth(1)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    let rest = JS.split("\"text\": \"").nth(1)?;
    let mut out = String::new();
    let mut it = rest.chars();
    while let Some(ch) = it.next() {
        match ch {
            '"' => return Some((out, bars)),
            '\\' => match it.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
}

/// Start the medley, `cleared` levels in (its freedom).
pub fn play(music: &mut Music, cleared: u32) {
    let Some((text, bars)) = song() else { return };
    let seed = crate::audio::seed();
    music.start(move |rate| {
        let mut band = latka::bars::Band::new(rate, seed, &text, (1..=bars).collect()).ok()?;
        band.set_heat(cleared);
        band.set_soli(true);
        Some(band)
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_medley() {
        let (text, bars) = super::song().expect("medley");
        assert_eq!(bars, 64);
        assert!(text.starts_with("[song]\n"), "{}", &text[..40]);
        assert!(text.contains("bpm = 176"));
    }
}
