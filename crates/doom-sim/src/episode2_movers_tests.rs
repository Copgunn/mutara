//! Rust-only tests of wire 30's doors and plats (`crate::episode2_movers`) on the
//! M4a plats room (`crate::wire30_tests::level`): sector 1 (floor 48, ceiling
//! 128, tag 1) holds a sleeping zombieman and is named by line 46 (SR 62); the
//! S1 20 line (front sector with flat `TESTFLR0`) names sector 2 (`NUKAGE1`,
//! special 7, tag 2). The genuine comparisons are `wire30_genuine_tests`
//! (CLOSE3, CLOSE75, SW29, PLAT10, PLAT14, PERP87); these pin what no genuine
//! item reaches.
use crate::movers::{PlatStatus, PlatType};
use crate::*;

const IDLE: [TicCommand; 4] = [TicCommand {
    forward: 0,
    side: 0,
    angle_turn: 0,
    buttons: 0,
}; 4];

fn plats(s: &Simulation) -> Vec<Plat> {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .filter_map(|id| match s.sector_thinker(id) {
            Some(SectorThinker::Plat(p)) => Some(*p),
            _ => None,
        })
        .collect()
}
fn flat(s: &Simulation, sector: usize) -> ([u8; 8], i16) {
    let x = &s.specials.as_ref().expect("specials").sectors[sector];
    (x.floorpic, x.special)
}
fn state(s: &Simulation) -> Vec<u8> {
    s.snapshot().canonical_bytes()
}
/// PLATS1 until `done` holds after a tic: that tic, or the refusal (tic, error)
/// with the state before it kept.
fn until(
    s: &mut Simulation,
    commands: &[TicCommand],
    done: impl Fn(&Simulation) -> bool,
) -> Result<usize, (usize, SimError)> {
    for (tic, c) in commands.iter().enumerate() {
        let before = state(s);
        if let Err(e) = s.advance([*c, IDLE[0], IDLE[0], IDLE[0]]) {
            assert_eq!(state(s), before, "the state before the tic kept");
            return Err((tic, e));
        }
        if done(s) {
            return Ok(tic);
        }
    }
    panic!("PLATS1 ends first");
}
/// PLATS1 until its 62 press starts the lift (its first plat).
fn press_tic(s: &mut Simulation, commands: &[TicCommand]) -> Result<usize, (usize, SimError)> {
    until(s, commands, |s| !plats(s).is_empty())
}
fn line20(s: &Simulation) -> usize {
    s.world
        .map()
        .linedefs()
        .iter()
        .position(|l| l.special == 20)
        .expect("the 20 line")
}

/// Q-p_plats-197 (ruling K6: stop): S1 14 (`raiseAndChange` 32, p_plats.c:197-205)
/// in place of the room's 20 gives sector 2 the switch sector's flat at once and
/// keeps its special 7 (20 clears it), rises 32 at 1/2 unit a tic and is removed
/// at the top, its line cleared; in place of the 62 on sector 1, its rise meets
/// the zombieman and the blocked step turns it down with count 0
/// (p_plats.c:73-79); the next tic's down step reads the `low` it never wrote
/// (p_plats.c:109) and is refused with the `PlatBlocked` witness, the state
/// before it kept (genuine: P14B, `wire30_genuine_tests`).
#[test]
fn plat_14_changes_the_flat_at_once_and_a_blocked_rise_refuses_the_tic() {
    let (mut s, commands) = crate::wire30_tests::level(true);
    let line = line20(&s);
    let switch_flat = flat(&s, 9).0;
    assert_ne!(flat(&s, 2).0, switch_flat);
    s.line_specials[line] = 14;
    let on2 = |s: &Simulation| plats(s).iter().any(|p| p.sector == 2);
    let start = until(&mut s, &commands, on2).expect("the 14 press");
    assert_eq!(flat(&s, 2), (switch_flat, 7));
    assert_eq!(s.line_specials[line], 0);
    let p = *plats(&s).iter().find(|p| p.sector == 2).unwrap();
    assert_eq!(
        (p.kind, p.status, p.low, p.high, p.tag),
        (
            PlatType::RaiseAndChange,
            PlatStatus::Up,
            Fixed::ZERO,
            Fixed::from_map_units(32),
            2
        )
    );
    let end = start + 1 + until(&mut s, &commands[start + 1..], |s| !on2(s)).expect("the top");
    // 64 steps of 1/2 from the press tic reach 32; the 65th is `pastdest`
    // (p_floor.c:97-109) and removes the plat, unlinked in the next pass.
    assert_eq!(
        (end - start, s.sectors[2].floor),
        (65, Fixed::from_map_units(32))
    );

    let (mut s, _) = crate::wire30_tests::level(true);
    s.line_specials[46] = 14;
    let down = |s: &Simulation| plats(s).iter().any(|p| p.status == PlatStatus::Down);
    let blocked = until(&mut s, &commands, down).expect("the zombieman blocks it");
    let p = plats(&s)[0];
    assert_eq!(
        (p.sector, p.kind, p.status, p.count),
        (1, PlatType::RaiseAndChange, PlatStatus::Down, 0)
    );
    assert!(s.sectors[1].floor > Fixed::from_map_units(48 + 16));
    let (next, error) =
        until(&mut s, &commands[blocked + 1..], |_| false).expect_err("the read of low");
    assert_eq!(
        (next, error),
        (0, SimError::MapScale(MapScaleError::PlatBlocked))
    );
    assert_eq!(plats(&s)[0], p);
}

/// Q-p_plats-298 (ruling K6: stop): with the 30 `activeplats` slots held,
/// `P_AddActivePlat` (p_plats.c:288-299) `I_Error`s on the 31st plat: PLATS1's
/// 62 press refuses that tic with the state before it kept, and an 87 or 14
/// start is refused too. The sector-thinker capacity is raised for the setup
/// alone (the room has 12 sectors).
#[test]
fn the_thirty_first_plat_refuses_the_tic() {
    let (mut clean, commands) = crate::wire30_tests::level(true);
    let tic = press_tic(&mut clean, &commands).expect("the lift starts");
    let (mut s, _) = crate::wire30_tests::level(true);
    s.actors.max_sector_slots = 64;
    s.start_movers(|m| {
        for k in 0..30 {
            m.store.spawn_sector(SectorThinker::Plat(Plat {
                sector: 11,
                kind: PlatType::PerpetualRaise,
                status: PlatStatus::InStasis,
                count: 0,
                low: Fixed::ZERO,
                high: Fixed::ZERO,
                oldstatus: PlatStatus::Up,
                tag: 9,
                active_slot: k,
            }))?;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(
        until(&mut s, &commands, |_| false),
        Err((tic, SimError::MapScale(MapScaleError::MoverCount)))
    );
    // Between tics (`start_movers` keeps what a refused starter spawned, so each
    // kind uses its own sector): 87 on sector 1, 14 on sector 2.
    let line = line20(&s) as u16;
    for (line, kind) in [
        (46, PlatType::PerpetualRaise),
        (line, PlatType::RaiseAndChange),
    ] {
        let mut rng = doom_types::DoomRng::default();
        let error = s
            .start_movers(|m| m.do_plat_wire30(line, kind, Some(&mut rng)))
            .unwrap_err();
        assert_eq!(error, SimError::MapScale(MapScaleError::MoverCount));
    }
}

/// S1 21 (`EV_DoPlat(downWaitUpStay)`, p_switch.c:389-393), reached by no
/// genuine item: the plats room's switch line with 21 in place of 62 starts the
/// same lift at the same tic, but the switch is not reusable: the line's special
/// becomes 0 and no button starts (62 keeps its special and starts one).
#[test]
fn switch_21_starts_the_lift_once_and_clears_its_line() {
    let (mut sr, commands) = crate::wire30_tests::level(true);
    let tic = press_tic(&mut sr, &commands).expect("62 starts the lift");
    assert_eq!(sr.line_specials[46], 62);
    assert!(sr.buttons.iter().flatten().any(|b| b.line == 46));
    let (mut s1, _) = crate::wire30_tests::level(true);
    s1.line_specials[46] = 21;
    assert_eq!(press_tic(&mut s1, &commands), Ok(tic));
    assert_eq!(s1.line_specials[46], 0);
    assert!(s1.buttons.iter().all(Option::is_none));
    let (a, b) = (plats(&sr)[0], plats(&s1)[0]);
    assert_eq!(a, b);
    assert_eq!(
        (b.kind, b.status, b.sector),
        (PlatType::DownWaitUpStay, PlatStatus::Down, 1)
    );
}
