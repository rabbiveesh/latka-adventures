// The game: one page, one wasm (band.js + band_bg.wasm: every level's band, crates/latka). This
// draws the title and the level select, keeps the progress, and mounts a level when you pick one:
// each level is a module (levels/<id>.js) that registers itself with LATKA.level(id, view, mount)
// and is mounted with a `host` (its band class, the audio, events and frames that end when it's
// unmounted, done()). The address says where you are: #select, #<level id>, or nothing for the title.
// ?test: a level mounts without running its frames (bots step it through window.TEST).
(() => {
'use strict';
const W = 384, H = 224, cv = document.getElementById('title'), g = cv.getContext('2d');
g.imageSmoothingEnabled = false;
const q = new URLSearchParams(location.search);
const TESTING = q.has('test');
// The levels open one by one: each needs the one before it cleared (?all=1 opens them all, for testing).
const ALL = q.has('all');
if (matchMedia('(pointer: coarse)').matches || q.get('touch') === '1') document.body.classList.add('touch');

// ---------- progress (the same save as ever: a count of clears per level) ----------
const KEY = 'latka-progress-1';
let progress = {}; try { progress = JSON.parse(localStorage.getItem(KEY)) || {}; } catch (e) {}
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(progress)); } catch (e) {} };
const open = i => ALL || i === 0 || LEVELS.slice(0, i).filter(l => !l.soon).every(l => progress[l.id]);

// ---------- the band and the audio ----------
// One AudioContext for the whole game (browsers start it on the first key or tap).
let audio = null;
const audioCtx = () => audio || (audio = new (window.AudioContext || window.webkitAudioContext)());
const wasm = wasm_bindgen({ module_or_path: 'band_bg.wasm' });
const bandClass = id => wasm_bindgen[id[0].toUpperCase() + id.slice(1) + 'Band'];

// ---------- the levels ----------
const LEVEL = {};
const box = document.getElementById('box'), err = document.getElementById('err'), levelCss = document.getElementById('level-css');
let playing = null;
window.LATKA = { level(id, view, mount) { LEVEL[id] = { view, mount }; } };
for (const l of LEVELS) { const s = document.createElement('script'); s.src = 'levels/' + l.id + '.js'; s.async = false; document.head.appendChild(s); }
const loaded = new Promise(ok => addEventListener('load', ok));
async function play(id) {
  stopTitleMusic();
  await Promise.all([wasm, loaded]);
  if (playing || location.hash !== '#' + id) return;
  const L = LEVEL[id];
  const signal = new AbortController(), out = audio ? audio.createGain() : null;
  if (out) out.connect(audio.destination);
  let alive = true;
  const host = {
    test: TESTING,
    Band: bandClass(id),
    audio() { const a = audioCtx(); if (!host.out) { host.out = a.createGain(); host.out.connect(a.destination); } return a; },
    out,
    on(target, type, fn, opts) { target.addEventListener(type, fn, Object.assign(typeof opts === 'object' ? { ...opts } : { capture: !!opts }, { signal: signal.signal })); },
    frame(fn) { if (alive) requestAnimationFrame(t => { if (alive) fn(t); }); },
    done() { if (alive) cleared(id); },
  };
  levelCss.textContent = L.view.css; box.innerHTML = L.view.box; err.textContent = '';
  document.body.classList.add('playing');
  playing = { id, stop() { alive = false; signal.abort(); if (host.out) host.out.disconnect(); box.innerHTML = ''; levelCss.textContent = ''; delete window.TEST; document.body.classList.remove('playing'); } };
  try { L.mount(host); } catch (e) { err.textContent += String(e && e.stack || e) + '\n'; }
}
function leave() { if (playing) { playing.stop(); playing = null; } }
// A win: saved, then back to the select with the next level picked.
function cleared(id) {
  progress[id] = (progress[id] || 0) + 1; save();
  leave();
  const i = LEVELS.findIndex(l => l.id === id);
  sel = Math.max(0, i); cheer = 2.5;
  const n = LEVELS.findIndex((l, k) => k > i && !l.soon);
  if (n >= 0) { sel = n; if (progress[id] === 1 && !progress[LEVELS[n].id]) justOpened = n; }
  location.hash = 'select';
}
document.getElementById('back').addEventListener('click', e => { e.stopPropagation(); location.hash = 'select'; });
addEventListener('error', e => { if (playing) err.textContent += String(e.error && e.error.stack || e.message) + '\n'; });

// ---------- where you are ----------
let state = 'title', sel = 0, t = 0, cheer = 0, justOpened = -1;
function route() {
  const h = location.hash.slice(1), i = LEVELS.findIndex(l => l.id === h);
  if (i >= 0 && !LEVELS[i].soon && (open(i) || TESTING)) {
    if (playing && playing.id === h) return;
    leave(); sel = i; state = 'level'; play(h);
    return;
  }
  if (playing) { sel = Math.max(0, LEVELS.findIndex(l => l.id === playing.id)); leave(); }
  state = h === 'select' ? 'select' : 'title';
  if (started) startTitleMusic();
}
addEventListener('hashchange', route);
function go(i) { const l = LEVELS[i]; if (!l || l.soon || !open(i)) return; location.hash = l.id; }

// ---------- the title and the level select, drawn like the levels: a 384x224 pixel canvas ----------
const stars = Array.from({ length: 60 }, (_, i) => ({ x: (i * 97) % W, y: (i * 53) % 150, s: (i * 7) % 3 }));
const text = (s, x, y, size = 8, col = '#ecebf7', align = 'left') => { g.font = size + 'px "Press Start 2P"'; g.textAlign = align; g.fillStyle = '#1a1030'; g.fillText(s, x + 1, y + 1); g.fillStyle = col; g.fillText(s, x, y); g.textAlign = 'left'; };
function latke(x, y, s = 1, bob = 0) {
  g.save(); g.translate(Math.round(x), Math.round(y + bob)); g.scale(s, s);
  g.fillStyle = '#8a4a14'; g.beginPath(); g.ellipse(0, 0, 13, 8, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#d9a441'; g.beginPath(); g.ellipse(0, -1, 12, 7, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#b5762a'; for (const [a, b] of [[-7, -3], [5, -4], [-2, 3], [8, 2], [-9, 2], [2, -1]]) g.fillRect(a, b, 2, 1);
  g.fillStyle = '#fff'; g.fillRect(-5, -4, 4, 4); g.fillRect(2, -4, 4, 4); g.fillStyle = '#1a1020'; g.fillRect(-3, -3, 2, 2); g.fillRect(4, -3, 2, 2);
  g.fillStyle = '#6e2f0a'; g.fillRect(-2, 2, 5, 1);
  g.fillStyle = '#6e3f0f'; g.fillRect(-6, 7, 2, 2); g.fillRect(5, 7, 2, 2);
  g.restore();
}
// A little picture for each level.
const ICON = {
  cheese(x, y) { g.fillStyle = '#ffd34a'; g.beginPath(); g.moveTo(x - 10, y + 6); g.lineTo(x + 10, y + 6); g.lineTo(x + 10, y - 2); g.lineTo(x - 10, y + 2); g.fill(); g.fillStyle = '#e0a820'; g.fillRect(x - 4, y + 2, 3, 2); g.fillRect(x + 4, y + 1, 2, 2); g.fillStyle = '#7a1a3a'; g.fillRect(x - 14, y - 8, 4, 14); g.fillRect(x - 13, y - 12, 2, 4); },
  dreidel(x, y) { g.fillStyle = '#4a8ae0'; g.beginPath(); g.moveTo(x - 8, y - 6); g.lineTo(x + 8, y - 6); g.lineTo(x + 8, y + 2); g.lineTo(x, y + 9); g.lineTo(x - 8, y + 2); g.fill(); g.fillStyle = '#2a5ab0'; g.fillRect(x - 1, y - 11, 3, 5); g.fillStyle = '#fff'; g.font = '8px "Press Start 2P"'; g.textAlign = 'center'; g.fillText('ג', x, y + 2); g.textAlign = 'left'; },
  elephant(x, y) { g.fillStyle = '#8a8aa0'; g.beginPath(); g.ellipse(x - 1, y, 11, 7, 0, 0, Math.PI * 2); g.fill(); g.beginPath(); g.arc(x + 9, y - 3, 6, 0, Math.PI * 2); g.fill(); g.fillRect(x + 13, y - 2, 3, 9); for (const lx of [-8, -3, 2, 6]) g.fillRect(x + lx, y + 5, 3, 5); g.fillStyle = '#fff'; g.fillRect(x + 11, y - 5, 2, 2); g.fillStyle = '#d9a441'; g.fillRect(x - 4, y - 11, 8, 4); },
  temple(x, y) { g.fillStyle = '#c88a40'; g.beginPath(); g.ellipse(x, y + 2, 7, 8, 0, 0, Math.PI * 2); g.fill(); g.fillRect(x - 3, y - 9, 6, 5); g.fillStyle = '#e0b060'; g.fillRect(x - 4, y - 10, 8, 2); g.fillStyle = '#ffd84a'; g.fillRect(x - 3, y, 6, 4); g.fillStyle = '#c03030'; g.fillRect(x - 1, y + 1, 2, 2); },
  shamash(x, y) { g.fillStyle = '#f6f0e0'; g.fillRect(x - 2, y - 4, 5, 14); g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(x + 0.5, y - 8, 3, 5, 0, 0, Math.PI * 2); g.fill(); g.fillStyle = '#fff3c0'; g.fillRect(x, y - 8, 1, 3); },
  bars(x, y) { g.fillStyle = '#ffd84a'; g.fillRect(x - 6, y + 2, 5, 4); g.fillRect(x + 4, y, 5, 4); g.fillRect(x - 2, y - 10, 2, 14); g.fillRect(x + 8, y - 12, 2, 14); g.fillRect(x - 2, y - 12, 12, 3); },
  donut(x, y) { g.fillStyle = '#d9a441'; g.beginPath(); g.arc(x, y, 10, 0, Math.PI * 2); g.fill(); g.fillStyle = '#f08ab0'; g.beginPath(); g.arc(x, y - 1, 9, Math.PI, 0); g.fill(); g.fillStyle = '#c03040'; g.beginPath(); g.arc(x, y - 4, 3, 0, Math.PI * 2); g.fill(); g.fillStyle = '#fff'; for (const [a, b] of [[-5, -4], [5, -3], [-2, -6]]) g.fillRect(x + a, y + b, 2, 1); },
  fire(x, y) { g.fillStyle = '#ff6a2a'; g.beginPath(); g.moveTo(x, y - 12); g.quadraticCurveTo(x + 11, y, x + 6, y + 8); g.lineTo(x - 6, y + 8); g.quadraticCurveTo(x - 11, y, x, y - 12); g.fill(); g.fillStyle = '#ffd84a'; g.beginPath(); g.moveTo(x, y - 4); g.quadraticCurveTo(x + 6, y + 3, x + 3, y + 8); g.lineTo(x - 3, y + 8); g.quadraticCurveTo(x - 6, y + 3, x, y - 4); g.fill(); },
};
const COLS = 4, CW = 82, CH = 60, X0 = (W - COLS * CW - 3 * 8) / 2, Y0 = 46;
const cardAt = i => ({ x: X0 + (i % COLS) * (CW + 8), y: Y0 + Math.floor(i / COLS) * (CH + 10) });
function draw() {
  const sky = g.createLinearGradient(0, 0, 0, H); sky.addColorStop(0, '#0c0b1d'); sky.addColorStop(1, '#2a1a3a'); g.fillStyle = sky; g.fillRect(0, 0, W, H);
  for (const s of stars) { g.fillStyle = (Math.sin(t * 2 + s.x) > 0.6) ? '#fff6c0' : '#8a88b8'; g.fillRect(s.x, s.y, 1 + (s.s === 0 ? 1 : 0), 1); }
  if (state === 'title') {
    // the menorah, all eight lit, behind the title
    const mx = W / 2, my = 190;
    g.fillStyle = '#d9b03a'; g.fillRect(mx - 2, my - 50, 4, 50); g.fillRect(mx - 16, my - 3, 32, 3);
    g.strokeStyle = '#d9b03a'; g.lineWidth = 3; for (let i = 1; i <= 4; i++) { g.beginPath(); g.arc(mx, my - 50, i * 11, 0, Math.PI); g.stroke(); } g.lineWidth = 1;
    for (let i = -4; i <= 4; i++) { const lx = mx + i * 11, ly = i === 0 ? my - 64 : my - 56; g.fillStyle = '#ffb53a'; g.beginPath(); g.ellipse(lx, ly, 2.5, 4 + Math.sin(t * 8 + i), 0, 0, Math.PI * 2); g.fill(); }
    text('LATKA', W / 2, 46, 24, '#ffd84a', 'center');
    text('ADVENTURES', W / 2, 72, 16, '#ffb86b', 'center');
    latke(W / 2 - 70, 160, 2, -Math.abs(Math.sin(t * 4)) * 10);
    if (Math.floor(t * 2) % 2 === 0) text(started ? 'TAP OR PRESS A KEY TO PLAY' : 'TAP OR PRESS A KEY', W / 2, 214, 8, '#ecebf7', 'center');
    return;
  }
  text('CHOOSE A LEVEL', W / 2, 22, 8, '#ffd84a', 'center');
  const done = LEVELS.filter(l => progress[l.id]).length, real = LEVELS.filter(l => !l.soon).length;
  text(done + '/' + real, W - 10, 22, 8, '#a6a8c8', 'right');
  LEVELS.forEach((l, i) => {
    const { x, y } = cardAt(i), on = i === sel, pulse = on ? Math.sin(t * 6) * 0.5 + 0.5 : 0, shut = !l.soon && !open(i);
    g.fillStyle = l.soon ? '#1a1a2e' : on ? '#3a2a5a' : '#221a3a'; g.fillRect(x, y, CW, CH);
    g.strokeStyle = on ? `rgba(255,216,74,${0.6 + 0.4 * pulse})` : '#4a3a6a'; g.lineWidth = on ? 2 : 1; g.strokeRect(x + 0.5, y + 0.5, CW - 1, CH - 1); g.lineWidth = 1;
    text(String(i + 1), x + 5, y + 12, 8, l.soon ? '#5a5a7a' : '#ffd84a');
    g.save(); if (l.soon || shut) g.globalAlpha = 0.25; ICON[l.id](x + CW / 2, y + 26 + (on ? -Math.abs(Math.sin(t * 5)) * 2 : 0)); g.restore();
    if (shut) lock(x + CW / 2, y + 26);
    if (i === justOpened && cheer > 0) { g.globalAlpha = Math.min(1, cheer); text('NEW!', x + CW - 5, y + 12, 8, '#5ad06a', 'right'); g.globalAlpha = 1; }
    const words = l.name.toUpperCase().split(' '); let line = '', ly = y + 47; const lines = [];
    for (const w of words) { if ((line + ' ' + w).trim().length > 10) { lines.push(line.trim()); line = w; } else line += ' ' + w; } lines.push(line.trim());
    if (shut) text('? ? ?', x + CW / 2, ly, 8, '#5a5a7a', 'center');
    else lines.slice(-2).forEach((s, k) => text(s, x + CW / 2, ly + k * 9 - (lines.length > 1 ? 4 : 0), 8, l.soon ? '#5a5a7a' : '#ecebf7', 'center'));
    if (progress[l.id]) { g.fillStyle = '#5ad06a'; g.fillRect(x + CW - 13, y + 5, 8, 8); g.fillStyle = '#0c3a14'; g.fillRect(x + CW - 11, y + 9, 2, 2); g.fillRect(x + CW - 9, y + 10, 2, 1); g.fillRect(x + CW - 8, y + 7, 2, 3); }
    if (l.soon) text('SOON', x + CW - 5, y + 12, 8, '#8a6a9a', 'right');
  });
  const l = LEVELS[sel];
  text(!l.soon && !open(sel) ? 'Clear the level before to open it.' : l.blurb, W / 2, 196, 8, '#a6a8c8', 'center');
  text('← → ↑ ↓ choose   ENTER play', W / 2, 214, 8, '#6a6a9a', 'center');
  if (cheer > 0) { g.globalAlpha = Math.min(1, cheer); text('MAZEL TOV!', W / 2, 36 + Math.sin(t * 9) * 2, 8, '#5ad06a', 'center'); g.globalAlpha = 1; }
}
function lock(x, y) {
  g.strokeStyle = '#8a8aa0'; g.lineWidth = 2; g.beginPath(); g.arc(x, y - 3, 5, Math.PI, 0); g.stroke(); g.lineWidth = 1;
  g.fillStyle = '#b8a040'; g.fillRect(x - 7, y - 3, 14, 11); g.fillStyle = '#3a2a1a'; g.fillRect(x - 1, y, 2, 5);
}
function move(dx, dy) { const i = sel + dx + dy * COLS; if (i >= 0 && i < LEVELS.length) sel = i; }
addEventListener('keydown', e => {
  if (e.code === 'Escape' && state !== 'title') { location.hash = state === 'level' ? 'select' : ''; return; }
  if (state === 'level') return;
  if (state === 'title') { if (!first) location.hash = 'select'; return; }
  const k = e.code;
  if (k === 'ArrowLeft' || k === 'KeyA') move(-1, 0);
  else if (k === 'ArrowRight' || k === 'KeyD') move(1, 0);
  else if (k === 'ArrowUp' || k === 'KeyW') move(0, -1);
  else if (k === 'ArrowDown' || k === 'KeyS') move(0, 1);
  else if (k === 'Enter' || k === 'Space' || k === 'KeyZ') go(sel);
  else return;
  e.preventDefault();
});
cv.addEventListener('pointerdown', e => {
  if (state === 'title') { if (!first) location.hash = 'select'; return; }
  // Where on the canvas (it's letterboxed: object-fit contain).
  const r = cv.getBoundingClientRect(), s = Math.min(r.width / W, r.height / H);
  const px = (e.clientX - r.left - (r.width - W * s) / 2) / s, py = (e.clientY - r.top - (r.height - H * s) / 2) / s;
  LEVELS.forEach((l, i) => { const { x, y } = cardAt(i); if (px >= x && px < x + CW && py >= y && py < y + CH) { sel = i; go(i); } });
});

// ---------- the title music ----------
// A medley, eight bars of each level's tune stitched into one 64-bar song (scripts/medley.py),
// played as a soli on the Al HaNissim level's band; the band lets go more with each level cleared
// (freedom 0.35 -> 0.91). Starts on the first key or tap, stops while a level plays.
let titleMusic = null, muted = false;
async function startTitleMusic() {
  if (titleMusic || !window.MEDLEY) return;
  const a = audioCtx(), out = a.createGain(); out.gain.value = 0.7; out.connect(a.destination);
  titleMusic = { out };
  try {
    await wasm;
    if (titleMusic?.out !== out) return;
    const M = window.MEDLEY[0], band = new wasm_bindgen.BarsBand(a.sampleRate, 3, M.text, Uint32Array.from({ length: M.bars }, (_, i) => i + 1));
    band.set_heat(LEVELS.filter(l => progress[l.id]).length); band.set_soli(true);
    const node = a.createScriptProcessor(2048, 0, 2);
    node.onaudioprocess = e => {
      const l = e.outputBuffer.getChannelData(0), r = e.outputBuffer.getChannelData(1);
      try { band.fill(l, r); if (muted) { l.fill(0); r.fill(0); } } catch (err) { l.fill(0); r.fill(0); }
    };
    node.connect(out);
    await a.resume();
  } catch (e) { console.warn(e); }
}
function stopTitleMusic() { if (titleMusic) { titleMusic.out.disconnect(); titleMusic = null; } }
// The first press on the title only starts the music (browsers won't play before one), so the
// title gets its song before the level select; the next press goes on.
let started = false, first = false;
const wake = () => { first = !started; started = true; if (audio) audio.resume(); if (state !== 'level') startTitleMusic(); };
addEventListener('keydown', e => { if (e.code === 'KeyM' && state !== 'level') muted = !muted; wake(); }, true);
addEventListener('pointerdown', wake, true);

let last = performance.now();
function frame(now) { const dt = Math.min(0.05, (now - last) / 1000); last = now; t += dt; cheer = Math.max(0, cheer - dt * 0.5); if (state !== 'level') draw(); requestAnimationFrame(frame); }
route();
(document.fonts ? document.fonts.load('8px "Press Start 2P"') : Promise.resolve()).finally(() => requestAnimationFrame(frame));
})();
