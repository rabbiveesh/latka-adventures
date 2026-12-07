#!/usr/bin/env python3
"""Put the site together in dist/: the title + level select (web/), and each level's page
(levels/<id>/game.html with its band's wasm-bindgen glue spliced in at /*GLUE*/, the wasm
gzipped into band-wasm.js, the standalone page's videos and audio clips dropped, a win going back to the select).
Run by scripts/build.sh after the wasm is built."""
import base64, gzip, pathlib, re, shutil, sys

root = pathlib.Path(__file__).resolve().parent.parent
dist = root / 'dist'
pkg = root / 'target' / 'pkg'
shutil.rmtree(dist, ignore_errors=True)
shutil.copytree(root / 'web', dist)
(dist / 'CNAME').write_text('latka.veesh.me\n')

HEAD = ('<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">\n'
        '<script src="../../latka.js"></script>\n'
        # The level pages are the standalone pages with their write-up; in the game only the box
        # shows (latka.js), so keep the page hidden until it's in game mode: no flash of the write-up.
        '<style>html:not(.test) { background: #000; } html:not(.test) body:not(.full) { visibility: hidden; }</style>\n')
for level in sorted((root / 'levels').iterdir()):
    lid = level.name
    page = (level / 'game.html').read_text()
    glue = (pkg / lid / f'{lid}.js').read_text()
    assert '/*GLUE*/' in page, lid
    page = page.replace('/*GLUE*/', glue)
    assert 'location.reload()' in page, lid
    page = page.replace('location.reload()', 'LATKA.done()')
    page = re.sub(r'\s*<video[^>]*></video>', '', page)
    page = re.sub(r'\s*<audio[^>]*></audio>', '', page)
    out = dist / 'levels' / lid
    out.mkdir(parents=True)
    (out / 'index.html').write_text(HEAD + page)
    wasm = (pkg / lid / f'{lid}_bg.wasm').read_bytes()
    (out / 'band-wasm.js').write_text('window.BAND_WASM_GZ="' + base64.b64encode(gzip.compress(wasm, 9)).decode() + '";\n')
    print(f'{lid}: {len(wasm) // 1024} KB wasm', file=sys.stderr)

# The title screen's band: the Al HaNissim level's (it can swap loops at a bar line), playing the medley.
(dist / 'title-band.js').write_text((pkg / 'bars' / 'bars.js').read_text())
wasm = (pkg / 'bars' / 'bars_bg.wasm').read_bytes()
(dist / 'title-wasm.js').write_text('window.TITLE_WASM_GZ="' + base64.b64encode(gzip.compress(wasm, 9)).decode() + '";\n')
