//! Pins `ChainSound::demo_end`'s reload rule: from a level, a load is the single-player reborn,
//! which reloads the current map (`G_DoReborn`, g_game.c:924-932), so another map is refused.
mod common;
use common::{directory, texture_count};
use doom_sound::chain::{ChainConfig, ChainRefusal, ChainSound};
use doom_sound::lumps::{SoundCaps, SoundSet};
use doom_sound::music::MusicLumps;
use std::sync::Arc;

#[test]
fn a_demo_end_load_of_another_map_from_a_level_is_refused() {
    let wads = [
        "m6a_wads/episode.wad",
        "m5b_gfx.wad",
        "m5c_sfx.wad",
        "m6a_wads/m6a_gfx.wad",
        "m6a_wads/m6a_music.wad",
    ];
    let dir = directory(&wads);
    let set = Arc::new(SoundSet::load(&dir, SoundCaps::default()).expect("sound set"));
    let config = ChainConfig::fresh(texture_count(&dir));
    let mut c = ChainSound::new(set, MusicLumps::from_directory(&dir), config, 1).expect("new");
    let refused = ChainRefusal::ReloadMap {
        current: 1,
        requested: 2,
    };
    assert_eq!(c.demo_end(Some(2)).err(), Some(refused));
    assert!(c.demo_end(Some(1)).is_ok());
}
