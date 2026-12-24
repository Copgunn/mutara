//! The end of a session demo in `Configuration::EpisodeSessionBiteOnShadowedBody` against the
//! genuine linuxdoom-1.10 engine: the items of `tools/reference/demo_end_goldens.py` (genuine
//! engine and independent DSIM49 encoder; no Rust output feeds an expectation). All but two
//! ([`IDLE`]) end with a game action or a reborn pending, which the `G_Ticker` that
//! reads the marker runs first (g_game.c:611-667) and `Session::end_demo` follows. The comparison is
//! the harness of `m7a_session.rs`, copied by `build.rs` with the demo's end after the last tic and
//! the state it leaves (the X row of `tools/reference/demo_end_state.py`); this file adds the planted
//! fault, the end's contract and the refused load sound. The inputs are generated, never committed
//! (`demo_end_goldens.py --inputs DIR`, then `DEMO_END_INPUTS=DIR`); every test here is ignored
//! without them.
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

/// The items whose demo ends with nothing pending: paused in a level, and in a running intermission.
const IDLE: [&str; 2] = ["ENDPAU1", "ENDINT1"];

/// With the planted fault `DemoEndStops` (the end of the demo runs nothing, as the altered genuine
/// engine `demoend` of `tools/reference/demo_end_goldens.py`), every item first differs where
/// that engine does (`V` rows): in the session stream, at the marker's tic, and nowhere earlier.
/// The [`IDLE`] items have no `V` row and do not differ.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_planted_fault_is_caught_at_the_variants_places() {
    let v = Rows::parse(&read("demo_end_session.txt"));
    for (name, _) in ITEMS {
        let place = v.of("V").iter().find(|r| r["item"] == name);
        assert_eq!(place.is_none(), IDLE.contains(&name), "V demoend {name}");
        let tics = int(&index_row(name), "tics");
        let o = Opts {
            fault: Some(PlantedFault::DemoEndStops),
            ..Opts::default()
        };
        let d = drive(name, &o);
        assert_eq!(d.refusal, None, "{name}");
        let Some(place) = place else {
            assert_eq!(d.first, BTreeMap::new(), "{name}");
            continue;
        };
        assert_eq!(place["stream"], "session", "{name}");
        assert_eq!(d.first.get("session").map(|f| f.0), Some(tics), "{name}");
        assert!(
            d.first.values().all(|f| f.0 == tics),
            "{name}: {:?}",
            d.first
        );
    }
}

/// `paused`, `mus_paused`, `didsecret` and `secretexit` after the end equal the genuine engine's
/// after the marker's action, for every item but ENDSAW1, whose end the session refuses, and the
/// comparison fails when any one of the four, or the tic, is wrong. The items leave each of the four both set and clear.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_state_the_end_leaves_equals_the_genuine_engines() {
    let mut seen = std::collections::BTreeSet::new();
    for (name, _) in ITEMS {
        let (mut s, tics) = played(name);
        s.end_demo().expect("the end");
        let (tic, got) = (tics as i64, end_state(&s));
        assert_eq!(end_row(name, tic, got), Ok(1), "{name}");
        assert!(end_row(name, tic + 1, got).is_err(), "{name}");
        for k in 0..4 {
            let mut wrong = got;
            wrong[k] = !wrong[k];
            assert!(end_row(name, tic, wrong).is_err(), "{name}: value {k}");
            seen.insert((k, got[k]));
        }
    }
    assert_eq!(seen.len(), 8, "{seen:?}");
    eprintln!("the end's four values compared on {} items", ITEMS.len());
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
        ("ENDVCS1", DemoEndKind::Victory, GameState::Finale),
        ("ENDINT1", DemoEndKind::Nothing, GameState::Intermission),
        ("ENDWD1", wd, level),
        ("ENDPWD1", wd, level),
        ("ENDREB2", DemoEndKind::Reborn, level),
        ("ENDREB1", DemoEndKind::Reborn, level),
        ("ENDRBX1", DemoEndKind::Reborn, level),
        ("ENDRBS1", DemoEndKind::Reborn, level),
        ("ENDDED1", DemoEndKind::WorldDone { map: 4 }, level),
        ("ENDWS1", DemoEndKind::WorldDone { map: 4 }, level),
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

/// One more command of a played session, each melt stepped through (`BT_ATTACK` held on even
/// tics, the intermission's accelerate, wi_stuff.c).
fn more(s: &mut Session, tic: u64) {
    let buttons = u8::from(tic % 2 == 0);
    s.tic_finale_and_melt(TicCommand {
        buttons,
        ..TicCommand::default()
    })
    .expect("a tic");
    while s.melt_in_progress() {
        s.melt_step(&mut Frame::new()).expect("a melt step");
    }
}

/// Pins `secretexit` after the end (g_game.c:1002-1018, written only by an exit): a normal exit's
/// `false` stands after the victory (`pending_action`'s victory arm) and after a world-done load
/// (`load_at_end`'s exit rewrite).
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_normal_exit_leaves_secretexit_false_after_the_end() {
    for name in ["ENDVIC2", "ENDWD1"] {
        let (mut s, _) = played(name);
        s.end_demo().expect("the end");
        assert!(!s.secretexit(), "{name}");
    }
}

/// Pins `pending_action`'s world-done guard: a demo that ends in the intermission before its
/// last tic has nothing pending (g_game.c:611-652 runs a pending action only), and a world-done
/// load comes only with `ga_worlddone` (8).
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_end_in_a_running_intermission_runs_nothing() {
    let (mut s, tics) = played("ENDEX1");
    more(&mut s, 1);
    assert_eq!(
        (s.gamestate(), s.gameaction()),
        (GameState::Intermission, 0)
    );
    assert_eq!(s.end_demo().expect("the end").kind, DemoEndKind::Nothing);
    assert_eq!(s.gametic(), tics + 1);
}

/// Pins `didsecret` across a world-done load (`load_at_end`'s reborn guard; g_game.c:815 clears
/// it only in `G_PlayerReborn`): the end after the secret map's intermission keeps it.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_world_done_end_keeps_didsecret() {
    let (mut s, _) = played("ENDM9E1");
    for t in 0..2000 {
        if s.gameaction() == 8 {
            break;
        }
        more(&mut s, t);
    }
    assert_eq!(s.gameaction(), 8);
    assert!(s.didsecret());
    let kind = s.end_demo().expect("the end").kind;
    assert!(matches!(kind, DemoEndKind::WorldDone { .. }));
    assert!(s.didsecret());
}

/// A refusal value of the session.
type Refusal = doom_game::session::Refusal;
