// Aish: the fire level: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('fire', {
  css: `
#tl { left: 0; width: 22%; } #tr { left: 22%; width: 22%; } #tj { right: 0; width: 50%; }
#pad { grid-template-columns: 1fr 1fr 1.3fr; }
#pad button { font-size: 22px; }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="j">JUMP</button></div>`,
}, host => {
'use strict';
const $ = id => document.getElementById(id);
const cv = $('c'), g = cv.getContext('2d');
const W = 384, H = 224, T = 16;
g.imageSmoothingEnabled = false;
function showErr(e) { $('err').textContent += String(e && e.stack || e) + '\n'; }

// ---------- sprites from ASCII grids ----------
function sprite(rows, pal) {
  const c = document.createElement('canvas'); c.width = rows[0].length; c.height = rows.length;
  const x = c.getContext('2d');
  rows.forEach((r, y) => [...r].forEach((ch, i) => { if (pal[ch]) { x.fillStyle = pal[ch]; x.fillRect(i, y, 1, 1); } }));
  return c;
}
const LATKE_PAL = { o: '#6e3f0f', L: '#d9a441', l: '#a86f22', y: '#f2cf6e', w: '#fff', k: '#1a1020', m: '#5a2a0a' };
const LATKE = sprite([
  '....oooooooo....',
  '..ooLLyyyLLLoo..',
  '.oLLyLLlLLLLLLo.',
  'oLLLLLLLLLlLLLLo',
  'oLlLwwLLLLwwLLLo',
  'oLLLwkLLLLwkLlLo',
  'oLLLLLLLLLLLLLLo',
  'oLlLLLLmmmmLLLLo',
  '.oLLLLLLmmLLLlo.',
  '..ooLLlLLLLLoo..',
  '....oooooooo....',
], LATKE_PAL);
const LATKE_BLINK = sprite([
  '....oooooooo....',
  '..ooLLyyyLLLoo..',
  '.oLLyLLlLLLLLLo.',
  'oLLLLLLLLLlLLLLo',
  'oLlLLLLLLLLLLLLo',
  'oLLLkkLLLLkkLlLo',
  'oLLLLLLLLLLLLLLo',
  'oLlLLLLmmmmLLLLo',
  '.oLLLLLLmmLLLlo.',
  '..ooLLlLLLLLoo..',
  '....oooooooo....',
], LATKE_PAL);
// ---------- band ----------
let ctx = null, node = null, band = null, muted = false, clk = null;
async function startAudio() {
  if (ctx) { await ctx.resume(); return; }
  ctx = host.audio();
  const gain = ctx.createGain(); gain.gain.value = 0.8; gain.connect(host.out);
  node = ctx.createScriptProcessor(4096, 0, 2);
  node.onaudioprocess = e => {
    const l = e.outputBuffer.getChannelData(0), r = e.outputBuffer.getChannelData(1);
    if (!band) { l.fill(0); r.fill(0); return; }
    try {
      band.fill(l, r);
      if (muted) { l.fill(0); r.fill(0); }
      const c = band.clock();
      clk = { beat: c[0], bpb: c[1], bpm: c[2], finale: c[3] > 0, bar: c[5], end: e.playbackTime + e.outputBuffer.duration };
    } catch (err) { l.fill(0); r.fill(0); band = null; showErr(err); }
  };
  node.connect(gain);
  await ctx.resume();
  try {
    band = new host.Band(ctx.sampleRate, 3, true);
  } catch (err) { showErr(err); }
}
let fakeT = 0;
/** What's heard now: bar (absolute), beat in bar, beats per bar, finale. */
function heard() {
  if (window.HEARD) return window.HEARD();
  if (clk && ctx) {
    let beat = clk.beat - (clk.end - ctx.currentTime) * clk.bpm / 60, bar = clk.bar;
    while (beat < 0) { beat += clk.bpb; bar--; }
    return { bar, beat, bpb: clk.bpb, finale: clk.finale, bpm: clk.bpm };
  }
  const b = fakeT * 140 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, finale: false, bpm: 140 };
}
const bandHit = () => { if (band) band.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', Space: 'j', KeyZ: 'j', KeyX: 'j' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die('restart');
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'Enter') onAny();
});
host.on(window, 'keyup', e => { if (KEYMAP[e.code]) keys[KEYMAP[e.code]] = false; });
const touchKeys = { tl: 'l', tr: 'r', tj: 'j' };
const touches = new Map();
function touchUpdate() {
  const on = { l: false, r: false, j: false };
  for (const k of touches.values()) on[k] = true;
  keys.l = on.l; keys.r = on.r; keys.j = on.j;
  for (const [id, k] of Object.entries(touchKeys)) $(id).classList.toggle('on', on[k]);
}
for (const id of Object.keys(touchKeys)) {
  const el = $(id);
  el.addEventListener('touchstart', e => { e.preventDefault(); for (const t of e.changedTouches) touches.set(t.identifier, touchKeys[id]); touchUpdate(); onAny(); }, { passive: false });
}
$('touch').addEventListener('touchmove', e => {
  e.preventDefault();
  for (const t of e.changedTouches) {
    const el = document.elementFromPoint(t.clientX, t.clientY);
    if (el && touchKeys[el.id]) touches.set(t.identifier, touchKeys[el.id]); else touches.delete(t.identifier);
  }
  touchUpdate();
}, { passive: false });
const touchEnd = e => { for (const t of e.changedTouches) touches.delete(t.identifier); touchUpdate(); };
$('touch').addEventListener('touchend', touchEnd); $('touch').addEventListener('touchcancel', touchEnd);
cv.addEventListener('mousedown', () => onAny());
// ---------- the level ----------
// Take 3, a climb (Veesh 2026-11-27): fire doesn't kill a latke, it sizzles and pops it up two and a
// half jumps, so Aish's fire is how you climb the house, cellar to roof; water (hot tea, soup) and the
// hot ash are what get you. Each floor is 7 rows up from the last: a pop from the floor just clears a
// trapdoor in the ceiling (one-way '='). Coal ('o') is the reliable launcher: Aish lights it, it burns
// till water puts it out. Wood burns away. The floors zig-zag:
//   cellar (Ki: wake Aish, burn the crates, the coal under the trapdoor) ->
//   kitchen (fork 1: the stove's burners pop you onto the high shelf, over the teapot and the soup;
//            or the floor, under the teapot, over the soup) -> burn the cupboard, pop up ->
//   living room (fork 2: bounce the hearth's coals over the hot ash, a teapot over the middle one;
//            or burn the bookcase, pop onto the mantel and walk over; the gelt's in a cubby up there) ->
//   bedroom (Ten: under the low beam the washbasin's puddle puts Aish out: no pops, climb the bed,
//            the wardrobe and the windowsill the slow way, where the Chanukah candles light him again) ->
//   attic (Ketsu, the shout: the floorboards burn and bounce you, a kettle drips, the chimney: two
//            pops up the flue) -> the roof, where Aish lights the big menorah.
const COLS = 40, ROWS = 50;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const things = { drops: [], buckets: [], teapots: [], pots: [], burners: [], gelt: null, puddles: [], menorah: null };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const bucket = (x, y) => things.buckets.push({ x: x * T + 8, y: (y + 1) * T });
// hot tea from a spout, a short pour every other beat: it scalds you, and it puts the fire out
const teapot = (x, y, phase) => things.teapots.push({ x: x * T + 8, y: (y + 1) * T, phase, on: false, warn: false });
// a soup pot: run into it and it tips, a scalding spill that also puts the fire out
const pot = (x, y) => things.pots.push({ x: x * T + 8, y: (y + 1) * T, home: x * T + 8, dir: 0, spill: 0 });
const burner = (x, y, phase) => { set(x, y, 'B'); things.burners.push({ x: x * T + 8, y: y * T, phase, on: false }); };
const FLOORS = [48, 41, 34, 27, 20, 13];   // each floor's top row: cellar, kitchen, living room, bedroom, attic, roof
// the house: walls, floors
box(0, 0, 13, 49, '#'); box(39, 39, 13, 49, '#');
for (const f of FLOORS) box(1, 38, f, f, '#');
box(0, 39, 49, 49, '#');

// Cellar (rows 42-47). Aish asleep in the cold furnace. The crates (push: Aish burns them, and they pop
// you, under a low ceiling). The coal under the trapdoor: walk over it, Aish lights it behind you, step back.
const FIREPLACE = { x: 5 * T + 8, y: 48 * T };
box(11, 12, 46, 47, 'k'); set(19, 47, 'k'); box(24, 24, 45, 47, 'k');
for (const x of [8, 10, 14, 16, 18, 21, 23, 27]) drop(x, x % 2 ? 46 : 45);
box(29, 32, 41, 41, '=');                 // the trapdoor into the kitchen
set(30, 48, 'o'); set(31, 48, 'o');        // the coal grate under it
for (const y of [43, 39, 37]) drop(30, y);
// Kitchen (rows 35-40). Fork 1: the stove (its burners flare in a ripple and pop you onto the high
// shelf) or the floor (the teapot, the soup pot). Both end at the cupboard: burn it, pop up.
bucket(30, 40);
box(22, 27, 40, 40, '#'); burner(23, 40, 0); burner(25, 40, 1); burner(27, 40, 2);
box(11, 24, 37, 37, '=');                 // the high shelf
for (const x of [12, 14, 16, 18, 20, 22]) drop(x, 36);
box(8, 10, 35, 35, '#'); teapot(9, 35, 0);     // over the way to the cupboard: both ways pass its pour
pot(15, 40);
for (const x of [29, 20, 18, 12]) drop(x, 39);
box(4, 5, 38, 40, 'k');                   // the cupboard
box(2, 7, 34, 34, '=');                   // the trapdoor into the living room
// Living room (rows 28-33). Fork 2: low, hop the hearth's coal stones over the hot ash under the
// stone mantel (Aish lights them behind you: little pops, keep moving); or high, burn the bookcase and pop
// onto the mantel. The secret: a ledge in the corner, off the trapdoor's line, a cubby with a little door.
bucket(4, 33);
box(13, 28, 34, 34, '~');
for (const c of [14, 17, 20, 23, 26]) box(c, c + 1, 34, 34, 'o');
box(9, 9, 32, 33, 'h');                   // the bookcase
box(10, 28, 30, 30, '#');                 // the mantel
for (const x of [15, 18, 21, 24, 27]) drop(x, 32);
for (const x of [13, 16, 19, 22, 25, 28]) drop(x, 29);
box(32, 35, 27, 27, '=');                 // the trapdoor into the bedroom
set(33, 34, 'o'); set(34, 34, 'o');
set(36, 34, 'o'); set(37, 34, 'o');      // more coal in the corner: it pops you up through the plank
box(36, 38, 30, 30, '='); box(37, 38, 28, 28, '#'); set(38, 29, 'p');   // the corner ledge and its cubby
things.gelt = { x: 38 * T + 8, y: 30 * T - 8, got: false };
for (const x of [30, 31, 36]) drop(x, 33);
// Bedroom (rows 21-26). The twist: the low beam over the washbasin's puddle puts Aish out. No pops: the
// bed, the wardrobe and the windowsill the slow way; the candles in the window light him again.
bucket(34, 26);
box(26, 31, 21, 25, '#');                 // the low beam
things.puddles.push({ x0: 26 * T + 2, x1: 32 * T - 2, y: 27 * T });
drop(28, 26); drop(30, 26);
box(17, 21, 26, 26, 'b'); set(17, 25, 'b');   // the bed
box(12, 13, 24, 26, 'k');                 // the wardrobe
box(4, 9, 23, 26, 'k');                   // the chest of drawers under the window: once the candles light Aish, it pops you up
things.menorah = { x: 7 * T + 8, y: 23 * T };
// the coal pit under the trapdoor (Veesh 2026-12-08: miss the pop off the chest and it's burnt
// away, the menorah with it, and you were stuck on the floor): the chest's fire lights it, and
// a lit Aish lights it again, so it always pops you back up; the menorah drops to the floor.
set(3, 27, 'o'); set(4, 27, 'o'); set(5, 27, 'o');
for (const x of [24, 22, 19, 15, 11]) drop(x, x > 16 ? 25 : 23);
box(3, 6, 20, 20, '=');                   // the trapdoor into the attic
// Attic (rows 14-19), the shout. The floorboards burn behind you and bounce you; a kettle on a beam
// drips (a firebreak, and it scalds); the chimney: the grate pops you to the ledge, its coal to the top.
bucket(4, 19);
box(8, 30, 20, 20, 'w');
set(14, 19, 'k'); set(23, 19, 'k');
box(16, 20, 14, 14, '#'); teapot(18, 14, 0);
for (const x of [10, 12, 16, 20, 25, 27]) drop(x, 16);
box(32, 32, 9, 17, '#'); box(37, 37, 9, 19, '#'); box(33, 36, 13, 13, ' ');   // the chimney (mouth at the bottom left)
box(33, 36, 20, 20, '#'); set(34, 20, 'o');
box(33, 34, 13, 13, '='); set(35, 13, 'o');
box(38, 39, 9, 12, '#');                  // the chimney's right shoulder: no pit between it and the edge
drop(34, 16); drop(34, 11); drop(34, 7);
// The roof: the big menorah.
const GOAL = { x: 14 * T + 8, y: 13 * T };
for (const x of [5, 8, 20, 24, 28]) drop(x, 11);

const FLAMMABLE = 'cbkwhrpdo';
const BURN = { c: 1, k: 2, h: 2, p: 2, d: 2, b: 3, w: 4, r: 4, o: Infinity };   // eighths a tile burns before it's ash (coal never)
const solid = ch => ch === '#' || ch === 'B' || ch === 'K' || (ch !== 'r' && FLAMMABLE.includes(ch));
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0) return '#'; if (y >= ROWS) return ' '; return map[y][x]; }

// ---------- fire ----------
const fire = new Map();     // key -> eighths left before it's ash
const litAt = new Map();    // key -> when it caught (a fresh flame gives you a moment)
const wet = new Map();      // key -> seconds it won't burn
let burnt = [];             // tiles burnt since the last checkpoint: { x, y, ch }
let burntTotal = 0, lastEighth = -1, heat = 0;
const key = (x, y) => y * COLS + x;
function ignite(x, y) {
  const k = key(x, y);
  if (fire.has(k) || wet.has(k) || !FLAMMABLE.includes(map[y][x])) return false;
  fire.set(k, BURN[map[y][x]] || 4); litAt.set(k, game.t); burnt.push({ x, y, ch: map[y][x] });
  return true;
}
function spreadFire() {
  const now = [...fire.keys()];
  for (const k of now) {
    const x = k % COLS, y = Math.floor(k / COLS);
    for (const [a, b] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) if (a >= 0 && a < COLS && b >= 0 && b < ROWS) ignite(a, b);
    const left = fire.get(k) - 1;
    if (left <= 0) {
      fire.delete(k); set(x, y, ' '); burntTotal++;
      for (let i = 0; i < 3; i++) parts.push({ x: x * T + Math.random() * T, y: y * T + Math.random() * T, vx: (Math.random() - .5) * 30, vy: -Math.random() * 40, t: 1, c: i ? '#4a4048' : '#ff9a3a' });
    } else fire.set(k, left);
  }
}
function douse(x0, x1, y0, y1) {
  for (let y = Math.floor(y0 / T); y <= Math.floor(y1 / T); y++) for (let x = Math.floor(x0 / T); x <= Math.floor(x1 / T); x++) {
    const k = key(x, y);
    if (fire.has(k)) { fire.delete(k); for (let i = 0; i < 4; i++) parts.push({ x: x * T + 8, y: y * T + 4, vx: (Math.random() - .5) * 30, vy: -30 - Math.random() * 40, t: .8, c: '#e8e8f0' }); }
    if (x >= 0 && x < COLS && y >= 0 && y < ROWS && FLAMMABLE.includes(map[y][x])) wet.set(k, 3);
  }
}

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, drops: 0, timer: 0, gelt: false, shout: false };
const P = { x: 3 * T + 8, y: 48 * T, vx: 0, vy: 0, w: 14, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0 };
// Aish, the little fire
const A = { x: FIREPLACE.x, y: FIREPLACE.y - 4, found: false, trail: [], say: '', sayT: 0, cool: 0, wetT: 0, settled: false, said: {}, bob: 0, out: false };
let loose = [];
let check = { x: P.x, y: P.y }, cam = 0, camY = 48 * T - H * 0.6, flash = 0, parts = [], spills = [], winT = 0, panT = 0;
function say(text, secs = 2.2) { A.say = text; A.sayT = secs; }
const LINES = { o: 'Coal! Boing boing!',  c: 'Ooh, curtains!', b: 'A bed! Boing!', k: 'Crunchy crates!', w: 'Floorboards! Bounce!', h: 'Books! Yum!', r: 'Ropes! Wheee!', p: 'A secret door?', d: 'The pantry door!' };

function onAny() {
  if (game.state === 'title') { game.state = 'play'; startAudio().catch(showErr); }
  else if (game.state === 'won' && winT > 2.5) host.done();
}
function collides(x, y, w, h) {
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solid(tileAt(tx * T + 1, ty * T + 1))) return true;
  return false;
}
/** A burning tile touching you: your own box (a pixel round it), or the tile you stand on. */
function scorched() {
  for (let ty = Math.floor((P.y - P.h) / T); ty <= Math.floor((P.y + 1) / T); ty++)
    for (let tx = Math.floor((P.x - P.w / 2 - 1) / T); tx <= Math.floor((P.x + P.w / 2 + 0.99) / T); tx++)
      if (fire.has(key(tx, ty)) && game.t - (litAt.get(key(tx, ty)) ?? -9) > 0.12) return true;   // a spark has to catch first
  return false;
}
const overlaps = (x0, x1, y0, y1) => P.x + P.w / 2 > x0 && P.x - P.w / 2 < x1 && P.y > y0 && P.y - P.h < y1;

function die(why = 'restart') {
  game.deaths++; game.why = why + ' at ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1) + ' fire ' + [...fire.keys()].map(k => (k % COLS) + ':' + Math.floor(k / COLS) + '=' + fire.get(k)).join(' ');
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: P.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#3a2a1a' : '#ff9a3a' });
  // the fire since the last bucket goes back as it was, and whatever's burning goes out
  for (const b of burnt) if (!'cdp'.includes(b.ch)) set(b.x, b.y, b.ch); // curtains and doors stay open: they're ways you made
  burnt = []; fire.clear(); wet.clear(); spills = [];
  if (things.menorah) things.menorah.y = 23 * T;   // back on the chest (it drops again if that's gone)
  for (const p of things.pots) { p.dir = 0; p.spill = 0; p.zone = null; }
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0;
  A.trail = []; if (A.found && !A.settled) { A.x = P.x - 14; A.y = P.y - 6; } A.cool = 0.8; A.out = !!check.out;
  flash = 0.3;
  if (why !== 'restart') say(['Oops! Crispy.', 'Too hot!', 'Keep away from me!', 'Sorry!'][game.deaths % 4], 1.8);
}

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  if (game.state === 'won') { winT += dt; updateParts(dt); updateAish(dt); return; }
  game.timer += dt;
  // run
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = 108, acc = P.ground ? 900 : 620;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  // jump
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  P.sizzle = Math.max(0, (P.sizzle || 0) - dt);
  if (P.sizzle > 0 && Math.random() < dt * 40) parts.push({ x: P.x + (Math.random() - .5) * 8, y: P.y - 4, vx: (Math.random() - .5) * 20, vy: 10, t: .5, c: '#d8d8e0' });
  if (!keys.j && P.vy < -120 && !(P.sizzle > 0)) P.vy = -120;   // a launch flies its full height
  P.vy = Math.min(P.vy + 900 * dt, 420);
  if (collides(P.x, P.y, P.w, P.h)) {
    for (const [ox, oy] of [[0, -T], [-4, 0], [4, 0], [-8, 0], [8, 0], [0, -2 * T]]) if (!collides(P.x + ox, P.y + oy, P.w, P.h)) { P.x += ox; P.y += oy; break; }
  }
  const nx = P.x + P.vx * dt;
  if (!collides(nx, P.y, P.w, P.h)) P.x = nx; else P.vx = 0;
  const ny = P.y + P.vy * dt;
  P.ground = false;
  if (P.vy > 0) {
    let landed = null;
    for (const ex of [P.x - P.w / 2 + 0.01, P.x, P.x + P.w / 2 - 0.01]) {
      const ty = Math.floor(ny / T), ch = tileAt(ex, ny);
      if (solid(ch)) landed = ty * T;
      if ((ch === '=' || ch === 'r') && P.y <= ty * T + 0.5) landed = ty * T;
    }
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; }
    else P.y = ny;
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;

  // the fire runs on every eighth note
  const e8 = Math.floor((h.bar * h.bpb + h.beat) * 2);
  if (e8 !== lastEighth) { if (lastEighth >= 0) spreadFire(); lastEighth = e8; }
  for (const [k, s] of wet) { if (s - dt <= 0) wet.delete(k); else wet.set(k, s - dt); }
  const nh = Math.min(8, Math.floor(burntTotal / 14));
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  // burners flare in a ripple, two beats each
  const beat = Math.floor(h.beat);
  for (const b of things.burners) b.on = ((beat - b.phase + 4) % 4) < 2;
  // teapots pour on their bar, a glint the beat before
  for (const tp of things.teapots) {
    const bt = Math.floor(h.beat), fr = h.beat - bt;
    tp.on = bt % 2 === tp.phase && fr < 0.5;
    tp.warn = !tp.on && (bt + 1) % 2 === tp.phase && fr > 0.5;
    if (tp.on) {
      let by = tp.y; while (by < ROWS * T && !solid(tileAt(tp.x, by + 1)) && !['r', '='].includes(tileAt(tp.x, by + 1))) by += 4;
      tp.bottom = by;
      douse(tp.x - 4, tp.x + 4, tp.y, by + 2);
      if (Math.abs(A.x - tp.x) < 10 && A.y > tp.y && A.y < by + 4) wetAish();
    }
  }
  // soup pots tip over when you run into them
  for (const p of things.pots) {
    if (!p.dir && overlaps(p.x - 7, p.x + 7, p.y - 12, p.y) && Math.abs(P.vx) > 20) { p.dir = Math.sign(P.vx); p.spill = 0; p.cp = check; say('Uh oh. Soup!', 1.4); bandHit(); }
    if (p.dir && p.spill < 2.6) {
      p.spill += dt;
      const len = Math.min(5 * T, p.spill * 9 * T), x0 = p.dir > 0 ? p.x + 6 : p.x - 6 - len, x1 = p.dir > 0 ? p.x + 6 + len : p.x - 6;
      p.zone = p.spill < 2.2 ? [x0, x1] : null;
      if (p.zone) { douse(x0, x1, p.y - 10, p.y + 2); if (A.x > x0 && A.x < x1 && Math.abs(A.y - p.y) < 14) wetAish(); }
    } else p.zone = null;
  }
  updateAish(dt);
  // the sink's cold puddle puts Aish out (it's only water to a latke); the Chanukah candles light him again
  if (A.found && !A.settled) {
    for (const q of things.puddles) if (!A.out && A.x > q.x0 && A.x < q.x1 && Math.abs(A.y - q.y) < 14) {
      A.out = true; say('Pssssst! I went out...', 2.4); bandHit();
      for (let i = 0; i < 14; i++) parts.push({ x: A.x, y: A.y - 6, vx: (Math.random() - .5) * 40, vy: -30 - Math.random() * 50, t: 1.1, c: '#c8c8d8' });
    }
    const M = things.menorah;
    // burnt out from under it, the menorah drops to whatever's below
    if (M) while (M.y < ROWS * T && !solid(tileAt(M.x, M.y + 1)) && tileAt(M.x, M.y + 1) !== '=') M.y += T;
    if (A.out && M && Math.abs(A.x - M.x) < 26 && A.y > M.y - 34 && A.y < M.y + 8) {
      A.out = false; A.cool = 0.3; say('Candles! I\'m back!', 2.4); bandHit();
      for (let i = 0; i < 16; i++) parts.push({ x: A.x, y: A.y - 6, vx: (Math.random() - .5) * 90, vy: -Math.random() * 110, t: .8, c: i % 2 ? '#ffb53a' : '#fff3c0' });
    }
  }
  // what kills you: burning things, hot ash, a flaring burner, hot tea, hot soup
  if (game.state === 'play') {
    if (scorched() && !(P.sizzle > 0.45)) sizzle();
    if (tileAt(P.x, P.y + 1) === '~' || tileAt(P.x - 5, P.y + 1) === '~' || tileAt(P.x + 5, P.y + 1) === '~' || P.y > ROWS * T) return die('ash');
    for (const b of things.burners) if (b.on && overlaps(b.x - 5, b.x + 5, b.y - 18, b.y) && !(P.sizzle > 0.45)) sizzle();
    for (const tp of things.teapots) if (tp.on && overlaps(tp.x - 3, tp.x + 3, tp.y, tp.bottom)) return die('tea');
    for (const p of things.pots) if (p.zone && overlaps(p.zone[0], p.zone[1], p.y - 6, p.y + 2)) return die('soup');
  }
  // drops, the gelt, buckets
  // singed drops fly off you: catch them before they fade
  for (const d of loose) {
    d.t -= dt; d.vy = Math.min(d.vy + 900 * dt, 300); const ny = d.y + d.vy * dt;
    if (d.vy > 0 && (solid(tileAt(d.x, ny + 4)) || 'r='.includes(tileAt(d.x, ny + 4)))) { d.vy = 0; d.vx = 0; } else d.y = ny;
    const nx = d.x + d.vx * dt; if (!solid(tileAt(nx, d.y))) d.x = nx; else d.vx = -d.vx * 0.5;
    if (d.t < 4.2 && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 12) { d.t = 0; game.drops++; parts.push({ x: d.x, y: d.y, vx: 0, vy: -40, t: .3, c: '#ffd36b' }); }
  }
  loose = loose.filter(d => d.t > 0);
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; parts.push({ x: d.x, y: d.y, vx: 0, vy: -40, t: .3, c: '#ffd36b' }); }
  const G = things.gelt;
  if (!G.got && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - (P.y - 6)) < 12) { G.got = true; game.gelt = true; bandHit(); say('Golden gelt!', 2); for (let i = 0; i < 16; i++) parts.push({ x: G.x, y: G.y, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .8, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  for (const b of things.buckets) if (Math.abs(b.x - P.x) < 14 && Math.abs(b.y - P.y) < 20 && check.x !== b.x) { check = { x: b.x, y: b.y, out: A.out }; burnt = []; b.flare = game.t; bandHit(); }
  // the kitchen
  if (!game.shout && P.y < 21 * T) { game.shout = true; if (band) band.shout(); }
  // the frying pan, once Aish is on the back burner
  if (A.settled) panT += dt;
  if (A.settled && panT > 1.2 && game.state === 'play') {
    game.state = 'won'; winT = 0; bandHit(); if (band) band.end(); say('Chanukah sameach!', 3);
    for (let i = 0; i < 30; i++) parts.push({ x: GOAL.x + (Math.random() - .5) * 60, y: GOAL.y - 40, vx: (Math.random() - .5) * 120, vy: -60 - Math.random() * 120, t: 1.2, c: i % 2 ? '#ffcf55' : '#fff3c0' });
  }
  // camera
  const target = P.x - W / 2;
  cam += (target - cam) * Math.min(1, dt * 6);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
  const ty = P.y - H * 0.58;
  camY += (ty - camY) * Math.min(1, dt * (P.vy < -200 ? 8 : 5));
  camY = Math.max(0, Math.min(ROWS * T - H, camY));
  updateParts(dt);
  flash = Math.max(0, flash - dt);
}
/** Fire doesn't kill a latke: it sizzles and pops up, two and a half jumps high. It costs two drops, which fly off (catch them). */
function sizzle() {
  P.vy = -470; P.ground = false; P.coyote = 0; P.sizzle = 0.75; P.singed = game.t; bandHit();
  for (let i = 0; i < 14; i++) parts.push({ x: P.x + (Math.random() - .5) * 10, y: P.y - 2, vx: (Math.random() - .5) * 60, vy: -20 - Math.random() * 60, t: .7, c: i % 3 ? '#d8d8e0' : '#ff9a3a' });
  for (let i = 0; i < Math.min(2, game.drops); i++) { game.drops--; loose.push({ x: P.x, y: P.y - 8, vx: (i ? 1 : -1) * (50 + Math.random() * 30), vy: -160, t: 5 }); }
  if (!game.saidSizzle) { game.saidSizzle = true; say('Hot hot hot! Boing!', 2); }
}
function wetAish() {
  if (A.wetT > 0) return;
  A.wetT = 2.5; say('Pssssst!', 1.4);
  for (let i = 0; i < 10; i++) parts.push({ x: A.x, y: A.y - 8, vx: (Math.random() - .5) * 40, vy: -40 - Math.random() * 40, t: .9, c: '#e8e8f0' });
}

function updateAish(dt) {
  A.bob += dt; A.sayT -= dt; A.cool -= dt; A.wetT -= dt;
  if (!A.found) {
    if (Math.abs(P.x - A.x) < 30 && game.state === 'play') { A.found = true; say('Aish! Wanna play?', 2.6); bandHit(); }
    return;
  }
  if (A.settled) { A.x += (GOAL.x - A.x) * Math.min(1, dt * 4); A.y += (GOAL.y - 44 - A.y) * Math.min(1, dt * 4); return; }
  A.trail.push({ x: P.x, y: P.y });
  if (A.trail.length > 600) A.trail.shift();
  const lag = 22, tgt = A.trail.length > lag ? A.trail[A.trail.length - lag] : A.trail[0];
  A.x += (tgt.x - P.face * 6 - A.x) * Math.min(1, dt * 7);
  A.y += (tgt.y - 4 - A.y) * Math.min(1, dt * 7);
  // the back burner: a much better place for a fire
  if (P.y <= 13 * T + 1 && P.ground && Math.abs(P.x - GOAL.x) < 40 && !A.out) { A.settled = true; panT = 0; say('The shamash! Me!', 3); bandHit(); return; }
  // he jumps onto anything that burns
  if (A.cool <= 0 && A.wetT <= 0 && !A.out && game.state === 'play') {
    outer: for (let ty = Math.floor((A.y - 20) / T); ty <= Math.floor((A.y + 6) / T); ty++)
      for (let tx = Math.floor((A.x - 14) / T); tx <= Math.floor((A.x + 14) / T); tx++) {
        if (tx < 0 || tx >= COLS || ty < 0 || ty >= ROWS) continue;
        const ch = map[ty][tx], tcx = tx * T + 8;
        // never right under you or ahead of you, unless it's in your way
        const gap = P.face > 0 ? tx * T - (P.x + P.w / 2) : P.x - P.w / 2 - (tx + 1) * T;
        const inWay = solid(ch) && P.ground && Math.abs(P.vx) < 8 && gap > -1 && gap < 3 && ty * T < P.y && (ty + 1) * T > P.y - P.h;
        if (ch === 'o' && A.y > ty * T + 6) continue;   // coal catches from above, where he walks
        if (ch !== 'o' && !inWay && ((tcx - P.x) * P.face > -4 || Math.abs(tcx - P.x) < 18)) continue;
        if (ignite(tx, ty)) {
          A.cool = 0.9; bandHit();
          if (!A.said[ch]) { A.said[ch] = 1; say(LINES[ch] || 'Hee hee!', 1.8); }
          for (let i = 0; i < 6; i++) parts.push({ x: tx * T + 8, y: ty * T + 8, vx: (Math.random() - .5) * 60, vy: -Math.random() * 80, t: .5, c: '#ffb53a' });
          break outer;
        }
      }
  }
}
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
function flame(x, y, s, t, k = 0) {
  const f = 1 + Math.sin(t * 17 + x + k) * 0.14;
  g.fillStyle = '#e8501a'; g.beginPath(); g.ellipse(x, y - 3.4 * s * f, 3 * s, 5 * s * f, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(x, y - 3 * s * f, 2.2 * s, 4 * s * f, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#fff3c0'; g.beginPath(); g.ellipse(x, y - 2.2 * s * f, 1.1 * s, 2.2 * s * f, 0, 0, Math.PI * 2); g.fill();
}
const ROOMS = [[42, 47, '#3a2c2a', '#45342f'], [35, 40, '#2e3348', '#373d55'], [28, 33, '#3a2e2a', '#463830'], [21, 26, '#2c3a44', '#344652'], [14, 19, '#3a3226', '#463c2e']];
const STARS = Array.from({ length: 60 }, (_, i) => [(i * 97) % (COLS * T), (i * 53) % (12 * T), i % 3]);
function draw() {
  const t = game.t, cx = Math.round(cam), cy = Math.round(camY);
  g.fillStyle = '#1c1624'; g.fillRect(0, 0, W, H);
  g.save(); g.translate(-cx, -cy);
  // the night sky over the roof
  g.fillStyle = '#141a38'; g.fillRect(0, 0, COLS * T, 13 * T);
  for (const [x, y, k] of STARS) { g.fillStyle = (Math.sin(t * 2 + x) > 0.6 && k) ? '#ffffff' : '#9aa0d0'; g.fillRect(x, y, 1, 1); }
  g.fillStyle = '#f0ecd0'; g.beginPath(); g.arc(30 * T, 3 * T, 10, 0, Math.PI * 2); g.fill(); g.fillStyle = '#141a38'; g.beginPath(); g.arc(30 * T + 5, 3 * T - 3, 9, 0, Math.PI * 2); g.fill();
  // rooms: wallpaper stripes, smoke-stained the more it's burnt
  for (const [a, b, c1, c2] of ROOMS) {
    const y0 = a * T, y1 = (b + 1) * T; if (y1 < cy || y0 > cy + H) continue;
    g.fillStyle = c1; g.fillRect(T, y0, (COLS - 2) * T, y1 - y0);
    g.fillStyle = c2; for (let x = T; x < (COLS - 1) * T; x += 12) g.fillRect(x, y0, 4, y1 - y0);
  }
  g.fillStyle = `rgba(20,10,10,${Math.min(0.45, burntTotal / 400)})`; g.fillRect(T, 14 * T, (COLS - 2) * T, 34 * T);
  // the fireplace
  { const fx = FIREPLACE.x, fy = FIREPLACE.y;
    g.fillStyle = '#4a4a54'; g.fillRect(fx - 4, 42 * T, 8, fy - 74 - 42 * T); g.fillRect(fx - 34, fy - 74, 68, 8); g.fillRect(fx - 30, fy - 66, 10, 66); g.fillRect(fx + 20, fy - 66, 10, 66);
    g.fillStyle = '#140e10'; g.fillRect(fx - 20, fy - 60, 40, 60);
    g.fillStyle = '#6b3b1b'; g.fillRect(fx - 14, fy - 5, 28, 4); g.fillRect(fx - 10, fy - 9, 20, 4); }
  // tiles
  const x0 = Math.max(0, Math.floor(cx / T)), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  const y0 = Math.max(0, Math.floor(cy / T)), y1 = Math.min(ROWS - 1, y0 + Math.ceil(H / T) + 1);
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T, k = key(x, y), burning = fire.has(k);
    if (ch === ' ') continue;
    if (ch === '#') {
      g.fillStyle = y >= 12 ? '#5a4a44' : '#6a5a58'; g.fillRect(px, py, T, T);
      g.fillStyle = 'rgba(0,0,0,.18)'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (y > 0 && map[y - 1][x] !== '#') { g.fillStyle = 'rgba(255,255,255,.12)'; g.fillRect(px, py, T, 2); }
    } else if (ch === 'c') {
      g.fillStyle = '#b8323c'; g.fillRect(px, py, T, T); g.fillStyle = '#8a1e2a'; g.fillRect(px + 3, py, 2, T); g.fillRect(px + 10, py, 2, T);
      g.fillStyle = '#e0565e'; g.fillRect(px + 6, py, 2, T);
    } else if (ch === 'b') {
      g.fillStyle = '#8a5a34'; g.fillRect(px, py + 8, T, 8); g.fillStyle = '#f0eef8'; g.fillRect(px, py + 4, T, 5);
      if (x === 18) { g.fillStyle = '#8a5a34'; g.fillRect(px, py, 4, T); }
      if (x === 19) { g.fillStyle = '#ffffff'; g.fillRect(px + 1, py + 1, 10, 4); }
      if (x >= 20) { g.fillStyle = '#5a7ac9'; g.fillRect(px, py + 3, T, 4); }
    } else if (ch === 'k') {
      g.fillStyle = '#b07a3a'; g.fillRect(px, py, T, T); g.fillStyle = '#7a4a22'; g.strokeStyle = '#7a4a22';
      g.fillRect(px, py, T, 2); g.fillRect(px, py + 14, T, 2); g.beginPath(); g.moveTo(px + 1, py + 2); g.lineTo(px + 15, py + 14); g.moveTo(px + 15, py + 2); g.lineTo(px + 1, py + 14); g.stroke();
    } else if (ch === 'w') {
      g.fillStyle = '#a0683a'; g.fillRect(px, py, T, T); g.fillStyle = '#7a4a22'; g.fillRect(px, py + 5, T, 1); g.fillRect(px, py + 11, T, 1); g.fillRect(px + (x % 3) * 5, py, 1, 5);
      g.fillStyle = '#c08a52'; g.fillRect(px, py, T, 1);
    } else if (ch === 'p') {
      g.fillStyle = '#8a5a34'; g.fillRect(px + 1, py, T - 2, T); g.fillStyle = '#6a3f22'; g.fillRect(px + 3, py + 2, T - 6, T - 4);
      g.fillStyle = '#e0b03a'; g.fillRect(px + 10, py + 7, 2, 2);
    } else if (ch === 'd') {
      g.fillStyle = '#9a6a3a'; g.fillRect(px, py, T, T); g.fillStyle = '#6a3f22'; g.fillRect(px + 4, py, 1, T); g.fillRect(px + 9, py, 1, T); g.fillRect(px, py + (y % 2 ? 4 : 11), T, 2);
      if (y === 10) { g.fillStyle = '#d9c08a'; g.fillRect(px + 2, py + 6, 3, 2); }
    } else if (ch === 'h') {
      g.fillStyle = '#6a3f22'; g.fillRect(px, py, T, T);
      const cols = ['#c9443a', '#3a7ac9', '#e0b03a', '#4aa05a', '#9a5ac9'];
      for (let i = 0; i < 4; i++) { g.fillStyle = cols[(x + y + i) % 5]; g.fillRect(px + 1 + i * 4, py + 3 + (i % 2), 3, 12 - (i % 2)); }
    } else if (ch === 'r' || ch === '=') {
      g.fillStyle = ch === 'r' ? '#c9a36a' : '#8a6a5a'; g.fillRect(px, py, T, 4); g.fillStyle = 'rgba(0,0,0,.25)'; g.fillRect(px + 7, py, 1, 4);
      if (ch === 'r') { g.fillStyle = '#e0c890'; g.fillRect(px, py - 6, T, 1); g.fillRect(px + 2, py - 6, 1, 6); }
    } else if (ch === 'B' || ch === 'K') {
      g.fillStyle = '#3a3a44'; g.fillRect(px, py, T, T); g.fillStyle = '#22222a'; g.fillRect(px + 2, py + 1, 12, 3);
      const b = things.burners.find(b => b.x === px + 8);
      const hot = (ch === 'B' && b && b.on) || (ch === 'K' && A.settled);
      g.fillStyle = hot ? '#ff7a2a' : '#6a6a78'; g.fillRect(px + 3, py + 1, 10, 1);
    } else if (ch === 'o') {
      g.fillStyle = '#2a2a30'; g.fillRect(px, py + 2, T, T - 2); g.fillStyle = '#16161a'; for (let i = 0; i < 4; i++) g.fillRect(px + 1 + i * 4, py + 3 + (i % 2) * 2, 3, 3);
      g.fillStyle = burning ? (Math.sin(t * 9 + x) > 0 ? '#ff9a3a' : '#e8501a') : '#4a2a22'; g.fillRect(px + 3, py + 4, 2, 1); g.fillRect(px + 10, py + 6, 2, 1);
    } else if (ch === '~') {
      g.fillStyle = '#5a1a10'; g.fillRect(px, py + 2, T, T - 2);
      for (let i = 0; i < T; i += 3) { g.fillStyle = Math.sin(t * 5 + x * 3 + i) > 0.3 ? '#ff7a2a' : '#c9401a'; g.fillRect(px + i, py + 2 + ((i * 7) % 5), 2, 2); }
    }
    if (wet.has(k) && !burning && FLAMMABLE.includes(ch)) { g.fillStyle = 'rgba(120,160,220,.35)'; g.fillRect(px, py, T, T); }
    if (burning) {
      g.fillStyle = 'rgba(30,10,0,.45)'; g.fillRect(px, py, T, T);
      flame(px + 5, py + 12, 1.2, t, k); flame(px + 11, py + 10, 1.0, t, k + 3);
    }
  }
  // burners flaring
  for (const b of things.burners) if (b.on) { for (let i = 0; i < 3; i++) flame(b.x - 4 + i * 4, b.y + 2, 1.3 + 0.4 * Math.sin(t * 20 + i), t, i); }
  // teapots and their tea
  for (const tp of things.teapots) {
    const x = tp.x;
    g.fillStyle = '#e8e4f0'; g.beginPath(); g.ellipse(x - 4, tp.y - 7, 8, 6, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#c9c4d8'; g.fillRect(x + 2, tp.y - 9, 7, 3); g.fillRect(x - 6, tp.y - 15, 4, 3);
    if (tp.warn) { g.fillStyle = '#d9a46a'; g.fillRect(x + 7, tp.y - 6, 2, 3); }
    if (tp.on && tp.bottom) { g.fillStyle = '#c98a4a'; g.fillRect(x + 6, tp.y - 6, 4, tp.bottom - tp.y + 6); g.fillStyle = 'rgba(255,255,255,.5)'; g.fillRect(x + 7, tp.y - 6 + ((t * 200) % 20), 1, 6);
      for (let i = 0; i < 2; i++) { g.fillStyle = 'rgba(240,240,250,.4)'; g.fillRect(x + 4 + i * 6, tp.bottom - 8 - ((t * 30 + i * 7) % 14), 2, 2); } }
  }
  // soup pots
  for (const p of things.pots) {
    const x = p.x;
    if (!p.dir) { g.fillStyle = '#9aa0b0'; g.fillRect(x - 7, p.y - 11, 14, 11); g.fillStyle = '#6a7080'; g.fillRect(x - 9, p.y - 10, 2, 2); g.fillRect(x + 7, p.y - 10, 2, 2); g.fillStyle = '#e0a040'; g.fillRect(x - 6, p.y - 12, 12, 2);
      g.fillStyle = 'rgba(240,240,250,.45)'; g.fillRect(x - 2 + Math.sin(t * 3) * 2, p.y - 18 - ((t * 12) % 6), 2, 2); }
    else { g.fillStyle = '#9aa0b0'; g.fillRect(x - 6 + p.dir * 6, p.y - 8, 12, 8); }
    if (p.zone) { g.fillStyle = '#e0a040'; g.fillRect(p.zone[0], p.y - 3, p.zone[1] - p.zone[0], 3); g.fillStyle = 'rgba(240,240,250,.4)'; for (let i = p.zone[0]; i < p.zone[1]; i += 9) g.fillRect(i, p.y - 8 - ((t * 25 + i) % 10), 2, 2); }
  }
  // the big menorah on the roof: Aish is its shamash, and it lights a candle a beat once he's up
  { const x = GOAL.x, y = GOAL.y, lit = A.settled ? Math.min(8, Math.floor(panT * 8)) : 0;
    g.fillStyle = '#d9b03a'; g.fillRect(x - 2, y - 40, 4, 40); g.fillRect(x - 14, y - 3, 28, 3);
    for (let i = 1; i <= 4; i++) { g.fillRect(x - i * 8 - 1, y - 30, 2, 10); g.fillRect(x + i * 8 - 1, y - 30, 2, 10); }
    g.fillRect(x - 34, y - 22, 68, 3);
    for (let i = 0; i < 8; i++) { const cx2 = x + (i < 4 ? -(4 - i) * 8 : (i - 3) * 8); g.fillStyle = '#f0eef8'; g.fillRect(cx2 - 1, y - 36, 3, 6); if (i < lit) flame(cx2 + 0.5, y - 36, 0.6, t, i); }
    g.fillStyle = '#d9b03a'; g.fillRect(x - 5, y - 44, 10, 3); }
  // the sink's cold puddle
  for (const q of things.puddles) { g.fillStyle = '#4a8ad0'; g.fillRect(q.x0, q.y - 2, q.x1 - q.x0, 2); g.fillStyle = 'rgba(200,230,255,.6)'; for (let i = q.x0; i < q.x1; i += 11) g.fillRect(i + ((t * 8) % 6), q.y - 2, 3, 1); }
  // the little menorah on the windowsill
  if (things.menorah) { const M = things.menorah, x = M.x, y = M.y;
    g.fillStyle = '#d9b03a'; g.fillRect(x - 1, y - 8, 2, 8); g.fillRect(x - 6, y - 1, 12, 1); g.fillRect(x - 13, y - 6, 26, 1);
    for (let i = -4; i <= 4; i++) { const cx2 = x + i * 3; g.fillStyle = '#f0eef8'; g.fillRect(cx2 - 1, i ? y - 9 : y - 11, 1, 3); flame(cx2 - 0.5, i ? y - 9 : y - 11, 0.3, t, i); } }
  // sand buckets (checkpoints)
  for (const b of things.buckets) {
    const x = b.x, fl = Math.max(0, 1 - (t - (b.flare ?? -9)) * 2);
    g.fillStyle = check.x === b.x ? '#e04a3a' : '#9a4a3a'; g.fillRect(x - 5, b.y - 10 - fl * 3, 10, 10); g.fillStyle = '#e8d08a'; g.fillRect(x - 4, b.y - 11 - fl * 3, 8, 2);
    g.fillStyle = '#ddd'; g.fillRect(x - 5, b.y - 13 - fl * 3, 10, 1);
  }
  // drops, the gelt
  for (const d of loose) if (d.t > 1.2 || Math.floor(d.t * 8) % 2) {
    const x = d.x, yy = d.y;
    g.fillStyle = '#ffcf55'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill();
  }
  for (const d of things.drops) if (!d.got) {
    const yy = d.y + Math.sin(t * 3 + d.x) * 1.5, x = d.x;
    g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill();
  }
  const G = things.gelt; if (!G.got) { g.fillStyle = '#ffd700'; g.beginPath(); g.ellipse(G.x, G.y + Math.sin(t * 4) * 1.5, 6, 6, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#b8860b'; g.fillRect(G.x - 1, G.y - 3, 2, 6); }
  // Aish
  { const s = (A.found ? 1.6 + Math.min(1.6, burntTotal / 80) : 1.1) * (A.wetT > 0 ? 0.6 : 1), x = A.x, y = A.y + Math.sin(A.bob * 8) * 1;
    if (A.out) { g.fillStyle = '#6a2a1a'; g.beginPath(); g.ellipse(x, y + 1, 4, 3, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = Math.sin(t * 6) > 0 ? '#ff6a2a' : '#c9401a'; g.fillRect(x - 1, y, 2, 2);
      g.fillStyle = 'rgba(200,200,215,.5)'; g.fillRect(x - 1 + Math.sin(t * 3) * 2, y - 6 - ((t * 10) % 8), 2, 2); }
    else if (A.found || Math.floor(t * 2) % 2) flame(x, y + 4, s, t); else flame(x, y + 4, 0.6, t);
    g.fillStyle = '#1a1020'; const ey = y + 4 - 3.2 * s;
    if (A.found && !A.out) { g.fillRect(Math.round(x - 2 * s + P.face), Math.round(ey), 2, 2); g.fillRect(Math.round(x + 1 * s + P.face), Math.round(ey), 2, 2); g.fillRect(Math.round(x - 1 + P.face), Math.round(ey + 3), 3, 1); }
    else if (!A.found) { g.fillStyle = '#fff3c0'; g.font = '8px "Press Start 2P"'; g.fillText('z', x + 8, y - 12 - (t * 6) % 6); } }
  // latke
  if (game.state !== 'title') {
    const lx = Math.round(P.x - 8), ly = Math.round(P.y - 11);
    g.fillStyle = '#6e3f0f';
    const ph = Math.sin(P.walk);
    if (P.ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save();
    if (P.face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    const squash = P.ground ? 0 : (P.vy < 0 ? -1 : 1);
    g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1 - squash, 16, 11 + squash);
    if (P.sizzle > 0) { g.fillStyle = `rgba(255,110,30,${(P.sizzle * 0.7).toFixed(2)})`; g.fillRect(lx + 2, ly + 1 - squash, 12, 8); }
    g.restore();
  }
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  g.restore();
  if (flash > 0) { g.fillStyle = `rgba(255,120,40,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  if (A.sayT > 0 && A.say) bubble(A.say, A.x - cx, A.y - 26 - cy);
  // HUD
  g.font = '8px "Press Start 2P"';
  if (game.state === 'play') {
    g.fillStyle = '#f2cf6e'; const s = '•' + game.drops + (game.deaths ? '  ✕' + game.deaths : ''); g.fillText(s, W - 8 - g.measureText(s).width, 16);
    g.fillStyle = 'rgba(0,0,0,.4)'; g.fillRect(8, 8, 66, 8); g.fillStyle = '#ff7a2a'; g.fillRect(9, 9, Math.round(64 * heat / 8), 6);
  }
  if (game.state === 'title') card(['AISH', '', 'Fire is hot.', 'It sends you flying.', '', 'Climb the house', 'to the roof.', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1) card(['CHANUKAH SAMEACH!', '', 'Aish up top, the shamash,', 'the latke on the roof.', '', 'oil drops ' + game.drops + '   crispy ' + game.deaths, game.gelt ? 'and the GOLDEN GELT!' : 'the gelt hides behind a little door...', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 2.5 ? 'tap to play again' : '']);
}
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(4, y - 14));
  g.fillStyle = '#fff6ec'; g.fillRect(bx, by, w, 14); g.fillRect(Math.round(x) - 2, by + 14, 4, 3);
  g.fillStyle = '#3a1a10'; g.fillText(text, bx + 5, by + 11);
}
function card(lines) {
  g.fillStyle = 'rgba(20,8,6,.84)'; g.fillRect(40, 26, W - 80, H - 52);
  g.strokeStyle = '#ff9a3a'; g.strokeRect(40.5, 26.5, W - 81, H - 53);
  g.font = '8px "Press Start 2P"';
  lines.forEach((l, i) => { g.fillStyle = i === 0 ? '#ff9a3a' : '#f6eee8'; const w = g.measureText(l).width; g.fillText(l, Math.round((W - w) / 2), 48 + i * 15); });
}

// The portrait pad: buttons under the game when the phone is upright.
for (const b of document.querySelectorAll('#pad button')) {
  const k = b.dataset.k, on = v => e => { e.preventDefault(); keys[k] = v; b.classList.toggle('on', v); if (v) onAny(); };
  b.addEventListener('pointerdown', e => { try { b.setPointerCapture(e.pointerId); } catch (_) {} on(true)(e); });
  for (const ev of ['pointerup', 'pointercancel', 'lostpointercapture']) b.addEventListener(ev, on(false));
  b.addEventListener('contextmenu', e => e.preventDefault());
}
let last = performance.now();
function frame(now) {
  let dt = Math.min(0.05, (now - last) / 1000); last = now;
  try { while (dt > 0) { const s = Math.min(dt, 1 / 120); update(s); dt -= s; } draw(); }
  catch (e) { showErr(e); return; }
  host.frame(frame);
}
window.TEST = { update, draw, keys, die, heard, game, P, A, things, map, fire, get check() { return check; }, get cam() { return cam; }, get band() { return band; }, set band(b) { band = b; }, loadBand: async rate => { band = new host.Band(rate, 3, true); }, GOAL, T, get camY() { return camY; } };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
