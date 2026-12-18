//! The episode session that plays a bite on a shadowed player body
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`, doom-sim's `PlayerMonstersEpisode2V4`)
//! against the genuine Episode 2 session goldens of `m7a_session.rs`: that harness, written a
//! second time by `build.rs` with the new session's constructor, `DSES` version 6 in the restore
//! round trip and the app's loader of it in the recorder, and each DSIM49 capture's DSIM48 digest
//! taken with wire 32's `profile` and `context.schema` put back ([`put_back`]), so the existing
//! DSIM48 goldens are the expectation. Kept as tests: every stream equal, the restore before every
//! tic and melt step, the planted faults caught at the variants' places, the two local play checks
//! and the scripted recorder. Run with `M7A_SESSION_INPUTS` (and `M7A_PLAY_CHECK` or `M7A_RECORD`)
//! as that harness is.
#![allow(
    dead_code,
    unused_imports,
    reason = "the harness's helpers and imports serve its tests left out too"
)]

use doom_game::session::state_v6::SessionStateV6;
use doom_sim::{PLAYER_EPISODE2_V3_CONTEXT_SCHEMA, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA};

/// A DSIM49 capture's value of `path` with wire 32's `profile` and `context.schema` put back;
/// every other value as it is. The two values must be wire 33's.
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
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no second harness and these comparisons would not run"
);
include!(concat!(
    env!("OUT_DIR"),
    "/m7a_session_bite_on_shadowed_body.rs"
));
