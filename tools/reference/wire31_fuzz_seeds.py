#!/usr/bin/env python3
"""Fuzz seeds for fuzz/fuzz_targets/wire31_dsim47.rs: the independent DSIM47 encoder's full captures of every wire 31
item, from the genuine runs of wire31_goldens.py and wire31_carry.py (read-only imports; synthetic inputs only, nothing
IWAD-derived). Per item the first, middle and last capture, and the first capture of each COVER case it reaches; for
CARRY the same per level, so the second level's capture 0 (a carried start) is a seed. Exits 1 unless every COVER case
and the carried start gave a seed. Seeds are inputs, not expectations.
Usage: wire31_fuzz_seeds.py OUT_DIR WORK_DIR (both outside the repository)."""
import shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run)
import wire31_carry as C             # noqa: E402  (read-only: build, run, levels)
import wire31_goldens as W           # noqa: E402  (read-only: ITEMS, NEW, project; its digest is wrapped in memory)

P = 'original_player.0.'
num = lambda f, p: int.from_bytes(f[p], 'little', signed=True)
# Cases the seeds must reach (DSIM47 paths, level_snapshot.py and level_snapshot_wire31.py).
COVER = {
    'rifle frame': lambda f: num(f, P + 'weapons.ready') == 5 and num(f, P + 'weapons.extra_light') > 0,
    'skull key': lambda f: any(num(f, f'{P}cards.{k}') for k in (3, 4, 5)),
    'inverse map 32': lambda f: num(f, P + 'fixed_colormap') == 32,
    'visor map 1': lambda f: num(f, P + 'fixed_colormap') == 1,
    'berserk': lambda f: num(f, P + 'powers.1') > 0,
    # MF_SPAWNCEILING (p_mobj.h:138): the hanging things and Doom II's MT_KEEN (info.c:1754).
    'hanging thing': lambda f: any(p.endswith('.flags') and p.startswith('actor.') and num(f, p) & 256 for p in f),
    'dead player': lambda f: num(f, P + 'state') == 1,   # PST_DEAD (d_player.h:53-62)
}


def main():
    out, work = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    if any(p == ROOT or ROOT in p.parents for p in (out, work)): sys.exit('OUT_DIR and WORK_DIR must lie outside the repository')
    out.mkdir(parents=True, exist_ok=True)
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**W.WAD.files(), **W.W31.files()}.items(): (inputs / n).write_bytes(b)
    W.W31.install()
    caps, seen, seeds, plain = [], set(), 0, W.digest
    def grab(fields):
        caps.append(fields); return plain(fields)
    W.digest = grab

    def write(name, level=None):
        nonlocal seeds
        cover = {k: next((j for j, f in enumerate(caps) if t(dict(f))), None) for k, t in COVER.items()}
        seen.update(k for k, j in cover.items() if j is not None)
        tag = name if level is None else f'{name}_L{level}'
        for j in sorted({0, len(caps) // 2, len(caps) - 1} | {j for j in cover.values() if j is not None}):
            (out / f'{tag}_{j}.dsim47').write_bytes(L.encode(caps[j], W.E.VERSION)); seeds += 1
        caps.clear()

    binary = W30G.build(work, 'cc')
    for name in W.ITEMS + W.NEW:
        W.project(name, W30G.run(binary, name, inputs, work), inputs)
        write(name)
        shutil.rmtree(work / 'runs', ignore_errors=True)
    r = C.run(C.build(work, 'cc'), inputs, work, '_strict')
    caps.clear()
    lv = C.levels(r, inputs)
    if len(caps) != sum(len(v['captures']) for v in lv): sys.exit('CARRY: captures and levels disagree')
    rest = caps[len(lv[0]['captures']):]
    del caps[len(lv[0]['captures']):]
    write('CARRY', 0)
    caps.extend(rest)
    write('CARRY', 1)
    shutil.rmtree(work / 'runs', ignore_errors=True)
    missing = sorted(set(COVER) - seen)
    print(f'{len(W.ITEMS + W.NEW) + 1} items, {seeds} seeds; cases reached: {", ".join(k for k in COVER if k in seen)}; '
          'carried start: CARRY_L1_0')
    if missing: print(f'cases without a seed: {missing}'); return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
