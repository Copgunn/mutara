# Fold step 2 evidence record (Episode 1 on the episode session)

Observed results of step 2 of [the fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile), recorded from 2026-12-22 and
2026-12-23 (America/Los_Angeles) on branch `feat/fold-step2`, draft [PR #111](https://github.com/Copgunn/mutara/pull/111). Every real-map run of §2 to §4 was
made at head `f086ddac`, on scratch copies of the IWAD. The owner's hand test and the replay of its recordings ([§10](#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29))
were added on 2026-12-29, at head `3d9341f5`, with his rulings of that day; [§11](#11-the-slow-ci-run-the-time-limits-and-the-pin-that-was-not-made-2026-12-29) and the closing of AD23 later that day. Only counts, pass/fail facts, digests and map names from the commercial IWAD appear
here; the owner's recordings are his and are not committed.

*Added 2026-12-30:* step 2 was merged on 2026-12-29 (pull request #111). [§12](#12-the-review-follow-up-2026-12-29-and-2026-12-30) is a review follow-up made after the merge, with the owner's
rulings of 2026-12-29 in [FOLD_INVESTIGATION §14.11](../FOLD_INVESTIGATION.md#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29).

## 1. What step 2 is

Episode 1 moves onto the existing episode session and wire 33's rules. There is **no new wire, configuration or `DSES` version**. The plan is
[FOLD_INVESTIGATION §14](../FOLD_INVESTIGATION.md#14-the-plan-for-step-2); the owner's rulings are in
[§14.5](../FOLD_INVESTIGATION.md#145-the-owners-rulings-on-step-1s-four-questions-2026-12-19),
[§14.6](../FOLD_INVESTIGATION.md#146-the-owners-rulings-on-step-2s-decisions-ad1-to-ad14-2026-12-20),
[§14.7](../FOLD_INVESTIGATION.md#147-the-owners-rulings-on-ad15-and-ad16-2026-12-22),
[§14.8](../FOLD_INVESTIGATION.md#148-the-owners-rulings-on-ad17-ad18-and-ad20-2026-12-22),
[§14.9](../FOLD_INVESTIGATION.md#149-the-owners-rulings-on-ad21-and-ad22-and-on-the-distinct-recording-figure-2026-12-29) and
[§14.10](../FOLD_INVESTIGATION.md#1410-the-owners-rulings-on-ad23-and-ad24-2026-12-29). What is admitted is in
[COMPATIBILITY](../COMPATIBILITY.md#wire-33-a-bite-on-a-shadowed-player), the commands in
[TESTING](../TESTING.md#episode-1-on-the-episode-session-fold-step-2). The synthetic items and their planted faults are CI evidence and are described there.

## 2. The real-map matrix

`tools/local/episode_session_real.py --episode 1` plays 61 recordings through the session, in nine kinds and both game modes, against the genuine engine.

| Unit | Kind | Mode | Jobs | Measured time (driver, s) | Lowest available memory (MB) | Recordings | Tics compared | End rows | Typed stops | Paused frames | Kept genuine output read |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `own` | retail | 2 | 6,825 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 2 | `own` | registered | 2 | 7,417 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 3 | `skill4` | retail | 2 | 6,844 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 4 | `skill4` | registered | 2 | 5,847 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 5 | `both` | retail | 2 | 5,285 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 6 | `both` | registered | 2 | 5,265 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 7 | `respawn` | retail | 2 | 5,129 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 8 | `respawn` | registered | 2 | 5,277 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 9 | `fast` | retail | 2 | 5,317 | not sampled | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 10 | `fast` | registered | 5 | 3,194 | 10,555 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 11 | `pause` | retail | 5 | 3,400 | 10,535 | 61 of 61 | 209,900 of 209,900 | 61 | 0 | 13,067 | 0 |
| 12 | `pause` | registered | 5 | 3,647 | 10,539 | 61 of 61 | 209,900 of 209,900 | 61 | 0 | 13,067 | 0 |
| 13 | `skill2` | retail | 5 | 3,794 | 10,522 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 14 | `skill2` | registered | 5 | 3,693 | 10,507 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 15 | `skill1` | retail | 5 | 2,742 | 10,540 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 16 | `skill1` | registered | 5 | 3,031 | 10,520 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 17 | `skill0` | retail | 5 | 2,589 | 10,517 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |
| 18 | `skill0` | registered | 5 | 2,627 | 10,546 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 0 | 0 |

Totals: 18 units, 1,098 runs, 3,569,128 tics, 1,098 end rows, 0 typed stops; summed measured time 81,923 s.

- **Scripts.** Units 1 to 9 ran the matrix script at 2 jobs (2026-12-22 18:31 to 2026-12-23 09:18); it did not sample memory. Units 10 to 18 ran from a scratch copy
  of the matrix script that changes only the job count (to 5, passed to the tool as `--jobs`; the committed cap in `tools/local/episode_real.py` was not edited),
  and that also samples available memory every 30 s (2026-12-23 09:23 to 17:22). The owner allowed 5 jobs on 2026-12-23.
- **Measured time** is the script's wall clock for the unit. It includes building the test binary and, on unit 1, the self-test. It is not a performance measurement.
- **Every unit** held 61 of 61 recordings, equal tics, 61 end rows, no typed stop and no compared run that read kept genuine output (the work folder was empty at
  the start of unit 1). Each `pause` unit is 209,900 tics with 13,067 paused frames compared. Only the pause placement read kept `own` output, in 122 runs
  (decision AD10, counted apart).
- **Unit 1's self-test:** 8 `selftest pass` lines: the count checks, and a changed command, sound row, frame at size 10, frame at size 11, extra `P_Random` draw at
  tic 200, changed end row at tic 882 and changed masked digest at tic 227, each found as the first difference at its tic.
- **The held-merge check of decision AD15 compared nothing.** For the `skill2` units (13 and 14) the kept genuine output was set aside first, so both ran fresh
  (`stored`, 0 kept reads). The merge afterwards found no held file with a fresh twin: "0 identical to the fresh run, 0 differ" (2,199 and 2,382 files put
  back). What stands is that the units ran fresh. As a separate cross-check from the logs, the 45 skill 2 recordings have equal counts (tics, session rows,
  captures, frames at both sizes, masked frames, sound rows, E2 rows, maps, levels) in the `own` and `skill2` kinds, 45 of 45 in each mode.
- **After the hard restarts** ([§7](#7-the-freezes-of-2026-12-23)) the matrix was verified again from its logs twice on 2026-12-23: the tool's `--summary` on a
  copy of the logs (exit 0; 1,098 runs, 0 typed stops, 0 failures), and a count of the 18 logs and unit outputs made apart from the tool (18 units, 1,098 runs,
  3,569,128 tics, 1,098 end rows, one header per log, every record at head `f086ddac`). **No matrix unit was run again because of a freeze.**

## 3. The nine chains

The nine chains of [M6A](M6A.md#52-chain-ch2-rebuilt), spliced in each game mode, 97,718 tics in each: 18 runs, **2 jobs**. The 154 runs of this section and the
next are one plan, run by a scratch driver (not committed): one tool invocation per run with `--jobs 1`, two at a time, each in an empty work folder, so its
genuine side is run fresh. After a run its output and record log are flushed to disk, then one result line with their SHA-256 digests is appended and flushed.
After a restart a run is kept only if that line is complete and passes and both files match their digests; anything else is run again. Available memory is sampled
every 30 s; the driver stops below 3 GB, below 20 GB free on `C:`, on a changed tree or head and at the first failed run. The first chain run and the first
hand-recording run carry `--selftest`.

*Added 2026-12-30 (the owner's ruling):* the 2-job rule for the chains and hand recordings was made for the old laptop's freezes and does not bind the new laptop. The runs still to do that day went 12 at once there, with available memory watched (`free`'s "available", not "used"): under 2 GB the pass was to stop, drop to 6 jobs and say so ([§12.5](#125-the-gates-and-the-proof-runs-2026-12-30)).

| Mode | Chains | Tics compared | End rows | Typed stops | Summed run time (s) | Lowest available memory (MB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| registered | 9 of 9 | 97,718 of 97,718 | 9 | 0 | 6,681 | 10,707 |
| retail | 9 of 9 | 97,718 of 97,718 | 9 | 0 | 6,119 | 10,683 |

Every one equal at both screen sizes, with no kept genuine output read. The self-test on the first run printed 8 `selftest pass` lines. "Summed run time" adds
each run's own measured time (build of the genuine side included); with two running at once it is about twice the wall clock, and it is not a performance
measurement. The driver ran from 19:03:06 to 22:13:44 and from 22:14:47 to 23:24:30 on 2026-12-23 (15,621 s for all 154 runs); the stop between is in
[§4](#4-the-hand-recordings). Across the whole run the lowest sample of available memory inside WSL was 10,683 MB and of free memory on the Windows host 5,332 MB.
**The laptop did not freeze during it**, so nothing was resumed after a restart.

## 4. The hand recordings

The records name 86 Episode 1 hand-played sessions ([M5c](M5C.md#hand-played-checks) 12, [M5d](M5D.md#hand-played-checks) 44, [M6a](M6A.md) 16,
[wire 28](WIRE28.md) 8, [wire 29](WIRE29.md) 6). **83 files were found, 285,888 tics.** The three not found are the sound-run demos of M5d's A9 retest (2,843,
2,362 and 2,379 tics). By the owner's [ruling 2 of 2026-12-19](../FOLD_INVESTIGATION.md#145-the-owners-rulings-on-step-1s-four-questions-2026-12-19) they are
lost: they matched the original when they were made, under their wire, are cited at tag `wires-1-33`, and could not be replayed under the vanilla profile.

Each recording is replayed in the mode its name carries (27 retail, 3 registered). The 53 whose names carry no mode (134,961 tics) are replayed in both
registered and retail (decision AD11). That is 83 runs and 53 more; with the 18 chain runs, 154. Before the run the staged copies were checked against their
recorded digests: 136 of 136 run inputs equal their recorded SHA-256 and tic count. Jobs and resumption are as in [§3](#3-the-nine-chains), **2 jobs**.
*Added 2026-12-30:* the 2-job rule no longer binds on the new laptop, by the owner's ruling of that day ([§3](#3-the-nine-chains), [§12.5](#125-the-gates-and-the-proof-runs-2026-12-30)).

| Group | Mode | Recordings | Tics compared | End rows | Typed stops | Summed run time (s) | Lowest available memory (MB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Mode in the name | retail | 27 of 27 | 142,741 of 142,741 | 27 | 0 | 5,971 | 10,718 |
| Mode in the name | registered | 3 of 3 | 8,185 of 8,185 | 3 | 0 | 192 | 10,975 |
| No mode in the name | registered | 53 of 53 | 134,961 of 134,961 | 53 | 0 | 6,163 | 10,843 |
| No mode in the name | retail | 53 of 53 | 134,961 of 134,961 | 53 | 0 | 5,950 | 10,808 |

In all 136 of 136 runs equal, 420,848 tics, 136 end rows, no typed stop; the self-test on the first run printed 8 `selftest pass` lines. With the chains: 154 of
154 runs, 616,284 tics, 154 end rows.

**One recording was replayed one command short (decision AD22, accepted by the owner on 2026-12-29).** `E1M8-skill2-registered-20261125-050239` (4,843 commands) is the registered
finale recording of [M6A](M6A.md): on its last command the genuine engine itself stops with `W_GetNumForName: HELP2 not found!` (f_finale.c:714-720; the owner's
registered IWAD has no `HELP2`). The tool needs the genuine side to reach the demo's end, so the full file failed on the genuine side at 22:12:39 (0 of 1
recordings, nothing compared with Rust) and the driver stopped, 86 runs done. It was resumed with those 86 kept and this recording as a scratch copy holding its
first 4,842 commands: 4,842 of 4,842 tics equal, 1 end row. That is why the 83 files' 285,888 tics show as 285,887 here. The stop on the last command is not
shown again by this run; it is M6A's observation at the tag, and the synthetic `HELP2` item in CI. No other run was run twice.
**The ruling:** the recording is compared on its first 4,842 commands, because the genuine engine itself stops on the last one. Teaching the tool a declared
genuine stop, so that the whole file can be given to it, is a later pull request ([roadmap](../ROADMAP.md#the-fold-into-one-vanilla-profile)).

## 5. The end of a demo

The first try of matrix unit 1 (2026-12-22, before the fix) ran 61 runs, 59 equal, 2 failed at the demo's end on E1M8 (`E1M8_M8WALK` at tic 5,813 and
`E1M8_M8WALK3` at 5,505): the genuine stream had one more music row, `D_VICTOR`, at the last tic. In the `G_Ticker` call that reads the end marker the original
first runs the pending game action (g_game.c:617-641, 666-667, 1493-1496). The session now does the same (decision AD16; support in
[COMPATIBILITY](../COMPATIBILITY.md#the-end-of-a-demo)).

- **Every harness at tag `wires-1-33` had the same gap:** the replays and every harness before this one stop at the end of the commands, and the tag's tree does
  too. `doom-play` is not affected: it plays no demos and nothing it ships ends one.
- **22 genuine demo-end items** ([TESTING](../TESTING.md#the-end-of-a-session-demo-fold-step-2)), each equal to the Rust session on every stream. 20 have something
  pending, and the planted fault (the pending action skipped) is caught at each end; the other two (nothing pending) have no fault variant.
- The state after the end (`paused`, the music pause, `didsecret`, `secretexit`) is compared with the genuine engine on 21 of the 22 items, on the 9 Episode 1
  session items and on every Episode 1 recording. The genuine address builds ran with leak detection **disabled**.
- **A typed limit (decision AD17):** at a demo's end, a level load that would start a sound (a carried chainsaw's `sfx_sawup`) is refused, not followed. The one
  item that is not compared on state, `ENDSAW1`, shows the original starting the sound and the session refusing with nothing changed. A recording that ended that
  way would be counted as a typed stop.
- **A limit of the data:** no item leaves `paused` and the music pause different, so the comparisons alone could not catch the two being swapped. The self-test
  flips each of them separately.

## 6. Mutation testing

**CI's mutants run cannot see the demo-end tests** (they are ignored without generated inputs), so its misses were judged locally, each applied alone with the
genuine comparisons on.

| CI run | Head | Planned | Unviable | Tested | Caught | Missed | Timeouts | Local judgement of the misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 51011844311 | `49245876` | 71 | 18 | 53 | 42 | 11 | 0 | 8 caught by existing tests, 2 killed by new tests, 1 argued equivalent |
| 51160646749 | `ded7a612` | 122 | 37 | 85 | 53 | 32 | 0 | 27 caught by existing tests, 5 killed by the new tests of `82bd5231` |
| 51217957377 | `f086ddac` | 122 | 37 | 85 | 57 | 28 | 0 | 28 of 28 caught by existing tests, 0 equivalent, 0 new tests |
| 51555964877 | `3d9341f5` | 122 | 37 | 85 | 57 | 28 | 0 | Not judged again: the same 28 misses as run 51217957377, each judged caught locally on `f086ddac` with the genuine comparisons on |

One mutant of run 51217957377 (`finale_melt.rs:275`, a deleted match arm) also hangs one test; it fails 16 others. CI on `f086ddac` is run 51204639522, green, ten jobs.
Run 51555964877 (2026-12-24) is on the four documentation commits after `f086ddac`: no file outside the documents differs between the two heads, and the
two runs' summaries (the counts and the caught, missed and unviable lists) are the same line for line. CI on `3d9341f5` is run 51542685417, green, ten jobs.

## 7. The freezes of 2026-12-23

The chains were started three times at 5 jobs. Each time the owner's laptop froze and had to be hard-restarted (the owner reported two freezes). Windows' System log shows **four** unclean starts that
day (Kernel-Power 41, bug check code 0, no hardware-error event, no dump), at about 18:26, 18:35, 18:49 and 18:56.

| Start | What happened | What is counted |
| --- | --- | --- |
| 17:24:00 | The nine registered chains came out equal (9 of 9, 97,718 of 97,718 tics, 9 end rows), then retail CH1, then the freeze | Nothing |
| 18:30:58 | Froze within about four minutes | Nothing compared |
| 18:40:55 | 11,261 MB available at the start, lowest sample 10,908 MB; last file write 18:43:59, during the first five registered chains | Nothing compared |

No run of this work was going at the fourth unclean start (between 18:49 and 18:56). Memory was not falling before a freeze (samples taken inside WSL; the nine
5-job matrix units never went below 10,507 MB). **The cause is not known.** Run again because of the freezes: all 18 chain runs (the first start's ten finished
comparisons were thrown away, because after a hard power-off a file can look complete and not be). No matrix unit, and no hand recording had started. The owner
then ruled that the chains and hand recordings run at 2 jobs and can resume ([§3](#3-the-nine-chains)).

*Added 2026-12-30 (the owner's ruling):* the 2-job rule for the chains and hand recordings was made for the old laptop's freezes and does not bind the new laptop. The runs still to do that day went 12 at once there, with available memory watched (`free`'s "available", not "used"): under 2 GB the pass was to stop, drop to 6 jobs and say so ([§12.5](#125-the-gates-and-the-proof-runs-2026-12-30)).

## 8. Not run, and limits

- The three missing M5d demos ([§4](#4-the-hand-recordings)) were not replayed.
- The 83 files were matched to the records' sessions by [§14.4](../FOLD_INVESTIGATION.md#144-what-the-owner-does-between-units)'s means: only some by a digest,
  others by name and tic count or by map, skill and tic count.
- Units 1 to 9 have no memory samples. No time here is a performance measurement.
- `wire33_dses6` had no new campaign: it asserts Episode 2, is unchanged and is fed Episode 2 seeds only (decision AD14).
  *Added 2026-12-29:* the target was retired on this date ([§12](#12-the-review-follow-up-2026-12-29-and-2026-12-30)).
- The demo-end limits of [§5](#5-the-end-of-a-demo), and the address builds' disabled leak detection.
- The Windows build of `3d9341f5` and the owner's hand test of Episode 1 are in [§10](#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29),
  with the limits of its replay. The hand test is one map, one skill and one game mode.
- The registered finale recording is compared one command short ([§4](#4-the-hand-recordings), decision AD22); the tool cannot yet be told of a genuine stop.

## 9. The README's tic figures after the fold

An index written on 2026-12-23; the counting rules before it are [M6A §14.2](M6A.md#142-the-readmes-evidence-figures-summed-from-the-records),
[wire 29 §8](WIRE29.md#8-real-maps-and-the-session) and [M7a session §8.2](M7A_SESSION.md#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18), and the
figures as they stood are [§8.4 there](M7A_SESSION.md#84-the-readmes-tic-figures-with-the-wire-33-hand-test-2026-12-18). Every chain and hand run passed ([§3](#3-the-nine-chains), [§4](#4-the-hand-recordings)).

**AD21 (accepted by the owner on 2026-12-29, as pushed).** Figure 1 and the hand-played tics are not raised by the second proof: these are the same Episode 1 recordings,
already counted once under the old wires. "Tics in all" gains one new addend: the comparisons made again after the fold through the one episode session, in one
game mode, with the `pause` replays not counted and the repeats inside the new runs taken out (they stay uncounted, by the same ruling). The README's line says
Episode 1 is counted twice. **It is the same games proven a second time, not new games.**

| Part of the addend | Tics |
| --- | ---: |
| The matrix's 8 kinds other than `pause`, 8 x 196,833 | 1,574,664 |
| The nine chains, one mode | 97,718 |
| The 83 hand recordings, once each (one a command short) | 285,887 |
| Counting runs | 1,958,269 |
| Less the `skill2` runs of the 45 recordings made at skill 2 (same bytes as their `own` run; from the matrix logs) | 138,593 |
| Less the chains' first legs that repeat a scripted run ([M6A §14.2](M6A.md#142-the-readmes-evidence-figures-summed-from-the-records)'s figure for the same nine chains, not checked again) | 47,942 |
| **The addend** | **1,771,734** |

"Tics in all" goes from 2,794,262 ([M7a session §8.4](M7A_SESSION.md#84-the-readmes-tic-figures-with-the-wire-33-hand-test-2026-12-18)) to 2,794,262 + 1,771,734 =
**4,565,996**; the README says "more than 4,500,000".

**The alternatives that were put to the owner, and not taken:** (a) count runs, repeats included: 4,752,531, "more than 4,700,000"; (b) leave every figure as it
was and state the second proof in words only; (c) count both modes and the `pause` replays too.

**The three lost demos, and figure 1 (the owner's ruling of 2026-12-29).** The owner's ruling 2 of 2026-12-19 made the README's hand-played count 90 (93 less 3),
with 373,432 tics (381,016 less 7,584; 2,843 + 2,362 + 2,379 = 7,584); the README says 90 and "over 370,000". Until 2026-12-29 figure 1, the distinct
recordings, still held those 7,584 tics: 196 recordings, 701,535 tics, "more than 700,000". By the ruling of 2026-12-29 it drops them as the hand-played line
did: 193 recordings, 701,535 - 7,584 = **693,951** tics, and the README says **"more than 690,000"**.

| Figure | Until 2026-12-29 | Less the three lost demos | Now | The README says |
| --- | ---: | ---: | ---: | --- |
| Hand-played sessions | 90 | already taken out | 90 | "90 hand-played sessions" |
| Hand-played session tics | 373,432 | already taken out | 373,432 | "over 370,000 tics" |
| Figure 1, distinct recordings | 196 recordings, 701,535 tics | 3 recordings, 7,584 tics | 193 recordings, 693,951 tics | "more than 690,000" |
| Tics in all | 4,565,996 | 7,584 | 4,558,412 | "more than 4,500,000" |

"Tics in all" holds figure 1, so with the same three demos left out it is 4,565,996 - 7,584 = 4,558,412 (693,951 + figure 2's 2,092,727 + the addend's
1,771,734). The README's "more than 4,500,000" is true of both sums. The three demos were compared and equal when they were made
([M5d](M5D.md#hand-played-checks)); they leave the figures because they could not be replayed under the vanilla profile, not because anything differed.
The older records that quote "more than 700,000" keep their text, with a dated line that points here.

**AD23, as it was put to the owner on 2026-12-29: the hand test's two recordings are not in the README's figures.** The two recordings of
[§10](#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29) (76 and 13,887 tics, 13,963 in all) were played by hand and replayed equal on every
tic. By the rule of [M7a session §8.4](M7A_SESSION.md#84-the-readmes-tic-figures-with-the-wire-33-hand-test-2026-12-18), which counts every such recording
whatever its length, they would make it 92 hand-played sessions with 387,395 tics ("over 380,000"), figure 1 195 recordings with 707,914 tics ("more than
700,000" again) and 4,572,375 tics in all. The README is left as the owner ruled it on 2026-12-29, before the replay was made: each of its lines is then an
understatement, and none is wrong. Options: (a) count them, as every hand test before was counted; (b) leave them out. **Recommendation: (a)**, in whichever
pull request the owner names.

**AD23 ruled, later on 2026-12-29: option (a), in this pull request** ([§14.10](../FOLD_INVESTIGATION.md#1410-the-owners-rulings-on-ad23-and-ad24-2026-12-29)).
The two recordings are counted, and the README is changed. The "more than 690,000" above was ruled earlier the same day, before the replay was made; it and
its table are kept as they were written, and this table supersedes their "Now" column.

| Figure | Before the two recordings | Added | Now | The README says |
| --- | ---: | ---: | ---: | --- |
| Hand-played sessions | 90 | 2 | 92 | "92 hand-played sessions" |
| Hand-played session tics | 373,432 | 13,963 | 387,395 | "over 380,000 tics" |
| Figure 1, distinct recordings | 193 recordings, 693,951 tics | 2 recordings, 13,963 tics | 195 recordings, 707,914 tics | "more than 700,000" |
| Tics in all | 4,558,412 | 13,963 | 4,572,375 | "more than 4,500,000" |

76 + 13,887 = 13,963; 90 + 2 = 92; 373,432 + 13,963 = 387,395; 693,951 + 13,963 = 707,914; 4,558,412 + 13,963 = 4,572,375, which is also 707,914 + figure 2's
2,092,727 + the addend's 1,771,734. Each figure on the left was checked again against the tables above and against
[M7a session §8.4](M7A_SESSION.md#84-the-readmes-tic-figures-with-the-wire-33-hand-test-2026-12-18) before it was written. The two recordings count as their
session tics by [§8.2 there](M7A_SESSION.md#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18), point 4: neither holds a pause command, so every
session tic was compared ([§10](#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29)). They add nothing to figure 2 or to the addend: neither
was replayed on another skill, setting or mode. Figure 1 clears 700,000 by 7,914 and the hand-played figure clears 380,000 by 7,395.

## 10. The owner's hand test and the replay of its recordings (2026-12-29)

**The Windows build.** Artifact run 51542750733 built `doom-play-windows-x86_64` from head `3d9341f5`. The `doom-play.exe` the owner ran is byte for byte the
one in that artifact (compared on 2026-12-29).

**The hand test** (the owner, 2026-12-29, on his new laptop; that build; his retail `DOOM.WAD`; modern bindings, fullscreen; E1M3 on Ultra-Violence, skill 3).
His observations, not tests: he picked up the partial-invisibility sphere and let a Spectre bite him to death while it was active. **The game kept running and
TIC REFUSED never appeared. Passed.** Before the fold, `doom-play`'s Episode 1 ran on wire 29 and stopped at that bite.

**His recordings against the genuine engine** (local only, 2026-12-29, 17:52 to 18:19 America/Los_Angeles; `tools/local/episode_session_real.py --episode 1
--mode retail --recording FILE --jobs 1` at head `3d9341f5` with a clean tree, each recording in a call and an empty work folder of its own, so its genuine
side was run fresh). His sessions folder held two recordings of that sitting, both named E1M3, skill 3, retail; both were replayed, each in retail, the mode
its name carries, on a scratch copy of his retail `DOOM.WAD` that is byte for byte the file in his IWAD folder. The recordings were copied to scratch (the
copies' SHA-256 digests equal the originals'), only read, and **are not committed**. Session tics are 0-based.

| Recording (UTC stamp) | Mode | Tics compared | End rows | Typed stops | Session rows | Captures | Frames at size 10 (masked) | Frames at size 11 (masked) | Sound rows | E2 rows | Kept genuine output read | Result |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| E1M3 `011052` | retail | 76 of 76 | 1 | 0 | 152 | 77 | 76 (0) | 76 (0) | 76 | 2 | 0 | equal |
| E1M3 `011111` | retail | 13,887 of 13,887 | 1 | 0 | 27,774 | 13,888 | 13,887 (59) | 13,887 (68) | 18,163 | 2 | 0 | equal |
| Sum | | 13,963 of 13,963 | 2 | 0 | 27,926 | 13,965 | 13,963 (59) | 13,963 (68) | 18,239 | 4 | 0 | |

**Recordings 2 of 2, tics 13,963 of 13,963, end rows 2, typed stops 0.** Each call printed its own `compared` line (`recordings 1 of 1`, its tics, `end rows 1;
at a typed stop 0 recordings`), and `--summary` on each work folder reports 1 run, 0 typed stops, 0 failures. Every stream was compared on every tic: the
session rows, the level captures, the sound rows, the E2 rows, the frames at both screen sizes (0 frames left uncompared by digest) and the row for what the
demo's end left. Neither recording holds a pause command (0 paused frames). Each is one level from a new game, with no reborn, intermission or exit. The
second recording is the session of the hand test; the first, 76 tics, was started 19 seconds before it.

**The self-test**, on the second recording, printed 8 `selftest pass` lines: the count checks, and a changed command, sound row, frame at size 10, frame at
size 11 and extra genuine `P_Random` draw at tic 200, a changed end row at tic 13,887 and a changed masked digest at tic 390, each found as the first
difference at its tic.

**That the bite on the shadowed player is in the recording** was checked on the Rust side only, with the committed example `episode_real` at the simulation
level (retail, one level, an empty load schedule). Under policy 32, which refuses a Demon's or Spectre's bite on a player holding partial invisibility, the
second recording ends `refused` at session tic 12,936 with `PlayerBody(Invariant)`; under policy 33, the session's, it plays to the end marker at 13,887.
Policy 33 is policy 32 with that one rule added, so the refused tic is such a bite. The first recording reaches its marker at 76 under both.

**Limits of this replay.** One map, one skill, retail only, without `-fast` or `-respawn`; no exit, intermission or reborn. The bites were not counted from the
genuine engine's rows, as [wire 33's hand test](WIRE33.md#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18) counted them: that the player took the
sphere and died to a Spectre is the owner's observation, and tic 12,936 is the first tic policy 32 refuses, read from the Rust side. That both engines agree
through and after it follows from every stream being equal on every tic. Whether these two recordings join the README's figures is decision AD23
([§9](#9-the-readmes-tic-figures-after-the-fold)); the owner ruled later the same day that they do.

**The machine.** This is the first genuine-engine build on the owner's new laptop (a new WSL install; GCC 15.2.0, Rust 1.101.0 for the Rust side; the matrix,
chains and hand recordings of §2 to §4 ran on the old laptop). The genuine runner built and ran with the committed flags, and no tool was changed. The second
recording's comparison took 405.6 s by the tool's own line, and its whole call 1,638 s, with the first build of both sides and the self-test; the first
recording's call took 7 s. Other light commands ran beside them: these are not performance measurements.

## 11. The slow CI run, the time limits and the pin that was not made (2026-12-29)

**What happened.** CI run 52664514339 on head `c7f93162` (seven documents changed since `3d9341f5`, no code) passed nine of ten jobs; `Stable / macos-latest` was
cancelled at its 90-minute limit on both attempts, with no step failed. The last green run, 51542685417 on `3d9341f5`, took macOS 79 minutes. Between the two,
`rustup` moved the jobs' stable Rust from 1.100.1 to 1.101.0; the runner images are the same versions in both. Times are seconds from the job logs; "test
results" sums the times of the 195 `test result` lines of `cargo test --workspace`, whose order and counts are the same in both runs.

| Job | Whole job, green run | Whole job, slow run | Its limit then | Workspace test step | Test results |
| --- | ---: | ---: | ---: | --- | --- |
| `Stable / macos-latest` | 4,748 | cancelled at 5,400, twice | 5,400 | 2,328, then 3,071 and 2,996 | 1,715, then 2,339 and 2,321 (x1.36, x1.35) |
| `Stable / ubuntu-latest` | 1,714 | 3,094 | 3,600 | 490, then 944 | 411, then 825 (x2.01) |
| `Stable / windows-latest` | 1,863 | 2,154 | 2,700 | 961, then 1,112 | 735, then 850 (x1.16) |
| `Minimum Rust / 1.85.0` | 1,267 | 868 | 1,800 | 920, then 627 | 723, then 464 (x0.64) |

**Where the time went**, from the two runs' logs compared step by step and test binary by test binary:

- **Ubuntu was slower at every step after the first minute, Rust or not.** The format and Clippy steps took the same time (8 and 9 s, 41 and 41 s). After them,
  steps that run no Rust slowed as the tests did: the original-C reference suite 272 to 513 s, a Python-only encoder check (`m3h8_snapshot_goldens.py`) 28 to
  53 s, the Python-only documentation check 6 to 11 s. Of the 61 test binaries of 1 s or more, 60 were slower by more than 10%, the twelve largest differences
  by x1.9 to x2.3. No crate or test stands out: the largest, doom-sim's unit tests (44.8 to 92.4 s), is 12% of the difference.
- **Windows the same, less so** (the documentation check 14 to 17 s). **The 1.85.0 job, whose compiler did not change, was faster** at every step of 5 s or more
  (x0.65 to x0.9): two runs of one compiler on two runners differ by this much.
- **macOS cannot be separated this way:** almost every step of that job runs Rust. Attempt 1 was slower from its first steps (Clippy 206 to 346 s); attempt 2
  was not (207 s), yet its debug test results were 2,321 s. The binaries that carry the difference are not the same in the two attempts: doom-sim's unit tests
  took 147 s in the green run, 190 s in attempt 1 and 356 s in attempt 2, on one compiler.

**The same machine, 1.100.1 against 1.101.0** (2026-12-29, 22:04 to 22:15; the owner's new laptop, WSL, the repository on ext4 at `~/src/DOOM`; test binaries
built beforehand, 1.101.0's in `~/scratch/fold-pin/target-1101`; `cargo test --workspace --locked` once on each, **each run alone with nothing else running**;
Rust 1.100.1 was installed with `rustup` for this). 1.100.1: the 195 results' times sum to 305.07 s, wall time 307.0 s. 1.101.0: 303.01 s and 304.8 s. Each
2,560 passed, 0 failed, 144 ignored. Of the 54 binaries of 1 s or more, one differs by more than 10% (3.02 and 3.86 s). **The compiler made no difference to
the tests' time on this machine.** Not measured: a Mac, the release tests, compile times, more than one run of each.

**What this shows.** The logs do not show that Rust 1.101.0 slowed anything. On Ubuntu and Windows the whole job was slower, in Python and C as much as in Rust:
a slower runner, not a slower compiler. Why the runners were slow is not known, and on macOS the logs neither show nor exclude the compiler.

**The owner's rulings on AD24** ([§14.10](../FOLD_INVESTIGATION.md#1410-the-owners-rulings-on-ad23-and-ad24-2026-12-29); three in the day, the last stands):

- **The fix is two raised limits, so that a slow runner cannot fail a run:** `Stable / macos-latest` from 90 to 120 minutes and `Stable / ubuntu-latest` by the
  same proportion, from 60 to 80. Windows (45) and every other job keep theirs; no job is renamed. This is the only change to a file that is not a document.
- **Stable Rust is not pinned.** A pin to 1.100.1 was written (`rust-toolchain.toml`, the three workflows, an install step in three jobs) and then taken out
  whole. Eleven scripts of the Stable jobs' `Headless debug/release equality` step ask for `cargo +stable` by name. Changing them made `evidence_storage.py
  verify-git` fail at the first, `check_chaingunner_attacks.py`: it holds every `tools/reference` file of its baseline commit to its bytes. The scripts
  were restored, and so was a like edit to the verifier's own `rustfmt` call: the guard is unchanged. With the scripts as they are the pin cannot be made from the workflow and the toolchain file alone, which was the owner's
  condition for keeping it. It is a follow-up in the [roadmap](../ROADMAP.md#open-follow-ups-and-plans-from-earlier-milestones).

**Local checks of the pushed tree** (the same machine): on Rust 1.101.0, which CI's Stable jobs install, fmt and the fuzz workspace's fmt, clippy `-D warnings`,
rustdoc `-D warnings`, `evidence_storage.py verify-git`, the tag check (prints nothing), `check_docs.py`, and the workspace tests of the timing above; the
workspace tests on 1.100.1 too. No Rust source, test, tool or fixture differs from `c7f93162`.

**Not run.** The instruction-count gate by hand: Valgrind is not on the new laptop, and the gate builds with Rust 1.85.0; CI's job runs it. A mutants run: no
Rust source changed. The CI run on the pushed head is in pull request #111's description, not here: this record is in the push it tests.

## 12. The review follow-up (2026-12-29 and 2026-12-30)

Five items from a review of step 2's code, by the owner's rulings of 2026-12-29
([FOLD_INVESTIGATION §14.11](../FOLD_INVESTIGATION.md#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29)), on branch `fix/fold-step2-review`, cut
from master at `13f4957d` (step 2 merged, pull request #111). **It is not a fold step.** Everything here was run on the owner's new laptop (WSL, the
repository on ext4 at `~/src/DOOM`, scratch under `~/scratch/fold-review`), from 2026-12-29 23:30 on.

### 12.1 The fuzz target `wire33_dses6`, retired

`fuzz/fuzz_targets/wire33_dses6.rs` is deleted whole, with its entry in `fuzz/Cargo.toml`; no other target is edited. Before it went, every property
it asserts was matched against `episode_dses6` (line numbers: the old file at `13f4957d`, and `fuzz/fuzz_targets/episode_dses6.rs`, which is unchanged):

| Property of an accepted state | `wire33_dses6` | `episode_dses6`, for an Episode 2 state |
| --- | --- | --- |
| `SessionStateV6::decode` on arbitrary bytes does not panic; a refused input ends the run | 20-22 | 21-23, the same call |
| It passes `check` | 23 | 24 |
| Its episode is 2 | 24 | 25: the episode is 1 or 2. Nothing is lost for an Episode 2 state; that no Episode 1 state is accepted is the claim step 2 made false |
| Its level decodes as a `DSIM` 49 capture | 25-26 | 26-27 |
| The level's `level.episode` is the state's episode | 27 | 28 |
| The level's skill byte is the settings' | 28-31 | 29-32 |
| The level's parameters are the state's | 32-36 | 33-37 |
| Its display, re-encoded as `DDSP` 6, decodes to the same display by the Episode 2 reader | 37-45 | 38-51: `decode(..).ok()` must equal `Some(display)` exactly when the episode is 2, which is the old assertion; the reader for both episodes is asserted as well |
| Its encoding decodes to an equal state and encodes to itself | 46-49 | 52-55 |
| The version 5, 4, 3 and 2 readers refuse its encoding | 50-53 | 56-59 |

**No property is lost for an Episode 2 state.** The seeds are the two writers' (`wire33_session`'s `write_dses_6_fuzz_seeds`, Episode 2; `episode_dses6_fuzz_seeds`'s, Episode 1), written at the
branch's tree. A replay of a seed the reader refuses also exits 0, so the seeds were counted with a scratch program that calls
`SessionStateV6::decode` on each file: **90 of the 90 Episode 2 seeds are accepted, each an Episode 2 state, and 119 of the 119 Episode 1 seeds,
each an Episode 1 state; none is refused.** Nightly Rust (`rustc 1.103.0-nightly`,
`86e1353db`, 2026-12-29) and `cargo-fuzz 0.13.2` were installed for this. AddressSanitizer, leak detection on (`ASAN_OPTIONS` and `LSAN_OPTIONS` unset).

| Run (seed replay, `-runs=0 -max_len=300000`) | Tree | Seeds | Result |
| --- | --- | --- | --- |
| `wire33_dses6` on the Episode 2 seeds | master `13f4957d`, a scratch checkout | 90 files, the largest 205,913 bytes | 91 runs, exit 0 |
| `wire33_dses6` on the Episode 1 seeds | master `13f4957d`, a scratch checkout | 119 files, the largest 213,981 bytes | **panics at `wire33_dses6.rs:24`**, `left: 1`, `right: 2`; `cargo-fuzz` exit 1 |
| `episode_dses6` on the Episode 2 seeds | the branch | the same 90 files | 91 runs, exit 0 |
| `episode_dses6` on the Episode 1 seeds | the branch | the same 119 files | 120 runs, exit 0 |
| `episode_dses6` on both folders in one call, as [TESTING](../TESTING.md#episode-1-on-the-episode-session-fold-step-2) gives the command | the branch | 209 files | 210 runs, exit 0 |

The second row is the false crash the review named: nothing is wrong with the reader, which admits Episode 1 by design since step 2. The 90 Episode 2
seeds are as many, with the same largest size, as [wire 33's record](WIRE33.md#7-fuzzing-the-two-new-readers) names for the old target.

- **Seed replay only.** No coverage-guided campaign was run for this follow-up; the reader and `episode_dses6` are unchanged.
- **Left as it is:** the seed writer in `crates/doom-game/tests/wire33_session.rs` still names the retired file in its comment and writes into a folder
  named after it. It is an existing test and is not edited.

### 12.2 The build script's dead branch

`copy()` in `crates/doom-game/build.rs` took `dropped: Option<&[&str]>`, and all four callers passed `Some`. The parameter is now the list, and the
`None` branch is gone. The four files the script writes, generated at master `13f4957d` and at the branch in two fresh target folders, are **byte for
byte the same** (`cmp`). The script writes the checkout's absolute path into each file (two `#[path]` lines), so the sizes and digests below are
those of a checkout at `/home/copgunn/src/DOOM`; both sides were generated there.

| Generated file | Bytes | SHA-256, first 16 hex digits, before and after |
| --- | ---: | --- |
| `m7a_session_bite_on_shadowed_body.rs` | 121,687 | `71f33b9b89244689` |
| `episode1_session_genuine.rs` | 126,039 | `e0f7f358bc7687b3` |
| `m7a_session_episode_1_or_2.rs` | 127,124 | `513c25afe4e80cf9` |
| `episode_demo_end.rs` | 126,216 | `2e113be81b310e3c` |

### 12.3 The two shared helpers

Both were optional, to be made only if nothing observable changes.

- **`Session::load_tic` and `Session::load_at_end` share their commit** (`Session::commit_load` in `crates/doom-game/src/session/mod.rs`): `secretexit`
  from the exit the replaced level had requested, `didsecret` cleared on a reborn start, the map, the carried player and `world_done`. Every statement
  is an assignment that cannot fail, and each caller makes the same ones as before. `load_at_end` still clears `paused` itself.
- **`ChainSound::level_tic` and `ChainSound::demo_end` share only what cannot refuse** (`crates/doom-sound/src/chain.rs`): `S_Start`'s channel stops with
  the new `gamemap` (`start_level`), and the chain's own fields once the load is committed (`enter_level`). **The checks before them are not shared, and
  stay in each caller in its own order.** From a level, asked for another map that has no level music, `level_tic` names the map
  (`ChainRefusal::Map`) and `demo_end` names the reload (`ChainRefusal::ReloadMap`): one helper for the checks would change one of the two.
  `level_tic`'s answer was already pinned (`m6a_chain.rs`); `demo_end`'s is pinned by a new test file, `crates/doom-sound/tests/chain_demo_end_refusal_order.rs`
  (maps 10, 0 and -1 from map 1, with nothing changed by the refusal). It passed on master's `chain.rs` before the helper was written, and passes after.
  With `demo_end`'s two checks swapped in a scratch checkout it fails, reporting the map where the reload is expected; the older `chain_demo_end.rs`
  still passes there.
  It is a Rust-only test of a typed refusal: the original never asks for such a load.
- **Left as they are:** two comments in `crates/doom-game/tests/episode_demo_end.rs` name `load_at_end` for the exit rewrite and the reborn guard,
  which are now in `commit_load`. It is an existing test and is not edited.

### 12.4 The Windows time limit

`Stable / windows-latest` goes from 45 to 60 minutes: it ran 38 min 38 s of its 45 on CI run 52694212127 (head `be6c731b`, started 22:23:44 and
completed 23:02:22 on 2026-12-29, America/Los_Angeles). No job is renamed; a comment in the workflow gives the reason.

### 12.5 The gates and the proof runs (2026-12-30)

The runs below were made at head `f175e5e5`, the last commit that changes a file under `crates/` (a comment), with a clean tree, between 2026-12-29
23:53 and 2026-12-30 01:28. Two things were done earlier and are marked in the table: the generated files were compared at 23:37, on the working tree
before the branch's first commit, and the states at master were written at 23:47. Rust 1.101.0 unless said; GCC 15.2.0 for the genuine engine. The machine: the owner's new laptop, an Intel Core Ultra 9 290HX
Plus with 24 logical processors, WSL with 15,704 MB of memory. Every build and run was on ext4: the repository and its `target` at `~/src/DOOM`,
work folders under `~/scratch/fold-review`. **Every expected value is the genuine engine's or the independent encoder's, never Rust output.**

**The gates.** Format and the fuzz workspace's format; build; Clippy over the workspace and all targets with warnings denied; the debug workspace
tests on stable, 2,561 passed, 0 failed, 144 ignored (master's 2,560 and the new test), and the same counts on Rust 1.85.0; the release simulation and
type tests, 1,677 passed, 0 failed, 76 ignored; warnings-denied rustdoc; `check_docs.py`; `evidence_storage.py verify-git`; the tag check
(`git diff --no-renames --diff-filter=MT --name-only wires-1-33 HEAD -- tests/reference`), which prints nothing; and all 84 fuzz targets built with
AddressSanitizer. In release with generated inputs: `episode_demo_end` 9 passed, `wire33_session` 10, `episode1_session_genuine` 5, none failed.

**Before and after.** A saved state or a generated file is Rust's own output: comparing it with itself before and after shows that nothing changed,
and is never used as an expected value.

| What | Before, at master `13f4957d` | After | Result |
| --- | --- | --- | --- |
| The four generated harness files ([§12.2](#122-the-build-scripts-dead-branch)); compared at 23:37, and the files built at `f175e5e5` are the same bytes | 501,066 bytes | the same | byte for byte equal |
| `DSES` 6 states saved by the Episode 2 seed writer along six items (levels, intermissions, the finale, melts, pauses); master's written at 23:47 | 90 files, 9,685,495 bytes | the same | byte for byte equal (`diff -r`) |
| `DSES` 6 states saved by the Episode 1 seed writer along five items | 119 files, 16,875,616 bytes | the same | byte for byte equal (`diff -r`) |
| The 22 demo-end items against the genuine engine, on one set of generated inputs | 9 tests passed | 9 tests passed | equal on every stream, both times |
| Instruction counts of the gate's nine workloads | not measured at master; the committed baseline stands in | measured | five equal to the count, four within the threshold (below) |

**What covers the changed code.** The saved states are samples (every 100 or 150 tics, at each change of game state and at each melt) along items
that make carried and reborn loads through `load_tic` and `level_tic`; they are not a state at every load. The load at a demo's end (`load_at_end`,
`demo_end`) ends the session, which cannot then be saved. It is covered by the demo-end items: ten end in a load that is compared, and `ENDSAW1`'s
is refused. Every real-map run below compares its end row, but few end with a load: **11 of the unit's 61 runs and 4 of the 156 chain and
recording runs, all of them reborns; no real-map run ends with a load after an intermission** (counted from the genuine side's level lists).

**The 22 demo-end items.** `demo_end_goldens.py --work DIR --check` regenerated them from the genuine engine: `demo_end_session.txt`,
`demo_end_session_inputs.txt` and 113 files match, 22 items and 20 planted-fault rows. Then `--inputs DIR` and the Rust target: 9 passed, 0 failed.
The genuine address builds ran with leak detection **disabled**, as in CI.

**One real-map matrix unit, at 12 and at 24 jobs** (the owner's ruling of 2026-12-30: not at 5, and no comparison with the old laptop). Kind `own`,
retail, the 61 Episode 1 recordings, with `--selftest`, each time in a work folder of its own that started empty, so the genuine side ran fresh.

| Jobs | Started | Measured time, whole call (s) | The tool's own batch time (s) | Sum of the 61 runs' own times (s) | Longest single run (s) | Recordings | Tics compared | End rows | Typed stops | Lowest available memory (MB) | Highest 1-minute load sample | Kept genuine output read |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 00:08:15 | 481 | 447.2 | 4,461 | 291.7 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 13,521 | 11.96 | 0 |
| 24 | 00:17:58 | 430 | 396.5 | 6,260 | 320.4 | 61 of 61 | 196,833 of 196,833 | 61 | 0 | 12,913 | 23.03 | 0 |

- **Each ran alone.** No other build, test or fuzz run of this work was going; the script found no `cargo`, `rustc`, `cc1` or `python3` process at
  either start, and the 1-minute load average was 0.70 and 0.55. What else the Windows host was doing was not observed.
- **What the times hold.** "Whole call" is the script's wall clock: the genuine runner built afresh, the 61 runs, and the self-test. The 12-job
  call also compiled the Rust test target (its file is stamped three seconds after the start; the library was already built); the 24-job call
  found it built. "Batch time" is the tool's `all batches: wall` line, the 61 runs alone. Memory and load were sampled every 10 s.
  These are times of the harness on this machine, not of the game.
- **Each printed** `compared own retail: recordings 61 of 61, tics 196833 of 196833, end rows 61; at a typed stop 0 recordings`, `0 failures`, and 8
  `selftest pass` lines: the count checks, and a changed command, sound row, frame at size 10, frame at size 11 and extra genuine `P_Random` draw at
  tic 200, a changed end row at tic 882 and a changed masked digest at tic 227, each found as the first difference at its tic.
- **The job cap.** The committed tool clamps `--jobs` to 5 (`JOBS_CAP` in `tools/local/episode_real.py`). For these two runs a scratch wrapper, not
  committed, set the cap to the job count for its own process and printed a `TRIAL` line. **No committed file was edited, and the committed cap is
  still 5.** These two runs are not the job-cap trial that [TESTING](../TESTING.md#the-nine-maps-of-episode-2) describes (a warm folder, `--measure`,
  A-B-A order): each started from an empty folder and was run once.
- **Against the old laptop's log of the same unit** ([§2](#2-the-real-map-matrix), unit 1, head `f086ddac`): the same 61 runs, and every field of
  every run's record is equal at both job counts but the two that must differ, the head and the run's time: 30 fields (tics, session rows, captures,
  frames and masked frames at both sizes, sound rows, E2 rows, levels, end rows and the rest).

**The nine chains in both modes and the hand recordings.** The plan of [§3](#3-the-nine-chains) and [§4](#4-the-hand-recordings) again: 18 chain runs
and 136 hand-recording runs, one tool call per run with `--jobs 1` in an empty work folder of its own, by a scratch driver that keeps a run only if
its result line is complete and passes and its files match their digests. The 83 recordings were copied from the owner's rescue of the old laptop's
folders; before the run all 83 copies equalled the old inventory's SHA-256 and tic count. They are his, were only read, and are not committed.

| Group | Mode | Runs | Tics compared | End rows | Typed stops | Runs at once | Summed run time (s) |
| --- | --- | ---: | ---: | ---: | ---: | --- | ---: |
| Chains | registered | 9 of 9 | 97,718 of 97,718 | 9 | 0 | 2 | 2,151 |
| Chains | retail | 9 of 9 | 97,718 of 97,718 | 9 | 0 | CH1 to CH4 at 2, CH5 to CH9 at 12 | 2,428 |
| Recordings, mode in the name | retail | 27 of 27 | 142,741 of 142,741 | 27 | 0 | 12 | 2,417 |
| Recordings, mode in the name | registered | 3 of 3 | 8,185 of 8,185 | 3 | 0 | 12 | 80 |
| Recordings, no mode in the name | registered | 53 of 53 | 134,961 of 134,961 | 53 | 0 | 12 | 2,646 |
| Recordings, no mode in the name | retail | 53 of 53 | 134,961 of 134,961 | 53 | 0 | 12 | 2,353 |
| The hand test of 2026-12-29 ([§10](#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29)) | retail | 2 of 2 | 13,963 of 13,963 | 2 | 0 | 2 | 350 |

**154 of 154 runs equal, 616,284 tics, 154 end rows, no typed stop; with the two recordings of the hand test, 156 runs, 630,247 tics, 156 end rows.**
The totals of the 154 are those of [§3](#3-the-nine-chains) and [§4](#4-the-hand-recordings).

- **Each run printed its `compared` line**: `recordings 1 of 1`, its tics of its tics, `end rows 1; at a typed stop 0 recordings`, and `0 failures`.
  Each run's log has a header at head `f175e5e5` with a clean tree and one record, equal at both screen sizes, with no kept genuine output read.
- **The self-test** ran on the first chain run and on the first hand-recording run: 8 `selftest pass` lines each.
- **Two job counts, by the owner's ruling during the run.** The driver started at 00:26:22 with two runs at once, the rule of [§7](#7-the-freezes-of-2026-12-23).
  The owner then ruled that the 2-job rule does not bind this machine. When the driver was stopped it had 13 runs done (132,701 tics; his ruling
  speaks of 12, and a thirteenth ended at 00:51:22, before the stop). The 13 were kept, and the two runs then in progress were run again. **The other 141 runs (483,583 tics) ran 12 at once, from 00:54:25 to 01:10:45: 980 s by
  the driver's clock.** Their own times sum to 9,219 s; the longest took 647.2 s.
- **Memory.** Available memory (`MemAvailable`, `free`'s "available") was sampled every 5 s during the 12-job pass. **The lowest sample was 12,847 MB;
  the 2 GB stop was never reached, so nothing dropped to 6 jobs.**
- **The registered finale recording** was again compared on its first 4,842 commands (decision AD22).
- **The two recordings of the hand test** were run after the 154, both at once. A first call on copies with a changed file name stopped before
  running anything (the tool takes the game mode from the name); they were then run under their own names, and those runs are the ones counted.
- **Both game modes read the same IWAD content**, the owner's retail `DOOM.WAD`, copied to scratch under the two file names the tool asks for. No
  registered IWAD is on this laptop.

**The instruction-count gate, as an early warning** (2026-12-30 00:25:42 to 00:26:11, alone, 30 s after the 24-job unit ended; Valgrind 3.26.0, Rust
1.85.0, one codegen unit, a fresh target folder at `~/scratch/fold-review/ir-target`): `tools/bench_advance.py ir --check` exited 0 at the 3.0%
threshold. The five workloads recorded under the session's policy (`SYNCHAOS`, `SCALE2`, `MTELE1`, `TFRAG1`, `BVB1`) equal the committed baseline to
the count, in instructions and in `malloc`, `realloc` and `memcpy` calls. The four `M4a_*` workloads stand 0.55%, 0.93%, 0.83% and 0.55% above it,
with their call counts unchanged. **The Valgrind version is not the cause:** the baseline file records Valgrind 3.26.0 and Rust 1.85.0, the versions
used here. The four differences are older than this branch: the old laptop's kept checks of step 2 hold the same four counts to the instruction, and
the four entries were copied from the earlier baseline when this one was recorded ([TESTING](../TESTING.md#advance-benchmarks-m4p)). CI's Valgrind
version was not read. **The baseline was not touched.** The gate measures `doom-sim`'s examples, and this branch changes no file under
`crates/doom-sim`, so it could not have moved. These are instruction counts of the gate's build, not speed.

### 12.6 Not run, and limits

- **No coverage-guided fuzz campaign and no mutants run** were made locally.
- **The other original-C generators and independent encoders with `--check`, and the asserted examples in debug and release, were not run
  locally.** Of the generators only `demo_end_goldens.py --check` was. They are left to CI on the pushed head.
- **Only one matrix unit** of the eighteen was run (`own`, retail), twice. The other kinds and the registered mode of the matrix were not run again.
- **Nothing was run on Windows or macOS** locally. The CI run on the pushed head is in the pull request, not here: this record is in the push it tests.
- **The owner's own use of the laptop** during the two timed units is not known; only what ran inside WSL was checked.
- **The 2-job pass was stopped by hand**, so it has no whole-pass time: its 13 runs' own times sum to 2,855 s.
- The limits of [§8](#8-not-run-and-limits) stand: the three lost M5d demos, and the registered finale recording one command short.
