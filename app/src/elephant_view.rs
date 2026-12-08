//! The Battle's look, as Bevy entities: an evening sky, hills and the Greek camp's tents in
//! parallax, the ground, the rampart deck, the fort and its drain baked into one layer (the gate's
//! planks are their own sprites: they get smashed), Pilpel (baked for each step, trunk and ear),
//! his slow U-turn as a squash, the Yavanim and the crowd of Maccabees, arrows on ONE, fire pots,
//! their war elephant, and the big words.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::Playing;
use crate::canvas::{Canvas, H, Rgba, W, c};
use crate::elephant::{COLS, EH, ElephantLevel, GATE, GY, Kind, ROWS, State as Phase, WState, YState, solid_e};
use crate::gfx::{CardLook, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, card_look, color, rect, sprite, text_w};
use crate::latke::T;
use crate::temple_view::line;

const SPARKS: usize = 300;
const STUCK: usize = 27;
const GYP: f32 = GY as f32 * T;

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Sky,
    Hills,
    Tents,
    Gate { x: u8, y: u8 },
    Flag(usize),
    Stripe(usize),
    PotFlame(usize, u8),
    Steam(usize),
    Lever,
    GoldGlow,
    Gold,
    Drop(usize),
    Shield(usize),
    Shadow,
    Flying(usize),
    Stuck(usize),
    Tower,
    TowerYavan(usize),
    War,
    Yavan(usize),
    Crowd(usize),
    Pilpel,
    Rider,
    Dust(usize),
    Body,
    Foot(usize),
    Query,
    Spark(usize),
    Flash,
    Big { line: u8, k: u8 },
    MeterBg,
    MeterFill,
    MeterBeat,
    Bubble(u8),
    Scattered,
    Count,
}

const LOOK: CardLook = CardLook { rect: (28.0, 18.0, W as f32 - 56.0, H as f32 - 36.0), bg: "#141832e0", border: "#ffd84a", title: "#ffd84a", text: "#f6eee8", top: 28.0 };

/// Where a baked picture's origin (the JS's translate point) sits in it.
#[derive(Clone, Copy)]
struct Origin {
    ox: f32,
    oy: f32,
    w: i32,
    h: i32,
}

impl Origin {
    fn anchor(self) -> Anchor {
        Anchor(Vec2::new(self.ox / self.w as f32 - 0.5, 0.5 - self.oy / self.h as f32))
    }
}

const PILPEL: Origin = Origin { ox: 25.0, oy: 50.0, w: 60, h: 52 };
const WAR: Origin = Origin { ox: 35.0, oy: 55.0, w: 76, h: 57 };
const YAVAN: Origin = Origin { ox: 19.0, oy: 22.0, w: 24, h: 23 };
const MACC: Origin = Origin { ox: 4.0, oy: 24.0, w: 12, h: 25 };

#[derive(Resource)]
pub struct View {
    /// Pilpel by (ears, trunk 0-4, legs 0-4).
    pilpel: Vec<Handle<Image>>,
    /// Theirs by (trunk wobble 0-2, legs 0-4).
    war: Vec<Handle<Image>>,
    /// A Yavan by (kind, mode: 0 standing/walking, 1 flying, 2 fleeing, stride 0-2).
    yavan: Vec<Handle<Image>>,
    /// Each Maccabee's three strides.
    crowd: Vec<[Handle<Image>; 3]>,
    latke: Handle<Image>,
    blink: Handle<Image>,
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

/// The JS's `drawPilpel` at scale `s` round the canvas origin: `st` the legs' stride, `trunk`
/// -1/0/1 a wobble down or 2/3 up half/full, `ears` up.
fn draw_pilpel(cv: &mut Canvas, s: f32, war: bool, st: f32, trunk: i32, ears: bool) {
    let r = |cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: Rgba| cv.fill_rect(x * s, y * s, w * s, h * s, col);
    let el = |cv: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, rot: f32, col: Rgba| cv.ellipse(x * s, y * s, rx * s, ry * s, rot, col);
    let (body, dark) = if war { (c("#7a7680"), c("#5a5660")) } else { (c("#9a9aa8"), c("#7a7a88")) };
    r(cv, -16.0 + st, -9.0, 6.0, 9.0, dark);
    r(cv, 8.0 - st, -9.0, 6.0, 9.0, dark);
    r(cv, -12.0 - st, -9.0, 6.0, 9.0, body);
    r(cv, 4.0 + st, -9.0, 6.0, 9.0, body);
    el(cv, -2.0, -17.0, 19.0, 11.0, 0.0, body);
    r(cv, -21.0, -20.0, 3.0, 6.0, dark);
    if war {
        r(cv, -16.0, -26.0, 28.0, 10.0, c("#b08a3a"));
        for i in 0..6 {
            r(cv, -15.0 + i as f32 * 5.0, -25.0, 3.0, 3.0, c("#d8b050"));
        }
    } else {
        r(cv, -14.0, -27.0, 22.0, 10.0, c("#2a4ab0"));
        r(cv, -14.0, -18.0, 22.0, 2.0, c("#ffd84a"));
        // the blanket's Magen David
        const STAR: [&str; 7] = ["...#...", "#######", ".#...#.", "..#.#..", ".#...#.", "#######", "...#..."];
        for (j, row) in STAR.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    r(cv, -6.0 + i as f32, -26.0 + j as f32, 1.0, 1.0, c("#ffffff"));
                }
            }
        }
    }
    el(cv, 14.0, -20.0, 9.0, 9.0, 0.0, body);
    // the trunk: a 5 px round-capped stroke along a quadratic curve, down or up and tooting
    let (p0, p1, p2) = match trunk {
        2 | 3 => {
            let tr = if trunk == 2 { 0.5 } else { 1.0 };
            ((20.0, -18.0), (28.0, -18.0), (30.0, -26.0 - tr * 6.0))
        }
        w => ((20.0, -18.0), (26.0, -10.0), (23.0, -3.0 + w as f32)),
    };
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        let a = (1.0 - u) * (1.0 - u);
        let b = 2.0 * u * (1.0 - u);
        let d = u * u;
        let (x, y) = (a * p0.0 + b * p1.0 + d * p2.0, a * p0.1 + b * p1.1 + d * p2.1);
        el(cv, x, y, 2.5, 2.5, 0.0, body);
    }
    if war {
        r(cv, 9.0, -30.0, 12.0, 6.0, c("#b08a3a"));
        r(cv, 11.0, -36.0, 8.0, 6.0, c("#c8303a"));
    }
    r(cv, 16.0, -23.0, 2.0, 2.0, c("#1a1020"));
    r(cv, 16.0, -23.0, 1.0, 1.0, c("#ffffff"));
    if war {
        r(cv, 19.0, -13.0, 7.0, 2.0, c("#f0ece0"));
    } else {
        r(cv, 19.0, -13.0, 5.0, 2.0, c("#e8e4d8"));
    }
    // the ear: flat, or up over the rider like an umbrella
    if ears {
        el(cv, 4.0, -40.0, 14.0, 5.0, -0.15, dark);
        r(cv, 8.0, -36.0, 3.0, 10.0, body);
    } else {
        el(cv, 9.0, -19.0, 6.0, 8.0, 0.2, dark);
        el(cv, 9.0, -19.0, 3.0, 5.0, 0.2, c("#c89aa0"));
    }
}

/// The JS's `drawYavan` facing left (mirrored for right): mode 0 standing or walking, 1 flying
/// ("AAAH"), 2 fleeing (shield dropped).
fn draw_yavan(cv: &mut Canvas, kind: Kind, mode: usize, st: f32) {
    let skin = c("#e0b088");
    cv.fill_rect(-3.0 + st, -4.0, 2.0, 4.0, skin);
    cv.fill_rect(1.0 - st, -4.0, 2.0, 4.0, skin);
    cv.fill_rect(-4.0, -11.0, 8.0, 7.0, c("#b03030"));
    cv.fill_rect(-3.0, -16.0, 6.0, 5.0, skin);
    cv.fill_rect(-4.0, -18.0, 8.0, 4.0, c("#c89a3a"));
    cv.fill_rect(-4.0, -15.0, 2.0, 3.0, c("#c89a3a"));
    cv.fill_rect(-3.0, -21.0, 7.0, 3.0, c("#d83030"));
    cv.fill_rect(-2.0, -14.0, 1.0, 1.0, c("#1a1020"));
    if mode == 1 {
        cv.fill_rect(-2.0, -12.0, 3.0, 2.0, c("#1a1020"));
    }
    if kind == Kind::Archer {
        // the bow: the left half of a circle of 6
        for i in 0..=20 {
            let a = std::f32::consts::PI * (0.5 + i as f32 / 20.0);
            cv.fill_rect((-5.0 + 6.0 * a.cos()).floor(), (-10.0 + 6.0 * a.sin()).floor(), 1.0, 1.0, c("#7a5a2a"));
        }
    } else if mode != 2 {
        let sh = kind == Kind::Shield;
        cv.fill_rect(-10.0, if sh { -12.0 } else { -20.0 }, 1.0, if sh { 1.0 } else { 18.0 }, c("#6a4a2a"));
        if sh {
            cv.fill_rect(-16.0, -12.0, 14.0, 1.0, c("#6a4a2a"));
            cv.fill_rect(-18.0, -13.0, 3.0, 3.0, c("#c8c8d0"));
        }
        cv.ellipse(-5.0, -9.0, if sh { 4.0 } else { 3.0 }, 6.0, 0.0, c("#c89a3a"));
        cv.fill_rect(-6.0, -10.0, 2.0, 2.0, c("#a06a2a"));
    }
}

/// The JS's `drawMaccabee` (number `i` of the crowd), facing right.
fn draw_maccabee(cv: &mut Canvas, i: usize, st: f32) {
    let kind = i % 3;
    let skin = c("#e0b088");
    cv.fill_rect(-3.0 + st, -4.0, 2.0, 4.0, skin);
    cv.fill_rect(1.0 - st, -4.0, 2.0, 4.0, skin);
    cv.fill_rect(-4.0, -11.0, 8.0, 7.0, c(["#2a4ab0", "#f0f0f0", "#3a6ad0"][kind]));
    cv.fill_rect(-3.0, -17.0, 6.0, 6.0, skin);
    let hair = c(["#5a3a20", "#2a1a10", "#8a5a2a"][kind]);
    cv.fill_rect(-3.0, -13.0, 6.0, 2.0, hair);
    cv.fill_rect(-3.0, -18.0, 6.0, 2.0, hair);
    cv.fill_rect(-3.0, -17.0, 6.0, 1.0, c("#ffffff"));
    cv.fill_rect(-3.0, -16.0, 6.0, 1.0, c("#2a4ab0"));
    cv.fill_rect(1.0, -15.0, 1.0, 1.0, c("#1a1020"));
    if i % 2 == 1 {
        cv.fill_rect(4.0, -18.0, 1.0, 12.0, c("#8a5a2a"));
        cv.fill_rect(3.0, -20.0, 4.0, 3.0, c("#7a7a86"));
    } else {
        cv.fill_rect(4.0, -22.0, 1.0, 18.0, c("#8a5a2a"));
        cv.fill_rect(3.0, -24.0, 3.0, 3.0, c("#c8c8d0"));
    }
}

fn baked(images: &mut Assets<Image>, o: Origin, draw: impl FnOnce(&mut Canvas)) -> Handle<Image> {
    bake(images, o.w, o.h, |cv| {
        cv.ox = -o.ox;
        cv.oy = -o.oy;
        draw(cv);
    })
}

fn draw_tile(cv: &mut Canvas, m: &[Vec<u8>], x: usize, y: usize) {
    let ch = m[y][x];
    let (px, py) = (x as f32 * T, y as f32 * T);
    match ch {
        b'#' => {
            let top = y > 0 && !solid_e(m[y - 1][x]);
            cv.fill_rect(px, py, T, T, c(if y as i32 > GY + 1 || (y as i32 > GY && x > 101) { "#8a6a48" } else { "#a8845a" }));
            cv.fill_rect(px + (x * 7 % 11) as f32, py + 6.0 + (x * 3 % 5) as f32, 2.0, 2.0, c("#7a5a3a"));
            if top {
                cv.fill_rect(px, py, T, 3.0, c("#7a9a4a"));
                cv.fill_rect(px + (x * 5 % 13) as f32, py - 1.0, 2.0, 2.0, c("#9aba5a"));
            }
        }
        b'w' => {
            cv.fill_rect(px, py, T, T, c("#b8a080"));
            let k = c("#9a8262");
            cv.fill_rect(px, py + 7.0, T, 1.0, k);
            cv.fill_rect(px + if y % 2 == 1 { 4.0 } else { 11.0 }, py, 1.0, 7.0, k);
            cv.fill_rect(px + if y % 2 == 1 { 11.0 } else { 4.0 }, py + 8.0, 1.0, 8.0, k);
            if y > 0 && m[y - 1][x] == b' ' {
                cv.fill_rect(px + 2.0, py - 5.0, 5.0, 5.0, c("#b8a080"));
                cv.fill_rect(px + 10.0, py - 5.0, 5.0, 5.0, c("#b8a080"));
            }
        }
        b'g' => {
            cv.fill_rect(px, py, T, T, c("#7a5a3a"));
            cv.fill_rect(px + 3.0, py, 2.0, T, c("#5a3a20"));
            cv.fill_rect(px + 10.0, py, 2.0, T, c("#5a3a20"));
            cv.fill_rect(px, py + 6.0, T, 2.0, c("#3a3a46"));
        }
        b'd' => {
            cv.fill_rect(px, py, T, T, c("#3a2a1a"));
            for i in 0..4 {
                cv.fill_rect(px + 1.0 + i as f32 * 4.0, py, 2.0, T, c("#7a7a86"));
            }
            cv.fill_rect(px, py, T, 2.0, c("#7a7a86"));
        }
        b'=' => {
            cv.fill_rect(px, py, T, 6.0, c("#8a6a3a"));
            cv.fill_rect(px, py + 6.0, T, 2.0, c("#6a4a2a"));
            cv.fill_rect(px + 7.0, py, 1.0, 6.0, c("#6a4a2a"));
            cv.fill_rect(px + 2.0, py - 10.0, 2.0, 10.0, c("#7a5a2a"));
        }
        _ => {}
    }
}

pub fn spawn(l: &ElephantLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx) {
    let s = |p: Piece| (p, Scoped);
    let m = &l.map.0;
    let sky = bake(images, 1, H, |cv| {
        let stops = [(0.0f32, [0xf0, 0xb0, 0x70]), (0.6, [0xf8, 0xdc, 0xa0]), (1.0, [0xe8, 0xc8, 0x90])];
        for y in 0..H {
            let u = y as f32 / (H - 1) as f32;
            let k = if u < 0.6 { 0 } else { 1 };
            let (u0, a) = stops[k];
            let (u1, b) = stops[k + 1];
            let f = (u - u0) / (u1 - u0);
            let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * f).round() as u8;
            cv.fill_rect(0.0, y as f32, 1.0, 1.0, Rgba::rgb(mix(0), mix(1), mix(2)));
        }
    });
    commands.spawn((Sprite { image: sky, custom_size: Some(Vec2::new(W as f32 * 1.2, H as f32 * 1.2)), ..default() }, Anchor::TOP_LEFT, at(0.0, 0.0, -100.0), WORLD, s(Piece::Sky)));
    // hills far off (domes 120 apart), then the Greek camp's tents (70 apart)
    let hills = bake(images, 1260, H, |cv| {
        for j in 0..10 {
            let cx = 30.0 + j as f32 * 120.0 + 60.0;
            for yy in 0..50 {
                let dy = 50.0 - yy as f32 - 0.5;
                let half = 90.0 * (1.0 - (dy / 50.0).powi(2)).max(0.0).sqrt();
                cv.fill_rect((cx - half).round(), 7.0 * T - 50.0 + yy as f32, (half * 2.0).round(), 1.0, c("#d8a870"));
            }
        }
    });
    commands.spawn((sprite(hills), at(0.0, 0.0, -99.0), WORLD, s(Piece::Hills)));
    let tents = bake(images, 840, H, |cv| {
        for j in 0..12 {
            let bx = j as f32 * 70.0;
            let (y0, y1) = (6.6 * T, 9.0 * T);
            let mut y = y0.floor();
            while y < y1 {
                let k = (y + 0.5 - y0) / (y1 - y0);
                cv.fill_rect((bx + 24.0 - 24.0 * k).round(), y, (48.0 * k).round().max(1.0), 1.0, c("#c89060"));
                y += 1.0;
            }
            cv.fill_rect(bx + 22.0, 6.4 * T, 2.0, 6.0, c("#b07a4a"));
        }
    });
    commands.spawn((sprite(tents), at(0.0, 0.0, -98.0), WORLD, s(Piece::Tents)));
    // the world: the fort's back wall, the deck posts, the ground, the tunnel's dark, banner poles,
    // pot bowls, the lever's base
    let layer = bake(images, COLS as i32 * T as i32, ROWS as i32 * T as i32, |cv| {
        let (fx, fw) = (GATE as f32 * T, (168 - GATE + 1) as f32 * T);
        cv.fill_rect(fx, 3.0 * T, fw, 6.0 * T, c("#c8b090"));
        let mut x = fx;
        while x < fx + fw {
            cv.fill_rect(x + 4.0, 4.0 * T, 8.0, 10.0, c("#b09878"));
            x += 24.0;
        }
        for &x in &l.posts {
            cv.fill_rect(x as f32 * T + 6.0, 10.0 * T, 4.0, 3.0 * T, c("#6a4a2a"));
        }
        for y in 0..ROWS {
            for x in 0..COLS {
                if m[y][x] != b'g' {
                    draw_tile(cv, m, x, y);
                }
            }
        }
        cv.fill_rect(104.0 * T, 10.0 * T, 25.0 * T, 3.0 * T, c("#140c088c"));
        for &(bx, fy) in &l.banners {
            cv.fill_rect(bx - 1.0, fy - 30.0, 2.0, 30.0, c("#6a4a2a"));
        }
        for p in &l.pots {
            cv.fill_rect(p.x - 6.0, p.y - 8.0, 12.0, 8.0, c("#5a3a2a"));
            cv.fill_rect(p.x - 7.0, p.y - 9.0, 14.0, 2.0, c("#7a4a2a"));
        }
        cv.fill_rect(l.lever.0 - 4.0, GYP - 4.0, 8.0, 4.0, c("#5a5a66"));
    });
    commands.spawn((sprite(layer), at(0.0, 0.0, 0.0), WORLD, Scoped));
    let gate = bake(images, 16, 16, |cv| {
        let g: Vec<Vec<u8>> = vec![vec![b'g']];
        draw_tile(cv, &g, 0, 0);
    });
    for y in 0..ROWS {
        for x in 0..COLS {
            if m[y][x] == b'g' {
                commands.spawn((sprite(gate.clone()), at(x as f32 * T, y as f32 * T, 0.2), WORLD, s(Piece::Gate { x: x as u8, y: y as u8 })));
            }
        }
    }
    for i in 0..l.banners.len() {
        commands.spawn((rect(c("#8a8aa0"), 12.0, 8.0), at(0.0, 0.0, 0.3), WORLD, s(Piece::Flag(i))));
        commands.spawn((rect(c("#ffffff"), 12.0, 1.0), at(0.0, 0.0, 0.31), WORLD, s(Piece::Stripe(i))));
    }
    let blobs = [(6.0, 9.0, "#ff6a1a"), (4.0, 7.0, "#ffb53a"), (2.0, 5.0, "#fff0a0")].map(|(rx, ry, col)| bake(images, (rx * 2.0) as i32, (ry * 2.0) as i32, |cv| cv.ellipse(rx, ry, rx, ry, 0.0, c(col))));
    let steam = bake(images, 16, 12, |cv| cv.ellipse(8.0, 6.0, 8.0, 6.0, 0.0, c("#f0f0fa")));
    for i in 0..l.pots.len() {
        for k in 0..3u8 {
            commands.spawn((Sprite::from_image(blobs[k as usize].clone()), Anchor::CENTER, at(0.0, 0.0, 0.5 + k as f32 * 0.01), WORLD, s(Piece::PotFlame(i, k))));
        }
        commands.spawn((Sprite::from_image(steam.clone()), Anchor::CENTER, at(0.0, 0.0, 0.6), WORLD, Visibility::Hidden, s(Piece::Steam(i))));
    }
    let lever = bake(images, 4, 14, |cv| {
        cv.fill_rect(1.0, 2.0, 2.0, 12.0, c("#7a5a3a"));
        cv.fill_rect(0.0, 0.0, 4.0, 3.0, c("#c83030"));
    });
    commands.spawn((Sprite::from_image(lever), Anchor(Vec2::new(0.0, -0.5)), at(l.lever.0, GYP - 4.0, 0.4), WORLD, s(Piece::Lever)));
    let glow = bake(images, 21, 21, |cv| cv.circle(10.5, 10.5, 10.0, c("#ffdc78")));
    commands.spawn((Sprite::from_image(glow), Anchor::CENTER, at(l.gold.x, l.gold.y - 8.0, 0.7), WORLD, s(Piece::GoldGlow)));
    let gold = bake(images, 10, 14, |cv| {
        cv.ellipse(5.0, 7.0, 5.0, 7.0, 0.0, c("#ffd700"));
        cv.fill_rect(4.0, 3.0, 2.0, 8.0, c("#c89a20"));
    });
    commands.spawn((sprite(gold), at(l.gold.x - 5.0, l.gold.y - 15.0, 0.71), WORLD, s(Piece::Gold)));
    let drop = bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c("#e8a52a"));
        }
    });
    for i in 0..l.drops.len() {
        commands.spawn((sprite(drop.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    let dropped = bake(images, 13, 6, |cv| cv.ellipse(6.5, 3.0, 6.0, 2.5, 0.0, c("#c89a3a")));
    let n_shields = l.groups.iter().filter(|g| l.yav[g.ids[0]].kind == Kind::Shield).map(|g| g.ids.len()).sum::<usize>();
    for i in 0..n_shields {
        commands.spawn((Sprite::from_image(dropped.clone()), Anchor::CENTER, at(0.0, 0.0, 0.8), WORLD, Visibility::Hidden, s(Piece::Shield(i))));
    }
    // arrows: in flight (9 and their shadow), then stuck in the ground
    commands.spawn((rect(c("#28140a40"), 112.0, 3.0), at(0.0, 0.0, 1.0), WORLD, Visibility::Hidden, s(Piece::Shadow)));
    let flying = bake(images, 9, 11, |cv| {
        line(cv, (0.0, 10.0), (7.0, 1.0), c("#3a2a1a"));
        cv.fill_rect(6.0, 0.0, 2.0, 2.0, c("#ffffff"));
    });
    let stuck = bake(images, 7, 9, |cv| {
        line(cv, (0.0, 8.0), (5.0, 1.0), c("#3a2a1a"));
        cv.fill_rect(4.0, 0.0, 2.0, 2.0, c("#ffffff"));
    });
    for i in 0..9 {
        commands.spawn((sprite(flying.clone()), at(0.0, 0.0, 5.5), WORLD, Visibility::Hidden, s(Piece::Flying(i))));
    }
    for i in 0..STUCK {
        commands.spawn((sprite(stuck.clone()), at(0.0, 0.0, 1.1), WORLD, Visibility::Hidden, s(Piece::Stuck(i))));
    }
    // the Yavanim, their war elephant, the crowd, Pilpel
    let mut yavan = Vec::new();
    for kind in [Kind::Walk, Kind::Shield, Kind::Archer] {
        for mode in 0..3 {
            for st in [-1.0, 0.0, 1.0] {
                yavan.push(baked(images, YAVAN, |cv| draw_yavan(cv, kind, mode, st)));
            }
        }
    }
    commands.spawn((rect(c("#8a6a3a"), 26.0, 14.0), at(0.0, 0.0, 2.4), WORLD, Visibility::Hidden, s(Piece::Tower)));
    for i in 0..2 {
        commands.spawn((Sprite { image: yavan[1].clone(), ..default() }, YAVAN.anchor(), at(0.0, 0.0, 2.41), WORLD, Visibility::Hidden, s(Piece::TowerYavan(i))));
    }
    let mut war = Vec::new();
    for w in [-1, 0, 1] {
        for st in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            war.push(baked(images, WAR, |cv| draw_pilpel(cv, 1.4, true, st, w, false)));
        }
    }
    commands.spawn((Sprite::from_image(war[7].clone()), WAR.anchor(), at(0.0, 0.0, 2.5), WORLD, Visibility::Hidden, s(Piece::War)));
    for i in 0..l.yav.len() {
        commands.spawn((Sprite::from_image(yavan[1].clone()), YAVAN.anchor(), at(0.0, 0.0, 3.0 + i as f32 * 0.001), WORLD, s(Piece::Yavan(i))));
    }
    let crowd: Vec<[Handle<Image>; 3]> = (0..l.crowd.len()).map(|i| [-1.0, 0.0, 1.0].map(|st| baked(images, MACC, |cv| draw_maccabee(cv, i, st)))).collect();
    for i in 0..l.crowd.len() {
        commands.spawn((Sprite::from_image(crowd[i][1].clone()), MACC.anchor(), at(0.0, 0.0, 3.5 + i as f32 * 0.001), WORLD, s(Piece::Crowd(i))));
    }
    let mut pilpel = Vec::new();
    for ears in [false, true] {
        for trunk in [-1, 0, 1, 2, 3] {
            for st in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                pilpel.push(baked(images, PILPEL, |cv| draw_pilpel(cv, 1.0, false, st, trunk, ears)));
            }
        }
    }
    commands.spawn((Sprite::from_image(pilpel[7].clone()), PILPEL.anchor(), at(0.0, 0.0, 4.0), WORLD, s(Piece::Pilpel)));
    let q = gfx.text(images, "?", c("#3a2a1a"));
    commands.spawn((sprite(q), at(0.0, 0.0, 4.2), WORLD, s(Piece::Query)));
    // the latke as a Maccabee: a headband and a little flag (23x22, its pic at (0, 9))
    let (lp, bp) = crate::latke::pics();
    let maccabee = |images: &mut Assets<Image>, p: &crate::canvas::Pic| {
        bake(images, 23, 22, |cv| {
            cv.pic(p, 0.0, 9.0, false, 1.0);
            cv.fill_rect(2.0, 11.0, 12.0, 1.0, c("#ffffff"));
            cv.fill_rect(2.0, 12.0, 12.0, 1.0, c("#2a4ab0"));
            cv.fill_rect(14.0, 0.0, 1.0, 16.0, c("#8a5a2a"));
            cv.fill_rect(15.0, 0.0, 7.0, 5.0, c("#ffffff"));
            cv.fill_rect(15.0, 2.0, 7.0, 1.0, c("#2a4ab0"));
        })
    };
    let latke = maccabee(images, &lp);
    let blink = maccabee(images, &bp);
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Rider)));
    for i in 0..3 {
        commands.spawn((rect(c("#c8aa7899"), 5.0, 3.0), at(0.0, 0.0, 4.3), WORLD, Visibility::Hidden, s(Piece::Dust(i))));
    }
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.4), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.5), WORLD, s(Piece::Body)));
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen
    commands.spawn((rect(c("#fff0c8"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, Visibility::Hidden, s(Piece::Flash)));
    for line in 0..2u8 {
        for k in 0..2u8 {
            commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 3.0 + k as f32 * 0.1), HUD, Visibility::Hidden, s(Piece::Big { line, k })));
        }
    }
    commands.spawn((rect(c("#14142899"), 124.0, 10.0), at(W as f32 / 2.0 - 62.0, 26.0, 3.5), HUD, Visibility::Hidden, s(Piece::MeterBg)));
    commands.spawn((rect(c("#ffd84a"), 1.0, 6.0), at(W as f32 / 2.0 - 60.0, 28.0, 3.6), HUD, Visibility::Hidden, s(Piece::MeterFill)));
    let dot = bake(images, 15, 15, |cv| cv.circle(7.5, 7.5, 7.0, c("#ffffff")));
    commands.spawn((Sprite::from_image(dot), Anchor::CENTER, at(W as f32 / 2.0, 48.0, 3.6), HUD, Visibility::Hidden, s(Piece::MeterBeat)));
    commands.spawn((rect(c("#8a7a5a"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble(3))));
    commands.spawn((rect(c("#fff6ec"), 10.0, 12.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble(0))));
    commands.spawn((rect(c("#8a7a5a"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::Bubble(1))));
    commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::Bubble(2))));
    commands.spawn((sprite(Handle::default()), at(8.0, 8.0, 4.0), HUD, s(Piece::Scattered)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 4.0), HUD, s(Piece::Count)));
    commands.insert_resource(View { pilpel, war, yavan, crowd, latke, blink, card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
}

fn swap(sp: &mut Sprite, img: &Handle<Image>) {
    if sp.image != *img {
        sp.image = img.clone();
    }
}

/// A stride from -1 to 1 (the JS's sin wobble, rounded).
fn stride(v: f32) -> usize {
    (v.round().clamp(-1.0, 1.0) + 1.0) as usize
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
    mut q: Query<(&Piece, &mut Transform, &mut Sprite, &mut Visibility), Without<WorldCam>>,
) {
    let Some(mut view) = view else { return };
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<ElephantLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let t = l.t;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let (ex, ey) = (lerp(l.prev[0], l.e.x, k), lerp(l.prev[1], l.e.y, k));
    let (px, py) = (lerp(l.prev[2], l.p.x, k), lerp(l.prev[3], l.p.y, k));
    let cx = lerp(l.prev[4], l.cam, k).round();
    // the shake: the JS's random jolt, from the clock instead
    let sh = if l.shake > 0.0 { ((t * 97.0).sin() * 0.5) * l.shake * 14.0 } else { 0.0 };
    cam.translation.x = cx + W as f32 / 2.0 - sh.round();
    cam.translation.y = -(H as f32 / 2.0) + (sh * 0.5).round();
    let started = l.state != Phase::Title;
    let ew = if l.e.vx.abs() > 5.0 { t * l.e.vx.abs() / 9.0 } else { 0.0 };
    let turning = if l.e.turn > 0.0 { ((1.0 - l.e.turn / 0.55) * std::f32::consts::PI).cos() } else { 1.0 };
    let squash = turning.abs().max(0.15);
    let facing = if turning >= 0.0 { l.e.face } else { -l.e.face };
    let on_foot = !l.riding;
    // the bubble: one speaker at a time
    let bub = if l.saying.1 > 0.0 && !l.saying.0.is_empty() {
        let who = l.saying.2;
        let (sx, sy) = if who > 0 && who < l.crowd.len() {
            (l.crowd[who].x, l.crowd[who].y)
        } else if l.riding {
            (ex, ey - 20.0)
        } else {
            (l.crowd[0].x, l.crowd[0].y)
        };
        let (x, y) = (sx - cx, sy - 26.0);
        let text = &l.saying.0;
        let w = (W as f32 - 8.0).min(text_w(text) + 10.0);
        let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
        let by = (y - 14.0).max(24.0).round();
        Some((bx, by, w, x.round().clamp(bx + 2.0, bx + w - 6.0) - 2.0, by + 14.0 <= y, text.clone()))
    } else {
        None
    };
    let big_on = started && l.big.t < if l.big.long { 9.0 } else { 0.8 };
    for (piece, mut tf, mut sp, mut vis) in &mut q {
        match *piece {
            Piece::Sky => *tf = at(cx - W as f32 * 0.1, -(H as f32) * 0.1, -100.0),
            Piece::Hills => {
                let h = cx * 0.2;
                *tf = at(cx - h + (h / 120.0).floor() * 120.0 - 120.0 - 30.0, 0.0, -99.0);
            }
            Piece::Tents => {
                let h = cx * 0.45;
                *tf = at(cx - h + (h / 70.0).floor() * 70.0 - 70.0, 0.0, -98.0);
            }
            Piece::Gate { x, y } => show(&mut vis, l.map.0[y as usize][x as usize] == b'g'),
            Piece::Flag(i) => {
                let (bx, fy) = l.banners[i];
                let on = l.check == bx;
                let wave = (t * 6.0 + bx).sin() * 1.5;
                sp.color = color(c(if on { "#2a4ab0" } else { "#8a8aa0" }));
                sp.custom_size = Some(Vec2::new(12.0, (8.0 + wave).round()));
                *tf = at(bx + 1.0, fy - 30.0 + if on { 0.0 } else { 14.0 }, 0.3);
            }
            Piece::Stripe(i) => {
                let (bx, fy) = l.banners[i];
                *tf = at(bx + 1.0, fy - 27.0 + if l.check == bx { 0.0 } else { 14.0 }, 0.31);
            }
            Piece::PotFlame(i, n) => {
                let p = &l.pots[i];
                show(&mut vis, p.lit);
                let n = n as f32;
                let ry = 9.0 - n * 2.0;
                let fl = (t * 13.0 + n).sin() * 2.0;
                *tf = at(p.x + (t * 9.0 + n).sin() * 1.5, p.y - 14.0 + n * 2.0, 0.5 + n * 0.01);
                tf.scale.y = ((ry + fl) / ry).max(0.1);
            }
            Piece::Steam(i) => {
                let p = &l.pots[i];
                show(&mut vis, !p.lit && p.steam > 0.0);
                *tf = at(p.x, p.y - 16.0 - (1.2 - p.steam) * 20.0, 0.6);
                sp.color = Color::srgba(1.0, 1.0, 1.0, p.steam * 0.5);
            }
            Piece::Lever => tf.rotation = Quat::from_rotation_z(if l.lever.1 { -0.7 } else { 0.7 }),
            Piece::GoldGlow => {
                show(&mut vis, !l.gold.got);
                sp.color = Color::srgba(1.0, 1.0, 1.0, 0.3 + (t * 5.0).sin() * 0.1);
            }
            Piece::Gold => show(&mut vis, !l.gold.got),
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0, 2.0);
            }
            Piece::Shield(i) => {
                let Some(sh) = l.shields.get(i) else {
                    show(&mut vis, false);
                    continue;
                };
                show(&mut vis, true);
                *tf = at(sh.x, sh.y - 2.0, 0.8);
                tf.rotation = Quat::from_rotation_z(-sh.rot);
            }
            Piece::Shadow => {
                show(&mut vis, l.volley.fly);
                *tf = at(l.volley.aim - 56.0, GYP - 2.0, 1.0);
            }
            Piece::Flying(i) => {
                show(&mut vis, l.volley.fly);
                let kk = (1.0 - (l.volley.land - l.pos)).clamp(0.0, 1.0) as f32;
                let (ax, ay) = (l.volley.aim - 52.0 + i as f32 * 13.0 + (1.0 - kk) * 90.0, GYP - (1.0 - kk) * 150.0 - 8.0);
                *tf = at(ax, ay - 10.0, 5.5);
            }
            Piece::Stuck(i) => match l.arrows.get(i) {
                Some(a) => {
                    show(&mut vis, true);
                    *tf = at(a.x, a.y - 8.0, 1.1);
                    sp.color = Color::srgba(1.0, 1.0, 1.0, (2.5 - a.t).min(1.0));
                }
                None => show(&mut vis, false),
            },
            Piece::Tower => {
                let wy = GYP - if l.we.stomp > 0.6 { 3.0 } else { 0.0 };
                show(&mut vis, l.we.st != WState::Hidden && !(l.we.st == WState::Topple && l.we.riders));
                *tf = at(l.we.x - 14.0, wy - 64.0, 2.4);
            }
            Piece::TowerYavan(i) => {
                let wy = GYP - if l.we.stomp > 0.6 { 3.0 } else { 0.0 };
                show(&mut vis, l.we.st != WState::Hidden && !(l.we.st == WState::Topple && l.we.riders));
                *tf = at(l.we.x - 6.0 + i as f32 * 10.0, wy - 62.0, 2.41);
            }
            Piece::War => {
                show(&mut vis, l.we.st != WState::Hidden);
                let wy = GYP - if l.we.stomp > 0.6 { 3.0 } else { 0.0 };
                let walk = if l.we.st == WState::March { t * 8.0 } else { 0.0 };
                let legs = ((walk.sin() * 2.0).round() + 2.0) as usize;
                let wob = stride((t * 3.0).sin());
                swap(&mut sp, &view.war[wob * 5 + legs]);
                // translate(x, y), mirror, then rotate by -rot about (-10 s, 0)
                let (s, rot) = (1.4, l.we.rot);
                // = translate(x + 10 s) . rotate . translate(-10 s) . mirror
                let r = Vec2::from_angle(-rot).rotate(Vec2::new(-10.0 * s, 0.0));
                tf.translation = Vec3::new(l.we.x.round() + 10.0 * s + r.x, -wy.round() + r.y, 2.5);
                tf.rotation = Quat::from_rotation_z(-rot);
                tf.scale = Vec3::new(-1.0, 1.0, 1.0);
            }
            Piece::Yavan(i) => {
                let y = &l.yav[i];
                show(&mut vis, y.st != YState::Gone);
                let (yx, yy) = (lerp(l.prev_yav[i].0, y.x, k), lerp(l.prev_yav[i].1, y.y, k));
                let moving = matches!(y.st, YState::Walk | YState::Flee);
                let st = if moving { stride((t * 14.0 + y.x).sin() * 1.5) } else { 1 };
                let mode = match y.st {
                    YState::Fly => 1,
                    YState::Flee => 2,
                    _ => 0,
                };
                let kind = match y.kind {
                    Kind::Walk => 0,
                    Kind::Shield => 1,
                    Kind::Archer => 2,
                };
                swap(&mut sp, &view.yavan[(kind * 3 + mode) * 3 + if mode == 1 { 1 } else { st }]);
                let sx = if y.face > 0.0 { -1.0 } else { 1.0 };
                if y.st == YState::Fly {
                    let r = Vec2::from_angle(-y.rot).rotate(Vec2::new(0.0, -8.0));
                    tf.translation = Vec3::new(yx.round(), -yy.round() + 8.0 + r.y, 3.0 + i as f32 * 0.001);
                    tf.translation.x += r.x;
                    tf.rotation = Quat::from_rotation_z(-y.rot);
                } else {
                    tf.translation = Vec3::new(yx.round(), -yy.round(), 3.0 + i as f32 * 0.001);
                    tf.rotation = Quat::IDENTITY;
                }
                tf.scale = Vec3::new(sx, 1.0, 1.0);
            }
            Piece::Crowd(i) => {
                let m = &l.crowd[i];
                let (mx, my) = (lerp(l.prev_crowd[i].0, m.x, k), lerp(l.prev_crowd[i].1, m.y, k));
                swap(&mut sp, &view.crowd[i][stride((t * 12.0 + i as f32).sin() * 1.2)]);
                tf.translation = Vec3::new(mx.round(), -my.round(), 3.5 + i as f32 * 0.001);
                tf.scale = Vec3::new(if m.face < 0.0 { -1.0 } else { 1.0 }, 1.0, 1.0);
            }
            Piece::Pilpel => {
                let tr = if l.e.trunk > 0.0 { (l.e.trunk * 4.0).min(1.0) } else { 0.0 };
                let trunk = if tr > 0.0 {
                    if tr < 0.75 { 3 } else { 4 }
                } else {
                    stride((t * 3.0).sin())
                };
                let legs = ((ew.sin() * 2.0).round() + 2.0) as usize;
                swap(&mut sp, &view.pilpel[(l.e.ears as usize * 5 + trunk) * 5 + legs]);
                let hop = if l.e.hop > 0.0 { (l.e.hop / 0.3 * std::f32::consts::PI).sin() * 3.0 } else { 0.0 };
                tf.translation = Vec3::new(ex.round(), -(ey - hop).round(), 4.0);
                tf.scale = Vec3::new(squash * facing, 1.0, 1.0);
            }
            Piece::Query => {
                show(&mut vis, !l.e.found);
                *tf = at(l.e.x + 6.0, l.e.y - 58.0 - (t * 3.0).sin().abs() * 3.0, 4.2);
            }
            Piece::Rider => {
                show(&mut vis, l.riding);
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                swap(&mut sp, if blink { &view.blink } else { &view.latke });
                let lx = (ex - l.e.face * 3.0 - 8.0).round();
                let ly = (ey - EH + 3.0 + ew.sin().round() - 11.0).round();
                let left = if facing < 0.0 { lx + 16.0 } else { lx };
                tf.translation = Vec3::new(ex + (left - ex) * squash, -(ly - 10.0), 4.1);
                tf.scale = Vec3::new(squash * facing.signum(), 1.0, 1.0);
            }
            Piece::Dust(i) => {
                show(&mut vis, l.e.run > 0.9 && l.e.ground && l.riding && l.e.vx.abs() > 120.0);
                *tf = at(ex - l.e.face * (26.0 + i as f32 * 7.0) - 2.0, ey - 4.0 - (i % 2) as f32 * 3.0, 4.3);
            }
            Piece::Body => {
                show(&mut vis, started && on_foot);
                let blink = ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                swap(&mut sp, if blink { &view.blink } else { &view.latke });
                let (lx, ly) = ((px - 8.0).round(), (py - 11.0).round());
                tf.translation = Vec3::new(if l.p.face < 0.0 { lx + 16.0 } else { lx }, -(ly - 10.0), 4.5);
                tf.scale = Vec3::new(if l.p.face < 0.0 { -1.0 } else { 1.0 }, 1.0, 1.0);
            }
            Piece::Foot(i) => {
                show(&mut vis, started && on_foot && l.p.ground);
                let (lx, ly) = ((px - 8.0).round(), (py - 11.0).round());
                let ph = (l.p.walk.sin() * 1.5).round();
                *tf = at(if i == 0 { lx + 4.0 + ph } else { lx + 10.0 - ph }, ly + 10.0, 4.4);
            }
            Piece::Spark(i) => match l.parts.get(i) {
                Some(p) => {
                    show(&mut vis, true);
                    *tf = at(p.x, p.y, 6.0);
                    sp.color = color(p.c);
                }
                None => show(&mut vis, false),
            },
            Piece::Flash => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(c("#fff0c8").alpha((l.flash * 1.5).min(1.0)));
            }
            Piece::Big { line, k: layer } => {
                let lines: &[&str] = if l.big.long { &["HOORAY,", "THE BATTLE'S WON!"] } else { &[l.big.text] };
                let on = big_on && (line as usize) < lines.len();
                show(&mut vis, on);
                if !on {
                    continue;
                }
                let s = lines[line as usize];
                let a = if l.big.long { 1.0 } else { (1.0 - l.big.t * 1.3).max(0.0) };
                let up = if l.big.long { (t * 4.0).sin() * 3.0 } else { l.big.t * 24.0 };
                let tw = text_w(s) * 2.0;
                let (x, y) = ((W as f32 / 2.0 - tw / 2.0).round(), (64.0 - up + line as f32 * 24.0).round() - 16.0);
                sp.image = gfx.text(&mut images, s, c(if layer == 0 { "#1a2a6a" } else { "#ffd84a" }));
                let o = if layer == 0 { 2.0 } else { 0.0 };
                *tf = at(x + o, y + o, 3.0 + layer as f32 * 0.1);
                tf.scale = Vec3::new(2.0, 2.0, 1.0);
                sp.color = Color::srgba(1.0, 1.0, 1.0, a);
            }
            Piece::MeterBg => show(&mut vis, l.we.st == WState::Shove),
            Piece::MeterFill => {
                show(&mut vis, l.we.st == WState::Shove);
                sp.custom_size = Some(Vec2::new((l.we.meter / 5.0 * 120.0).clamp(0.0, 120.0).max(0.01), 6.0));
            }
            Piece::MeterBeat => {
                show(&mut vis, l.we.st == WState::Shove);
                let kk = 1.0 - l.beat_frac;
                tf.scale = Vec3::splat((3.0 + kk * 4.0) / 7.0);
                sp.color = Color::srgba(1.0, 1.0, 1.0, kk * 0.8);
            }
            Piece::Bubble(part) => {
                show(&mut vis, bub.is_some());
                let Some((bx, by, w, tx, tail, text)) = bub.as_ref() else { continue };
                match part {
                    3 => {
                        *tf = at(*bx, *by, 5.0);
                        sp.custom_size = Some(Vec2::new(*w, 14.0));
                    }
                    0 => {
                        *tf = at(bx + 1.0, by + 1.0, 5.001);
                        sp.custom_size = Some(Vec2::new(w - 2.0, 12.0));
                    }
                    1 => {
                        show(&mut vis, *tail);
                        *tf = at(*tx, by + 14.0, 5.0);
                    }
                    _ => {
                        *tf = at(bx + 5.0, by + 3.0, 5.005);
                        sp.image = gfx.text(&mut images, text, c("#3a1a10"));
                    }
                }
            }
            Piece::Scattered => {
                show(&mut vis, started);
                sp.image = gfx.text(&mut images, &format!("yavanim scattered {}", l.scattered), c("#3a2a1a"));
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
            Some((0, _)) => view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["THE BATTLE", "", "Ride Pilpel the elephant. The whole", "army of Maccabees is behind you!", "", "< > walk (keep going: CHARGE)", "Space: trunk   v ears up", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let a = format!("yavanim scattered {}   strikes {}", l.scattered, l.strikes);
                let b = format!("oil drops {}   falls {}", l.drops_got, l.deaths);
                let gold = if l.got_gold { "and the GOLDEN SHIELD!" } else { "(a golden shield is hidden somewhere)" };
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["HOORAY, THE BATTLE'S WON!", "", "Pilpel and the Maccabees win the day.", "", &a, &b, gold, &time, if more { "tap to play again" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
