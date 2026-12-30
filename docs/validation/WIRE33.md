# Wire 33 evidence record (a bite on a shadowed player)

**Pinned in part to tag `wires-1-33` (line added 2026-12-19).** Wire 33 stays on master; the parts of this record that run policies 23 to 32 (which the [fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile) removes from master) describe the tree at that tag, and their commands run in a checkout of the tag.

Observed results of wire 33 (`PlayerMonstersEpisode2V4`, captures `DSIM` 49, session `DSES` 6), recorded 2026-12-18 (America/Los_Angeles) on branch
`feat/wire33`, [PR #108](https://github.com/Copgunn/mutara/pull/108) (draft). The rule and what is admitted are in
[COMPATIBILITY](../COMPATIBILITY.md#wire-33-a-bite-on-a-shadowed-player), the formats in
[STATE_FORMAT](../STATE_FORMAT.md#dsim-v49--wire-33-a-bite-on-a-shadowed-player), the commands in
[TESTING](../TESTING.md#wire-33-a-bite-on-a-shadowed-player-against-the-genuine-engine), and the question, the rulings AA1 to AA6 and the choices AB1 to AB17 in the
[investigation](../E2M4_REFUSAL_INVESTIGATION.md). Exact review commits and CI belong to GitHub. Only counts, pass/fail facts and map names from the commercial IWAD appear here;
the owner's recording is his and is not committed.

**Tic convention.** A session tic is the 0-based index of a tic; a refusal at session tic N keeps the state after N tics. A capture *j* is the state after *j* session tics.

## 1. What was built

- **Policy 33** (`PlayerMonstersEpisode2V4`): wire 32 in every respect; the entry check of a Demon's or Spectre's bite also accepts `MF_SHADOW` on the bitten body. `DSIM` 49 is `DSIM` 48 with three values different (the version word, the profile and the context string).
- **The session:** a second episode-session configuration beside the frozen one (`DSES` 5), saved as `DSES` 6: `DSES` 5 with the version word and the level read as `DSIM` 49. `DDSP` 6, `DSND` 4 and the version 110 demo are unchanged.
- **`doom-play`:** Episode 2 runs the new configuration. **Episode 1 stays on wire 29 and keeps the stop** until its follow-up pull request (section 9).
- The `DSIM` 49 encoder (`tools/reference/level_snapshot_wire33.py`: wire 32's independent encoder with three constants changed, so independent of Rust but not a second independent encoding), the new golden `tests/reference/wire33_state.txt`, and a local replay tool (`tools/local/wire33_play_check.py`).
- The two existing harnesses are reused, not edited: each crate's build script writes a second copy of the harness with replacements that must each occur exactly the stated number of times (AB3), and only when tests are built (section 6). No test or fixture file on master is edited.

## 2. The two shadow-bite items against the genuine engine

SHADBITE (a Demon) and SHADSPEC (a Spectre, the hand-played case) are synthetic Episode 2 maps in which the player takes a partial-invisibility sphere and a monster bites him
([investigation §5](../E2M4_REFUSAL_INVESTIGATION.md#5-the-synthetic-item)). Registered mode, skill 3, 131 captures each. The expected digests come from the genuine engine (strict build) through independent encoders, never from Rust output.

| Comparison | Result |
| --- | --- |
| The simulation under wire 33 against `shadow_bite_state.txt` (`DSIM` 48, with the three values put back) | equal at all 131 captures of each item |
| The same against `wire33_state.txt` (`DSIM` 49, wire 32's encoder with three constants changed) | equal at all 131 captures of each item (262 captures in the file) |
| Planted fault `faceshadow` (`A_FaceTarget` without the shadow draws, p_enemy.c:794-795) | first differing capture 20, both items |
| Planted fault `shadowmiss` (`A_SargAttack` never in range of a shadowed target, p_enemy.c:943) | first differing capture 36, both items |
| The tool's self-tests (the flag cleared in capture 36; the last byte of capture 36 changed) | all detected, both items |
| The `DSIM` 49 reader on every genuine-encoded capture | reads all |
| The episode session (`DSES` 6) through both items, against both goldens | equal at every capture; `DSES` 6 equals `DSES` 5 but for its version word and the level's three values, in lock step over the 72 level states before the frozen session's refusal |

In the gate of section 6: `wire33_genuine_tests` 3 tests passed (equality on both items, the planted faults, the refusals of policies 23 to 32) and `wire33_shadow_session` 2 tests passed. Where the bite lands: captures 36, 94 and 120 (health 100 to 64, 64 to 52, 52 to 20).

## 3. Wires 23 to 32 refuse the same tic

Both items on the policies of master's code and again after the change: **policies 24 to 32 refuse at session tic 35, the first bite, with `PlayerBody(Invariant)`.** Policy 23 takes no skill but medium and refuses the items' skill 3 at the load
(`PlayerBody(Unsupported)`); run at skill 2 as a stand-in (the same things spawn) it refuses the bite at the same tic (AB7). The frozen session configuration (wire 32, `DSES` 5) refuses both items at session tic 35. This is the claim "wires 23 to 32 unchanged".

## 4. Wire 32's evidence under wire 33

| Item | Result |
| --- | --- |
| Wire 32's 53 CI items, each run under wire 33 against the genuine engine's goldens | equal to each item's end: 17,264 captures; 19 harness tests pass (the planted faults of wire 32 are caught at their captures) |
| The M7a session's CI evidence under the new configuration (every stream, the restore from `DSES` 6 before every tic, the planted faults) | 14 runs, 6,282 tics, every stream equal; 22 planted-fault cases caught at their places |
| `wire33_session` (7 tests: those three comparisons, the two local play checks, the scripted recorder and the lock-step test of section 6) | 7 passed |
| `wire33_session` re-run 2026-12-18 after the independent read (section 9): 10 tests, the seven above, the demo header's clamps, the app's Episode 2 recording and the fuzz seed writer | 10 passed. **In CI six compare anything** (every stream, restore, planted faults, clamps, app recording, lock step); the two play checks, the recorder and the seed writer do nothing without `M7A_PLAY_CHECK`, `M7A_RECORD` or `WIRE33_FUZZ_SEEDS` |
| The clamps: `CLAMPM0` (E2M1) and `CLAMPM10` (E2M9) under the new configuration | 35 tics, 70 session rows, 36 captures and 35 sound rows equal, each |
| The app recording as doom-play does (registered skill 4 with `-respawn` and `-fast`; retail skill 3) | the header `[110, skill, 2, 1, 0, r, f]`, 170 tics each replayed to an equal `DSES` 6 state; with the app's loader planted to the frozen configuration in the working tree (reverted, never committed) it failed on its configuration check |

**Not re-run under wire 33: the 488-run Episode 2 real-map matrix.** It is wire 32's evidence ([the M7a session record §5](M7A_SESSION.md#5-the-real-maps-local-only-counts-only)); by the owner's ruling of 2026-12-18
([investigation §10.5](../E2M4_REFUSAL_INVESTIGATION.md#105-the-owners-rulings-on-wire-33-2026-12-18), AB4) it stays wire 32's, and what was run under wire 33 is the CI items above, the two shadow items and the owner's recording (section 5).
Wire 33 differs from wire 32 only where wire 32 refuses, and no run of the matrix refused; that is the reason for the ruling, not a proof that the matrix would be equal.

## 5. The owner's recording, replayed through the new session

The recording (E2M2 started in registered mode at skill 2; 38,224 tics; hand-played, ending at the refused tic of the investigation) was copied to scratch and only read. The Rust session refuses at the next tic under wire 32; the genuine engine plays it.
Two scratch copies each had **70 commands appended** (70 idle; 70 with the attack button), which are stand-ins: the owner's real command at tic 38,224 is not known. Both bite and both are played.
`tools/local/wire33_play_check.py` against the genuine engine (strict build), with its self-test:

| Copy | Tics | Session rows | Captures | Frames at size 10 | Sound rows | E2 rows | First difference |
| --- | ---: | ---: | ---: | --- | ---: | ---: | --- |
| appended idle | 38,294 | 77,096 | 38,041 | 38,294 (110 masked, 0 not compared by digest) | 50,706 | 10 | none |
| appended attack | 38,294 | 77,096 | 38,041 | 38,294 (110 masked, 0 not compared by digest) | 50,711 | 10 | none |

Every stream equal through and past session tic 38,224; 0 paused frames; each copy has four level starts (E2M2 twice, E2M3, E2M4). The genuine side wrote 38,044 captures per copy (a later level's first capture shares its load tic and counts once on the Rust side).
**Self-test:** one command changed at tic 20 and one extra genuine `P_Random` draw before tic 20 each gave a first difference at tic 20. **Verdict `PASS`, 97 min 24 s of wall time with nothing else heavy running** (not a speed figure).
What the recording itself shows on real maps, and the README's figures from it, are in [the M7a session record §9.1](M7A_SESSION.md#91-addendum-the-owners-fourth-recording-2026-12-18) and [§8.3](M7A_SESSION.md#83-the-readmes-tic-figures-with-the-owners-fourth-recording-2026-12-18).

## 6. Build scripts and the lock-step comparison (rulings AB13 and AB14)

- **AB13, the build scripts cannot stop a plain build.** Each of `doom-sim` and `doom-game` has a cargo feature `generated-harnesses`, turned on by the crate's own dev-dependency (test builds only); the build script writes nothing without it (32 added lines). With the feature off a test build stops at a `compile_error!`. Proved by planting a change at one replacement site of each harness in the working tree (reverted, never committed): `cargo build -p doom-play` and its `--release` build finished, and the test builds of both crates stopped in their build scripts naming the replacement.
- **AB14, `DSES` 6 against `DSES` 5 in lock step.** The test `dses_6_is_dses_5_in_the_intermission_the_finale_and_the_melt` runs both sessions over the seven items of the restore comparison and compares the saved bytes before every tic and melt step, each embedded level field by field against the `DSIM` 48 one with `profile` and `context.schema` put back (added after the read of section 9; the same counts on its re-run); the states compared equal at **1,312 in a level, 468 in the intermission, 3,851 in the finale and 1,079 in the melt** (CHAIN2, SECRET2, PAUSE2, BOSSE2M8, BOSSE8R, REBORN2, FINALE2).
- **The first gate** (run 2026-12-18 on the tree of commits `6e32c6d1` and `eb56b418`; the final gate, on the later head, is the next item; see also section 13): format, format of the fuzz workspace, build, Clippy with warnings denied, the workspace tests (2,548 passed, 0 failed, 121 ignored), the release simulation and type tests, warnings-denied rustdoc, `tools/check_docs.py`, a build on Rust 1.85.0, the four wire 33 comparisons of section 2 and 4 on stable in release, and `wire33_session` on 1.85.0: **every one exited 0.**
- **The final gate** (run 2026-12-18 at `e176878e`, the last commit that changes code or tests; the commits after it are documents): format and the fuzz workspace's format; build; Clippy over the workspace and all targets with warnings denied; the debug workspace tests on stable (2,548 passed, 0 failed, 125 ignored) and on Rust 1.85.0 (the same counts); the release simulation and type tests (1,676 passed, 0 failed, 74 ignored); warnings-denied rustdoc; in release on stable with generated inputs, the wire 33 comparisons (the `DSIM` 49 reader 1 test, the two items 3, wire 32's items under wire 33 19, `wire33_session` 10, `wire33_shadow_session` 3), the wire 32 comparisons (`wire32_genuine_tests`, 20, with the genuine captures of `wire32_goldens.py --check --selftest --emit`, which matched its 53 items and 17,629 captures) and `m7a_session` (22); `wire33_goldens.py --check --selftest --emit` (2 items, 262 captures): **every one exited 0.** `cargo fmt` (both workspaces) and Clippy were also run on each of the 15 commits after `6e92b8d5`, in a scratch worktree: all exited 0. The first try of the wire 32 step exited 101 because its reader test was given no captures; it passed once they were generated.
- **The instruction-count gate** (2026-12-18, run alone with no other build or test going; Rust 1.85.0, one code-generation unit, a fresh target directory on the Linux disk at `~/scratch/wire33/ir/target`): `tools/bench_advance.py ir --check` exited 0 at the 3.0% threshold. The nine workloads stand 0.55% to 1.96% above the baseline in instructions (the largest is `TFRAG1_wire24`), with the `malloc`, `realloc` and `memcpy` call counts unchanged. These are instruction counts of the gate's build against a baseline that is not re-recorded per wire, not this wire's own cost and not speed.

## 7. Fuzzing the two new readers

Commits `1039802c`, `b5925c52` and `dd188bb2`: targets `wire33_dsim49` (the `DSIM` 49 reader, which the `DSIM` 48 and 47 readers must refuse on what it accepts) and `wire33_dses6` (the `DSES` 6 reader), with seeds from the genuine and session items (245 seeds for `wire33_dsim49`, the largest 48,722 bytes, `-max_len` 131,072; 90 for `wire33_dses6`, the largest 205,913 bytes, `-max_len` 300,000).
`cargo-fuzz 0.13.2`; logs, corpora and artifacts outside the repository. The workspace forbids `unsafe`, so a sanitizer covers only the readers.

| Run | `wire33_dsim49` | `wire33_dses6` |
| --- | ---: | ---: |
| Seed replay, AddressSanitizer, leak detection on | 246 runs, exit 0 | 91 runs, exit 0 |
| Coverage-guided campaign, AddressSanitizer, 601 s, `-seed=1 -timeout=20 -rss_limit_mb=2048` | 2,690,888 runs | 781,853 runs |
| Coverage-guided campaign, no sanitizer, same options | 8,276,010 runs, exit 0 | 2,824,455 runs, exit 0 |

**Added 2026-12-29:** the target `wire33_dses6` was retired on this date by the owner's ruling ([FOLD_INVESTIGATION §14.11](../FOLD_INVESTIGATION.md#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29)): since fold step 2 the `DSES` 6 reader admits Episodes 1 and 2, and the target asserted Episode 2. The runs in this section stand as they were made. The target is in the tree at tag `wires-1-33`; on master the reader's target is `episode_dses6`.

**No finding:** no error line and no artifact in any campaign. **The two AddressSanitizer campaigns' exit codes were not captured**; their logs end with "Done N runs" and no error line. Leak detection was on in those runs (the default), so they are LeakSanitizer-covered for the readers only, not for the genuine engine.
**Leak-detection check:** a planted leak (the re-decoded value forgotten, not committed) with leak detection on made both targets exit with libFuzzer status 77 (`cargo-fuzz` exit 1) and write a `leak-` artifact; with `detect_leaks=0` both exited 0. **The first planted leak, a forgotten 64-byte vector, was not detected** (the optimizer removed it), so it proves nothing; the second form was detected. The plant was reverted and the replays passed again.

## 8. Mutation testing

**The GitHub run** (the `run-mutants` label on head `93247f7b`, 2026-12-18; Mutants run 50418909847, all 123 jobs successful, 120 of 120 shards with results). It judges each mutant of the diff by the tests CI can run without generated inputs, so the comparisons with the genuine engine do not take part.

| Planned | Judged | Caught | Missed | Timeout | Unviable | Not judged |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 177 | 177 | 119 | 29 | 0 | 29 | 0 |

The 29 missed, by file: `crates/doom-game/src/app/mod.rs` 2 (the recorder's condition), `session/finale_melt.rs` 7, `session/state_v2.rs` 9, `session/state_v6.rs` 4, `crates/doom-sim/src/demon.rs` 7 (the bite's entry check). The list is in the run's summary on GitHub.

**The local pass** (2026-12-18, the 29 missed mutants at head `c2b88d92`, a scratch worktree on the Linux disk, release builds, one mutant at a time). Each mutant was applied as cargo-mutants wrote it and judged with the genuine comparisons switched on by their generated inputs: for a `doom-sim` mutant `cargo test --release --locked -p doom-sim --lib wire33 -- --include-ignored` first (30 tests: `wire33_tests`, the comparisons of section 2 with the `DSIM` 49 reader over the 262 genuine captures, and wire 32's items under wire 33), then for every mutant `cargo test --release --locked -p doom-game --lib --test wire33_session --test wire33_shadow_session --test m7a_session -- --include-ignored` and `cargo test --release --locked -p doom-play`. The unmutated tree passed all of it first.

| Mutants | Caught | Left |
| ---: | ---: | ---: |
| 29 | 22 | 7 |

Caught, by file: `app/mod.rs` 1, `session/finale_melt.rs` 7, `session/state_v2.rs` 9, `session/state_v6.rs` 3, `demon.rs` 2. **Two of them hung a test:** with the `new_display` and `new_sound` arms of `finale_melt.rs` deleted, 16 tests of `m7a_session` failed and one more never ended; that test process was stopped by hand after more than five minutes. They are counted as caught by the tests that failed, not as timeouts.

**The 7 left: 1 killed by a new test, 6 argued.**

- `session/state_v6.rs:64`, `SessionStateV6::check` returning `Ok(())`: **killed** by the new test `dses_6_check_refuses_what_its_reader_refuses` in `wire33_shadow_session.rs` (it passes unmutated and fails on the mutant; it needs the generated inputs, so CI runs it in the wire 33 session step). The function has no caller in the shipped path, where the decoder and the restore apply the same rule directly.
- `demon.rs:130`, `:131`, `:132`, `|` to `^` in the allowed flags (3): **equivalent.** The five terms are pairwise disjoint bit sets, so `^` gives the same value; `saw_bite_tests::the_allowed_flag_terms_are_disjoint` and `wire33_tests::the_shadow_term_is_disjoint_from_the_other_allowed_flags` hold that.
- `demon.rs:147:28`, `&` to `^` and `&` to `|` in the planted fault `shadowmiss` (2): **not in the shipped binary and without effect where it is used.** The line is inside `#[cfg(test)]`. A player's body always carries its type's flags, so both mutants make the condition true for every body, and the plant would then also drop a bite on a body without `MF_SHADOW`. Its one user, `the_shadow_faults_are_caught_at_their_variants_captures`, runs the two shadow items, whose bodies carry `MF_SHADOW` from capture 1 and are first bitten at capture 36.
- `app/mod.rs:635:35`, `&&` to `||` in `GameData::recorder` (1): **equivalent**, by the argument of the [M7a session record](M7A_SESSION.md#8-fuzzing-mutation-ci-the-pictures-and-the-hand-test) for the same operator. The two forms differ only for session data in an Episode 1 configuration (the two episode configurations are set only together with a session), which would get `Recorder::new_episode(1, ...)`, whose bytes and admitted commands equal those of the writers it replaces.

**After both:** of the 148 mutants built and tested, 142 are caught (119 on GitHub, 22 by the local pass, 1 by the new test) and 6 are argued; none is left open. The Mutants run was not repeated on the final head. The rows are in [TESTING's mutation totals](../TESTING.md#mutation-totals).

## 9. Independent read

**Read 1** (a fresh reviewer, 2026-12-18): `git diff origin/master..dd188bb2` read through `git show` only, against the C at `a77dfb96`. **0 MUST, 4 SHOULD, 10 NOTE.**

- **Verified by reading:** that wires 1 to 32 cannot behave differently (every changed `matches!`, the snapshot version, the readers' refusals, the `DSES` 2 to 5 sites); the bite path against p_enemy.c:794-795, 935-948, 174-192 and p_inter.c:775-918, and that the allowed flags are complete for a single-player body without cheats; the build scripts' replacement counts and test lists; the put-back helpers, fuzz targets and Python tools; the naming and commit rules; the CI filters against the `6e92b8d5` log.
- **Not verified by it** (nothing built or run; the disk was below its floor): compiling, Clippy, rustdoc, format, the test and capture counts, the Python tools, fuzz builds, sanitizer and instruction-count gate, the local-only tests, and commits after `dd188bb2`.
- **SHOULD 1**, a genuine comparison (`CLAMPM0`, `CLAMPM10`) left out undeclared: kept (`0dd178ee`); AB12 carries a dated correction.
- **SHOULD 2**, no CI test reached doom-play's Episode 2 loader, session arm and recorder: the app-recording test kept with counted replacements and a check of the app's configuration (`0dd178ee`); section 4 has its failure when planted.
- **SHOULD 3**, the lock-step test swapped the whole level unseen: it now compares the levels field by field first (`e594f76a`).
- **SHOULD 4**, a comment in `demon.rs` cited a test and a mutants run covering four of the five flag terms: corrected (`7317f0ac`).
- **NOTEs:** the two stale comments corrected (`7317f0ac`); the seed writer fails on a refused tic (`e594f76a`); the local-only tests, the reader's coverage, the whole-capture comparisons, the encoder's independence and the dropped self-test stated in section 13; CI time in section 10; the state of the record at `dd188bb2` is superseded by later commits.

**Read 2** (a fresh reviewer, 2026-12-18): `git diff dd188bb2..d8791dde` read through `git show` and `git diff` only, plus two read-only scripts on that output. **0 MUST, 4 SHOULD, 8 NOTE.**

- **Verified by reading:** that each read 1 finding was fixed; that the harness file is unchanged and the build script's 13 replacements each occur once, with the 8 kept and 22 dropped tests disjoint and covering all 30; that no call site of the two newly kept tests is left on the frozen configuration; that the lock-step test cannot pass if the levels differ beyond the version word, `profile` and `context.schema`; that the changed lines of `demon.rs` and `finale_melt.rs` are comments only and their C citations are right; and that the links on the added lines resolve. **Not verified by it:** compiling, Clippy, rustdoc, format, any test count, CI.
- **SHOULD 1**, status lines said AB1 to AB16 all await the owner and AB12 widened after its ruling without saying so: AB1 to AB15 are stated as ruled, AB16 and the new AB17 (eight kept tests) as awaiting him.
- **SHOULD 2**, the gate's later heads: section 13 names the commits after it and what was and was not run on them.
- **SHOULD 3**, the wire 29 merge date: 2026-11-28 in COMPATIBILITY.
- **SHOULD 4**, a CI table: replaced by prose in section 10.
- **NOTEs:** the thin margin of figure 1 stated in M7A_SESSION §8.3; the replacement descriptions and file headers completed; small wording points fixed; the Episode 1 screen described as naming `PlayerBody(Invariant)`; the stale AA1 to AA6 status in docs/README fixed. Left alone: the stale field docs in `crates/doom-game/src/session/mod.rs` (code file); the `.err()` and shared-reader notes (no change needed).

## 10. CI

The exact-head CI belongs to GitHub and is not tabulated here. Observed: run 50366136587 on `3065e8e3` and run 50389541145 on `6e92b8d5` both succeeded; the latter was the first to build and run the session step on Windows and macOS.

**CI time (the read's observation):** Windows took 36.8 min of its 45-minute cap at `6e92b8d5` (20.9 min on master `69716cf1`); most of the growth is in steps wire 33 did not change, so runner speed may explain it. Watch the cap.

The exact-head run of the final head and the post-merge run on master are on the PR and on GitHub, not here.

## 11. The picture

<p align="center"><img src="../media/wire33-shadow-bite.gif" alt="Three panels: the Rust 3D view of a small red room where a Demon bites the player, a readout of the original's and Rust's health and random index at each bite, and the pixels changed since the last tic." width="640"></p>

*A Demon bites a player who holds partial invisibility: the original's recorded health and random index beside Rust's.*

`tools/media/wire33_readme_visual.py` writes it from the synthetic item SHADBITE (captures 12 to 124, every 2nd tic, 57 frames; no IWAD). **These are Rust frames and are not compared with the original's pictures**: no genuine frame stream exists for the item. The readout's numbers are the original's (the M rows of `tests/reference/shadow_bite_state.txt`) and Rust's, and the script writes nothing unless they agree at all 12 entries into a melee state; the bites are at captures 36, 94 and 120 (health 100 to 64, 64 to 52, 52 to 20). The equality of the whole state at every capture is section 2's, not the script's. Observed 2026-12-18: two runs wrote the same bytes, `--check` exited 0, `--selftest` (one expected health raised in memory) exited 1 naming capture 36, and wire 32's `--check` still found its two animations identical after the example gained its `--policy 33` option. It is in the [gallery](../GALLERY.md#game-logic).

## 12. The hand test

**Done by the owner on 2026-12-18; no TIC REFUSED screen. His three recordings replay equal against the genuine engine ([§12.1](#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).** The instructions, as they were given: the artifact is `doom-play-windows-x86_64`, built by the `Windows artifact` workflow when the label `windows-artifact` is put on the pull request; its run is on the PR. The commands (from a command prompt; `DOOM.WAD` is the owner's IWAD):

```
doom-play.exe --iwad C:\path\to\DOOM.WAD --map E2M4 --game-mode registered
doom-play.exe --iwad C:\path\to\DOOM.WAD --map E2M6 --game-mode registered
```

E2M4 in registered mode is where the owner's recording met the bite; E2M6 is the alternative, with a sphere near Demons. **What to look for:** take the partial-invisibility sphere and let a Demon or Spectre bite while it lasts. The bite lands (health drops), play continues and no TIC REFUSED screen appears. On an Episode 1 map (`--map 1` to `9`) the same bite still stops the session with TIC REFUSED until the follow-up pull request (section 13).

### 12.1 The hand test and the replay of its recordings (2026-12-18)

**The hand test** (the owner, 2026-12-18, about 21:31 to 22:21 America/Los_Angeles; `doom-play-windows-x86_64` from artifact run 50444219823, built from head `fc2c10df`; his retail `DOOM.WAD` with registered mode forced; `--bindings modern`, `--fullscreen`; started at E2M4). His observations, not tests: two early attempts at skill 2, which he found too hard from a pistol start, then a third session at skill 0. In the third he took the partial-invisibility sphere and was bitten by Demons many times while invisible ("like a thousand times", his words; the count is below). Play continued and **he saw no TIC REFUSED screen.** `doom-play` reported that the session ended in E2M4 after 6,531 tics with no refusal, 0 audio underruns, 0 overruns and 0 failed session writes.

**His three recordings against the genuine engine** (local only, 2026-12-18; `tools/local/wire33_play_check.py` at head `fc2c10df`, registered mode, each at the skill its file name and its header carry, on a scratch copy of the IWAD whose SHA-256 digest equals that of the `DOOM.WAD` in his IWAD folder). The recordings were copied from his sessions folder to scratch (the copies' SHA-256 digests equal the originals'), only read, and **are not committed**; only the counts below are kept. One run with the self-test, on the first recording: one command changed at tic 20 and one extra genuine `P_Random` draw before tic 20 each gave a first difference at tic 20. **Verdict `PASS`: no difference and no refusal on any tic of any recording.** Session tics are 0-based.

| Recording (UTC stamp) | Skill | Tics | Session rows | Captures | Frames at size 10 (masked) | Sound rows | E2 rows | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| E2M4 `053138` | 2 | 1,657 | 3,314 | 1,658 | 1,657 (6) | 2,241 | 2 | equal |
| E2M4 `053227` | 2 | 10,732 | 21,464 | 10,733 | 10,732 (13) | 14,704 | 2 | equal |
| E2M4 `061719` | 0 | 6,531 | 13,062 | 6,532 | 6,531 (12) | 8,492 | 2 | equal |
| Sum | | 18,920 | 37,840 | 18,923 | 18,920 (31) | 25,437 | 6 | |

Every stream the tool compares was compared on every tic: the session rows, the level captures (the genuine engine through the independent `DSIM` 48 encoder, against the `DSIM` 49 capture with the three values put back), the sound rows, the E2 rows and the frames at screen size 10; 0 frames were left uncompared by digest, and the masked ones are compared by the masked digest. No recording holds a pause command (0 paused frames). The genuine side wrote 1,658, 10,734 and 6,532 captures; the second recording has two level starts, and a later start's first capture shares its load tic and counts once on the Rust side.

**The bites on the shadowed player, counted from the genuine engine's own rows.** A scratch script (not committed) ran the same strict genuine build again on each recording, keeping its per-tic dumps, and read them. A bite attempt is a Demon or Spectre entering `S_SARG_ATK3` (whose action is `A_SargAttack`, info.c:623) with the player's body as its target; it landed when the player's health or armour fell on that tic and the player's `attacker` (p_inter.c:874) is that monster. `MF_SHADOW` is read on the player's body in that tic's dump. No tic had two attempts together with a fall, and no fall on an attempt's tic had another attacker, so the rule left nothing to judge.

| Recording | Tics with `MF_SHADOW` on the body | Sphere pickups | Bite attempts (on the shadowed body) | Bites landed (on the shadowed body) | First bite on the shadowed body | How the session ended |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| `053138` (skill 2) | 888 | 1, at tic 769 | 0 (0) | 0 (0) | none | the player dies at tic 1502, still shadowed; the recording ends at tic 1656 with him dead |
| `053227` (skill 2) | 0 | 0 | 0 (0) | 0 (0) | none | the player dies at tic 10670, the level starts again at tic 10707, and the recording ends 25 tics into the new start, alive |
| `061719` (skill 0) | 3,509 | 2, at tics 1906 and 5122 | 59 (57) | **35 (35)** | **session tic 2063** (health 85 to 67) | the last bite, a Spectre's at tic 6319, kills him (health 16 to 0); the recording ends at tic 6530 with him dead and the second sphere still running |

**So the hand test shows the bite on a real map 35 times, in one recording:** 28 by Demons and 7 by Spectres, every one on a body carrying `MF_SHADOW`, 2 under the first sphere (tics 2063 and 2126) and 33 under the second (tics 5341 to 6319), taking 306 points of health in all (at skill 0 the damage is halved, p_inter.c:799). Session tic 2063 is the first tic that wire 32's check would refuse (by the rule of section 3; the recording was not run under wire 32). 22 of the 57 attempts on the shadowed body did not land. **The two skill 2 recordings hold no bite at all**: in the first he takes the sphere and dies with no Demon or Spectre reaching its bite, and in the second he takes no sphere; they are equal real-map play and count as sessions, but they show nothing about the rule of this wire.

**Limits of this replay.** Frames at screen size 11 were not compared. The recordings are in registered mode on E2M4 only, without `-fast` or `-respawn`; none reaches an exit. The bite count is read from the genuine side alone; that the Rust side has the same bites follows from the captures and session rows being equal on every tic, not from a second count. The replay took 15 min 53 s of wall time while the bite-counting runs of the genuine engine ran beside it; that is not a speed figure. **The hand-played and distinct-recording figures** with these three recordings are in [the M7a session record §8.4](M7A_SESSION.md#84-the-readmes-tic-figures-with-the-wire-33-hand-test-2026-12-18).

## 13. Not run, and limits

- **Episode 1 keeps the stop** until its follow-up pull request: a Demon's or Spectre's bite on a player holding partial invisibility stops an Episode 1 session with `PlayerBody(Invariant)` and the TIC REFUSED screen. Its move needs a session configuration over wire 33 with a format of its own and its evidence re-run in full (sized in [investigation §10.1](../E2M4_REFUSAL_INVESTIGATION.md#101-what-moving-episode-1-costs) at several times the two-hour limit); nothing of it is built here.
- **The 488-run Episode 2 matrix was not re-run** (section 4): it is wire 32's.
- **Frames at screen size 11 of the recording were not compared** (the play check renders size 10).
- **The recording's appended commands are stand-ins** (idle; attack): the owner's real command at tic 38,224 is unknown, the genuine runs of the appended copies used the strict build only, and no real map reaches the bite except through the owner's recording. (Added 2026-12-18 after the hand test: his third hand-test recording reaches the bite on E2M4 35 times with no appended command, [§12.1](#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18).)
- **Leak detection:** the genuine engine's address builds run with `ASAN_OPTIONS=detect_leaks=0`, so they are not LeakSanitizer coverage; the fuzz campaigns of section 7 are the only LeakSanitizer coverage, of the Rust readers.
- **After the gate of section 6** came: `3633ed39` (the `--help` string of `doom-play`), `7317f0ac` (comments and rustdoc text in `demon.rs` and `finale_melt.rs`, no code token), `0dd178ee` (`crates/doom-game/build.rs`: two more kept tests and five more replacements), `e594f76a` (the lock-step test compares the levels field by field; the seed writer fails on a refused tic), the two fuzz targets and the documents. **Run on them:** `cargo fmt --all -- --check`, Clippy over the workspace and all targets with warnings denied, `wire33_session --ignored` in release (10 passed), `wire33_shadow_session --ignored` (2 passed), doom-sim `wire33_tests` (5 passed), `cargo test -p doom-play` (194 passed), warnings-denied rustdoc (exit 0 at `d8791dde`) and `tools/check_docs.py`. **Not run on them:** the debug workspace test suite and Rust 1.85.0, locally, because the Windows drive was under its 20 GB floor; CI runs both on GitHub. Both were run later, in the final gate of section 6.
- **Local-only tests of `wire33_session`:** the two play checks, the scripted recorder and the seed writer pass in CI without doing anything (section 4); CI's comparisons in that target are the other six.
- **The `DSIM` 49 reader** is not run over wire 32's 53 items (the generated wire 32 harness leaves out its reader test). It reads the 262 genuine-encoded captures, every capture of the two shadow items, `dsim49_is_dsim48_but_for_the_three_values_on_every_capture`, the lock-step states and the refusal tests; it is the `DSIM` 48 reader with the shadow flag chosen by version.
- **Whole captures:** the genuine digests leave out `map.*` and the events other than sounds (the existing design). A `DSIM` 49 capture is compared in full with a `DSIM` 48 one only in that three-value test, the 72 shadow-item states and the M7a level states of the lock-step test.
- **The `DSIM` 49 golden** is wire 32's independent encoder with three constants changed: independent of Rust, not a second independent encoder.
- **The M7a harness's self-test** `the_masked_digest_comparison_can_fail` is left out of the generated copy; that the copy can fail is shown by its planted-fault test.
- The owner's two audio underruns were not part of this work ([the note's AA6](../E2M4_REFUSAL_INVESTIGATION.md#81-the-owners-rulings-2026-12-18)).
- AB1 to AB15 were ruled by the owner on 2026-12-18 ([§10.5](../E2M4_REFUSAL_INVESTIGATION.md#105-the-owners-rulings-on-wire-33-2026-12-18); AB13 and AB14 changed by him). AB16 (how the build scripts are kept out of a plain build) and AB17 (eight kept tests, not the six of AB12 as ruled) he took as recommended later the same day. He also ruled that day that the optional `--policy 33` flag on the existing `wire32_frames` example (section 11) is kept.
