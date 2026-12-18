//! `App::finale_summary` for the episodes the session data never holds. A private function: the
//! public `App` only holds sessions of episode 1 or 2, so the arms of episodes 3 and 4 are reached
//! here only, by setting the finale's start on an app directly.
use super::*;
use crate::app::{GameData, SessionConfig, Timestamp};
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

/// F_Drawer draws, once `finalestage` is 1, `CREDIT` or `HELP2` for episode 1 by mode, `VICTORY2`
/// for 2, `F_BunnyScroll`'s `PFUB2` and `PFUB1` for 3 and `ENDPIC` for 4 (f_finale.c:712-733); the
/// switch has no other case, so any other episode names nothing.
#[test]
fn the_finale_line_names_the_art_screen_of_each_episode() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    let wad = std::fs::read(root.join("m5a_wads/amp.wad")).expect("map WAD");
    let gfx = std::fs::read(root.join("m5b_gfx.wad")).expect("gfx WAD");
    let data =
        GameData::load(&[&wad, &gfx], doom_render::GameMode::Registered, 1, 2).expect("data");
    let mut app = App::new(data, SessionConfig::default(), &mut NullHost);
    assert_eq!(app.finale_summary(SessionMode::Registered, 3), "");
    app.melt.finale_began = Some(7);
    app.melt.art_refused = Some(9);
    for (episode, mode, art) in [
        (1, SessionMode::Retail, "CREDIT"),
        (1, SessionMode::Registered, "HELP2"),
        (2, SessionMode::Registered, "VICTORY2"),
        (2, SessionMode::Retail, "VICTORY2"),
        (3, SessionMode::Retail, "PFUB2 and PFUB1"),
        (4, SessionMode::Registered, "ENDPIC"),
        (5, SessionMode::Retail, "none"),
    ] {
        assert_eq!(
            app.finale_summary(mode, episode),
            format!(
                "; the finale began at session tic 7, its art screen ({art}) was refused at session tic 9"
            ),
            "episode {episode}"
        );
    }
}
