//! Al HaNissim: Ride the Scroll, ported from `levels/bars.js`. The tune is in pieces: the band
//! plays only the bars you've found, looped in the order you found them. Inside a quarter of the
//! Old City, NOTE BRIDGES write the sounding bar's melody into the air an eighth at a time (a stone
//! per note, its height the pitch); the way out of a quarter is a STATION, where your loop rolls
//! in as a scrolling road, one bar per 8 tiles. Kinny the harp holds the bar playing. All
//! sixteen: the tune the right way round, and up the song to Shaar Yafo.

use std::collections::VecDeque;

use crate::audio::{Heard, Music};
use crate::canvas::{H, W, c};
use crate::latke::{Btn, Controls, Feel, Latke, T};
use crate::level::{Ctx, Level, LevelEvent, Rng};
use tilebody::{Grid, Tile};

pub(crate) const COLS: usize = 232;
pub(crate) const ROWS: usize = 14;
/// Rows above the screen's top (negative rows), for Shaar Yafo's climb: the camera rises there.
pub(crate) const UP: i32 = 16;
pub(crate) const NBARS: usize = 16;
pub(crate) const SONG: &str = include_str!("bars.song");
pub(crate) const BPM: f32 = 138.0;
pub(crate) const RE: f32 = 16.0;
pub(crate) const LANTERN: f32 = 120.0;
pub(crate) const LANE_BASS: f32 = 196.0;
pub(crate) const GATE: i32 = 213;
/// The top of the ledge the gate stands on (the climb's last landing).
pub(crate) const GATE_TOP: i32 = -11;
/// Shaar Yafo's climb, bottom up: each note bridge (base row, direction) and the top of the ledge it
/// takes you to (on the right at 223-224, on the left at 213-214).
pub(crate) const CLIMB: [(i32, i32, i32); 6] = [(9, 1, 6), (5, -1, 3), (2, 1, -1), (-2, -1, -4), (-5, 1, -8), (-9, -1, GATE_TOP)];
/// The quarters: first col, last col, name. The camera stays inside the one you're in.
pub(crate) const QUARTERS: [(i32, i32, &str); 5] = [(0, 41, "THE ROOFTOPS"), (50, 97, "THE SHUK"), (106, 153, "THE KOSEL"), (162, 203, "THE TOWER"), (212, 231, "SHAAR YAFO")];
const KINNY_HOME: (f32, f32) = (7.0 * T + 8.0, 10.0 * T);

// ---------- the tune, bar by bar ----------

const BAR_SECTIONS: [&str; 5] = ["chords", "pulse1", "pulse2", "triangle", "noise"];

/// A bar's leading `v..`/`@..` tokens, and the rest.
fn split_head(b: &str) -> (&str, &str) {
    let mut i = 0;
    loop {
        let rest = &b[i..];
        if !(rest.starts_with('v') || rest.starts_with('@')) {
            break;
        }
        let Some(j) = rest.find(char::is_whitespace) else { break };
        if j < 2 {
            break;
        }
        let ws = rest[j..].len() - rest[j..].trim_start().len();
        i += j + ws;
    }
    (&b[..i], &b[i..])
}

/// A song of only the given bars (1-based, in that order); `mute`: the melody rests.
pub(crate) fn slice_song(text: &str, bars: &[u32], mute: bool) -> String {
    let mut secs: Vec<(String, Vec<&str>)> = vec![(String::new(), Vec::new())];
    for raw in text.split('\n') {
        let t = raw.trim_start();
        if let Some(rest) = t.strip_prefix('[')
            && let Some(end) = rest.find(']')
            && end > 0
            && rest[..end].chars().all(|ch| ch.is_alphanumeric() || ch == '_')
        {
            secs.push((rest[..end].to_string(), vec![raw]));
            continue;
        }
        secs.last_mut().unwrap().1.push(raw);
    }
    let mut out = String::new();
    for (name, lines) in &secs {
        if !BAR_SECTIONS.contains(&name.as_str()) {
            out += &lines.join("\n");
            out += "\n";
            continue;
        }
        let body = lines[1..].iter().map(|l| l.split(';').next().unwrap_or("")).collect::<Vec<_>>().join(" ");
        let all: Vec<&str> = body.split('|').map(|b| b.trim()).filter(|b| !b.is_empty()).collect();
        let head = if name == "chords" { "| " } else { split_head(all[0]).0 };
        let pick: Vec<String> = bars
            .iter()
            .map(|&n| {
                let b = split_head(all[n as usize - 1]).1.trim_end();
                let b = b.strip_suffix('&').unwrap_or(b).trim_end();
                if mute && name == "pulse1" { "r1".to_string() } else { b.to_string() }
            })
            .collect();
        out += &format!("{}\n{}{} |\n\n", lines[0], head, pick.join(" | "));
    }
    out
}

/// A section's bars.
fn section_bars(name: &str) -> Vec<String> {
    let sec = SONG.split(&format!("[{name}]")).nth(1).unwrap().split('[').next().unwrap();
    let body = sec.split('\n').map(|l| l.split(';').next().unwrap_or("")).collect::<Vec<_>>().join(" ");
    body.split('|').map(|b| b.trim().to_string()).filter(|b| !b.is_empty()).take(NBARS).collect()
}

/// A bar's notes: (MIDI pitch or None, length in eighths), as the JS's token scan reads them.
fn notes(b: &str, mut oct: i32) -> Vec<(Option<i32>, f32)> {
    let ch: Vec<char> = b.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        let k = ch[i];
        if k == 'o' && i + 1 < ch.len() && ch[i + 1].is_ascii_digit() {
            oct = ch[i + 1].to_digit(10).unwrap() as i32;
            i += 2;
            continue;
        }
        if ('a'..='g').contains(&k) || k == 'r' {
            i += 1;
            let mut acc = 0;
            if i < ch.len() && (ch[i] == '+' || ch[i] == '-') {
                acc = if ch[i] == '+' { 1 } else { -1 };
                i += 1;
            }
            let mut d = String::new();
            while i < ch.len() && ch[i].is_ascii_digit() {
                d.push(ch[i]);
                i += 1;
            }
            let mut len = 8.0 / d.parse::<f32>().ok().filter(|&v| v > 0.0).unwrap_or(4.0);
            if i < ch.len() && ch[i] == '.' {
                len *= 1.5;
                i += 1;
            }
            if i < ch.len() && ch[i] == '&' {
                i += 1;
            }
            let p = if k == 'r' {
                None
            } else {
                let n = match k {
                    'c' => 0,
                    'd' => 2,
                    'e' => 4,
                    'f' => 5,
                    'g' => 7,
                    'a' => 9,
                    _ => 11,
                };
                Some(12 * (oct + 1) + n + acc)
            };
            out.push((p, len));
            continue;
        }
        i += 1;
    }
    out
}

/// The melody as eighths: pitch per eighth, and which eighths start a note.
pub(crate) struct Mel {
    pub(crate) cells: [Option<i32>; 8],
    pub(crate) starts: [bool; 8],
}

/// A stone's worth of one note: at (eighths), len (eighths), pitch.
#[derive(Clone, Copy)]
pub(crate) struct Run {
    at: f32,
    len: f32,
    p: i32,
}

pub(crate) struct Tunes {
    pub(crate) mel: Vec<Mel>,
    meln: Vec<Vec<Run>>,
    bassn: Vec<Vec<Run>>,
    pub(crate) lo: i32,
    pub(crate) hi: i32,
}

impl Tunes {
    fn new() -> Tunes {
        let mel: Vec<Mel> = section_bars("pulse1")
            .iter()
            .map(|b| {
                let (mut cells, mut starts) = (Vec::new(), Vec::new());
                for (p, len) in notes(b, 4) {
                    let mut i = 0;
                    while (i as f32) < len {
                        cells.push(p);
                        starts.push(i == 0);
                        i += 1;
                    }
                }
                let mut m = Mel { cells: [None; 8], starts: [false; 8] };
                for i in 0..8.min(cells.len()) {
                    m.cells[i] = cells[i];
                    m.starts[i] = starts[i];
                }
                m
            })
            .collect();
        let bassn = section_bars("triangle")
            .iter()
            .map(|b| {
                let mut at = 0.0;
                let mut out = Vec::new();
                for (p, len) in notes(b, 2) {
                    if let Some(p) = p {
                        out.push(Run { at, len, p });
                    }
                    at += len;
                }
                out
            })
            .collect();
        let meln = mel
            .iter()
            .map(|m| {
                let mut out: Vec<Run> = Vec::new();
                for i in 0..8 {
                    let Some(p) = m.cells[i] else { continue };
                    match out.last_mut() {
                        Some(l) if !m.starts[i] && l.p == p => l.len += 1.0,
                        _ => out.push(Run { at: i as f32, len: 1.0, p }),
                    }
                }
                out
            })
            .collect();
        let all: Vec<i32> = mel.iter().flat_map(|m| m.cells.iter().flatten().copied()).collect();
        let (lo, hi) = (*all.iter().min().unwrap(), *all.iter().max().unwrap());
        Tunes { mel, meln, bassn, lo, hi }
    }
}

pub(crate) fn mel_y(p: i32) -> f32 {
    152.0 - (p - 57) as f32 * 2.8
}

// ---------- the map ----------

pub(crate) fn solid_ch(ch: u8, open: bool) -> bool {
    ch == b'#' || ch == b'a' || ch == b'S' || (ch == b'G' && !open)
}

pub(crate) struct Map {
    pub(crate) m: Vec<Vec<u8>>,
    pub(crate) open: bool,
}

impl Grid for Map {
    fn width(&self) -> usize {
        COLS
    }
    fn height(&self) -> usize {
        ROWS + UP as usize
    }
    /// Grid rows count from the top of the climb: grid row r is map row r - UP.
    fn cell(&self, col: usize, row: usize) -> Tile {
        if solid_ch(self.m[row][col], self.open) { Tile::Solid } else { Tile::Empty }
    }
}

impl Map {
    fn set(&mut self, x: i32, y: i32, ch: u8) {
        if x >= 0 && (x as usize) < COLS && y >= -UP && y < ROWS as i32 {
            self.m[(y + UP) as usize][x as usize] = ch;
        }
    }
    /// The tile at map (col, row), rows from -UP: blank outside.
    pub(crate) fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= COLS as i32 || y < -UP || y >= ROWS as i32 {
            return b' ';
        }
        self.m[(y + UP) as usize][x as usize]
    }
    fn bx(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, ch: u8) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, ch);
            }
        }
    }
    pub(crate) fn at(&self, px: f32, py: f32) -> u8 {
        self.get((px / T).floor() as i32, (py / T).floor() as i32)
    }
    pub(crate) fn solid(&self, px: f32, py: f32) -> bool {
        solid_ch(self.at(px, py), self.open)
    }
    fn collides(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (ty0, ty1) = (((y - h) / T).floor() as i32, ((y - 0.01) / T).floor() as i32);
        let (tx0, tx1) = (((x - w / 2.0) / T).floor() as i32, ((x + w / 2.0 - 0.01) / T).floor() as i32);
        (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| self.solid(tx as f32 * T + 1.0, ty as f32 * T + 1.0)))
    }
}

// ---------- things ----------

pub(crate) struct Bridge {
    pub(crate) x: f32,
    pub(crate) base: i32,
    pub(crate) dir: i32,
    pub(crate) cells: [Option<i32>; 8],
    pub(crate) fresh: [f32; 8],
    last_key: i64,
}

pub(crate) struct Card {
    pub(crate) n: u32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) got: bool,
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

pub(crate) struct Station {
    pub(crate) x: f32,
    pub(crate) q: usize,
    pub(crate) dir: i32,
}

#[derive(Clone, Copy)]
pub(crate) struct Stone {
    pub(crate) b: f32,
    pub(crate) len: f32,
    pub(crate) y: f32,
    pub(crate) bass: bool,
}

pub(crate) struct RideP {
    pub(crate) u: f32,
    pub(crate) y: f32,
    pub(crate) vy: f32,
    pub(crate) ground: bool,
    jh: bool,
}

/// A ride under way.
pub(crate) struct Ride {
    pub(crate) st: usize,
    pub(crate) road: Vec<u32>,
    pub(crate) beat: f32,
    pub(crate) stones: Vec<Stone>,
    pub(crate) start_y: f32,
    pub(crate) len: f32,
    pub(crate) p: RideP,
    pub(crate) fell: f32,
    pub(crate) done: f32,
}

impl Ride {
    /// A beat's place in ride space (u grows the way you ride).
    pub(crate) fn ru(&self, b: f32) -> f32 {
        ru_at(self.beat, b)
    }
    /// The segments you can stand on: (from, to, top).
    pub(crate) fn segs(&self) -> Vec<(f32, f32, f32)> {
        let mut v: Vec<(f32, f32, f32)> = self.stones.iter().map(|s| (self.ru(s.b), self.ru(s.b) + s.len * RE - 2.0, s.y)).collect();
        let (start_end, end_start) = (self.ru(0.0), self.ru(self.len));
        v.push((-1e4, start_end, self.start_y));
        v.push((end_start, 1e5, 160.0));
        v.push((end_start, 1e5, LANE_BASS));
        v
    }
    fn floor(&self, u: f32, y0: f32, y1: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (a, b, y) in self.segs() {
            if u > a - 4.0 && u < b + 4.0 && y0 <= y + 1.0 && y1 >= y && best.is_none_or(|bb| y < bb) {
                best = Some(y);
            }
        }
        best
    }
}

pub(crate) fn ru_at(beat: f32, b: f32) -> f32 {
    LANTERN + (b - beat) * RE * 2.0
}

pub(crate) struct Kinny {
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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Title,
    Play,
    Won,
}

enum Cmd {
    Loop(String, Vec<u32>),
    Hit,
    Shout,
    End,
    Heat(u32),
}

/// The fake loop (no band): the order, the bar it started on, and the one waiting for a bar line.
struct Fake {
    order: Vec<u32>,
    start: i64,
    pending: Option<(Vec<u32>, i64)>,
}

pub struct BarsLevel {
    pub(crate) map: Map,
    pub(crate) tunes: Tunes,
    pub(crate) bridges: Vec<Bridge>,
    pub(crate) cards: Vec<Card>,
    pub(crate) drops: Vec<Thing>,
    pub(crate) lamps: Vec<Lamp>,
    pub(crate) gold: Thing,
    pub(crate) stations: Vec<Station>,
    pub(crate) state: State,
    pub(crate) t: f32,
    pub(crate) deaths: u32,
    pub(crate) drops_got: u32,
    pub(crate) timer: f32,
    pub(crate) got_gold: bool,
    pub(crate) open: bool,
    pub(crate) order: Vec<u32>,
    pub(crate) held: u32,
    pub(crate) p: Latke,
    /// On a note stone: (bridge, cell).
    pub(crate) on: Option<(usize, usize)>,
    c_held: bool,
    pub(crate) k: Kinny,
    pub(crate) check: (f32, f32),
    pub(crate) cam: f32,
    /// The camera's top (0 but on Shaar Yafo's climb, where it rises with you).
    pub(crate) cam_y: f32,
    pub(crate) flash: f32,
    pub(crate) parts: Vec<crate::level::Part>,
    pub(crate) win_t: f32,
    heat: u32,
    pub(crate) ride: Option<Ride>,
    /// What's heard: song bar (0: none), beat, absolute bar.
    pub(crate) now_song: u32,
    pub(crate) now_beat: f32,
    now_bar: i64,
    /// The band's own bar and song (ahead of what's heard), and the song before.
    band: Option<(i64, u32)>,
    prev_song: u32,
    /// Beats until the band's next bar line, as heard.
    to_bar: f32,
    fake: Fake,
    rng: Rng,
    feel: Feel,
    cmds: Vec<Cmd>,
    pub(crate) why: String,
    /// Latke x, y, the camera, the ride's u, y and beat, the camera's top, before the last step.
    pub(crate) prev: [f32; 7],
}

impl BarsLevel {
    pub fn new() -> Self {
        let mut m = Map { m: vec![vec![b' '; COLS]; ROWS + UP as usize], open: false };
        let (mut drops, mut lamps, mut cards, mut bridges, mut stations) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let r1 = ROWS as i32 - 1;
        macro_rules! ground { ($x0:expr, $x1:expr, $row:expr) => { m.bx($x0, $x1, $row, r1, b'#') }; }
        macro_rules! drop_ { ($x:expr, $y:expr) => { drops.push(Thing { x: $x as f32 * T + 8.0, y: $y as f32 * T + 8.0, got: false }) }; }
        macro_rules! lamp { ($x:expr, $row:expr) => { lamps.push(Lamp { x: $x as f32 * T + 8.0, y: $row as f32 * T, flare: -9.0 }) }; }
        macro_rules! card { ($n:expr, $x:expr, $row:expr) => { cards.push(Card { n: $n, x: $x as f32 * T + 8.0, y: $row as f32 * T, got: false }) }; }
        macro_rules! bridge { ($x:expr, $base:expr) => { bridge!($x, $base, 1) }; ($x:expr, $base:expr, $dir:expr) => { bridges.push(Bridge { x: $x as f32 * T, base: $base, dir: $dir, cells: [None; 8], fresh: [-9.0; 8], last_key: i64::MIN }) }; }
        macro_rules! station { ($x:expr, $q:expr, $dir:expr) => { { stations.push(Station { x: $x as f32 * T, q: $q, dir: $dir }); m.bx($x - 1, $x + 1, 10, 10, b'S'); } }; }
        // 1 · the rooftops
        ground!(0, 41, 10);
        m.bx(0, 0, 0, 9, b'#');
        lamp!(2, 10);
        card!(7, 11, 10);
        m.bx(14, 15, 8, 9, b'#');
        card!(3, 15, 8);
        m.bx(18, 25, 10, 13, b' ');
        bridge!(18, 10);
        card!(12, 28, 10);
        m.bx(31, 31, 8, 9, b'#');
        m.bx(32, 33, 7, 9, b'#');
        card!(1, 33, 7);
        for x in [5, 9, 13, 21, 23, 27, 30] {
            drop_!(x, if x > 18 && x < 26 { 6 } else { 8 });
        }
        station!(39, 0, 1);
        // 2 · the shuk
        ground!(50, 97, 10);
        station!(52, 1, -1);
        lamp!(56, 10);
        m.bx(60, 62, 8, 9, b'#');
        m.bx(60, 62, 7, 7, b'a');
        card!(9, 61, 3);
        card!(5, 66, 10);
        m.bx(70, 77, 10, 13, b' ');
        bridge!(70, 10);
        card!(14, 74, 5);
        card!(10, 82, 10);
        m.bx(86, 88, 8, 9, b'#');
        m.bx(86, 88, 7, 7, b'a');
        for x in [58, 61, 64, 68, 73, 76, 80, 84, 87, 91] {
            drop_!(x, if x == 61 || x == 87 { 2 } else if x > 70 && x < 78 { 6 } else { 8 });
        }
        station!(95, 1, 1);
        // 3 · the Kosel
        ground!(106, 153, 10);
        station!(108, 2, -1);
        lamp!(112, 10);
        card!(6, 116, 10);
        m.bx(120, 121, 8, 9, b'#');
        m.bx(122, 123, 6, 9, b'#');
        bridge!(124, 6, -1);
        m.bx(132, 142, 4, 5, b'#');
        card!(13, 137, 4);
        let gold = Thing { x: 141.0 * T + 8.0, y: 4.0 * T, got: false };
        card!(2, 128, 10);
        card!(8, 146, 10);
        bridge!(143, 9);
        for x in [114, 118, 121, 126, 130, 134, 139, 143, 149] {
            drop_!(x, if (132..=140).contains(&x) { 2 } else if x == 121 { 6 } else { 8 });
        }
        station!(151, 2, 1);
        // 4 · the tower
        ground!(162, 203, 10);
        station!(164, 3, -1);
        lamp!(168, 10);
        m.bx(172, 174, 8, 9, b'#');
        card!(4, 173, 8);
        m.bx(175, 177, 6, 9, b'#');
        m.bx(178, 180, 4, 9, b'#');
        card!(11, 179, 4);
        bridge!(181, 8);
        m.bx(189, 190, 8, 9, b'#');
        m.bx(191, 192, 6, 9, b'#');
        // a step on the far side: drop down without bar 16 and you can still climb back for it
        m.bx(193, 194, 8, 9, b'#');
        card!(16, 185, 3);
        card!(15, 196, 10);
        for x in [170, 174, 177, 183, 187, 190, 194, 198] {
            drop_!(x, if (181..=188).contains(&x) { 3 } else if (175..=180).contains(&x) { 2 } else if x == 194 { 6 } else { 8 });
        }
        station!(201, 3, 1);
        // 5 · the gate, up the song: six bridges zigzag up between two ledges, the camera rising
        ground!(212, 231, 10);
        lamp!(216, 10);
        for (k, &(base, dir, top)) in CLIMB.iter().enumerate() {
            bridge!(215, base, dir);
            let (x0, x1) = if dir > 0 { (223, 224) } else { (213, 214) };
            m.bx(x0, x1, top, if k == 0 { 9 } else { top + 1 }, b'#');
        }
        m.bx(225, 231, -UP, 9, b'#');
        m.bx(GATE, GATE, GATE_TOP - 2, GATE_TOP - 1, b'G');
        for x in [41, 50, 97, 106, 153, 162, 203] {
            m.bx(x, x, 0, 9, b'#');
        }
        m.bx(212, 212, -UP, 9, b'#');
        let start = (3.0 * T + 8.0, 10.0 * T);
        let mut l = BarsLevel {
            map: m,
            tunes: Tunes::new(),
            bridges,
            cards,
            drops,
            lamps,
            gold,
            stations,
            state: State::Title,
            t: 0.0,
            deaths: 0,
            drops_got: 0,
            timer: 0.0,
            got_gold: false,
            open: false,
            order: Vec::new(),
            held: 0,
            p: Latke::new(start.0, start.1),
            on: None,
            c_held: false,
            k: Kinny { x: KINNY_HOME.0, y: KINNY_HOME.1, found: false, trail: VecDeque::new(), say: String::new(), say_t: 0.0, bob: 0.0, face: -1.0, hint: 0.0 },
            check: start,
            cam: 0.0,
            cam_y: 0.0,
            flash: 0.0,
            parts: Vec::new(),
            win_t: 0.0,
            heat: 0,
            ride: None,
            now_song: 0,
            now_beat: 0.0,
            now_bar: 0,
            band: None,
            prev_song: 0,
            to_bar: 4.0,
            fake: Fake { order: Vec::new(), start: 0, pending: None },
            rng: Rng(0x5eed_ba25),
            feel: Feel::default(),
            cmds: Vec::new(),
            why: String::new(),
            prev: [0.0; 7],
        };
        l.cam = l.cam_for(l.p.x);
        l.prev = [l.p.x, l.p.y, l.cam, 0.0, 0.0, 0.0, 0.0];
        l
    }

    pub(crate) fn row_of(&self, br: &Bridge, p: i32) -> i32 {
        br.base - ((p - self.tunes.lo) as f32 * 3.0 / (self.tunes.hi - self.tunes.lo) as f32).round() as i32
    }

    fn playing(&self) -> Vec<u32> {
        if self.held > 0 { vec![self.held] } else { self.order.clone() }
    }

    fn loop_of(bars: &[u32]) -> (String, Vec<u32>) {
        if bars.is_empty() { (slice_song(SONG, &[1], true), vec![0]) } else { (slice_song(SONG, bars, false), bars.to_vec()) }
    }

    /// The song bar the band is on now (ahead of the speaker).
    fn band_song(&self) -> u32 {
        match self.band {
            Some((_, s)) => s,
            None => self.now_song,
        }
    }

    /// A new loop carries on from the bar the band is on: the bar after it in the new order.
    fn new_loop(&mut self) {
        let now = self.band_song();
        let p = self.playing();
        let i = if now > 0 { p.iter().position(|&b| b == now) } else { None };
        let r = i.map_or(0, |i| (i + 1) % p.len());
        let rot: Vec<u32> = p[r..].iter().chain(p[..r].iter()).copied().collect();
        self.set_loop(rot);
    }

    fn set_loop(&mut self, rot: Vec<u32>) {
        let (text, bars) = Self::loop_of(&rot);
        self.fake.pending = Some((rot, self.now_bar + 1));
        self.cmds.push(Cmd::Loop(text, bars));
    }

    fn say(&mut self, m: &str, s: f32) {
        self.k.say = m.to_string();
        self.k.say_t = s;
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, spread: f32, up: f32, base: f32, t: f32, cols: &[&str]) {
        for i in 0..n {
            let (a, b) = (self.rng.f(), self.rng.f());
            self.parts.push(crate::level::Part { x, y, vx: (a - 0.5) * spread, vy: -base - b * up, t, c: c(cols[i % cols.len()]) });
        }
    }

    fn quarter_of(x: f32) -> Option<usize> {
        QUARTERS.iter().position(|&(a, b, _)| x >= a as f32 * T - 8.0 * T && x <= (b + 4) as f32 * T)
    }

    pub(crate) fn cam_for(&self, x: f32) -> f32 {
        let q = QUARTERS[Self::quarter_of(x).unwrap_or(0)];
        (x - W as f32 / 2.0).min((q.1 + 2) as f32 * T - W as f32).max(q.0 as f32 * T - 2.0 * T)
    }

    /// The camera's top for a latke at (x, y): only Shaar Yafo's climb lifts it.
    pub(crate) fn cam_y_for(x: f32, y: f32) -> f32 {
        if Self::quarter_of(x) == Some(QUARTERS.len() - 1) { (y - H as f32 * 0.6).clamp(-UP as f32 * T, 0.0) } else { 0.0 }
    }

    /// Where a ride from a station lands you.
    fn arrival(&self, st: &Station) -> (f32, f32) {
        let to = self.stations.iter().find(|s| s.q as i32 == st.q as i32 + st.dir && s.dir == -st.dir);
        match to {
            Some(to) => (to.x + st.dir as f32 * 3.0 * T, 10.0 * T),
            None => (214.0 * T, 10.0 * T),
        }
    }

    pub(crate) fn at_gate(&self) -> bool {
        self.p.x < (GATE + 1) as f32 * T + 4.0 && self.p.y <= GATE_TOP as f32 * T + 1.0
    }

    /// Read the clock: what's heard, the band's own bar, the fake loop.
    fn hear(&mut self, h: &Heard) {
        self.now_beat = h.beat as f32;
        self.now_bar = h.bar;
        if h.raw.len() > 7 {
            let (bar, song) = (h.raw[5] as i64, h.raw[7] as u32);
            if let Some((_, s)) = self.band
                && s != song
            {
                self.prev_song = s;
            }
            self.band = Some((bar, song));
            self.now_song = if bar != h.bar { self.prev_song } else { song };
            self.to_bar = ((bar - h.bar + 1) as f64 * h.bpb - h.beat) as f32;
        } else {
            self.band = None;
            if let Some((o, at)) = &self.fake.pending
                && h.bar >= *at
            {
                self.fake.order = o.clone();
                self.fake.start = *at;
                self.fake.pending = None;
            }
            let n = self.fake.order.len() as i64;
            self.now_song = if n > 0 { self.fake.order[(h.bar - self.fake.start).rem_euclid(n) as usize] } else { 0 };
            self.to_bar = (h.bpb - h.beat) as f32;
        }
    }

    fn update_bridges(&mut self) {
        let e = ((self.now_beat * 2.0).floor() as usize).min(7);
        let key = self.now_bar * 8 + e as i64;
        let song = self.now_song;
        let t = self.t;
        for br in &mut self.bridges {
            if br.last_key == key {
                continue;
            }
            br.last_key = key;
            let m = if song > 0 { Some(&self.tunes.mel[song as usize - 1]) } else { None };
            let p = m.and_then(|m| m.cells[e]);
            let i = if br.dir > 0 { e } else { 7 - e };
            if br.cells[i] != p || m.is_some_and(|m| m.starts[e]) {
                br.fresh[i] = t;
            }
            br.cells[i] = p;
        }
    }

    /// A note stone under x between y0 and y1: (bridge, cell, top).
    pub(crate) fn stone_at(&self, x: f32, y0: f32, y1: f32) -> Option<(usize, usize, f32)> {
        for (k, br) in self.bridges.iter().enumerate() {
            let i = ((x - br.x) / T).floor();
            if !(0.0..=7.0).contains(&i) {
                continue;
            }
            let Some(p) = br.cells[i as usize] else { continue };
            let top = self.row_of(br, p) as f32 * T;
            if y0 <= top + 0.5 && y1 >= top {
                return Some((k, i as usize, top));
            }
        }
        None
    }

    fn die(&mut self, why: &str, events: &mut Vec<LevelEvent>) {
        self.deaths += 1;
        self.why = format!("{why} at {:.1},{:.1}", self.p.x / T, self.p.y / T);
        if why != "restart" {
            events.push(LevelEvent::Died);
        }
        let (x, y) = (self.p.x, self.p.y.min(ROWS as f32 * T) - 6.0);
        self.burst(x, y, 18, 120.0, 160.0, 0.0, 0.8, &["#d9a441", "#9ac0ff"]);
        self.p.put(self.check.0, self.check.1);
        self.on = None;
        self.k.trail.clear();
        if self.k.found {
            self.k.x = self.p.x - 14.0;
            self.k.y = self.p.y;
        }
        self.flash = 0.3;
        if why != "restart" {
            let m = ["Off the beat! Again!", "Wait for a good bar!", "Hold me on a high one!"][self.deaths as usize % 3];
            self.say(m, 2.0);
        }
    }

    fn collect(&mut self, i: usize) {
        let n = self.cards[i].n;
        for o in &mut self.cards {
            if o.n == n {
                o.got = true;
            }
        }
        if self.order.contains(&n) {
            return;
        }
        self.order.push(n);
        self.held = 0;
        let (x, y) = (self.cards[i].x, self.cards[i].y - 8.0);
        self.burst(x, y, 10, 90.0, 80.0, 40.0, 0.6, &["#9ac0ff", "#fff3c0"]);
        if self.order.len() == NBARS {
            self.order = (1..=NBARS as u32).collect();
            self.open = true;
            self.map.open = true;
            self.cmds.push(Cmd::Hit);
            self.new_loop();
            self.cmds.push(Cmd::Shout);
            self.say("All sixteen! The RIGHT order! To Shaar Yafo!", 3.0);
            let px = self.p.x;
            for y in 3..=6 {
                self.burst(px, y as f32 * T + 8.0, 6, 80.0, 80.0, 0.0, 0.7, &["#ffd84a"]);
            }
            return;
        }
        self.new_loop();
        let len = self.order.len();
        if self.k.found && len == 1 {
            self.say(&format!("Bar {n}! Hear it? That's all we have."), 2.6);
        } else if self.k.found && len > 1 && self.order[len - 1] < self.order[len - 2] && self.k.say_t < 0.0 {
            let m = match len % 3 {
                0 => format!("Bar {n} after {}? Sure, why not!", self.order[len - 2]),
                1 => "Out of order! I love it!".to_string(),
                _ => "That's not how it goes...".to_string(),
            };
            self.say(&m, 2.0);
        }
    }

    fn toggle_hold(&mut self) {
        if !self.k.found {
            return;
        }
        if self.held > 0 {
            self.held = 0;
            self.say("Let it go!", 1.0);
        } else if self.now_song > 0 {
            self.held = self.now_song;
            self.say(&format!("Holding bar {}!", self.held), 1.4);
        } else {
            self.say("Nothing to hold yet!", 1.2);
            return;
        }
        self.new_loop();
    }

    fn win(&mut self) {
        self.state = State::Won;
        self.win_t = 0.0;
        self.cmds.push(Cmd::Hit);
        self.cmds.push(Cmd::End);
        self.say("Al hanissim!", 3.0);
        self.burst(GATE as f32 * T + 8.0, (GATE_TOP - 1) as f32 * T, 30, 140.0, 120.0, 60.0, 1.2, &["#9ac0ff", "#ffd84a"]);
    }

    fn update_kinny(&mut self, dt: f32) {
        self.k.bob += dt;
        self.k.say_t -= dt;
        if self.k.hint > 0.0 {
            self.k.hint -= dt;
            if self.k.hint <= 0.0 && self.k.say_t < 0.2 {
                self.say("Space: I hold the bar we're on.", 2.6);
            }
        }
        if !self.k.found {
            if (self.p.x - self.k.x).abs() < 30.0 && self.state == State::Play {
                self.k.found = true;
                self.cmds.push(Cmd::Hit);
                self.say("I'm Kinny! The tune's in pieces. Find the bars!", 2.8);
                self.k.hint = 3.0;
            }
            return;
        }
        self.k.trail.push_back((self.p.x, self.p.y));
        if self.k.trail.len() > 600 {
            self.k.trail.pop_front();
        }
        let n = self.k.trail.len();
        let tgt = if n > 26 { self.k.trail[n - 26] } else { self.k.trail[0] };
        let nx = self.k.x + (tgt.0 - self.p.face * 14.0 - self.k.x) * (dt * 6.0).min(1.0);
        if (nx - self.k.x).abs() > 0.2 {
            self.k.face = (nx - self.k.x).signum();
        }
        self.k.x = nx;
        self.k.y += (tgt.1 - self.k.y) * (dt * 6.0).min(1.0);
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

    // ---------- the rides ----------

    fn start_ride(&mut self, si: usize) {
        let st = &self.stations[si];
        let need = if st.dir > 0 { 4 * (st.q + 1) } else { 4 * st.q };
        let from = need - 4;
        let road: Vec<u32> = self.order.iter().skip(from).take(4).copied().collect();
        let dir = st.dir;
        let q = st.q;
        self.held = 0;
        if !road.is_empty() {
            let rot: Vec<u32> = if from < self.order.len() { self.order[from..].iter().chain(self.order[..from].iter()).copied().collect() } else { self.order.clone() };
            self.set_loop(rot);
        }
        let wait = self.to_bar;
        let mut stones = Vec::new();
        for (k, &n) in road.iter().enumerate() {
            for s in &self.tunes.meln[n as usize - 1] {
                stones.push(Stone { b: k as f32 * 4.0 + s.at / 2.0, len: s.len, y: mel_y(s.p), bass: false });
            }
            for s in &self.tunes.bassn[n as usize - 1] {
                stones.push(Stone { b: k as f32 * 4.0 + s.at / 2.0, len: s.len, y: LANE_BASS, bass: true });
            }
        }
        let first = stones.iter().filter(|s| !s.bass && s.b < 1.0).fold(999.0f32, |m, s| m.min(s.y));
        let start_y = (first + 40.0).clamp(124.0, 160.0);
        let m = if road.len() < 4 {
            if road.is_empty() { "We have no road!".to_string() } else { format!("Only {} bars... will it reach?", self.order.len()) }
        } else if dir > 0 {
            "Ride the tune!".to_string()
        } else {
            "Back we go!".to_string()
        };
        let _ = q;
        self.ride = Some(Ride { st: si, road, beat: -wait, stones, start_y, len: 16.0, p: RideP { u: 64.0, y: start_y, vy: 0.0, ground: true, jh: false }, fell: 0.0, done: 0.0 });
        self.say(&m, 1.6);
    }

    fn update_ride(&mut self, cx: &mut Ctx, dt: f32) {
        let pad = cx.pad;
        let Some(r) = self.ride.as_mut() else { return };
        let dir = self.stations[r.st].dir;
        let q = self.stations[r.st].q;
        let (fwd, back) = if dir > 0 { (pad.r, pad.l) } else { (pad.l, pad.r) };
        let scroll = RE * 2.0 * BPM / 60.0 * dt;
        r.beat += BPM / 60.0 * dt;
        self.timer += dt;
        if r.done > 0.0 {
            r.done -= dt;
            if r.done <= 0.0 {
                self.end_ride(true);
            }
            return;
        }
        if r.fell > 0.0 {
            r.fell -= dt;
            if r.fell <= 0.0 {
                self.end_ride(false);
            }
            return;
        }
        let rp = &mut r.p;
        if pad.j && !rp.jh && rp.ground {
            rp.vy = -300.0;
            rp.ground = false;
        }
        rp.jh = pad.j;
        if !pad.j && rp.vy < -120.0 {
            rp.vy = -120.0;
        }
        rp.vy = (rp.vy + 900.0 * dt).min(420.0);
        let (y0, y1) = (rp.y, rp.y + rp.vy * dt);
        if rp.ground {
            rp.u -= scroll;
        }
        rp.u = (rp.u + (if fwd { 92.0 } else { 0.0 } - if back { 92.0 } else { 0.0 }) * dt).clamp(6.0, W as f32 - 6.0);
        let (u, vy, ground) = (rp.u, rp.vy, rp.ground);
        let f = if vy >= 0.0 { r.floor(u, y0 - if ground { 7.0 } else { 0.0 }, y1) } else { None };
        let rp = &mut r.p;
        match f {
            Some(f) => {
                rp.y = f;
                rp.vy = 0.0;
                rp.ground = true;
            }
            None => {
                rp.y = y1;
                rp.ground = false;
            }
        }
        if (fwd || back) && rp.ground {
            self.p.walk += dt * 10.0;
        }
        let (ground, u, y) = (rp.ground, rp.u, rp.y);
        let end = r.ru(r.len);
        let road_len = r.road.len();
        if ground && u > end + 4.0 {
            r.done = 0.6;
            self.cmds.push(Cmd::Hit);
            let m = if dir > 0 { if q == 3 { "Shaar Yafo!" } else { "We made it!" } } else { "Home again!" };
            self.say(m, 1.4);
        }
        if y > H as f32 + 16.0 {
            if let Some(r) = self.ride.as_mut() {
                r.fell = 0.8;
            }
            self.deaths += 1;
            cx.events.push(LevelEvent::Died);
            self.why = format!("ride {q} road {road_len}/4");
            self.say(if road_len < 4 { "The road ran out! Find more bars." } else { "Oops! Again!" }, 2.2);
            self.flash = 0.3;
        }
    }

    fn end_ride(&mut self, ok: bool) {
        let Some(r) = self.ride.take() else { return };
        let st = &self.stations[r.st];
        let (dir, sx) = (st.dir as f32, st.x);
        let to = if ok { self.arrival(st) } else { (sx - dir * 3.0 * T, 10.0 * T) };
        self.p.put(to.0, to.1);
        self.on = None;
        self.p.face = if ok { dir } else { -dir };
        if ok {
            self.check = to;
        }
        self.k.trail.clear();
        self.k.x = self.p.x - self.p.face * 14.0;
        self.k.y = self.p.y;
        self.cam = self.cam_for(self.p.x);
        self.cam_y = Self::cam_y_for(self.p.x, self.p.y);
        self.new_loop();
    }

    // ---------- play ----------

    fn play(&mut self, cx: &mut Ctx, dt: f32) {
        self.timer += dt;
        let pad = cx.pad;
        if pad.c && !self.c_held {
            self.toggle_hold();
        }
        self.c_held = pad.c;
        // standing on a stone: it carries you up with the tune (a rest drops you)
        if let Some((b, i)) = self.on {
            let br = &self.bridges[b];
            let j = ((self.p.x - br.x) / T).floor();
            if j == i as f32
                && let Some(p) = br.cells[i]
            {
                let top = self.row_of(br, p) as f32 * T;
                if top < self.p.y {
                    self.p.y = top;
                }
            }
        }
        // squeezed (a stone carried you into a wall): out the nearest way
        if self.map.collides(self.p.x, self.p.y, self.p.w, self.p.h) {
            for (ox, oy) in [(0.0, -T), (-4.0, 0.0), (4.0, 0.0), (-8.0, 0.0), (8.0, 0.0), (0.0, -2.0 * T)] {
                if !self.map.collides(self.p.x + ox, self.p.y + oy, self.p.w, self.p.h) {
                    self.p.x += ox;
                    self.p.y += oy;
                    break;
                }
            }
        }
        self.p.control(pad, &self.feel, &cx.assists, dt);
        let y0 = self.p.y;
        let falling = self.p.vy + self.feel.gravity * dt >= 0.0;
        // the grid's row 0 is the top of the climb, UP rows above the screen's
        self.p.y += UP as f32 * T;
        self.p.step(&self.map, &self.feel, dt);
        self.p.y -= UP as f32 * T;
        self.on = None;
        if falling {
            let tile = if self.p.ground { Some(self.p.y) } else { None };
            for ex in [self.p.x - 4.0, self.p.x + 4.0] {
                if let Some((b, i, top)) = self.stone_at(ex, y0, self.p.y.max(y0))
                    && tile.is_none_or(|t| top <= t)
                {
                    self.p.y = top;
                    self.p.vy = 0.0;
                    self.p.ground = true;
                    self.on = Some((b, i));
                }
            }
            // an awning bounces you
            if self.p.ground && self.on.is_none() && self.map.at(self.p.x, self.p.y + 1.0) == b'a' {
                self.p.vy = -430.0;
                self.p.ground = false;
            }
        }
        if self.p.y > ROWS as f32 * T + 20.0 {
            return self.die("fell", &mut cx.events);
        }
        self.update_kinny(dt);
        // pickups
        let (px, py) = (self.p.x, self.p.y);
        for i in 0..self.cards.len() {
            let cd = &self.cards[i];
            if !cd.got && (cd.x - px).abs() < 11.0 && (cd.y - 8.0 - (py - 6.0)).abs() < 13.0 {
                self.collect(i);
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
            self.burst(x, y, 5, 50.0, 40.0, 30.0, 0.4, &["#ffd36b"]);
        }
        let g = &self.gold;
        if !g.got && (g.x - px).abs() < 12.0 && (g.y - 6.0 - (py - 6.0)).abs() < 12.0 {
            self.gold.got = true;
            self.got_gold = true;
            self.cmds.push(Cmd::Hit);
            self.say("The golden note!", 2.0);
            let (gx, gy) = (self.gold.x, self.gold.y - 6.0);
            self.burst(gx, gy, 16, 120.0, 120.0, 0.0, 0.8, &["#fff6c0", "#ffd700"]);
        }
        let t = self.t;
        for l in &mut self.lamps {
            if (l.x - px).abs() < 14.0 && (l.y - py).abs() < 24.0 && self.check.0 != l.x {
                self.check = (l.x, l.y);
                l.flare = t;
                cx.events.push(LevelEvent::Checkpoint);
            }
        }
        if self.open && self.at_gate() {
            return self.win();
        }
        for si in 0..self.stations.len() {
            let st = &self.stations[si];
            let near = if st.dir > 0 { px > st.x + 2.0 && px < st.x + 2.0 * T } else { px < st.x - 2.0 && px > st.x - 2.0 * T };
            if self.p.ground && (py - 10.0 * T).abs() < 2.0 && near {
                self.start_ride(si);
                break;
            }
        }
        let nh = 8.min(self.order.len() as u32 / 2);
        if nh != self.heat {
            self.heat = nh;
            self.cmds.push(Cmd::Heat(nh));
        }
        let target = self.cam_for(self.p.x + self.p.face * 30.0);
        self.cam += (target - self.cam) * (dt * 5.0).min(1.0);
        let ty = Self::cam_y_for(self.p.x, self.p.y);
        self.cam_y += (ty - self.cam_y) * (dt * 4.0).min(1.0);
    }

    fn flush(&mut self, music: &mut Music) {
        for cmd in self.cmds.drain(..) {
            match cmd {
                Cmd::Loop(text, bars) => music.send(move |b: &mut latka::bars::Band| {
                    let _ = b.set_loop(&text, bars);
                }),
                Cmd::Hit => music.send(|b: &mut latka::bars::Band| b.hit()),
                Cmd::Shout => music.send(|b: &mut latka::bars::Band| b.shout()),
                Cmd::End => music.send(|b: &mut latka::bars::Band| {
                    let _ = b.end();
                }),
                Cmd::Heat(h) => music.send(move |b: &mut latka::bars::Band| b.set_heat(h)),
            }
        }
    }

}

impl Default for BarsLevel {
    fn default() -> Self {
        Self::new()
    }
}

impl Level for BarsLevel {
    fn bpm(&self) -> f64 {
        BPM as f64
    }

    fn controls(&self) -> Controls {
        Controls::Five { mid: [Btn::C, Btn::C], x: Btn::C, enter: false }
    }

    fn try_out(&mut self, word: &str) {
        if word == "ride" {
            self.order = vec![7, 3, 12, 1];
            for c in &mut self.cards {
                c.got = self.order.contains(&c.n);
            }
            self.k.found = true;
            self.p.put(36.0 * T + 8.0, 10.0 * T);
        }
        // Shaar Yafo with all sixteen: at the climb's foot, halfway, at the top
        let at = match word {
            "gate" => Some((216.0, 10)),
            "climb" => Some((224.0, CLIMB[2].2)),
            "top" => Some((214.0, GATE_TOP)),
            _ => None,
        };
        if let Some((col, row)) = at {
            self.order = (1..=NBARS as u32).collect();
            for c in &mut self.cards {
                c.got = true;
            }
            self.open = true;
            self.map.open = true;
            self.k.found = true;
            self.p.put(col * T + 8.0, row as f32 * T);
            self.check = (self.p.x, self.p.y);
            self.k.x = self.p.x - 14.0;
            self.k.y = self.p.y;
            self.cam = self.cam_for(self.p.x);
            self.cam_y = Self::cam_y_for(self.p.x, self.p.y);
        }
    }

    fn start_music(&mut self, music: &mut Music) {
        let (text, bars) = Self::loop_of(&self.playing());
        let heat = self.heat;
        let seed = crate::audio::seed();
        music.start(move |rate| {
            let mut b = latka::bars::Band::new(rate, seed, &text, bars).ok()?;
            b.set_heat(heat);
            Some(b)
        });
    }

    fn restart(&mut self) {
        if self.state == State::Play && self.ride.is_none() {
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

    fn update(&mut self, cx: &mut Ctx, dt: f32) {
        let (ru, ry, rb) = self.ride.as_ref().map_or((0.0, 0.0, 0.0), |r| (r.p.u, r.p.y, r.beat));
        self.prev = [self.p.x, self.p.y, self.cam, ru, ry, rb, self.cam_y];
        self.t += dt;
        if self.state == State::Title {
            if cx.pressed {
                self.state = State::Play;
            }
            return;
        }
        let h = cx.heard.clone();
        self.hear(&h);
        self.update_bridges();
        if self.ride.is_some() && self.state == State::Play {
            self.update_ride(cx, dt);
            self.update_parts(dt);
            self.flash = (self.flash - dt).max(0.0);
            self.k.say_t -= dt;
        } else if self.state == State::Won {
            self.win_t += dt;
            self.update_parts(dt);
            self.update_kinny(dt);
        } else {
            self.play(cx, dt);
            self.update_parts(dt);
            self.flash = (self.flash - dt).max(0.0);
        }
        self.flush(cx.music);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    //! The JS's bot (`t_scroll.js`: routes '', g, b, l, lg) on the port, on a fake clock at 138.
    use super::*;
    use crate::latke::Pad;
    use adapt_engine::AssistLevers;

    struct Bot {
        l: BarsLevel,
        t: f64,
        pad: Pad,
        frames: usize,
        seen: u32,
        log: Vec<String>,
    }

    impl Bot {
        fn new() -> Self {
            let mut l = BarsLevel::new();
            l.state = State::Play;
            Bot { l, t: 0.0, pad: Pad::default(), frames: 0, seen: 0, log: Vec::new() }
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                let mut music = Music::default();
                let heard = Heard::fake(self.t, BPM as f64);
                let mut cx = Ctx { pad: self.pad, pressed: false, heard, music: &mut music, assists: AssistLevers::NONE, events: vec![] };
                self.l.update(&mut cx, 1.0 / 120.0);
                self.t += 1.0 / 120.0;
            }
            self.frames += 1;
            assert!(self.l.deaths <= 12, "too many deaths\n{}", self.log.join("\n"));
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
            let s = format!("{:.1}s {m} | col {:.1} row {:.1} bars {} deaths {}", self.frames as f32 / 30.0, self.col(), self.l.p.y / 16.0, self.l.order.len(), self.l.deaths);
            self.log.push(s);
        }
        fn solid(&self, x: f32, y: f32) -> bool {
            self.l.map.solid(x, y)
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
        fn release(&mut self) {
            self.pad.l = false;
            self.pad.r = false;
            self.pad.j = false;
        }
        fn wait(&mut self, n: usize) {
            self.release();
            for _ in 0..n {
                self.frame();
            }
        }
        fn until(&mut self, cond: impl Fn(&BarsLevel) -> bool, n: usize) {
            self.release();
            for _ in 0..n {
                if cond(&self.l) {
                    break;
                }
                self.frame();
            }
        }
        fn got(&self, n: u32) -> bool {
            self.l.order.contains(&n)
        }
        /// The ride: stay near the lantern, jump when the stone runs out and the next is higher or apart.
        fn ride(&mut self) {
            let (st, road) = {
                let r = self.l.ride.as_ref().unwrap();
                (r.st, r.road.clone())
            };
            let (mut jumps, mut hop) = (0, -10i32);
            for _ in 0..30 * 30 {
                let Some(r) = self.l.ride.as_ref() else { break };
                let dir = self.l.stations[r.st].dir;
                let q = &r.p;
                let segs = r.segs();
                let under = if q.ground { segs.iter().position(|s| q.u > s.0 - 4.0 && q.u < s.1 + 4.0 && (q.y - s.2).abs() < 1.0) } else { None };
                let mut j = false;
                if let Some(ui) = under {
                    let us = segs[ui];
                    let left = us.1 - q.u;
                    let mut next: Vec<(f32, f32, f32)> = segs.iter().enumerate().filter(|&(k, s)| k != ui && s.1 > us.1 - 2.0 && s.0 > q.u - 2.0 && s.2 > q.y - 46.0).map(|(_, s)| *s).collect();
                    next.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.total_cmp(&b.2)));
                    match next.first() {
                        Some(n) => {
                            if left < 8.0 && (n.2 < q.y - 7.0 || n.0 - us.1 > 4.0) {
                                j = true;
                            }
                        }
                        None => {
                            if left < 8.0 {
                                j = true;
                            }
                        }
                    }
                }
                if j && hop <= -3 {
                    hop = 12;
                }
                hop -= 1;
                let fwd = q.u < 150.0 || r.ru(r.len) < 200.0;
                self.pad = Pad { l: dir < 0 && fwd, r: dir > 0 && fwd, j: hop > 0, ..Pad::default() };
                self.frame();
                if self.pad.j {
                    jumps += 1;
                }
            }
            self.release();
            let dir = self.l.stations[st].dir;
            let q = self.l.stations[st].q;
            self.note(&format!("ride {q}{} road {road:?} jumps {jumps}", if dir > 0 { '>' } else { '<' }));
        }
        /// Run to a column, hopping at walls and gaps; stations take over with a ride.
        fn go(&mut self, c: f32, ride: bool, drop: bool, hold: i32, max: usize) -> bool {
            let mut hop = -10i32;
            for _ in 0..max {
                if self.l.ride.is_some() {
                    self.ride();
                    if ride {
                        return true;
                    }
                    continue;
                }
                let p = &self.l.p;
                let dx = c * 16.0 + 8.0 - p.x;
                if dx.abs() < 4.0 && p.ground {
                    self.release();
                    self.frame();
                    return true;
                }
                self.pad.l = dx < -3.0;
                self.pad.r = dx > 3.0;
                let dir = if self.pad.r { 1.0 } else { -1.0 };
                let mut want = false;
                if p.ground && (self.solid(p.x + dir * 12.0, p.y - 4.0) || self.solid(p.x + dir * 12.0, p.y - 20.0)) {
                    want = true;
                }
                if p.ground && !self.floor_at(p.x + dir * 10.0, p.y + 1.0) && !drop && self.l.on.is_none() {
                    want = true;
                }
                if self.l.on.is_some() && !drop {
                    want = true;
                }
                if want && hop <= -3 {
                    hop = if hold > 0 { hold } else { 14 };
                }
                hop -= 1;
                self.pad.j = hop > 0;
                self.frame();
            }
            self.note(&format!("go timeout {c} ride {}", self.l.ride.is_some()));
            false
        }
        fn to(&mut self, c: f32) -> bool {
            self.go(c, false, false, 0, 900)
        }
        fn to_ride(&mut self, c: f32) -> bool {
            self.go(c, true, false, 0, 900)
        }
        fn drop_to(&mut self, c: f32) -> bool {
            self.go(c, false, true, 0, 900)
        }
        /// Cross a note bridge at x0: wait for a full bridge at the top of a bar, then hop along.
        fn cross(&mut self, x0: i32, to_col: f32, hold: i32, when: impl Fn(&BarsLevel) -> bool) {
            let bi = self.l.bridges.iter().position(|b| b.x == x0 as f32 * 16.0).unwrap();
            self.cross_bi(bi, to_col, hold, when);
        }
        fn cross_bi(&mut self, bi: usize, to_col: f32, hold: i32, when: impl Fn(&BarsLevel) -> bool) {
            let x0 = self.l.bridges[bi].x / 16.0;
            self.until(|l| l.bridges[bi].cells.iter().all(|c| c.is_some()) && l.now_beat < 0.3 && when(l), 1200);
            let mut hop = -10i32;
            let d = if to_col > self.col() { 1.0 } else { -1.0 };
            for _ in 0..300 {
                if (if d > 0.0 { self.col() > to_col - 0.3 } else { self.col() < to_col + 0.3 }) && self.l.p.ground {
                    break;
                }
                self.pad.r = d > 0.0;
                self.pad.l = d < 0.0;
                if self.l.p.ground && hop <= -3 {
                    hop = if hold > 0 { hold } else { 14 };
                }
                hop -= 1;
                self.pad.j = hop > 0;
                self.frame();
            }
            self.pad.l = false;
            self.pad.r = false;
            self.note(&format!("crossed {x0}"));
        }
        /// The Kosel's low bridge (143-150) up to the ramparts' foot: wait for a bar that opens high.
        fn climb_back(&mut self) {
            let bi = self.l.bridges.iter().position(|b| b.x == 143.0 * 16.0).unwrap();
            for tries in 0..8 {
                if self.l.p.y <= 4.0 * 16.0 + 1.0 && self.col() < 142.6 {
                    break;
                }
                self.drop_to(147.0);
                self.until(|l| l.bridges[bi].cells[0].is_some_and(|p| p >= 71) && l.bridges[bi].cells[1].is_some() && l.now_beat < 1.2, 2400);
                for _ in 0..160 {
                    if self.l.p.y <= 4.0 * 16.0 + 1.0 && self.l.p.ground {
                        break;
                    }
                    let tgt = if self.col() > 144.2 { 143.5 } else { 141.0 };
                    self.pad.l = self.col() > tgt;
                    self.pad.r = false;
                    let p = &self.l.p;
                    self.pad.j = if p.ground && (self.col() < 145.5 || p.y > 9.0 * 16.0) { true } else { !p.ground && p.vy < 0.0 && self.pad.j };
                    self.frame();
                }
                self.release();
                self.note(&format!("climb back try {tries} row {:.1}", self.l.p.y / 16.0));
            }
        }
        fn hold_high(&mut self) {
            self.until(|l| (l.now_song == 10 || l.now_song == 14) && l.now_beat < 0.4, 2400);
            self.pad.c = true;
            self.frame();
            self.pad.c = false;
            self.wait(40);
            let h = self.l.held;
            self.note(&format!("held {h}"));
        }
        fn let_go(&mut self) {
            if self.l.held > 0 {
                self.pad.c = true;
                self.frame();
                self.pad.c = false;
                self.frame();
            }
        }
        /// Reach a card hanging over a bridge: stand on the stone under it and hop.
        fn hop_for(&mut self, n: u32, x0: i32, cc: f32) {
            let bi = self.l.bridges.iter().position(|b| b.x == x0 as f32 * 16.0).unwrap();
            for _ in 0..6 {
                if self.got(n) {
                    break;
                }
                self.until(|l| l.bridges[bi].cells.iter().all(|c| c.is_some()) && l.now_beat < 0.3, 1200);
                for i in 0..200 {
                    if self.got(n) {
                        break;
                    }
                    let dx = cc * 16.0 + 8.0 - self.l.p.x;
                    self.pad.r = dx > 3.0;
                    self.pad.l = dx < -3.0;
                    let p = &self.l.p;
                    self.pad.j = (p.ground && i % 16 < 12) || (!p.ground && p.vy < 0.0 && self.pad.j);
                    self.frame();
                    if dx.abs() < 6.0 && self.l.p.ground {
                        self.pad.l = false;
                        self.pad.r = false;
                        self.pad.j = true;
                        self.frame();
                        self.frame();
                        self.frame();
                    }
                }
                if !self.got(n) {
                    self.note(&format!("missed {n}"));
                }
            }
            self.release();
        }

        fn run(&mut self, route: &str) {
            self.wait(4);
            // 1 · rooftops
            self.to(8.0);
            self.note(&format!("Kinny {}", self.l.k.found));
            self.to(11.0);
            self.to(15.0);
            self.to(17.0);
            self.cross(18, 27.0, 0, |_| true);
            self.to(28.0);
            self.to(33.0);
            self.to_ride(45.0);
            // 2 · the shuk
            self.to(58.0);
            for _ in 0..90 {
                if self.got(9) {
                    break;
                }
                self.pad.r = self.l.p.x < 61.0 * 16.0 + 4.0;
                self.pad.l = self.l.p.x > 61.0 * 16.0 + 12.0;
                self.pad.j = true;
                self.frame();
            }
            self.release();
            self.drop_to(64.0);
            self.note(&format!("card 9 {}", self.got(9)));
            self.to(66.0);
            self.to(69.0);
            self.hop_for(14, 70, 74.0);
            if self.col() < 75.0 {
                self.cross(70, 78.0, 0, |_| true);
            }
            self.to(82.0);
            if route.contains('b') {
                self.to_ride(40.0);
                self.note("back at the rooftops");
                self.to_ride(45.0);
            }
            self.to_ride(100.0);
            // 3 · the Kosel
            self.to(116.0);
            if route.contains('l') {
                self.drop_to(128.0);
                self.drop_to(146.0);
                self.drop_to(150.0);
                self.note(&format!("low road, order {:?}", self.l.order));
                self.climb_back();
                self.to(137.0);
                if route.contains('g') {
                    self.to(141.0);
                }
                self.note(&format!("card 13 {}", self.got(13)));
                self.drop_to(146.0);
            } else {
                self.to(121.0);
                self.to(123.0);
                self.hold_high();
                self.cross(124, 133.0, 18, |_| true);
                self.let_go();
                self.to(137.0);
                if route.contains('g') {
                    self.to(141.0);
                }
                self.drop_to(146.0);
                self.until(|l| l.p.ground && l.p.y > 9.9 * 16.0, 120);
                self.drop_to(128.0);
                self.drop_to(146.0);
            }
            self.note(&format!("order {:?}", self.l.order));
            self.to_ride(156.0);
            // 4 · the tower
            self.to(173.0);
            self.to(176.0);
            self.to(179.0);
            if route.contains('m') {
                // miss bar 16, drop down the far side, then come back for it
                self.drop_to(188.0);
                self.to(196.0);
                self.note(&format!("missed 16: order {:?}", self.l.order));
                self.to(190.0);
                self.note("back over the wall");
            }
            self.hop_for(16, 181, 185.0);
            if self.col() < 189.0 {
                self.drop_to(188.0);
            }
            self.to(196.0);
            self.note(&format!("order {:?} open {}", self.l.order, self.l.open));
            self.to_ride(214.0);
            // the gate: zigzag up the six bridges, ledge to ledge
            let first = self.l.bridges.len() - CLIMB.len();
            for tries in 0..24 {
                if self.l.state != State::Play {
                    break;
                }
                let stage = CLIMB.iter().filter(|c| self.l.p.y <= c.2 as f32 * 16.0 + 1.0).count();
                if stage == CLIMB.len() {
                    self.to(213.0);
                    continue;
                }
                if stage == 0 {
                    self.drop_to(214.0);
                }
                let to = if CLIMB[stage].1 > 0 { 223.5 } else { 214.0 };
                self.cross_bi(first + stage, to, 0, |_| true);
                self.note(&format!("gate try {tries} stage {stage} row {:.1} state {:?}", self.l.p.y / 16.0, self.l.state));
            }
            self.wait(60);
            self.note(&format!("end: {:?} timer {:.1} gold {} deaths {}", self.l.state, self.l.timer, self.l.got_gold, self.l.deaths));
        }
    }

    fn play(route: &str) {
        let mut b = Bot::new();
        b.run(route);
        let log = b.log.join("\n");
        println!("{log}");
        assert_eq!(b.l.state, State::Won, "route '{route}' didn't win\n{log}");
        if route.contains('g') {
            assert!(b.l.got_gold, "no golden note\n{log}");
        }
    }

    #[test]
    fn rides_the_scroll() {
        play("");
    }
    #[test]
    fn rides_the_scroll_with_the_golden_note() {
        play("g");
    }
    #[test]
    fn rides_back_and_on() {
        play("b");
    }
    #[test]
    fn takes_the_low_road() {
        play("l");
    }
    #[test]
    fn takes_the_low_road_for_gold() {
        play("lg");
    }

    #[test]
    fn climbs_back_for_a_missed_bar() {
        play("m");
    }

    #[test]
    fn slices_the_song() {
        let s = slice_song(SONG, &[3, 1], false);
        assert!(s.contains("[pulse1]\nv12 @1 o4 c8 c4 c8 d4 c4 | o4 a4 g4 e4 c4 |"), "{s}");
        assert!(s.contains("[chords]\n| F | Am |"), "{s}");
        let m = slice_song(SONG, &[1], true);
        assert!(m.contains("[pulse1]\nv12 @1 r1 |"), "{m}");
    }
}
