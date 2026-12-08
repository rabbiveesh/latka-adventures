# Latka Adventures

A Chanukah platformer: a brave little latke runs through eight one-minute levels, finding a
new buddy in each. The music is played live by [bandstand](https://crates.io/crates/bandstand),
the engine from [Nat Han Adventures](https://github.com/rabbiveesh/nat-han-adventures).

Play it at **https://latka.veesh.me**.

## Building

    scripts/build.sh          # needs the pinned toolchain and wasm-bindgen-cli 0.2.129
    python3 -m http.server -d dist 8000

The game is one page running one wasm, a [Bevy](https://bevyengine.org) app on Nat Han's
physics (`tilebody`) and adaptive engine (`adapt_engine`):

- `app/` (package `latka_game`): the title, the level select, progress (saved in the browser's
  localStorage, `latka-progress-1`), and the eight levels. Each level is a simulation
  (`app/src/<id>.rs`, fixed 1/120 s steps, with its bot as a test) and its look as Bevy sprites
  (`app/src/<id>_view.rs`). `cargo run -p latka_game` plays it natively; `cargo test -p latka_game`
  runs every level's bot. `?all=1` opens every level; `?try=<word>` starts a level somewhere to look at.
- `crates/latka/`: every level's band on bandstand, a module per level, the songs in `music/`.
- `web/index.html`: the page (tap to start, then the wasm loads). `web/medley.js` is the title's
  medley (`scripts/medley.py` writes it; the app reads it).
- `scripts/build.sh` puts it together into `dist/`. Pushing to `main` deploys to GitHub Pages.
