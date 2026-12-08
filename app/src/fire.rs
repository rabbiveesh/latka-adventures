//! Aish, the fire level, ported from `levels/fire.js`: a climb up the house, cellar to roof.
//! Fire doesn't kill a latke: it sizzles and pops him up two and a half jumps, so Aish (the
//! little fire who follows you, lighting whatever burns) is how you climb. Water (hot tea, soup)
//! and the hot ash are what get you. The fire spreads on every eighth note of the band.

use crate::audio::{Music, Tune};
use crate::canvas::{H, Rgba, W, c};
use crate::latke::{Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 40;
pub(crate) const ROWS: usize = 50;
/// Each floor's top row: cellar, kitchen, living room, bedroom, attic, roof.
pub(crate) const FLOORS: [usize; 6] = [48, 41, 34, 27, 20, 13];
pub(crate) const FIREPLACE: (f32, f32) = (5.0 * T + 8.0, 48.0 * T);
pub(crate) const GOAL: (f32, f32) = (14.0 * T + 8.0, 13.0 * T);
const FLAMMABLE: &[u8] = b"cbkwhrpdo";
/// Coal burns for ever.
pub(crate) const COAL: i32 = i32::MAX;

impl Tune for latka::fire::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::fire::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::fire::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn burn_eighths(ch: u8) -> i32 {
    match ch {
        b'c' => 1,
        b'k' | b'h' | b'p' | b'd' => 2,
        b'b' => 3,
        b'w' | b'r' => 4,
        b'o' => COAL,
        _ => 4,
    }
}

pub(crate) fn flammable(ch: u8) -> bool {
    FLAMMABLE.contains(&ch)
}

pub(crate) fn solid(ch: u8) -> bool {
    ch == b'#' || ch == b'B' || ch == b'K' || (ch != b'r' && flammable(ch))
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
        } else if ch == b'=' || ch == b'r' {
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
        if x < 0 || x >= COLS as i32 || y < 0 {
            return b'#';
        }
        if y >= ROWS as i32 {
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
    /// The JS's `collides`: a box (feet at y) overlapping anything solid.
    fn collides(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (ty0, ty1) = (((y - h) / T).floor() as i32, ((y - 0.01) / T).floor() as i32);
        let (tx0, tx1) = (((x - w / 2.0) / T).floor() as i32, ((x + w / 2.0 - 0.01) / T).floor() as i32);
        (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| solid(self.at(tx as f32 * T + 1.0, ty as f32 * T + 1.0))))
    }
}

#[derive(Clone)]
pub(crate) struct Drop {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
}
pub(crate) struct Bucket {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) flare: f32,
}
pub(crate) struct Teapot {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) phase: i64,
    pub(crate) on: bool,
    pub(crate) warn: bool,
    pub(crate) bottom: f32,
}
pub(crate) struct Pot {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) dir: f32,
    pub(crate) spill: f32,
    pub(crate) zone: Option<(f32, f32)>,
}
pub(crate) struct Burner {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) phase: i64,
    pub(crate) on: bool,
}
pub(crate) struct Puddle {
    pub(crate) x0: f32,
    pub(crate) x1: f32,
    pub(crate) y: f32,
}
pub(crate) struct Loose {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    pub(crate) t: f32,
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

/// Aish, the little fire.
pub(crate) struct Aish {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) found: bool,
    trail: Vec<(f32, f32)>,
    pub(crate) say: String,
    pub(crate) say_t: f32,
    cool: f32,
    pub(crate) wet_t: f32,
    pub(crate) settled: bool,
    said: Vec<u8>,
    pub(crate) bob: f32,
    pub(crate) out: bool,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum State {
    Title,
    Play,
    Won,
}

enum Cmd {
    Hit,
    Heat(u32),
    Shout,
    End,
}

pub struct FireLevel {
    pub(crate) map: Map,
    pub(crate) drops: Vec<Drop>,
    pub(crate) buckets: Vec<Bucket>,
    pub(crate) teapots: Vec<Teapot>,
    pub(crate) pots: Vec<Pot>,
    pub(crate) burners: Vec<Burner>,
    pub(crate) gelt: Drop,
    pub(crate) puddles: Vec<Puddle>,
    pub(crate) menorah: (f32, f32),
    /// Eighths each tile has left to burn (0: not burning).
    pub(crate) fire: Vec<i32>,
    lit_at: Vec<f32>,
    /// Seconds each tile won't burn (0: dry).
    pub(crate) wet: Vec<f32>,
    burnt: Vec<(i32, i32, u8)>,
    pub(crate) burnt_total: u32,
    last_eighth: i64,
    pub(crate) heat: u32,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) got_gelt: bool,
    shout: bool,
    said_sizzle: bool,
    pub(crate) p: Latke,
    pub(crate) sizzle: f32,
    pub(crate) a: Aish,
    pub(crate) loose: Vec<Loose>,
    pub(crate) check: (f32, f32, bool),
    pub(crate) cam: f32,
    pub(crate) cam_y: f32,
    pub(crate) flash: f32,
    pub(crate) parts: Vec<Spark>,
    pub(crate) win_t: f32,
    pub(crate) pan_t: f32,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    /// Latke x, y, Aish x, y and the camera x, y before the last step (the view draws between).
    pub(crate) prev: [f32; 6],
}

fn line(ch: u8) -> &'static str {
    match ch {
        b'o' => "Coal! Boing boing!",
        b'c' => "Ooh, curtains!",
        b'b' => "A bed! Boing!",
        b'k' => "Crunchy crates!",
        b'w' => "Floorboards! Bounce!",
        b'h' => "Books! Yum!",
        b'r' => "Ropes! Wheee!",
        b'p' => "A secret door?",
        b'd' => "The pantry door!",
        _ => "Hee hee!",
    }
}

fn key(x: i32, y: i32) -> usize {
    y as usize * COLS + x as usize
}

impl FireLevel {
    pub fn new() -> Self {
        let mut m = Map(vec![vec![b' '; COLS]; ROWS]);
        let mut drops = Vec::new();
        let mut buckets = Vec::new();
        let mut teapots = Vec::new();
        let mut burners = Vec::new();
        let mut pots = Vec::new();
        let mut drop_ = |x: i32, y: i32| drops.push(Drop { x: x as f32 * T + 8.0, y: y as f32 * T + 8.0, got: false });
        let mut bucket = |x: i32, y: i32| buckets.push(Bucket { x: x as f32 * T + 8.0, y: (y + 1) as f32 * T, flare: -9.0 });
        let mut teapot = |x: i32, y: i32, phase: i64| teapots.push(Teapot { x: x as f32 * T + 8.0, y: (y + 1) as f32 * T, phase, on: false, warn: false, bottom: (y + 1) as f32 * T });
        let mut burner = |m: &mut Map, x: i32, y: i32, phase: i64| {
            m.set(x, y, b'B');
            burners.push(Burner { x: x as f32 * T + 8.0, y: y as f32 * T, phase, on: false });
        };
        // the house: walls, floors
        m.bx(0, 0, 13, 49, b'#');
        m.bx(39, 39, 13, 49, b'#');
        for f in FLOORS {
            m.bx(1, 38, f as i32, f as i32, b'#');
        }
        m.bx(0, 39, 49, 49, b'#');
        // Cellar: Aish asleep in the cold furnace, the crates, the coal under the trapdoor.
        m.bx(11, 12, 46, 47, b'k');
        m.set(19, 47, b'k');
        m.bx(24, 24, 45, 47, b'k');
        for x in [8, 10, 14, 16, 18, 21, 23, 27] {
            drop_(x, if x % 2 == 1 { 46 } else { 45 });
        }
        m.bx(29, 32, 41, 41, b'=');
        m.set(30, 48, b'o');
        m.set(31, 48, b'o');
        for y in [43, 39, 37] {
            drop_(30, y);
        }
        // Kitchen: fork 1, the stove's burners or the floor (teapot, soup); the cupboard.
        bucket(30, 40);
        m.bx(22, 27, 40, 40, b'#');
        burner(&mut m, 23, 40, 0);
        burner(&mut m, 25, 40, 1);
        burner(&mut m, 27, 40, 2);
        m.bx(11, 24, 37, 37, b'=');
        for x in [12, 14, 16, 18, 20, 22] {
            drop_(x, 36);
        }
        m.bx(8, 10, 35, 35, b'#');
        teapot(9, 35, 0);
        pots.push(Pot { x: 15.0 * T + 8.0, y: 41.0 * T, dir: 0.0, spill: 0.0, zone: None });
        for x in [29, 20, 18, 12] {
            drop_(x, 39);
        }
        m.bx(4, 5, 38, 40, b'k');
        m.bx(2, 7, 34, 34, b'=');
        // Living room: fork 2, the hearth's coal stones over the hot ash, or the bookcase and the mantel.
        bucket(4, 33);
        m.bx(13, 28, 34, 34, b'~');
        for c in [14, 17, 20, 23, 26] {
            m.bx(c, c + 1, 34, 34, b'o');
        }
        m.bx(9, 9, 32, 33, b'h');
        m.bx(10, 28, 30, 30, b'#');
        for x in [15, 18, 21, 24, 27] {
            drop_(x, 32);
        }
        for x in [13, 16, 19, 22, 25, 28] {
            drop_(x, 29);
        }
        m.bx(32, 35, 27, 27, b'=');
        m.set(33, 34, b'o');
        m.set(34, 34, b'o');
        m.set(36, 34, b'o');
        m.set(37, 34, b'o');
        m.bx(36, 38, 30, 30, b'=');
        m.bx(37, 38, 28, 28, b'#');
        m.set(38, 29, b'p');
        let gelt = Drop { x: 38.0 * T + 8.0, y: 30.0 * T - 8.0, got: false };
        for x in [30, 31, 36] {
            drop_(x, 33);
        }
        // Bedroom: the low beam's puddle puts Aish out; the window's candles light him again.
        bucket(34, 26);
        m.bx(26, 31, 21, 25, b'#');
        let puddles = vec![Puddle { x0: 26.0 * T + 2.0, x1: 32.0 * T - 2.0, y: 27.0 * T }];
        drop_(28, 26);
        drop_(30, 26);
        m.bx(17, 21, 26, 26, b'b');
        m.set(17, 25, b'b');
        m.bx(12, 13, 24, 26, b'k');
        m.bx(4, 9, 23, 26, b'k');
        m.set(3, 27, b'o');
        m.set(4, 27, b'o');
        m.set(5, 27, b'o');
        for x in [24, 22, 19, 15, 11] {
            drop_(x, if x > 16 { 25 } else { 23 });
        }
        m.bx(3, 6, 20, 20, b'=');
        // Attic, the shout: floorboards, a kettle on a beam, the chimney.
        bucket(4, 19);
        m.bx(8, 30, 20, 20, b'w');
        m.set(14, 19, b'k');
        m.set(23, 19, b'k');
        m.bx(16, 20, 14, 14, b'#');
        teapot(18, 14, 0);
        for x in [10, 12, 16, 20, 25, 27] {
            drop_(x, 16);
        }
        m.bx(32, 32, 9, 17, b'#');
        m.bx(37, 37, 9, 19, b'#');
        m.bx(33, 36, 13, 13, b' ');
        m.bx(33, 36, 20, 20, b'#');
        m.set(34, 20, b'o');
        m.bx(33, 34, 13, 13, b'=');
        m.set(35, 13, b'o');
        m.bx(38, 39, 9, 12, b'#');
        drop_(34, 16);
        drop_(34, 11);
        drop_(34, 7);
        // The roof: the big menorah.
        for x in [5, 8, 20, 24, 28] {
            drop_(x, 11);
        }
        let start = (3.0 * T + 8.0, 48.0 * T);
        let mut p = Latke::new(start.0, start.1);
        p.w = 14.0;
        p.put(start.0, start.1);
        let a = Aish { x: FIREPLACE.0, y: FIREPLACE.1 - 4.0, found: false, trail: Vec::new(), say: String::new(), say_t: 0.0, cool: 0.0, wet_t: 0.0, settled: false, said: Vec::new(), bob: 0.0, out: false };
        let cam_y = 48.0 * T - H as f32 * 0.6;
        FireLevel {
            map: m,
            drops,
            buckets,
            teapots,
            pots,
            burners,
            gelt,
            puddles,
            menorah: (7.0 * T + 8.0, 23.0 * T),
            fire: vec![0; COLS * ROWS],
            lit_at: vec![-9.0; COLS * ROWS],
            wet: vec![0.0; COLS * ROWS],
            burnt: Vec::new(),
            burnt_total: 0,
            last_eighth: -1,
            heat: 0,
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            got_gelt: false,
            shout: false,
            said_sizzle: false,
            prev: [start.0, start.1, a.x, a.y, 0.0, cam_y],
            p,
            sizzle: 0.0,
            a,
            loose: Vec::new(),
            check: (start.0, start.1, false),
            cam: 0.0,
            cam_y,
            flash: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            pan_t: 0.0,
            rng: Rng(0x2545f4914f6cdd1d),
            feel: Feel::default(),
            cmds: Vec::new(),
        }
    }

    fn say(&mut self, text: &str, secs: f32) {
        self.a.say = text.to_string();
        self.a.say_t = secs;
    }

    fn r(&mut self) -> f32 {
        self.rng.f()
    }

    fn part(&mut self, x: f32, y: f32, vx: f32, vy: f32, t: f32, col: &str) {
        self.parts.push(Spark { x, y, vx, vy, t, c: c(col) });
    }

    pub(crate) fn burning(&self, x: i32, y: i32) -> bool {
        x >= 0 && (x as usize) < COLS && y >= 0 && (y as usize) < ROWS && self.fire[key(x, y)] > 0
    }

    fn ignite(&mut self, x: i32, y: i32) -> bool {
        let k = key(x, y);
        let ch = self.map.0[y as usize][x as usize];
        if self.fire[k] > 0 || self.wet[k] > 0.0 || !flammable(ch) {
            return false;
        }
        self.fire[k] = burn_eighths(ch);
        self.lit_at[k] = self.t;
        self.burnt.push((x, y, ch));
        true
    }

    fn spread_fire(&mut self) {
        let now: Vec<usize> = (0..COLS * ROWS).filter(|&k| self.fire[k] > 0).collect();
        for k in now {
            let (x, y) = ((k % COLS) as i32, (k / COLS) as i32);
            for (a, b) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if a >= 0 && a < COLS as i32 && b >= 0 && b < ROWS as i32 {
                    self.ignite(a, b);
                }
            }
            if self.fire[k] == COAL {
                continue;
            }
            self.fire[k] -= 1;
            if self.fire[k] <= 0 {
                self.fire[k] = 0;
                self.map.set(x, y, b' ');
                self.burnt_total += 1;
                for i in 0..3 {
                    let (a, b, cx, cy) = (self.r(), self.r(), self.r(), self.r());
                    self.part(x as f32 * T + a * T, y as f32 * T + b * T, (cx - 0.5) * 30.0, -cy * 40.0, 1.0, if i > 0 { "#4a4048" } else { "#ff9a3a" });
                }
            }
        }
    }

    fn douse(&mut self, x0: f32, x1: f32, y0: f32, y1: f32) {
        for y in (y0 / T).floor() as i32..=(y1 / T).floor() as i32 {
            for x in (x0 / T).floor() as i32..=(x1 / T).floor() as i32 {
                if x < 0 || x >= COLS as i32 || y < 0 || y >= ROWS as i32 {
                    continue;
                }
                let k = key(x, y);
                if self.fire[k] > 0 {
                    self.fire[k] = 0;
                    for _ in 0..4 {
                        let (a, b) = (self.r(), self.r());
                        self.part(x as f32 * T + 8.0, y as f32 * T + 4.0, (a - 0.5) * 30.0, -30.0 - b * 40.0, 0.8, "#e8e8f0");
                    }
                }
                if flammable(self.map.0[y as usize][x as usize]) {
                    self.wet[k] = 3.0;
                }
            }
        }
    }

    /// A burning tile touching you: your own box (a pixel round it), or the tile you stand on.
    fn scorched(&self) -> bool {
        let p = &self.p;
        let (ty0, ty1) = (((p.y - p.h) / T).floor() as i32, ((p.y + 1.0) / T).floor() as i32);
        let (tx0, tx1) = (((p.x - p.w / 2.0 - 1.0) / T).floor() as i32, ((p.x + p.w / 2.0 + 0.99) / T).floor() as i32);
        (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| self.burning(tx, ty) && self.t - self.lit_at[key(tx, ty)] > 0.12))
    }

    fn die(&mut self, manual: bool, events: &mut Vec<LevelEvent>) {
        if !manual {
            self.deaths += 1;
            events.push(LevelEvent::Died);
        }
        for i in 0..18 {
            let (a, b) = (self.r(), self.r());
            let (x, y) = (self.p.x, self.p.y - 6.0);
            self.part(x, y, (a - 0.5) * 120.0, -b * 160.0, 0.8, if i % 2 == 1 { "#3a2a1a" } else { "#ff9a3a" });
        }
        // the fire since the last bucket goes back as it was, and whatever's burning goes out;
        // curtains and doors stay open: they're ways you made
        for (x, y, ch) in std::mem::take(&mut self.burnt) {
            if !b"cdp".contains(&ch) {
                self.map.set(x, y, ch);
            }
        }
        self.fire.fill(0);
        self.wet.fill(0.0);
        self.menorah.1 = 23.0 * T;
        for p in &mut self.pots {
            p.dir = 0.0;
            p.spill = 0.0;
            p.zone = None;
        }
        self.p.put(self.check.0, self.check.1);
        self.sizzle = 0.0;
        self.a.trail.clear();
        if self.a.found && !self.a.settled {
            self.a.x = self.p.x - 14.0;
            self.a.y = self.p.y - 6.0;
        }
        self.a.cool = 0.8;
        self.a.out = self.check.2;
        self.flash = 0.3;
        if !manual {
            let lines = ["Oops! Crispy.", "Too hot!", "Keep away from me!", "Sorry!"];
            self.say(lines[self.deaths as usize % 4], 1.8);
        }
    }

    /// Fire doesn't kill a latke: it sizzles and pops up. It costs two drops, which fly off.
    fn sizzle(&mut self) {
        self.p.vy = -470.0;
        self.p.ground = false;
        self.p.coyote = 0.0;
        self.sizzle = 0.75;
        self.cmds.push(Cmd::Hit);
        let (px, py) = (self.p.x, self.p.y);
        for i in 0..14 {
            let (a, b, cc) = (self.r(), self.r(), self.r());
            self.part(px + (a - 0.5) * 10.0, py - 2.0, (b - 0.5) * 60.0, -20.0 - cc * 60.0, 0.7, if i % 3 > 0 { "#d8d8e0" } else { "#ff9a3a" });
        }
        for i in 0..self.drops_got.min(2) {
            self.drops_got -= 1;
            let a = self.r();
            self.loose.push(Loose { x: px, y: py - 8.0, vx: if i > 0 { 1.0 } else { -1.0 } * (50.0 + a * 30.0), vy: -160.0, t: 5.0 });
        }
        if !self.said_sizzle {
            self.said_sizzle = true;
            self.say("Hot hot hot! Boing!", 2.0);
        }
    }

    fn wet_aish(&mut self) {
        if self.a.wet_t > 0.0 {
            return;
        }
        self.a.wet_t = 2.5;
        self.say("Pssssst!", 1.4);
        let (ax, ay) = (self.a.x, self.a.y);
        for _ in 0..10 {
            let (a, b) = (self.r(), self.r());
            self.part(ax, ay - 8.0, (a - 0.5) * 40.0, -40.0 - b * 40.0, 0.9, "#e8e8f0");
        }
    }

    fn update_aish(&mut self, dt: f32) {
        let a = &mut self.a;
        a.bob += dt;
        a.say_t -= dt;
        a.cool -= dt;
        a.wet_t -= dt;
        if !a.found {
            if (self.p.x - a.x).abs() < 30.0 && self.state == State::Play {
                a.found = true;
                self.say("Aish! Wanna play?", 2.6);
                self.cmds.push(Cmd::Hit);
            }
            return;
        }
        if a.settled {
            let k = (dt * 4.0).min(1.0);
            a.x += (GOAL.0 - a.x) * k;
            a.y += (GOAL.1 - 44.0 - a.y) * k;
            return;
        }
        a.trail.push((self.p.x, self.p.y));
        if a.trail.len() > 600 {
            a.trail.remove(0);
        }
        let lag = 22;
        let tgt = if a.trail.len() > lag { a.trail[a.trail.len() - lag] } else { a.trail[0] };
        let k = (dt * 7.0).min(1.0);
        a.x += (tgt.0 - self.p.face * 6.0 - a.x) * k;
        a.y += (tgt.1 - 4.0 - a.y) * k;
        // the back burner: a much better place for a fire
        if self.p.y <= 13.0 * T + 1.0 && self.p.ground && (self.p.x - GOAL.0).abs() < 40.0 && !a.out {
            a.settled = true;
            self.pan_t = 0.0;
            self.say("The shamash! Me!", 3.0);
            self.cmds.push(Cmd::Hit);
            return;
        }
        // he jumps onto anything that burns
        if a.cool <= 0.0 && a.wet_t <= 0.0 && !a.out && self.state == State::Play {
            let (ax, ay) = (a.x, a.y);
            let p = self.p.clone();
            for ty in ((ay - 20.0) / T).floor() as i32..=((ay + 6.0) / T).floor() as i32 {
                for tx in ((ax - 14.0) / T).floor() as i32..=((ax + 14.0) / T).floor() as i32 {
                    if tx < 0 || tx >= COLS as i32 || ty < 0 || ty >= ROWS as i32 {
                        continue;
                    }
                    let ch = self.map.0[ty as usize][tx as usize];
                    let tcx = tx as f32 * T + 8.0;
                    // never right under you or ahead of you, unless it's in your way
                    let gap = if p.face > 0.0 { tx as f32 * T - (p.x + p.w / 2.0) } else { p.x - p.w / 2.0 - (tx + 1) as f32 * T };
                    let in_way = solid(ch) && p.ground && p.vx.abs() < 8.0 && gap > -1.0 && gap < 3.0 && (ty as f32) * T < p.y && (ty + 1) as f32 * T > p.y - p.h;
                    if ch == b'o' && ay > ty as f32 * T + 6.0 {
                        continue; // coal catches from above, where he walks
                    }
                    if ch != b'o' && !in_way && ((tcx - p.x) * p.face > -4.0 || (tcx - p.x).abs() < 18.0) {
                        continue;
                    }
                    if self.ignite(tx, ty) {
                        self.a.cool = 0.9;
                        self.cmds.push(Cmd::Hit);
                        if !self.a.said.contains(&ch) {
                            self.a.said.push(ch);
                            self.say(line(ch), 1.8);
                        }
                        for _ in 0..6 {
                            let (a, b) = (self.r(), self.r());
                            self.part(tx as f32 * T + 8.0, ty as f32 * T + 8.0, (a - 0.5) * 60.0, -b * 80.0, 0.5, "#ffb53a");
                        }
                        return;
                    }
                }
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

    fn overlaps(&self, x0: f32, x1: f32, y0: f32, y1: f32) -> bool {
        self.p.overlaps(x0, x1, y0, y1)
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut latka::fire::Band| b.hit()),
                Cmd::Heat(h) => music.send(move |b: &mut latka::fire::Band| b.set_heat(h)),
                Cmd::Shout => music.send(|b: &mut latka::fire::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::fire::Band| {
                    let _ = b.end();
                }),
            }
        }
    }

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        let h = cx.heard.clone();
        self.timer += dt;
        // run and jump: a sizzle's pop flies its full height
        self.sizzle = (self.sizzle - dt).max(0.0);
        if self.sizzle > 0.0 && self.r() < dt * 40.0 {
            let (a, b) = (self.r(), self.r());
            let (x, y) = (self.p.x + (a - 0.5) * 8.0, self.p.y - 4.0);
            self.part(x, y, (b - 0.5) * 20.0, 10.0, 0.5, "#d8d8e0");
        }
        self.p.no_cut = self.sizzle > 0.0;
        self.p.control(cx.pad, &self.feel, &cx.assists, dt);
        // squeezed by a tile that came back: out the nearest way
        if self.map.collides(self.p.x, self.p.y, self.p.w, self.p.h) {
            for (ox, oy) in [(0.0, -T), (-4.0, 0.0), (4.0, 0.0), (-8.0, 0.0), (8.0, 0.0), (0.0, -2.0 * T)] {
                if !self.map.collides(self.p.x + ox, self.p.y + oy, self.p.w, self.p.h) {
                    let (vx, vy) = (self.p.vx, self.p.vy);
                    self.p.put(self.p.x + ox, self.p.y + oy);
                    self.p.vx = vx;
                    self.p.vy = vy;
                    break;
                }
            }
        }
        self.p.step(&self.map, &self.feel, dt);

        // the fire runs on every eighth note
        let e8 = ((h.bar as f64 * h.bpb + h.beat) * 2.0).floor() as i64;
        if e8 != self.last_eighth {
            if self.last_eighth >= 0 {
                self.spread_fire();
            }
            self.last_eighth = e8;
        }
        for w in &mut self.wet {
            if *w > 0.0 {
                *w = (*w - dt).max(0.0);
            }
        }
        let nh = 8.min(self.burnt_total / 14);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        // burners flare in a ripple, two beats each
        let beat = h.beat.floor() as i64;
        for b in &mut self.burners {
            b.on = (beat - b.phase + 4).rem_euclid(4) < 2;
        }
        // teapots pour on their beat, a glint the beat before
        for i in 0..self.teapots.len() {
            let bt = h.beat.floor() as i64;
            let fr = h.beat - bt as f64;
            let tp = &mut self.teapots[i];
            tp.on = bt.rem_euclid(2) == tp.phase && fr < 0.5;
            tp.warn = !tp.on && (bt + 1).rem_euclid(2) == tp.phase && fr > 0.5;
            if tp.on {
                let (x, y) = (tp.x, tp.y);
                let mut by = y;
                while by < ROWS as f32 * T && !solid(self.map.at(x, by + 1.0)) && !matches!(self.map.at(x, by + 1.0), b'r' | b'=') {
                    by += 4.0;
                }
                self.teapots[i].bottom = by;
                self.douse(x - 4.0, x + 4.0, y, by + 2.0);
                if (self.a.x - x).abs() < 10.0 && self.a.y > y && self.a.y < by + 4.0 {
                    self.wet_aish();
                }
            }
        }
        // soup pots tip over when you run into them
        for i in 0..self.pots.len() {
            let (px, py) = (self.pots[i].x, self.pots[i].y);
            if self.pots[i].dir == 0.0 && self.overlaps(px - 7.0, px + 7.0, py - 12.0, py) && self.p.vx.abs() > 20.0 {
                self.pots[i].dir = self.p.vx.signum();
                self.pots[i].spill = 0.0;
                self.say("Uh oh. Soup!", 1.4);
                self.cmds.push(Cmd::Hit);
            }
            let pot = &mut self.pots[i];
            if pot.dir != 0.0 && pot.spill < 2.6 {
                pot.spill += dt;
                let len = (5.0 * T).min(pot.spill * 9.0 * T);
                let (x0, x1) = if pot.dir > 0.0 { (px + 6.0, px + 6.0 + len) } else { (px - 6.0 - len, px - 6.0) };
                pot.zone = if pot.spill < 2.2 { Some((x0, x1)) } else { None };
                if pot.zone.is_some() {
                    self.douse(x0, x1, py - 10.0, py + 2.0);
                    if self.a.x > x0 && self.a.x < x1 && (self.a.y - py).abs() < 14.0 {
                        self.wet_aish();
                    }
                }
            } else {
                pot.zone = None;
            }
        }
        self.update_aish(dt);
        // the sink's cold puddle puts Aish out; the Chanukah candles light him again
        if self.a.found && !self.a.settled {
            for i in 0..self.puddles.len() {
                let q = &self.puddles[i];
                if !self.a.out && self.a.x > q.x0 && self.a.x < q.x1 && (self.a.y - q.y).abs() < 14.0 {
                    self.a.out = true;
                    self.say("Pssssst! I went out...", 2.4);
                    self.cmds.push(Cmd::Hit);
                    let (ax, ay) = (self.a.x, self.a.y);
                    for _ in 0..14 {
                        let (a, b) = (self.r(), self.r());
                        self.part(ax, ay - 6.0, (a - 0.5) * 40.0, -30.0 - b * 50.0, 1.1, "#c8c8d8");
                    }
                }
            }
            // burnt out from under it, the menorah drops to whatever's below
            let (mx, mut my) = self.menorah;
            while my < ROWS as f32 * T && !solid(self.map.at(mx, my + 1.0)) && self.map.at(mx, my + 1.0) != b'=' {
                my += T;
            }
            self.menorah.1 = my;
            if self.a.out && (self.a.x - mx).abs() < 26.0 && self.a.y > my - 34.0 && self.a.y < my + 8.0 {
                self.a.out = false;
                self.a.cool = 0.3;
                self.say("Candles! I'm back!", 2.4);
                self.cmds.push(Cmd::Hit);
                let (ax, ay) = (self.a.x, self.a.y);
                for i in 0..16 {
                    let (a, b) = (self.r(), self.r());
                    self.part(ax, ay - 6.0, (a - 0.5) * 90.0, -b * 110.0, 0.8, if i % 2 == 1 { "#ffb53a" } else { "#fff3c0" });
                }
            }
        }
        // what kills you: hot ash, hot tea, hot soup; what pops you: burning things, a flaring burner
        if self.scorched() && self.sizzle <= 0.45 {
            self.sizzle();
        }
        let (px, py) = (self.p.x, self.p.y);
        if self.map.at(px, py + 1.0) == b'~' || self.map.at(px - 5.0, py + 1.0) == b'~' || self.map.at(px + 5.0, py + 1.0) == b'~' || py > ROWS as f32 * T {
            return self.die(false, &mut cx.events);
        }
        let flare = self.burners.iter().any(|b| b.on && self.p.overlaps(b.x - 5.0, b.x + 5.0, b.y - 18.0, b.y));
        if flare && self.sizzle <= 0.45 {
            self.sizzle();
        }
        if self.teapots.iter().any(|tp| tp.on && self.p.overlaps(tp.x - 3.0, tp.x + 3.0, tp.y, tp.bottom)) {
            return self.die(false, &mut cx.events);
        }
        if self.pots.iter().any(|p| p.zone.is_some_and(|z| self.p.overlaps(z.0, z.1, p.y - 6.0, p.y + 2.0))) {
            return self.die(false, &mut cx.events);
        }
        // singed drops fly off you: catch them before they fade
        let mut caught = Vec::new();
        for d in &mut self.loose {
            d.t -= dt;
            d.vy = (d.vy + 900.0 * dt).min(300.0);
            let ny = d.y + d.vy * dt;
            let below = self.map.at(d.x, ny + 4.0);
            if d.vy > 0.0 && (solid(below) || below == b'r' || below == b'=') {
                d.vy = 0.0;
                d.vx = 0.0;
            } else {
                d.y = ny;
            }
            let nx = d.x + d.vx * dt;
            if !solid(self.map.at(nx, d.y)) {
                d.x = nx;
            } else {
                d.vx = -d.vx * 0.5;
            }
            if d.t < 4.2 && (d.x - self.p.x).abs() < 10.0 && (d.y - (self.p.y - 6.0)).abs() < 12.0 {
                d.t = 0.0;
                caught.push((d.x, d.y));
            }
        }
        self.loose.retain(|d| d.t > 0.0);
        let mut got = caught;
        for d in &mut self.drops {
            if !d.got && (d.x - self.p.x).abs() < 10.0 && (d.y - (self.p.y - 6.0)).abs() < 11.0 {
                d.got = true;
                got.push((d.x, d.y));
            }
        }
        for (x, y) in got {
            self.drops_got += 1;
            self.part(x, y, 0.0, -40.0, 0.3, "#ffd36b");
        }
        let g = self.gelt.clone();
        if !g.got && (g.x - self.p.x).abs() < 12.0 && (g.y - (self.p.y - 6.0)).abs() < 12.0 {
            self.gelt.got = true;
            self.got_gelt = true;
            self.cmds.push(Cmd::Hit);
            self.say("Golden gelt!", 2.0);
            for i in 0..16 {
                let (a, b) = (self.r(), self.r());
                self.part(g.x, g.y, (a - 0.5) * 120.0, -b * 120.0, 0.8, if i % 2 == 1 { "#ffd700" } else { "#fff6c0" });
            }
        }
        for i in 0..self.buckets.len() {
            let b = &self.buckets[i];
            if (b.x - self.p.x).abs() < 14.0 && (b.y - self.p.y).abs() < 20.0 && self.check.0 != b.x {
                self.check = (b.x, b.y, self.a.out);
                self.burnt.clear();
                self.buckets[i].flare = self.t;
                self.cmds.push(Cmd::Hit);
                cx.events.push(LevelEvent::Checkpoint);
            }
        }
        // the attic: the shout chorus
        if !self.shout && self.p.y < 21.0 * T {
            self.shout = true;
            self.cmds.push(Cmd::Shout);
        }
        // the menorah on the roof, once Aish is up top
        if self.a.settled {
            self.pan_t += dt;
        }
        if self.a.settled && self.pan_t > 1.2 {
            self.state = State::Won;
            self.win_t = 0.0;
            self.cmds.push(Cmd::Hit);
            self.cmds.push(Cmd::End);
            self.say("Chanukah sameach!", 3.0);
            for i in 0..30 {
                let (a, b, cc) = (self.r(), self.r(), self.r());
                self.part(GOAL.0 + (a - 0.5) * 60.0, GOAL.1 - 40.0, (b - 0.5) * 120.0, -60.0 - cc * 120.0, 1.2, if i % 2 == 1 { "#ffcf55" } else { "#fff3c0" });
            }
        }
    }
}

impl Level for FireLevel {
    fn bpm(&self) -> f64 {
        140.0
    }

    fn start_music(&mut self, music: &mut Music) {
        let seed = crate::audio::seed();
        music.start(move |rate| latka::fire::Band::new(rate, seed, true).ok());
        if self.heat > 0 {
            let h = self.heat;
            music.send(move |b: &mut latka::fire::Band| b.set_heat(h));
        }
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
        self.prev = [self.p.x, self.p.y, self.a.x, self.a.y, self.cam, self.cam_y];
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
                self.update_aish(dt);
                self.flush(cx.music);
                return;
            }
            State::Play => {}
        }
        self.play(cx, dt);
        // camera
        let target = self.p.x - W as f32 / 2.0;
        self.cam += (target - self.cam) * (dt * 6.0).min(1.0);
        self.cam = self.cam.clamp(0.0, COLS as f32 * T - W as f32);
        let ty = self.p.y - H as f32 * 0.58;
        self.cam_y += (ty - self.cam_y) * (dt * if self.p.vy < -200.0 { 8.0 } else { 5.0 }).min(1.0);
        self.cam_y = self.cam_y.clamp(0.0, ROWS as f32 * T - H as f32);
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
    //! The JS's bot (`t_climb.js`, routes `sc` and `smg`) on the port, with a fake clock at 140.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: FireLevel,
        t: f64,
        pad: Pad,
        log: Vec<String>,
    }

    impl Bot {
        fn new() -> Self {
            let mut l = FireLevel::new();
            l.state = State::Play;
            Bot { l, t: 0.0, pad: Pad::default(), log: Vec::new() }
        }
        fn heard(&self) -> Heard {
            Heard::fake(self.t, 140.0)
        }
        /// The JS bot's frame: four steps of 1/120 s.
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
                self.log.push(format!("died at {w}"));
            }
        }
        fn col(&self) -> f32 {
            self.l.p.x / T
        }
        fn row(&self) -> f32 {
            self.l.p.y / T
        }
        fn sizzling(&self) -> bool {
            self.l.sizzle > 0.0
        }
        fn tile(&self, y: f32, x: f32) -> u8 {
            let (r, c) = ((y / T).floor() as i32, (x / T).floor() as i32);
            if r < 0 || r >= ROWS as i32 || c < 0 || c >= COLS as i32 {
                return 0;
            }
            self.l.map.0[r as usize][c as usize]
        }
        fn note(&mut self, m: &str) {
            let w = self.where_();
            self.log.push(format!("{:.1}s {m} | {w}", self.t));
        }
        fn where_(&self) -> String {
            format!("col {:.2} row {:.2} drops {} deaths {} aish out {}", self.col(), self.row(), self.l.drops_got, self.l.deaths, self.l.a.out)
        }
        fn hold(&mut self, pad: Pad, n: usize) {
            self.pad = pad;
            for _ in 0..n {
                self.frame();
            }
        }
        /// Run to column c; hop when blocked by stone, or anything ahead with `hop_all`.
        fn seek(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize, hop_all: bool, nohop: bool, jf: usize) -> bool {
            let mut hop: i32 = -10;
            for i in 0..max {
                if cond(self) {
                    return true;
                }
                let dx = c * T + 8.0 - self.l.p.x;
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                let dir = if self.pad.r { 1.0 } else if self.pad.l { -1.0 } else { 0.0 };
                let (px, py) = (self.l.p.x, self.l.p.y);
                let ahead = self.tile(py - 4.0, px + dir * 9.0);
                let mut want = dir != 0.0 && self.l.p.ground && self.l.p.vx.abs() < 1.0 && (ahead == b'#' || ahead == b'B');
                let near = self.tile(py - 4.0, px + dir * 14.0);
                if hop_all && dir != 0.0 && self.l.p.ground && near != 0 && near != b' ' && near != b'B' {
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
        fn go(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize) -> bool {
            self.seek(c, cond, max, false, false, 0)
        }
        fn go_hop(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize) -> bool {
            self.seek(c, cond, max, true, false, 0)
        }
        fn wait(&mut self, cond: impl Fn(&Self) -> bool, max: usize) -> bool {
            self.pad = Pad::default();
            for _ in 0..max {
                if cond(self) {
                    return true;
                }
                self.frame();
            }
            self.note("wait timeout");
            false
        }
        fn jump_to(&mut self, c: f32, cond: impl Fn(&Self) -> bool, max: usize, jf: usize) -> bool {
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
        /// Steer for column `c` (`c_of` may move it) until grounded on a row that `ok` likes.
        fn ride(&mut self, c_of: impl Fn(&Self) -> f32, ok: impl Fn(f32) -> bool) {
            for _ in 0..200 {
                if self.l.p.ground && ok(self.row()) {
                    break;
                }
                let dx = c_of(self) * T - self.l.p.x;
                self.pad.r = dx > 3.0;
                self.pad.l = dx < -3.0;
                self.frame();
            }
        }
        fn tea_safe(&self, ph: i64, ahead: f64) -> bool {
            let b = self.heard().beat + ahead;
            let bt = b.floor() as i64;
            let fr = b - bt as f64;
            !(bt.rem_euclid(2) == ph && fr < 0.95) && !((bt + 1).rem_euclid(2) == ph && fr > 0.85)
        }

        fn climb(&mut self, route: &str) {
            let r: Vec<char> = format!("{route:x<4}").chars().collect();
            self.hold(Pad::default(), 4);
            // the cellar: over the crates to the coal under the trapdoor
            self.go_hop(28.0, |b| b.col() > 27.8, 600);
            self.note("cellar crates");
            self.go(31.2, |b| b.col() > 31.0, 100);
            self.hold(Pad::default(), 10);
            self.go(30.5, |b| (b.col() - 30.5).abs() < 0.3, 100);
            self.wait(|b| b.sizzling(), 240);
            self.note("cellar coal pop");
            self.ride(|_| 31.0, |row| row < 47.0);
            self.note("kitchen?");
            if r[0] == 's' {
                // the stove pops you onto the shelf
                self.go_hop(27.0, |b| b.col() < 27.3 && b.l.p.ground && b.row() < 40.1, 200);
                self.note("on the counter");
                for _ in 0..200 {
                    if self.sizzling() {
                        break;
                    }
                    let dx = 25.5 * T - self.l.p.x;
                    self.pad = Pad { l: dx < -3.0, r: dx > 3.0, ..Pad::default() };
                    self.frame();
                }
                self.ride(|_| 20.0, |row| row < 39.0);
                self.note("shelf?");
                self.go(10.7, |b| b.col() < 11.4, 300);
                self.wait(|b| b.tea_safe(0, 0.3), 120);
                self.jump_to(4.5, |b| b.l.p.ground && b.col() < 6.5 || b.sizzling(), 80, 14);
                self.note("cupboard");
            } else {
                self.go_hop(21.0, |b| b.col() < 21.2, 400);
                self.note("over the counter");
                self.go(17.0, |b| b.col() < 17.2, 200);
                self.jump_to(13.0, |b| b.l.p.ground && b.col() < 13.5, 80, 14);
                self.note("over the pot");
                self.go(10.9, |b| b.col() < 11.6, 200);
                self.wait(|b| b.tea_safe(0, 0.3), 120);
                self.go(5.6, |b| b.sizzling(), 300);
                self.note("cupboard");
            }
            self.wait(|b| b.sizzling(), 300);
            self.ride(|_| 5.0, |row| row < 35.0);
            self.note("living room?");
            if r[1] == 'm' {
                // burn the bookcase, pop onto the mantel
                self.wait(|b| !b.sizzling(), 60);
                self.go(9.5, |b| b.sizzling(), 300);
                self.note("bookcase pop");
                self.ride(|_| 13.0, |row| row < 33.0);
                self.note("mantel?");
                self.go(30.0, |b| b.col() > 29.6, 300);
            } else {
                // hop the coal stones over the ash
                self.go(7.2, |b| b.col() > 7.1, 200);
                self.jump_to(11.0, |b| b.l.p.ground && b.col() > 10.5, 60, 20);
                self.go(11.7, |b| b.col() > 12.1, 60);
                for c in [14.5, 17.5, 20.5, 23.5, 26.5] {
                    self.jump_to(c, move |b| b.l.p.ground && b.col() > c - 0.3, 80, 14);
                    self.note(&format!("stone {c}"));
                }
                self.jump_to(29.5, |b| b.l.p.ground && b.col() > 29.3, 80, 14);
                self.note("off the stones");
            }
            if r[2] == 'g' {
                // the secret: pop off the coal onto the corner ledge, burn the little door
                self.wait(|b| !b.sizzling(), 60);
                self.go(36.0, |b| b.sizzling(), 300);
                self.ride(|_| 36.5, |row| row < 31.0);
                self.note("ledge?");
                self.go(37.6, |b| b.l.got_gelt, 200);
                self.wait(|b| b.l.got_gelt, 120);
                self.note("gelt");
                self.go(34.8, |b| b.l.p.ground && b.col() < 35.6, 200);
            }
            if self.row() > 28.0 {
                self.wait(|b| !b.sizzling(), 60);
                self.go(33.5, |b| b.sizzling(), 300);
            }
            self.ride(|_| 34.0, |row| row < 28.0);
            self.note("bedroom?");
            self.go(22.5, |b| b.col() < 23.2, 300);
            self.note("under the beam");
            self.go_hop(16.5, |b| b.l.p.ground && b.row() < 25.1, 200);
            self.note("bed");
            self.go_hop(12.2, |b| b.l.p.ground && b.row() < 24.1 && b.col() < 12.9, 200);
            self.note("wardrobe");
            self.jump_to(8.0, |b| b.l.p.ground && b.row() < 23.1, 80, 14);
            self.note("sill");
            self.go(4.5, |b| b.col() < 5.2 || b.sizzling(), 100);
            self.note("menorah");
            self.wait(|b| b.sizzling(), 200);
            self.ride(|_| 4.5, |row| row < 21.0);
            self.note("attic?");
            self.go_hop(11.0, |b| b.col() > 11.3, 300);
            self.wait(|b| b.tea_safe(0, 1.9) && b.tea_safe(0, 2.2), 120);
            self.go_hop(16.1, |b| b.col() > 16.4 && b.l.p.ground, 200);
            self.wait(|b| b.tea_safe(0, 0.3) && b.tea_safe(0, 0.55), 80);
            self.note("kettle timed");
            self.go_hop(33.0, |b| b.col() > 33.3, 300);
            self.note("chimney");
            self.wait(|b| !b.sizzling(), 60);
            self.go(34.0, |b| b.sizzling(), 300);
            self.ride(|_| 33.5, |row| row < 19.0);
            self.note("chimney ledge?");
            self.wait(|b| !b.sizzling(), 60);
            self.go(35.0, |b| b.sizzling(), 300);
            self.note("top pop");
            self.ride(|b| if b.l.p.y < 9.0 * T { 29.0 } else { 35.0 }, |row| row < 13.1);
            self.note("roof?");
            self.go(14.0, |b| b.l.state == State::Won, 400);
            self.note("end");
        }
    }

    fn climb(route: &str) -> Bot {
        let mut b = Bot::new();
        b.climb(route);
        b
    }

    #[test]
    fn climbs_by_the_stove_and_the_coal_stones() {
        let b = climb("sc");
        assert!(b.l.state == State::Won, "{}", b.log.join("\n"));
        assert_eq!(b.l.deaths, 0, "{}", b.log.join("\n"));
    }

    #[test]
    fn climbs_by_the_stove_and_the_mantel_with_the_gelt() {
        let b = climb("smg");
        assert!(b.l.state == State::Won, "{}", b.log.join("\n"));
        assert!(b.l.got_gelt, "{}", b.log.join("\n"));
        assert_eq!(b.l.deaths, 0, "{}", b.log.join("\n"));
    }

    #[test]
    fn climbs_by_the_floor() {
        let b = climb("fc");
        assert!(b.l.state == State::Won, "{}", b.log.join("\n"));
    }
}
