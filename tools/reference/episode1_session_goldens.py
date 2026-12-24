#!/usr/bin/env python3
"""Episode 1 in the episode session against the genuine engine: session, sound, E2, frame and pause rows and the
DSIM49 digests of every level of the Episode 1 session items, for the Rust comparisons row for row
(crates/doom-game/tests/episode1_session_genuine.rs). Expected values come from the genuine linuxdoom-1.10 runner and
the independent DSIM49 encoder level_snapshot_wire33.py, never from Rust output.

The runner, the runs and the per-level projection are m7a_session_goldens.py's (imported read-only): the Episode 2
runner with the slot observer and the later-load dumps (wire31_carry.build), which plays Episode 1 in the genuine text
(the demo header's episode byte, g_game.c:1596-1598), in the strict, overflow and address builds (address with
ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer coverage). Every item runs in the three builds
with --render none (dumps, later-load dumps, observer rows and streams identical, a clean exit), then in the strict build
rendered at each screen size of RENDER (dumps and the session, sound and E2 streams equal to the plain run's).
m7a_session_goldens.levels projects every level; this tool gives it the DSIM49 projector (level_snapshot_wire33) and
the DSIM49 digest in place of DSIM48's, in memory (no module file changes).

Items (ITEMS, episode 1 in the demo header; the maps are e2_wad.epi_map corridors and e2_wad.start_room, generated here,
nothing from any IWAD):
  CHAIN1, CHAIN1R   E1M1's exit, the intermission, E1M2 (a room open to the sky): registered, and retail, where every
                    load's pack_plut test (equal to retail, doomdef.h:38-57) looks up SKY3 and then sets SKY1, gamemap
                    below 12 (g_game.c:458-462); SKY3 is in the data, and the data variant nosky3 shows the lookup
  SECRET1           E1M3's secret exit to E1M9, E1M9's exit back to E1M4 (g_game.c:1087-1096), E1M4's exit to E1M5
  BOSS1, BOSS1R     E1M8's exit: the victory with no intermission (g_game.c:1033-1038), the E1TEXT finale on FLOOR4_8
                    (f_finale.c:117-120) and its art screen, HELP2 in registered and CREDIT in retail (f_finale.c:712-720)
  PAUSE1            paused in E1M1 and in the intermission, cleared by E1M2's load (g_game.c:494, 701-711; wi_stuff.c:1480)
  CLMP1M0, CLMP1M10, CLMP1E0   G_InitNew's clamps of the header's map 0 (E1M1), map 10 (E1M9) and episode 0 (episode
                    1, E1M1) (g_game.c:1386-1412)
Demos are e2_wad.lump's with m7a_session_wad.lump's header bytes and pause presses.

Variants (VARIANTS): strict builds with exact-once replacements of the original text, run as the item is (rendered at
screen size 10); a V row gives the first differing place as m7a_session_goldens.variant_row does, the DSIM49 place in
the dsim48_* columns. A STOPS variant must end the run with its I_Error text.

Data variants (DATA): the genuine strict build, unaltered, on an item's demo and WADs with one more PWAD loaded last,
run as the item is (a demo file of its own, the item's bytes); each is a STOPS variant and gets a V row of the item:
  nosky3            CHAIN1R with e1nosky3.wad, PNAMES and a TEXTURE1 without SKY3 (W_CheckNumForName takes the last
                    TEXTURE1, w_wad.c:376-386; r_data.c:463): G_DoLoadLevel's SKY3 lookup at the first load
                    (g_game.c:458-462) stops in R_TextureNumForName's I_Error (r_data.c:718-729) before any session
                    row is written

--selftest: an extra P_Random draw before session tic 20 of CHAIN1 (first differing capture 21, DSIM49 0:21, the G row
of tic 20); a flipped pixel in the frame of session tic 5 of CHAIN1 (frame row 5, dumps equal); one changed session row
of SECRET1 in memory, which the --check comparison must name; level.episode 2 in capture 10 of SECRET1's E1M9, which
must change that capture's digest and no other.

Outputs (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/episode1_session_inputs.txt  DOOM-EPISODE1-SESSION-INPUTS-v1: the generated inputs' digests (DATA's
                                               PWADs and demo files among them)
  tests/reference/episode1_session.txt         DOOM-EPISODE1-SESSION-v1: I, L, V and S rows (the #columns lines)
  tests/reference/episode1_session/ITEM.session, .sound, .e2, .sbN.frames, .sb10.pause (PAUSE1), .dsim49
                                               as m7a_session_goldens.py's files, the captures over DSIM49

    episode1_session_goldens.py [--check] [--selftest] [--only ITEM[,ITEM]] [--work DIR] [--cc CC] [--jobs N]
    episode1_session_goldens.py --inputs DIR     check the generated inputs against their digests and write them
                                                 under DIR (for the Rust test)
"""
import argparse, concurrent.futures, hashlib, shutil, struct, sys, types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_compare as K            # noqa: E402  (read-only: stripped)
import level_snapshot_m6a as S6      # noqa: E402  (read-only: framed)
import level_snapshot_wire33 as E33  # noqa: E402  the DSIM49 encoder
import m6a_goldens as G6             # noqa: E402  (read-only: golden_frames, golden_sound)
import m6a_wad as W                  # noqa: E402  (read-only: the WAD writer)
import m6b_goldens as M6BG           # noqa: E402  (read-only: VARIANTS)
import m6b_wad as M6B                # noqa: E402  (read-only: pause_picture)
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: clean, body, first_diff, item_facts, v)
import e2_wad as WAD                 # noqa: E402  (read-only; its tables extended in memory by install())
import demo_end_state as END         # noqa: E402  (install: the E2 stream's X row, the state the demo's end leaves)
import m7a_session_wad as M7         # noqa: E402  (read-only: lump, PAUSE_LINES; its ITEMS extended in memory)
import m7a_session_goldens as M7G    # noqa: E402  (read-only: run, levels, first_capture, variant_row, row_at, compare)
import wire31_carry as CARRY         # noqa: E402  (read-only: build)

INDEX, SCHEMA, DIR = ROOT / 'tests/reference/episode1_session.txt', 'DOOM-EPISODE1-SESSION-v1', ROOT / 'tests/reference/episode1_session'
INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/episode1_session_inputs.txt', 'DOOM-EPISODE1-SESSION-INPUTS-v1'
BUILDS = ('strict', 'overflow', 'address')
epi = lambda name, **kw: (lambda: WAD.epi_map(name, **kw))
ROOMS = {'e1sky': {'E1M1': epi('e1m1'), 'E1M2': WAD.start_room},
         'e1sec': {'E1M3': epi('e1m3', exit_special=51), 'E1M4': epi('e1m4'), 'E1M5': epi('e1m5'), 'E1M9': epi('e1m9')},
         'e1pse': {'E1M1': epi('e1m1'), 'E1M2': epi('e1m2')},
         'e1end': {'E1M8': epi('e1m8')}}
EXTRA = {'e1pse': [('M_PAUSE', M6B.pause_picture())]}
item = lambda *a, **kw: WAD.item(*a, episode=1, **kw)
CHAIN, SECRET, BOSS = WAD.ITEMS['CHAIN2']['lines'], WAD.ITEMS['SECRET2']['lines'], WAD.WALK + ['idle 1640']
ITEMS = {
    'CHAIN1': item('e1sky', 1, CHAIN, 'E1M1\'s exit, the intermission and E1M2, a room open to the sky, registered'),
    'CHAIN1R': item('e1sky', 1, CHAIN, 'the same in retail: each load looks up SKY3, then sets SKY1 (g_game.c:458-462)',
                    mode='retail'),
    'SECRET1': item('e1sec', 3, SECRET, 'E1M3\'s secret exit to E1M9, its exit back to E1M4 (g_game.c:1087-1096), E1M4 to E1M5'),
    'BOSS1': item('e1end', 8, BOSS, 'E1M8\'s exit: the victory, the E1TEXT finale on FLOOR4_8 and HELP2 (f_finale.c:117-120, 718-720)'),
    'BOSS1R': item('e1end', 8, BOSS, 'the same in retail: the art screen is CREDIT (f_finale.c:715-717)', mode='retail'),
    'PAUSE1': item('e1pse', 1, M7.PAUSE_LINES, 'the pause on an Episode 1 session: in E1M1, in the intermission, cleared by the '
                   'load of E1M2', pauses=[20, 36, 105, 107, 128]),
    'CLMP1M0': item('e1sky', 1, ['idle 35'], 'a header map byte 0 played as E1M1 (g_game.c:1407-1408)', header={3: 0}),
    'CLMP1M10': item('e1sec', 1, ['idle 35'], 'a header map byte 10 played as E1M9 (g_game.c:1410-1412)', header={3: 10}),
    'CLMP1E0': item('e1sky', 1, ['idle 35'], 'a header episode byte 0 played as episode 1, E1M1 (g_game.c:1386-1387)', header={2: 0}),
}
RENDER = {**{n: [10] for n in ITEMS}, 'CHAIN1': [10, 11]}
VARIANTS = {
    'victory8': (M7G.VARIANTS['victory8'][0], ['BOSS1'], 'g_game.c:1036, 1046: map 8 not the victory, E1M8 goes to the intermission'),
    'e2text': G.v('f_finale.c', 120, 'e1text;', 'e2text;', ['BOSS1'], 'the episode 1 finale shows E2TEXT'),
    'e1flat': G.v('f_finale.c', 119, '"FLOOR4_8"', '"SFLR6_1"', ['BOSS1'], 'the episode 1 finale on Episode 2\'s flat'),
    'help2': G.v('f_finale.c', 720, '"HELP2"', '"VICTORY2"', ['BOSS1'], 'the registered art screen draws VICTORY2'),
    'credit': G.v('f_finale.c', 717, '"CREDIT"', '"HELP2"', ['BOSS1R'], 'the retail art screen draws HELP2'),
    'lnodes1': G.v('wi_stuff.c', 189, '{ 71, 24 }', '{ 71, 16 }', ['SECRET1'], 'lnodes[0][8], E1M9\'s node, 8 rows higher'),
    'pause_keep': (M6BG.VARIANTS['pause_keep'][0], ['PAUSE1'], M6BG.VARIANTS['pause_keep'][2]),
    'mapclamp': (M7G.VARIANTS['mapclamp'][0], ['CLMP1M0'], 'g_game.c:1407: no clamp of a map byte below 1'),
    'mapclamp9': (M7G.VARIANTS['mapclamp9'][0], ['CLMP1M10'], 'g_game.c:1410: a map byte 10 kept'),
    'epclamp': (M7G.VARIANTS['epclamp'][0], ['CLMP1E0'], 'g_game.c:1386: no clamp of an episode byte below 1'),
}
NOSKY3 = 'e1nosky3.wad'
# variant: (the item, the data variant's demo file and item name, the PWAD loaded last, what it shows)
DATA = {'nosky3': ('CHAIN1R', 'NOSKY3R', NOSKY3, 'retail data with no SKY3 stops at the first load (g_game.c:458-462)')}
# The I_Error a STOPS variant ends in: S_Start's music for map 0 of episode 1, mus_e1m1 - 1 = mus_None (s_sound.c:236,
# 657-660), and for episode 0, mus_e1m1 - 9 = -8; for map 10, D_E2M1 exists and P_SetupLevel's lookup of "E1M:"
# ('0' + 10, p_setup.c:637-644) fails; with no SKY3 texture, R_TextureNumForName's "%s not found" (r_data.c:726-727).
STOPS = {'mapclamp': 'Bad music number 0', 'mapclamp9': 'E1M: not found', 'epclamp': 'Bad music number -8',
         'nosky3': 'R_TextureNumForName: SKY3 not found'}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def digest(fields):
    """The state digest of one DSIM49 capture (level_compare.stripped framing, then the events.sounds.* fields)."""
    body, _ = K.stripped(E33.VERSION, fields)
    return sha(body + S6.framed([(p, v) for p, v in fields if p.startswith('events.sounds.')]))


def install():
    """Registers the rooms and items in e2_wad's and m7a_session_wad's tables, the DATA items (their item's entry under
    their own name) and their last PWAD in e2_wad.wads, the DSIM49 projector and digest and the STOPS in
    m7a_session_goldens, and demo_end_state.py's X row in the runner, in memory (no module file changes)."""
    END.install()
    WAD.ROOMS.update(ROOMS); WAD.ITEMS.update(ITEMS); M7.ITEMS.update(ITEMS)
    data = {name: dict(ITEMS[base], what=what) for base, name, _w, what in DATA.values()}
    WAD.ITEMS.update(data); M7.ITEMS.update(data)
    last, wads = {name: w for _b, name, w, _ in DATA.values()}, WAD.wads
    WAD.wads = lambda name: wads(name) + ([last[name]] if name in last else [])
    M7G.E, M7G.W32G, M7G.STOPS = E33, types.SimpleNamespace(digest=digest), STOPS


def texture1_without(texture):
    """(PNAMES, TEXTURE1) of e2_wad.texture1 with one texture's entry left out (maptexture_t, r_data.c:84-93)."""
    pn, t1 = WAD.texture1()
    n = struct.unpack_from('<i', t1, 0)[0]
    entries = []
    for o in struct.unpack_from(f'<{n}i', t1, 4):
        patches = struct.unpack_from('<h', t1, o + 20)[0]
        entries.append(t1[o:o + 22 + 10 * patches])
    kept = [e for e in entries if e[:8].rstrip(b'\0') != texture.encode()]
    assert len(kept) == n - 1, texture
    base, offs = 4 + 4 * len(kept), []
    for e in kept: offs.append(base + sum(map(len, kept[:len(offs)])))
    return pn, struct.pack(f'<{len(kept) + 1}i', len(kept), *offs) + b''.join(kept)


def inputs_of():
    """{file name: bytes} of every generated input: the IWADs, e2_wad's e2_gfx.wad and the demos."""
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(ROOMS[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())] + EXTRA.get(g, []))
           for g in ROOMS}
    out[WAD.GFX] = W.wad(b'PWAD', WAD.gfx_lumps())
    pn, t1 = texture1_without('SKY3')
    out[NOSKY3] = W.wad(b'PWAD', [('PNAMES', pn), ('TEXTURE1', t1)])
    for name in [*ITEMS, *(d[1] for d in DATA.values())]:
        assert len(name) <= 8, name
        out[f'{name}.lmp'] = M7.lump(name)[0]
    assert all(out[f'{name}.lmp'] == out[f'{base}.lmp'] for base, name, _w, _ in DATA.values())
    return out


def inputs_text(fs):
    return f'#schema,{INPUTS_SCHEMA}\n#columns,file,bytes,sha256\n' + ''.join(
        f'{n},{len(b)},{sha(b)}\n' for n, b in sorted(fs.items()))


def record(name, bins, inputs, work):
    runs = {b: M7G.run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s, fails = runs['strict'], []
    for b, r in runs.items():
        if not G.clean(r) or any(r[k] != s[k] for k in ('digests', 'later', 'w30', *G.STREAMS)):
            fails.append(f'{name}: the {b} run is not clean or differs from the strict run: {r["stderr"][-300:]}')
    rec = dict(name=name, tics=M7.lump(name)[1], strict=s, rendered={}, fails=fails)
    for sb in RENDER[name]:
        r = M7G.run(bins['strict'], name, inputs, work, f'_sb{sb}', sb=sb)
        if not G.clean(r) or r['digests'] != s['digests'] or any(G.body(r[k]) != G.body(s[k]) for k in ('session', 'sound', 'e2')):
            fails.append(f'{name}: the screen size {sb} run is not clean or differs from the plain run')
        rec['rendered'][sb] = r
    rec['end'] = 'complete' if len(s['digests']) == rec['tics'] + 1 else f'level_tics:{len(s["digests"]) - 1}'
    fr = {sb: sha(G6.golden_frames(r['frames'])) for sb, r in rec['rendered'].items()}
    rec['digests'] = [sha(''.join(s['digests'])), sha(s['session']), sha(G6.golden_sound(s['sound'])), sha(s['m6b']), sha(s['e2']),
                      fr.get(10, '-'), fr.get(11, '-')]
    try: rec['levels'] = M7G.levels(s, name, inputs)
    except M7G.L.ProjectionError as e: sys.exit(f'{name}: the DSIM49 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    if any(v['episode'] != 1 for v in rec['levels']): fails.append(f'{name}: a level of another episode')
    return rec


def selftests(bins, recs, inputs, work, files):
    out = []
    if 'CHAIN1' in recs:
        rec = recs['CHAIN1']
        r = M7G.run(bins['strict'], 'CHAIN1', inputs, work, '_selfdraw', extra=['--selftest-extra-draw', '20'])
        k, lv = G.first_diff(rec['strict']['digests'], r['digests']), M7G.first_capture(rec['levels'], M7G.levels(r, 'CHAIN1', inputs))
        line = G.first_diff(G.body(rec['strict']['session']).splitlines(), G.body(r['session']).splitlines())
        at = M7G.row_at(rec['strict']['session'], line + 1)
        out.append(('an extra P_Random draw before session tic 20 of CHAIN1', f'capture {k}; DSIM49 {lv[0]}:{lv[1]}; session row {at}',
                    k == 21 and lv[:2] == (0, 21) and at == 'G:20'))
        r = M7G.run(bins['strict'], 'CHAIN1', inputs, work, '_selfpx', sb=10, extra=['--selftest-pixel', '5', '100', '50'])
        fr = lambda x: [l for l in G6.golden_frames(x['frames']).splitlines() if l.startswith('F,')]
        k = G.first_diff(fr(rec['rendered'][10]), fr(r))
        out.append(('one pixel of the frame of session tic 5 of CHAIN1 flipped', f'first differing frame row {k}',
                    k == 5 and r['digests'] == rec['strict']['digests']))
    if 'SECRET1' in recs:
        rec, n = recs['SECRET1'], 'SECRET1.session'
        lines = files[n].splitlines(keepends=True)
        k = next(i for i, l in enumerate(lines) if l.startswith('G,200,'))
        bad = M7G.compare({**files, n: ''.join(lines[:k] + [lines[k].replace(',', ',9', 1)] + lines[k + 1:])}, files)
        out.append(('one session row of SECRET1 changed in memory', f'the comparison names {" ".join(bad)}', bad == [f'{n}:{k + 1}']))
        k = next(i for i, v in enumerate(rec['levels']) if v['map'] == 9)
        def ep(proj): proj.episode = 2
        alt = M7G.levels(rec['strict'], 'SECRET1', inputs, (k, 10, ep))
        changed = [(i, j) for i, (a, b) in enumerate(zip(rec['levels'], alt)) for j, (x, y) in enumerate(zip(a['captures'], b['captures']))
                   if x != y]
        same = [len(v['captures']) for v in alt] == [len(v['captures']) for v in rec['levels']]
        out.append(('level.episode 2 in capture 10 of SECRET1\'s E1M9', 'digests changed at ' + ' '.join(f'{i}:{j}' for i, j in changed),
                    changed == [(k, 10)] and same))
    return out


def files_of(recs):
    """{file name under tests/reference/episode1_session: text}."""
    out = {}
    for n, rec in recs.items():
        s = rec['strict']
        out.update({f'{n}.session': s['session'], f'{n}.sound': G6.golden_sound(s['sound']), f'{n}.e2': s['e2']})
        for sb, r in rec['rendered'].items(): out[f'{n}.sb{sb}.frames'] = G6.golden_frames(r['frames'])
        if n == 'PAUSE1': out[f'{n}.sb10.pause'] = rec['rendered'][10]['m6b']
        out[f'{n}.dsim49'] = '#columns,C,level,capture,session_tic,state_sha256\n' + ''.join(
            f'C,{k},{j},{c[1]},{c[2]}\n' for k, v in enumerate(rec['levels']) for j, c in enumerate(v['captures']))
    return out


def index_text(recs, variants, tests):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/episode1_session_goldens.py: the genuine Episode 2 runner playing Episode 1 (strict build; '
            'overflow and address identical) and the independent DSIM49 encoder; never from Rust output',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j of a level is its state after j level tics',
            '#digests,dumps: SHA-256 over the dump digests in order; frames: of the golden rows; dsim48_* columns: DSIM49 places',
            '#columns,I,item,mode,skill,episode_byte,map_byte,tics,captures,end,dumps_sha256,session_sha256,sound_sha256,'
            'm6b_sha256,e2_sha256,frames10_sha256,frames11_sha256,rows_as,e2_pinned',
            '#columns,L,item,level,episode,map,load_tic,start_gametic,kind,captures,map_sha256,sequence_sha256',
            '#columns,V,variant,item,stream,place,genuine_row,variant_sha256,dsim48_place,dsim48_variant_sha256,dsim48_seen_sha256',
            '#columns,S,selftest,detail,pass']
    rows = []
    for n, rec in recs.items():
        data = M7.lump(n)[0]
        rows.append(f"I,{n},{ITEMS[n]['mode']},{data[1]},{data[2]},{data[3]},{rec['tics']},{len(rec['strict']['digests'])},{rec['end']},"
                    f"{','.join(rec['digests'])},{n},-")
        for k, v in enumerate(rec['levels']):
            rows.append(f"L,{n},{k},{v['episode']},{v['map']},{max(v['tic'], 0)},{v['gametic']},{v['kind']},{len(v['captures'])},"
                        f"{v['mapg']},{sha(b''.join(bytes.fromhex(c[2]) for c in v['captures']))}")
    rows += ['V,' + ','.join(map(str, x)) for x in variants]
    rows += [f'S,{w},{d},{int(ok)}' for w, d, ok in tests]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--only', help='authoring: these items only (nothing is written or compared)')
    ap.add_argument('--inputs', type=Path, help='write the generated inputs under DIR and stop')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'fold' / 'items' / 'goldens')
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--jobs', type=int, default=4)
    a = ap.parse_args()
    install()
    fs = inputs_of()
    for d in (a.inputs, a.work):
        if d and (d.resolve() == ROOT or ROOT in d.resolve().parents): sys.exit('--inputs and --work must lie outside the repository')
    if a.inputs:
        if not INPUTS.exists() or INPUTS.read_text() != inputs_text(fs): sys.exit(f'{INPUTS.name} differs from the generated inputs')
        a.inputs.mkdir(parents=True, exist_ok=True)
        for n, b in fs.items(): (a.inputs / n).write_bytes(b)
        print(f'wrote {len(fs)} files under {a.inputs}'); return 0
    work = a.work.resolve()
    names = [n for n in ITEMS if not a.only or n in a.only.split(',')]
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in fs.items(): (inputs / n).write_bytes(b)
    bins = {b: CARRY.build(work, a.cc, b) for b in BUILDS}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        recs = {r['name']: r for r in ex.map(lambda n: record(n, bins, inputs, work), names)}
    fails = [f for r in recs.values() for f in r['fails']]
    for n, r in recs.items():
        print(f"{n}: {r['tics']} tics, {len(r['strict']['digests'])} captures, levels "
              f"{[(v['map'], max(v['tic'], 0), len(v['captures'])) for v in r['levels']]}, facts {G.item_facts(n, r['strict'])}")
    todo = [(v, reps, n) for v, (reps, items, _w) in VARIANTS.items() for n in items if n in recs]
    vbins = {v: B.variant(v, reps, work / 'build', a.cc) for v, reps, _n in todo}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        variants = sorted(ex.map(lambda t: M7G.variant_row(t[0], vbins[t[0]], t[2], recs, inputs, work), todo), key=lambda x: (x[0], x[1]))
    for v, (base, name, _w, _what) in DATA.items():
        if base in recs:
            x = M7G.variant_row(v, bins['strict'], name, {name: recs[base]}, inputs, work)
            variants = sorted(variants + [(x[0], base, *x[2:])], key=lambda x: (x[0], x[1]))
    for x in variants: print(f'variant {x[0]}: {x[1]} first differs at {x[2]} {x[3]} ({x[4]}), DSIM49 {x[6]}')
    files = files_of(recs)
    tests = selftests(bins, recs, inputs, work, files) if a.selftest else []
    for w, d, ok in tests:
        print(f'selftest {"pass" if ok else "FAIL"}: {w}: {d}')
        if not ok: fails.append(f'selftest: {w}')
    shutil.rmtree(work / 'runs', ignore_errors=True)
    if fails: print('\n'.join(['FAILURES:'] + fails)); return 1
    if a.only: print('--only: nothing written or compared'); return 0
    text, inp = index_text(recs, variants, tests), inputs_text(fs)
    if a.check:
        old = INDEX.read_text() if INDEX.exists() else ''
        if not a.selftest: old = ''.join(l for l in old.splitlines(keepends=True) if not l.startswith('S,'))
        have = {p.name: p.read_text() for p in DIR.glob('*')}
        bad = M7G.compare({INDEX.name: text, INPUTS.name: inp}, {INDEX.name: old, INPUTS.name: INPUTS.read_text() if INPUTS.exists() else ''})
        bad += M7G.compare(files, have)
        if bad: print(f'differs from the regenerated text: {", ".join(bad)}'); return 1
        print(f'{INDEX.name}, {INPUTS.name} and {len(files)} files match ({len(recs)} items, {len(variants)} variant rows, '
              f'{len(tests)} self-tests)')
    else:
        DIR.mkdir(exist_ok=True)
        for p in DIR.glob('*'): p.unlink()
        for n, t in files.items(): (DIR / n).write_text(t)
        INDEX.write_text(text); INPUTS.write_text(inp)
        print(f'wrote {INDEX.relative_to(ROOT)}, {INPUTS.relative_to(ROOT)} and {len(files)} files')
    return 0


if __name__ == '__main__':
    sys.exit(main())
