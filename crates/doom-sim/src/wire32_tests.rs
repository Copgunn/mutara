//! Wire 32 (`PlayerMonstersEpisode2V3`, DSIM48): Rust-only tests of the DSIM48
//! writer against DSIM47 on the same play, of the constructor's episode, of the
//! load refusal of the three monsters, of `A_BossDeath`'s rule by episode, and
//! of the DSIM48 reader's own rules (`level.episode`; the monsters' types and
//! states; the boss record's outcomes). No genuine engine runs here
//! (`wire32_genuine_tests` compares with it); the map is the M4a plats room of
//! `wire30_tests`.
use crate::identity::{OriginalActorType, OriginalState};
use crate::*;

fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
/// `wire30_tests`' texture table of the plats room.
fn textures() -> TextureHeights {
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
    t
}
/// The plats room with `extra` THINGS records (x, y, angle, type, options)
/// appended to its lump.
fn map(extra: &[[i16; 5]]) -> doom_map::Map {
    let bytes = reference("m4a_wads/plats.wad");
    let u32at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (count, directory) = (u32at(4), u32at(8));
    let mut out = bytes[..12].to_vec();
    let mut entries = Vec::new();
    for i in 0..count {
        let at = directory + 16 * i;
        let offset = out.len();
        out.extend_from_slice(&bytes[u32at(at)..u32at(at) + u32at(at + 4)]);
        if &bytes[at + 8..at + 16] == b"THINGS\0\0" {
            out.extend(extra.iter().flatten().flat_map(|v| v.to_le_bytes()));
        }
        entries.extend((offset as u32).to_le_bytes());
        entries.extend(((out.len() - offset) as u32).to_le_bytes());
        entries.extend_from_slice(&bytes[at + 8..at + 16]);
    }
    let directory = out.len() as u32;
    out[8..12].copy_from_slice(&directory.to_le_bytes());
    out.extend(entries);
    let wad = doom_wad::Wad::parse(&out, doom_wad::Limits::default()).expect("wad");
    doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map")
}
/// The plats room (with `extra` things) under the Episode 2 things policy
/// (`episode` `None`) or the monster policy with `episode`, and PLATS1's
/// commands.
fn level(
    episode: Option<u8>,
    extra: &[[i16; 5]],
) -> (Result<Simulation, LevelStartError>, Vec<TicCommand>) {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let (m, ctx) = (map(extra), MapContextOptions::default());
    let s = match episode {
        None => Simulation::original_player_episode2_v2_level_at(
            m,
            1,
            skill,
            h.parameters,
            textures(),
            GameMode::Registered,
            ctx,
            LevelStart::NewGame,
            0,
        ),
        Some(e) => Simulation::original_player_episode2_v3_level_at(
            m,
            e,
            1,
            skill,
            h.parameters,
            textures(),
            GameMode::Registered,
            ctx,
            LevelStart::NewGame,
            0,
        ),
    };
    (s, d.commands)
}

type Fields = Vec<(String, Vec<u8>)>;
fn fields(s: &Simulation) -> Fields {
    s.snapshot()
        .fields()
        .map(|f| (f.path().to_owned(), f.value().to_vec()))
        .collect()
}
fn encode(version: u32, fields: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = b"DSIM".to_vec();
    out.extend(version.to_le_bytes());
    out.extend((fields.len() as u64).to_le_bytes());
    for (path, value) in fields {
        out.extend((path.len() as u32).to_le_bytes());
        out.extend(path.as_bytes());
        out.extend((value.len() as u64).to_le_bytes());
        out.extend(value);
    }
    out
}
fn read48(fields: &[(String, Vec<u8>)]) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v3(&encode(48, fields), DiagnosticLimits::default())
        .map(|d| d.version())
}
/// `f` with the field `path` set to `value`.
fn with(f: &Fields, path: &str, value: Vec<u8>) -> Fields {
    let mut g = f.clone();
    g.iter_mut().find(|(p, _)| p == path).expect(path).1 = value;
    g
}
const EPISODE: &str = "level.episode";

/// DSIM48 on PLATS1, under either admitted episode, is DSIM47 of the same play
/// with profile 32, the `PLAYER-MONSTERS-EPISODE2-3-v1` context and
/// `level.episode` (the constructor's episode) right after `level.map`; the
/// DSIM48 reader reads every capture.
#[test]
fn dsim48_is_dsim47_with_the_episode() {
    for episode in [1, 2] {
        let ((s47, commands), (s48, _)) = (level(None, &[]), level(Some(episode), &[]));
        let (mut s47, mut s48) = (s47.expect("DSIM47 loads"), s48.expect("DSIM48 loads"));
        let none = TicCommand::default();
        let mut captures = 0;
        for c in std::iter::once(None).chain(commands.iter().map(Some)) {
            if let Some(c) = c {
                s47.advance([*c, none, none, none]).expect("a DSIM47 tic");
                s48.advance([*c, none, none, none]).expect("a DSIM48 tic");
            }
            let (f47, f48) = (fields(&s47), fields(&s48));
            assert_eq!(s48.snapshot().version(), 48);
            assert_eq!(read48(&f48), Ok(48), "tic {}", s48.tic());
            let mut rest = Vec::new();
            for (i, (p, v)) in f48.iter().enumerate() {
                match p.as_str() {
                    "profile" => {
                        assert_eq!(v, &32_u32.to_le_bytes());
                        rest.push((p.clone(), 31_u32.to_le_bytes().to_vec()));
                    }
                    "context.schema" => {
                        assert_eq!(v, PLAYER_EPISODE2_V3_CONTEXT_SCHEMA);
                        rest.push((p.clone(), PLAYER_EPISODE2_V2_CONTEXT_SCHEMA.to_vec()));
                    }
                    EPISODE => {
                        assert_eq!(
                            (f48[i - 1].0.as_str(), &v[..]),
                            ("level.map", &[episode][..])
                        );
                    }
                    _ => rest.push((p.clone(), v.clone())),
                }
            }
            assert_eq!(rest, f47, "tic {}", s48.tic());
            captures += 1;
        }
        assert_eq!(captures, commands.len() + 1);
    }
}

/// The constructor admits episodes 1 and 2 (`gameepisode`, g_game.c:1448) and
/// refuses any other with `LevelStartError::Episode`, before the map is read.
#[test]
fn the_constructor_admits_episodes_1_and_2() {
    for episode in [1, 2] {
        assert!(level(Some(episode), &[]).0.is_ok(), "{episode}");
    }
    for episode in [0, 3, 4, 5, 255] {
        assert_eq!(
            level(Some(episode), &[]).0.err(),
            Some(LevelStartError::Episode(episode))
        );
        // Refused first: a monster on the map does not change the refusal.
        assert_eq!(
            level(Some(episode), &[[64, 0, 0, 3005, 7]]).0.err(),
            Some(LevelStartError::Episode(episode))
        );
    }
}

/// The three monsters of the Episode 2 monster policy, the Cacodemon (3005),
/// the Lost Soul (3006) and the Cyberdemon (16), load under it, alone and
/// together, as `P_LoadThings` spawns any of them (p_setup.c:301-345); the
/// Episode 2 things policy refuses all three as before
/// (`MapSpawnError::UnsupportedType`), one filtered out by its skill bits
/// (p_mobj.c:740-751) loads under both.
#[test]
fn the_three_monsters_load_under_the_monster_policy() {
    let refusal = |episode: Option<u8>, extra: &[[i16; 5]]| match level(episode, extra).0 {
        Ok(_) => None,
        Err(LevelStartError::Setup(e)) => Some(e),
        Err(e) => panic!("{e:?}"),
    };
    let at = |kind: i16, options: i16| [64, 0, 0, kind, options];
    for kind in [3005, 3006, 16] {
        assert_eq!(refusal(Some(2), &[at(kind, 7)]), None, "{kind}");
        assert_eq!(
            refusal(None, &[at(kind, 7)]),
            Some(SimError::MapSpawn(MapSpawnError::UnsupportedType(kind))),
            "{kind}"
        );
        assert_eq!(refusal(Some(1), &[at(kind, 16)]), None, "{kind}");
    }
    assert_eq!(
        refusal(Some(2), &[at(16, 7), at(3005, 7), at(3006, 7)]),
        None
    );
    // Another type outside the policy keeps its refusal (7: the Spider
    // Mastermind, info.c MT_SPIDER).
    assert_eq!(
        refusal(Some(2), &[at(7, 7)]),
        Some(SimError::MapSpawn(MapSpawnError::UnsupportedType(7)))
    );
}

/// The Cyberdemon alone is admitted wider than `MAXRADIUS` (32, p_local.h:51):
/// its radius of 40 (info.c:1671) passes the type admission of the monster
/// policy's registry and 41 is refused (`ActorError::Dimensions`); the
/// Cacodemon made 40 wide is refused, as is every type above 32. Below the
/// public API: no loaded map can carry an altered type.
#[test]
fn only_the_cyberdemon_is_admitted_wider_than_maxradius() {
    use crate::original_registry::{OriginalExecutionProfile as P, OriginalExecutionRegistry as R};
    let own = R::new(P::PlayerMonstersEpisode2V3).expect("the monster policy's package");
    let genuine = own.registry();
    let sim = level(Some(2), &[]).0.expect("loads");
    let sectors = sim.dimension_sectors();
    let wide = |t: OriginalActorType, units: i32| {
        let ty = ActorTypeId(t.ordinal());
        let mut types = genuine.types().to_vec();
        types[usize::from(ty.0)].properties[16] = units << 16;
        ActorRegistry::new(genuine.states().to_vec(), types)
            .expect("builds")
            .validate_type_original(ty, sectors)
    };
    let cyborg = ActorTypeId(OriginalActorType::MT_CYBORG.ordinal());
    assert_eq!(genuine.validate_type_original(cyborg, sectors), Ok(()));
    assert_eq!(wide(OriginalActorType::MT_CYBORG, 40), Ok(()));
    assert_eq!(
        wide(OriginalActorType::MT_CYBORG, 41),
        Err(ActorError::Dimensions)
    );
    assert_eq!(wide(OriginalActorType::MT_HEAD, 32), Ok(()));
    assert_eq!(
        wide(OriginalActorType::MT_HEAD, 40),
        Err(ActorError::Dimensions)
    );
}

/// The DSIM48 reader's `level.episode`: present, one byte, 1 or 2.
#[test]
fn the_dsim48_reader_holds_the_episode() {
    let f = fields(&level(Some(2), &[]).0.expect("DSIM48 loads"));
    assert_eq!(read48(&f), Ok(48));
    assert_eq!(read48(&with(&f, EPISODE, vec![1])), Ok(48));
    for bad in [vec![0], vec![3], vec![4], vec![2, 0], vec![]] {
        assert!(read48(&with(&f, EPISODE, bad.clone())).is_err(), "{bad:?}");
    }
    let missing: Fields = f.iter().filter(|(p, _)| p != EPISODE).cloned().collect();
    assert!(read48(&missing).is_err());
}

/// The DSIM48 reader admits the three monsters and the Cacodemon's missile in
/// the states their mobjinfo records reach, and refuses another type's state
/// and the Cacodemon's `raisestate` chain (entered only by the Arch-vile,
/// p_enemy.c:1213); the DSIM47 rules are unchanged for every other type.
#[test]
fn the_dsim48_reader_admits_the_monsters_in_their_states() {
    use crate::episode2_monsters::reader_admits;
    let ok = |t: OriginalActorType, s: OriginalState| reader_admits(t.ordinal(), Some(s.ordinal()));
    for (t, s) in [
        (OriginalActorType::MT_HEAD, OriginalState::S_HEAD_STND),
        (OriginalActorType::MT_HEAD, OriginalState::S_HEAD_DIE6),
        (OriginalActorType::MT_SKULL, OriginalState::S_SKULL_ATK4),
        (OriginalActorType::MT_SKULL, OriginalState::S_SKULL_DIE6),
        (OriginalActorType::MT_CYBORG, OriginalState::S_CYBER_DIE10),
        (OriginalActorType::MT_HEADSHOT, OriginalState::S_RBALL1),
        (OriginalActorType::MT_HEADSHOT, OriginalState::S_RBALLX3),
    ] {
        assert!(ok(t, s), "{t:?} {s:?}");
    }
    for (t, s) in [
        (OriginalActorType::MT_HEAD, OriginalState::S_HEAD_RAISE1),
        (OriginalActorType::MT_HEAD, OriginalState::S_SKULL_STND),
        (OriginalActorType::MT_CYBORG, OriginalState::S_HEAD_STND),
        (OriginalActorType::MT_HEADSHOT, OriginalState::S_ROCKET),
        (OriginalActorType::MT_TROOP, OriginalState::S_TROO_STND),
        (OriginalActorType::MT_SPIDER, OriginalState::S_SPID_STND),
    ] {
        assert!(!ok(t, s), "{t:?} {s:?}");
    }
    assert!(reader_admits(OriginalActorType::MT_SKULL.ordinal(), None));
    assert!(!reader_admits(OriginalActorType::MT_SPIDER.ordinal(), None));
}

/// The DSIM48 reader admits the Cacodemon, the Lost Soul and the Cyberdemon in
/// `S_GIBS`: `PIT_ChangeSector` sets that state on any thing with health at
/// most 0 that does not fit after a sector moved, clears `MF_SOLID` and zeroes
/// its height and radius (p_map.c:1261-1275). The giblets' rule is the one every
/// type keeps (height, radius, health, `MF_SOLID`); the Cacodemon's missile,
/// which is never shootable, is refused in that state. The frame is a zombieman
/// placed in the plats room, crunched by hand and given each type.
#[test]
fn the_dsim48_reader_admits_the_monsters_crunched_to_giblets() {
    let f = fields(&level(Some(2), &[[64, 0, 0, 3004, 7]]).0.expect("loads"));
    let zombie = OriginalActorType::MT_POSSESSED
        .ordinal()
        .to_le_bytes()
        .to_vec();
    let slot = f
        .iter()
        .find_map(|(p, v)| {
            p.strip_suffix(".type")
                .filter(|_| v == &zombie)
                .map(str::to_owned)
        })
        .expect("the zombieman's slot");
    let gibs = OriginalState::S_GIBS;
    let set = |f: &Fields, name: &str, value: Vec<u8>| with(f, &format!("{slot}.{name}"), value);
    let flags = u32::from_le_bytes(
        f.iter()
            .find(|(p, _)| *p == format!("{slot}.flags"))
            .expect("flags")
            .1[..]
            .try_into()
            .unwrap(),
    );
    let mut crunched = set(&f, "state", gibs.ordinal().to_le_bytes().to_vec());
    crunched = set(&crunched, "tics", (-1_i32).to_le_bytes().to_vec());
    crunched = set(&crunched, "health", 0_i32.to_le_bytes().to_vec());
    crunched = set(&crunched, "height", 0_i32.to_le_bytes().to_vec());
    crunched = set(&crunched, "radius", 0_i32.to_le_bytes().to_vec());
    // A corpse's flags (p_inter.c:675-680: not shootable, MF_CORPSE|MF_DROPOFF)
    // without MF_SOLID (p_map.c:1271).
    let dead = (flags & !(2 | 4)) | 0x100000 | 0x400;
    crunched = set(&crunched, "flags", dead.to_le_bytes().to_vec());
    let as_type =
        |f: &Fields, t: OriginalActorType| set(f, "type", t.ordinal().to_le_bytes().to_vec());
    for t in [
        OriginalActorType::MT_HEAD,
        OriginalActorType::MT_SKULL,
        OriginalActorType::MT_CYBORG,
    ] {
        let g = as_type(&crunched, t);
        // A Lost Soul keeps `MF_NOGRAVITY` at its death (p_inter.c:677).
        let g = match t {
            OriginalActorType::MT_SKULL => set(&g, "flags", (dead | 0x200).to_le_bytes().to_vec()),
            _ => g,
        };
        assert_eq!(read48(&g), Ok(48), "{t:?}");
        // The giblets' dimensions and flags are those PIT_ChangeSector sets.
        for (name, value) in [
            ("height", 1_i32.to_le_bytes().to_vec()),
            ("radius", 1_i32.to_le_bytes().to_vec()),
            ("health", 1_i32.to_le_bytes().to_vec()),
            ("flags", flags.to_le_bytes().to_vec()),
        ] {
            assert!(read48(&set(&g, name, value)).is_err(), "{t:?} {name}");
        }
    }
    assert!(read48(&as_type(&crunched, OriginalActorType::MT_HEADSHOT)).is_err());
    assert!(crate::episode2_monsters::reader_admits(
        OriginalActorType::MT_HEAD.ordinal(),
        Some(gibs.ordinal())
    ));
    assert!(!crate::episode2_monsters::reader_admits(
        OriginalActorType::MT_HEADSHOT.ordinal(),
        Some(gibs.ordinal())
    ));
}

/// A Cacodemon placed on the plats map: the actor and the movers admission's
/// vertical-invariant parameters.
fn cacodemon() -> (Actor, [i32; 2], i32) {
    let s = level(Some(2), &[[64, 0, 0, 3005, 7]])
        .0
        .expect("the Cacodemon loads");
    let admission = s.movers.as_ref().expect("the movers admission");
    let caco = s
        .actor_order()
        .map(|id| *s.actor(id).unwrap())
        .find(|a| {
            a.life()
                .is_some_and(|l| l.actor_type.0 == OriginalActorType::MT_HEAD.ordinal())
        })
        .expect("placed");
    (caco, admission.reach, admission.delta)
}

/// V′ case (g): a floater below its floor (a successful `P_TryMove` up a step
/// keeps its height, p_map.c:477-478, p_enemy.c:332-333; a ceiling presses it,
/// p_map.c:543-552) with its top at most `FLOATSPEED` past its ceiling (the
/// float branch, p_enemy.c:301-302), and no further when its `z` is more than
/// `FLOATSPEED` from its floor; not a walker. Rust-only: the facts are the
/// source reading; FLTSTEP, FLTCRUSH and FLTRISE reach the below-floor forms
/// against the genuine engine.
#[test]
fn a_floater_below_its_floor_or_past_its_ceiling_is_v_prime_case_g() {
    let (caco, reach, delta) = cacodemon();
    let case = |a: &Actor| player_map_scale::v_prime_case(a, reach, delta);
    let units = Fixed::from_map_units;
    assert_eq!(case(&caco), Some('a'));
    let mut low = caco;
    low.floor = low.z + units(24);
    assert_eq!(case(&low), Some('g'));
    low.floor = low.floor + Fixed::from_bits(1);
    assert_eq!(case(&low), Some('g'), "pressed below its floor");
    low.ceiling = low.z + low.spec.height - Fixed::from_bits(1);
    assert_eq!(
        case(&low),
        Some('g'),
        "pressed far below its floor and raised past its ceiling"
    );
    let mut high = caco;
    high.z = high.floor + units(8);
    high.ceiling = high.z + high.spec.height - units(4);
    assert_eq!(case(&high), Some('g'));
    high.ceiling = high.ceiling - Fixed::from_bits(1);
    assert_eq!(case(&high), None, "more than FLOATSPEED past its ceiling");
    let mut walker = caco;
    walker.life.as_mut().unwrap().actor_type =
        crate::ActorTypeId(OriginalActorType::MT_TROOP.ordinal());
    walker.floor = walker.z + units(24);
    assert_eq!(case(&walker), None, "a walker below its floor");
}

/// V′ case (g) for a floater far from its floor: pressed far below it and
/// raised by the float branch, its top up to `FLOATSPEED` past its ceiling and
/// no further (p_map.c:543-552, p_enemy.c:298-307; FLTRISE reaches it against
/// the genuine engine); crushed on its floor (case (d)) and stepped
/// `FLOATSPEED` up or down by the float branch, and no further (read, not
/// run). Rust-only.
#[test]
fn a_floater_pressed_or_crushed_and_stepped_by_the_float_branch_is_v_prime_case_g() {
    let (caco, reach, delta) = cacodemon();
    let case = |a: &Actor| player_map_scale::v_prime_case(a, reach, delta);
    let units = Fixed::from_map_units;
    let mut pressed = caco;
    pressed.floor = pressed.z + units(41);
    pressed.ceiling = pressed.z + pressed.spec.height - units(4);
    assert_eq!(case(&pressed), Some('g'), "raised 4 past its ceiling");
    pressed.ceiling = pressed.ceiling - Fixed::from_bits(1);
    assert_eq!(case(&pressed), None, "more than 4 past its ceiling");
    let mut crushed = caco;
    crushed.ceiling = crushed.floor + units(40);
    assert_eq!(case(&crushed), Some('d'), "crushed on its floor");
    for step in [units(4), -units(4)] {
        let mut stepped = crushed;
        stepped.z = crushed.floor + step;
        assert_eq!(case(&stepped), Some('g'), "stepped {step:?}");
    }
    for step in [
        units(4) + Fixed::from_bits(1),
        -units(4) - Fixed::from_bits(1),
    ] {
        let mut stepped = crushed;
        stepped.z = crushed.floor + step;
        assert_eq!(case(&stepped), None, "stepped {step:?}");
    }
}

/// `P_ZMovement`'s float rule (p_mobj.c:263-279): 4 units toward a target whose
/// middle height differs by more than a third of the `P_AproxDistance`; none at
/// a third exactly, none under `MF_INFLOAT`, none without a target; and the
/// float branch's two arms (p_enemy.c:301-304) with `MF_INFLOAT` set (306).
/// Rust-only: FLTLEDGE, FLTUP and FLTSTEP reach them against the genuine
/// engine.
#[test]
fn the_float_rule_and_the_float_branch_move_four_units() {
    let (mut caco, _, _) = cacodemon();
    let units = Fixed::from_map_units;
    caco.z = caco.floor + units(64);
    caco.ceiling = caco.floor + units(256);
    let p = caco.spec.position;
    // Target 90 units away in x, its middle height (z + 28) 30 below: 90 < 90 fails.
    let at = |dx: i16, z: Fixed| Some(([p[0] + units(dx), p[1]], z));
    let rule = |a: &Actor, target| {
        let mut a = *a;
        crate::floating::move_z(&mut a, target);
        a.z - caco.z
    };
    let middle = caco.z - units(28);
    assert_eq!(rule(&caco, at(90, middle - units(30))), Fixed::ZERO);
    assert_eq!(rule(&caco, at(89, middle - units(30))), -units(4));
    assert_eq!(rule(&caco, at(89, middle + units(30))), units(4));
    assert_eq!(rule(&caco, at(90, middle + units(30))), Fixed::ZERO);
    assert_eq!(rule(&caco, None), Fixed::ZERO);
    let mut inflt = caco;
    inflt.life.as_mut().unwrap().flags |= crate::floating::MF_INFLOAT;
    assert_eq!(rule(&inflt, at(1, middle - units(30))), Fixed::ZERO);
    let mut up = caco;
    crate::floating::float_branch(&mut up, caco.z + Fixed::from_bits(1));
    assert_eq!(up.z - caco.z, units(4));
    assert_ne!(up.life.unwrap().flags & crate::floating::MF_INFLOAT, 0);
    let mut down = caco;
    crate::floating::float_branch(&mut down, caco.z);
    assert_eq!(down.z - caco.z, -units(4));
}

/// A read of a freed mobj names its reader under the Episode 2 monster policy
/// (`SimError::FreedReadOf`, the world holding the episode) and stays the unit
/// `SimError::FreedRead` under the Episode 2 things policy before it.
/// Rust-only: FLTFREE reaches the float rule's against the genuine engine.
#[test]
fn a_freed_read_names_its_reader_under_the_episode_2_monster_policy_only() {
    let monsters = level(Some(2), &[]).0.expect("loads");
    let things = level(None, &[]).0.expect("loads");
    for kind in [
        FreedReadKind::ChaseTarget,
        FreedReadKind::FaceTarget,
        FreedReadKind::FloatTarget,
        FreedReadKind::DeathThinkAttacker,
        FreedReadKind::DamageSource,
        FreedReadKind::MissileOwner,
    ] {
        assert_eq!(
            SimError::freed_read(&monsters.world, kind),
            SimError::FreedReadOf(kind)
        );
        assert_eq!(
            SimError::freed_read(&things.world, kind),
            SimError::FreedRead
        );
    }
}

/// An attack's read of a target that no longer resolves names its first read
/// under the Episode 2 monster policy: `A_FaceTarget` for `A_PosAttack`,
/// `A_SPosAttack`, `A_CPosAttack`, `A_CPosRefire` and `A_TroopAttack`
/// (p_enemy.c:808-811, 830-833, 853-856, 868, 917-920, reading the target at
/// 789-794) and `P_CheckMeleeRange` for `A_BruisAttack` (983-986, reading it at
/// 182-183); the Episode 2 things policy before it keeps `MonsterError::Target`.
/// Rust-only: a Lost Soul is freed 36 tics after its death (info.c:731-736),
/// later than these attacks read the target after the `A_Chase` that required
/// it shootable (info.c:320-321, 353-354, 589-591, 671-673), except the
/// chaingunner's refire loop (info.c:552-555), which no item builds.
#[test]
fn an_attacks_unreadable_target_names_its_first_read_under_the_monster_policy() {
    let monsters = level(Some(2), &[]).0.expect("loads");
    let things = level(None, &[]).0.expect("loads");
    for kind in [FreedReadKind::FaceTarget, FreedReadKind::MeleeTarget] {
        assert_eq!(
            crate::player_monsters::unreadable_target(&monsters.world, kind),
            SimError::FreedReadOf(kind)
        );
        assert_eq!(
            crate::player_monsters::unreadable_target(&things.world, kind),
            SimError::from(crate::MonsterError::Target)
        );
    }
}

/// The DSIM48 reader refuses `MF_FLOAT` on any type but the Cacodemon and the
/// Lost Soul (info.c:1494, 1598; nothing sets it later): a zombieman placed in
/// the plats room is read, and refused with the flag.
#[test]
fn the_dsim48_reader_refuses_mf_float_outside_the_two_floaters() {
    let f = fields(&level(Some(2), &[[64, 0, 0, 3004, 7]]).0.expect("loads"));
    let zombie = OriginalActorType::MT_POSSESSED
        .ordinal()
        .to_le_bytes()
        .to_vec();
    let slot = f
        .iter()
        .find_map(|(p, v)| {
            p.strip_suffix(".type")
                .filter(|_| v == &zombie)
                .map(str::to_owned)
        })
        .expect("the zombieman's slot");
    let path = format!("{slot}.flags");
    let flags = u32::from_le_bytes(
        f.iter().find(|(p, _)| *p == path).expect("flags").1[..]
            .try_into()
            .unwrap(),
    );
    assert_eq!(read48(&f), Ok(48));
    let floating = with(&f, &path, (flags | 0x4000).to_le_bytes().to_vec());
    assert_eq!(read48(&floating), Err(DiagnosticError::Identity));
}

/// The DSIM48 reader admits a target handle the store issued, live or freed
/// since (a Lost Soul's `P_RemoveMobj` leaves its handle in the targets that
/// held it, p_mobj.c:545-569, p_tick.c:107-113), and refuses one that never
/// named a thing: a slot past the store's, a generation past the slot's, or a
/// vacant slot's own generation, which the store has not issued. Rust-only:
/// one of two zombiemen placed in the plats room is removed and freed, and the
/// other's target set to each handle.
#[test]
fn the_dsim48_reader_admits_freed_target_handles_and_refuses_unissued_ones() {
    let (s, _) = level(Some(2), &[[64, 0, 0, 3004, 7], [128, 0, 0, 3004, 7]]);
    let mut s = s.expect("loads");
    let zombie = OriginalActorType::MT_POSSESSED.ordinal().to_le_bytes();
    let slots = |s: &Simulation| -> Vec<String> {
        fields(s)
            .into_iter()
            .filter(|(p, v)| p.ends_with(".type") && v[..] == zombie)
            .map(|(p, _)| p.strip_suffix(".type").unwrap().to_owned())
            .collect()
    };
    let slot_of = |prefix: &str| -> u32 {
        prefix
            .strip_prefix("actor.")
            .and_then(|r| r.split('.').next())
            .and_then(|n| n.parse().ok())
            .expect("an actor slot")
    };
    let placed = slots(&s);
    let [gone, kept] = <[String; 2]>::try_from(placed[placed.len() - 2..].to_vec())
        .expect("the two zombiemen placed");
    let freed = ActorId::from_parts(slot_of(&gone), 1);
    s.mark_remove(freed).expect("removed");
    s.advance([TicCommand::default(); 4]).expect("a tic");
    let f = fields(&s);
    let read = |name: &str| -> Vec<u8> { f.iter().find(|(p, _)| p == name).expect(name).1.clone() };
    let slot = freed.slot();
    assert_eq!(read(&format!("actor.{slot}.occupied")), [0]);
    assert_eq!(
        read(&format!("actor.{slot}.generation")),
        2_u64.to_le_bytes()
    );
    let count = u32::try_from(u64::from_le_bytes(
        read("store.slot_count")[..].try_into().unwrap(),
    ))
    .unwrap();
    let target = format!("{kept}.target");
    let handle = |slot: u32, generation: u64| {
        let mut b = vec![1];
        b.extend(slot.to_le_bytes());
        b.extend(generation.to_le_bytes());
        with(&f, &target, b)
    };
    let live = ActorId::from_parts(slot_of(&kept), 1);
    assert_eq!(read48(&f), Ok(48));
    assert_eq!(read48(&handle(slot, 1)), Ok(48), "the freed thing");
    assert_eq!(read48(&handle(live.slot(), 1)), Ok(48), "a live thing");
    for (slot, generation, what) in [
        (slot, 2, "the vacant slot's own generation"),
        (slot, 3, "past the slot's generation"),
        (live.slot(), 2, "past a live slot's generation"),
        (count, 1, "past the store's slots"),
    ] {
        assert_eq!(
            read48(&handle(slot, generation)),
            Err(DiagnosticError::Identity),
            "{what}"
        );
    }
}

/// The plats room (with `extra` things) as map `map` under the Episode 2 things
/// policy (`episode` `None`) or the monster policy with `episode`.
fn level_on(episode: Option<u8>, map_number: u8, extra: &[[i16; 5]]) -> Simulation {
    let (m, ctx) = (map(extra), MapContextOptions::default());
    let parameters = GameParameters::default();
    match episode {
        None => Simulation::original_player_episode2_v2_level_at(
            m,
            map_number,
            Skill::Medium,
            parameters,
            textures(),
            GameMode::Registered,
            ctx,
            LevelStart::NewGame,
            0,
        ),
        Some(e) => Simulation::original_player_episode2_v3_level_at(
            m,
            e,
            map_number,
            Skill::Medium,
            parameters,
            textures(),
            GameMode::Registered,
            ctx,
            LevelStart::NewGame,
            0,
        ),
    }
    .expect("loads")
}
/// The first live actor of type `ty`, in thinker order.
fn first_of(s: &Simulation, ty: OriginalActorType) -> ActorId {
    s.actors
        .order()
        .find(|id| {
            s.actor(*id)
                .and_then(|a| a.life)
                .is_some_and(|l| l.actor_type.0 == ty.ordinal())
        })
        .expect("the actor")
}
/// `A_BossDeath` called on the first actor of type `ty`: the staged mover
/// records it leaves (sub-tag 13 the exit, 17 the action with its outcome).
fn boss_records(s: &mut Simulation, ty: OriginalActorType) -> Vec<(u8, u8)> {
    let id = first_of(s, ty);
    s.checked_demon_operation(|host| crate::boss::boss_death(host, id))
        .expect("no refusal");
    fields(s)
        .into_iter()
        .filter(|(p, v)| p.starts_with("events.pending.") && v.first() == Some(&26))
        .map(|(_, v)| (v[1], *v.last().expect("a record")))
        .collect()
}
const CYBER: [i16; 5] = [64, 0, 0, 16, 7];
const BARON: [i16; 5] = [64, 0, 0, 3003, 7];

/// `A_BossDeath` under the Episode 2 monster policy, called directly: the first
/// switch on the episode names the boss and the map (p_enemy.c:1627-1643), so
/// on map 8 episode 2's Cyberdemon exits (1755: sub-tag 13 then outcome 5),
/// episode 2's Baron and episode 1's Cyberdemon are not the boss (4), episode
/// 1's Baron makes the tag-666 floor call (its sub-tag 6 record, no sector
/// tagged 666 here, then 3, 1729-1734); off map 8 each returns first (0); a second live Cyberdemon in
/// the thinker list stops the first's (2, 1692-1705).
#[test]
fn the_boss_death_rule_follows_the_episode() {
    const MT_BRUISER: OriginalActorType = OriginalActorType::MT_BRUISER;
    const MT_CYBORG: OriginalActorType = OriginalActorType::MT_CYBORG;
    for (episode, map, extra, ty, records) in [
        (2, 8, &[CYBER][..], MT_CYBORG, &[(13, 0), (17, 5)][..]),
        (2, 8, &[BARON], MT_BRUISER, &[(17, 4)]),
        (1, 8, &[CYBER], MT_CYBORG, &[(17, 4)]),
        (1, 8, &[BARON], MT_BRUISER, &[(6, 0), (17, 3)]),
        (2, 7, &[CYBER], MT_CYBORG, &[(17, 0)]),
        (1, 1, &[BARON], MT_BRUISER, &[(17, 0)]),
        (2, 8, &[CYBER, [-64, 0, 0, 16, 7]], MT_CYBORG, &[(17, 2)]),
    ] {
        let mut s = level_on(Some(episode), map, extra);
        assert_eq!(
            boss_records(&mut s, ty),
            records,
            "episode {episode} map {map} {ty:?}"
        );
    }
}

/// The DSIM48 reader admits sub-tag 17 outcomes 4 and 5 and refuses 6; the
/// DSIM47 reader still refuses 4 (its domain is 0 to 3).
#[test]
fn the_boss_death_outcomes_are_read_by_dsim48_alone() {
    let mut s = level_on(Some(2), 8, &[CYBER]);
    boss_records(&mut s, OriginalActorType::MT_CYBORG);
    let f = fields(&s);
    let (path, value) = f
        .iter()
        .find(|(p, v)| p.starts_with("events.pending.") && v[..2] == [26, 17])
        .cloned()
        .expect("the record");
    let outcome = |o: u8| {
        let mut v = value.clone();
        *v.last_mut().unwrap() = o;
        with(&f, &path, v)
    };
    for o in 0..=5 {
        assert_eq!(read48(&outcome(o)), Ok(48), "{o}");
    }
    assert!(read48(&outcome(6)).is_err());
    let mut s = level_on(None, 8, &[BARON]);
    boss_records(&mut s, OriginalActorType::MT_BRUISER);
    let f = fields(&s);
    let (path, value) = f
        .iter()
        .find(|(p, v)| p.starts_with("events.pending.") && v[..2] == [26, 17])
        .cloned()
        .expect("the record");
    let read47 = |o: u8| {
        let mut v = value.clone();
        *v.last_mut().unwrap() = o;
        Diagnostic::decode_episode2_v2(
            &encode(47, &with(&f, &path, v)),
            DiagnosticLimits::default(),
        )
        .map(|d| d.version())
    };
    assert_eq!(value.last(), Some(&3));
    assert_eq!(read47(3), Ok(47));
    assert!(read47(4).is_err());
}

/// Episode 1's boss floor names no line: its `EV_DoFloor` call record carries
/// line 65535 (`junk` is a local `line_t` with only its tag set,
/// p_enemy.c:1731-1733), past every runtime special table (a map holds at most
/// 32,768 lines), so the players-phase clear rule, which reads the gun line's
/// 24 through the view, finds nothing in it even with every real line 24.
#[test]
fn the_boss_floor_call_clears_no_line() {
    let mut s = level_on(Some(1), 8, &[BARON]);
    boss_records(&mut s, OriginalActorType::MT_BRUISER);
    let calls: Vec<u16> = s
        .pending
        .iter()
        .filter_map(|e| match *e {
            Event::Mover(MoverEvent::Call { line, .. }) => Some(line),
            _ => None,
        })
        .collect();
    assert_eq!(calls, [u16::MAX]);
    let writes = crate::staging::StagedWrites::default();
    let lines = vec![crate::episode2_movers::LINE_GUN; 32_768];
    let view = writes.view(&s.sectors, &lines);
    assert_eq!(
        crate::line_triggers::cleared_by_player(&s.pending, |l| view.line_special(l)).count(),
        0
    );
}
