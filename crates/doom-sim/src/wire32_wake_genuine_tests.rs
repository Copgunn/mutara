//! The wake items of `tools/reference/wire32_wad.py` (WAKEHIT, WAKEROCK) under
//! policies 30 (`PlayerMonstersEpisode2V1`, DSIM46) and 31
//! (`PlayerMonstersEpisode2V2`, DSIM47) against the genuine engine, and its
//! berserk item (BERFULL) under policy 31.
//!
//! A sleeping Baron woken by damage in its spawn state runs its see state's
//! `A_Chase` at once (p_inter.c:912-914): by the pistol in the players phase
//! (WAKEHIT) and by a rocket in the rocket's turn (WAKEROCK). Its chase step
//! crosses a W1 plat line (10), which the original clears at once
//! (p_spec.c:579-583). Policies 30 and 31 apply a monster's line clears only
//! after the monster's own turn, so these two clears are never applied: the
//! line keeps its special, a known gap of those frozen policies (Q-p_spec-582).
//! The tests pin that gap where it is: each item first differs from the
//! genuine engine at the capture of the crossing and there equals the genuine
//! engine with the clear removed (the `platkeep` variant, p_spec.c:582), so
//! they fail if the behaviour of either policy changes. Policy 32 applies
//! both clears (`wire32_genuine_tests`).
//!
//! BERFULL takes berserk packs at full health (p_inter.c:229-242, 319-323), a
//! wire 31 thing; policy 31 must play it as the genuine engine does.
//!
//! The goldens, `tests/reference/wire32_wake_state.txt`, come from
//! `tools/reference/wire32_wake_goldens.py`: the genuine Episode 2 runner and
//! the frozen DSIM46 and DSIM47 encoders; no Rust output feeds them. The
//! inputs are those of `wire32_genuine_tests` (`WIRE32_INPUTS`); the demo's
//! episode byte is set to 1 for the wire-29 demo reader, as
//! `wire30_genuine_tests` does (the episode reaches no rule on these maps).
//! **Tic convention.** Capture `j` is the state after `j` session tics.
use crate::*;
use doom_test_evidence::sha256;
use std::path::{Path, PathBuf};

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// One item in one format of the golden.
struct Item {
    name: String,
    /// The snapshot version: 46 (policy 30) or 47 (policy 31).
    version: u32,
    mode: GameMode,
    map: u8,
    skill: Skill,
    wads: Vec<String>,
    captures: Vec<String>,
    /// The `platkeep` variant's first differing capture and its digest there
    /// (the wake items).
    variant: Option<(usize, String)>,
}

fn golden() -> Vec<Item> {
    let text =
        std::fs::read_to_string(repo("tests/reference/wire32_wake_state.txt")).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-WIRE32-WAKE-STATE-v1"));
    let mut items = Vec::<Item>::new();
    let version = |f: &str| match f {
        "DSIM46" => 46,
        "DSIM47" => 47,
        _ => panic!("format {f}"),
    };
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        match f[0] {
            "I" => items.push(Item {
                name: f[1].to_owned(),
                version: version(f[2]),
                mode: match f[3] {
                    "registered" => GameMode::Registered,
                    _ => panic!("game mode in {line}"),
                },
                map: f[4].parse().expect(line),
                skill: SKILLS[f[5].parse::<usize>().expect(line)],
                wads: f[10].split(';').map(str::to_owned).collect(),
                captures: Vec::new(),
                variant: None,
            }),
            "C" => {
                let item = items.last_mut().expect("an I row first");
                assert_eq!((item.name.as_str(), item.version), (f[1], version(f[2])));
                assert_eq!(f[3].parse::<usize>().expect(line), item.captures.len());
                item.captures.push(f[4].to_owned());
            }
            "V" => {
                assert_eq!(f[1], "platkeep");
                let item = items
                    .iter_mut()
                    .find(|i| i.name == f[2] && i.version == version(f[3]))
                    .expect(line);
                item.variant = Some((f[4].parse().expect(line), f[5].to_owned()));
            }
            _ => panic!("row {line}"),
        }
    }
    items
}
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(
            std::env::var_os("WIRE32_INPUTS").expect("WIRE32_INPUTS: run wire32_wad.py --out DIR"),
        )
        .join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `R_InitTextures`' table from the item's WADs in load order: the last
/// `TEXTURE1` and `TEXTURE2` (r_data.c), each texture's name and height.
fn textures(wads: &[String]) -> TextureHeights {
    let mut last: [Option<Vec<u8>>; 2] = [None, None];
    for w in wads {
        let bytes = input(w);
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
        for (k, name) in ["TEXTURE1", "TEXTURE2"].into_iter().enumerate() {
            if let Some(i) = wad.find(name) {
                last[k] = wad.data(i).map(<[u8]>::to_vec);
            }
        }
    }
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for lump in last.iter().flatten() {
        for k in 0..word(lump, 0) as usize {
            let at = word(lump, 4 + 4 * k) as usize;
            let name: [u8; 8] = lump[at..at + 8].try_into().unwrap();
            out.push((name, i16::from_le_bytes([lump[at + 14], lump[at + 15]])));
        }
    }
    out
}

/// The item's level under its format's policy and the demo's commands.
fn level(item: &Item) -> (Simulation, Vec<TicCommand>) {
    let mut lmp = input(&format!("{}.lmp", item.name));
    assert_eq!(
        (lmp[2], lmp[3]),
        (2, item.map),
        "{}: episode 2, the map",
        item.name
    );
    assert_ne!(item.map, 8, "A_BossDeath reads the episode on map 8");
    lmp[2] = 1;
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, item.map).expect("a wire-29 demo");
    assert_eq!(SKILLS.get(usize::from(h.skill)), Some(&item.skill));
    let bytes = input(&item.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let m = doom_map::Map::from_wad(
        &wad,
        &format!("E2M{}", item.map),
        doom_map::MapLimits::default(),
    )
    .expect("map");
    let (ctx, t) = (MapContextOptions::default(), textures(&item.wads));
    let s = match item.version {
        46 => Simulation::original_player_episode2_v1_level_at(
            m,
            item.map,
            item.skill,
            h.parameters,
            t,
            item.mode,
            ctx,
            LevelStart::NewGame,
            0,
        ),
        _ => Simulation::original_player_episode2_v2_level_at(
            m,
            item.map,
            item.skill,
            h.parameters,
            t,
            item.mode,
            ctx,
            LevelStart::NewGame,
            0,
        ),
    }
    .expect("the map loads");
    (s, d.commands)
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}
/// The golden's state digest of a capture, which its format's reader must read.
fn checked(s: &Simulation, version: u32) -> String {
    let snap = s.snapshot();
    assert_eq!(snap.version(), version);
    let bytes = snap.canonical_bytes();
    let read = match version {
        46 => Diagnostic::decode_episode2_v1(&bytes, DiagnosticLimits::default()).err(),
        _ => Diagnostic::decode_episode2_v2(&bytes, DiagnosticLimits::default()).err(),
    };
    assert_eq!(read, None, "the DSIM{version} reader, tic {}", s.tic());
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(version.to_le_bytes());
    body.extend((snap.fields().filter(kept).count() as u64).to_le_bytes());
    for f in snap.fields().filter(kept) {
        framed(&mut body, f.path(), f.value());
    }
    for f in snap
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}

/// One play: the refusal (session tic, error) if any, the digests taken and the
/// first capture differing from the golden.
fn play(item: &Item) -> (Option<(usize, SimError)>, Vec<String>, Option<usize>) {
    let (mut s, commands) = level(item);
    let mut digests = vec![checked(&s, item.version)];
    let mut refusal = None;
    let none = TicCommand::default();
    for (tic, c) in commands.iter().take(item.captures.len() - 1).enumerate() {
        if let Err(e) = s.advance([*c, none, none, none]) {
            assert_eq!(checked(&s, item.version), digests[tic], "the state kept");
            refusal = Some((tic, e));
            break;
        }
        digests.push(checked(&s, item.version));
    }
    let difference = digests.iter().zip(&item.captures).position(|(a, b)| a != b);
    (refusal, digests, difference)
}

/// Policies 30 and 31 never apply the clear of a W1 line that a monster woken
/// by the player's shot or by a rocket crosses in its chase step: each item
/// runs whole, every capture before the crossing equals the genuine engine's,
/// the first difference is the crossing's capture (WAKEHIT 35, WAKEROCK 94),
/// where the state equals the genuine engine's with the clear removed
/// (`platkeep`, p_spec.c:582), and no later capture equals the genuine
/// engine's (WAKEHIT's Baron crosses back and starts the plat again).
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn policies_30_and_31_keep_the_line_a_monster_woken_outside_its_turn_crosses() {
    let items: Vec<Item> = golden()
        .into_iter()
        .filter(|i| i.variant.is_some())
        .collect();
    assert_eq!(items.len(), 4);
    for item in items {
        let (refusal, digests, difference) = play(&item);
        let (k, d) = item.variant.as_ref().expect("a wake item");
        let what = format!("{} DSIM{}", item.name, item.version);
        assert_eq!(refusal, None, "{what}: no refusal");
        assert_eq!(digests.len(), item.captures.len(), "{what}: run whole");
        assert_eq!(difference, Some(*k), "{what}: first differing capture");
        assert_eq!(digests[*k], *d, "{what}: the platkeep capture");
        assert!(
            digests[*k..]
                .iter()
                .zip(&item.captures[*k..])
                .all(|(a, b)| a != b),
            "{what}: never equal again"
        );
        eprintln!("{what}: the gap at capture {k}, every later capture differs");
    }
}

/// The golden's shape, without the inputs: both wake items in both formats and
/// BERFULL over DSIM47, one capture per session tic, and the `platkeep` rows
/// at the crossings.
#[test]
fn the_wake_golden_lists_the_items_and_the_variant() {
    let items = golden();
    let rows: Vec<(&str, u32, usize, Option<usize>)> = items
        .iter()
        .map(|i| {
            let k = i.variant.as_ref().map(|v| v.0);
            (i.name.as_str(), i.version, i.captures.len(), k)
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("WAKEHIT", 46, 452, Some(35)),
            ("WAKEHIT", 47, 452, Some(35)),
            ("WAKEROCK", 46, 264, Some(94)),
            ("WAKEROCK", 47, 264, Some(94)),
            ("BERFULL", 47, 146, None),
        ]
    );
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    for item in &items {
        assert!(item.captures.iter().all(|d| hex(d)), "{}", item.name);
        if let Some((k, d)) = &item.variant {
            assert!(hex(d) && *d != item.captures[*k]);
        }
    }
}

/// Policy 31 plays BERFULL as the genuine engine does: three berserk packs at
/// 100, 100 and 200 health (the soulsphere between), each taken with no health
/// (`P_GiveBody` returns at once, p_inter.c:233-234, and `P_GivePower` ignores
/// it, 321), the second resetting the strength counter to 1 (322); run whole,
/// equal at every capture over DSIM47.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn policy_31_takes_berserk_at_full_health_as_the_genuine_engine_does() {
    let item = golden()
        .into_iter()
        .find(|i| i.name == "BERFULL")
        .expect("BERFULL");
    assert_eq!(item.version, 47);
    let (refusal, digests, difference) = play(&item);
    assert_eq!(refusal, None);
    assert_eq!(digests.len(), item.captures.len());
    assert_eq!(difference, None);
}
