#![no_main]
//! `DSIM` 48 (`DSIM` 47 under policy 32 with `level.episode` and the Episode 2 monsters' domains):
//! `Diagnostic::decode_episode2_v3` on arbitrary bytes. Never a panic; an accepted capture is
//! version 48 and the DSIM47 reader refuses it. Rust-only safety. Run with `-max_len=131072`.
use doom_sim::{Diagnostic, DiagnosticLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = DiagnosticLimits::default();
    let Ok(capture) = Diagnostic::decode_episode2_v3(data, limits) else {
        return;
    };
    assert_eq!(capture.version(), 48);
    assert!(Diagnostic::decode_episode2_v2(data, limits).is_err());
});
