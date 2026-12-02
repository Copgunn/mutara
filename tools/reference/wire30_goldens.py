#!/usr/bin/env python3
"""Wire 30 against the genuine engine: DSIM46 state digests of the Episode 2 line and sector special items. Expected
values come from the genuine linuxdoom-1.10 runner and the independent DSIM46 encoder level_snapshot_wire30.py, never
from Rust output.

The runner is the Episode 2 runner (tools/reference/e2_build.py, read-only) with one declared observer added: the
generated e2 driver text plus the exact-once patches of PATCHES, which write a side stream (--w30-out FILE,
DOOM-WIRE30-SLOTS-v1) with one row per non-null `activeceilings[i]` (p_ceilng.c:45) and `activeplats[i]`
(p_plats.c:45) slot at every dump, naming the thinker-list index of the pointer. The observer reads and writes no game
state, and the dump files are written exactly as before: each run's dump set digest must equal the D column of the
item's I row in the frozen tests/reference/e2_genuine.txt (strict build, the claim), with its tics and captures.
Inputs are tools/reference/e2_wad.py's generated files (read-only), written under --work.

Items: the 19 "line and sector specials" items of e2_wad.ITEMS (docs/M7A_REFERENCE_INVESTIGATION.md section 8.1)
and its SWBLUE and SWBLUER (an S1 103 switch textured SW1BLUE in registered and retail, section 5.8; ruling R3), then
the NEW items of tools/reference/wire30_wad.py (pull request 2, step 6: the 37 search bound, the 30 with no
two-sided line, ruling D2; step R3: Episode 2 switch textures in both modes; step 7 and ruling D3: the -1 line, the
gun line, crush blood; step 8, ruling K8: the three load rules; step 9: Episode 2 switch textures on SR 63 and S1 11
lines; review finding 1: a blocked S1 14 plat; review question Q1: a DR use on a rising crusher), registered in e2_wad's tables in memory (wire30_wad.install). Each run's captures (load
dump and every session tic) are projected by the DSIM46 encoder. A NEW item has no e2_genuine.txt row: it runs in the
strict, overflow and address builds (each with the observer), whose dumps and streams must be identical, except an
item of wire30_wad.STOPS, where both sanitizer builds must stop at a runtime error in that file with dumps equal to the
strict run's first ones (a U row), and an item of wire30_wad.ERRORS, which ends in I_Error in all three builds with
identical dumps and streams (a U row per build). Its own variants are NEW_VARIANTS.

Tic convention (owner): a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/wire30_state.txt   DOOM-WIRE30-STATE-v1: per item an I row (game mode, map, skill, session tics, the run's
                                     captures and dump set digest as in e2_genuine.txt, the projected captures, the
                                     WAD list, the map digest, the sequence digest), a C row per projected capture
                                     (the state digest of tests/reference/wire29_state.txt over DSIM46), and V rows:
                                     where each e2_goldens.VARIANTS variant of an item here first differs over DSIM46
                                     (then NEW_VARIANTS, place `w30`); U rows: a sanitizer build's stop; T rows: the
                                     session tic at which a port must refuse an item of PINS, from the genuine dumps.

--selftest perturbs one dump field of a capture in memory (a sector's light level, read by the encoder) and requires
that capture's digest, and only it, to change: the harness can fail.

    wire30_goldens.py [--check] [--selftest] [--only ITEM[,ITEM]] [--work DIR] [--cc CC]
"""
import argparse, hashlib, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E    # noqa: E402
import level_compare as K            # noqa: E402
import m6a_state as ST               # noqa: E402  (read-only: Shifted, extra_lumps)
import e2_build as B                 # noqa: E402  (read-only)
import e2_goldens as G               # noqa: E402  (read-only: run, clean, VARIANTS)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire27_goldens as W27         # noqa: E402  (read-only: UB)
import wire30_wad as W30             # noqa: E402

STATE, SCHEMA = ROOT / 'tests/reference/wire30_state.txt', 'DOOM-WIRE30-STATE-v1'
ITEMS = ['MINUS1', 'CLOSE3', 'CLOSE75', 'SW29', 'PLAT10', 'PLAT14', 'PERP87', 'LOWER19', 'RAISE30', 'LAC37', 'RAISE58',
         'CRUSH73', 'CRUSH77', 'STOP74', 'CRUSH56', 'LIGHT13', 'GUN24', 'SECT45', 'DRCRUSH', 'SWBLUE', 'SWBLUER']
NEW = list(W30.ITEMS)
# Variants of the NEW items (e2_goldens.v's exact-once replacements in the genuine text; e2_goldens is not edited).
NEW_VARIANTS = {
    'lacbound': G.v('p_floor.c', 411, 'sec->linecount', 'sectors[secnum].linecount', ['LACEARLY', 'LACFAR'],
                    'lowerAndChange\'s search bounded by the tagged sector\'s own line count'),
    'maxint30': G.v('p_floor.c', 374, 'MAXINT', '64*FRACUNIT', ['RAISE30Z'], 'raiseToTexture\'s minsize starts at 64 units'),
    'side1': G.v('p_floor.c', 390, 'getSide(secnum,i,1)', 'getSide(secnum,i,0)', ['D2EQ'], 'raiseToTexture reads side 0 twice'),
    'swbot': G.v('p_switch.c', 253, 'sides[line->sidenum[0]].bottomtexture = switchlist[i^1];', ';', ['D2NEP'],
                 'P_ChangeSwitchTexture leaves a bottom switch texture unchanged'),
    # e2_goldens' swmode (p_switch.c:115 tests retail): registered gets the shareware list, retail Episode 2's
    'swmode': (G.VARIANTS['swmode'][0], ['SWE2', 'SWE2R', 'D2BLUE', 'D2BLUER'], G.VARIANTS['swmode'][2]),
    # step 7: a -1 line kept out of spechit; e2_goldens' gun24 on the two-line blast
    'spechit1': G.v('p_map.c', 240, 'if (ld->special)', 'if (ld->special > 0)', ['MINUS1M'],
                    'PIT_CheckLine adds only a positive special to spechit'),
    'gun24': (G.VARIANTS['gun24'][0], ['GUN24B'], G.VARIANTS['gun24'][2]),
    # ruling D3: the crush blood item
    'bloodx': G.v('p_spec.c', 508, '\t  case MT_ROCKET:', '\t  case MT_BLOOD:\n\t  case MT_ROCKET:', ['CRUSHB'],
                  'P_CrossSpecialLine returns for MT_BLOOD as for a missile'),
    'ownsec': ({'p_map.c': [G.at('p_map.c', 1257, 'boolean PIT_ChangeSector', 'static sector_t* w30sec;\nboolean PIT_ChangeSector'),
                            G.at('p_map.c', 1261, 'if (P_ThingHeightClip (thing))',
                                 'if (thing->subsector->sector != w30sec || P_ThingHeightClip (thing))'),
                            G.at('p_map.c', 1329, 'crushchange = crunch;', 'crushchange = crunch; w30sec = sector;')]},
               ['CRUSHB'], 'p_map.c:1257-1334: P_ChangeSector clips only the things whose centre is in the sector'),
    'undo77': G.v('p_floor.c', 144, 'P_ChangeSector(sector,crush);', 'P_ChangeSector(sector,false);', ['CRUSHB'],
                  'a lowering ceiling\'s last step undone without crushing'),
    # step 8, ruling K8: flag bit 9 read as ML_BLOCKING; P_StartButton's slot search from 1; an unfit landing skipped
    'flag9': G.v('p_map.c', 216, 'ld->flags & ML_BLOCKING', 'ld->flags & (ML_BLOCKING|512)', ['FLAGS'],
                 'PIT_CheckLine treats linedef flag bit 9 as ML_BLOCKING'),
    'slot1': G.v('p_switch.c', 176, 'for (i = 0;', 'for (i = 1;', ['BUTTONS'], 'P_StartButton\'s free-slot search starts at 1'),
    'landfit': G.v('p_telept.c', 96, 'if (sector-sectors != i )',
                   'if (sector-sectors != i || sector->ceilingheight - sector->floorheight < m->height)', ['LANDC', 'LANDM'],
                   'EV_Teleport skips a landing that does not fit its sector'),
    # step 9: e2_goldens' swmode on the SR 63 items
    'swmode63': (G.VARIANTS['swmode'][0], ['SW63', 'SW63R'], G.VARIANTS['swmode'][2]),
    # review finding 1: a blocked raiseAndChange plat stays up (never turns down toward its unwritten low)
    'plat14up': G.v('p_plats.c', 73, 'if (res == crushed && (!plat->crush))',
                    'if (res == crushed && (!plat->crush) && plat->type != raiseAndChange)', ['P14B', 'P14S', 'P14R'],
                    'T_PlatRaise keeps a blocked raiseAndChange plat going up'),
    # review question Q1: the up path given the speed's magnitude (a DR use's -1 would then raise the ceiling)
    'upabs': G.v('p_ceilng.c', 64, 'ceiling->speed,', '(ceiling->speed < 0 ? -ceiling->speed : ceiling->speed),',
                 ['DRCRUSHU'], 'T_MoveCeiling\'s up path moves at the absolute value of the speed'),
}
# The genuine session tic at which a NEW item's port must refuse (T rows, review finding 3): (fact, argument), read from
# the strict run's dumps (dump tic t is the state after session tic t).
PINS = {'LACEARLY': ('mover_gone', 2), 'D2NEP': ('cleared', 30), 'D2NEU': ('cleared', 30), 'D2BLUE': ('cleared', 30),
        'P14B': ('plat_lowered', 3), 'P14R': ('plat_lowered', 3)}
BUILDS = ('strict', 'overflow', 'address')
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()

OBSERVER_C = r'''/* Wire 30 observer (tools/reference/wire30_goldens.py): the occupied activeceilings and activeplats slots. */
static FILE* w30_out;
static int w30_option (int argc, char** argv, int* i)
{
    if (*i + 1 >= argc || strcmp (argv[*i], "--w30-out")) return 0;
    if (!(w30_out = fopen (argv[++*i], "w"))) { perror (argv[*i]); exit (4); }
    fputs ("#schema,DOOM-WIRE30-SLOTS-v1\n#columns,AC,tic,slot,idx\n#columns,AP,tic,slot,idx\n", w30_out);
    return 1;
}
static void w30_slots (int tic)
{
    int i;
    if (!w30_out) return;
    for (i = 0; i < MAXCEILINGS; i++) if (activeceilings[i]) fprintf (w30_out, "AC,%d,%d,%d\n", tic, i, tidx (activeceilings[i]));
    for (i = 0; i < MAXPLATS; i++) if (activeplats[i]) fprintf (w30_out, "AP,%d,%d,%d\n", tic, i, tidx (activeplats[i]));
    fprintf (w30_out, "D,%d\n", tic);
}
'''
# Exact-once patches of the generated e2 driver text: (old, new). The dump is written as before; w30_slots runs after
# walk_thinkers (the thinker indices of that dump) and before the B rows.
PATCHES = [
    ('static void dump (const char* dir, const char* name, int tic)\n{\n',
     OBSERVER_C + 'static void dump (const char* dir, const char* name, int tic)\n{\n'),
    ('    for (i = 0; i < MAXBUTTONS; i++) {\n        button_t* b = &buttonlist[i];\n',
     '    w30_slots (tic);\n    for (i = 0; i < MAXBUTTONS; i++) {\n        button_t* b = &buttonlist[i];\n'),
    ('        else if (e2_option (argc, argv, &i)) ;    /* Episode 2: --e2-out */\n',
     '        else if (e2_option (argc, argv, &i)) ;    /* Episode 2: --e2-out */\n'
     '        else if (w30_option (argc, argv, &i)) ;   /* Wire 30: --w30-out */\n'),
    ('    e2_finish ();\n', '    e2_finish ();\n    if (w30_out) fclose (w30_out);\n'),
]
E2_DRIVER = B.driver_text


def driver_text():
    s = E2_DRIVER()
    for old, new in PATCHES:
        if s.count(old) != 1: sys.exit(f'driver patch does not apply exactly once ({s.count(old)}): {old[:70]!r}')
        s = s.replace(old, new)
    return s


def build(work, cc, name='strict'):
    """The Episode 2 runner (strict, overflow or address) with the observer: e2_build.build with this module's
    driver text (the e2 module is not edited; its driver_text is replaced in memory for the call)."""
    B.driver_text = driver_text
    try: return B.build(name, work / 'build', cc)
    finally: B.driver_text = E2_DRIVER


def pinned():
    """The I rows of tests/reference/e2_genuine.txt by item."""
    out = {}
    for line in G.GENUINE.read_text().splitlines():
        f = line.split(',')
        if f[0] == 'I':
            out[f[1]] = dict(mode=f[2], skill=int(f[3]), episode=int(f[4]), map=int(f[5]), tics=int(f[6]),
                             captures=int(f[7]), end=f[8], dumps=f[9])
    return out


def slots(text):
    """{dump tic: {'AC': {slot: index}, 'AP': {slot: index}}} of the observer stream; every dump ends with a D row."""
    out, cur = {}, {'AC': {}, 'AP': {}}
    for line in text.splitlines():
        f = line.split(',')
        if f[0] in ('AC', 'AP'): cur[f[0]][int(f[2])] = int(f[3])
        elif f[0] == 'D':
            if int(f[1]) in out: sys.exit(f'the observer wrote dump tic {f[1]} twice')
            out[int(f[1])], cur = cur, {'AC': {}, 'AP': {}}
    return out


def run(binary, name, inputs, work, tag=''):
    r = G.run(binary, name, inputs, work / 'runs' / f'{name}{tag}', extra=['--w30-out', str(work / 'runs' / f'{name}{tag}.w30')],
              keep=True)
    r['slots'] = slots((work / 'runs' / f'{name}{tag}.w30').read_text())
    return r


def game_mode(r):
    """The run's game mode, from the #config line of its session stream (tools/reference/m6a_session.c)."""
    modes = {l.split(',')[2] for l in r['session'].splitlines() if l.startswith('#config,game_mode,')}
    if len(modes) != 1: sys.exit(f'the session stream names {len(modes)} game modes')
    return modes.pop()


def digest(fields):
    """tests/reference/wire29_state.txt's state digest of one capture, over DSIM46."""
    body, _ = K.stripped(E.VERSION, fields)
    return sha(body + S6.framed([(p, v) for p, v in fields if p.startswith('events.sounds.')]))


def project(name, r, inputs, perturb=None):
    """[capture digests], the map digest. `perturb` (capture, function of the dump) alters one dump in memory."""
    it = dict(name=name, wads=[w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)],
              lmp_path=inputs / f'{name}.lmp')
    it['wads'] = [ROOT / w if isinstance(w, str) else w for w in it['wads']]
    loads = S6.rows(r['session'], 'L')
    if len(loads) != 1: sys.exit(f'{name}: {len(loads)} level loads; the items play one level')
    # a new game (S6.start_from_rows without the player's handle, which it reads from an E1M<map> slot)
    if loads[0]['prndindex_before'] != 0: raise L.ProjectionError('Unadmitted', 0, 'a new game not at index 0')
    kind, p = 'new', S6.fresh(0)
    data = WAD.lump(name)[0]
    mapdata = L.MapData(str(it['wads'][0]), f"E{data[2]}M{data[3]}", ST.extra_lumps(it))
    sounds = ST.Shifted(M5S.SoundStream(text=r['sound']), max(loads[0]['tic'], 0))
    textures = E.texture_heights([str(w) for w in it['wads']])
    proj = E.Projector(mapdata, data[1], data[3], sounds, (kind, dict(p)), data[5], data[6], textures, r['slots'],
                       game_mode(r))
    names = r['names']
    caps, mapg = [], None
    following = L.Dump(str(r['dumps'] / names[0]))
    for j in range(len(names)):
        d, following = following, L.Dump(str(r['dumps'] / names[j + 1])) if j + 1 < len(names) else None
        if perturb and perturb[0] == j: perturb[1](d)
        fields, _ = proj.step(d, following)
        mapg = mapg or sha(S6.framed([x for x in fields if x[0].startswith('map.')]))
        caps.append(digest(fields))
    return caps, mapg


def item_record(name, binary, inputs, work, pin, selftest=False):
    data, tics = WAD.lump(name)
    r = run(binary, name, inputs, work)
    got = dict(skill=data[1], episode=data[2], map=data[3], tics=tics, captures=len(r['digests']),
               dumps=sha(''.join(r['digests'])))
    want = {k: pin[k] for k in got}
    if not G.clean(r) or got != want: sys.exit(f'{name}: the run is not the pinned genuine run: {got} against {want}')
    try: caps, mapg = project(name, r, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM46 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    test = None
    if selftest:
        j = len(caps) // 2
        def bump(d): d.sectors[0]['lightlevel'] += 1
        alt, _ = project(name, r, inputs, (j, bump))
        test = (name, j, [k for k, (a, b) in enumerate(zip(caps, alt)) if a != b])
    if game_mode(r) != pin['mode']: sys.exit(f'{name}: the run\'s game mode is not e2_genuine.txt\'s')
    facts = switch_facts(r) if name in ('SWBLUE', 'SWBLUER') else None
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=game_mode(r), map=data[3], skill=data[1], tics=tics, run_captures=got['captures'],
                dumps=got['dumps'], captures=caps, mapg=mapg, wads=';'.join(WAD.wads(name)), facts=facts), test


def switch_facts(r):
    """What a switch did in a run (printed, not pinned): every change of a line's special or front texture triple, the
    switch sounds started, and every button slot's timer where it changes."""
    dumps = [L.Dump(str(r['dumps'] / n)) for n in r['names']]
    lines, prev, buttons = [], {}, []
    for d in dumps:
        for i, l in d.lines.items():
            now = (l['special'], l['s0top'], l['s0mid'], l['s0bottom'])
            if i in prev and prev[i] != now: lines.append([d.h['tic'], i, *now])
            prev[i] = now
        on = [(b['idx'], b['line'], b['btimer']) for b in d.buttons if b['btimer']]
        if not buttons or buttons[-1][1] != [x[:2] for x in on]: buttons.append([d.h['tic'], [x[:2] for x in on]])
    sfx = [(int(x[0]), G.SFX.get(int(x[2]), x[2])) for x in G.rows(r['sound'], 'S') if x[5] == 'started']
    return dict(line_changes=lines, switch_sounds=[x for x in sfx if x[1] in ('swtchn', 'swtchx')], buttons=buttons)


def thing_facts(dumps):
    """What the things and lines of a run did (printed, not pinned): each mobj's health and movedir where they change
    (by type and spawn position), the player's health and playerstate, every line special change, every sector mover
    created (kind, sector, dump tic), and each blood with momentum (dump tic, position, momentum)."""
    F, out = 65536, dict(things={}, player=[], lines=[], movers=[], blood=[])
    prev_lines, seen = {}, set()
    for d in dumps:
        t = d.h['tic']
        for i, l in d.lines.items():
            if i in prev_lines and prev_lines[i] != l['special']: out['lines'].append([t, i, prev_lines[i], l['special']])
            prev_lines[i] = l['special']
        for k, m in d.thinkers:
            if k in ('PL', 'FL', 'CE', 'DR') and (k, m['sector']) not in seen:
                seen.add((k, m['sector'])); out['movers'].append([t, k, m['sector']])
            if k != 'M': continue
            if m['type'] == 38:
                if m['momx'] or m['momy']: out['blood'].append([t, m['x'] / F, m['y'] / F, m['momx'] / F, m['momy'] / F])
            elif m['player'] < 0:
                key = (m['type'], m['sp_x'], m['sp_y'])
                v = (m['health'], m['movedir'])
                h = out['things'].setdefault(str(key), [])
                if not h or h[-1][1:] != list(v): h.append([t, *v])
        p = d.players[0]
        if not out['player'] or out['player'][-1][1:] != [p['health'], p['playerstate']]:
            out['player'].append([t, p['health'], p['playerstate']])
    return out


def pin(dumps, fact, arg):
    """The first dump tic at which `fact` holds: mover_gone, sector arg has no live FL thinker after having one (37's
    pastdest read of newspecial, p_floor.c:241-248); cleared, a line of special arg reads 0 (a W1 30 clears its line in
    the call that runs D2's check, p_spec.c:627-632); plat_lowered, sector arg's floor is below the previous dump's under
    a plat (T_PlatRaise's down step toward low, p_plats.c:108-109)."""
    seen, prev = False, None
    for d in dumps:
        t, live = d.h['tic'], [m for k, m in d.thinkers if k in ('FL', 'PL') and m['sector'] == arg]
        if fact == 'mover_gone':
            if seen and not live: return t
            seen = seen or bool(live)
        elif fact == 'cleared':
            if prev and any(prev.get(i) == arg and l['special'] == 0 for i, l in d.lines.items()): return t
            prev = {i: l['special'] for i, l in d.lines.items()}
        elif fact == 'plat_lowered':
            floor = d.sectors[arg]['floorheight']
            if prev is not None and floor < prev and live: return t
            prev = floor
    sys.exit(f'pin {fact}:{arg}: not found in the dumps')


def new_record(name, bins, inputs, work):
    """A NEW item: its runs in the three builds (module documentation) and its DSIM46 projection; (record, U rows)."""
    data, tics = WAD.lump(name)
    runs = {b: run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s, stops, fails = runs['strict'], [], []
    if name not in W30.ERRORS and not G.clean(s): fails.append(f'strict exit {s["code"]}: {s["stderr"][-300:]}')
    for b in BUILDS if name in W30.ERRORS else BUILDS[1:]:
        r = runs[b]
        if name in W30.ERRORS:
            at, msg = W30.ERRORS[name]
            if not r['code'] or r['marker'] or f'Error: {msg}\n' not in r['stderr'] or W27.UB.search(r['stderr']) \
                    or 'AddressSanitizer' in r['stderr'] or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS):
                fails.append(f'{b}: not the declared I_Error at {at}: exit {r["code"]}: {r["stderr"][-300:]}')
            else: stops.append((name, b, at, 'I_Error', len(r['digests'])))
        elif name in W30.STOPS:
            ub = W27.UB.search(r['stderr'])
            if G.clean(r) or not ub or ub['file'] != W30.STOPS[name] or r['digests'] != s['digests'][:len(r['digests'])]:
                fails.append(f'{b}: not the declared stop in {W30.STOPS[name]}: exit {r["code"]}: {r["stderr"][-300:]}')
            else: stops.append((name, b, f"{ub['file']}:{ub['line']}", ub['msg'].split(':')[0], len(r['digests'])))
        elif not G.clean(r) or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS):
            fails.append(f'{b}: exit {r["code"]} or its dumps or streams differ from strict: {r["stderr"][-300:]}')
    if fails: sys.exit(f'{name}: ' + '; '.join(fails))
    try: caps, mapg = project(name, s, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM46 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    k = W30.FACT_SECTORS[name]
    dumps = [L.Dump(str(s['dumps'] / n)) for n in s['names']]
    facts = {f: G.series(dumps, ('S', k, f), {}, 6) for f in ('floorheight', 'floorpic', 'special')}
    if name in W30.SWITCH_ITEMS: facts.update(switch_facts(s))
    if name in W30.THING_ITEMS: facts.update(thing_facts(dumps))
    pinned_tic = (pin(dumps, *PINS[name]), '%s:%s' % PINS[name]) if name in PINS else None
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=game_mode(s), map=data[3], skill=data[1], tics=tics, run_captures=len(s['digests']),
                dumps=sha(''.join(s['digests'])), captures=caps, mapg=mapg, wads=';'.join(WAD.wads(name)), facts=facts,
                pin=pinned_tic), stops


def variant_rows(work, cc, inputs, recs):
    """DSIM46 V rows: per e2_genuine.txt V row of an item here, the variant's build (e2_build.variant over this
    module's strict build, read-only), its run and projection, the first DSIM46 capture that differs from the genuine
    one and the variant's digest there; '-' when every capture is equal; 'refused' with the encoder's refusal."""
    out = []
    for line in G.GENUINE.read_text().splitlines():
        f = line.split(',')
        if f[0] != 'V' or f[2] not in recs: continue
        v, name = f[1], f[2]
        binary = B.variant(v, G.VARIANTS[v][0], work / 'build', cc)
        r = run(binary, name, inputs, work, f'_{v}')
        try: caps, _m = project(name, r, inputs)
        except L.ProjectionError as e:
            out.append((v, name, f'{f[3]}:{f[4]}', 'refused', f'{e.kind} at level tic {e.tic}: {e.text}'))
            continue
        rec = recs[name]
        k = next((j for j, (a, b) in enumerate(zip(rec['captures'], caps)) if a != b), None)
        out.append((v, name, f'{f[3]}:{f[4]}', '-' if k is None else k, '-' if k is None else caps[k]))
        shutil.rmtree(work / 'runs', ignore_errors=True)
    for v, (reps, items, _what) in NEW_VARIANTS.items():
        if not set(items) & set(recs): continue
        binary = B.variant(v, reps, work / 'build', cc)
        for name in [n for n in items if n in recs]:
            r = run(binary, name, inputs, work, f'_{v}')
            caps, _m = project(name, r, inputs)
            k = next((j for j, (a, b) in enumerate(zip(recs[name]['captures'], caps)) if a != b), None)
            if k is None: sys.exit(f'variant {v}: {name} equals the genuine run over DSIM46')
            out.append((v, name, 'w30', k, caps[k]))
            shutil.rmtree(work / 'runs', ignore_errors=True)
    return out


def state_text(recs, variants, stops):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire30_goldens.py: the genuine Episode 2 runner (strict build) with the wire 30 '
            'slot observer and the independent DSIM46 encoder tools/reference/level_snapshot_wire30.py; never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the DSIM46 capture without map.* and events.* (level_compare.stripped framing) followed by '
            'its events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#dumps,the dumps_sha256 of the item\'s I row in tests/reference/e2_genuine.txt',
            '#columns,I,item,game_mode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,capture,state_sha256',
            '#columns,V,variant,item,e2_place,first_differing_capture,variant_state_sha256 (e2_place: stream:place of '
            'e2_genuine.txt; - when every capture is equal; refused and the encoder\'s refusal when outside DSIM46)',
            '#new,the items after DSIM46\'s first 19 are tools/reference/wire30_wad.py\'s (digests in '
            'tests/reference/wire30_inputs.txt): dumps_sha256 is their strict run\'s, the overflow and address runs '
            'identical (or a U row); their V rows have e2_place w30 (wire30_goldens.NEW_VARIANTS)',
            '#columns,U,item,build,file:line,runtime_error,captures_written (the sanitizer build stopped there; its '
            'dumps equal the strict run\'s first ones)',
            '#ierror,an item of wire30_wad.ERRORS ends in I_Error in all three builds, their dumps and streams identical: a U '
            'row per build with runtime_error I_Error at the call\'s file:line; the run\'s captures are all projected',
            '#columns,T,item,refusal_tic,fact (the session tic at which a wire 30 port must refuse, read from the strict run\'s '
            'dumps, wire30_goldens.PINS: mover_gone:S the first without a live floor mover on sector S, cleared:N the first '
            'with a line of special N cleared, plat_lowered:S the first whose plat lowers sector S\'s floor)']
    rows = []
    for r in recs:
        seq = sha(b''.join(bytes.fromhex(c) for c in r['captures']))
        rows.append(f"I,{r['name']},{r['mode']},{r['map']},{r['skill']},{r['tics']},{r['run_captures']},{r['dumps']},"
                    f"{len(r['captures'])},{r['wads']},{r['mapg']},{seq}")
        rows += [f"C,{r['name']},{j},{d}" for j, d in enumerate(r['captures'])]
    rows += [f'V,{v},{n},{p},{k},{d}' for v, n, p, k, d in variants]
    rows += [f'U,{n},{b},{at},{msg},{c}' for n, b, at, msg, c in stops]
    rows += [f"T,{r['name']},{r['pin'][0]},{r['pin'][1]}" for r in recs if r.get('pin')]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--only', help='authoring: these items only (nothing is written or compared)')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'm7a' / 'wire30_goldens')
    ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    only = a.only.split(',') if a.only else None
    if only and set(only) - set(ITEMS) - set(NEW): sys.exit(f'not wire 30 items: {sorted(set(only) - set(ITEMS) - set(NEW))}')
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **W30.files()}.items(): (inputs / n).write_bytes(b)
    W30.install()
    binary = build(work, a.cc)
    pin, recs, tests = pinned(), [], []
    for name in ITEMS:
        if only and name not in only: continue
        r, t = item_record(name, binary, inputs, work, pin[name], a.selftest and not tests)
        recs.append(r)
        if t: tests.append(t)
        print(f"{name}: {r['mode']}, E2M{r['map']}, skill {r['skill']}, {r['tics']} tics, {len(r['captures'])} captures "
              f"(DSIM46), dump set equal to e2_genuine.txt" + (f"; {r['facts']}" if r['facts'] else ''))
    stops, todo = [], [n for n in NEW if not only or n in only]
    if todo:
        bins = {'strict': binary, **{b: build(work, a.cc, b) for b in BUILDS[1:]}}
        for name in todo:
            r, u = new_record(name, bins, inputs, work)
            recs.append(r); stops += u
            print(f"{name}: {r['mode']}, E2M{r['map']}, {r['tics']} tics, {len(r['captures'])} captures (DSIM46), three builds; "
                  f"sector {W30.FACT_SECTORS[name]}: {r['facts']}")
        for n, b, at, msg, c in stops: print(f'stop {n}: {b} build at {at} ({msg}) after {c} captures')
        for r in recs:
            if r.get('pin'): print(f"pin {r['name']}: refusal tic {r['pin'][0]} ({r['pin'][1]})")
    for name, j, changed in tests:
        ok = changed == [j]
        print(f'selftest {"pass" if ok else "FAIL"}: a light level of capture {j} of {name} perturbed: digests changed at {changed}')
        if not ok: return 1
    if only: print('--only: nothing written or compared'); return 0
    variants = variant_rows(work, a.cc, inputs, {r['name']: r for r in recs})
    for v, n, p, k, _d in variants: print(f'variant {v}: {n} first differs at {p} (e2), DSIM46 capture {k}')
    text = state_text(recs, variants, stops)
    total = sum(len(r['captures']) for r in recs)
    if a.check:
        if not STATE.exists() or STATE.read_text() != text:
            print(f'{STATE.relative_to(ROOT)} differs from the regenerated text'); return 1
        print(f'{STATE.name} matches ({len(recs)} items, {total} captures, {len(variants)} variant rows)')
    else:
        STATE.write_text(text)
        print(f'wrote {STATE.relative_to(ROOT)} ({len(recs)} items, {total} captures, {len(variants)} variant rows)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
