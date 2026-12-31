//! The end of a session demo against the genuine linuxdoom-1.10 engine
//! (`tests/reference/demo_end_session.txt` and `demo_end_session/`, made by
//! `tools/reference/demo_end_goldens.py` with the independent DSIM49 encoder). All but two items
//! ([`IDLE`]) end with a game action or a reborn pending, which the `G_Ticker` that reads the
//! marker runs first (g_game.c:611-667) and `Session::end_demo` follows. The harness is
//! `episode_session/mod.rs`. The inputs are generated, never committed: `python3
//! tools/reference/demo_end_goldens.py --inputs DIR`, then `DEMO_END_INPUTS=DIR`; every test here is
//! ignored without them.
mod episode_session;

use doom_game::session::demo_end::DemoEndKind;
use doom_game::session::state::DsesError;
use doom_game::session::{PlantedFault, Refusal, Session, SessionWitness};
use doom_render::{Frame, GameState};
use doom_sim::TicCommand;
use episode_session::table::{int, root};
use episode_session::{
    Opts, Suite, drive, dsim49, end_row, end_state, equal_every_stream, equal_when_restored,
    generated, tic,
};
use std::collections::{BTreeMap, BTreeSet};

/// The items whose end the session follows, and their IWADs, then the one it refuses.
const ITEMS: [(&str, &str); 22] = [
    ("ENDEX1", "e1sky"),
    ("ENDSEC1", "e1sec"),
    ("ENDM9E1", "e1sec"),
    ("ENDVIC1", "e1end"),
    ("ENDWD1", "e1sky"),
    ("ENDEX2", "epi"),
    ("ENDSEC2", "epi"),
    ("ENDM9E2", "epi"),
    ("ENDVIC2", "boss"),
    ("ENDWD2", "epi"),
    ("ENDREB2", "m7rbn"),
    ("ENDPWD1", "e1pse"),
    ("ENDPWD2", "m7pse"),
    ("ENDWS1", "e1sec"),
    ("ENDREB1", "e1rbn"),
    ("ENDRBX1", "e1rbx"),
    ("ENDDED1", "e1rbx"),
    ("ENDPAU1", "e1pse"),
    ("ENDRBS1", "e1rbs"),
    ("ENDVCS1", "e1vcs"),
    ("ENDINT1", "e1sky"),
    ("ENDSAW1", "e1saw"),
];

/// The items whose demo ends with nothing pending: paused in a level, and in a running
/// intermission.
const IDLE: [&str; 2] = ["ENDPAU1", "ENDINT1"];

const SUITE: Suite = Suite {
    root: || root("tests/reference"),
    index: "demo_end_session.txt",
    streams: "demo_end_session",
    captures: ("demo_end_session", "dsim49"),
    digest: dsim49,
    files: |name| generated("DEMO_END_INPUTS", &ITEMS, name),
    demo_end: true,
    unrendered: &[],
};

/// The names of the items the session follows to their end.
fn followed() -> impl Iterator<Item = &'static str> {
    ITEMS[..21].iter().map(|i| i.0)
}

/// Every item equals every genuine stream to the marker and what the marker's `G_Ticker` leaves.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn every_genuine_stream_is_equal() {
    let total = equal_every_stream(&SUITE, followed().map(|n| (n, 10)));
    eprintln!("demo-end session totals: {total:?}");
}

/// Every item saved and restored before every tic, melt step and its demo's end follows every
/// genuine stream.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_session_restored_before_every_tic_and_the_end_follows_the_genuine_session() {
    equal_when_restored(&SUITE, followed());
}

/// With the fault that runs nothing at the demo's end, every item first differs where the altered
/// genuine engine `demoend` does (V rows): in the session stream at the marker's tic, and nowhere
/// earlier. The [`IDLE`] items have no V row and do not differ.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn an_end_that_runs_nothing_is_caught_at_the_altered_engines_place() {
    let rows = SUITE.index_rows();
    for name in followed() {
        let place = rows.of("V").iter().find(|r| r["item"] == name);
        assert_eq!(place.is_none(), IDLE.contains(&name), "V demoend {name}");
        let tics = int(&SUITE.index_row(name), "tics");
        let o = Opts {
            fault: Some(PlantedFault::DemoEndStops),
            ..Opts::default()
        };
        let d = drive(&SUITE, name, &o);
        assert_eq!(d.refusal, None, "{name}");
        let Some(place) = place else {
            assert_eq!(d.first, BTreeMap::new(), "{name}");
            continue;
        };
        assert_eq!(place["stream"], "session", "{name}");
        assert!(d.first.contains_key("session"), "{name}");
        assert!(d.first.values().all(|f| f.0 == tics), "{name}: {d:?}");
    }
}

/// `paused`, `mus_paused`, `didsecret` and `secretexit` after the end equal the genuine engine's,
/// and the comparison fails when any one of the four, or the tic, is wrong. The items leave each of
/// the four both set and clear.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_state_the_end_leaves_equals_the_genuine_engines() {
    let mut seen = BTreeSet::new();
    for name in followed() {
        let (mut s, tics) = SUITE.played(name);
        s.end_demo().expect("the end");
        let (tic, got) = (tics as i64, end_state(&s));
        assert_eq!(end_row(&SUITE, name, tic, got), Ok(1), "{name}");
        assert!(end_row(&SUITE, name, tic + 1, got).is_err(), "{name}");
        for k in 0..4 {
            let mut wrong = got;
            wrong[k] = !wrong[k];
            let r = end_row(&SUITE, name, tic, wrong);
            assert!(r.is_err(), "{name}: value {k}");
            seen.insert((k, got[k]));
        }
    }
    assert_eq!(seen.len(), 8, "{seen:?}");
}

/// `Session::end_demo` (Rust-only): what each item's end ran, `WI_Start`'s draws on the display's
/// index (wi_stuff.c:514-528), `paused` and `mus_paused` cleared by a load (g_game.c:494;
/// s_sound.c:214), and the end ends the session: a later tic, a melt step, a second end and a save
/// are refused.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_demo_end_runs_the_pending_action_and_ends_the_session() {
    use DemoEndKind::{Completion, Nothing, Reborn, Victory, WorldDone};
    use GameState::{Finale, Intermission, Level};
    for (name, kind, state) in [
        ("ENDEX1", Completion, Intermission),
        ("ENDEX2", Completion, Intermission),
        ("ENDVIC2", Victory, Finale),
        ("ENDVCS1", Victory, Finale),
        ("ENDINT1", Nothing, Intermission),
        ("ENDWD1", WorldDone { map: 2 }, Level),
        ("ENDPWD1", WorldDone { map: 2 }, Level),
        ("ENDREB2", Reborn, Level),
        ("ENDREB1", Reborn, Level),
        ("ENDRBX1", Reborn, Level),
        ("ENDRBS1", Reborn, Level),
        ("ENDDED1", WorldDone { map: 4 }, Level),
        ("ENDWS1", WorldDone { map: 4 }, Level),
    ] {
        let (mut s, tics) = SUITE.played(name);
        assert_eq!(s.paused(), name == "ENDPWD1", "{name}");
        let index = s.display().random_index();
        let r = s.end_demo().expect("the end");
        let wi = if name == "ENDEX1" { 10 } else { 0 };
        assert_eq!((r.tic, r.kind, r.wi_draws), (tics, kind, wi), "{name}");
        assert_eq!(s.display().random_index(), index.wrapping_add(wi as u8));
        let now = (s.gamestate(), s.gameaction(), s.gametic());
        assert_eq!(now, (state, 0, tics), "{name}");
        let display = s.display().pause_fields().is_some_and(|p| p.paused);
        assert_eq!(
            (display, end_state(&s)[..2].to_vec()),
            (false, vec![false; 2])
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
}

/// The load at ENDSAW1's end brings up a ready chainsaw, whose `sfx_sawup` the genuine engine
/// starts in `P_SetupLevel` (p_pspr.c:145-146); it runs that load to its end (the L row at the
/// marker's tic). The refusal is the port's own: the session equals every genuine stream to the
/// marker and refuses the end there with nothing changed (the same `DSES` 6 bytes), not ended.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_demo_end_load_that_starts_a_sound_is_refused_with_nothing_changed() {
    let d = drive(&SUITE, "ENDSAW1", &Opts::default());
    assert_eq!(d.first, BTreeMap::new());
    assert_eq!(d.refusal, Some((129, SessionWitness::DemoEndLoadSound)));
    let (mut s, tics) = SUITE.played("ENDSAW1");
    let before = s.save_v6().expect("saveable").encode();
    let e = s.end_demo().expect_err("refused");
    assert_eq!((e.tic, e.witness), (tics, SessionWitness::DemoEndLoadSound));
    assert_eq!(s.save_v6().expect("saveable").encode(), before);
    assert_eq!(s.ended(), None);
}

/// One more command of a played session (`BT_ATTACK` held on even tics, the intermission's
/// accelerate, wi_stuff.c:1470-1500).
fn more(s: &mut Session, t: u64) {
    let buttons = u8::from(t % 2 == 0);
    tic(
        s,
        TicCommand {
            buttons,
            ..TicCommand::default()
        },
    );
}

/// `secretexit`, written only by an exit (g_game.c:1002-1018): a normal exit's `false` stands after
/// the victory and after a world-done load.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_normal_exit_leaves_secretexit_false_after_the_end() {
    for name in ["ENDVIC2", "ENDWD1"] {
        let (mut s, _) = SUITE.played(name);
        s.end_demo().expect("the end");
        assert!(!s.secretexit(), "{name}");
    }
}

/// A demo that ends in the intermission before its last tic has nothing pending (g_game.c:611-652
/// runs a pending action only).
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn the_end_in_a_running_intermission_runs_nothing() {
    let (mut s, tics) = SUITE.played("ENDEX1");
    more(&mut s, 1);
    let now = (s.gamestate(), s.gameaction());
    assert_eq!(now, (GameState::Intermission, 0));
    assert_eq!(s.end_demo().expect("the end").kind, DemoEndKind::Nothing);
    assert_eq!(s.gametic(), tics + 1);
}

/// `didsecret` is cleared only in `G_PlayerReborn` (g_game.c:815): the world-done load after the
/// secret map's intermission keeps it.
#[test]
#[ignore = "needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)"]
fn a_world_done_end_keeps_didsecret() {
    let (mut s, _) = SUITE.played("ENDM9E1");
    for t in 0..2000 {
        if s.gameaction() == 8 {
            break;
        }
        more(&mut s, t);
    }
    assert_eq!((s.gameaction(), s.didsecret()), (8, true));
    let kind = s.end_demo().expect("the end").kind;
    assert!(matches!(kind, DemoEndKind::WorldDone { .. }));
    assert!(s.didsecret());
}
