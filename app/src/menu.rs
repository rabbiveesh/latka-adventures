//! The title and the level select, as the JS game drew them (`web/latka.js` before the Bevy
//! port): a 384x224 pixel canvas redrawn every frame (the night sky, the lit menorah, LATKA
//! ADVENTURES, the bouncing latke; the cards in a 4x2 grid, each with its picture, a lock, a tick,
//! NEW! and MAZEL TOV! after a clear), shown as one sprite.

use crate::canvas::{Canvas, H, Rgba, W, c};
use crate::font::GLYPHS;
use crate::levels::LEVELS;
use crate::temple_view::poly;

pub const COLS: usize = 4;
pub const CW: f32 = 82.0;
pub const CH: f32 = 60.0;
const X0: f32 = (W as f32 - COLS as f32 * CW - 3.0 * 8.0) / 2.0;
const Y0: f32 = 46.0;

/// A card's top-left.
pub fn card_at(i: usize) -> (f32, f32) {
    (X0 + (i % COLS) as f32 * (CW + 8.0), Y0 + (i / COLS) as f32 * (CH + 10.0))
}

/// The card under screen point (x, y).
pub fn card_under(x: f32, y: f32) -> Option<usize> {
    (0..LEVELS.len()).find(|&i| {
        let (cx, cy) = card_at(i);
        x >= cx && x < cx + CW && y >= cy && y < cy + CH
    })
}

/// What the screens need to know.
pub struct Look<'a> {
    pub t: f32,
    pub sel: usize,
    pub started: bool,
    pub cheer: f32,
    pub just_opened: Option<usize>,
    pub open: &'a dyn Fn(usize) -> bool,
    pub cleared: &'a dyn Fn(usize) -> bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Center,
    Right,
}

/// The font at `size` (a multiple of 8), its baseline at y.
fn glyphs(cv: &mut Canvas, s: &str, x: f32, y: f32, k: f32, col: Rgba) {
    let top = y - 8.0 * k;
    for (n, ch) in s.chars().enumerate() {
        let i = ch as u32;
        if !(32..127).contains(&i) {
            continue;
        }
        for (row, bits) in GLYPHS[(i - 32) as usize].iter().enumerate() {
            for b in 0..8 {
                if bits & (0x80 >> b) != 0 {
                    cv.fill_rect(x + (n as f32 * 8.0 + b as f32) * k, top + row as f32 * k, k, k, col);
                }
            }
        }
    }
}

/// The JS's `text`: a dark shadow a pixel down-right, then the words.
fn text(cv: &mut Canvas, s: &str, x: f32, y: f32, size: f32, col: &str, align: Align, a: f32) {
    let k = size / 8.0;
    let w = s.chars().count() as f32 * 8.0 * k;
    let x = match align {
        Align::Left => x,
        Align::Center => x - w / 2.0,
        Align::Right => x - w,
    }
    .round();
    glyphs(cv, s, x + 1.0, y + 1.0, k, c("#1a1030").alpha(a));
    glyphs(cv, s, x, y, k, c(col).alpha(a));
}

/// A stroked arc of radius r, `width` wide, from angle a0 to a1 (canvas angles: y down).
fn arc(cv: &mut Canvas, x: f32, y: f32, r: f32, a0: f32, a1: f32, width: f32, col: Rgba) {
    let n = (r + width) as i32 + 1;
    for yy in -n..=n {
        for xx in -n..=n {
            let (dx, dy) = (xx as f32 + 0.5, yy as f32 + 0.5);
            let d = (dx * dx + dy * dy).sqrt();
            let mut a = dy.atan2(dx);
            if a < 0.0 {
                a += std::f32::consts::TAU;
            }
            if (d - r).abs() <= width / 2.0 && a >= a0 - 0.02 && a <= a1 + 0.02 {
                cv.fill_rect((x + xx as f32).floor(), (y + yy as f32).floor(), 1.0, 1.0, col);
            }
        }
    }
}

/// Points along a quadratic curve.
fn quad(pts: &mut Vec<(f32, f32)>, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) {
    for i in 1..=12 {
        let u = i as f32 / 12.0;
        let (a, b, d) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
        pts.push((a * p0.0 + b * p1.0 + d * p2.0, a * p0.1 + b * p1.1 + d * p2.1));
    }
}

/// The title's latke, `s` times as big.
fn latke(cv: &mut Canvas, x: f32, y: f32, s: f32) {
    let (x, y) = (x.round(), y.round());
    let r = |cv: &mut Canvas, a: f32, b: f32, w: f32, h: f32, col: &str| cv.fill_rect(x + a * s, y + b * s, w * s, h * s, c(col));
    cv.ellipse(x, y, 13.0 * s, 8.0 * s, 0.0, c("#8a4a14"));
    cv.ellipse(x, y - s, 12.0 * s, 7.0 * s, 0.0, c("#d9a441"));
    for (a, b) in [(-7.0, -3.0), (5.0, -4.0), (-2.0, 3.0), (8.0, 2.0), (-9.0, 2.0), (2.0, -1.0)] {
        r(cv, a, b, 2.0, 1.0, "#b5762a");
    }
    r(cv, -5.0, -4.0, 4.0, 4.0, "#ffffff");
    r(cv, 2.0, -4.0, 4.0, 4.0, "#ffffff");
    r(cv, -3.0, -3.0, 2.0, 2.0, "#1a1020");
    r(cv, 4.0, -3.0, 2.0, 2.0, "#1a1020");
    r(cv, -2.0, 2.0, 5.0, 1.0, "#6e2f0a");
    r(cv, -6.0, 7.0, 2.0, 2.0, "#6e3f0f");
    r(cv, 5.0, 7.0, 2.0, 2.0, "#6e3f0f");
}

/// A level's little picture, at alpha `a`.
fn icon(cv: &mut Canvas, id: &str, x: f32, y: f32, a: f32) {
    let k = |s: &str| c(s).alpha(a);
    match id {
        "cheese" => {
            poly(cv, &[(x - 10.0, y + 6.0), (x + 10.0, y + 6.0), (x + 10.0, y - 2.0), (x - 10.0, y + 2.0)], k("#ffd34a"));
            cv.fill_rect(x - 4.0, y + 2.0, 3.0, 2.0, k("#e0a820"));
            cv.fill_rect(x + 4.0, y + 1.0, 2.0, 2.0, k("#e0a820"));
            cv.fill_rect(x - 14.0, y - 8.0, 4.0, 14.0, k("#7a1a3a"));
            cv.fill_rect(x - 13.0, y - 12.0, 2.0, 4.0, k("#7a1a3a"));
        }
        "dreidel" => {
            poly(cv, &[(x - 8.0, y - 6.0), (x + 8.0, y - 6.0), (x + 8.0, y + 2.0), (x, y + 9.0), (x - 8.0, y + 2.0)], k("#4a8ae0"));
            cv.fill_rect(x - 1.0, y - 11.0, 3.0, 5.0, k("#2a5ab0"));
            // a gimel
            for (row, bits) in ["01100", "00010", "00010", "00110", "01010", "10010"].iter().enumerate() {
                for (b, ch) in bits.bytes().enumerate() {
                    if ch == b'1' {
                        cv.fill_rect(x - 3.0 + b as f32, y - 5.0 + row as f32, 1.0, 1.0, k("#ffffff"));
                    }
                }
            }
        }
        "elephant" => {
            let g = k("#8a8aa0");
            cv.ellipse(x - 1.0, y, 11.0, 7.0, 0.0, g);
            cv.circle(x + 9.0, y - 3.0, 6.0, g);
            cv.fill_rect(x + 13.0, y - 2.0, 3.0, 9.0, g);
            for lx in [-8.0, -3.0, 2.0, 6.0] {
                cv.fill_rect(x + lx, y + 5.0, 3.0, 5.0, g);
            }
            cv.fill_rect(x + 11.0, y - 5.0, 2.0, 2.0, k("#ffffff"));
            cv.fill_rect(x - 4.0, y - 11.0, 8.0, 4.0, k("#d9a441"));
        }
        "temple" => {
            cv.ellipse(x, y + 2.0, 7.0, 8.0, 0.0, k("#c88a40"));
            cv.fill_rect(x - 3.0, y - 9.0, 6.0, 5.0, k("#c88a40"));
            cv.fill_rect(x - 4.0, y - 10.0, 8.0, 2.0, k("#e0b060"));
            cv.fill_rect(x - 3.0, y, 6.0, 4.0, k("#ffd84a"));
            cv.fill_rect(x - 1.0, y + 1.0, 2.0, 2.0, k("#c03030"));
        }
        "shamash" => {
            cv.fill_rect(x - 2.0, y - 4.0, 5.0, 14.0, k("#f6f0e0"));
            cv.ellipse(x + 0.5, y - 8.0, 3.0, 5.0, 0.0, k("#ffb53a"));
            cv.fill_rect(x, y - 8.0, 1.0, 3.0, k("#fff3c0"));
        }
        "bars" => {
            let g = k("#ffd84a");
            cv.fill_rect(x - 6.0, y + 2.0, 5.0, 4.0, g);
            cv.fill_rect(x + 4.0, y, 5.0, 4.0, g);
            cv.fill_rect(x - 2.0, y - 10.0, 2.0, 14.0, g);
            cv.fill_rect(x + 8.0, y - 12.0, 2.0, 14.0, g);
            cv.fill_rect(x - 2.0, y - 12.0, 12.0, 3.0, g);
        }
        "donut" => {
            cv.circle(x, y, 10.0, k("#d9a441"));
            // the icing: the top half
            for yy in 0..9 {
                let dy = 9.0 - yy as f32 - 0.5;
                let half = (81.0 - dy * dy).max(0.0).sqrt();
                cv.fill_rect((x - half).round(), y - 1.0 - 9.0 + yy as f32, (half * 2.0).round(), 1.0, k("#f08ab0"));
            }
            cv.circle(x, y - 4.0, 3.0, k("#c03040"));
            for (a_, b) in [(-5.0, -4.0), (5.0, -3.0), (-2.0, -6.0)] {
                cv.fill_rect(x + a_, y + b, 2.0, 1.0, k("#ffffff"));
            }
        }
        "fire" => {
            let mut p = vec![(x, y - 12.0)];
            quad(&mut p, (x, y - 12.0), (x + 11.0, y), (x + 6.0, y + 8.0));
            p.push((x - 6.0, y + 8.0));
            quad(&mut p, (x - 6.0, y + 8.0), (x - 11.0, y), (x, y - 12.0));
            poly(cv, &p, k("#ff6a2a"));
            let mut q = vec![(x, y - 4.0)];
            quad(&mut q, (x, y - 4.0), (x + 6.0, y + 3.0), (x + 3.0, y + 8.0));
            q.push((x - 3.0, y + 8.0));
            quad(&mut q, (x - 3.0, y + 8.0), (x - 6.0, y + 3.0), (x, y - 4.0));
            poly(cv, &q, k("#ffd84a"));
        }
        _ => {}
    }
}

fn lock(cv: &mut Canvas, x: f32, y: f32) {
    arc(cv, x, y - 3.0, 5.0, std::f32::consts::PI, std::f32::consts::TAU, 2.0, c("#8a8aa0"));
    cv.fill_rect(x - 7.0, y - 3.0, 14.0, 11.0, c("#b8a040"));
    cv.fill_rect(x - 1.0, y, 2.0, 5.0, c("#3a2a1a"));
}

fn sky(cv: &mut Canvas, t: f32) {
    let (a, b) = ([0x0c, 0x0b, 0x1d], [0x2a, 0x1a, 0x3a]);
    for y in 0..H {
        let u = y as f32 / (H - 1) as f32;
        let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u).round() as u8;
        cv.fill_rect(0.0, y as f32, W as f32, 1.0, Rgba::rgb(mix(0), mix(1), mix(2)));
    }
    for i in 0..60 {
        let (x, y, s) = ((i * 97) % W, (i * 53) % 150, (i * 7) % 3);
        let col = if (t * 2.0 + x as f32).sin() > 0.6 { "#fff6c0" } else { "#8a88b8" };
        cv.fill_rect(x as f32, y as f32, if s == 0 { 2.0 } else { 1.0 }, 1.0, c(col));
    }
}

pub fn draw_title(cv: &mut Canvas, l: &Look) {
    let t = l.t;
    sky(cv, t);
    // the menorah, all eight lit, behind the title
    let (mx, my) = (W as f32 / 2.0, 190.0);
    let gold = c("#d9b03a");
    cv.fill_rect(mx - 2.0, my - 50.0, 4.0, 50.0, gold);
    cv.fill_rect(mx - 16.0, my - 3.0, 32.0, 3.0, gold);
    for i in 1..=4 {
        arc(cv, mx, my - 50.0, i as f32 * 11.0, 0.0, std::f32::consts::PI, 3.0, gold);
    }
    for i in -4i32..=4 {
        let (lx, ly) = (mx + i as f32 * 11.0, if i == 0 { my - 64.0 } else { my - 56.0 });
        cv.ellipse(lx, ly, 2.5, 4.0 + (t * 8.0 + i as f32).sin(), 0.0, c("#ffb53a"));
    }
    text(cv, "LATKA", W as f32 / 2.0, 46.0, 24.0, "#ffd84a", Align::Center, 1.0);
    text(cv, "ADVENTURES", W as f32 / 2.0, 72.0, 16.0, "#ffb86b", Align::Center, 1.0);
    latke(cv, W as f32 / 2.0 - 70.0, 160.0 - (t * 4.0).sin().abs() * 10.0, 2.0);
    if (t * 2.0).floor() as i32 % 2 == 0 {
        text(cv, if l.started { "TAP OR PRESS A KEY TO PLAY" } else { "TAP OR PRESS A KEY" }, W as f32 / 2.0, 214.0, 8.0, "#ecebf7", Align::Center, 1.0);
    }
}

pub fn draw_select(cv: &mut Canvas, l: &Look) {
    let t = l.t;
    sky(cv, t);
    text(cv, "CHOOSE A LEVEL", W as f32 / 2.0, 22.0, 8.0, "#ffd84a", Align::Center, 1.0);
    let done = (0..LEVELS.len()).filter(|&i| (l.cleared)(i)).count();
    text(cv, &format!("{done}/{}", LEVELS.len()), W as f32 - 10.0, 22.0, 8.0, "#a6a8c8", Align::Right, 1.0);
    for (i, lv) in LEVELS.iter().enumerate() {
        let (x, y) = card_at(i);
        let on = i == l.sel;
        let pulse = if on { (t * 6.0).sin() * 0.5 + 0.5 } else { 0.0 };
        let shut = !(l.open)(i);
        cv.fill_rect(x, y, CW, CH, c(if on { "#3a2a5a" } else { "#221a3a" }));
        if on {
            let b = c("#ffd84a").alpha(0.6 + 0.4 * pulse);
            for (rx, ry, rw, rh) in [(x - 0.5, y - 0.5, CW + 1.0, 2.0), (x - 0.5, y + CH - 1.5, CW + 1.0, 2.0), (x - 0.5, y + 1.5, 2.0, CH - 3.0), (x + CW - 1.5, y + 1.5, 2.0, CH - 3.0)] {
                cv.fill_rect(rx.round(), ry.round(), rw, rh, b);
            }
        } else {
            cv.stroke_rect(x, y, CW, CH, c("#4a3a6a"));
        }
        text(cv, &(i + 1).to_string(), x + 5.0, y + 12.0, 8.0, "#ffd84a", Align::Left, 1.0);
        let bob = if on { -(t * 5.0).sin().abs() * 2.0 } else { 0.0 };
        icon(cv, lv.id, x + CW / 2.0, (y + 26.0 + bob).round(), if shut { 0.25 } else { 1.0 });
        if shut {
            lock(cv, x + CW / 2.0, y + 26.0);
        }
        if l.just_opened == Some(i) && l.cheer > 0.0 {
            text(cv, "NEW!", x + CW - 5.0, y + 12.0, 8.0, "#5ad06a", Align::Right, l.cheer.min(1.0));
        }
        let mut lines: Vec<String> = Vec::new();
        let mut line = String::new();
        for w in lv.name.to_uppercase().split(' ') {
            if format!("{line} {w}").trim().len() > 10 {
                lines.push(line.trim().to_string());
                line = w.to_string();
            } else {
                line = format!("{line} {w}");
            }
        }
        lines.push(line.trim().to_string());
        let ly = y + 47.0;
        if shut {
            text(cv, "? ? ?", x + CW / 2.0, ly, 8.0, "#5a5a7a", Align::Center, 1.0);
        } else {
            let n = lines.len();
            for (k, s) in lines.iter().skip(n.saturating_sub(2)).enumerate() {
                text(cv, s, x + CW / 2.0, ly + k as f32 * 9.0 - if n > 1 { 4.0 } else { 0.0 }, 8.0, "#ecebf7", Align::Center, 1.0);
            }
        }
        if (l.cleared)(i) {
            cv.fill_rect(x + CW - 13.0, y + 5.0, 8.0, 8.0, c("#5ad06a"));
            let k = c("#0c3a14");
            cv.fill_rect(x + CW - 11.0, y + 9.0, 2.0, 2.0, k);
            cv.fill_rect(x + CW - 9.0, y + 10.0, 2.0, 1.0, k);
            cv.fill_rect(x + CW - 8.0, y + 7.0, 2.0, 3.0, k);
        }
    }
    let lv = &LEVELS[l.sel];
    let blurb = if (l.open)(l.sel) { lv.blurb } else { "Clear the level before to open it." };
    text(cv, blurb, W as f32 / 2.0, 196.0, 8.0, "#a6a8c8", Align::Center, 1.0);
    text(cv, "< > ^ v choose   ENTER play", W as f32 / 2.0, 214.0, 8.0, "#6a6a9a", Align::Center, 1.0);
    if l.cheer > 0.0 {
        text(cv, "MAZEL TOV!", W as f32 / 2.0, (36.0 + (t * 9.0).sin() * 2.0).round(), 8.0, "#5ad06a", Align::Center, l.cheer.min(1.0));
    }
}
