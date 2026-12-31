//! Wire 31's presentation against the genuine engine: every frame of the rendered items of
//! `tests/reference/wire31_frames.txt` (`tools/reference/wire31_frames.py`, the e2 runner's
//! frame stream at screen size 10; KEYBOTH, INVUL, E2START and E2STARTR are e2's, their streams
//! hashing to `tests/reference/e2_genuine.txt`'s frames digests), drawn by [`Display`] over the
//! wire 31 simulation (`Simulation::original_player_episode2_v4_level_at`). No Rust output feeds
//! an expectation.
//!
//! Per frame: the whole digest, the face-zeroed digest (the Q row's rectangle), the F row's
//! counters, newly mapped lines, the P row (palette, palette set, face, `message_on`, `M_Random`
//! index) and the message taken (X row). The tic's sound draws of `M_Random` are taken from the Q
//! row (a declared fixture projection, as `tests/m6a_display.rs` takes them: the sound logic is
//! doom-sound's and the session's, which do not run Episode 2 yet); the wipe's draws are the
//! display's own and are checked against the Q row.
//!
//! Planted faults: each `V` row's variant, planted here ([`Fault`], test builds only), is caught
//! at the variant's first differing frame with the variant's frame record there.
//!
//! **Inputs.** The items' WADs and demos are generated, not committed (as
//! `doom-sim`'s `episode2_items_genuine_tests`): `WIRE31_INPUTS` names the directory written by
//! `e2_wad.py --out DIR` and `wire31_wad.py --out DIR`; the tests are `#[ignore]`d without it.
use crate::{
    Display, DisplayConfig, Frame, GameMode, Level, LumpDirectory, RandomContract, Resources,
};
use doom_sim::{LevelStart, MapContextOptions, Simulation, Skill, TicCommand};
use doom_test_evidence::sha256;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A presentation fault of a `V` row (`wire31_frames.py`'s variant of the same name, cited at
/// each planted site), planted in the renderer (test builds only).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fault {
    Keybox,
    Sky2,
    Plut,
    ReadyCell,
    Arms6,
    PsprBright,
    ThingBright,
    InvThing,
    InvSky,
    GodPrio,
    Bzc,
    MsgCell,
}
const FAULTS: [(&str, Fault); 12] = [
    ("keybox", Fault::Keybox),
    ("sky2", Fault::Sky2),
    ("plut", Fault::Plut),
    ("readycell", Fault::ReadyCell),
    ("arms6", Fault::Arms6),
    ("psprbright", Fault::PsprBright),
    ("thingbright", Fault::ThingBright),
    ("invthing", Fault::InvThing),
    ("invsky", Fault::InvSky),
    ("godprio", Fault::GodPrio),
    ("bzc", Fault::Bzc),
    ("msgcell", Fault::MsgCell),
];
thread_local! {
    static FAULT: std::cell::Cell<Option<Fault>> = const { std::cell::Cell::new(None) };
}
/// Whether `fault` is planted on this thread.
pub(crate) fn planted(fault: Fault) -> bool {
    FAULT.with(|f| f.get() == Some(fault))
}

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}
fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(std::env::var_os("WIRE31_INPUTS").expect("WIRE31_INPUTS")).join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// An `I` row: item, game mode, map, skill, the WADs in load order.
struct Item {
    name: String,
    retail: bool,
    map: u8,
    skill: usize,
    wads: Vec<String>,
}
/// A `V` row: variant, item, first differing tic, the variant's record there.
type Variant = (String, String, i64, String);

fn index() -> (Vec<Item>, Vec<Variant>) {
    let text = std::fs::read_to_string(repo("tests/reference/wire31_frames.txt")).expect("index");
    let (mut items, mut variants) = (Vec::new(), Vec::new());
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split(',').collect();
        match f[0] {
            "I" => items.push(Item {
                name: f[1].into(),
                retail: f[2] == "retail",
                map: f[3].parse().expect(l),
                skill: f[4].parse().expect(l),
                wads: f[6].split(';').map(String::from).collect(),
            }),
            "V" => variants.push((
                f[1].into(),
                f[2].into(),
                f[3].parse().expect(l),
                f[4].into(),
            )),
            _ => {}
        }
    }
    (items, variants)
}

/// One genuine frame: the F row's digest and counters, the M row, the P row, the Q row and the
/// X row's code.
#[derive(Clone, Debug, Default)]
struct Row {
    sha: String,
    counters: Vec<i64>,
    mapped: Vec<u16>,
    status: Vec<i64>,
    noface: String,
    q: [i64; 6],
    message: Option<(i64, String)>,
}
impl Row {
    /// The frame record a `V` row names (`wire31_frames.py`'s `record`).
    fn record(&self) -> String {
        let s: Vec<String> = self.status.iter().map(i64::to_string).collect();
        let m = self
            .message
            .as_ref()
            .map_or("-".into(), |m| m.0.to_string());
        format!("{}:{}:{m}", self.sha, s.join(":"))
    }
}

fn frames(name: &str) -> BTreeMap<i64, Row> {
    let path = format!("tests/reference/wire31_frames/{name}.sb10.frames");
    let text = std::fs::read_to_string(repo(&path)).expect("frames");
    let mut out: BTreeMap<i64, Row> = BTreeMap::new();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split(',').collect();
        let n = |i: usize| c[i].parse::<i64>().unwrap_or_else(|_| panic!("{l}"));
        let at = n(1);
        match c[0] {
            "F" => {
                assert_eq!((c[6], c[14]), ("0", "0"), "no flagged column: {l}");
                let counters = [4, 5, 7, 8, 9, 10, 11, 12].into_iter().map(n);
                out.insert(
                    at,
                    Row {
                        sha: c[2].into(),
                        counters: counters.chain([i64::from(c[13] == "1")]).collect(),
                        ..Row::default()
                    },
                );
            }
            "M" => {
                out.get_mut(&at).expect(l).mapped =
                    c[2].split(' ').map(|v| v.parse().expect(l)).collect()
            }
            "P" => out.get_mut(&at).expect(l).status = (2..=6).map(n).collect(),
            "Q" => {
                let r = out.get_mut(&at).expect(l);
                r.noface = c[2].into();
                r.q = std::array::from_fn(|i| n(3 + i));
            }
            "X" => out.get_mut(&at).expect(l).message = Some((n(2), c[3..].join(","))),
            _ => panic!("{path}: row {l}"),
        }
    }
    out
}

/// The item's resources, level, simulation and demo commands.
fn load(item: &Item) -> (Display, Simulation, Vec<TicCommand>) {
    let lmp_name = format!("{}.lmp", item.name);
    let mut lmp = input(&lmp_name);
    assert_eq!((lmp[2], lmp[3]), (2, item.map), "{}: episode 2", item.name);
    assert_ne!(item.map, 8, "A_BossDeath reads the episode on map 8");
    let files: Vec<Vec<u8>> = item.wads.iter().map(|w| input(w)).collect();
    let mut dir = LumpDirectory::new();
    for b in &files {
        let wad = doom_wad::Wad::parse(b, doom_wad::Limits::default()).expect("WAD");
        dir.add_wad(&wad).expect("WAD lumps");
    }
    dir.add_single_lump(&item.name, &lmp).expect("demo lump");
    let mode = [GameMode::Registered, GameMode::Retail][usize::from(item.retail)];
    let mut res = Resources::load(dir, mode).expect("resources");
    res.select_episode2_sky(mode).expect("sky");
    let wad = doom_wad::Wad::parse(&files[0], doom_wad::Limits::default()).expect("WAD");
    let map = doom_map::Map::from_wad(&wad, &format!("E2M{}", item.map), Default::default())
        .expect("map");
    let level = Level::load_episode2(&res, &map).expect("level");
    lmp[2] = 1;
    let (h, d) = doom_sim::demo::parse_demo_episode1_v4(&lmp, item.map).expect("demo");
    let skills = [
        Skill::Baby,
        Skill::Easy,
        Skill::Medium,
        Skill::Hard,
        Skill::Nightmare,
    ];
    let textures = res.textures.iter().map(|t| (t.name, t.height)).collect();
    let sim_mode = [doom_sim::GameMode::Registered, doom_sim::GameMode::Retail];
    let sim = Simulation::original_player_episode2_v4_level_at(
        map,
        2,
        item.map,
        skills[item.skill],
        h.parameters,
        textures,
        sim_mode[usize::from(item.retail)],
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("the wire 31 level");
    let cfg = DisplayConfig { screenblocks: 10 };
    let mut display = Display::new(Arc::new(res), Arc::new(level), cfg).expect("display");
    display
        .set_contract(RandomContract::WithSound)
        .expect("contract");
    display.begin_level(&sim).expect("level start");
    (display, sim, d.commands)
}

/// The Rust frame of each genuine tic until the first difference: (frames compared, the first
/// differing tic and the Rust record there).
fn play(item: &Item, golden: &BTreeMap<i64, Row>) -> (usize, Option<(i64, String)>) {
    let (mut display, mut sim, commands) = load(item);
    let none = TicCommand::default();
    let (mut out, mut sound) = (Frame::new(), 0);
    for (tic, c) in commands.iter().enumerate() {
        let tic = tic as i64;
        let g = &golden[&tic];
        sim.advance([*c, none, none, none])
            .unwrap_or_else(|e| panic!("{} tic {tic}: {e:?}", item.name));
        let draws = u16::try_from(g.q[0] - sound).expect("draws");
        sound = g.q[0];
        let message = display
            .observe_after(&sim, c, draws)
            .unwrap_or_else(|e| panic!("{} tic {tic}: {e:?}", item.name));
        let f = display
            .draw(&sim, &mut out)
            .unwrap_or_else(|e| panic!("{} tic {tic}: {e:?}", item.name));
        let px = out.pixels();
        let mut nf = px.to_vec();
        for y in g.q[3] as usize..(g.q[5] as usize).min(crate::SCREENHEIGHT) {
            let row = y * crate::SCREENWIDTH;
            nf[row + g.q[2] as usize..row + (g.q[4] as usize).min(crate::SCREENWIDTH)].fill(0);
        }
        let v = &f.view;
        let k = v.counters;
        let rust = Row {
            sha: sha256(px),
            counters: [
                v.fuzzpos,
                k.mapped,
                k.visplanes,
                k.drawsegs,
                k.vissprites,
                k.openings,
            ]
            .into_iter()
            .chain([k.solidsegs_peak, k.drawseg_drops])
            .map(i64::from)
            .chain([i64::from(k.vissprite_drop)])
            .collect(),
            mapped: v.newly_mapped.clone(),
            status: vec![
                i64::from(f.palette),
                f.palette_set.map_or(-1, i64::from),
                i64::from(f.face),
                i64::from(f.message_on),
                i64::from(display.status().rndindex),
            ],
            noface: sha256(&nf),
            q: g.q,
            message: message.map(|m| (i64::from(m.code), m.text.into())),
        };
        // The view's fixed colour map (from the powers, view.rs) is the simulation's DSIM47 field.
        let field = sim.snapshot();
        let field = field
            .fields()
            .find(|f| f.path() == "original_player.0.fixed_colormap");
        let shadow = display.state().map(|s| s.render.view.fixedcolormap);
        assert_eq!(
            field.map(|f| i32::from(f.value()[0])),
            shadow,
            "{} tic {tic}",
            item.name
        );
        let same = (
            &rust.sha,
            &rust.noface,
            &rust.counters,
            &rust.mapped,
            &rust.status,
            &rust.message,
        ) == (
            &g.sha,
            &g.noface,
            &g.counters,
            &g.mapped,
            &g.status,
            &g.message,
        ) && g.q[1] == i64::from(crate::d_display::WIPE_DRAWS)
            && v.flagged_columns.is_empty()
            && !v.switch_parity_unknown;
        if !same {
            return (tic as usize + 1, Some((tic, rust.record())));
        }
        dump(item, tic, px, &rust, shadow);
    }
    assert_eq!(
        golden.len(),
        commands.len(),
        "{}: a frame per tic",
        item.name
    );
    // A `DDSP` state holding a wire 31 message is refused at decode (decision L10).
    let state = display.state().expect("state").encode();
    let stored = display.hud().stored as u8;
    let refused = matches!(
        crate::DisplayState::decode_any(&state),
        Err(crate::StateDecodeError::Invalid("stored"))
    );
    assert_eq!(
        refused,
        stored > 30,
        "{}: stored message {stored}",
        item.name
    );
    (commands.len(), None)
}

/// With `WIRE31_DUMP` set and no fault planted, a frame equal to the genuine one is written to
/// `DIR/ITEM_TIC.raw` with a line `tic,palette,face,fixed colour map,message code` in
/// `DIR/ITEM.txt` (for `tools/media/wire31_readme_visual.py`).
fn dump(item: &Item, tic: i64, px: &[u8], rust: &Row, fixed: Option<i32>) {
    let Some(dir) = std::env::var_os("WIRE31_DUMP").filter(|_| FAULT.with(|f| f.get().is_none()))
    else {
        return;
    };
    let dir = PathBuf::from(dir);
    std::fs::write(dir.join(format!("{}_{tic}.raw", item.name)), px).expect("dump");
    let code = rust.message.as_ref().map_or(-1, |m| m.0);
    let line = format!(
        "{tic},{},{},{},{code}\n",
        rust.status[0],
        rust.status[2],
        fixed.unwrap_or(-1)
    );
    let index = dir.join(format!("{}.txt", item.name));
    let mut text = if tic == 0 {
        String::new()
    } else {
        std::fs::read_to_string(&index).expect("index")
    };
    text.push_str(&line);
    std::fs::write(index, text).expect("dump index");
}

/// Every rendered item's Rust frames equal the genuine frames at every tic.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn wire_31_frames_equal_the_genuine_frames() {
    let (items, _) = index();
    let (mut compared, mut wrong) = (0, Vec::new());
    for item in &items {
        let golden = frames(&item.name);
        let (n, diff) = play(item, &golden);
        eprintln!(
            "{}: {n} frames compared, first difference {diff:?}",
            item.name
        );
        compared += n;
        if diff.is_some() {
            wrong.push(item.name.clone());
        }
    }
    eprintln!(
        "wire 31 frames: {} items, {compared} frames compared",
        items.len()
    );
    assert!(wrong.is_empty(), "items whose frames differ: {wrong:?}");
}

/// Each `V` row's fault, planted, is caught at the variant's first differing frame with the
/// variant's record there.
#[test]
#[ignore = "needs WIRE31_INPUTS from tools/reference/e2_wad.py and wire31_wad.py --out DIR"]
fn each_presentation_fault_is_caught_at_its_frame() {
    let (items, variants) = index();
    assert_eq!(variants.len(), 13);
    for (v, name, tic, record) in &variants {
        let item = items.iter().find(|i| &i.name == name).expect("item");
        let fault = FAULTS.iter().find(|f| f.0 == v).expect("fault").1;
        FAULT.with(|f| f.set(Some(fault)));
        let (_, diff) = play(item, &frames(name));
        FAULT.with(|f| f.set(None));
        eprintln!("{v}: {name} caught at {:?}", diff.as_ref().map(|d| d.0));
        assert_eq!(diff, Some((*tic, record.clone())), "{v} on {name}");
    }
}
