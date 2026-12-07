// Wine and cheese: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('cheese', {
  css: `
#tl { left: 0; width: 20%; } #tr { left: 20%; width: 20%; } #tc { left: 42%; width: 19%; } #tw { left: 61%; width: 19%; } #tj { right: 0; width: 20%; }
#tc::after { content: 'CHEESE'; } #tw::after { content: 'WINE'; } #tj::after { content: 'JUMP'; }
#pad { grid-template-columns: 1fr 1fr 1fr 1fr 1.2fr; }
#pad button { font-size: min(16px, 2.6vw); }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tc"></div><div id="tw"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="c">🧀</button><button type="button" data-k="w">🍷</button><button type="button" data-k="j">JUMP</button></div>`,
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
    band = new host.Band(ctx.sampleRate, 3, false);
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
  const b = fakeT * 120 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, finale: false, bpm: 140 };
}
const bandHit = () => { if (band) band.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', KeyZ: 'j', Space: 'c', KeyC: 'c', KeyX: 'w', ShiftLeft: 'w', ShiftRight: 'w' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die('restart');
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'Enter') onAny();
});
host.on(window, 'keyup', e => { if (KEYMAP[e.code]) keys[KEYMAP[e.code]] = false; });
const touchKeys = { tl: 'l', tr: 'r', tc: 'c', tw: 'w', tj: 'j' };
const touches = new Map();
function touchUpdate() {
  const on = { l: false, r: false, j: false, c: false, w: false };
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
// Wine and cheese (Veesh 2026-11-28): the Greek camp outside the town, by night. You collect cheese
// and wine and throw them (Space: cheese, X: wine; Up jumps). The Yavanim march at you and steal
// your cheese if they reach you. Throw them cheese and they gobble it and fall asleep (30 s), sitting
// down snoring: a sleeping Yavan is a step to stand on. Wine is lobbed over walls and splashes: every
// Yavan it wets gets dizzy and staggers off (into the river, if there's one behind him). Your buddy is
// Ez, the goat: once you've found her she follows you and makes you a fresh cheese whenever you're low.
// At the end, Eliporni in his tent: feed him what he wants (cheese, then wine, then cheese...) till
// he nods off, then jump on his head.
//   start (find Ez) -> one Yavan (teach cheese) -> the guard at the wall (teach the sleeper step) ->
//   the plateau (a hidden hay cave: the gelt) -> wine jars -> the palisade and three Yavanim behind
//   it (teach wine: lob it over) -> FORK: the tent tops (a guard to sleep into a step) or the river
//   stones (a Yavan on a stone: wine him into the river, or sleep him and hop him) -> the march (the
//   band's shout: a column of Yavanim, the well, the barricade) -> Eliporni's tent.
const COLS = 212, ROWS = 14;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const things = { drops: [], lamps: [], cheese: [], wine: [], gelt: null, tents: [] };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const lamp = (x, y = 11) => things.lamps.push({ x: x * T + 8, y: (y + 1) * T });
const cheese = (x, y = 11, re = 0) => things.cheese.push({ x: x * T + 8, y: (y + 1) * T - 5, got: false, re, t: 0 });
const wine = (x, y = 11, re = 0) => things.wine.push({ x: x * T + 8, y: (y + 1) * T - 7, got: false, re, t: 0 });
const yavanim = [];
// a Yavan on his beat [x0, x1] (columns): he walks it, and marches at you when you're near, never off it
const yavan = (x, x0, x1, y = 12) => yavanim.push({ x: x * T + 8, y: y * T, x0: x0 * T + 8, x1: x1 * T + 8, dir: -1, state: 'walk', t: 0, vy: 0, home: x * T + 8, bob: Math.random() * 6, said: 0 });

box(0, COLS - 1, 12, 13, '#');            // the ground
box(0, 0, 0, 11, '#'); box(COLS - 1, COLS - 1, 0, 11, '#');
// The hills: Ez the goat by her hay.
lamp(3); cheese(7); drop(5, 10); drop(14, 10); drop(16, 10);
set(12, 11, 'h');
// One Yavan: throw him cheese.
cheese(17); cheese(19);
yavan(28, 22, 30);
for (const x of [24, 26, 28, 30]) drop(x, 9);
// The guard at the wall: sleep him, stand on him, up.
yavan(40, 39, 40);
box(41, 56, 8, 11, '#');
box(50, 55, 10, 11, ' '); set(56, 10, 'f'); set(56, 11, 'f');   // the hay cave (a fake bale: walk through)
things.gelt = { x: 51 * T + 8, y: 12 * T, got: false };
for (const x of [43, 45, 47, 49, 51, 53]) drop(x, 6);
// The wine jars.
lamp(60); wine(58); wine(59); wine(61); cheese(62);
// The palisade, three Yavanim behind it: lob the wine over.
box(65, 65, 10, 11, 'p');
yavan(69, 67, 72); yavan(72, 69, 75); yavan(75, 72, 77);
for (const x of [68, 71, 74, 77]) drop(x, 10);
box(80, 80, 10, 11, 'p');
// The fork. High: the guard at the stack, then the tent tops. Low: the river stones, a Yavan on one.
lamp(81); wine(82); cheese(83);
yavan(85, 84, 85);
box(86, 87, 8, 10, 'h');                  // the hay cart (4 high, a latke squeezes under it; a Yavan can't)
box(90, 111, 12, 13, '~');                // the river
for (const [a, b] of [[93, 94], [97, 98], [102, 103], [107, 108]]) box(a, b, 12, 13, 's');
yavan(102, 102, 103);
box(88, 96, 7, 7, '='); box(99, 106, 6, 6, '='); box(109, 116, 7, 7, '=');   // tent tops
things.tents.push([88, 96, 7], [99, 106, 6], [109, 116, 7]);
for (const x of [90, 92, 94, 101, 103, 105, 111, 113, 115]) drop(x, x > 98 && x < 107 ? 4 : 5);
for (const x of [95, 100, 105]) drop(x, 10);
// The march (the shout): a column of Yavanim coming at you, the well, the barricade.
lamp(128); cheese(126); wine(127); cheese(130); wine(131);
yavan(140, 133, 145); yavan(143, 134, 145);
box(147, 149, 12, 13, '~');               // the well
yavan(156, 153, 159); yavan(158, 153, 159);
yavan(164, 163, 164);
box(165, 166, 8, 11, 'h');                // the barricade (4 high): sleep its guard, up
box(167, 172, 10, 11, 'h');
for (const x of [136, 139, 142, 148, 152, 156, 165, 168, 171]) drop(x, x === 148 ? 9 : x > 164 ? 6 : 10);
// Eliporni's tent: the table with fresh cheese and wine, then the general on his cushions.
lamp(177); cheese(182, 11, 4); wine(184, 11, 4); cheese(186, 11, 4); wine(188, 11, 4);
box(196, 210, 11, 11, '#');               // the dais
const BOSS = { x: 203 * T, y: 11 * T, want: 'c', fed: 0, need: 6, state: 'awake', t: 0, throwT: 2, said: '', sayT: 0, swat: 0, nod: 0 };
const TENT = 176;

const FLAMMABLE = '';
const solidCh = ch => ch === '#' || ch === 'h' || ch === 'p' || ch === 's' || ch === 'k';
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0) return ' '; if (y >= ROWS) return ' '; return map[y][x]; }
// sleeping Yavanim are boxes you can stand on (20 tall, 16 wide): with a jump, four tiles up
const bossBox = () => ({ x0: BOSS.x - 16, x1: BOSS.x + 16, y0: BOSS.y - 32, y1: BOSS.y });
const sleeperBox = y => ({ x0: y.x - 8, x1: y.x + 8, y0: y.y - 20, y1: y.y });
const asleep = y => y.state === 'sleep' || y.state === 'yawn';

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, drops: 0, timer: 0, gelt: false, shout: false, cheese: 0, wine: 0, slept: 0 };
const P = { x: 3 * T + 8, y: 12 * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, hurt: 0, cHeld: false, wHeld: false, cool: 0 };
// Ez, the goat
const E = { x: 10 * T + 8, y: 12 * T, found: false, trail: [], say: '', sayT: 0, milk: 0, bob: 0, face: -1 };
let check = { x: P.x, y: P.y }, cam = 0, flash = 0, parts = [], shots = [], winT = 0, heat = 0, bossSay = { text: '', t: 0 };
function say(text, secs = 2.2) { E.say = text; E.sayT = secs; }
function bossTalk(text, secs = 1.6) { bossSay = { text, t: secs }; }

function onAny() {
  if (game.state === 'title') { game.state = 'play'; startAudio().catch(showErr); }
  else if (game.state === 'won' && winT > 3) host.done();
}
function sleeperHit(x0, x1, y0, y1) {
  for (const y of yavanim) if (asleep(y)) { const b = sleeperBox(y); if (x1 > b.x0 && x0 < b.x1 && y1 > b.y0 && y0 < b.y1) return b; }
  { const b = bossBox(); if (x1 > b.x0 && x0 < b.x1 && y1 > b.y0 && y0 < b.y1) return b; }
  return null;
}
function collides(x, y, w, h) {
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solidCh(tileAt(tx * T + 1, ty * T + 1))) return true;
  return !!sleeperHit(x - w / 2, x + w / 2, y - h, y);
}
const overlaps = (x0, x1, y0, y1) => P.x + P.w / 2 > x0 && P.x - P.w / 2 < x1 && P.y > y0 && P.y - P.h < y1;

function die(why = 'restart') {
  game.deaths++; game.why = why + ' at ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1);
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: P.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#4a8ad0' : '#d9a441' });
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0; P.hurt = 0;
  E.trail = []; if (E.found) { E.x = P.x - 16; E.y = P.y; }
  game.cheese = Math.max(game.cheese, 2);   // Ez has one ready for you
  flash = 0.3;
  if (why !== 'restart') say(['Meeeh! Splash!', 'Soggy latke!', 'Again! Meh!'][game.deaths % 3], 1.8);
}

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  if (game.state === 'won') { winT += dt; updateParts(dt); updateShots(dt); return; }
  game.timer += dt;
  // run
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = 108, acc = P.ground ? 900 : 620;
  if (P.hurt > 0.6) { /* knocked back: no steering for a moment */ }
  else if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  if (P.hurt <= 0.6) P.vx = Math.max(-max, Math.min(max, P.vx));
  P.hurt = Math.max(0, P.hurt - dt);
  // jump
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120 && P.hurt <= 0.6) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  // throw: Space cheese (straight), X wine (lobbed)
  P.cool -= dt;
  if (keys.c && !P.cHeld && P.cool <= 0 && game.state === 'play') throwIt('c');
  if (keys.w && !P.wHeld && P.cool <= 0 && game.state === 'play') throwIt('w');
  P.cHeld = keys.c; P.wHeld = keys.w;
  // move and collide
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
      if (ch === '=' && P.y <= ty * T + 0.5) landed = ty * T;
    }
    const sb = sleeperHit(P.x - P.w / 2, P.x + P.w / 2, ny - 1, ny);
    if (sb && P.y <= sb.y0 + 0.5) landed = landed === null ? sb.y0 : Math.min(landed, sb.y0);
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; }
    else P.y = ny;
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  if (game.state === 'play' && (tileAt(P.x, P.y + 1) === '~' && P.ground === false && P.y > 12 * T - 2 || P.y > ROWS * T + 20)) return die('water');
  if (game.state === 'play' && tileAt(P.x, P.y - 2) === '~') return die('water');

  updateGoat(dt);
  updateYavanim(dt, h);
  updateShots(dt);
  updateBoss(dt, h);
  // pickups
  for (const c of things.cheese) {
    if (c.got) { if (c.re && (c.t -= dt) <= 0 && game.cheese < 3) c.got = false; continue; }
    if (Math.abs(c.x - P.x) < 11 && Math.abs(c.y - (P.y - 6)) < 12 && game.cheese < 5) { c.got = true; c.t = c.re; game.cheese++; pop(c.x, c.y, '#ffd84a'); if (!game.saidC) { game.saidC = 1; say('Cheese! Space throws it!', 2.4); } }
  }
  for (const w of things.wine) {
    if (w.got) { if (w.re && (w.t -= dt) <= 0 && game.wine < 3) w.got = false; continue; }
    if (Math.abs(w.x - P.x) < 11 && Math.abs(w.y - (P.y - 6)) < 13 && game.wine < 5) { w.got = true; w.t = w.re; game.wine++; pop(w.x, w.y, '#c0305a'); if (!game.saidW) { game.saidW = 1; say('Wine! X lobs it!', 2.4); } }
  }
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; pop(d.x, d.y, '#ffd36b'); }
  const G = things.gelt;
  if (!G.got && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - 6 - (P.y - 6)) < 12) { G.got = true; game.gelt = true; bandHit(); say('Golden gelt! Meeeh!', 2); for (let i = 0; i < 16; i++) parts.push({ x: G.x, y: G.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .8, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 14 && Math.abs(l.y - P.y) < 24 && check.x !== l.x) { check = { x: l.x, y: l.y }; l.flare = game.t; bandHit(); }
  // the march: the band shouts
  if (!game.shout && P.x > 129 * T) { game.shout = true; if (band) band.shout(); }
  const nh = Math.min(8, game.slept);
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  // camera
  const target = P.x - W / 2 + P.face * 30;
  cam += (target - cam) * Math.min(1, dt * 5);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
  updateParts(dt);
  flash = Math.max(0, flash - dt);
}
function pop(x, y, c) { for (let i = 0; i < 5; i++) parts.push({ x, y, vx: (Math.random() - .5) * 50, vy: -30 - Math.random() * 40, t: .4, c }); }

function throwIt(kind) {
  if (kind === 'c' && game.cheese <= 0) { if (E.found) say('No cheese! Meh, wait...', 1.4); return; }
  if (kind === 'w' && game.wine <= 0) return;
  P.cool = 0.28;
  if (kind === 'c') { game.cheese--; shots.push({ kind, x: P.x + P.face * 6, y: P.y - 6, vx: P.face * 260, vy: -60, t: 0 }); }
  else { game.wine--; shots.push({ kind, x: P.x + P.face * 6, y: P.y - 8, vx: P.face * 150 + P.vx * 0.3, vy: -280, t: 0, spin: 0 }); }
}
function splash(x, y) {
  bandHit();
  for (let i = 0; i < 16; i++) parts.push({ x, y, vx: (Math.random() - .5) * 140, vy: -40 - Math.random() * 110, t: .7, c: i % 3 ? '#a0204a' : '#e05a7a' });
  for (const yv of yavanim) if (!asleep(yv) && yv.state !== 'gone' && Math.abs(yv.x - x) < 3.5 * T && Math.abs(yv.y - 10 - y) < 3 * T) {
    yv.state = 'dizzy'; yv.t = 8; yv.dir = Math.sign(yv.x - P.x) || 1; yv.say = 'Hic!'; yv.sayT = 1.2;
  }
}
function updateShots(dt) {
  for (const s of shots) {
    s.t += dt;
    s.vy += (s.kind === 'c' ? 300 : 900) * dt;
    s.x += s.vx * dt; s.y += s.vy * dt; if (s.spin !== undefined) s.spin += dt * 14;
    // a Yavan in the way
    for (const y of yavanim) {
      if (y.state === 'gone' || asleep(y) || y.state === 'eat') continue;
      if (Math.abs(s.x - y.x) < 9 && s.y > y.y - 24 && s.y < y.y) {
        if (s.kind === 'c') { y.state = 'eat'; y.t = 0.7; y.say = 'Gobble!'; y.sayT = 0.9; bandHit(); s.dead = true; }
        else { splash(s.x, s.y); s.dead = true; }
        break;
      }
    }
    if (s.dead) continue;
    // Eliporni
    if (game.state === 'play' && BOSS.state === 'awake' && s.x > BOSS.x - 22 && s.x < BOSS.x + 22 && s.y > BOSS.y - 46 && s.y < BOSS.y) { feedBoss(s.kind); s.dead = true; if (s.kind === 'w') for (let i = 0; i < 8; i++) parts.push({ x: s.x, y: s.y, vx: (Math.random() - .5) * 80, vy: -Math.random() * 80, t: .5, c: '#a0204a' }); continue; }
    // the ground: cheese stays where it lands (pick it up again, or leave it for a Yavan), wine smashes
    const ch = tileAt(s.x, s.y + 3);
    if (solidCh(ch) || ch === '=' && s.vy > 0 || ch === '~' || solidCh(tileAt(s.x + Math.sign(s.vx) * 4, s.y))) {
      if (s.kind === 'w') splash(s.x, s.y);
      else if (ch !== '~' && !solidCh(tileAt(s.x, s.y - 4))) things.cheese.push({ x: s.x, y: Math.floor((s.y + 3) / T) * T - 5, got: false, re: 0, t: 0, dropped: true });
      s.dead = true;
    }
    if (s.t > 3) s.dead = true;
  }
  shots = shots.filter(s => !s.dead);
}

function updateGoat(dt) {
  E.bob += dt; E.sayT -= dt;
  if (!E.found) { if (Math.abs(P.x - E.x) < 34 && game.state === 'play') { E.found = true; say('Meeeh! I\'m Ez. I make cheese!', 2.8); bandHit(); game.cheese = Math.max(game.cheese, 1); } return; }
  E.trail.push({ x: P.x, y: P.y });
  if (E.trail.length > 600) E.trail.shift();
  const lag = 30, tgt = E.trail.length > lag ? E.trail[E.trail.length - lag] : E.trail[0];
  const nx = E.x + (tgt.x - P.face * 14 - E.x) * Math.min(1, dt * 6);
  if (Math.abs(nx - E.x) > 0.2) E.face = Math.sign(nx - E.x);
  E.x = nx; E.y += (tgt.y - E.y) * Math.min(1, dt * 6);
  // a fresh cheese whenever you're low
  if (game.cheese < 2 && game.state === 'play') { E.milk += dt; if (E.milk > 4) { E.milk = 0; game.cheese++; pop(E.x, E.y - 12, '#ffd84a'); if (E.sayT < 0) say(['Meh! Fresh cheese!', 'Here, cheese!', 'Meeeh!'][Math.floor(game.t) % 3], 1.4); } }
  else E.milk = 0;
}

function onGroundY(y) {
  // a Yavan's feet: land on solid ground, stones and tent tops
  const ch = tileAt(y.x, y.y + 1);
  return solidCh(ch) || ch === '=';
}
function updateYavanim(dt, h) {
  for (const y of yavanim) {
    y.bob += dt; y.sayT = (y.sayT || 0) - dt;
    if (y.state === 'gone') continue;
    // gravity
    if (!onGroundY(y) && !asleep(y)) { y.vy = Math.min(y.vy + 900 * dt, 420); y.y += y.vy * dt; if (onGroundY(y)) { y.y = Math.floor(y.y / T) * T; y.vy = 0; } }
    if (tileAt(y.x, y.y - 2) === '~' || y.y > ROWS * T) { y.state = 'gone'; y.say = 'Hic! Blub...'; y.sayT = 2; bandHit(); for (let i = 0; i < 10; i++) parts.push({ x: y.x, y: 12 * T, vx: (Math.random() - .5) * 60, vy: -60 - Math.random() * 60, t: .7, c: '#9ac8f0' }); continue; }
    const near = Math.abs(P.x - y.x) < 7 * T && Math.abs(P.y - y.y) < 2.5 * T && game.state === 'play';
    if (y.state === 'eat') { y.t -= dt; if (y.t <= 0) { y.state = 'sleep'; y.t = 30; game.slept++; } continue; }
    if (y.state === 'sleep') { y.t -= dt; if (y.t < 2) y.state = 'yawn'; continue; }
    if (y.state === 'yawn') { y.t -= dt; if (y.t <= 0) { y.state = 'walk'; if (sleeperHit(P.x - P.w / 2, P.x + P.w / 2, P.y - 1, P.y + 1)) P.vy = -150; } continue; }
    if (y.state === 'dizzy') {
      y.t -= dt;
      const ahead = tileAt(y.x + y.dir * 9, y.y - 8);
      if (solidCh(ahead)) y.dir = -y.dir;
      y.x += y.dir * (22 + 14 * Math.sin(y.bob * 7)) * dt;
      if (y.t <= 0) { y.state = 'walk'; y.x0 = Math.min(y.x0, y.x); y.x1 = Math.max(y.x1, y.x); }
      continue;
    }
    if (y.state === 'run') { // off with your cheese, back to his post
      const goal = y.dir > 0 ? y.x1 : y.x0; y.x += Math.sign(goal - y.x) * 90 * dt;
      if (Math.abs(goal - y.x) < 3) y.state = 'walk';
      continue;
    }
    // a cheese on the ground at his feet: he can't help himself
    for (const c of things.cheese) if (c.dropped && !c.got && Math.abs(c.x - y.x) < 8 && Math.abs(c.y - (y.y - 5)) < 10) { c.got = true; y.state = 'eat'; y.t = 0.7; y.say = 'Ooh, cheese!'; y.sayT = 1; break; }
    if (y.state !== 'walk' && y.state !== 'march') continue;
    y.state = near ? 'march' : 'walk';
    if (y.state === 'march') { y.dir = Math.sign(P.x - y.x) || y.dir; y.x += y.dir * 50 * dt; if (!y.said && game.state === 'play') { y.said = 1; y.say = ['Halt!', 'Cheese! Give!', 'Stop, latke!'][yavanim.indexOf(y) % 3]; y.sayT = 1.2; } }
    else { y.x += y.dir * 28 * dt; if (y.x <= y.x0) y.dir = 1; if (y.x >= y.x1) y.dir = -1; }
    y.x = Math.max(y.x0, Math.min(y.x1, y.x));
    // he gets you: your cheese, or a knock
    if (P.hurt <= 0 && overlaps(y.x - 7, y.x + 7, y.y - 22, y.y)) {
      P.hurt = 1.1; P.vx = Math.sign(P.x - y.x || -1) * 190; P.vy = -170; P.ground = false; bandHit();
      if (game.cheese > 0) { game.cheese--; y.say = 'Mine! Ha!'; y.sayT = 1.2; y.state = 'run'; y.dir = Math.sign(y.x - P.x) || 1; }
      else { y.say = 'No cheese?!'; y.sayT = 1.2; for (let i = 0; i < Math.min(2, game.drops); i++) game.drops--; }
    }
  }
}

function feedBoss(kind) {
  if (kind === BOSS.want) {
    BOSS.fed++; bandHit();
    bossTalk(kind === 'c' ? ['Mmm, cheese!', 'Salty! I need a drink...', 'More!'][BOSS.fed % 3] : ['Ahh, wine!', 'Mmm... now a nibble...', 'Lovely...'][BOSS.fed % 3]);
    BOSS.want = kind === 'c' ? 'w' : 'c';
    BOSS.nod = 1;
    if (BOSS.fed >= BOSS.need) { BOSS.state = 'yawn'; BOSS.t = 1.6; bossTalk('*YAWN*... just a little nap...', 2.4); }
  } else { BOSS.swat = 0.4; bossTalk(kind === 'c' ? 'Feh! Not cheese now!' : 'Feh! Not wine now!'); }
}
let olives = [];
function updateBoss(dt, h) {
  bossSay.t -= dt; BOSS.swat = Math.max(0, BOSS.swat - dt); BOSS.nod = Math.max(0, BOSS.nod - dt);
  if (BOSS.state === 'yawn') { BOSS.t -= dt; if (BOSS.t <= 0) { BOSS.state = 'asleep'; bandHit(); } }
  const inTent = P.x > (TENT + 2) * T;
  if (BOSS.state === 'awake' && inTent && game.state === 'play') {
    if (!BOSS.met) { BOSS.met = 1; bossTalk('A latke! Bring me cheese... and wine!', 2.6); say('Feed him! Cheese, then wine!', 2.4); }
    // he flicks an olive at you every three beats
    const b2 = Math.floor((h.bar * h.bpb + h.beat) / 3);
    if (b2 !== BOSS.lastB2) { BOSS.lastB2 = b2; if (BOSS.met && game.t > 3) olives.push({ x: BOSS.x - 18, y: BOSS.y - 30, vx: -(90 + Math.random() * 60), vy: -200 - Math.random() * 80 }); }
  }
  for (const o of olives) {
    o.vy += 700 * dt; o.x += o.vx * dt; o.y += o.vy * dt;
    if (solidCh(tileAt(o.x, o.y + 2)) && o.vy > 0) { o.vy = -o.vy * 0.45; o.vx *= 0.7; o.b = (o.b || 0) + 1; o.y = Math.floor((o.y + 2) / T) * T - 2; }
    if (P.hurt <= 0 && Math.abs(o.x - P.x) < 8 && Math.abs(o.y - (P.y - 5)) < 8 && game.state === 'play') {
      P.hurt = 0.9; P.vx = -150; P.vy = -140; P.ground = false; o.dead = true; bandHit();
      if (game.drops > 0) game.drops--;
    }
    if (o.b > 3 || o.x < (TENT - 2) * T) o.dead = true;
  }
  olives = olives.filter(o => !o.dead);
  // asleep: jump on his head
  if (BOSS.state === 'asleep' && game.state === 'play' && P.ground && Math.abs(P.x - BOSS.x) < 22 && Math.abs(P.y - (BOSS.y - 32)) < 2) {
    game.state = 'won'; winT = 0; P.vy = -260; bandHit(); if (band) band.end(); bossTalk('OOF... zzzzzz...', 4); say('Laila tov, Eliporni!', 3);
    for (let i = 0; i < 30; i++) parts.push({ x: BOSS.x + (Math.random() - .5) * 60, y: BOSS.y - 50, vx: (Math.random() - .5) * 120, vy: -60 - Math.random() * 120, t: 1.2, c: i % 2 ? '#ffd84a' : '#fff3c0' });
  }
}
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
const STARS = Array.from({ length: 90 }, (_, i) => [(i * 137) % (COLS * T), (i * 53) % (7 * T), i % 3]);
function drawCheese(x, y, s = 1) {
  g.fillStyle = '#f2c230'; g.beginPath(); g.moveTo(x - 6 * s, y + 4 * s); g.lineTo(x + 6 * s, y + 4 * s); g.lineTo(x + 6 * s, y - 2 * s); g.closePath(); g.fill();
  g.fillStyle = '#ffe070'; g.fillRect(x - 6 * s, y + 3 * s, 12 * s, 1 * s);
  g.fillStyle = '#c99a10'; g.fillRect(x + 2 * s, y + 1 * s, 2 * s, 2 * s); g.fillRect(x - 1 * s, y + 2 * s, 1 * s, 1 * s);
}
function drawWine(x, y, s = 1, rot = 0) {
  g.save(); g.translate(x, y); g.rotate(rot); g.scale(s, s);
  g.fillStyle = '#5a1030'; g.beginPath(); g.ellipse(0, 2, 4, 5, 0, 0, Math.PI * 2); g.fill();
  g.fillRect(-1.5, -7, 3, 5); g.fillStyle = '#c0305a'; g.fillRect(-3, 1, 6, 2); g.fillStyle = '#d9b070'; g.fillRect(-1.5, -8, 3, 1.5);
  g.restore();
}
function drawYavan(y, t) {
  const x = Math.round(y.x), b = Math.round(y.y);
  if (y.state === 'gone') return;
  if (asleep(y)) {
    // sat down, slumped, snoring: a step
    const br = Math.sin(t * 2.4 + y.bob) * 1;
    g.fillStyle = '#e8e4d8'; g.fillRect(x - 8, b - 14, 16, 14);                       // tunic
    g.fillStyle = '#3a6ab0'; g.fillRect(x - 8, b - 4, 16, 2);
    g.fillStyle = '#e0b088'; g.fillRect(x - 5, b - 19 + br, 10, 6);                     // face, nodding
    g.fillStyle = '#c89a30'; g.fillRect(x - 6, b - 21 + br, 12, 4);                     // helmet over his eyes
    g.fillStyle = '#c8303a'; g.fillRect(x - 6 - 2, b - 22 + br, 9, 2);                 // the plume, drooping
    g.fillStyle = '#1a1020'; g.fillRect(x - 2, b - 15 + br, 4, 2);                      // mouth open, snoring
    const z = (t * 0.8 + y.bob) % 1;
    g.font = '8px "Press Start 2P"'; g.fillStyle = y.state === 'yawn' ? '#ffcf55' : '#e8e8ff';
    g.fillText(y.state === 'yawn' ? '!?' : 'Z', x + 6 + z * 6, b - 20 - z * 14);
    if (y.state !== 'yawn') { g.font = '16px "Press Start 2P"'; g.globalAlpha = 1 - z; g.fillText('z', x + 10 + z * 10, b - 30 - z * 18); g.globalAlpha = 1; }
    return;
  }
  const dizzy = y.state === 'dizzy', step = Math.sin(y.bob * (y.state === 'march' ? 14 : 9)) * 1.5;
  const lean = dizzy ? Math.sin(y.bob * 6) * 3 : 0, face = dizzy ? y.dir : (y.state === 'march' ? y.dir : y.dir);
  g.fillStyle = '#7a5030'; g.fillRect(x - 4 + step, b - 4, 3, 4); g.fillRect(x + 1 - step, b - 4, 3, 4);   // legs
  g.fillStyle = '#e8e4d8'; g.fillRect(x - 6 + lean / 2, b - 14, 12, 10);                                     // tunic
  g.fillStyle = '#3a6ab0'; g.fillRect(x - 6 + lean / 2, b - 6, 12, 2);
  g.fillStyle = '#e0b088'; g.fillRect(x - 4 + lean, b - 21, 9, 7);                                           // face
  g.fillStyle = '#c89a30'; g.fillRect(x - 5 + lean, b - 24, 11, 4); g.fillRect(x - 5 + lean - face * 0, b - 20, 2, 4);   // helmet
  g.fillStyle = '#c8303a'; g.fillRect(x - 3 + lean - face * 2, b - 28, 7, 4);                                // the plume
  g.fillStyle = '#1a1020';
  if (y.state === 'eat') { g.fillRect(x - 1 + lean + face, b - 17, 5, 4); drawCheese(x + face * 5, b - 15, 0.5); }
  else { g.fillRect(x + lean + face * 2, b - 19, 1, 2); g.fillRect(x + 2 + lean + face * 2, b - 19, 1, 2); g.fillRect(x + lean + face, b - 16, 3, 1); }
  // his round shield
  g.fillStyle = '#b07a30'; g.beginPath(); g.arc(x - face * 7 + lean / 2, b - 10, 5, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#e0b050'; g.fillRect(x - face * 7 + lean / 2 - 1, b - 11, 2, 2);
  if (dizzy) { for (let i = 0; i < 3; i++) { const a = t * 5 + i * 2.1; g.fillStyle = '#ffd84a'; g.fillRect(x + Math.cos(a) * 7 + lean, b - 30 + Math.sin(a) * 2, 2, 2); } }
  if (y.state === 'run') drawCheese(x + y.dir * 6, b - 12, 0.6);
}
function drawGoat(x, y, t, face) {
  const s = Math.sin(t * 9) * (E.found ? 1 : 0);
  g.save(); g.translate(Math.round(x), Math.round(y)); if (face < 0) g.scale(-1, 1);
  g.fillStyle = '#5a4a40'; g.fillRect(-6, -4, 2, 4 + s * 0); g.fillRect(-2, -4, 2, 4); g.fillRect(3, -4, 2, 4); g.fillRect(6, -4, 2, 4);
  g.fillStyle = '#f0ece4'; g.fillRect(-7, -11, 16, 8);
  g.fillStyle = '#f0ece4'; g.fillRect(7, -15, 6, 6);                // head
  g.fillStyle = '#d8d0c4'; g.fillRect(8, -9, 2, 3);                 // beard
  g.fillStyle = '#8a7a60'; g.fillRect(8, -18, 1, 3); g.fillRect(11, -18, 1, 3);   // horns
  g.fillStyle = '#1a1020'; g.fillRect(11, -13, 1, 1);
  g.fillStyle = '#f0b0b8'; g.fillRect(-4, -4, 3, 2);                // udder
  g.fillStyle = '#d8d0c4'; g.fillRect(-9, -11 + Math.round(s), 2, 2);   // tail wag
  g.restore();
}
function drawBoss(t) {
  const x = BOSS.x, y = BOSS.y, sl = BOSS.state === 'asleep', nod = BOSS.nod > 0 ? Math.sin(BOSS.nod * 12) * 2 : 0;
  // cushions
  g.fillStyle = '#7a2a8a'; g.fillRect(x - 26, y - 8, 52, 8); g.fillStyle = '#d9b03a'; g.fillRect(x - 26, y - 8, 52, 2);
  // body: a big purple robe
  const slump = sl ? 10 : 0;
  g.fillStyle = '#5a2a7a'; g.beginPath(); g.ellipse(x, y - 20 + slump / 2, 20, 16 - slump / 3, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#d9b03a'; g.fillRect(x - 18, y - 22 + slump / 2, 36, 2);
  // head
  const hx = x - 2, hy = y - 40 + slump + nod;
  g.fillStyle = '#e0b088'; g.beginPath(); g.ellipse(hx, hy, 10, 9, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#3a2a20'; g.beginPath(); g.ellipse(hx - 1, hy + 7, 9, 6, 0, 0, Math.PI); g.fill();    // beard
  g.fillStyle = '#4a9a3a'; for (let i = -3; i <= 3; i++) g.fillRect(hx + i * 3 - 1, hy - 10 + Math.abs(i) * 0.6, 3, 3);   // a laurel
  g.fillStyle = '#1a1020';
  if (sl) { g.fillRect(hx - 6, hy - 1, 4, 1); g.fillRect(hx + 1, hy - 1, 4, 1); g.fillRect(hx - 3, hy + 3, 5, 3);
    const z = (t * 0.7) % 1; g.font = '16px "Press Start 2P"'; g.fillStyle = '#e8e8ff'; g.globalAlpha = 1 - z; g.fillText('Z', hx + 12 + z * 14, hy - 12 - z * 22); g.globalAlpha = 1;
    g.fillStyle = '#e04a5a'; g.beginPath(); g.moveTo(hx - 8, hy - 7); g.lineTo(hx + 9, hy - 7); g.lineTo(hx + 14, hy - 20); g.fill(); g.fillStyle = '#fff'; g.fillRect(hx + 13, hy - 22, 3, 3); }   // a nightcap
  else { const blink = (t % 3) < 0.12; g.fillRect(hx - 6, hy - 2, 3, blink ? 1 : 3); g.fillRect(hx + 1, hy - 2, 3, blink ? 1 : 3);
    g.fillRect(hx - 3, hy + 3, 5, BOSS.state === 'yawn' ? 5 : 1); }
  // arm: swats, or holds out a hand
  g.fillStyle = '#5a2a7a'; g.fillRect(x - 24 - (BOSS.swat > 0 ? 6 : 0), y - 26 + (sl ? 8 : 0), 10, 5);
  // what he wants
  if (BOSS.state === 'awake' && BOSS.met) {
    const bx = hx - 30, by = hy - 26;
    g.fillStyle = '#fff6ec'; g.beginPath(); g.ellipse(bx, by, 11, 9, 0, 0, Math.PI * 2); g.fill(); g.fillRect(bx + 8, by + 6, 3, 3); g.fillRect(bx + 12, by + 10, 2, 2);
    if (BOSS.want === 'c') drawCheese(bx, by - 1, 0.9); else drawWine(bx, by, 0.9);
  }
  // the sleep meter: a row of little moons
  for (let i = 0; i < BOSS.need; i++) { g.fillStyle = i < BOSS.fed ? '#ffe9a0' : 'rgba(255,255,255,.18)'; g.beginPath(); g.arc(x - 15 + i * 6, y + 6, 2, 0, Math.PI * 2); g.fill(); }
}
function draw() {
  const t = game.t, cx = Math.round(cam);
  g.fillStyle = '#121636'; g.fillRect(0, 0, W, H);
  g.save(); g.translate(-cx, 0);
  for (const [x, y, k] of STARS) { if (x < cx - 4 || x > cx + W + 4) continue; g.fillStyle = (Math.sin(t * 2 + x) > 0.6 && k) ? '#ffffff' : '#9aa0d0'; g.fillRect(x, y, 1, 1); }
  // the moon and the far hills (half speed)
  g.fillStyle = '#f0ecd0'; g.beginPath(); g.arc(cx * 0.9 + 300, 34, 12, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#1c2246'; for (let i = -1; i < 12; i++) { const hx = Math.floor(cx * 0.5 / 120) * 120 + i * 120 + cx * 0.5; g.beginPath(); g.ellipse(hx, 12 * T, 90, 70 + (i % 3) * 14, 0, Math.PI, 0); g.fill(); }
  // camp tents in the distance, then the big tents under their tops, then Eliporni's
  g.fillStyle = '#2a2a50'; for (let x = 60; x < COLS; x += 13) { const px = x * T * 0.75 + cx * 0.25; g.beginPath(); g.moveTo(px - 30, 12 * T); g.lineTo(px, 12 * T - 44); g.lineTo(px + 30, 12 * T); g.fill(); }
  for (const [a, b, r] of things.tents) {
    g.fillStyle = '#8a6a4a'; g.beginPath(); g.moveTo(a * T - 4, 12 * T); g.lineTo(a * T + 6, r * T + 4); g.lineTo((b + 1) * T - 6, r * T + 4); g.lineTo((b + 1) * T + 4, 12 * T); g.fill();
    g.fillStyle = '#6a4a34'; for (let x = a * T + 10; x < (b + 1) * T - 8; x += 18) g.fillRect(x, r * T + 4, 3, 12 * T - r * T - 4);
  }
  { const x0 = (TENT) * T, x1 = COLS * T;
    g.fillStyle = '#3a2048'; g.beginPath(); g.moveTo(x0, 12 * T); g.lineTo(x0 + 40, 1 * T); g.lineTo(x1 - 40, 1 * T); g.lineTo(x1, 12 * T); g.fill();
    g.fillStyle = '#4a2a5a'; for (let x = x0 + 30; x < x1; x += 22) g.fillRect(x, 1 * T + 6, 8, 11 * T - 6);
    g.fillStyle = '#d9b03a'; g.fillRect(x0 + 40, 1 * T, x1 - x0 - 80, 3); }
  // tiles
  const x0 = Math.max(0, Math.floor(cx / T)), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T;
    if (ch === ' ') continue;
    if (ch === '#') {
      g.fillStyle = x >= 196 && y === 11 ? '#7a2a8a' : '#8a6a42'; g.fillRect(px, py, T, T);
      if (y > 0 && map[y - 1][x] !== '#') { g.fillStyle = x >= 196 && y === 11 ? '#d9b03a' : '#5a8a3a'; g.fillRect(px, py, T, 3); }
      else { g.fillStyle = 'rgba(0,0,0,.15)'; g.fillRect(px + (x * 7 % 11), py + (y * 5 % 9) + 3, 3, 2); }
    } else if (ch === 's') {
      g.fillStyle = '#7a7a8a'; g.fillRect(px, py, T, T); g.fillStyle = '#9a9aaa'; g.fillRect(px + 1, py, T - 2, 3);
    } else if (ch === 'h' || ch === 'f') {
      g.fillStyle = '#d9b050'; g.fillRect(px, py, T, T); g.fillStyle = '#b08a30'; for (let i = 1; i < T; i += 3) g.fillRect(px + i, py, 1, T);
      g.fillStyle = '#8a6a20'; g.fillRect(px, py + 5, T, 1); g.fillRect(px, py + 11, T, 1);
      if (ch === 'h' && y < ROWS - 1 && map[y + 1][x] === ' ') { g.fillStyle = '#5a3a1a'; g.fillRect(px, py + T - 3, T, 3); g.fillStyle = '#3a2410'; g.beginPath(); g.arc(px + 8, py + T + 9, 6, 0, Math.PI * 2); g.fill(); g.fillStyle = '#8a6a42'; g.fillRect(px + 7, py + T + 4, 2, 10); g.fillRect(px + 3, py + T + 8, 10, 2); }
    } else if (ch === 'p') {
      g.fillStyle = '#7a5030'; for (let i = 0; i < 4; i++) { g.fillRect(px + i * 4, py + (y > 0 && map[y - 1][x] !== 'p' ? 3 : 0), 3, T); }
      if (y > 0 && map[y - 1][x] !== 'p') { g.fillStyle = '#a07040'; for (let i = 0; i < 4; i++) g.fillRect(px + i * 4 + 1, py, 1, 3); }
    } else if (ch === '=') {
      g.fillStyle = (x % 2) ? '#e8dcc0' : '#c8443a'; g.fillRect(px, py, T, 5); g.fillStyle = 'rgba(0,0,0,.2)'; g.fillRect(px, py + 5, T, 1);
    } else if (ch === '~') {
      g.fillStyle = '#2a4a8a'; g.fillRect(px, py + 3, T, T - 3);
      g.fillStyle = '#5a8ad0'; for (let i = 0; i < T; i += 5) g.fillRect(px + i, py + 3 + Math.round(Math.sin(t * 3 + x + i) * 1.5), 3, 1);
    }
  }
  // the hay cave's gelt
  const G = things.gelt; if (!G.got) { g.fillStyle = '#ffd700'; g.beginPath(); g.ellipse(G.x, G.y - 8 + Math.sin(t * 4) * 1.5, 6, 6, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#b8860b'; g.fillRect(G.x - 1, G.y - 11, 2, 6); }
  // lamps (checkpoints)
  for (const l of things.lamps) {
    const on = check.x === l.x, fl = Math.max(0, 1 - (t - (l.flare ?? -9)) * 2);
    g.fillStyle = '#5a4a3a'; g.fillRect(l.x - 1, l.y - 18, 2, 18);
    g.fillStyle = '#c99a50'; g.beginPath(); g.ellipse(l.x, l.y - 19, 6, 3, 0, 0, Math.PI * 2); g.fill();
    if (on) { g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(l.x + 5, l.y - 23 - fl * 3, 2, 4 + fl * 3, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#fff3c0'; g.fillRect(l.x + 4, l.y - 23, 2, 2); }
  }
  for (const d of things.drops) if (!d.got) {
    const yy = d.y + Math.sin(t * 3 + d.x) * 1.5, x = d.x;
    g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill();
  }
  for (const c of things.cheese) if (!c.got) drawCheese(c.x, c.y + Math.sin(t * 3 + c.x) * (c.dropped ? 0 : 1));
  for (const w of things.wine) if (!w.got) drawWine(w.x, w.y + Math.sin(t * 3 + w.x) * 1);
  drawBoss(t);
  for (const y of yavanim) drawYavan(y, t);
  drawGoat(E.x, E.y, t, E.face);
  if (!E.found) { g.fillStyle = '#e8e8ff'; g.font = '8px "Press Start 2P"'; g.fillText('?', E.x - 3, E.y - 22 - Math.abs(Math.sin(t * 3)) * 3); }
  for (const s of shots) s.kind === 'c' ? drawCheese(s.x, s.y) : drawWine(s.x, s.y, 1, s.spin);
  for (const o of olives) { g.fillStyle = '#3a5a2a'; g.beginPath(); g.ellipse(o.x, o.y, 3, 2.5, 0, 0, Math.PI * 2); g.fill(); }
  // latke
  if (game.state !== 'title' && !(P.hurt > 0 && Math.floor(t * 20) % 2)) {
    const lx = Math.round(P.x - 8), ly = Math.round(P.y - 11);
    g.fillStyle = '#6e3f0f';
    const ph = Math.sin(P.walk);
    if (P.ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save();
    if (P.face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    const squash = P.ground ? 0 : (P.vy < 0 ? -1 : 1);
    g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1 - squash, 16, 11 + squash);
    g.restore();
  }
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  g.restore();
  if (flash > 0) { g.fillStyle = `rgba(80,140,220,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  for (const y of yavanim) if (y.sayT > 0 && y.say) bubble(y.say, y.x - cx, y.y - (asleep(y) ? 26 : 32));
  if (bossSay.t > 0) bubble(bossSay.text, BOSS.x - cx - 10, BOSS.y - 84);   // above his thought bubble
  if (E.sayT > 0 && E.say) bubble(E.say, E.x - cx, E.y - 22);
  // HUD
  g.font = '8px "Press Start 2P"';
  if (game.state === 'play' || game.state === 'won') {
    drawCheese(14, 12, 1); g.fillStyle = '#fff3c0'; g.fillText('' + game.cheese, 24, 17);
    drawWine(46, 11, 1); g.fillText('' + game.wine, 54, 17);
    g.fillStyle = '#f2cf6e'; const s = '•' + game.drops + (game.deaths ? '  ✕' + game.deaths : ''); g.fillText(s, W - 8 - g.measureText(s).width, 16);
  }
  if (game.state === 'title') card(['WINE AND CHEESE', '', 'The Yavanim want your cheese.', 'Give it to them. Hard.', '', '← → run   ↑ jump', 'Space: cheese   X: wine', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1.2) card(['LAILA TOV, ELIPORNI!', '', 'Fed, watered, flattened.', '', 'oil drops ' + game.drops + '   splashes ' + game.deaths, 'Yavanim put to sleep ' + game.slept, game.gelt ? 'and the GOLDEN GELT!' : 'the gelt hides in the hay...', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 3 ? 'tap to play again' : '']);
}
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(22, y - 14));
  g.fillStyle = '#fff6ec'; g.fillRect(bx, by, w, 14); g.fillRect(Math.round(Math.max(bx + 2, Math.min(bx + w - 6, x))) - 2, by + 14, 4, 3);
  g.fillStyle = '#3a1a10'; g.fillText(text, bx + 5, by + 11);
}
function card(lines) {
  g.fillStyle = 'rgba(14,10,30,.86)'; g.fillRect(36, 22, W - 72, H - 44);
  g.strokeStyle = '#ffd84a'; g.strokeRect(36.5, 22.5, W - 73, H - 45);
  g.font = '8px "Press Start 2P"';
  lines.forEach((l, i) => { g.fillStyle = i === 0 ? '#ffd84a' : '#f6eee8'; const w = g.measureText(l).width; g.fillText(l, Math.round((W - w) / 2), 42 + i * 15); });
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
window.TEST = { update, draw, keys, die, heard, game, P, E, BOSS, yavanim, things, map, get shots() { return shots; }, get check() { return check; }, get cam() { return cam; }, get band() { return band; }, set band(b) { band = b; }, loadBand: async rate => { band = new host.Band(rate, 3, false); }, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
