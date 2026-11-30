#!/usr/bin/env python3
"""Fuzz seeds for fuzz/fuzz_targets/wire30_dsim46.rs: the independent DSIM46 encoder's full captures (first, middle and
last) of every wire 30 item, from the genuine runs of wire30_goldens.py (read-only imports; synthetic inputs only, nothing
IWAD-derived). Seeds are inputs, not expectations. Usage: wire30_fuzz_seeds.py OUT_DIR WORK_DIR (both outside the repository)."""
import shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import wire30_goldens as W           # noqa: E402


def main():
    out, work = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    if any(p == ROOT or ROOT in p.parents for p in (out, work)): sys.exit('OUT_DIR and WORK_DIR must lie outside the repository')
    out.mkdir(parents=True, exist_ok=True)
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**W.WAD.files(), **W.W30.files()}.items(): (inputs / n).write_bytes(b)
    W.W30.install()
    binary, caps, seeds = W.build(work, 'cc'), [], 0
    digest = W.digest
    def grab(fields):
        caps.append(L.encode(fields, W.E.VERSION)); return digest(fields)
    W.digest = grab
    for name in W.ITEMS + W.NEW:
        caps.clear()
        W.project(name, W.run(binary, name, inputs, work), inputs)
        for j in sorted({0, len(caps) // 2, len(caps) - 1}):
            (out / f'{name}_{j}.dsim46').write_bytes(caps[j]); seeds += 1
        shutil.rmtree(work / 'runs', ignore_errors=True)
    print(f'{len(W.ITEMS + W.NEW)} items, {seeds} seeds')


if __name__ == '__main__':
    main()
