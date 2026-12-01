//! Rejections of the DSIM46 reader (`Diagnostic::decode_episode2_v1`) and of the
//! DSIM45 reader that must not admit wire 30's domains: each case is a capture of
//! the plats room (`crate::wire30_tests::level`) with one field patched, and
//! the baseline capture is asserted readable first, so no case passes vacuously.
//! The expected refusals are the written domains of `validate_movers`,
//! `validate_wire30` and `validate_mover_event` (p_plats.c, p_floor.c, p_switch.c,
//! p_spec.c and p_doors.c as cited there); no genuine engine runs here.
use crate::movers::{FloorKind, FloorMove};
use crate::*;

type Fields = Vec<(String, Vec<u8>)>;
const IDENTITY: Result<u32, DiagnosticError> = Err(DiagnosticError::Identity);

fn fields(s: &Simulation) -> Fields {
    s.snapshot()
        .fields()
        .map(|f| (f.path().to_owned(), f.value().to_vec()))
        .collect()
}
/// The capture of the tic the PLATS1 lift starts (wire 30 or 29), a button live.
fn lift_running(lines: bool) -> Simulation {
    let (mut s, commands) = crate::wire30_tests::level(lines);
    let none = TicCommand::default();
    for c in &commands {
        s.advance([*c, none, none, none]).unwrap();
        let ids = s.shared_thinker_order().filter_map(ThinkerId::sector);
        if ids
            .into_iter()
            .any(|id| matches!(s.sector_thinker(id), Some(SectorThinker::Plat(_))))
        {
            return s;
        }
    }
    panic!("the lift never starts");
}
fn read(version: u32, f: &Fields) -> Result<u32, DiagnosticError> {
    let mut out = b"DSIM".to_vec();
    out.extend(version.to_le_bytes());
    out.extend((f.len() as u64).to_le_bytes());
    for (path, value) in f {
        out.extend((path.len() as u32).to_le_bytes());
        out.extend(path.as_bytes());
        out.extend((value.len() as u64).to_le_bytes());
        out.extend(value);
    }
    let limits = DiagnosticLimits::default();
    if version == 46 {
        Diagnostic::decode_episode2_v1(&out, limits).map(|d| d.version())
    } else {
        Diagnostic::decode_episode1_v7(&out, limits).map(|d| d.version())
    }
}
fn get<'a>(f: &'a Fields, path: &str) -> &'a [u8] {
    &f.iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("{path}"))
        .1
}
fn patched(f: &Fields, path: &str, value: &[u8]) -> Fields {
    let mut f = f.clone();
    f.iter_mut().find(|(p, _)| p == path).unwrap().1 = value.to_vec();
    f
}
/// The slot of the first thinker record of `kind`.
fn slot(f: &Fields, kind: u8) -> usize {
    (0..)
        .find(|i| {
            f.iter()
                .any(|(p, v)| *p == format!("sector_thinker.{i}.kind") && v == &[kind])
        })
        .unwrap()
}
/// `version` reads `f`, and refuses `f` with `path` set to `value` as `Identity`.
fn refuses(version: u32, f: &Fields, path: &str, value: &[u8]) {
    assert_eq!(read(version, f), Ok(version), "the baseline");
    assert_eq!(read(version, &patched(f, path, value)), IDENTITY, "{path}");
}

/// A plat other than a raiseToNearestAndChange one (type 3) or a raiseAndChange
/// one (type 2) must have `low <= high` (p_plats.c:197-205 is the only place
/// `low` stays unwritten): the downWaitUpStay lift with `high` below `low`.
#[test]
fn a_down_wait_up_stay_plat_with_low_above_high_is_refused() {
    let f = fields(&lift_running(true));
    let at = slot(&f, 6);
    let low = i32::from_le_bytes(
        get(&f, &format!("sector_thinker.{at}.low"))
            .try_into()
            .unwrap(),
    );
    refuses(
        46,
        &f,
        &format!("sector_thinker.{at}.high"),
        &(low - 1).to_le_bytes(),
    );
}

/// A kind-9 record (a ceiling) exists only on DSIM46: the DSIM45 reader refuses
/// the lift's record with its `kind` byte 6 patched to 9.
#[test]
fn a_ceiling_record_is_refused_outside_dsim46() {
    let f = fields(&lift_running(false));
    refuses(
        45,
        &f,
        &format!("sector_thinker.{}.kind", slot(&f, 6)),
        &[9],
    );
}

/// `sector.N.special` is the map's special, or 0 where a DSIM46 plat or floor
/// cleared it, or one of the map's own specials (14, 37 and 59 copy another
/// sector's, p_plats.c:197-205, p_floor.c:241-243, 368-369): no sector of the
/// plats room has special 99.
#[test]
fn a_sector_special_outside_the_maps_is_refused() {
    let f = fields(&crate::wire30_tests::level(true).0);
    refuses(46, &f, "sector.0.special", &99_i16.to_le_bytes());
}

/// A line special reads as its map value, or 0 where a W1, S1 or G1 line cleared
/// itself; the SR lift 62 never clears (p_switch.c keeps a repeatable switch).
#[test]
fn a_repeatable_switch_that_reads_as_cleared_is_refused() {
    let f = fields(&lift_running(true));
    assert_eq!(get(&f, "line.46.special"), 62_i16.to_le_bytes());
    refuses(46, &f, "line.46.special", &[0, 0]);
}

/// A live button's line must have special 63, 61 or (DSIM39 and later) 46, 62 or
/// 70 (p_switch.c `P_StartButton` callers): the button moved to a line with no
/// special, with its `soundorg` matching that line's front sector, is refused.
#[test]
fn a_button_on_a_line_with_no_switch_special_is_refused() {
    let f = fields(&lift_running(true));
    let (lines, sides) = (get(&f, "map.linedefs"), get(&f, "map.sidedefs"));
    let word = |b: &[u8], at: usize| u16::from_le_bytes([b[at], b[at + 1]]);
    let line = (0..lines.len() / 14)
        .find(|&l| l != 46 && word(lines, 14 * l + 6) == 0)
        .unwrap();
    let side = usize::from(word(lines, 14 * line + 10));
    let origin = &sides[30 * side + 28..30 * side + 30];
    let g = patched(&f, "button.0.soundorg", origin);
    let g = patched(&g, "button.0.line", &(line as u16).to_le_bytes());
    assert_eq!(read(46, &f), Ok(46), "the baseline");
    assert_eq!(read(46, &g), IDENTITY);
}

/// `crush` is exactly `raiseFloorCrush` (p_floor.c:287, 317-318): a raiseFloor
/// with `crush` 1 and a raiseFloorCrush with `crush` 0 are refused.
#[test]
fn a_floor_record_crushes_only_for_raise_floor_crush() {
    for (kind, crush) in [(FloorKind::RaiseFloor, 1), (FloorKind::RaiseFloorCrush, 0)] {
        let (mut s, _) = crate::wire30_tests::level(true);
        s.start_movers(|m| {
            let floor = FloorMove::new(4, kind, Fixed::from_map_units(48));
            m.store.spawn_sector(SectorThinker::Floor(floor))?;
            Ok(())
        })
        .unwrap();
        let f = fields(&s);
        refuses(
            46,
            &f,
            &format!("sector_thinker.{}.crush", slot(&f, 7)),
            &[crush],
        );
    }
}

/// Mover event sub-tag 5 (a mover created) names the kind 5-7, or 9 on DSIM46:
/// the lift's event with kind 8 is refused on DSIM46 and with kind 9 on DSIM45.
#[test]
fn a_mover_created_event_names_a_kind_of_its_wire() {
    for (version, lines, kind) in [(46, true, 8), (45, false, 9)] {
        let f = fields(&lift_running(lines));
        let (path, event) = f
            .iter()
            .find(|(p, v)| p.starts_with("events.last.") && v.starts_with(&[26, 5]))
            .unwrap();
        let mut event = event.clone();
        event[14] = kind;
        refuses(version, &f, path, &event);
    }
}
