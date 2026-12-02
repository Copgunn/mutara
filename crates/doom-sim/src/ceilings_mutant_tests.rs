//! Wire 30's `activeceilings` and `activeplats` tables and the restart and stop
//! scans of `crate::ceilings`, on manual thinkers in the plats room
//! (`crate::wire30_tests::level`): below the public API because only a map with
//! two crushers and a lift (no genuine item) holds both families at one slot.
//! Expected values are p_ceilng.c:251-263, 291-306, 320-331 (`activeceilings`)
//! and p_plats.c:258-271, 273-286, 288-299 (`activeplats`), two arrays that never
//! share an entry, for every scan to touch its own family and tag only.
use crate::movers::{PlatStatus, PlatType};
use crate::*;

fn ceiling(sector: u16, tag: i16, direction: i32, olddirection: i32, slot: u8) -> SectorThinker {
    SectorThinker::Ceiling(Ceiling {
        sector,
        kind: CeilingKind::CrushAndRaise,
        bottomheight: Fixed::from_map_units(8),
        topheight: Fixed::from_map_units(128),
        speed: Fixed::from_map_units(1),
        direction,
        tag,
        olddirection,
        active_slot: slot,
    })
}
fn plat(
    sector: u16,
    tag: i16,
    status: PlatStatus,
    oldstatus: PlatStatus,
    slot: u8,
) -> SectorThinker {
    SectorThinker::Plat(Plat {
        sector,
        kind: PlatType::PerpetualRaise,
        status,
        count: 0,
        low: Fixed::ZERO,
        high: Fixed::ZERO,
        oldstatus,
        tag,
        active_slot: slot,
    })
}
fn spawn(s: &mut Simulation, thinkers: &[SectorThinker]) {
    s.actors.max_sector_slots = 64;
    s.start_movers(|m| {
        for t in thinkers {
            m.store.spawn_sector(*t)?;
        }
        Ok(())
    })
    .unwrap();
}
/// Every live sector thinker, in thinker order.
fn thinkers(s: &Simulation) -> Vec<SectorThinker> {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .filter_map(|id| s.sector_thinker(id).copied())
        .collect()
}
fn ceilings(s: &Simulation) -> Vec<Ceiling> {
    thinkers(s)
        .into_iter()
        .filter_map(|t| {
            if let SectorThinker::Ceiling(c) = t {
                Some(c)
            } else {
                None
            }
        })
        .collect()
}
fn plats(s: &Simulation) -> Vec<Plat> {
    thinkers(s)
        .into_iter()
        .filter_map(|t| {
            if let SectorThinker::Plat(p) = t {
                Some(p)
            } else {
                None
            }
        })
        .collect()
}
/// The plats room at the tic the PLATS1 lift (tag 1, sector 1, slot 0) starts.
fn lift_started() -> Simulation {
    let (mut s, commands) = crate::wire30_tests::level(true);
    let none = TicCommand::default();
    for c in &commands {
        s.advance([*c, none, none, none]).unwrap();
        if !plats(&s).is_empty() {
            return s;
        }
    }
    panic!("the lift never starts");
}
fn run<R>(
    s: &mut Simulation,
    f: impl FnOnce(&mut crate::movers::Starter<'_, ThinkerStore<Actor>>) -> Result<R, SimError>,
) -> R {
    s.start_movers(f).unwrap()
}

/// A ceiling at slot 0 never takes the lift's entry in the plat table (stop line
/// 89 parks the lift, keeping its status in `oldstatus`), and a plat at slot 0
/// never takes a ceiling's entry (stop line 74 stops the ceiling, keeping its
/// direction in `olddirection`).
#[test]
fn the_ceiling_table_and_the_plat_table_never_share_an_entry() {
    let mut s = lift_started();
    let moving = plats(&s)[0].status;
    spawn(&mut s, &[ceiling(5, 1, -1, 0, 0)]);
    run(&mut s, |m| m.stop_plat(46));
    let lift = plats(&s)[0];
    assert_eq!(
        (lift.status, lift.oldstatus),
        (PlatStatus::InStasis, moving)
    );

    let (mut s, _) = crate::wire30_tests::level(true);
    spawn(
        &mut s,
        &[
            ceiling(5, 1, -1, 0, 0),
            plat(7, 1, PlatStatus::Up, PlatStatus::Up, 0),
        ],
    );
    assert!(run(&mut s, |m| m.ceiling_crush_stop(46)));
    let c = ceilings(&s)[0];
    assert_eq!((c.direction, c.olddirection), (0, -1));
}

/// 73 (`EV_DoCeiling`) restarts only the ceilings in stasis (`direction` 0) of
/// its own tag (p_ceilng.c:291-306): of a running one with the tag (A), one in
/// stasis with another tag (B) and one in stasis with the tag (C), only C takes
/// its `olddirection`.
#[test]
fn a_crusher_line_restarts_only_stopped_ceilings_of_its_tag() {
    let (mut s, _) = crate::wire30_tests::level(true);
    spawn(
        &mut s,
        &[
            ceiling(5, 1, -1, 0, 0),
            ceiling(6, 9, 0, -1, 1),
            ceiling(7, 1, 0, -1, 2),
        ],
    );
    assert!(run(&mut s, |m| m.do_ceiling(46, CeilingKind::CrushAndRaise)));
    let now: Vec<_> = ceilings(&s)
        .iter()
        .map(|c| (c.sector, c.direction))
        .collect();
    assert_eq!(now, [(5, -1), (6, 0), (7, -1), (1, -1)]);
}

/// 74 (`EV_CeilingCrushStop`) stops only the running ceilings of its tag
/// (p_ceilng.c:320-331): with one in stasis and one of another tag running, it
/// stops none, writes no `olddirection` and returns false.
#[test]
fn a_stop_line_stops_only_running_ceilings_of_its_tag() {
    let (mut s, _) = crate::wire30_tests::level(true);
    spawn(&mut s, &[ceiling(5, 1, 0, -1, 0), ceiling(6, 9, -1, 0, 1)]);
    assert!(!run(&mut s, |m| m.ceiling_crush_stop(46)));
    let now: Vec<_> = ceilings(&s)
        .iter()
        .map(|c| (c.direction, c.olddirection))
        .collect();
    assert_eq!(now, [(0, -1), (-1, 0)]);
}

/// `P_ActivateInStasis(tag)` (p_plats.c:258-271) resumes only the plats in
/// stasis of that tag: with the lift parked (tag 1) and a running plat of tag 1,
/// tag 9 changes nothing and tag 1 resumes the lift alone.
#[test]
fn the_restart_resumes_only_parked_plats_of_its_tag() {
    use PlatStatus::{Down, InStasis, Up};
    let mut s = lift_started();
    let moving = plats(&s)[0].status;
    run(&mut s, |m| m.stop_plat(46));
    spawn(&mut s, &[plat(7, 1, Up, Down, 1)]);
    let parked: Vec<_> = plats(&s).iter().map(|p| p.status).collect();
    assert_eq!(parked, [InStasis, Up]);
    run(&mut s, |m| {
        m.activate_in_stasis_plats(9);
        Ok(())
    });
    assert_eq!(
        plats(&s).iter().map(|p| p.status).collect::<Vec<_>>(),
        parked
    );
    run(&mut s, |m| {
        m.activate_in_stasis_plats(1);
        Ok(())
    });
    assert_eq!(
        plats(&s).iter().map(|p| p.status).collect::<Vec<_>>(),
        [moving, Up]
    );
}
