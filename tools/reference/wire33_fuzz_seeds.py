#!/usr/bin/env python3
"""Fuzz seeds for fuzz/fuzz_targets/wire33_dsim49.rs: tools/reference/wire32_fuzz_seeds.py (read-only import) run with
wire32_goldens' encoder module replaced in memory by the independent DSIM49 encoder level_snapshot_wire33.py, as
wire33_goldens.py replaces it, and with the shadow-bite items (tools/reference/shadow_bite_wad.py: SHADBITE, SHADSPEC)
added to its items. Per item the first, middle and last capture and the first capture of each case reached; the cases
are wire32_fuzz_seeds' COVER and a player body that carries MF_SHADOW (P_GivePower, p_inter.c:300-305). Synthetic
inputs only, nothing IWAD-derived. Exits 1 unless every case gave a seed. Seeds are inputs, not expectations.
Usage: wire33_fuzz_seeds.py OUT_DIR WORK_DIR (both outside the repository; OUT_DIR holds no .dsim48 file)."""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import level_snapshot_wire33 as E33  # noqa: E402  the DSIM49 encoder
import shadow_bite_wad as SB         # noqa: E402  (read-only: files, install, ITEMS)
import wire32_fuzz_seeds as S        # noqa: E402  (read-only: main, COVER)

MT_PLAYER, MF_SHADOW = 0, 0x40000    # info.h:1164 (mobjtype_t), p_mobj.h:167


def main():
    out = Path(sys.argv[1]).resolve()
    if list(out.glob('*.dsim48')): sys.exit('OUT_DIR already holds .dsim48 files')
    files, install = S.W.W32.files, S.W.W32.install
    def install_both():
        undo, undo_sb = install(), SB.install()
        return lambda: (undo(), undo_sb())
    S.W.W32.files = lambda: {**files(), **SB.files()}
    S.W.W32.install = install_both
    S.W.NEW = S.W.NEW + list(SB.ITEMS)
    S.W.E = E33
    S.COVER['shadowed player body'] = lambda f: S.any_actor(f, lambda p, t, fl: t == MT_PLAYER and fl & MF_SHADOW)
    code = S.main()
    for p in out.glob('*.dsim48'): p.rename(p.with_suffix('.dsim49'))
    return code


if __name__ == '__main__':
    sys.exit(main())
