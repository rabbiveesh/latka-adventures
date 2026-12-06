# Latka Adventures

A Chanukah platformer: a brave little latke runs through eight one-minute levels, finding a
new buddy in each. The music is played live by [bandstand](https://crates.io/crates/bandstand),
the engine from [Nat Han Adventures](https://github.com/rabbiveesh/nat-han-adventures).

Play it at **https://latka.veesh.me**.

## Building

    scripts/build.sh          # needs the pinned toolchain and wasm-bindgen-cli 0.2.129
    python3 -m http.server -d dist 8000

- `levels/<id>/game.html`: each level, a plain JS canvas game (`/*GLUE*/` is where its band's
  wasm-bindgen glue goes).
- `crates/<id>/`: each level's band, a small wasm crate on bandstand with that level's songs.
- `web/`: the title screen and level select (`levels.js` lists the levels in order) and
  `latka.js`, the bit each level loads to go back to the select and save progress.
- `scripts/assemble.py` puts it together into `dist/`. Pushing to `main` deploys to GitHub Pages.
