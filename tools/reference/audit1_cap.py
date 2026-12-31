#!/usr/bin/env python3
"""The rooms and scripts of the sector-11 cap of P_DamageMobj (p_inter.c:836-842).

In linuxdoom-1.10 every blow on the player goes through P_DamageMobj, and on a sector of special 11 a blow of at least
the player's health leaves health 1 ("end of game hell hack"); the sector's own 20 points every 32 tics go through the
same function and the level exits once health is 10 or less (p_spec.c:1054-1063). Each item below is one synthetic
room whose every sector has special 11, with one damage path that delivers a lethal blow there. Nothing comes from any
IWAD: the rooms are drawn with the M6a room builder (m6a_wad, read-only) and the scripts with the m4b_scripts format.

  FLOOR     the floor alone: 100, 80, 60, 40, 20, then the fifth 20-point blow is capped (session tic 128)
  ZOMBIE    former humans (hitscan, p_enemy.c A_PosAttack) on ledges they cannot leave
  SHOTGUY   shotgun guys (three pellets, each its own P_DamageMobj, A_SPosAttack) on ledges
  IMPBALL   imps on ledges: fireball contact only (out of melee range, P_CheckMeleeRange reads no z)
  IMPCLAW   an imp in a closet with the player: always in melee range, claw only (A_TroopAttack)
  BARONFB   barons on ledges: fireball contact only (A_BruisAttack)
  BARONCL   a baron in a closet with the player: claw only
  BARREL    the player shoots a barrel beside it: the splash (P_RadiusAttack, p_map.c:1179-1194)
  ROCKET    the player picks up a rocket launcher and fires at the wall in front of it: its own splash
  SPECTRE   wire28.wad's BITE room with a spectre for the demon (A_SargAttack)
  BITE2     the wire 28 item itself (tests/reference/wire28_wads/wire28.wad E1M5, its committed demo): the demon bite

The altered engine `nocap` (CAP_OLD to CAP_NEW: the cap's condition made false) kills the player on the lethal blow of
every item. tools/reference/episode1_item_goldens.py (`cap`) plays the items in the genuine engine and holds their goldens.

This tool writes the ten items' two WADs, scripts and demos under tests/reference/audit1_cap, or with --check compares
them with the committed files.

    audit1_cap.py [--check]"""
import argparse, math, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import m4b_scripts as S            # noqa: E402  the script format (read-only)
import m6a_wad as W                # noqa: E402  the room builder (read-only)
import wire28_wad as W28           # noqa: E402  the BITE room and the WAD set (read-only)
from m3h9_geometry import enum_index  # noqa: E402

OUT = 'tests/reference/audit1_cap'
WADS = [f'{OUT}/cap1.wad', f'{OUT}/cap2.wad']
E, N, WE, SO = 0, 90, 180, 270
PLAYER, ZOMBIE, SHOTGUY, IMP, BARON, SPECTRE, BARREL, LAUNCHER = 1, 3004, 9, 3001, 3003, 58, 2035, 2003
CAP_OLD = '\tif (target->subsector->sector->special == 11\n\t    && damage >= target->health)\n'
CAP_NEW = '\tif (target->subsector->sector->special == 11\n\t    && 0)\n'
NAMES = {enum_index('mobjtype_t', n): n[3:] for n in ('MT_PLAYER', 'MT_POSSESSED', 'MT_SHOTGUY', 'MT_TROOP',
                                                      'MT_SERGEANT', 'MT_SHADOWS', 'MT_BRUISER', 'MT_BARREL',
                                                      'MT_TROOPSHOT', 'MT_BRUISERSHOT')}


def room(name, box, things, ledges=(), safe=None):
    """One sector of special 11 (ceiling 256), ledges (x, y): 64-square sectors of special 11 with floor 64 at
    (x, y), each holding its monster (a drop of 64 > 24 keeps it there, p_map.c P_TryMove), and an optional `safe`
    rectangle of special 0 where the player starts and is worn down before it steps onto special 11."""
    p = W.Room(name, wall='M5WALLA')
    p.sector('ROOM', [box], ceil=256, light=192, special=11, fpic='M5FLAT1', cpic='M5FLAT2')
    if safe: p.sector('SAFE', [safe], ceil=256, light=192, fpic='M5FLAT3', cpic='M5FLAT2', layer=1)
    for x, y, kind in ledges:
        p.sector(f'LEDGE{x}_{y}', [(x - 32, y - 32, x + 32, y + 32)], floor=64, ceil=256, light=192, special=11,
                 fpic='M5FLAT3', cpic='M5FLAT2', layer=1)
        p.thing(x, y, round(math.degrees(math.atan2(-y, -x))) % 360, kind)   # facing the centre
    for t in things: p.thing(*t)
    return p


ARENA = (-384, -384, 384, 384)
LONE = [(0, 0, E, PLAYER)]
TEN = ['idle 160']
# name: (wad index, map, room, script lines, what, the lethal blow's attacker, ball (a fireball in flight and the
# attacker at least 64 away on both axes after the blow, beyond P_CheckMeleeRange's 60) or claw (no fireball ever) or None). The ledge layouts were found by trying layouts
# against the genuine engine until its run had a lethal blow from the item's path (the search is not committed).
ITEMS = {
    'FLOOR': (0, 1, lambda: room('floor', (-128, -128, 128, 128), LONE), TEN, 'the floor of special 11 alone',
              'none', None),
    'ZOMBIE': (0, 2, lambda: room('zombie', ARENA, LONE, [(x, y, ZOMBIE) for x, y in (
        (-96, 80), (-128, -32), (-48, -128), (80, -96), (112, 16), (32, 112))]), TEN,
        'former humans on ledges: hitscan', 'POSSESSED', None),
    'SHOTGUY': (0, 3, lambda: room('shotguy', ARENA, LONE, [(x, y, SHOTGUY) for x, y in (
        (144, 48), (-64, 144), (-160, -64), (48, -160))]), TEN, 'shotgun guys on ledges: pellets', 'SHOTGUY', None),
    'IMPBALL': (0, 4, lambda: room('impball', ARENA, LONE, [(128, 0, IMP), (-128, 0, IMP)]), TEN,
                'imps on ledges: fireball contact', 'TROOP', 'ball'),
    'IMPCLAW': (0, 5, lambda: room('impclaw', (-48, -32, 64, 32), [(-13, 0, E, PLAYER), (42, 4, N, IMP)]), TEN,
                'an imp in a closet with the player: claw', 'TROOP', 'claw'),
    'BARONFB': (0, 6, lambda: room('baronball', ARENA, LONE, [(128, 0, BARON), (-64, 96, BARON), (-64, -112, BARON)]),
                TEN, 'barons on ledges: fireball contact', 'BRUISER', 'ball'),
    'BARONCL': (0, 7, lambda: room('baronclaw', (-48, -32, 64, 32), [(-8, 0, E, PLAYER), (40, 0, WE, BARON)]), TEN,
                'a baron in a closet with the player: claw', 'BRUISER', 'claw'),
    'BARREL': (0, 8, lambda: room('barrel', (-128, -128, 256, 128), [(0, 0, E, PLAYER), (36, 0, E, BARREL)]),
               ['idle 8'] + ['cmd 1 0 0 0 ATTACK', 'idle 20'] * 4, 'the player shoots a barrel beside it: splash',
               'PLAYER', None),
    'ROCKET': (0, 9, lambda: room('rocket', (-128, -128, 64, 128), [(0, 0, E, PLAYER), (32, 0, E, LAUNCHER)]),
               ['cmd 2 25 0 0 0', 'idle 50', 'cmd 1 0 0 0 ATTACK', 'idle 60'],
               'the player fires its own rocket at the wall in front of it: splash', 'PLAYER', None),
    'SPECTRE': (1, 1, lambda: room('spectre', (-256, -128, 256, 128), [(0, 0, E, PLAYER), (224, 0, WE, SPECTRE)]),
                ['idle 300'], 'a spectre bite (wire28.wad BITE with a spectre)', 'SHADOWS', None),
}
BITE2 = dict(wads=[ROOT / w for w in W28.WADSET], map=5, lmp_path=ROOT / f'{W28.SCRIPT_DIR}/BITE2.lmp',
             what='the wire 28 item BITE2: a demon bite', attacker='SERGEANT')


def script_text(name):
    _w, m, _r, lines, what = ITEMS[name][:5]
    return f'# audit 1 cap item {name}: {what}.\n# Generated by tools/reference/audit1_cap.py.\n' + \
        '\n'.join([f'map E1M{m}'] + lines) + '\n'


def files():
    out = {}
    for k, path in enumerate(WADS):
        out[path] = W.iwad([(f'E1M{m}', build()) for w, m, build, *_x in ITEMS.values() if w == k])
    for name in ITEMS:
        out[f'{OUT}/{name}.txt'] = script_text(name).encode()
        out[f'{OUT}/{name}.lmp'] = S.lump(script_text(name))[0]
    return out


def item(name):
    if name == 'BITE2': return dict(BITE2, name=name, skill=2)
    w, m = ITEMS[name][:2]
    return dict(name=name, map=m, skill=2, wads=[ROOT / WADS[w]] + [ROOT / x for x in W28.WADSET[1:]],
                lmp_path=ROOT / f'{OUT}/{name}.lmp')


def blows(dumps):
    """Every tic the player's health falls: [tic, before, after, attacker type or none]."""
    out = []
    for j in range(1, len(dumps)):
        a, b = dumps[j - 1].players[0], dumps[j].players[0]
        if b['health'] < a['health']:
            att = {m['idx']: m for k, m in dumps[j].thinkers if k == 'M'}.get(b['attacker'])
            out.append([j - 1, a['health'], b['health'], 'none' if att is None else NAMES.get(att['type'], att['type'])])
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true')
    a = ap.parse_args()
    made = files()
    if a.check:
        bad = [p for p, b in made.items() if not (ROOT / p).is_file() or (ROOT / p).read_bytes() != b]
        print(f'differs: {bad}' if bad else f'{len(made)} files under {OUT} match')
        return int(bool(bad))
    for p, b in made.items(): (ROOT / p).parent.mkdir(parents=True, exist_ok=True); (ROOT / p).write_bytes(b)
    print(f'wrote {len(made)} files under {OUT}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
