// The battle: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('elephant', {
  css: `
#tl { left: 0; width: 20%; } #tr { left: 20%; width: 20%; } #tw { left: 42%; width: 19%; } #tc { left: 61%; width: 19%; } #tj { right: 0; width: 20%; }
#tc::after { content: 'TRUNK'; } #tw::after { content: 'EARS'; } #tj::after { content: 'JUMP'; }
#pad { grid-template-columns: 1fr 1fr 1fr 1fr 1.2fr; }
#pad button { font-size: min(13px, 2.6vw); }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tw"></div><div id="tc"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="d">EARS</button><button type="button" data-k="c">TRUNK</button><button type="button" data-k="j">JUMP</button></div>`,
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
  const b = fakeT * 124 / 60; return { bar: Math.floor(b / 4), beat: b % 4, bpb: 4, finale: false, bpm: 124 };
}
const bandHit = () => { const b = curBand(); if (b) b.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', KeyZ: 'j', ArrowDown: 'd', KeyS: 'd', Space: 'c', Enter: 'c', NumpadEnter: 'c', KeyC: 'c', KeyX: 'c' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die('restart');
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'Enter') onAny();
});
host.on(window, 'keyup', e => { if (KEYMAP[e.code]) keys[KEYMAP[e.code]] = false; });
const touchKeys = { tl: 'l', tr: 'r', tw: 'd', tc: 'c', tj: 'j' };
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
// The battle (Veesh, 2026-12-06): the last level. The latke rides Pilpel the elephant (the buddy,
// found at the start) as a Maccabee, a whole crowd of Maccabees running behind. Pilpel can't jump
// (that's the joke) but he tramples: Yavanim come in squads and go flying like bowling pins. A
// phalanx of shields needs a CHARGE (keep walking and he speeds up) or his trunk (Space: a trumpet
// blast that panics them, a water spray for the fire pots, a toss for one Yavan in reach). Squads
// come from behind too: "BEHIND YOU!" and Pilpel's slow comic U-turn. Arrows rain on the beat:
// ears up (Down). Then their war elephant, a shoving match on the beat, and "Hooray, the battle's won!"
//   camp (teach: mount, trample, phalanx, fire pots) -> FORK 1: charge-leap the gap onto the rampart
//   (archers, volleys on ONE) or fall in the ditch (fire, a squad from behind) -> the fort: FORK 2:
//   charge the gate, or hop off at the drain, crawl under, open the gate from inside -> the courtyard
//   (all of it at once) -> the war elephant.
const COLS = 240, ROWS = 14, GY = 9;       // ground: row 9 (y 144)
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const things = { drops: [], banners: [], pots: [], gold: null, posts: [] };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const banner = x => things.banners.push({ x: x * T + 8 });
const pot = (x, row) => things.pots.push({ x: x * T + 8, y: row * T, lit: true, steam: 0 });

// the Yavanim: in squads (walk at you), a phalanx (a shield wall that stands), archers (volleys)
const yav = [], groups = [];
function squad(cols, row, opt = {}) {
  const gi = groups.length, gr = { ids: [], kind: opt.kind || 'walk', behind: !!opt.behind, trigger: opt.trigger ?? null, needs: opt.needs || null, home: [], beaten: false, flown: 0, firstFly: -1, said: false, row };
  for (const c of cols) { const y = { x: c * T + 8, y: row * T, vx: 0, vy: 0, rot: 0, vr: 0, st: 'idle', g: gi, kind: gr.kind, t: 0, face: -1 }; gr.ids.push(yav.length); gr.home.push(c * T + 8); yav.push(y); }
  groups.push(gr); return gr;
}

// --- the camp: Pilpel, the crowd, the first squads (teach)
box(0, 72, GY, ROWS - 1, '#'); box(0, 0, 0, GY - 1, '#');
banner(3);
const PILPEL_HOME = 12 * T + 8;
for (let x = 15; x <= 27; x += 2) drop(x, 6);
squad([30, 31, 32], GY);                                   // three: trample them
squad([42, 43, 44, 45], GY);                               // four: STRIKE
for (const x of [35, 38, 47, 50]) drop(x, 6);
squad([55, 55.6, 56.2, 56.8], GY, { kind: 'shield' });     // a phalanx: trumpet it, or charge
banner(58);
squad([47, 47.7, 48.4], GY, { behind: true, trigger: 59 });   // the first squad from behind: turn round!
pot(62, GY); pot(65, GY);                                  // fire pots: spray them
for (const x of [60, 63.5, 67]) drop(x, 6);
banner(68);
// --- FORK 1: the gap. Charge and Pilpel leaps it onto the rampart; walk and he falls in the ditch.
const GAP0 = 73, DECK0 = 78, DECK1 = 94;
box(GAP0, 97, GY, 12, ' '); box(GAP0, 97, 13, 13, '#');
box(DECK0, DECK1, GY, GY, '=');
for (let x = DECK0 + 1; x <= DECK1; x += 4) things.posts.push(x);
for (const x of [74, 75.5, 77]) drop(x, 5);                 // only the leap gets these
for (let x = 80; x <= 90; x += 2) drop(x, 6);
const DECK_ARCHERS = groups.length; squad([92, 93], GY, { kind: 'archer' });   // the archers: volleys on ONE
pot(82, 13); pot(90, 13);
squad([74, 74.7, 75.4], 13, { behind: true, trigger: 85 }); // BEHIND YOU! (in the ditch)
for (const x of [79, 86, 94]) drop(x, 10);
box(98, 100, 13, 13, '#'); set(98, 12, '#'); box(99, 99, 11, 12, '#'); box(100, 100, 10, 12, '#');   // steps up out of the ditch
box(101, 215, GY, ROWS - 1, '#');
banner(103);
// --- FORK 2: the fort. Charge the gate (a run-up), or hop off at the drain (Down) and go under.
const GATE = 124, GRATE = 110;
squad([116, 117, 118], GY);
box(GATE, GATE + 1, 2, 5, 'w'); box(GATE, GATE + 1, 6, 8, 'g');
box(104, 130, 10, 12, ' '); set(GRATE, GY, 'd'); set(GRATE + 1, GY, 'd');
set(107, 12, '#'); set(115, 12, '#'); box(120, 121, 12, 12, '#');
box(127, 127, 9, 12, ' '); box(128, 128, 9, 10, ' '); box(128, 128, 11, 12, '#'); box(129, 130, 10, 12, '#');   // the way up into the courtyard: a shaft and a step
things.gold = { x: 105 * T + 8, y: 13 * T, got: false };  // the secret: a golden shield, back in the dark
for (const x of [113, 117, 123, 125.5]) drop(x, 12);
const LEVER = { x: 131 * T + 8, pulled: false, t: 0 };
// --- the courtyard: all of it at once
banner(134);
squad([146, 147, 148, 149, 150], GY, { needs: 'inside' });
squad([156, 156.6, 157.2, 157.8, 158.4], GY, { kind: 'shield', needs: 'inside' });
squad([139, 139.7, 140.4], GY, { behind: true, trigger: 153, needs: 'inside' });
pot(162, GY);
for (const x of [137, 141, 144, 152, 160, 165]) drop(x, 6);
box(167, 168, 2, 5, 'w');                                  // the far gatehouse: out to the field
// --- the field: their war elephant
banner(172);
for (const x of [175, 178, 181, 184, 187]) drop(x, 6);
// the field: archers again (for everyone this time), a big squad, a last phalanx
const FIELD_ARCHERS = groups.length; squad([191, 192, 193], GY, { kind: 'archer' });
squad([199, 200, 201, 202, 203], GY);
squad([209, 209.6, 210.2, 210.8], GY, { kind: 'shield' });
banner(205);
box(239, 239, 0, GY - 1, '#');
const VOLLEYS = [{ x0: DECK0 - 1, x1: DECK1 + 1, g: DECK_ARCHERS }, { x0: 175, x1: 193, g: FIELD_ARCHERS }];
const WE = { x: 214 * T, y: GY * T, st: 'hidden', meter: 0, t: 0, face: -1, shove: 0, lastBeat: -1, used: -1, stomp: 0, rot: 0, said: 0 };

const solidE = ch => ch === '#' || ch === 'w' || ch === 'g' || ch === 'd' || ch === '=';
const solidL = ch => ch === '#' || ch === 'w' || ch === 'g' || ch === '=';
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0 || y >= ROWS) return y >= ROWS ? '#' : ' '; return map[y][x]; }
function hits(x, y, w, h, solid) {
  for (let ty = Math.floor((y - h) / T); ty <= Math.floor((y - 0.01) / T); ty++)
    for (let tx = Math.floor((x - w / 2) / T); tx <= Math.floor((x + w / 2 - 0.01) / T); tx++)
      if (solid(tileAt(tx * T + 1, ty * T + 1))) return true;
  return false;
}
function floorBelow(x, y) { for (let ty = Math.max(0, Math.floor((y - 4) / T)); ty < ROWS; ty++) if (solidE(map[ty][Math.floor(x / T)] || ' ')) return ty * T; return ROWS * T; }

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, drops: 0, timer: 0, gold: false, scattered: 0, strikes: 0, beaten: 0, inside: false, route: '', shout: false };
const EW = 40, EH = 30, WALK = 72, CHARGE = 128, EARS = 40;
// Pilpel
const E = { x: PILPEL_HOME, y: GY * T, vx: 0, vy: 0, face: 1, turn: 0, turnTo: 1, run: 0, ground: true, wasGround: true, ears: false, found: false, trunk: 0, cool: 0, stagger: 0, hop: 0, fallFrom: GY * T, auto: null, waiting: false };
// the latke: riding, or on foot
const P = { x: 6 * T + 8, y: GY * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, cHeld: false, dHeld: false, uHeld: false, riding: false, mountCool: 0 };
// the crowd of Maccabees behind
const crowd = Array.from({ length: 7 }, (_, i) => ({ x: (1.6 + i * 0.75) * T, y: GY * T, vy: 0, hop: 0, t: Math.random() * 6, kind: i % 3 }));
let check = { x: 3 * T + 8 }, cam = 0, camY = 0, flash = 0, shake = 0, parts = [], winT = 0, heat = 0, pins = [], said = {}, big = { text: '', t: 9 };
let saying = { text: '', t: 0, who: 0 }, volley = { st: 'none', aim: 0, t: 0, n: 0, lastPos: -1 }, arrows = [];
const shields = [];   // dropped shields lying about

function say(text, secs = 2.2, who = 0) { saying = { text, t: secs, who }; }
function once(key, text, secs, who) { if (said[key]) return; said[key] = 1; say(text, secs, who); }
function onAny() {
  if (game.state === 'title') { game.state = 'play'; startAudio().catch(showErr); }
  else if (game.state === 'won' && winT > 3) host.done();
}
function burst(x, y, n, cols, sp = 120, up = 120, life = 0.7) { for (let i = 0; i < n; i++) parts.push({ x, y, vx: (Math.random() - .5) * sp, vy: -Math.random() * up, t: life, c: cols[i % cols.length] }); }

function die(why = 'restart') {
  if (game.state !== 'play') return;
  game.deaths++; game.why = why + ' at ' + (E.x / T).toFixed(1) + ',' + (E.y / T).toFixed(1);
  burst(rider().x, rider().y, 18, ['#e8d8a8', '#d9a441']);
  const onFoot = !P.riding && E.found;
  if (onFoot) { P.x = E.x; P.y = E.y; P.vx = P.vy = 0; }
  else { E.x = check.x; E.y = floorBelow(check.x, 6 * T); E.vx = E.vy = 0; E.face = 1; E.turn = 0; E.run = 0; E.ears = false; E.stagger = 0; }
  // the squads from behind wait for you again; whatever's still standing goes back home
  for (const gr of groups) if (!gr.beaten) gr.ids.forEach((id, k) => { const y = yav[id]; if (y.st === 'walk' || y.st === 'idle') { y.st = 'idle'; y.x = gr.home[k]; y.y = gr.row * T; } if (gr.behind) gr.armed = false; });
  volley.st = 'none'; arrows = [];
  flash = 0.3;
  if (why === 'arrows') say(['Ears up for the arrows! (↓)', 'Ouch! EARS UP, Pilpel!'][game.deaths % 2], 2);
  else if (why === 'poked') say(['From BEHIND! Turn round!', 'Turn and face them!'][game.deaths % 2], 2);
}
const rider = () => P.riding ? { x: E.x, y: E.y - EH - 4 } : { x: P.x, y: P.y - 6 };

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  updateParts(dt); updateCrowd(dt);
  saying.t -= dt; big.t += dt; shake = Math.max(0, shake - dt); flash = Math.max(0, flash - dt);
  if (game.state === 'won' || game.state === 'ending') { winT += dt; updateEnding(dt, h); updateYav(dt); follow(dt); return; }
  game.timer += dt;
  if (P.riding) ridePilpel(dt); else { onFoot(dt); autoPilpel(dt); }
  stepPilpel(dt);
  if (P.riding) { P.x = E.x; P.y = E.y - EH; }
  updateYav(dt);
  updateVolleys(dt, h);
  updateWar(dt, h);
  // pickups
  const r = rider();
  for (const d of things.drops) if (!d.got && Math.abs(d.x - r.x) < 11 && Math.abs(d.y - r.y) < 13) { d.got = true; game.drops++; pop(d.x, d.y, '#ffd36b'); }
  const G = things.gold;
  if (!G.got && !P.riding && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - P.y) < 14) { G.got = true; game.gold = true; bandHit(); say('A golden shield! Hidden in the drain!', 2.6); burst(G.x, G.y - 8, 16, ['#ffd700', '#fff6c0']); }
  if (P.riding) for (const b of things.banners) if (Math.abs(b.x - E.x) < 20 && E.ground && check.x !== b.x && b.x > check.x) { check = { x: b.x }; b.up = game.t; }
  if (!P.riding && !LEVER.pulled && Math.abs(P.x - LEVER.x) < 12 && Math.abs(P.y - GY * T) < 10) openGate();
  // hints from the crowd
  if (E.found) {
    if (Math.abs(E.x - 52 * T) < 30) once('phalanx', 'Shields! TRUNK them (Space), or CHARGE!', 2.6);
    if (Math.abs(E.x - 59 * T) < 30) once('fire', 'Fire pots! Spray them! (Space)', 2.4);
    if (E.x > 69 * T && E.x < GAP0 * T && E.y <= GY * T + 2) once('gap', 'Keep going, CHARGE! Leap it!', 2.2);
    if (E.x > 104 * T && E.x < 112 * T && P.riding) once('gate', 'CHARGE the gate! Or ↓ at the drain!', 2.6);
  }
  if (game.state === 'play' && rider().y > ROWS * T + 30) die('fell');
  const nh = Math.min(8, game.beaten);
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  follow(dt);
}
function follow(dt) {
  const fx = P.riding || !E.found ? (P.riding ? E.x : P.x) : P.x, face = P.riding ? E.face : P.face;
  const target = fx - W / 2 + face * 40 + (WE.st === 'shove' ? 30 : 0);
  cam += (target - cam) * Math.min(1, dt * 4);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
}

// --- riding
function ridePilpel(dt) {
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  E.cool -= dt; E.trunk = Math.max(0, E.trunk - dt); E.stagger -= dt;
  if (WE.st === 'shove') { E.ears = false; return; }
  // the U-turn: slow, and a bit of a production
  if (E.turn > 0) { E.turn -= dt; E.vx -= Math.sign(E.vx) * Math.min(Math.abs(E.vx), 600 * dt); if (E.turn <= 0) E.face = E.turnTo; }
  else if (ax && ax !== E.face && E.stagger <= 0) { E.turn = 0.55; E.turnTo = ax; E.run = 0; if (!said.turn) { said.turn = 1; say('Ooooh... he\'s turning...', 1.4, 3); } }
  E.ears = !!keys.d && !overGrate();
  if (keys.d && !P.dHeld && overGrate() && E.ground) { hopOff(); P.dHeld = keys.d; return; }
  P.dHeld = keys.d;
  const going = ax === E.face && E.turn <= 0 && E.stagger <= 0;
  if (going && E.ground && !E.ears) E.run += dt; else if (!going) E.run = 0;
  const top = E.ears ? EARS : E.run > 0.9 ? CHARGE : WALK;
  if (going) { const want = top * E.face; E.vx += Math.sign(want - E.vx) * Math.min(Math.abs(want - E.vx), (E.run > 0.9 ? 260 : 320) * dt); }
  else if (E.turn <= 0) E.vx -= Math.sign(E.vx) * Math.min(Math.abs(E.vx), 420 * dt);
  // Up: Pilpel tries his best
  if (keys.j && !P.uHeld && E.ground) { E.vy = -70; E.hop = 0.3; once('hop', 'Elephants don\'t jump!', 1.6, 2); }
  P.uHeld = keys.j;
  if (keys.c && !P.cHeld && E.cool <= 0) trunk();
  P.cHeld = keys.c;
}
function overGrate() { return tileAt(E.x, E.y + 2) === 'd' && E.ground; }
function hopOff() {
  P.riding = false; P.x = E.x + 2; P.y = E.y - EH; P.vx = 0; P.vy = -120; P.mountCool = 1.2; E.vx = 0; E.run = 0; E.ears = false;
  E.waiting = true; game.route += 'd';
  say('In you go, I\'ll wait!', 1.8, 2);
}
function trunk() {
  E.cool = 0.5; E.trunk = 0.45; bandHit();
  const f = E.face, fx = E.x + f * EW / 2;
  let any = false;
  for (const p of things.pots) if (p.lit && (p.x - fx) * f > -6 && (p.x - fx) * f < 100 && Math.abs(p.y - E.y) < 20) { p.lit = false; p.steam = 1.2; any = true; burst(p.x, p.y - 10, 14, ['#dfe8f0', '#ffffff', '#9ab0c8'], 80, 120, 1); }
  for (const gr of groups) if (gr.kind === 'shield' && !gr.beaten && gr.ids.some(id => { const y = yav[id]; return y.st === 'idle' && (y.x - fx) * f > -6 && (y.x - fx) * f < 110 && Math.abs(y.y - E.y) < 20; })) {
    // TOOOOT: the shield wall drops its shields and runs
    for (const id of gr.ids) { const y = yav[id]; y.st = 'flee'; y.vx = f * (110 + Math.random() * 50); y.t = 0; shields.push({ x: y.x, y: y.y, rot: (Math.random() - .5) * 0.6 }); }
    beat(gr, 'trumpet'); any = true; say('TOOOOOT! They dropped their shields!', 1.8, 1);
  }
  // a Yavan in reach: up he goes
  let best = null, bd = 1e9;
  for (const y of yav) if ((y.st === 'walk' || y.st === 'idle') && y.kind !== 'shield') { const dx = (y.x - fx) * f, dy = E.y - y.y; if (dx > -8 && dx < 64 && dy > -20 && dy < 70 && dx < bd) { bd = dx; best = y; } }
  if (best) { fly(best, f, true); any = true; once('toss', 'Over the wall with you!', 1.4, 4); }
  if (!any) burst(fx + f * 6, E.y - EH + 4, 6, ['#ffffff', '#cfe0ff'], 60, 60, 0.5);
}
function fly(y, f, toss = false) {
  y.st = 'fly'; y.t = 0; y.vx = toss ? f * (70 + Math.random() * 40) : f * (110 + Math.random() * 170); y.vy = toss ? -430 : -(160 + Math.random() * 200); y.vr = (Math.random() - .5) * 26;
  game.scattered++;
  const gr = groups[y.g]; gr.flown++; if (gr.firstFly < 0) gr.firstFly = game.t;
  if (gr.ids.every(id => yav[id].st === 'fly' || yav[id].st === 'gone' || yav[id].st === 'flee')) beat(gr, game.t - gr.firstFly < 1.4 && gr.ids.length >= 3 ? 'strike' : 'spare');
}
function beat(gr, how) {
  if (gr.beaten) return;
  gr.beaten = true; game.beaten++;
  if (how === 'strike' || (how !== 'trumpet' && gr.kind === 'shield')) { game.strikes++; big = { text: 'STRIKE!', t: 0 }; shake = 0.25; bandHit(); crowdCheer(); }
  else if (how === 'trumpet') crowdCheer();
}
function crowdCheer() { for (const c of crowd) c.hop = 0.4 + Math.random() * 0.2; if (saying.t < 0.3) say(['Hooray!', 'Go, Pilpel!', 'Again! Again!', 'Ha! Like pins!'][game.beaten % 4], 1.2, 1 + game.beaten % 5); }

// --- Pilpel's body: walls, steps (one tile), falls, the charge leap, the gate
function stepPilpel(dt) {
  E.hop -= dt;
  if (E.trunk > 0 && !P.riding) E.trunk -= dt;
  let nx = E.x + E.vx * dt;
  // a lit fire pot: Pilpel won't walk into it
  for (const p of things.pots) if (p.lit && Math.abs(p.y - E.y) < 12 && (p.x - E.x) * Math.sign(E.vx) > 0 && Math.abs(p.x - nx) < EW / 2 + 7) { E.x = p.x - Math.sign(E.vx) * (EW / 2 + 8); E.face = Math.sign(E.vx) || E.face; bonk(); nx = E.x; once('hot', 'Too hot! SPRAY it! (Space)', 2, 2); }
  if (!hits(nx, E.y, EW, EH, solidE)) E.x = nx;
  else if (E.ground && !hits(nx, E.y - T - 0.5, EW, EH, solidE) && !hits(E.x, E.y - T - 0.5, EW, EH, solidE)) { E.x = nx; E.y = Math.floor((E.y - T) / T) * T; }   // a step up
  else {
    // the gate: smashed at a charge, otherwise a bonk
    const fx = E.x + Math.sign(E.vx) * (EW / 2 + 2);
    const gateHit = [E.y - 4, E.y - 16, E.y - 28].some(yy => tileAt(fx, yy) === 'g');
    if (gateHit && Math.abs(E.vx) >= CHARGE - 15) smashGate();
    else { if (gateHit) { once('locked', 'Locked tight! Back up and CHARGE it!', 2.4, 1); bonk(); } else E.vx = 0; E.run = 0; }
  }
  E.vy = Math.min(E.vy + 900 * dt, 520);
  const ny = E.y + E.vy * dt;
  E.wasGround = E.ground; E.ground = false;
  if (E.vy >= 0) {
    let landed = null;
    for (const ex of [E.x - EW / 2 + 0.01, E.x, E.x + EW / 2 - 0.01]) { const ty = Math.floor(ny / T); if (solidE(tileAt(ex, ny))) landed = ty * T; }
    if (landed !== null && ny >= landed && E.y <= landed + 6) { if (landed - E.fallFrom > 40) { shake = 0.3; burst(E.x, landed, 12, ['#a89070', '#c8b08a'], 140, 60); once('thud', 'THUD!', 1, 2); } E.y = landed; E.vy = 0; E.ground = true; E.fallFrom = E.y; }
    else E.y = ny;
  } else { if (hits(E.x, ny, EW, EH, solidE)) E.vy = 0; else E.y = ny; }
  if (E.ground) E.fallFrom = E.y; else E.fallFrom = Math.min(E.fallFrom, E.y);
  // never stuck in a wall: a fall past an edge can clip a pixel of it
  if (hits(E.x, E.y, EW, EH, solidE)) for (let d = 1; d < 24; d++) { if (!hits(E.x + d, E.y, EW, EH, solidE)) { E.x += d; break; } if (!hits(E.x - d, E.y, EW, EH, solidE)) { E.x -= d; break; } }
  // walking off an edge at a full charge: a leap (the nearest an elephant gets to a jump)
  if (E.wasGround && !E.ground && E.vy >= 0 && Math.abs(E.vx) >= CHARGE - 15) { E.vy = -190; big = { text: 'WHEEE!', t: 0 }; }
}
function bonk() { E.vx = -E.face * 150; E.stagger = 0.35; E.run = 0; shake = 0.15; burst(E.x + E.face * EW / 2, E.y - 20, 6, ['#ffd84a', '#ffffff'], 80, 80, 0.4); }
function smashGate() {
  box(GATE, GATE + 1, 6, 8, ' '); flash = 0.2; shake = 0.4; bandHit();
  for (let i = 0; i < 40; i++) parts.push({ x: GATE * T + 16, y: 6 * T + Math.random() * 48, vx: E.face * (40 + Math.random() * 200), vy: -60 - Math.random() * 180, t: 1, c: ['#7a5a3a', '#5a3a20', '#a07a4a'][i % 3] });
  big = { text: 'CRASH!', t: 0 }; game.inside = true; game.route += 'g'; crowdCheer();
}
function openGate() {
  LEVER.pulled = true; LEVER.t = 0; box(GATE, GATE + 1, 6, 8, ' '); bandHit(); game.inside = true;
  burst(GATE * T + 16, 7 * T, 16, ['#7a5a3a', '#a07a4a']); say('The gate! Pilpel, come on!', 2, 1);
  E.auto = LEVER.x - 26; E.waiting = false;
}
function autoPilpel(dt) {
  E.cool -= dt; E.ears = false;
  if (E.auto != null) { const d = E.auto - E.x; if (Math.abs(d) > 4) { E.face = Math.sign(d); E.vx = Math.sign(d) * Math.min(120, Math.abs(d) * 4); } else { E.vx = 0; E.face = 1; } }
  else E.vx = 0;
}
// --- on foot (the drain)
function onFoot(dt) {
  P.mountCool -= dt;
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = 100, acc = P.ground ? 900 : 620, fr = P.ground ? 1100 : 300;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), fr * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j; P.cHeld = keys.c; P.dHeld = keys.d; P.uHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  const nx = P.x + P.vx * dt;
  if (!hits(nx, P.y, P.w, P.h, solidL)) P.x = nx; else P.vx = 0;
  const ny = P.y + P.vy * dt;
  P.ground = false;
  if (P.vy > 0) {
    let landed = null;
    for (const ex of [P.x - P.w / 2 + 0.01, P.x, P.x + P.w / 2 - 0.01]) if (solidL(tileAt(ex, ny))) landed = Math.floor(ny / T) * T;
    if (landed !== null && ny >= landed && P.y <= landed + 4) { P.y = landed; P.vy = 0; P.ground = true; } else P.y = ny;
  } else { if (hits(P.x, ny, P.w, P.h, solidL)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; } else P.y = ny; }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  // back on Pilpel
  if (P.mountCool <= 0 && E.found && Math.abs(P.x - E.x) < 34 && Math.abs(P.y - E.y) < 20) mount();
  if (!E.found && Math.abs(P.x - E.x) < 34) { E.found = true; bandHit(); say('Pilpel! Our elephant! Hop on!', 2.4, 1); mount(); }
  // Yavanim on foot are trouble
  for (const y of yav) if ((y.st === 'walk') && Math.abs(y.x - P.x) < 10 && Math.abs(y.y - P.y) < 14) die('caught');
}
function mount() { P.riding = true; P.vx = P.vy = 0; E.auto = null; E.waiting = false; E.face = 1; bandHit(); burst(E.x, E.y - EH, 8, ['#ffd84a', '#ffffff'], 60, 80, 0.5); }

// --- the Yavanim
function updateYav(dt) {
  for (const gr of groups) {
    if (gr.beaten) continue;
    if (gr.needs === 'inside' && !(game.inside && P.riding)) continue;
    if (gr.behind) {
      if (!gr.armed && E.x > gr.trigger * T && P.riding && Math.abs(E.y - gr.row * T) < 20) {
        gr.armed = true; for (const id of gr.ids) { const y = yav[id]; y.st = 'walk'; y.x = Math.min(y.x, E.x - 11 * T + (y.x - gr.home[0])); }
        say('BEHIND YOU!', 1.8, 2); big = { text: 'BEHIND YOU!', t: 0 };
      }
      continue;
    }
    for (const id of gr.ids) { const y = yav[id]; if (y.st === 'idle' && gr.kind === 'walk' && Math.abs(y.x - E.x) < W * 0.62 && Math.abs(y.y - E.y) < 30) y.st = 'walk'; }
  }
  for (const y of yav) {
    y.t += dt;
    if (y.st === 'walk') {
      const tx = P.riding || !E.found ? E.x : P.x, d = Math.sign(tx - y.x) || -1;
      y.face = d; y.x += d * (groups[y.g].behind ? 105 : 55) * dt;
      y.y = floorBelow(y.x, y.y);
    }
    if (y.st === 'flee') { y.x += y.vx * dt; y.face = Math.sign(y.vx); if (y.t > 3) y.st = 'gone'; }
    if (y.st === 'fly') { y.x += y.vx * dt; y.y += y.vy * dt; y.vy += 520 * dt; y.rot += y.vr * dt; if (y.t > 1.8) y.st = 'gone'; }
    // meeting Pilpel: his front tramples, his rear gets poked
    if ((y.st === 'walk' || y.st === 'idle') && !(groups[y.g].behind && !groups[y.g].armed) && Math.abs(y.x - E.x) < EW / 2 + 5 && Math.abs(y.y - E.y) < 22 && E.found) {
      const front = Math.sign(y.x - E.x) === E.face && E.turn <= 0;
      if (y.kind === 'shield') {
        if (front && Math.abs(E.vx) >= CHARGE - 15) { for (const id of groups[y.g].ids) fly(yav[id], E.face); shake = 0.3; }
        else if (front) { E.x = y.x - E.face * (EW / 2 + 6); bonk(); once('spears', 'Spears! Back up and CHARGE, or TRUNK!', 2.4, 1); }
        else if (P.riding) die('poked');
      } else if (front || !P.riding) fly(y, Math.sign(y.x - E.x) || E.face);
      else die('poked');
    }
  }
}

// --- arrows on ONE (the archers on the rampart, while they stand)
function updateVolleys(dt, h) {
  const pos = h.bar * h.bpb + h.beat, onDeck = E.x > (DECK0 - 1) * T && E.x < (DECK1 + 1) * T && Math.abs(E.y - GY * T) < 6;
  const zone = VOLLEYS.find(z => E.x > z.x0 * T && E.x < z.x1 * T && Math.abs(E.y - GY * T) < 6), archers = zone ? groups[zone.g].ids.map(id => yav[id]).filter(y => y.st === 'idle' || y.st === 'walk') : [];
  const crossed = b => volley.lastPos >= 0 && volley.lastPos < b && pos >= b;
  const nextBar = (Math.floor(pos / h.bpb) + 1) * h.bpb;
  if (volley.lastPos >= 0 && pos - volley.lastPos < 2) {
    if (volley.st === 'none' && zone && archers.length && P.riding && crossed(nextBar - 1)) { volley = { st: 'fly', aim: E.x + E.vx * 0.35, land: nextBar, lastPos: volley.lastPos, n: volley.n + 1 }; once('arrows', 'ARROWS! Ears up! (↓)', 2, 2); }
    if (volley.st === 'fly' && pos >= volley.land) {
      volley.st = 'none';
      for (let i = 0; i < 9; i++) arrows.push({ x: volley.aim - 52 + i * 13, y: GY * T, t: 0 });
      if (P.riding && Math.abs(E.x - volley.aim) < 58 && Math.abs(E.y - GY * T) < 6) {
        if (E.ears) { burst(E.x, E.y - EH - 6, 10, ['#ffffff', '#c8c8d0'], 120, 80, 0.4); once('ping', 'PING PING PING! Good ears!', 1.4, 1); }
        else die('arrows');
      }
    }
  }
  volley.lastPos = pos;
  for (const a of arrows) a.t += dt;
  arrows = arrows.filter(a => a.t < 2.5);
}

// --- their war elephant: a shoving match on the beat
function updateWar(dt, h) {
  const pos = h.bar * h.bpb + h.beat;
  WE.stomp = Math.max(0, WE.stomp - dt * 3); WE.shove = Math.max(0, WE.shove - dt * 4);
  if (WE.st === 'hidden' && P.riding && E.x > 214 * T) { WE.st = 'march'; if (band) band.shout(); game.shout = true; say('THEIR WAR ELEPHANT!', 2, 2); }
  if (WE.st === 'march') {
    WE.x -= 75 * dt;
    if (WE.x - E.x <= EW / 2 + 30 && E.face === 1 && E.turn <= 0) { WE.st = 'shove'; WE.lastBeat = Math.floor(pos); WE.base = E.x + EW / 2 + 2; E.vx = 0; say('PUSH! TRUNK on the beat!', 2.6, 1); }
    if (WE.x < E.x + 20) WE.x = E.x + 20;
  }
  if (WE.st === 'shove') {
    // Space near a beat: a big shove (once a beat). Holding toward him: a little each beat.
    if (keys.c && !P.cHeld) {
      const near = Math.round(pos), off = Math.abs(pos - near);
      if (off < 0.3 && near !== WE.used) { WE.used = near; WE.meter += 1; WE.shove = 1; bandHit(); burst(E.x + EW / 2 + 4, E.y - 20, 10, ['#ffffff', '#ffd84a'], 120, 100, 0.5); big = { text: ['SHOVE!', 'AND AGAIN!', 'PUSH!', 'NEARLY!', 'HEAVE!'][Math.min(4, Math.floor(WE.meter) - 1)] || 'SHOVE!', t: 0 }; }
    }
    P.cHeld = keys.c;
    const b = Math.floor(pos);
    if (b > WE.lastBeat) {
      WE.lastBeat = b; WE.stomp = 1; shake = Math.max(shake, 0.12);
      if (keys.r) WE.meter += 0.25;
      else if (WE.used < b - 1) WE.meter = Math.max(0, WE.meter - 0.4);
    }
    const cx = WE.base + (WE.meter - 1) * 10;
    E.x += (cx - EW / 2 - 2 - E.x) * Math.min(1, dt * 8); WE.x = E.x + EW / 2 + 32;
    if (WE.meter >= 5) { WE.st = 'topple'; WE.t = 0; game.state = 'ending'; winT = 0; bandHit(); shake = 0.6; flash = 0.25; for (const c of crowd) c.hop = 0.6; }
  }
}
function updateEnding(dt, h) {
  WE.t += dt;
  if (WE.st === 'topple') {
    WE.rot = Math.min(1.5, WE.t * 1.8); WE.x += 30 * dt;
    if (WE.t > 0.3 && !WE.riders) { WE.riders = 1; for (let i = 0; i < 2; i++) { const y = { x: WE.x + i * 8, y: WE.y - 60, vx: 80 + i * 40, vy: -300, rot: 0, vr: 14, st: 'fly', g: 0, kind: 'walk', t: 0, face: 1 }; yav.push(y); } }
    if (WE.t > 0.9 && !WE.big) { WE.big = 1; big = { text: 'HOORAY, THE BATTLE\'S WON!', t: 0, long: true }; for (let i = 0; i < 50; i++) parts.push({ x: E.x + (Math.random() - .5) * 200, y: 0, vx: (Math.random() - .5) * 60, vy: 40 + Math.random() * 80, t: 2.5, c: ['#ffd84a', '#3a6ad0', '#ffffff'][i % 3] }); if (band) band.end(); }
    if (WE.t > 1.4) WE.x += 120 * dt;
    if (WE.t > 5.2 && game.state === 'ending') { game.state = 'won'; winT = 0; }
  }
  for (const c of crowd) if (Math.random() < dt * 1.5) c.hop = 0.4;
}
function updateCrowd(dt) {
  // the Maccabees run behind Pilpel; with a squad behind, they hide on his other side
  const threat = groups.find(gr => gr.behind && gr.armed && !gr.beaten);
  const side = threat ? -Math.sign(yav[threat.ids[0]].x - E.x) || 1 : -E.face;
  crowd.forEach((c, i) => {
    c.t += dt; c.hop -= dt;
    let tx;
    if (!E.found) tx = (1.6 + i * 0.75) * T;
    else if (game.state === 'ending' || game.state === 'won') tx = E.x + (i - 3) * 14 - 10;
    else tx = E.x + side * (EW / 2 + 10 + i * 12);
    if (!P.riding && E.found && E.waiting) tx = E.x - (EW / 2 + 10 + i * 12);
    const d = tx - c.x;
    c.x += Math.sign(d) * Math.min(Math.abs(d), (threat ? 190 : 150) * dt);
    c.face = Math.abs(d) > 2 ? Math.sign(d) : (E.found ? E.face : 1);
    const fy = floorBelow(c.x, Math.min(c.y, E.y) - 2);
    if (c.y < fy) { c.vy += 900 * dt; c.y = Math.min(fy, c.y + c.vy * dt); } else { c.y = fy; c.vy = 0; }
    if (c.hop > 0 && c.y >= fy) c.vy = -150, c.y -= 1;
  });
}
function pop(x, y, c) { for (let i = 0; i < 5; i++) parts.push({ x, y, vx: (Math.random() - .5) * 50, vy: -30 - Math.random() * 40, t: .4, c }); }
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
  for (const p of things.pots) p.steam = Math.max(0, p.steam - dt);
}

// ---------- drawing ----------
const STAR = ['...#...', '#######', '.#...#.', '..#.#..', '.#...#.', '#######', '...#...'];
function drawPilpel(x, y, face, t, opts = {}) {
  // Pilpel: a round grey elephant with big ears, a blue saddle blanket trimmed in gold
  const war = !!opts.war, s = war ? 1.4 : 1, walk = opts.walk || 0;
  g.save(); g.translate(Math.round(x), Math.round(y)); if (face < 0) g.scale(-1, 1); if (opts.rot) { g.translate(-10 * s, 0); g.rotate(-opts.rot); g.translate(10 * s, 0); }
  g.scale(s, s);
  const body = war ? '#7a7680' : '#9a9aa8', dark = war ? '#5a5660' : '#7a7a88', st = Math.sin(walk) * 2;
  g.fillStyle = dark; g.fillRect(-16 + st, -9, 6, 9); g.fillRect(8 - st, -9, 6, 9); g.fillStyle = body; g.fillRect(-12 - st, -9, 6, 9); g.fillRect(4 + st, -9, 6, 9);   // legs
  g.fillStyle = body; g.beginPath(); g.ellipse(-2, -17, 19, 11, 0, 0, Math.PI * 2); g.fill();                 // body
  g.fillStyle = dark; g.fillRect(-21, -20, 3, 6);                                                              // tail
  if (war) { g.fillStyle = '#b08a3a'; g.fillRect(-16, -26, 28, 10); g.fillStyle = '#d8b050'; for (let i = 0; i < 6; i++) g.fillRect(-15 + i * 5, -25, 3, 3); }   // bronze plates
  else { g.fillStyle = '#2a4ab0'; g.fillRect(-14, -27, 22, 10); g.fillStyle = '#ffd84a'; g.fillRect(-14, -18, 22, 2); g.fillStyle = '#ffffff'; STAR.forEach((r, j) => { for (let i = 0; i < 7; i++) if (r[i] === '#') g.fillRect(-6 + i, -26 + j, 1, 1); }); }   // the blanket, a Magen David on it
  g.fillStyle = body; g.beginPath(); g.ellipse(14, -20, 9, 9, 0, 0, Math.PI * 2); g.fill();                    // head
  const tr = opts.trunk > 0 ? Math.min(1, opts.trunk * 4) : 0;
  g.strokeStyle = body; g.lineWidth = 5; g.lineCap = 'round'; g.beginPath(); g.moveTo(20, -18);                // trunk: down, or up and tooting
  if (tr) { g.quadraticCurveTo(28, -18, 30, -26 - tr * 6); } else g.quadraticCurveTo(26, -10, 23, -3 + Math.sin(t * 3) * 1);
  g.stroke(); g.lineWidth = 1;
  if (war) { g.fillStyle = '#b08a3a'; g.fillRect(9, -30, 12, 6); g.fillStyle = '#c8303a'; g.fillRect(11, -36, 8, 6); }   // helmet with a red crest
  g.fillStyle = '#1a1020'; g.fillRect(16, -23, 2, 2); g.fillStyle = '#ffffff'; g.fillRect(16, -23, 1, 1);
  if (!war) { g.fillStyle = '#e8e4d8'; g.fillRect(19, -13, 5, 2); } else { g.fillStyle = '#f0ece0'; g.fillRect(19, -13, 7, 2); }   // a tusk
  // the ear: flat, or up over the rider like an umbrella
  g.fillStyle = dark;
  if (opts.ears) { g.beginPath(); g.ellipse(4, -40, 14, 5, -0.15, 0, Math.PI * 2); g.fill(); g.fillStyle = body; g.fillRect(8, -36, 3, 10); }
  else { g.beginPath(); g.ellipse(9, -19, 6, 8, 0.2, 0, Math.PI * 2); g.fill(); g.fillStyle = '#c89aa0'; g.beginPath(); g.ellipse(9, -19, 3, 5, 0.2, 0, Math.PI * 2); g.fill(); }
  g.restore();
}
function drawYavan(y, t) {
  // a Greek hoplite: bronze helmet with a red crest, a round bronze shield, a spear, a red tunic
  g.save(); g.translate(Math.round(y.x), Math.round(y.y)); if (y.st === 'fly') { g.translate(0, -8); g.rotate(y.rot); g.translate(0, 8); }
  if (y.face > 0) g.scale(-1, 1);
  const st = y.st === 'walk' || y.st === 'flee' ? Math.sin(t * 14 + y.x) * 1.5 : 0;
  g.fillStyle = '#e0b088'; g.fillRect(-3 + st, -4, 2, 4); g.fillRect(1 - st, -4, 2, 4);                       // legs
  g.fillStyle = '#b03030'; g.fillRect(-4, -11, 8, 7);                                                          // tunic
  g.fillStyle = '#e0b088'; g.fillRect(-3, -16, 6, 5);                                                          // face
  g.fillStyle = '#c89a3a'; g.fillRect(-4, -18, 8, 4); g.fillRect(-4, -15, 2, 3);                              // helmet
  g.fillStyle = '#d83030'; g.fillRect(-3, -21, 7, 3);                                                          // the crest
  g.fillStyle = '#1a1020'; g.fillRect(-2, -14, 1, 1);
  if (y.st === 'fly') { g.fillStyle = '#1a1020'; g.fillRect(-2, -12, 3, 2); }                                // "AAAH"
  if (y.kind === 'archer') { g.strokeStyle = '#7a5a2a'; g.beginPath(); g.arc(-5, -10, 6, Math.PI * 0.5, Math.PI * 1.5); g.stroke(); }
  else if (y.st !== 'flee') {
    g.fillStyle = '#6a4a2a'; g.fillRect(-10, y.kind === 'shield' ? -12 : -20, 1, y.kind === 'shield' ? 1 : 18);
    if (y.kind === 'shield') { g.fillStyle = '#6a4a2a'; g.fillRect(-16, -12, 14, 1); g.fillStyle = '#c8c8d0'; g.fillRect(-18, -13, 3, 3); }   // spear forward
    g.fillStyle = '#c89a3a'; g.beginPath(); g.ellipse(-5, -9, y.kind === 'shield' ? 4 : 3, 6, 0, 0, Math.PI * 2); g.fill();   // shield
    g.fillStyle = '#a06a2a'; g.fillRect(-6, -10, 2, 2);
  }
  g.restore();
}
function drawMaccabee(c, t, i) {
  g.save(); g.translate(Math.round(c.x), Math.round(c.y)); if (c.face < 0) g.scale(-1, 1);
  const st = Math.sin(t * 12 + i) * 1.2;
  g.fillStyle = '#e0b088'; g.fillRect(-3 + st, -4, 2, 4); g.fillRect(1 - st, -4, 2, 4);
  g.fillStyle = ['#2a4ab0', '#f0f0f0', '#3a6ad0'][c.kind]; g.fillRect(-4, -11, 8, 7);
  g.fillStyle = '#e0b088'; g.fillRect(-3, -17, 6, 6);
  g.fillStyle = ['#5a3a20', '#2a1a10', '#8a5a2a'][c.kind]; g.fillRect(-3, -13, 6, 2); g.fillRect(-3, -18, 6, 2);   // beard, hair
  g.fillStyle = '#ffffff'; g.fillRect(-3, -17, 6, 1); g.fillStyle = '#2a4ab0'; g.fillRect(-3, -16, 6, 1);         // a headband
  g.fillStyle = '#1a1020'; g.fillRect(1, -15, 1, 1);
  if (i % 2) { g.fillStyle = '#8a5a2a'; g.fillRect(4, -18, 1, 12); g.fillStyle = '#7a7a86'; g.fillRect(3, -20, 4, 3); }   // a hammer
  else { g.fillStyle = '#8a5a2a'; g.fillRect(4, -22, 1, 18); g.fillStyle = '#c8c8d0'; g.fillRect(3, -24, 3, 3); }        // a spear
  g.restore();
}
function drawLatke(x, y, face, t, ground, walk) {
  const lx = Math.round(x - 8), ly = Math.round(y - 11);
  g.fillStyle = '#6e3f0f'; const ph = Math.sin(walk);
  if (ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
  g.save(); if (face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
  g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1, 16, 11);
  g.fillStyle = '#ffffff'; g.fillRect(lx + 2, ly + 1, 12, 1); g.fillStyle = '#2a4ab0'; g.fillRect(lx + 2, ly + 2, 12, 1);   // a Maccabee headband
  g.fillStyle = '#8a5a2a'; g.fillRect(lx + 14, ly - 10, 1, 16); g.fillStyle = '#ffffff'; g.fillRect(lx + 15, ly - 10, 7, 5); g.fillStyle = '#2a4ab0'; g.fillRect(lx + 15, ly - 8, 7, 1);   // a little flag
  g.restore();
}
function draw() {
  const t = game.t, sh = shake > 0 ? (Math.random() - .5) * shake * 14 : 0, cx = Math.round(cam);
  const sky = g.createLinearGradient(0, 0, 0, H); sky.addColorStop(0, '#f0b070'); sky.addColorStop(0.6, '#f8dca0'); sky.addColorStop(1, '#e8c890');
  g.fillStyle = sky; g.fillRect(0, 0, W, H);
  g.save(); g.translate(Math.round(sh), Math.round(sh * 0.5));
  // hills far off, then the Greek camp's tents
  g.fillStyle = '#d8a870'; for (let i = -1; i < 8; i++) { const bx = Math.floor(cx * 0.2 / 120) * 120 + i * 120 - cx * 0.2; g.beginPath(); g.ellipse(bx + 60, 7 * T, 90, 50, 0, Math.PI, 0); g.fill(); }
  g.fillStyle = '#c89060'; for (let i = -1; i < 10; i++) { const bx = Math.floor(cx * 0.45 / 70) * 70 + i * 70 - cx * 0.45; g.beginPath(); g.moveTo(bx, 9 * T); g.lineTo(bx + 24, 6.6 * T); g.lineTo(bx + 48, 9 * T); g.fill(); g.fillStyle = '#b07a4a'; g.fillRect(bx + 22, 6.4 * T, 2, 6); g.fillStyle = '#c89060'; }
  g.translate(-cx, 0);
  // the fort's back wall
  { const fx = GATE * T, fw = (168 - GATE + 1) * T; g.fillStyle = '#c8b090'; g.fillRect(fx, 3 * T, fw, 6 * T); g.fillStyle = '#b09878'; for (let x = fx; x < fx + fw; x += 24) g.fillRect(x + 4, 4 * T, 8, 10); }
  // deck posts in the ditch
  for (const x of things.posts) { g.fillStyle = '#6a4a2a'; g.fillRect(x * T + 6, 10 * T, 4, 3 * T); }
  const x0 = Math.max(0, Math.floor(cx / T) - 1), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 2);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T;
    if (ch === ' ') continue;
    if (ch === '#') {
      const top = y > 0 && !solidE(map[y - 1][x]);
      g.fillStyle = y > GY + 1 || (y > GY && x > 101) ? '#8a6a48' : '#a8845a'; g.fillRect(px, py, T, T);
      g.fillStyle = '#7a5a3a'; g.fillRect(px + (x * 7 % 11), py + 6 + (x * 3 % 5), 2, 2);
      if (top) { g.fillStyle = '#7a9a4a'; g.fillRect(px, py, T, 3); g.fillStyle = '#9aba5a'; g.fillRect(px + (x * 5 % 13), py - 1, 2, 2); }
    } else if (ch === 'w') {
      g.fillStyle = '#b8a080'; g.fillRect(px, py, T, T); g.fillStyle = '#9a8262'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (y > 0 && map[y - 1][x] === ' ') { g.fillStyle = '#b8a080'; g.fillRect(px + 2, py - 5, 5, 5); g.fillRect(px + 10, py - 5, 5, 5); }
    } else if (ch === 'g') {
      g.fillStyle = '#7a5a3a'; g.fillRect(px, py, T, T); g.fillStyle = '#5a3a20'; g.fillRect(px + 3, py, 2, T); g.fillRect(px + 10, py, 2, T); g.fillStyle = '#3a3a46'; g.fillRect(px, py + 6, T, 2);
    } else if (ch === 'd') {
      g.fillStyle = '#3a2a1a'; g.fillRect(px, py, T, T); g.fillStyle = '#7a7a86'; for (let i = 0; i < 4; i++) g.fillRect(px + 1 + i * 4, py, 2, T); g.fillRect(px, py, T, 2);
    } else if (ch === '=') {
      g.fillStyle = '#8a6a3a'; g.fillRect(px, py, T, 6); g.fillStyle = '#6a4a2a'; g.fillRect(px, py + 6, T, 2); g.fillRect(px + 7, py, 1, 6);
      g.fillStyle = '#7a5a2a'; g.fillRect(px + 2, py - 10, 2, 10);   // palisade
    }
  }
  // the tunnel's dark
  g.fillStyle = 'rgba(20,12,8,.55)'; g.fillRect(104 * T, 10 * T, 25 * T, 3 * T);
  for (const s of shields) { g.fillStyle = '#c89a3a'; g.beginPath(); g.ellipse(s.x, s.y - 2, 6, 2.5, s.rot, 0, Math.PI * 2); g.fill(); }
  // banners (checkpoints)
  for (const b of things.banners) { const on = check.x === b.x, by = GY * T; const fy = floorBelow(b.x, 6 * T); g.fillStyle = '#6a4a2a'; g.fillRect(b.x - 1, fy - 30, 2, 30); const wave = Math.sin(t * 6 + b.x) * 1.5; g.fillStyle = on ? '#2a4ab0' : '#8a8aa0'; g.fillRect(b.x + 1, fy - 30 + (on ? 0 : 14), 12, 8 + wave); g.fillStyle = '#ffffff'; g.fillRect(b.x + 1, fy - 27 + (on ? 0 : 14), 12, 1); }
  // fire pots
  for (const p of things.pots) { g.fillStyle = '#5a3a2a'; g.fillRect(p.x - 6, p.y - 8, 12, 8); g.fillStyle = '#7a4a2a'; g.fillRect(p.x - 7, p.y - 9, 14, 2);
    if (p.lit) { for (let i = 0; i < 3; i++) { g.fillStyle = ['#ff6a1a', '#ffb53a', '#fff0a0'][i]; g.beginPath(); g.ellipse(p.x + Math.sin(t * 9 + i) * 1.5, p.y - 14 + i * 2, 6 - i * 2, 9 - i * 2 + Math.sin(t * 13 + i) * 2, 0, 0, Math.PI * 2); g.fill(); } }
    else if (p.steam > 0) { g.fillStyle = `rgba(240,240,250,${p.steam * 0.5})`; g.beginPath(); g.ellipse(p.x, p.y - 16 - (1.2 - p.steam) * 20, 8, 6, 0, 0, Math.PI * 2); g.fill(); } }
  // the lever
  { g.fillStyle = '#5a5a66'; g.fillRect(LEVER.x - 4, GY * T - 4, 8, 4); g.save(); g.translate(LEVER.x, GY * T - 4); g.rotate(LEVER.pulled ? 0.7 : -0.7); g.fillStyle = '#7a5a3a'; g.fillRect(-1, -12, 2, 12); g.fillStyle = '#c83030'; g.fillRect(-2, -14, 4, 3); g.restore(); }
  const G = things.gold; if (!G.got) { g.fillStyle = `rgba(255,220,120,${0.3 + Math.sin(t * 5) * 0.1})`; g.beginPath(); g.arc(G.x, G.y - 8, 10, 0, Math.PI * 2); g.fill(); g.fillStyle = '#ffd700'; g.beginPath(); g.ellipse(G.x, G.y - 8, 5, 7, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#c89a20'; g.fillRect(G.x - 1, G.y - 12, 2, 8); }
  for (const d of things.drops) if (!d.got) { const yy = d.y + Math.sin(t * 3 + d.x) * 1.5, x = d.x; g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill(); }
  // arrows: in flight, then stuck in the deck
  if (volley.st === 'fly') { const h = heard(), pos = h.bar * h.bpb + h.beat, k = Math.max(0, Math.min(1, 1 - (volley.land - pos))); g.fillStyle = 'rgba(40,20,10,.25)'; g.fillRect(volley.aim - 56, GY * T - 2, 112, 3);
    for (let i = 0; i < 9; i++) { const ax = volley.aim - 52 + i * 13 + (1 - k) * 90, ay = GY * T - (1 - k) * 150 - 8; g.strokeStyle = '#3a2a1a'; g.beginPath(); g.moveTo(ax, ay); g.lineTo(ax + 7, ay - 9); g.stroke(); g.fillStyle = '#ffffff'; g.fillRect(ax + 6, ay - 10, 2, 2); } }
  for (const a of arrows) { g.globalAlpha = Math.min(1, 2.5 - a.t); g.strokeStyle = '#3a2a1a'; g.beginPath(); g.moveTo(a.x, a.y); g.lineTo(a.x + 5, a.y - 7); g.stroke(); g.fillStyle = '#ffffff'; g.fillRect(a.x + 4, a.y - 8, 2, 2); g.globalAlpha = 1; }
  // the war elephant, with two Yavanim in its tower
  if (WE.st !== 'hidden') {
    const wy = GY * T - (WE.stomp > 0.6 ? 3 : 0);
    if (WE.st !== 'topple' || !WE.riders) { g.fillStyle = '#8a6a3a'; g.fillRect(WE.x - 14, wy - 64, 26, 14); for (let i = 0; i < 2; i++) drawYavan({ x: WE.x - 6 + i * 10, y: wy - 62, st: 'idle', kind: 'walk', face: -1, rot: 0 }, t); }
    drawPilpel(WE.x, wy, -1, t, { war: true, walk: WE.st === 'march' ? t * 8 : 0, rot: WE.rot, trunk: WE.shove > 0 ? 0 : 0 });
    if (WE.stomp > 0.5) burst(WE.x - 10, wy, 2, ['#a89070'], 80, 30, 0.3);
  }
  for (const y of yav) if (y.st !== 'gone') drawYavan(y, t);
  crowd.forEach((c, i) => drawMaccabee(c, t, i));
  // Pilpel and the latke
  const ew = Math.abs(E.vx) > 5 ? t * Math.abs(E.vx) / 9 : 0;
  if (!E.found) { g.fillStyle = '#3a2a1a'; g.font = '8px "Press Start 2P"'; g.fillText('?', E.x + 6, E.y - 50 - Math.abs(Math.sin(t * 3)) * 3); }
  const turning = E.turn > 0 ? Math.cos((1 - E.turn / 0.55) * Math.PI) : 1;
  g.save(); g.translate(Math.round(E.x), 0); g.scale(Math.max(0.15, Math.abs(turning)), 1); g.translate(-Math.round(E.x), 0);
  drawPilpel(E.x, E.y - (E.hop > 0 ? Math.sin(E.hop / 0.3 * Math.PI) * 3 : 0), turning >= 0 ? E.face : -E.face, t, { walk: ew, trunk: E.trunk, ears: E.ears });
  if (P.riding) drawLatke(E.x - E.face * 3, E.y - EH + 3 + Math.round(Math.sin(ew) * 1), turning >= 0 ? E.face : -E.face, t, false, 0);
  g.restore();
  if (E.run > 0.9 && E.ground && P.riding && Math.abs(E.vx) > 120) { g.fillStyle = 'rgba(200,170,120,.6)'; for (let i = 0; i < 3; i++) g.fillRect(E.x - E.face * (26 + i * 7) - 2, E.y - 4 - (i % 2) * 3, 5, 3); }
  if (!P.riding && game.state !== 'title' && E.found) drawLatke(P.x, P.y, P.face, t, P.ground, P.walk);
  else if (!E.found && game.state !== 'title') drawLatke(P.x, P.y, P.face, t, P.ground, P.walk);
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  g.restore();
  if (flash > 0) { g.fillStyle = `rgba(255,240,200,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  // the big words
  if (big.t < (big.long ? 9 : 0.8) && game.state !== 'title') {
    const sz = big.long ? 16 : 16, a = big.long ? 1 : Math.max(0, 1 - big.t * 1.3), up = big.long ? Math.sin(game.t * 4) * 3 : big.t * 24;
    const lines = big.long ? ['HOORAY,', 'THE BATTLE\'S WON!'] : [big.text];
    g.font = sz + 'px "Press Start 2P"'; g.globalAlpha = a;
    lines.forEach((l, i) => { const tw = g.measureText(l).width, x = Math.round(W / 2 - tw / 2), y = Math.round(64 - up + i * 24); g.fillStyle = '#1a2a6a'; g.fillText(l, x + 2, y + 2); g.fillStyle = '#ffd84a'; g.fillText(l, x, y); });
    g.globalAlpha = 1;
  }
  if (WE.st === 'shove') {   // the shove meter, and the beat
    const h = heard(), k = 1 - (h.beat % 1);
    g.fillStyle = 'rgba(20,20,40,.6)'; g.fillRect(W / 2 - 62, 26, 124, 10); g.fillStyle = '#ffd84a'; g.fillRect(W / 2 - 60, 28, Math.min(120, WE.meter / 5 * 120), 6);
    g.fillStyle = `rgba(255,255,255,${k * 0.8})`; g.beginPath(); g.arc(W / 2, 48, 3 + k * 4, 0, Math.PI * 2); g.fill();
  }
  bubs = [];
  if (saying.t > 0 && saying.text) { const c = saying.who && crowd[saying.who] ? crowd[saying.who] : (P.riding ? { x: E.x, y: E.y - 20 } : crowd[0]); bubble(saying.text, c.x - cx, c.y - 26); }
  g.font = '8px "Press Start 2P"';
  if (game.state !== 'title') {
    g.fillStyle = '#3a2a1a'; g.fillText('yavanim scattered ' + game.scattered, 8, 16);
    const s = '•' + game.drops + (game.deaths ? ' ✕' + game.deaths : ''); g.fillStyle = '#7a4a10'; g.fillText(s, W - 46 - g.measureText(s).width, 16);
  }
  if (game.state === 'title') cardBox(['THE BATTLE', '', 'Ride Pilpel the elephant. The whole', 'army of Maccabees is behind you!', '', '← → walk (keep going: CHARGE)', 'Space: trunk   ↓ ears up', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1.2) cardBox(['HOORAY, THE BATTLE\'S WON!', '', 'Pilpel and the Maccabees win the day.', '', 'yavanim scattered ' + game.scattered + '   strikes ' + game.strikes, 'oil drops ' + game.drops + '   falls ' + game.deaths, game.gold ? 'and the GOLDEN SHIELD!' : '(a golden shield is hidden somewhere)', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 3 ? 'tap to play again' : '']);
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
  g.fillStyle = 'rgba(20,24,50,.88)'; g.fillRect(28, 18, W - 56, H - 36);
  g.strokeStyle = '#ffd84a'; g.strokeRect(28.5, 18.5, W - 57, H - 37);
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
window.TEST = { update, draw, keys, die, game, P, E, WE, yav, groups, things, map, crowd, trunk, GATE, GRATE, LEVER, get check() { return check; }, get cam() { return cam; }, get volley() { return volley; }, get band() { return band; }, loadBand: async rate => { band = new host.Band(rate, 3, false, 0); }, fillAudio: (l, r) => { band.fill(l, r); }, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
