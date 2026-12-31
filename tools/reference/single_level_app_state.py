#!/usr/bin/env python3
"""The headless app's single-level sessions against the genuine engine, the game state over DSIM49.

`GameData::load` (crates/doom-game/src/app/mod.rs) plays one level with the vanilla profile, whose captures are DSIM49.
This tool runs two sets of committed scripts, with the comparisons of the tools that own them, imported unchanged:

  sessions   tests/reference/m5b_sessions: platform-level events through the app; m5b_session.py's comparison
  commands   tests/reference/m5b_inject: full-resolution tic commands, and unrecorded app sessions; m5b_inject.py's

Compared on every tic, in the strict, overflow and address builds, as those tools' documentation says: the recorded demo
(or the built commands) with the genuine input driver's, players[0].cmd, the frame, the palette, face and message rows, and
the game state. Only the expected side of the last differs from theirs: the genuine runner's dumps are projected by
the independent encoder level_snapshot_wire33.py, never from Rust output.

The state groups compared at every capture, the load's included, are all but two: tic, tic_rate, profile, registry,
context, paused, rng, level (the start group too), store, thinker, actors, actor, spatial, world, sectors, sector,
sector_thinkers, sector_thinker, line, button, player and original_player. `map.*` with `map.texture_heights` is compared
at the load's capture. The texture table is that of
the last TEXTURE1 the genuine runner loads (m5b_gfx.wad, R_InitTextures, r_data.c:463-533).
Not compared: `events.*`. The dumps hold no event list, and the runner's S_StartSound is empty
(tools/reference/m5b_stubs.c), so the genuine output has no sound row either. The sound of the app's sessions is compared
by m5c_session.py, the sound records of the simulation by the Episode 1 and 2 items.

The runner has no slot observer: its dumps do not say which `activeceilings` or `activeplats` slot a mover holds
(p_ceilng.c, p_plats.c), and an injected command cannot be given to the Episode 2 runner as a demo. The encoder refuses a
plat without a slot but gives a ceiling without one the value of an unlisted one. So a dump with a plat or a ceiling
mover, running or in stasis, stops the comparison here (`SLOT`) instead of being guessed. No committed script has one.

The genuine side's counts and digests must be those of the committed results (m5b_session_results.json,
m5b_inject_results.json and its goldens), with or without --check: nothing is written under the repository.

--selftest adds to the two tools' own planted faults (a changed command byte, frame row, low byte, a dropped tic and event):
one bit of a field of each state group a capture holds, a capture with another version word, a texture height of the
genuine table, a sector's light in a genuine dump, and a plat and a ceiling mover in one: each must be the first failure, at
its tic and field. A changed bit of `events.*` must pass, as declared above.

Usage: single_level_app_state.py sessions|commands [--check] [--selftest] [--work DIR] [--jobs N] [--cc CC] [--cargo CARGO]
"""
import argparse, contextlib, os, sys
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402  SoundStream
import level_snapshot_m6a as S6      # noqa: E402  fresh
import level_snapshot_wire30 as E30  # noqa: E402  texture_heights
import level_snapshot_wire33 as E    # noqa: E402  the DSIM49 encoder
import m5b_inject as I               # noqa: E402
import m5b_session as S              # noqa: E402

LC, DUMPS = S.LC, S.LC.M.snapshots
SLOT = 'the dump does not say which active slot this mover holds'
PLANT = SimpleNamespace(tic=None, dump=None)     # the self-test's change to the genuine dump of one tic


class Projector(E.Projector):
    """The DSIM49 encoder for a dump without a slot observer: it takes no dump with a mover that has a slot."""
    def step(self, dump, following=None):
        for kind, row in dump.thinkers:          # X: a thinker of an unknown function
            if kind in ('PL', 'CE', 'X'): raise L.ProjectionError('DumpDeficiency', dump.tic, f'{SLOT}: {kind} {row}')
        self.slots = {dump.h['tic']: {'AC': {}, 'AP': {}}}
        return super().step(dump, following)


def silence():
    """The runner's sound stream: no row at any tic."""
    s = M5S.SoundStream(text=f'#schema,{M5S.STREAM_SCHEMA}\n')
    s.last_tic = 1 << 30
    return s


def snapshots(directory):
    for dump, following in DUMPS(directory):
        if dump.tic == PLANT.tic: PLANT.dump(dump)
        yield dump, following


def scripts(which):
    return sorted(S.SESSIONS.glob('*.txt')) if which == 'sessions' else sorted(I.DIR.glob('*.txt')) + sorted(I.DIR.glob('sessions/*.txt'))


def use_dsim49(which):
    """Gives level_compare_m4b.compare the DSIM49 encoder: a new game of episode 1, neither -respawn nor -fast."""
    tables = {E30.texture_heights([str(w) for w in S.header(p.read_text())['wads'] + [S.R.GFX]]) for p in scripts(which)}
    if len(tables) != 1: sys.exit(f'the scripts load {len(tables)} texture tables')
    LC.M = SimpleNamespace(VERSION=E.VERSION, snapshots=snapshots, textures=tables.pop(), Projector=lambda data, skill, number:
                           Projector(data, skill, number, silence(), ('new', dict(S6.fresh(0))), 0, 0, LC.M.textures, {},
                                     'registered', episode=1))


def played(which, a, work):
    """The first script played once by the app and by the strict genuine runner: (captures, dumps, map data, skill, map)."""
    path = scripts(which)[0]
    if which == 'sessions':
        exe, bins, _ = S.build(work, a.cc, a.cargo)
        h = S.header(path.read_text())
        app = S.run_app(exe, h['wads'] + [S.R.GFX], work / 'app', h['screenblocks'], path, None, h['map'], h['skill'])
        g = S.run_engine(bins['strict'], h['wads'] + [S.R.GFX], app['lmp'], h['screenblocks'], work / 'strict')
    else:
        h, cmds, _ = I.parse(path)
        with open(os.devnull, 'w') as q, contextlib.redirect_stdout(q): inj, _ = I.build(work, a.cc)
        app = I.rust(S.build_example(a.cargo), h, cmds, work / 'rust')
        g = I.engine(inj['strict'], h, cmds, work / 'strict')
    return app['captures'], g['dumps'], L.MapData(str(h['wads'][0]), f'E1M{h["map"]}', L.demo_lumps(g['demo'])), h['skill'], h['map']


def selftest(which, a, work):
    captures, dumps, data, skill, number = played(which, a, work)

    def found():
        """The first failure as (what, tic, field or text), or None when the two sides are equal."""
        r, _ = LC.compare(str(dumps), str(captures), data, skill, number)
        if r['projection_stop']: return 'refused', r['projection_stop']['tic'], r['projection_stop']['reason'].split(':')[0]
        if r['first_divergence']: return 'state', r['first_divergence']['tic'], r['first_divergence']['field']
        return None if r['match'] else ('map', 0, '') if r['map_group_equal'] is False else ('incomplete', r['tics_compared'], '')

    out, tic = [('nothing changed', found(), None)], len(list(captures.glob('tic_*.bin'))) // 2
    def altered(what, at, change, want):
        path = captures / f'tic_{at:05}.bin'
        data = path.read_bytes()
        path.write_bytes(change(data))
        out.append((what, found(), want))
        path.write_bytes(data)
    def flip(path):
        def change(data):
            version, fields = L.decode(data)
            return L.encode([(p, v[:-1] + bytes([v[-1] ^ 1]) if p == path else v) for p, v in fields], version)
        return change
    fields = L.decode((captures / f'tic_{tic:05}.bin').read_bytes())[1]
    groups = {}
    for p, v in fields:
        if v: groups[p.split('.')[0]] = p        # a group's last field with a value
    for group, path in groups.items():
        if group in ('map', 'events'): continue
        altered(f'a bit of {path} changed in capture {tic}', tic, flip(path), ('state', tic, path))
    height = groups['map']
    altered(f'a bit of {height} changed in capture 0', 0, flip(height), ('map', 0, ''))
    altered(f'a bit of {groups["events"]} changed in capture {tic}, which is not compared', tic, flip(groups['events']), None)
    altered(f'version word 40 in capture {tic}', tic, lambda b: b[:4] + (40).to_bytes(4, 'little') + b[8:], ('state', tic, 'version'))
    whole = LC.M.textures
    LC.M.textures = whole[:8] + bytes([whole[8] ^ 1]) + whole[9:]
    out.append(('the first texture\'s height changed in the genuine table', found(), ('map', 0, '')))
    LC.M.textures = whole

    def light(d): d.sectors[0]['lightlevel'] ^= 1
    def mover(kind): return lambda d: d.thinkers.append((kind, dict(idx=len(d.thinkers), running=0, sector=0)))
    PLANT.tic, PLANT.dump = tic, light
    out.append((f'sector 0\'s light changed in the genuine dump of tic {tic}', found(), ('state', tic, 'sector.0.light')))
    for kind, name in (('PL', 'plat'), ('CE', 'ceiling mover')):
        PLANT.dump = mover(kind)
        out.append((f'a {name} in stasis added to the genuine dump of tic {tic}', found(), ('refused', tic, SLOT)))
    PLANT.tic = None
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('set', choices=('sessions', 'commands'))
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/single_level_app_state')
    ap.add_argument('--check', action='store_true', help='always on: this tool writes no golden')
    ap.add_argument('--selftest', action='store_true'); ap.add_argument('--jobs', type=int, default=3)
    ap.add_argument('--cc', default='cc'); ap.add_argument('--cargo', default='cargo')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == S.ROOT or S.ROOT in work.parents: sys.exit('--work must lie outside the repository')
    use_dsim49(a.set)
    sys.argv = [sys.argv[0], '--check', *['--selftest'] * a.selftest, '--work', str(work), '--jobs', str(a.jobs), '--cc', a.cc,
                '--cargo', a.cargo]
    {'sessions': S, 'commands': I}[a.set].main()      # exits on a failure
    print(f'the game state of {len(scripts(a.set))} scripts compared over DSIM{E.VERSION} at every tic; events.* not compared')
    if not a.selftest: return
    results = selftest(a.set, a, work / 'state')
    for what, got, want in results: print(f'selftest {what}: {got or "equal"}: {"pass" if got == want else "FAIL"}')
    if any(got != want for _, got, want in results): sys.exit(1)


if __name__ == '__main__':
    main()
