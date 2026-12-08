//! The Shamash level's look, as Bevy entities: tiles baked into chunk images, the props, the
//! latke and the shamash as sprites that follow the level (drawn between its fixed steps), the
//! darkness as one mask over the screen, and the HUD, bubble and cards on the screen layer.

use bevy::prelude::*;

use crate::Playing;
use crate::canvas::{Canvas, H, Pic, W, c, darkness_mask};
use crate::gfx::{Clock, Flame, Flames, Gfx, HUD, Scoped, WORLD, WorldCam, at, bake, card, color, flame, rect, sprite, text_w};
use crate::latke::T;
use crate::shamash::{CANDLE_COLS, COLS, ROWS, ShamashLevel, State as Phase};

/// One piece of the level's look, and what it follows.
#[derive(Component, Clone, Copy)]
pub enum Piece {
    Bg,
    OilDot { x: f32, y: f32 },
    OilBubble { col: usize },
    Vent { v: usize, i: usize },
    CandleFlame(usize),
    Drop(usize),
    Dreidel(usize),
    MenorahFlame(usize),
    Door,
    Sham,
    ShamFlame,
    Zzz,
    Body,
    Foot(usize),
    Streak(usize),
    Spark(usize),
    Dark,
    Lurch,
    Death,
    HudDim(usize),
    HudFlame(usize),
    HudCandle,
    DropCount,
    Joined,
    BubbleBg,
    BubbleTail,
    BubbleText,
}

const SPARKS: usize = 160;

/// Pictures and the bits of view state that aren't entities.
#[derive(Resource)]
pub struct View {
    latke: Handle<Image>,
    blink: Handle<Image>,
    shamash: Handle<Image>,
    sleep: Handle<Image>,
    dreidel: [Handle<Image>; 2],
    door: [Handle<Image>; 2],
    dark: Handle<Image>,
    mask: Vec<u8>,
    card: Option<(u8, bool)>,
    card_ents: Vec<Entity>,
}

fn pic(images: &mut Assets<Image>, p: &Pic) -> Handle<Image> {
    bake(images, p.w, p.h, |c| c.pic(p, 0.0, 0.0, false, 1.0))
}

/// The tiles (all but the oil's ripples), in chunks of 32 columns.
fn bake_tiles(l: &ShamashLevel, c: &mut Canvas, x0: usize) {
    let map = &l.map.0;
    for (yy, row) in map.iter().enumerate().take(ROWS) {
        for xx in x0..(x0 + 32).min(COLS) {
            let (px, py) = ((xx - x0) as f32 * T, yy as f32 * T);
            match row[xx] {
                b'#' => {
                    c.fill_rect(px, py, T, T, crate::canvas::c("#3a3156"));
                    c.fill_rect(px, py + 7.0, T, 1.0, crate::canvas::c("#2a2342"));
                    let (a, b) = if yy % 2 == 1 { (4.0, 11.0) } else { (11.0, 4.0) };
                    c.fill_rect(px + a, py, 1.0, 7.0, crate::canvas::c("#2a2342"));
                    c.fill_rect(px + b, py + 8.0, 1.0, 8.0, crate::canvas::c("#2a2342"));
                    if yy > 0 && map[yy - 1][xx] != b'#' {
                        c.fill_rect(px, py, T, 2.0, crate::canvas::c("#4c4270"));
                    }
                }
                b'=' => {
                    c.fill_rect(px, py, T, 4.0, crate::canvas::c("#7a5130"));
                    c.fill_rect(px, py, T, 1.0, crate::canvas::c("#9c6c40"));
                    c.fill_rect(px + 2.0, py + 4.0, 2.0, 3.0, crate::canvas::c("#5a3a22"));
                    c.fill_rect(px + 12.0, py + 4.0, 2.0, 3.0, crate::canvas::c("#5a3a22"));
                }
                b'~' => c.fill_rect(px, py + 3.0, T, T - 3.0, crate::canvas::c("#b86a12")),
                b'^' => {
                    c.fill_rect(px, py, T, T, crate::canvas::c("#3a3156"));
                    let mut i = 1.0;
                    while i < T {
                        c.fill_rect(px + i, py, 2.0, 5.0, crate::canvas::c("#15121f"));
                        i += 3.0;
                    }
                }
                _ => {}
            }
        }
    }
}

/// Spawn the level's look.
pub fn spawn(l: &ShamashLevel, commands: &mut Commands, images: &mut Assets<Image>, gfx: &mut Gfx, flames: &Flames) {
    let s = |p: Piece| (p, Scoped);
    // the back wall: faint bricks, scrolling at half speed
    let bg = bake(images, W + 32, H, |cv| {
        let mut y = 0.0;
        while y < H as f32 {
            let mut x = -((y / 8.0) % 2.0) * 8.0;
            while x < (W + 32) as f32 {
                cv.fill_rect(x, y, 15.0, 7.0, c("#231e3b"));
                x += 16.0;
            }
            y += 8.0;
        }
    });
    commands.spawn((sprite(bg), at(0.0, 0.0, -100.0), WORLD, s(Piece::Bg)));
    for x0 in (0..COLS).step_by(32) {
        let img = bake(images, 32 * T as i32, (ROWS as f32 * T) as i32, |cv| bake_tiles(l, cv, x0));
        commands.spawn((sprite(img), at(x0 as f32 * T, 0.0, 0.0), WORLD, Scoped));
    }
    // the oil's ripples and bubbles
    for xx in 0..COLS {
        if l.map.0[12][xx] != b'~' {
            continue;
        }
        let (px, py) = (xx as f32 * T, 12.0 * T);
        for i in (0..16).step_by(2) {
            commands.spawn((rect(c("#f2a93a"), 2.0, 2.0), at(px + i as f32, py + 3.0, 0.5), WORLD, s(Piece::OilDot { x: px + i as f32, y: py + 3.0 })));
        }
        commands.spawn((rect(c("#ffd36b"), 2.0, 2.0), at(px, py, 0.6), WORLD, s(Piece::OilBubble { col: xx })));
    }
    for (v, _) in l.vents.iter().enumerate() {
        for i in 0..14 {
            commands.spawn((rect(c("#c8d2ff59"), 1.0, 6.0), at(0.0, 0.0, 1.0), WORLD, s(Piece::Vent { v, i })));
        }
    }
    let lamp = pic(images, &l.art.lamp);
    for lp in &l.lamps {
        commands.spawn((sprite(lamp.clone()), at(lp.x - 6.0, lp.y - 6.0, 2.0), WORLD, Scoped));
        commands.spawn((flame(flames, lp.x + 5.0, lp.y - 6.0, 0.8, 2.1), WORLD, Scoped));
    }
    let candles: Vec<Handle<Image>> = l.art.candles.iter().map(|p| pic(images, p)).collect();
    for (i, cd) in l.candles.iter().enumerate() {
        commands.spawn((sprite(candles[cd.n].clone()), at(cd.x - 3.0, cd.y - 10.0, 2.0), WORLD, Scoped));
        commands.spawn((flame(flames, cd.x, cd.y - 10.0, 0.9, 2.1), WORLD, s(Piece::CandleFlame(i))));
    }
    let drop = bake(images, 8, 10, |cv| {
        cv.ellipse(4.0, 7.5, 3.0, 3.6, 0.0, c("#e8a52a"));
        cv.ellipse(4.0, 4.0, 1.4, 1.8, 0.0, c("#e8a52a"));
        cv.fill_rect(2.0, 7.0, 1.0, 2.0, c("#fff2b0"));
    });
    for (i, d) in l.drops.iter().enumerate() {
        commands.spawn((sprite(drop.clone()), at(d.x - 4.0, d.y - 8.0, 2.0), WORLD, s(Piece::Drop(i))));
    }
    let dreidel = [pic(images, &l.art.dreidel[0]), pic(images, &l.art.dreidel[1])];
    for (i, d) in l.dreidels.iter().enumerate() {
        commands.spawn((sprite(dreidel[0].clone()), at(d.x - 5.0, d.y - 12.0, 2.0), WORLD, s(Piece::Dreidel(i))));
    }
    // the menorah, baked with its middle at (32, 42)
    let menorah = bake(images, 64, 44, |cv| {
        let (mx, my) = (32.0, 42.0);
        let gold = c("#b7871a");
        cv.fill_rect(mx - 10.0, my - 4.0, 20.0, 4.0, gold);
        cv.fill_rect(mx - 2.0, my - 30.0, 4.0, 26.0, gold);
        for i in 1..=4 {
            let r = i as f32 * 7.0;
            cv.fill_rect(mx - r, my - 30.0, 2.0, 1.0 + i as f32 * 3.0, gold);
            cv.fill_rect(mx + r - 2.0, my - 30.0, 2.0, 1.0 + i as f32 * 3.0, gold);
            cv.fill_rect(mx - r, my - 30.0 + i as f32 * 3.0, r, 2.0, gold);
            cv.fill_rect(mx, my - 30.0 + i as f32 * 3.0, r, 2.0, gold);
        }
        cv.fill_rect(mx - 30.0, my - 32.0, 60.0, 2.0, c("#f0c35a"));
        cv.fill_rect(mx - 3.0, my - 40.0, 6.0, 3.0, c("#f0c35a"));
        for (i, col) in CANDLE_COLS.iter().enumerate() {
            let x = mx - 28.0 + i as f32 * 7.0 + if i >= 4 { 1.0 } else { 0.0 };
            cv.fill_rect(x, my - 38.0, 3.0, 6.0, c(col));
        }
    });
    let (mx, my) = (l.menorah.0 + 8.0, l.menorah.1);
    commands.spawn((sprite(menorah), at(mx - 32.0, my - 42.0, 2.0), WORLD, Scoped));
    for i in 0..8 {
        let x = mx - 28.0 + i as f32 * 7.0 + if i >= 4 { 1.0 } else { 0.0 };
        commands.spawn((flame(flames, x + 1.5, my - 38.0, 0.7, 2.1), WORLD, s(Piece::MenorahFlame(i))));
    }
    let door_of = |images: &mut Assets<Image>, lit: bool| {
        bake(images, 26, 40, |cv| {
            cv.fill_rect(0.0, 0.0, 26.0, 40.0, c("#5a3a22"));
            cv.fill_rect(4.0, 4.0, 18.0, 36.0, if lit { c("#ffd98a") } else { c("#3a2616") });
            cv.fill_rect(18.0, 22.0, 2.0, 2.0, c("#c98a3a"));
        })
    };
    let door = [door_of(images, false), door_of(images, true)];
    commands.spawn((sprite(door[0].clone()), at(l.door.0, l.door.1 - 40.0, 1.5), WORLD, s(Piece::Door)));
    // the shamash
    let (shamash, sleep) = (pic(images, &l.art.shamash), pic(images, &l.art.sleep));
    commands.spawn((sprite(sleep.clone()), at(l.s.x - 5.0, l.s.y - 14.0, 3.0), WORLD, s(Piece::Sham)));
    commands.spawn((flame(flames, l.s.x, l.s.y - 14.0, 1.1, 3.1), WORLD, s(Piece::ShamFlame)));
    let z = gfx.text(images, "z", c("#c9cff0"));
    commands.spawn((sprite(z), at(0.0, 0.0, 3.2), WORLD, s(Piece::Zzz)));
    // the latke
    let (latke, blink) = (pic(images, &l.art.latke), pic(images, &l.art.blink));
    for i in 0..2 {
        commands.spawn((rect(c("#6e3f0f"), 2.0, 2.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Foot(i))));
    }
    commands.spawn((sprite(latke.clone()), at(0.0, 0.0, 4.1), WORLD, s(Piece::Body)));
    for i in 0..3 {
        commands.spawn((rect(c("#ffe69699"), 3.0, 1.0), at(0.0, 0.0, 4.0), WORLD, s(Piece::Streak(i))));
    }
    for i in 0..SPARKS {
        commands.spawn((rect(c("#ffffff"), 2.0, 2.0), at(0.0, 0.0, 6.0), WORLD, Visibility::Hidden, s(Piece::Spark(i))));
    }
    // the screen: darkness, flashes, bubble, HUD
    let dark = images.add(crate::gfx::image_of(&Canvas::new(W, H)));
    commands.spawn((sprite(dark.clone()), at(0.0, 0.0, 1.0), HUD, s(Piece::Dark)));
    commands.spawn((rect(c("#ffdc8c"), W as f32, H as f32), at(0.0, 0.0, 2.0), HUD, s(Piece::Lurch)));
    commands.spawn((rect(c("#000000"), W as f32, H as f32), at(0.0, 0.0, 3.0), HUD, s(Piece::Death)));
    commands.spawn((rect(c("#f5f2ff"), 10.0, 14.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleBg)));
    commands.spawn((rect(c("#f5f2ff"), 4.0, 3.0), at(0.0, 0.0, 5.0), HUD, s(Piece::BubbleTail)));
    commands.spawn((sprite(Handle::default()), at(0.0, 0.0, 5.1), HUD, s(Piece::BubbleText)));
    for i in 0..8 {
        commands.spawn((sprite(candles[i].clone()), at(8.0 + i as f32 * 9.0, 8.0, 6.0), HUD, s(Piece::HudCandle)));
        commands.spawn((flame(flames, 11.0 + i as f32 * 9.0, 8.0, 0.6, 6.1), HUD, s(Piece::HudFlame(i))));
        commands.spawn((rect(c("#04030e99"), 6.0, 10.0), at(8.0 + i as f32 * 9.0, 8.0, 6.1), HUD, s(Piece::HudDim(i))));
    }
    commands.spawn((sprite(Handle::default()), at(0.0, 8.0, 6.0), HUD, s(Piece::DropCount)));
    commands.spawn((sprite(Handle::default()), at(8.0, 24.0, 6.0), HUD, s(Piece::Joined)));
    commands.insert_resource(View { latke, blink, shamash, sleep, dreidel, door, dark, mask: Vec::new(), card: None, card_ents: Vec::new() });
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    if (b - a).abs() > 48.0 { b } else { a + (b - a) * k }
}

#[allow(clippy::too_many_arguments)]
pub fn sync(
    playing: Res<Playing>,
    fixed: Res<Time<Fixed>>,
    clock: Res<Clock>,
    view: Option<ResMut<View>>,
    mut gfx: ResMut<Gfx>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    mut cam: Single<&mut Transform, (With<WorldCam>, Without<Piece>)>,
    mut q: Query<(&Piece, &mut Transform, &mut Sprite, &mut Visibility, Option<&mut Flame>), Without<WorldCam>>,
) {
    let Some(mut view) = view else { return };
    let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<ShamashLevel>()) else { return };
    let k = fixed.overstep_fraction().clamp(0.0, 1.0);
    let (px, py) = (lerp(l.prev[0], l.p.x, k), lerp(l.prev[1], l.p.y, k));
    let (sx0, sy0) = (lerp(l.prev[2], l.s.x, k), lerp(l.prev[3], l.s.y, k));
    let cx = lerp(l.prev[4], l.cam, k).round();
    cam.translation.x = cx + W as f32 / 2.0;
    let t = l.t;
    let _ = clock;
    let show = |v: &mut Visibility, on: bool| *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    let lx = (px - 8.0).round();
    let ly = (py - 11.0).round();
    let bob = if l.s.found && !l.s.on_menorah { (l.s.bob * 9.0).sin() } else { 0.0 };
    let (sx, sy) = ((sx0 - 5.0).round(), (sy0 - 14.0 + bob).round());
    let playing_state = l.state != Phase::Title;
    for (piece, mut tf, mut sp, mut vis, fl) in &mut q {
        match *piece {
            Piece::Bg => *tf = at(cx - ((cx * 0.5) % 16.0), 0.0, -100.0),
            Piece::OilDot { x, y } => *tf = at(x, y + (t * 3.0 + x * 0.3).sin().round(), 0.5),
            Piece::OilBubble { col } => {
                let on = (col as i64 * 7 + (t * 2.0).floor() as i64) % 5 == 0;
                show(&mut vis, on);
                if on {
                    *tf = at(col as f32 * T + ((col * 5) % 12) as f32, 12.0 * T + 6.0 - (t * 8.0) % 4.0, 0.6);
                }
            }
            Piece::Vent { v, i } => {
                let vt = &l.vents[v];
                let n = if vt.on { 14 } else { 3 };
                show(&mut vis, i < n);
                let span = 12.0 * T - vt.top;
                let yy = 12.0 * T - ((t * if vt.on { 140.0 } else { 30.0 } + i as f32 * 37.0) % span);
                let xx = vt.x0 + ((i * 13) as f32 % (vt.x1 - vt.x0)) + (t * 5.0 + i as f32).sin() * 2.0;
                *tf = at(xx, yy, 1.0);
                sp.custom_size = Some(Vec2::new(1.0, if vt.on { 6.0 } else { 3.0 }));
                sp.color = color(if vt.on { c("#c8d2ff59") } else { c("#c8d2ff1f") });
            }
            Piece::CandleFlame(i) => show(&mut vis, l.candles[i].lit),
            Piece::Drop(i) => {
                let d = &l.drops[i];
                show(&mut vis, !d.got);
                *tf = at(d.x - 4.0, d.y + (t * 3.0 + d.x).sin() * 1.5 - 8.0, 2.0);
            }
            Piece::Dreidel(i) => {
                let d = &l.dreidels[i];
                *tf = at(d.x - 5.0, d.y - 12.0, 2.0);
                sp.image = view.dreidel[(d.sp * 10.0) as usize % 2].clone();
            }
            Piece::MenorahFlame(i) => show(&mut vis, l.menorah_lit && l.finale_t > 0.3 + i as f32 * 0.12),
            Piece::Door => sp.image = view.door[l.menorah_lit as usize].clone(),
            Piece::Sham => {
                *tf = at(sx, sy, 3.0);
                let img = if l.s.found { &view.shamash } else { &view.sleep };
                if sp.image != *img {
                    sp.image = img.clone();
                }
            }
            Piece::ShamFlame => {
                show(&mut vis, l.s.lit);
                if let Some(mut f) = fl {
                    f.x = sx + 5.0;
                    f.y = sy;
                }
            }
            Piece::Zzz => {
                show(&mut vis, !l.s.found);
                *tf = at(sx + 12.0, sy - 12.0 - (t * 6.0) % 6.0, 3.2);
            }
            Piece::Body => {
                show(&mut vis, playing_state);
                let squash = if l.p.ground { 0.0 } else if l.p.vy < 0.0 { -1.0 } else { 1.0 };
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
            Piece::Streak(i) => {
                show(&mut vis, playing_state && l.boost > 0.2);
                *tf = at(lx - 4.0 - i as f32 * 5.0, ly + 3.0 + i as f32 * 2.0, 4.0);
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
            Piece::Dark => {
                show(&mut vis, l.dark > 0.0);
                if l.dark > 0.0 {
                    let n = l.lit() as f32;
                    let fl = (t * 13.0).sin() * 1.5;
                    let mut lights = vec![(px - cx, py - 6.0, 30.0 + fl, 1.0)];
                    if l.s.lit {
                        lights.push((sx0 - cx, sy0 - 16.0, if l.s.found { 52.0 + n * 9.0 } else { 44.0 } + fl, 1.0));
                    }
                    for cd in l.candles.iter().filter(|c| c.lit) {
                        lights.push((cd.x - cx, cd.y - 14.0, 30.0 + n * 6.0 + fl, 1.0));
                    }
                    for lp in &l.lamps {
                        lights.push((lp.x + 5.0 - cx, lp.y - 8.0, 26.0 + fl, 0.9));
                    }
                    let x0 = (cx / T).floor() as usize;
                    for xx in x0..(COLS - 1).min(x0 + (W as f32 / T).ceil() as usize + 1) + 1 {
                        if l.map.0[12][xx] == b'~' {
                            lights.push((xx as f32 * T + 8.0 - cx, 12.0 * T + 4.0, 22.0, 0.55));
                        }
                    }
                    if l.menorah_lit {
                        lights.push((l.menorah.0 + 8.0 - cx, l.menorah.1 - 30.0, 60.0 + l.finale_t * 60.0, 1.0));
                    }
                    let mut mask = std::mem::take(&mut view.mask);
                    darkness_mask(&mut mask, W, H, l.dark, &lights);
                    if let Some(mut img) = images.get_mut(&view.dark) {
                        img.data = Some(mask.clone());
                    }
                    view.mask = mask;
                }
            }
            Piece::Lurch => {
                show(&mut vis, l.lurch > 0.6);
                sp.color = color(c("#ffdc8c").alpha((l.lurch - 0.6) * 0.15));
            }
            Piece::Death => {
                show(&mut vis, l.flash > 0.0);
                sp.color = color(crate::canvas::Rgba([0, 0, 0, 255]).alpha(l.flash * 3.0));
            }
            Piece::BubbleBg | Piece::BubbleTail | Piece::BubbleText => {
                let on = l.s.say_t > 0.0 && !l.s.say.is_empty();
                show(&mut vis, on);
                if on {
                    let (x, y) = (sx0 - cx, sy0 - 34.0);
                    let w = (W as f32 - 8.0).min(text_w(&l.s.say) + 10.0);
                    let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
                    let by = (y - 14.0).max(4.0).round();
                    match *piece {
                        Piece::BubbleBg => {
                            *tf = at(bx, by, 5.0);
                            sp.custom_size = Some(Vec2::new(w, 14.0));
                        }
                        Piece::BubbleTail => *tf = at(x.round() - 2.0, by + 14.0, 5.0),
                        _ => {
                            *tf = at(bx + 5.0, by + 3.0, 5.1);
                            sp.image = gfx.text(&mut images, &l.s.say, c("#1b1d3a"));
                        }
                    }
                }
            }
            Piece::HudCandle => show(&mut vis, l.state == Phase::Play),
            Piece::HudFlame(i) => show(&mut vis, l.state == Phase::Play && l.candles[i].lit),
            Piece::HudDim(i) => show(&mut vis, l.state == Phase::Play && !l.candles[i].lit),
            Piece::DropCount => {
                show(&mut vis, l.state == Phase::Play);
                let d = format!("*{}", l.drops_got);
                *tf = at(W as f32 - 8.0 - text_w(&d), 8.0, 6.0);
                sp.image = gfx.text(&mut images, &d, c("#f2cf6e"));
            }
            Piece::Joined => {
                let on = l.state == Phase::Play && l.joined_t > 0.0 && !l.joined.is_empty();
                show(&mut vis, on);
                if on {
                    sp.image = gfx.text(&mut images, &format!("+ {}", l.joined), c("#ecebf7"));
                    sp.color = Color::srgba(1.0, 1.0, 1.0, l.joined_t.min(1.0));
                }
            }
        }
    }
    // the cards
    let want = match l.state {
        Phase::Title => Some((0, false)),
        Phase::Won => Some((1, l.win_t > 2.5)),
        Phase::Play => None,
    };
    if want != view.card {
        for e in view.card_ents.drain(..) {
            commands.entity(e).despawn();
        }
        view.card = want;
        match want {
            Some((0, _)) => view.card_ents = card(&mut commands, &mut gfx, &mut images, &["THE SHAMASH LEVEL", "", "Someone blew out every", "candle in the house.", "", "Find the shamash.", "", "tap or press a key"], 10.0),
            Some((_, more)) => {
                let oops = format!("oil drops {}   oops {}", l.drops_got, l.deaths);
                let time = format!("time {}:{:02}", (l.timer / 60.0) as u32, (l.timer % 60.0) as u32);
                view.card_ents = card(&mut commands, &mut gfx, &mut images, &["CHAG SAMEACH!", "", "Eight candles and", "the shamash.", "", &oops, &time, "", if more { "tap to go on" } else { "" }], 10.0);
            }
            None => {}
        }
    }
}
