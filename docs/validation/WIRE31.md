# Wire 31 evidence record (the Episode 2 things)

**Pinned to tag `wires-1-33` (line added 2026-12-19).** This record was made under one or more of the policies 23 to 32, which the [fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile) removes from master. It describes the tree at that tag (commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`), and its commands run in a checkout of the tag.

Observed results of wire 31 (`PlayerMonstersEpisode2V2`, captures `DSIM` 47, context `PLAYER-MONSTERS-EPISODE2-2-v1`), recorded 2026-12-02
(America/Los_Angeles) on branch `feat/m7a-wire31` and its working branch `wip/m7a-wire31`, [draft PR #101](https://github.com/Copgunn/mutara/pull/101).
The rule and what is admitted are in [COMPATIBILITY](../COMPATIBILITY.md#wire-31-the-episode-2-things), the format in
[STATE_FORMAT](../STATE_FORMAT.md#dsim-v47--wire-31-the-episode-2-things), the C facts, the owner's rulings, the decisions L1 to L15 and the `gamemode` census
in the [M7a note](../M7A_REFERENCE_INVESTIGATION.md), the commands in
[TESTING](../TESTING.md#wire-31-the-episode-2-things-against-the-genuine-engine) and the quirk rows in the [register](../QUIRKS.md). Exact review commits and CI
belong to GitHub. Only counts, pass/fail facts and digest prefixes appear here; nothing from the commercial IWAD. Every genuine item is synthetic: our own maps
and art, generated at check time and pinned by digest (`tests/reference/wire31_inputs.txt`).

**Where the figures come from.** Each figure says its command, head and work folder. The figures of the final code, `cbe6a447`, are: the fresh-folder run of the gates, goldens and genuine comparisons (§13, taken by the
closing documents step in new work folders), the final fuzz campaigns (§7, the orchestrator's script), the instruction counts (§10.1) and the closing mutation run (§9.4), the last two taken alone by the
closing-fixes step and quoted. The other figures were recorded by the building steps at the heads named in each section and are labelled "recorded" where this record did not re-run them. **Everything labelled Rust-only is Rust-only:** no genuine engine ran it.

**Tic convention (as in [WIRE30](WIRE30.md)).** A session tic is the 0-based index of a `G_Ticker`; capture j is the state after j session tics. No Episode 2 map
loads at the end of this wire, which is expected (the monsters are wire 32, the session pull request 5), so no real-map replay was run and none is quoted.

<p align="center"><img src="../media/wire31-plasma-invulnerability.gif" alt="The Rust display plays a synthetic room in which the player fires the plasma rifle at a zombieman, then another in which invulnerability turns the view to the inverse colours" width="640"></p>

*Two synthetic runs drawn by the Rust display: the plasma rifle fired at a zombieman, then invulnerability's inverse colours.* Every frame shown is equal to the genuine
engine's (items PLASVIS and GODVIS, §8); the animation is made by `tools/media/wire31_readme_visual.py` (91 frames, 6.2 s, 1,014,369 bytes; `--check`
regenerates it and compares).

## 1. What wire 31 is

`PlayerMonstersEpisode2V2` (policy 31) is wire 30 plus the Episode 2 things: the plasma rifle and cells with `P_CheckAmmo`'s whole order, the three skull keys and
their locks, berserk and invulnerability (the powers, the punch, the fist and chainsaw toggle, damage under invulnerability, the colour map and the palette), the
27 decorations with thing 23 and the hanging things, and a carried level that keeps the rifle and loses the powers and keys. Plats 20 and 22 also move from refusing
at the blocked step (decision H7) to refusing at the first read of the never-written `low` (decision J14, the owner's ruling of 2026-12-01). Wires 1 to 30 are frozen
(§10). The BFG, the super shotgun, the monsters, the episode number and the session are not in it. The capture is `DSIM` 47: `DSIM` 46 plus one field,
`original_player.0.fixed_colormap`, with every other change a widened domain.

## 2. Decisions and rulings

Decisions L1 to L15 are in the [note](../M7A_REFERENCE_INVESTIGATION.md#wire-31-step-plan-and-choices-taken-without-a-ruling-l1-onward), each with its C citation,
what the original does, the port, why and the evidence. **Sign-off: pending for every one.**

| Decision | Subject |
| --- | --- |
| L1 | What the `DSIM` 47 reader checks of a wire 31 thing before its step (the temporary stricter load rules) |
| L2 | How `DSIM` 47 records `A_FirePlasma`'s flash draw (a weapon event of kind 0; events are left out of the goldens' digests) |
| L3 | The reader's checks of a skull key and of a held one |
| L4 | Strength counted up from `INT_MAX`: refuse the tic (`Wire31Stop::StrengthOverflow`) |
| L5 | Damage of 1,000 or more to an invulnerable player |
| L6 | The reader's checks of invulnerability, berserk and the berserk punch |
| L7 | The load fit rule for the 27 decorations |
| L8 | V' case (f): a hanging body below its floor |
| L9 | The 27 decorations' role, the reader's field rules and the end of the temporary refusals |
| L10 | Episode 2 in the renderer for wire 31's frames, with the sky by game mode |
| L11 | A display state holding a wire 31 message (not extended; refused) |
| L12 | Leaving a level with powers, a key and the rifle: the two-level item `CARRY` |
| L13 | The `DSIM` 47 reader's colour map rule (review finding 3) |
| L14 | The older `DSIM` readers read the colour map field as at master |
| L15 | The `DSIM` 47 reader reads a death event only when its frags equal the capture's (the third read's finding 2; one step past ruling Q3) |

The owner's rulings of 2026-12-02 are Q1 to Q6 in the note's [Rulings](../M7A_REFERENCE_INVESTIGATION.md#rulings): Q1 the line ceiling 9,000 to 11,000 for
survivor-killing tests only, with a killing test or a specific equivalence reason for every real survivor; Q2 mutants in test-only fault hooks are a group of their
own with proof that the hook is not in a release build (§9); Q3 the event check must not accept another weapon's lowering state (§9, `STATE_FORMAT` rule 2); Q4 a
self-test for `wire31_carry.py` (§5); Q5 `CARRY` run in retail as well as registered (§5); Q6 the commit `beee2ac9` and the cancelled run on `00991d4d` are noted (§12).
Decision J14 and the quirk rows that carry it are in §3.

## 3. The genuine items against the Rust simulation

35 items, each run in the strict, overflow and address builds of the genuine engine (identical and clean, recorded), their states encoded by the independent
`DSIM` 47 encoder (`tools/reference/level_snapshot_wire31.py`) and compared with the Rust capture at every tic, then the Rust capture read by the `DSIM` 47 reader.
The first 13 are `tools/reference/e2_wad.py`'s (Phase 1), the other 22 are `tools/reference/wire31_wad.py`'s. The golden is `tests/reference/wire31_state.txt`: 35 `I`
rows, 8,801 `C` rows (the sum of the captures column below), 48 `V` rows, 3 `T` rows. The comparison is `wire31_genuine_tests::wire_31_equals_the_genuine_engine_up_to_each_items_end`
(ignored; CI's command in [TESTING](../TESTING.md#wire-31-the-episode-2-things-against-the-genuine-engine)). The goldens' check figures at the final code, from a fresh work folder, are in §13.

| Item | Mode, map, skill | What it does | Tics | Captures | Planted faults (first differing capture) |
| --- | --- | --- | ---: | ---: | --- |
| PLASFIRE | registered, E2M1, 3 | the plasma rifle picked up and fired: the 3-tic refire, the flash draw, cells, MT_PLASMA on a zombieman | 113 | 114 | `plasflash` 45; `plasdmg` 63 |
| PLASOUT | registered, E2M2, 3 | the shotgun fired dry with the plasma rifle owned: P_CheckAmmo chooses the plasma rifle first | 416 | 417 | `plasfirst` 343 |
| PLASKEY | registered, E2M3, 3 | weapon keys: 2 selects the pistol, 7 (no BFG) is ignored, 6 selects the plasma rifle | 106 | 107 | `key6` 76 |
| CELLS2 | registered, E2M4, 2 | a cell, a cell pack, a backpack, the plasma rifle and a cell pack on skill 2 | 44 | 45 | `cellclip` 1 |
| CELLS4 | registered, E2M4, 4 | the same on Nightmare: every cell amount doubled before the cap | 44 | 45 | `celldbl` 1 |
| CELLS0 | registered, E2M4, 0 | the same on skill 0: doubled | 44 | 45 | `babydbl` 1 |
| KEYSKULL | registered, E2M5, 3 | the blue skull opens a blue DR door (26); the yellow D1 door (34) refuses the player: PD_YELLOWK and the oof | 197 | 198 | `skulldoor` 41 |
| KEYBOTH | registered, E2M6, 3 | the blue card and the blue skull held, and the yellow skull: the key boxes show the skulls | 34 | 35 | `keybox` (frames only) |
| INVUL | registered, E2M7, 3 | invulnerability: fireballs and a 20-damage floor take no health; the timer and the colour map blink | 1132 | 1133 | `inv1000` 33; `invblink` 923 |
| BERSERK | registered, E2M1, 3 | berserk: health to 100, the fist chosen, a punch x10 kills a zombieman, the strength counter | 176 | 177 | `berserkx` 154 |
| HANGING | registered, E2M2, 3 | a solid hanging body at the ceiling blocks the player walking under it | 60 | 61 | `spawnceil` 0 |
| HANGDOOR | registered, E2M3, 3 | a hanging body in a door sector: the door closes through it and pushes it down; reopened, it stays down | 209 | 210 | `hangfloor` 25 |
| DEADSOUL | registered, E2M4, 3 | a dead Lost Soul (23) removes itself within 6 tics; the dead demon and Cacodemon stay, passable | 60 | 61 | `soulnull` 5 |
| PLASDRY | registered, E2M1, 3 | the plasma rifle fired dry with fire held, a cell from 0 with the pistol ready, fired dry again, a second rifle with 0 cells, keys 2 and 6, registered | 515 | 516 | `nodown` 165; `cellsw` 228; `gaveammo` 404 |
| PLASDRYR | retail, E2M1, 3 | the same in retail | 515 | 516 | - |
| PLASPACK | registered, E2M2, 3 | the rifle fired dry, the backpack's cells from 0 with the pistol ready, a second rifle with cells in hand and the rifle ready, key 2, registered | 424 | 425 | `packcell` 228 |
| KEYLOCK | registered, E2M1, 3 | locks 32, 28 and 27 refused without their colour and opened by its skull; a second blue skull (no message); the yellow card with the yellow skull held; registered | 434 | 435 | `skull27` 345; `skull28` 235; `heldskull` 160 |
| KEYRED | retail, E2M2, 3 | lock 33 refused without red and opened by the red skull; the red card with the red skull held; a second red skull (no message); retail | 180 | 181 | `skull28` 71; `heldskull` 144 |
| BERTOGL | registered, E2M1, 3 | key 1 with the chainsaw ready and no strength does nothing; with strength it toggles the fist and the chainsaw; registered | 267 | 268 | `strtoggle` 186 |
| BERMID | registered, E2M2, 3 | berserk during a change from the shotgun (the fist replaces it), during a change from the fist (kept) and with the fist ready; registered | 253 | 254 | `berfist` 99; `bermid` 45 |
| BERMIDR | retail, E2M2, 3 | the same in retail | 253 | 254 | `berfist` 99; `bermid` 45 |
| INVHIT | registered, E2M3, 3 | an invulnerable player at 20 health blasted by a barrel, bitten by a demon and hit by fireballs from below: thrust and fall-forward draws, no damage; registered | 558 | 559 | `invthrust` 141 |
| BERDIE | registered, E2M4, 3 | a player killed on a 20-damage floor holding berserk and the light visor: strength, the visor and the colour map frozen at death; registered | 264 | 265 | `deadstr` 162; `deadmap` 162 |
| HANGFALL | registered, E2M1, 3 | a hanging body pushed below its floor by a closing door, on the floor once the door reopens, then riding a lowering and a rising floor; registered | 446 | 447 | `zbelow` 108; `nopush` 17 |
| HANGLOW | registered, E2M2, 3 | hanging bodies in a sector lower than their height, below their floor, then carried down by a lowering floor; registered | 152 | 153 | `spawnfit` 0 |
| HANGCRSH | registered, E2M3, 3 | hanging bodies under a fast crusher: pushed below their floor, never lifted, then on the floor; registered | 280 | 281 | `zbelow` 88; `nopush` 26 |
| HANGSHOT | registered, E2M4, 3 | a solid hanging body blocking the player at any height, passed by bullets and a barrel's blast; fireballs exploding on another; an imp walking round it; registered | 460 | 461 | `misspass` 209; `solidpass` 20 |
| TELEHANG | registered, E2M5, 3 | a player teleported onto a solid hanging body: no telefrag, stuck in it; registered | 130 | 131 | `solidpass` 52 |
| ALL27 | registered, E2M6, 3 | the 27 decoration types on one map: spawn heights, the animated loops and the dead Lost Soul removed; registered | 100 | 101 | `twitch` 1; `meat2h` 0 |
| P20B | registered, E2M1, 3 | an S1 20 plat blocked by a barrel turns down toward its never-written low (Q-p_plats-185, decision J14); registered | 83 | 84 | `plat20up` 47 |
| P20R | registered, E2M1, 3 | the same, parked by a WR 89 in the tic after the blocked step and restarted by a WR 87: its down step reads low; registered | 99 | 100 | `plat20up` 47 |
| P22B | retail, E2M2, 3 | a W1 22 plat blocked by a barrel turns down toward its never-written low; retail | 90 | 91 | `plat20up` 58 |
| PLASDIE | registered, E2M1, 3 | a player killed on a 20-damage floor with the plasma rifle ready: the psprite at S_PLASMADOWN; registered | 264 | 265 | `plasdown` 161 |
| VISDIE | registered, E2M1, 3 | the light visor taken and the player killed by his own rocket in one tic's thinkers: the visor at 4200 and the colour map 0 for good (p_user.c:258-262); registered | 100 | 101 | `deadcmap` 61 |
| CHGDIE | registered, E2M1, 3 | a player killed on a 20-damage floor in the middle of a change from the rifle to the pistol: the psprite lowers the old ready weapon, `S_PLASMADOWN`, though the pistol is pending (p_pspr.c:265-270); registered | 264 | 265 | `chgdown` 161 |

**Plats 20 and 22 (decision J14).** The `T` rows give the session tic at which a wire 31 port must refuse, read from the strict run's dumps: `P20B` (S1 20, a plat
blocked by a barrel) 47, `P20R` (the same, a WR 89 crossed in the tic after the blocked step parks the plat, a WR 87 restarts it) 76, `P22B` (W1 22, retail) 58, each
the first down step after the blocked rise, where `raiseToNearestAndChange` reads the never-written `low` (p_plats.c:108-109). The Rust port refuses at those tics
(`PlatBlocked`) and the planted `plat20up` (the old H7 refusal, one step earlier or later) is caught at captures 47, 47 and 58. Wires 29 and 30 keep H7 and refuse
`P22B` at the blocked step, tic 57 (`wires_29_and_30_refuse...`; `P20B` under wire 30 at 46, recorded); the test for `P20B` under wire 29 was not possible because that map does
not load there. Rows: Q-p_plats-185 and Q-p_plats-197.

**Reading the table.** "Planted faults" are the `V` rows of the golden: for each, the genuine engine was run with the C changed by one line, and the first capture
at which its `DSIM` 47 digest differs from the unchanged run is given; the Rust test plants the same fault in the port (a `#[cfg(test)]` hook) and requires its
first difference at the same capture (`faults_caught`, which cannot pass vacuously: it requires a difference). `keybox` is a frames-only variant (§8). The 48 rows are
the planted faults of the table above (`CARRY`'s four are in its own golden, §5).

**`plasdown` and `chgdown` (the weapon definition refuses the tic before).** Both plant the wrong lowering state for a player killed with the rifle ready: `plasdown` the
pistol's, `chgdown` (item CHGDIE, added by the closing fixes) the pending weapon's, which is the pistol there. The planted port does not get as far as a digest: the weapon definition check
refuses tic 160, the tic of the death (`WeaponError::Definition`), with every capture before it equal, and the genuine variant's first differing capture is 161. Both tests require that
refusal and that capture number. `chgdown` was caught at capture 161 as `plasdown` is; the C is `P_DropWeapon` setting the ready weapon's down state whatever is pending (p_pspr.c:265-270), and in CHGDIE
the rifle stays ready, the pistol pending and the psprite at `S_PLASMADOWN` from the death to the end. No quirk row: the ready weapon being the one lowered on death is `P_DropWeapon` doing what its name says, and no difference a player can see between it and the variant was found (the evidence is the state, not a picture). Rust-only check that the hook can fail: with the hook neutered the CHGDIE test failed (recorded by the closing-fixes step).

**Quirk rows these items reproduce:** Q-p_pspr-343, -582, -584, Q-p_inter-140, -198, -421b, -499, -806b, Q-p_user-290, -258 (with VISDIE, its mirror case), -362,
Q-info-736-2, Q-p_map-85, -550, -554, Q-p_mobj-524, Q-p_plats-185 and Q-st_stuff-1010; the full list with its counts is the Wire 31 bullet of the [register index](../QUIRKS.md).

## 4. Faults caught by the reader's refusal

Five planted faults produce a state the `DSIM` 47 reader refuses, so the digest comparison is not the only thing that catches them
(`the_power_faults_are_caught_at_their_variants_captures`, ignored, recorded):

| Fault | Item | Why the reader refuses it | Refused at |
| --- | --- | --- | --- |
| `berserkx` | BERSERK | a punch of 4 to 40 by 4 is no damage the original deals (2 to 20 by 2, or x10 with strength) | the first shot with strength; the bare digest differs at capture 154 |
| `inv1000` | INVUL | a player killed through invulnerability (damage below 1 only is ignored under the fault; p_inter.c:847-852) | the death, capture 161; first digest difference 33 |
| `deadmap` | BERDIE | a dead player with an unlit map and a lit visor is no state the C reaches (p_user.c:258-262) | the capture of its first difference, 162 |
| `invblink` | INVUL | an inverse map at a count of 65 to 128 with bit 3 clear (the blink from `4*16`, p_user.c:363-370; the reader's own colour map rule, L13) | the capture of its first difference, 923 |
| `diedrifle` | (Rust-only) | a death event naming `S_PISTOLDOWN` for a ready rifle (ruling Q3) | the death capture, `Identity` |

`diedrifle` has no golden row: the genuine goldens leave events out of the digest (L2), so the reader's rule rests on the C (p_inter.c:706-707, p_pspr.c:265-270,
d_items.c) and on the older psprite rule the digests do cover.

## 5. Registered and retail

`PLASDRY` and `PLASDRYR`, `BERMID` and `BERMIDR` (one script each, run in both modes) and the two-level items `CARRY` (registered) and `CARRYR` (retail, ruling Q5) are the
runs in both modes. The first two pairs have equal dump sets in the two modes (`PLASDRY` and `PLASDRYR` share one `dumps_sha256` in the golden, as do `BERMID` and
`BERMIDR`) and equal Rust captures. `CARRY` is two levels: E2M1 (five pickups, the exit switch once the rifle is up, the intermission) then E2M2 with the rifle fired; the
golden is `tests/reference/wire31_carry.txt` (`I`, `L` (the two latches the session layer writes), `C` and `V` rows).

**CARRYR (recorded at `577bd28e`).** Run in the strict, overflow and address builds of the genuine engine in retail: identical and clean; its dump-set digest equals
registered `CARRY`'s and the map digests are equal; 142 of 142 `DSIM` 47 captures differ, by `actors.game_mode` alone (the encoder's only mode-dependent field), so each
mode has its own golden rows (the `I`, `L`, `C` and `V` rows of each item). `keepstr` and `keepcard` (strength and a card kept across the exit) differ at level 1, capture 0, in both
modes. The Rust carry test per item reads the mode from the `I` row: `CARRYR`'s 102 and 40 captures equal the genuine engine's; both faults are caught at level 1
capture 0. What the exit path reads, read in the C: `G_PlayerFinishLevel` reads no mode (g_game.c:779-792); `G_DoCompleted`'s tests at 1033, 1047 and 1055 act on maps 8
and 9 only and 1069 and 1116 are `commercial`; `wi_stuff.c` 1550 and 1833 act on episode 3 only; the switch lists keep `SW1COMM` in both (p_switch.c:56,
113-119). The retail level's sky is presentation, not in `DSIM` 47 (Q-g_game-458). Rows: Q-g_game-779-2, Q-g_game-458a and Q-g_game-458b.

**The self-test (ruling Q4, recorded at `ab83297c`).** `python3 -I tools/reference/wire31_carry.py --work DIR --check --selftest` plants `P.pw1 = 1` in E2M2's load
dump (the state `keepstr` makes, g_game.c:785) and requires exactly one changed digest, (level 1, capture 0); it printed pass, exit 0, 12.2 s, 142 captures, 2 variants. Its
can-fail check: with the plant made a no-op the tool printed `selftest FAIL` and exited 1 (expected). The tool now reports whether the self-test passed in CI's step.

## 6. Stricter load rules

The list of load rules stricter than the original, with the wires each applies to, is in the [ROADMAP](../ROADMAP.md#load-rules-stricter-than-the-original); this
record does not copy it. What wire 31 changed there: the `Fit` rule exempts the 27 decorations too (decision L7: a hanging body spawns below its floor in a low
sector, Q-p_mobj-524); the two temporary `Wire31Pending` refusals (a wire 31 thing, a carried rifle) existed at steps 1 to 4 and were removed when the last wire 31 thing
was admitted (L9) and the carried rifle admitted (step 2); every other row's wires column extends to 31 (the trace is the third finding of the first read, §11). Refusals
that happen during play and not at the load: strength past `INT_MAX` (`Wire31Stop::StrengthOverflow`, L4), damage requests above 1,000 and a telefrag of the player (L5), and plats 20 and 22 at the read of `low` (J14).

## 7. Fuzzing and sanitizers

One new target, `wire31_dsim47` (`Diagnostic::decode_episode2_v2` on arbitrary bytes; an accepted capture is version 47 and `decode_episode2_v1` refuses it; no round
trip), and the seed tool `tools/reference/wire31_fuzz_seeds.py OUT_DIR WORK_DIR` (the independent encoder's first, middle and last capture of each item, plus the first
capture of each of seven cases: a rifle frame, a skull key, inverse map 32, visor map 1, berserk, a hanging thing, a dead player, and `CARRY_L1_0`, the carried
second-level start; it exits 1 if a case has no seed). Seeds are written outside the repository. The target and tool are the model of wire 30's. CI runs no fuzz step; it runs the
fuzz workspace's formatting check, which covers the new file.

**Smoke campaigns at `c1542949` (recorded; short, not the final campaigns).** cargo-fuzz 0.13.2, `cargo 1.101.0-nightly (31d3246e0 2026-10-27)`, 2026-12-02 about 11:44 to 11:56 PST,
128 seeds copied into a fresh corpus each, options `-max_total_time=60 -max_len=131072 -seed=1 -timeout=20 -rss_limit_mb=2048`, one campaign at a time:

| Run | Sanitizer | Runs | Result |
| --- | --- | ---: | --- |
| Seed replay (`-runs=0`) | AddressSanitizer, leak detection on | 129 | exit 0; cov 2299, ft 5370; no crash |
| Smoke, coverage-guided | none (`--sanitizer none`) | 1,006,238 in 61 s | exit 0; cov 1910, ft 4649; corpus 834 entries; no crash, no artifact |
| Smoke | AddressSanitizer, leak detection on (`ASAN_OPTIONS` and `LSAN_OPTIONS` unset) | 327,566 in 61 s | exit 0; cov 2893, ft 7694; corpus 740 entries; no crash, no leak report, no artifact |

The seed tool exited 0 (34 items, 128 seeds, every case reached); a scratch decode of the 128 seeds found all accepted as version 47 and refused by the older reader.
Findings: none. **The planted-leak check** (the leak detection shown able to fail): a temporary uncommitted `std::mem::forget(capture);` after the target's assertions; the seed
replay with leak detection on printed LeakSanitizer's "detected memory leaks", "8080 byte(s) leaked in 2 allocation(s)", libFuzzer exit status 77, `cargo fuzz` exit 1;
the same with `ASAN_OPTIONS=detect_leaks=0` exited 0 ("Done 257 runs"). The edit was reverted (byte-equal to the committed file) and a clean rebuild replayed "Done 129 runs", exit 0.

**The campaigns on the final code** (head `cbe6a447`, 2026-12-03, run by the orchestrator's script, `cargo-fuzz 0.13.2`, `cargo 1.101.0-nightly (31d3246e0 2026-10-27)`, a fresh worktree, target directory and corpora, one campaign at a time, the figures from the
script's log and the two fuzzer logs). The seed tool exited 0 and wrote 136 seeds (every case reached). Options of both campaigns: `-max_total_time=601 -max_len=131072 -seed=1 -timeout=20 -rss_limit_mb=2048`, the corpus started as a copy of the 136 seeds.

| Run | Sanitizer | Started to ended (PST) | Runs | Result |
| --- | --- | --- | --- | --- |
| Seed replay (`-runs=0`) | AddressSanitizer, leak detection on | - | 137 | exit 0; cov 2330, ft 5432 |
| Coverage-guided campaign | AddressSanitizer, leak detection on (the script sets neither `ASAN_OPTIONS` nor `LSAN_OPTIONS`) | 00:35:18 to 00:45:21 | 3,273,958 in 602 s | exit 0; cov 3188, ft 8186; final corpus 1,014 files; no crash, no leak report |
| Coverage-guided campaign | none (`--sanitizer none`) | 00:46:10 to 00:56:12 | 9,825,133 in 602 s | exit 0; cov 2162, ft 5037; final corpus 1,096 files; no crash |

Artifacts in `fuzz/artifacts/wire31_dsim47`: 0. Findings: none. The "runs in 602 seconds" are each log's own "Done N runs in S second(s)" line; the start and end clock times are the script's stamps (the second pair's gap is the rebuild with `--sanitizer none`).
An earlier pair at `577bd28e` (seeds 132; replay exit 0; AddressSanitizer 601 s, exit 0, corpus 1,036; coverage exit 0, 9,241,510 runs in 602 s, corpus 1,087; artifacts 0) ran before the last reader change and is superseded by this one.
The planted-leak check (above) was run at `c1542949` only and not repeated.

Limits: the workspace forbids `unsafe`, so the sanitizer covers only the reader; seed replays and short smoke runs are not the long campaigns.

## 8. The presentation frames and the picture

`tools/reference/wire31_frames.py` drives the genuine Episode 2 runner (strict build) at screen size 10 and writes `tests/reference/wire31_frames.txt` plus
`tests/reference/wire31_frames/*.sb10.frames`: nine items (`E2START` registered and `E2STARTR` retail, `KEYBOTH`, `INVUL`, `PLASVIS`, `ALL27`, `GODVIS`, `BERVIS`,
`MSGVIS`), 2,567 frames in all (the sum of the tics column of the golden), 13 `V` rows and 1 self-test row (a pixel of one frame flipped; the check
requires it to be caught). The Rust test `wire31_frames_tests` (`doom-render`, ignored; CI's release and 1.85.0 steps) compares every frame, palette, face, message and random index with
the genuine engine's, plants the 12 presentation faults (13 rows; first differing tic of each row: `keybox` 9, `sky2` and `plut` 0, `readycell` 29, `arms6` 0, `psprbright` 44, `thingbright` 44 on PLASVIS and 0 on ALL27,
`invthing` 48, `invsky` 124, `godprio` 98, `bzc` 127, `msgcell` 25) and requires each to differ at that tic, and encodes the display state at the end of each item, requiring
the typed refusal exactly when the stored message is a wire 31 one (L11). The sky by game mode (registered `SKY2`, retail `SKY1` after the Doom II rule, L10, Q-g_game-458a),
the inverse map leaving the sky alone (Q-r_plane-398b), the berserk fade (Q-st_stuff-1010) and the status bar's arms and keys are among what these frames pin.
The animation at the top of this record is items PLASVIS and GODVIS drawn by the Rust display.

## 9. Mutation testing

`cargo-mutants 27.1.0` with `cargo-nextest 0.9.151`, over `git diff 27cfea84 HEAD` of `crates/doom-sim/src` and `crates/doom-render/src` without the three wire 31 test
files (3,452 lines, 32 files), in a clone at `fa8d6107`; **line numbers below are those of the mutated tree** (`fa8d6107` for passes 1 to 3). One sim run and one render run
beside it (the first hours not on an idle machine). 741 mutants: 698 in `doom-sim`, 43 in `doom-render`; 657 in production statements (group P) and 84 in `#[cfg(test)]` planted-fault statements (group T, ruling Q2).
`cargo-mutants` 27.1.0 did not honour `--test-package` here (its nextest command lists only the mutated package), so doom-game tests were not run against sim mutants, and the 25 sim
survivors were run by hand against `doom-render`'s `wire31_frames` (each diff applied, `nextest -p doom-render --lib --run-ignored all -E 'test(/wire31_frames/)'`): all 25 survive; a control
(the invulnerable map 32 changed to 33) fails as it should.

| Pass | Tests | Mutants | Caught | Missed | Unviable | Timeout |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 sim | `wire31_tests` and 214 related, no ignored | 698 | 448 | 216 | 34 | 0 |
| 2 sim | the full library, old tests, on the 216 | 216 | 46 | 170 | - | 0 |
| 3 sim | the ignored genuine comparisons (`wire31_genuine`, `wire30_genuine`, `wire31_tests`), run on all 216 | 216 | 103 (78 of the 170 pass-2 misses) | 113 (92 of the 170) | - | 0 |
| 4, 6, 7 sim | the new tests, `wire31_tests` only, on 113 (pass 3's misses), then 36, then 26 | 113 | 77, 10, 1 | 36, 26, 25 | - | 0 |
| 1 render | `r_data`, `r_things`, `st_stuff`, `hu_stuff`, `r_plane`, `st_lib`, `r_main` | 43 | 19 | 21 | 3 | 0 |
| 2 render | the full library | 21 | 0 | 21 | - | 0 |
| 3 render | CI's set (`doom-render` and `doom-game`, ignored included) | 21 | 19 | 0 | - | 2 |

Pass 3 sim ran over all 216 pass-1 misses at once, as a head start (a superset of pass 2's survivors). The new tests are in commits `656ecdd5`, `e103fc1b`, `c64f1703`, `2de563e3`,
`0980a776`, `70244f84`, `0215d48a`, `6ce53ffb`, `744bb9c8`, `7acb80a4` and `64cf2a7a`. Means: build 5.6 s and test 14.4 s per sim mutant in pass 1. Of the 92 mutants that survived passes 1 to 3, the new tests kill 67 (57, 9 and 1 production mutants in passes 4, 6 and 7; the other kills of those passes are group T) and 25 survive. Final accounting: 448 + 46 + 78 + 67 = 639 caught, 640 with the one below; sim 698 = 640 caught + 34 unviable + 24 surviving
(19 real in group P, 5 in group T); render 43 = 38 caught + 3 unviable + 2 timeouts (both in group T). The 25th sim survivor of the table's last run,
`demon_expanded_map.rs:1017:42` (`&&` to `||`), was **not** equivalent: a light visor taken in the tic the player dies (C: the dead think returns before the colour map,
p_user.c:258-262, the pickup comes after all players think, p_tick.c:148-152) leaves map 0; the mutant recomputes it. It is killed by the Rust-only test
`a_visor_taken_in_the_tic_of_death_never_lights_the_dead_players_map` (commit `ecb359fa`; with the mutant applied by hand it fails at tic 130) and by the genuine item `VISDIE` (commit `ab167257`, the
planted `deadcmap` caught at capture 61).

### 9.1 The 19 real survivors, each with its reason (group P)

| Mutant (mutated tree) | Reason it is equivalent or unreachable |
| --- | --- |
| `diagnostic.rs:2081:76` `-` to `+` and to `/` (`INVULNTICS - 1`) | the candidate stands for any count above `4*32`; the function of p_user.c:362-383 gives the same map for 1049, 1050 and 1051: equivalent |
| `diagnostic.rs:2085:71` `-` to `+` and to `/` (`INFRATICS - 1`) | the same for the visor: 4199, 4200 and 4201 are all above 128: equivalent |
| `diagnostic.rs:2250:31` `>` to `>=` (`first.tics > 0`) | needs a decoration whose spawn state has `tics` 0 and next `S_NULL`; the only such state in info.c is `S_LIGHTDONE` (info.c:137), which no `mobjinfo` entry uses as a spawn state: unreachable |
| `player_map_scale.rs:808:14` `<` to `<=` (`z < floor`, case f) | at `z == floor` with `top <= ceiling` case a is tried first and matches: equivalent |
| `things.rs:60:40` `\|` to `^` (`MF_SPAWNCEILING \| MF_NOGRAVITY`) | the two flags are distinct bits: equivalent |
| `things.rs:73:46` `>` to `>=` (`first.tics > 0`) | the same `S_LIGHTDONE` argument: unreachable |
| `things.rs:73:50`, `:76:17`, `:78:54` `&&` to `\|\|` and `:78:50` `>` to `>=` (`decoration_definition`) | the shape predicate is applied to the closed table of types of info.c; `the_decoration_shape_is_true_for_exactly_the_27_among_all_types` runs it over every type and none of the four mutants changes any answer: no type separates the two forms |
| `player_pistol.rs:247:56` `&&` to `\|\|` (`admit_weapon`, plasma) | `validate_weapons` refuses an owned rifle before any wire 30 admission, and the BFG and super shotgun are never owned or selected, so `admit_weapon` is never asked about a weapon the mutant would change: unreachable |
| `projectiles.rs:699:43` and `:700:45` `&&` to `\|\|` (`launch_player_missile`) | its one caller (`player_pistol.rs:564`) passes the rocket only under a policy with Episode 1 and the plasma ball only under wire 31: the refusal is a guard no caller reaches |
| `weapons.rs:367:9` `flash_draw` to `Ok(0)` and to `Ok(1)` | the trait's default refusal belongs to the standalone `Preview` and `Commit` hosts, whose inventory validation has no rifle, so `A_FirePlasma` never runs there (`weapon_number_5_is_the_rifle_only_under_wire_31`, commit `64cf2a7a`); the one host that runs it overrides the method: unreachable |
| `combat.rs:1262:43` match guard `things` to `true` (`Weapon::Plasma if things`) | a ready rifle exists only under wire 31, whose policy has `things` true: equivalent |
| `lifecycle.rs:1067:25` `\|` to `^` (`MF_SOLID \| HANGING`) | the flags are distinct bits (and `\| 0` is `^ 0`): equivalent |

### 9.2 Group T: mutants in test-only fault hooks (ruling Q2)

84 mutants (sim 69, render 15) are in statements under `#[cfg(test)]` that plant a fault: `world_pickups.rs` 15, `weapons.rs` 9, `lifecycle.rs` 8, `st_stuff.rs` (render) 7, `things.rs` 6,
`multisector.rs` 6, `episode1.rs` 6, `combat.rs` 6, `r_things.rs` (render) 6, `player_pistol.rs` 4, `planes.rs` 3, `movers.rs` 3, `demon_expanded_map.rs` 2, `hu_stuff.rs` (render) 2, `projectiles.rs` 1.
Final outcome: sim 64 caught and 5 missed (`things.rs:114:11` `*` to `+` and `/`, the `invblink` blink bound; `weapons.rs:146:21` the `plasdown` hook's guard;
`combat.rs:1268:29` the `diedrifle` guard; `multisector.rs:508:20` `<` to `<=`, in the `zbelow` hook); render 13 caught and 2 timeouts (`hu_stuff.rs:34:10` and `:35:9`, the `MsgCell` hook: planted, it makes
`message_text` recurse into itself, a hang, not a verdict). These are not real survivors and have no killing test.

**Proof that no hook is in a release build.** `cargo +nightly rustc --locked -p doom-sim --lib --release -- -Zunpretty=expanded` (and the same for `doom-render`), run at `577bd28e` into a scratch
target directory: the expansion of the non-test configuration, which is the one a release build compiles, contains none of the 38 wire 31 `Fault` variants (`Plasflash` to
`Deadcmap`, the variants this branch added to `lines::Fault`) and none of the 12 `wire31_frames_tests::Fault` variants, and the render expansion contains no call of `planted(` and no mention of
`wire31_frames_tests`. In `doom-sim` the older hooks of wires 22 to 30 that are not `cfg(test)` statements remain as calls of `lines::planted`, which outside `cfg(test)` is the constant `false` (the
hooks of this branch are all statements under `#[cfg(test)]`, which the expansion drops). No hook reached a release build.

### 9.3 The diff of ruling Q3

`git diff 64cf2a7a 08faddae -- crates/doom-sim/src/diagnostic.rs` (93 lines), mutated in a clone at `d5de2b58`, `-j 1`, tests `wire31_tests::`: 17 mutants, 14 caught, 2 missed
(`diagnostic.rs:3777:58` `<` to `==` and to `<=`, the frags bound of the new arm), 1 unviable (3236:13, delete match arm `[1]`: does not compile). The rows added in `98269c37` (a death event's frags 0
read, -1 refused) were run again (`--iterate`, at `98269c37`): 2 of 2 caught. Not mutated by `cargo-mutants`: the `_ => 1` default (a capture with no weapons block) of `died_down_state`, a constant.

With the two rows of `98269c37` the run over ruling Q3's diff is 17 mutants: 16 caught, 1 unviable, none missed.

### 9.4 The diff of the closing fixes

`git diff 9e8b9c17 cbe6a447 -- crates/doom-sim/src/diagnostic.rs crates/doom-sim/src/weapons.rs crates/doom-sim/src/lines.rs` (110 lines: the reader's frags rule and its helper, the `Drop` arm's `cfg(test)` hook, the `chgdown` variant),
mutated in a clone at `cbe6a447`; `cargo-mutants 27.1.0` with `cargo-nextest`, `-p doom-sim --in-diff`, `-j 1`, `--timeout 400 --build-timeout 900`, `--cargo-arg=--lib`, `CARGO_PROFILE_DEV_DEBUG=0`, tests `wire31_tests::`, 2026-12-03
00:13 to 00:15 PST, the machine otherwise idle (recorded by the closing-fixes step, whose output folder is kept in scratch): **16 mutants, 15 caught, 1 unviable, 0 missed, 0 timeouts**. The unviable one is `weapons.rs:795:5`
(`original_player` replaced by `Ok(Default::default())`; `WeaponPlayer` has no `Default`, so it does not compile). Timings as measured by that run: 2 minutes in all; baseline build 30.7 s and test 2.0 s; a caught
mutant took a mean 5.14 s to build (4.31 to 7.22) and 0.94 s to test (0.45 to 2.06); the unviable one 2.9 s. With no miss there was nothing for a pass of the whole library or of the ignored genuine comparisons to judge, so neither was run.
Group T (decision Q2): `cargo-mutants` listed no mutant in the new hooks (the `Drop` arm's `cfg(test)` statement and the `Chgdown` variant), so this run has none.

## 10. Frozen wires and compile-only edits

**What was compared for "wires 1 to 30 change nothing".** `git diff --name-status 27cfea84 HEAD` (at `577bd28e`): 26 files added and 35 modified, and no modified file is a `*_tests.rs`, `*_replay.rs`, `tests/support`,
`tests/reference` file or fuzz target; the 35 are 28 production sources, six `doom-render` sources, `lib.rs` of `doom-sim` (module declarations), `fuzz/Cargo.toml` (one `[[bin]]` appended), `.github/workflows/rust.yml` (steps added, none changed) and
two documents. So **no existing test, fixture or golden was modified and no compile-only edit to an existing test was needed**; every assertion that changed is in a file this pull request added (the
rulings step changed `wire31_tests.rs` and `wire31_genuine_tests.rs` rows, listed under Q3). The goldens' additions at the rulings step were 147, 3 and 103 rows, with no deletions. Production edits to
files on master are gated on wire 31 or are equivalent refactors, read in the first and second independent reads (§11); the one on the old readers is the `died_down_state` arm, which returns `None` unless the capture is `DSIM` 47, so master's arm
runs unchanged for older versions. `SimError` gained a variant, `Wire31Stop`. The older `DSIM` readers read `original_player.0.fixed_colormap` as at master (decision L14, commit `fd4b040c`).

### 10.1 The instruction counts

The gate is `python3 -I tools/bench_advance.py ir --check` (threshold 3.0%, one codegen unit, Rust 1.85.0, a target directory of its own; decision J22). Its nine rows, the baseline's workloads in order, are
SYNCHAOS_wire22, SCALE2_episode1v2, MTELE1, TFRAG1, BVB1, lift, fight, gallery and corpse. **Run alone at `cbe6a447` by the closing-fixes step** (2026-12-03, 00:14 to 00:31 PST, no other job running; this documents step did not run it
again and quotes that record): the build exited 0 (56 s) and `ir --check` exited 0, "threshold 3.0% ok", with the rows

| SYNCHAOS_wire22 | SCALE2_episode1v2 | MTELE1 | TFRAG1 | BVB1 | lift | fight | gallery | corpse |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| -0.15% | +0.12% | +0.86% | +0.87% | +1.11% | -0.08% | -0.17% | +0.16% | -0.06% |

The same nine figures were taken at `577bd28e`; the only production lines on old-wire paths that changed after it are the reader's caller match, one parameter type of `validate_player_event` (used by the `DSIM` 47 arm only) and the `Drop` arm in `weapons.rs` (equal in value outside `cfg(test)`).
The figures are instruction counts of a measurement build, not the speed of the shipped binary.

## 11. The independent reads

Three fresh read-only reviewers, none of which wrote the code, read the diff without the authors' reasoning (nothing run).

**First read** (`27cfea84..00991d4d`, steps 1 to 6; about 130 citations of the diff checked, 2 wrong in 4 places): 1 blocker, 1 fix, 4 small, 3 notes, 1 question.
1. Fix: the `Died` event named `S_PISTOLDOWN` for a ready rifle; fixed in `f1422f70` with tests (`53afed04`); the C is `weaponinfo[readyweapon].downstate` (p_inter.c:707, p_pspr.c:265-270).
2. Blocker by the old-wire rule: the `DSIM` 20 to 46 readers refused a frame carrying `original_player.0.fixed_colormap`; removed in `fd4b040c`, recorded as L14.
3. Small: the reader accepted colour map and power pairs the C cannot produce; replaced by the exact rule (`5d104e67`, L13); the reviewer's four inputs are refused.
4. Small: the roadmap listed the removed `Wire31Pending` rows; corrected in the first documents step (`9e8b9c17`).
5, 6. Small: three citations off by lines (`p_map.c:110-112` for `PIT_StompThing`, which is 85-86; `p_mobj.c:777` for the `MF_SPAWNCEILING` test, which is 779-782); corrected in `d4013f1e`.
7, 8. Notes: a doc comment saying "wire 30 alone"; a comment saying 1,000 reaches the player only from a telefrag (it is 10,000, p_map.c:105): corrected in `6f13f01e`.
9. Note: the documents owed; the first documents step. 10. Question: whether the refusal table's wires column extends to 31: traced in the first documents step (rows extended to 31 where the rule applies; ROADMAP). The closing documents step spot-checked four rows of that table against the code gates (read, not re-traced): the neighbour rule on special 24's sectors (`mover_rules.rs:667-669`, applies), the family rule (`:651`, `!episode1`, so wires 19 to 22 only), the reusable-switch count (`:689`, `!lines`, lifted) and the switch-texture rule (`:526`, `!lines`, lifted): the wires column is right for all four.
Decisions L1 to L11: the C supports each; L7's citation corrected (327-335) and L8's wording narrowed (a floor that steps past `z` at 4 or 8 units a tic leaves the body hanging; the code follows the general rule).

**Second read** (`00991d4d..852ac7ac`): 0 blockers, 1 fix, 5 small, 5 notes. Small: rows for the colour rule's candidate 1 and for a dead player (added in `9b04fd45`); the 0..`INVULNTICS` bound rows (`9b04fd45`);
"decision L6" corrected to L13; the `plat20up` comment ("caught at the capture of the read" was wrong for `P20R`); `G_DoCompleted` has five `gamemode` reads, not four (`852ac7ac`). Fix owed to the documents: the J14 text in
the quirk pages, `PlatBlocked`, the note and a record of the evidence (the first documents step, §3). Notes: the reader's colour map rule called the simulation's own function (it now has a reader-local transcription of p_user.c:362-383, `03b8c1e0`); the
event check accepted another weapon's lowering state (ruling Q3, `08faddae`); `wire31_carry.py` had no self-test (ruling Q4, `ab83297c`).

**Third read** (`64cf2a7a..577bd28e`, the owner-rulings step; nothing run; no genuine-reachable state was found that the new `Died` rule refuses): 0 blockers, 3 small, 6 notes. The closing fixes (heads `6b2f30bb` to `cbe6a447`) answered each:

| # | Finding | Disposition |
| ---: | --- | --- |
| 1 | Small: the citation p_user.c:256-260 should be 258-262 (five places in code and this record's VISDIE row) | fixed in `6b2f30bb`; one unrelated mention of "256-260" remains in the M5b note, a Rust line range, not this wire's |
| 2 | Small: a test pinned a missing reader check, accepting event frags 0 on a special-16 death where the C gives 1 | a rule, decision L15 (`5fea89ef`): the `DSIM` 47 reader reads a death event only when its frags equal the capture's; rows in `aabadf1e` (equal read, unequal refused both ways, the old accepted row now refused) |
| 3 | Small: the `Died` rows ran on a live player's frame, so the dead-player check refused them before their named rule | relabelled, and run on death frames (`aabadf1e`), with a ready-state row |
| 4 | Note: docs owed (Q-p_user-258 VISDIE, `STATE_FORMAT`) | done by the documents step (`9e8b9c17`), the frags sentence by `37b06b79` |
| 5 | Note: a malformed length gave `Identity` not `Structure` for a live player | the down state is computed only for a death event of 8 bytes (`5fea89ef`); rows for 7 and 9 bytes give `Structure` (`aabadf1e`) |
| 6 | Note: events are left out of the goldens' digests (L2), so the genuine `Died` payload is never compared | kept, as a limit: the rule rests on reading the C and on the older psprite rule the digests cover (§4); the new item CHGDIE compares the psprite and the weapon fields, not the event |
| 7 | Note: no test of (a) a capture with no weapons block, (b) a death during a weapon change | (a) tested on the nine death frames (`aabadf1e`); the simulation cannot make such a capture (every policy 31 load sets the pack) but the reader accepts it, so the branch is reader-reachable and kept; (b) the genuine item CHGDIE with the planted `chgdown` (`cbe6a447`, §3) |
| 8 | Note: the carry golden reader's item filter ran before its unknown-row-kind panic | row kind checked first (`f077b644`); with an appended `Z,NOTANITEM,0` row it panicked as it should, then the file was restored |
| 9 | Note: a doc comment did not say the reader refuses `diedrifle` | corrected (`f077b644`) |

The review's "not checked" list is answered in part: the port against the C on a death during a weapon change is now CHGDIE, and the question whether `weapons.present` 0 can occur under policy 31 is answered in finding 7a.

## 12. Commits that fail a gate alone, and CI

Not rewritten (ruling Q6; no history was rewritten): `beee2ac9` (invulnerability and berserk) fails `cargo fmt --check` alone and was fixed by `202fdf91`; `656ecdd5` and `e103fc1b` fail Clippy alone (`cloned_ref_to_slice_refs` in
`wire31_tests.rs`), fixed in `0215d48a`; `6ce53ffb` fails Clippy alone (`duplicate_mod`), fixed in `744bb9c8`. From the rulings step every commit passes on its own. CI run 46938230003 on `00991d4d` was cancelled by a push of the next commit during an outage
of the orchestrator's session; no job of it failed. CI on the other heads of the branch, by GitHub's record at the time of writing: success on `360f594c`, `812d7bad`, `dcc4e163`, `fa8d6107` and `64cf2a7a`; the run on `577bd28e` is described below.

**The run on `577bd28e`** (47056770555, started 2026-12-02 23:17 PST): every job succeeded except "Stable / macos-latest", which was cancelled in its Test step after 27 minutes 38 seconds (23:45:46 PST)
with the annotation "The operation was canceled." and no log; the run's own conclusion, by `gh run list`, is "cancelled". No push was made to the branch during the run, and the annotation is not GitHub's
"runner lost communication" message. It was not re-run. The next head, `cbe6a447`, got its own run (47067599747, created 00:33 PST by GitHub's clock); its result is GitHub's to show, and is not recorded here. A cancelled macOS job on one head is not evidence about that job on another, and this record claims none.

## 13. The fresh-folder run at the final code, and what was not run

**What was run.** `cbe6a447`, the clean tree of `feat/m7a-wire31`, 2026-12-03 00:58:47 to 01:16:46 PST, after the final fuzz campaigns (§7) had ended. Two heavy jobs at once, at most: the Python tools and the C
builds in one, the generated inputs and the cargo commands in the other; nothing else ran. Every golden tool wrote to a new empty work folder under a scratch directory, and the inputs were generated into new
folders as CI does (the shared `e2_wad.py` first, then the wire's tool, `--out` into one folder); no digest or work folder was reused. Cargo used the checkout's existing target directory, so the Clippy and rustdoc
runs, which took a second each, were up-to-date checks of the same head and not rebuilds (the closing-fixes step built them). Every command exited 0.

| Command (as CI runs it where CI does) | Exit | What it printed | Clock (PST) |
| --- | ---: | --- | --- |
| `e2_wad.py --check` | 0 | 68 generated files match their digests (55 items, 12 IWADs) | 00:58:47 |
| `wire31_wad.py --check` | 0 | 37 files match (28 items) | 00:58:47 |
| `wire30_wad.py --check` | 0 | 32 files match (25 items) | 00:58:47 to 00:58:48 |
| `e2_build.py --check` | 0 | the runner contract matches (4 driver patches, 0 new sanitizer adapters, 1 new wrapped symbol, 3 row kinds) | 00:58:48 |
| `wire31_goldens.py --work NEW --check --selftest` | 0 | `wire31_state.txt` matches: 35 items, 8,801 captures, 48 variant rows; self-test pass | 00:58:48 to 00:59:39 |
| `wire31_carry.py --work NEW --check --selftest` | 0 | `wire31_carry.txt` matches: 2 items, 284 captures, 4 variant rows; 142 of 142 captures differ by mode; self-test pass | 00:59:39 to 00:59:53 |
| `wire31_frames.py --work NEW --check --selftest` | 0 | 9 items, 2,567 frames, 13 variant rows, 1 self-test | 00:59:53 to 01:00:26 |
| `wire30_goldens.py --work NEW --check --selftest` | 0 | `wire30_state.txt` matches: 46 items, 6,977 captures, 46 variant rows; self-test pass | 01:00:26 to 01:01:58 |
| inputs: `e2_wad.py --out` then `wire31_wad.py --out`; the same for wire 30 | 0, 0, 0, 0 | 105 files for wire 31 (68 + 37), 100 files for wire 30 (68 + 32) | 00:58:47 to 00:58:48 |
| `cargo +stable test -p doom-sim --release --locked wire31_genuine -- --ignored` | 0 | 12 passed, 0 failed | 00:58:48 to 00:58:54 |
| `cargo +stable test -p doom-render --release --locked --lib wire31_frames -- --ignored` | 0 | 2 passed, 0 failed | 00:58:54 to 00:58:56 |
| `cargo +stable test -p doom-sim --release --locked wire30_genuine -- --ignored` | 0 | 14 passed, 0 failed | 00:58:56 to 00:58:58 |
| the same three with `cargo +1.85.0 test` in debug | 0, 0, 0 | 12, 2 and 14 passed, 0 failed | 00:58:58 to 00:59:39 |
| `cargo fmt --all --check`; `cargo fmt --manifest-path fuzz/Cargo.toml --all --check` | 0, 0 | no output | 00:59:39 to 00:59:49 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | no warnings | 00:59:49 to 00:59:50 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 0 | no warnings | 00:59:50 to 00:59:51 |
| `cargo test --workspace --locked` | 0 | 181 result lines: 2,440 passed, 0 failed, 45 ignored (doc-tests included) | 00:59:51 to 01:15:28 |
| `cargo test -p doom-sim -p doom-types --release --locked` | 0 | 91 result lines: 1,590 passed, 0 failed, 29 ignored | 01:15:28 to 01:16:46 |
| `python3 tools/check_docs.py` | 0 | 220 Markdown files, 5,678 relative links, 2,935 anchors, 20 exact archives verified (run on the final text of this step, before its commit) | after 01:19 |

The `wire31_genuine` and `wire30_genuine` counts equal the closing-fixes step's (12 and 14; frames 2). The goldens' own address builds run with
`detect_leaks=0`, so leak detection is disabled there and that is not LeakSanitizer coverage; the fuzz campaigns of §7 are the leak-detecting runs.

**Not run for this record.** The instruction-count gate (§10.1: the closing-fixes step's rows are quoted), the fuzz-workspace build (the closing-fixes step: 78 of 78 targets built, recorded in its notes, not here), the debug
`cargo test -p doom-sim` (the closing-fixes step ran it), the expansion of §9.2 at the final head (it ran at `577bd28e`; the `Chgdown` variant and its hook came later, both under `cfg(test)`), the planted-leak check at the final head, a MSRV run of the
fuzz workspace, any sanitizer campaign other than §7's, CI's Windows and macOS jobs (GitHub shows them), a real Episode 2 map (none loads), the monsters, the BFG and the super shotgun, the session and the intermission, doom-game tests against the sim mutants (§9),
the god-mode cheat, and a hand test of the animation by the owner.
