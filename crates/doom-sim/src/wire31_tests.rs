//! Wire 31 (`PlayerMonstersEpisode2V2`, DSIM47): Rust-only tests of the DSIM47
//! writer and reader against DSIM46 on the same play, of the player's
//! `fixedcolormap` (p_user.c:362-383), of the temporary load refusal
//! ([`Wire31Pending`]) and of step 2's reader rules for the cells, the rifle
//! and the plasma ball. No genuine engine runs here (`wire31_genuine_tests`
//! compares with it); the map is the M4a plats room of `wire30_tests`.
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
/// The plats room (with `extra` things) under wire 30 or 31, and PLATS1's
/// commands.
fn level(
    things: bool,
    extra: &[[i16; 5]],
) -> (Result<Simulation, LevelStartError>, Vec<TicCommand>) {
    level_from(things, extra, LevelStart::NewGame)
}
/// [`level`] from `start`.
fn level_from(
    things: bool,
    extra: &[[i16; 5]],
    start: LevelStart,
) -> (Result<Simulation, LevelStartError>, Vec<TicCommand>) {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let at = if things {
        Simulation::original_player_episode2_v2_level_at
    } else {
        Simulation::original_player_episode2_v1_level_at
    };
    let s = at(
        map(extra),
        1,
        skill,
        h.parameters,
        textures(),
        GameMode::Registered,
        MapContextOptions::default(),
        start,
        0,
    );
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
fn read47(fields: &[(String, Vec<u8>)]) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v2(&encode(47, fields), DiagnosticLimits::default())
        .map(|d| d.version())
}
const FIXED: &str = "original_player.0.fixed_colormap";

/// DSIM47 on PLATS1 is DSIM46 of the same play with profile 31, the wire-31
/// context and `original_player.0.fixed_colormap` (0: no power) right after
/// `original_player.0.backpack`; the DSIM47 reader reads every capture, the
/// DSIM46 reader refuses version 47 and the DSIM47 reader version 46.
#[test]
fn dsim47_is_dsim46_with_the_fixed_colormap() {
    let ((s46, commands), (s47, _)) = (level(false, &[]), level(true, &[]));
    let (mut s46, mut s47) = (s46.expect("wire 30 loads"), s47.expect("wire 31 loads"));
    let none = TicCommand::default();
    let mut captures = 0;
    for c in std::iter::once(None).chain(commands.iter().map(Some)) {
        if let Some(c) = c {
            s46.advance([*c, none, none, none]).expect("a wire 30 tic");
            s47.advance([*c, none, none, none]).expect("a wire 31 tic");
        }
        let (f46, f47) = (fields(&s46), fields(&s47));
        assert_eq!(s47.snapshot().version(), 47);
        assert_eq!(read47(&f47), Ok(47), "tic {}", s47.tic());
        assert_eq!(
            Diagnostic::decode_episode2_v1(&encode(47, &f47), DiagnosticLimits::default()).err(),
            Some(DiagnosticError::Version(47))
        );
        assert_eq!(
            Diagnostic::decode_episode2_v2(&encode(46, &f46), DiagnosticLimits::default()).err(),
            Some(DiagnosticError::Version(46))
        );
        let mut rest = Vec::new();
        for (i, (p, v)) in f47.iter().enumerate() {
            match p.as_str() {
                "profile" => {
                    assert_eq!(v, &31_u32.to_le_bytes());
                    rest.push((p.clone(), 30_u32.to_le_bytes().to_vec()));
                }
                "context.schema" => {
                    assert_eq!(v, PLAYER_EPISODE2_V2_CONTEXT_SCHEMA);
                    rest.push((p.clone(), PLAYER_EPISODE2_V1_CONTEXT_SCHEMA.to_vec()));
                }
                FIXED => {
                    assert_eq!(
                        (f47[i - 1].0.as_str(), &v[..]),
                        ("original_player.0.backpack", &[0][..])
                    );
                }
                _ => rest.push((p.clone(), v.clone())),
            }
        }
        assert_eq!(rest, f46, "tic {}", s47.tic());
        captures += 1;
    }
    assert_eq!(captures, commands.len() + 1);
}

/// The DSIM47 reader's own rules: `fixed_colormap` is present, one byte, 0, 1 or
/// 32, 32 only with invulnerability and 1 only with the light visor; the
/// invulnerability counter is at most INVULNTICS and strength any nonnegative
/// count; a skull key may be owned; the messages 31 to 38 exist and 39 does not;
/// and the plasma rifle needs its ownership bit when ready.
#[test]
fn the_dsim47_reader_holds_the_wire_31_domains() {
    let (s, _) = level(true, &[]);
    let f = fields(&s.expect("wire 31 loads"));
    let set = |changes: &[(&str, Option<Vec<u8>>)]| -> Fields {
        let mut g = f.clone();
        for (path, value) in changes {
            let at = g.iter().position(|(p, _)| p == path).expect(path);
            match value {
                Some(v) => g[at].1.clone_from(v),
                None => drop(g.remove(at)),
            }
        }
        g
    };
    let i = |v: i32| Some(v.to_le_bytes().to_vec());
    let (pw0, pw1, pw5) = (
        "original_player.0.powers.0",
        "original_player.0.powers.1",
        "original_player.0.powers.5",
    );
    assert_eq!(read47(&f), Ok(47));
    for (changes, want) in [
        (vec![(FIXED, None)], Err(DiagnosticError::Structure)),
        (
            vec![(FIXED, Some(vec![0, 0]))],
            Err(DiagnosticError::Structure),
        ),
        (vec![(FIXED, Some(vec![2]))], Err(DiagnosticError::Identity)),
        (
            vec![(FIXED, Some(vec![32]))],
            Err(DiagnosticError::Identity),
        ),
        (vec![(FIXED, Some(vec![1]))], Err(DiagnosticError::Identity)),
        (vec![(FIXED, Some(vec![32])), (pw0, i(1))], Ok(47)),
        (vec![(FIXED, Some(vec![1])), (pw5, i(1))], Ok(47)),
        (
            vec![(FIXED, Some(vec![1])), (pw0, i(1))],
            Err(DiagnosticError::Identity),
        ),
        (vec![(pw0, i(1050))], Ok(47)),
        (vec![(pw0, i(1051))], Err(DiagnosticError::Identity)),
        (vec![(pw0, i(-1))], Err(DiagnosticError::Identity)),
        (vec![(pw1, i(i32::MAX))], Ok(47)),
        (vec![(pw1, i(-1))], Err(DiagnosticError::Identity)),
        (vec![("original_player.0.cards.5", Some(vec![1]))], Ok(47)),
        (
            vec![("original_player.0.cards.3", Some(vec![2]))],
            Err(DiagnosticError::Identity),
        ),
        (
            vec![("original_player.0.pickups.message", Some(vec![31]))],
            Ok(47),
        ),
        (
            vec![("original_player.0.pickups.message", Some(vec![38]))],
            Ok(47),
        ),
        (
            vec![("original_player.0.pickups.message", Some(vec![39]))],
            Err(DiagnosticError::Structure),
        ),
        (
            vec![("original_player.0.weapons.pending", Some(vec![5]))],
            Err(DiagnosticError::Schema),
        ),
    ] {
        assert_eq!(read47(&set(&changes)), want, "{changes:?}");
    }
    // The same field in a DSIM46 frame is refused.
    let mut f46 = set(&[(FIXED, None)]);
    for (p, v) in &mut f46 {
        match p.as_str() {
            "profile" => *v = 30_u32.to_le_bytes().to_vec(),
            "context.schema" => *v = PLAYER_EPISODE2_V1_CONTEXT_SCHEMA.to_vec(),
            _ => {}
        }
    }
    assert!(Diagnostic::decode_episode2_v1(&encode(46, &f46), DiagnosticLimits::default()).is_ok());
    let k = f46
        .iter()
        .position(|(p, _)| p == "original_player.0.backpack")
        .expect("backpack");
    f46.insert(k + 1, (FIXED.to_owned(), vec![0]));
    assert_eq!(
        Diagnostic::decode_episode2_v1(&encode(46, &f46), DiagnosticLimits::default()).err(),
        Some(DiagnosticError::Schema)
    );
}

/// `P_PlayerThink`'s colormap (p_user.c:362-383) after the countdown of the same
/// think: the light visor gives 1 above `4*32` or with bit 3 set, else 0;
/// invulnerability takes precedence with 32 on the same rule. Wire 30 leaves
/// the state 0.
#[test]
fn the_colormap_follows_the_powers_after_the_countdown() {
    use crate::things::fixed_colormap;
    for (powers, want) in [
        ([0, 0, 0, 0, 0, 0], 0),
        ([0, 0, 0, 0, 0, 129], 1),
        ([0, 0, 0, 0, 0, 128], 0),
        ([0, 0, 0, 0, 0, 120], 1),
        ([0, 0, 0, 0, 0, 112], 0),
        ([129, 0, 0, 0, 0, 0], 32),
        ([128, 0, 0, 0, 0, 4200], 0),
        ([8, 0, 0, 0, 0, 4200], 32),
        ([0, 1, 0, 0, 1, 0], 0),
    ] {
        assert_eq!(fixed_colormap(&powers), want, "{powers:?}");
    }
    let none = TicCommand::default();
    for (things, before, after) in [
        (true, 130, 1),
        (true, 129, 0),
        (true, 121, 1),
        (false, 130, 0),
    ] {
        let (s, _) = level(things, &[]);
        let mut s = s.expect("loads");
        let p = s.original_player.as_mut().expect("player");
        p.powers.as_mut().expect("powers").powers[5] = before;
        s.advance([none; 4]).expect("a tic");
        let p = s.original_player.as_ref().expect("player");
        assert_eq!(p.powers.expect("powers").powers[5], before - 1);
        assert_eq!(p.fixed_colormap, after, "wire 31 {things}, {before}");
        if things {
            let f = fields(&s);
            let v = &f.iter().find(|(p, _)| p == FIXED).expect(FIXED).1;
            assert_eq!(v, &[after]);
            assert_eq!(read47(&f), Ok(47));
        }
    }
}

/// Until later steps build them, a wire 31 thing placed on the frame's skill
/// refuses the load in lump order ([`Wire31Pending::Thing`]); one filtered out
/// by its options loads, and so do steps 2 to 4's (2004, 2047, 17, 40, 39, 38, 2022, 2023); wire 30 refuses
/// every one as before (`MapSpawnError::UnsupportedType`).
#[test]
fn a_wire_31_thing_refuses_the_load_until_its_step() {
    let refusal = |things: bool, extra: &[[i16; 5]]| match level(things, extra).0 {
        Ok(_) => None,
        Err(LevelStartError::Setup(e)) => Some(e),
        Err(e) => panic!("{e:?}"),
    };
    let at = |kind: i16, options: i16| [64, 0, 0, kind, options];
    for kind in crate::things::WIRE31_THINGS {
        let built = [2004, 2047, 17, 40, 39, 38, 2022, 2023].contains(&kind);
        assert_eq!(
            refusal(true, &[at(kind, 7)]),
            (!built).then_some(SimError::Wire31Pending(Wire31Pending::Thing(kind))),
            "{kind}"
        );
        assert_eq!(
            refusal(false, &[at(kind, 7)]),
            Some(SimError::MapSpawn(MapSpawnError::UnsupportedType(kind))),
            "{kind}"
        );
    }
    assert_eq!(
        refusal(true, &[at(30, 7), at(2004, 7)]),
        Some(SimError::Wire31Pending(Wire31Pending::Thing(30)))
    );
    assert_eq!(refusal(true, &[at(2004, 16 | 7), at(17, 0)]), None);
}

/// A carried plasma rifle (`G_PlayerFinishLevel` keeps the weapons,
/// g_game.c:779-794): wire 31 loads it since step 2 and its first capture is
/// read by DSIM47, wire 30 refuses it as a weapon set it cannot hold; the DSIM47
/// reader admits it in the start group and the player block, and the DSIM46
/// reader does not.
#[test]
fn a_carried_plasma_rifle_is_refused_until_step_2_and_read_by_dsim47() {
    let base = crate::carried_start::reborn_player(0);
    let carried = |owned: u16, ready: Weapon| {
        LevelStart::Carried(CarriedStart {
            weapons_owned: owned,
            ready_weapon: ready,
            ..base
        })
    };
    for (owned, ready) in [(3 | 32, Weapon::Pistol), (3 | 32, Weapon::Plasma)] {
        let s = level_from(true, &[], carried(owned, ready)).0;
        assert_eq!(
            read47(&fields(&s.expect("a carried plasma rifle loads"))),
            Ok(47)
        );
        assert_eq!(
            level_from(false, &[], carried(owned, ready)).0.err(),
            Some(LevelStartError::Carried(CarriedField::Weapons))
        );
    }
    let s = level_from(true, &[], carried(3 | 4, Weapon::Pistol)).0;
    let mut f = fields(&s.expect("a carried shotgun loads"));
    assert_eq!(read47(&f), Ok(47));
    for (p, v) in &mut f {
        if p == "level.start.weapons_owned" || p == "original_player.0.weapons.owned" {
            *v = (3_u16 | 4 | 32).to_le_bytes().to_vec();
        }
    }
    assert_eq!(read47(&f), Ok(47), "a carried plasma rifle");
    for (p, v) in &mut f {
        match p.as_str() {
            "profile" => *v = 30_u32.to_le_bytes().to_vec(),
            "context.schema" => *v = PLAYER_EPISODE2_V1_CONTEXT_SCHEMA.to_vec(),
            _ => {}
        }
    }
    f.retain(|(p, _)| p != FIXED);
    assert_eq!(
        Diagnostic::decode_episode2_v1(&encode(46, &f), DiagnosticLimits::default()).err(),
        Some(DiagnosticError::Schema)
    );
}

/// The slot and field prefix of the first occupied actor of type `ty`.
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
/// `f` with the field `path` set to `value`.
fn with(f: &Fields, path: &str, value: Vec<u8>) -> Fields {
    let mut g = f.clone();
    g.iter_mut().find(|(p, _)| p == path).expect(path).1 = value;
    g
}
/// `f` as a DSIM46 frame (profile 30, the wire-30 context, no fixed colour map).
fn as46(f: &Fields) -> Vec<u8> {
    let mut g: Fields = f.iter().filter(|(p, _)| p != FIXED).cloned().collect();
    for (p, v) in &mut g {
        match p.as_str() {
            "profile" => *v = 30_u32.to_le_bytes().to_vec(),
            "context.schema" => *v = PLAYER_EPISODE2_V1_CONTEXT_SCHEMA.to_vec(),
            _ => {}
        }
    }
    encode(46, &g)
}

/// Step 2's DSIM47 rules (decision L1): the cell (2047), the cell pack (17) and
/// the plasma rifle (2004) are read under the pickup rules of their roles
/// (spawn state and sprite, p_mobj.c:708-797, info.c), and the plasma ball
/// (`MT_PLASMA`, fired by `A_FirePlasma`, p_pspr.c:577-589) in the states of
/// its own chain; another type's state is refused, and the DSIM46 reader
/// refuses all four.
#[test]
fn the_dsim47_reader_holds_the_cells_the_rifle_and_the_ball() {
    let at = |kind: i16, x: i16| [x, 0, 0, kind, 7];
    let (s, _) = level(true, &[at(2047, 64), at(17, 96), at(2004, 128)]);
    let f = fields(&s.expect("step 2's things load"));
    assert_eq!(read47(&f), Ok(47));
    let state = |s: OriginalState| s.ordinal().to_le_bytes().to_vec();
    for (ty, own, other) in [
        (
            OriginalActorType::MT_MISC20,
            OriginalState::S_CELL,
            OriginalState::S_CELP,
        ),
        (
            OriginalActorType::MT_MISC21,
            OriginalState::S_CELP,
            OriginalState::S_PMAP,
        ),
        (
            OriginalActorType::MT_MISC28,
            OriginalState::S_PLAS,
            OriginalState::S_CELL,
        ),
    ] {
        let prefix = actor_of(&f, ty).expect("placed");
        let path = format!("{prefix}.state");
        assert_eq!(f.iter().find(|(p, _)| *p == path).unwrap().1, state(own));
        assert!(read47(&with(&f, &path, state(other))).is_err(), "{ty:?}");
        let flags = format!("{prefix}.flags");
        assert!(
            read47(&with(&f, &flags, 0_u32.to_le_bytes().to_vec())).is_err(),
            "{ty:?} without MF_SPECIAL"
        );
    }
    assert!(Diagnostic::decode_episode2_v1(&as46(&f), DiagnosticLimits::default()).is_err());

    // The rifle carried ready with 40 cells and fired: every capture is read,
    // and one carries a live ball.
    let start = LevelStart::Carried(CarriedStart {
        weapons_owned: 3 | 32,
        ready_weapon: Weapon::Plasma,
        ammo: [50, 0, 40, 0],
        ..crate::carried_start::reborn_player(0)
    });
    let mut s = level_from(true, &[], start)
        .0
        .expect("a carried rifle loads");
    let fire = TicCommand {
        buttons: BT_ATTACK,
        ..TicCommand::default()
    };
    let none = TicCommand::default();
    let mut ball = None;
    for _ in 0..60 {
        s.advance([fire, none, none, none])
            .expect("the rifle fires");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
        if let Some(prefix) = actor_of(&f, OriginalActorType::MT_PLASMA) {
            ball = Some((f, prefix));
            break;
        }
    }
    let (f, prefix) = ball.expect("a ball within 60 tics");
    let path = format!("{prefix}.state");
    assert!(read47(&with(&f, &path, state(OriginalState::S_ROCKET))).is_err());
    assert_eq!(
        read47(&with(&f, &path, state(OriginalState::S_PLASEXP))),
        Ok(47),
        "the death chain"
    );
    assert!(Diagnostic::decode_episode2_v1(&as46(&f), DiagnosticLimits::default()).is_err());
}

/// Step 3's DSIM47 rules (decisions L1, L3): the skull keys 40, 39 and 38
/// (`MF_SPECIAL|MF_NOTDMATCH`, info.c:2408-2482) are read under the pickup rules
/// of their roles: the keycards' spawn loop of two 10-tic states (info.c:970-975),
/// seen on every capture of 25 idle tics; another state or the flags without
/// `MF_NOTDMATCH` are refused, and the DSIM46 reader refuses the frame.
#[test]
fn the_dsim47_reader_holds_the_skull_keys() {
    let at = |kind: i16, x: i16| [x, 0, 0, kind, 7];
    let (s, _) = level(true, &[at(40, 64), at(39, 96), at(38, 128)]);
    let mut s = s.expect("the skull keys load");
    let state = |s: OriginalState| s.ordinal().to_le_bytes().to_vec();
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47));
    for (ty, other) in [
        (OriginalActorType::MT_MISC9, OriginalState::S_YSKULL),
        (OriginalActorType::MT_MISC7, OriginalState::S_RSKULL),
        (OriginalActorType::MT_MISC8, OriginalState::S_BKEY),
    ] {
        let prefix = actor_of(&f, ty).expect("placed");
        assert!(read47(&with(&f, &format!("{prefix}.state"), state(other))).is_err());
        let flags = format!("{prefix}.flags");
        assert!(
            read47(&with(&f, &flags, 1_u32.to_le_bytes().to_vec())).is_err(),
            "{ty:?} without MF_NOTDMATCH"
        );
    }
    assert!(Diagnostic::decode_episode2_v1(&as46(&f), DiagnosticLimits::default()).is_err());
    let mut seen = Vec::new();
    for _ in 0..25 {
        s.advance([TicCommand::default(); 4]).expect("a tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
        for ty in [
            OriginalActorType::MT_MISC9,
            OriginalActorType::MT_MISC7,
            OriginalActorType::MT_MISC8,
        ] {
            let path = format!("{}.state", actor_of(&f, ty).expect("placed"));
            seen.push(f.iter().find(|(p, _)| *p == path).expect("state").1.clone());
        }
    }
    for second in [
        OriginalState::S_BSKULL2,
        OriginalState::S_YSKULL2,
        OriginalState::S_RSKULL2,
    ] {
        assert!(seen.contains(&state(second)), "{second:?}");
    }
}
