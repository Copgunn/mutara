#![no_main]
//! `DSES` version 6 of the episode session that plays Episodes 1 and 2 (a bite on a shadowed
//! player body played, its embedded `DSIM` 49 and `DDSP` 6): `SessionStateV6::decode` on
//! arbitrary bytes. Never a panic; an accepted state passes `check`, its episode is 1 or 2 and is
//! the embedded level's `level.episode`, its skill byte and parameters are the level's, its display
//! re-encoded as `DDSP` 6 decodes to the same display by the reader that admits both episodes (and
//! by the Episode 2 reader exactly when the episode is 2), its encoding decodes to an equal state
//! and encodes to itself, and the version 2 to 5 readers refuse it. Rust-only safety. Restore is
//! not driven here: it needs the level's simulation, and no simulation decoder exists. Run with
//! `-max_len` above the largest seed.
use doom_game::session::state_v2::SessionStateV2;
use doom_game::session::state_v3::SessionStateV3;
use doom_game::session::state_v4::SessionStateV4;
use doom_game::session::state_v5::SessionStateV5;
use doom_game::session::state_v6::SessionStateV6;
use doom_render::SessionDisplayStateV6;
use doom_sim::{Diagnostic, DiagnosticLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(state) = SessionStateV6::decode(data) else {
        return;
    };
    state.check().expect("a decoded state is checked");
    assert!(matches!(state.episode, 1 | 2), "{}", state.episode);
    let level = Diagnostic::decode_episode2_v4(&state.base.level, DiagnosticLimits::default())
        .expect("an accepted state holds a DSIM49 capture");
    assert_eq!(level.field("level.episode"), Some(&[state.episode][..]));
    assert_eq!(
        level.field("actors.options").and_then(|f| f.first()),
        Some(&state.base.settings.skill)
    );
    let p = state.v4.parameters;
    assert_eq!(
        level.field("actors.parameters"),
        Some(&[u8::from(p.respawn), u8::from(p.fast)][..])
    );
    let display = SessionDisplayStateV6 {
        display: state.base.display.clone(),
        pause: state.v4.display,
        episode: state.episode,
    };
    let encoded = display.encode();
    assert_eq!(
        SessionDisplayStateV6::decode_episode_1_or_2(&encoded),
        Ok(display.clone())
    );
    assert_eq!(
        SessionDisplayStateV6::decode(&encoded).ok(),
        (state.episode == 2).then_some(display)
    );
    let bytes = state.encode();
    let again = SessionStateV6::decode(&bytes).expect("an accepted state re-encodes to one");
    assert_eq!(again, state);
    assert_eq!(again.encode(), bytes);
    assert!(SessionStateV5::decode(&bytes).is_err());
    assert!(SessionStateV4::decode(&bytes).is_err());
    assert!(SessionStateV3::decode(&bytes).is_err());
    assert!(SessionStateV2::decode(&bytes).is_err());
});
