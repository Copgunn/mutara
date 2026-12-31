//! Wire 33 (`PlayerMonstersEpisode2V4`, DSIM49): Rust-only tests of the policy's
//! own predicate and of the DSIM49 reader's own code. No genuine engine runs here
//! (`shadow_bite_genuine_tests` compares with it); the map is the M4a plats room
//! with its demo PLATS1.
use crate::*;

type P = OriginalExecutionProfile;
const V4: P = P::PlayerMonstersEpisode2V4;
/// Wire 32's `context.schema`.
const V3_CONTEXT_SCHEMA: &[u8] = b"PLAYER-MONSTERS-EPISODE2-3-v1";

/// Every profile, in wire order (the order of `wire_id`).
pub(crate) const PROFILES: [P; 23] = [
    P::DemonNormalV1,
    P::PlayerBodyLifecycleV1,
    P::PlayerBodyKnockbackV1,
    P::PlayerCommandMovementV1,
    P::PlayerDemonAcquisitionV1,
    P::PlayerDemonMeleeV1,
    P::PlayerDemonPistolV1,
    P::PlayerDemonWeaponsV1,
    P::PlayerDemonPickupsV1,
    P::PlayerDemonArmorV1,
    P::PlayerDemonBonusesV1,
    P::PlayerMonstersV1,
    P::PlayerMonstersImpV1,
    P::PlayerMonstersMapScaleV1,
    P::PlayerMonstersHeightsV1,
    P::PlayerMonstersDiagonalV1,
    P::PlayerMonstersRealMapV1,
    P::PlayerMonstersSpecialsV1,
    P::PlayerMonstersMoversV1,
    P::PlayerMonstersE1M1V1,
    P::PlayerMonstersBarrelsV1,
    P::PlayerMonstersLevelV1,
    V4,
];

/// `has_bite_on_shadowed_body` holds for wire 33 alone; its id is 33 and its
/// context `PLAYER-MONSTERS-EPISODE2-4-v1`, as long as wire 32's.
#[test]
fn wire_33_is_wire_32_plus_the_bite_on_a_shadowed_body() {
    assert_eq!(V4.wire_id(), 33);
    assert_eq!(V4.context_schema(), b"PLAYER-MONSTERS-EPISODE2-4-v1");
    assert_eq!(V4.context_schema().len(), V3_CONTEXT_SCHEMA.len());
    for p in PROFILES {
        assert_eq!(p.has_bite_on_shadowed_body(), p == V4, "{p:?}");
    }
}

/// Each capability predicate holds from the profile that introduced it and for every later
/// one, and for no earlier one: the vanilla profile has them all, and each older profile
/// keeps what it had. The first wire of each is the one its doc comment on
/// `OriginalExecutionProfile` names.
#[test]
fn each_capability_predicate_holds_from_its_profile_on() {
    type Predicate = fn(P) -> bool;
    let table: [(&str, Predicate, u32); 35] = [
        ("has_player_body", P::has_player_body, 2),
        ("has_physical_player", P::has_physical_player, 3),
        ("has_player_commands", P::has_player_commands, 4),
        ("has_player_weapons", P::has_player_weapons, 7),
        ("has_weapon_pack", P::has_weapon_pack, 8),
        ("has_world_pickups", P::has_world_pickups, 9),
        ("has_player_armor", P::has_player_armor, 10),
        ("has_player_bonuses", P::has_player_bonuses, 11),
        ("has_monsters", P::has_monsters, 12),
        ("has_imps", P::has_imps, 13),
        ("has_map_scale", P::has_map_scale, 14),
        ("has_heights", P::has_heights, 15),
        ("has_diagonals", P::has_diagonals, 16),
        ("has_real_map", P::has_real_map, 17),
        ("has_specials", P::has_specials, 18),
        ("has_movers", P::has_movers, 19),
        ("has_e1m1", P::has_e1m1, 20),
        ("has_barrels", P::has_barrels, 21),
        ("has_level", P::has_level, 22),
        ("has_episode1", P::has_episode1, 23),
        ("has_episode1_v2", P::has_episode1_v2, 24),
        ("has_teleport", P::has_teleport, 24),
        ("has_baron", P::has_baron, 24),
        ("has_boss_death", P::has_boss_death, 24),
        ("has_hard_skill", P::has_hard_skill, 24),
        ("has_bite_on_lunging_body", P::has_bite_on_lunging_body, 24),
        ("has_sound_records", P::has_sound_records, 25),
        ("has_carried_start", P::has_carried_start, 26),
        ("has_wrapping_intercept", P::has_wrapping_intercept, 27),
        ("has_easy_skills", P::has_easy_skills, 28),
        (
            "has_monster_escape_witness",
            P::has_monster_escape_witness,
            28,
        ),
        ("has_nightmare", P::has_nightmare, 29),
        ("has_lines", P::has_lines, 30),
        ("has_things", P::has_things, 31),
        ("has_episode2_monsters", P::has_episode2_monsters, 32),
    ];
    for (name, has, first) in table {
        for p in PROFILES {
            assert_eq!(has(p), p.wire_id() >= first, "{name} of {p:?}");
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
fn naming_ranges(bytes: &[u8]) -> [std::ops::Range<usize>; 3] {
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

fn reference(path: &str) -> Vec<u8> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    std::fs::read(root.join(path)).expect(path)
}
/// The plats room (`plats_room`'s texture table), episode 1.
fn plats() -> Simulation {
    let (h, _) = demo::parse_demo_episode1_v4(&reference("m4a_scripts/PLATS1.lmp"), 1).unwrap();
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
    let (none, new) = (MapContextOptions::default(), LevelStart::NewGame);
    let s = Simulation::original_player_episode2_v4_level_at(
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
    s.expect("the room loads")
}

/// The DSIM49 reader's own code: its version and policy. A DSIM49 frame naming
/// wire 32 by `profile` or by `context.schema` is refused; the general reader
/// refuses 49 by its version.
#[test]
fn the_dsim49_reader_refuses_a_frame_naming_another_wire() {
    let limits = DiagnosticLimits::default();
    let b49 = plats().snapshot().canonical_bytes();
    let [_, p, c] = naming_ranges(&b49);
    let with = |b: &[u8], r: &std::ops::Range<usize>, value: &[u8]| {
        let mut b = b.to_vec();
        b[r.clone()].copy_from_slice(value);
        b
    };
    let v4 = |b: &[u8]| Diagnostic::decode_episode2_v4(b, limits).err();
    assert_eq!(v4(&b49), None);
    assert_eq!(
        v4(&with(&b49, &p, &[32, 0, 0, 0])),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        v4(&with(&b49, &c, V3_CONTEXT_SCHEMA)),
        Some(DiagnosticError::Schema)
    );
    assert_eq!(
        Diagnostic::decode(&b49, limits).err(),
        Some(DiagnosticError::Version(49))
    );
}

/// The wire 33 constructor takes episodes 1 and 2, and refuses any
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
