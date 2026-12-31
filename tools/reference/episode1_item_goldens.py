#!/usr/bin/env python3
"""The Episode 1 items (sessions of several levels, the block walk's int arithmetic, the easiest skill, Nightmare,
respawning and the pause, references to freed corpses, the sector-11 cap) against the genuine engine over DSIM49.
Expected values come from the genuine linuxdoom-1.10 runners and the independent encoder level_snapshot_wire33.py, never
from Rust output.

The items are those of m6a_state.py (`session`), wire27_wad.py (`intercept`), wire28_wad.py (`baby`), m6b_wad.py
(`nightmare`), wire29_pause.py (`pause`), wire29_stale.py (`freed`), overshoot_wad.py and wire29_wrap.py's STEPREAD
(`overshoot`) and audit1_cap.py (`cap`; its BITE2 is `baby`'s): the committed WADs, demo bytes and parameters,
unchanged. One item is added: `session/PROBE124`, PROBE's demo on rbx.wad with every W1 exit 52 made 124, the secret
exit (p_spec.c:677-680, 760-763). Its WAD is made in memory and written under --work only. 89 of the 90 items have
captures: session/NOE1M2AT starts on a level whose music lump is missing and ends in I_Error before its load dump.

Those tools run their items in the M6a or the M6b runner, whose output does not hold what DSIM49 needs: the active
ceiling and plat slots (p_ceilng.c, p_plats.c) and the state after a later level's load. Each item is therefore run
again in the Episode 2 runner with the slot observer and the later loads' dumps (wire31_carry.build), and once more in
the strict build of its own runner. The tool fails unless both runs are the same play: the same dump files with the
same bytes (every capture; the Episode 2 runner's later-load dumps are its own), the same exit code, and the same
session and sound rows (the pause rows too for an M6b item), every line but #config. A later load's dump is not
compared: neither own runner writes one, as no tic ends between a load and its level's first tic (g_game.c:617-650,
727-729). The own runner's session rows must also be those of the item's committed stream (m6a_session, m6b_session and
wire29_session under tests/reference), where one exists.

Every item runs in the strict, overflow and address builds. All must be clean and identical, or end where the original
does or where its source defines no result (the U rows):
  - an I_Error (the music or picture lump of a refusal item is missing);
  - the runner's AttackerRemoved witness, where the status bar would read a removed attacker (st_stuff.c:800-817);
  - an int overflow of the block walk's step sum (p_maputl.c:868, 873) or the ready weapon's ammunition count at a load
    after the first (st_stuff.c:1292: weaponinfo's am_noammo as an index of ammo, for the fist or the chainsaw), which
    stop the sanitizer builds only: their captures are a strict prefix, and the strict build, which wraps as the
    original's compiler did, is the claim.

--set mechanisms runs the synthetic mechanism WADs instead: m4a_manifest.json's nine (doors, floors, plats, stairs and
donuts, exits, weapons, items, Spectres, a large map) and the eighteen of m4b_manifest.json and m4b_manifest2.json
(teleports, telefrags, Barons, A_BossDeath, the skills, special lines crossed at once), an item named WAD/SCRIPT. Their
own runners (m4a_build.py, m4b_build.py) have no renderer, status bar or music, and their WADs no lumps for them:
the Episode 2 runner gets those from the resource PWADs of m6b_wad.SHARED, loaded after the item's unchanged WAD
(without them it ends in I_Error at the first sound lump, i_sound.c:213-214, w_wad.c:405-406). The tool requires that no
PWAD holds a map and that the texture directory in force holds every texture of the item's WAD at its height (RESOURCE_MAP
and RESOURCE_TEXTURE, each shown to stop by the self-test); the encoder and the port read the item's WAD alone. "The same play" is then the same dump
files with the same bytes and the same exit code: those runners write no stream and no later load's dump, and end at a
rebirth (end=reborn), where the Episode 2 runner goes on into the reloaded level, which their items gain.

--set skills runs the sessions on the two easiest skills whose streams are committed: m6a_wad.py's SKILL0 and SKILL1 and
wire28_fin.py's FIN0 and FIN1 (FINRET's demo to the retail finale, in the retail game mode).

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/episode1_mechanisms_state.txt  DOOM-EPISODE1-MECHANISMS-STATE-v1, the rows below. Its T rows: the first
      down step of a blocked raiseToNearestAndChange plat, whose `low` was never written (p_plats.c:73-79, 109, 185-195),
      a blocked stair step, whose `crush` was never written (p_floor.c:112-123, 484-504, 536-544), and the tic of a
      ninth spechit entry (p_map.c:242), which the item ends before: the address build stops there on the longer demo
      the manifest names
  tests/reference/episode1_skills_state.txt  DOOM-EPISODE1-SKILLS-STATE-v1, the rows below
  tests/reference/episode1_items_state.txt  DOOM-EPISODE1-ITEMS-STATE-v1. Per item an I row; per level an L row (how it
      starts and ends, from the session rows) and its C rows, 16 captures to a row (episode2_items_state.txt's state
      digest); a D row (the SHA-256 of the item's demo and WADs, and the genuine engine's `gameskill`, which every dump of the
      run must hold and which must be the demo header's skill, at most 4, g_game.c:1379-1380); V rows (a planted fault in the genuine engine: the first differing capture and its digest there, `-` when
      every capture is equal, `refused` when the encoder refuses the state); U rows; T rows (the session tics a port
      must refuse: the original's first read of a freed corpse, printed by wire29_stale.py's observer, whose dumps must
      equal the strict ones, or a body leaving the room, wire28_goldens.room_facts); W rows (the P_InterceptVector calls
      of an `intercept` or `overshoot` item by caller and class, wire27_goldens.witness_facts on its witness build, whose
      play must be the item's own); O rows (what an observer build or the strict dumps show: wire29_stale.facts for a
      `freed` item; for the others the reads of removed mobjs, A_BossDeath's floors and the cells outside the map; the
      overflowing step sums and their later reads, wire29_wrap.OBSERVER, and the walk past its end cell,
      overshoot_goldens.OBSERVE; the capped blow, audit1_cap.blows; the load where the stale attacker was cleared).

Two things are done to the encoder's input or output, both from the genuine run alone:
  - `load_sound`: a carried chainsaw's sfx_sawup starts inside P_SetupLevel, before any tic. The record is in the
    encoder's start group and first in the level's first tic; STATE_FORMAT.md puts it in events.sounds.pending of the
    load's capture too, which the encoder writes empty. wire29_pause.later_levels does the same for the captures of a
    paused load. The captures of an unpaused later load had no golden to hold it: m6a_state.py compares none, and
    wire31_carry.py's two carry the plasma rifle ready. The gap was found from the port: its captures of those loads
    differed from this projection in that list. The value is not the port's: it is the genuine stream's sfx_sawup row,
    and the tool stops unless both lists were empty and the record is the first of the level's first tic.
  - m6a_state.StaleAttacker: after an exit players[0].attacker still points into the freed level (g_game.c:779-792 and
    p_mobj.c:675-683 leave it). It is never read before it is written or wiped, and is projected as NULL under that
    tool's four conditions only. The loads where it applies must be those of m6a_stale_attacker.txt.

Two load captures hold more than a level can know: G_Ticker runs a load before it writes players[0].cmd (g_game.c:617-650,
662-667), so the load dump still has the command of the tic before. It is not zero at the second levels of session/INTCMD
(commands in the intermission) and pause/MELTP (its pause). The captures stay as the engine has them; the Rust test
requires that those four fields are the only difference. Nothing reads the command before it is written again.

--selftest: one dump of one item changed in memory changes that capture's digest and no other; one P_Random draw more
before a session tic makes the "same play" comparison and the digests fail there; every variant must differ where its
table says so in any run (--set mechanisms: TELE1 for CHAIN, --set skills: SKILL0); without its load records CHAIN's digests change at the
captures that hold them and at no other, and the same run with a load's sfx_sawup row made another sound is refused. For
--set mechanisms, a resource PWAD with a map's marker and one with a texture of an item's WAD made taller are refused.
--emit DIR writes every capture as the encoder's bytes, DIR/<family>/<item>/<level>_<j>.bin.

Usage: episode1_item_goldens.py [--set items|mechanisms|skills] [--check] [--selftest] [--work DIR] [--cc CC] [--emit DIR] [--only ITEM ...]
"""
import argparse, contextlib, hashlib, io, json, multiprocessing, os, re, shutil, struct, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E30  # noqa: E402  texture_heights
import level_snapshot_wire33 as E    # noqa: E402  the DSIM49 encoder
import level_compare as K            # noqa: E402
import m6a_goldens as SESSION        # noqa: E402  items
import m6a_state as ST               # noqa: E402  ITEMS, Shifted, StaleAttacker, extra_lumps, drop_previous, p_row, UNRECORDED
import m6b_build, m6b_goldens, m6b_wad  # noqa: E401,E402
import e2_build as B                 # noqa: E402  variant
import e2_goldens as G               # noqa: E402  clean, body, first_diff, ENV, M5C, W27
import m4a_build, m4a_reference, m4a_wad, m4b_build              # noqa: E401,E402
import shadow_bite_goldens, wire30_goldens, wire31_goldens, wire32_goldens  # noqa: E401,E402  the variants
import audit1_cap, overshoot_goldens, overshoot_wad, wire27_wad  # noqa: E401,E402
import wire28_fin, wire28_goldens, wire28_wad, wire29_pause, wire29_stale, wire29_wrap  # noqa: E401,E402
import wire31_carry as CARRY         # noqa: E402  build

SETS = {'items': (ROOT / 'tests/reference/episode1_items_state.txt', 'DOOM-EPISODE1-ITEMS-STATE-v1'),
        'mechanisms': (ROOT / 'tests/reference/episode1_mechanisms_state.txt', 'DOOM-EPISODE1-MECHANISMS-STATE-v1'),
        'skills': (ROOT / 'tests/reference/episode1_skills_state.txt', 'DOOM-EPISODE1-SKILLS-STATE-v1')}
BUILDS = ('strict', 'overflow', 'address')
STREAMS = {'m4a': (), 'm4b': (), 'm6a': ('session', 'sound'), 'm6b': ('session', 'sound', 'm6b'), 'e2': ('session', 'sound', 'm6b', 'e2', 'w30')}
SITES = ('p_maputl.c:868', 'p_maputl.c:873', 'st_stuff.c:1292')      # the declared stops of the sanitizer builds
COMMITTED = {'session': ('m6a_session',), 'nightmare': ('m6b_session', 'wire29_session'), 'pause': ('wire29_session',),
             'skills': ('m6a_session', 'wire28_fin/m6a_session')}
PER_ROW = 16
SECRET_WAD = 'rbx124.wad'
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()
RUN = SimpleNamespace(set='items', work=None, bins=None, emit=None, selftest=False)


def items():
    """Every item: id, runner, demo lump, demo file and WADs (repository paths; SECRET_WAD is under --work)."""
    if RUN.set == 'mechanisms': return mechanisms()
    out, local = [], lambda p: str(Path(p).relative_to(ROOT)) if Path(p).is_absolute() else str(p)
    def add(family, name, runner, lmp, wads, lump=None, mode='registered'):
        out.append(SimpleNamespace(id=f'{family}/{name}', family=family, name=name, runner=runner, lump=lump or name, lmp=local(lmp),
                                   wads=[local(w) for w in wads], mode=mode))
    chain = {it['name']: it for it in SESSION.items()}
    if RUN.set == 'skills':
        for n in ('SKILL0', 'SKILL1'): add('skills', n, 'm6a', chain[n]['lmp'], chain[n]['wads'], mode=chain[n]['mode'])
        fin = chain['FINRET']
        for n in wire28_fin.FIN: add('skills', n, 'm6a', f'{wire28_fin.OUT}{n}.lmp', fin['wads'], mode=fin['mode'])
        return out
    for n in ST.ITEMS: add('session', n, 'm6a', chain[n]['lmp'], chain[n]['wads'])
    add('session', 'PROBE124', 'm6a', chain['PROBE']['lmp'], [SECRET_WAD] + chain['PROBE']['wads'][1:], 'PROBE')
    for family, W in (('intercept', wire27_wad), ('baby', wire28_wad), ('overshoot', overshoot_wad)):
        for n in W.ITEMS: add(family, n, 'm6a', f'{W.SCRIPT_DIR}/{n}.lmp', W.WADSET)
    for n in m6b_wad.ITEMS: add('nightmare', n, 'm6b', f'{m6b_wad.SCRIPT_DIR}/{n}.lmp', m6b_wad.wads(n))
    for n, it in wire29_pause.NEW.items(): add('pause', n, 'm6b', f'{wire29_pause.DIR}/{n}.lmp', it['wads'])
    for n, it in wire29_stale.ITEMS.items():      # STEPREAD is wire29_wrap's
        add('overshoot' if n == wire29_wrap.READER else 'freed', n, 'm6b', f'{wire29_stale.DIR}/{n}.lmp',
            [f'{wire29_stale.DIR}/{it["wad"]}'] + m6b_wad.SHARED)
    for n in audit1_cap.ITEMS:
        it = audit1_cap.item(n)
        add('cap', n, 'm6a', it['lmp_path'], it['wads'])
    return out


RESOURCE_MAP, RESOURCE_TEXTURE = 'a map in a resource PWAD', 'a texture the resource PWADs change'


def mechanisms(more=()):
    """Every script of the mechanism manifests (module documentation), its manifest row with it. The resource PWADs, and
    `more` after them (the self-test's), must hold no map and leave every texture of an item's WAD its height."""
    out, shared = [], [str(ROOT / x) for x in m6b_wad.SHARED] + [str(x) for x in more]
    if any(re.fullmatch('E.M.', n) for n in ST.extra_lumps(dict(wads=[None, *shared], lmp_path=''))): sys.exit(RESOURCE_MAP)
    height = dict(struct.iter_unpack('<8sh', E30.texture_heights(shared)))
    for name, runner in (('m4a_manifest', 'm4a'), ('m4b_manifest', 'm4b'), ('m4b_manifest2', 'm4b')):
        for w in json.loads((ROOT / f'tests/reference/{name}.json').read_text())['wads']:
            family = w['name'].lower()
            own = struct.iter_unpack('<8sh', E30.texture_heights([str(ROOT / w['file'])]))
            if any(height.get(n) != h for n, h in own): sys.exit(f'{w["file"]}: {RESOURCE_TEXTURE}')
            out += [SimpleNamespace(id=f'{family}/{s["lump"]}', family=family, name=s['lump'], runner=runner, lump=s['lump'],
                                    lmp=s['lmp'], wads=[w['file']], row=s, mode='registered') for s in w['scripts']]
    return out


def resource_selftest():
    """A resource PWAD more, with a map's marker or with a texture of the first item's WAD one unit taller, stops
    `mechanisms`: [(selftest, passed)]."""
    def pwad(name, lump, data):
        path = RUN.work / name
        path.write_bytes(struct.pack('<4sii', b'PWAD', 1, 12 + len(data)) + data + struct.pack('<ii8s', 12, len(data), lump))
        return path
    own = ROOT / mechanisms()[0].wads[0]
    data = own.read_bytes()
    count, at = struct.unpack_from('<ii', data, 4)
    pos, size, _ = next(l for l in struct.iter_unpack('<ii8s', data[at:at + 16 * count]) if l[2] == b'TEXTURE1')
    taller = bytearray(data[pos:pos + size])
    height = struct.unpack_from('<i', taller, 4)[0] + 14                         # maptexture_t.height (r_data.c)
    struct.pack_into('<h', taller, height, struct.unpack_from('<h', taller, height)[0] + 1)
    out = []
    for name, lump, body, want in (('map.wad', b'E1M1', b'', RESOURCE_MAP), ('taller.wad', b'TEXTURE1', bytes(taller),
                                    f'{own.relative_to(ROOT)}: {RESOURCE_TEXTURE}')):
        try: mechanisms([pwad(name, lump, body)]); why = None
        except SystemExit as e: why = str(e)
        out.append((f'a resource PWAD more with {lump.decode()}: refused ({why})', why == want))
    return out


# The variants of the Episode 2 generators run on the mechanism items: those that change an item's play and whose fault the
# port plants at the same place in the C, each on a selection of the items it changes (`solidpass`, `telemom`, `airfrict`,
# `slot1` and `faceshadow` change more). Three more change an item's play and are left out, because the port plants its fault
# in a narrower place that these items do not reach: `ceil` (floors/FLOORS2 at capture 130; the variant keeps every mobj's
# upward momentum at a ceiling, p_mobj.c:331-332, the port's fault a flying skull's), `berclamp` (weapons/SAW1 at 46; the
# variant takes P_GiveBody's early return from every caller, p_inter.c:233-234, the port's fault from the berserk pack) and
# `drpun` (doors/DOORS1 at 542; the variant drops the player's reversal of any door, p_doors.c:433, the port's fault of a
# ceiling reused as a door). The Episode 2 items catch those three.
MECHANISM_VARIANTS = {
    'slot1': ['floors/FLOORS1', 'plats/PLATS1'], 'plat20up': ['plats/PLATS2'], 'ownsec': ['stairs/STAIRS1'],
    'zbelow': ['stairs/STAIRS1'], 'sawthrust': ['weapons/SAW1', 'sawbite/SAWBITE'], 'headsky': ['weapons/ROCKET1'],
    'solidpass': ['weapons/ROCKDIE', 'items/TARGET1', 'tfrag/TFRAG1', 'baron/BARON1'], 'cellclip': ['items/ITEMS1'],
    'packcell': ['items/ITEMS1'], 'faceshadow': ['items/INVIS1', 'spectre/SPECT2', 'infight/BINF1'],
    'deathturn': ['spectre/SPECTD'], 'airfrict': ['bvb/BVB1'], 'bossnone': ['boss8/BOSS1', 'boss8/BOSS2'],
    'bosscorpse': ['boss8/BOSS1'], 'bossswap': ['boss8/BOSS1'],
    'telemom': ['tele/TELE1', 'telemove/TSPLIT', 'slideb/SLIDEB', 'slidec/SLIDEC', 'tele2x/TELE2X', 'skill/SKILL3']}


def mechanism_variants():
    tables = (G.VARIANTS, wire30_goldens.NEW_VARIANTS, wire31_goldens.NEW_VARIANTS, wire32_goldens.NEW_VARIANTS,
              shadow_bite_goldens.VARIANTS)
    return {v: (next(t[v][0] for t in tables if v in t), ids, ()) for v, ids in MECHANISM_VARIANTS.items()}


def secret_wad(path):
    """rbx.wad with every linedef special 52 of E1M1 made 124 (maplinedef_t, 14 bytes, special at 6; doomdata.h)."""
    b = bytearray((ROOT / 'tests/reference/m6a_wads/rbx.wad').read_bytes())
    count, at = struct.unpack_from('<ii', b, 4)
    lumps = [struct.unpack_from('<ii8s', b, at + 16 * k) for k in range(count)]
    m = next(k for k, l in enumerate(lumps) if l[2].rstrip(b'\0') == b'E1M1')
    pos, size, name = lumps[m + 2]
    assert name == b'LINEDEFS'
    exits = [q for q in range(pos, pos + size, 14) if struct.unpack_from('<h', b, q + 6)[0] == 52]
    for q in exits: struct.pack_into('<h', b, q + 6, 124)
    assert exits
    path.write_bytes(b)


def variants():
    """{variant: ({genuine file: [(old, new)]}, [item ids], the ids on which it equals the genuine run)}."""
    if RUN.set == 'mechanisms': return mechanism_variants()
    if RUN.set == 'skills': return {}
    out = {f'baby_{n}': ({'p_inter.c': reps}, [f'baby/{i}' for i in ids], ()) for n, (reps, ids) in wire28_goldens.VARIANTS.items()}
    for n, (reps, ids, _what) in m6b_goldens.VARIANTS.items():      # pause_st and pause_hu change no dump
        if n not in ('pause_st', 'pause_hu'): out[n] = (reps, [f'nightmare/{i}' for i in ids], ())
    out['sweep'] = (wire29_stale.SWEEP, [f'freed/{i}' for i in wire29_stale.ITEMS if i[:4] in ('BARR', 'MISS')], ())
    out['wrapzero'] = (wire29_wrap.WRAPZERO, ['overshoot/WRAP'], ())
    out['saturate'] = (wire29_wrap.SATURATE, ['overshoot/STEPREAD'], ['overshoot/STEPREAD'])
    f, marker, fault = overshoot_goldens.FAULT
    out['reachbound'] = ({f: [(marker, fault + marker)]}, ['overshoot/SLIDE', 'overshoot/WRAP'], ['overshoot/WRAP'])
    out['nocap'] = ({'p_inter.c': [(audit1_cap.CAP_OLD, audit1_cap.CAP_NEW)]},
                    [f'cap/{i}' for i in audit1_cap.ITEMS] + ['baby/BITE2'], ())
    return out


# ------------------------------------------------------------------ runs -----------------------------------
def files(it):
    return [RUN.work / w if w == SECRET_WAD else ROOT / w for w in it.wads]


def run(binary, it, tag, runner='e2', extra=()):
    """One runner process: dict(code, stdout, stderr, marker, names, digests, later, dumps, witness, the streams)."""
    out = RUN.work / 'runs' / it.id.replace('/', '_') / tag
    if out.exists(): shutil.rmtree(out)
    (out / 'dumps').mkdir(parents=True)
    wads = files(it) + [ROOT / w for w in m6b_wad.SHARED if RUN.set == 'mechanisms' and STREAMS[runner]]
    cmd = [str(binary), *[x for w in [*wads, ROOT / it.lmp] for x in ('--wad', str(w))], '--demo', it.lump,
           '--out', str(out / 'dumps'), *extra]
    if STREAMS[runner]:
        cmd += ['--game-mode', it.mode, *[x for k, v in G.M5C.RECOMMENDED.items() for x in (k, v)],
                '--render', 'none', *[x for s in STREAMS[runner] for x in (f'--{s}-out', str(out / f'{s}.txt'))]]
    witness = out / 'witness.txt'              # written by the witness build only
    p = subprocess.run(cmd, capture_output=True, text=True, env=dict(G.ENV, WIRE27_WITNESS=str(witness)), timeout=900)
    names = sorted(n for n in os.listdir(out / 'dumps') if n.startswith('tic_'))
    if (out / 'dumps/load.txt').exists(): names.insert(0, 'load.txt')
    return dict(code=p.returncode, stdout=p.stdout, stderr=p.stderr, marker=' end=marker ' in p.stdout, names=names,
                digests=[sha((out / 'dumps' / n).read_bytes()) for n in names], dumps=out / 'dumps',
                witness=witness.read_text() if witness.exists() else '',
                later={q.name: sha(q.read_bytes()) for q in sorted((out / 'dumps').glob('later_*.txt'))},
                **{s: (out / f'{s}.txt').read_text() if (out / f'{s}.txt').exists() else '' for s in STREAMS['e2']})


def same_play(it, own, r):
    """What differs between the item's own runner and the Episode 2 runner (module text), or None."""
    if ' end=reborn ' in own['stdout']:       # the runner's end: the Episode 2 runner reloads the level at that session tic
        n = len(own['names'])
        if [l['tic'] for l in S6.rows(r['session'], 'L')][1:] != [n - 1]: return 'the rebirth'
        r = dict(r, names=r['names'][:n], digests=r['digests'][:n])
    if own['code'] != r['code']: return f'exit {own["code"]} and {r["code"]}'
    if own['names'] != r['names']: return f'{len(own["names"])} and {len(r["names"])} captures'
    k = G.first_diff(own['digests'], r['digests'])
    if k is not None: return f'capture {k}'
    for s in STREAMS[it.runner]:
        k = G.first_diff(G.body(own[s]).splitlines(), G.body(r[s]).splitlines())
        if k is not None: return f'{s} row {k + 1}'
    return None


def committed(it, own):
    """Stops unless the own runner's session rows are the committed stream's, where the item has one (read-only)."""
    paths = [ROOT / 'tests/reference' / d / f'{it.name}.session' for d in COMMITTED.get(it.family, ())]
    paths = [q for q in paths if q.exists()]
    if not paths and it.family in COMMITTED and it.name != 'PROBE124': sys.exit(f'{it.id}: no committed session stream')
    for q in paths:
        k = G.first_diff(G.body(own['session']).splitlines(), G.body(q.read_text()).splitlines())
        if k is not None: sys.exit(f'{it.id}: the own runner and {q.relative_to(ROOT)} differ at row {k + 1}')


def stops(it, runs):
    """The U rows of an item's three runs; a run that is neither clean nor a declared stop is fatal."""
    s, out = runs['strict'], []
    if s['code']:
        text = [l for l in (s['stdout'] + s['stderr']).splitlines() if l.startswith('Error: ') or 'W_GetNumForName' in l]
        if not text: sys.exit(f'{it.id}: exit {s["code"]}: {s["stderr"][-300:]}')
        out.append(('all', 'I_Error', text[0].removeprefix('Error: ').strip(), len(s['names'])))
    elif wire29_stale.STOP in s['stdout'] and ' end=refused ' in s['stdout']:
        out.append(('all', 'witness', 'AttackerRemoved', len(s['names'])))
    elif not G.clean(s): sys.exit(f'{it.id}: the strict run is not clean: {s["stderr"][-300:]}')
    for b in BUILDS[1:]:
        r = runs[b]
        found = {(f'{m["file"]}:{m["line"]}', m['msg']) for m in G.W27.UB.finditer(r['stderr'])}
        if found:
            (site, msg), n = min(found), len(r['digests'])
            if len(found) != 1 or site not in SITES or r['digests'] != s['digests'][:n]: sys.exit(f'{it.id}: {b}: {found}')
            out.append((b, site, msg, n))
        elif 'AddressSanitizer' in r['stderr'] or any(r[k] != s[k] for k in ('code', 'digests', 'later', *STREAMS['e2'])):
            sys.exit(f'{it.id}: the {b} run differs from the strict run: {r["stderr"][-300:]}')
    return out


# ------------------------------------------------------------------ projection -----------------------------
def digest(fields):
    body, _ = K.stripped(E.VERSION, fields)
    return sha(body + S6.framed([(p, v) for p, v in fields if p.startswith('events.sounds.')]))


def slots(text):
    """The active ceiling and plat slots of every dump, in the order the dumps were written (wire30_goldens.py)."""
    out, cur = [], {'AC': {}, 'AP': {}}
    for f in (l.split(',') for l in text.splitlines()):
        if f[0] in cur: cur[f[0]][int(f[2])] = int(f[3])
        elif f[0] == 'D': out.append(cur); cur = {'AC': {}, 'AP': {}}
    return out


def ending(r, names):
    """How a level ends: `demo` (the demo's last tic, or the run's stop), `exit` or `secret` (gameaction 6,
    ga_completed), `reborn` (playerstate 2, PST_REBORN), from the session rows of its last tic."""
    if names[-1][:4] != 'tic_': return 'demo'
    t = int(names[-1][4:9])
    g, c = (next(x for x in S6.rows(r['session'], kind) if x['tic'] == t) for kind in 'GC')
    return ('secret' if g['secretexit'] else 'exit') if g['gameaction'] == 6 else 'reborn' if c['playerstate'] == 2 else 'demo'


def load_sound(it, fields, record):
    """A capture of a later level before its first tic with the load's sound call pending. P_SetupPsprites brings a carried
    chainsaw up and starts sfx_sawup inside P_SetupLevel (p_pspr.c:145-146, 831-842): the record is in
    events.sounds.pending, and with it the call's own event in events.pending (tag 12, sub-tag 3, the actor, the sound)."""
    lists = {'events.pending.': b'\x0c\x03\x01' + record[4:16] + record[1:3], 'events.sounds.pending.': record}
    out, found = [], 0
    for path, value in fields:
        entry = lists.get(path.removesuffix('count')) if path.endswith('.count') else None
        if entry is None: out.append((path, value)); continue
        if value != bytes(8): sys.exit(f'{it.id}: the encoder already wrote {path}')
        out += [(path, struct.pack('<Q', 1)), (path.removesuffix('count') + '0', entry)]; found += 1
    if found != 2: sys.exit(f'{it.id}: {found} pending lists in a load\'s capture')
    return out


def levels(it, r, perturb=None, emit=None, add_sound=True, altered=False):
    """Every level of a run over DSIM49. A later level starts carried from the last session row before its load
    (wi_stuff.c:1470-1498 wrote its latches) or, when that row's player is not alive, reborn (p_user.c:227-228 or
    g_game.c:479-480, then p_mobj.c:659-660). A level paused from its load tic on holds its load's state until its first
    tic, whose sound rows then begin with the load's. `perturb` (level, capture, function of the dump) alters one dump in
    memory; without `add_sound` the load's captures stay as the encoder writes them (the self-test); only the level of an
    `altered` engine may stay paused to its end, with no first tic to hold the load's record."""
    loads, wads = S6.rows(r['session'], 'L'), files(it)
    order = [['load.txt'] if 'load.txt' in r['names'] else []] + [[f'later_{l["tic"]:05}.txt'] for l in loads[1:]]
    for n in r['names'][1:]:
        order[max(i for i, l in enumerate(loads) if i == 0 or int(n[4:9]) >= l['tic'])].append(n)
    order = [o for o in order if o and (r['dumps'] / o[0]).exists()]
    marks = slots(r['w30'])
    # An I_Error leaves the observer's stream unwritten: its items hold no mover, and the encoder refuses one without a slot
    if not marks and r['code']: marks = [{'AC': {}, 'AP': {}}] * sum(map(len, order))
    if len(marks) != sum(map(len, order)): sys.exit(f'{it.id}: {len(marks)} observer rows, {sum(map(len, order))} dumps')
    data = (ROOT / it.lmp).read_bytes()
    lumps, textures = ST.extra_lumps(dict(wads=wads, lmp_path=ROOT / it.lmp)), E30.texture_heights([str(w) for w in wads])
    stream, out, last = M5S.SoundStream(text=r['sound']), [], None
    for k, (l, names) in enumerate(zip(loads, order)):
        dumps = [L.Dump(str(r['dumps'] / n)) for n in names]
        if k == 0: kind, p = 'new', dict(S6.fresh(0))
        else:
            c = next(x for x in S6.rows(r['session'], 'C') if x['tic'] == l['tic'] - 1)
            kind = 'reborn' if c['playerstate'] else 'carried'
            p = S6.fresh(l['prndindex_before']) if c['playerstate'] else S6.carried_from(c, l['prndindex_before'])
            if kind == 'carried': p.update({f: ST.p_row(last)[col] for f, col in ST.UNRECORDED.items()})
            if any(ST.p_row(dumps[0])[col] != p[f] for f, col in ST.UNRECORDED.items()):
                sys.exit(f'{it.id}: the load dump of level {k} does not hold the {kind} bob and psprites')
            first = min(s for s, _ in dumps[0].serials.values())
            dumps = [ST.drop_previous(d, first) for d in dumps]
        stale = ST.StaleAttacker(kind, last.raw_attacker if last else None)
        dumps = [stale.apply(d) for d in dumps]
        T, saws, sounds = max(l['tic'], 0), 0, ST.Shifted(stream, max(l['tic'], 0))
        if k:
            saws, held = S6.start_from_rows(r['session'], r['sound'], k, str(wads[0]))[3], sum(d.tic == 0 for d in dumps[1:])
            if held: sounds = wire29_pause.Headed(sounds, held, stream.rows(T)[:saws])
        if perturb and perturb[0] == k: perturb[2](dumps[perturb[1]])
        proj = E.Projector(L.MapData(str(wads[0]), f'E1M{l["map"]}', lumps), min(data[1], 4), l['map'],   # g_game.c:1379-1380
                           sounds, (kind, p), data[5], data[6], textures, {}, it.mode, episode=1)
        caps, maps, waiting, record, held = [], None, [], None, 0
        for j, d in enumerate(dumps):
            proj.slots = {d.h['tic']: marks.pop(0)}     # by dump: a later load's and its first tic's have one session tic
            fields, _ = proj.step(d, dumps[j + 1] if j + 1 < len(dumps) else None)
            here = [x for x in fields if x[0].startswith('map.')]
            maps = maps or here
            if here != maps: sys.exit(f'{it.id}: the map fields of level {k} change at capture {j}')
            if j == 0: record = dict(fields).get('level.start.sounds.0')
            if j == 0 and saws != (record is not None): sys.exit(f'{it.id}: {saws} sfx_sawup rows at load {k}, record {record}')
            waiting.append(fields)
            if record is not None:                  # the load's captures wait for the first tic, which holds the record too
                if d.tic == 0 and j + 1 < len(dumps): continue
                if not (altered and d.tic == 0) and (d.tic != 1 or dict(fields).get('events.sounds.last.0') != record):
                    sys.exit(f'{it.id}: the first tic of level {k} does not begin with the load\'s sound record')
                held = len(waiting) - (d.tic == 1)
                if add_sound: waiting[:held] = [load_sound(it, f, record) for f in waiting[:held]]
                record = None
            for f in waiting:
                if emit:
                    (emit / it.id).mkdir(parents=True, exist_ok=True)
                    (emit / it.id / f'{k}_{len(caps):05d}.bin').write_bytes(L.encode(f, E.VERSION))
                caps.append(digest(f))
            waiting = []
        last = dumps[-1]
        out.append(dict(map=l['map'], tic=max(l['tic'], 0), gametic=S6.start_gametic(r['session'], k), kind=kind, start=p,
                        end=ending(r, names), captures=caps, mapg=sha(S6.framed(maps)), held=held, stale=stale.fired))
    return out


def differences(a, b):
    """[(level, capture)] at which two projections of one item differ (a missing capture differs)."""
    out = []
    for k in range(max(len(a), len(b))):
        x, y = (v[k]['captures'] if k < len(v) else [] for v in (a, b))
        out += [(k, j) for j in range(max(len(x), len(y))) if j >= len(x) or j >= len(y) or x[j] != y[j]]
    return out


# ------------------------------------------------------------------ one item --------------------------------
def observer(it, s, tag):
    """A run of an observer build, whose dumps must be the strict ones."""
    r = run(RUN.bins[tag], it, tag)
    if r['digests'] != s['digests']: sys.exit(f'{it.id}: the {tag} build changed the run')
    return r


def observed(it, s):
    """The T and O rows of the observer's run: the first read of a freed corpse by P_DeathThink (p_user.c:200-205), A_Chase
    (p_enemy.c:704-705), PIT_CheckThing (p_map.c:298-301) or P_DamageMobj (p_inter.c:806-809), the reads of one removed
    but not yet freed, A_BossDeath's EV_DoFloor results (p_enemy.c:1730-1733) and the block cells outside the map a
    missile tests (p_maputl.c:481-487, 520-526)."""
    rows = wire29_stale.observed(observer(it, s, 'observer'))
    reads = [x for x in rows if x[0] == 'read']
    freed = [x for x in reads if x[4] == '1']
    pins = [(0, int(freed[0][2]), f'{freed[0][1]} read freed')] if freed else []
    if it.family == 'freed': return pins, list(wire29_stale.facts(it.name, s, rows).items())
    facts = [('pending_reads', len(reads) - len(freed)), ('freed_reads', len(freed)),
             ('boss_floors', [f'{x[1]}:{x[2]}' for x in rows if x[0] == 'boss']),
             ('cells_outside', sum(x[0] == 'oob' for x in rows))]
    return pins, [f for f in facts if f[1]]


def walked(it, s):
    """The O rows of an `overshoot` item: each int overflow of the block walk's step sums and each later test of one
    (wire29_wrap.OBSERVER's columns) and, for overshoot_wad's items, the slide walk past its end cell with its line
    intercepts (line:frac)."""
    text = observer(it, s, 'steps')['stderr']
    rows = lambda kind: [' '.join(l.split(',')[2:]) for l in text.splitlines() if l.startswith(f'W29,{kind},')]
    out = [('step_overflows', ';'.join(rows('step')) or '-'), ('step_reads', ';'.join(rows('read')) or '-')]
    if it.name not in overshoot_wad.ITEMS: return out
    seen = overshoot_goldens.walks(observer(it, s, 'walk')['stderr'])[0]
    w = overshoot_goldens.overshoot(seen, dict(name=it.name, tic=overshoot_wad.ITEMS[it.name][5]))
    return out + [('overshoot_tic', w['tic']), ('overshoot_trace', list(w['trace'])),
                  ('overshoot_lines', [f'{line}:{frac}' for line, frac in w['lines']] or '-')]


def intercepts(it, own):
    """The W rows of an item of the M6a runner: the witness build's calls, its play the item's own."""
    r = run(RUN.bins['witness'], it, 'witness', it.runner)
    differs = same_play(it, own, r)
    if differs: sys.exit(f'{it.id}: the witness build changed the run: {differs}')
    paths, level = files(it), S6.rows(own['session'], 'L')[0]['map']
    counts = G.W27.witness_facts(dict(name=it.name, map=level, wads=paths, lmp_path=ROOT / it.lmp), r['witness'])['counts']
    return [f'W,{it.id},{caller},{cls},{n}' for (caller, cls), n in sorted(counts.items())]


def capped(it, s, alt, k):
    """The O row of the blow the sector-11 cap stops (p_inter.c:836-842), in the tic before capture `k`, where the player
    of the engine without the cap is dead: its session tic, the health before it (1 after it) and its attacker."""
    hit = [h for h in audit1_cap.blows([L.Dump(str(s['dumps'] / n)) for n in s['names']]) if h[0] == k - 1]
    dead = L.Dump(str(alt['dumps'] / alt['names'][k])).players[0]['health'] <= 0
    if len(hit) != 1 or hit[0][2] != 1 or not dead: sys.exit(f'{it.id}: no capped blow in tic {k - 1}: {hit}, dead {dead}')
    return 'capped_blow', [hit[0][0], hit[0][1], hit[0][3]]


def refused(it, s):
    """The T rows of a mechanism item: the manifest's refusal, its event found again in the strict dumps (a plat turns down
    at the event and moves down in the next tic), or its overrun probe, run on the address build."""
    rust, probe = it.row['rust'], it.row.get('overrun_probe')
    if probe:
        longer = SimpleNamespace(**{**vars(it), 'lmp': probe['lmp'], 'lump': Path(probe['lmp']).stem})
        r = run(RUN.bins['address'], longer, 'probe')
        if not r['code'] or probe['report'] not in r['stderr'] or r['digests'] != s['digests'] \
                or probe['last_dump'] + 1 != rust['tic']:
            sys.exit(f'{it.id}: the overrun probe did not stop at {probe["report"]} after the item\'s captures')
        return [(0, rust['tic'], 'a ninth spechit entry')]
    if not isinstance(rust, dict) or rust['refuse'] == 'PlayerReborn': return []
    labels = {x['label']: k for k, x in enumerate(m4a_wad.MAPS[it.family]().sectors)}
    at = m4a_reference.event_tic(m4a_reference.Dumps(str(s['dumps'])), rust['event'], labels)
    if at != rust['tic']: sys.exit(f'{it.id}: {rust["event"]} at {at}, not {rust["tic"]}')
    if ' PL ' in rust['event']: return [(0, at + 1, 'the first down step of a blocked plat')]
    return [(0, at, 'a blocked stair step')]


def inputs(it, s):
    """The D row: the input files' digests and the `gameskill` of every dump of the run, the demo header's."""
    data = (ROOT / it.lmp).read_bytes()
    skills = {L.Dump(str(q)).h['gameskill'] for q in s['dumps'].iterdir() if q.name.startswith(('load', 'later_', 'tic_'))}
    if skills - {min(data[1], 4)}: sys.exit(f'{it.id}: gameskill {skills}, demo skill {data[1]}')
    return f"D,{it.id},{sha(data)},{min(data[1], 4) if skills else '-'},{';'.join(sha(f.read_bytes()) for f in files(it))}"


def record(it):
    """(id, the item's rows, [(selftest, passed)], a line to print)."""
    runs = {b: run(RUN.bins[b], it, b) for b in BUILDS}
    s = runs['strict']
    own = run(RUN.bins[it.runner], it, 'own', it.runner)
    differs = same_play(it, own, s)
    if differs: sys.exit(f'{it.id}: the {it.runner} runner and the Episode 2 runner differ: {differs}')
    ends, lv, pins, facts, tests = stops(it, runs), levels(it, s, emit=RUN.emit), [], [], []
    if RUN.set == 'mechanisms': pins = refused(it, s)
    committed(it, own)
    if it.family in ('nightmare', 'pause', 'freed'): pins, facts = observed(it, s)
    if it.family == 'overshoot': facts = walked(it, s)
    witnessed = intercepts(it, own) if it.family in ('intercept', 'overshoot') and it.runner == 'm6a' else []
    fired = [(k, v['tic']) for k, v in enumerate(lv) if v['stale']]
    want = [l.split(',')[2:] for l in ST.STALE.read_text().splitlines() if l.startswith(f'A,{it.name},')]
    if it.family == 'session' and [[str(x) for x in f] for f in fired] != want: sys.exit(f'{it.id}: stale attacker at {fired}')
    facts += [('stale_attacker_cleared', [f'{k}:{t}' for k, t in fired])] if fired else []
    if it.id == 'baby/ESCAPE':
        at = wire28_goldens.room_facts([L.Dump(str(s['dumps'] / n)) for n in s['names']])['escape']['tic']
        pins = [(0, at, 'a body leaves the room')]
    data = (ROOT / it.lmp).read_bytes()
    rows = [f"I,{it.id},{it.runner},{(len(data) - 14) // 4},{len(s['names'])},{sha(''.join(s['digests']))},{';'.join(it.wads)},{it.lmp}", inputs(it, s)]
    for k, v in enumerate(lv):
        p, caps = v['start'], v['captures']
        rows.append(f"L,{it.id},{k},{v['map']},{v['tic']},{v['gametic']},{v['kind']},{p['p_random']},{p['attack_down']},"
                    f"{p['use_down']},{v['end']},{len(caps)},{v['mapg']},{sha(b''.join(bytes.fromhex(c) for c in caps))}")
        rows += [f"C,{it.id},{k},{j},{','.join(caps[j:j + PER_ROW])}" for j in range(0, len(caps), PER_ROW)]
    for v, (_reps, ids, equal) in variants().items():
        if it.id not in ids: continue
        altered = run(RUN.bins[v], it, v)
        try: alt = levels(it, altered, altered=True)
        except L.ProjectionError as e: rows.append(f'V,{v},{it.id},0,{e.tic},refused'); continue
        d = differences(lv, alt)
        if bool(d) != (it.id not in equal): sys.exit(f'variant {v}: {it.id} differs at {d[:3]}')
        k, j = d[0] if d else ('-', '-')
        there = alt[k]['captures'][j:j + 1] if d and k < len(alt) else []        # none: the altered run ended before
        rows.append(f"V,{v},{it.id},{k},{j}," + (there[0] if there else '-'))
        if v == 'nocap': facts.append(capped(it, s, altered, j))
    if RUN.selftest and it.id == 'session/CHAIN': tests += sound_selftest(it, s, lv)
    if RUN.selftest and it.id in ('session/CHAIN', 'tele/TELE1', 'skills/SKILL0'):
        def strength(d): d.players[0]['pw1'] = 1
        k = len(lv) - 1 and 1
        d = differences(lv, levels(it, s, (k, 0, strength)))
        tests.append((f'strength 1 in load {k} of {it.id}: digests changed at (level, capture) {d}', d == [(k, 0)]))
        alt = run(RUN.bins['strict'], it, 'draw', extra=['--selftest-extra-draw', '20'])
        d, what = differences(lv, levels(it, alt)), same_play(it, s, alt)
        tests.append((f'one more P_Random draw before session tic 20 of {it.id}: the runs differ at {what}, the digests from '
                      f'{d[0]}', (what, d[0]) == ('capture 21', (0, 21))))
    rows += [f'U,{it.id},{b},{at},{msg.replace(",", ";")},{n}' for b, at, msg, n in ends]
    rows += [f'T,{it.id},{k},{t},{what}' for k, t, what in pins] + witnessed
    rows += [f'O,{it.id},{what},{" ".join(map(str, v)) if isinstance(v, list) else v}' for what, v in facts]
    shutil.rmtree(RUN.work / 'runs' / it.id.replace('/', '_'))
    return it.id, rows, tests, f"{it.id}: {' '.join(str(len(v['captures'])) + ' ' + v['end'] for v in lv)}" + ''.join(
        f'; {b} {at} after {n}' for b, at, _m, n in ends) + ''.join(f'; T {t} {what}' for _k, t, what in pins)


def sound_selftest(it, s, lv):
    """The load's sound record can be missed (module text): [(selftest, passed)]."""
    want = [(k, j) for k, v in enumerate(lv) for j in range(v['held'])]
    d = differences(lv, levels(it, s, add_sound=False))
    tests = [(f'the load records of {it.id} left out: digests changed at (level, capture) {d}', bool(want) and d == want)]
    tic = next(v['tic'] for v in lv if v['held'])
    row = next(l for l in s['sound'].splitlines() if l.startswith(f'S,{tic},') and f',{S6.SFX_SAWUP},' in l)
    other = row.replace(f',{S6.SFX_SAWUP},', f',{S6.SFX_SAWUP + 1},', 1)
    try: levels(it, dict(s, sound=s['sound'].replace(row, other, 1))); why = None
    except SystemExit as e: why = str(e)
    tests.append((f'the sfx_sawup row of tic {tic} of {it.id} made another sound: refused ({why})', why is not None))
    return tests


def by_index(i): return record(items()[i])


HEAD = ['#generator,tools/reference/episode1_item_goldens.py: the genuine Episode 2 runner (strict build with the slot observer '
        'and the later loads\' dumps), the same play as the item\'s own M6a or M6b runner, and the independent DSIM49 encoder '
        'tools/reference/level_snapshot_wire33.py; never from Rust output',
        '#items,every item has captures but session/NOE1M2AT, whose first load ends in I_Error',
        '#tics,a session tic is the 0-based index of a G_Ticker; capture j of a level is its state after j session tics from its load',
        '#state,the state digest of episode2_items_state.txt; map: SHA-256 of the map.* fields of the level\'s capture 0, the same '
        'in each of its captures',
        '#columns,F,generated_file,sha256 (rbx.wad with every special 52 of E1M1 made 124)',
        '#columns,I,item,runner,tics,run_captures,dumps_sha256,wads,demo',
        '#columns,D,item,demo_sha256,gameskill (of every dump; - without one),wads_sha256',
        '#columns,L,item,level,map,load_tic,start_gametic,start,p_random,attack_down,use_down,end,captures,map_sha256,sequence_sha256',
        f'#columns,C,item,level,first_capture,state_sha256 of up to {PER_ROW} captures',
        '#columns,V,variant,item,level,first_differing_capture,variant_state_sha256',
        '#columns,U,item,build,site,message,captures_written (that build\'s run ended there; all: every build)',
        '#columns,T,item,level,refusal_tic (a session tic),fact',
        '#columns,W,item,caller,class,intercept_calls (P_InterceptVector, p_maputl.c:231-251; wire27_goldens.CLASSES)',
        '#columns,O,item,fact,value (the facts of wire29_stale.py for a freed item; step_overflows: site gametic flags iteration '
        'dead; step_reads: site gametic flags iteration sum cell; capped_blow: session tic, health before it, attacker)']


MECHANISM_HEAD = [HEAD[0].replace('goldens.py', 'goldens.py --set mechanisms', 1).replace('M6a or M6b', 'M4a or M4b'),
                  f"#resources,the PWADs the Episode 2 runner loads after the item's WAD: {';'.join(m6b_wad.SHARED)}",
                  *[h for h in HEAD[1:] if not h.startswith(('#items', '#columns,F', '#columns,W', '#columns,O'))]]
SKILLS_HEAD = [HEAD[0].replace('goldens.py', 'goldens.py --set skills', 1).replace('M6a or M6b', 'M6a'),
               *[h for h in HEAD[1:] if not h.startswith(('#items', '#columns,F', '#columns,V', '#columns,T', '#columns,W', '#columns,O'))]]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'episode1_items')
    ap.add_argument('--cc', default='cc'); ap.add_argument('--emit', type=Path); ap.add_argument('--only', nargs='+')
    ap.add_argument('--set', choices=SETS, default='items')
    a = ap.parse_args()
    RUN.set, (out, schema) = a.set, SETS[a.set]
    RUN.work, RUN.emit, RUN.selftest = a.work.resolve(), a.emit and a.emit.resolve(), a.selftest
    for d in (RUN.work, RUN.emit):
        if d and (d == ROOT or ROOT in d.parents): sys.exit('--work and --emit must lie outside the repository')
    RUN.work.mkdir(parents=True, exist_ok=True)
    secret_wad(RUN.work / SECRET_WAD)
    todo = [i for i, it in enumerate(items()) if not a.only or it.id in a.only]
    RUN.bins = {b: CARRY.build(RUN.work, a.cc, b) for b in BUILDS}
    own = {'m4a': m4a_build, 'm4b': m4b_build, 'm6a': G.W27, 'm6b': m6b_build}
    with contextlib.redirect_stdout(io.StringIO()):
        for name in {it.runner for it in items()}: RUN.bins[name] = own[name].build('strict', RUN.work / name, a.cc)
    wanted = {items()[i].id for i in todo}
    walk = {'p_maputl.c': wire29_wrap.OBSERVER['p_maputl.c'][:1]          # the declarations, then the walk's rows
            + [(m, add + m) for f, m, add in overshoot_goldens.OBSERVE if f == 'p_maputl.c']}
    observers = {'observer': (wire29_stale.OBSERVER, wanted, ()), 'steps': (wire29_wrap.OBSERVER, wanted, ()),
                 'walk': (walk, wanted, ())} if a.set == 'items' else {}
    if a.set == 'items':
        with contextlib.redirect_stdout(io.StringIO()): RUN.bins['witness'] = G.W27.build('witness', RUN.work / 'm6a', a.cc)
    for v, (reps, ids, _equal) in {**variants(), **observers}.items():
        if wanted & set(ids): RUN.bins[v] = B.variant(v, reps, RUN.work / 'build', a.cc)
    rows, tests = [f'F,{SECRET_WAD},{sha((RUN.work / SECRET_WAD).read_bytes())}'] if a.set == 'items' else [], []
    with ProcessPoolExecutor(2, mp_context=multiprocessing.get_context('fork')) as pool:     # two C runs at a time
        for _id, more, t, line in pool.map(by_index, todo):
            rows += more; tests += t
            print(line, flush=True)
    if a.selftest and a.set == 'mechanisms': tests += resource_selftest()
    for what, ok in tests: print(f'selftest {"pass" if ok else "FAIL"}: {what}')
    if a.selftest and not (tests and all(ok for _w, ok in tests)): return 1
    if a.only: return 0
    text = '\n'.join([f'#schema,{schema}', *{'items': HEAD, 'mechanisms': MECHANISM_HEAD, 'skills': SKILLS_HEAD}[a.set], *rows]) + '\n'
    if not a.check: out.write_text(text)
    same = out.exists() and out.read_text() == text
    n = sum(int(r.split(',')[11]) for r in rows if r.startswith('L,'))
    print(f'{out.relative_to(ROOT)} {"differs from the regenerated text" if not same else "matches" if a.check else "written"} '
          f'({len(todo)} items, {n} captures)')
    return int(not same)


if __name__ == '__main__':
    sys.exit(main())
