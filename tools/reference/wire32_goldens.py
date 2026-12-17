#!/usr/bin/env python3
"""Wire 32 against the genuine engine: DSIM48 state digests of the Episode 2 monster items. Expected values come from the
genuine linuxdoom-1.10 runner and the independent DSIM48 encoder level_snapshot_wire32.py, never from Rust output.

The runner is wire 30's: the Episode 2 runner with its slot observer (tools/reference/wire30_goldens.py, imported
read-only: build, run, pinned, game_mode), whose dump files are written exactly as e2's; each run's dump set digest,
tics and captures must equal the item's I row in the frozen tests/reference/e2_genuine.txt. DSIM48 needs no field the
e2 dumps and streams lack: the episode is the session stream's L row (checked against the E2 stream's E rows), and a
reference that outlives its mobj is read from the dumps' thinker indices and K rows (level_snapshot_wire32.py), so no
side stream is added. Inputs are tools/reference/e2_wad.py's generated files (read-only), written under --work.

Items: the 17 Phase 1 items of wire 32's scope (docs/M7A_REFERENCE_INVESTIGATION.md section 8.1, "Lost Soul",
"Cacodemon", "Cyberdemon and the boss death"). Each run's captures (the load dump and every session tic) are projected
by the DSIM48 encoder. V rows: every e2_genuine.txt V row of these items, its variant rebuilt (e2_build.variant over the
observer's strict build) and projected; a variant e2 caught at a capture must first differ over DSIM48 at that same
capture, and one e2 caught in a stream only (`e1text`: the finale's text, f_finale.c, presentation) must equal the
genuine run at every capture ('-'), else the tool fails. T rows: the session tic at which a wire 32 port must refuse
(ruling K5: the first read of a freed mobj), read from the strict run's dumps (PINS); the float_freed fact is also
looked for in every item and is fatal in one PINS does not name it for.

NEW items: tools/reference/wire32_wad.py's (floating; the Cacodemon's bite from above; a floater keeping a freed
target, read or not read; a crusher pressing a Cacodemon below its floor; A_HeadAttack's turn; a ball and the sky; the
Lost Soul's split step, chainsaw, teleport, giblets and freed attacker; a slam inside P_ThingHeightClip, at a step with
a W1 line; a monster in its spawn state reading a freed target; a slam that wakes its victim into a chase step, in a
move and in a clip; a sleeping monster woken by the player's damage outside its own turn into a chase step across a
W1 line; the Cyberdemon's radius 40 against MAXRADIUS 32 in the block searches, its volley, and its volley turning toward a
freed target; A_BossDeath with a player killed in the tic of the boss's last state after it and before it, two bosses, the
E2M8 exit in retail, a Cyberdemon and a Baron on E1M8; berserk packs at full health; its inputs' digests in
tests/reference/wire32_inputs.txt).
Each runs in the strict, overflow and address builds (each with wire 30's observer; the address runs with
ASAN_OPTIONS=detect_leaks=0, leak detection disabled), whose dumps and streams must be identical and clean; its variants are NEW_VARIANTS (place w32), each of which must differ from the genuine run at some
capture, else the tool fails, and HEADER_VARIANTS likewise (a replacement in a header, p_local.h: header_variant
rebuilds every unit of the strict build, where e2_build.variant rebuilds only the altered file's); SIGNAL_VARIANTS must instead die by a signal after writing an unchanged prefix of the
genuine run's dumps (a NULL read the C does not define: the variant cannot differ in a capture, only stop). A NEW item's facts (the Cacodemon's z, floorz, MF_INFLOAT, momx and health where they
change) are printed, not pinned.

Tic convention (owner): a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics.

Output (written without --check; --check regenerates and compares, writing nothing):
  tests/reference/wire32_state.txt   DOOM-WIRE32-STATE-v1: per item an I row (game mode, episode, map, skill, session
                                     tics, the run's captures and dump set digest as in e2_genuine.txt, the projected
                                     captures, the WAD list, the map digest, the sequence digest), a C row per projected
                                     capture (tests/reference/wire29_state.txt's state digest over DSIM48), the V rows
                                     and the T rows.

--selftest changes the episode of one capture (the field DSIM48 adds, 2 made 1) in memory and requires that capture's
digest, and only it, to change: the comparison can fail. It also requires the SIGNAL_VARIANTS check to refuse its run
with one prefix dump digest changed and with a normal exit, the projection of the attacker_freed item to be fatal
when PINS does not name it, and a header_variant build with no replacement to run CYBEDGE exactly as the genuine run. --emit DIR (authoring) also writes every projected capture's
whole DSIM48 bytes as DIR/<item>/<capture>.bin, for a local reader check; nothing under the repository.

    wire32_goldens.py [--check] [--selftest] [--only ITEM[,ITEM]] [--work DIR] [--cc CC] [--emit DIR]
"""
import argparse, hashlib, shutil, signal, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import level_snapshot_m5c as M5S     # noqa: E402
import level_snapshot_m6a as S6      # noqa: E402
import level_snapshot_wire30 as E30  # noqa: E402  (read-only: texture_heights)
import level_snapshot_wire32 as E    # noqa: E402
import level_compare as K            # noqa: E402
import m6a_state as ST               # noqa: E402  (read-only: Shifted, extra_lumps)
import e2_build as B                 # noqa: E402  (read-only)
import e2_goldens as G               # noqa: E402  (read-only: clean, VARIANTS)
import e2_wad as WAD                 # noqa: E402  (read-only)
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run, pinned, game_mode)
import wire32_wad as W32             # noqa: E402

STATE, SCHEMA = ROOT / 'tests/reference/wire32_state.txt', 'DOOM-WIRE32-STATE-v1'
ITEMS = ['SKULLPL', 'SKULLSHT', 'SKULLWAL', 'SKULLPK', 'SKULLFLR', 'SKULLCEI', 'SKULLDIE', 'SKULLFRE', 'CACOATK',
         'CACOBITE', 'CACOFLR', 'CYBATK', 'CYBRANGE', 'BOSSE2M8', 'BOSSE2M7', 'BARONM8', 'BOSSDEAD']
# T rows (fact): stale_blast, the first dump in which a mobj whose reference is stale (the encoder's rule) enters
# S_BEXP4, whose A_Explode passes that reference as the blast's source (info.c, p_enemy.c:1600), while another mobj's
# health falls in the same tic: P_DamageMobj reads the source for a victim (p_inter.c:806-809).
# float_freed, the first session tic in which a floater whose `target` names a freed mobj (the encoder's stale rule)
# runs P_ZMovement's float rule: neither MF_SKULLFLY nor MF_INFLOAT and z != floorz or momz != 0 at its turn
# (p_mobj.c:263-273, 428-436). The floater's fields are its previous dump's: exact for a floater with no x or y momentum
# whose z and floorz are unchanged in the tic (both checked). The free is at the freed mobj's turn (p_tick.c:107-113):
# in that tic it precedes the floater's read only if it comes earlier in the thinker list.
# attacker_freed, the first session tic that starts with the player dead (PST_DEAD) and his `attacker` naming a freed
# mobj (the encoder's stale rule): P_PlayerThink runs P_DeathThink before P_RunThinkers (p_tick.c:150-152,
# p_user.c:258-262), and it reads the attacker's x and y (p_user.c:200-205).
# chase_freed, the first session tic in which a mobj whose `target` names a freed mobj (the encoder's stale rule) ends a
# state at its turn (one tic left in its previous dump) whose next state's action is A_Chase: P_SetMobjState runs it
# (p_mobj.c:69-79), and A_Chase reads the target's flags (p_enemy.c:704-705). The free precedes the read in that tic only
# if the freed mobj comes earlier in the thinker list, as for float_freed. A_Hoof and A_Metal sound and call A_Chase
# (p_enemy.c:1759-1769), so their states count as A_Chase's.
# face_freed, as chase_freed for a next state whose action is A_FaceTarget or A_CyberAttack: A_FaceTarget reads the
# target's x, y and flags (p_enemy.c:782-796), and A_CyberAttack tests only the pointer before it (p_enemy.c:969-976).
PINS = {'SKULLFRE': 'stale_blast', 'FLTFREE': 'float_freed', 'SOULATK': 'attacker_freed', 'CHASEFRE': 'chase_freed',
        'CYBFREE': 'face_freed'}
NEW = list(W32.ITEMS)
# Variants of the NEW items (e2_goldens.v's exact-once replacements in the genuine text; e2_goldens is not edited).
NEW_VARIANTS = {
    'stepfloat': G.v('p_enemy.c', 302, 'actor->z += FLOATSPEED;', 'actor->z += 2*FLOATSPEED;', ['FLTSTEP'],
                     'P_Move\'s float branch rises 8 units a move'),
    'inflt': G.v('p_enemy.c', 328, 'actor->flags &= ~MF_INFLOAT;', ';', ['FLTSTEP'],
                 'a move that succeeds leaves MF_INFLOAT set'),
    'ceilfloat': G.v('p_enemy.c', 304, 'actor->z -= FLOATSPEED;', 'actor->z -= 2*FLOATSPEED;', ['FLTLEDGE'],
                     'P_Move\'s float branch lowers 8 units a move'),
    'zsnap': G.v('p_enemy.c', 332, 'if (! (actor->flags & MF_FLOAT) )', 'if (1)', ['FLTLEDGE'],
                 'a move that succeeds puts a floater on its floor'),
    'floatdist': G.v('p_mobj.c', 275, 'dist < -(delta*3)', 'dist < -(delta*2)', ['FLTLEDGE'],
                     'the float rule lowers a floater only within twice the height difference'),
    'dropfloat': G.v('p_map.c', 481, '(MF_DROPOFF|MF_FLOAT)', '(MF_DROPOFF)', ['FLTLEDGE'],
                     'P_TryMove\'s dropoff test holds floaters'),
    'floatup': G.v('p_mobj.c', 278, 'mo->z += FLOATSPEED;', 'mo->z += FLOATSPEED/2;', ['FLTUP'],
                   'the float rule raises 2 units a tic'),
    'airfrict': G.v('p_mobj.c', 204, 'if (mo->z > mo->floorz)', 'if (0)', ['FLTPUSH'],
                    'friction applies to a thing above its floor'),
    'cacograv': G.v('p_inter.c', 677, 'if (target->type != MT_SKULL)',
                    'if (target->type != MT_SKULL && target->type != MT_HEAD)', ['FLTPUSH'],
                    'a killed Cacodemon keeps MF_NOGRAVITY'),
    'teleflr': G.v('p_telept.c', 106, 'thing->z = thing->floorz;', ';', ['FLTTELE'],
                   'EV_Teleport keeps the thing\'s height'),
    'biteheight': G.v('p_enemy.c', 188, 'if (! P_CheckSight (actor, actor->target) )',
                      'if (pl->z > actor->z + actor->height || actor->z > pl->z + pl->height '
                      '|| ! P_CheckSight (actor, actor->target) )', ['CACOHIGH'],
                      'P_CheckMeleeRange tests the heights'),
    'infset': G.v('p_enemy.c', 306, 'actor->flags |= MF_INFLOAT;', ';', ['FLTSTEP'],
                  'P_Move\'s float branch does not set MF_INFLOAT'),
    'floatret': G.v('p_enemy.c', 307, 'return true;', ';', ['FLTSTEP'],
                    'P_Move\'s float branch goes on to the special lines'),
    'floatgate': G.v('p_mobj.c', 268, '&& !(mo->flags & MF_INFLOAT) )', ')', ['FLTSTEP', 'FLTKEEP'],
                     'the float rule runs with MF_INFLOAT set'),
    'killfloat': G.v('p_inter.c', 675, 'MF_SHOOTABLE|MF_FLOAT|MF_SKULLFLY', 'MF_SHOOTABLE|MF_SKULLFLY', ['FLTPUSH'],
                     'P_KillMobj keeps MF_FLOAT'),
    'press': G.v('p_map.c', 550, 'if (thing->z+thing->height > thing->ceilingz)', 'if (0)', ['FLTCRUSH'],
                 'P_ThingHeightClip does not press down a thing off its floor'),
    'headface': G.v('p_enemy.c', 957, 'A_FaceTarget (actor);', ';', ['CACOFACE'],
                    'A_HeadAttack does not face its target'),
    'headline': G.v('p_spec.c', 512, 'case MT_HEADSHOT:', '', ['CACOFACE'],
                    'P_CrossSpecialLine lets MT_HEADSHOT cross special lines as a monster'),
    'headsky': G.v('p_mobj.c', 176, 'if (ceilingline &&', 'if (0 && ceilingline &&', ['CACOSKY'],
                   'P_XYMovement explodes a missile against the sky'),
    'floatlow': G.v('p_enemy.c', 301, 'if (actor->z < tmfloorz)', 'if (0)', ['FLTRISE'],
                    'P_Move\'s float branch always lowers'),
    'splitstop': G.v('p_mobj.c', 189, 'mo->momx = mo->momy = 0;', '{ mo->momx = mo->momy = 0; xmove = ymove = 0; }',
                     ['SOULSPL'], 'a blocked try of a thing neither a player nor a missile ends P_XYMovement\'s loop'),
    'sawthrust': G.v('p_inter.c', 810, '|| source->player->readyweapon != wp_chainsaw))', '|| 1))', ['SOULSAW'],
                     'P_DamageMobj thrusts for the chainsaw too'),
    'telemom': G.v('p_telept.c', 125, 'thing->momx = thing->momy = thing->momz = 0;', 'thing->momz = 0;', ['SOULTELE'],
                   'EV_Teleport keeps the horizontal momenta'),
    'gibskull': G.v('p_map.c', 1269, 'if (thing->health <= 0)', 'if (thing->health <= 0 && thing->type != MT_SKULL)',
                    ['SOULGIB'], 'PIT_ChangeSector does not crunch a dead Lost Soul to giblets'),
    'deathturn': G.v('p_user.c', 200, 'if (player->attacker && player->attacker != player->mo)', 'if (0)', ['SOULATK'],
                     'P_DeathThink does not turn toward the attacker'),
    'clipcheck': G.v('p_map.c', 536, 'P_CheckPosition (thing, thing->x, thing->y);',
                     '{ int f = thing->flags; thing->flags &= ~MF_SKULLFLY; P_CheckPosition (thing, thing->x, thing->y); '
                     'thing->flags = f; }', ['SOULCLIP'],
                     'P_ThingHeightClip checks the position with MF_SKULLFLY masked, so it never slams'),
    'platkeep': G.v('p_spec.c', 582, 'line->special = 0;', ';', ['SOULNEST', 'WAKEHIT', 'WAKEROCK'],
                    'P_CrossSpecialLine does not clear the W1 plat line 10'),
    'clipheights': ({'p_map.c': [G.at('p_map.c', 536,
                                      '    P_CheckPosition (thing, thing->x, thing->y);\t\n'
                                      '    // what about stranding a monster partially off an edge?\n\t\n',
                                      '    { int fly = thing->flags & MF_SKULLFLY; P_CheckPosition (thing, thing->x, thing->y);\n'
                                      '    if (fly && !(thing->flags & MF_SKULLFLY)) { tmfloorz = thing->subsector->sector->floorheight; '
                                      'tmceilingz = thing->subsector->sector->ceilingheight; } }\n', 3)]},
                    ['SOULNEST'], 'p_map.c:536-539: after a slam in its check the clip stores the heights of the thing\'s own '
                    'sector, not the last check\'s'),
    'iterkeep': ({'p_maputl.c': [G.at('p_maputl.c', 529,
                                      '    for (mobj = blocklinks[y*bmapwidth+x] ;\n\t mobj ;\n\t mobj = mobj->bnext)\n'
                                      '    {\n\tif (!func( mobj ) )\n',
                                      '    { mobj_t* next;\n    for (mobj = blocklinks[y*bmapwidth+x] ;\n\t mobj ;\n\t mobj = next)\n'
                                      '    {\n\tnext = mobj->bnext;\n\tif (!func( mobj ) )\n', 5),
                                 G.at('p_maputl.c', 534, '\t    return false;\n    }\n    return true;\n',
                                      '\t    return false;\n    } }\n    return true;\n', 3)]},
                 ['SOULNEST'], 'p_maputl.c:529-534: P_BlockThingsIterator reads each bnext before the call, so the list '
                 'of a thing relinked by the call goes on from its old place'),
    'slamself': G.v('p_map.c', 279, 'P_DamageMobj (thing, tmthing, tmthing, damage);',
                    '{ mobj_t* fly = tmthing; P_DamageMobj (thing, fly, fly, damage); tmthing = fly; }',
                    ['SOULWAKE', 'SOULWCLP'], 'PIT_CheckThing\'s epilogue (281-284) acts on the charging mover, not on the '
                    'global tmthing a P_CheckPosition inside the damage left'),
    'clipother': G.v('p_map.c', 536, 'P_CheckPosition (thing, thing->x, thing->y);',
                     'P_CheckPosition (thing, thing->x, thing->y); if (tmthing != thing) { tmfloorz = '
                     'thing->subsector->sector->floorheight; tmceilingz = thing->subsector->sector->ceilingheight; }',
                     ['SOULWCLP'], 'P_ThingHeightClip stores the heights of the thing\'s own sector when the last '
                     'P_CheckPosition was another thing\'s'),
    'cybdead': G.v('p_enemy.c', 971, 'if (!actor->target)', 'if (!actor->target || actor->target->health <= 0)',
                   ['CYBVOLL', 'CYBFREE'], 'A_CyberAttack returns for a dead target'),
    'cybface': G.v('p_enemy.c', 974, '    A_FaceTarget (actor);\n', '', ['CYBVOLL'],
                   'A_CyberAttack fires without turning to its target'),
    'deathexit': G.v('p_inter.c', 706, 'target->player->playerstate = PST_DEAD;',
                     'target->player->playerstate = PST_DEAD; gameaction = ga_nothing;', ['BOSSLATE'],
                     'a player\'s death cancels an exit requested earlier in the tic'),
    'soonalive': G.v('p_enemy.c', 1687, 'if (i==MAXPLAYERS)', 'if (0)', ['BOSSSOON'],
                     'A_BossDeath exits with no live player'),
    'bossnone': G.v('p_enemy.c', 1700, '&& mo2->health > 0)', '&& 0)', ['BOSSTWO'],
                    'A_BossDeath\'s thinker walk never finds another boss alive'),
    'bosscorpse': G.v('p_enemy.c', 1700, '&& mo2->health > 0)', '&& mo2->health > -10000)', ['BOSSTWO'],
                      'A_BossDeath\'s thinker walk counts a dead boss as alive'),
    'retmap': G.v('p_enemy.c', 1641, 'MT_CYBORG', 'MT_BRUISER', ['BOSSRET'],
                  'episode 2\'s boss rule names the Baron (bossmap\'s edit, in retail)'),
    'bossswap': G.v('p_enemy.c', 1627, 'switch(gameepisode)', 'switch(3 - gameepisode)', ['CYBE1M8', 'BOSSE1M8'],
                    'A_BossDeath\'s type rule reads the other episode\'s boss (the victory switch keeps the episode)'),
    'bergive': G.v('p_inter.c', 321, 'P_GiveBody (player, 100);', 'if (!P_GiveBody (player, 100)) return false;',
                   ['BERFULL'], 'a berserk pack at full health is left'),
    'berstr': G.v('p_inter.c', 322, 'player->powers[power] = 1;',
                  'if (!player->powers[power]) player->powers[power] = 1;', ['BERFULL'],
                  'a second berserk pack keeps the strength counter'),
    'berclamp': G.v('p_inter.c', 233, 'if (player->health >= MAXHEALTH)', 'if (0)', ['BERFULL'],
                    'P_GiveBody caps health above 100 down to 100'),
}
# Variants of a header: every unit is rebuilt (header_variant), as e2_build.variant rebuilds only the altered file's.
HEADER_VARIANTS = {
    'maxrad': G.v('p_local.h', 51, '32*FRACUNIT', '40*FRACUNIT', ['CYBEDGE', 'CYBBOX', 'CYBSTOMP'],
                  'MAXRADIUS is 40, the Cyberdemon\'s radius: every block search and sector block box finds it'),
}
# Variants of the NEW items that make the genuine engine die by a signal (a read the C does not define): each must
# produce, before it dies, the captures of the genuine run up to the one it does not reach, which its V row names
# (e2_place w32signal, the signal's name in place of a digest).
SIGNAL_VARIANTS = {
    'nulltgt': G.v('p_mobj.c', 264, '&& mo->target)', ')', ['FLTRISE'],
                   'P_ZMovement\'s float rule runs without testing the target pointer (NULL is dereferenced)'),
}
BUILDS = ('strict', 'overflow', 'address')
MF_INFLOAT, MF_FLOAT, MF_SKULLFLY = 0x200000, 0x4000, 0x1000000
PST_DEAD = 1                     # d_player.h:56-60: PST_LIVE, PST_DEAD, PST_REBORN
S_BEXP4 = next(i for i, s in enumerate(L.STATES) if s['name'] == 'S_BEXP4')
ACTION_OF = lambda name: L.STATES[next(i for i, s in enumerate(L.STATES) if s['name'] == name)]['action']
A_CHASE = ACTION_OF('S_POSS_RUN1')
CHASERS = {A_CHASE, ACTION_OF('S_CYBER_RUN1'), ACTION_OF('S_CYBER_RUN7')}     # A_Chase, A_Hoof, A_Metal
FACERS = {ACTION_OF('S_CYBER_ATK1'), ACTION_OF('S_CYBER_ATK2')}               # A_FaceTarget, A_CyberAttack
sha = lambda b: hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def digest(fields):
    """tests/reference/wire29_state.txt's state digest of one capture, over DSIM48."""
    body, _ = K.stripped(E.VERSION, fields)
    return sha(body + S6.framed([(p, v) for p, v in fields if p.startswith('events.sounds.')]))


def episode_of(name, r):
    """The episode G_InitNew stored: the session stream's L row, which the E2 stream's E rows must repeat."""
    loads = S6.rows(r['session'], 'L')
    if len(loads) != 1: sys.exit(f'{name}: {len(loads)} level loads; the items play one level')
    seen = {int(l.split(',')[3]) for l in r['e2'].splitlines() if l.startswith('E,')}
    if seen != {loads[0]['episode']}: sys.exit(f'{name}: the E2 stream names episodes {seen}, the L row {loads[0]["episode"]}')
    return loads[0]['episode'], loads[0]


def blast_pin(proj, d, prev):
    """The stale_blast fact of PINS at dump `d` (the previous dump `prev`)."""
    if prev is None: return False
    state = lambda dump: {dump.serials[i][0]: r['state'] for i, (k, r) in enumerate(dump.thinkers) if k == 'M'}
    health = lambda dump: {dump.serials[i][0]: r['health'] for i, (k, r) in enumerate(dump.thinkers) if k == 'M'}
    now, before, h0, h1 = state(d), state(prev), health(prev), health(d)
    blasts = [o for o in proj.stale_of if o != 'attacker' and now.get(o) == S_BEXP4 and before.get(o) != S_BEXP4]
    return bool(blasts) and any(h1.get(s, h) < h for s, h in h0.items())


def float_pin(proj, d, prev, stale_before):
    """The float_freed fact of PINS at dump `d` (the previous dump `prev`; `stale_before` the projector's stale
    references at `prev`)."""
    if prev is None: return False
    rows = lambda dump: {dump.serials[i][0]: (i, r) for i, (k, r) in enumerate(dump.thinkers) if k == 'M'}
    before, now = rows(prev), rows(d)
    index = lambda dump, s: next((i for i, sv in dump.serials.items() if sv[0] == s), None)
    freed = {s for _q, s in d.freed}
    for owner, x in proj.stale_of.items():
        if owner == 'attacker' or owner not in before or owner not in now: continue
        i, f = before[owner]
        if not f['flags'] & MF_FLOAT or f['flags'] & (MF_SKULLFLY | MF_INFLOAT): continue
        if f['z'] == f['floorz'] and f['momz'] == 0: continue
        g = now[owner][1]
        if f['momx'] or f['momy'] or g['z'] != f['z'] or g['floorz'] != f['floorz']:
            raise L.ProjectionError('Unadmitted', d.tic, f'float_freed: the floater {owner} moved in the tic')
        if stale_before.get(owner) == x or (x in freed and (index(prev, x) or 0) < i): return True
    return False


def attacker_pin(d, prev, stale_before):
    """The attacker_freed fact of PINS at dump `d` (the previous dump `prev`; `stale_before` the projector's stale
    references at `prev`)."""
    return prev is not None and 'attacker' in stale_before and prev.players[0]['playerstate'] == PST_DEAD


def chase_pin(proj, d, prev, stale_before, actions=CHASERS):
    """The chase_freed fact of PINS at dump `d` (the previous dump `prev`; `stale_before` the projector's stale
    references at `prev`); with `actions` FACERS, the face_freed fact."""
    if prev is None: return False
    rows = {prev.serials[i][0]: (i, r) for i, (k, r) in enumerate(prev.thinkers) if k == 'M'}
    index = lambda dump, s: next((i for i, sv in dump.serials.items() if sv[0] == s), None)
    freed = {s for _q, s in d.freed}
    for owner, x in proj.stale_of.items():
        if owner == 'attacker' or owner not in rows: continue
        i, f = rows[owner]
        if f['tics'] != 1 or L.STATES[L.STATES[f['state']]['next']]['action'] not in actions: continue
        if stale_before.get(owner) == x or (x in freed and (index(prev, x) or 0) < i): return True
    return False


def project(name, r, inputs, perturb=None, emit=None, pins=True):
    """[capture digests], the map digest, the T-row tic or None. `perturb` (capture, function of the projector) alters
    one capture's projection in memory. With `pins` a float_freed fact in an item PINS does not name is fatal (a variant
    run, `pins` False, may reach one). The projector is built as wire31_goldens.project builds DSIM47's, with the
    DSIM48 class and the run's episode."""
    episode, load = episode_of(name, r)
    if load['prndindex_before'] != 0: raise L.ProjectionError('Unadmitted', 0, 'a new game not at index 0')
    wads = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)]
    data = WAD.lump(name)[0]
    if data[2] != episode: sys.exit(f'{name}: the demo names episode {data[2]}, the run {episode}')
    mapdata = L.MapData(str(wads[0]), f"E{episode}M{data[3]}", ST.extra_lumps(dict(wads=wads, lmp_path=inputs / f'{name}.lmp')))
    sounds = ST.Shifted(M5S.SoundStream(text=r['sound']), max(load['tic'], 0))
    proj = E.Projector(mapdata, data[1], data[3], sounds, ('new', dict(S6.fresh(0))), data[5], data[6],
                       E30.texture_heights([str(w) for w in wads]), r['slots'], W30G.game_mode(r), episode=episode)
    caps, mapg, names, pin, prev = [], None, r['names'], None, None
    following = L.Dump(str(r['dumps'] / names[0]))
    for j in range(len(names)):
        d, following = following, L.Dump(str(r['dumps'] / names[j + 1])) if j + 1 < len(names) else None
        kept, stale_before = proj.episode, dict(proj.stale_of)
        if perturb and perturb[0] == j: perturb[1](proj)
        try: fields, _ = proj.step(d, following)
        finally: proj.episode = kept
        if PINS.get(name) == 'stale_blast' and pin is None and blast_pin(proj, d, prev): pin = d.h['tic']
        if pin is None and chase_pin(proj, d, prev, stale_before):
            if pins and PINS.get(name) != 'chase_freed': sys.exit(f'{name}: A_Chase reads a freed target at session tic {d.h["tic"]}')
            pin = d.h['tic']
        if pin is None and chase_pin(proj, d, prev, stale_before, FACERS):
            if pins and PINS.get(name) != 'face_freed': sys.exit(f'{name}: A_FaceTarget reads a freed target at session tic {d.h["tic"]}')
            pin = d.h['tic']
        if pin is None and attacker_pin(d, prev, stale_before):
            if pins and PINS.get(name) != 'attacker_freed': sys.exit(f'{name}: a dead player reads a freed attacker at session tic {d.h["tic"]}')
            pin = d.h['tic']
        if pin is None and float_pin(proj, d, prev, stale_before):
            if pins and PINS.get(name) != 'float_freed': sys.exit(f'{name}: a floater reads a freed target at session tic {d.h["tic"]}')
            pin = d.h['tic']
        prev = d
        mapg = mapg or sha(S6.framed([x for x in fields if x[0].startswith('map.')]))
        caps.append(digest(fields))
        if emit:
            (emit / name).mkdir(parents=True, exist_ok=True)
            (emit / name / f'{j:05d}.bin').write_bytes(L.encode(fields, E.VERSION))
    return caps, mapg, pin


def item_record(name, binary, inputs, work, pin, selftest=False, emit=None):
    data, tics = WAD.lump(name)
    r = W30G.run(binary, name, inputs, work)
    got = dict(skill=data[1], episode=data[2], map=data[3], tics=tics, captures=len(r['digests']),
               dumps=sha(''.join(r['digests'])))
    if not G.clean(r) or got != {k: pin[k] for k in got} or W30G.game_mode(r) != pin['mode']:
        sys.exit(f'{name}: the run is not the pinned genuine run: {got} against {pin}')
    try: caps, mapg, tic = project(name, r, inputs, emit=emit)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM48 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    if (tic is None) == (name in PINS): sys.exit(f'{name}: the T-row fact {PINS.get(name)} is {"missing" if tic is None else "unexpected"}')
    test = None
    if selftest:
        j = len(caps) // 2
        def swap(proj): proj.episode = 3 - proj.episode
        alt, _m, _t = project(name, r, inputs, (j, swap))
        test = (name, j, [k for k, (a, b) in enumerate(zip(caps, alt)) if a != b])
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=pin['mode'], episode=data[2], map=data[3], skill=data[1], tics=tics,
                run_captures=got['captures'], dumps=got['dumps'], captures=caps, mapg=mapg,
                wads=';'.join(WAD.wads(name)), pin=(tic, PINS[name]) if tic is not None else None), test


def new_record(name, bins, inputs, work, emit=None, selftest=False):
    """A NEW item: its runs in the three builds, identical and clean (module documentation), and its projection; with
    `selftest`, for the attacker_freed item, whether its projection is fatal with PINS not naming it."""
    data, tics = WAD.lump(name)
    runs = {b: W30G.run(bins[b], name, inputs, work, f'_{b}') for b in BUILDS}
    s = runs['strict']
    bad = [b for b, r in runs.items() if not G.clean(r) or r['digests'] != s['digests'] or any(r[k] != s[k] for k in G.STREAMS)]
    if bad: sys.exit(f'{name}: not clean or not identical to the strict run in {bad}: {runs[bad[0]]["stderr"][-300:]}')
    try: caps, mapg, tic = project(name, s, inputs, emit=emit)
    except L.ProjectionError as e: sys.exit(f'{name}: the DSIM48 encoder refused: {e.kind} at level tic {e.tic}: {e.text}')
    if (tic is None) == (name in PINS): sys.exit(f'{name}: the T-row fact {PINS.get(name)} is {"missing" if tic is None else "unexpected"}')
    test = None
    if selftest and PINS.get(name) == 'attacker_freed':
        del PINS[name]
        try: project(name, s, inputs)
        except SystemExit as e: test = ('attacker_pin', name, str(e))
        else: test = ('attacker_pin', name, None)
        finally: PINS[name] = 'attacker_freed'
    dumps = [L.Dump(str(s['dumps'] / n)) for n in s['names']]
    serials = {'HEAD': [dumps[0].serials[m['idx']][0] for k, m in dumps[0].thinkers if k == 'M' and m['type'] == G.MT('HEAD')][:1]}
    facts = {f: G.series(dumps, ('M', 'HEAD', 0, f), serials, 8) for f in ('z', 'floorz', 'momx', 'health')}
    facts['inflt'] = G.series(dumps, ('M', 'HEAD', 0, 'flags', MF_INFLOAT), serials, 8)
    shutil.rmtree(work / 'runs', ignore_errors=True)
    return dict(name=name, mode=W30G.game_mode(s), episode=data[2], map=data[3], skill=data[1], tics=tics,
                run_captures=len(s['digests']), dumps=sha(''.join(s['digests'])), captures=caps, mapg=mapg,
                wads=';'.join(WAD.wads(name)), pin=(tic, PINS[name]) if tic is not None else None, facts=facts,
                run_digests=s['digests']), test


def signal_fault(r, genuine):
    """Why the run `r` of a SIGNAL_VARIANTS variant is not one, against the genuine run's dump digests `genuine`, or
    None. The observer's buffered rows of the last tics are lost with the process, so the dumps themselves are compared:
    every one the variant wrote must be byte for byte the genuine run's."""
    if r['code'] >= 0: return f'ended with code {r["code"]}, not a signal'
    k = len(r['digests'])
    if k >= len(genuine) or r['digests'] != genuine[:k]: return 'differs from the genuine run before it dies, or does not die early'
    return None


def header_variant(name, replacements, out, cc='cc'):
    """e2_build.variant for a header: the strict build under out/strict copied to out/name, each replacement applied
    exactly once to its file, and every unit recompiled and linked with e2_build's flags (the compiled units include the
    header wherever it is used, so none is left out)."""
    out = out.resolve()
    strict, work = out / 'strict', out / name
    if not (strict / 'crunner').exists(): sys.exit('header_variant: the strict build is missing')
    if work.exists(): shutil.rmtree(work)
    shutil.copytree(strict, work)
    src, obj = work / 'src', work / 'obj'
    for f, reps in replacements.items():
        text = (src / f).read_bytes().decode('latin-1')
        for old, new in reps:
            if text.count(old) != 1: sys.exit(f'header variant {name}: a replacement of {f} applies {text.count(old)} times')
            text = text.replace(old, new)
        (src / f).write_bytes(text.encode('latin-1'))
    flags = B.base.VARIANTS['strict']
    for f in B.A.UNITS + ['layout_probe.c', B.A.STUBS_NAME, B.DRIVER_NAME]: B.compile_unit(cc, flags, 'strict', src, obj, f)
    return B.link(cc, flags, obj, work / 'crunner')


def variant_rows(work, cc, inputs, recs, selftest=False):
    """DSIM48 V rows (module documentation): (variant, item, e2 place, first differing capture or '-', digest or '-'),
    and with `selftest` the SIGNAL_VARIANTS selftests: (what, variant, whether the check refused)."""
    out, tests = [], []
    for line in G.GENUINE.read_text().splitlines():
        f = line.split(',')
        if f[0] != 'V' or f[2] not in recs: continue
        v, name = f[1], f[2]
        r = W30G.run(B.variant(v, G.VARIANTS[v][0], work / 'build', cc), name, inputs, work, f'_{v}')
        try: caps, _m, _t = project(name, r, inputs, pins=False)
        except L.ProjectionError as e: sys.exit(f'variant {v}: {name}: the DSIM48 encoder refused: {e.kind} at {e.tic}: {e.text}')
        k = next((j for j, (a, b) in enumerate(zip(recs[name]['captures'], caps)) if a != b), None)
        if (f[3] == 'capture' and k != int(f[4])) or (f[3] != 'capture' and k is not None):
            sys.exit(f'variant {v}: {name} first differs over DSIM48 at {k}, e2 at {f[3]}:{f[4]}')
        out.append((v, name, f'{f[3]}:{f[4]}', '-' if k is None else k, '-' if k is None else caps[k]))
        shutil.rmtree(work / 'runs', ignore_errors=True)
    if selftest and 'CYBEDGE' in recs:
        r = W30G.run(header_variant('hdrsame', {}, work / 'build', cc), 'CYBEDGE', inputs, work, '_hdrsame')
        tests.append(('header', 'hdrsame', r['digests'] == recs['CYBEDGE']['run_digests']))
        shutil.rmtree(work / 'runs', ignore_errors=True)
        shutil.rmtree(work / 'build' / 'hdrsame', ignore_errors=True)
    variants = [(v, x, B.variant) for v, x in NEW_VARIANTS.items()] + [(v, x, header_variant) for v, x in HEADER_VARIANTS.items()]
    for v, (reps, items, _what), builder in variants:
        if not set(items) & set(recs): continue
        binary = builder(v, reps, work / 'build', cc)
        for name in [n for n in items if n in recs]:
            r = W30G.run(binary, name, inputs, work, f'_{v}')
            try: caps, _m, _t = project(name, r, inputs, pins=False)
            except L.ProjectionError as e: sys.exit(f'variant {v}: {name}: the DSIM48 encoder refused: {e.kind} at {e.tic}: {e.text}')
            k = next((j for j, (a, b) in enumerate(zip(recs[name]['captures'], caps)) if a != b), None)
            if k is None: sys.exit(f'variant {v}: {name} equals the genuine run over DSIM48')
            out.append((v, name, 'w32', k, caps[k]))
            shutil.rmtree(work / 'runs', ignore_errors=True)
    for v, (reps, items, _what) in SIGNAL_VARIANTS.items():
        if not set(items) & set(recs): continue
        binary = B.variant(v, reps, work / 'build', cc)
        for name in [n for n in items if n in recs]:
            r = W30G.run(binary, name, inputs, work, f'_{v}')
            k, genuine = len(r['digests']), recs[name]['run_digests']
            why = signal_fault(r, genuine)
            if why: sys.exit(f'variant {v}: {name} {why}')
            if selftest and k:
                j, flip = k // 2, lambda h: ('1' if h[0] == '0' else '0') + h[1:]
                changed = dict(r, digests=r['digests'][:j] + [flip(r['digests'][j])] + r['digests'][j + 1:])
                tests.append((f'dump {j} of its prefix changed', v, signal_fault(changed, genuine) is not None))
                tests.append(('a normal exit', v, signal_fault(dict(r, code=0), genuine) is not None))
            out.append((v, name, 'w32signal', k, signal.Signals(-r['code']).name))
            shutil.rmtree(work / 'runs', ignore_errors=True)
    return out, tests


def state_text(recs, variants):
    head = [f'#schema,{SCHEMA}',
            '#generator,tools/reference/wire32_goldens.py: the genuine Episode 2 runner (strict build, wire 30\'s slot '
            'observer) and the independent DSIM48 encoder tools/reference/level_snapshot_wire32.py; never from Rust output',
            f'#runner,sha256 of the generated driver text {sha(W30G.driver_text())}',
            '#tics,a session tic is the 0-based index of a G_Ticker; capture j is the state after j session tics',
            '#state,SHA-256 of the DSIM48 capture without map.* and events.* (level_compare.stripped framing) followed by '
            'its events.sounds.* fields (per-field framing); map: SHA-256 of the map.* fields of capture 0',
            '#dumps,the dumps_sha256 of the item\'s I row in tests/reference/e2_genuine.txt',
            '#columns,I,item,game_mode,episode,map,skill,tics,run_captures,dumps_sha256,captures,wads,map_sha256,sequence_sha256',
            '#columns,C,item,capture,state_sha256',
            '#columns,V,variant,item,e2_place,first_differing_capture,variant_state_sha256 (e2_place: stream:place of '
            'e2_genuine.txt; a capture variant differs over DSIM48 at that capture; a stream variant is - , every capture equal)',
            '#signal,a V row with e2_place w32signal is a wire32_goldens.SIGNAL_VARIANTS variant that died by the named '
            'signal: first_differing_capture is the first capture it did not produce, every dump before it byte for byte '
            'the genuine run\'s',
            '#new,the items after the first 17 are tools/reference/wire32_wad.py\'s (digests in tests/reference/wire32_inputs.txt): '
            'dumps_sha256 is their strict run\'s, the overflow and address runs identical; their V rows have e2_place w32 '
            '(wire32_goldens.NEW_VARIANTS, then HEADER_VARIANTS)',
            '#columns,T,item,refusal_tic,fact (the session tic at which a wire 32 port must refuse, read from the strict '
            'run\'s dumps, wire32_goldens.PINS: stale_blast the first whose barrel with a stale target explodes and hurts; '
            'float_freed the first in which a floater whose target was freed runs the float rule; attacker_freed the first that '
            'starts with the player dead and his attacker freed; chase_freed and face_freed the first in which a monster '
            'whose target was freed enters A_Chase, A_Hoof or A_Metal, and A_FaceTarget or A_CyberAttack)']
    rows = []
    for r in recs:
        seq = sha(b''.join(bytes.fromhex(c) for c in r['captures']))
        rows.append(f"I,{r['name']},{r['mode']},{r['episode']},{r['map']},{r['skill']},{r['tics']},{r['run_captures']},"
                    f"{r['dumps']},{len(r['captures'])},{r['wads']},{r['mapg']},{seq}")
        rows += [f"C,{r['name']},{j},{d}" for j, d in enumerate(r['captures'])]
    rows += [f'V,{v},{n},{p},{k},{d}' for v, n, p, k, d in variants]
    rows += [f"T,{r['name']},{r['pin'][0]},{r['pin'][1]}" for r in recs if r.get('pin')]
    return '\n'.join(head + rows) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true'); ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--only', help='authoring: these items only (nothing is written or compared)')
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch' / 'm7a' / 'wire32_goldens')
    ap.add_argument('--emit', type=Path, help='authoring: write every capture\'s DSIM48 bytes under this directory')
    ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = a.work.resolve()
    for d in (work, a.emit.resolve() if a.emit else None):
        if d and (d == ROOT or ROOT in d.parents): sys.exit('--work and --emit must lie outside the repository')
    only = a.only.split(',') if a.only else None
    if only and set(only) - set(ITEMS) - set(NEW): sys.exit(f'not wire 32 items: {sorted(set(only) - set(ITEMS) - set(NEW))}')
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **W32.files()}.items(): (inputs / n).write_bytes(b)
    W32.install()
    binary = W30G.build(work, a.cc)
    pin, recs, tests = W30G.pinned(), [], []
    for name in [n for n in ITEMS if not only or n in only]:
        r, t = item_record(name, binary, inputs, work, pin[name], a.selftest and not tests, a.emit)
        recs.append(r)
        if t: tests.append(t)
        print(f"{name}: {r['mode']}, E{r['episode']}M{r['map']}, skill {r['skill']}, {r['tics']} tics, "
              f"{len(r['captures'])} captures (DSIM48), dump set equal to e2_genuine.txt"
              + (f"; T {r['pin'][0]} ({r['pin'][1]})" if r['pin'] else ''))
    todo = [n for n in NEW if not only or n in only]
    if todo:
        bins = {'strict': binary, **{b: W30G.build(work, a.cc, b) for b in BUILDS[1:]}}
        for name in todo:
            r, t = new_record(name, bins, inputs, work, a.emit, a.selftest)
            recs.append(r)
            if t: tests.append(t)
            print(f"{name}: {r['mode']}, E{r['episode']}M{r['map']}, {r['tics']} tics, {len(r['captures'])} captures "
                  f"(DSIM48), three builds" + (f"; T {r['pin'][0]} ({r['pin'][1]})" if r['pin'] else '') + f"; {r['facts']}")
    for test in tests:
        if test[0] == 'attacker_pin':
            _w, name, error = test
            print(f'selftest {"pass" if error else "FAIL"}: {name} projected with PINS not naming it: {error or "not fatal"}')
            if not error: return 1
            continue
        name, j, changed = test
        ok = changed == [j]
        print(f'selftest {"pass" if ok else "FAIL"}: the episode of capture {j} of {name} changed: digests changed at {changed}')
        if not ok: return 1
    if only: print('--only: nothing written or compared'); return 0
    variants, signal_tests = variant_rows(work, a.cc, inputs, {r['name']: r for r in recs}, a.selftest)
    for what, v, refused in signal_tests:
        if what == 'header':
            print(f'selftest {"pass" if refused else "FAIL"}: CYBEDGE with every unit rebuilt and no change ({v}) '
                  f'{"equals" if refused else "differs from"} the genuine run')
            if not refused: return 1
            continue
        print(f'selftest {"pass" if refused else "FAIL"}: the SIGNAL_VARIANTS run of {v} with {what} {"refused" if refused else "accepted"}')
        if not refused: return 1
    if a.selftest and not [t for t in signal_tests if t[0] != 'header']: print('selftest FAIL: no SIGNAL_VARIANTS run was checked'); return 1
    if a.selftest and not [t for t in signal_tests if t[0] == 'header']: print('selftest FAIL: no header rebuild was checked'); return 1
    for v, n, p, k, _d in variants: print(f'variant {v}: {n} first differs at {p} (e2), DSIM48 capture {k}')
    text = state_text(recs, variants)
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
