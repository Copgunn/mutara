#![no_main]
//! The demo reader with the episode byte: `doom_sim::demo::parse_demo_episode`,
//! `DemoHeaderEpisode::start` and doom-game's `EpisodeDemo::parse_episode_1_or_2` on arbitrary
//! bytes. Never a panic. An accepted demo is 13 header bytes, 4 per command and the marker last, its fixed header
//! bytes are `DEMO_HEADER`'s, and a refused header names its first differing fixed byte. `start`
//! equals `G_InitNew`'s clamps (g_game.c:1379-1412) in every game mode. What `write_demo_episode`
//! writes from an accepted demo reads back to the same header and commands, and is the input
//! itself when the parameter bytes are 0 or 1. With episode byte 1 the Episode 1 reader agrees.
//! `EpisodeDemo` accepts exactly the clamped Episodes 1 and 2 and its bytes read back to it. Rust-only
//! safety. Run with `-max_len=4096`.
use doom_game::session::SessionMode;
use doom_game::session::demo::{EpisodeDemo, EpisodeDemoError};
use doom_sim::GameMode;
use doom_sim::demo::{
    DEMO_HEADER, DEMO_MARKER, DemoError, parse_demo_episode, parse_demo_episode1_v4,
    write_demo_episode,
};
use libfuzzer_sys::fuzz_target;

/// The header bytes the reader does not return: all but skill (1), episode (2), map (3) and the
/// two parameters (5, 6), g_game.c:1589-1605.
const FIXED: [usize; 8] = [0, 4, 7, 8, 9, 10, 11, 12];

fuzz_target!(|data: &[u8]| {
    let parsed = parse_demo_episode(data);
    let differs = FIXED
        .iter()
        .find(|&&i| data.len() >= 13 && data[i] != DEMO_HEADER[i]);
    if let Some(&index) = differs {
        let value = data[index];
        assert_eq!(parsed, Err(DemoError::Header { index, value }));
    }
    for mode in [SessionMode::Registered, SessionMode::Retail] {
        let e = EpisodeDemo::parse_episode_1_or_2(data, mode);
        let gm = if mode == SessionMode::Retail {
            GameMode::Retail
        } else {
            GameMode::Registered
        };
        match (&parsed, &e) {
            (Ok((h, demo)), Ok(d)) => {
                let s = h.start(gm);
                assert!(matches!(s.episode, 1 | 2));
                assert_eq!((d.episode, d.map, d.skill), (s.episode, s.map, s.skill));
                assert_eq!((&d.commands, d.parameters), (&demo.commands, h.parameters));
                if let Ok(out) = d.bytes() {
                    let again = EpisodeDemo::parse_episode_1_or_2(&out, mode);
                    assert_eq!(again.as_ref(), Ok(d));
                }
            }
            (Ok((h, _)), Err(EpisodeDemoError::Episode(n))) => {
                assert_eq!(h.start(gm).episode, *n);
                assert!(!matches!(*n, 1 | 2));
            }
            (Err(a), Err(EpisodeDemoError::Demo(b))) => assert_eq!(a, b),
            _ => panic!("the episode session reader disagrees with doom-sim's"),
        }
    }
    let Ok((h, demo)) = parsed else {
        return;
    };
    assert_eq!(data.len(), 13 + 4 * demo.commands.len() + 1);
    assert_eq!(data.last(), Some(&DEMO_MARKER));
    assert!(FIXED.iter().all(|&i| data[i] == DEMO_HEADER[i]));
    for gm in [
        GameMode::Shareware,
        GameMode::Registered,
        GameMode::Commercial,
        GameMode::Retail,
        GameMode::Indetermined,
    ] {
        // g_game.c:1379-1412, transcribed.
        let most = match gm {
            GameMode::Retail => 4,
            GameMode::Shareware => 1,
            _ => 3,
        };
        let map = if h.map < 1 { 1 } else { h.map };
        let map = if map > 9 && gm != GameMode::Commercial {
            9
        } else {
            map
        };
        let episode = if h.episode < 1 { 1 } else { h.episode };
        let s = h.start(gm);
        assert_eq!(s.skill, if h.skill > 4 { 4 } else { h.skill });
        assert_eq!(s.episode, if episode > most { most } else { episode });
        assert_eq!(s.map, map);
    }
    if let Ok(out) = write_demo_episode(h.episode, h.map, h.skill, h.parameters, &demo.commands) {
        assert_eq!(parse_demo_episode(&out), Ok((h, demo.clone())));
        if data[5] <= 1 && data[6] <= 1 {
            assert_eq!(out, data);
        }
    }
    if h.episode == 1 && (1..=9).contains(&h.map) {
        let (h1, d1) = parse_demo_episode1_v4(data, h.map).expect("the Episode 1 reader agrees");
        assert_eq!((h1.skill, h1.parameters), (h.skill.min(4), h.parameters));
        assert_eq!(d1, demo);
    }
});
