#!/usr/bin/env python3
"""Local-only: the level-by-level comparison and the pause insertion of the real-map checks. A library:
tools/local/episode_real.py and tools/local/episode_session_real.py compare and insert with it.

compare: a genuine run's levels against the port's, level by level, capture by capture.

with_pauses inserts pause pairs and a lone 0x80 into a demo. What an insertion replaces: a pair is inserted before level tic t of the unpaused run (t ran a
level tic: in a level before and after it, leveltime one higher, the same level start; and t's command has buttons 0): a
toggling byte with no movement, K paused tics of t's movement with BT_ATTACK, then t's own command with a toggling
byte for its buttons, which runs the level as t did (a live player's special byte
is zeroed, p_user.c:280-281; a dead one's raw byte has no BT_USE, p_user.c:227); a lone 0x80 replaces the buttons of
such a tic t. Paused tics run no level (p_tick.c:135)."""
import random, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference')); sys.path.insert(0, str(ROOT / 'tools/local'))
sys.dont_write_bytecode = True



def compare(g, r):
    """(captures equal, first difference or None, (level, leveltime) of a differing capture or None): level by level,
    capture by capture, up to the shorter side."""
    equal, compare.at = 0, None
    for k, (gl, rl) in enumerate(zip(g, r)):
        if gl[1:4] != rl[1:4]: return equal, f'level {k}: genuine {gl[1:4]}, Rust {rl[1:4]}'
        for (gt, gd, *_), (rt, rd) in zip(gl[4], rl[4]):
            if (gt, gd) != (rt, rd):
                compare.at = (k, gt)
                return equal, f'level {k} ({gl[3]}, session tic {gl[1]}) capture {gt}/{rt} differs'
            equal += 1
        if len(rl[4]) > len(gl[4]): return equal, f'level {k}: Rust has {len(rl[4]) - len(gl[4])} captures more'
        if len(rl[4]) < len(gl[4]) and k + 1 < len(r): return equal, f'level {k}: Rust has fewer captures and goes on'
    if len(r) > len(g): return equal, f'Rust has {len(r) - len(g)} levels more'
    return equal, None


def with_pauses(data, gs, seed, bad=False):
    """The demo with pause pairs and a lone 0x80 inserted at seeded level tics (module text), and how many; `bad` (a
    self-test) drops t's movement from the unpausing command, which then replaces meaningful input."""
    n, rng = (len(data) - 14) // 4, random.Random(seed)
    # tic t ran a level tic: in a level before and after it, leveltime one higher, the same level start
    ran = lambda t: t - 1 in gs and t in gs and gs[t - 1][0] == gs[t][0] == 0 and gs[t][2] == gs[t - 1][2] + 1 \
        and gs[t][4] == gs[t - 1][4]
    ok = [t for t in range(1, n) if data[16 + 4 * t] == 0 and ran(t)]
    plan = sorted(zip(rng.sample(ok, min(5, len(ok))), [(0x81, 0x81, 0), (0x81, 0x85, rng.randint(1, 35)),
                                                         (0xfd, 0x81, rng.randint(36, 350)), (0x85, 0xfd, rng.randint(1, 35)),
                                                         (None, 0x80, 0)]))
    out, last = bytearray(data[:13]), 0
    for t, (a, b, k) in plan:
        out += data[13 + 4 * last:13 + 4 * t]
        c = bytearray(data[13 + 4 * t:17 + 4 * t])
        if a is not None: out += bytes([0, 0, 0, a]) + (c[:3] + b'\x01') * k
        out += (bytes(3) if bad and a is not None else c[:3]) + bytes([b])
        last = t + 1
    return bytes(out + data[13 + 4 * last:]), len(plan)
