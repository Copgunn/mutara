#![no_main]
//! `DSIM` 49 (`DSIM` 48's layout under policy 33, its version word, `profile` and `context.schema`
//! changed): `Diagnostic::decode_episode2_v4` on arbitrary bytes. Never a panic; an accepted
//! capture is version 49 and the DSIM48 and DSIM47 readers refuse it. Rust-only safety. Run with
//! `-max_len=131072`.
use doom_sim::{Diagnostic, DiagnosticLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = DiagnosticLimits::default();
    let Ok(capture) = Diagnostic::decode_episode2_v4(data, limits) else {
        return;
    };
    assert_eq!(capture.version(), 49);
    assert!(Diagnostic::decode_episode2_v3(data, limits).is_err());
    assert!(Diagnostic::decode_episode2_v2(data, limits).is_err());
});
