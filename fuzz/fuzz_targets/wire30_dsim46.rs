#![no_main]
//! `DSIM` 46 (wire 30: `DSIM` 45 field for field under policy 30, with the plat, floor and ceiling
//! fields, the `ceiling` kind and `map.texture_heights`): `Diagnostic::decode_episode2_v1` on
//! arbitrary bytes. Never a panic; an accepted capture is version 46 and the DSIM45 reader
//! refuses it. Rust-only safety. Run with `-max_len=131072`.
use doom_sim::{Diagnostic, DiagnosticLimits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = DiagnosticLimits::default();
    let Ok(capture) = Diagnostic::decode_episode2_v1(data, limits) else {
        return;
    };
    assert_eq!(capture.version(), 46);
    assert!(Diagnostic::decode_episode1_v7(data, limits).is_err());
});
