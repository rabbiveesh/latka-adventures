//! The Shamash level, ported from `levels/shamash.js`: wake the shamash in the dark, he lights
//! the eight candles (drafts blow him out, lamps and lit candles light him again), the band adds
//! a player per candle, and at the menorah the tune turns to five: the lurch carries your jump.

use crate::audio::{Music, Tune};
use crate::canvas::{Pic, W, c};
use crate::latke::{Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Part, Rng, update_parts};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 264;
pub(crate) const ROWS: usize = 14;
pub(crate) const CANDLE_COLS: [&str; 8] = ["#e85d5d", "#f29b38", "#f2d94e", "#6ccf6c", "#5ab0f0", "#8a7cf0", "#d77ce0", "#f07ca8"];
const COUNT: [&str; 8] = ["Echad!", "Shtayim!", "Shalosh!", "Arba!", "Chamesh!", "Shesh!", "Sheva!", "Shmoneh!"];
const STEP_NAMES: [&str; 10] = ["", "the bass", "the drums", "the piano", "the guitar", "the low horns", "the saxes", "the trumpets", "the lead", "the lead lets go"];

impl Tune for latka::shamash::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::shamash::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::shamash::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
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
        match self.0[row][col] {
            b'#' | b'^' => Tile::Solid,
            b'=' => Tile::OneWay,
            b'~' => Tile::Liquid,
            _ => Tile::Empty,
        }
    }
}

impl Map {
    fn at(&self, px: f32, py: f32) -> u8 {
        let (x, y) = ((px / T).floor() as i32, (py / T).floor() as i32);
        if x < 0 || x >= COLS as i32 || y < 0 {
            return b'#';
        }
        if y >= ROWS as i32 {
            return b' ';
        }
        self.0[y as usize][x as usize]
    }
}

#[derive(Clone)]
pub(crate) struct Drop {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
}
#[derive(Clone)]
pub(crate) struct Candle {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) lit: bool,
    pub(crate) n: usize,
}
#[derive(Clone)]
pub(crate) struct Lamp {
    pub(crate) x: f32,
    pub(crate) y: f32,
}
#[derive(Clone)]
pub(crate) struct Vent {
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) top: f32,
    pub(crate) phase: i64,
    pub(crate) on: bool,
}
#[derive(Clone)]
pub(crate) struct Dreidel {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) l: f32,
    pub(crate) r: f32,
    pub(crate) vx: f32,
    pub(crate) alive: bool,
    pub(crate) sp: f32,
}

pub(crate) struct Shamash {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) found: bool,
    pub(crate) lit: bool,
    pub(crate) trail: Vec<(f32, f32)>,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    pub(crate) bob: f32,
    pub(crate) on_menorah: bool,
}

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum State {
    Title,
    Play,
    Won,
}

pub(crate) struct Sprites {
    pub(crate) latke: Pic,
    pub(crate) blink: Pic,
    pub(crate) shamash: Pic,
    pub(crate) sleep: Pic,
    pub(crate) candles: Vec<Pic>,
    pub(crate) lamp: Pic,
    pub(crate) dreidel: [Pic; 2],
}

pub struct ShamashLevel {
    pub(crate) map: Map,
    pub(crate) drops: Vec<Drop>,
    pub(crate) candles: Vec<Candle>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) vents: Vec<Vent>,
    pub(crate) dreidels: Vec<Dreidel>,
    pub(crate) menorah: (f32, f32),
    pub(crate) door: (f32, f32),
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) p: Latke,
    pub(crate) boost: f32,
    pub(crate) s: Shamash,
    pub(crate) check: (f32, f32),
    pub(crate) cam: f32,
    pub(crate) lurch: f32,
    pub(crate) last_group: i32,
    pub(crate) flash: f32,
    pub(crate) dark: f32,
    pub(crate) parts: Vec<Part>,
    pub(crate) menorah_lit: bool,
    pub(crate) finale_t: f32,
    pub(crate) win_t: f32,
    pub(crate) step: u32,
    pub(crate) joined: &'static str,
    pub(crate) joined_t: f32,
    pub(crate) rng: Rng,
    pub(crate) feel: Feel,
    pub(crate) art: Sprites,
    pub(crate) finale_sent: bool,
    /// Latke x, y, shamash x, y and the camera before the last step (the view draws between).
    pub(crate) prev: [f32; 5],
}

fn sprites() -> Sprites {
    let lp: &[(char, &str)] = &[('o', "#6e3f0f"), ('L', "#d9a441"), ('l', "#a86f22"), ('y', "#f2cf6e"), ('w', "#fff"), ('k', "#1a1020"), ('m', "#5a2a0a")];
    let latke = Pic::from_rows(&["....oooooooo....", "..ooLLyyyLLLoo..", ".oLLyLLlLLLLLLo.", "oLLLLLLLLLlLLLLo", "oLlLwwLLLLwwLLLo", "oLLLwkLLLLwkLlLo", "oLLLLLLLLLLLLLLo", "oLlLLLLmmmmLLLLo", ".oLLLLLLmmLLLlo.", "..ooLLlLLLLLoo..", "....oooooooo...."], lp);
    let blink = Pic::from_rows(&["....oooooooo....", "..ooLLyyyLLLoo..", ".oLLyLLlLLLLLLo.", "oLLLLLLLLLlLLLLo", "oLlLLLLLLLLLLLLo", "oLLLkkLLLLkkLlLo", "oLLLLLLLLLLLLLLo", "oLlLLLLmmmmLLLLo", ".oLLLLLLmmLLLlo.", "..ooLLlLLLLLoo..", "....oooooooo...."], lp);
    let sp: &[(char, &str)] = &[('b', "#8b95c9"), ('B', "#eef0ff"), ('s', "#c9cff0"), ('w', "#fff"), ('k', "#1a1020"), ('m', "#7a3a3a"), ('g', "#b7871a"), ('G', "#f0c35a"), ('d', "#3a2a1a")];
    let body = [".bBBBBBsb.", ".bBBBBBsb.", ".bBBBBBsb.", ".bBBBBBsb.", ".bBBBBBsb.", "gggggggggg", ".gGGGGGGg.", "..gggggg.."];
    let mut awake = vec!["....dd....", "..bbbbbb..", ".bBBBBBsb.", ".bBwkBwkb.", ".bBBBBBsb.", ".bBBmmBsb."];
    awake.extend(body);
    let mut asleep = vec!["....dd....", "..bbbbbb..", ".bBBBBBsb.", ".bBkkBkkb.", ".bBBBBBsb.", ".bBBBBBsb."];
    asleep.extend(body);
    let candles = CANDLE_COLS.iter().map(|col| Pic::from_rows(&["..dd..", ".cccc.", ".cWcc.", ".cWcc.", ".cccc.", ".cccc.", ".cccc.", ".cccc.", "gggggg", ".gGGg."], &[('d', "#3a2a1a"), ('c', col), ('W', "#ffffff8c"), ('g', "#b7871a"), ('G', "#f0c35a")])).collect();
    let lamp = Pic::from_rows(&["..........cc", ".cccccccccc.", "cCCCCCCCCcc.", "cCCDCCDCCc..", "cCCCCCCCCc..", ".cccccccc..."], &[('c', "#7a3f22"), ('C', "#c56b3c"), ('D', "#e8a060")]);
    let dp: &[(char, &str)] = &[('k', "#6b3b1b"), ('r', "#2b5fb0"), ('R', "#5a8ae0"), ('w', "#f2f2ff")];
    let d0 = Pic::from_rows(&["....kk....", "....kk....", ".rrrrrrrr.", "rRRRRRRRrr", "rRwwwwRRrr", "rRRRRwRRrr", "rRRRRwRRrr", "rRwwwwRRrr", ".rRRRRRrr.", "..rRRRrr..", "...rRrr...", "....rr...."], dp);
    let d1 = Pic::from_rows(&["....kk....", "....kk....", ".rrrrrrrr.", "rrRRRRRRRr", "rrRwwRRRRr", "rrRwRwRRRr", "rrRwRRwRRr", "rrRwRRRwRr", ".rrRRRRRr.", "..rrRRRr..", "...rrRr...", "....rr...."], dp);
    Sprites { latke, blink, shamash: Pic::from_rows(&awake, sp), sleep: Pic::from_rows(&asleep, sp), candles, lamp, dreidel: [d0, d1] }
}

impl ShamashLevel {
    pub fn new() -> Self {
        let mut m = vec![vec![b' '; COLS]; ROWS];
        let mut set = |m: &mut Vec<Vec<u8>>, x: i32, y: i32, ch: u8| {
            if x >= 0 && (x as usize) < COLS && y >= 0 && (y as usize) < ROWS {
                m[y as usize][x as usize] = ch;
            }
        };
        let bx = |m: &mut Vec<Vec<u8>>, x0: i32, x1: i32, y0: i32, y1: i32, ch: u8, set: &mut dyn FnMut(&mut Vec<Vec<u8>>, i32, i32, u8)| {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    set(m, x, y, ch);
                }
            }
        };
        let (mut drops, mut candles, mut lamps, mut vents, mut dreidels) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        macro_rules! bx { ($x0:expr, $x1:expr, $y0:expr, $y1:expr, $ch:expr) => { bx(&mut m, $x0, $x1, $y0, $y1, $ch, &mut set) }; }
        macro_rules! drop_ { ($x:expr, $y:expr) => { drops.push(Drop { x: $x as f32 * T + 8.0, y: $y as f32 * T + 8.0, got: false }) }; }
        macro_rules! candle { ($x:expr, $y:expr) => { { let n = candles.len(); candles.push(Candle { x: $x as f32 * T + 8.0, y: ($y as f32 + 1.0) * T, lit: false, n }) } }; }
        macro_rules! lamp { ($x:expr, $y:expr) => { lamps.push(Lamp { x: $x as f32 * T + 8.0, y: ($y as f32 + 1.0) * T }) }; }
        macro_rules! vent { ($x0:expr, $x1:expr, $top:expr, $ph:expr) => { { bx!($x0, $x1, 12, 12, b'^'); vents.push(Vent { x0: $x0 as f32 * T, x1: ($x1 as f32 + 1.0) * T, top: $top as f32 * T, phase: $ph, on: false }) } }; }
        macro_rules! dreidel { ($x:expr, $y:expr, $l:expr, $r:expr) => { dreidels.push(Dreidel { x: $x as f32 * T + 8.0, y: ($y as f32 + 1.0) * T, l: $l as f32 * T, r: ($r as f32 + 1.0) * T, vx: 26.0, alive: true, sp: 0.0 }) }; }
        macro_rules! oil { ($x0:expr, $x1:expr) => { bx!($x0, $x1, 12, 12, b'~') }; }
        let c1 = COLS as i32 - 1;
        bx!(0, c1, 0, 0, b'#');
        bx!(0, c1, 12, 13, b'#');
        bx!(0, 0, 0, 13, b'#');
        bx!(c1, c1, 0, 13, b'#');
        // A: waking up in the dark
        for x in [5, 6, 7] { drop_!(x, 10); }
        bx!(9, 10, 11, 11, b'#');
        oil!(12, 14);
        for x in [12, 13, 14] { drop_!(x, 9); }
        bx!(17, 18, 11, 11, b'#');
        bx!(19, 20, 10, 11, b'#');
        // B: the shamash, dozing on a shelf
        bx!(22, 23, 9, 9, b'=');
        bx!(25, 30, 8, 11, b'#');
        let home = (28.0 * T + 8.0, 8.0 * T);
        // C: the first candle, a dreidel
        candle!(35, 11);
        bx!(40, 40, 11, 11, b'#');
        bx!(49, 49, 11, 11, b'#');
        dreidel!(44, 11, 41, 48);
        for x in 41..=48 { drop_!(x, 8 + if (x as f32 - 44.5).abs() > 2.5 { 1 } else { 0 }); }
        lamp!(52, 11);
        // D: a draft up to the ledge (blows him out; the ledge's lamp lights him again)
        vent!(55, 56, 3, 1);
        bx!(57, 65, 5, 11, b'#');
        lamp!(59, 4);
        candle!(64, 4);
        drop_!(55, 6);
        drop_!(56, 5);
        drop_!(55, 4);
        // E: the oil lake, shelves across it; a draft at its near shore back up to the ledge
        vent!(66, 67, 3, 0);
        oil!(68, 89);
        bx!(68, 71, 10, 10, b'=');
        bx!(74, 77, 10, 10, b'=');
        bx!(80, 82, 10, 10, b'=');
        candle!(81, 9);
        bx!(85, 88, 10, 10, b'=');
        bx!(90, 90, 11, 11, b'#');
        for x in [69, 70, 71, 75, 76, 77, 85, 86, 87] { drop_!(x, 7); }
        bx!(95, 95, 11, 11, b'#');
        bx!(102, 102, 11, 11, b'#');
        dreidel!(98, 11, 96, 101);
        drop_!(97, 8);
        drop_!(98, 7);
        drop_!(99, 7);
        drop_!(100, 8);
        candle!(105, 11);
        // F: a fork: the draft to the high road (blows him out), or under it when it rests
        lamp!(108, 11);
        vent!(111, 112, 4, 0);
        bx!(113, 124, 5, 5, b'=');
        for x in 114..=123 { drop_!(x, 4); }
        dreidel!(118, 11, 114, 123);
        bx!(113, 113, 11, 11, b'#');
        bx!(124, 124, 11, 11, b'#');
        lamp!(127, 11);
        // G: candle 5 at the top of a zigzag of shelves
        bx!(130, 133, 10, 10, b'=');
        bx!(135, 138, 8, 8, b'=');
        bx!(130, 133, 6, 6, b'=');
        bx!(135, 138, 4, 4, b'=');
        candle!(137, 3);
        drop_!(131, 9);
        drop_!(136, 7);
        drop_!(131, 5);
        drop_!(132, 5);
        oil!(141, 143);
        drop_!(142, 9);
        oil!(147, 149);
        drop_!(148, 9);
        // H: candle 6 in the dreidels' pit
        bx!(153, 154, 10, 11, b'#');
        bx!(167, 168, 10, 11, b'#');
        dreidel!(158, 11, 155, 166);
        dreidel!(163, 11, 155, 166);
        dreidels.last_mut().unwrap().vx = -34.0;
        candle!(161, 11);
        for x in (156..=165).step_by(3) { drop_!(x, 7); }
        // I: two drafts under a low ceiling, taking turns
        lamp!(172, 11);
        bx!(175, 186, 1, 5, b'#');
        vent!(177, 178, 6, 0);
        vent!(182, 183, 6, 1);
        drop_!(180, 10);
        drop_!(185, 10);
        candle!(190, 11);
        // J: candle 8 high over the oil lake, up a draft from an island
        lamp!(194, 11);
        oil!(197, 226);
        bx!(199, 201, 10, 10, b'=');
        bx!(203, 205, 10, 10, b'=');
        vent!(206, 212, 2, 1);
        bx!(213, 226, 4, 4, b'=');
        lamp!(214, 3);
        candle!(218, 3);
        // the way back: a draft on the far shore up to the high shelf
        vent!(228, 229, 2, 0);
        for x in [199, 200, 201, 203, 204, 205] { drop_!(x, 8); }
        for x in [221, 222, 223, 224] { drop_!(x, 3); }
        // K: the menorah, the frying pan, the kitchen door
        lamp!(232, 11);
        oil!(244, 249);
        let start = (2.0 * T + 8.0, 12.0 * T);
        ShamashLevel {
            map: Map(m),
            drops,
            candles,
            lamps,
            vents,
            dreidels,
            menorah: (238.0 * T, 12.0 * T),
            door: (256.0 * T, 12.0 * T),
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            p: Latke::new(start.0, start.1),
            boost: 0.0,
            s: Shamash { x: home.0, y: home.1, found: false, lit: true, trail: Vec::new(), say: String::new(), say_t: 0.0, bob: 0.0, on_menorah: false },
            check: start,
            cam: 0.0,
            lurch: 0.0,
            last_group: -1,
            flash: 0.0,
            dark: 0.965,
            parts: Vec::new(),
            menorah_lit: false,
            finale_t: 0.0,
            win_t: 0.0,
            step: 0,
            joined: "",
            joined_t: 0.0,
            rng: Rng(0x9e3779b97f4a7c15),
            feel: Feel::default(),
            art: sprites(),
            finale_sent: false,
            prev: [start.0, start.1, home.0, home.1, 0.0],
        }
    }

    fn say(&mut self, text: &str, secs: f32) {
        self.s.say = text.to_string();
        self.s.say_t = secs;
    }

    pub(crate) fn lit(&self) -> usize {
        self.candles.iter().filter(|c| c.lit).count()
    }

    fn spark(&mut self, x: f32, y: f32, n: usize, spread: f32, up: f32, t: f32, cols: [&str; 2]) {
        for i in 0..n {
            let (a, b) = (self.rng.f(), self.rng.f());
            self.parts.push(Part { x, y, vx: (a - 0.5) * spread, vy: -b * up, t, c: c(cols[i % 2]) });
        }
    }

    fn die(&mut self, manual: bool, events: &mut Vec<LevelEvent>) {
        if !manual {
            self.deaths += 1;
            events.push(LevelEvent::Died);
            let (x, y) = (self.p.x, self.p.y - 6.0);
            self.spark(x, y, 18, 120.0, 160.0, 0.8, ["#f2cf6e", "#ffffff66"]);
        }
        self.p.put(self.check.0, self.check.1);
        self.boost = 0.0;
        self.s.trail.clear();
        if self.s.found && !self.s.on_menorah {
            self.s.x = self.p.x - 18.0;
            self.s.y = self.p.y - 4.0;
        }
        self.flash = 0.25;
    }

    fn set_step(&mut self, s: u32, music: &mut Music) {
        if s != self.step {
            self.step = s;
            music.send(move |b: &mut latka::shamash::Band| b.set_step(s));
        }
    }

    fn update_shamash(&mut self, dt: f32, events: &mut Vec<LevelEvent>) {
        self.s.bob += dt;
        self.s.say_t -= dt;
        if !self.s.found {
            if (self.p.x - self.s.x).abs() < 26.0 && (self.p.y - self.s.y).abs() < 24.0 {
                self.s.found = true;
                self.check = (self.s.x, self.s.y);
                events.push(LevelEvent::Checkpoint);
                self.say("Oy! Who turned out the lights?", 3.2);
            }
            return;
        }
        if self.s.on_menorah {
            let k = (dt * 3.0).min(1.0);
            self.s.x += (self.menorah.0 + 8.0 - self.s.x) * k;
            self.s.y += (self.menorah.1 - 38.0 - self.s.y) * k;
            return;
        }
        self.s.trail.push((self.p.x, self.p.y));
        if self.s.trail.len() > 600 {
            self.s.trail.remove(0);
        }
        let lag = 22;
        let tgt = if self.s.trail.len() > lag { self.s.trail[self.s.trail.len() - lag] } else { self.s.trail[0] };
        let k = (dt * 7.0).min(1.0);
        self.s.x += (tgt.0 - self.p.face * 4.0 - self.s.x) * k;
        self.s.y += (tgt.1 - self.s.y) * k;
        // drafts blow him out
        let blown = self.vents.iter().any(|v| v.on && self.s.x > v.x0 - 2.0 && self.s.x < v.x1 + 2.0 && self.s.y > v.top);
        if blown && self.s.lit {
            self.s.lit = false;
            self.say("Pff!", 1.6);
            let (x, y) = (self.s.x, self.s.y - 30.0);
            self.spark(x, y, 8, 30.0, 70.0, 1.0, ["#8888aa88", "#8888aa88"]);
        }
        // light again from a lamp or a lit candle
        if !self.s.lit {
            let (sx, sy) = (self.s.x, self.s.y);
            let near = |x: f32, y: f32| (x - sx).abs() < 18.0 && (y - sy).abs() < 30.0;
            if self.lamps.iter().any(|l| near(l.x, l.y)) || self.candles.iter().any(|c| c.lit && near(c.x, c.y)) {
                self.s.lit = true;
                self.say("Ahh. Better.", 1.6);
            }
        }
        // light candles
        if self.s.lit {
            for i in 0..self.candles.len() {
                let cd = &self.candles[i];
                if !cd.lit && (cd.x - self.s.x).abs() < 22.0 && (cd.y - self.s.y).abs() < 34.0 {
                    self.candles[i].lit = true;
                    let n = self.lit();
                    self.say(COUNT[n - 1], 1.8);
                    self.joined = STEP_NAMES[(1 + n).min(9)];
                    self.joined_t = 3.0;
                    let (x, y) = (self.candles[i].x, self.candles[i].y - 14.0);
                    self.spark(x, y, 14, 80.0, 100.0, 0.7, ["#ffe08a", "#ffe08a"]);
                }
            }
        }
    }
}

impl Level for ShamashLevel {
    fn bpm(&self) -> f64 {
        144.0
    }

    fn start_music(&mut self, music: &mut Music) {
        let seed = crate::audio::seed();
        music.start(move |rate| latka::shamash::Band::new(rate, seed).ok());
        self.step = 0;
    }

    fn restart(&mut self) {
        if self.state == State::Play {
            let mut ev = Vec::new();
            self.die(true, &mut ev);
        }
    }

    fn won(&self) -> bool {
        self.state == State::Won
    }

    fn done(&self) -> bool {
        self.state == State::Won && self.win_t > 2.5
    }

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        self.prev = [self.p.x, self.p.y, self.s.x, self.s.y, self.cam];
        self.t += dt;
        let h = cx.heard.clone();
        match self.state {
            State::Title => {
                if cx.pressed {
                    self.state = State::Play;
                }
                return;
            }
            State::Won => {
                self.win_t += dt;
                update_parts(&mut self.parts, dt);
                return;
            }
            State::Play => {}
        }
        self.timer += dt;
        // lurch: in five, the short half of the bar (the "2" of 3+2) pushes forward
        let mut lurching = false;
        if h.finale && h.bpb == 5.0 {
            let group = if h.beat >= 3.0 { 1 } else { 0 };
            lurching = group == 1;
            if group == 1 && self.last_group == 0 {
                self.lurch = 1.0;
            }
            self.last_group = group;
        }
        self.lurch = (self.lurch - dt * 2.2).max(0.0);
        // run (the lurch boosts a forward jump)
        let ax = (cx.pad.r as i32 - cx.pad.l as i32) as f32;
        if lurching && !self.p.ground && ax > 0.0 {
            self.boost = (self.boost + dt * 8.0).min(1.0);
        } else if self.p.ground {
            self.boost = 0.0;
        }
        self.p.extra = self.boost * 110.0;
        self.p.control(cx.pad, &self.feel, &cx.assists, dt);
        // drafts
        for v in &mut self.vents {
            v.on = h.bar.rem_euclid(2) == v.phase && !self.menorah_lit;
            if v.on && self.p.x > v.x0 && self.p.x < v.x1 && self.p.y > v.top {
                self.p.vy = (self.p.vy - 2400.0 * dt).max(-230.0);
                self.p.ground = false;
            }
        }
        self.p.step(&self.map, &self.feel, dt);
        // hot oil
        let oil = self.map.at(self.p.x, self.p.y + 1.0) == b'~' || self.p.y > (ROWS as f32) * T;
        if oil {
            let (x, y) = (self.p.x, self.p.y);
            self.spark(x, y, 10, 60.0, 90.0, 0.6, ["#ffcf55", "#ffcf55"]);
            self.die(false, &mut cx.events);
        }
        // drops
        for d in &mut self.drops {
            if !d.got && (d.x - self.p.x).abs() < 10.0 && (d.y - (self.p.y - 6.0)).abs() < 11.0 {
                d.got = true;
                self.drops_got += 1;
                self.parts.push(Part { x: d.x, y: d.y, vx: 0.0, vy: -40.0, t: 0.3, c: c("#ffd36b") });
            }
        }
        // lamps: checkpoints
        for l in &self.lamps {
            if (l.x - self.p.x).abs() < 12.0 && (l.y - self.p.y).abs() < 20.0 && self.check.0 != l.x {
                self.check = (l.x, l.y);
                cx.events.push(LevelEvent::Checkpoint);
            }
        }
        // dreidels
        let mut hit = false;
        for d in &mut self.dreidels {
            if !d.alive {
                d.y += 200.0 * dt;
                continue;
            }
            d.x += d.vx * dt;
            d.sp += dt;
            if d.x < d.l + 6.0 {
                d.x = d.l + 6.0;
                d.vx = d.vx.abs();
            }
            if d.x > d.r - 6.0 {
                d.x = d.r - 6.0;
                d.vx = -d.vx.abs();
            }
            if (d.x - self.p.x).abs() < 10.0 + cx.assists.hitbox_forgiveness_px.min(0.0) && self.p.y > d.y - 14.0 && self.p.y - self.p.h < d.y {
                if self.p.vy > 40.0 && self.p.y < d.y - 6.0 {
                    d.alive = false;
                    self.p.vy = -230.0;
                    self.parts.push(Part { x: d.x, y: d.y - 8.0, vx: 0.0, vy: -60.0, t: 0.5, c: c("#fff") });
                } else {
                    hit = true;
                }
            }
        }
        if hit {
            self.die(false, &mut cx.events);
        }
        self.update_shamash(dt, &mut cx.events);
        // the band
        if !self.menorah_lit {
            let s = if self.s.found { 1 + self.lit() as u32 } else { 0 };
            self.set_step(s, cx.music);
        }
        // menorah
        if !self.menorah_lit && self.s.found && (self.p.x - (self.menorah.0 + 8.0)).abs() < 40.0 {
            let n = self.lit();
            if n == 8 && self.s.lit {
                self.menorah_lit = true;
                self.s.on_menorah = true;
                self.finale_t = 0.0;
                self.check = (self.menorah.0 + 48.0, self.menorah.1);
                self.say("Feel the five! Jump into the lurch!", 5.0);
                if !self.finale_sent {
                    self.finale_sent = true;
                    cx.music.send(|b: &mut latka::shamash::Band| {
                        let _ = b.finale();
                    });
                }
            } else if self.s.say_t <= 0.0 {
                let msg = if n < 8 { if 8 - n == 1 { "One candle missing!".to_string() } else { format!("{} candles missing!", 8 - n) } } else { "Pff, I'm out!".to_string() };
                self.say(&msg, 2.0);
            }
        }
        if self.menorah_lit {
            self.finale_t += dt;
            self.dark = (self.dark - dt * 0.35).max(0.0);
        } else {
            self.dark += ((0.965 - self.lit() as f32 * 0.048) - self.dark) * (dt * 2.0).min(1.0);
        }
        // the kitchen door
        if self.menorah_lit && self.p.x > self.door.0 - 4.0 {
            self.state = State::Won;
            self.win_t = 0.0;
            cx.music.send(|b: &mut latka::shamash::Band| b.end());
        }
        // camera
        let target = self.p.x - W as f32 * 0.42 + self.lurch * 10.0;
        self.cam += (target - self.cam) * (dt * 6.0).min(1.0);
        self.cam = self.cam.clamp(0.0, COLS as f32 * T - W as f32);
        update_parts(&mut self.parts, dt);
        self.flash = (self.flash - dt).max(0.0);
        self.joined_t -= dt;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

}

/// For bots and tests.
impl ShamashLevel {
    pub fn latke(&self) -> &Latke {
        &self.p
    }
    pub fn candles_lit(&self) -> usize {
        self.lit()
    }
    pub fn found(&self) -> bool {
        self.s.found
    }
    pub fn deaths(&self) -> u32 {
        self.deaths
    }
    pub fn win_t(&self) -> f32 {
        self.win_t
    }
    pub fn menorah_lit(&self) -> bool {
        self.menorah_lit
    }
    pub fn shamash_lit(&self) -> bool {
        self.s.lit
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_sim3.js`) on the port: each stretch from a teleport, with a fake clock.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: ShamashLevel,
        t: f64,
        pad: Pad,
        five: bool,
    }

    impl Bot {
        fn new() -> Self {
            let mut l = ShamashLevel::new();
            l.state = State::Play;
            Bot { l, t: 0.0, pad: Pad::default(), five: false }
        }
        fn heard(&self) -> Heard {
            if self.five {
                let b = self.t * 168.0 / 60.0;
                Heard { bar: (b / 5.0).floor() as i64, beat: b.rem_euclid(5.0), bpb: 5.0, bpm: 168.0, finale: true, raw: vec![] }
            } else {
                Heard::fake(self.t, 152.0)
            }
        }
        fn step(&mut self) {
            self.t += 1.0 / 120.0;
            let mut music = Music::default();
            let mut cx = Ctx { pad: self.pad, pressed: false, heard: self.heard(), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
            self.l.update(&mut cx, 1.0 / 120.0);
        }
        fn at(&mut self, col: f32, row: f32) {
            let (x, y) = (col * T + 8.0, (row + 1.0) * T);
            self.l.p.put(x, y);
            self.l.s.trail.clear();
            self.l.s.x = x - 18.0;
            self.l.s.y = y;
            self.l.check = (x, y);
            self.l.deaths = 0;
        }
        fn col(&self) -> f32 {
            self.l.p.x / T
        }
        fn row(&self) -> i32 {
            (self.l.p.y / T).round() as i32
        }
        /// Run for column `c` until `done`, hopping when blocked or when `jump_at` says.
        fn seek(&mut self, c: f32, done: impl Fn(&Self) -> bool, max: usize, jump_at: impl Fn(&Self) -> bool) -> bool {
            let mut hop = 0;
            for _ in 0..max {
                if done(self) {
                    return true;
                }
                let dx = c * T + 8.0 - self.l.p.x;
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                if self.l.p.ground && ((self.l.p.vx.abs() < 1.0 && (self.pad.l || self.pad.r)) || jump_at(self)) {
                    hop = 40;
                }
                hop -= 1;
                self.pad.j = hop > 0;
                self.step();
            }
            false
        }
        fn where_(&self) -> String {
            format!("col {:.1} row {:.1} deaths {} lit {} sh {}", self.col(), self.l.p.y / T, self.l.deaths, self.l.lit(), self.l.s.lit)
        }
    }

    #[test]
    fn wakes_the_shamash() {
        let mut b = Bot::new();
        let oil_ahead = |b: &Bot| b.l.map.at(b.l.p.x + 26.0, 12.5 * T) == b'~';
        // onto the step before the oil, then over it
        assert!(b.seek(10.0, |b| b.l.p.ground && b.row() == 11, 600, |_| false), "{}", b.where_());
        assert!(b.seek(20.0, |b| b.l.p.ground && b.row() == 10, 900, oil_ahead), "{}", b.where_());
        assert!(b.seek(23.0, |b| b.l.p.ground && b.row() == 9, 600, |_| true), "{}", b.where_());
        assert!(b.seek(28.0, |b| b.l.s.found, 600, |_| true), "{}", b.where_());
        assert_eq!(b.l.deaths, 0, "{}", b.where_());
    }

    #[test]
    fn climbs_the_zigzag_to_candle_5() {
        let mut b = Bot::new();
        b.l.s.found = true;
        for i in 0..4 {
            b.l.candles[i].lit = true;
        }
        b.at(128.0, 11.0);
        for (c, row) in [(131.0, 10), (136.0, 8), (131.0, 6), (137.0, 4)] {
            b.seek(c, move |b| b.l.p.ground && b.row() == row, 600, |_| true);
        }
        // as the JS bot does: keys still held from the last seek
        for _ in 0..60 {
            b.step();
        }
        assert!(b.l.candles[4].lit, "{}", b.where_());
    }

    #[test]
    fn crosses_the_dreidel_pit_to_candle_6() {
        let mut b = Bot::new();
        b.l.s.found = true;
        b.at(150.0, 11.0);
        b.seek(170.0, |b| b.l.p.x > 169.0 * T, 1500, |b| {
            let dir = if b.pad.r { 1.0 } else { -1.0 };
            b.l.dreidels.iter().any(|d| d.alive && (d.x - b.l.p.x).abs() < 34.0 && (d.x - b.l.p.x).signum() == dir)
        });
        assert!(b.l.candles[5].lit, "{}", b.where_());
    }

    #[test]
    fn rides_the_draft_to_candle_8() {
        let mut b = Bot::new();
        b.l.s.found = true;
        b.at(194.0, 11.0);
        assert!(b.seek(200.0, |b| b.l.p.ground && b.row() == 10, 400, |b| b.l.p.x > 196.4 * T), "shelf 1: {}", b.where_());
        assert!(b.seek(204.0, |b| b.l.p.ground && b.row() == 10 && b.l.p.x > 202.5 * T, 400, |b| b.l.p.x > 201.4 * T), "shelf 2: {}", b.where_());
        assert!(b.seek(209.0, |b| b.l.p.ground && b.l.p.x > 207.0 * T && b.row() == 12, 400, |_| false), "island: {}", b.where_());
        b.pad = Pad::default();
        for _ in 0..600 {
            if b.l.p.y <= 40.0 {
                break;
            }
            b.step();
        }
        b.seek(216.0, |b| b.l.p.ground && b.row() == 4, 400, |_| false);
        b.seek(218.0, |b| b.l.candles[7].lit, 300, |_| false);
        assert!(b.l.candles[7].lit, "{}", b.where_());
    }

    #[test]
    fn the_pan_needs_the_lurch() {
        for five in [false, true] {
            let mut b = Bot::new();
            b.l.s.found = true;
            b.five = five;
            b.at(238.0, 11.0);
            b.seek(243.0, |b| b.l.p.x > 243.0 * T + 4.0, 400, |_| false);
            b.pad.r = false;
            if five {
                while (b.heard().beat - 3.0).abs() > 0.02 {
                    b.step();
                }
            }
            b.pad = Pad { l: false, r: true, j: true, ..Pad::default() };
            let mut made = false;
            for _ in 0..300 {
                b.step();
                if b.l.deaths > 0 {
                    break;
                }
                if b.l.p.ground && b.l.p.x > 250.0 * T {
                    made = true;
                    break;
                }
            }
            assert_eq!(made, five, "five {five}: {}", b.where_());
        }
    }
}
