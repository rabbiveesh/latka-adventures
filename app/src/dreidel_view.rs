//! I Have a Little Dreidel's look, as Bevy entities. Each area (the hills, four caves, the wrong
//! cave) is its own patch of the world, one under the other, and the camera jumps to the one
//! you're in: the hills with a dusk sky, stars and two ridges in parallax, cave mouths and
//! Yehuda; the caves dark round their torches; Rashbi and his son in the sand by the bonfire.
//! Dreidels spin as baked frames (the body squeezes, the letters go by); Yavanim are rects.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::Playing;
use crate::canvas::{Canvas, H, Rgba, W, c};
use crate::dreidel::{DreidelLevel, HIDEOUT, HILLS, Kind, LETTERS, RASHBI, ROWS, SState, State as Phase, YState};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, card_look, color, flame, rect, sprite, text_w};
use crate::latke::T;

const SPARKS: usize = 160;
const SPINS: usize = 6;
const STARS: usize = 60;
/// Speakers: the area's Yavanim (eight at most), then Sov, Yehuda, the rabbi.
const SPEAKERS: usize = 11;
/// Dreidel frames over two turns (4 pi).
const FRAMES: usize = 32;
/// Each area's patch starts this far down the world.
const PATCH: f32 = 240.0;

fn off(a: usize) -> f32 {
    a as f32 * PATCH
}

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Star(usize),
    Ridge(usize),
    Glow,
    Ember(usize),
    Water(usize),
    Fire(usize),
    Head(usize),
    Stone,
    DoorCount,
    Gold,
    LampFlame(usize, usize),
    Drop(usize, usize),
    Scroll(usize, usize),
    Glint(usize, usize),
    Little(usize, usize),
    Hammer,
    /// Part `k` of Yavan `i` in area `a`.
    Yv { a: usize, i: usize, k: Yk },
    Spin(usize),
    SpinSpark(usize, usize),
    SpinLetter(usize),
    Sov,
    SovQ,
    Body,
    Foot(usize),
    Spark(usize),
    Hint,
    Dark,
    Flash,
    Fade,
    Bubble { s: usize, k: u8 },
    Splash(u8),
    HudScrolls,
    HudLittle,
    HudCount,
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
    Spear,
    Tip,
    Shield,
    ArmA,
    ArmB,
}

const YKS: [Yk; 16] = [Yk::LegA, Yk::LegB, Yk::Tunic, Yk::Belt, Yk::Face, Yk::Helm, Yk::Helm2, Yk::Plume, Yk::EyeA, Yk::EyeB, Yk::Mouth, Yk::Spear, Yk::Tip, Yk::Shield, Yk::ArmA, Yk::ArmB];

const LOOK: CardLook = CardLook { rect: (36.0, 18.0, W as f32 - 72.0, H as f32 - 36.0), bg: "#0e0a1edb", border: "#ffd84a", title: "#ffd84a", text: "#f6eee8", top: 28.0 };

/// The four letters as 5x6 pictures (nun, gimel, hei, shin).
const GLYPHS: [[&str; 6]; 4] = [
    [".###.", "...#.", "...#.", "...#.", "...#.", ".###."],
    [".##..", "..#..", "..#..", "..#..", ".##..", "#..#."],
    ["####.", "...#.", "#..#.", "#..#.", "#..#.", "#..#."],
    ["#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", ".###."],
];

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Red,
    Gold,
    Face,
}

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    red: Vec<Handle<Image>>,
    gold: Vec<Handle<Image>>,
    face: Vec<Handle<Image>>,
    fallen: [Handle<Image>; 4],
    big: [Handle<Image>; 4],
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

fn star(i: usize) -> (f32, f32, usize) {
    (((i * 137) % (146 * 16)) as f32, ((i * 53) % (5 * 16)) as f32, i % 3)
}

/// The top half of an ellipse (canvas `ellipse(.., PI, 0)`).
fn half_ellipse(cv: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, col: Rgba) {
    let r0 = (y - ry).floor() as i32;
    for yy in r0..y.ceil() as i32 {
        let dy = y - (yy as f32 + 0.5);
        if dy < 0.0 {
            continue;
        }
        let half = rx * (1.0 - (dy / ry) * (dy / ry)).max(0.0).sqrt();
        let (x0, x1) = ((x - half).round(), (x + half).round());
        if x1 > x0 {
            cv.fill_rect(x0, yy as f32, x1 - x0, 1.0, col);
        }
    }
}

/// A glyph squeezed into `w` columns, its top-left at (x, y), each pixel `s` big.
fn glyph(cv: &mut Canvas, k: usize, x: f32, y: f32, w: f32, s: f32, col: Rgba) {
    let cols = (w.round() as i32).max(1);
    for (r, row) in GLYPHS[k].iter().enumerate() {
        let row = row.as_bytes();
        for cx in 0..cols {
            let gx = ((cx as f32 + 0.5) / cols as f32 * 5.0 / s).floor() as usize;
            if gx < 5 && row[gx] == b'#' {
                cv.fill_rect(x + cx as f32, y + r as f32 * s, 1.0, s, col);
            }
        }
    }
}

/// The JS's `drawDreidel` with its point at (11, 17) of a 22x18 picture.
fn draw_dreidel(cv: &mut Canvas, spin: f32, look: Look, letter: Option<usize>) {
    let (x, y) = (11.0, 17.0);
    let co = spin.cos();
    let w = 5.0 + co.abs() * 1.5;
    let k = ((spin / std::f32::consts::PI).floor() as i64).rem_euclid(4) as usize;
    let (handle, body, side) = match look {
        Look::Gold => ("#b08a10", "#ffd84a", "#e0b020"),
        Look::Face => ("#7a8ab0", "#c8d4f0", "#9aa8d0"),
        Look::Red => ("#a0302a", "#e05a4a", "#b83a30"),
    };
    cv.fill_rect(x - 1.0, y - 17.0, 2.0, 4.0, c(handle));
    cv.fill_rect(x - w, y - 13.0, w * 2.0, 9.0, c(body));
    cv.fill_rect(if co > 0.0 { x - w } else { x + w - 2.0 }, y - 13.0, 2.0, 9.0, c(side));
    for r in 0..4 {
        let hw = w * (4.0 - r as f32 - 0.5) / 4.0;
        cv.fill_rect(x - hw, y - 4.0 + r as f32, hw * 2.0, 1.0, c(side));
    }
    if look == Look::Face {
        let k = c("#1a1020");
        cv.fill_rect(x - 3.0, y - 10.0, 2.0, 2.0, k);
        cv.fill_rect(x + 1.0, y - 10.0, 2.0, 2.0, k);
        cv.fill_rect(x - 1.0, y - 7.0, 3.0, 1.0, k);
    } else {
        let l = letter.unwrap_or(k);
        let gw = 6.0 * co.abs() + 0.5;
        glyph(cv, l, x - gw / 2.0, y - 11.0, gw, 1.0, c(if look == Look::Gold { "#7a5a00" } else { "#fff3c0" }));
    }
}

fn frames(images: &mut Assets<Image>, look: Look) -> Vec<Handle<Image>> {
    (0..FRAMES).map(|i| bake(images, 22, 18, |cv| draw_dreidel(cv, i as f32 / FRAMES as f32 * 4.0 * std::f32::consts::PI, look, None))).collect()
}

fn frame_of(spin: f32) -> usize {
    ((spin / (4.0 * std::f32::consts::PI) * FRAMES as f32).floor() as i64).rem_euclid(FRAMES as i64) as usize
}

/// A dreidel sprite: its point is its translation.
fn dreidel_sprite(img: Handle<Image>) -> (Sprite, Anchor) {
    (Sprite::from_image(img), Anchor(Vec2::new(0.0, 0.5 - 17.0 / 18.0)))
}

fn place(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x.round(), -y.round(), z)
}

fn draw_scroll(cv: &mut Canvas, x: f32, y: f32) {
    cv.fill_rect(x - 5.0, y - 16.0, 2.0, 16.0, c("#6a3a1a"));
    cv.fill_rect(x + 3.0, y - 16.0, 2.0, 16.0, c("#6a3a1a"));
    cv.fill_rect(x - 6.0, y - 17.0, 4.0, 2.0, c("#c89a40"));
    cv.fill_rect(x + 2.0, y - 17.0, 4.0, 2.0, c("#c89a40"));
    cv.fill_rect(x - 6.0, y - 13.0, 12.0, 11.0, c("#2a4ab0"));
    let g = c("#ffd84a");
    cv.fill_rect(x - 3.0, y - 11.0, 6.0, 1.0, g);
    cv.fill_rect(x - 3.0, y - 10.0, 1.0, 2.0, g);
    cv.fill_rect(x, y - 10.0, 1.0, 2.0, g);
    cv.fill_rect(x + 2.0, y - 10.0, 1.0, 2.0, g);
    cv.fill_rect(x - 4.0, y - 5.0, 8.0, 1.0, g);
}

/// A soft round glow (radius r, alpha a at the middle).
fn glow(images: &mut Assets<Image>, r: i32, col: &str, a: f32) -> Handle<Image> {
    let base = c(col);
    bake(images, r * 2, r * 2, |cv| {
        for y in 0..r * 2 {
            for x in 0..r * 2 {
                let d = ((x as f32 + 0.5 - r as f32).powi(2) + (y as f32 + 0.5 - r as f32).powi(2)).sqrt() / r as f32;
                if d < 1.0 {
                    cv.blend(x, y, base.alpha(a * (1.0 - d)));
                }
            }
        }
    })
}

fn draw_tiles(cv: &mut Canvas, l: &DreidelLevel, a: usize, y0: f32) {
    let ar = &l.areas[a];
    let over = ar.kind == Kind::Over;
    let m = &ar.map;
    for y in 0..ROWS {
        for x in 0..ar.cols {
            let ch = m[y][x];
            let (px, py) = (x as f32 * T, y as f32 * T + y0);
            match ch {
                b'#' | b'f' => {
                    let top = y > 0 && m[y - 1][x] != b'#' && m[y - 1][x] != b'f';
                    cv.fill_rect(px, py, T, T, c(if over { "#c8a878" } else { "#4a3a44" }));
                    let sp = c(if over { "#a8865a" } else { "#3a2c36" });
                    cv.fill_rect(px + ((x * 7) % 11) as f32, py + ((y * 5) % 9) as f32 + 3.0, 4.0, 2.0, sp);
                    cv.fill_rect(px + ((x * 3) % 9) as f32 + 2.0, py + 11.0, 3.0, 2.0, sp);
                    if top && over {
                        cv.fill_rect(px, py, T, 3.0, c("#7a8a3a"));
                        if x % 3 == 0 {
                            cv.fill_rect(px + 5.0, py - 3.0, 2.0, 3.0, c("#5a6a2a"));
                        }
                        if x % 4 == 1 {
                            cv.fill_rect(px + 10.0, py - 2.0, 3.0, 2.0, c("#5a6a2a"));
                        }
                    }
                    if top && !over {
                        cv.fill_rect(px, py, T, 2.0, c("#6a5660"));
                    }
                    if ch == b'f' {
                        cv.fill_rect(px + 3.0, py + 6.0, 10.0, 1.0, c("#00000014"));
                    }
                }
                b'=' => {
                    cv.fill_rect(px, py, T, 5.0, c("#9a7a52"));
                    cv.fill_rect(px, py, T, 2.0, c("#c8a878"));
                    cv.fill_rect(px, py + 5.0, T, 1.0, c("#00000040"));
                }
                b'D' => cv.fill_rect(px, py, T, T, c("#140c10")),
                _ => {}
            }
        }
    }
}

pub fn spawn(l: &DreidelLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    // the hills: the dusk sky, stars, two ridges
    let hw = l.areas[HILLS].cols as f32 * T;
    let sky = bake(images, 1, H, |cv| {
        let stops = [(0.0, [0x2a, 0x24, 0x58]), (0.55, [0xa8, 0x50, 0x7a]), (1.0, [0xf0, 0xa0, 0x60])];
        for y in 0..H {
            let f = y as f32 / (H - 1) as f32;
            let k = if f < 0.55 { 0 } else { 1 };
            let (f0, a) = stops[k];
            let (f1, b) = stops[k + 1];
            let u = (f - f0) / (f1 - f0);
            let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u).round() as u8;
            cv.fill_rect(0.0, y as f32, 1.0, 1.0, Rgba::rgb(mix(0), mix(1), mix(2)));
        }
    });
    commands.spawn((Sprite { image: sky, custom_size: Some(Vec2::new(hw + W as f32, H as f32)), ..default() }, Anchor::TOP_LEFT, at(-(W as f32) / 2.0, 0.0, -100.0), WORLD, Scoped));
    for i in 0..STARS {
        let (x, y, k) = star(i);
        commands.spawn((rect(c(if k > 0 { "#ffffff" } else { "#c0b8e8" }), 1.0, 1.0), at(x, y, -99.8), WORLD, s(Piece::Star(i))));
    }
    for (k, (spd, col, base, amp)) in [(0.25f32, "#5a3a6a", 8.2f32, 60.0f32), (0.5, "#7a4a5a", 9.5, 46.0)].into_iter().enumerate() {
        let len = ((hw - W as f32) * spd + W as f32 + 32.0) as i32;
        let img = bake(images, len, H, |cv| {
            let hgt = |u: f32| {
                let wx = u / 16.0;
                base * T - ((wx * 0.9).sin() * 0.6 + (wx * 0.37 + 1.0).sin() * 0.8 + (wx * 2.3).sin() * 0.15).abs() * amp
            };
            for u in 0..len {
                let k0 = (u as f32 / 16.0).floor() * 16.0;
                let f = (u as f32 - k0) / 16.0;
                let top = hgt(k0) + (hgt(k0 + 16.0) - hgt(k0)) * f;
                cv.fill_rect(u as f32, top.round(), 1.0, H as f32 - top.round(), c(col));
            }
        });
        commands.spawn((sprite(img), at(0.0, 0.0, -99.5 + k as f32 * 0.1), WORLD, s(Piece::Ridge(k))));
    }
    // each area's patch: backdrop, cave mouths and doors, torches, the wrong cave's scene, tiles
    let torch_glow = glow(images, 60, "#ffb450", 0.28);
    for (a, ar) in l.areas.iter().enumerate() {
        let (w, y0) = (ar.cols as i32 * T as i32, off(a));
        let over = ar.kind == Kind::Over;
        let rb = a == RASHBI;
        if !over {
            commands.spawn((rect(c(if rb { "#3a2418" } else { "#1e1622" }), w as f32 + W as f32, H as f32), at(-(W as f32) / 2.0, y0, -100.0), WORLD, Scoped));
        }
        let layer = bake(images, w, H, |cv| {
            if !over {
                for i in 0..40usize {
                    let (x, y) = (((i * 97) % (ar.cols * 16)) as f32, 2.0 * T + ((i * 41) % (9 * 16)) as f32);
                    cv.fill_rect(x, y, 10.0 + (i % 7) as f32, 4.0 + (i % 3) as f32, c(if rb { "#4a3020" } else { "#2a2030" }));
                }
            }
            for &(ox, oy, _) in &ar.outcrops {
                half_ellipse(cv, ox, oy, 26.0, 34.0, c("#8a6a52"));
                cv.fill_rect(ox - 18.0, oy - 26.0, 8.0, 3.0, c("#a8866a"));
                cv.fill_rect(ox + 6.0, oy - 18.0, 10.0, 3.0, c("#a8866a"));
                half_ellipse(cv, ox, oy, 10.0, 20.0, c("#140c10"));
            }
            if !over {
                for d in &ar.doors {
                    half_ellipse(cv, d.x, d.y, 10.0, 22.0, c(if rb { "#f0a060" } else { "#c88a5a" }));
                    half_ellipse(cv, d.x, d.y, 6.0, 16.0, c("#ffe6b480"));
                }
            }
            if rb {
                // the spring, the carob tree, the logs, the sand, their books
                cv.fill_rect(20.0 * T, 11.0 * T + 10.0, 2.0 * T, 6.0, c("#3a6ab0"));
                cv.fill_rect(21.0 * T + 4.0, 2.0 * T, 2.0, 9.0 * T + 10.0, c("#9ac8f0"));
                cv.fill_rect(18.0 * T + 6.0, 6.0 * T, 5.0, 6.0 * T, c("#5a3a1a"));
                cv.ellipse(18.0 * T + 8.0, 5.0 * T + 8.0, 30.0, 18.0, 0.0, c("#2a6a2a"));
                for i in 0..6 {
                    cv.fill_rect(18.0 * T - 12.0 + i as f32 * 8.0, 6.0 * T + 6.0 + (i % 2) as f32 * 4.0, 2.0, 8.0, c("#5a2a10"));
                }
                cv.fill_rect(8.0 * T + 8.0 - 12.0, 12.0 * T - 3.0, 24.0, 3.0, c("#6a3a1a"));
                half_ellipse(cv, 15.0 * T + 8.0, 12.0 * T, 50.0, 10.0, c("#d9c08a"));
                for hx in [l.rashbi.x, l.rashbi.x + 26.0] {
                    cv.fill_rect(hx - 8.0, 12.0 * T - 6.0, 16.0, 4.0, c("#f6e6b0"));
                    cv.fill_rect(hx - 1.0, 12.0 * T - 6.0, 1.0, 4.0, c("#8a6a42"));
                }
            }
            for &(tx, ty) in &ar.torches {
                cv.fill_rect(tx - 1.0, ty, 3.0, 8.0, c("#5a3a20"));
            }
            for lp in &ar.lamps {
                cv.fill_rect(lp.x - 1.0, lp.y - 18.0, 3.0, 18.0, c("#5a4a3a"));
                cv.fill_rect(lp.x - 3.0, lp.y - 20.0, 7.0, 3.0, c("#8a6a42"));
                cv.ellipse(lp.x, lp.y - 24.0, 3.0, 2.0, 0.0, c("#5a4a3a"));
            }
            draw_tiles(cv, l, a, 0.0);
        });
        for &(tx, ty) in &ar.torches {
            commands.spawn((sprite(torch_glow.clone()), at(tx - 60.0, ty - 60.0 + y0, -99.0), WORLD, Scoped));
            commands.spawn((flame(flames, tx, ty + 2.0 + y0, 1.3, 0.2), WORLD, Scoped));
        }
        commands.spawn((sprite(layer), at(0.0, y0, 0.0), WORLD, Scoped));
        for (i, lp) in ar.lamps.iter().enumerate() {
            commands.spawn((flame(flames, lp.x, lp.y - 20.0 + y0, 1.3, 1.0), WORLD, Visibility::Hidden, s(Piece::LampFlame(a, i))));
        }
        for (i, &(ox, oy, fire)) in ar.outcrops.iter().enumerate() {
            if fire {
                let em = bake(images, 12, 11, |cv| half_ellipse(cv, 6.0, 11.0, 6.0, 11.0, c("#ff9632")));
                commands.spawn((sprite(em), at(ox - 6.0, oy - 11.0 + y0, 0.1), WORLD, s(Piece::Ember(i))));
            }
        }
    }
    // the wrong cave's moving parts
    let y0 = off(RASHBI);
    let rglow = glow(images, 150, "#ffaa3c", 0.36);
    commands.spawn((sprite(rglow), at(8.0 * T + 8.0 - 150.0, 11.0 * T - 150.0 + y0, 0.3), WORLD, s(Piece::Glow)));
    for i in 0..4 {
        commands.spawn((rect(c("#9ac8f0"), 3.0, 1.0), at(0.0, 0.0, 0.4), WORLD, s(Piece::Water(i))));
    }
    let tri = bake(images, 5, 20, |cv| {
        for r in 0..20 {
            let hw = 2.5 * (r as f32 + 0.5) / 20.0;
            cv.fill_rect(2.5 - hw, r as f32, hw * 2.0, 1.0, c("#ffffff"));
        }
    });
    for i in 0..5 {
        commands.spawn((Sprite { image: tri.clone(), color: color(c(if i % 2 == 1 { "#ff8a2a" } else { "#ffd84a" })), ..default() }, Anchor::TOP_LEFT, at(0.0, 0.0, 0.45), WORLD, s(Piece::Fire(i))));
    }
    for (i, (beard, kip)) in [("#f0f0f0", "#1a1a1a"), ("#7a5a3a", "#2a2a6a")].into_iter().enumerate() {
        let head = bake(images, 14, 19, |cv| {
            let (hx, hy) = (7.0, 8.0);
            cv.ellipse(hx, hy, 6.0, 6.0, 0.0, c("#e0b088"));
            for yy in 0..6 {
                let dy = yy as f32 + 0.5;
                let half = 6.0 * (1.0 - (dy / 6.0).powi(2)).max(0.0).sqrt();
                cv.fill_rect(hx - half, hy + 5.0 + yy as f32, half * 2.0, 1.0, c(beard));
            }
            cv.fill_rect(hx - 4.0, hy - 7.0, 8.0, 3.0, c(kip));
            cv.fill_rect(hx - 3.0, hy - 2.0, 1.0, 2.0, c("#1a1020"));
            cv.fill_rect(hx + 2.0, hy - 2.0, 1.0, 2.0, c("#1a1020"));
        });
        commands.spawn((sprite(head), at(0.0, 0.0, 0.5), WORLD, s(Piece::Head(i))));
    }
    // the hideout's stone door and its count
    let hy = off(HILLS);
    let stone = bake(images, 16, 64, |cv| {
        for r in 0..4 {
            cv.fill_rect(0.0, r as f32 * T, T, T, c("#8a8a90"));
            cv.fill_rect(2.0, r as f32 * T + 2.0, T - 4.0, T - 4.0, c("#6a6a74"));
        }
    });
    commands.spawn((sprite(stone), at(HIDEOUT * T, 2.0 * T + hy, 0.5), WORLD, s(Piece::Stone)));
    commands.spawn((sprite(Handle::default()), at(HIDEOUT * T - 6.0, 3.0 * T - 12.0 + hy, 0.6), WORLD, s(Piece::DoorCount)));
    // Yehuda and his hammer
    let (yx, yb) = (l.yehuda.x, l.yehuda.y + hy);
    let yeh = bake(images, 14, 31, |cv| {
        let (x, b) = (7.0, 31.0);
        cv.fill_rect(x - 4.0, b - 6.0, 3.0, 6.0, c("#5a3a20"));
        cv.fill_rect(x + 1.0, b - 6.0, 3.0, 6.0, c("#5a3a20"));
        cv.fill_rect(x - 7.0, b - 20.0, 14.0, 14.0, c("#3a5ab0"));
        cv.fill_rect(x - 7.0, b - 12.0, 14.0, 2.0, c("#f0f0f0"));
        cv.fill_rect(x - 5.0, b - 28.0, 10.0, 8.0, c("#e0b088"));
        cv.fill_rect(x - 5.0, b - 22.0, 10.0, 3.0, c("#3a2410"));
        cv.fill_rect(x - 6.0, b - 31.0, 12.0, 4.0, c("#9a9aaa"));
        cv.fill_rect(x - 3.0, b - 26.0, 1.0, 2.0, c("#1a1020"));
        cv.fill_rect(x + 2.0, b - 26.0, 1.0, 2.0, c("#1a1020"));
    });
    commands.spawn((sprite(yeh), at(yx - 7.0, yb - 31.0, 2.4), WORLD, Scoped));
    let hammer = bake(images, 10, 22, |cv| {
        cv.fill_rect(4.0, 4.0, 2.0, 18.0, c("#8a6a42"));
        cv.fill_rect(0.0, 0.0, 10.0, 6.0, c("#7a7a8a"));
    });
    commands.spawn((Sprite::from_image(hammer), Anchor(Vec2::new(0.0, 0.5 - 20.0 / 22.0)), place(yx + 9.0, yb - 14.0, 2.5), WORLD, s(Piece::Hammer)));
    // the dreidel frames
    let red = frames(images, Look::Red);
    let gold = frames(images, Look::Gold);
    let face = frames(images, Look::Face);
    let fallen = [0, 1, 2, 3].map(|k| bake(images, 22, 18, |cv| draw_dreidel(cv, 0.0, Look::Red, Some(k))));
    let big = [0, 1, 2, 3].map(|k| bake(images, 10, 12, |cv| glyph(cv, k, 0.0, 0.0, 10.0, 2.0, c("#fff3c0"))));
    // the things in each area
    let drop = bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c("#e8a52a"));
        }
    });
    let scroll = bake(images, 12, 17, |cv| draw_scroll(cv, 6.0, 17.0));
    commands.spawn((dreidel_sprite(gold[0].clone()), place(0.0, 0.0, 2.0), WORLD, s(Piece::Gold)));
    for (a, ar) in l.areas.iter().enumerate() {
        for i in 0..ar.drops.len() {
            commands.spawn((sprite(drop.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Drop(a, i))));
        }
        for i in 0..ar.scrolls.len() {
            commands.spawn((sprite(scroll.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Scroll(a, i))));
            commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 2.1), WORLD, s(Piece::Glint(a, i))));
        }
        for i in 0..ar.dreidels.len() {
            let mut tf = place(0.0, 0.0, 2.0);
            tf.scale = Vec3::new(0.8, 0.8, 1.0);
            commands.spawn((dreidel_sprite(red[0].clone()), tf, WORLD, s(Piece::Little(a, i))));
        }
        // the Yavanim
        let shield = bake(images, 11, 11, |cv| {
            cv.circle(5.5, 5.5, 5.0, c("#b07a30"));
            cv.fill_rect(4.5, 4.5, 2.0, 2.0, c("#e0b050"));
        });
        for i in 0..ar.yavanim.len() {
            for k in YKS {
                let z = 3.0 + i as f32 * 0.02;
                let bundle = if k == Yk::Shield { sprite(shield.clone()) } else { rect(c("#ffffff"), 1.0, 1.0) };
                commands.spawn((bundle, at(0.0, 0.0, z), WORLD, s(Piece::Yv { a, i, k })));
            }
        }
    }
    // dreidels out spinning, Sov
    for j in 0..SPINS {
        commands.spawn((dreidel_sprite(red[0].clone()), place(0.0, 0.0, 3.8), WORLD, Visibility::Hidden, s(Piece::Spin(j))));
        for k in 0..3 {
            commands.spawn((rect(c("#ffffff80"), 2.0, 1.0), at(0.0, 0.0, 3.85), WORLD, Visibility::Hidden, s(Piece::SpinSpark(j, k))));
        }
        commands.spawn((sprite(big[0].clone()), at(0.0, 0.0, 3.9), WORLD, Visibility::Hidden, s(Piece::SpinLetter(j))));
    }
    commands.spawn((dreidel_sprite(face[0].clone()), place(0.0, 0.0, 3.7), WORLD, s(Piece::Sov)));
    let q = gfx.text(images, "?", c("#ffffff"));
    commands.spawn((sprite(q), at(0.0, 0.0, 3.75), WORLD, s(Piece::SovQ)));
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
    let arrow = bake(images, 7, 8, |cv| {
        cv.fill_rect(2.0, 0.0, 3.0, 4.0, c("#fff3c0"));
        for r in 0..4 {
            cv.fill_rect(r as f32, 4.0 + r as f32, 7.0 - 2.0 * r as f32, 1.0, c("#fff3c0"));
        }
    });
    commands.spawn((sprite(arrow), at(0.0, 0.0, 6.5), WORLD, Visibility::Hidden, s(Piece::Hint)));
    // the screen
    commands.spawn((rect(c("#000000"), W as f32, H as f32), at(0.0, 0.0, 1.0), HUD, s(Piece::Dark)));
    commands.spawn((rect(c("#fff0c8"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    commands.spawn((rect(c("#000000"), W as f32, H as f32), at(0.0, 0.0, 2.1), HUD, s(Piece::Fade)));
    for sp in 0..SPEAKERS {
        commands.spawn((rect(c("#fff6ec"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 0 })));
        commands.spawn((rect(c("#fff6ec"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble { s: sp, k: 1 })));
        commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::Bubble { s: sp, k: 2 })));
    }
    // WRONG CAVE!
    commands.spawn((rect(c("#140808"), W as f32, H as f32), at(0.0, 0.0, 6.0), HUD, Visibility::Hidden, s(Piece::Splash(0))));
    let wc = gfx.text(images, "WRONG CAVE!", c("#3a0a0a"));
    let mut tf = at(0.0, 0.0, 6.1);
    tf.scale = Vec3::new(3.0, 3.0, 1.0);
    commands.spawn((sprite(wc), tf, HUD, Visibility::Hidden, s(Piece::Splash(1))));
    let wc = gfx.text(images, "WRONG CAVE!", c("#ffd84a"));
    commands.spawn((sprite(wc), tf, HUD, Visibility::Hidden, s(Piece::Splash(2))));
    let sub = "this one is for Lag BaOmer";
    let st = gfx.text(images, sub, c("#fff3c0"));
    commands.spawn((sprite(st), at(W as f32 / 2.0 - text_w(sub) / 2.0, H as f32 / 2.0 + 8.0 + 22.0 - 8.0, 6.2), HUD, Visibility::Hidden, s(Piece::Splash(3))));
    // the HUD
    let hs = bake(images, 12, 17, |cv| draw_scroll(cv, 6.0, 17.0));
    let mut tf = at(12.0 - 6.0 * 0.8, 20.0 - 17.0 * 0.8, 4.0);
    tf.scale = Vec3::new(0.8, 0.8, 1.0);
    commands.spawn((sprite(hs), tf, HUD, s(Piece::HudScrolls)));
    let mut tf = place(76.0, 19.0, 4.0);
    tf.scale = Vec3::new(0.7, 0.7, 1.0);
    commands.spawn((dreidel_sprite(red[0].clone()), tf, HUD, Scoped));
    commands.spawn((sprite(Handle::default()), at(22.0, 9.0, 4.0), HUD, s(Piece::HudCount)));
    commands.spawn((sprite(Handle::default()), at(84.0, 9.0, 4.0), HUD, s(Piece::HudLittle)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 4.0), HUD, s(Piece::Count)));
    commands.insert_resource(View { latke, blink, red, gold, face, fallen, big, card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
}

fn put(tf: &mut Transform, sp: &mut Sprite, x: f32, y: f32, w: f32, h: f32, z: f32) {
    *tf = at(x, y, z);
    sp.custom_size = Some(Vec2::new(w, h));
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
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<DreidelLevel>()) else { return };
    let view = &mut *view;
    let same = l.prev[5] as usize == l.a;
    let k = if same { fixed.overstep_fraction().clamp(0.0, 1.0) } else { 1.0 };
    let t = l.t;
    let a = l.a;
    let ar = l.area();
    let y0 = off(a);
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let cx = lerp(l.prev[2], l.cam, k).round();
    let (sx, sy) = (lerp(l.prev[3], l.s.x, k), lerp(l.prev[4], l.s.y, k));
    cam.translation.x = cx + W as f32 / 2.0;
    cam.translation.y = -(y0 + H as f32 / 2.0);
    let started = l.state != Phase::Title;
    let lx = (px - 8.0).round();
    let ly = (py - 11.0).round();
    let squash = if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 };
    let inside = l.state == Phase::Won && l.p.x > HIDEOUT * T + 4.0;
    // the speech bubbles, stacked as the JS stacks them: (box x, y, w, tail x, text)
    let mut bubs: Vec<Option<(f32, f32, f32, f32, bool, String)>> = vec![None; SPEAKERS];
    {
        let mut placed: Vec<(f32, f32, f32)> = Vec::new();
        let mut add = |slot: usize, text: &str, x: f32, y: f32| {
            let w = (W as f32 - 8.0).min(text_w(text) + 10.0);
            let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
            let mut by = (y - 14.0).max(26.0).round();
            for k in 0..6 {
                if !placed.iter().any(|b| bx < b.0 + b.2 + 2.0 && bx + w + 2.0 > b.0 && by < b.1 + 17.0 && by + 17.0 > b.1) {
                    break;
                }
                by = if by - 18.0 < 26.0 { by + 18.0 * (k + 1) as f32 } else { by - 18.0 };
            }
            placed.push((bx, by, w));
            bubs[slot] = Some((bx, by, w, x.round().clamp(bx + 2.0, bx + w - 6.0) - 2.0, by + 14.0 <= y, text.to_string()));
        };
        let out = l.s.out.and_then(|id| l.spins.iter().find(|s| s.area == a && s.id == id));
        if l.s.say_t > 0.0 && !l.s.say.is_empty() && l.s.found {
            let (bx, by) = out.map_or((sx, sy), |s| (s.x, s.y));
            add(8, &l.s.say, bx - cx, by - 22.0);
        }
        for (i, y) in ar.yavanim.iter().enumerate().take(8) {
            if y.say_t > 0.0 && !y.say.is_empty() && y.state != YState::Gone && y.x > cx - 8.0 && y.x < cx + W as f32 + 8.0 {
                add(i, &y.say, y.x - cx, y.y - 32.0);
            }
        }
        if a == HILLS && l.yehuda.say_t > 0.0 {
            add(9, &l.yehuda.say, l.yehuda.x - cx, l.yehuda.y - 36.0);
        }
        if a == RASHBI && l.rashbi.say_t > 0.0 {
            let hx = if l.rashbi.son { l.rashbi.x + 26.0 } else { l.rashbi.x };
            add(10, &l.rashbi.say, hx - cx, 12.0 * T - 22.0);
        }
    }
    let door = (l.state == Phase::Play).then(|| l.at_door()).flatten().map(|i| (ar.doors[i].x, ar.doors[i].y));
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Star(i) => {
                let (x, _, _) = star(i);
                show(&mut vis, (t * 2.0 + x).sin() > -0.3);
            }
            Piece::Ridge(i) => {
                let spd = if i == 0 { 0.25 } else { 0.5 };
                *tf = at(cx - (cx * spd).round(), 0.0, -99.5 + i as f32 * 0.1);
            }
            Piece::Glow => sp.color = Color::srgba(1.0, 1.0, 1.0, ((0.18 + (t * 9.0).sin() * 0.03) / 0.18).min(1.0)),
            Piece::Ember(_) => {
                let fl = 0.5 + (t * 9.0).sin() * 0.2;
                sp.color = Color::srgba(1.0, 1.0, 1.0, fl);
                let (ox, oy, _) = l.areas[HILLS].outcrops.iter().copied().find(|o| o.2).unwrap_or_default();
                let h = 9.0 + (t * 7.0).sin() * 2.0;
                *tf = at(ox - 6.0, oy - h + off(HILLS), 0.1);
                tf.scale = Vec3::new(1.0, h / 11.0, 1.0);
            }
            Piece::Water(i) => *tf = at(20.0 * T + 4.0 + i as f32 * 7.0, 11.0 * T + 10.0 + ((t * 4.0 + i as f32).sin()).round() + off(RASHBI), 0.4),
            Piece::Fire(i) => {
                let h = 14.0 + (t * 9.0 + i as f32 * 1.7).sin() * 5.0;
                let (fx, fy) = (8.0 * T + 8.0, 12.0 * T);
                *tf = at(fx - 10.0 + i as f32 * 5.0, fy - 3.0 - h + off(RASHBI), 0.45);
                sp.custom_size = Some(Vec2::new(5.0, h));
            }
            Piece::Head(i) => {
                let hx = l.rashbi.x + i as f32 * 26.0;
                let hy = 12.0 * T - 12.0 + (t * 2.2 + hx).sin() * 0.8;
                *tf = at(hx - 7.0, hy - 8.0 + off(RASHBI), 0.5);
            }
            Piece::Stone => show(&mut vis, !l.open),
            Piece::DoorCount => {
                show(&mut vis, !l.open);
                sp.image = gfx.text(&mut images, &format!("{}/10", l.scrolls.min(10)), c("#ffd84a"));
            }
            Piece::Gold => {
                let g = l.areas[HILLS].gold.as_ref();
                show(&mut vis, g.is_some_and(|g| !g.got));
                if let Some(g) = g {
                    *tf = place(g.x, g.y + (t * 4.0).sin() * 1.5 - 2.0 + off(HILLS), 2.0);
                    swap(&mut sp, &view.gold[frame_of(t * 3.0)]);
                }
            }
            Piece::LampFlame(aa, i) => {
                let lp = &l.areas[aa].lamps[i];
                show(&mut vis, l.check.0 == aa && l.check.1 == lp.x);
                if let Some(mut f) = fl {
                    let flare = (1.0 - (t - lp.flare) * 2.0).max(0.0);
                    f.size = 1.3 + flare * 0.7;
                }
            }
            Piece::Drop(aa, i) => {
                let d = &l.areas[aa].drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0 + off(aa), 2.0);
            }
            Piece::Scroll(aa, i) => {
                let s = &l.areas[aa].scrolls[i];
                show(&mut vis, !s.got);
                *tf = at(s.x - 6.0, s.y - 1.0 + (t * 3.0 + s.x).sin() - 17.0 + off(aa), 2.0);
            }
            Piece::Glint(aa, i) => {
                let s = &l.areas[aa].scrolls[i];
                show(&mut vis, !s.got && (t * 1.3 + s.x) % 2.0 < 0.2);
                *tf = at(s.x + 3.0, s.y - 15.0 + off(aa), 2.1);
            }
            Piece::Little(aa, i) => {
                let d = &l.areas[aa].dreidels[i];
                show(&mut vis, !d.got);
                let mut p = place(d.x, d.y + off(aa), 2.0);
                p.scale = Vec3::new(0.8, 0.8, 1.0);
                *tf = p;
                swap(&mut sp, &view.red[frame_of(t * 2.0 + d.x)]);
            }
            Piece::Hammer => {
                let sw = if l.state == Phase::Won { (t * 8.0).sin() * 0.5 } else { 0.0 };
                tf.rotation = Quat::from_rotation_z(-(-0.3 + sw));
            }
            Piece::Yv { a: aa, i, k: part } => {
                let y = &l.areas[aa].yavanim[i];
                if y.state == YState::Gone {
                    show(&mut vis, false);
                    continue;
                }
                let (x, b) = (y.x.round(), y.y.round() + off(aa));
                let watch = matches!(y.state, YState::Watch | YState::React);
                let spin_x = y.spin.and_then(|id| l.spins.iter().find(|s| s.id == id)).map_or(0.0, |s| s.x);
                let still = watch && (spin_x + y.slot - y.x).abs() < 3.0;
                let step = (y.bob * if y.state == YState::March { 14.0 } else { 9.0 }).sin() * if still { 0.0 } else { 1.5 };
                let jump = if y.state == YState::React { (y.bob * 10.0).sin().abs() * 3.0 } else { 0.0 };
                let bb = b - jump;
                let face = y.dir;
                let z = 3.0 + i as f32 * 0.02;
                let mut on = true;
                match part {
                    Yk::LegA => put(&mut tf, &mut sp, x - 4.0 + step, bb - 4.0, 3.0, 4.0, z),
                    Yk::LegB => put(&mut tf, &mut sp, x + 1.0 - step, bb - 4.0, 3.0, 4.0, z),
                    Yk::Tunic => put(&mut tf, &mut sp, x - 6.0, bb - 14.0, 12.0, 10.0, z),
                    Yk::Belt => put(&mut tf, &mut sp, x - 6.0, bb - 6.0, 12.0, 2.0, z + 0.001),
                    Yk::Face => put(&mut tf, &mut sp, x - 4.0, bb - 21.0, 9.0, 7.0, z),
                    Yk::Helm => put(&mut tf, &mut sp, x - 5.0, bb - 24.0, 11.0, 4.0, z + 0.001),
                    Yk::Helm2 => put(&mut tf, &mut sp, x - 5.0, bb - 20.0, 2.0, 4.0, z + 0.001),
                    Yk::Plume => put(&mut tf, &mut sp, x - 3.0 - face * 2.0, bb - 28.0, 7.0, 4.0, z + 0.002),
                    Yk::EyeA => put(&mut tf, &mut sp, x + face * 2.0, bb - 19.0, 1.0, 2.0, z + 0.003),
                    Yk::EyeB => put(&mut tf, &mut sp, x + 2.0 + face * 2.0, bb - 19.0, 1.0, 2.0, z + 0.003),
                    Yk::Mouth => put(&mut tf, &mut sp, x + face, bb - 16.0, 3.0, if watch { 2.0 } else { 1.0 }, z + 0.003),
                    Yk::Spear => {
                        on = y.guard && !watch;
                        put(&mut tf, &mut sp, x + face * 8.0, bb - 32.0, 1.0, 30.0, z + 0.004);
                    }
                    Yk::Tip => {
                        on = y.guard && !watch;
                        put(&mut tf, &mut sp, x + face * 8.0 - 1.0, bb - 35.0, 3.0, 4.0, z + 0.004);
                    }
                    Yk::Shield => *tf = at(x - face * 7.0 - 5.5, bb - 10.0 - 5.5, z + 0.005),
                    Yk::ArmA => {
                        on = y.state == YState::React;
                        put(&mut tf, &mut sp, x - 8.0, bb - 26.0, 2.0, 5.0, z + 0.006);
                    }
                    Yk::ArmB => {
                        on = y.state == YState::React;
                        put(&mut tf, &mut sp, x + 6.0, bb - 26.0, 2.0, 5.0, z + 0.006);
                    }
                }
                show(&mut vis, on);
                let col = match part {
                    Yk::LegA | Yk::LegB => "#7a5030",
                    Yk::Tunic => "#e8e4d8",
                    Yk::Belt => "#3a6ab0",
                    Yk::Face | Yk::ArmA | Yk::ArmB => "#e0b088",
                    Yk::Helm | Yk::Helm2 => "#c89a30",
                    Yk::Plume => "#c8303a",
                    Yk::EyeA | Yk::EyeB | Yk::Mouth => "#1a1020",
                    Yk::Spear => "#8a6a42",
                    Yk::Tip => "#c8c8d8",
                    Yk::Shield => "",
                };
                if !col.is_empty() {
                    sp.color = color(c(col));
                }
            }
            Piece::Spin(j) | Piece::SpinSpark(j, _) | Piece::SpinLetter(j) => {
                let s = l.spins.iter().filter(|s| s.area == a).nth(j);
                show(&mut vis, s.is_some());
                let Some(s) = s else { continue };
                let (x, y) = (s.x, s.y + y0);
                match *piece {
                    Piece::Spin(_) => {
                        let fallen = match s.state {
                            SState::Fallen | SState::Gone => 1.25,
                            SState::Wobble => (s.spin * 0.5).sin() * (0.7 - s.t) * 0.6,
                            _ => 0.0,
                        };
                        let mut p = place(x, y, 3.8);
                        p.rotation = Quat::from_rotation_z(-fallen);
                        let sz = if s.sov { 1.0 } else { 0.8 };
                        p.scale = Vec3::new(sz, sz, 1.0);
                        *tf = p;
                        let img = if s.state == SState::Fallen || s.state == SState::Gone && !s.sov {
                            &view.fallen[s.letter]
                        } else if s.sov {
                            &view.face[frame_of(s.spin)]
                        } else {
                            &view.red[frame_of(s.spin)]
                        };
                        swap(&mut sp, img);
                        sp.color = Color::srgba(1.0, 1.0, 1.0, if s.state == SState::Gone { (1.0 - s.t / 0.6).max(0.0) } else { 1.0 });
                    }
                    Piece::SpinSpark(_, n) => {
                        show(&mut vis, s.state == SState::Spin);
                        let an = s.spin * 0.3 + n as f32 * 2.1;
                        *tf = at(x + an.cos() * 10.0, y - 8.0 + an.sin() * 3.0, 3.85);
                    }
                    _ => {
                        show(&mut vis, s.state == SState::Fallen);
                        swap(&mut sp, &view.big[s.letter]);
                        *tf = at(x - 5.0, y - 33.0, 3.9);
                    }
                }
            }
            Piece::Sov => {
                let here = l.s.area == a;
                if !l.s.found {
                    show(&mut vis, a == HILLS);
                    *tf = place(l.s.x, l.s.y + y0, 3.7);
                    swap(&mut sp, &view.face[frame_of(t * 20.0)]);
                } else {
                    show(&mut vis, l.s.out.is_none() && here && started && !inside);
                    *tf = place(sx, sy - (l.s.bob * 7.0).sin().abs() * 2.0 + y0, 3.7);
                    swap(&mut sp, &view.face[frame_of(l.s.bob * 3.0)]);
                }
            }
            Piece::SovQ => {
                show(&mut vis, !l.s.found && a == HILLS);
                *tf = at(l.s.x - 3.0, l.s.y - 32.0 - (t * 3.0).sin().abs() * 3.0 + y0, 3.75);
            }
            Piece::Body => {
                show(&mut vis, started && !inside);
                *tf = at(lx, ly - 1.0 - squash + y0, 4.1);
                sp.flip_x = l.p.face < 0.0;
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                swap(&mut sp, if blink { &view.blink } else { &view.latke });
            }
            Piece::Foot(i) => {
                show(&mut vis, started && !inside);
                let ph = (l.p.walk.sin() * 1.5).round();
                let (fx, fy) = match (l.p.ground, i) {
                    (true, 0) => (lx + 4.0 + ph, ly + 10.0),
                    (true, _) => (lx + 10.0 - ph, ly + 10.0),
                    (false, 0) => (lx + 3.0, ly + 9.0),
                    (false, _) => (lx + 11.0, ly + 9.0),
                };
                *tf = at(fx, fy + y0, 4.0);
            }
            Piece::Spark(i) => {
                if let Some(p) = l.parts.get(i) {
                    show(&mut vis, true);
                    *tf = at(p.x, p.y + y0, 6.0);
                    sp.color = color(p.c);
                } else {
                    show(&mut vis, false);
                }
            }
            Piece::Hint => {
                show(&mut vis, door.is_some());
                if let Some((dx, dy)) = door {
                    *tf = at(dx - 3.0, dy - 48.0 - (t * 5.0).sin().abs() * 3.0 + y0, 6.5);
                }
            }
            Piece::Dark => {
                let dk = if ar.kind == Kind::Cave && a != RASHBI { 0.35 } else { 0.0 };
                show(&mut vis, dk > 0.0);
                sp.color = Color::srgba(0.0, 0.0, 0.0, dk);
            }
            Piece::Flash => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(c("#fff0c8").alpha((l.flash * 1.5).min(1.0)));
            }
            Piece::Fade => {
                show(&mut vis, l.fade > 0.0);
                sp.color = Color::srgba(0.0, 0.0, 0.0, (l.fade / 0.3).min(1.0));
            }
            Piece::Bubble { s, k: part } => {
                let b = bubs[s].as_ref();
                show(&mut vis, b.is_some());
                let Some((bx, by, w, tx, tail, text)) = b else { continue };
                match part {
                    0 => {
                        *tf = at(*bx, *by, 5.0 + s as f32 * 0.01);
                        sp.custom_size = Some(Vec2::new(*w, 14.0));
                    }
                    1 => {
                        show(&mut vis, *tail);
                        *tf = at(*tx, by + 14.0, 5.0 + s as f32 * 0.01);
                    }
                    _ => {
                        *tf = at(bx + 5.0, by + 3.0, 5.005 + s as f32 * 0.01);
                        sp.image = gfx.text(&mut images, text, c("#3a1a10"));
                    }
                }
            }
            Piece::Splash(n) => {
                show(&mut vis, l.splash > 0.0);
                let kk = ((2.4 - l.splash) * 4.0).min(1.0);
                let sh = if l.splash > 1.8 { ((t * 53.0).sin() * 2.0).round() } else { 0.0 };
                let tw = text_w("WRONG CAVE!") * 3.0;
                let (x, y) = ((W as f32 - tw) / 2.0 + sh, H as f32 / 2.0 + 8.0 + sh - 24.0 + 3.0);
                match n {
                    0 => sp.color = Color::srgba(20.0 / 255.0, 8.0 / 255.0, 8.0 / 255.0, 0.55 * kk),
                    1 => tf.translation = at(x + 3.0, y + 3.0, 6.1).translation,
                    2 => tf.translation = at(x, y, 6.15).translation,
                    _ => {}
                }
            }
            Piece::HudScrolls => show(&mut vis, started),
            Piece::HudLittle => {
                show(&mut vis, started);
                sp.image = gfx.text(&mut images, &l.little.to_string(), c("#fff3c0"));
            }
            Piece::HudCount => {
                show(&mut vis, started);
                sp.image = gfx.text(&mut images, &format!("{}/10", l.scrolls), c(if l.scrolls >= 10 { "#9aff9a" } else { "#fff3c0" }));
            }
            Piece::Count => {
                show(&mut vis, started);
                let s = if l.deaths > 0 { format!("*{}  x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 8.0 - text_w(&s), 8.0, 4.0);
                sp.image = gfx.text(&mut images, &s, c("#f2cf6e"));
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
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["I HAVE A LITTLE DREIDEL", "", "The Yavanim are hunting the scrolls.", "Get ten to the Maccabees first.", "", "< > run   ^ jump", "Space: spin a dreidel", "Down: into a cave (and out)", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let a = format!("scrolls {}   oil drops {}", l.scrolls, l.drops_got);
                let b = format!("caught {}   falls {}", l.caught, l.deaths - l.caught);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                let gold = if l.gold { "and the GOLDEN DREIDEL!" } else { "the golden dreidel hides up high..." };
                let wrong = if l.wrong > 0 { "visited: the wrong cave" } else { "" };
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["THE SCROLLS ARE SAFE!", "", "Ten scrolls in the hideout.", "", &a, &b, gold, wrong, &time, if more { "tap to play again" } else { "" }], 10.0);
            }
            None => {}
        }
    }
    let _ = LETTERS;
}
