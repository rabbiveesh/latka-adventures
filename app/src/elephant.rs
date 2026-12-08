//! The Battle, ported from `levels/elephant.js`: the last level. The latke rides Pilpel the
//! elephant (the buddy, found at the start) as a Maccabee, a whole crowd of Maccabees running
//! behind. Pilpel can't jump (that's the joke) but he tramples: Yavanim come in squads and go
//! flying like bowling pins. A phalanx needs a CHARGE (keep walking and he speeds up) or his trunk
//! (Space: a trumpet blast, a water spray for the fire pots, a toss for one Yavan in reach).
//! Squads come from behind too: "BEHIND YOU!" and Pilpel's slow comic U-turn. Arrows rain on ONE:
//! ears up (Down). Then their war elephant, a shoving match on the beat.
//!   camp -> FORK 1: charge-leap the gap onto the rampart, or the ditch -> FORK 2: charge the gate,
//!   or hop off at the drain and open it from inside -> the courtyard -> the field.
//!
//! Pilpel has his own body (40x30, steps up a tile, leaps off an edge at a charge), as in the JS;
//! the latke on foot (the drain) is the usual latke on Nat Han's tile physics.

use std::collections::HashSet;

use crate::audio::{Music, Tune};
use crate::canvas::{W, c};
use crate::latke::{Btn, Controls, Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Part, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 240;
pub(crate) const ROWS: usize = 14;
pub(crate) const GY: i32 = 9;
pub(crate) const GAP0: i32 = 73;
pub(crate) const DECK0: i32 = 78;
pub(crate) const DECK1: i32 = 94;
pub(crate) const GATE: i32 = 124;
pub(crate) const GRATE: i32 = 110;
pub(crate) const EW: f32 = 40.0;
pub(crate) const EH: f32 = 30.0;
const WALK: f32 = 72.0;
const CHARGE: f32 = 128.0;
const EARS: f32 = 40.0;
const PILPEL_HOME: f32 = 12.0 * T + 8.0;
const GYP: f32 = GY as f32 * T;

impl Tune for latka::elephant::Band {
    fn fill(&mut self, l: &mut [f32], r: &mut [f32]) {
        latka::elephant::Band::fill(self, l, r)
    }
    fn clock(&self) -> Vec<f64> {
        latka::elephant::Band::clock(self)
    }
    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Solid to Pilpel (the drain's grate holds him).
pub(crate) fn solid_e(ch: u8) -> bool {
    matches!(ch, b'#' | b'w' | b'g' | b'd' | b'=')
}

/// Solid to the latke (he slips through the grate).
pub(crate) fn solid_l(ch: u8) -> bool {
    matches!(ch, b'#' | b'w' | b'g' | b'=')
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
        if solid_l(self.0[row][col]) { Tile::Solid } else { Tile::Empty }
    }
}

impl Map {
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
    /// The JS's `tileAt`: below the map is ground, off its sides is air.
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        let (x, y) = ((px / T).floor() as i32, (py / T).floor() as i32);
        if x < 0 || x >= COLS as i32 || y < 0 || y >= ROWS as i32 {
            return if y >= ROWS as i32 { b'#' } else { b' ' };
        }
        self.0[y as usize][x as usize]
    }
    /// A box (feet at x, y; w wide, h tall) overlaps a tile that's `solid`.
    fn hits(&self, x: f32, y: f32, w: f32, h: f32, solid: fn(u8) -> bool) -> bool {
        let (ty0, ty1) = (((y - h) / T).floor() as i32, ((y - 0.01) / T).floor() as i32);
        let (tx0, tx1) = (((x - w / 2.0) / T).floor() as i32, ((x + w / 2.0 - 0.01) / T).floor() as i32);
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if solid(self.at(tx as f32 * T + 1.0, ty as f32 * T + 1.0)) {
                    return true;
                }
            }
        }
        false
    }
    /// The top of the first solid (to Pilpel) tile at or under y-4 in x's column.
    pub(crate) fn floor_below(&self, x: f32, y: f32) -> f32 {
        let col = (x / T).floor() as i32;
        let from = (((y - 4.0) / T).floor() as i32).max(0);
        for ty in from..ROWS as i32 {
            let ch = if col >= 0 && (col as usize) < COLS { self.0[ty as usize][col as usize] } else { b' ' };
            if solid_e(ch) {
                return ty as f32 * T;
            }
        }
        ROWS as f32 * T
    }
}

pub(crate) struct Thing {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
}

pub(crate) struct Pot {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) lit: bool,
    pub(crate) steam: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Walk,
    Shield,
    Archer,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum YState {
    Idle,
    Walk,
    Flee,
    Fly,
    Gone,
}

pub(crate) struct Yavan {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vx: f32,
    vy: f32,
    pub(crate) rot: f32,
    vr: f32,
    pub(crate) st: YState,
    g: usize,
    pub(crate) kind: Kind,
    pub(crate) t: f32,
    pub(crate) face: f32,
}

pub(crate) struct Group {
    pub(crate) ids: Vec<usize>,
    kind: Kind,
    pub(crate) behind: bool,
    trigger: Option<f32>,
    inside: bool,
    home: Vec<f32>,
    pub(crate) beaten: bool,
    first_fly: f32,
    row: i32,
    pub(crate) armed: bool,
}

/// Pilpel.
pub(crate) struct Pilpel {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    vy: f32,
    pub(crate) face: f32,
    pub(crate) turn: f32,
    turn_to: f32,
    pub(crate) run: f32,
    pub(crate) ground: bool,
    was_ground: bool,
    pub(crate) ears: bool,
    pub(crate) found: bool,
    pub(crate) trunk: f32,
    cool: f32,
    stagger: f32,
    pub(crate) hop: f32,
    fall_from: f32,
    auto: Option<f32>,
    waiting: bool,
}

pub(crate) struct Maccabee {
    pub(crate) x: f32,
    pub(crate) y: f32,
    vy: f32,
    hop: f32,
    pub(crate) t: f32,
    pub(crate) face: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum WState {
    Hidden,
    March,
    Shove,
    Topple,
}

/// Their war elephant.
pub(crate) struct War {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) st: WState,
    pub(crate) meter: f32,
    pub(crate) t: f32,
    pub(crate) shove: f32,
    last_beat: f64,
    used: f64,
    pub(crate) stomp: f32,
    pub(crate) rot: f32,
    base: f32,
    pub(crate) riders: bool,
    big: bool,
}

pub(crate) struct Volley {
    pub(crate) fly: bool,
    pub(crate) aim: f32,
    pub(crate) land: f64,
    last: f64,
    n: u32,
}

pub(crate) struct Arrow {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) t: f32,
}

pub(crate) struct Shield {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) rot: f32,
}

pub(crate) struct Big {
    pub(crate) text: &'static str,
    pub(crate) t: f32,
    pub(crate) long: bool,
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

pub struct ElephantLevel {
    pub(crate) map: Map,
    pub(crate) drops: Vec<Thing>,
    /// Banners (checkpoints): x, the floor under them.
    pub(crate) banners: Vec<(f32, f32)>,
    pub(crate) pots: Vec<Pot>,
    pub(crate) gold: Thing,
    pub(crate) posts: Vec<i32>,
    pub(crate) yav: Vec<Yavan>,
    pub(crate) groups: Vec<Group>,
    volleys: [(i32, i32, usize); 2],
    /// The war elephant's two riders (in `yav`, gone till they're thrown).
    riders_at: usize,
    pub(crate) we: War,
    pub(crate) e: Pilpel,
    pub(crate) p: Latke,
    pub(crate) riding: bool,
    mount_cool: f32,
    c_held: bool,
    d_held: bool,
    u_held: bool,
    pub(crate) crowd: Vec<Maccabee>,
    pub(crate) lever: (f32, bool),
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) got_gold: bool,
    pub(crate) scattered: u32,
    pub(crate) strikes: u32,
    pub(crate) beaten: u32,
    pub(crate) inside: bool,
    pub(crate) route: String,
    shout: bool,
    pub(crate) check: f32,
    pub(crate) cam: f32,
    pub(crate) flash: f32,
    pub(crate) shake: f32,
    pub(crate) parts: Vec<Part>,
    pub(crate) win_t: f32,
    heat: u32,
    said: HashSet<&'static str>,
    pub(crate) big: Big,
    pub(crate) saying: (String, f32, usize),
    pub(crate) volley: Volley,
    pub(crate) arrows: Vec<Arrow>,
    pub(crate) shields: Vec<Shield>,
    /// The clock's position in beats, and the beat's fraction (for the drawing).
    pub(crate) pos: f64,
    pub(crate) beat_frac: f32,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    pub(crate) why: String,
    /// Pilpel x, y, the latke x, y, the camera, before the last step.
    pub(crate) prev: [f32; 5],
    pub(crate) prev_yav: Vec<(f32, f32)>,
    pub(crate) prev_crowd: Vec<(f32, f32)>,
}

impl ElephantLevel {
    pub fn new() -> Self {
        let mut m = Map(vec![vec![b' '; COLS]; ROWS]);
        let mut drops = Vec::new();
        let mut banners = Vec::new();
        let mut pots = Vec::new();
        let mut posts = Vec::new();
        let mut yav: Vec<Yavan> = Vec::new();
        let mut groups: Vec<Group> = Vec::new();
        let drop_ = |d: &mut Vec<Thing>, x: f32, y: i32| d.push(Thing { x: x * T + 8.0, y: y as f32 * T + 8.0, got: false });
        let pot = |p: &mut Vec<Pot>, x: i32, row: i32| p.push(Pot { x: x as f32 * T + 8.0, y: row as f32 * T, lit: true, steam: 0.0 });
        let mut squad = |cols: &[f32], row: i32, kind: Kind, behind: bool, trigger: Option<f32>, inside: bool| {
            let g = groups.len();
            let mut gr = Group { ids: Vec::new(), kind, behind, trigger, inside, home: Vec::new(), beaten: false, first_fly: -1.0, row, armed: false };
            for &c in cols {
                gr.ids.push(yav.len());
                gr.home.push(c * T + 8.0);
                yav.push(Yavan { x: c * T + 8.0, y: row as f32 * T, vx: 0.0, vy: 0.0, rot: 0.0, vr: 0.0, st: YState::Idle, g, kind, t: 0.0, face: -1.0 });
            }
            groups.push(gr);
            g
        };
        let mut banner_x = Vec::new();
        // the camp: Pilpel, the crowd, the first squads (teach)
        m.bx(0, 72, GY, ROWS as i32 - 1, b'#');
        m.bx(0, 0, 0, GY - 1, b'#');
        banner_x.push(3);
        let mut x = 15;
        while x <= 27 {
            drop_(&mut drops, x as f32, 6);
            x += 2;
        }
        squad(&[30.0, 31.0, 32.0], GY, Kind::Walk, false, None, false);
        squad(&[42.0, 43.0, 44.0, 45.0], GY, Kind::Walk, false, None, false);
        for x in [35.0, 38.0, 47.0, 50.0] {
            drop_(&mut drops, x, 6);
        }
        squad(&[55.0, 55.6, 56.2, 56.8], GY, Kind::Shield, false, None, false);
        banner_x.push(58);
        squad(&[47.0, 47.7, 48.4], GY, Kind::Walk, true, Some(59.0), false);
        pot(&mut pots, 62, GY);
        pot(&mut pots, 65, GY);
        for x in [60.0, 63.5, 67.0] {
            drop_(&mut drops, x, 6);
        }
        banner_x.push(68);
        // FORK 1: the gap
        m.bx(GAP0, 97, GY, 12, b' ');
        m.bx(GAP0, 97, 13, 13, b'#');
        m.bx(DECK0, DECK1, GY, GY, b'=');
        let mut x = DECK0 + 1;
        while x <= DECK1 {
            posts.push(x);
            x += 4;
        }
        for x in [74.0, 75.5, 77.0] {
            drop_(&mut drops, x, 5);
        }
        let mut x = 80;
        while x <= 90 {
            drop_(&mut drops, x as f32, 6);
            x += 2;
        }
        let deck_archers = squad(&[92.0, 93.0], GY, Kind::Archer, false, None, false);
        pot(&mut pots, 82, 13);
        pot(&mut pots, 90, 13);
        squad(&[74.0, 74.7, 75.4], 13, Kind::Walk, true, Some(85.0), false);
        for x in [79.0, 86.0, 94.0] {
            drop_(&mut drops, x, 10);
        }
        m.bx(98, 100, 13, 13, b'#');
        m.set(98, 12, b'#');
        m.bx(99, 99, 11, 12, b'#');
        m.bx(100, 100, 10, 12, b'#');
        // (the JS stops the ground at 215, leaving the field's last screen over the void)
        m.bx(101, COLS as i32 - 1, GY, ROWS as i32 - 1, b'#');
        banner_x.push(103);
        // FORK 2: the fort
        squad(&[116.0, 117.0, 118.0], GY, Kind::Walk, false, None, false);
        m.bx(GATE, GATE + 1, 2, 5, b'w');
        m.bx(GATE, GATE + 1, 6, 8, b'g');
        m.bx(104, 130, 10, 12, b' ');
        m.set(GRATE, GY, b'd');
        m.set(GRATE + 1, GY, b'd');
        m.set(107, 12, b'#');
        m.set(115, 12, b'#');
        m.bx(120, 121, 12, 12, b'#');
        m.bx(127, 127, 9, 12, b' ');
        m.bx(128, 128, 9, 10, b' ');
        m.bx(128, 128, 11, 12, b'#');
        m.bx(129, 130, 10, 12, b'#');
        let gold = Thing { x: 105.0 * T + 8.0, y: 13.0 * T, got: false };
        for x in [113.0, 117.0, 123.0, 125.5] {
            drop_(&mut drops, x, 12);
        }
        // the courtyard: all of it at once
        banner_x.push(134);
        squad(&[146.0, 147.0, 148.0, 149.0, 150.0], GY, Kind::Walk, false, None, true);
        squad(&[156.0, 156.6, 157.2, 157.8, 158.4], GY, Kind::Shield, false, None, true);
        squad(&[139.0, 139.7, 140.4], GY, Kind::Walk, true, Some(153.0), true);
        pot(&mut pots, 162, GY);
        for x in [137.0, 141.0, 144.0, 152.0, 160.0, 165.0] {
            drop_(&mut drops, x, 6);
        }
        m.bx(167, 168, 2, 5, b'w');
        // the field
        banner_x.push(172);
        for x in [175.0, 178.0, 181.0, 184.0, 187.0] {
            drop_(&mut drops, x, 6);
        }
        let field_archers = squad(&[191.0, 192.0, 193.0], GY, Kind::Archer, false, None, false);
        squad(&[199.0, 200.0, 201.0, 202.0, 203.0], GY, Kind::Walk, false, None, false);
        squad(&[209.0, 209.6, 210.2, 210.8], GY, Kind::Shield, false, None, false);
        banner_x.push(205);
        m.bx(239, 239, 0, GY - 1, b'#');
        let riders_at = yav.len();
        for _ in 0..2 {
            yav.push(Yavan { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, rot: 0.0, vr: 0.0, st: YState::Gone, g: 0, kind: Kind::Walk, t: 0.0, face: 1.0 });
        }
        for bx in banner_x {
            let x = bx as f32 * T + 8.0;
            banners.push((x, m.floor_below(x, 6.0 * T)));
        }
        let mut rng = Rng(0x0e1e_9a47);
        let crowd: Vec<Maccabee> = (0..7).map(|i| Maccabee { x: (1.6 + i as f32 * 0.75) * T, y: GYP, vy: 0.0, hop: 0.0, t: rng.f() * 6.0, face: 1.0 }).collect();
        let p = Latke::new(6.0 * T + 8.0, GYP);
        let (px, py) = (p.x, p.y);
        let prev_yav = yav.iter().map(|y| (y.x, y.y)).collect();
        let prev_crowd = crowd.iter().map(|c| (c.x, c.y)).collect();
        ElephantLevel {
            map: m,
            drops,
            banners,
            pots,
            gold,
            posts,
            yav,
            groups,
            volleys: [(DECK0 - 1, DECK1 + 1, deck_archers), (175, 193, field_archers)],
            riders_at,
            we: War { x: 214.0 * T, y: GYP, st: WState::Hidden, meter: 0.0, t: 0.0, shove: 0.0, last_beat: -1.0, used: -1.0, stomp: 0.0, rot: 0.0, base: 0.0, riders: false, big: false },
            e: Pilpel { x: PILPEL_HOME, y: GYP, vx: 0.0, vy: 0.0, face: 1.0, turn: 0.0, turn_to: 1.0, run: 0.0, ground: true, was_ground: true, ears: false, found: false, trunk: 0.0, cool: 0.0, stagger: 0.0, hop: 0.0, fall_from: GYP, auto: None, waiting: false },
            p,
            riding: false,
            mount_cool: 0.0,
            c_held: false,
            d_held: false,
            u_held: false,
            crowd,
            lever: (131.0 * T + 8.0, false),
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            got_gold: false,
            scattered: 0,
            strikes: 0,
            beaten: 0,
            inside: false,
            route: String::new(),
            shout: false,
            check: 3.0 * T + 8.0,
            cam: 0.0,
            flash: 0.0,
            shake: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            heat: 0,
            said: HashSet::new(),
            big: Big { text: "", t: 9.0, long: false },
            saying: (String::new(), 0.0, 0),
            volley: Volley { fly: false, aim: 0.0, land: 0.0, last: -1.0, n: 0 },
            arrows: Vec::new(),
            shields: Vec::new(),
            pos: 0.0,
            beat_frac: 0.0,
            rng,
            feel: Feel { run: 100.0, ..Feel::default() },
            cmds: Vec::new(),
            why: String::new(),
            prev: [PILPEL_HOME, GYP, px, py, 0.0],
            prev_yav,
            prev_crowd,
        }
    }

    fn say(&mut self, text: &str, secs: f32, who: usize) {
        self.saying = (text.to_string(), secs, who);
    }

    fn once(&mut self, key: &'static str, text: &str, secs: f32, who: usize) {
        if self.said.insert(key) {
            self.say(text, secs, who);
        }
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, cols: &[&str], sp: f32, up: f32, life: f32) {
        for i in 0..n {
            let (a, b) = (self.rng.f(), self.rng.f());
            self.parts.push(Part { x, y, vx: (a - 0.5) * sp, vy: -b * up, t: life, c: c(cols[i % cols.len()]) });
        }
    }

    fn pop(&mut self, x: f32, y: f32, col: &str) {
        for _ in 0..5 {
            let (a, b) = (self.rng.f(), self.rng.f());
            self.parts.push(Part { x, y, vx: (a - 0.5) * 50.0, vy: -30.0 - b * 40.0, t: 0.4, c: c(col) });
        }
    }

    /// Where the rider is (riding: on Pilpel's back).
    pub(crate) fn rider(&self) -> (f32, f32) {
        if self.riding { (self.e.x, self.e.y - EH - 4.0) } else { (self.p.x, self.p.y - 6.0) }
    }

    fn die(&mut self, why: &str, events: &mut Vec<LevelEvent>) {
        if self.state != State::Play {
            return;
        }
        self.deaths += 1;
        self.why = format!("{why} at {:.1},{:.1}", self.e.x / T, self.e.y / T);
        if why != "restart" {
            events.push(LevelEvent::Died);
        }
        let (rx, ry) = self.rider();
        self.burst(rx, ry, 18, &["#e8d8a8", "#d9a441"], 120.0, 120.0, 0.7);
        let on_foot = !self.riding && self.e.found;
        if on_foot {
            let (x, y) = (self.e.x, self.e.y);
            self.p.put(x, y);
        } else {
            let e = &mut self.e;
            e.x = self.check;
            e.y = self.map.floor_below(self.check, 6.0 * T);
            e.vx = 0.0;
            e.vy = 0.0;
            e.face = 1.0;
            e.turn = 0.0;
            e.run = 0.0;
            e.ears = false;
            e.stagger = 0.0;
        }
        // the squads from behind wait for you again; whatever's still standing goes back home
        for gr in &mut self.groups {
            if gr.beaten {
                continue;
            }
            for (k, &id) in gr.ids.iter().enumerate() {
                let y = &mut self.yav[id];
                if matches!(y.st, YState::Walk | YState::Idle) {
                    y.st = YState::Idle;
                    y.x = gr.home[k];
                    y.y = gr.row as f32 * T;
                }
            }
            if gr.behind {
                gr.armed = false;
            }
        }
        self.volley.fly = false;
        self.arrows.clear();
        self.flash = 0.3;
        let odd = self.deaths % 2 == 1;
        match why {
            "arrows" => self.say(if odd { "Ouch! EARS UP, Pilpel!" } else { "Ears up for the arrows! (v)" }, 2.0, 0),
            "poked" => self.say(if odd { "Turn and face them!" } else { "From BEHIND! Turn round!" }, 2.0, 0),
            _ => {}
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
        for p in &mut self.pots {
            p.steam = (p.steam - dt).max(0.0);
        }
    }

    fn update_crowd(&mut self, dt: f32) {
        // the Maccabees run behind Pilpel; with a squad behind, they hide on his other side
        let threat = self.groups.iter().find(|g| g.behind && g.armed && !g.beaten).map(|g| self.yav[g.ids[0]].x);
        let e = &self.e;
        let side = match threat {
            Some(tx) => {
                let s = -(tx - e.x).signum();
                if tx == e.x { 1.0 } else { s }
            }
            None => -e.face,
        };
        let ending = matches!(self.state, State::Ending | State::Won);
        for i in 0..self.crowd.len() {
            let (ex, ey, eface, found) = (self.e.x, self.e.y, self.e.face, self.e.found);
            let c = &mut self.crowd[i];
            c.t += dt;
            c.hop -= dt;
            let mut tx = if !found {
                (1.6 + i as f32 * 0.75) * T
            } else if ending {
                ex + (i as f32 - 3.0) * 14.0 - 10.0
            } else {
                ex + side * (EW / 2.0 + 10.0 + i as f32 * 12.0)
            };
            if !self.riding && found && self.e.waiting {
                tx = ex - (EW / 2.0 + 10.0 + i as f32 * 12.0);
            }
            let d = tx - c.x;
            c.x += d.signum() * d.abs().min(if threat.is_some() { 190.0 } else { 150.0 } * dt);
            c.face = if d.abs() > 2.0 { d.signum() } else if found { eface } else { 1.0 };
            let fy = self.map.floor_below(c.x, c.y.min(ey) - 2.0);
            if c.y < fy {
                c.vy += 900.0 * dt;
                c.y = fy.min(c.y + c.vy * dt);
            } else {
                c.y = fy;
                c.vy = 0.0;
            }
            if c.hop > 0.0 && c.y >= fy {
                c.vy = -150.0;
                c.y -= 1.0;
            }
        }
    }

    fn crowd_cheer(&mut self) {
        for i in 0..self.crowd.len() {
            let r = self.rng.f();
            self.crowd[i].hop = 0.4 + r * 0.2;
        }
        if self.saying.1 < 0.3 {
            let n = self.beaten as usize;
            self.say(["Hooray!", "Go, Pilpel!", "Again! Again!", "Ha! Like pins!"][n % 4], 1.2, 1 + n % 5);
        }
    }

    // --- riding
    fn ride(&mut self, cx: &mut Ctx, dt: f32) {
        let pad = cx.pad;
        let ax = (pad.r as i32 - pad.l as i32) as f32;
        let e = &mut self.e;
        e.cool -= dt;
        e.trunk = (e.trunk - dt).max(0.0);
        e.stagger -= dt;
        if self.we.st == WState::Shove {
            e.ears = false;
            return;
        }
        // the U-turn: slow, and a bit of a production
        if e.turn > 0.0 {
            e.turn -= dt;
            e.vx -= e.vx.signum() * e.vx.abs().min(600.0 * dt);
            if e.turn <= 0.0 {
                e.face = e.turn_to;
            }
        } else if ax != 0.0 && ax != e.face && e.stagger <= 0.0 {
            e.turn = 0.55;
            e.turn_to = ax;
            e.run = 0.0;
            self.once("turn", "Ooooh... he's turning...", 1.4, 3);
        }
        let over = self.over_grate();
        self.e.ears = pad.d && !over;
        if pad.d && !self.d_held && over && self.e.ground {
            self.hop_off();
            self.d_held = pad.d;
            return;
        }
        self.d_held = pad.d;
        let e = &mut self.e;
        let going = ax == e.face && e.turn <= 0.0 && e.stagger <= 0.0;
        if going && e.ground && !e.ears {
            e.run += dt;
        } else if !going {
            e.run = 0.0;
        }
        let top = if e.ears { EARS } else if e.run > 0.9 { CHARGE } else { WALK };
        if going {
            let want = top * e.face;
            e.vx += (want - e.vx).signum() * (want - e.vx).abs().min(if e.run > 0.9 { 260.0 } else { 320.0 } * dt);
        } else if e.turn <= 0.0 {
            e.vx -= e.vx.signum() * e.vx.abs().min(420.0 * dt);
        }
        // Up: Pilpel tries his best
        if pad.j && !self.u_held && self.e.ground {
            self.e.vy = -70.0;
            self.e.hop = 0.3;
            self.once("hop", "Elephants don't jump!", 1.6, 2);
        }
        self.u_held = pad.j;
        if pad.c && !self.c_held && self.e.cool <= 0.0 {
            self.trunk();
        }
        self.c_held = pad.c;
    }

    fn over_grate(&self) -> bool {
        self.map.at(self.e.x, self.e.y + 2.0) == b'd' && self.e.ground
    }

    fn hop_off(&mut self) {
        self.riding = false;
        let (x, y) = (self.e.x + 2.0, self.e.y - EH);
        self.p.put(x, y);
        self.p.vy = -120.0;
        self.p.ground = false;
        self.mount_cool = 1.2;
        let e = &mut self.e;
        e.vx = 0.0;
        e.run = 0.0;
        e.ears = false;
        e.waiting = true;
        self.route.push('d');
        self.say("In you go, I'll wait!", 1.8, 2);
    }

    fn trunk(&mut self) {
        self.e.cool = 0.5;
        self.e.trunk = 0.45;
        self.cmds.push(Cmd::Hit);
        let f = self.e.face;
        let fx = self.e.x + f * EW / 2.0;
        let ey = self.e.y;
        let mut any = false;
        let mut steam = Vec::new();
        for p in &mut self.pots {
            if p.lit && (p.x - fx) * f > -6.0 && (p.x - fx) * f < 100.0 && (p.y - ey).abs() < 20.0 {
                p.lit = false;
                p.steam = 1.2;
                any = true;
                steam.push((p.x, p.y - 10.0));
            }
        }
        for (x, y) in steam {
            self.burst(x, y, 14, &["#dfe8f0", "#ffffff", "#9ab0c8"], 80.0, 120.0, 1.0);
        }
        for gi in 0..self.groups.len() {
            let gr = &self.groups[gi];
            if gr.kind != Kind::Shield || gr.beaten {
                continue;
            }
            let near = gr.ids.iter().any(|&id| {
                let y = &self.yav[id];
                y.st == YState::Idle && (y.x - fx) * f > -6.0 && (y.x - fx) * f < 110.0 && (y.y - ey).abs() < 20.0
            });
            if !near {
                continue;
            }
            // TOOOOT: the shield wall drops its shields and runs
            for k in 0..self.groups[gi].ids.len() {
                let id = self.groups[gi].ids[k];
                let (r1, r2) = (self.rng.f(), self.rng.f());
                let y = &mut self.yav[id];
                y.st = YState::Flee;
                y.vx = f * (110.0 + r1 * 50.0);
                y.t = 0.0;
                self.shields.push(Shield { x: y.x, y: y.y, rot: (r2 - 0.5) * 0.6 });
            }
            self.beat(gi, "trumpet");
            any = true;
            self.say("TOOOOOT! They dropped their shields!", 1.8, 1);
        }
        // a Yavan in reach: up he goes
        let mut best = None;
        let mut bd = 1e9;
        for (i, y) in self.yav.iter().enumerate() {
            if matches!(y.st, YState::Walk | YState::Idle) && y.kind != Kind::Shield {
                let (dx, dy) = ((y.x - fx) * f, ey - y.y);
                if dx > -8.0 && dx < 64.0 && dy > -20.0 && dy < 70.0 && dx < bd {
                    bd = dx;
                    best = Some(i);
                }
            }
        }
        if let Some(i) = best {
            self.fly(i, f, true);
            any = true;
            self.once("toss", "Over the wall with you!", 1.4, 4);
        }
        if !any {
            let y = self.e.y - EH + 4.0;
            self.burst(fx + f * 6.0, y, 6, &["#ffffff", "#cfe0ff"], 60.0, 60.0, 0.5);
        }
    }

    fn fly(&mut self, i: usize, f: f32, toss: bool) {
        let (r1, r2, r3) = (self.rng.f(), self.rng.f(), self.rng.f());
        let y = &mut self.yav[i];
        y.st = YState::Fly;
        y.t = 0.0;
        y.vx = if toss { f * (70.0 + r1 * 40.0) } else { f * (110.0 + r1 * 170.0) };
        y.vy = if toss { -430.0 } else { -(160.0 + r2 * 200.0) };
        y.vr = (r3 - 0.5) * 26.0;
        let g = y.g;
        self.scattered += 1;
        let t = self.t;
        let gr = &mut self.groups[g];
        if gr.first_fly < 0.0 {
            gr.first_fly = t;
        }
        if i < self.riders_at && gr.ids.iter().all(|&id| matches!(self.yav[id].st, YState::Fly | YState::Gone | YState::Flee)) {
            let strike = t - gr.first_fly < 1.4 && gr.ids.len() >= 3;
            self.beat(g, if strike { "strike" } else { "spare" });
        }
    }

    fn beat(&mut self, g: usize, how: &str) {
        let gr = &mut self.groups[g];
        if gr.beaten {
            return;
        }
        gr.beaten = true;
        self.beaten += 1;
        if how == "strike" || (how != "trumpet" && gr.kind == Kind::Shield) {
            self.strikes += 1;
            self.big = Big { text: "STRIKE!", t: 0.0, long: false };
            self.shake = 0.25;
            self.cmds.push(Cmd::Hit);
            self.crowd_cheer();
        } else if how == "trumpet" {
            self.crowd_cheer();
        }
    }

    // --- Pilpel's body: walls, steps (one tile), falls, the charge leap, the gate
    fn step_pilpel(&mut self, dt: f32) {
        self.e.hop -= dt;
        if self.e.trunk > 0.0 && !self.riding {
            self.e.trunk -= dt;
        }
        let mut nx = self.e.x + self.e.vx * dt;
        // a lit fire pot: Pilpel won't walk into it
        for i in 0..self.pots.len() {
            let (px, py, lit) = (self.pots[i].x, self.pots[i].y, self.pots[i].lit);
            let e = &self.e;
            if lit && (py - e.y).abs() < 12.0 && (px - e.x) * e.vx.signum() > 0.0 && e.vx != 0.0 && (px - nx).abs() < EW / 2.0 + 7.0 {
                let s = self.e.vx.signum();
                self.e.x = px - s * (EW / 2.0 + 8.0);
                self.e.face = s;
                self.bonk();
                nx = self.e.x;
                self.once("hot", "Too hot! SPRAY it! (Space)", 2.0, 2);
            }
        }
        let (ex, ey) = (self.e.x, self.e.y);
        if !self.map.hits(nx, ey, EW, EH, solid_e) {
            self.e.x = nx;
        } else if self.e.ground && !self.map.hits(nx, ey - T - 0.5, EW, EH, solid_e) && !self.map.hits(ex, ey - T - 0.5, EW, EH, solid_e) {
            // a step up
            self.e.x = nx;
            self.e.y = ((ey - T) / T).floor() * T;
        } else {
            // the gate: smashed at a charge, otherwise a bonk
            let fx = ex + self.e.vx.signum() * (EW / 2.0 + 2.0);
            let gate = [ey - 4.0, ey - 16.0, ey - 28.0].iter().any(|&yy| self.map.at(fx, yy) == b'g');
            if gate && self.e.vx.abs() >= CHARGE - 15.0 {
                self.smash_gate();
            } else {
                if gate {
                    self.once("locked", "Locked tight! Back up and CHARGE it!", 2.4, 1);
                    self.bonk();
                } else {
                    self.e.vx = 0.0;
                }
                self.e.run = 0.0;
            }
        }
        let e = &mut self.e;
        e.vy = (e.vy + 900.0 * dt).min(520.0);
        let ny = e.y + e.vy * dt;
        e.was_ground = e.ground;
        e.ground = false;
        let mut thud = None;
        if e.vy >= 0.0 {
            let mut landed = None;
            for ex in [e.x - EW / 2.0 + 0.01, e.x, e.x + EW / 2.0 - 0.01] {
                let ty = (ny / T).floor();
                if solid_e(self.map.at(ex, ny)) {
                    landed = Some(ty * T);
                }
            }
            match landed {
                Some(l) if ny >= l && e.y <= l + 6.0 => {
                    if l - e.fall_from > 40.0 {
                        thud = Some(l);
                    }
                    e.y = l;
                    e.vy = 0.0;
                    e.ground = true;
                    e.fall_from = e.y;
                }
                _ => e.y = ny,
            }
        } else if self.map.hits(e.x, ny, EW, EH, solid_e) {
            e.vy = 0.0;
        } else {
            e.y = ny;
        }
        if e.ground {
            e.fall_from = e.y;
        } else {
            e.fall_from = e.fall_from.min(e.y);
        }
        // never stuck in a wall: a fall past an edge can clip a pixel of it
        if self.map.hits(e.x, e.y, EW, EH, solid_e) {
            for d in 1..24 {
                let d = d as f32;
                if !self.map.hits(e.x + d, e.y, EW, EH, solid_e) {
                    e.x += d;
                    break;
                }
                if !self.map.hits(e.x - d, e.y, EW, EH, solid_e) {
                    e.x -= d;
                    break;
                }
            }
        }
        // walking off an edge at a full charge: a leap (the nearest an elephant gets to a jump)
        if e.was_ground && !e.ground && e.vy >= 0.0 && e.vx.abs() >= CHARGE - 15.0 {
            e.vy = -190.0;
            self.big = Big { text: "WHEEE!", t: 0.0, long: false };
        }
        if let Some(l) = thud {
            self.shake = 0.3;
            let x = self.e.x;
            self.burst(x, l, 12, &["#a89070", "#c8b08a"], 140.0, 60.0, 0.7);
            self.once("thud", "THUD!", 1.0, 2);
        }
    }

    fn bonk(&mut self) {
        let e = &mut self.e;
        e.vx = -e.face * 150.0;
        e.stagger = 0.35;
        e.run = 0.0;
        self.shake = 0.15;
        let (x, y) = (e.x + e.face * EW / 2.0, e.y - 20.0);
        self.burst(x, y, 6, &["#ffd84a", "#ffffff"], 80.0, 80.0, 0.4);
    }

    fn smash_gate(&mut self) {
        self.map.bx(GATE, GATE + 1, 6, 8, b' ');
        self.flash = 0.2;
        self.shake = 0.4;
        self.cmds.push(Cmd::Hit);
        for i in 0..40 {
            let (a, b, d) = (self.rng.f(), self.rng.f(), self.rng.f());
            self.parts.push(Part { x: GATE as f32 * T + 16.0, y: 6.0 * T + a * 48.0, vx: self.e.face * (40.0 + b * 200.0), vy: -60.0 - d * 180.0, t: 1.0, c: c(["#7a5a3a", "#5a3a20", "#a07a4a"][i % 3]) });
        }
        self.big = Big { text: "CRASH!", t: 0.0, long: false };
        self.inside = true;
        self.route.push('g');
        self.crowd_cheer();
    }

    fn open_gate(&mut self) {
        self.lever.1 = true;
        self.map.bx(GATE, GATE + 1, 6, 8, b' ');
        self.cmds.push(Cmd::Hit);
        self.inside = true;
        self.burst(GATE as f32 * T + 16.0, 7.0 * T, 16, &["#7a5a3a", "#a07a4a"], 120.0, 120.0, 0.7);
        self.say("The gate! Pilpel, come on!", 2.0, 1);
        self.e.auto = Some(self.lever.0 - 26.0);
        self.e.waiting = false;
    }

    fn auto_pilpel(&mut self, dt: f32) {
        let e = &mut self.e;
        e.cool -= dt;
        e.ears = false;
        match e.auto {
            Some(a) => {
                let d = a - e.x;
                if d.abs() > 4.0 {
                    e.face = d.signum();
                    e.vx = d.signum() * 120f32.min(d.abs() * 4.0);
                } else {
                    e.vx = 0.0;
                    e.face = 1.0;
                }
            }
            None => e.vx = 0.0,
        }
    }

    // --- on foot (the drain)
    fn on_foot(&mut self, cx: &mut Ctx, dt: f32) {
        self.mount_cool -= dt;
        let pad = cx.pad;
        self.p.control(pad, &self.feel, &cx.assists, dt);
        self.c_held = pad.c;
        self.d_held = pad.d;
        self.u_held = pad.j;
        let feel = self.feel;
        self.p.step(&self.map, &feel, dt);
        let (px, py) = (self.p.x, self.p.y);
        // back on Pilpel
        if self.mount_cool <= 0.0 && self.e.found && (px - self.e.x).abs() < 34.0 && (py - self.e.y).abs() < 20.0 {
            self.mount();
        }
        if !self.e.found && (px - self.e.x).abs() < 34.0 {
            self.e.found = true;
            self.cmds.push(Cmd::Hit);
            self.say("Pilpel! Our elephant! Hop on!", 2.4, 1);
            self.mount();
        }
        // Yavanim on foot are trouble
        if !self.riding && self.yav.iter().any(|y| y.st == YState::Walk && (y.x - px).abs() < 10.0 && (y.y - py).abs() < 14.0) {
            self.die("caught", &mut cx.events);
        }
    }

    fn mount(&mut self) {
        self.riding = true;
        self.p.vx = 0.0;
        self.p.vy = 0.0;
        self.e.auto = None;
        self.e.waiting = false;
        self.e.face = 1.0;
        self.cmds.push(Cmd::Hit);
        let (x, y) = (self.e.x, self.e.y - EH);
        self.burst(x, y, 8, &["#ffd84a", "#ffffff"], 60.0, 80.0, 0.5);
    }

    // --- the Yavanim
    fn update_yav(&mut self, dt: f32, events: &mut Vec<LevelEvent>) {
        let (ex, ey) = (self.e.x, self.e.y);
        for gi in 0..self.groups.len() {
            let gr = &self.groups[gi];
            if gr.beaten || (gr.inside && !(self.inside && self.riding)) {
                continue;
            }
            if gr.behind {
                if !gr.armed && ex > gr.trigger.unwrap_or(0.0) * T && self.riding && (ey - gr.row as f32 * T).abs() < 20.0 {
                    let gr = &mut self.groups[gi];
                    gr.armed = true;
                    let h0 = gr.home[0];
                    for &id in &gr.ids {
                        let y = &mut self.yav[id];
                        y.st = YState::Walk;
                        y.x = y.x.min(ex - 11.0 * T + (y.x - h0));
                    }
                    self.say("BEHIND YOU!", 1.8, 2);
                    self.big = Big { text: "BEHIND YOU!", t: 0.0, long: false };
                }
                continue;
            }
            if gr.kind == Kind::Walk {
                for &id in &gr.ids {
                    let y = &mut self.yav[id];
                    if y.st == YState::Idle && (y.x - ex).abs() < W as f32 * 0.62 && (y.y - ey).abs() < 30.0 {
                        y.st = YState::Walk;
                    }
                }
            }
        }
        let (tx, _) = if self.riding || !self.e.found { (ex, ey) } else { (self.p.x, self.p.y) };
        for i in 0..self.yav.len() {
            let behind = self.groups[self.yav[i].g].behind;
            let armed = self.groups[self.yav[i].g].armed;
            let y = &mut self.yav[i];
            y.t += dt;
            if y.st == YState::Walk {
                let d = if tx == y.x { -1.0 } else { (tx - y.x).signum() };
                y.face = d;
                y.x += d * if behind { 105.0 } else { 55.0 } * dt;
                y.y = self.map.floor_below(y.x, y.y);
            }
            if y.st == YState::Flee {
                y.x += y.vx * dt;
                y.face = y.vx.signum();
                if y.t > 3.0 {
                    y.st = YState::Gone;
                }
            }
            if y.st == YState::Fly {
                y.x += y.vx * dt;
                y.y += y.vy * dt;
                y.vy += 520.0 * dt;
                y.rot += y.vr * dt;
                if y.t > 1.8 {
                    y.st = YState::Gone;
                }
            }
            // meeting Pilpel: his front tramples, his rear gets poked
            let e = &self.e;
            if matches!(y.st, YState::Walk | YState::Idle) && !(behind && !armed) && (y.x - e.x).abs() < EW / 2.0 + 5.0 && (y.y - e.y).abs() < 22.0 && e.found {
                let front = (y.x - e.x).signum() == e.face && e.turn <= 0.0;
                let (kind, yx, g) = (y.kind, y.x, y.g);
                if kind == Kind::Shield {
                    if front && e.vx.abs() >= CHARGE - 15.0 {
                        let f = e.face;
                        for k in 0..self.groups[g].ids.len() {
                            let id = self.groups[g].ids[k];
                            self.fly(id, f, false);
                        }
                        self.shake = 0.3;
                    } else if front {
                        self.e.x = yx - self.e.face * (EW / 2.0 + 6.0);
                        self.bonk();
                        self.once("spears", "Spears! Back up and CHARGE, or TRUNK!", 2.4, 1);
                    } else if self.riding {
                        self.die("poked", events);
                    }
                } else if front || !self.riding {
                    let s = (yx - e.x).signum();
                    let f = if yx == e.x { e.face } else { s };
                    self.fly(i, f, false);
                } else {
                    self.die("poked", events);
                }
            }
        }
    }

    // --- arrows on ONE (the archers on the rampart, while they stand)
    fn update_volleys(&mut self, dt: f32, bpb: f64, events: &mut Vec<LevelEvent>) {
        let pos = self.pos;
        let e = &self.e;
        let zone = self.volleys.iter().find(|z| e.x > z.0 as f32 * T && e.x < z.1 as f32 * T && (e.y - GYP).abs() < 6.0).copied();
        let archers = zone.is_some_and(|z| self.groups[z.2].ids.iter().any(|&id| matches!(self.yav[id].st, YState::Idle | YState::Walk)));
        let last = self.volley.last;
        let crossed = |b: f64| last >= 0.0 && last < b && pos >= b;
        let next_bar = ((pos / bpb).floor() + 1.0) * bpb;
        if last >= 0.0 && pos - last < 2.0 {
            if !self.volley.fly && archers && self.riding && crossed(next_bar - 1.0) {
                self.volley.fly = true;
                self.volley.aim = self.e.x + self.e.vx * 0.35;
                self.volley.land = next_bar;
                self.volley.n += 1;
                self.once("arrows", "ARROWS! Ears up! (v)", 2.0, 2);
            }
            if self.volley.fly && pos >= self.volley.land {
                self.volley.fly = false;
                let aim = self.volley.aim;
                for i in 0..9 {
                    self.arrows.push(Arrow { x: aim - 52.0 + i as f32 * 13.0, y: GYP, t: 0.0 });
                }
                if self.riding && (self.e.x - aim).abs() < 58.0 && (self.e.y - GYP).abs() < 6.0 {
                    if self.e.ears {
                        let (x, y) = (self.e.x, self.e.y - EH - 6.0);
                        self.burst(x, y, 10, &["#ffffff", "#c8c8d0"], 120.0, 80.0, 0.4);
                        self.once("ping", "PING PING PING! Good ears!", 1.4, 1);
                    } else {
                        self.die("arrows", events);
                    }
                }
            }
        }
        self.volley.last = pos;
        for a in &mut self.arrows {
            a.t += dt;
        }
        self.arrows.retain(|a| a.t < 2.5);
    }

    // --- their war elephant: a shoving match on the beat
    fn update_war(&mut self, pad_c: bool, pad_r: bool, dt: f32) {
        let pos = self.pos;
        self.we.stomp = (self.we.stomp - dt * 3.0).max(0.0);
        self.we.shove = (self.we.shove - dt * 4.0).max(0.0);
        if self.we.st == WState::Hidden && self.riding && self.e.x > 214.0 * T {
            self.we.st = WState::March;
            self.cmds.push(Cmd::Shout);
            self.shout = true;
            self.say("THEIR WAR ELEPHANT!", 2.0, 2);
        }
        if self.we.st == WState::March {
            self.we.x -= 75.0 * dt;
            if self.we.x - self.e.x <= EW / 2.0 + 30.0 && self.e.face == 1.0 && self.e.turn <= 0.0 {
                self.we.st = WState::Shove;
                self.we.last_beat = pos.floor();
                self.we.base = self.e.x + EW / 2.0 + 2.0;
                self.e.vx = 0.0;
                self.say("PUSH! TRUNK on the beat!", 2.6, 1);
            }
            if self.we.x < self.e.x + 20.0 {
                self.we.x = self.e.x + 20.0;
            }
        }
        if self.we.st == WState::Shove {
            // Space near a beat: a big shove (once a beat). Holding toward him: a little each beat.
            if pad_c && !self.c_held {
                let near = pos.round();
                let off = (pos - near).abs();
                if off < 0.3 && near != self.we.used {
                    self.we.used = near;
                    self.we.meter += 1.0;
                    self.we.shove = 1.0;
                    self.cmds.push(Cmd::Hit);
                    let (x, y) = (self.e.x + EW / 2.0 + 4.0, self.e.y - 20.0);
                    self.burst(x, y, 10, &["#ffffff", "#ffd84a"], 120.0, 100.0, 0.5);
                    let k = (self.we.meter.floor() as i32 - 1).clamp(0, 4) as usize;
                    self.big = Big { text: ["SHOVE!", "AND AGAIN!", "PUSH!", "NEARLY!", "HEAVE!"][k], t: 0.0, long: false };
                }
            }
            self.c_held = pad_c;
            let b = pos.floor();
            if b > self.we.last_beat {
                self.we.last_beat = b;
                self.we.stomp = 1.0;
                self.shake = self.shake.max(0.12);
                if pad_r {
                    self.we.meter += 0.25;
                } else if self.we.used < b - 1.0 {
                    self.we.meter = (self.we.meter - 0.4).max(0.0);
                }
            }
            let cxp = self.we.base + (self.we.meter - 1.0) * 10.0;
            self.e.x += (cxp - EW / 2.0 - 2.0 - self.e.x) * (dt * 8.0).min(1.0);
            self.we.x = self.e.x + EW / 2.0 + 32.0;
            if self.we.meter >= 5.0 {
                self.we.st = WState::Topple;
                self.we.t = 0.0;
                self.state = State::Ending;
                self.win_t = 0.0;
                self.cmds.push(Cmd::Hit);
                self.shake = 0.6;
                self.flash = 0.25;
                for m in &mut self.crowd {
                    m.hop = 0.6;
                }
            }
        }
        if self.we.stomp > 0.5 && self.we.st != WState::Hidden && self.rng.f() < 0.5 {
            let (x, y) = (self.we.x - 10.0, GYP - if self.we.stomp > 0.6 { 3.0 } else { 0.0 });
            self.burst(x, y, 2, &["#a89070"], 80.0, 30.0, 0.3);
        }
    }

    fn update_ending(&mut self, dt: f32) {
        self.we.t += dt;
        if self.we.st == WState::Topple {
            let w = &mut self.we;
            w.rot = (w.t * 1.8).min(1.5);
            w.x += 30.0 * dt;
            if w.t > 0.3 && !w.riders {
                w.riders = true;
                let (x, y) = (w.x, w.y);
                for i in 0..2 {
                    let r = &mut self.yav[self.riders_at + i];
                    *r = Yavan { x: x + i as f32 * 8.0, y: y - 60.0, vx: 80.0 + i as f32 * 40.0, vy: -300.0, rot: 0.0, vr: 14.0, st: YState::Fly, g: 0, kind: Kind::Walk, t: 0.0, face: 1.0 };
                }
            }
            if self.we.t > 0.9 && !self.we.big {
                self.we.big = true;
                self.big = Big { text: "HOORAY, THE BATTLE'S WON!", t: 0.0, long: true };
                for i in 0..50 {
                    let (a, b, d) = (self.rng.f(), self.rng.f(), self.rng.f());
                    self.parts.push(Part { x: self.e.x + (a - 0.5) * 200.0, y: 0.0, vx: (b - 0.5) * 60.0, vy: 40.0 + d * 80.0, t: 2.5, c: c(["#ffd84a", "#3a6ad0", "#ffffff"][i % 3]) });
                }
                self.cmds.push(Cmd::End);
            }
            if self.we.t > 1.4 {
                self.we.x += 120.0 * dt;
            }
            if self.we.t > 5.2 && self.state == State::Ending {
                self.state = State::Won;
                self.win_t = 0.0;
            }
        }
        for i in 0..self.crowd.len() {
            if self.rng.f() < dt * 1.5 {
                self.crowd[i].hop = 0.4;
            }
        }
    }

    fn follow(&mut self, dt: f32) {
        let (fx, face) = if self.riding { (self.e.x, self.e.face) } else { (self.p.x, self.p.face) };
        let target = fx - W as f32 / 2.0 + face * 40.0 + if self.we.st == WState::Shove { 30.0 } else { 0.0 };
        self.cam += (target - self.cam) * (dt * 4.0).min(1.0);
        self.cam = self.cam.clamp(0.0, COLS as f32 * T - W as f32);
    }

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        self.timer += dt;
        if self.riding {
            self.ride(cx, dt);
        } else {
            self.on_foot(cx, dt);
            self.auto_pilpel(dt);
        }
        self.step_pilpel(dt);
        if self.riding {
            self.p.x = self.e.x;
            self.p.y = self.e.y - EH;
        }
        self.update_yav(dt, &mut cx.events);
        let bpb = cx.heard.bpb.max(1.0);
        self.update_volleys(dt, bpb, &mut cx.events);
        self.update_war(cx.pad.c, cx.pad.r, dt);
        // pickups
        let (rx, ry) = self.rider();
        let mut got = Vec::new();
        for d in &mut self.drops {
            if !d.got && (d.x - rx).abs() < 11.0 && (d.y - ry).abs() < 13.0 {
                d.got = true;
                got.push((d.x, d.y));
            }
        }
        for (x, y) in got {
            self.drops_got += 1;
            self.pop(x, y, "#ffd36b");
        }
        let (px, py) = (self.p.x, self.p.y);
        if !self.gold.got && !self.riding && (self.gold.x - px).abs() < 12.0 && (self.gold.y - py).abs() < 14.0 {
            self.gold.got = true;
            self.got_gold = true;
            self.cmds.push(Cmd::Hit);
            self.say("A golden shield! Hidden in the drain!", 2.6, 0);
            let (gx, gy) = (self.gold.x, self.gold.y - 8.0);
            self.burst(gx, gy, 16, &["#ffd700", "#fff6c0"], 120.0, 120.0, 0.7);
        }
        if self.riding {
            let (ex, ground) = (self.e.x, self.e.ground);
            let mut new = None;
            for &(bx, _) in &self.banners {
                if (bx - ex).abs() < 20.0 && ground && self.check != bx && bx > self.check {
                    new = Some(bx);
                }
            }
            if let Some(bx) = new {
                self.check = bx;
                cx.events.push(LevelEvent::Checkpoint);
            }
        }
        if !self.riding && !self.lever.1 && (px - self.lever.0).abs() < 12.0 && (py - GYP).abs() < 10.0 {
            self.open_gate();
        }
        // hints from the crowd
        if self.e.found {
            let ex = self.e.x;
            if (ex - 52.0 * T).abs() < 30.0 {
                self.once("phalanx", "Shields! TRUNK them (Space), or CHARGE!", 2.6, 0);
            }
            if (ex - 59.0 * T).abs() < 30.0 {
                self.once("fire", "Fire pots! Spray them! (Space)", 2.4, 0);
            }
            if ex > 69.0 * T && ex < GAP0 as f32 * T && self.e.y <= GYP + 2.0 {
                self.once("gap", "Keep going, CHARGE! Leap it!", 2.2, 0);
            }
            if ex > 104.0 * T && ex < 112.0 * T && self.riding {
                self.once("gate", "CHARGE the gate! Or v at the drain!", 2.6, 0);
            }
        }
        if self.state == State::Play && self.rider().1 > ROWS as f32 * T + 30.0 {
            self.die("fell", &mut cx.events);
        }
        let nh = self.beaten.min(8);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        self.follow(dt);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Hit => music.send(|b: &mut latka::elephant::Band| b.hit()),
                Cmd::Shout => music.send(|b: &mut latka::elephant::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::elephant::Band| {
                    let _ = b.end();
                }),
                Cmd::Heat(h) => music.send(move |b: &mut latka::elephant::Band| b.set_heat(h)),
            }
        }
    }
}

impl Default for ElephantLevel {
    fn default() -> Self {
        Self::new()
    }
}

impl Level for ElephantLevel {
    fn bpm(&self) -> f64 {
        124.0
    }

    fn controls(&self) -> Controls {
        Controls::Five { mid: [Btn::D, Btn::C], x: Btn::C, enter: true }
    }

    fn start_music(&mut self, music: &mut Music) {
        let (heat, shout) = (self.heat, self.shout);
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut b = latka::elephant::Band::new(rate, seed, false, 0).ok()?;
            b.set_heat(heat);
            if shout {
                b.shout();
            }
            Some(b)
        });
    }

    fn restart(&mut self) {
        let mut ev = Vec::new();
        self.die("restart", &mut ev);
    }

    fn won(&self) -> bool {
        self.state == State::Won
    }

    fn done(&self) -> bool {
        self.state == State::Won && self.win_t > 3.0
    }

    fn try_out(&mut self, word: &str) {
        let col = match word {
            "deck" => 70.0,
            "fort" => 104.0,
            "yard" => 134.0,
            "war" => 205.0,
            _ => return,
        };
        self.e.found = true;
        self.riding = true;
        self.e.x = col * T + 8.0;
        self.e.y = self.map.floor_below(self.e.x, 6.0 * T);
        self.check = self.e.x;
        // the squads you'd have passed are beaten
        for g in &mut self.groups {
            if g.home[0] < self.e.x + if g.behind { 12.0 * T } else { 0.0 } {
                g.beaten = true;
                for &id in &g.ids {
                    self.yav[id].st = YState::Gone;
                }
            }
        }
        if col > 110.0 {
            self.inside = true;
            self.map.bx(GATE, GATE + 1, 6, 8, b' ');
        }
        self.p.x = self.e.x;
        self.p.y = self.e.y - EH;
        self.cam = (self.e.x - W as f32 / 2.0 + 40.0).clamp(0.0, COLS as f32 * T - W as f32);
        for m in &mut self.crowd {
            m.x = self.e.x - 40.0;
        }
        self.prev = [self.e.x, self.e.y, self.p.x, self.p.y, self.cam];
    }

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        self.prev = [self.e.x, self.e.y, self.p.x, self.p.y, self.cam];
        for (i, y) in self.yav.iter().enumerate() {
            self.prev_yav[i] = (y.x, y.y);
        }
        for (i, m) in self.crowd.iter().enumerate() {
            self.prev_crowd[i] = (m.x, m.y);
        }
        self.t += dt;
        let h = &cx.heard;
        self.pos = h.bar as f64 * h.bpb + h.beat;
        self.beat_frac = (h.beat % 1.0) as f32;
        if self.state == State::Title {
            if cx.pressed {
                self.state = State::Play;
            }
            return;
        }
        self.update_parts(dt);
        self.update_crowd(dt);
        self.saying.1 -= dt;
        self.big.t += dt;
        self.shake = (self.shake - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        if matches!(self.state, State::Won | State::Ending) {
            self.win_t += dt;
            self.update_ending(dt);
            self.update_yav(dt, &mut cx.events);
            self.follow(dt);
            self.flush(cx.music);
            return;
        }
        self.play(cx, dt);
        self.flush(cx.music);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_battle.js`, ROUTE h|l + g|d [+G]) on the port, on a fake clock at 124.
    use super::*;
    use crate::audio::Heard;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: ElephantLevel,
        t: f64,
        k: Pad,
        frames: usize,
        seen: u32,
        last_press: i64,
        log: Vec<String>,
    }

    #[derive(Clone, Copy, Default)]
    struct Ride {
        exact: bool,
        no_charge: bool,
        slow: bool,
        charge: bool,
        max: usize,
    }

    impl Bot {
        fn frame(&mut self) {
            for _ in 0..4 {
                let mut music = Music::default();
                let mut cx = Ctx { pad: self.k, pressed: false, heard: Heard::fake(self.t, 124.0), music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                self.l.update(&mut cx, 1.0 / 120.0);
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
        fn note(&mut self, m: &str) {
            let l = &self.l;
            let s = format!("{:.1}s {m} | E {:.1},{:.1} P {:.1},{:.1} riding {} beaten {} scat {} deaths {}", self.frames as f32 / 30.0, l.e.x / 16.0, l.e.y / 16.0, l.p.x / 16.0, l.p.y / 16.0, l.riding, l.beaten, l.scattered, l.deaths);
            self.log.push(s);
        }
        fn press(&mut self) {
            if self.frames as i64 - self.last_press > 6 {
                self.k.c = true;
                self.last_press = self.frames as i64;
            } else {
                self.k.c = false;
            }
        }
        fn release(&mut self) {
            self.k = Pad::default();
        }
        /// Riding: walk right to col c, spraying pots, trumpeting shields, turning on squads from
        /// behind, ears for arrows.
        fn ride(&mut self, c: f32, o: Ride) -> bool {
            let max = if o.max > 0 { o.max } else { 1500 };
            let goal = c * 16.0 + 8.0;
            for _ in 0..max {
                if self.l.state != State::Play || !self.l.riding {
                    return true;
                }
                let e = &self.l.e;
                if e.x >= goal && !o.exact {
                    self.release();
                    return true;
                }
                if o.exact && (e.x - goal).abs() < 5.0 && e.vx.abs() < 20.0 {
                    self.release();
                    self.frame();
                    return true;
                }
                let threat = self.l.groups.iter().any(|g| g.behind && g.armed && !g.beaten);
                self.k.c = false;
                self.k.d = false;
                if threat {
                    self.k.r = false;
                    self.k.l = e.face >= 0.0;
                    self.frame();
                    continue;
                }
                if e.face < 0.0 {
                    self.k.l = false;
                    self.k.r = true;
                    self.frame();
                    continue;
                }
                let dir = if o.exact { (goal - e.x).signum() } else { 1.0 };
                self.k.r = dir > 0.0;
                self.k.l = dir < 0.0;
                if o.no_charge && e.run > 0.6 {
                    self.k.r = false;
                    self.k.l = false;
                }
                if o.slow && e.vx.abs() > 30.0 && (goal - e.x).abs() < 40.0 {
                    self.k.r = false;
                    self.k.l = false;
                }
                let (ex, ey) = (e.x, e.y);
                if self.l.pots.iter().any(|p| p.lit && p.x > ex && p.x - ex < 90.0 && (p.y - ey).abs() < 12.0) {
                    self.press();
                }
                if !o.charge && self.l.yav.iter().any(|y| y.kind == Kind::Shield && y.st == YState::Idle && y.x > ex && y.x - ex < 100.0 && (y.y - ey).abs() < 12.0) {
                    self.press();
                }
                if self.l.volley.fly {
                    self.k.d = true;
                }
                self.frame();
            }
            let m = format!("ride timeout {c} vx {:.0} face {} turn {:.2} run {:.2} ground {}", self.l.e.vx, self.l.e.face, self.l.e.turn, self.l.e.run, self.l.e.ground);
            self.note(&m);
            false
        }
        fn solid(&self, x: f32, y: f32) -> bool {
            let (tx, ty) = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
            if tx < 0 || ty < 0 || tx >= COLS as i32 || ty >= ROWS as i32 {
                return false;
            }
            matches!(self.l.map.0[ty as usize][tx as usize], b'#' | b'w' | b'g' | b'=')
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
        fn foot(&mut self, c: f32, drop: bool, max: usize) -> bool {
            let mut hop = -10i32;
            for _ in 0..max {
                if self.l.state != State::Play || self.l.riding {
                    return true;
                }
                let p = &self.l.p;
                let dx = c * 16.0 + 8.0 - p.x;
                if dx.abs() < 4.0 && p.ground {
                    self.release();
                    self.frame();
                    return true;
                }
                self.k.l = dx < -3.0;
                self.k.r = dx > 3.0;
                let dir = if self.k.r { 1.0 } else { -1.0 };
                let (px, py, ground) = (p.x, p.y, p.ground);
                let mut want = false;
                if ground && (self.solid(px + dir * 12.0, py - 4.0) || self.solid(px + dir * 12.0, py - 20.0)) {
                    want = true;
                }
                if ground && !self.floor_at(px + dir * 10.0, py + 1.0) && !drop {
                    want = true;
                }
                if want && hop <= -3 {
                    hop = 14;
                }
                hop -= 1;
                self.k.j = hop > 0;
                self.frame();
            }
            self.note(&format!("foot timeout {c}"));
            false
        }
        fn wait(&mut self, n: usize) {
            self.release();
            for _ in 0..n {
                self.frame();
            }
        }
        fn run(&mut self, r: &str) {
            self.wait(15);
            self.l.state = State::Play;
            self.wait(4);
            self.foot(12.0, false, 900);
            let m = format!("found {}", self.l.e.found);
            self.note(&m);
            self.ride(66.0, Ride::default());
            self.note("camp done");
            if r.contains('h') {
                self.ride(100.0, Ride { max: 2000, ..Ride::default() });
                let m = format!("high road {}", self.l.route);
                self.note(&m);
            } else {
                self.ride(70.0, Ride { no_charge: true, ..Ride::default() });
                self.ride(100.0, Ride { no_charge: true, max: 2000, ..Ride::default() });
                self.note("low road");
            }
            if r.contains('g') {
                self.ride(130.0, Ride::default());
                let m = format!("gate {}", self.l.route);
                self.note(&m);
            } else {
                self.ride(110.5, Ride { exact: true, no_charge: true, slow: true, max: 600, ..Ride::default() });
                self.k.d = true;
                self.frame();
                self.k.d = false;
                self.wait(10);
                self.note("hopped off");
                if r.contains('G') {
                    self.foot(105.0, false, 600);
                    let m = format!("gold {}", self.l.got_gold);
                    self.note(&m);
                }
                self.foot(126.0, false, 900);
                self.foot(127.0, true, 900);
                self.foot(128.0, false, 900);
                self.foot(129.2, false, 900);
                self.foot(131.0, false, 900);
                for _ in 0..300 {
                    if self.l.riding {
                        break;
                    }
                    self.k.l = false;
                    self.k.r = false;
                    self.frame();
                }
                let m = format!("back on {}", self.l.riding);
                self.note(&m);
            }
            self.ride(178.0, Ride { max: 3000, ..Ride::default() });
            self.note("courtyard done");
            self.ride(213.0, Ride { max: 3000, ..Ride::default() });
            self.note("field done");
            // the war elephant: shove on the beat
            for _ in 0..2400 {
                if self.l.state != State::Play {
                    break;
                }
                self.k.r = true;
                if self.l.we.st == WState::Shove {
                    let f = self.l.pos - self.l.pos.floor();
                    self.k.c = f < 0.12 && !self.k.c;
                } else {
                    self.k.c = false;
                }
                self.frame();
            }
            let m = format!("shove: {:?} meter {:.2}", self.l.we.st, self.l.we.meter);
            self.note(&m);
            self.release();
            for _ in 0..400 {
                if self.l.state == State::Won {
                    break;
                }
                self.frame();
            }
            self.wait(60);
            let m = format!("end: {:?} timer {:.1} strikes {} gold {} deaths {} drops {} route {}", self.l.state, self.l.timer, self.l.strikes, self.l.got_gold, self.l.deaths, self.l.drops_got, self.l.route);
            self.note(&m);
        }
    }

    fn play(route: &str) -> Bot {
        let mut b = Bot { l: ElephantLevel::new(), t: 0.0, k: Pad::default(), frames: 0, seen: 0, last_press: -9, log: Vec::new() };
        b.run(route);
        let log = b.log.join("\n");
        eprintln!("{route}:\n{log}");
        assert_eq!(b.l.state, State::Won, "{route}: not won\n{log}");
        assert_eq!(b.l.deaths, 0, "{route}: deaths\n{log}");
        b
    }

    #[test]
    fn high_road_through_the_gate() {
        let b = play("hg");
        assert!(b.l.route.contains('g'));
    }

    #[test]
    fn high_road_through_the_drain() {
        let b = play("hd");
        assert!(b.l.route.contains('d'));
    }

    #[test]
    fn the_ditch_through_the_gate() {
        play("lg");
    }

    #[test]
    fn the_ditch_through_the_drain_with_the_gold() {
        let b = play("ldG");
        assert!(b.l.got_gold);
    }
}
