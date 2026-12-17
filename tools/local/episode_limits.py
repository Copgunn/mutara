#!/usr/bin/env python3
"""The static and dynamic limits of the genuine engine counted on the recordings of tools/local/episode_real.py, local
only (it reads the IWAD from scratch copies; counts only).

The counters build is e2_build.variant over the strict Episode 2 runner (e2_build.py, read-only): exact-once additions
to genuine files (REPLACEMENTS) that only READ game state and keep high-water marks, written to the file named by
$LIMITS_OUT at each change, after each P_SetupLevel and at exit. They never write game memory, never call P_Random or
M_Random and never change the control flow of the genuine code. Counted: the intercepts of a traversal (p_maputl.c,
MAXINTERCEPTS 128, p_local.h:154) and their overflows, spechit (MAXSPECIALCROSS 8, p_map.c:67) and its overflows, the
occupied activeplats and activeceilings slots (30, p_spec.h:306, 518) and a ceiling dropped for want of a slot
(p_ceilng.c:255-262), the running buttons (16, p_spec.h:244), P_FindNextHighestFloor's list (20, p_spec.c:326) and
its stops, thinkers and mobjs, the zone's PU_LEVEL/PU_LEVSPEC bytes, its non-purgeable bytes and its largest claimable
run (6 MB, i_system.c:51), the savegame size on the original's 32-bit layout (SAVEGAMESIZE 0x2c000, g_game.c:1283),
and from the runner's frame stream at screen size 10 the renderer's visplanes (128, r_plane.c:52), drawsegs (256,
r_defs.h:55), vissprites (128, r_things.h:31), openings (SCREENWIDTH*64, r_plane.c:59) and solid segments (32,
r_bsp.c:88), with the frames that drop a drawseg or a vissprite.

Each recording is run whole (its own kind of tools/local/episode_real.py: header bytes 1, 5 and 6 set) in each mode,
--no-dump, rendered every tic at screen size 10; the streams are deleted after parsing. The table printed is, per limit
and mode, the highest value over the recordings with the map where it was reached and the limit, and the event counts.

As in tools/local/episode_real.py: --work must lie outside the repository, /mnt and the IWAD folder and is held by one
process at a time (a lock file), and the tool refuses to start with less than --min-free-gb free on /mnt/c (where
there is no /mnt/c it says so and checks no floor).

    episode_limits.py --iwad-dir DIR --work DIR [--kind own,skill4] [--mode both] [--jobs N] [--cc CC] [--min-free-gb G]
"""
import argparse, concurrent.futures as cf, fcntl, json, os, re, shutil, subprocess, sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference')); sys.path.insert(0, str(ROOT / 'tools/local'))
sys.dont_write_bytecode = True
import e2_build as B                  # noqa: E402  (read-only: build, variant)
import m6b_goldens as G               # noqa: E402  (read-only: the recommended switches, ENV)

MANIFEST = ROOT / 'tests/reference/episode2_real_runs.json'
IWAD_NAME = {'registered': 'doom.wad', 'retail': 'doomu.wad'}       # tools/local/m6a_session_real.IWAD_NAME
KINDS = {'own': (None, 0, 0), 'skill0': (0, 0, 0), 'skill1': (1, 0, 0), 'skill2': (2, 0, 0), 'skill4': (4, 0, 0),
         'respawn': (None, 1, 0), 'fast': (None, 0, 1), 'both': (None, 1, 1)}               # tools/local/episode_real.py
RENDER = {'visplanes': 128, 'drawsegs': 256, 'vissprites': 128, 'openings': 320 * 64, 'solidsegs_peak': 32}
PROBE_LIMITS = {'intercepts': 128, 'spechit': 8, 'plats': 30, 'ceilings': 30, 'buttons': 16, 'adjoining_h': 20,
                'thinkers': None, 'mobjs': None, 'zone_level_bytes': 6 << 20, 'zone_nonpurgeable_bytes': 6 << 20,
                'savegame32_bytes': 0x2c000, 'load_zone_level_bytes': 6 << 20, 'load_zone_nonpurgeable_bytes': 6 << 20}
EVENTS = ('intercept_overflows', 'spechit_overflows', 'ceiling_slot_drops', 'adjoining_stops')

PROBE = r'''
/* ---- limits counters (tools/local/episode_limits.py): reads game state, writes $LIMITS_OUT ---- */
#include <stdio.h>
#include <stdlib.h>
enum { LIM_INTERCEPTS, LIM_SPECHIT, LIM_PLATS, LIM_CEILINGS, LIM_BUTTONS, LIM_ADJ, LIM_THINKERS, LIM_MOBJS,
       LIM_ZONE_LEVEL, LIM_ZONE_NONPURG, LIM_ZONE_MINRUN_NEG, LIM_SAVE32, LIM_INTERCEPT_OVER, LIM_SPECHIT_OVER,
       LIM_CEIL_DROP, LIM_ADJ_STOP, LIM_LOAD_LEVEL, LIM_LOAD_NONPURG, LIM_N };
static const char* LIM_NAME[LIM_N] = { "intercepts", "spechit", "plats", "ceilings", "buttons", "adjoining_h",
    "thinkers", "mobjs", "zone_level_bytes", "zone_nonpurgeable_bytes", "zone_largest_claimable_run_neg", "savegame32_bytes",
    "intercept_overflows", "spechit_overflows", "ceiling_slot_drops", "adjoining_stops", "load_zone_level_bytes",
    "load_zone_nonpurgeable_bytes" };
static int lim_max[LIM_N], lim_attic[LIM_N], lim_map[LIM_N], lim_set[LIM_N], lim_dirty;
static FILE* lim_out;
extern int gametic, gamemap, gameepisode;
static void lim_write (const char* kind)
{
    int k;
    if (!lim_out) { const char* p = getenv ("LIMITS_OUT"); if (!p || !(lim_out = fopen (p, "w"))) return; }
    fprintf (lim_out, "%s,gametic,%d", kind, gametic);
    for (k = 0; k < LIM_N; k++) if (lim_set[k]) fprintf (lim_out, ",%s,%d,%d,%d", LIM_NAME[k], lim_max[k], lim_attic[k], lim_map[k]);
    fputc ('\n', lim_out); fflush (lim_out);
    lim_dirty = 0;
}
void lim_note (int k, int v)
{
    if (!lim_set[k] || v > lim_max[k]) { lim_max[k] = v; lim_attic[k] = gametic; lim_map[k] = gameepisode * 10 + gamemap; lim_set[k] = 1; lim_dirty = 1; }
}
void lim_count (int k) { lim_note (k, (lim_set[k] ? lim_max[k] : 0) + 1); }
void lim_zone (int* level, int* nonpurg, int* largest_run);       /* z_zone.c addition */
/* T_* and activeceilings come from p_spec.h (p_local.h:279) */
extern int numsectors, numlines;
static int lim_pad (int p) { return p + ((4 - (p & 3)) & 3); }
static void lim_tic_walk (int at_load)
{
    thinker_t* th; int n = 0, mobjs = 0, i, p, level, nonpurg, run;
    /* G_DoSaveGame (g_game.c:1284-1311) on the original's 32-bit layout: sizes from a -m32 sizeof probe of the
       linuxdoom headers (player_t 280, mobj_t 156, ceiling_t 48, vldoor_t 40, floormove_t 44, plat_t 56,
       lightflash_t 36, strobe_t 36, glow_t 28); p_saveg.c P_ArchivePlayers/World/Thinkers/Specials. */
    p = 24 + 16 + 3 + MAXPLAYERS + 3;
    for (i = 0; i < MAXPLAYERS; i++) if (playeringame[i]) p = lim_pad (p) + 280;
    { line_t* li; int j; p += numsectors * 14; for (i = 0, li = lines; i < numlines; i++, li++) { p += 6; for (j = 0; j < 2; j++) if (li->sidenum[j] != -1) p += 10; } }
    for (th = thinkercap.next; th != &thinkercap; th = th->next) {
        n++;
        if (th->function.acp1 == (actionf_p1)P_MobjThinker) { mobjs++; p = lim_pad (p + 1) + 156; }
    }
    p += 1;
    for (th = thinkercap.next; th != &thinkercap; th = th->next) {
        if (th->function.acv == (actionf_v)NULL) { for (i = 0; i < 30; i++) if (activeceilings[i] == (ceiling_t*)th) { p = lim_pad (p + 1) + 48; break; } continue; }
        if (th->function.acp1 == (actionf_p1)T_MoveCeiling) p = lim_pad (p + 1) + 48;
        else if (th->function.acp1 == (actionf_p1)T_VerticalDoor) p = lim_pad (p + 1) + 40;
        else if (th->function.acp1 == (actionf_p1)T_MoveFloor) p = lim_pad (p + 1) + 44;
        else if (th->function.acp1 == (actionf_p1)T_PlatRaise) p = lim_pad (p + 1) + 56;
        else if (th->function.acp1 == (actionf_p1)T_LightFlash) p = lim_pad (p + 1) + 36;
        else if (th->function.acp1 == (actionf_p1)T_StrobeFlash) p = lim_pad (p + 1) + 36;
        else if (th->function.acp1 == (actionf_p1)T_Glow) p = lim_pad (p + 1) + 28;
    }
    p += 2;   /* tc_endspecials, the consistency marker */
    lim_zone (&level, &nonpurg, &run);
    if (at_load) { lim_note (LIM_LOAD_LEVEL, level); lim_note (LIM_LOAD_NONPURG, nonpurg); }
    lim_note (LIM_THINKERS, n); lim_note (LIM_MOBJS, mobjs); lim_note (LIM_SAVE32, p);
    lim_note (LIM_ZONE_LEVEL, level); lim_note (LIM_ZONE_NONPURG, nonpurg); lim_note (LIM_ZONE_MINRUN_NEG, -run);
}
static void lim_atexit (void) { lim_write ("END"); }
void lim_tic (void)
{
    static int registered;
    if (!registered) { registered = 1; atexit (lim_atexit); }
    lim_tic_walk (0);
    if (lim_dirty) lim_write ("HW");
}
void lim_load (void) { lim_tic_walk (1); lim_write ("LOAD"); }
/* ---- end of the limits counters ---- */
'''

ZONE = r'''
/* limits counters: a read-only walk of the zone block list. level = bytes in PU_LEVEL/PU_LEVSPEC
   blocks; nonpurg = bytes in blocks with an owner and a tag below PU_PURGELEVEL; run = the largest run of consecutive
   free or purgeable blocks (what Z_Malloc's rover can claim, z_zone.c:200-250). */
void lim_zone (int* level, int* nonpurg, int* largest_run)
{
    memblock_t* block; int run = 0;
    *level = *nonpurg = *largest_run = 0;
    for (block = mainzone->blocklist.next; block != &mainzone->blocklist; block = block->next) {
        if (block->user && (block->tag == PU_LEVEL || block->tag == PU_LEVSPEC)) *level += block->size;
        if (block->user && block->tag < PU_PURGELEVEL) { *nonpurg += block->size; run = 0; }
        else { run += block->size; if (run > *largest_run) *largest_run = run; }
    }
}

//
// Z_FreeMemory
//'''

EXT = 'void lim_note (int k, int v); void lim_count (int k);   /* limits probe */\n'
# {genuine file: [(old, new)]}: exact once in the strict build's text (e2_build.variant)
REPLACEMENTS = [
    ('p_tick.c', '//\n// P_RunThinkers\n//\nvoid P_RunThinkers (void)\n{', PROBE + '//\n// P_RunThinkers\n//\nvoid P_RunThinkers (void)\n{'),
    ('p_tick.c', '\tcurrentthinker = currentthinker->next;\n    }\n}', '\tcurrentthinker = currentthinker->next;\n    }\n    lim_tic ();   /* limits probe */\n}'),
    ('z_zone.c', '\n\n//\n// Z_FreeMemory\n//', '\n' + ZONE),
    ('p_maputl.c', '    count = intercept_p - intercepts;\n',
     '    count = intercept_p - intercepts;\n    lim_note (0, count); if (count > MAXINTERCEPTS) lim_count (12);   /* limits probe */\n'),
    ('p_maputl.c', 'intercept_t\tintercepts[MAXINTERCEPTS];\n', EXT + 'intercept_t\tintercepts[MAXINTERCEPTS];\n'),
    ('p_map.c', '\tnumspechit++;\n', '\tnumspechit++;\n\tlim_note (1, numspechit); if (numspechit > MAXSPECIALCROSS) lim_count (13);   /* limits probe */\n'),
    ('p_map.c', 'line_t*\t\tspechit[MAXSPECIALCROSS];\n', EXT + 'line_t*\t\tspechit[MAXSPECIALCROSS];\n'),
    ('p_plats.c', '\t    activeplats[i] = plat;\n\t    return;\n',
     '\t    activeplats[i] = plat;\n\t    { int k, m = 0; for (k = 0; k < MAXPLATS; k++) m += activeplats[k] != NULL; lim_note (2, m); }   /* limits probe */\n\t    return;\n'),
    ('p_plats.c', 'void P_AddActivePlat(plat_t* plat)\n', EXT + 'void P_AddActivePlat(plat_t* plat)\n'),
    ('p_ceilng.c', '\t    activeceilings[i] = c;\n\t    return;\n\t}\n    }\n}',
     '\t    activeceilings[i] = c;\n\t    { int k, m = 0; for (k = 0; k < MAXCEILINGS; k++) m += activeceilings[k] != NULL; lim_note (3, m); }   /* limits probe */\n'
     '\t    return;\n\t}\n    }\n    lim_count (14);   /* limits probe: silent drop, p_ceilng.c:255-262 */\n}'),
    ('p_ceilng.c', 'void P_AddActiveCeiling(ceiling_t* c)\n', EXT + 'void P_AddActiveCeiling(ceiling_t* c)\n'),
    ('p_switch.c', '\t    buttonlist[i].soundorg = (mobj_t *)&line->frontsector->soundorg;\n',
     '\t    buttonlist[i].soundorg = (mobj_t *)&line->frontsector->soundorg;\n'
     '\t    { int k, m = 0; for (k = 0; k < MAXBUTTONS; k++) m += buttonlist[k].btimer != 0; lim_note (4, m); }   /* limits probe */\n'),
    ('p_switch.c', 'int\t\tswitchlist[MAXSWITCHES * 2];\n', EXT + 'int\t\tswitchlist[MAXSWITCHES * 2];\n'),
    ('p_spec.c', '    // Find lowest height in list\n',
     '    lim_note (5, h); if (h >= MAX_ADJOINING_SECTORS) lim_count (15);   /* limits probe */\n    // Find lowest height in list\n'),
    ('p_spec.c', '// 20 adjoining sectors max!\n', EXT + '// 20 adjoining sectors max!\n'),
    ('p_setup.c', '\tR_PrecacheLevel ();\n\n    //printf', '\tR_PrecacheLevel ();\n    { void lim_load (void); lim_load (); }   /* limits probe */\n\n    //printf'),
]

def replacements():
    out = defaultdict(list)
    for f, old, new in REPLACEMENTS: out[f].append((old, new))
    return dict(out)


def build(work, cc):
    """The counters build: the strict Episode 2 runner, then e2_build.variant with REPLACEMENTS."""
    B.build('strict', work, cc)
    return B.variant('limits', replacements(), work, cc)


def table(text, kind):
    cols, out = None, []
    for l in text.splitlines():
        f = l.split(',')
        if f[0] == '#columns' and f[1] == kind: cols = f[2:]
        elif f[0] == kind and cols is not None: out.append(dict(zip(cols, f[1:])))
    return out


def run(job):
    """One recording in one mode: the counters' high-water marks and the renderer's maxima per map (counts only)."""
    binary, iwad, lmp, mode, out = job
    out.mkdir(parents=True, exist_ok=True)
    env = dict(G.ENV, LIMITS_OUT=str(out / 'lim.txt'))
    cmd = [str(binary), '--wad', str(iwad), '--wad', str(lmp), '--demo', lmp.stem.upper(), '--game-mode', mode, '--no-dump',
           *[x for kv in G.M5C.RECOMMENDED.items() for x in kv], '--render', 'every', '--screenblocks', '10',
           '--frames', str(out / 'frames.txt'), '--session-out', str(out / 'session.txt')]
    p = subprocess.run(cmd, capture_output=True, text=True, env=env)
    rd = lambda n: (out / n).read_text() if (out / n).exists() else ''
    frames, session, lim = rd('frames.txt'), rd('session.txt'), rd('lim.txt')
    for f in out.iterdir(): f.unlink()
    out.rmdir()
    mapat = {int(g['tic']): int(g['episode']) * 10 + int(g['map']) for g in table(session, 'G')}
    per = defaultdict(lambda: dict(drawseg_drop_frames=0, vissprite_drop_frames=0, **{k: -1 for k in RENDER}))
    for f in table(frames, 'F'):
        d = per[mapat.get(int(f['tic']), -1)]
        for k in RENDER: d[k] = max(d[k], int(f[k]))
        d['drawseg_drop_frames'] += int(f['drawseg_drops']) > 0
        d['vissprite_drop_frames'] += int(f['vissprite_drop'])
    lines = [l for l in lim.splitlines() if l]
    hw = {}
    if lines:
        f = lines[-1].split(',')
        for i in range(3, len(f), 4): hw[f[i]] = (int(f[i + 1]), int(f[i + 3]))       # value, episode * 10 + map
    clean = p.returncode == 0 and ' end=marker ' in p.stdout and not any(l.startswith('E,') for l in frames.splitlines())
    return dict(lmp=lmp.name, mode=mode, clean=clean, per_map={k: v for k, v in per.items() if k >= 0}, hw=hw)


def guard(a, work):
    """Refuses to go on below --min-free-gb free on /mnt/c (tools/local/episode_real.py, `guard`)."""
    size = subprocess.run(['du', '-sh', str(work)], capture_output=True, text=True).stdout.split()[0]
    if not Path('/mnt/c').is_dir():
        print(f'  disk: no /mnt/c here, no free-space floor checked; --work {size}', flush=True); return
    free = shutil.disk_usage('/mnt/c').free / 1e9
    if free < a.min_free_gb: sys.exit(f'/mnt/c has {free:.1f} GB free, below {a.min_free_gb} GB: stopped')
    print(f'  disk: /mnt/c {free:.1f} GB free; --work {size}', flush=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--iwad-dir', type=Path, required=True); ap.add_argument('--work', type=Path, required=True)
    ap.add_argument('--kind', default=','.join(KINDS)); ap.add_argument('--mode', default='both')
    ap.add_argument('--jobs', type=int, default=2); ap.add_argument('--cc', default='cc')
    ap.add_argument('--min-free-gb', type=float, default=20)
    a = ap.parse_args()
    work = a.work.resolve()
    for where, root in (('the repository', ROOT), ('/mnt', Path('/mnt')), ('the IWAD folder', a.iwad_dir.resolve())):
        if work == root or root in work.parents: sys.exit(f'--work must lie outside {where}')
        if work in root.parents: sys.exit(f'--work must not contain {where}')
    if not (a.iwad_dir / IWAD_NAME['retail']).is_file(): print(f'skip: no IWAD copies under {a.iwad_dir}'); return 0
    work.mkdir(parents=True, exist_ok=True)
    lock = (work / 'lock').open('w')
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)      # the build below is rebuilt: one process per --work
    except BlockingIOError: sys.exit(f'another tool is using {work}')
    guard(a, work)
    modes = list(IWAD_NAME) if a.mode == 'both' else [a.mode]
    binary = build(work / 'limits_build', a.cc)
    runs = json.loads(MANIFEST.read_text())['runs']
    jobs = []
    for kind in a.kind.split(','):
        skill, respawn, fast = KINDS[kind]
        d = work / 'limits_demos' / kind; d.mkdir(parents=True, exist_ok=True)
        for r in runs:
            data = bytearray((ROOT / r['lmp']).read_bytes())
            if skill is not None: data[1] = skill
            data[5], data[6] = respawn, fast
            lmp = d / Path(r['lmp']).name; lmp.write_bytes(bytes(data))
            for mode in modes: jobs.append((binary, a.iwad_dir / IWAD_NAME[mode], lmp, mode, work / 'limits_runs' / f'{kind}_{mode}_{lmp.stem}'))
    with cf.ProcessPoolExecutor(max(1, a.jobs)) as ex: recs = list(ex.map(run, jobs))
    (work / 'limits.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in recs))
    print(f"{len(recs)} runs ({a.kind}; {', '.join(modes)}), {sum(not r['clean'] for r in recs)} not clean")
    print('| Limit | Mode | Highest | Map | Limit in the C |\n| --- | --- | ---: | --- | ---: |')
    for mode in modes:
        mine = [r for r in recs if r['mode'] == mode]
        best = {}
        for r in mine:
            for m, d in r['per_map'].items():
                for k in RENDER:
                    if d[k] > best.get(k, (-1,))[0]: best[k] = (d[k], m)
            for k, (v, m) in r['hw'].items():
                if k in PROBE_LIMITS and v > best.get(k, (-1,))[0]: best[k] = (v, m)
        for k, lim in {**PROBE_LIMITS, **RENDER}.items():
            v, m = best.get(k, (None, None))
            print(f"| {k} | {mode} | {v if v is not None else '-'} | {f'E{m // 10}M{m % 10}' if m else '-'} | {lim or '-'} |")
        ev = {k: sum(r['hw'].get(k, (0,))[0] for r in mine) for k in EVENTS}
        ev.update(drawseg_drop_frames=sum(d['drawseg_drop_frames'] for r in mine for d in r['per_map'].values()),
                  vissprite_drop_frames=sum(d['vissprite_drop_frames'] for r in mine for d in r['per_map'].values()))
        print(f'  {mode} events: ' + ', '.join(f'{k} {v}' for k, v in ev.items()))
    return 1 if any(not r['clean'] for r in recs) else 0


if __name__ == '__main__':
    sys.exit(main())
