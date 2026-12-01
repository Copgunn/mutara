//! Rejections of the DSIM46 reader's ceiling, slot and texture-table rules
//! (`Diagnostic::decode_episode2_v1`, `validate_wire30`), review finding 4: each
//! case is a capture of a 32-sector strip (`crate::heights_room`, the player in
//! the last sector) under wire 30 with ceilings or a plat spawned in-crate, the
//! baseline asserted readable first and then one field patched. Expected
//! refusals are the C invariants the reader states (p_ceilng.c:131-154, 205-263,
//! 295-331, p_doors.c:426-433, p_plats.c:288-299, r_data.c:718-728); no genuine
//! engine runs here.
use crate::movers::{PlatStatus, PlatType};
use crate::*;

type Fields = Vec<(String, Vec<u8>)>;
const IDENTITY: Result<u32, DiagnosticError> = Err(DiagnosticError::Identity);

/// The strip, its texture table (each sidedef texture and the registered switch
/// list, 128 high) and the thinkers of `spawn`.
fn strip(spawn: &[SectorThinker]) -> Fields {
    let spans: Vec<i16> = (0..=32).map(|k| -512 + 32 * k).collect();
    let room = crate::heights_room::HeightsRoom::new(&spans, &[[0, 128]; 32])
        .with_things(&[[496, 480, 90, 1, 7]]);
    let map = room.map();
    let mut table: TextureHeights = Vec::new();
    let names = map.sidedefs().iter().flat_map(|s| s.textures);
    let names = names.map(|n| *n.as_bytes()).chain(
        lines::switch_pairs(GameMode::Registered)
            .flatten()
            .map(|n| std::array::from_fn(|k| n.get(k).copied().unwrap_or(0))),
    );
    for name in names {
        if name[0] != b'-' && !table.iter().any(|t| t.0 == name) {
            table.push((name, 128));
        }
    }
    let mut s = Simulation::original_player_episode2_v1_level_at(
        map,
        1,
        Skill::Medium,
        GameParameters::default(),
        table,
        GameMode::Registered,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("the strip loads");
    s.actors.max_sector_slots = 64;
    s.start_movers(|m| {
        for t in spawn {
            m.store.spawn_sector(*t)?;
        }
        Ok(())
    })
    .unwrap();
    s.snapshot()
        .fields()
        .map(|f| (f.path().to_owned(), f.value().to_vec()))
        .collect()
}
/// A running (or, `direction` 0, stopped) crusher on `sector`, tag 0.
fn ceiling(sector: u16, kind: CeilingKind, direction: i32, slot: u8) -> SectorThinker {
    SectorThinker::Ceiling(Ceiling {
        sector,
        kind,
        bottomheight: Fixed::from_map_units(8),
        topheight: Fixed::from_map_units(128),
        speed: Fixed::from_map_units(if kind == CeilingKind::CrushAndRaise {
            1
        } else {
            2
        }),
        direction,
        tag: 0,
        olddirection: if direction == 0 { -1 } else { 0 },
        active_slot: slot,
    })
}
/// Crushers 0..n on sectors 0..n, slots 0..30, the 31st at 255.
fn crushers(n: u16) -> Vec<SectorThinker> {
    let slot = |k: u16| u8::try_from(k).ok().filter(|&k| k < 30).unwrap_or(255);
    (0..n)
        .map(|k| ceiling(k, CeilingKind::CrushAndRaise, -1, slot(k)))
        .collect()
}
fn read(f: &Fields) -> Result<u32, DiagnosticError> {
    let mut out = b"DSIM".to_vec();
    out.extend(46_u32.to_le_bytes());
    out.extend((f.len() as u64).to_le_bytes());
    for (path, value) in f {
        out.extend((path.len() as u32).to_le_bytes());
        out.extend(path.as_bytes());
        out.extend((value.len() as u64).to_le_bytes());
        out.extend(value);
    }
    Diagnostic::decode_episode2_v1(&out, DiagnosticLimits::default()).map(|d| d.version())
}
/// The path of field `name` of the sector-thinker record on `sector`.
fn on(f: &Fields, sector: u16, name: &str) -> String {
    let slot = (0..)
        .find(|i| {
            f.iter().any(|(p, v)| {
                *p == format!("sector_thinker.{i}.sector") && v == &sector.to_le_bytes()
            })
        })
        .unwrap();
    format!("sector_thinker.{slot}.{name}")
}
/// `f` reads; with `path` set to `value` it is refused as `want`.
fn refuses(f: &Fields, path: &str, value: &[u8], want: Result<u32, DiagnosticError>) {
    assert_eq!(read(f), Ok(46), "the baseline");
    let mut g = f.clone();
    g.iter_mut().find(|(p, _)| p == path).expect(path).1 = value.to_vec();
    assert_eq!(read(&g), want, "{path}");
}

/// One field of a valid ceiling record made one the C cannot hold: its slot
/// past the 30 (p_ceilng.c:251-263) or 255 with fewer than 30 held; a speed of
/// the other type (3: 65536, 8192; 4: 131072; p_ceilng.c:131, 154, 217, 230;
/// the ±1 of a DR use is either's); a stopped ceiling whose `olddirection` is 0
/// (`EV_CeilingCrushStop` stores the nonzero direction, p_ceilng.c:320-331).
/// The slot-30 row's only false operand is the last of the record's rule.
#[test]
fn a_ceiling_record_the_c_cannot_hold_is_refused() {
    use CeilingKind::{CrushAndRaise as Slow, FastCrushAndRaise as Fast};
    let speed = |bits: i32| bits.to_le_bytes();
    for (kind, direction, field, value) in [
        (Slow, -1, "active_slot", vec![30]),
        (Slow, -1, "active_slot", vec![255]),
        (Fast, -1, "speed", speed(65536).to_vec()),
        (Fast, -1, "speed", speed(8192).to_vec()),
        (Slow, -1, "speed", speed(131072).to_vec()),
        (Slow, 0, "olddirection", speed(0).to_vec()),
    ] {
        let f = strip(&[ceiling(3, kind, direction, 0)]);
        refuses(&f, &on(&f, 3, field), &value, IDENTITY);
    }
    for (kind, speed) in [
        (Slow, 1_i32),
        (Slow, -1),
        (Fast, -1),
        (Fast, 1),
        (Slow, 8192),
    ] {
        let mut f = strip(&[ceiling(3, kind, -1, 0)]);
        let path = on(&f, 3, "speed");
        f.iter_mut().find(|(p, _)| *p == path).unwrap().1 = speed.to_le_bytes().to_vec();
        assert_eq!(read(&f), Ok(46), "{kind:?} at speed {speed}");
    }
}

/// An `activeceilings` or `activeplats` slot holds one thinker
/// (`P_AddActiveCeiling`, `P_AddActivePlat` take a NULL slot, p_ceilng.c:251-263,
/// p_plats.c:288-299): a second ceiling on the first's slot is refused; a plat
/// always finds a slot or stops the game (p_plats.c:298), so a plat with 255 is
/// refused.
#[test]
fn a_shared_slot_and_a_slotless_plat_are_refused() {
    let f = strip(&crushers(2));
    refuses(&f, &on(&f, 1, "active_slot"), &[0], IDENTITY);
    let plat = SectorThinker::Plat(Plat {
        sector: 5,
        kind: PlatType::PerpetualRaise,
        status: PlatStatus::InStasis,
        count: 0,
        low: Fixed::ZERO,
        high: Fixed::ZERO,
        oldstatus: PlatStatus::Up,
        tag: 0,
        active_slot: 0,
    });
    let f = strip(&[plat]);
    refuses(&f, &on(&f, 5, "active_slot"), &[255], IDENTITY);
}

/// With the 30 slots held, the 31st ceiling has none (255, Q-p_ceilng-251) and
/// is read; no stop line finds it (p_ceilng.c:295-305, 320-331), so it with an
/// `olddirection` written is refused, and so is a capture where a held ceiling
/// also reads 255 (a slot is then free).
#[test]
fn a_slotless_ceiling_is_read_only_beside_thirty_held_and_never_stopped() {
    let f = strip(&crushers(31));
    refuses(
        &f,
        &on(&f, 30, "olddirection"),
        &1_i32.to_le_bytes(),
        IDENTITY,
    );
    refuses(&f, &on(&f, 0, "active_slot"), &[255], IDENTITY);
}

/// The texture table names every sidedef texture and every texture of the
/// mode's switch list (`R_TextureNumForName` stops the game otherwise,
/// r_data.c:718-728; p_setup.c:456-458, p_switch.c:144-145): without the
/// strip's wall texture, or without `SW1BLUE` in registered, the capture is
/// refused; retail's list has no `SW1BLUE` (p_switch.c:113-119), so the second
/// table is read when the game mode is retail.
#[test]
fn a_texture_table_without_a_name_the_load_needs_is_refused() {
    let f = strip(&[]);
    let table = f.iter().find(|(p, _)| p == "map.texture_heights").unwrap();
    let without = |name: &[u8]| -> Vec<u8> {
        let keep = |r: &&[u8]| r[..8].iter().take_while(|&&b| b != 0).ne(name.iter());
        table.1.chunks(10).filter(keep).flatten().copied().collect()
    };
    let wall = f
        .iter()
        .find(|(p, _)| p == "map.sidedefs")
        .map(|(_, v)| {
            v[20..28]
                .iter()
                .take_while(|&&b| b != 0)
                .copied()
                .collect::<Vec<u8>>()
        })
        .unwrap();
    assert_eq!(read(&f), Ok(46));
    for name in [&wall[..], b"SW1BLUE"] {
        let short = without(name);
        assert_eq!(
            short.len(),
            table.1.len() - 10,
            "{name:?} once in the table"
        );
        refuses(&f, "map.texture_heights", &short, IDENTITY);
    }
    let mut retail = f.clone();
    retail
        .iter_mut()
        .find(|(p, _)| p == "actors.game_mode")
        .unwrap()
        .1 = vec![3];
    refuses(&retail, "map.texture_heights", &without(b"SW1BLUE"), Ok(46));
}
