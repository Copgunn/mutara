//! Wire 30 (`PlayerMonstersEpisode2V1`, DSIM46): Rust-only tests of the DSIM46
//! writer and reader against DSIM45 on the same play. No genuine engine runs here
//! (`wire30_genuine_tests` compares with it); the map is the M4a plats room
//! (`tests/reference/m4a_wads/plats.wad`, demo `PLATS1`), whose lifts make DSIM46
//! plat records.
use crate::*;

fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
/// The plats room's texture table: its sidedef textures and every texture of the
/// registered switch list, which the constructor requires (ruling R3), 128 high.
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

/// The plats room under wire 29 (`lines` false) or wire 30, and PLATS1's commands.
pub(crate) fn level(lines: bool) -> (Simulation, Vec<TicCommand>) {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let bytes = reference("m4a_wads/plats.wad");
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let map = doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map");
    let (none, new) = (MapContextOptions::default(), LevelStart::NewGame);
    let s = if lines {
        Simulation::original_player_episode2_v1_level_at(
            map,
            1,
            skill,
            h.parameters,
            textures(),
            GameMode::Registered,
            none,
            new,
            0,
        )
    } else {
        Simulation::original_player_episode1_v7_level_at(map, 1, skill, h.parameters, none, new, 0)
    };
    (s.expect("the room loads"), d.commands)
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
fn read46(fields: &[(String, Vec<u8>)]) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v1(&encode(46, fields), DiagnosticLimits::default())
        .map(|d| d.version())
}
const EXTRAS: [&str; 3] = [".oldstatus", ".tag", ".active_slot"];

/// DSIM46 on a play with lifts is DSIM45 of the same play with profile 30, the
/// wire-30 context, `oldstatus`, `tag` and `active_slot` after each plat's `type`,
/// `actors.game_mode` (registered, 1) after `actors.parameters` and
/// `map.texture_heights` after the map fields; the DSIM46 reader reads every
/// capture and the DSIM45 reader refuses version 46.
#[test]
fn dsim46_is_dsim45_with_the_wire_30_fields() {
    let ((mut s45, commands), (mut s46, _)) = (level(false), level(true));
    let none = TicCommand::default();
    let (mut plats, mut captures) = (0, 0);
    for c in std::iter::once(None).chain(commands.iter().map(Some)) {
        if let Some(c) = c {
            s45.advance([*c, none, none, none]).expect("a wire 29 tic");
            s46.advance([*c, none, none, none]).expect("a wire 30 tic");
        }
        let (f45, f46) = (fields(&s45), fields(&s46));
        assert_eq!(s46.snapshot().version(), 46);
        assert_eq!(read46(&f46), Ok(46), "tic {}", s46.tic());
        assert_eq!(
            Diagnostic::decode_episode1_v7(&encode(46, &f46), DiagnosticLimits::default()).err(),
            Some(DiagnosticError::Version(46))
        );
        let mut rest = Vec::new();
        for (i, (p, v)) in f46.iter().enumerate() {
            if EXTRAS.iter().any(|e| p.ends_with(e)) {
                assert!(
                    f46[i - EXTRAS.iter().position(|e| p.ends_with(e)).unwrap() - 1]
                        .0
                        .ends_with(".type")
                );
                plats += usize::from(p.ends_with(".tag"));
                continue;
            }
            match p.as_str() {
                "profile" => rest.push((p.clone(), 29_u32.to_le_bytes().to_vec())),
                "context.schema" => {
                    rest.push((p.clone(), PLAYER_EPISODE1_V7_CONTEXT_SCHEMA.to_vec()))
                }
                "map.texture_heights" => assert_eq!(i, f46.len() - 1),
                "actors.game_mode" => {
                    assert_eq!(
                        (f46[i - 1].0.as_str(), &v[..]),
                        ("actors.parameters", &[1][..])
                    )
                }
                _ => rest.push((p.clone(), v.clone())),
            }
        }
        assert_eq!(rest, f45, "tic {}", s46.tic());
        captures += 1;
    }
    assert!(plats > 0, "a plat record");
    eprintln!("{captures} captures, {plats} plat records");
}

/// The DSIM46 reader's own rules on a capture with a lift: the texture table's
/// presence and framing, the game mode (registered 1 or retail 3), a plat's `active_slot` (0 to 29) and `tag` (its
/// sector's), and a door type it widens but a plat status it bounds.
#[test]
fn the_dsim46_reader_refuses_what_wire_30_cannot_hold() {
    let (mut s, commands) = level(true);
    let none = TicCommand::default();
    let mut c = commands.iter();
    let f = loop {
        let f = fields(&s);
        if f.iter().any(|(p, _)| p.ends_with(".active_slot")) {
            break f;
        }
        s.advance([*c.next().expect("a lift starts"), none, none, none])
            .expect("a tic");
    };
    let set = |path: &str, value: Option<Vec<u8>>| -> Fields {
        let at = f.iter().position(|(p, _)| p.ends_with(path)).expect(path);
        let mut g = f.clone();
        match value {
            Some(v) => g[at].1 = v,
            None => drop(g.remove(at)),
        }
        g
    };
    assert_eq!(read46(&f), Ok(46));
    assert_eq!(
        read46(&set("map.texture_heights", None)),
        Err(DiagnosticError::Structure)
    );
    assert_eq!(
        read46(&set("map.texture_heights", Some(vec![0; 9]))),
        Err(DiagnosticError::Structure)
    );
    for (mode, want) in [
        (None, Err(DiagnosticError::Structure)),
        (Some(vec![3]), Ok(46)),
        (Some(vec![0]), Err(DiagnosticError::Structure)),
        (Some(vec![2]), Err(DiagnosticError::Structure)),
        (Some(vec![1, 0]), Err(DiagnosticError::Structure)),
    ] {
        assert_eq!(
            read46(&set("actors.game_mode", mode.clone())),
            want,
            "{mode:?}"
        );
    }
    assert_eq!(
        read46(&set(".active_slot", Some(vec![30]))),
        Err(DiagnosticError::Identity)
    );
    assert_eq!(read46(&set(".active_slot", Some(vec![29]))), Ok(46));
    assert_eq!(
        read46(&set(".oldstatus", Some(vec![3]))),
        Err(DiagnosticError::Identity)
    );
    let tag = f
        .iter()
        .find(|(p, _)| p.ends_with(".tag"))
        .expect("tag")
        .1
        .clone();
    let other = (i16::from_le_bytes([tag[0], tag[1]]) + 1)
        .to_le_bytes()
        .to_vec();
    assert_eq!(
        read46(&set(".tag", Some(other))),
        Err(DiagnosticError::Identity)
    );
    assert_eq!(read46(&set(".status", Some(vec![3]))), Ok(46), "in stasis");
    assert_eq!(
        read46(&set(".status", Some(vec![4]))),
        Err(DiagnosticError::Identity)
    );
}

/// The constructor's game mode (ruling R3): registered and retail load the plats
/// room; shareware, commercial and indetermined are refused
/// ([`Wire30Stop::GameMode`]); a texture of the mode's switch list or a sidedef
/// texture missing from the table is refused ([`Wire30Stop::UnknownTexture`]:
/// `R_TextureNumForName` stops the original, p_switch.c:144-145, p_setup.c:456-458),
/// except that retail never looks up Episode 2's switch textures
/// (p_switch.c:113-119), so their absence loads there.
#[test]
fn the_constructor_admits_registered_and_retail_with_their_switch_textures() {
    let load = |mode: GameMode, table: TextureHeights| {
        let bytes = reference("m4a_wads/plats.wad");
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
        let map =
            doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map");
        Simulation::original_player_episode2_v1_level_at(
            map,
            1,
            Skill::Medium,
            GameParameters::default(),
            table,
            mode,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .map(|s| s.world.game_mode)
        .map_err(|e| match e {
            LevelStartError::Setup(SimError::Wire30Stop(stop)) => stop,
            e => panic!("{e:?}"),
        })
    };
    for mode in [GameMode::Registered, GameMode::Retail] {
        assert_eq!(load(mode, textures()), Ok(Some(mode)));
    }
    for mode in [
        GameMode::Shareware,
        GameMode::Commercial,
        GameMode::Indetermined,
    ] {
        assert_eq!(load(mode, textures()), Err(Wire30Stop::GameMode));
    }
    let without = |name: &[u8]| -> TextureHeights {
        textures()
            .into_iter()
            .filter(|(t, _)| !t.starts_with(name))
            .collect()
    };
    type Loaded = Result<Option<GameMode>, Wire30Stop>;
    let cases: [(&[u8], GameMode, Loaded); 5] = [
        (
            b"SW2BLUE",
            GameMode::Registered,
            Err(Wire30Stop::UnknownTexture),
        ),
        (b"SW2BLUE", GameMode::Retail, Ok(Some(GameMode::Retail))),
        (
            b"SW1STRTN",
            GameMode::Retail,
            Err(Wire30Stop::UnknownTexture),
        ),
        (
            b"STARTAN2",
            GameMode::Retail,
            Err(Wire30Stop::UnknownTexture),
        ),
        (
            b"PLAT1",
            GameMode::Registered,
            Err(Wire30Stop::UnknownTexture),
        ),
    ];
    for (name, mode, want) in cases {
        assert_eq!(load(mode, without(name)), want, "{mode:?} without {name:?}");
    }
}
