//! The Sealed Jug, ported from `levels/temple.js`: the Beis HaMikdash after the Yavanim. Clear the
//! rubble and smash the avodah zaras with the hammer (Space/Enter); the kohen (found at the start)
//! checks each oil jug. The one with the Kohen Gadol's seal is under the big statue: then the
//! toppled idol rolls after you down the hall, over crumbling steps and spilled oil, till it jams in
//! the Heichal's low door. The level pops on each kan-ka-NIM of the chorus (KAN_BEATS).

use std::collections::VecDeque;

use crate::audio::{Music, Tune};
use crate::canvas::{W, c};
use crate::latke::{Btn, Controls, Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Part, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 200;
pub(crate) const ROWS: usize = 14;
pub(crate) const DOOR: i32 = 176;
pub(crate) const MENORAH: f32 = 190.0 * T;
pub(crate) const KAN_BARS: [i64; 6] = [18, 20, 24, 26, 28, 32];
/// kan on 2 for two triplet 8ths, ka on the third, NIM on 3 (beats counted from 0), as the band
/// plays them (crates/latka/src/temple.rs RHYTHMS[0]).
pub(crate) const KAN_BEATS: [f64; 3] = [1.0, 1.0 + 2.0 / 3.0, 2.0];
pub(crate) const KAN_WORDS: [&str; 3] = ["KAN", "KA", "NIM!"];

impl Tune for latka::temple::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::temple::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::temple::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub(crate) fn solid(ch: u8) -> bool {
    matches!(ch, b'#' | b'x' | b'w' | b'o' | b'c' | b'i')
}

pub(crate) struct Map(pub(crate) Vec<Vec<u8>>);

impl Grid for Map {
    fn width(&self) -> usize {
        COLS
    }
    fn height(&self) -> usize {
        ROWS
    }
    fn cell(&self, col: usize, row: usize) -> Tile {
        if solid(self.0[row][col]) { Tile::Solid } else { Tile::Empty }
    }
}

impl Map {
    pub(crate) fn get(&self, x: i32, y: i32) -> Option<u8> {
        (x >= 0 && (x as usize) < COLS && y >= 0 && (y as usize) < ROWS).then(|| self.0[y as usize][x as usize])
    }
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        self.get((px / T).floor() as i32, (py / T).floor() as i32).unwrap_or(b' ')
    }
    fn set(&mut self, x: i32, y: i32, ch: u8) {
        if x >= 0 && (x as usize) < COLS && y >= 0 && (y as usize) < ROWS {
            self.0[y as usize][x as usize] = ch;
        }
    }
    fn bx(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, ch: u8) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, ch);
            }
        }
    }
    fn ground(&mut self, x0: i32, x1: i32, row: i32) {
        self.bx(x0, x1, row, ROWS as i32 - 1, b'#');
    }
}

pub(crate) struct Thing {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
}

pub(crate) struct Lamp {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) flare: f32,
}

pub(crate) struct Jug {
    pub(crate) x: f32,
    pub(crate) y: f32,
    say: &'static str,
    pub(crate) hidden: bool,
    pub(crate) checked: bool,
    pub(crate) sealed: bool,
}

/// An avodah zara standing in the way (solid 'i' tiles while it stands).
pub(crate) struct Statue {
    pub(crate) x0: i32,
    pub(crate) x1: i32,
    pub(crate) y0: i32,
    pub(crate) y1: i32,
    pub(crate) hp: u32,
    pub(crate) big: bool,
    pub(crate) shake: f32,
    warned: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum IState {
    Lying,
    Wobble,
    Roll,
    Wait,
    Jammed,
}

/// The toppled idol: a big stone head rolling like a wheel.
pub(crate) struct Idol {
    pub(crate) x: f32,
    pub(crate) y: f32,
    v: f32,
    pub(crate) state: IState,
    t: f32,
    pub(crate) rot: f32,
}

pub(crate) struct Kohen {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) found: bool,
    trail: VecDeque<(f32, f32)>,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    pub(crate) bob: f32,
    pub(crate) face: f32,
    hint: f32,
}

pub(crate) struct Gadol {
    pub(crate) x: f32,
    pub(crate) y: f32,
    met: bool,
    pub(crate) t: f32,
    pub(crate) lit: u32,
    said: bool,
    ended: bool,
    pub(crate) say: String,
    pub(crate) say_t: f32,
}

/// The kan-ka-NIM pop: its punch, which syllable, since when, the last clock position, a nudge.
pub(crate) struct Kan {
    pub(crate) k: f32,
    pub(crate) n: i32,
    pub(crate) t: f32,
    last: f64,
    pub(crate) x: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Title,
    Play,
    Ending,
    Won,
}

enum Cmd {
    Hit,
    Shout,
    End,
    Heat(u32),
}

pub struct TempleLevel {
    pub(crate) map: Map,
    pub(crate) drops: Vec<Thing>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) jugs: Vec<Jug>,
    pub(crate) gold: Thing,
    pub(crate) pillars: Vec<i32>,
    pub(crate) statues: Vec<Statue>,
    pub(crate) idol: Idol,
    pub(crate) hammer: f32,
    pub(crate) k: Kohen,
    pub(crate) kg: Gadol,
    pub(crate) kan: Kan,
    /// Crumbling steps: tile index, seconds since stood on.
    pub(crate) crumbles: Vec<(usize, f32)>,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) got_gold: bool,
    shout: bool,
    pub(crate) checked: u32,
    pub(crate) jug: bool,
    pub(crate) chase: bool,
    pub(crate) smashed: u32,
    said_clear: bool,
    pub(crate) p: Latke,
    c_held: bool,
    pub(crate) check: (f32, f32),
    pub(crate) cam: f32,
    pub(crate) flash: f32,
    pub(crate) parts: Vec<Part>,
    pub(crate) win_t: f32,
    heat: u32,
    rng: Rng,
    feel: Feel,
    slick: Feel,
    cmds: Vec<Cmd>,
    pub(crate) why: String,
    /// Latke x, y, the camera, the kohen's x, y, the idol's x, y, before the last step.
    pub(crate) prev: [f32; 7],
}

impl TempleLevel {
    pub fn new() -> Self {
        let mut m = Map(vec![vec![b' '; COLS]; ROWS]);
        let (mut drops, mut lamps, mut jugs, mut statues, mut pillars) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        macro_rules! drop_ {
            ($x:expr, $y:expr) => {
                drops.push(Thing { x: $x as f32 * T + 8.0, y: $y as f32 * T + 8.0, got: false })
            };
        }
        let lamp = |lamps: &mut Vec<Lamp>, x: i32| lamps.push(Lamp { x: x as f32 * T + 8.0, y: 11.0 * T, flare: -9.0 });
        let jug = |jugs: &mut Vec<Jug>, x: i32, row: i32, say: &'static str, hidden: bool| jugs.push(Jug { x: x as f32 * T + 8.0, y: row as f32 * T, say, hidden, checked: false, sealed: say == "SEALED" });
        let statue = |m: &mut Map, st: &mut Vec<Statue>, x: i32, row: i32, big: bool| {
            let (w, h) = if big { (2, 5) } else { (1, 4) };
            st.push(Statue { x0: x, x1: x + w - 1, y0: row - h + 1, y1: row, hp: if big { 3 } else { 1 }, big, shake: 0.0, warned: false });
            m.bx(x, x + w - 1, row - h + 1, row, b'i');
        };
        m.ground(0, 37, 11);
        m.bx(0, 0, 0, 10, b'#');
        lamp(&mut lamps, 2);
        jug(&mut jugs, 11, 11, "Open! Not pure.", false);
        m.bx(15, 15, 10, 10, b'x');
        jug(&mut jugs, 15, 11, "Cracked!", true);
        m.bx(18, 22, 11, 11, b'o');
        m.bx(26, 26, 9, 10, b'x');
        jug(&mut jugs, 26, 11, "Empty! A Yavan drank it.", true);
        m.bx(29, 33, 9, 10, b'#');
        m.set(29, 10, b'w');
        m.bx(30, 31, 10, 10, b' ');
        let gold = Thing { x: 30.0 * T + 8.0, y: 11.0 * T, got: false };
        for x in [5, 9, 13, 17, 20, 23, 31, 35] {
            drop_!(x, if x == 31 { 7 } else { 9 });
        }
        statue(&mut m, &mut statues, 36, 10, false);
        m.bx(38, 40, 11, 13, b' ');
        m.bx(38, 40, 11, 11, b'c');
        m.ground(41, 46, 11);
        lamp(&mut lamps, 42);
        m.set(44, 10, b'#');
        m.bx(45, 46, 9, 10, b'#');
        for (a, b, ch) in [(47, 49, b'#'), (50, 52, b'c'), (53, 55, b'#'), (56, 58, b'c'), (59, 61, b'#'), (62, 64, b'c'), (65, 68, b'#')] {
            m.bx(a, b, 7, 7, ch);
        }
        pillars.extend([48, 54, 60, 66]);
        jug(&mut jugs, 60, 7, "Lamp oil for an idol. FEH!", false);
        statue(&mut m, &mut statues, 54, 6, false);
        for x in [48, 51, 54, 57, 63, 67] {
            drop_!(x, 5);
        }
        m.ground(47, 76, 11);
        m.bx(48, 52, 11, 11, b'o');
        m.bx(58, 61, 11, 11, b'o');
        m.bx(55, 55, 8, 10, b'x');
        jug(&mut jugs, 55, 11, "This one's a pickle jar...", true);
        statue(&mut m, &mut statues, 64, 10, false);
        jug(&mut jugs, 64, 11, "Open! Not pure.", true);
        for x in [50, 53, 57, 62, 67] {
            drop_!(x, 9);
        }
        m.bx(69, 70, 9, 10, b'#');
        lamp(&mut lamps, 73);
        m.bx(77, 83, 11, 13, b' ');
        m.bx(78, 79, 9, 9, b'c');
        m.bx(81, 82, 9, 9, b'c');
        m.ground(84, 96, 11);
        jug(&mut jugs, 86, 11, "Cracked!", false);
        m.bx(89, 89, 10, 10, b'x');
        for x in [78, 80, 82, 87, 90] {
            drop_!(x, if x < 84 { 7 } else { 9 });
        }
        statue(&mut m, &mut statues, 94, 10, true);
        jug(&mut jugs, 95, 11, "SEALED", true);
        m.ground(97, 199, 11);
        m.bx(102, 102, 10, 10, b'x');
        m.bx(104, 108, 11, 11, b'o');
        statue(&mut m, &mut statues, 110, 10, false);
        m.bx(114, 117, 11, 13, b' ');
        m.bx(114, 117, 11, 11, b'c');
        m.ground(120, 130, 10);
        m.bx(126, 126, 9, 9, b'x');
        m.bx(131, 134, 10, 13, b' ');
        m.bx(131, 134, 10, 10, b'c');
        m.ground(131, 134, 12);
        lamp(&mut lamps, 138);
        m.bx(141, 146, 11, 11, b'o');
        statue(&mut m, &mut statues, 150, 10, false);
        m.bx(156, 159, 11, 13, b' ');
        m.bx(156, 159, 11, 11, b'c');
        statue(&mut m, &mut statues, 166, 10, true);
        for x in [100, 106, 112, 118, 124, 128, 136, 144, 153, 162, 170] {
            drop_!(x, if x > 119 && x < 131 { 8 } else { 9 });
        }
        m.bx(DOOR, DOOR + 1, 0, 9, b'#');
        let p = Latke::new(3.0 * T + 8.0, 11.0 * T);
        let (px, py) = (p.x, p.y);
        let feel = Feel::default();
        let slick = Feel { acc_ground: 260.0, brake_ground: 120.0, ..feel };
        TempleLevel {
            map: m,
            drops,
            lamps,
            jugs,
            gold,
            pillars,
            statues,
            idol: Idol { x: 91.5 * T, y: 11.0 * T, v: 0.0, state: IState::Lying, t: 0.0, rot: 0.0 },
            hammer: 0.0,
            k: Kohen { x: 7.0 * T + 8.0, y: 11.0 * T, found: false, trail: VecDeque::new(), say: String::new(), say_t: 0.0, bob: 0.0, face: -1.0, hint: 0.0 },
            kg: Gadol { x: 185.0 * T + 8.0, y: 11.0 * T, met: false, t: 0.0, lit: 0, said: false, ended: false, say: String::new(), say_t: 0.0 },
            kan: Kan { k: 0.0, n: -1, t: 9.0, last: -1.0, x: 0.0 },
            crumbles: Vec::new(),
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            got_gold: false,
            shout: false,
            checked: 0,
            jug: false,
            chase: false,
            smashed: 0,
            said_clear: false,
            p,
            c_held: false,
            check: (px, py),
            cam: 0.0,
            flash: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            heat: 0,
            rng: Rng(0x7e3b_1e00),
            feel,
            slick,
            cmds: Vec::new(),
            why: String::new(),
            prev: [px, py, 0.0, 7.0 * T + 8.0, 11.0 * T, 91.5 * T, 11.0 * T],
        }
    }

    fn say(&mut self, m: &str, s: f32) {
        self.k.say = m.to_string();
        self.k.say_t = s;
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, spread: f32, up: f32, base: f32, t: f32, cols: &[&str]) {
        for i in 0..n {
            let (a, b) = (self.rng.f(), self.rng.f());
            self.parts.push(Part { x, y, vx: (a - 0.5) * spread, vy: -base - b * up, t, c: c(cols[i % cols.len()]) });
        }
    }

    fn pop(&mut self, x: f32, y: f32, col: &str) {
        self.burst(x, y, 5, 50.0, 40.0, 30.0, 0.4, &[col]);
    }

    fn follow_kan(&mut self, bar: i64, beat: f64, dt: f32) {
        self.kan.k = (self.kan.k - dt * 5.0).max(0.0);
        self.kan.t += dt;
        let pos = bar.rem_euclid(32) as f64 * 4.0 + beat;
        let last = self.kan.last;
        if last >= 0.0 && pos >= last && pos - last < 1.0 {
            for b in KAN_BARS {
                for (i, o) in KAN_BEATS.iter().enumerate() {
                    let at = (b - 1) as f64 * 4.0 + o;
                    if last < at && pos >= at {
                        self.kan.n = i as i32;
                        self.kan.t = 0.0;
                        self.kan.k = if i == 2 { 1.4 } else { 0.8 };
                        self.kan.x = (self.rng.f() - 0.5) * 40.0;
                        if i == 2 {
                            let t = self.t;
                            for l in &mut self.lamps {
                                l.flare = t;
                            }
                        }
                    }
                }
            }
        }
        self.kan.last = pos;
    }

    fn die(&mut self, why: &str, events: &mut Vec<LevelEvent>) {
        self.deaths += 1;
        self.why = format!("{why} at {:.1},{:.1}", self.p.x / T, self.p.y / T);
        if why != "restart" {
            events.push(LevelEvent::Died);
        }
        let (x, y) = (self.p.x, self.p.y.min(ROWS as f32 * T) - 6.0);
        self.burst(x, y, 18, 120.0, 160.0, 0.0, 0.8, &["#d9a441", "#e8d8a8"]);
        self.p.put(self.check.0, self.check.1);
        self.k.trail.clear();
        if self.k.found {
            self.k.x = self.p.x - 14.0;
            self.k.y = self.p.y;
        }
        // the crumbled steps come back; in the chase the idol goes back up the hall
        for (i, _) in self.crumbles.drain(..) {
            self.map.0[i / COLS][i % COLS] = b'c';
        }
        if self.chase {
            self.idol.x = self.idol.x.min(self.p.x - 7.0 * T);
            self.idol.v = 0.0;
            self.idol.state = IState::Wait;
            self.idol.t = 1.2;
        }
        self.flash = 0.3;
        if why == "idol" {
            let m = ["Squashed! Again, quick!", "RUN, latke!", "Don't stop for anything!"][self.deaths as usize % 3];
            self.say(m, 1.8);
        } else if why != "restart" {
            let m = ["Careful! The steps are crumbling!", "Oy! Mind the holes!", "Up you get!"][self.deaths as usize % 3];
            self.say(m, 1.8);
        }
    }

    fn reveal_jugs(&mut self) {
        let mut pops = Vec::new();
        for j in &mut self.jugs {
            if j.hidden && !solid(self.map.at(j.x, j.y - 4.0)) {
                j.hidden = false;
                pops.push((j.x, j.y - 8.0));
            }
        }
        for (x, y) in pops {
            self.pop(x, y, "#c8a060");
        }
    }

    fn clear_rubble(&mut self) {
        let mut any = false;
        let (px, py, face) = (self.p.x, self.p.y, self.p.face);
        for dx in [face * 12.0, face * 4.0] {
            let tx = ((px + dx) / T).floor() as i32;
            let ty1 = ((py - 1.0) / T).floor() as i32;
            for ty in ty1 - 3..=ty1 {
                if matches!(self.map.get(tx, ty), Some(b'x' | b'w')) {
                    // the whole pile goes (a wide pile too)
                    let mut stack = vec![(tx, ty)];
                    while let Some((x, y)) = stack.pop() {
                        if !matches!(self.map.get(x, y), Some(b'x' | b'w')) {
                            continue;
                        }
                        self.map.set(x, y, b' ');
                        any = true;
                        for k in 0..5 {
                            let (a, b, cc, d) = (self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f());
                            self.parts.push(Part { x: x as f32 * T + a * T, y: y as f32 * T + b * T, vx: (cc - 0.5) * 70.0, vy: -20.0 - d * 60.0, t: 0.6, c: c(if k % 2 == 1 { "#d8c89a" } else { "#9a8a6a" }) });
                        }
                        for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            stack.push((x + ox, y + oy));
                        }
                    }
                }
            }
        }
        // and the avodah zara in front of you: WHACK
        for i in 0..self.statues.len() {
            let o = &self.statues[i];
            if o.hp == 0 {
                continue;
            }
            let (fx, top) = (px + face * 14.0, py - 2.0);
            if fx >= o.x0 as f32 * T - 2.0 && fx <= (o.x1 + 1) as f32 * T + 2.0 && top >= o.y0 as f32 * T && py - 12.0 <= (o.y1 + 1) as f32 * T {
                self.smash(i, false);
                any = true;
                break;
            }
        }
        if !any {
            return;
        }
        self.reveal_jugs();
        if !self.said_clear {
            self.said_clear = true;
            if self.k.found {
                self.say("That's it! Clear it all away!", 1.6);
            }
        }
    }

    fn smash(&mut self, i: usize, by_idol: bool) {
        let o = &mut self.statues[i];
        o.hp = if by_idol { 0 } else { o.hp - 1 };
        o.shake = 0.25;
        let (x0, x1, y0, y1, hp, big) = (o.x0, o.x1, o.y0, o.y1, o.hp, o.big);
        let cx0 = (x0 + x1 + 1) as f32 / 2.0 * T;
        let hh = (y1 - y0 + 1) as f32 * T;
        for k in 0..6 {
            let (a, b, cc, d) = (self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f());
            self.parts.push(Part { x: cx0 + (a - 0.5) * 10.0, y: y0 as f32 * T + b * hh, vx: (cc - 0.5) * 90.0, vy: -30.0 - d * 70.0, t: 0.5, c: c(if k % 2 == 1 { "#b0b0ba" } else { "#ffffff" }) });
        }
        if hp > 0 {
            if !by_idol {
                let m = ["WHACK! Again!", "One more!"][(2 - hp as i32).clamp(0, 1) as usize];
                self.say(m, 1.0);
            }
            return;
        }
        self.map.bx(x0, x1, y0, y1, b' ');
        let n = if big { 34 } else { 18 };
        let cols = ["#9a9aa4", "#c8c8d0", "#6a6a76", "#ffd84a"];
        for k in 0..n {
            let (a, b, cc, d) = (self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f());
            self.parts.push(Part { x: cx0 + (a - 0.5) * 16.0 * (x1 - x0 + 1) as f32, y: y0 as f32 * T + b * hh, vx: (cc - 0.5) * 160.0, vy: -40.0 - d * 140.0, t: 0.9, c: c(cols[k % 4]) });
        }
        self.flash = self.flash.max(0.12);
        self.cmds.push(Cmd::Hit);
        self.smashed += 1;
        if !by_idol && self.k.found {
            let m = ["SMASHED! Feh, avodah zara!", "Gone! Ha!", "Into pieces!"][self.smashed as usize % 3];
            self.say(m, 1.4);
        }
        self.reveal_jugs();
    }

    fn check_jug(&mut self, i: usize) {
        if !self.k.found {
            return;
        }
        self.jugs[i].checked = true;
        self.checked += 1;
        self.cmds.push(Cmd::Hit);
        let (x, y) = (self.jugs[i].x, self.jugs[i].y);
        if self.jugs[i].sealed {
            self.jug = true;
            self.chase = true;
            self.say("The seal of the Kohen Gadol! PURE OIL!", 2.4);
            self.burst(x, y - 10.0, 30, 160.0, 140.0, 40.0, 1.1, &["#fff6c0", "#ffd84a"]);
            self.cmds.push(Cmd::Shout);
            self.shout = true;
            self.check = (x, y);
            self.idol.state = IState::Wobble;
            self.idol.t = 1.4;
            return;
        }
        let m = self.jugs[i].say;
        self.say(m, 1.8);
        self.burst(x, y - 8.0, 6, 60.0, 50.0, 30.0, 0.5, &["#a08a5a"]);
    }

    fn update_idol(&mut self, dt: f32, events: &mut Vec<LevelEvent>) {
        let id = &mut self.idol;
        match id.state {
            IState::Lying | IState::Jammed => return,
            IState::Wobble => {
                id.t -= dt;
                id.rot = (id.t * 30.0).sin() * 0.08;
                if id.t <= 0.0 {
                    id.state = IState::Roll;
                    self.cmds.push(Cmd::Hit);
                    self.say("THE IDOL! RUN!", 1.6);
                }
                return;
            }
            IState::Wait => {
                id.t -= dt;
                if id.t <= 0.0 {
                    id.state = IState::Roll;
                }
                return;
            }
            IState::Roll => {}
        }
        id.v = (id.v + 110.0 * dt).min(98.0);
        id.x += id.v * dt;
        id.rot += id.v * dt / 22.0;
        // it rides the floor (steps and all), and smashes the rubble in its way
        let col = (id.x / T).floor() as i32;
        let mut top = ROWS as i32;
        for cx in [col - 1, col, col + 1] {
            for y in 4..ROWS as i32 {
                if matches!(self.map.get(cx, y), Some(b'#' | b'o' | b'c')) {
                    top = top.min(y);
                    break;
                }
            }
        }
        if top < ROWS as i32 {
            self.idol.y += (top as f32 * T - self.idol.y) * (dt * 10.0).min(1.0);
        }
        for i in 0..self.statues.len() {
            let o = &self.statues[i];
            if o.hp > 0 && o.x0 <= col + 1 && o.x1 >= col + 1 {
                self.smash(i, true);
            }
        }
        for y in 4..ROWS as i32 {
            if self.map.get(col + 1, y) == Some(b'x') {
                self.map.set(col + 1, y, b' ');
                for _ in 0..4 {
                    let (a, b) = (self.rng.f(), self.rng.f());
                    self.parts.push(Part { x: (col + 1) as f32 * T + 8.0, y: y as f32 * T + 8.0, vx: 40.0 + a * 80.0, vy: -40.0 - b * 80.0, t: 0.6, c: c("#d8c89a") });
                }
            }
        }
        if self.idol.x + 22.0 >= DOOR as f32 * T {
            self.idol.x = DOOR as f32 * T - 22.0;
            self.idol.state = IState::Jammed;
            self.flash = 0.2;
            self.cmds.push(Cmd::Hit);
            let iy = self.idol.y - 20.0;
            for i in 0..24 {
                let (a, b) = (self.rng.f(), self.rng.f());
                self.parts.push(Part { x: DOOR as f32 * T, y: iy, vx: -a * 120.0, vy: -b * 140.0, t: 0.9, c: c(if i % 2 == 1 { "#8a7a6a" } else { "#c8b480" }) });
            }
            self.say("It's stuck in the door! Ha!", 2.0);
        }
        let (ix, iy) = (self.idol.x, self.idol.y);
        if self.state == State::Play && self.p.x - 6.0 < ix + 20.0 && self.p.x + 6.0 > ix - 20.0 && self.p.y > iy - 44.0 {
            self.die("idol", events);
        }
    }

    fn update_ending(&mut self, dt: f32) {
        self.kg.t += dt;
        if self.state == State::Ending {
            // walk up to him, hand him the jug
            if self.p.x < self.kg.x - 22.0 {
                self.p.x += 60.0 * dt;
                self.p.walk += dt * 6.0;
                self.p.face = 1.0;
            }
            if self.kg.t > 0.6 && !self.kg.said {
                self.kg.said = true;
                self.kg.say = "Baruch Hashem! Now I can light the menorah!".into();
                self.kg.say_t = 3.2;
                self.say("Pure oil, sealed!", 2.0);
            }
            if self.kg.t > 3.4 {
                self.kg.lit = (((self.kg.t - 3.4) / 0.35).floor() as u32 + 1).min(7);
            }
            if self.kg.t > 3.4 && !self.kg.ended {
                self.kg.ended = true;
                self.cmds.push(Cmd::Hit);
                self.cmds.push(Cmd::End);
            }
            if self.kg.t > 6.4 {
                self.state = State::Won;
                self.win_t = 0.0;
                self.burst(MENORAH, 5.0 * T, 30, 140.0, 120.0, 60.0, 1.2, &["#fff3c0", "#ffd84a"]);
            }
        }
        self.kg.say_t -= dt;
    }

    fn update_kohen(&mut self, dt: f32) {
        self.k.bob += dt;
        self.k.say_t -= dt;
        if self.k.hint > 0.0 {
            self.k.hint -= dt;
            if self.k.hint <= 0.0 && self.k.say_t < 0.3 {
                self.say("Find me every jug of oil. I'll check them!", 2.6);
            }
        }
        if !self.k.found {
            if (self.p.x - self.k.x).abs() < 30.0 && self.state == State::Play {
                self.k.found = true;
                self.cmds.push(Cmd::Hit);
                self.say("Oy, look what a mess the Yavanim made!", 2.6);
                self.k.hint = 2.7;
            }
            return;
        }
        self.k.trail.push_back((self.p.x, self.p.y));
        if self.k.trail.len() > 600 {
            self.k.trail.pop_front();
        }
        let lag = if self.chase { 10 } else { 26 };
        let n = self.k.trail.len();
        let tgt = if n > lag { self.k.trail[n - lag] } else { self.k.trail[0] };
        let k = (dt * 6.0).min(1.0);
        let nx = self.k.x + (tgt.0 - self.p.face * if self.chase { 10.0 } else { 16.0 } - self.k.x) * k;
        if (nx - self.k.x).abs() > 0.2 {
            self.k.face = (nx - self.k.x).signum();
        }
        self.k.x = nx;
        self.k.y += (tgt.1 - self.k.y) * k;
    }

    fn update_parts(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 300.0 * dt;
            p.t -= dt;
        }
        self.parts.retain(|p| p.t > 0.0);
    }

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        self.timer += dt;
        let pad = cx.pad;
        let slick = self.p.ground && self.map.at(self.p.x, self.p.y + 1.0) == b'o';
        let feel = if slick { self.slick } else { self.feel };
        self.p.control(pad, &feel, &cx.assists, dt);
        self.hammer = (self.hammer - dt).max(0.0);
        for o in &mut self.statues {
            o.shake = (o.shake - dt).max(0.0);
        }
        if pad.c && !self.c_held && self.hammer < 0.1 {
            self.hammer = 0.25;
            self.clear_rubble();
        }
        self.c_held = pad.c;
        self.p.step(&self.map, &feel, dt);
        if self.p.y > ROWS as f32 * T + 20.0 {
            return self.die("fell", &mut cx.events);
        }
        // crumbling steps: they go 0.45 s after you land on them, and come back 3 s later
        if self.p.ground {
            for ex in [self.p.x - 5.0, self.p.x + 5.0] {
                let (tx, ty) = ((ex / T).floor() as i32, ((self.p.y + 1.0) / T).floor() as i32);
                if self.map.get(tx, ty) == Some(b'c') {
                    let i = ty as usize * COLS + tx as usize;
                    if !self.crumbles.iter().any(|c| c.0 == i) {
                        self.crumbles.push((i, 0.0));
                    }
                }
            }
        }
        let mut k = 0;
        while k < self.crumbles.len() {
            let (i, t) = self.crumbles[k];
            let nt = t + dt;
            self.crumbles[k].1 = nt;
            let (x, y) = (i % COLS, i / COLS);
            if t < 0.45 && nt >= 0.45 {
                self.map.0[y][x] = b' ';
                for _ in 0..6 {
                    let (a, b, cc) = (self.rng.f(), self.rng.f(), self.rng.f());
                    self.parts.push(Part { x: x as f32 * T + a * T, y: y as f32 * T + 4.0, vx: (b - 0.5) * 40.0, vy: cc * 40.0, t: 0.7, c: c("#c8b480") });
                }
            }
            if nt > 3.4 && !((self.p.x - (x as f32 * T + 8.0)).abs() < 14.0 && (self.p.y - (y as f32 * T + T)).abs() < 20.0) {
                self.map.0[y][x] = b'c';
                self.crumbles.remove(k);
                continue;
            }
            k += 1;
        }
        self.update_kohen(dt);
        let (px, py) = (self.p.x, self.p.y);
        let mut warn = None;
        for o in &mut self.statues {
            if o.hp > 0 && !o.warned && self.k.found && o.x0 as f32 * T - px < 6.0 * T && o.x0 as f32 * T > px && ((o.y1 as f32 * T + T) - py).abs() < 3.0 * T {
                o.warned = true;
                warn = Some(o.big);
            }
        }
        if let Some(big) = warn {
            self.say(if big { "A BIG avodah zara! Smash it, quick!" } else { "An avodah zara! Quick, smash it!" }, 1.8);
        }
        self.update_idol(dt, &mut cx.events);
        // pickups
        let (px, py) = (self.p.x, self.p.y);
        for i in 0..self.jugs.len() {
            let j = &self.jugs[i];
            if !j.hidden && !j.checked && (j.x - px).abs() < 12.0 && (j.y - py).abs() < 16.0 {
                self.check_jug(i);
            }
        }
        let mut got = Vec::new();
        for d in &mut self.drops {
            if !d.got && (d.x - px).abs() < 10.0 && (d.y - (py - 6.0)).abs() < 11.0 {
                d.got = true;
                got.push((d.x, d.y));
            }
        }
        for (x, y) in got {
            self.drops_got += 1;
            self.pop(x, y, "#ffd36b");
        }
        let g = &self.gold;
        if !g.got && self.map.0[10][29] != b'w' && (g.x - px).abs() < 12.0 && (g.y - py).abs() < 14.0 {
            self.gold.got = true;
            self.got_gold = true;
            self.cmds.push(Cmd::Hit);
            self.say("A golden cup! Hidden from the Yavanim!", 2.6);
            let (gx, gy) = (self.gold.x, self.gold.y - 8.0);
            self.burst(gx, gy, 16, 120.0, 120.0, 0.0, 0.8, &["#fff6c0", "#ffd700"]);
        }
        let t = self.t;
        let mut lit = None;
        for l in &mut self.lamps {
            if (l.x - px).abs() < 14.0 && (l.y - py).abs() < 24.0 && self.check.0 != l.x {
                l.flare = t;
                lit = Some((l.x, l.y));
            }
        }
        if let Some(ch) = lit {
            self.check = ch;
            cx.events.push(LevelEvent::Checkpoint);
        }
        // the Kohen Gadol
        if px > (DOOR + 2) as f32 * T && !self.kg.met && self.state == State::Play {
            self.kg.met = true;
            self.state = State::Ending;
            self.win_t = 0.0;
            self.p.vx = 0.0;
            self.cmds.push(Cmd::Hit);
        }
        let nh = (self.checked + if self.chase { 3 } else { 0 }).min(8);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        let target = self.p.x - W as f32 / 2.0 + self.p.face * 30.0 + if self.chase { 40.0 } else { 0.0 };
        self.cam += (target - self.cam) * (dt * 5.0).min(1.0);
        self.cam = self.cam.clamp(0.0, COLS as f32 * T - W as f32);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut latka::temple::Band| b.hit()),
                Cmd::Shout => music.send(|b: &mut latka::temple::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::temple::Band| {
                    let _ = b.end();
                }),
                Cmd::Heat(h) => music.send(move |b: &mut latka::temple::Band| b.set_heat(h)),
            }
        }
    }
}

impl Default for TempleLevel {
    fn default() -> Self {
        Self::new()
    }
}

impl Level for TempleLevel {
    fn bpm(&self) -> f64 {
        165.0
    }

    fn controls(&self) -> Controls {
        Controls::Five { mid: [Btn::C, Btn::C], x: Btn::C, enter: true }
    }

    fn start_music(&mut self, music: &mut Music) {
        let (heat, shout) = (self.heat, self.shout);
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut b = latka::temple::Band::new(rate, seed, false, 0).ok()?;
            b.set_heat(heat);
            if shout {
                b.shout();
            }
            Some(b)
        });
    }

    fn restart(&mut self) {
        if self.state == State::Play {
            let mut ev = Vec::new();
            self.die("restart", &mut ev);
        }
    }

    fn won(&self) -> bool {
        self.state == State::Won
    }

    fn done(&self) -> bool {
        self.state == State::Won && self.win_t > 3.0
    }

    fn try_out(&mut self, word: &str) {
        self.k.found = true;
        match word {
            "jug" => {
                self.p.put(92.0 * T + 8.0, 11.0 * T);
                self.cam = 92.0 * T - W as f32 / 2.0;
            }
            "end" => {
                self.p.put(174.0 * T + 8.0, 11.0 * T);
                self.cam = 174.0 * T - W as f32 / 2.0;
            }
            _ => {}
        }
    }

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        self.prev = [self.p.x, self.p.y, self.cam, self.k.x, self.k.y, self.idol.x, self.idol.y];
        self.t += dt;
        if self.state == State::Title {
            if cx.pressed {
                self.state = State::Play;
            }
            return;
        }
        let (bar, beat) = (cx.heard.bar, cx.heard.beat);
        self.follow_kan(bar, beat, dt);
        if matches!(self.state, State::Won | State::Ending) {
            self.win_t += dt;
            self.update_ending(dt);
            self.update_parts(dt);
            self.update_kohen(dt);
            self.flush(cx.music);
            return;
        }
        self.play(cx, dt);
        self.update_parts(dt);
        self.flash = (self.flash - dt).max(0.0);
        self.flush(cx.music);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_temple.js`, ROUTE l|u + g, d) on the port, on a fake clock at 176.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: TempleLevel,
        t: f64,
        pad: Pad,
        frames: usize,
        seen: u32,
        log: Vec<String>,
        pops: Vec<(f32, i32)>,
    }

    #[derive(Clone, Copy)]
    struct Go {
        drop: bool,
        jump_at: Option<f32>,
        max: usize,
        nohop: bool,
    }

    const GO: Go = Go { drop: false, jump_at: None, max: 900, nohop: false };

    impl Bot {
        fn frame(&mut self) {
            for _ in 0..4 {
                let mut music = Music::default();
                let mut cx = Ctx { pad: self.pad, pressed: false, heard: Heard::fake(self.t, 176.0), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                let n = self.l.kan.n;
                let kt = self.l.kan.t;
                self.l.update(&mut cx, 1.0 / 120.0);
                if self.l.kan.t < kt {
                    let b = self.t * 176.0 / 60.0;
                    self.pops.push(((b % 4.0) as f32, self.l.kan.n));
                    let _ = n;
                }
                self.t += 1.0 / 120.0;
            }
            self.frames += 1;
            assert!(self.l.deaths <= 6, "{}", self.log.join("\n"));
            if self.l.deaths > self.seen {
                self.seen = self.l.deaths;
                let m = format!("  died: {} t {:.1}", self.l.why, self.frames as f32 / 30.0);
                self.log.push(m);
            }
        }
        fn col(&self) -> f32 {
            self.l.p.x / 16.0
        }
        fn note(&mut self, m: &str) {
            let s = format!("{:.1}s {m} | col {:.1} row {:.1} checked {} deaths {} idol {:.1} {:?}", self.frames as f32 / 30.0, self.col(), self.l.p.y / 16.0, self.l.checked, self.l.deaths, self.l.idol.x / 16.0, self.l.idol.state);
            self.log.push(s);
        }
        fn solid(&self, x: f32, y: f32) -> bool {
            matches!(self.l.map.get((x / 16.0).floor() as i32, (y / 16.0).floor() as i32), Some(b'#' | b'x' | b'w' | b'o' | b'c'))
        }
        fn floor_at(&self, x: f32, y: f32) -> bool {
            let mut yy = y;
            while yy < y + 40.0 {
                if self.solid(x, yy) {
                    return true;
                }
                yy += 4.0;
            }
            false
        }
        fn go(&mut self, c: f32, o: Go) -> bool {
            let mut hop: i32 = -10;
            for _ in 0..o.max {
                if self.l.state != State::Play {
                    return true;
                }
                let dx = c * 16.0 + 8.0 - self.l.p.x;
                if dx.abs() < 4.0 && self.l.p.ground {
                    self.pad.l = false;
                    self.pad.r = false;
                    self.pad.j = false;
                    self.frame();
                    return true;
                }
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                let dir = if self.pad.r { 1.0 } else { -1.0 };
                let (px, py, g) = (self.l.p.x, self.l.p.y, self.l.p.ground);
                let mut want = g && (self.solid(px + dir * 12.0, py - 4.0) || self.solid(px + dir * 12.0, py - 20.0));
                if g && !self.floor_at(px + dir * 10.0, py + 1.0) && !o.drop {
                    want = true;
                }
                if let Some(j) = o.jump_at
                    && g
                    && (self.col() - j).abs() < 0.3
                {
                    want = true;
                }
                if want && hop <= -3 && !o.nohop {
                    hop = 14;
                }
                hop -= 1;
                self.pad.j = hop > 0;
                self.frame();
            }
            self.note(&format!("go timeout {c}"));
            false
        }
        fn to(&mut self, c: f32) -> bool {
            self.go(c, GO)
        }
        fn wait(&mut self, n: usize) {
            self.pad.l = false;
            self.pad.r = false;
            self.pad.j = false;
            for _ in 0..n {
                self.frame();
            }
        }
        fn face(&mut self, d: f32) {
            self.pad.l = d < 0.0;
            self.pad.r = d > 0.0;
            self.frame();
            self.pad.l = false;
            self.pad.r = false;
            self.wait(6);
        }
        fn clear(&mut self, d: f32, n: usize) {
            self.face(d);
            for _ in 0..n {
                self.pad.c = true;
                self.frame();
                self.pad.c = false;
                self.wait(5);
            }
        }
        fn run(&mut self, r: &str) {
            self.wait(15);
            self.l.state = State::Play;
            self.wait(4);
            self.to(9.0);
            let m = format!("kohen found {}", self.l.k.found);
            self.note(&m);
            self.to(12.0);
            self.to(14.0);
            self.clear(1.0, 1);
            self.to(16.0);
            self.note("jug 15");
            self.to(25.0);
            self.clear(1.0, 1);
            self.to(27.0);
            self.note("jug 26");
            if r.contains('g') {
                self.to(28.0);
                self.clear(1.0, 1);
                self.to(30.0);
                let m = format!("gold {}", self.l.got_gold);
                self.note(&m);
                self.to(27.0);
            }
            self.to(35.0);
            self.clear(1.0, 1);
            let m = format!("smashed {}", self.l.smashed);
            self.note(&m);
            self.to(37.0);
            self.to(42.0);
            if r.contains('u') {
                self.to(45.0);
                self.go(49.0, Go { jump_at: Some(45.7), ..GO });
                self.to(53.0);
                self.clear(1.0, 1);
                self.go(66.0, Go { max: 600, ..GO });
                self.note("colonnade");
                self.to(68.0);
                self.go(72.0, Go { drop: true, ..GO });
            } else {
                // off the step and under the colonnade (Nat Han's physics hops onto the beam where
                // the JS's bonked its underside and fell to the floor)
                self.to(46.0);
                self.go(48.0, Go { nohop: true, ..GO });
                self.to(54.0);
                self.clear(1.0, 1);
                self.to(56.0);
                self.note("jug 55");
                self.to(63.0);
                self.clear(1.0, 1);
                self.to(65.0);
                self.to(72.0);
            }
            self.to(76.0);
            self.go(85.0, Go { jump_at: Some(76.3), ..GO });
            self.note("over the pit");
            self.to(88.0);
            self.clear(1.0, 1);
            self.to(93.0);
            self.clear(1.0, 3);
            self.to(95.0);
            let m = format!("sealed? {}", self.l.chase);
            self.note(&m);
            if r.contains('d') {
                self.wait(150);
                self.note("after waiting");
            }
            self.to(109.0);
            self.clear(1.0, 1);
            self.go(149.0, Go { max: 1200, ..GO });
            self.clear(1.0, 1);
            self.to(165.0);
            self.clear(1.0, 3);
            self.go(178.0, Go { max: 2400, ..GO });
            self.note("at the door");
            for _ in 0..900 {
                if self.l.state == State::Won {
                    break;
                }
                self.frame();
            }
            self.wait(90);
            let m = format!("end: {:?} timer {:.1} checked {} gold {} deaths {} drops {} smashed {}", self.l.state, self.l.timer, self.l.checked, self.l.got_gold, self.l.deaths, self.l.drops_got, self.l.smashed);
            self.note(&m);
        }
    }

    fn play(route: &str) -> Bot {
        let mut b = Bot { l: TempleLevel::new(), t: 0.0, pad: Pad::default(), frames: 0, seen: 0, log: Vec::new(), pops: Vec::new() };
        b.run(route);
        let log = b.log.join("\n");
        eprintln!("{route}:\n{log}");
        assert_eq!(b.l.state, State::Won, "{route}: not won\n{log}");
        // `d` stands still at the sealed jug: the idol squashes you, then waits up the hall
        if !route.contains('d') {
            assert_eq!(b.l.deaths, 0, "{route}: deaths\n{log}");
        }
        b
    }

    #[test]
    fn along_the_floor() {
        play("l");
    }

    #[test]
    fn up_on_the_colonnade() {
        play("u");
    }

    #[test]
    fn along_the_floor_with_the_gold() {
        let b = play("lg");
        assert!(b.l.got_gold);
    }

    #[test]
    fn up_waiting_for_the_idol() {
        let b = play("ud");
        assert!(b.l.deaths > 0 && b.l.deaths <= 3);
    }

    #[test]
    fn pops_on_kan_ka_nim() {
        // the pops land on beats 2, 2 and two thirds, 3 (counted from 1) of the chorus bars
        let b = play("l");
        assert!(!b.pops.is_empty());
        for &(beat, n) in &b.pops {
            let want = KAN_BEATS[n as usize] as f32;
            assert!((beat - want).abs() < 0.1, "pop {n} at beat {beat}, want {want}");
        }
    }
}
