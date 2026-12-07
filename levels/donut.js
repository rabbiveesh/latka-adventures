// The Donut Descent: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('donut', {
  css: `
#tl { left: 0; width: 22%; } #tr { left: 22%; width: 22%; } #tj { right: 0; width: 50%; }
#pad { grid-template-columns: 1fr 1fr 1.3fr; }
#pad button { font-size: 22px; }
`,
  box: `<canvas id="c" width="384" height="320"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="j">JUMP</button></div>`,
}, host => {
'use strict';
const $ = id => document.getElementById(id);
const cv = $('c'), g = cv.getContext('2d');
const W = 384, H = 320, T = 16;
g.imageSmoothingEnabled = false;
function showErr(e) { $('err').textContent += String(e && e.stack || e) + '\n'; }

function sprite(rows, pal) {
  const c = document.createElement('canvas'); c.width = rows[0].length; c.height = rows.length;
  const x = c.getContext('2d');
  rows.forEach((r, y) => [...r].forEach((ch, i) => { if (pal[ch]) { x.fillStyle = pal[ch]; x.fillRect(i, y, 1, 1); } }));
  return c;
}
const LATKE_PAL = { o: '#6e3f0f', L: '#d9a441', l: '#a86f22', y: '#f2cf6e', w: '#fff', k: '#1a1020', m: '#5a2a0a', p: '#f39aa8' };
const LATKE = sprite([
  '....oooooooo....',
  '..ooLLyyyLLLoo..',
  '.oLLyLLlLLLLLLo.',
  'oLLLLLLLLLlLLLLo',
  'oLlLwwLLLLwwLLLo',
  'oLLLwkLLLLwkLlLo',
  'oLLpLLLLLLLLpLLo',
  'oLlLLLLmmmmLLLLo',
  '.oLLLLLLmmLLLlo.',
  '..ooLLlLLLLLoo..',
  '....oooooooo....',
], LATKE_PAL);

const DPAL = { k: '#6b3b1b', r: '#2b5fb0', R: '#5a8ae0', w: '#f2f2ff' };
const DREIDEL = [sprite(['....kk....','....kk....','.rrrrrrrr.','rRRRRRRRrr','rRwwwwRRrr','rRRRRwRRrr','rRRRRwRRrr','rRwwwwRRrr','.rRRRRRrr.','..rRRRrr..','...rRrr...','....rr....'], DPAL),
  sprite(['....kk....','....kk....','.rrrrrrrr.','rrRRRRRRRr','rrRwwRRRRr','rrRwRwRRRr','rrRwRRwRRr','rrRwRRRwRr','.rrRRRRRr.','..rrRRRr..','...rrRr...','....rr....'], DPAL)];
// Flavours: glaze, dough, topping.
const GOLDEN = { name: 'golden', glaze: '#ffd700', dot: '#fff6c0' };
const FLAVOURS = [
  { name: 'jelly', glaze: '#f4e8f0', top: '#e8344e', dot: '#ffffff' },
  { name: 'chocolate', glaze: '#5a3420', top: '#5a3420', dot: '#f2d6a8' },
  { name: 'powdered sugar', glaze: '#ffffff', top: '#f6f0ff', dot: '#e8d8f0' },
  { name: 'caramel', glaze: '#d58a2e', top: '#d58a2e', dot: '#fff0c8' },
  { name: 'sprinkles', glaze: '#ff9ac8', top: '#ff9ac8', dot: 'rainbow' },
  { name: 'pistachio', glaze: '#9cc76a', top: '#9cc76a', dot: '#e8ffd0' },
];
function drawDonut(x, y, f, r = 6, t = 0) {
  // dough
  g.fillStyle = '#c98a3e'; g.beginPath(); g.ellipse(x, y, r + 1, r * 0.72 + 1, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = f.glaze; g.beginPath(); g.ellipse(x, y - 1, r, r * 0.6, 0, 0, Math.PI * 2); g.fill();
  if (f.name === 'jelly' || f.name === 'powdered sugar') { g.fillStyle = f.name === 'jelly' ? '#e8344e' : '#e8344e'; g.fillRect(Math.round(x) - 1, Math.round(y - r * 0.6) - 1, 3, 2); }
  else { g.fillStyle = '#7a4a22'; g.beginPath(); g.ellipse(x, y - 1, r * 0.32, r * 0.2, 0, 0, Math.PI * 2); g.fill(); }
  const cols = ['#ff4d4d', '#ffd84d', '#4dd2ff', '#7dff6b', '#d27dff'];
  for (let i = 0; i < 5; i++) {
    const a = i * 1.3 + 0.4;
    g.fillStyle = f.dot === 'rainbow' ? cols[i] : f.dot;
    g.fillRect(Math.round(x + Math.cos(a) * r * 0.62), Math.round(y - 1 + Math.sin(a) * r * 0.36), 1, 1);
  }
}

// ---------- the tower ----------
const COLS = 40, ROOM = 12, NROOMS = 6, ROWS = ROOM * (NROOMS + 1) + 2;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
box(0, COLS - 1, 0, 0, '#'); box(0, 0, 0, ROWS - 1, '#'); box(COLS - 1, COLS - 1, 0, ROWS - 1, '#'); box(0, COLS - 1, ROWS - 2, ROWS - 1, '#');
const things = { drops: [], donuts: [], dreidels: [], fans: [], lifts: [], drips: [], lamps: [], golden: null };
const fy = k => ROOM * (k + 1);              // floor k's floor row
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const donut = (k, x, y) => things.donuts.push({ x: x * T + 8, y: (y + 1) * T - 7, f: FLAVOURS[k], eaten: false, k });
const cushion = (x, y) => box(x, x + 1, y, y, 'O');
const dreidel = (x, y, l, r, vx = 26) => things.dreidels.push({ x: x * T + 8, y: (y + 1) * T, l: l * T, r: (r + 1) * T, vx, alive: true, sp: 0, vy: 0, home: [x * T + 8, (y + 1) * T, vx] });
const bump = (x, k) => set(x, fy(k) - 1, '#');
const arc = (x0, x1, y) => { for (let x = x0; x <= x1; x++) drop(x, y - (x > x0 && x < x1 ? 1 : 0)); };
// a sugar sifter blowing sideways: it pushes you while you're lighter than its dots
const fan = (x0, x1, y0, y1, dir, thr) => things.fans.push({ x0: x0 * T, x1: (x1 + 1) * T, y0: y0 * T, y1: (y1 + 1) * T, dir, thr });
// a proofing-oven updraft: it lifts you while you're lighter than its dots
const lift = (x0, x1, top, floorRow, thr) => things.lifts.push({ x0: x0 * T, x1: (x1 + 1) * T, top: top * T, bottom: floorRow * T, thr });
// a pipe dripping hot oil on every other bar
const drip = (x, y, phase) => things.drips.push({ x: x * T + 8, y: y * T, phase, last: -1, live: [] });
const lamp = (x, y) => things.lamps.push({ x: x * T + 8, y: (y + 1) * T });
const oilPit = (k, x0, x1) => box(x0, x1, fy(k), fy(k), '~');
const pastry = (x, y0, y1, s) => box(x, x, y0, y1, String(s));
for (let k = 0; k < NROOMS; k++) box(1, COLS - 2, fy(k), fy(k), '#');
const patch = (k, x0, x1) => box(x0, x1, fy(k), fy(k), String(k + 1));
let f;
// FLOOR 6, the counter. The meringue holds you; light things float (a chimney to the pantry, where the golden
// sufganiyah hides: only while you're thin); the first dreidel; a cushion; the donut; the meringue gives way.
f = fy(0);
box(3, 10, 4, 4, '#'); box(11, 11, 4, 8, '#'); box(14, 14, 1, 8, '#');
lift(12, 13, 1, f - 1, 1);
things.golden = { x: 4 * T + 8, y: 4 * T - 7, got: false };
for (let x = 6; x <= 9; x++) drop(x, 3);
bump(16, 0); bump(24, 0); dreidel(20, f - 1, 17, 23); arc(17, 23, f - 4);
cushion(27, f - 1); for (const y of [f - 6, f - 7]) { drop(27, y); drop(28, y); }
box(31, 33, f - 1, f - 1, '#'); donut(0, 32, f - 2);
patch(0, 35, 37);
// FLOOR 5, the sifter. Sugar blows you back while you're light. Fork: float up the thin chimney (you're still
// thin enough) and run the attic past a hot drip, or bounce onto the pillars and hop across above the gust.
f = fy(1);
fan(13, 21, f - 2, f - 1, 1, 2);
box(31, 31, f - 8, f - 3, '#'); box(34, 34, f - 8, f - 3, '#'); lift(32, 33, f - 11, f - 1, 2);
box(4, 31, f - 9, f - 9, '#'); for (let x = 6; x <= 30; x += 2) drop(x, f - 10); drip(19, f - 11, 0);
cushion(27, f - 1);
box(22, 24, f - 2, f - 1, '#'); box(16, 18, f - 2, f - 1, '#'); box(10, 12, f - 2, f - 1, '#');
for (const x of [20, 17, 14, 11]) drop(x, f - 5);
patch(1, 1, 6); donut(1, 4, f - 1);
// FLOOR 4, the fryer line. Hot oil now. A nerve fork: the wafer bridge (it crumbles behind you, oil drops on it)
// or the floor (oil and a dreidel). A lamp, then a cushion up to the donut.
f = fy(2);
oilPit(2, 9, 10); drop(10, f - 3);
cushion(13, f - 1);
box(17, 27, f - 5, f - 5, 'w'); for (let x = 18; x <= 26; x++) drop(x, f - 6);
oilPit(2, 17, 18); bump(21, 2); dreidel(24, f - 1, 22, 26); bump(27, 2);
lamp(28, f - 1);
cushion(29, f - 1); box(33, 36, f - 5, f - 5, '='); donut(2, 35, f - 6);
patch(2, 33, 38);
// FLOOR 3, the proofing room. Heavy now: barge through pastry, the sifter can't move you. The oven's updraft
// lifts you one last time, up to the donut; eat it and you're too heavy to float.
f = fy(3);
pastry(31, f - 3, f - 1, 3);
fan(22, 29, f - 3, f - 1, 1, 3); oilPit(3, 25, 26);
pastry(14, f - 3, f - 1, 2); dreidel(18, f - 1, 15, 20); bump(21, 3); arc(15, 20, f - 4);
lift(11, 12, f - 11, f, 4); for (let y = f - 8; y <= f - 4; y += 2) drop(11, y);
box(3, 9, f - 8, f - 8, '='); donut(3, 5, f - 9);
patch(3, 1, 7);
// FLOOR 2, the drip line. Hot drips on the beat, oil, a pastry wall; fork: bounce to the shelf (oil drops)
// or run the dreidels on the floor. The donut hangs over the last cushion.
f = fy(4);
drip(9, f - 11, 0); drip(12, f - 11, 1);
oilPit(4, 15, 16);
pastry(19, f - 3, f - 1, 4);
cushion(21, f - 1); box(25, 31, f - 7, f - 7, '='); for (let x = 26; x <= 30; x += 2) drop(x, f - 8); drop(23, f - 9); drop(24, f - 9);
dreidel(25, f - 1, 23, 31); dreidel(29, f - 1, 23, 31, -30);
lamp(32, f - 1);
cushion(34, f - 1); donut(4, 35, f - 8); things.donuts[4].x -= 8;
patch(4, 36, 38);
// FLOOR 1, the tray (the band shouts). Everything at once: a pastry wall, a sifter that still beats you
// (bounce over it, a cushion on a pillar), two dreidels, the donut up on a shelf, the tray.
f = fy(5);
pastry(33, f - 3, f - 1, 5);
fan(26, 28, f - 3, f - 1, 1, 6);
cushion(29, f - 1); box(22, 25, f - 4, f - 1, '#'); cushion(22, f - 5);
for (const x of [26, 21, 17]) drop(x, f - 8);
dreidel(10, f - 1, 8, 16); dreidel(14, f - 1, 8, 16, -30); bump(7, 5); bump(17, 5);
cushion(9, f - 1); box(4, 7, f - 8, f - 8, '='); donut(5, 5, f - 9);
patch(5, 1, 6);
// THE FRYER. Too heavy to jump it, so the donuts do the work: jump, then jump again in the air to toss the
// front donut of your chain into the oil. Sufganiyot float. Bounce on it before it sinks, toss the next one.
// A sugar bowl halfway, a hot drip over the far half, then the kitchen door.
f = ROWS - 3;
box(1, COLS - 2, f, f, '~');
box(1, 7, f - 3, f, '#');
box(18, 20, f - 2, f, '#');
box(33, COLS - 2, f - 3, f, '#');
drip(26, f - 10, 0);
for (const x of [10, 13, 23, 26, 29]) drop(x, f - 6);
lamp(19, f - 3);
const DOOR = { x: 36 * T, y: (f - 3) * T };
const OIL_Y = (ROWS - 3) * T;

const solid = ch => ch === '#' || ch === 'O' || ch === 'w' || (ch >= '1' && ch <= '6');
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0) return '#'; if (y >= ROWS) return '#'; return map[y][x]; }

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
      band.fill(l, r); if (muted) { l.fill(0); r.fill(0); }
      const c = band.clock();
      clk = { beat: c[0], bpb: c[1], bpm: c[2], bar: c[5], end: e.playbackTime + e.outputBuffer.duration };
    }
    catch (err) { l.fill(0); r.fill(0); band = null; showErr(err); }
  };
  node.connect(gain);
  await ctx.resume();
  try { await loadBand(ctx.sampleRate); band.set_weight(eaten()); } catch (err) { showErr(err); }
}
async function loadBand(rate) {
  band = new host.Band(rate, 5);
}
const bandHit = () => { if (band) band.hit(); };
let fakeT = 0;
/** What's heard now: bar (absolute) and beat in the bar. */
function heard() {
  if (window.HEARD) return window.HEARD();
  if (clk && ctx) {
    let beat = clk.beat - (clk.end - ctx.currentTime) * clk.bpm / 60, bar = clk.bar;
    while (beat < 0) { beat += clk.bpb; bar--; }
    return { bar, beat, bpb: clk.bpb, bpm: clk.bpm };
  }
  const b = fakeT * 200 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, bpm: 200 };
}

// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', Space: 'j', KeyZ: 'j', KeyX: 'j' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'KeyR' && game.state === 'play') die();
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
for (const id of Object.keys(touchKeys)) $(id).addEventListener('touchstart', e => { e.preventDefault(); for (const t of e.changedTouches) touches.set(t.identifier, touchKeys[id]); touchUpdate(); onAny(); }, { passive: false });
$('touch').addEventListener('touchmove', e => {
  e.preventDefault();
  for (const t of e.changedTouches) { const el = document.elementFromPoint(t.clientX, t.clientY); if (el && touchKeys[el.id]) touches.set(t.identifier, touchKeys[el.id]); else touches.delete(t.identifier); }
  touchUpdate();
}, { passive: false });
const touchEnd = e => { for (const t of e.changedTouches) touches.delete(t.identifier); touchUpdate(); };
$('touch').addEventListener('touchend', touchEnd); $('touch').addEventListener('touchcancel', touchEnd);
cv.addEventListener('mousedown', () => onAny());

// ---------- the game ----------
const game = { state: 'title', t: 0, drops: 0, timer: 0, msg: '', msgT: 0, deaths: 0, golden: false, room: -1, shout: false, rode: false };
// the dumbwaiter: from the fryer ledge up to the counter at the top, once
const DUMB = { x: 2 * T, bottom: (ROWS - 6) * T, top: fy(0) * T, dur: 3.4 };
let ride = null;
const P = { x: 6 * T + 8, y: (ROWS - 6) * T, vx: 0, vy: 0, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, squash: 0, trail: [] };
let camX = COLS * T - 384, camY = (ROWS - 6) * T - 320 * 0.45, parts = [], crumbling = [], shake = 0, sploosh = 0, flash = 0;
let check = { x: P.x, y: P.y };
let floats = [], tossHint = 0;
const chainOf = () => things.donuts.filter(d => d.eaten && !d.thrown);
/** Toss the front donut of the chain (flavours first, the golden one last) into the oil below. */
function toss() {
  const d = chainOf().sort((a, b) => a.k - b.k)[0];
  if (!d) return false;
  d.thrown = true;
  // it flies to where you'll come down: the oil under the end of your hop
  P.vy = Math.min(P.vy, -110); P.bouncing = true;
  const top = OIL_Y - 3, drop = Math.max(0, top - P.y), tFall = (-P.vy + Math.sqrt(P.vy * P.vy + 1800 * drop)) / 900;
  const tx = Math.max(T, Math.min(COLS * T - T, P.x + P.vx * tFall));
  floats.push({ d, x: tx, y: OIL_Y + 2, fx: d.x, fy: d.y, a: 0, life: d.k === 6 ? Infinity : 4.2, sink: 0, sq: 0 });
  bandHit();
  return true;
}
const wafers = new Map();   // tile key -> { x, y, t (crumbles at 0), gone (regrows at 0) }
const roomOf = y => Math.floor((y - 1) / (ROOM * T));
function die(why = 'restart') {
  game.deaths++; game.why = why + ' at ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1) + ' vy ' + P.vy.toFixed(0) + ' d ' + things.dreidels.map(d => (d.x / T).toFixed(1) + ',' + (d.y / T).toFixed(1)).join(' '); flash = 0.3; shake = 0.25;
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: P.y - 6, vx: (Math.random() - .5) * 140, vy: -Math.random() * 170, t: .8, c: i % 2 ? '#f2cf6e' : '#ff9a3a' });
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0; P.bouncing = false;
  P.trail = P.trail.map(() => ({ x: P.x, y: P.y }));
  for (const d of things.dreidels) { [d.x, d.y, d.vx] = d.home; d.alive = true; d.vy = 0; }
  for (const d of things.donuts) d.thrown = false;
  floats = [];
  for (const d of things.drips) d.live = [];
}
const eaten = () => things.donuts.filter(d => d.eaten && d.k < 6).length;
const size = () => { const e = eaten(); return { w: 12 + 2 * e, h: 11 + e }; };
const runMax = () => 108 - 5 * eaten();
const jumpV = () => 300 - 22 * eaten();
const bounceV = () => 350 + 35 * eaten();
function say(m, s = 2.4) { game.msg = m; game.msgT = s; }

function onAny() {
  if (game.state === 'title') { game.state = 'play'; say('Hungry...', 2); startAudio().catch(showErr); }
  else if (game.state === 'won' && game.winT > 2.5) host.done();
}

function collides(x, y, w, h) {
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solid(tileAt(tx * T + 1, ty * T + 1))) return true;
  return false;
}

function update(dt) {
  game.t += dt; fakeT += dt;
  if (game.state === 'title') return;
  if (game.state === 'won') { game.winT += dt; sploosh += dt; updateParts(dt); return; }
  if (ride) {
    ride.t += dt; game.msgT -= dt; game.timer += dt; const u = Math.min(1, ride.t / DUMB.dur), e = u < 0.5 ? 2 * u * u : 1 - 2 * (1 - u) * (1 - u);
    P.x = DUMB.x + 8; P.y = DUMB.bottom + (DUMB.top - DUMB.bottom) * e; P.vx = P.vy = 0; P.ground = true;
    P.trail.push({ x: P.x, y: P.y }); if (P.trail.length > 900) P.trail.shift();
    camX += (P.x - W / 2 - camX) * Math.min(1, dt * 6); camX = Math.max(0, Math.min(COLS * T - W, camX));
    camY = Math.max(0, Math.min(ROWS * T - H, P.y - H * 0.45));
    if (u >= 1) { ride = null; game.rode = true; game.room = 0; P.x = 2.5 * T + 8; check = { x: P.x, y: P.y }; bandHit(); say('Ding! Eat a donut!', 2.2); }
    updateParts(dt); return;
  }
  if (!game.rode && game.state === 'play' && P.ground && P.x < DUMB.x + 14 && roomOf(P.y) === 6) { ride = { t: 0 }; bandHit(); }
  game.timer += dt; game.msgT -= dt;
  const { w, h } = size();
  if (collides(P.x, P.y, w, h)) {
    for (const [ox, oy] of [[0, -4], [-4, 0], [4, 0], [-8, 0], [8, 0], [0, -T], [-12, 0], [12, 0]]) if (!collides(P.x + ox, P.y + oy, w, h)) { P.x += ox; P.y += oy; break; }
  }
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = runMax(), acc = P.ground ? 900 : 620, e = eaten();
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  // the sifters blow you sideways while you're lighter than their dots
  for (const F of things.fans) if (e < F.thr && P.x > F.x0 && P.x < F.x1 && P.y > F.y0 && P.y - h < F.y1) { P.vx = Math.max(-160, Math.min(160, P.vx + F.dir * 1400 * dt)); F.on = 0.2; }
  // the ovens' updrafts lift you while you're lighter than their dots
  let lifted = false;
  for (const L of things.lifts) if (e < L.thr && P.x > L.x0 && P.x < L.x1 && P.y > L.top && P.y - h < L.bottom) lifted = L;
  if (keys.j && !P.jumpHeld) {
    if (!P.ground && P.coyote <= 0 && roomOf(P.y) === 6 && game.state === 'play' && toss()) P.buffer = 0;
    else P.buffer = 0.12;
  }
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -jumpV(); P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120 && !P.bouncing) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  if (lifted) { P.vy = Math.max(P.vy - 2400 * dt, -230); P.ground = false; P.bouncing = true; }
  if (P.vy >= 0) P.bouncing = false;
  const nx = P.x + P.vx * dt;
  if (!collides(nx, P.y, w, h)) P.x = nx;
  else {
    const hit = blockers(nx, P.y, w, h);
    if (Math.abs(P.vx) > 30 && hit.length && hit.every(([x, y]) => map[y][x] >= '1' && map[y][x] <= '6' && +map[y][x] <= e)) {
      for (const [x, y] of hit) crumble(x, y, 0.04);
      P.vx *= 0.3; P.squash = 0.15;
    } else P.vx = 0;
  }
  const ny = P.y + P.vy * dt;
  P.ground = false;
  if (P.vy > 0) {
    let landed = null, on = [];
    for (const ex of [P.x - w / 2 + 0.01, P.x, P.x + w / 2 - 0.01]) {
      const ty = Math.floor(ny / T), ch = tileAt(ex, ny);
      if (solid(ch) || (ch === '=' && P.y <= ty * T + 0.5)) { landed = ty * T; on.push({ ch, tx: Math.floor(ex / T), ty }); }
    }
    if (landed !== null && ny >= landed) {
      const fall = P.vy;
      P.y = landed; P.vy = 0; P.ground = true;
      if (on.some(o => o.ch === 'O')) {
        P.vy = -bounceV(); P.ground = false; P.bouncing = true; P.squash = 0.2; bandHit();
        const o = on.find(o => o.ch === 'O');
        for (let i = 0; i < 8; i++) parts.push({ x: P.x + (Math.random() - .5) * 16, y: P.y, vx: (Math.random() - .5) * 60, vy: -Math.random() * 40, t: .4, c: '#fff8' });
        cushionSquish[o.ty * COLS + o.tx - (map[o.ty][o.tx - 1] === 'O' && (o.tx % 2 === 0) ? 1 : 0)] = 0.25;
      } else if (fall > 200) P.squash = 0.12;
      for (const o of on) if (o.ch >= '1' && o.ch <= '6' && eaten() >= +o.ch) crumble(o.tx, o.ty);
      for (const o of on) if (o.ch === 'w' && !wafers.has(o.ty * COLS + o.tx)) { wafers.set(o.ty * COLS + o.tx, { x: o.tx, y: o.ty, t: 0.35, gone: 0 }); }
      // a checkpoint: the first solid ground in each room
      const r = roomOf(P.y);
      if (game.rode && r > game.room && on.every(o => o.ch === '#' || o.ch === '=')) {
        game.room = r; check = { x: P.x, y: P.y };
        if (r === 5 && !game.shout) { game.shout = true; if (band) band.shout(); say('The last floor!', 1.6); }
      }
    } else P.y = ny;
  } else {
    if (collides(P.x, ny, w, h)) { P.y = Math.floor((ny - h) / T + 1) * T + h; P.vy = 0; }
    else P.y = ny;
  }
  // floating sufganiyot: bounce on them
  for (const F of floats) {
    F.a = Math.min(1, F.a + dt / 0.2);
    if (F.a < 1) continue;
    F.life -= dt; if (F.life <= 0) F.sink += dt;
    F.sq = Math.max(0, F.sq - dt);
    const top = F.y - 5 + Math.sin(game.t * 5 + F.x) * 1.2 + F.sink * 14;
    if (F.sink < 0.3 && P.vy > 0 && Math.abs(P.x - F.x) < w / 2 + 11 && P.y >= top && P.y - P.vy * dt <= top + 4) {
      P.y = top; P.vy = F.d.k === 6 ? -480 : -430; P.bouncing = true; P.ground = false; P.squash = 0.18; F.sq = 0.25; bandHit();
      for (let i = 0; i < 6; i++) parts.push({ x: F.x + (Math.random() - .5) * 20, y: F.y, vx: (Math.random() - .5) * 80, vy: -Math.random() * 90, t: .5, c: '#ffcf55' });
    }
  }
  floats = floats.filter(F => F.sink < 0.8);
  P.squash = Math.max(0, P.squash - dt);
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  P.trail.push({ x: P.x, y: P.y }); if (P.trail.length > 900) P.trail.shift();
  // the kitchen door
  if (P.x > DOOR.x + 6 && roomOf(P.y) === 6 && P.y <= DOOR.y + 1 && game.state === 'play') {
    game.state = 'won'; game.winT = 0; sploosh = 0; bandHit(); if (band) band.end();
    for (let i = 0; i < 40; i++) parts.push({ x: DOOR.x + 13 + (Math.random() - .5) * 20, y: DOOR.y - 20, vx: (Math.random() - .5) * 160, vy: -80 - Math.random() * 160, t: 1.4, c: i % 3 ? '#ffffff' : '#ffe9a8' });
  }
  if (game.rode && roomOf(P.y) === 6 && P.ground && tossHint === 0 && game.state === 'play') { tossHint = 1; say('Jump, then jump again!', 2.6); }
  // hot oil in the floors (the fryer at the bottom is the goal)
  if (game.state === 'play') for (const ex of [P.x - w / 2 + 1, P.x, P.x + w / 2 - 1]) {
    const ty = Math.floor((P.y - 2) / T);
    if (tileAt(ex, P.y - 2) === '~') { die('oil'); return; }
  }
  // wafers crack under you, and grow back once you're off them
  for (const [k, wf] of wafers) {
    if (wf.t > 0) { wf.t -= dt; if (wf.t <= 0) { set(wf.x, wf.y, ' '); wf.gone = 3; for (let i = 0; i < 4; i++) parts.push({ x: wf.x * T + Math.random() * T, y: wf.y * T + 3, vx: (Math.random() - .5) * 40, vy: -Math.random() * 40, t: .8, c: '#f3d9a0' }); } }
    else if ((wf.gone -= dt) <= 0) {
      const over = Math.abs(P.x - (wf.x * T + 8)) < w / 2 + 8 && P.y > wf.y * T && P.y - h < (wf.y + 1) * T;
      if (!over) { set(wf.x, wf.y, 'w'); wafers.delete(k); }
    }
  }
  // hot drips, every other bar on the ONE
  const hb = heard();
  for (const D of things.drips) {
    if (hb.bar !== D.last) { D.last = hb.bar; if (((hb.bar % 2) + 2) % 2 === D.phase) D.live.push({ x: D.x, y: D.y + 6, vy: 40 }); }
    D.warn = (((hb.bar % 2) + 2) % 2 !== D.phase) && hb.beat > hb.bpb - 1.2;
    for (const o of D.live) {
      o.vy += 600 * dt; o.y += o.vy * dt;
      if (solid(tileAt(o.x, o.y + 3)) || tileAt(o.x, o.y + 3) === '=' || tileAt(o.x, o.y + 3) === '~') { o.dead = true; for (let i = 0; i < 5; i++) parts.push({ x: o.x, y: o.y, vx: (Math.random() - .5) * 70, vy: -Math.random() * 70, t: .4, c: '#ffb53a' }); }
      else if (game.state === 'play' && Math.abs(o.x - P.x) < w / 2 + 2 && o.y > P.y - h - 3 && o.y < P.y + 2) { die('drip'); return; }
    }
    D.live = D.live.filter(o => !o.dead);
  }
  // lamps are checkpoints
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 14 && Math.abs(l.y - P.y) < 20 && check.x !== l.x) { check = { x: l.x, y: l.y }; l.flare = game.t; bandHit(); for (let i = 0; i < 10; i++) parts.push({ x: l.x + 5, y: l.y - 10, vx: (Math.random() - .5) * 60, vy: -40 - Math.random() * 70, t: .6, c: i % 2 ? '#ffb53a' : '#fff3c0' }); }
  // the golden sufganiyah
  const G = things.golden;
  if (G && !G.got && Math.abs(G.x - P.x) < w / 2 + 7 && Math.abs(G.y - (P.y - h / 2)) < h / 2 + 8) { G.got = true; game.golden = true; things.donuts.push({ x: G.x, y: G.y, f: GOLDEN, eaten: true, k: 6 }); bandHit(); say('The golden sufganiyah!', 2.4); for (let i = 0; i < 20; i++) parts.push({ x: G.x, y: G.y, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .9, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  // drops
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < w / 2 + 4 && Math.abs(d.y - (P.y - h / 2)) < h / 2 + 5) { d.got = true; game.drops++; parts.push({ x: d.x, y: d.y, vx: 0, vy: -40, t: .3, c: '#ffd36b' }); }
  // donuts
  for (const d of things.donuts) if (!d.eaten && Math.abs(d.x - P.x) < w / 2 + 6 && Math.abs(d.y - (P.y - h / 2)) < h / 2 + 7) {
    d.eaten = true; P.squash = 0.25; bandHit();
    if (band) band.set_weight(eaten());
    const n = eaten();
    say(['Mmm, jelly!', 'Chocolate!', 'Powdered sugar!', 'Caramel!', 'Sprinkles!', 'Pistachio!'][d.k] + (n === 1 ? ' (heavier...)' : ''), 2);
    for (let i = 0; i < 12; i++) parts.push({ x: d.x, y: d.y, vx: (Math.random() - .5) * 90, vy: -Math.random() * 90, t: .6, c: d.f.glaze });
  }
  // crumbling floors
  for (const c of crumbling) {
    c.t -= dt;
    if (c.t <= 0 && !c.done) {
      c.done = true;
      for (const [x, y] of c.tiles) { set(x, y, ' '); for (let i = 0; i < 3; i++) parts.push({ x: x * T + Math.random() * T, y: y * T + Math.random() * 6, vx: (Math.random() - .5) * 50, vy: -Math.random() * 60, t: 1, c: c.col }); }
    }
  }
  crumbling = crumbling.filter(c => !c.done || c.t > -1);
  // the chain
  chainOf().forEach((d, i) => {
    const lag = (i + 1) * 16;
    const tgt = P.trail[Math.max(0, P.trail.length - 1 - lag)];
    d.x += (tgt.x - P.face * 2 - d.x) * Math.min(1, dt * 10);
    d.y += (tgt.y - 6 - d.y) * Math.min(1, dt * 10);
  });
  // dreidels: stomp them, or they knock you out
  for (const d of things.dreidels) {
    if (!d.alive) { d.vy += 600 * dt; d.y += d.vy * dt; d.x += d.vx * 3 * dt; d.sp += dt * 3; continue; }
    d.x += d.vx * dt; d.sp += dt;
    if (d.x < d.l + 6) { d.x = d.l + 6; d.vx = Math.abs(d.vx); }
    if (d.x > d.r - 6) { d.x = d.r - 6; d.vx = -Math.abs(d.vx); }
    if (Math.abs(d.x - P.x) < w / 2 + 4 && P.y > d.y - 13 && P.y - h < d.y) {
      if ((P.vy > 20 && P.y < d.y - 2) || P.y < d.y - 5) { d.alive = false; d.vy = -160; P.vy = -250; P.bouncing = true; bandHit(); say('Bonk!', 0.8); }
      else if (game.state === 'play') { die('dreidel'); return; }
    }
  }
  camX += (P.x - W / 2 - camX) * Math.min(1, dt * 6);
  camX = Math.max(0, Math.min(COLS * T - W, camX));
  const target = P.y - H * 0.45;
  camY += (target - camY) * Math.min(1, dt * 5);
  camY = Math.max(0, Math.min(ROWS * T - H, camY));
  shake = Math.max(0, shake - dt); flash = Math.max(0, flash - dt);
  updateParts(dt);
}
const cushionSquish = {};
const PATCH_COLS = ['#fbe8f2', '#d8a86a', '#f2d36b', '#6b3a22', '#9fd08a', '#b8bcc8'];
function blockers(x, y, w, h) {
  const out = [];
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solid(tileAt(tx * T + 1, ty * T + 1))) out.push([tx, ty]);
  return out;
}
function crumble(tx, ty, delay = 0.25) {
  const ch = map[ty][tx];
  if (crumbling.some(c => !c.done && c.tiles.some(([x, y]) => x === tx && y === ty))) return;
  const tiles = [], seen = new Set([ty * COLS + tx]), todo = [[tx, ty]];
  while (todo.length) {
    const [x, y] = todo.pop(); tiles.push([x, y]);
    for (const [a, b] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]])
      if (a >= 0 && a < COLS && b >= 0 && b < ROWS && map[b][a] === ch && !seen.has(b * COLS + a)) { seen.add(b * COLS + a); todo.push([a, b]); }
  }
  crumbling.push({ tiles, t: delay, col: PATCH_COLS[+ch - 1] });
  shake = 0.3; bandHit();
  say(['CRUNCH!', 'CRACK!', 'SPLAT!', 'CRUMBLE!', 'SQUISH!', 'CLANG!'][+ch - 1], 1.2);
}
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
  for (const k in cushionSquish) { cushionSquish[k] -= dt; if (cushionSquish[k] <= 0) delete cushionSquish[k]; }
}

// ---------- drawing ----------
const ROOM_BG = ['#f7d9e3', '#f0cfd8', '#e6bfc9', '#d9a8b6', '#c9909f', '#b77888', '#8a4a3a'];
function draw() {
  const t = game.t;
  const cy = Math.round(camY + (shake > 0 ? Math.sin(t * 90) * shake * 6 : 0));
  const cx = Math.round(camX);
  g.fillStyle = '#3a1a24'; g.fillRect(0, 0, W, H);
  g.save(); g.translate(-cx, 0);
  // walls by room, the deeper the warmer
  for (let k = 0; k <= NROOMS; k++) {
    const y0 = k * ROOM * T - cy;
    if (y0 > H || y0 + ROOM * T < 0) continue;
    g.fillStyle = ROOM_BG[k]; g.fillRect(0, y0, COLS * T, ROOM * T + 2);
    g.fillStyle = 'rgba(255,255,255,.18)';
    for (let x = 0; x < COLS * T; x += 24) g.fillRect(x + 4, y0, 6, ROOM * T);
    if (k < NROOMS) { g.fillStyle = 'rgba(90,30,40,.5)'; g.font = '8px "Press Start 2P"'; g.fillText('FLOOR ' + (NROOMS - k), 24, y0 + 30); }
    else { g.fillStyle = 'rgba(255,230,180,.6)'; g.font = '8px "Press Start 2P"'; g.fillText('THE FRYER', 24, y0 + 30); }
  }
  const y0 = Math.max(0, Math.floor(cy / T)), y1 = Math.min(ROWS - 1, y0 + Math.ceil(H / T) + 1);
  const drawn = new Set();
  for (let y = y0; y <= y1; y++) for (let x = 0; x < COLS; x++) {
    const ch = map[y][x], px = x * T, py = y * T - cy;
    if (ch === '#') {
      g.fillStyle = '#8a5a44'; g.fillRect(px, py, T, T);
      g.fillStyle = '#734834'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (y > 0 && map[y - 1][x] !== '#') { g.fillStyle = '#b07a5c'; g.fillRect(px, py, T, 2); }
    } else if (ch >= '1' && ch <= '6') {
      const s = +ch, cr = crumbling.find(c => !c.done && c.tiles.some(([a, b]) => a === x && b === y));
      const jx = cr ? Math.round(Math.sin(t * 80 + x) * 1.5) : 0;
      g.fillStyle = PATCH_COLS[s - 1]; g.fillRect(px + jx, py, T, T);
      g.fillStyle = 'rgba(0,0,0,.18)'; g.fillRect(px + jx, py + T - 3, T, 3);
      g.fillStyle = s === 4 ? '#f2d6a8' : 'rgba(80,30,40,.55)';
      for (let i = 0; i < s; i++) g.fillRect(px + jx + 2 + (i % 3) * 5, py + 4 + Math.floor(i / 3) * 5, 2, 2);
      if (cr || eaten() >= s) { g.fillStyle = 'rgba(40,10,10,.5)'; g.fillRect(px + jx + 3, py + 2, 1, 6); g.fillRect(px + jx + 4, py + 7, 4, 1); g.fillRect(px + jx + 11, py + 5, 1, 7); }
    } else if (ch === '=') {
      g.fillStyle = '#b07a5c'; g.fillRect(px, py, T, 4); g.fillStyle = '#d6a07e'; g.fillRect(px, py, T, 1);
      g.fillStyle = '#8a5a44'; g.fillRect(px + 2, py + 4, 2, 3); g.fillRect(px + 12, py + 4, 2, 3);
    } else if (ch === 'O' && !drawn.has(y * COLS + x)) {
      drawn.add(y * COLS + x); drawn.add(y * COLS + x + 1);
      const sq = (cushionSquish[y * COLS + x] || 0) * 12;
      const ccx = px + T, cyy = py + T - 7 + sq * 0.4;
      g.fillStyle = '#b8742e'; g.beginPath(); g.ellipse(ccx, cyy + 1, 15 + sq * 0.5, 7 - sq * 0.3, 0, 0, Math.PI * 2); g.fill();
      g.fillStyle = '#ffe3ee'; g.beginPath(); g.ellipse(ccx, cyy - 1, 14 + sq * 0.5, 5.5 - sq * 0.3, 0, 0, Math.PI * 2); g.fill();
      g.fillStyle = '#7a4a22'; g.beginPath(); g.ellipse(ccx, cyy - 1, 4, 1.6, 0, 0, Math.PI * 2); g.fill();
      g.fillStyle = '#ff6f9a'; for (let i = 0; i < 6; i++) g.fillRect(Math.round(ccx - 10 + i * 4), Math.round(cyy - 3 + (i % 2) * 3), 2, 1);
    } else if (ch === 'w') {
      const wf = wafers.get(y * COLS + x), jx = wf && wf.t > 0 ? Math.round(Math.sin(t * 90 + x) * 1.2) : 0;
      g.fillStyle = '#e9c58a'; g.fillRect(px + jx, py, T, 6); g.fillStyle = '#c99b5a';
      for (let i = 2; i < T; i += 4) g.fillRect(px + jx + i, py + 1, 1, 4);
      g.fillRect(px + jx, py + 3, T, 1);
    } else if (ch === '~') {
      g.fillStyle = '#d98a1a'; g.fillRect(px, py + 3, T, T - 3);
      g.fillStyle = '#ffc24a'; for (let i = 0; i < T; i += 2) g.fillRect(px + i, py + 3 + Math.round(Math.sin(t * 3 + (x * T + i) * 0.3)), 2, 2);
    }
  }
  // sifters: a sieve on the wall and sugar streaming while they still beat you
  for (const F of things.fans) {
    const sx = F.dir > 0 ? F.x0 - 4 : F.x1 - 8, sy = F.y0 - cy;
    if (sy > H || sy + (F.y1 - F.y0) < -10) continue;
    g.fillStyle = '#9aa3b8'; g.fillRect(sx, sy, 12, F.y1 - F.y0); g.fillStyle = '#d6dbe8';
    for (let yy = 2; yy < F.y1 - F.y0; yy += 4) g.fillRect(sx + 2, sy + yy, 8, 1);
    for (let i = 0; i < F.thr; i++) { g.fillStyle = '#4a1a2a'; g.fillRect(sx + 3 + (i % 3) * 3, sy - 8 + Math.floor(i / 3) * 3, 2, 2); }
    if (eaten() < F.thr) {
      g.fillStyle = 'rgba(255,255,255,.75)';
      for (let i = 0; i < 26; i++) {
        const span = F.x1 - F.x0, u = ((t * 140 * (0.7 + (i % 5) * 0.12) + i * 53) % span);
        const xx = F.dir > 0 ? F.x0 + u : F.x1 - u, yy = F.y0 + ((i * 37) % (F.y1 - F.y0));
        g.fillRect(Math.round(xx), Math.round(yy - cy + Math.sin(t * 6 + i) * 2), 2, 1);
      }
    }
  }
  // updrafts: a grate in the floor, warm air rising while it can still lift you
  for (const L of things.lifts) {
    if (L.bottom - cy < -20 || L.top - cy > H + 20) continue;
    g.fillStyle = '#5a3a2a'; g.fillRect(L.x0, L.bottom - 3 - cy, L.x1 - L.x0, 3);
    g.fillStyle = '#e0b080'; for (let x = L.x0 + 2; x < L.x1; x += 4) g.fillRect(x, L.bottom - 3 - cy, 2, 2);
    for (let i = 0; i < L.thr; i++) { g.fillStyle = '#4a1a2a'; g.fillRect(L.x0 + 2 + i * 3, L.bottom + 3 - cy, 2, 2); }
    if (eaten() < L.thr) {
      g.fillStyle = 'rgba(255,240,220,.55)';
      const hgt = L.bottom - L.top;
      for (let i = 0; i < 10 * (L.x1 - L.x0) / T; i++) {
        const u = (t * 90 * (0.8 + (i % 4) * 0.15) + i * 41) % hgt;
        g.fillRect(Math.round(L.x0 + 2 + ((i * 7) % (L.x1 - L.x0 - 4)) + Math.sin(t * 5 + i) * 2), Math.round(L.bottom - u - cy), 2, 2);
      }
    }
  }
  // drip pipes and their hot drops
  for (const D of things.drips) {
    const py = D.y - cy; if (py < -20 || py > H + 200) continue;
    g.fillStyle = '#6d6f80'; g.fillRect(D.x - 4, py - 16, 8, 16); g.fillRect(D.x - 6, py - 2, 12, 4);
    if (D.warn) { g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(D.x, py + 4, 2.5, 3, 0, 0, Math.PI * 2); g.fill(); }
    for (const o of D.live) { g.fillStyle = '#ff9a1a'; g.beginPath(); g.moveTo(o.x, o.y - cy - 6); g.quadraticCurveTo(o.x + 4, o.y - cy + 1, o.x, o.y - cy + 3); g.quadraticCurveTo(o.x - 4, o.y - cy + 1, o.x, o.y - cy - 6); g.fill(); }
  }
  // oil lamps: checkpoints
  for (const l of things.lamps) {
    const lx = l.x - 6, ly = l.y - 6 - cy;
    g.fillStyle = '#7a3f22'; g.fillRect(lx, ly + 1, 12, 5); g.fillStyle = '#c56b3c'; g.fillRect(lx + 1, ly + 2, 9, 3);
    const s = (check.x === l.x ? 1 : 0.6) + Math.max(0, 1 - (t - (l.flare ?? -9)) * 2) * 1.2, fl = 1 + Math.sin(t * 17 + l.x) * 0.12;
    g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(lx + 11, ly - 3 * s * fl, 2.2 * s, 4 * s * fl, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#fff3c0'; g.beginPath(); g.ellipse(lx + 11, ly - 2.2 * s * fl, 1.1 * s, 2.2 * s * fl, 0, 0, Math.PI * 2); g.fill();
  }
  // the golden sufganiyah
  if (things.golden && !things.golden.got) drawDonut(things.golden.x, things.golden.y - cy + Math.sin(t * 4) * 1.5, GOLDEN, 7, t);
  // drops
  for (const d of things.drops) if (!d.got) {
    const yy = d.y + Math.sin(t * 3 + d.x) * 1.5 - cy;
    g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(d.x, yy - 5); g.quadraticCurveTo(d.x + 4, yy + 1, d.x, yy + 3); g.quadraticCurveTo(d.x - 4, yy + 1, d.x, yy - 5); g.fill();
    g.fillStyle = '#fff2b0'; g.fillRect(d.x - 2, yy - 1, 1, 2);
  }
  // donuts (waiting, then the chain)
  for (const d of things.donuts) if (!d.eaten && d.k < 6) drawDonut(d.x, d.y - cy + Math.sin(t * 4 + d.k) * 1.2, d.f, 6, t);
  // floating sufganiyot
  for (const F of floats) {
    const e = F.a * F.a, x = F.fx + (F.x - F.fx) * F.a, y = F.fy + (F.y - 4 - F.fy) * F.a - Math.sin(F.a * Math.PI) * 26;
    if (F.a < 1) { drawDonut(x, y - cy, F.d.f, 6, t); continue; }
    const bob = Math.sin(t * 5 + F.x) * 1.2 + F.sink * 14, sq = F.sq * 10;
    g.save(); g.beginPath(); g.rect(F.x - 20, F.y - 30 - cy, 40, 32); g.clip();
    g.save(); g.translate(F.x, F.y - 4 - cy + bob); g.scale(1.7 + sq * 0.04, 1.4 - sq * 0.03); drawDonut(0, 0, F.d.f, 6, t); g.restore();
    g.restore();
    if (F.life < 1.2 && F.life > 0 && Math.floor(t * 8) % 2) { g.fillStyle = 'rgba(255,255,255,.6)'; g.fillRect(F.x - 1, F.y - 18 - cy + bob, 2, 4); }
  }
  // the dumbwaiter: a cage on a rope, waiting at the fryer, then at the top
  { const cy0 = (ride ? P.y : game.rode ? DUMB.top : DUMB.bottom) - cy, x0 = DUMB.x - 4;
    g.fillStyle = '#4a3a2a'; g.fillRect(x0 + 15, -10, 2, cy0 - 30 + 10);
    g.strokeStyle = '#c9a36a'; g.lineWidth = 2; g.strokeRect(x0 + 1, cy0 - 30, 30, 30); g.lineWidth = 1;
    g.fillStyle = '#c9a36a'; for (let i = 1; i < 4; i++) g.fillRect(x0 + 1 + i * 7.5, cy0 - 30, 1, 30);
    g.fillStyle = '#8a6a3a'; g.fillRect(x0, cy0 - 2, 32, 3);
    if (!game.rode && !ride) { g.fillStyle = '#ffd36b'; g.font = '8px "Press Start 2P"'; if (Math.floor(t * 2) % 2) g.fillText('◀', x0 + 36, cy0 - 12); } }
  // the kitchen door, a donut over it
  drawDonut(DOOR.x + 13, DOOR.y - 50 - cy + Math.sin(t * 3) * 1.5, GOLDEN, 6, t);
  { const dy = DOOR.y - cy; g.fillStyle = '#5a3a22'; g.fillRect(DOOR.x, dy - 40, 26, 40); g.fillStyle = '#ffd98a'; g.fillRect(DOOR.x + 4, dy - 36, 18, 36); g.fillStyle = '#c98a3a'; g.fillRect(DOOR.x + 18, dy - 18, 2, 2); }
  const chain = chainOf();
  for (let i = chain.length - 1; i >= 0; i--) drawDonut(chain[i].x, chain[i].y - cy + Math.sin(t * 10 + i) * 0.8, chain[i].f, 5, t);
  // latke, rounder with every donut
  if (game.state !== 'title' || true) {
    const { w, h } = size();
    const sq = P.squash > 0 ? P.squash * 3 : 0;
    const dw = w + 4 + sq * 3, dh = h - sq;
    const lx = Math.round(P.x - dw / 2), ly = Math.round(P.y - dh - cy);
    if (!(game.state === 'won' && sploosh > 0.3)) {
      g.fillStyle = '#6e3f0f';
      const ph = Math.sin(P.walk);
      if (P.ground) { g.fillRect(Math.round(P.x - w / 4 + ph * 1.5), Math.round(P.y - cy - 2), 2, 2); g.fillRect(Math.round(P.x + w / 4 - 2 - ph * 1.5), Math.round(P.y - cy - 2), 2, 2); }
      g.save();
      if (P.face < 0) { g.translate(lx * 2 + dw, 0); g.scale(-1, 1); }
      g.drawImage(LATKE, lx, ly - 1, dw, dh);
      g.restore();
    }
  }
  for (const d of things.dreidels) if (d.y - cy < H + 20) g.drawImage(DREIDEL[Math.floor(d.sp * 10) % 2], Math.round(d.x - 5), Math.round(d.y - 12 - cy));
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y - cy), 2, 2); }
  g.restore();
  // HUD
  g.font = '8px "Press Start 2P"';
  g.fillStyle = 'rgba(40,15,30,.55)'; g.fillRect(4, 4, 6 * 16 + 4, 16);
  for (let i = 0; i < 6; i++) { if (things.donuts[i].eaten && !things.donuts[i].thrown) drawDonut(13 + i * 16, 12, FLAVOURS[i], 5); else if (things.donuts[i].eaten) { g.globalAlpha = 0.3; drawDonut(13 + i * 16, 12, FLAVOURS[i], 5); g.globalAlpha = 1; } else { g.fillStyle = 'rgba(255,255,255,.25)'; g.beginPath(); g.ellipse(13 + i * 16, 12, 5, 3.5, 0, 0, Math.PI * 2); g.fill(); } }
  g.fillStyle = '#ffd36b'; const ds = '•' + game.drops + (game.deaths ? '  ✕' + game.deaths : ''); g.fillText(ds, W - 10 - g.measureText(ds).width, 16);
  if (flash > 0) { g.fillStyle = `rgba(255,170,60,${flash * 1.6})`; g.fillRect(0, 0, W, H); }
  if (game.msgT > 0 && game.state === 'play') {
    const m = game.msg, mw = g.measureText(m).width + 10;
    const bx = Math.round(Math.max(4, Math.min(W - mw - 4, P.x - cx - mw / 2))), by = Math.round(P.y - size().h - cy - 26);
    g.fillStyle = '#fff6fa'; g.fillRect(bx, by, mw, 14); g.fillRect(Math.round(P.x - cx) - 2, by + 14, 4, 3);
    g.fillStyle = '#4a1a2a'; g.fillText(m, bx + 5, by + 11);
  }
  if (game.state === 'title') card(['THE DONUT DESCENT', '', 'Ride up to the top.', 'Eat your way back down.', '', 'tap or press a key']);
  if (game.state === 'won' && game.winT > 1) card(['SERVED!', '', 'Out the kitchen door,', 'golden and crisp.', '', 'oil drops ' + game.drops + '   flops ' + game.deaths, game.golden ? 'and the GOLDEN sufganiyah!' : 'the golden one hides up top...', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), '', game.winT > 2.5 ? 'tap to play again' : '']);
}
function card(lines) {
  g.fillStyle = 'rgba(40,12,30,.85)'; g.fillRect(40, 70, W - 80, H - 140);
  g.strokeStyle = '#ffc66b'; g.strokeRect(40.5, 70.5, W - 81, H - 141);
  g.font = '8px "Press Start 2P"';
  lines.forEach((l, i) => { g.fillStyle = i === 0 ? '#ffc66b' : '#f6eef2'; const w = g.measureText(l).width; g.fillText(l, Math.round((W - w) / 2), 94 + i * 15); });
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
window.TEST = { get ride() { return ride; }, get floats() { return floats; }, chainOf, OIL_Y, DOOR, update, draw, keys, game, P, things, eaten, size, loadBand, die, heard, get check() { return check; }, set check(c) { check = c; }, get band() { return band; }, set band(b) { band = b; }, map, fy, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
