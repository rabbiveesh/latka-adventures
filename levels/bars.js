// Al HaNissim: Ride the Scroll: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('bars', {
  css: `
#tl { left: 0; width: 20%; } #tr { left: 20%; width: 20%; } #tc { left: 42%; width: 19%; } #tw { left: 61%; width: 19%; } #tj { right: 0; width: 20%; }
#tc::after { content: 'HOLD'; } #tw::after { content: 'HOLD'; } #tj::after { content: 'JUMP'; }
#pad { grid-template-columns: 1fr 1fr 1fr 1fr 1.2fr; }
#pad button { font-size: min(13px, 2.6vw); }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tc"></div><div id="tw"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="c">HOLD</button><button type="button" data-k="c">HOLD</button><button type="button" data-k="j">JUMP</button></div>`,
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
const curBand = () => band;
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
      if (clk && clk.song !== c[7]) clk.prevSong = clk.song;
      clk = { beat: c[0], bpb: c[1], bpm: c[2], finale: c[3] > 0, bar: c[5], song: c[7], prevSong: clk ? clk.prevSong : 0, end: e.playbackTime + e.outputBuffer.duration };
    } catch (err) { l.fill(0); r.fill(0); band = null; showErr(err); }
  };
  node.connect(gain);
  await ctx.resume();
  try {
    band = new host.Band(ctx.sampleRate, 3, loopText(), loopBars());
  } catch (err) { showErr(err); }
}
let fakeT = 0;
/** What's heard now: bar (absolute), beat in bar, beats per bar, finale. */
function heard() {
  if (window.HEARD) return window.HEARD();
  if (clk && ctx) {
    let beat = clk.beat - (clk.end - ctx.currentTime) * clk.bpm / 60, bar = clk.bar, song = clk.song;
    while (beat < 0) { beat += clk.bpb; bar--; song = clk.prevSong; }
    return { bar, beat, bpb: clk.bpb, finale: clk.finale, bpm: clk.bpm, song };
  }
  return fakeHeard();
}
const bandHit = () => { const b = curBand(); if (b) b.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', KeyZ: 'j', Space: 'c', KeyC: 'c', KeyX: 'c' };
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
  const on = { l: false, r: false, j: false, c: false };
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


// ---------- the tune, bar by bar ----------
// Al HaNissim's level (Veesh 2026-12-05): Dov Frimer's tune from the lead sheet Veesh sent (16 bars).
// The band plays only the bars you've collected, looped in the order you collected them (out of
// order on purpose); with none it vamps with the melody silent. Over each gap a NOTE BRIDGE: the
// melody of the bar sounding now is written into the air an eighth at a time, a stone per note,
// its height the pitch, left to right across the gap in one bar (about running speed); a stone
// stays until the next bar writes over its eighth (a rest wipes it). Kinny the harp (the buddy)
// holds the bar: the band repeats it till you let go, so its stones stay. All 16: the band plays
// the tune in the right order, a shout chorus, and the gate opens.
// Build a song of only the given bars (1-based, in that order) from a .song text. `mute`: the
// melody's bars become rests (the band waiting for you).
const BAR_SECTIONS = ['chords', 'pulse1', 'pulse2', 'triangle', 'noise'];
function sliceSong(text, bars, mute = false) {
  const secs = []; let cur = { name: '', lines: [] };
  for (const raw of text.split('\n')) {
    const m = raw.match(/^\s*\[(\w+)\]/);
    if (m) { secs.push(cur); cur = { name: m[1], lines: [raw] }; continue; }
    cur.lines.push(raw);
  }
  secs.push(cur);
  let out = '';
  for (const s of secs) {
    if (!BAR_SECTIONS.includes(s.name)) { out += s.lines.join('\n') + '\n'; continue; }
    const body = s.lines.slice(1).map(l => l.split(';')[0]).join(' ');
    const all = body.split('|').map(b => b.trim()).filter(b => b);
    const head = s.name === 'chords' ? '' : (all[0].match(/^((?:[v@]\S+\s+)*)/)[1] || '');
    const pick = bars.map(n => {
      let b = all[n - 1].replace(/^((?:[v@]\S+\s+)*)/, '').replace(/&\s*$/, '');
      if (mute && s.name === 'pulse1') b = 'r1';
      return b;
    });
    out += s.lines[0] + '\n' + (s.name === 'chords' ? '| ' : head) + pick.join(' | ') + ' |\n\n';
  }
  return out;
}


const OY = "; Al HaNissim (Dov Frimer), from the lead sheet in A minor Veesh sent (playjewishmusic.com), quarter = 138.\n; The sheet repeats each 8-bar half; here the 16 bars once (the level loops them). Each line ends with its bar numbers.\n\n[song]\ntitle = Al HaNissim (Dov Frimer)\nbpm = 138\nswing = 0.3\nkey = A\nloop = yes\nmeter = 4/4\n\n[chords]\n| Am | Dm | F | E7 |   ; 1-4\n| Am | Dm | F Em | Am |   ; 5-8\n| Am | G | Em | F Am |   ; 9-12\n| Am | G | Em | Am |   ; 13-16\n\n[instruments]\nbrass    : vol 9 12 14 15 15 14 13 | duty 0 1 2 | pitch -1 -0.5 -0.25 0 | vib delay=14 depth=14 speed=5.5   ; a trumpet: swell, scoop, late vibrato\nclarinet : vol 10 12 13 | duty 1 | vib delay=10 depth=18 speed=5                ; woody, narrow, a warm vibrato\nbanjo    : vol 15 10 7 5 4 3 2 2 1 | duty 2 1 | pitch +0.25 0                ; a banjo: bright, gone in a flash\ntuba     : vol 15 13 12 11 | pitch -0.5 0                                     ; an oom-pah tuba (on the triangle)\nbrushes  : kick decay=3 click=0.1 | snare decay=6 period=6 tone=150 body=1 | hat decay=0.6 period=3 ; brushes\npulse1 = default clarinet brass\npulse2 = default banjo\ntriangle = default tuba\nnoise = default brushes\nbossa.pulse1 = clarinet\nsamba.pulse1 = brass\nsamba.pulse2 = banjo\n\n[pulse1]\nv12 @1 o4 a4 g4 e4 c4 | o4 d8 d4 c8 o3 a4 b4 | o4 c8 c4 c8 d4 c4 | o4 e8 e4 e8 f4 e8 e8 |   ; 1-4\no4 a8 a8 a8 g8 e4 d8 c8 | o4 d8 d8 d8 c8 o3 a4 b4 | o4 c8 c8 c8 c8 d8 c8 o3 b8 g8 | o3 a1 |   ; 5-8\no4 a4 b4 o5 c4 o4 a4 | o5 d8 d4 c8 o4 b4 g4 | o4 g8 g4 a8 b4 g4 | o4 a8 a4 b8 o5 c4 o4 a8 e8 |   ; 9-12\no4 a8 a8 a8 b8 o5 c4 o4 a8 a8 | o5 d8 d8 d8 c8 o4 b4 g4 | o4 g8 g8 g8 g8 g8 a8 b8 g8 | o4 a1 |   ; 13-16\n\n[pulse2]\nv7 @2 r4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 | r4 o4 {d f a}8 r8 r4 o4 {d f a}8 r8 | r4 o4 {c f a}8 r8 r4 o4 {c f a}8 r8 | r4 o4 {d g+ b}8 r8 r4 o4 {d g+ b}8 r8 |   ; 1-4\nr4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 | r4 o4 {d f a}8 r8 r4 o4 {d f a}8 r8 | r4 o4 {c f a}8 r8 r4 o4 {e g b}8 r8 | r4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 |   ; 5-8\nr4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 | r4 o4 {d g b}8 r8 r4 o4 {d g b}8 r8 | r4 o4 {e g b}8 r8 r4 o4 {e g b}8 r8 | r4 o4 {c f a}8 r8 r4 o4 {e a > c}8 r8 |   ; 9-12\nr4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 | r4 o4 {d g b}8 r8 r4 o4 {d g b}8 r8 | r4 o4 {e g b}8 r8 r4 o4 {e g b}8 r8 | r4 o4 {e a > c}8 r8 r4 o4 {e a > c}8 r8 |   ; 13-16\n\n[triangle]\no2 a4 r4 o2 e4 r4 | o3 d4 r4 o2 a4 r4 | o2 f4 r4 o3 c4 r4 | o2 e4 r4 o2 b4 r4 |   ; 1-4\no2 a4 r4 o2 e4 r4 | o3 d4 r4 o2 a4 r4 | o2 f4 r4 o2 e4 r4 | o2 a4 r4 o2 e4 r4 |   ; 5-8\no2 a4 r4 o2 e4 r4 | o2 g4 r4 o3 d4 r4 | o2 e4 r4 o2 b4 r4 | o2 f4 r4 o2 a4 r4 |   ; 9-12\no2 a4 r4 o2 e4 r4 | o2 g4 r4 o3 d4 r4 | o2 e4 r4 o2 b4 r4 | o2 a4 r4 o2 e4 r4 |   ; 13-16\n\n[noise]\nv9 x8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 |   ; 1-4\nk8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 s16 s16 s8 s8 k8 s8 s16 s16 s8 |   ; 5-8\nx8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 |   ; 9-12\nk8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 h8 s8 h8 k8 h8 s8 h8 | k8 s16 s16 s8 s8 k8 s8 s16 s16 s8 |   ; 13-16\n";
const NBARS = 16;
// the melody as eighths: MIDI pitch (or null) per eighth, and which eighths start a note
const MEL = (() => {
  const sec = OY.split('[pulse1]')[1].split('[')[0];
  const bars = sec.split('\n').map(l => l.split(';')[0]).join(' ').split('|').map(b => b.trim()).filter(b => b);
  const NOTE = { c: 0, d: 2, e: 4, f: 5, g: 7, a: 9, b: 11 };
  return bars.slice(0, NBARS).map(b => {
    const cells = [], starts = []; let oct = 4;
    for (const tok of b.match(/o\d|[a-gr][+-]?\d*\.?&?/g) || []) {
      if (tok[0] === 'o') { oct = +tok[1]; continue; }
      const m = tok.match(/([a-gr])([+-]?)(\d*)(\.?)/);
      let len = 8 / (+m[3] || 4); if (m[4]) len *= 1.5;
      const p = m[1] === 'r' ? null : 12 * (oct + 1) + NOTE[m[1]] + (m[2] === '+' ? 1 : m[2] === '-' ? -1 : 0);
      for (let i = 0; i < len; i++) { cells.push(p); starts.push(i === 0); }
    }
    return { cells: cells.slice(0, 8), starts: starts.slice(0, 8) };
  });
})();
const BPM = +OY.match(/bpm = (\d+)/)[1], BAR_S = 4 * 60 / BPM;
// the tune's range spread over three rows
const LO = Math.min(...MEL.flatMap(m => m.cells.filter(p => p !== null))), HI = Math.max(...MEL.flatMap(m => m.cells.filter(p => p !== null)));
// the loop: the order you collected them in (or Kinny's held bar)
let order = [], held = 0;
const playing = () => held ? [held] : order;
const loopText = () => playing().length ? sliceSong(OY, playing()) : sliceSong(OY, [1], true);
const loopBars = () => Uint32Array.from(playing().length ? playing() : [0]);
// without the band (tests): the same loop on a clock of our own
const fake = { order: [], start: 0, pending: null };
function fakeHeard() {
  const b = fakeT * BPM / 60, abs = Math.floor(b / 4);
  if (fake.pending && abs >= fake.pending.at) { fake.order = fake.pending.order; fake.start = fake.pending.at; fake.pending = null; }
  const n = fake.order.length;
  return { bar: abs, beat: b % 4, bpb: 4, bpm: BPM, song: n ? fake.order[(abs - fake.start) % n] : 0 };
}
// A new loop carries on from the bar the band is on: it starts at the bar after that one in the
// new order (Veesh: never back to the top), so a new card just joins the loop.
function newLoop() {
  const now = band ? band.clock()[7] : fakeHeard().song, p = playing(), i = now ? p.indexOf(now) : -1;
  const r = i >= 0 ? (i + 1) % p.length : 0, rot = p.slice(r).concat(p.slice(0, r));
  const text = rot.length ? sliceSong(OY, rot) : sliceSong(OY, [1], true), bars = Uint32Array.from(rot.length ? rot : [0]);
  fake.pending = { order: rot, at: Math.floor(fakeT * BPM / 240) + 1 };
  if (band) try { band.set_loop(text, bars); } catch (e) { showErr(e); }
}

// ---------- the level ----------
// RIDE THE SCROLL (Veesh 2026-12-07): the Old City in four quarters. Inside a quarter it's the
// tune as you found it (out of order) with note bridges over the gaps; the way out of a quarter
// is a STATION, where your loop rolls in as a scrolling road, one pass, in your order: a bar per
// 8 tiles of road, melody stones above, bass stones below. Each quarter is 4 bars further away
// (4, 8, 12; the gate 16), so a short loop runs out of road short of the far roof. All sixteen:
// the tune the right way round, and the last ride (bars 13-16) rolls you to the gate.
const COLS = 232, ROWS = 14;
const map = Array.from({ length: ROWS }, () => Array(COLS).fill(' '));
const set = (x, y, ch) => { if (x >= 0 && x < COLS && y >= 0 && y < ROWS) map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const ground = (x0, x1, row) => box(x0, x1, row, ROWS - 1, '#');
const things = { drops: [], lamps: [], cards: [], gold: null };
const drop = (x, y) => things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const lamp = (x, row) => things.lamps.push({ x: x * T + 8, y: row * T });
const card = (n, x, row) => things.cards.push({ n, x: x * T + 8, y: row * T, got: false });
const bridges = [];
const bridge = (x, base, dir = 1) => bridges.push({ x: x * T, base, dir, cells: Array(8).fill(null), fresh: Array(8).fill(-9) });
const rowOf = (br, p) => br.base - Math.round((p - LO) * 3 / (HI - LO));
// the quarters: [first col, last col, name]; the camera stays inside the one you're in
const QUARTERS = [[0, 41, 'THE ROOFTOPS'], [50, 97, 'THE SHUK'], [106, 153, 'THE KOSEL'], [162, 203, 'THE TOWER'], [212, 231, 'SHAAR YAFO']];
// stations: `q` the quarter it's in, `dir` +1 on to the next quarter, -1 back to the last
const STATIONS = [];
const station = (x, q, dir) => { STATIONS.push({ x: x * T, q, dir }); box(x - 1, x + 1, 10, 10, 'S'); };
// 1 · the rooftops: Kinny, four cards, a note bridge to teach the moving floor
ground(0, 41, 10); box(0, 0, 0, 9, '#'); lamp(2, 10);
const KINNY_HOME = { x: 7 * T + 8, y: 10 * T };
card(7, 11, 10); box(14, 15, 8, 9, '#'); card(3, 15, 8);
box(18, 25, 10, 13, ' '); bridge(18, 10);
card(12, 28, 10); box(31, 31, 8, 9, '#'); box(32, 33, 7, 9, '#'); card(1, 33, 7);
for (const x of [5, 9, 13, 21, 23, 27, 30]) drop(x, x > 18 && x < 26 ? 6 : 8);
station(39, 0, 1);
// 2 · the shuk: awnings that bounce you, a bridge with a card hanging over it
ground(50, 97, 10); station(52, 1, -1); lamp(56, 10);
box(60, 62, 8, 9, '#'); box(60, 62, 7, 7, 'a'); card(9, 61, 3);
card(5, 66, 10);
box(70, 77, 10, 13, ' '); bridge(70, 10); card(14, 74, 5);
card(10, 82, 10); box(86, 88, 8, 9, '#'); box(86, 88, 7, 7, 'a');
for (const x of [58, 61, 64, 68, 73, 76, 80, 84, 87, 91]) drop(x, x === 61 || x === 87 ? 2 : x > 70 && x < 78 ? 6 : 8);
station(95, 1, 1);
// 3 · the wall: up the stones to a high bridge (a high bar, or Kinny holds one) and the
// ramparts with bar 13 and the golden note, or the low road under them
ground(106, 153, 10); station(108, 2, -1); lamp(112, 10);
card(6, 116, 10); box(120, 121, 8, 9, '#'); box(122, 123, 6, 9, '#');
bridge(124, 6, -1);
box(132, 142, 4, 5, '#'); card(13, 137, 4); things.gold = { x: 141 * T + 8, y: 4 * T, got: false };
card(2, 128, 10); card(8, 146, 10);
// the climb back (Veesh 2026-12-08: drop off the high road and you were stuck under the
// ramparts with bar 13 up there): a low bridge up the far end. Bars 10 and 14 (you hold
// them by now) open on D5, a stone level with the ramparts' foot; or Kinny holds one.
bridge(143, 9);
for (const x of [114, 118, 121, 126, 130, 134, 139, 143, 149]) drop(x, x >= 132 && x <= 140 ? 2 : x === 121 ? 6 : 8);
station(151, 2, 1);
// 4 · the tower: a stair up the tower, a bridge off its top, the last cards
ground(162, 203, 10); station(164, 3, -1); lamp(168, 10);
box(172, 174, 8, 9, '#'); card(4, 173, 8); box(175, 177, 6, 9, '#'); box(178, 180, 4, 9, '#'); card(11, 179, 4);
bridge(181, 8); box(189, 190, 8, 9, '#'); box(191, 192, 6, 9, '#'); card(16, 185, 3);
card(15, 196, 10);
for (const x of [170, 174, 177, 183, 187, 190, 194, 198]) drop(x, x >= 181 && x <= 188 ? 3 : x >= 175 && x <= 180 ? 2 : 8);
station(201, 3, 1);
// 5 · the gate, up the song (Veesh 2026-12-08): the whole tune, in order, as two bridges, up
// the low one to the ledge, back along the high one to the gate on the top ledge
ground(212, 231, 10); lamp(216, 10);
bridge(215, 9); box(223, 224, 6, 9, '#'); box(225, 231, 0, 9, '#');
bridge(215, 5, -1); box(213, 214, 3, 4, '#');
const GATE = 213;
box(GATE, GATE, 1, 2, 'G');
const atGate = () => P.x < (GATE + 1) * T + 4 && P.y <= 3 * T + 1;
for (const x of [41, 50, 97, 106, 153, 162, 203, 212]) box(x, x, 0, 9, '#');
const solidCh = ch => ch === '#' || ch === 'a' || ch === 'S' || ch === 'G' && !game.open;
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0 || y >= ROWS) return ' '; return map[y][x]; }
const quarterOf = x => QUARTERS.findIndex(([a, b]) => x >= a * T - 8 * T && x <= (b + 4) * T);
// where a ride from a station lands you
const arrival = st => { const to = STATIONS.find(s => s.q === st.q + st.dir && s.dir === -st.dir); return to ? { x: to.x + st.dir * 3 * T, y: 10 * T } : { x: 214 * T, y: 10 * T }; };

// ---------- the rides ----------
// The bass of each bar (the triangle's notes), for the lower lane.
const BASSN = (() => {
  const sec = OY.split('[triangle]')[1].split('[')[0];
  const bars = sec.split('\n').map(l => l.split(';')[0]).join(' ').split('|').map(b => b.trim()).filter(b => b);
  const NOTE = { c: 0, d: 2, e: 4, f: 5, g: 7, a: 9, b: 11 };
  return bars.slice(0, NBARS).map(b => { const out = []; let oct = 2, at = 0;
    for (const tok of b.match(/o\d|[a-gr][+-]?\d*\.?/g) || []) { if (tok[0] === 'o') { oct = +tok[1]; continue; }
      const m = tok.match(/([a-gr])([+-]?)(\d*)(\.?)/); let len = 8 / (+m[3] || 4); if (m[4]) len *= 1.5;
      if (m[1] !== 'r') out.push({ at, len, p: 12 * (oct + 1) + NOTE[m[1]] }); at += len; }
    return out; });
})();
// a bar's melody as stones: runs of one note (an eighth = 1)
const MELN = MEL.map(m => { const out = []; m.cells.forEach((p, i) => { if (p === null) return; if (m.starts[i] || !out.length || out[out.length - 1].p !== p) out.push({ at: i, len: 1, p }); else out[out.length - 1].len++; }); return out; });
const RE = 16, LANTERN = 120, LANE_BASS = 196, melY = p => 152 - (p - 57) * 2.8;
let R = null;   // the ride under way
function startRide(st) {
  const need = st.dir > 0 ? 4 * (st.q + 1) : 4 * st.q, from = need - 4;
  const road = order.slice(from, need);
  if (held) held = 0;
  // the band: your loop from the ride's first bar, at the next bar line
  if (road.length) { const rot = order.slice(from).concat(order.slice(0, from)); fake.pending = { order: rot, at: Math.floor(fakeT * BPM / 240) + 1 }; if (band) try { band.set_loop(sliceSong(OY, rot), Uint32Array.from(rot)); } catch (e) { showErr(e); } }
  // when the band's next bar line is heard: from the engine's own clock (it runs ahead of the speaker)
  const h = heard(); let wait = h.bpb - h.beat;
  if (band && clk && ctx) wait = (clk.bpb - clk.beat) + Math.max(0, clk.end - ctx.currentTime) * clk.bpm / 60;
  const stones = [];
  road.forEach((n, k) => { for (const s of MELN[n - 1]) stones.push({ b: k * 4 + s.at / 2, len: s.len, y: melY(s.p), bar: n });
    for (const s of BASSN[n - 1]) stones.push({ b: k * 4 + s.at / 2, len: s.len, y: LANE_BASS, bar: n, bass: true }); });
  const first = stones.filter(s => !s.bass && s.b < 1).reduce((m, s) => Math.min(m, s.y), 999);
  const startY = Math.min(160, Math.max(124, first + 40));
  R = { st, need, road, beat: -wait, stones, startY, len: 16, to: arrival(st), P: { u: 64, y: startY, vy: 0, ground: true, jh: false }, t: 0, fell: 0 };
  say(road.length < 4 ? (road.length ? 'Only ' + order.length + ' bars... will it reach?' : 'We have no road!') : st.dir > 0 ? 'Ride the tune!' : 'Back we go!', 1.6);
}
// a stone's span in ride space (u grows the way you ride)
const ru = b => LANTERN + (b - R.beat) * RE * 2;
function rideFloor(u, y0, y1) {
  let best = null;
  const startEnd = ru(0), endStart = ru(R.len);
  const plats = [[-1e4, startEnd, R.startY], [endStart, 1e5, 160], [endStart, 1e5, LANE_BASS]];
  for (const [a, b, y] of plats) if (u > a - 4 && u < b + 4 && y0 <= y + 1 && y1 >= y && (best === null || y < best)) best = y;
  for (const s of R.stones) { const a = ru(s.b), b = a + s.len * RE - 2; if (u > a - 4 && u < b + 4 && y0 <= s.y + 1 && y1 >= s.y && (best === null || s.y < best)) best = s.y; }
  return best;
}
function updateRide(dt) {
  const Q = R.P, fwd = R.st.dir > 0 ? keys.r : keys.l, back = R.st.dir > 0 ? keys.l : keys.r;
  const scroll = RE * 2 * BPM / 60 * dt;
  R.beat += BPM / 60 * dt; R.t += dt; game.timer += dt;
  if (R.done) { R.done -= dt; if (R.done <= 0) endRide(true); return; }
  if (R.fell) { R.fell -= dt; if (R.fell <= 0) endRide(false); return; }
  if (keys.j && !Q.jh && Q.ground) { Q.vy = -300; Q.ground = false; }
  Q.jh = keys.j; if (!keys.j && Q.vy < -120) Q.vy = -120;
  Q.vy = Math.min(Q.vy + 900 * dt, 420);
  const y0 = Q.y, y1 = Q.y + Q.vy * dt;
  if (Q.ground) Q.u -= scroll;
  Q.u = Math.max(6, Math.min(W - 6, Q.u + ((fwd ? 92 : 0) - (back ? 92 : 0)) * dt));
  // a grounded latke steps up onto a stone a note or two higher, like a stair
  const f = Q.vy >= 0 ? rideFloor(Q.u, y0 - (Q.ground ? 7 : 0), y1) : null;
  if (f !== null) { Q.y = f; Q.vy = 0; Q.ground = true; } else { Q.y = y1; Q.ground = false; }
  P.walk += (fwd || back) && Q.ground ? dt * 10 : 0;
  if (Q.ground && Q.u > ru(R.len) + 4) { R.done = 0.6; bandHit(); say(R.st.dir > 0 ? (R.st.q === 3 ? 'Shaar Yafo!' : 'We made it!') : 'Home again!', 1.4); }
  if (Q.y > H + 16) { R.fell = 0.8; game.deaths++; game.why = 'ride ' + R.st.q + ' road ' + R.road.length + '/4';
    say(R.road.length < 4 ? 'The road ran out! Find more bars.' : 'Oops! Again!', 2.2); flash = 0.3; }
}
function endRide(ok) {
  const st = R.st; R = null;
  const to = ok ? arrival(st) : { x: st.x - st.dir * 3 * T, y: 10 * T };
  P.x = to.x; P.y = to.y; P.vx = 0; P.vy = 0; P.on = null; P.face = ok ? st.dir : -st.dir;
  if (ok) check = { x: P.x, y: P.y };
  K.trail = []; K.x = P.x - P.face * 14; K.y = P.y;
  cam = camFor(P.x);
  newLoop();
}
function camFor(x) {
  const q = QUARTERS[Math.max(0, quarterOf(x))];
  return Math.max(q[0] * T - 2 * T, Math.min((q[1] + 2) * T - W, x - W / 2));
}

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, drops: 0, timer: 0, gold: false, shout: false, open: false };
const P = { x: 3 * T + 8, y: 10 * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, cHeld: false, on: null };
const K = { x: KINNY_HOME.x, y: KINNY_HOME.y, found: false, trail: [], say: '', sayT: 0, bob: 0, face: -1 };
let check = { x: P.x, y: P.y }, cam = 0, flash = 0, parts = [], winT = 0, heat = 0, now = { song: 0, beat: 0 };
function say(text, secs = 2.2) { K.say = text; K.sayT = secs; }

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
// a note stone under (x, y): [bridge, cell, top]
function stoneAt(x, y0, y1) {
  for (const br of bridges) {
    const i = Math.floor((x - br.x) / T);
    if (i < 0 || i > 7 || br.cells[i] === null) continue;
    const top = rowOf(br, br.cells[i]) * T;
    if (y0 <= top + 0.5 && y1 >= top) return [br, i, top];
  }
  return null;
}
function die(why = 'restart') {
  game.deaths++; game.why = why + ' at ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1);
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: Math.min(P.y, ROWS * T) - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#9ac0ff' : '#d9a441' });
  P.x = check.x; P.y = check.y; P.vx = 0; P.vy = 0; P.on = null;
  K.trail = []; if (K.found) { K.x = P.x - 14; K.y = P.y; }
  flash = 0.3;
  if (why !== 'restart') say(['Off the beat! Again!', 'Wait for a good bar!', 'Hold me on a high one!'][game.deaths % 3], 2);
}

function update(dt) {
  game.t += dt; fakeT += dt;
  if (game.state === 'title') return;
  const h = heard();
  now = h;
  updateBridges(h);
  if (R && game.state === 'play') { updateRide(dt); updateParts(dt); flash = Math.max(0, flash - dt); K.sayT -= dt; return; }
  if (game.state === 'won') { winT += dt; updateParts(dt); updateKinny(dt); return; }
  game.timer += dt;
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = 108, acc = P.ground ? 900 : 620;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; P.on = null; }
  if (!keys.j && P.vy < -120) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  if (keys.c && !P.cHeld && game.state === 'play') toggleHold();
  P.cHeld = keys.c;
  // standing on a stone: it carries you up or down with the tune (and drops you on a rest)
  if (P.on) {
    const [br, i] = P.on, j = Math.floor((P.x - br.x) / T);
    if (j === i && br.cells[i] !== null) { const top = rowOf(br, br.cells[i]) * T; if (top < P.y) P.y = top; }
  }
  if (collides(P.x, P.y, P.w, P.h)) {
    for (const [ox, oy] of [[0, -T], [-4, 0], [4, 0], [-8, 0], [8, 0], [0, -2 * T]]) if (!collides(P.x + ox, P.y + oy, P.w, P.h)) { P.x += ox; P.y += oy; break; }
  }
  const nx = P.x + P.vx * dt;
  if (!collides(nx, P.y, P.w, P.h)) P.x = nx; else P.vx = 0;
  const ny = P.y + P.vy * dt;
  P.ground = false; P.on = null;
  if (P.vy >= 0) {
    let landed = null;
    for (const ex of [P.x - P.w / 2 + 0.01, P.x, P.x + P.w / 2 - 0.01]) {
      const ty = Math.floor(ny / T), ch = tileAt(ex, ny);
      if (solidCh(ch)) landed = landed === null ? ty * T : Math.min(landed, ty * T);
    }
    for (const ex of [P.x - 4, P.x + 4]) {
      const s = stoneAt(ex, P.y, ny);
      if (s && (landed === null || s[2] <= landed)) { landed = s[2]; P.on = [s[0], s[1]]; }
    }
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; if (tileAt(P.x, landed + 1) === 'a') { P.vy = -430; P.ground = false; P.awning = game.t; } }
    else { P.y = ny; P.on = null; }
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  if (game.state === 'play' && P.y > ROWS * T + 20) return die('fell');

  updateKinny(dt);
  // pickups
  for (const c of things.cards) if (!c.got && Math.abs(c.x - P.x) < 11 && Math.abs(c.y - 8 - (P.y - 6)) < 13) collect(c);
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; pop(d.x, d.y, '#ffd36b'); }
  const G = things.gold;
  if (G && !G.got && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - 6 - (P.y - 6)) < 12) { G.got = true; game.gold = true; bandHit(); say('The golden note!', 2); for (let i = 0; i < 16; i++) parts.push({ x: G.x, y: G.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .8, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 14 && Math.abs(l.y - P.y) < 24 && check.x !== l.x) { check = { x: l.x, y: l.y }; l.flare = game.t; }
  if (game.open && atGate() && game.state === 'play') win();
  for (const st of STATIONS) if (game.state === 'play' && P.ground && Math.abs(P.y - 10 * T) < 2 && (st.dir > 0 ? P.x > st.x + 2 && P.x < st.x + 2 * T : P.x < st.x - 2 && P.x > st.x - 2 * T)) { startRide(st); break; }
  const nh = Math.min(8, Math.floor(order.length / 2));
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  cam += (camFor(P.x + P.face * 30) - cam) * Math.min(1, dt * 5);
  updateParts(dt);
  flash = Math.max(0, flash - dt);
}
function collect(c) {
  c.got = true;
  for (const o of things.cards) if (o.n === c.n) o.got = true;   // its twin on the other road too
  if (order.includes(c.n)) return;
  order.push(c.n); held = 0;
  for (let i = 0; i < 10; i++) parts.push({ x: c.x, y: c.y - 8, vx: (Math.random() - .5) * 90, vy: -40 - Math.random() * 80, t: .6, c: i % 2 ? '#fff3c0' : '#9ac0ff' });
  if (order.length === NBARS) {
    // all sixteen: the tune the right way round, and the gate
    order = [...Array(NBARS).keys()].map(i => i + 1); game.open = true; bandHit();
    newLoop(); if (band) band.shout(); game.shout = true;
    say('All sixteen! The RIGHT order! To Shaar Yafo!', 3);
    for (let y = 3; y <= 6; y++) for (let i = 0; i < 6; i++) parts.push({ x: P.x, y: y * T + 8, vx: (Math.random() - .5) * 80, vy: -Math.random() * 80, t: .7, c: '#ffd84a' });
    return;
  }
  newLoop();
  if (K.found && order.length === 1) say('Bar ' + c.n + '! Hear it? That\'s all we have.', 2.6);
  else if (K.found && order.length > 1 && order[order.length - 1] < order[order.length - 2] && K.sayT < 0) say(['Bar ' + c.n + ' after ' + order[order.length - 2] + '? Sure, why not!', 'Out of order! I love it!', 'That\'s not how it goes...'][order.length % 3], 2);
}
function toggleHold() {
  if (!K.found) return;
  if (held) { held = 0; say('Let it go!', 1); }
  else if (now.song) { held = now.song; say('Holding bar ' + held + '!', 1.4); }
  else { say('Nothing to hold yet!', 1.2); return; }
  newLoop();
}
function win() {
  game.state = 'won'; winT = 0; bandHit(); if (band) band.end();
  say('Al hanissim!', 3);
  for (let i = 0; i < 30; i++) parts.push({ x: GATE * T + 8, y: 2 * T, vx: (Math.random() - .5) * 140, vy: -60 - Math.random() * 120, t: 1.2, c: i % 2 ? '#ffd84a' : '#9ac0ff' });
}
function updateBridges(h) {
  // write the sounding bar's eighth into every bridge
  const e = Math.min(7, Math.floor(h.beat * 2)), m = h.song ? MEL[h.song - 1] : null;
  const key = h.bar * 8 + e;
  for (const br of bridges) {
    if (br.lastKey === key) continue;
    br.lastKey = key;
    const p = m ? m.cells[e] : null, i = br.dir > 0 ? e : 7 - e;
    if (br.cells[i] !== p || (m && m.starts[e])) br.fresh[i] = game.t;
    br.cells[i] = p;
  }
}
function updateKinny(dt) {
  K.bob += dt; K.sayT -= dt;
  if (!K.found) { if (Math.abs(P.x - K.x) < 30 && game.state === 'play') { K.found = true; bandHit(); say('I\'m Kinny! The tune\'s in pieces. Find the bars!', 2.8); setTimeout(() => { if (K.sayT < 0.2) say('Space: I hold the bar we\'re on.', 2.6); }, 3000); } return; }
  K.trail.push({ x: P.x, y: P.y });
  if (K.trail.length > 600) K.trail.shift();
  const lag = 26, tgt = K.trail.length > lag ? K.trail[K.trail.length - lag] : K.trail[0];
  const nx = K.x + (tgt.x - P.face * 14 - K.x) * Math.min(1, dt * 6);
  if (Math.abs(nx - K.x) > 0.2) K.face = Math.sign(nx - K.x);
  K.x = nx; K.y += (tgt.y - K.y) * Math.min(1, dt * 6);
}
function pop(x, y, c) { for (let i = 0; i < 5; i++) parts.push({ x, y, vx: (Math.random() - .5) * 50, vy: -30 - Math.random() * 40, t: .4, c }); }
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
const STARS = Array.from({ length: 90 }, (_, i) => [(i * 137) % (COLS * T), (i * 53) % (6 * T), i % 3]);
function drawCard(x, y, n, t, s = 1) {
  const bob = Math.sin(t * 3 + x) * 1.5;
  g.save(); g.translate(Math.round(x), Math.round(y - 9 + bob)); g.scale(s, s);
  g.fillStyle = 'rgba(160,200,255,.25)'; g.beginPath(); g.arc(0, 0, 11, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#fff6e0'; g.fillRect(-7, -8, 14, 15);
  g.fillStyle = '#8a7a60'; for (let i = 0; i < 5; i++) g.fillRect(-7, -6 + i * 3, 14, 1);
  g.fillStyle = '#1a1020'; g.fillRect(6, -8, 1, 15);
  g.fillStyle = '#2a3a8a'; g.font = '8px "Press Start 2P"'; const s2 = '' + n; g.fillText(s2, -g.measureText(s2).width / 2, 4);
  g.restore();
}
function drawKinny(x, y, t, face, playing) {
  // a little lyre: two horns, a crossbar, strings that shiver when the band holds
  g.save(); g.translate(Math.round(x), Math.round(y)); if (face < 0) g.scale(-1, 1);
  g.fillStyle = '#a8742a'; g.fillRect(-7, -4, 14, 4);
  g.fillRect(-7, -18, 3, 15); g.fillRect(4, -18, 3, 15); g.fillRect(-8, -19, 4, 3); g.fillRect(4, -19, 4, 3);
  g.fillStyle = '#c89a40'; g.fillRect(-6, -17, 12, 2);
  g.fillStyle = '#fff3c0'; for (let i = 0; i < 4; i++) g.fillRect(-4 + i * 2.6 + (playing ? Math.sin(t * 40 + i) * 0.6 : 0), -15, 1, 11);
  g.fillStyle = '#1a1020'; g.fillRect(-3, -2, 1, 1); g.fillRect(2, -2, 1, 1);
  g.restore();
}
function draw() {
  if (R) return drawRide();
  const t = game.t, cx = Math.round(cam);
  const sky = g.createLinearGradient(0, 0, 0, H); sky.addColorStop(0, '#0e1236'); sky.addColorStop(1, '#2a2a5a');
  g.fillStyle = sky; g.fillRect(0, 0, W, H);
  g.save(); g.translate(-cx, 0);
  for (const [x, y, k] of STARS) { if (x < cx || x > cx + W) continue; g.fillStyle = (Math.sin(t * 2 + x) > 0.6 && k) ? '#fff' : '#9aa0d0'; g.fillRect(x, y, 1, 1); }
  // a staff across the sky, drawn at half speed
  g.strokeStyle = 'rgba(180,190,255,.13)'; for (let i = 0; i < 5; i++) { g.beginPath(); g.moveTo(cx, 30 + i * 6); g.lineTo(cx + W, 30 + i * 6); g.stroke(); }
  // the old city behind (domes, towers, lit windows with menorahs)
  g.fillStyle = '#1c1e40';
  for (let i = -1; i < 14; i++) { const bx = Math.floor(cx * 0.5 / 70) * 70 + i * 70 + cx * 0.5, hh = 60 + ((i * 37) % 5) * 12; g.fillRect(bx, 10 * T - hh, 52, hh); if (i % 3 === 0) { g.beginPath(); g.arc(bx + 26, 10 * T - hh, 18, Math.PI, 0); g.fill(); } g.fillStyle = '#ffcf6a'; if (i % 2) g.fillRect(bx + 10, 10 * T - hh + 16, 4, 6); g.fillStyle = '#1c1e40'; }
  // tiles
  const x0 = Math.max(0, Math.floor(cx / T)), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T;
    if (ch === ' ') continue;
    if (ch === '#' || ch === 'f') {
      const top = y > 0 && map[y - 1][x] !== '#' && map[y - 1][x] !== 'f';
      g.fillStyle = '#c8b48a'; g.fillRect(px, py, T, T);
      g.fillStyle = '#a8946a'; g.fillRect(px, py + 7, T, 1); g.fillRect(px + ((y % 2) ? 4 : 11), py, 1, 7); g.fillRect(px + ((y % 2) ? 11 : 4), py + 8, 1, 8);
      if (top) { g.fillStyle = '#e0d0a8'; g.fillRect(px, py, T, 2); }
      if (ch === 'f') { g.fillStyle = 'rgba(0,0,0,.1)'; g.fillRect(px + 2, py + 4, 12, 1); }
    } else if (ch === 'S') {
      // a scroll laid on the roof: parchment over a wooden roller
      g.fillStyle = '#7a4a1a'; g.fillRect(px, py, T, T); g.fillStyle = '#f3e2b8'; g.fillRect(px, py, T, 5);
      g.fillStyle = '#b89a60'; for (let i = 0; i < 3; i++) g.fillRect(px + 2 + i * 5, py + 2, 3, 1);
      g.fillStyle = '#5a3210'; g.fillRect(px, py + 5, T, 2);
    } else if (ch === 'a') {
      // a shuk awning: stripes that bounce
      for (let i = 0; i < 4; i++) { g.fillStyle = i % 2 ? '#f6eee8' : '#d8443a'; g.fillRect(px + i * 4, py + 2, 4, 6); }
      g.fillStyle = '#7a2a20'; g.fillRect(px, py + 8, T, 1); g.fillStyle = '#6a5a4a'; g.fillRect(px + 7, py + 9, 2, 7);
    } else if (ch === 'G') {
      if (!game.open) { g.fillStyle = '#8a6a2a'; g.fillRect(px, py, T, T); g.fillStyle = '#c89a40'; g.fillRect(px + 3, py, 2, T); g.fillRect(px + 10, py, 2, T); }
      else { g.fillStyle = '#ffe9a0'; g.fillRect(px, py, T, T); }
    }
  }
  // the gate's menorah, lit by the bars you hold
  { const mx = 228 * T, my = 3.2 * T; g.fillStyle = '#c89a40'; g.fillRect(mx - 1, my, 3, 2 * T); g.fillRect(mx - 30, my + 2, 61, 2);
    for (let i = 0; i < 9; i++) { const lx = mx - 28 + i * 7; g.fillRect(lx, my - 4, 2, 6); if (game.open || i === 4) { g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(lx + 1, my - 7, 1.5, 3 + Math.sin(t * 9 + i), 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#c89a40'; } } }
  // the note bridges
  for (const br of bridges) {
    g.fillStyle = 'rgba(150,180,255,.12)'; g.fillRect(br.x, (br.base - 4) * T - 4, 8 * T, 5 * T + 4);
    const playE = Math.min(7, Math.floor(now.beat * 2));
    for (let i = 0; i < 8; i++) {
      const p = br.cells[i]; if (p === null) continue;
      const top = rowOf(br, p) * T, px = br.x + i * T, f = Math.max(0, 1 - (t - br.fresh[i]) * 4);
      g.fillStyle = f > 0 ? `rgb(${200 + 55 * f},${220 + 35 * f},255)` : '#a8c0ff'; g.fillRect(px + 1, top, T - 2, 5);
      g.fillStyle = '#5a70c0'; g.fillRect(px + 1, top + 5, T - 2, 2);
      g.fillStyle = '#1a2050'; g.beginPath(); g.ellipse(px + 8, top - 3, 3, 2.2, -0.4, 0, Math.PI * 2); g.fill();   // the notehead
      if (i === (br.dir > 0 ? playE : 7 - playE) && now.song) { g.fillStyle = 'rgba(255,255,255,.5)'; g.fillRect(px, top - 8, T, 2); }
    }
  }
  const G = things.gold; if (!G.got) { g.fillStyle = '#ffd700'; g.beginPath(); g.ellipse(G.x, G.y - 7 + Math.sin(t * 4), 4, 3, -0.4, 0, Math.PI * 2); g.fill(); g.fillRect(G.x + 3, G.y - 18, 1, 11); }
  for (const l of things.lamps) {
    const on = check.x === l.x, fl = Math.max(0, 1 - (t - (l.flare ?? -9)) * 2);
    g.fillStyle = '#3a3a4a'; g.fillRect(l.x - 1, l.y - 20, 2, 20); g.fillStyle = on ? '#ffd36b' : '#5a5a6a'; g.fillRect(l.x - 3, l.y - 25 - fl * 2, 6, 5);
  }
  for (const st of STATIONS) {
    const to = st.q + st.dir, name = QUARTERS[to][2].replace('THE ', ''), bars = 4 * Math.max(st.q + 1, to);
    const sx = st.x + 8, have = Math.min(order.length, bars), ok = order.length >= bars;
    g.fillStyle = '#5a3a1a'; g.fillRect(sx - 1, 10 * T - 34, 2, 34);
    g.font = '8px "Press Start 2P"'; const l1 = (st.dir > 0 ? '' : '< ') + name + (st.dir > 0 ? ' >' : ''), l2 = st.dir > 0 ? have + '/' + bars + ' BARS' : '';
    const w = Math.max(g.measureText(l1).width, g.measureText(l2).width) + 8;
    g.fillStyle = '#2a1a3a'; g.fillRect(sx - w / 2, 10 * T - 58, w, l2 ? 26 : 14); g.strokeStyle = ok || st.dir < 0 ? '#ffd84a' : '#8a7a9a'; g.strokeRect(sx - w / 2 + .5, 10 * T - 57.5, w - 1, (l2 ? 26 : 14) - 1);
    g.fillStyle = '#f6eee8'; g.fillText(l1, sx - g.measureText(l1).width / 2, 10 * T - 47);
    if (l2) { g.fillStyle = ok ? '#ffd84a' : '#ff9b8a'; g.fillText(l2, sx - g.measureText(l2).width / 2, 10 * T - 35); }
  }
  for (const d of things.drops) if (!d.got) { const yy = d.y + Math.sin(t * 3 + d.x) * 1.5, x = d.x; g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill(); }
  for (const c of things.cards) if (!c.got) drawCard(c.x, c.y, c.n, t);
  if (!K.found) { drawKinny(K.x, K.y, t, 1, false); g.fillStyle = '#fff'; g.font = '8px "Press Start 2P"'; g.fillText('?', K.x - 3, K.y - 24 - Math.abs(Math.sin(t * 3)) * 3); }
  else drawKinny(K.x, K.y - Math.abs(Math.sin(K.bob * 6)) * 1.5, t, K.face, !!held);
  if (game.state !== 'title' && !(game.state === 'won' && atGate())) {
    const lx = Math.round(P.x - 8), ly = Math.round(P.y - 11);
    g.fillStyle = '#6e3f0f'; const ph = Math.sin(P.walk);
    if (P.ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save(); if (P.face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    const squash = P.ground ? 0 : (P.vy < 0 ? -1 : 1);
    g.drawImage(Math.floor(t * 0.7) % 6 === 0 && (t * 0.7) % 1 < 0.15 ? LATKE_BLINK : LATKE, lx, ly - 1 - squash, 16, 11 + squash);
    g.restore();
  }
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  g.restore();
  if (flash > 0) { g.fillStyle = `rgba(120,160,255,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  bubs = [];
  if (K.sayT > 0 && K.say && K.found) bubble(K.say, K.x - cx, K.y - 24);
  // HUD: the loop as it stands, in your order, the bar playing lit
  g.font = '8px "Press Start 2P"';
  if (game.state === 'play' || game.state === 'won') {
    const list = order, w = Math.min(22, (W - 60) / NBARS);
    for (let i = 0; i < NBARS; i++) {
      const x = 6 + i * w, b = list[i];
      g.fillStyle = b && b === now.song && (list.indexOf(now.song) === i) ? '#ffd84a' : b ? '#fff6e0' : 'rgba(255,255,255,.12)'; g.fillRect(x, 6, w - 3, 12);
      if (b) { g.fillStyle = '#2a3a8a'; const s = '' + b; g.fillText(s, x + (w - 3 - g.measureText(s).width) / 2 + 0.5, 16); }
    }
    if (held) { g.fillStyle = '#ffd84a'; g.fillText('HOLD', 6, 30); }
    g.fillStyle = '#f2cf6e'; const s = '•' + game.drops + (game.deaths ? ' ✕' + game.deaths : ''); g.fillText(s, W - 6 - g.measureText(s).width, 16);
  }
  if (game.state === 'title') cardBox(['AL HANISSIM', '(ride the scroll)', '', 'The tune is in pieces.', 'You hear only the bars you find,', 'in the order you find them,', 'and they are the road out.', '← → run   ↑ jump', 'Space: Kinny holds the bar', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1.2) cardBox(['AL HANISSIM!', '', 'All sixteen bars, in order at last,', 'and you climbed them to Shaar Yafo.', 'oil drops ' + game.drops + '   falls ' + game.deaths, game.gold ? 'and the GOLDEN NOTE!' : 'a golden note hides under a tile...', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 3 ? 'tap to play again' : '']);
}
// ---------- drawing the ride ----------
// You ride left to right (or right to left going back): ride space `u` is screen x, mirrored back.
function drawRide() {
  const t = game.t, Q = R.P, sx = u => R.st.dir > 0 ? u : W - u;
  const sky = g.createLinearGradient(0, 0, 0, H); sky.addColorStop(0, '#0c1030'); sky.addColorStop(1, '#3a2a5a');
  g.fillStyle = sky; g.fillRect(0, 0, W, H);
  for (const [x, y, k] of STARS) { const xx = ((x - R.beat * 6 * R.st.dir) % W + W) % W; g.fillStyle = (Math.sin(t * 2 + x) > 0.6 && k) ? '#fff' : '#9aa0d0'; g.fillRect(xx, y * 0.8, 1, 1); }
  // the city far below, sliding by slowly
  g.fillStyle = '#1a1a3c';
  for (let i = -1; i < 9; i++) { const bx = ((i * 60 - R.beat * 14 * R.st.dir) % 540 + 540) % 540 - 60, hh = 18 + ((i * 37) % 5) * 7; g.fillRect(bx, H - hh, 44, hh); if (i % 3 === 0) { g.beginPath(); g.arc(bx + 22, H - hh, 12, Math.PI, 0); g.fill(); } }
  // the staff the road is written on
  g.strokeStyle = 'rgba(180,190,255,.08)'; for (let i = 0; i < 5; i++) { const y = 104 + i * 12; g.beginPath(); g.moveTo(0, y); g.lineTo(W, y); g.stroke(); }
  // bar lines and numbers
  g.font = '8px "Press Start 2P"';
  for (let k = 0; k <= 4; k++) {
    const u = ru(k * 4); if (u < -40 || u > W + 40) continue;
    g.fillStyle = 'rgba(255,240,200,.18)'; g.fillRect(sx(u), 88, 1, 116);
    if (k < 4) { const n = R.road[k], c = n ? '' + n : '?', lit = R.beat >= k * 4 && R.beat < k * 4 + 4;
      g.fillStyle = n ? (lit ? '#ffd84a' : '#fff6e0') : '#ff9b8a'; const cu = ru(k * 4 + 2); g.fillText(c, sx(cu) - g.measureText(c).width / 2, 80); }
  }
  // the lantern line: notes sound as they cross it
  g.fillStyle = 'rgba(255,216,74,.10)'; g.fillRect(sx(LANTERN) - 3, 86, 6, 124);
  g.fillStyle = '#ffd84a'; g.fillRect(sx(LANTERN) - 2, 82, 4, 5);
  // the start roof and the far roof (a street ledge under it for the bass lane)
  const roof = (a, b, y) => { const x0 = Math.min(sx(a), sx(b)), x1 = Math.max(sx(a), sx(b)); if (x1 < 0 || x0 > W) return;
    g.fillStyle = '#c8b48a'; g.fillRect(x0, y, x1 - x0, H - y); g.fillStyle = '#e0d0a8'; g.fillRect(x0, y, x1 - x0, 2); g.fillStyle = '#a8946a';
    for (let yy = y + 8; yy < H; yy += 8) g.fillRect(x0, yy, x1 - x0, 1); };
  roof(-20, ru(0), R.startY);
  { const e = ru(R.len); if (e < W + 20) { roof(e, W + 400, 160); const x0 = Math.min(sx(e), sx(W + 400)), x1 = Math.max(sx(e), sx(W + 400));
      g.fillStyle = '#2a1a2a'; const dx = R.st.dir > 0 ? x0 + 4 : x1 - 28; g.fillRect(Math.max(x0, dx), 172, 24, LANE_BASS - 172);   // a doorway for the bass road
      g.fillStyle = '#8a6a4a'; g.fillRect(x0, LANE_BASS, x1 - x0, 3);
      const name = QUARTERS[R.st.q + R.st.dir][2]; g.fillStyle = '#ffd84a'; g.fillText(name, Math.max(4, Math.min(W - 4 - g.measureText(name).width, (x0 + x1) / 2 - g.measureText(name).width / 2 + (R.st.dir > 0 ? -60 : 60))), 150); } }
  // where the road runs out: a torn scroll edge
  if (R.road.length < 4) { const e = ru(R.road.length * 4); if (e > -20 && e < W + 20) { g.fillStyle = '#f3e2b8'; for (let i = 0; i < 10; i++) g.fillRect(sx(e) - 2 + (i % 2) * 3 * R.st.dir, 100 + i * 10, 3, 6);
      g.fillStyle = '#ff9b8a'; const s = 'NO MORE BARS'; g.fillText(s, sx(e + 70) - g.measureText(s).width / 2, 132); } }
  // the stones: melody up top (pitch is height), bass below
  for (const s of R.stones) {
    const a = ru(s.b), b = a + s.len * RE - 2; if (b < -10 || a > W + 10) continue;
    const x0 = Math.min(sx(a), sx(b)), w = Math.abs(b - a), past = a < LANTERN;
    if (s.bass) { g.fillStyle = past ? '#a07ad0' : '#6a4a9a'; g.fillRect(x0, s.y, w, 5); g.fillStyle = '#3a2a5a'; g.fillRect(x0, s.y + 5, w, 2); }
    else { g.fillStyle = past ? '#e8f0ff' : '#a8c0ff'; g.fillRect(x0, s.y, w, 5); g.fillStyle = '#5a70c0'; g.fillRect(x0, s.y + 5, w, 2);
      g.fillStyle = '#1a2050'; g.beginPath(); g.ellipse(x0 + Math.min(8, w / 2), s.y - 3, 3, 2.2, -0.4, 0, Math.PI * 2); g.fill(); }
  }
  // the latke, and Kinny floating behind
  const x = sx(Q.u), face = R.st.dir;
  drawKinny(x - face * 18, Q.y - 6 + Math.sin(t * 5) * 2, t, face, false);
  if (!R.fell || R.fell > 0.6) {
    const lx = Math.round(x - 8), ly = Math.round(Q.y - 11), ph = Math.sin(P.walk);
    g.fillStyle = '#6e3f0f';
    if (Q.ground) { g.fillRect(lx + 4 + Math.round(ph * 1.5), ly + 10, 2, 2); g.fillRect(lx + 10 - Math.round(ph * 1.5), ly + 10, 2, 2); }
    else { g.fillRect(lx + 3, ly + 9, 2, 2); g.fillRect(lx + 11, ly + 9, 2, 2); }
    g.save(); if (face < 0) { g.translate(lx * 2 + 16, 0); g.scale(-1, 1); }
    g.drawImage(LATKE, lx, ly - 1, 16, 11); g.restore();
  }
  for (const p of parts) { g.fillStyle = p.c; g.fillRect(Math.round(p.x), Math.round(p.y), 2, 2); }
  if (flash > 0) { g.fillStyle = `rgba(120,160,255,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  // HUD: the road (your bars for this ride) and where it goes
  g.fillStyle = 'rgba(10,8,30,.7)'; g.fillRect(0, 0, W, 24);
  const head = 'ROAD', to = (R.st.dir > 0 ? 'TO ' : 'BACK TO ') + QUARTERS[R.st.q + R.st.dir][2].replace('THE ', '') + (R.st.dir > 0 ? ' >' : '');
  g.fillStyle = '#a6a8c8'; g.fillText(head, 6, 15);
  for (let k = 0; k < 4; k++) { const n = R.road[k], bx = 44 + k * 24, lit = R.beat >= k * 4 && R.beat < k * 4 + 4;
    g.fillStyle = n ? (lit ? '#ffd84a' : '#fff6e0') : 'rgba(255,155,138,.35)'; g.fillRect(bx, 5, 20, 13);
    if (n) { g.fillStyle = '#2a3a8a'; const s = '' + n; g.fillText(s, bx + (20 - g.measureText(s).width) / 2 + 0.5, 15); } }
  g.fillStyle = '#ffd84a'; g.fillText(to, W - 6 - g.measureText(to).width, 15);
  bubs = [];
  if (K.sayT > 0 && K.say) bubble(K.say, x - face * 18, Q.y - 30);
}
let bubs = [];
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(34, y - 14));
  g.fillStyle = '#fff6ec'; g.fillRect(bx, by, w, 14); if (by + 14 <= y) g.fillRect(Math.round(Math.max(bx + 2, Math.min(bx + w - 6, x))) - 2, by + 14, 4, 3);
  g.fillStyle = '#3a1a10'; g.fillText(text, bx + 5, by + 11);
}
function cardBox(lines) {
  g.fillStyle = 'rgba(14,10,30,.86)'; g.fillRect(36, 18, W - 72, H - 36);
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
window.TEST = { get R() { return R; }, STATIONS, QUARTERS, startRide, ru: b => ru(b), update, draw, keys, die, heard, game, P, K, things, bridges, MEL, map, collect, get order() { return order; }, get held() { return held; }, get now() { return now; }, get check() { return check; }, get cam() { return cam; }, get band() { return band; }, loadBand: async rate => { band = new host.Band(rate, 3, loopText(), loopBars()); }, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
