#!/usr/bin/env python3
"""A level exit in the genuine engine, projected to DSIM47: the two-level item CARRY
(tools/reference/wire31_wad.py), which takes invulnerability, berserk, the blue skull, the plasma rifle and cells on
E2M1, leaves by its exit switch and plays E2M2 with what G_PlayerFinishLevel kept (weapons, ammunition, health) and
cleared (powers, cards, the colour map, extralight; g_game.c:779-792; P_SpawnPlayer, p_mobj.c:675-683). Expected
values come from the genuine runner and the independent DSIM47 encoder level_snapshot_wire31.py, never from Rust.
CARRYR is the same demo in retail (ruling Q5 of 2026-12-02).

The runner is wire30_goldens.py's (the Episode 2 runner with its slot observer) with the M6a state variant's dump of
a later load (tools/reference/m6a_state.py DRIVER_PATCH and SESSION_PATCHES, read-only), its file named
later_NNNNN.txt in the dump directory instead of loads/load_NNNNN.txt (e2_goldens.run makes no loads directory and
lists only load.txt and tic_*); both are applied in memory around e2_build.build, no file changes. The run is made in
the strict, overflow and address builds, whose dumps and streams must be identical and clean.

The projection is m6a_state.levels' over DSIM47: level 1 is load.txt and the tic dumps before the second load's
session tic T; level 2 is later_T.txt and the tic dumps from T, with the previous level's K and RM rows dropped
(m6a_state.drop_previous) and the sounds read with the offset T. Level 2's start group is a carried start:
level_snapshot_m6a.carried_from of the session C row of tic T - 1 with the L row's P_Random index, and bob and the
psprite fields from level 1's last dump (m6a_state.UNRECORDED; the load dump must hold the same). Capture j of a level
is its state after j level tics (capture 0 the load).

A library: tools/reference/episode2_item_goldens.py plays these items and holds their goldens, over DSIM49."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E30  # noqa: E402  (read-only: texture_heights)
import level_snapshot_wire31 as E    # noqa: E402
import m6a_state as ST               # noqa: E402  (read-only: the later-load dump, UNRECORDED, drop_previous)
import m6b_build as MB               # noqa: E402  (read-only: session_text, replaced in memory for the build)
import e2_build as B                 # noqa: E402  (read-only: build, variant)
import e2_goldens as G               # noqa: E402  (read-only: run, clean, STREAMS, v)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: driver_text, game_mode)
import wire31_goldens as W31G        # noqa: E402  (read-only: digest, sha, BUILDS)

SCHEMA = 'DOOM-WIRE31-CARRY-v1'
SESSION = [(old, new.replace('loads/load_%05d.txt', 'later_%05d.txt')) for old, new in ST.SESSION_PATCHES]
VARIANTS = {
    'keepstr': G.v('g_game.c', 785, 'memset (p->powers, 0, sizeof (p->powers));',
                   '{ int s = p->powers[pw_strength]; memset (p->powers, 0, sizeof (p->powers)); '
                   'p->powers[pw_strength] = s; }', ['CARRY', 'CARRYR'], 'strength kept across the exit'),
    'keepcard': G.v('g_game.c', 786, 'memset (p->cards, 0, sizeof (p->cards));', ';', ['CARRY', 'CARRYR'],
                    'the keys kept across the exit'),
}
sha = W31G.sha


def build(work, cc, name='strict'):
    plain_d, plain_s = B.driver_text, MB.session_text
    B.driver_text = lambda: ST.patched(W30G.driver_text(), [ST.DRIVER_PATCH])
    MB.session_text = lambda: ST.patched(plain_s(), SESSION)
    try: return B.build(name, work / 'build', cc)
    finally: B.driver_text, MB.session_text = plain_d, plain_s


def run(binary, inputs, work, tag, name='CARRY'):
    out = work / 'runs' / f'{name}{tag}'
    r = G.run(binary, name, inputs, out, extra=['--w30-out', str(work / 'runs' / f'{name}{tag}.w30')], keep=True)
    r['w30'] = (work / 'runs' / f'{name}{tag}.w30').read_text()
    return r


def levels(r, inputs, perturb=None, name='CARRY'):
    """[dict(map, tic, gametic, start, captures, mapg)] of the run's two levels (module documentation). `perturb`
    (level, capture, function of the dump) alters one dump in memory."""
    loads = S6.rows(r['session'], 'L')
    if [l['map'] for l in loads] != [1, 2]: sys.exit(f'{name}: loads of maps {[l["map"] for l in loads]}')
    T = loads[1]['tic']
    tics = r['names'][1:]
    order = ['load.txt'] + [n for n in tics if int(n[4:9]) < T] + [f'later_{T:05}.txt'] + [n for n in tics if int(n[4:9]) >= T]
    marks = [(int(f[1]), {}) for f in (l.split(',') for l in r['w30'].splitlines()) if f[0] == 'D']
    rows = [l for l in r['w30'].splitlines() if l[:3] in ('AC,', 'AP,')]
    if rows or len(marks) != len(order): sys.exit(f'{name}: {len(rows)} mover slots, {len(marks)} observer dumps')
    wads = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)]
    data = WAD.lump(name)[0]
    lumps = ST.extra_lumps(dict(wads=wads, lmp_path=inputs / f'{name}.lmp'))
    stream, out, last = M5S.SoundStream(text=r['sound']), [], None
    k = order.index(f'later_{T:05}.txt')
    for level, names in ((0, order[:k]), (1, order[k:])):
        l = loads[level]
        dumps = [L.Dump(str(r['dumps'] / n)) for n in names]
        if level == 0: start = ('new', dict(S6.fresh(0)))
        else:
            c = next(x for x in S6.rows(r['session'], 'C') if x['tic'] == T - 1)
            p = S6.carried_from(c, l['prndindex_before'])
            p.update({f: ST.p_row(last)[col] for f, col in ST.UNRECORDED.items()})
            if any(ST.p_row(dumps[0])[col] != p[f] for f, col in ST.UNRECORDED.items()):
                sys.exit(f'{name}: the load dump does not hold the carried bob and psprites')
            first = min(s for s, _ in dumps[0].serials.values())
            dumps = [ST.drop_previous(d, first) for d in dumps]
            start = ('carried', p)
        if perturb and perturb[0] == level: perturb[2](dumps[perturb[1]])
        proj = E.Projector(L.MapData(str(wads[0]), f'E2M{l["map"]}', lumps), data[1], l['map'],
                           ST.Shifted(stream, max(l['tic'], 0)), start, data[5], data[6],
                           E30.texture_heights([str(w) for w in wads]), {}, W30G.game_mode(r))
        caps, mapg = [], None
        for j, d in enumerate(dumps):
            fields, _ = proj.step(d, dumps[j + 1] if j + 1 < len(dumps) else None)
            mapg = mapg or sha(S6.framed([x for x in fields if x[0].startswith('map.')]))
            caps.append(W31G.digest(fields))
        last = dumps[-1]
        out.append(dict(map=l['map'], tic=max(l['tic'], 0), gametic=S6.start_gametic(r['session'], level),
                        start=start[1], captures=caps, mapg=mapg))
    return out


def text(items):
    """The golden: the header, then per item (rec, levels, variants) its rows, CARRY's first."""
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire31_carry.py: the genuine Episode 2 runner (wire 30\'s observer, the M6a state '
            'variant\'s later-load dump) and the independent DSIM47 encoder; never from Rust output',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j of a level is its state after j level tics',
            '#state,wire31_state.txt\'s state digest (wire31_goldens.digest)',
            '#columns,I,item,game_mode,skill,tics,run_captures,dumps_sha256,wads',
            '#columns,L,item,level,map,load_tic,start_gametic,p_random,attack_down,use_down,captures,map_sha256,sequence_sha256',
            '#columns,C,item,level,capture,state_sha256',
            '#columns,V,variant,item,level,first_differing_capture,variant_state_sha256']
    rows = []
    for n, (rec, lv, variants) in items.items():
        rows.append(f"I,{n},{rec['mode']},{rec['skill']},{rec['tics']},{rec['run_captures']},{rec['dumps']},{';'.join(WAD.wads(n))}")
        for k, v in enumerate(lv):
            p = v['start']
            rows.append(f"L,{n},{k},{v['map']},{v['tic']},{v['gametic']},{p['p_random']},{p['attack_down']},"
                        f"{p['use_down']},{len(v['captures'])},{v['mapg']},{sha(b''.join(bytes.fromhex(c) for c in v['captures']))}")
            rows += [f'C,{n},{k},{j},{d}' for j, d in enumerate(v['captures'])]
        rows += [f'V,{name},{n},{k},{j},{d}' for name, k, j, d in variants]
    return '\n'.join(head + rows) + '\n'
