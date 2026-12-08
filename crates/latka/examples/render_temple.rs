//! Render the Temple band on a song draft: `cargo run --release -p latka --example render_temple -- <song> <out.wav> <secs> <heat>`.
//! Prints the sample where each bar starts (`bar N at S`), to cut clips.
use latka::temple::Band;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).unwrap();
    let secs: f32 = a[3].parse().unwrap();
    let heat: u32 = a[4].parse().unwrap();
    let rate = 48000;
    let mut b = Band::with_song(&text, rate, 3, false).ok().expect("song");
    b.set_heat(heat);
    match std::env::var("ANSWERS").as_deref() { Ok("off") => b.set_answers(None, 0.0), Ok(r) => b.set_answers(Some(r.parse().unwrap()), std::env::var("LOUD").map_or(0.16, |l| l.parse().unwrap())), _ => {} }
    b.log_notes(std::env::var("LOGBAR").is_ok());
    let n = (secs * rate as f32) as usize;
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    let mut last = -1.0;
    for k in (0..n).step_by(256) {
        let e = (k + 256).min(n);
        b.fill(&mut l[k..e], &mut r[k..e]);
        let c = b.clock();
        if c[5] != last { last = c[5]; println!("bar {} at {}", c[5], k); }
    }
    if let Ok(bar) = std::env::var("LOGBAR") { let bar: f64 = bar.parse().unwrap(); for n in b.take_log().chunks(5) { if n[1] == bar { println!("ch {} start {:.3} end {:.3} pitch {}", n[0], n[2] / 48000.0, n[3] / 48000.0, n[4]); } } }
    let mut w = Vec::with_capacity(44 + n * 4);
    let data = (n * 4) as u32;
    w.extend(b"RIFF"); w.extend((36 + data).to_le_bytes()); w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(2u16.to_le_bytes());
    w.extend(rate.to_le_bytes()); w.extend((rate * 4).to_le_bytes()); w.extend(4u16.to_le_bytes()); w.extend(16u16.to_le_bytes());
    w.extend(b"data"); w.extend(data.to_le_bytes());
    for i in 0..n { for s in [l[i], r[i]] { w.extend(((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); } }
    std::fs::write(&a[2], w).unwrap();
}
