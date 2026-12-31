//! Wire 30 (`PlayerMonstersEpisode2V1`, DSIM46): the Episode 2 line specials and
//! movers on top of wire 29 (M7a investigation §4, §6.3; rulings K2, K6 and K8).
//!
//! The profile, the DSIM46 schema, the load admission of the 23 line specials
//! and their behaviour; a tic the original cannot be followed through refuses
//! with a [`Wire30Stop`] (ruling K6). `map.texture_heights`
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
    let sides = map.sidedefs().iter().flat_map(|s| &s.textures);
    if texture_missing(mode, table, sides.map(|t| &t.as_bytes()[..])) {
        return Err(Wire30Stop::UnknownTexture);
    }
    Ok(())
}

/// Whether a name `R_TextureNumForName` would stop the game for is missing from
/// the table (r_data.c:718-728): a texture of the mode's switch list
/// (`P_InitSwitchList`, p_switch.c:144-145) or one of `sides`, the sidedef
/// textures (`P_LoadSideDefs`, p_setup.c:456-458). [`admit_mode`] and the DSIM46
/// reader apply it.
pub(crate) fn texture_missing<'a>(
    mode: GameMode,
    table: &[([u8; 8], i16)],
    mut sides: impl Iterator<Item = &'a [u8]>,
) -> bool {
    let missing = |name: &[u8]| texture_number(table, name).is_none();
    switch_pairs(mode).flatten().any(|name| missing(name)) || sides.any(missing)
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

/// The 23 line specials wire 30 admits beside wire 29's (M7a investigation §4):
/// the walk-over, switch and gun specials of p_spec.c:539-949, p_switch.c:323-652
/// and p_spec.c:982-986, and the -1 line (`maplinedef_t.special` is `short`,
/// doomdata.h:89), which no call has a case for.
const ADMITTED: [i16; 23] = [
    -1, 3, 10, 13, 14, 19, 21, 24, 29, 30, 37, 56, 58, 59, 61, 73, 74, 75, 77, 87, 89, 102, 104,
];

/// Whether wire 30's load rules admit `special` beside wire 29's.
pub(crate) fn admitted(special: i16) -> bool {
    ADMITTED.contains(&special)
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

/// Wire 30: the player-body preflight admits every moving `MT_BLOOD`, whatever
/// spawned it. Two sites spawn blood: `P_SpawnBlood` gives it `momz` only
/// (p_mobj.c:848-849); `PIT_ChangeSector`'s crush blood gets two draws an axis
/// of at most 255 << 12 (p_map.c:1303-1308) and keeps them wherever its first
/// move succeeds: after a crush that kills a player (whose body loses
/// `MF_SOLID` at once, p_inter.c:705), since every other shootable thing is
/// solid and blocks it (p_map.c:258-342). `P_XYMovement` then flies it like any
/// thing, crossings included (p_spec.c:506-534, no missile).
pub(crate) fn moving_blood(
    policy: crate::OriginalExecutionProfile,
    ty: crate::ActorTypeId,
) -> bool {
    policy.has_lines() && ty.0 == crate::identity::OriginalActorType::MT_BLOOD.ordinal()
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
/// planted-fault tests of `episode2_items_genuine_tests`. Only a test can plant one
/// ([`with_fault`]); outside `cfg(test)` [`planted`] is always false.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fault {
    /// `slime5`: sector special 5 damages 5 (p_spec.c:1026).
    Slime5,
    /// `slow73`: the slow crusher does not slow on a crushed step
    /// (p_ceilng.c:154).
    Slow73,
    /// `fast77`: the fast crusher slows to 1/8 too (p_ceilng.c:152).
    Fast77,
    /// `stop74`: a fast-crusher line does not restart stopped ceilings
    /// (p_ceilng.c:187).
    Stop74,
    /// `crush56`: the undo of a rising floor's last step does not crush
    /// (p_floor.c:105).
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
    /// `lights104`: `EV_TurnTagLightsOff` takes the brightest neighbour
    /// (p_lights.c:258).
    Lights104,
    /// `gun24`: the G1 24 line is neither switched nor cleared (p_spec.c:985).
    Gun24,
    /// `minus1`: `PTR_UseTraverse` treats a negative special as none
    /// (p_map.c:1099).
    Minus1,
    /// `spechit1`: `PIT_CheckLine` adds only a positive special to `spechit`
    /// (p_map.c:240).
    Spechit1,
    /// `bloodx`: `P_CrossSpecialLine` returns for `MT_BLOOD` as for a missile
    /// (p_spec.c:508).
    Bloodx,
    /// `ownsec`: `P_ChangeSector` clips only the things whose centre is in the
    /// sector (p_map.c:1257-1334).
    Ownsec,
    /// `undo77`: a lowering ceiling's last step is undone without crushing
    /// (p_floor.c:144).
    Undo77,
    /// `flag9`: `PIT_CheckLine` treats linedef flag bit 9 as `ML_BLOCKING`
    /// (p_map.c:216).
    #[cfg(test)]
    Flag9,
    /// `slot1`: `P_StartButton`'s free-slot search starts at 1 (p_switch.c:176).
    #[cfg(test)]
    Slot1,
    /// `landfit`: `EV_Teleport` skips a landing taller than its sector
    /// (p_telept.c:96).
    #[cfg(test)]
    Landfit,
    /// `plat14up`: a blocked `raiseAndChange` plat keeps going up
    /// (p_plats.c:73).
    #[cfg(test)]
    Plat14up,
    /// `upabs`: `T_MoveCeiling`'s up path moves at the speed's magnitude
    /// (p_ceilng.c:64).
    #[cfg(test)]
    Upabs,
    /// Wire 31, `plasflash`: `A_FirePlasma` without the flash draw (p_pspr.c:586).
    #[cfg(test)]
    Plasflash,
    /// `plasdmg`: `MT_PLASMA` damage 4 (info.c:2012).
    #[cfg(test)]
    Plasdmg,
    /// `plasfirst`: `P_CheckAmmo` never chooses the plasma rifle (p_pspr.c:187).
    #[cfg(test)]
    Plasfirst,
    /// `key6`: key 6 ignored (p_user.c:314).
    #[cfg(test)]
    Key6,
    /// `cellclip`: a cell clip of 10 (p_inter.c:59).
    #[cfg(test)]
    Cellclip,
    /// `celldbl`: Nightmare does not double `P_GiveAmmo` (p_inter.c:96).
    #[cfg(test)]
    Celldbl,
    /// `babydbl`: skill 0 does not double `P_GiveAmmo` (p_inter.c:95).
    #[cfg(test)]
    Babydbl,
    /// `nodown`: `P_CheckAmmo` does not set the down state (p_pspr.c:235).
    #[cfg(test)]
    Nodown,
    /// `cellsw`: `P_GiveAmmo`'s cell switch from the fist only (p_inter.c:142).
    #[cfg(test)]
    Cellsw,
    /// `packcell`: the backpack gives no cells (p_inter.c:597).
    #[cfg(test)]
    Packcell,
    /// `gaveammo`: `P_GiveWeapon` refuses a weapon already owned whatever
    /// ammunition it gave (p_inter.c:219).
    #[cfg(test)]
    Gaveammo,
    /// `skulldoor`: the blue lock tests the card twice, not the skull
    /// (p_doors.c:376).
    #[cfg(test)]
    Skulldoor,
    /// `skull27`: the yellow lock likewise (p_doors.c:390).
    #[cfg(test)]
    Skull27,
    /// `skull28`: the red lock likewise (p_doors.c:403).
    #[cfg(test)]
    Skull28,
    /// `heldskull`: a blue or red skull already held assigns its message
    /// (p_inter.c:446, 462).
    #[cfg(test)]
    Heldskull,
    /// `berserkx`: the berserk punch multiplies by 2 (p_pspr.c:479).
    #[cfg(test)]
    Berserkx,
    /// `inv1000`: invulnerability ignores damage below 1 only (p_inter.c:847).
    #[cfg(test)]
    Inv1000,
    /// `invblink`: the invulnerability colour map blinks from `4*16` (p_user.c:365).
    #[cfg(test)]
    Invblink,
    /// `strtoggle`: key 1 ignores strength (p_user.c:293).
    #[cfg(test)]
    Strtoggle,
    /// `berfist`: berserk makes the fist pending when it is ready (p_inter.c:499).
    #[cfg(test)]
    Berfist,
    /// `bermid`: berserk leaves a weapon change under way alone (p_inter.c:499).
    #[cfg(test)]
    Bermid,
    /// `invthrust`: an invulnerable player is not pushed (p_inter.c:806).
    #[cfg(test)]
    Invthrust,
    /// `deadstr`: strength counts up while dead (p_user.c:187).
    #[cfg(test)]
    Deadstr,
    /// `deadmap`: a dead player's colour map is cleared (p_user.c:187).
    #[cfg(test)]
    Deadmap,
    /// `spawnceil`: `P_SpawnMapThing` ignores `MF_SPAWNCEILING` (p_mobj.c:779-780).
    #[cfg(test)]
    Spawnceil,
    /// `hangfloor`: `P_ThingHeightClip` puts every thing on its floor
    /// (p_map.c:542).
    #[cfg(test)]
    Hangfloor,
    /// `soulnull`: `S_SKULL_DIE6` loops instead of ending in `S_NULL`
    /// (info.c:736).
    #[cfg(test)]
    Soulnull,
    /// `zbelow`: `P_ZMovement` never runs for a thing below its floor
    /// (p_mobj.c:428).
    #[cfg(test)]
    Zbelow,
    /// `nopush`: `P_ThingHeightClip` never pushes a thing off the floor down
    /// (p_map.c:550).
    #[cfg(test)]
    Nopush,
    /// `spawnfit`: a ceiling spawn is kept above the floor (p_mobj.c:525).
    #[cfg(test)]
    Spawnfit,
    /// `misspass`: a missile passes every thing that is not shootable
    /// (p_map.c:319).
    #[cfg(test)]
    Misspass,
    /// `solidpass`: `PIT_CheckThing` lets a mover pass every solid thing
    /// (p_map.c:342).
    #[cfg(test)]
    Solidpass,
    /// `twitch`: `S_BLOODYTWITCH2` lasts 14 tics (info.c:1025).
    #[cfg(test)]
    Twitch,
    /// `plat20up`: a blocked `raiseToNearestAndChange` plat keeps going up
    /// (p_plats.c:73).
    #[cfg(test)]
    Plat20up,
    /// `diedrifle`: the `Died` event names `S_PISTOLDOWN` for the plasma rifle
    /// (the port before the review fix; P_DropWeapon, p_pspr.c:265-270, its
    /// P_SetPsprite call 267-269).
    #[cfg(test)]
    Diedrifle,
    /// `plasdown`: the plasma rifle's downstate is the pistol's (d_items.c:98).
    #[cfg(test)]
    Plasdown,
    /// `deadcmap`: a dead player's think lights the visor's colour map
    /// (p_user.c:371-381 run after P_DeathThink's P_MovePsprites, 187).
    #[cfg(test)]
    Deadcmap,
    /// `chgdown`: `P_DropWeapon` lowers the pending weapon of a change under
    /// way (p_pspr.c:269 reads `readyweapon`).
    #[cfg(test)]
    Chgdown,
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
