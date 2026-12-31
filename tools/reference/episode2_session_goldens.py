#!/usr/bin/env python3
"""The Episode 2 session items over DSIM49, the vanilla profile's schema, for the Rust comparisons row for row
(crates/doom-game/tests/genuine_episode2_session.rs). Expected values come from the genuine linuxdoom-1.10 runner and the
independent DSIM49 encoder level_snapshot_wire33.py, never from Rust output.

Items, runs, variants and checks are m7a_session_goldens.py's (imported read-only, no file of its changes): the Episode 2
runner with the slot observer and the later-load dumps in the strict, overflow and address builds (address with
ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer coverage), dumps, observer rows and streams identical
and a clean exit; each rendered item again at its screen sizes; the e2 items' rows equal to tests/reference/e2_genuine.txt;
the altered engines' first differing places. Only the projection is replaced, in memory: m7a_session_goldens.levels takes
level_snapshot_wire33's projector and episode1_session_goldens.digest, the DSIM49 state digest. BOSSE2M8's captures must be
its C rows of tests/reference/episode2_items_state.txt, which episode2_item_goldens.py makes from a run of its own.

The session, sound, E2, frame and pause streams hold no DSIM version. They stay in tests/reference/m7a_session/, where the
Rust test reads them, and every run of this tool requires the regenerated ones to equal them.

--selftest: m7a_session_goldens.py's four (an extra P_Random draw, a flipped pixel, a changed session row, level.episode 1 in
one capture), each over DSIM49, and one digest of CHAIN2 changed in memory, which the comparison must name.

Outputs (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/episode2_session.txt         DOOM-EPISODE2-SESSION-v1: I, L, V and S rows (the #columns lines)
  tests/reference/episode2_session/ITEM.dsim49 C rows: level, capture, session tic, state digest

    episode2_session_goldens.py [--check] [--selftest] [--work DIR] [--cc CC] [--jobs N]
    episode2_session_goldens.py --inputs DIR     check the generated inputs against e2_inputs.txt and m7a_session_inputs.txt
                                                 and write them under DIR (for the Rust test)
"""
import argparse, concurrent.futures, shutil, sys, types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot_wire33 as E49  # noqa: E402  the DSIM49 encoder
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: VARIANTS, GENUINE)
import e2_wad as WAD                 # noqa: E402  (read-only)
import episode1_session_goldens as E1  # noqa: E402  (read-only: digest; its install() is not called)
import m7a_session_goldens as M7G    # noqa: E402  (read-only: record, variant_row, selftests, files_of, index_text, compare)
import m7a_session_wad as M7         # noqa: E402  (read-only)
import wire31_carry as CARRY         # noqa: E402  (read-only: build)

REF = ROOT / 'tests/reference'
INDEX, SCHEMA, DIR = REF / 'episode2_session.txt', 'DOOM-EPISODE2-SESSION-v1', REF / 'episode2_session'
STREAMS, STATES = REF / 'm7a_session', REF / 'episode2_items_state.txt'
NAMES = M7G.PINNED + M7G.NEW


def item_captures(name):
    """The digests of `name`'s C rows in episode2_items_state.txt."""
    return [f[3] for f in (l.split(',') for l in STATES.read_text().splitlines()) if f[0] == 'C' and f[1] == name]


def over_dsim49():
    """m7a_session_goldens' projector, state digest and pinned captures over DSIM49, in memory."""
    M7G.E, M7G.W32G, M7G.wire32_captures = E49, types.SimpleNamespace(digest=E1.digest), item_captures


def write_inputs(out):
    """The generated files of both WAD tools under `out`, each tool's first compared with its digest file."""
    sets = [(m, m.files()) for m in (WAD, M7)]
    for m, fs in sets:
        if m.INPUTS.read_text() != m.inputs_text(fs): sys.exit(f'{m.INPUTS.name} differs from the generated files')
    out.mkdir(parents=True, exist_ok=True)
    for _m, fs in sets:
        for n, b in fs.items(): (out / n).write_bytes(b)
    return sum(len(fs) for _m, fs in sets)


def index_text(recs, variants, tests):
    """m7a_session_goldens.index_text under this file's name and schema, the columns of a state digest named dsim49_*."""
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/episode2_session_goldens.py: the genuine Episode 2 runner (strict build; overflow and '
            'address identical) and the independent DSIM49 encoder; never from Rust output']
    text = M7G.index_text(recs, variants, tests).split('\n', 2)[2]
    if text.count(',dsim48_') != 3: sys.exit('m7a_session_goldens names its state columns differently')
    return '\n'.join(head) + '\n' + text.replace(',dsim48_', ',dsim49_')


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--inputs', type=Path, help='write the generated inputs under DIR and stop')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'episode2_session')
    ap.add_argument('--cc', default='cc'); ap.add_argument('--jobs', type=int, default=2)
    a = ap.parse_args()
    for d in (x.resolve() for x in (a.work, a.inputs) if x):
        if d == ROOT or ROOT in d.parents: sys.exit('--work and --inputs must lie outside the repository')
    if a.inputs: print(f'wrote {write_inputs(a.inputs.resolve())} files under {a.inputs}, equal to their digests'); return 0
    work = a.work.resolve()
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    write_inputs(inputs)
    M7.install()
    over_dsim49()
    bins = {b: CARRY.build(work, a.cc, b) for b in M7G.BUILDS}
    genuine = [l.split(',') for l in G.GENUINE.read_text().splitlines() if l.startswith('V,')]
    todo = [(v, reps, n) for v, (reps, items, _w) in {**M7G.RERUN, **M7G.VARIANTS}.items() for n in items]
    todo += [(f[1], G.VARIANTS[f[1]][0], f[2]) for f in genuine if f[2] in M7G.PINNED]
    vbins = {v: B.variant(v, reps, work / 'build', a.cc) for v, reps in dict((v, reps) for v, reps, _n in todo).items()}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        recs = {r['name']: r for r in ex.map(lambda n: M7G.record(n, bins, inputs, work), NAMES)}
        variants = sorted(ex.map(lambda t: M7G.variant_row(t[0], vbins[t[0]], t[2], recs, inputs, work), todo), key=lambda x: x[:2])
    fails = [f for r in recs.values() for f in r['fails']] + M7G.twin_fails(recs)
    place = {(f[1], f[2]): f[3:6] for f in genuine}
    fails += [f'variant {x[0]}: {x[1]} not at its e2_genuine.txt place' for x in variants
              if place.get(x[:2], [x[2], str(x[3]), x[5]]) != [x[2], str(x[3]), x[5]]]
    for n, r in recs.items(): print(f"{n}: {r['tics']} tics, {[len(v['captures']) for v in r['levels']]} captures by level")
    for x in variants: print(f'variant {x[0]}: {x[1]} first differs at {x[2]} {x[3]} ({x[4]}), DSIM49 {x[6]}')
    files = M7G.files_of(recs)
    states = {n.replace('.dsim48', '.dsim49'): t for n, t in files.items() if n.endswith('.dsim48')}
    streams = {n: t for n, t in files.items() if not n.endswith('.dsim48')}
    read = lambda d, ext: {p.name: p.read_text() for p in d.glob('*') if not p.name.endswith(ext)}
    fails += [f'{STREAMS.name}/{n}: a stream differs from the committed one'
              for n in M7G.compare(streams, read(STREAMS, '.dsim48'))]
    tests = []
    if a.selftest:
        tests = [(w, d.replace('DSIM48', 'DSIM49'), ok) for w, d, ok in M7G.selftests(bins, recs, inputs, work, files)]
        rows = states['CHAIN2.dsim49'].splitlines(keepends=True)
        rows[40] = rows[40][:-2] + ('0' if rows[40][-2] != '0' else '1') + '\n'
        bad = M7G.compare({**states, 'CHAIN2.dsim49': ''.join(rows)}, states)
        tests.append(('one state digest of CHAIN2 changed in memory', f'the comparison names {" ".join(bad)}', bad == ['CHAIN2.dsim49:41']))
    for w, d, ok in tests: print(f'selftest {"pass" if ok else "FAIL"}: {w}: {d}')
    fails += [f'selftest: {w}' for w, _d, ok in tests if not ok]
    if a.selftest and len(tests) != 5: fails.append(f'{len(tests)} self-tests of 5')
    shutil.rmtree(work / 'runs', ignore_errors=True)
    if fails: print('\n'.join(['FAILURES:'] + fails)); return 1
    text = index_text(recs, variants, tests)
    count = f'{len(recs)} items, {sum(t.count(chr(10)) - 1 for t in states.values())} captures, {len(variants)} variant rows'
    if a.check:
        old = INDEX.read_text() if INDEX.exists() else ''
        if not a.selftest: old = ''.join(l for l in old.splitlines(keepends=True) if not l.startswith('S,'))
        bad = M7G.compare({INDEX.name: text, **states}, {INDEX.name: old, **read(DIR, '.txt')})
        if bad: print(f'differs from the regenerated text: {", ".join(bad)}'); return 1
        print(f'{INDEX.name}, {len(states)} state files and {len(streams)} stream files match ({count}, {len(tests)} self-tests)')
    else:
        if not a.selftest: sys.exit('write with --selftest: the index holds its S rows')
        DIR.mkdir(exist_ok=True)
        for n, t in states.items(): (DIR / n).write_text(t)
        INDEX.write_text(text)
        print(f'wrote {INDEX.relative_to(ROOT)} and {len(states)} files ({count}, {len(tests)} self-tests)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
