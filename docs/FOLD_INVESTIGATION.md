# Folding the per-wire policies into one vanilla profile: an investigation

What it would take to replace the 33 numbered simulation policies ("wires") with one vanilla profile. Investigation only: nothing under `crates/` changes here and nothing is deleted or moved. The one file added besides this note is the counting tool `tools/fold_census.py`.

The behavioural authority is the original id Software Linux DOOM 1.10 at `a77dfb96cb91780ca334d0d4cfd86957558007e0`; every `file:line` without a directory is in `linuxdoom-1.10/`. Dates are America/Los_Angeles. Milestone status lives in [ROADMAP](ROADMAP.md) and support in [COMPATIBILITY](COMPATIBILITY.md); this note changes neither. Only counts and pass/fail facts from the commercial IWAD appear here.

**Status (2026-12-19).** Written at master `53064c95` (the merge of pull request #108, wire 33), on branch `feat/fold-investigation`. Decisions AC1 to AC17 in [§12](#12-decisions-for-the-owner) await the owner. AC is this note's prefix; no document uses it. **2026-12-19, fold step 1:** the owner took AC1 to AC17 as recommended ([§12.1](#121-the-owners-rulings-2026-12-19)); the tag `wires-1-33` exists, on commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7` ([§7](#7-how-old-proofs-stay-citable)); the rule change is written into AGENTS.md, CONTRIBUTING.md, COMPATIBILITY and ROADMAP; the plan for step 2 is [§14](#14-the-plan-for-step-2). Sentences below that the tag or the rulings overtook carry a dated note; the rest is as it was written.

**How to read the figures.** Three kinds, always labelled:

- **Counted:** printed by `python3 tools/fold_census.py` (tracked files only, about three seconds, no build), or by the command given beside the figure.
- **From a record:** a figure an evidence record states, cited by file and line. *(2026-12-19: every `file:line` in this note is of the tree at the tag `wires-1-33`. Fold step 1 put a line and a blank under the title of 18 records (M4A, M4B, M4P, M5A to M5D, M6A, WIRE27 to WIRE33, AUDIT1, M7A_SESSION, BLOCKMAP_CORNER) and added lines to COMPATIBILITY, so on master those citations point further down.)* Most recorded durations carry the record's own warning that the machine was not idle; they size work and are not speed figures.
- **Measured here:** the one timing sample of [§5.2](#52-the-sample-measured-here). Everything described as *scaled* multiplies a recorded or measured rate by a tic count, and is an estimate.

## Summary

- **Recommendation: option (d), a staged fold whose first step is the Episode 1 move the owner has already ruled on (AA4), done without a new wire.** Put Episode 1 onto the same session and the same rules Episode 2 already plays on, prove it against the original once, and only then delete the 32 older rule sets that nothing shipped can reach any more.
- **Cost, scaled from the records:** about 28 to 34 hours of this machine at two jobs for the Episode 1 step, most of it one resumable matrix of real-map replays that option (b) needs just the same; about 27 more across the two deleting steps if every real-map replay is repeated after each. GitHub can run every synthetic comparison and the mutation testing; it cannot run anything that reads the IWAD or the owner's recordings.
- **The fold is mechanical in one respect and not in another.** Every one of the 36 `has_*` predicates is true for exactly "wire N and every later one" (counted), so wire 33 is the top of a single chain and the vanilla profile is "every predicate true". But the tools are not a chain that can be cut: the current independent encoder and the current genuine-engine builder import the milestone-named modules beneath them ([§1.5](#15-tools-and-build-scripts)).
- **Only two policies are reachable from `doom-play`:** wire 29 (Episode 1) and wire 33 (Episode 2). 25 of the 33 are constructed only by tests, examples, fuzz targets and tools ([§2](#2-what-is-reachable)).
- **Episode 1 under wire 33:** reading the code finds no Episode 1 map, skill or mode that wire 29 admits and wire 33 refuses in registered or retail mode. Two things play differently, both toward the original: the bite on a shadowed player, and one more tic played on a blocked rising plat. A third difference was found by reading and has no genuine item: a stale `spechit` entry that the documents attribute to wires 30 and 31 only also reaches wire 29 ([§3](#3-episode-1-under-wire-29-and-under-wire-33)).
- **Measured here:** nine Episode 1 recordings (47,456 tics), played twice under policy 32 against the genuine engine at two jobs with no kept output: at their own skill in 1,078.9 s and on skill 4 in 1,443.0 s. Every capture equal in both, no stop ([§5.2](#52-the-sample-measured-here)). The skill 4 runs are the first Episode 1 runs on that skill under a policy later than 29.
- **What cannot be re-run from the repository:** the owner's hand-played recordings are not committed. The README's 93 sessions exist only on his disk.

## 1. Inventory

### 1.1 The 33 policies

All 33 are variants of `OriginalExecutionProfile` (`crates/doom-sim/src/original_registry.rs:11-178`), numbered by `wire_id()` (`:181`). The one-line description of each is the [policy table](COMPATIBILITY.md#policies), which stays the one list of policies; this table adds where each is defined, how it is selected and how much code asks about it. "Sites" is the number of production call sites of the predicates the wire introduced (counted, `fold_census.py sites`); a site is where code tells "this wire or later" from "earlier".

| Wire | Variant (registry line) | Constructor on `Simulation` | Captures | Predicates it introduces | Sites |
| ---: | --- | --- | --- | --- | ---: |
| 1 | `DemonNormalV1` (14) | `with_demon_expanded_profile`, `demon_expanded_map.rs:71` | `DSIM` 21 | none: the all-false baseline | 0 |
| 2 | `PlayerBodyLifecycleV1` (16) | `original_player_map`, `original_player.rs:258` | `DSIM` 22 | `has_player_body` | 3 |
| 3 | `PlayerBodyKnockbackV1` (18) | `original_player_knockback_map`, `original_player.rs:270` | `DSIM` 22 | `has_physical_player` | 6 |
| 4 | `PlayerCommandMovementV1` (20) | `original_player_command_map`, `player_commands.rs:47` | `DSIM` 22 | `has_player_commands` | 5 |
| 5 | `PlayerDemonAcquisitionV1` (22) | `original_player_demon_map`, `player_roster.rs:23` | `DSIM` 22 | none: listed by name in `player_roster.rs:34-65` | 0 |
| 6 | `PlayerDemonMeleeV1` (24) | `original_player_demon_melee_map`, `player_roster.rs:71` | `DSIM` 22 | none: listed by name in `player_roster.rs:138-169` | 0 |
| 7 | `PlayerDemonPistolV1` (26) | `original_player_demon_pistol_map`, `player_pistol.rs:150` | `DSIM` 23 | `has_player_weapons` | 12 |
| 8 | `PlayerDemonWeaponsV1` (28) | `original_player_demon_weapons_map`, `player_weapons.rs:330` | `DSIM` 24 | `has_weapon_pack` | 6 |
| 9 | `PlayerDemonPickupsV1` (30) | `original_player_pickups_map`, `world_pickups.rs:1419` | `DSIM` 25 | `has_world_pickups` | 17 |
| 10 | `PlayerDemonArmorV1` (32) | `original_player_armor_map`, `player_armor.rs:185` | `DSIM` 26 | `has_player_armor` | 5 |
| 11 | `PlayerDemonBonusesV1` (34) | `original_player_bonuses_map`, `player_bonuses.rs:9` | `DSIM` 27 | `has_player_bonuses` | 12 |
| 12 | `PlayerMonstersV1` (37) | `original_player_monsters_map`, `player_monsters.rs:63` | `DSIM` 28 | `has_monsters` | 14 |
| 13 | `PlayerMonstersImpV1` (39) | `original_player_imps_map`, `player_monsters.rs:79` | `DSIM` 29 | `has_imps` | 13 |
| 14 | `PlayerMonstersMapScaleV1` (42) | `original_player_map_scale_map`, `player_monsters.rs:97` | `DSIM` 30 | `has_map_scale` | 5 |
| 15 | `PlayerMonstersHeightsV1` (46) | `original_player_heights_map`, `player_monsters.rs:114` | `DSIM` 31 | `has_heights` | 21 |
| 16 | `PlayerMonstersDiagonalV1` (50) | `original_player_diagonal_map`, `player_monsters.rs:133` | `DSIM` 32 | `has_diagonals` | 5 |
| 17 | `PlayerMonstersRealMapV1` (56) | `original_player_real_map_map`, `player_monsters.rs:152` | `DSIM` 33 | `has_real_map` | 9 |
| 18 | `PlayerMonstersSpecialsV1` (62) | `original_player_specials_map`, `player_monsters.rs:174` | `DSIM` 34 | `has_specials` | 2 |
| 19 | `PlayerMonstersMoversV1` (69) | `original_player_movers_map`, `player_monsters.rs:194` | `DSIM` 35 | `has_movers` | 9 |
| 20 | `PlayerMonstersE1M1V1` (78) | `original_player_e1m1_map`, `player_monsters.rs:216` | `DSIM` 36 | `has_e1m1` | 5 |
| 21 | `PlayerMonstersBarrelsV1` (87) | `original_player_barrels_map`, `player_monsters.rs:235` | `DSIM` 37 | `has_barrels` | 9 |
| 22 | `PlayerMonstersLevelV1` (96) | `original_player_level_map`, `player_monsters.rs:261` | `DSIM` 38 | `has_level` | 7 |
| 23 | `PlayerMonstersEpisode1V1` (102) | `original_player_episode1_map`, `player_monsters.rs:290` | `DSIM` 39 | `has_episode1` | 33 |
| 24 | `PlayerMonstersEpisode1V2` (109) | `original_player_episode1_v2_map`, `player_monsters.rs:325` | `DSIM` 40 | `has_episode1_v2`, `has_teleport`, `has_baron`, `has_boss_death`, `has_hard_skill`, `has_bite_on_lunging_body` | 18 |
| 25 | `PlayerMonstersEpisode1V3` (119) | `original_player_episode1_v3_map`, `player_monsters.rs:346` | `DSIM` 41 | `has_sound_records` | 13 |
| 26 | `PlayerMonstersEpisode1V4` (127) | `original_player_episode1_v4_level_at`, `carried_start.rs:443` | `DSIM` 42 | `has_carried_start` | 5 |
| 27 | `PlayerMonstersEpisode1V5` (137) | `original_player_episode1_v5_level_at`, `carried_start.rs:478` | `DSIM` 43 | `has_wrapping_intercept` | 2 |
| 28 | `PlayerMonstersEpisode1V6` (145) | `original_player_episode1_v6_level_at`, `carried_start.rs:512` | `DSIM` 44 | `has_easy_skills`, `has_monster_escape_witness` | 6 |
| 29 | `PlayerMonstersEpisode1V7` (152) | `original_player_episode1_v7_level_at`, `carried_start.rs:537` | `DSIM` 45 | `has_nightmare` | 8 |
| 30 | `PlayerMonstersEpisode2V1` (158) | `original_player_episode2_v1_level_at`, `carried_start.rs:570` | `DSIM` 46 | `has_lines` | 6 |
| 31 | `PlayerMonstersEpisode2V2` (163) | `original_player_episode2_v2_level_at`, `carried_start.rs:597` | `DSIM` 47 | `has_things` | 18 |
| 32 | `PlayerMonstersEpisode2V3` (171) | `original_player_episode2_v3_level_at`, `carried_start.rs:627` | `DSIM` 48 | `has_episode2_monsters` | 13 |
| 33 | `PlayerMonstersEpisode2V4` (177) | `original_player_episode2_v4_level_at`, `carried_start.rs:663` | `DSIM` 49 | `has_bite_on_shadowed_body` | 2 |

Three facts about this table decide how a fold goes:

- **The policies are one chain.** Each of the 36 `has_*` predicates is a `matches!` list whose members are exactly its first wire and every later one (counted: "36 of which 36", `fold_census.py policies`). No predicate is true for an older wire and false for a newer one, so wire 33 answers true to all of them.
- **There is an older layer underneath.** A second enum, `Profile` (`crates/doom-sim/src/lib.rs:211-255`), has 21 variants with 10 `uses_*` predicates. Twenty of them are the profiles of the milestones before the wires (`DSIM` 1 to 20); the twenty-first, `OriginalDemon`, is the family all 33 wires run in (the only assignment is `original_registry.rs:2399`). Those twenty are a different world model from the wires, not narrower versions of them: unbound bodies, fixed rosters and rooms that are not WAD maps ([§4.2](#42-the-layers-under-wire-23)).
- **Wires 30 and 31 have no session.** They have no `Configuration` and no `DSES` version; only tests and examples construct them.

### 1.2 How many places branch on a policy

Counted with `fold_census.py sites` and `variants`; the tool's opening comment says how production is told from test.

| What | Production | Test |
| --- | ---: | ---: |
| Calls of a `has_*` predicate (wires) | 289 | 99 |
| Calls of a `uses_*` predicate (the older `Profile`) | 136 | 1 |
| `OriginalExecutionProfile::X` named outside the enum's own definition | 240 | 121 |
| `Profile::X` named outside its definition | 179 | 67 |
| `Configuration::X` (the session, `doom-game`) | 33 | 26 |
| `Layout::X` (the `DSES` layouts, `session/state_v2.rs:70`) | 31 | 0 |
| `SessionConfig::X` (`doom-render`) and `ChainMode::X` (`doom-sound`) | 19 and 18 | 5 and 26 |

- All 425 predicate calls are in `crates/doom-sim`, in 36 production files. `doom-game`, `doom-play`, `doom-render` and `doom-sound` call no predicate; they choose an enum variant instead.
- By the wire that introduced the predicate, the 289 split as 165 for wires 2 to 22, 85 for wires 23 to 29 and 39 for wires 30 to 33 (sums of the Sites column above).
- No production code branches on the number `wire_id()` returns; it is written into captures (`snapshot.rs:854`) and compared by the reader (`diagnostic.rs:1138`).
- **Proxies.** Some branches ask a stored value instead of the policy: `world.episode.is_some()` or `is_none()` stands for "wire 32 or later" at 12 places (counted: `grep -rn "episode.is_some()\|episode.is_none()" crates/doom-sim/src`, files named `*_tests.rs` left out), and `world.episode1`, `checked_arithmetic`, `episode2_lines`, `wrapping_intercept` and `teleport` do the same for other wires; those were not counted. These do not appear in the 425 and a fold has to find them by reading. They are the branches most likely to be missed ([§10](#10-risks), risk 2).
- **What was not counted:** the size of the code behind each site. A site is one `if`; the older behaviour on its false side may be one line or a function.

### 1.3 Format versions and their readers

| Format | Versions | What a version is tied to | Readers | Who uses them |
| --- | --- | --- | --- | --- |
| `DSIM`, the canonical capture | 1 to 49 | The policy: wire N from 7 to 33 writes `DSIM` N+16, wires 2 to 6 share 22, wire 1 is 21 (`snapshot.rs:744-840`, `:1377-1380`). The header carries the wire id and a context string | One shared decoder behind 30 thin entry points, `diagnostic.rs:147-545` and `:622`; `DSIM` 1 to 19 have a writer and no reader | Tests, examples, tools, and `DSES` |
| `DSES`, the saved session | 1 to 6 | One `Configuration` each; embeds `DSIM` 42, 43, 44, 45, 48 and 49 | `session/state.rs` (version 1, 897 lines, its own implementation); `state_v2.rs` (1,181 lines, the implementation versions 2 to 6 share); `state_v3.rs` to `state_v6.rs` (67, 103, 127 and 106 lines of delegation) | Tests and fuzz targets. **`doom-play` neither writes nor reads a `DSES`** |
| `DDSP`, the display state | 1 to 6 | The session configuration, not a wire | One module each: `d_display.rs`, `d_display/session.rs`, `finale_melt.rs`, `pause.rs`, `episode.rs`; later versions wrap the earlier structs | Embedded in `DSES` |
| `DSND`, the sound state | 1 to 4 | The session configuration | `state.rs`, `chain_state.rs`, `chain_melt.rs`, `chain_pause.rs` in `doom-sound` | Embedded in `DSES` |
| Demo (`.lmp`) | The original's version 110 | Nothing of ours: no wire, no mode | Six admission variants of one reader, `crates/doom-sim/src/demo.rs:161-486` | `doom-play`, every real-map tool |

Line counts are `wc -l` of the files named.

### 1.4 Tests, golden files, CI steps and tools that name a wire or milestone

Counted with `fold_census.py labels`, `lines` and `reference`. A label is a wire or milestone name in the file's own name (`wire33`, `m3h9c`, `m6a2`, `audit1`, `dses6`, `e2m4` and the like).

| Where | Files with a label | Lines | Of those, not `wire33` |
| --- | ---: | ---: | ---: |
| Tests and examples in `crates/` | 191 | 75,490 | 186 files, 74,148 lines |
| `tests/support` | 45 | 16,326 | all |
| Fuzz targets | 27 | 1,854 | 25 files, 1,783 lines |
| Tools outside `tools/reference` | 41 | 8,165 | 39 files, 7,986 lines |
| `tools/reference` | 266 | 59,938 | 263 files, 59,663 lines |
| Production modules in `crates/` | 5 | 1,661 | all (`e1m1_rules.rs`, `episode1.rs`, `episode2_floors.rs`, `episode2_monsters.rs`, `episode2_movers.rs`) |

For scale, the tracked Rust is 92,501 production lines and 176,720 test lines; `doom-sim` alone is 54,596 and 84,120.

- **Golden files.** `tests/reference` holds 8,846 files and 596,230,188 bytes. 82.2% of the bytes (490,357,689, in 5,597 files) are the `m3a` to `m3f` families: fixtures of the profiles before the wires. The seven `wire27` to `wire33` families are 1.7% (10,422,086 bytes).
- **CI.** `.github/workflows/rust.yml` has 8 jobs and 155 steps, 147 of them named (`grep -c "^ *- name:"`). 63 step names carry a wire, milestone, `DSIM`, `DSES`, episode or audit word (`grep -n "^      - name:" .github/workflows/rust.yml | grep -ciE "wire|\bm[0-9]|episode|audit|DSIM|DSES|policy"`). Four of the nine checks the ruleset "protect master" requires carry a milestone in their name: `M5a genuine renderer`, `M5b genuine status bar, HUD and input`, `M5c genuine sound`, `M6a genuine session` (read with `gh api repos/Copgunn/mutara/rulesets`).
- **Fuzz targets.** 84 files in `fuzz/fuzz_targets` (`ls | wc -l`). Sorted by file name and header comment, not by reading each body: 24 are format readers, 4 for the formats in use (`wire33_dsim49`, `wire33_dses6`, `m7a_session_ddsp6`, `m7a_session_demo`) and 20 for older versions; about 45 drive an older wire or profile; 15 depend on no policy.
- **Examples.** 78 across the crates (`ls crates/*/examples/*.rs | wc -l`). CI runs many of them as asserted checks; which wire each runs on was not tabulated.

### 1.5 Tools and build scripts

- **Two build scripts write second copies of test harnesses.** `crates/doom-sim/build.rs` (137 lines) copies `src/wire32_genuine_tests.rs` (1,174 lines, 24 tests) with stated text replacements, keeping 20 tests and dropping 4 (its `KEPT` and `DROPPED` lists). `crates/doom-game/build.rs` (196 lines) copies `tests/m7a_session.rs` (3,021 lines, 30 tests) the same way, keeping 8 and dropping 22. Both exist so that wire 33 could reuse wire 32's harnesses without editing a file on master.
- **Earlier wires did the same by hand.** `crates/doom-game/tests` holds a session harness per configuration (`m6a_session.rs`, `m6a2_wire27.rs`, `wire28_session.rs`, `wire29_session.rs`, `m7a_session.rs`), and `crates/doom-sim/src` holds a `wireNN_tests.rs` and a `wireNN_genuine_tests.rs` per wire from 24 on. They were not compared with each other here.
- **The tools are a chain, and the newest link needs every older one.** The independent `DSIM` 49 encoder `tools/reference/level_snapshot_wire33.py` (51 lines) imports `level_snapshot_wire32`, which imports `wire31`, `wire30`, `wire29`, `wire28`, `wire27`, `m6a`, `m5c`, `m4b` and `level_snapshot.py` (1,260 lines). The genuine-engine builder `e2_build.py` imports `m6b_build`, `m6a_build`, `m5c_build`, `m5a_build` and `m3h9c_build` (read from each file's `import` lines). **The milestone-named tools cannot be deleted with their wires**; they would be kept as they are or flattened, which is new work.
- **No local tool takes a policy flag.** Each real-map tool is bound to one wire by the Rust example or test target it builds. `tools/local/wire33_play_check.py` is `m7a_play_check.py` with one target name replaced.

### 1.6 Lines that exist only to serve old wires

"Only" is decided from names and from who calls what; no compiler or coverage tool was run for it.

| Group | Lines | How decided |
| --- | ---: | --- |
| The selection machinery: the two enums, `wire_id`, `context_schema`, the 36 `has_*` and 10 `uses_*` bodies | about 1,210 | The ranges `original_registry.rs:9-1060` and `lib.rs:211-300` |
| Constructors with no caller outside tests, examples and tools: wires 2 to 23, 30 and 31 | about 310 | No non-test caller found for each name |
| The 29 `DSIM` reader entry points other than version 49, and the version-to-wire map `Diagnostic::policy()` | about 530 | `diagnostic.rs:147-545`, `:622`, `:841-1000` |
| `DSES` versions 1, 3, 4 and 5 | 1,194 | `wc -l` of `state.rs`, `state_v3.rs`, `state_v4.rs`, `state_v5.rs` |
| **Production, clearly old-only** | **about 3,250** | 3.5% of the 92,501 production lines |
| Test, support, example and fuzz files labelled for a wire or milestone other than wire 33 | 92,257 | 74,148 + 16,326 + 1,783, the table of §1.4 |
| Tools labelled for a wire or milestone other than wire 33 | 67,649 | 7,986 + 59,663; but see §1.5: much of it is still imported |

**Not decided:** the older behaviour behind the 425 predicate sites; 13 modules of the older profiles that the wires' loader also passes through (5,142 lines, among them `perception.rs`, `pursuit.rs` and `demon.rs`); 70,826 lines of test files with no label in their name; and which golden family is read by exactly which test.

## 2. What is reachable

- **`doom-play` selects exactly two policies.** `crates/doom-play/src/main.rs:620-637`: Episode 1 calls `GameData::load_wire29_session` (wire 29, `Configuration::FinaleAndMeltWire29`); Episode 2 calls `load_episode_session_bite_on_shadowed_body` (wire 33). Episodes 3 and 4 are refused.
- **It reads and writes none of our formats.** It writes original-format demos and a text input log. No `DSES`, `DDSP`, `DSND` or `DSIM` reader is called from `crates/doom-play/src` or `crates/doom-game/src/app` outside tests.

| Policies | Who can construct them |
| --- | --- |
| 29 and 33 | `doom-play`, and tests |
| 24, 25, 26, 27, 28, 32 | Public functions of `doom-game` that no shipped program calls (`GameData::load`, the four older `Configuration` variants, `EpisodeSession`), and tests |
| 1 to 23, 30, 31 | Tests, examples, fuzz targets and tools only |
| The 20 profiles before the wires | Tests, examples, fuzz targets and tools only: no crate other than `doom-sim` names one of their constructors |

So 25 of the 33 policies, and all 20 older profiles, exist for tests and old evidence. Six more are public API with no shipped caller. Of the six `Configuration` variants, two are reachable.

## 3. Episode 1 under wire 29 and under wire 33

Found by reading every call of the four predicates that are true for wire 33 and false for wire 29 (`has_lines`, `has_things`, `has_episode2_monsters`, `has_bite_on_shadowed_body`) and of the values the newer constructors alone set (`world.episode`, `episode2_lines`, `game_mode`, `texture_heights`). **None of this section was run**, except where a record is cited.

### 3.1 What differs on Episode 1 content

| # | Behaviour | Wire 29 | Wire 33 | The original | Sites |
| ---: | --- | --- | --- | --- | --- |
| 1 | A Demon's or Spectre's bite on a player holding partial invisibility | Refuses the tic | Plays it | Plays it: `A_SargAttack` p_enemy.c:935-948, the sphere's `MF_SHADOW` p_inter.c:300-305. **Wire 33 agrees** | `demon.rs:116`, `:133-142`. Run: [WIRE33 §3](validation/WIRE33.md). 5 of Episode 1's 9 maps have a sphere and a biting monster at every skill ([E2M4 note](E2M4_REFUSAL_INVESTIGATION.md)) |
| 2 | A thing blocks a rising plat of specials 20 or 22 | Refuses at the blocked tic | Plays the blocked tic (p_plats.c:73-79), then refuses on the next at the read of a `low` the original never wrote (p_plats.c:108-109, 185-195) | Plays on from memory it left undefined. **Wire 33 follows it one tic further**; both end in a refusal | `movers.rs:1256-1340`. These specials are on E1M3, E1M5, E1M7 and E1M9 by the M4a census (`docs/M4A_REFERENCE_INVESTIGATION.md:426-427`) |
| 3 | The player uses an S1 or D1 line, and a monster his shot wakes in the same phase is blocked with that line alone in `spechit` | Sets `DI_NODIR` | Keeps `movedir` | Keeps `movedir`: p_enemy.c:310-313, p_switch.c:211-212, p_doors.c:477-482. **Wire 33 agrees** | `pursuit.rs:294-303` branches on `world.episode`, which only wires 32 and 33 set. **Read, not run: no genuine item builds it** |
| 4 | A monster whose target was freed reaches `A_FaceTarget` | Would `unwrap` a missing actor (`monsters.rs:374`): a panic, not a refusal | Refuses with `FreedReadOf(FaceTarget)` | Reads freed zone memory, p_enemy.c:789-794 | `lifecycle.rs:1790-1798`. Whether Episode 1 can reach it on skill 4 or with `-respawn` is **not established**; no item was found |

Row 3 is a **documentation finding**. [COMPATIBILITY](COMPATIBILITY.md#silent-divergence-in-wires-30-and-31-a-line-crossed-or-cleared-outside-a-monsters-own-turn) gives the second case of that gap to wires 30 and 31 only. The code shows the branch that fixes it is taken only when the world records an episode, so every earlier wire that admits a player's use, a shot and a monster's pursuit takes the old path, wire 29 among them. It stays a reading until a genuine item is built (decision AC16).

### 3.2 What is equal, or differs only in how it is recorded

- **Equal on both:** the bite's damage cap on a sector of special 11 (fixed by wire 28); the `INT_MIN` operand refusal (wire 27); the block walk's overshoot; the THING-loading stop and the hard-death scream (wire 25); `A_BossDeath` on E1M8; every bound.
- **Recorded differently, same play:** the capture layout (`DSIM` 49 holds the colour map of the light visor, which is on E1M5 and E1M6, and two more boss-death outcome codes); a freed read is `FreedReadOf(kind)` where wire 29 says `FreedRead`; the app's end-screen text for that error (`crates/doom-game/src/app/mod.rs:923-928`).
- **Unreachable on Episode 1:** every Episode 2 special, thing and monster. Wire 33's load rules are wire 26's plus specials; the two clauses they change both relax (`mover_rules.rs:526-544`, `:689`). The M4a census lists none of the added types on Episode 1.

### 3.3 Would wire 33 refuse anything wire 29 admits?

- **From the code: no, in registered and retail mode.** Each refusal that exists only in wire 33 was checked: the texture and model refusals of Episode 2's floor specials, the 17th concurrent button, the sector walk's visit budget, the strength overflow, the episode check. None can fire on Episode 1's maps.
- **One regression exists outside the shipped path.** Wire 33's constructor refuses shareware data (`Wire30Stop::GameMode`, `carried_start.rs:663-713`); wire 29's takes no game mode, and the original plays shareware with the Episode 1 switch list (p_switch.c:107-148). The session cannot select shareware today (`session/mod.rs:146-151`), so nothing shipped changes (decision AC14).
- **From a record: 61 runs.** Policy 32 played the 61 Episode 1 recordings in retail mode at their own skill: 196,833 captures, all equal to the genuine engine, 0 stops ([WIRE32 §6](validation/WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings)). Policy 33 differs from 32 in row 1 alone.
- **Measured here: 18 runs.** Nine of those recordings again at their own skill and, for the first time under a policy later than 29, on skill 4: 47,456 captures equal in each, 0 stops, 13 genuine respawns on skill 4 ([§5.2](#52-the-sample-measured-here)).
- **Not established:** Episode 1 under policy 32 or 33 in registered mode, on skills 0 and 1, with `-respawn` or `-fast`, in the remaining recordings on skill 4, at the session level (finale, melt, pause, sound, frames), and on any hand-played recording.

### 3.4 The session

`Configuration::FinaleAndMeltWire29` and `EpisodeSessionBiteOnShadowedBody` differ beyond the policy (`crates/doom-game/src/session/finale_melt.rs:72-291`, `session/mod.rs:296-306`, `:839`):

- The episode session's loader refuses any episode but 2, and its data check refuses data of another episode.
- It builds each level with the texture table and the game mode; wire 29's constructor takes neither.
- Its finale, its display pause and its sound pause are the episode forms (`start_episode`, `new_session_pause_episode`, `new_pause_episode`). The M7a harness has a test named `the_finale_starts_episodes_1_and_2_and_episode_2_waits_1648_tics`, so the finale already knows Episode 1.
- **Its demo reader differs in behaviour.** Episode 2 reads a demo with `parse_demo_episode`, which clamps the header's skill, episode and map as `G_InitNew` does (g_game.c:1379-1412). Episode 1 reads with `parse_demo_episode1_v4`, which refuses an out-of-range byte (`crates/doom-sim/src/demo.rs:259-294`, `:463-494`). Here the Episode 2 session is the more vanilla of the two (decision AC14).

An Episode 1 session over wire 33 therefore needs the loader and the data check widened to episode 1, `level_at` passing the texture table and the mode, and a choice of demo reader. Whether it also needs a new configuration and a new `DSES` version is decision AC4.

## 4. What one vanilla profile would be

### 4.1 Wire 33's behaviour, exactly

Because the predicates form one chain, "the vanilla profile" has a precise meaning: every `has_*` predicate true, every proxy set as wire 33 sets it. Nothing in its behaviour needs deciding for the fold itself. What needs deciding is what it is *called in bytes*:

- **Keep the bytes.** A capture of the vanilla profile stays `DSIM` version 49 with the profile word 33 and the context string `PLAYER-MONSTERS-EPISODE2-4-v1` (`docs/STATE_FORMAT.md:2745-2762`). Every golden already made for wire 33 stays valid byte for byte, and wire 32's stay comparable through the three-value put-back that exists.
- **After the fold a `DSIM` version means a layout, not a behaviour.** This is what removes the cost the owner is asking about. Expected captures come from the genuine engine through an independent encoder, never from Rust. A behaviour fix makes the Rust side equal a golden it used to refuse or differ from; the golden does not move. The wire numbers existed to keep *older Rust behaviour* reproducible, and that is the one thing a fold gives up, in exchange for a tag ([§7](#7-how-old-proofs-stay-citable)).

### 4.2 The layers under wire 23

- **The 20 profiles before the wires, and wires 1 to 16,** run on synthetic worlds: unbound bodies, fixed rosters, single walled rooms, a corner-jump refusal that the real-map path does not have (`player_map_scale.rs:99-113`). A fold cannot turn them into settings of the vanilla profile. It can retire them, with their fixtures and tools pinned at a tag, or leave them as a frozen fixture library that nothing new touches.
- **Wires 17 to 22** are the real-map policies before Episode 1; their behaviour is a restriction of wire 33's, with gaps of their own that COMPATIBILITY lists.
- **Whether their scenarios would pass under wire 33 was not tested.** The C functions those scenarios compare are still in the vanilla profile. Whether each synthetic room loads under wire 33's load rules, and plays equal, is a question for a census run in CI before anything is deleted (risk 3).

### 4.3 What in wire 33 is still not the original

Wire 33 has **no documented silent divergence**. What it has is refusals: a tic or a load the original would play (often into undefined memory) and the port stops at, state kept. Grouped, there are 27 kinds; the full list with sites is in the survey notes this investigation used, and COMPATIBILITY stays the home of each. The ones a profile design has to know about:

| Kind | Examples | Rust | The original |
| --- | --- | --- | --- |
| A genuine static limit reached | The 129th intercept of a trace; the 9th `spechit`; the 31st plat or ceiling; the 17th button | `player_map_scale.rs:1078`; `line_triggers.rs:136-150`; `mover_rules.rs:28-32`; `use_lines.rs:168-193` | Overflows unchecked (p_maputl.c:544, p_map.c:242-243) or calls `I_Error` (p_plats.c:290-297, p_switch.c:164-180) |
| A project bound stricter than the original | 1,024 actor slots; heights beyond 1,024; the 8,192 span | `player_map_scale.rs:25` and the load rules | Bounded only by the zone, z_zone.c:220 |
| Undefined behaviour in the original | A freed mobj read (six readers); a blocked stair or plat; a strength counter at `INT_MAX`; wrap classes of `P_InterceptVector` no item evidences | `lib.rs:354-376`; `movers.rs:1256-1373`; `episode1.rs:361-384`; `intercept_vector.rs` | Reads or computes past what C defines |
| Not built | Shareware and commercial data; netgame and deathmatch; the save command | `lines.rs:97-110`; `demon_expanded_map.rs:94-97`; `session/mod.rs:61` | Plays them |

### 4.4 Room for a limit-removing profile

The first two rows of that table are *limits*; every `has_*` predicate is *history*. They are different kinds of thing, and keeping them apart is what stops per-wire branching from coming back:

- **History gets no switch.** After the fold there is no predicate to ask. A new behaviour is simply added.
- **Limits get one value.** A single limits value, fixed when a simulation is built, with a named field for each genuine table size (`MAXINTERCEPTS` 128, p_local.h:154; `MAXSPECIALCROSS` 8, p_map.c:67-69; `MAXPLATS` and `MAXCEILINGS` 30, p_spec.h:306 and :518; `MAXBUTTONS` 16, p_spec.h:244; `MAXLINEANIMS` 64, p_spec.c:141) and for each project bound. The vanilla profile is one constant of that type. A limit-removing profile is another constant, plus a short named list of what happens where the original overflowed.
- **Where it is recorded.** In the capture's context string beside the layout version, so a capture says which limits it ran under without a new version per behaviour.
- **The renderer's limits are separate.** `MAXVISPLANES`, `MAXOPENINGS`, `MAXDRAWSEGS`, `MAXVISSPRITES` and the 32 solid segments live in `doom-render`, which already reproduces the two silent drops and refuses the three that are `I_Error` or overflow (`crates/doom-render/src/lib.rs:128-140`). They would be a second limits value, owned by the renderer.

This is a direction, not a design; nothing was built or tried (decision AC14 keeps it out of the fold's first steps).

## 5. The evidence re-run

### 5.1 What each record claims and whether it needs running again

"Local" means it reads the IWAD or the owner's recordings and can never run on GitHub. Durations are **from the records**, with the job count the record states.

| Records | What they claim | Under one profile | Recorded cost |
| --- | --- | --- | --- |
| M3D3J, M3F1 to M3F3, M3F5 | The profiles before the wires equal compiled C functions on synthetic rooms | **Not re-run: no such world in the vanilla profile.** Pinned at the tag | In CI: the 65-command suite, 785 s at two workers (M4A.md:1102), 1,699.7 s of command time in sequence (`tools/reference/source_suite_durations.json`) |
| M3F4, M3F6, M3F8, M3F9, M3G1, ZSTD_WEAPON_MAINTENANCE, the three `*_IWAD_COUNTS` | Identity tables, lifetime and provenance APIs, timings, storage, counts | **Not a policy claim.** Stays, unless the code it tests is removed with a profile | Nothing local |
| M3F7, M3G2 to M3G11, M3H1 to M3H9B (wires 1 to 21) | Each wire equals the C on its own synthetic scenarios | **Pinned at the tag.** The behaviour is exercised again by the real-map and synthetic-WAD evidence of later records; that is a judgement from the record headers, not a scenario-by-scenario comparison (risk 3) | In CI today |
| M3H9C (wire 22) | The first whole-engine comparison: six synthetic scripts in CI, five real E1M1 recordings locally | Synthetic: carry forward in CI. Real: the five recordings are among the 61 | CI steps measured alone at 19.7 s, 17.3 s and 37.4 s (M3H9C.md:300-302) |
| M4A, M4B (wires 23, 24) | Episode 1's mechanisms on 23 synthetic WADs in CI; the 61 real-map recordings locally | Synthetic: carry forward in CI with `DSIM` 49 goldens. Real: **re-run**, in the matrix of §5.3 | M4A's 35 real runs: 3,581 s (M4A.md:1104). M4B's 61: no duration recorded |
| M4P | The instruction-count gate | Stays, with a new baseline (risk 8) | A CI job of 2 min 17 s (run 50455836855) |
| M5A (wire 24) | The renderer's frames equal the original's on 48 synthetic rooms and on the 61 recordings at two screen sizes | Synthetic: CI. Real: **re-run** | 32 min 49 s at no more than 2 C jobs, machine idle (M5A.md:601) |
| M5B (wire 24) | Status bar, HUD and input on 59 items and the 61 recordings | Synthetic: CI. Real: **re-run** | 3,260 s at two jobs (M5C.md:2410) |
| M5C (wire 25) | Sound logic and mixer on 64 items and the 61 recordings; 13 hand sessions | Synthetic: CI. Real: **re-run** | At two jobs: 1,348 s, 5,151 s and 4,178 s for the three real-map steps, 684 s for the 13 sessions (M5C.md:2407-2409, :2412) |
| M5D | App fixes; 44 hand sessions replayed | App tests stay. Hand sessions: **re-run** | About 730 s for 13 of them (M5D.md:629) |
| M6A (wires 26, 27) | The level chain, intermission, finale and melt on real maps: 122 single runs, 18 chains, hand sessions | **Re-run** | 6 h 30 min at two jobs (03:55 to 10:25, M6A.md:32-36), then 2 h 57 min of Rust gates (11:53 to 14:50, M6A.md:106) |
| WIRE27, WIRE28, AUDIT1 | Eight wrap items; the easy skills and E1M7 on skill 3 on real maps; the certificate audit | Synthetic: CI. Real: **re-run**. The halves that show an older wire refusing or diverging are pinned | No duration recorded for any real-map batch |
| WIRE29 | Nightmare, respawn, fast and the pause: 19 + 24 + 14 synthetic items; 305 simulation-level real runs, 61 pause runs, 6 hand recordings | Synthetic: CI. Real: **re-run** | 4 h 21 min with up to five jobs, machine not idle; the first complete run took 8 h 42 min (WIRE29.md:236-238) |
| WIRE30, WIRE31 | 46 and 35 synthetic items, 9 frame items | **Not yet run under wire 33:** wire 30's 25 own items and wire 31's 22 own items run only under their own wires. Carry forward in CI | Minutes, on GitHub |
| WIRE32 | 53 synthetic items; 448 Episode 2 real runs; the Episode 1 control; a limits census | Items: **already run under wire 33** (17,264 captures, WIRE33.md:47). Real: re-run or covered by the session matrix. The census reads the genuine engine only | 13,185 s for the 448 and 2,843 s for the control, both at five jobs (WIRE32.md:203, :227) |
| M7A_SESSION | The Episode 2 session on 16 items and a 488-run real-map matrix; three hand recordings | Items: **already under wire 33**. Matrix: **not re-run for wire 33** by the owner's ruling AB4 | First runs 28,544.9 s (four invocations at two jobs, one at one); a replay against kept genuine output 8,805.7 s at two jobs (M7A_SESSION.md:120-121) |
| WIRE33 | Two shadow-bite items; the owner's four Episode 2 recordings | **Already there** | 97 min 24 s and 15 min 53 s (WIRE33.md:70, :195) |
| BLOCKMAP_CORNER | Two scenes repeated on wires 7 to 25 | One run on the vanilla profile, in `cargo test` | Nothing local |

Two things this table shows that the plan must not lose:

- **Episode 1's frames, sound and mixer were last compared on real maps under wires 24 and 25.** Wire 29 re-ran the real maps at the simulation level and the session's game columns only (WIRE29.md:304-305). A re-run that only repeats wire 29's batch would leave them on wires that no longer exist.
- **One matrix can replace six records' real-map batches.** The Episode 2 session tool compares session rows, captures, sound rows and frames at both screen sizes in one run per recording. Given Episode 1, the same tool covers what M5A, M5B, M5C, M6A, WIRE28 and WIRE29 each ran separately.

### 5.2 The sample measured here

One sample, to give the scaled figures below a measured anchor and to try Episode 1 on skill 4 under a later policy.

- **What ran:** `tools/local/episode_real.py --episode 1 --mode retail --only <nine names> --jobs 2 --no-cache --measure`, once with `--kind own` and once with `--kind skill4`. The nine recordings are the walk of each map (`E1M1_WALK`, `E1M2_M2WALK` to `E1M9_M9WALK`): 47,456 demo tics of the 61 recordings' 158,966. The Rust side is policy 32 (`crates/doom-sim/examples/episode_real.rs:199`); the genuine side is the strict build, run fresh for every recording, nothing kept from an earlier run.
- **Where and when:** master `53064c95` with this note's two files added, 2026-12-19 09:14 to 09:56 PST; repository and work folder on the Linux filesystem (`~/src/DOOM`, `~/scratch/fold`); a scratch copy of the IWAD. Nothing else heavy ran: the only other work on the machine was the reading and counting commands of this note and a few GitHub queries, so this is a sizing figure and not a benchmark.

| Kind | Runs | Captures compared | Equal | Typed stops | Genuine respawns | Wall time (the tool's `--measure`) | Seconds a tic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `own` | 9 | 47,456 | 47,456 | 0 | 0 | 1,078.9 s | 0.0227 |
| `skill4` | 9 | 47,456 | 47,456 | 0 | 13 | 1,443.0 s | 0.0304 |

- Both exited 0 with "0 failures". Memory: peak summed Pss 202 MiB, lowest `MemAvailable` 10,987 MiB of 11,963 MiB, no swap.
- **What it shows:** on these nine recordings policy 32 equals the original on skill 4, corpse respawns included. **What it does not show:** policy 33 (one rule later), the other 52 recordings, registered mode, the session level, or any recording that reaches a shadow bite.
- **How it is used below:** as the rate for batch 2, and as a check that the Episode 2 session rate (0.0275 s a tic) is of the same order as Episode 1's simulation-level rate. The nine recordings are longer than the average (5,273 tics each against 2,606), so per-run start-up cost is under-weighted when the rate is applied to all 61.

### 5.3 The batches, their sizes and an order that can stop

Rates used for scaling, all from the records: the Episode 2 session matrix first ran at 28,544.9 s for 1,038,506 tics, **0.0275 s a tic** with a fresh genuine side, and replayed at 8,805.7 s, **0.0085 s a tic**, against kept genuine output (M7A_SESSION.md:120-121). Hand recordings replayed at between 0.026 and 0.076 s a tic (789 s for 30,401 tics, M7A_SESSION.md:301; 953 s for 18,920, WIRE33.md:195; 5,844 s for two copies of 38,294, WIRE33.md:70). The 61 Episode 1 recordings hold 158,966 demo tics (the sum of `tics` in `tests/reference/m4b_real_results.json`). Episode 1's maps may cost more or less a tic than Episode 2's; **every figure in this table is scaled, not measured**, except where it says so.

| # | Batch | Size | At two jobs | Where |
| ---: | --- | --- | --- | --- |
| 1 | Carry-forward census: every older genuine synthetic item through the vanilla profile against a `DSIM` 49 golden made by the independent encoder | The items of M3H9C, M4A, M4B, WIRE27 to WIRE31 | Not measured. A whole Rust run today is 51 min of wall time and 3 h 3 min of job time (run 50455836855) | **GitHub** |
| 2 | Episode 1, simulation level, the pre-check: kinds `own`, `skill4` and `both` of the 61 recordings, retail | 183 runs, 476,898 tics | 3 h to 4 h, scaled from the sample's two rates; one kind is 60 to 81 min | Local |
| 3 | Episode 1, session matrix: 9 kinds, both modes, every stream, frames at sizes 10 and 11 | 1,098 runs, 2,861,388 tics | About 21 h 50 min with a fresh genuine side. One kind in one mode, the unit that can stop and resume: about 73 min | Local |
| 4 | Episode 1 chains (the nine of M6A, both modes) | 18 runs, 181,632 tics (M6A.md:38-45) | About 1 h 25 min | Local |
| 5 | Episode 1 hand recordings: the 86 sessions, 293,471 session tics, of M5C, M5D, M6A, WIRE28 and WIRE29 | 86 runs | Between 2 h 5 min and 6 h 15 min | Local, **and only if the owner supplies the files** |
| 6 | Episode 2 session matrix under the final code | 488 runs, 1,038,506 tics | 7 h 56 min fresh (the record's own sum); 2 h 27 min against kept genuine output | Local |
| 7 | Episode 2 hand recordings (four) | 95,514 tics | 2 h 6 min (the sum of the three recorded runs above) | Local, the owner's files |
| 8 | After each deleting step: batches 3, 4 and 6 again, against the genuine output kept from the first run | 4,081,526 tics | About 9 h 40 min each time | Local |
| 9 | Mutation testing of each step's changed lines | Wire 32's 983 mutants took 3 h 42 min of wall time and 66.7 h of shard time on 120 GitHub shards (run 50003714982) | Not scalable from a line count | **GitHub**, with a local pass over the misses |
| 10 | Fuzz campaigns of the readers and targets that change | 601 s a campaign, two a target, in the recent records | About 20 min a target | Local today; CI builds no fuzz target |

- **Total for the Episode 1 step (batches 2 to 5):** about 28 to 34 hours (3 to 4, 21 h 50 min, 1 h 25 min, and 2 to 6 for the hand recordings).
- **Total for the whole staged fold:** that, plus batch 6 once and batch 8 twice: about 56 to 61 hours at two jobs. Without the repeats of batch 8, about 36 to 42.
- **The largest single batch is 3.** Run as the Episode 2 matrix was, two kinds in both modes at a time, its largest invocation is about 4 h 50 min. Run one kind and one mode at a time it is 18 units of about 73 minutes.
- **An order that can stop:** 1 (GitHub, while nothing local runs); 2, because it is the cheapest test of whether Episode 1 is equal at all, so a difference is found before the long batch starts; 3, one kind and mode at a time, each unit ending in a JSONL log and a kept genuine digest; 4; 5; then the deleting steps with 6 and 8. The tools already keep genuine output under a content key and refuse to start below 20 GB free on `/mnt/c` (`tools/local/episode_real.py`, `wire29_genuine.py`).
- **A reduced matrix** is decision AC5: `own` and `pause` in both modes and the seven other kinds in retail only is 1,748,626 tics, about 13 h 20 min.
- **Disk.** M4A's kept dumps once took 49 GB and left 16 GB free (M4A.md:1129-1134). The later tools keep digests, not dumps; the sample here kept nothing and ended with `/mnt/c` at 67.3 GB free by the tool's own line, where it began at 67.2.

## 6. Deleted, kept, archived

**The rule about fixtures.** AGENTS.md says "Keep every historical profile, canonical schema and fixture expectation unchanged" and "Preserve historical fixtures, helper bytes, provenance and qualified evidence"; COMPATIBILITY.md:427 says every policy is frozen. The stricter form, that no test or fixture file already on master is edited, is in the investigation notes (for example E2M4_REFUSAL_INVESTIGATION.md:225) and has been applied to every wire since 27. A fold cannot keep "every historical profile". It can keep the part of the rule that protects evidence, stated as: **a file of expected bytes is never edited; it is kept byte for byte, or it is removed whole in the same pull request as its last reader, and the commit before that removal is tagged.** That is checkable: between the tag and any later head, `git diff --diff-filter=M --name-only <tag> HEAD -- tests/reference` must print nothing.

| What | Fold treatment | Why |
| --- | --- | --- |
| The two policy enums, the 46 predicates, the per-wire constructors | **Deleted**; one constructor stays | The point of the fold |
| The older side of each of the 425 predicate branches, and of each proxy branch | **Deleted** | Unreachable once every predicate is true |
| `Configuration` variants 1 to 5 and their loaders in `doom-game` | **Deleted** after Episode 1 moves | No shipped caller |
| `DSES` versions 1 to 5 | **Deleted** with their configurations; the layout code of `state_v2.rs` stays as version 6's implementation | `doom-play` reads none |
| `DSIM` reader entry points for versions 20 to 48 | **Deleted**, each with the tests that read its goldens | Only tests call them |
| `DDSP` 1 to 5 and `DSND` 1 to 3 | **Kept** for now | They are not keyed on a wire, and versions 6 and 4 wrap the earlier structs |
| The two `build.rs` harness copiers and the `generated-harnesses` feature | **Deleted** | The harness they copy becomes the one harness |
| Test files of removed wires that assert an older wire's refusal or its exact bytes | **Deleted whole**, named in the pull request | They test code that no longer exists |
| Genuine-engine comparisons of removed wires (the `wireNN_genuine_tests`, the synthetic WADs and scripts) | **Kept as inputs; re-pointed** at the one constructor with a `DSIM` 49 golden added beside the old one. *(2026-12-19, by the rule as written in AGENTS.md: a comparison that reads the new golden is a new test; the old test goes whole with its reader.)* | The item is evidence about the original, not about a wire |
| Golden encodings in `DSIM` 39 to 48 | **Removed whole** once their reader goes; the genuine dumps and scripts they were made from stay | Superseded by the `DSIM` 49 encoding of the same genuine output |
| The `m3a` to `m3f` fixture families (490 MB) and the `m3g`, `m3h` families (38 MB) | **Removed whole** in the last deleting step, or kept as a frozen library: decision AC7 | No wire-33 code reads them; they are 88.5% of `tests/reference` |
| Tools named for a wire or milestone | **Kept where imported** by the current encoder or builder (§1.5); the rest removed with their CI steps | The chain |
| CI steps for removed wires, and the 65-command suite if the oldest layers go | **Removed** with what they run | A Windows job ran 36.8 of its 45 minutes at one head of #108 (WIRE33.md:147) |
| Evidence records, investigation notes, the archive under `docs/validation/archive` | **Kept, never rewritten**; each record of a removed wire gains one line saying where it can be reproduced | AGENTS.md: archive, do not delete or rewrite |

Git history keeps every removed byte: the repository is public and its history is never rewritten, so a clone does not get smaller.

## 7. How old proofs stay citable

- **There are no tags today** (`git tag -l` prints nothing; the GitHub tag and release lists are empty). Records cite commits and Actions run ids. *2026-12-19:* the annotated tag `wires-1-33` was created and pushed on commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`, master at the merge of pull request #109 (this note). That commit differs from `53064c95` in this note, its index entry in `docs/README.md` and `tools/fold_census.py` only: nothing under `crates/`, `tests/` or `.github/` (`git diff --name-only 53064c95 wires-1-33`). `git ls-remote --tags origin` shows the tag object `d0b364ea9092c2e607c61ea4b7ac45179cff8726` and the commit it points at.
- **One tag is enough, because the wires are cumulative.** Every wire and every older profile exists, frozen as its record describes, at one commit: master before the first pull request that changes a frozen configuration. Today that is `53064c95`. A tag there (say `wires-1-33`) is the last commit at which every claim of every record can be reproduced with the commands in TESTING as they stood.
- **A second tag is worth having** on the commit before the oldest layers are removed, since by then the tools and CI will have changed.
- **What a record then points at.** *(2026-12-19: done in step 1 for the 18 records with work under policies 23 to 32, worded to be true before and after the removal; WIRE33's line says only its parts on those policies are pinned. The records of wires 1 to 22 (M3H9C among them) and of the profiles before them get theirs in the step that removes those layers, if AC7 so rules.)* Each record of a removed wire gets one line under its title: the policy is no longer on master; the record describes the tree at the tag; its commands run in a checkout of the tag. Nothing else in the record changes, so no observation is presented as re-run.
- **COMPATIBILITY.** The [policy table](COMPATIBILITY.md#policies) becomes the history of how the vanilla profile was assembled, each row linking its record and the tag. The per-wire sections that describe a *gap in a frozen wire* become history too: the gap is closed on master and remains true at the tag.
- **The README's figures.** "More than 700,000 real-map tics" and "more than 2,700,000 tics in all" are sums over records of several wires ([how they are summed](validation/M7A_SESSION.md#82-the-readmes-tic-figures-summed-again-with-episode-2-2026-12-18)). After the Episode 1 step the Episode 1 share is replaced by the new matrix's counts, under one profile, and the sum is made again in the new record. The 93 hand-played sessions stay 93 if all are replayed; a session that cannot be replayed (a lost file) would have to be dropped from the figure or kept with the tag's link, which is the owner's call (decision AC6). *2026-12-29:* the README now says "more than 690,000" and "more than 4,500,000"; how each is summed after step 2, with the three lost demos taken out, is in [the step 2 record §9](validation/FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold) and the rulings in [§14.9](#149-the-owners-rulings-on-ad21-and-ad22-and-on-the-distinct-recording-figure-2026-12-29). *Later on 2026-12-29:* with the hand test's two recordings counted it says "more than 700,000" again ([§14.10](#1410-the-owners-rulings-on-ad23-and-ad24-2026-12-29)).
- **Recorded GitHub runs** stay as they are; Actions logs expire on GitHub's schedule, which the tag does not change.

## 8. Recordings and saves

| Kind | Names a wire or version? | After a fold |
| --- | --- | --- |
| Original-format demos (`.lmp`): the 284 committed scripts' recordings, the IWAD's own demos, everything `doom-play` writes | **No.** The header holds the version, skill, episode, map and parameter bytes; the game mode is a word in the file name (`crates/doom-game/src/session/demo.rs:14-21`) | **Readable.** A demo replays under whatever rules the reader has. It replays *further* than before where an old wire refused: an Episode 1 recording that ended at a shadow bite now plays on |
| The owner's hand-played recordings | No; they are `.lmp` files | Readable, and **not in the repository**. Records keep counts only; wire 29's also keeps the first 16 hex digits of each file's SHA-256 (WIRE29.md:294), and wire 33's says the copies' digests equalled the originals' (WIRE33.md:174) |
| `DSES` saved sessions, versions 1 to 6 | **Yes**: each embeds a `DSIM` capture, which names its wire | Version 6 readable. Versions 1 to 5 unreadable once their readers go. **No shipped program writes or reads one**, so no user file is lost; the files that exist are fuzz seeds and test fixtures |
| `DSIM` captures in `tests/reference` | Yes | The bytes stay as long as the file stays; a reader exists only for versions kept |
| `DDSP`, `DSND` | A version, no wire | Readable while their decoders stay |
| `doom-play`'s `--input-log` text | No | Unaffected |

One behaviour to settle with the Episode 1 move: the Episode 1 demo reader refuses an out-of-range header byte where the Episode 2 reader clamps it as the original does (§3.4).

## 9. Mutation and fuzz evidence

- **Mutation results carry over only for lines that survive unchanged.** CI mutates the lines a pull request changes (`--in-diff`, `.github/workflows/mutants.yml:107-110`) in `doom-sim`, `doom-render`, `doom-sound` and `doom-game`. The cumulative count, 17,738 mutants tested ([mutation totals](TESTING.md#mutation-totals)), is a sum over pull requests; it stays true as history at the tag.
- **A fold's diff is mostly removals, but every collapsed branch is a changed line.** Each will be mutated again. How many mutants that makes was not measured: no whole-crate run of `doom-sim` is on record, and `cargo mutants --list` was not run here.
- **Survivor rulings refer to lines that will move.** The 66 argued survivors among wire 32's CI misses (WIRE32.md:419) and the 6 of wire 33 (WIRE33.md:113) are argued by file and line. After a fold they need restating against the new lines, or a fresh run.
- **The local pass matters more than before.** CI's judging set does not run the genuine comparisons that need generated inputs (WIRE32.md:391), so the genuine comparisons catch locally what CI misses: 136 of wire 32's 202 (WIRE32.md:419).
- **Fuzz: 20 reader targets and about 45 simulation targets go with what they drive.** The 4 targets for the formats in use stay.
  - *Added 2026-12-29:* one of the 4, `wire33_dses6`, was retired on this date ([§14.11](#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29)). The `DSES` 6 reader's target is `episode_dses6`, added in step 2, so the targets for the formats in use are still 4.
- **A gap the fold would open.** The targets that fuzz the *simulation* (`player_level`, `player_episode1`, `player_episode1_v2` and the others) drive constructors of wires 24 and earlier. Only the two `wire33_*` targets name a wire 33 constructor, and both are format readers. After a fold nothing would fuzz the simulation unless some of those targets are re-pointed at the one constructor and run again. That count of 45 is from file names and headers, not from reading each target.
- **What the last record says of its own campaigns:** leak detection was on, and the two address-sanitizer campaigns of wire 33 have no captured exit code (WIRE33.md:92). A re-run would capture them.

## 10. Risks

What could change without anyone seeing, and the check that would catch each.

| # | Risk | Check |
| ---: | --- | --- |
| 1 | A collapsed branch keeps the wrong side (425 sites) | The wire 33 tests unchanged; every genuine comparison in CI; a base-against-head run of every example and recording with outputs identical (the method of [WIRE29 §13](validation/WIRE29.md#13-the-frozen-wires-and-the-instruction-counts)); the real-map replays of §5.3 |
| 2 | A proxy branch is missed (`world.episode.is_some()` and the like), so an Episode 1 world takes an old path | Make the stored value non-optional, so the compiler lists every reader |
| 3 | Deleting an old wire's tests removes the only test of behaviour the vanilla profile still has | The carry-forward census (batch 1) before any deletion; a line-coverage comparison of `doom-sim`'s production lines before and after, flagging lines that lose coverage. Neither was run here |
| 4 | Episode 1 plays differently in a way §3 did not find | Batch 2, then batch 3. Per-run end tics compared with wire 29's records: any change must be one of rows 1 to 4 of §3.1 |
| 5 | An Episode 1 recording that used to end at a refusal now runs on, changing counts the README sums | The new record states both counts for every such run |
| 6 | The capture bytes change (the version chain in `snapshot.rs:744-840` is rewritten) | Every `DSIM` 49 golden unchanged and still equal |
| 7 | The demo reader's behaviour changes for Episode 1 | Decided openly (AC14), with the clamp items `CLAMPM0`, `CLAMPM10`, `CLAMPE0` given Episode 1 forms |
| 8 | The instruction-count gate loses its baseline: all nine of its workloads run under wire 24 or an earlier one (`tools/bench_advance.py:439-457`) | Record the same nine inputs under wire 33 at the tag first, then gate each step against that. The rule that the baseline is not re-recorded per wire needs one exception (AC15) |
| 9 | Required check names carry milestone names; renaming a job detaches it from the ruleset | Rename jobs only in a step where the owner updates the ruleset the same day; until then keep the names |
| 10 | A CI step still reads a removed file (`evidence_storage.py verify-git` fetches a baseline commit; `check_docs.py` verifies 20 archive digests) | Each step removed in the same pull request as its inputs; `check_docs.py` resolves 5,987 links and 3,153 anchors and fails on a removed section |
| 11 | Shareware data, which wire 29's constructor accepted, is refused | Nothing shipped selects it; stated in COMPATIBILITY when the constructor goes |
| 12 | The owner's recordings are lost or incomplete, so hand evidence cannot be re-run | Ask for the files before batch 5 and count them against the records; where a record kept a digest prefix, compare it |
| 13 | A real difference from the original that an old wire *refused* now plays silently | None was found (§3.3), but it is the reason batch 2 comes first and the reason the fold adds no behaviour of its own |
| 14 | The fold is used to slip in behaviour changes | Each deleting step's rule: digests equal before and after, no exception |

## 11. The options, costed

Lines are added lines counted as [N11](M6B_REFERENCE_INVESTIGATION.md#rulings) counts (`git diff --numstat` from the merge base, without `tests/reference` and `Cargo.lock`). **Every line figure for future work is an estimate.** For calibration, counted the same way: wire 33 added 3,292 lines to change 26 lines of `demon.rs`; the M7a session added 8,335; wires 30, 31 and 32 added 8,151, 8,272 and 13,080 (`git diff --numstat <merge>^1 <merge>`). Wire 33's ceiling was set at 1,500 lines for the fix alone before it was written (AA5). Machine hours are at two jobs, scaled as in §5.3.

| | (a) Fold everything now | (b) Move Episode 1 only (AA4) | (c) Keep adding wires, fold before Doom II | (d) Staged fold |
| --- | --- | --- | --- | --- |
| Pull requests | 1 or 2 | 1 | 0 now; one new wire per fix; the fold later | 5: rules and tag; Episode 1 on the vanilla session; remove wires 23 to 32; remove the layers under them; names, limits and CI |
| Lines added | 4,000 to 8,000 | 600 to 900 by the AA4 estimate; by wire 33's ratio of ceiling to result, more likely 1,500 to 2,000 | By the last four wires, 3,000 to 13,000 a wire | 600; 2,000 to 3,500; 2,000 to 4,000; under 1,000; 1,000 to 2,000 |
| Lines removed | Up to about 163,000, and 528 MB of fixtures, in one diff | None | None | The same total as (a), in three steps |
| Machine hours | 36 to 42 | 28 to 34 | None now. Later: the same matrices plus Episodes 3 and 4 | 28 to 34 for Episode 1, then about 8 and 10 for the first deleting step, then about 10 for the second |
| Still broken or indebted afterward | Nothing of this kind, if it lands | A seventh configuration, a `DSES` 7, a third harness copier; wires 23 to 32 still refuse the bite; every later fix still costs a wire | Everything listed under "why the owner is asking", growing with each wire; Episode 1 keeps the stop until (b) is done anyway | Nothing after step 3; between steps, only what the next step removes |
| Episode 3 is built on | The vanilla profile | Wire 34 | Wire 34 | The vanilla profile, from step 2 or 3 on |
| Main weakness | One diff that both moves Episode 1 and deletes 160,000 lines: if the matrix differs, nothing says which change did it | Spends the long matrix and leaves the debt | The fold gets larger and its re-run longer with every episode | Five pull requests |

- **"Up to about 163,000"** is the sum of §1.6's rows: 3,250 production, 92,257 test and 67,649 tool lines. It is an upper bound; §1.5 and decision AC7 both reduce it.
- **(b) and (d) cost the same machine time at their first step,** because AA4 was ruled with "its full evidence re-run" and that re-run is the matrix. What differs is what the matrix buys.
- **(a)'s weakness is diagnosis, not size.** The seam in (d) is reachability: after its second step no shipped program can select anything but wire 33, so every later step is a removal of unreachable code that must leave every digest unchanged. That is a much easier thing to prove than (a)'s combined claim.

## 12. Decisions for the owner

**AC1. Which option.** Options: (a), (b), (c), (d) of §11. **Recommendation: (d).** It spends the Episode 1 re-run once, on the profile that stays, and makes every later step a removal whose proof is "nothing changed".

**AC2. The freeze rule.** Today: every policy is frozen forever and stays on master. Options: (a) keep it; (b) "a proof is pinned to a tagged commit": master carries one profile, and the tag carries every older one with its tools. **Recommendation: (b)**, with the wording of §6 for fixtures, written into AGENTS.md, CONTRIBUTING.md, COMPATIBILITY.md and ROADMAP (whose line "the per-milestone policies stay reproducible" then means "at the tag").

**AC3. The tag.** Options: (a) one tag at the last commit before a frozen configuration changes, today `53064c95`, and a second before the oldest layers go; (b) one tag per wire. **Recommendation: (a)**, named `wires-1-33`; the wires are cumulative, so one commit holds them all. The owner pushes it, or says the agent may.

**AC4. How Episode 1 moves.** Options: (a) as AA4 was sized: a new configuration over wire 33 with a new `DSES` version; (b) the existing episode session admits episode 1, with no new wire, configuration or `DSES` version, as the first change made under the rule of AC2. **Recommendation: (b).** It is the same evidence and it removes plumbing instead of adding a seventh copy.

**AC5. The Episode 1 matrix.** Options: (a) 9 kinds in both modes, about 21 h 50 min scaled; (b) `own` and `pause` in both modes, seven kinds in retail, about 13 h 20 min; (c) simulation level only. **Recommendation: (a), run a kind and a mode at a time,** after the pre-check. It replaces the real-map batches of six records at once, and Episode 2 has the full matrix. (c) would leave Episode 1's frames and sound on wires 24 and 25.

**AC6. The hand recordings.** Options: (a) the owner supplies all 86 Episode 1 files and they are replayed under the vanilla profile; (b) only those still at hand, the README's count adjusted; (c) not replayed, cited at the tag. **Recommendation: (a)**; where a record kept a digest prefix, confirm the file against it first.

**AC7. Old golden files.** Options: (a) remove whole, with their readers, the encodings superseded by a `DSIM` 49 golden and, in the last step, the fixture families of wires 1 to 22 and the profiles before them; (b) keep every file on master, unread; (c) keep the oldest layers as a frozen library with their tests and CI steps. **Recommendation: (a) for wires 23 to 32; decide the oldest layers after the census** of batch 1 shows what they still test. Never edit a kept file.

**AC8. Old format readers.** Options: (a) delete `DSIM` readers below 49 and `DSES` 1 to 5 with their tests and fuzz targets, keep `DDSP` and `DSND` as they are; (b) keep all readers. **Recommendation: (a).** No shipped program reads any of them.

**AC9. A record in code of which wire a behaviour came from.** AGENTS.md already bans wire labels in comments and names. Options: (a) none in code; the history is the policy table, each row with its record and the tag; (b) a comment per behaviour. **Recommendation: (a).** Comments keep the C citation, which is what a reader needs.

**AC10. Existing tests.** The standing rule is that a pull request does not edit an existing test. Options: (a) a fold step may delete a test file whole, or change the constructor it calls and nothing else, and names every such file in its description; (b) no exception, which makes the fold impossible. **Recommendation: (a).**

**AC11. Order and ceilings.** **Recommendation:** five pull requests, each counted as N11 counts for added lines, removals not counted: (1) rules, the tag, this note's corrections: 600; (2) Episode 1 on the vanilla session with its record: 4,000; (3) remove wires 23 to 32, configurations 1 to 5 and their formats: 4,000; (4) remove wires 1 to 22 and the profiles before them, if AC7 says so: 1,000; (5) names and comments to the AGENTS rule, the limits value, CI job names with the ruleset: 2,000. A ceiling decides which pull request something lands in, never whether it lands.

**AC12. Where the heavy batches run.** **Recommendation:** every synthetic comparison and the mutation testing on GitHub; batches 2 to 8 on this machine, overnight, one unit at a time. The job count is the open job-cap ruling (WIRE32.md:240): at two jobs the Episode 1 step is 28 to 34 hours; the records' five-job runs suggest less, and no cold five-job run of a session matrix has been measured.

**AC13. Kept genuine output.** The ruling of 2026-11-29 is that a record's figures come from a `--no-cache` run (TESTING.md:3586). Options: (a) keep it for step 2, and let the deleting steps replay against the genuine output step 2 kept, since the genuine side cannot change when only Rust code is removed; (b) every step from scratch, about 31 h each (batches 3, 4 and 6 fresh). **Recommendation: (a).**

**AC14. What stays out of the fold.** Shareware data; the Episode 1 demo reader's clamps; the limits value of §4.4; opening episodes 3 and 4 in the constructor. Options: (a) the fold changes none of them, except that Episode 1 takes the Episode 2 reader's clamps because the session becomes one; (b) decide each now. **Recommendation: (a).** The fold adds no behaviour.

**AC15. The instruction-count baseline.** Options: (a) record the nine inputs under wire 33 at the tag, as a one-time exception to the rule that the baseline is not re-recorded per wire, and gate every step against it; (b) drop the gate during the fold. **Recommendation: (a).**

**AC16. The stale `spechit` reading (§3.1, row 3).** Options: (a) build a genuine item for it in step 2, so that the Episode 1 record shows wire 33 equal and the tag's wire 29 different, and correct COMPATIBILITY and decision Y17 then; (b) correct the documents now from the reading; (c) leave it. **Recommendation: (a).** A claim about a divergence should rest on a run.

*Added 2026-12-22 (step 2, option (a) done):* item STALESPC (our own E1M1 room, registered, skill 3: the player spends the S1 line 23 and, in the same tic, the pistol's shot wakes a Demon blocked by a ledge) against the genuine engine ([goldens](../tests/reference/stale_spechit_state.txt), `tools/reference/stale_spechit_goldens.py --check --selftest`, `crates/doom-sim/tests/stale_spechit.rs`). The genuine observer shows the woken Demon's blocked move with no special line in `spechit` and `movedir` kept. Wire 33 on Episode 1 (the episode session's constructor) equals the genuine engine at all 612 captures; wire 29 equals it up to the wake, first differs at capture 581 (it sets `DI_NODIR`) and then equals a planted build that keeps the spent line until the players phase ends (`staleuse`) at every capture. The reading above is right for wire 29, and for wires 30 and 31, which share the branch, it is still a reading. COMPATIBILITY and decision Y17 carry a dated line with the result; §3.1 row 3 and this text stay as written.

**AC17. Two stale lines found on the way.** COMPATIBILITY.md:93 says of wire 25 that `doom-play` runs on it; the code runs wires 29 and 33. `docs/README.md` called wire 33 a draft; this pull request corrects that one line, since it adds its own entry beside it. Options for the first: (a) step 1 corrects it; (b) a documents pull request now. **Recommendation: (a).**

### 12.1 The owner's rulings (2026-12-19)

Given by the owner on 2026-12-19 at 10:09 and 10:10 Pacific, after reading this note. Each decision above keeps its text as it was put to the owner; this is the ruling.

- **AC1 to AC17 are all taken as recommended.** None was changed.
- **In short:** the staged fold, in five pull requests with the ceilings of AC11 (AC1, AC11). "A proof is pinned to a tagged commit" replaces "every policy is frozen forever and stays on master" (AC2). One tag now, `wires-1-33`, and a second before the oldest layers go (AC3). Episode 1 moves onto the existing episode session, with no new wire, configuration or `DSES` version (AC4). The full Episode 1 matrix, one kind and one mode at a time (AC5). The owner supplies the Episode 1 hand recordings (AC6). A fold step may delete a test file whole, or change only the constructor it calls, and names each such file (AC10). No record in code of which wire a behaviour came from (AC9).
- **The tag.** The agent may create and push the tag `wires-1-33`. That permission is for this one tag; a pushed tag is never moved or deleted.
- **Where the heavy batches run (AC12).** On this machine, on its present hardware, overnight, one unit at a time, starting with step 2. None runs in step 1.
- **The tag's commit.** AC3 names `53064c95`, master when the note was written. The tag is on `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`, master when step 1 branched: the same tree plus this note, its index line and the counting tool, so that the tag holds the note that explains it.
- **Still to be decided, as the decisions themselves say:** the oldest layers' golden files, after the census of batch 1 (AC7); the open job-cap ruling that AC12 names.

## 13. Not measured, and limits

- **No Episode 1 run under policy 33.** The example `crates/doom-sim/examples/episode_real.rs:199` is fixed to policy 32, and changing it is a change under `crates/`. The sample of §5.2 ran policy 32, on 9 of the 61 recordings and 2 of the kinds.
- **No session-level run of Episode 1 over wire 32 or 33.** `tools/local/episode_session_real.py` accepts `--episode 2` only. Every session-matrix time for Episode 1 is scaled from Episode 2's recorded rate.
- **The size of the code behind the predicate branches,** and therefore how many production lines a fold removes beyond the 3,250 counted.
- **How many mutants a fold step makes.** `cargo mutants --list` was not run.
- **Whether the scenarios of wires 1 to 22 pass under wire 33.** That is batch 1.
- **Rows 3 and 4 of §3.1** rest on reading; no genuine item exists for either.
- **Whether the shareware texture table lacks the registered switch textures;** it needs a local census.
- **Which golden family each test target reads,** and which wire each of the 70,826 lines of unlabelled test files pins.
- **The surveys behind §1, §5 and §9 read the long records by section,** not end to end: M3H8 and parts of M3H5 to M3H9B, M5C and M5D were read through their status, evidence, reproduction and limits sections.
- **Durations.** Only §5.2 was measured for this note, once, with light reading commands running beside it. Every other duration is a record's, with that record's caveats, or is scaled and says so.

## 14. The plan for step 2

Written 2026-12-19 in fold step 1, before any code of step 2. Step 2 moves Episode 1 onto the existing episode session and wire 33's rules (AC4) and proves it by the full matrix (AC5). Durations are the scaled estimates of [§5.3](#53-the-batches-their-sizes-and-an-order-that-can-stop), not measurements.

### 14.1 The instruction-count baseline, which step 1 could not record

AC15 asks for the gate's nine inputs recorded under wire 33 at the tag's code. **Step 1 could not do it.** Each of the nine runs through an example fixed to an older policy: five through `player_level_advance`, which offers wires 22, 23 and 24 only (`crates/doom-sim/examples/player_level_advance.rs:16-17`), and four through examples bound to older policies (`tools/bench_advance.py:439-457`). No example can run them under wire 33, and step 1 changes nothing under `crates/`.

What step 1 did instead, alone on an otherwise idle machine (2026-12-19, 11:00 PST, load average 0.77; build in `~/scratch/fold/ir-target`, Rust 1.85.0, one codegen unit): `ir --check` against the existing baseline at the tag's code passed. The nine counts of instructions inside `advance` outside libc rose by +0.88%, +1.16%, +1.74%, +1.96%, +1.83%, +0.55%, +0.93%, +0.83% and +0.55% (`SYNCHAOS_wire22`, `SCALE2_episode1v2`, `MTELE1_wire24`, `TFRAG1_wire24`, `BVB1_wire24`, `M4a_dense64_lift`, `M4a_dense64_fight`, `M4a_gallery_patrol`, `M4a_corpse_continuation`); every `malloc`, `realloc` and `memcpy` count and every outcome were equal.

**Recommendation for step 2:** its first commit gives `player_level_advance` a `--policy 33` that builds the level with wire 33's constructor and changes nothing else. At that commit the simulation code is still the tag's, so the five workloads of that example recorded there are the tag's code under wire 33, as AC15 asks. Workloads that wire 33 refuses or that end differently are listed, not dropped. **The other four cannot be moved to wire 33:** their examples build the synthetic rooms of older policies (wires 20 and 21 and an older Demon policy), which wire 33 has no form of ([§4.2](#42-the-layers-under-wire-23)). Options for the owner: (a) they stay gated against their present baseline figures until step 4 removes their code; (b) they leave the gate in step 2. Recommendation: (a). Every later commit of the fold is gated against the result.

### 14.2 The order

1. **Code first.** The episode session admits episode 1 (loader, data check, `level_at` with the texture table and the mode, the Episode 2 demo reader's clamps, AC14). `tools/local/episode_real.py` and `episode_session_real.py` accept `--episode 1`. The genuine item for the stale `spechit` reading (AC16). Synthetic items and CI as usual; pushed before any local batch.
2. **The pre-check (batch 2):** kinds `own`, `skill4` and `both` of the 61 recordings, retail, at the simulation level under wire 33, `--no-cache`. About 3 to 4 hours. Any difference that is not one of rows 1 to 4 of [§3.1](#31-what-differs-on-episode-1-content) stops the step and is reported before the long batch starts.
3. **The 18 matrix units (batch 3):** one kind in one mode each, about 73 minutes each, in this order: `own`, `skill4`, `both`, `respawn`, `fast`, `pause`, `skill2`, `skill1`, `skill0`, each first in retail and then in registered. `own` comes first because it is what the old records compare with; then the kinds that exercise the most code; the easy skills last.
4. **The chains (batch 4)** and **the hand recordings (batch 5)**, then the record and the README's sums.

### 14.3 What each unit leaves for the next

- A log per unit, `--work/logs/session_<kind>_<mode>_e1.jsonl`, and its `--summary` line of counts. A unit with a log that holds every run of the unit is done; the next run of the plan starts at the first unit without one.
- The genuine outputs it made, kept under their content key in `--work/session/g/`, so that a unit cut short resumes on them and the deleting steps replay against them (AC13).
- **One point to settle at the start of step 2:** the ruling of 2026-11-29 has a record's figures come from a `--no-cache` run, and `--no-cache` keeps nothing. Recommendation: each unit runs without `--no-cache` on a work folder that holds no genuine output for that unit, so its genuine side is run fresh and then kept. The unit's log shows that no kept output was read; a unit that read one is run again before its figures are used.

### 14.4 What the owner does between units

Nothing is required between units: they run overnight, one at a time, on this machine. A unit stops by itself below 20 GB free on `/mnt/c`. Before batch 5 the owner's recordings are needed. Step 1's manifest (scratch only, not committed) matched 83 of the 86 Episode 1 sessions to files on the owner's disks: 6 by the digest prefix wire 29's record kept, 15 by name and tic count, 62 by map, skill and tic count with one candidate each (for 9 of M5C's, only the record's sum of tics per map and skill can be compared, and it agrees). **Three are missing:** the three sound-run demos of M5D's A9 retest (2,843, 2,362 and 2,379 tics), which the record places in a `m5d-retest\audio` folder on `C:` that no longer exists. AC6 asks for all 86. The owner either finds those three files, or rules how the README's count treats them, before batch 5.

### 14.5 The owner's rulings on step 1's four questions (2026-12-19)

Given by the owner on 2026-12-19 at 12:09 Pacific, after fold step 1 (pull request #110) put four questions. This section records them; the text above keeps what was put to him.

1. **The instruction-count baseline (AC15, [§14.1](#141-the-instruction-count-baseline-which-step-1-could-not-record)): option (a).** Step 2's first commit gives `player_level_advance` a `--policy 33` that builds the level with wire 33's constructor and changes nothing else, and its five workloads are recorded there under wire 33. The other four workloads keep their present baseline figures until step 4 removes their code. Every later commit of the fold is gated against the result.
2. **The three missing M5D sound-run demos are lost.** The README's hand-played count becomes 90. M5D's record is not rewritten; step 2's record says the three matched the original when they were made, under their wire, are cited at the tag, and could not be replayed under the vanilla profile.
3. **The limits value of [§4.4](#44-room-for-a-limit-removing-profile) stays out of the fold.** AC14 wins over AC11, whose step 5 listed it. Step 5 does names, comments and CI job names only.
4. **Kept genuine output ([§14.3](#143-what-each-unit-leaves-for-the-next)): the recommendation.** Each matrix unit runs without `--no-cache` on a work folder that holds no genuine output for that unit, so its genuine side is run fresh and then kept. A unit's log shows that no kept output was read; a unit that read one is run again before its figures are used.

### 14.6 The owner's rulings on step 2's decisions AD1 to AD14 (2026-12-20)

Given by the owner on 2026-12-20, after step 2's draft pull request (#111) put decisions AD1 to AD14 in its description. **All fourteen are taken as recommended.** Two he named:

- **AD11:** the hand recordings whose names carry no mode (12 of M5C's, 44 of M5D's) are replayed in both registered and retail, and each mode is reported. They were checked under the original's registered mode, which linuxdoom picks from the file name (`IdentifyVersion`, d_main.c); doom-play picks retail for that file today.
- **AD14:** the existing fuzz target `wire33_dses6` is left untouched and fed Episode 2 seeds only; Episode 1 has the new target `episode_dses6`, which covers the `DSES` 6 reader on both episodes.
  - *Added 2026-12-29:* "left untouched" is reversed by the owner's ruling of that day; `wire33_dses6` is retired ([§14.11](#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29)). `episode_dses6` stays the reader's target for both episodes.

### 14.7 The owner's rulings on AD15 and AD16 (2026-12-22)

Given by the owner on 2026-12-22, after step 2's first matrix unit stopped at a difference from the original.

- **AD15, taken.** 45 of the 61 Episode 1 recordings were made at skill 2, so a `skill2` unit's copy of each would read the kept genuine output of its `own` copy. Before each `skill2` unit, `own`'s kept genuine output is set aside so the unit runs fresh; afterwards every fresh entry must be byte-identical to the one set aside, and the rest are put back.
- **AD16, option (a).** Two recordings end on the tic at which the player reaches E1M8's exit. The original runs the pending game action in the `G_Ticker` call that then reads the demo's end marker (g_game.c:617-641, 666-667, 1493-1496); the Rust session stopped at the marker without running it. The episode session is to run the pending game actions when a demo ends, as the original does, for every kind of ending and for both episodes. It is new behaviour in step 2's pull request, proven against the genuine engine, with new tests. The comparison is not narrowed.

### 14.8 The owner's rulings on AD17, AD18 and AD20 (2026-12-22)

Given by the owner on 2026-12-22, after his review of the demo-end fix at `ded7a612`.

- **AD17, accepted.** At a demo's end, a level load that would start a sound is refused with a typed stop, not followed.
- **AD18, accepted.** The demo-end step also compares the genuine session's totals row with the Rust session's.
- **AD20, option (a).** Step 2's pull request has a ceiling of 5,000 added lines, counted as before (outside `tests/reference`). If the work reaches it, it stops and is reported; the owner would rather raise the ceiling again than split the pull request.

### 14.9 The owner's rulings on AD21 and AD22, and on the distinct-recording figure (2026-12-29)

Given by the owner on 2026-12-29, after step 2's evidence was whole and recorded ([record](validation/FOLD_STEP2.md)). Decisions AD21 and AD22 are kept, as they were put to him, in the description of pull request #111.

- **AD21, accepted as pushed.** The README says "more than 4,500,000" tics in all, with the line that says Episode 1 is counted twice: once under the per-milestone rules and again, after the fold, through the single session. Repeats inside the new runs stay uncounted.
- **The distinct-recording figure becomes "more than 690,000".** The README's "more than 700,000" still held the 7,584 tics of the three lost M5d demos (ruling 2 of [§14.5](#145-the-owners-rulings-on-step-1s-four-questions-2026-12-19)); without them it is 693,951, and the hand-played line above it had already dropped them. It is changed wherever it stands as a present figure; a record that quotes it as it stood on its own date keeps its text and gets a dated line. The sums are in [the record's §9](validation/FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold).
- **AD22, accepted.** The registered finale recording is compared on its first 4,842 commands, because the genuine engine itself stops on the last one for lack of `HELP2` ([record §4](validation/FOLD_STEP2.md#4-the-hand-recordings)). Teaching the tool a declared genuine stop is a later pull request, listed in the [roadmap](ROADMAP.md#the-fold-into-one-vanilla-profile).
- **The owner's hand test of Episode 1 passed** on the same day; it and the replay of its recordings against the genuine engine are in [the record's §10](validation/FOLD_STEP2.md#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29).
- **Put to the owner by the same push, not ruled:** AD23, whether the hand test's two recordings join the README's figures ([record §9](validation/FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold)).

### 14.10 The owner's rulings on AD23 and AD24 (2026-12-29)

Given by the owner on 2026-12-29, after [§14.9](#149-the-owners-rulings-on-ad21-and-ad22-and-on-the-distinct-recording-figure-2026-12-29)'s rulings were pushed, the hand test's recordings had been replayed, and CI run 52664514339 on that push had ended with nine of ten jobs green and the macOS job cancelled at its 90-minute limit. Decisions AD23 and AD24 are kept, as they were put to him, in the description of pull request #111.

- **AD24, three rulings in one day; the last stands: the time limits are raised and CI's stable Rust is not pinned.** What was observed is in [the record's §11](validation/FOLD_STEP2.md#11-the-slow-ci-run-the-time-limits-and-the-pin-that-was-not-made-2026-12-29).
  1. *First:* pin CI's stable Rust to 1.100.1. That run was the first on Rust 1.101.0. He chose a pin over raising the macOS job's limit, because the Ubuntu job too came close to its own limit in that run and a pin restores the conditions of the last green run; moving to a newer Rust would be a pull request of its own, with CI's timings compared before and after.
  2. *Added, after the two runs' logs were compared:* the slow Ubuntu job was slower at every step, the Python and C steps that run no Rust included. Keep the pin and, in the same push, raise `Stable / macos-latest` from 90 to 120 minutes and `Stable / ubuntu-latest` by the same proportion, from 60 to 80, so that a slow runner cannot fail a run. No other job changes and nothing is renamed. If the same-machine timing shows no difference between the compilers, the pin stands as a guard against unplanned toolchain changes, not as the fix.
  3. *Changed, after the migration check refused the pin's tool edits:* do not work around the guard, and do not make the name `stable` resolve to an older toolchain by any indirect means. Keep the pin only if it can be made cleanly by changing the CI workflow and the repository's toolchain file alone, with every guard and gate passing; otherwise drop it from this pull request, ship the raised limits and the README recount, and list the pin as a follow-up. The same-machine timing showed the compiler was not the cause, so the limits are the fix and the pin is optional.
- **What was done under AD24: the pin is dropped; the two limits are raised.** The pin could not be made from those two files alone. Eleven scripts of the Stable jobs' `Headless debug/release equality` step (`tools/reference/check_*.py`) ask for `cargo +stable` by name, and `evidence_storage.py verify-git` holds their bytes to the baseline commit, so they may not be changed. With them as they are, a pinned Stable job would either build and run that step on whatever `stable` is that day, a second compiler in a job said to be pinned, or need `stable` to mean 1.100.1, which the ruling forbids. Every file changed for the pin was restored. [Follow-up](ROADMAP.md#open-follow-ups-and-plans-from-earlier-milestones).
- **AD23, option (a): the hand test's two recordings are counted in the README's figures**, as every earlier hand test was. The README says 92 hand-played sessions, "over 380,000" hand-played tics (387,395), "more than 700,000" tics from distinct recordings again (707,914), and still "more than 4,500,000" in all (4,572,375). The "more than 690,000" of §14.9 stays above as it was ruled; it was the figure until these two recordings were counted. The sums are in [the record's §9](validation/FOLD_STEP2.md#9-the-readmes-tic-figures-after-the-fold).

### 14.11 The owner's rulings on the review of step 2 (2026-12-29)

Given by the owner on 2026-12-29, after step 2 was merged that day (pull request #111) and a review of its code had been read. The work is a follow-up on branch `fix/fold-step2-review`. **It is not a fold step.** What was done and observed is in [the record's §12](validation/FOLD_STEP2.md#12-the-review-follow-up-2026-12-29-and-2026-12-30).

- **The fuzz target `wire33_dses6` is retired.** It asserts that an accepted `DSES` 6 state is an Episode 2 state (`state.episode == 2`, line 24 of `fuzz/fuzz_targets/wire33_dses6.rs`). That has been false since step 2, in which the `DSES` 6 reader began to admit Episodes 1 and 2: a campaign that reached an Episode 1 state would report a crash that is no fault of the reader. The file is deleted whole, with its entry in `fuzz/Cargo.toml`; no other target is edited. It goes only after every property it asserts is shown to be asserted by `episode_dses6` for an Episode 2 state; had one been lost, nothing would have been deleted.
  - **This is the owner's exception to the "Existing tests" rule** of [AGENTS.md](../AGENTS.md#old-proofs-and-the-fold), under which only a fold step may delete a test file. It is for this one file.
  - **It reverses the first half of AD14** ([§14.6](#146-the-owners-rulings-on-step-2s-decisions-ad1-to-ad14-2026-12-20)), "left untouched". The second half stands: `episode_dses6` is the `DSES` 6 reader's target for both episodes.
  - The campaigns recorded for the old target ([wire 33 §7](validation/WIRE33.md#7-fuzzing-the-two-new-readers)) stay as they were written. The target is in the tree at tag `wires-1-33`.
- **Three clean-ups of step 2's code, each only if nothing observable changes.** The `None` branch of `copy()` in `crates/doom-game/build.rs` is removed (all four callers pass a list), with the generated files byte for byte the same. `ChainSound::demo_end` and `ChainSound::level_tic` may share their `S_Start` steps, and `Session::load_at_end` and `Session::load_tic` their commit, only where each caller keeps its behaviour exactly, the refusal it reports included; where a shared helper cannot do that, the code stays as it is and the record says so.
- **`Stable / windows-latest` goes from 45 to 60 minutes.** It ran 38 min 38 s of its 45 on CI run 52694212127 (head `be6c731b`). No job is renamed.
- **No test or fixture that exists on master is edited**, but for the deletion above. New tests are new files.
- **Added 2026-12-30, two rulings given by the owner while the follow-up's proof was being run:**
  - *The timed matrix unit runs at 12 and at 24 jobs only.* The run at 5 jobs is skipped, and no comparison with the old laptop is needed.
  - *The 2-job rule for the chains and hand recordings does not bind the new laptop.* It was made for the old laptop's freezes ([record §7](validation/FOLD_STEP2.md#7-the-freezes-of-2026-12-23)). The remaining runs go at 12 jobs. Available memory is watched (`free`'s "available", not "used"); if it falls below 2 GB the pass stops, drops to 6 jobs and says so. Runs already passed are kept where the tool allows it. The job count and the measured time are reported.
  - What was run under both is in [the record's §12.5](validation/FOLD_STEP2.md#125-the-gates-and-the-proof-runs-2026-12-30).

## 15. Step 3: decisions AE1 to AE7 and the owner's rulings (2026-12-30)

Written 2026-12-30 in fold step 3 (pull request #114), after the lists of what the step removes were made by reading. AE follows this note's AC and step 2's AD. The decisions are as they were put to the owner; "below" in them means that pull request's description. What was done and observed is in the step's record.

### 15.1 The decisions as put

**AE1. The ceiling of 4,000 added lines will not hold.** Step 3 deletes about 50,000 lines of existing test files in doom-sim and doom-game, and under the rule their genuine comparisons come back as new files. Estimate, counted as before (outside `tests/reference`): 11,000 to 15,000 added lines if a new file is counted whole, far fewer where Git reports a new file as a rename of the old one. Both counts will be reported. Why: the investigation sized this step before anyone had listed the test files (its §11 says every figure was an estimate). Recommendation: accept, as the brief says; the work continues.

**AE2. Rust-only tests of removed wires that test code which stays.** About 31 files and 480 tests in doom-sim, and in doom-game the per-step melt digests, the mixer buffers at session level, the pause streams, the victory stops, 22 tests of the session harness and 16 planted-fault hooks, are not comparisons with the genuine engine but pin behaviour the vanilla profile keeps. They go whole with their wires. Options: (a) write every one again on the vanilla profile in this pull request (perhaps 15,000 to 20,000 more lines); (b) bring back the genuine comparisons and the reader rules DSIM 49 inherits, and name the rest as coverage whose home is the tag; (c) as (b), then measure line coverage of the production code before and after and write new tests only for lines that lose all coverage (the check the investigation's risk 3 names; it needs `cargo-llvm-cov` installed, which needs his word). Recommendation: (c). The genuine comparisons, which every option needs, are being done first.

**AE3. The single-level app path.** `GameData::load` and `load_with_sound` (doom-game) build a single level on wires 24 and 25. No shipped program calls them, but the M5b and M5c comparisons of the headless app with the genuine engine do, in required CI jobs. Options: (a) the path builds its level with the vanilla constructor; its captures become DSIM 49 and the two CI comparisons get a DSIM 49 comparator from the independent encoder; (b) the path goes, with its tests and CI steps. Recommendation: (a): no evidence is lost. It is a change of what those tests play, so it is proven against the genuine engine in CI in this pull request.

**AE4. The local play check keeps its expectation.** `tools/local/episode_session_real.py` compares each capture by its DSIM 48 digest with two header values put back. Keeping that for this step means the before and the after pass compare the same expected bytes (decision AC13). Moving it to DSIM 49 digests would be step 5. Recommendation: keep it for this step. Committed tests get DSIM 49 goldens.

**AE5. Files that mix kept and removed wires.** A few existing test files and one test module inside a production file (`original_registry.rs`) test wires that stay but name a removed wire in one test or one input list. The rule allows neither removing one test nor changing an input. Reading applied: the old file or module goes whole and comes back as a new one without the removed-wire part. Options: (a) that reading; (b) an exception that lets a fold step take the removed wire's entries out of such a file. Recommendation: (a), each named below.

**AE6. Links in evidence records to files that go.** Some records link tools and golden files this step removes, and the documentation check fails on a dead link. Records are never rewritten. Options: (a) the link's target becomes the same path at tag `wires-1-33` on GitHub, the text unchanged; (b) the linked files stay on master unread. Recommendation: (a), done last so that he can rule first.

**AE7. Shared test helpers whose constructor did less than the vanilla one.** Seven helper files that many tests mount (doom-render's `test_support`, `tests/common`, `tests/m5b`, `tests/m5c`; doom-sound's `tests/common`; doom-sim's `tests/wire25/mod.rs`; one more in doom-render) build their level with wire 24 or 25 and then make three set-up calls themselves (the THINGs, the weapons, the level specials). The vanilla constructor makes those calls itself, and a second set-up fails. Options: (a) taking out the caller's three set-up calls, and the imports they leave unused, counts as part of "changing the constructor it calls"; the helpers are changed in place and the 28 or so files that mount them are not touched; (b) it does not: each helper goes whole and returns under a new path, and every file that mounts one is deleted and written again for its one changed line. Recommendation: (a). The set-up calls are part of how the old constructor had to be called, no assertion, expected value or input changes, and (b) rewrites about 35 files to no purpose. 

### 15.2 The owner's rulings (2026-12-30)

Given by the owner on 2026-12-30, after reading the seven decisions.

- **AE1, accepted.** The ceiling for step 3 is 16,000 added lines, counting new files whole. It is to be said early if that will not hold.
- **AE2, as recommended (c).** `cargo-llvm-cov` may be installed. In addition, after the coverage pass, mutation testing is run locally on the source files whose Rust-only tests were removed, on the code before and after; a mutant caught before and missed after gets a test. `cargo-mutants` may be installed if it is missing. The counts are reported.
- **AE3, as recommended:** the single-level app path is re-pointed at the vanilla constructor.
- **AE4, as recommended, for this step only.**
- **AE5, as recommended.** For each such file, the pull request shows that the new file equals the old one minus the removed-wire part.
- **AE6, as recommended.** Only the link's target changes; the visible text of a record does not.
- **AE7: yes, it counts as changing the constructor it calls.** Conditions: the helper's diff is the constructor swap and the removal of exactly those three calls; no assertion, expected value or input changes in any file that uses the helpers; each helper is named in the pull request. One dated sentence in [AGENTS.md](../AGENTS.md#old-proofs-and-the-fold) says that set-up calls the new constructor itself makes are part of the constructor.
- **Also ruled that day, before the step began** (the brief of step 3): the job cap of `tools/local/episode_real.py` goes from 5 to 12, and 12 is used for every local batch; the README's headline counts what the code on master has proven against the genuine engine, and tics proven only by code that now lives at the tag move to a dated history line that links the tag; no run is spent measuring the machine; `docs/SETUP.md` is updated where the cap changes.

### 15.3 Decisions AE8 to AE12, with the rulings given so far (2026-12-30)

Put to the owner on 2026-12-30 as the work met them. *Added 2026-12-30:* AE10 to AE14, which end below with "Awaits the owner", are ruled in [15.4](#154-the-owners-rulings-on-ae10-to-ae14-2026-12-30).

- **AE8. Resource PWADs for the M4a items in the Episode 2 runner.** The 30 M4a mechanism items stop in `I_Error` in the genuine Episode 2 runner on their own WAD alone (a sound lump is missing). The generator gives the runner the committed resource PWADs after the unchanged item WAD, as the M4b items have had since M5a. Options: (a) accept; (b) count it as adapting the item, and the M4a comparisons are not carried. Recommended (a). **Ruled 2026-12-30: (a), accepted.** Condition: the reviewer confirms, from the tool's output and not from the writing agent's report, that each item's genuine dumps are equal in its own runner and in the Episode 2 runner; the pull request says what was checked and by whom.
- **AE9. A shared helper that must also hand the vanilla constructor a texture table** (doom-sim's `tests/wire25/mod.rs`). Options: (a) supplying an argument the new constructor requires is part of the swap; (b) the helper goes whole and returns under a new path with every file that mounts it. Recommended (a). **Ruled 2026-12-30: (a), accepted, on conditions.** The helper's diff is the constructor swap, the removal of the three calls, and the one new argument. No assertion, expected value or level input changes in any file that mounts it. The pull request states where the texture table comes from and why it is the right one: for any test that compares against the genuine engine, it must be the table the genuine side used. If any test fails with it, the work stops and is reported; the test is not adjusted and no other table is picked.
- **AE10. The part of that helper that runs wire 24 beside wire 25** (`run_pair`, `check`, `stripped` and the `false` branch of `build`; callers: `wire25_projection.rs`, which goes whole, and the example `sound_records_run.rs`). Options: (a) the helper's diff also removes those functions and that branch once their last test caller is gone, `build` keeping its signature; (b) both branches call the vanilla constructor and the pair comparison compares a thing with itself until step 5; (c) the helper goes whole and returns under a new path with the ten files that mount it. Recommended (a). Awaits the owner.
- **AE11. The DSIM 49 reader refuses four captures the genuine engine and the simulation agree on.** A level entered with a carried chainsaw and paused at its level tic 1: the reader (`validate_start_against_level`, `diagnostic.rs`) and the format text both require the load's `sfx_sawup` in `events.sounds.last.0` at every capture of level tic 1, and a paused tic has no sounds. Seen on one item (MELTP, captures 2 to 5 of its second level). Options: (a) step 3 changes no reader behaviour: the new test pins the four captures as refused by the reader, the record and the format page say so, and the reader and the text are corrected in a pull request of their own after the step; (b) correct the reader in step 3. Recommended (a): a step that deletes adds no behaviour of its own. Awaits the owner.
- **AE12. The load capture of a later level holds the previous tic's command in the genuine engine and zeros in the simulation.** `G_Ticker` runs a load before it writes `players[0].cmd` (g_game.c:617-650, 662-667), so the genuine load dump still holds the last command of the level before. The four command fields of player 0 differ at that one capture and nothing reads them before the next tic writes them (by reading; not proven by a run). Seen on two items (INTCMD, MELTP). The older comparisons did not compare a later level's load capture with a command held. Options: (a) step 3 changes no simulation behaviour: the golden keeps the genuine value, the new test requires that those four fields are the only difference, the difference gets a row in the quirk register, and whether the simulation should carry the command across the load is decided after the step; (b) change the simulation in step 3. Recommended (a), for the same reason. Awaits the owner.
- **Added later on 2026-12-30, from the independent review of the commits up to `afd7273d`.**
  - *AE8, the condition is met.* The reviewer ran the 52 mechanism items itself, with a script of its own and not the tool's comparison code: 20,373 dump files, 138,286,469 bytes, none different between each item's own runner and the Episode 2 runner; exit code 0 in all 104 runs. Not comparable: the 84 dumps the Episode 2 runner writes after four rebirths, and the sound rows and mover slots the older runners do not write. Two corrections to the text above: all 52 items, not only the 30 of M4a, stop alone on the missing sound lump; and M5a gave the M4b items one graphics PWAD, not these five.
  - *AE11, a consequence.* The same reader reads the level inside a saved session (`state_v2.rs`). A session saved in those four paused tics is written and then refused when read back; `doom-play` saves and restores only in tests today.
  - *AE12, smaller than stated.* The same `G_Ticker` call that loads the level writes the command afterwards (g_game.c:662-667), and the load dump is taken inside that call, so no state between two tics differs. It applies to carried loads only: a reborn player is wiped (g_game.c:815).
- **AE13. The swap of `tests/wire25/mod.rs` makes six existing tests fail** (tried in a scratch copy only; the helper is unchanged on the branch, as AE9 requires). The table tried is `TEXTURE1` of `m5b_gfx.wad`, which the genuine side of the M5c and M6a items loads last (m5c_reference.py:306); the 103 other tests that mount the helper pass with it. The six: two in `wire25_projection.rs` (wire 24 beside wire 25, and the DSIM 41 reader: removed code, the file goes whole); one in doom-render's `m6a_display.rs` (an asserted count of level frames, 2,360, that is 3,941 under the vanilla profile; the file goes whole and its two genuine comparisons have a new home, `session_display.rs`); and three in doom-sound's `m6a_chain.rs` and `m6a_chain_finale_melt.rs`, which hold genuine sound evidence. Those three fail on one item (USEAT131), where a dead body crosses the exit in the tic of the reborn request: the single-level `advance` of the vanilla profile reports the exit first, the tests expect the reborn stop, and the genuine engine reloads the level. The episode session reads the reborn request itself and follows the genuine engine there. Also: the helper's diff needs a small function that reads the table, more than "one new argument". Options: (a) the swap as ruled, plus that function; the four files with failing tests go whole in the same commit; the two doom-sound files return as new files equal to the old ones except the one check, which reads the reborn request before the stop, the difference shown in the pull request (about 2,700 lines, counted whole); (b) the two doom-sound files are not carried and their genuine sound evidence stays at the tag. Recommended (a). Awaits the owner.
- **AE14. The single-level app path (AE3) and two CI steps.** Re-pointing the path makes two steps of the job "M5b genuine status bar, HUD and input" fail, on the DSIM version word only (40 against 49): the scripted app sessions (`m5b_session.py`) and the injected tic commands (`m5b_inject.py`). As AE3 was ruled, one commit re-points the path, adds the DSIM 49 comparison and its steps, and removes those two steps; the job keeps its other steps. One point is new: the DSIM 49 expected side is projected from the M5b runner's own dumps, which carry no ceiling or plat slots, because injected commands cannot be given to the Episode 2 runner as a demo. The encoder refuses a mover without a slot, and none occurs in these runs. Done that way unless the owner rules otherwise.

### 15.4 The owner's rulings on AE10 to AE14 (2026-12-30)

- **AE10: (a).** The helper's diff also removes the part that runs wire 24 beside wire 25. The example that changes with it is named in the pull request.
- **AE11: (a).** A [roadmap](ROADMAP.md#the-fold-into-one-vanilla-profile) line says the reader and the format text are corrected in a pull request of their own, the first after step 3.
- **AE12: (a).** The follow-up also shows by a run, not by reading, that nothing reads those four fields before the next tic writes them.
- **AE13: the helper is swapped, with the table-reading function.** The two doom-sound files may go whole and return as new files on these conditions. The pull request states the one changed check exactly: the old expectation, the new one, and where each value comes from. No value that came from the genuine engine is changed. If the old expectation did come from the genuine engine, it is not changed: that item is driven through the episode session, where the port follows the original, or that one item is left out by name and the genuine demo-end evidence that covers a reborn beating a same-tic exit is cited. COMPATIBILITY records that the vanilla profile's single-level `advance` reports the exit first in this case and the session follows the genuine engine.
- **AE14: accepted.** The reviewer confirms the projection. *Correction of AE14's text, found when the tool was written (2026-12-30):* the encoder refuses a plat without a slot but would take a ceiling without one as "no slot"; the new tool therefore refuses any dump that holds a plat, a ceiling or an unknown thinker, and none occurs in these runs.
- **AE15. Two steps of the job "M5c genuine sound" replaced by one** (put 2026-12-30). The steps of `m5c_wire25_check.py` and `m5c_t4.py` compared DSIM 41 bytes through the shared helper's example and cannot pass once the helper builds the vanilla profile; one DSIM 49 step (`synthetic_item_state.py`) replaces them. **Ruled 2026-12-30: accepted, on one condition:** every item the two old steps compared is compared by the new step; the pull request lists them, and says which and why if any item is no longer compared. The 64 items and TRUNC are all compared; the list is in the pull request.
- **The ceiling, ruled again 2026-12-30:** step 3's ceiling is 20,000 added lines, counting new files whole (it was 16,000 under AE1 earlier that day).
- **A pointer added 2026-12-30:** the words "Awaits the owner" under AE10 to AE13 in §15.3 are as they were written; the rulings are in §15.4.
- **AE16. The end screen's text for a read of freed memory** (put and ruled 2026-12-30). When a session ends because the original would read freed memory, the app's end screen has a friendly line ("simulation: FreedRead. The original would read freed memory here, ..."). The arm that picks it in doom-game's `app/mod.rs` matches `SimError::FreedRead` only; the episode session that `doom-play` runs returns the typed `FreedReadOf(..)`, so on master `doom-play` shows the raw name, for example "simulation: FreedReadOf(MissileOwner)". It has been so since `doom-play` moved onto the episode session (commits `f149d704` for Episode 2 and `bec6b791` for Episode 1); step 3 did not cause it, and the session still stops at the genuine tic. The one test of that line (doom-play `wire29_tests::a_freed_read_ends_the_session_with_its_reason_and_the_demo_saved`) ran on configuration 4 and fails on the text with only its loader changed. Options: (a) step 3 changes nothing, the test leaves master with configuration 4 and stays at the tag, and the text is corrected later with a new test; (b) the arm also matches the typed error in this step. Recommended (b). **Ruled 2026-12-30: not in this step.** Step 3 changes nothing `doom-play` shows or does; the option that leaves the end screen exactly as it is on master is taken, (a); it is added to the list owed after step 3.


### 15.5 Decisions AE17 and AE18, as put (2026-12-30)

Sections 15.1 to 15.4 keep their headings as written; AE15 and AE16 stand at the end of §15.4.

- **AE17. The ceiling.** At 92d0ee41 the pull request has 19,716 added lines of the 20,000 allowed (new files whole, golden files not counted). The step's record, the README figures and the tests that the mutation run asks for are still to come; the estimate is 20,400 to 20,800. Recommended: 21,000. Until it is ruled the documentation is held to what fits and the record is not written.
- **AE18. The size of the local mutation run that AE2 asks for.** The kept source files whose Rust-only tests were removed hold about 12,700 mutants. (a) Both sides in full: about 100 hours at 12 jobs, an estimate from test times, no mutant run yet. (b) The head in full, then the code before only on the mutants missed at the head: about 60 hours, the same answer. (c) Only the 218 functions that lost line coverage, the head first: a few hours, and it does not see a mutant in a line that is still covered by a weaker test. Recommended: (b) if the time is acceptable, else (c) with that limit written in the record. (c) is a part of (b), so it is run first.

### 15.6 The owner's rulings of 2026-12-30 on the ceiling, the mutation run and two points on existing tests

- **The ceiling (AE17 of §15.5):** step 3's ceiling is 23,000 added lines, counting new files whole.
- **The mutation run (AE18 of §15.5):** the limited option, the 218 functions that lost coverage, before and after. Its limit is stated in the record: it does not catch a function still covered but less strictly checked. A full mutation run of the kept code, as its own job on GitHub's runners, is added to the list owed after step 3.
- **The entry added to a list in an existing test** (the owner's message names this one AE17 too; here it is the ruling on the registry's list): accepted as the owner's exception to the rule on existing tests. "The only change to original_registry.rs is the added entry; nothing is removed." It is named in the pull request. *What the tree holds:* the list of profiles in `state_role_memo_tests` gains the vanilla profile; its two entries for removed variants went with the variants, because a list that names them does not compile.
- **Comment-only edits to existing test files:** each file is listed with why the edit is needed in this step; an edit is kept only where the build, rustdoc or the docs check fails without it; the others are reverted, because names and comments are step 5. *What was done:* none was needed by a gate, so every one is reverted; the pull request lists the files.

### 15.7 The owner's rulings of 2026-12-31

- **The registry's list, ruled again.** Removing the two entries for removed variants from the list of profiles in `state_role_memo_tests` (`original_registry.rs`) is accepted, because they no longer compile. The list's whole diff is the added vanilla entry and those two removals, and the pull request names it. This replaces "nothing is removed" in §15.6.
- **Disk.** The thresholds of 20 and 30 GB were set for the old laptop. A step's total on disk (the repository's build output plus its scratch) stays under 150 GB, and the mutation run's temporary copies under 100 GB. Build output that no running batch needs is removed as soon as nothing depends on it; every log, digest and result file is kept.
- **The order of the mutation run.** The limited set of §15.6, the new code first; the old code is run only on the mutants the new code misses. It does not slow the after pass of the proof: it runs after it or throttled.
- **Paths in pushed text.** No Windows user-folder path, home path or machine name is written into the pull request, the repository or any other pushed text.
