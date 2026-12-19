# Wire 33 evidence record (a bite on a shadowed player)

Observed results of wire 33 (`PlayerMonstersEpisode2V4`, captures `DSIM` 49, session `DSES` 6), recorded 2026-12-18 (America/Los_Angeles) on branch
`feat/wire33`, [PR #108](https://github.com/Copgunn/mutara/pull/108) (draft). The rule and what is admitted are in
[COMPATIBILITY](../COMPATIBILITY.md#wire-33-a-bite-on-a-shadowed-player), the formats in
[STATE_FORMAT](../STATE_FORMAT.md#dsim-v49--wire-33-a-bite-on-a-shadowed-player), the commands in
[TESTING](../TESTING.md#wire-33-a-bite-on-a-shadowed-player-against-the-genuine-engine), and the question, the rulings AA1 to AA6 and the choices AB1 to AB17 in the
[investigation](../E2M4_REFUSAL_INVESTIGATION.md). Exact review commits and CI belong to GitHub. Only counts, pass/fail facts and map names from the commercial IWAD appear here;
the owner's recording is his and is not committed.

**Lines marked `PENDING(...)` are not yet known.** They are filled in by a later commit, and nothing in this record claims them.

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
- **The gate** (run 2026-12-18 on the tree of commits `6e32c6d1` and `eb56b418`; not re-run as a whole on later heads, which add fuzz targets, documents and the code changes of section 9; see section 13): format, format of the fuzz workspace, build, Clippy with warnings denied, the workspace tests (2,548 passed, 0 failed, 121 ignored), the release simulation and type tests, warnings-denied rustdoc, `tools/check_docs.py`, a build on Rust 1.85.0, the four wire 33 comparisons of section 2 and 4 on stable in release, and `wire33_session` on 1.85.0: **every one exited 0.**

## 7. Fuzzing the two new readers

Commits `1039802c`, `b5925c52` and `dd188bb2`: targets `wire33_dsim49` (the `DSIM` 49 reader, which the `DSIM` 48 and 47 readers must refuse on what it accepts) and `wire33_dses6` (the `DSES` 6 reader), with seeds from the genuine and session items (245 seeds for `wire33_dsim49`, the largest 48,722 bytes, `-max_len` 131,072; 90 for `wire33_dses6`, the largest 205,913 bytes, `-max_len` 300,000).
`cargo-fuzz 0.13.2`; logs, corpora and artifacts outside the repository. The workspace forbids `unsafe`, so a sanitizer covers only the readers.

| Run | `wire33_dsim49` | `wire33_dses6` |
| --- | ---: | ---: |
| Seed replay, AddressSanitizer, leak detection on | 246 runs, exit 0 | 91 runs, exit 0 |
| Coverage-guided campaign, AddressSanitizer, 601 s, `-seed=1 -timeout=20 -rss_limit_mb=2048` | 2,690,888 runs | 781,853 runs |
| Coverage-guided campaign, no sanitizer, same options | 8,276,010 runs, exit 0 | 2,824,455 runs, exit 0 |

**No finding:** no error line and no artifact in any campaign. **The two AddressSanitizer campaigns' exit codes were not captured**; their logs end with "Done N runs" and no error line. Leak detection was on in those runs (the default), so they are LeakSanitizer-covered for the readers only, not for the genuine engine.
**Leak-detection check:** a planted leak (the re-decoded value forgotten, not committed) with leak detection on made both targets exit with libFuzzer status 77 (`cargo-fuzz` exit 1) and write a `leak-` artifact; with `detect_leaks=0` both exited 0. **The first planted leak, a forgotten 64-byte vector, was not detected** (the optimizer removed it), so it proves nothing; the second form was detected. The plant was reverted and the replays passed again.

## 8. Mutation testing

**The GitHub run** (the `run-mutants` label on head `93247f7b`, 2026-12-18; Mutants run 50418909847, all 123 jobs successful, 120 of 120 shards with results). It judges each mutant of the diff by the tests CI can run without generated inputs, so the comparisons with the genuine engine do not take part.

| Planned | Judged | Caught | Missed | Timeout | Unviable | Not judged |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 177 | 177 | 119 | 29 | 0 | 29 | 0 |

The 29 missed, by file: `crates/doom-game/src/app/mod.rs` 2 (the recorder's condition), `session/finale_melt.rs` 7, `session/state_v2.rs` 9, `session/state_v6.rs` 4, `crates/doom-sim/src/demon.rs` 7 (the bite's entry check). The list is in the run's summary on GitHub.

PENDING(the local pass on those 29 with the genuine comparisons, the tests or arguments for what it leaves, and the row for TESTING's mutation totals. **Not run:** it was not started because the Windows drive that hosts the machine's disk was at 17 GB free, under the 20 GB floor for heavy local batches.)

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

PENDING(the exact-head run of the final head and the post-merge run on master: on the PR and on GitHub).

## 11. The picture

PENDING(a picture of the bite, if one shows it well; the committed script that generates it and the gallery entry).

## 12. The hand test

PENDING(the Windows artifact, and the owner's hand test of an Episode 2 bite on a shadowed player; the commands and the route are the owner's to run).

## 13. Not run, and limits

- **Episode 1 keeps the stop** until its follow-up pull request: a Demon's or Spectre's bite on a player holding partial invisibility stops an Episode 1 session with `PlayerBody(Invariant)` and the TIC REFUSED screen. Its move needs a session configuration over wire 33 with a format of its own and its evidence re-run in full (sized in [investigation §10.1](../E2M4_REFUSAL_INVESTIGATION.md#101-what-moving-episode-1-costs) at several times the two-hour limit); nothing of it is built here.
- **The 488-run Episode 2 matrix was not re-run** (section 4): it is wire 32's.
- **Frames at screen size 11 of the recording were not compared** (the play check renders size 10).
- **The recording's appended commands are stand-ins** (idle; attack): the owner's real command at tic 38,224 is unknown, the genuine runs of the appended copies used the strict build only, and no real map reaches the bite except through the owner's recording.
- **Leak detection:** the genuine engine's address builds run with `ASAN_OPTIONS=detect_leaks=0`, so they are not LeakSanitizer coverage; the fuzz campaigns of section 7 are the only LeakSanitizer coverage, of the Rust readers.
- **After the gate of section 6** came: `3633ed39` (the `--help` string of `doom-play`), `7317f0ac` (comments and rustdoc text in `demon.rs` and `finale_melt.rs`, no code token), `0dd178ee` (`crates/doom-game/build.rs`: two more kept tests and five more replacements), `e594f76a` (the lock-step test compares the levels field by field; the seed writer fails on a refused tic), the two fuzz targets and the documents. **Run on them:** `cargo fmt --all -- --check`, Clippy over the workspace and all targets with warnings denied, `wire33_session --ignored` in release (10 passed), `wire33_shadow_session --ignored` (2 passed), doom-sim `wire33_tests` (5 passed), `cargo test -p doom-play` (194 passed), warnings-denied rustdoc (exit 0 at `d8791dde`) and `tools/check_docs.py`. **Not run on them:** the debug workspace test suite and Rust 1.85.0, locally, because the Windows drive was under its 20 GB floor; CI runs both on GitHub.
- **Local-only tests of `wire33_session`:** the two play checks, the scripted recorder and the seed writer pass in CI without doing anything (section 4); CI's comparisons in that target are the other six.
- **The `DSIM` 49 reader** is not run over wire 32's 53 items (the generated wire 32 harness leaves out its reader test). It reads the 262 genuine-encoded captures, every capture of the two shadow items, `dsim49_is_dsim48_but_for_the_three_values_on_every_capture`, the lock-step states and the refusal tests; it is the `DSIM` 48 reader with the shadow flag chosen by version.
- **Whole captures:** the genuine digests leave out `map.*` and the events other than sounds (the existing design). A `DSIM` 49 capture is compared in full with a `DSIM` 48 one only in that three-value test, the 72 shadow-item states and the M7a level states of the lock-step test.
- **The `DSIM` 49 golden** is wire 32's independent encoder with three constants changed: independent of Rust, not a second independent encoder.
- **The M7a harness's self-test** `the_masked_digest_comparison_can_fail` is left out of the generated copy; that the copy can fail is shown by its planted-fault test.
- The owner's two audio underruns were not part of this work ([the note's AA6](../E2M4_REFUSAL_INVESTIGATION.md#81-the-owners-rulings-2026-12-18)).
- AB1 to AB15 were ruled by the owner on 2026-12-18 ([§10.5](../E2M4_REFUSAL_INVESTIGATION.md#105-the-owners-rulings-on-wire-33-2026-12-18); AB13 and AB14 changed by him). AB16 (how the build scripts are kept out of a plain build) and AB17 (eight kept tests, not the six of AB12 as ruled) await him.
