//! Wire 30 (`PlayerMonstersEpisode2V1`, DSIM46) against the genuine engine on the
//! 19 line and sector special items of the M7a investigation §8.1, its SWBLUE and
//! SWBLUER (§5.8), the seven floor items of `tools/reference/wire30_wad.py` (step
//! 6), its four game-mode items (ruling R3), its two step-7 items (MINUS1M,
//! GUN24B), ruling D3's crush blood item (CRUSHB) and ruling K8's load-rule items
//! (FLAGS, BUTTONS, BUTTON17, LANDC, LANDM), SW63 and SW63R (an SR 63 and an
//! S1 11 line with an Episode 2 switch texture, step 9) and P14B, P14S and P14R
//! (an S1 14 plat blocked by a barrel, then parked by a WR 89 and restarted by a
//! WR 87; review finding 1) and DRCRUSHU (two DR uses on a rising fast
//! crusher's sector; review question Q1). Each item runs in the game mode
//! of its `I` row, which the constructor is given. The goldens,
//! `tests/reference/wire30_state.txt`, come from `tools/reference/wire30_goldens.py`:
//! the genuine Episode 2 runner (strict build; its dump sets are those pinned in
//! `tests/reference/e2_genuine.txt`) and the independent DSIM46 encoder; no Rust
//! output feeds them.
//!
//! **Inputs.** The items' WADs and demos are generated, not committed: the
//! comparisons read them from the directory `WIRE30_INPUTS` names, written by
//! `python3 tools/reference/e2_wad.py --out DIR` and
//! `python3 tools/reference/wire30_wad.py --out DIR` (digests in
//! `tests/reference/e2_inputs.txt` and `wire30_inputs.txt`), and are `#[ignore]`d
//! without it (CI runs them
//! with the variable set). WAD paths starting `tests/` are the repository's.
//!
//! **The episode.** Each item is a room in an Episode 2 map slot whose demo names
//! episode 2. The simulation holds a map number only (DSIM46 has no episode): the
//! harness loads `E2M<map>` from the item's first WAD, gives the constructor the
//! map number, and reads the commands with the wire-29 demo reader from a copy of
//! the demo whose episode byte is set to 1, after checking that byte is 2 and the
//! map is not 8. The episode reaches no simulation rule on these maps:
//! `A_BossDeath` acts on map 8 alone for episodes 1 and 2 (p_enemy.c:1627-1643),
//! the load's lump name is the harness's `E2M<map>` (p_setup.c:638), and the
//! other readers of `gameepisode` are the session's.
//!
//! **Tic convention.** Capture `j` is the state after `j` session tics; a refusal
//! at session tic `N` keeps capture `N`. **Digest**: `wire29_state.txt`'s state
//! digest over DSIM46; every capture the port takes must be read by
//! `Diagnostic::decode_episode2_v1`.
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
    wads: Vec<String>,
    /// The `I` row's map digest: the encoder's `map.*` fields of capture 0.
    map_sha256: String,
    captures: Vec<String>,
    /// The genuine run ended in `I_Error` (a `U` row of that kind): the port
    /// plays one tic past its last capture, the tic of the stop.
    error: bool,
}
/// A `V` row: variant, item, first differing DSIM46 capture, the variant's digest.
type Variant = (String, String, Option<usize>, String);
/// A `U` row: item, sanitizer build, captures it wrote before its stop.
type Stop = (String, String, usize);

fn golden() -> (Vec<Item>, Vec<Variant>) {
    let (items, variants, _) = golden_stops();
    (items, variants)
}
fn golden_stops() -> (Vec<Item>, Vec<Variant>, Vec<Stop>) {
    let text = std::fs::read_to_string(repo("tests/reference/wire30_state.txt")).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("#schema,DOOM-WIRE30-STATE-v1"));
    let (mut items, mut variants, mut stops) = (Vec::<Item>::new(), Vec::new(), Vec::new());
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
                wads: f[9].split(';').map(str::to_owned).collect(),
                map_sha256: f[10].to_owned(),
                captures: Vec::new(),
                error: false,
            }),
            "C" => {
                let item = items.last_mut().expect("an I row first");
                assert_eq!(item.name, f[1]);
                item.captures.push(f[3].to_owned());
            }
            "V" => variants.push((
                f[1].to_owned(),
                f[2].to_owned(),
                f[4].parse().ok(),
                f[5].to_owned(),
            )),
            "U" => {
                if f[4] == "I_Error" {
                    let item = items.iter_mut().find(|i| i.name == f[1]).expect(line);
                    item.error = true;
                }
                stops.push((f[1].to_owned(), f[2].to_owned(), f[5].parse().expect(line)));
            }
            // A `T` row (read by [`pins`]).
            "T" => {}
            _ => panic!("row {line}"),
        }
    }
    (items, variants, stops)
}
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

/// The generated inputs (module documentation).
fn inputs() -> PathBuf {
    PathBuf::from(
        std::env::var_os("WIRE30_INPUTS").expect("WIRE30_INPUTS: run e2_wad.py --out DIR"),
    )
}
fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        inputs().join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `R_InitTextures`' table from the item's WADs in load order: the last
/// `TEXTURE1` and `TEXTURE2` (r_data.c), each texture's name and height
/// (`maptexture_t`: name, masked, width, height).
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

/// The item's map and demo commands (module documentation: the episode byte).
fn level(item: &Item) -> (Simulation, Vec<TicCommand>) {
    level_with(item, textures(&item.wads))
}
fn level_with(item: &Item, table: TextureHeights) -> (Simulation, Vec<TicCommand>) {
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
    let s = Simulation::original_player_episode2_v1_level_at(
        map_of(item),
        item.map,
        item.skill,
        h.parameters,
        table,
        item.mode,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("the map loads");
    (s, d.commands)
}

/// The item's map, `E2M<map>` of its first WAD.
fn map_of(item: &Item) -> doom_map::Map {
    let bytes = input(&item.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    doom_map::Map::from_wad(
        &wad,
        &format!("E2M{}", item.map),
        doom_map::MapLimits::default(),
    )
    .expect("map")
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}
/// The state digest of a DSIM46 capture (module documentation).
fn digest(s: &Snapshot) -> String {
    assert_eq!(s.version(), 46, "a wire 30 capture");
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(46_u32.to_le_bytes());
    body.extend((s.fields().filter(kept).count() as u64).to_le_bytes());
    for f in s.fields().filter(kept) {
        framed(&mut body, f.path(), f.value());
    }
    for f in s
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}
/// The digest of the simulation's capture, which the DSIM46 reader must read.
fn checked(s: &Simulation) -> String {
    let snap = s.snapshot();
    if let Err(e) =
        Diagnostic::decode_episode2_v1(&snap.canonical_bytes(), DiagnosticLimits::default())
    {
        panic!(
            "the DSIM46 reader refuses the capture of tic {}: {e:?}",
            s.tic()
        );
    }
    digest(&snap)
}

/// One play: every digest taken, the first capture differing from `expected`, the
/// refusal (session tic, error) with the state before it kept.
struct Play {
    digests: Vec<String>,
    difference: Option<usize>,
    refusal: Option<(usize, SimError)>,
}
fn play(item: &Item, check: bool) -> Play {
    let (mut s, commands) = level(item);
    let take = |s: &Simulation| {
        if check {
            checked(s)
        } else {
            digest(&s.snapshot())
        }
    };
    let mut p = Play {
        digests: vec![take(&s)],
        difference: None,
        refusal: None,
    };
    let none = TicCommand::default();
    let tics = item.captures.len() - 1 + usize::from(item.error);
    for (tic, c) in commands.iter().take(tics).enumerate() {
        assert_eq!(
            c.buttons & BT_SPECIAL,
            0,
            "no pause or save byte in these demos"
        );
        if let Err(e) = s.advance([*c, none, none, none]) {
            assert_eq!(take(&s), p.digests[tic], "the state kept after the refusal");
            p.refusal = Some((tic, e));
            break;
        }
        p.digests.push(take(&s));
    }
    p.difference = p
        .digests
        .iter()
        .zip(&item.captures)
        .position(|(a, b)| a != b);
    p
}

/// A refusal: the session tic and the error.
type End = Option<(usize, SimError)>;
const fn stop(tic: usize, stop: Wire30Stop) -> End {
    Some((tic, SimError::Wire30Stop(stop)))
}
const fn blocked(tic: usize) -> End {
    Some((tic, SimError::MapScale(MapScaleError::PlatBlocked)))
}
/// Each item's end (every wire-30 special built, steps 2 to 7): the session tic
/// it refuses (capture `N` kept, every capture before it equal to the genuine
/// engine's) where the original reads `newspecial` never written (LACEARLY, at the end of the move,
/// Q-p_floor-242b), overflows (RAISE30P: p_floor.c:399, where the sanitizer
/// builds stop, `U` rows) or depends on a switch (D2NEP, D2NEU: ruling D2, at the
/// 30's tic, pressed or not; D2BLUE: SW1BLUE is a switch in registered, ruling R3,
/// while D2BLUER, retail, runs whole) or turns a blocked S1 14 plat down to the
/// `low` it never wrote (P14B the tic after the blocked step, P14R the tic its 87
/// restarts it, the [`MapScaleError::PlatBlocked`] witness at the read,
/// p_plats.c:109; P14S, parked by an 89 first, never reads it); `None` for the
/// whole run.
const EXPECTED: [(&str, End); 46] = [
    ("MINUS1", None),
    ("CLOSE3", None),
    ("CLOSE75", None),
    ("SW29", None),
    ("PLAT10", None),
    ("PLAT14", None),
    ("PERP87", None),
    ("LOWER19", None),
    ("RAISE30", None),
    ("LAC37", None),
    ("RAISE58", None),
    ("CRUSH73", None),
    ("CRUSH77", None),
    ("STOP74", None),
    ("CRUSH56", None),
    ("LIGHT13", None),
    ("GUN24", None),
    ("SECT45", None),
    ("DRCRUSH", None),
    ("SWBLUE", None),
    ("SWBLUER", None),
    ("LACEARLY", stop(89, Wire30Stop::NoModel)),
    ("LACFAR", None),
    ("RAISE30Z", None),
    (
        "RAISE30P",
        Some((25, SimError::MapScale(MapScaleError::Arithmetic))),
    ),
    ("D2EQ", None),
    ("D2NEP", stop(24, Wire30Stop::SwitchTexture)),
    ("D2NEU", stop(24, Wire30Stop::SwitchTexture)),
    ("SWE2", None),
    ("SWE2R", None),
    ("D2BLUE", stop(24, Wire30Stop::SwitchTexture)),
    ("D2BLUER", None),
    ("MINUS1M", None),
    ("GUN24B", None),
    ("CRUSHB", None),
    ("FLAGS", None),
    ("BUTTONS", None),
    (
        "BUTTON17",
        Some((52, SimError::MapScale(MapScaleError::MoverCount))),
    ),
    ("LANDC", None),
    ("LANDM", None),
    ("SW63", None),
    ("SW63R", None),
    ("P14B", blocked(47)),
    ("P14S", None),
    ("P14R", blocked(76)),
    ("DRCRUSHU", None),
];

/// Every item equals the genuine engine at every capture up to its end at this
/// step, each refusal with the state kept.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py --out DIR"]
fn wire_30_equals_the_genuine_engine_up_to_each_items_end() {
    let (items, _) = golden();
    assert_eq!(items.len(), EXPECTED.len());
    let (mut compared, mut wrong) = (0, Vec::new());
    for (item, (name, end)) in items.iter().zip(EXPECTED) {
        assert_eq!(item.name, name);
        let p = play(item, true);
        eprintln!(
            "{name}: {} of {} captures taken, refusal {:?}, first difference {:?}",
            p.digests.len(),
            item.captures.len(),
            p.refusal,
            p.difference
        );
        let got = p.refusal;
        let whole = end.is_some() || p.digests.len() == item.captures.len();
        if p.difference.is_some() || got != end || !whole {
            wrong.push(name);
        }
        compared += p.digests.len();
    }
    eprintln!("wire 30: {compared} captures compared");
    assert!(wrong.is_empty(), "items off their expected end: {wrong:?}");
}

/// `slime5` (`e2_goldens.py`, p_spec.c:1026 damage 5): with sector special 5's
/// damage changed so, the port first differs from the genuine engine at the
/// variant's `V` row capture of SECT45, and there equals the variant's DSIM46
/// capture.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py --out DIR"]
fn the_slime5_fault_is_caught_at_the_variants_capture() {
    let (items, variants) = golden();
    let (_, _, k, d) = variants
        .iter()
        .find(|v| v.0 == "slime5")
        .expect("the slime5 row");
    let k = k.expect("a differing capture");
    let item = items.iter().find(|i| i.name == "SECT45").expect("SECT45");
    let p = lines::with_fault(lines::Fault::Slime5, || play(item, false));
    assert_eq!(p.refusal.map(|r| r.0), None);
    assert_eq!(p.difference, Some(k), "slime5: first differing capture");
    assert_eq!(p.digests[k], *d, "slime5: the variant's capture");
    eprintln!("planted slime5: SECT45 caught at capture {k}");
}

/// The golden's shape, without the inputs: the items in [`EXPECTED`]'s order, a
/// digest per projected capture, a `V` row for SECT45's `slime5`, for each floor
/// fault, for `swmode` on each game-mode item and for each load-rule fault,
/// RAISE30P's two `U` rows one capture past its refusal tic, and BUTTON17's
/// three (its `I_Error` in every build, ruling K8) one capture past its refusal
/// tic.
#[test]
fn the_wire_30_golden_lists_the_items_and_the_slime5_row() {
    let (items, variants) = golden();
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, EXPECTED.map(|e| e.0));
    assert!(
        items
            .iter()
            .all(|i| !i.captures.is_empty() && i.wads.len() > 1)
    );
    assert!(
        variants
            .iter()
            .any(|v| v.0 == "slime5" && v.1 == "SECT45" && v.2.is_some())
    );
    let modes = MODE_ITEMS.map(|i| (lines::Fault::Swmode, "swmode", i));
    for (_, name, item) in FLOOR_FAULTS
        .iter()
        .chain(&[(lines::Fault::Lacbound, "lacbound", "LACFAR")])
        .chain(&modes)
    {
        assert!(
            variants
                .iter()
                .any(|v| v.0 == *name && v.1 == *item && v.2.is_some())
        );
    }
    let (_, _, stops) = golden_stops();
    let tic = EXPECTED
        .iter()
        .find(|e| e.0 == "RAISE30P")
        .and_then(|e| e.1)
        .map(|e| e.0);
    let button17 = EXPECTED
        .iter()
        .find(|e| e.0 == "BUTTON17")
        .and_then(|e| e.1)
        .map(|e| e.0);
    let mut want: Vec<Stop> = ["overflow", "address"]
        .map(|b| ("RAISE30P".to_owned(), b.to_owned(), tic.unwrap() + 1))
        .into();
    want.extend(
        ["strict", "overflow", "address"]
            .map(|b| ("BUTTON17".to_owned(), b.to_owned(), button17.unwrap() + 1)),
    );
    assert_eq!(stops, want);
    let error: Vec<&str> = items
        .iter()
        .filter(|i| i.error)
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(error, ["BUTTON17"]);
    for (v, item) in [
        ("flag9", "FLAGS"),
        ("slot1", "BUTTONS"),
        ("landfit", "LANDC"),
        ("landfit", "LANDM"),
        ("swmode63", "SW63"),
        ("swmode63", "SW63R"),
    ] {
        assert!(
            variants
                .iter()
                .any(|r| r.0 == v && r.1 == item && r.2.is_some())
        );
    }
}

/// The planted faults of the items built at steps 2 and 3, each the Rust form of
/// the `e2_goldens.py` variant of the same name (fault, variant, item).
const CRUSHER_FAULTS: [(lines::Fault, &str, &str); 5] = [
    (lines::Fault::Slow73, "slow73", "CRUSH73"),
    (lines::Fault::Fast77, "fast77", "CRUSH77"),
    (lines::Fault::Stop74, "stop74", "STOP74"),
    (lines::Fault::Crush56, "crush56", "CRUSH56"),
    (lines::Fault::Drpun, "drpun", "DRCRUSH"),
];

/// `slow73` (p_ceilng.c:154), `fast77` (152), `stop74` (187), `crush56`
/// (p_floor.c:105) and `drpun` (p_doors.c:433): with each planted, the port
/// first differs from the genuine engine at the variant's `V` row capture of its
/// item, and there equals the variant's DSIM46 capture.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py --out DIR"]
fn the_crusher_faults_are_caught_at_their_variants_captures() {
    let (items, variants) = golden();
    for (fault, name, item) in CRUSHER_FAULTS {
        let (_, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let p = lines::with_fault(fault, || play(it, false));
        assert_eq!(p.difference, Some(k), "{name}: first differing capture");
        assert_eq!(p.digests[k], *d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// The planted faults of the items built at steps 4 and 5, each the Rust form of
/// the `e2_goldens.py` variant of the same name (fault, variant, item).
const DOOR_PLAT_FAULTS: [(lines::Fault, &str, &str); 7] = [
    (lines::Fault::Close3, "close3", "CLOSE3"),
    (lines::Fault::Close75, "close75", "CLOSE75"),
    (lines::Fault::Sw29, "sw29", "SW29"),
    (lines::Fault::Plat10, "plat10", "PLAT10"),
    (lines::Fault::Plat14, "plat14", "PLAT14"),
    (lines::Fault::Perpdraw, "perpdraw", "PERP87"),
    (lines::Fault::Stopany, "stopany", "PERP87"),
];

/// `close3` (p_doors.c:156), `close75` (187), `sw29` (p_switch.c:403),
/// `plat10` (p_spec.c:528), `plat14` (p_plats.c:199), `perpdraw` (246) and
/// `stopany` (280): with each planted, the port first differs from the genuine
/// engine at the variant's `V` row capture of its item, and there equals the
/// variant's DSIM46 capture.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py --out DIR"]
fn the_door_and_plat_faults_are_caught_at_their_variants_captures() {
    let (items, variants) = golden();
    for (fault, name, item) in DOOR_PLAT_FAULTS {
        let (_, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let p = lines::with_fault(fault, || play(it, false));
        assert_eq!(p.difference, Some(k), "{name}: first differing capture");
        assert_eq!(p.digests[k], *d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// The planted faults of the floors (step 6), each the Rust form of the variant
/// of the same name in `e2_goldens.py` (lower19, tex0, lacbreak, copy59) or
/// `wire30_goldens.py` (lacbound, maxint30, side1): fault, variant, item.
const FLOOR_FAULTS: [(lines::Fault, &str, &str); 7] = [
    (lines::Fault::Lower19, "lower19", "LOWER19"),
    (lines::Fault::Tex0, "tex0", "RAISE30"),
    (lines::Fault::Lacbreak, "lacbreak", "LAC37"),
    (lines::Fault::Copy59, "copy59", "RAISE58"),
    (lines::Fault::Lacbound, "lacbound", "LACEARLY"),
    (lines::Fault::Maxint30, "maxint30", "RAISE30Z"),
    (lines::Fault::Side1, "side1", "D2EQ"),
];

/// `lower19` (p_floor.c:295), `tex0` (385, 391), `lacbreak` (423), `copy59`
/// (369), `lacbound` (411), `maxint30` (374) and `side1` (390): with each
/// planted, the port first differs from the genuine engine at the variant's `V`
/// row capture of its item, and there equals the variant's DSIM46 capture.
/// `lacbound` on LACFAR finds no model, so the faulty port refuses the tic that
/// made the variant's capture ([`Wire30Stop::NoModel`]): caught there too.
/// (`swbot`, D2NEP's variant, first differs one capture after the port's D2
/// refusal, which is pinned by [`EXPECTED`].)
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_floor_faults_are_caught_at_their_variants_captures() {
    let (items, variants) = golden();
    let row = |name: &str, item: &str| {
        let (_, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row"));
        (k.expect("a differing capture"), d.clone())
    };
    for (fault, name, item) in FLOOR_FAULTS {
        let (k, d) = row(name, item);
        let it = items.iter().find(|i| i.name == item).expect(item);
        let p = lines::with_fault(fault, || play(it, false));
        assert_eq!(p.difference, Some(k), "{name}: first differing capture");
        assert_eq!(p.digests[k], d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
    let (k, _) = row("lacbound", "LACFAR");
    let it = items.iter().find(|i| i.name == "LACFAR").expect("LACFAR");
    let p = lines::with_fault(lines::Fault::Lacbound, || play(it, false));
    assert_eq!(
        p.refusal,
        Some((k - 1, SimError::Wire30Stop(Wire30Stop::NoModel)))
    );
    assert_eq!(
        p.difference, None,
        "every capture taken equals the genuine engine's"
    );
    eprintln!(
        "planted lacbound: LACFAR refused at tic {} (capture {k})",
        k - 1
    );
    let (k, _) = row("swbot", "D2NEP");
    let tic = EXPECTED
        .iter()
        .find(|e| e.0 == "D2NEP")
        .and_then(|e| e.1)
        .map(|e| e.0);
    assert_eq!(
        tic,
        Some(k - 1),
        "swbot first differs at the capture D2 refuses"
    );
}

/// The items whose game mode decides what a switch does (ruling R3): an S1 103
/// (SWBLUE, SWBLUER: `e2_goldens.py`), an SR 61 then an S1 102 (SWE2, SWE2R) and
/// an S1 102 above a 30's sector (D2BLUE, D2BLUER), each textured with an
/// Episode 2 switch texture, in registered then retail.
const MODE_ITEMS: [&str; 6] = ["SWBLUE", "SWBLUER", "SWE2", "SWE2R", "D2BLUE", "D2BLUER"];

/// `swmode` (`e2_goldens.py`, p_switch.c:115 tests `gamemode == retail`): with
/// it planted, registered builds the shareware switch list and retail Episode 2's,
/// and the port first differs from the genuine engine at the variant's `V` row
/// capture of each game-mode item, and there equals the variant's DSIM46 capture
/// (a switch sound and, for SWE2, a button the press makes or not).
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_swmode_fault_is_caught_at_its_variants_captures() {
    let (items, variants) = golden();
    for item in MODE_ITEMS {
        let (_, _, k, d) = variants
            .iter()
            .find(|v| v.0 == "swmode" && v.1 == item)
            .unwrap_or_else(|| panic!("the swmode row of {item}"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let p = lines::with_fault(lines::Fault::Swmode, || play(it, false));
        assert_eq!(
            p.difference,
            Some(k),
            "swmode {item}: first differing capture"
        );
        assert_eq!(p.digests[k], *d, "swmode {item}: the variant's capture");
        eprintln!(
            "planted swmode: {item} ({:?}) caught at capture {k}",
            it.mode
        );
    }
}

/// With each planted fault of `faults` (fault, variant, item), the port first
/// differs from the genuine engine at the variant's `V` row capture of its item,
/// with no refusal, and there equals the variant's DSIM46 capture.
fn faults_caught(faults: &[(lines::Fault, &str, &str)]) {
    let (items, variants) = golden();
    for &(fault, name, item) in faults {
        let (_, _, k, d) = variants
            .iter()
            .find(|v| v.0 == name && v.1 == item)
            .unwrap_or_else(|| panic!("the {name} row of {item}"));
        let k = k.expect("a differing capture");
        let it = items.iter().find(|i| i.name == item).expect(item);
        let p = lines::with_fault(fault, || play(it, false));
        assert_eq!(p.refusal.map(|r| r.0), None, "{name}: no refusal");
        assert_eq!(p.difference, Some(k), "{name}: first differing capture");
        assert_eq!(p.digests[k], *d, "{name}: the variant's capture");
        eprintln!("planted {name}: {item} caught at capture {k}");
    }
}

/// `lights104` (p_lights.c:258), `gun24` (p_spec.c:985, on GUN24 and on the
/// shotgun blast of GUN24B), `minus1` (p_map.c:1099) and `spechit1` (p_map.c:240,
/// MINUS1M's monster): the Rust forms of the `e2_goldens.py` and
/// `wire30_goldens.py` variants of step 7.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_light_gun_and_minus1_faults_are_caught_at_their_variants_captures() {
    faults_caught(&[
        (lines::Fault::Lights104, "lights104", "LIGHT13"),
        (lines::Fault::Gun24, "gun24", "GUN24"),
        (lines::Fault::Minus1, "minus1", "MINUS1"),
        (lines::Fault::Spechit1, "spechit1", "MINUS1M"),
        (lines::Fault::Gun24, "gun24", "GUN24B"),
    ]);
}

/// Ruling D3's item CRUSHB: `bloodx` (p_spec.c:508, crush blood barred from
/// `P_CrossSpecialLine`), `ownsec` (p_map.c:1257-1334, `P_ChangeSector` limited to
/// the sector's own things) and `undo77` (p_floor.c:144, the undo of a lowering
/// ceiling's last step without crushing), the `wire30_goldens.py` variants.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_crush_blood_faults_are_caught_at_their_variants_captures() {
    faults_caught(&[
        (lines::Fault::Bloodx, "bloodx", "CRUSHB"),
        (lines::Fault::Ownsec, "ownsec", "CRUSHB"),
        (lines::Fault::Undo77, "undo77", "CRUSHB"),
    ]);
}

/// Step 8 (ruling K8): `flag9` (p_map.c:216, linedef flag bit 9 read as
/// `ML_BLOCKING`: FLAGS's player stops at its first two-sided line), `slot1`
/// (p_switch.c:176, `P_StartButton`'s free-slot search from 1: BUTTONS's ten
/// buttons take slots 1 to 10) and `landfit` (p_telept.c:96, a landing taller
/// than its sector skipped: neither LANDC's player nor LANDM's zombieman
/// teleports), the `wire30_goldens.py` variants.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_load_rule_faults_are_caught_at_their_variants_captures() {
    faults_caught(&[
        (lines::Fault::Flag9, "flag9", "FLAGS"),
        (lines::Fault::Slot1, "slot1", "BUTTONS"),
        (lines::Fault::Landfit, "landfit", "LANDC"),
        (lines::Fault::Landfit, "landfit", "LANDM"),
    ]);
}

/// Wire 29 keeps the three load rules ruling K8 lifts for wire 30: its
/// constructor refuses FLAGS (flag bits 9 to 15), BUTTONS (20 reusable switch
/// lines against `MAXBUTTONS`) and LANDC and LANDM (a landing that does not fit
/// its closed sector), each map the genuine engine plays (`wire30_state.txt`).
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn wire_29_still_refuses_the_three_load_rule_maps() {
    let (items, _) = golden();
    for (name, rule) in [
        ("FLAGS", MapScaleError::Geometry),
        ("BUTTONS", MapScaleError::MoverCount),
        ("LANDC", MapScaleError::Fit),
        ("LANDM", MapScaleError::Fit),
    ] {
        let item = items.iter().find(|i| i.name == name).expect(name);
        let refused = Simulation::original_player_episode1_v7_level_at(
            map_of(item),
            item.map,
            item.skill,
            GameParameters::default(),
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .err()
        .map(|e| format!("{e:?}"));
        assert!(
            refused
                .as_deref()
                .is_some_and(|e| e.contains(&format!("(MapScale({rule:?}))"))),
            "{name}: {refused:?}"
        );
        eprintln!("wire 29 refuses {name}: {}", refused.unwrap_or_default());
    }
}

/// Step 9's finding: an SR 63 (and an S1 11, not pressed) with an Episode 2
/// switch texture loads under wire 30 in both modes, and with `swmode`
/// (p_switch.c:115, the `wire30_goldens.py` variant `swmode63`) planted the port
/// first differs from the genuine engine at the variant's `V` row capture of
/// SW63 and SW63R (the press's texture flip, sound and button, or none).
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_swmode_fault_is_caught_on_the_sr_63_items() {
    faults_caught(&[
        (lines::Fault::Swmode, "swmode63", "SW63"),
        (lines::Fault::Swmode, "swmode63", "SW63R"),
    ]);
}

/// Review finding 1: `plat14up` (p_plats.c:73, a blocked `raiseAndChange` plat
/// kept going up, the `wire30_goldens.py` variant): with it planted the port
/// never turns P14B's, P14S's or P14R's plat down, plays on without the read of
/// `low`, and first differs from the genuine engine at the variant's capture.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_plat14up_fault_is_caught_on_the_blocked_plat_items() {
    faults_caught(&[
        (lines::Fault::Plat14up, "plat14up", "P14B"),
        (lines::Fault::Plat14up, "plat14up", "P14S"),
        (lines::Fault::Plat14up, "plat14up", "P14R"),
    ]);
}

/// Review question Q1: `upabs` (p_ceilng.c:64, the `wire30_goldens.py`
/// variant): with it planted, the -1 that DRCRUSHU's DR use writes into the
/// rising crusher's speed raises the ceiling, and the port first differs from
/// the genuine engine at the variant's capture.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_upabs_fault_is_caught_on_drcrushu() {
    faults_caught(&[(lines::Fault::Upabs, "upabs", "DRCRUSHU")]);
}

/// The golden's `T` rows: item, the session tic at which the genuine dumps say
/// a port must refuse (`wire30_goldens.PINS`).
fn pins() -> Vec<(String, usize)> {
    let text = std::fs::read_to_string(repo("tests/reference/wire30_state.txt")).expect("golden");
    text.lines()
        .filter(|l| l.starts_with("T,"))
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            (f[1].to_owned(), f[2].parse().expect(l))
        })
        .collect()
}

/// Review finding 3: every refusal tic in [`EXPECTED`] is the genuine engine's,
/// a `T` row of the same item and tic (LACEARLY, D2NEP, D2NEU, D2BLUE, P14B,
/// P14R) or, for an item whose sanitizer or `I_Error` stop ends the genuine run,
/// one capture before every `U` row's (RAISE30P, BUTTON17); and every `T` row
/// names such a refusal. A port that refused earlier, with [`EXPECTED`] copied
/// from it, fails here.
#[test]
fn every_expected_refusal_tic_is_pinned_by_the_genuine_dumps() {
    let (_, _, stops) = golden_stops();
    let pins = pins();
    for (name, end) in EXPECTED {
        let Some((tic, _)) = end else { continue };
        let from_stops: Vec<usize> = stops
            .iter()
            .filter(|s| s.0 == name)
            .map(|s| s.2 - 1)
            .collect();
        let pinned = pins.contains(&(name.to_owned(), tic))
            || (!from_stops.is_empty() && from_stops.iter().all(|&t| t == tic));
        assert!(pinned, "{name}: refusal tic {tic} not pinned");
    }
    for (name, tic) in &pins {
        assert!(
            EXPECTED
                .iter()
                .any(|e| e.0 == name && e.1.as_ref().is_some_and(|r| r.0 == *tic)),
            "T row {name} {tic} names no expected refusal"
        );
    }
    assert_eq!(pins.len(), 6);
}

/// Review finding 5: the port's `map.*` fields of capture 0 (the map and the
/// texture table this harness parses from the item's WADs, `textures`) equal
/// the independent encoder's, the `I` row's `map_sha256` (the per-field framing
/// of `level_snapshot_m6a.framed`, in capture order). One texture height changed
/// changes the digest: the comparison can fail.
#[test]
#[ignore = "needs WIRE30_INPUTS from tools/reference/e2_wad.py and wire30_wad.py --out DIR"]
fn the_map_fields_equal_the_encoders_at_capture_0() {
    let map_digest = |s: &Simulation| {
        let mut body = Vec::new();
        for f in s
            .snapshot()
            .fields()
            .filter(|f| f.path().starts_with("map."))
        {
            framed(&mut body, f.path(), f.value());
        }
        sha256(&body)
    };
    let (items, _) = golden();
    for item in &items {
        assert_eq!(map_digest(&level(item).0), item.map_sha256, "{}", item.name);
    }
    let mut table = textures(&items[0].wads);
    table[0].1 += 1;
    assert_ne!(
        map_digest(&level_with(&items[0], table).0),
        items[0].map_sha256
    );
    eprintln!(
        "wire 30: {} items' map fields equal the encoder's",
        items.len()
    );
}
