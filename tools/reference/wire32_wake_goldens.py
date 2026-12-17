#!/usr/bin/env python3
"""The wake items of tools/reference/wire32_wad.py (WAKEHIT, WAKEROCK) against the genuine engine over DSIM46 and DSIM47,
the formats of policies 30 and 31, and its berserk item (BERFULL) over DSIM47. Expected values come from the genuine linuxdoom-1.10 runner and the frozen independent
encoders (tools/reference/wire30_goldens.py's DSIM46 projection and tools/reference/wire31_goldens.py's DSIM47
projection, both imported read-only), never from Rust output.

A sleeping monster woken by damage in its spawn state runs its see state's A_Chase at once (p_inter.c:912-914); when the
damage comes from the player (the players phase) or a missile (the missile's turn), its chase step can cross a W1 plat
line (10), which the original clears at once (p_spec.c:579-583). These rows let the Rust tests show where policies 30 and
31, which do not apply that clear, first differ from the genuine engine, and that they there equal the genuine engine
with that clear removed (the platkeep variant of tools/reference/wire32_goldens.py, p_spec.c:582, read-only).

BERFULL takes berserk packs at full health (P_GivePower ignores P_GiveBody's result, p_inter.c:319-323; above 100 health
P_GiveBody returns before its cap, 233-238). Berserk is a wire 31 thing, so the item is also pinned over DSIM47, the format
of policy 31 (berserk is not admitted under policy 30); it has no variant row.

The runner is wire 30's (wire30_goldens.build and run, read-only); each item's strict run must be the one
tests/reference/wire32_state.txt pins (its I row's tics, run captures and dump set digest). Inputs are
tools/reference/e2_wad.py's and wire32_wad.py's generated files, written under --work.

Tic convention (owner): a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/wire32_wake_state.txt  DOOM-WIRE32-WAKE-STATE-v1: per item and format an I row (item, format DSIM46 or
                                         DSIM47, game mode, map, skill, session tics, run captures, dump set digest,
                                         captures, WAD list, map digest, sequence digest), a C row per capture
                                         (tests/reference/wire29_state.txt's state digest over that format) and, for the
                                         wake items, a V row (the platkeep variant's first differing capture and its
                                         digest there).

--selftest sets the plat line back to its special in one dump of each wake item in memory, the dump whose line reads 0
first, and requires that capture's digest, and only it, to change in both formats: the line's special is in the digest.
For BERFULL it sets the strength counter back to its value before the dump where a second pack resets it, and requires
the same of that capture over DSIM47.

    wire32_wake_goldens.py [--check] [--selftest] [--work DIR] [--cc CC]
"""
import argparse, hashlib, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: clean)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, project, game_mode, driver_text)
import wire31_goldens as W31G        # noqa: E402  (read-only: project)
import wire32_goldens as W32G        # noqa: E402  (read-only: NEW_VARIANTS)
import wire32_wad as W32             # noqa: E402  (read-only: the rooms and items)

STATE, SCHEMA = ROOT / 'tests/reference/wire32_wake_state.txt', 'DOOM-WIRE32-WAKE-STATE-v1'
PINNED = ROOT / 'tests/reference/wire32_state.txt'
LINE = 8                             # the W1 plat line of wire32_wad.wake_line (its only line with a special)
FORMATS = (('DSIM46', W30G.project), ('DSIM47', W31G.project))   # each returns [capture digests], the map digest, ...
ITEMS = {'WAKEHIT': (FORMATS, 'platkeep'), 'WAKEROCK': (FORMATS, 'platkeep'), 'BERFULL': (FORMATS[1:], None)}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def pinned():
    """The I rows of tests/reference/wire32_state.txt by item: tics, run captures, dump set digest."""
    out = {}
    for line in PINNED.read_text().splitlines():
        f = line.split(',')
        if f[0] == 'I': out[f[1]] = dict(tics=int(f[6]), run_captures=int(f[7]), dumps=f[8])
    return out


def first_clear(r):
    """The first capture whose dump has the plat line at 0, and the perturbation that sets it back to 10."""
    for j, n in enumerate(r['names']):
        if L.Dump(str(r['dumps'] / n)).lines[LINE]['special'] == 0:
            def keep(d): d.lines[LINE]['special'] = 10
            return j, keep
    sys.exit('the plat line is never cleared')


def first_reset(r):
    """The first capture whose dump has the strength counter (pw1) below the one before, and the perturbation that sets
    it back to that earlier value."""
    before = None
    for j, n in enumerate(r['names']):
        pw = L.Dump(str(r['dumps'] / n)).players[0]['pw1']
        if before is not None and 0 < pw < before:
            def keep(d, v=before): d.players[0]['pw1'] = v
            return j, keep
        before = pw
    sys.exit('the strength counter is never reset')


def item_records(name, genuine, faulty, inputs, work, pin, selftest):
    data, tics = WAD.lump(name)
    formats, variant = ITEMS[name]
    r = W30G.run(genuine, name, inputs, work)
    got = dict(tics=tics, run_captures=len(r['digests']), dumps=sha(''.join(r['digests'])))
    if not G.clean(r) or got != pin: sys.exit(f'{name}: the run is not wire32_state.txt\'s: {got} against {pin}')
    v = variant and W30G.run(faulty, name, inputs, work, '_platkeep')
    if v and not G.clean(v): sys.exit(f'{name}: the platkeep run is not clean')
    (point, perturb), recs, tests = (first_clear if variant else first_reset)(r), [], []
    for label, proj in formats:
        try:
            caps, mapg, *_ = proj(name, r, inputs)
            alt = v and proj(name, v, inputs)[0]
        except L.ProjectionError as e:
            sys.exit(f'{name}: the {label} encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
        k = v and next((j for j, (a, b) in enumerate(zip(caps, alt)) if a != b), None)
        if v and k is None: sys.exit(f'{name}: the platkeep variant equals the genuine run over {label}')
        recs.append(dict(name=name, format=label, mode=W30G.game_mode(r), map=data[3], skill=data[1], tics=tics,
                         run_captures=got['run_captures'], dumps=got['dumps'], captures=caps, mapg=mapg,
                         wads=';'.join(WAD.wads(name)), variant=v and (k, alt[k])))
        if selftest:
            bumped = proj(name, r, inputs, (point, perturb))[0]
            tests.append((name, label, point, [j for j, (a, b) in enumerate(zip(caps, bumped)) if a != b]))
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return recs, tests


def state_text(recs):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire32_wake_goldens.py: the genuine Episode 2 runner (strict build, wire 30\'s slot '
            'observer) and the frozen independent encoders of wire30_goldens.py (DSIM46) and wire31_goldens.py (DSIM47); '
            'never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(W30G.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the capture without map.* and events.* (level_compare.stripped framing) followed by its '
            'events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#dumps,the dumps_sha256 of the item\'s I row in tests/reference/wire32_state.txt',
            '#columns,I,item,format,game_mode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,format,capture,state_sha256',
            '#columns,V,variant,item,format,first_differing_capture,variant_state_sha256 (platkeep: '
            'wire32_goldens.NEW_VARIANTS, p_spec.c:582)']
    rows = []
    for r in recs:
        seq = sha(b''.join(bytes.fromhex(c) for c in r['captures']))
        rows.append(f"I,{r['name']},{r['format']},{r['mode']},{r['map']},{r['skill']},{r['tics']},{r['run_captures']},"
                    f"{r['dumps']},{len(r['captures'])},{r['wads']},{r['mapg']},{seq}")
        rows += [f"C,{r['name']},{r['format']},{j},{d}" for j, d in enumerate(r['captures'])]
    rows += [f"V,platkeep,{r['name']},{r['format']},{r['variant'][0]},{r['variant'][1]}" for r in recs if r['variant']]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'm7a' / 'wire32_wake_goldens')
    ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **W32.files()}.items(): (inputs / n).write_bytes(b)
    W32.install()
    genuine = W30G.build(work, a.cc)
    faulty = B.variant('platkeep', W32G.NEW_VARIANTS['platkeep'][0], work / 'build', a.cc)
    pins, recs, tests = pinned(), [], []
    for name in ITEMS:
        rs, ts = item_records(name, genuine, faulty, inputs, work, pins[name], a.selftest)
        recs += rs; tests += ts
        for r in rs:
            print(f"{name}: {r['format']}, {len(r['captures'])} captures, the run of wire32_state.txt"
                  + (f"; platkeep first differs at capture {r['variant'][0]}" if r['variant'] else ''))
    for name, label, j, changed in tests:
        ok = changed == [j]
        what = 'the strength counter' if name == 'BERFULL' else 'the plat line'
        print(f'selftest {"pass" if ok else "FAIL"}: {what} of capture {j} of {name} set back over {label}: '
              f'digests changed at {changed}')
        if not ok: return 1
    if a.selftest and len(tests) != sum(len(f) for f, _ in ITEMS.values()):
        print('selftest FAIL: not every item was checked'); return 1
    text = state_text(recs)
    if a.check:
        if not STATE.exists() or STATE.read_text() != text:
            print(f'{STATE.relative_to(ROOT)} differs from the regenerated text'); return 1
        print(f'{STATE.name} matches ({len(ITEMS)} items, {sum(len(r["captures"]) for r in recs)} captures)')
    else:
        STATE.write_text(text)
        print(f'wrote {STATE.relative_to(ROOT)} ({len(ITEMS)} items, {sum(len(r["captures"]) for r in recs)} captures)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
