#!/usr/bin/env python3
"""The shadow-bite items of tools/reference/shadow_bite_wad.py (SHADBITE, SHADSPEC) against the genuine engine over DSIM48.
Expected values come from the genuine linuxdoom-1.10 runner and the frozen independent DSIM48 encoder
(tools/reference/wire32_goldens.py's projection over level_snapshot_wire32.py, imported read-only), never from Rust output.

The player takes the partial-invisibility sphere, which sets MF_SHADOW on his body (P_GivePower, p_inter.c:300-305), and a
Demon (SHADBITE) or a Spectre (SHADSPEC) bites him while it runs. Each melee state of the two (S_SARG_ATK1 to S_SARG_ATK3,
info.c:621-623) turns with A_FaceTarget, which for a target with MF_SHADOW adds (P_Random()-P_Random())<<21 to the angle
(p_enemy.c:782-796: two draws); A_SargAttack then bites if P_CheckMeleeRange holds, drawing its damage
((P_Random()%10)+1)*4 (p_enemy.c:935-948), and P_DamageMobj draws the pain chance (p_inter.c:894). The rows are a golden for
a port that admits a bite on a shadowed body.

The runner is wire 30's (wire30_goldens.build and run, read-only), with its slot observer. Each item runs in the strict,
overflow and address builds (the address runs with ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not
LeakSanitizer coverage), whose dumps and streams must be identical and clean. Inputs are tools/reference/e2_wad.py's and
shadow_bite_wad.py's generated files, written under --work.

Tic convention (owner): a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/shadow_bite_state.txt  DOOM-SHADOW-BITE-STATE-v1: per item an I row (game mode, episode, map, skill,
                                         session tics, run captures, dump set digest, projected captures, WAD list, map
                                         digest, sequence digest), a C row per capture (tests/reference/wire29_state.txt's
                                         state digest over DSIM48), an S row (the first capture whose player body
                                         carries MF_SHADOW, and pw_invisibility there), an M row per entry into a melee
                                         state read from the strict dumps (capture, state, the player's health and the
                                         random index in the capture before and in it), and a V row per variant (its
                                         first differing capture and its digest there).

Variants (exact-once replacements in the build directory, e2_goldens.v; no repository C file changes): `faceshadow`,
A_FaceTarget without the MF_SHADOW draws (p_enemy.c:794-795); `shadowmiss`, A_SargAttack not biting a target with MF_SHADOW
(p_enemy.c:943). Each must differ from the genuine run at some capture, else the tool fails.

--selftest clears MF_SHADOW from the player's body in one dump of each item in memory, the dump of its first bite, and
requires that capture's digest, and only it, to change: the flag is in the digest.

    shadow_bite_goldens.py [--check] [--selftest] [--work DIR] [--cc CC]
"""
import argparse, hashlib, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: clean, v, MT, STREAMS)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, game_mode, driver_text)
import wire32_goldens as W32G        # noqa: E402  (read-only: project, the DSIM48 projection)
import shadow_bite_wad as SB         # noqa: E402  (read-only: the rooms and items)

STATE, SCHEMA = ROOT / 'tests/reference/shadow_bite_state.txt', 'DOOM-SHADOW-BITE-STATE-v1'
ITEMS = list(SB.ITEMS)
BUILDS = ('strict', 'overflow', 'address')
MF_SHADOW = 0x40000                  # p_mobj.h
VARIANTS = {
    'faceshadow': G.v('p_enemy.c', 794, 'if (actor->target->flags & MF_SHADOW)\n\tactor->angle += (P_Random()-P_Random())<<21;',
                      ';', ITEMS, 'A_FaceTarget makes no draws for a target with MF_SHADOW', k=2),
    'shadowmiss': G.v('p_enemy.c', 943, 'if (P_CheckMeleeRange (actor))',
                      'if (!(actor->target->flags & MF_SHADOW) && P_CheckMeleeRange (actor))', ITEMS,
                      'A_SargAttack does not bite a target with MF_SHADOW'),
}
MELEE = {next(i for i, s in enumerate(L.STATES) if s['name'] == n): n for n in ('S_SARG_ATK1', 'S_SARG_ATK2', 'S_SARG_ATK3')}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def mobj(d, kinds):
    """The one mobj row of a dump whose type is in `kinds`."""
    rows = [m for k, m in d.thinkers if k == 'M' and m['type'] in kinds]
    if len(rows) != 1: sys.exit(f'{len(rows)} mobjs of types {kinds} at level tic {d.tic}')
    return rows[0]


def facts(name, r):
    """The S row (first capture with MF_SHADOW on the player's body, pw_invisibility there) and the M rows (module
    documentation) from the strict run's dumps; the capture of the first bite (an S_SARG_ATK3 entry that takes health)."""
    dumps = [L.Dump(str(r['dumps'] / n)) for n in r['names']]
    player, monster = {G.MT('PLAYER')}, {G.MT('SERGEANT'), G.MT('SHADOWS')}
    shadow = next(((j, d.players[0]['pw2']) for j, d in enumerate(dumps) if mobj(d, player)['flags'] & MF_SHADOW), None)
    if shadow is None: sys.exit(f'{name}: the player\'s body never carries MF_SHADOW')
    melee = []
    for j in range(1, len(dumps)):
        a, b = mobj(dumps[j - 1], monster), mobj(dumps[j], monster)
        if b['state'] in MELEE and a['state'] != b['state']:
            melee.append((j, MELEE[b['state']], dumps[j - 1].players[0]['health'], dumps[j].players[0]['health'],
                          dumps[j - 1].h['prndindex'], dumps[j].h['prndindex']))
    bites = [m[0] for m in melee if m[1] == 'S_SARG_ATK3' and m[3] < m[2]]
    if len(bites) < 2: sys.exit(f'{name}: {len(bites)} bites; the item needs two or more')
    if any(not mobj(dumps[j], player)['flags'] & MF_SHADOW or dumps[j].players[0]['health'] <= 0 for j in bites):
        sys.exit(f'{name}: a bite on a body without MF_SHADOW or a dead player')
    return shadow, melee, bites[0]


def without_shadow(at):
    """level_snapshot.Dump that clears MF_SHADOW from the player's body in the dump of capture `at` (the selftest)."""
    real = L.Dump
    def load(path):
        d = real(path)
        if Path(path).name == at:
            for k, m in d.thinkers:
                if k == 'M' and m['type'] == G.MT('PLAYER'): m['flags'] &= ~MF_SHADOW
        return d
    return real, load


def item_record(name, bins, faulty, inputs, work, selftest):
    data, tics = WAD.lump(name)
    runs = {b: W30G.run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s = runs['strict']
    bad = [b for b, r in runs.items() if not G.clean(r) or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS)]
    if bad: sys.exit(f'{name}: not clean or not identical to the strict run in {bad}: {runs[bad[0]]["stderr"][-300:]}')
    try: caps, mapg, _t = W32G.project(name, s, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM48 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    shadow, melee, bite = facts(name, s)
    test = None
    if selftest:
        real, load = without_shadow(s['names'][bite])
        L.Dump = load
        try: alt = W32G.project(name, s, inputs)[0]
        finally: L.Dump = real
        test = (name, bite, [j for j, (a, b) in enumerate(zip(caps, alt)) if a != b])
    variants = []
    for v, binary in faulty.items():
        r = W30G.run(binary, name, inputs, work, f'_{v}')
        if not G.clean(r): sys.exit(f'{name}: the {v} run is not clean')
        try: alt = W32G.project(name, r, inputs, pins=False)[0]
        except L.ProjectionError as e: sys.exit(f'variant {v}: {name}: the DSIM48 encoder refused: {e.kind} at {e.tic}: {e.text}')
        k = next((j for j, (a, b) in enumerate(zip(caps, alt)) if a != b), None)
        if k is None: sys.exit(f'variant {v}: {name} equals the genuine run over DSIM48')
        variants.append((v, k, alt[k]))
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=W30G.game_mode(s), episode=data[2], map=data[3], skill=data[1], tics=tics,
                run_captures=len(s['digests']), dumps=sha(''.join(s['digests'])), captures=caps, mapg=mapg,
                wads=';'.join(WAD.wads(name)), shadow=shadow, melee=melee, variants=variants), test


def state_text(recs):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/shadow_bite_goldens.py: the genuine Episode 2 runner (strict build, wire 30\'s slot '
            'observer; overflow and address runs identical) and the frozen independent DSIM48 encoder of wire32_goldens.py '
            '(level_snapshot_wire32.py); never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(W30G.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the DSIM48 capture without map.* and events.* (level_compare.stripped framing) followed by '
            'its events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#dumps,SHA-256 of the concatenated SHA-256 hex digests of the strict run\'s dump files, load first',
            '#columns,I,item,game_mode,episode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,capture,state_sha256',
            '#columns,S,item,first_capture_with_MF_SHADOW_on_the_player,pw_invisibility_there',
            '#columns,M,item,capture,melee_state_entered,health_before,health_after,prndindex_before,prndindex_after '
            '(before: the capture before; S_SARG_ATK1 and ATK2 run A_FaceTarget, ATK3 A_SargAttack, info.c:621-623)',
            '#columns,V,variant,item,first_differing_capture,variant_state_sha256 (shadow_bite_goldens.VARIANTS: faceshadow '
            'p_enemy.c:794-795, shadowmiss p_enemy.c:943)']
    rows = []
    for r in recs:
        seq = sha(b''.join(bytes.fromhex(c) for c in r['captures']))
        rows.append(f"I,{r['name']},{r['mode']},{r['episode']},{r['map']},{r['skill']},{r['tics']},{r['run_captures']},"
                    f"{r['dumps']},{len(r['captures'])},{r['wads']},{r['mapg']},{seq}")
        rows += [f"C,{r['name']},{j},{d}" for j, d in enumerate(r['captures'])]
        rows.append(f"S,{r['name']},{r['shadow'][0]},{r['shadow'][1]}")
        rows += [f"M,{r['name']}," + ','.join(map(str, m)) for m in r['melee']]
    rows += [f"V,{v},{r['name']},{k},{d}" for r in recs for v, k, d in r['variants']]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'shadow_bite_goldens')
    ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **SB.files()}.items(): (inputs / n).write_bytes(b)
    SB.install()
    bins = {b: W30G.build(work, a.cc, b) for b in BUILDS}
    faulty = {v: B.variant(v, reps, work / 'build', a.cc) for v, (reps, _items, _what) in VARIANTS.items()}
    recs, tests = [], []
    for name in ITEMS:
        r, t = item_record(name, bins, faulty, inputs, work, a.selftest)
        recs.append(r)
        if t: tests.append(t)
        bites = [m for m in r['melee'] if m[1] == 'S_SARG_ATK3']
        print(f"{name}: {r['mode']}, E{r['episode']}M{r['map']}, {r['tics']} tics, {len(r['captures'])} captures (DSIM48), "
              f"three builds; MF_SHADOW from capture {r['shadow'][0]}; A_SargAttack at "
              + ', '.join(f'{j} (health {h0}->{h1}, prndindex {p0}->{p1})' for j, _s, h0, h1, p0, p1 in bites)
              + ''.join(f'; {v} first differs at capture {k}' for v, k, _d in r['variants']))
    for name, j, changed in tests:
        ok = changed == [j]
        print(f'selftest {"pass" if ok else "FAIL"}: MF_SHADOW cleared in capture {j} of {name}: digests changed at {changed}')
        if not ok: return 1
    if a.selftest and len(tests) != len(ITEMS): print('selftest FAIL: not every item was checked'); return 1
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
