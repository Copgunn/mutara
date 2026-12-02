//! Wire 31 (`PlayerMonstersEpisode2V2`, DSIM47): Rust-only tests of the DSIM47
//! writer and reader against DSIM46 on the same play, of the player's
//! `fixedcolormap` (p_user.c:362-383), of the load of every wire 31 thing, of
//! the reader rules of steps 2 to 4 (the cells, the
//! rifle and the plasma ball; the skull keys; invulnerability and berserk), and
//! of step 4's refusal of strength at `INT_MAX`, the invulnerability test's
//! bound and the powers at a level's end. No genuine engine runs here (`wire31_genuine_tests`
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
    map_special(extra, None)
}
/// [`map`] with every sector's special set to `special`.
fn map_special(extra: &[[i16; 5]], special: Option<i16>) -> doom_map::Map {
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
        if let (b"SECTORS\0", Some(special)) = (&bytes[at + 8..at + 16], special) {
            for sector in out[offset..].chunks_exact_mut(26) {
                sector[22..24].copy_from_slice(&special.to_le_bytes());
            }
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
/// 32, 32 only with invulnerability and 1 only with the light visor (the exact
/// rule: `the_colour_map_is_the_function_of_the_powers_the_think_saw`); the
/// invulnerability counter is at most INVULNTICS and strength any nonnegative
/// count; a skull key may be owned; the messages 31 to 38 exist and 39 does not;
/// and the plasma rifle needs its ownership bit when ready. A DSIM46 frame
/// holding the field is read by the DSIM46 reader as before.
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
        (vec![(FIXED, Some(vec![32])), (pw0, i(129))], Ok(47)),
        (vec![(FIXED, Some(vec![1])), (pw5, i(129))], Ok(47)),
        (
            vec![(FIXED, Some(vec![1])), (pw0, i(1))],
            Err(DiagnosticError::Identity),
        ),
        (vec![(pw0, i(1050))], Ok(47)),
        (vec![(pw0, i(1051))], Err(DiagnosticError::Identity)),
        (vec![(pw0, i(-1))], Err(DiagnosticError::Identity)),
        (
            vec![(FIXED, Some(vec![32])), (pw0, i(1051))],
            Err(DiagnosticError::Identity),
        ),
        (
            vec![(FIXED, Some(vec![32])), (pw0, i(-1))],
            Err(DiagnosticError::Identity),
        ),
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
    // The same field in a DSIM46 frame, any value, is read as at master 27cfea84
    // (seen there): the older readers were not changed to refuse it (wires 1 to
    // 30 are frozen; STATE_FORMAT's wire 26 precedent).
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
    for v in [0, 1, 32, 7] {
        let mut g = f46.clone();
        g.insert(k + 1, (FIXED.to_owned(), vec![v]));
        let bytes = encode(46, &g);
        let read = Diagnostic::decode_episode2_v1(&bytes, DiagnosticLimits::default());
        assert_eq!(read.map(|d| d.version()), Ok(46), "{v}");
    }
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

/// The DSIM47 reader's colour map rule (decision L13, finding 3 of the review):
/// the map is `things::fixed_colormap` of the counters the last live think saw
/// (p_user.c:362-383). Refused: 32 with invulnerability 100 (unlit), 1 with
/// invulnerability 500 (32), 1 with the visor at 100 (unlit) and 0 with
/// invulnerability 500. Read: a counter at `INVULNTICS` or `INFRATICS` is a
/// pickup after the think (p_tick.c:150-152, p_inter.c:294-298, 307-311), the map
/// that of any smaller count (0 with 1050 and the visor at 4000: an unlit blink
/// count, p_user.c:363-370). A dead player (a visor, then a 20-damage floor)
/// keeps the map of its last live think (p_user.c:258-262) and holds no
/// invulnerability (32 with 500 is read alive, refused dead).
#[test]
fn the_colour_map_is_the_function_of_the_powers_the_think_saw() {
    let (s, _) = level(true, &[]);
    let f = fields(&s.expect("wire 31 loads"));
    let set = |f: &Fields, fixed: u8, pw0: i32, pw5: i32| {
        let f = with(f, FIXED, vec![fixed]);
        let f = with(&f, "original_player.0.powers.0", pw0.to_le_bytes().to_vec());
        read47(&with(
            &f,
            "original_player.0.powers.5",
            pw5.to_le_bytes().to_vec(),
        ))
    };
    let refused = Err(DiagnosticError::Identity);
    for (fixed, pw0, pw5, want) in [
        (32, 100, 0, refused),
        (1, 500, 0, refused),
        (1, 0, 100, refused),
        (0, 500, 0, refused),
        (32, 8, 0, Ok(47)),
        (0, 8, 0, refused),
        (0, 7, 0, Ok(47)),
        (0, 1050, 0, Ok(47)),
        (32, 1050, 0, Ok(47)),
        (1, 1050, 4000, Ok(47)),
        (1, 1050, 0, refused),
        (0, 1050, 4000, Ok(47)),
        (32, 500, 0, Ok(47)),
        (0, 0, 4200, Ok(47)),
        (1, 0, 4200, Ok(47)),
        (32, 0, 4200, refused),
        (32, 1050, 4200, Ok(47)),
    ] {
        assert_eq!(set(&f, fixed, pw0, pw5), want, "{fixed} {pw0} {pw5}");
    }
    let (x, y) = start();
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let mut s = Simulation::original_player_episode2_v2_level_at(
        map_special(&[[x, y, 0, 2045, 7]], Some(16)),
        1,
        Skill::Medium,
        h.parameters,
        textures(),
        GameMode::Registered,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("loads");
    let nudge = TicCommand {
        forward: 1,
        ..TicCommand::default()
    };
    s.advance([
        nudge,
        TicCommand::default(),
        TicCommand::default(),
        TicCommand::default(),
    ])
    .expect("the pickup tic");
    let f = fields(&s);
    assert_eq!(
        (value(&f, FIXED), int(&f, "original_player.0.powers.5")),
        (&[0][..], 4200)
    );
    assert_eq!(read47(&f), Ok(47), "the pickup tic: the think saw no visor");
    let mut dead = 0;
    for _ in 0..300 {
        s.advance([TicCommand::default(); 4]).expect("a tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
        if value(&f, "original_player.0.state") == [1] {
            let pw5 = int(&f, "original_player.0.powers.5");
            assert_eq!(value(&f, FIXED), [1], "the visor lit at death");
            assert_eq!(set(&f, 0, 0, pw5), refused, "a dead player's map changed");
            assert_eq!(set(&f, 1, 1, pw5), refused, "a dead invulnerable player");
            assert_eq!(set(&f, 32, 500, pw5), refused, "a dead invulnerable player");
            assert_eq!(
                set(&f, 32, 1050, pw5),
                refused,
                "a dead invulnerable player"
            );
            assert_eq!(set(&f, 0, 0, 4200), Ok(47), "a visor taken before death");
            dead += 1;
        }
    }
    assert!(dead > 100, "{dead} dead captures");
}

/// The reader's colour map rule is its own (review 2, finding 8): with
/// `invblink` planted (the blink from `4*16`, p_user.c:365) the simulation
/// lights invulnerability 100 (32) where p_user.c:363-370 leaves it unlit (0),
/// and the DSIM47 reader still refuses that frame; unplanted, it reads it.
#[test]
fn the_reader_colour_map_rule_ignores_a_planted_simulation() {
    let think = || {
        let mut s = level(true, &[]).0.expect("loads");
        let p = s.original_player.as_mut().expect("player");
        p.powers.as_mut().expect("powers").powers[0] = 101;
        s.advance([TicCommand::default(); 4]).expect("a tic");
        let f = fields(&s);
        assert_eq!(int(&f, "original_player.0.powers.0"), 100);
        (value(&f, FIXED)[0], read47(&f))
    };
    assert_eq!(think(), (0, Ok(47)));
    let planted = crate::lines::with_fault(crate::lines::Fault::Invblink, think);
    assert_eq!(planted, (32, Err(DiagnosticError::Identity)));
}

/// Every wire 31 thing loads under wire 31 since step 5 (the 27 decorations
/// last); wire 30 refuses every one as before (`MapSpawnError::UnsupportedType`).
#[test]
fn a_wire_31_thing_refuses_the_load_until_its_step() {
    let refusal = |things: bool, extra: &[[i16; 5]]| match level(things, extra).0 {
        Ok(_) => None,
        Err(LevelStartError::Setup(e)) => Some(e),
        Err(e) => panic!("{e:?}"),
    };
    let at = |kind: i16, options: i16| [64, 0, 0, kind, options];
    for kind in crate::things::WIRE31_THINGS {
        assert_eq!(refusal(true, &[at(kind, 7)]), None, "{kind}");
        assert_eq!(
            refusal(false, &[at(kind, 7)]),
            Some(SimError::MapSpawn(MapSpawnError::UnsupportedType(kind))),
            "{kind}"
        );
    }
    assert_eq!(refusal(true, &[at(30, 7), at(2004, 7)]), None);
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

/// The value of the field `path` of `f`.
fn value<'a>(f: &'a Fields, path: &str) -> &'a [u8] {
    &f.iter().find(|(p, _)| p == path).expect(path).1
}
fn int(f: &Fields, path: &str) -> i32 {
    i32::from_le_bytes(value(f, path).try_into().expect(path))
}
/// The plats room's player start.
fn start() -> (i16, i16) {
    let m = map(&[]);
    let t = m.things().iter().find(|t| t.kind == 1).expect("player 1");
    (t.position.x, t.position.y)
}

/// Step 4's pickups through the DSIM47 reader (decisions L1, L4): invulnerability
/// (2022, `MF_SPECIAL|MF_COUNTITEM`, the loop of four 6-tic states, info.c:
/// 984-987) and berserk (2023, the same flags, one state with no end, info.c:
/// 988) are read under their pickup roles; another type's state or the flags
/// without `MF_COUNTITEM` are refused, and the DSIM46 reader refuses the frame.
/// Both taken in one nudge from the pistol: `P_GivePower` gives `INVULNTICS` and
/// strength 1 (p_inter.c:294-298, 319-323), berserk makes the fist pending
/// (495-502); the pickup tic's colour map is 0 (the think ran before the touch,
/// p_tick.c:150-152) and the next is `INVERSECOLORMAP`; every capture, the
/// pickup events included, is read.
#[test]
fn the_dsim47_reader_holds_invulnerability_and_berserk() {
    let at = |kind: i16, x: i16| [x, 0, 0, kind, 7];
    let (s, _) = level(true, &[at(2022, 64), at(2023, 96)]);
    let mut s = s.expect("invulnerability and berserk load");
    let state = |s: OriginalState| s.ordinal().to_le_bytes().to_vec();
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47));
    for (ty, other) in [
        (OriginalActorType::MT_INV, OriginalState::S_PSTR),
        (OriginalActorType::MT_MISC13, OriginalState::S_PINV),
    ] {
        let prefix = actor_of(&f, ty).expect("placed");
        assert!(read47(&with(&f, &format!("{prefix}.state"), state(other))).is_err());
        let flags = format!("{prefix}.flags");
        assert!(
            read47(&with(&f, &flags, 1_u32.to_le_bytes().to_vec())).is_err(),
            "{ty:?} without MF_COUNTITEM"
        );
    }
    assert!(Diagnostic::decode_episode2_v1(&as46(&f), DiagnosticLimits::default()).is_err());
    let mut seen = Vec::new();
    for _ in 0..25 {
        s.advance([TicCommand::default(); 4]).expect("a tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
        for ty in [OriginalActorType::MT_INV, OriginalActorType::MT_MISC13] {
            let path = format!("{}.state", actor_of(&f, ty).expect("placed"));
            seen.push(value(&f, &path).to_vec());
        }
    }
    for st in [
        OriginalState::S_PINV2,
        OriginalState::S_PINV3,
        OriginalState::S_PINV4,
        OriginalState::S_PSTR,
    ] {
        assert!(seen.contains(&state(st)), "{st:?}");
    }

    let (x, y) = start();
    let (s, _) = level(true, &[[x, y, 0, 2022, 7], [x, y, 0, 2023, 7]]);
    let mut s = s.expect("loads");
    let nudge = TicCommand {
        forward: 1,
        ..TicCommand::default()
    };
    let none = TicCommand::default();
    s.advance([nudge, none, none, none])
        .expect("the pickup tic");
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47), "the pickup capture");
    assert_eq!(int(&f, "original_player.0.powers.0"), 1050);
    assert_eq!(int(&f, "original_player.0.powers.1"), 1);
    assert_eq!(value(&f, "original_player.0.weapons.pending"), [0]);
    assert_eq!(value(&f, FIXED), [0]);
    assert_eq!(int(&f, "original_player.0.pickups.item_count"), 2);
    // The block list holds the later spawn first (P_SetThingPosition links at
    // the head, p_maputl.c:435-441; P_BlockThingsIterator walks from the head,
    // 529-535): berserk is touched first, GOTINVUL last.
    assert_eq!(value(&f, "original_player.0.pickups.message"), [37]);
    s.advance([none; 4]).expect("the next tic");
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47));
    assert_eq!(int(&f, "original_player.0.powers.0"), 1049);
    assert_eq!(int(&f, "original_player.0.powers.1"), 2);
    assert_eq!(value(&f, FIXED), [32]);
}

/// A wire 31 player killed by a 20-damage floor (special 16, p_spec.c:1036-1047)
/// with the plasma rifle ready: `P_DropWeapon` (p_inter.c:707, p_pspr.c:265-270)
/// lowers it to `S_PLASMADOWN` (d_items.c:98), and the `Died` event names that
/// state, as the psprite of the capture does; the DSIM47 reader reads it. With
/// the port's old value planted (`diedrifle`) the event names `S_PISTOLDOWN`.
#[test]
fn a_death_with_the_rifle_ready_names_s_plasmadown() {
    let died = || {
        let (x, y) = start();
        let lmp = reference("m4a_scripts/PLATS1.lmp");
        let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
        let mut s = Simulation::original_player_episode2_v2_level_at(
            map_special(&[[x, y, 0, 2004, 7]], Some(16)),
            1,
            Skill::Medium,
            h.parameters,
            textures(),
            GameMode::Registered,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .expect("loads");
        let nudge = TicCommand {
            forward: 1,
            ..TicCommand::default()
        };
        let none = TicCommand::default();
        s.advance([nudge, none, none, none])
            .expect("the pickup tic");
        for _ in 0..400 {
            s.advance([none; 4]).expect("a tic");
            let down = s.events().iter().find_map(|e| match e {
                Event::PlayerBody(PlayerBodyEvent::Died { weapon_down, .. }) => Some(*weapon_down),
                _ => None,
            });
            if let Some(down) = down {
                let f = fields(&s);
                assert_eq!(read47(&f), Ok(47), "the death capture");
                assert_eq!(value(&f, "original_player.0.weapons.ready"), [5]);
                let state = u16::from_le_bytes(
                    value(&f, "original_player.0.weapons.psprite.0.state")
                        .try_into()
                        .expect("u16"),
                );
                return (down, state);
            }
        }
        panic!("no death");
    };
    let plasma = OriginalState::S_PLASMADOWN;
    assert_eq!(died(), (plasma, plasma.ordinal()));
    assert_eq!(
        lines::with_fault(lines::Fault::Diedrifle, died),
        (OriginalState::S_PISTOLDOWN, plasma.ordinal())
    );
}

/// Strength counts up each live tic without a bound (p_user.c:339-340): from
/// `INT_MAX - 1` it reaches `INT_MAX`; from `INT_MAX` the `++` would overflow a
/// signed `int` (undefined in C), so the tic is refused
/// ([`Wire31Stop::StrengthOverflow`], decision L4) with the state before kept.
#[test]
fn strength_at_int_max_refuses_the_tic() {
    let none = [TicCommand::default(); 4];
    let (s, _) = level(true, &[]);
    let mut s = s.expect("loads");
    let set = |s: &mut Simulation, v: i32| {
        let p = s.original_player.as_mut().expect("player");
        p.powers.as_mut().expect("powers").powers[1] = v;
    };
    set(&mut s, i32::MAX - 1);
    s.advance(none).expect("a tic");
    assert_eq!(int(&fields(&s), "original_player.0.powers.1"), i32::MAX);
    assert_eq!(read47(&fields(&s)), Ok(47));
    let before = s.snapshot().canonical_bytes();
    assert_eq!(
        s.advance(none),
        Err(SimError::Wire31Stop(Wire31Stop::StrengthOverflow))
    );
    assert_eq!(s.snapshot().canonical_bytes(), before, "the state kept");
}

/// `P_DamageMobj`'s test `damage < 1000 && invulnerability` (p_inter.c:847-852)
/// as the port reads it: below 1000 with any invulnerability left, never at
/// 1000 (a telefrag, which wire 31 refuses for a player: decision L5), never
/// without the power, and never under wire 30, whose players hold none.
#[test]
fn invulnerability_ignores_damage_below_1000_only() {
    use crate::things::invulnerable;
    for (things, power, amount, want) in [
        (true, 1, 0, true),
        (true, 1, 999, true),
        (true, 1050, 1, true),
        (true, 1, 1000, false),
        (true, 0, 1, false),
        (false, 1, 1, false),
    ] {
        let (s, _) = level(things, &[]);
        let mut s = s.expect("loads");
        let p = s.original_player.as_mut().expect("player");
        p.powers.as_mut().expect("powers").powers[0] = power;
        assert_eq!(
            invulnerable(p, amount),
            want,
            "wire 31 {things}, power {power}, damage {amount}"
        );
    }
}

/// `G_PlayerFinishLevel` clears the powers and the colour map (g_game.c:779-792):
/// a player finishing a wire 31 level with invulnerability, strength and the
/// light visor carries none of them ([`CarriedStart`] has no such field), and
/// the next level starts with every power 0 and colour map 0, read by DSIM47.
#[test]
fn powers_and_the_colour_map_do_not_carry_into_the_next_level() {
    let (s, _) = level(true, &[]);
    let mut s = s.expect("loads");
    let p = s.original_player.as_mut().expect("player");
    p.powers.as_mut().expect("powers").powers = [700, 300, 0, 0, 0, 2000];
    s.advance([TicCommand::default(); 4]).expect("a tic");
    let f = fields(&s);
    assert_eq!(int(&f, "original_player.0.powers.1"), 301);
    assert_eq!(value(&f, FIXED), [32]);
    let carried = s
        .level_finish()
        .expect("a finish")
        .carried
        .expect("a living player");
    let (next, _) = level_from(true, &[], LevelStart::Carried(carried));
    let f = fields(&next.expect("the next level loads"));
    assert_eq!(read47(&f), Ok(47));
    for i in 0..6 {
        assert_eq!(int(&f, &format!("original_player.0.powers.{i}")), 0, "{i}");
    }
    assert_eq!(value(&f, FIXED), [0]);
}

/// Step 5's DSIM47 rules (decision L1, investigation §3.7): a decoration of the
/// 27 is read by its type's flags, height, health and spawn loop; a hanging one
/// (`MF_SPAWNCEILING|MF_NOGRAVITY`, thing 50 solid, 61 not) anywhere with its top
/// at or under its ceiling (p_mobj.c:524-525, 283-311; p_map.c:548-552), a floor
/// one (thing 23) on its floor; thing 23 also removed after its own `S_NULL`
/// (p_mobj.c:62-66: state sentinel, `tics` 0); thing 49 in every state of its
/// loop (info.c:1024-1027). Another value of any of them is refused, and the
/// DSIM46 reader refuses the 27.
#[test]
fn the_dsim47_reader_holds_the_decorations() {
    let at = |kind: i16, x: i16| [x, 0, 0, kind, 7];
    let (s, _) = level(true, &[at(50, 64), at(61, 128), at(23, 192), at(49, 256)]);
    let mut s = s.expect("the decorations load");
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47));
    assert!(Diagnostic::decode_episode2_v1(&as46(&f), DiagnosticLimits::default()).is_err());
    let i32v = |v: i32| v.to_le_bytes().to_vec();
    for (ty, height) in [
        (OriginalActorType::MT_MISC52, 84),
        (OriginalActorType::MT_MISC58, 52),
    ] {
        let prefix = actor_of(&f, ty).expect("placed");
        let (z, ceiling) = (
            int(&f, &format!("{prefix}.z")),
            int(&f, &format!("{prefix}.ceiling")),
        );
        assert_eq!(z, ceiling - (height << 16), "{ty:?} hangs from its ceiling");
        let path = format!("{prefix}.z");
        assert_eq!(
            read47(&with(&f, &path, i32v(z - 1))),
            Ok(47),
            "{ty:?} lower"
        );
        assert!(
            read47(&with(&f, &path, i32v(z + 1))).is_err(),
            "{ty:?} through its ceiling"
        );
        let flags = int(&f, &format!("{prefix}.flags"));
        let flags_path = format!("{prefix}.flags");
        assert!(
            read47(&with(&f, &flags_path, i32v(flags & !256))).is_err(),
            "{ty:?}"
        );
        let height_path = format!("{prefix}.height");
        assert!(read47(&with(&f, &height_path, i32v((height - 1) << 16))).is_err());
    }
    let soul = actor_of(&f, OriginalActorType::MT_MISC65).expect("thing 23");
    let floor = int(&f, &format!("{soul}.floor"));
    assert!(read47(&with(&f, &format!("{soul}.z"), i32v(floor + 1))).is_err());
    let mut removed = false;
    let mut seen = Vec::new();
    for _ in 0..45 {
        s.advance([TicCommand::default(); 4]).expect("a tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
        if let Some(prefix) = actor_of(&f, OriginalActorType::MT_MISC65) {
            if value(&f, &format!("{prefix}.pending_removal")) == [1] {
                removed = true;
                assert_eq!(
                    value(&f, &format!("{prefix}.state")),
                    u16::MAX.to_le_bytes()
                );
                let tics = format!("{prefix}.tics");
                assert!(
                    read47(&with(&f, &tics, i32v(1))).is_err(),
                    "removed with tics"
                );
                let pending = format!("{prefix}.pending_removal");
                let live = with(&f, &pending, vec![0]);
                assert!(read47(&live).is_err(), "a live thing in no state");
            }
        }
        let twitch = actor_of(&f, OriginalActorType::MT_MISC51).expect("thing 49");
        seen.push(value(&f, &format!("{twitch}.state")).to_vec());
    }
    assert!(removed, "thing 23 removed within 6 tics");
    assert!(actor_of(&fields(&s), OriginalActorType::MT_MISC65).is_none());
    for state in [
        OriginalState::S_BLOODYTWITCH,
        OriginalState::S_BLOODYTWITCH2,
        OriginalState::S_BLOODYTWITCH3,
        OriginalState::S_BLOODYTWITCH4,
    ] {
        assert!(
            seen.contains(&state.ordinal().to_le_bytes().to_vec()),
            "{state:?}"
        );
    }
}

/// V′ case (f) (investigation §3.7): a hanging decoration below its floor with
/// its top at or under its ceiling, as `P_ZMovement` leaves it every tic
/// (p_mobj.c:283-311) after a spawn in a low sector (p_mobj.c:524-525) or a push
/// by a lowered ceiling (p_map.c:548-552). Not with its top through the ceiling,
/// not without `MF_SPAWNCEILING|MF_NOGRAVITY`, not when shootable. Rust-only: the
/// facts are the source reading; HANGLOW, HANGFALL and HANGCRSH reach the case
/// against the genuine engine.
#[test]
fn a_hanging_body_below_its_floor_is_v_prime_case_f() {
    let (s, _) = level(true, &[[64, 0, 0, 50, 7], [128, 0, 0, 3004, 7]]);
    let s = s.expect("the bodies load");
    let admission = s.movers.as_ref().expect("the movers admission");
    let find = |ty: OriginalActorType| {
        s.actor_order()
            .map(|id| *s.actor(id).unwrap())
            .find(|a| a.life().is_some_and(|l| l.actor_type.0 == ty.ordinal()))
            .expect("placed")
    };
    let case = |a: &Actor| player_map_scale::v_prime_case(a, admission.reach, admission.delta);
    let body = find(OriginalActorType::MT_MISC52);
    let units = Fixed::from_map_units;
    let mut below = body;
    below.z = below.floor - units(36);
    below.ceiling = below.z + below.spec.height;
    assert_eq!(case(&below), Some('f'));
    let mut through = below;
    through.ceiling = through.ceiling - units(1);
    assert_eq!(case(&through), None, "its top through the ceiling");
    let mut plain = below;
    plain.life.as_mut().unwrap().flags &= !crate::things::HANGING;
    assert_eq!(case(&plain), None, "not hanging");
    let mut shot = below;
    shot.life.as_mut().unwrap().flags |= original_player::MF_SHOOTABLE;
    assert_eq!(case(&shot), None, "shootable");
    let mut zombie = find(OriginalActorType::MT_POSSESSED);
    zombie.z = zombie.floor - units(36);
    zombie.ceiling = zombie.z + zombie.spec.height;
    assert_eq!(case(&zombie), None, "a monster below its floor");
}
