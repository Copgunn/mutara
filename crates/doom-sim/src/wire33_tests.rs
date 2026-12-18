//! Wire 33 (`PlayerMonstersEpisode2V4`, DSIM49): Rust-only tests of the policy's
//! predicates against wire 32's, of the DSIM49 writer against DSIM48 on the same
//! play, and of the DSIM49 reader's own code. No genuine engine runs here
//! (`wire33_genuine_tests` compares with it); the map is the M4a plats room of
//! `wire30_tests`, with its demo PLATS1.
use crate::*;

type P = OriginalExecutionProfile;
const V3: P = P::PlayerMonstersEpisode2V3;
const V4: P = P::PlayerMonstersEpisode2V4;

/// A `has_*` predicate of `OriginalExecutionProfile`.
type Predicate = fn(P) -> bool;
/// Every `has_*` predicate's name and function.
const PREDICATES: [(&str, Predicate); 36] = [
    ("has_player_armor", P::has_player_armor),
    ("has_player_bonuses", P::has_player_bonuses),
    ("has_monsters", P::has_monsters),
    ("has_imps", P::has_imps),
    ("has_map_scale", P::has_map_scale),
    ("has_heights", P::has_heights),
    ("has_diagonals", P::has_diagonals),
    ("has_real_map", P::has_real_map),
    ("has_specials", P::has_specials),
    ("has_movers", P::has_movers),
    ("has_e1m1", P::has_e1m1),
    ("has_barrels", P::has_barrels),
    ("has_level", P::has_level),
    ("has_episode1", P::has_episode1),
    ("has_episode1_v2", P::has_episode1_v2),
    ("has_teleport", P::has_teleport),
    ("has_baron", P::has_baron),
    ("has_boss_death", P::has_boss_death),
    ("has_hard_skill", P::has_hard_skill),
    ("has_bite_on_lunging_body", P::has_bite_on_lunging_body),
    ("has_sound_records", P::has_sound_records),
    ("has_carried_start", P::has_carried_start),
    ("has_wrapping_intercept", P::has_wrapping_intercept),
    ("has_easy_skills", P::has_easy_skills),
    ("has_monster_escape_witness", P::has_monster_escape_witness),
    ("has_nightmare", P::has_nightmare),
    ("has_lines", P::has_lines),
    ("has_things", P::has_things),
    ("has_episode2_monsters", P::has_episode2_monsters),
    ("has_bite_on_shadowed_body", P::has_bite_on_shadowed_body),
    ("has_world_pickups", P::has_world_pickups),
    ("has_player_body", P::has_player_body),
    ("has_physical_player", P::has_physical_player),
    ("has_player_weapons", P::has_player_weapons),
    ("has_weapon_pack", P::has_weapon_pack),
    ("has_player_commands", P::has_player_commands),
];

/// Wire 33 is wire 32 in every predicate but `has_bite_on_shadowed_body`, which
/// holds for wire 33 alone; its id is 33 and its context
/// `PLAYER-MONSTERS-EPISODE2-4-v1`, as long as wire 32's.
#[test]
fn wire_33_is_wire_32_plus_the_bite_on_a_shadowed_body() {
    assert_eq!((V3.wire_id(), V4.wire_id()), (32, 33));
    assert_eq!(V4.context_schema(), b"PLAYER-MONSTERS-EPISODE2-4-v1");
    assert_eq!(V4.context_schema().len(), V3.context_schema().len());
    let all = crate::wire32_reader_mutation_tests::PROFILES;
    for (name, has) in PREDICATES {
        if name == "has_bite_on_shadowed_body" {
            assert!(has(V4) && all.iter().all(|&p| !has(p)), "{name}");
        } else {
            assert_eq!(has(V4), has(V3), "{name}");
        }
    }
}

/// The five terms of the bite's allowed flag set are disjoint: the player's
/// spawn flags (info.c:1130), `MF_JUSTHIT`, `MF_JUSTATTACKED`, `MF_SHADOW` and
/// `MF_CORPSE` (p_mobj.h:120-193).
#[test]
fn the_shadow_term_is_disjoint_from_the_other_allowed_flags() {
    use crate::original_player::{MF_CORPSE, MF_JUSTHIT, MF_SHADOW};
    let player = crate::identity::OriginalActorType::MT_PLAYER
        .descriptor()
        .flags;
    let others = [
        player,
        MF_JUSTHIT,
        player_commands::MF_JUSTATTACKED,
        MF_CORPSE,
    ];
    assert_eq!(MF_SHADOW, 0x40000);
    assert!(others.iter().all(|t| t & MF_SHADOW == 0));
}

/// The byte ranges of a DSIM capture that name the wire: the version word and
/// the values of `profile` and `context.schema`.
pub(crate) fn naming_ranges(bytes: &[u8]) -> [std::ops::Range<usize>; 3] {
    let word = |at: usize, n: usize| {
        let mut b = [0; 8];
        b[..n].copy_from_slice(&bytes[at..at + n]);
        u64::from_le_bytes(b) as usize
    };
    let (mut at, mut values) = (16, Vec::new());
    for _ in 0..word(8, 8) {
        let path = &bytes[at + 4..at + 4 + word(at, 4)];
        at += 4 + path.len();
        let value = at + 8..at + 8 + word(at, 8);
        if path == b"profile" || path == b"context.schema" {
            values.push(value.clone());
        }
        at = value.end;
    }
    assert_eq!(at, bytes.len());
    let [p, c]: [_; 2] = values.try_into().expect("profile and context.schema");
    [4..8, p, c]
}
/// A wire 33 capture's bytes are a wire 32 capture's of the same state but for
/// the version word (49, 48), `profile` (33, 32) and `context.schema`, at the
/// same byte ranges.
pub(crate) fn assert_three_values_differ(b49: &[u8], b48: &[u8]) {
    assert_eq!(b49.len(), b48.len());
    let ranges = naming_ranges(b48);
    assert_eq!(naming_ranges(b49), ranges);
    for (i, (x, y)) in b49.iter().zip(b48).enumerate() {
        if !ranges.iter().any(|r| r.contains(&i)) {
            assert_eq!(x, y, "byte {i}");
        }
    }
    let [v, p, c] = ranges;
    assert_eq!(
        (&b48[v.clone()], &b49[v]),
        (&[48, 0, 0, 0][..], &[49, 0, 0, 0][..])
    );
    assert_eq!(
        (&b48[p.clone()], &b49[p]),
        (&[32, 0, 0, 0][..], &[33, 0, 0, 0][..])
    );
    assert_eq!(
        (&b48[c.clone()], &b49[c]),
        (V3.context_schema(), V4.context_schema())
    );
}

fn reference(path: &str) -> Vec<u8> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    std::fs::read(root.join(path)).expect(path)
}
/// The plats room (`wire30_tests`' texture table) under `policy`, episode 1, and
/// PLATS1's commands.
fn plats(policy: P) -> (Simulation, Vec<TicCommand>) {
    let (h, d) = demo::parse_demo_episode1_v4(&reference("m4a_scripts/PLATS1.lmp"), 1).unwrap();
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let bytes = reference("m4a_wads/plats.wad");
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let map = doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map");
    let mut t = vec![
        (*b"AASTINKY", 72),
        (*b"STARTAN3", 128),
        (*b"STARTAN2", 128),
        (*b"PLAT1\0\0\0", 64),
    ];
    for name in lines::switch_pairs(GameMode::Registered).flatten() {
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name);
        t.push((n, 128));
    }
    let build = if policy == V4 {
        Simulation::original_player_episode2_v4_level_at
    } else {
        Simulation::original_player_episode2_v3_level_at
    };
    let (none, new) = (MapContextOptions::default(), LevelStart::NewGame);
    let s = build(
        map,
        1,
        1,
        skill,
        h.parameters,
        t,
        GameMode::Registered,
        none,
        new,
        0,
    );
    (s.expect("the room loads"), d.commands)
}

/// On every capture of PLATS1, wire 33's DSIM49 bytes are wire 32's DSIM48 bytes
/// but for the three values, each reader reads its own version, and each refuses
/// the other's by its version.
#[test]
fn dsim49_is_dsim48_but_for_the_three_values_on_every_capture() {
    let limits = DiagnosticLimits::default();
    let ((mut s3, commands), (mut s4, _)) = (plats(V3), plats(V4));
    let none = TicCommand::default();
    for (tic, c) in std::iter::once(None)
        .chain(commands.iter().map(Some))
        .enumerate()
    {
        if let Some(c) = c {
            s3.advance([*c, none, none, none])
                .expect("wire 32 plays PLATS1");
            s4.advance([*c, none, none, none])
                .expect("wire 33 plays PLATS1");
        }
        let (b48, b49) = (
            s3.snapshot().canonical_bytes(),
            s4.snapshot().canonical_bytes(),
        );
        assert_three_values_differ(&b49, &b48);
        assert_eq!(
            Diagnostic::decode_episode2_v4(&b49, limits).map(|d| d.version()),
            Ok(49),
            "{tic}"
        );
        assert_eq!(
            Diagnostic::decode_episode2_v3(&b48, limits).map(|d| d.version()),
            Ok(48),
            "{tic}"
        );
        assert_eq!(
            Diagnostic::decode_episode2_v3(&b49, limits).err(),
            Some(DiagnosticError::Version(49))
        );
        assert_eq!(
            Diagnostic::decode_episode2_v4(&b48, limits).err(),
            Some(DiagnosticError::Version(48))
        );
    }
    assert!(commands.len() > 100, "{}", commands.len());
}

/// The DSIM49 reader's own code: its version and policy. A DSIM49 frame naming
/// wire 32 by `profile` or by `context.schema` is refused, as is a DSIM48 frame
/// relabelled 49 and a DSIM49 frame relabelled 48; the general and the older
/// readers refuse 49 by its version.
#[test]
fn the_dsim49_reader_refuses_a_frame_naming_another_wire() {
    let limits = DiagnosticLimits::default();
    let (b48, b49) = (
        plats(V3).0.snapshot().canonical_bytes(),
        plats(V4).0.snapshot().canonical_bytes(),
    );
    let [v, p, c] = naming_ranges(&b49);
    let with = |b: &[u8], r: &std::ops::Range<usize>, value: &[u8]| {
        let mut b = b.to_vec();
        b[r.clone()].copy_from_slice(value);
        b
    };
    let v4 = |b: &[u8]| Diagnostic::decode_episode2_v4(b, limits).err();
    let v3 = |b: &[u8]| Diagnostic::decode_episode2_v3(b, limits).err();
    assert_eq!(v4(&b49), None);
    assert_eq!(
        v4(&with(&b49, &p, &[32, 0, 0, 0])),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        v4(&with(&b49, &c, V3.context_schema())),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        v4(&with(&b48, &v, &[49, 0, 0, 0])),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        v3(&with(&b49, &v, &[48, 0, 0, 0])),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        Diagnostic::decode(&b49, limits).err(),
        Some(DiagnosticError::Version(49))
    );
    assert_eq!(
        Diagnostic::decode_episode2_v2(&b49, limits).err(),
        Some(DiagnosticError::Version(49))
    );
}

/// The wire 33 constructor takes wire 32's episodes, 1 and 2, and refuses any
/// other before anything is built (`gameepisode`, g_game.c:1448).
#[test]
fn the_wire_33_constructor_refuses_an_episode_outside_1_and_2() {
    let (h, _) = demo::parse_demo_episode1_v4(&reference("m4a_scripts/PLATS1.lmp"), 1).unwrap();
    let bytes = reference("m4a_wads/plats.wad");
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    for episode in [0, 3] {
        let map = doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).unwrap();
        let s = Simulation::original_player_episode2_v4_level_at(
            map,
            episode,
            1,
            Skill::Medium,
            h.parameters,
            Vec::new(),
            GameMode::Registered,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        );
        assert_eq!(s.err(), Some(LevelStartError::Episode(episode)));
    }
}
