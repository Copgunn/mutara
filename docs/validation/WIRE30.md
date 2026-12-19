# Wire 30 evidence record (Episode 2's line specials and movers)

**Pinned to tag `wires-1-33` (line added 2026-12-19).** This record was made under one or more of the policies 23 to 32, which the [fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile) removes from master. It describes the tree at that tag (commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`), and its commands run in a checkout of the tag.

Observed results of wire 30 (`PlayerMonstersEpisode2V1`, captures `DSIM` 46, context `PLAYER-MONSTERS-EPISODE2-1-v1`), recorded 2026-11-30 to
2026-12-01 (America/Los_Angeles) on branch `feat/m7a-wire30` and its working branch `wip/m7a-wire30-d1`, [draft PR #98](https://github.com/Copgunn/mutara/pull/98).
The rule and what is admitted are in [COMPATIBILITY](../COMPATIBILITY.md#wire-30-episode-2s-line-specials-and-movers), the format in
[STATE_FORMAT](../STATE_FORMAT.md#dsim-v46--wire-30-episode-2s-line-specials-and-movers), the C facts, the owner's rulings and the decisions J1 to J23
and the `gamemode` census in the [M7a note](../M7A_REFERENCE_INVESTIGATION.md), the commands in
[TESTING](../TESTING.md#wire-30-episode-2s-line-specials-against-the-genuine-engine) and the quirk rows in the [register](../QUIRKS.md). Exact review commits and CI
belong to GitHub. Only counts, pass/fail facts, digest prefixes and map names from the commercial IWAD appear here; nothing is said of any map's things or geometry.
Every genuine item is synthetic: our own maps and art, generated at check time and pinned by digest (`tests/reference/wire30_inputs.txt`).

**Where the figures come from.** Each figure says its command, head and work folder. The figures of sections 3, 4, 5 and 7 are from the run at head `7c7e666d`
(the head before this record was added; no simulation source changed after `b3444211`, section 10) in one fresh work folder, `~/scratch/m7a/stepW/work_final`,
on 2026-12-01. Figures of older heads are labelled with the head. Figures taken from the fact sheet of the building steps and not re-run are labelled "recorded".

**Tic convention (as in [WIRE29](WIRE29.md)).** A session tic is the 0-based index of a tic; a refusal at session tic N keeps the state after N tics. The genuine
dumps are indexed so that "the effect first shows in dump tic t" means the port must refuse session tic t. **Everything labelled Rust-only is Rust-only:** no genuine
engine ran it. No Episode 2 map loads at the end of this wire, which is expected (things are wire 31, monsters wire 32, the session pull request 5), so no real-map
replay was run for this record and none is quoted.

<p align="center"><img src="../media/wire30-crushb-side-by-side.svg" alt="The original engine and the Rust engine replay one synthetic crusher run side by side; every state matches" width="880"></p>

*One synthetic run in which a crusher comes down on the player and a Baron, tic by tic, original engine beside the Rust engine: every state matches.* The picture
shows state numbers, not the game's rendering, from item CRUSHB (§3); it is made by `tools/media/wire30_readme_recording.py` (`--check` regenerates it and compares).

## 1. What wire 30 is

Wire 29's simulation plus the 23 line specials Episode 2 uses that no earlier wire admitted (73, 74, 77 crushers and their stop line; 56 the crushing floor; 3 and 75 close
doors; 29 and 61 switch doors; 10, 21, 14, 87 plats and 89 their stop line; 19, 102, 37, 30, 58, 59 floors with texture heights; 13 and 104 lights; 24 the gun line; -1),
the three load rules of ruling K8, the game mode (registered or retail) as a simulation input with the switch list `P_InitSwitchList` builds, and sector specials 4 and 5
in the whole-engine harness. Ceilings are a real `SectorThinker::Ceiling` (ruling D1). `DSIM` 46 is `DSIM` 45 plus the plat, floor and ceiling fields,
`actors.game_mode` and `map.texture_heights`. The constructor is `Simulation::original_player_episode2_v1_level_at`; the reader `Diagnostic::decode_episode2_v1`. The typed
refusals are listed in [COMPATIBILITY](../COMPATIBILITY.md#wire-30-episode-2s-line-specials-and-movers).

## 2. Decisions and rulings

The owner's rulings are the table in the [note's Rulings](../M7A_REFERENCE_INVESTIGATION.md#rulings). **J1 to J23 are the choices taken without a ruling, for the owner's
sign-off** ([note](../M7A_REFERENCE_INVESTIGATION.md#wire-30-choices-taken-without-a-ruling-j1-to-j23)); this record does not repeat them. The owner signed them off on 2026-12-01 (the fourth rulings in the note); what those rulings changed and the
runs they asked for are in [§13](#13-after-the-owners-rulings-of-2026-12-01).

## 3. The genuine items against the Rust simulation

**Method.** `tools/reference/wire30_goldens.py` runs the Episode 2 genuine runner (`e2_build.driver_text`, read-only, with exact-once patches that add a side stream of the
occupied `activeceilings[i]` and `activeplats[i]` slots) on each item in the strict, overflow and address builds, projects the strict build's dumps through the independent
encoder `tools/reference/level_snapshot_wire30.py` (written from the C and the schema, never from Rust output) and compares with `tests/reference/wire30_state.txt`
(`DOOM-WIRE30-STATE-v1`: `I`, `C`, `V`, `U` and `T` rows, [STATE_FORMAT](../STATE_FORMAT.md#wire-30-golden-files)). The Rust side
(`crates/doom-sim/src/wire30_genuine_tests.rs`, release, `WIRE30_INPUTS`) builds each item's level with the wire 30 constructor, plays the demo and compares the DSIM46 digest
after every tic; it also reads every capture with the DSIM46 reader. No e2 or wire 29 tool, file or digest was edited.

**Counts at `7c7e666d`** (fresh work folder `~/scratch/m7a/stepW/work_final`):

- `python3 tools/reference/wire30_goldens.py --work ~/scratch/m7a/stepW/work_final --check --selftest` (a fresh work folder; the tool has no cache and rebuilds the genuine runner in every work folder): "wire30_state.txt matches (46 items, 6977 captures, 46 variant rows)"; the self-test passes (a light level of capture 61 of MINUS1 perturbed in memory: the digests changed at [61] only, so the harness can fail). 21 items are the e2 set, whose dump sets equal their `e2_genuine.txt` rows; 25 are new and ran in the strict, overflow and address builds with identical dump sets. Five `U` rows: RAISE30P in the overflow and address builds stops at p_floor.c:399 after 26 captures; BUTTON17 stops in all three builds at p_switch.c:189 (`I_Error`) after 53 captures. Six `T` rows (§3).
- Rust, release: `WIRE30_INPUTS=~/scratch/m7a/stepF/inputs cargo test -p doom-sim --release --locked wire30 -- --include-ignored`: 37 passed, 0 failed; "wire 30: 6473 captures compared", every one equal (an item that the port refuses is compared up to the refusal); the map fields of all 46 items equal the encoder's; 45 planted-fault catch lines (§4). The inputs in that folder are byte-identical to the ones the goldens run regenerated (`diff -rq` empty).
- Rust, Minimum Rust: `WIRE30_INPUTS=... cargo +1.85.0 test -p doom-sim --locked wire30 -- --include-ignored`: 37 passed, 0 failed.
- Rust, debug, whole crate: `cargo test -p doom-sim --locked`: 1,538 passed, 0 failed, 17 ignored (88 result lines), exit 0. All commands at `7c7e666d`; the machine was shared with a mutation run for part of the first one, so no duration is quoted.

| Item | What it shows | Rust ends |
| --- | --- | --- |
| MINUS1, MINUS1M | the -1 line swallows a use (no `sfx_noway`); in a monster's `spechit` and under a shot | whole |
| CLOSE3, CLOSE75, SW29 | close doors, a blocked one stays blocked, a DR use sends it up and it stays a thinker (Q-p_doors-177); switch doors 29 and 61 with the 61's button | whole |
| PLAT10, PLAT14, PERP87 | W1 10 crossed by an imp; 14 raises 32 and changes the flat; perpetual plats, 89 stops every type, 87 restarts | whole |
| LOWER19, RAISE30, LAC37, RAISE58 | floors 19, 30 (texture 0 counted), 37 (a second secret), 58 and 59 (copy) | whole |
| CRUSH73, CRUSH77, STOP74, CRUSH56, DRCRUSH, DRCRUSHU | crushers, the stop line, the crushing floor's double hit, a door use writing -1 then 1 into a ceiling's speed | whole |
| LIGHT13, GUN24, GUN24B, SECT45 | lights 13 and 104; the gun line 24 (two lines, one blast: both spent, one mover, two switch sounds); sector specials 4 and 5 | whole |
| LACEARLY | 37 with no model sector (the search ends early) | refused at session tic 89, `NoModel`; capture 89 equals the genuine one |
| LACFAR | 37 reading a foreign sector's lines past its own | whole |
| RAISE30Z, RAISE30P | 30 with no two-sided line: floor -16 followed; floor 16 overflows | whole; refused at tic 25, `Arithmetic` |
| D2EQ, D2NEP, D2NEU, D2BLUE, D2BLUER | ruling D2: a 30 and a switch pressed before it; the mode changes the destination (registered 64, retail 72) | D2EQ and D2BLUER whole; D2NEP, D2NEU and D2BLUE refused at tic 24, `SwitchTexture` |
| SWBLUE, SWBLUER, SWE2, SWE2R, SW63, SW63R | an Episode 2 switch texture in registered and in retail (S1 103, SR 61 with its button, S1 102, SR 63, S1 11) | whole |
| CRUSHB | a player crushed to death: the lethal blood crosses lines; a Baron damaged outside the crusher's sector; the bottom step hits twice | whole |
| FLAGS, BUTTONS, BUTTON17, LANDC, LANDM | K8: every line with 0xfe00 ORed in; ten buttons from one bullet, slots reused; the 17th button stops the original; a teleport landing in a closed sector, player and monster | whole; BUTTON17 refused at session tic 52, `MoverCount` |
| P14B, P14S, P14R | a blocked S1 14 plat: the read of `low` (J13); parked first by a WR 89 (never read); restarted by a WR 87 | P14B refused at tic 47 and P14R at tic 76, `PlatBlocked`; P14S whole |

What the genuine engine showed for the items that carry a number (strict build): LACEARLY floor 64 to 0 from tic 25, special 0; LACFAR the flat and special of a non-neighbour at tic 25; RAISE30Z rises a unit a tic; RAISE30P wraps to about -32,752 units in the strict build while the overflow and address builds stop at p_floor.c:399 after 26 captures; D2EQ 72, D2NEP 64, D2NEU 72; SWBLUE tic 2 picture 47 to 48 with `sfx_swtchn`, SWBLUER cleared, picture unchanged, no sound; SWE2 button slot 0 for 35 tics and the S1 102 at tic 28 playing at slot 0's sector; GUN24B two lines cleared at tic 49; CRUSHB the lethal blood used a W1 10 and lowered an 88 lift, a Baron 1000 to 760 by tic 164, the bottom step at tics 80 and 164 hit the player and the Baron twice; BUTTON17 `P_StartButton: no button slots left!` in all three builds after 53 captures; P14B the blocked step at session tic 46 and the read at 47, the plat then sinks to height 0 and its count runs below zero; LANDC and LANDM z stays at 0 and every move fails.

**Refusal tics pinned from the genuine dumps** (review finding 3): each expected refusal tic of the Rust test is a `T` row (the first dump showing the effect) or the last capture of a `U` row; the `T` rows are LACEARLY 89, D2NEP, D2NEU and D2BLUE 24, P14B 47 and P14R 76, and the test `every_expected_refusal_tic_is_pinned_by_the_genuine_dumps` was seen failing with LACEARLY at 88 (a scratch edit, restored).

## 4. The planted faults

Each variant is a one-line change of a genuine source line (a build per variant, `NEW_VARIANTS` in `wire30_goldens.py` for the wire 30 set); a `V` row records the first DSIM46 capture at which it differs from the genuine run. Each has a Rust fault (compiled only under `cfg(test)`, ruling D7) and a test proving that a port that behaved like the variant is caught at that capture. Designed exceptions: `swbot` (caught one past the refusal tic, asserted, no Rust fault) and `lacbound` on LACFAR (the faulty port refuses at capture 25 where the genuine run went on).

Counts at `7c7e666d`: 46 `V` rows (the same command as §3); the Rust tests print 45 catch lines, one per variant and item except `swbot`, which has no Rust fault, and each is at the capture below.

| Variant (first differing capture) | Item |
| --- | --- |
| `minus1` 30; `close3` 62; `close75` 51; `sw29` 29; `plat10` 231; `plat14` 3; `perpdraw` 25; `stopany` 56; `lower19` 26; `tex0` 26; `lacbreak` 26; `copy59` 41 | the first items |
| `slow73` 98; `fast77` 62; `stop74` 186; `crush56` 145; `drpun` 39; `slime5` 33; `lights104` 41; `gun24` 25 | CRUSH73, CRUSH77, STOP74, CRUSH56, DRCRUSH, SECT45, LIGHT13, GUN24 |
| `lacbound` 26 (LACEARLY; refused at 25 on LACFAR); `maxint30` 26; `side1` 25; `swbot` 25 on D2NEP | the floor items |
| `swmode` 3 on SWBLUE, SWBLUER, SWE2, SWE2R, D2BLUE, D2BLUER; `swmode63` 3 on SW63, SW63R | the game-mode items |
| `spechit1` 74 (MINUS1M); `gun24` 50 (GUN24B); `bloodx` 147, `ownsec` 41, `undo77` 81 (CRUSHB) | the line, gun and blood items |
| `flag9` 31 (FLAGS); `slot1` 25 (BUTTONS); `landfit` 33 (LANDC) and 101 (LANDM) | the K8 items |
| `plat14up` 47 (P14B, P14S, P14R); `upabs` 97 (DRCRUSHU) | the review-fix items |

## 5. The load rules and the load probe

Wire 30's load (`Rules::Episode2Lines`): wire 26/29's rules plus the 23 specials admitted in the families; K8 (i) flag bits 9 to 15 ignored; K8 (ii) no count of reusable switch
lines; K8 (iii) a landing exempt from the spawn fit with `floor <= ceiling` kept (J9); rule 9 refuses no switch texture (J5); rule 3 skipped for the new floors (J4). Wires 23 to
29 still refuse FLAGS, BUTTONS, LANDC and LANDM (test `wire_29_still_refuses_the_three_load_rule_maps`).

**The load probe on the nine maps** (local only; the owner's IWAD from a scratch copy; counts and refusal names only). At `7c7e666d`, with the committed example (`cargo +1.85.0 build --release -p doom-sim --example episode2_wire30_admission`, then `episode2_wire30_admission --wad IWAD --episode 2` on a scratch copy of the four-episode IWAD): 90 pairs (nine maps, skills 0 to 4, registered and retail), 0 load and 90 are refused first by `UnsupportedType(n)` (inside `Setup(MapSpawn(..))`), none by a wire 30 rule; the output is identical to the one recorded at `73be0c63` (the `diff` is empty). The `K` lines give E2M7 249 lines with flag bits 9 to 15 and the reusable switch lines E2M1 1, E2M4 9, E2M5 34, E2M6 1, the others 0. The table is the recorded private probe described under it.

| Map | First refusal, both modes, skills 0 to 4 | Types dropped (wires 31 and 32) | Loads with them dropped | Wire 30 refusals left |
| --- | --- | ---: | --- | ---: |
| E2M1 | `Setup(MapSpawn(UnsupportedType(2004)))` | 3 | 10 of 10 | 0 |
| E2M2 | `UnsupportedType(17)` | 4 | 10 of 10 | 0 |
| E2M3 | `UnsupportedType(2004)` | 6 to 8 by skill | 10 of 10 | 0 |
| E2M4 | `UnsupportedType(3005)` (skills 0 to 2), `(33)` (3, 4) | 12 | 10 of 10 | 0 |
| E2M5 | `UnsupportedType(3005)` (0 to 2), `(3006)` (3, 4) | 20 | 10 of 10 | 0 |
| E2M6 | `UnsupportedType(2023)` (0, 1), `(3005)` (2 to 4) | 17 to 19 | 10 of 10 | 0 |
| E2M7 | `UnsupportedType(3005)` | 16 | 10 of 10 | 0 |
| E2M8 | `UnsupportedType(16)` | 1 to 2 | 10 of 10 | 0 |
| E2M9 | `UnsupportedType(3005)` | 6 | 10 of 10 | 0 |

Recorded at `73be0c63` (step F, a private scratch patch that drops, map by map, every thing type the load refuses with `UnsupportedType(n)` from an in-memory copy of the THINGS and retries; never committed, not re-run; controls: probe off reproduced the 90 first refusals exactly, Episode 1 under wire 30 loaded 90 of 90): line and sector special admission passes on all nine; E2M7 has 249 lines with flag bits 9 to 15, now admitted; reusable switch lines (46, 61, 62, 63, 70) E2M1 1, E2M4 9, E2M5 34, E2M6 1, no longer a load rule; E2M1's two landings do not fit and are exempt; `MoverNeighbor`, `SelfReferencingDoor`, `MoverBlockBox` and the plat count refuse nothing; the rule 3 exemption for the new floors is used by 0 sectors; plats counted by rule 5 at most 5 (E2M4), plat-family sectors at most 15 (E2M2); sectors in two families E2M2 2, E2M5 3; ruling D2 on E2M2's one 30 line (3 tagged sectors) finds a destination for all 3 in both modes; `UnknownTexture` 0. **Finding of the probe, fixed in the same step:** rule 9 refused an S1 11 or SR 63 line with only an Episode 2 switch texture on E2M1, E2M4 and E2M5 (J5); fix `d8dceecc`, genuine SW63 and SW63R.

## 6. The game mode: registered and retail

The items SWBLUE and SWBLUER, SWE2 and SWE2R, D2BLUE and D2BLUER, SW63 and SW63R are each a registered and a retail run. In retail an Episode 2 switch texture works (the door opens, the floor lowers, an S1 line is cleared) but the picture does not change, no switch sound plays and an SR line starts no button; in registered the picture flips (47 to 48), `sfx_swtchn` plays and an SR 61 holds button slot 0 for 35 tics and flips back with a click at tic 36; under a floor 30 the mode changes the destination (D2BLUE 64, D2BLUER 72). `swmode` (p_switch.c:115, `registered` to `retail`) differs at DSIM46 capture 3 on all eight items. The `gamemode` census is in the [note](../M7A_REFERENCE_INVESTIGATION.md#the-gamemode-census-ruling-r3).

## 7. Fuzzing and sanitizers

One new target, `wire30_dsim46` (`Diagnostic::decode_episode2_v1` on arbitrary bytes; an accepted capture is version 46 and the DSIM45 reader refuses it), and the seed tool `tools/reference/wire30_fuzz_seeds.py OUT_DIR WORK_DIR` (the independent encoder's first, middle and last capture of each item; synthetic only; not committed). The workspace forbids `unsafe`, so the AddressSanitizer run covers only the reader.

**The campaigns on the final code, at `5201976d`** (the owner's ruling of 2026-12-01; 2026-12-01 20:54 to 21:17 PST, from a worktree of that commit under `~/scratch/m7a/final` on the Linux disk; cargo-fuzz 0.13.2, `cargo 1.101.0-nightly (31d3246e0 2026-10-27)`; no source file differs between `5201976d` and the final head, whose later commits are documents). Seeds: `wire30_fuzz_seeds.py` wrote 46 items, 138 seeds, exit 0; each campaign's corpus started as a copy of them. Options for both: `-max_total_time=601 -max_len=131072 -seed=1 -timeout=20 -rss_limit_mb=2048`.

| Run | Sanitizer | Runs | Result |
| --- | --- | ---: | --- |
| Seed replay (`-runs=0`) | AddressSanitizer, leak detection on | 139 | exit 0; cov 2022, ft 3919; no crash |
| Campaign 1, coverage-guided | none (`--sanitizer none`) | 13,132,345 in 602 s | exit 0; cov 1970, ft 4019; corpus 935 entries; no crash, no artifact file |
| Campaign 2 | AddressSanitizer, leak detection on (`ASAN_OPTIONS` and `LSAN_OPTIONS` unset) | 4,093,972 in 602 s | exit 0; cov 2792, ft 6157; corpus 879 entries; no crash, no leak report, no artifact file |

Findings: none. Limits: one campaign of 601 s per mode with one seed; the planted-leak check of the leak detection was made at `a8aa44a3` (below) and not repeated; the workspace forbids `unsafe`, so the sanitizer covers only the reader.

**At `7c7e666d`** (after the reader tightening; cargo-fuzz 0.13.2, `cargo 1.101.0-nightly (31d3246e0 2026-10-27)`): `python3 tools/reference/wire30_fuzz_seeds.py ~/scratch/m7a/stepW/seeds ~/scratch/m7a/stepW/work_final` wrote 46 items, 138 seeds, exit 0; `cargo +nightly fuzz build --sanitizer address wire30_dsim46` exit 0; seed replay `cargo +nightly fuzz run wire30_dsim46 SEEDS --sanitizer address -- -runs=0 -max_len=131072` (leak detection on, `ASAN_OPTIONS` and `LSAN_OPTIONS` unset): "Done 139 runs" (the 138 seeds and the empty input), cov 2022, ft 3919, exit 0, no crash. A seed replay is not a campaign. An earlier scratch decode of the 138 seeds (step R) found all 138 accepted by the reader.

**Recorded at `a8aa44a3`** (step H, before the reader was tightened; 126 seeds of the then 42 items, cargo-fuzz nightly, `-max_len=131072`): seed replay with ASan and leak detection on, 126 files, exit 0; campaign 1, coverage-guided, no sanitizer, 601 s, `-seed=1 -timeout=20 -rss_limit_mb=2048`, 14,088,515 runs in 602 s, no crash or artifact; campaign 2, AddressSanitizer, same options, leak detection on, 4,384,461 runs in 602 s, no crash, leak report or artifact; a planted leak (`std::mem::forget` after acceptance, in a scratch copy) made the seed replay exit 77 with a leak report, and with `ASAN_OPTIONS=detect_leaks=0` exit 0, so the leak detection was shown able to fail. When this record was first written no campaign had run after the reader tightening (review finding 4); both were run again at `5201976d` (the table above). Findings of the campaigns: none.

## 8. Mutation testing

**Method.** cargo-mutants 27.1.0 with cargo-nextest 0.9.151 on `git diff 6cab0a3f a8aa44a3 -- crates/doom-sim` (the wire 30 diff: **721 mutants**) in a worktree on the Linux disk, `--in-place`, no `-j`,
`CARGO_PROFILE_DEV_DEBUG=0`, `--timeout 400 --build-timeout 900`. Owner's requirements: the table accounts for all 721; each survivor by `file:line` with the new test that kills it (re-run: caught) or the specific reason it is equivalent; a survivor expected to be closed by a review fix is listed separately with the closing commit; survivors in `mover_rules.rs` and `diagnostic.rs` are killed by a rejecting case (see §8.2; the owner's ruling of 2026-12-01 replaced that rule by "a test in the direction that tells the mutant apart"). The per-mutant record is kept outside the repository (`~/scratch/m7a/stepI/ALL_RESULTS_FINAL.tsv`, one row per mutant; the survivors are in full below).

**Accounting of all 721** (the earlier reports' "22 unviable, 707 accounted" were a misreading: unviable is 14 + 22):

| Pass | Judged by | Mutants | Caught | Missed | Unviable | Timeout |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | run 2 judged 309 by the full library tests and was stopped for speed; run 3 judged the other 412 and run 2's 45 misses by the wire 30 tests alone (`-E 'test(/wire30\|episode2\|wire_30/)'`) | 721 | 542 | 143 | 36 | 0 |
| 2 | the 143 misses against the full library tests incl. the ignored genuine comparisons (`-- --lib --run-ignored all`) | 143 | 39 | 104 | 0 | 0 |
| CI's judging set | the 104 against `--test-package doom-sim --test-package doom-game` at opt-level 1, as `.github/workflows/mutants.yml` (here `--test-threads=6` where CI uses 2) | 104 | 16 | **88** | 0 | 0 |

The 88 real survivors were then judged: **27** killed by a rejecting case, **24** by an accepting or value row, **13** by a state or value assertion, **11** equivalent, **13** closed by review fix 4. Re-run V1 (at `3cd385e2`, the 104 plus one `delete field` mutant of `Kinds::neighbourless` that cargo-mutants 27.1.0 always re-selects whatever the filter, counted once, against only the four new test modules): 69 caught, 36 missed; the 36 are the 13 fix-4 rows, the 11 equivalents and 12 of the 16 mutants CI's set already catches (no test owed). Every one of the 64 rows of §8.1 to §8.3 was caught on that re-run (checked in the per-mutant record).

**Mutation of the review-fix diff** (run R1, `git diff 3cd385e2 b3444211` of the source files, 54 mutants, the full library tests incl. ignored): 49 caught, 3 unviable (`ceilings.rs:242:5`, `movers.rs:1259:5` twice), 2 missed, 0 timeout. The 2 missed are `diagnostic.rs:2077:48` `/` to `%` and `/` to `*` in `validate_wire30`: `reserve(textures.len() / 10)` only sets the starting capacity of the table (`reserve` is `try_reserve_exact`, diagnostic.rs:130-135; `extend` fills it either way), so every reader result is the same unless the allocation itself fails. They were judged again with CI's set (run R2, two mutants, `--test-package doom-sim --test-package doom-game`): 0 caught, 2 missed. **Equivalent in result, with that caveat**: they are not covered by a test, and none is owed. The owner accepted these two capacity mutants as recorded (2026-12-01). All 13 ceiling and slot mutants of §8.5 were caught in R1.

**Time per mutant** (seconds, means from each run's `outcomes.json`). Only the machine states recorded by the orchestrator are stated; "shared" means other jobs ran, or no record says otherwise.

| Run | Tests | Mutants | Build, mean | Test, mean | Machine |
| --- | --- | ---: | ---: | ---: | --- |
| pass 1, filtered (out2) | the wire 30 tests | 457 (435 tested) | 15.3 | 4.4 | not recorded; treat as shared |
| pass 2, outB | full library | 26 | 14.7 | 85.3 | alone (orchestrator's note) |
| pass 2, outB2 | full library | 45 | 15.0 | 64.6 | alone (orchestrator's note) |
| pass 2, outB3 | full library | 57 | 24.0 | 115.2 | beside another mutation run |
| CI's set, outC1 | doom-sim + doom-game | 71 | 38.0 | 288.6 | two runs at once |
| CI's set, outC2 | doom-sim + doom-game | 37 | 30.2 | 308.1 | two runs at once |
| survivor re-run V1 | the four new test modules | 105 | 17.6 | 0.4 | beside other jobs |
| review-fix diff R1 | full library | 54 (51 tested) | 15.2 | 71.0 | beside the documents work for part of it |

A caught mutant stops at its first failing test, so the mean test time is below a full run; a survivor runs the whole suite. The tests that kill the survivors are in `mover_rules_wire30_tests.rs`, `wire30_reader_rejections_tests.rs`, `ceilings_mutant_tests.rs`, `episode2_service_tests.rs` (step S, commit order rebuilt, see §12) and `wire30_reader_ceilings_tests.rs` (review fix 4); their expected values are the genuine runs' or written rules, never Rust output.

### Survivors, row by row (88)

#### 8.1 Killed by a rejecting case (27)

| File:line:col | Mutation | Killing test or reason | Re-run |
| --- | --- | --- | --- |
| diagnostic.rs:1709:22 | replace match guard self.lines with true in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_ceiling_record_is_refused_outside_dsim46 | caught |
| diagnostic.rs:1693:41 | replace && with \|\| in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_down_wait_up_stay_plat_with_low_above_high_is_refused | caught |
| diagnostic.rs:1693:82 | replace == with != in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_down_wait_up_stay_plat_with_low_above_high_is_refused | caught |
| diagnostic.rs:1776:36 | replace && with \|\| in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_sector_special_outside_the_maps_is_refused | caught |
| diagnostic.rs:1776:73 | replace == with != in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_sector_special_outside_the_maps_is_refused | caught |
| diagnostic.rs:1817:21 | replace && with \|\| in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_repeatable_switch_that_reads_as_cleared_is_refused | caught |
| diagnostic.rs:1855:36 | replace && with \|\| in Diagnostic<'a>::validate_movers | wire30_reader_rejections_tests.rs::a_button_on_a_line_with_no_switch_special_is_refused | caught |
| diagnostic.rs:2027:17 | delete match arm 7 in Diagnostic<'a>::validate_wire30 | wire30_reader_rejections_tests.rs::a_floor_record_crushes_only_for_raise_floor_crush | caught |
| diagnostic.rs:2601:61 | replace && with \|\| in Diagnostic<'a>::validate_mover_event | wire30_reader_rejections_tests.rs::a_mover_created_event_names_a_kind_of_its_wire | caught |
| lines.rs:154:5 | replace admitted -> bool with true | mover_rules_wire30_tests.rs::unadmitted_specials_are_refused_and_wire_29_refuses_the_new_ones | caught |
| line_triggers.rs:189:9 | replace \|\| with && in cross | episode2_service_tests.rs::cross_refuses_97_and_a_players_87 | caught |
| line_triggers.rs:189:74 | replace == with != in cross | episode2_service_tests.rs::cross_refuses_97_and_a_players_87 | caught |
| mover_rules.rs:113:75 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:113:54 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:113:39 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:120:17 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:557:41 | replace match guard lines with false in validate_movers_with | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:567:65 | replace match guard lines with false in validate_movers_with | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:584:62 | replace match guard lines with false in validate_movers_with | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:559:32 | replace == with != in validate_movers_with | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:574:25 | delete match arm 3 \| 75 in validate_movers_with | mover_rules_wire30_tests.rs::a_self_referencing_wire_30_door_is_refused_and_other_targets_are_not | caught |
| mover_rules.rs:575:25 | delete match arm 29 in validate_movers_with | mover_rules_wire30_tests.rs::a_self_referencing_wire_30_door_is_refused_and_other_targets_are_not | caught |
| mover_rules.rs:576:25 | delete match arm 61 in validate_movers_with | mover_rules_wire30_tests.rs::a_self_referencing_wire_30_door_is_refused_and_other_targets_are_not | caught |
| mover_rules.rs:589:25 | delete match arm 24 in validate_movers_with | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| movers.rs:690:48 | replace match guard wire30 with true in Starter<'_, M>::door_on_ceiling | episode2_service_tests.rs::a_door_use_on_a_ceiling_follows_p_doors_416 | caught |
| movers.rs:691:38 | delete - in Starter<'_, M>::door_on_ceiling | episode2_service_tests.rs::a_door_use_on_a_ceiling_follows_p_doors_416 | caught |
| movers.rs:817:43 | replace match guard self.world.episode2_lines with true in Starter<'_, M>::do_floor | episode2_service_tests.rs::raise_floor_crush_is_refused_outside_wire_30 | caught |

#### 8.2 Killed by an accepting or value row (24), approved by the owner

The owner's rule asked for a rejecting case for a `mover_rules.rs` or `diagnostic.rs` survivor. These 24 mutants only make a rule stricter or change a value, so no input the rule must refuse tells them from the original: the test that kills each admits an input (or checks a value) that the mutant gets wrong, and is paired with the nearest rejecting case that already exists. **Ruling (owner, 2026-12-01): approved.** A mutant that makes a rule stricter or changes a value is killed by an input that must be accepted, or by the value; the rule is now "a test in the direction that tells the mutant apart".

| File:line:col | Mutation | Killing test or reason | Re-run |
| --- | --- | --- | --- |
| player_map_scale.rs:687:64 | replace \| with ^ in validate_diagonal_geometry_with | mover_rules_wire30_tests.rs::the_inert_flag_bits_are_admitted_beside_the_known_ones | caught |
| mover_rules.rs:101:13 | delete field lower from struct Self expression in Kinds::neighbourless | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:102:13 | delete field lac from struct Self expression in Kinds::neighbourless | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor | caught |
| mover_rules.rs:122:17 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor (family Floor) | caught |
| mover_rules.rs:121:17 | replace \|\| with && in Kinds::families | mover_rules_wire30_tests.rs::a_lone_mover_needs_a_neighbour_unless_it_is_a_step_6_floor (family Floor) | caught |
| mover_rules.rs:577:25 | delete match arm 10 \| 21 in validate_movers_with | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:578:25 | delete match arm 14 in validate_movers_with | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:588:25 | delete match arm 19 \| 102 in validate_movers_with | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:590:25 | delete match arm 37 in validate_movers_with | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:865:26 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:872:24 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:882:53 | replace + with - in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:882:53 | replace + with * in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:882:66 | replace + with - in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:882:66 | replace + with * in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:890:31 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:911:47 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:911:35 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::wire_30_kinds_widen_the_reachable_heights_beside_other_movers | caught |
| mover_rules.rs:963:32 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:974:13 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:973:13 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:972:13 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:971:13 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |
| mover_rules.rs:970:13 | replace \|\| with && in reachable | mover_rules_wire30_tests.rs::each_wire_30_kind_has_its_family_reach_and_delta | caught |

#### 8.3 Killed by a state or value assertion (13), not a load rule or the reader

| File:line:col | Mutation | Killing test or reason | Re-run |
| --- | --- | --- | --- |
| ceilings.rs:78:48 | replace match guard ceiling with true in table | ceilings_mutant_tests.rs::the_ceiling_table_and_the_plat_table_never_share_an_entry | caught |
| ceilings.rs:79:45 | replace match guard !ceiling with true in table | ceilings_mutant_tests.rs::the_ceiling_table_and_the_plat_table_never_share_an_entry | caught |
| ceilings.rs:131:37 | replace && with \|\| in Starter<'_, M>::do_ceiling | ceilings_mutant_tests.rs::a_crusher_line_restarts_only_stopped_ceilings_of_its_tag | caught |
| ceilings.rs:184:33 | replace && with \|\| in Starter<'_, M>::ceiling_crush_stop | ceilings_mutant_tests.rs::a_stop_line_stops_only_running_ceilings_of_its_tag | caught |
| ceilings.rs:222:33 | replace && with \|\| in Starter<'_, M>::activate_in_stasis_plats | ceilings_mutant_tests.rs::the_restart_resumes_only_parked_plats_of_its_tag | caught |
| episode2_movers.rs:47:32 | delete ! in Starter<'_, M>::do_close_door | episode2_service_tests.rs::a_close_door_line_reports_whether_it_created_a_door | caught |
| episode2_movers.rs:50:19 | replace != with == in Starter<'_, M>::do_close_door | episode2_service_tests.rs::a_close_door_line_reports_whether_it_created_a_door | caught |
| episode2_movers.rs:133:70 | replace > with >= in Starter<'_, M>::do_plat_wire30 | episode2_service_tests.rs::the_thirtieth_plat_starts_and_the_thirty_first_is_refused | caught |
| teleport.rs:307:58 | replace < with <= in find_landing | episode2_service_tests.rs::the_landfit_fault_skips_a_landing_only_below_height_16 | caught |
| teleport.rs:307:37 | replace - with + in find_landing | episode2_service_tests.rs::the_landfit_fault_skips_a_landing_only_below_height_16 | caught |
| multisector.rs:445:35 | replace & with \| in check_move_from_things | episode2_service_tests.rs::the_flag_9_fault_changes_nothing_without_a_flag_9_line | caught |
| multisector.rs:445:35 | replace & with ^ in check_move_from_things | episode2_service_tests.rs::the_flag_9_fault_changes_nothing_without_a_flag_9_line | caught |
| planes.rs:410:48 | replace + with * in PlaneHost<'_, 'b>::crush | episode2_service_tests.rs::a_crush_with_no_free_actor_slot_refuses_the_tic | caught |

#### 8.4 Equivalent (11)

Each reason is read from the source (not run); no test can tell these from the original. The owner accepted the 11 as recorded (2026-12-01).

| File:line:col | Mutation | Killing test or reason | Re-run |
| --- | --- | --- | --- |
| player_map_scale.rs:687:50 | replace \| with ^ in validate_diagonal_geometry_with | player_map_scale.rs:67-68,687: `HEIGHTS_LINE_FLAGS \| ML_TWOSIDED` are constants with disjoint bits (1\|2\|8\|16\|32\|64\|128\|256 and 4), so `\|` and `^` give the same value for every input | missed |
| episode2_movers.rs:176:27 | replace > with >= in Starter<'_, M>::lights_wire30 | inside the test-only lights104 branch (episode2_movers.rs:175-181): the changed operator differs only when light == min, where the assignment `min = light` is the identity, so the result is the same for every input | missed |
| episode2_movers.rs:178:27 | replace < with <= in Starter<'_, M>::lights_wire30 | inside the test-only lights104 branch (episode2_movers.rs:175-181): the changed operator differs only when light == min, where the assignment `min = light` is the identity, so the result is the same for every input | missed |
| line_triggers.rs:69:37 | replace < with <= in spechit | line_triggers.rs:69: `special == 0 \|\| (special < 0 && planted)`: `<=` differs from `<` only at special == 0, which the left disjunct has already taken, so the condition is the same for every input | missed |
| use_lines.rs:490:38 | replace < with <= in use_lines | use_lines.rs:489-490: `special == 0 \|\| (special < 0 && planted)`: `<=` differs from `<` only at special == 0, already taken by the left disjunct, so the condition is the same for every input | missed |
| mover_rules.rs:568:28 | replace == with != in validate_movers_with | mover_rules.rs:567-570,689: `switches` is read only at 689 as `switches > MAX_BUTTONS && !lines`, and this arm runs only when `lines` (guard at 567), so the counter never matters here | missed |
| mover_rules.rs:569:30 | replace += with *= in validate_movers_with | mover_rules.rs:567-570,689: `switches` is read only at 689 as `switches > MAX_BUTTONS && !lines`, and this arm runs only when `lines` (guard at 567), so the counter never matters here | missed |
| mover_rules.rs:882:25 | replace \|= with &= in reachable | mover_rules.rs:505-514,702,943-950: this block's kind is set only by an arm guarded by `lines`, so saturate is true (lines implies episode1, passed as saturate at 702) and `changed` is reassigned at 947 before it is read; `&=` still evaluates widen, so the value of `changed` here is discarded for every input | missed |
| mover_rules.rs:895:25 | replace \|= with &= in reachable | mover_rules.rs:505-514,702,943-950: this block's kind is set only by an arm guarded by `lines`, so saturate is true (lines implies episode1, passed as saturate at 702) and `changed` is reassigned at 947 before it is read; `&=` still evaluates widen, so the value of `changed` here is discarded for every input | missed |
| mover_rules.rs:902:25 | replace \|= with &= in reachable | mover_rules.rs:505-514,702,943-950: this block's kind is set only by an arm guarded by `lines`, so saturate is true (lines implies episode1, passed as saturate at 702) and `changed` is reassigned at 947 before it is read; `&=` still evaluates widen, so the value of `changed` here is discarded for every input | missed |
| mover_rules.rs:909:25 | replace \|= with &= in reachable | mover_rules.rs:505-514,702,943-950: this block's kind is set only by an arm guarded by `lines`, so saturate is true (lines implies episode1, passed as saturate at 702) and `changed` is reassigned at 947 before it is read; `&=` still evaluates widen, so the value of `changed` here is discarded for every input | missed |

#### 8.5 Closed by review fix 4 (13)

The fix is `b728dc6e` and the tests `2879074d` (`wire30_reader_ceilings_tests.rs`); these rows were open until re-run at the fixed head, where all 13 were caught (run R1, `b3444211`, line numbers there).

| File:line:col | Mutation | Killing test or reason | Re-run |
| --- | --- | --- | --- |
| diagnostic.rs:2015:31 | replace match guard !*used with true in Diagnostic<'a>::validate_wire30 | a_shared_slot_and_a_slotless_plat_are_refused (shared ceiling slot) | caught at b3444211 (R1) |
| diagnostic.rs:2019:27 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_shared_slot_and_a_slotless_plat_are_refused; a_ceiling_record_the_c_cannot_hold_is_refused (plat slot 255; ceiling slot 30) | caught at b3444211 (R1) |
| diagnostic.rs:2019:35 | replace == with != in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused; a_slotless_ceiling_is_read_only_beside_thirty_held_and_never_stopped | caught at b3444211 (R1) |
| diagnostic.rs:2028:17 | delete match arm 9 in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (any ceiling row) | caught at b3444211 (R1) |
| diagnostic.rs:2039:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2038:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2037:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2036:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2035:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2034:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2033:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2032:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |
| diagnostic.rs:2031:25 | replace && with \|\| in Diagnostic<'a>::validate_wire30 | a_ceiling_record_the_c_cannot_hold_is_refused (ceiling slot 30: only the last operand false) | caught at b3444211 (R1) |

## 9. The independent review

A fresh reviewer that wrote none of the code read `git diff 6cab0a3f 1ca0a062` against linuxdoom-1.10 on 2026-11-30 without the authors' notes (no cargo command run by it). Verdict: no blocker, no silent divergence found in the traced behaviours; five small findings, four notes, three questions; 138 distinct citations checked. It did not check any genuine-engine run, `reachable()` and `delta` for the new kinds in depth, `validate_lights` and the sector-special admission, the link order of things spawned during `P_ChangeSector`, the frozen e2 driver's dump rows, `doom-play`, the example, the fuzz target or documents beyond the note's diff. The fixes were made by a separate step on `3cd385e2` (commits `22ee9e92` to `b3444211`); their dispositions:

| # | Finding, note or question | Disposition |
| --- | --- | --- |
| 1 | a blocked S1 14 plat refused the tic before the undefined read of `low` | fixed: `5720fef0` refuses at the first down step (`PlatBlocked`, the read); genuine P14B, P14S, P14R (`dabf8309`); variant `plat14up` and its Rust fault (`3f0a6497`); decisions J13, J14 |
| 2 | wrong or off-by-one C citations in `level_snapshot_wire30.py`, `movers.rs`, `wire30_goldens.py`, `wire30_wad.py`, `lines.rs`, `wire30_genuine_tests.rs`, `spawning.rs`, `ceilings.rs` | corrected in `22ee9e92`, each verified in the source; the one in `use_lines.rs`, a comment in a file on master, was left until the owner ruled and corrected in `69432b1d` (J23, §10) |
| 3 | four expected refusal tics not pinned by genuine data | `T` rows and a test, `65f3ddd2` (§3) |
| 4 | the DSIM46 reader accepted states the C cannot produce | tightened in `b728dc6e` (five refusals, [STATE_FORMAT](../STATE_FORMAT.md#dsim-v46--wire-30-episode-2s-line-specials-and-movers)); rejecting tests `2879074d` (§8.5); decision J19 |
| 5 | `map.texture_heights` never compared with the encoder | the `I` row's map digest is compared with the port's capture 0, all items, `8cf44d85` |
| 6 | edits that only add `\| SectorThinker::Ceiling(_)` to existing files | listed in §10 (rulings D1, R2); no action |
| 7 | quirk rows owed | done, see the [register](../QUIRKS.md) |
| 8 | two load rules stricter than the C | recorded, not aligned: decision J15 |
| 9 | a comment says staged crossings "keep their special" | comment corrected in `22ee9e92` |
| Q1 | a crusher whose speed a door use made 1 or -1 | traced, then run: genuine DRCRUSHU, Rust-only tests `ceilings_alias_tests.rs`, variant `upabs` (`9bbf9db8`, `ed860e72`); decision J17 |
| Q2 | `(P_Random()-P_Random())<<12` shifts a negative `int` | followed, decision J16 |
| Q3 | the `moving_blood` doc is narrower than the gate | the doc comment was fixed in `69432b1d` on the owner's ruling (decision J18); the gate is unchanged |

A seed check after the fixes found one more thing, fixed in `b3444211`: P14B's genuine run past the read made the plat count negative, which the reader refuses, so the item was shortened (decision J20).

## 10. The frozen wires, the compile-only edits and the instruction counts

**What was compared for "wires 1 to 29 change nothing".** `git diff 6cab0a3f HEAD` over the `*_tests.rs`, `*_replay.rs`, `tests/support` and `fuzz/fuzz_targets` paths on master changes only four files, with the five edits below; `git diff 6cab0a3f HEAD -- tests/reference` adds only `wire30_inputs.txt` and `wire30_state.txt` (both new); no e2 file changed; no master test's assertion changed. Every old-wire edit to a source file was read by the independent review as gated on wire 30 or neutral. `cargo test -p doom-sim` and the other results of the building steps ran at their own heads; the debug run at `7c7e666d` is in §3's counts. **Not done:** the base-and-head build comparison of every example's output that [WIRE29 §13](WIRE29.md) states for wire 29; no claim of byte-identical example outputs is made.

**The five compile-only edits to existing files** (rulings D1 and R2: the new `Ceiling` variant added to an existing exhaustive match; no assertion, fixture or golden changed; line numbers at `7c7e666d`):
1. `crates/doom-sim/src/player_specials_tests.rs:344`, `SectorThinker::Door(_) | Plat(_) | Floor(_) => {` became the four patterns, one per line, `| SectorThinker::Ceiling(_) => {` last;
2. `crates/doom-sim/src/player_specials_tests.rs:885`, the same edit;
3. `crates/doom-sim/src/movers_replay.rs:735`, one new arm `T::Ceiling(_) => unreachable!("no movers case creates a ceiling"),`;
4. `tests/support/m3h7.rs:357`, the same edit as 1 (not named by D1; covered by R2);
5. `fuzz/fuzz_targets/player_specials.rs:194`, the same edit as 1 (not named by D1; covered by R2).

**One comment-only edit to an existing file** (the owner's ruling of 2026-12-01 on decision J23, commit `69432b1d`): `crates/doom-sim/src/use_lines.rs:379`, in the doc comment of `shoot_special_line`, `(p_map.c:907–908)` became `(p_map.c:919–920)`, the lines of the `P_ShootSpecialLine` call in `PTR_ShootTraverse`. No code, test, fixture or golden changed with it. The same commit rewrote the doc comment of `lines::moving_blood` (decision J18), in a file this pull request added.

Other edits to files that are on master: `crates/doom-sim/src/lib.rs` (`#[cfg(test)] mod` lines and the wire 30 module declarations), `movers.rs` (`plat_raise`, review finding 1), `diagnostic.rs` and `spawning.rs` and the other source files the building steps gated on wire 30. Edits to test files that this pull request itself added (not on master): `episode2_movers_tests.rs`, the second half of `plat_14_changes_the_flat_at_once_and_a_blocked_rise_refuses_the_tic` (finding 1: the blocked tic is played, the next is refused).

**Instruction counts.** The gate (`python3 -I tools/bench_advance.py ir --check`, threshold 3.0%), its baseline (2026-11-15) and the options for its policy are decision J22 in the [note](../M7A_REFERENCE_INVESTIGATION.md#wire-30-choices-taken-without-a-ruling-j1-to-j23); this section carries the observations. `git diff --stat b3444211 7c7e666d -- crates/doom-sim/src` shows no file, so the gate's figures at `b3444211` are the figures of the final head's simulation source; the last row below is that run (alone, ext4, `~/src/DOOM`, 2026-12-01 11:39 PST, rustc 1.85.0): exit 0, "threshold 3.0%: ok", malloc and realloc counts unchanged. The gate was not re-run at `7c7e666d` for this record.

**Method.** Instruction counts, not time. Each row below was measured with `cargo +1.85.0 build -p doom-sim --examples --release --locked` in the repository's
normal target directory (ext4) and `python3 -I tools/bench_advance.py ir --check` with nothing else running (steps A to F, each as its report says), against the
committed baseline; `ir_advance_excl_libc`, percent above the baseline; malloc and realloc counts equal to the baseline on every row at every measurement; memcpy calls
-0.15% to -2.14% (corpse +0.00%) at the later heads. No profile, baseline, threshold or inlining attribute was changed (the 14:15 PST measurement
was reverted and not committed).

**Wire 30, every recorded row list** (recorded by the building steps, each alone on the machine as its fact-sheet entry says; not re-run for this record) (percent above the baseline; ">3.0" is a FAIL). Columns are the nine workloads in the baseline's order: SYNCHAOS_wire22, SCALE2_episode1v2, MTELE1_wire24, TFRAG1_wire24, BVB1_wire24, M4a_dense64_lift, M4a_dense64_fight, M4a_gallery_patrol, M4a_corpse_continuation.

| Step / head | SYNC | SCALE2 | MTELE1 | TFRAG1 | BVB1 | lift | fight | gallery | corpse | verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1: profile, DSIM46 (`f12f3bc2`, also `6bfd354e` re-measured) | +0.44 | +0.42 | +1.51 | +1.26 | +1.92 | +0.18 | +0.40 | +1.14 | +1.33 | ok |
| A: variant only (`e4a40832`) | +0.37 | +0.42 | +1.51 | +1.26 | +1.92 | +0.17 | +0.40 | +1.14 | +1.33 | ok |
| A: final (`f5bcab43`) | +1.46 | +1.40 | +2.03 | +1.90 | +2.29 | +0.67 | +1.52 | +2.61 | +1.92 | ok |
| B: final (`f381ba64`; the early slice equal) | +1.60 | +1.46 | +2.19 | +2.43 | +2.64 | +0.76 | +1.66 | +2.86 | +2.56 | ok |
| B: experiment 1, staging hunk removed (reverted) | +1.37 | +1.25 | +2.03 | +2.24 | +2.54 | +0.64 | +1.41 | +2.66 | +2.41 | (ok) |
| B: experiment 2, flag hoisted (reverted) | +1.67 | +1.53 | +2.26 | +2.51 | +2.69 | +0.80 | +1.74 | +2.93 | +2.67 | (ok) |
| C: early slice | +0.97 | +0.95 | +1.89 | +2.16 | +2.48 | +0.47 | +1.09 | +1.84 | +2.31 | ok |
| C: final (`dd2c720a`; D's early rows at `5d574aca` equal) | +0.50 | +0.49 | +1.28 | +1.43 | +1.86 | +0.20 | +0.53 | +1.23 | +1.07 | ok |
| D: final (`29ebcf9a`) | +0.76 | +0.82 | +1.49 | +1.70 | +1.95 | +0.31 | +0.84 | +1.44 | +1.36 | ok |
| E: final (`e51a10b2`; F's early rows equal; `1ca0a062` equal, step G) | +0.78 | +0.83 | +1.69 | +1.90 | +2.21 | +0.32 | +0.86 | +1.58 | +1.96 | ok |
| F: final (`73be0c63`) | +1.61 | +1.54 | +2.53 | +2.89 | **+3.07** | +0.75 | +1.70 | +2.44 | **+3.45** | **FAILED** (exit 1) |
| G: `1ca0a062` (D7: fault checks under `#[cfg(test)]`) | +0.78 | +0.83 | +1.69 | +1.90 | +2.21 | +0.32 | +0.86 | +1.58 | +1.96 | ok |
| G: the two `planted` helpers `#[inline(always)]` (reverted) | identical to the row above, to the instruction (BVB1 15,478,843; corpse 3,399,238) | | | | | | | | | (ok) |
| H: `a8aa44a3` (fuzz target and seed tool only) | not measured (no `doom-sim` change) | | | | | | | | | |
| review fixes: `b3444211` (alone, ext4, 2026-12-01 11:39 PST) | +1.72 | +1.63 | +2.22 | +2.11 | +2.35 | +0.78 | +1.80 | +2.85 | +2.13 | ok (exit 0) |
| with this record: `f4dcf08f` (alone, ext4, 2026-12-01 19:12 PST, all other gates run before it in the same sequence) | +1.72 | +1.63 | +2.22 | +2.11 | +2.35 | +0.78 | +1.80 | +2.85 | +2.13 | ok (exit 0) |
| after the rulings of 2026-12-01: `04903241` (ext4, 2026-12-01 21:40 PST, last of the gate sequence of §13, nothing else running) | +1.72 | +1.63 | +2.22 | +2.11 | +2.35 | +0.78 | +1.80 | +2.85 | +2.13 | ok (exit 0) |

Step F's bisect of the two failing rows (each build from a `git archive` of the commit, extracted with `tar -m` so cargo sees new mtimes; the first pass was invalid
and discarded): `e51a10b2` and `d121cdff` (the three K8 load rules) +2.21 and +1.96 (BVB1, corpse), equal to step E's; `d40e0b8b` (the fault tests) +3.07 and +3.45; `d8dceecc` and `73be0c63` the same.
The cause was `cfg!(test) && planted(..)` leaving constant-false code in non-test builds. With the three checks as `#[cfg(test)]` statements all nine rows equal step E's.
Step A's other experiments (not committed): `planes.rs` changes alone reproduce the rise; the runtime-`Option` form of `planes.rs` gives byte-identical counts to the
const-generic form; `#[inline(never)]` on the new functions, or routing the crush's damage through its own `ActorAccess` type, changed nothing; with
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` for both builds the final code is cheaper than variant-only on every row (SYNCHAOS 0.82 to 0.58, BVB1 1.66 to 1.54, gallery
1.96 to 1.76, corpse 3.59 to 3.45; **these percentages are against the committed 16-unit baseline, so the CGU=1 build is a different baseline; the finding is the difference between the two CGU=1 builds**).

**Earlier wires: what the records say** (the tool's `--check` verdict is recorded in each; where no per-row figure is recorded, none is claimed):

| Milestone / wire | Merged | Recorded |
| --- | --- | --- |
| M4p (the baseline) | PR #60, 2026-11-15 | baseline set; every M4p step "threshold 3.0%: ok", the baseline not lowered (docs/validation/M4P.md) |
| M5a | PR #61, 2026-11-17 | all nine scenarios equal to the baseline (+0.00%) (M5A.md, line 960) |
| M5b | PR #62, 2026-11-18 | `threshold 3.0%: ok` (M5B.md, line 951); no per-row figure |
| M5c, wire 25 | PR #63, 2026-11-19 | failed at `3c1cc5d` (`corpse_continuation` memcpy +9.52%, from a hunk the case never runs); after a code-only fix at `a8abf0c` Ir -0.17, -0.16, +0.56, +0.50, +0.92, -0.11, -0.20, +0.34, +0.23 (M5C.md, "Every case before and after"); the baseline, threshold and cases not changed |
| M5d | PR #64, 2026-11-21 | `threshold 3.0%: ok`, largest increase +0.92% (M5D.md) |
| M6a part 1, wire 26 | PR #65, 2026-11-23 | no per-row figure recorded in the files read (M6A.md says the Callgrind job was not run in one clone) |
| Wire 27 | PR #82, 2026-11-24 | none recorded in the files read |
| Wire 28 | PR #86, 2026-11-26 | CI job green on `58049822` (WIRE28.md, line 325); no per-row figure |
| Wire 29 | PR #89, merged 2026-11-28 | first measurement of an earlier head over 3% (up to +4.2%); two inlined checks moved off the old wires' per-actor path (an escaped-missile test to a cold path; the respawn thinker entered only when respawning holds), outcomes unchanged; last measured head between +0.18% and +2.12% (largest `BVB1_wire24` +2.12%, `TFRAG1_wire24` +1.42%); `bench.sh` exit 0, largest +2.13% (WIRE29.md §13 and the line 531 summary) |

Not an instruction-count gate figure but a measured cost of new executed work (recorded for completeness): wire 28's monster escape witness, a whole-run Callgrind of a local
replay, +63,970,818 instructions on 1,282,466,608 (+4.99%) with the cause per function (`pursuit::move_actor` +48,654,144 and `after_move` +16,319,135) (AUDIT1.md, line 134).

## 11. Limits and everything read, not run

**Not admitted, by design:** shareware, commercial and indetermined modes (`Wire30Stop::GameMode`); a texture missing from the table (`UnknownTexture`, at construction); map 8 in the harness (the episode is not in the simulation, J12); no Episode 2 map loads (things and monsters: wires 31 and 32; the nine maps are refused first by `UnsupportedType`, §5); the Rust renderer refuses episode 2, so wire 30 has no game picture and no session (the picture at the top shows state numbers only); the session on episode 2 is pull request 5. The runtime sidedef textures a switch changes are not in the state (ruling D2).
**Rust-only (no genuine run):** the 31st plat; the 31st ceiling; `P_ActivateInStasis` for plats; S1 21; a perpetual plat crushed on its way up; the `LineBuffer` refusal; floor 30's `Arithmetic` at the 1,024-unit domain; the reader's rejections; the crusher-speed domain refusals of J17 (the C side of J17 is genuine, DRCRUSHU).
**Read, not run:** a 59 copy of a light special onto a floor a player stands on; floor 30 to `MAXINT` (32,767 tics); a 102 on a busy sector; texture 0 being a switch name; lowerFloor and lowerAndChange on a sector with no neighbour; a 24 sector with no neighbour (a load refusal); a monster's shot at a 24 line; a monster crossing 13 or 104; crush blood teleported by 97; a 73 slowed from its first step by an outside thing; shareware or commercial behaviour; a GR 46 17th button by a monster; a landing in an inverted sector; whether the address build's `-fsanitize=undefined` reports J16's shift; the type 3 crusher crushed with speed -1.
**Not run for this record:** a fuzz campaign longer than 601 s or with a second seed (§7); the planted-leak check after `a8aa44a3` (§7); `cargo-mutants` on anything but the diffs of §8; any real-map replay (no Episode 2 map loads); the CI of the final head and the Windows and macOS behaviour of the new tool steps (GitHub holds them); the load probe's private "types dropped" patch (§5). The `T`-row and map-digest tests, the reader tightening and the review fixes are covered by the figures of §3 and by §8's R1.

## 12. Process facts and nonzero exits

- Step S's first local commit (`6ffc5f84`) did not compile its test file (a row-count constant); its fix was a second commit. Before anything was pushed the orchestrator rebuilt the six local commits on `a8aa44a3` with the two folded into one (the trees are identical), so every commit builds; the old head was kept as a local tag, deleted at the end.
- Commit `8cf44d85` was made after a release run that exited 101 because `WIRE30_INPUTS` was unset in that shell (14 ignored tests panicked); the commit ran because a `grep` after `cargo` set the chain's status. The run was repeated at the same tree with the variable set: 37 passed. The commit's content did not change.
- A first mutation launch exited nonzero on an in-diff mismatch (`lib.rs`); the patch without that hunk was used. The first pid files held a subshell's pid, so two wait loops returned at once (the runs were unaffected).
- Orchestration: CI run 46435385951 on `f5bcab43` failed the Documentation step (rustdoc, a private intra-doc link), fixed in `1442a7bd`.
- Gate failure under ruling R5: `bench_advance.py ir --check` exit 1 at `73be0c63` (BVB1 +3.07%, corpse +3.45%); the cause was `cfg!(test) && planted(..)` leaving constant-false code in release builds; ruling D7 turned three checks into `#[cfg(test)]` statements and every row passed again.
- Compile errors, clippy `type_complexity`, test failures on purpose (a mutant, a planted fault, a perturbed digest, a planted leak with exit 77) and shell trouble of each building step are in the fact sheet of the pull request's steps and are not each repeated here; every one was fixed or expected before its commit.
- This record's steps: see the commands and figures of §3, §5 and §7 above.
- CI on `28a53882` (run 46801018950, the first run of the finished pull request): every job passed except "Minimum Rust / 1.85.0", which was cancelled at its 20-minute limit; its `cargo +1.85.0 test --workspace --locked` step had taken 18m36s against 10m44s on the green run at `1ca0a062` (both read from GitHub's step times). The work stopped there for the owner; the ruling and the local measurement are in §13.

## 13. After the owner's rulings of 2026-12-01

The owner's fourth rulings are in the [note](../M7A_REFERENCE_INVESTIGATION.md#rulings). This section records what they changed and the runs they asked for.

**What changed after `28a53882`.** Two commits that are not documents: `69432b1d` (two comments: the `moving_blood` doc comment, decision J18, and the citation in `use_lines.rs`, decision J23, §10) and `5201976d` (`.github/workflows/rust.yml`: the limit of the job "Minimum Rust / 1.85.0" from 20 to 30 minutes; its steps, name and commands unchanged). No behaviour, test, fixture, golden or format changed. The instruction-count gate, its baseline and its threshold are untouched (decision J22 is a later pull request). The rest is documents: the rulings and sign-offs in the note, the [roadmap's list of load rules stricter than the original](../ROADMAP.md#load-rules-stricter-than-the-original), this record, and one figure in the README (below).

**The Minimum Rust job's test step, measured locally.** CI's step is `cargo +1.85.0 test --workspace --locked`. Each head was measured from a fresh worktree under `~/scratch/m7a/final` (ext4) with its own empty target directory, toolchain 1.85.0, as two commands whose sum is the step (`... --no-run`, then the same command without `--no-run`), one head after the other, on 2026-12-01 from 20:16 to 20:54 PST, on the 12-thread WSL machine, with no other build, test or fuzz run going. Not strictly alone: a read-only agent (file reads and `grep`) and document edits ran during the `1ca0a062` run, and document edits during the `5201976d` run.

| Head | Build (`--no-run`) | Tests | The step | Tests passed / ignored |
| --- | ---: | ---: | ---: | --- |
| `1ca0a062` (CI green, its step 10m44s) | 223.2 s | 936.0 s | 1,159.2 s | 2,360 / 28 (181 result lines) |
| `5201976d` (same sources as `28a53882`, whose CI step took 18m36s, but for two comments and the workflow line) | 206.4 s | 923.7 s | 1,130.2 s | 2,394 / 31 (181 result lines) |

Both exit 0. **What this shows:** on this machine the step is not longer at the new head (29 s shorter, within what one run each can tell apart); the new head runs 34 more tests in this command and ignores 3 more (the genuine comparisons, which need `WIRE30_INPUTS`). So the local measurement attributes none of CI's growth from 10m44s to 18m36s to the new tests. What made the CI step slower on `28a53882` was not established; the fact sheet's reading of the two CI logs was that every test binary ran about 1.5 to 1.9 times slower there. One run per head; no repeat was made.

**Fuzz campaigns on the final code:** §7 (at `5201976d`; no finding).

**Quirk rows for the two retail behaviours a player sees** (confirmed present, not edited): Q-p_switch-113c on the [p_switch.c page](../quirks/p_switch.c.md) (the switch list, p_switch.c:113-119: in retail an Episode 2 switch works but its picture does not change and it makes no switch sound) and Q-g_game-458 on the [g_game.c page](../quirks/g_game.c.md) (the sky chosen by the pack test, g_game.c:458-468: retail shows the Episode 1 sky over episodes 2 to 4; `not yet ported`, the sky is pull request 5's).

**README.** "Where it stands" is unchanged. One figure under "Parity evidence" was out of date: "more than 750 deliberately planted bugs for the last change alone" pointed at wire 29's mutation table; the last change is now wire 30, whose table (§8) has 721 + 54 = 775 mutants of which 36 + 3 were unviable, so 736 were built and tested: the figure is now "more than 700" and links to §8. The other figures (sessions, tics, register entries, the count of animations) were checked and are not out of date.

**The gates at `04903241`** (2026-12-01 21:19 to 21:40 PST, one sequence in `~/src/DOOM`, logs in `~/scratch/m7a/final/g1`; every command exit 0): `cargo fmt --all --check` and the fuzz workspace's; `cargo clippy --workspace --all-targets -- -D warnings`; `RUSTDOCFLAGS="-D warnings" cargo +stable doc --workspace --no-deps --locked`; `cargo test --workspace` (2,394 passed, 0 failed, 31 ignored); `cargo test -p doom-sim -p doom-types --release` (1,544 passed, 0 failed, 17 ignored); the wire 30 tests with the ignored ones (`WIRE30_INPUTS`, `wire30 -- --include-ignored`) in release and under 1.85.0 (37 passed, 0 failed each); `tools/check_docs.py`; `e2_wad.py --check`, `e2_build.py --check`, `wire30_wad.py --check`; `wire30_goldens.py --work DIR --check --selftest` (46 items, 6977 captures, 46 variant rows; self-test passed); `wire30_readme_recording.py --check` (identical); `cargo +1.85.0 build -p doom-sim --examples --release --locked` and `python3 -I tools/bench_advance.py ir --check` last ("threshold 3.0%: ok", the row of §10: the same nine figures as at `b3444211`; the counts are instructions, not time; the load average had not yet settled from the build before it). The commit that adds this paragraph changes this record only; the gate sequence was run once more at that final head and its result is in the pull request, not here.

**While compiling the roadmap's list** three inaccuracies were found in decision J10's text (special 14 reads no neighbour; the "huge heights" are the doors' only; 29 and 61 are in the door family too); they are noted under J10 in the note and change no code and no choice.

