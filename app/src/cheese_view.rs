//! Wine and Cheese's look, as Bevy entities: the camp by night (stars, moon, hills and far tents
//! in parallax), the ground and tents baked into one layer, the river's ripples, the Yavanim built
//! of rects (marching, dizzy, eating, asleep), Ez the goat, Eliporni on his cushions, the shots,
//! olives, the latke, the HUD, bubbles and cards.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::Playing;
use crate::canvas::{Canvas, H, Rgba, W, c};
use crate::cheese::{BossState, COLS, CheeseLevel, ROWS, State as Phase, TENT, YState};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, bubble_at, card_look, color, flame, rect, sprite, text_w};
use crate::latke::T;

const SPARKS: usize = 160;
const SHOTS: usize = 8;
const OLIVES: usize = 10;
/// Speakers with bubbles: the Yavanim, then Eliporni, then Ez.
const SPEAKERS: usize = 14;
const STARS: usize = 90;

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Star(usize),
    Moon,
    Hills,
    Camp,
    Ripple { x: u8, y: u8, i: u8 },
    Gelt,
    LampFlame(usize),
    Drop(usize),
    Cheese(usize),
    Wine(usize),
    /// Part `k` of Yavan `i`.
    Yv { i: usize, k: Yk },
    BossBody,
    BossHead,
    BossArm,
    BossZ,
    BossWant,
    Moon6(usize),
    Goat,
    GoatQ,
    Shot(usize),
    Olive(usize),
    Body,
    Foot(usize),
    Spark(usize),
    Flash,
    Bubble { s: usize, k: u8 },
    HudCheese,
    HudWine,
    HudCheeseN,
    HudWineN,
    Count,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Yk {
    LegA,
    LegB,
    Tunic,
    Belt,
    Face,
    Helm,
    Helm2,
    Plume,
    EyeA,
    EyeB,
    Mouth,
    Shield,
    Boss,
    Star(u8),
    Cheese,
    Z,
    BigZ,
}

const YKS: [Yk; 19] = [Yk::LegA, Yk::LegB, Yk::Tunic, Yk::Belt, Yk::Face, Yk::Helm, Yk::Helm2, Yk::Plume, Yk::EyeA, Yk::EyeB, Yk::Mouth, Yk::Shield, Yk::Boss, Yk::Star(0), Yk::Star(1), Yk::Star(2), Yk::Cheese, Yk::Z, Yk::BigZ];

const LOOK: CardLook = CardLook { rect: (36.0, 22.0, W as f32 - 72.0, H as f32 - 44.0), bg: "#0e0a1edb", border: "#ffd84a", title: "#ffd84a", text: "#f6eee8", top: 34.0 };

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    cheese: [Handle<Image>; 3],
    wine: Handle<Image>,
    shield: Handle<Image>,
    goat: [Handle<Image>; 3],
    body: [Handle<Image>; 2],
    heads: [Handle<Image>; 5],
    want: [Handle<Image>; 2],
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

fn star(i: usize) -> (f32, f32, usize) {
    (((i * 137) % (COLS * 16)) as f32, ((i * 53) % (7 * 16)) as f32, i % 3)
}

/// A filled triangle, row by row (the cheese's wedge).
fn tri(cv: &mut Canvas, a: (f32, f32), b: (f32, f32), p: (f32, f32), col: Rgba) {
    let (y0, y1) = (a.1.min(b.1).min(p.1), a.1.max(b.1).max(p.1));
    let mut y = y0.floor();
    while y < y1 {
        let yy = y + 0.5;
        let mut xs = Vec::new();
        for (u, v) in [(a, b), (b, p), (p, a)] {
            if (u.1 <= yy && v.1 > yy) || (v.1 <= yy && u.1 > yy) {
                xs.push(u.0 + (yy - u.1) / (v.1 - u.1) * (v.0 - u.0));
            }
        }
        if xs.len() >= 2 {
            let (l, r) = (xs[0].min(xs[1]), xs[0].max(xs[1]));
            cv.fill_rect(l.round(), y, (r - l).round().max(1.0), 1.0, col);
        }
        y += 1.0;
    }
}

/// The JS's `drawCheese` at scale s, its (x, y) at (8, 4) in a 16x10 picture.
fn draw_cheese(cv: &mut Canvas, s: f32) {
    let (x, y) = (8.0, 4.0);
    tri(cv, (x - 6.0 * s, y + 4.0 * s), (x + 6.0 * s, y + 4.0 * s), (x + 6.0 * s, y - 2.0 * s), c("#f2c230"));
    cv.fill_rect(x - 6.0 * s, y + 3.0 * s, 12.0 * s, s.max(1.0), c("#ffe070"));
    cv.fill_rect(x + 2.0 * s, y + s, 2.0 * s, 2.0 * s, c("#c99a10"));
    cv.fill_rect(x - s, y + 2.0 * s, s.max(1.0), s.max(1.0), c("#c99a10"));
}

/// The JS's `drawWine` at scale s around (5, 9) in a 10x16 picture.
fn draw_wine(cv: &mut Canvas, s: f32) {
    let (x, y) = (5.0, 9.0);
    cv.ellipse(x, y + 2.0 * s, 4.0 * s, 5.0 * s, 0.0, c("#5a1030"));
    cv.fill_rect(x - 1.5 * s, y - 7.0 * s, 3.0 * s, 5.0 * s, c("#5a1030"));
    cv.fill_rect(x - 3.0 * s, y + s, 6.0 * s, 2.0 * s, c("#c0305a"));
    cv.fill_rect(x - 1.5 * s, y - 8.0 * s, 3.0 * s, 1.5 * s, c("#d9b070"));
}

fn draw_tile(cv: &mut Canvas, l: &CheeseLevel, x: usize, y: usize) {
    let m = &l.map.0;
    let ch = m[y][x];
    let (px, py) = (x as f32 * T, y as f32 * T);
    match ch {
        b'#' => {
            let dais = x >= 196 && y == 11;
            cv.fill_rect(px, py, T, T, c(if dais { "#7a2a8a" } else { "#8a6a42" }));
            if y > 0 && m[y - 1][x] != b'#' {
                cv.fill_rect(px, py, T, 3.0, c(if dais { "#d9b03a" } else { "#5a8a3a" }));
            } else {
                cv.fill_rect(px + ((x * 7) % 11) as f32, py + ((y * 5) % 9) as f32 + 3.0, 3.0, 2.0, c("#00000026"));
            }
        }
        b's' => {
            cv.fill_rect(px, py, T, T, c("#7a7a8a"));
            cv.fill_rect(px + 1.0, py, T - 2.0, 3.0, c("#9a9aaa"));
        }
        b'h' | b'f' => {
            cv.fill_rect(px, py, T, T, c("#d9b050"));
            let mut i = 1.0;
            while i < T {
                cv.fill_rect(px + i, py, 1.0, T, c("#b08a30"));
                i += 3.0;
            }
            cv.fill_rect(px, py + 5.0, T, 1.0, c("#8a6a20"));
            cv.fill_rect(px, py + 11.0, T, 1.0, c("#8a6a20"));
            if ch == b'h' && y < ROWS - 1 && m[y + 1][x] == b' ' {
                cv.fill_rect(px, py + T - 3.0, T, 3.0, c("#5a3a1a"));
                cv.circle(px + 8.0, py + T + 9.0, 6.0, c("#3a2410"));
                cv.fill_rect(px + 7.0, py + T + 4.0, 2.0, 10.0, c("#8a6a42"));
                cv.fill_rect(px + 3.0, py + T + 8.0, 10.0, 2.0, c("#8a6a42"));
            }
        }
        b'p' => {
            let top = y > 0 && m[y - 1][x] != b'p';
            for i in 0..4 {
                cv.fill_rect(px + i as f32 * 4.0, py + if top { 3.0 } else { 0.0 }, 3.0, T, c("#7a5030"));
            }
            if top {
                for i in 0..4 {
                    cv.fill_rect(px + i as f32 * 4.0 + 1.0, py, 1.0, 3.0, c("#a07040"));
                }
            }
        }
        b'=' => {
            cv.fill_rect(px, py, T, 5.0, c(if x % 2 == 1 { "#e8dcc0" } else { "#c8443a" }));
            cv.fill_rect(px, py + 5.0, T, 1.0, c("#00000033"));
        }
        b'~' => cv.fill_rect(px, py + 3.0, T, T - 3.0, c("#2a4a8a")),
        _ => {}
    }
}

pub fn spawn(l: &CheeseLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    let (ww, wh) = (COLS as i32 * T as i32, ROWS as i32 * T as i32);
    commands.spawn((rect(c("#121636"), ww as f32 + W as f32, H as f32), at(-(W as f32) / 2.0, 0.0, -100.0), WORLD, Scoped));
    for i in 0..STARS {
        let (x, y, _) = star(i);
        commands.spawn((rect(c("#9aa0d0"), 1.0, 1.0), at(x, y, -99.6), WORLD, s(Piece::Star(i))));
    }
    let moon = bake(images, 25, 25, |cv| cv.circle(12.5, 12.5, 12.0, c("#f0ecd0")));
    commands.spawn((sprite(moon), at(0.0, 22.0, -99.5), WORLD, s(Piece::Moon)));
    // the far hills (half speed) and the camp's tents (quarter speed)
    let hills = bake(images, 20 * 120 + 200, 12 * 16, |cv| {
        for k in 0..20 {
            let (hx, ry) = (90.0 + k as f32 * 120.0, 70.0 + (k % 3) as f32 * 14.0);
            for yy in 0..ry as i32 {
                let dy = ry - yy as f32;
                let half = 90.0 * (1.0 - (dy / ry) * (dy / ry)).max(0.0).sqrt();
                cv.fill_rect(hx - half, 192.0 - dy, half * 2.0, 1.0, c("#1c2246"));
            }
        }
    });
    commands.spawn((sprite(hills), at(0.0, 0.0, -99.3), WORLD, s(Piece::Hills)));
    let camp = bake(images, COLS as i32 * 12 + 40, 12 * 16, |cv| {
        let mut x = 60;
        while x < COLS {
            let px = x as f32 * 12.0;
            tri(cv, (px - 30.0, 192.0), (px, 192.0 - 44.0), (px + 30.0, 192.0), c("#2a2a50"));
            x += 13;
        }
    });
    commands.spawn((sprite(camp), at(0.0, 0.0, -99.2), WORLD, s(Piece::Camp)));
    // the big tents, Eliporni's, the tiles, the lamp posts
    let ground = bake(images, ww, wh, |cv| {
        for &(a, b, r) in &l.tents {
            let (x0, x1, top) = (a as f32 * T, (b + 1) as f32 * T, r as f32 * T + 4.0);
            tri(cv, (x0 - 4.0, 192.0), (x0 + 6.0, top), (x0 + 6.0, 192.0), c("#8a6a4a"));
            cv.fill_rect(x0 + 6.0, top, x1 - 12.0 - x0, 192.0 - top, c("#8a6a4a"));
            tri(cv, (x1 - 6.0, top), (x1 + 4.0, 192.0), (x1 - 6.0, 192.0), c("#8a6a4a"));
            let mut x = x0 + 10.0;
            while x < x1 - 8.0 {
                cv.fill_rect(x, top, 3.0, 192.0 - top, c("#6a4a34"));
                x += 18.0;
            }
        }
        let (x0, x1) = (TENT as f32 * T, COLS as f32 * T);
        tri(cv, (x0, 192.0), (x0 + 40.0, T), (x0 + 40.0, 192.0), c("#3a2048"));
        cv.fill_rect(x0 + 40.0, T, x1 - x0 - 80.0, 192.0 - T, c("#3a2048"));
        tri(cv, (x1 - 40.0, T), (x1, 192.0), (x1 - 40.0, 192.0), c("#3a2048"));
        let mut x = x0 + 30.0;
        while x < x1 {
            cv.fill_rect(x, T + 6.0, 8.0, 11.0 * T - 6.0, c("#4a2a5a"));
            x += 22.0;
        }
        cv.fill_rect(x0 + 40.0, T, x1 - x0 - 80.0, 3.0, c("#d9b03a"));
        for y in 0..ROWS {
            for x in 0..COLS {
                draw_tile(cv, l, x, y);
            }
        }
        for lp in &l.lamps {
            cv.fill_rect(lp.x - 1.0, lp.y - 18.0, 2.0, 18.0, c("#5a4a3a"));
            cv.ellipse(lp.x, lp.y - 19.0, 6.0, 3.0, 0.0, c("#c99a50"));
        }
        // Eliporni's cushions
        let (bx, by) = (l.boss.x, l.boss.y);
        cv.fill_rect(bx - 26.0, by - 8.0, 52.0, 8.0, c("#7a2a8a"));
        cv.fill_rect(bx - 26.0, by - 8.0, 52.0, 2.0, c("#d9b03a"));
    });
    commands.spawn((sprite(ground), at(0.0, 0.0, 0.0), WORLD, Scoped));
    for y in 0..ROWS {
        for x in 0..COLS {
            if l.map.0[y][x] == b'~' {
                for i in 0..4u8 {
                    commands.spawn((rect(c("#5a8ad0"), 3.0, 1.0), at(0.0, 0.0, 0.1), WORLD, s(Piece::Ripple { x: x as u8, y: y as u8, i })));
                }
            }
        }
    }
    let gelt = bake(images, 13, 13, |cv| {
        cv.circle(6.5, 6.5, 6.0, c("#ffd700"));
        cv.fill_rect(5.5, 3.5, 2.0, 6.0, c("#b8860b"));
    });
    commands.spawn((sprite(gelt), at(0.0, 0.0, 2.0), WORLD, s(Piece::Gelt)));
    for (i, lp) in l.lamps.iter().enumerate() {
        commands.spawn((flame(flames, lp.x + 5.0, lp.y - 19.0, 1.0, 1.0), WORLD, Visibility::Hidden, s(Piece::LampFlame(i))));
    }
    let drop = bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c("#e8a52a"));
        }
    });
    for i in 0..l.drops.len() {
        commands.spawn((sprite(drop.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    let cheese = [bake(images, 16, 10, |cv| draw_cheese(cv, 1.0)), bake(images, 16, 10, |cv| draw_cheese(cv, 0.6)), bake(images, 16, 10, |cv| draw_cheese(cv, 0.5))];
    let wine = bake(images, 10, 16, |cv| draw_wine(cv, 1.0));
    // the items (cheese can be dropped: room for more)
    for i in 0..l.cheese.len() + 24 {
        commands.spawn((sprite(cheese[0].clone()), at(0.0, 0.0, 2.0), WORLD, Visibility::Hidden, s(Piece::Cheese(i))));
    }
    for i in 0..l.wine.len() {
        commands.spawn((sprite(wine.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Wine(i))));
    }
    // Eliporni
    let body = [false, true].map(|sl| {
        bake(images, 44, 34, |cv| {
            let slump = if sl { 10.0 } else { 0.0 };
            let (x, y) = (22.0, 34.0);
            cv.ellipse(x, y - 20.0 + slump / 2.0, 20.0, 16.0 - slump / 3.0, 0.0, c("#5a2a7a"));
            cv.fill_rect(x - 18.0, y - 22.0 + slump / 2.0, 36.0, 2.0, c("#d9b03a"));
        })
    });
    commands.spawn((sprite(body[0].clone()), at(l.boss.x - 22.0, l.boss.y - 34.0, 2.5), WORLD, s(Piece::BossBody)));
    // heads: awake, blinking, yawning, yawn-blink, asleep (origin at (12, 23))
    let heads = [(false, false, false), (false, true, false), (true, false, false), (true, true, false), (false, false, true)].map(|(yawn, blink, sl)| {
        bake(images, 30, 37, |cv| {
            let (hx, hy) = (12.0, 23.0);
            cv.ellipse(hx, hy, 10.0, 9.0, 0.0, c("#e0b088"));
            for yy in 0..6 {
                let dy = yy as f32 + 0.5;
                let half = 9.0 * (1.0 - (dy / 6.0) * (dy / 6.0)).max(0.0).sqrt();
                cv.fill_rect(hx - 1.0 - half, hy + 7.0 + yy as f32, half * 2.0, 1.0, c("#3a2a20"));
            }
            for i in -3i32..=3 {
                cv.fill_rect(hx + i as f32 * 3.0 - 1.0, (hy - 10.0 + i.abs() as f32 * 0.6).round(), 3.0, 3.0, c("#4a9a3a"));
            }
            let k = c("#1a1020");
            if sl {
                cv.fill_rect(hx - 6.0, hy - 1.0, 4.0, 1.0, k);
                cv.fill_rect(hx + 1.0, hy - 1.0, 4.0, 1.0, k);
                cv.fill_rect(hx - 3.0, hy + 3.0, 5.0, 3.0, k);
                tri(cv, (hx - 8.0, hy - 7.0), (hx + 9.0, hy - 7.0), (hx + 14.0, hy - 20.0), c("#e04a5a"));
                cv.fill_rect(hx + 13.0, hy - 22.0, 3.0, 3.0, c("#ffffff"));
            } else {
                let eh = if blink { 1.0 } else { 3.0 };
                cv.fill_rect(hx - 6.0, hy - 2.0, 3.0, eh, k);
                cv.fill_rect(hx + 1.0, hy - 2.0, 3.0, eh, k);
                cv.fill_rect(hx - 3.0, hy + 3.0, 5.0, if yawn { 5.0 } else { 1.0 }, k);
            }
        })
    });
    commands.spawn((sprite(heads[0].clone()), at(0.0, 0.0, 2.6), WORLD, s(Piece::BossHead)));
    commands.spawn((rect(c("#5a2a7a"), 10.0, 5.0), at(0.0, 0.0, 2.7), WORLD, s(Piece::BossArm)));
    let z = gfx.text(images, "Z", c("#e8e8ff"));
    commands.spawn((sprite(z), at(0.0, 0.0, 2.8), WORLD, Visibility::Hidden, s(Piece::BossZ)));
    let want = [true, false].map(|ch| {
        bake(images, 26, 24, |cv| {
            let (bx, by) = (11.0, 9.0);
            cv.ellipse(bx, by, 11.0, 9.0, 0.0, c("#fff6ec"));
            cv.fill_rect(bx + 8.0, by + 6.0, 3.0, 3.0, c("#fff6ec"));
            cv.fill_rect(bx + 12.0, by + 10.0, 2.0, 2.0, c("#fff6ec"));
            if ch {
                let mut sub = Canvas::new(16, 10);
                draw_cheese(&mut sub, 0.9);
                for yy in 0..10 {
                    for xx in 0..16 {
                        let i = ((yy * 16 + xx) * 4) as usize;
                        let px = Rgba([sub.px[i], sub.px[i + 1], sub.px[i + 2], sub.px[i + 3]]);
                        if px.0[3] > 0 {
                            cv.blend((bx - 8.0) as i32 + xx, (by - 1.0 - 4.0) as i32 + yy, px);
                        }
                    }
                }
            } else {
                let (x, y, s) = (bx, by, 0.9);
                cv.ellipse(x, y + 2.0 * s, 4.0 * s, 5.0 * s, 0.0, c("#5a1030"));
                cv.fill_rect(x - 1.5 * s, y - 7.0 * s, 3.0 * s, 5.0 * s, c("#5a1030"));
                cv.fill_rect(x - 3.0 * s, y + s, 6.0 * s, 2.0 * s, c("#c0305a"));
                cv.fill_rect(x - 1.5 * s, y - 8.0 * s, 3.0 * s, 1.5 * s, c("#d9b070"));
            }
        })
    });
    commands.spawn((sprite(want[0].clone()), at(0.0, 0.0, 2.9), WORLD, Visibility::Hidden, s(Piece::BossWant)));
    let dot = bake(images, 5, 5, |cv| cv.circle(2.5, 2.5, 2.0, c("#ffffff")));
    for i in 0..l.boss.need as usize {
        commands.spawn((sprite(dot.clone()), at(l.boss.x - 15.0 + i as f32 * 6.0 - 2.5, l.boss.y + 6.0 - 2.5, 2.5), WORLD, s(Piece::Moon6(i))));
    }
    // the Yavanim
    let shield = bake(images, 11, 11, |cv| {
        cv.circle(5.5, 5.5, 5.0, c("#b07a30"));
        cv.fill_rect(4.5, 4.5, 2.0, 2.0, c("#e0b050"));
    });
    let small_z = gfx.text(images, "Z", c("#e8e8ff"));
    for i in 0..l.yavanim.len() {
        for k in YKS {
            let z = 3.0 + i as f32 * 0.01;
            let bundle = match k {
                Yk::Shield => sprite(shield.clone()),
                Yk::Cheese => sprite(cheese[2].clone()),
                Yk::Z | Yk::BigZ => sprite(small_z.clone()),
                _ => rect(c("#ffffff"), 1.0, 1.0),
            };
            commands.spawn((bundle, at(0.0, 0.0, z), WORLD, s(Piece::Yv { i, k })));
        }
    }
    // Ez the goat (origin at (9, 18)), three tail wags
    let goat = [-1.0f32, 0.0, 1.0].map(|wag| {
        bake(images, 23, 19, |cv| {
            let (ox, oy) = (9.0, 18.0);
            let r = |cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: &str| cv.fill_rect(ox + x, oy + y, w, h, c(col));
            for x in [-6.0, -2.0, 3.0, 6.0] {
                r(cv, x, -4.0, 2.0, 4.0, "#5a4a40");
            }
            r(cv, -7.0, -11.0, 16.0, 8.0, "#f0ece4");
            r(cv, 7.0, -15.0, 6.0, 6.0, "#f0ece4");
            r(cv, 8.0, -9.0, 2.0, 3.0, "#d8d0c4");
            r(cv, 8.0, -18.0, 1.0, 3.0, "#8a7a60");
            r(cv, 11.0, -18.0, 1.0, 3.0, "#8a7a60");
            r(cv, 11.0, -13.0, 1.0, 1.0, "#1a1020");
            r(cv, -4.0, -4.0, 3.0, 2.0, "#f0b0b8");
            r(cv, -9.0, -11.0 + wag, 2.0, 2.0, "#d8d0c4");
        })
    });
    commands.spawn((sprite(goat[1].clone()), at(0.0, 0.0, 3.5), WORLD, s(Piece::Goat)));
    let q = gfx.text(images, "?", c("#e8e8ff"));
    commands.spawn((sprite(q), at(0.0, 0.0, 3.6), WORLD, s(Piece::GoatQ)));
    // shots and olives
    for i in 0..SHOTS {
        commands.spawn((Sprite::from_image(wine.clone()), Anchor::CENTER, at(0.0, 0.0, 4.5), WORLD, Visibility::Hidden, s(Piece::Shot(i))));
    }
    let olive = bake(images, 7, 6, |cv| cv.ellipse(3.5, 3.0, 3.0, 2.5, 0.0, c("#3a5a2a")));
    for i in 0..OLIVES {
        commands.spawn((sprite(olive.clone()), at(0.0, 0.0, 4.5), WORLD, Visibility::Hidden, s(Piece::Olive(i))));
    }
    // the latke
    let (lp, bp) = crate::latke::pics();
    let latke = bake(images, lp.w, lp.h, |cv| cv.pic(&lp, 0.0, 0.0, false, 1.0));
    let blink = bake(images, bp.w, bp.h, |cv| cv.pic(&bp, 0.0, 0.0, false, 1.0));
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Body)));
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen
    commands.spawn((rect(c("#508cdc"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    for sp in 0..SPEAKERS {
        commands.spawn((rect(c("#fff6ec"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 0 })));
        commands.spawn((rect(c("#fff6ec"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 1 })));
        commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::Bubble { s: sp, k: 2 })));
    }
    commands.spawn((sprite(cheese[0].clone()), at(6.0, 8.0, 4.0), HUD, s(Piece::HudCheese)));
    commands.spawn((sprite(wine.clone()), at(41.0, 2.0, 4.0), HUD, s(Piece::HudWine)));
    commands.spawn((sprite(Handle::default()), at(24.0, 9.0, 4.0), HUD, s(Piece::HudCheeseN)));
    commands.spawn((sprite(Handle::default()), at(54.0, 9.0, 4.0), HUD, s(Piece::HudWineN)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 4.0), HUD, s(Piece::Count)));
    commands.insert_resource(View { latke, blink, cheese, wine, shield, goat, body, heads, want, card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
}

/// Make a rect sprite (x, y, w, h).
fn put(tf: &mut Transform, sp: &mut Sprite, x: f32, y: f32, w: f32, h: f32, z: f32) {
    *tf = at(x, y, z);
    sp.custom_size = Some(Vec2::new(w, h));
}

#[allow(clippy::too_many_arguments)]
pub fn sync(
    playing: Res<Playing>,
    fixed: Res<Time<Fixed>>,
    view: Option<ResMut<View>>,
    mut gfx: ResMut<Gfx>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    mut cam: Single<&mut Transform, (With<WorldCam>, Without<Piece>)>,
    mut q: Query<(&Piece, &mut Transform, &mut Sprite, &mut Visibility, Option<&mut Flame>), Without<WorldCam>>,
) {
    let Some(mut view) = view else { return };
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<CheeseLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let t = l.t;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let cx = lerp(l.prev[2], l.cam, k).round();
    let (ex, ey) = (lerp(l.prev[3], l.e.x, k), lerp(l.prev[4], l.e.y, k));
    cam.translation.x = cx + W as f32 / 2.0;
    cam.translation.y = -(H as f32 / 2.0);
    let started = l.state != Phase::Title;
    let lx = (px - 8.0).round();
    let ly = (py - 11.0).round();
    let squash = if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 };
    let flicker = l.hurt > 0.0 && ((t * 20.0).floor() as i64) % 2 == 1;
    let b = &l.boss;
    let sl = b.state == BossState::Asleep;
    let nod = if b.nod > 0.0 { (b.nod * 12.0).sin() * 2.0 } else { 0.0 };
    let (hx, hy) = (b.x - 2.0, b.y - 40.0 + if sl { 10.0 } else { 0.0 } + nod);
    // the speakers: (text, time, screen x, y)
    let speaker = |s: usize| -> Option<(&str, f32, f32)> {
        if s < l.yavanim.len() {
            let y = &l.yavanim[s];
            (y.say_t > 0.0 && !y.say.is_empty() && y.state != YState::Gone || y.say_t > 0.0 && y.state == YState::Gone).then(|| (y.say.as_str(), y.x - cx, y.y - if y.asleep() { 26.0 } else { 32.0 }))
        } else if s == SPEAKERS - 2 {
            (b.say_t > 0.0).then(|| (b.say.as_str(), b.x - cx - 10.0, b.y - 84.0))
        } else if s == SPEAKERS - 1 {
            (l.e.say_t > 0.0 && !l.e.say.is_empty()).then(|| (l.e.say.as_str(), ex - cx, ey - 22.0))
        } else {
            None
        }
    };
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Star(i) => {
                let (x, _, kk) = star(i);
                sp.color = color(c(if (t * 2.0 + x).sin() > 0.6 && kk != 0 { "#ffffff" } else { "#9aa0d0" }));
            }
            Piece::Moon => *tf = at(cx * 0.9 + 300.0 - 12.5, 22.0, -99.5),
            Piece::Hills => *tf = at(cx * 0.5 - 90.0, 0.0, -99.3),
            Piece::Camp => *tf = at(cx * 0.25, 0.0, -99.2),
            Piece::Ripple { x, y, i } => {
                let (xx, i) = (x as f32, i as f32 * 5.0);
                *tf = at(xx * T + i, y as f32 * T + 3.0 + ((t * 3.0 + xx + i).sin() * 1.5).round(), 0.1);
            }
            Piece::Gelt => {
                show(&mut vis, !l.gelt.got);
                *tf = at(l.gelt.x - 6.5, l.gelt.y - 8.0 + (t * 4.0).sin() * 1.5 - 6.5, 2.0);
            }
            Piece::LampFlame(i) => {
                let lp = &l.lamps[i];
                let on = l.check.0 == lp.x;
                show(&mut vis, on);
                if let Some(mut f) = fl {
                    let flare = (1.0 - (t - lp.flare) * 2.0).max(0.0);
                    f.size = 1.0 + flare * 0.7;
                }
            }
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0, 2.0);
            }
            Piece::Cheese(i) => {
                let it = l.cheese.get(i);
                show(&mut vis, it.is_some_and(|c| !c.got));
                if let Some(ci) = it {
                    let bob = if ci.dropped { 0.0 } else { (t * 3.0 + ci.x).sin() };
                    *tf = at(ci.x - 8.0, ci.y + bob - 4.0, 2.0);
                }
            }
            Piece::Wine(i) => {
                let w = &l.wine[i];
                show(&mut vis, !w.got);
                *tf = at(w.x - 5.0, w.y + (t * 3.0 + w.x).sin() - 9.0, 2.0);
            }
            Piece::Yv { i, k: part } => {
                let y = &l.yavanim[i];
                if y.state == YState::Gone {
                    show(&mut vis, false);
                    continue;
                }
                let (x, bb) = (y.x.round(), y.y.round());
                let z = 3.0 + i as f32 * 0.01;
                let mut on = true;
                if y.asleep() {
                    let br = (t * 2.4 + y.bob).sin();
                    let zz = (t * 0.8 + y.bob) % 1.0;
                    let yawn = y.state == YState::Yawn;
                    match part {
                        Yk::Tunic => put(&mut tf, &mut sp, x - 8.0, bb - 14.0, 16.0, 14.0, z),
                        Yk::Belt => put(&mut tf, &mut sp, x - 8.0, bb - 4.0, 16.0, 2.0, z + 0.001),
                        Yk::Face => put(&mut tf, &mut sp, x - 5.0, bb - 19.0 + br, 10.0, 6.0, z),
                        Yk::Helm => put(&mut tf, &mut sp, x - 6.0, bb - 21.0 + br, 12.0, 4.0, z + 0.001),
                        Yk::Plume => put(&mut tf, &mut sp, x - 8.0, bb - 22.0 + br, 9.0, 2.0, z + 0.002),
                        Yk::Mouth => put(&mut tf, &mut sp, x - 2.0, bb - 15.0 + br, 4.0, 2.0, z + 0.003),
                        Yk::Z => {
                            *tf = at(x + 6.0 + zz * 6.0, bb - 28.0 - zz * 14.0, z + 0.004);
                            sp.image = gfx.text(&mut images, if yawn { "!?" } else { "Z" }, c(if yawn { "#ffcf55" } else { "#e8e8ff" }));
                        }
                        Yk::BigZ => {
                            on = !yawn;
                            *tf = at(x + 10.0 + zz * 10.0, bb - 30.0 - zz * 18.0 - 14.0, z + 0.004);
                            tf.scale = Vec3::new(2.0, 2.0, 1.0);
                            sp.image = gfx.text(&mut images, "z", c("#e8e8ff"));
                            sp.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - zz);
                        }
                        _ => on = false,
                    }
                } else {
                    let dizzy = y.state == YState::Dizzy;
                    let step = (y.bob * if y.state == YState::March { 14.0 } else { 9.0 }).sin() * 1.5;
                    let lean = if dizzy { (y.bob * 6.0).sin() * 3.0 } else { 0.0 };
                    let face = y.dir;
                    let eat = y.state == YState::Eat;
                    match part {
                        Yk::LegA => put(&mut tf, &mut sp, x - 4.0 + step, bb - 4.0, 3.0, 4.0, z),
                        Yk::LegB => put(&mut tf, &mut sp, x + 1.0 - step, bb - 4.0, 3.0, 4.0, z),
                        Yk::Tunic => put(&mut tf, &mut sp, x - 6.0 + lean / 2.0, bb - 14.0, 12.0, 10.0, z),
                        Yk::Belt => put(&mut tf, &mut sp, x - 6.0 + lean / 2.0, bb - 6.0, 12.0, 2.0, z + 0.001),
                        Yk::Face => put(&mut tf, &mut sp, x - 4.0 + lean, bb - 21.0, 9.0, 7.0, z),
                        Yk::Helm => put(&mut tf, &mut sp, x - 5.0 + lean, bb - 24.0, 11.0, 4.0, z + 0.001),
                        Yk::Helm2 => put(&mut tf, &mut sp, x - 5.0 + lean, bb - 20.0, 2.0, 4.0, z + 0.001),
                        Yk::Plume => put(&mut tf, &mut sp, x - 3.0 + lean - face * 2.0, bb - 28.0, 7.0, 4.0, z + 0.002),
                        Yk::EyeA => {
                            on = !eat;
                            put(&mut tf, &mut sp, x + lean + face * 2.0, bb - 19.0, 1.0, 2.0, z + 0.003);
                        }
                        Yk::EyeB => {
                            on = !eat;
                            put(&mut tf, &mut sp, x + 2.0 + lean + face * 2.0, bb - 19.0, 1.0, 2.0, z + 0.003);
                        }
                        Yk::Mouth => {
                            if eat {
                                put(&mut tf, &mut sp, x - 1.0 + lean + face, bb - 17.0, 5.0, 4.0, z + 0.003);
                            } else {
                                put(&mut tf, &mut sp, x + lean + face, bb - 16.0, 3.0, 1.0, z + 0.003);
                            }
                        }
                        Yk::Shield => *tf = at(x - face * 7.0 + lean / 2.0 - 5.5, bb - 10.0 - 5.5, z + 0.004),
                        Yk::Star(n) => {
                            on = dizzy;
                            let a = t * 5.0 + n as f32 * 2.1;
                            put(&mut tf, &mut sp, x + a.cos() * 7.0 + lean, bb - 30.0 + a.sin() * 2.0, 2.0, 2.0, z + 0.005);
                        }
                        Yk::Cheese => {
                            on = eat || y.state == YState::Run;
                            let img = if eat { &view.cheese[2] } else { &view.cheese[1] };
                            if sp.image != *img {
                                sp.image = img.clone();
                            }
                            *tf = if eat { at(x + face * 5.0 - 8.0, bb - 15.0 - 4.0, z + 0.006) } else { at(x + y.dir * 6.0 - 8.0, bb - 12.0 - 4.0, z + 0.006) };
                        }
                        _ => on = false,
                    }
                }
                show(&mut vis, on);
                let col = match part {
                    Yk::LegA | Yk::LegB => "#7a5030",
                    Yk::Tunic => "#e8e4d8",
                    Yk::Belt => "#3a6ab0",
                    Yk::Face => "#e0b088",
                    Yk::Helm | Yk::Helm2 => "#c89a30",
                    Yk::Plume => "#c8303a",
                    Yk::EyeA | Yk::EyeB | Yk::Mouth => "#1a1020",
                    Yk::Star(_) => "#ffd84a",
                    _ => "",
                };
                if !col.is_empty() {
                    sp.color = color(c(col));
                }
                if !matches!(part, Yk::BigZ) {
                    tf.scale = Vec3::ONE;
                }
            }
            Piece::BossBody => {
                let img = &view.body[sl as usize];
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::BossHead => {
                let blink = (t % 3.0) < 0.12;
                let i = if sl { 4 } else if b.state == BossState::Yawn { 2 + blink as usize } else { blink as usize };
                if sp.image != view.heads[i] {
                    sp.image = view.heads[i].clone();
                }
                *tf = at(hx - 12.0, hy - 23.0, 2.6);
            }
            Piece::BossArm => *tf = at(b.x - 24.0 - if b.swat > 0.0 { 6.0 } else { 0.0 }, b.y - 26.0 + if sl { 8.0 } else { 0.0 }, 2.7),
            Piece::BossZ => {
                show(&mut vis, sl);
                let z = (t * 0.7) % 1.0;
                *tf = at(hx + 12.0 + z * 14.0, hy - 12.0 - z * 22.0 - 14.0, 2.8);
                tf.scale = Vec3::new(2.0, 2.0, 1.0);
                sp.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - z);
            }
            Piece::BossWant => {
                show(&mut vis, b.state == BossState::Awake && b.met);
                let img = &view.want[if b.want_cheese { 0 } else { 1 }];
                if sp.image != *img {
                    sp.image = img.clone();
                }
                *tf = at(hx - 30.0 - 11.0, hy - 26.0 - 9.0, 2.9);
            }
            Piece::Moon6(i) => sp.color = color(c(if (i as u32) < b.fed { "#ffe9a0" } else { "#ffffff2e" })),
            Piece::Goat => {
                let s = if l.e.found { (t * 9.0).sin() } else { 0.0 };
                let img = &view.goat[(s.round() as i32 + 1).clamp(0, 2) as usize];
                if sp.image != *img {
                    sp.image = img.clone();
                }
                sp.flip_x = l.e.face < 0.0;
                *tf = if l.e.face < 0.0 { at(ex.round() - 13.0, ey.round() - 18.0, 3.5) } else { at(ex.round() - 9.0, ey.round() - 18.0, 3.5) };
            }
            Piece::GoatQ => {
                show(&mut vis, !l.e.found);
                *tf = at(l.e.x - 3.0, l.e.y - 30.0 - (t * 3.0).sin().abs() * 3.0, 3.6);
            }
            Piece::Shot(i) => {
                let s = l.shots.get(i);
                show(&mut vis, s.is_some());
                if let Some(s) = s {
                    let img = if s.cheese { &view.cheese[0] } else { &view.wine };
                    if sp.image != *img {
                        sp.image = img.clone();
                    }
                    // centred: the cheese's (x, y) sits 1 px below its picture's middle
                    *tf = if s.cheese { at(s.x, s.y + 1.0, 4.5) } else { at(s.x, s.y + 1.0, 4.5) };
                    tf.rotation = Quat::from_rotation_z(if s.cheese { 0.0 } else { -s.spin });
                }
            }
            Piece::Olive(i) => {
                let o = l.olives.get(i);
                show(&mut vis, o.is_some());
                if let Some(o) = o {
                    *tf = at(o.x - 3.5, o.y - 3.0, 4.5);
                }
            }
            Piece::Body => {
                show(&mut vis, started && !flicker);
                *tf = at(lx, ly - 1.0 - squash, 4.1);
                sp.flip_x = l.p.face < 0.0;
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                let img = if blink { &view.blink } else { &view.latke };
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::Foot(i) => {
                show(&mut vis, started && !flicker);
                let ph = (l.p.walk.sin() * 1.5).round();
                let (fx, fy) = match (l.p.ground, i) {
                    (true, 0) => (lx + 4.0 + ph, ly + 10.0),
                    (true, _) => (lx + 10.0 - ph, ly + 10.0),
                    (false, 0) => (lx + 3.0, ly + 9.0),
                    (false, _) => (lx + 11.0, ly + 9.0),
                };
                *tf = at(fx, fy, 4.0);
            }
            Piece::Spark(i) => {
                if let Some(p) = l.parts.get(i) {
                    show(&mut vis, true);
                    *tf = at(p.x, p.y, 6.0);
                    sp.color = color(p.c);
                } else {
                    show(&mut vis, false);
                }
            }
            Piece::Flash => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(c("#508cdc").alpha((l.flash * 1.5).min(1.0)));
            }
            Piece::Bubble { s, k: part } => {
                let who = speaker(s);
                show(&mut vis, who.is_some());
                let Some((text, x, y)) = who else { continue };
                let (bx, by, w) = bubble_at(text, x, y.max(36.0));
                match part {
                    0 => {
                        *tf = at(bx, by, 5.0 + s as f32 * 0.01);
                        sp.custom_size = Some(Vec2::new(w, 14.0));
                    }
                    1 => *tf = at(x.round().clamp(bx + 2.0, bx + w - 6.0) - 2.0, by + 14.0, 5.0 + s as f32 * 0.01),
                    _ => {
                        *tf = at(bx + 5.0, by + 3.0, 5.005 + s as f32 * 0.01);
                        sp.image = gfx.text(&mut images, text, c("#3a1a10"));
                    }
                }
            }
            Piece::HudCheese | Piece::HudWine => show(&mut vis, started),
            Piece::HudCheeseN | Piece::HudWineN => {
                show(&mut vis, started);
                let n = if matches!(piece, Piece::HudCheeseN) { l.n_cheese } else { l.n_wine };
                sp.image = gfx.text(&mut images, &n.to_string(), c("#fff3c0"));
            }
            Piece::Count => {
                show(&mut vis, started);
                let s = if l.deaths > 0 { format!("*{}  x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 8.0 - text_w(&s), 8.0, 4.0);
                sp.image = gfx.text(&mut images, &s, c("#f2cf6e"));
            }
        }
    }
    let _ = (&view.shield, ROWS);
    // the cards
    let want = match l.state {
        Phase::Title => Some((0, false)),
        Phase::Won if l.win_t > 1.2 => Some((1, l.win_t > 3.0)),
        _ => None,
    };
    if want != view.card {
        for e in view.card_ents.drain(..) {
            commands.entity(e).despawn();
        }
        view.card = want;
        match want {
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["WINE AND CHEESE", "", "The Yavanim want your cheese.", "Give it to them. Hard.", "", "< > run   ^ jump", "Space: cheese   X: wine", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let score = format!("oil drops {}   splashes {}", l.drops_got, l.deaths);
                let slept = format!("Yavanim put to sleep {}", l.slept);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                let gelt = if l.got_gelt { "and the GOLDEN GELT!" } else { "the gelt hides in the hay..." };
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["LAILA TOV, ELIPORNI!", "", "Fed, watered, flattened.", "", &score, &slept, gelt, &time, if more { "tap to play again" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
