//! Wire 31 (`PlayerMonstersEpisode2V2`, DSIM47): the Episode 2 things on top of
//! wire 30 (M7a investigation §3; the step plan of §9, "Wire 31").
//!
//! The profile, the DSIM47 schema, the player's `fixedcolormap` and the
//! temporary refusals of what later steps of the wire build ([`Wire31Pending`]).
//! Step 2 built the cell, the cell pack and the plasma rifle (pickups in
//! `world_pickups`, `A_FirePlasma` and `P_CheckAmmo` in `weapons`, `MT_PLASMA`
//! as a missile); step 3 the skull keys (pickups in `world_pickups`, cards 3
//! to 5; the locks already test the card or the skull, `movers`); step 4
//! invulnerability and berserk (pickups in `world_pickups`, the powers'
//! domains and counters in `episode1::powers_tick`, `A_Punch` in
//! `player_pistol`, the invulnerability test of `P_DamageMobj` in `combat`).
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
/// 791-792): Episode 1's six (`world_pickups::COUNTED_ITEM_DOOMED_EPISODE1`) and
/// invulnerability 2022 and berserk 2023 (info.c MT_INV, MT_MISC13).
pub(crate) const COUNTED_ITEM_DOOMED_WIRE31: [i16; 8] =
    [2014, 2015, 2013, 2024, 2026, 2045, 2022, 2023];

/// Wire 31: something a later step of the wire builds would happen; refused with
/// the state of the tic before kept (here, at the level load, nothing is built).
/// Temporary, removed step by step: the 27 decorations by step 5 (step 2 removed
/// 2004, 2047, 17 and the carried plasma rifle, step 3 the skull keys 38, 39 and
/// 40, step 4 invulnerability 2022 and berserk 2023).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wire31Pending {
    /// `P_SpawnMapThing` would spawn a thing of this doomednum (p_mobj.c:708-797)
    /// whose behaviour wire 31 has not built yet.
    Thing(i16),
}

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

/// Whether `kind` is one of [`WIRE31_THINGS`] that no step has built yet: the
/// 27 decorations (steps 2 to 4 built the eight pickups).
pub(crate) fn pending_thing(kind: i16) -> bool {
    WIRE31_THINGS[8..].contains(&kind)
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
    if let Some(p) = player.filter(|p| p.policy.has_things()) {
        p.fixed_colormap = p.powers.map_or(0, |pw| fixed_colormap(&pw.powers));
    }
}

/// `P_DamageMobj`'s player test `damage < 1000 && invulnerability` (p_inter.c:
/// 847-852; the god cheat is not modelled) under wire 31: `amount` is the damage
/// after the `sk_baby` halving and the sector-11 cap (799-800, 837-842). Wire 31
/// admits no damage above 1,000 (`CombatError::Damage`), and 1,000 itself
/// reaches the player only from a telefrag, which a monster makes on map 30
/// alone (p_map.c:102-105): the test is the C's either way.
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

/// The DSIM47 reader's admission of the actors wire 31 brings, before later steps
/// give them their roles: a type of [`WIRE31_THINGS`] not yet built
/// ([`pending_thing`]; the pickups of steps 2 and 3 and `MT_PLASMA` have their
/// roles and the field rules that come with them) in a state reached from its spawn or
/// death state through `next` (`S_NULL` for a state removed by
/// `P_SetMobjState`, p_mobj.c:62-66, is the reader's "no state").
pub(crate) fn reader_admits(ty: u16, state: Option<u16>) -> bool {
    let Ok(t) = OriginalActorType::try_from(ty) else {
        return false;
    };
    let d = t.descriptor();
    let known = i16::try_from(d.doomed_number).is_ok_and(pending_thing);
    known
        && state.is_none_or(|s| {
            [d.states.spawn, d.states.death].into_iter().any(|root| {
                let mut at = root;
                (0..16).any(|_| {
                    let hit = at.ordinal() == s && at != OriginalState::S_NULL;
                    at = at.descriptor().next;
                    hit
                })
            })
        })
}
