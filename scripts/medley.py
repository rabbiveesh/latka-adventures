#!/usr/bin/env python3
# The title screen's medley: four bars of each level's tune, in level order, each in its own key and
# tempo; the fourth bar's drums play a fill into the next. Writes medley.js (window.MEDLEY: song texts).
import re, json
import pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
C = str(ROOT / 'crates') + '/'
TUNES = [('cheese', 'cheese/yevanim1.song', [1, 2, 3, 4]), ('dreidel', 'dreidel/dreidel.song', [1, 2, 3, 4]),
         ('elephant', 'elephant/yevanim2.song', [1, 2, 3, 4]), ('temple', 'temple/kankanim.song', [17, 18, 19, 20]),
         ('shamash', 'shamash/maoz_tzur_44.song', [1, 2, 3, 4]), ('bars', 'bars/al_hanissim.song', [1, 2, 3, 4]),
         ('donut', 'donut/oy_chanukah.song', [1, 2, 3, 4]), ('fire', 'fire/sevivon.song', [1, 2, 3, 4])]
FILL = 'k8 s16 s16 s8 s8 k8 s8 s16 s16 s8'
def sections(text):
    secs, cur = [], ['', []]
    for raw in text.split('\n'):
        m = re.match(r'^\s*\[([\w.]+)\]', raw)
        if m: secs.append(cur); cur = [m.group(1), [raw]]; continue
        cur[1].append(raw)
    secs.append(cur); return secs
def bars_of(lines):
    body = ' '.join(l.split(';')[0] for l in lines[1:])
    return [b.strip() for b in body.split('|') if b.strip()]
def state_before(bars, n):
    # octave, volume and instrument in force at the start of bar n (1-based)
    st = {'o': None, 'v': None, '@': None}
    for b in bars[:n - 1]:
        depth = 0
        for tok in re.findall(r'\{|\}|o\d|v\d+|@\d+|[<>]', b):
            if tok == '{': depth += 1
            elif tok == '}': depth -= 1
            elif depth: continue
            elif tok[0] == 'o': st['o'] = int(tok[1:])
            elif tok == '>' and st['o'] is not None: st['o'] += 1
            elif tok == '<' and st['o'] is not None: st['o'] -= 1
            elif tok[0] == 'v': st['v'] = tok
            elif tok[0] == '@': st['@'] = tok
    return ' '.join(x for x in [st['v'], st['@'], f"o{st['o']}" if st['o'] is not None else None] if x)
out = []
for lid, f, pick in TUNES:
    text = open(C + f).read()
    res = ''
    for name, lines in sections(text):
        if name in ('chords', 'pulse1', 'pulse2', 'triangle', 'noise'):
            bars = bars_of(lines)
            got = []
            for k, n in enumerate(pick):
                b = re.sub(r'&\s*$', '', bars[n - 1])
                if name == 'noise' and k == len(pick) - 1: b = FILL
                if k == 0 and name != 'chords': b = state_before(bars, n) + ' ' + b
                got.append(b)
            res += lines[0] + '\n' + ('| ' if name == 'chords' else '') + ' | '.join(got) + ' |\n\n'
        elif name == 'song':
            res += '\n'.join(re.sub(r'^loop\s*=.*', 'loop = yes', l) for l in lines) + '\n'
        else:
            res += '\n'.join(lines) + '\n'
    out.append({'id': lid, 'text': res})
open(ROOT / 'web' / 'medley.js', 'w').write('window.MEDLEY = ' + json.dumps(out) + ';\n')

