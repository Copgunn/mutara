//! The boundary between the DSIM47 and DSIM48 readers: a DSIM47 frame decodes
//! as at master, the DSIM47 reader (and every older reader) refuses a DSIM48
//! frame by its version, and the DSIM48 reader refuses a DSIM47 frame by its
//! version. The frames are captures of PLATS1 in the M4a plats room
//! (`wire30_tests`' map) under the Episode 2 things policy and the Episode 2
//! monster policy.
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
fn plats() -> doom_map::Map {
    let bytes = reference("m4a_wads/plats.wad");
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map")
}
type Fields = Vec<(String, Vec<u8>)>;
/// Every capture of PLATS1 (the load and each tic) under the things policy
/// (`episode` `None`) or the monster policy with `episode`.
fn captures(episode: Option<u8>) -> Vec<Vec<u8>> {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let ctx = MapContextOptions::default();
    let (t, mode, start) = (textures(), GameMode::Registered, LevelStart::NewGame);
    let mut s = match episode {
        None => Simulation::original_player_episode2_v2_level_at(
            plats(),
            1,
            skill,
            h.parameters,
            t,
            mode,
            ctx,
            start,
            0,
        ),
        Some(e) => Simulation::original_player_episode2_v3_level_at(
            plats(),
            e,
            1,
            skill,
            h.parameters,
            t,
            mode,
            ctx,
            start,
            0,
        ),
    }
    .expect("loads");
    let none = TicCommand::default();
    let mut out = vec![s.snapshot().canonical_bytes()];
    for c in &d.commands {
        s.advance([*c, none, none, none]).expect("a tic");
        out.push(s.snapshot().canonical_bytes());
    }
    out
}
fn fields(bytes: &[u8]) -> Fields {
    let (mut at, mut out) = (16, Vec::new());
    let word = |at: usize, n: usize| -> usize {
        let mut b = [0; 8];
        b[..n].copy_from_slice(&bytes[at..at + n]);
        u64::from_le_bytes(b) as usize
    };
    for _ in 0..word(8, 8) {
        let n = word(at, 4);
        let path = String::from_utf8(bytes[at + 4..at + 4 + n].to_vec()).expect("path");
        at += 4 + n;
        let m = word(at, 8);
        out.push((path, bytes[at + 8..at + 8 + m].to_vec()));
        at += 8 + m;
    }
    assert_eq!(at, bytes.len());
    out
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
/// A reader, as the version it reads a frame as or its refusal.
type Reader = fn(&[u8]) -> Result<u32, DiagnosticError>;
/// The readers before DSIM48 that take one explicit version, with that version.
const OLDER: [(u32, Reader); 7] = [
    (41, |b| {
        Diagnostic::decode_episode1_v3(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (42, |b| {
        Diagnostic::decode_episode1_v4(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (43, |b| {
        Diagnostic::decode_episode1_v5(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (44, |b| {
        Diagnostic::decode_episode1_v6(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (45, |b| {
        Diagnostic::decode_episode1_v7(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (46, |b| {
        Diagnostic::decode_episode2_v1(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
    (47, |b| {
        Diagnostic::decode_episode2_v2(b, DiagnosticLimits::default()).map(|d| d.version())
    }),
];
const DSIM48: Reader =
    |b| Diagnostic::decode_episode2_v3(b, DiagnosticLimits::default()).map(|d| d.version());
fn read(reader: Reader, bytes: &[u8]) -> Result<u32, DiagnosticError> {
    reader(bytes)
}

/// The DSIM47 frames decode as at master (checked by running these assertions
/// on the master tree): every capture of PLATS1 is read as version 47, the
/// same frame with a DSIM48 `level.episode` field inserted after `level.map`
/// is still read as 47 (the DSIM47 reader holds no rule on that path), and a
/// frame with a `fixed_colormap` outside 0, 1 and 32 is refused.
#[test]
fn a_dsim47_frame_decodes_as_at_master() {
    let frames = captures(None);
    for (tic, bytes) in frames.iter().enumerate() {
        assert_eq!(read(OLDER[6].1, bytes), Ok(47), "tic {tic}");
    }
    let f = fields(&frames[0]);
    let mut g = f.clone();
    let at = g
        .iter()
        .position(|(p, _)| p == "level.map")
        .expect("level.map")
        + 1;
    g.insert(at, ("level.episode".to_owned(), vec![2]));
    assert_eq!(read(OLDER[6].1, &encode(47, &g)), Ok(47));
    let mut bad = f.clone();
    bad.iter_mut()
        .find(|(p, _)| p == "original_player.0.fixed_colormap")
        .expect("fixed_colormap")
        .1 = vec![2];
    assert_eq!(
        read(OLDER[6].1, &encode(47, &bad)),
        Err(DiagnosticError::Identity)
    );
}

/// The DSIM47 reader, and every older reader of one version, refuses every
/// DSIM48 capture by its version; the generic reader too.
#[test]
fn the_dsim47_reader_refuses_a_dsim48_frame() {
    for episode in [1, 2] {
        for bytes in captures(Some(episode)) {
            assert_eq!(read(DSIM48, &bytes), Ok(48));
            for (_, reader) in OLDER {
                assert_eq!(read(reader, &bytes), Err(DiagnosticError::Version(48)));
            }
            assert_eq!(
                Diagnostic::decode(&bytes, DiagnosticLimits::default()).err(),
                Some(DiagnosticError::Version(48))
            );
        }
    }
}

/// The DSIM48 reader refuses every DSIM47 capture by its version, and a DSIM48
/// frame labelled with any older version by that version.
#[test]
fn the_dsim48_reader_refuses_a_dsim47_frame() {
    for bytes in captures(None) {
        assert_eq!(read(DSIM48, &bytes), Err(DiagnosticError::Version(47)));
    }
    let f48 = fields(&captures(Some(2))[0]);
    for (version, _) in OLDER {
        assert_eq!(
            read(DSIM48, &encode(version, &f48)),
            Err(DiagnosticError::Version(version))
        );
    }
}
