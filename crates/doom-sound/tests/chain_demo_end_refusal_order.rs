//! Pins which refusal `ChainSound::demo_end` reports for a load that is wrong twice: from a level,
//! a map that is neither the current one nor a map with level music. The reload rule is checked
//! first, so the refusal names the reload; `ChainSound::level_tic` checks the music's map first
//! and names the map (pinned in `m6a_chain.rs`). Rust-only: the original reloads the current map
//! (`G_DoReborn`, g_game.c:924-932) and never asks for either.
mod common;
use common::{directory, texture_count};
use doom_sound::chain::{ChainConfig, ChainRefusal, ChainSound};
use doom_sound::lumps::{SoundCaps, SoundSet};
use doom_sound::music::MusicLumps;
use std::sync::Arc;

#[test]
fn a_demo_end_load_of_another_map_without_music_names_the_reload() {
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
    let before = c.clone();
    for map in [10, 0, -1] {
        let refused = ChainRefusal::ReloadMap {
            current: 1,
            requested: map,
        };
        assert_eq!(c.demo_end(Some(map)).err(), Some(refused), "map {map}");
        assert_eq!(c, before, "nothing changed by the refusal of map {map}");
    }
}
