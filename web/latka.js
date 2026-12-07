// Shared by every level page: game mode (the box fills the window, no write-up around it), the
// way back to the level select (the ✕, or Esc), and what a win does (saved, then back to the
// select with the next level picked). Each level calls LATKA.done() where its standalone page
// used to reload.
(() => {
  const id = location.pathname.split('/').filter(s => s && s !== 'index.html').slice(-1)[0];
  const KEY = 'latka-progress-1';
  const load = () => { try { return JSON.parse(localStorage.getItem(KEY)) || {}; } catch (e) { return {}; } };
  const save = p => { try { localStorage.setItem(KEY, JSON.stringify(p)); } catch (e) {} };
  const home = q => { location.href = '../../' + (q ? '?' + q : ''); };
  window.LATKA = {
    id,
    done() { const p = load(); p[id] = (p[id] || 0) + 1; save(p); home('cleared=' + id); },
    back() { home('from=' + id); },
  };
  const test = new URLSearchParams(location.search).has('test');
  if (test) document.documentElement.classList.add('test');
  document.addEventListener('DOMContentLoaded', () => {
    if (test) return;
    document.body.classList.add('full');
    const x = document.getElementById('fsx');
    if (x) { x.textContent = '☰'; x.setAttribute('aria-label', 'Back to the levels'); x.addEventListener('click', e => { e.stopImmediatePropagation(); LATKA.back(); }, true); }
    for (const el of document.querySelectorAll('.wrap > :not(#box)')) el.style.display = 'none';
    // Phones: the real full screen on the first touch (the browser only allows it from a gesture).
    const once = () => { removeEventListener('touchend', once, true); if (!document.fullscreenElement) { const el = document.documentElement; try { const p = (el.requestFullscreen || el.webkitRequestFullscreen)?.call(el); if (p && p.catch) p.catch(() => {}); } catch (e) {} try { screen.orientation?.lock?.('landscape').catch(() => {}); } catch (e) {} } };
    if (matchMedia('(pointer: coarse)').matches) addEventListener('touchend', once, true);
  });
  addEventListener('keydown', e => { if (e.code === 'Escape' && !test) LATKA.back(); });
  // The levels un-full their box when the browser leaves full screen; keep it full here.
  document.addEventListener('fullscreenchange', () => { if (!test) setTimeout(() => document.body.classList.add('full'), 0); });
})();
