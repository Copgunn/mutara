# Fold step 3 evidence record (wires 23 to 32 leave master)

Observed results of step 3 of [the fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile), recorded 2026-12-31
(America/Los_Angeles) on branch `feat/fold-step3`, draft [PR #114](https://github.com/Copgunn/mutara/pull/114). Only counts, pass/fail facts and digests
from the commercial IWAD appear here; the owner's recordings are his and are not committed.

## 1. What step 3 is

Wires 23 to 32, session configurations 1 to 5 and their formats leave master. Wires 1 to 22 and 33 stay. A step that deletes adds no behaviour:
the rule is [old proofs and the fold](../../AGENTS.md#old-proofs-and-the-fold), and the decisions AE1 to AE18 with the owner's rulings are in
[investigation §15](../FOLD_INVESTIGATION.md#15-step-3-decisions-ae1-to-ae7-and-the-owners-rulings-2026-12-30). What was removed stays at tag
[`wires-1-33`](https://github.com/Copgunn/mutara/tree/wires-1-33).

## 2. What was removed

Counted against `origin/master` with `git diff --no-renames`; the file names are in the pull request and in Git.

| What | Count |
| --- | ---: |
| Policies (wires 23 to 32) | 10 |
| Session configurations (1 to 5) | 5 |
| Formats leaving master: `DSIM` 39 to 48 and `DSES` 1 to 5 | 10 and 5 |
| Fuzz target files deleted (84 before, 72 after) | 12 |
| Example files deleted | 7 |
| Tool files deleted (5 new ones added) | 18 |
| Named CI steps (156 before, 144 after: 39 names gone, 27 new; the same jobs under the same names) | 12 fewer |
| Files of expected bytes deleted whole (22 new ones added) | 74 |

The tag check (`git diff --no-renames --diff-filter=MT --name-only wires-1-33 HEAD -- tests/reference`) prints nothing.

| Test files by crate | Deleted whole | `#[test]` in them | New | `#[test]` in them |
| --- | ---: | ---: | ---: | ---: |
| `doom-sim` | 54 | 602 | 14 | 124 |
| `doom-game` | 36 | 190 | 18 | 75 |
| `doom-play` | 3 | 14 | 3 | 8 |
| `doom-render` | 1 | 7 | 1 | 3 |
| `doom-sound` | 2 | 15 | 2 | 15 |
| **All** | **96** | **828** | **38** | **225** |

`#[test]` is counted in the text, so a test made by a macro is not counted. Beside these, 16 existing test files are changed, and so is the list in one
test module inside `original_registry.rs` (the owner's ruling of 2026-12-31, [§15.7](../FOLD_INVESTIGATION.md#157-the-owners-rulings-of-2026-12-31)).

## 3. New homes of the removed comparisons

The inputs of the removed genuine-engine comparisons were kept and run under the vanilla profile, against goldens from the independent `DSIM` 49 encoder, never
from Rust output: the Episode 2 items, the Episode 1 mechanism WADs and items, the easiest skills with the retail finale, the `doom-play` session items and
their demo ends, the scripted and injected app sessions, and the synthetic sound-record items. The CI steps of [TESTING](../TESTING.md) run them. No job
was renamed or removed.

## 4. The real-map proof

**Method.** The same recordings, tools and local IWAD copies ran twice against the genuine engine: "before" on commit `18726870` (master's code under
`crates/`; its only changes are the job cap and the Episode 2 play-check target in `tools/local`), "after" on `ec2b885d` (the step's code). The units are the
Episode 1 and Episode 2 session matrices (a kind in a mode, each), the nine chains in both modes, and the hand recordings (an Episode 1 name without a mode
runs in both). A scratch driver, not committed, ran them at 12 jobs and recorded each run's fields and a SHA-256 over the genuine expectation's files.

**Result: 199 of 199 units pass before and after; 1,749 of 1,749 recordings equal, 0 different, 0 typed stops.** "Equal" is every field of each run's
record except the commit, the wall time and how inputs were obtained: tics, captures, frames, sound rows, end rows and the expectation's SHA-256.

| Batch | Units | Recordings | Tics, before = after | Captures | Different | Summed unit wall before / after (s) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Episode 1 matrix | 18 | 1,098 | 3,569,128 | 3,570,226 | 0 | 10,632 / 16,804 |
| Episode 2 matrix | 18 | 488 | 1,038,506 | 1,038,994 | 0 | 2,477 / 2,736 |
| Chains | 18 | 18 | 195,436 | 194,742 | 0 | 6,423 / 6,236 |
| Hand recordings, Episode 1 | 138 | 138 | 434,811 | 421,169 | 0 | 9,638 / 9,766 |
| Hand recordings, Episode 2 | 7 | 7 | 87,545 | 84,454 | 0 | 2,336 / 2,215 |
| **All** | **199** | **1,749** | **5,325,426** | **5,309,585** | **0** | |

- **Self-test.** Five units carry it, one per group: 8 `selftest pass` lines each, except the Episode 2 matrix unit with 7 (it has no masked frame, so no
  masked digest to change; its output says so).
- **Genuine side.** The before pass read no kept genuine output. The after pass ran it fresh for 1,696 recordings. The other 53 (one unit: Episode 1,
  skill 0, retail) read output the same after pass had stored before it was interrupted. The chain demos built by the before pass were reused, their digests compared.
- **The one field that differs, and why it is not behaviour** *(added 2026-12-31, at the owner's question)*. The first comparison of every field showed one
  field different on all 18 chains and nowhere else: `chain_demo`, which is `built` in the before pass and `kept` in the after pass. It is written by the
  tool (`tools/local/episode_session_real.py`, where it sets the chain runs up) and says where the chain's input demo came from: spliced in that run, or the
  file already in the work folder. The after pass was given the before pass's work folders, so it found the nine demos of each mode and reused them. The
  field beside it, `chain_demo_sha256`, the SHA-256 of that demo, is compared and is equal on all 18, so both passes replayed the same commands; tics,
  captures and the digest over the genuine expectation are equal too. The field describes an input's origin, as the commit and the wall time do, and no
  output of the Rust or the genuine side; the comparison leaves it out with them, and with it out 1,749 of 1,749 records are equal.
- **Split run.** The after pass ran 16 units on 2026-12-30 and 31; the machine was then shut down for maintenance (build output deleted, result files
  kept); the other 183 ran on 2026-12-31 (driver wall 5,339 s).
- **Memory.** Lowest available-memory samples: 10,820 MB before, 4,759 MB after; the 2 GB floor was not reached.
- **`ec2b885d` is not the pull request's head.** Checked 2026-12-31 with `git diff ec2b885d HEAD` at `0aad2ee9`: non-test source differs only in a comment
  (`doom-sim/src/snapshot.rs`) and one `#[cfg(test)] mod` line each in `doom-play/src/main.rs` and `doom-game/src/app/finale_melt.rs`;
  `tools/bench_advance.py`'s timing mode now exits with a message. Everything else is tests, docs and a fuzz target's comments.

## 5. Line coverage

`cargo llvm-cov` over the workspace tests that run without generated inputs (ignored tests are not counted), on production lines, 2026-12-30.

| Tree | Production lines covered | Tests passed / ignored |
| --- | --- | --- |
| Master's code (`18726870`) | 58,120 of 61,116 | 2,554 / 144 |
| After the deletion | 55,646 of 59,376 | 1,963 / 46 |
| After the tests that restore pins of kept code | 55,699 of 59,376 | 1,976 / 46 |

The last row still has 218 functions, in 58 files, with a line covered before and not after (850 lines). Tests added after it were not measured again.

## 6. The README's tic figures after step 3

By the owner's ruling ([§15.2](../FOLD_INVESTIGATION.md#152-the-owners-rulings-2026-12-30)) the headline counts what the code on master has proven; the
after pass of [§4](#4-the-real-map-proof) is that code's replay. The counting rule is the one of
[M7a session §8.2](M7A_SESSION.md#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18) and [fold step 2 §9](FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold).

| Part, from the after pass | Distinct | In all |
| --- | ---: | ---: |
| Episode 1: the 61 scripted recordings (`own`, one mode) | 196,833 | 196,833 |
| Episode 1: the 7 other kinds but `pause`, 7 x 196,833, less the `skill2` repeats (138,593, [step 2 §9](FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold)) | | 1,239,238 |
| Episode 1: the chains, 97,718 in one mode less the first legs that repeat a scripted run (47,942, [M6A §14.2](M6A.md#142-the-readmes-evidence-figures-summed-from-the-records), not checked again) | 49,776 | 49,776 |
| Episode 1: the 85 hand recordings, one mode (299,850; the registered finale one command short) | 299,850 | 299,850 |
| Episode 2: 28 recordings, `own`, one mode (59,047) | 59,047 | 59,047 |
| Episode 2: the other mode's `own` (59,047) and 7 kinds in both modes, 27 recordings (2 x 396,900) | | 852,847 |
| Episode 2: the 7 hand recordings | 87,545 | 87,545 |
| **Sum** | **693,051** | **2,785,136** |

- **Hand-played sessions:** 85 + 7 = 92 recordings, 299,850 + 87,545 = 387,395 tics. All are in the after pass, so those figures do not change.
- **Distinct, from 707,914** ([step 2 §9](FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold)): the after pass does not replay the four files not recorded
  as played by hand (7,875), the appended idle tics (4,800) or the first-built chain CH2 (2,864); wire 29's six hand recordings now count as session tics
  (+676). 707,914 - 7,875 - 4,800 - 2,864 + 676 = 693,051. With the 676 left out it is 692,375, still more than 690,000.
- **In all, from 4,572,375:** what leaves is Episode 1's first proof (547,359 distinct, which is step 2's 693,951 less Episode 2's 146,592, and 1,207,022 replayed, [wire 29 §8](WIRE29.md#8-real-maps-and-the-session))
  and `DEMO2` in the seven changed kinds at the simulation level, both modes (2 x 16,429, [M7a §8.2](M7A_SESSION.md#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18)).
  4,572,375 - 1,754,381 - 32,858 = 2,785,136.
- **`DEMO1`** is among the 61 (`E1M5_M5DEMO1`), and `DEMO2` among the 28, so the README's `DEMO1` sentence stands.

The README now says "more than 690,000", "more than 2,700,000", "92 hand-played sessions" and "over 380,000 tics".

## 7. Reviews

Each by a fresh reviewer agent that did not write the code: reviews 1 to 11.

- **Review 9** (the `doom-sim` deletion) ran its own before/after probe: 8,465,921 tics over all 23 kept policies, outputs byte for byte identical.
- **Review 11** (2026-12-31, commits `92d0ee41..4ee0a250`) found no production change. It found nine saved-session reader checks that a removed test had
  pinned and nothing pinned any more; `2dc9064f` adds tests for all nine, each shown to fail when its check is loosened. Its five documentation findings
  are fixed in `0aad2ee9`.

## 8. Measured times

The per-batch sums are in [§4](#4-the-real-map-proof). **They are not a benchmark**, and no run was spent measuring the machine: 12 units run at once, so a
summed time is not a wall clock, and 16 of the after units ran beside the mutation run, so the Episode 1 before and after times are not comparable.

## 9. Lines added

Against `origin/master`, new files counted whole and `tests/reference` not counted
(`git diff --no-renames --numstat origin/master HEAD -- . ':!tests/reference'`): **20323** with this record, of a ceiling of 23,000
([§15.6](../FOLD_INVESTIGATION.md#156-the-owners-rulings-of-2026-12-30-on-the-ceiling-the-mutation-run-and-two-points-on-existing-tests)).

## 10. Not run, and limits

- Mutation testing, the local gates, the demo-end items after the change and CI are recorded below when they are run.
- The `DSIM` 49 reader refuses four paused captures of the item MELTP and the last 45 of PLATS2; CI pins them as refused.
- The scripts of two [gallery](../GALLERY.md) animations left master in this step; the gallery links them at the tag.
- Nothing ran on Windows or macOS locally. The real-map proof is local only: nobody can repeat it without the same IWAD.
