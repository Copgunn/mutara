#!/usr/bin/env python3
"""Synthetic rooms and demos of the wire 31 genuine-engine items added at pull request 3, step 2 (cells and the plasma
rifle), for what Phase 1 left out (docs/M7A_REFERENCE_INVESTIGATION.md sections 3.1, 3.2 and 8.1): the rifle fired dry
with fire held (A_ReFire's P_CheckAmmo lowers it at once, p_pspr.c:343-356, 161-240), cells picked up from 0 with the
pistol ready (the switch of P_GiveAmmo, p_inter.c:113-114, 140-147), a second rifle picked up with 0 cells (the same
switch, reached through P_GiveWeapon's ammunition, p_inter.c:198-221), and keys 2 and 6 (p_user.c:307-318); in
registered and in retail (ruling R3); then the backpack's cells from 0 with the pistol ready (p_inter.c:589-598: one clip
of each type in order, the cell clip switching to the rifle) and a second rifle picked up with cells in hand and the
rifle ready (no switch; taken for its cells). Step 3 (skull keys): the locks 32, 28, 27 and 33 refused without their
colour (PD_*K and sfx_oof, p_doors.c:369-410) and opened by its skull, a second skull of a held colour picked up (no
message, p_inter.c:444-466), and a card of a colour whose skull is held. Step 4 (berserk and invulnerability): key 1
toggling the fist and the chainsaw while strength is set (p_user.c:290-296); berserk picked up during a weapon change, during
one away from the fist and with the fist ready (p_inter.c:495-502); an invulnerable player at 20 health bitten, shot and
blasted from below (the thrust and the fall-forward draw before the invulnerability test, p_inter.c:806-852); a player who
dies holding berserk and the light visor (P_DeathThink returns before the counters and the colour map, p_user.c:258-262).
Step 5 (the 27 decorations, investigation section 3.7): a hanging body pushed below its floor by a closing door, put on
the floor by its own P_ZMovement when the door reopens (p_mobj.c:428-431, 284-311) and then riding a lowering and a rising
floor (P_ThingHeightClip, p_map.c:542-545); hanging bodies in a sector lower than their height (spawned at
ceilingz - height with no fit test, p_mobj.c:779-780, 524-525) over a lowering floor, which carries each down once it
reaches it; hanging bodies under a fast crusher (pushed below their floor, never lifted, p_map.c:550-552, then on it); a solid hanging body that blocks the player at any height (p_map.c:342),
that a bullet and a blast pass (not MF_SHOOTABLE) and that a fireball explodes on (p_map.c:299-320), with an imp walking
round another; a player teleported onto a solid hanging body (no telefrag, PIT_StompThing p_map.c:85-86; stuck in it); one map placing
all 27 types. Step 6 (presentation, rendered by tools/reference/wire31_frames.py): the god face beaten by the rampage face
and the evil grin under the inverse colour map, with a hanging and an animated full-bright decoration and the sky in
view (st_stuff.c:772-910, r_things.c:578-592, 716-736, r_plane.c:398-404); the berserk tint over its palette steps
with a damage flash on top, a bonus hidden under it and shown after it, and the radiation suit (st_stuff.c:1000-1040);
the eight pickup messages in one walk (p_inter.c:447-635). Step 7 (decision J14): an S1 20 and a W1 22 plat blocked on
its way up, the 20 also parked by a WR 89 and restarted by a WR 87 (p_plats.c:52-129, 185-195, 258-286). Review fixes:
a player killed on a 20-damage floor with the plasma rifle ready (P_DropWeapon sets its downstate, p_inter.c:707,
p_pspr.c:265-270, d_items.c:98). Mutation: the light visor taken and the player killed by his own rocket in one tic's
thinkers (p_tick.c:150-152), the colour map 0 for good (p_user.c:258-262). Closing fixes: that rifle death in the
middle of a change to the pistol (P_DropWeapon reads readyweapon, the rifle, p_pspr.c:269; A_Lower leaves it while dead,
p_pspr.c:396-402). Nothing in these paths reads the game mode (p_mobj.c, p_map.c, info.c; the two p_doors.c reads at 575 and
721 are Doom II's sliding doors), so every step 5 item is registered.

Everything is built with tools/reference/e2_wad.py's room builder, script format and WAD set (imported read-only; e2_wad.py
is not edited and its own files and digests are unchanged). Nothing comes from any IWAD. The files are generated, not
committed: `files()` returns them, wire31_goldens.py writes them beside e2_wad.py's into its work directory, and
tests/reference/wire31_inputs.txt (DOOM-WIRE31-INPUTS-v1) holds the SHA-256 of each, which --check compares byte for
byte with a fresh generation.

  w31.wad      an IWAD with the rooms of ROOMS['w31'] in Episode 2 map slots; w31k.wad those of ROOMS['w31k'].
  <ITEM>.lmp   one version-110 demo per item (e2_wad.py's lump writer).

`install()` registers ROOMS and ITEMS in e2_wad's tables in memory, for e2_goldens.run and wire31_goldens.py.

    wire31_wad.py                 write tests/reference/wire31_inputs.txt
    wire31_wad.py --check         regenerate in memory and compare every digest (writes nothing)
    wire31_wad.py --out DIR       write every file under DIR
"""
import argparse, hashlib, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import e2_wad as WAD             # noqa: E402  the room builder, script format and WAD set (read-only)
import m6a_wad as W              # noqa: E402  the WAD writer (read-only)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/wire31_inputs.txt', 'DOOM-WIRE31-INPUTS-v1'
GROUP = 'w31'


def plas_dry():
    """PLASDRY, PLASDRYR: a corridor east of the player with the plasma rifle at x 32, a cell at 192 and a second rifle
    at 448; the shots go east into the far wall."""
    return WAD.corridor('plasdry', [(32, 0, WAD.E, WAD.PLASMA), (192, 0, WAD.E, WAD.CELL), (448, 0, WAD.E, WAD.PLASMA)])


def plas_pack():
    """PLASPACK: the same corridor with a backpack in place of the cell."""
    return WAD.corridor('plaspack', [(32, 0, WAD.E, WAD.PLASMA), (192, 0, WAD.E, WAD.BACKPACK),
                                     (448, 0, WAD.E, WAD.PLASMA)])


def locks(name, doors, things):
    """A corridor along +x of halls 224 long, each closed by a door sector 32 wide whose west line has the special of
    `doors` (in order); `things` (x, y, kind) beside the doors (|y| 40: never touched at y 0, radii 16 + 20)."""
    p = WAD.Room(name, wall='M5WALLE')
    x, last = -64, None
    for k, special in enumerate(doors + [None]):
        x1 = 256 + 256 * k
        h = WAD.hall(p, f'HALL{k}', x, x1, -64, 64)
        if last: p.special(*last)
        if special is None: break
        d = WAD.hall(p, f'DOOR{k}', x1, x1 + 32, -64, 64, ceil=0, door=True)
        last, x = (h, d, (x1, 0), special), x1 + 32
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    for x, y, kind in things: p.thing(x, y, WAD.E, kind)
    return p


def key_lock():
    """KEYLOCK: a blue D1 door (32), a red DR door (28), a yellow DR door (27); the blue skull by the first, a second
    blue skull and the red skull by the second, the yellow skull by the third, the yellow card past it."""
    return locks('keylock', [32, 28, 27], [(232, 40, WAD.BLUESKULL), (488, -40, WAD.BLUESKULL), (488, 40, WAD.REDSKULL),
                                           (744, -40, WAD.YELLOWSKULL), (880, 0, WAD.YELLOWCARD)])


def key_red():
    """KEYRED: a red D1 door (33) with the red skull by it; past it the red card, then a second red skull."""
    return locks('keyred', [33], [(232, 40, WAD.REDSKULL), (352, 0, WAD.REDCARD), (480, 0, WAD.REDSKULL)])


CHAINSAW, LIGHTAMP, LAUNCHER = 2005, 2045, 2003


def ber_toggle():
    """BERTOGL: the chainsaw at x 32 and the berserk pack at 192 down a corridor."""
    return WAD.corridor('bertogl', [(32, 0, WAD.E, CHAINSAW), (192, 0, WAD.E, WAD.BERSERK)])


def ber_mid():
    """BERMID, BERMIDR: the shotgun at the player's feet, then berserk packs at x 96, 256 and 704."""
    return WAD.corridor('bermid', [(16, 0, WAD.E, WAD.SHOTGUN), (96, 0, WAD.E, WAD.BERSERK), (256, 0, WAD.E, WAD.BERSERK),
                                   (704, 0, WAD.E, WAD.BERSERK)])


def inv_hit():
    """INVHIT: the player on a pillar 72 high and 32 square, a 20-damage floor (special 16), against the west wall of a
    pit at floor 0; its lines block (ML_BLOCKING), so every thrust keeps the player on it, 72 above whatever hits
    him, and a monster below bites over the line; invulnerability on the pillar, taken by a nudge the lines refuse
    (P_CheckPosition touches things before it checks lines, p_map.c:418-433);
    a barrel in the line of fire at x 160 and a second in a niche of the pit's south wall (x 96 to 128), whose blast
    reaches the pillar with 21 to 39 damage; around a corner to the north-east (out of sight) a demon and an imp."""
    p = WAD.Room('invhit', wall='M5WALLE')
    pillar = WAD.hall(p, 'PILLAR', -16, 16, -16, 16, floor=72, ceil=200, special=16, fpic='NUKAGE1')
    pit = p.sector('PIT', [(-16, -64, 384, -16), (-16, 16, 384, 64), (16, -16, 384, 16)], ceil=200, light=192,
                   fpic='M5FLAT1', cpic='M5FLAT2')
    WAD.hall(p, 'NICHE', 96, 128, -80, -64, ceil=200)
    WAD.hall(p, 'SIDE', 256, 384, 64, 256, ceil=200)
    for a, b in ((pillar, pit), (pit, pillar)):
        p.style(a, b, flags=WAD.ML_BLOCKING)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(0, 0, WAD.E, WAD.INVUL)
    p.thing(160, 0, WAD.E, WAD.BARREL)
    p.thing(112, -70, WAD.E, WAD.BARREL)
    p.thing(288, 192, WAD.SO, WAD.DEMON)
    p.thing(352, 224, WAD.SO, WAD.IMP)
    return p


def ber_die():
    """BERDIE: berserk at x 32, the light visor at 64, then a 20-damage strip (special 16) from x 96."""
    return WAD.corridor('berdie', [(32, 0, WAD.E, WAD.BERSERK), (64, 0, WAD.E, LIGHTAMP)],
                        extra=lambda p, s: WAD.hall(p, 'PIT', 96, 256, -64, 64, special=16, fpic='NUKAGE1'), length=96)


def plas_die():
    """PLASDIE: BERDIE's corridor with the plasma rifle at x 32 and nothing else."""
    return WAD.corridor('plasdie', [(32, 0, WAD.E, WAD.PLASMA)],
                        extra=lambda p, s: WAD.hall(p, 'PIT', 96, 256, -64, 64, special=16, fpic='NUKAGE1'), length=96)


def hang_fall():
    """HANGFALL: a hall cut by four tag 1 lines (WR 75 close at x 64, WR 86 open at 144, W1 38 lower at 224, W1 5 raise
    at 288); the door sector north of its last part (x 352 to 416, y 64 to 128, ceiling 129: an odd height, so the
    closing door steps past the body's bottom at the floor and pushes it below) holds the non-solid hanging body 60
    (height 68); north of it a pit at floor -32, the lowest neighbouring floor."""
    p = WAD.Room('hangfall', wall='M5WALLE')
    xs, hs = [-64, 64, 144, 224, 288, 448], []
    for k in range(5): hs.append(WAD.hall(p, f'H{k}', xs[k], xs[k + 1], -64, 64))
    for k, special in enumerate((75, 86, 38, 5)): p.special(hs[k], hs[k + 1], (xs[k + 1], 0), special, 1)
    WAD.hall(p, 'DOOR', 352, 416, 64, 128, ceil=129, tag=1, fpic='M5FLAT4')
    WAD.hall(p, 'PIT', 352, 416, 128, 192, floor=-32, fpic='M5FLAT3')
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(384, 96, WAD.E, WAD.HANG60)
    return p


def hang_low():
    """HANGLOW: an alcove 48 high (x 256 to 384, y 64 to 128, tag 2) holding the non-solid body 61 (height 52) and the
    solid body 50 (height 84), both below their floor; north of it a pit at floor -96; a W1 38 line (tag 2) at x 64."""
    p = WAD.Room('hanglow', wall='M5WALLE')
    a = WAD.hall(p, 'HALL', -64, 64, -64, 64)
    b = WAD.hall(p, 'HALL2', 64, 512, -64, 64)
    p.special(a, b, (64, 0), 38, 2)
    WAD.hall(p, 'LOW', 256, 384, 64, 128, ceil=48, tag=2, fpic='M5FLAT4')
    WAD.hall(p, 'PIT', 256, 384, 128, 192, floor=-96, fpic='M5FLAT3')
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(288, 96, WAD.E, 61)
    p.thing(352, 96, WAD.E, WAD.HANG50)
    return p


def hang_crush():
    """HANGCRSH: a WR 77 fast crusher line (tag 1) at x 128 before a crusher sector (x 256 to 384, ceiling 129, odd as
    HANGFALL's door) holding the solid body 52 and the twitching non-solid body 63 (both height 68)."""
    p = WAD.Room('hangcrsh', wall='M5WALLB')
    a = WAD.hall(p, 'HALL', -64, 128, -64, 64)
    b = WAD.hall(p, 'HALL2', 128, 256, -64, 64)
    WAD.hall(p, 'CRUSH', 256, 384, -64, 64, ceil=129, tag=1, fpic='M5FLAT4')
    WAD.hall(p, 'HALL3', 384, 512, -64, 64)
    p.special(a, b, (128, 0), 77, 1)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(288, -32, WAD.E, 52)
    p.thing(352, 32, WAD.E, 63)
    return p


def hang_shot():
    """HANGSHOT: the twitching solid body 49 (height 68, 60 above the floor) on the player's path at x 128; past it a
    stretch 96 high (x 160 to 224) holding the solid body 50 12 above its floor, in the path of fireballs aimed at the
    player; a barrel at 320 with the non-solid body 62 beside it; an imp at the far end."""
    p = WAD.Room('hangshot', wall='M5WALLE')
    WAD.hall(p, 'HALL', -64, 160, -64, 64)
    WAD.hall(p, 'LOW', 160, 224, -64, 64, ceil=96, fpic='M5FLAT4')
    WAD.hall(p, 'HALL2', 224, 768, -64, 64)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(128, 0, WAD.E, 49)
    p.thing(192, 0, WAD.E, WAD.HANG50)
    p.thing(320, 0, WAD.E, WAD.BARREL)
    p.thing(352, 32, WAD.E, 62)
    p.thing(704, 0, WAD.WE, WAD.IMP)
    return p


def tele_hang():
    """TELEHANG: a WR 97 teleport line (tag 1) at x 192; the landing (a teleport man, x 128, y 128) under the solid body
    52 in a side room open to the hall."""
    p = WAD.Room('telehang', wall='M5WALLA')
    a = WAD.hall(p, 'HALL', -64, 192, -64, 64)
    b = WAD.hall(p, 'HALL2', 192, 320, -64, 64)
    WAD.hall(p, 'SIDE', 64, 192, 64, 192, tag=1, fpic='M5FLAT4')
    p.special(a, b, (192, 0), W.WR_TELEPORT, 1)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(128, 128, WAD.E, WAD.TELEPORTMAN)
    p.thing(128, 128, WAD.E, 52)
    return p


DECORATIONS = (18, 19, 21, 22, 23, 27, 28, 29, 30, 31, 32, 33, 36, 37, 41, 45, 49, 50, 51, 52, 55, 56, 57, 60, 61, 62, 63)


def all_27():
    """ALL27: the 27 decoration types in three rows of nine, 64 apart, away from the player."""
    p = WAD.Room('all27', wall='M5WALLA')
    WAD.hall(p, 'HALL', -64, 640, -256, 256)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    for k, kind in enumerate(DECORATIONS): p.thing(64 + 64 * (k % 9), (-192, 128, 192)[k // 9], WAD.E, kind)
    return p


HEALTHBONUS = 2014


def plas_vis():
    """PLASVIS: PLASFIRE's corridor (e2_wad.py: the rifle at x 32, a deaf zombieman at 512) at light 80, so that a
    full-bright frame differs from the sector's light."""
    p = WAD.Room('plasvis', wall='M5WALLE')
    WAD.hall(p, 'HALL', -64, 1024, light=80)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(32, 0, WAD.E, WAD.PLASMA)
    p.thing(512, 0, WAD.E, WAD.ZOMBIE, WAD.ALL | WAD.AMBUSH)
    return p


def god_vis():
    """GODVIS: invulnerability at x 96 and a shotgun at 288 down a hall that opens to the sky (x 384 on, F_SKY1); ahead
    the solid twitching hanging body 49, the non-solid hanging body 62 and the full-bright animated short blue torch
    55, off the player's path."""
    p = WAD.Room('godvis', wall='M5WALLE')
    WAD.hall(p, 'HALL', -64, 384, -128, 128)
    WAD.hall(p, 'SKY', 384, 768, -192, 192, ceil=256, cpic='F_SKY1')
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    p.thing(96, 0, WAD.E, WAD.INVUL)
    p.thing(288, 0, WAD.E, WAD.SHOTGUN)
    for x, y, kind in ((448, -96, 49), (448, 96, 62), (544, 64, 55)): p.thing(x, y, WAD.E, kind)
    return p


def ber_vis():
    """BERVIS: berserk at x 32 on a 20-damage strip (special 16) from x 16 to 128, the radiation suit at 256, a health
    bonus at 320 and a second at 448."""
    return WAD.corridor('bervis', [(32, 0, WAD.E, WAD.BERSERK), (256, 0, WAD.E, WAD.SUIT), (320, 0, WAD.E, HEALTHBONUS),
                                   (448, 0, WAD.E, HEALTHBONUS)],
                        extra=lambda p, s: WAD.hall(p, 'STRIP', 16, 128, -64, 64, special=16, fpic='NUKAGE1'))


def msg_vis():
    """MSGVIS: the eight wire 31 pickups 64 apart: the rifle, a cell, a cell pack, the blue, yellow and red skulls,
    invulnerability, berserk."""
    kinds = (WAD.PLASMA, WAD.CELL, WAD.CELLPACK, WAD.BLUESKULL, WAD.YELLOWSKULL, WAD.REDSKULL, WAD.INVUL, WAD.BERSERK)
    return WAD.corridor('msgvis', [(48 + 64 * k, 0, WAD.E, kind) for k, kind in enumerate(kinds)])


def plat20(name, switch):
    """P20B, P20R (switch, S1 20) and P22B (W1 22): wire 30's PLAT14 room (tools/reference/wire30_wad.py) with a ledge
    at floor 32 north of the plat (sector 3, 64 high, tag 1), so raiseToNearestAndChange's high is 32 (p_plats.c:185-195,
    P_FindNextHighestFloor); a barrel (42 high) blocks the rise at 22.5, the crushed step turns the plat down (73-79)
    toward `low`, which EV_DoPlat never writes for this type (the driver's ZeroFill gives 0), read by the next down step
    (108-109). With the switch, a WR 89 (tag 1) west of it parks the plat (273-286) and a WR 87 further west restarts it
    (153-158, 258-271); without it, a W1 22 line at x 160 starts the plat as the player walks west."""
    p = WAD.Room(name, wall='M5WALLA')
    if switch:
        a = WAD.hall(p, 'HALL', 48, 256, -128, 128, fpic='M5FLAT6')
        b = WAD.hall(p, 'HALL2', -192, 48, -128, 128)
        c = WAD.hall(p, 'HALL3', -448, -192, -128, 128)
        p.special(a, b, (48, 0), 89, 1)
        p.special(b, c, (-192, 0), 87, 1)
        p.switch(a, (256, 0), 20, 1)
    else:
        a = WAD.hall(p, 'HALL', 160, 256, -128, 128, fpic='M5FLAT6')
        b = WAD.hall(p, 'HALL2', -64, 160, -128, 128)
        p.special(a, b, (160, 0), 22, 1)
        WAD.hall(p, 'HALL3', -192, -64, -128, 128)
    WAD.hall(p, 'PLAT', 64, 192, 128, 256, ceil=64, tag=1)
    WAD.hall(p, 'LEDGE', 64, 192, 256, 320, floor=32, ceil=96)
    p.thing(208, 0, WAD.E, WAD.PLAYER)
    p.thing(128, 192, WAD.E, WAD.BARREL)
    return p


def carry1():
    """CARRY's E2M1: invulnerability, berserk, the blue skull, the plasma rifle and a cell pack down a corridor, and an
    S1 11 exit switch on its east wall."""
    kinds = (WAD.INVUL, WAD.BERSERK, WAD.BLUESKULL, WAD.PLASMA, WAD.CELLPACK)
    return WAD.corridor('carry1', [(64 + 64 * k, 0, WAD.E, kind) for k, kind in enumerate(kinds)], length=448,
                        extra=lambda p, s: p.switch(s, (448, 0), 11))


def vis_die():
    """VISDIE: the rocket launcher at the player's start (x 12), the light visor 36 north (just out of touch) and the east
    wall at x 48: a rocket fired east explodes on it in its first move, 20 from the player (p_mobj.c:150-191)."""
    p = WAD.Room('visdie', wall='M5WALLE')
    WAD.hall(p, 'HALL', -64, 48)
    for x, y, kind in ((12, 0, WAD.PLAYER), (12, 0, LAUNCHER), (12, 36, LIGHTAMP)): p.thing(x, y, WAD.E, kind)
    return p


ROOMS = {GROUP: {'E2M1': plas_dry, 'E2M2': plas_pack}, 'w31k': {'E2M1': key_lock, 'E2M2': key_red},
         'w31p': {'E2M1': ber_toggle, 'E2M2': ber_mid, 'E2M3': inv_hit, 'E2M4': ber_die},
         'w31d': {'E2M1': hang_fall, 'E2M2': hang_low, 'E2M3': hang_crush, 'E2M4': hang_shot, 'E2M5': tele_hang,
                  'E2M6': all_27},
         'w31v': {'E2M1': god_vis, 'E2M2': ber_vis, 'E2M3': msg_vis, 'E2M4': plas_vis},
         'w31j': {'E2M1': lambda: plat20('plat20', True), 'E2M2': lambda: plat20('plat22', False)},
         'w31c': {'E2M1': carry1, 'E2M2': lambda: WAD.corridor('carry2', [], length=256)},
         'w31f': {'E2M1': plas_die}, 'w31q': {'E2M1': vis_die}}
# The rifle picked up and raised; fire held past the 40th shot (40 x 3 tics); the pistol up; the cell; fire held past
# the 20th; the pistol up; the second rifle; key 2, key 6.
DRY = ['cmd 3 25 0 0 0', 'idle 35', 'cmd 125 0 0 0 ATTACK', 'idle 40', 'cmd 25 25 0 0 0', 'idle 40',
       'cmd 65 0 0 0 ATTACK', 'idle 40', 'cmd 30 25 0 0 0', 'idle 40', 'cmd 1 0 0 0 CHANGE|W1', 'idle 35',
       'cmd 1 0 0 0 CHANGE|W5', 'idle 35']
# The rifle picked up and fired dry; the backpack (the pistol ready, 0 cells); ten tics of fire; the second rifle with
# cells in hand and the rifle ready; key 2.
PACK = ['cmd 3 25 0 0 0', 'idle 35', 'cmd 125 0 0 0 ATTACK', 'idle 40', 'cmd 25 25 0 0 0', 'idle 40',
        'cmd 10 0 0 0 ATTACK', 'idle 40', 'cmd 30 25 0 0 0', 'idle 40', 'cmd 1 0 0 0 CHANGE|W1', 'idle 35']
# Walk to a closed door; use it; strafe 4 tics left (L) or right (R) onto a key beside it; use it again; a door rising
# (2 units a tic, p_doors.c VDOORSPEED) is passable after 28 tics, during which the player strafes back to y 0.
WALK, USE = 'cmd 40 25 0 0 0', ['cmd 1 0 0 0 USE', 'idle 5']
L, R = ['cmd 4 0 -24 0 0', 'idle 20'], ['cmd 4 0 24 0 0', 'idle 20']
LOCK = [WALK] + USE + L + USE + ['idle 10'] + R + [WALK] + USE + R + USE + L + L + USE + ['idle 10'] + R + [WALK] + USE \
    + R + USE + ['idle 10'] + L + [WALK, 'idle 10']
RED = [WALK] + USE + L + USE + ['idle 10'] + R + ['cmd 60 25 0 0 0', 'idle 10']
# The chainsaw picked up and raised; key 1 (nothing: the chainsaw is ready, no strength); the berserk pack (the fist);
# key 1 three times (the chainsaw, the fist, the chainsaw).
KEY1 = ['cmd 1 0 0 0 CHANGE|W0', 'idle 40']
TOGGLE = ['cmd 3 25 0 0 0', 'idle 35'] + KEY1 + ['cmd 25 25 0 0 0', 'idle 40'] + KEY1 * 3
# The shotgun raised; key 2 and a run onto the first pack while the shotgun goes down; key 2 with the fist ready and a
# run onto the second while the fist goes down; key 1 (the fist) and a walk onto the third.
MID = ['cmd 1 25 0 0 0', 'idle 35', 'cmd 1 50 0 0 CHANGE|W1', 'cmd 10 50 0 0 0', 'idle 45', 'cmd 1 50 0 0 CHANGE|W1',
       'cmd 14 50 0 0 0', 'idle 45', 'cmd 1 0 0 0 CHANGE|W0', 'idle 40', 'cmd 20 50 0 0 0', 'idle 40']
# 97 tics on the pillar (four hits of 20: health 20); a nudge onto invulnerability; the pistol at the barrel (which
# wakes the demon and the imp); then the second barrel's blast, the demon's bites and the imp's fireballs.
HIT = ['idle 97', 'cmd 1 1 0 0 0', 'cmd 30 0 0 0 ATTACK', 'idle 430']
DIE = ['cmd 14 25 0 0 0', 'idle 250']
# DIE with key 2 eight tics before the death: the rifle is lowering toward the pistol when the floor kills.
CHG = ['cmd 14 25 0 0 0', 'idle 138', 'cmd 1 0 0 0 CHANGE|W1', 'idle 111']
# Across the close line, then each later line once the mover before it has finished.
FALL = ['cmd 12 25 0 0 0', 'idle 80', 'cmd 8 25 0 0 0', 'idle 80', 'cmd 8 25 0 0 0', 'idle 50', 'cmd 8 25 0 0 0',
        'idle 200']
# Run into body 49 and stay against it, fire past it, wait for the imp.
SHOT = ['cmd 20 25 0 0 0', 'cmd 40 25 0 0 ATTACK', 'idle 400']
# Across the teleport line; then forward, a strafe and a turn on the landing.
TELE = ['cmd 30 25 0 0 0', 'idle 20', 'cmd 20 25 0 0 0', 'cmd 20 0 24 0 0', 'cmd 10 0 0 8 0', 'cmd 20 25 0 0 0',
        'idle 10']
# Wire 30's P14B and P14R walks (wire30_wad.py): the press, then (R) the 89 crossed in the tic after the blocked step
# and the 87 later; each ends while the plat still goes down (decision J20).
P20WALK = ['idle 2', 'cmd 1 0 0 0 USE', 'idle 16', 'cmd 30 -25 0 0 0', 'cmd 30 -25 0 0 0', 'idle 20']
ITEMS = {
    'PLASDRY': WAD.item(GROUP, 1, DRY, 'the plasma rifle fired dry with fire held, a cell from 0 with the pistol ready, '
                        'fired dry again, a second rifle with 0 cells, keys 2 and 6, registered'),
    'PLASDRYR': WAD.item(GROUP, 1, DRY, 'the same in retail', mode='retail'),
    'PLASPACK': WAD.item(GROUP, 2, PACK, 'the rifle fired dry, the backpack\'s cells from 0 with the pistol ready, a '
                         'second rifle with cells in hand and the rifle ready, key 2, registered'),
    'KEYLOCK': WAD.item('w31k', 1, LOCK, 'locks 32, 28 and 27 refused without their colour and opened by its skull; a '
                        'second blue skull (no message); the yellow card with the yellow skull held; registered'),
    'KEYRED': WAD.item('w31k', 2, RED, 'lock 33 refused without red and opened by the red skull; the red card with the '
                       'red skull held; a second red skull (no message); retail', mode='retail'),
    'BERTOGL': WAD.item('w31p', 1, TOGGLE, 'key 1 with the chainsaw ready and no strength does nothing; with strength it '
                        'toggles the fist and the chainsaw; registered'),
    'BERMID': WAD.item('w31p', 2, MID, 'berserk during a change from the shotgun (the fist replaces it), during a change '
                       'from the fist (kept) and with the fist ready; registered'),
    'BERMIDR': WAD.item('w31p', 2, MID, 'the same in retail', mode='retail'),
    'INVHIT': WAD.item('w31p', 3, HIT, 'an invulnerable player at 20 health blasted by a barrel, bitten by a demon and hit '
                       'by fireballs from below: thrust and fall-forward draws, no damage; registered'),
    'BERDIE': WAD.item('w31p', 4, DIE, 'a player killed on a 20-damage floor holding berserk and the light visor: '
                       'strength, the visor and the colour map frozen at death; registered'),
    'HANGFALL': WAD.item('w31d', 1, FALL, 'a hanging body pushed below its floor by a closing door, on the floor once '
                         'the door reopens, then riding a lowering and a rising floor; registered'),
    'HANGLOW': WAD.item('w31d', 2, ['cmd 12 25 0 0 0', 'idle 140'], 'hanging bodies in a sector lower than their '
                        'height, below their floor, then carried down by a lowering floor; registered'),
    'HANGCRSH': WAD.item('w31d', 3, ['cmd 20 25 0 0 0', 'idle 260'], 'hanging bodies under a fast crusher: pushed '
                         'below their floor, never lifted, then on the floor; registered'),
    'HANGSHOT': WAD.item('w31d', 4, SHOT, 'a solid hanging body blocking the player at any height, passed by bullets '
                         'and a barrel\'s blast; fireballs exploding on another; an imp walking round it; registered'),
    'TELEHANG': WAD.item('w31d', 5, TELE, 'a player teleported onto a solid hanging body: no telefrag, stuck in it; '
                         'registered'),
    'ALL27': WAD.item('w31d', 6, ['idle 100'], 'the 27 decoration types on one map: spawn heights, the animated loops '
                      'and the dead Lost Soul removed; registered'),
    'P20B': WAD.item('w31j', 1, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 80'], 'an S1 20 plat blocked by a barrel turns down '
                     'toward its never-written low (Q-p_plats-185, decision J14); registered'),
    'P20R': WAD.item('w31j', 1, P20WALK, 'the same, parked by a WR 89 in the tic after the blocked step and restarted by '
                     'a WR 87: its down step reads low; registered'),
    'P22B': WAD.item('w31j', 2, ['cmd 10 -25 0 0 0', 'idle 80'], 'a W1 22 plat blocked by a barrel turns down toward its '
                     'never-written low; retail', mode='retail'),
    'PLASDIE': WAD.item('w31f', 1, DIE, 'a player killed on a 20-damage floor with the plasma rifle ready: the psprite '
                        'at S_PLASMADOWN; registered'),
    # Mutation survivor (demon_expanded_map.rs:1017): a nudge back takes the launcher; fire, then 8 tics later
    # (S_MISSILE1, info.c:196-197) a strafe of 2 to the left takes the visor in the tic the rocket kills the player.
    'VISDIE': WAD.item('w31q', 1, ['cmd 1 -1 0 0 0', 'idle 50', 'cmd 1 0 0 0 ATTACK', 'idle 7', 'cmd 1 0 -2 0 0',
                                   'idle 40'],
                       'the light visor taken and the player killed by his own rocket in one tic\'s thinkers: the visor '
                       'at 4200 and the colour map 0 for good (p_user.c:258-262); registered'),
    'CHGDIE': WAD.item('w31f', 1, CHG, 'PLASDIE killed in a change to the pistol: the rifle stays ready with the pistol '
                       'pending, the psprite at S_PLASMADOWN; registered'),
}

# Step 6's rendered items (tools/reference/wire31_frames.py), kept out of ITEMS so that wire31_goldens.py's items are
# unchanged.
VISUAL = {
    'PLASVIS': WAD.item('w31v', 4, ['cmd 3 25 0 0 0', 'idle 30', 'cmd 40 0 0 0 ATTACK', 'idle 40'],
                        'PLASFIRE\'s walk in a dark corridor: the rifle\'s pickup, flash, ball and burst, the cells and arms '
                        'digit 6; registered'),
    'GODVIS': WAD.item('w31v', 1, ['idle 20', 'cmd 8 25 0 0 0', 'cmd 80 0 0 0 ATTACK', 'cmd 30 25 0 0 0', 'idle 30'],
                       'the god face, beaten by the rampage face and the evil grin, under the inverse colour map with '
                       'decorations and the sky in view; registered'),
    'BERVIS': WAD.item('w31v', 2, ['cmd 4 25 0 0 0', 'idle 40', 'cmd 40 25 0 0 0', 'idle 700', 'cmd 16 25 0 0 0',
                                   'idle 60'],
                       'the berserk tint over its palette steps, a damage flash on top, bonuses and the radiation suit; '
                       'registered'),
    'MSGVIS': WAD.item('w31v', 3, ['cmd 70 25 0 0 0', 'idle 20'], 'the eight wire 31 pickup messages in one walk; registered'),
}


# Step 7's two-level item (tools/reference/wire31_carry.py), kept out of ITEMS likewise: E2M1's five pickups, the exit
# switch once the rifle is up (a fist ready at a later load is the address build's declared stop in ST_createWidgets,
# st_stuff.c:1292, e2_goldens.py), the intermission (e2_wad.INTER), then E2M2 with the rifle fired.
CARRY_LINES = ['cmd 60 25 0 0 0', 'idle 40', 'cmd 1 0 0 0 USE'] + WAD.INTER + ['idle 20', 'cmd 4 0 0 0 ATTACK', 'idle 20']
CARRY = {
    'CARRY': WAD.item('w31c', 1, CARRY_LINES,
                      'invulnerability, berserk, the blue skull, the rifle and cells taken on E2M1, which is left by its '
                      'exit switch; E2M2 starts with what G_PlayerFinishLevel kept; registered'),
    'CARRYR': WAD.item('w31c', 1, CARRY_LINES, 'the same in retail (ruling Q5)', mode='retail'),
}


def install():
    """Registers the rooms and items in e2_wad's tables in memory (the module file is not changed); returns a
    function that undoes it."""
    WAD.ROOMS.update(ROOMS); WAD.ITEMS.update(ITEMS); WAD.ITEMS.update(VISUAL); WAD.ITEMS.update(CARRY)
    def undo():
        for k in ROOMS: WAD.ROOMS.pop(k)
        for k in [*ITEMS, *VISUAL, *CARRY]: WAD.ITEMS.pop(k)
    return undo


def files():
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(ROOMS[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())]) for g in ROOMS}
    undo = install()
    try:
        for name in [*ITEMS, *VISUAL, *CARRY]:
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
        print(f'{len(fs)} generated files match their digests ({len(ITEMS) + len(VISUAL) + len(CARRY)} items)')
        return 0
    INPUTS.write_text(text)
    print(f'wrote {INPUTS.relative_to(ROOT)} ({len(fs)} files)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
