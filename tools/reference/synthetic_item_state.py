#!/usr/bin/env python3
"""Every synthetic item of the sound goldens on the vanilla profile against the genuine engine, over DSIM49.

The items are the 64 of tests/reference/m5c_sound (the M5a, M5b and M5c rooms and the M4b scripts) and TRUNC of
tests/reference/m5c_t4, whose THINGS lump the original stops reading at its first Doom II type (p_setup.c:317-337). For
each, m5c_wire25_check.py, imported unchanged, runs the genuine engine (the state dumps of the M4b runner and the sound
stream of the M5c runner) and the port (the example sound_records_run), and level_compare_m5c.py, unchanged too, compares
every capture. Only the expected side of the state differs from theirs: the dumps and the stream are projected by the
independent encoder level_snapshot_wire33.py, never from Rust output. Its texture table is that of the last TEXTURE1 the
M5c runner loads (m5b_gfx.wad, R_InitTextures, r_data.c:463-533); the M4b runner loads the item's WAD alone, so every
texture that WAD defines must have the same height in it.

Compared at every capture: every field but map.* and events.*, the frame layout, and each sound record (order, tic, sfx,
origin, positions, stops); map.* with map.texture_heights at the load's capture. Not compared: the records of events.last
and events.pending, which the dumps do not hold.

The M4b runner's dumps do not say which `activeplats` or `activeceilings` slot a mover holds (p_plats.c:288-300,
p_ceilng.c:251-262). An item with a mover (SNDBTN1 and SNDBTN2, one plat each) is run again in the Episode 2 runner with
the slot observer, as episode1_item_goldens.py --set mechanisms runs its items: the slots are taken only when that run
writes the same dump files with the same bytes. Without them a mover is refused, as in single_level_app_state.py.

The genuine side must be that of the committed results: every column of m5c_wire25_results.json and of the `genuine` and
`wire25` parts of m5c_t4_results.json but `c_sequence_sha256`, a digest of DSIM41 projections. TRUNC's WAD and script must
be what m5c_t4.py generates. Nothing is written under the repository.

--selftest, on BARON1: that tool's planted faults in the genuine sound rows (projected over DSIM49 here too), in the
port's sound records and in the frame layout, and here one bit of a field of each state group, a capture with another
version word, one texture height on each side, and a sector's light and a plat in a genuine dump; on SNDBTN1 the plat's
active slot in the genuine dumps: each must be the first difference, at its tic and field.

Usage: synthetic_item_state.py --binary SOUND_RECORDS_RUN [--check] [--selftest] [--only LUMP,..] [--work DIR] [--jobs N] [--cc CC]
"""
import argparse, concurrent.futures as cf, contextlib, json, os, shutil, struct, subprocess, sys
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import episode1_item_goldens as I1   # noqa: E402  run, slots
import level_snapshot as L           # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402  fresh
import level_snapshot_wire30 as E30  # noqa: E402  texture_heights
import level_snapshot_wire33 as E    # noqa: E402  the DSIM49 encoder
import m5c_t4 as T                   # noqa: E402
import m5c_wire25_check as W         # noqa: E402
import single_level_app_state as A   # noqa: E402  Projector, snapshots, PLANT, SLOT

C, K, ROOT, TRUNC = W.C, W.K, W.ROOT, 'TRUNC'
OTHER_ENCODER = 'c_sequence_sha256'
RECORDS, GENUINE, STATE_ITEM, MOVER_ITEM = W.selftest_item, W.genuine, W.SELFTEST_ITEM, 'SNDBTN1'


class Projector(A.Projector):
    """The DSIM49 encoder with the observer's slots of the item's dumps, in order (K.S.slots), if it has any."""
    def step(self, dump, following=None):
        if not K.S.slots: return super().step(dump, following)
        if any(kind == 'X' for kind, _row in dump.thinkers): raise L.ProjectionError('DumpDeficiency', dump.tic, 'an unknown thinker')
        self.taken = getattr(self, 'taken', -1) + 1
        self.slots = {dump.h['tic']: K.S.slots[self.taken]}
        return E.Projector.step(self, dump, following)


# level_compare_m5c.compare with the DSIM49 encoder: a new game of episode 1, neither -respawn nor -fast
K.S = SimpleNamespace(VERSION=E.VERSION, SOUNDS=K.S.SOUNDS, record_tuple=K.S.record_tuple, snapshots=A.snapshots, textures=None, slots=None,
                      Projector=lambda data, skill, number, sounds: Projector(
                          data, skill, number, sounds, ('new', dict(S6.fresh(0))), 0, 0, K.S.textures, {}, 'registered', episode=1))


def movers(directory):
    """The captures whose genuine dump holds a plat or a ceiling mover."""
    dumps = [L.Dump(str(directory / n)) for n in L.m3h9c_dump.snapshot_names(str(directory))]
    return [k for k, d in enumerate(dumps) if any(kind in ('PL', 'CE') for kind, _row in d.thinkers)]


def genuine(item, bins, w):
    """m5c_wire25_check.genuine, and for an item with a mover its slots (module documentation)."""
    cdir, dumps, text = GENUINE(item, bins, w)
    K.S.slots = None
    if movers(cdir):
        I1.RUN.work, I1.RUN.set, lump = w, 'mechanisms', item['lmp'].stem.upper()
        r = I1.run(bins['e2'], SimpleNamespace(id=lump, wads=[item['wad']], lmp=item['lmp'], lump=lump, mode='registered'), 'e2')
        own = {n: W.sha((cdir / n).read_bytes()) for n in L.m3h9c_dump.snapshot_names(str(cdir))}
        slots = I1.slots(r['w30'])
        if r['code'] or r['later'] or dict(zip(r['names'], r['digests'])) != own or len(slots) != len(own):
            raise RuntimeError(f'{lump}: the Episode 2 runner does not write the same dumps: exit {r["code"]}, {len(r["names"])} of {len(own)}')
        K.S.slots = slots
    return cdir, dumps, text


def slot_selftest(cdir, rdir, mapdata, skill, number, text):
    """The plat's slot in the genuine dumps changed from its first capture on: the first difference is there."""
    at, whole = movers(cdir)[0], K.S.slots
    def first():
        r, _ = K.compare(str(cdir), str(rdir), mapdata, skill, number, W.S.SoundStream(text=text))
        d = r['first_divergence']
        return d and (d['tic'], d['field'].split('.')[0], d['field'].split('.')[-1])
    assert first() is None
    K.S.slots = whole[:at] + [dict(m, AP={k + 1: v for k, v in m['AP'].items()}) for m in whole[at:]]
    got, K.S.slots = first(), whole
    assert got and got[:2] == (at, 'sector_thinker') and 'slot' in got[2], got
    return [f'the plat\'s active slot changed in the genuine dumps from tic {at} on: reported there ({got[2]})']


def selftest(cdir, rdir, mapdata, skill, number, text):
    """The tool's own planted faults, then those of the state (module documentation); raises on one not reported."""
    if K.S.slots: return slot_selftest(cdir, rdir, mapdata, skill, number, text)
    out, sounds = RECORDS(cdir, rdir, mapdata, skill, number, text), W.S.SoundStream(text=text)
    names = sorted(rdir.glob('tic_*.bin'))
    tic = len(names) // 2

    def found(change=None, at=tic):
        r, _ = K.compare(str(cdir), str(rdir), mapdata, skill, number, sounds,
                         mutate_frame=lambda t, f: change(f) if change and t == at else f)
        if r['projection_stop']: return 'refused', r['projection_stop']['tic'], r['projection_stop']['reason'].split(':')[0]
        if r['first_divergence']: return 'state', r['first_divergence']['tic'], r['first_divergence']['field']
        return None if r['match'] else ('map', 0, '') if r['map_group_equal'] is False else ('sound', 0, '')

    def planted(what, got, want):
        assert got == want, (what, got, want)
        out.append(f'{what}: reported there')
    def flip(path): return lambda f: [(p, v[:-1] + bytes([v[-1] ^ 1]) if p == path else v) for p, v in f]
    assert found() is None
    groups = {p.split('.')[0]: p for p, v in L.decode(names[tic].read_bytes())[1] if v}    # each group's last field with a value
    for group, path in groups.items():
        if group not in ('map', 'events'):
            planted(f'a bit of {path} changed in capture {tic}', found(flip(path)), ('state', tic, path))
    planted(f'a bit of {groups["map"]} changed in capture 0', found(flip(groups['map']), 0), ('map', 0, ''))
    data = names[tic].read_bytes()
    names[tic].write_bytes(data[:4] + (41).to_bytes(4, 'little') + data[8:])
    planted(f'version word 41 in capture {tic}', found(), ('state', tic, 'version'))
    names[tic].write_bytes(data)
    whole = K.S.textures
    K.S.textures = whole[:8] + bytes([whole[8] ^ 1]) + whole[9:]
    planted('the first height of the genuine texture table changed', found(), ('map', 0, ''))
    K.S.textures = whole
    def light(d): d.sectors[0]['lightlevel'] ^= 1
    def plat(d): d.thinkers.append(('PL', dict(idx=len(d.thinkers), running=0, sector=0)))
    A.PLANT.tic = tic
    for what, change, want in (('sector 0\'s light changed', light, ('state', tic, 'sector.0.light')),
                               ('a plat added', plat, ('refused', tic, A.SLOT))):
        A.PLANT.dump = change
        planted(f'{what} in the genuine dump of tic {tic}', found(), want)
    A.PLANT.tic = None
    return out


def project(directory, mapdata, skill, number, sounds):
    """level_snapshot_m5c.project with the DSIM49 encoder: the planted sound rows of the imported self-test go through it."""
    p = K.S.Projector(mapdata, skill, number, sounds)
    for dump, following in K.S.snapshots(directory): yield dump.tic, p.step(dump, following)[0]


W.S = SimpleNamespace(**dict(vars(W.S), project=project))
W.selftest_item, W.genuine = selftest, genuine


def truncation(item, bins, binary, w):
    """TRUNC: (what m5c_t4.py's `genuine` and `wire25` parts record, failures)."""
    cdir, dumps, text = genuine(item, bins, w)
    skill, number = W.M.demo_header(item['lmp'])
    p = subprocess.run([str(binary), '--wad', str(item['wad']), '--map', 'E1M1', '--demo', str(item['lmp']),
                        '--captures', str(w / 'rust')], capture_output=True, text=True)
    if p.returncode: raise RuntimeError(f'{TRUNC}: sound_records_run exit {p.returncode}: {(p.stdout + p.stderr)[-300:]}')
    mapdata = L.MapData(str(item['wad']), 'E1M1', L.demo_lumps(str(item['lmp'])))
    r, lines = K.compare(str(cdir), str(w / 'rust'), mapdata, skill, number, W.S.SoundStream(text=text))
    mobjs = [row for kind, row in L.Dump(str(cdir / 'load.txt')).thinkers if kind == 'M']
    load = L.decode((w / 'rust/tic_00000.bin').read_bytes())[1]
    snd = r['sounds']
    c = dict(snapshots=len(L.m3h9c_dump.snapshot_names(str(cdir))), dumps_sha256=dumps, mobjs_at_load=len(mobjs),
             mobj_types_at_load=sorted(m['type'] for m in mobjs), sound_rows_sha256=W.sha('\n'.join(W.st_rows(text)).encode()),
             starts=snd['starts'], placed=snd['placed'], stops=snd['stops'])
    port = dict(match=r['match'], tics_compared=r['tics_compared'], sound_disagreements=snd['disagreements'],
                actors_at_load=sum(p.startswith('actor.') and p.endswith('.occupied') and v == b'\1' for p, v in load),
                c_sound_sha256=r['c_sound_sha256'])
    shutil.rmtree(w)
    return dict(genuine=c, wire25=port), [] if r['match'] else [f'{TRUNC}: {x}' for x in lines + [K.summary_line(r)]]


def one(item, bins, binary, work, planted):
    """(lump, the record, failures, self-tests) of one item."""
    K.S.textures = E30.texture_heights([str(item['wad']), str(C.GFX)])
    height = dict(struct.iter_unpack('<8sh', K.S.textures))
    own = struct.iter_unpack('<8sh', E30.texture_heights([str(item['wad'])]))
    if any(height.get(n) != h for n, h in own): raise RuntimeError(f'{item["wad"]}: another height in {C.GFX.name}')
    planted = planted and item['lmp'].stem.upper() in (STATE_ITEM, MOVER_ITEM)
    if planted: W.SELFTEST_ITEM = item['lmp'].stem.upper()
    if item['lmp'].stem == TRUNC: return TRUNC, *truncation(item, bins, binary, work / 'items' / TRUNC), []
    return W.run_item(item, bins, binary, work, planted)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--binary', type=Path, required=True, help='sound_records_run (release)')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/synthetic_item_state')
    ap.add_argument('--check', action='store_true', help='always on: this tool writes no golden')
    ap.add_argument('--selftest', action='store_true'); ap.add_argument('--only')
    ap.add_argument('--jobs', type=int, default=2); ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    text, lmp = T.script()
    for path, data in {T.WAD: T.wad_bytes(), T.TXT: text.encode(), T.LMP: lmp}.items():
        if (ROOT / path).read_bytes() != data: sys.exit(f'{path} is not what m5c_t4.py generates')
    todo = C.items() + [dict(wad=ROOT / T.WAD, lmp=ROOT / T.LMP)]
    if a.only: todo = [i for i in todo if i['lmp'].stem.upper() in a.only.upper().split(',')]
    want = json.loads(W.RESULTS.read_text())['items']
    want[TRUNC] = {k: v for k, v in json.loads(T.RESULTS.read_text()).items() if k in ('genuine', 'wire25')}
    for row in (*want.values(), want[TRUNC]['wire25']): row.pop(OTHER_ENCODER, None)
    names = {i['lmp'].stem.upper() for i in todo}
    if not a.only and names != set(want): sys.exit(f'the items are not those of the committed results: {names ^ set(want)}')
    if a.selftest and not {STATE_ITEM, MOVER_ITEM} <= names: sys.exit(f'--selftest needs {STATE_ITEM} and {MOVER_ITEM}')
    with open(os.devnull, 'w') as q, contextlib.redirect_stdout(q):
        bins = dict(m4b=W.m4b_build.build('strict', work / 'm4bbuild', a.cc), m5c=W.m5c_build.build('strict', work / 'm5cbuild', a.cc),
                    e2=I1.CARRY.build(work / 'e2build', a.cc))
    recs, fails, tests = {}, [], []
    with cf.ProcessPoolExecutor(max(1, a.jobs)) as pool:
        for fut in [pool.submit(one, i, bins, a.binary.resolve(), work, a.selftest) for i in todo]:
            lump, rec, bad, planted = fut.result()
            rec.pop(OTHER_ENCODER, None)
            fails += bad; tests += planted; recs[lump] = rec
            if rec != want[lump]: fails.append(f'{lump}: not the committed results: {[k for k in want[lump] if rec.get(k) != want[lump][k]]}')
    row = lambda k: sum(r[k] for r in recs.values() if k in r) + sum(p.get(k, 0) for p in recs.get(TRUNC, {}).values())
    print(f'{len(recs)} items, {row("tics_compared")} captures compared over DSIM{E.VERSION}, {row("starts")} starts '
          f'({row("placed")} placed), {row("stops")} stops; events.last and events.pending not compared')
    for t in tests: print('selftest:', t)
    if a.selftest: print(f'selftest passed: {len(tests)} checks')
    if fails: sys.exit('FAILED:\n  ' + '\n  '.join(fails))


if __name__ == '__main__':
    main()
