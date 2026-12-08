//! Wine and Cheese, ported from `levels/cheese.js`: the Greek camp by night. Space throws
//! cheese (a Yavan gobbles it and falls asleep, a step to stand on), X lobs wine (a splash makes
//! every Yavan near it dizzy; dizzy ones stagger, into the river if it's behind them). Ez the goat
//! makes you cheese. At the end Eliporni wants cheese, then wine, then cheese... till he nods off
//! and you jump on his head. Sleeping Yavanim are Nat Han's carriers and blockers.

use std::collections::VecDeque;

use crate::audio::{Music, Tune};
use crate::canvas::{W, c};
use crate::latke::{Btn, Controls, Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Part, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 212;
pub(crate) const ROWS: usize = 14;
pub(crate) const TENT: i32 = 176;

impl Tune for latka::cheese::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::cheese::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::cheese::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub(crate) fn solid(ch: u8) -> bool {
    matches!(ch, b'#' | b'h' | b'p' | b's' | b'k')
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
        let ch = self.0[row][col];
        if solid(ch) {
            Tile::Solid
        } else if ch == b'=' {
            Tile::OneWay
        } else {
            Tile::Empty
        }
    }
}

impl Map {
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        let (x, y) = ((px / T).floor() as i32, (py / T).floor() as i32);
        if x < 0 || x >= COLS as i32 || y < 0 || y >= ROWS as i32 {
            return b' ';
        }
        self.0[y as usize][x as usize]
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
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum YState {
    Walk,
    March,
    Eat,
    Sleep,
    Yawn,
    Dizzy,
    Run,
    Gone,
}

pub(crate) struct Yavan {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) dir: f32,
    pub(crate) state: YState,
    pub(crate) t: f32,
    vy: f32,
    pub(crate) bob: f32,
    said: bool,
    pub(crate) say: String,
    pub(crate) say_t: f32,
}

impl Yavan {
    pub(crate) fn asleep(&self) -> bool {
        matches!(self.state, YState::Sleep | YState::Yawn)
    }
    /// The step a sleeper makes: x0, x1, top, bottom.
    fn bed(&self) -> (f32, f32, f32, f32) {
        (self.x - 8.0, self.x + 8.0, self.y - 20.0, self.y)
    }
}

pub(crate) struct Item {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
    re: f32,
    t: f32,
    pub(crate) dropped: bool,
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

pub(crate) struct Shot {
    pub(crate) cheese: bool,
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    t: f32,
    pub(crate) spin: f32,
    dead: bool,
}

pub(crate) struct Olive {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    b: u32,
    dead: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum BossState {
    Awake,
    Yawn,
    Asleep,
}

pub(crate) struct Boss {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) want_cheese: bool,
    pub(crate) fed: u32,
    pub(crate) need: u32,
    pub(crate) state: BossState,
    t: f32,
    pub(crate) swat: f32,
    pub(crate) nod: f32,
    pub(crate) met: bool,
    last_b2: i64,
    pub(crate) say: String,
    pub(crate) say_t: f32,
}

impl Boss {
    fn bed(&self) -> (f32, f32, f32, f32) {
        (self.x - 16.0, self.x + 16.0, self.y - 32.0, self.y)
    }
}

pub(crate) struct Goat {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) found: bool,
    trail: VecDeque<(f32, f32)>,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    milk: f32,
    pub(crate) bob: f32,
    pub(crate) face: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Title,
    Play,
    Won,
}

enum Cmd {
    Hit,
    Shout,
    End,
    Heat(u32),
}

pub struct CheeseLevel {
    pub(crate) map: Map,
    pub(crate) yavanim: Vec<Yavan>,
    pub(crate) cheese: Vec<Item>,
    pub(crate) wine: Vec<Item>,
    pub(crate) drops: Vec<Thing>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) gelt: Thing,
    pub(crate) tents: Vec<(i32, i32, i32)>,
    pub(crate) boss: Boss,
    pub(crate) e: Goat,
    pub(crate) shots: Vec<Shot>,
    pub(crate) olives: Vec<Olive>,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) got_gelt: bool,
    shout: bool,
    pub(crate) n_cheese: u32,
    pub(crate) n_wine: u32,
    pub(crate) slept: u32,
    said_c: bool,
    said_w: bool,
    pub(crate) p: Latke,
    pub(crate) hurt: f32,
    c_held: bool,
    w_held: bool,
    pub(crate) cool: f32,
    pub(crate) check: (f32, f32),
    pub(crate) cam: f32,
    pub(crate) flash: f32,
    pub(crate) parts: Vec<Part>,
    pub(crate) win_t: f32,
    heat: u32,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    pub(crate) why: String,
    /// Latke x, y, the camera, and Ez's x, y, before the last step.
    pub(crate) prev: [f32; 5],
}

impl CheeseLevel {
    pub fn new() -> Self {
        let mut m = Map(vec![vec![b' '; COLS]; ROWS]);
        let mut rng = Rng(0xc4ee_5e00);
        let (mut drops, mut lamps, mut cheese, mut wine, mut yavanim, mut tents) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        macro_rules! drop_ { ($x:expr, $y:expr) => { drops.push(Thing { x: $x as f32 * T + 8.0, y: $y as f32 * T + 8.0, got: false }) }; }
        macro_rules! lamp { ($x:expr) => { lamps.push(Lamp { x: $x as f32 * T + 8.0, y: 12.0 * T, flare: -9.0 }) }; }
        macro_rules! cheese { ($x:expr) => { cheese!($x, 0.0) }; ($x:expr, $re:expr) => { cheese.push(Item { x: $x as f32 * T + 8.0, y: 12.0 * T - 5.0, got: false, re: $re, t: 0.0, dropped: false }) }; }
        macro_rules! wine { ($x:expr) => { wine!($x, 0.0) }; ($x:expr, $re:expr) => { wine.push(Item { x: $x as f32 * T + 8.0, y: 12.0 * T - 7.0, got: false, re: $re, t: 0.0, dropped: false }) }; }
        let mut yavan = |x: i32, x0: i32, x1: i32| {
            let bob = rng.f() * 6.0;
            yavanim.push(Yavan { x: x as f32 * T + 8.0, y: 12.0 * T, x0: x0 as f32 * T + 8.0, x1: x1 as f32 * T + 8.0, dir: -1.0, state: YState::Walk, t: 0.0, vy: 0.0, bob, said: false, say: String::new(), say_t: 0.0 });
        };
        let c1 = COLS as i32 - 1;
        m.bx(0, c1, 12, 13, b'#');
        m.bx(0, 0, 0, 11, b'#');
        m.bx(c1, c1, 0, 11, b'#');
        // the hills: Ez the goat by her hay
        lamp!(3);
        cheese!(7);
        drop_!(5, 10);
        drop_!(14, 10);
        drop_!(16, 10);
        m.set(12, 11, b'h');
        // one Yavan: throw him cheese
        cheese!(17);
        cheese!(19);
        yavan(28, 22, 30);
        for x in [24, 26, 28, 30] {
            drop_!(x, 9);
        }
        // the guard at the wall: sleep him, stand on him, up
        yavan(40, 39, 40);
        m.bx(41, 56, 8, 11, b'#');
        m.bx(50, 55, 10, 11, b' ');
        m.set(56, 10, b'f');
        m.set(56, 11, b'f');
        let gelt = Thing { x: 51.0 * T + 8.0, y: 12.0 * T, got: false };
        for x in [43, 45, 47, 49, 51, 53] {
            drop_!(x, 6);
        }
        // the wine jars
        lamp!(60);
        wine!(58);
        wine!(59);
        wine!(61);
        cheese!(62);
        // the palisade, three Yavanim behind it
        m.bx(65, 65, 10, 11, b'p');
        yavan(69, 67, 72);
        yavan(72, 69, 75);
        yavan(75, 72, 77);
        for x in [68, 71, 74, 77] {
            drop_!(x, 10);
        }
        m.bx(80, 80, 10, 11, b'p');
        // the fork: the guard at the stack and the tent tops, or the river stones
        lamp!(81);
        wine!(82);
        cheese!(83);
        yavan(85, 84, 85);
        m.bx(86, 87, 8, 10, b'h');
        m.bx(90, 111, 12, 13, b'~');
        for (a, b) in [(93, 94), (97, 98), (102, 103), (107, 108)] {
            m.bx(a, b, 12, 13, b's');
        }
        yavan(102, 102, 103);
        m.bx(88, 96, 7, 7, b'=');
        m.bx(99, 106, 6, 6, b'=');
        m.bx(109, 116, 7, 7, b'=');
        tents.extend([(88, 96, 7), (99, 106, 6), (109, 116, 7)]);
        for x in [90, 92, 94, 101, 103, 105, 111, 113, 115] {
            drop_!(x, if x > 98 && x < 107 { 4 } else { 5 });
        }
        for x in [95, 100, 105] {
            drop_!(x, 10);
        }
        // the march
        lamp!(128);
        cheese!(126);
        wine!(127);
        cheese!(130);
        wine!(131);
        yavan(140, 133, 145);
        yavan(143, 134, 145);
        m.bx(147, 149, 12, 13, b'~');
        yavan(156, 153, 159);
        yavan(158, 153, 159);
        yavan(164, 163, 164);
        m.bx(165, 166, 8, 11, b'h');
        m.bx(167, 172, 10, 11, b'h');
        for x in [136, 139, 142, 148, 152, 156, 165, 168, 171] {
            drop_!(x, if x == 148 { 9 } else if x > 164 { 6 } else { 10 });
        }
        // Eliporni's tent
        lamp!(177);
        cheese!(182, 4.0);
        wine!(184, 4.0);
        cheese!(186, 4.0);
        wine!(188, 4.0);
        m.bx(196, 210, 11, 11, b'#');
        let boss = Boss { x: 203.0 * T, y: 11.0 * T, want_cheese: true, fed: 0, need: 6, state: BossState::Awake, t: 0.0, swat: 0.0, nod: 0.0, met: false, last_b2: i64::MIN, say: String::new(), say_t: 0.0 };
        let start = (3.0 * T + 8.0, 12.0 * T);
        let e = Goat { x: 10.0 * T + 8.0, y: 12.0 * T, found: false, trail: VecDeque::new(), say: String::new(), say_t: 0.0, milk: 0.0, bob: 0.0, face: -1.0 };
        let p = Latke::new(start.0, start.1);
        CheeseLevel {
            map: m,
            yavanim,
            cheese,
            wine,
            drops,
            lamps,
            gelt,
            tents,
            boss,
            prev: [p.x, p.y, 0.0, e.x, e.y],
            e,
            shots: Vec::new(),
            olives: Vec::new(),
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            got_gelt: false,
            shout: false,
            n_cheese: 0,
            n_wine: 0,
            slept: 0,
            said_c: false,
            said_w: false,
            p,
            hurt: 0.0,
            c_held: false,
            w_held: false,
            cool: 0.0,
            check: start,
            cam: 0.0,
            flash: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            heat: 0,
            rng,
            feel: Feel::default(),
            cmds: Vec::new(),
            why: String::new(),
        }
    }

    fn say(&mut self, m: &str, s: f32) {
        self.e.say = m.to_string();
        self.e.say_t = s;
    }

    fn boss_talk(&mut self, m: &str, s: f32) {
        self.boss.say = m.to_string();
        self.boss.say_t = s;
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

    /// The solid boxes that aren't tiles: sleeping Yavanim, and Eliporni.
    pub(crate) fn beds(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut v: Vec<_> = self.yavanim.iter().filter(|y| y.asleep()).map(|y| y.bed()).collect();
        v.push(self.boss.bed());
        v
    }

    fn overlaps(&self, x0: f32, x1: f32, y0: f32, y1: f32) -> bool {
        self.p.overlaps(x0, x1, y0, y1)
    }

    fn die(&mut self, why: &str, events: &mut Vec<LevelEvent>) {
        self.deaths += 1;
        self.why = format!("{why} at {:.1},{:.1}", self.p.x / T, self.p.y / T);
        if why != "restart" {
            events.push(LevelEvent::Died);
        }
        let (x, y) = (self.p.x, self.p.y - 6.0);
        self.burst(x, y, 18, 120.0, 160.0, 0.0, 0.8, &["#d9a441", "#4a8ad0"]);
        self.p.put(self.check.0, self.check.1);
        self.hurt = 0.0;
        self.e.trail.clear();
        if self.e.found {
            self.e.x = self.p.x - 16.0;
            self.e.y = self.p.y;
        }
        self.n_cheese = self.n_cheese.max(2);
        self.flash = 0.3;
        if why != "restart" {
            let m = ["Meeeh! Splash!", "Soggy latke!", "Again! Meh!"][self.deaths as usize % 3];
            self.say(m, 1.8);
        }
    }

    fn throw_it(&mut self, cheese: bool) {
        if cheese && self.n_cheese == 0 {
            if self.e.found {
                self.say("No cheese! Meh, wait...", 1.4);
            }
            return;
        }
        if !cheese && self.n_wine == 0 {
            return;
        }
        self.cool = 0.28;
        let (x, f) = (self.p.x, self.p.face);
        if cheese {
            self.n_cheese -= 1;
            self.shots.push(Shot { cheese, x: x + f * 6.0, y: self.p.y - 6.0, vx: f * 260.0, vy: -60.0, t: 0.0, spin: 0.0, dead: false });
        } else {
            self.n_wine -= 1;
            self.shots.push(Shot { cheese, x: x + f * 6.0, y: self.p.y - 8.0, vx: f * 150.0 + self.p.vx * 0.3, vy: -280.0, t: 0.0, spin: 0.0, dead: false });
        }
    }

    fn splash(&mut self, x: f32, y: f32) {
        self.cmds.push(Cmd::Hit);
        self.burst(x, y, 16, 140.0, 110.0, 40.0, 0.7, &["#e05a7a", "#a0204a", "#a0204a"]);
        let px = self.p.x;
        for yv in &mut self.yavanim {
            if !yv.asleep() && yv.state != YState::Gone && (yv.x - x).abs() < 3.5 * T && (yv.y - 10.0 - y).abs() < 3.0 * T {
                yv.state = YState::Dizzy;
                yv.t = 8.0;
                yv.dir = if yv.x - px != 0.0 { (yv.x - px).signum() } else { 1.0 };
                yv.say = "Hic!".into();
                yv.say_t = 1.2;
            }
        }
    }

    fn update_shots(&mut self, dt: f32) {
        for k in 0..self.shots.len() {
            {
                let s = &mut self.shots[k];
                s.t += dt;
                s.vy += if s.cheese { 300.0 } else { 900.0 } * dt;
                s.x += s.vx * dt;
                s.y += s.vy * dt;
                if !s.cheese {
                    s.spin += dt * 14.0;
                }
            }
            let (sx, sy, cheese) = (self.shots[k].x, self.shots[k].y, self.shots[k].cheese);
            // a Yavan in the way
            let hit = self.yavanim.iter().position(|y| !(y.state == YState::Gone || y.asleep() || y.state == YState::Eat) && (sx - y.x).abs() < 9.0 && sy > y.y - 24.0 && sy < y.y);
            if let Some(i) = hit {
                if cheese {
                    let y = &mut self.yavanim[i];
                    y.state = YState::Eat;
                    y.t = 0.7;
                    y.say = "Gobble!".into();
                    y.say_t = 0.9;
                    self.cmds.push(Cmd::Hit);
                } else {
                    self.splash(sx, sy);
                }
                self.shots[k].dead = true;
                continue;
            }
            // Eliporni
            let b = &self.boss;
            if self.state == State::Play && b.state == BossState::Awake && sx > b.x - 22.0 && sx < b.x + 22.0 && sy > b.y - 46.0 && sy < b.y {
                self.feed_boss(cheese);
                self.shots[k].dead = true;
                if !cheese {
                    self.burst(sx, sy, 8, 80.0, 80.0, 0.0, 0.5, &["#a0204a"]);
                }
                continue;
            }
            // the ground: cheese stays where it lands, wine smashes
            let ch = self.map.at(sx, sy + 3.0);
            let vx = self.shots[k].vx;
            let vy = self.shots[k].vy;
            if solid(ch) || (ch == b'=' && vy > 0.0) || ch == b'~' || solid(self.map.at(sx + vx.signum() * 4.0, sy)) {
                if !cheese {
                    self.splash(sx, sy);
                } else if ch != b'~' && !solid(self.map.at(sx, sy - 4.0)) {
                    self.cheese.push(Item { x: sx, y: ((sy + 3.0) / T).floor() * T - 5.0, got: false, re: 0.0, t: 0.0, dropped: true });
                }
                self.shots[k].dead = true;
            }
            if self.shots[k].t > 3.0 {
                self.shots[k].dead = true;
            }
        }
        self.shots.retain(|s| !s.dead);
    }

    fn update_goat(&mut self, dt: f32) {
        self.e.bob += dt;
        self.e.say_t -= dt;
        if !self.e.found {
            if (self.p.x - self.e.x).abs() < 34.0 && self.state == State::Play {
                self.e.found = true;
                self.say("Meeeh! I'm Ez. I make cheese!", 2.8);
                self.cmds.push(Cmd::Hit);
                self.n_cheese = self.n_cheese.max(1);
            }
            return;
        }
        self.e.trail.push_back((self.p.x, self.p.y));
        if self.e.trail.len() > 600 {
            self.e.trail.pop_front();
        }
        let n = self.e.trail.len();
        let tgt = if n > 30 { self.e.trail[n - 30] } else { self.e.trail[0] };
        let nx = self.e.x + (tgt.0 - self.p.face * 14.0 - self.e.x) * (dt * 6.0).min(1.0);
        if (nx - self.e.x).abs() > 0.2 {
            self.e.face = (nx - self.e.x).signum();
        }
        self.e.x = nx;
        self.e.y += (tgt.1 - self.e.y) * (dt * 6.0).min(1.0);
        // a fresh cheese whenever you're low
        if self.n_cheese < 2 && self.state == State::Play {
            self.e.milk += dt;
            if self.e.milk > 4.0 {
                self.e.milk = 0.0;
                self.n_cheese += 1;
                let (x, y) = (self.e.x, self.e.y - 12.0);
                self.pop(x, y, "#ffd84a");
                if self.e.say_t < 0.0 {
                    let m = ["Meh! Fresh cheese!", "Here, cheese!", "Meeeh!"][self.t.floor() as usize % 3];
                    self.say(m, 1.4);
                }
            }
        } else {
            self.e.milk = 0.0;
        }
    }

    fn on_ground_y(&self, y: &Yavan) -> bool {
        let ch = self.map.at(y.x, y.y + 1.0);
        solid(ch) || ch == b'='
    }

    fn update_yavanim(&mut self, dt: f32) {
        for i in 0..self.yavanim.len() {
            {
                let y = &mut self.yavanim[i];
                y.bob += dt;
                y.say_t -= dt;
                if y.state == YState::Gone {
                    continue;
                }
            }
            // gravity
            if !self.on_ground_y(&self.yavanim[i]) && !self.yavanim[i].asleep() {
                let y = &mut self.yavanim[i];
                y.vy = (y.vy + 900.0 * dt).min(420.0);
                y.y += y.vy * dt;
                if self.on_ground_y(&self.yavanim[i]) {
                    let y = &mut self.yavanim[i];
                    y.y = (y.y / T).floor() * T;
                    y.vy = 0.0;
                }
            }
            let (yx, yy) = (self.yavanim[i].x, self.yavanim[i].y);
            if self.map.at(yx, yy - 2.0) == b'~' || yy > ROWS as f32 * T {
                let y = &mut self.yavanim[i];
                y.state = YState::Gone;
                y.say = "Hic! Blub...".into();
                y.say_t = 2.0;
                self.cmds.push(Cmd::Hit);
                self.burst(yx, 12.0 * T, 10, 60.0, 60.0, 60.0, 0.7, &["#9ac8f0"]);
                continue;
            }
            let near = (self.p.x - yx).abs() < 7.0 * T && (self.p.y - yy).abs() < 2.5 * T && self.state == State::Play;
            match self.yavanim[i].state {
                YState::Eat => {
                    let y = &mut self.yavanim[i];
                    y.t -= dt;
                    if y.t <= 0.0 {
                        y.state = YState::Sleep;
                        y.t = 30.0;
                        self.slept += 1;
                    }
                    continue;
                }
                YState::Sleep => {
                    let y = &mut self.yavanim[i];
                    y.t -= dt;
                    if y.t < 2.0 {
                        y.state = YState::Yawn;
                    }
                    continue;
                }
                YState::Yawn => {
                    self.yavanim[i].t -= dt;
                    if self.yavanim[i].t <= 0.0 {
                        let b = self.yavanim[i].bed();
                        self.yavanim[i].state = YState::Walk;
                        // he wakes up under you: a bump
                        if self.p.x + self.p.w / 2.0 > b.0 && self.p.x - self.p.w / 2.0 < b.1 && (self.p.y - b.2).abs() <= 1.0 {
                            self.p.vy = -150.0;
                            self.p.ground = false;
                        }
                    }
                    continue;
                }
                YState::Dizzy => {
                    let ahead = self.map.at(yx + self.yavanim[i].dir * 9.0, yy - 8.0);
                    let y = &mut self.yavanim[i];
                    y.t -= dt;
                    if solid(ahead) {
                        y.dir = -y.dir;
                    }
                    y.x += y.dir * (22.0 + 14.0 * (y.bob * 7.0).sin()) * dt;
                    if y.t <= 0.0 {
                        y.state = YState::Walk;
                        y.x0 = y.x0.min(y.x);
                        y.x1 = y.x1.max(y.x);
                    }
                    continue;
                }
                YState::Run => {
                    let y = &mut self.yavanim[i];
                    let goal = if y.dir > 0.0 { y.x1 } else { y.x0 };
                    y.x += (goal - y.x).signum() * 90.0 * dt;
                    if (goal - y.x).abs() < 3.0 {
                        y.state = YState::Walk;
                    }
                    continue;
                }
                _ => {}
            }
            // a cheese on the ground at his feet: he can't help himself
            if let Some(ci) = self.cheese.iter().position(|c| c.dropped && !c.got && (c.x - yx).abs() < 8.0 && (c.y - (yy - 5.0)).abs() < 10.0) {
                self.cheese[ci].got = true;
                let y = &mut self.yavanim[i];
                y.state = YState::Eat;
                y.t = 0.7;
                y.say = "Ooh, cheese!".into();
                y.say_t = 1.0;
                continue;
            }
            let px = self.p.x;
            let playing = self.state == State::Play;
            {
                let y = &mut self.yavanim[i];
                y.state = if near { YState::March } else { YState::Walk };
                if y.state == YState::March {
                    let d = (px - y.x).signum();
                    if px - y.x != 0.0 {
                        y.dir = d;
                    }
                    y.x += y.dir * 50.0 * dt;
                    if !y.said && playing {
                        y.said = true;
                        y.say = ["Halt!", "Cheese! Give!", "Stop, latke!"][i % 3].into();
                        y.say_t = 1.2;
                    }
                } else {
                    y.x += y.dir * 28.0 * dt;
                    if y.x <= y.x0 {
                        y.dir = 1.0;
                    }
                    if y.x >= y.x1 {
                        y.dir = -1.0;
                    }
                }
                y.x = y.x.clamp(y.x0, y.x1);
            }
            // he gets you: your cheese, or a knock
            let (yx, yy) = (self.yavanim[i].x, self.yavanim[i].y);
            if self.hurt <= 0.0 && self.overlaps(yx - 7.0, yx + 7.0, yy - 22.0, yy) {
                self.hurt = 1.1;
                let d = if self.p.x - yx != 0.0 { (self.p.x - yx).signum() } else { -1.0 };
                self.p.vx = d * 190.0;
                self.p.vy = -170.0;
                self.p.ground = false;
                self.cmds.push(Cmd::Hit);
                let y = &mut self.yavanim[i];
                if self.n_cheese > 0 {
                    self.n_cheese -= 1;
                    y.say = "Mine! Ha!".into();
                    y.say_t = 1.2;
                    y.state = YState::Run;
                    y.dir = if y.x - px != 0.0 { (y.x - px).signum() } else { 1.0 };
                } else {
                    y.say = "No cheese?!".into();
                    y.say_t = 1.2;
                    self.drops_got = self.drops_got.saturating_sub(2.min(self.drops_got));
                }
            }
        }
    }

    fn feed_boss(&mut self, cheese: bool) {
        if cheese == self.boss.want_cheese {
            self.boss.fed += 1;
            self.cmds.push(Cmd::Hit);
            let f = self.boss.fed as usize % 3;
            let m = if cheese { ["Mmm, cheese!", "Salty! I need a drink...", "More!"][f] } else { ["Ahh, wine!", "Mmm... now a nibble...", "Lovely..."][f] };
            self.boss_talk(m, 1.6);
            self.boss.want_cheese = !cheese;
            self.boss.nod = 1.0;
            if self.boss.fed >= self.boss.need {
                self.boss.state = BossState::Yawn;
                self.boss.t = 1.6;
                self.boss_talk("*YAWN*... just a little nap...", 2.4);
            }
        } else {
            self.boss.swat = 0.4;
            self.boss_talk(if cheese { "Feh! Not cheese now!" } else { "Feh! Not wine now!" }, 1.6);
        }
    }

    fn update_boss(&mut self, dt: f32, bar: i64, bpb: f64, beat: f64) {
        self.boss.say_t -= dt;
        self.boss.swat = (self.boss.swat - dt).max(0.0);
        self.boss.nod = (self.boss.nod - dt).max(0.0);
        if self.boss.state == BossState::Yawn {
            self.boss.t -= dt;
            if self.boss.t <= 0.0 {
                self.boss.state = BossState::Asleep;
                self.cmds.push(Cmd::Hit);
            }
        }
        let in_tent = self.p.x > (TENT + 2) as f32 * T;
        if self.boss.state == BossState::Awake && in_tent && self.state == State::Play {
            if !self.boss.met {
                self.boss.met = true;
                self.boss_talk("A latke! Bring me cheese... and wine!", 2.6);
                self.say("Feed him! Cheese, then wine!", 2.4);
            }
            // an olive flicked at you every three beats
            let b2 = ((bar as f64 * bpb + beat) / 3.0).floor() as i64;
            if b2 != self.boss.last_b2 {
                self.boss.last_b2 = b2;
                if self.t > 3.0 {
                    let (a, b) = (self.rng.f(), self.rng.f());
                    self.olives.push(Olive { x: self.boss.x - 18.0, y: self.boss.y - 30.0, vx: -(90.0 + a * 60.0), vy: -200.0 - b * 80.0, b: 0, dead: false });
                }
            }
        }
        for k in 0..self.olives.len() {
            let o = &mut self.olives[k];
            o.vy += 700.0 * dt;
            o.x += o.vx * dt;
            o.y += o.vy * dt;
            if solid(self.map.at(o.x, o.y + 2.0)) && o.vy > 0.0 {
                o.vy = -o.vy * 0.45;
                o.vx *= 0.7;
                o.b += 1;
                o.y = ((o.y + 2.0) / T).floor() * T - 2.0;
            }
            let (ox, oy) = (o.x, o.y);
            if self.hurt <= 0.0 && (ox - self.p.x).abs() < 8.0 && (oy - (self.p.y - 5.0)).abs() < 8.0 && self.state == State::Play {
                self.hurt = 0.9;
                self.p.vx = -150.0;
                self.p.vy = -140.0;
                self.p.ground = false;
                self.olives[k].dead = true;
                self.cmds.push(Cmd::Hit);
                self.drops_got = self.drops_got.saturating_sub(1);
            }
            let o = &mut self.olives[k];
            if o.b > 3 || o.x < (TENT - 2) as f32 * T {
                o.dead = true;
            }
        }
        self.olives.retain(|o| !o.dead);
        // asleep: jump on his head
        if self.boss.state == BossState::Asleep && self.state == State::Play && self.p.ground && (self.p.x - self.boss.x).abs() < 22.0 && (self.p.y - (self.boss.y - 32.0)).abs() < 2.0 {
            self.state = State::Won;
            self.win_t = 0.0;
            self.p.vy = -260.0;
            self.p.ground = false;
            self.cmds.push(Cmd::Hit);
            self.cmds.push(Cmd::End);
            self.boss_talk("OOF... zzzzzz...", 4.0);
            self.say("Laila tov, Eliporni!", 3.0);
            let (bx, by) = (self.boss.x, self.boss.y - 50.0);
            for i in 0..30 {
                let (a, b, cc) = (self.rng.f(), self.rng.f(), self.rng.f());
                self.parts.push(Part { x: bx + (a - 0.5) * 60.0, y: by, vx: (b - 0.5) * 120.0, vy: -60.0 - cc * 120.0, t: 1.2, c: c(if i % 2 == 1 { "#ffd84a" } else { "#fff3c0" }) });
            }
        }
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
        // run and jump (knocked back: no steering for a moment)
        let knocked = self.hurt > 0.6;
        let vx = self.p.vx;
        self.p.no_cut = knocked;
        self.p.control(pad, &self.feel, &cx.assists, dt);
        if knocked {
            self.p.vx = vx;
        }
        self.hurt = (self.hurt - dt).max(0.0);
        // throw: Space cheese (straight), X wine (lobbed)
        self.cool -= dt;
        if pad.c && !self.c_held && self.cool <= 0.0 {
            self.throw_it(true);
        }
        if pad.w && !self.w_held && self.cool <= 0.0 {
            self.throw_it(false);
        }
        self.c_held = pad.c;
        self.w_held = pad.w;
        let beds = self.beds();
        self.p.step_among(&self.map, &self.feel, &beds, dt);
        let (px, py) = (self.p.x, self.p.y);
        if (self.map.at(px, py + 1.0) == b'~' && !self.p.ground && py > 12.0 * T - 2.0) || py > ROWS as f32 * T + 20.0 || self.map.at(px, py - 2.0) == b'~' {
            return self.die("water", &mut cx.events);
        }
        self.update_goat(dt);
        self.update_yavanim(dt);
        self.update_shots(dt);
        let h = cx.heard.clone();
        self.update_boss(dt, h.bar, h.bpb, h.beat);
        if self.state != State::Play {
            return;
        }
        // pickups
        let (px, py) = (self.p.x, self.p.y);
        for i in 0..self.cheese.len() {
            let ci = &mut self.cheese[i];
            if ci.got {
                if ci.re > 0.0 {
                    ci.t -= dt;
                    if ci.t <= 0.0 && self.n_cheese < 3 {
                        ci.got = false;
                    }
                }
                continue;
            }
            if (ci.x - px).abs() < 11.0 && (ci.y - (py - 6.0)).abs() < 12.0 && self.n_cheese < 5 {
                ci.got = true;
                ci.t = ci.re;
                self.n_cheese += 1;
                let (x, y) = (ci.x, ci.y);
                self.pop(x, y, "#ffd84a");
                if !self.said_c {
                    self.said_c = true;
                    self.say("Cheese! Space throws it!", 2.4);
                }
            }
        }
        for i in 0..self.wine.len() {
            let wi = &mut self.wine[i];
            if wi.got {
                if wi.re > 0.0 {
                    wi.t -= dt;
                    if wi.t <= 0.0 && self.n_wine < 3 {
                        wi.got = false;
                    }
                }
                continue;
            }
            if (wi.x - px).abs() < 11.0 && (wi.y - (py - 6.0)).abs() < 13.0 && self.n_wine < 5 {
                wi.got = true;
                wi.t = wi.re;
                self.n_wine += 1;
                let (x, y) = (wi.x, wi.y);
                self.pop(x, y, "#c0305a");
                if !self.said_w {
                    self.said_w = true;
                    self.say("Wine! X lobs it!", 2.4);
                }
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
        let g = &self.gelt;
        if !g.got && (g.x - px).abs() < 12.0 && (g.y - 6.0 - (py - 6.0)).abs() < 12.0 {
            self.gelt.got = true;
            self.got_gelt = true;
            self.cmds.push(Cmd::Hit);
            self.say("Golden gelt! Meeeh!", 2.0);
            let (gx, gy) = (self.gelt.x, self.gelt.y - 6.0);
            self.burst(gx, gy, 16, 120.0, 120.0, 0.0, 0.8, &["#fff6c0", "#ffd700"]);
        }
        let t = self.t;
        let mut lit = false;
        for l in &mut self.lamps {
            if (l.x - px).abs() < 14.0 && (l.y - py).abs() < 24.0 && self.check.0 != l.x {
                self.check = (l.x, l.y);
                l.flare = t;
                lit = true;
            }
        }
        if lit {
            self.cmds.push(Cmd::Hit);
            cx.events.push(LevelEvent::Checkpoint);
        }
        // the march: the band shouts
        if !self.shout && px > 129.0 * T {
            self.shout = true;
            self.cmds.push(Cmd::Shout);
        }
        let nh = self.slept.min(8);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        let target = self.p.x - W as f32 / 2.0 + self.p.face * 30.0;
        self.cam += (target - self.cam) * (dt * 5.0).min(1.0);
        self.cam = self.cam.clamp(0.0, COLS as f32 * T - W as f32);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut latka::cheese::Band| b.hit()),
                Cmd::Shout => music.send(|b: &mut latka::cheese::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::cheese::Band| {
                    let _ = b.end();
                }),
                Cmd::Heat(h) => music.send(move |b: &mut latka::cheese::Band| b.set_heat(h)),
            }
        }
    }
}

impl Default for CheeseLevel {
    fn default() -> Self {
        Self::new()
    }
}

impl Level for CheeseLevel {
    fn bpm(&self) -> f64 {
        120.0
    }

    fn controls(&self) -> Controls {
        Controls::Five { mid: [Btn::C, Btn::W], x: Btn::W, enter: false }
    }

    fn start_music(&mut self, music: &mut Music) {
        let heat = self.heat;
        let shout = self.shout;
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut b = latka::cheese::Band::new(rate, seed, false).ok()?;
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
        if word == "boss" {
            self.e.found = true;
            self.p.put(190.0 * T + 8.0, 12.0 * T);
            self.n_cheese = 3;
            self.n_wine = 3;
            self.cam = 190.0 * T - W as f32 / 2.0;
        }
    }

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        self.prev = [self.p.x, self.p.y, self.cam, self.e.x, self.e.y];
        self.t += dt;
        match self.state {
            State::Title => {
                if cx.pressed {
                    self.state = State::Play;
                }
                return;
            }
            State::Won => {
                self.win_t += dt;
                self.update_parts(dt);
                self.update_shots(dt);
                self.boss.say_t -= dt;
                self.e.say_t -= dt;
                self.flush(cx.music);
                return;
            }
            State::Play => {}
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
    //! The JS's bot (`t_cheese.js`, routes xl, xh, gl, gh) on the port, on a fake clock at 132.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: CheeseLevel,
        t: f64,
        pad: Pad,
        frames: usize,
        seen: u32,
        log: Vec<String>,
    }

    impl Bot {
        fn new() -> Self {
            let mut l = CheeseLevel::new();
            l.state = State::Play;
            Bot { l, t: 0.0, pad: Pad::default(), frames: 0, seen: 0, log: Vec::new() }
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                let mut music = Music::default();
                let mut cx = Ctx { pad: self.pad, pressed: false, heard: Heard::fake(self.t, 132.0), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                self.l.update(&mut cx, 1.0 / 120.0);
            }
            self.t += 1.0 / 30.0;
            self.frames += 1;
            if std::env::var("TR").is_ok() && self.frames % 6 == 0 && self.frames > 360 && self.frames < 800 {
                let ys: Vec<String> = (2..5).map(|i| self.yc(i)).collect();
                let m = format!("   tr {:.2} {:.2} vx {:.0} g {} hurt {:.2} pad {:?} | {}", self.l.p.x / 16.0, self.l.p.y / 16.0, self.l.p.vx, self.l.p.ground, self.l.hurt, self.pad, ys.join(" / "));
                self.log.push(m);
            }
            if self.l.deaths > self.seen {
                self.seen = self.l.deaths;
                let m = format!("  died: {} t {:.1}", self.l.why, self.frames as f32 / 30.0);
                self.log.push(m);
            }
        }
        fn col(&self) -> f32 {
            self.l.p.x / 16.0
        }
        fn row(&self) -> f32 {
            self.l.p.y / 16.0
        }
        fn note(&mut self, m: &str) {
            let s = format!("{:.1}s {m} | col {:.1} row {:.1} drops {} deaths {}", self.frames as f32 / 30.0, self.col(), self.row(), self.l.drops_got, self.l.deaths);
            self.log.push(s);
        }
        fn tile(&self, x: f32, y: f32) -> u8 {
            let (c, r) = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
            if c < 0 || r < 0 || c >= COLS as i32 || r >= ROWS as i32 { 0 } else { self.l.map.0[r as usize][c as usize] }
        }
        fn hold(&mut self, pad: Pad, n: usize) {
            self.pad = pad;
            for _ in 0..n {
                self.frame();
            }
        }
        /// Run to a column; hop when blocked, at a gap with `leap`, at anything ahead with `hop_all`.
        fn seek(&mut self, c: f32, cond: impl Fn(&CheeseLevel) -> bool, max: usize, hop_all: bool, nohop: bool, jf: usize) -> bool {
            let mut hop = -10i32;
            for i in 0..max {
                if cond(&self.l) {
                    return true;
                }
                let p = &self.l.p;
                let dx = c * 16.0 + 8.0 - p.x;
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                let dir = if self.pad.r { 1.0 } else if self.pad.l { -1.0 } else { 0.0 };
                let mut want = false;
                if dir != 0.0 && p.ground && p.vx.abs() < 1.0 {
                    want = true;
                }
                let near = self.tile(p.x + dir * 14.0, p.y - 4.0);
                if hop_all && dir != 0.0 && p.ground && near != 0 && near != b' ' && near != b'B' {
                    want = true;
                }
                if want && hop <= -2 && !nohop {
                    hop = 12;
                }
                hop -= 1;
                self.pad.j = hop > 0 || i < jf;
                self.frame();
            }
            self.note(&format!("seek timeout {c}"));
            false
        }
        fn to(&mut self, c: f32, cond: impl Fn(&CheeseLevel) -> bool, max: usize) -> bool {
            self.seek(c, cond, max, false, false, 0)
        }
        fn to_hop(&mut self, c: f32, cond: impl Fn(&CheeseLevel) -> bool, max: usize) -> bool {
            self.seek(c, cond, max, true, false, 0)
        }
        fn wait(&mut self, cond: impl Fn(&CheeseLevel) -> bool, max: usize) -> bool {
            self.pad = Pad::default();
            for _ in 0..max {
                if cond(&self.l) {
                    return true;
                }
                self.frame();
            }
            self.note("wait timeout");
            false
        }
        fn jump_to(&mut self, c: f32, cond: impl Fn(&CheeseLevel) -> bool, max: usize, jf: usize) -> bool {
            self.pad.j = false;
            self.frame();
            for _ in 0..60 {
                if self.l.p.ground {
                    break;
                }
                self.frame();
            }
            self.seek(c, cond, max, false, true, jf)
        }
        fn yc(&self, i: usize) -> String {
            format!("{:.1} {:?}", self.l.yavanim[i].x / 16.0, self.l.yavanim[i].state)
        }
        /// Face the Yavan and throw when he's in range (cols).
        fn feed(&mut self, i: usize, mut cheese: bool, range: f32, max: usize, stay: bool) {
            let mut hop = 0i32;
            for _ in 0..max {
                let y = &self.l.yavanim[i];
                if y.state != YState::Walk && y.state != YState::March {
                    break;
                }
                self.pad = Pad::default();
                let d = y.x - self.l.p.x;
                let ammo = if cheese { self.l.n_cheese } else { self.l.n_wine };
                if ammo == 0 {
                    if !cheese {
                        cheese = true;
                    }
                    self.frame();
                    continue;
                }
                if d.abs() < range * 16.0 && d.abs() > 2.5 * 16.0 {
                    self.l.p.face = d.signum();
                    self.pad.c = cheese;
                    self.pad.w = !cheese;
                    self.frame();
                    self.pad.c = false;
                    self.pad.w = false;
                    self.frame();
                    for _ in 0..30 {
                        if self.l.shots.is_empty() {
                            break;
                        }
                        self.frame();
                    }
                } else if d.abs() <= 2.5 * 16.0 {
                    if d > 0.0 {
                        self.pad.l = true;
                    } else {
                        self.pad.r = true;
                    }
                    self.frame();
                } else if stay {
                    self.frame();
                } else {
                    let dir = if d > 0.0 { 1.0 } else { -1.0 };
                    if d > 0.0 {
                        self.pad.r = true;
                    } else {
                        self.pad.l = true;
                    }
                    let p = &self.l.p;
                    let near = self.tile(p.x + dir * 14.0, p.y - 4.0);
                    if p.ground && near != 0 && near != b' ' && near != b'f' && hop <= -2 {
                        hop = 12;
                    }
                    hop -= 1;
                    self.pad.j = hop > 0;
                    self.frame();
                }
            }
            let s = format!("Y{i} {}", self.yc(i));
            self.note(&s);
        }
        /// Run onto a sleeping Yavan, then jump from him to (c, r).
        fn climb(&mut self, i: usize, c: f32, r: f32) {
            let (yx, yy) = (self.l.yavanim[i].x, self.l.yavanim[i].y);
            self.to(yx / 16.0 - 2.2, |l| (l.p.x - (yx - 34.0)).abs() < 4.0, 200);
            self.jump_to(yx / 16.0 - 0.5, |l| l.p.ground && l.p.y <= yy - 15.0, 80, 14);
            let s = format!("on Y{i} row {:.2}", self.row());
            self.note(&s);
            self.hold(Pad::default(), 4);
            self.jump_to(c, |l| l.p.ground && l.p.y / 16.0 <= r + 0.01, 120, 18);
            let s = format!("up at {:.1},{:.1}", self.col(), self.row());
            self.note(&s);
        }

        fn run(&mut self, route: &str) {
            let r: Vec<char> = route.chars().collect();
            self.hold(Pad::default(), 4);
            self.to_hop(19.5, |l| l.p.x / 16.0 > 19.4, 600);
            let s = format!("start, Ez found {} cheese {}", self.l.e.found, self.l.n_cheese);
            self.note(&s);
            self.feed(0, true, 6.0, 400, false);
            self.to_hop(33.0, |l| l.p.x / 16.0 > 32.8, 300);
            self.note("past Y0");
            self.feed(1, true, 6.5, 400, false);
            self.climb(1, 43.0, 8.0);
            if r[0] == 'g' {
                self.to(57.0, |l| l.p.x / 16.0 > 57.2, 300);
                self.to(50.5, |l| l.got_gelt, 200);
                let s = format!("gelt {}", self.l.got_gelt);
                self.note(&s);
            }
            self.to_hop(62.5, |l| l.p.x / 16.0 > 62.3, 300);
            let s = format!("wine jars: wine {} cheese {}", self.l.n_wine, self.l.n_cheese);
            self.note(&s);
            self.to(62.5, |l| (l.p.x / 16.0 - 62.5).abs() < 0.2 && l.p.ground, 100);
            self.feed(2, false, 7.0, 300, true);
            self.hold(Pad::default(), 4);
            let s = format!("splash: {} / {} / {}", self.yc(2), self.yc(3), self.yc(4));
            self.note(&s);
            // (the JS bot ran at the two still on their feet and got lucky; the port's bot sleeps them)
            for i in [3, 4] {
                if matches!(self.l.yavanim[i].state, YState::Walk | YState::March) {
                    self.feed(i, true, 6.0, 300, false);
                }
            }
            self.to_hop(81.0, |l| l.p.x / 16.0 > 80.9, 400);
            let s = format!("fork; dizzy {} / {} / {}", self.yc(2), self.yc(3), self.yc(4));
            self.note(&s);
            if r[1] == 'h' {
                self.to(81.5, |l| l.p.x / 16.0 > 81.4, 100);
                self.feed(5, true, 5.0, 400, false);
                self.climb(5, 87.0, 8.0);
                self.jump_to(92.0, |l| l.p.ground && l.p.y / 16.0 <= 7.01, 80, 14);
                self.to(96.0, |l| l.p.x / 16.0 > 96.0, 200);
                self.jump_to(100.5, |l| l.p.ground && l.p.y / 16.0 <= 6.01 && l.p.x / 16.0 > 99.0, 80, 14);
                self.to(106.0, |l| l.p.x / 16.0 > 106.0, 200);
                self.jump_to(110.0, |l| l.p.ground && l.p.y / 16.0 <= 7.01 && l.p.x / 16.0 > 109.0, 80, 14);
                self.to(118.0, |l| l.p.x / 16.0 > 118.0 && l.p.ground && l.p.y / 16.0 > 11.9, 200);
                self.note("over the tents");
            } else {
                self.to(81.5, |l| l.p.x / 16.0 > 81.4, 100);
                self.feed(5, false, 5.0, 400, false);
                self.hold(Pad::default(), 30);
                self.to_hop(89.3, |l| l.p.x / 16.0 > 89.3, 200);
                let s = format!("bank; Y5 {}", self.yc(5));
                self.note(&s);
                self.jump_to(93.8, |l| l.p.ground && l.p.x / 16.0 > 93.0, 80, 14);
                self.jump_to(97.8, |l| l.p.ground && l.p.x / 16.0 > 97.0, 80, 14);
                self.note("stone 97");
                self.feed(6, false, 6.0, 400, false);
                self.hold(Pad::default(), 90);
                let s = format!("Y6 {}", self.yc(6));
                self.note(&s);
                if self.l.yavanim[6].state != YState::Gone {
                    self.feed(6, true, 6.0, 400, false);
                }
                self.jump_to(102.5, |l| l.p.ground && l.p.x / 16.0 > 102.0, 80, 14);
                self.jump_to(107.5, |l| l.p.ground && l.p.x / 16.0 > 107.0, 80, 14);
                self.jump_to(112.8, |l| l.p.ground && l.p.x / 16.0 > 112.2, 80, 14);
                self.note("over the river");
            }
            self.to_hop(131.5, |l| l.p.x / 16.0 > 131.3, 400);
            let s = format!("the march: wine {} cheese {}", self.l.n_wine, self.l.n_cheese);
            self.note(&s);
            self.feed(7, false, 7.0, 300, true);
            self.hold(Pad::default(), 4);
            let s = format!("splash: {} / {}", self.yc(7), self.yc(8));
            self.note(&s);
            self.to_hop(144.0, |l| l.p.x / 16.0 > 143.9, 300);
            self.hold(Pad::default(), 8);
            self.seek(146.6, |l| l.p.x / 16.0 > 146.5, 100, false, true, 0);
            self.jump_to(150.8, |l| l.p.ground && l.p.x / 16.0 > 150.0, 80, 18);
            self.note("over the well");
            self.feed(9, true, 6.0, 300, true);
            self.hold(Pad::default(), 6);
            if matches!(self.l.yavanim[10].state, YState::Walk | YState::March) {
                let w = self.l.n_wine == 0;
                self.feed(10, w, 6.0, 300, true);
            }
            self.to_hop(159.5, |l| l.p.x / 16.0 > 159.3, 300);
            self.feed(11, true, 5.0, 400, false);
            self.climb(11, 166.0, 8.0);
            self.to_hop(176.5, |l| l.p.x / 16.0 > 176.3, 400);
            self.note("the tent");
            self.to(188.5, |l| l.p.x / 16.0 > 188.3, 300);
            let s = format!("table: wine {} cheese {}", self.l.n_wine, self.l.n_cheese);
            self.note(&s);
            for _ in 0..12 {
                if self.l.boss.state != BossState::Awake {
                    break;
                }
                let cheese = self.l.boss.want_cheese;
                let have = |l: &CheeseLevel| if cheese { l.n_cheese } else { l.n_wine };
                if have(&self.l) == 0 {
                    self.to(182.0, move |l| (if cheese { l.n_cheese } else { l.n_wine }) > 0, 400);
                }
                self.to_hop(197.6, |l| l.p.x / 16.0 > 197.1 && l.p.x / 16.0 < 198.4 && l.p.ground, 300);
                self.pad = Pad::default();
                for _ in 0..12 {
                    if self.l.cool <= 0.0 {
                        break;
                    }
                    self.frame();
                }
                self.l.p.face = 1.0;
                self.pad.c = cheese;
                self.pad.w = !cheese;
                self.frame();
                self.pad = Pad::default();
                for _ in 0..50 {
                    if self.l.shots.is_empty() {
                        break;
                    }
                    self.frame();
                }
                let s = format!("fed {} -> {} wants cheese {}", if cheese { 'c' } else { 'w' }, self.l.boss.fed, self.l.boss.want_cheese);
                self.note(&s);
            }
            self.wait(|l| l.boss.state == BossState::Asleep, 200);
            let s = format!("Eliporni {:?}", self.l.boss.state);
            self.note(&s);
            self.to(198.6, |l| (l.p.x / 16.0 - 198.6).abs() < 0.3 && l.p.ground, 200);
            self.hold(Pad::default(), 6);
            self.seek(200.0, |l| l.p.x / 16.0 > 199.9, 60, false, true, 0);
            self.jump_to(203.0, |l| l.state == State::Won, 120, 20);
            let s = format!("won? {:?} timer {:.1} gelt {}", self.l.state, self.l.timer, self.l.got_gelt);
            self.note(&s);
        }
    }

    fn play(route: &str) {
        let mut b = Bot::new();
        b.run(route);
        let log = b.log.join("\n");
        println!("{log}");
        assert_eq!(b.l.state, State::Won, "route {route} didn't win\n{log}");
        assert_eq!(b.l.deaths, 0, "route {route} died\n{log}");
        if route.starts_with('g') {
            assert!(b.l.got_gelt, "no gelt\n{log}");
        }
    }

    #[test]
    fn river_road() {
        play("xl");
    }
    #[test]
    fn tent_tops() {
        play("xh");
    }
    #[test]
    fn river_road_with_the_gelt() {
        play("gl");
    }
    #[test]
    fn tent_tops_with_the_gelt() {
        play("gh");
    }
}
