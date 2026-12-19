//! Writes `src/wire32_genuine_tests.rs` a second time into `OUT_DIR` for the
//! test module `wire33_on_wire32_items_tests`: the wire 32 harness with wire
//! 33's constructor, the DSIM49 reader and each capture's DSIM48 digest taken
//! with wire 32's `profile` and `context.schema` put back, keeping only its
//! comparisons as tests. Every replacement must occur exactly as often as
//! stated and every test of the harness must be named below, so a change to the
//! harness stops the build instead of changing the copy unseen. The harness
//! itself is not edited.
use std::{env, fs, path::PathBuf};

/// The harness's tests kept: its comparisons with the genuine engine, and the
/// shape of the golden, the one reader of the items' `run_captures`.
const KEPT: [&str; 20] = [
    "the_wire_32_golden_lists_the_items_and_the_variants",
    "wire_33_equals_the_genuine_engine_on_wire_32s_items",
    "the_floating_faults_are_caught_at_their_variants_captures",
    "the_cacograv_fault_is_caught_at_its_variants_capture",
    "the_cacodemon_faults_are_caught_at_their_variants_captures",
    "the_bite_from_above_fault_is_caught_at_its_variants_capture",
    "the_float_branch_and_gate_faults_are_caught_at_their_variants_captures",
    "the_head_attack_and_ball_faults_are_caught_at_their_variants_captures",
    "the_press_fault_is_caught_at_its_variants_capture",
    "the_killfloat_fault_is_caught_at_its_variants_capture",
    "the_floatlow_fault_is_caught_at_its_variants_capture",
    "the_null_target_fault_stops_at_the_variants_signal",
    "the_lost_soul_faults_are_caught_at_their_variants_captures",
    "the_target_sweep_fault_is_caught_at_its_variants_capture",
    "the_soul_item_faults_are_caught_at_their_variants_captures",
    "the_wake_clear_faults_are_caught_at_their_variants_captures",
    "the_cyberdemon_faults_are_caught_at_their_variants_captures",
    "the_boss_death_faults_are_caught_at_their_variants_captures",
    "the_boss_items_outcomes_and_exits_follow_the_episode",
    "the_berserk_faults_are_caught_at_their_variants_captures",
];
/// The harness's tests left out: the DSIM48 reader's check and the checks of
/// the golden alone, which no policy changes.
const DROPPED: [&str; 4] = [
    "the_dsim48_reader_reads_every_genuine_capture",
    "the_float_rule_refusal_is_at_its_t_row",
    "the_chase_refusal_is_at_its_t_row",
    "the_cyberdemons_face_refusal_is_at_its_t_row",
];
/// (text, replacement, occurrences in the harness).
const REPLACEMENTS: [(&str, &str, usize); 7] = [
    (
        "Simulation::original_player_episode2_v3_level_at(",
        "Simulation::original_player_episode2_v4_level_at(",
        1,
    ),
    (
        "assert_eq!(snap.version(), 48, \"a DSIM48 capture\");",
        "assert_eq!(snap.version(), 49, \"a DSIM49 capture\");",
        1,
    ),
    (
        "Diagnostic::decode_episode2_v3(&snap.canonical_bytes()",
        "Diagnostic::decode_episode2_v4(&snap.canonical_bytes()",
        1,
    ),
    (
        "\"the DSIM48 reader refuses the capture of tic {}: {e:?}\"",
        "\"the DSIM49 reader refuses the capture of tic {}: {e:?}\"",
        1,
    ),
    (
        "        framed(&mut body, f.path(), f.value());\n    }\n    for f in snap\n",
        "        framed(&mut body, f.path(), \
         &crate::wire33_genuine_tests::put_back(f.path(), f.value()));\n    }\n    for f in snap\n",
        1,
    ),
    (
        "fn wire_32_equals_the_genuine_engine_up_to_each_items_end()",
        "fn wire_33_equals_the_genuine_engine_on_wire_32s_items()",
        1,
    ),
    (
        "eprintln!(\"wire 32: {compared} captures compared\");",
        "eprintln!(\"wire 33 on wire 32's items: {compared} captures compared\");",
        1,
    ),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/wire32_genuine_tests.rs");
    // Only test builds use the copy (the feature `generated-harnesses`, turned on by the crate's
    // own dev-dependency), so a build of the library alone cannot be stopped here.
    if env::var_os("CARGO_FEATURE_GENERATED_HARNESSES").is_none() {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("src/wire32_genuine_tests.rs"))
        .expect("src/wire32_genuine_tests.rs")
        .replace("\r\n", "\n");
    // The module documentation is inner attributes, which `include!` cannot take.
    let header = text.lines().take_while(|l| l.starts_with("//!")).count();
    assert_eq!(header, 34, "the harness's module documentation is 34 lines");
    let mut text: String = text.lines().skip(header).flat_map(|l| [l, "\n"]).collect();
    for (old, new, count) in REPLACEMENTS {
        assert_eq!(text.matches(old).count(), count, "{old}");
        text = text.replace(old, new);
    }
    let mut parts = text.split("#[test]\n");
    let mut out = parts.next().expect("text").to_owned();
    let mut seen = Vec::new();
    for part in parts {
        // The function follows `#[test]` directly or after one `#[ignore]` line.
        let at = if part.starts_with("fn ") {
            Some(3)
        } else {
            part.find("\nfn ").map(|i| i + 4)
        };
        let rest = &part[at.expect("a test function")..];
        let name = &rest[..rest.find('(').expect("a test function")];
        out.push_str(if KEPT.contains(&name) {
            "#[test]\n"
        } else {
            assert!(
                DROPPED.contains(&name),
                "the harness's test {name} is not named"
            );
            "#[cfg(any())]\n"
        });
        out.push_str(part);
        seen.push(name.to_owned());
    }
    seen.sort_unstable();
    let mut named: Vec<String> = KEPT
        .iter()
        .chain(&DROPPED)
        .map(|s| (*s).to_owned())
        .collect();
    named.sort_unstable();
    assert_eq!(seen, named, "every named test once");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("wire32_genuine_tests_under_wire33.rs"), out).expect("written");
}
