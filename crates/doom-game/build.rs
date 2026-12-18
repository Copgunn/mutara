//! Writes `tests/m7a_session.rs` a second time into `OUT_DIR` for the test target
//! `wire33_session`: the episode-session harness over the session that plays a bite on a shadowed
//! player body (`Session::new_episode_bite_on_shadowed_body`, `DSES` version 6 in the restore
//! round trip and the app test's save, the app's loader of it in the recorder and the app recording,
//! the constructors the app and clamp tests call), each capture's DSIM48 digest taken with
//! the wire 32 `profile` and `context.schema` put back, and only its comparisons with the genuine
//! engine, the app's Episode 2 recording and its recorder kept as tests. Every replacement must
//! occur exactly as often as stated and every test of the harness must be named below, so a change to the harness stops the build
//! instead of changing the copy unseen. The harness itself is not edited.
use std::{env, fs, path::PathBuf};

/// The harness's tests kept: its comparisons with the genuine engine, the app recording and
/// replaying an Episode 2 session as doom-play does, and the scripted recorder the local play
/// check uses.
const KEPT: [&str; 8] = [
    "the_episode_session_equals_every_genuine_stream",
    "a_session_restored_before_every_tic_follows_the_genuine_session",
    "the_planted_faults_are_caught_at_the_variants_places",
    "play_check_recordings_equal_the_genuine_engine",
    "play_check_recordings_at_screen_size_11_equal_the_genuine_engine",
    "record_a_scripted_episode_session",
    "the_demo_header_clamps_start_where_the_genuine_engine_starts",
    "the_app_records_an_episode_session_that_replays_in_both_modes",
];
/// The harness's tests left out: the frozen configuration's own refusals, readers, formats and
/// app checks, and the fuzz seeds.
const DROPPED: [&str; 22] = [
    "the_masked_digest_comparison_can_fail",
    "missing_lumps_and_an_unplaceable_splat_are_refused",
    "dses_version_5_holds_the_episode_2_finale",
    "dses_version_5_and_ddsp_version_6_readers",
    "the_animation_rule_takes_every_genuine_tic_and_its_bounds_are_exact",
    "a_level_state_with_the_tenth_animation_written_is_refused",
    "dses_version_5_refuses_intermission_statics_no_tic_leaves",
    "the_episode_session_refusal_values_are_typed",
    "the_finale_starts_episodes_1_and_2_and_episode_2_waits_1648_tics",
    "a_missing_episode_2_music_lump_is_named_at_its_load_and_at_a_restore",
    "the_episode_demo_reader_clamps_as_g_initnew_and_names_its_file",
    "the_app_names_victory2_when_episode_2_has_no_art_screen",
    "the_episode_session_refuses_a_launch_its_data_cannot_start",
    "write_fuzz_seeds",
    "the_planted_intermission_start_faults_leave_the_altered_engines_values",
    "the_planted_animation_seven_fault_advances_it_in_the_tally",
    "a_you_are_here_state_whose_count_disagrees_with_its_animations_is_refused",
    "the_exit_line_of_an_episode_2_session_names_episode_2",
    "a_version_4_state_refuses_every_display_kind_but_5",
    "a_ddsp_6_state_is_checked_and_an_episode_1_display_refuses_it",
    "an_episode_2_display_refuses_a_ddsp_5_state",
    "the_pause_chain_sound_keeps_its_episode_and_names_its_missing_music",
];
/// (text, replacement, occurrences in the harness).
const REPLACEMENTS: [(&str, &str, usize); 13] = [
    (
        "Session::new_episode(data.clone(), settings, parameters, 2).expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSession);",
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, parameters, 2)\
         .expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSessionBiteOnShadowedBody);",
        1,
    ),
    (
        "let bytes = s.save_v5().expect(\"saveable\").encode();",
        "let bytes = s.save_v6().expect(\"saveable\").encode();",
        1,
    ),
    (
        "let decoded = SessionStateV5::decode(&bytes).expect(\"decodes\");\n    \
         let r = Session::restore_v5(data.clone(), &decoded,",
        "let decoded = SessionStateV6::decode(&bytes).expect(\"decodes\");\n    \
         let r = Session::restore_v6(data.clone(), &decoded,",
        1,
    ),
    (
        "        r.save_v5().expect(\"saveable\").encode(),\n        bytes,",
        "        r.save_v6().expect(\"saveable\").encode(),\n        bytes,",
        1,
    ),
    (
        "assert_eq!(s.version(), 48, \"a policy 32 capture\");",
        "assert_eq!(s.version(), 49, \"a policy 33 capture\");",
        1,
    ),
    (
        "        framed(&mut body, f.path(), f.value());\n    }\n    for f in s\n",
        "        framed(&mut body, f.path(), &put_back(f.path(), f.value()));\n    }\n    for f in s\n",
        1,
    ),
    (
        "doom_game::app::GameData::load_episode_session(&refs, setting, 2, map, skill, none)",
        "doom_game::app::GameData::load_episode_session_bite_on_shadowed_body(\
         &refs, setting, 2, map, skill, none)",
        1,
    ),
    (
        "eprintln!(\"episode session totals: {total:?}\");",
        "eprintln!(\"bite-on-shadowed-body session totals: {total:?}\");",
        1,
    ),
    (
        "Session::new_episode(data, raw, parameters, 2).err()",
        "Session::new_episode_bite_on_shadowed_body(data, raw, parameters, 2).err()",
        1,
    ),
    (
        "doom_game::app::GameData::load_episode_session(&refs, setting, 2, map, skill, parameters)",
        "doom_game::app::GameData::load_episode_session_bite_on_shadowed_body(\
         &refs, setting, 2, map, skill, parameters)",
        1,
    ),
    (
        "let state = |s: &Session| s.save_v5().expect(\"saveable\").encode();",
        "assert_eq!(\
         played.configuration(), \
         Configuration::EpisodeSessionBiteOnShadowedBody, \
         \"the app's Episode 2 session\"\
         );\n        \
         let state = |s: &Session| s.save_v6().expect(\"saveable\").encode();",
        1,
    ),
    (
        "Session::new_episode(data.clone(), settings, p, 2)",
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, p, 2)",
        1,
    ),
    (
        "Session::new_episode(data, settings, p, 2)",
        "Session::new_episode_bite_on_shadowed_body(data, settings, p, 2)",
        1,
    ),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tests/m7a_session.rs");
    // Only test builds use the copy (the feature `generated-harnesses`, turned on by the crate's
    // own dev-dependency), so a build of the library alone cannot be stopped here.
    if env::var_os("CARGO_FEATURE_GENERATED_HARNESSES").is_none() {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("tests/m7a_session.rs"))
        .expect("tests/m7a_session.rs")
        .replace("\r\n", "\n");
    // The module documentation is inner attributes, which `include!` cannot take.
    let header = text.lines().take_while(|l| l.starts_with("//!")).count();
    assert_eq!(header, 22, "the harness's module documentation is 22 lines");
    let mut text: String = text.lines().skip(header).flat_map(|l| [l, "\n"]).collect();
    // The two submodules by absolute path: an included file's `mod` is not found beside the harness.
    let path = |p: &str| format!("{:?}", root.join(p).to_str().expect("UTF-8 path"));
    let mods = "mod m6a;\n#[path = \"../../doom-sound/tests/common/rows.rs\"]\nmod rows;\n";
    let with_paths = format!(
        "#[path = {}]\nmod m6a;\n#[path = {}]\nmod rows;\n",
        path("tests/m6a/mod.rs"),
        path("../doom-sound/tests/common/rows.rs")
    );
    assert_eq!(text.matches(mods).count(), 1, "the harness's submodules");
    text = text.replace(mods, &with_paths);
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
    fs::write(out_dir.join("m7a_session_bite_on_shadowed_body.rs"), out).expect("written");
}
