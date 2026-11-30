#!/usr/bin/env python3
"""Synthetic map slots, Episode 2 pictures, music placeholders and demo scripts of the Episode 2 genuine-engine items
(the Episode 2 investigation, phase 1, "the genuine side").

Everything here is drawn or written by this tool: nothing comes from any IWAD (lump NAMES the engine looks up are id's
constants). The files are generated, not committed: `files()` returns them, e2_goldens.py writes them into its work
directory, and tests/reference/e2_inputs.txt (DOOM-E2-INPUTS-v1) holds the SHA-256 of each, which --check compares
byte for byte with a fresh generation.

  <group>.wad  IWADs built with the M6a room builder (m6a_wad.Room, m6a_wad.iwad; read-only), one per group of
               ROOMS, each map in the slot its items need (E2M8 for the boss rules, E2M9 for the secret level).
               Things are placed by doomednum (info.c); angles in degrees; options are the THINGS flags (1 easy,
               2 medium, 4 hard, 8 ambush; p_mobj.c:740-751). A line special of -1 is written as 65535 (the
               LINEDEFS field is a short, doomdata.h:89; P_LoadLineDefs keeps it, p_setup.c:376).
  e2_gfx.wad   a PWAD loaded after the M6a set: the episode-2 intermission names WI_loadData caches for epsd 1
               (WIMAP1, WILV10-18, WIA10000-WIA10600, WIA10700-02; wi_stuff.c:1548-1620), SFLR6_1 and VICTORY2
               (f_finale.c:123, 723-724), D_E2M1-D_E2M9 (s_sound.c:235-236; our own ASCII lines, not music), and
               PNAMES and TEXTURE1: the M5a texture directory (m5a_gfx.textures, read-only) in its order, with SKY2
               drawn from a patch of its own (E2SKY2) so a frame shows which sky texture the engine chose.
  demos        tools/reference/m4b_scripts.py text (read-only) with `map E2Mm` (header bytes 2 and 3); the skill,
               respawnparm and fastparm bytes (1, 5, 6) are patched after the frozen format. One lump per item.

ITEMS: name -> dict(group, map, skill, mode, lines, what[, respawn, fast]). WADSET: the WADs every item loads after its
IWAD (the M5b set, the M5c sounds, the M6a pictures and music, e2_gfx.wad).

    e2_wad.py                 write tests/reference/e2_inputs.txt (the digests)
    e2_wad.py --check         regenerate in memory and compare every digest (writes nothing)
    e2_wad.py --out DIR       write every file under DIR (authoring and the goldens' work directory)
    e2_wad.py --list          files, sizes, digests; items with their tics
"""
import argparse, hashlib, struct, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import m4b_scripts as S          # noqa: E402  the script format (read-only)
import m5a_gfx as X              # noqa: E402  the M5a texture directory (read-only)
import m6a_wad as W              # noqa: E402  the room builder, WAD writer and picture helpers (read-only)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/e2_inputs.txt', 'DOOM-E2-INPUTS-v1'
GFX = 'e2_gfx.wad'
WADSET = ['tests/reference/m5b_gfx.wad', 'tests/reference/m5c_sfx.wad', 'tests/reference/m6a_wads/m6a_gfx.wad',
          'tests/reference/m6a_wads/m6a_music.wad']
E, N, WE, SO = 0, 90, 180, 270
PLAYER, ZOMBIE, SERGEANT, IMP, DEMON, BARON = 1, 3004, 9, 3001, 3002, 3003
CACO, SKULL, CYBER, BARREL, TELEPORTMAN = 3005, 3006, 16, 2035, 14
PISTOLAMMO, SHOTGUN, CHAINGUN, PLASMA, CELL, CELLPACK, BACKPACK = 2007, 2001, 2002, 2004, 2047, 17, 8
STIM, MEDIKIT, INVUL, BERSERK, SUIT = 2011, 2012, 2022, 2023, 2025
BLUECARD, YELLOWCARD, REDCARD, BLUESKULL, YELLOWSKULL, REDSKULL = 5, 6, 13, 40, 39, 38
HANG50, HANG60, DEADSOUL, COLUMN = 50, 60, 23, 30
EASY, MEDIUM, HARD, AMBUSH = 1, 2, 4, 8
ALL = EASY | MEDIUM | HARD
MINUS1 = 32767                                            # placeholder in the builder; written as 65535 (-1)
ML_BLOCKING, ML_BLOCKMONSTERS, ML_SOUNDBLOCK = 1, 2, 64   # doomdata.h


class Room(W.Room):
    """The M6a room with any line special (the builder writes special and tag as given)."""

    def special(self, front, back, at, special, tag=0):
        self.specials.append((front, back, at, special, tag))

    def switch(self, front, at, special, tag=0, tex='SW1COMM'):
        self.special(front, None, at, special, tag)
        self.style(front, None, at=at, s0=dict(mid=tex))


def room(name, x0, y0, x1, y1, wall='M5WALLA', **kw):
    p = Room(name, wall=wall)
    s = p.sector('ROOM', [(x0, y0, x1, y1)], light=192, fpic='M5FLAT1', cpic='M5FLAT2', **kw)
    return p, s


def sec(p, label, rect, floor=0, ceil=128, fpic='M5FLAT3', **kw):
    return p.sector(label, [rect], floor=floor, ceil=ceil, light=kw.pop('light', 192), fpic=fpic, cpic=kw.pop('cpic', 'M5FLAT2'), **kw)


# ---------------------------------------------------------------- rooms ---------------------------------
def hall(p, label, x0, x1, y0=-128, y1=128, floor=0, ceil=128, fpic='M5FLAT1', **kw):
    return p.sector(label, [(x0, y0, x1, y1)], floor=floor, ceil=ceil, light=kw.pop('light', 192), fpic=fpic,
                    cpic=kw.pop('cpic', 'M5FLAT2'), **kw)


def start_room():
    """A hall open to the sky (F_SKY1 ceiling over the east half), so a frame shows the sky texture."""
    p = Room('start', wall='M5WALLA')
    hall(p, 'HALL', -64, 256)
    hall(p, 'OUT', 256, 768, -256, 256, ceil=256, fpic='M5FLAT4', cpic='F_SKY1')
    p.thing(0, 0, E, PLAYER)
    return p


# --- monsters (B1) ---
def skull_hall():
    """SKULLPL, SKULLSHT: a Lost Soul facing the player down a hall."""
    p = Room('skull', wall='M5WALLA')
    hall(p, 'HALL', -64, 768, ceil=160)
    p.thing(0, 0, E, PLAYER)
    p.thing(448, 0, WE, SKULL)
    return p


def skull_far():
    """SKULLSHT: a Lost Soul at the far end of a long hall (a long charge to shoot into)."""
    p = Room('skullfar', wall='M5WALLA')
    hall(p, 'HALL', -64, 1088, ceil=160)
    p.thing(0, 0, E, PLAYER)
    p.thing(896, 24, WE, SKULL)
    return p


def skull_wall():
    """SKULLWAL: the player on a ledge 64 high behind an ML_BLOCKMONSTERS line; the charge stops at the line."""
    p = Room('skullwal', wall='M5WALLA')
    a = hall(p, 'LEDGE', -64, 128, floor=64, ceil=224, fpic='M5FLAT3')
    b = hall(p, 'HALL', 128, 1024, ceil=224)
    p.style(a, b, flags=ML_BLOCKMONSTERS)
    p.thing(0, 0, E, PLAYER)
    p.thing(768, 0, WE, SKULL)
    return p


def skull_pickup():
    """SKULLPK: a stimpack on the charge's path."""
    p = Room('skullpk', wall='M5WALLA')
    hall(p, 'HALL', -64, 768, ceil=160)
    p.thing(0, 0, E, PLAYER)
    p.thing(160, 0, E, STIM)
    p.thing(320, 12, WE, SKULL)
    return p


def skull_floor():
    """SKULLFLR: the skull charges down from a ledge 64 high and meets a raised block (floor 56) on the way."""
    p = Room('skullflr', wall='M5WALLA')
    hall(p, 'HALL', -64, 192, ceil=192)
    hall(p, 'BLOCK', 192, 448, floor=56, ceil=192, fpic='M5FLAT3')
    hall(p, 'MID', 448, 640, ceil=192)
    hall(p, 'LEDGE', 640, 832, floor=64, ceil=192, fpic='M5FLAT4')
    p.thing(0, 0, E, PLAYER)
    p.thing(736, 0, WE, SKULL)
    return p


def skull_ceiling():
    """SKULLCEI: the player on a ledge 72 high; the skull charges up from the floor under a ceiling 128 high."""
    p = Room('skullcei', wall='M5WALLA')
    hall(p, 'LEDGE', -64, 128, floor=72, ceil=224, fpic='M5FLAT3')
    hall(p, 'HALL', 128, 832, ceil=128)
    p.thing(0, 0, E, PLAYER)
    p.thing(736, 0, WE, SKULL)
    return p


def skull_die():
    """SKULLDIE: a shotgun at the player's feet and a Lost Soul down the hall."""
    p = Room('skulldie', wall='M5WALLA')
    hall(p, 'HALL', -64, 768, ceil=160)
    p.thing(0, 0, E, PLAYER)
    p.thing(16, 0, E, SHOTGUN)
    p.thing(448, 0, WE, SKULL)
    return p


def skull_freed():
    """SKULLFRE: the charge at the player slams a barrel between them (the barrel's `target` becomes the skull,
    p_inter.c:904-911; a barrel's threshold never decays); the player walks into a side hall, kills the skull there, and
    the skull is removed (S_NULL) and freed; then he shoots the barrel from out of its range, and its explosion passes
    the freed skull as the source of the damage it does to a sleeping zombieman beside it (p_enemy.c:1600)."""
    p = Room('skullfre', wall='M5WALLA')
    hall(p, 'HALL', -256, 768, -64, 64, ceil=160)
    hall(p, 'SIDE', -256, -64, 64, 640, ceil=160)
    hall(p, 'NICHE', 64, 128, -128, -64, ceil=160)
    p.thing(-160, 0, E, PLAYER)
    p.thing(-128, 0, E, SHOTGUN)
    p.thing(96, 0, E, BARREL)
    p.thing(96, -100, N, ZOMBIE, ALL | AMBUSH)
    p.thing(320, 24, WE, SKULL)
    return p


def caco_attack():
    """CACOATK: a Cacodemon facing the player across a tall room (balls at range, then the bite)."""
    p = Room('cacoatk', wall='M5WALLB')
    hall(p, 'HALL', -64, 768, -256, 256, ceil=256)
    p.thing(0, 0, E, PLAYER)
    p.thing(192, 0, WE, CACO)
    return p


def caco_bite():
    """CACOBITE: a Cacodemon within melee range of the player (P_CheckMeleeRange: 64 - 20 + 16 units) in a closet it
    cannot walk out of."""
    p = Room('cacobite', wall='M5WALLB')
    hall(p, 'HALL', -64, 96, -48, 48, ceil=192)
    p.thing(0, 0, E, PLAYER)
    p.thing(56, 0, WE, CACO)
    return p


def caco_floor():
    """CACOFLR: the player on a balcony 64 high behind an ML_BLOCKMONSTERS line; a Cacodemon on the floor below."""
    p = Room('cacoflr', wall='M5WALLB')
    a = hall(p, 'FLOOR', 0, 512, -256, 96, ceil=256)
    b = hall(p, 'BALCONY', 0, 512, 96, 256, floor=64, ceil=256, fpic='M5FLAT3')
    p.style(a, b, flags=ML_BLOCKMONSTERS)
    p.thing(256, 192, SO, PLAYER)
    p.thing(256, -96, N, CACO)
    return p


def cyber_room():
    """CYBATK: a Cyberdemon 112 units from the player: its rockets explode on the player within its own blast radius."""
    p = Room('cyber', wall='M5WALLC')
    hall(p, 'HALL', -64, 176, -128, 128, ceil=192)
    p.thing(0, 0, E, PLAYER)
    p.thing(112, 0, WE, CYBER)
    return p


def cyber_range():
    """CYBRANGE: one Cyberdemon far down a long hall (P_CheckMissileRange's cap of 160 for MT_CYBORG); invulnerability
    at the player's feet keeps him alive, so the Cyberdemon checks its range many times."""
    p = Room('cybrange', wall='M5WALLC')
    hall(p, 'HALL', -64, 1664, ceil=192)
    p.thing(0, 0, E, PLAYER)
    p.thing(16, 0, E, INVUL)
    p.thing(1536, 0, WE, CYBER)
    return p


def boss_room(kind, floor_special=0):
    """A start hall with a WR teleport (97) into a separate arena whose destination is on the monster: the arrival
    telefrags it (PIT_StompThing, p_map.c:102-105), so its death chain runs to A_BossDeath."""
    p = Room('boss', wall='M5WALLC')
    s = hall(p, 'START', -64, 128, -64, 64, special=floor_special)
    t = hall(p, 'TELE', 128, 256, -64, 64, fpic='M5FLAT7')
    p.special(s, t, (128, 0), W.WR_TELEPORT, 1)
    hall(p, 'ARENA', 512, 768, -128, 128, ceil=192, tag=1, special=floor_special, fpic='M5FLAT8')
    p.thing(0, 0, E, PLAYER)
    p.thing(640, 0, E, TELEPORTMAN)
    p.thing(640, 0, WE, kind)
    return p


# --- weapons and items (B2) ---
def corridor(name, things, wall='M5WALLE', length=1024, ceil=128, extra=None):
    p = Room(name, wall=wall)
    s = hall(p, 'HALL', -64, length, ceil=ceil)
    p.thing(0, 0, E, PLAYER)
    for t in things: p.thing(*t)
    if extra: extra(p, s)
    return p


def keys_room():
    """KEYSKULL: the blue skull on the path, a blue DR door (26) and then a yellow D1 door (34) the player cannot open."""
    p = Room('keys', wall='M5WALLE')
    a = hall(p, 'HALL', -64, 256, -64, 64)
    d1 = hall(p, 'DOOR1', 256, 288, -64, 64, ceil=0, door=True)
    b = hall(p, 'HALL2', 288, 512, -64, 64)
    d2 = hall(p, 'DOOR2', 512, 544, -64, 64, ceil=0, door=True)
    hall(p, 'HALL3', 544, 768, -64, 64)
    p.special(a, d1, (256, 0), 26)
    p.special(b, d2, (512, 0), 34)
    p.thing(0, 0, E, PLAYER)
    p.thing(96, 0, E, BLUESKULL)
    return p


def invul_room():
    """INVUL: invulnerability at the start, a 20-damage floor (special 16) and an imp on a ledge it cannot leave."""
    p = Room('invul', wall='M5WALLE')
    hall(p, 'START', -64, 128)
    hall(p, 'POOL', 128, 512, special=16, fpic='NUKAGE1')
    hall(p, 'LEDGE', 512, 768, floor=48, ceil=176, fpic='M5FLAT3')
    p.thing(0, 0, E, PLAYER)
    p.thing(32, 0, E, INVUL)
    p.thing(640, 0, WE, IMP)
    return p


def berserk_room():
    """BERSERK: a 5-damage strip (special 7), the berserk pack, a zombieman asleep facing away down the hall."""
    p = Room('berserk', wall='M5WALLE')
    hall(p, 'START', -64, 64)
    hall(p, 'STRIP', 64, 192, special=7, fpic='NUKAGE1')
    hall(p, 'HALL', 192, 768)
    p.thing(0, 0, E, PLAYER)
    p.thing(320, 0, E, BERSERK)
    p.thing(448, 0, E, ZOMBIE, ALL | AMBUSH)
    return p


def hang_room():
    """HANGING: a solid hanging body (thing 50, MF_SPAWNCEILING, height 84) in a hall 192 high, on the player's path."""
    return corridor('hang', [(192, 0, E, HANG50)], ceil=192)


def hang_door():
    """HANGDOOR: a non-solid hanging body (thing 60, height 68) in an open door sector; a WR 75 close line before it,
    then the door's own DR line (1) used to reopen it."""
    p = Room('hangdoor', wall='M5WALLE')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    d = hall(p, 'DOOR', 256, 320, -64, 64, tag=1, door=True)
    hall(p, 'HALL3', 320, 512, -64, 64)
    p.special(a, b, (128, 0), 75, 1)
    p.special(b, d, (256, 0), 1)
    p.thing(0, 0, E, PLAYER)
    p.thing(288, 0, E, HANG60)
    return p


def deco_room():
    """DEADSOUL: a dead Lost Soul (23, removes itself), a dead demon (21) and a dead Cacodemon (22) on the path."""
    return corridor('deco', [(96, 0, E, DEADSOUL), (160, 0, E, 21), (224, 0, E, 22)])


# --- specials (B4) ---
def minus1_room():
    """MINUS1: a two-sided line with special -1 32 units before an S1 103 switch on the east wall; the switch opens a
    door sector to the north."""
    p = Room('minus1', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 256, -64, 64)
    b = hall(p, 'STRIP', 256, 288, -64, 64)
    hall(p, 'DOOR', 96, 160, 64, 96, ceil=0, tag=1, door=True)
    p.special(a, b, (256, 0), MINUS1)
    p.switch(b, (288, 0), 103, 1)
    p.thing(192, 0, E, PLAYER)
    return p


def close3_room():
    """CLOSE3: an open door sector (ceiling 128, tag 1) with a zombieman asleep in it; a W1 close line (3) before it."""
    p = Room('close3', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'DOOR', 256, 320, -64, 64, tag=1, door=True)
    hall(p, 'HALL3', 320, 512, -64, 64)
    p.special(a, b, (128, 0), 3, 1)
    p.thing(0, 0, E, PLAYER)
    p.thing(288, 0, E, ZOMBIE, ALL | AMBUSH)
    return p


def close75_room():
    """CLOSE75: an open door sector (tag 1) with its own DR line (1); a WR close line (75) and a WR open line (86) on
    the same tag before it."""
    p = Room('close75', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 192, -64, 64)
    c = hall(p, 'HALL3', 192, 256, -64, 64)
    d = hall(p, 'DOOR', 256, 320, -64, 64, tag=1, door=True)
    hall(p, 'HALL4', 320, 512, -64, 64)
    p.special(a, b, (128, 0), 75, 1)
    p.special(b, c, (192, 0), 86, 1)
    p.special(c, d, (256, 0), 1)
    p.thing(0, 0, E, PLAYER)
    return p


def switch_room(tex='SW1COMM', special_a=61, special_b=29):
    """SW29: an SR open switch (61) and an S1 raise switch (29) in two alcoves of the east wall, both tagged to one
    door sector."""
    p = Room('sw29', wall='M5WALLA')
    hall(p, 'HALL', -64, 256, -128, 128)
    hall(p, 'DOOR', 64, 128, 128, 160, ceil=0, tag=1, door=True)
    a = hall(p, 'ALCA', 256, 288, -96, -32, fpic='M5FLAT3')
    b = hall(p, 'ALCB', 256, 288, 32, 96, fpic='M5FLAT3')
    p.switch(a, (288, -64), special_a, 1, tex)
    p.switch(b, (288, 64), special_b, 1, tex)
    p.thing(240, -64, E, PLAYER)
    return p


def plat10_room():
    """PLAT10: an imp awake down the hall walks across a W1 plat line (10) tagged to a lift alcove 64 high."""
    p = Room('plat10', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 320)
    b = hall(p, 'HALL2', 320, 832)
    hall(p, 'LIFT', 0, 128, 128, 192, floor=64, ceil=192, tag=1, fpic='M5FLAT3')
    p.special(a, b, (320, 0), 10, 1)
    p.thing(0, -64, E, PLAYER)
    p.thing(704, 0, WE, IMP)
    return p


def plat14_room():
    """PLAT14: an S1 raise-and-change switch (14) whose front sector has flat M5FLAT6, tagged to a sector of M5FLAT1."""
    p = Room('plat14', wall='M5WALLA')
    a = hall(p, 'HALL', -64, 256, -128, 128, fpic='M5FLAT6')
    hall(p, 'PLAT', 64, 192, 128, 256, tag=1)
    p.switch(a, (256, 0), 14, 1)
    p.thing(208, 0, E, PLAYER)
    return p


def perp_room():
    """PERP87: two plat sectors on tag 1 and a lift sector on tag 2; WR lines in walk order 87 (tag 1), 88, 89, 88 and
    87 (tag 2): perpetual plats with their status draws, a down-wait-up lift stopped by 89, ignored by its own 88 and
    restarted by 87."""
    p = Room('perp', wall='M5WALLA')
    xs = [-64, 128, 256, 384, 512, 640, 832]
    hs = [hall(p, f'H{k}', xs[k], xs[k + 1], -64, 64) for k in range(6)]
    for k, (sp, tag) in enumerate(((87, 1), (88, 2), (89, 2), (88, 2), (87, 2))): p.special(hs[k], hs[k + 1], (xs[k + 1], 0), sp, tag)
    hall(p, 'LIFT', 0, 128, 64, 128, floor=64, ceil=192, tag=2, fpic='M5FLAT3')
    hall(p, 'P1', 256, 384, 64, 128, floor=32, ceil=192, tag=1, fpic='M5FLAT4')
    hall(p, 'P2', 512, 640, 64, 128, floor=48, ceil=192, tag=1, fpic='M5FLAT5')
    hall(p, 'NB', 0, 640, 128, 192, floor=96, ceil=192, fpic='M5FLAT6')
    p.thing(0, 0, E, PLAYER)
    return p


def lower19_room():
    """LOWER19: a W1 lowerFloor line (19) into a pit sector (tag 1) between a hall at 0 and a step at 32."""
    p = Room('lower19', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'PIT', 128, 256, -64, 64, tag=1, fpic='M5FLAT4')
    hall(p, 'STEP', 256, 512, -64, 64, floor=32, fpic='M5FLAT3')
    p.special(a, b, (128, 0), 19, 1)
    p.thing(0, 0, E, PLAYER)
    return p


def raise30_room():
    """RAISE30: a W1 raiseToTexture line (30) tagged to a sector whose two-sided lines carry the 256-high lower texture
    M5TALL on both sides except one side left "-" (texture 0, TESTWALL, 128 high)."""
    p = Room('raise30', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    r = hall(p, 'RAISE', 256, 384, -64, 64, tag=1, fpic='M5FLAT4', ceil=320)
    c = hall(p, 'EAST', 384, 512, -64, 64, ceil=320)
    n = hall(p, 'NORTH', 256, 384, 64, 128, ceil=320)
    p.special(a, b, (128, 0), 30, 1)
    p.style(b, r, s0=dict(bottom='M5TALL'), s1=dict(bottom='M5TALL'))
    p.style(r, c, s0=dict(bottom='M5TALL'), s1=dict(bottom='M5TALL'))
    p.style(r, n, s0=dict(bottom='M5TALL'))                      # side 1 of this line stays "-"
    p.thing(0, 0, E, PLAYER)
    return p


def lac37_room():
    """LAC37: a W1 lowerAndChange line (37) tagged to a sector at 64 with two neighbours at 0 (flats M5FLAT5 with the
    secret special 9, and M5FLAT6 with special 7)."""
    p = Room('lac37', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64, floor=8)
    hall(p, 'LAC', 256, 384, -64, 64, floor=64, ceil=192, tag=1, fpic='M5FLAT4')
    hall(p, 'N1', 256, 384, 64, 128, fpic='M5FLAT5', special=9, ceil=192)
    hall(p, 'N2', 384, 512, -64, 64, fpic='M5FLAT6', special=7, ceil=192)
    p.special(a, b, (128, 0), 37, 1)
    p.thing(0, 0, E, PLAYER)
    return p


def raise58_room():
    """RAISE58: a W1 raiseFloor24 line (58) tagged to a sector whose ceiling is 16 above its floor, then a W1
    raiseFloor24AndChange line (59) crossed from a corridor of NUKAGE1 with the 5-damage special (7)."""
    p = Room('raise58', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'NUKE', 128, 256, -64, 64, special=7, fpic='NUKAGE1')
    c = hall(p, 'HALL3', 256, 512, -64, 64)
    hall(p, 'LOW', 0, 128, 64, 128, ceil=16, tag=1, fpic='M5FLAT4')
    hall(p, 'T59', 256, 384, 64, 128, ceil=128, tag=2, fpic='M5FLAT5')
    p.special(a, b, (128, 0), 58, 1)
    p.special(b, c, (256, 0), 59, 2)
    p.thing(0, 0, E, PLAYER)
    return p


def crusher_room(special, thing=ZOMBIE):
    """CRUSH73, CRUSH77: a WR crusher line before a crusher sector (tag 1, 128 high) with a zombieman asleep in it."""
    p = Room('crush', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'CRUSH', 256, 384, -64, 64, tag=1, fpic='M5FLAT4')
    hall(p, 'HALL3', 384, 512, -64, 64)
    p.special(a, b, (128, 0), special, 1)
    p.thing(0, 0, E, PLAYER)
    p.thing(320, 0, E, thing, ALL | AMBUSH)
    return p


def stop74_room():
    """STOP74: one crusher sector (tag 1) beside the hall; WR lines in walk order 73, 74, 77."""
    p = Room('stop74', wall='M5WALLB')
    xs = [-64, 128, 384, 640, 832]
    hs = [hall(p, f'H{k}', xs[k], xs[k + 1], -64, 64) for k in range(4)]
    for k, sp in enumerate((73, 74, 77)): p.special(hs[k], hs[k + 1], (xs[k + 1], 0), sp, 1)
    hall(p, 'CRUSH', 0, 256, 64, 192, tag=1, fpic='M5FLAT4')
    p.thing(0, 0, E, PLAYER)
    return p


def crush56_room():
    """CRUSH56: a W1 raiseFloorCrush line (56) tagged to a room 128 high with a zombieman and a Baron asleep in it."""
    p = Room('crush56', wall='M5WALLB')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'ROOM', 0, 256, 64, 256, ceil=127, tag=1, fpic='M5FLAT4')
    p.special(a, b, (128, 0), 56, 1)
    p.thing(0, 0, E, PLAYER)
    p.thing(64, 160, N, ZOMBIE, ALL | AMBUSH)
    p.thing(192, 160, N, BARON, ALL | AMBUSH)
    return p


def lights_room():
    """LIGHT13: a W1 light-on line (13, tag 1) and a W1 lights-off line (104, tag 2); three adjacent sectors on tag 2
    with lights 200, 160 and 96 in index order, beside a sector at 128."""
    p = Room('lights', wall='M5WALLF')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    c = hall(p, 'HALL3', 256, 512, -64, 64)
    hall(p, 'ON', 0, 128, 64, 128, light=96, tag=1)
    hall(p, 'T1', 256, 320, 64, 128, light=200, tag=2)
    hall(p, 'T2', 320, 384, 64, 128, light=160, tag=2)
    hall(p, 'T3', 384, 448, 64, 128, light=96, tag=2)
    p.special(a, b, (128, 0), 13, 1)
    p.special(b, c, (256, 0), 104, 2)
    p.thing(0, 0, E, PLAYER)
    return p


def gun24_room():
    """GUN24: a G1 raise-floor switch (24) on the east wall, tagged to a sector at -64 beside the hall."""
    p = Room('gun24', wall='M5WALLF')
    a = hall(p, 'HALL', -64, 512, -128, 128)
    hall(p, 'PIT', 128, 256, 128, 192, floor=-64, tag=1, fpic='M5FLAT4')
    p.switch(a, (512, 0), 24, 1, 'SW1BRCOM')
    p.thing(0, 0, E, PLAYER)
    return p


def sect45_room():
    """SECT45: a 10%-damage floor (special 5) and then a strobe-hurt floor (special 4) on the player's path."""
    p = Room('sect45', wall='M5WALLF')
    hall(p, 'START', -64, 64)
    hall(p, 'S5', 64, 320, special=5, fpic='NUKAGE1')
    hall(p, 'S4', 320, 576, special=4, fpic='M5FLAT4')
    hall(p, 'END', 576, 768)
    p.thing(0, 0, E, PLAYER)
    return p


def drcrush_room():
    """DRCRUSH: a crusher sector (tag 1) whose west line is also a DR door line (1); a WR crusher line (73) first."""
    p = Room('drcrush', wall='M5WALLF')
    a = hall(p, 'HALL', -64, 128, -64, 64)
    b = hall(p, 'HALL2', 128, 256, -64, 64)
    hall(p, 'CRUSH', 256, 384, -64, 64, tag=1, fpic='M5FLAT4')
    p.special(a, b, (128, 0), 73, 1)
    p.special(b, 2, (256, 0), 1)
    p.thing(0, 0, E, PLAYER)
    return p


# --- the episode (B3) ---
def epi_map(name, exit_special=52, sw=None):
    """A corridor along +x: a W1 exit line (52) at x=512, or an S1 exit switch of that special (11 or the secret
    exit 51) on the east wall; with `sw`, an S1 open-door switch (103) of that texture on the east wall instead,
    tagged to a door sector north of the corridor."""
    p = Room(name, wall='M5WALLA')
    if sw:
        a = hall(p, 'HALL', -64, 256)
        hall(p, 'DOOR', 64, 128, 128, 160, ceil=0, tag=1, door=True)
        p.switch(a, (256, 0), 103, 1, sw)
        p.thing(208, 0, E, PLAYER)
        return p
    a = hall(p, 'HALL', -64, 512)
    if exit_special == 52:
        z = hall(p, 'EXITZ', 512, 640, fpic='M5FLAT5')
        p.special(a, z, (512, 0), 52)
    else:
        p.switch(a, (512, 0), exit_special)
    p.thing(0, 0, E, PLAYER)
    return p


ROOMS = {
    'start': {'E2M1': start_room},
    'mon': {'E2M1': skull_hall, 'E2M2': skull_wall, 'E2M3': skull_pickup, 'E2M4': skull_floor, 'E2M5': skull_ceiling,
            'E2M6': skull_die, 'E2M7': skull_freed, 'E2M9': skull_far},
    'mon2': {'E2M1': caco_attack, 'E2M2': caco_floor, 'E2M3': cyber_room, 'E2M4': cyber_range, 'E2M5': caco_bite},
    'boss': {'E2M7': lambda: boss_room(CYBER), 'E2M8': lambda: boss_room(CYBER)},
    'boss2': {'E2M8': lambda: boss_room(BARON)},
    'boss3': {'E2M8': lambda: boss_room(CYBER, floor_special=16)},
    'itm': {'E2M1': lambda: corridor('plas', [(32, 0, E, PLASMA), (512, 0, E, ZOMBIE, ALL | AMBUSH)]),
            'E2M2': lambda: corridor('plasout', [(32, 0, E, PLASMA), (64, 0, E, SHOTGUN)]),
            'E2M3': lambda: corridor('plaskey', [(32, 0, E, PLASMA)]),
            'E2M4': lambda: corridor('cells', [(32, 0, E, CELL), (64, 0, E, CELLPACK), (96, 0, E, BACKPACK), (128, 0, E, PLASMA),
                                               (160, 0, E, CELLPACK)]),
            'E2M5': keys_room,
            'E2M6': lambda: corridor('keyboth', [(32, 0, E, BLUECARD), (64, 0, E, BLUESKULL), (96, 0, E, YELLOWSKULL)]),
            'E2M7': invul_room},
    'itm2': {'E2M1': berserk_room, 'E2M2': hang_room, 'E2M3': hang_door, 'E2M4': deco_room},
    'spc': {'E2M1': minus1_room, 'E2M2': close3_room, 'E2M3': close75_room, 'E2M4': switch_room, 'E2M5': plat10_room,
            'E2M6': plat14_room, 'E2M7': perp_room},
    'spc2': {'E2M1': lower19_room, 'E2M2': raise30_room, 'E2M3': lac37_room, 'E2M4': raise58_room,
             'E2M5': lambda: crusher_room(73), 'E2M6': lambda: crusher_room(77), 'E2M7': stop74_room, 'E2M9': crush56_room},
    'spc3': {'E2M1': lights_room, 'E2M2': gun24_room, 'E2M3': sect45_room, 'E2M4': drcrush_room},
    'epi': {'E2M1': lambda: epi_map('e2m1'), 'E2M2': lambda: epi_map('e2m2'), 'E2M3': lambda: epi_map('e2m3', sw='SW1BLUE'),
            'E2M4': lambda: epi_map('e2m4'), 'E2M5': lambda: epi_map('e2m5', 51), 'E2M6': lambda: epi_map('e2m6'), 'E2M7': lambda: epi_map('e2m7'),
            'E2M9': lambda: epi_map('e2m9')},
}


def item(group, m, lines, what, skill=3, mode='registered', **kw):
    return dict(group=group, map=m, skill=skill, mode=mode, lines=lines, what=what, **kw)


WALK = ['cmd 70 25 0 0 0']
INTER = ['idle 5', 'cmd 1 0 0 0 USE', 'idle 1', 'cmd 1 0 0 0 USE', 'idle 40', 'cmd 1 0 0 0 USE', 'idle 5']
ITEMS = {
    'E2START': item('start', 1, ['idle 35'], 'a game started on episode 2 by the demo header: E2M1, the sky texture and the music, registered', skill=2),
    'E2STARTR': item('start', 1, ['idle 35'], 'the same in retail: G_DoLoadLevel\'s pack_tnt/pack_plut test (g_game.c:458-464) against the sky',
                     skill=2, mode='retail'),
    # monsters
    'SKULLPL': item('mon', 1, ['idle 200'], 'a Lost Soul charges and slams the player: the damage draw, the thrust, the nested A_Look and A_Chase'),
    'SKULLSHT': item('mon', 9, ['cmd 300 0 0 0 ATTACK'], 'a charging Lost Soul shot by the pistol: momentum zeroed, thrust, no pain, MF_SKULLFLY kept'),
    'SKULLWAL': item('mon', 2, ['idle 200'], 'the charge stopped by an ML_BLOCKMONSTERS line: momz carried one tic, then the slam path'),
    'SKULLPK': item('mon', 3, ['idle 300'], 'the charge meets a stimpack: a slam (draw, no damage) and a stop'),
    'SKULLFLR': item('mon', 4, ['idle 200'], 'the charge meets a raised floor: momz negated (a bounce) and the charge goes on'),
    'SKULLCEI': item('mon', 5, ['idle 200'], 'the charge meets the ceiling: momz zeroed, then negated (no bounce)'),
    'SKULLDIE': item('mon', 6, ['cmd 2 25 0 0 0', 'idle 25', 'cmd 150 0 0 0 ATTACK', 'idle 60'],
                     'a Lost Soul shot dead: no kill counted, MF_NOGRAVITY kept, removed at S_NULL'),
    'SKULLFRE': item('mon', 7, ['cmd 2 25 0 0 0', 'idle 78', 'cmd 1 0 0 64 0', 'cmd 30 25 0 0 0', 'cmd 2 0 0 64 0', 'idle 187',
                              'cmd 200 0 0 0 ATTACK', 'idle 60', 'cmd 29 25 0 0 0', 'cmd 1 0 0 64 0', 'idle 10', 'cmd 1 0 0 0 CHANGE|W1', 'idle 40', 'cmd 1 0 0 0 ATTACK', 'idle 20', 'cmd 1 0 0 0 ATTACK', 'idle 20', 'cmd 1 0 0 0 ATTACK', 'idle 60'],
                     'a barrel slammed by a Lost Soul keeps it as `target` after the skull is removed and freed; the barrel\'s explosion passes it as the damage source'),
    'CACOATK': item('mon2', 1, ['idle 200'], 'a Cacodemon on Nightmare: MT_HEADSHOT at speed 20', skill=4),
    'CACOBITE': item('mon2', 5, ['idle 150'], 'a Cacodemon beside the player: A_HeadAttack bites, (P_Random()%6+1)*10, with no sound'),
    'CACOFLR': item('mon2', 2, ['idle 300'], 'a Cacodemon resting on its floor never floats toward the player on a balcony above'),
    'CYBATK': item('mon2', 3, ['idle 200'], 'a Cyberdemon close to the player: rockets, A_Hoof, its own blast does not hurt it'),
    'CYBRANGE': item('mon2', 4, ['cmd 2 25 0 0 0', 'idle 700'], 'a Cyberdemon 1,536 units away: P_CheckMissileRange halved and capped at 160'),
    'BOSSE2M8': item('boss', 8, ['cmd 30 25 0 0 0', 'idle 1950'],
                     'the Cyberdemon telefragged on E2M8: A_BossDeath, G_ExitLevel, the victory with no intermission, the E2TEXT finale and VICTORY2'),
    'BOSSE2M7': item('boss', 7, ['cmd 30 25 0 0 0', 'idle 250'], 'the Cyberdemon telefragged on E2M7: A_BossDeath does nothing'),
    'BARONM8': item('boss2', 8, ['cmd 30 25 0 0 0', 'idle 250'], 'a Baron telefragged on E2M8: A_BossDeath does nothing on episode 2'),
    'BOSSDEAD': item('boss3', 8, ['idle 96', 'cmd 30 25 0 0 0', 'idle 250'],
                     'the Cyberdemon telefragged on E2M8 by a player who dies on a 20-damage floor before its DIE10: no exit'),
    # weapons and items
    'PLASFIRE': item('itm', 1, ['cmd 3 25 0 0 0', 'idle 30', 'cmd 40 0 0 0 ATTACK', 'idle 40'],
                     'the plasma rifle picked up and fired: the 3-tic refire, the flash draw, cells, MT_PLASMA on a zombieman'),
    'PLASOUT': item('itm', 2, ['cmd 6 25 0 0 0', 'idle 40', 'cmd 330 0 0 0 ATTACK', 'idle 40'],
                    'the shotgun fired dry with the plasma rifle owned: P_CheckAmmo chooses the plasma rifle first'),
    'PLASKEY': item('itm', 3, ['cmd 3 25 0 0 0', 'idle 30', 'cmd 1 0 0 0 CHANGE|W1', 'idle 30', 'cmd 1 0 0 0 CHANGE|W6', 'idle 10',
                               'cmd 1 0 0 0 CHANGE|W5', 'idle 30'], 'weapon keys: 2 selects the pistol, 7 (no BFG) is ignored, 6 selects the plasma rifle'),
    'CELLS2': item('itm', 4, ['cmd 24 25 0 0 0', 'idle 20'], 'a cell, a cell pack, a backpack, the plasma rifle and a cell pack on skill 2', skill=2),
    'CELLS4': item('itm', 4, ['cmd 24 25 0 0 0', 'idle 20'], 'the same on Nightmare: every cell amount doubled before the cap', skill=4),
    'CELLS0': item('itm', 4, ['cmd 24 25 0 0 0', 'idle 20'], 'the same on skill 0: doubled', skill=0),
    'KEYSKULL': item('itm', 5, ['cmd 40 25 0 0 0', 'cmd 1 0 0 0 USE', 'idle 70', 'cmd 45 25 0 0 0', 'cmd 1 0 0 0 USE', 'idle 40'],
                     'the blue skull opens a blue DR door (26); the yellow D1 door (34) refuses the player: PD_YELLOWK and the oof'),
    'KEYBOTH': item('itm', 6, ['cmd 14 25 0 0 0', 'idle 20'], 'the blue card and the blue skull held, and the yellow skull: the key boxes show the skulls'),
    'INVUL': item('itm', 7, ['cmd 2 25 0 0 0', 'cmd 30 25 0 0 0', 'idle 1100'],
                  'invulnerability: fireballs and a 20-damage floor take no health; the timer and the colour map blink'),
    'BERSERK': item('itm2', 1, ['cmd 12 25 0 0 0', 'idle 40', 'cmd 20 25 0 0 0', 'idle 40', 'cmd 24 25 0 0 0', 'cmd 20 0 0 0 ATTACK', 'idle 20'],
                    'berserk: health to 100, the fist chosen, a punch x10 kills a zombieman, the strength counter'),
    'HANGING': item('itm2', 2, ['cmd 60 25 0 0 0'], 'a solid hanging body at the ceiling blocks the player walking under it'),
    'HANGDOOR': item('itm2', 3, ['cmd 22 25 0 0 0', 'idle 60', 'cmd 6 25 0 0 0', 'cmd 1 0 0 0 USE', 'idle 120'],
                     'a hanging body in a door sector: the door closes through it and pushes it down; reopened, it stays down'),
    'DEADSOUL': item('itm2', 4, ['idle 20', 'cmd 40 25 0 0 0'], 'a dead Lost Soul (23) removes itself within 6 tics; the dead demon and Cacodemon stay, passable'),
    # specials
    'MINUS1': item('spc', 1, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 10', 'cmd 6 25 0 0 0', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 10', 'cmd 10 25 0 0 0',
                              'idle 10', 'cmd 1 0 0 0 USE', 'idle 60'],
                   'a -1 line before a switch: the use is swallowed without the oof, the crossing does nothing, the switch is reached only past it'),
    'CLOSE3': item('spc', 2, ['cmd 20 25 0 0 0', 'idle 200'], 'a W1 close door (3) on a zombieman: it never goes back up'),
    'CLOSE75': item('spc', 3, ['cmd 28 25 0 0 0', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 120', 'cmd 8 -25 0 0 0', 'idle 60'],
                    'a WR close door (75) reversed by a DR use stays open as a thinker; the WR open line (86) does nothing'),
    'SW29': item('spc', 4, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 4', 'cmd 11 0 -40 0 0', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 80'],
                 'an SR open switch (61) starts its button; an S1 raise switch (29) on the busy door keeps its special and texture'),
    'PLAT10': item('spc', 5, ['idle 200', 'cmd 40 25 0 0 0', 'idle 60'], 'an imp crossing a W1 plat line (10) lowers the lift and uses the line up'),
    'PLAT14': item('spc', 6, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 120'], 'an S1 raise-and-change switch (14): 32 up at half speed, the flat of the switch\'s sector, the special kept'),
    'PERP87': item('spc', 7, ['cmd 100 25 0 0 0', 'idle 200'], 'perpetual plats (87): the P_Random()&1 status per plat; the stop (89) freezes a lift too; only 87 restarts it'),
    'LOWER19': item('spc2', 1, ['cmd 20 25 0 0 0', 'idle 60'], 'a W1 lowerFloor (19) beside a higher neighbour raises the floor in one tic'),
    'RAISE30': item('spc2', 2, ['cmd 20 25 0 0 0', 'idle 200'], 'a W1 raiseToTexture (30): the shortest lower texture, "-" counted as texture 0'),
    'LAC37': item('spc2', 3, ['cmd 20 25 0 0 0', 'idle 120'], 'a W1 lowerAndChange (37): the first matching neighbour\'s flat and special'),
    'RAISE58': item('spc2', 4, ['cmd 40 25 0 0 0', 'idle 60'], 'W1 raiseFloor24 (58) through its ceiling, and 59: the front sector\'s flat and special copied at once'),
    'CRUSH73': item('spc2', 5, ['cmd 20 25 0 0 0', 'idle 400'], 'a slow crusher (73) on a zombieman: 1/8 speed from the first crushed step, damage every 4 tics'),
    'CRUSH77': item('spc2', 6, ['cmd 20 25 0 0 0', 'idle 200'], 'a fast crusher (77): it never slows'),
    'STOP74': item('spc2', 7, ['cmd 24 25 0 0 0', 'idle 40', 'cmd 40 25 0 0 0', 'idle 60', 'cmd 40 25 0 0 0', 'idle 100'],
                   'a crusher stopped by 74 (thinker kept) and restarted by a fast-crusher line (77) with its old direction and speed'),
    'CRUSH56': item('spc2', 9, ['cmd 20 25 0 0 0', 'idle 300'],
                    'a crushing floor (56): the zombieman crushed, the Baron hit twice on the last step and left in the gap, one step short'),
    'LIGHT13': item('spc3', 1, ['cmd 40 25 0 0 0', 'idle 10'], 'lights on (13, 255) and off (104, the darkest neighbour in sector order)'),
    'GUN24': item('spc3', 2, ['idle 20', 'cmd 1 0 0 0 ATTACK', 'idle 100'], 'a G1 raise-floor switch (24) shot by the pistol: the floor rises and the line is cleared'),
    'SECT45': item('spc3', 3, ['cmd 14 25 0 0 0', 'idle 100', 'cmd 30 25 0 0 0', 'idle 100'], 'sector 5 (10 every 32 tics) and sector 4 (strobe, 20 every 32 tics)'),
    'DRCRUSH': item('spc3', 4, ['cmd 28 25 0 0 0', 'idle 10', 'cmd 1 0 0 0 USE', 'idle 120'],
                    'a DR use on a moving crusher\'s sector: the door code writes -1 through the crusher (the type pun of p_doors.c:416-436)'),
    # the episode
    'CHAIN2': item('epi', 1, WALK + INTER + ['idle 30'], 'E2M1 exit, the episode-2 intermission (no animation draws), E2M2'),
    'SECRET2': item('epi', 5, WALK + ['cmd 1 0 0 0 USE'] + INTER + WALK + INTER + WALK + INTER + ['idle 30'] + WALK + INTER + ['idle 30'],
                    'E2M5 secret exit to E2M9, its exit back to E2M6 (the splats, the pointer), E2M6 to E2M7 (par 360)'),
    'SWBLUE': item('epi', 3, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 60'], 'an S1 switch textured SW1BLUE in registered: the texture flips with a click; no button timer starts (an S1 switch has none)'),
    'SWBLUER': item('epi', 3, ['idle 2', 'cmd 1 0 0 0 USE', 'idle 60'], 'the same in retail: SW1BLUE is not in the retail switch list', mode='retail'),
}


# ---------------------------------------------------------------- pictures, music, textures ---------------
LNODES_E2 = [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)]  # wi_stuff.c:192-203


def wimap1():
    rows = [[(0 if (x % 40 == 0 or y % 20 == 0) else 20) for x in range(W.SCREEN_W)] for y in range(W.SCREEN_H)]
    for k, (nx, ny) in enumerate(LNODES_E2):
        for y in range(ny - 3, ny + 4):
            for x in range(nx - 3, nx + 4): rows[y][x] = 100 + 4 * k
    return rows


def sky2_patch():
    return X.patch(256, 128, lambda x, y: 9 * 16 + 4 + (x * 8 // 256) + (2 if (y // 16) & 1 else 0))


def texture1():
    """m5a_gfx.texture1 with SKY2 drawn from E2SKY2 (appended to PNAMES, so every other patch keeps its index)."""
    names = X.PNAMES + ['E2SKY2']
    defs = [(t, w, h, [(0, 0, 'E2SKY2')] if t == 'SKY2' else ps) for t, w, h, ps in X.textures()]
    body, offs, base = b'', [], 4 + 4 * len(defs)
    for t, w, h, ps in defs:
        offs.append(base + len(body))
        body += X.name8(t) + struct.pack('<ihhih', 0, w, h, 0, len(ps))
        body += b''.join(struct.pack('<hhhhh', x, y, names.index(q), 1, 0) for x, y, q in ps)
    pn = struct.pack('<i', len(names)) + b''.join(X.name8(n) for n in names)
    return pn, struct.pack('<i', len(defs)) + struct.pack('<%di' % len(defs), *offs) + body


def gfx_lumps():
    out = [('WIMAP1', W.patch(wimap1()))]
    out += [(f'WILV1{i}', W.patch(W.boxed(f'E2M{i + 1}', 2, 176, 0, pad=2))) for i in range(9)]
    out += [(f'WIA1{j:02d}00', W.patch(W.boxed(f'{j}', 1, 4, 40 + 8 * j, pad=1))) for j in range(7)]
    out += [(f'WIA107{i:02d}', W.patch(W.boxed(f'7{i}', 1, 4, 96 + 8 * i, pad=1))) for i in range(3)]
    out += [('SFLR6_1', bytes(((x // 16 + y // 16) % 2) * 5 + 130 + (x * y) % 3 for y in range(64) for x in range(64)))]
    out += [('VICTORY2', W.patch(W.screen('VICTORY2', 'EPISODE 2', 160, 4)))]
    out += [(f'D_E2M{m}', f'E2 placeholder D_E2M{m}: not music; I_RegisterSong ignores it.\n'.encode()) for m in range(1, 10)]
    pn, t1 = texture1()
    return out + [('PNAMES', pn), ('TEXTURE1', t1), ('E2SKY2', sky2_patch())]


# ---------------------------------------------------------------- maps and demos -------------------------
def map_lumps(room_):
    lumps, _ = W.map_lumps(room_)
    out = []
    for n, b in lumps:
        if n == 'LINEDEFS':
            b = bytearray(b)
            for k in range(len(b) // 14):
                if struct.unpack_from('<h', b, 14 * k + 6)[0] == MINUS1: struct.pack_into('<h', b, 14 * k + 6, -1)
            b = bytes(b)
        out.append((n, b))
    return out


def iwad(group):
    out = W.R.framing()
    for slot, build in sorted(ROOMS[group].items()):
        out += [(slot, b'')] + map_lumps(build())
    return W.wad(b'IWAD', out)


def script_text(name):
    it = ITEMS[name]
    return (f'# Episode 2 item {name}: {it["what"]}.\n# Generated by tools/reference/e2_wad.py; header bytes: skill {it["skill"]}, '
            f'respawnparm {it.get("respawn", 0)}, fastparm {it.get("fast", 0)}; game mode {it["mode"]}.\n'
            + '\n'.join([f'map E{it.get("episode", 2)}M{it["map"]}'] + it['lines']) + '\n')


def lump(name):
    """(the demo lump, its tic count)."""
    it = ITEMS[name]
    data, tics = S.lump(script_text(name))
    data = bytearray(data)
    data[1], data[5], data[6] = it['skill'], it.get('respawn', 0), it.get('fast', 0)
    return bytes(data), tics


def wads(name):
    """The WAD files of an item in load order (repository paths, or names of generated files), without the demo."""
    return [f'{ITEMS[name]["group"]}.wad'] + WADSET + [GFX]


def files():
    """{file name: bytes} of every generated file (WADs and demo lumps)."""
    out = {f'{g}.wad': iwad(g) for g in ROOMS}
    out[GFX] = W.wad(b'PWAD', gfx_lumps())
    for name in ITEMS:
        assert len(name) <= 8, name                       # a lump name (W_AddFile, w_wad.c)
        out[f'{name}.lmp'] = lump(name)[0]
    return out


def inputs_text(fs):
    return f'#schema,{INPUTS_SCHEMA}\n#columns,file,bytes,sha256\n' + ''.join(
        f'{n},{len(b)},{hashlib.sha256(b).hexdigest()}\n' for n, b in sorted(fs.items()))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--list', action='store_true')
    ap.add_argument('--out', type=Path, help='write every generated file under DIR')
    a = ap.parse_args()
    fs = files()
    if a.list:
        for n, b in sorted(fs.items()): print(f'{n} {len(b)} bytes sha256 {hashlib.sha256(b).hexdigest()}')
        for name, it in ITEMS.items(): print(f'{name}: {lump(name)[1]} tics, {it["mode"]}: {it["what"]}')
        return 0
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
        print(f'{len(fs)} generated files match their digests ({len(ITEMS)} items, {len(ROOMS)} IWADs)')
        return 0
    INPUTS.write_text(text)
    print(f'wrote {INPUTS.relative_to(ROOT)} ({len(fs)} files)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
