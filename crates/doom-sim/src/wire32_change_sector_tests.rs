//! Wire 32: Rust-only tests of `P_ChangeSector`'s live walk, the one the
//! Episode 2 monster policy takes (`PlaneHost::change_sector_live`), against the
//! snapshot walk of the older policies, on the committed M3h8 rooms of
//! `planes_tests`. Without a slam no clip relinks a thing, so both walks visit
//! the same things in the same order (p_map.c:1330-1334, p_maputl.c:529-534):
//! a crunched dropped item keeps its `bnext` (p_maputl.c:368-384), and an item a
//! player's clip picks up is unlinked and not visited after (p_map.c:536). No
//! genuine engine runs here; the walk that a slam's relink leads along a new
//! cell is compared with the genuine engine by SOULNEST and SOULWCLP
//! (`episode2_items_genuine_tests`).
use super::tests::{setup, with_planes};
use super::*;
use crate::*;

fn units(v: i16) -> Fixed {
    Fixed::from_map_units(v)
}

/// Every live actor's record, in store order.
fn actors(s: &Simulation) -> Vec<(ActorId, Actor)> {
    s.actors
        .order()
        .filter_map(|id| s.actor(id).map(|a| (id, *a)))
        .collect()
}

/// `run` on `s` with the snapshot walk and on a copy of `s` with the live walk
/// (`world.episode` set, the walk's only switch): the events, the actors, the
/// sectors and the link order of both, which must be equal; returns the
/// events.
fn same_walk(s: &Simulation, run: impl Fn(&mut PlaneHost<'_, '_>)) -> Vec<Event> {
    let (mut snapshot, mut live) = (s.clone(), s.clone());
    assert_eq!(snapshot.world.episode, None);
    live.world.episode = Some(2);
    let ((), a) = with_planes(&mut snapshot, &run);
    let ((), b) = with_planes(&mut live, &run);
    assert_eq!(a, b, "the events");
    assert_eq!(actors(&snapshot), actors(&live), "the actors");
    assert_eq!(snapshot.sectors, live.sectors, "the sectors");
    assert_eq!(snapshot.spatial.order, live.spatial.order, "the link order");
    let clipped = a
        .iter()
        .filter(|e| matches!(e, Event::Mover(MoverEvent::ThingClipped { .. })))
        .count();
    assert!(clipped > 0, "the walk clipped things");
    a
}

/// Room 2: a zombieman killed (its clip drop spawned at the head of its cell),
/// then a ceiling closing over the drop, a bonus and the corpse: the drop is
/// removed during the walk and the walk goes on from it, the bonus is left stuck
/// and the corpse becomes gibs, in both walks alike.
#[test]
fn the_live_walk_crunches_a_drop_and_goes_on_from_it_as_the_snapshot_walk() {
    let (mut s, things, _) = setup(2, [-200, 0]);
    let zombie = things[0];
    with_planes(&mut s, |h| {
        let mut life = h.life();
        let request = DamageRequest {
            target: zombie,
            inflictor: None,
            source: None,
            amount: 100,
        };
        let plan = crate::combat::DamagePlan::current_original(&life, request).unwrap();
        lifecycle::ActorAccess::reserve(&mut life.access, plan.spawn_count()).unwrap();
        life.apply_damage(plan);
    });
    s.sectors[4].ceiling = units(16);
    let events = same_walk(&s, |h| {
        for _ in 0..2 {
            h.move_plane(4, units(2), Fixed::ZERO, Plane::Ceiling, -1)
                .unwrap();
        }
    });
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Mover(MoverEvent::ThingClipped {
            outcome: ClipOutcome::DroppedRemoved,
            ..
        })
    )));
}

/// Room 13: a floor jumping to 72 under a zombieman, a clip on the step and a
/// clip whose box straddles its edge: every one clipped once, in the same
/// order, by both walks.
#[test]
fn the_live_walk_lifts_the_things_of_a_floor_as_the_snapshot_walk() {
    let (s, _, _) = setup(13, [700, 64]);
    same_walk(&s, |h| {
        h.move_plane(5, units(4), units(72), Plane::Floor, -1)
            .unwrap();
    });
}

/// Room 13, the player beside the clip on the step with their boxes
/// overlapping: the player's clip picks the clip up (`P_TouchSpecialThing`
/// unlinks it), and neither walk visits it after.
#[test]
fn the_live_walk_skips_an_item_a_players_clip_picked_up_as_the_snapshot_walk() {
    let (s, things, _) = setup(13, [150, 200]);
    let item = things[1];
    let events = same_walk(&s, |h| {
        h.move_plane(5, units(4), units(72), Plane::Floor, -1)
            .unwrap();
    });
    assert!(events.iter().any(|e| matches!(e, Event::Pickup(_))));
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::Mover(MoverEvent::ThingClipped { actor, .. }) if *actor == item
    )));
}
