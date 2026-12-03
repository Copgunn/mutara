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
const FRAGS: &str = "original_player.0.frags";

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
/// the port's old value planted (`diedrifle`) the event names `S_PISTOLDOWN`
/// and the DSIM47 reader refuses that capture (`Identity`, ruling Q3).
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
                assert_eq!(value(&f, "original_player.0.weapons.ready"), [5]);
                let state = u16::from_le_bytes(
                    value(&f, "original_player.0.weapons.psprite.0.state")
                        .try_into()
                        .expect("u16"),
                );
                return (down, state, read47(&f));
            }
        }
        panic!("no death");
    };
    let plasma = OriginalState::S_PLASMADOWN;
    assert_eq!(died(), (plasma, plasma.ordinal(), Ok(47)));
    // Ruling 3 of 2026-12-02: the DSIM47 reader now refuses the planted event too.
    assert_eq!(
        lines::with_fault(lines::Fault::Diedrifle, died),
        (
            OriginalState::S_PISTOLDOWN,
            plasma.ordinal(),
            Err(DiagnosticError::Identity)
        )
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

// ---------------------------------------------------------------------------------------------
// Mutation survivors of the DSIM47 reader's event rules (wire 31 step 8b). Every row below is
// a rule the reader's own comments state (the plasma rifle's states, flash, `A_FirePlasma`,
// cells, berserk punch and ball: info.c:210-216, p_pspr.c:477-479, 577-589, d_items.c:98) or
// the same rule one step further (the first state of no weapon, a ball of another type). They
// go through the public reader on a genuine frame whose `events.last` is replaced by one forged
// event; DSIM46 (no plasma) is the control. `validate_weapon_event` and its siblings are
// private to `diagnostic.rs` and a frame cannot reach them any other way.
// ---------------------------------------------------------------------------------------------

/// `f` with the list `prefix` ("events.last") replaced by `events`.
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
/// A quiet frame of the plats room under wire 31, after two idle tics.
fn quiet_frame() -> Fields {
    let mut s = level(true, &[]).0.expect("loads");
    let none = TicCommand::default();
    for _ in 0..2 {
        s.advance([none; 4]).expect("idle");
    }
    let f = fields(&s);
    assert_eq!(read47(&f), Ok(47));
    f
}
fn state_id(s: OriginalState) -> [u8; 2] {
    s.ordinal().to_le_bytes()
}
fn action_id(name: &str) -> [u8; 2] {
    let at = crate::lifecycle::SOURCE_ACTIONS
        .iter()
        .position(|n| *n == name)
        .expect(name);
    (at as u16).to_le_bytes()
}
/// The events of `rows`, each with whether the DSIM47 reader and the DSIM46 reader accept the
/// frame carrying it (`events.last` replaced by that one event).
fn event_rows(f: &Fields, rows: &[(&str, Vec<u8>, bool, bool)]) {
    for (what, event, ok47, ok46) in rows {
        let g = with_events(f, "events.last", std::slice::from_ref(event));
        assert_eq!(read47(&g).is_ok(), *ok47, "DSIM47: {what} {event:?}");
        let bytes46 = as46(&g);
        let r46 = Diagnostic::decode_episode2_v1(&bytes46, DiagnosticLimits::default());
        assert_eq!(r46.is_ok(), *ok46, "DSIM46: {what} {event:?}");
    }
}
/// [`event_rows`] for DSIM47 alone (a frame that holds a plasma ball has no DSIM46 form).
fn event_rows47(f: &Fields, rows: &[(&str, Vec<u8>, bool)]) {
    for (what, event, ok) in rows {
        let g = with_events(f, "events.last", std::slice::from_ref(event));
        assert_eq!(read47(&g).is_ok(), *ok, "DSIM47: {what} {event:?}");
    }
}
/// A handle's 12 bytes: slot, then generation.
fn handle(slot: u32, generation: u64) -> Vec<u8> {
    let mut h = slot.to_le_bytes().to_vec();
    h.extend(generation.to_le_bytes());
    h
}

/// Weapon events (tag 14) of the plasma rifle: state, flash, action, cells, ready ammunition
/// and the berserk punch's damage. Pins `validate_weapon_event`'s state, flash and action
/// lists, the ammunition and damage windows and its guards (diagnostic.rs:3526-3650), and
/// `player_weapons::weapon_state` and `plasma_flash_light` through them.
#[test]
fn the_dsim47_reader_holds_the_weapon_events_of_the_plasma_rifle() {
    let f = quiet_frame();
    let st = |kind: u8, s: OriginalState| {
        let [a, b] = state_id(s);
        vec![14, 0, 0, kind, a, b]
    };
    let ac = |kind: u8, name: &str| {
        let [a, b] = action_id(name);
        vec![14, 1, 0, kind, a, b]
    };
    let ammo = |kind: u8, before: i32, after: i32| {
        let mut e = vec![14, 2, 0, kind];
        e.extend(before.to_le_bytes());
        e.extend(after.to_le_bytes());
        e
    };
    let ready = |kind: u8, n: i32| {
        let mut e = vec![14, 4, 0, kind];
        e.extend(n.to_le_bytes());
        e
    };
    let mo = value(&f, "original_player.0.mo")[1..13].to_vec();
    let punch = |slope: i32, damage: i32| {
        let mut e = vec![14, 5];
        e.extend(&mo);
        e.extend(0_i32.to_le_bytes());
        e.extend(slope.to_le_bytes());
        e.extend(damage.to_le_bytes());
        e
    };
    use OriginalState as S;
    event_rows(
        &f,
        &[
            ("pistol state", st(0, S::S_PISTOL), true, true),
            ("fist state", st(0, S::S_PUNCH), true, true),
            ("chainsaw state", st(0, S::S_SAW), true, true),
            ("rifle state", st(0, S::S_PLASMA), true, false),
            ("rifle last state", st(0, S::S_PLASMA2), true, false),
            ("rocket actor state", st(0, S::S_ROCKET), false, false),
            (
                "rifle flash as a weapon state",
                st(0, S::S_PLASMAFLASH1),
                false,
                false,
            ),
            ("no such state", vec![14, 0, 0, 0, 255, 255], false, false),
            ("pistol flash", st(1, S::S_PISTOLFLASH), true, true),
            ("missile flash", st(1, S::S_MISSILEFLASH4), true, true),
            ("rifle flash 1", st(1, S::S_PLASMAFLASH1), true, false),
            ("rifle flash 2", st(1, S::S_PLASMAFLASH2), true, false),
            ("flash done", st(1, S::S_LIGHTDONE), true, true),
            ("pistol as a flash", st(1, S::S_PISTOL), false, false),
            ("rifle as a flash", st(1, S::S_PLASMA), false, false),
            ("punch action", ac(0, "A_Punch"), true, true),
            ("saw action", ac(0, "A_Saw"), true, true),
            ("rifle action", ac(0, "A_FirePlasma"), true, false),
            ("raise action", ac(0, "A_Raise"), true, true),
            ("light as a weapon action", ac(0, "A_Light1"), false, false),
            ("chase as a weapon action", ac(0, "A_Chase"), false, false),
            ("light flash action", ac(1, "A_Light1"), true, true),
            ("light 2 flash action", ac(1, "A_Light2"), true, true),
            (
                "ready as a flash action",
                ac(1, "A_WeaponReady"),
                false,
                false,
            ),
            (
                "rifle as a flash action",
                ac(1, "A_FirePlasma"),
                false,
                false,
            ),
            ("bullets 400 to 399", ammo(0, 400, 399), true, true),
            ("bullets 401", ammo(0, 401, 400), false, false),
            ("bullets 0", ammo(0, 0, -1), false, false),
            ("bullets after not before - 1", ammo(0, 10, 8), false, false),
            ("shells 100", ammo(1, 100, 99), true, true),
            ("shells 101", ammo(1, 101, 100), false, false),
            ("cells 600 to 599", ammo(2, 600, 599), true, false),
            ("cells 601", ammo(2, 601, 600), false, false),
            ("cells 1", ammo(2, 1, 0), true, false),
            ("cells 0", ammo(2, 0, -1), false, false),
            ("rockets 100", ammo(3, 100, 99), true, true),
            ("no fifth ammunition", ammo(4, 5, 4), false, false),
            (
                "ammunition event of another channel",
                {
                    let mut e = ammo(0, 5, 4);
                    e[2] = 1;
                    e
                },
                false,
                false,
            ),
            (
                "ammunition event one byte short",
                ammo(0, 5, 4)[..11].to_vec(),
                false,
                false,
            ),
            ("ready fist", ready(1, 0), true, true),
            ("ready shotgun maximum", ready(3, i32::MAX), true, true),
            ("ready negative", ready(1, -1), false, false),
            ("ready chainsaw", ready(7, 5), true, true),
            ("ready rifle", ready(5, 50), true, false),
            ("ready weapon 6", ready(6, 5), false, false),
            ("ready weapon 8", ready(8, 5), false, false),
            ("punch 5", punch(0, 5), true, true),
            ("punch 20", punch(0, 20), true, true),
            ("berserk punch 40", punch(0, 40), true, false),
            ("berserk punch 200", punch(0, 200), true, false),
            (
                "punch 22 (even, not a multiple of 20)",
                punch(0, 22),
                false,
                false,
            ),
            ("punch 30", punch(0, 30), false, false),
            ("punch 220", punch(0, 220), false, false),
            ("punch 0", punch(0, 0), false, false),
            ("punch 3", punch(0, 3), false, false),
            ("punch slope too steep", punch(40961, 5), false, false),
            ("punch slope at the bound", punch(-40960, 5), true, true),
        ],
    );
}

/// Player (tag 22), projectile (tag 15) and pickup (tag 23) events of the wire 31 things:
/// the lowered rifle, `A_FirePlasma`'s ball (p_pspr.c:588), the sprites of the eight pickups,
/// the ready and pending weapon 5, the skull keys as cards 3 to 5 (p_inter.c:444-466), the
/// messages 31 to 38 and `P_GivePower`'s invulnerability and strength (p_inter.c:294-298,
/// 319-323). Pins `validate_player_event`, `validate_projectile_event` and
/// `validate_pickup_event` (diagnostic.rs:3685, 3721-3800, 3891-4086).
#[test]
fn the_dsim47_reader_holds_the_player_projectile_and_pickup_events_of_wire_31() {
    use crate::identity::OriginalSprite as P;
    use OriginalState as S;
    let f = quiet_frame();
    let h = handle(0, 1);
    let fill = |mut e: Vec<u8>, n: usize| {
        e.resize(n, 0);
        e
    };
    let lower = |count: i32, s: S| {
        let mut e = vec![22, 2];
        e.extend(count.to_le_bytes());
        e.extend(state_id(s));
        e
    };
    let ball = |ty: OriginalActorType| {
        let mut e = vec![15, 5];
        e.extend(&h);
        e.extend([1]);
        e.extend(ty.ordinal().to_le_bytes());
        e
    };
    let sprite = |p: P| {
        let mut e = vec![23, 0];
        e.extend(&h);
        e.extend(&h);
        e.extend(p.ordinal().to_le_bytes());
        fill(e, 40)
    };
    let ammo = |kind: u8, ready: u8, pending: u8| {
        let mut e = vec![23, 1, kind, 0];
        e.extend(5_i32.to_le_bytes());
        e.extend(6_i32.to_le_bytes());
        e.extend([ready, pending]);
        e
    };
    let weapon = |w: u8, owned: u16, ready: u8, pending: u8| {
        let mut e = vec![23, 3, w, 0];
        e.extend(owned.to_le_bytes());
        e.extend(owned.to_le_bytes());
        e.extend([ready, pending]);
        e
    };
    let message = |m: u8| vec![23, 4, m];
    let card = |c: u8, flag: u8| vec![23, 11, c, flag];
    let power = |kind: u8, flag: u8, before: i32, after: i32| {
        let mut e = vec![23, 12, kind, flag];
        e.extend(before.to_le_bytes());
        e.extend(after.to_le_bytes());
        e
    };
    use OriginalActorType as T;
    event_rows(
        &f,
        &[
            // Ruling 3 of 2026-12-02: under DSIM47 a death needs a dead player (this one lives),
            // so that rule refuses the next four for DSIM47; on a death frame their own rules
            // decide (a_death_event_names_the_down_state_of_the_ready_weapon_and_no_other).
            ("pistol lowered", lower(0, S::S_PISTOLDOWN), false, true),
            ("rifle lowered", lower(0, S::S_PLASMADOWN), false, false),
            (
                "rifle ready is not lowered",
                lower(0, S::S_PLASMA),
                false,
                false,
            ),
            (
                "lowered with a negative count",
                lower(-1, S::S_PISTOLDOWN),
                false,
                false,
            ),
            ("rocket ball", ball(T::MT_ROCKET), true, true),
            ("plasma ball", ball(T::MT_PLASMA), true, false),
            (
                "imp ball is not a player's",
                ball(T::MT_TROOPSHOT),
                false,
                false,
            ),
            ("stimpack sprite", sprite(P::SPR_STIM), true, true),
            ("cell sprite", sprite(P::SPR_CELL), true, false),
            ("cell pack sprite", sprite(P::SPR_CELP), true, false),
            ("rifle sprite", sprite(P::SPR_PLAS), true, false),
            ("blue skull sprite", sprite(P::SPR_BSKU), true, false),
            ("yellow skull sprite", sprite(P::SPR_YSKU), true, false),
            ("red skull sprite", sprite(P::SPR_RSKU), true, false),
            ("invulnerability sprite", sprite(P::SPR_PINV), true, false),
            ("berserk sprite", sprite(P::SPR_PSTR), true, false),
            ("a monster's sprite", sprite(P::SPR_TROO), false, false),
            ("ammunition, ready 5", ammo(2, 5, 5), true, false),
            ("ammunition, ready 4 and 7", ammo(2, 4, 7), true, true),
            ("ammunition, pending 10", ammo(2, 3, 10), true, true),
            ("ammunition, ready 10", ammo(2, 10, 3), false, false),
            ("ammunition, ready 9", ammo(2, 9, 3), false, false),
            ("ammunition, pending 9", ammo(2, 3, 9), false, false),
            ("ammunition, ready 6", ammo(2, 6, 3), false, false),
            ("weapon given: rifle", weapon(5, 0x23, 5, 5), true, false),
            ("weapon given: launcher", weapon(4, 0x13, 4, 4), true, true),
            ("weapon given: shotgun", weapon(2, 3, 1, 1), true, true),
            ("weapon given: 6", weapon(6, 3, 1, 1), false, false),
            ("weapon given: 0", weapon(0, 3, 1, 1), false, false),
            ("weapon given: 8", weapon(8, 3, 1, 1), false, false),
            (
                "weapon given, one byte short",
                weapon(2, 3, 1, 1)[..9].to_vec(),
                false,
                false,
            ),
            (
                "weapon given with owned bit 6",
                weapon(2, 0x43, 1, 1),
                false,
                false,
            ),
            ("message 30", message(30), false, false),
            ("message 31", message(31), true, false),
            ("message 38", message(38), true, false),
            ("message 39", message(39), false, false),
            ("message 29", message(29), true, true),
            ("message 7", message(7), false, false),
            ("message 0", message(0), false, false),
            ("card 2", card(2, 1), true, true),
            ("skull card 3", card(3, 1), true, false),
            ("skull card 5", card(5, 0), true, false),
            ("card 6", card(6, 1), false, false),
            ("card 5, flag 2", card(5, 2), false, false),
            (
                "card one byte short",
                card(2, 1)[..3].to_vec(),
                false,
                false,
            ),
            (
                "invulnerability 0 to 1050",
                power(0, 1, 0, 1050),
                true,
                false,
            ),
            (
                "invulnerability from 1050",
                power(0, 1, 1050, 1050),
                true,
                false,
            ),
            (
                "invulnerability from a negative count",
                power(0, 1, -1, 1050),
                false,
                false,
            ),
            (
                "invulnerability to 1049",
                power(0, 1, 100, 1049),
                false,
                false,
            ),
            (
                "invulnerability from 2000 to 1050",
                power(0, 1, 2000, 1050),
                false,
                false,
            ),
            (
                "invulnerability, flag 0",
                power(0, 0, 100, 1050),
                false,
                false,
            ),
            ("strength to 1", power(1, 1, 0, 1), true, false),
            ("strength to 2", power(1, 1, 0, 2), false, false),
            (
                "strength from a negative count",
                power(1, 1, -1, 1),
                false,
                false,
            ),
        ],
    );
    // The third read's finding 5: a death event of 7 or 9 bytes is `Structure` on this live
    // frame, as before ruling Q3, not the dead-player rule's `Identity`.
    for n in [7, 9] {
        let mut e = lower(1, S::S_PISTOLDOWN);
        e.resize(n, 0);
        let g = with_events(&f, "events.last", &[e]);
        assert_eq!(read47(&g), Err(DiagnosticError::Structure), "length {n}");
    }
}

/// A frame after the carried weapon `ready` (owned with `owned`, ammunition `ammo`) has fired
/// until an actor of type `ty` is live, and that actor's slot prefix.
fn frame_with_shot(
    owned: u16,
    ready: Weapon,
    ammo: [i32; 4],
    ty: OriginalActorType,
) -> (Fields, String) {
    let start = LevelStart::Carried(CarriedStart {
        weapons_owned: owned,
        ready_weapon: ready,
        ammo,
        ..crate::carried_start::reborn_player(0)
    });
    let mut s = level_from(true, &[], start).0.expect("loads");
    let fire = TicCommand {
        buttons: BT_ATTACK,
        ..TicCommand::default()
    };
    let none = TicCommand::default();
    // The launcher fires on a press, not on a held button (`A_WeaponReady`, p_pspr.c:
    // 312-327), so the button is released every other tic.
    for tic in 0..80 {
        let command = if tic % 2 == 0 { fire } else { none };
        s.advance([command, none, none, none]).expect("fires");
        let f = fields(&s);
        if let Some(prefix) = actor_of(&f, ty) {
            return (f, prefix);
        }
    }
    panic!("no {ty:?} within 80 tics");
}

/// Sky events (tag 25, DSIM34; the plasma ball removed against the sky, p_mobj.c:174-182):
/// the removal names an occupied missile of the generation it carries, of a type the rifle,
/// the launcher or an imp may fire, on a line the map has; a sky shot's line is bounded too.
/// Pins `Diagnostic::validate_sky_event` (diagnostic.rs:2853-2884), which is private; no
/// accepting row for the imp's fireball or the baron's: no wire 31 frame holds one.
#[test]
fn the_dsim47_reader_holds_the_sky_events_of_missiles() {
    let sky = |slot: u32, generation: u64, line: u16| {
        let mut e = vec![25, 1];
        e.extend(handle(slot, generation));
        e.extend(line.to_le_bytes());
        e
    };
    let shot = |reason: u8, line: u16| {
        let mut e = vec![25, 2, reason];
        e.extend(line.to_le_bytes());
        e.extend(0_i32.to_le_bytes());
        e
    };
    let slot_of = |prefix: &str| prefix.trim_start_matches("actor.").parse::<u32>().unwrap();
    let generation = |f: &Fields, prefix: &str| {
        u64::from_le_bytes(
            value(f, &format!("{prefix}.generation"))
                .try_into()
                .unwrap(),
        )
    };
    for (what, (f, prefix)) in [
        (
            "plasma ball",
            frame_with_shot(
                3 | 32,
                Weapon::Plasma,
                [50, 0, 40, 0],
                OriginalActorType::MT_PLASMA,
            ),
        ),
        (
            "rocket",
            frame_with_shot(
                3 | 16,
                Weapon::Rocket,
                [50, 0, 0, 10],
                OriginalActorType::MT_ROCKET,
            ),
        ),
    ] {
        assert_eq!(read47(&f), Ok(47), "{what}");
        let lines = (value(&f, "map.linedefs").len() / 14) as u16;
        let (slot, gen_) = (slot_of(&prefix), generation(&f, &prefix));
        let mo = value(&f, "original_player.0.mo");
        let (mo_slot, mo_gen) = (
            u32::from_le_bytes(mo[1..5].try_into().unwrap()),
            u64::from_le_bytes(mo[5..13].try_into().unwrap()),
        );
        event_rows47(
            &f,
            &[
                (what, sky(slot, gen_, 0), true),
                ("the last line", sky(slot, gen_, lines - 1), true),
                ("a line past the last", sky(slot, gen_, lines), false),
                ("another generation", sky(slot, gen_ + 1, 0), false),
                ("the player's own body", sky(mo_slot, mo_gen, 0), false),
                ("a sky shot", shot(0, 0), true),
                ("a sky shot, reason 1, last line", shot(1, lines - 1), true),
                ("a sky shot on a line past the last", shot(0, lines), false),
                ("a sky shot, reason 2", shot(2, 0), false),
            ],
        );
    }
}

/// A decoration at rest has no momentum, no chase counters and no player slot: each of those
/// fields set alone makes the DSIM47 reader refuse the frame (investigation L9: `momz` 0,
/// `movecount` 0, the spawn fields of the E1M1 decoration role). Pins
/// `Diagnostic::validate_decorations`' joined conditions (diagnostic.rs:2292-2306), each of
/// which a `||` to `&&` turns into "both at once".
#[test]
fn a_decoration_with_motion_or_a_chase_counter_is_refused() {
    let (s, _) = level(
        true,
        &[[64, 0, 0, 50, 7], [128, 0, 0, 61, 7], [192, 0, 0, 49, 7]],
    );
    let f = fields(&s.expect("the decorations load"));
    assert_eq!(read47(&f), Ok(47));
    let i32v = |v: i32| v.to_le_bytes().to_vec();
    for ty in [
        OriginalActorType::MT_MISC52,
        OriginalActorType::MT_MISC58,
        OriginalActorType::MT_MISC51,
    ] {
        let prefix = actor_of(&f, ty).expect("placed");
        for (field, bad) in [
            ("momx", i32v(1)),
            ("momy", i32v(1)),
            ("momz", i32v(1)),
            ("movecount", i32v(1)),
            ("threshold", i32v(1)),
            ("player", vec![0]),
            ("movedir", vec![1]),
            ("death_requested", vec![1]),
        ] {
            let g = with(&f, &format!("{prefix}.{field}"), bad);
            assert!(read47(&g).is_err(), "{ty:?} with {field} set");
        }
    }
}

/// The decoration shape of `things::decoration_definition` (info.c, investigation §3.7:
/// health 1000, radius 16 or 20, no action, on the floor or hanging, a static, looping or
/// ending spawn state): the 27 wire 31 decorations have it, and no type that info.h lists
/// before the decorations (the player, the monsters, the missiles and effects, the barrel
/// and every pickup up to the super shotgun) has it. The function is private to `things`
/// and runs once per type at load (`e1m1_rules::validate_listed_definition`), where only
/// decorations reach it; a direct call is the only way to hand it any other type.
#[test]
fn the_decoration_shape_holds_for_the_27_and_for_no_type_before_them() {
    for n in &crate::things::WIRE31_THINGS[8..] {
        let t = OriginalActorType::all()
            .find(|t| t.descriptor().doomed_number == i32::from(*n))
            .expect("a type");
        assert!(crate::things::decoration_definition(t), "thing {n}");
    }
    let last = OriginalActorType::MT_SUPERSHOTGUN.ordinal();
    for t in OriginalActorType::all().take_while(|t| t.ordinal() <= last) {
        assert!(!crate::things::decoration_definition(t), "{t:?}");
    }
}

/// `P_CheckAmmo`'s choice of the next weapon (p_pspr.c:161-229, in order: the plasma rifle
/// when owned with any cell and the game is not shareware (187-190), the super shotgun and
/// the BFG never owned, the chaingun, the shotgun, the pistol, the chainsaw, the launcher, the
/// fist): a ready weapon out of ammunition and the fire button held switch to the rifle first
/// whenever it is owned with a cell, and past it exactly as before. Pins
/// `weapons::Machine::check_ammo`'s rifle test (weapons.rs:459), through the public
/// simulation: the ready weapon after 100 tics of held fire.
#[test]
fn p_check_ammo_prefers_the_plasma_rifle_when_owned_with_a_cell() {
    let ready_after = |owned: u16, ready: Weapon, ammo: [i32; 4]| {
        let start = LevelStart::Carried(CarriedStart {
            weapons_owned: owned,
            ready_weapon: ready,
            ammo,
            ..crate::carried_start::reborn_player(0)
        });
        let mut s = level_from(true, &[], start).0.expect("loads");
        let fire = TicCommand {
            buttons: BT_ATTACK,
            ..TicCommand::default()
        };
        for _ in 0..100 {
            s.advance([
                fire,
                TicCommand::default(),
                TicCommand::default(),
                TicCommand::default(),
            ])
            .expect("a tic");
        }
        value(&fields(&s), "original_player.0.weapons.ready")[0]
    };
    // owned bits: fist 1, pistol 2, shotgun 4, chaingun 8, plasma 32; ammo clip, shell, cell, misl.
    for (what, owned, ready, ammo, expect) in [
        (
            "rifle over nothing",
            1 | 2 | 32,
            Weapon::Pistol,
            [0, 0, 40, 0],
            5,
        ),
        (
            "rifle over the shotgun",
            1 | 2 | 4 | 32,
            Weapon::Pistol,
            [0, 8, 40, 0],
            5,
        ),
        (
            "rifle over the chaingun",
            1 | 2 | 4 | 8 | 32,
            Weapon::Shotgun,
            [20, 0, 40, 0],
            5,
        ),
        (
            "owned rifle, no cell: the shotgun",
            1 | 2 | 4 | 32,
            Weapon::Pistol,
            [0, 8, 0, 0],
            2,
        ),
        (
            "owned rifle, no cell: the chaingun",
            1 | 2 | 4 | 8 | 32,
            Weapon::Shotgun,
            [20, 0, 0, 0],
            3,
        ),
        (
            "cells but no rifle: the shotgun",
            1 | 2 | 4,
            Weapon::Pistol,
            [0, 8, 40, 0],
            2,
        ),
        (
            "cells but no rifle: the fist",
            1 | 2,
            Weapon::Pistol,
            [0, 0, 40, 0],
            0,
        ),
        (
            "owned rifle, no cell, nothing else: the fist",
            1 | 2 | 32,
            Weapon::Pistol,
            [0, 0, 0, 0],
            0,
        ),
    ] {
        assert_eq!(ready_after(owned, ready, ammo), expect, "{what}");
    }
}

/// `P_GiveAmmo`'s weapon switch after a cell pickup (p_inter.c:150-157): only when the
/// player held no cell, with the fist or the pistol ready, and only if the rifle is owned,
/// does the rifle become the pending weapon; the shotgun ready, a held cell or no rifle leave
/// it unchanged (`wp_nochange`, 10). The cell (2047) and the cell pack (17) are taken in one
/// nudge from the start. Pins `world_pickups`' ammunition switch (world_pickups.rs:866-867).
#[test]
fn a_cell_pickup_switches_to_the_rifle_from_the_fist_or_pistol_only() {
    let (x, y) = start();
    let pending_after = |thing: i16, owned: u16, ready: Weapon, cells: i32| {
        let start = LevelStart::Carried(CarriedStart {
            weapons_owned: owned,
            ready_weapon: ready,
            ammo: [0, 0, cells, 0],
            ..crate::carried_start::reborn_player(0)
        });
        let mut s = level_from(true, &[[x, y, 0, thing, 7]], start)
            .0
            .expect("loads");
        let nudge = TicCommand {
            forward: 1,
            ..TicCommand::default()
        };
        let none = TicCommand::default();
        s.advance([nudge, none, none, none])
            .expect("the pickup tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47));
        let held = u16::from_le_bytes(
            value(&f, "original_player.0.weapons.cells")
                .try_into()
                .unwrap(),
        );
        assert!(i32::from(held) > cells, "taken");
        value(&f, "original_player.0.weapons.pending")[0]
    };
    // owned bits: fist 1, pistol 2, shotgun 4, plasma 32.
    for thing in [2047, 17] {
        for (what, owned, ready, cells, expect) in [
            ("fist, rifle owned", 1 | 2 | 32, Weapon::Fist, 0, 5),
            ("pistol, rifle owned", 1 | 2 | 32, Weapon::Pistol, 0, 5),
            ("pistol, no rifle", 1 | 2, Weapon::Pistol, 0, 10),
            ("fist, no rifle", 1 | 2, Weapon::Fist, 0, 10),
            ("shotgun ready", 1 | 2 | 4 | 32, Weapon::Shotgun, 0, 10),
            (
                "a cell already held (fist)",
                1 | 2 | 32,
                Weapon::Fist,
                10,
                10,
            ),
            (
                "a cell already held (pistol)",
                1 | 2 | 32,
                Weapon::Pistol,
                10,
                10,
            ),
        ] {
            assert_eq!(
                pending_after(thing, owned, ready, cells),
                expect,
                "{thing}: {what}"
            );
        }
    }
}

/// A skull key picked up sets its own card (`it_blueskull`, `it_yellowskull`, `it_redskull`:
/// 3, 4, 5, doomdef.h:162-171; p_inter.c:444-466, `P_GiveCard`) and its own message
/// (`GOTBLUESKUL`, `GOTYELWSKUL`, `GOTREDSKULL`: codes 34 to 36 in the order of L11), and no
/// other card. Pins `PickupKind::card`'s three skull arms (world_pickups.rs:258-260).
#[test]
fn each_skull_key_sets_its_own_card() {
    let (x, y) = start();
    for (thing, card, message) in [(40, 3, 34), (39, 4, 35), (38, 5, 36)] {
        let mut s = level(true, &[[x, y, 0, thing, 7]]).0.expect("loads");
        let nudge = TicCommand {
            forward: 1,
            ..TicCommand::default()
        };
        let none = TicCommand::default();
        s.advance([nudge, none, none, none])
            .expect("the pickup tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47));
        for i in 0..6 {
            let held = value(&f, &format!("original_player.0.cards.{i}"))[0];
            assert_eq!(held, u8::from(i == card), "thing {thing}, card {i}");
        }
        assert_eq!(value(&f, "original_player.0.pickups.message"), [message]);
    }
}

/// `P_GiveAmmo` doubles the amount for `sk_baby` and `sk_nightmare` only (p_inter.c:95-101):
/// a cell (`P_GiveAmmo (am_cell, 1)`, p_inter.c:565-568, `clipammo[am_cell]` 20, line 59) gives
/// 20 cells, and 40 on those two skills. Pins `world_pickups`' doubling test
/// (world_pickups.rs:998-999).
#[test]
fn a_cell_is_doubled_on_baby_and_nightmare_only() {
    let (x, y) = start();
    for (skill, expect) in [
        (Skill::Baby, 40),
        (Skill::Easy, 20),
        (Skill::Medium, 20),
        (Skill::Hard, 20),
        (Skill::Nightmare, 40),
    ] {
        let lmp = reference("m4a_scripts/PLATS1.lmp");
        let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
        let mut s = Simulation::original_player_episode2_v2_level_at(
            map(&[[x, y, 0, 2047, 7]]),
            1,
            skill,
            h.parameters,
            textures(),
            GameMode::Registered,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .unwrap_or_else(|e| panic!("{skill:?}: {e:?}"));
        let nudge = TicCommand {
            forward: 1,
            ..TicCommand::default()
        };
        let none = TicCommand::default();
        s.advance([nudge, none, none, none])
            .expect("the pickup tic");
        let f = fields(&s);
        let cells = u16::from_le_bytes(
            value(&f, "original_player.0.weapons.cells")
                .try_into()
                .unwrap(),
        );
        assert_eq!(cells, expect, "{skill:?}");
    }
}

/// Berserk's `P_GiveBody (player, 100)` (p_inter.c:319-323, 229-242): below 100 health it
/// heals to 100, at or above 100 it changes nothing (a player at 150 stays at 150). Pins the
/// `healed` test of `world_pickups`' berserk arm (world_pickups.rs:1246).
#[test]
fn berserk_heals_below_100_health_only() {
    let (x, y) = start();
    for (before, after) in [(60, 100), (99, 100), (100, 100), (150, 150)] {
        let start = LevelStart::Carried(CarriedStart {
            health: before,
            ..crate::carried_start::reborn_player(0)
        });
        let mut s = level_from(true, &[[x, y, 0, 2023, 7]], start)
            .0
            .expect("loads");
        let nudge = TicCommand {
            forward: 1,
            ..TicCommand::default()
        };
        let none = TicCommand::default();
        s.advance([nudge, none, none, none])
            .expect("the pickup tic");
        let f = fields(&s);
        assert_eq!(read47(&f), Ok(47));
        assert_eq!(int(&f, "original_player.0.health"), after, "from {before}");
    }
}

/// The DSIM47 reader's bounds count wire 31's things as `P_SpawnMapThing` places them
/// (p_mobj.c:743-751, 791-792; L1): a single-player record (no bit 16) whose options hold the
/// skill's bit (1 for baby and easy, 2 medium, 4 hard and nightmare) counts one pickup (a skull
/// key also one keycard, invulnerability and berserk also one `MF_COUNTITEM`) or one static
/// decoration; any other record counts nothing. Pins `Episode1Bounds::with_wire31`
/// (episode1.rs:152-162), reached by the reader only through `from_thing_records_wire31`.
#[test]
fn the_dsim47_bounds_count_wire_31_things_by_skill_and_single_player() {
    use crate::episode1::Episode1Bounds as B;
    let records = |things: &[(i16, u16)]| {
        let mut bytes = Vec::new();
        for (kind, options) in things {
            for v in [0_i16, 0, 0, *kind, *options as i16] {
                bytes.extend(v.to_le_bytes());
            }
        }
        bytes
    };
    let count = |things: &[(i16, u16)], skill| {
        B::from_thing_records_wire31(&records(things), skill).expect("whole records")
    };
    let none = B::default();
    let pick = B { pickups: 1, ..none };
    for kind in crate::things::WIRE31_PICKUPS {
        let skull = crate::things::WIRE31_SKULLS.contains(&kind);
        let item = [2022, 2023].contains(&kind);
        let want = B {
            keycards: usize::from(skull),
            countitems: usize::from(item),
            ..pick
        };
        assert_eq!(count(&[(kind, 7)], Skill::Medium), want, "{kind}");
    }
    for kind in &crate::things::WIRE31_THINGS[8..] {
        let want = B { statics: 1, ..none };
        assert_eq!(count(&[(*kind, 7)], Skill::Medium), want, "{kind}");
    }
    // The filter: bit 16 (not single player), the skill's bit, the type.
    for (what, things, skill, want) in [
        (
            "multiplayer only",
            vec![(2004, 16 | 7)],
            Skill::Medium,
            none,
        ),
        (
            "multiplayer only, decoration",
            vec![(50, 16 | 7)],
            Skill::Medium,
            none,
        ),
        ("medium needs bit 2", vec![(2004, 1)], Skill::Medium, none),
        ("medium takes bit 2", vec![(2004, 2)], Skill::Medium, pick),
        ("hard needs bit 4", vec![(2004, 2)], Skill::Hard, none),
        ("hard takes bit 4", vec![(2004, 4)], Skill::Hard, pick),
        ("baby takes bit 1", vec![(2004, 1)], Skill::Baby, pick),
        (
            "nightmare takes bit 4",
            vec![(2004, 4)],
            Skill::Nightmare,
            pick,
        ),
        (
            "a decoration needs the bit too",
            vec![(50, 1)],
            Skill::Hard,
            none,
        ),
        ("another type", vec![(9999, 7)], Skill::Medium, none),
        (
            "three things add up",
            vec![(40, 7), (38, 7), (50, 7)],
            Skill::Medium,
            B {
                pickups: 2,
                keycards: 2,
                statics: 1,
                ..none
            },
        ),
    ] {
        assert_eq!(count(&things, skill), want, "{what}");
    }
}

/// [`map`] with the ceiling of `sector` set to `ceiling`.
fn map_ceiling(extra: &[[i16; 5]], sector: usize, ceiling: i16) -> doom_map::Map {
    let bytes = reference("m4a_wads/plats.wad");
    let u32at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (count, directory) = (u32at(4), u32at(8));
    let mut out = bytes[..12].to_vec();
    let mut entries = Vec::new();
    for i in 0..count {
        let at = directory + 16 * i;
        let offset = out.len();
        out.extend_from_slice(&bytes[u32at(at)..u32at(at) + u32at(at + 4)]);
        match &bytes[at + 8..at + 16] {
            b"THINGS\0\0" => out.extend(extra.iter().flatten().flat_map(|v| v.to_le_bytes())),
            b"SECTORS\0" => {
                let at = offset + 26 * sector + 2;
                out[at..at + 2].copy_from_slice(&ceiling.to_le_bytes());
            }
            _ => {}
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

/// The fit rule at load (L7; p_mobj.c:515-527, 779-782): a decoration, hanging or not, and a
/// monster are spawned however low their sector is (no fit test in `P_SpawnMapThing`), so long
/// as the sector's floor is not above its ceiling; a barrel is not exempt and a decoration in
/// an inverted sector is still refused (L7, a rule stricter than the C). Pins the exemption's
/// conditions in `Simulation::spawn_map_things` (spawning.rs:673-675).
#[test]
fn the_load_fit_exemption_is_for_decorations_and_monsters_in_sectors_with_a_floor_below_the_ceiling()
 {
    // Sector 4 is an alcove at x 96 to 192, y 256 to 352, floor 0.
    let load = |thing: i16, ceiling: i16| {
        let lmp = reference("m4a_scripts/PLATS1.lmp");
        let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
        Simulation::original_player_episode2_v2_level_at(
            map_ceiling(&[[144, 304, 0, thing, 7]], 4, ceiling),
            1,
            Skill::Medium,
            h.parameters,
            textures(),
            GameMode::Registered,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .is_ok()
    };
    for (what, thing, ceiling, loads) in [
        ("hanging body (84 high) in 40", 50, 40, true),
        ("floor decoration (16 high) in 8", 23, 8, true),
        ("a zombieman (56 high) in 40", 3004, 40, true),
        ("a barrel (42 high) in 40", 2035, 40, false),
        ("a barrel (42 high) in 128", 2035, 128, true),
        ("hanging body in an inverted sector", 50, -8, false),
        ("a zombieman in an inverted sector", 3004, -8, false),
    ] {
        assert_eq!(load(thing, ceiling), loads, "{what}");
    }
}

/// Each capability predicate of `OriginalExecutionProfile` starts at the wire its comment names
/// and every later profile keeps it (a strict superset, original_registry.rs:12-): teleport,
/// baron, boss death, hard skill and the bite on a lunging body from wire 24
/// (`PlayerMonstersEpisode1V2`), the wrapping intercept from wire 27 (`V5`), easy skills and the
/// monster escape witness from wire 28 (`V6`), the map scale from `PlayerMonstersMapScaleV1`,
/// the player's body, weapons and commands from the profiles that introduce them. Pins the
/// whole-function mutants of those predicates (original_registry.rs:345-937); the registry's
/// own accessors are `pub(crate)` and nothing public asks a profile what it admits.
#[test]
fn the_capability_predicates_start_where_their_profile_does_and_keep_going() {
    use crate::original_registry::OriginalExecutionProfile as P;
    let order = [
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
    ];
    let first = |p: P| order.iter().position(|q| *q == p).unwrap();
    type Predicate = fn(P) -> bool;
    let rows: [(&str, Predicate, P); 12] = [
        ("has_teleport", P::has_teleport, P::PlayerMonstersEpisode1V2),
        ("has_baron", P::has_baron, P::PlayerMonstersEpisode1V2),
        (
            "has_boss_death",
            P::has_boss_death,
            P::PlayerMonstersEpisode1V2,
        ),
        (
            "has_hard_skill",
            P::has_hard_skill,
            P::PlayerMonstersEpisode1V2,
        ),
        (
            "has_bite_on_lunging_body",
            P::has_bite_on_lunging_body,
            P::PlayerMonstersEpisode1V2,
        ),
        (
            "has_wrapping_intercept",
            P::has_wrapping_intercept,
            P::PlayerMonstersEpisode1V5,
        ),
        (
            "has_easy_skills",
            P::has_easy_skills,
            P::PlayerMonstersEpisode1V6,
        ),
        (
            "has_monster_escape_witness",
            P::has_monster_escape_witness,
            P::PlayerMonstersEpisode1V6,
        ),
        (
            "has_map_scale",
            P::has_map_scale,
            P::PlayerMonstersMapScaleV1,
        ),
        (
            "has_player_body",
            P::has_player_body,
            P::PlayerBodyLifecycleV1,
        ),
        (
            "has_player_weapons",
            P::has_player_weapons,
            P::PlayerDemonPistolV1,
        ),
        (
            "has_player_commands",
            P::has_player_commands,
            P::PlayerCommandMovementV1,
        ),
    ];
    for (name, predicate, since) in rows {
        for (i, p) in order.iter().enumerate() {
            assert_eq!(predicate(*p), i >= first(since), "{name} at {p:?}");
        }
    }
}

/// The role check of an actor type per profile (`original_registry::require_role_for`): wire 31
/// admits the plasma ball (info.c:1992-2016) and the 27 decorations (investigation §3.7) that
/// wire 30 refuses, and still refuses the types of wire 32 (the Cacodemon, the Lost Soul, the
/// Cyberdemon: not in this pull request's scope). Pins the two arms added for wire 31
/// (original_registry.rs:1690-1706). The function is `pub(crate)`; the simulation reaches it at
/// spawn and at registry validation, where a refusal is not told apart from other load errors.
#[test]
fn wire_31_admits_the_plasma_ball_and_the_decorations_and_wire_30_does_not() {
    use crate::original_registry::{OriginalExecutionProfile as P, require_role_for};
    let role = |p: P, t: OriginalActorType| require_role_for(p, ActorTypeId(t.ordinal())).is_ok();
    let (v30, v31) = (P::PlayerMonstersEpisode2V1, P::PlayerMonstersEpisode2V2);
    assert!(!role(v30, OriginalActorType::MT_PLASMA));
    assert!(role(v31, OriginalActorType::MT_PLASMA));
    for n in &crate::things::WIRE31_THINGS[8..] {
        let t = OriginalActorType::all()
            .find(|t| t.descriptor().doomed_number == i32::from(*n))
            .expect("a type");
        assert!(!role(v30, t), "thing {n} under wire 30");
        assert!(role(v31, t), "thing {n} under wire 31");
    }
    for name in ["MT_HEAD", "MT_SKULL", "MT_CYBORG"] {
        let t = OriginalActorType::from_name(name).expect(name);
        assert!(!role(v30, t) && !role(v31, t), "{name}");
    }
}

/// `OriginalExecutionRegistry::admit` validates every source and context record before it
/// accepts externally built data (its comment): the wire 31 package's own registry is
/// admitted under wire 31, a registry that is not the original's is refused under it. Pins
/// `OriginalExecutionRegistry::validate` (original_registry.rs:1524) for the wire 31 profile.
#[test]
fn admit_validates_the_registry_under_wire_31() {
    use crate::original_registry::{OriginalExecutionProfile as P, OriginalExecutionRegistry as R};
    let own = R::new(P::PlayerMonstersEpisode2V2).expect("the wire 31 package");
    assert!(R::admit(own.registry().clone(), P::PlayerMonstersEpisode2V2).is_ok());
    assert!(R::admit(ActorRegistry::vanilla(), P::PlayerMonstersEpisode2V2).is_err());
}

/// A carried start is checked field by field in `CarriedField`'s order (carried_start.rs:167-194):
/// a reborn player passes; health outside 1..=200, a plasma rifle among the weapons when the
/// profile has none (`validate`, wire 26 to 30; `validate_for (true)`, wire 31, accepts it,
/// g_game.c:779-794) and ammunition above its maximum are refused with the field named.
/// Pins `CarriedStart::validate` (carried_start.rs:222), which its callers reach only through a
/// level start that also refuses for other reasons.
#[test]
fn a_carried_start_is_checked_and_the_rifle_needs_wire_31() {
    let reborn = crate::carried_start::reborn_player(0);
    assert_eq!(reborn.validate(), Ok(()));
    let refused = |c: CarriedStart, f| assert_eq!(c.validate(), Err(LevelStartError::Carried(f)));
    refused(
        CarriedStart {
            health: 0,
            ..reborn
        },
        CarriedField::Health,
    );
    refused(
        CarriedStart {
            health: 201,
            ..reborn
        },
        CarriedField::Health,
    );
    refused(
        CarriedStart {
            ammo: [201, 0, 0, 0],
            ..reborn
        },
        CarriedField::Ammo,
    );
    let rifle = CarriedStart {
        weapons_owned: reborn.weapons_owned | 32,
        ready_weapon: Weapon::Plasma,
        ..reborn
    };
    refused(rifle, CarriedField::Weapons);
    assert_eq!(rifle.validate_for(true), Ok(()));
    // The gate is the level start's: wire 30 refuses the carried rifle, wire 31 takes it.
    assert!(
        level_from(false, &[], LevelStart::Carried(rifle))
            .0
            .is_err()
    );
    assert!(level_from(true, &[], LevelStart::Carried(rifle)).0.is_ok());
}

/// The player's melee reaches a monster's perception under every profile from
/// `PlayerDemonMeleeV1` on ("source-timed autonomous Demon physical melee", the profile's
/// own comment) and under none before it, wire 31 included. Pins
/// `PerceptionRoster::allows_player_melee` (player_roster.rs:137), which no public call asks.
#[test]
fn the_player_melee_roster_starts_at_the_melee_profile() {
    use crate::original_registry::OriginalExecutionProfile as P;
    let before = [
        P::DemonNormalV1,
        P::PlayerBodyLifecycleV1,
        P::PlayerBodyKnockbackV1,
        P::PlayerCommandMovementV1,
        P::PlayerDemonAcquisitionV1,
    ];
    let from = [
        P::PlayerDemonMeleeV1,
        P::PlayerDemonPistolV1,
        P::PlayerMonstersEpisode1V1,
        P::PlayerMonstersEpisode2V1,
        P::PlayerMonstersEpisode2V2,
    ];
    for p in before {
        assert!(!crate::player_roster::PerceptionRoster::OriginalPlayer(p).allows_player_melee());
    }
    for p in from {
        assert!(crate::player_roster::PerceptionRoster::OriginalPlayer(p).allows_player_melee());
    }
}

/// The shape test of the 27 decorations (investigation §3.7, info.c): true for exactly the 27
/// types of [`WIRE31_THINGS`] among every original actor type, and the colour of the definition
/// (health 1000, radius, flags, heights) is the whole of it. Pins
/// `things::decoration_definition` (things.rs:68-92), which only the registry's validation
/// calls, and only with the 27, so no loaded map could tell its `&&` from `||`.
#[test]
fn the_decoration_shape_is_true_for_exactly_the_27_among_all_types() {
    let listed: Vec<OriginalActorType> = crate::things::WIRE31_THINGS[8..]
        .iter()
        .map(|n| {
            OriginalActorType::all()
                .find(|t| t.descriptor().doomed_number == i32::from(*n))
                .expect("a type")
        })
        .collect();
    assert_eq!(listed.len(), 27);
    // The written shape (investigation §3.7): health 1000, flags only `MF_SOLID`,
    // `MF_SPAWNCEILING`, `MF_NOGRAVITY`, no action in the spawn chain. A type that breaks any of
    // the three is no decoration: monsters, missiles, pickups, the player, the barrel.
    let allowed = crate::original_player::MF_SOLID | crate::things::HANGING;
    for t in OriginalActorType::all() {
        let d = t.descriptor();
        let states = crate::e1m1_rules::decoration_states(t);
        let acts = states.iter().any(|s| s.descriptor().action.is_some());
        let hanging_flags = d.flags & !crate::original_player::MF_SOLID == crate::things::HANGING;
        let height_ok = [52, 68, 84].contains(&(d.height >> 16));
        // Hanging flags with another height, or a hanging height without the flags, is
        // neither a floor nor a hanging decoration.
        let plain = d.spawn_health == 1000
            && d.flags & !allowed == 0
            && !acts
            && (hanging_flags == height_ok || d.height == 16 << 16);
        if listed.contains(&t) {
            assert!(crate::things::decoration_definition(t), "{t:?}");
        } else if !plain {
            assert!(!crate::things::decoration_definition(t), "{t:?}");
        }
    }
}

/// A pickup event of sub 11 (`P_GiveCard`: DSIM39 on) is not read in a DSIM38 capture, whose
/// pickups end at sub 6 (the DSIM39 comment on `validate_pickup_event`, diagnostic.rs:4069);
/// the same event is refused there and accepted by the DSIM47 reader. Pins the version guard
/// of the sub 11 arm (diagnostic.rs:4070).
#[test]
fn a_card_pickup_event_is_not_read_before_dsim39() {
    let case = &crate::barrels_replay::cases()[0];
    let room = crate::barrels_replay::room(case.map);
    let lumps = crate::diagonal_room::Lumps {
        lumps: room.lumps.clone(),
    };
    let mut start = Vec::new();
    for v in [case.position[0], case.position[1], 0, 1, 7] {
        start.extend(v.to_le_bytes());
    }
    let mut lumps = lumps;
    lumps
        .lumps
        .iter_mut()
        .find(|(n, _)| n == "THINGS")
        .unwrap()
        .1
        .splice(0..0, start);
    let mut s = Simulation::original_player_level_map(
        lumps.map(),
        MapContextOptions {
            initial_rng: DoomRng::from_indices(case.seed, 0),
            respawn_monsters: false,
        },
    )
    .expect("wire 22");
    s.spawn_map_things().expect("things");
    s.initialize_player_weapons(PlayerSlot::One, WeaponInventory::default())
        .expect("weapons");
    s.spawn_level_specials().expect("specials");
    let f = fields(&s);
    let card = vec![23, 11, 0, 1];
    let g = with_events(&f, "events.last", std::slice::from_ref(&card));
    let read = |f: &Fields| {
        Diagnostic::decode_level(&encode(38, f), DiagnosticLimits::default()).map(|d| d.version())
    };
    assert!(read(&f).is_ok());
    assert!(read(&g).is_err());
    let quiet = quiet_frame();
    assert!(read47(&with_events(&quiet, "events.last", &[card])).is_ok());
}

/// The removal of a monster's fireball against the sky (tag 25 sub 1) is read for the imp's
/// and the baron's, as for the rifle's and the launcher's (p_mobj.c:174-182: any missile,
/// whoever fired it): a monster 300 units off, woken by the pistol, fires within 600 tics and
/// the sky row for its ball is accepted by the DSIM47 reader. Pins the imp and baron arms of
/// `validate_sky_event` (diagnostic.rs:2877-2878), which no wire 31 test fired before.
#[test]
fn the_dsim47_reader_holds_the_sky_events_of_monster_fireballs() {
    let none = TicCommand::default();
    let fire = TicCommand {
        buttons: BT_ATTACK,
        ..none
    };
    for (what, monster, ball) in [
        ("baron", 3003, OriginalActorType::MT_BRUISERSHOT),
        ("imp", 3001, OriginalActorType::MT_TROOPSHOT),
    ] {
        let mut s = level(true, &[[300, -100, 180, monster, 7]])
            .0
            .expect("loads");
        let found = (0..600).find_map(|tic| {
            let c = if tic < 20 && tic % 2 == 0 { fire } else { none };
            s.advance([c, none, none, none]).expect("advances");
            let f = fields(&s);
            actor_of(&f, ball).map(|p| (f, p))
        });
        let (f, prefix) = found.unwrap_or_else(|| panic!("no {what} fireball"));
        assert_eq!(read47(&f), Ok(47), "{what}");
        let slot = prefix.trim_start_matches("actor.").parse::<u32>().unwrap();
        let generation = u64::from_le_bytes(
            value(&f, &format!("{prefix}.generation"))
                .try_into()
                .unwrap(),
        );
        let mut e = vec![25, 1];
        e.extend(handle(slot, generation));
        e.extend(0_u16.to_le_bytes());
        event_rows47(&f, &[(what, e, true)]);
    }
}

/// `P_DropWeapon` lowers whichever weapon is ready to its own down state (p_pspr.c:265-270,
/// d_items.c): killed on a 20-damage floor (special 16) with the fist, shotgun or chaingun
/// ready, the `Died` event names `S_PUNCHDOWN`, `S_SGUNDOWN` or `S_CHAINDOWN`, not the
/// pistol's. Pins the shotgun arm of `apply_damage`'s down-state table (combat.rs:1258),
/// which the sibling tests of the fist, chainsaw and launcher leave to the pistol's fall-through.
#[test]
fn a_death_names_the_down_state_of_the_ready_shotgun_chaingun_and_fist() {
    for (ready, owned, down) in [
        (Weapon::Shotgun, 3 | 4, OriginalState::S_SGUNDOWN),
        (Weapon::Chaingun, 3 | 8, OriginalState::S_CHAINDOWN),
        (Weapon::Fist, 3, OriginalState::S_PUNCHDOWN),
    ] {
        let lmp = reference("m4a_scripts/PLATS1.lmp");
        let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
        let start = LevelStart::Carried(CarriedStart {
            weapons_owned: owned,
            ready_weapon: ready,
            ammo: [50, 8, 0, 0],
            ..crate::carried_start::reborn_player(0)
        });
        let mut s = Simulation::original_player_episode2_v2_level_at(
            map_special(&[], Some(16)),
            1,
            Skill::Medium,
            h.parameters,
            textures(),
            GameMode::Registered,
            MapContextOptions::default(),
            start,
            0,
        )
        .expect("loads");
        let none = TicCommand::default();
        let mut died = None;
        for _ in 0..400 {
            s.advance([none; 4]).expect("a tic");
            died = s.events().iter().find_map(|e| match e {
                Event::PlayerBody(PlayerBodyEvent::Died { weapon_down, .. }) => Some(*weapon_down),
                _ => None,
            });
            if died.is_some() {
                break;
            }
        }
        assert_eq!(died, Some(down), "{ready:?}");
    }
}

/// `wp_plasma` is weapon number 5 under wire 31 alone (doomdef.h:175-189): the number is
/// refused as a ready or pending weapon before it, with or without the Episode 1 weapons.
/// Pins `Weapon::from_number_with`'s guard (weapons.rs:66), whose callers hand it numbers a
/// frame or a start already validated, so no load or capture asks for a rifle under wire 30.
#[test]
fn weapon_number_5_is_the_rifle_only_under_wire_31() {
    for episode1 in [false, true] {
        assert_eq!(
            Weapon::from_number_with(5, episode1, true),
            Ok(Weapon::Plasma)
        );
        assert!(Weapon::from_number_with(5, episode1, false).is_err());
    }
    // The standalone weapon player (the Preview and Commit hosts, whose `flash_draw` is the
    // trait's refusal) takes no rifle either: `WeaponInventory::validate` has no plasma.
    let rifle = WeaponInventory {
        ready: Weapon::Plasma,
        owned: 3 | 32,
        ammo: [0, 0, 10, 0],
    };
    assert!(rifle.validate().is_err());
}

/// A decoration of wire 31 holds its spawn record at every tic boundary
/// (`validate_decoration_at`, the doc of `e1m1_rules::validate_decoration`): vertical
/// momentum and a height off the floor are each refused alone, and a hanging one may stand
/// above its floor so long as its top is at or under its ceiling (`things::z_admitted`,
/// p_mobj.c:524-525, 283-311). Pins the `momz` and `z` conjuncts (e1m1_rules.rs:343-344).
/// Below the public API: the witness is `pub(crate)` and a spawned decoration is never wrong
/// in one field.
#[test]
fn a_wire_31_decoration_is_refused_for_momz_or_a_height_off_its_floor() {
    let ty = |hanging: bool| {
        crate::things::WIRE31_THINGS[8..]
            .iter()
            .map(|n| {
                OriginalActorType::all()
                    .find(|t| t.descriptor().doomed_number == i32::from(*n))
                    .expect("a type")
            })
            .find(|t| {
                let d = t.descriptor();
                (d.height != 16 * 65536) == hanging
                    && crate::e1m1_rules::decoration_states(*t)[0]
                        .descriptor()
                        .tics
                        == -1
            })
            .expect("one of each")
    };
    let (floor_type, hang_type) = (ty(false), ty(true));
    let at = |kind: i16, x: i16| [x, 0, 0, kind, 7];
    let (s, _) = level(
        true,
        &[
            at(floor_type.descriptor().doomed_number as i16, 64),
            at(hang_type.descriptor().doomed_number as i16, 128),
        ],
    );
    let s = s.expect("both load");
    let get = |t: OriginalActorType| {
        s.actor_order()
            .filter_map(|i| s.actor(i))
            .find(|a| a.life().is_some_and(|l| l.actor_type.0 == t.ordinal()))
            .copied()
            .expect("placed")
    };
    let check = |a: Actor| crate::e1m1_rules::validate_decoration_at(None, a, false);
    let one = Fixed::from_map_units(1);
    for (what, t, hanging) in [("floor", floor_type, false), ("hanging", hang_type, true)] {
        let a = get(t);
        assert_eq!(check(a), Ok(()), "{what}");
        let mut m = a;
        m.momz = one;
        assert!(check(m).is_err(), "{what}: momz alone");
        let mut up = a;
        up.z = a.floor + one;
        // Off the floor by one: a floor thing is refused, a hanging one fits under its
        // ceiling (128 units high room, tallest 84) and is accepted.
        assert_eq!(check(up).is_ok(), hanging, "{what}: one unit up");
        let mut high = a;
        high.z = a.ceiling;
        assert!(check(high).is_err(), "{what}: top above the ceiling");
    }
}

/// The definition gate of a listed decoration (`validate_listed_definition`): each of
/// wire 31's 27 passes it, and a monster, the player, the barrel, a missile or a pickup is no
/// decoration and fails with `InvalidType`. Pins e1m1_rules.rs:265, which only the registry's
/// validation of types already in the lists reaches, where a refusal never happens.
#[test]
fn only_decorations_pass_the_listed_definition_gate() {
    use OriginalActorType as T;
    let id = |t: T| ActorTypeId(t.ordinal());
    for n in &crate::things::WIRE31_THINGS[8..] {
        let t = T::all()
            .find(|t| t.descriptor().doomed_number == i32::from(*n))
            .expect("a type");
        assert_eq!(
            crate::e1m1_rules::validate_listed_definition(id(t)),
            Ok(()),
            "{n}"
        );
    }
    for t in [
        T::MT_PLAYER,
        T::MT_POSSESSED,
        T::MT_TROOP,
        T::MT_BARREL,
        T::MT_ROCKET,
        T::MT_PLASMA,
        T::MT_BRUISERSHOT,
        T::MT_MISC0,
        T::MT_MISC20,
    ] {
        assert!(
            crate::e1m1_rules::validate_listed_definition(id(t)).is_err(),
            "{t:?}"
        );
    }
}

/// The type admission of a wire 31 decoration is the static one (`validate_type_original`,
/// lifecycle.rs:1049-1080): flags only `MF_SOLID` and, hanging, `MF_SPAWNCEILING|MF_NOGRAVITY`,
/// no look, chase or attack. A decoration made shootable (`MF_SHOOTABLE`, info.c flag 4) is
/// refused, though a monster passes that flag; the genuine registry's own are admitted. Below the public API: no loaded map can carry an altered type.
#[test]
fn a_decoration_type_made_shootable_is_refused_at_admission() {
    use crate::original_registry::{OriginalExecutionProfile as P, OriginalExecutionRegistry as R};
    let own = R::new(P::PlayerMonstersEpisode2V2).expect("the wire 31 package");
    let genuine = own.registry();
    let sim = level(true, &[]).0.expect("loads");
    let sectors = sim.dimension_sectors();
    for n in &crate::things::WIRE31_THINGS[8..] {
        let t = OriginalActorType::all()
            .find(|t| t.descriptor().doomed_number == i32::from(*n))
            .expect("a type");
        let ty = ActorTypeId(t.ordinal());
        assert_eq!(genuine.validate_type_original(ty, sectors), Ok(()), "{n}");
        let mut types = genuine.types().to_vec();
        types[usize::from(ty.0)].properties[21] |= 4;
        let altered = ActorRegistry::new(genuine.states().to_vec(), types).expect("builds");
        assert!(altered.validate_type_original(ty, sectors).is_err(), "{n}");
    }
}

// The support module of `original_player_tests`, included again for its walled room.
#[allow(clippy::duplicate_mod)]
#[path = "../../../tests/support/m3g2.rs"]
mod inputs;
/// The active player roster (`Simulation::uses_active_player_roster`, player_roster.rs:34)
/// is the world of every player profile from `PlayerDemonAcquisitionV1` on; the profiles
/// before it (the lone body, the knockback body and the command-driven body) hold a
/// player without a roster of the others. Wire 31 is on the roster side. The public
/// constructors of the three earlier profiles are what the rows build.
#[test]
fn the_active_roster_is_for_the_acquisition_profile_and_later_ones() {
    let room = inputs::map;
    let context = MapContextOptions::default();
    for (what, sim) in [
        ("body", Simulation::original_player_map(room(), 64, context)),
        (
            "knockback body",
            Simulation::original_player_knockback_map(room(), 64, context),
        ),
        (
            "command body",
            Simulation::original_player_command_map(room(), 64, context),
        ),
    ] {
        let sim = sim.expect(what);
        assert!(!sim.uses_active_player_roster(), "{what}");
    }
    let wire31 = level(true, &[]).0.expect("loads");
    assert!(wire31.uses_active_player_roster());
}

/// Ruling 3 of 2026-12-02 (review 2, finding 9): `P_DropWeapon` lowers the ready weapon
/// to `weaponinfo[readyweapon].downstate` (p_inter.c:706-707, p_pspr.c:265-270,
/// d_items.c:53-125). Killed on a 20-damage floor (special 16) with each weapon wire 31
/// admits ready, the port names that weapon's own down state and the DSIM47 reader reads
/// the death capture; the same capture naming any other weapon's down state is refused.
#[test]
fn a_death_event_names_the_down_state_of_the_ready_weapon_and_no_other() {
    use OriginalState as S;
    let downs = [
        S::S_PUNCHDOWN,
        S::S_PISTOLDOWN,
        S::S_SGUNDOWN,
        S::S_CHAINDOWN,
        S::S_MISSILEDOWN,
        S::S_PLASMADOWN,
        S::S_BFGDOWN,
        S::S_SAWDOWN,
        S::S_DSGUNDOWN,
    ];
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    for (ready, down) in [
        (Weapon::Fist, S::S_PUNCHDOWN),
        (Weapon::Pistol, S::S_PISTOLDOWN),
        (Weapon::Shotgun, S::S_SGUNDOWN),
        (Weapon::Chaingun, S::S_CHAINDOWN),
        (Weapon::Rocket, S::S_MISSILEDOWN),
        (Weapon::Plasma, S::S_PLASMADOWN),
        (Weapon::Chainsaw, S::S_SAWDOWN),
    ] {
        let start = LevelStart::Carried(CarriedStart {
            weapons_owned: 0xbf,
            ready_weapon: ready,
            ammo: [50, 8, 20, 2],
            ..crate::carried_start::reborn_player(0)
        });
        let mut s = Simulation::original_player_episode2_v2_level_at(
            map_special(&[], Some(16)),
            1,
            Skill::Medium,
            h.parameters,
            textures(),
            GameMode::Registered,
            MapContextOptions::default(),
            start,
            0,
        )
        .expect("loads");
        let none = TicCommand::default();
        let f = (0..400)
            .find_map(|_| {
                s.advance([none; 4]).expect("a tic");
                let f = fields(&s);
                f.iter()
                    .any(|(p, v)| p.starts_with("events.last.") && v.starts_with(&[22, 2]))
                    .then_some(f)
            })
            .expect("a death");
        let at = f
            .iter()
            .position(|(p, v)| p.starts_with("events.last.") && v.starts_with(&[22, 2]))
            .expect("the event");
        assert_eq!(f[at].1[6..8], state_id(down), "{ready:?}: the port's event");
        for other in downs {
            let mut g = f.clone();
            g[at].1[6..8].copy_from_slice(&state_id(other));
            let want = if other == down {
                Ok(47)
            } else {
                Err(DiagnosticError::Identity)
            };
            assert_eq!(read47(&g), want, "{ready:?} lowered as {other:?}");
        }
        // The frags count: the capture's, 1 after the floor's kill (p_inter.c:701-703, L15),
        // event and capture each set: equal read, unequal refused either way, never below 0.
        assert_eq!(
            (&f[at].1[2..6], int(&f, FRAGS)),
            (&i32::to_le_bytes(1)[..], 1)
        );
        let frags = f.iter().position(|(p, _)| p == FRAGS).expect("frags");
        let id = Err(DiagnosticError::Identity);
        for (event, capture, want) in [
            (0, 1, id),
            (-1, 1, id),
            (2, 1, id),
            (1, 0, id),
            (1, 2, id),
            (0, 0, Ok(47)),
            (7, 7, Ok(47)),
            (-1, -1, id),
        ] {
            let mut g = f.clone();
            g[at].1[2..6].copy_from_slice(&i32::to_le_bytes(event));
            g[frags].1 = i32::to_le_bytes(capture).to_vec();
            assert_eq!(read47(&g), want, "{ready:?} frags {event} in {capture}");
        }
        // The third read's finding 3, on this death frame: the ready state is no lowering one.
        let mut g = f.clone();
        g[at].1[6..8].copy_from_slice(&ready.states()[2].0.to_le_bytes());
        assert_eq!(read47(&g), id, "{ready:?} ready state");
        // The third read's 7a: no weapons block, which no policy 31 load makes (carried_start.rs
        // sets the pack on every start) but the reader admits, is the pistol's state alone.
        let mut g: Fields = f
            .iter()
            .filter(|(p, _)| {
                !p.starts_with("original_player.0.weapons.") || p.ends_with(".present")
            })
            .cloned()
            .collect();
        let at = g
            .iter()
            .position(|(p, _)| *p == f[at].0)
            .expect("the event");
        let present = g.iter().position(|(p, _)| p.ends_with("weapons.present"));
        g[present.expect("the block's flag")].1 = vec![0];
        for other in downs {
            g[at].1[6..8].copy_from_slice(&state_id(other));
            let want = if other == S::S_PISTOLDOWN { Ok(47) } else { id };
            assert_eq!(
                read47(&g),
                want,
                "{ready:?} with no weapons block as {other:?}"
            );
        }
    }
}

/// A dead player's think returns before the countdowns and the colour map (p_user.c:258-262,
/// 362-383), so the map stays that of the last live think. The light visor can be taken in
/// the thinkers phase (P_TouchSpecialThing from the player's move, p_tick.c:150-152,
/// p_inter.c:307-311) and the player killed later in that tic by a thing that thinks after
/// him: then `powers[pw_infrared]` is 4200 and `fixedcolormap` 0 for good. That state, put on
/// a player just killed on a 20-damage floor, is read and kept, map 0, by every dead tic.
#[test]
fn a_visor_taken_in_the_tic_of_death_never_lights_the_dead_players_map() {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, _) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let mut s = Simulation::original_player_episode2_v2_level_at(
        map_special(&[], Some(16)),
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
    let none = TicCommand::default();
    let dead = |s: &Simulation| s.original_player.as_ref().expect("player").state;
    while dead(&s) == PlayerBodyState::Live {
        s.advance([none; 4]).expect("a live tic");
    }
    let p = s.original_player.as_mut().expect("player");
    assert_eq!(p.fixed_colormap, 0);
    p.powers.as_mut().expect("powers").powers[5] = crate::world_pickups::INFRATICS;
    assert_eq!(read47(&fields(&s)), Ok(47), "the death capture");
    for _ in 0..40 {
        s.advance([none; 4]).expect("a dead tic");
        let f = fields(&s);
        assert_eq!(value(&f, FIXED), [0], "tic {}", s.tic());
        assert_eq!(int(&f, "original_player.0.powers.5"), 4200);
        assert_eq!(read47(&f), Ok(47), "tic {}", s.tic());
    }
}
