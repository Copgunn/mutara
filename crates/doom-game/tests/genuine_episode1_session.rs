//! The session doom-play runs, on Episode 1, against the genuine linuxdoom-1.10 engine
//! (`tests/reference/episode1_session.txt` and `episode1_session/`, made by
//! `tools/reference/episode1_session_goldens.py` with the independent DSIM49 encoder). The harness
//! is `episode_session/mod.rs`. The inputs are generated, never committed: `python3
//! tools/reference/episode1_session_goldens.py --inputs DIR`, then `EPISODE1_SESSION_INPUTS=DIR`;
//! every test here is ignored without them.
mod episode_session;

use doom_game::session::{
    DataError, ModeSetting, PlantedFault, Session, SessionData, SessionMode, SessionSettings,
    StartError,
};
use doom_render::f_finale::{E1TEXT, E2TEXT};
use doom_render::{ResourceError, WiFault};
use episode_session::m6a::{int, root};
use episode_session::{
    Opts, Suite, caught, caught_at_capture, dsim49, equal_every_stream, equal_when_restored,
    finale, generated, inputs,
};

const INPUTS: &str = "EPISODE1_SESSION_INPUTS";

/// The items and their IWADs (`tools/reference/episode1_session_goldens.py`).
const ITEMS: [(&str, &str); 9] = [
    ("CHAIN1", "e1sky"),
    ("CHAIN1R", "e1sky"),
    ("SECRET1", "e1sec"),
    ("BOSS1", "e1end"),
    ("BOSS1R", "e1end"),
    ("PAUSE1", "e1pse"),
    ("CLMP1M0", "e1sky"),
    ("CLMP1M10", "e1sec"),
    ("CLMP1E0", "e1sky"),
];

const SUITE: Suite = Suite {
    root: || root("tests/reference"),
    index: "episode1_session.txt",
    streams: "episode1_session",
    captures: ("episode1_session", "dsim49"),
    digest: dsim49,
    files: |name| generated(INPUTS, &ITEMS, name),
    demo_end: true,
    unrendered: &[],
};

/// Every item at screen size 10, and CHAIN1 at 11, equals every genuine stream to the end of its
/// demo and what that end leaves.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn every_genuine_stream_is_equal() {
    let runs = ITEMS.iter().map(|i| (i.0, 10)).chain([("CHAIN1", 11)]);
    let total = equal_every_stream(&SUITE, runs);
    eprintln!("Episode 1 session totals: {total:?}");
}

/// Every item saved and restored before every tic, melt step and demo's end follows every genuine
/// stream; states are saved in a level, the intermission, the finale and a melt.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn a_session_restored_before_every_tic_follows_the_genuine_session() {
    let kinds = equal_when_restored(&SUITE, ITEMS.map(|i| i.0));
    assert!(kinds.iter().all(|&n| n > 0), "{kinds:?}");
}

/// The planted faults of the victory, the finale, the intermission and the pause are caught where
/// the altered genuine engines first differ (V rows).
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn the_planted_faults_are_caught_at_the_altered_engines_places() {
    let node = WiFault::Node {
        node: 8,
        xy: [71, 16],
    };
    for (variant, item, fault) in [
        ("victory8", "BOSS1", PlantedFault::VictoryAsIntermission),
        ("e2text", "BOSS1", finale("FLOOR4_8", E2TEXT, "HELP2")),
        ("e1flat", "BOSS1", finale("SFLR6_1", E1TEXT, "HELP2")),
        ("help2", "BOSS1", finale("FLOOR4_8", E1TEXT, "VICTORY2")),
        ("credit", "BOSS1R", finale("FLOOR4_8", E1TEXT, "HELP2")),
        ("lnodes1", "SECRET1", PlantedFault::Intermission(node)),
    ] {
        let fault = Some(fault);
        let o = Opts {
            fault,
            ..Opts::default()
        };
        caught(&SUITE, variant, item, o);
    }
    caught_at_capture(&SUITE, "pause_keep", "PAUSE1", PlantedFault::PauseKeep);
}

/// The header bytes `G_InitNew` clamps (g_game.c:1386-1387, 1407-1412) start where the genuine
/// engine's level 0 starts, on E1M1, E1M9 and E1M1; the first test plays each whole. The bytes
/// without the clamp start nothing.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn the_demo_header_clamps_start_where_the_genuine_engine_starts() {
    let rows = SUITE.index_rows();
    for (name, raw, start) in [
        ("CLMP1M0", (1, 0), (1, 1)),
        ("CLMP1M10", (1, 10), (1, 9)),
        ("CLMP1E0", (0, 1), (1, 1)),
    ] {
        let i = SUITE.index_row(name);
        assert_eq!(
            (int(&i, "episode_byte"), int(&i, "map_byte")),
            raw,
            "{name}"
        );
        let first = |r: &&std::collections::BTreeMap<_, _>| r["item"] == name;
        let l = rows.of("L").iter().find(first).expect("an L row");
        assert_eq!((int(l, "episode"), int(l, "map")), start, "{name}");
        let (data, cmds, settings, parameters) = SUITE.item(name);
        let started = (i64::from(data.episode()), i64::from(settings.map));
        assert_eq!((started, cmds.len()), (start, 35), "{name}");
        if raw.0 == 0 {
            let (files, _) = SUITE.bytes(name);
            let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
            let mode = ModeSetting::Force(SessionMode::Registered);
            let loaded = SessionData::load_episode_1_or_2(&refs, &[], mode, 0);
            assert!(matches!(loaded, Err(DataError::Episode(0))), "{loaded:?}");
        } else {
            let map = raw.1 as u8;
            let s = SessionSettings { map, ..settings };
            let e = Session::new_episode_bite_on_shadowed_body(data, s, parameters, 1).err();
            assert_eq!(e, Some(StartError::Domain), "{name}");
        }
    }
}

/// Retail Episode 1 data whose last `TEXTURE1` (`W_CheckNumForName` takes the last lump,
/// w_wad.c:376-386) has no `SKY3`: `G_DoLoadLevel` looks it up at every load in retail
/// (g_game.c:458-462) and `R_TextureNumForName` stops in `I_Error` (r_data.c:718-729), before the
/// first session row (the V row `nosky3`). The session refuses the data at its load, naming the
/// texture; without that WAD, and in registered, which makes no such lookup, the same files load.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn retail_data_without_sky3_stops_the_genuine_engine_and_is_refused_at_its_load() {
    let v = SUITE.place("nosky3", "CHAIN1R");
    let place = ["stream", "genuine_row", "dsim48_place"].map(|c| v[c].as_str());
    assert_eq!(place, ["session", "L:-1", "stop"]);
    assert_eq!(SUITE.mode_of("CHAIN1R"), SessionMode::Retail);
    let read = |file: &str| std::fs::read(inputs(INPUTS).join(file)).expect(file);
    let (mut files, lmp) = SUITE.bytes("CHAIN1R");
    let demo = read("NOSKY3R.lmp");
    assert_eq!(demo, lmp, "the data variant plays CHAIN1R's demo");
    let load = |files: &[Vec<u8>], mode| {
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let lumps = [("NOSKY3R.lmp", demo.as_slice())];
        SessionData::load_episode_1_or_2(&refs, &lumps, ModeSetting::Force(mode), 1)
    };
    assert!(load(&files, SessionMode::Retail).is_ok(), "its own data");
    files.push(read("e1nosky3.wad"));
    let r = load(&files, SessionMode::Retail);
    assert!(
        matches!(&r, Err(DataError::Resources(ResourceError::TextureNotFound(n))) if n == "SKY3"),
        "{r:?}"
    );
    assert!(load(&files, SessionMode::Registered).is_ok(), "registered");
}
