//! Episode 1 in the episode session that plays a bite on a shadowed player body
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`, `DSES` version 6) against the genuine
//! linuxdoom-1.10 Episode 1 session goldens (`tests/reference/episode1_session.txt` and
//! `tests/reference/episode1_session/`, written by `tools/reference/episode1_session_goldens.py`
//! from the genuine engine and the independent DSIM49 encoder; no Rust output feeds an
//! expectation).
//!
//! The comparison is the Episode 2 session harness of `m7a_session.rs`, written a third time by
//! `build.rs` for Episode 1: every item at every tic, each stream against its golden (the session
//! rows, the DSIM49 capture, the frame at screen size 10 and CHAIN1's also at 11, the sound rows,
//! the E2 stream's sky and music rows and PAUSE1's paused frames and music calls), a finished run
//! holding every genuine row; and every item saved as `DSES` 6 and restored before every tic and
//! melt step. This file adds the planted faults, caught where the altered genuine engines first
//! differ, the demo header's clamps and the retail data without `SKY3` that stops the genuine
//! engine at its first load.
//!
//! The inputs are generated, never committed: `python3 tools/reference/episode1_session_goldens.py
//! --inputs DIR`, then `EPISODE1_SESSION_INPUTS=DIR`. Every test here is ignored without it.
#![allow(
    dead_code,
    unused_imports,
    reason = "the harness's helpers and imports serve its tests left out too"
)]

use doom_game::session::state_v6::SessionStateV6;

#[cfg(not(feature = "generated-harnesses"))]
compile_error!(
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no copy of the harness and these comparisons would not run"
);
include!(concat!(env!("OUT_DIR"), "/episode1_session_genuine.rs"));

/// The planted faults of the victory, the finale, the intermission and the pause are caught where
/// the altered genuine engines of `tools/reference/episode1_session_goldens.py` first differ
/// (`V` rows): the same stream, the same tic, the same row kind for a session row, and for
/// `pause_keep` the same DSIM49 capture with the altered engine's digest.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn the_planted_faults_are_caught_at_the_variants_places() {
    let v = Rows::parse(&read("episode1_session.txt"));
    let place = |variant: &str, item: &str| {
        let r = (v.of("V").iter()).find(|r| r["variant"] == variant && r["item"] == item);
        r.unwrap_or_else(|| panic!("V {variant} {item}")).clone()
    };
    let at = |fault| Opts {
        fault: Some(fault),
        ..Opts::default()
    };
    let node = WiFault::Node {
        node: 8,
        xy: [71, 16],
    };
    let cases = [
        ("victory8", "BOSS1", PlantedFault::VictoryAsIntermission),
        ("e2text", "BOSS1", finale("FLOOR4_8", E2TEXT, "HELP2")),
        ("e1flat", "BOSS1", finale("SFLR6_1", E1TEXT, "HELP2")),
        ("help2", "BOSS1", finale("FLOOR4_8", E1TEXT, "VICTORY2")),
        ("credit", "BOSS1R", finale("FLOOR4_8", E1TEXT, "HELP2")),
        ("lnodes1", "SECRET1", PlantedFault::Intermission(node)),
    ];
    for (variant, item, fault) in cases {
        let p = place(variant, item);
        let stream = match p["stream"].as_str() {
            "session" => "session",
            "frames" => "frames",
            s => panic!("{variant}: stream {s}"),
        };
        let (kind, tic) = p["genuine_row"].split_once(':').unwrap();
        let tic: i64 = tic.parse().unwrap();
        let d = drive(
            item,
            &Opts {
                until: Some(stream),
                ..at(fault)
            },
        );
        let (t, what) = (d.first.get(stream))
            .unwrap_or_else(|| panic!("{variant} on {item}: not caught: {d:?}"));
        assert_eq!(*t, tic, "{variant} on {item}: {what}");
        // A session row: its kind; a frame: a level frame (F) or another (G, or Y for a finale
        // frame in the rendered stream).
        let frame = if kind == "F" {
            "level frame"
        } else {
            "game state"
        };
        assert!(
            match stream {
                "frames" => what.starts_with(frame),
                _ => what.starts_with(kind),
            },
            "{variant} on {item}: {what}"
        );
        eprintln!("planted {variant}: {item} caught at {stream} {kind}:{tic} ({what})");
    }
    // `pause_keep`: the first DSIM49 capture that differs (level:capture, `dsim48_place`) with
    // the altered engine's digest. A later level's capture 0 is inside its load tic, unseen by
    // the session, whose first view is then capture 1 (`dsim48_seen_sha256`).
    let p = place("pause_keep", "PAUSE1");
    let d = drive("PAUSE1", &at(PlantedFault::PauseKeep));
    let (_, got) = d.first.get("capture").expect("pause_keep").clone();
    let want = match p["dsim48_place"].as_str() {
        "1:0" => format!("1:1 {}", p["dsim48_seen_sha256"]),
        l => format!("{l} {}", p["dsim48_variant_sha256"]),
    };
    assert_eq!(got, want, "pause_keep on PAUSE1");
    eprintln!("planted pause_keep: PAUSE1 caught at DSIM49 {got}");
}

/// The three header-clamp items hold bytes `G_InitNew` clamps (g_game.c:1386-1387, 1407-1412):
/// the episode session's reader starts each where the genuine engine's level 0 starts, episode 1
/// on map 1, 9 and 1, and the unclamped values start nothing. Each clamped start then equals every
/// genuine stream in `the_episode_session_equals_every_genuine_stream`; CLMP1E0's start, episode
/// 1, was refused by the Episode 2 session's reader and now plays.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn the_demo_header_clamps_start_episode_1_where_the_genuine_engine_starts() {
    let index = Rows::parse(&read("episode1_session.txt"));
    for (name, raw, start) in [
        ("CLMP1M0", (1, 0), (1, 1)),
        ("CLMP1M10", (1, 10), (1, 9)),
        ("CLMP1E0", (0, 1), (1, 1)),
    ] {
        let i = index_row(name);
        assert_eq!(
            (int(&i, "episode_byte"), int(&i, "map_byte")),
            raw,
            "{name}"
        );
        let l = (index.of("L").iter())
            .find(|r| r["item"] == name && int(r, "level") == 0)
            .expect("an L row");
        assert_eq!((int(l, "episode"), int(l, "map")), start, "{name}");
        let (data, cmds, settings, parameters) = item(name, 10, &Inputs::default()).unwrap();
        assert_eq!((data.episode(), settings.map), (1, start.1 as u8), "{name}");
        assert_eq!(cmds.len(), 35, "{name}");
        let refs: Vec<Vec<u8>> = files(name, &Inputs::default()).0;
        let refs: Vec<&[u8]> = refs.iter().map(Vec::as_slice).collect();
        let setting = ModeSetting::Force(SessionMode::Registered);
        let loaded = SessionData::load_episode_1_or_2(&refs, &[], setting, raw.0 as u8);
        let s = SessionSettings {
            map: raw.1 as u8,
            ..settings
        };
        match raw {
            (0, _) => assert!(matches!(loaded, Err(DataError::Episode(0))), "{name}"),
            _ => assert_eq!(
                Session::new_episode_bite_on_shadowed_body(data, s, parameters, 1).err(),
                Some(StartError::Domain),
                "{name}"
            ),
        }
        eprintln!(
            "{name}: header {raw:?} starts episode {} map {}",
            start.0, start.1
        );
    }
}

/// Retail Episode 1 data whose last `TEXTURE1` has no `SKY3` (CHAIN1R's WADs and demo with
/// `e1nosky3.wad` loaded last; `W_CheckNumForName` takes the last lump, w_wad.c:376-386, read by
/// `R_InitTextures`, r_data.c:463). In retail `G_DoLoadLevel`'s `pack_plut` test (equal to
/// `retail`, doomdef.h:38-57) looks up `SKY3` at every load (g_game.c:458-462), and
/// `R_TextureNumForName` stops in `I_Error` when it is missing (r_data.c:718-729): the genuine
/// engine prints "R_TextureNumForName: SKY3 not found" before writing its first session row, the
/// `V` row `nosky3` (a stop at CHAIN1R's `L` row of tic -1). The episode session refuses the same
/// data when it loads, naming the texture, so no session starts; without the PWAD, and in
/// registered, which makes no `SKY3` lookup, the same files load.
#[test]
#[ignore = "needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)"]
fn retail_episode_1_data_without_sky3_stops_the_genuine_engine_and_is_refused_at_its_load() {
    let index = Rows::parse(&read("episode1_session.txt"));
    let v = (index.of("V").iter())
        .find(|r| r["variant"] == "nosky3")
        .expect("the V row nosky3");
    let place = ["item", "stream", "genuine_row", "dsim48_place"].map(|c| v[c].as_str());
    assert_eq!(place, ["CHAIN1R", "session", "L:-1", "stop"]);
    assert_eq!(index_row("CHAIN1R")["mode"], "retail");
    let (mut files, lmp) = files("CHAIN1R", &Inputs::default());
    let demo = std::fs::read(inputs().join("NOSKY3R.lmp")).expect("NOSKY3R.lmp");
    assert_eq!(demo, lmp, "the data variant plays CHAIN1R's demo");
    let load = |files: &[Vec<u8>], mode| {
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let lumps: [(&str, &[u8]); 1] = [("NOSKY3R.lmp", &demo)];
        SessionData::load_episode_1_or_2(&refs, &lumps, ModeSetting::Force(mode), 1)
    };
    assert!(
        load(&files, SessionMode::Retail).is_ok(),
        "CHAIN1R's own data"
    );
    files.push(std::fs::read(inputs().join("e1nosky3.wad")).expect("e1nosky3.wad"));
    let r = load(&files, SessionMode::Retail);
    assert!(
        matches!(&r, Err(DataError::Resources(ResourceError::TextureNotFound(n))) if n == "SKY3"),
        "{r:?}"
    );
    assert!(load(&files, SessionMode::Registered).is_ok(), "registered");
    eprintln!("nosky3: the genuine engine stops at CHAIN1R's first load; the session: {r:?}");
}
