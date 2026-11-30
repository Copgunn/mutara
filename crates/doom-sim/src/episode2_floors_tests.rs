//! Rust-only tests of wire 30's floors (`crate::episode2_floors`) on the M4a
//! plats room (`crate::wire30_tests::level`), for what no genuine item reaches:
//! the read past `P_GroupLines`' buffer, a bottom texture outside the table, the
//! switch pair of ruling D2 through texture 0, and the ±1,024-unit height domain
//! (decision H3) that stops a `raiseToTexture` floor long before `MAXINT`. The
//! genuine comparisons are `wire30_genuine_tests` (LOWER19, RAISE30, LAC37,
//! RAISE58, LACEARLY, LACFAR, RAISE30Z, RAISE30P, D2EQ, D2NEP, D2NEU). The room:
//! sector 11, the last, has four two-sided lines to sector 0 (27 lines); sector 2
//! (tag 2) has lines with bottom textures `-` and `PLAT1`.
use crate::movers::FloorKind;
use crate::*;

fn floors(s: &Simulation) -> Vec<FloorMove> {
    s.shared_thinker_order()
        .filter_map(ThinkerId::sector)
        .filter_map(|id| match s.sector_thinker(id) {
            Some(SectorThinker::Floor(f)) => Some(*f),
            _ => None,
        })
        .collect()
}
/// The line with special `special` (its tag names the floors started).
fn line(s: &Simulation, special: i16) -> u16 {
    s.world
        .map()
        .linedefs()
        .iter()
        .position(|l| l.special == special)
        .expect("the line") as u16
}
/// A table's expected destination above the floor (map units) or refusal.
type Want = Result<i32, Wire30Stop>;
type Texture = ([u8; 8], i16);
fn start(s: &mut Simulation, line: u16, kind: FloorKind) -> Result<bool, SimError> {
    s.start_movers(|m| m.do_floor_wire30(line, kind))
}

/// Q-p_floor-411 (ruling K6): the line-0 tag (0) names the untagged sectors;
/// with sector 11 at -8 its destination is its own floor, its first two-sided
/// line makes sector 0 (27 lines) the bound, and the search reads past sector
/// 11's four lines, the last of the buffer: [`Wire30Stop::LineBuffer`]. With the
/// planted `lacbound` fault (the bound stays four) it finds no model instead.
#[test]
fn a_37_search_past_the_buffer_refuses() {
    let (mut s, _) = crate::wire30_tests::level(true);
    s.sectors[11].floor = Fixed::from_map_units(-8);
    let error = start(&mut s, 0, FloorKind::LowerAndChange).unwrap_err();
    assert_eq!(error, SimError::Wire30Stop(Wire30Stop::LineBuffer));
    let (mut s, _) = crate::wire30_tests::level(true);
    s.sectors[11].floor = Fixed::from_map_units(-8);
    let started = lines::with_fault(lines::Fault::Lacbound, || {
        start(&mut s, 0, FloorKind::LowerAndChange)
    });
    assert_eq!(started, Ok(true));
    let last = *floors(&s).last().expect("floors");
    assert_eq!(
        (last.sector, last.newspecial),
        (11, crate::episode2_floors::NO_MODEL)
    );
}

/// `raiseToTexture` (p_floor.c:383-391) on sector 2 (bottoms `-` and `PLAT1`)
/// with the table of the test: `PLAT1` missing is [`Wire30Stop::UnknownTexture`]
/// (`R_TextureNumForName` refuses it at load, r_data.c:716-728); texture 0
/// named `SW1COMM`, so `-` is a switch-list texture (p_switch.c:224-262), with
/// `SW2COMM` missing or 100 high is [`Wire30Stop::SwitchTexture`] (ruling D2),
/// and with `SW2COMM` 128 high the floor aims at its floor plus the shortest
/// bottom, `PLAT1`'s 64 (names compared without case); with `PLAT1` 256 high
/// texture 0 counts (128, Q-p_floor-385) and `tex0` skips it (256).
#[test]
fn raise_to_texture_reads_the_table_and_ruling_d2_refuses_unequal_pairs() {
    let cases: [(&[Texture], Want); 4] = [
        (&[(*b"TESTWALL", 128)], Err(Wire30Stop::UnknownTexture)),
        (
            &[(*b"SW1COMM\0", 128), (*b"PLAT1\0\0\0", 64)],
            Err(Wire30Stop::SwitchTexture),
        ),
        (
            &[
                (*b"SW1COMM\0", 128),
                (*b"PLAT1\0\0\0", 64),
                (*b"SW2COMM\0", 100),
            ],
            Err(Wire30Stop::SwitchTexture),
        ),
        (
            &[
                (*b"SW1COMM\0", 128),
                (*b"plat1\0\0\0", 64),
                (*b"SW2COMM\0", 128),
            ],
            Ok(64),
        ),
    ];
    for (table, want) in cases {
        let (mut s, _) = crate::wire30_tests::level(true);
        s.world.texture_heights = Some(table.to_vec());
        let l = line(&s, 20);
        let got = start(&mut s, l, FloorKind::RaiseToTexture).map(|_| {
            let f = floors(&s)[0];
            assert_eq!((f.sector, f.direction), (2, 1));
            f.floordestheight.bits() >> 16
        });
        assert_eq!(got, want.map_err(SimError::from), "{table:?}");
    }
    for (fault, want) in [(false, 128), (true, 256)] {
        let (mut s, _) = crate::wire30_tests::level(true);
        s.world.texture_heights = Some(vec![(*b"TESTWALL", 128), (*b"PLAT1\0\0\0", 256)]);
        let l = line(&s, 20);
        let run = |s: &mut Simulation| start(s, l, FloorKind::RaiseToTexture);
        let started = if fault {
            lines::with_fault(lines::Fault::Tex0, || run(&mut s))
        } else {
            run(&mut s)
        };
        assert_eq!(started, Ok(true));
        assert_eq!(floors(&s)[0].floordestheight, Fixed::from_map_units(want));
    }
}

/// Q-p_floor-374's followed case runs into the simulation's height domain first:
/// a `raiseToTexture` floor aimed 2,000 units up from 1,020 rises a unit a tic
/// and the tic that would set it past 1,024 units refuses with
/// [`MapScaleError::Arithmetic`] (decision H3), the state before it kept; the
/// `floor + speed` overflow near `MAXINT` (ruling K6: stop) is never reached.
#[test]
fn a_raise_to_texture_floor_stops_at_the_height_domain() {
    let (mut s, _) = crate::wire30_tests::level(true);
    s.world.texture_heights = Some(vec![(*b"AASTINKY", 2000), (*b"PLAT1\0\0\0", 2000)]);
    s.sectors[2].floor = Fixed::from_map_units(1020);
    s.sectors[2].ceiling = Fixed::from_map_units(1024);
    let l = line(&s, 20);
    assert_eq!(start(&mut s, l, FloorKind::RaiseToTexture), Ok(true));
    let none = TicCommand::default();
    for tic in 0..10 {
        let before = s.snapshot().canonical_bytes();
        match s.advance([none; 4]) {
            Ok(()) => assert!(s.sectors[2].floor <= Fixed::from_map_units(1024)),
            Err(e) => {
                assert_eq!(e, SimError::MapScale(MapScaleError::Arithmetic));
                assert_eq!(s.snapshot().canonical_bytes(), before);
                assert_eq!((tic, s.sectors[2].floor), (4, Fixed::from_map_units(1024)));
                return;
            }
        }
    }
    panic!("no refusal");
}
