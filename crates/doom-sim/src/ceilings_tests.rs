//! Rust-only tests of wire 30's ceilings and stop lines (`crate::ceilings`) on the
//! M4a plats room (`crate::wire30_tests::level`): line 46 (special 62, tag 1)
//! names sector 1 (floor 48, ceiling 128). The genuine comparisons are
//! `wire30_genuine_tests`; these pin what no genuine item reaches.
use crate::movers::{PlatStatus, PlatType};
use crate::*;

const IDLE: [TicCommand; 4] = [TicCommand {
    forward: 0,
    side: 0,
    angle_turn: 0,
    buttons: 0,
}; 4];

/// The plat of sector 1, if one is live.
fn lift(s: &Simulation) -> Option<Plat> {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .find_map(|id| match s.sector_thinker(id) {
            Some(SectorThinker::Plat(p)) if p.sector == 1 => Some(*p),
            _ => None,
        })
}
fn plat(s: &Simulation) -> Plat {
    lift(s).expect("the lift")
}

/// 89 (`EV_StopPlat`, p_plats.c:273-286) parks the tag's lift whatever its type:
/// status `in_stasis`, the old status kept, the thinker and the busy sector kept,
/// the floor still; a second stop keeps the first `oldstatus`;
/// `P_ActivateInStasis` (258-271, called by 87 alone) resumes it.
#[test]
fn the_stop_line_parks_a_lift_and_the_restart_resumes_it() {
    let (mut s, commands) = crate::wire30_tests::level(true);
    // PLATS1 presses the 62 switch: play until the lift is going down.
    for c in &commands {
        s.advance([*c, IDLE[0], IDLE[0], IDLE[0]]).unwrap();
        if lift(&s).is_some_and(|p| p.status == PlatStatus::Down) {
            break;
        }
    }
    let floor = s.sectors[1].floor;
    s.start_movers(|m| m.stop_plat(46)).unwrap();
    assert_eq!(
        (plat(&s).status, plat(&s).oldstatus),
        (PlatStatus::InStasis, PlatStatus::Down)
    );
    for _ in 0..10 {
        s.advance(IDLE).unwrap();
    }
    assert_eq!(s.sectors[1].floor, floor);
    s.start_movers(|m| m.stop_plat(46)).unwrap();
    assert_eq!(plat(&s).oldstatus, PlatStatus::Down);
    assert!(
        !s.start_movers(|m| m.do_plat(46, PlatType::DownWaitUpStay))
            .unwrap()
    );
    s.start_movers(|m| {
        m.activate_in_stasis_plats(1);
        Ok(())
    })
    .unwrap();
    assert_eq!(plat(&s).status, PlatStatus::Down);
    s.advance(IDLE).unwrap();
    assert!(s.sectors[1].floor < floor);
}

/// Q-p_ceilng-251 (ruling K6: follow; not reachable on Episode 2): with the 30
/// `activeceilings` slots held, `P_AddActiveCeiling` (p_ceilng.c:251-263)
/// drops the 31st ceiling silently; it still moves and no stop line finds it.
/// The sector-thinker capacity is raised here for the setup alone (the room has
/// 12 sectors).
#[test]
fn the_thirty_first_ceiling_moves_without_a_slot_and_no_stop_line_finds_it() {
    let (mut s, _) = crate::wire30_tests::level(true);
    s.actors.max_sector_slots = 64;
    let parked = |k: u8| {
        SectorThinker::Ceiling(Ceiling {
            sector: 8,
            kind: CeilingKind::CrushAndRaise,
            bottomheight: Fixed::from_map_units(8),
            topheight: Fixed::from_map_units(128),
            speed: Fixed::from_map_units(1),
            direction: 0,
            tag: 9,
            olddirection: -1,
            active_slot: k,
        })
    };
    let created = s
        .start_movers(|m| {
            for k in 0..30 {
                m.store.spawn_sector(parked(k))?;
            }
            m.do_ceiling(46, CeilingKind::CrushAndRaise)
        })
        .unwrap();
    assert!(created);
    let id = s
        .shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .last()
        .unwrap();
    let ceiling = |s: &Simulation| match s.sector_thinker(id) {
        Some(SectorThinker::Ceiling(c)) => *c,
        other => panic!("the new ceiling: {other:?}"),
    };
    let c = ceiling(&s);
    assert_eq!((c.sector, c.active_slot, c.tag), (1, 255, 1));
    assert!(!s.start_movers(|m| m.ceiling_crush_stop(46)).unwrap());
    let height = s.sectors[1].ceiling;
    s.advance(IDLE).unwrap();
    assert_eq!(s.sectors[1].ceiling, height - Fixed::from_map_units(1));
    assert_eq!(ceiling(&s).direction, -1);
}
