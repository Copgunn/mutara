#!/usr/bin/env python3
"""Synthetic rooms and demos of the shadow-bite items: a Demon and a Spectre biting a player whose body carries MF_SHADOW.
Read by tools/reference/shadow_bite_goldens.py.

The partial-invisibility sphere (2024, MT_INV) sets pw_invisibility to INVISTICS and MF_SHADOW on the player's body
(P_GivePower, p_inter.c:300-305), and P_PlayerThink clears the flag only when the counter runs out (p_user.c:345-347).
A Demon's or Spectre's melee states run A_FaceTarget (S_SARG_ATK1, S_SARG_ATK2) and A_SargAttack (S_SARG_ATK3,
info.c), and A_SargAttack calls A_FaceTarget before its bite (p_enemy.c:935-948): for a target with MF_SHADOW each
A_FaceTarget draws P_Random twice (p_enemy.c:794-795), then the bite draws its damage, ((P_Random()%10)+1)*4
(p_enemy.c:945), and P_DamageMobj runs on the shadowed body.

Everything is built with tools/reference/e2_wad.py's room builder, script format and WAD set (imported read-only; e2_wad.py
is not edited and its own files and digests are unchanged). Nothing comes from any IWAD. The files are generated, not
committed: `files()` returns them, and tests/reference/shadow_bite_inputs.txt (DOOM-SHADOW-BITE-INPUTS-v1) holds the
SHA-256 of each, which --check compares byte for byte with a fresh generation.

  shadbite.wad  an IWAD with the Demon's room on E2M1 and the Spectre's room on E2M2.
  <ITEM>.lmp    one version-110 demo per item (e2_wad.py's lump writer).

`install()` registers ROOMS and ITEMS in e2_wad's tables in memory, for shadow_bite_goldens.py.

    shadow_bite_wad.py                 write tests/reference/shadow_bite_inputs.txt
    shadow_bite_wad.py --check         regenerate in memory and compare every digest (writes nothing)
    shadow_bite_wad.py --out DIR       write every file under DIR
"""
import argparse, hashlib, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import e2_wad as WAD             # noqa: E402  the room builder, script format and WAD set (read-only)
import m6a_wad as W              # noqa: E402  the WAD writer (read-only)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/shadow_bite_inputs.txt', 'DOOM-SHADOW-BITE-INPUTS-v1'
INVIS, SPECTRE = 2024, 58        # info.c: the partial-invisibility sphere (MT_INV) and the Spectre (MT_SHADOWS)


def shadow_room(monster):
    """The player facing west with the partial-invisibility sphere 32 units ahead; `monster` 160 units west of him,
    facing him. It is placed west because P_SpawnMobj leaves movedir 0, east (p_mobj.c:491), and P_NewChaseDir refuses
    the turnaround (p_enemy.c:416-418): a monster east of the player would first walk away from him."""
    p = WAD.Room('shadbite', wall='M5WALLA')
    WAD.hall(p, 'HALL', -256, 128)
    p.thing(0, 0, WAD.WE, WAD.PLAYER)
    p.thing(-32, 0, WAD.WE, INVIS)
    p.thing(-160, 0, WAD.E, monster)
    return p


ROOMS = {'shadbite': {'E2M1': lambda: shadow_room(WAD.DEMON), 'E2M2': lambda: shadow_room(SPECTRE)}}
LINES = ['cmd 2 25 0 0 0', 'idle 128']
ITEMS = {
    'SHADBITE': WAD.item('shadbite', 1, LINES, 'the player takes the partial-invisibility sphere; a Demon bites his '
                         'shadowed body, each A_FaceTarget drawing twice; registered'),
    'SHADSPEC': WAD.item('shadbite', 2, LINES, 'the same with a Spectre (A_SargAttack as the Demon\'s); registered'),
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
