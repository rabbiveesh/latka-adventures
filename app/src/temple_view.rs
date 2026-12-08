//! The Sealed Jug's look, as Bevy entities: a daylight sky, the courts' walls in parallax, the
//! Heichal at the end, the stone floor and colonnade baked into one layer with the rubble, the
//! crumbling steps and the cracked wall as their own sprites (they go and come back), the
//! statues, the rolling idol, the kohanim, the menorah lit branch by branch, the latke with its
//! hammer, and the kan-ka-NIM pop (a zoom punch on the camera, a gold flash, the big syllables).

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::Playing;
use crate::canvas::{Canvas, H, Rgba, W, c};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, card_look, color, flame, rect, sprite, text_w};
use crate::latke::T;
use crate::temple::{COLS, DOOR, IState, KAN_WORDS, MENORAH, ROWS, State as Phase, TempleLevel, solid};

const SPARKS: usize = 200;
const SPEAKERS: usize = 2;

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Sky,
    Courts,
    Tile { x: u8, y: u8 },
    Shim { x: u8, y: u8 },
    Gold,
    LampFlame(usize),
    Drop(usize),
    Jug(usize),
    JugGlow(usize),
    Branch(usize),
    Statue(usize),
    Idol,
    Kohen,
    KohenQ,
    Carried,
    Handed,
    Hammer,
    Body,
    Foot(usize),
    Spark(usize),
    Flash,
    Gild,
    Word(u8),
    Bubble { s: usize, k: u8 },
    Checked,
    Count,
}

const LOOK: CardLook = CardLook { rect: (36.0, 18.0, W as f32 - 72.0, H as f32 - 36.0), bg: "#1e160adb", border: "#ffd84a", title: "#ffd84a", text: "#f6eee8", top: 28.0 };

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    kohen: [Handle<Image>; 3],
    jug: [Handle<Image>; 3],
    statue: Vec<[Handle<Image>; 3]>,
    tiles: [Handle<Image>; 3],
    words: [[Handle<Image>; 2]; 3],
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

/// A filled polygon (even-odd, by rows).
pub(crate) fn poly(cv: &mut Canvas, pts: &[(f32, f32)], col: Rgba) {
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let mut y = y0.floor();
    while y < y1 {
        let yy = y + 0.5;
        let mut xs = Vec::new();
        for i in 0..pts.len() {
            let (u, v) = (pts[i], pts[(i + 1) % pts.len()]);
            if (u.1 <= yy && v.1 > yy) || (v.1 <= yy && u.1 > yy) {
                xs.push(u.0 + (yy - u.1) / (v.1 - u.1) * (v.0 - u.0));
            }
        }
        xs.sort_by(f32::total_cmp);
        for p in xs.chunks(2) {
            if p.len() == 2 {
                cv.fill_rect(p[0].round(), y, (p[1] - p[0]).round().max(1.0), 1.0, col);
            }
        }
        y += 1.0;
    }
}

/// A one-pixel line.
pub(crate) fn line(cv: &mut Canvas, a: (f32, f32), b: (f32, f32), col: Rgba) {
    let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as i32).max(1);
    for i in 0..=n {
        let k = i as f32 / n as f32;
        cv.fill_rect((a.0 + (b.0 - a.0) * k).floor(), (a.1 + (b.1 - a.1) * k).floor(), 1.0, 1.0, col);
    }
}

/// The JS's `drawJug` with (x, y) at (12, 28) of a 24x30 picture: 0 unchecked, 1 checked (cracked,
/// a red X), 2 the sealed one.
fn draw_jug(cv: &mut Canvas, kind: usize) {
    let (x, y) = (12.0, 28.0);
    let cracked = kind == 1;
    let body = c(if cracked { "#8a6a4a" } else { "#b8804a" });
    cv.ellipse(x, y - 6.0, 5.0, 6.0, 0.0, body);
    cv.fill_rect(x - 2.0, y - 14.0, 4.0, 4.0, body);
    cv.fill_rect(x - 3.0, y - 15.0, 6.0, 2.0, c("#9a6a3a"));
    cv.fill_rect(x - 3.0, y - 8.0, 2.0, 3.0, c("#e0b070"));
    if kind == 2 {
        cv.fill_rect(x - 3.0, y - 16.0, 6.0, 2.0, c("#c8303a"));
        cv.fill_rect(x - 1.0, y - 16.0, 2.0, 2.0, c("#ffd84a"));
    }
    if cracked {
        cv.fill_rect(x - 1.0, y - 9.0, 1.0, 5.0, c("#3a2a1a"));
        cv.fill_rect(x, y - 6.0, 2.0, 1.0, c("#3a2a1a"));
        for i in 0..5 {
            cv.fill_rect(x - 3.0 + i as f32, y - 26.0 + i as f32, 2.0, 1.0, c("#e04040"));
            cv.fill_rect(x + 1.0 - i as f32, y - 26.0 + i as f32, 2.0, 1.0, c("#e04040"));
        }
    }
}

/// The JS's `drawKohen` (a kohen hedyot, or the Kohen Gadol) with his feet at (8, 36) of 16x37.
fn draw_kohen(cv: &mut Canvas, step: f32, gadol: bool) {
    let (x, y) = (8.0, 36.0);
    let r = |cv: &mut Canvas, a: f32, b: f32, w: f32, h: f32, col: &str| cv.fill_rect(x + a, y + b, w, h, c(col));
    r(cv, -4.0 + step, -3.0, 3.0, 3.0, "#e0b088");
    r(cv, 1.0 - step, -3.0, 3.0, 3.0, "#e0b088");
    r(cv, -6.0, -22.0, 12.0, 20.0, "#f6f4ec");
    if gadol {
        r(cv, -7.0, -20.0, 14.0, 17.0, "#2a4ab0");
        for i in 0..5 {
            r(cv, -6.0 + i as f32 * 3.0, -4.0, 2.0, 2.0, if i % 2 == 1 { "#ffd84a" } else { "#c8303a" });
        }
        r(cv, -6.0, -20.0, 12.0, 8.0, "#d9b03a");
        let st = ["#c8303a", "#3a9a5a", "#2a6ab0", "#e0b020"];
        for row in 0..4 {
            for col in 0..3 {
                r(cv, -3.0 + col as f32 * 2.0, -19.0 + row as f32 * 2.0, 1.0, 1.0, st[(row + col) % 4]);
            }
        }
    }
    r(cv, -6.0, -14.0, 12.0, 2.0, "#3a5ab0");
    r(cv, -6.0, -13.0, 12.0, 1.0, "#8a3a8a");
    r(cv, 4.0, -13.0, 2.0, 6.0, "#c8303a");
    r(cv, -4.0, -30.0, 9.0, 8.0, "#e0b088");
    let beard = if gadol { "#e8e8e8" } else { "#5a3a20" };
    r(cv, -4.0, -24.0, 9.0, 3.0, beard);
    r(cv, -4.0, -26.0, 2.0, 3.0, beard);
    r(cv, 1.0, -28.0, 1.0, 2.0, "#1a1020");
    r(cv, 3.0, -28.0, 1.0, 2.0, "#1a1020");
    for yy in 0..4 {
        let dy = yy as f32 + 0.5;
        let half = 6.0 * (1.0 - (dy / 4.0).powi(2)).max(0.0).sqrt();
        cv.fill_rect(x - half, y - 31.0 - yy as f32 - 1.0, half * 2.0, 1.0, c("#f6f4ec"));
    }
    r(cv, -5.0, -32.0, 11.0, 2.0, "#f6f4ec");
    if gadol {
        r(cv, -2.0, -32.0, 6.0, 2.0, "#ffd84a");
    }
}

/// The JS's `drawStatue` for a statue w x hgt, its top-left at (0, 0); `dmg` 0 whole, 1 one
/// crack, 2 two.
fn draw_statue(cv: &mut Canvas, w: f32, hgt: f32, big: bool, dmg: usize) {
    let s = w / 16.0;
    cv.fill_rect(0.0, hgt - 8.0 * s, w, 8.0 * s, c("#8a8a96"));
    cv.fill_rect(1.0, hgt - 8.0 * s, w - 2.0, 2.0, c("#a8a8b4"));
    let (bx, body) = (w / 2.0, hgt - 8.0 * s);
    let st = c("#c8c8d2");
    cv.fill_rect(bx - 3.0 * s, body * 0.62, 2.0 * s, body * 0.38, st);
    cv.fill_rect(bx + s, body * 0.62, 2.0 * s, body * 0.38, st);
    cv.fill_rect(bx - 4.0 * s, body * 0.3, 8.0 * s, body * 0.34, st);
    cv.fill_rect(bx - 5.0 * s, body * 0.52, 10.0 * s, 3.0 * s, c("#b4b4c0"));
    cv.fill_rect(bx + 4.0 * s, body * 0.12, 2.0 * s, body * 0.24, st);
    cv.fill_rect(bx - 7.0 * s, body * 0.36, 3.0 * s, 2.0 * s, st);
    cv.circle(bx, body * 0.2, 4.0 * s, st);
    let f = c("#6a6a76");
    cv.fill_rect(bx - 2.0 * s, body * 0.18, s, s, f);
    cv.fill_rect(bx + s, body * 0.18, s, s, f);
    cv.fill_rect(bx - 1.5 * s, body * 0.25, 3.0 * s, 0.8 * s, f);
    for i in -2i32..=2 {
        cv.fill_rect(bx + i as f32 * 1.8 * s - s / 2.0, body * 0.2 - 4.4 * s + i.abs() as f32 * 0.6 * s, s, 1.4 * s, c("#7a9a5a"));
    }
    if big {
        let pts = [(bx + 5.0 * s, body * 0.02), (bx + 7.0 * s, body * 0.08), (bx + 5.5 * s, body * 0.09), (bx + 7.5 * s, body * 0.16), (bx + 4.5 * s, body * 0.1), (bx + 6.0 * s, body * 0.09)];
        poly(cv, &pts, c("#ffd84a"));
    }
    if dmg > 0 {
        let k = c("#3a3a46");
        line(cv, (bx - 3.0 * s, body * 0.3), (bx, body * 0.45), k);
        line(cv, (bx, body * 0.45), (bx - 2.0 * s, body * 0.6), k);
        if dmg > 1 {
            line(cv, (bx + 3.0 * s, body * 0.15), (bx + s, body * 0.35), k);
        }
    }
}

/// The toppled idol's stone head, 46x46, its middle at (23, 23).
fn draw_idol(cv: &mut Canvas) {
    let (x, y) = (23.0, 23.0);
    cv.circle(x, y, 22.0, c("#9a9aa4"));
    for yy in 0..46 {
        for xx in 0..46 {
            let (dx, dy) = (xx as f32 + 0.5 - x, yy as f32 + 0.5 - y);
            let a = dy.atan2(dx);
            if dx * dx + dy * dy <= 22.0 * 22.0 && (0.3..=1.6).contains(&a) {
                cv.fill_rect(xx as f32, yy as f32, 1.0, 1.0, c("#7a7a86"));
            }
        }
    }
    let k = c("#5a5a66");
    cv.fill_rect(x - 10.0, y - 6.0, 6.0, 3.0, k);
    cv.fill_rect(x + 4.0, y - 6.0, 6.0, 3.0, k);
    cv.fill_rect(x - 2.0, y - 2.0, 4.0, 8.0, k);
    cv.fill_rect(x - 7.0, y + 9.0, 14.0, 2.0, k);
    for i in -3i32..=3 {
        cv.fill_rect(x + i as f32 * 5.0 - 2.0, y - 22.0 + i.abs() as f32, 4.0, 4.0, c("#6a7a5a"));
    }
}

fn draw_floor(cv: &mut Canvas, x: usize, y: usize, ch: u8, top: bool) {
    let (px, py) = (x as f32 * T, y as f32 * T);
    cv.fill_rect(px, py, T, T, c("#e8d8a8"));
    let m = c("#c8b480");
    cv.fill_rect(px, py + 7.0, T, 1.0, m);
    cv.fill_rect(px + if y % 2 == 1 { 4.0 } else { 11.0 }, py, 1.0, 7.0, m);
    cv.fill_rect(px + if y % 2 == 1 { 11.0 } else { 4.0 }, py + 8.0, 1.0, 8.0, m);
    if top {
        cv.fill_rect(px, py, T, 2.0, c("#f6eccc"));
    }
    if ch == b'w' {
        let k = c("#8a7a5a");
        cv.fill_rect(px + 3.0, py + 3.0, 1.0, 6.0, k);
        cv.fill_rect(px + 4.0, py + 8.0, 5.0, 1.0, k);
        cv.fill_rect(px + 9.0, py + 8.0, 1.0, 5.0, k);
    }
    if ch == b'o' {
        cv.fill_rect(px, py, T, 4.0, c("#785a1e8c"));
    }
}

pub fn spawn(l: &TempleLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    let m = &l.map.0;
    let sky = bake(images, 1, H, |cv| {
        let (a, b) = ([0x7a, 0xb0, 0xe0], [0xe8, 0xe0, 0xc8]);
        for y in 0..H {
            let u = y as f32 / (H - 1) as f32;
            let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u).round() as u8;
            cv.fill_rect(0.0, y as f32, 1.0, 1.0, Rgba::rgb(mix(0), mix(1), mix(2)));
        }
    });
    commands.spawn((Sprite { image: sky, custom_size: Some(Vec2::new(W as f32 * 1.2, H as f32 * 1.2)), ..default() }, Anchor::TOP_LEFT, at(0.0, 0.0, -100.0), WORLD, s(Piece::Sky)));
    let courts = bake(images, W + 200, H, |cv| {
        for i in 0..7 {
            let bx = i as f32 * 90.0;
            cv.fill_rect(bx, 4.0 * T, 80.0, 7.0 * T, c("#d8c89a"));
            cv.fill_rect(bx + 30.0, 7.0 * T, 20.0, 4.0 * T, c("#b8a878"));
            for yy in 0..10 {
                let dy = yy as f32 + 0.5;
                let half = 10.0 * (1.0 - (dy / 10.0).powi(2)).max(0.0).sqrt();
                cv.fill_rect(bx + 40.0 - half, 7.0 * T - 1.0 - yy as f32, half * 2.0, 1.0, c("#b8a878"));
            }
        }
    });
    commands.spawn((sprite(courts), at(0.0, 0.0, -99.0), WORLD, s(Piece::Courts)));
    // the Heichal, the pillars, the floor, the lamp posts, the menorah
    let (ww, wh) = (COLS as i32 * T as i32, ROWS as i32 * T as i32);
    let layer = bake(images, ww, wh, |cv| {
        let hx = (DOOR - 2) as f32 * T;
        let hw = (COLS as i32 - DOOR + 2) as f32 * T;
        cv.fill_rect(hx, 0.0, hw, 11.0 * T, c("#f0e6c8"));
        cv.fill_rect(hx, T, hw, 4.0, c("#d9b03a"));
        let mut x = hx + 20.0;
        while x < COLS as f32 * T {
            cv.fill_rect(x, 2.0 * T, 8.0, 9.0 * T, c("#c8b480"));
            x += 40.0;
        }
        for &p in &l.pillars {
            cv.fill_rect(p as f32 * T + 3.0, 8.0 * T, 10.0, 3.0 * T, c("#e8dcb8"));
            cv.fill_rect(p as f32 * T + 5.0, 8.0 * T, 2.0, 3.0 * T, c("#c8b890"));
        }
        for y in 0..ROWS {
            for x in 0..COLS {
                let ch = m[y][x];
                if matches!(ch, b'#' | b'o') {
                    let top = y > 0 && !solid(m[y - 1][x]);
                    draw_floor(cv, x, y, ch, top);
                }
            }
        }
        for lp in &l.lamps {
            cv.fill_rect(lp.x - 1.0, lp.y - 16.0, 3.0, 16.0, c("#8a7a5a"));
            cv.fill_rect(lp.x - 4.0, lp.y - 18.0, 9.0, 3.0, c("#c89a40"));
        }
        let (mx, my) = (MENORAH, 11.0 * T);
        let g = c("#d9b03a");
        cv.fill_rect(mx - 2.0, my - 46.0, 4.0, 46.0, g);
        cv.fill_rect(mx - 12.0, my - 4.0, 24.0, 4.0, g);
        for i in 1..=3 {
            let r = i as f32 * 9.0;
            for yy in 0..=(r as i32 + 2) {
                for xx in -(r as i32 + 2)..=(r as i32 + 2) {
                    let (dx, dy) = (xx as f32 + 0.5, yy as f32 + 0.5);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (d - r).abs() <= 1.5 {
                        cv.fill_rect(mx + xx as f32, my - 46.0 + yy as f32, 1.0, 1.0, g);
                    }
                }
            }
        }
        for i in 0..7 {
            cv.fill_rect(mx - 27.0 + i as f32 * 9.0 - 2.0, my - 49.0, 5.0, 3.0, g);
        }
    });
    commands.spawn((sprite(layer), at(0.0, 0.0, 0.0), WORLD, Scoped));
    // the tiles that change: rubble, the cracked wall, crumbling steps (and the oil's glints)
    let tiles = [b'x', b'w', b'c'].map(|ch| {
        bake(images, 16, 16, |cv| match ch {
            b'x' => {
                cv.fill_rect(1.0, 2.0, T - 2.0, T - 2.0, c("#b8a47a"));
                cv.fill_rect(2.0, 4.0, 6.0, 5.0, c("#9a8660"));
                cv.fill_rect(9.0, 8.0, 5.0, 6.0, c("#9a8660"));
                cv.fill_rect(4.0, 1.0, 7.0, 2.0, c("#7a5a3a"));
                cv.fill_rect(10.0, 3.0, 3.0, 3.0, c("#d8c89a"));
            }
            b'w' => draw_floor(cv, 0, 0, b'w', false),
            _ => {
                cv.fill_rect(0.0, 0.0, T, 7.0, c("#d8c48a"));
                cv.fill_rect(4.0, 2.0, 1.0, 4.0, c("#a89460"));
                cv.fill_rect(10.0, 1.0, 1.0, 5.0, c("#a89460"));
                cv.fill_rect(0.0, 7.0, T, 1.0, c("#a89460"));
            }
        })
    });
    for y in 0..ROWS {
        for x in 0..COLS {
            let ch = m[y][x];
            let k = match ch {
                b'x' => 0,
                b'w' => 1,
                b'c' => 2,
                b'o' => {
                    commands.spawn((rect(c("#fff0b4cc"), 3.0, 1.0), at(0.0, 0.0, 0.1), WORLD, s(Piece::Shim { x: x as u8, y: y as u8 })));
                    continue;
                }
                _ => continue,
            };
            commands.spawn((sprite(tiles[k].clone()), at(x as f32 * T, y as f32 * T, 0.2), WORLD, s(Piece::Tile { x: x as u8, y: y as u8 })));
        }
    }
    let cup = bake(images, 8, 12, |cv| {
        let g = c("#ffd700");
        cv.fill_rect(0.0, 0.0, 8.0, 6.0, g);
        cv.fill_rect(3.0, 6.0, 2.0, 4.0, g);
        cv.fill_rect(0.0, 10.0, 8.0, 2.0, g);
    });
    commands.spawn((sprite(cup), at(l.gold.x - 4.0, l.gold.y - 12.0, 0.5), WORLD, s(Piece::Gold)));
    for (i, lp) in l.lamps.iter().enumerate() {
        commands.spawn((flame(flames, lp.x, lp.y - 18.0, 1.0, 1.0), WORLD, Visibility::Hidden, s(Piece::LampFlame(i))));
    }
    let drop = bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c("#e8a52a"));
        }
    });
    for i in 0..l.drops.len() {
        commands.spawn((sprite(drop.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    let jug = [0, 1, 2].map(|k| bake(images, 24, 30, |cv| draw_jug(cv, k)));
    let glow = bake(images, 25, 25, |cv| cv.circle(12.5, 12.5, 12.0, c("#ffdc78")));
    for (i, j) in l.jugs.iter().enumerate() {
        if j.sealed {
            commands.spawn((sprite(glow.clone()), at(0.0, 0.0, 1.9), WORLD, s(Piece::JugGlow(i))));
        }
        commands.spawn((sprite(jug[0].clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Jug(i))));
    }
    for i in 0..7 {
        let lx = MENORAH - 27.0 + i as f32 * 9.0;
        commands.spawn((flame(flames, lx + 0.5, 11.0 * T - 50.0, 1.0, 2.1), WORLD, Visibility::Hidden, s(Piece::Branch(i))));
    }
    let kohen = [-1.0f32, 0.0, 1.0].map(|st| bake(images, 16, 37, |cv| draw_kohen(cv, st, false)));
    let gadol = bake(images, 16, 37, |cv| draw_kohen(cv, 0.0, true));
    commands.spawn((Sprite { image: gadol, flip_x: true, ..default() }, Anchor::TOP_LEFT, at(l.kg.x - 8.0, l.kg.y - 36.0, 2.5), WORLD, Scoped));
    let statue: Vec<[Handle<Image>; 3]> = l
        .statues
        .iter()
        .map(|o| {
            let (w, h) = ((o.x1 - o.x0 + 1) as f32 * T, (o.y1 - o.y0 + 1) as f32 * T);
            [0, 1, 2].map(|d| bake(images, w as i32, h as i32, |cv| draw_statue(cv, w, h, o.big, d)))
        })
        .collect();
    for (i, o) in l.statues.iter().enumerate() {
        commands.spawn((sprite(statue[i][0].clone()), at(o.x0 as f32 * T, o.y0 as f32 * T, 2.6), WORLD, s(Piece::Statue(i))));
    }
    let idol = bake(images, 46, 46, draw_idol);
    commands.spawn((Sprite::from_image(idol), Anchor::CENTER, at(0.0, 0.0, 2.7), WORLD, s(Piece::Idol)));
    commands.spawn((sprite(kohen[1].clone()), at(0.0, 0.0, 3.0), WORLD, s(Piece::Kohen)));
    let q = gfx.text(images, "?", c("#3a2a1a"));
    commands.spawn((sprite(q), at(0.0, 0.0, 3.1), WORLD, s(Piece::KohenQ)));
    commands.spawn((sprite(jug[2].clone()), at(0.0, 0.0, 3.2), WORLD, Visibility::Hidden, s(Piece::Carried)));
    commands.spawn((sprite(jug[2].clone()), at(0.0, 0.0, 3.2), WORLD, Visibility::Hidden, s(Piece::Handed)));
    // the latke and its hammer
    let (lp, bp) = crate::latke::pics();
    let latke = bake(images, lp.w, lp.h, |cv| cv.pic(&lp, 0.0, 0.0, false, 1.0));
    let blink = bake(images, bp.w, bp.h, |cv| cv.pic(&bp, 0.0, 0.0, false, 1.0));
    let hammer = bake(images, 8, 15, |cv| {
        cv.fill_rect(3.0, 3.0, 2.0, 12.0, c("#8a5a2a"));
        cv.fill_rect(0.0, 0.0, 8.0, 5.0, c("#7a7a86"));
        cv.fill_rect(0.0, 0.0, 8.0, 1.0, c("#a8a8b4"));
    });
    commands.spawn((Sprite::from_image(hammer), Anchor(Vec2::new(0.0, -0.5)), at(0.0, 0.0, 4.05), WORLD, s(Piece::Hammer)));
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Body)));
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen
    commands.spawn((rect(c("#fff0c8"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    commands.spawn((rect(c("#ffd84a"), W as f32, H as f32), at(0.0, 0.0, 2.1), HUD, s(Piece::Gild)));
    let words = [0, 1, 2].map(|n| [gfx.text(images, KAN_WORDS[n], c("#7a3a10")), gfx.text(images, KAN_WORDS[n], c("#ffd84a"))]);
    for k in 0..2u8 {
        commands.spawn((sprite(words[0][k as usize].clone()), at(0.0, 0.0, 3.0 + k as f32 * 0.1), HUD, Visibility::Hidden, s(Piece::Word(k))));
    }
    for sp in 0..SPEAKERS {
        commands.spawn((rect(c("#8a7a5a"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 3 })));
        commands.spawn((rect(c("#fff6ec"), 10.0, 12.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 0 })));
        commands.spawn((rect(c("#fff6ec"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 1 })));
        commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::Bubble { s: sp, k: 2 })));
    }
    commands.spawn((sprite(Handle::default()), at(8.0, 8.0, 4.0), HUD, s(Piece::Checked)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 4.0), HUD, s(Piece::Count)));
    commands.insert_resource(View { latke, blink, kohen, jug, statue, tiles, words, card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
}

fn swap(sp: &mut Sprite, img: &Handle<Image>) {
    if sp.image != *img {
        sp.image = img.clone();
    }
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
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<TempleLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let t = l.t;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let cx = lerp(l.prev[2], l.cam, k).round();
    let (kx, ky) = (lerp(l.prev[3], l.k.x, k), lerp(l.prev[4], l.k.y, k));
    let (ix, iy) = (lerp(l.prev[5], l.idol.x, k), lerp(l.prev[6], l.idol.y, k));
    // the kan-ka-NIM punch: zoom in round (W/2, 0.7 H), a touch up
    let kk = l.kan.k;
    let z = 1.0 + kk * 0.025;
    cam.translation.x = cx + W as f32 / 2.0;
    cam.translation.y = -(H as f32 * 0.7 + kk * 2.0 + (H as f32 / 2.0 - H as f32 * 0.7) / z);
    cam.scale = Vec3::new(1.0 / z, 1.0 / z, 1.0);
    let started = l.state != Phase::Title;
    let lx = (px - 8.0).round();
    let ly = (py - 11.0).round();
    let squash = if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 };
    let bob = (kk * 3.0).round();
    let sealed = l.jugs.iter().position(|j| j.sealed);
    // the bubbles: the Kohen Gadol, then the kohen (stacked upward)
    let mut bubs: [Option<(f32, f32, f32, f32, bool, String)>; SPEAKERS] = [None, None];
    {
        let mut placed: Vec<(f32, f32, f32)> = Vec::new();
        let mut add = |slot: usize, text: &str, x: f32, y: f32| {
            let w = (W as f32 - 8.0).min(text_w(text) + 10.0);
            let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
            let mut by = (y - 14.0).max(24.0).round();
            for _ in 0..6 {
                if !placed.iter().any(|b| bx < b.0 + b.2 + 2.0 && bx + w + 2.0 > b.0 && by < b.1 + 17.0 && by + 17.0 > b.1) {
                    break;
                }
                by -= 18.0;
            }
            placed.push((bx, by, w));
            bubs[slot] = Some((bx, by, w, x.round().clamp(bx + 2.0, bx + w - 6.0) - 2.0, by + 14.0 <= y, text.to_string()));
        };
        if l.kg.say_t > 0.0 {
            add(0, &l.kg.say, l.kg.x - cx, l.kg.y - 44.0);
        }
        if l.k.say_t > 0.0 && !l.k.say.is_empty() && l.k.found {
            add(1, &l.k.say, kx - cx, ky - 40.0);
        }
    }
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Sky => *tf = at(cx - W as f32 * 0.1, -(H as f32) * 0.1, -100.0),
            Piece::Courts => {
                let h = cx * 0.5;
                *tf = at((h / 90.0).floor() * 90.0 - 90.0 + h, 0.0, -99.0);
            }
            Piece::Tile { x, y } => {
                let ch = l.map.0[y as usize][x as usize];
                show(&mut vis, matches!(ch, b'x' | b'w' | b'c'));
                let i = y as usize * COLS + x as usize;
                let sh = l.crumbles.iter().find(|c| c.0 == i).map_or(0.0, |c| ((t * 60.0 + x as f32).sin() * (c.1 * 3.0).min(1.0)).round());
                *tf = at(x as f32 * T + sh, y as f32 * T, 0.2);
                let img = match ch {
                    b'x' => &view.tiles[0],
                    b'w' => &view.tiles[1],
                    _ => &view.tiles[2],
                };
                swap(&mut sp, img);
            }
            Piece::Shim { x, y } => {
                let o = ((x as i32 * 5 + (t * 3.0).floor() as i32) % 12) as f32;
                *tf = at(x as f32 * T + o, y as f32 * T + 1.0, 0.1);
            }
            Piece::Gold => show(&mut vis, !l.gold.got),
            Piece::LampFlame(i) => {
                let lp = &l.lamps[i];
                let fl_ = (1.0 - (t - lp.flare) * 2.0).max(0.0);
                show(&mut vis, l.check.0 == lp.x || fl_ > 0.0);
                if let Some(mut f) = fl {
                    f.size = 1.0 + fl_ * 0.8;
                    f.y = lp.y - 18.0 - fl_ * 3.0;
                }
            }
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - kk * 4.0 - 5.0, 2.0);
            }
            Piece::Jug(i) => {
                let j = &l.jugs[i];
                show(&mut vis, !j.hidden && !(j.sealed && j.checked));
                let img = if j.sealed { &view.jug[2] } else if j.checked { &view.jug[1] } else { &view.jug[0] };
                swap(&mut sp, img);
                *tf = at(j.x - 12.0, j.y - bob - 28.0, 2.0);
            }
            Piece::JugGlow(i) => {
                let j = &l.jugs[i];
                show(&mut vis, !j.hidden && !j.checked);
                *tf = at(j.x - 12.5, j.y - bob - 8.0 - 12.5, 1.9);
                sp.color = Color::srgba(1.0, 1.0, 1.0, 0.25 + (t * 5.0).sin() * 0.1);
            }
            Piece::Branch(i) => {
                let n = if i < 3 { i } else if i == 3 { 6 } else { i - 1 };
                show(&mut vis, l.kg.lit as usize > n || l.state == Phase::Won);
            }
            Piece::Statue(i) => {
                let o = &l.statues[i];
                show(&mut vis, o.hp > 0);
                let full = if o.big { 3 } else { 1 };
                let d = if o.hp >= full { 0 } else if o.hp >= 2 { 1 } else { 2 };
                swap(&mut sp, &view.statue[i][d]);
                let sh = if o.shake > 0.0 { (t * 90.0).sin() * 2.0 } else { 0.0 };
                *tf = at(o.x0 as f32 * T + sh, o.y0 as f32 * T, 2.6);
            }
            Piece::Idol => {
                *tf = at(ix, iy - 22.0, 2.7);
                tf.translation.x = ix.round();
                tf.translation.y = -(iy - 22.0).round();
                tf.rotation = Quat::from_rotation_z(-if l.idol.state == IState::Lying { 1.4 } else { l.idol.rot });
            }
            Piece::Kohen => {
                let moving = l.k.found && l.p.vx.abs() > 10.0;
                let st = if moving { (l.k.bob * 9.0).sin().round() } else { 0.0 };
                swap(&mut sp, &view.kohen[(st as i32 + 1).clamp(0, 2) as usize]);
                sp.flip_x = !l.k.found || l.k.face < 0.0;
                *tf = at(kx - 8.0, ky - 36.0, 3.0);
            }
            Piece::KohenQ => {
                show(&mut vis, !l.k.found);
                *tf = at(l.k.x - 3.0, l.k.y - 48.0 - (t * 3.0).sin().abs() * 3.0, 3.1);
            }
            Piece::Carried => {
                show(&mut vis, l.jug && l.state != Phase::Won && !(l.state == Phase::Ending && l.kg.t > 1.0) && sealed.is_some());
                *tf = at(kx + l.k.face * 2.0 - 12.0, ky - 34.0 - 28.0, 3.2);
            }
            Piece::Handed => {
                show(&mut vis, l.state == Phase::Ending && l.kg.t > 1.0 && l.kg.t < 3.4);
                *tf = at(l.kg.x - 12.0 - 12.0, l.kg.y - 14.0 - 28.0, 3.2);
            }
            Piece::Hammer => {
                show(&mut vis, started);
                let sw = if l.hammer > 0.0 { ((0.25 - l.hammer) / 0.25 * std::f32::consts::PI).sin() } else { 0.0 };
                let a = -1.1 + sw * 2.4;
                let right = l.p.face >= 0.0;
                let pivot = if right { lx + 11.0 } else { lx + 5.0 };
                tf.translation = Vec3::new(pivot, -(ly + 6.0), 4.05);
                tf.rotation = Quat::from_rotation_z(if right { -a } else { a });
            }
            Piece::Body => {
                show(&mut vis, started);
                *tf = at(lx, ly - 1.0 - squash, 4.1);
                sp.flip_x = l.p.face < 0.0;
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                swap(&mut sp, if blink { &view.blink } else { &view.latke });
            }
            Piece::Foot(i) => {
                show(&mut vis, started);
                let ph = (l.p.walk.sin() * 1.5).round();
                let grounded = l.p.ground || l.state != Phase::Play;
                let (fx, fy) = match (grounded, i) {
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
                sp.color = color(c("#fff0c8").alpha((l.flash * 1.5).min(1.0)));
            }
            Piece::Gild => {
                show(&mut vis, kk > 0.0);
                sp.color = color(c("#ffd84a").alpha(kk * 0.12));
            }
            Piece::Word(n) => {
                let on = l.kan.n >= 0 && l.kan.t < 0.5 && started;
                show(&mut vis, on);
                if !on {
                    continue;
                }
                let w = l.kan.n as usize;
                let sz = if w == 2 { 3.0 } else { 2.0 };
                let a = (1.0 - l.kan.t * 2.0).max(0.0);
                let up = l.kan.t * 30.0;
                let tw = text_w(KAN_WORDS[w]) * sz;
                let x = (W as f32 / 2.0 - tw / 2.0 + (w as f32 - 1.0) * 70.0 + l.kan.x).round();
                let y = (70.0 - up).round() - 8.0 * sz;
                swap(&mut sp, &view.words[w][n as usize]);
                let o = if n == 0 { 2.0 } else { 0.0 };
                *tf = at(x + o, y + o, 3.0 + n as f32 * 0.1);
                tf.scale = Vec3::new(sz, sz, 1.0);
                sp.color = Color::srgba(1.0, 1.0, 1.0, a);
            }
            Piece::Bubble { s, k: part } => {
                let b = bubs[s].as_ref();
                show(&mut vis, b.is_some());
                let Some((bx, by, w, tx, tail, text)) = b else { continue };
                let z = 5.0 + s as f32 * 0.02;
                match part {
                    3 => {
                        *tf = at(*bx, *by, z);
                        sp.custom_size = Some(Vec2::new(*w, 14.0));
                    }
                    0 => {
                        *tf = at(bx + 1.0, by + 1.0, z + 0.001);
                        sp.custom_size = Some(Vec2::new(w - 2.0, 12.0));
                    }
                    1 => {
                        show(&mut vis, *tail);
                        sp.color = color(c("#8a7a5a"));
                        *tf = at(*tx, by + 14.0, z);
                    }
                    _ => {
                        *tf = at(bx + 5.0, by + 3.0, z + 0.005);
                        sp.image = gfx.text(&mut images, text, c("#3a1a10"));
                    }
                }
            }
            Piece::Checked => {
                show(&mut vis, started);
                let n = l.jugs.iter().filter(|j| j.checked).count();
                let s = format!("jugs checked {n}{}", if l.jug { "  PURE OIL!" } else { "" });
                sp.image = gfx.text(&mut images, &s, c("#3a2a1a"));
            }
            Piece::Count => {
                show(&mut vis, started);
                let s = if l.deaths > 0 { format!("*{} x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 8.0 - text_w(&s), 8.0, 4.0);
                sp.image = gfx.text(&mut images, &s, c("#7a4a10"));
            }
        }
    }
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
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["THE SEALED JUG", "", "The Yavanim made a mess of the", "Beis HaMikdash. Find the pure oil!", "", "< > run   ^ jump", "Space / Enter: HAMMER", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let a = format!("jugs checked {}   oil drops {}", l.checked, l.drops_got);
                let b = format!("avodah zaras smashed {}   falls {}", l.smashed, l.deaths);
                let gold = if l.got_gold { "and the GOLDEN CUP!" } else { "(a golden cup is hidden somewhere)" };
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["THE MENORAH IS LIT!", "", "One sealed jug of pure oil.", "", &a, &b, gold, &time, if more { "tap to play again" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
