#!/usr/bin/env python3
"""The shadow-bite items (SHADBITE, SHADSPEC) against the genuine engine over DSIM49, wire 33's schema.
Expected values come from the genuine linuxdoom-1.10 runner and the independent DSIM49 encoder
tools/reference/level_snapshot_wire33.py (wire 32's DSIM48 projection with three values changed), never from Rust output.

The items, runner, variants and facts are tools/reference/shadow_bite_goldens.py's, imported read-only: a Demon
(SHADBITE) or a Spectre (SHADSPEC) bites a player whose body carries MF_SHADOW (P_GivePower, p_inter.c:300-305;
A_SargAttack, p_enemy.c:935-948; A_FaceTarget's two draws for a shadowed target, p_enemy.c:794-795). The captures are
projected by wire32_goldens.project (read-only) twice: as it is, over DSIM48, and with its encoder module replaced in
memory by level_snapshot_wire33, over DSIM49. The tool fails unless:

- the strict run's dump set digest equals tests/reference/shadow_bite_state.txt's I row (the same run that file's
  strict, overflow and address builds were found identical on), and every DSIM48 digest its C row;
- on every capture of the genuine runs and of the variants the encoded DSIM49 and DSIM48 bytes differ in the version
  word, `profile` and `context.schema` only (level_snapshot_wire33.compare48);
- each variant (`faceshadow`, A_FaceTarget without the MF_SHADOW draws, p_enemy.c:794-795; `shadowmiss`, A_SargAttack
  not biting a target with MF_SHADOW, p_enemy.c:943) first differs over DSIM49 at the capture of its
  shadow_bite_state.txt V row, whose DSIM48 digest its DSIM48 projection repeats.

Tic convention (owner): a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/wire33_state.txt  DOOM-WIRE33-STATE-v1: per item an I row (shadow_bite_state.txt's columns), a C row
                                    per capture (tests/reference/wire29_state.txt's state digest over DSIM49), and a V
                                    row per variant (its first differing capture and its DSIM49 digest there).

--selftest clears MF_SHADOW from the player's body in the dump of each item's first bite in memory and requires that
capture's DSIM49 digest, and only it, to change; and requires compare48 to refuse a DSIM49 capture with one more byte
changed. --emit DIR writes every DSIM49 capture of the genuine runs as DIR/<item>/<capture:05>.bin, for
shadow_bite_genuine_tests' reader check.

    wire33_goldens.py [--check] [--selftest] [--work DIR] [--cc CC] [--emit DIR]
"""
import argparse, hashlib, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire33 as E33  # noqa: E402  the DSIM49 encoder
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: clean)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, game_mode, driver_text)
import wire32_goldens as W32G        # noqa: E402  (read-only: project, the DSIM48 projection)
import shadow_bite_wad as SB         # noqa: E402  (read-only: the rooms and items)
import shadow_bite_goldens as SBG    # noqa: E402  (read-only: ITEMS, VARIANTS, facts, without_shadow)

STATE, SCHEMA = ROOT / 'tests/reference/wire33_state.txt', 'DOOM-WIRE33-STATE-v1'
SHADOW = ROOT / 'tests/reference/shadow_bite_state.txt'
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def golden48():
    """shadow_bite_state.txt's I rows, C rows and V rows: {item: (I fields, [digests])}, {(variant, item): (k, d)}."""
    items, variants = {}, {}
    for line in SHADOW.read_text().splitlines():
        f = line.split(',')
        if f[0] == 'I': items[f[1]] = (f, [])
        elif f[0] == 'C': items[f[1]][1].append(f[3])
        elif f[0] == 'V': variants[(f[1], f[2])] = (int(f[3]), f[4])
    return items, variants


def project(name, r, inputs, out, pins=True):
    """(DSIM48 digests, DSIM49 digests, map digest): wire32_goldens.project as it is, then with level_snapshot_wire33 as
    its encoder module, each capture's bytes written under out/48 and out/49 and compared there."""
    shutil.rmtree(out, ignore_errors=True)
    c48, mapg, _ = W32G.project(name, r, inputs, emit=out / '48', pins=pins)
    real, W32G.E = W32G.E, E33
    try: c49, mapg49, _ = W32G.project(name, r, inputs, emit=out / '49', pins=pins)
    finally: W32G.E = real
    if mapg49 != mapg: sys.exit(f'{name}: the map digests differ')
    for j in range(len(c48)):
        b48, b49 = ((out / v / name / f'{j:05d}.bin').read_bytes() for v in ('48', '49'))
        try: E33.compare48(b49, b48)
        except AssertionError: sys.exit(f'{name}: DSIM49 capture {j} is not DSIM48\'s with the three values')
    return c48, c49, mapg


def item_record(name, bins, faulty, inputs, work, selftest, emit, g48, v48):
    data, tics = WAD.lump(name)
    s = W30G.run(bins['strict'], name, inputs, work, '_strict')
    if not G.clean(s): sys.exit(f'{name}: the strict run is not clean: {s["stderr"][-300:]}')
    i48, caps48 = g48[name]
    dumps = sha(''.join(s['digests']))
    if dumps != i48[8]: sys.exit(f'{name}: the dump set differs from shadow_bite_state.txt\'s')
    c48, caps, mapg = project(name, s, inputs, work / 'captures')
    if c48 != caps48: sys.exit(f'{name}: the DSIM48 projection differs from shadow_bite_state.txt\'s C rows')
    if emit:
        shutil.copytree(work / 'captures' / '49' / name, emit / name, dirs_exist_ok=True)
    tests = []
    if selftest:
        _shadow, _melee, bite = SBG.facts(name, s)
        real, load = SBG.without_shadow(s['names'][bite])
        L.Dump = load
        try: alt = project(name, s, inputs, work / 'selftest')[1]
        finally: L.Dump = real
        tests.append((f'MF_SHADOW cleared in capture {bite} of {name}', [j for j, (a, b) in enumerate(zip(caps, alt)) if a != b] == [bite]))
        b48, b49 = ((work / 'captures' / v / name / f'{bite:05d}.bin').read_bytes() for v in ('48', '49'))
        bad = b49[:-1] + bytes([b49[-1] ^ 1])
        try: E33.compare48(bad, b48); refused = False
        except AssertionError: refused = True
        tests.append((f'compare48 refuses capture {bite} of {name} with its last byte changed', refused))
    variants = []
    for v, binary in faulty.items():
        r = W30G.run(binary, name, inputs, work, f'_{v}')
        if not G.clean(r): sys.exit(f'{name}: the {v} run is not clean')
        a48, a49, _ = project(name, r, inputs, work / 'variant', pins=False)
        k = next((j for j, (a, b) in enumerate(zip(caps, a49)) if a != b), None)
        if (k, a48[k] if k is not None else None) != v48[(v, name)]:
            sys.exit(f'variant {v}: {name} first differs at {k}, not at its shadow_bite_state.txt V row')
        variants.append((v, k, a49[k]))
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=W30G.game_mode(s), episode=data[2], map=data[3], skill=data[1], tics=tics,
                run_captures=len(s['digests']), dumps=dumps, captures=caps, mapg=mapg, wads=';'.join(WAD.wads(name)),
                variants=variants), tests


def state_text(recs):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire33_goldens.py: the genuine Episode 2 runner (strict build, wire 30\'s slot '
            'observer; the dump sets of shadow_bite_state.txt) and the independent DSIM49 encoder '
            'level_snapshot_wire33.py (wire 32\'s projection with the version 49, profile 33 and the wire-33 context); '
            'never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(W30G.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the DSIM49 capture without map.* and events.* (level_compare.stripped framing) followed by '
            'its events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#dumps,SHA-256 of the concatenated SHA-256 hex digests of the strict run\'s dump files, load first',
            '#columns,I,item,game_mode,episode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,capture,state_sha256',
            '#columns,V,variant,item,first_differing_capture,variant_state_sha256 (shadow_bite_goldens.VARIANTS: faceshadow '
            'p_enemy.c:794-795, shadowmiss p_enemy.c:943)']
    rows = []
    for r in recs:
        seq = sha(b''.join(bytes.fromhex(c) for c in r['captures']))
        rows.append(f"I,{r['name']},{r['mode']},{r['episode']},{r['map']},{r['skill']},{r['tics']},{r['run_captures']},"
                    f"{r['dumps']},{len(r['captures'])},{r['wads']},{r['mapg']},{seq}")
        rows += [f"C,{r['name']},{j},{d}" for j, d in enumerate(r['captures'])]
    rows += [f"V,{v},{r['name']},{k},{d}" for r in recs for v, k, d in r['variants']]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'wire33_goldens')
    ap.add_argument('--cc', default='cc'); ap.add_argument('--emit', type=Path)
    a = ap.parse_args()
    work = a.work.resolve()
    for d in (work, a.emit.resolve() if a.emit else None):
        if d and (d == ROOT or ROOT in d.parents): sys.exit('--work and --emit must lie outside the repository')
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **SB.files()}.items(): (inputs / n).write_bytes(b)
    SB.install()
    bins = {'strict': W30G.build(work, a.cc, 'strict')}
    faulty = {v: B.variant(v, reps, work / 'build', a.cc) for v, (reps, _items, _what) in SBG.VARIANTS.items()}
    g48, v48 = golden48()
    recs, tests = [], []
    for name in SBG.ITEMS:
        r, t = item_record(name, bins, faulty, inputs, work, a.selftest, a.emit and a.emit.resolve(), g48, v48)
        recs.append(r); tests += t
        print(f"{name}: E{r['episode']}M{r['map']}, {len(r['captures'])} captures, DSIM49 equal to DSIM48 but for the "
              f"three values at every capture" + ''.join(f'; {v} first differs at capture {k}' for v, k, _d in r['variants']))
    for what, ok in tests:
        print(f'selftest {"pass" if ok else "FAIL"}: {what}')
        if not ok: return 1
    if a.selftest and len(tests) != 2 * len(SBG.ITEMS): print('selftest FAIL: not every item was checked'); return 1
    text = state_text(recs)
    if a.check:
        if not STATE.exists() or STATE.read_text() != text:
            print(f'{STATE.relative_to(ROOT)} differs from the regenerated text'); return 1
        print(f'{STATE.name} matches ({len(recs)} items, {sum(len(r["captures"]) for r in recs)} captures)')
    else:
        STATE.write_text(text)
        print(f'wrote {STATE.relative_to(ROOT)} ({len(recs)} items, {sum(len(r["captures"]) for r in recs)} captures)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
