#!/usr/bin/env python3
"""Fuzz seeds for fuzz/fuzz_targets/wire32_dsim48.rs: the independent DSIM48 encoder's full captures of every wire 32
item, from genuine runs of the strict observer build of wire32_goldens.py (read-only imports; synthetic inputs only,
nothing IWAD-derived). Per item the first, middle and last capture, and the first capture of each COVER case it
reaches. Exits 1 unless every COVER case gave a seed. Seeds are inputs, not expectations; the goldens tool checks the
runs and projections themselves (its pins, three builds and variants are not repeated here).
Usage: wire32_fuzz_seeds.py OUT_DIR WORK_DIR (both outside the repository)."""
import shutil, struct, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import level_snapshot as L           # noqa: E402
import wire30_goldens as W30G        # noqa: E402  (read-only: build, run)
import wire32_goldens as W           # noqa: E402  (read-only: ITEMS, NEW, project; its digest is wrapped in memory)

P = 'original_player.0.'
num = lambda f, p: int.from_bytes(f[p], 'little', signed=True)
# mobjtype_t order, info.h:1164-1197 (MT_PLAYER is 0).
MT_HEAD, MT_SKULL, MT_CYBORG, MT_HEADSHOT, MT_ROCKET = 14, 18, 21, 32, 33
MF_FLOAT, MF_INFLOAT, MF_SKULLFLY = 0x4000, 0x200000, 0x1000000   # p_mobj.h:155, 176, 189
S_GIBS = next(i for i, s in enumerate(L.STATES) if s['name'] == 'S_GIBS')


def actors(f):
    """{slot: path prefix} of the occupied actor slots of a capture."""
    out, slot = {}, 0
    while f'actor.{slot}.occupied' in f:
        if num(f, f'actor.{slot}.occupied'): out[slot] = f'actor.{slot}'
        slot += 1
    return out


def stale(f, ref):
    """Whether an optional handle (b'\\0', or b'\\1' and level_snapshot.ident's slot and generation) names no live
    mobj: a reference that outlived the mobj it names (level_snapshot_wire32.py)."""
    if ref[:1] != b'\1': return False
    slot, generation = struct.unpack('<IQ', ref[1:13])
    p = f'actor.{slot}'
    return p + '.occupied' not in f or not num(f, p + '.occupied') or num(f, p + '.generation') != generation


def named_type(f, ref):
    if ref[:1] != b'\1': return None
    p = f"actor.{struct.unpack('<IQ', ref[1:13])[0]}"
    return num(f, p + '.type') if p + '.type' in f and not stale(f, ref) else None


def any_actor(f, test):
    return any(test(p, num(f, p + '.type'), num(f, p + '.flags') & 0xffffffff) for p in actors(f).values())


# Cases the seeds must reach (DSIM48 paths, level_snapshot.py, level_snapshot_wire32.py).
COVER = {
    'episode 1': lambda f: num(f, 'level.episode') == 1,
    'episode 2': lambda f: num(f, 'level.episode') == 2,
    'Cacodemon': lambda f: any_actor(f, lambda p, t, fl: t == MT_HEAD),
    'Lost Soul': lambda f: any_actor(f, lambda p, t, fl: t == MT_SKULL),
    'Cyberdemon': lambda f: any_actor(f, lambda p, t, fl: t == MT_CYBORG),
    'Cacodemon ball': lambda f: any_actor(f, lambda p, t, fl: t == MT_HEADSHOT),
    # A monster's rocket: its target the Cyberdemon (p_mobj.c:905).
    'Cyberdemon rocket': lambda f: any_actor(f, lambda p, t, fl: t == MT_ROCKET and named_type(f, f[p + '.target']) == MT_CYBORG),
    'charge (MF_SKULLFLY)': lambda f: any_actor(f, lambda p, t, fl: fl & MF_SKULLFLY),
    'MF_INFLOAT': lambda f: any_actor(f, lambda p, t, fl: fl & MF_INFLOAT),
    'floater above its floor': lambda f: any_actor(f, lambda p, t, fl: fl & MF_FLOAT and num(f, p + '.z') > num(f, p + '.floor')),
    # A removed Lost Soul before P_RunThinkers frees it (p_mobj.c:62-66, p_tick.c:101-113).
    'Lost Soul pending removal': lambda f: any_actor(f, lambda p, t, fl: t == MT_SKULL and num(f, p + '.pending_removal')),
    'monster in S_GIBS': lambda f: any_actor(f, lambda p, t, fl: t in (MT_HEAD, MT_SKULL, MT_CYBORG) and num(f, p + '.state') == S_GIBS),
    'stale target': lambda f: any_actor(f, lambda p, t, fl: stale(f, f[p + '.target'])),
    'stale attacker': lambda f: stale(f, f[P + 'attacker']),
    # A_BossDeath's G_ExitLevel (p_enemy.c:1755).
    'level exit': lambda f: num(f, 'level.exit') == 1,
    'dead player': lambda f: num(f, P + 'state') == 1,   # PST_DEAD (d_player.h:53-62)
}


def main():
    out, work = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    if any(p == ROOT or ROOT in p.parents for p in (out, work)): sys.exit('OUT_DIR and WORK_DIR must lie outside the repository')
    out.mkdir(parents=True, exist_ok=True)
    inputs = work / 'inputs'
    if inputs.exists(): shutil.rmtree(inputs)
    inputs.mkdir(parents=True)
    for n, b in {**W.WAD.files(), **W.W32.files()}.items(): (inputs / n).write_bytes(b)
    W.W32.install()
    caps, seen, seeds, plain = [], set(), 0, W.digest
    def grab(fields):
        caps.append(fields); return plain(fields)
    W.digest = grab

    binary = W30G.build(work, 'cc')
    for name in W.ITEMS + W.NEW:
        W.project(name, W30G.run(binary, name, inputs, work), inputs)
        cover = {k: next((j for j, f in enumerate(caps) if t(dict(f))), None) for k, t in COVER.items()}
        seen.update(k for k, j in cover.items() if j is not None)
        for j in sorted({0, len(caps) // 2, len(caps) - 1} | {j for j in cover.values() if j is not None}):
            (out / f'{name}_{j}.dsim48').write_bytes(L.encode(caps[j], W.E.VERSION)); seeds += 1
        caps.clear()
        shutil.rmtree(work / 'runs', ignore_errors=True)
    missing = sorted(set(COVER) - seen)
    print(f'{len(W.ITEMS + W.NEW)} items, {seeds} seeds; cases reached: {", ".join(k for k in COVER if k in seen)}')
    if missing: print(f'cases without a seed: {missing}'); return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
