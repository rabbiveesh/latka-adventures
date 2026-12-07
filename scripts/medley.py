#!/usr/bin/env python3
# The title screen's medley: four bars of each level's tune, in level order, each in its own key and
# tempo; the fourth bar's drums play a fill into the next. Writes medley.js (window.MEDLEY: song texts).
import re, json
import pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
C = str(ROOT / 'crates') + '/'
# (id, song, bars, semitones): 8 bars each, a verse leading into the next tune's chorus, all in
# one key: minor tunes in A minor, major ones in its relative C major.
TUNES = [('cheese', 'cheese/yevanim1.song', range(1, 9), 0),      # verse, Am
         ('dreidel', 'dreidel/dreidel.song', range(9, 17), -2),   # chorus, D -> C
         ('elephant', 'elephant/yevanim2.song', range(1, 9), 0),  # verse, Am
         ('temple', 'temple/kankanim.song', range(17, 25), 4),    # chorus, Fm -> Am
         ('shamash', 'shamash/maoz_tzur_44.song', range(1, 9), -5),  # verse, F -> C
         ('bars', 'bars/al_hanissim.song', range(9, 17), 0),      # chorus, Am
         ('donut', 'donut/oy_chanukah.song', range(1, 9), -2),    # verse, Bm -> Am
         ('fire', 'fire/sevivon.song', range(9, 17), 0)]          # chorus, Am
NAMES = ['C', 'C#', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B']
MML = ['c', 'c+', 'd', 'e-', 'e', 'f', 'f+', 'g', 'a-', 'a', 'b-', 'b']
PC = {'c': 0, 'd': 2, 'e': 4, 'f': 5, 'g': 7, 'a': 9, 'b': 11}
def tr_chords(bar, k):
    # each chord's root (and a slash bass) moves k semitones; the quality stays
    def one(m):
        r = PC[m.group(1).lower()] + {'#': 1, 'b': -1, '': 0}[m.group(2)]
        return NAMES[(r + k) % 12]
    return re.sub(r'(?<![A-Za-z#])([A-G])(#|b(?!\w*[a-z]{2})|)', one, bar) if k else bar
def tr_mml(bar, k):
    # each note moves k semitones; one that crosses an octave line gets `>`/`<` round it alone,
    # so the running octave (and any repeat or arp) is left as written
    if not k: return bar
    out, i = [], 0
    while i < len(bar):
        c = bar[i]
        if c == '@' and bar[i + 1:i + 2] == 'i':
            m = re.match(r'@i\s*\w+', bar[i:]); out.append(m.group(0)); i += len(m.group(0)); continue
        if c in PC:
            j = i + 1; acc = 0
            if j < len(bar) and bar[j] in '+#': acc = 1; j += 1
            elif j < len(bar) and bar[j] == '-': acc = -1; j += 1
            m = re.match(r'[\d.]*', bar[j:]); ln = m.group(0); j += len(ln)
            n = PC[c] + acc + k; d = n // 12
            out.append(('>' * d if d > 0 else '<' * -d) + MML[n % 12] + ln + ('<' * d if d > 0 else '>' * -d))
            i = j; continue
        out.append(c); i += 1
    return ''.join(out)
BPM = 176  # one tempo for the whole medley (Veesh picked 176 over 200)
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
# One song (Veesh): the eight clips stitched end to end, 64 bars, so the band plans its
# choruses (a soli, say) across the whole chart instead of starting over each tune.
parts, head, inst = {}, None, None
for lid, f, pick, semi in TUNES:
    pick = list(pick)
    for name, lines in sections(open(C + f).read()):
        if name in ('chords', 'pulse1', 'pulse2', 'triangle', 'noise'):
            bars = bars_of(lines)
            for k, n in enumerate(pick):
                b = re.sub(r'&\s*$', '', bars[n - 1])
                if name == 'noise' and k == len(pick) - 1: b = FILL
                if k == 0 and name != 'chords': b = state_before(bars, n) + ' ' + b
                if name == 'chords': b = tr_chords(b, semi)
                elif name != 'noise': b = tr_mml(b, semi)
                parts.setdefault(name, []).append(b)
        elif name == 'song' and head is None:
            head = [l for l in lines if not re.match(r'^(title|bpm|swing|key|loop)\s*=', l.strip())]
        elif name == 'instruments' and inst is None:
            inst = lines
song = head[:1] + ['title = Latka Adventures medley', f'bpm = {BPM}', 'swing = 0.3', 'key = A', 'loop = yes'] + head[1:]
text = '\n'.join(song) + '\n' + '\n'.join(inst) + '\n'
for name in ('chords', 'pulse1', 'pulse2', 'triangle', 'noise'):
    bars = parts[name]
    text += f'[{name}]\n' + ''.join(('| ' if name == 'chords' else '') + ' | '.join(bars[i:i + 4]) + ' |\n' for i in range(0, len(bars), 4)) + '\n'
open(ROOT / 'web' / 'medley.js', 'w').write('window.MEDLEY = ' + json.dumps([{'id': 'medley', 'bars': len(parts['chords']), 'text': text}]) + ';\n')
