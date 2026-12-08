//! The latke: Nat Han's body physics (`tilebody::step_body`: tile AABB collision, one-way
//! shelves) under a controller tuned to the JS game's feel (run, jump, coyote time, jump
//! buffer, a short hop when jump is let go early). The levels keep the JS's coordinates: x
//! right, y DOWN, `y` at the feet, in px; this module converts to tilebody's world (y up, the
//! box's centre) around each step.

use adapt_engine::AssistLevers;
use bevy::math::Vec2;
use tilebody::{Body, Fall, Grid, TileMood, step_body};

pub const T: f32 = 16.0;

/// The latke's pictures (eyes open, blinking), as every level draws him.
pub fn pics() -> (crate::canvas::Pic, crate::canvas::Pic) {
    use crate::canvas::Pic;
    let lp: &[(char, &str)] = &[('o', "#6e3f0f"), ('L', "#d9a441"), ('l', "#a86f22"), ('y', "#f2cf6e"), ('w', "#fff"), ('k', "#1a1020"), ('m', "#5a2a0a")];
    let latke = Pic::from_rows(&["....oooooooo....", "..ooLLyyyLLLoo..", ".oLLyLLlLLLLLLo.", "oLLLLLLLLLlLLLLo", "oLlLwwLLLLwwLLLo", "oLLLwkLLLLwkLlLo", "oLLLLLLLLLLLLLLo", "oLlLLLLmmmmLLLLo", ".oLLLLLLmmLLLlo.", "..ooLLlLLLLLoo..", "....oooooooo...."], lp);
    let blink = Pic::from_rows(&["....oooooooo....", "..ooLLyyyLLLoo..", ".oLLyLLlLLLLLLo.", "oLLLLLLLLLlLLLLo", "oLlLLLLLLLLLLLLo", "oLLLkkLLLLkkLlLo", "oLLLLLLLLLLLLLLo", "oLlLLLLmmmmLLLLo", ".oLLLLLLmmLLLlo.", "..ooLLlLLLLLoo..", "....oooooooo...."], lp);
    (latke, blink)
}

/// The feel, the JS's numbers.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pub run: f32,
    pub acc_ground: f32,
    pub acc_air: f32,
    pub brake_ground: f32,
    pub brake_air: f32,
    pub jump: f32,
    /// Rising faster than this when jump is let go: cut to it (the short hop).
    pub cut: f32,
    pub gravity: f32,
    pub max_fall: f32,
    pub coyote: f32,
    pub buffer: f32,
}

impl Default for Feel {
    fn default() -> Self {
        Feel { run: 108.0, acc_ground: 900.0, acc_air: 620.0, brake_ground: 1100.0, brake_air: 300.0, jump: 300.0, cut: 120.0, gravity: 900.0, max_fall: 420.0, coyote: 0.09, buffer: 0.12 }
    }
}

/// What's held this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    pub l: bool,
    pub r: bool,
    pub j: bool,
    /// The level's action (Space/C; Kinny's hold, cheese, a dreidel throw, the hammer...).
    pub c: bool,
    /// The second action (the cheese level's wine: X/Shift).
    pub w: bool,
    /// Down (into caves, off Pilpel).
    pub d: bool,
}

/// One of a five-zone layout's buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Btn {
    C,
    W,
    D,
}

/// How a level reads the keys and touch zones (the JS levels' two layouts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Controls {
    /// Space and X jump too; touch: left 22% left, next 22% right, right half jump.
    Simple,
    /// Up/W/Z jump; Space/C are C; X is `x`; Enter is C if `enter`; Down/S are D. Touch: five
    /// zones (left 20%, right 20%, two middle buttons `mid`, jump on the right 20%).
    Five { mid: [Btn; 2], x: Btn, enter: bool },
}

/// The keys and touches held, before a level's layout reads them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raw {
    pub l: bool,
    pub r: bool,
    /// Up, W, Z.
    pub up: bool,
    pub space: bool,
    pub c: bool,
    pub x: bool,
    pub shift: bool,
    pub enter: bool,
    pub down: bool,
    /// Touches, as a fraction of the width across.
    pub touch: [f32; 6],
    pub touches: usize,
}

impl Pad {
    pub fn from_raw(raw: &Raw, controls: Controls) -> Pad {
        let mut p = Pad { l: raw.l, r: raw.r, j: raw.up, ..Pad::default() };
        let press = |p: &mut Pad, b: Btn| match b {
            Btn::C => p.c = true,
            Btn::W => p.w = true,
            Btn::D => p.d = true,
        };
        match controls {
            Controls::Simple => {
                p.j |= raw.space || raw.x;
                for &f in &raw.touch[..raw.touches] {
                    if f < 0.22 {
                        p.l = true;
                    } else if f < 0.44 {
                        p.r = true;
                    } else if f > 0.5 {
                        p.j = true;
                    }
                }
            }
            Controls::Five { mid, x, enter } => {
                p.c |= raw.space || raw.c || (enter && raw.enter);
                if raw.x {
                    press(&mut p, x);
                }
                if raw.shift && x == Btn::W {
                    p.w = true;
                }
                p.d |= raw.down;
                for &f in &raw.touch[..raw.touches] {
                    if f < 0.2 {
                        p.l = true;
                    } else if f < 0.4 {
                        p.r = true;
                    } else if f >= 0.42 && f < 0.61 {
                        press(&mut p, mid[0]);
                    } else if f >= 0.61 && f < 0.8 {
                        press(&mut p, mid[1]);
                    } else if f >= 0.8 {
                        p.j = true;
                    }
                }
            }
        }
        p
    }
}

#[derive(Clone, Debug)]
pub struct Latke {
    /// Feet, y down (the JS's P.x, P.y).
    pub x: f32,
    pub y: f32,
    /// Velocity, y down.
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
    pub ground: bool,
    pub coyote: f32,
    pub buffer: f32,
    pub face: f32,
    pub jump_held: bool,
    pub walk: f32,
    /// Extra run speed on top of [`Feel::run`] (a level's boost, 0 by default).
    pub extra: f32,
    /// Letting go of jump doesn't cut the rise (a launch flies its full height).
    pub no_cut: bool,
    body: Body,
}

impl Latke {
    pub fn new(x: f32, y: f32) -> Self {
        Latke { x, y, vx: 0.0, vy: 0.0, w: 12.0, h: 11.0, ground: false, coyote: 0.0, buffer: 0.0, face: 1.0, jump_held: false, walk: 0.0, extra: 0.0, no_cut: false, body: body(12.0, 11.0) }
    }

    pub fn put(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.body = body(self.w, self.h);
    }

    /// Run and jump from `pad` (the assists stretch coyote time and the jump buffer).
    pub fn control(&mut self, pad: Pad, feel: &Feel, assists: &AssistLevers, dt: f32) {
        let ax = (pad.r as i32 - pad.l as i32) as f32;
        if ax != 0.0 {
            self.face = ax;
        }
        let max = feel.run + self.extra;
        let acc = if self.ground { feel.acc_ground } else { feel.acc_air };
        if ax != 0.0 {
            self.vx += ax * acc * dt;
        } else {
            let brake = if self.ground { feel.brake_ground } else { feel.brake_air };
            self.vx -= self.vx.signum() * self.vx.abs().min(brake * dt);
        }
        self.vx = self.vx.clamp(-max, max);
        if pad.j && !self.jump_held {
            self.buffer = feel.buffer * assists.jump_buffer_mult;
        }
        self.jump_held = pad.j;
        self.buffer -= dt;
        self.coyote -= dt;
        if self.ground {
            self.coyote = feel.coyote * assists.coyote_mult;
        }
        if self.buffer > 0.0 && self.coyote > 0.0 {
            self.vy = -feel.jump;
            self.buffer = 0.0;
            self.coyote = 0.0;
            self.ground = false;
        }
        if !pad.j && !self.no_cut && self.vy < -feel.cut {
            self.vy = -feel.cut;
        }
    }

    /// Move through `grid` (rows `rows` tall) for `dt` under gravity: Nat Han's step.
    pub fn step(&mut self, grid: &impl Grid, feel: &Feel, dt: f32) {
        let rows = grid.height() as f32;
        let half = Vec2::new(self.w / 2.0, self.h / 2.0);
        let mut pos = Vec2::new(self.x, rows * T - self.y + half.y);
        self.body.half = half;
        self.body.vel = Vec2::new(self.vx, -self.vy);
        self.body.on_ground = self.ground;
        let fall = Fall { gravity: feel.gravity, max_fall: feel.max_fall, tiles: TileMood::default() };
        let c = step_body(grid, &mut pos, &mut self.body, fall, &[], &[], &[], dt);
        self.x = pos.x;
        self.y = rows * T - (pos.y - half.y);
        self.vx = if c.blocked_x { 0.0 } else { self.body.vel.x };
        self.vy = -self.body.vel.y;
        self.ground = c.ground;
        if self.vx.abs() > 10.0 && self.ground {
            self.walk += dt * self.vx.abs() / 9.0;
        }
    }

    /// [`Latke::step`] among solid boxes (x0, x1, top, bottom; y down) that aren't tiles: their tops
    /// carry you (one-way, from above) and their sides stop you (Nat Han's carriers and blockers).
    pub fn step_among(&mut self, grid: &impl Grid, feel: &Feel, boxes: &[(f32, f32, f32, f32)], dt: f32) {
        let rows = grid.height() as f32;
        let up = |y: f32| rows * T - y;
        let carriers: Vec<tilebody::Carrier> = boxes
            .iter()
            .enumerate()
            .map(|(i, &(x0, x1, y0, _))| tilebody::Carrier {
                id: bevy::ecs::entity::Entity::from_raw_u32(i as u32 + 1).unwrap_or(bevy::ecs::entity::Entity::PLACEHOLDER),
                x: (x0 + x1) / 2.0,
                half_w: (x1 - x0) / 2.0,
                top: up(y0),
                prev_top: up(y0),
                carry: Vec2::ZERO,
                launches: false,
            })
            .collect();
        let blockers: Vec<(Vec2, Vec2)> = boxes.iter().map(|&(x0, x1, y0, y1)| (Vec2::new(x0, up(y1)), Vec2::new(x1, up(y0)))).collect();
        let half = Vec2::new(self.w / 2.0, self.h / 2.0);
        let mut pos = Vec2::new(self.x, rows * T - self.y + half.y);
        self.body.half = half;
        self.body.vel = Vec2::new(self.vx, -self.vy);
        self.body.on_ground = self.ground;
        let fall = Fall { gravity: feel.gravity, max_fall: feel.max_fall, tiles: TileMood::default() };
        let c = step_body(grid, &mut pos, &mut self.body, fall, &carriers, &blockers, &[], dt);
        self.x = pos.x;
        self.y = rows * T - (pos.y - half.y);
        self.vx = if c.blocked_x { 0.0 } else { self.body.vel.x };
        self.vy = -self.body.vel.y;
        self.ground = c.ground;
        if self.vx.abs() > 10.0 && self.ground {
            self.walk += dt * self.vx.abs() / 9.0;
        }
    }

    /// Does the latke's box overlap (x0..x1, y0..y1) (y down)?
    pub fn overlaps(&self, x0: f32, x1: f32, y0: f32, y1: f32) -> bool {
        self.x + self.w / 2.0 > x0 && self.x - self.w / 2.0 < x1 && self.y > y0 && self.y - self.h < y1
    }
}

fn body(w: f32, h: f32) -> Body {
    Body { vel: Vec2::ZERO, half: Vec2::new(w / 2.0, h / 2.0), on_ground: false, riding: None, launch: 0.0, pad: 0.0, hold: 0.0, aim: 0.0, fire: false }
}
