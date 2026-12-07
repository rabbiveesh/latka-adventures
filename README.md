# Latka Adventures

A Chanukah platformer: a brave little latke runs through eight one-minute levels, finding a
new buddy in each. The music is played live by [bandstand](https://crates.io/crates/bandstand),
the engine from [Nat Han Adventures](https://github.com/rabbiveesh/nat-han-adventures).

Play it at **https://latka.veesh.me**.

## Building

    scripts/build.sh          # needs the pinned toolchain and wasm-bindgen-cli 0.2.129
    python3 -m http.server -d dist 8000

The game is one page running one wasm:

- `web/`: the page. `index.html`, and `latka.js`: the title, the level select, progress (saved in
  the browser), the title music, and mounting a level when you pick one (`#<level id>` in the
  address). `levels.js` lists the levels in order; `medley.js` is the title's medley
  (`scripts/medley.py` writes it).
- `levels/<id>.js`: each level, a plain JS canvas game that registers itself with
  `LATKA.level(id, view, mount)`: its touch zones and pad, and a function the page calls with a
  `host` (its band class, the audio, events and frames that stop when you leave, `done()`).
- `crates/latka/`: every level's band in one wasm crate on bandstand, a module per level
  (exported as `BarsBand`, `CheeseBand`, ...), the songs in `music/`.
- `scripts/build.sh` puts it together into `dist/`. Pushing to `main` deploys to GitHub Pages.
- Bots: open `/?test&all=1#<id>` and drive `window.TEST` (the level mounts without running its frames).
