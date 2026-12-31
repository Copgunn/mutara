#!/usr/bin/env python3
"""The easy-skill rules of P_GiveAmmo and P_DamageMobj as altered genuine engines, and what a dump of a wire 28 room
shows. A library: tools/reference/episode1_item_goldens.py (`baby`) plays the items of tools/reference/wire28_wad.py in the
genuine linuxdoom-1.10 engine and holds their goldens.

VARIANTS: p_inter.c with one rule removed or moved, each an exact-once text replacement made in memory (no file
changes): `nodouble` (sk_baby no longer doubles P_GiveAmmo, p_inter.c:95-101), `nohalf` (no halving, 799-800),
`half_after_thrust` (the halving after the thrust, 806-832: the cap and armour still read the halved value) and
`half_after_cap` (the cap of 837-842 reads the unhalved value and the halving follows it; the thrust still reads the
halved one)."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import wire28_wad as WAD            # noqa: E402
from m3h9_geometry import enum_index  # noqa: E402

MT = {enum_index('mobjtype_t', n): n[3:] for n in ('MT_PLAYER', 'MT_POSSESSED', 'MT_SHOTGUY', 'MT_TROOP',
                                                    'MT_SERGEANT', 'MT_BARREL')}
S_BEXP4 = enum_index('statenum_t', 'S_BEXP4')                 # A_Explode (info.c)
BABY_HALF = '    if (player && gameskill == sk_baby)\n\tdamage >>= 1; \t// take half damage in trainer mode\n'
THRUST_END = '    }\n    \n    // player specific\n'
CAP_END = '\t    damage = target->health - 1;\n\t}\n'
VARIANTS = {   # name: (exact-once replacements of p_inter.c, items)
    'nodouble': ([('    if (gameskill == sk_baby\n\t|| gameskill == sk_nightmare)',
                   '    if (gameskill == sk_nightmare\n\t|| gameskill == sk_nightmare)')], ['AMMO0', 'DROP0']),
    'nohalf': ([(BABY_HALF, '\n\n')], ['HURT0', 'SPLASH0', 'BITE0']),
    'half_after_thrust': ([(BABY_HALF, '\n\n'), (THRUST_END, '    }\n    if (player && gameskill == sk_baby)\n'
                                                            '\tdamage >>= 1;\n    // player specific\n')], ['HURT0', 'BITE0']),
    'half_after_cap': ([(BABY_HALF, '    w28_full = damage;\n' + BABY_HALF[:-1]),
                        ('\t// end of game hell hack\n', '\tif (gameskill == sk_baby) damage = w28_full;\n'),
                        (CAP_END, CAP_END + '\tif (gameskill == sk_baby)\n\t    damage >>= 1;\n'),
                        ('    int\t\ttemp;\n', '    int\t\ttemp;\n    int\t\tw28_full;\n')], ['BITE0']),
}
OVERRIDES = [
    dict(what='m6a_state.S (the DSIM42 projection module) replaced by a namespace whose Projector is '
              'level_snapshot_wire28.Projector and VERSION 44, around the m6a_state.levels calls of SKILL0 and SKILL1',
         why='m6a_state projects with DSIM42; wire 28\'s schema is DSIM44 (DSIM43 field for field, three values naming '
             'the wire), and its projector admits skills 0 and 1'),
    dict(what='wire27_goldens.BUILDS given one entry per variant and wire27_goldens.sources wrapped to apply the '
              'variant\'s replacements to p_inter.c, around each variant build',
         why='a variant is the strict build of the genuine text with one rule of p_inter.c removed or moved (VARIANTS)'),
]
for o in OVERRIDES: o['scope'] = 'in-process only: no file is edited, and the original is restored'


# ------------------------------------------------------------------ observed facts (module text) -------------
def mobjs(d, kind=None):
    return [m for k, m in d.thinkers if k == 'M' and (kind is None or MT.get(m['type']) == kind)]


def inside(x, y):
    """The point inside wire28_wad.RING (exact, in 16.16 units): the parity of the crossings of a ray to +x."""
    ring, c = WAD.RING, False
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        ax, ay, bx, by = ax << 16, ay << 16, bx << 16, by << 16
        if (ay > y) != (by > y) and x < ax + (bx - ax) * (y - ay) / (by - ay): c = not c
    return c


def room_facts(dumps):
    """ESCAPE and SMALL: per embedded imp (by spawn point) the tics it stood at its spawn point and whether it ever
    moved while inside the room, and the first tic whose move takes a body out of the room, with the barrels that
    exploded in that tic (entered S_BEXP4) and the body before and after."""
    out, stood, moved = dict(escape=None), {}, set()
    for j, d in enumerate(dumps):
        for m in mobjs(d, 'TROOP'):
            key = f"{m['sp_x']},{m['sp_y']}"
            if (m['x'] >> 16, m['y'] >> 16, m['x'] & 0xffff, m['y'] & 0xffff) == (m['sp_x'], m['sp_y'], 0, 0):
                stood[key] = stood.get(key, 0) + 1
            elif inside(m['x'], m['y']): moved.add(key)
            elif out['escape'] is None:
                p = next(x for x in mobjs(dumps[j - 1], 'TROOP') if (x['sp_x'], x['sp_y']) == (m['sp_x'], m['sp_y']))
                out['escape'] = dict(tic=j - 1, spawn=key, before=[p['x'] / 65536, p['y'] / 65536, p['health']],
                                     after=[m['x'] / 65536, m['y'] / 65536, m['health']],
                                     momentum_after=[m['momx'] / 65536, m['momy'] / 65536],
                                     blasts=[b['idx'] for b in mobjs(d, 'BARREL') if b['state'] == S_BEXP4 and b['tics'] == 10])
    out['stood'] = dict(sorted(stood.items()))
    out['moved_inside'] = sorted(moved)
    return out
