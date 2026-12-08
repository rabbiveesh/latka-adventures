# Latka Adventures

The Chanukah spin-off of Nat Han Adventures: play as a latke (oil, not poo), eight levels of
about a minute each, low difficulty, every level backtrackable, each with its own buddy found in
the level whose mechanic unlocks the finish. Cartoonish and silly, never scary.

- One page, one wasm: the Bevy app in `app/` (package `latka_game`, Bevy 0.19.1) on Nat Han's
  `tilebody` (the latke's physics) and `adapt_engine`, git deps pinned to a nat-han-adventures rev.
  Each level is `app/src/<id>.rs` (the sim: the `Level` trait, fixed 1/120 s steps in the JS's
  coordinates, y down; a `prev` snapshot the view interpolates; band commands as `music.send`
  closures; its bot as `#[cfg(test)]`, which must win) plus `app/src/<id>_view.rs` (Bevy sprites,
  a `Piece` component and one sync system). `gfx.rs` has the cameras, layers, baking and text. The
  bands are one crate (`crates/latka`, a module per level) on the bandstand engine (git dep pinned
  to a nat-han-adventures rev; move to a crates.io release when one has what we need). Engine
  changes go into bandstand in the Nat Han repo, never here. Each start of a band takes a fresh
  seed (`audio::seed()`).
- Tests: `cargo test -p latka_game` (every level's bot). Set `CARGO_TARGET_DIR` to share a Bevy build.
- Songs: public domain only (folk tunes and pre-1931), all swung. Page bands run with
  `drift_bpm: 0.0`.
- `scripts/build.sh` builds `dist/` (web/index.html + the wasm); `main` deploys to GitHub Pages at
  latka.veesh.me (`dist/CNAME`). A level's win saves progress (localStorage `latka-progress-1`:
  never change its key or shape, players' saves live there) and goes back to the level select.
- The title screen plays a medley (`scripts/medley.py` writes `web/medley.js`: eight bars of each level tune, verse then the next one's chorus, all in A minor or C at 176 bpm, stitched into one 64-bar song played as a soli;
  rerun it when a tune changes; `app/src/medley.rs` reads it) on the Al HaNissim level's band.
- Run cargo under `nice -n 15`. Never run `cargo fmt` over the repo.
