// The Shamash Level: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('shamash', {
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
const SH_PAL = { b: '#8b95c9', B: '#eef0ff', s: '#c9cff0', w: '#fff', k: '#1a1020', m: '#7a3a3a', g: '#b7871a', G: '#f0c35a', d: '#3a2a1a' };
const SHAMASH = sprite([
  '....dd....',
  '..bbbbbb..',
  '.bBBBBBsb.',
  '.bBwkBwkb.',
  '.bBBBBBsb.',
  '.bBBmmBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  'gggggggggg',
  '.gGGGGGGg.',
  '..gggggg..',
], SH_PAL);
const SHAMASH_SLEEP = sprite([
  '....dd....',
  '..bbbbbb..',
  '.bBBBBBsb.',
  '.bBkkBkkb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  '.bBBBBBsb.',
  'gggggggggg',
  '.gGGGGGGg.',
  '..gggggg..',
], SH_PAL);
const CANDLE_COLS = ['#e85d5d', '#f29b38', '#f2d94e', '#6ccf6c', '#5ab0f0', '#8a7cf0', '#d77ce0', '#f07ca8'];
function candleSprite(col) {
  return sprite([
    '..dd..',
    '.cccc.',
    '.cWcc.',
    '.cWcc.',
    '.cccc.',
    '.cccc.',
    '.cccc.',
    '.cccc.',
    'gggggg',
    '.gGGg.',
  ], { d: '#3a2a1a', c: col, W: 'rgba(255,255,255,.55)', g: '#b7871a', G: '#f0c35a' });
}
const CANDLES = CANDLE_COLS.map(candleSprite);
const LAMP = sprite([
  '..........cc',
  '.cccccccccc.',
  'cCCCCCCCCcc.',
  'cCCDCCDCCc..',
  'cCCCCCCCCc..',
  '.cccccccc...',
], { c: '#7a3f22', C: '#c56b3c', D: '#e8a060' });
const DREIDEL = [sprite([
  '....kk....',
  '....kk....',
  '.rrrrrrrr.',
  'rRRRRRRRrr',
  'rRwwwwRRrr',
  'rRRRRwRRrr',
  'rRRRRwRRrr',
  'rRwwwwRRrr',
  '.rRRRRRrr.',
  '..rRRRrr..',
  '...rRrr...',
  '....rr....',
], { k: '#6b3b1b', r: '#2b5fb0', R: '#5a8ae0', w: '#f2f2ff' }), sprite([
  '....kk....',
  '....kk....',
  '.rrrrrrrr.',
  'rrRRRRRRRr',
  'rrRwwRRRRr',
  'rrRwRwRRRr',
  'rrRwRRwRRr',
  'rrRwRRRwRr',
  '.rrRRRRRr.',
  '..rrRRRr..',
  '...rrRr...',
  '....rr....',
], { k: '#6b3b1b', r: '#2b5fb0', R: '#5a8ae0', w: '#f2f2ff' })];

// ---------- the level ----------
const COLS = 264, ROWS = 14;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
box(0, COLS - 1, 0, 0, '#'); box(0, COLS - 1, 12, 13, '#'); box(0, 0, 0, 13, '#'); box(COLS - 1, COLS - 1, 0, 13, '#');
const things = { drops: [], candles: [], lamps: [], vents: [], dreidels: [] };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const candle = (x, y) => things.candles.push({ x: x * T + 8, y: (y + 1) * T, lit: false, n: things.candles.length });
const lamp = (x, y) => things.lamps.push({ x: x * T + 8, y: (y + 1) * T });
const vent = (x0, x1, top, phase) => { for (let x = x0; x <= x1; x++) set(x, 12, '^'); things.vents.push({ x0: x0 * T, x1: (x1 + 1) * T, top: top * T, phase }); };
const dreidel = (x, y, l, r) => things.dreidels.push({ x: x * T + 8, y: (y + 1) * T, l: l * T, r: (r + 1) * T, vx: 26, alive: true, sp: 0 });
const oil = (x0, x1) => box(x0, x1, 12, 12, '~');
// A: waking up in the dark
for (const x of [5, 6, 7]) drop(x, 10);
box(9, 10, 11, 11, '#');
oil(12, 14); for (const x of [12, 13, 14]) drop(x, 9);
box(17, 18, 11, 11, '#'); box(19, 20, 10, 11, '#');
// B: the shamash, dozing on a shelf
box(22, 23, 9, 9, '=');
box(25, 30, 8, 11, '#');
const SHAMASH_HOME = { x: 28 * T + 8, y: 8 * T };
// C: the first candle, a dreidel
candle(35, 11);
box(40, 40, 11, 11, '#'); box(49, 49, 11, 11, '#');
dreidel(44, 11, 41, 48);
for (let x = 41; x <= 48; x++) drop(x, 8 + (Math.abs(x - 44.5) > 2.5 ? 1 : 0));
lamp(52, 11);
// D: a draft up to the ledge (blows him out; the ledge's lamp lights him again)
vent(55, 56, 3, 1);
box(57, 65, 5, 11, '#');
lamp(59, 4); candle(64, 4);
drop(55, 6); drop(56, 5); drop(55, 4);
// E: the oil lake, shelves across it
// a draft at the lake's near shore takes you back up to the ledge
vent(66, 67, 3, 0);
oil(68, 89);
box(68, 71, 10, 10, '='); box(74, 77, 10, 10, '='); box(80, 82, 10, 10, '='); candle(81, 9); box(85, 88, 10, 10, '=');
box(90, 90, 11, 11, '#');
for (const x of [69, 70, 71]) drop(x, 7); for (const x of [75, 76, 77]) drop(x, 7); for (const x of [85, 86, 87]) drop(x, 7);
box(95, 95, 11, 11, '#'); box(102, 102, 11, 11, '#'); dreidel(98, 11, 96, 101);
drop(97, 8); drop(98, 7); drop(99, 7); drop(100, 8);
candle(105, 11);
// F: a fork: the draft to the high road (oil drops, but it blows him out), or under it when it rests
lamp(108, 11);
vent(111, 112, 4, 0);
box(113, 124, 5, 5, '=');
for (let x = 114; x <= 123; x += 1) drop(x, 4);
dreidel(118, 11, 114, 123); box(113, 113, 11, 11, '#'); box(124, 124, 11, 11, '#');
lamp(127, 11);
// G: candle 5 at the top of a zigzag of shelves
box(130, 133, 10, 10, '='); box(135, 138, 8, 8, '='); box(130, 133, 6, 6, '='); box(135, 138, 4, 4, '=');
candle(137, 3);
drop(131, 9); drop(136, 7); drop(131, 5); drop(132, 5);
oil(141, 143); drop(142, 9); oil(147, 149); drop(148, 9);
// H: candle 6 in the dreidels' pit (stomp them, or hop them both)
box(153, 154, 10, 11, '#'); box(167, 168, 10, 11, '#');
dreidel(158, 11, 155, 166); dreidel(163, 11, 155, 166); things.dreidels[things.dreidels.length - 1].vx = -34;
candle(161, 11);
for (let x = 156; x <= 165; x += 3) drop(x, 7);
// I: two drafts under a low ceiling, taking turns: walk him through when one rests; candle 7 after
lamp(172, 11);
box(175, 186, 1, 5, '#');
vent(177, 178, 6, 0); vent(182, 183, 6, 1);
drop(180, 10); drop(185, 10);
candle(190, 11);
// J: candle 8 high over the oil lake, up a draft from an island
lamp(194, 11);
oil(197, 226);
box(199, 201, 10, 10, '='); box(203, 205, 10, 10, '=');
vent(206, 212, 2, 1);
box(213, 226, 4, 4, '='); lamp(214, 3); candle(218, 3);
// the way back: a draft on the far shore up to the high shelf
vent(228, 229, 2, 0);
for (const x of [199, 200, 201, 203, 204, 205]) drop(x, 8); for (const x of [221, 222, 223, 224]) drop(x, 3);
// K: the menorah, the frying pan, the kitchen door
lamp(232, 11);
const MENORAH = { x: 238 * T, y: 12 * T };
oil(244, 249);
const DOOR = { x: 256 * T, y: 12 * T };

const solid = ch => ch === '#';
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0) return '#'; if (y >= ROWS) return ' '; return map[y][x]; }

// ---------- band ----------
let ctx = null, node = null, band = null, muted = false, clk = null;
const STEP_NAMES = ['', 'the bass', 'the drums', 'the piano', 'the guitar', 'the low horns', 'the saxes', 'the trumpets', 'the lead', 'the lead lets go'];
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
    band = new host.Band(ctx.sampleRate, 7);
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
  const b = fakeT * 144 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, finale: false, bpm: 144 };
}
let step = 0;
function setStep(s) { if (s !== step) { step = s; if (band) band.set_step(s); } }

// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', Space: 'j', KeyZ: 'j', KeyX: 'j' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die(true);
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

// ---------- the game ----------
const game = { state: 'title', t: 0, cards: 0, deaths: 0, drops: 0, timer: 0 };
const P = { x: 2 * T + 8, y: 12 * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, boost: 0 };
const S = { x: SHAMASH_HOME.x, y: SHAMASH_HOME.y, found: false, lit: true, trail: [], say: '', sayT: 0, bob: 0, onMenorah: false };
let check = { x: P.x, y: P.y };
let cam = 0, lurch = 0, lastBeatGroup = -1, flash = 0, darkness = 0.965, parts = [];
let menorahLit = false, finaleT = 0, won = false, winT = 0;

function say(text, secs = 2.6) { S.say = text; S.sayT = secs; }
function lit() { return things.candles.filter(c => c.lit).length; }
const COUNT = ['Echad!', 'Shtayim!', 'Shalosh!', 'Arba!', 'Chamesh!', 'Shesh!', 'Sheva!', 'Shmoneh!'];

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

function die(manual) {
  if (!manual) {
    game.deaths++;
    for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: P.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#f2cf6e' : '#fff6' });
  }
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0; P.boost = 0;
  S.trail = []; if (S.found && !S.onMenorah) { S.x = P.x - 18; S.y = P.y - 4; }
  flash = 0.25;
}

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  if (game.state === 'won') { winT += dt; updateParts(dt); return; }
  game.timer += dt;
  // lurch: in five, the short half of the bar (the "2" of 3+2) pushes forward
  let lurching = false;
  if (h.finale && h.bpb === 5) {
    const group = h.beat >= 3 ? 1 : 0;
    lurching = group === 1;
    if (group === 1 && lastBeatGroup === 0) lurch = 1;
    lastBeatGroup = group;
  }
  lurch = Math.max(0, lurch - dt * 2.2);

  // run
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  let max = 108;
  if (lurching && !P.ground && ax > 0) P.boost = Math.min(1, P.boost + dt * 8);
  else if (P.ground) P.boost = 0;
  max += P.boost * 110;
  const acc = P.ground ? 900 : 620;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  // jump
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  // drafts
  for (const v of things.vents) {
    v.on = (h.bar % 2 === v.phase) && !menorahLit;
    if (v.on && P.x > v.x0 && P.x < v.x1 && P.y > v.top) { P.vy = Math.max(P.vy - 2400 * dt, -230); P.ground = false; }
  }
  // never stay stuck inside a wall: nudge up and out
  if (collides(P.x, P.y, P.w, P.h)) {
    for (const [ox, oy] of [[0, -T], [-4, 0], [4, 0], [-8, 0], [8, 0], [0, -2 * T]]) if (!collides(P.x + ox, P.y + oy, P.w, P.h)) { P.x += ox; P.y += oy; break; }
  }
  // move x
  const nx = P.x + P.vx * dt;
  if (!collides(nx, P.y, P.w, P.h)) P.x = nx; else { P.vx = 0; }
  // move y
  const ny = P.y + P.vy * dt;
  P.ground = false;
  if (P.vy > 0) {
    // floors and shelves
    let landed = null;
    for (const ex of [P.x - P.w / 2 + 0.01, P.x + P.w / 2 - 0.01]) {
      const ty = Math.floor(ny / T);
      const ch = tileAt(ex, ny);
      if (solid(ch) || ch === '^') landed = ty * T;
      if (ch === '=' && P.y <= Math.floor(ny / T) * T + 0.5) landed = ty * T;
    }
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; }
    else P.y = ny;
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  // hot oil
  if (tileAt(P.x, P.y + 1) === '~' || P.y > ROWS * T) {
    for (let i = 0; i < 10; i++) parts.push({ x: P.x, y: P.y, vx: (Math.random() - .5) * 60, vy: -Math.random() * 90, t: .6, c: '#ffcf55' });
    die(false);
  }
  // drops
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; parts.push({ x: d.x, y: d.y, vx: 0, vy: -40, t: .3, c: '#ffd36b' }); }
  // lamps: checkpoints
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 12 && Math.abs(l.y - P.y) < 20) {
    if (check.x !== l.x) { check = { x: l.x, y: l.y }; }
  }
  // dreidels
  for (const d of things.dreidels) {
    if (!d.alive) { d.y += 200 * dt; continue; }
    d.x += d.vx * dt; d.sp += dt;
    if (d.x < d.l + 6) { d.x = d.l + 6; d.vx = Math.abs(d.vx); }
    if (d.x > d.r - 6) { d.x = d.r - 6; d.vx = -Math.abs(d.vx); }
    if (Math.abs(d.x - P.x) < 10 && P.y > d.y - 14 && P.y - P.h < d.y) {
      if (P.vy > 40 && P.y < d.y - 6) { d.alive = false; P.vy = -230; parts.push({ x: d.x, y: d.y - 8, vx: 0, vy: -60, t: .5, c: '#fff' }); }
      else die(false);
    }
  }
  updateShamash(dt, h);
  // the band
  if (!menorahLit) setStep(S.found ? 1 + lit() : 0);
  // menorah
  if (!menorahLit && S.found && Math.abs(P.x - (MENORAH.x + 8)) < 40) {
    const n = lit();
    if (n === 8 && S.lit) {
      menorahLit = true; S.onMenorah = true; finaleT = 0; check = { x: MENORAH.x + 8 + 40, y: MENORAH.y };
      say('Feel the five! Jump into the lurch!', 5);
      if (band) band.finale();
    } else if (S.sayT <= 0) say(n < 8 ? (8 - n === 1 ? 'One candle missing!' : (8 - n) + ' candles missing!') : 'Pff, I\'m out!', 2);
  }
  if (menorahLit) { finaleT += dt; darkness = Math.max(0, darkness - dt * 0.35); }
  else darkness += ((0.965 - lit() * 0.048) - darkness) * Math.min(1, dt * 2);
  // the kitchen door
  if (menorahLit && P.x > DOOR.x - 4 && !won) { won = true; game.state = 'won'; winT = 0; if (band) band.end(); }
  // camera
  const target = P.x - W * 0.42 + lurch * 10;
  cam += (target - cam) * Math.min(1, dt * 6);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
  updateParts(dt);
  flash = Math.max(0, flash - dt);
}

function updateShamash(dt, h) {
  S.bob += dt; S.sayT -= dt;
  if (!S.found) {
    if (Math.abs(P.x - S.x) < 26 && Math.abs(P.y - S.y) < 24) { S.found = true; check = { x: S.x, y: S.y }; say('Oy! Who turned out the lights?', 3.2); }
    return;
  }
  if (S.onMenorah) {
    S.x += (MENORAH.x + 8 - S.x) * Math.min(1, dt * 3);
    S.y += (MENORAH.y - 38 - S.y) * Math.min(1, dt * 3);
    return;
  }
  S.trail.push({ x: P.x, y: P.y });
  if (S.trail.length > 600) S.trail.shift();
  const lag = 22;
  const tgt = S.trail.length > lag ? S.trail[S.trail.length - lag] : S.trail[0];
  // keep a little distance; he hops after you
  const dx = tgt.x - P.face * 4 - S.x, dy = tgt.y - S.y;
  S.x += dx * Math.min(1, dt * 7);
  S.y += dy * Math.min(1, dt * 7);
  // drafts blow him out
  for (const v of things.vents) if (v.on && S.x > v.x0 - 2 && S.x < v.x1 + 2 && S.y > v.top && S.lit) {
    S.lit = false; say('Pff!', 1.6);
    for (let i = 0; i < 8; i++) parts.push({ x: S.x, y: S.y - 30, vx: (Math.random() - .5) * 30, vy: -30 - Math.random() * 40, t: 1, c: '#8888aa88' });
  }
  // light again from a lamp or a lit candle
  if (!S.lit) {
    const near = (o) => Math.abs(o.x - S.x) < 18 && Math.abs(o.y - S.y) < 30;
    if (things.lamps.some(near) || things.candles.some(c => c.lit && near(c))) { S.lit = true; say('Ahh. Better.', 1.6); }
  }
  // light candles
  if (S.lit) for (const c of things.candles) if (!c.lit && Math.abs(c.x - S.x) < 22 && Math.abs(c.y - S.y) < 34) {
    c.lit = true;
    const n = lit();
    say(COUNT[n - 1] + (STEP_NAMES[1 + n] ? '' : ''), 1.8);
    game.joined = STEP_NAMES[Math.min(9, 1 + n)]; game.joinedT = 3;
    for (let i = 0; i < 14; i++) parts.push({ x: c.x, y: c.y - 14, vx: (Math.random() - .5) * 80, vy: -Math.random() * 100, t: .7, c: '#ffe08a' });
  }
}

function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 200 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
const dark = document.createElement('canvas'); dark.width = W; dark.height = H;
const dg = dark.getContext('2d');
function flame(x, y, s, t) {
  const f = 1 + Math.sin(t * 17 + x) * 0.12;
  g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(x, y - 3 * s * f, 2.2 * s, 4 * s * f, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#fff3c0'; g.beginPath(); g.ellipse(x, y - 2.2 * s * f, 1.1 * s, 2.2 * s * f, 0, 0, Math.PI * 2); g.fill();
}
function light(x, y, r, a = 1) {
  const gr = dg.createRadialGradient(x, y, r * 0.15, x, y, r);
  gr.addColorStop(0, `rgba(0,0,0,${a})`); gr.addColorStop(0.6, `rgba(0,0,0,${a * 0.75})`); gr.addColorStop(1, 'rgba(0,0,0,0)');
  dg.fillStyle = gr; dg.beginPath(); dg.arc(x, y, r, 0, Math.PI * 2); dg.fill();
}
function draw() {
  const t = game.t, h = heard();
  const cx = Math.round(cam);
  g.fillStyle = '#1c1830'; g.fillRect(0, 0, W, H);
  // back wall: faint bricks
  g.fillStyle = '#231e3b';
  for (let y = 0; y < H; y += 8) for (let x = -((cx * 0.5) % 16) - ((y / 8) % 2) * 8; x < W; x += 16) g.fillRect(x, y, 15, 7);
  // tiles
  const x0 = Math.floor(cx / T), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T - cx, py = y * T;
    if (ch === '#') {
      g.fillStyle = '#3a3156'; g.fillRect(px, py, T, T);
      g.fillStyle = '#2a2342'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (map[y - 1] && map[y - 1][x] !== '#' && y > 0) { g.fillStyle = '#4c4270'; g.fillRect(px, py, T, 2); }
    } else if (ch === '=') {
      g.fillStyle = '#7a5130'; g.fillRect(px, py, T, 4); g.fillStyle = '#9c6c40'; g.fillRect(px, py, T, 1);
      g.fillStyle = '#5a3a22'; g.fillRect(px + 2, py + 4, 2, 3); g.fillRect(px + 12, py + 4, 2, 3);
    } else if (ch === '~') {
      g.fillStyle = '#b86a12'; g.fillRect(px, py + 3, T, T - 3);
      g.fillStyle = '#f2a93a'; for (let i = 0; i < T; i += 2) g.fillRect(px + i, py + 3 + Math.round(Math.sin(t * 3 + (x * T + i) * 0.3)), 2, 2);
      if (((x * 7 + Math.floor(t * 2)) % 5) === 0) { g.fillStyle = '#ffd36b'; g.fillRect(px + (x * 5) % 12, py + 6 - ((t * 8) % 4), 2, 2); }
    } else if (ch === '^') {
      g.fillStyle = '#3a3156'; g.fillRect(px, py, T, T); g.fillStyle = '#15121f';
      for (let i = 1; i < T; i += 3) g.fillRect(px + i, py, 2, 5);
    }
  }
  // drafts
  for (const v of things.vents) {
    if (v.x1 < cx || v.x0 > cx + W) continue;
    const n = v.on ? 14 : 3;
    g.fillStyle = v.on ? 'rgba(200,210,255,.35)' : 'rgba(200,210,255,.12)';
    for (let i = 0; i < n; i++) {
      const yy = 12 * T - ((t * (v.on ? 140 : 30) + i * 37) % (12 * T - v.top));
      const xx = v.x0 + ((i * 13) % (v.x1 - v.x0)) + Math.sin(t * 5 + i) * 2;
      g.fillRect(xx - cx, yy, 1, v.on ? 6 : 3);
    }
  }
  // lamps
  for (const l of things.lamps) { g.drawImage(LAMP, Math.round(l.x - 6 - cx), l.y - 6); flame(l.x + 5 - cx, l.y - 6, 0.8, t); }
  // candles
  for (const c of things.candles) {
    g.drawImage(CANDLES[c.n], Math.round(c.x - 3 - cx), c.y - 10);
    if (c.lit) flame(c.x - cx, c.y - 10, 0.9, t);
  }
  // drops
  for (const d of things.drops) if (!d.got) {
    const yy = d.y + Math.sin(t * 3 + d.x) * 1.5;
    g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(d.x - cx, yy - 5); g.quadraticCurveTo(d.x + 4 - cx, yy + 1, d.x - cx, yy + 3); g.quadraticCurveTo(d.x - 4 - cx, yy + 1, d.x - cx, yy - 5); g.fill();
    g.fillStyle = '#fff2b0'; g.fillRect(d.x - 2 - cx, yy - 1, 1, 2);
  }
  // dreidels
  for (const d of things.dreidels) g.drawImage(DREIDEL[Math.floor(d.sp * 10) % 2], Math.round(d.x - 5 - cx), Math.round(d.y - 12));
  // menorah
  drawMenorah(cx, t);
  // door
  const dx = DOOR.x - cx;
  g.fillStyle = '#5a3a22'; g.fillRect(dx, DOOR.y - 40, 26, 40); g.fillStyle = menorahLit ? '#ffd98a' : '#3a2616'; g.fillRect(dx + 4, DOOR.y - 36, 18, 36);
  g.fillStyle = '#c98a3a'; g.fillRect(dx + 18, DOOR.y - 18, 2, 2);
  // shamash
  const sx = Math.round(S.x - 5 - cx), sy = Math.round(S.y - 14 + (S.found && !S.onMenorah ? Math.sin(S.bob * 9) * 1 : 0));
  g.drawImage(S.found ? SHAMASH : SHAMASH_SLEEP, sx, sy);
  if (S.lit) flame(sx + 5, sy, 1.1, t);
  if (!S.found) { g.fillStyle = '#c9cff0'; g.font = '8px "Press Start 2P"'; g.fillText('z', sx + 12, sy - 4 - (t * 6) % 6); }
  // latke
  if (game.state !== 'title') {
    const lx = Math.round(P.x - 8 - cx), ly = Math.round(P.y - 11 - (P.ground ? 0 : 0));
    g.fillStyle = '#6e3f0f';
    const ph = Math.sin(P.walk);
    if (P.ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save();
    if (P.face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    const squash = P.ground ? 0 : (P.vy < 0 ? -1 : 1);
    g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1 - squash, 16, 11 + squash);
    g.restore();
    if (P.boost > 0.2) { g.fillStyle = 'rgba(255,230,150,.6)'; for (let i = 0; i < 3; i++) g.fillRect(lx - 4 - i * 5, ly + 3 + i * 2, 3, 1); }
  }
  // particles
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x - cx), Math.round(p.y), 2, 2); }

  // darkness
  dg.globalCompositeOperation = 'source-over';
  dg.clearRect(0, 0, W, H);
  dg.fillStyle = `rgba(4,3,14,${darkness})`; dg.fillRect(0, 0, W, H);
  dg.globalCompositeOperation = 'destination-out';
  const n = lit(), fl = Math.sin(t * 13) * 1.5;
  light(P.x - cx, P.y - 6, 30 + fl);
  if (S.lit) light(S.x - cx, S.y - 16, (S.found ? 52 + n * 9 : 44) + fl, 1);
  for (const c of things.candles) if (c.lit) light(c.x - cx, c.y - 14, 30 + n * 6 + fl);
  for (const l of things.lamps) light(l.x + 5 - cx, l.y - 8, 26 + fl, 0.9);
  for (let x = x0; x <= x1; x++) if (map[12][x] === '~') light(x * T + 8 - cx, 12 * T + 4, 22, 0.55);
  if (menorahLit) light(MENORAH.x + 8 - cx, MENORAH.y - 30, 60 + finaleT * 60);
  g.drawImage(dark, 0, 0);

  // lurch flash
  if (lurch > 0.6) { g.fillStyle = `rgba(255,220,140,${(lurch - 0.6) * 0.15})`; g.fillRect(0, 0, W, H); }
  if (flash > 0) { g.fillStyle = `rgba(0,0,0,${flash * 3})`; g.fillRect(0, 0, W, H); }
  // speech
  if (S.sayT > 0 && S.say) bubble(S.say, S.x - cx, S.y - 34);
  // HUD
  g.font = '8px "Press Start 2P"';
  if (game.state === 'play') {
    for (let i = 0; i < 8; i++) { g.drawImage(CANDLES[i], 8 + i * 9, 8); if (things.candles[i].lit) flame(11 + i * 9, 8, 0.6, t); else { g.fillStyle = 'rgba(4,3,14,.6)'; g.fillRect(8 + i * 9, 8, 6, 10); } }
    g.fillStyle = '#f2cf6e'; g.fillText('•' + game.drops, W - 8 - 8 * String(game.drops).length - 8, 16);
    if (game.joinedT > 0) { game.joinedT -= 1 / 60; g.fillStyle = `rgba(236,235,247,${Math.min(1, game.joinedT)})`; g.fillText('+ ' + game.joined, 8, 32); }
  }
  if (game.state === 'title') card(['THE SHAMASH LEVEL', '', 'Someone blew out every', 'candle in the house.', '', 'Find the shamash.', '', 'tap or press a key']);
  if (game.state === 'won') card(['CHAG SAMEACH!', '', 'Eight candles and', 'the shamash.', '', 'oil drops ' + game.drops + '   oops ' + game.deaths, 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), '', 'Next: the donut level', winT > 2.5 ? 'tap to play again' : ''], winT);
}
function drawMenorah(cx, t) {
  const mx = MENORAH.x + 8 - cx, my = MENORAH.y;
  g.fillStyle = '#b7871a';
  g.fillRect(mx - 10, my - 4, 20, 4); g.fillRect(mx - 2, my - 30, 4, 26);
  for (let i = 1; i <= 4; i++) {
    const r = i * 7;
    g.fillRect(mx - r, my - 30, 2, 1 + i * 3); g.fillRect(mx + r - 2, my - 30, 2, 1 + i * 3);
    g.fillRect(mx - r, my - 30 + i * 3, r, 2); g.fillRect(mx, my - 30 + i * 3, r, 2);
  }
  g.fillStyle = '#f0c35a'; g.fillRect(mx - 30, my - 32, 60, 2); g.fillRect(mx - 3, my - 40, 6, 3);
  for (let i = 0; i < 8; i++) {
    const x = mx - 28 + i * 7 + (i >= 4 ? 1 : 0);
    g.fillStyle = CANDLE_COLS[i]; g.fillRect(x, my - 38, 3, 6);
    if (menorahLit && finaleT > 0.3 + i * 0.12) flame(x + 1.5, my - 38, 0.7, t);
  }
}
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(4, y - 14));
  g.fillStyle = '#f5f2ff'; g.fillRect(bx, by, w, 14); g.fillRect(Math.round(x) - 2, by + 14, 4, 3);
  g.fillStyle = '#1b1d3a'; g.fillText(text, bx + 5, by + 11);
}
function card(lines, t) {
  g.fillStyle = 'rgba(8,6,20,.82)'; g.fillRect(40, 30, W - 80, H - 60);
  g.strokeStyle = '#f0c35a'; g.strokeRect(40.5, 30.5, W - 81, H - 61);
  g.font = '8px "Press Start 2P"';
  lines.forEach((l, i) => { g.fillStyle = i === 0 ? '#f0c35a' : '#ecebf7'; const w = g.measureText(l).width; g.fillText(l, Math.round((W - w) / 2), 52 + i * 15); });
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
window.game = game; window.P = P; window.S = S; window.things = things;
window.TEST = { update, draw, keys, die, get check() { return check; }, set check(c) { check = c; }, get menorahLit() { return menorahLit; }, lit, map };
if (!host.test)
document.fonts && document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame));
if (!host.test && !document.fonts) host.frame(frame);
});
