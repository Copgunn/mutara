//! Wire 32 (`PlayerMonstersEpisode2V3`, DSIM48) against the genuine engine on the
//! 17 items of `tools/reference/wire32_goldens.py`: SKULLPL, SKULLSHT, SKULLWAL,
//! SKULLPK, SKULLFLR, SKULLCEI, SKULLDIE, SKULLFRE, CACOATK, CACOBITE, CACOFLR,
//! CYBATK, CYBRANGE, BOSSE2M8, BOSSE2M7, BARONM8 and BOSSDEAD (M7a investigation
//! §8.1, the e2 runner's items). The goldens, `tests/reference/wire32_state.txt`,
//! come from the genuine Episode 2 runner (strict build; its dump sets are those
//! pinned in `tests/reference/e2_genuine.txt`) and the independent DSIM48 encoder
//! `tools/reference/level_snapshot_wire32.py`; no Rust output feeds them.
//!
//! **Inputs.** The items' WADs and demos are generated, not committed: the
//! comparisons read them from the directory `WIRE32_INPUTS` names, written by
//! `python3 tools/reference/e2_wad.py --out DIR` (digests in
//! `tests/reference/e2_inputs.txt`), and are `#[ignore]`d without it. WAD paths
//! starting `tests/` are the repository's. The reader check reads the encoder's
//! own DSIM48 bytes of every capture from the directory `WIRE32_CAPTURES` names,
//! written by `wire32_goldens.py --emit DIR`.
//!
//! **The episode, the tic convention and the digest.** Each item loads
//! `E2M<map>` of its first WAD with episode 2 and the map number, and reads its
//! demo with the wire-29 reader after the episode byte (2) is set to 1 (that
//! reader admits episode 1 headers; the episode is the constructor's argument);
//! capture `j` is the state after `j` session tics; the digest is
//! `wire29_state.txt`'s over DSIM48, and every capture the port takes must be
//! read by `Diagnostic::decode_episode2_v3`.
//!
//! **This step.** No monster of the wire is built: an item with one of the three
//! monsters is refused at the load (`MonsterPending::Thing`, lump order), and
//! the Baron's `A_BossDeath` on episode 2 at its tic
//! (`MonsterPending::BossDeath`). [`EXPECTED`] pins each item's end.
use crate::*;
use doom_test_evidence::sha256;
use std::path::{Path, PathBuf};

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// One item of the golden.
struct Item {
    name: String,
    mode: GameMode,
    episode: u8,
    map: u8,
    skill: Skill,
    run_captures: usize,
    wads: Vec<String>,
    captures: Vec<String>,
}
/// A `V` row: variant, item, e2 place, first differing DSIM48 capture, digest.
type Variant = (String, String, String, Option<usize>, String);
/// A `T` row: item, session tic, fact.
type Pin = (String, usize, String);

const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];
/// The golden's items, `V` rows and `T` rows (item, session tic, fact).
fn golden() -> (Vec<Item>, Vec<Variant>, Vec<Pin>) {
    let text = std::fs::read_to_string(repo("tests/reference/wire32_state.txt")).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-WIRE32-STATE-v1"));
    let (mut items, mut variants, mut pins) = (Vec::<Item>::new(), Vec::new(), Vec::new());
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        match f[0] {
            "I" => items.push(Item {
                name: f[1].to_owned(),
                mode: match f[2] {
                    "registered" => GameMode::Registered,
                    "retail" => GameMode::Retail,
                    _ => panic!("game mode in {line}"),
                },
                episode: f[3].parse().expect(line),
                map: f[4].parse().expect(line),
                skill: SKILLS[f[5].parse::<usize>().expect(line)],
                run_captures: f[7].parse().expect(line),
                wads: f[10].split(';').map(str::to_owned).collect(),
                captures: Vec::new(),
            }),
            "C" => {
                let item = items.last_mut().expect("an I row first");
                assert_eq!(item.name, f[1]);
                assert_eq!(
                    f[2].parse::<usize>().ok(),
                    Some(item.captures.len()),
                    "{line}"
                );
                item.captures.push(f[3].to_owned());
            }
            "V" => variants.push((
                f[1].to_owned(),
                f[2].to_owned(),
                f[3].to_owned(),
                f[4].parse().ok(),
                f[5].to_owned(),
            )),
            "T" => pins.push((f[1].to_owned(), f[2].parse().expect(line), f[3].to_owned())),
            _ => panic!("row {line}"),
        }
    }
    (items, variants, pins)
}

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(
            std::env::var_os("WIRE32_INPUTS").expect("WIRE32_INPUTS: run e2_wad.py --out DIR"),
        )
        .join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
/// `R_InitTextures`' table from the item's WADs in load order (the last
/// `TEXTURE1` and `TEXTURE2`, r_data.c: each `maptexture_t`'s name and height).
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
/// The item's level load and demo commands (module documentation).
fn level(item: &Item) -> (Result<Simulation, LevelStartError>, Vec<TicCommand>) {
    let mut lmp = input(&format!("{}.lmp", item.name));
    assert_eq!(
        (lmp[2], lmp[3]),
        (item.episode, item.map),
        "{}: the episode, the map",
        item.name
    );
    lmp[2] = 1;
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, item.map).expect("a wire-29 demo");
    assert_eq!(SKILLS.get(usize::from(h.skill)), Some(&item.skill));
    let bytes = input(&item.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let name = format!("E{}M{}", item.episode, item.map);
    let m = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default()).expect("map");
    let s = Simulation::original_player_episode2_v3_level_at(
        m,
        item.episode,
        item.map,
        item.skill,
        h.parameters,
        textures(&item.wads),
        item.mode,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    );
    (s, d.commands)
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}
/// The state digest of a DSIM48 capture, which the DSIM48 reader must read.
fn checked(s: &Simulation) -> String {
    let snap = s.snapshot();
    assert_eq!(snap.version(), 48, "a DSIM48 capture");
    if let Err(e) =
        Diagnostic::decode_episode2_v3(&snap.canonical_bytes(), DiagnosticLimits::default())
    {
        panic!(
            "the DSIM48 reader refuses the capture of tic {}: {e:?}",
            s.tic()
        );
    }
    digest(&snap)
}
/// The state digest of a DSIM48 capture (the golden's `#state` rule).
fn digest(snap: &Snapshot) -> String {
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(48_u32.to_le_bytes());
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

/// An item's end: refused at the load, refused at a session tic (capture `N`
/// kept, every capture before it equal), or run whole.
#[derive(Debug, PartialEq)]
enum End {
    Load(SimError),
    Tic(usize, SimError),
    Whole,
}
/// One play: its end, the digests of the captures taken and the first differing
/// from the golden.
fn play(item: &Item) -> (End, Vec<String>, Option<usize>) {
    let (s, commands) = level(item);
    let mut s = match s {
        Ok(s) => s,
        Err(LevelStartError::Setup(e)) => return (End::Load(e), Vec::new(), None),
        Err(e) => panic!("{}: {e:?}", item.name),
    };
    let mut digests = vec![checked(&s)];
    let none = TicCommand::default();
    let mut end = End::Whole;
    for (tic, c) in commands.iter().take(item.captures.len() - 1).enumerate() {
        assert_eq!(
            c.buttons & BT_SPECIAL,
            0,
            "no pause or save byte in these demos"
        );
        if let Err(e) = s.advance([*c, none, none, none]) {
            assert_eq!(
                checked(&s),
                digests[tic],
                "the state kept after the refusal"
            );
            end = End::Tic(tic, e);
            break;
        }
        digests.push(checked(&s));
    }
    let difference = digests.iter().zip(&item.captures).position(|(a, b)| a != b);
    if end == End::Whole && digests.len() != item.captures.len() {
        end = End::Tic(digests.len(), SimError::TicOverflow);
    }
    (end, digests, difference)
}

const CACODEMON: End = End::Load(SimError::MonsterPending(MonsterPending::Thing(3005)));
const LOST_SOUL: End = End::Load(SimError::MonsterPending(MonsterPending::Thing(3006)));
const CYBERDEMON: End = End::Load(SimError::MonsterPending(MonsterPending::Thing(16)));
/// Each item's end at this step: the first of the three monsters in lump order
/// refuses the load; BARONM8's Baron enters `S_BOSS_DIE7` on E2M8 in session
/// tic 70 and its `A_BossDeath` refuses there, every capture before equal.
const EXPECTED: [(&str, End); 17] = [
    ("SKULLPL", LOST_SOUL),
    ("SKULLSHT", LOST_SOUL),
    ("SKULLWAL", LOST_SOUL),
    ("SKULLPK", LOST_SOUL),
    ("SKULLFLR", LOST_SOUL),
    ("SKULLCEI", LOST_SOUL),
    ("SKULLDIE", LOST_SOUL),
    ("SKULLFRE", LOST_SOUL),
    ("CACOATK", CACODEMON),
    ("CACOBITE", CACODEMON),
    ("CACOFLR", CACODEMON),
    ("CYBATK", CYBERDEMON),
    ("CYBRANGE", CYBERDEMON),
    ("BOSSE2M8", CYBERDEMON),
    ("BOSSE2M7", CYBERDEMON),
    (
        "BARONM8",
        End::Tic(
            70,
            SimError::MonsterPending(MonsterPending::BossDeath { episode: 2 }),
        ),
    ),
    ("BOSSDEAD", CYBERDEMON),
];

/// Every item equals the genuine engine at every capture up to its end at this
/// step; each refusal keeps the state before it.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py --out DIR"]
fn wire_32_equals_the_genuine_engine_up_to_each_items_end() {
    let (items, _, _) = golden();
    assert_eq!(items.len(), EXPECTED.len());
    let (mut compared, mut wrong) = (0, Vec::new());
    for (item, (name, end)) in items.iter().zip(EXPECTED) {
        assert_eq!(item.name, name);
        let (got, digests, difference) = play(item);
        let taken = digests.len();
        eprintln!(
            "{name}: {taken} of {} captures taken, end {got:?}, first difference {difference:?}",
            item.captures.len()
        );
        if difference.is_some() || got != end {
            wrong.push(name);
        }
        compared += taken;
    }
    eprintln!("wire 32: {compared} captures compared");
    assert!(wrong.is_empty(), "items off their expected end: {wrong:?}");
}

/// The DSIM48 reader reads every capture of every item as the independent
/// encoder writes it from the genuine engine's dumps, and the DSIM47 reader
/// refuses each of them by its version.
#[test]
#[ignore = "needs WIRE32_CAPTURES from tools/reference/wire32_goldens.py --emit DIR"]
fn the_dsim48_reader_reads_every_genuine_capture() {
    let dir = PathBuf::from(
        std::env::var_os("WIRE32_CAPTURES").expect("WIRE32_CAPTURES: wire32_goldens.py --emit"),
    );
    let (items, _, _) = golden();
    let (mut read, mut refused) = (0, Vec::new());
    for item in &items {
        for j in 0..item.captures.len() {
            let path = dir.join(&item.name).join(format!("{j:05}.bin"));
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                Diagnostic::decode_episode2_v2(&bytes, DiagnosticLimits::default()).err(),
                Some(DiagnosticError::Version(48))
            );
            match Diagnostic::decode_episode2_v3(&bytes, DiagnosticLimits::default()) {
                Ok(d) => {
                    assert_eq!(d.version(), 48);
                    read += 1;
                }
                Err(e) => {
                    if !refused
                        .iter()
                        .any(|(n, _, _): &(String, usize, _)| n == &item.name)
                    {
                        eprintln!("{}: capture {j} refused: {e:?}", item.name);
                    }
                    refused.push((item.name.clone(), j, e));
                }
            }
        }
    }
    eprintln!(
        "DSIM48 reader: {read} captures read, {} refused",
        refused.len()
    );
    assert!(refused.is_empty(), "{} captures refused", refused.len());
}

/// The golden's shape, without the inputs: the items in [`EXPECTED`]'s order on
/// episode 2, a digest per run capture, the 21 `V` rows (each capture variant
/// first differing at its e2 capture with a digest unlike the golden's there,
/// and `e1text`, the finale's text, f_finale.c, equal at every capture), and
/// one `T` row: SKULLFRE's first read of a freed mobj at session tic 678.
#[test]
fn the_wire_32_golden_lists_the_items_and_the_variants() {
    let (items, variants, pins) = golden();
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, EXPECTED.map(|e| e.0));
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    for item in &items {
        assert_eq!(item.episode, 2, "{}", item.name);
        assert_eq!(item.captures.len(), item.run_captures, "{}", item.name);
        assert!(item.captures.iter().all(|d| hex(d)), "{}", item.name);
    }
    assert_eq!(items.iter().map(|i| i.captures.len()).sum::<usize>(), 5019);
    let mut seen = Vec::new();
    for (variant, item, place, first, digest) in &variants {
        let item = items.iter().find(|i| &i.name == item).expect(item);
        seen.push(variant.as_str());
        match place.split_once(':') {
            Some(("capture", k)) => {
                let k: usize = k.parse().expect(place);
                assert_eq!(*first, Some(k), "{variant}");
                assert!(hex(digest) && *digest != item.captures[k], "{variant}");
            }
            Some(("session", _)) => {
                assert_eq!((first, digest.as_str()), (&None, "-"), "{variant}");
            }
            _ => panic!("{variant}: {place}"),
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            "biteroll",
            "bossalive",
            "bossany",
            "bossmap",
            "bossmap",
            "bounce",
            "ceil",
            "cybcap",
            "e1text",
            "floatrest",
            "headfast",
            "immune",
            "nolook",
            "nolook",
            "pickup",
            "shotfly",
            "slamdmg",
            "soulgrav",
            "soulnull",
            "soulswp",
            "walmomz",
        ]
    );
    assert_eq!(
        pins,
        [("SKULLFRE".to_owned(), 678, "stale_blast".to_owned())]
    );
}
