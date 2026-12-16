//! Rust-only safety tests (not source-equivalence evidence) of the DSIM48
//! reader's checks and of the execution profile's capability predicates, one
//! test per rule a mutated condition would otherwise leave unobserved. The
//! frames are captures of the M4a plats room under the Episode 2 policies, with
//! one field or event patched where a rule is pinned; no genuine engine runs
//! here. Expectations come from the rules' own doc comments and the C they cite.
use crate::identity::{OriginalActorType, OriginalState};
use crate::original_player::{
    MF_CORPSE, MF_DROPOFF, MF_FLOAT, MF_NOGRAVITY, MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID,
};
use crate::original_registry::{self as registry, OriginalExecutionProfile as P};
use crate::*;

fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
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
/// (`episode` `None`) or the monster policy with `episode`.
fn level(episode: Option<u8>, extra: &[[i16; 5]], start: LevelStart) -> Simulation {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let (m, t, ctx) = (map(extra), textures(), MapContextOptions::default());
    match episode {
        None => Simulation::original_player_episode2_v2_level_at(
            m,
            1,
            skill,
            h.parameters,
            t,
            GameMode::Registered,
            ctx,
            start,
            0,
        ),
        Some(e) => Simulation::original_player_episode2_v3_level_at(
            m,
            e,
            1,
            skill,
            h.parameters,
            t,
            GameMode::Registered,
            ctx,
            start,
            0,
        ),
    }
    .expect("loads")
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
fn read48(f: &Fields) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v3(&encode(48, f), DiagnosticLimits::default()).map(|d| d.version())
}
fn read47(f: &Fields) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v2(&encode(47, f), DiagnosticLimits::default()).map(|d| d.version())
}
fn value<'a>(f: &'a Fields, path: &str) -> &'a [u8] {
    &f.iter().find(|(p, _)| p == path).expect(path).1
}
/// `f` with the field `path` set to `v`.
fn with(f: &Fields, path: &str, v: Vec<u8>) -> Fields {
    let mut g = f.clone();
    g.iter_mut().find(|(p, _)| p == path).expect(path).1 = v;
    g
}
/// `f` with the field `name` of the actor `prefix` (`actor.N`) set to `v`.
fn set(f: &Fields, prefix: &str, name: &str, v: Vec<u8>) -> Fields {
    with(f, &format!("{prefix}.{name}"), v)
}
/// A handle's 12 bytes: slot, then generation.
fn handle(slot: u32, generation: u64) -> Vec<u8> {
    let mut h = slot.to_le_bytes().to_vec();
    h.extend(generation.to_le_bytes());
    h
}
/// The slot prefix (`actor.N`) of the first occupied actor of type `ty`.
fn actor_of(f: &Fields, ty: OriginalActorType) -> Option<String> {
    let want = ty.ordinal().to_le_bytes();
    f.iter()
        .filter(|(p, v)| p.starts_with("actor.") && p.ends_with(".type") && v[..] == want)
        .map(|(p, _)| p.trim_end_matches(".type").to_owned())
        .find(|prefix| {
            f.iter()
                .any(|(p, v)| *p == format!("{prefix}.occupied") && v[..] == [1])
        })
}
fn slot_number(prefix: &str) -> u32 {
    prefix
        .trim_start_matches("actor.")
        .parse()
        .expect("an actor slot")
}
fn generation_of(f: &Fields, prefix: &str) -> u64 {
    u64::from_le_bytes(
        value(f, &format!("{prefix}.generation"))
            .try_into()
            .unwrap(),
    )
}
fn flags_of(f: &Fields, prefix: &str) -> u32 {
    u32::from_le_bytes(value(f, &format!("{prefix}.flags")).try_into().unwrap())
}
/// `f` with the list `prefix` (`events.last`) replaced by `events`.
fn with_events(f: &Fields, prefix: &str, events: &[Vec<u8>]) -> Fields {
    let mut out = Vec::new();
    for (p, v) in f {
        if !p.starts_with(&format!("{prefix}.")) {
            out.push((p.clone(), v.clone()));
        } else if *p == format!("{prefix}.count") {
            out.push((p.clone(), (events.len() as u64).to_le_bytes().to_vec()));
            for (i, e) in events.iter().enumerate() {
                out.push((format!("{prefix}.{i}"), e.clone()));
            }
        }
    }
    out
}
/// A DSIM48 frame of the plats room after two idle tics.
fn quiet_frame() -> Fields {
    let mut s = level(Some(2), &[], LevelStart::NewGame);
    let none = TicCommand::default();
    for _ in 0..2 {
        s.advance([none; 4]).expect("idle");
    }
    let f = fields(&s);
    assert_eq!(read48(&f), Ok(48));
    f
}

// ---------------------------------------------------------------------------
// The issued-handle rule of `.target` fields
// ---------------------------------------------------------------------------

/// A monster's `target` naming a generation its slot has not issued is refused
/// by the DSIM48 reader and read by the DSIM47 reader (which holds no issued-
/// handle rule): the rule applies to `.target` fields of a frame with
/// monsters, and to nothing else. Pins the guard of
/// `Diagnostic::validate`'s optional-handle loop (`self.monsters`, a handle,
/// the `.target` suffix), which a frame cannot reach any other way.
#[test]
fn an_unissued_target_handle_is_refused_by_dsim48_alone() {
    let zombie = [[64, 0, 0, 3004, 7]];
    let f47 = fields(&level(None, &zombie, LevelStart::NewGame));
    let f48 = fields(&level(Some(2), &zombie, LevelStart::NewGame));
    let forged = |f: &Fields| {
        let prefix = actor_of(f, OriginalActorType::MT_POSSESSED).expect("the zombieman");
        let mut target = vec![1];
        target.extend(handle(slot_number(&prefix), generation_of(f, &prefix) + 1));
        set(f, &prefix, "target", target)
    };
    assert_eq!(read47(&f47), Ok(47));
    assert_eq!(read48(&f48), Ok(48));
    assert_eq!(read47(&forged(&f47)), Ok(47));
    assert_eq!(read48(&forged(&f48)), Err(DiagnosticError::Identity));
}

// ---------------------------------------------------------------------------
// Monster missile spawn events (tag 15, kind 5, 29 bytes)
// ---------------------------------------------------------------------------

/// A monster's missile spawn names the Imp's fireball, the Baron's fireball,
/// the Cacodemon's ball or the Cyberdemon's rocket (p_enemy.c:966, 975 and the
/// earlier attacks) and nothing else; a kind or width the reader does not know
/// is a structure error. Pins `validate_projectile_event`'s type rule, the
/// `baron`, `plasma` and `head` flags `Diagnostic::validate` passes it, and its
/// fall-through; private to `diagnostic.rs`, so the frame carries one forged
/// event.
#[test]
fn the_dsim48_reader_admits_the_missile_spawns_of_the_monsters_and_no_other() {
    use OriginalActorType as T;
    let f = quiet_frame();
    let spawn = |ty: T| {
        let mut e = vec![15, 5];
        e.extend(handle(0, 1));
        e.push(0);
        e.extend(handle(0, 1));
        e.extend(ty.ordinal().to_le_bytes());
        e
    };
    let read = |e: Vec<u8>| read48(&with_events(&f, "events.last", &[e]));
    for ty in [
        T::MT_TROOPSHOT,
        T::MT_BRUISERSHOT,
        T::MT_HEADSHOT,
        T::MT_ROCKET,
    ] {
        assert_eq!(read(spawn(ty)), Ok(48), "{ty:?}");
    }
    for ty in [T::MT_PLAYER, T::MT_PLASMA, T::MT_TROOP, T::MT_POSSESSED] {
        assert_eq!(read(spawn(ty)), Err(DiagnosticError::Identity), "{ty:?}");
    }
    let mut not_a_spawn = spawn(T::MT_TROOPSHOT);
    not_a_spawn[14] = 1;
    assert_eq!(read(not_a_spawn), Err(DiagnosticError::Structure));
    let mut long = spawn(T::MT_TROOPSHOT);
    long.push(0);
    assert_eq!(read(long), Err(DiagnosticError::Structure));
    assert_eq!(read(vec![15, 9]), Err(DiagnosticError::Structure));
}

// ---------------------------------------------------------------------------
// Sky events (tag 25)
// ---------------------------------------------------------------------------

/// A frame after the player has fired the plasma rifle until a plasma ball is
/// live, and that ball's slot prefix.
fn plasma_frame() -> (Fields, String) {
    let start = LevelStart::Carried(CarriedStart {
        weapons_owned: 3 | 32,
        ready_weapon: Weapon::Plasma,
        ammo: [50, 0, 40, 0],
        ..crate::carried_start::reborn_player(0)
    });
    let mut s = level(Some(2), &[], start);
    let none = TicCommand::default();
    let fire = TicCommand {
        buttons: BT_ATTACK,
        ..none
    };
    for tic in 0..80 {
        let c = if tic % 2 == 0 { fire } else { none };
        s.advance([c, none, none, none]).expect("fires");
        let f = fields(&s);
        if let Some(prefix) = actor_of(&f, OriginalActorType::MT_PLASMA) {
            return (f, prefix);
        }
    }
    panic!("no plasma ball within 80 tics");
}
/// A frame after the monster at DoomEd number `monster`, 300 units off and
/// woken by the pistol, has fired until a missile of type `ball` is live, and
/// that missile's slot prefix.
fn ball_frame(monster: i16, ball: OriginalActorType) -> (Fields, String) {
    let mut s = level(
        Some(2),
        &[[300, -100, 180, monster, 7]],
        LevelStart::NewGame,
    );
    let none = TicCommand::default();
    let fire = TicCommand {
        buttons: BT_ATTACK,
        ..none
    };
    for tic in 0..1500 {
        let c = if tic < 20 && tic % 2 == 0 { fire } else { none };
        s.advance([c, none, none, none]).expect("advances");
        let live = s.actor_order().any(|id| {
            s.actor(id)
                .and_then(|a| a.life())
                .is_some_and(|l| l.actor_type.0 == ball.ordinal())
        });
        if live {
            let f = fields(&s);
            let prefix = actor_of(&f, ball).expect("the missile's slot");
            return (f, prefix);
        }
    }
    panic!("no {ball:?} within 1500 tics");
}

/// The removal of a plasma ball, a Baron's fireball or a Cacodemon's ball
/// against the sky (tag 25 kind 1; p_mobj.c:174-182: any missile) names an
/// occupied missile of the generation the event carries, of a type the reader
/// admits, on a line the map has; the player's own body is no such missile.
/// Pins `validate_sky_event`'s line bound and its type rule for the plasma, the
/// Baron's and the Cacodemon's balls; private to `diagnostic.rs`, so the frame
/// carries one forged event.
#[test]
fn the_dsim48_reader_holds_the_sky_events_of_the_missiles_it_admits() {
    let sky = |slot: u32, generation: u64, line: u16| {
        let mut e = vec![25, 1];
        e.extend(handle(slot, generation));
        e.extend(line.to_le_bytes());
        e
    };
    for (what, (f, prefix)) in [
        ("plasma ball", plasma_frame()),
        (
            "Baron fireball",
            ball_frame(3003, OriginalActorType::MT_BRUISERSHOT),
        ),
        (
            "Cacodemon ball",
            ball_frame(3005, OriginalActorType::MT_HEADSHOT),
        ),
    ] {
        assert_eq!(read48(&f), Ok(48), "{what}");
        let lines = u16::try_from(value(&f, "map.linedefs").len() / 14).expect("lines");
        let (slot, generation) = (slot_number(&prefix), generation_of(&f, &prefix));
        let mo = value(&f, "original_player.0.mo");
        let (mo_slot, mo_generation) = (
            u32::from_le_bytes(mo[1..5].try_into().unwrap()),
            u64::from_le_bytes(mo[5..13].try_into().unwrap()),
        );
        for (row, event, ok) in [
            ("the ball", sky(slot, generation, 0), true),
            ("the last line", sky(slot, generation, lines - 1), true),
            ("a line past the last", sky(slot, generation, lines), false),
            ("another generation", sky(slot, generation + 1, 0), false),
            ("the player's body", sky(mo_slot, mo_generation, 0), false),
        ] {
            let g = with_events(&f, "events.last", &[event]);
            assert_eq!(read48(&g).is_ok(), ok, "{what}: {row}");
        }
    }
}

// ---------------------------------------------------------------------------
// Player, bonus statistics and kill bound
// ---------------------------------------------------------------------------

/// The player's health is at most 200 (the bonuses' cap, p_inter.c:385-386,
/// 402-403, 412) and its frags are not negative (a frag count only gains 1s,
/// p_inter.c:690, 703). The frame is past the load capture (where the health
/// must be the start's) and the body's health is set with the player's, so only
/// the range refuses 201. Pins `Diagnostic::validate_player`'s range checks,
/// private to `diagnostic.rs`.
#[test]
fn the_dsim48_reader_refuses_a_player_out_of_range() {
    let f = quiet_frame();
    let int = |n: i32| n.to_le_bytes().to_vec();
    let mo = u32::from_le_bytes(value(&f, "original_player.0.mo")[1..5].try_into().unwrap());
    let body = format!("actor.{mo}.health");
    let health = |n: i32| with(&with(&f, &body, int(n)), "original_player.0.health", int(n));
    assert_eq!(read48(&health(200)), Ok(48));
    assert_eq!(read48(&health(201)), Err(DiagnosticError::Identity));
    assert_eq!(
        read48(&with(&f, "original_player.0.frags", int(-1))),
        Err(DiagnosticError::Identity)
    );
}

/// The item total is not negative and the player's count of items never passes
/// it. Pins `Diagnostic::validate_bonus_statistics`' range checks, private to
/// `diagnostic.rs`.
#[test]
fn the_dsim48_reader_refuses_item_counts_out_of_range() {
    let f = fields(&level(Some(2), &[], LevelStart::NewGame));
    assert_eq!(read48(&f), Ok(48));
    let int = |n: i32| n.to_le_bytes().to_vec();
    assert_eq!(
        read48(&with(&f, "level.total_items", int(-1))),
        Err(DiagnosticError::Identity)
    );
    assert_eq!(
        read48(&with(
            &f,
            "original_player.0.pickups.item_count",
            int(i32::MAX)
        )),
        Err(DiagnosticError::Identity)
    );
}

/// A placed Lost Soul adds nothing to the kill total of the room: the Lost
/// Soul carries no `MF_COUNTKILL` (info.c:1598), so `P_SpawnMapThing` does not
/// count it (p_mobj.c:789-790), while the roster the total is bounded by holds
/// both. Pins the `placed` figure of `validate_bonus_statistics` (the roster
/// less the Lost Souls), private to `diagnostic.rs`.
#[test]
fn a_placed_lost_soul_is_in_the_roster_and_not_in_the_kill_total() {
    let f = fields(&level(
        Some(2),
        &[[64, 0, 0, 3004, 7], [128, 0, 0, 3006, 7]],
        LevelStart::NewGame,
    ));
    let without_soul = fields(&level(Some(2), &[[64, 0, 0, 3004, 7]], LevelStart::NewGame));
    assert_eq!(
        value(&f, "level.total_kills"),
        value(&without_soul, "level.total_kills")
    );
    assert_eq!(read48(&f), Ok(48));
    for total in [1_i32, 3] {
        let g = with(&f, "level.total_kills", total.to_le_bytes().to_vec());
        assert_eq!(read48(&g), Err(DiagnosticError::Identity), "{total}");
    }
}

/// The player's `attacker` is the player's own body or an admitted monster
/// (p_inter.c:874): a zombieman is read, a pickup is refused. Pins the
/// attacker rule of `Diagnostic::validate_player`, private to `diagnostic.rs`.
#[test]
fn the_dsim48_reader_admits_a_player_or_a_monster_as_attacker_and_no_pickup() {
    use OriginalActorType as T;
    let f = fields(&level(
        Some(2),
        &[[64, 0, 0, 3004, 7], [128, 0, 0, 2007, 7]],
        LevelStart::NewGame,
    ));
    assert_eq!(read48(&f), Ok(48));
    let named = |ty: T| {
        let prefix = actor_of(&f, ty).expect("the attacker");
        let mut attacker = vec![1];
        attacker.extend(handle(slot_number(&prefix), generation_of(&f, &prefix)));
        with(&f, "original_player.0.attacker", attacker)
    };
    assert_eq!(read48(&named(T::MT_POSSESSED)), Ok(48));
    assert_eq!(read48(&named(T::MT_PLAYER)), Ok(48));
    assert_eq!(read48(&named(T::MT_CLIP)), Err(DiagnosticError::Identity));
}

// ---------------------------------------------------------------------------
// Floaters
// ---------------------------------------------------------------------------

/// A frame with one monster of DoomEd number `kind` placed.
fn monster_frame(kind: i16, ty: OriginalActorType) -> (Fields, String) {
    let f = fields(&level(Some(2), &[[64, 0, 0, kind, 7]], LevelStart::NewGame));
    let prefix = actor_of(&f, ty).expect("the monster");
    (f, prefix)
}
/// The zombieman of the plats room crunched to giblets (`PIT_ChangeSector`,
/// p_map.c:1261-1275) and given type `ty`, `extra` flags and vertical
/// momentum `momz`.
fn crunched(ty: OriginalActorType, extra: u32, momz: i32) -> Fields {
    let f = fields(&level(Some(2), &[[64, 0, 0, 3004, 7]], LevelStart::NewGame));
    let slot = actor_of(&f, OriginalActorType::MT_POSSESSED).expect("the zombieman");
    let dead =
        ((flags_of(&f, &slot) & !(MF_SOLID | MF_SHOOTABLE)) | MF_CORPSE | MF_DROPOFF) | extra;
    let int = |n: i32| n.to_le_bytes().to_vec();
    let mut g = f;
    for (name, v) in [
        (
            "state",
            OriginalState::S_GIBS.ordinal().to_le_bytes().to_vec(),
        ),
        ("tics", int(-1)),
        ("health", int(0)),
        ("height", int(0)),
        ("radius", int(0)),
        ("flags", dead.to_le_bytes().to_vec()),
        ("type", ty.ordinal().to_le_bytes().to_vec()),
        ("momz", int(momz)),
    ] {
        g = set(&g, &slot, name, v);
    }
    g
}

/// A Cacodemon carries `MF_FLOAT` and `MF_NOGRAVITY` exactly while shootable
/// (`P_KillMobj` clears all three, p_inter.c:675-678), has no vertical
/// momentum while shootable (nothing gives a live one any) and none upward
/// once dead (gravity alone, p_mobj.c:320-326). Pins every disjunct of
/// `Diagnostic::validate_floaters`' Cacodemon rule, private to `diagnostic.rs`.
#[test]
fn the_dsim48_reader_holds_the_cacodemons_float_gravity_and_momentum_rules() {
    let (f, prefix) = monster_frame(3005, OriginalActorType::MT_HEAD);
    let flags = flags_of(&f, &prefix);
    assert_eq!(read48(&f), Ok(48), "a placed Cacodemon");
    let refused = |g: Fields, what: &str| {
        assert_eq!(read48(&g), Err(DiagnosticError::Identity), "{what}");
    };
    let int = |n: i32| n.to_le_bytes().to_vec();
    refused(
        set(
            &f,
            &prefix,
            "flags",
            (flags & !MF_FLOAT).to_le_bytes().to_vec(),
        ),
        "shootable without MF_FLOAT",
    );
    refused(
        set(
            &f,
            &prefix,
            "flags",
            (flags & !MF_NOGRAVITY).to_le_bytes().to_vec(),
        ),
        "shootable without MF_NOGRAVITY",
    );
    refused(set(&f, &prefix, "momz", int(1)), "shootable rising");
    refused(set(&f, &prefix, "momz", int(-1)), "shootable falling");
    refused(
        set(
            &f,
            &prefix,
            "flags",
            (flags | MF_SKULLFLY).to_le_bytes().to_vec(),
        ),
        "charging",
    );
    let head = OriginalActorType::MT_HEAD;
    assert_eq!(read48(&crunched(head, 0, 0)), Ok(48), "a corpse at rest");
    assert_eq!(read48(&crunched(head, 0, -1)), Ok(48), "a corpse falling");
    refused(crunched(head, 0, 1), "a corpse rising");
}

/// A Lost Soul carries `MF_NOGRAVITY` always and `MF_FLOAT` exactly while
/// shootable (p_inter.c:675-678, info.c:1598), may carry `MF_SKULLFLY` only
/// while shootable (`A_SkullAttack`, p_enemy.c:1429) and has no vertical
/// momentum unless it does; `MF_SKULLFLY` is the Lost Soul's alone. Pins every
/// disjunct of `Diagnostic::validate_floaters`' Lost Soul rule and its
/// `MF_SKULLFLY` type rule, private to `diagnostic.rs`.
#[test]
fn the_dsim48_reader_holds_the_lost_souls_float_gravity_charge_and_momentum_rules() {
    let (f, prefix) = monster_frame(3006, OriginalActorType::MT_SKULL);
    let flags = flags_of(&f, &prefix);
    assert_eq!(read48(&f), Ok(48), "a placed Lost Soul");
    let refused = |g: Fields, what: &str| {
        assert_eq!(read48(&g), Err(DiagnosticError::Identity), "{what}");
    };
    let int = |n: i32| n.to_le_bytes().to_vec();
    let flagged = |bits: u32| set(&f, &prefix, "flags", bits.to_le_bytes().to_vec());
    refused(flagged(flags & !MF_FLOAT), "shootable without MF_FLOAT");
    refused(flagged(flags & !MF_NOGRAVITY), "without MF_NOGRAVITY");
    refused(set(&f, &prefix, "momz", int(1)), "not charging, rising");
    refused(set(&f, &prefix, "momz", int(-1)), "not charging, falling");
    assert_eq!(
        read48(&flagged(flags | MF_SKULLFLY)),
        Ok(48),
        "a live charging Lost Soul"
    );
    let skull = OriginalActorType::MT_SKULL;
    assert_eq!(
        read48(&crunched(skull, MF_NOGRAVITY, 0)),
        Ok(48),
        "a corpse"
    );
    refused(
        crunched(skull, MF_NOGRAVITY | MF_SKULLFLY, 0),
        "a charging corpse",
    );
}

/// `MF_SKULLFLY` and `MF_FLOAT` belong to the Cacodemon and the Lost Soul
/// (info.c:1494, 1598; `A_SkullAttack`, p_enemy.c:1429): a zombieman with either
/// is refused. Pins the type rules at the head of
/// `Diagnostic::validate_floaters`, private to `diagnostic.rs`.
#[test]
fn the_dsim48_reader_refuses_a_charging_zombieman() {
    let (f, prefix) = monster_frame(3004, OriginalActorType::MT_POSSESSED);
    let flags = flags_of(&f, &prefix);
    assert_eq!(read48(&f), Ok(48));
    for bit in [MF_SKULLFLY, MF_FLOAT, crate::floating::MF_INFLOAT] {
        let g = set(&f, &prefix, "flags", (flags | bit).to_le_bytes().to_vec());
        assert_eq!(read48(&g), Err(DiagnosticError::Identity), "{bit:#x}");
    }
}

// ---------------------------------------------------------------------------
// The execution profile
// ---------------------------------------------------------------------------

/// Every profile, in wire order (the order of `wire_id`).
pub(crate) const PROFILES: [P; 32] = [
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
    P::PlayerMonstersEpisode1V1,
    P::PlayerMonstersEpisode1V2,
    P::PlayerMonstersEpisode1V3,
    P::PlayerMonstersEpisode1V4,
    P::PlayerMonstersEpisode1V5,
    P::PlayerMonstersEpisode1V6,
    P::PlayerMonstersEpisode1V7,
    P::PlayerMonstersEpisode2V1,
    P::PlayerMonstersEpisode2V2,
    P::PlayerMonstersEpisode2V3,
];

/// Each capability predicate holds from the profile that introduced it and for
/// every later one, and for no earlier one: every profile "keeps its behaviour
/// byte for byte" and each is its predecessor plus one addition (the profile
/// docs of `OriginalExecutionProfile`). The table names the first wire id of
/// each. Pins the `has_*` predicates of `OriginalExecutionProfile`, which the
/// simulation consults through many paths no single frame reaches.
#[test]
fn each_capability_predicate_holds_from_its_profile_on() {
    for (at, p) in PROFILES.iter().enumerate() {
        assert_eq!(p.wire_id() as usize, at + 1, "{p:?}");
    }
    type Predicate = fn(P) -> bool;
    let table: [(&str, Predicate, u32); 31] = [
        ("has_player_body", P::has_player_body, 2),
        ("has_physical_player", P::has_physical_player, 3),
        ("has_player_commands", P::has_player_commands, 4),
        ("has_player_weapons", P::has_player_weapons, 7),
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

/// The Cacodemon, its ball, the Lost Soul and the Cyberdemon have an
/// executable role under the Episode 2 monster policy alone, and every earlier
/// policy refuses them as unsupported. Pins `require_role_for`'s monster arm
/// and its guard through `OriginalExecutionRegistry::admit_definition`.
#[test]
fn the_episode_2_monsters_are_admitted_by_the_monster_policy_alone() {
    use OriginalActorType as T;
    let types = [T::MT_HEAD, T::MT_HEADSHOT, T::MT_SKULL, T::MT_CYBORG];
    for profile in PROFILES.into_iter().filter(|p| p.wire_id() < 32) {
        let r = OriginalExecutionRegistry::new(profile).expect("the package");
        for ty in types {
            assert_eq!(
                r.admit_definition(DefinitionIdentity::Original(ty)),
                Err(OriginalRegistryError::Unsupported(
                    DefinitionIdentity::Original(ty)
                )),
                "{profile:?} {ty:?}"
            );
        }
    }
    let r = OriginalExecutionRegistry::new(P::PlayerMonstersEpisode2V3).expect("the package");
    for ty in types {
        assert_eq!(
            r.admit_definition(DefinitionIdentity::Original(ty)),
            Ok(ActorTypeId(ty.ordinal())),
            "{ty:?}"
        );
    }
}

/// An externally built registry whose context body record differs from the
/// package's is not admitted, and the package's own is. Pins
/// `OriginalExecutionRegistry::validate`'s body check through the public
/// `admit`.
#[test]
fn a_registry_with_a_wrong_body_record_is_not_admitted() {
    let profile = P::PlayerMonstersEpisode2V3;
    let own = OriginalExecutionRegistry::new(profile).expect("the package");
    let genuine = own.registry();
    let rebuilt = |radius_bump: i32| {
        let mut types = genuine.types().to_vec();
        types[usize::from(registry::body_slot().0)].properties[16] += radius_bump;
        ActorRegistry::new(genuine.states().to_vec(), types).expect("builds")
    };
    assert!(OriginalExecutionRegistry::admit(rebuilt(0), profile).is_ok());
    assert_eq!(
        OriginalExecutionRegistry::admit(rebuilt(1), profile).err(),
        Some(OriginalRegistryError::Registry)
    );
}

/// The Cyberdemon's states, and only they, are in the Cyberdemon's closure
/// (info.c:810-836); a state number past the table is in no closure. Pins
/// `is_cyborg_state`, whose one caller (`validate_entry`) is reached for every
/// monster state of the monster policy and cannot tell the answer from its
/// neighbour validator's.
#[test]
fn the_cyberdemons_states_alone_are_cyborg_states() {
    let state = |s: OriginalState| StateId(s.ordinal());
    for s in [OriginalState::S_CYBER_STND, OriginalState::S_CYBER_DIE10] {
        assert!(registry::is_cyborg_state(state(s)), "{s:?}");
    }
    for s in [
        OriginalState::S_TROO_STND,
        OriginalState::S_HEAD_STND,
        OriginalState::S_SKULL_STND,
    ] {
        assert!(!registry::is_cyborg_state(state(s)), "{s:?}");
    }
    assert!(!registry::is_cyborg_state(StateId(u16::MAX)));
}

/// The bit masks `is_missile_type` and `is_extended_monster` agree with the
/// predicates they stand for on every ordinal and past the table. The
/// registry checks this at compile time over 0..256; this repeats it where a
/// run observes it.
#[test]
fn the_type_masks_agree_with_their_predicates_on_every_ordinal() {
    for t in 0..=300_u16 {
        let ty = ActorTypeId(t);
        assert_eq!(
            registry::is_missile_type(ty),
            registry::is_fireball(ty)
                || registry::is_rocket(ty)
                || registry::is_bruiser_shot(ty)
                || registry::is_plasma(ty)
                || registry::is_head_shot(ty),
            "missile {t}"
        );
        assert_eq!(
            registry::is_extended_monster(ty),
            registry::is_former_human(ty)
                || registry::is_imp(ty)
                || registry::is_spectre(ty)
                || registry::is_bruiser(ty)
                || registry::is_head(ty)
                || registry::is_skull(ty)
                || registry::is_cyborg(ty),
            "monster {t}"
        );
    }
}
