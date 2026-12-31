//! The session doom-play runs, on Episode 2, against the genuine linuxdoom-1.10 engine
//! (`tests/reference/episode2_session.txt` and `episode2_session/`, the DSIM49 captures, made by
//! `tools/reference/episode2_session_goldens.py`; the other streams are in `m7a_session/`). The
//! harness is `episode_session/mod.rs`. The inputs are generated, never committed:
//! `python3 tools/reference/episode2_session_goldens.py --inputs DIR`, then
//! `EPISODE2_SESSION_INPUTS=DIR`; every test here is ignored without them.
mod episode_session;

use doom_game::app::PAUSE_COMMAND;
use doom_game::input::keys::{KEY_PAUSE, KEY_UPARROW};
use doom_game::session::demo::{EpisodeDemo, replay_finale_and_melt};
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{
    DataError, ModeSetting, PlantedFault, Session, SessionData, SessionMode, SessionSettings,
    SessionWitness, StartError,
};
use doom_render::f_finale::{E1TEXT, E2TEXT};
use doom_render::{
    Frame, GameState, ResourceError, SessionError, WiFault, wi_stuff::IntermissionLoadError,
};
use doom_sim::GameParameters;
use episode_session::m6a::{int, root};
use episode_session::{
    Opts, Suite, caught, caught_at_capture, drive, dsim49, episode_2_app, equal_every_stream,
    equal_when_restored, finale, generated, one_tic, start,
};
use std::path::PathBuf;
use std::sync::Arc;

const INPUTS: &str = "EPISODE2_SESSION_INPUTS";

/// The items and their IWADs (`tools/reference/e2_wad.py`, `m7a_session_wad.py`).
const ITEMS: [(&str, &str); 16] = [
    ("E2START", "start"),
    ("E2STARTR", "start"),
    ("CHAIN2", "epi"),
    ("CHAIN2S", "m7sky"),
    ("CHAIN2R", "m7sky"),
    ("SECRET2", "epi"),
    ("BOSSE2M8", "boss"),
    ("BOSSE8R", "boss"),
    ("SWBLUE", "epi"),
    ("SWBLUER", "epi"),
    ("PAUSE2", "m7pse"),
    ("REBORN2", "m7rbn"),
    ("FINALE2", "m7fin"),
    ("CLAMPM0", "epi"),
    ("CLAMPM10", "epi"),
    ("CLAMPE0", "m7clmp"),
];

const SUITE: Suite = Suite {
    root: || root("tests/reference"),
    index: "episode2_session.txt",
    streams: "m7a_session",
    captures: ("episode2_session", "dsim49"),
    digest: dsim49,
    files: |name| generated(INPUTS, &ITEMS, name),
    demo_end: false,
    unrendered: &["CLAMPM0", "CLAMPM10", "CLAMPE0"],
};

/// Every item at screen size 10, and CHAIN2S at 11, equals every genuine stream to the end of its
/// demo: the E2M8 items through the finale's text and art screen, FINALE2 into the text after
/// E2M7's intermission, REBORN2 through its reload of E2M2, PAUSE2 through its paused tics.
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS (episode2_session_goldens.py --inputs DIR)"]
fn every_genuine_stream_is_equal() {
    let runs = ITEMS.iter().map(|i| (i.0, 10)).chain([("CHAIN2S", 11)]);
    let total = equal_every_stream(&SUITE, runs);
    eprintln!("Episode 2 session totals: {total:?}");
}

/// The items that reach each game state, saved and restored before every tic and melt step, follow
/// every genuine stream; states are saved in a level, the intermission, the finale and a melt.
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS (episode2_session_goldens.py --inputs DIR)"]
fn a_session_restored_before_every_tic_follows_the_genuine_session() {
    let items = [
        "CHAIN2", "SECRET2", "PAUSE2", "BOSSE2M8", "BOSSE8R", "REBORN2", "FINALE2",
    ];
    let kinds = equal_when_restored(&SUITE, items);
    assert!(kinds.iter().all(|&n| n > 0), "{kinds:?}");
}

/// The planted faults of the chain, the intermission, the sky, the finale and the music are caught
/// where the altered genuine engines first differ (V rows). The sky's fault is the other mode's
/// rule (g_game.c:458-468). `mondo` stops the genuine engine at `WI_loadData`'s lookup of WIA10800
/// (wi_stuff.c:1614-1615), and the session refuses that tic, typed, equal up to it.
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS (episode2_session_goldens.py --inputs DIR)"]
fn the_planted_faults_are_caught_at_the_altered_engines_places() {
    use PlantedFault as P;
    let node = WiFault::Node {
        node: 8,
        xy: [235, 150],
    };
    for (variant, item, fault) in [
        ("parsrow", "CHAIN2", P::EpisodeOnePars),
        ("parsrow", "SECRET2", P::EpisodeOnePars),
        ("victory8", "BOSSE2M8", P::VictoryAsIntermission),
        ("epsd", "CHAIN2", P::EpisodeZero),
        ("animdraw", "CHAIN2", P::LevelAnimationDraws),
        ("hack7", "SECRET2", P::AnimationSevenNotHeld),
        ("lnodes", "SECRET2", P::Intermission(node)),
        ("e1text", "BOSSE2M8", finale("SFLR6_1", E1TEXT, "VICTORY2")),
        ("e1text", "BOSSE8R", finale("SFLR6_1", E1TEXT, "VICTORY2")),
        ("e2flat", "BOSSE2M8", finale("FLOOR4_8", E2TEXT, "VICTORY2")),
        ("victory2", "BOSSE2M8", finale("SFLR6_1", E2TEXT, "HELP2")),
        ("victoryr", "BOSSE8R", finale("SFLR6_1", E2TEXT, "CREDIT")),
        ("music", "E2START", P::EpisodeOneMusic),
        ("music", "CHAIN2", P::EpisodeOneMusic),
        ("music", "SECRET2", P::EpisodeOneMusic),
    ] {
        let fault = Some(fault);
        let o = Opts {
            fault,
            ..Opts::default()
        };
        caught(&SUITE, variant, item, o);
    }
    for (variant, item, mode) in [
        ("sky2", "E2START", SessionMode::Retail),
        ("sky2", "CHAIN2S", SessionMode::Retail),
        ("plut", "E2STARTR", SessionMode::Registered),
        ("plut", "CHAIN2R", SessionMode::Registered),
    ] {
        let mode = Some(mode);
        let o = Opts {
            mode,
            ..Opts::default()
        };
        caught(&SUITE, variant, item, o);
    }
    caught_at_capture(&SUITE, "pause_keep", "PAUSE2", P::PauseKeep);
    caught_at_capture(&SUITE, "e2next", "SECRET2", P::SecretReturnToFour);
    let o = Opts {
        fault: Some(P::Intermission(WiFault::NoMondoHack)),
        ..Opts::default()
    };
    let d = drive(&SUITE, "CHAIN2", &o);
    let missing = ResourceError::LumpNotFound("WIA10800".into());
    let load = SessionError::Load(IntermissionLoadError::Resource(missing));
    let row = SUITE.place("mondo", "CHAIN2")["genuine_row"].clone();
    let tic = row.strip_prefix("G:").expect("a G row").parse().unwrap();
    assert_eq!(d.refusal, Some((tic, SessionWitness::Display(load))));
    assert!(d.first.is_empty(), "mondo: equal up to the stop: {d:?}");
}

/// The header bytes `G_InitNew` clamps (g_game.c:1386-1387, 1407-1412) start where the genuine
/// engine's level 0 starts: map 0 on E2M1, map 10 on E2M9 and episode 0 on E1M1; the first test
/// plays each whole. The bytes without the clamp start nothing, where the engines without it stop
/// before the first level (the V rows' `L:-1`).
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS (episode2_session_goldens.py --inputs DIR)"]
fn the_demo_header_clamps_start_where_the_genuine_engine_starts() {
    let rows = SUITE.index_rows();
    for (name, variant, raw) in [
        ("CLAMPM0", "mapclamp", (2, 0)),
        ("CLAMPM10", "mapclamp9", (2, 10)),
        ("CLAMPE0", "epclamp", (0, 1)),
    ] {
        let i = SUITE.index_row(name);
        assert_eq!(
            (int(&i, "episode_byte"), int(&i, "map_byte")),
            raw,
            "{name}"
        );
        let first = |r: &&std::collections::BTreeMap<_, _>| r["item"] == name;
        let l = rows.of("L").iter().find(first).expect("an L row");
        let (data, cmds, settings, parameters) = SUITE.item(name);
        let start = (i64::from(data.episode()), i64::from(settings.map));
        assert_eq!(start, (int(l, "episode"), int(l, "map")), "{name}");
        assert_eq!(cmds.len(), 35, "{name}");
        let v = SUITE.place(variant, name);
        let place = ["stream", "genuine_row", "dsim48_place"].map(|c| v[c].as_str());
        assert_eq!(place, ["session", "L:-1", "stop"], "{name}");
        if raw.0 == 0 {
            let (files, _) = SUITE.bytes(name);
            let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
            let mode = ModeSetting::Force(SessionMode::Registered);
            let loaded = SessionData::load_episode_1_or_2(&refs, &[], mode, 0);
            assert!(matches!(loaded, Err(DataError::Episode(0))), "{loaded:?}");
        } else {
            let map = raw.1 as u8;
            let s = SessionSettings { map, ..settings };
            let e = Session::new_episode_bite_on_shadowed_body(data, s, parameters, 2).err();
            assert_eq!(e, Some(StartError::Domain), "{name}");
        }
    }
}

/// The app records an Episode 2 session (Rust-only, through doom-play's loader): in each mode,
/// E2M1 walked to its exit with a pause in the level and one in the intermission (Nightmare with
/// `-respawn` and `-fast` in registered, skill 3 in retail). The demo's name and header hold the
/// episode, the skill and the parameters (g_game.c:1555-1566), its commands the three pauses
/// (g_game.c:426-430), and it replays through a fresh session to the same `DSES` 6 state; a restart
/// is a fresh session of the same settings with an empty recording.
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS (episode2_session_goldens.py --inputs DIR)"]
fn the_app_records_an_episode_session_that_replays_in_both_modes() {
    let (files, _) = SUITE.bytes("PAUSE2");
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    let state = |s: &Session| s.save_v6().expect("saveable").encode();
    for (mode, skill, p) in [
        (SessionMode::Registered, 4, both),
        (SessionMode::Retail, 3, GameParameters::default()),
    ] {
        let (mut app, mut host) = episode_2_app(&files, mode, 1, skill, p);
        let mut held = false;
        for t in 0..170 {
            let up = t < 20 || (36..120).contains(&t);
            if up != held {
                app.key(KEY_UPARROW, up, &mut host);
                held = up;
            }
            if [20, 36, 130].contains(&t) {
                app.key(KEY_PAUSE, true, &mut host);
                app.key(KEY_PAUSE, false, &mut host);
            }
            one_tic(&mut app, &mut host);
        }
        let played = app.session().expect("a session");
        let reached = (played.gamestate(), played.map());
        assert_eq!(reached, (GameState::Intermission, 1));
        let pauses: Vec<usize> = (app.recorder().commands().iter().enumerate())
            .filter_map(|(t, c)| (c.buttons == PAUSE_COMMAND).then_some(t))
            .collect();
        assert_eq!(pauses, [20, 36, 130], "{mode:?}");
        let (want, data) = (state(played), Arc::clone(played.data()));
        app.quit(&mut host);
        let (name, bytes) = host.saved.last().expect("a demo file").clone();
        let prefix = format!("E2M1-skill{skill}-{}-", mode.word());
        assert!(name.starts_with(&prefix), "{name}");
        let (r, f) = (u8::from(p.respawn), u8::from(p.fast));
        assert_eq!(bytes[..7], [110, skill, 2, 1, 0, r, f]);
        let demo = EpisodeDemo::parse_episode_1_or_2(&bytes, mode).expect("the episode reader");
        assert_eq!(demo.commands, app.recorder().commands());
        assert_eq!(demo.bytes().expect("written"), bytes);
        let settings = SessionSettings {
            map: 1,
            skill,
            screenblocks: 10,
        };
        let mut s = start(data.clone(), settings, p);
        assert_eq!(state(&s), state(&start(data.clone(), settings, p)));
        let end = replay_finale_and_melt(&mut s, &demo.commands, |_, _| {}, |_, _, _| {});
        assert_eq!((end, state(&s)), (None, want), "{mode:?}");
        app.restart(&mut host);
        let s = app.session().expect("restarted");
        assert_eq!(
            (s.gametic(), state(s)),
            (0, state(&start(data, settings, p)))
        );
        assert!(app.recorder().is_empty());
    }
}

/// Episode 2 seeds for the fuzz target `episode_dses6`, written to
/// `EPISODE_DSES6_FUZZ_SEEDS/episode_dses6` (nothing without it): the `DSES` 6 states of six items
/// every 150 tics, either side of each change of game state or pause, and at each melt's start. Each
/// seed decodes as an Episode 2 state; a level, the intermission, the finale, a melt and a paused
/// tic are each saved at least once, and a refused tic fails the writer.
#[test]
#[ignore = "needs EPISODE2_SESSION_INPUTS and EPISODE_DSES6_FUZZ_SEEDS"]
fn write_episode_2_dses_6_fuzz_seeds() {
    let Some(dir) = std::env::var_os("EPISODE_DSES6_FUZZ_SEEDS") else {
        return;
    };
    let dir = PathBuf::from(dir).join("episode_dses6");
    std::fs::create_dir_all(&dir).expect("seed directory");
    let mut seen = [0usize; 5];
    let mut save = |s: &Session, tag: String| {
        let bytes = s.save_v6().expect("saveable").encode();
        let kind = match (s.melt_in_progress(), s.gamestate()) {
            (true, _) => 3,
            (_, GameState::Level) => 0,
            (_, GameState::Intermission) => 1,
            (_, GameState::Finale) => 2,
        };
        seen[kind] += 1;
        seen[4] += usize::from(s.paused());
        let decoded = SessionStateV6::decode(&bytes).expect("a seed decodes");
        assert_eq!(decoded.episode, 2, "{tag}");
        std::fs::write(dir.join(tag), &bytes).expect("seed");
    };
    let key = |s: &Session| (s.gamestate(), s.paused());
    for name in [
        "CHAIN2", "CHAIN2R", "SECRET2", "PAUSE2", "BOSSE2M8", "REBORN2",
    ] {
        let (data, cmds, settings, parameters) = SUITE.item(name);
        // A first run finds the tics before which the state or the pause changes.
        let mut keys = Vec::new();
        for write in [false, true] {
            let mut s = start(data.clone(), settings, parameters);
            for (t, &c) in cmds.iter().enumerate() {
                if write {
                    let changes = |t: usize| t > 0 && t < keys.len() && keys[t] != keys[t - 1];
                    if t % 150 == 0 || changes(t) || changes(t + 1) {
                        save(&s, format!("{name}_{t}"));
                    }
                } else {
                    keys.push(key(&s));
                }
                s.tic_finale_and_melt(c).expect("a tic");
                if write && s.melt_in_progress() {
                    save(&s, format!("{name}_{t}_melt"));
                }
                while s.melt_in_progress() {
                    s.melt_step(&mut Frame::new()).expect("a melt step");
                }
            }
        }
    }
    eprintln!("Episode 2 seeds, level, intermission, finale, melt, paused: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}
