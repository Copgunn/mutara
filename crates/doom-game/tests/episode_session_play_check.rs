//! Recordings of Episode 1 or 2 through the episode session that plays a bite on a shadowed
//! player body (`Configuration::EpisodeSessionBiteOnShadowedBody`, `DSES` version 6), against the
//! genuine engine's streams that `tools/local/episode_session_real.py` writes (local only, on the
//! IWAD in scratch). Without `M7A_PLAY_CHECK`, or with no recording to drive, the tests fail; each
//! prints a total line of what it compared. The comparison is `m7a_session.rs`'s,
//! written a second time by `build.rs` as for `wire33_session.rs` and then for the demo's
//! episode: the demo read by `EpisodeDemo::parse_episode_1_or_2` (`G_InitNew`'s clamps,
//! g_game.c:1379-1412), the data loaded by `SessionData::load_episode_1_or_2` for that episode
//! and the session started on it. Each DSIM49 capture's digest is taken with policy 32's
//! `profile` and `context.schema` put back ([`put_back`]), so the genuine DSIM48 digests of the
//! independent encoder are the expectation. Only the two play checks are kept as tests.
#![allow(
    dead_code,
    unused_imports,
    reason = "the harness's helpers and imports serve its tests left out too"
)]

use doom_game::session::state_v6::SessionStateV6;
use doom_sim::{PLAYER_EPISODE2_V3_CONTEXT_SCHEMA, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA};

/// A DSIM49 capture's value of `path` with policy 32's `profile` and `context.schema` put back;
/// every other value as it is. The two values must be policy 33's.
fn put_back(path: &str, value: &[u8]) -> Vec<u8> {
    match path {
        "profile" => {
            assert_eq!(value, 33_u32.to_le_bytes(), "policy 33");
            32_u32.to_le_bytes().to_vec()
        }
        "context.schema" => {
            assert_eq!(value, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA);
            PLAYER_EPISODE2_V3_CONTEXT_SCHEMA.to_vec()
        }
        _ => value.to_vec(),
    }
}

#[cfg(not(feature = "generated-harnesses"))]
compile_error!(
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no copy of the harness and these comparisons would not run"
);
include!(concat!(env!("OUT_DIR"), "/m7a_session_episode_1_or_2.rs"));
