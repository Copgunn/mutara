#!/usr/bin/env python3
"""The Episode 2 item families against the genuine engine over DSIM49, the vanilla profile's schema. Expected values come
from the genuine linuxdoom-1.10 runner and the independent DSIM49 encoder level_snapshot_wire33.py, never from Rust output.

Families, each run by the functions of the generator named (imported read-only, no file of theirs changes): `specials`
(wire30_goldens.py: line and sector specials), `things` (wire31_goldens.py: weapons, keys, powers, decorations), `monsters`
(wire32_goldens.py: Lost Soul, Cacodemon, Cyberdemon, floating, boss deaths, a monster woken by damage, berserk at full
health), `shadow` (shadow_bite_goldens.py: a bite on a body with MF_SHADOW) and the two-level items of wire31_carry.py. Their
builds, runs, variants and checks are theirs unchanged: the Episode 2 runner with the slot observer; the e2 items' dump sets
equal to tests/reference/e2_genuine.txt; every other item in the strict, overflow and address builds (the address runs with
ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer coverage), dumps and streams identical but for a
declared stop; each e2 variant first differing at its e2 capture; each other variant differing. Only the projection is
replaced, in memory: every capture goes through wire32_goldens.project with level_snapshot_wire33 as its encoder (the
carried levels through wire31_carry.levels with the same encoder), which also stops the tool where a genuine run reads a
freed mobj that no T row names.

Tic convention: a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/episode2_items_state.txt  DOOM-EPISODE2-ITEMS-STATE-v1: per item an I row and its C rows (the state
      digest of tests/reference/wire29_state.txt over DSIM49), then V rows (a variant's first differing capture and its
      digest there; place `new` for a variant e2_genuine.txt does not have, `signal` for one that dies by that signal), U
      rows (a build's stop), T rows (the session tic a port must refuse, read from the strict run's dumps) and the
      `shadow` items' S and M rows (shadow_bite_goldens.facts, read from the strict run's dumps).
  tests/reference/episode2_carry_state.txt  DOOM-EPISODE2-CARRY-STATE-v1: the rows of wire31_carry.py over DSIM49.

--selftest runs the families' own: one dump field, the episode, the player's MF_SHADOW or his strength changed in one
capture in memory must change that capture's digest and no other; a signal variant's check must refuse a changed prefix and
a normal exit; an unnamed freed read must be fatal. --emit DIR writes every DSIM49 capture of the genuine runs as
DIR/<item>/<n:05>.bin (a two-level item's levels on end). --inputs DIR checks the generated inputs against their digests
(e2_inputs.txt and each family's) and writes them for the Rust run.

    episode2_item_goldens.py [--check] [--selftest] [--work DIR] [--cc CC] [--emit DIR]
    episode2_item_goldens.py --inputs DIR
"""
import argparse, shutil, sys
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire33 as E49  # noqa: E402  the DSIM49 encoder
import e2_build as B                 # noqa: E402
import e2_goldens as G               # noqa: E402
import e2_wad as WAD                 # noqa: E402
import wire30_goldens as SPECIALS    # noqa: E402
import wire31_goldens as THINGS      # noqa: E402
import wire32_goldens as MONSTERS    # noqa: E402
import wire31_carry as CARRY         # noqa: E402
import shadow_bite_goldens as SHADOW  # noqa: E402
import wire30_wad, wire31_wad, wire32_wad, shadow_bite_wad  # noqa: E401,E402

ITEMS, ITEMS_SCHEMA = ROOT / 'tests/reference/episode2_items_state.txt', 'DOOM-EPISODE2-ITEMS-STATE-v1'
LEVELS, LEVELS_SCHEMA = ROOT / 'tests/reference/episode2_carry_state.txt', 'DOOM-EPISODE2-CARRY-STATE-v1'
INPUTS = (WAD, wire30_wad, wire31_wad, wire32_wad, shadow_bite_wad)
BUILDS = ('strict', 'overflow', 'address')
sha = SPECIALS.sha
project_monsters, carry_digest = MONSTERS.project, THINGS.digest
EMIT = SimpleNamespace(dir=None, done=set(), levels=None)


def genuine(name, r):
    """Whether `r` is a run of the unchanged engine (the generators tag a variant's run directory with its name)."""
    return Path(r['dumps']).parent.name in (name, f'{name}_strict')


def project(name, r, inputs, perturb=None, emit=None, pins=True):
    """wire32_goldens.project over DSIM49; a genuine run's first projection also writes its captures under --emit."""
    out = EMIT.dir if genuine(name, r) and name not in EMIT.done else None
    if out: EMIT.done.add(name)
    return project_monsters(name, r, inputs, perturb, out, pins)


def project_dumps(name, r, inputs, perturb=None):
    """`project` with the interface of the specials' and the things' (`perturb` alters a dump, not the projector)."""
    if perturb is None: return project(name, r, inputs, pins=genuine(name, r))[:2]
    load, at = L.Dump, r['names'][perturb[0]]
    def changed(path):
        d = load(path)
        if Path(path).name == at: perturb[1](d)
        return d
    L.Dump = changed
    try: return project(name, r, inputs)[:2]
    finally: L.Dump = load


def digest_level(fields):
    if EMIT.levels is not None: EMIT.levels.append(L.encode(fields, E49.VERSION))
    return carry_digest(fields)


class Carried(E49.Projector):
    """The projector as wire31_carry.levels calls it, which names no episode: its levels are E2M1 and E2M2."""
    def __init__(self, *args): super().__init__(*args, episode=2)


def over_dsim49():
    """Replaces the families' projections in memory (module documentation)."""
    MONSTERS.E, MONSTERS.project = E49, project
    SPECIALS.project = THINGS.project = project_dumps
    CARRY.E = THINGS.E = SimpleNamespace(Projector=Carried, VERSION=E49.VERSION)
    THINGS.digest = digest_level


def write_inputs(out):
    """The generated files of every family under `out`, each generator's first compared with its digest file."""
    sets = [(m, m.files()) for m in INPUTS]        # before any install: e2_wad.files() lists its tables
    for m, fs in sets:
        if m.INPUTS.read_text() != m.inputs_text(fs): sys.exit(f'{m.INPUTS.name} differs from the generated files')
    out.mkdir(parents=True, exist_ok=True)
    for _m, fs in sets:
        for n, b in fs.items(): (out / n).write_bytes(b)
    return sum(len(fs) for _m, fs in sets)


def items(work, cc, inputs, selftest):
    """[(family, record)], the V rows, the U rows and the selftests (what, passed) of the single-level items."""
    bins = {b: SPECIALS.build(work, cc, b) for b in BUILDS}
    pin, recs, variants, stops, tests = SPECIALS.pinned(), [], [], [], []
    first = lambda t: [(f'capture {t[1]} of {t[0]} changed: digests changed at {t[2]}', t[2] == [t[1]])] if t else []

    def add(family, r):
        recs.append((family, r))
        print(f"{family} {r['name']}: {len(r['captures'])} captures" + (f", T {r['pin']}" if r.get('pin') else ''), flush=True)

    for family, mod in (('specials', SPECIALS), ('things', THINGS), ('monsters', MONSTERS)):
        own = {}
        for name in mod.ITEMS:
            r, t = mod.item_record(name, bins['strict'], inputs, work, pin[name], selftest and not own)
            own[name] = r; add(family, r); tests += first(t)
        for name in mod.NEW:
            if mod is THINGS: r = mod.new_record(name, bins, inputs, work)
            elif mod is SPECIALS: r, u = mod.new_record(name, bins, inputs, work); stops += u
            else:
                r, t = mod.new_record(name, bins, inputs, work, selftest=selftest)
                if t: tests.append((f'{name} projected without its T row: {t[2]}', bool(t[2])))
            own[name] = r; add(family, r)
        if mod is MONSTERS:
            rows, more = mod.variant_rows(work, cc, inputs, own, selftest)
            tests += [(f'{v}: ' + ('every unit rebuilt with no change' if what == 'header' else what), ok) for what, v, ok in more]
        else: rows = mod.variant_rows(work, cc, inputs, own)
        variants += rows
    faulty = {v: B.variant(v, reps, work / 'build', cc) for v, (reps, _items, _what) in SHADOW.VARIANTS.items()}
    for name in SHADOW.ITEMS:
        r, t = SHADOW.item_record(name, bins, faulty, inputs, work, selftest)
        add('shadow', r); tests += first(t)
        variants += [(v, name, 'new', k, d) for v, k, d in r['variants']]
    return recs, variants, stops, tests


def items_text(recs, variants, stops):
    head = [f'#schema,{ITEMS_SCHEMA}',
            '#generator,tools/reference/episode2_item_goldens.py: the genuine Episode 2 runner (strict build with the slot '
            'observer) and the independent DSIM49 encoder tools/reference/level_snapshot_wire33.py; never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(SPECIALS.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the DSIM49 capture without map.* and events.* (level_compare.stripped framing) followed by '
            'its events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#columns,I,item,family,game_mode,episode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,capture,state_sha256',
            '#columns,V,variant,item,place,first_differing_capture,variant_state_sha256 (place: stream:place of '
            'e2_genuine.txt, - when every capture is equal; new; signal: died by the named signal before that capture)',
            '#columns,U,item,build,file:line,runtime_error,captures_written (that build\'s run ended there)',
            '#columns,T,item,refusal_tic,fact (the PINS of wire30_goldens, wire31_goldens and wire32_goldens)',
            '#columns,S,item,first_capture_with_MF_SHADOW_on_the_player,pw_invisibility_there',
            '#columns,M,item,capture,melee_state_entered,health_before,health_after,prndindex_before,prndindex_after '
            '(before: the capture before; S_SARG_ATK1 and ATK2 run A_FaceTarget, ATK3 A_SargAttack, info.c:621-623)']
    place = {'w30': 'new', 'w31': 'new', 'w32': 'new', 'w32signal': 'signal'}
    rows = []
    for family, r in recs:
        rows.append(f"I,{r['name']},{family},{r['mode']},{r.get('episode', 2)},{r['map']},{r['skill']},{r['tics']},"
                    f"{r['run_captures']},{r['dumps']},{len(r['captures'])},{r['wads']},{r['mapg']},"
                    f"{sha(b''.join(bytes.fromhex(c) for c in r['captures']))}")
        rows += [f"C,{r['name']},{j},{d}" for j, d in enumerate(r['captures'])]
    rows += [f'V,{v},{n},{place.get(p, p)},{k},{d}' for v, n, p, k, d in variants]
    rows += [f'U,{n},{b},{at},{msg},{c}' for n, b, at, msg, c in stops]
    rows += [f"T,{r['name']},{r['pin'][0]},{r['pin'][1]}" for _f, r in recs if r.get('pin')]
    for _f, r in recs:
        if 'melee' not in r: continue
        rows.append(f"S,{r['name']},{','.join(map(str, r['shadow']))}")
        rows += [f"M,{r['name']},{','.join(map(str, m))}" for m in r['melee']]
    return '\n'.join(head + rows) + '\n'


def carry(work, cc, inputs, selftest):
    """wire31_carry's items {name: (record, levels, variants)} over DSIM49 and the selftest."""
    bins = {b: CARRY.build(work, cc, b) for b in BUILDS}
    faulty = {v: B.variant(v, reps, work / 'build', cc) for v, (reps, _items, _what) in CARRY.VARIANTS.items()}
    out, tests = {}, []
    differ = lambda a, b: [(k, j) for k in range(2) for j, (x, y) in enumerate(zip(a[k]['captures'], b[k]['captures'])) if x != y]
    for n in wire31_wad.CARRY:
        runs = {b: CARRY.run(bins[b], inputs, work, f'_{b}', n) for b in BUILDS}
        s = runs['strict']
        if any(not G.clean(r) or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS) for r in runs.values()):
            sys.exit(f'{n}: a build is not clean or not identical to the strict run')
        EMIT.levels = [] if EMIT.dir else None
        lv = CARRY.levels(s, inputs, name=n)
        for j, b in enumerate(EMIT.levels or []):
            (EMIT.dir / n).mkdir(parents=True, exist_ok=True)
            (EMIT.dir / n / f'{j:05d}.bin').write_bytes(b)
        EMIT.levels = None
        if selftest:
            def keep(d): d.players[0]['pw1'] = 1
            changed = differ(lv, CARRY.levels(s, inputs, (1, 0, keep), n))
            tests.append((f'strength kept in {n}\'s second load: digests changed at (level, capture) {changed}', changed == [(1, 0)]))
        variants = []
        for v, binary in faulty.items():
            alt = CARRY.levels(CARRY.run(binary, inputs, work, f'_{v}', n), inputs, name=n)
            if not differ(lv, alt): sys.exit(f'variant {v}: {n} equals the genuine run over DSIM49')
            k, j = differ(lv, alt)[0]
            variants.append((v, k, j, alt[k]['captures'][j]))
        data, tics = WAD.lump(n)
        out[n] = (dict(mode=SPECIALS.game_mode(s), skill=data[1], tics=tics, run_captures=len(s['digests']),
                       dumps=sha(''.join(s['digests']))), lv, variants)
        print(f"carry {n}: {' and '.join(str(len(x['captures'])) for x in lv)} captures", flush=True)
        shutil.rmtree(work / 'runs', ignore_errors=True)
    return out, tests


def carry_text(out):
    head = [f'#schema,{LEVELS_SCHEMA}',
            '#generator,tools/reference/episode2_item_goldens.py: the genuine Episode 2 runner of wire31_carry.py and the '
            'independent DSIM49 encoder level_snapshot_wire33.py; never from Rust output',
            '#state,the state digest of episode2_items_state.txt; capture j of a level is its state after j level tics']
    kept = [l for l in CARRY.text(out).splitlines() if not l.startswith(('#schema', '#generator', '#state', '#tics'))]
    return '\n'.join(head + kept) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'episode2_items')
    ap.add_argument('--cc', default='cc'); ap.add_argument('--emit', type=Path); ap.add_argument('--inputs', type=Path)
    a = ap.parse_args()
    for d in (x.resolve() for x in (a.work, a.emit, a.inputs) if x):
        if d == ROOT or ROOT in d.parents: sys.exit('--work, --emit and --inputs must lie outside the repository')
    if a.inputs: print(f'wrote {write_inputs(a.inputs.resolve())} files under {a.inputs}, equal to their digests'); return 0
    work, EMIT.dir = a.work.resolve(), a.emit and a.emit.resolve()
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    write_inputs(inputs)
    for m in INPUTS[1:]: m.install()
    over_dsim49()
    recs, variants, stops, tests = items(work, a.cc, inputs, a.selftest)
    levels, more = carry(work / 'carry', a.cc, inputs, a.selftest)
    for what, ok in tests + more: print(f'selftest {"pass" if ok else "FAIL"}: {what}')
    if a.selftest and not (tests and more and all(ok for _w, ok in tests + more)): return 1
    differs = 0
    for path, text, n in ((ITEMS, items_text(recs, variants, stops), sum(len(r['captures']) for _f, r in recs)),
                          (LEVELS, carry_text(levels), sum(len(x['captures']) for _r, lv, _v in levels.values() for x in lv))):
        if not a.check: path.write_text(text)
        same = path.exists() and path.read_text() == text
        print(f'{path.relative_to(ROOT)} {"differs from the regenerated text" if not same else "matches" if a.check else "written"}'
              f' ({n} captures)')
        differs += not same
    return int(differs > 0)


if __name__ == '__main__':
    sys.exit(main())
