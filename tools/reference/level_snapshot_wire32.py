#!/usr/bin/env python3
"""Independent DSIM48 projection (profile `episode2v3`): wire 32's canonical schema from the genuine engine's dumps.

DSIM48 is the canonical schema of wire 32 (`PlayerMonstersEpisode2V3`: wire 31 plus the Episode 2 monsters, the
Cacodemon, the Lost Soul and the Cyberdemon with their missiles, floating, the charge, the Lost Soul's removal and
`A_BossDeath` for episode 2; docs/M7A_REFERENCE_INVESTIGATION.md sections 2, 5.3, 6.3 and 10, "Wire 32"). It is the
DSIM47 layout of level_snapshot_wire31.py (imported read-only, never edited) with these differences and nothing else:

- the version word is 48, `profile` is 32 and `context.schema` is `PLAYER-MONSTERS-EPISODE2-3-v1` (same length);
- `level.episode` (u8), right after `level.map`: `gameepisode`, which G_InitNew stores (g_game.c:1448) and nothing
  in a level changes (G_DoLoadGame alone writes it too, 1221; G_DoCompleted reads it, 1065-1119). The play code reads it in
  A_BossDeath alone (p_enemy.c:1627, 1729); P_SetupLevel builds the lump name from it (p_setup.c:636-644). Read from
  the session stream's L row (`episode`, G_DoLoadLevel's observation) and checked against the E2 stream's
  `gameepisode`; 1 or 2;
- domains widened to what the monsters of wire 32 reach, every field at its DSIM47 path and width (the DSIM47
  projection writes them already; this list is what the DSIM48 reader admits beyond DSIM47):
  - the actor types MT_HEAD, MT_SKULL, MT_CYBORG (info.c:1472-1496, 1576-1600, 1654-1678), MT_HEADSHOT
    (info.c:1940-1964) and a monster's MT_ROCKET (info.c:1966-1990, `target` the monster, p_mobj.c:905) in the states
    of their mobjinfo records (info.c:638-657, 721-736, 810-836, and the missiles' spawn and death states);
  - `flags` with MF_SKULLFLY (A_SkullAttack, p_enemy.c:1429) and MF_INFLOAT (P_Move, p_enemy.c:306, 328) on a
    monster, MF_FLOAT|MF_NOGRAVITY on the two floaters, and the Lost Soul's kept MF_NOGRAVITY at death
    (p_inter.c:677-678);
  - a floater's `z` above its `floor` and its `momz` (P_ZMovement's float rule, p_mobj.c:261-279; the charge,
    p_enemy.c:1433-1441; the bounce and the ceiling stop, p_mobj.c:283-311, 328-345), the Cyberdemon's radius 40
    (info.c:1671);
  - a removed Lost Soul (its S_NULL death state, info.c:736, P_RemoveMobj from P_SetMobjState, p_mobj.c:62-66):
    pending removal until P_RunThinkers frees it (p_tick.c:101-113), then its slot free with the next generation;
  - `level.exit` raised by A_BossDeath's G_ExitLevel on E2M8 (p_enemy.c:1755; g_game.c:1002-1006);
  - a reference that outlives the mobj it names: a monster's `target` (p_inter.c:904-911), the player's `attacker`
    (p_inter.c:874), a barrel's `target`, a missile's `target`, written as the stale handle of the freed mobj
    (wire 29's representation, level_snapshot_wire29.py `stale`).

The stale reference after the zone gives the block out again. A freed mobj's pointer still holds the block's
address; the genuine dump names whatever lives at that address (the driver's tidx: a later mobj, a sector thinker,
or -2 when nothing listed is there). The pointer itself is unchanged until the C writes it, so the projection keeps
the freed mobj's stale handle for a reference that named it, from its free until the reference is written. Writes
that can store a mobj: P_DamageMobj's `target->target = source` and `player->attacker = source` (p_inter.c:874,
910), P_LookForPlayers and A_Look (the player's mobj, p_enemy.c:553, 614), a missile's own spawn (p_mobj.c:905,
978). A monster's `target` never becomes NULL in Doom 1 play code (P_DamageMobj needs a source, p_inter.c:904-906;
p_saveg.c:303 is a load); the player's `attacker` does, when the damage has no source (p_spec.c:1026-1059, p_map.c:1300),
and that NULL is a write. So, for a reference that named the freed X:
the dump's -2, a sector thinker, or a mobj spawned after X's free whose type can never be a damage source is the
same pointer (the stale X); a mobj spawned before X's free (the player's mobj included) is a write; a mobj spawned
after X's free that could be a source (the player or a type with a see state: a monster) is refused as Ambiguous,
because a P_DamageMobj write of that very mobj would leave the same address. The source of P_DamageMobj is a
shooter (p_enemy.c:925-1324, p_map.c:105, 279, 324, 1011, 1194, p_pspr.c:809), except that p_map.c:1194 passes a
barrel's or a missile's `target`, which can name a non-shooter only through a stale pointer: the rule holds up to
the first read of a freed mobj, where the port refuses (ruling K5); captures after such a read are projected under
the same rule but are not a claim (a T row of the golden marks the read). `spawned after X's free` is exact: the K
row's `adds` is the add-serial counter at the free.

Library only: `Projector`, `VERSION`, `EPISODE`, `EPISODES`.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path: sys.path.insert(0, str(HERE))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire31 as W31  # noqa: E402  the DSIM47 projection (read-only)
import generate_m3c as SOURCE        # noqa: E402  the info.c field order (read-only)

n = L.n
VERSION = 48
POLICY = 32
CONTEXT = b'PLAYER-MONSTERS-EPISODE2-3-v1'
assert len(CONTEXT) == len(W31.CONTEXT)
EPISODE2V3 = L.Profile('episode2v3', VERSION, POLICY, CONTEXT, W31.EPISODE2V2.max_slots, W31.EPISODE2V2.messages, True)
EPISODE = 'level.episode'
EPISODES = (1, 2)                     # the episodes wire 32 admits (G_InitNew's clamp, g_game.c:1386-1402, admits up to 3 or 4)
TYPES = L.v4.metadata(0)[1]           # info.c mobjinfo, mobjtype_t order
SEESTATE = SOURCE.FIELDS.index('seestate')


def can_be_source(ty):
    """Whether a mobj of type `ty` can be P_DamageMobj's `source` without a stale pointer: the player or a monster,
    the types with a see state (info.c; the player's is S_PLAY_RUN1)."""
    return TYPES[ty][1][SEESTATE] != 0


class Projector(W31.Projector):
    """The DSIM47 projector with the DSIM48 profile, `level.episode` and the stale-reference rule (module text)."""
    def __init__(self, *args, episode, **kwargs):
        super().__init__(*args, **kwargs)
        if episode not in EPISODES: raise L.ProjectionError('Unadmitted', 0, f'episode {episode} outside 1, 2')
        self.profile, self.episode = EPISODE2V3, episode
        self.stale_of = {}        # owner (a mobj serial or 'attacker') -> the freed serial its reference still holds
        self.named = {}           # owner -> the serial its reference named at the previous dump (None for NULL)
        self.freed_at = {}        # freed serial -> the add-serial counter at its free (K.adds)

    def _referent(self, dump, v):
        """A reference value of `dump` as ('null'|'freed'|'thinker'|'actor', serial or None)."""
        if v == -1: return 'null', None
        if v == -2: return 'freed', None
        kind = dump.thinkers[v][0]
        if kind == 'M' or (kind == 'R' and v in dump.pending): return 'actor', dump.serials[v][0]
        return 'thinker', dump.serials[v][0]

    def _classify(self, dump, owner, x, v):
        """The freed serial `x` if the reference of `owner` (value `v`) is still the stale pointer to it, else None."""
        what, s = self._referent(dump, v)
        if what in ('freed', 'thinker'): return x
        if what == 'null':
            if owner == 'attacker': return None         # P_DamageMobj without a source (p_inter.c:874)
            raise L.ProjectionError('DumpDeficiency', dump.tic, f'the stale reference of {owner} became NULL')
        if s < self.freed_at[x]: return None            # spawned before the free: a write
        i = next(k for k, sv in dump.serials.items() if sv[0] == s)
        row = dump.thinkers[i][1] if dump.thinkers[i][0] == 'M' else dump.pending[i]
        if can_be_source(row['type']):
            raise L.ProjectionError('Ambiguous', dump.tic, f'the stale reference of {owner} names a possible source '
                                    'spawned after the free')
        return x

    def _owners(self, dump):
        """{owner: (row, column)} of every listed mobj (its M row, or the RR row of a pending one) and the player."""
        out = {}
        for i, (kind, row) in enumerate(dump.thinkers):
            if kind == 'M': out[dump.serials[i][0]] = (row, 'target')
            elif kind == 'R' and i in dump.pending: out[dump.serials[i][0]] = (dump.pending[i], 'target')
        out['attacker'] = (dump.players[0], 'attacker')
        return out

    def step(self, dump, following=None):
        if self.prev is not None:
            self.freed_at.update({sv: dump.adds[sv] for _seq, sv in dump.freed} if dump.adds else {})
        owners, stale, named = self._owners(dump), {}, {}
        for owner, (row, col) in owners.items():
            v, x = row[col], self.stale_of.get(owner)
            if x is None:
                last = self.named.get(owner)
                if last is not None and last in self.freed_at: x = last
            if x is not None:
                x = self._classify(dump, owner, x, v)
            if x is not None:
                stale[owner] = x
                if v != -2:
                    # The pointer is unchanged: give the DSIM45 chain its own representation of it (-2, the stale
                    # handle of what it last named), in memory; the dump file is not changed.
                    row[col] = -2
                    if owner != 'attacker' and following is not None and owner in following.removed \
                            and following.removed[owner][col] >= 0:
                        following.removed[owner][col] = -2
                self.last[owner] = x
            else:
                what, s = self._referent(dump, v)
                named[owner] = s if what == 'actor' else None
        self.stale_of, self.named = stale, {**named, **{o: None for o in stale}}
        fields, report = super().step(dump, following)
        k = [p for p, _ in fields].index('level.map') + 1
        fields.insert(k, (EPISODE, n('B', self.episode)))
        return fields, report
