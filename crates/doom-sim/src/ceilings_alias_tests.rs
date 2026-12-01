//! Review question Q1 (Q-p_doors-416, ruling K6: follow): a DR use leaves a
//! crusher's `speed` at -1 or 1 (p_doors.c:426-433), and `T_MovePlane` then
//! moves its ceiling one unit of 1/65536 a tic against its direction: on the up
//! path with -1 down, with no `pastdest` and no undo (p_floor.c:167-197), past
//! its floor; on the down path with -1 up, past `topheight` (p_floor.c:133-165:
//! `C - (-1) < bottomheight` is false). The port follows those heights, and
//! each state it does not follow is a typed refusal with the state before kept:
//! a thing whose floor ends above its ceiling at the next tic's start, and the
//! ±1024-unit height domain (decision H3). Rust-only, on the M4a plats room
//! (`crate::wire30_tests::level`: sector 8 is empty, 0 to 128; sector 1, 48 to
//! 128, holds the sleeping zombieman); genuine: DRCRUSH and DRCRUSHU.
use crate::*;

const IDLE: [TicCommand; 4] = [TicCommand {
    forward: 0,
    side: 0,
    angle_turn: 0,
    buttons: 0,
}; 4];

/// The plats room with a fast crusher on `sector` whose ceiling is first set to
/// `ceiling` (16.16 bits), bottom 8 above the floor, top at that ceiling
/// (p_ceilng.c:205-225), with a DR use's `speed` and `direction`.
fn room(sector: u16, ceiling: i32, direction: i32, speed: i32) -> Simulation {
    let (mut s, _) = crate::wire30_tests::level(true);
    let at = usize::from(sector);
    s.sectors[at].ceiling = Fixed::from_bits(ceiling);
    let c = Ceiling {
        sector,
        kind: CeilingKind::FastCrushAndRaise,
        bottomheight: s.sectors[at].floor + Fixed::from_map_units(8),
        topheight: Fixed::from_bits(ceiling),
        speed: Fixed::from_bits(speed),
        direction,
        tag: s.world.map().sectors()[at].tag,
        olddirection: 0,
        active_slot: 0,
    };
    s.start_movers(|m| {
        m.store.spawn_sector(SectorThinker::Ceiling(c))?;
        Ok(())
    })
    .unwrap();
    s
}
fn crusher(s: &Simulation) -> Ceiling {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .find_map(|id| match s.sector_thinker(id) {
            Some(SectorThinker::Ceiling(c)) => Some(*c),
            _ => None,
        })
        .expect("the crusher")
}
/// The tics played before the first refusal (at most `tics`), and the refusal,
/// each refused tic keeping the state before it.
fn play(s: &mut Simulation, tics: usize) -> (usize, Option<SimError>) {
    for tic in 0..tics {
        let before = s.snapshot().canonical_bytes();
        if let Err(e) = s.advance(IDLE) {
            assert_eq!(s.snapshot().canonical_bytes(), before, "the state kept");
            return (tic, Some(e));
        }
    }
    (tics, None)
}

/// Up path, speed -1, empty sector: from 2 units of 1/65536 above its floor the
/// ceiling goes down one a tic, below the floor, direction kept (p_floor.c:184-185);
/// down path, speed -1: from its top the ceiling goes up one a tic, past it.
#[test]
fn a_crusher_with_speed_minus_one_moves_against_its_direction() {
    for (direction, start, step) in [(1, 2, -1), (-1, 128 << 16, 1)] {
        let mut s = room(8, start, direction, -1);
        assert_eq!(play(&mut s, 4), (4, None));
        assert_eq!(s.sectors[8].ceiling, Fixed::from_bits(start + 4 * step));
        assert_eq!(
            (crusher(&s).direction, crusher(&s).speed),
            (direction, Fixed::from_bits(-1))
        );
    }
}

/// The up path with speed -1 over the zombieman: one tic to its floor (48), the
/// next below it (`P_ThingHeightClip` leaves its `ceilingz` under its `floorz`,
/// p_map.c:530-557, defined in the C), and the tic after is refused at its
/// start.
#[test]
fn a_crusher_below_a_things_floor_refuses_the_next_tic() {
    let mut s = room(1, (48 << 16) + 1, 1, -1);
    let (tic, error) = play(&mut s, 4);
    assert_eq!(tic, 2);
    assert_eq!(s.sectors[1].ceiling, Fixed::from_bits((48 << 16) - 1));
    assert_eq!(error, Some(SimError::MapSpawn(MapSpawnError::Ownership)));
}

/// The up path with speed -1 at the bottom of the ±1024-unit height domain
/// (decision H3): the step to -1024 is played, the step past it refused.
#[test]
fn a_crusher_leaving_the_height_domain_refuses_the_tic() {
    let mut s = room(8, (-1024 << 16) + 1, 1, -1);
    assert_eq!(
        play(&mut s, 4),
        (1, Some(SimError::MapScale(MapScaleError::Arithmetic)))
    );
    assert_eq!(s.sectors[8].ceiling, Fixed::from_map_units(-1024));
}
