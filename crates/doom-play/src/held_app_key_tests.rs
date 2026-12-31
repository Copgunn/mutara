//! An auto-repeated keydown of an app key through [`key_event`]: a held Esc acts once, so its
//! repeats do not reach the app while it plays again (only a game key's repeats do, for the
//! level load that clears the held keys, g_game.c:490-496). The port's own rule.

use crate::keys::key_event;
use crate::melt_tests::{SinkHost, app, at};
use doom_game::app::Mode;
use miniquad::KeyCode;

#[test]
fn a_held_escape_that_resumed_does_not_pause_again() {
    let mut host = SinkHost {
        out: crate::audio::Output::for_launch(true, crate::audio::Volume::FULL).0,
    };
    let mut app = app(&mut host);
    let mut k = 0;
    // tic 0 and its melt, which holds any key that arrives during it
    while app.tic() < 1 || app.melt_in_progress() {
        k += 1;
        app.update(at(k), &mut host);
    }
    key_event(&mut app, &mut host, KeyCode::Escape, true, false);
    key_event(&mut app, &mut host, KeyCode::Escape, false, false);
    assert_eq!(app.mode(), &Mode::Paused);
    key_event(&mut app, &mut host, KeyCode::Escape, true, false);
    assert_eq!(app.mode(), &Mode::Playing);
    key_event(&mut app, &mut host, KeyCode::Escape, true, true);
    assert_eq!(app.mode(), &Mode::Playing);
}
