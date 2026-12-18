//! Wire 32's 53 items (`tests/reference/wire32_state.txt`) under wire 33
//! (`PlayerMonstersEpisode2V4`): the harness `wire32_genuine_tests.rs`, written a
//! second time by `build.rs` with wire 33's constructor, the DSIM49 reader on
//! every capture and the golden's DSIM48 digest of each capture taken with wire
//! 32's `profile` and `context.schema` put back
//! (`wire33_genuine_tests::put_back`), and only its comparisons with the
//! genuine engine kept as tests: every item equal to its end and every planted
//! fault caught where wire 32 catches it. Run with `WIRE32_INPUTS` as that
//! harness is.
#[cfg(not(feature = "generated-harnesses"))]
compile_error!(
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no second harness and these comparisons would not run"
);
include!(concat!(
    env!("OUT_DIR"),
    "/wire32_genuine_tests_under_wire33.rs"
));
