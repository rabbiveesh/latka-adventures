//! The Donut Descent's look, as Bevy entities on its 384x320 screen: the bakery's floors, stone
//! and shelves baked into one backdrop, a sprite per pastry patch, wafer and cushion (they break,
//! crumble and squish), the gadgets' sugar and warm air, the donuts (waiting, in the chain, afloat
//! in the fryer), the latke (rounder with every donut), and the HUD, bubble and cards.

use bevy::prelude::*;

use crate::Playing;
use crate::canvas::{Canvas, Pic, W, c};
use crate::donut::{COLS, DOOR, DUMB_BOTTOM, DUMB_TOP, DUMB_X, DonutLevel, FLAVOURS, H, NROOMS, OIL_Y, PATCH_COLS, ROOM, ROWS, State as Phase, pastry};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, Style, WORLD, WorldCam, at, bake, bubble_at, card_look, color, fire_or_candle, rect, sprite, text_w};
use crate::latke::T;

#[derive(Component, Clone, Copy)]
pub enum Piece {
    OilDot { x: f32, y: f32 },
    Pastry { x: u8, y: u8 },
    Wafer { x: u8, y: u8 },
    Cushion { x: u8, y: u8 },
    Sugar { f: usize, i: usize },
    Air { l: usize, i: usize },
    DripWarn(usize),
    Blob { d: usize, i: usize },
    LampFlame(usize),
    Golden,
    Drop(usize),
    Waiting(usize),
    Float(usize),
    FloatBlink(usize),
    Rope,
    Cage,
    Arrow,
    Chain(usize),
    Body,
    Foot(usize),
    Dreidel(usize),
    Spark(usize),
    Slot(usize),
    Count,
    Flash,
    BubbleBg,
    BubbleTail,
    BubbleText,
}

const SPARKS: usize = 260;
const LOOK: CardLook = CardLook { rect: (40.0, 70.0, W as f32 - 80.0, H as f32 - 140.0), bg: "#280c1ed9", border: "#ffc66b", title: "#ffc66b", text: "#f6eef2", top: 86.0 };
const ROOM_BG: [&str; 7] = ["#f7d9e3", "#f0cfd8", "#e6bfc9", "#d9a8b6", "#c9909f", "#b77888", "#8a4a3a"];

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    /// Pastry patches by dots (1-6), whole and cracked.
    pastry: Vec<[Handle<Image>; 2]>,
    cushion: [Handle<Image>; 4],
    dreidel: [Handle<Image>; 2],
    /// Donuts by flavour (golden last): radius 5, 6 and 7.
    donut: Vec<[Handle<Image>; 3]>,
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

/// The JS's `drawDonut`, centred on (x, y).
fn draw_donut(cv: &mut Canvas, x: f32, y: f32, k: usize, r: f32) {
    let f = &FLAVOURS[k];
    cv.ellipse(x, y, r + 1.0, r * 0.72 + 1.0, 0.0, c("#c98a3e"));
    cv.ellipse(x, y - 1.0, r, r * 0.6, 0.0, c(f.glaze));
    if f.name == "jelly" || f.name == "powdered sugar" {
        cv.fill_rect(x.round() - 1.0, (y - r * 0.6).round() - 1.0, 3.0, 2.0, c("#e8344e"));
    } else {
        cv.ellipse(x, y - 1.0, r * 0.32, r * 0.2, 0.0, c("#7a4a22"));
    }
    let cols = ["#ff4d4d", "#ffd84d", "#4dd2ff", "#7dff6b", "#d27dff"];
    for (i, rb) in cols.iter().enumerate() {
        let a = i as f32 * 1.3 + 0.4;
        cv.fill_rect((x + a.cos() * r * 0.62).round(), (y - 1.0 + a.sin() * r * 0.36).round(), 1.0, 1.0, c(f.dot.unwrap_or(rb)));
    }
}

fn donut_pic(images: &mut Assets<Image>, k: usize, r: f32) -> Handle<Image> {
    let s = (2.0 * r + 4.0) as i32;
    bake(images, s, s, |cv| draw_donut(cv, s as f32 / 2.0, s as f32 / 2.0, k, r))
}

fn teardrop(cv: &mut Canvas, col: &str) {
    for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
        cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c(col));
    }
}

fn draw_pastry(cv: &mut Canvas, s: usize, cracked: bool) {
    cv.fill_rect(0.0, 0.0, T, T, c(PATCH_COLS[s - 1]));
    cv.fill_rect(0.0, T - 3.0, T, 3.0, c("#0000002e"));
    let dot = if s == 4 { c("#f2d6a8") } else { c("#501e288c") };
    for i in 0..s {
        cv.fill_rect(2.0 + (i % 3) as f32 * 5.0, 4.0 + (i / 3) as f32 * 5.0, 2.0, 2.0, dot);
    }
    if cracked {
        let k = c("#280a0a80");
        cv.fill_rect(3.0, 2.0, 1.0, 6.0, k);
        cv.fill_rect(4.0, 7.0, 4.0, 1.0, k);
        cv.fill_rect(11.0, 5.0, 1.0, 7.0, k);
    }
}

/// A cushion squished by `sq` (0 to 3), centred at (18, 9).
fn draw_cushion(cv: &mut Canvas, sq: f32) {
    let (x, y) = (18.0, 9.0);
    cv.ellipse(x, y + 1.0, 15.0 + sq * 0.5, 7.0 - sq * 0.3, 0.0, c("#b8742e"));
    cv.ellipse(x, y - 1.0, 14.0 + sq * 0.5, 5.5 - sq * 0.3, 0.0, c("#ffe3ee"));
    cv.ellipse(x, y - 1.0, 4.0, 1.6, 0.0, c("#7a4a22"));
    for i in 0..6 {
        cv.fill_rect((x - 10.0 + i as f32 * 4.0).round(), (y - 3.0 + (i % 2) as f32 * 3.0).round(), 2.0, 1.0, c("#ff6f9a"));
    }
}

pub fn spawn(l: &DonutLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    let (ww, wh) = (COLS as f32 * T, ROWS as f32 * T);
    let map = &l.map.0;
    // the backdrop: the floors' walls (the deeper the warmer), stone, shelves, the gadgets' frames
    let bg = bake(images, ww as i32, wh as i32, |cv| {
        cv.fill_rect(0.0, 0.0, ww, wh, c("#3a1a24"));
        for (k, bgc) in ROOM_BG.iter().enumerate() {
            let y0 = (k * ROOM) as f32 * T;
            cv.fill_rect(0.0, y0, ww, ROOM as f32 * T + 2.0, c(bgc));
            let mut x = 0.0;
            while x < ww {
                cv.fill_rect(x + 4.0, y0, 6.0, ROOM as f32 * T, c("#ffffff2e"));
                x += 24.0;
            }
            if k < NROOMS {
                cv.text(&format!("FLOOR {}", NROOMS - k), 24.0, y0 + 22.0, c("#5a1e2880"));
            } else {
                cv.text("THE FRYER", 24.0, y0 + 22.0, c("#ffe6b499"));
            }
        }
        for (y, row) in map.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                let (px, py) = (x as f32 * T, y as f32 * T);
                match ch {
                    b'#' => {
                        cv.fill_rect(px, py, T, T, c("#8a5a44"));
                        let d = c("#734834");
                        cv.fill_rect(px, py + 7.0, T, 1.0, d);
                        cv.fill_rect(px + if y % 2 == 1 { 4.0 } else { 11.0 }, py, 1.0, 7.0, d);
                        cv.fill_rect(px + if y % 2 == 1 { 11.0 } else { 4.0 }, py + 8.0, 1.0, 8.0, d);
                        if y > 0 && map[y - 1][x] != b'#' {
                            cv.fill_rect(px, py, T, 2.0, c("#b07a5c"));
                        }
                    }
                    b'=' => {
                        cv.fill_rect(px, py, T, 4.0, c("#b07a5c"));
                        cv.fill_rect(px, py, T, 1.0, c("#d6a07e"));
                        cv.fill_rect(px + 2.0, py + 4.0, 2.0, 3.0, c("#8a5a44"));
                        cv.fill_rect(px + 12.0, py + 4.0, 2.0, 3.0, c("#8a5a44"));
                    }
                    _ => {}
                }
            }
        }
        for f in &l.fans {
            let sx = if f.dir > 0.0 { f.x0 - 4.0 } else { f.x1 - 8.0 };
            cv.fill_rect(sx, f.y0, 12.0, f.y1 - f.y0, c("#9aa3b8"));
            let mut yy = 2.0;
            while yy < f.y1 - f.y0 {
                cv.fill_rect(sx + 2.0, f.y0 + yy, 8.0, 1.0, c("#d6dbe8"));
                yy += 4.0;
            }
            for i in 0..f.thr {
                cv.fill_rect(sx + 3.0 + (i % 3) as f32 * 3.0, f.y0 - 8.0 + (i / 3) as f32 * 3.0, 2.0, 2.0, c("#4a1a2a"));
            }
        }
        for lf in &l.lifts {
            cv.fill_rect(lf.x0, lf.bottom - 3.0, lf.x1 - lf.x0, 3.0, c("#5a3a2a"));
            let mut x = lf.x0 + 2.0;
            while x < lf.x1 {
                cv.fill_rect(x, lf.bottom - 3.0, 2.0, 2.0, c("#e0b080"));
                x += 4.0;
            }
            for i in 0..lf.thr {
                cv.fill_rect(lf.x0 + 2.0 + i as f32 * 3.0, lf.bottom + 3.0, 2.0, 2.0, c("#4a1a2a"));
            }
        }
        for d in &l.drips {
            cv.fill_rect(d.x - 4.0, d.y - 16.0, 8.0, 16.0, c("#6d6f80"));
            cv.fill_rect(d.x - 6.0, d.y - 2.0, 12.0, 4.0, c("#6d6f80"));
        }
        for lp in &l.lamps {
            let (lx, ly) = (lp.x - 6.0, lp.y - 6.0);
            cv.fill_rect(lx, ly + 1.0, 12.0, 5.0, c("#7a3f22"));
            cv.fill_rect(lx + 1.0, ly + 2.0, 9.0, 3.0, c("#c56b3c"));
        }
        let (dx, dy) = DOOR;
        cv.fill_rect(dx, dy - 40.0, 26.0, 40.0, c("#5a3a22"));
        cv.fill_rect(dx + 4.0, dy - 36.0, 18.0, 36.0, c("#ffd98a"));
        cv.fill_rect(dx + 18.0, dy - 18.0, 2.0, 2.0, c("#c98a3a"));
    });
    commands.spawn((sprite(bg), at(0.0, 0.0, -100.0), WORLD, Scoped));
    // the tiles that change
    let pastry_imgs: Vec<[Handle<Image>; 2]> = (1..=6).map(|n| [false, true].map(|k| bake(images, T as i32, T as i32, |cv| draw_pastry(cv, n, k)))).collect();
    let wafer = bake(images, T as i32, 6, |cv| {
        cv.fill_rect(0.0, 0.0, T, 6.0, c("#e9c58a"));
        for i in [2.0, 6.0, 10.0, 14.0] {
            cv.fill_rect(i, 1.0, 1.0, 4.0, c("#c99b5a"));
        }
        cv.fill_rect(0.0, 3.0, T, 1.0, c("#c99b5a"));
    });
    let cushion = [0.0, 1.0, 2.0, 3.0].map(|sq| bake(images, 36, 18, |cv| draw_cushion(cv, sq)));
    let mut taken = vec![false; COLS * ROWS];
    for (y, row) in map.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            let (px, py, xx, yy) = (x as f32 * T, y as f32 * T, x as u8, y as u8);
            if let Some(n) = pastry(ch) {
                commands.spawn((sprite(pastry_imgs[n as usize - 1][0].clone()), at(px, py, 0.0), WORLD, s(Piece::Pastry { x: xx, y: yy })));
            } else if ch == b'w' {
                commands.spawn((sprite(wafer.clone()), at(px, py, 0.0), WORLD, s(Piece::Wafer { x: xx, y: yy })));
            } else if ch == b'O' && !taken[y * COLS + x] {
                taken[y * COLS + x] = true;
                taken[y * COLS + x + 1] = true;
                commands.spawn((sprite(cushion[0].clone()), at(px + T - 18.0, py + T - 7.0 - 9.0, 0.1), WORLD, s(Piece::Cushion { x: xx, y: yy })));
            } else if ch == b'~' {
                commands.spawn((rect(c("#d98a1a"), T, T - 3.0), at(px, py + 3.0, 0.5), WORLD, Scoped));
                for i in (0..16).step_by(2) {
                    commands.spawn((rect(c("#ffc24a"), 2.0, 2.0), at(px + i as f32, py + 3.0, 0.55), WORLD, s(Piece::OilDot { x: px + i as f32, y: py + 3.0 })));
                }
            }
        }
    }
    // the gadgets' sugar and warm air, the drips
    for (f, _) in l.fans.iter().enumerate() {
        for i in 0..26 {
            commands.spawn((rect(c("#ffffffbf"), 2.0, 1.0), at(0.0, 0.0, 1.0), WORLD, s(Piece::Sugar { f, i })));
        }
    }
    for (li, lf) in l.lifts.iter().enumerate() {
        for i in 0..(10.0 * (lf.x1 - lf.x0) / T) as usize {
            commands.spawn((rect(c("#fff0dc8c"), 2.0, 2.0), at(0.0, 0.0, 1.0), WORLD, s(Piece::Air { l: li, i })));
        }
    }
    let warn = bake(images, 6, 7, |cv| cv.ellipse(3.0, 3.5, 2.5, 3.0, 0.0, c("#ffb53a")));
    let blob = bake(images, 9, 10, |cv| teardrop(cv, "#ff9a1a"));
    for (d, dr) in l.drips.iter().enumerate() {
        commands.spawn((sprite(warn.clone()), at(dr.x - 3.0, dr.y + 0.5, 1.2), WORLD, s(Piece::DripWarn(d))));
        for i in 0..3 {
            commands.spawn((sprite(blob.clone()), at(0.0, 0.0, 1.2), WORLD, Visibility::Hidden, s(Piece::Blob { d, i })));
        }
    }
    for (i, lp) in l.lamps.iter().enumerate() {
        let x = lp.x + 5.0;
        commands.spawn((fire_or_candle(flames, Style::Candle, x, lp.y - 6.0, 0.6, lp.x, 1.1), WORLD, s(Piece::LampFlame(i))));
    }
    // donuts, drops
    let donut: Vec<[Handle<Image>; 3]> = (0..7).map(|k| [5.0, 6.0, 7.0].map(|r| donut_pic(images, k, r))).collect();
    commands.spawn((sprite(donut[6][2].clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Golden)));
    commands.spawn((sprite(donut[6][1].clone()), at(DOOR.0 + 13.0 - 8.0, DOOR.1 - 50.0 - 8.0, 2.0), WORLD, Scoped));
    let drop = bake(images, 9, 9, |cv| {
        teardrop(cv, "#e8a52a");
        cv.fill_rect(2.5, 4.0, 1.0, 2.0, c("#fff2b0"));
    });
    for (i, d) in l.drops.iter().enumerate() {
        commands.spawn((sprite(drop.clone()), at(d.x - 4.5, d.y - 5.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    for (i, d) in l.donuts.iter().enumerate() {
        commands.spawn((sprite(donut[d.k][1].clone()), at(d.x - 8.0, d.y - 8.0, 2.0), WORLD, s(Piece::Waiting(i))));
    }
    for i in 0..8 {
        commands.spawn((sprite(donut[0][1].clone()), at(0.0, 0.0, 0.4), WORLD, Visibility::Hidden, s(Piece::Float(i))));
        commands.spawn((rect(c("#ffffff99"), 2.0, 4.0), at(0.0, 0.0, 0.45), WORLD, Visibility::Hidden, s(Piece::FloatBlink(i))));
    }
    // the dumbwaiter
    commands.spawn((rect(c("#4a3a2a"), 2.0, 1.0), at(DUMB_X - 4.0 + 15.0, -10.0, 1.4), WORLD, s(Piece::Rope)));
    let cage = bake(images, 32, 31, |cv| {
        cv.stroke_rect(1.0, 0.0, 30.0, 30.0, c("#c9a36a"));
        cv.stroke_rect(2.0, 1.0, 28.0, 28.0, c("#c9a36a"));
        for i in 1..4 {
            cv.fill_rect(1.0 + i as f32 * 7.5, 0.0, 1.0, 30.0, c("#c9a36a"));
        }
        cv.fill_rect(0.0, 28.0, 32.0, 3.0, c("#8a6a3a"));
    });
    commands.spawn((sprite(cage), at(0.0, 0.0, 1.5), WORLD, s(Piece::Cage)));
    let arrow = gfx.text(images, "<", c("#ffd36b"));
    commands.spawn((sprite(arrow), at(0.0, 0.0, 1.5), WORLD, s(Piece::Arrow)));
    // the chain, the latke, the dreidels
    for i in 0..7 {
        commands.spawn((sprite(donut[0][0].clone()), at(0.0, 0.0, 3.0 - i as f32 * 0.01), WORLD, Visibility::Hidden, s(Piece::Chain(i))));
    }
    let lp: &[(char, &str)] = &[('o', "#6e3f0f"), ('L', "#d9a441"), ('l', "#a86f22"), ('y', "#f2cf6e"), ('w', "#fff"), ('k', "#1a1020"), ('m', "#5a2a0a"), ('p', "#f39aa8")];
    let pic = Pic::from_rows(&["....oooooooo....", "..ooLLyyyLLLoo..", ".oLLyLLlLLLLLLo.", "oLLLLLLLLLlLLLLo", "oLlLwwLLLLwwLLLo", "oLLLwkLLLLwkLlLo", "oLLpLLLLLLLLpLLo", "oLlLLLLmmmmLLLLo", ".oLLLLLLmmLLLlo.", "..ooLLlLLLLLoo..", "....oooooooo...."], lp);
    let latke = bake(images, pic.w, pic.h, |cv| cv.pic(&pic, 0.0, 0.0, false, 1.0));
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Body)));
    let dp: &[(char, &str)] = &[('k', "#6b3b1b"), ('r', "#2b5fb0"), ('R', "#5a8ae0"), ('w', "#f2f2ff")];
    let d0 = Pic::from_rows(&["....kk....", "....kk....", ".rrrrrrrr.", "rRRRRRRRrr", "rRwwwwRRrr", "rRRRRwRRrr", "rRRRRwRRrr", "rRwwwwRRrr", ".rRRRRRrr.", "..rRRRrr..", "...rRrr...", "....rr...."], dp);
    let d1 = Pic::from_rows(&["....kk....", "....kk....", ".rrrrrrrr.", "rrRRRRRRRr", "rrRwwRRRRr", "rrRwRwRRRr", "rrRwRRwRRr", "rrRwRRRwRr", ".rrRRRRRr.", "..rrRRRr..", "...rrRr...", "....rr...."], dp);
    let dreidel = [&d0, &d1].map(|p| bake(images, p.w, p.h, |cv| cv.pic(p, 0.0, 0.0, false, 1.0)));
    for i in 0..l.dreidels.len() {
        commands.spawn((sprite(dreidel[0].clone()), at(0.0, 0.0, 4.5), WORLD, s(Piece::Dreidel(i))));
    }
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen
    commands.spawn((rect(c("#280f1e8c"), 100.0, 16.0), at(4.0, 4.0, 6.0), HUD, Scoped));
    let empty = bake(images, 11, 8, |cv| cv.ellipse(5.5, 4.0, 5.0, 3.5, 0.0, c("#ffffff40")));
    for i in 0..6 {
        commands.spawn((sprite(empty.clone()), at(13.0 + i as f32 * 16.0 - 5.5, 8.0, 6.05), HUD, Scoped));
        commands.spawn((sprite(donut[i][0].clone()), at(13.0 + i as f32 * 16.0 - 7.0, 12.0 - 7.0, 6.1), HUD, s(Piece::Slot(i))));
    }
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 6.0), HUD, s(Piece::Count)));
    commands.spawn((rect(c("#ffaa3c"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    commands.spawn((rect(c("#fff6fa"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleBg)));
    commands.spawn((rect(c("#fff6fa"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleTail)));
    commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::BubbleText)));
    commands.insert_resource(View { latke, pastry: pastry_imgs, cushion, dreidel, donut, card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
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
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<DonutLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let t = l.t;
    let cx = lerp(l.prev[2], l.cam_x, k).round();
    let cy = (lerp(l.prev[3], l.cam_y, k) + if l.shake > 0.0 { (t * 90.0).sin() * l.shake * 6.0 } else { 0.0 }).round();
    cam.translation.x = cx + W as f32 / 2.0;
    cam.translation.y = -(cy + H as f32 / 2.0);
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let e = l.eaten();
    let (w, h) = l.size();
    let chain = l.chain();
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::OilDot { x, y } => *tf = at(x, y + (t * 3.0 + x * 0.3).sin().round(), 0.55),
            Piece::Pastry { x, y } => {
                let (x, y) = (x as i32, y as i32);
                let ch = l.map.get(x, y);
                show(&mut vis, pastry(ch).is_some());
                if let Some(n) = pastry(ch) {
                    let crumbling = l.crumbling.iter().any(|c| c.tiles.contains(&(x, y)));
                    let jx = if crumbling { (t * 80.0 + x as f32).sin() * 1.5 } else { 0.0 };
                    *tf = at(x as f32 * T + jx.round(), y as f32 * T, 0.0);
                    let img = &view.pastry[n as usize - 1][(crumbling || e >= n) as usize];
                    if sp.image != *img {
                        sp.image = img.clone();
                    }
                }
            }
            Piece::Wafer { x, y } => {
                let (xi, yi) = (x as i32, y as i32);
                show(&mut vis, l.map.get(xi, yi) == b'w');
                let shaking = l.wafers.iter().any(|w| w.x == xi && w.y == yi && w.t > 0.0);
                let jx = if shaking { (t * 90.0 + x as f32).sin() * 1.2 } else { 0.0 };
                *tf = at(x as f32 * T + jx.round(), y as f32 * T, 0.0);
            }
            Piece::Cushion { x, y } => {
                let key = y as usize * COLS + x as usize;
                let sq = l.squish.iter().find(|s| s.0 == key).map_or(0.0, |s| s.1) * 12.0;
                let img = &view.cushion[(sq.round() as usize).min(3)];
                if sp.image != *img {
                    sp.image = img.clone();
                }
                *tf = at(x as f32 * T + T - 18.0, y as f32 * T + T - 7.0 + sq * 0.4 - 9.0, 0.1);
            }
            Piece::Sugar { f, i } => {
                let fan = &l.fans[f];
                show(&mut vis, e < fan.thr);
                let span = fan.x1 - fan.x0;
                let u = (t * 140.0 * (0.7 + (i % 5) as f32 * 0.12) + i as f32 * 53.0) % span;
                let xx = if fan.dir > 0.0 { fan.x0 + u } else { fan.x1 - u };
                let yy = fan.y0 + ((i * 37) as f32 % (fan.y1 - fan.y0));
                *tf = at(xx, yy + (t * 6.0 + i as f32).sin() * 2.0, 1.0);
            }
            Piece::Air { l: li, i } => {
                let lf = &l.lifts[li];
                show(&mut vis, e < lf.thr);
                let hgt = lf.bottom - lf.top;
                let u = (t * 90.0 * (0.8 + (i % 4) as f32 * 0.15) + i as f32 * 41.0) % hgt;
                *tf = at(lf.x0 + 2.0 + ((i * 7) as f32 % (lf.x1 - lf.x0 - 4.0)) + (t * 5.0 + i as f32).sin() * 2.0, lf.bottom - u, 1.0);
            }
            Piece::DripWarn(d) => show(&mut vis, l.drips[d].warn),
            Piece::Blob { d, i } => {
                let o = l.drips[d].live.get(i);
                show(&mut vis, o.is_some());
                if let Some(o) = o {
                    *tf = at(o.x - 4.5, o.y - 6.0, 1.2);
                }
            }
            Piece::LampFlame(i) => {
                let lp = &l.lamps[i];
                if let Some(mut f) = fl {
                    f.size = if l.check.0 == lp.x { 1.0 } else { 0.6 } + (1.0 - (t - lp.flare) * 2.0).max(0.0) * 1.2;
                }
            }
            Piece::Golden => {
                show(&mut vis, !l.golden.got);
                *tf = at(l.golden.x - 9.0, l.golden.y + (t * 4.0).sin() * 1.5 - 9.0, 2.0);
            }
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0, 2.0);
            }
            Piece::Waiting(i) => {
                let d = l.donuts.get(i);
                show(&mut vis, d.is_some_and(|d| !d.eaten && d.k < 6));
                if let Some(d) = d {
                    *tf = at(d.x - 8.0, d.y + (t * 4.0 + d.k as f32).sin() * 1.2 - 8.0, 2.0);
                }
            }
            Piece::Float(i) | Piece::FloatBlink(i) => {
                let f = l.floats.get(i);
                show(&mut vis, f.is_some());
                let Some(f) = f else { continue };
                let k = l.donuts[f.d].k;
                if let Piece::FloatBlink(_) = *piece {
                    let bob = (t * 5.0 + f.x).sin() * 1.2 + f.sink * 14.0;
                    show(&mut vis, f.a >= 1.0 && f.life_left() < 1.2 && f.life_left() > 0.0 && ((t * 8.0) as i32) % 2 == 1);
                    *tf = at(f.x - 1.0, f.y - 18.0 + bob, 0.45);
                    continue;
                }
                if sp.image != view.donut[k][1] {
                    sp.image = view.donut[k][1].clone();
                }
                if f.a < 1.0 {
                    let x = f.fx + (f.x - f.fx) * f.a;
                    let y = f.fy + (f.y - 4.0 - f.fy) * f.a - (f.a * std::f32::consts::PI).sin() * 26.0;
                    *tf = at(x - 8.0, y - 8.0, 3.2);
                } else {
                    let bob = (t * 5.0 + f.x).sin() * 1.2 + f.sink * 14.0;
                    let sq = f.sq * 10.0;
                    let (sx, sy) = (1.7 + sq * 0.04, 1.4 - sq * 0.03);
                    *tf = at(f.x - 8.0 * sx, f.y - 4.0 + bob - 8.0 * sy, 0.4);
                    tf.scale = Vec3::new(sx, sy, 1.0);
                    continue;
                }
                tf.scale = Vec3::ONE;
            }
            Piece::Rope | Piece::Cage | Piece::Arrow => {
                let cy0 = if l.ride.is_some() { py } else if l.rode { DUMB_TOP } else { DUMB_BOTTOM };
                let x0 = DUMB_X - 4.0;
                match *piece {
                    Piece::Rope => sp.custom_size = Some(Vec2::new(2.0, (cy0 - 20.0).max(1.0))),
                    Piece::Cage => *tf = at(x0, cy0 - 30.0, 1.5),
                    _ => {
                        show(&mut vis, !l.rode && l.ride.is_none() && ((t * 2.0) as i32) % 2 == 1);
                        *tf = at(x0 + 36.0, cy0 - 20.0, 1.5);
                    }
                }
            }
            Piece::Chain(i) => {
                let d = chain.get(i).map(|&j| &l.donuts[j]);
                show(&mut vis, d.is_some());
                if let Some(d) = d {
                    if sp.image != view.donut[d.k][0] {
                        sp.image = view.donut[d.k][0].clone();
                    }
                    *tf = at(d.x - 7.0, d.y + (t * 10.0 + i as f32).sin() * 0.8 - 7.0, 3.0 - i as f32 * 0.01);
                }
            }
            Piece::Body => {
                let gone = l.state == Phase::Won && l.sploosh > 0.3;
                show(&mut vis, !gone);
                let sq = if l.squash > 0.0 { l.squash * 3.0 } else { 0.0 };
                let (dw, dh) = (w + 4.0 + sq * 3.0, h - sq);
                *tf = at((px - dw / 2.0).round(), (py - dh).round() - 1.0, 4.1);
                sp.custom_size = Some(Vec2::new(dw.round(), dh.round()));
                sp.flip_x = l.p.face < 0.0;
                if sp.image != view.latke {
                    sp.image = view.latke.clone();
                }
            }
            Piece::Foot(i) => {
                let gone = l.state == Phase::Won && l.sploosh > 0.3;
                show(&mut vis, !gone && l.p.ground);
                let ph = l.p.walk.sin() * 1.5;
                let x = if i == 0 { px - w / 4.0 + ph } else { px + w / 4.0 - 2.0 - ph };
                *tf = at(x.round(), py - 2.0, 4.0);
            }
            Piece::Dreidel(i) => {
                let d = &l.dreidels[i];
                *tf = at(d.x - 5.0, d.y - 12.0, 4.5);
                let img = &view.dreidel[(d.sp * 10.0) as usize % 2];
                if sp.image != *img {
                    sp.image = img.clone();
                }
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
            Piece::Slot(i) => {
                let d = &l.donuts[i];
                show(&mut vis, d.eaten);
                sp.color = Color::srgba(1.0, 1.0, 1.0, if d.thrown { 0.3 } else { 1.0 });
            }
            Piece::Count => {
                let s = if l.deaths > 0 { format!("*{}  x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 10.0 - text_w(&s), 8.0, 6.0);
                sp.image = gfx.text(&mut images, &s, c("#ffd36b"));
            }
            Piece::Flash => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(c("#ffaa3c").alpha(l.flash * 1.6));
            }
            Piece::BubbleBg | Piece::BubbleTail | Piece::BubbleText => {
                let on = l.msg_t > 0.0 && l.state == Phase::Play && !l.msg.is_empty();
                show(&mut vis, on);
                if on {
                    let x = px - cx;
                    let (bx, by, bw) = bubble_at(&l.msg, x, py - h - cy - 26.0 + 14.0);
                    match *piece {
                        Piece::BubbleBg => {
                            *tf = at(bx, by, 5.0);
                            sp.custom_size = Some(Vec2::new(bw, 14.0));
                        }
                        Piece::BubbleTail => *tf = at(x.round() - 2.0, by + 14.0, 5.0),
                        _ => {
                            *tf = at(bx + 5.0, by + 3.0, 5.1);
                            sp.image = gfx.text(&mut images, &l.msg, c("#4a1a2a"));
                        }
                    }
                }
            }
        }
    }
    let want = match l.state {
        Phase::Title => Some((0, false)),
        Phase::Won if l.win_t > 1.0 => Some((1, l.win_t > 2.5)),
        _ => None,
    };
    if want != view.card {
        for e in view.card_ents.drain(..) {
            commands.entity(e).despawn();
        }
        view.card = want;
        match want {
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["THE DONUT DESCENT", "", "Ride up to the top.", "Eat your way back down.", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let score = format!("oil drops {}   flops {}", l.drops_got, l.deaths);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                let golden = if l.got_golden { "and the GOLDEN sufganiyah!" } else { "the golden one hides up top..." };
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["SERVED!", "", "Out the kitchen door,", "golden and crisp.", "", &score, golden, &time, "", if more { "tap to go on" } else { "" }], 10.0);
            }
            None => {}
        }
    }
    let _ = OIL_Y;
}
