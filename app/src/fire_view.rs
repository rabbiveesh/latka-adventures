//! Aish's look, as Bevy entities: the house baked into one backdrop, a sprite per tile (tiles
//! burn away and come back), burning and wet overlays per flammable tile, the props, Aish (a fire
//! flame that grows with what he's burnt), the latke, and the HUD, bubble and cards.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::Playing;
use crate::canvas::{Canvas, H, W, c};
use crate::fire::{COLS, FIREPLACE, FireLevel, GOAL, ROWS, State as Phase, flammable};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, Style, WORLD, WorldCam, at, bake, bubble_at, card_look, color, fire_or_candle, rect, sprite, text_w};
use crate::latke::T;

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Tile { x: u8, y: u8 },
    Wet { x: u8, y: u8 },
    Char { x: u8, y: u8 },
    BurnFlame { x: u8, y: u8 },
    Star(usize),
    Smoke,
    BurnerFlame { b: usize, i: usize },
    TeaWarn(usize),
    TeaStream(usize),
    TeaGlint(usize),
    TeaSteam { i: usize, j: usize },
    PotUp(usize),
    PotSteam(usize),
    PotTipped(usize),
    Spill(usize),
    SpillSteam { i: usize, j: usize },
    BigFlame(usize),
    Ripple { i: usize, j: usize },
    LittleMenorah,
    LittleFlame(usize),
    BucketBody(usize),
    BucketSand(usize),
    BucketRim(usize),
    Loose(usize),
    Drop(usize),
    Gelt,
    AishFlame,
    AishEye(usize),
    AishEmber,
    AishCoal,
    AishSmoke,
    Zzz,
    Body,
    Foot(usize),
    Sizzle,
    Spark(usize),
    Flash,
    BubbleBg,
    BubbleTail,
    BubbleText,
    Count,
    HeatBg,
    HeatBar,
}

const SPARKS: usize = 220;
const LOOSE: usize = 12;

const LOOK: CardLook = CardLook { rect: (40.0, 26.0, W as f32 - 80.0, H as f32 - 52.0), bg: "#140806d6", border: "#ff9a3a", title: "#ff9a3a", text: "#f6eee8", top: 40.0 };
const ROOMS: [(usize, usize, &str, &str); 5] = [(42, 47, "#3a2c2a", "#45342f"), (35, 40, "#2e3348", "#373d55"), (28, 33, "#3a2e2a", "#463830"), (21, 26, "#2c3a44", "#344652"), (14, 19, "#3a3226", "#463c2e")];

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    tiles: HashMap<(u8, u32), Handle<Image>>,
    /// Each tile's look as last shown.
    shown: Vec<Option<(u8, u32)>>,
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

/// Which picture a tile wants now.
fn look(l: &FireLevel, x: usize, y: usize) -> Option<(u8, u32)> {
    let ch = l.map.0[y][x];
    let v = match ch {
        b' ' => return None,
        b'#' => (y >= 12) as u32 | (((y % 2) as u32) << 1) | (((y > 0 && l.map.0[y - 1][x] != b'#') as u32) << 2),
        b'b' => match x {
            18 => 1,
            19 => 2,
            x if x >= 20 => 3,
            _ => 0,
        },
        b'w' => (x % 3) as u32,
        b'd' => (y % 2) as u32 | (((y == 10) as u32) << 1),
        b'h' => ((x + y) % 5) as u32,
        b'B' => l.burners.iter().any(|b| b.x == x as f32 * T + 8.0 && b.on) as u32,
        b'o' => {
            if l.burning(x as i32, y as i32) {
                1 + ((l.t * 9.0 + x as f32).sin() > 0.0) as u32
            } else {
                0
            }
        }
        b'~' => {
            let th = (l.t * 5.0 + x as f32 * 3.0).rem_euclid(std::f32::consts::TAU);
            (th / std::f32::consts::TAU * 8.0) as u32 % 8
        }
        _ => 0,
    };
    Some((ch, v))
}

/// The JS's tile drawing, for a tile at (0, 0).
fn draw_tile(cv: &mut Canvas, ch: u8, v: u32) {
    let t = T;
    match ch {
        b'#' => {
            cv.fill_rect(0.0, 0.0, t, t, c(if v & 1 == 1 { "#5a4a44" } else { "#6a5a58" }));
            let sh = c("#0000002e");
            let odd = v & 2 != 0;
            cv.fill_rect(0.0, 7.0, t, 1.0, sh);
            cv.fill_rect(if odd { 4.0 } else { 11.0 }, 0.0, 1.0, 7.0, sh);
            cv.fill_rect(if odd { 11.0 } else { 4.0 }, 8.0, 1.0, 8.0, sh);
            if v & 4 != 0 {
                cv.fill_rect(0.0, 0.0, t, 2.0, c("#ffffff1f"));
            }
        }
        b'c' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#b8323c"));
            cv.fill_rect(3.0, 0.0, 2.0, t, c("#8a1e2a"));
            cv.fill_rect(10.0, 0.0, 2.0, t, c("#8a1e2a"));
            cv.fill_rect(6.0, 0.0, 2.0, t, c("#e0565e"));
        }
        b'b' => {
            cv.fill_rect(0.0, 8.0, t, 8.0, c("#8a5a34"));
            cv.fill_rect(0.0, 4.0, t, 5.0, c("#f0eef8"));
            match v {
                1 => cv.fill_rect(0.0, 0.0, 4.0, t, c("#8a5a34")),
                2 => cv.fill_rect(1.0, 1.0, 10.0, 4.0, c("#ffffff")),
                3 => cv.fill_rect(0.0, 3.0, t, 4.0, c("#5a7ac9")),
                _ => {}
            }
        }
        b'k' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#b07a3a"));
            let d = c("#7a4a22");
            cv.fill_rect(0.0, 0.0, t, 2.0, d);
            cv.fill_rect(0.0, 14.0, t, 2.0, d);
            for i in 0..=14 {
                let y = 2.0 + (i as f32 * 12.0 / 14.0).round();
                cv.fill_rect(1.0 + i as f32, y, 1.0, 1.0, d);
                cv.fill_rect(15.0 - i as f32 - 1.0, y, 1.0, 1.0, d);
            }
        }
        b'w' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#a0683a"));
            let d = c("#7a4a22");
            cv.fill_rect(0.0, 5.0, t, 1.0, d);
            cv.fill_rect(0.0, 11.0, t, 1.0, d);
            cv.fill_rect(v as f32 * 5.0, 0.0, 1.0, 5.0, d);
            cv.fill_rect(0.0, 0.0, t, 1.0, c("#c08a52"));
        }
        b'p' => {
            cv.fill_rect(1.0, 0.0, t - 2.0, t, c("#8a5a34"));
            cv.fill_rect(3.0, 2.0, t - 6.0, t - 4.0, c("#6a3f22"));
            cv.fill_rect(10.0, 7.0, 2.0, 2.0, c("#e0b03a"));
        }
        b'd' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#9a6a3a"));
            let d = c("#6a3f22");
            cv.fill_rect(4.0, 0.0, 1.0, t, d);
            cv.fill_rect(9.0, 0.0, 1.0, t, d);
            cv.fill_rect(0.0, if v & 1 == 1 { 4.0 } else { 11.0 }, t, 2.0, d);
            if v & 2 != 0 {
                cv.fill_rect(2.0, 6.0, 3.0, 2.0, c("#d9c08a"));
            }
        }
        b'h' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#6a3f22"));
            let cols = ["#c9443a", "#3a7ac9", "#e0b03a", "#4aa05a", "#9a5ac9"];
            for i in 0..4u32 {
                cv.fill_rect(1.0 + i as f32 * 4.0, 3.0 + (i % 2) as f32, 3.0, 12.0 - (i % 2) as f32, c(cols[((v + i) % 5) as usize]));
            }
        }
        b'r' | b'=' => {
            cv.fill_rect(0.0, 0.0, t, 4.0, c(if ch == b'r' { "#c9a36a" } else { "#8a6a5a" }));
            cv.fill_rect(7.0, 0.0, 1.0, 4.0, c("#00000040"));
        }
        b'B' | b'K' => {
            cv.fill_rect(0.0, 0.0, t, t, c("#3a3a44"));
            cv.fill_rect(2.0, 1.0, 12.0, 3.0, c("#22222a"));
            cv.fill_rect(3.0, 1.0, 10.0, 1.0, c(if v == 1 { "#ff7a2a" } else { "#6a6a78" }));
        }
        b'o' => {
            cv.fill_rect(0.0, 2.0, t, t - 2.0, c("#2a2a30"));
            for i in 0..4 {
                cv.fill_rect(1.0 + i as f32 * 4.0, 3.0 + (i % 2) as f32 * 2.0, 3.0, 3.0, c("#16161a"));
            }
            let e = c(match v {
                0 => "#4a2a22",
                1 => "#e8501a",
                _ => "#ff9a3a",
            });
            cv.fill_rect(3.0, 4.0, 2.0, 1.0, e);
            cv.fill_rect(10.0, 6.0, 2.0, 1.0, e);
        }
        b'~' => {
            cv.fill_rect(0.0, 2.0, t, t - 2.0, c("#5a1a10"));
            let th = v as f32 / 8.0 * std::f32::consts::TAU;
            let mut i = 0;
            while i < 16 {
                let col = if (th + i as f32).sin() > 0.3 { "#ff7a2a" } else { "#c9401a" };
                cv.fill_rect(i as f32, 2.0 + ((i * 7) % 5) as f32, 2.0, 2.0, c(col));
                i += 3;
            }
        }
        _ => {}
    }
}

fn tile_image(tiles: &mut HashMap<(u8, u32), Handle<Image>>, images: &mut Assets<Image>, k: (u8, u32)) -> Handle<Image> {
    tiles.entry(k).or_insert_with(|| bake(images, T as i32, T as i32, |cv| draw_tile(cv, k.0, k.1))).clone()
}

/// The fire level's drop: a teardrop 9 px wide, its tip 5 px above (x, y).
fn teardrop(images: &mut Assets<Image>, col: &str) -> Handle<Image> {
    bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c(col));
        }
    })
}

pub fn spawn(l: &FireLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    let (ww, wh) = (COLS as i32 * T as i32, ROWS as i32 * T as i32);
    // the backdrop: the night sky, the moon, the rooms' wallpaper, the cellar's fireplace
    let bg = bake(images, ww, wh, |cv| {
        cv.fill_rect(0.0, 0.0, ww as f32, wh as f32, c("#1c1624"));
        cv.fill_rect(0.0, 0.0, ww as f32, 13.0 * T, c("#141a38"));
        cv.circle(30.0 * T, 3.0 * T, 10.0, c("#f0ecd0"));
        cv.circle(30.0 * T + 5.0, 3.0 * T - 3.0, 9.0, c("#141a38"));
        for (a, b, c1, c2) in ROOMS {
            let (y0, y1) = (a as f32 * T, (b + 1) as f32 * T);
            cv.fill_rect(T, y0, (COLS - 2) as f32 * T, y1 - y0, c(c1));
            let mut x = T;
            while x < (COLS - 1) as f32 * T {
                cv.fill_rect(x, y0, 4.0, y1 - y0, c(c2));
                x += 12.0;
            }
        }
        let (fx, fy) = FIREPLACE;
        let st = c("#4a4a54");
        cv.fill_rect(fx - 4.0, 42.0 * T, 8.0, fy - 74.0 - 42.0 * T, st);
        cv.fill_rect(fx - 34.0, fy - 74.0, 68.0, 8.0, st);
        cv.fill_rect(fx - 30.0, fy - 66.0, 10.0, 66.0, st);
        cv.fill_rect(fx + 20.0, fy - 66.0, 10.0, 66.0, st);
        cv.fill_rect(fx - 20.0, fy - 60.0, 40.0, 60.0, c("#140e10"));
        cv.fill_rect(fx - 14.0, fy - 5.0, 28.0, 4.0, c("#6b3b1b"));
        cv.fill_rect(fx - 10.0, fy - 9.0, 20.0, 4.0, c("#6b3b1b"));
    });
    commands.spawn((sprite(bg), at(0.0, 0.0, -100.0), WORLD, Scoped));
    for i in 0..60 {
        let (x, y) = (((i * 97) % (COLS * 16)) as f32, ((i * 53) % (12 * 16)) as f32);
        commands.spawn((rect(c("#9aa0d0"), 1.0, 1.0), at(x, y, -99.5), WORLD, s(Piece::Star(i))));
    }
    commands.spawn((rect(c("#140a0a"), (COLS - 2) as f32 * T, 34.0 * T), at(T, 14.0 * T, -99.0), WORLD, s(Piece::Smoke)));
    // the tiles, and what burning or a soaking looks like on the ones that burn
    let mut tiles = HashMap::new();
    let mut shown = vec![None; COLS * ROWS];
    for y in 0..ROWS {
        for x in 0..COLS {
            let ch = l.map.0[y][x];
            if ch == b' ' {
                continue;
            }
            let k = look(l, x, y);
            shown[y * COLS + x] = k;
            let img = tile_image(&mut tiles, images, k.unwrap());
            let (px, py, xx, yy) = (x as f32 * T, y as f32 * T, x as u8, y as u8);
            commands.spawn((sprite(img), at(px, py, 0.0), WORLD, s(Piece::Tile { x: xx, y: yy })));
            if flammable(ch) {
                commands.spawn((rect(c("#78a0dc59"), T, T), at(px, py, 0.2), WORLD, Visibility::Hidden, s(Piece::Wet { x: xx, y: yy })));
                commands.spawn((rect(c("#1e0a0073"), T, T), at(px, py, 0.3), WORLD, Visibility::Hidden, s(Piece::Char { x: xx, y: yy })));
                let k = (y * COLS + x) as f32;
                commands.spawn((fire_or_candle(flames, Style::Fire, px + 5.0, py + 12.0, 1.2, px + 5.0 + k, 0.4), WORLD, Visibility::Hidden, s(Piece::BurnFlame { x: xx, y: yy })));
                commands.spawn((fire_or_candle(flames, Style::Fire, px + 11.0, py + 10.0, 1.0, px + 11.0 + k + 3.0, 0.41), WORLD, Visibility::Hidden, s(Piece::BurnFlame { x: xx, y: yy })));
            }
        }
    }
    // burners
    for (b, bn) in l.burners.iter().enumerate() {
        for i in 0..3 {
            let x = bn.x - 4.0 + i as f32 * 4.0;
            commands.spawn((fire_or_candle(flames, Style::Fire, x, bn.y + 2.0, 1.3, x + i as f32, 1.0), WORLD, Visibility::Hidden, s(Piece::BurnerFlame { b, i })));
        }
    }
    // teapots
    let teapot = bake(images, 22, 16, |cv| {
        let (x, y) = (12.0, 15.0);
        cv.ellipse(x - 4.0, y - 7.0, 8.0, 6.0, 0.0, c("#e8e4f0"));
        cv.fill_rect(x + 2.0, y - 9.0, 7.0, 3.0, c("#c9c4d8"));
        cv.fill_rect(x - 6.0, y - 15.0, 4.0, 3.0, c("#c9c4d8"));
    });
    for (i, tp) in l.teapots.iter().enumerate() {
        commands.spawn((sprite(teapot.clone()), at(tp.x - 12.0, tp.y - 15.0, 1.1), WORLD, Scoped));
        commands.spawn((rect(c("#d9a46a"), 2.0, 3.0), at(tp.x + 7.0, tp.y - 6.0, 1.2), WORLD, s(Piece::TeaWarn(i))));
        commands.spawn((rect(c("#c98a4a"), 4.0, 1.0), at(tp.x + 6.0, tp.y - 6.0, 1.0), WORLD, s(Piece::TeaStream(i))));
        commands.spawn((rect(c("#ffffff80"), 1.0, 6.0), at(0.0, 0.0, 1.05), WORLD, s(Piece::TeaGlint(i))));
        for j in 0..2 {
            commands.spawn((rect(c("#f0f0fa66"), 2.0, 2.0), at(0.0, 0.0, 1.05), WORLD, s(Piece::TeaSteam { i, j })));
        }
    }
    // soup pots
    let pot = bake(images, 18, 12, |cv| {
        let (x, y) = (9.0, 12.0);
        cv.fill_rect(x - 7.0, y - 11.0, 14.0, 11.0, c("#9aa0b0"));
        cv.fill_rect(x - 9.0, y - 10.0, 2.0, 2.0, c("#6a7080"));
        cv.fill_rect(x + 7.0, y - 10.0, 2.0, 2.0, c("#6a7080"));
        cv.fill_rect(x - 6.0, y - 12.0, 12.0, 2.0, c("#e0a040"));
    });
    for (i, p) in l.pots.iter().enumerate() {
        commands.spawn((sprite(pot.clone()), at(p.x - 9.0, p.y - 12.0, 1.0), WORLD, s(Piece::PotUp(i))));
        commands.spawn((rect(c("#f0f0fa73"), 2.0, 2.0), at(0.0, 0.0, 1.1), WORLD, s(Piece::PotSteam(i))));
        commands.spawn((rect(c("#9aa0b0"), 12.0, 8.0), at(0.0, 0.0, 1.0), WORLD, s(Piece::PotTipped(i))));
        commands.spawn((rect(c("#e0a040"), 1.0, 3.0), at(0.0, 0.0, 1.1), WORLD, s(Piece::Spill(i))));
        for j in 0..10 {
            commands.spawn((rect(c("#f0f0fa66"), 2.0, 2.0), at(0.0, 0.0, 1.15), WORLD, s(Piece::SpillSteam { i, j })));
        }
    }
    // the big menorah on the roof
    let (gx, gy) = GOAL;
    let cx_of = |i: usize| gx + if i < 4 { -((4 - i) as f32) * 8.0 } else { (i - 3) as f32 * 8.0 };
    let big = bake(images, 70, 45, |cv| {
        let (x, y) = (35.0, 44.0);
        let g = c("#d9b03a");
        cv.fill_rect(x - 2.0, y - 40.0, 4.0, 40.0, g);
        cv.fill_rect(x - 14.0, y - 3.0, 28.0, 3.0, g);
        for i in 1..=4 {
            let d = i as f32 * 8.0;
            cv.fill_rect(x - d - 1.0, y - 30.0, 2.0, 10.0, g);
            cv.fill_rect(x + d - 1.0, y - 30.0, 2.0, 10.0, g);
        }
        cv.fill_rect(x - 34.0, y - 22.0, 68.0, 3.0, g);
        for i in 0..8 {
            let cx2 = x + if i < 4 { -((4 - i) as f32) * 8.0 } else { (i - 3) as f32 * 8.0 };
            cv.fill_rect(cx2 - 1.0, y - 36.0, 3.0, 6.0, c("#f0eef8"));
        }
        cv.fill_rect(x - 5.0, y - 44.0, 10.0, 3.0, g);
    });
    commands.spawn((sprite(big), at(gx - 35.0, gy - 44.0, 1.0), WORLD, Scoped));
    for i in 0..8 {
        let x = cx_of(i) + 0.5;
        commands.spawn((fire_or_candle(flames, Style::Fire, x, gy - 36.0, 0.6, x + i as f32, 1.1), WORLD, Visibility::Hidden, s(Piece::BigFlame(i))));
    }
    // the sink's cold puddle
    for (i, q) in l.puddles.iter().enumerate() {
        commands.spawn((rect(c("#4a8ad0"), q.x1 - q.x0, 2.0), at(q.x0, q.y - 2.0, 1.0), WORLD, Scoped));
        let mut j = 0;
        let mut x = q.x0;
        while x < q.x1 {
            commands.spawn((rect(c("#c8e6ff99"), 3.0, 1.0), at(x, q.y - 2.0, 1.1), WORLD, s(Piece::Ripple { i, j })));
            x += 11.0;
            j += 1;
        }
    }
    // the little menorah on the windowsill
    let little = bake(images, 27, 12, |cv| {
        let (x, y) = (13.0, 11.0);
        let g = c("#d9b03a");
        cv.fill_rect(x - 1.0, y - 8.0, 2.0, 8.0, g);
        cv.fill_rect(x - 6.0, y - 1.0, 12.0, 1.0, g);
        cv.fill_rect(x - 13.0, y - 6.0, 26.0, 1.0, g);
        for i in -4i32..=4 {
            let cx2 = x + i as f32 * 3.0;
            cv.fill_rect(cx2 - 1.0, if i != 0 { y - 9.0 } else { y - 11.0 }, 1.0, 3.0, c("#f0eef8"));
        }
    });
    let (mx, my) = l.menorah;
    commands.spawn((sprite(little), at(mx - 13.0, my - 11.0, 1.0), WORLD, s(Piece::LittleMenorah)));
    for i in 0..9 {
        let d = i as i32 - 4;
        let x = mx + d as f32 * 3.0 - 0.5;
        commands.spawn((fire_or_candle(flames, Style::Fire, x, my - if d != 0 { 9.0 } else { 11.0 }, 0.3, x + d as f32, 1.1), WORLD, s(Piece::LittleFlame(i))));
    }
    // sand buckets (checkpoints)
    for (i, b) in l.buckets.iter().enumerate() {
        commands.spawn((rect(c("#9a4a3a"), 10.0, 10.0), at(b.x - 5.0, b.y - 10.0, 1.0), WORLD, s(Piece::BucketBody(i))));
        commands.spawn((rect(c("#e8d08a"), 8.0, 2.0), at(b.x - 4.0, b.y - 11.0, 1.1), WORLD, s(Piece::BucketSand(i))));
        commands.spawn((rect(c("#dddddd"), 10.0, 1.0), at(b.x - 5.0, b.y - 13.0, 1.1), WORLD, s(Piece::BucketRim(i))));
    }
    // drops, the gelt
    let (drop, singed) = (teardrop(images, "#e8a52a"), teardrop(images, "#ffcf55"));
    for i in 0..LOOSE {
        commands.spawn((sprite(singed.clone()), at(0.0, 0.0, 2.0), WORLD, Visibility::Hidden, s(Piece::Loose(i))));
    }
    for (i, d) in l.drops.iter().enumerate() {
        commands.spawn((sprite(drop.clone()), at(d.x - 4.0, d.y - 5.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    let gelt = bake(images, 13, 13, |cv| {
        cv.ellipse(6.5, 6.5, 6.0, 6.0, 0.0, c("#ffd700"));
        cv.fill_rect(5.5, 3.5, 2.0, 6.0, c("#b8860b"));
    });
    commands.spawn((sprite(gelt), at(l.gelt.x - 6.5, l.gelt.y - 6.5, 2.0), WORLD, s(Piece::Gelt)));
    // Aish
    commands.spawn((fire_or_candle(flames, Style::Fire, l.a.x, l.a.y + 4.0, 1.1, l.a.x, 3.0), WORLD, s(Piece::AishFlame)));
    for i in 0..3 {
        commands.spawn((rect(c("#1a1020"), if i == 2 { 3.0 } else { 2.0 }, if i == 2 { 1.0 } else { 2.0 }), at(0.0, 0.0, 3.1), WORLD, s(Piece::AishEye(i))));
    }
    let ember = bake(images, 9, 7, |cv| cv.ellipse(4.5, 3.5, 4.0, 3.0, 0.0, c("#6a2a1a")));
    commands.spawn((sprite(ember), at(0.0, 0.0, 3.0), WORLD, s(Piece::AishEmber)));
    commands.spawn((rect(c("#ff6a2a"), 2.0, 2.0), at(0.0, 0.0, 3.05), WORLD, s(Piece::AishCoal)));
    commands.spawn((rect(c("#c8c8d780"), 2.0, 2.0), at(0.0, 0.0, 3.05), WORLD, s(Piece::AishSmoke)));
    let z = gfx.text(images, "z", c("#fff3c0"));
    commands.spawn((sprite(z), at(0.0, 0.0, 3.2), WORLD, s(Piece::Zzz)));
    // the latke
    let (lp, bp) = crate::latke::pics();
    let latke = bake(images, lp.w, lp.h, |cv| cv.pic(&lp, 0.0, 0.0, false, 1.0));
    let blink = bake(images, bp.w, bp.h, |cv| cv.pic(&bp, 0.0, 0.0, false, 1.0));
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Body)));
    commands.spawn((rect(c("#ff6e1e"), 12.0, 8.0), at(0.0, 0.0, 4.2), WORLD, s(Piece::Sizzle)));
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen
    commands.spawn((rect(c("#ff7828"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    commands.spawn((rect(c("#fff6ec"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleBg)));
    commands.spawn((rect(c("#fff6ec"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleTail)));
    commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::BubbleText)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 6.0), HUD, s(Piece::Count)));
    commands.spawn((rect(c("#00000066"), 66.0, 8.0), at(8.0, 8.0, 6.0), HUD, s(Piece::HeatBg)));
    commands.spawn((rect(c("#ff7a2a"), 1.0, 6.0), at(9.0, 9.0, 6.1), HUD, s(Piece::HeatBar)));
    commands.insert_resource(View { latke, blink, tiles, shown, card: None, card_ents: Vec::new() });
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
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<FireLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let (ax0, ay0) = (lerp(l.prev[2], l.a.x, k), lerp(l.prev[3], l.a.y, k));
    let cx = lerp(l.prev[4], l.cam, k).round();
    let cy = lerp(l.prev[5], l.cam_y, k).round();
    cam.translation.x = cx + W as f32 / 2.0;
    cam.translation.y = -(cy + H as f32 / 2.0);
    let t = l.t;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let playing_state = l.state != Phase::Title;
    let lx = (px - 8.0).round();
    let ly = (py - 11.0).round();
    let squash = if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 };
    // Aish
    let a = &l.a;
    let size = if a.found { 1.6 + (l.burnt_total as f32 / 80.0).min(1.6) } else { 1.1 } * if a.wet_t > 0.0 { 0.6 } else { 1.0 };
    let (ax, ay) = (ax0, ay0 + (a.bob * 8.0).sin());
    let lit = if a.settled { 8.min((l.pan_t * 8.0) as usize) } else { 0 };
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Tile { x, y } => {
                let (x, y) = (x as usize, y as usize);
                let want = look(l, x, y);
                let i = y * COLS + x;
                if want != view.shown[i] {
                    view.shown[i] = want;
                    show(&mut vis, want.is_some());
                    if let Some(w) = want {
                        sp.image = tile_image(&mut view.tiles, &mut images, w);
                    }
                }
            }
            Piece::Wet { x, y } => {
                let (x, y) = (x as i32, y as i32);
                let ch = l.map.0[y as usize][x as usize];
                show(&mut vis, l.wet[y as usize * COLS + x as usize] > 0.0 && !l.burning(x, y) && flammable(ch));
            }
            Piece::Char { x, y } | Piece::BurnFlame { x, y } => show(&mut vis, l.burning(x as i32, y as i32)),
            Piece::Star(i) => {
                let x = ((i * 97) % (COLS * 16)) as f32;
                sp.color = color(c(if (t * 2.0 + x).sin() > 0.6 && i % 3 != 0 { "#ffffff" } else { "#9aa0d0" }));
            }
            Piece::Smoke => sp.color = color(c("#140a0a").alpha((l.burnt_total as f32 / 400.0).min(0.45))),
            Piece::BurnerFlame { b, i } => {
                show(&mut vis, l.burners[b].on);
                if let Some(mut f) = fl {
                    f.size = 1.3 + 0.4 * (t * 20.0 + i as f32).sin();
                }
            }
            Piece::TeaWarn(i) => show(&mut vis, l.teapots[i].warn),
            Piece::TeaStream(i) | Piece::TeaGlint(i) | Piece::TeaSteam { i, .. } => {
                let tp = &l.teapots[i];
                show(&mut vis, tp.on);
                if tp.on {
                    match *piece {
                        Piece::TeaStream(_) => sp.custom_size = Some(Vec2::new(4.0, tp.bottom - tp.y + 6.0)),
                        Piece::TeaGlint(_) => *tf = at(tp.x + 7.0, tp.y - 6.0 + (t * 200.0) % 20.0, 1.05),
                        Piece::TeaSteam { j, .. } => *tf = at(tp.x + 4.0 + j as f32 * 6.0, tp.bottom - 8.0 - (t * 30.0 + j as f32 * 7.0) % 14.0, 1.05),
                        _ => {}
                    }
                }
            }
            Piece::PotUp(i) => show(&mut vis, l.pots[i].dir == 0.0),
            Piece::PotSteam(i) => {
                let p = &l.pots[i];
                show(&mut vis, p.dir == 0.0);
                *tf = at(p.x - 2.0 + (t * 3.0).sin() * 2.0, p.y - 18.0 - (t * 12.0) % 6.0, 1.1);
            }
            Piece::PotTipped(i) => {
                let p = &l.pots[i];
                show(&mut vis, p.dir != 0.0);
                *tf = at(p.x - 6.0 + p.dir * 6.0, p.y - 8.0, 1.0);
            }
            Piece::Spill(i) => {
                let p = &l.pots[i];
                show(&mut vis, p.zone.is_some());
                if let Some((z0, z1)) = p.zone {
                    *tf = at(z0, p.y - 3.0, 1.1);
                    sp.custom_size = Some(Vec2::new((z1 - z0).max(1.0), 3.0));
                }
            }
            Piece::SpillSteam { i, j } => {
                let p = &l.pots[i];
                let x = p.zone.map(|z| (z.0 + j as f32 * 9.0, z.1));
                let on = x.is_some_and(|(x, z1)| x < z1);
                show(&mut vis, on);
                if let Some((x, _)) = x.filter(|_| on) {
                    *tf = at(x, p.y - 8.0 - (t * 25.0 + x) % 10.0, 1.15);
                }
            }
            Piece::BigFlame(i) => show(&mut vis, i < lit),
            Piece::Ripple { i, j } => {
                let q = &l.puddles[i];
                *tf = at(q.x0 + j as f32 * 11.0 + (t * 8.0) % 6.0, q.y - 2.0, 1.1);
            }
            Piece::LittleMenorah => *tf = at(l.menorah.0 - 13.0, l.menorah.1 - 11.0, 1.0),
            Piece::LittleFlame(i) => {
                if let Some(mut f) = fl {
                    let d = i as i32 - 4;
                    f.y = l.menorah.1 - if d != 0 { 9.0 } else { 11.0 };
                }
            }
            Piece::BucketBody(i) | Piece::BucketSand(i) | Piece::BucketRim(i) => {
                let b = &l.buckets[i];
                let fl = (1.0 - (t - b.flare) * 2.0).max(0.0) * 3.0;
                match *piece {
                    Piece::BucketBody(_) => {
                        *tf = at(b.x - 5.0, b.y - 10.0 - fl, 1.0);
                        sp.color = color(c(if l.check.0 == b.x { "#e04a3a" } else { "#9a4a3a" }));
                    }
                    Piece::BucketSand(_) => *tf = at(b.x - 4.0, b.y - 11.0 - fl, 1.1),
                    _ => *tf = at(b.x - 5.0, b.y - 13.0 - fl, 1.1),
                }
            }
            Piece::Loose(i) => {
                let d = l.loose.get(i).filter(|d| d.t > 1.2 || ((d.t * 8.0) as i32) % 2 == 1);
                show(&mut vis, d.is_some());
                if let Some(d) = d {
                    *tf = at(d.x - 4.5, d.y - 5.0, 2.0);
                }
            }
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0, 2.0);
            }
            Piece::Gelt => {
                show(&mut vis, !l.gelt.got);
                *tf = at(l.gelt.x - 6.5, l.gelt.y + (t * 4.0).sin() * 1.5 - 6.5, 2.0);
            }
            Piece::AishFlame => {
                show(&mut vis, !a.out);
                if let Some(mut f) = fl {
                    f.x = ax;
                    f.y = ay + 4.0;
                    f.phase = ax;
                    f.size = if a.found || ((t * 2.0) as i32) % 2 == 1 { size } else { 0.6 };
                }
            }
            Piece::AishEye(i) => {
                show(&mut vis, a.found && !a.out);
                let ey = ay + 4.0 - 3.2 * size;
                let f = l.p.face;
                *tf = match i {
                    0 => at((ax - 2.0 * size + f).round(), ey.round(), 3.1),
                    1 => at((ax + size + f).round(), ey.round(), 3.1),
                    _ => at((ax - 1.0 + f).round(), (ey + 3.0).round(), 3.1),
                };
            }
            Piece::AishEmber => {
                show(&mut vis, a.out);
                *tf = at(ax - 4.5, ay + 1.0 - 3.5, 3.0);
            }
            Piece::AishCoal => {
                show(&mut vis, a.out);
                *tf = at(ax - 1.0, ay, 3.05);
                sp.color = color(c(if (t * 6.0).sin() > 0.0 { "#ff6a2a" } else { "#c9401a" }));
            }
            Piece::AishSmoke => {
                show(&mut vis, a.out);
                *tf = at(ax - 1.0 + (t * 3.0).sin() * 2.0, ay - 6.0 - (t * 10.0) % 8.0, 3.05);
            }
            Piece::Zzz => {
                show(&mut vis, !a.found);
                *tf = at(ax + 8.0, ay - 20.0 - (t * 6.0) % 6.0, 3.2);
            }
            Piece::Body => {
                show(&mut vis, playing_state);
                *tf = at(lx, ly - 1.0 - squash, 4.1);
                sp.flip_x = l.p.face < 0.0;
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                let img = if blink { &view.blink } else { &view.latke };
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::Foot(i) => {
                show(&mut vis, playing_state);
                let ph = (l.p.walk.sin() * 1.5).round();
                let (fx, fy) = match (l.p.ground, i) {
                    (true, 0) => (lx + 4.0 + ph, ly + 10.0),
                    (true, _) => (lx + 10.0 - ph, ly + 10.0),
                    (false, 0) => (lx + 3.0, ly + 9.0),
                    (false, _) => (lx + 11.0, ly + 9.0),
                };
                *tf = at(fx, fy, 4.0);
            }
            Piece::Sizzle => {
                show(&mut vis, playing_state && l.sizzle > 0.0);
                *tf = at(lx + 2.0, ly + 1.0 - squash, 4.2);
                sp.color = color(c("#ff6e1e").alpha(l.sizzle * 0.7));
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
                sp.color = color(c("#ff7828").alpha(l.flash * 1.5));
            }
            Piece::BubbleBg | Piece::BubbleTail | Piece::BubbleText => {
                let on = a.say_t > 0.0 && !a.say.is_empty();
                show(&mut vis, on);
                if on {
                    let (x, y) = (ax0 - cx, ay0 - 26.0 - cy);
                    let (bx, by, w) = bubble_at(&a.say, x, y);
                    match *piece {
                        Piece::BubbleBg => {
                            *tf = at(bx, by, 5.0);
                            sp.custom_size = Some(Vec2::new(w, 14.0));
                        }
                        Piece::BubbleTail => *tf = at(x.round() - 2.0, by + 14.0, 5.0),
                        _ => {
                            *tf = at(bx + 5.0, by + 3.0, 5.1);
                            sp.image = gfx.text(&mut images, &a.say, c("#3a1a10"));
                        }
                    }
                }
            }
            Piece::Count => {
                show(&mut vis, l.state == Phase::Play);
                let s = if l.deaths > 0 { format!("*{}  x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 8.0 - text_w(&s), 8.0, 6.0);
                sp.image = gfx.text(&mut images, &s, c("#f2cf6e"));
            }
            Piece::HeatBg => show(&mut vis, l.state == Phase::Play),
            Piece::HeatBar => {
                let w = (64.0 * l.heat as f32 / 8.0).round();
                show(&mut vis, l.state == Phase::Play && w > 0.0);
                sp.custom_size = Some(Vec2::new(w.max(1.0), 6.0));
            }
        }
    }
    // the cards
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
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["AISH", "", "Fire is hot.", "It sends you flying.", "", "Climb the house", "to the roof.", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let score = format!("oil drops {}   crispy {}", l.drops_got, l.deaths);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                let gelt = if l.got_gelt { "and the GOLDEN GELT!" } else { "the gelt hides behind a little door..." };
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["CHANUKAH SAMEACH!", "", "Aish up top, the shamash,", "the latke on the roof.", "", &score, gelt, &time, if more { "tap to go on" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
