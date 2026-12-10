//! Al HaNissim's look, as Bevy entities: the Old City baked into a sky, a parallax skyline and
//! one tile layer; note bridges as stones that the band writes; signs, cards, lamps and Kinny the
//! harp; and the scroll rides, drawn in their own patch of the world below the map (the camera
//! goes there for a ride), with the HUD of bars found.

use bevy::prelude::*;

use crate::Playing;
use crate::bars::{BarsLevel, COLS, GATE, GATE_TOP, LANE_BASS, LANTERN, NBARS, QUARTERS, RE, ROWS, State as Phase, UP, ru_at};
use crate::canvas::{Canvas, H, W, c};
use crate::gfx::{CardLook, Flame, Flames, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, bubble_at, card_look, color, flame, rect, sprite, text_w};
use crate::latke::T;

/// Where the rides are drawn (world y of the ride screen's top).
const RIDE_OY: f32 = 1000.0;
const SPARKS: usize = 120;
const RSTONES: usize = 48;
const STARS: usize = 140;
/// The world's top: the rows above the screen that Shaar Yafo's climb goes up into.
const TOP: f32 = -(UP as f32) * T;
/// Where the menorah stands on the wall by the gate.
const MENORAH: (f32, f32) = (228.0 * T, (GATE_TOP as f32 + 0.2) * T);

#[derive(Component, Clone, Copy)]
pub enum Piece {
    Star(usize),
    City,
    Gate(usize),
    GateFlame(usize),
    Stone { b: usize, i: usize },
    Under { b: usize, i: usize },
    Head { b: usize, i: usize },
    Mark { b: usize, i: usize },
    Gold,
    LampHead(usize),
    Sign(usize),
    Drop(usize),
    Card(usize),
    Kinny,
    KinnyQ,
    Body,
    Foot(usize),
    Spark(usize),
    Flash,
    BubbleBg,
    BubbleTail,
    BubbleText,
    Slot(usize),
    SlotNum(usize),
    Hold,
    Count,
    // the ride
    RStar(usize),
    RHouse(usize),
    RLantern(usize),
    RBar(usize),
    RBarNum(usize),
    RRoof,
    RFar,
    RDoor,
    RLedge,
    RName,
    RTorn(usize),
    RNoMore,
    RStone(usize),
    RUnder(usize),
    RHead(usize),
    RHudBg,
    RHudRoad,
    RSlot(usize),
    RSlotNum(usize),
    RTo,
}

const LOOK: CardLook = CardLook { rect: (36.0, 18.0, W as f32 - 72.0, H as f32 - 36.0), bg: "#0e0a1edb", border: "#ffd84a", title: "#ffd84a", text: "#f6eee8", top: 28.0 };

#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    kinny: Handle<Image>,
    kinny_hold: Handle<Image>,
    roof: Handle<Image>,
    signs: Vec<Option<(usize, bool)>>,
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

fn star(i: usize) -> (f32, f32, usize) {
    (((i * 137) % (COLS * 16)) as f32, ((i * 53) % ((6 + UP as usize) * 16)) as f32 + TOP, i % 3)
}

fn gradient(cv: &mut Canvas, w: f32, h: f32, top: [u8; 3], bottom: [u8; 3]) {
    gradient_at(cv, 0.0, w, h, top, bottom);
}

fn gradient_at(cv: &mut Canvas, y0: f32, w: f32, h: f32, top: [u8; 3], bottom: [u8; 3]) {
    for y in 0..h as i32 {
        let k = y as f32 / (h - 1.0);
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k).round() as u8;
        cv.fill_rect(0.0, y0 + y as f32, w, 1.0, crate::canvas::Rgba([m(top[0], bottom[0]), m(top[1], bottom[1]), m(top[2], bottom[2]), 255]));
    }
}

/// A tile at map (x, y), drawn on a canvas whose top is the world's top.
fn draw_tile(cv: &mut Canvas, l: &BarsLevel, x: i32, y: i32) {
    let ch = l.map.get(x, y);
    let (px, py) = (x as f32 * T, y as f32 * T - TOP);
    match ch {
        b'#' => {
            let top = y > -UP && l.map.get(x, y - 1) != b'#';
            cv.fill_rect(px, py, T, T, c("#c8b48a"));
            let d = c("#a8946a");
            cv.fill_rect(px, py + 7.0, T, 1.0, d);
            let odd = y.rem_euclid(2) == 1;
            cv.fill_rect(px + if odd { 4.0 } else { 11.0 }, py, 1.0, 7.0, d);
            cv.fill_rect(px + if odd { 11.0 } else { 4.0 }, py + 8.0, 1.0, 8.0, d);
            if top {
                cv.fill_rect(px, py, T, 2.0, c("#e0d0a8"));
            }
        }
        b'S' => {
            cv.fill_rect(px, py, T, T, c("#7a4a1a"));
            cv.fill_rect(px, py, T, 5.0, c("#f3e2b8"));
            for i in 0..3 {
                cv.fill_rect(px + 2.0 + i as f32 * 5.0, py + 2.0, 3.0, 1.0, c("#b89a60"));
            }
            cv.fill_rect(px, py + 5.0, T, 2.0, c("#5a3210"));
        }
        b'a' => {
            for i in 0..4 {
                cv.fill_rect(px + i as f32 * 4.0, py + 2.0, 4.0, 6.0, c(if i % 2 == 1 { "#f6eee8" } else { "#d8443a" }));
            }
            cv.fill_rect(px, py + 8.0, T, 1.0, c("#7a2a20"));
            cv.fill_rect(px + 7.0, py + 9.0, 2.0, 7.0, c("#6a5a4a"));
        }
        _ => {}
    }
}

/// The station sign for `have` of `bars` bars (one line for a way back).
fn sign_image(images: &mut Assets<Image>, l1: &str, l2: &str, ok: bool) -> (Handle<Image>, f32) {
    let w = text_w(l1).max(text_w(l2)) + 8.0;
    let h = if l2.is_empty() { 14.0 } else { 26.0 };
    let img = bake(images, w as i32, h as i32, |cv| {
        cv.fill_rect(0.0, 0.0, w, h, c("#2a1a3a"));
        cv.stroke_rect(0.0, 0.0, w, h, c(if ok { "#ffd84a" } else { "#8a7a9a" }));
        cv.text(l1, (w - text_w(l1)) / 2.0, 3.0, c("#f6eee8"));
        if !l2.is_empty() {
            cv.text(l2, (w - text_w(l2)) / 2.0, 15.0, c(if ok { "#ffd84a" } else { "#ff9b8a" }));
        }
    });
    (img, w)
}

fn sign_lines(l: &BarsLevel, i: usize) -> (String, String, bool, usize) {
    let st = &l.stations[i];
    let to = (st.q as i32 + st.dir) as usize;
    let name = QUARTERS[to].2.replace("THE ", "");
    let bars = 4 * (st.q + 1).max(to);
    let have = l.order.len().min(bars);
    let ok = l.order.len() >= bars;
    if st.dir > 0 { (format!("{name} >"), format!("{have}/{bars} BARS"), ok, have) } else { (format!("< {name}"), String::new(), true, 0) }
}

pub fn spawn(l: &BarsLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    let (ww, wh) = (COLS as i32 * T as i32, (ROWS as i32 + UP) * T as i32);
    // the sky: night, a staff across it (deeper night up the climb)
    let sky_h = H - TOP as i32;
    let sky = bake(images, ww, sky_h, |cv| {
        gradient(cv, ww as f32, -TOP + 1.0, [0x06, 0x08, 0x20], [0x0e, 0x12, 0x36]);
        gradient_at(cv, -TOP, ww as f32, H as f32, [0x0e, 0x12, 0x36], [0x2a, 0x2a, 0x5a]);
        for i in 0..5 {
            cv.fill_rect(0.0, -TOP + 30.0 + i as f32 * 6.0, ww as f32, 1.0, c("#b4beff21"));
        }
    });
    commands.spawn((sprite(sky), at(0.0, TOP, -100.0), WORLD, Scoped));
    for i in 0..STARS {
        let (x, y, _) = star(i);
        commands.spawn((rect(c("#9aa0d0"), 1.0, 1.0), at(x, y, -99.5), WORLD, s(Piece::Star(i))));
    }
    // the old city behind, at half speed: domes, towers, lit windows
    let city = bake(images, 42 * 70, 160, |cv| {
        for k in 0..42i32 {
            let bx = k as f32 * 70.0;
            let hh = 60.0 + ((k * 37) % 5) as f32 * 12.0;
            cv.fill_rect(bx, 160.0 - hh, 52.0, hh, c("#1c1e40"));
            if k % 3 == 0 {
                for yy in 0..18 {
                    let dy = 18.0 - yy as f32;
                    let half = (18.0f32 * 18.0 - dy * dy).max(0.0).sqrt();
                    cv.fill_rect(bx + 26.0 - half, 160.0 - hh - dy, half * 2.0, 1.0, c("#1c1e40"));
                }
            }
            if k % 2 == 1 {
                cv.fill_rect(bx + 10.0, 160.0 - hh + 16.0, 4.0, 6.0, c("#ffcf6a"));
            }
        }
    });
    commands.spawn((sprite(city), at(0.0, 0.0, -99.0), WORLD, s(Piece::City)));
    // the tiles, the bridges' glow, the gate's menorah, lamp posts
    let tiles = bake(images, ww, wh, |cv| {
        // a glow behind each bridge; the climb's stacked ones share one, top to bottom
        let mut glows: Vec<(f32, f32, f32)> = Vec::new();
        for br in &l.bridges {
            let (y0, y1) = ((br.base - 4) as f32 * T - 4.0, (br.base + 1) as f32 * T);
            match glows.iter_mut().find(|g| g.0 == br.x && y0 < g.2 && y1 > g.1) {
                Some(g) => *g = (g.0, g.1.min(y0), g.2.max(y1)),
                None => glows.push((br.x, y0, y1)),
            }
        }
        for (x, y0, y1) in glows {
            cv.fill_rect(x, y0 - TOP, 8.0 * T, y1 - y0, c("#96b4ff1f"));
        }
        for y in -UP..ROWS as i32 {
            for x in 0..COLS as i32 {
                draw_tile(cv, l, x, y);
            }
        }
        let (mx, my) = (MENORAH.0, MENORAH.1 - TOP);
        let g = c("#c89a40");
        cv.fill_rect(mx - 1.0, my, 3.0, 2.0 * T, g);
        cv.fill_rect(mx - 30.0, my + 2.0, 61.0, 2.0, g);
        for i in 0..9 {
            cv.fill_rect(mx - 28.0 + i as f32 * 7.0, my - 4.0, 2.0, 6.0, g);
        }
        for lp in &l.lamps {
            cv.fill_rect(lp.x - 1.0, lp.y - 20.0 - TOP, 2.0, 20.0, c("#3a3a4a"));
        }
        for st in &l.stations {
            cv.fill_rect(st.x + 8.0 - 1.0, 10.0 * T - 34.0 - TOP, 2.0, 34.0, c("#5a3a1a"));
        }
    });
    commands.spawn((sprite(tiles), at(0.0, TOP, 0.0), WORLD, Scoped));
    let (gate_shut, gate_open) = (
        bake(images, 16, 16, |cv| {
            cv.fill_rect(0.0, 0.0, T, T, c("#8a6a2a"));
            cv.fill_rect(3.0, 0.0, 2.0, T, c("#c89a40"));
            cv.fill_rect(10.0, 0.0, 2.0, T, c("#c89a40"));
        }),
        bake(images, 16, 16, |cv| cv.fill_rect(0.0, 0.0, T, T, c("#ffe9a0"))),
    );
    for i in 0..4 {
        let img = if i < 2 { gate_shut.clone() } else { gate_open.clone() };
        commands.spawn((sprite(img), at(GATE as f32 * T, (GATE_TOP - 2 + i as i32 % 2) as f32 * T, 0.1), WORLD, s(Piece::Gate(i))));
    }
    let (mx, my) = MENORAH;
    for i in 0..9 {
        let lx = mx - 28.0 + i as f32 * 7.0;
        commands.spawn((flame(flames, lx + 1.0, my - 4.0, 0.7, 0.2), WORLD, s(Piece::GateFlame(i))));
    }
    // the note bridges
    let head = bake(images, 8, 6, |cv| cv.ellipse(4.0, 3.0, 3.0, 2.2, -0.4, c("#1a2050")));
    for (b, br) in l.bridges.iter().enumerate() {
        for i in 0..8 {
            let px = br.x + i as f32 * T;
            commands.spawn((rect(c("#a8c0ff"), T - 2.0, 5.0), at(px + 1.0, 0.0, 1.0), WORLD, Visibility::Hidden, s(Piece::Stone { b, i })));
            commands.spawn((rect(c("#5a70c0"), T - 2.0, 2.0), at(px + 1.0, 0.0, 1.0), WORLD, Visibility::Hidden, s(Piece::Under { b, i })));
            commands.spawn((sprite(head.clone()), at(px + 4.0, 0.0, 1.1), WORLD, Visibility::Hidden, s(Piece::Head { b, i })));
            commands.spawn((rect(c("#ffffff80"), T, 2.0), at(px, 0.0, 1.1), WORLD, Visibility::Hidden, s(Piece::Mark { b, i })));
        }
    }
    // the golden note, lamps, signs, drops, cards
    let gold = bake(images, 10, 20, |cv| {
        cv.ellipse(4.0, 13.0, 4.0, 3.0, -0.4, c("#ffd700"));
        cv.fill_rect(7.0, 2.0, 1.0, 11.0, c("#ffd700"));
    });
    commands.spawn((sprite(gold), at(0.0, 0.0, 2.0), WORLD, s(Piece::Gold)));
    for i in 0..l.lamps.len() {
        commands.spawn((rect(c("#5a5a6a"), 6.0, 5.0), at(0.0, 0.0, 1.0), WORLD, s(Piece::LampHead(i))));
    }
    for i in 0..l.stations.len() {
        commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 1.0), WORLD, s(Piece::Sign(i))));
    }
    let drop = bake(images, 9, 9, |cv| {
        for (r, hw) in [0.5f32, 1.0, 1.5, 2.0, 2.6, 3.2, 3.4, 3.0, 2.0].iter().enumerate() {
            cv.fill_rect(4.5 - hw, r as f32, hw * 2.0, 1.0, c("#e8a52a"));
        }
    });
    for i in 0..l.drops.len() {
        commands.spawn((sprite(drop.clone()), at(0.0, 0.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    for (i, cd) in l.cards.iter().enumerate() {
        let n = cd.n.to_string();
        let img = bake(images, 24, 24, |cv| {
            cv.circle(12.0, 12.0, 11.0, c("#a0c8ff40"));
            cv.fill_rect(5.0, 4.0, 14.0, 15.0, c("#fff6e0"));
            for k in 0..5 {
                cv.fill_rect(5.0, 6.0 + k as f32 * 3.0, 14.0, 1.0, c("#8a7a60"));
            }
            cv.fill_rect(18.0, 4.0, 1.0, 15.0, c("#1a1020"));
            cv.text(&n, 12.0 - text_w(&n) / 2.0, 8.0, c("#2a3a8a"));
        });
        commands.spawn((sprite(img), at(0.0, 0.0, 2.0), WORLD, s(Piece::Card(i))));
    }
    // Kinny the harp
    let lyre = |cv: &mut Canvas, shiver: f32| {
        let (ox, oy) = (9.0, 20.0);
        let b = c("#a8742a");
        cv.fill_rect(ox - 7.0, oy - 4.0, 14.0, 4.0, b);
        cv.fill_rect(ox - 7.0, oy - 18.0, 3.0, 15.0, b);
        cv.fill_rect(ox + 4.0, oy - 18.0, 3.0, 15.0, b);
        cv.fill_rect(ox - 8.0, oy - 19.0, 4.0, 3.0, b);
        cv.fill_rect(ox + 4.0, oy - 19.0, 4.0, 3.0, b);
        cv.fill_rect(ox - 6.0, oy - 17.0, 12.0, 2.0, c("#c89a40"));
        for i in 0..4 {
            let dx = if i % 2 == 0 { shiver } else { -shiver };
            cv.fill_rect((ox - 4.0 + i as f32 * 2.6 + dx).round(), oy - 15.0, 1.0, 11.0, c("#fff3c0"));
        }
        cv.fill_rect(ox - 3.0, oy - 2.0, 1.0, 1.0, c("#1a1020"));
        cv.fill_rect(ox + 2.0, oy - 2.0, 1.0, 1.0, c("#1a1020"));
    };
    let kinny = bake(images, 18, 21, |cv| lyre(cv, 0.0));
    let kinny_hold = bake(images, 18, 21, |cv| lyre(cv, 0.6));
    commands.spawn((sprite(kinny.clone()), at(0.0, 0.0, 3.0), WORLD, s(Piece::Kinny)));
    let q = gfx.text(images, "?", c("#ffffff"));
    commands.spawn((sprite(q), at(0.0, 0.0, 3.1), WORLD, s(Piece::KinnyQ)));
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
    // the ride's patch of world
    let rsky = bake(images, W, H, |cv| {
        gradient(cv, W as f32, H as f32, [0x0c, 0x10, 0x30], [0x3a, 0x2a, 0x5a]);
        for i in 0..5 {
            cv.fill_rect(0.0, 104.0 + i as f32 * 12.0, W as f32, 1.0, c("#b4beff14"));
        }
    });
    commands.spawn((sprite(rsky), at(0.0, RIDE_OY, -100.0), WORLD, Scoped));
    for i in 0..STARS {
        commands.spawn((rect(c("#9aa0d0"), 1.0, 1.0), at(0.0, RIDE_OY, -99.5), WORLD, s(Piece::RStar(i))));
    }
    for i in 0..10 {
        let k = i as i32 - 1;
        let hh = 18.0 + (k * 37 % 5) as f32 * 7.0;
        let dome = k % 3 == 0;
        let img = bake(images, 44, (hh + 12.0) as i32, |cv| {
            cv.fill_rect(0.0, 12.0, 44.0, hh, c("#1a1a3c"));
            if dome {
                for yy in 0..12 {
                    let dy = 12.0 - yy as f32;
                    let half = (144.0 - dy * dy).max(0.0).sqrt();
                    cv.fill_rect(22.0 - half, 12.0 - dy, half * 2.0, 1.0, c("#1a1a3c"));
                }
            }
        });
        commands.spawn((sprite(img), at(0.0, RIDE_OY, -99.0), WORLD, s(Piece::RHouse(i))));
    }
    commands.spawn((rect(c("#ffd84a10"), 6.0, 124.0), at(0.0, RIDE_OY + 86.0, -98.0), WORLD, s(Piece::RLantern(0))));
    commands.spawn((rect(c("#ffd84a"), 4.0, 5.0), at(0.0, RIDE_OY + 82.0, -98.0), WORLD, s(Piece::RLantern(1))));
    for k in 0..5 {
        commands.spawn((rect(c("#fff0c82e"), 1.0, 116.0), at(0.0, RIDE_OY + 88.0, -97.0), WORLD, s(Piece::RBar(k))));
    }
    for k in 0..4 {
        commands.spawn((sprite(Handle::default()), at(0.0, RIDE_OY, -97.0), WORLD, s(Piece::RBarNum(k))));
    }
    let roof = bake(images, 1200, 110, |cv| {
        cv.fill_rect(0.0, 0.0, 1200.0, 110.0, c("#c8b48a"));
        cv.fill_rect(0.0, 0.0, 1200.0, 2.0, c("#e0d0a8"));
        let mut y = 8.0;
        while y < 110.0 {
            cv.fill_rect(0.0, y, 1200.0, 1.0, c("#a8946a"));
            y += 8.0;
        }
    });
    commands.spawn((sprite(roof.clone()), at(0.0, RIDE_OY, -96.0), WORLD, s(Piece::RRoof)));
    commands.spawn((sprite(roof.clone()), at(0.0, RIDE_OY, -96.0), WORLD, s(Piece::RFar)));
    commands.spawn((rect(c("#2a1a2a"), 24.0, LANE_BASS - 172.0), at(0.0, RIDE_OY + 172.0, -95.9), WORLD, s(Piece::RDoor)));
    commands.spawn((rect(c("#8a6a4a"), 10.0, 3.0), at(0.0, RIDE_OY + LANE_BASS, -95.8), WORLD, s(Piece::RLedge)));
    commands.spawn((sprite(Handle::default()), at(0.0, RIDE_OY, -95.7), WORLD, s(Piece::RName)));
    for i in 0..10 {
        commands.spawn((rect(c("#f3e2b8"), 3.0, 6.0), at(0.0, RIDE_OY, -95.5), WORLD, s(Piece::RTorn(i))));
    }
    let nm = gfx.text(images, "NO MORE BARS", c("#ff9b8a"));
    commands.spawn((sprite(nm), at(0.0, RIDE_OY, -95.5), WORLD, s(Piece::RNoMore)));
    for i in 0..RSTONES {
        commands.spawn((rect(c("#a8c0ff"), 10.0, 5.0), at(0.0, RIDE_OY, -95.0), WORLD, s(Piece::RStone(i))));
        commands.spawn((rect(c("#5a70c0"), 10.0, 2.0), at(0.0, RIDE_OY, -95.0), WORLD, s(Piece::RUnder(i))));
        commands.spawn((sprite(head.clone()), at(0.0, RIDE_OY, -94.9), WORLD, s(Piece::RHead(i))));
    }
    // the screen
    commands.spawn((rect(c("#78a0ff"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Flash)));
    commands.spawn((rect(c("#fff6ec"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleBg)));
    commands.spawn((rect(c("#fff6ec"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleTail)));
    commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::BubbleText)));
    let sw = 22.0f32.min((W as f32 - 60.0) / NBARS as f32);
    for i in 0..NBARS {
        let x = 6.0 + i as f32 * sw;
        commands.spawn((rect(c("#ffffff1f"), sw - 3.0, 12.0), at(x, 6.0, 4.0), HUD, s(Piece::Slot(i))));
        commands.spawn((sprite(Handle::default()), at(x, 8.0, 4.1), HUD, s(Piece::SlotNum(i))));
    }
    let hold = gfx.text(images, "HOLD", c("#ffd84a"));
    commands.spawn((sprite(hold), at(6.0, 22.0, 4.0), HUD, s(Piece::Hold)));
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 4.0), HUD, s(Piece::Count)));
    commands.spawn((rect(c("#0a081eb3"), W as f32, 24.0), at(0.0, 0.0, 3.9), HUD, s(Piece::RHudBg)));
    let road = gfx.text(images, "ROAD", c("#a6a8c8"));
    commands.spawn((sprite(road), at(6.0, 7.0, 4.0), HUD, s(Piece::RHudRoad)));
    for k in 0..4 {
        commands.spawn((rect(c("#fff6e0"), 20.0, 13.0), at(44.0 + k as f32 * 24.0, 5.0, 4.0), HUD, s(Piece::RSlot(k))));
        commands.spawn((sprite(Handle::default()), at(0.0, 7.0, 4.1), HUD, s(Piece::RSlotNum(k))));
    }
    commands.spawn((sprite(Handle::default()), at(0.0, 7.0, 4.0), HUD, s(Piece::RTo)));
    commands.insert_resource(View { latke, blink, kinny, kinny_hold, roof, signs: vec![None; l.stations.len()], card: None, card_ents: Vec::new() });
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
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<BarsLevel>()) else { return };
    let view = &mut *view;
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let t = l.t;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let ride = l.ride.as_ref();
    let started = l.state != Phase::Title;
    // where things are this frame
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let cx = lerp(l.prev[2], l.cam, k).round();
    let cy = lerp(l.prev[6], l.cam_y, k).round();
    let (ru_, ry, rbeat) = match ride {
        Some(r) => (lerp(l.prev[3], r.p.u, k), lerp(l.prev[4], r.p.y, k), if (r.beat - l.prev[5]).abs() > 1.0 { r.beat } else { l.prev[5] + (r.beat - l.prev[5]) * k }),
        None => (0.0, 0.0, 0.0),
    };
    let dir = ride.map_or(1, |r| l.stations[r.st].dir);
    let sx = |u: f32| if dir > 0 { u } else { W as f32 - u };
    let ru = |b: f32| ru_at(rbeat, b);
    if ride.is_some() {
        cam.translation.x = W as f32 / 2.0;
        cam.translation.y = -(RIDE_OY + H as f32 / 2.0);
    } else {
        cam.translation.x = cx + W as f32 / 2.0;
        cam.translation.y = -(cy + H as f32 / 2.0);
    }
    // the latke and Kinny, in the world or on the ride
    let (bx, by, face, ground, airy, foot_on) = match ride {
        Some(r) => {
            let x = sx(ru_);
            (x, RIDE_OY + ry, dir as f32, r.p.ground, if r.p.ground { 0.0 } else { 0.0 }, r.fell <= 0.0 || r.fell > 0.6)
        }
        None => (px, py, l.p.face, l.p.ground, if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 }, true),
    };
    let lx = (bx - 8.0).round();
    let ly = (by - 11.0).round();
    let (kx, ky, kface) = match ride {
        Some(_) => (bx - face * 18.0, by - 6.0 + (t * 5.0).sin() * 2.0, face),
        None if l.k.found => (l.k.x, l.k.y - (l.k.bob * 6.0).sin().abs() * 1.5, l.k.face),
        None => (l.k.x, l.k.y, 1.0),
    };
    let hud_play = matches!(l.state, Phase::Play | Phase::Won) && ride.is_none();
    let now = l.now_song;
    let play_e = ((l.now_beat * 2.0).floor() as usize).min(7);
    // the ride's stones, in order
    let stones: Vec<_> = ride.map(|r| r.stones.clone()).unwrap_or_default();
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Star(i) => {
                let (x, _, kk) = star(i);
                sp.color = color(c(if (t * 2.0 + x).sin() > 0.6 && kk != 0 { "#ffffff" } else { "#9aa0d0" }));
            }
            Piece::City => *tf = at(cx * 0.5, cy * 0.5, -99.0),
            Piece::Gate(i) => show(&mut vis, l.open == (i >= 2)),
            Piece::GateFlame(i) => show(&mut vis, l.open || i == 4),
            Piece::Stone { b, i } | Piece::Under { b, i } | Piece::Head { b, i } | Piece::Mark { b, i } => {
                let br = &l.bridges[b];
                let on = br.cells[i].is_some();
                let mark_on = on && i == if br.dir > 0 { play_e } else { 7 - play_e } && now > 0;
                show(&mut vis, if matches!(piece, Piece::Mark { .. }) { mark_on } else { on });
                if let Some(p) = br.cells[i] {
                    let top = l.row_of(br, p) as f32 * T;
                    let pxx = br.x + i as f32 * T;
                    match *piece {
                        Piece::Stone { .. } => {
                            *tf = at(pxx + 1.0, top, 1.0);
                            let f = (1.0 - (t - br.fresh[i]) * 4.0).max(0.0);
                            sp.color = if f > 0.0 { Color::srgb_u8((200.0 + 55.0 * f) as u8, (220.0 + 35.0 * f) as u8, 255) } else { color(c("#a8c0ff")) };
                        }
                        Piece::Under { .. } => *tf = at(pxx + 1.0, top + 5.0, 1.0),
                        Piece::Head { .. } => *tf = at(pxx + 4.0, top - 6.0, 1.1),
                        _ => *tf = at(pxx, top - 8.0, 1.1),
                    }
                }
            }
            Piece::Gold => {
                show(&mut vis, !l.gold.got);
                *tf = at(l.gold.x - 4.0, l.gold.y - 20.0 + (t * 4.0).sin(), 2.0);
            }
            Piece::LampHead(i) => {
                let lp = &l.lamps[i];
                let on = l.check.0 == lp.x;
                let fl = (1.0 - (t - lp.flare) * 2.0).max(0.0);
                *tf = at(lp.x - 3.0, lp.y - 25.0 - fl * 2.0, 1.0);
                sp.color = color(c(if on { "#ffd36b" } else { "#5a5a6a" }));
            }
            Piece::Sign(i) => {
                let (l1, l2, ok, have) = sign_lines(l, i);
                if view.signs[i] != Some((have, ok)) {
                    view.signs[i] = Some((have, ok));
                    let (img, w) = sign_image(&mut images, &l1, &l2, ok);
                    sp.image = img;
                    *tf = at(l.stations[i].x + 8.0 - (w / 2.0).floor(), 10.0 * T - 58.0, 1.0);
                }
            }
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.5, d.y + (t * 3.0 + d.x).sin() * 1.5 - 5.0, 2.0);
            }
            Piece::Card(i) => {
                let cd = &l.cards[i];
                show(&mut vis, !cd.got);
                *tf = at(cd.x - 12.0, cd.y - 9.0 + (t * 3.0 + cd.x).sin() * 1.5 - 12.0, 2.0);
            }
            Piece::Kinny => {
                *tf = at(kx - 9.0, ky - 20.0, 3.0);
                sp.flip_x = kface < 0.0;
                let img = if l.held > 0 && ride.is_none() && ((t * 12.0) as i32) % 2 == 0 { &view.kinny_hold } else { &view.kinny };
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::KinnyQ => {
                show(&mut vis, !l.k.found && ride.is_none());
                *tf = at(l.k.x - 3.0, l.k.y - 32.0 - (t * 3.0).sin().abs() * 3.0, 3.1);
            }
            Piece::Body => {
                let gone = l.state == Phase::Won && l.at_gate();
                show(&mut vis, started && foot_on && !gone);
                *tf = at(lx, ly - 1.0 - airy, 4.1);
                sp.flip_x = face < 0.0;
                let blink = ride.is_none() && ((t * 0.7).floor() as i64) % 6 == 0 && (t * 0.7) % 1.0 < 0.15;
                let img = if blink { &view.blink } else { &view.latke };
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::Foot(i) => {
                let gone = l.state == Phase::Won && l.at_gate();
                show(&mut vis, started && foot_on && !gone);
                let ph = (l.p.walk.sin() * 1.5).round();
                let (fx, fy) = match (ground, i) {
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
                    *tf = at(p.x, p.y + if ride.is_some() { RIDE_OY } else { 0.0 }, 6.0);
                    sp.color = color(p.c);
                } else {
                    show(&mut vis, false);
                }
            }
            Piece::Flash => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(c("#78a0ff").alpha((l.flash * 1.5).min(1.0)));
            }
            Piece::BubbleBg | Piece::BubbleTail | Piece::BubbleText => {
                let on = l.k.say_t > 0.0 && !l.k.say.is_empty() && (l.k.found || ride.is_some());
                show(&mut vis, on);
                if on {
                    let (x, y) = match ride {
                        Some(_) => (kx, by - 30.0 - RIDE_OY),
                        None => (l.k.x - cx, l.k.y - 24.0 - cy),
                    };
                    let (bx2, by2, w) = bubble_at(&l.k.say, x, y.max(48.0));
                    match *piece {
                        Piece::BubbleBg => {
                            *tf = at(bx2, by2, 5.0);
                            sp.custom_size = Some(Vec2::new(w, 14.0));
                        }
                        Piece::BubbleTail => {
                            show(&mut vis, by2 + 14.0 <= y);
                            *tf = at(x.round().clamp(bx2 + 2.0, bx2 + w - 6.0) - 2.0, by2 + 14.0, 5.0);
                        }
                        _ => {
                            *tf = at(bx2 + 5.0, by2 + 3.0, 5.1);
                            sp.image = gfx.text(&mut images, &l.k.say, c("#3a1a10"));
                        }
                    }
                }
            }
            Piece::Slot(i) | Piece::SlotNum(i) => {
                show(&mut vis, hud_play);
                let b = l.order.get(i).copied();
                let lit = b.is_some_and(|b| b == now && l.order.iter().position(|&o| o == now) == Some(i));
                if let Piece::Slot(_) = piece {
                    sp.color = color(c(if lit { "#ffd84a" } else if b.is_some() { "#fff6e0" } else { "#ffffff1f" }));
                } else if let Some(b) = b {
                    let s = b.to_string();
                    let sw = 22.0f32.min((W as f32 - 60.0) / NBARS as f32);
                    *tf = at(6.0 + i as f32 * sw + ((sw - 3.0 - text_w(&s)) / 2.0 + 0.5).floor(), 8.0, 4.1);
                    sp.image = gfx.text(&mut images, &s, c("#2a3a8a"));
                } else {
                    show(&mut vis, false);
                }
            }
            Piece::Hold => show(&mut vis, hud_play && l.held > 0),
            Piece::Count => {
                show(&mut vis, hud_play);
                let s = if l.deaths > 0 { format!("*{} x{}", l.drops_got, l.deaths) } else { format!("*{}", l.drops_got) };
                *tf = at(W as f32 - 6.0 - text_w(&s), 8.0, 4.0);
                sp.image = gfx.text(&mut images, &s, c("#f2cf6e"));
            }
            // ---- the ride
            Piece::RStar(i) => {
                let (x, y, _) = star(i);
                let xx = (x - rbeat * 6.0 * dir as f32).rem_euclid(W as f32);
                *tf = at(xx, RIDE_OY + y * 0.8, -99.5);
                sp.color = color(c(if (t * 2.0 + x).sin() > 0.6 && i % 3 != 0 { "#ffffff" } else { "#9aa0d0" }));
            }
            Piece::RHouse(i) => {
                let k = i as f32 - 1.0;
                let kk = i as i32 - 1;
                let hh = 18.0 + (kk * 37 % 5) as f32 * 7.0;
                let bx2 = (k * 60.0 - rbeat * 14.0 * dir as f32).rem_euclid(540.0) - 60.0;
                *tf = at(bx2, RIDE_OY + H as f32 - hh - 12.0, -99.0);
            }
            Piece::RLantern(j) => *tf = if j == 0 { at(sx(LANTERN) - 3.0, RIDE_OY + 86.0, -98.0) } else { at(sx(LANTERN) - 2.0, RIDE_OY + 82.0, -98.0) },
            Piece::RBar(kk) => {
                let u = ru(kk as f32 * 4.0);
                show(&mut vis, ride.is_some() && u > -40.0 && u < W as f32 + 40.0);
                *tf = at(sx(u), RIDE_OY + 88.0, -97.0);
            }
            Piece::RBarNum(kk) => {
                let Some(r) = ride else { continue };
                let n = r.road.get(kk).copied();
                let s = n.map_or("?".to_string(), |n| n.to_string());
                let lit = rbeat >= kk as f32 * 4.0 && rbeat < kk as f32 * 4.0 + 4.0;
                let col = if n.is_none() { "#ff9b8a" } else if lit { "#ffd84a" } else { "#fff6e0" };
                sp.image = gfx.text(&mut images, &s, c(col));
                *tf = at(sx(ru(kk as f32 * 4.0 + 2.0)) - text_w(&s) / 2.0, RIDE_OY + 72.0, -97.0);
            }
            Piece::RRoof => {
                let (a, b) = (sx(-20.0), sx(ru(0.0)));
                let (x0, x1) = (a.min(b), a.max(b).min(a.min(b) + 1200.0));
                let y = ride.map_or(160.0, |r| r.start_y);
                show(&mut vis, ride.is_some() && x1 > 0.0 && x0 < W as f32 && x1 > x0);
                *tf = at(x0, RIDE_OY + y, -96.0);
                sp.rect = Some(Rect::new(0.0, 0.0, (x1 - x0).max(1.0), H as f32 - y));
            }
            Piece::RFar | Piece::RDoor | Piece::RLedge | Piece::RName => {
                let e = ru(ride.map_or(16.0, |r| r.len));
                let on = ride.is_some() && e < W as f32 + 20.0;
                show(&mut vis, on);
                if !on {
                    continue;
                }
                let (a, b) = (sx(e), sx(W as f32 + 400.0));
                let (x0, x1) = (a.min(b), a.max(b));
                match *piece {
                    Piece::RFar => {
                        *tf = at(x0, RIDE_OY + 160.0, -96.0);
                        sp.rect = Some(Rect::new(0.0, 0.0, (x1 - x0).clamp(1.0, 1200.0), H as f32 - 160.0));
                    }
                    Piece::RDoor => {
                        let dx = if dir > 0 { x0 + 4.0 } else { x1 - 28.0 };
                        *tf = at(dx.max(x0), RIDE_OY + 172.0, -95.9);
                    }
                    Piece::RLedge => {
                        *tf = at(x0, RIDE_OY + LANE_BASS, -95.8);
                        sp.custom_size = Some(Vec2::new((x1 - x0).max(1.0), 3.0));
                    }
                    _ => {
                        let r = ride.unwrap();
                        let name = QUARTERS[(l.stations[r.st].q as i32 + dir) as usize].2;
                        let tw = text_w(name);
                        let x = ((x0 + x1) / 2.0 - tw / 2.0 + if dir > 0 { -60.0 } else { 60.0 }).min(W as f32 - 4.0 - tw).max(4.0);
                        *tf = at(x, RIDE_OY + 142.0, -95.7);
                        sp.image = gfx.text(&mut images, name, c("#ffd84a"));
                    }
                }
            }
            Piece::RTorn(_) | Piece::RNoMore => {
                let i = if let Piece::RTorn(i) = *piece { i } else { 0 };
                let short = ride.filter(|r| r.road.len() < 4);
                let e = short.map_or(-100.0, |r| ru(r.road.len() as f32 * 4.0));
                let on = short.is_some() && e > -20.0 && e < W as f32 + 20.0;
                show(&mut vis, on);
                if on {
                    *tf = if let Piece::RTorn(_) = piece {
                        at(sx(e) - 2.0 + (i % 2) as f32 * 3.0 * dir as f32, RIDE_OY + 100.0 + i as f32 * 10.0, -95.5)
                    } else {
                        at(sx(e + 70.0) - text_w("NO MORE BARS") / 2.0, RIDE_OY + 124.0, -95.5)
                    };
                }
            }
            Piece::RStone(i) | Piece::RUnder(i) | Piece::RHead(i) => {
                let Some(s) = stones.get(i) else {
                    show(&mut vis, false);
                    continue;
                };
                let (a, b) = (ru(s.b), ru(s.b) + s.len * RE - 2.0);
                let on = !(b < -10.0 || a > W as f32 + 10.0);
                show(&mut vis, on && (!s.bass || !matches!(piece, Piece::RHead(_))));
                if !on {
                    continue;
                }
                let x0 = sx(a).min(sx(b));
                let w = (b - a).abs();
                let past = a < LANTERN;
                match *piece {
                    Piece::RStone(_) => {
                        *tf = at(x0, RIDE_OY + s.y, -95.0);
                        sp.custom_size = Some(Vec2::new(w, 5.0));
                        sp.color = color(c(match (s.bass, past) {
                            (true, true) => "#a07ad0",
                            (true, false) => "#6a4a9a",
                            (false, true) => "#e8f0ff",
                            (false, false) => "#a8c0ff",
                        }));
                    }
                    Piece::RUnder(_) => {
                        *tf = at(x0, RIDE_OY + s.y + 5.0, -95.0);
                        sp.custom_size = Some(Vec2::new(w, 2.0));
                        sp.color = color(c(if s.bass { "#3a2a5a" } else { "#5a70c0" }));
                    }
                    _ => *tf = at(x0 + (8.0f32).min(w / 2.0) - 4.0, RIDE_OY + s.y - 6.0, -94.9),
                }
            }
            Piece::RHudBg | Piece::RHudRoad => show(&mut vis, ride.is_some()),
            Piece::RSlot(kk) | Piece::RSlotNum(kk) => {
                let Some(r) = ride else {
                    show(&mut vis, false);
                    continue;
                };
                let n = r.road.get(kk).copied();
                let lit = rbeat >= kk as f32 * 4.0 && rbeat < kk as f32 * 4.0 + 4.0;
                if let Piece::RSlot(_) = piece {
                    show(&mut vis, true);
                    sp.color = color(c(if n.is_none() { "#ff9b8a59" } else if lit { "#ffd84a" } else { "#fff6e0" }));
                } else {
                    show(&mut vis, n.is_some());
                    if let Some(n) = n {
                        let s = n.to_string();
                        *tf = at(44.0 + kk as f32 * 24.0 + ((20.0 - text_w(&s)) / 2.0 + 0.5).floor(), 7.0, 4.1);
                        sp.image = gfx.text(&mut images, &s, c("#2a3a8a"));
                    }
                }
            }
            Piece::RTo => {
                let Some(r) = ride else {
                    show(&mut vis, false);
                    continue;
                };
                show(&mut vis, true);
                let name = QUARTERS[(l.stations[r.st].q as i32 + dir) as usize].2.replace("THE ", "");
                let s = if dir > 0 { format!("TO {name} >") } else { format!("BACK TO {name}") };
                *tf = at(W as f32 - 6.0 - text_w(&s), 7.0, 4.0);
                sp.image = gfx.text(&mut images, &s, c("#ffd84a"));
            }
        }
        let _ = fl;
    }
    let _ = &view.roof;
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
            Some((0, _)) => {
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["AL HANISSIM", "(ride the scroll)", "", "The tune is in pieces.", "You hear only the bars you find,", "in the order you find them,", "and they are the road out.", "< > run   ^ jump", "Space: Kinny holds the bar", "", "tap or press a key"], 10.0)
            }
            Some((_, more)) => {
                let score = format!("oil drops {}   falls {}", l.drops_got, l.deaths);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                let gold = if l.got_gold { "and the GOLDEN NOTE!" } else { "a golden note hides up high..." };
                view.card_ents = card_look(&mut commands, &mut gfx, &mut images, &LOOK, &["AL HANISSIM!", "", "All sixteen bars, in order at last,", "and you climbed them to Shaar Yafo.", &score, gold, &time, if more { "tap to play again" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
