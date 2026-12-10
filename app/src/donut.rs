//! The Donut Descent, ported from `levels/donut.js`: ride the dumbwaiter to the top of the
//! bakery, then eat your way down six floors. Every donut makes the latke rounder: he runs slower
//! and jumps lower, but breaks floors (pastry patches with that many dots) and barges pastry walls;
//! sifters and updrafts only move him while he's lighter than their dots. At the bottom, the fryer:
//! jump, then jump again to toss the front donut of the chain into the oil and bounce on it.

use crate::audio::{Music, Tune};
use crate::canvas::{Rgba, W, c};
use crate::latke::{Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 40;
pub(crate) const ROOM: usize = 12;
pub(crate) const NROOMS: usize = 6;
pub(crate) const ROWS: usize = ROOM * (NROOMS + 1) + 2;
/// The donut level's screen is taller than the others.
pub(crate) const H: i32 = 320;
pub(crate) const OIL_Y: f32 = (ROWS - 3) as f32 * T;
pub(crate) const DOOR: (f32, f32) = (36.0 * T, (ROWS - 6) as f32 * T);
/// The dumbwaiter: from the fryer ledge up to the counter at the top, once.
pub(crate) const DUMB_X: f32 = 2.0 * T;
pub(crate) const DUMB_BOTTOM: f32 = (ROWS - 6) as f32 * T;
pub(crate) const DUMB_TOP: f32 = 12.0 * T;
const DUMB_DUR: f32 = 3.4;

/// A donut's look: glaze, topping, sprinkle (`None`: rainbow).
#[derive(Clone, Copy)]
pub(crate) struct Flavour {
    pub(crate) name: &'static str,
    pub(crate) glaze: &'static str,
    pub(crate) dot: Option<&'static str>,
}
pub(crate) const FLAVOURS: [Flavour; 7] = [
    Flavour { name: "jelly", glaze: "#f4e8f0", dot: Some("#ffffff") },
    Flavour { name: "chocolate", glaze: "#5a3420", dot: Some("#f2d6a8") },
    Flavour { name: "powdered sugar", glaze: "#ffffff", dot: Some("#e8d8f0") },
    Flavour { name: "caramel", glaze: "#d58a2e", dot: Some("#fff0c8") },
    Flavour { name: "sprinkles", glaze: "#ff9ac8", dot: None },
    Flavour { name: "pistachio", glaze: "#9cc76a", dot: Some("#e8ffd0") },
    Flavour { name: "golden", glaze: "#ffd700", dot: Some("#fff6c0") },
];
pub(crate) const PATCH_COLS: [&str; 6] = ["#fbe8f2", "#d8a86a", "#f2d36b", "#6b3a22", "#9fd08a", "#b8bcc8"];
const EAT_LINES: [&str; 6] = ["Mmm, jelly!", "Chocolate!", "Powdered sugar!", "Caramel!", "Sprinkles!", "Pistachio!"];
const CRUNCH: [&str; 6] = ["CRUNCH!", "CRACK!", "SPLAT!", "CRUMBLE!", "SQUISH!", "CLANG!"];

impl Tune for latka::donut::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::donut::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::donut::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub(crate) fn fy(k: usize) -> usize {
    ROOM * (k + 1)
}

pub(crate) fn pastry(ch: u8) -> Option<u32> {
    (b'1'..=b'6').contains(&ch).then(|| (ch - b'0') as u32)
}

pub(crate) fn solid(ch: u8) -> bool {
    ch == b'#' || ch == b'O' || ch == b'w' || pastry(ch).is_some()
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
        } else if ch == b'~' {
            Tile::Liquid
        } else {
            Tile::Empty
        }
    }
}

impl Map {
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        let (x, y) = ((px / T).floor() as i32, (py / T).floor() as i32);
        if x < 0 || x >= COLS as i32 || y < 0 || y >= ROWS as i32 {
            return b'#';
        }
        self.0[y as usize][x as usize]
    }
    pub(crate) fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= COLS as i32 || y < 0 || y >= ROWS as i32 {
            return 0;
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
    /// The solid tiles a box (feet at y) overlaps.
    fn blockers(&self, x: f32, y: f32, w: f32, h: f32) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for ty in ((y - h) / T).floor() as i32..=((y - 0.01) / T).floor() as i32 {
            for tx in ((x - w / 2.0) / T).floor() as i32..=((x + w / 2.0 - 0.01) / T).floor() as i32 {
                if solid(self.at(tx as f32 * T + 1.0, ty as f32 * T + 1.0)) {
                    out.push((tx, ty));
                }
            }
        }
        out
    }
    fn collides(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        !self.blockers(x, y, w, h).is_empty()
    }
}

#[derive(Clone)]
pub(crate) struct Drop {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
}
pub(crate) struct Donut {
    pub(crate) x: f32,
    pub(crate) y: f32,
    /// Its flavour (6: the golden one).
    pub(crate) k: usize,
    pub(crate) eaten: bool,
    pub(crate) thrown: bool,
}
pub(crate) struct Dreidel {
    pub(crate) x: f32,
    pub(crate) y: f32,
    l: f32,
    r: f32,
    vx: f32,
    pub(crate) alive: bool,
    pub(crate) sp: f32,
    vy: f32,
    home: (f32, f32, f32),
}
pub(crate) struct Fan {
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) y0: f32,
    pub(crate) y1: f32,
    pub(crate) dir: f32,
    pub(crate) thr: u32,
}
pub(crate) struct Lift {
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) thr: u32,
}
pub(crate) struct Blob {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vy: f32,
}
pub(crate) struct Drip {
    pub(crate) x: f32,
    pub(crate) y: f32,
    phase: i64,
    last: i64,
    pub(crate) live: Vec<Blob>,
    pub(crate) warn: bool,
}
pub(crate) struct Lamp {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) flare: f32,
}
/// A sufganiyah tossed into the fryer, flying (a < 1) then floating.
pub(crate) struct Float {
    /// Which donut.
    pub(crate) d: usize,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) fx: f32,
    pub(crate) fy: f32,
    pub(crate) a: f32,
    life: f32,
    pub(crate) sink: f32,
    pub(crate) sq: f32,
}
impl Float {
    pub(crate) fn life_left(&self) -> f32 {
        self.life
    }
}
pub(crate) struct Wafer {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) t: f32,
    gone: f32,
}
pub(crate) struct Crumbling {
    pub(crate) tiles: Vec<(i32, i32)>,
    t: f32,
    col: &'static str,
    done: bool,
}
#[derive(Clone)]
pub(crate) struct Spark {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    pub(crate) t: f32,
    pub(crate) c: Rgba,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum State {
    Title,
    Play,
    Won,
}

enum Cmd {
    Hit,
    Weight(u32),
    Shout,
    End,
}

pub struct DonutLevel {
    pub(crate) map: Map,
    pub(crate) drops: Vec<Drop>,
    pub(crate) donuts: Vec<Donut>,
    pub(crate) dreidels: Vec<Dreidel>,
    pub(crate) fans: Vec<Fan>,
    pub(crate) lifts: Vec<Lift>,
    pub(crate) drips: Vec<Drip>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) golden: Drop,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) msg: String,
    pub(crate) msg_t: f32,
    pub(crate) deaths: u32,
    pub(crate) got_golden: bool,
    room: i32,
    shout: bool,
    pub(crate) rode: bool,
    /// The dumbwaiter ride's time, while riding.
    pub(crate) ride: Option<f32>,
    pub(crate) p: Latke,
    pub(crate) squash: f32,
    bouncing: bool,
    trail: Vec<(f32, f32)>,
    pub(crate) cam_x: f32,
    pub(crate) cam_y: f32,
    pub(crate) parts: Vec<Spark>,
    pub(crate) crumbling: Vec<Crumbling>,
    pub(crate) shake: f32,
    pub(crate) flash: f32,
    pub(crate) win_t: f32,
    pub(crate) sploosh: f32,
    pub(crate) check: (f32, f32),
    pub(crate) floats: Vec<Float>,
    toss_hint: bool,
    pub(crate) wafers: Vec<Wafer>,
    /// Cushions squished (their left tile's index) and for how long yet.
    pub(crate) squish: Vec<(usize, f32)>,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    /// Latke x, y and the camera x, y before the last step.
    pub(crate) prev: [f32; 4],
}

impl DonutLevel {
    pub fn new() -> Self {
        let mut m = Map(vec![vec![b' '; COLS]; ROWS]);
        let (c1, r1) = (COLS as i32 - 1, ROWS as i32 - 1);
        m.bx(0, c1, 0, 0, b'#');
        m.bx(0, 0, 0, r1, b'#');
        m.bx(c1, c1, 0, r1, b'#');
        m.bx(0, c1, r1 - 1, r1, b'#');
        let mut drops = Vec::new();
        let mut donuts: Vec<Donut> = Vec::new();
        let mut dreidels = Vec::new();
        let mut fans = Vec::new();
        let mut lifts = Vec::new();
        let mut drips = Vec::new();
        let mut lamps = Vec::new();
        let fy = |k: usize| fy(k) as i32;
        macro_rules! drop_ { ($x:expr, $y:expr) => { drops.push(Drop { x: $x as f32 * T + 8.0, y: $y as f32 * T + 8.0, got: false }) }; }
        macro_rules! donut { ($k:expr, $x:expr, $y:expr) => { donuts.push(Donut { x: $x as f32 * T + 8.0, y: ($y + 1) as f32 * T - 7.0, k: $k, eaten: false, thrown: false }) }; }
        macro_rules! cushion { ($x:expr, $y:expr) => { m.bx($x, $x + 1, $y, $y, b'O') }; }
        macro_rules! dreidel { ($x:expr, $y:expr, $l:expr, $r:expr) => { dreidel!($x, $y, $l, $r, 26.0) }; ($x:expr, $y:expr, $l:expr, $r:expr, $vx:expr) => { { let (x, y) = ($x as f32 * T + 8.0, ($y + 1) as f32 * T); dreidels.push(Dreidel { x, y, l: $l as f32 * T, r: ($r + 1) as f32 * T, vx: $vx, alive: true, sp: 0.0, vy: 0.0, home: (x, y, $vx) }) } }; }
        macro_rules! bump { ($x:expr, $k:expr) => { m.set($x, fy($k) - 1, b'#') }; }
        macro_rules! arc { ($x0:expr, $x1:expr, $y:expr) => { for x in $x0..=$x1 { drop_!(x, $y - if x > $x0 && x < $x1 { 1 } else { 0 }); } }; }
        macro_rules! fan { ($x0:expr, $x1:expr, $y0:expr, $y1:expr, $dir:expr, $thr:expr) => { fans.push(Fan { x0: $x0 as f32 * T, x1: ($x1 + 1) as f32 * T, y0: $y0 as f32 * T, y1: ($y1 + 1) as f32 * T, dir: $dir, thr: $thr }) }; }
        macro_rules! lift { ($x0:expr, $x1:expr, $top:expr, $floor:expr, $thr:expr) => { lifts.push(Lift { x0: $x0 as f32 * T, x1: ($x1 + 1) as f32 * T, top: $top as f32 * T, bottom: $floor as f32 * T, thr: $thr }) }; }
        macro_rules! drip { ($x:expr, $y:expr, $ph:expr) => { drips.push(Drip { x: $x as f32 * T + 8.0, y: $y as f32 * T, phase: $ph, last: -1, live: Vec::new(), warn: false }) }; }
        macro_rules! lamp { ($x:expr, $y:expr) => { lamps.push(Lamp { x: $x as f32 * T + 8.0, y: ($y + 1) as f32 * T, flare: -9.0 }) }; }
        macro_rules! oil_pit { ($k:expr, $x0:expr, $x1:expr) => { m.bx($x0, $x1, fy($k), fy($k), b'~') }; }
        macro_rules! pastry { ($x:expr, $y0:expr, $y1:expr, $s:expr) => { m.bx($x, $x, $y0, $y1, b'0' + $s) }; }
        macro_rules! patch { ($k:expr, $x0:expr, $x1:expr) => { m.bx($x0, $x1, fy($k), fy($k), b'1' + $k as u8) }; }
        for k in 0..NROOMS {
            m.bx(1, c1 - 1, fy(k), fy(k), b'#');
        }
        // FLOOR 6, the counter
        let f = fy(0);
        m.bx(3, 10, 4, 4, b'#');
        m.bx(11, 11, 4, 8, b'#');
        m.bx(14, 14, 1, 8, b'#');
        lift!(12, 13, 1, f - 1, 1);
        let golden = Drop { x: 4.0 * T + 8.0, y: 4.0 * T - 7.0, got: false };
        for x in 6..=9 {
            drop_!(x, 3);
        }
        bump!(16, 0);
        bump!(24, 0);
        dreidel!(20, f - 1, 17, 23);
        arc!(17, 23, f - 4);
        cushion!(27, f - 1);
        for y in [f - 6, f - 7] {
            drop_!(27, y);
            drop_!(28, y);
        }
        m.bx(31, 33, f - 1, f - 1, b'#');
        donut!(0, 32, f - 2);
        patch!(0, 35, 37);
        // FLOOR 5, the sifter
        let f = fy(1);
        fan!(13, 21, f - 2, f - 1, 1.0, 2);
        m.bx(31, 31, f - 8, f - 3, b'#');
        m.bx(34, 34, f - 8, f - 3, b'#');
        lift!(32, 33, f - 11, f - 1, 2);
        m.bx(4, 31, f - 9, f - 9, b'#');
        for x in (6..=30).step_by(2) {
            drop_!(x, f - 10);
        }
        drip!(19, f - 11, 0);
        cushion!(27, f - 1);
        m.bx(22, 24, f - 2, f - 1, b'#');
        m.bx(16, 18, f - 2, f - 1, b'#');
        m.bx(10, 12, f - 2, f - 1, b'#');
        for x in [20, 17, 14, 11] {
            drop_!(x, f - 5);
        }
        patch!(1, 1, 6);
        donut!(1, 4, f - 1);
        // FLOOR 4, the fryer line
        let f = fy(2);
        oil_pit!(2, 9, 10);
        drop_!(10, f - 3);
        cushion!(13, f - 1);
        m.bx(17, 27, f - 5, f - 5, b'w');
        for x in 18..=26 {
            drop_!(x, f - 6);
        }
        oil_pit!(2, 17, 18);
        bump!(21, 2);
        dreidel!(24, f - 1, 22, 26);
        bump!(27, 2);
        lamp!(28, f - 1);
        cushion!(29, f - 1);
        m.bx(33, 36, f - 5, f - 5, b'=');
        donut!(2, 35, f - 6);
        patch!(2, 33, 38);
        // FLOOR 3, the proofing room
        let f = fy(3);
        pastry!(31, f - 3, f - 1, 3);
        fan!(22, 29, f - 3, f - 1, 1.0, 3);
        oil_pit!(3, 25, 26);
        pastry!(14, f - 3, f - 1, 2);
        dreidel!(18, f - 1, 15, 20);
        bump!(21, 3);
        arc!(15, 20, f - 4);
        lift!(11, 12, f - 11, f, 4);
        for y in (f - 8..=f - 4).step_by(2) {
            drop_!(11, y);
        }
        m.bx(3, 9, f - 8, f - 8, b'=');
        donut!(3, 5, f - 9);
        patch!(3, 1, 7);
        // FLOOR 2, the drip line
        let f = fy(4);
        drip!(9, f - 11, 0);
        drip!(12, f - 11, 1);
        oil_pit!(4, 15, 16);
        pastry!(19, f - 3, f - 1, 4);
        cushion!(21, f - 1);
        m.bx(25, 31, f - 7, f - 7, b'=');
        for x in (26..=30).step_by(2) {
            drop_!(x, f - 8);
        }
        drop_!(23, f - 9);
        drop_!(24, f - 9);
        dreidel!(25, f - 1, 23, 31);
        dreidel!(29, f - 1, 23, 31, -30.0);
        lamp!(32, f - 1);
        cushion!(34, f - 1);
        donut!(4, 35, f - 8);
        donuts[4].x -= 8.0;
        patch!(4, 36, 38);
        // FLOOR 1, the tray (the band shouts)
        let f = fy(5);
        pastry!(33, f - 3, f - 1, 5);
        fan!(26, 28, f - 3, f - 1, 1.0, 6);
        cushion!(29, f - 1);
        m.bx(22, 25, f - 4, f - 1, b'#');
        cushion!(22, f - 5);
        for x in [26, 21, 17] {
            drop_!(x, f - 8);
        }
        dreidel!(10, f - 1, 8, 16);
        dreidel!(14, f - 1, 8, 16, -30.0);
        bump!(7, 5);
        bump!(17, 5);
        cushion!(9, f - 1);
        m.bx(4, 7, f - 8, f - 8, b'=');
        donut!(5, 5, f - 9);
        patch!(5, 1, 6);
        // THE FRYER
        let f = ROWS as i32 - 3;
        m.bx(1, c1 - 1, f, f, b'~');
        m.bx(1, 7, f - 3, f, b'#');
        m.bx(18, 20, f - 2, f, b'#');
        m.bx(33, c1 - 1, f - 3, f, b'#');
        drip!(26, f - 10, 0);
        for x in [10, 13, 23, 26, 29] {
            drop_!(x, f - 6);
        }
        lamp!(19, f - 3);
        let start = (6.0 * T + 8.0, (ROWS - 6) as f32 * T);
        let cam = (COLS as f32 * T - W as f32, (ROWS - 6) as f32 * T - H as f32 * 0.45);
        DonutLevel {
            map: m,
            drops,
            donuts,
            dreidels,
            fans,
            lifts,
            drips,
            lamps,
            golden,
            state: State::Title,
            t: 0.0,
            drops_got: 0,
            timer: 0.0,
            msg: String::new(),
            msg_t: 0.0,
            deaths: 0,
            got_golden: false,
            room: -1,
            shout: false,
            rode: false,
            ride: None,
            p: Latke::new(start.0, start.1),
            squash: 0.0,
            bouncing: false,
            trail: vec![start],
            cam_x: cam.0,
            cam_y: cam.1,
            parts: Vec::new(),
            crumbling: Vec::new(),
            shake: 0.0,
            flash: 0.0,
            win_t: 0.0,
            sploosh: 0.0,
            check: start,
            floats: Vec::new(),
            toss_hint: false,
            wafers: Vec::new(),
            squish: Vec::new(),
            rng: Rng(0x51f15e3779b97f4a),
            feel: Feel::default(),
            cmds: Vec::new(),
            prev: [start.0, start.1, cam.0, cam.1],
        }
    }

    pub(crate) fn eaten(&self) -> u32 {
        self.donuts.iter().filter(|d| d.eaten && d.k < 6).count() as u32
    }
    pub(crate) fn size(&self) -> (f32, f32) {
        let e = self.eaten() as f32;
        (12.0 + 2.0 * e, 11.0 + e)
    }
    /// The donuts following you (eaten, not tossed), in the order eaten.
    pub(crate) fn chain(&self) -> Vec<usize> {
        (0..self.donuts.len()).filter(|&i| self.donuts[i].eaten && !self.donuts[i].thrown).collect()
    }
    fn room_of(y: f32) -> i32 {
        ((y - 1.0) / (ROOM as f32 * T)).floor() as i32
    }

    fn say(&mut self, m: &str, s: f32) {
        self.msg = m.to_string();
        self.msg_t = s;
    }
    fn r(&mut self) -> f32 {
        self.rng.f()
    }
    fn part(&mut self, x: f32, y: f32, vx: f32, vy: f32, t: f32, col: &str) {
        self.parts.push(Spark { x, y, vx, vy, t, c: c(col) });
    }
    fn burst(&mut self, x: f32, y: f32, n: usize, spread: f32, up: f32, base: f32, t: f32, cols: &[&str]) {
        for i in 0..n {
            let (a, b) = (self.r(), self.r());
            self.part(x, y, (a - 0.5) * spread, -base - b * up, t, cols[i % cols.len()]);
        }
    }

    /// Toss the front donut of the chain (flavours first, the golden one last) into the oil below.
    fn toss(&mut self) -> bool {
        let Some(i) = self.chain().into_iter().min_by_key(|&i| self.donuts[i].k) else { return false };
        self.donuts[i].thrown = true;
        self.p.vy = self.p.vy.min(-110.0);
        self.bouncing = true;
        let p = &self.p;
        let top = OIL_Y - 3.0;
        let drop = (top - p.y).max(0.0);
        let t_fall = (-p.vy + (p.vy * p.vy + 1800.0 * drop).sqrt()) / 900.0;
        let tx = (p.x + p.vx * t_fall).clamp(T, COLS as f32 * T - T);
        let d = &self.donuts[i];
        self.floats.push(Float { d: i, x: tx, y: OIL_Y + 2.0, fx: d.x, fy: d.y, a: 0.0, life: if d.k == 6 { f32::INFINITY } else { 4.2 }, sink: 0.0, sq: 0.0 });
        self.cmds.push(Cmd::Hit);
        true
    }

    fn die(&mut self, manual: bool, events: &mut Vec<LevelEvent>) {
        if !manual {
            self.deaths += 1;
            events.push(LevelEvent::Died);
        }
        self.flash = 0.3;
        self.shake = 0.25;
        let (x, y) = (self.p.x, self.p.y - 6.0);
        self.burst(x, y, 18, 140.0, 170.0, 0.0, 0.8, &["#ff9a3a", "#f2cf6e"]);
        self.p.put(self.check.0, self.check.1);
        self.bouncing = false;
        let n = self.trail.len();
        self.trail = vec![self.check; n.max(1)];
        for d in &mut self.dreidels {
            (d.x, d.y, d.vx) = d.home;
            d.alive = true;
            d.vy = 0.0;
        }
        for d in &mut self.donuts {
            d.thrown = false;
        }
        self.floats.clear();
        for d in &mut self.drips {
            d.live.clear();
        }
    }

    fn crumble(&mut self, tx: i32, ty: i32, delay: f32) {
        let ch = self.map.get(tx, ty);
        let Some(n) = pastry(ch) else { return };
        if self.crumbling.iter().any(|c| !c.done && c.tiles.contains(&(tx, ty))) {
            return;
        }
        let mut tiles = Vec::new();
        let mut seen = vec![(tx, ty)];
        let mut todo = vec![(tx, ty)];
        while let Some((x, y)) = todo.pop() {
            tiles.push((x, y));
            for (a, b) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if self.map.get(a, b) == ch && !seen.contains(&(a, b)) {
                    seen.push((a, b));
                    todo.push((a, b));
                }
            }
        }
        self.crumbling.push(Crumbling { tiles, t: delay, col: PATCH_COLS[n as usize - 1], done: false });
        self.shake = 0.3;
        self.cmds.push(Cmd::Hit);
        self.say(CRUNCH[n as usize - 1], 1.2);
    }

    fn update_parts(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 300.0 * dt;
            p.t -= dt;
        }
        self.parts.retain(|p| p.t > 0.0);
        for s in &mut self.squish {
            s.1 -= dt;
        }
        self.squish.retain(|s| s.1 > 0.0);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut latka::donut::Band| b.hit()),
                Cmd::Weight(w) => music.send(move |b: &mut latka::donut::Band| b.set_weight(w)),
                Cmd::Shout => music.send(|b: &mut latka::donut::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::donut::Band| b.end()),
            }
        }
    }

    fn camera(&mut self, dt: f32) {
        self.cam_x += (self.p.x - W as f32 / 2.0 - self.cam_x) * (dt * 6.0).min(1.0);
        self.cam_x = self.cam_x.clamp(0.0, COLS as f32 * T - W as f32);
        let mut target = self.p.y - H as f32 * 0.45;
        // a hot drip up ahead stays in sight: lift the camera to show its nozzle
        for d in &self.drips {
            let up = self.p.y - d.y;
            if (d.x - self.p.x).abs() < W as f32 * 0.6 && up > 0.0 && up < H as f32 - 40.0 {
                target = target.min(d.y - 24.0);
            }
        }
        self.cam_y += (target - self.cam_y) * (dt * 5.0).min(1.0);
        self.cam_y = self.cam_y.clamp(0.0, ROWS as f32 * T - H as f32);
    }

    fn riding(&mut self, ride_t: f32, dt: f32) {
        let ride_t = ride_t + dt;
        self.msg_t -= dt;
        self.timer += dt;
        let u = (ride_t / DUMB_DUR).min(1.0);
        let e = if u < 0.5 { 2.0 * u * u } else { 1.0 - 2.0 * (1.0 - u) * (1.0 - u) };
        let (x, y) = (DUMB_X + 8.0, DUMB_BOTTOM + (DUMB_TOP - DUMB_BOTTOM) * e);
        self.p.put(x, y);
        self.p.ground = true;
        self.trail.push((x, y));
        if self.trail.len() > 900 {
            self.trail.remove(0);
        }
        self.cam_x += (x - W as f32 / 2.0 - self.cam_x) * (dt * 6.0).min(1.0);
        self.cam_x = self.cam_x.clamp(0.0, COLS as f32 * T - W as f32);
        self.cam_y = (y - H as f32 * 0.45).clamp(0.0, ROWS as f32 * T - H as f32);
        self.ride = Some(ride_t);
        if u >= 1.0 {
            self.ride = None;
            self.rode = true;
            self.room = 0;
            self.p.put(2.5 * T + 8.0, y);
            self.p.ground = true;
            self.check = (self.p.x, self.p.y);
            self.cmds.push(Cmd::Hit);
            self.say("Ding! Eat a donut!", 2.2);
        }
        self.update_parts(dt);
    }

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        if !self.rode && self.p.ground && self.p.x < DUMB_X + 14.0 && Self::room_of(self.p.y) == 6 {
            self.ride = Some(0.0);
            self.cmds.push(Cmd::Hit);
        }
        self.timer += dt;
        self.msg_t -= dt;
        let e = self.eaten();
        let (w, h) = self.size();
        self.p.w = w;
        self.p.h = h;
        // squeezed (rounder now, or a wafer grew back): out the nearest way
        if self.map.collides(self.p.x, self.p.y, w, h) {
            for (ox, oy) in [(0.0, -4.0), (-4.0, 0.0), (4.0, 0.0), (-8.0, 0.0), (8.0, 0.0), (0.0, -T), (-12.0, 0.0), (12.0, 0.0)] {
                if !self.map.collides(self.p.x + ox, self.p.y + oy, w, h) {
                    let (vx, vy, g) = (self.p.vx, self.p.vy, self.p.ground);
                    self.p.put(self.p.x + ox, self.p.y + oy);
                    (self.p.vx, self.p.vy, self.p.ground) = (vx, vy, g);
                    break;
                }
            }
        }
        // a jump in the air over the fryer tosses a donut
        let pressed = cx.pad.j && !self.p.jump_held;
        let tossed = pressed && !self.p.ground && self.p.coyote <= 0.0 && Self::room_of(self.p.y) == 6 && self.toss();
        self.feel.run = 108.0 - 5.0 * e as f32;
        self.feel.jump = 300.0 - 22.0 * e as f32;
        self.p.no_cut = self.bouncing;
        self.p.control(cx.pad, &self.feel, &cx.assists, dt);
        if tossed {
            self.p.buffer = 0.0;
        }
        // the sifters blow you sideways while you're lighter than their dots
        for f in &self.fans {
            if e < f.thr && self.p.x > f.x0 && self.p.x < f.x1 && self.p.y > f.y0 && self.p.y - h < f.y1 {
                self.p.vx = (self.p.vx + f.dir * 1400.0 * dt).clamp(-160.0, 160.0);
            }
        }
        // the ovens' updrafts lift you while you're lighter than their dots
        let lifted = self.lifts.iter().any(|l| e < l.thr && self.p.x > l.x0 && self.p.x < l.x1 && self.p.y > l.top && self.p.y - h < l.bottom);
        if lifted {
            self.p.vy = (self.p.vy - 2400.0 * dt).max(-230.0);
            self.p.ground = false;
            self.bouncing = true;
        }
        if self.p.vy >= 0.0 {
            self.bouncing = false;
        }
        // barge through pastry walls you're heavy enough for
        let nx = self.p.x + self.p.vx * dt;
        let mut barged = None;
        if self.map.collides(nx, self.p.y, w, h) {
            let hit = self.map.blockers(nx, self.p.y, w, h);
            if self.p.vx.abs() > 30.0 && hit.iter().all(|&(x, y)| pastry(self.map.get(x, y)).is_some_and(|n| n <= e)) {
                for (x, y) in hit {
                    self.crumble(x, y, 0.04);
                }
                barged = Some(self.p.vx * 0.3);
                self.squash = 0.15;
            }
        }
        let falling = self.p.vy;
        self.p.step(&self.map, &self.feel, dt);
        if let Some(vx) = barged {
            self.p.vx = vx;
        }
        // (the JS lands every step it stands: gravity pulls it down a hair and the floor stops it)
        if self.p.ground {
            self.landed(falling, w, e);
        }
        // floating sufganiyot: bounce on them
        let t = self.t;
        for i in 0..self.floats.len() {
            let f = &mut self.floats[i];
            f.a = (f.a + dt / 0.2).min(1.0);
            if f.a < 1.0 {
                continue;
            }
            f.life -= dt;
            if f.life <= 0.0 {
                f.sink += dt;
            }
            f.sq = (f.sq - dt).max(0.0);
            let top = f.y - 5.0 + (t * 5.0 + f.x).sin() * 1.2 + f.sink * 14.0;
            let p = &self.p;
            if f.sink < 0.3 && p.vy > 0.0 && (p.x - f.x).abs() < w / 2.0 + 11.0 && p.y >= top && p.y - p.vy * dt <= top + 4.0 {
                let golden = self.donuts[f.d].k == 6;
                f.sq = 0.25;
                let fx = f.x;
                let fyy = f.y;
                let x = self.p.x;
                self.p.put(x, top);
                self.p.vy = if golden { -480.0 } else { -430.0 };
                self.p.ground = false;
                self.bouncing = true;
                self.squash = 0.18;
                self.cmds.push(Cmd::Hit);
                for _ in 0..6 {
                    let (a, b, cc) = (self.r(), self.r(), self.r());
                    self.part(fx + (a - 0.5) * 20.0, fyy, (b - 0.5) * 80.0, -cc * 90.0, 0.5, "#ffcf55");
                }
            }
        }
        self.floats.retain(|f| f.sink < 0.8);
        self.squash = (self.squash - dt).max(0.0);
        self.trail.push((self.p.x, self.p.y));
        if self.trail.len() > 900 {
            self.trail.remove(0);
        }
        // the kitchen door
        if self.p.x > DOOR.0 + 6.0 && Self::room_of(self.p.y) == 6 && self.p.y <= DOOR.1 + 1.0 {
            self.state = State::Won;
            self.win_t = 0.0;
            self.sploosh = 0.0;
            self.cmds.push(Cmd::Hit);
            self.cmds.push(Cmd::End);
            for i in 0..40 {
                let (a, b, cc) = (self.r(), self.r(), self.r());
                self.part(DOOR.0 + 13.0 + (a - 0.5) * 20.0, DOOR.1 - 20.0, (b - 0.5) * 160.0, -80.0 - cc * 160.0, 1.4, if i % 3 > 0 { "#ffffff" } else { "#ffe9a8" });
            }
            return;
        }
        if self.rode && Self::room_of(self.p.y) == 6 && self.p.ground && !self.toss_hint {
            self.toss_hint = true;
            self.say("Jump, then jump again!", 2.6);
        }
        // hot oil in the floors
        for ex in [self.p.x - w / 2.0 + 1.0, self.p.x, self.p.x + w / 2.0 - 1.0] {
            if self.map.at(ex, self.p.y - 2.0) == b'~' {
                return self.die(false, &mut cx.events);
            }
        }
        // wafers crack under you, and grow back once you're off them
        let mut k = 0;
        while k < self.wafers.len() {
            let wf = &mut self.wafers[k];
            if wf.t > 0.0 {
                wf.t -= dt;
                if wf.t <= 0.0 {
                    let (x, y) = (wf.x, wf.y);
                    wf.gone = 3.0;
                    self.map.set(x, y, b' ');
                    for _ in 0..4 {
                        let (a, b, cc) = (self.r(), self.r(), self.r());
                        self.part(x as f32 * T + a * T, y as f32 * T + 3.0, (b - 0.5) * 40.0, -cc * 40.0, 0.8, "#f3d9a0");
                    }
                }
            } else {
                wf.gone -= dt;
                if wf.gone <= 0.0 {
                    let (x, y) = (wf.x, wf.y);
                    let over = (self.p.x - (x as f32 * T + 8.0)).abs() < w / 2.0 + 8.0 && self.p.y > y as f32 * T && self.p.y - h < (y + 1) as f32 * T;
                    if !over {
                        self.map.set(x, y, b'w');
                        self.wafers.remove(k);
                        continue;
                    }
                }
            }
            k += 1;
        }
        // hot drips, every other bar on the ONE
        let hb = cx.heard.clone();
        let mut hit = false;
        let mut splashes = Vec::new();
        for d in &mut self.drips {
            if hb.bar != d.last {
                d.last = hb.bar;
                if hb.bar.rem_euclid(2) == d.phase {
                    d.live.push(Blob { x: d.x, y: d.y + 6.0, vy: 40.0 });
                }
            }
            d.warn = hb.bar.rem_euclid(2) != d.phase && hb.beat > hb.bpb - 1.2;
            let map = &self.map;
            let p = &self.p;
            d.live.retain_mut(|o| {
                o.vy += 600.0 * dt;
                o.y += o.vy * dt;
                let ch = map.at(o.x, o.y + 3.0);
                if solid(ch) || ch == b'=' || ch == b'~' {
                    splashes.push((o.x, o.y));
                    return false;
                }
                if (o.x - p.x).abs() < w / 2.0 + 2.0 && o.y > p.y - h - 3.0 && o.y < p.y + 2.0 {
                    hit = true;
                }
                true
            });
        }
        for (x, y) in splashes {
            self.burst(x, y, 5, 70.0, 70.0, 0.0, 0.4, &["#ffb53a"]);
        }
        if hit {
            return self.die(false, &mut cx.events);
        }
        // lamps are checkpoints
        for i in 0..self.lamps.len() {
            let (lx, ly) = (self.lamps[i].x, self.lamps[i].y);
            if (lx - self.p.x).abs() < 14.0 && (ly - self.p.y).abs() < 20.0 && self.check.0 != lx {
                self.check = (lx, ly);
                self.lamps[i].flare = self.t;
                self.cmds.push(Cmd::Hit);
                cx.events.push(LevelEvent::Checkpoint);
                self.burst(lx + 5.0, ly - 10.0, 10, 60.0, 70.0, 40.0, 0.6, &["#fff3c0", "#ffb53a"]);
            }
        }
        // the golden sufganiyah
        let g = self.golden.clone();
        if !g.got && (g.x - self.p.x).abs() < w / 2.0 + 7.0 && (g.y - (self.p.y - h / 2.0)).abs() < h / 2.0 + 8.0 {
            self.golden.got = true;
            self.got_golden = true;
            self.donuts.push(Donut { x: g.x, y: g.y, k: 6, eaten: true, thrown: false });
            self.cmds.push(Cmd::Hit);
            self.say("The golden sufganiyah!", 2.4);
            self.burst(g.x, g.y, 20, 120.0, 120.0, 0.0, 0.9, &["#fff6c0", "#ffd700"]);
        }
        // drops
        let mut got = Vec::new();
        for d in &mut self.drops {
            if !d.got && (d.x - self.p.x).abs() < w / 2.0 + 4.0 && (d.y - (self.p.y - h / 2.0)).abs() < h / 2.0 + 5.0 {
                d.got = true;
                got.push((d.x, d.y));
            }
        }
        for (x, y) in got {
            self.drops_got += 1;
            self.part(x, y, 0.0, -40.0, 0.3, "#ffd36b");
        }
        // donuts
        for i in 0..self.donuts.len() {
            let d = &self.donuts[i];
            if !d.eaten && (d.x - self.p.x).abs() < w / 2.0 + 6.0 && (d.y - (self.p.y - h / 2.0)).abs() < h / 2.0 + 7.0 {
                self.donuts[i].eaten = true;
                self.squash = 0.25;
                self.cmds.push(Cmd::Hit);
                let n = self.eaten();
                self.cmds.push(Cmd::Weight(n));
                let k = self.donuts[i].k;
                let line = format!("{}{}", EAT_LINES[k], if n == 1 { " (heavier...)" } else { "" });
                self.say(&line, 2.0);
                let (x, y) = (self.donuts[i].x, self.donuts[i].y);
                self.burst(x, y, 12, 90.0, 90.0, 0.0, 0.6, &[FLAVOURS[k].glaze]);
            }
        }
        // crumbling floors
        for i in 0..self.crumbling.len() {
            self.crumbling[i].t -= dt;
            if self.crumbling[i].t <= 0.0 && !self.crumbling[i].done {
                self.crumbling[i].done = true;
                let (tiles, col) = (self.crumbling[i].tiles.clone(), self.crumbling[i].col);
                for (x, y) in tiles {
                    self.map.set(x, y, b' ');
                    for _ in 0..3 {
                        let (a, b, cc, dd) = (self.r(), self.r(), self.r(), self.r());
                        self.part(x as f32 * T + a * T, y as f32 * T + b * 6.0, (cc - 0.5) * 50.0, -dd * 60.0, 1.0, col);
                    }
                }
            }
        }
        self.crumbling.retain(|c| !c.done || c.t > -1.0);
        // the chain follows your trail
        let k = (dt * 10.0).min(1.0);
        for (n, i) in self.chain().into_iter().enumerate() {
            let lag = (n + 1) * 16;
            let tgt = self.trail[self.trail.len().saturating_sub(1 + lag)];
            let d = &mut self.donuts[i];
            d.x += (tgt.0 - self.p.face * 2.0 - d.x) * k;
            d.y += (tgt.1 - 6.0 - d.y) * k;
        }
        // dreidels: stomp them, or they knock you out
        let mut dead = false;
        let mut bonk = false;
        for d in &mut self.dreidels {
            if !d.alive {
                d.vy += 600.0 * dt;
                d.y += d.vy * dt;
                d.x += d.vx * 3.0 * dt;
                d.sp += dt * 3.0;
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
            let p = &mut self.p;
            if (d.x - p.x).abs() < w / 2.0 + 4.0 + cx.assists.hitbox_forgiveness_px.min(0.0) && p.y > d.y - 13.0 && p.y - h < d.y {
                if (p.vy > 20.0 && p.y < d.y - 2.0) || p.y < d.y - 5.0 {
                    d.alive = false;
                    d.vy = -160.0;
                    p.vy = -250.0;
                    p.ground = false;
                    bonk = true;
                } else {
                    dead = true;
                }
            }
        }
        if bonk {
            self.bouncing = true;
            self.cmds.push(Cmd::Hit);
            self.say("Bonk!", 0.8);
        }
        if dead {
            self.die(false, &mut cx.events);
        }
    }

    /// Landed this step after falling at `fall`: cushions bounce, pastry and wafers give way,
    /// the first plain floor of a room is its checkpoint.
    fn landed(&mut self, fall: f32, w: f32, e: u32) {
        let row = ((self.p.y + 1.0) / T).floor() as i32;
        let mut on = Vec::new();
        for ex in [self.p.x - w / 2.0 + 0.01, self.p.x, self.p.x + w / 2.0 - 0.01] {
            let tx = (ex / T).floor() as i32;
            let ch = self.map.get(tx, row);
            if solid(ch) || ch == b'=' {
                on.push((ch, tx));
            }
        }
        if on.is_empty() {
            return;
        }
        if let Some(&(_, tx)) = on.iter().find(|o| o.0 == b'O') {
            self.p.vy = -(350.0 + 35.0 * e as f32);
            self.p.ground = false;
            self.bouncing = true;
            self.squash = 0.2;
            self.cmds.push(Cmd::Hit);
            let (x, y) = (self.p.x, self.p.y);
            for _ in 0..8 {
                let (a, b, cc) = (self.r(), self.r(), self.r());
                self.part(x + (a - 0.5) * 16.0, y, (b - 0.5) * 60.0, -cc * 40.0, 0.4, "#ffffff88");
            }
            let left = if self.map.get(tx - 1, row) == b'O' && tx % 2 == 0 { tx - 1 } else { tx };
            self.squish.retain(|s| s.0 != row as usize * COLS + left as usize);
            self.squish.push((row as usize * COLS + left as usize, 0.25));
        } else if fall > 200.0 {
            self.squash = 0.12;
        }
        for &(ch, tx) in &on {
            if pastry(ch).is_some_and(|n| e >= n) {
                self.crumble(tx, row, 0.25);
            }
            if ch == b'w' && !self.wafers.iter().any(|wf| wf.x == tx && wf.y == row) {
                self.wafers.push(Wafer { x: tx, y: row, t: 0.35, gone: 0.0 });
            }
        }
        // a checkpoint: the first plain ground in each room
        let r = Self::room_of(self.p.y);
        if self.rode && r > self.room && on.iter().all(|o| o.0 == b'#' || o.0 == b'=') {
            self.room = r;
            self.check = (self.p.x, self.p.y);
            if r == 5 && !self.shout {
                self.shout = true;
                self.cmds.push(Cmd::Shout);
                self.say("The last floor!", 1.6);
            }
        }
    }
}

impl Level for DonutLevel {
    fn bpm(&self) -> f64 {
        200.0
    }

    fn screen_h(&self) -> i32 {
        H
    }

    fn try_out(&mut self, word: &str) {
        if word == "f2" {
            self.p.put(7.0 * T + 8.0, fy(4) as f32 * T);
            self.check = (self.p.x, self.p.y);
            self.cam_y = (self.p.y - H as f32 * 0.45).clamp(0.0, ROWS as f32 * T - H as f32);
        }
    }

    fn start_music(&mut self, music: &mut Music) {
        let w = self.eaten();
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut b = latka::donut::Band::new(rate, seed).ok()?;
            b.set_weight(w);
            Some(b)
        });
    }

    fn restart(&mut self) {
        if self.state == State::Play && self.ride.is_none() {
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
        self.prev = [self.p.x, self.p.y, self.cam_x, self.cam_y];
        self.t += dt;
        match self.state {
            State::Title => {
                if cx.pressed {
                    self.state = State::Play;
                    self.say("Hungry...", 2.0);
                }
                return;
            }
            State::Won => {
                self.win_t += dt;
                self.sploosh += dt;
                self.update_parts(dt);
                self.flush(cx.music);
                return;
            }
            State::Play => {}
        }
        if let Some(rt) = self.ride {
            self.riding(rt, dt);
        } else {
            self.play(cx, dt);
            self.camera(dt);
            self.shake = (self.shake - dt).max(0.0);
            self.flash = (self.flash - dt).max(0.0);
            self.update_parts(dt);
        }
        self.flush(cx.music);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_donut3.js`, routes high and low) on the port, with a fake clock at 200.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: DonutLevel,
        t: f64,
        pad: Pad,
        log: Vec<String>,
    }

    impl Bot {
        fn new() -> Self {
            let mut l = DonutLevel::new();
            l.state = State::Play;
            Bot { l, t: 0.0, pad: Pad::default(), log: Vec::new() }
        }
        fn heard(&self) -> Heard {
            Heard::fake(self.t, 200.0)
        }
        fn frame(&mut self) {
            let deaths = self.l.deaths;
            for _ in 0..4 {
                let mut music = Music::default();
                let mut cx = Ctx { pad: self.pad, pressed: false, heard: self.heard(), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                self.l.update(&mut cx, 1.0 / 120.0);
            }
            self.t += 1.0 / 30.0;
            if self.l.deaths > deaths {
                let w = self.where_();
                self.log.push(format!("  died at {w}"));
            }
        }
        fn col(&self) -> f32 {
            self.l.p.x / T
        }
        fn room(&self) -> i32 {
            DonutLevel::room_of(self.l.p.y)
        }
        fn where_(&self) -> String {
            format!("col {:.1} row {:.1} eaten {} drops {} deaths {}", self.col(), self.l.p.y / T, self.l.eaten(), self.l.drops_got, self.l.deaths)
        }
        fn note(&mut self, m: &str) {
            let w = self.where_();
            self.log.push(format!("{:.1}s {m} | {w}", self.t));
        }
        fn hold(&mut self, pad: Pad, n: usize) {
            self.pad = pad;
            for _ in 0..n {
                self.frame();
            }
        }
        fn ahead(&self) -> bool {
            let p = &self.l.p;
            self.l.dreidels.iter().any(|d| d.alive && (d.y - p.y).abs() < 20.0 && (if self.pad.r { d.x - p.x } else { p.x - d.x }) > 0.0 && (d.x - p.x).abs() < 52.0)
        }
        fn oil_ahead(&self) -> bool {
            let dir = if self.pad.r { 1.0 } else if self.pad.l { -1.0 } else { return false };
            let x = self.l.p.x + dir * (self.l.size().0 / 2.0 + 3.0);
            self.l.map.get((x / T).floor() as i32, (self.l.p.y / T).floor() as i32) == b'~'
        }
        fn seek_opts(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize, leap: bool, nohop: bool) -> bool {
            let mut hop: i32 = -10;
            for _ in 0..max {
                if cond(self) {
                    return true;
                }
                let dx = c * T + 8.0 - self.l.p.x;
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                let dir = if self.pad.r { 1.0 } else if self.pad.l { -1.0 } else { 0.0 };
                let ex = self.l.p.x + dir * (self.l.size().0 / 2.0 + 2.0);
                let under = self.l.map.get((ex / T).floor() as i32, ((self.l.p.y + 1.0) / T).floor() as i32);
                let g = self.l.p.ground;
                if leap && dir != 0.0 && g && hop <= -2 && !(under == b'#' || under == b'=' || under == b'O' || pastry(under).is_some()) {
                    hop = 12;
                }
                if hop <= -2 && g && (((self.pad.l || self.pad.r) && self.l.p.vx.abs() < 1.0 && !nohop) || self.ahead() || self.oil_ahead()) {
                    hop = 12;
                }
                hop -= 1;
                self.pad.j = hop > 0;
                self.frame();
            }
            self.note(&format!("seek timeout {c}"));
            false
        }
        fn seek(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize) -> bool {
            self.seek_opts(c, cond, max, false, false)
        }
        fn bounce_to(&mut self, c: f32, y: usize) -> bool {
            self.seek(c, move |b| b.l.p.ground && (b.l.p.y - y as f32 * T).abs() < 1.0, 400)
        }
        fn eat(&mut self, n: u32) -> bool {
            let c = self.l.donuts[n as usize - 1].x / T - 0.5;
            self.seek(c, move |b| b.l.eaten() >= n, 400)
        }
        fn down(&mut self, c: f32, r: i32) -> bool {
            self.seek(c, move |b| b.room() == r && b.l.p.ground, 900)
        }
        fn wait_bar(&mut self, phase: i64, beat: f64) {
            self.pad = Pad::default();
            for _ in 0..200 {
                let h = self.heard();
                if h.bar.rem_euclid(2) == phase && h.beat >= beat {
                    return;
                }
                self.frame();
            }
        }
        fn fry(&mut self, stop_x: f32, max: usize) -> bool {
            let mut rel = 0;
            for _ in 0..max {
                if self.l.state == State::Won || self.l.p.x > stop_x {
                    return true;
                }
                self.pad = Pad { r: true, ..Pad::default() };
                let p = &self.l.p;
                let ex = p.x + self.l.size().0 / 2.0 + 2.0;
                let under = self.l.map.get((ex / T).floor() as i32, ((p.y + 1.0) / T).floor() as i32);
                if p.ground && under != b'#' && rel <= 0 {
                    self.pad.j = true;
                    rel = 3;
                } else if !p.ground && p.vy > 40.0 && p.y > OIL_Y - 60.0 && rel <= 0 {
                    let land = p.x + p.vx * ((p.vy * p.vy + 1800.0 * (OIL_Y - 3.0 - p.y).max(0.0)).sqrt() - p.vy) / 900.0;
                    let over_oil = self.l.map.get((land / T).floor() as i32, (OIL_Y / T).floor() as i32) == b'~';
                    if over_oil && !self.l.floats.iter().any(|f| (f.x - land).abs() < 18.0 && f.sink == 0.0) {
                        self.pad.j = true;
                        rel = 3;
                    }
                }
                rel -= 1;
                self.frame();
            }
            self.note("fry timeout");
            false
        }

        fn descend(&mut self, high: bool) {
            self.hold(Pad::default(), 20);
            self.seek(1.5, |b| b.l.ride.is_some(), 300);
            self.note("dumbwaiter");
            for _ in 0..200 {
                if self.l.ride.is_none() {
                    break;
                }
                self.hold(Pad::default(), 1);
            }
            self.hold(Pad::default(), 6);
            self.note("top");
            let fyf = |k: usize| fy(k) as f32 * T;
            if high {
                self.seek_opts(12.5, |b| (b.col() - 13.0).abs() < 0.3, 300, false, true);
                self.hold(Pad::default(), 3);
                self.hold(Pad { j: true, ..Pad::default() }, 8);
                self.seek_opts(12.5, |b| b.l.p.y < 3.0 * T, 300, false, true);
                self.note("chimney");
                self.seek(4.0, |b| b.l.got_golden, 300);
                self.note("golden");
                self.seek(1.5, |b| b.l.p.ground && b.l.p.y >= 12.0 * T - 1.0, 300);
            }
            self.eat(1);
            self.note("jelly");
            self.down(36.0, 1);
            self.note("F5");
            if high {
                self.seek_opts(32.5, |b| (b.col() - 33.0).abs() < 0.3, 300, false, true);
                self.hold(Pad::default(), 3);
                self.hold(Pad { j: true, ..Pad::default() }, 8);
                self.seek_opts(32.5, |b| b.l.p.y < 14.0 * T, 300, false, true);
                self.note("up the chimney");
                self.seek(23.0, |b| b.l.p.ground && b.col() < 23.5, 300);
                self.wait_bar(0, 2.6);
                self.note("drip passed");
                self.seek(1.5, move |b| b.l.p.ground && b.l.p.y >= fyf(1) - 1.0, 400);
            } else {
                self.seek(27.5, |b| b.l.bouncing, 200);
                self.seek(23.0, move |b| b.l.p.ground && b.l.p.y < fyf(1) - 8.0, 200);
                self.note("pillar 1");
                self.seek_opts(17.0, move |b| b.l.p.ground && b.l.p.y < fyf(1) - 8.0 && b.col() < 19.0, 300, true, false);
                self.note("pillar 2");
                self.seek_opts(11.0, move |b| b.l.p.ground && b.l.p.y < fyf(1) - 8.0 && b.col() < 13.0, 300, true, false);
                self.note("pillar 3");
            }
            self.eat(2);
            self.note("chocolate");
            self.down(4.0, 2);
            self.note("F4");
            self.seek(14.0, |b| b.l.bouncing, 300);
            self.note("cushion");
            if high {
                self.seek(19.0, move |b| b.l.p.ground && b.l.p.y < fyf(2) - 32.0, 200);
                self.note("on the wafer");
                self.seek(28.0, |b| b.col() > 27.6 && b.l.p.y > 33.0 * T, 300);
            } else {
                self.seek(15.5, move |b| b.l.p.ground && b.l.p.y >= fyf(2) - 1.0, 200);
                self.seek(28.0, |b| b.col() > 27.6 && b.l.p.y > 33.0 * T, 400);
            }
            self.note("lamp");
            self.seek(29.5, |b| b.l.bouncing, 200);
            self.bounce_to(34.0, fy(2) - 5);
            self.eat(3);
            self.note("powdered");
            self.down(38.0, 3);
            self.note("F3");
            self.seek(11.5, |b| b.col() < 12.2, 900);
            self.note("updraft");
            self.seek_opts(11.5, |b| b.l.p.y < 38.5 * T, 300, false, true);
            self.seek(6.0, |b| b.l.p.ground, 200);
            self.eat(4);
            self.note("caramel");
            self.down(1.0, 4);
            self.note("F2");
            self.seek(7.0, |b| b.col() > 6.8, 200);
            self.wait_bar(0, 2.6);
            self.seek(10.5, |b| (b.col() - 11.0).abs() < 0.2, 200);
            self.note("between drips");
            self.wait_bar(1, 2.6);
            self.seek(17.0, |b| b.col() > 16.5, 300);
            self.note("past the oil");
            if high {
                self.seek(21.5, |b| b.l.bouncing, 200);
                self.seek(25.0, move |b| b.l.p.ground && b.l.p.y < fyf(4) - 32.0, 300);
                self.note("shelf");
                self.seek(32.5, move |b| b.l.p.ground && b.l.p.y >= fyf(4) - 1.0, 300);
            } else {
                self.seek(21.5, |b| b.l.bouncing, 200);
                self.seek(21.8, |b| b.l.p.vy > 0.0, 200);
                self.seek(23.6, move |b| b.l.p.ground && b.l.p.y >= fyf(4) - 1.0, 200);
                self.note("alley");
                self.seek(32.5, |b| b.l.p.ground && b.col() > 32.0, 600);
            }
            self.note("lamp");
            self.seek(34.5, |b| b.l.bouncing, 200);
            self.seek(35.0, |b| b.l.eaten() >= 5, 200);
            self.note("sprinkles");
            self.down(37.0, 5);
            self.note("F1");
            self.seek(29.5, |b| b.l.bouncing, 400);
            self.seek(23.0, |b| b.l.bouncing && b.col() < 25.0, 300);
            self.note("pillar cushion");
            self.seek(14.0, |b| b.l.p.ground && b.col() < 20.0, 300);
            self.note("down");
            self.seek(9.5, |b| b.l.bouncing, 400);
            self.bounce_to(5.0, fy(5) - 8);
            self.eat(6);
            self.note("pistachio");
            self.seek(2.0, |b| b.room() == 6 && b.l.p.ground, 400);
            self.note("fryer");
            self.fry(18.5 * T, 600);
            self.seek(19.0, |b| b.l.p.ground, 100);
            self.note("sugar bowl");
            self.wait_bar(0, 2.4);
            self.fry(40.0 * T, 600);
            self.note("door");
            self.hold(Pad::default(), 110);
        }
    }

    #[test]
    fn descends_the_high_road() {
        let mut b = Bot::new();
        b.descend(true);
        assert!(b.l.state == State::Won, "{}", b.log.join("\n"));
        assert!(b.l.got_golden, "{}", b.log.join("\n"));
        assert_eq!(b.l.deaths, 0, "{}", b.log.join("\n"));
    }

    #[test]
    fn descends_the_low_road() {
        let mut b = Bot::new();
        b.descend(false);
        assert!(b.l.state == State::Won, "{}", b.log.join("\n"));
        assert_eq!(b.l.deaths, 0, "{}", b.log.join("\n"));
    }
}
