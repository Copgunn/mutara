//! Wire 30's mover starters and guards (`crate::episode2_movers`, `crate::movers`,
//! `crate::line_triggers`, `crate::multisector`), on the plats room
//! (`crate::wire30_tests::level`). The guards are defence in depth (the load rules
//! never admit the cases), so only a direct call reaches them: each test names
//! its guard. Expected values are the cited C (p_doors.c, p_plats.c, p_spec.c,
//! p_floor.c) and the rules written at the guards, never Rust output.
use crate::line_triggers::{Crosser, Crossing, cross};
use crate::movers::{FloorKind, PlatStatus, PlatType};
use crate::*;

fn plats_wad() -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference/m4a_wads/plats.wad"),
    )
    .unwrap()
}
/// The plats room with its first two-sided line made a DR door (special 1), under
/// wire 30 (`lines`) or wire 29; returns the line and its back sector.
fn door_level(lines: bool) -> (Simulation, u16, u16) {
    let mut bytes = plats_wad();
    let parse = |b: &[u8]| {
        let wad = doom_wad::Wad::parse(b, doom_wad::Limits::default()).unwrap();
        doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).unwrap()
    };
    let map = parse(&bytes);
    let line = map
        .linedefs()
        .iter()
        .position(|l| l.sides[1].is_some())
        .unwrap();
    let back = map.linedefs()[line].sides[1].unwrap();
    let sector = map.sidedefs()[usize::from(back)].sector;
    let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
    let directory = word(&bytes, 8);
    let entry = (0..word(&bytes, 4))
        .map(|i| directory + 16 * i)
        .find(|&e| &bytes[e + 8..e + 16] == b"LINEDEFS")
        .unwrap();
    let at = word(&bytes, entry) + 14 * line + 6;
    bytes[at..at + 2].copy_from_slice(&1_i16.to_le_bytes());
    let (header, _) = demo::parse_demo_episode1_v4(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/reference/m4a_scripts/PLATS1.lmp"),
        )
        .unwrap(),
        1,
    )
    .unwrap();
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(header.skill)];
    let (none, new) = (MapContextOptions::default(), LevelStart::NewGame);
    let mut table: TextureHeights = [
        (*b"AASTINKY", 72),
        (*b"STARTAN3", 128),
        (*b"STARTAN2", 128),
        (*b"PLAT1\0\0\0", 64),
    ]
    .to_vec();
    for name in lines::switch_pairs(GameMode::Registered).flatten() {
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name);
        table.push((n, 128));
    }
    let s = if lines {
        let m = parse(&bytes);
        Simulation::original_player_episode2_v1_level_at(
            m,
            1,
            skill,
            header.parameters,
            table,
            GameMode::Registered,
            none,
            new,
            0,
        )
    } else {
        Simulation::original_player_episode1_v7_level_at(
            parse(&bytes),
            1,
            skill,
            header.parameters,
            none,
            new,
            0,
        )
    };
    (s.unwrap(), line as u16, sector)
}
fn ceiling_with_speed(sector: u16, bits: i32) -> SectorThinker {
    SectorThinker::Ceiling(Ceiling {
        sector,
        kind: CeilingKind::CrushAndRaise,
        bottomheight: Fixed::from_map_units(8),
        topheight: Fixed::from_map_units(128),
        speed: Fixed::from_bits(bits),
        direction: -1,
        tag: 0,
        olddirection: 0,
        active_slot: 0,
    })
}
fn spawn(s: &mut Simulation, thinkers: impl IntoIterator<Item = SectorThinker>) {
    s.actors.max_sector_slots = 64;
    s.start_movers(|m| {
        for t in thinkers {
            m.store.spawn_sector(t)?;
        }
        Ok(())
    })
    .unwrap();
}
fn ceiling_speed(s: &Simulation) -> i32 {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .find_map(|id| match s.sector_thinker(id) {
            Some(SectorThinker::Ceiling(c)) => Some(c.speed.bits()),
            _ => None,
        })
        .unwrap()
}

/// p_doors.c:416-436 on a ceiling (`door_on_ceiling`, ruling K6): a DR use
/// reads the ceiling's `speed` as the door's `direction`: -1 becomes 1, else a
/// player writes -1 and a monster changes nothing; wire 29 has no ceilings, so
/// the guard `wire30` refuses with `MoverFamily` instead of reversing it.
#[test]
fn a_door_use_on_a_ceiling_follows_p_doors_416() {
    for (speed, player, want) in [(1, true, -1), (1, false, 1), (-1, true, 1), (-1, false, 1)] {
        let (mut s, line, sector) = door_level(true);
        spawn(&mut s, [ceiling_with_speed(sector, speed)]);
        assert_eq!(s.start_movers(|m| m.vertical_door(line, player)), Ok(false));
        assert_eq!(ceiling_speed(&s), want, "{speed} {player}");
    }
    let (mut s, line, sector) = door_level(false);
    spawn(&mut s, [ceiling_with_speed(sector, -1)]);
    assert_eq!(
        s.start_movers(|m| m.vertical_door(line, true)),
        Err(SimError::MapScale(MapScaleError::MoverFamily))
    );
}

/// `do_close_door` returns whether a door was created (`EV_DoDoor`'s `rtn`,
/// p_doors.c:264-347): the lift's sector gets one, the busy sector's second
/// call creates none.
#[test]
fn a_close_door_line_reports_whether_it_created_a_door() {
    let (mut s, _) = crate::wire30_tests::level(true);
    assert_eq!(s.start_movers(|m| m.do_close_door(46)), Ok(true));
    assert_eq!(s.start_movers(|m| m.do_close_door(46)), Ok(false));
}

/// `activeplats` holds 30 (p_spec.h `MAXPLATS`; p_plats.c:288-299 `I_Error`s on
/// the 31st): with 29 manual plats the 30th starts, with 30 the next is refused.
#[test]
fn the_thirtieth_plat_starts_and_the_thirty_first_is_refused() {
    let plat = |k: u8| {
        SectorThinker::Plat(Plat {
            sector: 11,
            kind: PlatType::PerpetualRaise,
            status: PlatStatus::InStasis,
            count: 0,
            low: Fixed::ZERO,
            high: Fixed::ZERO,
            oldstatus: PlatStatus::Up,
            tag: 9,
            active_slot: k,
        })
    };
    for (held, want) in [
        (29, Ok(true)),
        (30, Err(SimError::MapScale(MapScaleError::MoverCount))),
    ] {
        let (mut s, _) = crate::wire30_tests::level(true);
        spawn(&mut s, (0..held).map(plat));
        let mut rng = doom_types::DoomRng::default();
        let started =
            s.start_movers(|m| m.do_plat_wire30(46, PlatType::PerpetualRaise, Some(&mut rng)));
        assert_eq!(started, want, "{held}");
    }
}

/// Defence in depth of `cross` (line_triggers.rs): 97 is `teleport::cross`'s and
/// a player's 87 is `episode2_movers::cross`'s (it draws `P_Random`), so both are
/// refused here; a monster crossing 87 has no case (p_spec.c:520-534) and returns
/// the special unchanged.
#[test]
fn cross_refuses_97_and_a_players_87() {
    let (mut s, _) = crate::wire30_tests::level(true);
    let actor = s.actors.order().next().unwrap();
    let crossing = |special| Crossing {
        line: 0,
        side: 0,
        special,
    };
    let refused = Err(SimError::Pursuit(PursuitError::Specials));
    for (crosser, special, want) in [
        (Crosser::Monster, 97, refused),
        (Crosser::Player, 97, refused),
        (Crosser::Player, 87, refused),
        (Crosser::Monster, 87, Ok(87)),
    ] {
        let got = s.start_movers(|m| cross(m, actor, crosser, crossing(special)));
        assert_eq!(got, want, "{crosser:?} {special}");
    }
}

/// `do_floor` refuses `raiseFloorCrush` outside wire 30 (its guard
/// `episode2_lines`): wire 29 gets `Specials`, wire 30 starts the floor.
#[test]
fn raise_floor_crush_is_refused_outside_wire_30() {
    let (mut s29, _) = crate::wire30_tests::level(false);
    let refused = s29.start_movers(|m| m.do_floor(46, FloorKind::RaiseFloorCrush));
    assert_eq!(refused, Err(SimError::Pursuit(PursuitError::Specials)));
    let (mut s30, _) = crate::wire30_tests::level(true);
    assert_eq!(
        s30.start_movers(|m| m.do_floor(46, FloorKind::RaiseFloorCrush)),
        Ok(true)
    );
}

/// The planted `flag9` fault (a test-only model of a port that blocks every
/// non-missile crossing of a line with linedef flag bit 9, 512) changes nothing
/// on a map with no such line: PLATS1 on the plats room, which has none, ends in
/// the same state with and without it (a `flags & 512 != 0` that held for other
/// lines would stop the player at the room's two-sided lines).
#[test]
fn the_flag_9_fault_changes_nothing_without_a_flag_9_line() {
    let play = || {
        let (mut s, commands) = crate::wire30_tests::level(true);
        let none = TicCommand::default();
        for c in &commands {
            s.advance([*c, none, none, none]).unwrap();
        }
        s.snapshot()
            .fields()
            .map(|f| (f.path().to_owned(), f.value().to_vec()))
            .collect::<Vec<_>>()
    };
    assert_eq!(lines::with_fault(lines::Fault::Flag9, play), play());
}

/// The M4b `tele` room under wire 30 with its landing sector (the first sector the 97
/// line's tag names) given `heights`; returns the simulation and that line.
fn landing_level(wad: &str, heights: [i16; 2]) -> (Simulation, u16) {
    let mut bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../tests/reference/m4b_wads/{wad}.wad")),
    )
    .unwrap();
    bytes[0] = b'P';
    let mut lumps = crate::diagonal_room::Lumps::parse(&bytes);
    let load = |l: &crate::diagonal_room::Lumps| {
        let bytes = l.wad();
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).unwrap();
        doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).unwrap()
    };
    let map = load(&lumps);
    let line = map.linedefs().iter().position(|l| l.special == 97).unwrap();
    let tag = map.linedefs()[line].tag;
    let sector = map.sectors().iter().position(|s| s.tag == tag).unwrap();
    let sectors = &mut lumps
        .lumps
        .iter_mut()
        .find(|(n, _)| n == "SECTORS")
        .unwrap()
        .1;
    sectors[26 * sector..26 * sector + 2].copy_from_slice(&heights[0].to_le_bytes());
    sectors[26 * sector + 2..26 * sector + 4].copy_from_slice(&heights[1].to_le_bytes());
    let map = load(&lumps);
    let mut table: TextureHeights = Vec::new();
    for name in map.sidedefs().iter().flat_map(|s| s.textures) {
        if name.as_bytes()[0] != b'-' {
            table.push((*name.as_bytes(), 128));
        }
    }
    for name in lines::switch_pairs(GameMode::Registered).flatten() {
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name);
        table.push((n, 128));
    }
    let (none, new) = (MapContextOptions::default(), LevelStart::NewGame);
    let s = Simulation::original_player_episode2_v1_level_at(
        map,
        1,
        Skill::Medium,
        GameParameters::default(),
        table,
        GameMode::Registered,
        none,
        new,
        0,
    );
    (s.unwrap(), line as u16)
}
fn teleport(wad: &str, heights: [i16; 2], fault: bool) -> crate::teleport::Outcome {
    let (mut s, line) = landing_level(wad, heights);
    let body = s.original_player.unwrap().mo.unwrap();
    let go = |s: &mut Simulation| {
        s.checked_demon_operation(|h| crate::teleport::ev_teleport(h, body, line, 0))
            .unwrap()
            .unwrap()
    };
    if fault {
        lines::with_fault(lines::Fault::Landfit, || go(&mut s))
    } else {
        go(&mut s)
    }
}
/// Ruling K8: a teleport landing is exempt from the spawn fit (`EV_Teleport` reads
/// it for its x, y, sector and angle only, p_telept.c:94-103, 113, 124), so the
/// `telez` room's landing is used whatever its sector's height. The planted
/// `landfit` fault (a test-only model of a port that skips a landing whose sector
/// is lower than the thing's 16, `ceiling - floor < 16`) must keep a landing in a
/// sector of height exactly 16 (`[8, 24]`) and skip one of height 12 (`[8, 20]`,
/// where `ceiling + floor` would read 28).
#[test]
fn the_landfit_fault_skips_a_landing_only_below_height_16() {
    use crate::teleport::Outcome::{NoLanding, Teleported};
    for (heights, with_fault) in [
        ([0, 128], Teleported),
        ([8, 24], Teleported),
        ([8, 20], NoLanding),
    ] {
        assert_eq!(teleport("telez", heights, false), Teleported, "{heights:?}");
        assert_eq!(teleport("telez", heights, true), with_fault, "{heights:?}");
    }
}

/// A crush (`PlaneHost::crush`, p_map.c:1298-1309) spawns `MT_BLOOD` and the
/// damage plan's spawns, all reserved before the damage so a full store
/// refuses the tic with its state kept (the contract of recoverable errors,
/// AGENTS.md). A crusher (WR 73's `do_ceiling`) on the plats room's sector 1 crushes at
/// some tic `T`; with room for the blood the tic succeeds and the blood exists,
/// with the actor store exactly full that same tic is `CombatError::WorkLimit`
/// and the state of tic `T - 1` is kept: the reservation must cover the blood
/// beyond the damage plan's own spawns (none for this 10-damage crush), or the
/// blood spawn would run on a full store.
#[test]
fn a_crush_with_no_free_actor_slot_refuses_the_tic() {
    let play = |spare: u32| {
        let (mut s, _) = crate::wire30_tests::level(true);
        s.start_movers(|m| m.do_ceiling(46, CeilingKind::CrushAndRaise))
            .unwrap();
        let live = s.actors.order().count();
        s.actors.max_slots = live as u32 + spare;
        let idle = [TicCommand::default(); 4];
        for tic in 1..=60 {
            let before = s.snapshot().canonical_bytes();
            match s.advance(idle) {
                Err(e) => return (tic, Err(e), before == s.snapshot().canonical_bytes()),
                Ok(()) if s.actors.order().count() > live => return (tic, Ok(()), true),
                Ok(()) => {}
            }
        }
        panic!("no crush in 60 tics");
    };
    let (crush, result, _) = play(8);
    assert_eq!(result, Ok(()));
    assert_eq!(
        play(0),
        (crush, Err(SimError::Combat(CombatError::WorkLimit)), true)
    );
}
