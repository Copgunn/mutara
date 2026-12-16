//! Wire 32 (`PlayerMonstersEpisode2V3`, DSIM48) against the genuine engine on the
//! 53 items of `tools/reference/wire32_goldens.py`: the 17 items of the M7a
//! investigation's section 8.1 (the e2 runner's: SKULLPL, SKULLSHT, SKULLWAL,
//! SKULLPK, SKULLFLR, SKULLCEI, SKULLDIE, SKULLFRE, CACOATK, CACOBITE, CACOFLR,
//! CYBATK, CYBRANGE, BOSSE2M8, BOSSE2M7, BARONM8 and BOSSDEAD) and the 36 of
//! `tools/reference/wire32_wad.py` (floating, the Lost Soul's slam, the
//! Cyberdemon's radius and volley, a sleeping monster woken outside its own
//! turn, `A_BossDeath` by episode, berserk at full health). The goldens,
//! `tests/reference/wire32_state.txt`, come from the genuine Episode 2 runner
//! (strict build; the dump sets of the 17 are those pinned in
//! `tests/reference/e2_genuine.txt`) and the independent DSIM48 encoder
//! `tools/reference/level_snapshot_wire32.py`; no Rust output feeds them.
//!
//! **Inputs.** The items' WADs and demos are generated, not committed: the
//! comparisons read them from the directory `WIRE32_INPUTS` names, written by
//! `python3 tools/reference/e2_wad.py --out DIR` and `wire32_wad.py --out DIR`
//! (digests in `tests/reference/e2_inputs.txt` and `wire32_inputs.txt`), and are
//! `#[ignore]`d without it. WAD paths starting `tests/` are the repository's.
//! The reader check reads the encoder's own DSIM48 bytes of every capture from
//! the directory `WIRE32_CAPTURES` names, written by
//! `wire32_goldens.py --emit DIR`.
//!
//! **The episode, the tic convention and the digest.** Each item loads
//! `E2M<map>` of its first WAD with episode 2 and the map number, and reads its
//! demo with the wire-29 reader after the episode byte (2) is set to 1 (that
//! reader admits episode 1 headers; the episode is the constructor's argument);
//! capture `j` is the state after `j` session tics; the digest is
//! `wire29_state.txt`'s over DSIM48, and every capture the port takes must be
//! read by `Diagnostic::decode_episode2_v3`.
//!
//! **Ends.** The three monsters are built, and `A_BossDeath` follows the
//! episode's rule (p_enemy.c:1627-1643, 1729-1755): an item whose boss exits
//! the level ends at the exit tic's capture, as the genuine run does.
//! [`EXPECTED`] pins each item's end.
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
    play_with(item, checked)
}
/// [`play`] with each capture's digest taken by `checked`.
fn play_with(item: &Item, checked: fn(&Simulation) -> String) -> (End, Vec<String>, Option<usize>) {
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

/// Each item's end at this step: CYBATK's and CYBRANGE's Cyberdemons run whole;
/// BOSSE2M8's, BOSSE2M7's and BOSSDEAD's die and run whole, BOSSE2M8's to its
/// exit; SKULLFRE's barrel, slammed by a Lost Soul that is later killed
/// and freed, passes it as its blast's source (p_enemy.c:1600), read for a
/// victim at its `T` row's tic (p_inter.c:806-809), and is refused there;
/// SOULATK's dead player turns toward his freed attacker in `P_DeathThink` at
/// its `T` row's tic (p_user.c:200-205) and is refused there; the other Lost
/// Soul items, SOULCLIP's and SOULNEST's slams inside a crusher's clip among them, run whole; BARONM8's Baron enters `S_BOSS_DIE7` on E2M8 in
/// session tic 70 and runs whole; FLTFREE's Cacodemon reads its freed target in the float rule at its
/// `T` row's tic (p_mobj.c:263-273) and is refused there; FLTKEEP's, airborne
/// with `MF_INFLOAT` when its target is freed, never reads it (p_mobj.c:268)
/// and runs whole; the other Cacodemon items and the floating items, FLTCRUSH
/// and FLTRISE among them, run whole; CHASEFRE's Baron, in its spawn state with
/// the freed Lost Soul as its target, enters its see state after a crusher's
/// pain and its `A_Chase` reads the soul at its `T` row's tic (p_enemy.c:704-705)
/// and is refused there; SOULWAKE's and SOULWCLP's slams, which wake a Demon
/// into a chase step so that the epilogue stops the Demon and the soul keeps its
/// charge, in a move and in a crusher's clip, run whole; WAKEHIT's and
/// WAKEROCK's Barons, woken in their spawn state by the pistol in the players
/// phase and by a rocket in its turn, cross a W1 plat line in their chase step
/// (p_inter.c:912-914), which reads 0 from then on (p_spec.c:579-583), and run
/// whole; CYBEDGE's player walks into a sleeping Cyberdemon's box, CYBBOX's
/// floor rises under one without clipping it and CYBSTOMP's player teleports
/// into one's box without a telefrag (`MAXRADIUS` 32 against its radius 40,
/// p_local.h:51), and CYBVOLL's volley kills the player and goes on at his
/// body: all run whole; CYBFREE's Cyberdemon turns toward the freed Lost Soul
/// it killed at its `T` row's tic (`A_CyberAttack`, p_enemy.c:971-974) and is
/// refused there; the `A_BossDeath` items BOSSLATE, BOSSSOON, BOSSTWO,
/// BOSSRET, CYBE1M8 and BOSSE1M8 and the berserk item BERFULL run whole.
const EXPECTED: [(&str, End); 53] = [
    ("SKULLPL", End::Whole),
    ("SKULLSHT", End::Whole),
    ("SKULLWAL", End::Whole),
    ("SKULLPK", End::Whole),
    ("SKULLFLR", End::Whole),
    ("SKULLCEI", End::Whole),
    ("SKULLDIE", End::Whole),
    (
        "SKULLFRE",
        End::Tic(678, SimError::FreedReadOf(FreedReadKind::DamageSource)),
    ),
    ("CACOATK", End::Whole),
    ("CACOBITE", End::Whole),
    ("CACOFLR", End::Whole),
    ("CYBATK", End::Whole),
    ("CYBRANGE", End::Whole),
    ("BOSSE2M8", End::Whole),
    ("BOSSE2M7", End::Whole),
    ("BARONM8", End::Whole),
    ("BOSSDEAD", End::Whole),
    ("FLTSTEP", End::Whole),
    ("FLTLEDGE", End::Whole),
    ("FLTUP", End::Whole),
    ("FLTPUSH", End::Whole),
    ("CACOHIGH", End::Whole),
    ("FLTTELE", End::Whole),
    (
        "FLTFREE",
        End::Tic(1153, SimError::FreedReadOf(FreedReadKind::FloatTarget)),
    ),
    ("FLTKEEP", End::Whole),
    ("FLTCRUSH", End::Whole),
    ("CACOFACE", End::Whole),
    ("CACOSKY", End::Whole),
    ("FLTRISE", End::Whole),
    ("SOULSPL", End::Whole),
    ("SOULSAW", End::Whole),
    ("SOULTELE", End::Whole),
    ("SOULGIB", End::Whole),
    (
        "SOULATK",
        End::Tic(
            1025,
            SimError::FreedReadOf(FreedReadKind::DeathThinkAttacker),
        ),
    ),
    ("SOULCLIP", End::Whole),
    ("SOULNEST", End::Whole),
    (
        "CHASEFRE",
        End::Tic(168, SimError::FreedReadOf(FreedReadKind::ChaseTarget)),
    ),
    ("SOULWAKE", End::Whole),
    ("SOULWCLP", End::Whole),
    ("WAKEHIT", End::Whole),
    ("WAKEROCK", End::Whole),
    ("CYBEDGE", End::Whole),
    ("CYBBOX", End::Whole),
    ("CYBSTOMP", End::Whole),
    ("CYBVOLL", End::Whole),
    (
        "CYBFREE",
        End::Tic(170, SimError::FreedReadOf(FreedReadKind::FaceTarget)),
    ),
    ("BOSSLATE", End::Whole),
    ("BOSSSOON", End::Whole),
    ("BOSSTWO", End::Whole),
    ("BOSSRET", End::Whole),
    ("CYBE1M8", End::Whole),
    ("BOSSE1M8", End::Whole),
    ("BERFULL", End::Whole),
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
/// episode 2 (CYBE1M8 and BOSSE1M8 on episode 1), a digest per run capture,
/// the 73 `V` rows (each capture variant
/// first differing at its e2 capture with a digest unlike the golden's there,
/// `e1text`, the finale's text, f_finale.c, equal at every capture, the
/// fifty-one variants of the items of `wire32_wad.py`, place `w32`, each
/// differing at some capture, and one, place `w32signal`, that dies by
/// `SIGSEGV` before a capture),
/// and five `T` rows: SKULLFRE's first read of a freed mobj at session tic
/// 678, FLTFREE's at session tic 1153, SOULATK's at session tic 1025,
/// CHASEFRE's at session tic 168 and CYBFREE's at session tic 170.
#[test]
fn the_wire_32_golden_lists_the_items_and_the_variants() {
    let (items, variants, pins) = golden();
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, EXPECTED.map(|e| e.0));
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    for item in &items {
        let episode1 = ["CYBE1M8", "BOSSE1M8"].contains(&item.name.as_str());
        assert_eq!(item.episode, if episode1 { 1 } else { 2 }, "{}", item.name);
        assert_eq!(item.captures.len(), item.run_captures, "{}", item.name);
        assert!(item.captures.iter().all(|d| hex(d)), "{}", item.name);
    }
    assert_eq!(items.iter().map(|i| i.captures.len()).sum::<usize>(), 17629);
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
            None if place == "w32" => {
                let k = first.expect(variant);
                assert!(hex(digest) && *digest != item.captures[k], "{variant}");
            }
            None if place == "w32signal" => {
                let k = first.expect(variant);
                assert!(k < item.captures.len() && digest == "SIGSEGV", "{variant}");
            }
            _ => panic!("{variant}: {place}"),
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            "airfrict",
            "berclamp",
            "bergive",
            "berstr",
            "biteheight",
            "biteroll",
            "bossalive",
            "bossany",
            "bosscorpse",
            "bossmap",
            "bossmap",
            "bossnone",
            "bossswap",
            "bossswap",
            "bounce",
            "cacograv",
            "ceil",
            "ceilfloat",
            "clipcheck",
            "clipheights",
            "clipother",
            "cybcap",
            "cybdead",
            "cybdead",
            "cybface",
            "deathexit",
            "deathturn",
            "dropfloat",
            "e1text",
            "floatdist",
            "floatgate",
            "floatgate",
            "floatlow",
            "floatrest",
            "floatret",
            "floatup",
            "gibskull",
            "headface",
            "headfast",
            "headline",
            "headsky",
            "immune",
            "inflt",
            "infset",
            "iterkeep",
            "killfloat",
            "maxrad",
            "maxrad",
            "maxrad",
            "nolook",
            "nolook",
            "nulltgt",
            "pickup",
            "platkeep",
            "platkeep",
            "platkeep",
            "press",
            "retmap",
            "sawthrust",
            "shotfly",
            "slamdmg",
            "slamself",
            "slamself",
            "soonalive",
            "soulgrav",
            "soulnull",
            "soulswp",
            "splitstop",
            "stepfloat",
            "teleflr",
            "telemom",
            "walmomz",
            "zsnap",
        ]
    );
    assert_eq!(
        pins,
        [
            ("SKULLFRE".to_owned(), 678, "stale_blast".to_owned()),
            ("FLTFREE".to_owned(), 1153, "float_freed".to_owned()),
            ("SOULATK".to_owned(), 1025, "attacker_freed".to_owned()),
            ("CHASEFRE".to_owned(), 168, "chase_freed".to_owned()),
            ("CYBFREE".to_owned(), 170, "face_freed".to_owned())
        ]
    );
}

/// With each planted fault of `faults` (fault, variant, item), the port first
/// differs from the genuine engine at the variant's `V` row capture of its item,
/// runs whole, and there equals the variant's DSIM48 capture.
fn faults_caught(faults: &[(crate::floating::Fault, &str, &str)]) {
    let (items, variants, _) = golden();
    for &(fault, name, item) in faults {
        let (_, _, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row of {item}"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let (end, digests, difference) = crate::floating::with_fault(fault, || play(it));
        assert_eq!(end, End::Whole, "{name}: no refusal");
        assert_eq!(difference, Some(k), "{name}: first differing capture");
        assert_eq!(digests[k], *d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// The ten planted faults of the floating items (wire32_goldens.NEW_VARIANTS):
/// P_Move's float branch rising or lowering 8 units (p_enemy.c:302, 304),
/// `MF_INFLOAT` kept after a move (328), a mover put on its floor (332), the
/// float rule lowering within twice the height difference or rising 2 units
/// (p_mobj.c:275, 278), the dropoff test holding floaters (p_map.c:481),
/// friction above the floor (p_mobj.c:204), a killed Cacodemon keeping
/// `MF_NOGRAVITY` (p_inter.c:677) and a teleport keeping the height
/// (p_telept.c:106).
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_floating_faults_are_caught_at_their_variants_captures() {
    use crate::floating::Fault;
    faults_caught(&[
        (Fault::Stepfloat, "stepfloat", "FLTSTEP"),
        (Fault::Inflt, "inflt", "FLTSTEP"),
        (Fault::Ceilfloat, "ceilfloat", "FLTLEDGE"),
        (Fault::Zsnap, "zsnap", "FLTLEDGE"),
        (Fault::Floatdist, "floatdist", "FLTLEDGE"),
        (Fault::Dropfloat, "dropfloat", "FLTLEDGE"),
        (Fault::Floatup, "floatup", "FLTUP"),
        (Fault::Airfrict, "airfrict", "FLTPUSH"),
        (Fault::Teleflr, "teleflr", "FLTTELE"),
    ]);
}

/// `cacograv` (p_inter.c:677, a killed Cacodemon keeps `MF_NOGRAVITY`): no
/// change the original makes, so the DSIM48 reader refuses the capture of its
/// tic (a Cacodemon carries `MF_NOGRAVITY` exactly while shootable), and the
/// bare digests equal the variant's.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_cacograv_fault_is_caught_at_its_variants_capture() {
    use crate::floating::Fault;
    let (items, variants, _) = golden();
    let it = items.iter().find(|i| i.name == "FLTPUSH").expect("FLTPUSH");
    let (_, _, _, k, d) = variants
        .iter()
        .find(|v| v.0 == "cacograv")
        .expect("the cacograv row");
    let k = k.expect("a differing capture");
    let bare = |s: &Simulation| digest(&s.snapshot());
    let (end, digests, difference) =
        crate::floating::with_fault(Fault::Cacograv, || play_with(it, bare));
    assert_eq!(end, End::Whole, "cacograv: no refusal");
    assert_eq!(difference, Some(k), "cacograv: first differing capture");
    assert_eq!(digests[k], *d, "cacograv: the variant's capture");
    let refused = crate::floating::with_fault(Fault::Cacograv, || {
        std::panic::catch_unwind(|| play_with(it, checked))
    });
    let message = refused.expect_err("cacograv: the DSIM48 reader refuses a capture");
    let message = message.downcast_ref::<String>().expect("a panic message");
    assert!(
        message.contains(&format!("the capture of tic {k}: Identity")),
        "cacograv: {message}"
    );
    eprintln!("planted cacograv: FLTPUSH caught at capture {k}");
}

/// The Phase 1 variants of the Cacodemon items (e2_goldens.py): the bite drawn
/// `%8` (p_enemy.c:960), `MT_HEADSHOT` at 15 units a tic on Nightmare
/// (g_game.c:1426) and `P_ZMovement` run for a floater at rest (p_mobj.c:428).
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_cacodemon_faults_are_caught_at_their_variants_captures() {
    use crate::floating::Fault;
    faults_caught(&[
        (Fault::Biteroll, "biteroll", "CACOBITE"),
        (Fault::Headfast, "headfast", "CACOATK"),
        (Fault::Floatrest, "floatrest", "CACOFLR"),
    ]);
}

/// CACOHIGH: a Cacodemon on a ledge 64 high bites the player below
/// (`P_CheckMeleeRange` has no height test, p_enemy.c:173-191; Q-p_enemy-183),
/// and the planted height test (`biteheight`, p_enemy.c:188) is caught at its
/// variant's capture.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_bite_from_above_fault_is_caught_at_its_variants_capture() {
    use crate::floating::Fault;
    faults_caught(&[(Fault::Biteheight, "biteheight", "CACOHIGH")]);
}

/// The `V` row of `variant` on `item`: its first differing capture and digest.
fn variant_row(variant: &str, item: &str) -> (usize, String) {
    let (_, variants, _) = golden();
    let (_, _, _, k, d) = variants
        .iter()
        .find(|v| v.0 == variant && v.1 == item)
        .unwrap_or_else(|| panic!("the {variant} row of {item}"));
    (k.expect("a differing capture"), d.clone())
}

/// With a planted fault, `run` first differs from the genuine engine at the
/// `V` row capture of `variant` on `item` and there equals the variant's
/// DSIM48 capture; its end is returned for the caller to check.
fn caught_with(
    variant: &str,
    item: &str,
    run: impl FnOnce(&Item) -> (End, Vec<String>, Option<usize>),
) -> (usize, End) {
    let (items, _, _) = golden();
    let it = items.iter().find(|i| i.name == item).expect(item);
    let (k, d) = variant_row(variant, item);
    let (end, digests, difference) = run(it);
    assert_eq!(
        difference,
        Some(k),
        "{variant}: {item}: first differing capture"
    );
    assert_eq!(digests[k], d, "{variant}: {item}: the variant's capture");
    eprintln!("planted {variant}: {item} caught at capture {k}, end {end:?}");
    (k, end)
}

/// The planted faults of P_Move's float branch and the float rule's gate:
/// `MF_INFLOAT` not set (p_enemy.c:306), the branch going on to the special
/// lines (307), and the float rule run with `MF_INFLOAT` set (p_mobj.c:268),
/// on FLTSTEP; and the last on FLTKEEP, whose Cacodemon, `MF_INFLOAT` set,
/// then reads its target: caught where it first moves by it, and refused at
/// the tic it reads the freed corpse, as FLTFREE's is.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_float_branch_and_gate_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    faults_caught(&[
        (Fault::Infset, "infset", "FLTSTEP"),
        (Fault::Floatret, "floatret", "FLTSTEP"),
        (Fault::Floatgate, "floatgate", "FLTSTEP"),
    ]);
    let (k, end) = caught_with("floatgate", "FLTKEEP", |it| {
        with_fault(Fault::Floatgate, || play(it))
    });
    assert_eq!(k, 805);
    assert_eq!(
        end,
        End::Tic(1697, SimError::FreedReadOf(FreedReadKind::FloatTarget))
    );
}

/// `A_HeadAttack` without its `A_FaceTarget` (p_enemy.c:957) and `MT_HEADSHOT`
/// crossing a W1 plat line as a monster (p_spec.c:512) on CACOFACE, and a
/// missile exploding against the sky (p_mobj.c:176) on CACOSKY.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_head_attack_and_ball_faults_are_caught_at_their_variants_captures() {
    use crate::floating::Fault;
    faults_caught(&[
        (Fault::Headface, "headface", "CACOFACE"),
        (Fault::Headline, "headline", "CACOFACE"),
        (Fault::Headsky, "headsky", "CACOSKY"),
    ]);
}

/// FLTCRUSH: a crusher presses a hovering Cacodemon below its floor
/// (`P_ThingHeightClip`, p_map.c:543-552) and the port follows it at every
/// capture (the equality test above); with the push down removed (`press`,
/// p_map.c:550, the port's `nopush` fault) it first differs at the variant's
/// capture and there equals it. Its top then stays above its ceiling with its
/// `z` within `FLOATSPEED` of its floor, which the vertical invariant admits
/// for a floater (a Cacodemon crushed on its floor and moved by the float
/// branch, p_enemy.c:298-307), so the run goes on to its end.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_press_fault_is_caught_at_its_variants_capture() {
    let (k, end) = caught_with("press", "FLTCRUSH", |it| {
        crate::lines::with_fault(crate::lines::Fault::Nopush, || play(it))
    });
    assert_eq!(k, 119);
    assert_eq!(end, End::Whole);
}

/// `killfloat` (p_inter.c:675, a killed thing keeps `MF_FLOAT`) on FLTPUSH: no
/// change the original makes, so the DSIM48 reader refuses the capture of its
/// tic (a Cacodemon carries `MF_FLOAT` exactly while shootable), and the bare
/// digests equal the variant's.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_killfloat_fault_is_caught_at_its_variants_capture() {
    use crate::floating::{Fault, with_fault};
    let bare = |s: &Simulation| digest(&s.snapshot());
    let (k, end) = caught_with("killfloat", "FLTPUSH", |it| {
        with_fault(Fault::Killfloat, || play_with(it, bare))
    });
    assert_eq!(end, End::Whole, "killfloat: no refusal");
    let (items, _, _) = golden();
    let it = items.iter().find(|i| i.name == "FLTPUSH").expect("FLTPUSH");
    let refused = with_fault(Fault::Killfloat, || {
        std::panic::catch_unwind(|| play_with(it, checked))
    });
    let message = refused.expect_err("killfloat: the DSIM48 reader refuses a capture");
    let message = message.downcast_ref::<String>().expect("a panic message");
    assert!(
        message.contains(&format!("the capture of tic {k}: Identity")),
        "killfloat: {message}"
    );
}

/// FLTFREE's end in [`EXPECTED`] is the refusal at its `T` row's tic, the
/// first in which its Cacodemon's float rule reads the freed corpse
/// (p_mobj.c:263-273), computed from the genuine engine's dumps; the
/// equality test proves every capture before it equal.
#[test]
fn the_float_rule_refusal_is_at_its_t_row() {
    let (_, _, pins) = golden();
    let (_, tic, fact) = pins
        .iter()
        .find(|p| p.0 == "FLTFREE")
        .expect("FLTFREE's T row");
    assert_eq!(fact, "float_freed");
    let end = &EXPECTED
        .iter()
        .find(|e| e.0 == "FLTFREE")
        .expect("FLTFREE")
        .1;
    assert!(matches!(end, End::Tic(t, _) if t == tic), "{end:?}");
}

/// CHASEFRE's end in [`EXPECTED`] is the refusal by `A_Chase` at its `T` row's
/// tic, the first in which its Baron, in its spawn state with the freed Lost
/// Soul as its target, ends its pain state and enters `A_Chase`, which reads
/// the target's flags (p_enemy.c:704-705), computed from the genuine engine's
/// dumps; the equality test proves every capture before it equal, so the
/// monster held the freed target through the tics before without a refusal.
#[test]
fn the_chase_refusal_is_at_its_t_row() {
    let (_, _, pins) = golden();
    let (_, tic, fact) = pins
        .iter()
        .find(|p| p.0 == "CHASEFRE")
        .expect("CHASEFRE's T row");
    assert_eq!(fact, "chase_freed");
    let end = &EXPECTED
        .iter()
        .find(|e| e.0 == "CHASEFRE")
        .expect("CHASEFRE")
        .1;
    assert!(
        matches!(end, End::Tic(t, SimError::FreedReadOf(FreedReadKind::ChaseTarget)) if t == tic),
        "{end:?}"
    );
}

/// `floatlow` (p_enemy.c:301, the float branch always lowers) on FLTRISE: the
/// Cacodemon pressed below its floor and woken lowers where the original
/// raises it past its ceiling; caught at the variant's capture.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_floatlow_fault_is_caught_at_its_variants_capture() {
    use crate::floating::Fault;
    faults_caught(&[(Fault::Floatlow, "floatlow", "FLTRISE")]);
}

/// `nulltgt` (p_mobj.c:264 without the test of the target pointer) on
/// FLTRISE, whose Cacodemon hovers with a NULL target after a barrel's blast
/// with no source threw it off a ledge: the genuine variant dereferences NULL
/// and dies by `SIGSEGV` before the capture its `V` row names (place
/// `w32signal`); with the port's hook the float rule refuses the tic that
/// would read the missing target, that same session tic, with every capture
/// before it equal to the genuine engine's.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_null_target_fault_stops_at_the_variants_signal() {
    use crate::floating::{Fault, with_fault};
    let (k, signal) = variant_row("nulltgt", "FLTRISE");
    assert_eq!(signal, "SIGSEGV");
    let (items, _, _) = golden();
    let it = items.iter().find(|i| i.name == "FLTRISE").expect("FLTRISE");
    let (end, digests, difference) = with_fault(Fault::Nulltgt, || play(it));
    assert_eq!(
        end,
        End::Tic(k - 1, SimError::Monster(MonsterError::Target))
    );
    assert_eq!((digests.len(), difference), (k, None));
    eprintln!("planted nulltgt: FLTRISE stopped at session tic {}", k - 1);
}

/// The state digest of a capture the DSIM48 reader is not asked to read: a
/// planted fault may build a state the original cannot reach, which the
/// reader refuses.
fn unchecked(s: &Simulation) -> String {
    digest(&s.snapshot())
}

/// The planted faults of the Lost Soul items (wire 32's e2_goldens variants):
/// the slam's roll `P_Random()%7` (p_map.c:277), no spawn state after a slam
/// (284), a slam of shootable things alone (275), `momz` kept when a charge
/// ends without momentum (p_mobj.c:128), no bounce at the floor (292), a
/// positive `momz` kept at the ceiling (331), a hit charging thing keeping its
/// momentum (p_inter.c:795), `S_SKULL_DIE6` looping (info.c:736) and a dead
/// Lost Soul losing `MF_NOGRAVITY` (p_inter.c:677): each caught at its
/// variant's capture, every capture read by the DSIM48 reader but those of
/// `walmomz`, whose Lost Soul keeps a `momz` the reader refuses without
/// `MF_SKULLFLY`, and `soulgrav`, whose dead Lost Soul lacks the
/// `MF_NOGRAVITY` the reader requires.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_lost_soul_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    for (fault, name, item, reader) in [
        (Fault::Slamdmg, "slamdmg", "SKULLPL", true),
        (Fault::Nolook, "nolook", "SKULLPL", true),
        (Fault::Nolook, "nolook", "SKULLPK", true),
        (Fault::Pickup, "pickup", "SKULLPK", true),
        (Fault::Walmomz, "walmomz", "SKULLWAL", false),
        (Fault::Bounce, "bounce", "SKULLFLR", true),
        (Fault::Ceil, "ceil", "SKULLCEI", true),
        (Fault::Shotfly, "shotfly", "SKULLSHT", true),
        (Fault::Soulnull, "soulnull", "SKULLDIE", true),
        (Fault::Soulgrav, "soulgrav", "SKULLDIE", false),
    ] {
        let digest = if reader { checked } else { unchecked };
        let (_, end) = caught_with(name, item, |it| with_fault(fault, || play_with(it, digest)));
        assert_eq!(end, End::Whole, "{name}: no refusal");
    }
}

/// `soulswp` (p_mobj.c:65, every `target` naming a thing removed at `S_NULL`
/// cleared first) on SKULLFRE: caught at its variant's capture, after which
/// the port refuses the session tic that capture starts with the barrel
/// consistency check (reported as `PlayerBodyError::Invariant`): the slammed
/// barrel keeps the threshold its wound gave it with its target swept away, a
/// state the original cannot reach (p_inter.c:904-911; no barrel runs
/// `A_Chase`). Its captures are not read by the DSIM48 reader, which refuses
/// that state.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_target_sweep_fault_is_caught_at_its_variants_capture() {
    use crate::floating::{Fault, with_fault};
    let (_, end) = caught_with("soulswp", "SKULLFRE", |it| {
        with_fault(Fault::Soulswp, || play_with(it, unchecked))
    });
    assert_eq!(
        end,
        End::Tic(411, SimError::PlayerBody(PlayerBodyError::Invariant))
    );
}

/// The planted faults of the five Lost Soul items of `wire32_wad.py` and of
/// SOULCLIP: `P_XYMovement`'s loop ended at a blocked try (p_mobj.c:189,
/// SOULSPL), a thrust for the chainsaw (p_inter.c:810, SOULSAW), the
/// horizontal momenta kept by a teleport (p_telept.c:125, SOULTELE), a dead
/// Lost Soul not crunched to giblets (p_map.c:1269, SOULGIB), no turn of the
/// dead player toward his attacker (p_user.c:200, SOULATK, which then never
/// reads the freed soul) and the clip's position check with `MF_SKULLFLY`
/// masked (p_map.c:536, SOULCLIP), and of SOULNEST: the W1 plat line its nested
/// chase step crosses inside the clip kept (p_spec.c:582), the clip storing the
/// soul's own sector's heights after its slam (p_map.c:536-539) and the
/// iterator reading each `bnext` before the call (p_maputl.c:529-534), and of
/// SOULWAKE and SOULWCLP: the slam's epilogue run on the soul where the
/// damage left the woken Demon `tmthing` (p_map.c:279-284, both items), and
/// the clip keeping the soul's own sector's heights where the Demon's chase
/// step was the last check (p_map.c:536-539, SOULWCLP): each caught at its
/// variant's capture, every capture read by the DSIM48 reader, and each item
/// then runs whole.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_soul_item_faults_are_caught_at_their_variants_captures() {
    use crate::floating::Fault;
    faults_caught(&[
        (Fault::Splitstop, "splitstop", "SOULSPL"),
        (Fault::Sawthrust, "sawthrust", "SOULSAW"),
        (Fault::Telemom, "telemom", "SOULTELE"),
        (Fault::Gibskull, "gibskull", "SOULGIB"),
        (Fault::Deathturn, "deathturn", "SOULATK"),
        (Fault::Clipcheck, "clipcheck", "SOULCLIP"),
        (Fault::Platkeep, "platkeep", "SOULNEST"),
        (Fault::Clipheights, "clipheights", "SOULNEST"),
        (Fault::Iterkeep, "iterkeep", "SOULNEST"),
        (Fault::Slamself, "slamself", "SOULWAKE"),
        (Fault::Slamself, "slamself", "SOULWCLP"),
        (Fault::Clipother, "clipother", "SOULWCLP"),
    ]);
}

/// The line clears of a monster woken outside its own turn, applied when the
/// players phase or the missile's turn ends: left out, the W1 plat line that
/// WAKEHIT's Baron (woken by the pistol) and WAKEROCK's (woken by a rocket)
/// cross keeps its special, as in the genuine engine with p_spec.c:582's clear
/// removed (`platkeep`), caught at the crossing; the clear itself kept
/// (`platkeep`'s own hook) is caught there too.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_wake_clear_faults_are_caught_at_their_variants_captures() {
    use crate::floating::Fault;
    faults_caught(&[
        (Fault::PhaseClearsUnstaged, "platkeep", "WAKEHIT"),
        (Fault::MissileClearsUnstaged, "platkeep", "WAKEROCK"),
        (Fault::Platkeep, "platkeep", "WAKEHIT"),
        (Fault::Platkeep, "platkeep", "WAKEROCK"),
    ]);
}

/// The planted faults of the Cyberdemon: `MAXRADIUS` 40 (p_local.h:51, the
/// port's thing search and sector block boxes) on CYBEDGE, CYBBOX and
/// CYBSTOMP, where the player walks into its box, a floor rises under its edge
/// unclipped and a teleport lands in its box without a telefrag;
/// `A_CyberAttack` without its `A_FaceTarget` (p_enemy.c:974) and returning
/// for a dead target (971) on CYBVOLL; and the Phase 1 variants of CYBATK and
/// CYBRANGE, the Cyberdemon hurt by the blast (p_map.c:1175-1176) and its
/// missile distance capped at 100 (p_enemy.c:249-250). Each is caught at its
/// variant's capture, every capture read by the DSIM48 reader, and the item
/// then runs whole. On CYBFREE `cybdead` is caught where the volley stops at
/// the dying Lost Soul, and the run is then refused at the `T` row's tic, where
/// `A_CyberAttack` reads the freed soul before any test of its health.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_cyberdemon_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    faults_caught(&[
        (Fault::Maxradius, "maxrad", "CYBEDGE"),
        (Fault::Maxradius, "maxrad", "CYBBOX"),
        (Fault::Maxradius, "maxrad", "CYBSTOMP"),
        (Fault::Cybface, "cybface", "CYBVOLL"),
        (Fault::Cybdead, "cybdead", "CYBVOLL"),
        (Fault::Immune, "immune", "CYBATK"),
        (Fault::Cybcap, "cybcap", "CYBRANGE"),
    ]);
    let (k, end) = caught_with("cybdead", "CYBFREE", |it| {
        with_fault(Fault::Cybdead, || play(it))
    });
    assert_eq!(k, 147);
    assert_eq!(
        end,
        End::Tic(170, SimError::FreedReadOf(FreedReadKind::FaceTarget))
    );
}

/// CYBFREE's end in [`EXPECTED`] is the refusal at its `T` row's tic, the
/// first in which its Cyberdemon, the Lost Soul it killed freed, ends a state
/// whose next state's `A_CyberAttack` tests only the pointer and turns toward
/// it (p_enemy.c:971-974, reading the target at 789-792), computed from the
/// genuine engine's dumps; the equality test proves every capture before it
/// equal, so the volley held the freed target through the tics before
/// without a refusal.
#[test]
fn the_cyberdemons_face_refusal_is_at_its_t_row() {
    let (_, _, pins) = golden();
    let (_, tic, fact) = pins
        .iter()
        .find(|p| p.0 == "CYBFREE")
        .expect("CYBFREE's T row");
    assert_eq!(fact, "face_freed");
    let end = &EXPECTED
        .iter()
        .find(|e| e.0 == "CYBFREE")
        .expect("CYBFREE")
        .1;
    assert!(
        matches!(end, End::Tic(t, SimError::FreedReadOf(FreedReadKind::FaceTarget)) if t == tic),
        "{end:?}"
    );
}

/// The planted faults of `A_BossDeath` (wire32_goldens.NEW_VARIANTS and the
/// Phase 1 variants of e2_goldens): episode 2's rule naming the Baron
/// (p_enemy.c:1641) on BOSSE2M8 and, in retail, BOSSRET (`retmap`); the first switch reading the other episode
/// (1627) on CYBE1M8 and BOSSE1M8; the thinker walk counting a dead boss
/// (1700) on BOSSTWO; and a player's death cancelling an exit requested
/// earlier in the tic (p_inter.c:706) on BOSSLATE. Each is caught at its
/// variant's capture and the item then runs whole. The faults that make an
/// exit the original does not make (the Baron as episode 2's boss on BARONM8,
/// the map test skipped on BOSSE2M7, no live player needed on BOSSDEAD and
/// BOSSSOON, the walk finding no other boss on BOSSTWO) are caught at the capture after the exit tic, and the next
/// tic is refused with `LevelExited`, as the genuine variant stops there.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_boss_death_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    faults_caught(&[
        (Fault::Bossmap, "bossmap", "BOSSE2M8"),
        (Fault::Bossmap, "retmap", "BOSSRET"),
        (Fault::Bossswap, "bossswap", "CYBE1M8"),
        (Fault::Bossswap, "bossswap", "BOSSE1M8"),
        (Fault::Bosscorpse, "bosscorpse", "BOSSTWO"),
        (Fault::Deathexit, "deathexit", "BOSSLATE"),
    ]);
    for (fault, variant, item) in [
        (Fault::Bossmap, "bossmap", "BARONM8"),
        (Fault::Bossany, "bossany", "BOSSE2M7"),
        (Fault::Bossalive, "bossalive", "BOSSDEAD"),
        (Fault::Bossalive, "soonalive", "BOSSSOON"),
        (Fault::Bossnone, "bossnone", "BOSSTWO"),
    ] {
        let (k, end) = caught_with(variant, item, |it| with_fault(fault, || play(it)));
        assert_eq!(end, End::Tic(k, SimError::LevelExited), "{variant}: {item}");
    }
}

/// Each boss item's `A_BossDeath` outcomes in call order (DSIM48 sub-tag 17)
/// and its exit, from the C: BOSSE2M8's, BOSSRET's and BOSSLATE's Cyberdemon
/// exits (p_enemy.c:1636-1643, 1755), BOSSLATE's player killed later in the
/// same tic by his rocket; BOSSTWO's first Cyberdemon finds the second alive
/// (1692-1705) and the second exits; BOSSE2M7 is not map 8 (1638); BARONM8's
/// Baron is not episode 2's boss (1641) and CYBE1M8's Cyberdemon not episode
/// 1's (1634); BOSSDEAD's and BOSSSOON's player is dead (1682-1688); BOSSE1M8's
/// Baron lowers the tag-666 floor (1729-1734). An exit is recorded before the
/// outcome in the same tic, ends the level at the last capture
/// (`LevelFinish::exit`, `G_ExitLevel`, g_game.c:1002-1006) and refuses the
/// next tic; no other item has an exit.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_boss_items_outcomes_and_exits_follow_the_episode() {
    let (items, _, _) = golden();
    let none = TicCommand::default();
    for (name, outcomes, exit_dead) in [
        ("BOSSE2M8", &[5][..], Some(false)),
        ("BOSSE2M7", &[0], None),
        ("BARONM8", &[4], None),
        ("BOSSDEAD", &[1], None),
        ("BOSSLATE", &[5], Some(true)),
        ("BOSSSOON", &[1], None),
        ("BOSSTWO", &[2, 5], Some(false)),
        ("BOSSRET", &[5], Some(false)),
        ("CYBE1M8", &[4], None),
        ("BOSSE1M8", &[3], None),
    ] {
        let item = items.iter().find(|i| i.name == name).expect(name);
        let (s, commands) = level(item);
        let mut s = s.expect(name);
        let mut seen = Vec::new();
        for c in commands.iter().take(item.captures.len() - 1) {
            s.advance([*c, none, none, none]).expect(name);
            let mut exit = false;
            for e in s.events() {
                match e {
                    Event::Mover(MoverEvent::Exit { secret }) => {
                        assert!(!secret, "{name}");
                        exit = true;
                    }
                    Event::Mover(MoverEvent::BossDeath { outcome, .. }) => {
                        assert_eq!(exit, *outcome == 5, "{name}: the exit first");
                        seen.push(*outcome);
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(seen, outcomes, "{name}");
        let finish = s.level_finish().expect(name);
        assert_eq!(finish.map, item.map, "{name}");
        match exit_dead {
            Some(dead) => {
                assert_eq!(finish.exit, Some(LevelExit::Normal), "{name}");
                assert_eq!(finish.player_dead, dead, "{name}");
                let next = commands.get(item.captures.len() - 1).copied();
                assert_eq!(
                    s.advance([next.unwrap_or(none), none, none, none]),
                    Err(SimError::LevelExited),
                    "{name}"
                );
            }
            None => assert_eq!(finish.exit, None, "{name}"),
        }
    }
}

/// The planted faults of BERFULL's berserk packs taken at full health
/// (p_inter.c:229-242, 319-323): the pack left when `P_GiveBody` gives nothing
/// (`bergive`, 321), a second pack keeping the running strength counter
/// (`berstr`, 322) and health above 100 cut to 100 (`berclamp`, 233). Each is
/// caught at its variant's capture (the first pack's, the second's and the
/// third's) and the item then runs whole. The captures of `berstr` and
/// `berclamp` are not given to the DSIM48 reader: their pickup records give
/// the strength counter a value other than 1 (p_inter.c:322) and heal a
/// player at 100 health (233), which the reader refuses.
#[test]
#[ignore = "needs WIRE32_INPUTS from tools/reference/e2_wad.py and wire32_wad.py --out DIR"]
fn the_berserk_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    faults_caught(&[(Fault::Bergive, "bergive", "BERFULL")]);
    for (fault, name) in [(Fault::Berstr, "berstr"), (Fault::Berclamp, "berclamp")] {
        let (_, end) = caught_with(name, "BERFULL", |it| {
            with_fault(fault, || play_with(it, unchecked))
        });
        assert_eq!(end, End::Whole, "{name}: no refusal");
    }
}
