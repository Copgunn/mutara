//! The app around a melt and a level load, on CHAIN's synthetic WADs, one update per tic of wall
//! time. The input and pacing rules of a melt are the port's own (module documentation of
//! `app/finale_melt.rs`); the load forgets the held keys as `G_DoLoadLevel` does
//! (g_game.c:490-496).
#![allow(clippy::unwrap_used, reason = "test code")]
mod m6a;

use doom_game::app::{App, FinaleMeltSessionTicReport, GameData, GameParameters, Host};
use doom_game::app::{MeltStepShown, SessionConfig, Timestamp, Update};
use doom_game::input::keys::KEY_UPARROW;
use doom_game::input::{Event, NUMKEYS};
use doom_game::session::ModeSetting;
use doom_game::session::finale_melt::FinaleMeltTicKind;
use doom_sim::TicCommand;

/// Each tic's events, executed command and whether it loaded a level.
#[derive(Default)]
struct H {
    tics: Vec<(Vec<Event>, TicCommand, bool)>,
}

impl Host for H {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
    }
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn save(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn finale_melt_tic(&mut self, r: &FinaleMeltSessionTicReport<'_>) {
        let load = matches!(r.report.kind, FinaleMeltTicKind::Load { .. });
        self.tics.push((r.events.to_vec(), r.executed, load));
    }
    fn melt_step(&mut self, _: &MeltStepShown<'_>) {}
}

struct D {
    app: App,
    h: H,
    k: u64,
}

impl D {
    /// A new app with tic 0 run, the up arrow down in it when `up`: the session's first melt has
    /// shown its first step.
    fn new(up: bool) -> Self {
        let item = m6a::item("CHAIN");
        let files: Vec<Vec<u8>> = (item.wads.iter())
            .map(|w| std::fs::read(m6a::root(w)).unwrap())
            .collect();
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let data = GameData::load_episode_session_bite_on_shadowed_body(
            &refs,
            ModeSetting::Probe,
            1,
            item.map,
            item.skill,
            GameParameters::default(),
        )
        .unwrap();
        let mut h = H::default();
        let mut app = App::new(data, SessionConfig::default(), &mut h);
        app.update(0, &mut h);
        let mut d = Self { app, h, k: 0 };
        if up {
            d.key(KEY_UPARROW, true);
        }
        assert_eq!(d.update().ran, 1);
        assert!(d.app.melt_in_progress());
        d
    }

    fn update(&mut self) -> Update {
        self.k += 1;
        self.app
            .update((self.k * 1_000_000).div_ceil(35), &mut self.h)
    }

    fn key(&mut self, code: u8, down: bool) {
        self.app.key(code, down, &mut self.h);
    }

    fn finish_melt(&mut self) {
        for _ in 0..200 {
            if !self.app.melt_in_progress() {
                return;
            }
            self.update();
        }
        panic!("the melt did not end");
    }

    /// The next tic: its events, command and load flag.
    fn tic(&mut self) -> (Vec<Event>, TicCommand, bool) {
        assert_eq!(self.update().ran, 1);
        self.h.tics.last().unwrap().clone()
    }
}

/// Mouse motion during a melt is ignored, not accumulated, while a key of the same melt is kept.
#[test]
fn motion_during_a_melt_is_ignored() {
    let mut d = D::new(false);
    d.app.mouse_motion(100, 0);
    d.key(KEY_UPARROW, true);
    assert_eq!(d.app.held_inputs(), 1, "the motion is not held");
    d.finish_melt();
    let (events, cmd, _) = d.tic();
    assert_eq!(events, [Event::KeyDown(KEY_UPARROW)]);
    assert_eq!(cmd.angle_turn, 0);
}

/// 4 x `NUMKEYS` inputs are held (the bound `MAX_HELD_IN_MELT` documents); one more forgets them
/// for a release of every key, which releases a key that was down before the melt.
#[test]
fn past_the_held_bound_every_key_is_released_when_the_melt_ends() {
    let mut d = D::new(true);
    for i in 0..4 * NUMKEYS {
        d.key(b'x', i % 2 == 0);
    }
    assert_eq!(d.app.held_inputs(), 4 * NUMKEYS);
    d.key(b'x', true);
    assert_eq!(
        d.app.held_inputs(),
        2,
        "the release of all and the new input"
    );
    d.finish_melt();
    let events = d.tic().0;
    assert!(events.contains(&Event::KeyUp(KEY_UPARROW)), "{events:?}");
}

/// A late host drops slots during a melt: one step per update, never two.
#[test]
fn a_late_host_runs_one_melt_step_per_update() {
    let mut d = D::new(false);
    d.k += 2;
    let u = d.update();
    assert_eq!((u.ran, u.melt_steps, u.dropped), (0, 1, 2));
}

/// A key held over a load is forgotten by it (the command built before the load still has it),
/// so its next repeat is a keydown that moves again.
#[test]
fn a_key_held_over_a_load_is_down_again_at_its_repeat() {
    let mut d = D::new(true);
    d.finish_melt();
    for _ in 0..125 {
        assert_eq!(d.tic().1.forward, 25);
    }
    d.key(KEY_UPARROW, false);
    // the exit switch, then presses of the space bar through the tally
    let mut k = 0;
    while d.app.session().unwrap().gameaction() != 8 {
        k += 1;
        assert!(k < 2_000, "no intermission's end");
        d.key(b' ', k % 2 == 0);
        d.update();
        d.finish_melt();
    }
    d.key(b' ', false);
    d.key(KEY_UPARROW, true);
    let (_, cmd, load) = d.tic();
    assert!(load && cmd.forward == 25);
    d.finish_melt();
    assert_eq!(d.tic().1.forward, 0, "the load forgot the key");
    d.key(KEY_UPARROW, true);
    assert_eq!(d.tic().1.forward, 25);
}
