//! Wire 31 (DSIM47): the Episode 2 things on top of
//! wire 30 (M7a investigation §3; the step plan of §9, "Wire 31").
//!
//! The profile, the DSIM47 schema and the player's `fixedcolormap`.
//! Step 2 built the cell, the cell pack and the plasma rifle (pickups in
//! `world_pickups`, `A_FirePlasma` and `P_CheckAmmo` in `weapons`, `MT_PLASMA`
//! as a missile); step 3 the skull keys (pickups in `world_pickups`, cards 3
//! to 5; the locks already test the card or the skull, `movers`); step 4
//! invulnerability and berserk (pickups in `world_pickups`, the powers'
//! domains and counters in `episode1::powers_tick`, `A_Punch` in
//! `player_pistol`, the invulnerability test of `P_DamageMobj` in `combat`);
//! step 5 the 27 decorations ([`decoration`]): decorations of the E1M1 role
//! (`e1m1_rules`), spawned at the ceiling when hanging (`spawning`), moved by
//! the shared `P_ZMovement` and `P_ThingHeightClip` (`multisector`, `planes`;
//! below its floor V′ case (f), `player_map_scale`) and, for thing 23, removed
//! at its `S_NULL` by the shared state entry.
use crate::identity::{OriginalActorType, OriginalState};

/// The 35 thing types Episode 2 places that wire 30 does not admit, by
/// doomednum (investigation §1.1, §3): the plasma rifle 2004, the cell 2047 and
/// the cell pack 17; the blue, yellow and red skull keys 40, 39 and 38;
/// invulnerability 2022 and berserk 2023; the 19 floor decorations of §3.7
/// (thing 23 included) and the 8 hanging ones.
pub(crate) const WIRE31_THINGS: [i16; 35] = [
    2004, 2047, 17, 40, 39, 38, 2022, 2023, 18, 19, 21, 22, 23, 27, 28, 29, 30, 31, 32, 33, 36, 37,
    41, 45, 55, 56, 57, 49, 50, 51, 52, 60, 61, 62, 63,
];

/// The eight pickups of [`WIRE31_THINGS`] (`P_TouchSpecialThing`, p_inter.c:
/// 444-499, 568-574, 630-635); the other 27 are decorations.
pub(crate) const WIRE31_PICKUPS: [i16; 8] = [2004, 2047, 17, 40, 39, 38, 2022, 2023];
/// The skull keys (`it_blueskull`, `it_yellowskull`, `it_redskull`).
pub(crate) const WIRE31_SKULLS: [i16; 3] = [40, 39, 38];
/// The `MF_COUNTITEM` things a wire 31 map may place (`totalitems`, p_mobj.c:
/// 791-792): the two bonuses, the soulsphere, invisibility, computer map and
/// light amplification (info.c MT_MISC12, MT_INS, MT_MISC15, MT_MISC16) and
/// invulnerability 2022 and berserk 2023 (info.c MT_INV, MT_MISC13).
pub(crate) const COUNTED_ITEM_DOOMED_WIRE31: [i16; 8] =
    [2014, 2015, 2013, 2024, 2026, 2045, 2022, 2023];

/// Wire 31: a tic whose original result C leaves undefined (ruling K6); refused
/// with the state of the tic before kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wire31Stop {
    /// A live `P_PlayerThink` would count strength up from `INT_MAX`
    /// (`powers[pw_strength]++`, p_user.c:339-340): a signed overflow. Strength
    /// counts one a live tic from 1 (p_inter.c:322), so this needs more than
    /// 2,147,483,646 live tics on one level (about 708 days).
    StrengthOverflow,
}

/// One of the 27 decorations of [`WIRE31_THINGS`] (investigation §3.7), by type;
/// the policy gate is `e1m1_rules::is_decoration`.
pub(crate) fn decoration(ty: crate::ActorTypeId) -> Option<OriginalActorType> {
    let t = OriginalActorType::try_from(ty.0).ok()?;
    let n = i16::try_from(t.descriptor().doomed_number).ok()?;
    WIRE31_THINGS[8..].contains(&n).then_some(t)
}
/// `MF_SPAWNCEILING|MF_NOGRAVITY`: a hanging decoration's flags beside `MF_SOLID`.
pub(crate) const HANGING: u32 =
    crate::e1m1_rules::MF_SPAWNCEILING | crate::original_player::MF_NOGRAVITY;
/// The shape every one of the 27 has (info.c, investigation §3.7): health 1000,
/// radius 16 or 20, no action in its spawn chain, either on the floor (flags 0
/// or `MF_SOLID`, height 16) or hanging ([`HANGING`] with or without `MF_SOLID`,
/// height 52, 68 or 84); its spawn state static (`tics` -1), a closed loop of
/// timed states of one sprite, or thing 23's one timed state ending in `S_NULL`
/// (info.c:736).
pub(crate) fn decoration_definition(t: OriginalActorType) -> bool {
    let d = t.descriptor();
    let states = crate::e1m1_rules::decoration_states(t);
    let first = states[0].descriptor();
    let last = states[states.len() - 1].descriptor();
    let shape = match states.len() {
        1 => first.tics == -1 || (first.tics > 0 && first.next == OriginalState::S_NULL),
        2..=7 => {
            last.next == states[0]
                && states
                    .iter()
                    .all(|s| s.descriptor().tics > 0 && s.descriptor().sprite == first.sprite)
        }
        _ => false,
    };
    let units = |u: i32| u * 65536;
    let floor = d.flags & !crate::original_player::MF_SOLID == 0 && d.height == units(16);
    let hanging = d.flags & !crate::original_player::MF_SOLID == HANGING
        && [52, 68, 84].map(units).contains(&d.height);
    shape
        && states.iter().all(|s| s.descriptor().action.is_none())
        && (floor || hanging)
        && d.spawn_health == 1000
        && (d.radius == units(16) || d.radius == units(20))
}
/// Where a wire 31 decoration's `z` may be at a tic boundary: on its floor, or a
/// hanging one with its top at or below its ceiling. `P_SpawnMobj` puts a hanging
/// one at `ceilingz - height` (p_mobj.c:524-525), below its floor in a sector
/// lower than its height; `P_ZMovement`, run while `z != floorz` (p_mobj.c:
/// 428-431), sets the floor and then pushes the top back under the ceiling
/// (284-334); `P_ThingHeightClip` keeps an onfloor thing on the floor and pushes
/// any other down under a lowered ceiling, never up (p_map.c:530-557).
pub(crate) fn z_admitted(flags: u32, z: i32, floor: i32, ceiling: i32, height: i32) -> bool {
    z == floor
        || (flags & HANGING == HANGING && i64::from(z) + i64::from(height) <= i64::from(ceiling))
}

/// `player->fixedcolormap` as `P_PlayerThink` of a live player writes it from the
/// powers after its countdowns (p_user.c:362-383): `INVERSECOLORMAP` (32,
/// p_user.c:41) while invulnerability is above `4*32` or has bit 3 set, else 0;
/// without invulnerability, 1 for the light visor on the same rule, else 0.
pub(crate) fn fixed_colormap(powers: &[i32; 6]) -> u8 {
    let lit = |p: i32, over: i32| p > over || p & 8 != 0;
    let over = 4 * 32;
    // `invblink`: the invulnerability blink from `4*16` (p_user.c:365).
    #[cfg(test)]
    let invul_over = if crate::lines::planted(crate::lines::Fault::Invblink) {
        4 * 16
    } else {
        over
    };
    #[cfg(not(test))]
    let invul_over = over;
    match (powers[0], powers[5]) {
        (0, 0) => 0,
        (0, infrared) => u8::from(lit(infrared, over)),
        (invulnerability, _) => 32 * u8::from(lit(invulnerability, invul_over)),
    }
}

/// The last statements of a live `P_PlayerThink` (p_user.c:362-383) under wire 31
/// alone, after the power countdowns and the damage and bonus decays: the
/// player's [`fixed_colormap`]. A dead player's think returns before it
/// (p_user.c:258-262), so the caller runs it for a live think only.
pub(crate) fn colormap_tick(player: Option<&mut crate::original_player::PlayerRuntime>) {
    if let Some(p) = player {
        p.fixed_colormap = p.powers.map_or(0, |pw| fixed_colormap(&pw.powers));
    }
}

/// `P_DamageMobj`'s player test `damage < 1000 && invulnerability` (p_inter.c:
/// 847-852; the god cheat is not modelled) under wire 31: `amount` is the damage
/// after the `sk_baby` halving and the sector-11 cap (799-800, 837-842). Wire 31
/// admits no damage above 1,000 (`CombatError::Damage`, decision L5); in the C
/// only a telefrag deals more (10,000, p_map.c:105), which a monster makes on
/// map 30 alone (102-103) and wire 31 refuses for a player: the test is the C's.
pub(crate) fn invulnerable(p: &crate::original_player::PlayerRuntime, amount: i32) -> bool {
    let below = amount < 1000;
    // `inv1000`: invulnerability ignores damage below 1 only (p_inter.c:847).
    #[cfg(test)]
    let below = below && !(crate::lines::planted(crate::lines::Fault::Inv1000) && amount >= 1);
    p.policy.has_things() && below && p.powers.is_some_and(|pw| pw.powers[0] != 0)
}

/// `INVULNTICS` (doomdef.h:235): the invulnerability `P_GivePower` sets
/// (p_inter.c:294-298), DSIM47's bound of `powers.0`.
pub(crate) const INVULNTICS: i32 = 30 * 35;
