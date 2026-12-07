# Latka Adventures

The Chanukah spin-off of Nat Han Adventures: play as a latke (oil, not poo), eight levels of
about a minute each, low difficulty, every level backtrackable, each with its own buddy found in
the level whose mechanic unlocks the finish. Cartoonish and silly, never scary.

- One page, one wasm. Levels are plain JS canvas games (`levels/<id>.js`, 384x224), each
  registering with `LATKA.level(id, view, mount)` and mounted by the page (`web/latka.js`) with a
  `host`: use `host.on`, `host.frame`, `host.audio()`/`host.out`, `host.Band`, `host.done()`,
  never window listeners, `requestAnimationFrame` or an AudioContext of its own (they'd outlive
  the level). Bots open `/?test&all=1#<id>` and drive `window.TEST`. All the bands are one wasm
  crate (`crates/latka`, a module per level, exported as `<Id>Band`) on the bandstand engine (git
  dep pinned to a nat-han-adventures rev; move to a crates.io release when one has what we
  need). Engine changes go into bandstand in the Nat Han repo, never here.
- Songs: public domain only (folk tunes and pre-1931), all swung. Page bands run with
  `drift_bpm: 0.0`.
- `scripts/build.sh` builds `dist/`; `main` deploys to GitHub Pages at latka.veesh.me
  (`dist/CNAME`). A level's win calls `host.done()`, which saves progress (localStorage
  `latka-progress-1`: never change its key or shape, players' saves live there) and goes back to
  the level select.
- The title screen plays a medley (`scripts/medley.py` writes `web/medley.js`: eight bars of each level tune, verse then the next one's chorus, all in A minor or C at 176 bpm, stitched into one 64-bar song played as a soli;
  rerun it when a tune changes) on the Al HaNissim level's band.
- Run cargo under `nice -n 15`. Never run `cargo fmt` over the repo.
