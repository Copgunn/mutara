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
message, p_inter.c:444-466), and a card of a colour whose skull is held.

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


ROOMS = {GROUP: {'E2M1': plas_dry, 'E2M2': plas_pack}, 'w31k': {'E2M1': key_lock, 'E2M2': key_red}}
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
