//! The Lost Soul's charge: the `MF_SKULLFLY` paths of `P_XYMovement`,
//! `PIT_CheckThing`, `P_ZMovement`, `P_ThingHeightClip` and `P_DamageMobj`
//! (docs/M7A_REFERENCE_INVESTIGATION.md explains the evidence). `A_SkullAttack`
//! (p_enemy.c:1419-1442) alone sets the flag, and only the Episode 2 monster
//! policy builds the Lost Soul, so every other policy never reaches these
//! paths.
use crate::actor::Actor;
#[cfg(test)]
use crate::floating::{Fault, planted};
use crate::lifecycle::{ActorAccess, LifeHost};
use crate::movement::ActorMoveAttempt;
use crate::multisector::VerticalEvent;
use crate::original_player::{MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID};
use crate::world_pickups::MF_SPECIAL;
use crate::{ActorId, DamageRequest, Fixed, SimError, combat};

/// Whether `actor` is charging (`MF_SKULLFLY`).
#[inline(always)]
pub(crate) fn charging(actor: &Actor) -> bool {
    actor.life.is_some_and(|l| l.flags & MF_SKULLFLY != 0)
}

/// The thing a charging mover slams at `attempt.target`: `PIT_CheckThing`'s
/// first thing, in the iterator's order, with `MF_SOLID`, `MF_SPECIAL` or
/// `MF_SHOOTABLE` whose box overlaps the mover's there, the mover itself
/// excluded (p_map.c:252-287). Every thing the iterator reaches before the one
/// that stops a move is in `attempt.actors`, and that one has `MF_SOLID`.
pub(crate) fn slam_victim(
    id: ActorId,
    actor: &Actor,
    attempt: &ActorMoveAttempt,
    get: impl Fn(ActorId) -> Option<Actor>,
) -> Option<ActorId> {
    let target = attempt.target;
    attempt.actors.iter().copied().find(|&candidate| {
        if candidate == id {
            return false;
        }
        let Some(thing) = get(candidate) else {
            return false;
        };
        let flags = thing.life.map_or(0, |l| l.flags);
        if flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return false;
        }
        // `pickup`: only a shootable thing is slammed (p_map.c:275).
        #[cfg(test)]
        if planted(Fault::Pickup) && flags & MF_SHOOTABLE == 0 {
            return false;
        }
        let blockdist = i64::from(thing.spec.radius.bits()) + i64::from(actor.spec.radius.bits());
        (i64::from(thing.spec.position[0].bits()) - i64::from(target[0].bits())).abs() < blockdist
            && (i64::from(thing.spec.position[1].bits()) - i64::from(target[1].bits())).abs()
                < blockdist
    })
}

/// The slam (p_map.c:274-287): `((P_Random()%8)+1)*damage` of the mover's type
/// to `victim` through `P_DamageMobj` with the mover as inflictor and source,
/// which returns at once for a thing without `MF_SHOOTABLE` (p_inter.c:787-788);
/// then, on the global `tmthing`, `MF_SKULLFLY` cleared, the three momenta
/// zeroed and the spawn state entered, whose `A_Look` runs at once (and the see
/// state's `A_Chase` if it finds a target). `tmthing` is the mover unless the
/// damage checked another thing's position (see [`last_checker`]): a victim
/// woken into its see state by the damage (p_inter.c:912-914) whose `A_Chase`
/// moves (p_enemy.c:716-722, 764-767) is stopped instead, and the mover keeps
/// its charge. The caller's move then fails.
pub(crate) fn slam<A: ActorAccess>(
    h: &mut LifeHost<'_, A>,
    id: ActorId,
    victim: ActorId,
) -> Result<(), SimError> {
    let life = h
        .access
        .get(id)
        .and_then(|a| a.life)
        .ok_or(crate::CombatError::Reference)?;
    let info = h
        .registry
        .actor_type(life.actor_type)
        .ok_or(crate::MonsterError::Definition)?;
    let (unit, spawn) = (info.damage(), info.states()[0]);
    let draw = crate::monsters::draw(h, id, SLAM_DAMAGE_DRAW);
    #[cfg(test)]
    let choices = if planted(Fault::Slamdmg) { 7 } else { 8 };
    #[cfg(not(test))]
    let choices = 8;
    let amount = (i32::from(draw) % choices + 1) * unit;
    let shootable = h
        .access
        .get(victim)
        .and_then(|a| a.life)
        .is_some_and(|l| l.flags & MF_SHOOTABLE != 0);
    let mark = h.events.len();
    if shootable {
        let plan = combat::DamagePlan::current_original(
            h,
            DamageRequest {
                target: victim,
                inflictor: Some(id),
                source: Some(id),
                amount,
            },
        )?;
        h.access.reserve(plan.spawn_count())?;
        h.apply_damage(plan);
        if h.sight_failed() {
            return Ok(());
        }
    }
    let checker = last_checker(&h.events[mark..]).unwrap_or(id);
    // `slamself`: the epilogue acts on the mover (p_map.c:281-284).
    #[cfg(test)]
    let checker = if planted(Fault::Slamself) {
        id
    } else {
        checker
    };
    #[cfg(test)]
    if planted(Fault::Nolook) {
        let a = h
            .access
            .get_mut(checker)
            .ok_or(crate::CombatError::Reference)?;
        if let Some(life) = a.life.as_mut() {
            life.flags &= !MF_SKULLFLY;
        }
        a.spec.momentum = [Fixed::ZERO; 2];
        a.momz = Fixed::ZERO;
        return Ok(());
    }
    if checker == id {
        return stop(h, id, spawn);
    }
    stop_other(h, checker)
}

/// The thing the last position check in `events` was made for: `tmthing`,
/// which every `P_CheckPosition` (p_map.c:388) and `P_TeleportMove` (130) sets
/// and nothing else changes. Every `P_Move` records its check
/// ([`crate::Event::SectorMovement`], refused or not); a teleport records the
/// `P_TeleportMove` it made after that check, taken or refused by its stomp
/// (p_telept.c:103, p_map.c:101-103). None when no position was checked.
pub(crate) fn last_checker(events: &[crate::Event]) -> Option<ActorId> {
    last_check(events).map(|(actor, _)| actor)
}

/// The last position check in `events` (see [`last_checker`]): the thing and
/// the event that records it.
pub(crate) fn last_check(events: &[crate::Event]) -> Option<(ActorId, &crate::Event)> {
    use crate::{Event, MoverEvent};
    events.iter().rev().find_map(|event| match event {
        Event::SectorMovement { actor, .. }
        | Event::Mover(MoverEvent::Teleported { actor, .. })
        | Event::Mover(MoverEvent::TeleportNotTaken {
            actor, reason: 2, ..
        }) => Some((*actor, event)),
        _ => None,
    })
}

/// The slam's epilogue on `checker`, a thing other than the mover the damage
/// checked last (p_map.c:281-284): its own spawn state (`tmthing->info`).
#[cold]
#[inline(never)]
fn stop_other<A: ActorAccess>(h: &mut LifeHost<'_, A>, checker: ActorId) -> Result<(), SimError> {
    let ty = h
        .access
        .get(checker)
        .and_then(|a| a.life)
        .ok_or(crate::CombatError::Reference)?
        .actor_type;
    let spawn = h
        .registry
        .actor_type(ty)
        .ok_or(crate::MonsterError::Definition)?
        .states()[0];
    stop(h, checker, spawn)
}

/// `MF_SKULLFLY` cleared, `momx`, `momy` and `momz` zeroed and the spawn state
/// entered: after a slam (p_map.c:281-284) and when a charging thing starts its
/// turn with no horizontal momentum (p_mobj.c:122-131), its move blocked by a
/// wall in its last turn, or its momentum zeroed by a hit or a teleport.
pub(crate) fn stop<A: ActorAccess>(
    h: &mut LifeHost<'_, A>,
    id: ActorId,
    spawn: crate::StateId,
) -> Result<(), SimError> {
    let a = h.access.get_mut(id).ok_or(crate::CombatError::Reference)?;
    let life = a.life.as_mut().ok_or(crate::MonsterError::Definition)?;
    life.flags &= !MF_SKULLFLY;
    a.spec.momentum = [Fixed::ZERO; 2];
    a.momz = Fixed::ZERO;
    h.enter(id, spawn);
    Ok(())
}

/// `P_ZMovement` of a charging thing (p_mobj.c:246-345): the float rule does
/// not run (267), and at the floor its `momz` is negated before the floor
/// zeroes a negative one (291-305), so it bounces; at the ceiling a positive
/// `momz` is zeroed and then negated (331-340), so it slides along it.
pub(crate) fn move_z(actor: &mut Actor) -> Option<VerticalEvent> {
    if actor.z == actor.floor && actor.momz == Fixed::ZERO {
        return None;
    }
    let before = [actor.z, actor.momz];
    let mut event = VerticalEvent {
        before,
        after: before,
        constraints: [actor.floor, actor.ceiling],
        floor_contact: false,
        ceiling_contact: false,
        gravity_applied: false,
    };
    actor.z = actor.z + actor.momz;
    if actor.z <= actor.floor {
        event.floor_contact = true;
        #[cfg(test)]
        let bounce = !planted(Fault::Bounce);
        #[cfg(not(test))]
        let bounce = true;
        if bounce {
            actor.momz = -actor.momz;
        }
        if actor.momz < Fixed::ZERO {
            actor.momz = Fixed::ZERO;
        }
        actor.z = actor.floor;
    } else if actor.gravity == crate::Gravity::Normal {
        event.gravity_applied = true;
        actor.momz = if actor.momz == Fixed::ZERO {
            -Fixed::from_map_units(2)
        } else {
            actor.momz - Fixed::ONE
        };
    }
    if actor.z + actor.spec.height > actor.ceiling {
        event.ceiling_contact = true;
        #[cfg(not(test))]
        if actor.momz > Fixed::ZERO {
            actor.momz = Fixed::ZERO;
        }
        actor.z = actor.ceiling - actor.spec.height;
        #[cfg(test)]
        if !planted(Fault::Ceil) && actor.momz > Fixed::ZERO {
            actor.momz = Fixed::ZERO;
        }
        actor.momz = -actor.momz;
    }
    event.after = [actor.z, actor.momz];
    Some(event)
}

/// The `kind` of the slam's damage draw in the monster observation.
const SLAM_DAMAGE_DRAW: u8 = 4;
