# M7a session evidence record (Episode 2 as one session)

**Pinned to tag `wires-1-33` (line added 2026-12-19).** This record was made under one or more of the policies 23 to 32, which the [fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile) removes from master. It describes the tree at that tag, and its commands run in a checkout of the tag.

Observed results of the session pull request of M7a (pull request 5), written 2026-12-17 (America/Los_Angeles) on branch `feat/m7a-session` and its working
branch `wip/m7a-session`, [draft PR #104](https://github.com/Copgunn/mutara/pull/104). What it supports and refuses is in
[COMPATIBILITY](../COMPATIBILITY.md#the-episode-2-session-m7a), the formats in [STATE_FORMAT](../STATE_FORMAT.md#session-formats-of-the-episode-session-dses-5-ddsp-6),
the commands in [TESTING](../TESTING.md#the-episode-2-session-against-the-genuine-engine), the C facts, rulings and the choices Z1 to Z23 in the
[M7a note](../M7A_REFERENCE_INVESTIGATION.md#session-pull-request-choices-taken-without-a-ruling-z1-onward) and the quirk rows in the [register](../QUIRKS.md). Exact review
commits and CI belong to GitHub. Only counts, pass/fail facts and digest prefixes appear here; nothing from the commercial IWAD. Every genuine item is synthetic (our own
maps and art, generated at check time and pinned by digest), except the real-map runs of section 5, which are played from local IWAD copies and keep counts only.

**Status of this record (2026-12-18, America/Los_Angeles): the synthetic evidence, the real-map matrix, the fuzz and mutation figures, the five independent reads and the CI run of head `03826525` are recorded; the owner's hand test of the Windows build (2026-12-18) and the replay of his three recordings against the genuine engine, every stream equal, are in [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18).** No pass is
stated that the log does not record. **Everything labelled Rust-only is Rust-only:** no genuine engine ran it. **The owner signed choices Z1 to Z23 and Y1 to Y37 as written on 2026-12-18 (03:31 America/Los_Angeles; Y22 and Y26 he took on 2026-12-16);
D50 stays open and unsigned.**

**Tic convention (as in [WIRE32](WIRE32.md)).** A session tic is the 0-based index of a `G_Ticker`; capture j is the state after j session tics; a later level's capture 0
is inside its load tic.

## 1. What was built

| Part | What | Where |
| --- | --- | --- |
| The session | a session configuration for Episode 2 on wire 32's levels (`DSIM` 48): `E2M<n>` maps, `wminfo.epsd`, `pars[2]`, the chain with the E2M5 secret exit to E2M9 and its return to E2M6 (Q-g_game-1039), `DSES` 5 | `crates/doom-game/src/session/` |
| The intermission | the nine `ANIM_LEVEL` entries with their saved counters and the held entry 7 (Q-wi_stuff-568), Episode 2's map, node table and the MONDO hack, `DDSP` 6 | `doom-game/src/session/intermission.rs`, `doom-render/src/wi_stuff.rs` |
| The sky | registered `SKY2`, retail the Episode 1 sky with `SKY3` looked up at every load (Q-g_game-458) | `doom-render/src/r_data.rs` |
| The finale | `E2TEXT` (466 characters, checked against d_englsh.h:377-395), `SFLR6_1`, `VICTORY2` in both modes; the stage-1 threshold 1,648 | `doom-render/src/f_finale.rs`, `doom-game/src/session/finale.rs` |
| The music names | `D_E2M<n>`, `D_INTER`, `D_VICTOR` as data (no playback); no new `DSND` version (Z4) | `crates/doom-sound/src/music.rs` |
| The demo | a version 110 reader and writer with the episode byte and `G_InitNew`'s header clamps; the recorder's `E2M<map>-skill<n>-<mode>-<stamp>.lmp` | `crates/doom-sim/src/demo.rs`, `doom-game/src/session/demo.rs`, `doom-game/src/app/` |
| doom-play | `--episode 2`, `--map E2M<N>`, the launch line (the sky and switches retail shows), typed refusals for episodes 3 and 4, above the mode's count, a disagreeing or repeated flag | `crates/doom-play/src/episode.rs`, `main.rs` |
| Carried from wire 32 | doom-game tests that run the shipped lines `floating.rs:94` and `skull.rs:241`; [WIRE32](WIRE32.md) 9.2's group counts; `tools/ci/mutants_selftest.sh` | `crates/doom-game/tests/m7a_session_shipped_lines.rs`, `tools/ci/` |

Wires 1 to 32 and their formats and readers are untouched; the new behaviour is beside the old (Z3). The only edits to existing code that are not additions are listed in
the log of step 8 (`original_pause()` now asks `config.pauses()`, `load_session_with`'s body moved to `with_data`, the end-screen and finale-summary text takes the episode
with identical text for Episode 1, the leftover-name condition gained a recogniser, the `--map` parser went through `split_map`); no existing test was edited and no golden changed.

## 2. The genuine side

`tools/reference/m7a_session_wad.py` generates the inputs (pinned in `tests/reference/m7a_session_inputs.txt`) and `tools/reference/m7a_session_goldens.py` runs the
genuine engine over them and writes `tests/reference/m7a_session.txt` and `tests/reference/m7a_session/` (session, sound, E2, frame, pause and `DSIM` 48 rows).

- **16 items**: the seven Episode 2 items of wire 32 (E2START, E2STARTR, SWBLUE, SWBLUER, CHAIN2, SECRET2, BOSSE2M8, which reproduce their `e2_genuine.txt` rows and places), and CHAIN2S and CHAIN2R (the chain into a room open to the sky), BOSSE8R (E2M8 in retail),
  PAUSE2, CLAMPM0, CLAMPM10, CLAMPE0, REBORN2 and FINALE2.
- **Three builds each** (strict, overflow and address); the address builds ran with `detect_leaks=0`: **leak detection is disabled, which is not LeakSanitizer coverage.**
- **Rows:** 29 variant (`V`) rows, 13 rendered runs at screen size 10 (12 `sb10.frames` files: BOSSE8R's frames equal BOSSE2M8's and are stored once) plus CHAIN2S at size 11, and four self-tests; the tool's `--check --selftest` ran with exit 0 at the final code
  (16 items, 29 `V`, 4 `S`).
- **What the items show** (from the goldens): registered `SKY2` and retail `SKY1` at every Episode 2 load (E rows); `D_E2M<n>` at each load, `D_INTER` at the intermission and
  `D_VICTOR` at the finale (MU rows); E2M8's exit goes to the finale with no intermission (`ga_completed` at tic 132, the finale at 133); stage 1 of the finale from session tic 1,781 to the end
  at 1,979; E2M9 returns to E2M6; PAUSE2: the pause byte is also a fire press in the intermission (Q-wi_stuff-1480) and the load clears `paused` (Q-g_game-494); CLAMPM0 plays E2M1 and CLAMPM10 plays E2M9;
  CLAMPE0 plays E1M1; a reborn after an intermission (REBORN2) and the finale after an intermission (FINALE2).
- **Variants** (planted in the C): animdraw, bossmap, e1text, e2flat, e2next, epclamp, mapclamp, mapclamp9, epsd, hack7, lnodes, mondo, music, pars, parsrow, pause_keep, plut, sky2, swmode,
  victory2, victoryr and victory8; each has a `V` row with the first place it differs.
- **Findings of the genuine run:** `G_DoCompleted` sets `ga_victory` twice for map 8 (g_game.c:1035-1038 and 1046-1052), so `victory8` changes both; the MONDO hack is observable only as a stop (without it
  `WI_loadData` dies looking up `WIA10800`); an unclamped header map byte 10 dies at `S_Start`'s `D_E3M1` lookup and episode byte 0 with "Bad music number -8".
- **Dropped with a reason:** SECRETWI (SECRET2 is already rendered), e2music (the same replacement as `music`), new Nightmare, `-fast` and `-respawn` items (wire 29's items cover them), and the Episode 2 mixer goldens (Z12).

## 3. The Rust session against the genuine engine (synthetic)

`crates/doom-game/tests/m7a_session.rs` compares, at every tic of every item, the session rows (G, C, F, I, J, L), the `DSIM` 48 captures, the frames (screen size 10; CHAIN2S also at 11), the sound rows
(with the `Z` totals), the E2 rows (written on a change only, as the genuine runner does) and, for PAUSE2, the pause stream. A finished run must have every genuine row.

Per item to its end, with the count of each stream equal to the golden's (tics / session rows / captures / frames / sound rows / E2 rows):

| Item | Tics | Session rows | Captures | Frames | Sound rows | E2 rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| E2START, E2STARTR (each) | 35 | 70 | 36 | 35 | 35 | 2 |
| SWBLUE | 63 | 126 | 64 | 63 | 189 | 2 |
| SWBLUER | 63 | 126 | 64 | 63 | 126 | 2 |
| CHAIN2, CHAIN2S, CHAIN2R (each; CHAIN2S also at size 11) | 154 | 422 | 98 | 154 | 185 | 6 |
| SECRET2 | 557 | 1,608 | 311 | 557 | 610 | 14 |
| PAUSE2 (also 29 paused frames and 5 music calls) | 169 | 438 | 120 | 169 | 175 | 6 |
| BOSSE2M8, BOSSE8R (each) | 1,980 | 5,807 | 134 | 1,980 | 2,201 | 4 |
| REBORN2 | 365 | 844 | 309 | 365 | 412 | 6 |
| FINALE2 | 419 | 1,109 | 206 | 419 | 460 | 8 |
| **Total of these 13 items** (CHAIN2S counted at both sizes: 14 runs) | **6,282** | **17,693** | **1,806** | **6,282** | **7,184** | **74** |

The three header-clamp items are compared separately: CLAMPM0 and CLAMPM10 equal every genuine stream (35 tics, 70 session rows, 36 captures, 35 sound rows each) and CLAMPE0's
clamped start (episode 1, map 1) equals the genuine level row and is then refused (section 4). The 13 items above sum to the totals; the three clamp items are not in them. The later gates at head `1eb230ed` re-ran the whole file (17 of 17 tests, release and debug); at `03826525` the file has 30 tests, 22 of them ignored, and CI's `--ignored` step runs those 22 (two are local-only play checks and one writes the fuzz seeds, and each returns at once without its variables).

- **Restore before every tic.** The session is saved as `DSES` 5 before every tic and melt step, and the session, its display (`DDSP` 6) and its sound (`DSND` 4) are rebuilt from those bytes; the level
  is a clone of the live simulation, accepted only when its canonical bytes are the embedded `DSIM` 48 capture (no simulation decoder exists, as in every earlier session restore test).
  Restores made: CHAIN2 274, SECRET2 843, PAUSE2 290, BOSSE2M8 2,093, BOSSE8R 2,093, REBORN2 528, FINALE2 582, each over its whole run, every stream equal after them. So "restore
  before every tic" covers the session, display and sound state, not the simulation's own decoding.
- **Planted faults, caught at the places the goldens give** (22 cases at the first run of the full file, `mondo` a typed refusal): `parsrow` I:72 (CHAIN2) and I:71 (SECRET2); `victory8` G:133;
  `epsd` G:72; `animdraw` G:72; `hack7` J:71; `lnodes` frames G:79; `e1text` and `e2flat` F:133; `victory2` and `victoryr` frames at 1,781; `sky2` and `plut` at E:0 with the variants' row digests;
  `music` at MU:-1 with the variants' row digests; `pause_keep` at `DSIM` 48 capture 1:1; `e2next` at `DSIM` 48 2:1 with the variant's digest, first row I:206; `mondo` refused at tic 72
  (`Display(Load(Resource(LumpNotFound("WIA10800"))))`); the old per-load E2 rule fails REBORN2 at its E2 row 325.
- **Typed refusals, Rust-only:** `SFLR6_1` missing refuses E2M8's finale at tic 133; `VICTORY2` missing refuses BOSSE8R at tic 1,781; retail without `SKY3` is refused when the data loads; `D_E2M1`
  missing is named at the load and at a restore; a 320-wide `WISPLAT` on SECRET2 is `SplatDoesNotFit` at its first "you are here" tic (no genuine item reaches it: the synthetic art fits everywhere);
  a planted sky makes the session unsaveable; `DSES` 5 refuses a level state with the tenth animation written and the leftovers of a finished intermission it cannot have (Z21), by 11 probes plus 4 more
  for `cnt_pause` and `snl_pointeron`.
- **Frames with undefined columns** are compared by the masked digest, as Episode 1's were (Z22): the genuine runner zeroes the columns of an undefined read and the port must flag the same columns;
  a frame the runner excludes whole is compared in every field but its digest. The HUD's `X` rows are not read, as in Episode 1. **Not compared:** the pixels of flagged columns (undefined in the original).
- **The synthetic test after `ddd4855b`:** the release `--ignored` form of the `m7a_session` test with generated inputs passed 22 of 22 at the tree of `befaaea0` (it includes the 4 ignored tests that need `M7A_SESSION_INPUTS` and the assertion that a synthetic item has no masked or undefined frame, `(0, 0)`). CI's Rust run 50213166924 on `03826525` has the same step, `cargo test -p doom-game --test m7a_session -- --ignored` with generated inputs, in its Stable jobs (release) and its Minimum Rust 1.85.0 job (debug), and its genuine session job runs `m7a_session_goldens.py --check --selftest`; the per-step results are on GitHub.
- **Gates observed at the code of the third read's fixes** (head `1eb230ed`, whose last commit changes documents only; exit 0 each): `cargo fmt` (and the fuzz workspace), `cargo clippy --workspace --all-targets -D warnings`, build, `cargo test --workspace` (2,533 passed, 0 failed, 84
  ignored), CI's stable step verbatim (17 of 17) and its 1.85.0 step verbatim (17 of 17), the 1.85.0 build, `rustdoc -D warnings`, `check_docs.py`, `m7a_session_wad.py --check`, `m7a_session_goldens.py --check
  --selftest`, `e2_goldens.py --check --selftest` (55 items), and, at the same head (gate log of 2026-12-17, 12:15 to 12:41), the synthetic play check in both modes (`pcreg`, `pcret`: 300 tics each, 10 paused frames each, equal, its two self-tests caught) and `episode_session_real.py`'s self-test (`esrself`: 5 of 5, 0 failures; that was before the sixth fault below). Not run at that head: the IR gate, mutation, fuzz.
- **The carried work:** ten of the eleven mutants of `floating.rs:94` and `skull.rs:241` fail the new doom-game tests by hand; `skull.rs:241:23`, `>` to `>=`, is equivalent (`momz` 0 gives 0 either way). CI's judging
  of them is not measured: the Mutants job judges the diff of this pull request, which does not touch `floating.rs` or `skull.rs`, so those eleven are not among its 511 mutants (section 8). `tools/ci/mutants_selftest.sh`: exit 0, 50 checks, 134 s measured, in CI's `bash -e` form.

## 4. The demo and doom-play

- The demo reader and writer (`parse_demo_episode`, `write_demo_episode`, `EpisodeDemo::parse`): the clamps equal the genuine engine's on CLAMPM0, CLAMPM10 and CLAMPE0; the raw bytes handed straight to the
  session are refused (map 0 and 10: `StartError::Domain`; episode 0: `DataError::Episode(0)`); CLAMPE0 is `EpisodeDemoError::Episode(1)` before tic 0.
- `tools/local/m7a_play_check.py` replays an Episode 2 recording through the genuine engine. Synthetic, registered and retail (PAUSE2's WADs, 300 tics, E2M1 to E2M2, two pause commands): 300 tics, 738 session rows, 232 captures,
  300 frames, 306 sound rows, 6 E2 rows, equal (observed again at head `1eb230ed`, with the pause stream compared: 10 paused frames in each mode); its self-tests (a changed command and an extra genuine `P_Random` draw) fail at the planted tic 20. On scratch copies of the retail and registered IWADs (observed on 2026-12-17 about 09:16, before the tool compared the pause stream, commit `7d96ae4e` being its first form; not re-run on the IWAD copies since), 300 tics of E2M1 recorded by the
  app: 600 session rows, 301 captures, 300 frames, 469 sound rows, 2 E2 rows, equal in both modes (counts only). After the third read the check also compares the pause stream, refuses a zero-tic recording and a work folder it did not mark.
- `doom-play`'s argument tests are `crates/doom-play/src/m7a_session_tests.rs` and the demo reader's are `crates/doom-sim/tests/m7a_session_demo.rs`; both run with `cargo test` (inside the 2,533 above).

## 5. The real maps (local only, counts only)

`tools/local/episode_session_real.py` plays the 27 generated recordings of wire 32 and the IWAD's `DEMO2` through the Rust session and the genuine engine in both modes, kinds `own`, `skill0`, `skill1`, `skill2`, `skill4`, `respawn`, `fast`,
`both` and `pause`: 488 runs in 18 batches. Its self-test (a changed command, sound row, frame at both sizes and an extra genuine `P_Random` draw each caught at tic 200) passed 5 of 5 on E2M1 at `1eb230ed`, before the sixth fault. Since `ddd4855b` it also changes the masked digest of the first masked frame at size 10 when the run has one; run once at `ddd4855b` (retail, kind `own`, E2M1_E21CHAOS) it caught 6 of 6, the masked-digest fault included.

- **Pilot, after the comparator fixes** (10 runs: E2M1's chaos and no-use recordings in `own` and `pause`, and `DEMO2` in `own`, in both modes, `--jobs 2`, wall 11 min 42 s including the builds and the self-test): every stream equal in all 10, 0 failures, 0 frames left uncompared by digest. Per mode, `own` (chaos, no-use and `DEMO2`): 6,547 tics, 13,094 session rows, 6,550 captures, 6,547
  frames at each screen size (10 masked at size 10, 11 at size 11), 7,913 sound rows registered and 7,910 retail, 6 E2 rows; `pause` (chaos and no-use): 4,834 tics, 9,668 session rows, 4,836 captures, 4,834 frames at each size, 634 paused frames, 5,443 sound rows, 4 E2 rows.
  The first pilot (14 runs) failed 4 runs and withheld the frames of 10: both were comparator faults (the Rust E2 projection wrote a row at a reborn reload where the genuine runner writes on change only; the frame reader refused the genuine undefined-read rows), fixed and re-run as above.
- **No run reached an exit.** Across the first pilot's 14 runs: 0 intermissions, 0 victories, 0 typed stops. **No real-map run of this record shows an intermission, the secret exit, E2M8's exit or the finale**; in the scripted runs those are covered only by the synthetic items of section 3. The owner's three hand-played recordings reach them on real maps ([§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).
- **Tier 2 (Z9).** One bounded search on E2M1, skill 0, retail: two jobs of 900 s, seeds 1 and 2, 311,262 and 308,800 explorations (18,506,192 and 18,371,130 simulated tics), 378 and 425 cells; one of the map's keys picked up in both, 0 deaths, **no exit**. Seed 2 met one Rust refusal, `MapScale(Intercepts)`, at tic 573 of a 574-command recording; the genuine engine, given the same recording, crashes in `PIT_AddThingIntercepts` in the tic the Rust session refuses (its session rows end at tic 572; the replay exits -11), which is Q-p_maputl-544a witnessed in the genuine engine on a real map. No Tier 2 route is committed;
  the exits are left to the owner's hand-played recordings (decision Z9), replayed in [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18).
- **The matrix: 488 runs, 0 typed stops, 0 failures, frames not compared by digest 0 in 0 runs.** The 488 runs are 244 in each of the two modes: the 27 generated recordings in each of nine kinds, plus `DEMO2`. **How it was run, plainly: it was not a single `--no-cache` pass.**
  1. *First runs, 2026-12-17, each with a fresh genuine side* (the genuine engine run for that recording, kept afterwards), in five invocations: `own` and `pause`, 110 runs, 7,059.7 s at 2 jobs; `skill4` and `both`, 108 runs, 5,767.3 s at 2 jobs; `skill0`, 54 runs, 4,860.4 s at 1 job; `skill1` and `skill2`, 108 runs, 5,109.4 s at 2 jobs; `respawn` and `fast`, 108 runs, 5,748.1 s at 2 jobs. Every run was equal. Production code did not change from `1eb230ed` through those runs: `git diff --numstat 1eb230ed 03826525 -- 'crates/*/src'` shows one line group, `crates/doom-game/src/app/finale_melt.rs`, 3 added lines and none removed (a `#[cfg(test)] mod` declaration); the other changes in that range are tests, the example, fuzz targets, tools, pictures and documents.
  2. *Replay at head `03826525`:* all 488 runs again against the kept genuine outputs, 8,805.7 s at 2 jobs, ending 2026-12-18 00:42 PST. All 488 equal; this is the table below. Not repeated: the genuine side (it is the first runs' output).
  Every stream is compared: session rows, `DSIM` 48 captures, frames at screen sizes 10 and 11, sound rows, E2 rows and, for `pause`, the paused frames and music calls. Per mode the totals are **519,253 tics** (1,038,506 over both modes). **No run reached an intermission or a victory** (0 and 0 in every row): the chain, the secret exit, E2M8's exit and the finale on a real map come from the owner's hand-played recordings (Z9, [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)), which are not among these 488 runs. The times are wall times with other jobs running on the machine; the machine was not idle-measured, so they are not speed figures.
  The tables are the tool's own summary, counts only; "Masked frames" are frames whose undefined columns are compared by the masked digest (Z22), none were left uncompared. The skill column is the recording's header skill: skill 3 holds the `own`, `pause`, `both`, `respawn` and `fast` kinds, which differ in their parameters, not in the skill.

**By kind** (each row is the sum of its runs; every run equal)

| Kind, mode | Runs | Tics | Session rows | Captures | Frames, each size | Masked frames, sizes 10 and 11 | Paused frames | Sound rows | E2 rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| both registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 21 and 24 | 0 | 67,106 | 54 |
| both retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 21 and 24 | 0 | 67,106 | 54 |
| fast registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 21 and 24 | 0 | 67,090 | 54 |
| fast retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 21 and 24 | 0 | 67,090 | 54 |
| own registered | 28 | 59,047 | 118,094 | 59,075 | 59,047 | 40 and 48 | 0 | 68,703 | 56 |
| own retail | 28 | 59,047 | 118,094 | 59,075 | 59,047 | 40 and 48 | 0 | 68,700 | 56 |
| pause registered | 27 | 63,306 | 126,612 | 63,333 | 63,306 | 33 and 40 | 6,606 | 72,205 | 54 |
| pause retail | 27 | 63,306 | 126,612 | 63,333 | 63,306 | 33 and 40 | 6,606 | 72,205 | 54 |
| respawn registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 33 and 40 | 0 | 65,599 | 54 |
| respawn retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 33 and 40 | 0 | 65,599 | 54 |
| skill0 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 51 and 55 | 0 | 63,892 | 54 |
| skill0 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 51 and 55 | 0 | 63,892 | 54 |
| skill1 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 12 and 17 | 0 | 63,086 | 54 |
| skill1 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 12 and 17 | 0 | 63,086 | 54 |
| skill2 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 16 and 26 | 0 | 63,323 | 54 |
| skill2 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 16 and 26 | 0 | 63,320 | 54 |
| skill4 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 28 and 40 | 0 | 67,590 | 54 |
| skill4 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 28 and 40 | 0 | 67,590 | 54 |

**By map** (each row is the sum of its runs; every run equal)

| Map, mode | Runs | Tics | Session rows | Captures | Frames, each size | Masked frames, sizes 10 and 11 | Paused frames | Sound rows | E2 rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| E2M1 registered | 27 | 57,536 | 115,072 | 57,563 | 57,536 | 22 and 24 | 836 | 62,769 | 54 |
| E2M1 retail | 27 | 57,536 | 115,072 | 57,563 | 57,536 | 22 and 24 | 836 | 62,769 | 54 |
| E2M2 registered | 28 | 59,564 | 119,128 | 59,592 | 59,564 | 12 and 20 | 517 | 68,020 | 56 |
| E2M2 retail | 28 | 59,564 | 119,128 | 59,592 | 59,564 | 12 and 20 | 517 | 68,017 | 56 |
| E2M3 registered | 27 | 57,323 | 114,646 | 57,350 | 57,323 | 85 and 95 | 623 | 74,050 | 54 |
| E2M3 retail | 27 | 57,323 | 114,646 | 57,350 | 57,323 | 85 and 95 | 623 | 74,050 | 54 |
| E2M4 registered | 27 | 57,631 | 115,262 | 57,658 | 57,631 | 6 and 6 | 931 | 60,403 | 54 |
| E2M4 retail | 27 | 57,631 | 115,262 | 57,658 | 57,631 | 6 and 6 | 931 | 60,403 | 54 |
| E2M5 registered | 27 | 57,438 | 114,876 | 57,465 | 57,438 | 18 and 19 | 738 | 63,789 | 54 |
| E2M5 retail | 27 | 57,438 | 114,876 | 57,465 | 57,438 | 18 and 19 | 738 | 63,789 | 54 |
| E2M6 registered | 27 | 57,288 | 114,576 | 57,315 | 57,288 | 17 and 19 | 588 | 66,181 | 54 |
| E2M6 retail | 27 | 57,288 | 114,576 | 57,315 | 57,288 | 17 and 19 | 588 | 66,178 | 54 |
| E2M7 registered | 27 | 57,666 | 115,332 | 57,693 | 57,666 | 38 and 42 | 966 | 69,562 | 54 |
| E2M7 retail | 27 | 57,666 | 115,332 | 57,693 | 57,666 | 38 and 42 | 966 | 69,562 | 54 |
| E2M8 registered | 27 | 57,634 | 115,268 | 57,661 | 57,634 | 27 and 36 | 934 | 61,243 | 54 |
| E2M8 retail | 27 | 57,634 | 115,268 | 57,661 | 57,634 | 27 and 36 | 934 | 61,243 | 54 |
| E2M9 registered | 27 | 57,173 | 114,346 | 57,200 | 57,173 | 30 and 53 | 473 | 72,577 | 54 |
| E2M9 retail | 27 | 57,173 | 114,346 | 57,200 | 57,173 | 30 and 53 | 473 | 72,577 | 54 |

**By skill** (each row is the sum of its runs; every run equal)

| Skill, mode | Runs | Tics | Session rows | Captures | Frames, each size | Masked frames, sizes 10 and 11 | Paused frames | Sound rows | E2 rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 51 and 55 | 0 | 63,892 | 54 |
| 0 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 51 and 55 | 0 | 63,892 | 54 |
| 1 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 12 and 17 | 0 | 63,086 | 54 |
| 1 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 12 and 17 | 0 | 63,086 | 54 |
| 2 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 16 and 26 | 0 | 63,323 | 54 |
| 2 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 16 and 26 | 0 | 63,320 | 54 |
| 3 registered | 136 | 292,453 | 584,906 | 292,589 | 292,453 | 148 and 176 | 6,606 | 340,703 | 272 |
| 3 retail | 136 | 292,453 | 584,906 | 292,589 | 292,453 | 148 and 176 | 6,606 | 340,700 | 272 |
| 4 registered | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 28 and 40 | 0 | 67,590 | 54 |
| 4 retail | 27 | 56,700 | 113,400 | 56,727 | 56,700 | 28 and 40 | 0 | 67,590 | 54 |

- **`DEMO2`** (the IWAD's second demo, started on its own map as a session of kind `own`): equal in both modes, 2,347 tics in each, 4,694 session rows, 2,348 captures, frames at both screen sizes (2,347 each), no frame left uncompared by digest, no intermission or victory (counts included in the tables above).

## 6. The independent reads

Five fresh reviewers that wrote none of the code read the production diff and its fixes against the C (the fourth and fifth also read the documents).

| Read | At | Must-fix | Findings | What was done |
| --- | --- | ---: | ---: | --- |
| 1 (step 3) | `d95478b1` | 0 | 11 | the tenth animation slot required fresh in every `DSES` 5 state and the exact animation rule (Z5, Z18, Z19: no Episode 1 fallback, typed refusals for other episodes); a missing-music test and a music unit test (hand mutation `2 => Level(map)` caught); `snl_pointeron`, the `L` rows and the `Z` totals compared; the planted frame kind; wrong C citations and stale comments corrected; TESTING stale text fixed; the registered `SKY1` over-refusal listed in COMPATIBILITY |
| 2 (steps 4 to 8) | `2887c2b1` | 0 | 11 | the planted sky made unsaveable and unrestorable; the E2 stream compared to the longer side; refusal values pinned by tests; `DSES` 5 checks the leftovers of a finished intermission (Z21); the `e2next` digest asserted; the stale quirk rows (updated in the register); the restore's coverage documented; the evidence-only hooks documented |
| 3 (step 8 and the fixes) | `1107d0f9` | 0 | 15 | `cnt_pause` 1 to 35 and `snl_pointeron` bounds in `DSES` 5; the demo header's C lines; production comments no longer cite rulings; a repeated `--map` or `--episode` refused (Z23); the play check compares the pause stream, requires a marked work folder, raises explicitly, reports zero tics; the help text's refusals; an explicit art match; the unused `mode_of_episode_session_name` removed; REBORN2 and FINALE2 added to close "no item reaches the finale or a reborn after an intermission"; Z20's Episode 1 leftover left as the owner's call |
| 4 (the fixes of read 3, and the diff to `7cf25c13`) | `7cf25c13` | 1 | 18 (1 must, 8 should, 9 notes) | all fixed, the documents at `c61119cc` and the tests and tools at `ddd4855b`: the must-fix was a status the register gave without a ruling behind it (Q-d_main-998 back to "not yet ported", with the register's totals); a wrong citation; Y22 and Y26 no longer written as unsigned; wire 32 shown as merged and the index entry for this record; the `-episode` and `-warp` rows of the roadmap; one status per quirk row (Q-p_switch-224a and 224b); the synthetic items asserting no masked or undefined frame; a unit test showing the masked-digest comparison fails; IWAD-derived geometry removed from this record; the real-map tool's self-test planting a masked-digest fault and rejecting a refusal as "caught", its FAIL lines naming the stream and tic only, and the not-by-digest frame count given per batch and in its summary (above); the reborn level-start check in the goldens tool |
| 5 (`7cf25c13..03826525`, 11 commits) | `03826525` | 0 | 16 (0 must, 6 should, 10 notes) | all answered in the commits after `146f209a`: a test comment no longer credits the port's episode refusals to the C, and two C citations corrected; the record's claim of no dead code reworded (the finale line's arms for episodes 3 and 4 are unreachable through the app), the fuzz sentence split between the state targets and the demo target, the play check's self-tests named correctly, the older self-test figure marked as earlier than the sixth fault and the changed self-test and the `--ignored` form of the session test recorded with their sources, argument 008's parameter-byte condition and the test file's count at its head stated; TESTING lists the masked-digest fault and the animations have their own heading, and the stale "draft" statements of wires 30, 31 and 32 corrected; the pictures tool builds every animation before writing any, reads the twin's golden from `rows_as` and requires an empty or marked `--work` outside the repository and `/mnt`; the real-map tool's self-test skips a frame excluded whole; the roadmap's `-warp` row names the session; the optional note on fuzz properties that restate the readers' rules is written into section 8 |

Reads 4 and 5 ran no builds and no tools (read 5 ran only a count probe and a GIF probe). **Read 5 covered everything up to `03826525`. The final documents pass `146f209a` and the fixes to read 5 have had no independent read.**

## 7. Decisions

Z1 to Z23 are written in the [note](../M7A_REFERENCE_INVESTIGATION.md#session-pull-request-choices-taken-without-a-ruling-z1-onward), each with its C citation and a recommendation; **the owner signed all 23 as written on 2026-12-18 (03:31 America/Los_Angeles)**. No choice changed a frozen format, wire or ruling.
The ones that change what a user sees: Z6 and Z23 (`--map` names its episode; a disagreeing or repeated flag is refused), Z8 (an episode above the mode's count is refused, not clamped), Z7 (the demo header is clamped as `G_InitNew` clamps it, then an episode other than 2 is refused),
Z9 (the Tier 2 walks are left to the owner's recordings; his three recordings of 2026-12-18 now give the exits of E2M1, E2M5 (secret), E2M9 and E2M8, and the other five maps' exits still have no real-map run, [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)), Z15 (retail without `SKY3` refused at data load) and Z20 (Episode 1's stale temporary files are not removed).

## 8. Fuzzing, mutation, CI, the pictures and the hand test

- **Fuzz** (run 2026-12-17, 16:37 to 17:43 America/Los_Angeles, at commit `683b0fba`, `cargo-fuzz 0.13.2`, rustc `1.101.0-nightly` (`1c3a65069`, 2026-11-02), corpora,
  artifacts and logs outside the repository; commands in [TESTING](../TESTING.md#the-episode-2-session-against-the-genuine-engine)). Three new targets, as no earlier one
  reaches these readers (the `DSES` 2 to 4 and `DDSP` 4 and 5 targets call their own versions' readers, which refuse versions 5 and 6): `m7a_session_demo`
  (`parse_demo_episode`, `DemoHeaderEpisode::start` against a transcription of g_game.c:1379-1412 in all five game modes, the writer's round trip, the Episode 1
  reader's agreement and `EpisodeDemo::parse` in both modes), `m7a_session_dses5` (the `DSES` 5 reader with the v5 rules of `state_v2.rs`, its embedded `DSIM` 48 and
  `DDSP` 6) and `m7a_session_ddsp6` (the `DDSP` 6 reader and `check`). The two state targets assert no panic, an accepted input re-encoded decodes equal and encodes to itself, and the
  older readers refuse it. The demo target asserts no panic, the transcription of g_game.c:1379-1412, that the Episode 1 reader agrees on an episode byte of 1 (an older reader does not refuse it), and the writer's round trip when `write_demo_episode` accepts the header and commands (it equals the input only when both parameter bytes are 0 or 1). Some assertions restate rules the readers already enforce (the layout checks, `episode == 2`, the older readers' refusal by version); they are regression guards, not independent checks. Restore is not driven (it needs the level's simulation, and no simulation decoder exists); the restore-and-save byte identity is the
  `round_trip` assertion of `a_session_restored_before_every_tic_follows_the_genuine_session`. Seeds, written by the ignored test `write_fuzz_seeds` from the generated
  synthetic inputs: 16 demos, and 90 `DSES` 5 states (levels, intermissions, melts, pauses and the finale of CHAIN2, CHAIN2R, SECRET2, PAUSE2, BOSSE2M8 and REBORN2)
  with their 90 `DDSP` 6 states (largest 205,913 and 192,667 bytes). `-max_len` 4096, 300000 and 200000.
  - **Target compiled.** `cargo +nightly fuzz build --sanitizer address`: all 82 targets, exit 0; the three with `--sanitizer none`, exit 0.
  - **Seed replay** (`-runs=0`, address sanitizer, leak detection on): exit 0 each; "Done 17 runs", "Done 91 runs", "Done 91 runs" (demo, `DSES` 5, `DDSP` 6).
  - **Sanitizer campaign** (address sanitizer, `ASAN_OPTIONS` and `LSAN_OPTIONS` unset, so **leak detection on**; `-max_total_time=601 -seed=1 -timeout=20
    -rss_limit_mb=2048`, a fresh copy of the seeds): exit 0 each, no crash, leak, timeout or out-of-memory, no artifact. Demo: 14,833,747 runs in 602 s, coverage 233
    to 346, features 369 to 839, corpus 10 to 92. `DSES` 5: 698,591 runs in 602 s, coverage 4894 to 6076, features 5866 to 12181, corpus 32 to 787. `DDSP` 6:
    507,208 runs in 602 s, coverage 994 to 1373, features 1064 to 2020, corpus 11 to 180.
  - **Coverage-guided campaign** (`--sanitizer none`, the same options, a fresh copy of the seeds; no leak detection in this build): exit 0 each, no crash, timeout or
    out-of-memory, no artifact. Demo: 56,208,452 runs in 602 s, coverage 90 to 151, features 128 to 288, corpus 9 to 72. `DSES` 5: 2,546,904 runs in 602 s,
    coverage 2137 to 3029, features 2696 to 6168, corpus 32 to 899. `DDSP` 6: 1,273,996 runs in 602 s, coverage 366 to 577, features 401 to 803,
    corpus 10 to 177.
  - **The planted leak.** A temporary line in each target, after its assertions (`std::mem::forget` of the re-decoded state, or of the demo), never committed, built
    with the address sanitizer: the seed replay with leak detection on fails for all three, LeakSanitizer reporting "detected memory leaks" (329,280 bytes in 7
    allocations, 320,000 bytes in 2 and 384 bytes in 1), libFuzzer exit status 77, `cargo fuzz` exit 1, one `leak-` artifact each. The same replays with
    `ASAN_OPTIONS=detect_leaks=0` pass (exit 0): **disabled leak detection is not LeakSanitizer coverage**. The lines were reverted (`git diff` of the targets empty), the
    targets rebuilt and the replays passed again (exit 0).
  - **Limits.** The campaigns ran beside a mutation pass on the same machine, so run counts are not speed figures. Not run: fuzzing on Windows or macOS, campaigns
    longer than ten minutes, a measure of how many mutated inputs the readers accept.
- **Mutants** (2026-12-17). GitHub's Mutants run 50175585239 at `1eb230ed` judged this pull request's diff: 511 mutants, 261 caught, 164 missed, 86 unviable, 0 timeouts. A local pass of the 164 with the genuine comparisons CI's mutants job does not run (the ignored `m7a_session` tests with the generated inputs, the ignored `wire31_frames` tests for the renderer, and doom-play's tests) caught 138; 26 were still missed. For those 26: 24 are caught by 10 new tests (11 mutants by tests that need no generated inputs, so CI's mutants job can catch them; 13 by 4 ignored tests that need `M7A_SESSION_INPUTS`), each seen failing with the mutant's diff applied and passing without it; 2 are argued equivalent. Not run again here: CI's own Mutants run on the new head. No production fault was found. The finale line's arms for episodes 3 and 4 (`App::finale_summary`) cannot be reached through the app (no session data holds those episodes); they are kept to follow f_finale.c:712-733 and are tested directly.
  - Argued, both in `crates/doom-game/src/app/mod.rs`:
    - `App::claim` (line 1330, guard `episode != 1` to `true`): for episode 1, `episode_session_name` returns `session_mode_name`'s string (`demo.rs:223-224` keeps `E1` and the rest), so both arms name the file alike.
    - `GameData::recorder` (line 616, `&&` to `||`): the two forms differ only for session data in an earlier configuration, which would get `Recorder::new_episode(1, ...)`; its bytes equal `write_demo_episode1_v4`'s (`doom-sim/src/demo.rs:508-509, 522-523`), which equal the v2 and v3 writers' for the skills those configurations admit and with both parameter bytes 0 (those configurations take `GameParameters::default()`), and the one wider admission (the pause command) is built only when `original_pause()` (`mod.rs:1501, 1626`).
- **CI** (Rust workflow, all jobs success: Detect changes; Stable on ubuntu-latest, windows-latest and macos-latest; Minimum Rust 1.85.0; Simulation instruction counts; M5a genuine renderer; M5b genuine status bar, HUD and input; M5c genuine sound; M6a genuine session). Head `03826525`: run 50213166924. Earlier heads: 50073796739 (`7400006d`), 50105859416 (`2887c2b1`), 50125128793 (`1107d0f9`), 50153396737 (`1eb230ed`). Mutants run 50175585239 (`1eb230ed`). Heads after `03826525` are documents only, and the pull request's checks page is the authority for the final head and for the post-merge run.
- **The pictures** (synthetic items, registered on the left and retail on the right; `python3 tools/media/m7a_session_visual.py --work DIR`, [command](../TESTING.md#the-episode-2-session-against-the-genuine-engine)). The Rust session's frames: each tic frame shown equals the genuine engine's digest in `tests/reference/m7a_session/` (the script stops otherwise); the melt steps are in no golden and are not compared.

  | Picture | Caption | Size, frames, length |
  | --- | --- | --- |
  | ![start](../media/m7a-session-start.gif) `docs/media/m7a-session-start.gif` | The first level of an Episode 2 session (E2START and E2STARTR): the level-start melt, then E2M1 tic by tic. The modes differ in the sky strip of the far wall. | 164,105 bytes, 56 frames, 5.91 s |
  | ![intermission](../media/m7a-session-intermission.gif) `docs/media/m7a-session-intermission.gif` | E2M1's exit and the intermission (CHAIN2, CHAIN2R): the melt, "finished" with its counters, "entering" with its animation squares, the melt, E2M2. The intermission screens are identical in the two modes. | 693,303 bytes, 113 frames, 10.28 s |
  | ![E2M8 exit](../media/m7a-session-e2m8-exit.gif) `docs/media/m7a-session-e2m8-exit.gif` | E2M8's exit into the finale (BOSSE2M8, BOSSE8R): the melt, the text screen sampled every 30th tic, the melt to the `VICTORY2` picture. All 113 shown pictures are equal in the two modes. The text shows only its first two lines: the synthetic font's wide glyphs end the line at the screen edge. | 671,869 bytes, 113 frames, 12.48 s |
  | ![sky](../media/m7a-session-sky.gif) `docs/media/m7a-session-sky.gif` | The sky by mode (CHAIN2S, CHAIN2R): E2M2 after the load, the far wall zoomed 4x; registered draws `SKY2` (green) and retail `SKY1` (blue). | 32,668 bytes, 24 frames, 2.94 s |

  The example `crates/doom-game/examples/m7a_session_frames.rs` plays each demo through `Session::new_episode`; every picture was looked at (frames extracted and viewed) and shows what its caption says. `--check` regenerates the four files under `--work` and compares.
- **Size:** 8,135 added lines at head `03826525`, counted as N11 counts (`git diff --numstat ae3175be...HEAD` without `tests/reference` and `Cargo.lock`); the ceiling is 11,400. The final documents pass adds 93 more lines (8,228 counted the same way, all in `docs` and the README), and the fixes to read 5 another 78 (8,306 counted the same way, working tree at the commit of this record), and the record of the hand test and its replay 29 more (8,335), far below it.
- **The hand test (K10): done by the owner on 2026-12-18; his observations and the replay of his recordings are in [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18).** What follows is the instruction text as it was written before the test. Artifact: the `Windows artifact` workflow (`.github/workflows/windows-artifact.yml`) builds `doom-play.exe` from the pull request's head when the label `windows-artifact` is put on the pull request; the artifact is named `doom-play-windows-x86_64` (it holds `doom-play.exe`, `LICENSE.TXT` and a generated `README.txt`, no game data; kept 30 days). To build a newer head, remove and add the label again. Only the text that workflow writes into `README.txt` was changed in this pull request, so that it also covers Episode 2 (`--episode`, `--map E2M<N>`, both game modes, where the recordings go); its steps, triggers and job names are as before. The assembling script was run locally to check that it writes the file; the workflow ran on head `46754e21` afterwards (artifact run 50275412032, the build the owner played). The flags below are the ones `doom-play.exe --help` prints.
  - *Episode 2 on each mode* (from a command prompt; `DOOM.WAD` is your IWAD; the mode is retail when the IWAD has a fourth episode and registered otherwise, and the launch line says which; `--game-mode` forces it):

    ```
    doom-play.exe --iwad C:\path\to\DOOM.WAD --episode 2 --game-mode retail
    doom-play.exe --iwad C:\path\to\DOOM.WAD --episode 2 --game-mode registered
    ```
  - *The secret-exit route* (E2M5's secret exit leads to E2M9, which returns to E2M6) starts on E2M5, and *E2M8* (its exit is the Cyberdemon's death, then the finale text and the `VICTORY2` picture) starts on E2M8. `--map E2M<N>` names its episode, so `--episode` is not needed; if both are given they must agree (a disagreeing or repeated flag is refused):

    ```
    doom-play.exe --iwad C:\path\to\DOOM.WAD --map E2M5 --game-mode registered
    doom-play.exe --iwad C:\path\to\DOOM.WAD --map E2M8 --game-mode retail
    ```

    Add `--skill N` (0 to 4; default 2), `--respawn` or `--fast` as wanted. Episodes 3 and 4, and an episode above the mode's count (registered has 3), are refused with a message.
  - *Recordings:* every session is written as a version-110 demo into the folder `doom-sessions` in the directory the command was run from (`--sessions DIR` changes it), named `E2M<map>-skill<n>-<retail|registered>-<yyyymmdd-hhmmss>.lmp` (the start map, the skill, the game mode and the time in UTC; a suffix `-2`, `-3` ... is added rather than replace a file). The file is complete after a normal quit; a session cut off keeps every tic but those still waiting to be written.
  - *Replay against the genuine engine* (local only; give the tool a scratch copy of the IWAD doom-play was given, with any extra WADs, and a `--work` folder outside the repository and `/mnt`; the file name gives the game mode):

    ```
    python3 tools/local/m7a_play_check.py --wad ~/scratch/IWAD_COPY.wad --recording FILE.lmp --work ~/scratch/play_check_work
    python3 tools/local/m7a_play_check.py --wad ~/scratch/IWAD_COPY.wad --recording FILE.lmp --work ~/scratch/play_check_work --selftest
    ```

    It prints the counts and the first difference by tic, or `PASS`; the second form also proves the check can fail ([TESTING](../TESTING.md#checking-an-episode-2-recording-against-the-genuine-engine-local-only)).

### 8.1 The hand test and the replay of its recordings (2026-12-18)

**The hand test** (the owner, 2026-12-18, about 02:27 to 02:46 America/Los_Angeles; `doom-play-windows-x86_64` from artifact run 50275412032, built from head `46754e21`; his retail `DOOM.WAD`; skill 2; `--bindings modern`). His observations, not tests: every point of the instructions above worked. Retail, picked from the IWAD's fourth episode, windowed: E2M1 through its exit, the intermission, into E2M2. Registered forced with `--game-mode` on the retail IWAD, fullscreen: it started with no refusal; E2M5 through the secret exit to E2M9, then E2M9's exit to E2M6; he saw Episode 2's own sky, and the skull switches changed picture and clicked. Retail, fullscreen: on E2M8 the Cyberdemon killed, the melt, the finale text, the `VICTORY2` picture, quit and saved. `doom-play` reported 0 audio underruns, 0 overruns and 0 failed session writes on all three sessions.

**His three recordings against the genuine engine** (local only, 2026-12-18; `tools/local/m7a_play_check.py` at head `46754e21`, each recording in the mode its file name carries, on a scratch copy of the IWAD that is byte for byte the one he played). The recordings were copied from his sessions folder to scratch (the copies' SHA-256 digests equal the originals'), only read, and **are not committed**, as with every earlier hand test ([M6A §9](M6A.md#9-the-owners-hand-test-of-9e3734ae-and-his-five-sessions-against-the-genuine-engine-2026-11-24)); only the counts below are kept. The self-test was run first, on the E2M1 recording: one command changed at tic 20 and one extra genuine `P_Random` draw before tic 20 each gave a first difference at tic 20, and the recording itself was equal. Then all three in one run: **`PASS`, no difference and no refusal on any tic.** Session tics are 0-based.

| Recording (UTC stamp) | Mode | Tics | Session rows | Captures | Frames (masked) | Sound rows | E2 rows | Result |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| E2M1 `102753` | retail | 5,923 | 12,638 | 5,528 | 5,923 (13) | 7,838 | 6 | equal |
| E2M5 `103212` | registered | 19,517 | 39,884 | 19,093 | 19,517 (35) | 24,736 | 10 | equal |
| E2M8 `104408` | retail | 4,961 | 11,945 | 2,939 | 4,961 (1) | 6,141 | 4 | equal |
| Sum | | 30,401 | 64,467 | 27,560 | 30,401 (49) | 38,715 | 20 | |

Every stream the tool compares was compared on every tic: the session rows, the `DSIM` 48 level captures (the independent encoder), the sound rows, the E2 rows (the sky and the music names) and the frames at screen size 10; no frame was left uncompared by digest, and the masked ones are compared by the masked digest (Z22). No recording holds a pause command, so the pause stream has 0 paused frames. The genuine side wrote 5,529, 19,095 and 2,939 captures; a later level's first capture shares its load tic and is counted once on the Rust side, which is the difference of one per later level.

What each recording reaches, read from the genuine engine's rows:

- **E2M1 (retail): the first real-map evidence of a normal exit and an intermission.** E2M1 is played for 5,431 tics; the intermission runs from tic 5431 to 5826 (396 tics, `D_INTER`); E2M2 is loaded at tic 5827 with the carried player and played for 96 tics to the recording's end. Sky: the Episode 1 sky, as retail shows it (Q-g_game-458).
- **E2M5 (registered): the secret exit and the return from E2M9.** E2M5 is played for 11,290 tics and left by its secret exit; the intermission (tics 11290 to 11486, 197 tics) names E2M9 next; E2M9 is loaded at tic 11487 and played for 7,638 tics to its exit; the second intermission (tics 19125 to 19352, 228 tics, the secret level marked done) names E2M6 next; E2M6 is loaded at tic 19353 and played for 164 tics to the recording's end. Sky: `SKY2` on all three maps.
- **E2M8 (retail): the victory and the finale.** E2M8 is played for 2,938 tics; the Cyberdemon's death ends the level with no intermission; the finale text runs from tic 2938 to 4585 (1,648 tics, `D_VICTOR`), and the `VICTORY2` picture stage from tic 4586 to the recording's end at tic 4960 (375 tics). The run has three melts.

**What the real maps now show, and what they do not.** Reached on a real map and equal to the genuine engine: E2M1's exit, E2M5's secret exit, E2M9's exit, E2M8's victory, three intermissions and the finale's two stages; E2M2, E2M9 and E2M6 entered with a carried player. **Still with no real-map run that reaches it:** the exits of E2M2, E2M3, E2M4, E2M6 and E2M7, and E2M5's normal exit; so E2M3, E2M4, E2M5, E2M7 and E2M8 have never been entered with a carried player on a real map (they are played only as a session's first map), and the secret exit was played in registered mode only. Those stay on the synthetic items of section 3. (Addendum of 2026-12-18: the owner's fourth recording reaches the normal exits of E2M2 and E2M3, [§9.1](#91-addendum-the-owners-fourth-recording-2026-12-18).)

**Limits of this replay.** Frames at screen size 11 were not compared (the play check renders size 10; the size 11 comparison belongs to the matrix tool). The recordings are skill 2 without `-fast` or `-respawn`. The two runs took 3 min 50 s (the self-test run) and 13 min 9 s (the three recordings) of wall time; these are not speed figures.

**The README's hand-played sessions:** 86 + 3 = 89 sessions and 293,471 + 30,401 = 323,872 session tics (the 86 and the 293,471 are [WIRE29 §8](WIRE29.md#8-real-maps-and-the-session)'s). The README says "89 hand-played sessions" and "over 320,000 tics". Its other tic figures are not re-summed here and stay as they were. (They were summed again later the same day, in [§8.2](#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18).)

### 8.2 The README's tic figures, summed again with Episode 2 (2026-12-18)

An index written on 2026-12-18, after the session pull request merged. It holds no new observation: every figure is from the section linked, and nothing was run again for it.
The counting rule is the one of [M6A §14.2](M6A.md#142-the-readmes-evidence-figures-summed-from-the-records) and [WIRE29 §8](WIRE29.md#8-real-maps-and-the-session), extended to
Episode 2 with one change, made by the owner's ruling of 2026-12-18: figure 1 counts distinct recordings, each tic once; figure 2 counts the same recordings replayed on another skill,
with the fast or respawn setting or both, or, on Episode 2 only, in the other game mode; the unchanged control replays of Episode 1 and the pause replays count in neither. Four points
decide how Episode 2 enters it. The section was first written with one mode counted and was revised later the same day for that ruling (point 2, and the wording and sums that follow from it).

1. **Each recording is counted once per kind and game mode, by its widest comparison.** The session matrix of [§5](#5-the-real-maps-local-only-counts-only) replays the same 27 generated recordings and `DEMO2`
   that wire 32 ran at the simulation level ([WIRE32 §6](WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings)). The session compares more (session rows, captures, sound and
   frames at two screen sizes), so its runs are the ones counted, and wire 32's runs of the same recording, kind and mode add nothing. On Episode 2 the one thing wire 32 ran that the session
   matrix did not is `DEMO2` in the seven changed kinds (the matrix plays `DEMO2` as `own` only); those are counted from wire 32, in figure 2.
2. **On Episode 2 a recording's second game mode counts as a replay, in figure 2 (the owner's ruling of 2026-12-18).** Every matrix run of §5 and every Episode 2 run of WIRE32 §6 was made in both
   modes, registered and retail, and each was compared with the genuine engine separately. M6A §14.2 counts one mode for Episode 1, "because it is the same demo and the same game in the
   other mode", and that stays as it is for Episode 1: along Episode 1 the modes differed in one finale picture ([the note's K4](../M7A_REFERENCE_INVESTIGATION.md#9-decisions-for-the-owner)).
   On Episode 2 the owner's ruling is that the second mode's runs are counted because each was compared with the genuine engine separately, tic for tic. They are not claimed to be
   different games. What can differ between the modes on Episode 2: the sky differs (Q-g_game-458), and in the original an Episode 2 switch texture's picture, sound and button differ and under a
   floor 30 the mode changes the floor's destination ([WIRE30 §6](WIRE30.md#6-the-game-mode-registered-and-retail); the port refuses the registered side of that last case). The same
   commands can then give different states, sound and frames, and K4 records that the modes change `DEMO2`'s state dumps.
   How far the runs counted here differ is small by §5's counts: the two modes' rows differ only in the sound rows of `own` (68,703 and 68,700) and `skill2` (63,323 and 63,320), so many
   second-mode runs differ from the first in the sky and the `game_mode` field alone ([WIRE31 §5](WIRE31.md#5-registered-and-retail)). One mode is counted as before, and the other mode's runs, its `own`
   runs included, go to figure 2 as replays. Every row of §5's tables has the same tic count in the two modes, so it does not matter which mode is taken first; registered is. The three hand
   recordings were each played in one mode and add nothing here.
3. **In the first mode `own` goes to figure 1 and the seven changed kinds to figure 2; `pause` goes to neither.** The changed kinds are `skill0`, `skill1`, `skill2`, `skill4`, `respawn`, `fast` and `both`.
   The pause replays stay out by the owner's ruling of 2026-11-28 (WIRE29 §8).
4. **The three hand recordings count as their 30,401 session tics.** M6A §14.2 counts a session's intermission and finale tics, which are compared by rows, frames and sound; these
   recordings hold no pause command, so every one of their session tics was compared ([§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)). WIRE29 §8 took the smaller
   figure for its six hand recordings, captures and not session tics; there the difference was paused tics, which these recordings do not have, so M6A's rule is the one that applies.
   Counted as their 27,560 level captures instead, the totals below would be 641,550 and 2,734,277; the README's rounded figures are the same either way for these three recordings (but see §8.3 for the fourth).

**Figure 1: distinct recordings.**

| Addend | From | Recordings | Tics |
| --- | --- | ---: | ---: |
| Figure 1 as it stood (Episode 1) | [WIRE29 §8](WIRE29.md#8-real-maps-and-the-session), "Distinct recordings (figure 1)" | 161 | 554,943 |
| The 27 generated Episode 2 recordings and `DEMO2`, kind `own`, through the session, first mode (registered) | [§5](#5-the-real-maps-local-only-counts-only), the by-kind table, row "own registered" | 28 | 59,047 |
| The owner's three hand recordings of 2026-12-18 | [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18), the table's sum | 3 | 30,401 |
| **Figure 1** | | **192** | **644,391** |

554,943 + 59,047 + 30,401 = 644,391; 161 + 28 + 3 = 192.

**Figure 2: the same recordings replayed another way.**

| Addend | From | Runs | Tics |
| --- | --- | ---: | ---: |
| Figure 2 as it stood (Episode 1) | [WIRE29 §8](WIRE29.md#8-real-maps-and-the-session), "Figure 2" | | 1,207,022 |
| The 27 generated recordings in the seven changed kinds, through the session, first mode (registered) | [§5](#5-the-real-maps-local-only-counts-only), the by-kind table: seven registered rows of 27 runs and 56,700 tics | 189 | 396,900 |
| `DEMO2` in the seven changed kinds, at the simulation level, first mode (registered) | [WIRE32 §6](WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings), the registered column: each kind is 28 runs and 59,047 captures, of which the 27 generated recordings of 2,100 tics are 56,700, leaving 2,347 for `DEMO2`, a figure worked out here and not printed in that record (it is `DEMO2`'s length in [§5](#5-the-real-maps-local-only-counts-only)) | 7 | 16,429 |
| The second mode, kind `own`: the same 27 recordings and `DEMO2`, through the session | [§5](#5-the-real-maps-local-only-counts-only), the by-kind table, row "own retail" | 28 | 59,047 |
| The second mode, the 27 generated recordings in the seven changed kinds, through the session | [§5](#5-the-real-maps-local-only-counts-only), the by-kind table: seven retail rows of 27 runs and 56,700 tics | 189 | 396,900 |
| The second mode, `DEMO2` in the seven changed kinds, at the simulation level | [WIRE32 §6](WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings), the retail column: the same working, 59,047 - 56,700 = 2,347 a kind | 7 | 16,429 |
| **Figure 2** | | | **2,092,727** |

7 x 56,700 = 396,900; 59,047 - 27 x 2,100 = 2,347 and 7 x 2,347 = 16,429; the first mode adds 396,900 + 16,429 = 413,329 and the second 59,047 + 396,900 + 16,429 = 472,376; 1,207,022 + 413,329 + 472,376 = 2,092,727.

**In all:** 644,391 + 2,092,727 = **2,737,118** tics, every one equal. The same sum from the other side: 1,761,965 (WIRE29 §8) + 30,401 + 2 x (59,047 + 396,900 + 16,429) = 1,761,965 + 30,401 + 944,752 = 2,737,118.
Two checks: one mode of §5's matrix is 519,253 tics, and 519,253 - 63,306 (`pause`) = 455,947 = 59,047 + 396,900; and the 944,752 is the whole of WIRE32 §6's comparison (448 runs, 944,752 captures), since each of its 448 runs (8 kinds x 28 recordings x 2 modes) is now counted once: through the session's run of the same recording, kind and mode, or directly for `DEMO2` in the seven changed kinds.

- **The README's figures:** "more than 640,000" real-map tics from distinct recordings is figure 1's 644,391, and "more than 2,700,000" tics in all is the 2,737,118. Its
  "89 hand-played sessions" and "over 320,000 tics" are §8.1's and do not change.
- **How thin figure 1 is.** It clears 640,000 by 4,391 tics (by 1,550 with the hand recordings counted as captures). Episode 2 adds 89,448 tics to it. The total clears 2,700,000 by 37,118 (by 34,277 with captures), and only with the second mode's 472,376.
- **Left out as a repeat:** wire 32's simulation-level runs of the recordings and kinds the session also played (point 1); wire 32's
  Episode 1 control (61 runs, 196,833 captures: the 61 recordings of figure 1 again, under policy 32); the pilot's 10 runs of §5, earlier runs of recordings and kinds that are among the 488; and the first runs of the matrix
  on 2026-12-17, which are the same 488 runs as the replay the tables report.
- **Not counted at all:** the `pause` kind (27 runs and 63,306 tics in each mode); the Tier 2 search of §5, which is not a comparison with the genuine engine; and every tic on a synthetic map,
  as in M6A §14.2.
- **What one game mode alone gives.** Without the second mode's 472,376 tics, figure 2 is 1,620,351 and the total 2,264,742, the figures of this section as first written.

### 8.3 The README's tic figures, with the owner's fourth recording (2026-12-18)

An index written on 2026-12-18 (checked with `date`, America/Los_Angeles), after §8.2 and with no new observation: the counting rule is §8.2's, and the figures added are the fourth recording's, from
[the E2M4 investigation's §2 and §7](../E2M4_REFUSAL_INVESTIGATION.md#7-what-the-recording-adds-on-real-maps) (38,224 session tics, every stream equal, played by hand) and restated in
[the wire 33 record](WIRE33.md). **Only the owner's 38,224 hand-played tics count.** The two scratch copies of the recording with 70 commands appended (38,294 tics each, the stand-ins of [the wire 33 record's §5](WIRE33.md#5-the-owners-recording-replayed-through-the-new-session))
are not counted: the 70 appended commands were not played by a person, and the two copies are the same recording.
The recording adds no addend to figure 2 (it was not replayed on another skill, setting or mode).

| Figure | As it stood (§8.1, §8.2) | Added | Now |
| --- | ---: | ---: | ---: |
| Hand-played sessions | 89 | 1 | 90 |
| Hand-played session tics | 323,872 | 38,224 | 362,096 |
| Figure 1, distinct recordings | 192 recordings, 644,391 tics | 1 recording, 38,224 tics | 193 recordings, 682,615 tics |
| Tics in all (figures 1 and 2) | 2,737,118 | 38,224 | 2,775,342 |

323,872 + 38,224 = 362,096; 644,391 + 38,224 = 682,615; 2,737,118 + 38,224 = 2,775,342; 89 + 1 = 90. Figure 2, 2,092,727, is unchanged (682,615 + 2,092,727 = 2,775,342).
**The README's figures:** "90 hand-played sessions (over 360,000 tics)", "more than 680,000" real-map tics from distinct recordings, and "more than 2,700,000" in all (unchanged). The total clears 2,700,000 by 75,342. **Figure 1 clears 680,000 by only 2,615 session tics.** Counted as level captures it would be 641,550 + 37,971 = 679,521, below 680,000, so §8.2's "the same either way" does not hold from here on: the README's figure rests on the session-tic rule of §8.2 point 4.

### 8.4 The README's tic figures, with the wire 33 hand test (2026-12-18)

An index written on 2026-12-18 (checked with `date`, America/Los_Angeles), after §8.3 and with no new observation: the counting rule is §8.2's, and the figures added are those of the owner's three hand-test recordings of wire 33, from
[the wire 33 record §12.1](WIRE33.md#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18) (E2M4 in registered mode; 1,657, 10,732 and 6,531 session tics; every stream equal).
**All three count as hand-played sessions**, the two early attempts included: each was played by hand and replayed equal on every tic, and the earlier records count every such recording whatever its length or how it ended
([M6A §14.2](M6A.md#142-the-readmes-evidence-figures-summed-from-the-records) counts sessions of 173, 623 and 767 tics). They count as their session tics by §8.2's point 4: none holds a pause command, so every session tic was compared.
They add no addend to figure 2 (none was replayed on another skill, setting or mode; the third is a different recording at skill 0, not a replay of the others).

| Figure | As it stood (§8.3) | Added | Now |
| --- | ---: | ---: | ---: |
| Hand-played sessions | 90 | 3 | 93 |
| Hand-played session tics | 362,096 | 18,920 | 381,016 |
| Figure 1, distinct recordings | 193 recordings, 682,615 tics | 3 recordings, 18,920 tics | 196 recordings, 701,535 tics |
| Tics in all (figures 1 and 2) | 2,775,342 | 18,920 | 2,794,262 |

1,657 + 10,732 + 6,531 = 18,920; 362,096 + 18,920 = 381,016; 682,615 + 18,920 = 701,535; 2,775,342 + 18,920 = 2,794,262; 90 + 3 = 93. Figure 2, 2,092,727, is unchanged (701,535 + 2,092,727 = 2,794,262).
**The README's figures:** "93 hand-played sessions (over 380,000 tics)", "more than 700,000" real-map tics from distinct recordings, and "more than 2,700,000" in all (unchanged; the total is 5,738 short of 2,800,000).
**Figure 1 clears 700,000 by only 1,535 session tics.** Counted as level captures (§8.3's 679,521 + 18,923) it would be 698,444, below 700,000: the README's figure rests on the session-tic rule of §8.2 point 4, as in §8.3.
The hand-played figure clears 380,000 by 1,016. With the third recording alone (the one that shows the bite) the figures would be 91 sessions, 368,627 hand-played tics and 689,146 for figure 1, and the README would keep "more than 680,000".

*Added 2026-12-29:* the README's figures have changed since this section. The three lost M5d demos (7,584 tics) left the hand-played line on 2026-12-23 (90 sessions, "over 370,000") and figure 1 on 2026-12-29 by the owner's ruling (693,951 tics, "more than 690,000"), and "tics in all" gained fold step 2's second proof of Episode 1 ("more than 4,500,000"): [the step 2 record §9](FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold). Nothing above is changed. *Added later on 2026-12-29:* by the owner's ruling on AD23 the two recordings of fold step 2's hand test are counted by this section's rule: 92 sessions, "over 380,000", and figure 1 is "more than 700,000" again (707,914), in the same §9.

## 9. Not run, and limits

**Not run (as of this writing):** a single cold `--no-cache` pass of the whole real-map matrix (section 5 says how it was run instead), a scripted real-map run that reaches an exit (the owner's three recordings do, [§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)), a real-map run through the exit of E2M2, E2M3, E2M4, E2M6 or E2M7 or E2M5's normal exit, the size 11 frames of the hand-played recordings, the instruction-count gate by hand (CI's job ran it at the exact heads), a LeakSanitizer run of the genuine engine (its address runs use `detect_leaks=0`; the fuzz campaigns of section 8 are the only LeakSanitizer coverage, of the Rust readers), the Mutants job on the heads after `1eb230ed` (the local pass of section 8 stands in for it), a retail synthetic play check at the final head (both modes ran at `1eb230ed`, and the IWAD copies earlier, section 4), a run on a shareware IWAD (there is no shareware mode), the music (nothing is played), the Episode 2 mixer (Z12), and an **independent read of the commits after read 5's scope** (the final documents pass `146f209a` and the fixes to read 5). The performance of the matrix was not measured: its times are wall times beside other jobs.

**Limits, plainly.**

- **No scripted real-map run reached an exit** (0 intermissions and 0 victories in the 488 runs), and the Tier 2 search found no route (Z9). On real maps the exits rest on the owner's three hand-played recordings alone ([§8.1](#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)): E2M1's exit, E2M5's secret exit, E2M9's exit and E2M8's victory with the finale, each once, at skill 2. The exits of E2M2, E2M3, E2M4, E2M6 and E2M7 and E2M5's normal exit are shown only by synthetic items.
- **The address builds ran with leak detection off** (`detect_leaks=0`); that is not LeakSanitizer coverage.
- **Frames with undefined columns** are compared by the masked digest, not pixel for pixel (Z22).
- **"Restore before every tic"** rebuilds the session, display and sound from `DSES` 5, `DDSP` 6 and `DSND` 4 bytes; the level is the live simulation, checked against the `DSIM` 48 capture.
- The finale's text frames equal the genuine ones with the synthetic M5b font only; whether every line of `E2TEXT` fits the real IWAD's font was not examined (Q-f_finale-321a). The real IWAD's `WISPLAT` at node 8 was not examined (Q-wi_stuff-469).
- **Rust-only:** the typed refusals of section 3, the `DSES` 5 leftover rules (Z21), and the planted-sky refusal.
- The synthetic totals include no mixer output (Z12) and no music playback.

### 9.1 Addendum: the owner's fourth recording (2026-12-18)

Added 2026-12-18 (America/Los_Angeles); the text above is unchanged. A fourth hand-played recording, the owner's, of E2M2 in registered mode at skill 2 (38,224 session tics),
was replayed against the genuine engine with every stream equal ([the E2M4 investigation §2](../E2M4_REFUSAL_INVESTIGATION.md#2-the-replay); counts only, as the recording is not committed).
It reaches the **normal exits of E2M2 and E2M3** and their intermissions (107 and 147 tics), and enters E2M3 and E2M4 with a carried player ([§7 of the note](../E2M4_REFUSAL_INVESTIGATION.md#7-what-the-recording-adds-on-real-maps)).
It also holds a death and a reborn start on E2M2. **Still with no real-map run that reaches it:** the exits of E2M4, E2M6 and E2M7 and E2M5's normal exit. The recording ends one tic before a refused tic (a Spectre's bite on a player with partial invisibility), which wire 33 plays ([the wire 33 record](WIRE33.md)).
So of the "Not run" list above, the real-map run through the exits of E2M2 and E2M3 now exists, as a hand-played recording and not a scripted run.
