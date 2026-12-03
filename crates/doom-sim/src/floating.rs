//! Floating monsters: the `MF_FLOAT` paths of `P_Move`, `P_TryMove` and
//! `P_ZMovement` (docs/M7A_REFERENCE_INVESTIGATION.md explains the evidence).
//! Only the Episode 2 monster policy admits a type with `MF_FLOAT` (the
//! Cacodemon, built, and the Lost Soul, info.c:1494, 1598, whose map things
//! are refused at the load until it is built), so every other policy never
//! reaches these paths.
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

/// The vertical invariant's case for a floater at a tic boundary: a move that
/// succeeded can leave it up to 24 units below its new floor (`P_TryMove`'s step
/// test, p_map.c:477-478, with `z` kept, p_enemy.c:332-333), and the float
/// branch can raise it `FLOATSPEED` past its ceiling (p_enemy.c:301-302); its
/// next `P_ZMovement` clips both (p_mobj.c:283-317, 328-335). A floater off its floor is
/// also pressed down by a lowering ceiling to `ceilingz - height`, below its
/// floor if the gap is lower than its height (`P_ThingHeightClip`,
/// p_map.c:543-552), and its own `P_ZMovement` puts it back there after the
/// floor clip while the gap stays lower (p_mobj.c:283-335): below its floor
/// by any amount, its top under its ceiling.
pub(crate) fn vertical_case(actor: &Actor) -> bool {
    use crate::identity::OriginalActorType as T;
    let floater = actor.life.is_some_and(|l| {
        l.actor_type.0 == T::MT_HEAD.ordinal() || l.actor_type.0 == T::MT_SKULL.ordinal()
    });
    let top = actor.z + actor.spec.height;
    floater
        && ((actor.floor - Fixed::from_map_units(24) <= actor.z
            && top <= actor.ceiling + FLOATSPEED)
            || (actor.z < actor.floor && top <= actor.ceiling))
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
