#!/usr/bin/env python3
"""The end of a session demo against the genuine engine: the G_Ticker that reads a demo's end marker first runs the
reborn and the pending game action (g_game.c:611-650) and only then reads the command (g_game.c:656-667), where
G_ReadDemoTiccmd finds DEMOMARKER and G_CheckDemoStatus quits (g_game.c:1493-1497, 1657-1661; the runner's I_Quit
returns from that G_Ticker, tools/reference/m5c_driver.c:178-182). Session, sound, E2, frame rows and the DSIM49 digests
of items whose demo ends on each pending action, for the Rust comparison row for row
(crates/doom-game/tests/episode_demo_end.rs). Expected values come from the genuine linuxdoom-1.10 runner and the
independent DSIM49 encoder level_snapshot_wire33.py, never from Rust output.

The runner, the runs, the per-level projection and the inputs are episode1_session_goldens.py's (imported read-only,
its install() run; its tables extended in memory here): every item runs in the strict, overflow and address builds
(address with ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer coverage) with --render none, then
in the strict build rendered at screen size 10.

Items (ITEMS): an earlier item's script cut so that its last command is the tic named; the marker follows it.
  ENDEX1, ENDEX2    E1M1's or E2M1's exit tic: G_DoCompleted and WI_Start (the intermission entered, no WI_Ticker,
                    so no music change; g_game.c:1020-1140)
  ENDSEC1, ENDSEC2  E1M3's or E2M5's secret exit tic: the same, wminfo.next 8 (g_game.c:1088-1089)
  ENDM9E1, ENDM9E2  E1M9's or E2M9's exit tic: the same, didsecret set (g_game.c:1039-1042, 1090-1105)
  ENDVIC1, ENDVIC2  E1M8's exit tic, E2M8's tic of A_BossDeath's G_ExitLevel: G_DoCompleted's ga_victory and
                    F_StartFinale (g_game.c:1033-1038, 639-641; f_finale.c:96-191), its S_ChangeMusic(mus_victor)
  ENDWD1, ENDWD2    the intermission's last tic (G_WorldDone, g_game.c:1145-1153): G_DoWorldDone loads E1M2 or E2M2
                    (g_game.c:1172-1179), its S_Start music and stops (s_sound.c:202-248), none of its tics
  ENDREB2           the tic after a dead player's use (PST_REBORN, p_user.c:227-228): G_DoReborn's reload of E2M2
                    (g_game.c:611-614, 924-931)
The machinery has no Episode 1 death, so the reborn item is Episode 2's only (the reborn reads no episode).

Variant (VARIANTS): demoend, G_Ticker's reborn loop and game-action loop skipped when the next demo byte is the marker
(the session that stops at the marker); a V row of every item gives its first differing place, which must be in the
marker tic's rows or the session's Z row.

Outputs (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/demo_end_session_inputs.txt  DOOM-DEMO-END-SESSION-INPUTS-v1: the generated inputs' digests
  tests/reference/demo_end_session.txt         DOOM-DEMO-END-SESSION-v1: I, L and V rows (episode1_session_goldens's)
  tests/reference/demo_end_session/ITEM.session, .sound, .e2, .sb10.frames, .dsim49

    demo_end_goldens.py [--check] [--work DIR] [--cc CC] [--jobs N]
    demo_end_goldens.py --inputs DIR     check the generated inputs against their digests and write them under DIR
"""
import argparse, concurrent.futures, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import episode1_session_goldens as E1  # noqa: E402  (read-only: install, record's parts, files_of, index_text, inputs)
import e2_build as B                   # noqa: E402  (read-only: variant)
import e2_goldens as G                 # noqa: E402  (read-only: clean, body)
import e2_wad as WAD                   # noqa: E402  (read-only; its tables extended in memory)
import m6a_goldens as G6               # noqa: E402  (read-only: golden_frames, golden_sound)
import m6a_wad as W                    # noqa: E402  (read-only: the WAD writer)
import m7a_session_wad as M7           # noqa: E402  (read-only: lump, ROOMS, ITEMS)
import m7a_session_goldens as M7G      # noqa: E402  (read-only: run, levels, variant_row, compare)
import wire31_carry as CARRY           # noqa: E402  (read-only: build)

INDEX, SCHEMA, DIR = ROOT / 'tests/reference/demo_end_session.txt', 'DOOM-DEMO-END-SESSION-v1', ROOT / 'tests/reference/demo_end_session'
INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/demo_end_session_inputs.txt', 'DOOM-DEMO-END-SESSION-INPUTS-v1'


def cut(lines, n):
    """The script `lines` ('cmd N ...' and 'idle N', N tics each) cut to its first n tics."""
    out = []
    for line in lines:
        w = line.split()
        k = min(int(w[1]), n)
        if k: out.append(' '.join([w[0], str(k), *w[2:]]))
        n -= k
    assert n == 0, lines
    return out


E2 = lambda name: WAD.ITEMS[name]['lines'] if name in WAD.ITEMS else M7.ITEMS[name]['lines']
I1, I2 = E1.item, WAD.item
ITEMS = {
    'ENDEX1': I1('e1sky', 1, cut(E1.CHAIN, 72), 'ends on E1M1\'s exit tic: G_DoCompleted and WI_Start run at the marker'),
    'ENDSEC1': I1('e1sec', 3, cut(E1.SECRET, 71), 'ends on E1M3\'s secret exit tic: the intermission to E1M9 entered at the marker'),
    'ENDM9E1': I1('e1sec', 3, cut(E1.SECRET, 206), 'ends on E1M9\'s exit tic: didsecret and the intermission entered at the marker'),
    'ENDVIC1': I1('e1end', 8, cut(E1.BOSS, 72), 'ends on E1M8\'s exit tic: the victory, F_StartFinale and D_VICTOR at the marker'),
    'ENDWD1': I1('e1sky', 1, cut(E1.CHAIN, 129), 'ends on the intermission\'s last tic: E1M2 loaded at the marker'),
    'ENDEX2': I2('epi', 1, cut(E2('CHAIN2'), 72), 'ends on E2M1\'s exit tic: G_DoCompleted and WI_Start run at the marker'),
    'ENDSEC2': I2('epi', 5, cut(E2('SECRET2'), 71), 'ends on E2M5\'s secret exit tic: the intermission to E2M9 entered at the marker'),
    'ENDM9E2': I2('epi', 5, cut(E2('SECRET2'), 206), 'ends on E2M9\'s exit tic: didsecret and the intermission entered at the marker'),
    'ENDVIC2': I2('boss', 8, cut(E2('BOSSE2M8'), 133), 'ends on the tic of A_BossDeath\'s exit: the victory and D_VICTOR at the marker'),
    'ENDWD2': I2('epi', 1, cut(E2('CHAIN2'), 129), 'ends on the intermission\'s last tic: E2M2 loaded at the marker'),
    'ENDREB2': I2('m7rbn', 1, cut(E2('REBORN2'), 325), 'ends on the tic after a dead player\'s use: E2M2 reloaded at the marker'),
}
GROUPS = sorted({it['group'] for it in ITEMS.values()})
SKIP = ('while (gameaction != ga_nothing) \n', 'while (gameaction != ga_nothing && !(demoplayback && *demo_p == 0x80)) \n')
REBORN = ('\tif (playeringame[i] && players[i].playerstate == PST_REBORN) \n',
          '\tif (playeringame[i] && players[i].playerstate == PST_REBORN && !(demoplayback && *demo_p == 0x80)) \n')
VARIANTS = {'demoend': ({'g_game.c': [SKIP, REBORN]}, list(ITEMS),
                        'g_game.c:611-617: no reborn and no game action in the G_Ticker that reads the marker')}


def install():
    """episode1_session_goldens.install, then these items in its, e2_wad's and m7a_session_wad's tables (in memory)."""
    E1.install()
    WAD.ITEMS.update(ITEMS); M7.ITEMS.update(ITEMS); E1.ITEMS.update(ITEMS)
    E1.RENDER.update({n: [10] for n in ITEMS})


def inputs_of():
    rooms = {**WAD.ROOMS, **M7.ROOMS, **E1.ROOMS}
    extra = {**M7.EXTRA, **E1.EXTRA}
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(rooms[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())] + extra.get(g, []))
           for g in GROUPS}
    out[WAD.GFX] = W.wad(b'PWAD', WAD.gfx_lumps())
    for name in ITEMS:
        assert len(name) <= 8, name
        out[f'{name}.lmp'] = M7.lump(name)[0]
    return out


def record(name, bins, inputs, work):
    """episode1_session_goldens.record for an item of either episode: every level of the item's episode."""
    episode = ITEMS[name].get('episode', 2)
    ok = lambda f: f != f'{name}: a level of another episode'
    rec = E1.record(name, bins, inputs, work)
    rec['fails'] = [f for f in rec['fails'] if ok(f)]
    if any(v['episode'] != episode for v in rec['levels']): rec['fails'].append(f'{name}: a level not of episode {episode}')
    return rec


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--inputs', type=Path, help='write the generated inputs under DIR and stop')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'fold' / 'items' / 'demo_end')
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--jobs', type=int, default=2)
    a = ap.parse_args()
    install()
    fs = inputs_of()
    inputs_text = lambda: E1.inputs_text(fs).replace(E1.INPUTS_SCHEMA, INPUTS_SCHEMA)
    for d in (a.inputs, a.work):
        if d and (d.resolve() == ROOT or ROOT in d.resolve().parents): sys.exit('--inputs and --work must lie outside the repository')
    if a.inputs:
        if not INPUTS.exists() or INPUTS.read_text() != inputs_text(): sys.exit(f'{INPUTS.name} differs from the generated inputs')
        a.inputs.mkdir(parents=True, exist_ok=True)
        for n, b in fs.items(): (a.inputs / n).write_bytes(b)
        print(f'wrote {len(fs)} files under {a.inputs}'); return 0
    work = a.work.resolve()
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in fs.items(): (inputs / n).write_bytes(b)
    bins = {b: CARRY.build(work, a.cc, b) for b in E1.BUILDS}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        recs = {r['name']: r for r in ex.map(lambda n: record(n, bins, inputs, work), ITEMS)}
    fails = [f for r in recs.values() for f in r['fails']]
    for n, r in recs.items():
        print(f"{n}: {r['tics']} tics, {len(r['strict']['digests'])} captures, levels "
              f"{[(v['map'], max(v['tic'], 0), len(v['captures'])) for v in r['levels']]}")
    todo = [(v, reps, n) for v, (reps, items, _w) in VARIANTS.items() for n in items]
    vbins = {v: B.variant(v, reps, work / 'build', a.cc) for v, reps, _n in todo}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        variants = sorted(ex.map(lambda t: M7G.variant_row(t[0], vbins[t[0]], t[2], recs, inputs, work), todo), key=lambda x: (x[0], x[1]))
    for x in variants:
        print(f'variant {x[0]}: {x[1]} first differs at {x[2]} {x[3]} ({x[4]}), DSIM49 {x[6]}')
        tic = recs[x[1]]['tics']
        if not (x[4].startswith('Z:') or x[4].endswith(f':{tic}')): fails.append(f'variant {x[0]}: {x[1]} differs before the marker tic {tic}')
    files = E1.files_of(recs)
    shutil.rmtree(work / 'runs', ignore_errors=True)
    if fails: print('\n'.join(['FAILURES:'] + fails)); return 1
    head = E1.index_text(recs, variants, []).split('\n', 2)
    text = '\n'.join([f'#schema,{SCHEMA}', head[1].replace('episode1_session_goldens.py: the genuine Episode 2 runner playing Episode 1',
                                                           'demo_end_goldens.py: the genuine Episode 2 runner'), head[2]])
    if a.check:
        have = {p.name: p.read_text() for p in DIR.glob('*')}
        old = {INDEX.name: INDEX.read_text() if INDEX.exists() else '', INPUTS.name: INPUTS.read_text() if INPUTS.exists() else ''}
        bad = M7G.compare({INDEX.name: text, INPUTS.name: inputs_text()}, old) + M7G.compare(files, have)
        if bad: print(f'differs from the regenerated text: {", ".join(bad)}'); return 1
        print(f'{INDEX.name}, {INPUTS.name} and {len(files)} files match ({len(recs)} items, {len(variants)} variant rows)')
    else:
        DIR.mkdir(exist_ok=True)
        for p in DIR.glob('*'): p.unlink()
        for n, t in files.items(): (DIR / n).write_text(t)
        INDEX.write_text(text); INPUTS.write_text(inputs_text())
        print(f'wrote {INDEX.relative_to(ROOT)}, {INPUTS.relative_to(ROOT)} and {len(files)} files')
    return 0


if __name__ == '__main__':
    sys.exit(main())
