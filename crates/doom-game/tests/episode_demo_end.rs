//! The end of a session demo in `Configuration::EpisodeSessionBiteOnShadowedBody` against the
//! genuine linuxdoom-1.10 engine: the items of `tools/reference/demo_end_goldens.py` (genuine
//! engine and independent DSIM49 encoder; no Rust output feeds an expectation), each ending with
//! a game action or a reborn pending, which the `G_Ticker` that reads the marker runs first
//! (g_game.c:611-667) and `Session::end_demo` follows. The comparison is the harness of
//! `m7a_session.rs`, copied by `build.rs` with the demo's end after the last tic; this file adds
//! the planted fault, the end's contract and the refused load sound. The inputs are generated,
//! never committed (`demo_end_goldens.py --inputs DIR`, then `DEMO_END_INPUTS=DIR`); every test
//! here is ignored without them.
#![allow(
    dead_code,
    unused_imports,
    reason = "the harness's helpers and imports serve its tests left out too"
)]

use doom_game::session::demo_end::DemoEndKind;
use doom_game::session::state_v6::SessionStateV6;

#[cfg(not(feature = "generated-harnesses"))]
compile_error!(
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no copy of the harness and these comparisons would not run"
);
include!(concat!(env!("OUT_DIR"), "/episode_demo_end.rs"));

/// With the planted fault `DemoEndStops` (the end of the demo runs nothing, as the altered genuine
/// engine `demoend` of `tools/reference/demo_end_goldens.py`), every item first differs where
/// that engine does (`V` rows): in the session stream, at the marker's tic, and nowhere earlier.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_planted_fault_is_caught_at_the_variants_places() {
    let v = Rows::parse(&read("demo_end_session.txt"));
    for (name, _) in ITEMS {
        let place = v.of("V").iter().find(|r| r["item"] == name);
        let place = place.unwrap_or_else(|| panic!("V demoend {name}"));
        assert_eq!(place["stream"], "session", "{name}");
        let tics = int(&index_row(name), "tics");
        let o = Opts {
            fault: Some(PlantedFault::DemoEndStops),
            ..Opts::default()
        };
        let d = drive(name, &o);
        assert_eq!(d.refusal, None, "{name}");
        assert_eq!(d.first.get("session").map(|f| f.0), Some(tics), "{name}");
        assert!(
            d.first.values().all(|f| f.0 == tics),
            "{name}: {:?}",
            d.first
        );
    }
}

/// The session after every command of `name`'s demo, each melt stepped through.
fn played(name: &str) -> (Session, u64) {
    let (data, cmds, settings, parameters) = item(name, 10, &Inputs::default()).expect("data");
    let episode = data.episode();
    let mut s = Session::new_episode_bite_on_shadowed_body(data, settings, parameters, episode)
        .expect("starts");
    let mut picture = Frame::new();
    for &cmd in &cmds {
        s.tic_finale_and_melt(cmd).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut picture).expect("a melt step");
        }
    }
    (s, cmds.len() as u64)
}

/// `Session::end_demo` (Rust-only): what each item's end ran, `WI_Start`'s draws on the display's
/// index (wi_stuff.c:514-528), `paused` and `mus_paused` cleared by a load (g_game.c:494;
/// s_sound.c:214), and the end ends the session: a later tic, a melt step, a second end and a
/// save are refused. The older episode session refuses the end with nothing changed.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_demo_end_runs_the_pending_action_and_ends_the_session() {
    let (wd, level) = (DemoEndKind::WorldDone { map: 2 }, GameState::Level);
    let kinds = [
        ("ENDEX1", DemoEndKind::Completion, GameState::Intermission),
        ("ENDEX2", DemoEndKind::Completion, GameState::Intermission),
        ("ENDVIC2", DemoEndKind::Victory, GameState::Finale),
        ("ENDWD1", wd, level),
        ("ENDPWD1", wd, level),
        ("ENDREB2", DemoEndKind::Reborn, level),
    ];
    for (name, kind, state) in kinds {
        let (mut s, tics) = played(name);
        assert_eq!(s.paused(), name == "ENDPWD1", "{name}");
        let index = s.display().random_index();
        let r = s.end_demo().expect("the end");
        let wi = if name == "ENDEX1" { 10 } else { 0 };
        assert_eq!((r.tic, r.kind, r.wi_draws), (tics, kind, wi), "{name}");
        assert_eq!(s.display().random_index(), index.wrapping_add(wi as u8));
        assert_eq!(
            (s.gamestate(), s.gameaction(), s.gametic()),
            (state, 0, tics)
        );
        let display = s.display().pause_fields().is_some_and(|p| p.paused);
        let music = s.sound().pause_fields().is_some_and(|p| p.mus_paused);
        assert_eq!(
            (s.paused(), display, music),
            (false, false, false),
            "{name}"
        );
        let ended = |e: Refusal| e.witness;
        assert_eq!(s.end_demo().map_err(ended), Err(SessionWitness::Ended));
        let tic = s.tic_finale_and_melt(TicCommand::default()).map_err(ended);
        assert_eq!(tic.err(), Some(SessionWitness::Ended), "{name}");
        let step = s.melt_step(&mut Frame::new()).map_err(ended);
        assert_eq!(step.err(), Some(SessionWitness::Ended), "{name}");
        let save = s.save_v6().err();
        assert!(matches!(save, Some(DsesError::NotSaveable)), "{name}");
    }
    let (_, _, settings, parameters) = item("ENDEX2", 10, &Inputs::default()).expect("data");
    let (files, lmp) = files("ENDEX2", &Inputs::default());
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let lumps = [("ENDEX2.lmp", lmp.as_slice())];
    let setting = ModeSetting::Force(SessionMode::Registered);
    let data = Arc::new(SessionData::load_episode(&refs, &lumps, setting, 2).expect("data"));
    let mut s = Session::new_episode(data, settings, parameters, 2).expect("starts");
    let e = s.end_demo().expect_err("another configuration");
    let w = SessionWitness::Configuration(Configuration::EpisodeSession);
    assert_eq!((e.witness, s.ended(), s.gametic()), (w, None, 0));
}

/// ENDSAW1: the load at its demo's end brings up a ready chainsaw, whose `sfx_sawup` the genuine
/// engine starts in `P_SetupLevel` (p_pspr.c:145-146). The session equals every genuine stream to
/// the marker and refuses the end there with `DemoEndLoadSound`, with nothing changed (the same
/// `DSES` 6 bytes) and the session not ended.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_demo_end_load_that_starts_a_sound_is_refused_with_nothing_changed() {
    let d = drive("ENDSAW1", &Opts::default());
    assert_eq!(d.first, BTreeMap::new());
    assert_eq!(d.refusal, Some((129, SessionWitness::DemoEndLoadSound)));
    let (mut s, tics) = played("ENDSAW1");
    let before = s.save_v6().expect("saveable").encode();
    let e = s.end_demo().expect_err("refused");
    assert_eq!((e.tic, e.witness), (tics, SessionWitness::DemoEndLoadSound));
    assert_eq!(s.save_v6().expect("saveable").encode(), before);
    assert_eq!(s.ended(), None);
}

/// A refusal value of the session.
type Refusal = doom_game::session::Refusal;
