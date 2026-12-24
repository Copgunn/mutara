//! Writes `tests/m7a_session.rs` a second time into `OUT_DIR` for the test target
//! `wire33_session`: the episode-session harness over the session that plays a bite on a shadowed
//! player body (`Session::new_episode_bite_on_shadowed_body`, `DSES` version 6 in the restore
//! round trip and the app test's save, the app's loader of it in the recorder and the app recording,
//! the constructors the app and clamp tests call), each capture's DSIM48 digest taken with
//! the wire 32 `profile` and `context.schema` put back, and only its comparisons with the genuine
//! engine, the app's Episode 2 recording and its recorder kept as tests. Every replacement must
//! occur exactly as often as stated and every test of the harness must be named below, so a change to the harness stops the build
//! instead of changing the copy unseen. The harness itself is not edited.
//!
//! It writes the harness a third time for the test target `episode1_session_genuine`: the same
//! session over Episode 1 (`SessionData::load_episode_1_or_2`,
//! `EpisodeDemo::parse_episode_1_or_2`), the goldens of
//! `tools/reference/episode1_session_goldens.py` with their DSIM49 captures, the ten animations of
//! Episode 1's intermission (`NUMANIMS`, wi_stuff.c:263-268) and `DSES` version 6 in the restore
//! round trip, keeping only the comparison of every stream and the restore before every tic as
//! tests, every other test named and compiled out.
//!
//! It writes the shadowed-body copy once more for the test target `episode_session_play_check`,
//! with the item's data and session on the demo's episode, 1 or 2 ([`EPISODE_1_OR_2`]), and only
//! the two local play checks kept as tests; and a fourth time for `episode_demo_end`, over the
//! items of `tools/reference/demo_end_goldens.py`. The Episode 1, play-check and demo-end copies
//! also run the demo's end after the last tic ([`DEMO_END`]).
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

/// The Episode 1 copy's tests: every stream of every item, and the restore before every tic.
const EPISODE_1_KEPT: [&str; 2] = [
    "the_episode_session_equals_every_genuine_stream",
    "a_session_restored_before_every_tic_follows_the_genuine_session",
];
/// The demo's end, after `drive`'s last tic, in the copies over the session that admits Episode 1:
/// `Session::end_demo` runs what the `G_Ticker` that reads the marker runs before it
/// (g_game.c:611-667), and its rows are compared: the music (E2), a load's L row, capture 0 and
/// `S_Start`'s stops (K), then the session's Z row of totals and the state left ([`END_ROW`]). Made
/// before any other replacement.
const DEMO_END: (&str, &str, usize) = (
    "    }\n    // The sound file's Z totals the session counts: the draws by kind and the tics.\n",
    concat!(
        "    }\n",
        r#"    // The demo's end: the G_Ticker that reads the marker runs the pending reborn or game
    // action first (g_game.c:611-667), and the runner stops inside it.
    if d.refusal.is_none() && o.until.is_none() {
        use doom_game::session::demo_end::DemoEndKind as End;
        let tic = d.tics as i64;
        if o.restore {
            s = round_trip(&s, &data);
            d.restores += 1;
        }
        match s.end_demo() {
            Err(e) => d.refusal = Some((d.tics, e.witness)),
            Ok(r) => {
                let load = matches!(r.kind, End::WorldDone { .. } | End::Reborn);
                draws[3] += i64::from(r.wi_draws);
                counts[0] += i64::from(load);
                e2.extend(e2_rows(&s, tic, None, &mut music));
                if load {
                    d.l_rows += d.judge("session", tic, l_row(&s, &g.session, tic));
                    let got = digest(&s.level().snapshot());
                    if g.captures.get(&tic).is_none_or(|c| (c.1, &c.2) != (0, &got)) {
                        d.differ("capture", tic, format!("the load's capture 0 {got}"));
                    }
                }
                let k = (r.level_start.iter()).map(|k| {
                    let (e, p) = (&k.entry, u8::from(k.playing));
                    let o = match e.origin {
                        SoundOrigin::None => "none,-1".to_string(),
                        SoundOrigin::Actor(a) if Some(a) == listener => format!("player,A{}:{}", a.slot(), a.generation()),
                        SoundOrigin::Actor(a) => format!("mobj,A{}:{}", a.slot(), a.generation()),
                        SoundOrigin::Sector(x) => format!("sector,{x}"),
                        SoundOrigin::Button(b) => format!("button,{b}"),
                    };
                    format!("K,{tic},0,{},{},{o},{},level_start,{p}", k.cnum, e.sfx.get(), e.handle)
                });
                let k = tag(k.collect(), run.ordinal);
                let genuine = g.sound.get(&tic).map_or(&[][..], Vec::as_slice);
                for i in 0..k.len().max(genuine.len()) {
                    let a = k.get(i).map_or("<none>", String::as_str);
                    let b = genuine.get(i).map_or("<none>", String::as_str);
                    match run.row(a, b) {
                        Ok(()) => d.sound_rows += 1,
                        Err(e) => d.differ("sound", tic, format!("row {i} ({e}): {b} / {a}")),
                    }
                }
                let text = read(&format!("m7a_session/{}.session", index_row(name)["rows_as"]));
                let (z, e, m) = (text.lines().find(|l| l.starts_with("Z,")), s.data().episode(), s.map());
                let got = format!(
                    "Z,loads,{},wipes,{},snd_draws,{},st_draws,{},wipe_draws,{},wi_draws,{},\
                     fin_draws,0,other_draws,0,gamestate,{},episode,{e},map,{m}",
                    counts[0], counts[1], draws[0], draws[1], draws[2], draws[3], state_of(&s)
                );
                if z != Some(got.as_str()) {
                    d.differ("session", tic, format!("{got} genuine {z:?}"));
                }
                d.judge("end", tic, end_row(name, tic, end_state(&s)));
                if let Some((_, mp)) = &g.pause {
                    let z = read(&format!("m7a_session/{name}.sb{sb}.pause"));
                    let held = !z.lines().any(|l| l.ends_with(",paused_at_end,0"));
                    let calls = s.sound().music_calls().len();
                    if (s.paused(), calls) != (held, mp.get(&tic).map_or(0, Vec::len)) {
                        d.differ("pause", tic, format!("paused {}, {calls} calls", s.paused()));
                    }
                }
            }
        }
    }
"#,
        "    // The sound file's Z totals the session counts: the draws by kind and the tics.\n"
    ),
    1,
);
/// Added to the copies that run the demo's end: what it left, against the X row the genuine runner
/// writes after the marker's action (tools/reference/demo_end_state.py).
const END_ROW: &str = r#"
/// `paused`, `mus_paused`, `didsecret` and `secretexit` of the session.
fn end_state(s: &Session) -> [bool; 4] {
    let music = s.sound().pause_fields().expect("a chain with the pause");
    [s.paused(), music.mus_paused, s.didsecret(), s.secretexit()]
}

/// The state `got` after the end at tic `tic` equals the genuine X row, which must be there.
fn end_row(name: &str, tic: i64, got: [bool; 4]) -> Result<usize, String> {
    let text = read(&format!("m7a_session/{name}.e2"));
    let x: Vec<&str> = text.lines().filter(|l| l.starts_with("X,")).collect();
    let [p, m, d, e] = got.map(u8::from);
    let got = format!("X,{tic},{p},{m},{d},{e}");
    if x == [got.as_str()] { Ok(1) } else { Err(format!("{got} genuine {x:?}")) }
}
"#;
/// The ignore reason of the harness's tests, and the Episode 1 copy's.
const IGNORED: &str = "#[ignore = \"needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and \
                       m7a_session_wad.py --out)\"]";
const EPISODE_1_IGNORED: &str =
    "#[ignore = \"needs EPISODE1_SESSION_INPUTS (episode1_session_goldens.py --inputs DIR)\"]";
/// (text, replacement, occurrences in the harness) of the Episode 1 copy. The harness's own item
/// list stays, unread, under another name.
const EPISODE_1_REPLACEMENTS: [(&str, &str, usize); 21] = [
    DEMO_END,
    (
        "const ITEMS: [(&str, &str); 13] = [",
        "const ITEMS: [(&str, &str); 9] = [(\"CHAIN1\", \"e1sky\"), (\"CHAIN1R\", \"e1sky\"), \
         (\"SECRET1\", \"e1sec\"), (\"BOSS1\", \"e1end\"), (\"BOSS1R\", \"e1end\"), \
         (\"PAUSE1\", \"e1pse\"), (\"CLMP1M0\", \"e1sky\"), (\"CLMP1M10\", \"e1sec\"), \
         (\"CLMP1E0\", \"e1sky\")];\nconst EPISODE_2_ITEMS: [(&str, &str); 13] = [",
        1,
    ),
    (
        "std::env::var_os(\"M7A_SESSION_INPUTS\").expect(\"M7A_SESSION_INPUTS\")",
        "std::env::var_os(\"EPISODE1_SESSION_INPUTS\").expect(\"EPISODE1_SESSION_INPUTS\")",
        1,
    ),
    (
        "std::env::var_os(\"M7A_PLAY_CHECK\").map(PathBuf::from)",
        "None",
        1,
    ),
    ("\"m7a_session.txt\"", "\"episode1_session.txt\"", 6),
    ("\"m7a_session/", "\"episode1_session/", 16),
    (".dsim48\"", ".dsim49\"", 1),
    (
        "assert_eq!(s.version(), 48, \"a policy 32 capture\");",
        "assert_eq!(s.version(), 49, \"a policy 33 capture\");",
        1,
    ),
    (
        "body.extend(48_u32.to_le_bytes());",
        "body.extend(49_u32.to_le_bytes());",
        1,
    ),
    (
        "None => SessionData::load_episode(&refs, &lumps, setting, 2),",
        "None => SessionData::load_episode_1_or_2(&refs, &lumps, setting, 1),",
        1,
    ),
    (
        "EpisodeDemo::parse(&lmp, mode).expect(\"an Episode 2 demo\");",
        "EpisodeDemo::parse_episode_1_or_2(&lmp, mode).expect(\"an Episode 1 demo\");",
        1,
    ),
    (
        "Session::new_episode(data.clone(), settings, parameters, 2).expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSession);",
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, parameters, 1)\
         .expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSessionBiteOnShadowedBody);",
        1,
    ),
    REPLACEMENTS[1],
    REPLACEMENTS[2],
    REPLACEMENTS[3],
    ("(\"nanims\", 9),", "(\"nanims\", 10),", 1),
    ("wi.anims[..9]", "wi.anims[..10]", 2),
    (
        ".chain([(\"CHAIN2S\", 11)])",
        ".chain([(\"CHAIN1\", 11)])",
        1,
    ),
    (
        "let items = [\n        \"CHAIN2\", \"SECRET2\", \"PAUSE2\", \"BOSSE2M8\", \"BOSSE8R\", \
         \"REBORN2\", \"FINALE2\",\n    ];",
        "let items = ITEMS.map(|i| i.0);",
        1,
    ),
    (
        "eprintln!(\"episode session totals: {total:?}\");",
        "eprintln!(\"episode 1 session totals: {total:?}\");",
        1,
    ),
    (IGNORED, EPISODE_1_IGNORED, 18),
];

/// The ignore reason of the demo-end copy's tests.
const DEMO_END_IGNORED: &str =
    "#[ignore = \"needs DEMO_END_INPUTS (demo_end_goldens.py --inputs DIR)\"]";
/// (text, replacement, occurrences in the harness) of the copy for the demo-end items of
/// `tools/reference/demo_end_goldens.py`: the Episode 1 copy's replacements with those items,
/// inputs and goldens, and the data, the session and the intermission's animations on the demo's
/// episode ([`EPISODE_1_OR_2`]'s). The harness's own item list stays, unread, under another name.
const DEMO_END_REPLACEMENTS: [(&str, &str, usize); 23] = [
    DEMO_END,
    (
        "const CLAMPS: [(&str, &str); 3] = [",
        "const CLAMPS: [(&str, &str); 4] = [(\"ENDSAW1\", \"e1saw\"),",
        1,
    ),
    (
        "const ITEMS: [(&str, &str); 13] = [",
        "const ITEMS: [(&str, &str); 21] = [(\"ENDEX1\", \"e1sky\"), (\"ENDSEC1\", \"e1sec\"), \
         (\"ENDM9E1\", \"e1sec\"), (\"ENDVIC1\", \"e1end\"), (\"ENDWD1\", \"e1sky\"), \
         (\"ENDEX2\", \"epi\"), (\"ENDSEC2\", \"epi\"), (\"ENDM9E2\", \"epi\"), \
         (\"ENDVIC2\", \"boss\"), (\"ENDWD2\", \"epi\"), (\"ENDREB2\", \"m7rbn\"), \
         (\"ENDPWD1\", \"e1pse\"), (\"ENDPWD2\", \"m7pse\"), (\"ENDWS1\", \"e1sec\"), \
         (\"ENDREB1\", \"e1rbn\"), (\"ENDRBX1\", \"e1rbx\"), (\"ENDDED1\", \"e1rbx\"), \
         (\"ENDPAU1\", \"e1pse\"), (\"ENDRBS1\", \"e1rbs\"), \
         (\"ENDVCS1\", \"e1vcs\"), (\"ENDINT1\", \"e1sky\")];\n\
         const EPISODE_2_ITEMS: [(&str, &str); 13] = [",
        1,
    ),
    (
        "std::env::var_os(\"M7A_SESSION_INPUTS\").expect(\"M7A_SESSION_INPUTS\")",
        "std::env::var_os(\"DEMO_END_INPUTS\").expect(\"DEMO_END_INPUTS\")",
        1,
    ),
    EPISODE_1_REPLACEMENTS[3],
    ("\"m7a_session.txt\"", "\"demo_end_session.txt\"", 6),
    ("\"m7a_session/", "\"demo_end_session/", 16),
    EPISODE_1_REPLACEMENTS[6],
    EPISODE_1_REPLACEMENTS[7],
    EPISODE_1_REPLACEMENTS[8],
    EPISODE_1_OR_2[0],
    EPISODE_1_OR_2[1],
    (
        "Session::new_episode(data.clone(), settings, parameters, 2).expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSession);",
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, parameters, \
         data.episode())\
         .expect(\"starts\");\n    \
         assert_eq!(s.configuration(), Configuration::EpisodeSessionBiteOnShadowedBody);",
        1,
    ),
    REPLACEMENTS[1],
    REPLACEMENTS[2],
    REPLACEMENTS[3],
    EPISODE_1_OR_2[3],
    EPISODE_1_OR_2[4],
    EPISODE_1_OR_2[5],
    (".chain([(\"CHAIN2S\", 11)])", "", 1),
    EPISODE_1_REPLACEMENTS[18],
    (
        "eprintln!(\"episode session totals: {total:?}\");",
        "eprintln!(\"demo-end session totals: {total:?}\");",
        1,
    ),
    (IGNORED, DEMO_END_IGNORED, 18),
];

/// The play checks kept in the copy for episodes 1 and 2.
const EPISODE_1_OR_2_KEPT: [&str; 2] = [
    "play_check_recordings_equal_the_genuine_engine",
    "play_check_recordings_at_screen_size_11_equal_the_genuine_engine",
];
/// (text, replacement, occurrences in the shadowed-body copy) of the copy for episodes 1 and 2,
/// made after [`REPLACEMENTS`]: the demo read by the reader that admits episodes 1 and 2 with
/// `G_InitNew`'s clamps (g_game.c:1379-1412), the data loaded for its episode by the loader that
/// admits both, the session started on that episode, and the intermission's `J` row compared over
/// that episode's animations, ten on Episode 1's map and nine on Episode 2's (`NUMANIMS`,
/// wi_stuff.c:226-268).
const EPISODE_1_OR_2: [(&str, &str, usize); 6] = [
    (
        "    let data = match edit.sky {\n        None => SessionData::load_episode(&refs, &lumps, setting, 2),",
        "    let episode = EpisodeDemo::parse_episode_1_or_2(&lmp, mode).map_or(0, |d| d.episode);\n    \
         let data = match edit.sky {\n        \
         None => SessionData::load_episode_1_or_2(&refs, &lumps, setting, episode),",
        1,
    ),
    (
        "EpisodeDemo::parse(&lmp, mode).expect(\"an Episode 2 demo\")",
        "EpisodeDemo::parse_episode_1_or_2(&lmp, mode).expect(\"an Episode 1 or 2 demo\")",
        1,
    ),
    (
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, parameters, 2)",
        "Session::new_episode_bite_on_shadowed_body(data.clone(), settings, parameters, data.episode())",
        1,
    ),
    (
        "    let (w, wi, p) = (s.wminfo(), s.intermission(), &s.wminfo().plyr);\n",
        "    let (w, wi, p) = (s.wminfo(), s.intermission(), &s.wminfo().plyr);\n    \
         let nanims: u8 = if s.data().episode() == 1 { 10 } else { 9 };\n",
        1,
    ),
    ("(\"nanims\", 9),", "(\"nanims\", i64::from(nanims)),", 1),
    ("wi.anims[..9]", "wi.anims[..usize::from(nanims)]", 2),
];

/// (text, replacement, occurrences) of the copy for episodes 1 and 2 only, made last: its play
/// checks fail when they were given no recording, count the end rows equal and print a total line.
const PLAY_CHECK_COUNTS: [(&str, &str, usize); 6] = [
    ("; nothing without it\"]", "; fails without it\"]", 3),
    (
        "    if play_check().is_none() {\n        eprintln!(\"M7A_PLAY_CHECK is not set: no recordings to check\");\n        return;\n    }\n",
        "    assert!(play_check().is_some(), \"nothing was compared: M7A_PLAY_CHECK is not set; run \
         tools/local/episode_session_real.py, which sets it to each recording's play-check directory\");\n    \
         let mut total = [0_usize; 3];\n",
        2,
    ),
    (
        "        failed += usize::from(!diff.is_empty());\n    }\n    assert_eq!(failed, 0, \"recordings differing from the genuine engine\");",
        "        failed += usize::from(!diff.is_empty());\n        \
         total = [total[0] + 1, total[1] + d.tics, total[2] + d.end_rows];\n    }\n    \
         println!(\"PLAYCHECKTOTAL,{},{},{}\", total[0], total[1], total[2]);\n    \
         assert!(total[0] > 0, \"nothing was compared: no recording in the play-check directory\");\n    \
         assert_eq!(failed, 0, \"recordings differing from the genuine engine\");",
        1,
    ),
    (
        "        failed += usize::from(!diff.is_empty());\n    }\n    assert_eq!(failed, 0, \"recordings differing at screen size 11\");",
        "        failed += usize::from(!diff.is_empty());\n        \
         total = [total[0] + 1, total[1] + d.tics, 0];\n    }\n    \
         println!(\"PLAYCHECK11TOTAL,{},{}\", total[0], total[1]);\n    \
         assert!(total[0] > 0, \"nothing was compared: no recording with frames at screen size 11\");\n    \
         assert_eq!(failed, 0, \"recordings differing at screen size 11\");",
        1,
    ),
    (
        "    z_totals: usize,\n",
        "    z_totals: usize,\n    end_rows: usize,\n",
        1,
    ),
    ("d.judge(\"end\",", "d.end_rows += d.judge(\"end\",", 1),
];

/// One copy of the harness text: every replacement made exactly as often as stated, the tests in
/// `kept` kept and every other one compiled out; with `dropped`, every test must be named in
/// `kept` or `dropped` once, else every kept test must have been found.
fn copy(
    text: &str,
    replacements: &[(&str, &str, usize)],
    kept: &[&str],
    dropped: Option<&[&str]>,
) -> String {
    let mut text = text.to_owned();
    for (old, new, count) in replacements {
        assert_eq!(text.matches(old).count(), *count, "{old}");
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
        out.push_str(if kept.contains(&name) {
            "#[test]\n"
        } else {
            assert!(
                dropped.is_none_or(|d| d.contains(&name)),
                "the harness's test {name} is not named"
            );
            "#[cfg(any())]\n"
        });
        out.push_str(part);
        seen.push(name.to_owned());
    }
    seen.sort_unstable();
    let mut named: Vec<String> = (kept.iter().chain(dropped.unwrap_or(&[])))
        .map(|s| (*s).to_owned())
        .collect();
    named.sort_unstable();
    match dropped {
        Some(_) => assert_eq!(seen, named, "every named test once"),
        None => assert!(named.iter().all(|k| seen.contains(k)), "every kept test"),
    }
    out
}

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
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let shadowed = copy(&text, &REPLACEMENTS, &KEPT, Some(&DROPPED));
    fs::write(
        out_dir.join("m7a_session_bite_on_shadowed_body.rs"),
        shadowed,
    )
    .expect("written");
    text.push_str(END_ROW);
    // In each later copy every other test of the harness is named and compiled out.
    let dropped_but = |kept: &[&str]| -> Vec<&str> {
        (KEPT.iter().chain(&DROPPED).copied())
            .filter(|t| !kept.contains(t))
            .collect()
    };
    let episode_1_dropped = dropped_but(&EPISODE_1_KEPT);
    let episode_1 = copy(
        &text,
        &EPISODE_1_REPLACEMENTS,
        &EPISODE_1_KEPT,
        Some(&episode_1_dropped),
    );
    fs::write(out_dir.join("episode1_session_genuine.rs"), episode_1).expect("written");
    let both: Vec<_> = std::iter::once(&DEMO_END)
        .chain(&REPLACEMENTS)
        .chain(&EPISODE_1_OR_2)
        .chain(&PLAY_CHECK_COUNTS)
        .copied()
        .collect();
    let dropped = dropped_but(&EPISODE_1_OR_2_KEPT);
    let episode_1_or_2 = copy(&text, &both, &EPISODE_1_OR_2_KEPT, Some(&dropped));
    fs::write(
        out_dir.join("m7a_session_episode_1_or_2.rs"),
        episode_1_or_2,
    )
    .expect("written");
    let demo_end = copy(
        &text,
        &DEMO_END_REPLACEMENTS,
        &EPISODE_1_KEPT,
        Some(&episode_1_dropped),
    );
    fs::write(out_dir.join("episode_demo_end.rs"), demo_end).expect("written");
}
