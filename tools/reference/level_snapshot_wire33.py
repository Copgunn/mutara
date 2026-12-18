#!/usr/bin/env python3
"""Independent DSIM49 projection (profile `episode2v4`): wire 33's canonical schema from the genuine engine's dumps.

DSIM49 is the canonical schema of wire 33 (`PlayerMonstersEpisode2V4`: wire 32 plus a Demon's or Spectre's bite on a
player body that carries MF_SHADOW, docs/E2M4_REFUSAL_INVESTIGATION.md section 10): DSIM48's layout field for field.
This module is the DSIM48 projection of level_snapshot_wire32.py, imported as a library and never edited, with exactly
three values changed and nothing else:

- the version word is 49 (VERSION);
- `profile` is 33 (POLICY);
- `context.schema` is `PLAYER-MONSTERS-EPISODE2-4-v1` (CONTEXT, the same length as wire 32's).

No domain changes: the body's MF_SHADOW (P_GivePower, p_inter.c:300-305) is already in DSIM48's player flags, and a
bite's damage, pain state and attacker are DSIM48 values. `compare48(b49, b48)` asserts that two encoded captures of the
same dump differ in the version word, `profile` and `context.schema` only. Library only: `Projector`, `VERSION`,
`compare48`.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path: sys.path.insert(0, str(HERE))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire32 as W32  # noqa: E402  the DSIM48 projection (read-only)

VERSION = 49
POLICY = 33
CONTEXT = b'PLAYER-MONSTERS-EPISODE2-4-v1'
assert len(CONTEXT) == len(W32.CONTEXT)
EPISODE2V4 = L.Profile('episode2v4', VERSION, POLICY, CONTEXT, W32.EPISODE2V3.max_slots, W32.EPISODE2V3.messages, True)
EPISODE, EPISODES = W32.EPISODE, W32.EPISODES


class Projector(W32.Projector):
    """The DSIM48 projector with the DSIM49 profile (policy 33 and the wire-33 context)."""
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.profile = EPISODE2V4


def compare48(b49, b48):
    """Raise AssertionError unless the DSIM49 bytes are the DSIM48 bytes with version 49, profile 33 and the wire-33
    context, every other field equal and in the same order."""
    (v49, f49), (v48, f48) = L.decode(b49), L.decode(b48)
    assert (v48, v49) == (W32.VERSION, VERSION)
    names = ('profile', 'context.schema')
    assert [p for p, _ in f49] == [p for p, _ in f48]
    assert [(p, v) for p, v in f49 if p not in names] == [(p, v) for p, v in f48 if p not in names]
    d49, d48 = dict(f49), dict(f48)
    assert (d48['profile'], d49['profile']) == (L.n('I', W32.POLICY), L.n('I', POLICY))
    assert (d48['context.schema'], d49['context.schema']) == (W32.CONTEXT, CONTEXT)
