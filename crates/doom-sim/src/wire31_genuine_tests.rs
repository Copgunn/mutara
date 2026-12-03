//! Wire 31 (`PlayerMonstersEpisode2V2`, DSIM47) against the genuine engine on the
//! 13 items of `tools/reference/wire31_goldens.py`: PLASFIRE, PLASOUT, PLASKEY,
//! CELLS2, CELLS4, CELLS0, KEYSKULL, KEYBOTH, INVUL, BERSERK, HANGING, HANGDOOR
//! and DEADSOUL (M7a investigation §8.2, the e2 runner's items), then step 2's
//! PLASDRY, PLASDRYR and PLASPACK, step 3's KEYLOCK and KEYRED, step 4's
//! BERTOGL, BERMID, BERMIDR, INVHIT and BERDIE, step 5's decoration items and
//! step 7's blocked plats P20B, P20R and P22B and the review fixes' PLASDIE (a death
//! with the plasma rifle ready; `tools/reference/wire31_wad.py`). The goldens,
//! `tests/reference/wire31_state.txt`, come from the genuine Episode 2 runner
//! (strict build; its dump sets are those pinned in
//! `tests/reference/e2_genuine.txt`) and the independent DSIM47 encoder
//! `tools/reference/level_snapshot_wire31.py`; no Rust output feeds them.
//!
//! **Inputs.** The items' WADs and demos are generated, not committed: the
//! comparisons read them from the directory `WIRE31_INPUTS` names, written by
//! `python3 tools/reference/e2_wad.py --out DIR` and `wire31_wad.py --out DIR`
//! (digests in `tests/reference/e2_inputs.txt` and `wire31_inputs.txt`), and
//! are `#[ignore]`d without it. WAD paths
//! starting `tests/` are the repository's.
//!
//! **The episode, the tic convention and the digest** are `wire30_genuine_tests`'
//! over DSIM47: each item loads `E2M<map>` of its first WAD with the map number
//! and reads its demo with the wire-29 reader after the episode byte (2) is set
//! to 1; capture `j` is the state after `j` session tics; the digest is
//! `wire29_state.txt`'s, and every capture the port takes must be read by
//! `Diagnostic::decode_episode2_v2`.
//!
//! **This step.** Step 2 built the cells and the plasma rifle, step 3 the skull
//! keys, step 4 invulnerability and berserk, step 5 the 27 decorations: every
//! item runs whole and equals the genuine engine at every capture, and each
//! variant's fault that shows in the state, planted in the port (`lines::Fault`,
//! test builds only), is caught at the variant's capture (`keybox` differs in
//! the frames only: presentation, step 6). [`EXPECTED`] pins each item's end.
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
    map: u8,
    skill: Skill,
    run_captures: usize,
    wads: Vec<String>,
    captures: Vec<String>,
}
/// A `V` row: variant, item, e2 place, first differing DSIM47 capture, digest.
type Variant = (String, String, String, Option<usize>, String);

const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];
fn golden() -> (Vec<Item>, Vec<Variant>) {
    let text = std::fs::read_to_string(repo("tests/reference/wire31_state.txt")).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-WIRE31-STATE-v1"));
    let (mut items, mut variants) = (Vec::<Item>::new(), Vec::new());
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
                map: f[3].parse().expect(line),
                skill: SKILLS[f[4].parse::<usize>().expect(line)],
                run_captures: f[6].parse().expect(line),
                wads: f[9].split(';').map(str::to_owned).collect(),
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
            "T" => {}
            _ => panic!("row {line}"),
        }
    }
    (items, variants)
}

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(
            std::env::var_os("WIRE31_INPUTS")
                .expect("WIRE31_INPUTS: run e2_wad.py and wire31_wad.py --out DIR"),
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
    load(item, 31, item.map, LevelStart::NewGame, 0)
}
/// [`level`] under `wire` (29, 30 or 31), loading `E2M<map>` of the item's first
/// WAD with `start` at `gametic`.
fn load(
    item: &Item,
    wire: u8,
    map: u8,
    start: LevelStart,
    gametic: u64,
) -> (Result<Simulation, LevelStartError>, Vec<TicCommand>) {
    let mut lmp = input(&format!("{}.lmp", item.name));
    assert_eq!(
        (lmp[2], lmp[3]),
        (2, item.map),
        "{}: episode 2, the map",
        item.name
    );
    assert_ne!(map, 8, "A_BossDeath reads the episode on map 8");
    lmp[2] = 1;
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, item.map).expect("a wire-29 demo");
    assert_eq!(SKILLS.get(usize::from(h.skill)), Some(&item.skill));
    let bytes = input(&item.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let m = doom_map::Map::from_wad(&wad, &format!("E2M{map}"), doom_map::MapLimits::default())
        .expect("map");
    let (ctx, t) = (MapContextOptions::default(), textures(&item.wads));
    let (skill, params) = (item.skill, h.parameters);
    let s = match wire {
        29 => Simulation::original_player_episode1_v7_level_at(
            m, map, skill, params, ctx, start, gametic,
        ),
        30 => Simulation::original_player_episode2_v1_level_at(
            m, map, skill, params, t, item.mode, ctx, start, gametic,
        ),
        _ => Simulation::original_player_episode2_v2_level_at(
            m, map, skill, params, t, item.mode, ctx, start, gametic,
        ),
    };
    (s, d.commands)
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}
/// The state digest of a DSIM47 capture, which the DSIM47 reader must read.
fn checked(s: &Simulation) -> String {
    let snap = s.snapshot();
    assert_eq!(snap.version(), 47, "a wire 31 capture");
    if let Err(e) =
        Diagnostic::decode_episode2_v2(&snap.canonical_bytes(), DiagnosticLimits::default())
    {
        panic!(
            "the DSIM47 reader refuses the capture of tic {}: {e:?}",
            s.tic()
        );
    }
    digest(&snap)
}
/// The state digest of a DSIM47 capture (the golden's `#state` rule).
fn digest(snap: &Snapshot) -> String {
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(47_u32.to_le_bytes());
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
/// [`play`] with the digest `take` (the reader-checked [`checked`], or the bare
/// digest for a planted fault whose state the reader refuses).
fn play_with(item: &Item, take: fn(&Simulation) -> String) -> (End, Vec<String>, Option<usize>) {
    let checked = take;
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

/// A [`MapScaleError::PlatBlocked`] refusal at session tic `tic`.
const fn blocked(tic: usize) -> End {
    End::Tic(tic, SimError::MapScale(MapScaleError::PlatBlocked))
}
/// Each item's end: every item runs whole but the blocked plats 20 and 22,
/// refused at the first read of their never-written `low` (decision J14,
/// p_plats.c:109): P20B and P22B the tic after the blocked step, P20R the tic
/// its 87 restarts it after an 89 parked it.
const EXPECTED: [(&str, End); 35] = [
    ("PLASFIRE", End::Whole),
    ("PLASOUT", End::Whole),
    ("PLASKEY", End::Whole),
    ("CELLS2", End::Whole),
    ("CELLS4", End::Whole),
    ("CELLS0", End::Whole),
    ("KEYSKULL", End::Whole),
    ("KEYBOTH", End::Whole),
    ("INVUL", End::Whole),
    ("BERSERK", End::Whole),
    ("HANGING", End::Whole),
    ("HANGDOOR", End::Whole),
    ("DEADSOUL", End::Whole),
    ("PLASDRY", End::Whole),
    ("PLASDRYR", End::Whole),
    ("PLASPACK", End::Whole),
    ("KEYLOCK", End::Whole),
    ("KEYRED", End::Whole),
    ("BERTOGL", End::Whole),
    ("BERMID", End::Whole),
    ("BERMIDR", End::Whole),
    ("INVHIT", End::Whole),
    ("BERDIE", End::Whole),
    ("HANGFALL", End::Whole),
    ("HANGLOW", End::Whole),
    ("HANGCRSH", End::Whole),
    ("HANGSHOT", End::Whole),
    ("TELEHANG", End::Whole),
    ("ALL27", End::Whole),
    ("P20B", blocked(47)),
    ("P20R", blocked(76)),
    ("P22B", blocked(58)),
    ("PLASDIE", End::Whole),
    ("VISDIE", End::Whole),
    ("CHGDIE", End::Whole),
];

/// Every item equals the genuine engine at every capture up to its end at this
/// step; each refusal keeps the state before it.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn wire_31_equals_the_genuine_engine_up_to_each_items_end() {
    let (items, _) = golden();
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
    eprintln!("wire 31: {compared} captures compared");
    assert!(wrong.is_empty(), "items off their expected end: {wrong:?}");
}

/// The golden's shape, without the inputs: the items in [`EXPECTED`]'s order, a
/// digest per run capture, and the 32 `V` rows, each capture variant first
/// differing at its e2 capture (a `w31` variant of steps 2 to 4 at some capture) with
/// a digest unlike the golden's there, and `keybox` (a status-bar frame,
/// st_stuff.c) equal at every capture.
#[test]
fn the_wire_31_golden_lists_the_items_and_the_variants() {
    let (items, variants) = golden();
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, EXPECTED.map(|e| e.0));
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    for item in &items {
        assert_eq!(item.captures.len(), item.run_captures, "{}", item.name);
        assert!(item.captures.iter().all(|d| hex(d)), "{}", item.name);
    }
    assert_eq!(items.iter().map(|i| i.captures.len()).sum::<usize>(), 8801);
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
            Some(("frames", _)) => assert_eq!((first, digest.as_str()), (&None, "-"), "{variant}"),
            None if place == "w31" => {
                let k = first.expect(variant);
                assert!(hex(digest) && *digest != item.captures[k], "{variant}");
            }
            _ => panic!("{variant}: {place}"),
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            "babydbl",
            "berfist",
            "berfist",
            "bermid",
            "bermid",
            "berserkx",
            "cellclip",
            "celldbl",
            "cellsw",
            "chgdown",
            "deadcmap",
            "deadmap",
            "deadstr",
            "gaveammo",
            "hangfloor",
            "heldskull",
            "heldskull",
            "inv1000",
            "invblink",
            "invthrust",
            "key6",
            "keybox",
            "meat2h",
            "misspass",
            "nodown",
            "nopush",
            "nopush",
            "packcell",
            "plasdmg",
            "plasdown",
            "plasfirst",
            "plasflash",
            "plat20up",
            "plat20up",
            "plat20up",
            "skull27",
            "skull28",
            "skull28",
            "skulldoor",
            "solidpass",
            "solidpass",
            "soulnull",
            "spawnceil",
            "spawnfit",
            "strtoggle",
            "twitch",
            "zbelow",
            "zbelow",
        ]
    );
}

/// With each planted fault of `faults` (fault, variant, item), the port first
/// differs from the genuine engine at the variant's `V` row capture of its item,
/// runs whole, and there equals the variant's DSIM47 capture.
fn faults_caught(faults: &[(crate::lines::Fault, &str, &str)]) {
    let (items, variants) = golden();
    for &(fault, name, item) in faults {
        let (_, _, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row of {item}"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let (end, digests, difference) = crate::lines::with_fault(fault, || play(it));
        assert_eq!(end, End::Whole, "{name}: no refusal");
        assert_eq!(difference, Some(k), "{name}: first differing capture");
        assert_eq!(digests[k], *d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// The Phase 1 variants of the decorations (`e2_goldens.py`): `spawnceil`
/// (p_mobj.c:779-780, `MF_SPAWNCEILING` ignored at spawn), `hangfloor` (p_map.c:542,
/// every thing put on its floor by `P_ThingHeightClip`) and `soulnull`
/// (info.c:736, the dead Lost Soul never removed). `soulnull`'s loop from
/// `S_SKULL_DIE6` to itself is no change the original makes: the DSIM47 reader
/// refuses the capture of its tic, and the bare digests equal the variant's.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_decoration_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Spawnceil, "spawnceil", "HANGING"),
        (Fault::Hangfloor, "hangfloor", "HANGDOOR"),
    ]);
    let (items, variants) = golden();
    let it = items
        .iter()
        .find(|i| i.name == "DEADSOUL")
        .expect("DEADSOUL");
    let (_, _, _, k, d) = variants
        .iter()
        .find(|v| v.0 == "soulnull")
        .expect("the soulnull row");
    let k = k.expect("a differing capture");
    let bare = |s: &Simulation| digest(&s.snapshot());
    let (end, digests, difference) =
        crate::lines::with_fault(Fault::Soulnull, || play_with(it, bare));
    assert_eq!(end, End::Whole, "soulnull: no refusal");
    assert_eq!(difference, Some(k), "soulnull: first differing capture");
    assert_eq!(digests[k], *d, "soulnull: the variant's capture");
    let refused = crate::lines::with_fault(Fault::Soulnull, || {
        std::panic::catch_unwind(|| play_with(it, checked))
    });
    let message = refused.expect_err("soulnull: the DSIM47 reader refuses a capture");
    let message = message.downcast_ref::<String>().expect("a panic message");
    assert!(
        message.contains(&format!("the capture of tic {k}: Identity")),
        "soulnull: {message}"
    );
    eprintln!("planted soulnull: DEADSOUL caught at capture {k}");
}

/// Step 5's variants of the decorations (`wire31_goldens.NEW_VARIANTS`):
/// `zbelow` (p_mobj.c:428, `P_ZMovement` never run below the floor), `nopush`
/// (p_map.c:550, no push under a lowered ceiling), `spawnfit` (p_mobj.c:525, a
/// ceiling spawn kept above the floor), `misspass` (p_map.c:319, missiles pass
/// unshootable things), `solidpass` (p_map.c:342, movers pass solid things) and
/// `twitch` (info.c:1025, `S_BLOODYTWITCH2` 14 tics). `nopush` leaves a body's
/// top above its ceiling off the floor, a state the original never shows: the
/// port equals the variant at its capture, then V′ refuses that tic.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_hanging_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    let (items, variants) = golden();
    for item in ["HANGFALL", "HANGCRSH"] {
        let it = items.iter().find(|i| i.name == item).expect(item);
        let (_, _, _, k, d) = variants
            .iter()
            .find(|v| v.0 == "nopush" && v.1 == item)
            .expect("the nopush row");
        let k = k.expect("a differing capture");
        let bare = |s: &Simulation| digest(&s.snapshot());
        let (end, digests, difference) =
            crate::lines::with_fault(Fault::Nopush, || play_with(it, bare));
        assert_eq!(
            end,
            End::Tic(k, MapScaleError::Vertical.into()),
            "nopush: {item}"
        );
        assert_eq!(
            difference,
            Some(k),
            "nopush: {item}: first differing capture"
        );
        assert_eq!(digests[k], *d, "nopush: {item}: the variant's capture");
        eprintln!("planted nopush: {item} caught at capture {k}, then refused");
    }
    faults_caught(&[
        (Fault::Zbelow, "zbelow", "HANGFALL"),
        (Fault::Zbelow, "zbelow", "HANGCRSH"),
        (Fault::Spawnfit, "spawnfit", "HANGLOW"),
        (Fault::Misspass, "misspass", "HANGSHOT"),
        (Fault::Solidpass, "solidpass", "HANGSHOT"),
        (Fault::Solidpass, "solidpass", "TELEHANG"),
        (Fault::Twitch, "twitch", "ALL27"),
    ]);
}

/// The Phase 1 variants of the plasma rifle and the cells (`e2_goldens.py`):
/// `plasflash` (p_pspr.c:586, no flash draw), `plasdmg` (info.c:2012, damage 4),
/// `plasfirst` (p_pspr.c:187, `P_CheckAmmo` never chooses the rifle), `key6`
/// (p_user.c:314, key 6 ignored), `cellclip` (p_inter.c:59, a cell clip of 10),
/// `celldbl` (p_inter.c:96, Nightmare not doubling) and `babydbl` (p_inter.c:95,
/// skill 0 not doubling).
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_plasma_and_cell_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Plasflash, "plasflash", "PLASFIRE"),
        (Fault::Plasdmg, "plasdmg", "PLASFIRE"),
        (Fault::Plasfirst, "plasfirst", "PLASOUT"),
        (Fault::Key6, "key6", "PLASKEY"),
        (Fault::Cellclip, "cellclip", "CELLS2"),
        (Fault::Celldbl, "celldbl", "CELLS4"),
        (Fault::Babydbl, "babydbl", "CELLS0"),
    ]);
}

/// Step 2's variants on PLASDRY (`wire31_goldens.py`): `nodown` (p_pspr.c:235,
/// `P_CheckAmmo` without the down state: the dry rifle is not lowered at once),
/// `cellsw` (p_inter.c:142, the cell switch from the fist only: no switch to the
/// rifle on the cell picked up with the pistol ready) and `gaveammo`
/// (p_inter.c:219, a rifle already owned refused although it gave cells: the
/// second rifle stays on the floor and gives no switch); and `packcell` on
/// PLASPACK (p_inter.c:597, the backpack gives no cells: no switch to the rifle).
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_dry_rifle_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Nodown, "nodown", "PLASDRY"),
        (Fault::Cellsw, "cellsw", "PLASDRY"),
        (Fault::Gaveammo, "gaveammo", "PLASDRY"),
        (Fault::Packcell, "packcell", "PLASPACK"),
    ]);
}

/// Step 3's skull-key variants (`e2_goldens.py`, `wire31_goldens.py`): `skulldoor`
/// on KEYSKULL (p_doors.c:376, the blue lock tests the card twice: the skull
/// does not open the DR 26 door), `skull27` on KEYLOCK (p_doors.c:390, the
/// yellow lock likewise), `skull28` on KEYLOCK and KEYRED (p_doors.c:403, the red
/// lock likewise: DR 28 and D1 33) and `heldskull` on both (p_inter.c:446, 462: a
/// blue or red skull already held assigns its message). KEYBOTH's `keybox`
/// (st_stuff.c:957) differs in the frames only and is step 6's.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_skull_key_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Skulldoor, "skulldoor", "KEYSKULL"),
        (Fault::Skull27, "skull27", "KEYLOCK"),
        (Fault::Skull28, "skull28", "KEYLOCK"),
        (Fault::Skull28, "skull28", "KEYRED"),
        (Fault::Heldskull, "heldskull", "KEYLOCK"),
        (Fault::Heldskull, "heldskull", "KEYRED"),
    ]);
}

/// Step 4's variants: the Phase 1 three (`e2_goldens.py`) `berserkx` on BERSERK
/// (p_pspr.c:479, the punch x2), `inv1000` on INVUL (p_inter.c:847, damage
/// ignored below 1 only) and `invblink` on INVUL (p_user.c:365, the blink from
/// `4*16`); and `wire31_goldens.py`'s `strtoggle` on BERTOGL (p_user.c:293, key
/// 1 ignores strength), `berfist` on BERMID and BERMIDR (p_inter.c:499, the fist
/// made pending though ready), `bermid` on both (the same line, a change under
/// way left alone), `invthrust` on INVHIT (p_inter.c:806, no thrust for an
/// invulnerable player), `deadstr` and `deadmap` on BERDIE (p_user.c:187,
/// strength counting and the colour map cleared while dead), `deadcmap` on VISDIE
/// (the colour map of a dead think, p_user.c:371-381). `deadmap`'s dead
/// player with an unlit map and a lit visor is no state the original reaches
/// (p_user.c:258-262): the DSIM47 reader refuses it at the variant's capture;
/// nor is `inv1000`'s player killed through invulnerability (p_inter.c:847-852):
/// refused at its death, capture 161; nor `invblink`'s inverse map at a count of
/// 65 to 128 with bit 3 clear (p_user.c:363-370), refused at the variant's
/// capture by the reader's own rule (review 2, finding 8).
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_power_faults_are_caught_at_their_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Strtoggle, "strtoggle", "BERTOGL"),
        (Fault::Berfist, "berfist", "BERMID"),
        (Fault::Berfist, "berfist", "BERMIDR"),
        (Fault::Bermid, "bermid", "BERMID"),
        (Fault::Bermid, "bermid", "BERMIDR"),
        (Fault::Invthrust, "invthrust", "INVHIT"),
        (Fault::Deadstr, "deadstr", "BERDIE"),
        (Fault::Deadcmap, "deadcmap", "VISDIE"),
    ]);
    // `berserkx`'s punch of 4 to 40 by 4 is no damage the original deals (2 to
    // 20 by 2, or x10 with strength): the DSIM47 reader refuses its first shot
    // with strength, and the bare digests equal the variant's at its capture.
    let (items, variants) = golden();
    for (fault, name, item, at) in [
        (Fault::Berserkx, "berserkx", "BERSERK", None),
        (Fault::Inv1000, "inv1000", "INVUL", Some(161)),
        (Fault::Deadmap, "deadmap", "BERDIE", Some(0)),
        (Fault::Invblink, "invblink", "INVUL", Some(0)),
    ] {
        let it = items.iter().find(|i| i.name == item).expect(item);
        let (_, _, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name)
            .expect("the variant's row");
        let k = k.expect("a differing capture");
        let bare = |s: &Simulation| digest(&s.snapshot());
        let (end, digests, difference) = crate::lines::with_fault(fault, || play_with(it, bare));
        assert_eq!(end, End::Whole, "{name}: no refusal");
        assert_eq!(difference, Some(k), "{name}: first differing capture");
        assert_eq!(digests[k], *d, "{name}: the variant's capture");
        let refused = crate::lines::with_fault(fault, || {
            std::panic::catch_unwind(|| play_with(it, checked))
        });
        let message = refused.expect_err("the DSIM47 reader refuses a capture");
        let message = message.downcast_ref::<String>().expect("a panic message");
        let at = at.map(|t| if t == 0 { k } else { t });
        assert!(
            at.is_none_or(|t| message.contains(&format!("the capture of tic {t}: Identity"))),
            "{name}: {message}"
        );
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// PLASDIE (review fix): `P_KillMobj` calls `P_DropWeapon` (p_inter.c:707),
/// which sets `weaponinfo[readyweapon].downstate` (p_pspr.c:265-270),
/// `S_PLASMADOWN` for the rifle (d_items.c:98). At the death capture, equal to
/// the genuine one and read by the DSIM47 reader, the `Died` event names the
/// psprite's state; with the old value planted (`diedrifle`) it does not, and the
/// reader refuses that capture (ruling 3 of 2026-12-02). With
/// the variant `plasdown` planted (the pistol's downstate) the port's weapon
/// definition check refuses the tic of the variant's first differing capture,
/// every capture before it equal.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_rifle_death_event_names_the_genuine_psprite_state() {
    use crate::identity::OriginalState;
    let (items, _) = golden();
    let it = items.iter().find(|i| i.name == "PLASDIE").expect("PLASDIE");
    let died = || {
        let (s, commands) = level(it);
        let mut s = s.expect("PLASDIE loads");
        for (tic, c) in commands.iter().enumerate() {
            let none = TicCommand::default();
            s.advance([*c, none, none, none]).expect("a PLASDIE tic");
            let down = s.events().iter().find_map(|e| match e {
                Event::PlayerBody(PlayerBodyEvent::Died { weapon_down, .. }) => Some(*weapon_down),
                _ => None,
            });
            let Some(down) = down else {
                assert_eq!(checked(&s), it.captures[tic + 1], "capture {}", tic + 1);
                continue;
            };
            let snap = s.snapshot();
            assert_eq!(digest(&snap), it.captures[tic + 1], "capture {}", tic + 1);
            let state = snap
                .fields()
                .find(|f| f.path() == "original_player.0.weapons.psprite.0.state")
                .map(|f| u16::from_le_bytes(f.value().try_into().unwrap()));
            let read = Diagnostic::decode_episode2_v2(
                &snap.canonical_bytes(),
                DiagnosticLimits::default(),
            )
            .err();
            return (tic + 1, down, state, read);
        }
        panic!("PLASDIE: no death");
    };
    let plasma = Some(OriginalState::S_PLASMADOWN.ordinal());
    assert_eq!(died(), (161, OriginalState::S_PLASMADOWN, plasma, None));
    let (_, down, state, read) = crate::lines::with_fault(crate::lines::Fault::Diedrifle, died);
    assert_ne!(
        Some(down.ordinal()),
        state,
        "diedrifle: the old event value"
    );
    // Ruling 3 of 2026-12-02: the DSIM47 reader refuses that event at the death capture.
    assert_eq!(read, Some(DiagnosticError::Identity), "diedrifle: read");
    let (_, variants) = golden();
    let k = variants
        .iter()
        .find(|v| v.0 == "plasdown")
        .and_then(|v| v.3);
    let (end, digests, difference) =
        crate::lines::with_fault(crate::lines::Fault::Plasdown, || play(it));
    assert_eq!(k, Some(161), "the plasdown row");
    assert_eq!(
        end,
        End::Tic(160, WeaponError::Definition.into()),
        "plasdown"
    );
    assert_eq!((digests.len(), difference), (161, None), "plasdown");
}

/// CHGDIE (the third read's 7b): PLASDIE with key 2 at tic 152, so the floor kills the
/// player in `P_PlayerInSpecialSector` (p_user.c:274-275) while `A_Lower` takes the rifle
/// down toward the pistol. `P_DropWeapon` reads `readyweapon`, still the rifle
/// (p_pspr.c:264-269), and the dead `A_Lower` keeps it (p_pspr.c:396-402): from the death
/// capture to the end the rifle is ready, the pistol pending and the psprite, like the
/// `Died` event, at `S_PLASMADOWN` (every capture equal to the genuine one and read, in
/// [`wire_31_equals_the_genuine_engine_up_to_each_items_end`]). With `chgdown` planted
/// (the pending weapon's down state) the port's weapon definition check refuses the tic
/// of the variant's first differing capture, every capture before it equal (as `plasdown`).
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn a_death_during_a_weapon_change_lowers_the_old_ready_weapon() {
    use crate::identity::OriginalState as S;
    let (items, variants) = golden();
    let it = items.iter().find(|i| i.name == "CHGDIE").expect("CHGDIE");
    let pack = |s: &Simulation| {
        let snap = s.snapshot();
        let get = |k: &str| {
            let path = format!("original_player.0.weapons.{k}");
            snap.fields()
                .find(|f| f.path() == path)
                .map(|f| f.value().to_vec())
        };
        [get("ready"), get("pending"), get("psprite.0.state")]
    };
    let rifle = [
        vec![5],
        vec![1],
        S::S_PLASMADOWN.ordinal().to_le_bytes().to_vec(),
    ]
    .map(Some);
    let (s, commands) = level(it);
    let mut s = s.expect("CHGDIE loads");
    let mut died = None;
    for (tic, c) in commands.iter().enumerate() {
        let none = TicCommand::default();
        s.advance([*c, none, none, none]).expect("a CHGDIE tic");
        died = died.or(s.events().iter().find_map(|e| match e {
            Event::PlayerBody(PlayerBodyEvent::Died { weapon_down, .. }) => {
                Some((tic + 1, *weapon_down, pack(&s)))
            }
            _ => None,
        }));
    }
    assert_eq!(died, Some((161, S::S_PLASMADOWN, rifle.clone())));
    assert_eq!(pack(&s), rifle, "the last capture");
    let k = variants.iter().find(|v| v.0 == "chgdown").and_then(|v| v.3);
    let (end, digests, difference) =
        crate::lines::with_fault(crate::lines::Fault::Chgdown, || play(it));
    assert_eq!(k, Some(161), "the chgdown row");
    let refused = End::Tic(160, WeaponError::Definition.into());
    assert_eq!(
        (end, digests.len(), difference),
        (refused, 161, None),
        "chgdown"
    );
}

/// The golden's `T` rows: (item, the session tic at which the port must refuse).
fn pins() -> Vec<(String, usize)> {
    let text = std::fs::read_to_string(repo("tests/reference/wire31_state.txt")).expect("golden");
    text.lines()
        .filter_map(|l| l.strip_prefix("T,"))
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            (f[0].to_owned(), f[1].parse().expect(l))
        })
        .collect()
}

/// Every refusal of [`EXPECTED`] is at the tic a `T` row reads from the genuine
/// dumps (the first down step of the blocked plat, p_plats.c:108-109), and every
/// `T` row names one.
#[test]
fn every_expected_refusal_tic_is_pinned_by_the_genuine_dumps() {
    let expected: Vec<(String, usize)> = EXPECTED
        .iter()
        .filter_map(|(name, end)| match end {
            End::Tic(tic, _) => Some(((*name).to_owned(), *tic)),
            _ => None,
        })
        .collect();
    assert_eq!(expected, pins());
    assert_eq!(expected.len(), 3);
}

/// `plat20up` (`wire31_goldens.NEW_VARIANTS`, p_plats.c:73, a blocked
/// `raiseToNearestAndChange` plat kept going up) is caught at its variant's
/// capture, the one after the blocked step: 47 of P20B and 58 of P22B (the
/// capture kept when the port refuses the read, their `T` rows), 47 of P20R
/// (refused at 76): the port then runs whole.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn the_plat20up_fault_is_caught_at_its_variants_captures() {
    use crate::lines::Fault;
    faults_caught(&[
        (Fault::Plat20up, "plat20up", "P20B"),
        (Fault::Plat20up, "plat20up", "P20R"),
        (Fault::Plat20up, "plat20up", "P22B"),
    ]);
}

/// Decision H7 holds before wire 31 (J14): the maps and demos of P22B (W1 22)
/// under wires 29 and 30 and P20B (S1 20) under wire 30 refuse at the blocked
/// step, the tic before the `T` row's read, with the state of the tic before
/// kept. Wire 29 refuses P20B's map at the load: its WR 89 and 87 lines (for
/// P20R) are wire 30's (`lines::admitted`).
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn wires_29_and_30_refuse_the_blocked_plat_at_the_blocked_step() {
    let (items, _) = golden();
    let none = TicCommand::default();
    for (name, wire) in [("P22B", 29), ("P22B", 30), ("P20B", 30)] {
        let item = items.iter().find(|i| i.name == name).expect(name);
        let (_, read) = pins().into_iter().find(|p| p.0 == name).expect("pin");
        let (s, commands) = load(item, wire, item.map, LevelStart::NewGame, 0);
        let mut s = s.expect("the map loads");
        let mut first = None;
        for (tic, c) in commands.iter().enumerate() {
            let before = s.snapshot().canonical_bytes();
            if let Err(e) = s.advance([*c, none, none, none]) {
                assert_eq!(s.snapshot().canonical_bytes(), before, "wire {wire}");
                first = Some((tic, e));
                break;
            }
        }
        let want = (read - 1, SimError::MapScale(MapScaleError::PlatBlocked));
        assert_eq!(first, Some(want), "{name} wire {wire}");
        eprintln!(
            "wire {wire}: {name} refused at the blocked step {}",
            read - 1
        );
    }
    let item = items.iter().find(|i| i.name == "P20B").expect("P20B");
    let load29 = load(item, 29, item.map, LevelStart::NewGame, 0).0.err();
    let refusal = format!("{:?}", load29.expect("wire 29 refuses"));
    assert_eq!(refusal, "Registry(Runtime(Pursuit(Specials)))");
}

/// A level of `tests/reference/wire31_carry.txt`: its map, load session tic,
/// start gametic, `P_Random` index, latches after the intermission and captures.
struct CarryLevel {
    map: u8,
    tic: usize,
    gametic: u64,
    p_random: u8,
    latches: (bool, bool),
    captures: Vec<String>,
}
/// A `V` row of CARRY or CARRYR: variant, level, capture, digest.
type CarryVariant = (String, usize, usize, String);
/// The two-level item `name` (`tools/reference/wire31_carry.py`: CARRY in
/// registered, CARRYR in retail): the item, its levels and its `V` rows.
fn carry_golden(name: &str) -> (Item, Vec<CarryLevel>, Vec<CarryVariant>) {
    let text = std::fs::read_to_string(repo("tests/reference/wire31_carry.txt")).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-WIRE31-CARRY-v1"));
    let (mut item, mut levels, mut variants) = (None, Vec::<CarryLevel>::new(), Vec::new());
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        let int = |k: usize| f[k].parse::<usize>().expect(line);
        assert!(["I", "L", "C", "V"].contains(&f[0]), "row {line}");
        if f[usize::from(f[0] == "V") + 1] != name {
            continue;
        }
        match f[0] {
            "I" => {
                item = Some(Item {
                    name: f[1].to_owned(),
                    mode: match f[2] {
                        "registered" => GameMode::Registered,
                        "retail" => GameMode::Retail,
                        _ => panic!("game mode in {line}"),
                    },
                    map: 1,
                    skill: SKILLS[int(3)],
                    run_captures: int(5),
                    wads: f[7].split(';').map(str::to_owned).collect(),
                    captures: Vec::new(),
                });
            }
            "L" => levels.push(CarryLevel {
                map: int(3) as u8,
                tic: int(4),
                gametic: int(5) as u64,
                p_random: int(6) as u8,
                latches: (f[7] == "1", f[8] == "1"),
                captures: Vec::new(),
            }),
            "C" => levels[int(2)].captures.push(f[4].to_owned()),
            "V" => variants.push((f[1].to_owned(), int(3), int(4), f[5].to_owned())),
            _ => panic!("row {line}"),
        }
    }
    (item.expect("an I row"), levels, variants)
}

/// CARRY in the port, level by level: the captures of E2M1 to its exit (the
/// next tic refused with `LevelExited`), then E2M2 loaded with
/// [`Simulation::level_finish`]'s carried start (its `P_Random` index must be
/// the genuine load's) and its captures; `plant` changes the second level's
/// player after the load. The latches are the genuine ones after the
/// intermission (`WI_checkForAccelerate`, wi_stuff.c:1470-1498, the session's): a
/// declared projection.
fn carry_play(name: &str, plant: impl Fn(&mut Simulation, &Simulation)) -> [Vec<String>; 2] {
    let (item, levels, _) = carry_golden(name);
    let none = TicCommand::default();
    let (s, commands) = load(&item, 31, 1, LevelStart::NewGame, 0);
    let mut s = s.expect("E2M1 loads");
    let mut first = vec![checked(&s)];
    for c in &commands[..levels[0].captures.len()] {
        match s.advance([*c, none, none, none]) {
            Ok(()) => first.push(checked(&s)),
            Err(e) => {
                assert_eq!(e, SimError::LevelExited);
                break;
            }
        }
    }
    assert_eq!(
        first.len(),
        levels[0].captures.len(),
        "E2M1 exits after its last capture"
    );
    let mut carried = s.level_finish().expect("finish").carried.expect("alive");
    assert_eq!(
        carried.p_random, levels[1].p_random,
        "the load's P_Random index"
    );
    (carried.attack_down, carried.use_down) = levels[1].latches;
    let start = LevelStart::Carried(carried);
    let (next, _) = load(&item, 31, levels[1].map, start, levels[1].gametic);
    let mut next = next.expect("E2M2 loads with the carried start");
    plant(&mut next, &s);
    let mut second = vec![checked(&next)];
    for c in &commands[levels[1].tic..levels[1].tic + levels[1].captures.len() - 1] {
        next.advance([*c, none, none, none]).expect("an E2M2 tic");
        second.push(checked(&next));
    }
    [first, second]
}

/// Leaving a level with powers, a key and the plasma rifle
/// (`G_PlayerFinishLevel`, g_game.c:779-792; `P_SpawnPlayer`,
/// p_mobj.c:675-683): CARRY equals the genuine engine at every capture of both
/// levels, so E2M2 starts with the rifle ready, the cells, ammunition and health
/// kept and invulnerability, strength, the blue skull, the colour map and
/// extralight cleared. A port that keeps strength (`keepstr`, g_game.c:785) or
/// the keys (`keepcard`, 786) across the exit, built here by giving the loaded
/// player the first level's value, is caught at the variant's capture. CARRYR,
/// the same in retail (ruling Q5 of 2026-12-02), likewise.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn carry_equals_the_genuine_engine_across_the_exit() {
    for item in ["CARRY", "CARRYR"] {
        carry_item(item);
    }
}
fn carry_item(item: &str) {
    let (_, levels, variants) = carry_golden(item);
    assert_eq!((levels.len(), variants.len()), (2, 2), "{item}");
    let got = carry_play(item, |_, _| {});
    for (k, (got, level)) in got.iter().zip(&levels).enumerate() {
        assert_eq!(got, &level.captures, "{item} level {k}");
        eprintln!("{item} level {k}: {} captures equal", got.len());
    }
    let powers = |s: &Simulation| s.original_player.as_ref().and_then(|p| p.powers);
    for (name, level, k, digest) in &variants {
        let got = carry_play(item, |next: &mut Simulation, before: &Simulation| {
            let (was, now) = (powers(before).expect("powers"), &mut next.original_player);
            let now = now
                .as_mut()
                .and_then(|p| p.powers.as_mut())
                .expect("powers");
            match name.as_str() {
                "keepstr" => now.powers[1] = was.powers[1],
                _ => now.cards = was.cards,
            }
        });
        let first = got.iter().zip(&levels).enumerate().find_map(|(l, (g, w))| {
            g.iter()
                .zip(&w.captures)
                .position(|(a, b)| a != b)
                .map(|j| (l, j))
        });
        assert_eq!(first, Some((*level, *k)), "{item} {name}");
        assert_eq!(
            got[*level][*k], *digest,
            "{item} {name}: the variant's capture"
        );
        eprintln!("planted {name}: {item} caught at level {level} capture {k}");
    }
}
