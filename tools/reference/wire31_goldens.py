#!/usr/bin/env python3
"""The Episode 2 thing items in the genuine engine, projected to DSIM47. Expected values come from the
genuine linuxdoom-1.10 runner and the independent DSIM47 encoder level_snapshot_wire31.py, never from Rust output.

The runner is wire 30's: the Episode 2 runner with its slot observer (tools/reference/wire30_goldens.py, imported
read-only: build, run, pinned, game_mode), whose dump files are written exactly as e2's; each run's dump set digest,
tics and captures must equal the item's I row in the frozen tests/reference/e2_genuine.txt. DSIM47 needs no field the
e2 dumps lack (the fixed colour map is the P row's `fixedcolormap`), so no side stream is added. Inputs are
tools/reference/e2_wad.py's generated files (read-only), written under --work.

Items: the 13 Phase 1 items of wire 31's scope (docs/M7A_REFERENCE_INVESTIGATION.md section 8.1, "Plasma rifle and
cells" and "Keys, powers and decorations"), then the NEW items of tools/reference/wire31_wad.py (step 2: the rifle fired
dry, a cell and a second rifle from 0 cells, keys 2 and 6, in registered and retail), registered in e2_wad's tables in
memory (wire31_wad.install); step 3 adds KEYLOCK and KEYRED (the skull keys at the locks), step 4 BERTOGL, BERMID,
BERMIDR, INVHIT and BERDIE (berserk and invulnerability), step 5 HANGFALL, HANGLOW, HANGCRSH, HANGSHOT, TELEHANG and
ALL27 (the decorations), step 7 P20B, P20R and P22B (plats 20 and 22 blocked, decision J14, with T rows), the review fixes PLASDIE
(a death with the plasma rifle ready), the mutation step VISDIE (the light visor taken in the tic of death), the closing
fixes CHGDIE (that rifle death during a change to the pistol). A NEW item
has no e2_genuine.txt row: it runs in the strict, overflow and address builds
(each with wire 30's observer), whose dumps and streams must be identical and clean; its variants are NEW_VARIANTS
(place `w31`), each of which must differ over DSIM47. Each run's captures (the load dump and every session tic) are projected
by the DSIM47 encoder. V rows: every e2_genuine.txt V row of these items, its variant rebuilt (e2_build.variant over
the observer's strict build) and projected; a variant e2 caught at a capture must first differ over DSIM47 at that
same capture, and one e2 caught in the frames only (`keybox`: st_stuff.c, presentation) must equal the genuine run
at every capture ('-'), else the tool fails.

A library: tools/reference/episode2_item_goldens.py plays these items and holds their goldens, over DSIM49."""
import hashlib, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E30  # noqa: E402  (read-only: texture_heights)
import level_snapshot_wire31 as E    # noqa: E402
import level_compare as K            # noqa: E402
import m6a_state as ST               # noqa: E402  (read-only: Shifted, extra_lumps)
import e2_build as B                 # noqa: E402  (read-only)
import e2_goldens as G               # noqa: E402  (read-only: clean, VARIANTS)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, pinned, game_mode)
import wire31_wad as W31             # noqa: E402

ITEMS = ['PLASFIRE', 'PLASOUT', 'PLASKEY', 'CELLS2', 'CELLS4', 'CELLS0', 'KEYSKULL', 'KEYBOTH', 'INVUL', 'BERSERK',
         'HANGING', 'HANGDOOR', 'DEADSOUL']
NEW = list(W31.ITEMS)
# Variants of the NEW items (e2_goldens.v's exact-once replacements in the genuine text; e2_goldens is not edited).
NEW_VARIANTS = {
    'nodown': G.v('p_pspr.c', 235, 'P_SetPsprite (player,', 'if (0) P_SetPsprite (player,', ['PLASDRY'],
                  'P_CheckAmmo does not set the down state'),
    'cellsw': G.v('p_inter.c', 142, '|| player->readyweapon == wp_pistol)', '|| 0)', ['PLASDRY'],
                  'P_GiveAmmo\'s cell switch from the fist only'),
    'gaveammo': G.v('p_inter.c', 219, 'return (gaveweapon || gaveammo);', 'return gaveweapon;', ['PLASDRY'],
                    'P_GiveWeapon refuses a weapon already owned whatever ammunition it gave'),
    'packcell': G.v('p_inter.c', 597, 'P_GiveAmmo (player, i, 1);', 'if (i != am_cell) P_GiveAmmo (player, i, 1);',
                    ['PLASPACK'], 'the backpack gives no cells'),
    'skull27': G.v('p_doors.c', 390, '!player->cards[it_yellowskull])', '!player->cards[it_yellowcard])', ['KEYLOCK'],
                   'the yellow lock tests the card twice (no skull)'),
    'skull28': G.v('p_doors.c', 403, '!player->cards[it_redskull])', '!player->cards[it_redcard])', ['KEYLOCK', 'KEYRED'],
                   'the red lock tests the card twice (no skull)'),
    # Two exact-once replacements in one build: the blue and the red skull assign their message when already held.
    'heldskull': ({'p_inter.c': [G.at('p_inter.c', n, f'if (!player->cards[it_{c}skull])', 'if (1)')
                                 for n, c in ((446, 'blue'), (462, 'red'))]}, ['KEYLOCK', 'KEYRED'],
                  'p_inter.c:446, 462: a skull already held assigns its message'),
    'strtoggle': G.v('p_user.c', 293, '&& player->powers[pw_strength]))', '&& 0))', ['BERTOGL'],
                     'key 1 ignores strength: always the chainsaw once owned'),
    'berfist': G.v('p_inter.c', 499, 'if (player->readyweapon != wp_fist)', 'if (1)', ['BERMID', 'BERMIDR'],
                   'berserk makes the fist pending even when it is ready'),
    'bermid': G.v('p_inter.c', 499, 'if (player->readyweapon != wp_fist)',
                  'if (player->readyweapon != wp_fist && player->pendingweapon == wp_nochange)', ['BERMID', 'BERMIDR'],
                  'berserk leaves a weapon change under way alone'),
    'invthrust': G.v('p_inter.c', 806, 'if (inflictor',
                     'if (inflictor && !(target->player && target->player->powers[pw_invulnerability])', ['INVHIT'],
                     'an invulnerable player is not pushed (no thrust, no fall-forward draw)'),
    'deadstr': G.v('p_user.c', 187, 'P_MovePsprites (player);',
                   'P_MovePsprites (player); if (player->powers[pw_strength]) player->powers[pw_strength]++;', ['BERDIE'],
                   'strength counts up while dead'),
    'deadmap': G.v('p_user.c', 187, 'P_MovePsprites (player);', 'P_MovePsprites (player); player->fixedcolormap = 0;',
                   ['BERDIE'], 'a dead player\'s colour map is cleared'),
    'deadcmap': G.v('p_user.c', 187, 'P_MovePsprites (player);',
                    'P_MovePsprites (player); if (player->powers[pw_infrared] > 4*32 || (player->powers[pw_infrared]&8)) '
                    'player->fixedcolormap = 1;', ['VISDIE'], 'a dead player\'s think lights the visor\'s colour map'),
    'zbelow': G.v('p_mobj.c', 428, '(mobj->z != mobj->floorz)', '(mobj->z > mobj->floorz)', ['HANGFALL', 'HANGCRSH'],
                  'P_ZMovement never runs for a thing below its floor'),
    'nopush': G.v('p_map.c', 550, 'if (thing->z+thing->height > thing->ceilingz)', 'if (0)', ['HANGFALL', 'HANGCRSH'],
                  'P_ThingHeightClip never pushes a thing off the floor down under the ceiling'),
    'spawnfit': G.v('p_mobj.c', 525, 'mobj->z = mobj->ceilingz - mobj->info->height;',
                    '{ mobj->z = mobj->ceilingz - mobj->info->height; if (mobj->z < mobj->floorz) mobj->z = mobj->floorz; }',
                    ['HANGLOW'], 'a ceiling spawn is kept above the floor'),
    'misspass': G.v('p_map.c', 319, 'return !(thing->flags & MF_SOLID);', 'return true;', ['HANGSHOT'],
                    'a missile passes every thing that is not shootable'),
    'solidpass': G.v('p_map.c', 342, 'return !(thing->flags & MF_SOLID);', 'return true;', ['HANGSHOT', 'TELEHANG'],
                     'PIT_CheckThing lets a mover pass every solid thing'),
    'twitch': G.v('info.c', 1025, '{SPR_GOR1,1,15,', '{SPR_GOR1,1,14,', ['ALL27'], 'S_BLOODYTWITCH2 lasts 14 tics'),
    'meat2h': G.v('info.c', 3778, '84*FRACUNIT', '68*FRACUNIT', ['ALL27'], 'MT_MISC52 (thing 50) 68 high'),
    'plat20up': G.v('p_plats.c', 73, 'if (res == crushed && (!plat->crush))',
                    'if (res == crushed && (!plat->crush) && plat->type != raiseToNearestAndChange)', ['P20B', 'P20R', 'P22B'],
                    'a blocked raiseToNearestAndChange plat keeps going up'),
    'plasdown': G.v('d_items.c', 98, 'S_PLASMADOWN,', 'S_PISTOLDOWN,', ['PLASDIE'],
                    'the plasma rifle\'s downstate is the pistol\'s (P_DropWeapon at death)'),
    'chgdown': G.v('p_pspr.c', 269, 'weaponinfo[player->readyweapon].downstate);',
                   'weaponinfo[player->pendingweapon == wp_nochange ? player->readyweapon : player->pendingweapon]'
                   '.downstate);', ['CHGDIE'], 'P_DropWeapon lowers the pending weapon of a change under way'),
}
# The session tic at which a wire 31 port must refuse (T rows), read from the strict run's dumps by wire30_goldens.pin
# (read-only): plat_lowered:S, the first dump whose plat lowers sector S's floor (the down step reading low,
# p_plats.c:108-109).
PINS = {'P20B': ('plat_lowered', 3), 'P20R': ('plat_lowered', 3), 'P22B': ('plat_lowered', 3)}
# The player fields whose changes a NEW item's facts list (printed, not pinned).
FACTS = ('ammo0', 'ammo2', 'readyweapon', 'pendingweapon', 'ps0state', 'extralight', 'message', 'bonuscount',
         'card0', 'card1', 'card2', 'card3', 'card4', 'card5', 'health', 'damagecount', 'pw0', 'pw1', 'pw5',
         'fixedcolormap', 'playerstate')
BUILDS = ('strict', 'overflow', 'address')
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def digest(fields):
    """tests/reference/wire29_state.txt's state digest of one capture, over DSIM47."""
    body, _ = K.stripped(E.VERSION, fields)
    return sha(body + S6.framed([(p, v) for p, v in fields if p.startswith('events.sounds.')]))


def project(name, r, inputs, perturb=None):
    """[capture digests], the map digest, [field lists]. `perturb` (capture, function of the dump) alters one dump in
    memory. The projector is built as wire30_goldens.project builds DSIM46's, with the DSIM47 class."""
    wads = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)]
    loads = S6.rows(r['session'], 'L')
    if len(loads) != 1: sys.exit(f'{name}: {len(loads)} level loads; the items play one level')
    if loads[0]['prndindex_before'] != 0: raise L.ProjectionError('Unadmitted', 0, 'a new game not at index 0')
    data = WAD.lump(name)[0]
    mapdata = L.MapData(str(wads[0]), f"E{data[2]}M{data[3]}", ST.extra_lumps(dict(wads=wads, lmp_path=inputs / f'{name}.lmp')))
    sounds = ST.Shifted(M5S.SoundStream(text=r['sound']), max(loads[0]['tic'], 0))
    proj = E.Projector(mapdata, data[1], data[3], sounds, ('new', dict(S6.fresh(0))), data[5], data[6],
                       E30.texture_heights([str(w) for w in wads]), r['slots'], W30G.game_mode(r))
    caps, mapg, names = [], None, r['names']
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
    r = W30G.run(binary, name, inputs, work)
    got = dict(skill=data[1], episode=data[2], map=data[3], tics=tics, captures=len(r['digests']),
               dumps=sha(''.join(r['digests'])))
    if not G.clean(r) or got != {k: pin[k] for k in got} or W30G.game_mode(r) != pin['mode']:
        sys.exit(f'{name}: the run is not the pinned genuine run: {got} against {pin}')
    try: caps, mapg = project(name, r, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM47 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    test = None
    if selftest:
        j = len(caps) // 2
        def swap(d): d.players[0]['fixedcolormap'] = 32 if d.players[0]['fixedcolormap'] == 0 else 0
        alt, _ = project(name, r, inputs, (j, swap))
        test = (name, j, [k for k, (a, b) in enumerate(zip(caps, alt)) if a != b])
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=pin['mode'], map=data[3], skill=data[1], tics=tics, run_captures=got['captures'],
                dumps=got['dumps'], captures=caps, mapg=mapg, wads=';'.join(WAD.wads(name))), test


def new_record(name, bins, inputs, work):
    """A NEW item: its runs in the three builds, identical and clean (module documentation), and its projection."""
    data, tics = WAD.lump(name)
    runs = {b: W30G.run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s = runs['strict']
    bad = [b for b, r in runs.items() if not G.clean(r) or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS)]
    if bad: sys.exit(f'{name}: not clean or not identical to the strict run in {bad}: {runs[bad[0]]["stderr"][-300:]}')
    try: caps, mapg = project(name, s, inputs)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM47 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    dumps = [L.Dump(str(s['dumps'] / n)) for n in s['names']]
    facts = {f: G.series(dumps, ('P', f), {}, 12) for f in FACTS}
    if name in PINS: facts.update({f: G.series(dumps, ('S', PINS[name][1], f), {}, 6) for f in ('floorheight', 'floorpic')})
    pin = (W30G.pin(dumps, *PINS[name]), '%s:%s' % PINS[name]) if name in PINS else None
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=W30G.game_mode(s), map=data[3], skill=data[1], tics=tics, run_captures=len(s['digests']),
                dumps=sha(''.join(s['digests'])), captures=caps, mapg=mapg, wads=';'.join(WAD.wads(name)), facts=facts,
                pin=pin)


def variant_rows(work, cc, inputs, recs):
    """DSIM47 V rows (module documentation): (variant, item, e2 place, first differing capture or '-', digest or '-')."""
    out = []
    for line in G.GENUINE.read_text().splitlines():
        f = line.split(',')
        if f[0] != 'V' or f[2] not in recs: continue
        v, name = f[1], f[2]
        r = W30G.run(B.variant(v, G.VARIANTS[v][0], work / 'build', cc), name, inputs, work, f'_{v}')
        try: caps, _m = project(name, r, inputs)
        except L.ProjectionError as e: sys.exit(f'variant {v}: {name}: the DSIM47 encoder refused: {e.kind} at {e.tic}: {e.text}')
        k = next((j for j, (a, b) in enumerate(zip(recs[name]['captures'], caps)) if a != b), None)
        if (f[3] == 'capture' and k != int(f[4])) or (f[3] != 'capture' and k is not None):
            sys.exit(f'variant {v}: {name} first differs over DSIM47 at {k}, e2 at {f[3]}:{f[4]}')
        out.append((v, name, f'{f[3]}:{f[4]}', '-' if k is None else k, '-' if k is None else caps[k]))
        shutil.rmtree(work / 'runs', ignore_errors=True)
    for v, (reps, items, _what) in NEW_VARIANTS.items():
        if not set(items) & set(recs): continue
        binary = B.variant(v, reps, work / 'build', cc)
        for name in [n for n in items if n in recs]:
            r = W30G.run(binary, name, inputs, work, f'_{v}')
            caps, _m = project(name, r, inputs)
            k = next((j for j, (a, b) in enumerate(zip(recs[name]['captures'], caps)) if a != b), None)
            if k is None: sys.exit(f'variant {v}: {name} equals the genuine run over DSIM47')
            out.append((v, name, 'w31', k, caps[k]))
            shutil.rmtree(work / 'runs', ignore_errors=True)
    return out
