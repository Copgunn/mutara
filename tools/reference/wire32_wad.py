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

Everything is built with tools/reference/e2_wad.py's room builder, script format and WAD set (imported read-only; e2_wad.py
is not edited and its own files and digests are unchanged). Nothing comes from any IWAD. The files are generated, not
committed: `files()` returns them, wire32_goldens.py writes them beside e2_wad.py's into its work directory, and
tests/reference/wire32_inputs.txt (DOOM-WIRE32-INPUTS-v1) holds the SHA-256 of each, which --check compares byte for
byte with a fresh generation.

  w32.wad      an IWAD with the rooms of ROOMS['w32'] in Episode 2 map slots.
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


ROOMS = {
    'w32': {'E2M1': float_step, 'E2M2': float_ledge, 'E2M3': float_up, 'E2M4': float_push, 'E2M5': float_teleport,
            'E2M6': bite_high},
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
