//! Wire 30 (`PlayerMonstersEpisode2V1`, DSIM46): the Episode 2 line specials and
//! movers on top of wire 29 (M7a investigation §4, §6.3; rulings K2, K6 and K8).
//!
//! The profile, the DSIM46 schema and the load admission of the 23 line
//! specials exist; a special whose behaviour is not built yet refuses the tic
//! that would run it with a temporary [`Wire30Pending`] (no state is advanced),
//! and the steps replace the refusals family by family. `map.texture_heights`
//! (the `TEXTURE1`/`TEXTURE2` table that `raiseToTexture` reads,
//! p_floor.c:372-400) is given to the constructor and written in every DSIM46
//! capture, and so is the [`GameMode`] (ruling R3), which picks the switch list
//! (`P_InitSwitchList`, p_switch.c:107-148).
use crate::mover_rules::{EPISODE1_SWITCHES, LATER_EPISODE_SWITCHES};
use crate::{GeometryError, MapSpawnError, SimError, StaticWorld};

/// One texture of `R_InitTextures`' table (r_data.c:452-530): the 8-byte name as
/// stored in the lump and `maptexture_t`'s `height` (`textureheight[i]` is it
/// shifted by `FRACBITS`), in texture-number order (`TEXTURE1`, then `TEXTURE2`).
pub type TextureHeights = Vec<([u8; 8], i16)>;

/// `GameMode_t` (doomdef.h:38-47), the game mode `IdentifyVersion` sets
/// (d_main.c:563-717); DSIM46 `actors.game_mode` holds its value. Wire 30 admits
/// [`Self::Registered`] and [`Self::Retail`], the two modes the genuine runner
/// plays (owner's rulings U4, K4, R3); the constructor refuses the others
/// ([`Wire30Stop::GameMode`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum GameMode {
    /// `shareware` (DOOM 1 shareware, episode 1).
    Shareware = 0,
    /// `registered` (three episodes): `P_InitSwitchList` keeps Episode 2's switch
    /// textures.
    Registered = 1,
    /// `commercial` (DOOM II).
    Commercial = 2,
    /// `retail` (The Ultimate DOOM, four episodes): `P_InitSwitchList` falls
    /// through to the shareware switch list (p_switch.c:113-119).
    Retail = 3,
    /// `indetermined` (no IWAD found).
    Indetermined = 4,
}

/// The `alphSwitchList` pairs `P_InitSwitchList` keeps in `mode`, in table order
/// (p_switch.c:107-148): `episode` is 1, 2 for registered and 3 for commercial,
/// so retail keeps the shareware (episode 1) entries only; a pair is kept when
/// its episode is at most that.
pub(crate) fn switch_pairs(
    mode: GameMode,
) -> impl Iterator<Item = &'static [&'static [u8]; 2]> + Clone {
    // The planted `swmode` fault tests `gamemode == retail` (p_switch.c:115).
    let registered = if planted(Fault::Swmode) {
        mode == GameMode::Retail
    } else {
        mode == GameMode::Registered
    };
    let episode = if registered {
        2
    } else if mode == GameMode::Commercial {
        3
    } else {
        1
    };
    let later = match episode {
        1 => 0,
        2 => 10,
        _ => LATER_EPISODE_SWITCHES.len(),
    };
    EPISODE1_SWITCHES
        .iter()
        .chain(&LATER_EPISODE_SWITCHES[..later])
}

/// `R_CheckTextureNumForName` (r_data.c:695-708): `-` is texture 0, otherwise the
/// first texture whose name `strncasecmp`s equal over 8 characters.
pub(crate) fn texture_number(table: &[([u8; 8], i16)], name: &[u8]) -> Option<usize> {
    if name.first() == Some(&b'-') {
        return Some(0);
    }
    let same = |t: &[u8; 8]| {
        for (k, &a) in t.iter().enumerate() {
            if !a.eq_ignore_ascii_case(&name.get(k).copied().unwrap_or(0)) {
                return false;
            }
            if a == 0 {
                return true;
            }
        }
        true
    };
    table.iter().position(|(t, _)| same(t))
}

/// What wire 30's constructor admits of the game mode and the texture table
/// (ruling R3): registered or retail ([`Wire30Stop::GameMode`] otherwise); every
/// texture of the mode's switch list (`P_InitSwitchList` calls
/// `R_TextureNumForName`, which stops the game for a missing name, p_switch.c:144-145,
/// r_data.c:718-728) and every sidedef texture of the map (`P_LoadSideDefs`,
/// p_setup.c:456-458) named in the table ([`Wire30Stop::UnknownTexture`]).
pub(crate) fn admit_mode(
    mode: GameMode,
    table: &[([u8; 8], i16)],
    map: &doom_map::Map,
) -> Result<(), Wire30Stop> {
    if !matches!(mode, GameMode::Registered | GameMode::Retail) {
        return Err(Wire30Stop::GameMode);
    }
    let missing = |name: &[u8]| texture_number(table, name).is_none();
    if switch_pairs(mode).flatten().any(|name| missing(name))
        || map
            .sidedefs()
            .iter()
            .any(|s| s.textures.iter().any(|t| missing(t.as_bytes())))
    {
        return Err(Wire30Stop::UnknownTexture);
    }
    Ok(())
}

/// Whether `P_ChangeSwitchTexture` (p_switch.c:224-262) finds `line`'s front
/// side in the mode's `switchlist` (wire 30, ruling R3): some top, middle or
/// bottom texture number equals a kept entry's. A flip writes the pair's other
/// texture and a button's end writes back the pressed one, both in the list, so
/// whether a front side is found never changes in a level; the textures
/// themselves are not simulated (ruling D2). When it is found the switch sounds
/// and a reusable line starts its button; when not, neither happens.
pub(crate) fn switch_found(world: &StaticWorld, line: u16) -> Result<bool, SimError> {
    let (mode, table) = world
        .game_mode
        .zip(world.texture_heights.as_deref())
        .ok_or(MapSpawnError::Context)?;
    let map = world.map();
    let side = map
        .linedefs()
        .get(usize::from(line))
        .and_then(|l| l.sides[0])
        .ok_or(GeometryError::InvalidReference)?;
    let front = map.sidedefs()[usize::from(side)]
        .textures
        .map(|t| texture_number(table, t.as_bytes()));
    Ok(switch_pairs(mode).flatten().any(|name| {
        let n = texture_number(table, name);
        n.is_some() && front.contains(&n)
    }))
}

/// How the original would have run a wire-30 special.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineTrigger {
    /// `P_CrossSpecialLine` (p_spec.c:492-950).
    Cross,
    /// `P_UseSpecialLine` from the front side (p_switch.c:276-653).
    Use,
    /// `P_ShootSpecialLine` (p_spec.c:959-1000).
    Shoot,
}

/// Wire 30, temporary (M7a phase 2, pull request 2, step 1): a line special whose
/// behaviour is not built yet would run this tic, which is refused with the state
/// of the tic before kept. Families leave one at a time: the crushers 73 and 77
/// and the crushing floor 56 (step 2), the stop lines 74 and 89 (step 3), the
/// doors 3, 75, 29 and 61 (step 4), the plats 10, 21, 14 and 87 (step 5), the
/// floors 19, 102, 37, 30, 58 and 59 (step 6), the lights 13 and 104, the gun
/// line 24 and the -1 line (step 7).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Wire30Pending {
    /// The line's runtime special.
    pub special: i16,
    /// The call that would have run it.
    pub trigger: LineTrigger,
}

/// The walk-over specials wire 30 adds (p_spec.c:539-949), the -1 line included
/// (`maplinedef_t.special` is `short`, doomdata.h:89).
const WALK: [i16; 17] = [
    -1, 3, 10, 13, 19, 30, 37, 56, 58, 59, 73, 74, 75, 77, 87, 89, 104,
];
/// The specials built so far, whatever their trigger: the crushers 73 and 77,
/// the crushing floor 56 and the stop lines 74 and 89 (steps 2 and 3), the doors
/// 3, 75, 29 and 61 (step 4), the plats 10, 21, 14 and 87 (step 5), the floors
/// 19, 102, 37, 30, 58 and 59 (step 6).
const BUILT: [i16; 19] = [
    3, 10, 14, 19, 21, 29, 30, 37, 56, 58, 59, 61, 73, 74, 75, 77, 87, 89, 102,
];
/// The switch specials wire 30 adds (p_switch.c:323-652), and the -1 line, whose
/// front-side use finds no case and returns true.
const SWITCH: [i16; 6] = [-1, 14, 21, 29, 61, 102];
/// The gun line 24 (p_spec.c:982-986) and the -1 line, which has no case there.
const GUN: [i16; 2] = [-1, 24];

/// Whether wire 30's load rules admit `special` beside wire 29's (the 23 specials
/// of the M7a investigation §4).
pub(crate) fn admitted(special: i16) -> bool {
    WALK.contains(&special) || SWITCH.contains(&special) || GUN.contains(&special)
}

/// The temporary refusal of a wire-30 special run by `trigger`; `Ok` for every
/// special the original's call has no new case for. A monster crossing reaches the
/// switch only for 10 among these (p_spec.c:520-534); a monster's use and shot
/// stop before it (p_switch.c:301-319, p_spec.c:966-978), so callers pass only
/// the crossings, uses and shots of a player and a monster's crossing of 10.
pub(crate) fn pending(special: i16, trigger: LineTrigger) -> Result<(), Wire30Pending> {
    let list: &[i16] = match trigger {
        LineTrigger::Cross => &WALK,
        LineTrigger::Use => &SWITCH,
        LineTrigger::Shoot => &GUN,
    };
    if list.contains(&special) && !BUILT.contains(&special) {
        Err(Wire30Pending { special, trigger })
    } else {
        Ok(())
    }
}

/// Wire 30: a tic the original cannot be followed through (ruling K6) or whose
/// result depends on state the simulation does not hold (ruling D2); the tic is
/// refused with the state of the tic before kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wire30Stop {
    /// A `lowerAndChange` floor that found no model sector ends its move and
    /// `T_MoveFloor` reads `newspecial`, which `EV_DoFloor` never wrote
    /// (p_floor.c:241-243, 403-438; Q-p_floor-242b).
    NoModel,
    /// `lowerAndChange`'s model search, whose bound is the line count of the last
    /// sector it tested (Q-p_floor-411), would read past the end of
    /// `P_GroupLines`' buffer (p_floor.c:411-436, p_setup.c:536-547).
    LineBuffer,
    /// A `raiseToTexture` sector's two-sided line carries a bottom texture of the
    /// switch list whose pair has another height: the destination depends on
    /// whether a switch was pressed (p_floor.c:383-391, p_switch.c:224-262),
    /// which the simulation does not hold (ruling D2).
    SwitchTexture,
    /// A bottom texture that names no texture of the table, which
    /// `R_TextureNumForName` refuses at load (r_data.c:716-728); at construction,
    /// a sidedef texture or a texture of the game mode's switch list missing from
    /// the table (`P_LoadSideDefs`, `P_InitSwitchList`).
    UnknownTexture,
    /// At construction: a game mode wire 30 does not admit (shareware,
    /// commercial or indetermined; ruling R3).
    GameMode,
}

/// The DSIM46 `map.texture_heights` bytes: per texture its name and its height
/// (i16, little-endian).
pub(crate) fn texture_bytes(table: &[([u8; 8], i16)]) -> Vec<u8> {
    table
        .iter()
        .flat_map(|(name, height)| name.iter().copied().chain(height.to_le_bytes()))
        .collect()
}

/// A rule of wire 30 changed as the altered genuine engine of the same name
/// changes the C (`tools/reference/e2_goldens.py` `VARIANTS`), for the
/// planted-fault tests of `wire30_genuine_tests`. Only a test can plant one
/// ([`with_fault`]); outside `cfg(test)` [`planted`] is always false.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fault {
    /// `slime5`: sector special 5 damages 5 (p_spec.c:1026).
    Slime5,
    /// `slow73`: the slow crusher does not slow on a crushed step
    /// (p_ceilng.c:154).
    Slow73,
    /// `fast77`: the fast crusher slows to 1/8 too (p_ceilng.c:151).
    Fast77,
    /// `stop74`: a fast-crusher line does not restart stopped ceilings
    /// (p_ceilng.c:186).
    Stop74,
    /// `crush56`: the undo of a rising floor's last step does not crush
    /// (p_floor.c:104).
    Crush56,
    /// `drpun`: a player's DR use does not write `direction` (p_doors.c:433).
    Drpun,
    /// `close3`: a crushed close door goes back up (p_doors.c:156).
    Close3,
    /// `close75`: a close door at its top is removed (p_doors.c:187).
    Close75,
    /// `sw29`: S1 29 changes its switch whatever `EV_DoDoor` returned
    /// (p_switch.c:403).
    Sw29,
    /// `plat10`: special 10 is not in the non-player list (p_spec.c:528).
    Plat10,
    /// `plat14`: `raiseAndChange` keeps the sector's own flat (p_plats.c:199).
    Plat14,
    /// `perpdraw`: the perpetual plat's first status is inverted
    /// (p_plats.c:246).
    Perpdraw,
    /// `stopany`: `EV_StopPlat` stops perpetual plats only (p_plats.c:280).
    Stopany,
    /// `lower19`: `lowerFloor` aims at the lowest neighbouring floor
    /// (p_floor.c:295).
    Lower19,
    /// `tex0`: `raiseToTexture` skips texture 0 (p_floor.c:385, 391).
    Tex0,
    /// `lacbreak`: `lowerAndChange` does not stop at a match on the line's back
    /// side (p_floor.c:423).
    Lacbreak,
    /// `copy59`: 59 keeps the sector's own special (p_floor.c:369).
    Copy59,
    /// `lacbound`: `lowerAndChange`'s search is bounded by the tagged sector's
    /// own line count (p_floor.c:411).
    Lacbound,
    /// `maxint30`: `raiseToTexture`'s `minsize` starts at 64 units, not `MAXINT`
    /// (p_floor.c:374).
    Maxint30,
    /// `side1`: `raiseToTexture` reads side 0 in place of side 1
    /// (p_floor.c:390).
    Side1,
    /// `swmode`: `P_InitSwitchList` tests `gamemode == retail` in place of
    /// `registered` (p_switch.c:115).
    Swmode,
}
#[cfg(test)]
thread_local! {
    static FAULT: std::cell::Cell<Option<Fault>> = const { std::cell::Cell::new(None) };
}
/// Whether a test planted `fault` on this thread (never outside `cfg(test)`).
pub(crate) fn planted(fault: Fault) -> bool {
    #[cfg(test)]
    {
        FAULT.with(|f| f.get() == Some(fault))
    }
    #[cfg(not(test))]
    {
        let _ = fault;
        false
    }
}
/// Runs `f` with `fault` planted on this thread.
#[cfg(test)]
pub(crate) fn with_fault<R>(fault: Fault, f: impl FnOnce() -> R) -> R {
    FAULT.with(|c| c.set(Some(fault)));
    let result = f();
    FAULT.with(|c| c.set(None));
    result
}
