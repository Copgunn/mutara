#!/usr/bin/env python3
"""Synthetic rooms and demos of the wire 32 genuine-engine items added for what the Phase 1 items leave out
(docs/M7A_REFERENCE_INVESTIGATION.md sections 2.2 and 10, the wire 32 step plan).

Step 2 (floating, section 2.2): a Cacodemon blocked by a step higher than 24 units rises 4 units a move with MF_INFLOAT
(P_Move's float branch, p_enemy.c:296-307; floatok, p_map.c:471), crosses once the step is within 24 units, clears
MF_INFLOAT and keeps its height (p_enemy.c:326-333) until P_ZMovement puts it on its floor (p_mobj.c:283-311); a
Cacodemon that leaves a ledge (MF_FLOAT passes P_TryMove's dropoff test, p_map.c:481) keeps the ledge's height, lowers
itself 4 units a move under a low doorway (the float branch's other arm), and floats down toward its target only once
the plane distance is below three times the height difference (P_ZMovement's float rule, p_mobj.c:263-279); one below a
target on a balcony floats up; a hovering one hit by rockets drifts with no friction (p_mobj.c:204-205) and, killed,
loses MF_NOGRAVITY and falls (p_inter.c:675-678); a hovering one that crosses a teleport line lands on its floor
(p_telept.c:106) and, resting there, never floats again (p_mobj.c:428-436).

Step 3 (the Cacodemon): a Cacodemon on a ledge 64 high bites the player standing below, as P_CheckMeleeRange tests the
plane distance and sight alone (p_enemy.c:173-191; A_HeadAttack, 950-962). Nothing in these paths reads the game mode
(p_enemy.c, p_mobj.c, p_map.c, p_inter.c, p_telept.c), so every item is registered.

The group w32c (FLTRISE): a floater whose target is NULL while it hovers (the float rule's pointer test, p_mobj.c:264),
and one pressed far below its floor whose float branch raises it past its ceiling (p_enemy.c:298-307, p_map.c:543-552).

Step 4 (the Lost Soul, group w32d): the second half of a split step after a slam (P_XYMovement's loop goes on with the
halved move, p_mobj.c:150-191); the chainsaw on a charging soul (no thrust, p_inter.c:806-811, after the momenta are
zeroed, 793-796); a charge through a teleport line (p_telept.c:125 zeroes the momenta and keeps MF_SKULLFLY, and the
loop's second half starts from the destination); a dying soul crushed into giblets (p_map.c:1261-1275), which never
reaches S_NULL; and a player killed by a soul that a crusher then kills and its removal frees, whose P_DeathThink reads
it (p_user.c:200-205; the T row attacker_freed). Nothing in these paths reads the game mode, so every item is registered.

The group w32e (SOULCLIP): a slam inside a moving sector's P_ThingHeightClip (p_map.c:530-557, 274-287), the soul having
started its charge over a stimpack. The group w32f (SOULNEST): the same against a step, where the clip stores a failed
nested attempt's heights, a nested move relinks the soul into another block during P_ChangeSector, and crosses a W1
line. The group w32g (CHASEFRE): A_Chase reads a freed target (p_enemy.c:704-705), a Baron in its spawn state having
kept a Lost Soul it killed, after a crusher's pain. The group w32h (SOULWAKE, SOULWCLP): a slam whose damage wakes the
victim into a chase step, so that PIT_CheckThing's epilogue acts on the victim, the global tmthing its P_CheckPosition
left (p_map.c:47, 279-284, 388), and the soul keeps its charge; in a moving sector's clip, the clip also stores the
victim's last check's heights as the soul's (p_map.c:536-539).

The group w32i (WAKEHIT, WAKEROCK): a sleeping Baron woken by the player's damage outside its own turn, by the pistol in
the players phase and by a rocket in the rocket's turn: in its spawn state the wake runs its see state's A_Chase at once
(p_inter.c:912-914), whose step crosses a W1 plat line (10), cleared at once (p_spec.c:579-583), so the line reads 0 when
the Baron crosses back.

Step 5 (the Cyberdemon, group w32j): the radius 40 against MAXRADIUS 32 (p_local.h:51) where things are searched by
their blocks: the player walking into a Cyberdemon's box (P_CheckPosition, p_map.c:416-423), a floor rising under its
edge without clipping it (the sector block box, p_setup.c:560-572), and a teleport landing in its box with no telefrag
(P_TeleportMove, p_map.c:155-158); its volley turning to a strafing player and firing at his body (A_CyberAttack,
p_enemy.c:969-976); and a volley turning toward a Lost Soul it killed and that was freed (A_FaceTarget, p_enemy.c:974;
the T row face_freed). Nothing in these paths reads the game mode, so every item is registered.

Step 6 (A_BossDeath with the episode, groups w32k to w32n): a Cyberdemon telefragged on E2M8 enters S_CYBER_DIE10
(info.c:836) in the same tic as the player is killed by his own rocket, after A_BossDeath (the rocket's turn comes later
in the thinker list: G_ExitLevel stands, p_enemy.c:1684, 1755) or before it (the rocket explodes at its spawn in the
players phase, p_mobj.c:865-881: no live player, no exit); two Cyberdemons, the first dying while the second lives
(p_enemy.c:1692-1705) and the second after the first is dead; the E2M8 exit in retail (the mode reads at p_enemy.c:1616 and
1708); and, on episode 1, a Cyberdemon on E1M8 that returns at the type test (p_enemy.c:1634) and a Baron on E1M8 whose
death lowers the tag-666 floor (p_enemy.c:1729-1734), in retail. A telefragged Cyberdemon stays solid until A_Fall
(S_CYBER_DIE6, info.c:831), so the player standing in it moves only after that.

Step 7 (group w32o): berserk packs picked up at full health: P_GivePower ignores P_GiveBody's result (p_inter.c:319-323),
so a pack at 100 health or more is taken with no health, a second pack resets the strength counter to 1, and above 100
the health is kept (P_GiveBody returns before its cap, p_inter.c:233-238). Nothing on this path reads the game mode.

Everything is built with tools/reference/e2_wad.py's room builder, script format and WAD set (imported read-only; e2_wad.py
is not edited and its own files and digests are unchanged). Nothing comes from any IWAD. The files are generated, not
committed: `files()` returns them, wire32_goldens.py writes them beside e2_wad.py's into its work directory, and
tests/reference/wire32_inputs.txt (DOOM-WIRE32-INPUTS-v1) holds the SHA-256 of each, which --check compares byte for
byte with a fresh generation.

  w32.wad      an IWAD with the rooms of ROOMS['w32'] in Episode 2 map slots (w32b.wad, w32c.wad and w32d.wad likewise).
  <ITEM>.lmp   one version-110 demo per item (e2_wad.py's lump writer).

`install()` registers ROOMS and ITEMS in e2_wad's tables in memory, for wire32_goldens.py.

    wire32_wad.py                 write tests/reference/wire32_inputs.txt
    wire32_wad.py --check         regenerate in memory and compare every digest (writes nothing)
    wire32_wad.py --out DIR       write every file under DIR
"""
import argparse, hashlib, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import e2_wad as WAD             # noqa: E402  the room builder, script format and WAD set (read-only)
import m6a_wad as W              # noqa: E402  the WAD writer (read-only)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/wire32_inputs.txt', 'DOOM-WIRE32-INPUTS-v1'
LAUNCHER, ROCKETS = 2003, 2046   # info.c: the rocket launcher (MT_MISC27) and a box of rockets (MT_MISC19)
SOULSPHERE = 2013                # info.c: MT_MISC12
CHAINSAW = 2005                  # info.c: the chainsaw (MT_MISC26)
PILLAR = 48                      # info.c: the tall techno pillar (MT_MISC48), MF_SOLID, radius 16


def float_step():
    """FLTSTEP: the player on a step 64 high; a Cacodemon on the floor west of it, facing it."""
    p = WAD.Room('fltstep', wall='M5WALLB')
    WAD.hall(p, 'LOW', -320, 256, ceil=256)
    WAD.hall(p, 'STEP', 256, 640, floor=64, ceil=256, fpic='M5FLAT3')
    p.thing(448, 0, WAD.WE, WAD.PLAYER)
    p.thing(64, 0, WAD.E, WAD.CACO)
    return p


def float_ledge():
    """FLTLEDGE: a Cacodemon on a ledge 96 high; a hall at floor 0, a doorway whose ceiling is 112, the player beyond
    against the far wall with invulnerability at his feet (so that the Cacodemon's balls do not end the run)."""
    p = WAD.Room('fltledge', wall='M5WALLB')
    WAD.hall(p, 'LEDGE', -320, -64, floor=96, ceil=256, fpic='M5FLAT4')
    WAD.hall(p, 'HALL', -64, 256, ceil=256)
    WAD.hall(p, 'DOOR', 256, 320, ceil=112, fpic='M5FLAT3')
    WAD.hall(p, 'ROOM', 320, 576, ceil=256)
    p.thing(552, 0, WAD.WE, WAD.PLAYER)
    p.thing(536, 0, WAD.WE, WAD.INVUL)
    p.thing(-192, 0, WAD.E, WAD.CACO)
    return p


def float_up():
    """FLTUP: a Cacodemon on a ledge 64 high; a pit at floor 0; the player on a balcony 128 high behind an
    ML_BLOCKMONSTERS line, against the far wall with invulnerability at his feet."""
    p = WAD.Room('fltup', wall='M5WALLB')
    WAD.hall(p, 'LEDGE', -448, -192, floor=64, ceil=320, fpic='M5FLAT4')
    pit = WAD.hall(p, 'PIT', -192, 320, ceil=320)
    bal = WAD.hall(p, 'BALCONY', 320, 448, floor=128, ceil=320, fpic='M5FLAT3')
    p.style(pit, bal, flags=WAD.ML_BLOCKMONSTERS)
    p.thing(424, 0, WAD.WE, WAD.PLAYER)
    p.thing(408, 0, WAD.WE, WAD.INVUL)
    p.thing(-320, 0, WAD.E, WAD.CACO)
    return p


def float_push():
    """FLTPUSH: FLTLEDGE's ledge and hall without the doorway; invulnerability, a rocket launcher and a box of rockets
    at the player's feet."""
    p = WAD.Room('fltpush', wall='M5WALLB')
    WAD.hall(p, 'LEDGE', -320, -64, floor=96, ceil=256, fpic='M5FLAT4')
    WAD.hall(p, 'HALL', -64, 576, ceil=256)
    p.thing(552, 0, WAD.WE, WAD.PLAYER)
    p.thing(536, 0, WAD.WE, WAD.INVUL)
    p.thing(528, 0, WAD.WE, LAUNCHER)
    p.thing(524, 0, WAD.WE, ROCKETS)
    p.thing(-192, 0, WAD.E, WAD.CACO)
    return p


def float_teleport():
    """FLTTELE: a Cacodemon on a ledge 96 high; the hall below crossed by a WR 97 teleport line (tag 1) at x 64 whose
    front faces the ledge; the landing (a teleport man) in a closed room of its own; the player east of the line."""
    p = WAD.Room('flttele', wall='M5WALLB')
    WAD.hall(p, 'LEDGE', -448, -192, floor=96, ceil=256, fpic='M5FLAT4')
    a = WAD.hall(p, 'HALLW', -192, 64, ceil=256)
    b = WAD.hall(p, 'HALLE', 64, 768, ceil=256)
    WAD.hall(p, 'LAND', -448, -64, 384, 640, ceil=256, tag=1, fpic='M5FLAT3')
    p.special(a, b, (64, 0), W.WR_TELEPORT, 1)
    p.thing(640, 0, WAD.WE, WAD.PLAYER)
    p.thing(-256, 512, WAD.E, WAD.TELEPORTMAN)
    p.thing(-320, 0, WAD.E, WAD.CACO)
    return p


def bite_high():
    """CACOHIGH: a Cacodemon on a ledge 64 deep and 64 high (its bottom 8 units above the player's top) behind an
    ML_BLOCKMONSTERS line; the player on the floor below, 50 units from it, facing it."""
    p = WAD.Room('cacohigh', wall='M5WALLB')
    ledge = WAD.hall(p, 'LEDGE', -160, -64, -32, 32, floor=64, ceil=256, fpic='M5FLAT4')
    hall = WAD.hall(p, 'HALL', -64, 256, ceil=256)
    p.style(ledge, hall, flags=WAD.ML_BLOCKMONSTERS)
    p.thing(-46, 0, WAD.WE, WAD.PLAYER)
    p.thing(-96, 0, WAD.E, WAD.CACO)
    return p


def stims(p, k, x0=752):
    """k stimpacks behind the player, never picked up: each spawn draws P_Random twice (P_SpawnMobj's lastlook,
    p_mobj.c:506, and the random start tic, p_mobj.c:788), so k sets the random index the later play starts from, and
    with it the tic at which a corpse respawns (p_mobj.c:450-470); k was chosen from genuine runs for an early respawn."""
    for i in range(k): p.thing(x0 - 8 * (i % 4), -24 + 16 * (i // 4), WAD.WE, WAD.STIM)


def float_free():
    """FLTFREE: a Cacodemon on a ledge 24 high in a corridor 64 wide (it can move only east and west); an imp at the west
    end behind an ML_BLOCKMONSTERS line; the player at the east end behind another, invulnerable, with REJECT hiding his
    sector from the Cacodemon's three (p_sight.c:312-325), so the Cacodemon never sees him, and he never fires (A_Look's sound
    target, p_enemy.c:609-614, is set only by P_NoiseAlert, p_pspr.c:256). The imp's fireball at the player hits the Cacodemon, which takes the imp as its target
    (p_inter.c:904-911), leaves the ledge at its height (p_enemy.c:332-333), kills the imp and, finding no player, goes
    back to its spawn state still in the air (p_enemy.c:704-712), where P_ZMovement's float rule reads the corpse every
    tic (p_mobj.c:263-279, 428-436). With respawnparm the corpse respawns (p_mobj.c:450-470), is removed (p_mobj.c:408)
    and freed at its next turn (p_tick.c:107-113); the float rule then reads freed memory."""
    p = WAD.Room('fltfree', wall='M5WALLB')
    isec = WAD.hall(p, 'ISEC', -384, -256, -32, 32, ceil=256, fpic='M5FLAT3')
    h1 = WAD.hall(p, 'HALL1', -256, 384, -32, 32, ceil=256)
    plat = WAD.hall(p, 'PLAT', 384, 448, -32, 32, floor=24, ceil=256, fpic='M5FLAT4')
    h2 = WAD.hall(p, 'HALL2', 448, 640, -32, 32, ceil=256)
    pl = WAD.hall(p, 'PSEC', 640, 784, -32, 32, ceil=256, fpic='M5FLAT3')
    p.style(isec, h1, flags=WAD.ML_BLOCKMONSTERS)
    p.style(h2, pl, flags=WAD.ML_BLOCKMONSTERS)
    for s in (h1, plat, h2): p.hide(s, pl)
    p.thing(720, 0, WAD.WE, WAD.PLAYER)
    p.thing(704, 0, WAD.WE, WAD.INVUL)
    p.thing(-320, 0, WAD.E, WAD.IMP)
    p.thing(420, 0, WAD.WE, WAD.CACO)
    stims(p, 8)
    return p


def float_keep():
    """FLTKEEP: FLTFREE's corridor, imp and hidden player, with the imp on a floor 64 high behind a step 64 high, a gap,
    and a strip whose ceiling is 92 east of the gap. The Cacodemon, its box under the strip and the step ahead, fails its
    move with floatok set (p_map.c:462-471, 477-478) and rises 4 units with MF_INFLOAT (p_enemy.c:298-307), and its
    P_ZMovement puts it back under the strip's ceiling (p_mobj.c:328-335): MF_INFLOAT stays set, and REJECT hides the
    imp from the hall and the strip, so the Cacodemon fights from there alone. When the imp's corpse is freed the
    Cacodemon, airborne in its spawn state with MF_INFLOAT, runs P_ZMovement every tic and never reads its target
    (p_mobj.c:263-269)."""
    p = WAD.Room('fltkeep', wall='M5WALLB')
    isec = WAD.hall(p, 'ISEC', -256, -160, -32, 32, floor=64, ceil=256, fpic='M5FLAT3')
    step = WAD.hall(p, 'STEP', -160, -96, -32, 32, floor=64, ceil=256, fpic='M5FLAT4')
    gap = WAD.hall(p, 'GAP', -96, -32, -32, 32, ceil=256)
    strip = WAD.hall(p, 'STRIP', -32, 32, -32, 32, ceil=92)
    hall = WAD.hall(p, 'HALL', 32, 640, -32, 32, ceil=256)
    pl = WAD.hall(p, 'PSEC', 640, 784, -32, 32, ceil=256, fpic='M5FLAT3')
    p.style(isec, step, flags=WAD.ML_BLOCKMONSTERS)
    p.style(hall, pl, flags=WAD.ML_BLOCKMONSTERS)
    for s in (step, gap, strip, hall): p.hide(s, pl)
    for s in (strip, hall): p.hide(s, isec)
    p.thing(720, 0, WAD.WE, WAD.PLAYER)
    p.thing(704, 0, WAD.WE, WAD.INVUL)
    p.thing(-208, 0, WAD.E, WAD.IMP)
    p.thing(420, 0, WAD.WE, WAD.CACO)
    stims(p, 7)
    return p


def float_crush():
    """FLTCRUSH: a Cacodemon on a ledge 32 high floats into a pit whose ceiling (193, odd, so the 2-unit steps of the
    crusher never put the Cacodemon's z exactly on its floor) is a WR fast crusher (77, tag 1); the player, behind an
    ML_BLOCKMONSTERS line and invulnerable, crosses the line. The ceiling presses the hovering Cacodemon down
    (P_ThingHeightClip, p_map.c:543-552) below its floor, by up to 48 units; its own P_ZMovement keeps it there while
    the gap is lower than its height (p_mobj.c:283-335), and puts it on the floor once the ceiling has risen."""
    p = WAD.Room('fltcrush', wall='M5WALLB')
    WAD.hall(p, 'LEDGE', -320, -192, -64, 64, floor=32, ceil=192, fpic='M5FLAT4')
    pit = WAD.hall(p, 'PIT', -192, 192, -64, 64, ceil=193, tag=1, fpic='M5FLAT3')
    a = WAD.hall(p, 'PSEC', 192, 320, -64, 64, ceil=192)
    b = WAD.hall(p, 'PSEC2', 320, 448, -64, 64, ceil=192)
    p.style(pit, a, flags=WAD.ML_BLOCKMONSTERS)
    p.special(a, b, (320, 0), 77, 1)
    p.thing(344, 0, WAD.WE, WAD.PLAYER)
    p.thing(360, 0, WAD.WE, WAD.INVUL)
    p.thing(-256, 0, WAD.E, WAD.CACO)
    return p


def caco_face():
    """CACOFACE: a Cacodemon and the player, invulnerable, across an ML_BLOCKMONSTERS line that is also a W1 plat line
    (10, tag 2, the lift east of the player); the player strafes, so A_HeadAttack's A_FaceTarget (p_enemy.c:957) turns
    the Cacodemon from where the attack state's two A_FaceTarget calls left it; its balls cross the plat line, which
    P_CrossSpecialLine ignores for MT_HEADSHOT (p_spec.c:505-514)."""
    p = WAD.Room('cacoface', wall='M5WALLB')
    h = WAD.hall(p, 'HALL', -64, 256, -192, 192, ceil=192)
    ps = WAD.hall(p, 'PSEC', 256, 512, -192, 192, ceil=192)
    WAD.hall(p, 'LIFT', 512, 576, -64, 64, floor=64, ceil=192, tag=2, fpic='M5FLAT4')
    p.special(h, ps, (256, 0), 10, 2)
    p.style(h, ps, flags=WAD.ML_BLOCKMONSTERS)
    p.thing(448, 0, WAD.WE, WAD.PLAYER)
    p.thing(432, 0, WAD.WE, WAD.INVUL)
    p.thing(0, 0, WAD.E, WAD.CACO)
    return p


def caco_sky():
    """CACOSKY: a Cacodemon behind an ML_BLOCKMONSTERS line under a sky ceiling (128); a window sector 32 deep whose
    ceiling is 32; the player, invulnerable, beyond it. A ball at height 32 meets the window's line while its centre is
    still under the sky: the line limits tmceilingz and sets ceilingline (p_map.c:227-231, 400), its back sector (the higher sector index)
    has the sky ceiling, so P_XYMovement removes the ball with no explosion (p_mobj.c:173-187)."""
    p = WAD.Room('cacosky', wall='M5WALLB')
    WAD.hall(p, 'WINDOW', 0, 32, -64, 64, ceil=32, fpic='M5FLAT3')
    oa = WAD.hall(p, 'OUTA', -320, -128, -64, 64, ceil=128, cpic='F_SKY1')
    ob = WAD.hall(p, 'OUTB', -128, 0, -64, 64, ceil=128, cpic='F_SKY1')
    WAD.hall(p, 'IN', 32, 320, -64, 64, ceil=128)
    p.style(oa, ob, flags=WAD.ML_BLOCKMONSTERS)
    p.thing(288, 0, WAD.WE, WAD.PLAYER)
    p.thing(272, 0, WAD.WE, WAD.INVUL)
    p.thing(-192, 0, WAD.E, WAD.CACO)
    return p


def float_rise():
    """FLTRISE: a sleeping Cacodemon on a ledge 64 high beside a niche holding a barrel under a slow crusher (73, tag 1);
    a corridor 64 wide at floor 24 east of the ledge, crossed by a strip 16 wide at floor 24 under a fast crusher (77,
    tag 2; ceiling 193, odd, so the 2-unit steps never put the Cacodemon's z on its floor); a pillar beyond the strip; the
    player behind an ML_BLOCKMONSTERS line, REJECT hiding his sectors from the Cacodemon's (p_sight.c:312-325). The
    crusher kills the barrel (P_DamageMobj(thing,NULL,NULL,10), p_map.c:1298-1300, so its target stays NULL), the barrel
    dies with a quarter of its height (p_inter.c:681) and is not gibbed before its A_Explode (p_map.c:1260-1278; the
    crusher slows to CEILSPEED/8 while crushing, p_ceilng.c:147-154), which passes the NULL target as the source
    (p_enemy.c:1600): the blast thrusts the Cacodemon off the ledge (p_inter.c:806-821) and leaves its target NULL
    (p_inter.c:904-910), so it hovers with no target, and P_ZMovement's float rule tests the pointer and reads nothing
    (p_mobj.c:263-264). It drifts with no friction (p_mobj.c:204-205) until the pillar stops it with its box 4 units into
    the strip. The player stops the barrel's crusher (74, tag 1), starts the strip's, and stops it (74, tag 2, stasis)
    when it has pressed the Cacodemon 45 units below its floor (P_ThingHeightClip, p_map.c:543-552); his pistol shot
    wakes it (P_NoiseAlert, p_pspr.c:256; A_Look, p_enemy.c:609-614). Its move east fails with no opening and its move
    west, out of the strip and over the ledge, has the opening but not the step (p_map.c:462-478), so the float branch
    raises it 4 units (p_enemy.c:298-307): more than 24 below its floor with its top above its ceiling, until its next
    P_ZMovement puts it back (p_mobj.c:283-335), every third tic."""
    p = WAD.Room('fltrise', wall='M5WALLB')
    niche = WAD.hall(p, 'NICHE', -80, -48, -16, 16, floor=64, ceil=128, tag=1, fpic='M5FLAT3')
    ledge = WAD.hall(p, 'LEDGE', -48, 0, -32, 32, floor=64, ceil=192, fpic='M5FLAT4')
    hall = WAD.hall(p, 'HALL', 0, 64, -32, 32, floor=24, ceil=192)
    strip = WAD.hall(p, 'STRIP', 64, 80, -32, 32, floor=24, ceil=193, tag=2, fpic='M5FLAT3')
    hall2 = WAD.hall(p, 'HALL2', 80, 128, -32, 32, floor=24, ceil=192)
    pa = WAD.hall(p, 'PA', 128, 176, -64, 64, ceil=192)
    pb = WAD.hall(p, 'PB', 176, 224, -64, 64, ceil=192)
    pb2 = WAD.hall(p, 'PB2', 224, 240, -64, 64, ceil=192)
    pc = WAD.hall(p, 'PC', 240, 288, -64, 64, ceil=192)
    pd = WAD.hall(p, 'PD', 288, 416, -64, 64, ceil=192)
    p.style(hall2, pa, flags=WAD.ML_BLOCKMONSTERS)
    p.special(pc, pd, (288, 0), 73, 1)
    p.special(pb2, pc, (240, 0), 74, 1)
    p.special(pb, pb2, (224, 0), 77, 2)
    p.special(pa, pb, (176, 0), 74, 2)
    for s in (niche, ledge, hall, strip, hall2):
        for q in (pa, pb, pb2, pc, pd): p.hide(s, q)
    p.thing(304, 0, WAD.WE, WAD.PLAYER)
    p.thing(-56, 0, WAD.E, WAD.BARREL)
    p.thing(84, 0, WAD.E, PILLAR)
    p.thing(-1, 0, WAD.WE, WAD.CACO)
    return p


def soul_split():
    """SOULSPL: a Lost Soul charging east at the player through a row of stimpacks 64 apart, whose boxes (radius 20)
    leave no gap for its own (radius 16): its momx of 20 is above MAXMOVE/2, so each tic's move is two halves of 10
    (p_mobj.c:150-165); every charge after the first slams a stimpack in its first half (PIT_CheckThing slams any
    MF_SPECIAL thing, p_map.c:257, 274-287; P_DamageMobj returns for a thing without MF_SHOOTABLE, p_inter.c:786-787),
    and the second half, its momentum zeroed, still moves 10 through the stimpack (p_mobj.c:166-191). The player has full
    health, so he picks up no stimpack (P_GiveBody, p_inter.c:233-234)."""
    p = WAD.Room('soulspl', wall='M5WALLA')
    WAD.hall(p, 'HALL', -64, 768, ceil=160)
    p.thing(704, 0, WAD.WE, WAD.PLAYER)
    for x in range(224, 609, 64): p.thing(x, 0, WAD.E, WAD.STIM)
    p.thing(192, 0, WAD.E, WAD.SKULL)
    return p


def soul_saw():
    """SOULSAW: the player picks up a chainsaw at his feet (P_GiveWeapon makes it the pending weapon, p_inter.c:216)
    and holds attack; a Lost Soul charges east at him from beyond two stimpacks. A_Saw (p_pspr.c:502-543) runs in
    P_PlayerThink before the thinkers (p_tick.c:150-152) and hits the charging soul: P_DamageMobj zeroes its momenta
    (p_inter.c:793-796) and adds no thrust for the chainsaw (806-811), no pain while MF_SKULLFLY (894-895), and the soul's
    own P_XYMovement then ends the charge (p_mobj.c:122-131)."""
    p = WAD.Room('soulsaw', wall='M5WALLA')
    WAD.hall(p, 'HALL', -64, 768, ceil=160)
    p.thing(704, 0, WAD.WE, WAD.PLAYER)
    p.thing(672, 0, WAD.E, CHAINSAW)
    for x in range(416, 481, 64): p.thing(x, 0, WAD.E, WAD.STIM)
    p.thing(384, 0, WAD.E, WAD.SKULL)
    return p


def soul_teleport():
    """SOULTELE: a Lost Soul charging east crosses a WR 97 teleport line from its front side (monsters may use it,
    p_spec.c:521-535; EV_Teleport, p_telept.c:47-131): the destination's momenta are zeroed and MF_SKULLFLY kept
    (125), the second half of the split move goes on from the destination (p_mobj.c:150-191), and the soul's next
    P_XYMovement ends the charge (122-131)."""
    p = WAD.Room('soultele', wall='M5WALLA')
    w = WAD.hall(p, 'WEST', -64, 320, ceil=160)
    e = WAD.hall(p, 'EAST', 320, 768, ceil=160)
    WAD.hall(p, 'DEST', 320, 768, 128, 384, ceil=160, tag=1, fpic='M5FLAT3')
    p.special(w, e, (320, 0), 97, 1)
    p.thing(704, 0, WAD.WE, WAD.PLAYER)
    p.thing(544, 256, WAD.SO, WAD.TELEPORTMAN)
    p.thing(0, 0, WAD.E, WAD.SKULL)
    return p


def soul_gibs():
    """SOULGIB: a Lost Soul asleep in a niche 72 high that REJECT hides from the player's sectors (p_sight.c:312-325);
    the player crosses a WR 77 line that starts a fast crusher there (no slowing while crushing, p_ceilng.c:147-154). The
    crusher's damage kills the soul (p_map.c:1298-1300), whose height is quartered (p_inter.c:681), and before its death
    states reach S_NULL the gap falls below that height: PIT_ChangeSector puts a thing with health at most 0 into S_GIBS
    (p_map.c:1261-1275), whose duration is -1 (info.c:1031), so the soul is never removed."""
    p = WAD.Room('soulgib', wall='M5WALLA')
    a = WAD.hall(p, 'START', -64, 128, -64, 64, ceil=128)
    b = WAD.hall(p, 'HALL', 128, 384, -64, 64, ceil=128)
    n = WAD.hall(p, 'NICHE', 384, 448, -32, 32, ceil=72, tag=1, fpic='M5FLAT3')
    p.special(a, b, (128, 0), 77, 1)
    p.hide(n, a); p.hide(n, b)
    p.thing(96, 0, WAD.E, WAD.PLAYER)
    p.thing(416, 0, WAD.WE, WAD.SKULL)
    return p


def soul_attacker():
    """SOULATK: the player crosses a WR 73 line that starts a slow crusher 1,024 high over both sectors and stands still;
    a Lost Soul's slams kill him (player->attacker is the soul, p_inter.c:874; a dead player takes no more damage,
    789-790), and long after, the crusher kills the soul hovering near his body; at S_NULL it is removed (p_mobj.c:65)
    and P_RunThinkers frees it at its next turn (p_tick.c:107-113). P_DeathThink, which turns the dead player toward
    his attacker every tic (p_user.c:200-205), then reads the freed soul: the T row attacker_freed."""
    p = WAD.Room('soulatk', wall='M5WALLA')
    a = WAD.hall(p, 'START', -128, 0, -64, 64, ceil=1024, tag=1)
    b = WAD.hall(p, 'HALL', 0, 512, -128, 128, ceil=1024, tag=1, fpic='M5FLAT3')
    p.special(a, b, (0, 0), 73, 1)
    p.thing(-8, 0, WAD.E, WAD.PLAYER)
    p.thing(384, 0, WAD.WE, WAD.SKULL)
    return p


def soul_clip():
    """SOULCLIP: SOULATK's two sectors under a slow crusher 1,024 high (WR 73, tag 1, started by the player at once) with
    a grid of stimpacks 64 apart over the hall, so that a Lost Soul anywhere in it overlaps one (radius 20 and 16): a
    monster without MF_PICKUP walks over them (p_map.c:331-339). When the soul's A_SkullAttack sets MF_SKULLFLY
    (p_enemy.c:1429), the crusher's thinker, later in the list, moves the ceiling that same tic and P_ChangeSector clips
    every thing in the sector's blocks (p_map.c:1257-1263, 1330-1342): P_ThingHeightClip's P_CheckPosition at the soul's
    own position (p_map.c:536) slams the stimpack (p_map.c:274-287). The slam's spawn state runs A_Look, which sees the
    player and enters the see state, whose A_Chase, MF_JUSTATTACKED still set, calls P_NewChaseDir (p_enemy.c:716-722)
    and moves the soul inside the clip; the clip then stores the last P_CheckPosition's tmfloorz and tmceilingz
    (p_map.c:538-539). The player has full health, so he picks up no stimpack (P_GiveBody, p_inter.c:233-234)."""
    p = WAD.Room('soulclip', wall='M5WALLA')
    a = WAD.hall(p, 'START', -128, 0, -64, 64, ceil=1024, tag=1)
    b = WAD.hall(p, 'HALL', 0, 512, -128, 128, ceil=1024, tag=1, fpic='M5FLAT3')
    p.special(a, b, (0, 0), 73, 1)
    p.thing(-8, 0, WAD.E, WAD.PLAYER)
    for x in range(32, 481, 64):
        for y in range(-96, 97, 64): p.thing(x, y, WAD.E, WAD.STIM)
    p.thing(384, 0, WAD.WE, WAD.SKULL)
    return p


def soul_nest():
    """SOULNEST: a hall at floor 0 under a slow crusher 1,024 high (WR 73, tag 1, on the ledge where the player starts)
    and a stimpack grid, as SOULCLIP's; east of it a ledge 64 high whose step line is a W1 plat line (10, tag 2; a pad
    north of the ledge). The Lost Soul presses against the step, rising 4 units a failed move with MF_INFLOAT
    (p_enemy.c:298-307). When its A_SkullAttack comes there, the crusher's clip slams the stimpack under it (p_map.c:536,
    274-287) and the nested A_Chase's move toward the player fails at the step with floatok set, so the float branch
    returns true and P_NewChaseDir stops (p_enemy.c:298-307, 349-357): the clip stores that failed attempt's tmfloorz,
    the ledge's 64, at a position whose own floor is 0 (p_map.c:538-539). Later the nested move succeeds across the step
    line into the next block: P_TryMove relinks the soul at the head of that block (p_map.c:497, p_maputl.c:436-441), so
    P_BlockThingsIterator goes on along the new block's list (p_maputl.c:529-534) and the old block's stimpacks after
    the soul are not clipped that tic (their ceilingz is the previous tic's); the crossing of the plat line, a monster's
    W1 10, starts the plat and clears the line at once (p_spec.c:520-534, 579-583)."""
    p = WAD.Room('soulnest', wall='M5WALLA')
    h = WAD.hall(p, 'HALL', 0, 384, -128, 128, ceil=1024, tag=1, fpic='M5FLAT3')
    l1 = WAD.hall(p, 'L1', 384, 448, -128, 128, floor=64, ceil=1024)
    l2 = WAD.hall(p, 'L2', 448, 576, -128, 128, floor=64, ceil=1024)
    WAD.hall(p, 'PLAT', 512, 576, 128, 160, floor=88, ceil=192, tag=2, fpic='M5FLAT4')
    p.special(l1, l2, (448, 0), 73, 1)
    p.special(h, l1, (384, 0), 10, 2)
    p.thing(470, 0, WAD.WE, WAD.PLAYER)
    for x in range(32, 353, 64):
        for y in range(-96, 97, 64): p.thing(x, y, WAD.E, WAD.STIM)
    for i in range(6): p.thing(560 - 8 * (i % 3), -100 + 16 * (i // 3), WAD.WE, WAD.STIM)
    p.thing(300, 0, WAD.E, WAD.SKULL)
    return p


def chase_freed():
    """CHASEFRE: a Baron of Hell facing away from the player, between him and a Lost Soul. The soul's charge at the player
    slams the Baron, which wakes with the soul as its target (p_inter.c:904-914) and kills it with its claw; the player
    meanwhile walks north into an alcove, crossing a WR slow crusher line (73) over the hall, and west into a pocket out
    of the Baron's sight. A_Chase finds its target dead, P_LookForPlayers finds nobody and the Baron returns to its spawn
    state keeping the soul as its target (p_enemy.c:704-712); the soul's S_NULL removes and frees it (p_mobj.c:65,
    p_tick.c:107-113). The crusher's damage has no source and never retargets (p_map.c:1300, p_inter.c:904-906); its pain
    sends the Baron to its see state, whose A_Chase reads the freed soul (p_inter.c:894-899, p_enemy.c:704-705)."""
    p = WAD.Room('chasefre', wall='M5WALLA')
    h = WAD.hall(p, 'HALL', 0, 512, 0, 128, ceil=128, tag=1, fpic='M5FLAT3')
    a = WAD.hall(p, 'ALC', 256, 320, 128, 320, ceil=128)
    WAD.hall(p, 'POCKET', 64, 256, 256, 320, ceil=128)
    p.special(h, a, (288, 128), 73, 1)
    p.thing(288, 64, WAD.N, WAD.PLAYER)
    p.thing(400, 64, WAD.E, WAD.BARON)
    p.thing(448, 64, WAD.WE, WAD.SKULL)
    return p


def soul_wake():
    """SOULWAKE: a Lost Soul at the west end of a hall, the player at the east end, and between them a sleeping Demon 40
    units north of the soul's line, facing west, away from the player. The soul's charge east is blocked by the Demon's
    box (blockdist 46, p_map.c:257-264) while their centres are more than 46 apart on x; the slam's damage misses its
    pain draw (p_inter.c:894-899) and, the Demon being in its spawn state, sends it to its see state (p_inter.c:904-914),
    whose A_Chase finds the soul outside P_CheckMeleeRange's 60 (p_enemy.c:173-191) and moves through P_NewChaseDir
    (p_enemy.c:764-767): that P_CheckPosition makes the Demon tmthing (p_map.c:388), so PIT_CheckThing's epilogue zeroes
    the Demon's momenta, wiping the slam's thrust, and puts it back in its spawn state, whose A_Look resets its threshold
    (p_map.c:279-284, p_enemy.c:608); the soul keeps MF_SKULLFLY and its momz, its momx zeroed by the failed move
    (p_mobj.c:189-190), and its charge ends at its next turn (p_mobj.c:122-131). A later slam whose pain draw hits is the
    ordinary epilogue on the soul. No first attack state of a monster spawns a missile (A_FaceTarget, info.c:621, 640,
    673, 725), so a woken victim's chase step never makes a missile tmthing."""
    p = WAD.Room('soulwake', wall='M5WALLA')
    WAD.hall(p, 'HALL', -64, 768, -128, 128, ceil=160)
    p.thing(420, 0, WAD.WE, WAD.PLAYER)
    p.thing(300, 40, WAD.WE, WAD.DEMON)
    p.thing(0, 0, WAD.E, WAD.SKULL)
    return p


def soul_wake_clip():
    """SOULWCLP: a Lost Soul in a corner sector 48 square at floor 0 under a slow crusher 1,024 high (WR 73, tag 1, crossed
    by the player at once), boxed in by the two walls and a sleeping Demon whose box overlaps its own (placed so; floor 16
    around the corner), facing away from the player; fastparm, so A_Chase's movecount does not hold back the charge
    (p_enemy.c:738-742). The soul's A_SkullAttack sets MF_SKULLFLY (p_enemy.c:1429) and the crusher's thinker, later that
    tic, clips it: P_ThingHeightClip's P_CheckPosition at its own position slams the Demon (p_map.c:536, 274-287), whose
    missed pain draw sends it to its see state and a chase step east (p_inter.c:894-914, p_enemy.c:764-767). The epilogue
    acts on the Demon (tmthing, p_map.c:279-284); the soul keeps MF_SKULLFLY and its charge momenta, and the clip stores
    the Demon's last check's tmfloorz and tmceilingz as the soul's (p_map.c:538-539): floorz 16, and the soul, on its
    floor, rises to it (p_map.c:543-546). One stimpack far east sets the random index."""
    p = WAD.Room('soulwclp', wall='M5WALLA')
    WAD.hall(p, 'CORNER', 0, 48, 0, 48, ceil=1024, tag=1, fpic='M5FLAT3')
    p.sector('R', [(48, 0, 320, 48), (0, 48, 320, 320)], floor=16, ceil=1024, light=192, fpic='M5FLAT1', cpic='M5FLAT2')
    a = WAD.hall(p, 'P1', 320, 448, 0, 320, floor=16, ceil=1024)
    b = WAD.hall(p, 'P2', 448, 576, 0, 320, floor=16, ceil=1024)
    p.special(a, b, (448, 160), 73, 1)
    p.thing(456, 200, WAD.WE, WAD.PLAYER)
    p.thing(56, 56, 225, WAD.DEMON)
    p.thing(16, 16, 45, WAD.SKULL)
    p.thing(560, 300, WAD.WE, WAD.STIM)
    return p


def wake_line(launcher=False):
    """WAKEHIT and WAKEROCK: halls A, B, C, D west to east; a W1 plat line (10, tag 1) between C and D at x 64, the lift
    north of D; a sleeping Baron (painchance 50) in C 4 units west of the line, facing east, away from the player at the
    west end of A. Two ML_SOUNDBLOCK lines (A|B, B|C) keep the weapon's P_NoiseAlert out of C and D (p_enemy.c:141-147),
    and REJECT hides C, D and the lift from A and B, so the Baron never sees the player: A_Chase's P_CheckMeleeRange and
    P_CheckMissileRange fail without a draw (p_enemy.c:188, 201; p_sight.c:320), and P_NewChaseDir, the turnaround (west)
    refused, tries the Baron's old movedir, east, zeroed by P_SpawnMobj (p_enemy.c:378-379, 416-418, 441-444; p_mobj.c:491). A hit in
    the Baron's first stand frame (S_BOSS_STND, its spawn state) wakes it. With `launcher` a rocket launcher lies in the
    player's path."""
    p = WAD.Room('wakeline', wall='M5WALLA')
    a = WAD.hall(p, 'A', -512, -320)
    b = WAD.hall(p, 'B', -320, -192)
    c = WAD.hall(p, 'C', -192, 64)
    d = WAD.hall(p, 'D', 64, 512)
    lift = WAD.hall(p, 'LIFT', 128, 256, 128, 192, floor=64, ceil=192, tag=1, fpic='M5FLAT3')
    p.style(a, b, flags=WAD.ML_SOUNDBLOCK)
    p.style(b, c, flags=WAD.ML_SOUNDBLOCK)
    p.special(c, d, (64, 0), 10, 1)
    for s in (c, d, lift):
        for q in (a, b): p.hide(s, q)
    p.thing(-480, 0, WAD.E, WAD.PLAYER)
    if launcher:
        p.thing(-456, 0, WAD.E, LAUNCHER)
    p.thing(60, 0, WAD.E, WAD.BARON)
    return p


def cyber_edge():
    """CYBEDGE: the player walks east toward a Cyberdemon (radius 40) asleep in a hall REJECT hides from his. A thing is
    linked into the block its centre lies in (p_maputl.c:424-443), and P_CheckPosition widens the mover's box by
    MAXRADIUS, 32 (p_map.c:416-423, p_local.h:51): the Cyberdemon's block first falls within the player's widened box when
    his centre reaches x 272, while their boxes touch from x 266 (blockdist 56, p_map.c:261-264), so he walks up to 6
    units into its box before PIT_CheckThing blocks him."""
    p = WAD.Room('cybedge', wall='M5WALLC')
    a = WAD.hall(p, 'A', -64, 304, ceil=192)
    b = WAD.hall(p, 'B', 304, 576, ceil=192, fpic='M5FLAT3')
    p.hide(a, b)
    p.thing(64, 0, WAD.E, WAD.PLAYER)
    p.thing(322, 0, WAD.E, WAD.CYBER)
    return p


def cyber_box():
    """CYBBOX: a W1 floor line (58, raise 24, tag 1) crossed by the player starts a floor under the edge of a Cyberdemon
    asleep in a hall REJECT hides from his; its box reaches 4 units over the floor's sector, but its centre's block lies
    outside the sector's block box, widened by MAXRADIUS, 32 (p_setup.c:560-572): P_ChangeSector clips only the things
    of those blocks (p_map.c:1331-1334), so the Cyberdemon keeps floorz 0 while the floor rises."""
    p = WAD.Room('cybbox', wall='M5WALLC')
    b = WAD.hall(p, 'B', -64, 224, ceil=192, fpic='M5FLAT3')
    lift = WAD.hall(p, 'LIFT', 224, 288, ceil=192, tag=1, fpic='M5FLAT4')
    a2 = WAD.hall(p, 'A2', 288, 448, ceil=192)
    a1 = WAD.hall(p, 'A1', 448, 576, ceil=192)
    p.special(a2, a1, (448, 0), 58, 1)
    for s in (a1, a2, lift): p.hide(b, s)
    p.thing(512, 0, WAD.WE, WAD.PLAYER)
    p.thing(188, 0, WAD.WE, WAD.CYBER)
    return p


def cyber_stomp():
    """CYBSTOMP: the player crosses a WR 97 teleport line whose destination is 52 units from a Cyberdemon asleep in a
    hall REJECT hides from his. P_TeleportMove widens its block box by MAXRADIUS, 32 (p_map.c:155-158), which reaches no
    block holding the Cyberdemon, so PIT_StompThing never sees it (p_map.c:88-105): the player lands 4 units inside its
    box and nothing is killed."""
    p = WAD.Room('cybstomp', wall='M5WALLC')
    a1 = WAD.hall(p, 'A1', -64, 0, ceil=192)
    a2 = WAD.hall(p, 'A2', 0, 208, ceil=192)
    d = WAD.hall(p, 'DEST', 208, 304, ceil=192, tag=1, fpic='M5FLAT4')
    b = WAD.hall(p, 'B', 304, 576, ceil=192, fpic='M5FLAT3')
    p.special(a1, a2, (0, 0), 97, 1)
    for s in (a1, a2, d): p.hide(b, s)
    p.thing(-32, 0, WAD.E, WAD.PLAYER)
    p.thing(270, 0, WAD.E, WAD.TELEPORTMAN)
    p.thing(322, 0, WAD.E, WAD.CYBER)
    return p


def cyber_volley():
    """CYBVOLL: a Cyberdemon sees the player, who strafes slowly, and fires its volley (info.c:820-825): A_CyberAttack
    tests only the target pointer, turns with A_FaceTarget and fires (p_enemy.c:969-976). The first rocket kills the
    player and the second and third go at his body."""
    p = WAD.Room('cybvoll', wall='M5WALLC')
    WAD.hall(p, 'HALL', -64, 400, -256, 256, ceil=192)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(160, 0, WAD.WE, WAD.CYBER)
    return p


def cyber_freed():
    """CYBFREE: a Cyberdemon asleep in a hall REJECT hides from the player's, between him and a Lost Soul (fastparm: the
    soul's missile check is not held by its movecount, p_enemy.c:738-740). The soul's charge slams the Cyberdemon, which
    takes it as its target in its spawn state and enters its see state (p_inter.c:904-914); its first rocket kills the
    soul, which is removed at S_NULL and freed at its next turn (p_mobj.c:65, p_tick.c:107-113) while the volley goes on:
    A_CyberAttack, testing only the pointer (p_enemy.c:971-972), turns toward the freed soul (A_FaceTarget,
    p_enemy.c:974): the T row face_freed. The player steps onto an invulnerability sphere at once (p_inter.c:488-493)."""
    p = WAD.Room('cybfree', wall='M5WALLC')
    pl = WAD.hall(p, 'P', -64, 64, -64, 64, ceil=192)
    s2 = WAD.hall(p, 'S2', 64, 512, -64, 64, ceil=192, fpic='M5FLAT3')
    WAD.hall(p, 'S1', 512, 704, -64, 64, ceil=192, fpic='M5FLAT4')
    p.hide(s2, pl)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(24, 0, WAD.E, WAD.INVUL)
    p.thing(256, 0, WAD.E, WAD.CYBER)
    p.thing(640, 0, WAD.WE, WAD.SKULL)
    return p



def boss_rocket():
    """BOSSLATE and BOSSSOON: e2_wad.boss_room's Cyberdemon (a WR 97 teleport onto it telefrags it, p_map.c:102-105)
    with a rocket launcher on the player's path. In the arena the player fires at its east wall: from about 54 units the rocket,
    a thinker added after the Cyberdemon's, flies one turn and explodes in its next (P_XYMovement, p_mobj.c:174-191);
    against the wall it explodes at its spawn (P_CheckMissileSpawn, p_mobj.c:865-881). Either blast kills the player
    (P_RadiusAttack, 128 less the distance, p_map.c:1164-1199)."""
    p = WAD.boss_room(WAD.CYBER)
    p.thing(64, 0, WAD.E, LAUNCHER)
    return p


def boss_two():
    """BOSSTWO: a WR 97 teleport (tag 1) onto a Cyberdemon in ARENA1, then from ARENA1 a WR 97 teleport (tag 2) onto a
    second Cyberdemon in ARENA2, which no two-sided line joins to the rest (no sight, no P_NoiseAlert path; the player
    never fires)."""
    p = WAD.Room('bosstwo', wall='M5WALLC')
    s = WAD.hall(p, 'START', -64, 128, -64, 64)
    t = WAD.hall(p, 'TELE', 128, 256, -64, 64, fpic='M5FLAT7')
    p.special(s, t, (128, 0), W.WR_TELEPORT, 1)
    a = WAD.hall(p, 'ARENA1', 512, 704, -128, 128, ceil=192, tag=1, fpic='M5FLAT8')
    b = WAD.hall(p, 'GATE', 704, 768, -128, 128, ceil=192, fpic='M5FLAT7')
    p.special(a, b, (704, 0), W.WR_TELEPORT, 2)
    WAD.hall(p, 'ARENA2', 1024, 1280, -128, 128, ceil=192, tag=2, fpic='M5FLAT8')
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    for x in (640, 1152):
        p.thing(x, 0, WAD.E, WAD.TELEPORTMAN)
        p.thing(x, 0, WAD.WE, WAD.CYBER)
    return p


def boss_floor(kind):
    """CYBE1M8 and BOSSE1M8: e2_wad.boss_room with `kind` and a sector 32 high, tagged 666, north of the start hall: the
    episode 1 rule lowers it to its lowest neighbour (EV_DoFloor lowerFloorToLowest, p_enemy.c:1729-1734)."""
    p = WAD.boss_room(kind)
    WAD.hall(p, 'BOSSFLR', -64, 128, 64, 128, floor=32, tag=666, fpic='M5FLAT4')
    return p


def berserk_full():
    """BERFULL: berserk packs at x 64, 320 and 600 and a soulsphere at 480 on the player's path."""
    p = WAD.Room('berfull', wall='M5WALLE')
    WAD.hall(p, 'HALL', -64, 1024)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    for x in (64, 320, 600):
        p.thing(x, 0, WAD.E, WAD.BERSERK)
    p.thing(480, 0, WAD.E, SOULSPHERE)
    return p


ROOMS = {
    'w32': {'E2M1': float_step, 'E2M2': float_ledge, 'E2M3': float_up, 'E2M4': float_push, 'E2M5': float_teleport,
            'E2M6': bite_high},
    'w32b': {'E2M1': float_free, 'E2M2': float_keep, 'E2M3': float_crush, 'E2M4': caco_face, 'E2M5': caco_sky},
    'w32c': {'E2M1': float_rise},
    'w32d': {'E2M1': soul_split, 'E2M2': soul_saw, 'E2M3': soul_teleport, 'E2M4': soul_gibs, 'E2M5': soul_attacker},
    'w32e': {'E2M1': soul_clip},
    'w32f': {'E2M1': soul_nest},
    'w32g': {'E2M1': chase_freed},
    'w32h': {'E2M1': soul_wake, 'E2M2': soul_wake_clip},
    'w32i': {'E2M1': wake_line, 'E2M2': lambda: wake_line(launcher=True)},
    'w32j': {'E2M1': cyber_edge, 'E2M2': cyber_box, 'E2M3': cyber_stomp, 'E2M4': cyber_volley, 'E2M5': cyber_freed},
    'w32k': {'E2M8': boss_rocket},
    'w32l': {'E2M8': boss_two},
    'w32m': {'E2M8': lambda: WAD.boss_room(WAD.CYBER), 'E1M8': lambda: boss_floor(WAD.CYBER)},
    'w32n': {'E1M8': lambda: boss_floor(WAD.BARON)},
    'w32o': {'E2M1': berserk_full},
}
ITEMS = {
    'FLTSTEP': WAD.item('w32', 1, ['idle 250'],
                        'a Cacodemon blocked by a step 64 high rises 4 units a move with MF_INFLOAT, crosses, and is put on '
                        'the step by P_ZMovement; registered'),
    'FLTLEDGE': WAD.item('w32', 2, ['cmd 2 25 0 0 0', 'idle 400'],
                         'a Cacodemon leaves a ledge 96 high at that height, lowers itself under a doorway 112 high, and '
                         'floats down to its target once near; registered'),
    'FLTUP': WAD.item('w32', 3, ['cmd 2 25 0 0 0', 'idle 350'],
                      'a Cacodemon off a ledge 64 high floats up toward the player on a balcony 128 high; registered'),
    'FLTPUSH': WAD.item('w32', 4, ['cmd 2 25 0 0 0', 'idle 150', 'cmd 300 0 0 0 ATTACK'],
                        'a hovering Cacodemon hit by rockets drifts with no friction, and killed it falls; registered'),
    'CACOHIGH': WAD.item('w32', 6, ['idle 200'],
                         'a Cacodemon whose bottom is above the player\'s top bites him: P_CheckMeleeRange has no height test; '
                         'registered'),
    'FLTTELE': WAD.item('w32', 5, ['idle 250'],
                        'a hovering Cacodemon crosses a WR 97 teleport line, lands on its floor and stays there; '
                        'registered'),
    'FLTFREE': WAD.item('w32b', 1, ['cmd 2 25 0 0 0', 'idle 1200'],
                        'a Cacodemon hovering in its spawn state keeps a killed imp as its target; the corpse respawns '
                        '(respawnparm) and is freed, and the float rule reads it; registered', respawn=1),
    'FLTKEEP': WAD.item('w32b', 2, ['cmd 2 25 0 0 0', 'idle 1760'],
                        'a Cacodemon held in the air with MF_INFLOAT keeps a killed imp as its target; the corpse '
                        'respawns (respawnparm) and is freed, and the float rule never reads it; registered', respawn=1),
    'FLTCRUSH': WAD.item('w32b', 3, ['cmd 2 25 0 0 0', 'idle 60', 'cmd 8 25 0 0 0', 'idle 160'],
                         'a fast crusher presses a hovering Cacodemon below its floor and lets it up; registered'),
    'CACOFACE': WAD.item('w32b', 4, ['cmd 2 25 0 0 0'] + ['cmd 12 0 24 0 0', 'cmd 12 0 -24 0 0'] * 8 + ['idle 20'],
                         'a Cacodemon turns to a strafing player in A_HeadAttack; its balls cross a W1 plat line '
                         'inertly; registered'),
    'CACOSKY': WAD.item('w32b', 5, ['cmd 2 25 0 0 0', 'idle 150'],
                        'a Cacodemon ball meets a line whose back sector has a sky ceiling and is removed with no '
                        'explosion; registered'),
    'FLTRISE': WAD.item('w32c', 1, ['cmd 6 25 0 0 0', 'idle 100', 'cmd 6 25 0 0 0', 'idle 74', 'cmd 6 25 0 0 0', 'idle 8',
                                    'cmd 1 0 0 0 ATTACK', 'idle 150'],
                        'a Cacodemon thrown off a ledge by a barrel\'s blast hovers with no target; a crusher stopped low '
                        'keeps it pressed below its floor, and woken, its float branch raises it past its ceiling; '
                        'registered'),
    'SOULSPL': WAD.item('w32d', 1, ['idle 400'],
                        'a charging Lost Soul slams a stimpack in the first half of a split move and the second half still '
                        'moves it; registered'),
    'SOULSAW': WAD.item('w32d', 2, ['cmd 3 25 0 0 0', 'cmd 400 0 0 0 ATTACK'],
                        'the chainsaw hits a charging Lost Soul: momenta zeroed, no thrust, no pain, and the charge ends '
                        'at its next turn; registered'),
    'SOULTELE': WAD.item('w32d', 3, ['idle 400'],
                         'a charging Lost Soul crosses a teleport line: momenta zeroed, MF_SKULLFLY kept, the second half of '
                         'its move from the destination; registered'),
    'SOULGIB': WAD.item('w32d', 4, ['cmd 10 25 0 0 0', 'idle 400'],
                        'a fast crusher kills a Lost Soul and crushes it into giblets before S_NULL: never removed; '
                        'registered'),
    'SOULATK': WAD.item('w32d', 5, ['cmd 4 25 0 0 0', 'idle 1150'],
                        'a Lost Soul kills the player; a crusher kills it and its removal frees it, and P_DeathThink reads '
                        'the freed attacker; registered'),
    'SOULCLIP': WAD.item('w32e', 1, ['cmd 4 25 0 0 0', 'idle 260'],
                         'a Lost Soul starts a charge over a stimpack and a crusher\'s P_ThingHeightClip slams it there in the '
                         'same tic, with the nested look and chase step; registered'),
    'SOULNEST': WAD.item('w32f', 1, ['cmd 3 25 0 0 0', 'idle 400'],
                         'a crusher\'s clip slams under a Lost Soul at a step: the clip keeps a failed nested attempt\'s '
                         'heights; a nested move into the next block skips the old block\'s things; it crosses a W1 plat '
                         'line, cleared at once; registered'),
    'CHASEFRE': WAD.item('w32g', 1, ['idle 75', 'cmd 16 50 0 0 0', 'cmd 16 0 -40 0 0', 'idle 150'],
                         'a Baron in its spawn state keeps a Lost Soul it killed as its target; the soul is freed; a '
                         'crusher\'s pain sends the Baron to A_Chase, which reads the freed soul; registered'),
    'SOULWAKE': WAD.item('w32h', 1, ['idle 160'],
                         'a Lost Soul\'s slam wakes a sleeping Demon into a chase step: the epilogue stops the Demon and '
                         'the soul keeps its charge; registered'),
    'SOULWCLP': WAD.item('w32h', 2, ['cmd 4 25 0 0 0', 'idle 120'],
                         'a crusher\'s clip slams a sleeping Demon under a charging Lost Soul and wakes it into a chase '
                         'step: the epilogue stops the Demon, the soul keeps its charge and takes the Demon\'s heights; '
                         'fastparm; registered', fast=1),
    'WAKEHIT': WAD.item('w32i', 1, ['idle 30', 'cmd 1 0 0 0 ATTACK', 'idle 420'],
                        'a sleeping Baron shot by the pistol in its spawn state wakes in the players phase; its chase step '
                        'crosses a W1 plat line, which reads 0 when it crosses back; registered'),
    'WAKEROCK': WAD.item('w32i', 2, ['cmd 2 25 0 0 0', 'idle 60', 'cmd 1 0 0 0 ATTACK', 'idle 200'],
                         'a sleeping Baron hit by a rocket in its spawn state wakes in the rocket\'s turn; its chase step '
                         'crosses a W1 plat line, cleared at once; registered'),
    'CYBEDGE': WAD.item('w32j', 1, ['cmd 100 10 0 0 0', 'idle 40'],
                        'the player walks 6 units into a sleeping Cyberdemon\'s box: MAXRADIUS 32 against its radius '
                        '40; registered'),
    'CYBBOX': WAD.item('w32j', 2, ['cmd 12 25 0 0 0', 'idle 100'],
                       'a floor rises under a sleeping Cyberdemon\'s edge, outside the sector\'s block box: not '
                       'clipped; registered'),
    'CYBSTOMP': WAD.item('w32j', 3, ['cmd 12 25 0 0 0', 'idle 60'],
                         'the player teleports 4 units into a sleeping Cyberdemon\'s box: no telefrag; registered'),
    'CYBVOLL': WAD.item('w32j', 4, ['cmd 130 0 2 0 0'],
                        'a Cyberdemon\'s volley turns to the strafing player and fires on at his body; registered'),
    'CYBFREE': WAD.item('w32j', 5, ['cmd 2 25 0 0 0', 'idle 200'],
                        'a Cyberdemon woken by a Lost Soul\'s slam kills it with a rocket; the soul is freed and the '
                        'volley turns toward it; fastparm; registered', fast=1),
    'BOSSLATE': WAD.item('w32k', 8, ['cmd 30 25 0 0 0', 'idle 43', 'cmd 9 25 0 0 0', 'idle 41', 'cmd 1 0 0 0 ATTACK',
                                     'idle 20'],
                         'the Cyberdemon telefragged on E2M8 enters S_CYBER_DIE10 and A_BossDeath exits; later in that tic '
                         'the player\'s rocket explodes at a wall in its own turn and kills him: the exit stands; registered'),
    'BOSSSOON': WAD.item('w32k', 8, ['cmd 30 25 0 0 0', 'idle 43', 'cmd 20 25 0 0 0', 'idle 31', 'cmd 1 0 0 0 ATTACK',
                                     'idle 60'],
                         'the player, against a wall, fires a rocket that explodes at its spawn and kills him in the players '
                         'phase of the tic the Cyberdemon enters S_CYBER_DIE10: no live player, no exit; registered'),
    'BOSSTWO': WAD.item('w32l', 8, ['cmd 30 25 0 0 0', 'idle 100', 'cmd 12 25 0 0 0', 'idle 150'],
                        'two Cyberdemons on E2M8 telefragged in turn: the first\'s S_CYBER_DIE10 with the second alive does '
                        'nothing, the second\'s with the first dead exits; registered'),
    'BOSSRET': WAD.item('w32m', 8, ['cmd 30 25 0 0 0', 'idle 250'],
                        'the Cyberdemon telefragged on E2M8 in retail: A_BossDeath exits', mode='retail'),
    'CYBE1M8': WAD.item('w32m', 8, ['cmd 30 25 0 0 0', 'idle 250'],
                        'a Cyberdemon telefragged on E1M8 (episode 1): A_BossDeath returns at the type test, the tag-666 '
                        'floor stays; registered', episode=1),
    'BOSSE1M8': WAD.item('w32n', 8, ['cmd 30 25 0 0 0', 'idle 250'],
                         'a Baron telefragged on E1M8 (episode 1): A_BossDeath lowers the tag-666 floor; retail', episode=1,
                         mode='retail'),
    'BERFULL': WAD.item('w32o', 1, ['cmd 10 25 0 0 0', 'idle 40', 'cmd 75 25 0 0 0', 'idle 20'],
                        'berserk at 100 health (taken, no health), a second pack (the strength counter reset to 1), a '
                        'soulsphere (200) and a third pack (200 kept); registered'),
}


def install():
    """Registers the rooms and items in e2_wad's tables in memory (the module file is not changed); returns a
    function that undoes it."""
    WAD.ROOMS.update(ROOMS); WAD.ITEMS.update(ITEMS)
    def undo():
        for k in ROOMS: WAD.ROOMS.pop(k)
        for k in ITEMS: WAD.ITEMS.pop(k)
    return undo


def files():
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(ROOMS[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())]) for g in ROOMS}
    undo = install()
    try:
        for name in ITEMS:
            assert len(name) <= 8, name
            out[f'{name}.lmp'] = WAD.lump(name)[0]
    finally: undo()
    return out


def inputs_text(fs):
    return f'#schema,{INPUTS_SCHEMA}\n#columns,file,bytes,sha256\n' + ''.join(
        f'{n},{len(b)},{hashlib.sha256(b).hexdigest()}\n' for n, b in sorted(fs.items()))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--out', type=Path, help='write every generated file under DIR')
    a = ap.parse_args()
    fs = files()
    if a.out:
        out = a.out.resolve()
        if out == ROOT or ROOT in out.parents: sys.exit('--out must lie outside the repository')
        out.mkdir(parents=True, exist_ok=True)
        for n, b in fs.items(): (out / n).write_bytes(b)
        print(f'wrote {len(fs)} files under {out}')
        return 0
    text = inputs_text(fs)
    if a.check:
        if not INPUTS.exists() or INPUTS.read_text() != text:
            print(f'{INPUTS.relative_to(ROOT)} differs from the regenerated files'); return 1
        print(f'{len(fs)} generated files match their digests ({len(ITEMS)} items)')
        return 0
    INPUTS.write_text(text)
    print(f'wrote {INPUTS.relative_to(ROOT)} ({len(fs)} files)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
