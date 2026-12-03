#!/usr/bin/env python3
"""Wire 31's presentation against the genuine engine: the frame streams of rendered items at screen size 10, from the
genuine linuxdoom-1.10 runner; never from Rust output.

The runner is the Episode 2 runner (tools/reference/e2_build.py, strict build: the genuine text) run by e2_goldens.run
(read-only) with --render every --screenblocks 10; a frame stream's golden rows are m6a_goldens.golden_frames'. Inputs
are e2_wad.py's and wire31_wad.py's generated files (read-only), written under --work.

Items (ITEMS): E2START and E2STARTR (the sky by mode), KEYBOTH and INVUL, whose golden rows must hash to the frames
digest of their I row in the frozen tests/reference/e2_genuine.txt; PLASVIS (PLASFIRE's walk at light 80: the rifle, its flash, the ball,
the cells and arms digit 6), ALL27 (wire31_wad.py: the 27 decorations) and step 6's GODVIS, BERVIS and MSGVIS
(wire31_wad.py: the god face and what beats it under the inverse colour map, the berserk tint and the palette, the eight
pickup messages).

Variants (VARIANTS): strict builds with one rule of the original text changed (e2_goldens' exact-once replacements; no
file of the repository changes), each rendered on its items. A variant must differ from the genuine run in a frame
record; its V row names the first such tic and the variant's record there. The record of a tic is its F row's digest,
its P row (palette, palette_set, face, message_on, M_Random index) and its X row's message code (- when none). e2's
frame variant keybox must first differ at the F row e2_genuine.txt's V row names (frame row 98: the F row of tic 9),
with the same line digest.

--selftest flips one pixel of the frame of session tic 5 of KEYBOTH (the runner's --selftest-pixel) and requires the
first differing record to be that tic's: the comparison can fail.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/wire31_frames.txt            DOOM-WIRE31-FRAMES-v1: I rows (item, mode, map, skill, tics, WADs, the
                                               golden rows' digest, e2's pinned digest or -), V rows, S rows
  tests/reference/wire31_frames/<ITEM>.sb10.frames   the golden rows

    wire31_frames.py [--check] [--selftest] [--only ITEM[,ITEM]] [--work DIR] [--cc CC] [--jobs N]
"""
import argparse, concurrent.futures, hashlib, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import e2_build as B                 # noqa: E402  (read-only)
import e2_goldens as G               # noqa: E402  (read-only: run, clean, v, VARIANTS, GENUINE)
import e2_wad as WAD                 # noqa: E402  (read-only)
import m6a_goldens as G6             # noqa: E402  (read-only: golden_frames)
import wire31_wad as W31             # noqa: E402

INDEX, SCHEMA, FRAMES = ROOT / 'tests/reference/wire31_frames.txt', 'DOOM-WIRE31-FRAMES-v1', ROOT / 'tests/reference/wire31_frames'
PINNED = ['E2START', 'E2STARTR', 'KEYBOTH', 'INVUL']
ITEMS = PINNED + ['PLASVIS', 'ALL27', 'GODVIS', 'BERVIS', 'MSGVIS']
SB = 10
VARIANTS = {
    **{k: G.VARIANTS[k] for k in ('keybox', 'sky2', 'plut')},
    'readycell': G.v('st_stuff.c', 932, 'am_noammo)', 'am_noammo || plyr->readyweapon == wp_plasma)', ['PLASVIS'],
                     'the plasma rifle\'s ready ammunition is largeammo, not the cells'),
    'arms6': G.v('st_stuff.c', 1322, '&plyr->weaponowned[i+1]', '&plyr->weaponowned[i+1-(i==4)]', ['PLASVIS'],
                 'arms digit 6 shows the launcher\'s ownership'),
    'psprbright': G.v('r_things.c', 727, 'psp->state->frame & FF_FULLBRIGHT', '0', ['PLASVIS'],
                      'a full-bright weapon frame (the flash) is drawn in the sector\'s light'),
    'thingbright': G.v('r_things.c', 588, 'thing->frame & FF_FULLBRIGHT', '0', ['PLASVIS', 'ALL27'],
                       'a full-bright thing frame is drawn in the diminished light'),
    'invthing': G.v('r_things.c', 583, 'else if (fixedcolormap)', 'else if (0)', ['GODVIS'],
                    'things ignore the fixed colour map', k=3),
    'invsky': G.v('r_plane.c', 404, 'dc_colormap = colormaps;', 'dc_colormap = fixedcolormap ? fixedcolormap : colormaps;',
                  ['GODVIS'], 'the sky takes the inverse colour map'),
    'godprio': G.v('st_stuff.c', 897, 'if (priority < 5)', 'if (priority < 9)', ['GODVIS'],
                   'the god face beats the rampage face and the evil grin'),
    'bzc': G.v('st_stuff.c', 1013, '>>6', '>>5', ['BERVIS'], 'the berserk tint fades twice as fast'),
    'msgcell': G.v('p_inter.c', 574, 'GOTCELLBOX', 'GOTCELL', ['MSGVIS'], 'the cell pack shows the cell\'s message'),
}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def records(golden):
    """{tic: record} of a golden frame stream (module documentation)."""
    out, f, p, x = {}, {}, {}, {}
    for l in golden.splitlines():
        c = l.split(',')
        if c[0] == 'F': f[int(c[1])] = c[2]
        elif c[0] == 'P': p[int(c[1])] = ':'.join(c[2:7])
        elif c[0] == 'X': x[int(c[1])] = c[2]
    for t in f: out[t] = f'{f[t]}:{p[t]}:{x.get(t, "-")}'
    return out


def first(a, b):
    """The first tic whose records differ (a tic missing from either counts), or None."""
    return next((t for t in sorted(set(a) | set(b)) if a.get(t) != b.get(t)), None)


def render(binary, name, inputs, work, tag='', extra=()):
    r = G.run(binary, name, inputs, work / 'runs' / f'{name}{tag}', sb=SB, extra=extra)
    if not G.clean(r): sys.exit(f'{name}{tag}: the rendered run is not clean: exit {r["code"]}: {r["stderr"][-300:]}')
    return r


def facts(name, golden):
    """Where the palette, the face and the message change (printed for authoring, not pinned)."""
    out, last = [], {}
    for l in golden.splitlines():
        c = l.split(',')
        if c[0] == 'P':
            for k, v in (('palette', c[2]), ('face', c[4])):
                if last.get(k) != v: out.append(f'{c[1]}:{k}={v}'); last[k] = v
        elif c[0] == 'X': out.append(f'{c[1]}:msg={c[2]}')
    return f'{name}: ' + ' '.join(out)


def e2_frames_rows():
    """{item: (frames digest, [(variant, line, digest)])} from e2_genuine.txt."""
    out = {}
    for l in G.GENUINE.read_text().splitlines():
        c = l.split(',')
        if c[0] == 'I': out.setdefault(c[1], [c[14], []])[0] = c[14]
        if c[0] == 'V' and c[3] == 'frames': out.setdefault(c[2], ['-', []])[1].append((c[1], int(c[4]), c[5]))
    return out


def index_text(recs, variants, selftests):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire31_frames.py: the genuine Episode 2 runner (strict build) at screen size 10; '
            'never from Rust output',
            '#tics,a session tic is the 0-based index of a G_Ticker; the frame of tic t is drawn after it',
            '#columns,I,item,mode,map,skill,tics,wads,frames_sha256,e2_frames_sha256',
            '#columns,V,variant,item,first_differing_tic,variant_record',
            '#record,the F row digest:palette:palette_set:face:message_on:rndindex (P row):the X row message code or -',
            '#columns,S,selftest,detail,pass']
    rows = [f"I,{r['name']},{r['mode']},{r['map']},{r['skill']},{r['tics']},{';'.join(WAD.wads(r['name']))},"
            f"{sha(r['golden'])},{r['pinned']}" for r in recs]
    rows += [f'V,{v},{n},{t},{rec}' for v, n, t, rec in variants]
    rows += [f'S,{w},{d},{int(ok)}' for w, d, ok in selftests]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--only', help='authoring: these items only (nothing is written or compared)')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'm7a' / 'wire31_frames')
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--jobs', type=int, default=4)
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    names = [n for n in ITEMS if not a.only or n in a.only.split(',')]
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **W31.files()}.items(): (inputs / n).write_bytes(b)
    W31.install()
    binary, e2 = B.build('strict', work / 'build', a.cc), e2_frames_rows()

    def item(name):
        r = render(binary, name, inputs, work)
        golden, it = G6.golden_frames(r['frames']), WAD.ITEMS[name]
        pinned = e2[name][0] if name in PINNED else '-'
        if name in PINNED and sha(golden) != pinned: sys.exit(f'{name}: the golden rows do not hash to e2_genuine.txt\'s')
        if len(records(golden)) != WAD.lump(name)[1]: sys.exit(f'{name}: not one frame per session tic')
        return dict(name=name, mode=it['mode'], map=it['map'], skill=it['skill'], tics=WAD.lump(name)[1], golden=golden,
                    raw=G.body(r['frames']), pinned=pinned)
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        recs = list(ex.map(item, names))
    by = {r['name']: r for r in recs}
    for r in recs: print(facts(r['name'], r['golden']))

    def variant(vn):
        v, n = vn
        r = render(bins[v], n, inputs, work, f'_{v}')
        mine, theirs = records(by[n]['golden']), records(G6.golden_frames(r['frames']))
        t = first(mine, theirs)
        if t is None: sys.exit(f'variant {v}: {n} equals the genuine run in every frame record')
        for ev, line, d in e2.get(n, ['-', []])[1]:
            if ev != v: continue
            raw, bad = G.body(r['frames']).splitlines(), f'variant {v}: {n}: e2\'s frame row {line}'
            if by[n]['raw'].splitlines()[line - 1].split(',')[:2] != ['F', str(t)] or sha(raw[line - 1]) != d: sys.exit(bad)
        return v, n, t, theirs.get(t, '-')
    todo = [(v, n) for v, (_r, items, _w) in VARIANTS.items() for n in items if n in by]
    bins = {v: B.variant(v, VARIANTS[v][0], work / 'build', a.cc) for v in dict.fromkeys(v for v, _n in todo)}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        variants = list(ex.map(variant, todo))
    for v, n, t, _rec in variants: print(f'variant {v}: {n} first differs at the frame of tic {t}')
    selftests = []
    if a.selftest and 'KEYBOTH' in by:
        r = render(binary, 'KEYBOTH', inputs, work, '_self', ['--selftest-pixel', '5', '100', '50'])
        t = first(records(by['KEYBOTH']['golden']), records(G6.golden_frames(r['frames'])))
        selftests.append(('one pixel of the frame of session tic 5 of KEYBOTH flipped', f'first differing record at tic {t}', t == 5))
        print(f'selftest {"pass" if t == 5 else "FAIL"}: {selftests[0][0]}: {selftests[0][1]}')
        if t != 5: return 1
    shutil.rmtree(work / 'runs', ignore_errors=True)
    if a.only: print('--only: nothing written or compared'); return 0
    text = index_text(recs, variants, selftests)
    files = {f"{r['name']}.sb{SB}.frames": r['golden'] for r in recs}
    total = sum(r['tics'] for r in recs)
    if a.check:
        old = INDEX.read_text() if INDEX.exists() else ''
        if not a.selftest: old = ''.join(l for l in old.splitlines(keepends=True) if not l.startswith('S,'))
        have = {p.name: p.read_text() for p in FRAMES.glob('*')} if FRAMES.exists() else {}
        bad = ([] if old == text else [INDEX.name]) + sorted(n for n in set(files) | set(have) if files.get(n) != have.get(n))
        if bad: print(f'differs from the regenerated text: {", ".join(bad)}'); return 1
        print(f'{INDEX.name} and {len(files)} frame files match ({len(recs)} items, {total} frames, {len(variants)} variant rows, '
              f'{len(selftests)} self-tests)')
    else:
        FRAMES.mkdir(exist_ok=True)
        for p in FRAMES.glob('*'): p.unlink()
        for n, t in files.items(): (FRAMES / n).write_text(t)
        INDEX.write_text(text)
        print(f'wrote {INDEX.relative_to(ROOT)} and {len(files)} frame files ({len(recs)} items, {total} frames, '
              f'{len(variants)} variant rows)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
