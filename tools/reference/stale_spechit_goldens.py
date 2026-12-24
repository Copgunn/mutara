#!/usr/bin/env python3
"""The stale `spechit` item (STALESPC, E1M1, registered, skill 3) against the genuine engine over DSIM49 and DSIM45.
Expected values come from the genuine linuxdoom-1.10 runner and the independent encoders level_snapshot_wire33.py
(DSIM49, through wire32_goldens.project with that module as its encoder, as wire33_goldens.py does) and
level_snapshot_wire29.py (DSIM45), never from Rust output.

The original clears a non-reusable line the player uses at once (P_ChangeSwitchTexture, p_switch.c:211-212), and the
use block runs before the weapon (p_user.c:326, 334). A monster the player's shot then wakes from its spawn state runs
A_Chase inside the players phase (p_inter.c:912-914). If its P_Move (p_enemy.c:764-766, movecount 1 or more) is
blocked with that line the only special line its box touches, the line is not in `spechit` (p_map.c:239-244), so
P_Move returns false keeping `movedir` (p_enemy.c:310-311); with the line still special it would set DI_NODIR
(p_enemy.c:313), and P_NewChaseDir reads `movedir` as `olddir` (p_enemy.c:378-379): kept, it forbids the turnaround
(p_enemy.c:416-419) and makes one more draw (p_enemy.c:450).

The room (our own; nothing from any IWAD): a corridor 64 wide (CW, CE) ends at a ledge 32 high (LEDGE, tag 1); the S1
line 23 (lowerFloorToLowest on tag 1) is a passable line between CW and CE; an alcove of nukage (special 7) opens north
of CW. A zombieman stands on the ledge and sees the player; its shots, aimed at the first shootable thing on the line
(P_AimLineAttack), wake a Demon in the corridor, which walks east and bites the zombieman dead (p_inter.c:904-914)
while the player hides in the alcove, whose nukage hits (one draw each, p_spec.c:1029-1033, p_inter.c:894) move the
random index until the pistol's shot draws no pain. The Demon's next A_Chase finds no live target and no player in
sight and returns to its spawn state (p_enemy.c:704-711), facing east against the ledge with `movedir` east and
`movecount` 1. The player comes back behind it, out of its view (p_enemy.c:543-549), presses fire and, four tics later
(S_PISTOL1, info.c:149), use: the use spends line 23, the pistol's shot wakes the Demon without pain, and its A_Chase
moves east into the ledge, its box over line 23 and the step (p_map.c:476-478).

Runs: the strict build (wire30_goldens.build and run, read-only, with its slot observer); the `witness` build, the
strict text plus an observer that prints every failed P_Move (leveltime, type, x, y, movedir, numspechit, floatok, the
`spechit` lines and every line PIT_CheckLine's box touched, with its special) and every P_NewChaseDir's `olddir`,
whose dumps must equal the strict build's (the observer changes nothing); and the `staleuse` build, the witness build
with the use's clear held until the players phase ends (p_switch.c:212 moved to before P_RunThinkers, p_tick.c:152):
the line stays special for the woken monster, the reading's model of a port that stages the clear.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/stale_spechit_state.txt  DOOM-STALE-SPECHIT-STATE-v1: F rows (each generated input file's bytes and
      SHA-256), the I row, a C row per capture (tests/reference/wire29_state.txt's state digest over DSIM49 and over
      DSIM45, and the staleuse build's over DSIM45), W rows (the facts below, from the strict dumps and the observer)
      and the V row (the staleuse build's first differing capture and its digests there over DSIM49 and DSIM45).

The tool fails unless the run is clean; the witness dumps equal the strict ones; at the wake capture the Demon was in
S_SARG_STND with `movedir` 0 and `movecount` 1 or more in the capture before, the line had special 23 there and 0
here, and the zombieman is dead; the genuine observer shows that tic's failed P_Move with numspechit 0, `movedir` 0,
line 23 (special 0) and the ledge's line the only touched lines, then `olddir` 0; the
staleuse observer shows numspechit 1 with line 23 alone, then `olddir` 8; and the staleuse build first differs over
both formats at the wake capture. --selftest also adds 1 to the Demon's `movecount` in the wake capture's dump in
memory and requires that capture's digest, and only it, to change in both formats.

    stale_spechit_goldens.py [--check] [--selftest] [--work DIR] [--cc CC]
    stale_spechit_goldens.py --out DIR     write the inputs (no engine run), checked against the F rows
"""
import argparse, hashlib, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire29 as E29  # noqa: E402  the DSIM45 encoder
import level_snapshot_wire33 as E33  # noqa: E402  the DSIM49 encoder
import m6a_state as ST               # noqa: E402  (read-only: Shifted, extra_lumps)
import m6a_wad as W                  # noqa: E402  (read-only: the WAD writer)
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: clean, at, MT)
import e2_wad as WAD                 # noqa: E402  (read-only: the room builder, script format and WAD set)
import wire29_goldens as W29G        # noqa: E402  (read-only: digest over DSIM45)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, game_mode, driver_text)
import wire32_goldens as W32G        # noqa: E402  (read-only: project)

STATE, SCHEMA = ROOT / 'tests/reference/stale_spechit_state.txt', 'DOOM-STALE-SPECHIT-STATE-v1'
NAME, GROUP, SLOT = 'STALESPC', 'stalespc', 'E1M1'
S1_LOWEST, NUKAGE = 23, 7            # p_switch.c (S1 lowerFloorToLowest); p_spec.c:1029-1033 (5 damage every 32 tics)
DI_NODIR = 8                         # p_enemy.c dirtype_t
# The player: seen by the zombieman until it turns on the Demon; into the alcove, long enough for its nukage hits; back
# behind the Demon; fire, then use with the pistol's shot (S_PISTOL1 lasts 4 tics, info.c:149).
LINES = ['idle 220', 'cmd 14 0 -40 0 0', 'idle 226', 'cmd 11 0 40 0 0', 'idle 20', 'cmd 41 25 0 0 0', 'idle 44',
         'cmd 1 0 0 0 ATTACK', 'idle 3', 'cmd 1 0 0 0 USE', 'idle 30']
WITNESS_C = r'''int ss_watch, ss_ntouch;
line_t* ss_touch[16];
line_t* ss_staged;
'''
REPORT_C = r'''extern int ss_watch, ss_ntouch;
extern line_t* ss_touch[16];
static void ss_report (mobj_t* actor)
{
    int i;
    fprintf (stderr, "SS,move,%d,%d,%d,%d,%d,%d,%d", leveltime, actor->type, actor->x, actor->y, actor->movedir,
             numspechit, floatok);
    for (i = 0; i < numspechit; i++) fprintf (stderr, ",s%d", (int) (spechit[i] - lines));
    for (i = 0; i < ss_ntouch; i++) fprintf (stderr, ",t%d:%d", (int) (ss_touch[i] - lines), ss_touch[i]->special);
    fprintf (stderr, "\n");
}
'''
WITNESS = {
    'p_map.c': [G.at('p_map.c', 189, 'boolean PIT_CheckLine (line_t* ld)', WITNESS_C + 'boolean PIT_CheckLine (line_t* ld)'),
                G.at('p_map.c', 197, '\treturn true;\n', '\treturn true;\n    if (ss_watch && ss_ntouch < 16) ss_touch[ss_ntouch++] = ld;\n', k=2)],
    'p_enemy.c': [G.at('p_enemy.c', 272, 'boolean P_Move', REPORT_C + 'boolean P_Move'),
                  G.at('p_enemy.c', 293, 'try_ok = P_TryMove (actor, tryx, tryy);',
                       'ss_watch = 1; ss_ntouch = 0;\n    try_ok = P_TryMove (actor, tryx, tryy);\n    ss_watch = 0;\n'
                       '    if (!try_ok) ss_report (actor);'),
                  G.at('p_enemy.c', 378, 'olddir = actor->movedir;',
                       'olddir = actor->movedir;\n    fprintf (stderr, "SS,chase,%d,%d,%d\\n", leveltime, actor->type, olddir);')],
}
STALE = {
    'p_switch.c': [G.at('p_switch.c', 211, '\tline->special = 0;', '\t{ extern line_t* ss_staged; ss_staged = line; }', k=2)],
    'p_tick.c': [G.at('p_tick.c', 152, 'P_RunThinkers ();',
                      '{ extern line_t* ss_staged; if (ss_staged) ss_staged->special = 0, ss_staged = 0; }\n    P_RunThinkers ();')],
}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def room():
    p = WAD.Room(GROUP, wall='M5WALLA')
    cw = WAD.sec(p, 'CW', (-512, -32, -48, 32), fpic='M5FLAT1')
    ce = WAD.sec(p, 'CE', (-48, -32, 0, 32), fpic='M5FLAT1')
    WAD.sec(p, 'LEDGE', (0, -32, 48, 32), floor=32, tag=1)
    WAD.sec(p, 'ALCOVE', (-480, 32, -416, 160), special=NUKAGE, fpic='M5FLAT4')
    p.special(cw, ce, (-48, 0), S1_LOWEST, 1)
    p.thing(-448, 0, WAD.E, WAD.PLAYER)
    p.thing(-196, 0, WAD.E, WAD.DEMON)               # its back to the player (P_LookForPlayers, p_enemy.c:543-549)
    p.thing(24, 0, WAD.WE, WAD.ZOMBIE)               # it cannot step down (p_map.c:480-482)
    return p


ITEM = WAD.item(GROUP, 1, LINES, 'a Demon woken by the pistol in the tic the player spends the S1 line its blocked '
                'move touches; registered', episode=1)


def install():
    WAD.ROOMS[GROUP] = {SLOT: room}; WAD.ITEMS[NAME] = ITEM


def files():
    """{name: bytes} of the generated inputs: the IWAD, e2_wad.py's picture PWAD and the demo."""
    install()
    return {f'{GROUP}.wad': W.wad(b'IWAD', W.R.framing() + [(SLOT, b'')] + WAD.map_lumps(room())),
            WAD.GFX: W.wad(b'PWAD', WAD.gfx_lumps()), f'{NAME}.lmp': WAD.lump(NAME)[0]}


def project45(r, inputs, perturb=None):
    """[DSIM45 state digests]: level_snapshot_wire29's projector over the run's dumps, as wire30_goldens.project
    builds its projector (a new game at index 0, the item's WADs and sound stream)."""
    wads = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(NAME)]
    loads = S6.rows(r['session'], 'L')
    if len(loads) != 1 or loads[0]['prndindex_before'] != 0: sys.exit('the run is not one new game at index 0')
    data = WAD.lump(NAME)[0]
    mapdata = L.MapData(str(wads[0]), SLOT, ST.extra_lumps(dict(wads=wads, lmp_path=inputs / f'{NAME}.lmp')))
    sounds = ST.Shifted(M5S.SoundStream(text=r['sound']), max(loads[0]['tic'], 0))
    proj = E29.Projector(mapdata, data[1], data[3], sounds, ('new', dict(S6.fresh(0))), data[5], data[6])
    names, caps = r['names'], []
    following = L.Dump(str(r['dumps'] / names[0]))
    for j in range(len(names)):
        d, following = following, L.Dump(str(r['dumps'] / names[j + 1])) if j + 1 < len(names) else None
        if perturb and perturb[0] == j: perturb[1](d)
        caps.append(W29G.digest(proj.step(d, following)[0]))
    return caps


def project49(r, inputs, perturb=None):
    """[DSIM49 state digests], the map digest: wire32_goldens.project with level_snapshot_wire33 as its encoder."""
    real, W32G.E = W32G.E, E33
    try:
        if perturb is None: return W32G.project(NAME, r, inputs, pins=False)[:2]
        loader, at, change = L.Dump, r['names'][perturb[0]], perturb[1]
        def load(path):
            d = loader(path)
            if Path(path).name == at: change(d)
            return d
        L.Dump = load
        try: return W32G.project(NAME, r, inputs, pins=False)[:2]
        finally: L.Dump = loader
    finally: W32G.E = real


def mobj(d, kind):
    rows = [m for k, m in d.thinkers if k == 'M' and m['type'] == G.MT(kind)]
    if len(rows) != 1: sys.exit(f'{len(rows)} mobjs of type {kind} at level tic {d.tic}')
    return rows[0]


def linedefs():
    """[(special, the floor heights of its sectors)] per linedef of the generated map (doomdata.h layouts)."""
    import struct
    lumps = dict(WAD.map_lumps(room()))
    sec = [struct.unpack_from('<h', lumps['SECTORS'], 26 * i)[0] for i in range(len(lumps['SECTORS']) // 26)]
    side = lambda k: sec[struct.unpack_from('<h', lumps['SIDEDEFS'], 30 * k + 28)[0]]
    out = []
    for i in range(len(lumps['LINEDEFS']) // 14):
        _v1, _v2, _flags, special, _tag, s0, s1 = struct.unpack_from('<hhhhhhh', lumps['LINEDEFS'], 14 * i)
        out.append((special, (side(s0),) + ((side(s1),) if s1 != -1 else ())))
    return out


def observed(r):
    return [l.split(',')[1:] for l in r['stderr'].splitlines() if l.startswith('SS,')]


def facts(r, w, s):
    """The wake capture k and the W rows: from the strict dumps, the Demon's state, movedir and movecount in capture
    k-1 and k, line 23's special in both; from the witness and staleuse observers, the Demon's failed P_Move and the
    P_NewChaseDir that follows it at leveltime k-1 (the dump of capture j holds leveltime j)."""
    dumps = [L.Dump(str(r['dumps'] / n)) for n in r['names']]
    stand = {i for i, x in enumerate(L.STATES) if x['name'] in ('S_SARG_STND', 'S_SARG_STND2')}
    defs = linedefs()
    (line,) = [i for i, (sp, _f) in enumerate(defs) if sp]
    (step,) = [i for i, (_s, f) in enumerate(defs) if sorted(f) == [0, 32]]
    if defs[line][0] != S1_LOWEST: sys.exit('the map\'s one special line is not 23')
    k = next(j for j in range(1, len(dumps)) if dumps[j].lines[line]['special'] == 0)
    a0, a1 = mobj(dumps[k - 1], 'SERGEANT'), mobj(dumps[k], 'SERGEANT')
    if a1['state'] in stand: sys.exit('the Demon is not woken in the tic line 23 is spent')
    if L.STATES[a0['state']]['name'] != 'S_SARG_STND' or a0['movedir'] != 0 or a0['movecount'] < 1:
        sys.exit(f'the Demon before the wake: {L.STATES[a0["state"]]["name"]}, movedir {a0["movedir"]}, movecount {a0["movecount"]}')
    if (dumps[k - 1].lines[line]['special'], dumps[k].lines[line]['special']) != (S1_LOWEST, 0):
        sys.exit('line 23 is not spent in the wake tic')
    if mobj(dumps[k], 'POSSESSED')['health'] > 0: sys.exit('the zombieman is alive at the wake')
    demon, tic = G.MT('SERGEANT'), k - 1

    def at_wake(rows, label):
        moves = [x for x in rows if x[0] == 'move' and int(x[1]) == tic and int(x[2]) == demon]
        chases = [x for x in rows if x[0] == 'chase' and int(x[1]) == tic and int(x[2]) == demon]
        if len(moves) < 1 or len(chases) < 1: sys.exit(f'{label}: no failed P_Move and P_NewChaseDir of the Demon at {tic}')
        m = moves[0]
        touched = {int(t[1:].split(':')[0]): int(t.split(':')[1]) for t in m[8:] if t.startswith('t')}
        return dict(movedir=int(m[5]), numspechit=int(m[6]), floatok=int(m[7]),
                    spechit=[int(t[1:]) for t in m[8:] if t.startswith('s')], touched=touched, olddir=int(chases[0][3]))
    g, v = at_wake(observed(w), 'witness'), at_wake(observed(s), 'staleuse')
    if (g['numspechit'], g['movedir'], g['olddir'], g['touched']) != (0, 0, 0, {line: 0, step: 0}):
        sys.exit(f'the genuine P_Move at the wake is not the item\'s: {g}')
    if (v['numspechit'], v['spechit'], v['movedir'], v['olddir']) != (1, [line], 0, DI_NODIR):
        sys.exit(f'the staleuse P_Move at the wake is not the reading\'s: {v}')
    rows = [('wake', k, 'the capture whose tic wakes the Demon (capture k holds leveltime k)'),
            ('line', line, 'the S1 line 23 (the map\'s only special line)'),
            ('step', step, 'the ledge\'s line (floors 0 and 32: too high a step up for P_TryMove at p_map.c:476-478)'),
            ('before', f'{L.STATES[a0["state"]]["name"]}:{a0["movedir"]}:{a0["movecount"]}', 'the Demon in capture k-1: state:movedir:movecount'),
            ('after', f'{L.STATES[a1["state"]]["name"]}:{a1["movedir"]}:{a1["movecount"]}', 'the Demon in capture k'),
            ('special', f'{S1_LOWEST}:0', 'line 23 in captures k-1 and k'),
            ('genuine', f'{g["numspechit"]}:{g["movedir"]}:{g["olddir"]}:' + ';'.join(f'{i}={x}' for i, x in sorted(g['touched'].items())),
             'witness: numspechit:movedir after P_TryMove:olddir:touched line=special'),
            ('staleuse', f'{v["numspechit"]}:{v["movedir"]}:{v["olddir"]}:' + ';'.join(map(str, v['spechit'])),
             'staleuse: numspechit:movedir after P_TryMove:olddir:spechit')]
    return k, rows, line


def bump(d):
    for kind, m in d.thinkers:
        if kind == 'M' and m['type'] == G.MT('SERGEANT'): m['movecount'] += 1


def records(work, cc, inputs, selftest):
    install()
    strict = W30G.build(work, cc)
    witness = B.variant('witness', WITNESS, work / 'build', cc)
    stale = B.variant('staleuse', {**WITNESS, **STALE}, work / 'build', cc)
    r, w, s = (W30G.run(b, NAME, inputs, work, t) for b, t in ((strict, ''), (witness, '_witness'), (stale, '_staleuse')))
    for label, x in (('strict', r), ('witness', w), ('staleuse', s)):
        if not G.clean(x): sys.exit(f'the {label} run is not clean: {x["stderr"][-300:]}')
    if w['digests'] != r['digests']: sys.exit('the witness dumps differ from the strict ones')
    k, wrows, _line = facts(r, w, s)
    c49, mapg = project49(r, inputs)
    c45 = project45(r, inputs)
    v49, v45 = project49(s, inputs)[0], project45(s, inputs)
    first = [next((j for j, (a, b) in enumerate(zip(x, y)) if a != b), None) for x, y in ((c49, v49), (c45, v45))]
    if first != [k, k]: sys.exit(f'the staleuse build first differs at {first}, not at the wake capture {k}')
    tests = []
    if selftest:
        for label, caps, alt in (('DSIM49', c49, project49(r, inputs, (k, bump))[0]), ('DSIM45', c45, project45(r, inputs, (k, bump)))):
            tests.append((label, k, [j for j, (a, b) in enumerate(zip(caps, alt)) if a != b]))
    data, tics = WAD.lump(NAME)
    rec = dict(mode=W30G.game_mode(r), episode=data[2], map=data[3], skill=data[1], tics=tics, run_captures=len(r['digests']),
               dumps=sha(''.join(r['digests'])), c49=c49, c45=c45, s45=v45, mapg=mapg, facts=wrows, variant=(k, v49[k], v45[k]))
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return rec, tests


def state_text(fs, rec):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/stale_spechit_goldens.py: the genuine Episode 2 runner (strict build, wire 30\'s slot '
            'observer) and the independent encoders level_snapshot_wire33.py (DSIM49) and level_snapshot_wire29.py (DSIM45); '
            'never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(W30G.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the capture without map.* and events.* (level_compare.stripped framing) followed by its '
            'events.sounds.* fields (per-field framing), over DSIM49 and over DSIM45; map: SHA-256 of the DSIM49 map.* fields of capture 0',
            '#columns,F,file,bytes,sha256',
            '#columns,I,item,game_mode,episode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence49_sha256,sequence45_sha256',
            '#columns,C,item,capture,state49_sha256,state45_sha256,staleuse45_sha256 (the staleuse build over DSIM45)',
            '#columns,W,item,fact,value,meaning',
            '#columns,V,staleuse,item,first_differing_capture,state49_sha256,state45_sha256 (p_switch.c:212 held to p_tick.c:152)']
    seq = lambda caps: sha(b''.join(bytes.fromhex(c) for c in caps))
    rows = [f'F,{n},{len(b)},{sha(b)}' for n, b in sorted(fs.items())]
    rows.append(f"I,{NAME},{rec['mode']},{rec['episode']},{rec['map']},{rec['skill']},{rec['tics']},{rec['run_captures']},"
                f"{rec['dumps']},{len(rec['c49'])},{';'.join(WAD.wads(NAME))},{rec['mapg']},{seq(rec['c49'])},{seq(rec['c45'])}")
    rows += [f'C,{NAME},{j},{a},{b},{c}' for j, (a, b, c) in enumerate(zip(rec['c49'], rec['c45'], rec['s45']))]
    rows += [f'W,{NAME},{f},{v},{m}' for f, v, m in rec['facts']]
    rows.append(f"V,staleuse,{NAME},{rec['variant'][0]},{rec['variant'][1]},{rec['variant'][2]}")
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'stale_spechit')
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--out', type=Path, help='only write the generated inputs under DIR, checked against the F rows')
    a = ap.parse_args()
    for d in (a.work.resolve(), a.out.resolve() if a.out else None):
        if d and (d == ROOT or ROOT in d.parents): sys.exit('--work and --out must lie outside the repository')
    fs = files()
    if a.out:
        pinned = {f[1]: f[3] for f in (l.split(',') for l in STATE.read_text().splitlines()) if f[0] == 'F'}
        if pinned != {n: sha(b) for n, b in fs.items()}: print(f'the inputs differ from the F rows of {STATE.name}'); return 1
        a.out.mkdir(parents=True, exist_ok=True)
        for n, b in fs.items(): (a.out / n).write_bytes(b)
        print(f'wrote {len(fs)} files under {a.out.resolve()}, equal to the F rows'); return 0
    work = a.work.resolve()
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in fs.items(): (inputs / n).write_bytes(b)
    rec, tests = records(work, a.cc, inputs, a.selftest)
    k = rec['variant'][0]
    print(f"{NAME}: {rec['mode']}, E{rec['episode']}M{rec['map']}, {rec['tics']} tics, {len(rec['c49'])} captures over DSIM49 "
          f"and DSIM45; the Demon woken at capture {k}; staleuse first differs at capture {k} in both")
    for f, v, _m in rec['facts']: print(f'  {f}: {v}')
    for label, j, changed in tests:
        ok = changed == [j]
        print(f'selftest {"pass" if ok else "FAIL"}: the Demon\'s movecount of capture {j} raised over {label}: digests changed at {changed}')
        if not ok: return 1
    if a.selftest and len(tests) != 2: print('selftest FAIL: not every format was checked'); return 1
    text = state_text(fs, rec)
    if a.check:
        if not STATE.exists() or STATE.read_text() != text:
            print(f'{STATE.relative_to(ROOT)} differs from the regenerated text'); return 1
        print(f'{STATE.name} matches (1 item, {len(rec["c49"])} captures)')
    else:
        STATE.write_text(text)
        print(f'wrote {STATE.relative_to(ROOT)} (1 item, {len(rec["c49"])} captures)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
