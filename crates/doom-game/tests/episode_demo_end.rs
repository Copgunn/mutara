//! The end of a session demo in the episode session that admits Episode 1
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`) against the genuine linuxdoom-1.10 engine:
//! the items of `tools/reference/demo_end_goldens.py` (`tests/reference/demo_end_session.txt` and
//! `tests/reference/demo_end_session/`, from the genuine engine and the independent DSIM49
//! encoder; no Rust output feeds an expectation), each ending on a tic after which a game action
//! or a reborn is pending: an exit, a secret exit, the secret map's exit and the victory in both
//! episodes, the intermission's end in both, and a reborn in Episode 2. The `G_Ticker` that reads
//! the marker runs that action before it reads the command (g_game.c:611-667), and
//! `Session::end_demo` follows it.
//!
//! The comparison is the Episode 2 session harness of `m7a_session.rs`, written once more by
//! `build.rs` with the demo's end after the last tic: every item at every tic and at its end, each
//! stream against its golden, and every item saved as `DSES` 6 and restored before every tic and
//! melt step. This file adds the planted fault of the session that stops at the marker, caught
//! where the altered genuine engine `demoend` first differs, and the end's own contract.
//!
//! The inputs are generated, never committed: `python3 tools/reference/demo_end_goldens.py
//! --inputs DIR`, then `DEMO_END_INPUTS=DIR`. Every test here is ignored without it.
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

/// `Session::end_demo` (Rust-only): what each item's end ran, and the end ends the session: a
/// later tic, a melt step, a second end and a save are refused; a configuration before the
/// episode session refuses the end with nothing changed.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_demo_end_runs_the_pending_action_and_ends_the_session() {
    let kinds = [
        (
            "ENDEX1",
            DemoEndKind::Completion,
            GameState::Intermission,
            10,
        ),
        (
            "ENDEX2",
            DemoEndKind::Completion,
            GameState::Intermission,
            0,
        ),
        ("ENDVIC2", DemoEndKind::Victory, GameState::Finale, 0),
        (
            "ENDWD1",
            DemoEndKind::WorldDone { map: 2 },
            GameState::Level,
            0,
        ),
        ("ENDREB2", DemoEndKind::Reborn, GameState::Level, 0),
    ];
    for (name, kind, state, wi_draws) in kinds {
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
        let r = s.end_demo().expect("the end");
        assert_eq!(
            (r.tic, r.kind, r.wi_draws),
            (cmds.len() as u64, kind, wi_draws),
            "{name}"
        );
        assert_eq!((s.gamestate(), s.gameaction()), (state, 0), "{name}");
        assert_eq!(s.gametic(), cmds.len() as u64, "{name}: no tic ran");
        let ended = |e: Refusal| e.witness;
        assert_eq!(s.end_demo().map_err(ended), Err(SessionWitness::Ended));
        let tic = s.tic_finale_and_melt(TicCommand::default()).map_err(ended);
        assert_eq!(tic.err(), Some(SessionWitness::Ended), "{name}");
        let step = s.melt_step(&mut picture).map_err(ended);
        assert_eq!(step.err(), Some(SessionWitness::Ended), "{name}");
        let save = s.save_v6().err();
        assert!(
            matches!(save, Some(DsesError::NotSaveable)),
            "{name}: {save:?}"
        );
    }
    let (_, _, settings, parameters) = item("ENDEX1", 10, &Inputs::default()).expect("data");
    let (files, lmp) = files("ENDEX1", &Inputs::default());
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let lumps = [("ENDEX1.lmp", lmp.as_slice())];
    let setting = ModeSetting::Force(SessionMode::Registered);
    let data = Arc::new(SessionData::load_with(&refs, &lumps, setting).expect("data"));
    let mut s = Session::new_finale_and_melt_wire29(data, settings, parameters).expect("starts");
    let before = s.gametic();
    let e = s.end_demo().expect_err("another configuration");
    let w = SessionWitness::Configuration(Configuration::FinaleAndMeltWire29);
    assert_eq!((e.witness, s.ended(), s.gametic()), (w, None, before));
}

/// A refusal value of the session.
type Refusal = doom_game::session::Refusal;
