#!/usr/bin/env python3
"""The Episode 2 session against the genuine engine: full session, sound, E2 and frame rows and DSIM48 level digests of
every level of the Episode 2 session items, for the session's Rust comparisons row for row. Expected values come from
the genuine linuxdoom-1.10 runner and the independent DSIM48 encoder level_snapshot_wire32.py, never from Rust output.

The runner is the Episode 2 runner with wire 30's slot observer and m6a_state's dump of each later load, as
wire31_carry.build makes it (imported read-only; e2_build, m6b_build and m6a_state are not edited), in the strict,
overflow and address builds (address with ASAN_OPTIONS=detect_leaks=0: leak detection disabled, not LeakSanitizer
coverage). Every item runs in the three builds with --render none: dumps, later-load dumps, observer rows and streams
identical, a clean exit. RENDER items also run in the strict build at each screen size listed: dumps and the session,
sound and E2 streams equal to the plain run's (the M6b stream's B rows of a paused tic name the drawn frame).

Items: PINNED, e2_wad.py's items whose rows are written here; each run's dump set, tics, captures and end and its
session, sound, M6b, E2 and screen size 10 frame digests must equal its I row of the frozen e2_genuine.txt, else the
tool fails. NEW, m7a_session_wad.py's (inputs in tests/reference/m7a_session_inputs.txt): CHAIN2S and CHAIN2R
(CHAIN2's demo into a sky room, registered and retail), BOSSE8R (BOSSE2M8 in retail), PAUSE2 (a pause in E2M1 and in
the intermission, cleared by the next load), CLAMPM0, CLAMPM10 and CLAMPE0 (G_InitNew's clamp of the header's map and
episode bytes, g_game.c:1386-1412), REBORN2 (a death and reborn reload of E2M2 after E2M1's intermission) and FINALE2
(E2M7, the intermission, E2M8's victory and the finale). A TWINS item's session rows
(without #config lines) and sound rows must equal its twin's, whose files hold them; so do its frame rows when equal to
the twin's at that screen size (the file of the item is then not written).

DSIM48: every level of a run, as wire31_carry.levels projects two (module text there): level 0 from load.txt, a later
level from its later_T.txt and the tic dumps from T, with the previous level's K and RM rows dropped, a carried start
group (level_snapshot_m6a.carried_from of the C row of tic T - 1, bob and the psprite fields from the previous level's
last dump) or, when that C row's player is not live, a reborn one (level_snapshot_m6a.fresh, G_PlayerReborn's player,
g_game.c:815-831) and the sounds read with the offset T; the episode is the level's L row. No item has an active ceiling or
plat (the observer must write no slot row). Capture j of a level is its state after j level tics. BOSSE2M8's captures must
equal its C rows in the frozen wire32_state.txt.

Variants: strict builds with exact-once replacements of the original text (e2_goldens.v; no file changes), run as the
item is (rendered at screen size 10 if it is). E2: e2_goldens.VARIANTS rows of e2_genuine.txt for PINNED items, whose
first difference (e2_goldens.place) must be the V row's. RERUN: e2's and m6b's replacements on more items. NEW:
VARIANTS. Each must differ from the genuine run; a STOPS variant must end the run with its I_Error text, its place the
first session row the run does not write. A V row gives the first differing place (capture, or stream and line with that line's row kind and tic in the genuine stream) and the
first DSIM48 capture (level:capture) that differs, - when every projected capture is equal, or stop: for a STOPS
variant (the observer stream of a run that ends in I_Error is not written, so it is not projected); when that capture is
a later level's capture 0 (inside its load tic, unseen by the session), the variant's digest of that level's capture 1.

--selftest: an extra P_Random draw before session tic 20 of CHAIN2 (first differing capture 21, DSIM48 0:21, the G row
of tic 20); a flipped pixel in the frame of session tic 5 of E2START (frame row 5, dumps equal); one changed session
row in memory, which the --check comparison must name; level.episode 1 in one E2M9 capture of SECRET2, which must
change that capture's digest and no other.

Outputs (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/m7a_session.txt   DOOM-M7A-SESSION-v1: I, L, V and S rows (the #columns lines)
  tests/reference/m7a_session/ITEM.session    the session stream (DOOM-M6A-SESSION-v1) of the plain strict run
                              ITEM.sound      its sound stream's golden rows (m6a_goldens.golden_sound)
                              ITEM.e2         its E2 stream (DOOM-E2-RUNNER-v1)
                              ITEM.sbN.frames the frame stream's golden rows at size N (m6a_goldens.golden_frames)
                              ITEM.sb10.pause the M6b stream of the rendered run (PAUSE2: the paused tics' B rows)
                              ITEM.dsim48     C rows: level, capture, session tic, wire32_state.txt's state digest

    m7a_session_goldens.py [--check] [--selftest] [--only ITEM[,ITEM]] [--work DIR] [--cc CC] [--jobs N]
"""
import argparse, concurrent.futures, hashlib, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E30  # noqa: E402  (read-only: texture_heights)
import level_snapshot_wire32 as E    # noqa: E402
import m6a_goldens as G6             # noqa: E402  (read-only: golden_frames, golden_sound)
import m6a_state as ST               # noqa: E402  (read-only: UNRECORDED, drop_previous, p_row, Shifted, extra_lumps)
import m6b_goldens as M6BG           # noqa: E402  (read-only: VARIANTS)
import e2_build as B                 # noqa: E402  (read-only: variant)
import e2_goldens as G               # noqa: E402  (read-only: run, clean, place, body, item_facts, v, VARIANTS, GENUINE)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: game_mode)
import wire31_carry as CARRY         # noqa: E402  (read-only: build)
import wire32_goldens as W32G        # noqa: E402  (read-only: digest, STATE)
import m7a_session_wad as M7         # noqa: E402

INDEX, SCHEMA, DIR = ROOT / 'tests/reference/m7a_session.txt', 'DOOM-M7A-SESSION-v1', ROOT / 'tests/reference/m7a_session'
PINNED = ['E2START', 'E2STARTR', 'SWBLUE', 'SWBLUER', 'CHAIN2', 'SECRET2', 'BOSSE2M8']
NEW = list(M7.ITEMS)
RENDER = {**{n: [10] for n in PINNED + ['CHAIN2R', 'BOSSE8R', 'PAUSE2', 'REBORN2', 'FINALE2']}, 'CHAIN2S': [10, 11]}
TWINS = {'CHAIN2R': 'CHAIN2S', 'BOSSE8R': 'BOSSE2M8'}
BUILDS = ('strict', 'overflow', 'address')
RERUN = {'music': (G.VARIANTS['music'][0], ['CHAIN2', 'SECRET2'], G.VARIANTS['music'][2]),
         'sky2': (G.VARIANTS['sky2'][0], ['CHAIN2S'], G.VARIANTS['sky2'][2]),
         'plut': (G.VARIANTS['plut'][0], ['CHAIN2R'], G.VARIANTS['plut'][2]),
         'e1text': (G.VARIANTS['e1text'][0], ['BOSSE8R'], G.VARIANTS['e1text'][2]),
         'pause_keep': (M6BG.VARIANTS['pause_keep'][0], ['PAUSE2'], M6BG.VARIANTS['pause_keep'][2])}
VARIANTS = {
    'lnodes': G.v('wi_stuff.c', 202, '{ 235, 158 }', '{ 235, 150 }', ['SECRET2'], 'lnodes[1][8], E2M9\'s node, 8 rows higher'),
    'mondo': G.v('wi_stuff.c', 1610, 'if (wbs->epsd != 1 || j != 8)', 'if (1)', ['CHAIN2'],
                 'no MONDO HACK: WI_loadData looks up WIA10800 for entry 8 (no such lump)'),
    'e2flat': G.v('f_finale.c', 123, '"SFLR6_1"', '"FLOOR4_8"', ['BOSSE2M8'], 'the episode 2 finale on Episode 1\'s flat'),
    'victory2': G.v('f_finale.c', 724, '"VICTORY2"', '"HELP2"', ['BOSSE2M8'], 'the episode 2 art screen draws HELP2'),
    'victoryr': G.v('f_finale.c', 724, '"VICTORY2"', '"CREDIT"', ['BOSSE8R'], 'the episode 2 art screen draws CREDIT'),
    'parsrow': G.v('g_game.c', 1119, 'pars[gameepisode][gamemap]', 'pars[1][gamemap]', ['CHAIN2', 'SECRET2'],
                   'the par read from Episode 1\'s row'),
    'victory8': ({'g_game.c': [G.at('g_game.c', 1036, 'case 8:', 'case 7:'),
                               G.at('g_game.c', 1046, '(gamemap == 8)', '(gamemap == 7)')]},
                 ['BOSSE2M8'], 'g_game.c:1036, 1046: map 8 not the victory at either test, E2M8 goes to the intermission'),
    'mapclamp': G.v('g_game.c', 1407, 'if (map < 1)', 'if (0)', ['CLAMPM0'], 'no clamp of a map byte below 1'),
    'mapclamp9': G.v('g_game.c', 1410, '(map > 9)', '(map > 10)', ['CLAMPM10'], 'a map byte 10 kept'),
    'epclamp': G.v('g_game.c', 1386, 'if (episode < 1)', 'if (0)', ['CLAMPE0'], 'no clamp of an episode byte below 1'),
}
# The I_Error a STOPS variant ends in: the lump lookup of WI_loadData (wi_stuff.c:1614-1615) or P_SetupLevel
# (p_setup.c:644); S_Start's music for map 10 of episode 2, mus_e1m1 + 9 + 9 = D_E3M1 (s_sound.c:236, 675), and for
# episode 0, mus_e1m1 - 9 = -8 (s_sound.c:657-660), both before P_SetupLevel reads the map (p_setup.c:607).
STOPS = {'mondo': 'WIA10800 not found', 'mapclamp': 'E2M0 not found', 'mapclamp9': 'd_e3m1 not found',
         'epclamp': 'Bad music number -8'}
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def run(binary, name, inputs, work, tag='', sb=None, extra=()):
    """e2_goldens.run with the observer stream and the later-load dumps kept (dict keys w30, later)."""
    out, obs = work / 'runs' / f'{name}{tag}', work / 'runs' / f'{name}{tag}.w30'
    r = G.run(binary, name, inputs, out, sb=sb, extra=['--w30-out', str(obs), *extra], keep=True)
    r['w30'] = obs.read_text() if obs.exists() else ''
    r['later'] = {p.name: p.read_bytes() for p in sorted(r['dumps'].glob('later_*.txt'))}
    return r


def levels(r, name, inputs, perturb=None):
    """[dict(episode, map, tic, gametic, kind, captures [(leveltime, session tic, digest)], mapg)] of every level of
    the run (module text). `perturb` (level, capture, function of the projector) alters one projection in memory."""
    loads = S6.rows(r['session'], 'L')
    tics = r['names'][1:]
    order = [['load.txt']]
    for l in loads[1:]: order.append([f'later_{l["tic"]:05}.txt'])
    for n in tics:
        k = max(i for i, l in enumerate(loads) if i == 0 or int(n[4:9]) >= l['tic'])
        order[k].append(n)
    if any(f'later_{l["tic"]:05}.txt' not in r['later'] for l in loads[1:]): sys.exit(f'{name}: a later load has no dump')
    marks = [l for l in r['w30'].splitlines() if l.startswith('D,')]
    if any(l[:3] in ('AC,', 'AP,') for l in r['w30'].splitlines()) or len(marks) != sum(map(len, order)):
        sys.exit(f'{name}: the observer wrote slot rows or {len(marks)} dump marks')
    wads = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)]
    data = M7.lump(name)[0] if name in M7.ITEMS else WAD.lump(name)[0]
    lumps, textures = ST.extra_lumps(dict(wads=wads, lmp_path=inputs / f'{name}.lmp')), E30.texture_heights([str(w) for w in wads])
    stream, out, last = M5S.SoundStream(text=r['sound']), [], None
    for k, (l, names) in enumerate(zip(loads, order)):
        dumps = [L.Dump(str(r['dumps'] / n)) for n in names]
        if k == 0: start = ('new', dict(S6.fresh(0)))
        else:
            c = next(x for x in S6.rows(r['session'], 'C') if x['tic'] == l['tic'] - 1)
            if c['playerstate'] != 0:
                start = ('reborn', S6.fresh(l['prndindex_before']))   # G_PlayerReborn
                if any(ST.p_row(dumps[0])[col] != start[1][f] for f, col in ST.UNRECORDED.items()):
                    sys.exit(f'{name}: level {k}\'s load dump does not hold the reborn bob and psprites')
            else:
                p = S6.carried_from(c, l['prndindex_before'])
                p.update({f: ST.p_row(last)[col] for f, col in ST.UNRECORDED.items()})
                if any(ST.p_row(dumps[0])[col] != p[f] for f, col in ST.UNRECORDED.items()):
                    sys.exit(f'{name}: level {k}\'s load dump does not hold the carried bob and psprites')
                start = ('carried', p)
            first = min(s for s, _ in dumps[0].serials.values())
            dumps = [ST.drop_previous(d, first) for d in dumps]
        proj = E.Projector(L.MapData(str(wads[0]), f'E{l["episode"]}M{l["map"]}', lumps), data[1], l['map'],
                           ST.Shifted(stream, max(l['tic'], 0)), start, data[5], data[6], textures, {}, W30G.game_mode(r),
                           episode=l['episode'])
        caps, mapg = [], None
        for j, d in enumerate(dumps):
            kept = proj.episode
            if perturb and perturb[:2] == (k, j): perturb[2](proj)
            try: fields, _ = proj.step(d, dumps[j + 1] if j + 1 < len(dumps) else None)
            finally: proj.episode = kept
            mapg = mapg or sha(S6.framed([x for x in fields if x[0].startswith('map.')]))
            caps.append((d.tic, d.h['tic'], W32G.digest(fields)))
        last = dumps[-1]
        out.append(dict(episode=l['episode'], map=l['map'], tic=l['tic'], gametic=S6.start_gametic(r['session'], k),
                        kind=start[0], captures=caps, mapg=mapg))
    return out


def first_capture(a, b):
    """(level, capture) of the first DSIM48 digest that differs between two projections, or None."""
    for k in range(max(len(a), len(b))):
        x, y = (v[k]['captures'] if k < len(v) else [] for v in (a, b))
        j = G.first_diff([c[2] for c in x], [c[2] for c in y])
        if j is not None: return k, j, y[j][2] if j < len(y) else '-'
    return None


def pinned():
    """{item: the columns of its I row} of the frozen e2_genuine.txt."""
    return {f[1]: f for f in (l.split(',') for l in G.GENUINE.read_text().splitlines()) if f[0] == 'I'}


def wire32_captures(name):
    return [f[3] for f in (l.split(',') for l in W32G.STATE.read_text().splitlines()) if f[0] == 'C' and f[1] == name]


def record(name, bins, inputs, work):
    runs = {b: run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s, fails = runs['strict'], []
    for b, r in runs.items():
        if not G.clean(r) or any(r[k] != s[k] for k in ('digests', 'later', 'w30', *G.STREAMS)):
            fails.append(f'{name}: the {b} run is not clean or differs from the strict run: {r["stderr"][-300:]}')
    rec = dict(name=name, tics=(M7.lump(name) if name in M7.ITEMS else WAD.lump(name))[1], strict=s, rendered={}, fails=fails)
    for sb in RENDER.get(name, []):
        r = run(bins['strict'], name, inputs, work, f'_sb{sb}', sb=sb)
        if not G.clean(r) or r['digests'] != s['digests'] or any(G.body(r[k]) != G.body(s[k]) for k in ('session', 'sound', 'e2')):
            fails.append(f'{name}: the screen size {sb} run is not clean or differs from the plain run')
        rec['rendered'][sb] = r
    rec['end'] = 'complete' if len(s['digests']) == rec['tics'] + 1 else f'level_tics:{len(s["digests"]) - 1}'
    fr = {sb: sha(G6.golden_frames(r['frames'])) for sb, r in rec['rendered'].items()}
    rec['digests'] = [sha(''.join(s['digests'])), sha(s['session']), sha(G6.golden_sound(s['sound'])), sha(s['m6b']), sha(s['e2']),
                      fr.get(10, '-'), fr.get(11, '-')]
    if name in PINNED:
        p = pinned()[name]
        if [p[6], p[7], p[8], *p[9:15]] != [str(rec['tics']), str(len(s['digests'])), rec['end'], *rec['digests'][:6]]:
            fails.append(f'{name}: the run does not reproduce its I row of e2_genuine.txt')
    try: rec['levels'] = levels(s, name, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM48 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    if name == 'BOSSE2M8' and [c[2] for c in rec['levels'][0]['captures']] != wire32_captures(name):
        fails.append('BOSSE2M8: the DSIM48 captures differ from wire32_state.txt\'s C rows')
    rec['facts'] = G.item_facts(name, s)
    return rec


def row_at(text, k):
    """The row kind and tic of line k (1-based) of a stream's body, as KIND:TIC."""
    lines = G.body(text).splitlines()
    return ':'.join(lines[k - 1].split(',')[:2]) if 0 < k <= len(lines) else '-'


def variant_row(v, binary, name, recs, inputs, work):
    rec = recs[name]
    base = rec['rendered'].get(10) or rec['strict']
    r = run(binary, name, inputs, work, f'_{v}', sb=10 if 10 in rec['rendered'] else None)
    if v in STOPS:
        if not r['code'] or STOPS[v] not in r['stdout'] + r['stderr']: sys.exit(f'variant {v}: {name} did not stop with {STOPS[v]!r}')
    elif r['code']: sys.exit(f'variant {v}: {name} exit {r["code"]}: {r["stderr"][-300:]}')
    rows = lambda t: [(i, l) for i, l in enumerate(G.body(t).splitlines()) if not l.startswith('#')]
    a, b = rows(base['session']), rows(r['session'])
    k = G.first_diff([l for _i, l in a], [l for _i, l in b]) if v in STOPS else None   # the first row a stop leaves out
    p = ('session', a[k][0] + 1, sha(b[k][1]) if k < len(b) else '-') if k is not None else G.place(base, r)
    if p is None: sys.exit(f'variant {v}: {name} equals the genuine run')
    seen = '-'                                       # a later level's capture 0 is inside its load tic: capture 1's digest
    if v in STOPS: lv = ('stop', '', '-')            # the run ends inside I_Error, the observer stream unwritten
    elif r['digests'] == rec['strict']['digests']: lv = None
    else:
        try:
            alt = levels(r, name, inputs); lv = first_capture(rec['levels'], alt)
            if lv and lv[0] > 0 and lv[1] == 0 and len(alt[lv[0]]['captures']) > 1: seen = alt[lv[0]]['captures'][1][2]
        except L.ProjectionError as e: lv = ('refused', e.kind, '-')
    row = row_at(base[p[0]], p[1]) if p[0] != 'capture' else '-'
    return (v, name, p[0], p[1], row, p[2], '-' if lv is None else f'{lv[0]}:{lv[1]}'.rstrip(':'), '-' if lv is None else lv[2],
            seen)


def selftests(bins, recs, inputs, work, files):
    out = []
    if 'CHAIN2' in recs:
        rec = recs['CHAIN2']
        r = run(bins['strict'], 'CHAIN2', inputs, work, '_selfdraw', extra=['--selftest-extra-draw', '20'])
        k, lv = G.first_diff(rec['strict']['digests'], r['digests']), first_capture(rec['levels'], levels(r, 'CHAIN2', inputs))
        line = G.first_diff(G.body(rec['strict']['session']).splitlines(), G.body(r['session']).splitlines())
        at = row_at(rec['strict']['session'], line + 1)
        out.append(('an extra P_Random draw before session tic 20 of CHAIN2', f'capture {k}; DSIM48 {lv[0]}:{lv[1]}; session row {at}',
                    k == 21 and lv[:2] == (0, 21) and at == 'G:20'))
    if 'E2START' in recs:
        rec = recs['E2START']
        r = run(bins['strict'], 'E2START', inputs, work, '_selfpx', sb=10, extra=['--selftest-pixel', '5', '100', '50'])
        fr = lambda x: [l for l in G6.golden_frames(x['frames']).splitlines() if l.startswith('F,')]
        k = G.first_diff(fr(rec['rendered'][10]), fr(r))
        out.append(('one pixel of the frame of session tic 5 of E2START flipped', f'first differing frame row {k}',
                    k == 5 and r['digests'] == rec['strict']['digests']))
    if 'SECRET2' in recs:
        rec, n = recs['SECRET2'], 'SECRET2.session'
        lines = files[n].splitlines(keepends=True)
        k = next(i for i, l in enumerate(lines) if l.startswith('G,200,'))
        bad = compare({**files, n: ''.join(lines[:k] + [lines[k].replace(',', ',9', 1)] + lines[k + 1:])}, files)
        out.append(('one session row of SECRET2 changed in memory', f'the comparison names {" ".join(bad)}', bad == [f'{n}:{k + 1}']))
        k = next(i for i, v in enumerate(rec['levels']) if v['map'] == 9)
        def ep(proj): proj.episode = 1
        alt = levels(rec['strict'], 'SECRET2', inputs, (k, 10, ep))
        changed = [(i, j) for i, (a, b) in enumerate(zip(rec['levels'], alt)) for j, (x, y) in enumerate(zip(a['captures'], b['captures']))
                   if x != y]
        same = [len(v['captures']) for v in alt] == [len(v['captures']) for v in rec['levels']]
        out.append(('level.episode 1 in capture 10 of SECRET2\'s E2M9', 'digests changed at ' + ' '.join(f'{i}:{j}' for i, j in changed),
                    changed == [(k, 10)] and same))
    return out


def files_of(recs):
    """{file name under tests/reference/m7a_session: text} (module text)."""
    out = {}
    for n, rec in recs.items():
        s = rec['strict']
        if n not in TWINS: out.update({f'{n}.session': s['session'], f'{n}.sound': G6.golden_sound(s['sound'])})
        out[f'{n}.e2'] = s['e2']
        for sb, r in rec['rendered'].items():
            frames = G6.golden_frames(r['frames'])
            twin = recs.get(TWINS.get(n), {}).get('rendered', {}).get(sb)
            if twin is None or strip(G6.golden_frames(twin['frames'])) != strip(frames): out[f'{n}.sb{sb}.frames'] = frames
        if n == 'PAUSE2': out[f'{n}.sb10.pause'] = rec['rendered'][10]['m6b']
        out[f'{n}.dsim48'] = '#columns,C,level,capture,session_tic,state_sha256\n' + ''.join(
            f'C,{k},{j},{c[1]},{c[2]}\n' for k, v in enumerate(rec['levels']) for j, c in enumerate(v['captures']))
    return out


def strip(t):
    return ''.join(l for l in t.splitlines(keepends=True) if not l.startswith('#config'))


def twin_fails(recs):
    return [f'{n}: its session or sound rows differ from {t}\'s' for n, t in TWINS.items() if n in recs and t in recs
            and (strip(recs[n]['strict']['session']) != strip(recs[t]['strict']['session'])
                 or G6.golden_sound(recs[n]['strict']['sound']).split('\n', 1)[1] != G6.golden_sound(recs[t]['strict']['sound']).split('\n', 1)[1])]


def compare(files, have):
    """Each differing file as NAME:LINE (the first differing line, 1-based)."""
    out = []
    for n in sorted(set(files) | set(have)):
        a, b = files.get(n, '').splitlines(), have.get(n, '').splitlines()
        k = G.first_diff(a, b)
        if k is not None: out.append(f'{n}:{k + 1}')
    return out


def index_text(recs, variants, tests):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/m7a_session_goldens.py: the genuine Episode 2 runner (strict build; overflow and address '
            'identical) and the independent DSIM48 encoder; never from Rust output',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j of a level is its state after j level tics',
            '#digests,as e2_genuine.txt\'s I rows (dumps: SHA-256 over the dump digests in order); frames: of the golden rows',
            '#columns,I,item,mode,skill,episode_byte,map_byte,tics,captures,end,dumps_sha256,session_sha256,sound_sha256,'
            'm6b_sha256,e2_sha256,frames10_sha256,frames11_sha256,rows_as,e2_pinned',
            '#columns,L,item,level,episode,map,load_tic,start_gametic,kind,captures,map_sha256,sequence_sha256',
            '#columns,V,variant,item,stream,place,genuine_row,variant_sha256,dsim48_place,dsim48_variant_sha256,dsim48_seen_sha256',
            '#columns,S,selftest,detail,pass']
    rows = []
    for n, rec in recs.items():
        it, data = WAD.ITEMS[n], (M7.lump(n) if n in M7.ITEMS else WAD.lump(n))[0]
        rows.append(f"I,{n},{it['mode']},{data[1]},{data[2]},{data[3]},{rec['tics']},{len(rec['strict']['digests'])},{rec['end']},"
                    f"{','.join(rec['digests'])},{TWINS.get(n, n)},{'e2' if n in PINNED else '-'}")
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
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'm7a' / 'session' / 'goldens')
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--jobs', type=int, default=4)
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    names = [n for n in PINNED + NEW if not a.only or n in a.only.split(',')]
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **M7.files()}.items(): (inputs / n).write_bytes(b)
    M7.install()
    bins = {b: CARRY.build(work, a.cc, b) for b in BUILDS}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        recs = {r['name']: r for r in ex.map(lambda n: record(n, bins, inputs, work), names)}
    fails = [f for r in recs.values() for f in r['fails']] + twin_fails(recs)
    for n, r in recs.items():
        print(f"{n}: {r['tics']} tics, {len(r['strict']['digests'])} captures, levels "
              f"{[(v['map'], max(v['tic'], 0), len(v['captures'])) for v in r['levels']]}, facts {r['facts']}")
    todo = [(v, reps, n) for v, (reps, items, _w) in {**RERUN, **VARIANTS}.items() for n in items if n in recs]
    todo += [(f[1], G.VARIANTS[f[1]][0], f[2]) for f in (l.split(',') for l in G.GENUINE.read_text().splitlines())
             if f[0] == 'V' and f[2] in recs and f[2] in PINNED]
    vbins = {v: B.variant(v, reps, work / 'build', a.cc) for v, reps in dict((v, reps) for v, reps, _n in todo).items()}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        variants = sorted(ex.map(lambda t: variant_row(t[0], vbins[t[0]], t[2], recs, inputs, work), todo),
                          key=lambda x: (x[0], x[1]))
    e2v = {(f[1], f[2]): f[3:6] for f in (l.split(',') for l in G.GENUINE.read_text().splitlines()) if f[0] == 'V'}
    for x in variants:
        print(f'variant {x[0]}: {x[1]} first differs at {x[2]} {x[3]} ({x[4]}), DSIM48 {x[6]}')
        if (x[0], x[1]) in e2v and e2v[(x[0], x[1])] != [x[2], str(x[3]), x[5]]: fails.append(f'variant {x[0]}: {x[1]} not at e2\'s place')
    files = files_of(recs)
    tests = selftests(bins, recs, inputs, work, files) if a.selftest else []
    for w, d, ok in tests:
        print(f'selftest {"pass" if ok else "FAIL"}: {w}: {d}')
        if not ok: fails.append(f'selftest: {w}')
    shutil.rmtree(work / 'runs', ignore_errors=True)
    if fails: print('\n'.join(['FAILURES:'] + fails)); return 1
    if a.only: print('--only: nothing written or compared'); return 0
    text = index_text(recs, variants, tests)
    size = len(text) + sum(len(t) for t in files.values())
    if a.check:
        old = INDEX.read_text() if INDEX.exists() else ''
        if not a.selftest: old = ''.join(l for l in old.splitlines(keepends=True) if not l.startswith('S,'))
        bad = compare({INDEX.name: text}, {INDEX.name: old}) + compare(files, {p.name: p.read_text() for p in DIR.glob('*')})
        if bad: print(f'differs from the regenerated text: {", ".join(bad)}'); return 1
        print(f'{INDEX.name} and {len(files)} files match ({len(recs)} items, {len(variants)} variant rows, {len(tests)} self-tests, '
              f'{size} bytes)')
    else:
        DIR.mkdir(exist_ok=True)
        for p in DIR.glob('*'): p.unlink()
        for n, t in files.items(): (DIR / n).write_text(t)
        INDEX.write_text(text)
        print(f'wrote {INDEX.relative_to(ROOT)} and {len(files)} files ({size} bytes)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
