//! I Have a Little Dreidel, ported from `levels/dreidel.js`: the hills of Judea with caves to go
//! into (Down at a cave mouth). Ten Torah scrolls open the Maccabees' hideout. Sov the dreidel
//! (found at the start) is thrown with Space: every Yavan near him comes to watch and bet on the
//! letter, so you walk past. A Yavan who reaches you marches you back to the last torch. One cave
//! is Rabbi Shimon bar Yochai's: the band plays Bar Yochai and it says WRONG CAVE.

use std::collections::VecDeque;

use crate::audio::{Music, Tune};
use crate::canvas::{W, c};
use crate::latke::{Btn, Controls, Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Part, Rng};
use tilebody::{Grid, Tile};

pub(crate) const ROWS: usize = 14;
pub(crate) const HIDEOUT: f32 = 140.0;
pub(crate) const NEED: u32 = 10;

/// The two bands: the dreidel and (in the wrong cave) Bar Yochai. Only the one playing is filled,
/// so the other waits where it was.
pub struct Bands {
    a: latka::dreidel::Band,
    b: latka::dreidel::Band,
    active: usize,
}

impl Bands {
    fn cur(&mut self) -> &mut latka::dreidel::Band {
        if self.active == 1 { &mut self.b } else { &mut self.a }
    }
}

impl Tune for Bands {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        self.cur().fill(l, r)
    }
    fn clock(&self) -> Vec<f64> {
        if self.active == 1 { self.b.clock() } else { self.a.clock() }
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub(crate) fn solid(ch: u8, open: bool) -> bool {
    ch == b'#' || ch == b'D' && !open
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Over,
    Cave,
}

pub(crate) struct Door {
    pub(crate) x: f32,
    pub(crate) y: f32,
    to: usize,
    to_id: &'static str,
    id: &'static str,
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

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum YState {
    Walk,
    March,
    Watch,
    React,
    Return,
    Gone,
}

pub(crate) struct Yavan {
    pub(crate) x: f32,
    pub(crate) y: f32,
    x0: f32,
    x1: f32,
    pub(crate) dir: f32,
    pub(crate) state: YState,
    t: f32,
    vy: f32,
    home: f32,
    pub(crate) bob: f32,
    said: bool,
    pub(crate) guard: bool,
    pub(crate) spin: Option<u32>,
    pub(crate) slot: f32,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    fell: bool,
}

pub(crate) struct Area {
    pub(crate) name: &'static str,
    pub(crate) cols: usize,
    pub(crate) kind: Kind,
    pub(crate) map: Vec<Vec<u8>>,
    pub(crate) drops: Vec<Thing>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) scrolls: Vec<Thing>,
    pub(crate) dreidels: Vec<Thing>,
    pub(crate) doors: Vec<Door>,
    pub(crate) torches: Vec<(f32, f32)>,
    pub(crate) gold: Option<Thing>,
    /// Cave mouths in the overworld: x, y, the bonfire glow.
    pub(crate) outcrops: Vec<(f32, f32, bool)>,
    pub(crate) yavanim: Vec<Yavan>,
}

impl Area {
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        let (x, y) = ((px / T).floor() as i32, (py / T).floor() as i32);
        if x < 0 || x >= self.cols as i32 || y < 0 || y >= ROWS as i32 {
            return b' ';
        }
        self.map[y as usize][x as usize]
    }
}

/// An area as Nat Han's physics sees it (the hideout's door is open or not).
struct G<'a>(&'a Area, bool);

impl Grid for G<'_> {
    fn width(&self) -> usize {
        self.0.cols
    }
    fn height(&self) -> usize {
        ROWS
    }
    fn cell(&self, col: usize, row: usize) -> Tile {
        let ch = self.0.map[row][col];
        if solid(ch, self.1) {
            Tile::Solid
        } else if ch == b'=' {
            Tile::OneWay
        } else {
            Tile::Empty
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum SState {
    Fly,
    Spin,
    Wobble,
    Fallen,
    Home,
    Gone,
}

pub(crate) struct Spin {
    pub(crate) id: u32,
    pub(crate) sov: bool,
    pub(crate) area: usize,
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    pub(crate) state: SState,
    pub(crate) t: f32,
    pub(crate) spin: f32,
    pub(crate) letter: usize,
    hx: f32,
    hy: f32,
    dead: bool,
}

pub(crate) struct Sov {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) found: bool,
    trail: VecDeque<(f32, f32)>,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    pub(crate) bob: f32,
    pub(crate) face: f32,
    pub(crate) out: Option<u32>,
    pub(crate) area: usize,
    hint: f32,
}

pub(crate) struct Talker {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) say: String,
    pub(crate) say_t: f32,
}

pub(crate) struct Rashbi {
    pub(crate) x: f32,
    pub(crate) t: f32,
    seen: bool,
    line: i32,
    /// The son speaking (else his father).
    pub(crate) son: bool,
    pub(crate) say: String,
    pub(crate) say_t: f32,
}

/// The letters: Hebrew, the swing of the fallen time, what the Yavanim shout.
pub(crate) const LETTERS: [(&str, f32, [&str; 2]); 4] = [("nun", -1.5, ["Nun! Nothing!", "Nun... boo."]), ("gimel", 2.5, ["GIMEL!!", "Gimel! All of it!"]), ("hei", 0.0, ["Hei! Half!", "Hei, hei!"]), ("shin", 0.0, ["Shin! Put one in!", "Shin... pay up!"])];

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
    Band(usize),
}

pub(crate) const HILLS: usize = 0;
pub(crate) const RASHBI: usize = 5;

pub struct DreidelLevel {
    pub(crate) areas: Vec<Area>,
    pub(crate) a: usize,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) caught: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) gold: bool,
    shout: bool,
    pub(crate) scrolls: u32,
    pub(crate) little: u32,
    pub(crate) open: bool,
    pub(crate) wrong: u32,
    pub(crate) p: Latke,
    c_held: bool,
    d_held: bool,
    cool: f32,
    door_cool: f32,
    pub(crate) s: Sov,
    pub(crate) yehuda: Talker,
    pub(crate) rashbi: Rashbi,
    pub(crate) spins: Vec<Spin>,
    next_id: u32,
    pub(crate) check: (usize, f32, f32),
    pub(crate) cam: f32,
    pub(crate) flash: f32,
    pub(crate) fade: f32,
    pub(crate) splash: f32,
    pub(crate) parts: Vec<Part>,
    pub(crate) win_t: f32,
    heat: u32,
    band: usize,
    /// The JS's seeded rand (Park-Miller, seed 7): the letters and the chatter.
    pm: u64,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    pub(crate) why: String,
    /// Latke x, y, the camera, Sov's x, y, and the area, before the last step.
    pub(crate) prev: [f32; 6],
}

fn area(name: &'static str, cols: usize, kind: Kind) -> Area {
    Area { name, cols, kind, map: vec![vec![b' '; cols]; ROWS], drops: vec![], lamps: vec![], scrolls: vec![], dreidels: vec![], doors: vec![], torches: vec![], gold: None, outcrops: vec![], yavanim: vec![] }
}

impl Area {
    fn set(&mut self, x: i32, y: i32, ch: u8) {
        if x >= 0 && (x as usize) < self.cols && y >= 0 && (y as usize) < ROWS {
            self.map[y as usize][x as usize] = ch;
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
    fn drop_(&mut self, x: i32, y: i32) {
        self.drops.push(Thing { x: x as f32 * T + 8.0, y: y as f32 * T + 8.0, got: false });
    }
    fn lamp(&mut self, x: i32, row: i32) {
        self.lamps.push(Lamp { x: x as f32 * T + 8.0, y: row as f32 * T, flare: -9.0 });
    }
    fn scroll(&mut self, x: i32, row: i32) {
        self.scrolls.push(Thing { x: x as f32 * T + 8.0, y: row as f32 * T, got: false });
    }
    fn little(&mut self, x: i32, row: i32) {
        self.dreidels.push(Thing { x: x as f32 * T + 8.0, y: row as f32 * T, got: false });
    }
    fn torch(&mut self, x: i32, y: i32) {
        self.torches.push((x as f32 * T + 8.0, y as f32 * T + 4.0));
    }
    fn yavan(&mut self, x: i32, x0: i32, x1: i32, row: i32, guard: bool, bob: f32) {
        let px = x as f32 * T + 8.0;
        self.yavanim.push(Yavan { x: px, y: row as f32 * T, x0: x0 as f32 * T + 8.0, x1: x1 as f32 * T + 8.0, dir: -1.0, state: YState::Walk, t: 0.0, vy: 0.0, home: px, bob, said: false, guard, spin: None, slot: 0.0, say: String::new(), say_t: 0.0, fell: false });
    }
    fn door(&mut self, x: i32, row: i32, to: usize, to_id: &'static str, id: &'static str, bonfire: bool) {
        let (px, py) = (x as f32 * T + 8.0, row as f32 * T);
        self.doors.push(Door { x: px, y: py, to, to_id, id });
        if self.kind == Kind::Over {
            self.outcrops.push((px, py, bonfire));
        }
    }
}

fn cave(name: &'static str, cols: usize) -> Area {
    let mut a = area(name, cols, Kind::Cave);
    let c = cols as i32 - 1;
    a.bx(0, c, 0, 1, b'#');
    a.ground(0, c, 12);
    a.bx(0, 0, 0, 11, b'#');
    a.bx(c, c, 0, 11, b'#');
    a
}

impl DreidelLevel {
    pub fn new() -> Self {
        let mut rng = Rng(0xd2e1_de10);
        let mut bob = || rng.f() * 6.0;
        // the overworld (areas: 0 hills, 1-4 caves, 5 the wrong cave)
        let mut h = area("hills", 146, Kind::Over);
        h.ground(0, 27, 12);
        h.bx(0, 0, 0, 11, b'#');
        h.lamp(2, 12);
        h.little(10, 12);
        h.drop_(5, 11);
        h.drop_(12, 11);
        h.yavan(17, 13, 20, 12, false, bob());
        for x in [14, 16, 18, 20] {
            h.drop_(x, 9);
        }
        h.door(25, 12, 1, "in", "c1", false);
        h.yavan(23, 22, 23, 12, true, bob());
        h.ground(28, 31, 11);
        for x in [32, 33, 34] {
            h.drop_(x, 9);
        }
        h.ground(35, 45, 10);
        h.lamp(36, 10);
        h.door(41, 10, RASHBI, "in", "rashbi", true);
        h.ground(46, 47, 8);
        h.ground(48, 50, 7);
        h.little(47, 8);
        h.door(49, 7, 2, "in", "c2", false);
        h.ground(51, 52, 5);
        h.ground(53, 58, 3);
        h.ground(62, 68, 3);
        h.ground(69, 70, 5);
        h.yavan(56, 53, 58, 3, false, bob());
        h.scroll(63, 3);
        for x in [54, 56, 60, 66] {
            h.drop_(x, 1);
        }
        h.bx(54, 56, 4, 4, b' ');
        h.set(53, 4, b'f');
        h.gold = Some(Thing { x: 55.0 * T + 8.0, y: 5.0 * T, got: false });
        h.ground(71, 80, 7);
        h.door(72, 7, 2, "out", "c2b", false);
        h.lamp(76, 7);
        for x in [74, 78] {
            h.drop_(x, 5);
        }
        h.ground(84, 99, 8);
        h.yavan(85, 84, 86, 8, true, bob());
        h.yavan(87, 86, 88, 8, true, bob());
        h.yavan(89, 88, 90, 8, true, bob());
        h.door(93, 8, 3, "in", "c3", false);
        for x in [82, 87, 89, 96] {
            h.drop_(x, 6);
        }
        h.ground(100, 113, 9);
        h.lamp(101, 9);
        h.little(100, 9);
        h.bx(104, 107, 7, 7, b'=');
        h.scroll(106, 7);
        h.yavan(109, 103, 112, 9, false, bob());
        h.door(113, 9, 4, "in", "c4", false);
        h.ground(114, 118, 8);
        h.scroll(120, 6);
        h.ground(122, 128, 7);
        h.ground(129, 145, 6);
        h.lamp(130, 6);
        h.bx(140, 145, 0, 5, b'#');
        h.bx(140, 140, 2, 5, b'D');
        for x in [116, 124, 127, 133] {
            h.drop_(x, if x < 125 { 5 } else { 4 });
        }
        // the caves (floor row 12, rock above)
        let mut c1 = cave("c1", 24);
        c1.door(2, 12, HILLS, "c1", "in", false);
        c1.torch(4, 8);
        c1.torch(17, 8);
        c1.scroll(8, 12);
        c1.bx(11, 13, 10, 11, b'#');
        c1.scroll(12, 10);
        c1.little(17, 12);
        for x in [5, 10, 15, 19] {
            c1.drop_(x, if x == 10 { 8 } else { 10 });
        }
        let mut c2 = cave("c2", 40);
        c2.door(2, 12, HILLS, "c2", "in", false);
        c2.door(37, 12, HILLS, "c2b", "out", false);
        c2.torch(6, 7);
        c2.torch(20, 6);
        c2.torch(33, 7);
        c2.scroll(7, 12);
        c2.little(9, 12);
        c2.yavan(14, 10, 18, 12, false, bob());
        c2.bx(18, 22, 10, 10, b'=');
        c2.scroll(20, 10);
        c2.yavan(28, 24, 31, 12, false, bob());
        c2.scroll(33, 12);
        for x in [11, 16, 24, 27, 30] {
            c2.drop_(x, 10);
        }
        let mut c3 = cave("c3", 26);
        c3.door(2, 12, HILLS, "c3", "in", false);
        c3.torch(6, 7);
        c3.torch(19, 7);
        c3.scroll(9, 12);
        c3.yavan(16, 12, 19, 12, false, bob());
        c3.scroll(17, 12);
        c3.bx(21, 23, 11, 11, b'#');
        c3.scroll(22, 11);
        for x in [6, 12, 14, 20] {
            c3.drop_(x, 10);
        }
        let mut c4 = cave("c4", 26);
        c4.door(2, 12, HILLS, "c4", "in", false);
        c4.torch(8, 7);
        c4.torch(20, 7);
        c4.little(5, 12);
        c4.yavan(11, 9, 13, 12, false, bob());
        c4.yavan(15, 13, 18, 12, false, bob());
        c4.scroll(20, 12);
        c4.scroll(23, 12);
        for x in [8, 12, 16, 21] {
            c4.drop_(x, 10);
        }
        let mut rb = cave("rashbi", 24);
        rb.door(2, 12, HILLS, "rashbi", "in", false);
        let p = Latke::new(3.0 * T + 8.0, 12.0 * T);
        let (px, py) = (p.x, p.y);
        DreidelLevel {
            areas: vec![h, c1, c2, c3, c4, rb],
            a: HILLS,
            state: State::Title,
            t: 0.0,
            deaths: 0,
            caught: 0,
            drops_got: 0,
            timer: 0.0,
            gold: false,
            shout: false,
            scrolls: 0,
            little: 0,
            open: false,
            wrong: 0,
            p,
            c_held: false,
            d_held: false,
            cool: 0.0,
            door_cool: 0.0,
            s: Sov { x: 7.0 * T + 8.0, y: 12.0 * T, found: false, trail: VecDeque::new(), say: String::new(), say_t: 0.0, bob: 0.0, face: -1.0, out: None, area: HILLS, hint: 0.0 },
            yehuda: Talker { x: 136.0 * T + 8.0, y: 6.0 * T, say: String::new(), say_t: 0.0 },
            rashbi: Rashbi { x: 15.0 * T, t: 0.0, seen: false, line: -1, son: false, say: String::new(), say_t: 0.0 },
            spins: Vec::new(),
            next_id: 1,
            check: (HILLS, px, py),
            cam: 0.0,
            flash: 0.0,
            fade: 0.0,
            splash: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            heat: 0,
            band: 0,
            pm: 7,
            rng,
            feel: Feel::default(),
            cmds: Vec::new(),
            why: String::new(),
            prev: [px, py, 0.0, 7.0 * T + 8.0, 12.0 * T, 0.0],
        }
    }

    pub(crate) fn area(&self) -> &Area {
        &self.areas[self.a]
    }

    fn rand(&mut self) -> f32 {
        self.pm = (self.pm * 16807) % 2147483647;
        self.pm as f32 / 2147483647.0
    }

    fn say(&mut self, m: &str, s: f32) {
        self.s.say = m.to_string();
        self.s.say_t = s;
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

    fn go_to(&mut self, to: usize, x: f32, y: f32) {
        // the area you leave stops while you're away: its Yavanim drop the show and their chatter
        for y in &mut self.areas[self.a].yavanim {
            if matches!(y.state, YState::Watch | YState::React) {
                y.state = YState::Return;
                y.spin = None;
            }
            y.say_t = 0.0;
        }
        self.a = to;
        self.p.put(x, y);
        self.s.trail.clear();
        self.s.area = to;
        if self.s.found && self.s.out.is_none() {
            self.s.x = x - 14.0;
            self.s.y = y;
        }
        let cols = self.areas[to].cols as f32;
        self.cam = (x - W as f32 / 2.0).clamp(0.0, cols * T - W as f32);
        let want = if to == RASHBI { 1 } else { 0 };
        if want != self.band {
            self.band = want;
            self.cmds.push(Cmd::Band(want));
        }
    }

    fn die(&mut self, why: &str, events: &mut Vec<LevelEvent>) {
        self.deaths += 1;
        if why == "caught" {
            self.caught += 1;
        }
        self.why = format!("{why} at {} {:.1},{:.1}", self.areas[self.a].name, self.p.x / T, self.p.y / T);
        if why != "restart" {
            events.push(LevelEvent::Died);
        }
        let (x, y) = (self.p.x, self.p.y - 6.0);
        self.burst(x, y, 18, 120.0, 160.0, 0.0, 0.8, &["#d9a441", "#c8a060"]);
        let a = self.a;
        self.spins.retain(|s| s.area != a || !s.sov);
        self.s.out = None;
        let (ca, cx, cy) = self.check;
        self.go_to(ca, cx, cy);
        self.flash = 0.3;
        if why == "caught" {
            let m = ["Caught! Back to the torch.", "Next time, spin me!", "Oy. Again!"][self.caught as usize % 3];
            self.say(m, 1.8);
        } else if why != "restart" {
            let m = ["Whoa! Mind the drop!", "Down the ravine!", "Again!"][self.deaths as usize % 3];
            self.say(m, 1.8);
        }
    }

    pub(crate) fn at_door(&self) -> Option<usize> {
        if !self.p.ground {
            return None;
        }
        self.area().doors.iter().position(|d| (d.x - self.p.x).abs() < 10.0 && (d.y - self.p.y).abs() < 3.0)
    }

    fn use_door(&mut self, i: usize) {
        let (to, to_id) = {
            let d = &self.area().doors[i];
            (d.to, d.to_id)
        };
        let (tx, ty) = {
            let t = self.areas[to].doors.iter().find(|e| e.id == to_id).expect("the other side");
            (t.x, t.y)
        };
        self.fade = 0.3;
        self.door_cool = 0.35;
        self.go_to(to, tx, ty);
        self.check = (to, tx, ty);
        if to == RASHBI && !self.rashbi.seen {
            self.rashbi.seen = true;
            self.rashbi.t = 0.0;
            self.rashbi.line = -1;
            self.wrong += 1;
        } else if to == RASHBI {
            self.rashbi.t = 0.0;
            self.rashbi.line = 3;
        }
        if self.areas[to].kind == Kind::Cave && to != RASHBI && self.areas[to].scrolls.iter().any(|s| !s.got) && self.s.found && self.s.say_t < 0.0 {
            let m = ["Scrolls in here! Look!", "Shh... Yavanim.", "I smell parchment!"][(self.t.floor() as usize) % 3];
            self.say(m, 1.6);
        }
    }

    fn throw_dreidel(&mut self) {
        let sov = if self.s.found && self.s.out.is_none() {
            true
        } else if self.little > 0 {
            self.little -= 1;
            false
        } else {
            if self.s.found {
                self.say("Wait, I'm spinning!", 1.0);
            }
            return;
        };
        self.cool = 0.3;
        let id = self.next_id;
        self.next_id += 1;
        let p = &self.p;
        self.spins.push(Spin { id, sov, area: self.a, x: p.x + p.face * 8.0, y: p.y - 8.0, vx: p.face * 150.0 + p.vx * 0.3, vy: -250.0, state: SState::Fly, t: 0.0, spin: 0.0, letter: 0, hx: 0.0, hy: 0.0, dead: false });
        if sov {
            self.s.out = Some(id);
        }
    }

    fn update_spins(&mut self, dt: f32) {
        let rows = ROWS as f32 * T;
        for i in 0..self.spins.len() {
            let s = &mut self.spins[i];
            s.spin += dt * match s.state {
                SState::Spin => 30.0,
                SState::Wobble => 30.0 * s.t.max(0.0),
                _ => 12.0,
            };
            if s.area != self.a {
                s.dead = true;
                if s.sov {
                    self.s.out = None;
                }
                continue;
            }
            match s.state {
                SState::Fly => {
                    s.vy += 900.0 * dt;
                    s.x += s.vx * dt;
                    s.y += s.vy * dt;
                    let (x, y, vx) = (s.x, s.y, s.vx);
                    if solid(self.areas[self.a].at(x + vx.signum() * if vx == 0.0 { 0.0 } else { 5.0 }, y - 4.0), self.open) {
                        self.spins[i].vx = -vx * 0.3;
                    }
                    let ch = self.areas[self.a].at(x, y + 1.0);
                    let s = &mut self.spins[i];
                    if s.vy > 0.0 && (solid(ch, self.open) || ch == b'=' && (s.y + 1.0) % T < 8.0) {
                        s.y = ((s.y + 1.0) / T).floor() * T;
                        s.state = SState::Spin;
                        s.t = if s.sov { 5.0 } else { 4.0 };
                        self.cmds.push(Cmd::Hit);
                    }
                    let s = &mut self.spins[i];
                    if s.y > rows + 10.0 {
                        s.dead = true;
                        if s.sov {
                            self.s.out = None;
                            self.s.x = self.p.x;
                            self.s.y = self.p.y - 20.0;
                            self.say("Whoa! Nearly lost me!", 1.4);
                        }
                    }
                }
                SState::Spin => {
                    s.t -= dt;
                    if s.t <= 0.0 {
                        s.state = SState::Wobble;
                        s.t = 0.7;
                    }
                }
                SState::Wobble => {
                    s.t -= dt;
                    if s.t <= 0.0 {
                        let li = (self.rand() * 4.0).floor() as usize;
                        let s = &mut self.spins[i];
                        s.letter = li;
                        s.state = SState::Fallen;
                        s.t = 1.2 + LETTERS[li].1.max(0.0);
                        let (id, st) = (s.id, s.t);
                        self.cmds.push(Cmd::Hit);
                        let fans: Vec<usize> = (0..self.areas[self.a].yavanim.len()).filter(|&k| {
                            let y = &self.areas[self.a].yavanim[k];
                            y.state == YState::Watch && y.spin == Some(id)
                        }).collect();
                        for (n, &k) in fans.iter().enumerate() {
                            let cheer = if n == 0 { Some(LETTERS[li].2[(self.rand() * 2.0).floor() as usize]) } else { None };
                            let y = &mut self.areas[self.a].yavanim[k];
                            y.state = YState::React;
                            y.t = st + n as f32 * 0.15;
                            if let Some(m) = cheer {
                                y.say = m.to_string();
                                y.say_t = 1.4;
                            }
                        }
                    }
                }
                SState::Fallen => {
                    s.t -= dt;
                    if s.t <= -0.2 {
                        if s.sov {
                            s.state = SState::Home;
                            s.t = 0.0;
                            s.hx = s.x;
                            s.hy = s.y;
                        } else {
                            s.state = SState::Gone;
                            s.t = 0.0;
                        }
                    }
                }
                SState::Home => {
                    s.t += dt * 1.6;
                    let k = s.t.min(1.0);
                    s.x = s.hx + (self.p.x - self.s.face * 14.0 - s.hx) * k;
                    s.y = s.hy + (self.p.y - s.hy) * k - (k * std::f32::consts::PI).sin() * 30.0;
                    if k >= 1.0 {
                        s.dead = true;
                        self.s.out = None;
                        self.s.x = s.x;
                        self.s.y = self.p.y;
                        self.s.trail.clear();
                    }
                }
                SState::Gone => {
                    s.t += dt;
                    if s.t > 0.6 {
                        s.dead = true;
                    }
                }
            }
        }
        self.spins.retain(|s| !s.dead);
    }

    fn update_sov(&mut self, dt: f32) {
        self.s.bob += dt;
        self.s.say_t -= dt;
        if self.s.hint > 0.0 {
            self.s.hint -= dt;
            if self.s.hint <= 0.0 && !self.spins.iter().any(|s| s.sov) && self.next_id == 1 {
                self.say("Throw me (Space)! Yavanim LOVE a spin!", 2.8);
            }
        }
        if !self.s.found {
            if self.a == HILLS && (self.p.x - self.s.x).abs() < 30.0 && self.state == State::Play {
                self.s.found = true;
                self.say("Sov sov sov! I'm Sov!", 2.0);
                self.s.hint = 2.1;
                self.cmds.push(Cmd::Hit);
            }
            return;
        }
        if self.s.out.is_some() {
            return;
        }
        self.s.trail.push_back((self.p.x, self.p.y));
        if self.s.trail.len() > 600 {
            self.s.trail.pop_front();
        }
        let lag = 28;
        let n = self.s.trail.len();
        let tgt = if n > lag { self.s.trail[n - lag] } else { self.s.trail[0] };
        let k = (dt * 6.0).min(1.0);
        let nx = self.s.x + (tgt.0 - self.p.face * 14.0 - self.s.x) * k;
        if (nx - self.s.x).abs() > 0.2 {
            self.s.face = (nx - self.s.x).signum();
        }
        self.s.x = nx;
        self.s.y += (tgt.1 - self.s.y) * k;
    }

    fn update_yavanim(&mut self, dt: f32, events: &mut Vec<LevelEvent>) {
        let rows = ROWS as f32 * T;
        let a = self.a;
        for i in 0..self.areas[a].yavanim.len() {
            {
                let y = &mut self.areas[a].yavanim[i];
                y.bob += dt;
                y.say_t -= dt;
                if y.state == YState::Gone {
                    continue;
                }
            }
            let ground_y = |l: &Self, y: &Yavan| {
                let ch = l.areas[a].at(y.x, y.y + 1.0);
                solid(ch, l.open) || ch == b'='
            };
            if !ground_y(self, &self.areas[a].yavanim[i]) {
                let y = &mut self.areas[a].yavanim[i];
                y.vy = (y.vy + 900.0 * dt).min(420.0);
                y.y += y.vy * dt;
                if ground_y(self, &self.areas[a].yavanim[i]) && self.areas[a].yavanim[i].y < rows {
                    let y = &mut self.areas[a].yavanim[i];
                    y.y = (y.y / T).floor() * T;
                    y.vy = 0.0;
                }
            }
            let y = &mut self.areas[a].yavanim[i];
            if y.y > rows + 30.0 {
                y.state = YState::Gone;
                continue;
            }
            if y.y > rows - 20.0 && !y.fell {
                y.fell = true;
                y.say = "Gimeeeeel...!".into();
                y.say_t = 1.6;
                self.cmds.push(Cmd::Hit);
            }
            // a dreidel spinning nearby: he has to watch (and bet)
            if !matches!(y.state, YState::Watch | YState::React) {
                let (yx, yy) = (y.x, y.y);
                if let Some(k) = self.spins.iter().position(|s| s.area == a && matches!(s.state, SState::Spin | SState::Wobble) && (s.x - yx).abs() < 9.0 * T && (s.y - yy).abs() < 3.5 * T) {
                    let id = self.spins[k].id;
                    self.areas[a].yavanim[i].spin = Some(id);
                    let n = self.areas[a].yavanim.iter().filter(|o| o.spin == Some(id)).count() as f32;
                    let y = &mut self.areas[a].yavanim[i];
                    y.state = YState::Watch;
                    y.slot = if n as i32 % 2 == 1 { 1.0 } else { -1.0 } * (12.0 + (n / 2.0).floor() * 10.0);
                    y.say = ["Ooh, a dreidel!", "Wait wait wait!", "I bet gimel!", "Spin, spin!"][(i + k) % 4].into();
                    y.say_t = 1.3;
                }
            }
            let y = &self.areas[a].yavanim[i];
            if y.state == YState::Watch {
                let sp = y.spin.and_then(|id| self.spins.iter().find(|s| s.id == id));
                let (sx, sstate, st) = sp.map_or((y.x, SState::Gone, 0.0), |s| (s.x, s.state, s.t));
                let gone = sp.is_none() || matches!(sstate, SState::Home | SState::Gone) || sstate == SState::Fallen && st < 0.0;
                let gx = sx + y.slot;
                let chat = y.say_t < -0.8;
                if (gx - y.x).abs() > 2.0 {
                    let y = &mut self.areas[a].yavanim[i];
                    y.dir = (gx - y.x).signum();
                    y.x += y.dir * 60.0 * dt;
                } else {
                    let d = (sx - y.x).signum();
                    self.areas[a].yavanim[i].dir = if sx == self.areas[a].yavanim[i].x { 1.0 } else { d };
                    if chat && self.rand() < dt * 0.8 {
                        let m = ["Gimel! Gimel!", "Come on, hei!", "Not nun...", "Spin!"][(self.rand() * 4.0).floor() as usize];
                        let y = &mut self.areas[a].yavanim[i];
                        y.say = m.into();
                        y.say_t = 1.0;
                    }
                }
                if gone {
                    let y = &mut self.areas[a].yavanim[i];
                    y.state = YState::React;
                    y.t = 0.5;
                }
                continue;
            }
            let y = &mut self.areas[a].yavanim[i];
            if y.state == YState::React {
                y.t -= dt;
                if y.t <= 0.0 {
                    y.state = YState::Return;
                    y.spin = None;
                }
                continue;
            }
            let (px, py) = (self.p.x, self.p.y);
            let near = (px - y.x).abs() < 6.0 * T && (py - y.y).abs() < 2.5 * T && self.state == State::Play;
            if y.state == YState::Return {
                let goal = y.x.clamp(y.x0, y.x1);
                let home = if y.guard { y.home } else { goal };
                if (home - y.x).abs() > 2.0 {
                    y.dir = (home - y.x).signum();
                    y.x += y.dir * 34.0 * dt;
                } else {
                    y.state = YState::Walk;
                }
            } else {
                y.state = if near { YState::March } else { YState::Walk };
                if y.state == YState::March {
                    let d = (px - y.x).signum();
                    if px != y.x {
                        y.dir = d;
                    }
                    y.x += y.dir * 44.0 * dt;
                    if !y.said && self.state == State::Play {
                        y.said = true;
                        y.say = ["Halt!", "Where are the scrolls?", "Stop, latke!"][i % 3].into();
                        y.say_t = 1.2;
                    }
                } else if y.x0 == y.x1 || y.guard && y.x1 - y.x0 < 2.5 * T {
                    y.dir = -1.0;
                    y.x += (y.home - y.x).signum() * (y.home - y.x).abs().min(28.0 * dt);
                } else {
                    y.x += y.dir * 26.0 * dt;
                    if y.x <= y.x0 {
                        y.dir = 1.0;
                    }
                    if y.x >= y.x1 {
                        y.dir = -1.0;
                    }
                }
                y.x = y.x.clamp(y.x0, y.x1);
            }
            // he gets you: back to the torch
            let (x, b) = (y.x, y.y);
            if self.state == State::Play && self.p.overlaps(x - 7.0, x + 7.0, b - 22.0, b) {
                let y = &mut self.areas[a].yavanim[i];
                y.say = ["Got you!", "Back you go!", "Ha! A latke!"][self.caught as usize % 3].into();
                y.say_t = 1.4;
                self.cmds.push(Cmd::Hit);
                self.die("caught", events);
                return;
            }
        }
    }

    fn update_rashbi(&mut self, dt: f32) {
        if self.a != RASHBI {
            return;
        }
        const LINES: [(f32, char, &str); 4] = [(0.4, 'r', "Shalom aleichem, little latke!"), (2.6, 'e', "Abba... it's a LATKE."), (4.4, 'X', ""), (7.0, 's', "Wrong holiday too! Out, out!")];
        self.rashbi.t += dt;
        while self.rashbi.line + 1 < LINES.len() as i32 && self.rashbi.t >= LINES[(self.rashbi.line + 1) as usize].0 {
            self.rashbi.line += 1;
            let (_, who, text) = LINES[self.rashbi.line as usize];
            match who {
                'X' => {
                    self.splash = 2.4;
                    self.flash = 0.25;
                    self.cmds.push(Cmd::Hit);
                }
                's' => self.say(text, 2.2),
                _ => {
                    self.rashbi.son = who == 'e';
                    self.rashbi.say = text.into();
                    self.rashbi.say_t = 2.2;
                }
            }
        }
        self.rashbi.say_t -= dt;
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

    fn win(&mut self) {
        self.state = State::Won;
        self.win_t = 0.0;
        self.cmds.push(Cmd::Hit);
        self.cmds.push(Cmd::End);
        self.yehuda.say = "Chazak! The scrolls are safe!".into();
        self.yehuda.say_t = 5.0;
        self.say("Sov sov sov!", 3.0);
        self.burst(HIDEOUT * T, 3.0 * T, 30, 140.0, 120.0, 60.0, 1.2, &["#9ac0ff", "#ffd84a"]);
    }

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        self.timer += dt;
        let pad = cx.pad;
        self.p.control(pad, &self.feel, &cx.assists, dt);
        self.cool -= dt;
        self.door_cool -= dt;
        if pad.c && !self.c_held && self.cool <= 0.0 {
            self.throw_dreidel();
        }
        self.c_held = pad.c;
        self.p.step(&G(&self.areas[self.a], self.open), &self.feel, dt);
        if self.p.y > ROWS as f32 * T + 20.0 {
            return self.die("fell", &mut cx.events);
        }
        // doors: Down at a cave mouth
        if let Some(d) = self.at_door().filter(|_| pad.d && !self.d_held && self.door_cool <= 0.0) {
            self.d_held = true;
            return self.use_door(d);
        }
        self.d_held = pad.d;
        self.update_sov(dt);
        self.update_spins(dt);
        self.update_yavanim(dt, &mut cx.events);
        if self.state != State::Play {
            return;
        }
        self.update_rashbi(dt);
        // pickups
        let (px, py) = (self.p.x, self.p.y);
        let a = self.a;
        let mut got = Vec::new();
        for s in &mut self.areas[a].scrolls {
            if !s.got && (s.x - px).abs() < 11.0 && (s.y - 8.0 - (py - 6.0)).abs() < 13.0 {
                s.got = true;
                got.push((s.x, s.y - 8.0));
            }
        }
        for (x, y) in got {
            self.scrolls += 1;
            self.cmds.push(Cmd::Hit);
            self.pop(x, y, "#f6e6b0");
            self.pop(x, y, "#3a5ab0");
            if self.scrolls == NEED {
                self.say("TEN! To the Maccabees!", 2.6);
                if !self.shout {
                    self.shout = true;
                    self.cmds.push(Cmd::Shout);
                }
            } else if self.scrolls == 1 {
                self.say("A Torah scroll! Nine more!", 2.2);
            }
        }
        let mut got = Vec::new();
        for d in &mut self.areas[a].dreidels {
            if !d.got && (d.x - px).abs() < 11.0 && (d.y - 6.0 - (py - 6.0)).abs() < 12.0 {
                d.got = true;
                got.push((d.x, d.y - 6.0));
            }
        }
        for (x, y) in got {
            self.little += 1;
            self.pop(x, y, "#e05a4a");
            if self.little == 1 && self.s.say_t < 0.5 {
                self.say("A little dreidel! One more spin!", 2.0);
            }
        }
        let mut got = Vec::new();
        for d in &mut self.areas[a].drops {
            if !d.got && (d.x - px).abs() < 10.0 && (d.y - (py - 6.0)).abs() < 11.0 {
                d.got = true;
                got.push((d.x, d.y));
            }
        }
        for (x, y) in got {
            self.drops_got += 1;
            self.pop(x, y, "#ffd36b");
        }
        if let Some(g) = &mut self.areas[a].gold
            && !g.got
            && (g.x - px).abs() < 12.0
            && (g.y - 6.0 - (py - 6.0)).abs() < 12.0
        {
            g.got = true;
            let (gx, gy) = (g.x, g.y - 6.0);
            self.gold = true;
            self.cmds.push(Cmd::Hit);
            self.say("The GOLDEN dreidel!", 2.2);
            self.burst(gx, gy, 16, 120.0, 120.0, 0.0, 0.8, &["#fff6c0", "#ffd700"]);
        }
        let t = self.t;
        let mut lit = None;
        for l in &mut self.areas[a].lamps {
            if (l.x - px).abs() < 14.0 && (l.y - py).abs() < 24.0 && (self.check.1 != l.x || self.check.0 != a) {
                l.flare = t;
                lit = Some((a, l.x, l.y));
            }
        }
        if let Some(ch) = lit {
            self.check = ch;
            self.cmds.push(Cmd::Hit);
            cx.events.push(LevelEvent::Checkpoint);
        }
        // Yehuda and the hideout
        if a == HILLS {
            self.yehuda.say_t -= dt;
            if (px - self.yehuda.x).abs() < 5.0 * T {
                if self.scrolls >= NEED && !self.open {
                    self.open = true;
                    self.cmds.push(Cmd::Hit);
                    self.yehuda.say = "Ten scrolls! Quick, inside!".into();
                    self.yehuda.say_t = 3.0;
                    for y in 2..=5 {
                        self.burst(HIDEOUT * T + 8.0, y as f32 * T + 8.0, 6, 80.0, 80.0, 0.0, 0.7, &["#b0a080"]);
                    }
                } else if !self.open && self.yehuda.say_t < -1.5 {
                    self.yehuda.say = format!("Bring me ten scrolls! ({}/10)", self.scrolls);
                    self.yehuda.say_t = 2.4;
                }
            }
            if self.open && px > HIDEOUT * T - 2.0 && self.state == State::Play {
                self.win();
            }
        }
        let nh = self.scrolls.min(8);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        let cols = self.area().cols as f32;
        let target = self.p.x - W as f32 / 2.0 + self.p.face * 30.0;
        self.cam += (target - self.cam) * (dt * 5.0).min(1.0);
        self.cam = self.cam.clamp(0.0, cols * T - W as f32);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut Bands| b.cur().hit()),
                Cmd::Shout => music.send(|b: &mut Bands| b.a.shout()),
                Cmd::End => music.send(|b: &mut Bands| {
                    let _ = b.a.end();
                }),
                Cmd::Heat(h) => music.send(move |b: &mut Bands| b.a.set_heat(h)),
                Cmd::Band(k) => music.send(move |b: &mut Bands| b.active = k),
            }
        }
    }
}

impl Default for DreidelLevel {
    fn default() -> Self {
        Self::new()
    }
}

impl Level for DreidelLevel {
    fn bpm(&self) -> f64 {
        120.0
    }

    fn controls(&self) -> Controls {
        Controls::Five { mid: [Btn::C, Btn::D], x: Btn::C, enter: false }
    }

    fn start_music(&mut self, music: &mut Music) {
        let (heat, shout, active) = (self.heat, self.shout, self.band);
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut a = latka::dreidel::Band::new(rate, seed, false, 0).ok()?;
            let b = latka::dreidel::Band::new(rate, seed.wrapping_add(2), false, 1).ok()?;
            a.set_heat(heat);
            if shout {
                a.shout();
            }
            Some(Bands { a, b, active })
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
        self.s.found = true;
        match word {
            "rashbi" => {
                self.state = State::Play;
                let d = self.areas[HILLS].doors.iter().position(|d| d.id == "rashbi").unwrap_or(0);
                self.use_door(d);
            }
            "end" => {
                self.scrolls = 9;
                self.p.put(118.0 * T + 8.0, 8.0 * T);
                self.cam = 118.0 * T - W as f32 / 2.0;
            }
            "c2" => {
                self.state = State::Play;
                let d = self.areas[HILLS].doors.iter().position(|d| d.id == "c2").unwrap_or(0);
                self.use_door(d);
            }
            _ => {}
        }
    }

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        self.prev = [self.p.x, self.p.y, self.cam, self.s.x, self.s.y, self.a as f32];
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
                self.s.say_t -= dt;
                self.yehuda.say_t -= dt;
                self.flush(cx.music);
                return;
            }
            State::Play => {}
        }
        self.play(cx, dt);
        self.update_parts(dt);
        self.flash = (self.flash - dt).max(0.0);
        self.fade = (self.fade - dt).max(0.0);
        self.splash = (self.splash - dt).max(0.0);
        self.flush(cx.music);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_dreidel.js`, ROUTE t|h + w, g, p) on the port, on a fake clock at 176.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: DreidelLevel,
        t: f64,
        pad: Pad,
        frames: usize,
        seen: u32,
        log: Vec<String>,
    }

    struct Go {
        drop: bool,
        jump_at: Option<f32>,
        max: usize,
        air: bool,
    }

    const GO: Go = Go { drop: false, jump_at: None, max: 900, air: false };

    impl Bot {
        fn frame(&mut self) {
            for _ in 0..4 {
                let mut music = Music::default();
                let mut cx = Ctx { pad: self.pad, pressed: false, heard: Heard::fake(self.t, 176.0), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                self.l.update(&mut cx, 1.0 / 120.0);
            }
            self.t += 1.0 / 30.0;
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
            let s = format!("{:.1}s {m} | {} col {:.1} row {:.1} scrolls {} deaths {}", self.frames as f32 / 30.0, self.l.area().name, self.col(), self.l.p.y / 16.0, self.l.scrolls, self.l.deaths);
            self.log.push(s);
        }
        fn ch(&self, x: f32, y: f32) -> Option<u8> {
            let a = self.l.area();
            let (c, r) = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
            (c >= 0 && r >= 0 && (c as usize) < a.cols && (r as usize) < ROWS).then(|| a.map[r as usize][c as usize])
        }
        fn solid(&self, x: f32, y: f32) -> bool {
            self.ch(x, y).is_some_and(|ch| solid(ch, self.l.open))
        }
        fn floor_at(&self, x: f32, y: f32) -> bool {
            let mut yy = y;
            while yy < y + 40.0 {
                if matches!(self.ch(x, yy), Some(b'#' | b'=')) {
                    return true;
                }
                yy += 4.0;
            }
            false
        }
        fn go(&mut self, c: f32, o: Go) -> bool {
            let mut hop: i32 = -10;
            let area = self.l.a;
            for _ in 0..o.max {
                if self.l.a != area {
                    return false;
                }
                let dx = c * 16.0 + 8.0 - self.l.p.x;
                if dx.abs() < 4.0 && (self.l.p.ground || o.air) {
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
                if want && hop <= -3 {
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
        fn until(&mut self, cond: impl Fn(&DreidelLevel) -> bool, n: usize) {
            self.pad.l = false;
            self.pad.r = false;
            self.pad.j = false;
            for _ in 0..n {
                if cond(&self.l) {
                    break;
                }
                self.frame();
            }
        }
        fn face(&mut self, d: f32) {
            self.pad.l = d < 0.0;
            self.pad.r = d > 0.0;
            self.frame();
            self.pad.l = false;
            self.pad.r = false;
        }
        fn spin(&mut self, d: f32) {
            self.face(d);
            self.pad.c = true;
            self.frame();
            self.pad.c = false;
            self.frame();
            self.until(|l| l.spins.iter().all(|s| s.state != SState::Fly), 60);
            self.note("spun");
        }
        fn door(&mut self) {
            self.pad.l = false;
            self.pad.r = false;
            for _ in 0..20 {
                if self.l.at_door().is_some() {
                    break;
                }
                self.frame();
            }
            let a = self.l.a;
            self.pad.d = true;
            self.frame();
            self.pad.d = false;
            self.frame();
            if self.l.a == a {
                self.note("door failed");
            } else {
                let m = format!("-> {}", self.l.area().name);
                self.note(&m);
            }
            self.wait(4);
        }
        fn run(&mut self, r: &str) {
            self.wait(15);
            self.l.state = State::Play;
            self.wait(4);
            self.to(9.0);
            self.to(11.0);
            self.note("Sov + little");
            self.spin(1.0);
            self.to(25.0);
            self.door();
            // cave 1
            self.to(8.0);
            self.to(12.0);
            self.to(17.0);
            self.to(2.0);
            self.door();
            self.to(31.0);
            self.to(36.0);
            if r.contains('w') {
                self.to(41.0);
                self.door();
                self.wait(240);
                self.to(2.0);
                self.door();
            }
            self.to(49.0);
            if r.contains('t') {
                self.door();
                self.note("tunnel");
                self.to(5.0);
                self.spin(1.0);
                self.to(7.0);
                self.to(9.0);
                self.go(20.0, Go { jump_at: Some(18.6), ..GO });
                self.spin(1.0);
                self.go(33.0, Go { drop: true, ..GO });
                self.to(37.0);
                self.door();
            } else {
                if r.contains('g') {
                    self.to(52.0);
                    for _ in 0..40 {
                        self.pad.r = true;
                        self.pad.j = false;
                        self.frame();
                    }
                    self.to(51.0);
                    let m = format!("gold {}", self.l.gold);
                    self.note(&m);
                }
                self.to(52.0);
                self.note("high road");
                self.spin(1.0);
                self.to(51.0);
                self.go(58.0, Go { jump_at: Some(51.6), ..GO });
                // a run-up to the crevasse (Nat Han's physics lands a hair short of the JS's from a standstill)
                self.to(57.0);
                self.to(63.0);
                self.to(72.0);
            }
            self.to(76.0);
            if r.contains('p') {
                self.to(75.0);
                self.spin(1.0);
                self.until(|l| l.areas[HILLS].yavanim.iter().filter(|y| y.guard && y.x > 84.0 * T).all(|y| y.state == YState::Gone), 400);
                self.note("camp in the pit");
                self.to(93.0);
            } else {
                self.to(79.0);
                self.spin(1.0);
                self.to(93.0);
            }
            self.door();
            self.note("cave 3");
            self.to(5.0);
            self.spin(1.0);
            self.to(9.0);
            self.to(17.0);
            self.to(22.0);
            self.to(2.0);
            self.door();
            self.to(101.0);
            self.spin(1.0);
            self.go(106.0, Go { jump_at: Some(104.2), ..GO });
            self.go(113.0, Go { drop: true, ..GO });
            self.door();
            self.note("cave 4");
            self.to(4.0);
            self.spin(1.0);
            self.to(20.0);
            self.to(23.0);
            self.spin(-1.0);
            self.to(2.0);
            self.door();
            self.to(118.0);
            self.go(124.0, Go { jump_at: Some(118.3), ..GO });
            self.note("over the last ravine");
            self.to(136.0);
            self.go(142.0, Go { max: 300, ..GO });
            self.wait(60);
            let m = format!("end: {:?} timer {:.1} scrolls {} gold {} deaths {}", self.l.state, self.l.timer, self.l.scrolls, self.l.gold, self.l.deaths);
            self.note(&m);
        }
    }

    fn play(route: &str) -> DreidelLevel {
        let mut b = Bot { l: DreidelLevel::new(), t: 0.0, pad: Pad::default(), frames: 0, seen: 0, log: Vec::new() };
        b.run(route);
        let log = b.log.join("\n");
        eprintln!("{route}:\n{log}");
        assert_eq!(b.l.state, State::Won, "{route}: not won\n{log}");
        assert_eq!(b.l.deaths, 0, "{route}: deaths\n{log}");
        b.l
    }

    #[test]
    fn the_tunnel() {
        play("t");
    }

    #[test]
    fn the_high_road() {
        play("h");
    }

    #[test]
    fn the_tunnel_by_the_wrong_cave_and_the_pit() {
        let l = play("twp");
        assert_eq!(l.wrong, 1);
    }

    #[test]
    fn the_high_road_with_the_gold() {
        let l = play("hg");
        assert!(l.gold);
    }
}
