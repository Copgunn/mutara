//! Floating monsters: the `MF_FLOAT` paths of `P_Move`, `P_TryMove` and
//! `P_ZMovement` (docs/M7A_REFERENCE_INVESTIGATION.md explains the evidence).
//! Only the Episode 2 monster policy admits a type with `MF_FLOAT` (the
//! Cacodemon and the Lost Soul, info.c:1494, 1598), so every other policy
//! never reaches these paths.
use crate::Fixed;
use crate::actor::Actor;
use crate::multisector::{self, VerticalEvent};
use crate::original_player::{MF_FLOAT, MF_SKULLFLY};

/// `MF_INFLOAT` (p_mobj.h): set by `P_Move`'s float branch, cleared by its next
/// successful move (p_enemy.c:306, 328).
pub(crate) const MF_INFLOAT: u32 = 0x200000;
/// `FLOATSPEED` (p_local.h): 4 units.
pub(crate) const FLOATSPEED: Fixed = Fixed::from_bits(4 << 16);

/// Whether `actor` has `MF_FLOAT`.
#[inline]
pub(crate) fn floats(actor: &Actor) -> bool {
    actor.life.is_some_and(|l| l.flags & MF_FLOAT != 0)
}

/// `P_Move`'s float branch (p_enemy.c:298-307): after `P_TryMove` failed with
/// `floatok` set, a floater moves `FLOATSPEED` toward the destination's
/// `tmfloorz` (up if below it, else down), gains `MF_INFLOAT` and the move
/// counts as made.
pub(crate) fn float_branch(actor: &mut Actor, tmfloorz: Fixed) {
    #[cfg(test)]
    let (up, down) = (
        if planted(Fault::Stepfloat) {
            FLOATSPEED + FLOATSPEED
        } else {
            FLOATSPEED
        },
        if planted(Fault::Ceilfloat) {
            FLOATSPEED + FLOATSPEED
        } else {
            FLOATSPEED
        },
    );
    #[cfg(not(test))]
    let (up, down) = (FLOATSPEED, FLOATSPEED);
    #[cfg(test)]
    let tmfloorz = if planted(Fault::Floatlow) {
        Fixed::from_bits(i32::MIN)
    } else {
        tmfloorz
    };
    actor.z = if actor.z < tmfloorz {
        actor.z + up
    } else {
        actor.z - down
    };
    #[cfg(test)]
    if planted(Fault::Infset) {
        return;
    }
    if let Some(life) = actor.life.as_mut() {
        life.flags |= MF_INFLOAT;
    }
}

/// `P_ZMovement` of a floater (p_mobj.c:246-345): [`multisector::move_z`] with
/// the float rule between the momentum step and the clips (p_mobj.c:263-279).
/// With a target and neither `MF_SKULLFLY` nor `MF_INFLOAT`, the floater moves
/// `FLOATSPEED` down if its target's middle height (`target->z + (height>>1)`,
/// with the floater's own height) is below it by more than a third of their
/// `P_AproxDistance`, or up if above it by more than that. `target` is the
/// target's position and `z`, read by the caller.
pub(crate) fn move_z(
    actor: &mut Actor,
    target: Option<([Fixed; 2], Fixed)>,
) -> Option<VerticalEvent> {
    if crate::skull::charging(actor) {
        return crate::skull::move_z(actor);
    }
    multisector::move_z_with(actor, |mo| {
        let Some((position, z)) = target else {
            return;
        };
        if !reads_target(mo.life.map_or(0, |l| l.flags)) {
            return;
        }
        let p = mo.spec.position;
        let dist = crate::movement::approx_distance([p[0] - position[0], p[1] - position[1]]);
        let delta = z + Fixed::from_bits(mo.spec.height.bits() >> 1) - mo.z;
        #[cfg(test)]
        let down = if planted(Fault::Floatdist) {
            dist < -(delta + delta)
        } else {
            dist < -(delta + delta + delta)
        };
        #[cfg(not(test))]
        let down = dist < -(delta + delta + delta);
        if delta < Fixed::ZERO && down {
            mo.z = mo.z - FLOATSPEED;
        } else if delta > Fixed::ZERO && dist < delta + delta + delta {
            #[cfg(test)]
            if planted(Fault::Floatup) {
                mo.z = mo.z + Fixed::from_bits(FLOATSPEED.bits() / 2);
                return;
            }
            mo.z = mo.z + FLOATSPEED;
        }
    })
}

/// Whether the float rule, given a target, reads it with these flags: neither
/// `MF_SKULLFLY` nor `MF_INFLOAT` (p_mobj.c:267-268).
#[inline]
pub(crate) fn reads_target(flags: u32) -> bool {
    #[cfg(test)]
    if planted(Fault::Floatgate) {
        return flags & MF_SKULLFLY == 0;
    }
    flags & (MF_SKULLFLY | MF_INFLOAT) == 0
}

/// The vertical invariant's case for a floater at a tic boundary: its top at
/// most `FLOATSPEED` past its ceiling, at any height, or its `z` within
/// `FLOATSPEED` of its floor. A move that succeeds leaves a floater's `z` as it
/// was, up to 24 units below its new floor with its top under its new ceiling
/// (p_map.c:462-478, p_enemy.c:332-333); a lowering ceiling presses a floater off
/// its floor to `ceilingz - height`, below its floor when the gap is lower than
/// its height (`P_ThingHeightClip`, p_map.c:543-552), and its own `P_ZMovement`
/// puts it back there after the floor clip (p_mobj.c:283-317, 328-335); a floor
/// or ceiling that moves after the floater's turn leaves it below its floor
/// with its top under its ceiling; and the float branch moves a floater
/// `FLOATSPEED` up or down from any of these after a failed move
/// (p_enemy.c:298-307), past its ceiling when it was pressed or crushed on its
/// floor. Below its floor the C's depth depends on the plane heights at the
/// press, which the state does not hold, so no depth bound is checked.
pub(crate) fn vertical_case(actor: &Actor) -> bool {
    use crate::identity::OriginalActorType as T;
    let floater = actor.life.is_some_and(|l| {
        l.actor_type.0 == T::MT_HEAD.ordinal() || l.actor_type.0 == T::MT_SKULL.ordinal()
    });
    floater
        && (actor.z + actor.spec.height <= actor.ceiling + FLOATSPEED
            || (actor.floor - FLOATSPEED <= actor.z && actor.z <= actor.floor + FLOATSPEED))
}

/// Faults a test plants in the floating paths, each the Rust side of one
/// planted fault of the genuine engine (tools/reference/wire32_goldens.py).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fault {
    /// p_enemy.c:302 rises 8 units.
    Stepfloat,
    /// p_enemy.c:328 leaves `MF_INFLOAT` set.
    Inflt,
    /// p_enemy.c:304 lowers 8 units.
    Ceilfloat,
    /// p_enemy.c:332 puts every mover on its floor.
    Zsnap,
    /// p_mobj.c:275 lowers within twice the height difference.
    Floatdist,
    /// p_map.c:481 holds floaters at a dropoff.
    Dropfloat,
    /// p_mobj.c:278 raises 2 units.
    Floatup,
    /// p_mobj.c:204 applies friction above the floor.
    Airfrict,
    /// p_inter.c:677 keeps `MF_NOGRAVITY` on a killed Cacodemon.
    Cacograv,
    /// p_telept.c:106 keeps the thing's height.
    Teleflr,
    /// p_enemy.c:960 bites for `(P_Random()%8+1)*10`.
    Biteroll,
    /// g_game.c:1426 gives `MT_HEADSHOT` 15 units a tic when fast.
    Headfast,
    /// p_mobj.c:428 runs `P_ZMovement` for a floater resting on its floor.
    Floatrest,
    /// p_enemy.c:188 adds a height test to `P_CheckMeleeRange`.
    Biteheight,
    /// p_enemy.c:306 does not set `MF_INFLOAT`.
    Infset,
    /// p_enemy.c:307 goes on to the special lines after the float branch.
    Floatret,
    /// p_mobj.c:268 runs the float rule with `MF_INFLOAT` set.
    Floatgate,
    /// p_inter.c:675 keeps `MF_FLOAT` on a killed thing.
    Killfloat,
    /// p_enemy.c:957 does not face the target in `A_HeadAttack`.
    Headface,
    /// p_spec.c:512 lets `MT_HEADSHOT` cross special lines as a monster.
    Headline,
    /// p_mobj.c:176 explodes a missile against the sky.
    Headsky,
    /// p_enemy.c:301 always lowers in the float branch.
    Floatlow,
    /// p_mobj.c:264 runs the float rule without testing the target pointer:
    /// the C dereferences NULL, so the tic is refused.
    Nulltgt,
    /// p_map.c:277 rolls the slam's damage with `P_Random()%7`.
    Slamdmg,
    /// p_map.c:284 does not enter the spawn state after a slam.
    Nolook,
    /// p_mobj.c:128 keeps `momz` when a charge stops without momentum.
    Walmomz,
    /// p_map.c:275 slams only a thing with `MF_SHOOTABLE`.
    Pickup,
    /// p_mobj.c:292 does not negate `momz` at the floor.
    Bounce,
    /// p_mobj.c:331 does not zero a positive `momz` at the ceiling.
    Ceil,
    /// p_inter.c:795 keeps a charging thing's momentum when it is hit.
    Shotfly,
    /// info.c:736 loops `S_SKULL_DIE6` instead of ending in `S_NULL`.
    Soulnull,
    /// p_inter.c:677 clears `MF_NOGRAVITY` on a killed Lost Soul.
    Soulgrav,
    /// p_mobj.c:65 clears every `target` naming a thing removed at `S_NULL`.
    Soulswp,
    /// p_mobj.c:189 ends `P_XYMovement`'s loop at a blocked try of a thing
    /// that is neither a player nor a missile.
    Splitstop,
    /// p_inter.c:810 thrusts for the chainsaw too.
    Sawthrust,
    /// p_telept.c:125 keeps the horizontal momenta.
    Telemom,
    /// p_map.c:1269 does not crunch a dead Lost Soul to giblets.
    Gibskull,
    /// p_user.c:200 never turns a dead player toward his attacker.
    Deathturn,
    /// p_map.c:536 checks the clip's position with `MF_SKULLFLY` masked.
    Clipcheck,
    /// p_spec.c:582 does not clear the W1 plat line 10.
    Platkeep,
    /// p_map.c:536-539 store the thing's own sector's heights after a slam in
    /// the clip's check.
    Clipheights,
    /// p_maputl.c:529-534 read each `bnext` before the call.
    Iterkeep,
    /// p_map.c:279-284 run the slam's epilogue on the charging mover, not on
    /// the global `tmthing`.
    Slamself,
    /// p_map.c:536-539 store the thing's own sector's heights when the last
    /// position check was another thing's.
    Clipother,
    /// The line clears of the players phase's nested moves are not applied
    /// (p_spec.c:579-583 clears at once): a monster the player's damage woke
    /// leaves its W1 line set.
    PhaseClearsUnstaged,
    /// The line clears of a missile's turn are not applied (p_spec.c:579-583
    /// clears at once): a monster the missile's damage woke leaves its W1
    /// line set.
    MissileClearsUnstaged,
    /// p_local.h:51 makes `MAXRADIUS` 40: the thing search's margin
    /// (p_map.c:155-158, 420-423) and the sector block boxes (p_setup.c:560-572)
    /// widen by 40. No line search uses `MAXRADIUS`, and the blast window does
    /// not change (Q-p_map-1221).
    Maxradius,
    /// p_map.c:1175-1176 leave the Cyberdemon out of the blast's immunity.
    Immune,
    /// p_enemy.c:249-250 cap the Cyberdemon's missile distance at 100.
    Cybcap,
    /// p_enemy.c:971 returns from `A_CyberAttack` for a dead target.
    Cybdead,
    /// p_enemy.c:974 does not face the target in `A_CyberAttack`.
    Cybface,
    /// p_inter.c:706 cancels an exit requested earlier in the tic when the
    /// player dies.
    Deathexit,
    /// p_enemy.c:1641 names the Baron as episode 2's boss.
    Bossmap,
    /// p_enemy.c:1638 lets episode 2's rule run on any map.
    Bossany,
    /// p_enemy.c:1687 runs on with no live player.
    Bossalive,
    /// p_enemy.c:1627 reads the other episode's boss and map.
    Bossswap,
    /// p_enemy.c:1700 never finds another boss alive.
    Bossnone,
    /// p_enemy.c:1700 counts a boss with health above -10000 as alive.
    Bosscorpse,
    /// p_inter.c:321 leaves a berserk pack at full health.
    Bergive,
    /// p_inter.c:322 keeps a running strength counter.
    Berstr,
    /// p_inter.c:233 caps health above 100 down to 100.
    Berclamp,
    /// p_enemy.c:794-795 make no draws for a target with `MF_SHADOW`.
    Faceshadow,
    /// p_enemy.c:943 never bites a target with `MF_SHADOW`.
    Shadowmiss,
}
/// The `floatrest` fault: whether `actor`, a floater, runs `P_ZMovement` at
/// rest.
pub(crate) fn rests_moving(actor: &Actor) -> bool {
    #[cfg(test)]
    {
        planted(Fault::Floatrest) && floats(actor)
    }
    #[cfg(not(test))]
    {
        let _ = actor;
        false
    }
}
#[cfg(test)]
thread_local! {
    static FAULT: std::cell::Cell<Option<Fault>> = const { std::cell::Cell::new(None) };
}
/// Whether a test planted `fault` on this thread.
#[cfg(test)]
pub(crate) fn planted(fault: Fault) -> bool {
    FAULT.with(|f| f.get() == Some(fault))
}
/// Runs `f` with `fault` planted on this thread.
#[cfg(test)]
pub(crate) fn with_fault<R>(fault: Fault, f: impl FnOnce() -> R) -> R {
    FAULT.with(|c| c.set(Some(fault)));
    let result = f();
    FAULT.with(|c| c.set(None));
    result
}
