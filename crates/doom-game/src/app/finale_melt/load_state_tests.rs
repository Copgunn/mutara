//! A private field: `sendpause` is taken when the tic's command is built, before the load runs
//! inside the tic, so no public call sequence can leave it set at a load. The clear of
//! g_game.c:494 is reached by setting it between the two, as the tic's own function.
use super::*;
use crate::app::{GameData, GameParameters, SessionConfig, Timestamp};
use crate::input::keys::KEY_UPARROW;
use crate::session::ModeSetting;
use std::path::Path;

struct NullHost;

impl Host for NullHost {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
    }
    fn exists(&mut self, _name: &str) -> bool {
        false
    }
    fn save(&mut self, _name: &str, _bytes: &[u8]) -> Result<(), String> {
        Ok(())
    }
}

/// `G_DoLoadLevel` clears `sendpause` (g_game.c:494).
#[test]
fn a_level_load_clears_a_pending_pause() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    let files: Vec<Vec<u8>> = [
        "m6a_wads/episode.wad",
        "m5b_gfx.wad",
        "m5c_sfx.wad",
        "m6a_wads/m6a_gfx.wad",
        "m6a_wads/m6a_music.wad",
    ]
    .iter()
    .map(|w| std::fs::read(root.join(w)).expect("WAD"))
    .collect();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let p = GameParameters::default();
    let data =
        GameData::load_episode_session_bite_on_shadowed_body(&refs, ModeSetting::Probe, 1, 1, 2, p)
            .expect("session data");
    let mut host = NullHost;
    let mut app = App::new(data, SessionConfig::default(), &mut host);
    app.update(0, &mut host);
    app.key(KEY_UPARROW, true, &mut host);
    // to E1M1's exit switch and through the tally to the tic that requests the load
    let mut k = 0;
    while app.session().is_some_and(|s| s.gameaction() != 8) {
        k += 1;
        assert!(k < 3_000, "no intermission's end");
        if app.tic() >= 125 {
            app.key(KEY_UPARROW, false, &mut host);
            app.key(b' ', k % 2 == 0, &mut host);
        }
        app.update((k * 1_000_000_u64).div_ceil(35), &mut host);
    }
    app.sendpause = true;
    app.finale_melt_tic(TicCommand::default(), &mut host)
        .expect("the load tic");
    assert_eq!(app.session().map(|s| s.map()), Some(2));
    assert!(!app.sendpause);
}
