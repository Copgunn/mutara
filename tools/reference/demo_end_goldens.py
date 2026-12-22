#!/usr/bin/env python3
"""The end of a session demo against the genuine engine: the G_Ticker that reads the marker runs the reborn and the
pending game action first (g_game.c:611-652), then G_CheckDemoStatus quits (g_game.c:656-667, 1493-1497, 1657-1661;
the runner's I_Quit, tools/reference/m5c_driver.c:178-182). Expected values come from the genuine runner and the
independent DSIM49 encoder, never from Rust output (compared by crates/doom-game/tests/episode_demo_end.rs).
Runner, builds (address with ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer coverage) and
inputs are episode1_session_goldens.py's (read-only; tables extended in memory). Each item cuts an earlier script so
its last command is the tic named: an exit (EX), a secret exit (SEC), the secret map's exit (M9), the victory (VIC,
g_game.c:1033-1038; f_finale.c:114), the same by a W1 secret exit (VCS, g_game.c:1009-1018: secretexit stays set), the
intermission's last tic (WD, g_game.c:1172-1179; s_sound.c:202-248), the same paused (PWD, g_game.c:494, 735-737;
s_sound.c:214), the same after the secret map (WS, didsecret kept), a reborn (REB, g_game.c:924-931), a reborn on the
tic of an exit (RBX, g_game.c:611-617: the dead body slides over the W1 exit line in P_RunThinkers, after P_DeathThink
took the use, p_user.c:227-228), the same on a W1 secret exit (RBS, p_spec.c:760-763; g_game.c:1009-1018: the lost
exit's secretexit stays set), the load after an exit by a dead player (DED, g_game.c:477-480; p_mobj.c:659-660) and a
ready chainsaw's sfx_sawup at the load (SAW1, p_pspr.c:145-146: refused by the Rust session; its address build's
declared report at st_stuff.c:1292 is allowed, its streams a part of the strict run's). Nothing is pending in PAU,
paused in a level (`paused` and `mus_paused` stay set), and INT, in a running intermission. Variant demoend skips both
loops when the next demo byte is the marker (on every item but PAU and INT, whose loops do nothing); each V row must be
in the marker tic's rows or the session's Z row. Each E2 stream ends with demo_end_state.py's X row: paused,
mus_paused, didsecret and secretexit after the marker's action. Outputs (--check
compares, writing nothing): tests/reference/demo_end_session_inputs.txt, demo_end_session.txt and demo_end_session/ITEM.*.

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
    'ENDVCS1': I1('e1vcs', 8, cut(E1.BOSS, 72), 'ends on the tic of a secret exit of E1M8: the victory at the marker, secretexit kept'),
    'ENDINT1': I1('e1sky', 1, cut(E1.CHAIN, 100), 'ends in E1M1\'s running intermission with nothing pending: nothing runs'),
    'ENDWD1': I1('e1sky', 1, cut(E1.CHAIN, 129), 'ends on the intermission\'s last tic: E1M2 loaded at the marker'),
    'ENDEX2': I2('epi', 1, cut(E2('CHAIN2'), 72), 'ends on E2M1\'s exit tic: G_DoCompleted and WI_Start run at the marker'),
    'ENDSEC2': I2('epi', 5, cut(E2('SECRET2'), 71), 'ends on E2M5\'s secret exit tic: the intermission to E2M9 entered at the marker'),
    'ENDM9E2': I2('epi', 5, cut(E2('SECRET2'), 206), 'ends on E2M9\'s exit tic: didsecret and the intermission entered at the marker'),
    'ENDVIC2': I2('boss', 8, cut(E2('BOSSE2M8'), 133), 'ends on the tic of A_BossDeath\'s exit: the victory and D_VICTOR at the marker'),
    'ENDWD2': I2('epi', 1, cut(E2('CHAIN2'), 129), 'ends on the intermission\'s last tic: E2M2 loaded at the marker'),
    'ENDREB2': I2('m7rbn', 1, cut(E2('REBORN2'), 325), 'ends on the tic after a dead player\'s use: E2M2 reloaded at the marker'),
    'ENDWS1': I1('e1sec', 3, cut(E1.SECRET, 337), 'ends on the last tic of E1M9\'s intermission: E1M4 loaded at the marker, didsecret kept'),
    'ENDREB1': I1('e1rbn', 1, cut(E2('REBORN2'), 325), 'ends on the tic after a dead player\'s use: E1M2 reloaded at the marker'),
    'ENDRBX1': I1('e1rbx', 3, cut(E1.SECRET, 130) + ['cmd 131 25 0 0 0', 'cmd 1 25 0 0 USE'], 'ends on the tic a dead player '
                  'presses use and his body crosses E1M9\'s exit: E1M9 reloaded, didsecret cleared, secretexit the lost exit\'s'),
    'ENDRBS1': I1('e1rbs', 1, ['cmd 131 25 0 0 0', 'cmd 1 25 0 0 USE'], 'ends on the tic a dead player presses use and his '
                  'body crosses E1M1\'s secret exit: E1M1 reloaded at the marker, secretexit set by the lost exit'),
    'ENDDED1': I1('e1rbx', 9, ['cmd 132 25 0 0 0', *WAD.INTER, 'idle 5'], 'ends on the last tic of the intermission a dead '
                  'player\'s body entered from E1M9: E1M4 loaded with a reborn player at the marker, didsecret cleared'),
    'ENDPWD1': I1('e1pse', 1, cut(M7.PAUSE_LINES, 139), 'ends paused on the intermission\'s last tic', pauses=[20, 36, 105, 107, 128]),
    'ENDPWD2': I2('m7pse', 1, cut(M7.PAUSE_LINES, 139), 'ends paused on the intermission\'s last tic', pauses=[20, 36, 105, 107, 128]),
    'ENDPAU1': I1('e1pse', 1, cut(M7.PAUSE_LINES, 30), 'ends paused in E1M1 with nothing pending: the pause and the music\'s stay', pauses=[20]),
    'ENDSAW1': I1('e1saw', 1, cut(E1.CHAIN, 129), 'ends on the intermission\'s last tic with a ready chainsaw: sfx_sawup at the load'),
}
IDLE = ('ENDPAU1', 'ENDINT1')   # nothing pending at the marker
GROUPS = sorted({it['group'] for it in ITEMS.values()})
SKIP = ('while (gameaction != ga_nothing) \n', 'while (gameaction != ga_nothing && !(demoplayback && *demo_p == 0x80)) \n')
REBORN = ('\tif (playeringame[i] && players[i].playerstate == PST_REBORN) \n',
          '\tif (playeringame[i] && players[i].playerstate == PST_REBORN && !(demoplayback && *demo_p == 0x80)) \n')
VARIANTS = {'demoend': ({'g_game.c': [SKIP, REBORN]}, [n for n in ITEMS if n not in IDLE],
                        'g_game.c:611-617: no reborn and no game action in the G_Ticker that reads the marker')}


def install():
    """episode1_session_goldens.install, then these items in its, e2_wad's and m7a_session_wad's tables (in memory)."""
    E1.install()
    WAD.ITEMS.update(ITEMS); M7.ITEMS.update(ITEMS); E1.ITEMS.update(ITEMS)
    E1.RENDER.update({n: [10] for n in ITEMS})
    E1.ROOMS['e1saw'] = {'E1M1': saw_room, 'E1M2': WAD.start_room}
    E1.ROOMS['e1rbn'] = {'E1M1': E1.epi('e1m1'), 'E1M2': M7.death_hall}
    E1.ROOMS['e1rbx'] = {'E1M3': E1.epi('e1m3', exit_special=51), 'E1M4': E1.epi('e1m4'), 'E1M9': W.rbx}
    E1.ROOMS['e1rbs'] = {'E1M1': lambda: secret(W.rbx())}
    E1.ROOMS['e1vcs'] = {'E1M8': lambda: secret(WAD.epi_map('e1m8'))}


def secret(p):
    """The room `p` with its W1 exit line (52) made the W1 secret exit (124, p_spec.c:760-763)."""
    p.specials = [(front, back, at, 124, tag) for front, back, at, _exit, tag in p.specials]
    return p


def saw_room():
    p = WAD.epi_map('e1m1')
    p.thing(64, 0, WAD.E, W.CHAINSAW)
    return p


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
    if name == 'ENDSAW1':  # the address build stops at ST_Start's declared report in the marker's load
        r = M7G.run(bins['address'], name, inputs, work, '_address')
        _rest, allowed, problems = G6.bounds_check(r['stderr'], rec['strict']['stderr'])
        s, address = rec['strict'], f'{name}: the address run '
        stop = (r['code'] and allowed == 1 and not problems and r['digests'] == s['digests'] and not r['later']
                and all(r[k] and s[k].startswith(r[k]) for k in ('sound', 'session', 'm6b', 'e2')))  # equal up to the stop
        ok = lambda f, ok=ok: ok(f) and not (stop and f.startswith(address))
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
    files.update({f'{n}.sb10.pause': recs[n]['rendered'][10]['m6b'] for n in ('ENDPWD1', 'ENDPWD2', 'ENDPAU1')})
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
