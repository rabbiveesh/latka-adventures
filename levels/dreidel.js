// I have a little dreidel: the level, mounted by the game's one page (web/latka.js: LATKA.level; `host` is
// what the page lends it: its band class, the audio, events, frames, done()).
LATKA.level('dreidel', {
  css: `
#tl { left: 0; width: 20%; } #tr { left: 20%; width: 20%; } #tc { left: 42%; width: 19%; } #tw { left: 61%; width: 19%; } #tj { right: 0; width: 20%; }
#tc::after { content: 'SPIN'; } #tw::after { content: 'IN'; } #tj::after { content: 'JUMP'; }
#pad { grid-template-columns: 1fr 1fr 1fr 1fr 1.2fr; }
#pad button { font-size: min(13px, 2.6vw); }
`,
  box: `<canvas id="c" width="384" height="224"></canvas>
<div id="touch"><div id="tl"></div><div id="tr"></div><div id="tc"></div><div id="tw"></div><div id="tj"></div></div>
<div id="pad"><button type="button" data-k="l" aria-label="Left">◀</button><button type="button" data-k="r" aria-label="Right">▶</button><button type="button" data-k="c">SPIN</button><button type="button" data-k="d">IN</button><button type="button" data-k="j">JUMP</button></div>`,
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
    band2 = new host.Band(ctx.sampleRate, 5, false, 1);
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
const bandHit = () => { const b = curBand(); if (b) b.hit(); };
// ---------- input ----------
const keys = {};
const KEYMAP = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'j', KeyW: 'j', KeyZ: 'j', Space: 'c', KeyC: 'c', KeyX: 'c', ArrowDown: 'd', KeyS: 'd' };
host.on(window, 'keydown', e => {
  if (KEYMAP[e.code]) { keys[KEYMAP[e.code]] = true; e.preventDefault(); onAny(); }
  if (e.code === 'KeyR' && game.state === 'play') die('restart');
  if (e.code === 'KeyM') muted = !muted;
  if (e.code === 'Enter') onAny();
});
host.on(window, 'keyup', e => { if (KEYMAP[e.code]) keys[KEYMAP[e.code]] = false; });
const touchKeys = { tl: 'l', tr: 'r', tc: 'c', tw: 'd', tj: 'j' };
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
// I Have a Little Dreidel (Veesh 2026-12-05): the hills of Judea, an overworld with caves to go
// into (Down at a cave mouth). The Torah scrolls are hidden in the caves and the Yavanim are hunting
// them: ten scrolls open the Maccabees' hideout at the far end, which is the win. Your buddy is Sov,
// a dreidel (found at the start): Space throws him, he lands and spins, and every Yavan near him
// comes over to watch and bet on the letter, so you can walk straight past them; then he wobbles,
// falls on nun, gimel, hei or shin (gimel: they cheer and watch longer, nun: they're bored sooner)
// and hops back to you. Little dreidels you find are one more throw each. A Yavan who reaches you
// marches you back to the last torch. One cave on the way is Rabbi Shimon bar Yochai's: the band
// goes into Bar Yochai and it says WRONG CAVE.
//   start (Sov) -> a lone Yavan, a guard at cave 1 (teach the spin) -> a ravine -> the wrong cave ->
//   FORK: the tunnel (cave 2: three scrolls, two Yavanim searching) or the high road over the peak
//   (one scroll, a patrol, a crevasse, the golden dreidel under a fake rock) -> the camp: three
//   guards across a ravine (spin Sov on your side and they walk into it, or spin him on theirs and
//   walk through them) -> cave 3 -> a ledge scroll over a patrol -> cave 4 -> the last ravine (a
//   scroll over it) -> Yehuda at the hideout.
const ROWS = 14;
const areas = {};
let A = null, COLS = 0, map = null, things = null, yavanim = null, cur = null;
function area(name, cols, kind) {
  const a = { name, cols, kind, map: Array.from({ length: ROWS }, () => Array(cols).fill(' ')), things: { drops: [], lamps: [], scrolls: [], dreidels: [], doors: [], torches: [], gold: null, outcrops: [] }, yavanim: [] };
  areas[name] = a; cur = a; return a;
}
const set = (x, y, ch) => { if (x >= 0 && x < cur.cols && y >= 0 && y < ROWS) cur.map[y][x] = ch; };
const box = (x0, x1, y0, y1, ch) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, ch); };
const ground = (x0, x1, row) => box(x0, x1, row, ROWS - 1, '#');
const drop = (x, y) => cur.things.drops.push({ x: x * T + 8, y: y * T + 8, got: false });
const lamp = (x, row) => cur.things.lamps.push({ x: x * T + 8, y: row * T });
const scroll = (x, row) => cur.things.scrolls.push({ x: x * T + 8, y: row * T, got: false });
const little = (x, row) => cur.things.dreidels.push({ x: x * T + 8, y: row * T, got: false });
const torch = (x, y) => cur.things.torches.push({ x: x * T + 8, y: y * T + 4 });
// a Yavan on his beat [x0, x1] (columns), standing on `row`
const yavan = (x, x0, x1, row, guard = false) => cur.yavanim.push({ x: x * T + 8, y: row * T, x0: x0 * T + 8, x1: x1 * T + 8, dir: -1, state: 'walk', t: 0, vy: 0, home: x * T + 8, bob: Math.random() * 6, said: 0, guard });
// a door: in the overworld a cave mouth on the floor at row `row`, in a cave the way out
function door(x, row, to, toId, id, label = '') { cur.things.doors.push({ x: x * T + 8, y: row * T, to, toId, id, label }); if (cur.kind === 'over') cur.things.outcrops.push({ x: x * T + 8, y: row * T, label }); }

// --- the overworld ---
area('hills', 146, 'over');
ground(0, 27, 12); box(0, 0, 0, 11, '#');
lamp(2, 12); little(10, 12); drop(5, 11); drop(12, 11);
const SOV_HOME = { x: 7 * T + 8, y: 12 * T };
yavan(17, 13, 20, 12);                                  // a lone one: jump him, or spin Sov
for (const x of [14, 16, 18, 20]) drop(x, 9);
door(25, 12, 'c1', 'in', 'c1');  yavan(23, 22, 23, 12, true);   // cave 1's guard
ground(28, 31, 11);                                     // a step, the first ravine (32-34)
for (const x of [32, 33, 34]) drop(x, 9);
ground(35, 45, 10); lamp(36, 10);
door(41, 10, 'rashbi', 'in', 'rashbi', 'bonfire');      // a warm glow inside...
ground(46, 47, 8); ground(48, 50, 7); little(47, 8);
door(49, 7, 'c2', 'in', 'c2');                          // FORK: the tunnel...
ground(51, 52, 5); ground(53, 58, 3); ground(62, 68, 3); ground(69, 70, 5);   // ...or the high road, a crevasse at 59-61
yavan(56, 53, 58, 3);
scroll(63, 3); for (const x of [54, 56, 60, 66]) drop(x, 1);
box(54, 56, 4, 4, ' '); set(53, 4, 'f');               // a fake rock in the climb's face: walk in instead of jumping
cur.things.gold = { x: 55 * T + 8, y: 5 * T, got: false };
ground(71, 80, 7); door(72, 7, 'c2', 'out', 'c2b'); lamp(76, 7);
for (const x of [74, 78]) drop(x, 5);
// the camp: three guards across a ravine (81-83)
ground(84, 99, 8);
yavan(85, 84, 86, 8, true); yavan(87, 86, 88, 8, true); yavan(89, 88, 90, 8, true);
door(93, 8, 'c3', 'in', 'c3');
for (const x of [82, 87, 89, 96]) drop(x, x === 82 ? 6 : 6);
ground(100, 113, 9); lamp(101, 9); little(100, 9);
box(104, 107, 7, 7, '=');  scroll(106, 7);              // a ledge scroll over a patrol
yavan(109, 103, 112, 9);
door(113, 9, 'c4', 'in', 'c4');
ground(114, 118, 8);                                    // the last ravine (119-121), a scroll over it
scroll(120, 6);
ground(122, 128, 7); ground(129, 145, 6); lamp(130, 6);
box(140, 145, 0, 5, '#'); box(140, 140, 2, 5, 'D');     // the hideout's stone door
const YEHUDA = { x: 136 * T + 8, y: 6 * T, said: 0, sayT: 0, say: '' };
const HIDEOUT = 140;
for (const x of [116, 124, 127, 133]) drop(x, x < 125 ? 5 : 4);

// --- the caves (floor row 12, rock above) ---
function cave(name, cols) { area(name, cols, 'cave'); box(0, cols - 1, 0, 1, '#'); ground(0, cols - 1, 12); box(0, 0, 0, 11, '#'); box(cols - 1, cols - 1, 0, 11, '#'); }
cave('c1', 24);                                         // teach: two scrolls, nobody home
door(2, 12, 'hills', 'c1', 'in'); torch(4, 8); torch(17, 8);
scroll(8, 12); box(11, 13, 10, 11, '#'); scroll(12, 10); little(17, 12);
for (const x of [5, 10, 15, 19]) drop(x, x === 10 ? 8 : 10);
cave('c2', 40);                                         // the tunnel: two Yavanim searching
door(2, 12, 'hills', 'c2', 'in'); door(37, 12, 'hills', 'c2b', 'out'); torch(6, 7); torch(20, 6); torch(33, 7);
scroll(7, 12); little(9, 12); yavan(14, 10, 18, 12);
box(18, 22, 10, 10, '='); scroll(20, 10); yavan(28, 24, 31, 12); scroll(33, 12);
for (const x of [11, 16, 24, 27, 30]) drop(x, 10);
cave('c3', 26);
door(2, 12, 'hills', 'c3', 'in'); torch(6, 7); torch(19, 7);
scroll(9, 12); yavan(16, 12, 19, 12); scroll(17, 12); box(21, 23, 11, 11, '#'); scroll(22, 11);
for (const x of [6, 12, 14, 20]) drop(x, 10);
cave('c4', 26);
door(2, 12, 'hills', 'c4', 'in'); torch(8, 7); torch(20, 7); little(5, 12);
yavan(11, 9, 13, 12); yavan(15, 13, 18, 12); scroll(20, 12); scroll(23, 12);
for (const x of [8, 12, 16, 21]) drop(x, 10);
cave('rashbi', 24);                                     // somebody else's cave
door(2, 12, 'hills', 'rashbi', 'in');
const RASHBI = { x: 15 * T, y: 12 * T, t: 0, seen: false, line: -1 };

const solidCh = ch => ch === '#' || ch === 'D' && !game.open;
function tileAt(px, py) { const x = Math.floor(px / T), y = Math.floor(py / T); if (x < 0 || x >= COLS || y < 0 || y >= ROWS) return ' '; return map[y][x]; }
function useArea(name) { A = areas[name]; COLS = A.cols; map = A.map; things = A.things; yavanim = A.yavanim; }
useArea('hills');

// ---------- the game ----------
const game = { state: 'title', t: 0, deaths: 0, caught: 0, drops: 0, timer: 0, gold: false, shout: false, scrolls: 0, little: 0, open: false, wrong: 0, need: 10 };
const P = { x: 3 * T + 8, y: 12 * T, vx: 0, vy: 0, w: 12, h: 11, ground: false, coyote: 0, buffer: 0, face: 1, jumpHeld: false, walk: 0, hurt: 0, cHeld: false, dHeld: false, cool: 0, doorCool: 0 };
// Sov, the dreidel
const S = { x: SOV_HOME.x, y: SOV_HOME.y, found: false, trail: [], say: '', sayT: 0, bob: 0, face: -1, out: null, area: 'hills' };
let check = { area: 'hills', x: P.x, y: P.y }, cam = 0, flash = 0, fade = 0, parts = [], spins = [], winT = 0, heat = 0, splashT = 0;
function say(text, secs = 2.2) { S.say = text; S.sayT = secs; }
const LETTERS = [{ h: 'נ', n: 'Nun', x: -1.5, cheer: ['Nun! Nothing!', 'Nun... boo.'] }, { h: 'ג', n: 'Gimel', x: 2.5, cheer: ['GIMEL!!', 'Gimel! All of it!'] }, { h: 'ה', n: 'Hei', x: 0, cheer: ['Hei! Half!', 'Hei, hei!'] }, { h: 'ש', n: 'Shin', x: 0, cheer: ['Shin! Put one in!', 'Shin... pay up!'] }];
let rng = 7; const rand = () => (rng = (rng * 16807) % 2147483647) / 2147483647;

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
const overlaps = (x0, x1, y0, y1) => P.x + P.w / 2 > x0 && P.x - P.w / 2 < x1 && P.y > y0 && P.y - P.h < y1;

function goTo(name, x, y) {
  // the area you leave stops while you're away: its Yavanim drop the show (its dreidel's gone)
  // and their chatter, so you never come back to a crowd frozen mid-bet
  if (yavanim) for (const y of yavanim) { if (y.state === 'watch' || y.state === 'react') { y.state = 'return'; y.spin = null; } y.sayT = 0; }
  useArea(name);
  P.x = x; P.y = y; P.vx = 0; P.vy = 0;
  S.trail = []; S.area = name;
  if (S.found && !S.out) { S.x = P.x - 14; S.y = P.y; }
  cam = Math.max(0, Math.min(COLS * T - W, P.x - W / 2));
  const want = name === 'rashbi' ? 1 : 0;
  if (want !== active) { active = want; clk = null; }
}
function die(why = 'restart') {
  game.deaths++; if (why === 'caught') game.caught++;
  game.why = why + ' at ' + A.name + ' ' + (P.x / T).toFixed(1) + ',' + (P.y / T).toFixed(1);
  for (let i = 0; i < 18; i++) parts.push({ x: P.x, y: P.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 160, t: .8, c: i % 2 ? '#c8a060' : '#d9a441' });
  spins = spins.filter(s => s.area !== A.name || !s.sov); S.out = null;
  goTo(check.area, check.x, check.y); P.hurt = 0;
  flash = 0.3;
  if (why === 'caught') say(['Caught! Back to the torch.', 'Next time, spin me!', 'Oy. Again!'][game.caught % 3], 1.8);
  else if (why !== 'restart') say(['Whoa! Mind the drop!', 'Down the ravine!', 'Again!'][game.deaths % 3], 1.8);
}

function update(dt) {
  game.t += dt; fakeT += dt;
  const h = heard();
  if (game.state === 'title') return;
  if (game.state === 'won') { winT += dt; updateParts(dt); return; }
  game.timer += dt;
  const ax = (keys.r ? 1 : 0) - (keys.l ? 1 : 0);
  if (ax) P.face = ax;
  const max = 108, acc = P.ground ? 900 : 620;
  if (ax) P.vx += ax * acc * dt; else P.vx -= Math.sign(P.vx) * Math.min(Math.abs(P.vx), (P.ground ? 1100 : 300) * dt);
  P.vx = Math.max(-max, Math.min(max, P.vx));
  P.hurt = Math.max(0, P.hurt - dt);
  if (keys.j && !P.jumpHeld) P.buffer = 0.12;
  P.jumpHeld = keys.j;
  P.buffer -= dt; P.coyote -= dt;
  if (P.ground) P.coyote = 0.09;
  if (P.buffer > 0 && P.coyote > 0) { P.vy = -300; P.buffer = 0; P.coyote = 0; P.ground = false; }
  if (!keys.j && P.vy < -120) P.vy = -120;
  P.vy = Math.min(P.vy + 900 * dt, 420);
  P.cool -= dt; P.doorCool -= dt;
  if (keys.c && !P.cHeld && P.cool <= 0 && game.state === 'play') throwDreidel();
  P.cHeld = keys.c;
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
    if (landed !== null && ny >= landed) { P.y = landed; P.vy = 0; P.ground = true; }
    else P.y = ny;
  } else {
    if (collides(P.x, ny, P.w, P.h)) { P.y = Math.floor((ny - P.h) / T + 1) * T + P.h; P.vy = 0; }
    else P.y = ny;
  }
  if (Math.abs(P.vx) > 10 && P.ground) P.walk += dt * Math.abs(P.vx) / 9;
  if (game.state === 'play' && P.y > ROWS * T + 20) return die('fell');
  // doors: Down at a cave mouth
  const dr = atDoor();
  if (keys.d && !P.dHeld && dr && P.doorCool <= 0) { P.dHeld = true; return useDoor(dr); }
  P.dHeld = keys.d;

  updateSov(dt);
  updateSpins(dt);
  updateYavanim(dt, h);
  updateRashbi(dt);
  // pickups
  for (const s of things.scrolls) if (!s.got && Math.abs(s.x - P.x) < 11 && Math.abs(s.y - 8 - (P.y - 6)) < 13) {
    s.got = true; game.scrolls++; bandHit(); pop(s.x, s.y - 8, '#f6e6b0'); pop(s.x, s.y - 8, '#3a5ab0');
    if (game.scrolls === game.need) { say('TEN! To the Maccabees!', 2.6); if (!game.shout) { game.shout = true; if (band) band.shout(); } }
    else if (game.scrolls === 1) say('A Torah scroll! Nine more!', 2.2);
  }
  for (const d of things.dreidels) if (!d.got && Math.abs(d.x - P.x) < 11 && Math.abs(d.y - 6 - (P.y - 6)) < 12) { d.got = true; game.little++; pop(d.x, d.y - 6, '#e05a4a'); if (game.little === 1 && S.sayT < 0.5) say('A little dreidel! One more spin!', 2); }
  for (const d of things.drops) if (!d.got && Math.abs(d.x - P.x) < 10 && Math.abs(d.y - (P.y - 6)) < 11) { d.got = true; game.drops++; pop(d.x, d.y, '#ffd36b'); }
  const G = things.gold;
  if (G && !G.got && Math.abs(G.x - P.x) < 12 && Math.abs(G.y - 6 - (P.y - 6)) < 12) { G.got = true; game.gold = true; bandHit(); say('The GOLDEN dreidel!', 2.2); for (let i = 0; i < 16; i++) parts.push({ x: G.x, y: G.y - 6, vx: (Math.random() - .5) * 120, vy: -Math.random() * 120, t: .8, c: i % 2 ? '#ffd700' : '#fff6c0' }); }
  for (const l of things.lamps) if (Math.abs(l.x - P.x) < 14 && Math.abs(l.y - P.y) < 24 && (check.x !== l.x || check.area !== A.name)) { check = { area: A.name, x: l.x, y: l.y }; l.flare = game.t; bandHit(); }
  // Yehuda and the hideout
  if (A.name === 'hills') {
    YEHUDA.sayT -= dt;
    if (Math.abs(P.x - YEHUDA.x) < 5 * T) {
      if (game.scrolls >= game.need && !game.open) { game.open = true; bandHit(); YEHUDA.say = 'Ten scrolls! Quick, inside!'; YEHUDA.sayT = 3; for (let y = 2; y <= 5; y++) for (let i = 0; i < 6; i++) parts.push({ x: HIDEOUT * T + 8, y: y * T + 8, vx: (Math.random() - .3) * 80, vy: -Math.random() * 80, t: .7, c: '#b0a080' }); }
      else if (!game.open && YEHUDA.sayT < -1.5) { YEHUDA.say = `Bring me ten scrolls! (${game.scrolls}/10)`; YEHUDA.sayT = 2.4; }
    }
    if (game.open && P.x > HIDEOUT * T - 2 && game.state === 'play') win();
  }
  const nh = Math.min(8, game.scrolls);
  if (nh !== heat) { heat = nh; if (band) band.set_heat(heat); }
  // camera
  const target = P.x - W / 2 + P.face * 30;
  cam += (target - cam) * Math.min(1, dt * 5);
  cam = Math.max(0, Math.min(COLS * T - W, cam));
  updateParts(dt);
  flash = Math.max(0, flash - dt); fade = Math.max(0, fade - dt); splashT = Math.max(0, splashT - dt);
}
function win() {
  game.state = 'won'; winT = 0; bandHit(); if (band) band.end();
  YEHUDA.say = 'Chazak! The scrolls are safe!'; YEHUDA.sayT = 5; say('Sov sov sov!', 3);
  for (let i = 0; i < 30; i++) parts.push({ x: HIDEOUT * T, y: 3 * T, vx: (Math.random() - .5) * 140, vy: -60 - Math.random() * 120, t: 1.2, c: i % 2 ? '#ffd84a' : '#9ac0ff' });
}
function atDoor() {
  if (!P.ground) return null;
  for (const d of things.doors) if (Math.abs(d.x - P.x) < 10 && Math.abs(d.y - P.y) < 3) return d;
  return null;
}
function useDoor(d) {
  const to = areas[d.to], t = to.things.doors.find(e => e.id === d.toId);
  fade = 0.3; P.doorCool = 0.35;
  goTo(d.to, t.x, t.y);
  // the way back in or out is a checkpoint too
  check = { area: d.to, x: t.x, y: t.y };
  if (d.to === 'rashbi' && !RASHBI.seen) { RASHBI.seen = true; RASHBI.t = 0; RASHBI.line = -1; game.wrong++; }
  else if (d.to === 'rashbi') { RASHBI.t = 0; RASHBI.line = 3; }
  if (A.kind === 'cave' && d.to !== 'rashbi' && things.scrolls.some(s => !s.got) && S.found && S.sayT < 0) say(['Scrolls in here! Look!', 'Shh... Yavanim.', 'I smell parchment!'][Math.floor(game.t) % 3], 1.6);
  if (d.to === 'hills' && d.from === 'rashbi') {}
}
function pop(x, y, c) { for (let i = 0; i < 5; i++) parts.push({ x, y, vx: (Math.random() - .5) * 50, vy: -30 - Math.random() * 40, t: .4, c }); }

// ---------- dreidels ----------
function throwDreidel() {
  let sov = false;
  if (S.found && !S.out) sov = true;
  else if (game.little > 0) game.little--;
  else { if (S.found) say('Wait, I\'m spinning!', 1); return; }
  P.cool = 0.3;
  const s = { sov, area: A.name, x: P.x + P.face * 8, y: P.y - 8, vx: P.face * 150 + P.vx * 0.3, vy: -250, state: 'fly', t: 0, spin: 0, letter: null };
  spins.push(s);
  if (sov) { S.out = s; if (!game.saidSov) { game.saidSov = 1; } }
}
function updateSpins(dt) {
  for (const s of spins) {
    s.spin += dt * (s.state === 'spin' ? 30 : s.state === 'wobble' ? 30 * Math.max(0, s.t) : 12);
    if (s.area !== A.name) { s.dead = true; if (s.sov) S.out = null; continue; }
    if (s.state === 'fly') {
      s.vy += 900 * dt; s.x += s.vx * dt; s.y += s.vy * dt;
      if (solidCh(tileAt(s.x + Math.sign(s.vx) * 5, s.y - 4))) s.vx = -s.vx * 0.3;
      const ch = tileAt(s.x, s.y + 1);
      if (s.vy > 0 && (solidCh(ch) || ch === '=' && (s.y + 1) % T < 8)) { s.y = Math.floor((s.y + 1) / T) * T; s.state = 'spin'; s.t = s.sov ? 5 : 4; bandHit(); }
      if (s.y > ROWS * T + 10) { s.dead = true; if (s.sov) { S.out = null; S.x = P.x; S.y = P.y - 20; say('Whoa! Nearly lost me!', 1.4); } }
    } else if (s.state === 'spin') {
      s.t -= dt;
      if (s.t <= 0) { s.state = 'wobble'; s.t = 0.7; }
    } else if (s.state === 'wobble') {
      s.t -= dt;
      if (s.t <= 0) {
        s.letter = LETTERS[Math.floor(rand() * 4)]; s.state = 'fallen'; s.t = 1.2 + Math.max(0, s.letter.x); bandHit();
        const fans = yavanim.filter(y => y.state === 'watch' && y.spin === s);
        fans.forEach((y, i) => { y.state = 'react'; y.t = s.t + i * 0.15; if (i === 0) { y.say = s.letter.cheer[Math.floor(rand() * 2)]; y.sayT = 1.4; } });
      }
    } else if (s.state === 'fallen') {
      s.t -= dt;
      if (s.t <= -0.2) { if (s.sov) { s.state = 'home'; s.t = 0; s.hx = s.x; s.hy = s.y; } else { s.state = 'gone'; s.t = 0; } }
    } else if (s.state === 'home') {
      // Sov hops back to you
      s.t += dt * 1.6;
      const k = Math.min(1, s.t);
      s.x = s.hx + (P.x - S.face * 14 - s.hx) * k; s.y = s.hy + (P.y - s.hy) * k - Math.sin(k * Math.PI) * 30;
      if (k >= 1) { s.dead = true; S.out = null; S.x = s.x; S.y = P.y; S.trail = []; }
    } else if (s.state === 'gone') { s.t += dt; if (s.t > 0.6) s.dead = true; }
  }
  spins = spins.filter(s => !s.dead);
}
function updateSov(dt) {
  S.bob += dt; S.sayT -= dt;
  if (!S.found) { if (A.name === 'hills' && Math.abs(P.x - S.x) < 30 && game.state === 'play') { S.found = true; say('Sov sov sov! I\'m Sov!', 2); setTimeout(() => { if (!game.saidSov) say('Throw me (Space)! Yavanim LOVE a spin!', 2.8); }, 2100); bandHit(); } return; }
  if (S.out) return;
  S.trail.push({ x: P.x, y: P.y });
  if (S.trail.length > 600) S.trail.shift();
  const lag = 28, tgt = S.trail.length > lag ? S.trail[S.trail.length - lag] : S.trail[0];
  const nx = S.x + (tgt.x - P.face * 14 - S.x) * Math.min(1, dt * 6);
  if (Math.abs(nx - S.x) > 0.2) S.face = Math.sign(nx - S.x);
  S.x = nx; S.y += (tgt.y - S.y) * Math.min(1, dt * 6);
}

// ---------- Yavanim ----------
function onGroundY(y) { const ch = tileAt(y.x, y.y + 1); return solidCh(ch) || ch === '='; }
function updateYavanim(dt, h) {
  for (const y of yavanim) {
    y.bob += dt; y.sayT = (y.sayT || 0) - dt;
    if (y.state === 'gone') continue;
    if (!onGroundY(y)) { y.vy = Math.min(y.vy + 900 * dt, 420); y.y += y.vy * dt; if (onGroundY(y) && y.y < ROWS * T) { y.y = Math.floor(y.y / T) * T; y.vy = 0; } }
    if (y.y > ROWS * T + 30) { y.state = 'gone'; continue; }
    if (y.y > ROWS * T - 20 && !y.fell) { y.fell = 1; y.say = 'Gimeeeeel...!'; y.sayT = 1.6; bandHit(); }
    // a dreidel spinning nearby: he has to watch (and bet)
    if (y.state !== 'watch' && y.state !== 'react') {
      const s = spins.find(s => s.area === A.name && (s.state === 'spin' || s.state === 'wobble') && Math.abs(s.x - y.x) < 9 * T && Math.abs(s.y - y.y) < 3.5 * T);
      if (s) { y.state = 'watch'; y.spin = s; const k = spins.indexOf(s); const n = yavanim.filter(o => o.spin === s).length; y.slot = (n % 2 ? 1 : -1) * (12 + Math.floor(n / 2) * 10); y.say = ['Ooh, a dreidel!', 'Wait wait wait!', 'I bet gimel!', 'Spin, spin!'][(yavanim.indexOf(y) + k) % 4]; y.sayT = 1.3; }
    }
    if (y.state === 'watch') {
      const s = y.spin, gx = s.x + y.slot;
      if (Math.abs(gx - y.x) > 2) { y.dir = Math.sign(gx - y.x); y.x += y.dir * 60 * dt; }
      else { y.dir = Math.sign(s.x - y.x) || 1; if (y.sayT < -0.8 && rand() < dt * 0.8) { y.say = ['Gimel! Gimel!', 'Come on, hei!', 'Not nun...', 'Spin!'][Math.floor(rand() * 4)]; y.sayT = 1; } }
      if (s.dead || s.state === 'home' || s.state === 'gone' || s.state === 'fallen' && y.state === 'watch' && s.t < 0) { y.state = 'react'; y.t = 0.5; }
      continue;
    }
    if (y.state === 'react') { y.t -= dt; if (y.t <= 0) { y.state = 'return'; y.spin = null; } continue; }
    const near = Math.abs(P.x - y.x) < 6 * T && Math.abs(P.y - y.y) < 2.5 * T && game.state === 'play';
    if (y.state === 'return') {
      const goal = Math.max(y.x0, Math.min(y.x1, y.x)); const home = y.guard ? y.home : goal;
      if (Math.abs(home - y.x) > 2) { y.dir = Math.sign(home - y.x); y.x += y.dir * 34 * dt; } else y.state = 'walk';
    } else {
      y.state = near ? 'march' : 'walk';
      if (y.state === 'march') { y.dir = Math.sign(P.x - y.x) || y.dir; y.x += y.dir * 44 * dt; if (!y.said && game.state === 'play') { y.said = 1; y.say = ['Halt!', 'Where are the scrolls?', 'Stop, latke!'][yavanim.indexOf(y) % 3]; y.sayT = 1.2; } }
      else if (y.x0 === y.x1 || y.guard && y.x1 - y.x0 < 2.5 * T) { y.dir = -1; y.x += Math.sign(y.home - y.x) * Math.min(Math.abs(y.home - y.x), 28 * dt); }
      else { y.x += y.dir * 26 * dt; if (y.x <= y.x0) y.dir = 1; if (y.x >= y.x1) y.dir = -1; }
      y.x = Math.max(y.x0, Math.min(y.x1, y.x));
    }
    // he gets you: back to the torch
    if (game.state === 'play' && overlaps(y.x - 7, y.x + 7, y.y - 22, y.y)) { y.say = ['Got you!', 'Back you go!', 'Ha! A latke!'][game.caught % 3]; y.sayT = 1.4; bandHit(); return die('caught'); }
  }
}

// ---------- the wrong cave ----------
const RASHBI_LINES = [
  [0.4, 'r', 'Shalom aleichem, little latke!'],
  [2.6, 'e', 'Abba... it\'s a LATKE.'],
  [4.4, 'X', ''],
  [7.0, 's', 'Wrong holiday too! Out, out!'],
];
function updateRashbi(dt) {
  if (A.name !== 'rashbi') return;
  RASHBI.t += dt;
  while (RASHBI.line + 1 < RASHBI_LINES.length && RASHBI.t >= RASHBI_LINES[RASHBI.line + 1][0]) {
    RASHBI.line++;
    const [, who, text] = RASHBI_LINES[RASHBI.line];
    if (who === 'X') { splashT = 2.4; flash = 0.25; bandHit(); }
    else if (who === 's') say(text, 2.2);
    else { RASHBI.who = who; RASHBI.say = text; RASHBI.sayT = 2.2; }
  }
  RASHBI.sayT = (RASHBI.sayT || 0) - dt;
}
function updateParts(dt) {
  for (const p of parts) { p.x += p.vx * dt; p.y += p.vy * dt; p.vy += 300 * dt; p.t -= dt; }
  parts = parts.filter(p => p.t > 0);
}

// ---------- drawing ----------
function drawScroll(x, y, s = 1) {
  // a Torah scroll in its mantle: two rollers, a blue cover with a gold crown
  g.save(); g.translate(Math.round(x), Math.round(y)); g.scale(s, s);
  g.fillStyle = '#6a3a1a'; g.fillRect(-5, -16, 2, 16); g.fillRect(3, -16, 2, 16);
  g.fillStyle = '#c89a40'; g.fillRect(-6, -17, 4, 2); g.fillRect(2, -17, 4, 2);
  g.fillStyle = '#2a4ab0'; g.fillRect(-6, -13, 12, 11);
  g.fillStyle = '#ffd84a'; g.fillRect(-3, -11, 6, 1); g.fillRect(-3, -10, 1, 2); g.fillRect(0, -10, 1, 2); g.fillRect(2, -10, 1, 2); g.fillRect(-4, -5, 8, 1);
  g.restore();
}
function drawDreidel(x, y, spin, opts = {}) {
  // a dreidel standing on its point at (x, y): the body squeezes as it turns, the faces go by
  const { size = 1, letter = null, face = false, gold = false, fallen = 0 } = opts;
  g.save(); g.translate(Math.round(x), Math.round(y)); g.rotate(fallen); g.scale(size, size);
  const c = Math.cos(spin), w = 5 + Math.abs(c) * 1.5;
  const k = Math.floor(spin / Math.PI) % 4;
  g.fillStyle = gold ? '#b08a10' : face ? '#7a8ab0' : '#a0302a'; g.fillRect(-1, -17, 2, 4);               // the handle
  g.fillStyle = gold ? '#ffd84a' : face ? '#c8d4f0' : '#e05a4a'; g.fillRect(-w, -13, w * 2, 9);              // the body
  g.fillStyle = gold ? '#e0b020' : face ? '#9aa8d0' : '#b83a30'; g.fillRect(c > 0 ? -w : w - 2, -13, 2, 9);
  g.beginPath(); g.moveTo(-w, -4); g.lineTo(w, -4); g.lineTo(0, 0); g.fill();                               // the point
  if (face) { g.fillStyle = '#1a1020'; g.fillRect(-3, -10, 2, 2); g.fillRect(1, -10, 2, 2); g.fillRect(-1, -7, 3, 1); }
  else { g.fillStyle = gold ? '#7a5a00' : '#fff3c0'; g.font = 'bold 8px sans-serif'; const L = letter || LETTERS[(k + 4) % 4].h; g.fillText(L, -3 * Math.abs(c), -5, 6 * Math.abs(c) + 0.5); }
  g.restore();
}
function drawYavan(y, t) {
  const x = Math.round(y.x), b = Math.round(y.y);
  if (y.state === 'gone') return;
  const watch = y.state === 'watch' || y.state === 'react', step = Math.sin(y.bob * (y.state === 'march' ? 14 : 9)) * (watch && Math.abs((y.spin?.x ?? 0) + (y.slot ?? 0) - y.x) < 3 ? 0 : 1.5);
  const jump = y.state === 'react' ? Math.abs(Math.sin(y.bob * 10)) * 3 : 0, face = y.dir;
  const bb = b - jump;
  g.fillStyle = '#7a5030'; g.fillRect(x - 4 + step, bb - 4, 3, 4); g.fillRect(x + 1 - step, bb - 4, 3, 4);
  g.fillStyle = '#e8e4d8'; g.fillRect(x - 6, bb - 14, 12, 10);
  g.fillStyle = '#3a6ab0'; g.fillRect(x - 6, bb - 6, 12, 2);
  g.fillStyle = '#e0b088'; g.fillRect(x - 4, bb - 21, 9, 7);
  g.fillStyle = '#c89a30'; g.fillRect(x - 5, bb - 24, 11, 4); g.fillRect(x - 5, bb - 20, 2, 4);
  g.fillStyle = '#c8303a'; g.fillRect(x - 3 - face * 2, bb - 28, 7, 4);
  g.fillStyle = '#1a1020'; g.fillRect(x + face * 2, bb - 19, 1, 2); g.fillRect(x + 2 + face * 2, bb - 19, 1, 2);
  if (watch) g.fillRect(x + face, bb - 16, 3, 2); else g.fillRect(x + face, bb - 16, 3, 1);
  if (y.guard && !watch) { g.fillStyle = '#8a6a42'; g.fillRect(x + face * 8, bb - 32, 1, 30); g.fillStyle = '#c8c8d8'; g.fillRect(x + face * 8 - 1, bb - 35, 3, 4); }
  g.fillStyle = '#b07a30'; g.beginPath(); g.arc(x - face * 7, bb - 10, 5, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#e0b050'; g.fillRect(x - face * 7 - 1, bb - 11, 2, 2);
  if (watch && y.state === 'react') { g.fillStyle = '#e0b088'; g.fillRect(x - 8, bb - 26, 2, 5); g.fillRect(x + 6, bb - 26, 2, 5); }
}
function drawRashbiCave(t) {
  // the spring, the carob tree, the bonfire, and the two of them in the sand to their necks
  g.fillStyle = '#3a6ab0'; g.fillRect(20 * T, 11 * T + 10, 2 * T, 6); g.fillStyle = '#9ac8f0'; for (let i = 0; i < 4; i++) g.fillRect(20 * T + 4 + i * 7, 11 * T + 10 + Math.round(Math.sin(t * 4 + i) * 1), 3, 1);
  g.fillStyle = '#9ac8f0'; g.fillRect(21 * T + 4, 2 * T, 2, 9 * T + 10);
  g.fillStyle = '#5a3a1a'; g.fillRect(18 * T + 6, 6 * T, 5, 6 * T);
  g.fillStyle = '#2a6a2a'; g.beginPath(); g.ellipse(18 * T + 8, 5 * T + 8, 30, 18, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#5a2a10'; for (let i = 0; i < 6; i++) g.fillRect(18 * T - 12 + i * 8, 6 * T + 6 + (i % 2) * 4, 2, 8);   // carob pods
  // the bonfire
  const fx = 8 * T + 8, fy = 12 * T;
  g.fillStyle = '#6a3a1a'; g.fillRect(fx - 12, fy - 3, 24, 3);
  for (let i = 0; i < 5; i++) { const h = 14 + Math.sin(t * 9 + i * 1.7) * 5; g.fillStyle = i % 2 ? '#ff8a2a' : '#ffd84a'; g.beginPath(); g.moveTo(fx - 10 + i * 5, fy - 3); g.lineTo(fx - 8 + i * 5, fy - 3 - h); g.lineTo(fx - 5 + i * 5, fy - 3); g.fill(); }
  // the sand
  g.fillStyle = '#d9c08a'; g.beginPath(); g.ellipse(15 * T + 8, 12 * T, 50, 10, 0, Math.PI, 0); g.fill();
  for (const [hx, beard, kip] of [[RASHBI.x, '#f0f0f0', '#1a1a1a'], [RASHBI.x + 26, '#7a5a3a', '#2a2a6a']]) {
    const hy = 12 * T - 12 + Math.sin(t * 2.2 + hx) * 0.8;   // swaying as they learn
    g.fillStyle = '#e0b088'; g.beginPath(); g.ellipse(hx, hy, 6, 6, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = beard; g.beginPath(); g.ellipse(hx, hy + 5, 6, 6, 0, 0, Math.PI); g.fill();
    g.fillStyle = kip; g.fillRect(hx - 4, hy - 7, 8, 3);
    g.fillStyle = '#1a1020'; g.fillRect(hx - 3, hy - 2, 1, 2); g.fillRect(hx + 2, hy - 2, 1, 2);
    g.fillStyle = '#f6e6b0'; g.fillRect(hx - 8, 12 * T - 6, 16, 4); g.fillStyle = '#8a6a42'; g.fillRect(hx - 1, 12 * T - 6, 1, 4);   // a book open in front
  }
}
function drawYehuda(t) {
  const x = YEHUDA.x, b = YEHUDA.y;
  g.fillStyle = '#5a3a20'; g.fillRect(x - 4, b - 6, 3, 6); g.fillRect(x + 1, b - 6, 3, 6);
  g.fillStyle = '#3a5ab0'; g.fillRect(x - 7, b - 20, 14, 14); g.fillStyle = '#f0f0f0'; g.fillRect(x - 7, b - 12, 14, 2);
  g.fillStyle = '#e0b088'; g.fillRect(x - 5, b - 28, 10, 8);
  g.fillStyle = '#3a2410'; g.fillRect(x - 5, b - 22, 10, 3);
  g.fillStyle = '#9a9aaa'; g.fillRect(x - 6, b - 31, 12, 4);
  g.fillStyle = '#1a1020'; g.fillRect(x - 3, b - 26, 1, 2); g.fillRect(x + 2, b - 26, 1, 2);
  // the hammer
  const sw = game.state === 'won' ? Math.sin(t * 8) * 0.5 : 0;
  g.save(); g.translate(x + 9, b - 14); g.rotate(-0.3 + sw); g.fillStyle = '#8a6a42'; g.fillRect(-1, -16, 2, 18); g.fillStyle = '#7a7a8a'; g.fillRect(-5, -20, 10, 6); g.restore();
}
const STARS = Array.from({ length: 60 }, (_, i) => [(i * 137) % (146 * T), (i * 53) % (5 * T), i % 3]);
function drawOverworldBack(t, cx) {
  const sky = g.createLinearGradient(0, 0, 0, H);
  sky.addColorStop(0, '#2a2458'); sky.addColorStop(0.55, '#a8507a'); sky.addColorStop(1, '#f0a060');
  g.fillStyle = sky; g.fillRect(cx, 0, W, H);
  for (const [x, y, k] of STARS) { if (x < cx || x > cx + W) continue; g.fillStyle = k ? '#fff' : '#c0b8e8'; if (Math.sin(t * 2 + x) > -0.3) g.fillRect(x, y, 1, 1); }
  // far ridges (rugged, at a quarter and a half speed)
  for (const [spd, col, base, amp] of [[0.25, '#5a3a6a', 8.2, 60], [0.5, '#7a4a5a', 9.5, 46]]) {
    g.fillStyle = col; g.beginPath(); g.moveTo(cx, H);
    for (let sx = 0; sx <= W + 16; sx += 16) { const wx = (cx * spd + sx) / 16; const hh = Math.abs(Math.sin(wx * 0.9) * 0.6 + Math.sin(wx * 0.37 + 1) * 0.8 + Math.sin(wx * 2.3) * 0.15); g.lineTo(cx + sx, base * T - hh * amp); }
    g.lineTo(cx + W + 16, H); g.fill();
  }
}
function draw() {
  const t = game.t, cx = Math.round(cam), over = A.kind === 'over';
  g.fillStyle = '#1a1018'; g.fillRect(0, 0, W, H);
  g.save(); g.translate(-cx, 0);
  if (over) drawOverworldBack(t, cx);
  else {
    g.fillStyle = A.name === 'rashbi' ? '#3a2418' : '#1e1622'; g.fillRect(cx, 0, W, H);
    g.fillStyle = A.name === 'rashbi' ? '#4a3020' : '#2a2030'; for (let i = 0; i < 40; i++) { const x = (i * 97) % (COLS * T), y = 2 * T + (i * 41) % (9 * T); g.fillRect(x, y, 10 + i % 7, 4 + i % 3); }
    if (A.name === 'rashbi') { const fl = 0.18 + Math.sin(t * 9) * 0.03; const gr = g.createRadialGradient(8 * T + 8, 11 * T, 4, 8 * T + 8, 11 * T, 150); gr.addColorStop(0, `rgba(255,170,60,${fl * 2})`); gr.addColorStop(1, 'rgba(255,170,60,0)'); g.fillStyle = gr; g.fillRect(cx, 0, W, H); }
  }
  // cave mouths: a rock outcrop with a dark arch
  for (const o of things.outcrops) {
    g.fillStyle = '#8a6a52'; g.beginPath(); g.ellipse(o.x, o.y, 26, 34, 0, Math.PI, 0); g.fill();
    g.fillStyle = '#a8866a'; g.fillRect(o.x - 18, o.y - 26, 8, 3); g.fillRect(o.x + 6, o.y - 18, 10, 3);
    g.fillStyle = '#140c10'; g.beginPath(); g.ellipse(o.x, o.y, 10, 20, 0, Math.PI, 0); g.fill();
    if (o.label === 'bonfire') { const fl = 0.5 + Math.sin(t * 9) * 0.2; g.fillStyle = `rgba(255,150,50,${fl})`; g.beginPath(); g.ellipse(o.x, o.y, 6, 9 + Math.sin(t * 7) * 2, 0, Math.PI, 0); g.fill(); }
  }
  // cave doors: a lit way out
  if (!over) for (const d of things.doors) { g.fillStyle = A.name === 'rashbi' ? '#f0a060' : '#c88a5a'; g.beginPath(); g.ellipse(d.x, d.y, 10, 22, 0, Math.PI, 0); g.fill(); g.fillStyle = 'rgba(255,230,180,.5)'; g.beginPath(); g.ellipse(d.x, d.y, 6, 16, 0, Math.PI, 0); g.fill(); }
  if (A.name === 'rashbi') drawRashbiCave(t);
  // torches on cave walls
  for (const o of things.torches) {
    const gr = g.createRadialGradient(o.x, o.y, 2, o.x, o.y, 60); gr.addColorStop(0, 'rgba(255,180,80,.28)'); gr.addColorStop(1, 'rgba(255,180,80,0)'); g.fillStyle = gr; g.fillRect(o.x - 60, o.y - 60, 120, 120);
    g.fillStyle = '#5a3a20'; g.fillRect(o.x - 1, o.y, 3, 8); g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(o.x, o.y - 2, 3, 5 + Math.sin(t * 11 + o.x) * 1.5, 0, 0, Math.PI * 2); g.fill();
  }
  // tiles
  const x0 = Math.max(0, Math.floor(cx / T)), x1 = Math.min(COLS - 1, x0 + Math.ceil(W / T) + 1);
  for (let y = 0; y < ROWS; y++) for (let x = x0; x <= x1; x++) {
    const ch = map[y][x], px = x * T, py = y * T;
    if (ch === ' ') continue;
    if (ch === '#' || ch === 'f') {
      const top = y > 0 && map[y - 1][x] !== '#' && map[y - 1][x] !== 'f';
      g.fillStyle = over ? '#c8a878' : '#4a3a44'; g.fillRect(px, py, T, T);
      g.fillStyle = over ? '#a8865a' : '#3a2c36'; g.fillRect(px + (x * 7 % 11), py + (y * 5 % 9) + 3, 4, 2); g.fillRect(px + (x * 3 % 9) + 2, py + 11, 3, 2);
      if (top && over) { g.fillStyle = '#7a8a3a'; g.fillRect(px, py, T, 3); g.fillStyle = '#5a6a2a'; if (x % 3 === 0) g.fillRect(px + 5, py - 3, 2, 3); if (x % 4 === 1) g.fillRect(px + 10, py - 2, 3, 2); }
      if (top && !over) { g.fillStyle = '#6a5660'; g.fillRect(px, py, T, 2); }
      if (ch === 'f') { g.fillStyle = 'rgba(0,0,0,.08)'; g.fillRect(px + 3, py + 6, 10, 1); }
    } else if (ch === '=') {
      g.fillStyle = '#9a7a52'; g.fillRect(px, py, T, 5); g.fillStyle = '#c8a878'; g.fillRect(px, py, T, 2); g.fillStyle = 'rgba(0,0,0,.25)'; g.fillRect(px, py + 5, T, 1);
    } else if (ch === 'D') {
      if (!game.open) { g.fillStyle = '#8a8a90'; g.fillRect(px, py, T, T); g.fillStyle = '#6a6a74'; g.fillRect(px + 2, py + 2, T - 4, T - 4); if (y === 3) { g.fillStyle = '#ffd84a'; g.font = '8px "Press Start 2P"'; } }
      else { g.fillStyle = '#140c10'; g.fillRect(px, py, T, T); }
    }
  }
  if (over && !game.open) { g.fillStyle = '#ffd84a'; g.font = '8px "Press Start 2P"'; g.fillText(Math.min(game.scrolls, 10) + '/10', HIDEOUT * T - 6, 3 * T - 4); }
  // gold, lamps, drops, scrolls, little dreidels
  const G = things.gold; if (G && !G.got) drawDreidel(G.x, G.y + Math.sin(t * 4) * 1.5 - 2, t * 3, { gold: true });
  for (const l of things.lamps) {
    const on = check.x === l.x && check.area === A.name, fl = Math.max(0, 1 - (t - (l.flare ?? -9)) * 2);
    g.fillStyle = '#5a4a3a'; g.fillRect(l.x - 1, l.y - 18, 3, 18); g.fillStyle = '#8a6a42'; g.fillRect(l.x - 3, l.y - 20, 7, 3);
    g.fillStyle = on ? '#ffb53a' : '#5a4a3a'; g.beginPath(); g.ellipse(l.x, l.y - 24 - fl * 3, 3, on ? 5 + fl * 3 : 2, 0, 0, Math.PI * 2); g.fill();
  }
  for (const d of things.drops) if (!d.got) {
    const yy = d.y + Math.sin(t * 3 + d.x) * 1.5, x = d.x;
    g.fillStyle = '#e8a52a'; g.beginPath(); g.moveTo(x, yy - 5); g.quadraticCurveTo(x + 4, yy + 1, x, yy + 3); g.quadraticCurveTo(x - 4, yy + 1, x, yy - 5); g.fill();
  }
  for (const s of things.scrolls) if (!s.got) { const gl = (t * 1.3 + s.x) % 2 < 0.2; drawScroll(s.x, s.y - 1 + Math.sin(t * 3 + s.x) * 1); if (gl) { g.fillStyle = '#fff'; g.fillRect(s.x + 3, s.y - 15, 2, 2); } }
  for (const d of things.dreidels) if (!d.got) drawDreidel(d.x, d.y, t * 2 + d.x, { size: 0.8 });
  if (over) drawYehuda(t);
  for (const y of yavanim) drawYavan(y, t);
  // dreidels out spinning
  for (const s of spins) if (s.area === A.name) {
    const fallen = s.state === 'fallen' ? 1.25 : s.state === 'gone' ? 1.25 : s.state === 'wobble' ? Math.sin(s.spin * 0.5) * (0.7 - s.t) * 0.6 : 0;
    if (s.state === 'gone') g.globalAlpha = Math.max(0, 1 - s.t / 0.6);
    drawDreidel(s.x, s.y, s.spin, { size: s.sov ? 1 : 0.8, face: s.sov && s.state !== 'fallen', letter: s.state === 'fallen' ? s.letter.h : null, fallen });
    g.globalAlpha = 1;
    if (s.state === 'fallen') { g.fillStyle = '#fff3c0'; g.font = 'bold 14px sans-serif'; g.fillText(s.letter.h, s.x - 4, s.y - 22); }
    if (s.state === 'spin') { g.fillStyle = 'rgba(255,255,255,.5)'; for (let i = 0; i < 3; i++) { const a = s.spin * 0.3 + i * 2.1; g.fillRect(s.x + Math.cos(a) * 10, s.y - 8 + Math.sin(a) * 3, 2, 1); } }
  }
  if (S.found && !S.out && S.area === A.name) drawDreidel(S.x, S.y - Math.abs(Math.sin(S.bob * 7)) * 2, S.bob * 3, { face: true });
  if (!S.found && A.name === 'hills') { drawDreidel(S.x, S.y, t * 20, { face: true }); g.fillStyle = '#fff'; g.font = '8px "Press Start 2P"'; g.fillText('?', S.x - 3, S.y - 24 - Math.abs(Math.sin(t * 3)) * 3); }
  // latke
  if (game.state !== 'title' && !(game.state === 'won' && P.x > HIDEOUT * T + 4)) {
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
  // the "go in" hint
  const dr = game.state === 'play' && atDoor();
  if (dr) { g.fillStyle = '#fff3c0'; g.font = '8px "Press Start 2P"'; g.fillText('↓', dr.x - 4, dr.y - 40 - Math.abs(Math.sin(t * 5)) * 3); }
  g.restore();
  if (!over) { // the dark of a cave, round the torches and you
    const dk = A.name === 'rashbi' ? 0 : 0.35;
    if (dk) { g.fillStyle = `rgba(0,0,0,${dk})`; g.fillRect(0, 0, W, H); }
  }
  if (flash > 0) { g.fillStyle = `rgba(255,240,200,${flash * 1.5})`; g.fillRect(0, 0, W, H); }
  if (fade > 0) { g.fillStyle = `rgba(0,0,0,${fade / 0.3})`; g.fillRect(0, 0, W, H); }
  bubs = [];
  if (S.sayT > 0 && S.say && S.found) { const sx = S.out ? S.out.x : S.x, sy = S.out ? S.out.y : S.y; bubble(S.say, sx - cx, sy - 22); }
  for (const y of yavanim) if (y.sayT > 0 && y.say && y.state !== 'gone' && y.x > cx - 8 && y.x < cx + W + 8) bubble(y.say, y.x - cx, y.y - 32);
  if (A.name === 'hills' && YEHUDA.sayT > 0) bubble(YEHUDA.say, YEHUDA.x - cx, YEHUDA.y - 36);
  if (A.name === 'rashbi' && RASHBI.sayT > 0) bubble(RASHBI.say, (RASHBI.who === 'e' ? RASHBI.x + 26 : RASHBI.x) - cx, 12 * T - 22);
  if (splashT > 0) wrongCave(t);
  // HUD
  g.font = '8px "Press Start 2P"';
  if (game.state === 'play' || game.state === 'won') {
    drawScroll(12, 20, 0.8); g.fillStyle = game.scrolls >= 10 ? '#9aff9a' : '#fff3c0'; g.fillText(game.scrolls + '/10', 22, 17);
    drawDreidel(76, 19, 0, { size: 0.7 }); g.fillStyle = '#fff3c0'; g.fillText('' + game.little, 84, 17);
    g.fillStyle = '#f2cf6e'; const s = '•' + game.drops + (game.deaths ? '  ✕' + game.deaths : ''); g.fillText(s, W - 8 - g.measureText(s).width, 16);
  }
  if (game.state === 'title') card(['I HAVE A LITTLE DREIDEL', '', 'The Yavanim are hunting the scrolls.', 'Get ten to the Maccabees first.', '', '← → run   ↑ jump', 'Space: spin a dreidel', '↓: into a cave (and out)', '', 'tap or press a key']);
  if (game.state === 'won' && winT > 1.2) card(['THE SCROLLS ARE SAFE!', '', 'Ten scrolls in the hideout.', '', 'scrolls ' + game.scrolls + '   oil drops ' + game.drops, 'caught ' + game.caught + '   falls ' + (game.deaths - game.caught), game.gold ? 'and the GOLDEN DREIDEL!' : 'the golden dreidel hides up high...', game.wrong ? 'visited: the wrong cave' : '', 'time ' + Math.floor(game.timer / 60) + ':' + String(Math.floor(game.timer % 60)).padStart(2, '0'), winT > 3 ? 'tap to play again' : '']);
}
function wrongCave(t) {
  const k = Math.min(1, (2.4 - splashT) * 4), sh = splashT > 1.8 ? (Math.random() - .5) * 4 : 0;
  g.fillStyle = `rgba(20,8,8,${0.55 * k})`; g.fillRect(0, 0, W, H);
  g.font = '24px "Press Start 2P"'; const s = 'WRONG CAVE!', w = g.measureText(s).width;
  const x = (W - w) / 2 + sh, y = H / 2 + 8 + sh;
  g.fillStyle = '#3a0a0a'; g.fillText(s, x + 3, y + 3);
  g.fillStyle = '#ffd84a'; g.fillText(s, x, y);
  g.font = '8px "Press Start 2P"'; g.fillStyle = '#fff3c0'; const s2 = 'this one is for Lag BaOmer'; g.fillText(s2, (W - g.measureText(s2).width) / 2, y + 22);
}
let bubs = [];
function bubble(text, x, y) {
  g.font = '8px "Press Start 2P"';
  const w = Math.min(W - 8, g.measureText(text).width + 10);
  let bx = Math.round(Math.max(4, Math.min(W - w - 4, x - w / 2))), by = Math.round(Math.max(26, y - 14));
  // never on top of another bubble: stack up (then down)
  for (let k = 0; k < 6 && bubs.some(b => bx < b[0] + b[2] + 2 && bx + w + 2 > b[0] && by < b[1] + 17 && by + 17 > b[1]); k++) by = by - 18 < 26 ? by + 18 * (k + 1) : by - 18;
  bubs.push([bx, by, w]);
  g.fillStyle = '#fff6ec'; g.fillRect(bx, by, w, 14); if (by + 14 <= y) g.fillRect(Math.round(Math.max(bx + 2, Math.min(bx + w - 6, x))) - 2, by + 14, 4, 3);
  g.fillStyle = '#3a1a10'; g.fillText(text, bx + 5, by + 11);
}
function card(lines) {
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
window.TEST = { update, draw, keys, die, heard, game, P, S, YEHUDA, RASHBI, areas, useDoor, atDoor, get A() { return A; }, get yavanim() { return yavanim; }, get things() { return things; }, get spins() { return spins; }, get check() { return check; }, get cam() { return cam; }, get band() { return band; }, get active() { return active; }, loadBand: async rate => { band = new host.Band(rate, 3, false, 0); band2 = new host.Band(rate, 5, false, 1); }, fillAudio: (l, r) => { const b = curBand(); b.fill(l, r); }, T };
if (!host.test) {
  if (document.fonts) document.fonts.load('8px "Press Start 2P"').finally(() => host.frame(frame)); else host.frame(frame);
}
});
