// The sealed jug: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('temple', {
  css: `
#tl { left: 0; width: 20%; } #tr { left: 20%; width: 20%; } #tc { left: 42%; width: 19%; } #tw { left: 61%; width: 19%; } #tj { right: 0; width: 20%; }
#tc::after { content: 'HAMMER'; } #tw::after { content: 'HAMMER'; } #tj::after { content: 'JUMP'; }
#pad { grid-template-columns: 1fr 1fr 1fr 1fr 1.2fr; }
#pad button { font-size: min(13px, 2.6vw); }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tc"></div><div id="tw"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="c">HAMMER</button><button type="button" data-k="c">HAMMER</button><button type="button" data-k="j">JUMP</button></div>`,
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
let ctx = null, node = null, band = null, band2 = null, active = 0, muted = false, clk = null;
const curBand = () => active ? band2 : band;
async function startAudio() {
  if (ctx) { await ctx.resume(); return; }
  ctx = host.audio();
  const gain = ctx.createGain(); gain.gain.value = 0.8; gain.connect(host.out);
  node = ctx.createScriptProcessor(4096, 0, 2);
  node.onaudioprocess = e => {
    const l = e.outputBuffer.getChannelData(0), r = e.outputBuffer.getChannelData(1);
    const b = curBand();
    if (!b) { l.fill(0); r.fill(0); return; }
    try {
      b.fill(l, r);
      if (muted) { l.fill(0); r.fill(0); }
      const c = b.clock();
      clk = { beat: c[0], bpb: c[1], bpm: c[2], finale: c[3] > 0, bar: c[5], end: e.playbackTime + e.outputBuffer.duration };
    } catch (err) { l.fill(0); r.fill(0); band = null; showErr(err); }
  };
  node.connect(gain);
  await ctx.resume();
  try {
    band = new host.Band(ctx.sampleRate, 3, false, 0);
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
  const b = fakeT * 120 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, finale: false, bpm: 124 };
}
const bandHit = () => { const b = curBand(); if (b) b.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', KeyZ: 'j', Space: 'c', Enter: 'c', NumpadEnter: 'c', KeyC: 'c', KeyX: 'c' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die('restart');
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'Enter') onAny();
});
host.on(window, 'keyup', e => { if (KEYMAP[e.code]) keys[KEYMAP[e.code]] = false; });
const touchKeys = { tl: 'l', tr: 'r', tc: 'c', tw: 'c', tj: 'j' };
const touches = new Map();
function touchUpdate() {
  const on = { l: false, r: false, j: false, c: false, d: false };
  for (const k of touches.values()) on[k] = true;
  Object.assign(keys, on);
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
// The sealed jug (planned with Veesh's wife, 2026-12-06): the Beis HaMikdash after the Yavanim. "Oy,
// look what a mess!" You clear rubble (Space) and dig out the oil jugs; the kohen (a kohen hedyot,
// the buddy, found at the start) checks each one: open, cracked, emptied... Only he can tell, so he's
// how the level is finished. The one with the Kohen Gadol's seal is under the big pile by the toppled
// idol: a fanfare, then pulling it out knocks the idol loose and it rolls after you down the long
// hall, over crumbling steps and spilled oil, till it jams in the Heichal's low door. The Kohen Gadol
// waits by the menorah: "Baruch Hashem! Now I can light the menorah!"
//   courtyard (teach: rubble, a jug, the slick, a crumbling bridge) -> FORK: up on the colonnade
//   (crumbling beams, quicker) or along the floor (rubble to clear, two jugs) -> crumbling steps over a
//   pit -> the idol and the big pile (the sealed jug) -> the chase -> the Heichal.
const COLS = 200, ROWS = 14;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const ground = (x0, x1, row) => box(x0, x1, row, ROWS - 1, '#');
const things = { drops: [], lamps: [], jugs: [], gold: null, pillars: [] };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const lamp = (x, row = 11) => things.lamps.push({ x: x * T + 8, y: row * T });
// a jug: `say` is what the kohen finds; `hidden` while its rubble is still on it
const jug = (x, row, say, hidden = false) => things.jugs.push({ x: x * T + 8, y: row * T, say, hidden, checked: false, sealed: say === 'SEALED' });
const pile = (x0, x1, y0, y1) => box(x0, x1, y0, y1, 'x');
// an avodah zara standing in the way: too tall to jump, so the latke's hammer has to smash it (a big
// one takes three whacks). Solid 'i' tiles while it stands.
const idols = [];
const statue = (x, row, big = false) => { const w = big ? 2 : 1, hgt = big ? 5 : 4; idols.push({ x0: x, x1: x + w - 1, y0: row - hgt + 1, y1: row, hp: big ? 3 : 1, big, shake: 0, warned: false }); box(x, x + w - 1, row - hgt + 1, row, 'i'); };

ground(0, 37, 11); box(0, 0, 0, 10, '#');
lamp(2);
const KOHEN_HOME = { x: 7 * T + 8, y: 11 * T };
jug(11, 11, 'Open! Not pure.');
pile(15, 15, 10, 10); jug(15, 11, 'Cracked!', true);
box(18, 22, 11, 11, 'o');                               // spilled oil: slippery
pile(26, 26, 9, 10); jug(26, 11, 'Empty! A Yavan drank it.', true);
box(29, 33, 9, 10, '#'); set(29, 10, 'w'); box(30, 31, 10, 10, ' ');   // a broken wall: a cracked stone hides a nook
things.gold = { x: 30 * T + 8, y: 11 * T, got: false };
for (const x of [5, 9, 13, 17, 20, 23, 31, 35]) drop(x, x === 31 ? 7 : 9);
statue(36, 10);                                        // the first avodah zara: smash it!
box(38, 40, 11, 13, ' '); box(38, 40, 11, 11, 'c');    // a crumbling bridge: keep moving
ground(41, 46, 11); lamp(42);
// FORK: up on the colonnade (crumbling beams) or along the floor (rubble to clear)
set(44, 10, '#'); box(45, 46, 9, 10, '#');
for (const [a, b, ch] of [[47, 49, '#'], [50, 52, 'c'], [53, 55, '#'], [56, 58, 'c'], [59, 61, '#'], [62, 64, 'c'], [65, 68, '#']]) box(a, b, 7, 7, ch);
for (const x of [48, 54, 60, 66]) things.pillars.push(x);
jug(60, 7, 'Lamp oil for an idol. FEH!');
statue(54, 6);                                         // one up on the colonnade too
for (const x of [48, 51, 54, 57, 63, 67]) drop(x, 5);
ground(47, 76, 11);
box(48, 52, 11, 11, 'o'); box(58, 61, 11, 11, 'o');
pile(55, 55, 8, 10); jug(55, 11, 'This one\'s a pickle jar...', true);
statue(64, 10); jug(64, 11, 'Open! Not pure.', true);
for (const x of [50, 53, 57, 62, 67]) drop(x, 9);
box(69, 70, 9, 10, '#'); lamp(73);
// crumbling steps over a pit
box(77, 83, 11, 13, ' '); box(78, 79, 9, 9, 'c'); box(81, 82, 9, 9, 'c');
ground(84, 96, 11);
jug(86, 11, 'Cracked!'); pile(89, 89, 10, 10);
for (const x of [78, 80, 82, 87, 90]) drop(x, x < 84 ? 7 : 9);
// the toppled idol, and the big pile beside it: the sealed jug
const IDOL0 = 91.5 * T;
statue(94, 10, true); jug(95, 11, 'SEALED', true);   // a BIG one, standing over the sealed jug
// the chase: a long hall to the Heichal
ground(97, 199, 11);
pile(102, 102, 10, 10); box(104, 108, 11, 11, 'o'); statue(110, 10);
box(114, 117, 11, 13, ' '); box(114, 117, 11, 11, 'c');
ground(120, 130, 10); pile(126, 126, 9, 9);
box(131, 134, 10, 13, ' '); box(131, 134, 10, 10, 'c'); ground(131, 134, 12);
lamp(138); box(141, 146, 11, 11, 'o'); statue(150, 10);
box(156, 159, 11, 13, ' '); box(156, 159, 11, 11, 'c');
statue(166, 10, true);
for (const x of [100, 106, 112, 118, 124, 128, 136, 144, 153, 162, 170]) drop(x, x > 119 && x < 131 ? 8 : 9);
const DOOR = 176;
box(DOOR, DOOR + 1, 0, 9, '#');                         // the Heichal's wall: a low door (a latke fits, an idol doesn't)
const KG = { x: 185 * T + 8, y: 11 * T, met: false, t: 0, lit: 0 };
const MENORAH = 190 * T;

const solidCh = ch => ch === '#' || ch === 'x' || ch === 'w' || ch === 'o' || ch === 'c' || ch === 'i';
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0 || y >= ROWS) return ' '; return map[y][x]; }

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, drops: 0, timer: 0, gold: false, shout: false, checked: 0, jug: false, chase: false };
const P = { x: 3 * T + 8, y: 11 * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, cHeld: false, slick: false };
const K = { x: KOHEN_HOME.x, y: KOHEN_HOME.y, found: false, trail: [], say: '', sayT: 0, bob: 0, face: -1 };
const IDOL = { x: IDOL0, y: 11 * T, v: 0, state: 'lying', t: 0, rot: 0 };
const hammer = { t: 0 };
let check = { x: P.x, y: P.y }, cam = 0, flash = 0, parts = [], winT = 0, heat = 0;
// KAN-KA-NIM: the crowd's answer on the chorus's long notes (Kankanim's 32 bars, the band's stabs on
// these bars: kan on 2 for two triplet 8ths, ka on the third, NIM on 3, as the band plays them,
// crates/latka/src/temple.rs RHYTHMS[0]). The whole Temple pops with it: a zoom punch, the jugs and
// oil drops jump, the lamps flare, a gold flash and the syllables in big letters.
const KAN_BARS = [18, 20, 24, 26, 28, 32], KAN_BEATS = [1, 1 + 2 / 3, 2], KAN_WORDS = ['KAN', 'KA', 'NIM!'];
const kan = { k: 0, n: -1, t: 9, last: -1, x: 0 };
function followKan(h, dt) {
  kan.k = Math.max(0, kan.k - dt * 5); kan.t += dt;
  if (!band && !window.HEARD) return;
  const pos = (h.bar % 32) * 4 + h.beat;
  if (kan.last >= 0 && pos >= kan.last && pos - kan.last < 1) for (const b of KAN_BARS) KAN_BEATS.forEach((o, i) => {
    const at = (b - 1) * 4 + o;
    if (kan.last < at && pos >= at) { kan.n = i; kan.t = 0; kan.k = i === 2 ? 1.4 : 0.8; kan.x = (Math.random() - 0.5) * 40;
      if (i === 2) for (const l of things.lamps) l.flare = game.t; }
  });
  kan.last = pos;
}
const crumbles = new Map();   // tile index -> seconds since stood on (then gone, then back)
function say(text, secs = 2.2) { K.say = text; K.sayT = secs; }
let kgSay = { text: '', t: 0 };

function onAny() {
  if (game.state === 'title') { game.state = 'play'; startAudio().catch(showErr); }
  else if (game.state === 'won' && winT > 3) host.done();
}
function collides(x, y, w, h) {
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solidCh(tileAt(tx * T + 1, ty * T + 1))) return true;
  return false;
}
function die(why = 'restart') {
  game.deaths++; game.why = why + ' at ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1);
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: Math.min(P.y, ROWS * T) - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#e8d8a8' : '#d9a441' });
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0;
  K.trail = []; if (K.found) { K.x = P.x - 14; K.y = P.y; }
  // the crumbled steps come back; in the chase the idol goes back up the hall
  for (const [i] of crumbles) { map[Math.floor(i / COLS)][i % COLS] = 'c'; }
  crumbles.clear();
  if (game.chase) { IDOL.x = Math.min(IDOL.x, P.x - 7 * T); IDOL.v = 0; IDOL.state = 'wait'; IDOL.t = 1.2; }
  flash = 0.3;
  if (why === 'idol') say(['Squashed! Again, quick!', 'RUN, latke!', 'Don\'t stop for anything!'][game.deaths % 3], 1.8);
  else if (why !== 'restart') say(['Careful! The steps are crumbling!', 'Oy! Mind the holes!', 'Up you get!'][game.deaths % 3], 1.8);
}

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  followKan(h, dt);
  if (game.state === 'won' || game.state === 'ending') { winT += dt; updateEnding(dt); updateParts(dt); updateKohen(dt); return; }
  game.timer += dt;
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const slick = P.ground && tileAt(P.x, P.y + 1) === 'o';
  const max = 108, acc = slick ? 260 : P.ground ? 900 : 620, fr = slick ? 120 : P.ground ? 1100 : 300;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), fr * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  hammer.t = Math.max(0, hammer.t - dt);
  for (const o of idols) o.shake = Math.max(0, o.shake - dt);
  if (keys.c && !P.cHeld && game.state === 'play' && hammer.t < 0.1) { hammer.t = 0.25; clearRubble(); }
  P.cHeld = keys.c;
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
      if (solidCh(ch)) landed = ty * T;
    }
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; }
    else P.y = ny;
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  if (game.state === 'play' && P.y > ROWS * T + 20) return die('fell');
  // crumbling steps: they go 0.45 s after you land on them, and come back 3 s later
  if (P.ground) for (const ex of [P.x - 5, P.x + 5]) { const tx = Math.floor(ex / T), ty = Math.floor((P.y + 1) / T); if (map[ty]?.[tx] === 'c' && !crumbles.has(ty * COLS + tx)) crumbles.set(ty * COLS + tx, 0); }
  for (const [i, t] of crumbles) {
    const nt = t + dt; crumbles.set(i, nt);
    const x = i % COLS, y = Math.floor(i / COLS);
    if (t < 0.45 && nt >= 0.45) { map[y][x] = ' '; for (let k = 0; k < 6; k++) parts.push({ x: x * T + Math.random() * T, y: y * T + 4, vx: (Math.random() - .5) * 40, vy: Math.random() * 40, t: .7, c: '#c8b480' }); }
    if (nt > 3.4 && !(Math.abs(P.x - (x * T + 8)) < 14 && Math.abs(P.y - (y * T + T)) < 20)) { map[y][x] = 'c'; crumbles.delete(i); }
  }
  updateKohen(dt);
  for (const o of idols) if (o.hp > 0 && !o.warned && K.found && o.x0 * T - P.x < 6 * T && o.x0 * T > P.x && Math.abs(o.y1 * T + T - P.y) < 3 * T) { o.warned = true; say(o.big ? 'A BIG avodah zara! Smash it, quick!' : 'An avodah zara! Quick, smash it!', 1.8); }
  updateIdol(dt, h);
  // pickups
  for (const j of things.jugs) if (!j.hidden && !j.checked && Math.abs(j.x - P.x) < 12 && Math.abs(j.y - P.y) < 16) checkJug(j);
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; pop(d.x, d.y, '#ffd36b'); }
  const G = things.gold;
  if (!G.got && map[10][29] !== 'w' && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - P.y) < 14) { G.got = true; game.gold = true; bandHit(); say('A golden cup! Hidden from the Yavanim!', 2.6); for (let i = 0; i < 16; i++) parts.push({ x: G.x, y: G.y - 8, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .8, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 14 && Math.abs(l.y - P.y) < 24 && check.x !== l.x) { check = { x: l.x, y: l.y }; l.flare = game.t; }
  // the Kohen Gadol
  if (P.x > (DOOR + 2) * T && !KG.met && game.state === 'play') { KG.met = true; game.state = 'ending'; winT = 0; P.vx = 0; bandHit(); }
  const nh = Math.min(8, game.checked + (game.chase ? 3 : 0));
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  const target = P.x - W / 2 + P.face * 30 + (game.chase ? 40 : 0);
  cam += (target - cam) * Math.min(1, dt * 5);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
  updateParts(dt);
  flash = Math.max(0, flash - dt);
}
function clearRubble() {
  // the rubble just in front of you (and over you): gone in a puff of dust
  let any = false;
  for (const dx of [P.face * 12, P.face * 4]) {
    const tx = Math.floor((P.x + dx) / T);
    for (let ty = Math.floor((P.y - 1) / T) - 3; ty <= Math.floor((P.y - 1) / T); ty++) {
      const ch = map[ty]?.[tx];
      if (ch === 'x' || ch === 'w') {
        // the whole pile goes (a wide pile too)
        const stack = [[tx, ty]];
        while (stack.length) { const [x, y] = stack.pop(); if (map[y]?.[x] !== 'x' && map[y]?.[x] !== 'w') continue; map[y][x] = ' '; any = true;
          for (let k = 0; k < 5; k++) parts.push({ x: x * T + Math.random() * T, y: y * T + Math.random() * T, vx: (Math.random() - .5) * 70, vy: -20 - Math.random() * 60, t: .6, c: k % 2 ? '#d8c89a' : '#9a8a6a' });
          for (const [ox, oy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) stack.push([x + ox, y + oy]); }
      }
    }
  }
  // and the avodah zara in front of you: WHACK
  for (const o of idols) if (o.hp > 0) {
    const fx = P.x + P.face * 14, top = P.y - 2;
    if (fx >= o.x0 * T - 2 && fx <= (o.x1 + 1) * T + 2 && top >= o.y0 * T && P.y - 12 <= (o.y1 + 1) * T) { smash(o); any = true; break; }
  }
  if (!any) return;
  for (const j of things.jugs) if (j.hidden && !solidCh(tileAt(j.x, j.y - 4))) { j.hidden = false; pop(j.x, j.y - 8, '#c8a060'); }
  if (!game.saidClear) { game.saidClear = 1; if (K.found) say('That\'s it! Clear it all away!', 1.6); }
}
function smash(o, byIdol = false) {
  o.hp = byIdol ? 0 : o.hp - 1; o.shake = 0.25;
  const cx0 = (o.x0 + o.x1 + 1) / 2 * T;
  for (let k = 0; k < 6; k++) parts.push({ x: cx0 + (Math.random() - .5) * 10, y: o.y0 * T + Math.random() * (o.y1 - o.y0 + 1) * T, vx: (Math.random() - .5) * 90, vy: -30 - Math.random() * 70, t: .5, c: k % 2 ? '#b0b0ba' : '#ffffff' });
  if (o.hp > 0) { if (!byIdol) say(['WHACK! Again!', 'One more!'][Math.min(1, 2 - o.hp)], 1); return; }
  box(o.x0, o.x1, o.y0, o.y1, ' ');
  for (let k = 0; k < (o.big ? 34 : 18); k++) parts.push({ x: cx0 + (Math.random() - .5) * 16 * (o.x1 - o.x0 + 1), y: o.y0 * T + Math.random() * (o.y1 - o.y0 + 1) * T, vx: (Math.random() - .5) * 160, vy: -40 - Math.random() * 140, t: .9, c: ['#9a9aa4', '#c8c8d0', '#6a6a76', '#ffd84a'][k % 4] });
  flash = Math.max(flash, 0.12); bandHit(); game.smashed = (game.smashed || 0) + 1;
  if (!byIdol && K.found) say(['SMASHED! Feh, avodah zara!', 'Gone! Ha!', 'Into pieces!'][game.smashed % 3], 1.4);
  for (const j of things.jugs) if (j.hidden && !solidCh(tileAt(j.x, j.y - 4))) { j.hidden = false; pop(j.x, j.y - 8, '#c8a060'); }
}
function checkJug(j) {
  if (!K.found) return;
  j.checked = true; game.checked++; bandHit();
  if (j.sealed) {
    game.jug = true; game.chase = true;
    say('The seal of the Kohen Gadol! PURE OIL!', 2.4);
    for (let i = 0; i < 30; i++) parts.push({ x: j.x, y: j.y - 10, vx: (Math.random() - .5) * 160, vy: -40 - Math.random() * 140, t: 1.1, c: i % 2 ? '#ffd84a' : '#fff6c0' });
    if (band) band.shout(); game.shout = true;
    check = { x: j.x, y: j.y };
    IDOL.state = 'wobble'; IDOL.t = 1.4;
    return;
  }
  say(j.say, 1.8);
  for (let i = 0; i < 6; i++) parts.push({ x: j.x, y: j.y - 8, vx: (Math.random() - .5) * 60, vy: -30 - Math.random() * 50, t: .5, c: '#a08a5a' });
}
function updateIdol(dt, h) {
  if (IDOL.state === 'lying' || IDOL.state === 'jammed') return;
  if (IDOL.state === 'wobble') { IDOL.t -= dt; IDOL.rot = Math.sin(IDOL.t * 30) * 0.08; if (IDOL.t <= 0) { IDOL.state = 'roll'; bandHit(); say('THE IDOL! RUN!', 1.6); } return; }
  if (IDOL.state === 'wait') { IDOL.t -= dt; if (IDOL.t <= 0) IDOL.state = 'roll'; return; }
  IDOL.v = Math.min(98, IDOL.v + 110 * dt);
  IDOL.x += IDOL.v * dt; IDOL.rot += IDOL.v * dt / 22;
  // it rides the floor (steps and all), and smashes the rubble in its way
  const col = Math.floor(IDOL.x / T);
  let top = ROWS;
  for (const cx of [col - 1, col, col + 1]) for (let y = 4; y < ROWS; y++) if (map[y]?.[cx] && '#oc'.includes(map[y][cx])) { top = Math.min(top, y); break; }
  if (top < ROWS) IDOL.y += (top * T - IDOL.y) * Math.min(1, dt * 10);
  for (const o of idols) if (o.hp > 0 && o.x0 <= col + 1 && o.x1 >= col + 1) smash(o, true);
  for (let y = 4; y < ROWS; y++) if (map[y][col + 1] === 'x') { map[y][col + 1] = ' '; for (let k = 0; k < 4; k++) parts.push({ x: (col + 1) * T + 8, y: y * T + 8, vx: 40 + Math.random() * 80, vy: -40 - Math.random() * 80, t: .6, c: '#d8c89a' }); }
  if (IDOL.x + 22 >= DOOR * T) { IDOL.x = DOOR * T - 22; IDOL.state = 'jammed'; flash = 0.2; bandHit(); for (let i = 0; i < 24; i++) parts.push({ x: DOOR * T, y: IDOL.y - 20, vx: -Math.random() * 120, vy: -Math.random() * 140, t: .9, c: i % 2 ? '#8a7a6a' : '#c8b480' }); say('It\'s stuck in the door! Ha!', 2); }
  if (game.state === 'play' && P.x - 6 < IDOL.x + 20 && P.x + 6 > IDOL.x - 20 && P.y > IDOL.y - 44) die('idol');
}
function updateEnding(dt) {
  KG.t += dt;
  if (game.state === 'ending') {
    // walk up to him, hand him the jug
    if (P.x < KG.x - 22) { P.x += 60 * dt; P.walk += dt * 6; P.face = 1; }
    if (KG.t > 0.6 && !KG.said) { KG.said = 1; kgSay = { text: 'Baruch Hashem! Now I can light the menorah!', t: 3.2 }; say('Pure oil, sealed!', 2); }
    if (KG.t > 3.4) KG.lit = Math.min(7, Math.floor((KG.t - 3.4) / 0.35) + 1);
    if (KG.t > 3.4 && !KG.ended) { KG.ended = 1; bandHit(); if (band) band.end(); }
    if (KG.t > 6.4) { game.state = 'won'; winT = 0; for (let i = 0; i < 30; i++) parts.push({ x: MENORAH, y: 5 * T, vx: (Math.random() - .5) * 140, vy: -60 - Math.random() * 120, t: 1.2, c: i % 2 ? '#ffd84a' : '#fff3c0' }); }
  }
  kgSay.t -= dt;
}
function updateKohen(dt) {
  K.bob += dt; K.sayT -= dt;
  if (!K.found) { if (Math.abs(P.x - K.x) < 30 && game.state === 'play') { K.found = true; bandHit(); say('Oy, look what a mess the Yavanim made!', 2.6); setTimeout(() => { if (K.sayT < 0.3) say('Find me every jug of oil. I\'ll check them!', 2.6); }, 2700); } return; }
  K.trail.push({ x: P.x, y: P.y });
  if (K.trail.length > 600) K.trail.shift();
  const lag = game.chase ? 10 : 26, tgt = K.trail.length > lag ? K.trail[K.trail.length - lag] : K.trail[0];
  const nx = K.x + (tgt.x - P.face * (game.chase ? 10 : 16) - K.x) * Math.min(1, dt * 6);
  if (Math.abs(nx - K.x) > 0.2) K.face = Math.sign(nx - K.x);
  K.x = nx; K.y += (tgt.y - K.y) * Math.min(1, dt * 6);
}
function pop(x, y, c) { for (let i = 0; i < 5; i++) parts.push({ x, y, vx: (Math.random() - .5) * 50, vy: -30 - Math.random() * 40, t: .4, c }); }
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
function drawJug(x, y, j, t) {
  const b = Math.round(y);
  g.save(); g.translate(Math.round(x), b);
  if (j.sealed && !j.checked) { g.fillStyle = `rgba(255,220,120,${0.25 + Math.sin(t * 5) * 0.1})`; g.beginPath(); g.arc(0, -8, 12, 0, Math.PI * 2); g.fill(); }
  const cracked = j.checked && !j.sealed;
  g.fillStyle = cracked ? '#8a6a4a' : '#b8804a'; g.beginPath(); g.ellipse(0, -6, 5, 6, 0, 0, Math.PI * 2); g.fill();
  g.fillRect(-2, -14, 4, 4); g.fillStyle = '#9a6a3a'; g.fillRect(-3, -15, 6, 2);
  g.fillStyle = '#e0b070'; g.fillRect(-3, -8, 2, 3);
  if (j.sealed) { g.fillStyle = '#c8303a'; g.fillRect(-3, -16, 6, 2); g.fillStyle = '#ffd84a'; g.fillRect(-1, -16, 2, 2); }
  if (cracked) { g.fillStyle = '#3a2a1a'; g.fillRect(-1, -9, 1, 5); g.fillRect(0, -6, 2, 1); }
  if (j.checked && !j.sealed) { g.fillStyle = '#e04040'; g.font = '8px "Press Start 2P"'; g.fillText('✕', -4, -18); }
  g.restore();
}
function drawKohen(x, y, t, face, gadol = false) {
  // a kohen: white linen tunic to the feet, the woven belt (blue, purple and red), the round white
  // hat, barefoot. The Kohen Gadol over it: the blue robe with its bells and pomegranates, the gold
  // ephod, the breastplate's twelve stones, the turban with its gold plate.
  g.save(); g.translate(Math.round(x), Math.round(y)); if (face < 0) g.scale(-1, 1);
  const step = Math.sin(t * 9) * (gadol ? 0 : 1);
  g.fillStyle = '#e0b088'; g.fillRect(-4 + step, -3, 3, 3); g.fillRect(1 - step, -3, 3, 3);              // bare feet
  g.fillStyle = '#f6f4ec'; g.fillRect(-6, -22, 12, 20);                                                     // the linen tunic
  if (gadol) {
    g.fillStyle = '#2a4ab0'; g.fillRect(-7, -20, 14, 17);                                                   // the me'il
    for (let i = 0; i < 5; i++) { g.fillStyle = i % 2 ? '#ffd84a' : '#c8303a'; g.fillRect(-6 + i * 3, -4, 2, 2); }   // bells and pomegranates
    g.fillStyle = '#d9b03a'; g.fillRect(-6, -20, 12, 8);                                                    // the ephod
    const st = ['#c8303a', '#3a9a5a', '#2a6ab0', '#e0b020'];
    for (let r = 0; r < 4; r++) for (let c = 0; c < 3; c++) { g.fillStyle = st[(r + c) % 4]; g.fillRect(-3 + c * 2, -19 + r * 2, 1, 1); }   // the breastplate
  }
  g.fillStyle = '#3a5ab0'; g.fillRect(-6, -14, 12, 2); g.fillStyle = '#8a3a8a'; g.fillRect(-6, -13, 12, 1); g.fillStyle = '#c8303a'; g.fillRect(4, -13, 2, 6);   // the belt
  g.fillStyle = '#e0b088'; g.fillRect(-4, -30, 9, 8);                                                       // face
  g.fillStyle = gadol ? '#e8e8e8' : '#5a3a20'; g.fillRect(-4, -24, 9, 3); g.fillRect(-4, -26, 2, 3);         // beard
  g.fillStyle = '#1a1020'; g.fillRect(1, -28, 1, 2); g.fillRect(3, -28, 1, 2);
  g.fillStyle = '#f6f4ec'; g.beginPath(); g.ellipse(0, -31, 6, 4, 0, Math.PI, 0); g.fill(); g.fillRect(-5, -32, 11, 2);   // the hat / turban
  if (gadol) { g.fillStyle = '#ffd84a'; g.fillRect(-2, -32, 6, 2); }                                         // the tzitz
  g.restore();
}
function drawStatue(o, t) {
  // a Greek statue on a plinth, striking a pose, very pleased with itself
  const w = (o.x1 - o.x0 + 1) * T, hgt = (o.y1 - o.y0 + 1) * T, sh = o.shake > 0 ? Math.sin(t * 90) * 2 : 0;
  const x = o.x0 * T + sh, y = o.y0 * T, s = w / 16;
  g.save(); g.translate(Math.round(x), y);
  g.fillStyle = '#8a8a96'; g.fillRect(0, hgt - 8 * s, w, 8 * s); g.fillStyle = '#a8a8b4'; g.fillRect(1, hgt - 8 * s, w - 2, 2);   // plinth
  const bx = w / 2, body = hgt - 8 * s;
  g.fillStyle = '#c8c8d2';
  g.fillRect(bx - 3 * s, body * 0.62, 2 * s, body * 0.38); g.fillRect(bx + 1 * s, body * 0.62, 2 * s, body * 0.38);   // legs
  g.fillRect(bx - 4 * s, body * 0.3, 8 * s, body * 0.34);                                                               // torso
  g.fillStyle = '#b4b4c0'; g.fillRect(bx - 5 * s, body * 0.52, 10 * s, 3 * s);                                         // a stone wrap
  g.fillStyle = '#c8c8d2'; g.fillRect(bx + 4 * s, body * 0.12, 2 * s, body * 0.24); g.fillRect(bx - 7 * s, body * 0.36, 3 * s, 2 * s);   // an arm up, an arm on the hip
  g.beginPath(); g.arc(bx, body * 0.2, 4 * s, 0, Math.PI * 2); g.fill();                                                 // head
  g.fillStyle = '#6a6a76'; g.fillRect(bx - 2 * s, body * 0.18, s, s); g.fillRect(bx + 1 * s, body * 0.18, s, s); g.fillRect(bx - 1.5 * s, body * 0.25, 3 * s, 0.8 * s);   // smug face
  g.fillStyle = '#7a9a5a'; for (let i = -2; i <= 2; i++) g.fillRect(bx + i * 1.8 * s - s / 2, body * 0.2 - 4.4 * s + Math.abs(i) * 0.6 * s, s, 1.4 * s);   // laurel
  if (o.big) { g.fillStyle = '#ffd84a'; g.beginPath(); g.moveTo(bx + 5 * s, body * 0.02); g.lineTo(bx + 7 * s, body * 0.08); g.lineTo(bx + 5.5 * s, body * 0.09); g.lineTo(bx + 7.5 * s, body * 0.16); g.lineTo(bx + 4.5 * s, body * 0.1); g.lineTo(bx + 6 * s, body * 0.09); g.fill(); }   // a lightning bolt, the show-off
  if (o.hp < (o.big ? 3 : 1)) { g.strokeStyle = '#3a3a46'; g.lineWidth = 1; g.beginPath(); g.moveTo(bx - 3 * s, body * 0.3); g.lineTo(bx, body * 0.45); g.lineTo(bx - 2 * s, body * 0.6); if (o.hp < 2) { g.moveTo(bx + 3 * s, body * 0.15); g.lineTo(bx + s, body * 0.35); } g.stroke(); }
  g.restore();
}
function drawIdol(t) {
  // the Yavanim's statue, toppled: a big stone head rolling like a wheel
  const x = IDOL.x, y = IDOL.y - 22;
  g.save(); g.translate(Math.round(x), Math.round(y)); g.rotate(IDOL.state === 'lying' ? 1.4 : IDOL.rot);
  g.fillStyle = '#9a9aa4'; g.beginPath(); g.arc(0, 0, 22, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#7a7a86'; g.beginPath(); g.arc(0, 0, 22, 0.3, 1.6); g.lineTo(0, 0); g.fill();
  g.fillStyle = '#5a5a66'; g.fillRect(-10, -6, 6, 3); g.fillRect(4, -6, 6, 3); g.fillRect(-2, -2, 4, 8); g.fillRect(-7, 9, 14, 2);   // a grumpy stone face
  g.fillStyle = '#6a7a5a'; for (let i = -3; i <= 3; i++) g.fillRect(i * 5 - 2, -22 + Math.abs(i), 4, 4);   // a stone laurel
  g.restore();
}
function draw() {
  const t = game.t, cx = Math.round(cam);
  const sky = g.createLinearGradient(0, 0, 0, H); sky.addColorStop(0, '#7ab0e0'); sky.addColorStop(1, '#e8e0c8');
  g.fillStyle = sky; g.fillRect(0, 0, W, H);
  g.save();
  if (kan.k > 0) { const z = 1 + kan.k * 0.025; g.translate(W / 2, H * 0.7); g.scale(z, z); g.translate(-W / 2, -H * 0.7 - kan.k * 2); }
  g.translate(-cx, 0);
  // the courts behind: walls of white-gold stone, gates, and the Heichal rising at the end
  g.fillStyle = '#d8c89a'; for (let i = -1; i < 10; i++) { const bx = Math.floor(cx * 0.5 / 90) * 90 + i * 90 + cx * 0.5; g.fillRect(bx, 4 * T, 80, 7 * T); g.fillStyle = '#b8a878'; g.fillRect(bx + 30, 7 * T, 20, 4 * T); g.beginPath(); g.arc(bx + 40, 7 * T, 10, Math.PI, 0); g.fill(); g.fillStyle = '#d8c89a'; }
  { const hx = (DOOR - 2) * T; g.fillStyle = '#f0e6c8'; g.fillRect(hx, 0, (COLS - DOOR + 2) * T, 11 * T); g.fillStyle = '#d9b03a'; g.fillRect(hx, 1 * T, (COLS - DOOR + 2) * T, 4); g.fillStyle = '#c8b480'; for (let x = hx + 20; x < COLS * T; x += 40) g.fillRect(x, 2 * T, 8, 9 * T); }
  // colonnade pillars
  for (const x of things.pillars) { g.fillStyle = '#e8dcb8'; g.fillRect(x * T + 3, 8 * T, 10, 3 * T); g.fillStyle = '#c8b890'; g.fillRect(x * T + 5, 8 * T, 2, 3 * T); }
  // tiles
  const x0 = Math.max(0, Math.floor(cx / T)), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T;
    if (ch === ' ') continue;
    if (ch === '#' || ch === 'w' || ch === 'o') {
      const top = y > 0 && !solidCh(map[y - 1][x]);
      g.fillStyle = '#e8d8a8'; g.fillRect(px, py, T, T);
      g.fillStyle = '#c8b480'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (top) { g.fillStyle = '#f6eccc'; g.fillRect(px, py, T, 2); }
      if (ch === 'w') { g.fillStyle = '#8a7a5a'; g.fillRect(px + 3, py + 3, 1, 6); g.fillRect(px + 4, py + 8, 5, 1); g.fillRect(px + 9, py + 8, 1, 5); }
      if (ch === 'o') { g.fillStyle = 'rgba(120,90,30,.55)'; g.fillRect(px, py, T, 4); g.fillStyle = 'rgba(255,240,180,.8)'; g.fillRect(px + ((x * 5 + Math.floor(t * 3)) % 12), py + 1, 3, 1); }
    } else if (ch === 'c') {
      const k = crumbles.get(y * COLS + x), sh = k !== undefined ? (Math.random() - .5) * 2 * Math.min(1, k * 3) : 0;
      g.fillStyle = '#d8c48a'; g.fillRect(px + sh, py, T, 7); g.fillStyle = '#a89460'; g.fillRect(px + 4 + sh, py + 2, 1, 4); g.fillRect(px + 10 + sh, py + 1, 1, 5); g.fillRect(px + sh, py + 7, T, 1);
    } else if (ch === 'x') {
      g.fillStyle = '#b8a47a'; g.fillRect(px + 1, py + 2, T - 2, T - 2);
      g.fillStyle = '#9a8660'; g.fillRect(px + 2, py + 4, 6, 5); g.fillRect(px + 9, py + 8, 5, 6);
      g.fillStyle = '#7a5a3a'; g.fillRect(px + 3 + (x * 3 % 5), py + 1, 7, 2);                               // a broken beam
      g.fillStyle = '#d8c89a'; g.fillRect(px + 10, py + 3, 3, 3);
    }
  }
  const G = things.gold; if (!G.got) { g.fillStyle = '#ffd700'; g.fillRect(G.x - 4, G.y - 12, 8, 6); g.fillRect(G.x - 1, G.y - 6, 2, 4); g.fillRect(G.x - 4, G.y - 2, 8, 2); }
  for (const l of things.lamps) {
    const on = check.x === l.x, fl = Math.max(0, 1 - (t - (l.flare ?? -9)) * 2);
    g.fillStyle = '#8a7a5a'; g.fillRect(l.x - 1, l.y - 16, 3, 16); g.fillStyle = '#c89a40'; g.fillRect(l.x - 4, l.y - 18, 9, 3);
    if (on || fl > 0) { g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(l.x, l.y - 22 - fl * 3, 2, 4 + fl * 3, 0, 0, Math.PI * 2); g.fill(); }
  }
  for (const d of things.drops) if (!d.got) { const yy = d.y + Math.sin(t * 3 + d.x) * 1.5 - kan.k * 4, x = d.x; g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill(); }
  for (const j of things.jugs) if (!j.hidden && !(j.sealed && j.checked)) drawJug(j.x, j.y - Math.round(kan.k * 3), j, t);
  // the menorah: seven branches, lit one by one
  { const mx = MENORAH, my = 11 * T; g.fillStyle = '#d9b03a'; g.fillRect(mx - 2, my - 46, 4, 46); g.fillRect(mx - 12, my - 4, 24, 4);
    for (let i = 1; i <= 3; i++) { g.strokeStyle = '#d9b03a'; g.lineWidth = 3; g.beginPath(); g.arc(mx, my - 46, i * 9, 0, Math.PI); g.stroke(); }
    g.lineWidth = 1;
    for (let i = 0; i < 7; i++) { const lx = mx - 27 + i * 9; g.fillStyle = '#d9b03a'; g.fillRect(lx - 2, my - 49, 5, 3); if (KG.lit > (i < 3 ? i : i === 3 ? 6 : i - 1) || (game.state === 'won')) { g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(lx + 0.5, my - 54, 2, 4 + Math.sin(t * 9 + i), 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#fff3c0'; g.fillRect(lx, my - 54, 1, 2); } } }
  drawKohen(KG.x, KG.y, t, -1, true);
  for (const o of idols) if (o.hp > 0) drawStatue(o, t);
  drawIdol(t);
  if (!K.found) { drawKohen(K.x, K.y, 0, -1); g.fillStyle = '#3a2a1a'; g.font = '8px "Press Start 2P"'; g.fillText('?', K.x - 3, K.y - 40 - Math.abs(Math.sin(t * 3)) * 3); }
  else { drawKohen(K.x, K.y, K.bob * (Math.abs(P.vx) > 10 ? 1 : 0), K.face); if (game.jug && game.state !== 'won' && !(game.state === 'ending' && KG.t > 1)) { const j = things.jugs.find(j => j.sealed); drawJug(K.x + K.face * 2, K.y - 34, j, t); } }
  if (game.state === 'ending' && KG.t > 1 && KG.t < 3.4) { const j = things.jugs.find(j => j.sealed); drawJug(KG.x - 12, KG.y - 14, j, t); }
  if (game.state !== 'title') {
    const lx = Math.round(P.x - 8), ly = Math.round(P.y - 11);
    g.fillStyle = '#6e3f0f'; const ph = Math.sin(P.walk);
    if (P.ground || game.state !== 'play') { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save(); if (P.face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    const squash = P.ground ? 0 : (P.vy < 0 ? -1 : 1);
    { const sw = hammer.t > 0 ? Math.sin((0.25 - hammer.t) / 0.25 * Math.PI) : 0, a = -1.1 + sw * 2.4;   // the hammer: over the shoulder, then WHACK
      g.save(); g.translate(lx + 11, ly + 6); g.rotate(a); g.fillStyle = '#8a5a2a'; g.fillRect(-1, -12, 2, 12); g.fillStyle = '#7a7a86'; g.fillRect(-4, -15, 8, 5); g.fillStyle = '#a8a8b4'; g.fillRect(-4, -15, 8, 1); g.restore(); }
    g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1 - squash, 16, 11 + squash);
    g.restore();
  }
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  g.restore();
  if (flash > 0) { g.fillStyle = `rgba(255,240,200,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  if (kan.k > 0) { g.fillStyle = `rgba(255,216,74,${kan.k * 0.12})`; g.fillRect(0, 0, W, H); }
  if (kan.n >= 0 && kan.t < 0.5 && game.state !== 'title') {
    const w = KAN_WORDS[kan.n], sz = kan.n === 2 ? 24 : 16, a = Math.max(0, 1 - kan.t * 2), up = kan.t * 30;
    g.font = sz + 'px "Press Start 2P"'; const tw = g.measureText(w).width, x = Math.round(W / 2 - tw / 2 + (kan.n - 1) * 70 + kan.x), y = Math.round(70 - up);
    g.globalAlpha = a; g.fillStyle = '#7a3a10'; g.fillText(w, x + 2, y + 2); g.fillStyle = '#ffd84a'; g.fillText(w, x, y); g.globalAlpha = 1;
  }
  bubs = [];
  if (kgSay.t > 0) bubble(kgSay.text, KG.x - cx, KG.y - 44);
  if (K.sayT > 0 && K.say && K.found) bubble(K.say, K.x - cx, K.y - 40);
  g.font = '8px "Press Start 2P"';
  if (game.state !== 'title') {
    const n = things.jugs.filter(j => j.checked).length;
    g.fillStyle = '#3a2a1a'; g.fillText('jugs checked ' + n + (game.jug ? '  PURE OIL!' : ''), 8, 16);
    const s = '•' + game.drops + (game.deaths ? ' ✕' + game.deaths : ''); g.fillStyle = '#7a4a10'; g.fillText(s, W - 8 - g.measureText(s).width, 16);
  }
  if (game.state === 'title') cardBox(['THE SEALED JUG', '', 'The Yavanim made a mess of the', 'Beis HaMikdash. Find the pure oil!', '', '← → run   ↑ jump', 'Space / Enter: HAMMER', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1.2) cardBox(['THE MENORAH IS LIT!', '', 'One sealed jug of pure oil.', '', 'jugs checked ' + game.checked + '   oil drops ' + game.drops, 'avodah zaras smashed ' + (game.smashed || 0) + '   falls ' + game.deaths, game.gold ? 'and the GOLDEN CUP!' : '(a golden cup is hidden somewhere)', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 3 ? 'tap to play again' : '']);
}
let bubs = [];
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(24, y - 14));
  for (let k = 0; k < 6 && bubs.some(b => bx < b[0] + b[2] + 2 && bx + w + 2 > b[0] && by < b[1] + 17 && by + 17 > b[1]); k++) by -= 18;
  bubs.push([bx, by, w]);
  g.fillStyle = '#fff6ec'; g.fillRect(bx, by, w, 14); g.strokeStyle = '#8a7a5a'; g.strokeRect(bx + 0.5, by + 0.5, w - 1, 13);
  if (by + 14 <= y) g.fillRect(Math.round(Math.max(bx + 2, Math.min(bx + w - 6, x))) - 2, by + 14, 4, 3);
  g.fillStyle = '#3a1a10'; g.fillText(text, bx + 5, by + 11);
}
function cardBox(lines) {
  g.fillStyle = 'rgba(30,22,10,.86)'; g.fillRect(36, 18, W - 72, H - 36);
  g.strokeStyle = '#ffd84a'; g.strokeRect(36.5, 18.5, W - 73, H - 37);
  g.font = '8px "Press Start 2P"';
  lines.forEach((l, i) => { g.fillStyle = i === 0 ? '#ffd84a' : '#f6eee8'; const w = g.measureText(l).width; g.fillText(l, Math.round((W - w) / 2), 36 + i * 15); });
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
window.TEST = { update, draw, keys, die, game, P, K, KG, IDOL, things, map, crumbles, checkJug, clearRubble, DOOR, get check() { return check; }, get cam() { return cam; }, get band() { return band; }, loadBand: async rate => { band = new host.Band(rate, 3, false, 0); }, fillAudio: (l, r) => { band.fill(l, r); }, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
