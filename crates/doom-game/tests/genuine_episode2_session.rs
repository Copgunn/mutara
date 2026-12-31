//! The session doom-play runs, on Episode 2, against the genuine linuxdoom-1.10 engine
//! (`tests/reference/episode2_session.txt` and `episode2_session/`, the DSIM49 captures, made by
//! `tools/reference/episode2_session_goldens.py`; the other streams are in `m7a_session/`). The
//! harness is `episode_session/mod.rs`. The inputs are generated, never committed:
//! `python3 tools/reference/episode2_session_goldens.py --inputs DIR`, then
//! `EPISODE2_SESSION_INPUTS=DIR`; every test here is ignored without them, but for the two of the
//! intermission's saved animations, which read the committed streams alone.
mod episode_session;

use doom_game::app::PAUSE_COMMAND;
use doom_game::input::keys::{KEY_PAUSE, KEY_UPARROW};
use doom_game::session::demo::{EpisodeDemo, replay_finale_and_melt};
use doom_game::session::intermission::{Anim, Intermission, Latches, WbPlayer, WbStart};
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
use doom_types::DoomRng;
use episode_session::table::{Row, Rows, int, list, root};
use episode_session::{
    Opts, Suite, caught, caught_at_capture, drive, dsim49, episode_2_app, equal_every_stream,
    equal_when_restored, finale, generated, one_tic, start,
};
use std::collections::BTreeMap;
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
/// rule (g_game.c:458-468). `mondo`'s altered engine ends in `I_Error` at `WI_loadData`'s lookup of
/// WIA10800 (wi_stuff.c:1610-1614, w_wad.c:405-406). With the fault planted the session refuses the
/// same tic, equal up to it; the type of that refusal is the port's own, no genuine row holds one.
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
        let first = |r: &&Row| r["item"] == name;
        let l = rows.of("L").iter().find(first).expect("an L row");
        let (data, cmds, settings, parameters) = SUITE.item(name);
        let start = (i64::from(data.episode()), i64::from(settings.map));
        assert_eq!(start, (int(l, "episode"), int(l, "map")), "{name}");
        assert_eq!(cmds.len(), 35, "{name}");
        let v = SUITE.place(variant, name);
        let place = ["stream", "genuine_row", "state_place"].map(|c| v[c].as_str());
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

/// The intermission's variables of a genuine J row and the `wminfo` of its tic's I row.
fn genuine_wi(j: &Row, i: &Row) -> (Intermission, WbStart) {
    let n = |r: &Row, k: &str| i32::try_from(int(r, k)).unwrap();
    let mut wi = Intermission {
        state: n(j, "state"),
        acceleratestage: n(j, "acceleratestage"),
        cnt: n(j, "cnt"),
        bcnt: n(j, "bcnt"),
        firstrefresh: n(j, "firstrefresh"),
        sp_state: n(j, "sp_state"),
        cnt_kills: n(j, "cnt_kills"),
        cnt_items: n(j, "cnt_items"),
        cnt_secret: n(j, "cnt_secret"),
        cnt_time: n(j, "cnt_time"),
        cnt_par: n(j, "cnt_par"),
        cnt_pause: n(j, "cnt_pause"),
        snl_pointeron: n(j, "snl_pointeron") != 0,
        ..Intermission::default()
    };
    let anims = list(j, "anim_ctr").into_iter().zip(list(j, "anim_nexttic"));
    for (a, (ctr, nexttic)) in wi.anims.iter_mut().zip(anims) {
        *a = Anim {
            ctr: ctr as i32,
            nexttic: nexttic as i32,
        };
    }
    let wbs = WbStart {
        epsd: n(i, "epsd"),
        didsecret: n(i, "didsecret") != 0,
        last: n(i, "last"),
        next: n(i, "next"),
        maxkills: n(i, "maxkills"),
        maxitems: n(i, "maxitems"),
        maxsecret: n(i, "maxsecret"),
        partime: n(i, "partime"),
        plyr: WbPlayer {
            skills: n(i, "skills"),
            sitems: n(i, "sitems"),
            ssecret: n(i, "ssecret"),
            stime: n(i, "stime"),
        },
    };
    (wi, wbs)
}
/// The genuine intermission of an item, by session tic.
fn genuine_intermission(name: &str) -> BTreeMap<i64, (Intermission, WbStart)> {
    let rows = Rows::parse(&SUITE.stream(&format!("{name}.session")));
    let of = |j: &Row| {
        let tic = int(j, "tic");
        (tic, genuine_wi(j, rows.at("I", tic).expect("an I row")))
    };
    rows.of("J").iter().map(of).collect()
}

/// The rule a saved intermission's animations must keep (`Intermission::reachable`) against the
/// genuine intermissions: it takes every J row of CHAIN2, SECRET2 and PAUSE2, and each bound on the
/// `bcnt` of the last `WI_initAnimatedBack` is exact, shown on both sides from genuine rows: at
/// least 2 in "you are here" and in the last ten tics, which begin 1 to 140 tics after it
/// (wi_stuff.c:730-769, 1335-1345, 1413-1422, 1470-1498). What the rule refuses is the port's own.
#[test]
fn the_animation_rule_takes_every_genuine_tic_and_its_bounds_are_exact() {
    let ok = |(wi, w): &(Intermission, WbStart)| wi.reachable(w) == Ok(());
    let mut rows = 0;
    for name in ["CHAIN2", "SECRET2", "PAUSE2"] {
        for (tic, x) in genuine_intermission(name) {
            assert!(ok(&x), "{name} tic {tic}: {:?}", x.0.reachable(&x.1));
            rows += 1;
        }
    }
    // `bcnt` and the reset's `nexttic`s `d` later: the same intermission reset `d` tics later.
    let shift = |(wi, w): &(Intermission, WbStart), d: i32| {
        let mut x = *wi;
        x.bcnt += d;
        x.anims[..9].iter_mut().for_each(|a| a.nexttic += d);
        (x, *w)
    };
    let (chain, secret) = (
        genuine_intermission("CHAIN2"),
        genuine_intermission("SECRET2"),
    );
    // "You are here" at its first tic (CHAIN2 77: bcnt 6, reset at 6): a reset at 2, not at 1.
    let snl = chain[&77];
    assert_eq!((snl.0.state, snl.0.bcnt, snl.0.cnt), (1, 6, 140));
    assert!(ok(&shift(&snl, -4)) && !ok(&shift(&snl, -5)));
    // The last ten tics (CHAIN2 118: bcnt 47, reset at 6): a reset at 2, not at 1.
    let ns = chain[&118];
    assert_eq!((ns.0.state, ns.0.bcnt, ns.0.anims[1].nexttic), (-1, 47, 7));
    assert!(ok(&shift(&ns, -4)) && !ok(&shift(&ns, -5)));
    // Begun 2 tics after the reset (SECRET2 326: bcnt 121, cnt 10, reset at 119): 1, not 0.
    let mut x = secret[&326];
    assert_eq!(
        (x.0.state, x.0.bcnt, x.0.cnt, x.0.anims[0].nexttic),
        (-1, 121, 10, 120)
    );
    x.0.cnt = 9;
    assert!(ok(&x));
    x.0.cnt = 8;
    assert!(!ok(&x));
    // 140 tics after it, not 141: CHAIN2's "you are here" run out with no press.
    let (mut wi, w) = snl;
    let (mut latches, mut rng) = (Latches::default(), DoomRng::default());
    while wi.state == 1 {
        wi.ticker(&w, 0, &mut latches, &mut rng);
        assert!(ok(&(wi, w)), "bcnt {}", wi.bcnt);
    }
    assert_eq!((wi.bcnt, wi.cnt), (146, 10));
    wi.ticker(&w, 0, &mut latches, &mut rng);
    assert!(ok(&(wi, w)));
    wi.cnt = 10;
    assert!(!ok(&(wi, w)));
    // SECRET2 119 (the last ten tics begun at bcnt 49, reset at 8) read as reset at 0 or at 49.
    let as_reset = |ctr: [i32; 9], nexttic: [i32; 9]| {
        let mut x = secret[&119];
        for (k, a) in x.0.anims[..9].iter_mut().enumerate() {
            *a = Anim {
                ctr: ctr[k],
                nexttic: nexttic[k],
            };
        }
        x
    };
    assert!(ok(&secret[&119]));
    let at0 = as_reset(
        [-1, -1, -1, -1, -1, -1, -1, 2, 0],
        [1, 1, 1, 1, 1, 1, 1, 56, 56],
    );
    assert!(!ok(&at0));
    assert!(!ok(&as_reset([-1; 9], [50; 9])));
    assert_eq!(rows, 354, "the J rows of the three items");
}

/// In "you are here" the rule takes the animations' reset from `cnt` and `bcnt` (`cnt` is set to
/// 140 by `WI_initShowNextLoc` and counts down as `bcnt` counts up, wi_stuff.c:756, 765): CHAIN2's
/// genuine J row at tic 77 is taken, and the same state with `cnt` one lower, which no tic leaves
/// with these animations (their reset was one tic later), is not.
#[test]
fn a_you_are_here_state_whose_count_disagrees_with_its_animations_is_refused() {
    let (wi, w) = genuine_intermission("CHAIN2")[&77];
    assert_eq!((wi.state, wi.cnt), (1, 140));
    assert_eq!(wi.reachable(&w), Ok(()));
    let mut off = wi;
    off.cnt -= 1;
    assert!(off.reachable(&w).is_err());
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
