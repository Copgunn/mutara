#!/usr/bin/env python3
"""Independent DSIM47 projection (profile `episode2v2`): wire 31's canonical schema from the genuine engine's dumps.

DSIM47 is the canonical schema of wire 31 (`PlayerMonstersEpisode2V2`: wire 30 plus the Episode 2 things, the plasma
rifle and cells, skull keys, berserk, invulnerability and the 27 decorations; docs/M7A_REFERENCE_INVESTIGATION.md
sections 3 and 9, "Wire 31: step plan"). It is the DSIM46 layout of level_snapshot_wire30.py (imported read-only, never
edited) with these differences and nothing else:

- the version word is 47, `profile` is 31 and `context.schema` is `PLAYER-MONSTERS-EPISODE2-2-v1` (same length);
- `original_player.0.fixed_colormap` (u8), right after `original_player.0.backpack`: `player->fixedcolormap`, written
  by P_PlayerThink of a live player from the powers after its countdowns (p_user.c:362-383: INVERSECOLORMAP 32 while
  invulnerability is above 4*32 or has bit 3 set, else 1 for the light visor on the same rule, else 0) and cleared by
  P_SpawnPlayer (p_mobj.c:682) and G_PlayerFinishLevel (g_game.c:789). It is state, not a function of the capture: a
  pickup later in the tic changes the powers and not the map (the inverse view starts on the next tic, investigation
  section 3.4), and a dead player's think returns before the update (p_user.c:249-272). Only the renderer reads it
  (r_main.c, r_plane.c, r_segs.c, r_things.c). Domain 0, 1, 32; read from the dump's P.fixedcolormap;
- domains widened to what the things of wire 31 reach, every field at its DSIM46 path and width:
  - the weapon block: `ready` and `pending` may be wp_plasma (5) and `owned` may hold its bit (doomdef.h:175-189;
    the pickup p_inter.c:630-635); wp_bfg (6) and wp_supershotgun (8) stay outside (no Episode 2 or Doom 1 source
    gives them in a game without cheats: p_inter.c:603 needs MT_MISC25, which no Episode 2 map places, investigation
    section 3.1);
  - `powers.0` (pw_invulnerability) 0 to INVULNTICS 1050 (doomdef.h:235, P_GivePower p_inter.c:294-298, the countdown
    p_user.c:342-343); `powers.1` (pw_strength) 0 to INT_MAX (set to 1 by P_GivePower, p_inter.c:319-323, and counted
    up every live tic with no bound, p_user.c:339-340); the other powers as DSIM39 (p_user.c:345-353);
  - `cards.3` to `.5` (it_blueskull, it_yellowskull, it_redskull, doomdef.h:162-171) may be 1 (P_GiveCard,
    p_inter.c:274-283, from p_inter.c:444-467);
  - `pickups.message`: DSIM codes 31 to 38 for the eight messages of the new pickups (the driver's PICKUP_MESSAGES
    indices, tools/reference/m4a_driver.c): GOTPLASMA 31 (p_inter.c:633), GOTCELL 32 (568), GOTCELLBOX 33 (574),
    GOTBLUESKUL 34 (447), GOTYELWSKUL 35 (455), GOTREDSKULL 36 (463), GOTINVUL 37 (491), GOTBERSERK 38 (498);
  - a carried start group's weapons may hold the plasma rifle, ready or owned (G_PlayerFinishLevel keeps the weapons,
    g_game.c:779-792): level_snapshot_m6a.check_carried with wp_plasma among its weapons.

Everything else a wire 31 thing writes is already a DSIM46 field: cells and their maximum (`cells`, `max_ammo.2`),
`extra_light` (A_Light1 of the plasma flash, 0 to 2), the psprite states, an actor's `z`, `flags` and
`pending_removal` (a hanging thing at `ceilingz - height` with MF_SPAWNCEILING|MF_NOGRAVITY, p_mobj.c:524-525,
779-780; thing 23's S_NULL removal, p_mobj.c:62-66), `bonus_count` and `damage_count`, and the plat record of a
blocked raiseToNearestAndChange plat (status down, `low` the zero fill, p_plats.c:73-79, 185-195; decision J20 keeps a
negative `count` outside). The palette and the status bar are presentation (st_stuff.c:1008-1027, 953-959).

Library only: `Projector`, `VERSION`, `FIXED`, `MESSAGES`.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path: sys.path.insert(0, str(HERE))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire30 as W30  # noqa: E402  the DSIM46 projection (read-only)
import level_snapshot_m6a as S6      # noqa: E402  the DSIM42 start group (read-only: its weapon set swapped in memory)

n = L.n
VERSION = 47
POLICY = 31
CONTEXT = b'PLAYER-MONSTERS-EPISODE2-2-v1'
assert len(CONTEXT) == len(W30.CONTEXT)
# The driver's P.message (1 + its PICKUP_MESSAGES index) -> the DSIM47 code (module documentation).
MESSAGES = {35: 31, 26: 32, 27: 33, 12: 34, 13: 35, 14: 36, 15: 37, 16: 38}
EPISODE2V2 = L.Profile('episode2v2', VERSION, POLICY, CONTEXT, W30.EPISODE2V1.max_slots,
                       {**W30.EPISODE2V1.messages, **MESSAGES}, True)
FIXED = 'original_player.0.fixed_colormap'
INVULNTICS, INT_MAX = 1050, 2 ** 31 - 1
FIXED_COLORMAPS = (0, 1, 32)          # none, the light visor's map 1, INVERSECOLORMAP (p_user.c:41)
WEAPONS = {0, 1, 2, 3, 4, 5, 7}       # weapontype_t without wp_bfg 6 and wp_supershotgun 8
FROZEN_WEAPONS = L.episode1_weapon_fields


def weapon_fields(row):
    """level_snapshot.episode1_weapon_fields with wp_plasma admitted (module documentation); otherwise its rules."""
    ready, pending, owned, *rest = row
    assert ready in WEAPONS and pending in WEAPONS | {10}
    assert owned & 3 == 3 and owned & ~sum(1 << w for w in WEAPONS) == 0 and owned & (1 << ready)
    # The frozen function checks the rest with the Episode 1 set; give it the pistol in place of the plasma rifle.
    fields = FROZEN_WEAPONS([ready if ready != 5 else 1, pending if pending != 5 else 1,
                                                       owned & ~(1 << 5)] + rest)
    out = dict(fields)
    prefix = 'original_player.0.weapons'
    out[prefix + '.ready'], out[prefix + '.pending'], out[prefix + '.owned'] = n('B', ready), n('B', pending), n('H', owned)
    return [(p, out[p]) for p, _ in fields]


class Projector(W30.Projector):
    """The DSIM46 projector with the DSIM47 profile, the fixed colour map and the wire 31 domains."""
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.profile = EPISODE2V2

    def step(self, dump, following=None):
        saved, L.episode1_weapon_fields = L.episode1_weapon_fields, weapon_fields
        carried, S6.WEAPONS = S6.WEAPONS, tuple(sorted(WEAPONS))
        try: fields, report = super().step(dump, following)
        finally: L.episode1_weapon_fields, S6.WEAPONS = saved, carried
        fixed = dump.players[0]['fixedcolormap']
        if fixed not in FIXED_COLORMAPS:
            raise L.ProjectionError('Unadmitted', dump.tic, f'fixedcolormap {fixed} outside 0, 1, 32')
        k = [p for p, _ in fields].index('original_player.0.backpack') + 1
        fields.insert(k, (FIXED, n('B', fixed)))
        return fields, report

    def _episode1_player(self, tic, p0):
        """The DSIM39 powers, cards and backpack with the wire 31 domains (module documentation)."""
        pw = [p0[f'pw{k}'] for k in range(6)]
        if not 0 <= pw[0] <= INVULNTICS or not 0 <= pw[1] <= INT_MAX:
            raise L.ProjectionError('Unadmitted', tic, 'invulnerability or strength outside the DSIM47 domain')
        saved = p0['pw0'], p0['pw1'], p0['card3'], p0['card4'], p0['card5']
        cards = [p0[f'card{k}'] for k in range(6)]
        if any(c not in (0, 1) for c in cards): raise L.ProjectionError('Unadmitted', tic, 'a card outside 0, 1')
        # The frozen rule checks the other powers and the backpack; give it the Episode 1 domain for these five.
        p0.update(pw0=0, pw1=0, card3=0, card4=0, card5=0)
        try: fields = super()._episode1_player(tic, p0)
        finally: p0.update(pw0=saved[0], pw1=saved[1], card3=saved[2], card4=saved[3], card5=saved[4])
        value = dict(fields)
        value.update({'original_player.0.powers.0': n('i', pw[0]), 'original_player.0.powers.1': n('i', pw[1])})
        value.update({f'original_player.0.cards.{k}': n('B', cards[k]) for k in (3, 4, 5)})
        return [(p, value[p]) for p, _ in fields]
