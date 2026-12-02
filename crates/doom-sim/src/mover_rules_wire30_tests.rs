//! Wire 30's load rules (`mover_rules::validate_episode2_lines`) on synthetic
//! `HeightsRoom` strips: the rules are below the public API (the constructor adds
//! geometry and texture rules), so each is shown on the rule function itself.
//! Expected values come from the rule text in `mover_rules.rs` (rules 3 and 4c,
//! the neighbourless floors, the `reachable` fixpoint docs) and the cited C
//! (p_floor.c, p_plats.c, p_doors.c, p_spec.c), never from Rust output.
use crate::heights_room::{Fault, HeightsRoom};
use crate::mover_rules::validate_episode2_lines as wire30;
use crate::mover_rules::{Family, MoverAdmission, validate_episode1_walk_exits as wire29};
use crate::*;

const SAT: i32 = i16::MAX as i32;

fn load(
    room: &HeightsRoom,
    rules: fn(&doom_map::Map) -> Result<MoverAdmission, SimError>,
) -> Result<MoverAdmission, SimError> {
    rules(&room.map())
}
/// One sector, line 1 (one-sided) tagged: the tagged sector has no neighbour.
fn lone(special: i16) -> HeightsRoom {
    HeightsRoom::new(&[-512, 512], &[[0, 128]])
        .clone_with(&[Fault::TaggedSpecial(1, special, 1), Fault::SectorTag(0, 1)])
}
/// A strip [0,132] [0,128] [0,132]: the middle sector is the target.
fn strip(special: i16) -> HeightsRoom {
    HeightsRoom::new(&[-512, -128, 128, 512], &[[0, 132], [0, 128], [0, 132]])
        .clone_with(&[Fault::TaggedSpecial(1, special, 1), Fault::SectorTag(1, 1)])
}
fn mover_neighbor() -> Option<SimError> {
    Some(SimError::MapScale(MapScaleError::MoverNeighbor))
}

/// Rule 3 (`mover_rules.rs` Kinds::neighbourless): a mover sector with no
/// neighbour is refused, except the floors 19, 102, 37, 58, 59 and 30, which
/// read no neighbour search that starts from nothing. Rejecting rows: every other
/// admitted kind alone in a one-sided room (also 20 and 56, the plat and
/// raiseFloorCrush kinds) is `MoverNeighbor`; the crushers 73 and 77 have no family
/// and load. Accepting rows (no rejecting input tells a stricter `neighbourless`
/// apart, since it only adds refusals): the neighbourless floors load as a Floor.
#[test]
fn a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor() {
    assert!(load(&HeightsRoom::new(&[-512, 512], &[[0, 128]]), wire30).is_ok());
    for special in [3, 75, 29, 61, 10, 21, 14, 87, 24, 56, 20] {
        assert_eq!(
            load(&lone(special), wire30).err(),
            mover_neighbor(),
            "{special}"
        );
    }
    for special in [19, 102, 37, 30, 58, 59] {
        let a = load(&lone(special), wire30).unwrap_or_else(|e| panic!("{special}: {e:?}"));
        assert_eq!(a.family, [Some(Family::Floor)], "{special}");
    }
    for special in [73, 77] {
        let a = load(&lone(special), wire30).unwrap();
        assert_eq!((a.family, a.movers), (vec![None], 0), "{special}");
    }
}

/// Rule 4c: a door target with a self-referencing line is refused; 3, 75, 29 and
/// 61 are doors, the plats and floors are not.
#[test]
fn a_self_referencing_wire_30_door_is_refused_and_other_targets_are_not() {
    for (special, door) in [
        (3, true),
        (75, true),
        (29, true),
        (61, true),
        (10, false),
        (14, false),
        (87, false),
        (19, false),
        (37, false),
        (24, false),
        (56, false),
        (58, false),
    ] {
        let two = HeightsRoom::new(&[-512, 0, 512], &[[0, 128]; 2])
            .clone_with(&[Fault::TaggedSpecial(1, special, 1), Fault::SectorTag(0, 1)]);
        load(&two, wire30).unwrap_or_else(|e| panic!("{special}: {e:?}"));
        let refused = load(&two.clone_with(&[Fault::SelfReferencing(0)]), wire30);
        let want = door.then_some(SimError::MapScale(MapScaleError::SelfReferencingDoor));
        assert_eq!(refused.err(), want, "{special}");
    }
}

/// Rule 1 on wire 30: 39 (refused in every wire, decision I1) is `Specials`,
/// and the 23 new specials are refused under wire 29's rules (73 shown).
#[test]
fn unadmitted_specials_are_refused_and_wire_29_refuses_the_new_ones() {
    let specials = Some(SimError::Pursuit(PursuitError::Specials));
    assert!(load(&lone(73), wire30).is_ok());
    assert_eq!(load(&lone(39), wire30).err(), specials);
    assert_eq!(load(&lone(73), wire29).err(), specials);
    assert!(load(&lone(0), wire29).is_ok());
}

/// The admission of each wire 30 kind alone on the [0,132] [0,128] [0,132] strip,
/// from the `reachable` docs: (specials, reach, delta, family). 3 and 75 close to
/// the floor (delta 2, door top 128 over 128), 29 and 61 are normal and open
/// doors (2), the lift 10/21 sinks 4 (lift30), 14, 58, 59 and 30 raise to
/// the saturation clamp, 24 and 56 raise to the own ceiling, 87 and 19, 102, 37 move
/// at 1 within the neighbours' floors, 18 raises to the nearest floor and 20 and 22 change (1), and the crushers have delta 2 and no family.
#[test]
fn each_wire_30_kind_has_its_family_reach_and_delta() {
    use Family::{Door, Floor, Plat};
    let rows: [(&[i16], i32, i32, Option<Family>); 9] = [
        (&[3, 75, 29, 61], 132, 2, Some(Door)),
        (&[10, 21], 132, 4, Some(Plat)),
        (&[14], SAT, 1, Some(Plat)),
        (&[87], 132, 1, Some(Plat)),
        (&[19, 102, 37], 132, 1, Some(Floor)),
        (&[24, 56, 18], 132, 1, Some(Floor)),
        (&[20, 22], 132, 1, Some(Plat)),
        (&[58, 59, 30], SAT, 1, Some(Floor)),
        (&[73, 77], 132, 2, None),
    ];
    for (specials, hi, delta, family) in rows {
        for &special in specials {
            let a = load(&strip(special), wire30).unwrap_or_else(|e| panic!("{special}: {e:?}"));
            let want = (vec![None, family, None], usize::from(family.is_some()));
            assert_eq!((a.reach, a.delta), ([0, hi], delta), "{special}");
            assert_eq!((a.family, a.movers), want, "{special}");
        }
    }
}

type Trio = (
    [[i16; 2]; 3],
    Vec<(usize, i16, i16)>,
    Vec<(usize, i16)>,
    [i32; 2],
    i32,
);
/// Three sectors [A, B, C] (sectors 0, 1, 2) with the tagged lines `(line, special,
/// tag)` and the sector tags `(sector, tag)` of `row`.
fn trio(row: &Trio) -> HeightsRoom {
    let mut faults: Vec<_> = row
        .1
        .iter()
        .map(|&(l, s, t)| Fault::TaggedSpecial(l, s, t))
        .collect();
    faults.extend(row.2.iter().map(|&(s, t)| Fault::SectorTag(s, t)));
    HeightsRoom::new(&[-512, -128, 128, 512], &row.0).clone_with(&faults)
}

/// The `reachable` fixpoint with a wire 30 kind beside another mover, hand-derived
/// from its docs (heights of A, B, C; lines; sector tags; reach; delta):
/// - close (3) at B beside an SR door A: B closes to its floor 40, so A's top is
///   min(c_B) - 4 = 36 and delta = max(124 - 36, 128 - 32) = 96;
/// - a crusher B beside an SR door A: B's ceiling falls to 0 + 8, A's top is 4,
///   delta 120; a lone crusher B [124, 128] raises its ceiling bound to 124 + 8 = 132;
/// - raise (24, 56) B beside a turbo A: B's floor widens to 128, A turbos to
///   128 + 8, so reach 136 and delta 136;
/// - B with turbo (36) and one of lift30 (10), lowest (38) or lac (37), between
///   A at -40 and C at 16: the lowest floor -40 and the turbo target 16 + 8,
///   so reach [-40, 128] and delta 24 + 40 = 64.
#[test]
fn wire_30_kinds_widen_the_reachable_heights_beside_other_movers() {
    let sr = vec![(0, 2), (1, 1)];
    let mut rows: Vec<Trio> = vec![
        (
            [[60, 100], [40, 128], [0, 100]],
            vec![(1, 29, 2), (2, 3, 1)],
            sr.clone(),
            [0, 128],
            96,
        ),
        (
            [[10, 100], [0, 128], [10, 100]],
            vec![(1, 29, 2), (2, 73, 1)],
            sr.clone(),
            [0, 128],
            120,
        ),
        (
            [[0, 100], [124, 128], [0, 100]],
            vec![(2, 73, 1)],
            vec![(1, 1)],
            [0, 132],
            2,
        ),
    ];
    for special in [24, 56] {
        rows.push((
            [[0, 128]; 3],
            vec![(1, 36, 2), (2, special, 1)],
            sr.clone(),
            [0, 136],
            136,
        ));
    }
    for special in [10, 38, 37] {
        let lines = vec![(1, 36, 1), (2, special, 1)];
        rows.push((
            [[-40, 128], [0, 128], [16, 128]],
            lines,
            vec![(1, 1)],
            [-40, 128],
            64,
        ));
    }
    for (i, row) in rows.iter().enumerate() {
        let a = load(&trio(row), wire30).unwrap_or_else(|e| panic!("{i}: {e:?}"));
        assert_eq!((a.reach, a.delta), (row.3, row.4), "row {i}");
    }
}

/// Rule 5 on wire 30 (p_spec.h `MAXPLATS` 30): sectors moved by WR 88 (a lift) count
/// and the 31st is `MoverCount`; and the load count of reusable switch lines (16,
/// `MAXBUTTONS`, p_switch.c:189) is wire 29's alone, since wire 30 refuses the tic of
/// a 17th button instead (ruling K8): 16 SR 70 lines load under both rules, 17
/// only under wire 30.
#[test]
fn the_plat_count_is_30_and_the_switch_line_count_is_wire_29s() {
    let strip = |n: usize| {
        HeightsRoom::new(
            &(-512..).step_by(64).take(n + 1).collect::<Vec<_>>(),
            &vec![[0, 128]; n],
        )
    };
    let plats = |n: i16| {
        let mut faults = vec![Fault::TaggedSpecial(1, 88, 1)];
        faults.extend((0..n).map(|k| Fault::SectorTag(k as usize, 1)));
        strip(32).clone_with(&faults)
    };
    assert!(load(&plats(30), wire30).is_ok());
    assert_eq!(
        load(&plats(31), wire30).err(),
        Some(SimError::MapScale(MapScaleError::MoverCount))
    );
    let switches = |n: usize| {
        let mut faults: Vec<_> = (1..=n).map(|l| Fault::TaggedSpecial(l, 70, 1)).collect();
        faults.push(Fault::SectorTag(0, 1));
        strip(9).clone_with(&faults)
    };
    for rules in [wire29, wire30] {
        assert!(load(&switches(16), rules).is_ok());
    }
    assert_eq!(
        load(&switches(17), wire29).err(),
        Some(SimError::MapScale(MapScaleError::MoverCount))
    );
    assert!(load(&switches(17), wire30).is_ok());
}

/// `validate_diagonal_geometry_with(map, inert)` admits the flag bits `inert` as
/// well as the known ones (`HEIGHTS_LINE_FLAGS | ML_TWOSIDED`), a union: a line with
/// ML_BLOCKING (1) loads with `inert` 1 as without, and a two-sided line (flags 4)
/// loads with `inert` 4, which must not take the known bit away; bit 9 (0x200) is
/// refused without `inert` and admitted with it (`Geometry` for the refusal). Only
/// an overlapping `inert` tells a union from an exclusive-or apart; no wire passes
/// one (wire 30 passes 0xfe00), so these rows are accepting rows.
#[test]
fn the_inert_flag_bits_are_admitted_beside_the_known_ones() {
    use crate::player_map_scale::validate_diagonal_geometry_with as geometry;
    let one =
        |flags| HeightsRoom::new(&[-512, 512], &[[0, 128]]).clone_with(&[Fault::Flags(1, flags)]);
    let two = HeightsRoom::new(&[-512, 0, 512], &[[0, 128]; 2]);
    let rows = [
        (one(1), 0, true),
        (one(1), 1, true),
        (one(0x200), 0, false),
        (one(0x200), 0x200, true),
        (two, 4, true),
    ];
    for (i, (room, inert, ok)) in rows.into_iter().enumerate() {
        let result = geometry(&room.map(), inert);
        assert_eq!(result.is_ok(), ok, "row {i}");
        if !ok {
            assert_eq!(
                result.err(),
                Some(SimError::MapScale(MapScaleError::Geometry))
            );
        }
    }
}
