#![no_main]
//! `DSIM` 47 (wire 31: `DSIM` 46 under policy 31 with `original_player.0.fixed_colormap` and the
//! wire 31 things' domains): `Diagnostic::decode_episode2_v2` on arbitrary bytes. Never a panic;
//! an accepted capture is version 47 and the DSIM46 reader refuses it. Rust-only safety. Run with
//! `-max_len=131072`.
use doom_sim::{Diagnostic, DiagnosticLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = DiagnosticLimits::default();
    let Ok(capture) = Diagnostic::decode_episode2_v2(data, limits) else {
        return;
    };
    assert_eq!(capture.version(), 47);
    assert!(Diagnostic::decode_episode2_v1(data, limits).is_err());
});
