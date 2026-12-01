#!/usr/bin/env python3
"""Synthetic rooms and demos of the wire 30 genuine-engine items added at pull request 2, step 6 (floors): the search
bound of floor 37 (Q-p_floor-411), floor 30 with no two-sided line (Q-p_floor-374) and the switch-list bottom textures
of ruling D2 (docs/M7A_REFERENCE_INVESTIGATION.md sections 4.5 and 9); and, for ruling R3 (the game mode), Episode 2
switch textures on wire 30's switch lines and under a 30's bottom, each run in registered and in retail; step 7: a -1
line in a monster's spechit and under shots, and a shotgun blast on two G1 24 lines; ruling D3: crush blood crossing
lines, a thing crushed outside the crusher's sector and the crusher's bottom-step double hit; step 8 (ruling K8): linedef
flag bits 9 to 15, more than 16 reusable switch lines (slots reused, and the 17th button's I_Error) and a teleport
landing in a closed sector; step 9: an SR 63 and an S1 11 switch with an Episode 2 switch texture, in both modes;
review finding 1: an S1 14 plat blocked on its way up, then parked by a WR 89 and restarted by a WR 87; review
question Q1: two DR uses on a rising fast crusher's sector.

Everything is built by this tool with tools/reference/e2_wad.py's room builder, script format and WAD set (imported
read-only; e2_wad.py is not edited and its own files and digests are unchanged). Nothing comes from any IWAD. The files
are generated, not committed: `files()` returns them, wire30_goldens.py writes them beside e2_wad.py's into its work
directory, and tests/reference/wire30_inputs.txt (DOOM-WIRE30-INPUTS-v1) holds the SHA-256 of each, which --check
compares byte for byte with a fresh generation.

  w30.wad      an IWAD with the rooms of ROOMS in Episode 2 map slots (room order fixes sector order, and the builder
               makes the lower sector index the front of every two-sided line).
  w30_gfx.wad  a PWAD loaded after e2_gfx.wad by the D2NEP and D2NEU items only: e2_wad.py's TEXTURE1 with SW2COMM 64
               high (SW1COMM stays 128), a switch pair of unequal heights.
  w30m.wad     an IWAD with the rooms of ruling R3 (ROOMS[MODES]).
  w30m_gfx.wad the same for SW2BLUE (SW1BLUE stays 128), loaded by D2BLUE and D2BLUER only.
  w30x.wad     an IWAD with the rooms of step 7 and ruling D3 (ROOMS[XGROUP]).
  w30k.wad     an IWAD with the rooms of step 8, ruling K8, and step 9's switch room (ROOMS[KGROUP]).
  w30p.wad     an IWAD with review finding 1's blocked plat room and question Q1's crusher room (ROOMS[PGROUP]).
  <ITEM>.lmp   one version-110 demo per item (e2_wad.py's lump writer).

`install()` registers ROOMS, ITEMS and the extra PWAD in e2_wad's tables in memory, for e2_goldens.run and
wire30_goldens.py; `rooms_check()` restates P_GroupLines (p_setup.c:519-547) and the lowerAndChange search
(p_floor.c:403-438) over each built map to assert that the 37 rooms reach the case they are for (design only: every
expected value comes from the genuine engine).

    wire30_wad.py                 write tests/reference/wire30_inputs.txt
    wire30_wad.py --check         regenerate in memory and compare every digest (writes nothing)
    wire30_wad.py --out DIR       write every file under DIR
"""
import argparse, hashlib, struct, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import e2_wad as WAD             # noqa: E402  the room builder, script format and WAD set (read-only)
import m6a_wad as W              # noqa: E402  the WAD writer (read-only)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/wire30_inputs.txt', 'DOOM-WIRE30-INPUTS-v1'
GROUP, GFX = 'w30', 'w30_gfx.wad'
MODES, GFXM = 'w30m', 'w30m_gfx.wad'
XGROUP = 'w30x'
KGROUP = 'w30k'
PGROUP = 'w30p'
hall, E = WAD.hall, WAD.E


def lac_early():
    """LACEARLY: a tagged sector S (64) whose first two-sided line leads to A (96, four lines) and whose fifth line
    leads to B (0, the destination): the bound becomes A's four lines and the search ends before B (no model)."""
    p = WAD.Room('lacearly', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'S', 256, 384, 192, 320, floor=64, tag=1, fpic='M5FLAT4')
    hall(p, 'A', 384, 448, 192, 320, floor=96)
    hall(p, 'B', 192, 256, 256, 320, fpic='M5FLAT6', special=7)
    p.special(a, b, (128, 0), 37, 1)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


def lac_far():
    """LACFAR: a tagged sector S (0) whose only neighbour A (32) has six lines: the search reads past S's four lines
    into A's, the next sector's in the buffer, and the front sector D (0) of A's first line, no neighbour of S, gives
    S its flat and special."""
    p = WAD.Room('lacfar', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'D', 512, 576, 256, 320, fpic='M5FLAT6', special=7)
    hall(p, 'S', 256, 384, 192, 320, tag=1, fpic='M5FLAT4')
    hall(p, 'A', 384, 512, 192, 320, floor=32)
    hall(p, 'C1', 384, 448, 320, 384, floor=48)
    hall(p, 'C2', 448, 512, 320, 384, floor=48)
    p.special(a, b, (128, 0), 37, 1)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


def raise30_alone(floor):
    """RAISE30Z (floor -16), RAISE30P (floor 16): a W1 30 line tagged to a sector with no two-sided line."""
    p = WAD.Room(f'raise30_{floor}', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'ALONE', 256, 384, 192, 320, floor=floor, tag=1, fpic='M5FLAT4')
    p.special(a, b, (128, 0), 30, 1)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


def d2_room(name='d2', bottom='SW1COMM'):
    """D2EQ, D2NEP, D2NEU: the raised sector's one two-sided line is an S1 102 switch (tagged to a step at 32 beside
    the hall) whose front bottom texture is SW1COMM and back bottom M5W72; a W1 30 line behind the player. D2BLUE,
    D2BLUER (ruling R3): the same with SW1BLUE, an Episode 2 switch texture (p_switch.c:72), below."""
    p = WAD.Room(name, wall='M5WALLB')
    h = hall(p, 'HALL', -64, 64, -64, 64)
    w = hall(p, 'WEST', -320, -64, -64, 64)
    r = hall(p, 'RAISE', 64, 192, -64, 64, ceil=256, tag=1, fpic='M5FLAT4')
    hall(p, 'STEP', -64, 64, 64, 128, floor=32, tag=2, fpic='M5FLAT3')
    p.special(h, w, (-64, 0), 30, 1)
    p.special(h, r, (64, 0), 102, 2)
    p.style(h, r, at=(64, 0), s0=dict(bottom=bottom), s1=dict(bottom='M5W72'))
    p.thing(16, 0, E, WAD.PLAYER)
    return p


def switch_e2():
    """SWE2, SWE2R (ruling R3): an SR 61 open switch textured SW1BLUE (alcove A, tag 1: a door north of the hall) and
    an S1 102 lower-floor switch textured SW1WOOD (alcove B, tag 2: a step at 32 beside the hall), both Episode 2
    switch textures (p_switch.c:72-81), which P_InitSwitchList keeps in registered only (p_switch.c:113-119)."""
    p = WAD.Room('swe2', wall='M5WALLA')
    hall(p, 'HALL', -64, 256, -128, 128)
    hall(p, 'DOOR', 64, 128, 128, 160, ceil=0, tag=1, door=True)
    hall(p, 'STEP', -64, 0, -192, -128, floor=32, tag=2, fpic='M5FLAT3')
    a = hall(p, 'ALCA', 256, 288, -96, -32, fpic='M5FLAT3')
    b = hall(p, 'ALCB', 256, 288, 32, 96, fpic='M5FLAT3')
    p.switch(a, (288, -64), 61, 1, 'SW1BLUE')
    p.switch(b, (288, 64), 102, 2, 'SW1WOOD')
    p.thing(240, -64, E, WAD.PLAYER)
    return p


def minus1_monster():
    """MINUS1M (step 7): a zombieman walks along the north wall of a low floor toward the player on a ledge 32 higher;
    the ledge's edge is a -1 line, so the monster's failed step onto it finds the line in spechit (p_map.c:240-244)
    and P_Move sets DI_NODIR (p_enemy.c:310-324), which P_NewChaseDir then reads as its old direction; the player's
    shot down at the monster crosses the line (p_map.c:919-920, P_ShootSpecialLine with no case)."""
    p = WAD.Room('minus1m', wall='M5WALLA')
    low = hall(p, 'LOW', -128, 256, -128, 48)
    ledge = hall(p, 'LEDGE', 256, 448, -128, 128, floor=32, ceil=160, fpic='M5FLAT3')
    p.special(low, ledge, (256, 0), WAD.MINUS1)
    p.thing(400, 40, WAD.WE, WAD.PLAYER)
    p.thing(176, 28, E, WAD.ZOMBIE, WAD.ALL)
    return p


def gun24_both():
    """GUN24B (step 7): two G1 24 switches side by side (alcoves A and B), both tagged to one pit at -64; a shotgun
    blast at their junction: the first pellet to hit raises the floor and clears its line, a pellet on the other
    line finds the sector busy and still clears it (p_spec.c:982-986), and later pellets find special 0."""
    p = WAD.Room('gun24b', wall='M5WALLF')
    hall(p, 'HALL', -64, 512, -128, 128)
    hall(p, 'PIT', 128, 256, 128, 192, floor=-64, tag=1, fpic='M5FLAT4')
    a = hall(p, 'ALCA', 512, 544, -128, 0, fpic='M5FLAT3')
    b = hall(p, 'ALCB', 512, 544, 0, 128, fpic='M5FLAT3')
    p.switch(a, (544, -64), 24, 1, 'SW1BRCOM')
    p.switch(b, (544, 64), 24, 1, 'SW1BRCOM')
    p.thing(0, 0, E, WAD.PLAYER)
    p.thing(64, 0, E, WAD.SHOTGUN)
    return p


def crush_blood():
    """CRUSHB (ruling D3): a 64 x 64 fast crusher C (77, tag 1, entered from the east hall across its own line). Its
    west side is a W1 10 line to lift W (tag 4), its north and south sides WR 88 lines to lifts N and S (tags 2, 3),
    and W's north side a WR 88 line to lift NW (tag 5); each lift is beside a pit at -64, and the open corner keeps
    one-sided walls away from the blood's path. The player is crushed to death in C: a player's body loses MF_SOLID at
    once (p_inter.c:705), so the lethal crush's blood can move (p_map.c:1303-1308) and cross lines (p_spec.c:506-534).
    A Baron asleep in a sealed closet 56 high, outside C but in C's block box, never fits (Q-p_map-1298-2) and takes
    both crushes of the bottom step (p_floor.c:135-147), as does the player."""
    p = WAD.Room('crushb', wall='M5WALLB')
    c = hall(p, 'CRUSH', 0, 64, -32, 32, ceil=90, tag=1, fpic='M5FLAT4')
    h = hall(p, 'HALL', 64, 320, -32, 32)
    w = hall(p, 'LIFTW', -64, 0, -32, 32, tag=4, fpic='M5FLAT3')
    n = hall(p, 'LIFTN', 0, 64, 32, 96, tag=2, fpic='M5FLAT3')
    s = hall(p, 'LIFTS', 0, 64, -96, -32, tag=3, fpic='M5FLAT3')
    nw = hall(p, 'LIFTNW', -64, 0, 32, 96, tag=5, fpic='M5FLAT3')
    hall(p, 'PITW', -128, -64, -32, 32, floor=-64)
    hall(p, 'PITN', -64, 64, 96, 160, floor=-64)
    hall(p, 'PITS', 0, 64, -160, -96, floor=-64)
    hall(p, 'CLOSET', 80, 144, -96, -48, ceil=56)
    p.special(c, h, (64, 0), 77, 1)
    p.special(c, w, (0, 0), 10, 4)
    p.special(c, n, (32, 32), 88, 2)
    p.special(c, s, (32, -32), 88, 3)
    p.special(w, nw, (-32, 32), 88, 5)
    p.thing(288, 0, WAD.WE, WAD.PLAYER)
    p.thing(112, -72, E, WAD.BARON, WAD.ALL | WAD.AMBUSH)
    return p


def plat14_blocked():
    """P14B, P14S, P14R (review finding 1): PLAT14's S1 14 switch (raiseAndChange 32) on the hall's east wall, its
    sector 64 high with a barrel (42 high, no AI) that blocks the rise at 22.5 units: the crushed step turns the plat
    down (p_plats.c:73-79) toward `low`, which EV_DoPlat never writes for this type (p_plats.c:197-205; the driver's
    ZeroFill gives 0), read by the next down step (p_plats.c:108-109). West of the switch a WR 89 (tag 1) parks the
    plat (p_plats.c:273-286) and, further west, a WR 87 (tag 1) restarts it (p_plats.c:153-158, 258-271)."""
    p = WAD.Room('plat14b', wall='M5WALLA')
    a = hall(p, 'HALL', 48, 256, -128, 128, fpic='M5FLAT6')
    b = hall(p, 'HALL2', -192, 48, -128, 128)
    c = hall(p, 'HALL3', -448, -192, -128, 128)
    hall(p, 'PLAT', 64, 192, 128, 256, ceil=64, tag=1)
    p.special(a, b, (48, 0), 89, 1)
    p.special(b, c, (-192, 0), 87, 1)
    p.switch(a, (256, 0), 14, 1)
    p.thing(208, 0, E, WAD.PLAYER)
    p.thing(128, 192, E, WAD.BARREL)
    return p


def drcrush_up():
    """DRCRUSHU (review question Q1): DRCRUSH's room with a fast crusher (WR 77): a DR use on its sector while it rises
    writes -1 into its speed through vldoor_t's `direction` (p_doors.c:426-433, Q-p_doors-416), so T_MovePlane's up
    path lowers the ceiling 1/65536 unit a tic with no pastdest (p_floor.c:167-197); a second use writes 1 (426-427)."""
    p = WAD.Room('drcrushu', wall='M5WALLF')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'CRUSH', 256, 384, -64, 64, tag=1, fpic='M5FLAT4')
    p.special(a, b, (128, 0), 77, 1)
    p.special(b, 2, (256, 0), 1)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


HIGH_FLAGS = -512                 # bits 9 to 15 (0xfe00) as the builder's signed LINEDEFS word; OR'd into each line


def flag_bits():
    """FLAGS (ruling K8): every line carries flag bits 9 to 15 (E2M7's 0xfe00); the player walks through a two-sided
    line and opens a DR door (p_setup.c:375 keeps the word; every read masks a bit of 0 to 8, doomdata.h:101-135)."""
    p = WAD.Room('flags', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 192, -64, 64)
    b = hall(p, 'HALL2', 192, 448, -64, 64)
    d = hall(p, 'DOOR', 448, 480, -64, 64, ceil=0, door=True)
    c = hall(p, 'END', 480, 640, -64, 64)
    p.special(b, d, (448, 0), 1)
    for front, back in ((a, None), (b, None), (d, None), (c, None), (a, b), (b, d), (d, c)):
        p.style(front, back, flags=HIGH_FLAGS)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


def buttons(n=10):
    """BUTTONS, BUTTON17 (ruling K8): a hub with two corridors of `n` GR 46 lines each (SW1COMM, tag 1: one door),
    east and north, more than MAXBUTTONS (16) reusable lines in all; one pistol shot along a corridor crosses its
    two-sided lines and starts a button on each (p_map.c:919-920, p_spec.c:987-991, p_switch.c:155-190)."""
    p = WAD.Room('buttons', wall='M5WALLA')
    hub = hall(p, 'HUB', -64, 64, -64, 64)
    for axis in 'EN':
        prev = hub
        for k in range(n + 1):
            lo, hi = 64 + 16 * k, 80 + 16 * k if k < n else 288
            s = hall(p, f'{axis}{k}', lo, hi, -32, 32) if axis == 'E' else hall(p, f'{axis}{k}', -32, 32, lo, hi)
            at = (lo, 0) if axis == 'E' else (0, lo)
            if k < n:
                p.special(prev, s, at, 46, 1)
                p.style(prev, s, at=at, s0=dict(mid='SW1COMM'))
            prev = s
    hall(p, 'DOOR', -32, 32, -96, -64, ceil=0, tag=1, door=True)
    p.thing(0, 0, E, WAD.PLAYER)
    return p


def landing_closed():
    """LANDC (ruling K8): a teleport landing in a closed sector (floor = ceiling, as E2M1's two), away from the hall;
    the player crosses a WR 97 line and P_TeleportMove places it there with no height test (p_map.c:115-177), then
    keeps walking."""
    p = WAD.Room('landc', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 192, -64, 64)
    b = hall(p, 'HALL2', 192, 320, -64, 64)
    hall(p, 'CLOSED', 64, 128, 64, 128, ceil=0, tag=1, fpic='M5FLAT4')
    p.special(a, b, (192, 0), W.WR_TELEPORT, 1)
    p.thing(0, 0, E, WAD.PLAYER)
    p.thing(96, 96, E, WAD.TELEPORTMAN)
    return p


def landing_monster():
    """LANDM (ruling K8): the same for a zombieman, which wakes on sight and crosses a WR 97 line (a non-player may,
    p_spec.c:520-534) onto a landing in a closed sector, then keeps chasing (P_Move fails there)."""
    p = WAD.Room('landm', wall='M5WALLA')
    a = hall(p, 'WEST', -320, 0, -64, 64)
    b = hall(p, 'EAST', 0, 320, -64, 64)
    hall(p, 'CLOSED', 128, 192, 64, 128, ceil=0, tag=1, fpic='M5FLAT4')
    p.special(a, b, (0, 0), W.WR_TELEPORT, 1)
    p.thing(256, 0, WAD.WE, WAD.PLAYER)
    p.thing(-128, 0, E, WAD.ZOMBIE, WAD.ALL)
    p.thing(160, 96, E, WAD.TELEPORTMAN)
    return p


def switch_63():
    """SW63, SW63R (step 9, the load probe's finding): an SR 63 door switch and an S1 11 exit switch (never pressed),
    both textured SW1BLUE, an Episode 2 switch texture that P_InitSwitchList keeps in registered only
    (p_switch.c:72, 113-119): the original loads such lines in both modes and the press decides."""
    p = WAD.Room('sw63', wall='M5WALLA')
    hall(p, 'HALL', -64, 256, -128, 128)
    hall(p, 'DOOR', 64, 128, 128, 160, ceil=0, tag=1, door=True)
    a = hall(p, 'ALCA', 256, 288, -96, -32, fpic='M5FLAT3')
    b = hall(p, 'ALCB', 256, 288, 32, 96, fpic='M5FLAT3')
    p.switch(a, (288, -64), 63, 1, 'SW1BLUE')
    p.switch(b, (288, 64), 11, 0, 'SW1BLUE')
    p.thing(240, -64, E, WAD.PLAYER)
    return p


ROOMS = {GROUP: {'E2M1': lac_early, 'E2M2': lac_far, 'E2M3': lambda: raise30_alone(-16), 'E2M4': lambda: raise30_alone(16),
                 'E2M5': d2_room},
         MODES: {'E2M1': switch_e2, 'E2M2': lambda: d2_room('d2blue', 'SW1BLUE')},
         XGROUP: {'E2M1': minus1_monster, 'E2M2': gun24_both, 'E2M3': crush_blood},
         KGROUP: {'E2M1': flag_bits, 'E2M2': buttons, 'E2M3': landing_closed, 'E2M4': landing_monster,
                  'E2M5': switch_63},
         PGROUP: {'E2M1': plat14_blocked, 'E2M2': drcrush_up}}
PRESS = ['idle 2', 'cmd 1 0 0 0 USE', 'idle 4', 'cmd 30 -25 0 0 0', 'idle 120']
SHOOT_EAST = ['idle 20', 'cmd 1 0 0 0 ATTACK']
P14WALK = ['idle 2', 'cmd 1 0 0 0 USE', 'idle 16', 'cmd 30 -25 0 0 0', 'idle 40']
SWPRESS = ['idle 2', 'cmd 1 0 0 0 USE', 'idle 4', 'cmd 11 0 -40 0 0', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 80']
ITEMS = {
    'LACEARLY': WAD.item(GROUP, 1, ['cmd 20 25 0 0 0', 'idle 100'],
                         'a W1 37 whose search bound becomes a four-line neighbour\'s and ends before the model (Q-p_floor-411)'),
    'LACFAR': WAD.item(GROUP, 2, ['cmd 20 25 0 0 0', 'idle 20'],
                       'a W1 37 whose search reads the next sector\'s lines and copies a foreign flat and special (Q-p_floor-411)'),
    'RAISE30Z': WAD.item(GROUP, 3, ['cmd 20 25 0 0 0', 'idle 200'],
                         'a W1 30 on a sector at -16 with no two-sided line: floor + MAXINT, one unit a tic (Q-p_floor-374)'),
    'RAISE30P': WAD.item(GROUP, 4, ['cmd 20 25 0 0 0', 'idle 20'],
                         'a W1 30 on a sector at 16 with no two-sided line: floor + MAXINT overflows (Q-p_floor-374)'),
    'D2EQ': WAD.item(GROUP, 5, PRESS, 'ruling D2: an S1 102 switch with SW1COMM below pressed, then a W1 30 (pair heights equal)'),
    'D2NEP': WAD.item(GROUP, 5, PRESS, 'ruling D2: the same with SW2COMM 64 high, pressed before the 30'),
    'D2NEU': WAD.item(GROUP, 5, ['idle 7', 'cmd 30 -25 0 0 0', 'idle 120'], 'ruling D2: SW2COMM 64 high, the switch not pressed'),
    'SWE2': WAD.item(MODES, 1, SWPRESS, 'ruling R3: an SR 61 switch (SW1BLUE) then an S1 102 switch (SW1WOOD), registered'),
    'SWE2R': WAD.item(MODES, 1, SWPRESS, 'ruling R3: the same in retail', mode='retail'),
    'D2BLUE': WAD.item(MODES, 2, PRESS, 'rulings D2, R3: SW1BLUE below the S1 102, SW2BLUE 64 high, pressed, registered'),
    'D2BLUER': WAD.item(MODES, 2, PRESS, 'rulings D2, R3: the same in retail', mode='retail'),
    'MINUS1M': WAD.item(XGROUP, 1, ['idle 30', 'cmd 1 0 0 0 ATTACK', 'idle 120'],
                        'a -1 line in a monster\'s spechit (its failed step onto a ledge) and under the player\'s shot'),
    'GUN24B': WAD.item(XGROUP, 2, ['cmd 6 25 0 0 0', 'idle 40', 'cmd 1 0 0 0 ATTACK', 'idle 100'],
                       'a shotgun blast on two G1 24 lines tagged to one sector: both cleared, one floor'),
    'CRUSHB': WAD.item(XGROUP, 3, ['cmd 31 25 0 0 0', 'idle 160'],
                       'ruling D3: the player crushed to death, the blood crossing a lift line; a Baron outside hit twice'),
    'FLAGS': WAD.item(KGROUP, 1, ['cmd 62 25 0 0 0', 'cmd 1 0 0 0 USE', 'idle 40', 'cmd 40 25 0 0 0', 'idle 10'],
                      'ruling K8: lines with flag bits 9 to 15 set, walked through, and a DR door on them used'),
    'BUTTONS': WAD.item(KGROUP, 2, SHOOT_EAST + ['idle 40', 'cmd 1 0 0 64 0', 'idle 2', 'cmd 1 0 0 0 ATTACK', 'idle 60'],
                        'ruling K8: 10 GR 46 buttons, then 10 more after the first are released: slots reused'),
    'BUTTON17': WAD.item(KGROUP, 2, SHOOT_EAST + ['idle 24', 'cmd 1 0 0 64 0', 'idle 2', 'cmd 1 0 0 0 ATTACK', 'idle 20'],
                         'ruling K8: 10 GR 46 buttons, then 10 more within 35 tics: the 17th stops the game (p_switch.c:189)'),
    'LANDC': WAD.item(KGROUP, 3, ['cmd 80 25 0 0 0', 'idle 10'],
                      'ruling K8: a WR 97 teleport onto a landing in a closed sector, then walking'),
    'LANDM': WAD.item(KGROUP, 4, ['idle 160'], 'ruling K8: a zombieman\'s WR 97 teleport onto a landing in a closed sector'),
    'SW63': WAD.item(KGROUP, 5, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 60'],
                     'an SR 63 switch (SW1BLUE) beside an S1 11 one, both loaded; the 63 pressed, registered'),
    'SW63R': WAD.item(KGROUP, 5, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 60'], 'the same in retail', mode='retail'),
    # 80 idle tics: the run ends while the plat still goes down (the waiting plat's count then goes below 0)
    'P14B': WAD.item(PGROUP, 1, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 80'],
                     'an S1 14 plat blocked by a barrel turns down toward its never-written low (Q-p_plats-197)'),
    'P14S': WAD.item(PGROUP, 1, P14WALK, 'the same, parked by a WR 89 crossed in the tic after the blocked step'),
    'P14R': WAD.item(PGROUP, 1, P14WALK[:-1] + ['cmd 30 -25 0 0 0', 'idle 20'],
                     'the same, parked by the 89 and restarted by a WR 87: its down step reads low'),
    'DRCRUSHU': WAD.item(PGROUP, 2, ['cmd 26 25 0 0 0', 'idle 70', 'cmd 1 0 0 0 USE', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 30'],
                         'a DR use on a rising fast crusher writes -1 into its speed, a second use 1 (Q-p_doors-416)'),
}
EXTRA = {'D2NEP': [GFX], 'D2NEU': [GFX], 'D2BLUE': [GFXM], 'D2BLUER': [GFXM]}
# The sanitizer builds' expected stop (wire30_goldens.py): the signed overflow of raiseToTexture's floor + MAXINT.
STOPS = {'RAISE30P': 'p_floor.c'}
# The items whose genuine run ends in I_Error in every build (wire30_goldens.py): the call's file:line and message.
ERRORS = {'BUTTON17': ('p_switch.c:189', 'P_StartButton: no button slots left!')}
# The sectors whose floor, flat and special each item's facts follow (wire30_goldens.py prints them).
FACT_SECTORS = {'LACEARLY': 2, 'LACFAR': 3, 'RAISE30Z': 2, 'RAISE30P': 2, 'D2EQ': 2, 'D2NEP': 2, 'D2NEU': 2, 'SWE2': 2,
                'SWE2R': 2, 'D2BLUE': 2, 'D2BLUER': 2, 'MINUS1M': 1, 'GUN24B': 1, 'CRUSHB': 0, 'FLAGS': 2,
                'BUTTONS': 23, 'BUTTON17': 23, 'LANDC': 2, 'LANDM': 2,
                'SW63': 1, 'SW63R': 1, 'P14B': 3, 'P14S': 3, 'P14R': 3, 'DRCRUSHU': 2}
# The items of ruling R3 whose switch lines, sounds and buttons wire30_goldens.py prints as well.
SWITCH_ITEMS = ('SWE2', 'SWE2R', 'D2BLUE', 'D2BLUER', 'GUN24B', 'BUTTONS', 'BUTTON17', 'SW63', 'SW63R')
# The items whose things, lines and movers wire30_goldens.py prints as well (step 7, ruling D3).
THING_ITEMS = ('MINUS1M', 'GUN24B', 'CRUSHB', 'FLAGS', 'LANDC', 'LANDM')


def wads(name):
    return WAD.wads(name) + EXTRA.get(name, [])


def install():
    """Registers the rooms, items and extra PWAD in e2_wad's tables in memory (the module file is not changed);
    returns a function that undoes it."""
    saved = WAD.wads
    WAD.ROOMS.update(ROOMS); WAD.ITEMS.update(ITEMS)
    WAD.wads = lambda name: saved(name) + EXTRA.get(name, [])
    def undo():
        WAD.wads = saved
        for k in ROOMS: WAD.ROOMS.pop(k)
        for k in ITEMS: WAD.ITEMS.pop(k)
    return undo


def gfx(name=b'SW2COMM'):
    """e2_wad.py's TEXTURE1 with `name`'s maptexture_t height (offset 14) set to 64."""
    t1 = bytearray(WAD.texture1()[1])
    hits = [at for at in struct.unpack_from('<%di' % struct.unpack_from('<i', t1)[0], t1, 4) if t1[at:at + 8].rstrip(b'\0') == name]
    assert len(hits) == 1
    struct.pack_into('<h', t1, hits[0] + 14, 64)
    return W.wad(b'PWAD', [('TEXTURE1', bytes(t1))])


# ------------------------------------------------------------- design checks (not expected values) ----------
def parsed(room):
    lumps = dict(WAD.map_lumps(room))
    ld, sd, se = lumps['LINEDEFS'], lumps['SIDEDEFS'], lumps['SECTORS']
    lines = [struct.unpack_from('<7h', ld, 14 * k) for k in range(len(ld) // 14)]
    side_sector = [struct.unpack_from('<h', sd, 30 * k + 28)[0] for k in range(len(sd) // 30)]
    floors = [struct.unpack_from('<h', se, 26 * k)[0] for k in range(len(se) // 26)]
    groups = [[] for _ in floors]
    for i, l in enumerate(lines):
        f = side_sector[l[5]]; groups[f].append(i)
        if l[6] != -1 and side_sector[l[6]] != f: groups[side_sector[l[6]]].append(i)
    return lines, side_sector, floors, groups


def lac_search(room, own):
    """(destination, model or None or 'past', whether a model is among own's neighbours) of the 37 search."""
    lines, ss, floors, groups = parsed(room)
    other = lambda l, s: ss[l[6]] if ss[l[5]] == s else ss[l[5]]
    nbrs = [other(lines[i], own) for i in groups[own] if lines[i][2] & 4]
    dest = min([floors[own]] + [floors[n] for n in nbrs])
    buf, base, sec, i = [x for g in groups for x in g], sum(len(g) for g in groups[:own]), own, 0
    while i < len(groups[sec]):
        if base + i >= len(buf): return dest, 'past', nbrs
        l = lines[buf[base + i]]; i += 1
        if l[2] & 4:
            sec = other(l, own)
            if floors[sec] == dest: return dest, sec, nbrs
    return dest, None, nbrs


def rooms_check():
    dest, model, nbrs = lac_search(lac_early(), 2)
    assert model is None and 4 in nbrs, ('LACEARLY must end early before its neighbour B', dest, model, nbrs)
    dest, model, nbrs = lac_search(lac_far(), 3)
    assert model == 2 and 2 not in nbrs, ('LACFAR must copy the foreign sector D', dest, model, nbrs)
    for floor in (-16, 16):
        lines, ss, floors, groups = parsed(raise30_alone(floor))
        assert not any(lines[i][2] & 4 for i in groups[2]), 'the 30 sector has no two-sided line'


def files():
    rooms_check()
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(ROOMS[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())]) for g in ROOMS}
    out[GFX], out[GFXM] = gfx(), gfx(b'SW2BLUE')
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
