# M7a: Episode 2, The Shores of Hell: reference investigation

Phase 1 note for the next milestone: Episode 2 of the original DOOM, E2M1 to E2M9, played as exactly as Episode 1 is now. The name M7a is proposed here (decision K1) and used until the owner rules. Phase 1 investigates, lists what needs the owner's ruling, builds the genuine-engine evidence that no ruling can change, and stops. Nothing under any crate's `src` changes in this phase, no existing test, fixture, golden or trace changes, and wires 1 to 29 and every merged format version stay as they are.

The behavioural authority is the original id Software Linux DOOM 1.10 at `a77dfb96cb91780ca334d0d4cfd86957558007e0`; every `file:line` without a directory is in `linuxdoom-1.10/`. Milestone status lives in [ROADMAP](ROADMAP.md), support in [COMPATIBILITY](COMPATIBILITY.md), schemas in [STATE_FORMAT](STATE_FORMAT.md) and commands in [TESTING](TESTING.md) (see the [documentation authority map](README.md#documentation-authority)).

Each fact is labelled. **(run)**: seen in the genuine engine, built from the original source by the Episode 2 runner ([§8.1](#81-the-genuine-side-built-in-this-phase)), in a committed synthetic item whose golden is checked in CI. **(run, local)**: seen in the genuine engine or by a local tool on the owner's IWAD, counts only; it cannot be reproduced from the repository alone, except where the sentence names a committed tool. **(run, Rust)**: seen in the Rust load example `episode2_admission` or the load probe of [§1.3](#13-what-todays-wire-29-load-does-with-each-map), on the owner's IWAD. **(census)**: a count taken locally from the owner's IWAD; counts only are committed. **(read)**: read in the C or Rust source and not run. **(inferred)**: reasoned from cited lines.

**Status (2026-11-29, America/Los_Angeles).** Phase 1 is written and the genuine-engine side is built: 55 synthetic items, each run in the strict, overflow and address builds and 9 also rendered, 62 planted-fault variants (66 rows), an observer and two scrub builds for the freed read, and 2 self-tests, all in CI's M6a genuine session job ([§8.1](#81-the-genuine-side-built-in-this-phase)). Decisions K1 to K12 in [§9](#9-decisions-for-the-owner) were ruled by the owner on 2026-11-29; the Rulings table records them. Not built in Phase 1: everything in the Rust crates, and the state digests of the new wires, which wait on K2. **Wire 30 (pull request 2, a draft pull request, 2026-12-01):** built and compared with the genuine engine on synthetic items; the choices it took without a ruling are J1 to J23 in [§9](#wire-30-choices-taken-without-a-ruling-j1-to-j23), followed by the `gamemode` census; the evidence is the [wire 30 record](validation/WIRE30.md).

## Summary

- **No Episode 2 map loads today, and none fails a proof.** Wire 29 refuses all nine maps on every skill. Behind the first refusals are 38 thing types and 23 line specials that are not admitted, and the episode 2 switch textures. The BLOCKMAP coverage proof and the subsector check pass on all nine (run, Rust); the mover rules were evaluated only over the specials admitted today. Three load rules fail on something the original accepts: unused flag bits on E2M7, the number of switch lines on E2M5, and two teleport landings on E2M1 ([§1.3](#13-what-todays-wire-29-load-does-with-each-map)).
- **Three monsters, and each brings a new way of moving or dying.** The Cacodemon floats, but only once something has lifted it off its floor. The Lost Soul's charge is a second movement mode with eleven code sites; its slam ignores height, and runs the monster's thinking inside the collision check. The Cyberdemon is wider than the engine's search for things, fires rockets, and its death on E2M8 ends the level straight into the finale ([§2](#2-the-monsters-episode-2-adds)).
- **The Lost Soul is the first monster the original frees, and it leaves pointers behind.** In the synthetic item a barrel exploded with a pointer to a freed Lost Soul; the memory had been given to a bullet puff, which `P_DamageMobj` then took as the source (run); in that item it changed nothing a player sees, because a kill by a non-player is credited to the player in any case. On the owner's maps a monster read a freed target on E2M8 at skill 4; in the IWAD's own Episode 2 demo nothing did (local runs). This is decision K5, the one with the most weight.
- **By the source, a retail game shows the Episode 1 sky over Episode 2**, and 51 of its switch lines neither change picture nor click. Registered shows `SKY2` and working switch pictures. Both were run on synthetic items; the IWAD's `DEMO2` differs between the modes from tic 209 (run, local). The owner's IWAD plays as retail by default (decisions K3 and K4).
- **Episode 2's maps use crushers, stop lines, perpetual lifts, close doors and six new floor specials**, none of which the simulation has; a crusher is a new thinker family ([§4](#4-the-line-and-sector-specials-not-admitted-today)).
- **The plasma rifle, cells, skull keys, berserk and invulnerability** are new to the simulation; much of their drawing already exists in the renderer, unreached ([§3](#3-the-weapon-ammunition-pickups-and-decorations-episode-2-adds)).
- **The episode itself is small**: a start on episode 2, the secret route E2M5 to E2M9 to E2M6, an intermission whose animations draw no random numbers, and a finale with a longer text and one picture in every mode ([§5](#5-the-episode)).
- **No static limit was exceeded** in 244 instrumented genuine runs; Episode 2 comes nearer than Episode 1 to the zone's size and to the plat, ceiling and button tables; in these runs it stayed far from each, though as a static bound E2M5's 34 reusable switch lines exceed the 16 button slots ([§7](#7-static-limits)).
- **Size.** Phase 2 is estimated at about 39,500 hand-written lines; the recommendation is three wires (30 to 32) and four pull requests after this one ([§10](#10-step-plan-and-size)).

## 1. What Episode 2 holds, and what today's build does with it

Everything in this section is a count from the owner's IWAD, read locally from a scratch copy by `tools/local/episode2_census.py` (new in this phase; [TESTING](TESTING.md#m7a-phase-1-the-episode-2-census-and-the-genuine-items)) unless a sentence names another tool. Counts only: no map data, lump bytes or digests of them are committed. The IWAD is the four-episode `DOOM.WAD` (it has `E4M1` and `DEMO4`).

### 1.1 Thing types

`P_SpawnMapThing` skips a thing with option bit 16 outside a net game and then needs the skill's bit: 1 on skills 0 and 1, 2 on skill 2, 4 on skills 3 and 4 (p_mobj.c:740-751; read). So a map has three thing sets, called easy, medium and hard below.

Episode 2's maps hold 84 thing types (census). 46 are admitted by wire 29 today, and all 46 are also on Episode 1 maps. **38 are not admitted** (run, Rust: the load probe of [§1.3](#13-what-todays-wire-29-load-does-with-each-map) refuses each):

| Kind | Types (doomednum) | Things that spawn: easy, medium, hard |
| --- | --- | --- |
| Monsters | Cacodemon 3005; Lost Soul 3006; Cyberdemon 16 | 15, 39, 50; 29, 60, 113; 1, 1, 1 |
| Weapon and ammunition | plasma rifle 2004; cell 2047; cell pack 17 | 8, 8, 8; 15, 15, 13; 5, 5, 5 |
| Keys | blue, yellow and red skull key 40, 39, 38 | 2 of each on every skill |
| Powers | invulnerability 2022; berserk 2023 | 2, 2, 2; 5, 6, 6 |
| Decorations on the floor | 18, 19, 21, 22, 23, 27, 28, 29, 30, 31, 32, 33, 36, 37, 41, 45, 55, 56, 57 | 111 on every skill |
| Decorations hanging from the ceiling | 49, 50, 51, 52, 60, 61, 62, 63 | 10, 11, 11 |

Berserk is the one type of the 38 that an Episode 1 map also places; no skill bit spawns it there in single player, which is why Episode 1 loads (run, local: the census tool's self-check, below). No BFG (2006) is placed in Episode 2.

Monsters and guns per map on the hard bit (census; the tool prints the easy and medium rows too):

| Type | M1 | M2 | M3 | M4 | M5 | M6 | M7 | M8 | M9 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Former human 3004 | 15 | 0 | 18 | 2 | 14 | 11 | 0 | 0 | 0 |
| Sergeant 9 | 10 | 0 | 1 | 6 | 22 | 11 | 4 | 0 | 0 |
| Imp 3001 | 14 | 82 | 27 | 27 | 40 | 39 | 46 | 0 | 0 |
| Demon 3002 | 11 | 19 | 17 | 17 | 26 | 35 | 33 | 0 | 0 |
| Spectre 58 | 1 | 2 | 2 | 2 | 0 | 3 | 5 | 0 | 0 |
| Baron 3003 | 0 | 0 | 1 | 4 | 4 | 3 | 2 | 0 | 4 |
| **Cacodemon 3005** | 3 | 0 | 6 | 11 | 6 | 9 | 5 | 0 | 10 |
| **Lost Soul 3006** | 0 | 12 | 14 | 11 | 26 | 30 | 0 | 20 | 0 |
| **Cyberdemon 16** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |
| **Plasma rifle 2004** | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 1 |

Every map has a type that is not admitted on every skill. Things of types not admitted, per map on the easy, medium and hard sets (run, Rust: the load probe): E2M1 3, 4, 5; E2M2 8, 14, 15; E2M3 19, 22, 37; E2M4 33, 43, 49; E2M5 52, 65, 75; E2M6 47, 64, 77; E2M7 26, 29, 29; E2M8 1, 5, 21; E2M9 18 on every skill.

### 1.2 Line and sector specials

Episode 2 uses 52 line special numbers besides 0 (census). 29 are admitted today; 23 are not, on 91 lines:

| Not admitted | Lines | On maps |
| --- | ---: | --- |
| 73, 74, 77 (crushers and their stop line) | 25 | E2M2, E2M4, E2M6 |
| 56 (crushing floor) | 1 | E2M4 |
| 3, 75, 29, 61 (close doors and switch doors) | 7 | E2M1, E2M4, E2M6, E2M8 |
| 10, 21, 14, 87, 89 (plats and the stop line) | 19 | E2M1, E2M2, E2M3 |
| 19, 102, 37, 30, 58, 59 (floors) | 32 | E2M1, E2M2, E2M4, E2M6, E2M7 |
| 13, 104 (lights) | 5 | E2M2, E2M5 |
| 24 (gun line) | 1 | E2M4 |
| -1 (65535 in the WAD) | 1 | E2M7 |

The per-special table with meanings is in [§4](#4-the-line-and-sector-specials-not-admitted-today). Of the 24 numbers no Episode 1 map uses, one is admitted: the W1 exit 52, wire 26's. All 12 sector specials of Episode 2 (0, 1, 2, 3, 4, 5, 7, 8, 9, 12, 13, 16) are admitted; 4 and 5 are not on any Episode 1 map.

The tool's admitted marks are a reading of the Rust source (`crates/doom-sim/src/mover_rules.rs:482-535`, `sector_thinkers.rs:39`, `episode1.rs:21-46`). Its self-check requires every type and special that Episode 1 spawns to be in those sets, because Episode 1 loads today; it failed on the first reading of the line list (ten Episode 1 specials missing) and passes on the committed one (run, local).

### 1.3 What today's wire 29 load does with each map

(run, Rust) The new example `episode2_admission` loads each map on skills 0 to 4 through `Simulation::original_player_episode1_v7_level_at`, the constructor the session uses. **All 45 pairs are refused, the same way on every skill.** The control: the same example loads all 45 pairs of Episode 1.

The first refusal hides the rest, so a throwaway probe build (a private copy of the tree, never committed) made every load check record its failures and go on. With the probe off it reproduces the 45 first refusals; on Episode 1 with the probe on it records no failure on any of the 45 pairs (run, Rust). The probe is not committed ([§11](#11-what-was-run-and-what-was-not)).

| Map | First refusal | Every failing check (run; the same on all five skills) |
| --- | --- | --- |
| E2M1 | `Pursuit(Specials)` | 11 lines with specials not admitted; 1 switch line with an episode 2 switch texture; **2 teleport landings (thing 14) that do not fit their sectors**; thing types |
| E2M2 | `MapScale(SwitchTexture)` | 35 lines; 1 switch line; thing types |
| E2M3 | `Pursuit(Specials)` | 8 lines; thing types |
| E2M4 | `MapScale(SwitchTexture)` | 24 lines; 7 switch lines; thing types |
| E2M5 | `MapScale(SwitchTexture)` | 1 line; 36 switch lines; **`MoverCount`: 34 reusable switch lines against the rule's 16**; thing types |
| E2M6 | `MapScale(SwitchTexture)` | 4 lines; 1 switch line; thing types |
| E2M7 | `MapScale(Geometry)` | **249 linedefs with flag bits 9 to 15 set**; 4 lines (three 102 and the -1 line); 1 switch line; thing types |
| E2M8 | `Pursuit(Specials)` | 4 lines (special 75); thing types |
| E2M9 | `MapScale(SwitchTexture)` | 1 switch line; thing types |

**The two proofs named in the brief pass on all nine maps** (run, Rust): the BLOCKMAP coverage proof (the closed-cell rule and the grid cover, `crates/doom-sim/src/player_map_scale.rs:365-421`; `tools/iwad_counts.py` agrees independently, run, local: 0 missing cells) and the subsector check (the parser's rule, `crates/doom-map/src/parse.rs:279-306`; recomputed independently, 0 violations). Also passing everywhere: sector specials, `DoorLine`, the scroller count (at most 12), the light range, `MoverNeighbor`, `SelfReferencingDoor`, `MoverBlockBox`, `DonutGeometry`, certificate clauses (iii) to (vi) and (viii), the boundary rules, the height range and spawn rule S'' for every admitted thing.

So no Episode 2 map fails a proof of the simulation's arithmetic or of its spatial search. Three load rules fail because a map breaks a premise that the original does not have:

1. **E2M7, the flags clause** (`player_map_scale.rs:677`). The C keeps all 16 flag bits and tests only named ones (p_setup.c:375; the one whole-word write is inside `#if 0`, p_doors.c:557-764; read). Decision K8.
2. **E2M5, `MoverCount`.** The original has 16 button slots, each held for 35 tics, and stops with `I_Error` only when a 17th is needed at once (p_switch.c:155-190; read). The load rule counts lines, not presses. Decision K8.
3. **E2M1, the spawn fit of two teleport landings.** A landing is `MF_NOSECTOR|MF_NOBLOCKMAP`: it is in no block list, so no mover ever clips it (p_maputl.c:365, 425; p_map.c:1334; read). Decision K8.

The mover rules were evaluated only over the specials wire 29 admits; what they say once crushers and the new plats are admitted is Phase 2's first measurement.

### 1.4 The IWAD's demo lumps

(census: the lump, bytes, header, tics and map columns, the census tool's `D` rows; run, local: the last column, the M6b runner's strict build on scratch copies named for each mode)

| Lump | Bytes | Header | Tics | Map, skill | In the genuine runner |
| --- | ---: | --- | ---: | --- | --- |
| `DEMO1` | 6,854 | 109 3 1 5 0 0 0 0 0 1 0 0 0 | 1,710 | E1M5, 3 | to its end marker; the player dies at 1,631 (as in the M4b record) |
| **`DEMO2`** | 9,402 | 109 3 **2 2** 0 0 0 0 0 1 0 0 0 | 2,347 | **E2M2**, 3 | to its end marker in both modes; the player dies at tic 2,269 (kills 18 of 103) |
| `DEMO3` | 15,466 | 109 3 3 5 0 0 0 0 0 1 0 0 0 | 3,863 | E3M5, 3 | to its end marker; dies at 3,632 |
| `DEMO4` | 3,286 | 109 3 4 2 0 0 0 0 0 1 0 0 0 | 818 | E4M2, 3 | to its end marker; registered clamps the episode and plays E3M2 (g_game.c:1399-1403) |

One demo is on an Episode 2 map. All four are version 109, which linuxdoom-1.10 refuses (g_game.c:1589-1594; Q-g_game-1589a); as decision I5 did for `DEMO1`, the runs patch byte 0 to 110 in a scratch copy. `DEMO2` gives identical dumps in the strict, overflow and address builds, with no sanitizer report (address runs with `detect_leaks=0`: leak detection disabled, not LeakSanitizer coverage) and no `I_Error`. The runner needed no change for Episode 2; the projection tools did not follow ([§8.2](#82-phase-2-evidence)).

### 1.5 Retail and registered

(run, local) **`DEMO2` is not the same game in the two modes.** The dumps first differ at tic 209 and then in 2,138 of 2,348 dumps, all in one field: one linedef's front lower texture, a switch that flips in registered and not in retail. Players, things and the `P_Random` index are equal throughout; registered starts 330 sounds and retail 329; 1,220 frame digests differ. `DEMO1` and `DEMO3` are equal in the two modes.

(run, local: `tools/local/episode2_census.py`, its `W` and `P` rows) In Episode 2, 51 linedefs with a special that changes a switch's picture carry one of the ten episode 2 switch textures on their front side (per map: 3, 2, 0, 7, 36, 1, 1, 0, 1; 61 with any special, 113 in all). Of the lumps and textures an Episode 2 session looks up, `HELP2` is absent; `CREDIT`, `VICTORY2`, `WIMAP1` and the textures `SKY1`, `SKY2`, `SKY3` and `SKY4` are present, with 10 `WIA1` pictures and 9 `D_E2M` music lumps. Episode 1 has no line with an episode 2 switch texture (run, local: the same tool with `--episode 1`). The differences by the source, and the sky, are in [§5.8](#58-retail-and-registered).

## 2. The monsters Episode 2 adds

Episode 2 places three monster types that no Episode 1 map does: the Cacodemon (`MT_HEAD`, thing 3005), the Lost Soul (`MT_SKULL`, 3006) and the Cyberdemon (`MT_CYBORG`, 16), and with them two missiles, the Cacodemon's ball (`MT_HEADSHOT`) and a monster's rocket (`MT_ROCKET`). (census) The Cacodemon is on 7 maps (15, 39 and 50 on the easy, medium and hard skill bits, 10 of them on E2M9 on every skill); the Lost Soul on 7 maps (29, 60 and 113; E2M8 has 0, 4 and 20; E2M1's one soul is on the easy bit only); the Cyberdemon once, on E2M8, on every skill. E2M8 places no Baron.

### 2.1 The three types

(read) The mobjinfo entries are info.c:1472-1496 (`MT_HEAD`), info.c:1576-1600 (`MT_SKULL`) and info.c:1654-1678 (`MT_CYBORG`); the missiles are info.c:1940-1964 and info.c:1966-1990.

| Field | Cacodemon | Lost Soul | Cyberdemon |
| --- | --- | --- | --- |
| health, mass | 400, 400 | 100, 50 | 4000, 1000 |
| radius, height | 31, 56 | 16, 56 | **40**, 110 |
| speed | 8 | 8 | 16 |
| painchance | 128 | **256** (every hit) | 20 |
| melee state | none | none | none |
| flags | solid, shootable, float, no gravity, counted | solid, shootable, float, no gravity, **not counted** | solid, shootable, counted |
| sounds (sight, death) | `sfx_cacsit`, `sfx_cacdth` | none, `sfx_firxpl` | `sfx_cybsit`, `sfx_cybdth` |

None has `MF_SPAWNCEILING`, so each spawns and respawns on its floor (p_mobj.c:779-782, 392-395; read). The Lost Soul lacks `MF_COUNTKILL`, so it is not in the level's kill total (p_mobj.c:789-790), killing it does not count (p_inter.c:686-687), `-nomonsters` has to skip it by name (p_mobj.c:767-773), and it never respawns on Nightmare (p_mobj.c:453) (read).

**States** (read; tics, action):

- **Cacodemon** (info.c:638-657): stand 10 `A_Look`; one run state, 3 `A_Chase`; attack 5 `A_FaceTarget`, 5 `A_FaceTarget`, 5 `A_HeadAttack`; pain 3, 3 `A_Pain`, 6; death 8 each with `A_Scream` at the second and `A_Fall` at the fifth, then the corpse at -1. Its raise states are Doom II's.
- **Lost Soul** (info.c:721-736): stand 10 + 10 `A_Look`; run 6 + 6 `A_Chase`; attack 10 `A_FaceTarget`, 4 `A_SkullAttack`, then two 4-tic states that loop to each other: only the end of the charge leaves the loop. Death: six states of 6 tics, `A_Scream` at the second and `A_Fall` at the fourth, and the sixth leads to **`S_NULL`**: the body is removed (inferred: 33 to 36 tics after the killing blow, with `P_KillMobj`'s `P_Random()&3` cut, p_inter.c:726).
- **Cyberdemon** (info.c:810-836): stand 10 + 10 `A_Look`; eight run states of 3 tics, the first with `A_Hoof`, the seventh with `A_Metal`, the rest `A_Chase`; attack 6 `A_FaceTarget`, then 12 each of `A_CyberAttack`, `A_FaceTarget`, `A_CyberAttack`, `A_FaceTarget` and `A_CyberAttack`, then the run state (66 tics; rockets at attack tics 6, 30 and 54, 48 tics between the first and the last; inferred); pain 10 `A_Pain`; death 10 per state with `A_Scream` at the second and `A_Fall` at the sixth, 30 at the ninth, then **`S_CYBER_DIE10`** at -1 with `A_BossDeath`, entered 107 to 110 tics after the killing blow (inferred).

The fast table touches only `MT_HEADSHOT`'s speed among these (20 on Nightmare or with `-fast`, 10 otherwise; g_game.c:1421-1436, read). Every spawn state gets the random start tic of `P_SpawnMapThing` (p_mobj.c:787-788).

### 2.2 The Cacodemon: the ball, the bite and floating

(read) `A_HeadAttack` (p_enemy.c:950-967) faces the target and, if `P_CheckMeleeRange` passes, bites for `(P_Random()%6+1)*10` with no sound; otherwise it fires `MT_HEADSHOT` (speed 10, damage 5, explodes with no splash). `P_CheckMeleeRange` has no height test (p_enemy.c:174-192), so a Cacodemon floating over a player within 60 units in the plane bites him (inferred). Quirk **Q-p_enemy-183** (new). (run) Item `CACOBITE`: a Cacodemon beside the player bit for 60 at tic 47 with no attack sound; planted fault `biteroll` (`%6` made `%8`, p_enemy.c:960) differs at capture 48. The Cacodemon stood at the player's height, so the missing height test was not run in this phase. Item `CACOATK`, on Nightmare: the ball moved 20 units a tic; fault `headfast` (g_game.c:1426 sets 15) differs at capture 21.

**Floating** is new to the port. Three pieces (read):

1. `P_Move` (p_enemy.c:293-334): when `P_TryMove` fails but the opening is tall enough (`floatok`, set at p_map.c:471 before the step and ceiling tests), the floater moves 4 units (`FLOATSPEED`, p_local.h:30) toward the opening's floor, sets `MF_INFLOAT` and returns true **without** trying the special lines; `P_TryWalk` then draws its `movecount` for a move that did not happen (p_enemy.c:349-357). Quirk **Q-p_enemy-298** (new). A successful move clears `MF_INFLOAT` and leaves a floater's height alone (p_enemy.c:328-333).
2. `P_ZMovement` (p_mobj.c:263-279): a floater with a target, not charging and not `MF_INFLOAT`, computes `delta` as the target's z plus half **the floater's own** height, minus the floater's z (p_mobj.c:273), and moves 4 units down when `delta < 0` and `dist < -3*delta`, up when `delta > 0` and `dist < 3*delta`. So a floater settles with its feet half its own height above the target's feet, whatever the target's height (quirk **Q-p_mobj-273**, new; read). `A_SkullAttack`, by contrast, aims at the target's own middle (p_enemy.c:1441).
3. **The gate.** `P_MobjThinker` calls `P_ZMovement` only when `z != floorz` or `momz != 0` (p_mobj.c:428-436). A Cacodemon resting on its floor therefore never runs the float rule: it leaves the floor only when it walks off a ledge or bumps a step too high to climb (inferred). (run) Item `CACOFLR`: a Cacodemon on its floor stayed at z 0 for all 300 tics while its target stood 64 units above it on a balcony (`tools/reference/e2_wad.py`; the rule's `delta` 92, with half the Cacodemon's 56), near enough for the float rule; planted fault `floatrest` (p_mobj.c:428 also calls `P_ZMovement` for a floater) differs at capture 15. The float branch at a step was not part of the item. Quirk **Q-p_mobj-428-2** (new).

Also: `P_XYMovement` applies no friction while `z > floorz` (p_mobj.c:204-205) and a floater has no gravity (p_mobj.c:320-326), so a Cacodemon pushed by a hit while in the air drifts at constant speed until something blocks it (inferred, not run in this phase: no item hits a hovering Cacodemon; quirk **Q-p_mobj-204**, new). `EV_Teleport` puts any thing on its floor (`z = floorz`, p_telept.c:106, with the id comment "fixme: not needed?"), so a floater arrives on the floor (quirk **Q-p_telept-106**, new; read, not run in this phase). The eye height for sight is `z + height - height/4` (p_sight.c:334): 42 units for the Cacodemon and the Lost Soul.

### 2.3 The Lost Soul: the charge

`MF_SKULLFLY` is a second movement mode: eleven sites in seven functions (a grep of `linuxdoom-1.10/*.c`), none of which the Rust code executes (read): `A_SkullAttack` sets it (p_enemy.c:1429); `P_MobjThinker` runs `P_XYMovement` for it even at zero momentum (p_mobj.c:418-422); `P_XYMovement` ends it at zero momentum (p_mobj.c:122-131) and skips friction (p_mobj.c:201-202); `P_ZMovement` reverses it at the floor and the ceiling (p_mobj.c:291-295, 337-340) and skips the float rule (p_mobj.c:267); `PIT_CheckThing` slams (p_map.c:275-287); `P_DamageMobj` zeroes the momentum and skips pain (p_inter.c:793-796, 894-895); `P_KillMobj` clears it (p_inter.c:675).

The charge, in order (read unless marked):

1. `A_Chase` picks the attack and sets `MF_JUSTATTACKED` after entering the state (p_enemy.c:747-748). `P_CheckMissileRange` halves the distance for this type (p_enemy.c:239-244); within 192 units the distance goes negative and the charge always comes (existing quirk Q-p_enemy-216).
2. Ten tics of wind-up. Every non-lethal hit now causes pain (painchance 256), whose run state's `A_Chase` clears `MF_JUSTATTACKED` (inferred: shooting a winding-up soul always cancels its charge).
3. `A_SkullAttack` (p_enemy.c:1419-1442): sets `MF_SKULLFLY` **first**, plays `sfx_sklatk`, faces the target, sets 20 units of horizontal momentum and `momz = (target's middle - own z) / whole tics to the target`, at least 1 tic.
4. **The slam** (p_map.c:258-287): the first thing whose box overlaps, if it has `MF_SOLID`, `MF_SPECIAL` or `MF_SHOOTABLE`, at **any height** and before any test of shootability, takes `((P_Random()%8)+1)*3` from `P_DamageMobj (thing, soul, soul, ...)`; the flag and all momentum are cleared; the spawn state is set; the move fails. A non-shootable victim (a lamp, a health bonus, a monster dying before `A_Fall`) costs the draw and ends the charge, and `P_DamageMobj` returns at once for it (p_inter.c:787-788). (run) Item `SKULLPK`: a charge that began at tic 78 ended at tic 81 against a stimpack, which stayed where it was, the player untouched; later charges hit the player (health 100 to 76, then 55). Planted fault `pickup` (the shootable test first, p_map.c:275) differs at capture 82. Quirk **Q-p_map-275** (new).
5. **Nested AI in the slam** (inferred from p_map.c:284, p_mobj.c:77-78, p_enemy.c:604-663, 716-722). The spawn state's `A_Look` runs inside `PIT_CheckThing`; with a sound target in the sector or a player in view it enters the run state, whose `A_Chase` finds `MF_JUSTATTACKED` still set and, below Nightmare and without `-fast`, calls `P_NewChaseDir`, which walks the soul (`P_TryMove`, with its own `P_CheckPosition` and the `movecount` draw) **inside** the outer `P_CheckPosition`. The soul also trades an infighting target for the sector's sound target. (run) Item `SKULLPL`: the soul charged at tic 86 and slammed the player at tic 112 (health 100 to 91); in that same tic its flag was cleared, it moved 8 units (x 36 to 44) and it stood in its run state: the nested chase step. Planted fault `nolook` (no spawn state at p_map.c:284) differs at capture 113, and at capture 82 in `SKULLPK`. Quirk **Q-p_map-284** (new).
6. Back in `P_XYMovement`, a split step goes on with its second half as a plain solid thing, from wherever step 5 left the soul: a pickup does not block it (p_mobj.c:150-191; p_map.c:331-339). This is Q-p_mobj-150's loop for a slam instead of an explosion: quirk **Q-p_mobj-150-3** (new; inferred). Not isolated in this phase: no item checks where the second half-step leaves the soul.
7. A wall stops the move with `momx = momy = 0` (p_mobj.c:189), the flag kept and `momz` unchanged; `P_ZMovement` moves the soul in z that tic, and the zero-momentum branch ends the charge on the next tic (p_mobj.c:122-131, 418-422). (run) Item `SKULLWAL`: blocked by an `ML_BLOCKMONSTERS` line at tic 122, the soul had `momx` 0 with `momz` 143,555 kept and was still rising (z 78.9 at tic 122); on tic 123 the zero-momentum branch cleared the flag and `momz` and the soul went back to its run state. Planted fault `walmomz` (p_mobj.c:128 keeps `momz`) differs at capture 124. Quirk **Q-p_mobj-189** (new).
8. **Floor and ceiling** (p_mobj.c:288-311, 328-340): at the floor `momz` is negated before the `momz < 0` zeroing, so the soul bounces and charges on; at the ceiling `momz` is zeroed before it is negated, so it slides along the ceiling. The id comment at the floor ("kinda useless there") describes the ceiling. (run) Item `SKULLFLR`: a soul resting on a ledge (z 64) that charged at a player below had `momz` −54,867 on the charge tic (146) and +54,867 on the next: the bounce comes on the first tic of the charge, so the soul climbed instead of diving; it still slammed the player at tic 186 from about z 95, with no height test. Item `SKULLCEI`: rising at `momz` 152,409, at tic 177 `momz` became 0, z was clamped to 72 (128 − 56) and the soul slid on to its slam at 186. Planted faults `bounce` (no negation, p_mobj.c:294) and `ceil` (no zeroing, p_mobj.c:332) differ at captures 148 and 178. Quirk **Q-p_mobj-291** (new; it shares lines with Q-p_mobj-331).
9. **Hit while charging** (p_inter.c:793-796, 806-832, 894-895): the momentum is zeroed and the thrust added (`damage*8192*100/50`, a quarter unit per point of damage, p_inter.c:817) with the flag kept and no pain, so the soul flies away from the shooter with no friction and slams whatever it meets; the chainsaw adds no thrust (p_inter.c:808-810), so the charge ends next tic (inferred). (run) Item `SKULLSHT`: the soul charged at tic 111 and was hit by the pistol at 144, 158, 186, 256 and 284; `MF_SKULLFLY` stayed set from tic 111 to the run's end at 300, 189 tics, its `momx` changed only at the hits, and it entered no pain state in flight. Planted fault `shotfly` (momentum not zeroed, p_inter.c:795) differs at capture 145. The chainsaw case was not run. Quirk **Q-p_inter-793** (new).
10. A teleport line admits it (p_spec.c:523-530) and zeroes its momentum (p_telept.c:125); the charge ends next tic (inferred, not run in this phase).

**Removal at death.** The Lost Soul is the first monster the original removes: its last death state is `S_NULL` (info.c:736), so `P_SetMobjState` calls `P_RemoveMobj` (p_mobj.c:62-66) and `P_RunThinkers` frees it at its next turn (p_tick.c:101-113). `P_KillMobj` keeps `MF_NOGRAVITY` for it (p_inter.c:677-678), so the dying soul hangs where it was hit and drifts with any knockback. Nothing clears the pointers that name it (Q-p_mobj-546): a monster it slammed has it as `target` (p_inter.c:904-911), the player has it as `attacker` (p_inter.c:874), a barrel it wounded has it as `target`. After the free they can be read by `A_Chase` (p_enemy.c:683-684, 704-705), `P_DeathThink` (p_user.c:200-205, Q-p_user-200), the status bar face (st_stuff.c:800-817, Q-st_stuff-816), a barrel's explosion (Q-p_map-1227) and, new, a floater's `P_ZMovement` (p_mobj.c:263-273), which reads `target->x, y, z` on every airborne tic, also in the spawn state where `A_Chase` leaves the target set (Q-p_enemy-704). Quirk **Q-info-736** (new); the register's Q-p_inter-680 ("A killed monster is never removed") gets the exception. Wire 29 already refuses the reads of a freed respawned corpse with `SimError::FreedRead` (Q-p_mobj-408); the Lost Soul makes the same reads an ordinary event and adds the floater's.

(run) Item `SKULLDIE`: killed at tic 121, the soul kept `MF_NOGRAVITY` (of the two flag bits the item watches, only `MF_CORPSE` was added) and was removed at tic 154, 33 tics later; `totalkills` and the kill count stayed 0. Planted fault `soulnull` (`S_SKULL_DIE6` loops) differs at capture 155. Item `SKULLFRE`, with an observer build and two builds that fill a freed block: a barrel slammed by the soul at tic 77 kept it as `target`; the soul was killed at 377 and removed at 410, and its 264-byte block was then given out five times to new level allocations (tics 414, 451, 488, 645 and 666). When the barrel exploded (tic 678) its `target` named the mobj that then held the block, a live bullet puff, so `P_DamageMobj` ran with the puff as the source (p_inter.c:806-809). The zombieman the blast killed was credited to the player, but that branch counts every monster death without a player source (p_inter.c:683-697): a NULL source or the dead soul would have given the same credit, so in this item the stale pointer changed nothing observable, and option (b) of K5 would give the same run. A victim that survived would have taken the puff as its target (p_inter.c:904-911); no item shows that. The address build made no report, because the zone never returns a block to `malloc`, and the 0x00 and 0xff fills changed nothing, because the reuse came before the read (`tests/reference/e2_genuine.txt`, the `O` rows). Planted fault `soulswp` (the targets cleared before the removal) differs at capture 411. The floater's read, the status bar face and `P_DeathThink` were not reached by an item in this phase.

### 2.4 The Cyberdemon

(read) `A_Hoof` and `A_Metal` start `sfx_hoof` and `sfx_metal` and call `A_Chase` (p_enemy.c:1759-1769). `A_Look` starts the sight sound with **no origin** (full volume) for this type and the Spider Mastermind (p_enemy.c:653-658); so does `A_Scream` for the death sound (p_enemy.c:1561-1566). Such a sound is cut by a pickup sound, which also has no origin (existing Q-s_sound-349). `A_CyberAttack` (p_enemy.c:969-976) faces the target and fires one rocket; it tests only that a target exists, so the three rockets of a volley go even at a target that died after the first (inferred, not run). On waking, `A_Look` enters the first run state, whose `A_Hoof` runs at once: the sight sound with no origin, then `sfx_hoof` on the Cyberdemon, then, on 3 of 256 draws, its active sound, which replaces the hoof on the same origin (p_enemy.c:770-775; s_sound.c:349; read).

`P_CheckMissileRange` halves the distance for this type and then caps it at 160 instead of 200 (p_enemy.c:239-244, 249-250), so at any range the Cyberdemon fires on at least 96 of 256 draws (inferred). (run) Item `CYBRANGE`: 11 rockets in 700 tics at an invulnerable player 1,536 units away; planted fault `cybcap` (cap 100) differs at capture 251. `PIT_RadiusAttack` skips it (p_map.c:1173-1177): no blast hurts it, its own included. (run) Item `CYBATK`: its own rockets exploded near it and its health stayed 4000; it started `sfx_cybsit` once, `sfx_hoof` 3 times, `sfx_metal` once and `sfx_rlaunc` 3 times. Planted fault `immune` (`MT_CYBORG` dropped from the test) differs at capture 54. Thrust on it is `damage*819200/1000`, about a 1/80 unit per point (p_inter.c:817; inferred). Its rocket is `MT_ROCKET` with the Cyberdemon as `target`, so the splash makes every monster it hurts turn on the Cyberdemon (p_enemy.c:1598-1601; p_inter.c:904-915), and the species rule makes a rocket explode harmlessly on another Cyberdemon (p_map.c:299-313).

**Wider than `MAXRADIUS`.** Its radius is 40 (info.c:1671); `MAXRADIUS` is 32 (p_local.h:51). `P_CheckPosition` searches the things of blocks out to the mover's box plus 32 (p_map.c:416-423), and so do the teleport stomp (p_map.c:155-158) and the sector block boxes of `P_ChangeSector` (p_setup.c:560-572). A thing moving toward the Cyberdemon whose centre lies in a block outside that search therefore misses it, and for some positions on the block grid can overlap its edge by up to 8 units (inferred). Quirk **Q-p_map-420** (new). Not run in this phase: the natural planted fault is in p_local.h, and the variant builds of `tools/reference/e2_goldens.py` recompile only `.c` files. Rust refuses any type with a radius above 32 (`crates/doom-sim/src/lib.rs:1137-1142`, `lifecycle.rs:622-628`; read). On Nightmare a Cyberdemon corpse respawns through `P_CheckPosition` with its radius of 40 at its spawn point (p_mobj.c:370), so the same search limit applies there (inferred); a Cacodemon corpse respawns like any monster, and the Lost Soul never does (read; no respawn was run in this phase).

**What a player sees on E2M8** (census and inferred): one Cyberdemon on every skill and, on the hard skill bit, 20 Lost Souls; no exit line, so the level ends only with the boss ([§5.3](#53-the-boss-death-on-e2m8)).

**A first step away from the target** (run, seen while the items were built; read p_mobj.c:491, p_enemy.c:379, 384-396, 441-447). A monster spawns with `movedir` 0, east (the mobj is zero-filled), and `P_NewChaseDir` drops the reverse of its last direction from the direct choices and tries the last direction next. So a monster east of its target and within 10 units of its row first walks east, away from it. The Lost Soul, the Cacodemon and the Cyberdemon all did so in the item rooms, several of which needed a wall behind the monster. It is Episode 1's code too, not new to Episode 2.

### 2.5 Every site that names these types

(read: a grep of `linuxdoom-1.10/*.c` outside info.c for the five type names)

| Site | Effect in Episode 2 |
| --- | --- |
| p_enemy.c:239-244, 249-250 | missile range halved for the Cyberdemon and the Lost Soul; the Cyberdemon's cap is 160 |
| p_enemy.c:653-658, 1561-1566 | the Cyberdemon's sight and death sounds have no origin |
| p_enemy.c:966, 975 | the two missiles |
| p_enemy.c:1641, 1658 | `A_BossDeath`: the Cyberdemon on E2M8 (and on E4M6, retail) |
| p_map.c:1175-1177 | no blast hurts the Cyberdemon |
| p_inter.c:677-678 | a dead Lost Soul keeps `MF_NOGRAVITY` |
| p_mobj.c:767-773 | `-nomonsters` skips the Lost Soul by name |
| p_spec.c:508, 512 | rockets and Cacodemon balls cross special lines inertly |
| g_game.c:1426, 1434 | the fast table sets the Cacodemon ball's speed |
| p_pspr.c:556 | the player's rocket (already admitted) |
| p_enemy.c:1471, 1487, 1493, 1860, 1885, 1967; f_finale.c:346-356 | Doom II only (the Pain Elemental, the boss brain, the cast): not reached |

### 2.6 Quirks of §2

New rows: Q-p_enemy-183, Q-p_enemy-298, Q-p_map-275, Q-p_map-284, Q-p_map-420, Q-p_mobj-150-3, Q-p_mobj-189, Q-p_mobj-204, Q-p_mobj-273, Q-p_mobj-291, Q-p_mobj-428-2, Q-p_inter-793, Q-p_telept-106, Q-info-736. Edited: Q-p_inter-680 (the Lost Soul is removed). Existing rows these monsters reach (no change): Q-p_enemy-174, Q-p_enemy-185, Q-p_enemy-216, Q-p_enemy-704, Q-p_mobj-60, Q-p_mobj-94, Q-p_mobj-150, Q-p_mobj-152 (the charge and the rocket split only toward +x and +y), Q-p_mobj-331, Q-p_mobj-428, Q-p_mobj-546, Q-p_mobj-876, Q-p_map-252, Q-p_map-263, Q-p_map-299, Q-p_map-536, Q-p_map-1221 (the rockets' 3 x 3 blast window), Q-p_map-1227, Q-p_inter-705, Q-p_inter-726, Q-p_inter-817, Q-p_inter-894, Q-p_inter-904, Q-p_maputl-428 (hitscans miss a radius-40 thing more often; inferred), Q-p_tick-113, Q-p_user-200, Q-st_stuff-816, Q-s_sound-349.

## 3. The weapon, ammunition, pickups and decorations Episode 2 adds

(census) New thing types besides the monsters: the plasma rifle (2004, on every map but E2M8), the cell (2047) and the cell pack (17), the three skull keys (38, 39, 40, one of each on E2M6 and on E2M9), invulnerability (2022, 2 on one map), berserk (2023, on 6 maps; Episode 1 also places it, and it is not admitted there either) and 27 decoration types. No BFG is placed.

### 3.1 The plasma rifle

(read) `weaponinfo[wp_plasma]` uses cells with the states `S_PLASMA` (ready), `S_PLASMA1` (attack) and `S_PLASMAFLASH1` (d_items.c:94-102). `S_PLASMA1` lasts 3 tics with `A_FirePlasma` and leads to `S_PLASMA2`, 20 tics with `A_ReFire` (info.c:213-214); the two flash states are full-bright, 4 tics, `A_Light1` (info.c:215-216).

- **Cadence** (read p_pspr.c:91-93, 343-356; run, below): with fire held, `S_PLASMA2`'s `A_ReFire` runs on entry and fires again, so the rifle fires every 3 tics; the 20-tic cool-down is seen only after release. Each new flash replaces the last before it ends, so `extralight` stays 1 for the whole burst (with Q-p_pspr-875).
- **Draws per shot** (read): `A_FirePlasma` takes a cell with no test, draws `P_Random()&1` for the flash frame, then `P_SpawnPlayerMissile` (p_pspr.c:577-589), whose `P_SpawnMobj` and `P_CheckMissileSpawn` draw once each (p_mobj.c:506, 870). It never sets the player's `S_PLAY_ATK2` (the pistol, the shotgun and the chaingun do, p_pspr.c:653, 676, 742, and `A_GunFlash`, p_pspr.c:453, for the launcher), so the player sprite stays in `S_PLAY_ATK1` (12 tics, info.c:290), re-entered on every shot.
- **A burst, tic by tic** (inferred from the lines above and Q-p_pspr-875, and seen in the run below; fire first seen at tic 0 with the rifle ready):

  | Tic | Weapon | Flash | `extralight` | Draws |
  | --- | --- | --- | --- | --- |
  | 0 | `S_PLASMA1` entered (3 tics), a cell taken | `S_PLASMAFLASH1` or `2`, 4 tics, 3 left after the tic | 1 | flash, `lastlook`, ball tics |
  | 3, 6, ... | `S_PLASMA2`'s `A_ReFire` fires again | replaced before it ends | 1 | the same three |
  | first `A_ReFire` with fire up | `S_PLASMA2` runs its 20 tics | ends within 3 tics: `S_LIGHTDONE`, `A_Light0` | 0 after it | none |

  With the last cell fired and fire held, `A_ReFire`'s `P_CheckAmmo` lowers the rifle at once, with no cool-down (inferred; not run in this phase: no item runs out of cells). (run) Item `PLASFIRE`: the pickup gave 40 cells; fire held from tic 44 took one cell every 3 tics (40 to 30 by tic 71); the flash took its two states as the draw fell; `extralight` was 1 from tic 44 to tic 74; a zombieman died at 62. Planted faults `plasflash` (no flash draw, p_pspr.c:586) and `plasdmg` (damage 4, info.c:2012) differ at captures 45 and 63.
- **The ball** (read): `MT_PLASMA` speed 25, radius 13, damage 5 (info.c:1992-2016): `((P_Random()%8)+1)*5` on contact (p_map.c:323), no splash, a death state with no action (info.c:245-249), and `P_ExplodeMissile`'s draw (p_mobj.c:96). It crosses special lines inertly (p_spec.c:506-518 lists it). Its aim is the rocket's three-trace autoaim (p_mobj.c:934-987).
- **`P_CheckAmmo`'s order** (p_pspr.c:161-240): plasma first (owned, cells, not shareware), then the super shotgun (commercial only), chaingun, shotgun, pistol, chainsaw, launcher, BFG, fist. The BFG is chosen only with **more than** 40 cells although 40 fire it, and the super shotgun only with more than 2 shells (p_pspr.c:169-174, 191-196, 220-225); neither is reachable in Episode 2. Quirk **Q-p_pspr-169** (new; read, not run). (run) Item `PLASOUT`: with the shells gone at tic 308, the rifle was made pending at 342 and ready at 357; fault `plasfirst` (p_pspr.c:187 tests for shareware) differs at capture 343.
- **Selection** (read): key 6 sends `BT_CHANGE` with weapon 5 (g_game.c:341-348); `P_PlayerThink` changes only to an owned weapon that is not ready, and to plasma or BFG only outside shareware (p_user.c:307-318). The Rust input already builds key 6 (`crates/doom-game/src/input/ticcmd.rs:326-332`; read). (run) Item `PLASKEY`: key 2 brought the pistol, key 7 did nothing, key 6 brought the rifle; fault `key6` (p_user.c:314) differs at capture 76.
- **The pickup** (p_inter.c:630-635, 198-219): outside a net game `P_GiveAmmo(am_cell, 2)` comes first (40 cells, 80 on skills 0 and 4, p_inter.c:95-101), then the gun is owned and made pending, then `GOTPLASMA`, `sfx_wpnup` and the status bar's evil grin (st_stuff.c:772-794). Because the gun is owned only after the cells, the cell switch inside `P_GiveAmmo` (p_inter.c:140-147) cannot fire for a first rifle; a second rifle picked up with 0 cells while the fist or pistol is ready switches through it (inferred).

The BFG cannot be reached: `weaponowned[wp_bfg]` is written only by its pickup and the cheats (p_inter.c:603; st_stuff.c:570, 584), and neither is in Episode 2 or the port (inferred).

### 3.2 Cells

(read) `maxammo[am_cell]` 300 and `clipammo[am_cell]` 20 (p_inter.c:58-59); the cell gives 20, the pack 100 (p_inter.c:565-575), doubled on skills 0 and 4 and refused when full (p_inter.c:87-101); the backpack doubles every maximum and gives 20 cells (p_inter.c:589-599). Picking up cells with none switches to the rifle only from the fist or the pistol and only if it is owned (p_inter.c:113-114, 140-147). The Rust code already has that switch (`crates/doom-sim/src/world_pickups.rs:772-773`) and a backpack that gives cells (read). (run) Items `CELLS2`, `CELLS4` and `CELLS0`: on skill 2 a cell, a pack, a backpack, a rifle and a pack gave 20, 120, 140 (maximum 600), 180 and 280; on skills 4 and 0 every amount was doubled, the backpack's 20 too (40, 240, 280, 360, 560). Faults `cellclip`, `celldbl` and `babydbl` differ at capture 1. The switch on cells from 0 was not run.

### 3.3 Skull keys

(read) The three skulls are `MF_SPECIAL|MF_NOTDMATCH`, card indices 3 to 5 (info.c:2408-2482; doomdef.h:164-171). Every lock tests the card **or** the skull of its colour (p_doors.c:369-410 for 26-28 and 32-34; p_doors.c:206-256 for 99 and 133-137). (census) Specials 99 and 133-137 are on no Episode 2 map; E2M6 and E2M9 place no key card, so their locked doors (27, 32, 33, 34) open only with the skull test, which the Rust door code already makes (`crates/doom-sim/src/movers.rs:544-571`; read).

A key already held is picked up again in single player and vanishes with the pickup sound and the flash but no message: every key case breaks to the common tail outside a net game (p_inter.c:421-467, 655-660). Quirk **Q-p_inter-421a** (cards, reproduced by wire 23) and **Q-p_inter-421b** (skulls, new). `P_GiveCard` assigns `bonuscount` (Q-p_inter-281). A second skull of a held colour was not run in this phase. (run) Item `KEYSKULL`: the blue skull, taken at tic 14, opened a DR 26 door at tic 40; a use at a D1 34 door gave the yellow-key message (index 39) and one `sfx_oof`; fault `skulldoor` (p_doors.c:376 tests the card) differs at capture 41. The locks 27, 28, 32 and 33 were not run.

The status bar shows the skull when both of a colour are held (st_stuff.c:953-959; run, item `KEYBOTH`, rendered: fault `keybox` differs in the frames only, at frame row 98). The 1.10 automap never reads `cards` (am_map.c, grep; read).

### 3.4 Invulnerability

(read) `MT_INV` is counted in `totalitems` (`MF_COUNTITEM`, info.c:2564-2586). `P_GivePower` sets 1050 tics and always succeeds (p_inter.c:294-298). The count goes down in a live player's think (p_user.c:342-343; a dead player keeps it, Q-p_user-258).

- **Damage** (p_inter.c:799-852): the thrust and its fall-forward draw come **before** the test `damage < 1000 && invulnerability`, so an invulnerable player is still pushed and still costs the draw (existing Q-p_inter-806b). Nothing in single-player Doom 1 deals 1000 or more to a player (the only source is a telefrag, which a monster makes only on map 30, p_map.c:102-105; inferred, not run). No pain draw, `attacker` or `damagecount` follows. No monster code reads the power (grep of `linuxdoom-1.10/*.c`).
- **The picture** (p_user.c:363-370): the inverse colour map while more than 128 tics are left or bit 3 of the count is set; it is tested before the light visor, which it hides. It beats full-bright for things and the weapon (r_things.c:578-592, 716-736); the sky stays normal (Q-r_plane-398b). The pickup happens during the thinkers, after the player's own think, so the inverse view starts on the next tic's frame, while the god face starts on the pickup tic, because `ST_Ticker` runs after `P_Ticker` (p_tick.c:148-152; g_game.c:729-731; inferred). In the last 128 tics the view blinks: inverse while bit 3 of the count is set, normal otherwise. (run) Item `INVUL` (rendered): power 1050 at tic 0, `fixedcolormap` 32 from tic 1, normal for one tic at 922 (count 128), inverse again from 923 (count 127, bit 3 set), then a change every 8 tics (931, 939, ...); fireballs and a 20-point floor took no health until tic 1056, after the power ended at 1050. Planted faults `inv1000` (`damage < 1`, p_inter.c:847) and `invblink` (`4*16`, p_user.c:365) differ at captures 33 and 923. The face is the god face at priority 4 (st_stuff.c:897-910), beaten by the evil grin and the rampage face.
- Sector special 11 clears the god cheat but not this power (p_spec.c:1054-1063), so the exit room at 10 health or less would wait for the power to end. (census) No Episode 2 sector has special 11 and Episode 1 has no invulnerability, so this is unreachable in both; quirk **Q-p_spec-1056** (new) records it.

### 3.5 Berserk

(read) `P_GivePower(pw_strength)` heals to 100 (never above), sets strength to 1 and always succeeds (p_inter.c:233-238, 319-323); the pickup makes the fist pending only if the ready weapon is not the fist (p_inter.c:495-502). Quirk **Q-p_inter-499** (new; inferred). Strength counts up every live tic with no bound (p_user.c:339-340); levels clear it (g_game.c:785). `A_Punch` multiplies by 10 (p_pspr.c:476-479); the chainsaw is unchanged. Key 1 toggles between fist and chainsaw while strength is set (p_user.c:290-296, Q-p_user-290). The red tint is palette 3 below strength 256, palette 2 below 768, then none (st_stuff.c:1008-1027; inferred arithmetic; Q-st_stuff-1010). (run) Item `BERSERK`: health 90 to 100 at tic 118, strength counting from 1, the fist ready at 134, one punch took a zombieman from 20 to −120; fault `berserkx` (`*2`, p_pspr.c:479) differs at capture 154. The fist and chainsaw toggle and the mid-change case of Q-p_inter-499 were not run.

### 3.6 The status bar and the player sprite

(read) The arms panel lights digit 6 for the rifle for the first time; digit 7 (BFG) stays dark (st_stuff.c:1316-1324). The ready ammunition is the cells (st_stuff.c:932-935). The weapon sprites `PLSG` and `PLSF` and the ball's `PLSS`/`PLSE` are new lumps for the drawer, which looks a weapon's sprite up through the state table (`crates/doom-render/src/r_things.rs:716-722`) and orders the colour maps as the C does (`r_things.rs:757-765`; read). The renderer already has the inverse colour map (`crates/doom-render/src/view.rs:121-139`), the skull icons in the key boxes, the god face and the berserk palette term (`crates/doom-render/src/st_stuff.rs:229-231, 299-301, 384-386`), all unreached (read). The pickup messages of the eight new pickups need message codes the simulation lacks (inferred).

### 3.7 Decorations

(census and read) 27 decoration types are new to the port. All have health 1000 and none is shootable, a pickup or counted.

- **List only** (a spawn state of -1 tics or a closed loop, height 16, on the floor): 18 and 19 (dead former human and sergeant, info.c:4046-4070, 4150-4174, flags 0), 21 and 22 (dead demon and Cacodemon, flags 0), 27, 28, 30-33, 37 (solid, static), 29, 36, 41, 45, 55-57 (solid, animated). The Rust predicates already accept this shape (`crates/doom-sim/src/e1m1_rules.rs:199-240`); the lists name nine types (`crates/doom-sim/src/e1m1_rules.rs:43-51, 59-60`, used at 146-150; read).
- **Thing 23, the dead Lost Soul**, spawns in `S_SKULL_DIE6`, 6 tics then `S_NULL` (info.c:736, 4100): with the start draw it is removed 1 to 6 tics after the level starts and is never seen in play (p_mobj.c:787-788, 62-66). (run) Item `DEADSOUL`: removed at tic 4, while things 21 and 22 stay; fault `soulnull` differs at capture 5. Quirk **Q-info-736-2** (new). (census) 3 on one map.
- **Hanging things**, 49-52 (solid, heights 68 and 84) and 60-63 (not solid, heights 52 and 68) (census: 20 placed, 11 of them thing 62, of which 2 carry each skill bit): `MF_SPAWNCEILING|MF_NOGRAVITY` (info.c:3734-3990), so they spawn at `ceilingz - height` with no fit test (p_mobj.c:779-780, 524-525) and run `P_ZMovement` every tic because `z != floorz` (p_mobj.c:428-431). The solid ones block every walker under them at any height (Q-p_map-252). (run) Item `HANGING`: a solid hanging body 84 high under a ceiling of 192 sat at z 108 and stopped the player at x 157.9; fault `spawnceil` (no ceiling spawn, p_mobj.c:779) differs at capture 0. A ceiling that comes down pushes them down; a rising ceiling does not lift them (p_map.c:542-552). (run) Item `HANGDOOR`: a hanging body (thing 60) at z 60 in a door sector was pushed down by the closing door to z 0, the floor, and stayed there when the door reopened at tic 88; fault `hangfloor` (p_map.c:542 treats it as on its floor) differs at capture 25. A thing pushed below its floor is put on the floor by `P_ZMovement`'s clamp (p_mobj.c:284-311), and from then on it follows the floor (inferred; a moving floor under it was not run). Quirk **Q-p_map-550** (new). The Rust load check tests the fit of every placed thing but a wire 29 monster at its floor (`crates/doom-sim/src/spawning.rs:665-675`; read), which for a hanging thing taller than its sector refuses where the C places it.

### 3.8 Quirks of §3

New rows: Q-p_pspr-169, Q-p_inter-421a, Q-p_inter-421b, Q-p_inter-499, Q-p_spec-1056, Q-info-736-2, Q-p_map-550. Existing rows reached (no change): Q-p_pspr-875, Q-p_mobj-152, Q-p_mobj-176, Q-p_mobj-428, Q-p_mobj-876, Q-p_inter-281, Q-p_inter-806b, Q-p_user-258, Q-p_user-290, Q-st_stuff-774, Q-st_stuff-877, Q-st_stuff-1010, Q-st_stuff-1322, Q-st_lib-223, Q-r_plane-398b, Q-p_map-252, Q-p_map-1290a, Q-p_mobj-479a.

## 4. The line and sector specials not admitted today

(read) Wire 29 admits a line special only if it is listed in `mover_rules.rs`; every other number reaches `_ => return Err(PursuitError::Specials.into())` (`crates/doom-sim/src/mover_rules.rs:534`). Of the 24 Episode 2 line specials that no Episode 1 map uses, it admits one, the W1 exit 52 (census, read). Every Episode 2 sector special is admitted (`crates/doom-sim/src/sector_thinkers.rs:39`).

| Special | Meaning | Trigger | Lines (census) | Maps (census) |
| --- | --- | --- | ---: | --- |
| 73 | crush and raise, slow | WR | 8 | M2 5, M4 2, M6 1 |
| 74 | stop crusher | WR | 11 | M2 3, M4 7, M6 1 |
| 77 | crush and raise, fast | WR | 6 | M2 2, M4 4 |
| 56 | raise floor and crush | W1 | 1 | M4 |
| 3 | close door | W1 | 1 | M4 |
| 75 | close door | WR | 4 | M8 |
| 29 | raise door (open, wait, close) | S1 | 1 | M1 |
| 61 | open door, stay | SR | 1 | M6 |
| 10 | lift down, wait, up | W1 | 1 | M2 |
| 21 | lift down, wait, up | S1 | 1 | M2 |
| 14 | raise 32 and change flat | S1 | 1 | M1 |
| 87 | perpetual lift | WR | 6 | M2 3, M3 3 |
| 89 | stop perpetual lift | WR | 10 | M2 5, M3 5 |
| 19 | lower floor to highest neighbour | W1 | 5 | M2 3, M4 2 |
| 102 | lower floor to highest neighbour | S1 | 9 | M1 3, M2 2, M4 1, M7 3 |
| 37 | lower floor to lowest and change | W1 | 7 | M1 6, M6 1 |
| 30 | raise floor to shortest lower texture | W1 | 1 | M2 |
| 58 | raise floor 24 | W1 | 5 | M4 |
| 59 | raise floor 24 and change | W1 | 5 | M2 |
| 13 | light to 255 | W1 | 4 | M2 |
| 104 | lights to darkest neighbour | W1 | 1 | M5 |
| 24 | raise floor | G1 | 1 | M4 |
| -1 | (none: 65535 in the WAD) | none | 1 | M7 |
| sector 4 | strobe, 20 damage | floor | 5 sectors | M2 3, M7 2 |
| sector 5 | 10 damage | floor | 18 sectors | M1 10, M2 3, M3 1, M4 1, M5 1, M7 2 |

(census) E2M8 has line specials 7 (4 lines), 75 (4) and 86 (4) and no other, and no sector special; specials 99, 133-137 and sector special 11 are on no Episode 2 map.

### 4.1 Crushers (73, 74, 77)

(read) `EV_DoCeiling` (p_ceilng.c:171-245) first restarts stopped ceilings with the line's tag, then skips busy sectors and gives each free tagged sector a ceiling thinker with `crush` true, bottom 8 units above the floor, direction down, speed 1 (73) or 2 (77), registered by `P_AddActiveCeiling`, which drops it silently when all 30 slots are full (Q-p_ceilng-251). `T_MoveCeiling` (p_ceilng.c:52-164): up to the top without crushing, then down again, for ever; on a crushed step the slow type drops to `CEILSPEED/8` and the fast type is not in that list (p_ceilng.c:147-158); the slow type returns to full speed only at the bottom (p_ceilng.c:130-134). So a 73 crawls at 1/8 unit a tic from its first crushed step to the bottom, even after the victim is gibs (inferred). (run) Item `CRUSH73`: the speed went from 65,536 to 8,192 at the first crushed step (tic 97) and stayed there to the run's end; the zombieman was hit at tics 100 and 104 and died. Item `CRUSH77`: speed 131,072 throughout, hits at 64 and 68. Planted faults `slow73` and `fast77` differ at captures 98 and 62. Quirk **Q-p_ceilng-154** (new). `sfx_stnmov` plays every 8 tics while moving (p_ceilng.c:68-80, 112-121).

**Crushing.** On a step that does not fit, `T_MovePlane` with `crush` returns `crushed` **without** undoing the step (p_floor.c:156-159), so the ceiling keeps coming down into the thing. `PIT_ChangeSector` (p_map.c:1257-1313) then gibs a dead thing, removes a dropped item, leaves a non-shootable one, and for a shootable one sets `nofit` and, every fourth tic (`!(leveltime&3)`), deals 10 damage with no source and spawns `MT_BLOOD` with one spawn draw and four momentum draws, two per axis, in an order C leaves open (p_map.c:1298-1309; Q-p_map-1307, Q-p_map-1298a). Three consequences (inferred):

- **Any thing in the block box.** `P_ChangeSector` visits every linked thing in the sector's block box (p_map.c:1332-1334), so a shootable thing that does not fit where it stands is damaged by a crusher even outside its sector (for example a monster squeezed by a 56 floor nearby). Quirk **Q-p_map-1298-2** (new; not run in this phase).
- **A double hit at the bottom.** On the last step `T_MovePlane` calls `P_ChangeSector` with `crush`, undoes the step and calls it again with `crush` still true (p_floor.c:135-147), so on a damage tic a thing that fits at neither height takes 10 twice and two bloods spawn. The same holds for a crushing floor's last step (p_floor.c:97-108). (run) Item `CRUSH56` shows it on the crushing floor: the Baron was hit every 4 tics and twice on the last step (health 860 to 840 at tic 144). It happens only when the last step falls on a damage tic: a first version of the room, with a ceiling of 128, put the last step on tic 145 and showed no double hit. Planted fault `crush56` (the undo call with `crush` false, p_floor.c:105) differs at capture 145. A crusher's bottom step was not run. Quirk **Q-p_floor-139** (new).
- **Blood that crosses lines.** Crush blood has momentum and is no missile, so its moves reach `P_CrossSpecialLine`, whose filter excludes only six missile types (p_spec.c:506-518): it can lower a 10 or 88 lift (and use up the 10) and be teleported by 97 (p_telept.c:64-66). Quirk **Q-p_map-1307-2** (new). Not run in this phase: the item would need a room built to let the blood move clear of the crusher, which was left out.

**74** (p_ceilng.c:314-335) parks every moving ceiling with the tag (direction 0, function NULL, kept in the thinker list and the sector busy). Any of the three crush types restarts every parked ceiling with the tag in its old direction and speed (p_ceilng.c:184-193, 291-306), so a 77 line restarts a stopped 73 as a slow crusher, possibly at 1/8 speed (inferred). (run) Item `STOP74`: the 74 line stopped the crusher at tic 95 with its thinker kept; the 77 line restarted it at 185 in its old direction (−1) and at its old speed (65,536); its type is not written by the restart (read). Planted fault `stop74` (the fast type dropped from the restart list, p_ceilng.c:187) differs at capture 186. Quirk **Q-p_ceilng-190** (new).

**A door use on a crusher's sector.** `EV_VerticalDoor` casts any `specialdata` to a door and flips its `direction` (p_doors.c:416-436). In `ceiling_t` the bytes of `direction` hold `speed` on both the 32-bit and the LP64 layout, so a player's DR use writes -1 into the crusher's speed and it creeps the wrong way at 1/65536 unit a tic (inferred from p_spec.h's structures). (run) Item `DRCRUSH`: the use at tic 38 wrote −1 into the moving crusher's `speed`, and the ceiling then crept up 1/65,536 unit a tic; planted fault `drpun` (the write replaced by a return, p_doors.c:433) differs at capture 39. Existing Q-p_doors-416 (edited to name the ceiling); Rust refuses the use with the `MoverFamily` witness (`crates/doom-sim/src/movers.rs:580-585`; read). (census) No geometry is in the census, so whether an Episode 2 door shares a sector with a crusher is not known.

### 4.2 The crushing floor (56)

(read) `raiseFloorCrush` (p_floor.c:317-329) rises at speed 1 with `crush` to the lowest neighbouring ceiling, at most its own, **minus 8**. An ordinary step into a thing is kept and crushes (p_floor.c:112-123); the last step that does not fit undoes itself and returns `pastdest` (p_floor.c:97-108), so the thinker is removed one step short (Q-p_floor-73). A monster that survives the climb stays squeezed in the last gap, cannot move (`P_TryMove` refuses where it does not fit, p_map.c:468-469) and is never damaged again by this floor (inferred). (run) Item `CRUSH56`: the zombieman died at tic 100; the floor stopped at 119, 8 below the ceiling of 127; the Baron was left alive in the gap at 840.

### 4.3 Close doors (3, 75) and switch doors (29, 61)

(read) 3 and 75 call `EV_DoDoor(close)`: the top is the lowest neighbouring ceiling minus 4, direction down, speed 2, and `sfx_dorcls` even if the door is shut (p_doors.c:305-311); 3 is cleared whatever happened (p_spec.c:549-553), 75 never (p_spec.c:802-805). 29 (`normal`) and 61 (`open`) change the switch only if a door started (p_switch.c:401-405, 538-542). Only a player triggers any of them. `EV_DoDoor` skips a sector that already has a mover (p_doors.c:278-279), so a 75 line does not shut a DR door the player has just opened while it waits.

Going down, a blocked `close` door does not go back up: it retries every tic (p_doors.c:155-157). Going up, `T_VerticalDoor` removes only `blazeOpen`, `close30ThenOpen` and `open` at the top (p_doors.c:175-194). A close door sent up by a DR use (p_doors.c:416-436) therefore stays a thinker at its top, with the sector busy for every other line, until another DR use sends it down (inferred). (run) Item `CLOSE3`: the door stopped at height 56 on a zombieman and kept direction −1 for 160 tics, with no damage. Item `CLOSE75`: a DR use at tic 38 sent the closing door up; from tic 49 it rested at its top (124 units) as a thinker of type close, direction 1, to the end, and a WR 86 line then did nothing. Item `SW29`: the SR 61 switch started a 35-tic button and its texture came back at tic 36; the S1 29 switch used on a busy door changed nothing and kept its special. Planted faults `close3`, `close75` and `sw29` differ at captures 62, 51 and 29. Quirk **Q-p_doors-177** (new). (census) The four 75 lines are on E2M8, which also has four WR 86 open lines.

### 4.4 Plats and the stop line (10, 21, 14, 87, 89)

(read) `EV_DoPlat` (p_plats.c:138-254) skips busy sectors and registers every plat in one of 30 slots, stopping the game when all are full (p_plats.c:288-299; Q-p_plats-298).

- **10 and 21** are the admitted lift of 88 and 62 under new triggers (p_plats.c:207-218). **10 is in the non-player list** (p_spec.c:528) and is cleared whatever happened (p_spec.c:582): a walking monster lowers the lift and uses up the line, and a player arriving later finds special 0 (existing Q-p_spec-503b and Q-p_spec-543). (run) Item `PLAT10`: an imp crossing at tic 230 lowered the lift and cleared the line; fault `plat10` (case 10 dropped from the list) differs at capture 231. The Rust crossing clears a line for a player only (`crates/doom-sim/src/line_triggers.rs:137-143`; read).
- **14** (p_plats.c:197-205): rises 32 at half speed, copies the floor flat of the switch's front sector at once, keeps the sector special, and never writes `low`, so a rise blocked by a thing turns down toward an uninitialised `low` (p_plats.c:73-79). The sibling of Q-p_plats-185: quirk **Q-p_plats-197** (new), a refuse-the-tic witness like `PlatBlocked` (`crates/doom-sim/src/movers.rs:1124-1135`; read). (run) Item `PLAT14`: the floor rose 32 at half speed and took the switch sector's flat at activation; fault `plat14` (its own flat) differs at capture 3. The blocked rise was not run.
- **87** (p_plats.c:153-158, 233-249) first restarts stopped plats with the tag, then gives each free tagged sector a perpetual plat between its lowest and highest neighbouring floors (wait 105) whose first direction is **`P_Random()&1`**, one draw per new plat in sector order (p_plats.c:246). It has no removal case (p_plats.c:89-103), so each holds a slot for the rest of the level (inferred).
- **89** (p_plats.c:273-286) stops every plat with the tag **whatever its type**: status in stasis, function NULL, the thinker kept and the sector busy. Only 87 calls `P_ActivateInStasis` (p_plats.c:154-158), so a down-wait-up lift stopped by an 89 ignores its own 88, 62, 10 or 21 line until an 87 line with the same tag restarts it. (run) Item `PERP87`: the two perpetual plats started with status 1 and 0, one draw each; the 89 line, tag 2, froze the down-wait-up lift with its tag at tic 55, while the perpetual plats, on tag 1, kept moving; that lift's 88 line then did nothing; the 87 line restarted it (tic 86). Planted faults `perpdraw` (the draw inverted) and `stopany` (89 stops perpetual plats only) differ at captures 25 and 56. Quirk **Q-p_plats-284** (new).

### 4.5 Floors (19, 102, 37, 30, 58, 59)

(read) `EV_DoFloor` (p_floor.c:259-444) skips busy sectors, and `T_MoveFloor` (p_floor.c:209-254) ignores `crushed` and applies a change type at the end.

- **19 and 102, `lowerFloor`**: the destination is the highest neighbouring floor, searched from -500 units (p_spec.c:297-316; Q-p_spec-297), at speed 1 (p_floor.c:291-297). Beside a higher neighbour, the down branch's test `floor - speed < dest` is true at once and the floor is set to the higher value in one tic (p_floor.c:66-79). (run) Item `LOWER19`: the floor went from 0 to 32 in one tic (tic 25), the player with it; fault `lower19` (the lowest neighbour instead) differs at capture 26. The twin of Q-p_floor-307: quirk **Q-p_floor-295** (new).
- **37, `lowerAndChange`** (p_floor.c:403-438): lowers to the lowest neighbouring floor and looks for a model: a two-sided line of the sector whose other sector's floor is at the destination; that sector's flat and special are copied at the end (p_floor.c:241-243). **The search's bound is not the sector's line count.** The loop runs while `i < sec->linecount` (p_floor.c:411), and inside it `sec` is set to the other sector of each two-sided line it tests (p_floor.c:417, 428), while `twoSided`, `getSide` and `getSector` go on indexing the tagged sector's own lines (p_spec.c:204-240). After the first two-sided line the bound is that neighbour's line count. A neighbour with fewer lines ends the search early, so a matching line further on is never reached: no copy, the sector's own flat stays and `newspecial` is left uninitialised (Q-p_floor-242b). A neighbour with more lines makes the loop read the line pointers after the sector's own, which belong to the next sectors in `P_GroupLines`' buffer (p_setup.c:536-547), and a sector on such a line can donate a foreign flat and special; for the last sector the read goes past the buffer's end (inferred). Quirk **Q-p_floor-411** (new; read, not run in this phase: `LAC37` finds its model before the bound matters). A neighbour that is a secret not yet found (9) makes the lowered sector a second secret, which `totalsecret` never counted. (run) Item `LAC37`: the floor went from 64 to 0 and at the end took the flat `M5FLAT5` and special 9, a second secret sector, with `totalsecret` still 1; fault `lacbreak` (the last match wins) differs at capture 26. Quirk **Q-p_floor-422** (new). With no match, `newspecial` is uninitialised (Q-p_floor-242b, reachable now: 7 lines, and also when a match exists but the bound ends the loop first).
- **30, `raiseToTexture`** (p_floor.c:372-400): `minsize` starts at `MAXINT` (doomtype.h:48) and becomes the shortest lower texture on the sector's two-sided lines; the test `>= 0` admits texture 0, which "-" maps to (r_data.c:701-702), so a missing lower texture counts with the height of the first texture (quirk **Q-p_floor-385**, new; run, item `RAISE30`: the floor rose to 128, the height of our texture 0, though every real lower texture was 256; fault `tex0` differs at capture 26); a tagged sector with no two-sided line adds `MAXINT` to its floor, a signed overflow (quirk **Q-p_floor-374**, new; not run in this phase: the overflow build would stop there, so an item needs a declared adapter or a refusal).
- **58 and 59, `raiseFloor24`** (p_floor.c:347-370): 24 units up with no test against the ceiling. 59 also copies the line's front sector's flat and special into the target sector when it is crossed, before the floor moves (p_floor.c:368-369), so a copied 9, 4, 5, 7, 16 or 11 makes the raised floor a second secret, hurt, or exit (inferred). (run) Item `RAISE58`: the 58 floor rose 24 to stand above a ceiling at 16; the 59 line copied the flat `NUKAGE1` and special 7 when crossed (tic 40); fault `copy59` (the target's own special) differs at capture 41. Quirk **Q-p_floor-368** (new).

### 4.6 Lights (13, 104)

(read) 13 sets every tagged sector to 255 and is cleared (p_spec.c:591-595; p_lights.c:270-307); the Rust `light_turn_on` already takes any non-zero level (`crates/doom-sim/src/movers.rs:958-969`). 104 (p_lights.c:236-264) gives each tagged sector, **in sector index order**, the darkest light among itself and its neighbours, written at once, so adjacent tagged sectors darken in one direction only. (run) Item `LIGHT13`: the 13 line took a sector from 96 to 255; the 104 line, on three adjacent sectors in index order, took 200 to 160 and 160 to 96 and left 96; fault `lights104` (`<` made `>`, p_lights.c:258) differs at capture 41. Quirk **Q-p_lights-249** (new). A light thinker in the sector overwrites the level at its next change (inferred from p_lights.c:155-171).

### 4.7 The gun line (24)

(read) A player's hitscan reaching a 24 line raises the tagged floors and changes the switch **whatever `EV_DoFloor` returned**, so the first hit uses the line up even when every tagged sector was busy (p_spec.c:982-986). Only a player triggers it (p_spec.c:966-978), and it fires for a one-sided or two-sided line before the trace's two-sided test (p_map.c:919-923; Q-p_spec-966). Linuxdoom has no missile activation: `P_ShootSpecialLine` has one caller (p_map.c:920; grep). (run) Item `GUN24`: the pistol shot took effect at tic 24 and raised the floor from −64, cleared the line and changed the switch; fault `gun24` (no switch change) differs at capture 25. A monster's shot at a special line was not run.

### 4.8 The -1 line

(read) `maplinedef_t.special` and `line_t.special` are `short` (doomdata.h:89; r_defs.h:191), so 65535 is -1. It is not a scroller (p_spec.c:1336-1347), crossing and shooting find no case (p_spec.c:520-534, 539-949, 966-999), and it still enters `spechit` when two-sided (p_map.c:240-244), makes a monster's failed move "use" it in vain (p_enemy.c:310-324) and **swallows a player's use**: `PTR_UseTraverse` stops at any special line (p_map.c:1113-1122), and `P_UseSpecialLine` used from the front finds no case and returns true (p_switch.c:323-652), so no `sfx_noway` plays and a switch behind it is not reached. (run) Item `MINUS1`: two uses through the line were swallowed with no `sfx_noway`, and the switch behind it worked only once the player stood past the line (the door opened at tic 60); fault `minus1` (the trace's test made `special <= 0`, p_map.c:1099) differs at capture 30. Shooting the line and its place in a monster's `spechit` were not run. The same as a two-sided 48 without the scroll (Q-p_map-240a, Q-p_map-1113). Quirk: Q-p_map-1113 split, **Q-p_map-1113b** (new) for this line. (census) The line is on E2M7, which today is refused at load by a geometry rule before its specials are examined ([§6.2](#62-refused-today)).

### 4.9 Sector specials 4 and 5

(read) Both are admitted and reproduced in Rust (`crates/doom-sim/src/sector_thinkers.rs:385-411, 526-544`): 4 spawns a strobe (one draw, p_lights.c:203-206) and keeps the special (p_spec.c:1293-1297); a player on the floor (p_spec.c:1016-1017) takes 20 every 32 tics, and with the suit draws `P_Random() < 5` every tic (p_spec.c:1036-1046; Q-p_spec-1040b). 5 deals 10 every 32 tics without the suit and no draw (p_spec.c:1022-1027). They were compared with the genuine engine only in bespoke M3h7 scenarios (`tools/reference/m3h7_cases.py:113-115, 124`; read): no whole-engine item places either (`tools/reference/m4a_wad.py` uses 7, 8, 11 and 16, and a grep of the other WAD tools finds neither; read). (run) Item `SECT45`, the first whole-engine item with these specials: without the suit, the player took 10 in a 5 basin at tics 32, 64, 96 and 128 and 20 in a 4 basin at 160, 192 and 224, and the 4 sector's light strobed between 192 and 0; fault `slime5` (5 damage, p_spec.c:1026) differs at capture 33. The suit's draw is still compared only in the bespoke case.

### 4.10 Quirks of §4

New rows: Q-p_ceilng-154, Q-p_ceilng-190, Q-p_map-1298-2, Q-p_map-1307-2, Q-p_floor-139, Q-p_floor-295, Q-p_floor-368, Q-p_floor-374, Q-p_floor-385, Q-p_floor-411, Q-p_floor-422, Q-p_plats-197, Q-p_plats-284, Q-p_doors-177, Q-p_lights-249, Q-p_map-1113b (split from Q-p_map-1113), Q-p_switch-189 (the 16 button slots, [§1.3](#13-what-todays-wire-29-load-does-with-each-map) and [§7](#7-static-limits)). Edited: Q-p_doors-416 (the ceiling alias), Q-p_floor-242b (also reached through Q-p_floor-411). Existing rows now reachable: Q-p_ceilng-251, Q-p_map-1298a, Q-p_map-1307, Q-p_map-1296, Q-p_map-1332, Q-p_map-1268, Q-p_map-67 (E2 has 47 teleport lines), Q-p_floor-73, Q-p_floor-113, Q-p_floor-242b, Q-p_plats-185, Q-p_plats-298, Q-p_spec-297, Q-p_spec-329, Q-p_spec-440, Q-p_spec-503b, Q-p_spec-543, Q-p_spec-966, Q-p_spec-1040b, Q-p_switch-224b, Q-p_switch-228.

## 5. The episode

### 5.1 Starting a game on episode 2

(read) The menu's episode list has four entries in retail and three otherwise (m_menu.c:1879-1889); a choice becomes `G_DeferedInitNew(skill, episode, 1)` (m_menu.c:907-917), and `G_DoNewGame` clears the parameters and calls `G_InitNew` (g_game.c:1345-1358). `G_InitNew` clamps the episode (at most 4 in retail, 1 in shareware, 3 otherwise; g_game.c:1386-1403), marks every player for a pistol start (g_game.c:1440-1441), stores `gameepisode` and sets the sky by episode, **`SKY2` for episode 2** (g_game.c:1464-1479), then `G_DoLoadLevel` (g_game.c:1481). `P_SetupLevel` builds `E2M1` (p_setup.c:636-644). Nothing else depends on the episode before the first tic. `-episode 2` and `-warp 2 1` reach the same call (d_main.c:974-980, 997-1008, 1161-1164); `-warp 2` with no map reads `argv[argc]` (d_main.c:998-1005; quirk **Q-d_main-998**, new).

A demo names the episode in its header byte 2 (g_game.c:1596-1598). (census) The IWAD's `DEMO2` is version 109 on E2M2, which this source refuses (g_game.c:1589-1594; Q-g_game-1589a): synthetic items need our own version-110 demos.

### 5.2 The level chain, the secret exit and the return

(read) `G_DoCompleted` (g_game.c:1022-1140): map 8 goes to `ga_victory` with no intermission (g_game.c:1033-1038); leaving map 9 sets `didsecret` (g_game.c:1039-1042); the next map is 9 after a secret exit, `gamemap + 1` after a normal one, and **E2M6 after E2M9** (`next = 5`, g_game.c:1097-1099). `G_SecretExitLevel` works on every Doom 1 map (g_game.c:1009-1018). `gameepisode` never changes along the chain.

| From | Exit | To | Par (s) |
| --- | --- | --- | ---: |
| E2M1-E2M7 | normal | the next map | 90, 90, 90, 120, 90, 360, 240 |
| any but E2M8 | secret | E2M9 | that map's |
| E2M9 | normal | **E2M6** | 170 |
| E2M8 | any | the finale, no intermission | (30, never used) |

Pars are `pars[2]` (g_game.c:978-984). (census) The exits: one 11 switch on each of E2M1-E2M7, one W1 52 on E2M9, one S1 51 secret exit on E2M5, and **no exit line on E2M8**, whose only way out is the boss. W1 124 is on no map. A secret exit on another map (none in the IWAD) would skip to E2M9 and return to E2M6 (inferred).

### 5.3 The boss death on E2M8

(read) `S_CYBER_DIE10` calls `A_BossDeath` (info.c:836). On episode 2 it returns unless `gamemap == 8` and the type is the Cyberdemon (p_enemy.c:1637-1643), then unless a player has health above 0 (p_enemy.c:1682-1688), then if another Cyberdemon has health above 0 (p_enemy.c:1692-1705); otherwise it falls out of the episode switch to **`G_ExitLevel()`** (p_enemy.c:1755): no tag-666 floor. The function has no retail or registered branch.

What a player sees (inferred, and in `BOSSE2M8`'s frames): the death scream at full volume (p_enemy.c:1561-1566), the fall, and 107 to 110 tics after the killing blow the melt to the finale text, with no statistics screen. Consequences (inferred): the exit is set inside `P_RunThinkers`, the rest of the tic runs, and the next `G_Ticker` goes straight to the finale (g_game.c:1033-1038; Q-g_game-1033a). A Cyberdemon dying on another map, or a Baron dying on E2M8, does nothing. A player dead when DIE10 is entered gets no exit ever: the state has tics -1 and is never re-entered, so the reborn reloads E2M8 with the boss alive (the E2M8 form of Q-p_enemy-1682). The test reads `players[i].health`, so a player killed later in the same tic still leaves with a victory (inferred). With Nightmare or `-respawn` a respawned Cyberdemon blocks a later exit (Q-p_enemy-1692; not run). (run) Item `BOSSE2M8` (rendered): the Cyberdemon, telefragged at tic 24, entered `S_CYBER_DIE10` at tic 132, 108 tics later; `gameaction` became `ga_completed` that tic and the finale began on tic 133, with no intermission. Items `BOSSE2M7` (a Cyberdemon dying on E2M7) and `BARONM8` (a Baron dying on E2M8): `gameaction` stays 0. Item `BOSSDEAD`: the player died on a damage floor at tic 128 and DIE10 at tic 229 gave no exit. Planted faults `bossmap` (the Baron's type, p_enemy.c:1641), `bossany` and `bossalive` differ at captures 133 (71 in `BARONM8`), 133 and 230. The same-tic death of the player was not run.

(read) The Rust boss death knows map 8 and the Baron only and lowers a floor (`crates/doom-sim/src/boss.rs:31, 63, 70, 105`); the simulation reads a map number and no episode.

### 5.4 The intermission

(read) For `epsd == 1` the background is `WIMAP1` (wi_stuff.c:1548-1557), the names `WILV10`-`WILV18` (wi_stuff.c:1587-1591), the node table `lnodes[1]` (wi_stuff.c:192-203) and the par is drawn (wi_stuff.c:1462-1466). Timing, buttons and sounds are Episode 1's.

**The animations.** Episode 2's nine entries are all `ANIM_LEVEL` (wi_stuff.c:240-251). `WI_initAnimatedBack` draws `M_Random` only for `ANIM_ALWAYS` and `ANIM_RANDOM` (wi_stuff.c:522-527), so an Episode 2 intermission makes **no** animation draws, against Episode 1's 20. In `WI_updateAnimatedBack` an `ANIM_LEVEL` entry advances only when `wbs->next` is its level, and entry 7 is held off during the tally (wi_stuff.c:566-575); an entry that does not match never re-arms its `nexttic`. Entry 8 borrows entry 4's picture and loads no lump of its own ("MONDO HACK", wi_stuff.c:1609-1620). None of it is drawn (Q-wi_stuff-588). Quirk **Q-wi_stuff-568** (new); Q-wi_stuff-588 is edited ("draws M_Random" is Episode 1's case).

**"You are here."** Leaving E2M9, `last` becomes `next - 1` (wi_stuff.c:790): splats on E2M1-E2M5, a splat on node 8, the pointer on E2M6. `WI_drawOnLnode` is passed `&splat`, one pointer, and tries `c[1]` when `c[0]` does not fit (wi_stuff.c:455-499, 794, 798): a read past the variable (quirk **Q-wi_stuff-469**, new); the Rust drawer refuses that case (`crates/doom-render/src/wi_stuff.rs:319-343`).

What the logic does (inferred from the lines above): at `bcnt` 1 the entry whose level is `next` takes frame 0 and re-arms every 11 tics; the others never fire again in that screen. Entering E2M9, entry 8 runs during the tally and entry 7 waits; in "you are here" both run, and entry 7 steps through its three frames 11 tics apart and stays on the last. Leaving E2M8 never reaches the intermission, so entry 6 runs only after E2M7. The port's rule that every `nexttic` is 1 to 11 tics ahead (`crates/doom-game/src/session/intermission.rs:444-450`) would refuse these states. (run) Item `CHAIN2` (E2M1 to E2M2, rendered): no intermission `M_Random` draw; at its last capture entry 0 had `ctr` 0 and `nexttic` 62, and the eight others `ctr` −1 with `nexttic` 7, never re-armed. Item `SECRET2` (E2M5's secret exit to E2M9, back to E2M6, on to E2M7, rendered): entering E2M9, entry 7 reached `ctr` 2 and entry 8 `ctr` 0 while the others kept a stale `nexttic` 9; the three intermissions had (last, next, par) (4, 8, 3,150 tics), (8, 5, 5,950) with `didsecret` set, and (5, 6, 12,600). Planted faults `animdraw` and `epsd` differ at line 154 of `CHAIN2`'s session stream, `hack7` at line 155 and `pars` at line 1,344 of `SECRET2`'s, and `e2next` (E2M9 returns to E2M4) at its capture 286.

`WI_loadData` caches 59 names for Episode 2 (79 for Episode 1), each a fatal stop if missing (inferred count from wi_stuff.c:1548-1704).

### 5.5 The sky

(read) `G_InitNew` picks `SKY2` for episode 2 (g_game.c:1470-1471). But `G_DoLoadLevel`, on every load, runs the Doom II sky block when `gamemode == commercial || gamemode == pack_tnt || gamemode == pack_plut` (g_game.c:458-468). `pack_plut` is a `GameMission_t` constant of value 3 (doomdef.h:51-57), and `retail` is the `GameMode_t` of value 3 (doomdef.h:38-47), so **in retail the block runs**: `SKY3`, then `SKY1` for `gamemap < 12` (g_game.c:462-464), on every new game, map change, reborn and loaded game (inferred for the reborn and the load). So in retail Episode 2 shows `SKY1`, the Episode 1 sky; registered shows `SKY2`. (run) Items `E2START` (registered) and `E2STARTR` (retail), the same start on E2M1 (both rendered): `skytexture` was 7, `SKY2`, in registered and 6, `SKY1`, in retail; the frames differ and the state dumps do not, because the sky is not in a dump. Planted faults `sky2` (g_game.c:1471 names `SKY1`) and `plut` (the `pack_plut` test removed, which brings `SKY2` back in retail) differ at line 6 of the E2 stream; `SECRET2`'s E2M5, E2M9, E2M6 and E2M7 show `SKY2` in registered at every load. Retail also needs `SKY3` and `SKY1` to exist at every load (r_data.c:718-729); the Rust load looks up `SKY1` only (`crates/doom-render/src/r_data.rs:458`; read), so a retail WAD without `SKY3` would load in the port where the original stops; a Phase 2 item. The owner's IWAD is retail under ruling U4's probe (`crates/doom-game/src/session/mod.rs:197-212`), so `SKY1` is the sky the port owes by default. M5A §1.5 says `G_DoLoadLevel` leaves a Doom 1 sky alone; that holds for registered only. Quirk **Q-g_game-458** (new). The Rust renderer refuses any episode but 1 (`crates/doom-render/src/lib.rs:323-330`).

### 5.6 The finale

(read) `F_StartFinale` (f_finale.c:96-191) for episode 2 in every Doom 1 mode: music `D_VICTOR`, flat `SFLR6_1`, text `E2TEXT` (f_finale.c:122-124). `E2TEXT` is 466 characters (counted from d_englsh.h:377-395 for this note), so the art screen begins when `finalecount > 466*3 + 250` (f_finale.c:241): on finale tic 1,649 against Episode 1's 1,571. The art screen is **`VICTORY2` in every mode** (f_finale.c:722-725): Episode 2 has no counterpart of the registered `HELP2` stop (Q-f_finale-714a). The art stays for ever (Q-f_finale-207a). Whether every line of `E2TEXT` fits with the font (Q-f_finale-321a) is not settled by reading. (run) Item `BOSSE2M8`: the finale's flat was `SFLR6_1`, its music `D_VICTOR`, and stage 1 began at session tic 1,781, finale tic 1,649; planted fault `e1text` (Episode 1's text) differs at line 278 of the session stream. The frames of the crawl are pinned; whether a line breaks the crawl with the original font was not examined in this phase (our font is the M5b one).

### 5.7 Music

(read) `S_Start` picks `mus_e1m1 + (gameepisode-1)*9 + gamemap-1` (s_sound.c:235-236): `D_E2M1` to `D_E2M9` (sounds.c:49-57). (run) The E2 stream's `MU` rows name `D_E2M1` to `D_E2M9` at each load of the items, `D_INTER` at each intermission and `D_VICTOR` at the finale; planted fault `music` (`(gameepisode-1)*9` made 0) differs at line 5 of `E2START`'s E2 stream. The intermission and finale use `D_INTER` and `D_VICTOR` as in Episode 1. The port's music rule, ruling U10, refuses a session at launch when the first map's music lump is missing (COMPATIBILITY's session refusals; read), which for an Episode 2 start is `D_E2M1`; `crates/doom-sound/src/music.rs:43-50` names only `d_e1m{m}`.

### 5.8 Retail and registered

(read unless marked) Along Episode 2 the modes differ in:

1. **The sky**: retail `SKY1`, registered `SKY2` ([§5.5](#55-the-sky)).
2. **The switch list**: `P_InitSwitchList` takes the ten Episode 2 switch textures (`SW1BLUE` to `SW1WOOD`, p_switch.c:72-81) only in registered (p_switch.c:113-119). In retail a switch with one of them works but neither changes picture nor clicks (Q-p_switch-224a). (run, local: `tools/local/episode2_census.py`, its `W` rows) 51 switch lines on Episode 2's maps carry one of the ten episode 2 textures ([§1.5](#15-retail-and-registered)); the load probe's switch check (run, Rust), which looks only at the switch specials admitted today (`crates/doom-sim/src/mover_rules.rs:463`), refuses the 48 such lines it sees, with `MapScale(SwitchTexture)` (Q-p_switch-113a), and that is the first refusal of E2M2, E2M4, E2M5, E2M6 and E2M9 ([§1.3](#13-what-todays-wire-29-load-does-with-each-map)). In retail these switches give no click and no picture (read). (run) Items `SWBLUE` and `SWBLUER` (rendered), an S1 door switch textured `SW1BLUE`: in registered the texture became `SW2BLUE` with `sfx_swtchn`; in retail the door opened and the special was cleared, but the texture stayed and no switch sound played. Neither started a button timer, as an S1 switch never does (p_switch.c:211-212, 231). Planted fault `swmode` (p_switch.c:115 tests for retail) differs at capture 3 in both. The local `DEMO2` runs of [§1.5](#15-retail-and-registered) show the same difference on a real map. Existing Q-p_switch-113c, edited to cite the census and these items.
3. Nothing else: the menu offers episode 2 in both, the episode clamp, the intermission, the finale art, `A_BossDeath`, the pars and the music are the same (m_menu.c:1879-1889; g_game.c:1389-1403; wi_stuff.c:1550-1554; f_finale.c:722-725). The title loop and the help screens differ, outside a session.

### 5.9 Quirks of §5

New rows: Q-g_game-458, Q-g_game-1119 (`pars[4]` read past the table on retail episode 4, g_game.c:978-984, 1119; found on this path, not reached by Episode 2), Q-d_main-998, Q-wi_stuff-469, Q-wi_stuff-568, Q-st_stuff-615 (the Doom 1 `idmus` cheat accepts a digit 0 and stops the game, st_stuff.c:615-620; found while reading the music rule). Edited: Q-wi_stuff-588, Q-p_switch-113c. To widen when Phase 2 builds the episode (split by status then): Q-g_game-1033a and b, Q-g_game-1039 (E2M9 returns to E2M6), Q-p_enemy-1682 (on E2M8 the cost is the exit itself), Q-p_enemy-1692. Reached unchanged: Q-g_game-1589a, Q-f_finale-207a, Q-f_finale-314a (`E2TEXT` has no backtick; read), Q-f_finale-321a, Q-s_sound-773 (E2M8 is a map 8 for sound), Q-wi_stuff-749, Q-wi_stuff-1338.

## 6. What must be new

From a read of the Rust source at master `b62629e4`; nothing here was run in Rust except the load example of [§1.3](#13-what-todays-wire-29-load-does-with-each-map). Paths are under `crates/`.

### 6.1 Already there

- **Identity data** for the three monsters, the missiles and every new thing (`doom-sim/src/source_actors.rs`), and type-specific tests written from the C but unreached: the missile-range halving and cap (`doom-sim/src/monsters.rs:265-268`), the full-volume sight sound (`doom-sim/src/perception.rs:854`), radius immunity (`doom-sim/src/barrels.rs:501-509`), the Lost Soul's kept `MF_NOGRAVITY` at death (`doom-sim/src/combat.rs:1196-1210`), `MT_HEADSHOT`'s fast speed (`doom-sim/src/nightmare.rs:173-186`).
- **Shared machinery**: the player's missile launch, rocket only today (`doom-sim/src/projectiles.rs:678-688`), the cell switch, the key-or-skull lock test (`doom-sim/src/movers.rs:544-571`), `light_turn_on`, sector specials 4 and 5, gibs and dropped-item removal under a mover (`doom-sim/src/planes.rs:284-326`), the `MoverFamily` witness, the freed-read refusal (`doom-sim/src/lib.rs:336-341`).
- **Presentation**: the inverse colour map, the weapon sprite's colour-map order, the skull key boxes, the god face and the berserk tint in `doom-render`; key 6 in the input core.

### 6.2 Refused today

(run, local; [§1.3](#13-what-todays-wire-29-load-does-with-each-map)) Every Episode 2 map is refused at load on every skill (0 to 4), at a first refusal per map: `Pursuit(Specials)` on E2M1, E2M3 and E2M8 (`doom-sim/src/mover_rules.rs:534`); `MapScale(SwitchTexture)` on E2M2, E2M4, E2M5, E2M6 and E2M9 (Q-p_switch-113a); `MapScale(Geometry)` on E2M7. A first refusal hides later ones. Behind them (read):

| What | Where |
| --- | --- |
| the three monsters, the eight new pickups and 27 decoration types | `MapSpawnError::UnsupportedType`, `doom-sim/src/spawning.rs:584-598` |
| a radius above 32 (the Cyberdemon) | `doom-sim/src/lib.rs:1137-1142`, `doom-sim/src/lifecycle.rs:622-628` |
| `MT_HEADSHOT` and a monster's `MT_ROCKET` | `doom-sim/src/projectiles.rs:611-622` |
| `A_HeadAttack`, `A_SkullAttack`, `A_CyberAttack`, `A_Hoof`, `A_Metal`, `A_FirePlasma` | not in the dispatch list, `doom-sim/src/actions.rs:20-52` |
| weapon 5 (plasma) | `doom-sim/src/player_pistol.rs:240-252` |
| invulnerability and strength above 0 | `doom-sim/src/episode1.rs:361-375` |
| a held skull key in a `DSIM` state | the reader's rule, documented at `doom-sim/src/diagnostic.rs:2184-2190` |
| 23 line specials | `doom-sim/src/mover_rules.rs:534` |
| a demo whose episode byte is not 1 | `doom-sim/src/demo.rs:264-270` (the header must equal `DEMO_HEADER`, episode 1, outside the map, skill and parameter bytes) |
| an episode other than 1 | the session (`doom-game/src/session/mod.rs:312-319` loads `E1M{n}`), the renderer's sky (`doom-render/src/lib.rs:323-330`), the intermission drawer (`doom-render/src/wi_stuff.rs:191-196`), the finale (`doom-game/src/session/finale.rs:31-36`), the music names (`doom-sound/src/music.rs:43-50`) |

### 6.3 New saved state

| What | Why | Today |
| --- | --- | --- |
| the episode number | boss rule, music, intermission, finale, sky | the simulation has a map number only (`doom-sim/src/boss.rs:63`); `DSES` requires `epsd == 0` (`doom-game/src/session/state_v2.rs:726`) |
| `MF_SKULLFLY`, `MF_INFLOAT` and floating heights | the charge and floating | absent (`doom-sim/src/pursuit.rs:203-215` sets `z = floor` on every move) |
| powers: invulnerability (0-1050), strength (unbounded) | §3.4, §3.5 | refused above 0 |
| skull keys held | §3.3 | refused |
| ceiling thinkers with crush, stasis, old direction, tag; 30 slots | §4.1 | no ceiling thinker (`doom-sim/src/movers.rs:974-988`) |
| plats: in stasis, old status, tag; perpetual and raise-and-change types | §4.4 | two types (`doom-sim/src/movers.rs:97-103`) |
| door type close; floor types of §4.5 | §4.3, §4.5 | absent (`doom-sim/src/movers.rs:50-62, 123-136`) |
| texture heights (numbers only) | 30 | none in the simulation (inferred: no reader found) |
| nine intermission animations with `ANIM_LEVEL` counters | §5.4 | ten `ANIM_ALWAYS` entries (`doom-game/src/session/intermission.rs:31-36, 186-212`) |

### 6.4 New random draws, sounds and pictures

**Draws:** the bite and the slam damage; the plasma flash frame; the perpetual plat's direction; crush blood (one spawn draw and four momentum draws, two per axis, in an order the C leaves open, Q-p_map-1307); the slam's nested chase (§2.3 step 5). **Removed draws:** the intermission's animation draws on Episode 2. **Sounds:** `sfx_cacsit`, `sfx_cacdth`, `sfx_sklatk`, `sfx_cybsit` and `sfx_cybdth` (no origin), `sfx_hoof`, `sfx_metal`, `sfx_plasma`, `sfx_firxpl`, crusher and plat sounds, `sfx_dorcls` for close doors. **Pictures:** `SKY1` or `SKY2` by mode, `WIMAP1` and its names, `SFLR6_1`, the `E2TEXT` crawl and `VICTORY2`; the new sprites; the inverse colour map in play.

### 6.5 New behaviour

The charge (eleven sites), floating (three), the Lost Soul's removal and its readers; the Cyberdemon's radius (a MAXRADIUS rule or a witness for Q-p_map-420); `A_BossDeath` for episode 2 and `G_ExitLevel` from a thinker; the plasma rifle, berserk, invulnerability in `P_DamageMobj` and the player's colour map; thing 23's self-removal; hanging things; the crushers and the crush branch of `PIT_ChangeSector`; the new plat, door, floor and light types with their triggers; the -1 line; the episode in the session, the sky by mode, the intermission tables, the finale and the music names.

### 6.6 Formats

Each saved form that names Episode 1 in a rule needs a new version (inferred from the rules cited above; which wire carries what is for the decisions):

| Form | The Episode 1 rule |
| --- | --- |
| `DSIM` | no power above 0 and no skull key held (`doom-sim/src/episode1.rs:361-375`; the reader's rule at `diagnostic.rs:2184-2190`); no field for a floater, a charge, a ceiling or the new plat, door and floor types |
| `DSES` | `epsd == 0` (`doom-game/src/session/state_v2.rs:726`); ten `ANIM_ALWAYS` animations, each `nexttic` 1 to 11 tics ahead (`intermission.rs:444-450`) |
| the sound chain | music names `d_e1m{m}` only (`doom-sound/src/music.rs:43-50`) |
| the demo reader and writer | header byte 2 must be 1 (`doom-sim/src/demo.rs:264-270`) |

The demo **file** format is the original's and does not change.

## 7. Static limits

(read) linuxdoom-1.10 has fixed tables with three kinds of end: a stop (`I_Error`), a silent drop, or a write past the table. (run, local) Each was counted in the genuine engine with a counters-only build, a scratch patch of the genuine C that is not committed ([§11](#11-what-was-run-and-what-was-not)) (exact-once additions that read state and write high-water marks; its `DEMO2` dumps are byte-identical to the strict build's) over 244 runs: the four IWAD demos, the 60 committed Episode 1 scripts, and for every map of both episodes on skills 3 and 4 an idle run, a spin, a blind walk and a walk with the god cheat; 208 runs and 572,753 tics on the 64-bit build, 36 on the 32-bit build for the zone and the save buffer. **These are the nearest approaches these runs found, not maxima of the maps**, and Episode 2 is explored less: it has one demo and no authored script yet, and no run reached an exit.

**No limit was exceeded in any run.** Nearer in Episode 2 than in Episode 1:

| Limit | Value | Episode 1 nearest | Episode 2 nearest | Past it |
| --- | ---: | ---: | ---: | --- |
| Zone bytes held by a level after `P_SetupLevel` (32-bit) | 6,291,456 | 366,352 (E1M6) | 402,440 (E2M7) | `Z_Malloc` stops, z_zone.c:220 |
| Zone bytes not purgeable, peak (32-bit) | 6,291,456 | 1,636,012 | 1,667,532 (E2M7) | the same |
| Vertices; linedefs; sidedefs (map data) | 16-bit fields | 1,207; 1,352; 1,727 (E1M6) | 1,626; 1,764; 2,252 (E2M7) | the format's range |
| Sectors; segs; subsectors (map data) | 16-bit fields | 250; 1,862; 606 (E1M6) | 323; 2,438; 818 (E2M7) | the format's range |
| Scrolling lines against `MAXLINEANIMS` | 64 | 8 (E1M1) | 12 (E2M3) | unchecked write, p_spec.c:1336-1347 |
| Sectors a plat line can start, against `MAXPLATS` (an upper bound) | 30 | 9 (E1M3) | 15 (E2M2) | `I_Error`, p_plats.c:298 |
| Sectors a ceiling line can start, against `MAXCEILINGS` (an upper bound) | 30 | 0 | 5 (E2M2) | the 31st is dropped silently, p_ceilng.c:251-263 |
| Reusable switch lines against `MAXBUTTONS` (an upper bound: a slot is held 35 tics) | 16 | 10 (E1M7) | **34 (E2M5)** | `I_Error`, p_switch.c:189 |
| Lines of one sector; two-sided lines of one sector | none; 20 in `P_FindNextHighestFloor` | 93; 38 | 374; 117 (E2M2) | the search stops at 20, p_spec.c:355-360 |
| REJECT bytes | none | 7,813 (E1M6) | 13,042 (E2M7) | - |

Not nearer in Episode 2 in these runs (Episode 1, Episode 2, limit): visplanes 53, 39, 128 (`I_Error`, r_plane.c:245); drawsegs 119, 68, 256 (dropped, r_segs.c:386); vissprites 103, 76, 128 (dropped, r_things.c:330); openings 2,402, 1,650, 20,480; solid segs 13, 13, 32 (unchecked, r_bsp.c:124); intercepts in one traversal 71, 35, 128 (unchecked, p_maputl.c:603); `spechit` 4, 3, 8 (unchecked, p_map.c:242); active plats 3, 1, 30; buttons in use 1, 1, 16; the save buffer on the 32-bit layout 102,318, 81,942, 180,224 bytes (tested only after writing, g_game.c:1309); map extent and the BLOCKMAP's size. Active ceilings: none started in any run, because no walk crossed a crusher line. The dynamic counts for Episode 2 will be taken again from the authored scripts of Phase 2 ([§8.2](#82-phase-2-evidence)).

## 8. Evidence plan

### 8.1 The genuine side, built in this phase

| File | What |
| --- | --- |
| `tools/reference/e2_build.py`, `e2_session.c` | The Episode 2 runner: the M6b runner's genuine files, adapters, stubs and flags (`m6b_build.py`, imported read-only), with a generated driver made of the M6b driver, four exact-once patches and `e2_session.c`, which writes the Episode 2 stream: a row at each change of game state, episode, map, sky texture or sky flat, and a row for each music lump looked up (a wrap of `I_RegisterSong` that records and then calls the genuine function). Contract: `tests/reference/e2_runner_contract.json`. |
| `tools/reference/e2_wad.py` | Twelve generated IWADs of our own rooms in Episode 2 map slots, a PWAD with the Episode 2 intermission, finale and music names (our own pictures and placeholder lumps; a `SKY2` drawn from our own patch so that a frame shows which sky the engine chose) and 55 version-110 demos. Nothing comes from any IWAD. The files are generated, not committed: `tests/reference/e2_inputs.txt` holds the digest of each of the 68, and `--check` regenerates them and compares byte for byte. |
| `tools/reference/e2_goldens.py` | Runs every item in the strict, overflow and address builds (dumps and streams must be identical), 9 items also rendered at screen size 10, the 62 planted-fault variants, an observer build and two scrub builds for the freed read, and 2 self-tests; writes or `--check`s the goldens. |

**Items** (55; every one in the three builds, `R` also rendered, `O` also in the observer and scrub builds). The facts each showed are in [§2](#2-the-monsters-episode-2-adds) to [§5](#5-the-episode), labelled (run), and one line per item in `tests/reference/e2_results.json`.

| Family | Items | What they pin |
| --- | --- | --- |
| Start and sky | `E2START` (R), `E2STARTR` (R) | a demo header on episode 2; the map, music and sky in registered and in retail |
| Lost Soul | `SKULLPL`, `SKULLSHT`, `SKULLWAL`, `SKULLPK`, `SKULLFLR`, `SKULLCEI`, `SKULLDIE`, `SKULLFRE` (O) | the slam and its nested chase, a hit in flight, the wall stop, a pickup slammed, the floor bounce and the ceiling slide, the removal at death, a stale pointer read after the free |
| Cacodemon | `CACOATK`, `CACOBITE`, `CACOFLR` | the fast ball on Nightmare, the bite, a floater at rest on its floor |
| Cyberdemon and the boss death | `CYBATK`, `CYBRANGE`, `BOSSE2M8` (R), `BOSSE2M7`, `BARONM8`, `BOSSDEAD` | blast immunity and the sounds, the range cap; the exit and finale from E2M8 and the three cases that give no exit |
| Plasma rifle and cells | `PLASFIRE`, `PLASOUT`, `PLASKEY`, `CELLS2`, `CELLS4`, `CELLS0` | the refire and flash, `P_CheckAmmo`'s order, the weapon keys, the cell amounts on skills 2, 4 and 0 |
| Keys, powers and decorations | `KEYSKULL`, `KEYBOTH` (R), `INVUL` (R), `BERSERK`, `HANGING`, `HANGDOOR`, `DEADSOUL` | a skull at a lock, the key box, invulnerability and its blink, berserk, a hanging body that blocks and one pushed down by a door, thing 23 |
| Line and sector specials | `MINUS1`, `CLOSE3`, `CLOSE75`, `SW29`, `PLAT10`, `PLAT14`, `PERP87`, `LOWER19`, `RAISE30`, `LAC37`, `RAISE58`, `CRUSH73`, `CRUSH77`, `STOP74`, `CRUSH56`, `LIGHT13`, `GUN24`, `SECT45`, `DRCRUSH` | one or more items for each special family of [§4](#4-the-line-and-sector-specials-not-admitted-today), and a door use on a crusher |
| The episode | `CHAIN2` (R), `SECRET2` (R), `SWBLUE` (R), `SWBLUER` (R) | E2M1 to E2M2 with its intermission; the secret route E2M5, E2M9, E2M6, E2M7; an episode 2 switch in each mode |

**Planted faults.** 62 variants, each one exact-once replacement of the original text compiled into a strict build (the old and new text of each are in `e2_results.json`); 66 `V` rows in `tests/reference/e2_genuine.txt` give the item and the first place where the variant's run differs: a capture, a line of the session or E2 stream, or a frame row. The faults quoted in sections 2 to 5 are among them.

**Adapters and declared stops: none new.** The overflow and address builds ran all 55 items with dumps and streams identical to the strict build and no sanitizer report; the M6b adapters are inherited unchanged. The M6a-declared address report at st_stuff.c:1292 needs the fist or the chainsaw ready at a later load, which neither `CHAIN2` nor `SECRET2` has, and both run whole in the address build. The driver's own additions (the Episode 2 stream and the music wrap) record and change nothing. The address runs use `detect_leaks=0`: leak detection is disabled, which is not LeakSanitizer coverage.

**Goldens** (`tests/reference/`): `e2_genuine.txt` (per item the mode, skill, episode, map, tics and the digests of the dump set and of the session, sound, M6b and E2 streams and of the frames; the `V` rows; the `O` rows of the freed-read observer; the `S` rows of the self-tests, which change one `P_Random` draw and one pixel and are caught at capture 21 and frame row 5), `e2_results.json` (the builds, the variants, the observed facts quoted in this note), `e2_inputs.txt` and `e2_runner_contract.json`.

**Left out, and what it waits on.** The Cyberdemon's overlap at its edge (the fault would be in p_local.h, which the variant build does not recompile); a Lost Soul under Nightmare respawn (it leaves no corpse); the locks 27, 28, 32 and 33; running the rifle out of cells; damage of 1000 or more; crusher blood crossing a line; a monster's shot at a 46 line; shooting the -1 line and the line in a monster's `spechit`; the `MAXINT` case of 30 (undefined in C for a floor above 0: it needs a declared adapter or a refusal, which waits on K6); floor 37's search bound (Q-p_floor-411: no item pins it in this phase and `LAC37` does not reach it; it waits on pull request 2, where the item is built before the special is admitted). **State digests** over the new wires' schemas are not built: their shape waits on K2; the dumps they will be projected from are pinned now by digest, so Phase 2 adds encoders and no new genuine run.

**CI.** One step in CI's existing "M6a genuine session" job runs `e2_wad.py --check`, `e2_build.py --check` and `e2_goldens.py --work DIR --check --selftest`. Wall time on this 12-core machine, binaries built and run on ext4: 104 s and 121 s, with other agents' jobs running (load average about 1.5 before each run), and 1 min 43.8 s in the independent reviewer's run (load average about 0.4 to 1.2). None is a performance measurement in the sense of AGENTS, which asks for an idle machine; they are figures for the CI job's budget only. On the GitHub runner the step took 39 s (05:33:56 to 05:34:35 UTC on 2026-11-30, step 16 of the "M6a genuine session" job of run 46359288058, read from the job's step timestamps on 2026-11-29).

### 8.2 Phase 2 evidence

1. **Synthetic items against the genuine engine, in CI.** The items of §8.1 through an independent `DSIM` encoder for each new wire, state for state; the session, sound and frame streams as they are; each planted fault as a Rust test that a port behaving like the variant is caught at the recorded place. The state digests are not built now: their shape depends on K2 (which wire carries what).
2. **Scripted runs of the nine maps, local only.** Recordings in the manner of the Episode 1 scripts (`tests/reference/e1m*_scripts`): for each of E2M1 to E2M9 an idle run, a walk to the exit and a fight, on skill 3, with our own commands and no IWAD data in the files; then the routes that matter to the episode: the secret exit of E2M5 to E2M9 and back to E2M6, each crusher, perpetual lift and stop line of E2M2 and E2M4, the skull-key doors of E2M6 and E2M9, an invulnerability and a berserk pickup, the Cyberdemon on E2M8 killed (the finale) and E2M8 with the player dead when the boss dies. About 45 recordings. Each is then replayed on skills 0 to 4, with `-fast`, `-respawn` and inserted pauses, as wire 29's 61 were, **in both game modes** (K4). Counts and digests only.
3. **The IWAD's `DEMO2`** (E2M2, skill 3), with its version byte patched in scratch as decision I5 did for `DEMO1`, in both modes, at the simulation level and as a session.
4. **The real-map replay tool** is one new local tool, `tools/local/episode_real.py`, named for no milestone and taking the episode as a parameter (`--episode`), so that Episodes 3 and 4 reuse it (the owner's added ruling of 2026-11-29; the file name is this note's choice). It reuses the kept genuine digests through `tools/local/wire29_genuine.py` itself, imported first as that module requires and **not copied or edited**: an edit would change its own source, which is in every kept entry's key, and so discard the entries. What Episode 2 needs differently (the projection reads `E1M{map}` at six places in the frozen tools, and the demo writer sets episode byte 1) goes into a new projection module that takes the episode from the session's `L` row; the module is loaded before a run and so enters the key by the audit hook, with no list kept by hand. The new tool passes the episode and the mode as key fields. **One fixed `--work` folder for the milestone**, `~/scratch/m7a/real`, used by every pull request of it, so the genuine side of a recording is run once. By the owner's ruling of 2026-11-29, every figure quoted in an evidence record comes from a `--no-cache` run at that record's final head; warm passes are for the work in between.
5. **The job cap trial.** On the first warm full pass the tool is run once with `--jobs 8`, alone on the machine, with the peak memory of the whole process tree measured and reported next to the same pass at 5. The committed cap stays 5 until the owner rules.
6. **Restore and continue**: save and restore during a charge, on the tic of a slam, between a Lost Soul's death and its removal, with a crusher parked by its stop line, with a perpetual lift stopped, during invulnerability's blink, and across the load into E2M9 and back.
7. **Fuzz targets** for every new reader (each new `DSIM` version, `DSES`, `DDSP`, `DSND` and the demo reader), seeded from the goldens, with a coverage-guided campaign and a sanitizer campaign each, and a planted leak that must fail.
8. **Mutation testing** of each pull request's diff with the cross-crate method now in CI; every survivor answered by a test or a written reason.
9. **An independent read** of each pull request's diff against the C by a fresh reviewer that has not seen this note's reasoning.
10. **The owner's hand tests on the Windows build** (K10): once the episode can be started, E2M1 from a new game to its exit; the secret route; E2M8 to the finale; one map in each game mode. The recordings are then replayed in the genuine engine tic for tic by the hand-test check.
11. **Pictures**, each made by a committed script from synthetic maps and our own graphics, next to the existing ones: a Cacodemon and a charging Lost Soul; the plasma rifle firing; a crusher; the inverse colour map; the Episode 2 intermission with its building picture; the finale's second picture.

## 9. Decisions for the owner

Each has the facts, the options with their cost, and one recommendation. Nothing in Phase 2 starts before the rulings. The prefix K is not a map name and was not used before.

### Rulings

The owner's rulings of 2026-11-29 (America/Los_Angeles).

| Decision | Ruling |
| --- | --- |
| K1 | M7a. |
| K2 | Option (a): the five pull requests as written. |
| K3 | Option (a): follow the source in both modes and keep the existing probe. The launch line must say plainly which mode is running and that retail shows the Episode 1 sky and unchanging switch pictures on Episode 2. |
| K4 | Option (a): registered is an evidence target beside retail. |
| K5 | Keep wire 29's rule: stop at the first read after the free. Wire 32 counts the freed reads on the real recordings and reports them. D50 stays open until the owner sees those counts. |
| K6 | Option (a): the table as written. |
| K7 | Option (a), follow, on one condition: wire 32 must include a genuine-engine item that shows a thing overlapping the Cyberdemon's edge, with a planted fault. If the variant build cannot recompile a header fault, it is extended so that it can. |
| K8 | Option (a) for all three load rules. |
| K9 | `doom-play --episode 2`, and option (i): the session ends at the finale. |
| K10 | Option (a): one hand test, in pull request 5. |
| K11 | Option (a): `DEMO2`'s version byte is patched in scratch. |
| K12 | Ceilings of 13,200, 9,000, 13,800 and 11,400 lines for pull requests 2 to 5. |
| Added | The real-map replay tool planned for wire 32 gets an episode-neutral name and takes the episode as a parameter, so that Episodes 3 and 4 reuse it. It is not named for M7a ([§8.2](#82-phase-2-evidence) item 4). |

The owner's rulings of 2026-11-30 (America/Los_Angeles), on three decisions that wire 30's first steps raised. They are numbered D1 to D3 as in the pull request's reports.

| Decision | Ruling |
| --- | --- |
| D1 | Ceilings are a real `SectorThinker::Ceiling` variant. No overlay beside the thinker store, no placeholder value and no wrapper that exists only for one. The rule is: no existing fixture, golden or frozen format is modified, and no existing test's assertions change. Adding the new variant to an existing exhaustive match arm in a test (`player_specials_tests.rs` and `movers_replay.rs`) is a compile-only change and is allowed; every such edit is listed in the pull request's report. If the variant changes the enum's size and the instruction-count gate then fails on old wires, the measured numbers and the options are reported before anything works around it. |
| D2 | Option (c). Special 30 (raise floor to shortest texture, p_floor.c:383-391) is followed when every switch-list bottom texture on the tagged sectors' two-sided lines has the same height as its pair, and refused with a typed witness otherwise. Two genuine synthetic items: equal heights with the switch pressed before the 30 fires, and unequal heights showing that the result depends on the switch. The quirk rows are added. Runtime sidedef textures in the state belong to the saving milestone ([roadmap](ROADMAP.md)); `DSIM` 46 is finalised without them. |
| D3 | Option (a). A genuine item for crusher blood crossing a line: a player crushed to death in a small crusher sector bounded by lift lines, which also covers damage outside the sector (Q-p_map-1298-2) and the crusher's bottom-step double hit (Q-p_floor-139) in the same room. Quirk row Q-p_map-1307-2 is corrected from what the genuine engine does. |

The owner's second rulings of 2026-11-30 (America/Los_Angeles), given after wire 30's steps 2 to 6. R is this note's prefix for them.

| Ruling | Text |
| --- | --- |
| R1 | Go ahead after the failed CI run on `f5bcab43` (the warnings-denied rustdoc step: a public doc comment linked a private item). The fix and steps 4 to 6 reach the pull request's branch in one push, and work continues only when that head's CI is green. |
| R2 | Compile-only edits, widening D1: adding the new variant to an existing exhaustive match arm is allowed in any existing file the compiler forces, `tests/support/m3h7.rs` and `fuzz/fuzz_targets/player_specials.rs` included. No assertion changes. Every such edit is listed. |
| R3 | The game mode, option (b): it becomes a simulation input in `DSIM` 46 before the format is finalised. `P_InitSwitchList` (p_switch.c:113-119) is followed exactly, including that retail falls through to the shareware switch list. Genuine items in both registered and retail modes for a switch line with an Episode 2 switch texture. D2's check uses the switch list of the actual mode. Every read of `gamemode` in the original's play code (`p_*.c` and `g_game.c`) is listed with what the simulation does for it; anything not handled is a typed refusal or a numbered decision, never a silent difference. The quirk rows are added, with the retail switch behaviour and what a player sees. |
| R4 | The four choices taken without a ruling in steps 4 to 6 (the 31st plat, D2's switch list, a 37 with no model, the load rule skipped for a sector moved only by the new floors) are written in this note as numbered decisions, each with its C citation, what the original does and why the choice was made, for the owner's sign-off at the final report. |
| R5 | The instruction-count gate: if it fails and it can be shown that no new work runs on old-wire paths, code is not reshaped to get under it; the work stops and the measured numbers and the evidence are reported. |
| R6 | Warnings-denied rustdoc is in the gate list of every step. |

The owner's third rulings of 2026-11-30 (America/Los_Angeles), given when steps 8 and 9 failed the instruction-count gate (`BVB1_wire24` +3.07%, `M4a_corpse_continuation` +3.45%).

| Ruling | Text |
| --- | --- |
| D7 | Option 1: the three planted-fault checks added with the K8 load-rule tests, written as `cfg!(test) && …` inside release code, become `#[cfg(test)]` statements. The principle, for this and later wires: test-only fault code must not be compiled into a release build where that can be avoided. Only those three sites used `cfg!(test) &&`; the other fault hooks call `planted(..)` directly, which already returns false outside tests. Every gate is re-run, and steps 8 and 9 with the switch-line load fix reach the pull request's branch only when all pass. |
| Measurement | One measurement, not committed: the two `planted` helpers marked `#[inline(always)]`, the instruction counts taken and all nine rows reported beside step 7's, then reverted, to learn whether the existing `planted(..)` call sites contribute to the drift on old wires. |
| Gate policy | The instruction-count gate's policy becomes a numbered decision in the final report, with data: what the baseline is and when it was set, each wire's measured drift, how much is placement and inlining and how much is new work, and the options (for example re-baselining when a wire merges, or measuring with one codegen unit) with what each would hide or cost. The gate and its threshold are not changed without a ruling. |
| History | From this ruling on every commit builds and passes its own tests, so that the history can be bisected. Existing commits are not rewritten. |
| Documents owed | The choices taken without a ruling (the four of R4 and the five since) as numbered decisions with C citations, the `gamemode` census table, and the quirk rows (D2, the corrected Q-p_map-1307-2, the retail switch behaviour, the inert flag bits). |

The owner's fourth rulings of 2026-12-01 (America/Los_Angeles), given on wire 30's final report, after the first CI run of the finished pull request failed in one job. They close decisions J1 to J23 below; each decision's "Sign-off" line carries its ruling.

| Ruling | Text |
| --- | --- |
| CI | The failed job ("Minimum Rust / 1.85.0", cancelled at its 20-minute limit while every other job passed) is not re-run. The job's limit in `.github/workflows/rust.yml` goes from 20 to 30 minutes. The job's test step is measured locally with 1.85.0 at `1ca0a062` and at the current head and both times go in the [record](validation/WIRE30.md#13-after-the-owners-rulings-of-2026-12-01), so that the share that is new tests is known. |
| Mutation | The 24 kills by an accepting row or a value row are approved: a mutant that makes a rule stricter or changes a value is killed by an input that must be accepted, or by the value. The rule is now **"a test in the direction that tells the mutant apart"** (it replaces "a rejecting case" for a survivor in `mover_rules.rs` or `diagnostic.rs`). The 11 equivalents and the 2 capacity mutants are accepted as recorded ([record §8](validation/WIRE30.md#8-mutation-testing)). |
| Sign-offs | J1 to J13, J16, J17 and J19 to J21 are signed as written, including J8 (a) and (b) and J9 (a) and (b). |
| J14 | Signed for this wire. Moving plats 20 and 22 to refuse at the read under the next wire (two lines and one genuine item) goes on wire 31's list ([§10](#10-step-plan-and-size)). |
| J15 | Signed as recorded, not aligned. The [roadmap](ROADMAP.md#load-rules-stricter-than-the-original) carries one list of every load rule that is stricter than the C (J8 (b), J10, J15 and the older ones that can be cited), each with its rule name and C citation, for the later work on other people's maps. |
| J18 | The doc comment is fixed now. |
| J22 | Option 3 is chosen in principle: measure with one codegen unit, keep the 3.0% threshold, no re-baselining per wire. It is **not done in this pull request**; it is its own pull request after this one merges. The gate, its baseline and its threshold are not changed here. *Later:* done on 2026-12-01 in that pull request (decision J22 below, "Done"). |
| J23 | The citation in `crates/doom-sim/src/use_lines.rs` is corrected now. It is a comment-only edit to an existing file and is listed with the compile-only edits ([record §10](validation/WIRE30.md#10-the-frozen-wires-the-compile-only-edits-and-the-instruction-counts)). |
| Fuzz | The campaigns ran at `a8aa44a3`, before the `DSIM` 46 reader was tightened. Both are run again on the final code (coverage-guided, then AddressSanitizer with leak detection, the same durations as before) and the record names the head they ran at and the results. |
| README | "Where it stands" is not changed: wire 30 makes nothing new playable. A number under "Parity evidence" is updated only if it is now out of date. |
| Quirk rows | Rows must exist for both retail behaviours a player will see: the switch list (p_switch.c:113-119) and the sky chosen by the pack test (g_game.c:458-468), each saying what a player sees. |
| Limits | No existing fixture, golden or frozen format is modified; wires 1 to 29 stay frozen; nothing derived from an IWAD is committed; the closing push changes no behaviour beyond what these rulings name. If the instruction-count gate fails and it can be shown that no new work runs on old-wire paths, code is not reshaped (ruling R5 stands). |

The owner's rulings of 2026-12-02 (America/Los_Angeles), given during pull request 3's mutation testing (wire 31) and on its second independent read. Q is this note's prefix for them (M, N, O and P already appear here with numbers: the map columns and older notes' N11, O10 and P6). They leave decisions L1 to L13 below pending.

| Ruling | Text |
| --- | --- |
| Q1 | The pull request's line ceiling goes from 9,000 to 11,000 (counted as before); the extra 2,000 lines are for tests that kill mutation survivors, and only for them (the interim cap of 7,500 lines on the tests step is lifted). Every real survivor gets a killing test that was re-run and caught it, or a specific reason it is equivalent; "the test that would kill it" is not accepted. If 11,000 is not enough, the work stops and reports the count; the table is not cut. |
| Q2 | Mutants in test-only fault hooks are a group of their own in the survivor table, each with proof that the hook is not in a release build. They are not real survivors and need no killing test. A hook that reaches a release build is a finding. |
| Q3 | The second read's finding 9: the `DSIM` 47 reader's event check must not accept a lowering state that does not belong to the ready weapon. It is tightened, with a rejecting row for another weapon's state, and mutation testing is run again on that diff. |
| Q4 | The second read's finding 11: `tools/reference/wire31_carry.py` gets a self-test, a planted fault in `CARRY` that its check catches, as the other wire 31 tools have. |
| Q5 | `CARRY` in retail: it is run in the genuine engine in retail as well as registered and the two are compared; where the level exit's `gamemode` reads make them differ, each mode has its own golden. |
| Q6 | The formatting commit `beee2ac9` and the cancelled CI run on `00991d4d` are noted. History is not rewritten; from now on every commit passes on its own. |

Unchanged by these rulings: one writer at a time; the gates pass before anything reaches the pull request's branch; the work branch is pushed after every commit; L1 to L13 wait for sign-off; the pull request stays a draft.

The owner's rulings of 2026-12-03 (America/Los_Angeles), given with the brief for pull request 4 (wire 32), after wire 31 merged.

| Ruling | Text |
| --- | --- |
| Sign-offs | L1 to L15 are signed as written; each decision's "Sign-off" line below carries it. |
| Names | Test modules, tools, golden files and evidence records that belong to one wire's evidence keep the wire number in their file names; the naming rule of AGENTS' "Comments and names" is for production types, functions, variants and modules. |
| Doom II | A telefrag that kills the player (refused today, decision L5) is reached on Doom II's last map; the [roadmap](ROADMAP.md#doom-ii) carries a line for it. |
| D50 | Stays open. Wire 32 counts every freed-read stop on the real recordings by kind, map and skill and reports the counts; playing on past a freed Lost Soul read is not built. |
| Real-map tool | One fixed `--work` folder for wire 32; the committed replay job cap stays 5. |
| History | Every commit passes format, Clippy and a build of what it touched on its own. |

The owner's rulings of 2026-12-03 (second) (America/Los_Angeles), given on the stop for the failed CI run of wire 32 and on the second independent read of its first steps.

| Ruling | Text |
| --- | --- |
| 1 | The two CI steps that put one test-name filter before `--` are fixed and the work goes on. From now on any CI step added or changed is run locally in its exact CI command form (the same toolchain selector, flags and environment) before it is pushed, and its command and exit code are logged. |
| 2 | The second read's should-fix 1: the float rule must not read a target where the C skips it (p_mobj.c:263-269); the port must not refuse a tic the original plays. Fixed, with a genuine item and a planted fault. |
| 3 | The second read's should-fix 2: a live Cacodemon pressed below its floor by a crusher is followed as the original does (p_map.c:543-552), not refused. A genuine item and a planted fault. |
| 4 | The eight behaviours of the second read's note 8 that have no planted fault of their own each get one, caught at its capture. |
| 5 | Y7's sentence that no item reaches a freed float target is wrong and is corrected. If the genuine engine can reach that state, the item is added; if it cannot, the note says why, with the C citation. |
| 6 | The first read's R1-3 (the COMPATIBILITY row, the TESTING commands, the moved quirk citations) is done in the documents step. |
| 7 | `821cacfb` passes every gate before it reaches the pull request's branch; the read that follows confirms no behaviour change under policies 1 to 31. |
| 8 | Y1 to Y8, and the Y decisions after them, wait for the owner's sign-off at the final report. |

Restated with these rulings: no tic the original plays in a defined way is refused; test-only fault code is not compiled into a release build; the real-map tool has an episode-neutral name, takes the episode as a parameter and reuses `wire29_genuine.py`'s kept genuine digests through shared code; every freed-read stop on the real recordings is counted by kind, map and skill, so a freed read carries a typed kind at its refusal; every production diff gets a fresh reader; evidence figures come from a fresh work folder at the final code.

**K1. The milestone's name.** Facts: the roadmap names milestones M*n* with a letter per part; M6a was Episode 1 as one session and M6b Nightmare and the pause. Options: (a) **M7a**, Episode 2, leaving M7b for Episode 3 and M7c for Episode 4; (b) M6c, as a third part of M6. **Recommendation: (a).** M6 was "Episode 1, complete"; a new episode is a new number, and its parts (the wires of K2) are named by wire, as wires 27 to 29 were. This note, the roadmap and the quirk rows say M7a; a different ruling is a rename of one file and a search.

**K2. How the work splits into wires and pull requests.** Facts: everything in [§6](#6-what-must-be-new) is in scope and nothing is cut. A wire is frozen when its pull request merges. No Episode 2 map loads until the specials, the things and the monsters are all in ([§1.3](#13-what-todays-wire-29-load-does-with-each-map)), so real maps can be compared only from the third wire on; until then each wire is proven on the synthetic items of §8.1. Estimates are hand-written added lines, counted as N11 counted them (`git diff --numstat` from the merge base, without `tests/reference` and `Cargo.lock`), inferred from the sizes of wires 23, 24 and 29.

| Pull request | Wire | What | Estimate |
| --- | --- | --- | ---: |
| 1 (this one) | none | the investigation, the census tool, the genuine items | measured, [§10](#10-step-plan-and-size) |
| 2 | 30 | **Lines and movers**: the 23 line specials (ceilings and crushing, the stop lines, close and switch doors, the new plats and floors with texture heights, lights, the gun line, the -1 line), the three load rules of K8, sector specials 4 and 5 in the whole-engine harness | 11,000 |
| 3 | 31 | **Things**: the plasma rifle and cells, skull keys in the state, berserk, invulnerability, the 27 decorations (hanging ones and thing 23 included), their sprites, messages and status bar | 7,500 |
| 4 | 32 | **Monsters**: the Cacodemon and floating, the Lost Soul's charge and removal (K5), the Cyberdemon with its radius (K7) and rockets, the episode number in the simulation and `A_BossDeath` for episode 2. The nine maps load; the scripts of §8.2 are authored and compared at the simulation level | 11,500 |
| 5 | session formats only | **The episode**: the session on episode 2 (the chain, the secret return, the intermission tables, the sky by mode, the finale, the music names), the demo reader and writer with the episode byte, `doom-play` (K9), the session-level real-map runs, `DEMO2`, the hand test, the pictures and the evidence record | 9,500 |

Options: (a) the five pull requests above, in that order, each with a ceiling of its estimate plus a fifth, the ceiling deciding which pull request an item lands in and never whether it lands; (b) one wire and two pull requests (simulation about 30,000 lines, then the session): one format version instead of three, but a diff too large to read or to mutation-test in one piece, and nothing merged for a long time; (c) a wire per family (seven or more): smaller diffs, but each wire costs a profile, a `DSIM` version, an encoder, a fuzz target and their documents, about 600 lines each. **Recommendation: (a).** The order follows what each needs: monsters use the movers (a Cacodemon stuck at a door, a soul crushed), the session needs every map to load. Its cost is that real maps are reached late; pull request 4 carries that risk and is where the scripts are written.

**K3. The game mode that Episode 2 is played in by default.** Facts: by the source, **retail** shows the Episode 1 sky over Episode 2 ([§5.5](#55-the-sky)) and its 51 switch lines with episode 2 textures neither change picture nor click, though they work ([§5.8](#58-retail-and-registered), run; `DEMO2` differs between the modes from tic 209, run, local); **registered** shows `SKY2` and the switches flip. Both are what linuxdoom-1.10 does. `doom-play` picks the mode by ruling U4's probe: the owner's four-episode IWAD plays as retail unless `--game-mode registered` is given. In registered, Episode 1's finale stops for the missing `HELP2` (U4); Episode 2's finale needs no such lump. Options: (a) follow the source in both modes and keep U4's probe: by default the owner sees the Episode 1 sky and dead-looking switches on Episode 2, as linuxdoom-1.10 built for retail would show, and `--game-mode registered` shows the other; the launch line and the README say so plainly; (b) follow the source in both modes, and make `doom-play` default to registered for an Episode 2 or 3 start: the pictures a player expects by default, at the cost of a default that depends on the episode and that differs from U4; (c) add a labelled non-vanilla option that gives retail the episode's sky and switch list. **Recommendation: (a)**, with both modes proven (K4). The default then stays one rule for every episode and every claim stays a claim about the source. (c) belongs to the roadmap's Beyond vanilla track and can be asked for later without touching a wire, since the mode is already an input.

**K4. Is registered an evidence target beside retail?** Facts: along Episode 1 the modes differed in one finale picture; along Episode 2 they differ in the sky and in 51 switch lines, which change the state dumps (run, local, `DEMO2`), the sound and the frames. The kept genuine digests make a second mode's genuine side a one-time cost. Options: (a) both modes are targets: every synthetic item whose behaviour differs has a run in each, and every real-map recording is replayed in both; (b) retail only, registered by reading. **Recommendation: (a).** A mode that changes the state is a different game for the comparison; the cost is machine time, not code.

**K5. A Lost Soul is freed and still pointed at.** Facts ([§2.3](#23-the-lost-soul-the-charge)): the Lost Soul is the first monster the original removes at death; nothing clears the pointers that name it; five kinds of code read them later. Wire 29 met the same reads for a respawned corpse and, by its rule, reproduces a read made before the block is freed and **stops at the first read after it** with `SimError::FreedRead`, because what the original reads then depends on whether the zone has given the block to something else (decision D50, a labelled option that plays on, was left open). What this phase measured (run, local, with the freed-read observer of [§11](#11-what-was-run-and-what-was-not), not committed): in the IWAD's `DEMO2` no Lost Soul dies and no freed thing is read (74 things freed, none pointed at; 50 of the 74 blocks were given out again later). In 72 walks, 19 Lost Souls died; one walk, E2M8 on skill 4, reached a read: a monster facing its freed target (`A_FaceTarget`, then `A_Chase`), where a build that fills freed blocks with 0x00 ends in a different state and one that fills them with 0xff crashes. In the synthetic item `SKULLFRE` (run) a barrel kept a freed Lost Soul as its `target`; the soul's block had been given out five times to new level allocations, so at the explosion the pointer named a live bullet puff, `P_DamageMobj` ran with the puff as the source. The kill it made was credited to player 0, as it would have been with any source that is not a player, so this item shows a read after reuse but no outcome that depends on it: option (b) below would have given the same run. The address build made no report, because the zone never frees to `malloc`, and the 0x00 and 0xff fills changed nothing, because the reuse came before the read. By reading, the likeliest case is a Cyberdemon fighting a Lost Soul: its rockets leave at attack tics 6, 30 and 54, and a soul killed by the first is freed 33 to 36 tics later, so the second rocket still aims at the dead soul, while the `A_FaceTarget` at attack tic 42 may and the third rocket does read freed memory (inferred). What the original's zone gives out next depends on every allocation, the renderer's and the sound's cached lumps among them, so it cannot be known from the simulation's state alone (the zone is not ported, by the ruling of 2026-11-21). Options: (a) **wire 29's rule, unchanged**: reads before the free are reproduced, the first read after it ends the session with the typed refusal and the demo saved; Phase 2 counts, on every Episode 2 recording, how many reach such a read and whether the block had been given out again; the owner rules on D50 with those counts, in pull request 4; (b) play on as if the block still held the dead soul (true in the original whenever the block was not reused), unlabelled: this can differ from the original silently, which the project's rules forbid; (c) port the zone allocator and every allocation of the engine so that reuse is known: a milestone of its own, and it would tie the simulation's state to what was drawn and heard. **Recommendation: (a).** It admits no silent divergence, costs nothing new, and the counts it produces are what D50 needs. Its cost is real: E2M8 on the higher skills may often end at the refusal, and the owner should expect to rule on D50 before Episode 2 feels finished.

**K6. The other places the original misbehaves: follow it, or stop at that tic?** The rule proposed: **follow the original wherever its result is fixed by the game's state and the map's data; stop with a typed refusal, state kept, where the original itself stops (`I_Error`), where it reads memory the game did not define (including a field whose place depends on the structures' layout), or where C leaves the result undefined (a signed overflow).** One row per quirk of sections 2 to 5 that needs the choice:

| Quirk | What the original does | Recommendation | Why |
| --- | --- | --- | --- |
| The slam runs the monster's thinking inside the collision check (Q-p_map-284) | a nested move with its random draws | follow | fixed by state |
| The slam ignores height and shootability (Q-p_map-275); floor bounce and ceiling stop (Q-p_mobj-291); the wall stop a tic late (Q-p_mobj-189) | as described | follow | fixed by state |
| A Cacodemon on the floor never floats up (Q-p_mobj-428-2); no friction in the air (Q-p_mobj-204); the float height uses the floater's own height (Q-p_mobj-273) | as described | follow | fixed by state |
| A floater reads a freed target's position (Q-info-736) | reads freed memory | K5's rule | not defined |
| The Cyberdemon is wider than the block search (Q-p_map-420) | things can overlap its edge | follow (K7) | fixed by state |
| Crushers: the slow one stays slow (Q-p_ceilng-154), the double hit on the last step (Q-p_floor-139), damage outside the sector (Q-p_map-1298-2), blood that crosses lines (Q-p_map-1307-2), a parked ceiling restarted by another type (Q-p_ceilng-190) | as described | follow | fixed by state; the blood's momentum draws (two per axis) follow the order of the genuine build, as the existing blood and puff do (Q-p_map-1307) |
| The 31st ceiling is not registered (Q-p_ceilng-251) | it moves and no stop line finds it | follow | fixed by state; not reachable on Episode 2 (at most 5 ceiling sectors on a map) |
| The 31st plat, the 17th button (Q-p_plats-298, Q-p_switch-189) | `I_Error`: the game stops | stop at that tic | it is what the original does |
| Plat 14 blocked on its way up (Q-p_plats-197); floor 37 with no model sector (Q-p_floor-242b) | reads a field never written | stop at that tic | not defined; the same as today's `PlatBlocked` witness |
| Floor 37's search bound is a neighbour's line count (Q-p_floor-411) | ends early, or reads the next sectors' lines | follow the early end and the reads inside `P_GroupLines`' buffer; stop at a read past its end | the first two are fixed by the map's data; a read past the buffer is not defined |
| Floor 30 with no two-sided line (Q-p_floor-374) | adds `MAXINT` to the floor's height | follow for a floor at or below 0; stop at that tic for a floor above 0 | at or below 0 the sum is defined and the floor rises a unit a tic toward about 32,767 (a later `floor + speed` near `MAXINT` would overflow and stop then); above 0 it is a signed overflow, which the checked builds stop at too |
| Floor 30 with a missing lower texture (Q-p_floor-385) | uses the first texture's height | follow | fixed by the WAD's texture list |
| 59 and 37 copy a sector special (Q-p_floor-368, Q-p_floor-422) | a second secret, hurt floor or exit | follow | fixed by state; the secret count may pass the total, as kills do under wire 29 |
| A door use on a crusher's sector (Q-p_doors-416) | writes −1 through the door's `direction` into the ceiling's `speed` | follow | the same field on the 32-bit and the LP64 layout (p_spec.h: `vldoor_t` and `ceiling_t` both put it after a thinker, an enum, a pointer and two `fixed_t`), so fixed by state; observed in the strict build (item `DRCRUSH`) |
| A door use on a plat's or a floor mover's sector (Q-p_doors-416) | writes −1 into another field | stop at that tic (today's `MoverFamily` witness) | the field depends on the layout: a plat's `wait` on 32-bit and `count` on LP64, a floor mover's `newspecial` on 32-bit and `texture` with two bytes of padding on LP64 (p_spec.h) |
| A close door sent up stays a thinker (Q-p_doors-177); the stop line freezes every plat type (Q-p_plats-284); 104's one-way darkening (Q-p_lights-249) | as described | follow | fixed by state |
| The -1 line swallows a use (Q-p_map-1113b) | no sound, the switch behind is not reached | follow | fixed by state |
| Thing 23 removes itself (Q-info-736-2); a hanging thing ends on the floor (Q-p_map-550) | as described | follow | fixed by state |
| The boss dies while the player is dead (Q-p_enemy-1682) | no exit, ever | follow | fixed by state |
| The intermission's splat read past one pointer (Q-wi_stuff-469) | reads the next variable | stop (the drawer's refusal today) | not defined; it needs a splat that does not fit the screen at a node (not run in this phase) |
| Retail's sky and switch list (Q-g_game-458, Q-p_switch-113c) | as described | follow (K3) | fixed by the mode |

Options: (a) the table as recommended; (b) refuse more widely (every row marked inferred until a real map reaches it); (c) row by row, differently. **Recommendation: (a).** Each "follow" row has, or gets in its wire, a genuine item with a planted fault; each "stop" row is a typed refusal with the state of the tic before kept, and a row in the register.

**K7. The Cyberdemon's radius of 40.** Facts: every moving thing's search for things reaches 32 units past its own box (`MAXRADIUS`), so a thing can fail to see the Cyberdemon and overlap its edge by up to 8 units ([§2.4](#24-the-cyberdemon); not run in this phase: the planted fault would be in a header, which the variant build does not recompile; read and inferred only). Rust refuses a type with a radius above 32 because its collision arguments assume the search finds every thing that can touch. Options: (a) follow: the Rust search already visits the C's blocks, so the miss falls out of the same code once the refusal is lifted; what must be re-read is each argument that used the 32 (the spawn fit, the blast window, the stomp), one by one, in pull request 4; (b) keep the refusal and stop a tic on which the wider search would have found something the C's did not: honest, but it can end E2M8 in ordinary play. **Recommendation: (a).**

**K8. The three load rules that Episode 2's maps fail.** Facts: [§1.3](#13-what-todays-wire-29-load-does-with-each-map). None is a proof of arithmetic or of the spatial search; each refuses something the original accepts.

- *E2M7's flag bits.* Options: (a) under the new wire the geometry rule ignores bits 9 to 15, as the C does, and the state keeps the flags word as read; (b) keep refusing. **Recommendation: (a).** Cost: a few lines and one synthetic item with the bits set.
- *E2M5's 34 switch lines.* Options: (a) replace the 16-line load rule by a witness that stops the tic on which a 17th button would be needed, where the original stops too; (b) raise the load rule's number. **Recommendation: (a).** A count of lines proves nothing about presses 35 tics apart; the witness is exact.
- *E2M1's two landings.* Options: (a) a teleport landing is exempt from the spawn fit, as wire 29 exempts a monster that does not fit: nothing clips a landing, and a thing that teleports onto it is placed by `P_TeleportMove`'s own tests; whether today's per-tic vertical witness then stops such a teleport is measured in pull request 2 and brought back if it does; (b) keep refusing E2M1. **Recommendation: (a).**

**K9. How `doom-play` starts Episode 2, and whether a session runs on from Episode 1's finale.** Facts: the original starts an episode from the menu or with `-episode N` (`G_InitNew`: pistol start, the random index cleared, the episode clamped to the mode's count; [§5.1](#51-starting-a-game-on-episode-2)); a recorded demo names the episode in header byte 2. **The original never goes from one episode's finale into the next**: the art screen stays until the player opens the menu and starts a new game ([§5.6](#56-the-finale)). The port has no menu yet. Options for the start: (a) `doom-play --episode 2` (with `--map` and `--skill` as today), refused at launch with a plain line for an episode not built yet or above the mode's count, the episode in the demo's header and in the recording's file name; (b) wait for the menus. **Recommendation: (a).** Options for the finale: (i) as today: the session ends in the finale and the next episode is a new launch; (ii) a key on the art screen that starts the next episode as a new game, which is a new session and a new recording, exactly as R restarts today; (iii) one session and one demo running through both episodes. **Recommendation: (i) now, (ii) only if the owner wants it before menus.** (iii) is not something the original can do and no demo could carry it: a demo holds one `G_InitNew`.

**K10. Hand tests.** Options: (a) one hand test, in pull request 5, when the episode can be started: the routes of [§8.2](#82-phase-2-evidence) item 10 on the Windows build, in both modes, replayed against the genuine engine; (b) also one in pull request 4, with a temporary way to start a single Episode 2 map; (c) none. **Recommendation: (a).** Before pull request 5 there is nothing to play that the harness does not already compare.

**K11. `DEMO2`'s version byte.** Facts: the IWAD's four demos are version 109 and the source refuses them; decision I5 patched `DEMO1`'s byte in scratch and counted it as evidence. Options: (a) the same for `DEMO2`, in both modes; (b) leave it out. **Recommendation: (a).** Nothing else in the lump is touched and nothing of it is committed.

**K12. Line ceilings.** Counted as N11 counted. **Recommendation:** 10,000 for this pull request (the brief's limit, counted in full, goldens included); for pull requests 2 to 5 the estimates of K2 plus a fifth: 13,200, 9,000, 13,800 and 11,400.

### Wire 30: choices taken without a ruling (J1 to J23)

These are the choices the building and review steps of pull request 2 (wire 30) took where no owner ruling covered the point, each with the C it follows, what the original does, what the port does and why, **for the owner's sign-off at the pull request's final report (given on 2026-12-01)**. They carry one continuous numbering with the prefix J (K is this note's, D and R are the rulings'; the fact sheet's own D numbers are not used here). Nothing here is a silent difference: each is a reproduction, a typed refusal that keeps the state of the tic before, or a load-time refusal of something the original does not refuse (said so where it applies). The "Sign-off" line of each carries the owner's ruling of 2026-12-01 (the fourth rulings, [above](#rulings)). Evidence is in the [wire 30 record](validation/WIRE30.md); a citation of the form `file:line` without a directory is in `linuxdoom-1.10/`.

| # | Choice | Origin |
| ---: | --- | --- |
| J1 | The 31st plat: a per-tic witness, and no load count for 10, 21, 14 and 87 | ruling R4 (1) |
| J2 | Ruling D2's check uses the game mode's switch list (first the registered superset) | ruling R4 (2), R3 |
| J3 | A floor 37 with no model sector: refuse at the read of `newspecial`, not at the 37 | ruling R4 (3) |
| J4 | Load rule 3 is skipped for a sector moved only by 19, 102, 37, 30, 58 and 59 | ruling R4 (4) |
| J5 | Rule 9 no longer refuses a later-episode switch texture under wire 30 (11 and 63 lines too) | the five since (1) |
| J6 | The constructor admits only registered and retail, and only a texture table that names every texture | the five since (2) |
| J7 | Crush blood that moves is admitted by the player-body preflight under wire 30 | the five since (3) |
| J8 | Special 24: the clear is staged from the tic's events, and its sectors join the floor family | the five since (4) |
| J9 | The 17th button reuses `MoverCount`; the teleport landing exemption keeps `floor <= ceiling` | the five since (5) |
| J10 | Rules 3 and 4c apply at load to the new door and plat sectors | found in the fact sheet |
| J11 | A floor 30 at or below 0 is followed, but stops at the +-1,024-unit height domain | found in the fact sheet |
| J12 | The harness plays Episode 2 maps through the Episode 1 simulation: no episode in the state | found in the fact sheet |
| J13 | A blocked S1 14 plat plays its defined crushed tic and is refused at the first read of `low` | review finding 1 (F1a) |
| J14 | Plats 20 and 22 keep decision H7 (refuse at the blocked step) | review finding 1 (F1b) |
| J15 | Two load rules stay stricter than the C (a lone 56 sector; rule 5's static count): recorded, not aligned | review note 8 |
| J16 | `(P_Random()-P_Random())<<12` left-shifts a negative `int`: followed | review question 2 |
| J17 | A crusher whose speed a door use made 1 or -1: followed, refused only at the domain rules | review question 1 |
| J18 | The `moving_blood` doc comment was narrower than the gate: fixed on the owner's ruling of 2026-12-01 | review question 3 |
| J19 | The reader's refusal for a texture table missing a needed name is `Identity` | review finding 4 |
| J20 | P14B ends at 83 tics, while the plat is still going down | review fix step |
| J21 | The restart case of a blocked 14 plat is a genuine item (P14R), not a Rust-only test | review fix step |
| J22 | The instruction-count gate's policy (data and options below): option 3 chosen in principle on 2026-12-01 and done in its own pull request the same day | third rulings, "Gate policy" |
| J23 | A wrong C citation in a file on master: corrected on the owner's ruling of 2026-12-01 | review finding 2 |

How the choices were counted. Ruling R4 names four choices (J1 to J4). The third rulings' "Documents owed" row names "the five since": the fact sheet records seven "choices taken" bullets in the steps that followed, which the orchestrator's brief grouped as five: two of one step (J5, J6), three of the next as two (the blood J7; the 24 clear with its family J8) and two of the last as one (J9, whose two parts are signed off separately as J9a and J9b). Three further choices appear in the fact sheet's other steps and in no list (J10 to J12). J13 to J21 are the points the independent review of the pull request and the step that fixed its findings raised (the facts sheet's D8 to D11 are J19, J20, J21 and the second half of J14).

**J1. The 31st plat.**
- *C:* `P_AddActivePlat` puts a plat in the first free one of the 30 `activeplats` slots and calls `I_Error ("P_AddActivePlat: no more plats!")` when all 30 are taken (p_plats.c:288-299, the call at 251; `MAXPLATS` 30, p_spec.h:306). It is the game's own stop, at the moment the 31st plat is registered, whatever the map's tags say.
- *Original:* a map with more than 30 tagged plat sectors plays until a 31st plat would run at once.
- *Port:* both plat starters (`do_plat`, movers.rs; `do_plat_wire30`, episode2_movers.rs,) return `MapScaleError::MoverCount` at the activation that would need a 31st slot: the whole tic is refused and the state of the tic before kept (K6 row "The 31st plat, the 17th button", Q-p_plats-298). Load rule 5 (mover_rules.rs) still counts the sectors of 62, 88, 20 and 22 (`k.lift || k.change`) but does not count the sectors of 10, 21, 14 and 87 under wire 30, so a map with more than 30 of those still loads.
- *Why:* K6 says to stop where the original stops, and the original stops at a registration, not at a count of lines. A static count would refuse maps the original plays. The slot rule is the same as the 30 ceilings' and the 16 buttons' (K8 (ii)).
- *Evidence:* Rust-only (no genuine item: the genuine engine exits by `I_Error` and the 31st plat was not authored): 30 parked plats, then PLATS1's 62 press refused at the same tic as the clean run's press with `MoverCount`, state kept, and the 87 and 14 starts refused too. Load probe (local, counts): no Episode 2 map exceeds 15 plat-family sectors (E2M2) or 5 of 62, 88, 20, 22 (E2M4).
- *Not claimed:* that the original's partly done tic matches the port's kept state: the original has exited.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J2. D2's switch list.**
- *C:* `raiseToTexture` (floor 30) reads `textureheight[side->bottomtexture]` of both sides of every two-sided line of the sector (p_floor.c:380-397). A switch pressed earlier writes `sides[line->sidenum[0]].bottomtexture = switchlist[i^1]` (p_switch.c:250-253). `switchlist` is built by `P_InitSwitchList` from the game mode: episode 1 always, episode 2 added in registered, episode 3 in commercial, so retail keeps the 19 shareware pairs (p_switch.c:113-119, 130, 144-145).
- *Original:* the destination of a 30 depends on which switches were pressed, and which textures are switches depends on the mode.
- *Port:* ruling D2 (c): the 30 is followed when every switch-list bottom texture on the tagged sectors' two-sided lines has the same height as its pair, else `Wire30Stop::SwitchTexture` at the 30's tic (never at load); a name missing from the table is `Wire30Stop::UnknownTexture` (the C stops at load, r_data.c:718-728); "-" is texture 0 (r_data.c:701-702). **The choice taken:** which list. Step C used the registered superset (episode 1 plus the ten episode 2 pairs) because the mode was not yet an input, so in retail it could refuse a case retail defines (a refusal, not a divergence). Ruling R3 (step D) replaced it: `lines::switch_pairs(mode)` is `P_InitSwitchList` exactly, and the check uses the actual mode's list.
- *Why:* the state holds no runtime sidedef textures (ruling D2: they belong to the saving milestone), so "has a switch changed this texture" can only be answered through the list.
- *Evidence:* genuine D2EQ (equal pair, pressed: destination 72, Rust whole, `side1` caught at capture 25), D2NEP (SW2COMM 64, pressed: 64; Rust refuses at session tic 24), D2NEU (not pressed: 72; refuses at 24), and the mode pair D2BLUE (registered: 64; Rust refuses at 24) and D2BLUER (retail: 72; Rust whole, 158 of 158); `swbot` and `swmode` caught. Local census (counts only): E2M2's one line 30 tags 3 sectors and the check finds a destination for all 3, in both modes on all skills; 0 of the 29 pairs of the IWAD's lists differ in height. The refusal tic 24 of D2NEP, D2NEU and D2BLUE is pinned from the genuine dumps (T rows of the golden: the first dump on which the 30's line reads 0).
- *Sign-off:* signed as written (owner, 2026-12-01).

**J3. A floor 37 with no model sector.**
- *C:* `lowerAndChange` sets `floor->texture` to the sector's own flat and `newspecial` only when a neighbour at the destination height is found (p_floor.c:403-438; `texture` at 409, `newspecial` at 422 and 433). When none is, the end of the move copies `newspecial`, uninitialised memory, into the sector's special (p_floor.c:241-243): Q-p_floor-242b. The search's bound is a neighbour's line count (p_floor.c:411, 417, 428) and may read past `P_GroupLines`' buffer: Q-p_floor-411.
- *Original:* the floor lowers, then takes a special from the zone's fill (0 in the genuine runner's declared `ZeroFill`).
- *Port:* `Wire30Stop::NoModel` at the tic `T_MoveFloor` reaches `pastdest` and would read `newspecial` (the read), not at the tic of the 37; `Wire30Stop::LineBuffer` at the 37's tic when the loop would read past the buffer (K6: stop at an undefined read). The model is stored as `NO_MODEL = i16::MIN` in `FloorMove.newspecial` (no field added: `FloorMove` literals in existing tests), and DSIM46 writes 0 for it, as the runner's `ZeroFill` projects.
- *Why:* K6 says stop at that tic where the original reads a field never written. The "tic" is the tic that reads: until it, every capture equals the genuine engine's (LACEARLY: 90 of 121 captures equal), and refusing at the 37 would give up 64 defined tics.
- *Evidence:* genuine LACEARLY (refusal at session tic 89), LACFAR (a foreign donor from the next sector's lines: followed whole, 41 of 41), `lacbound` caught (LACEARLY capture 26; LACFAR as a refusal at tic 25); Rust-only `LineBuffer` test. LACEARLY's tic 89 is pinned from the genuine dump (a T row: the first dump with no live floor mover on the sector).
- *Sign-off:* signed as written (owner, 2026-12-01).

**J4. Rule 3 skipped for the new floors.**
- *C:* `lowerFloor` (19, 102) aims at `P_FindHighestFloorSurrounding`, which folds from -500 units and is defined with no neighbour (p_spec.c:297-316; p_floor.c:291-297); `lowerAndChange` with no neighbour finds no model (J3); `raiseToTexture` with no two-sided line adds `MAXINT` (Q-p_floor-374, p_floor.c:374, 398-399); `raiseFloor24` and `raiseFloor24AndChange` (58, 59) look at no neighbour at all (p_floor.c:347-353, 362-370).
- *Original:* none of these needs a neighbouring sector to be defined (or stops at a later, specific witness).
- *Port:* rule 3 (`MapScaleError::MoverNeighbor`, mover_rules.rs) is skipped for a sector whose only mover kinds are lower, lac and raise_by (`Kinds::neighbourless`, mover_rules.rs). Not skipped for 56 and 24: see J15 and J8.
- *Why:* refusing at load a state the original plays or stops at precisely is the kind of rule K8 removed for the three E2 maps; the per-tic witnesses (J3, Q-p_floor-374's `Arithmetic`) keep every undefined read refused.
- *Evidence:* load probe: the exemption is used by 0 sectors on all nine maps (counts), so it changes no Episode 2 load; Rust-only tests of the arithmetic domain. Read, not run: lowerFloor and lowerAndChange on a sector with no neighbour.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J5. Rule 9 under wire 30 (the switch textures at load).**
- *C:* a press searches the mode's `switchlist` for the front side's top, middle, then bottom texture; when none is found it changes no texture, plays no sound and starts no button, and the special's effect still happens (p_switch.c:211-212, 224-262; Q-p_switch-224b). The list is the mode's (J2).
- *Original:* a switch line works whether or not its texture is in the list.
- *Port:* wires 23 to 29 refuse at load a front side that is a later-episode switch only (decision D3 of M4a; mover_rules.rs under `episode1 && !lines`) and an 11 or 63 line with no match (535-542). Wire 30 gates both branches with `!lines`, so it refuses neither; the press follows the mode's list (`lines::switch_found`, lines.rs). The first version of this change (6998f442) gated only the Episode 1 branch, so an S1 11 or SR 63 line whose front side carries only an Episode 2 switch texture was refused at load (`MapScale(SwitchTexture)`) on E2M1, E2M4 and E2M5 in both modes; the load probe of step F found it; d8dceecc fixed it.
- *Why:* ruling R3 makes the mode an input and says to follow `P_InitSwitchList` exactly; a load refusal of what the mode makes work is a refusal of something the original plays.
- *Evidence:* genuine SWBLUE/SWBLUER, SWE2/SWE2R, D2BLUE/D2BLUER, SW63/SW63R (S1 11 and SR 63 with SW1BLUE in both modes; whole, 64 of 64 each), `swmode` and `swmode63` caught (capture 3 on all eight).
- *Sign-off:* signed as written (owner, 2026-12-01).

**J6. The constructor's texture and mode admission.**
- *C:* `P_InitSwitchList` looks up every name of the kept entries with `R_TextureNumForName` (p_switch.c:144-145) and `P_LoadSideDefs` every sidedef's three textures (p_setup.c:456-458); a missing name is `I_Error` (r_data.c:718-728). Retail never looks up Episode 2's names (the episode filter, p_switch.c:130). `gamemode` takes five values (doomdef.h:38-47).
- *Original:* a load with a missing texture stops; a mode other than registered or retail plays other rules.
- *Port:* `Simulation::original_player_episode2_v1_level_at` refuses at construction with `LevelStartError::Setup(Wire30Stop::GameMode)` for shareware, commercial and indetermined, and with `Wire30Stop::UnknownTexture` for a sidedef texture or a name of the mode's switch list that is not in the table (`lines::admit_mode`, lines.rs). A retail table without Episode 2's names loads.
- *Why:* the genuine runner plays registered and retail only (`m6a_session.c:99-120` refuses other IWAD names; rulings K4 and U4), so no other mode is proven by a run; shareware would behave as retail in every simulation read of the census (read, not run) and is refused all the same. A missing texture stops the original at the same moment, at the load.
- *Evidence:* constructor test (retail without Episode 2's names loads; registered without SW1BLUE is refused); load probe: `UnknownTexture` 0 in either mode on all 90 pairs.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J7. Moving crush blood.**
- *C:* a crushed shootable thing is damaged for 10 and a `MT_BLOOD` spawns at its centre height with two momentum draws per axis (p_map.c:1296-1309); blood has `MF_NOBLOCKMAP` only (info.c:2118), is no missile, so its moves reach `P_CrossSpecialLine` (the filter excludes six missile types, p_spec.c:506-518; the non-player list, 520-534). Only the blood of a crush that kills a player moves (Q-p_map-1307-2, below).
- *Original:* such blood lowers a W1 10 lift, crosses 88 lines, and so on.
- *Port:* the player-body preflight refuses a moving non-monster, non-barrel thing on every earlier wire; under wire 30 `lines::moving_blood(policy, type)` lets moving `MT_BLOOD` pass (original_player.rs, on the refusal path only). K6's row says follow; ruling D3 (a) asked for the genuine item.
- *Why:* otherwise the lethal blood of the CRUSHB item would end the run at the tic after the player dies.
- *Evidence:* genuine CRUSHB (192 of 192 captures equal): the lethal blood used up a W1 10 and lowered an 88 lift; `bloodx` (p_spec.c:508) caught at 147, `ownsec` at 41, `undo77` at 81. Review question 3: the gate admits every moving `MT_BLOOD`; only two sites spawn it (P_SpawnBlood, momz only, p_mobj.c:848-849; the crush, p_map.c:1305), so nothing depends on the narrower wording; the wording of the doc comment is decision J18.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J8. Special 24 (the gun line).**
- *C:* `P_ShootSpecialLine` runs `EV_DoFloor(line, raiseFloor)` and then `P_ChangeSwitchTexture(line, 0)` whatever `EV_DoFloor` returned (p_spec.c:982-986), and only a player shoots a 24 (p_spec.c:966-978). The switch call clears a G1's special (p_switch.c:211-212), so later pellets of the same blast read 0. `raiseFloor` aims at the lowest neighbouring ceiling clamped to the sector's own and defined with no neighbour (p_floor.c:317-329; p_spec.c:382-400).
- *Original:* one blast through two adjacent 24 lines uses both up, plays two switch sounds and starts one mover (the second `EV_DoFloor` finds the sector busy).
- *Port:* (a) the shot reads the players phase's read-only line view, so the clear is **staged after the players phase from the tic's events** (`stage_gun_clears`, no new event variant, so no DSIM or event format change), and a later pellet in the same tic finds the line spent when the tic's events already hold the 24's `Call`; (b) 24's tagged sectors **join the floor family** as `raise`, so rule 3 applies to them and a 24 sector with no neighbour is refused at load where the C would raise it to its own ceiling (a load refusal of a defined state, not a divergence).
- *Why:* (a) the C's result is fixed by state and the staged clear reproduces it without a new format; (b) the same treatment as Episode 1's special 5.
- *Evidence:* genuine GUN24 (whole) and GUN24B (two lines, one shotgun blast: both cleared at tic 49, two switch sounds, one mover; `gun24` caught at 50). Load probe: E2M4's one 24 sector passes rule 3. Read, not run: a monster's shot at a 24 line.
- *Sign-off:* (a) signed as written; (b) signed as written (owner, 2026-12-01). (b) is a load rule stricter than the C and is a row of the [roadmap's list](ROADMAP.md#load-rules-stricter-than-the-original).

**J9. The 17th button and the teleport landing.**
- *(a) The 17th button.* *C:* `P_StartButton` holds one of `MAXBUTTONS` 16 slots (p_spec.h:244) for each press of a reusable switch for `BUTTONTIME` 35 tics (p_spec.h:247), skips a line already counting (p_switch.c:164-172), takes the first free slot (176-187) and calls `I_Error ("P_StartButton: no button slots left!")` when none is free (189). *Port:* under wire 30 the load rule that counted reusable switch lines is not tested (K8 (ii), mover_rules.rs `&& !lines`); the tic that needs a 17th slot is refused by `use_lines::start_button` with the **existing** `MapScaleError::MoverCount` (the variant J1 also uses), state kept. Wires 23 to 29 keep the load rule. *Why:* ruling K8 (ii) (a); the reuse avoids a second variant for the same kind of stop. *Evidence:* genuine BUTTON17: the strict, overflow and address builds stop with that message after 53 captures (dumps and streams identical, three `U` rows); Rust refuses session tic 52 with `MapScale(MoverCount)`, captures 0 to 52 equal; BUTTONS (20 lines, slots 0 to 9 reused) whole, `slot1` caught at 25. Load probe: E2M5's 34 reusable switch lines load. *Sign-off:* signed as written (owner, 2026-12-01).
- *(b) The landing exemption.* *C:* `EV_Teleport` finds the landing thing by sector (p_telept.c:94-97), calls `P_TeleportMove`, which takes the centre sector's floor and ceiling with no line pass and no fit test (p_map.c:141-149, 169-170), then sets `z = floorz` (p_telept.c:103-106). *Port:* wire 29's unfit-sector exemption in spawning.rs is extended to a landing under wire 30 (K8 (iii)) **with the same condition `floor <= ceiling`**: a landing in a sector whose floor is above its ceiling is still refused (`Fit`). *Why:* the ruling says a landing is exempt from the spawn fit; it does not say what an inverted sector does, and the C accepts it; the kept condition is the more cautious reading, not proven by a run. *Evidence:* genuine LANDC (player, closed sector) and LANDM (a zombieman), whole, 91 of 91 and 161 of 161; no Rust witness stopped either teleport; `landfit` caught at 33 and 101; wire 29 still refuses both maps. Read, not run: an inverted landing sector. Load probe: E2M1's two landings load. *Sign-off:* signed as written (owner, 2026-12-01).

**J10. Rules 3 and 4c for the new door and plat sectors.**
- *C:* `EV_DoDoor(close)` takes `P_FindLowestCeilingSurrounding(sec)`, which folds from `MAXINT` (p_doors.c:305-311; p_spec.c:382-400); plats take their `low` and `high` from neighbouring floors (p_plats.c:207-249). With no neighbour these are defined (huge heights) though useless.
- *Port:* the sectors of 3, 75, 10, 21, 14 and 87 join the door and plat families, so rule 3 (`MoverNeighbor`) and, for doors, rule 4c (`SelfReferencingDoor`) apply at load as they do to Episode 1's door and plat specials. The sectors of the new floors are the exception (J4).
- *Why:* uniform with Episode 1; the Rust starters take their heights from a neighbour (`Surrounding::lowest_ceiling`) and rule 3 guarantees one.
- *Evidence:* load probe (counts): MoverNeighbor, SelfReferencingDoor, MoverBlockBox and the plat count refuse nothing on any of the nine maps. Same class as J15 (a load rule stricter than the C).
- *Sign-off:* signed as written (owner, 2026-12-01). A row of the [roadmap's list](ROADMAP.md#load-rules-stricter-than-the-original).
- *Corrections found on 2026-12-01 while the roadmap's list was compiled (after the sign-off; they change no code and no choice, and are reported to the owner):* (1) special 14 (`raiseAndChange`, p_plats.c:197-205) reads no neighbour at all, and is outside the range p_plats.c:207-249 cited above; (2) "huge heights" is true of the doors only: with no neighbour a plat 10 or 21 has `low` and `high` at its own floor (p_spec.c:275; p_plats.c:207-214) and an 87 clamps both to its own floor (p_plats.c:235-243), so none of them moves; (3) the sectors of the switch doors 29 and 61 join the door family too and get rules 3 and 4c, though this decision names only 3 and 75.

**J11. A floor 30 at or below 0, and the height domain.**
- *C:* a tagged sector with no two-sided line adds `MAXINT` to its floor (p_floor.c:374, 398-399): for a floor above 0 a signed overflow, for a floor at or below 0 a defined sum, after which the floor rises one unit a tic toward about 32,767 units (`T_MovePlane`, p_floor.c:48-200) and a later `floor + speed` near `MAXINT` would overflow.
- *Original:* K6 says follow for a floor at or below 0, stop for a floor above 0.
- *Port:* the sum is checked (`planes::height_sum`, `Arithmetic` at the 30's tic, state kept) so floors above 0 stop; a floor at or below 0 is followed, but the simulation's sector-height domain of +-1,024 units (decision H3, planes.rs `set`) refuses the step past it with `Arithmetic`, long before the C's `floor + speed` overflow. The K6 "later overflow" stop is therefore unreachable in Rust.
- *Why:* H3 is older and applies to every mover; the genuine run to 32,767 units would take 32,767 tics.
- *Evidence:* genuine RAISE30Z (floor -16, 221 captures, whole; `maxint30` caught at 26) and RAISE30P (floor 16: the strict build wraps to about -32,752 units at tic 25; the overflow and address builds stop at p_floor.c:399 after 26 captures, `U` rows; Rust refuses `Arithmetic` at tic 25); Rust-only: from 1,020 units the tic that sets the floor past 1,024 refuses at the fifth tic. Read, not run: the floor to `MAXINT`.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J12. The episode is not simulation state.**
- *C:* `gameepisode` is read in the simulation only by `A_BossDeath` (p_enemy.c:1627-1643, 1729) and by `P_SetupLevel`'s lump name (p_setup.c:628, 638).
- *Port:* wire 30 has a map number and no episode; the Rust harness loads `E2M<map>` from the item's first WAD, asserts the demo header's episode byte is 2 and the map is not 8, and reads commands with the wire 29 reader from a copy whose byte 2 is 1. Maps 1 to 7 and 9 are in scope; on map 8 a wire 30 simulation follows Episode 1's boss rule (right for E1M8, wrong for E2M8), which is why the harness refuses it. The episode is wire 32's (K2).
- *Why:* K2 puts the episode number in wire 32; the simulation reads nothing else of it. No simulation or demo-reader change; no episode claim.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J13. S1 14 blocked on its way up.**
- *C:* special 14 is `raiseAndChange`: it writes `speed`, `high`, `wait` 0 and `status` up and **never `low`** (p_plats.c:197-205). A rise a thing blocks is undone by `T_MovePlane` and the plat sets `count = wait`, `status = down` and plays `sfx_pstart` (p_plats.c:73-79): that tic is defined. The uninitialised `low` is first read by the **next** tic's down step (p_plats.c:108-109). A player's WR 89 crossing in that next tic (the player's thinker comes before the plat's) parks the plat before it thinks (p_plats.c:273-286) and `low` is never read; an 87 line with the same tag restarts it (p_plats.c:153-158, 258-271) and the read happens in the restart tic.
- *Original:* defined for the blocked tic, undefined from the next down step.
- *Port:* the first version refused the **blocked tic**, one defined tic early and without the 89 case (the independent review's finding 1). Now the blocked step of a raiseAndChange plat follows the C (`count`, `status` down, sound) and the first down step of a plat whose `low` was never written is refused with `PlatBlocked`, the read. K6's row ("stop at that tic ... the same as today's `PlatBlocked` witness") is read as "the tic that reads", as for 37's `NoModel` (J3). Option 2, keeping the early refusal, loses one defined tic and the 89 case; it was not taken.
- *Why:* K6: stop at the read of a field never written, not before it.
- *Evidence:* genuine P14B (no 89: the C runs on with the zero-filled `low`; the blocked step is session tic 46 and the read 47; Rust refuses at 47, captures 0 to 47 equal), P14S (the player crosses a WR 89 in tic 47: the plat is parked and the Rust run is whole, 90 of 90) and P14R (the same with a WR 87 afterwards: restart and read in tic 76; Rust refuses at 76); the three builds' dumps and streams are identical; variant `plat14up` is caught at capture 47 on all three. The refusal tics 47 and 76 are pinned from the genuine dumps (T rows). One Rust-only test that this pull request added (not on master) had its second half changed to the new rule.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J14. Plats 20 and 22 keep decision H7.**
- *C:* `raiseToNearestAndChange` (20, 22) never writes `low` either (p_plats.c:185-195; Q-p_plats-185), so the same defined blocked tic and the same 89 case exist.
- *Port:* they keep decision H7 (owner-confirmed 2026-11-05, wires 23 and later): refuse at the blocked step (`PlatBlocked`), as on master. Only 14, which exists under wire 30 alone, moves to the read (J13). The refusal in the down arm therefore names raiseAndChange only; 20 and 22 never reach it.
- *Why:* changing 20 and 22 would depart from H7's text and touch wires 23 to 29 for a state the maps do not reach. Option (2), moving them under wire 30 only, costs two lines and one more genuine item and stays open if the owner wants it.
- *Sign-off:* signed for this wire (owner, 2026-12-01). Option (2), moving plats 20 and 22 to refuse at the read under the next wire (two lines and one genuine item), is on wire 31's list ([§10](#10-step-plan-and-size)).
- *Note, 2026-12-02 (America/Los_Angeles; the ruling above is not rewritten):* option (2) is built in wire 31. Plats 20 and 22 refuse at the first read of the never-written `low` (`PlatBlocked`), and wires 23 to 30 keep H7. Run, local: `P20B` (S1 20, refused at session tic 47), `P20R` (a WR 89 crossed in the tic after the blocked step parks the plat, a WR 87 restarts it, refused at tic 76) and `P22B` (W1 22, retail, refused at tic 58), the `T` rows of the golden, each equal to the genuine engine's stop; the planted `plat20up` is caught at all three. Wires 29 and 30 refuse the same plats at the blocked step (`P22B` at tic 57, `P20B` under wire 30 at 46). The evidence is in [WIRE31 §4](validation/WIRE31.md#3-the-genuine-items-against-the-rust-simulation).

**J15. Two load rules stay stricter than the C (review note 8: recorded, not aligned).**
- *C:* a sector moved only by `raiseFloorCrush` (56) with no neighbour is defined: `P_FindLowestCeilingSurrounding` folds from `MAXINT`, the result is clamped to the sector's own ceiling and 8 units are taken off (p_floor.c:317-328; p_spec.c:382-400). More than 30 sectors tagged by 62, 88, 20 or 22 are defined until a 31st plat runs (J1).
- *Port:* rule 3 still refuses a lone 56 sector with no neighbour (`raise_crush` is not among the neighbourless kinds), and rule 5's static count still covers the sectors of 62, 88, 20 and 22 although both plat starters now refuse the 31st active plat per tic. Both are **refusals of a state the original plays, not divergences**.
- *Why recorded and not aligned:* neither refuses any Episode 2 map (load probe, counts); aligning changes load admission, was not asked for, costs about 70 lines and more mutation surface, and changes no format. The review step's recommendation was to align, on the precedent of J4 and K8 (ii); the owner chooses. The same class as J10.
- *Sign-off:* signed as recorded, not aligned (owner, 2026-12-01). The owner asked for one list of every load rule that is stricter than the C, for the later work on other people's maps: it is in the [roadmap](ROADMAP.md#load-rules-stricter-than-the-original), and these two rules are rows of it.

**J16. A left shift of a negative `int` in the crush blood's momentum.**
- *C:* `(P_Random() - P_Random ())<<12` for x and again for y (p_map.c:1307-1308); the difference is -255 to 255, so the shift of a negative value is undefined in C99, as the puff's `(P_Random()-P_Random())<<10` already is (p_mobj.c:819, 847).
- *Port:* followed, as declared behaviour: the value is the two's-complement product, which fits an `int` (|d| <= 255, shifted by 12), and the draw order is the genuine build's (x's two draws, then y's, Q-p_map-1307).
- *Why:* the strict genuine build (`-fwrapv`, `-std=gnu89`, `tools/reference/m3h9c_build.py:53`) defines it that way; the CRUSHB runs gave identical dumps and streams in all three builds. Whether the address build's `-fsanitize=undefined` (line 60) would report a negative shift under `-std=gnu89` was not established (read, not run); the build did not stop on CRUSHB. K6 says to stop at a signed overflow; a shift that cannot overflow `int` is read as the puff's precedent, not as an overflow.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J17. A crusher whose speed a door use made 1 or -1.**
- *C:* a player's DR use on a crusher's sector writes -1 into the ceiling's `speed` through `vldoor_t.direction` (p_doors.c:416-436; both structures put the field at the same offset on the 32-bit and LP64 layouts, p_spec.h:340-360 and 493-510), and a second use writes 1 (p_doors.c:426-427). At speed -1 a ceiling going down (direction -1) *rises* a 65,536th of a unit a tic past its top, and one going up *descends* below the floor, with no `pastdest` (p_floor.c:133-197); the drift ends only at `int` overflow, about 2^31 tics.
- *Port:* the same heights tic by tic for both signs, directions and types, shown by genuine DRCRUSHU (use at tic 96 while rising writes -1, at 107 writes 1; whole, 139 of 139; variant `upabs` caught at capture 97) and Rust-only tests. Where the C is defined and the Rust cannot go on, it refuses, typed, state kept, and only after at least 524,288 tics: the +-1,024-unit domain (`Arithmetic`, decision H3), an actor left with its own floor above its ceiling (`MapSpawn(Ownership)`) and the vertical invariant (`MapScale(Vertical)`). No unchecked path was found (the review's question 1, traced and then run).
- *Why:* K6's row "A door use on a crusher's sector" says follow; the refusals are the existing domain rules, not new ones. Not run: a type 3 crusher crushed with speed -1 (DRCRUSH covers type 3 with -1 on the down path).
- *Sign-off:* signed as written (owner, 2026-12-01).

**J18. The wording of the `moving_blood` doc comment (review question 3; fixed).**
- *C:* only two sites spawn `MT_BLOOD`: `P_SpawnBlood`, which gives `momz` only (p_mobj.c:848-849), and the crush (p_map.c:1303-1305), whose horizontal momentum is J16's.
- *Port:* the gate under wire 30 admits every moving `MT_BLOOD`; the comment said crush blood moves only after a crush that kills a player. Nothing depended on the narrower wording, so no behaviour differed; the comment was the only thing that was too narrow.
- *Choice (as put to the owner):* leave the comment as it is in this pull request and fix it when the file is next edited, or fix it now. **Recommendation:** fix it at the owner's word; it is one comment.
- *Sign-off:* fix it now (owner, 2026-12-01). Done: the doc comment of `lines::moving_blood` now says that the gate admits every moving `MT_BLOOD` and names the two sites that spawn blood. A comment only; no behaviour changed.

**J19. The reader's refusal for a texture table missing a needed name.**
- *C:* a missing texture name stops the original at load (r_data.c:718-728; p_setup.c:456-458; p_switch.c:144-145).
- *Port:* the `DSIM` 46 reader refuses a state whose `map.texture_heights` lacks a sidedef texture or a name of the mode's switch list. The error is `Identity` (a cross-field inconsistency), not `Structure` (kept for length and game-mode errors). The writer, the encoder and the bytes are unchanged.
- *Why:* the same rule as the constructor's `UnknownTexture` (J6), shared in one function, so the reader and the constructor cannot disagree. Option (b), `Structure`, would also be defensible. **Recommendation:** `Identity`.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J20. P14B ends while the plat is still going down.**
- *C:* after the read of `low` (J13) the genuine run goes on: the plat descends to 0 and waits with `count = wait = 0`, then `if (!--plat->count)` takes the count to -1, -2, ... (p_plats.c:113-120; no wrap within any run).
- *Port:* the item is 83 tics, not 103, so that every captured state is one the reader accepts (the reader refuses a negative plat count, as before). Option (c), letting the reader accept a negative count for this plat type, widens the reader for a state the port never reaches (it refuses at the read). A fuzz seed found it.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J21. P14R is a genuine item.**
- The plan was a Rust-only test of "an 89, then an 87" on a blocked 14 plat. The genuine item P14R (the same room, one more demo) replaced it: genuine data instead of a hand-derived expectation. It adds the restart-and-read case (p_plats.c:153-158, 258-271). **Recommendation:** keep.
- *Sign-off:* signed as written (owner, 2026-12-01).

**J22. The instruction-count gate's policy (option 3 chosen in principle on 2026-12-01; not done in wire 30's pull request; done in the next one, see "Done" at the end of this decision).**

*Ruling (owner, 2026-12-01):* option (3) below is chosen in principle: the gate measures a build with one codegen unit, the 3.0% threshold stays, and the baseline is not re-recorded per wire. It is its own pull request after this one merges. **Nothing of it is done here:** the gate, its baseline file and its threshold are as they were on master, and what follows is the data and the options as they were put to the owner.

**What the gate is** (read from `tools/bench_advance.py`, `tests/reference/m4p_ir_baseline.json`, `.github/workflows/rust.yml`,
docs/TESTING.md). `python3 -I tools/bench_advance.py ir --check` runs nine fixed workloads under Callgrind
(`--toggle-collect` on `Simulation::advance`) and fails when, for any workload, the instructions inside `advance` outside libc,
ld.so, libm, libgcc_s and unknown objects, or the `malloc`, `realloc` or `memcpy` call counts, are more than **3.0%** above the
committed baseline `tests/reference/m4p_ir_baseline.json`, or a final-state digest or outcome differs, or a gated count falls to 0.
CI runs it in the Linux job "Simulation instruction counts" (`simulation-ir`) with Rust 1.85.0 and the runner's Valgrind. TESTING says it
is **not a required check unless the owner makes it one** (whether the owner has made it one is a GitHub setting, not read for this note). A decrease of more than the threshold is a notice ("lower the baseline"), not a failure.

**The baseline.** Schema `DOOM-M4P-IR-BASELINE-v1`, `rustc 1.85.0 (4d91de4e4 2025-02-17)`, `valgrind-3.26.0`, `threshold_percent` 3.0.
First committed in `ea507c4b` (2026-11-14 12:32 PST, M4p step 1, "the master Ir baseline"); **re-recorded once**, in `0b675800`
(2026-11-15 14:09 PST, M4p step 3, P6, "baseline re-recorded after O10", which also made `--update-baseline` refuse another
toolchain's build); `git log` on the file and on the tool lists those two commits for the file and, for the tool, `ea507c4b`,
`debb09f8` (2026-11-14, idle gate), `9775d194` (2026-11-14, timing evidence flag), `0b675800` and `c2ae2ac8` (2026-11-15, a vanished count
fails). The baseline was set on the code of M4p's merge (PR #60, merged 2026-11-15, `82e22075`), that is wire 24's code with M4p's
optimisations; it has not been rewritten since. Wires 25 (PR #63, 2026-11-19), 26 (#65, 2026-11-23), 27 (#82, 2026-11-24),
28 (#86, 2026-11-26) and 29 (#89, merged 2026-11-28) and M5a to M5d, M6a part 2 have all been measured against it; none
re-recorded it. The nine workloads and their baseline instruction counts (`ir_advance_excl_libc`) and the number each may reach before 3.0% is exceeded:

| Workload | Baseline Ir | At +3.0% |
| --- | ---: | ---: |
| SYNCHAOS_wire22 | 1,235,898,000 | 1,272,974,940 |
| SCALE2_episode1v2 | 282,363,537 | 290,834,443 |
| MTELE1_wire24 | 4,237,630 | 4,364,759 |
| TFRAG1_wire24 | 7,402,979 | 7,625,068 |
| BVB1_wire24 | 15,143,665 | 15,597,975 |
| M4a_dense64_lift | 1,420,342,299 | 1,462,952,568 |
| M4a_dense64_fight | 930,057,873 | 957,959,609 |
| M4a_gallery_patrol | 144,716,218 | 149,057,705 |
| M4a_corpse_continuation | 3,333,796 | 3,433,810 |

The four smallest workloads run a few million instructions; 3% of the corpse case is 100,014 instructions. Counts are deterministic: the same
build gives the same numbers (step B ran its final head twice: identical).

**What the data says** ("step A" to "step H" are the building steps of wire 30, one row each in the [record's](validation/WIRE30.md#10-the-frozen-wires-the-compile-only-edits-and-the-instruction-counts) measurement table) (the record's section 10 has the tables).
1. The drift of wire 30 is **code placement, not executed work**. A function no wire-30 path touches changed its instruction count because new code in the crate moved rustc's
   code-generation-unit partition or LLVM's inlining decisions: step A (callgrind per function: out-lined `decoration_states`
   +4.7M, `decoration_tics` +1.5M, `IntoIter::drop` +8.9M, `LifeHost::tick_at` +7.2M against `thinkers::run` -7.7M and
   `validate_decoration_at` -3.0M on SYNCHAOS, a wire 22 run that executes no mover code); step F (callgrind per function, base `e51a10b2` against
   head `73be0c63`: every function identical except `thinkers::run` 313,615 to 46,400 and a new out-of-line
   `ThinkerStore<T,S>::run` 0 to 316,706 on `corpse_continuation`, net +49,491 = the whole delta; 1,001,763 to 85,260 and 0 to 1,045,820 on `BVB1`, net +129,311;
   `check_move_from_things`, where the new check sat, 153,959 on both sides). With one codegen unit the drift vanishes (step A: the final code is
   cheaper than the variant-only commit on every row).
2. **Some new work does run on old workloads** but it is small: step B's experiment (the per-actor staging flag in `thinkers.rs`) is worth
   0.10 to 0.25 percentage points per row when removed, and even that mixes executed work with placement (hoisting the flag moved the
   rows up, not down).
3. **A fix by reshaping is not predictable.** Step C's rows went down while code was added (gallery +2.86% to +1.23%); step F's failure was cured by turning
   three `cfg!(test) && ..` expressions into `#[cfg(test)]` statements (ruling D7), which is also the right design, but it was found by bisect, not by reading;
   `#[inline(always)]` on the two `planted` helpers changed nothing (all nine rows identical to the instruction); `#[inline(never)]` on the new functions changed nothing.
4. **The drift accumulates against a baseline that is sixteen days and five wires old (2026-11-15 to 2026-12-01).** The last passing head of wire 29 was at most +2.12%
   (WIRE29 §13), wire 30's step-1 head at most +1.92%, its later heads (the final head's rows are in the [wire 30 record](validation/WIRE30.md#10-the-frozen-wires-the-compile-only-edits-and-the-instruction-counts)) and the tightest margin
   in wire 30's history was 0.39 percentage points on `gallery_patrol` (step A) and 0 (a failure) at `73be0c63`. Whether master `6cab0a3f` itself
   sits near wire 30's first rows was **not measured** (the baseline's own head differs); one release build of `6cab0a3f` and one `ir --check` would show it.

**Options.** Each says what it would hide or cost. None was adopted when this was written; the owner then chose (3) in principle (the ruling above), and the gate and its threshold stay as they are until that pull request.

| Option | What it does | What it would hide | What it costs |
| --- | --- | --- | --- |
| (1) Keep as is | the 3.0% threshold against the 2026-11-15 baseline, every wire measured against it | nothing; but the whole history's drift consumes one budget, so each later wire (31, 32, the session) starts with wire 30's margin, and a failing row (as `73be0c63`) is decided by reading code placement | when a row crosses 3%, either reshape code by bisect until it passes (found by experiment, as in M5c, wire 29, wire 30) or a ruling; AGENTS R5 says stop and report |
| (2) Re-baseline when a wire merges | `ir --update-baseline` from the pinned 1.85.0 build in the merge pull request (TESTING already prescribes it after a reviewed change that lowers counts) | a drift of 2.9% in each of several wires: no single wire fails and the sum is never seen; the baseline's meaning ("master at M4p") is lost, so a regression in one wire can be absorbed by the next re-record | a commit per wire that edits `tests/reference/m4p_ir_baseline.json` (a reference file, which every wire's brief freezes: it needs a standing ruling); a line in each record naming the old and new baseline |
| (3) Measure with one codegen unit | build the gate's examples with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` in CI and the local gate, and record a baseline for it | placement drift (step A's experiment shows the final code cheaper than variant-only on all rows); does not hide executed work | a new baseline (in step A's experiment the CGU=1 builds are themselves +0.58% to +3.59% above the committed baseline on the four rows it reports, so they cannot be compared with the old file); a different binary from the shipped one (no `[profile.release]` in `Cargo.toml`: default 16 units); a longer build (**not measured**); inlining differences with the shipped build are not seen |
| (4) Differential gate | CI builds the merge base and the head in one job and compares them, no baseline file | placement noise between two builds still shows (it is not removed); slow cumulative drift over several pull requests is not seen (as option 2) | a workflow change ("Simulation instruction counts" job: a ruling, since the job's steps and name are preserved), a second build of about a minute (M5d recorded 57 s for the build and 13 s for the check, M5b 65 s for both; the job's limit is 40 minutes) |
| (5) A larger threshold | for example 5% | real regressions up to the new threshold, including executed work on old wires | one line; no baseline change |
| (6) Pin inlining by attributes | `#[inline(always)]` or `(never)` on the functions whose inlining flipped (`ThinkerStore::run` into `thinkers::run`) | nothing; but only the flips seen are cured and the next partition change moves another | attributes in old-wire code (frozen files); step A and the 14:15 PST measurement found no effect from the attributes tried |

Not examined here: a gate on Callgrind's per-function counts of the functions each wire executes (keeps executed-work regressions, ignores out-lining), which would need a new tool.

**Done (2026-12-01), in the pull request after wire 30.** The gate now measures a build made with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`: CI's job "Simulation instruction counts" sets it on its build step (name, place and steps unchanged), `tools/bench_advance.py ir` refuses to check or record any other build (it counts the `*.rcgu.o` objects in each `libdoom_*.rlib` beside the examples; [TESTING](TESTING.md#advance-benchmarks-m4p) has the rule), and the baseline is the new file `tests/reference/m7a_ir_baseline_cgu1.json`, recorded from master `be8bac0` built that way. The threshold is 3.0% as before. `tests/reference/m4p_ir_baseline.json` is unchanged and no longer read. No file under `crates/` changed.

*Method.* Four commits, exported with `git archive` into `~/scratch/j22` (ext4): `6cab0a3f` (master before wire 30), `be8bac0` (master with wire 30), and the wire 30 heads `e51a10b2` and its child `73be0c63` (the head that failed the old gate; its parent passed). Each was built with `cargo +1.85.0 build -p doom-sim --examples --release --locked` three ways, each in an empty target directory: the default profile, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` and `=1`; then each commit's own `bench_advance.py ir` measured the nine workloads (Callgrind 3.26.0, rustc 1.85.0, 2026-12-01 from 22:55 to about 23:16 PST, twelve builds and twelve measurements, every exit 0). Figures are `ir_advance_excl_libc`: instructions, not time. The default build and the explicit 16 gave the same figure on every row at every commit, so one table stands for both. `malloc` and `realloc` calls were the same in all 108 rows and every outcome and digest equals the old baseline's.

*One codegen unit (the gate's build from now on).*

| Workload | `6cab0a3f` | `e51a10b2` | `73be0c63` | `be8bac0` | `73be0c63` − `e51a10b2` | Wire 30 (`6cab0a3f` to `be8bac0`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SYNCHAOS_wire22 | 1,249,082,390 | 1,249,169,202 | 1,249,169,202 | 1,249,169,202 | 0 | +86,812 (+0.01%) |
| SCALE2_episode1v2 | 284,112,773 | 284,238,781 | 284,238,781 | 284,238,781 | 0 | +126,008 (+0.04%) |
| MTELE1_wire24 | 4,285,861 | 4,285,645 | 4,285,645 | 4,285,645 | 0 | -216 (-0.01%) |
| TFRAG1_wire24 | 7,607,975 | 7,615,523 | 7,615,523 | 7,615,523 | 0 | +7,548 (+0.10%) |
| BVB1_wire24 | 15,414,215 | 15,416,302 | 15,416,302 | 15,416,302 | 0 | +2,087 (+0.01%) |
| M4a_dense64_lift | 1,420,566,478 | 1,423,997,890 | 1,423,997,890 | 1,423,993,848 | 0 | +3,427,370 (+0.24%) |
| M4a_dense64_fight | 938,406,880 | 938,996,184 | 938,996,184 | 938,996,184 | 0 | +589,304 (+0.06%) |
| M4a_gallery_patrol | 147,792,495 | 147,906,721 | 147,906,721 | 147,906,721 | 0 | +114,226 (+0.08%) |
| M4a_corpse_continuation | 3,460,570 | 3,460,725 | 3,460,725 | 3,460,725 | 0 | +155 (+0.00%) |

*The default build (what the gate measured before, and what ships).*

| Workload | `6cab0a3f` | `e51a10b2` | `73be0c63` | `be8bac0` | `73be0c63` − `e51a10b2` | Wire 30 (`6cab0a3f` to `be8bac0`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SYNCHAOS_wire22 | 1,241,524,078 | 1,245,599,665 | 1,255,760,229 | 1,257,098,635 | +10,160,564 (+0.82%) | +15,574,557 (+1.25%) |
| SCALE2_episode1v2 | 283,568,900 | 284,702,634 | 286,709,734 | 286,967,662 | +2,007,100 (+0.70%) | +3,398,762 (+1.20%) |
| MTELE1_wire24 | 4,308,557 | 4,309,165 | 4,344,693 | 4,331,690 | +35,528 (+0.82%) | +23,133 (+0.54%) |
| TFRAG1_wire24 | 7,509,019 | 7,543,509 | 7,616,937 | 7,558,851 | +73,428 (+0.97%) | +49,832 (+0.66%) |
| BVB1_wire24 | 15,466,390 | 15,478,843 | 15,608,161 | 15,500,173 | +129,318 (+0.84%) | +33,783 (+0.22%) |
| M4a_dense64_lift | 1,422,968,558 | 1,424,908,726 | 1,430,959,738 | 1,431,442,362 | +6,051,012 (+0.42%) | +8,473,804 (+0.60%) |
| M4a_dense64_fight | 933,953,960 | 938,024,118 | 945,891,765 | 946,827,952 | +7,867,647 (+0.84%) | +12,873,992 (+1.38%) |
| M4a_gallery_patrol | 146,518,792 | 146,997,113 | 148,245,533 | 148,836,193 | +1,248,420 (+0.85%) | +2,317,401 (+1.58%) |
| M4a_corpse_continuation | 3,396,458 | 3,399,238 | 3,448,729 | 3,404,670 | +49,491 (+1.46%) | +8,212 (+0.24%) |

*What the tables show.*
1. **The premise holds.** `73be0c63` added `cfg!(test) && planted(..)` checks that are constant-false in a release build. Under the default build it measures +0.42% to +1.46% above its parent on all nine rows (and +3.07% on BVB1 and +3.45% on corpse_continuation against the old baseline, the recorded failure); under one unit it is identical to its parent on all nine rows, to the instruction.
2. **Wire 30's executed-work cost** on these nine workloads, none of which runs wire 30's new specials, is the last column of the first table: −0.01% to +0.24% (dense64_lift, 3,427,370 instructions), where the default build showed +0.22% to +1.58%. The difference between the two columns is placement.
3. **One unit is not cheaper or dearer in general**: at `be8bac0` it is below the default build on seven rows and above it on two (TFRAG1 +0.75%, corpse_continuation +1.65%). Against the old baseline the one-unit build of `be8bac0` is +0.26% to +3.81%, which is why the old file cannot serve it and a new one was recorded. `memcpy` calls are lower with one unit on every row (at `be8bac0`: SYNCHAOS 1,728,233; SCALE2 376,134; MTELE1 8,325; TFRAG1 13,822; BVB1 33,079; dense64_lift 1,322,866; dense64_fight 1,389,175; gallery_patrol 254,100; corpse_continuation 8,343; default: SYNCHAOS 1,758,633; SCALE2 391,511; MTELE1 8,953; TFRAG1 14,665; BVB1 33,642; dense64_lift 1,361,280; dense64_fight 1,412,016; gallery_patrol 254,536; corpse_continuation 8,407).
4. **`ir_advance_total` is not reproducible between target directories** (it includes libc; two one-unit builds of `be8bac0`, built and run from different directories, differed on five rows by up to 0.13%). It was and stays information only; the gated figures were identical.

*Build time* of the gate's examples at `be8bac0`, each build in an empty target directory on ext4 with crates already downloaded, default and one unit alternately, nothing else running (2026-12-01, about 23:16 to 23:22 PST; wall seconds; the 1-minute load was 3.7 when the first began, left by the measurements before it):

| Run | Default profile | One codegen unit |
| --- | ---: | ---: |
| 1 | 51.4 s | 63.3 s |
| 2 | 52.3 s | 64.5 s |
| 3 | 55.0 s | 94.0 s |

The third one-unit build took half as long again as the other two; why was not established. The twelve builds of the method above, one after another on the same machine while this pull request's files were being edited, took 52.8 to 53.4 s (default), 62.4 to 68.5 s (explicit 16, run first, crates not yet in the page cache) and 71.5 to 82.0 s (one unit). CI's build time was not measured here; it is in the job's step times.

*What the gate no longer tells.* Its binary is not the shipped binary: the workspace sets no `[profile.release]`, so `cargo build --release`, `doom-play` and the timing harness use the default split. A change that costs instructions only through the default build's partition or inlining (as `73be0c63` did, about 1% on these rows) now passes unseen, and nothing in CI measures the shipped build's instruction counts. The gate answers one question: does the simulation, compiled whole, execute more than 3.0% more instructions than master did at `be8bac0`. Timing ([M4P](validation/M4P.md)) is still the only measure of the shipped build's speed. *Not done:* no workload was added for wire 30's own paths; the shipped profile was not changed; whether the check is required on GitHub was not read or changed.

**J23. A wrong citation in a file on master (corrected).**
- `crates/doom-sim/src/use_lines.rs` (the doc comment of `shoot_special_line`) cited `p_map.c:907-908` for the `P_ShootSpecialLine` call in `PTR_ShootTraverse`. The call is at p_map.c:919-920 (`if (li->special) P_ShootSpecialLine (shootthing, li);`). The wire 30 file `tools/reference/wire30_wad.py` copied the error and now cites 919-920. The file is on master and the comment is not a behaviour, so the pull request did not edit it before the ruling. **Choice put to the owner:** correct the comment in this pull request (one line, a master file), or leave it for the next edit of the file.
- *Sign-off:* correct it now (owner, 2026-12-01). Done: the comment cites p_map.c:919-920. It is a comment-only edit to an existing file and is listed with the compile-only edits in the [record](validation/WIRE30.md#10-the-frozen-wires-the-compile-only-edits-and-the-instruction-counts).

**Minor choices that need no sign-off but are recorded here so that nothing is silent** (Rust-only or presentation details): plat 14's reachable top is the saturation clamp 32,767 because "S1 14 adds 32 to whatever floor it finds" has no tighter static bound; a monster's crossing of a W1 10 is cleared by staging the tic's `Crossed` events after the actor's turn (`stage_clears`), so later thinkers of the pass read 0, as the C does (p_spec.c:528, 579-583); the golden's `I` rows gained a `game_mode` column and the schema name stays `DOOM-WIRE30-STATE-v1` (the file is new in this pull request); `wire30_state.txt` has `T` rows for the pinned refusal tics; the load-probe example `episode2_wire30_admission` prints counts and refusal names only; a crusher is a real `SectorThinker::Ceiling` (ruling D1) and the compile-only edits to existing files are listed in the [wire 30 record](validation/WIRE30.md#10-the-frozen-wires-the-compile-only-edits-and-the-instruction-counts) (rulings D1, R2).

### The `gamemode` census (ruling R3)

**Command** (in `linuxdoom-1.10/`; run again on 2026-12-01 America/Los_Angeles, the same 34 hits; rows 314, 187, 193 and 222 re-read on 2026-12-02 for wire 31, see the notes after the table):

```sh
grep -n 'gamemode\|gamemission\|\bshareware\b\|\bregistered\b\|\bcommercial\b\|\bretail\b\|pack_tnt\|pack_plut\|indetermined' p_*.c g_game.c
```

**What it finds.** 34 hits in these files: 5 are comments (p_switch.c:50 and 71, p_user.c:310, p_setup.c:317, g_game.c:1397)
and 29 are lines that read `gamemode` or a mode name, listed below as 26 rows (g_game.c:458-460 is one condition; p_switch.c:115
and 118 are one `if`/`else`). No file among them reads `gamemission` (a pack's name is tested only through `pack_tnt` and `pack_plut` at
g_game.c:459-460). The ruling's scope is `p_*.c` and `g_game.c`. The other files that read `gamemode` (lines matching
`gamemode` by `grep -c`: d_main.c 23, wi_stuff.c 16, m_menu.c 8, st_stuff.c 6, f_finale.c 4, hu_stuff.c 2, and one each in
doomstat.c, i_sound.c, r_draw.c and s_sound.c: 63 in all) are start-up, the intermission, the menus, the status bar, the finale, the
HUD, the sound and the drawing, not play code, and are the session's and the renderer's to list.

**Wire 30 admits registered and retail only** (the constructor refuses the other three modes, `Wire30Stop::GameMode`, J6).
`GameMode_t` is shareware 0, registered 1, commercial 2, retail 3, indetermined 4 (doomdef.h:38-47); the pack enumeration is
doom 0, doom2 1, `pack_tnt` 2, `pack_plut` 3 (doomdef.h:49-57), so `gamemode == pack_plut` is true for retail (Q-g_game-458's
reading: `pack_plut` has the same value as `retail`). "Both" below means the two admitted modes. The mode is a simulation input
(`actors.game_mode` in DSIM46, ruling R3).

| Site | What the C does | Registered under wire 30 | Retail under wire 30 | Status |
| --- | --- | --- | --- | --- |
| p_switch.c:113-119 (`P_InitSwitchList`) | `episode` 1; 2 if registered; 3 if commercial; keeps `alphSwitchList` entries with `episode <=` it (p_switch.c:130, 144-145); retail falls through to episode 1 | 29 pairs: episode 1 plus `SW1BLUE` to `SW1WOOD` (`lines::switch_pairs`) | 19 pairs: the shareware list | handled: genuine SWBLUE/SWBLUER, SWE2/SWE2R, D2BLUE/D2BLUER and SW63/SW63R equal to Rust at every capture; `swmode` and `swmode63` caught on all eight |
| p_doors.c:575 (`P_InitSlidingDoorFrames`) | Doom II sliding doors only | - | - | not reachable: inside `#if 0` (p_doors.c:557-764, "abandoned to the mists of time"), not compiled; its one call, p_spec.c:1361, is commented out |
| p_doors.c:721 (`EV_SlidingDoor`) | Doom II only | - | - | not reachable: the same `#if 0`; its call, p_switch.c:343, is commented out |
| p_user.c:298 (weapon change) | key 3 selects the super shotgun in commercial | false: no substitution | same | handled (same in both): the simulation takes the selection as made (weapons.rs:627-630 is the comment; the code is the `owned(w)` test at 637-639) |
| p_user.c:314 (weapon change) | plasma and BFG cannot be selected in shareware | true (not shareware); plasma and BFG are never owned under wire 30 (no pickup admitted: doomednums 2004 and 2006 are refused at load, spawning.rs:597; a carried start refuses weapons beyond Episode 1's, carried_start.rs:173-175), so the selection is ignored as `weaponowned` is false | same | handled, and not reachable with proof under wire 30; wire 31 (`PlayerMonstersEpisode2V2`) owns the plasma rifle: `weapons.rs` `weapon_change` takes the selection of an owned rifle, the test `gamemode != shareware` is true in both admitted modes, and the BFG is never owned (the owned mask 0xbf); proved by `BERTOGL` and `PLASOUT` in both modes (wire 31, 2026-12-02) |
| p_inter.c:410 (`P_TouchSpecialThing`, `SPR_MEGA`) | the megasphere does nothing outside commercial | - | - | not reachable: `MT_MEGA` (doomednum 83) is not an admitted type and is refused at load (spawning.rs:597; episode1.rs:27-32) |
| p_enemy.c:1616 (`A_BossDeath` entry) | commercial: map 7, Mancubus and Arachnotron; otherwise by `gameepisode` | false: the non-commercial branch (boss.rs:8-19) | same | handled for the mode (same in both); the episode 2 branch (Cyberdemon, E2M8) is wire 32's (K2): no Cyberdemon is admitted under wire 30 and the simulation has no episode (J12) |
| p_enemy.c:1708 (`A_BossDeath` victory) | commercial: tags 666 and 667; otherwise by episode | false (boss.rs) | same | handled (same in both); episode 2 is wire 32 |
| p_enemy.c:1999 (`A_PlayerScream`) | `sfx_pdiehi` in commercial below -50 health | false: always `sfx_pldeth` (lifecycle.rs:1730-1745; wire 25 and later) | same | handled (same in both) |
| p_setup.c:318 (`P_LoadThings`) | outside commercial the loop ends at the first of ten Doom II types (p_setup.c:318-337) | true: truncation (spawning.rs:23-30, 507-512; wire 25 and later) | same | handled (same in both) |
| p_setup.c:628 (`P_SetupLevel` lump name) | commercial `MAPxx`, otherwise `E<episode>M<map>` | `ExMy`: the caller parses the map (the simulation takes a `Map`); the harness loads `E2M<map>` (wire30_genuine_tests.rs, `level`) | same | handled by the caller; the session's episode is pull request 5's |
| p_pspr.c:187 (`P_CheckAmmo`) | plasma preferred unless shareware | plasma never owned (weapons.rs:413-415 is the comment; the Episode 1 policy gives neither plasma, BFG nor the super shotgun) | same | not reachable with proof under wire 30; wire 31 reads it: `P_CheckAmmo` takes the rifle first when it is owned and has a cell (`weapons.rs`, `test_ammo`), `gamemode != shareware` is true in both modes; proved by `PLASOUT` and `PLASDRY` (registered) and `PLASDRYR` (retail), wire 31, 2026-12-02 |
| p_pspr.c:193 (`P_CheckAmmo`) | super shotgun in commercial | false; never owned | same | handled (same in both, wires 30 and 31) |
| p_pspr.c:222 (`P_CheckAmmo`) | BFG unless shareware | BFG never owned | same | not reachable with proof under wires 30 and 31 (the BFG is not placed in Episode 2 and the owned mask refuses it; the BFG is not built) |
| g_game.c:458-468 (`G_DoLoadLevel`; the test is at 458-460) | commercial, `pack_tnt` or `pack_plut` (= 3 = `retail`): `SKY3`, `SKY1` or `SKY2` by map | `skytexture` stays `SKY2` (set by `G_InitNew`, line 1464 on) | `SKY1` (Q-g_game-458) | not reachable in the simulation: `skytexture` is read only by r_data.c, r_plane.c, r_sky.c and g_game.c (grep: no `p_*.c` file), never by play code; owned by pull request 5 (the sky by mode, K2, section 10 step 3); the Rust renderer refuses episode 2 (doom-render lib.rs:323-330) |
| g_game.c:1012 (`G_SecretExitLevel`) | commercial without MAP31: no secret exit | `secretexit = true` (line_triggers.rs:268-276; use_lines special 51) | same | handled (same in both) |
| g_game.c:1033 (`G_DoCompleted`) | outside commercial: map 8 -> victory, map 9 -> `didsecret` | - | - | not reachable in the simulation: `G_DoCompleted` is the session's (doom-game); the simulation emits the exit event only; same in both modes; pull request 5 owns Episode 2's chain |
| g_game.c:1047 (`G_DoCompleted`) | the same test again (victory on map 8) | - | - | as above |
| g_game.c:1055 (`G_DoCompleted`) | the same again (`didsecret` on map 9) | - | - | as above |
| g_game.c:1069 (`G_DoCompleted`) | commercial next-map table, otherwise Doom 1's (E2M9 -> E2M6) | - | - | as above (same in both) |
| g_game.c:1116 (`G_DoCompleted`) | `cpars` in commercial, otherwise `pars[episode][map]` | - | - | as above (same in both) |
| g_game.c:1154 (`G_WorldDone`) | commercial finales after maps 6, 11, 20, 30, 15, 31 | - | - | as above (session; non-commercial in both) |
| g_game.c:1389 (`G_InitNew`) | retail: `episode` at most 4 | - | - | not reachable in the simulation (no episode): episode 2 passes in both modes; pull request 5 (`--episode`, K9) |
| g_game.c:1394 (`G_InitNew`) | shareware: episode 1 only | - | - | as above (shareware is refused at construction anyway) |
| g_game.c:1411 (`G_InitNew`) | outside commercial the map is clamped to 9 | the constructor refuses a map number outside 1 to 9 (player_monsters.rs:52 and 367, reached through `episode1_v2_with`; read) | same | handled: a refusal where the C would clamp a value the session never gives |
| g_game.c:1455 (`G_InitNew`) | commercial sky by map, otherwise by episode (`SKY2` for episode 2) | - | - | not reachable in the simulation (renderer only); pull request 5 |

**What the table shows.** No row is a silent difference. Every read either takes the same branch in both admitted modes and the
simulation follows that branch (handled), or cannot be reached from the simulation (code that is not compiled, a thing or weapon the
profile does not admit, the session's or the renderer's code), or is the switch list, which the simulation follows per mode and
proves with genuine items in both. Three rows stand on a refusal of the profile and are re-read when their wire lands: the BFG rows
(the BFG is not in Episode 2; wire 31 re-read the plasma rows and admitted the rifle), the `A_BossDeath` rows (wire 32), and the level chain and sky rows (pull request 5). Noted although it is not a
`gamemode` read: the boss death on map 8 reads `gameepisode` (p_enemy.c:1627-1643, 1729); a wire 30 simulation on map 8 follows
episode 1's rule (boss.rs), which is right for E1M8 and wrong for E2M8 only if a caller loads E2M8 under wire 30; the harness
asserts map is not 8 (J12).

### Wire 31: step plan, and choices taken without a ruling (L1 onward)

Written on 2026-12-02 (America/Los_Angeles) at the start of pull request 3 (wire 31, "Things"), from master `27cfea84`, before any code. The scope is [§10](#10-step-plan-and-size)'s "Pull request 3, wire 31"; everything the original does in that scope is in. Wires 1 to 30 and their formats are frozen. A choice the rulings do not cover is written below as a numbered decision with the prefix L (K, D, R and J are taken) **when it is taken**, with its C citation, for the owner's sign-off at the final report; a choice that would change a format, a frozen wire or a ruling stops the work instead.

**Step plan.** Each step is compared with the genuine engine on synthetic items before the next and reaches the pull request's branch only when every gate passes.

| Step | What | Evidence it owes |
| ---: | --- | --- |
| 1 | The profile (policy 31, wire 30's successor), `DSIM` 47 with every field steps 2 to 7 need decided before any capture is pinned (cells and the rifle, the six cards, the powers and the fixed colour map, the new thing types and a hanging thing's height, pickup message codes), its independent encoder over the `e2` dumps and the golden file; temporary typed refusals for what later steps build | the 13 Phase 1 items of this scope projected and their `V` rows caught by the encoder; the reader reads every genuine capture; a self-test that the comparison can fail |
| 2 | Cells (2047, 17, the backpack's share), the plasma rifle (2004): pickup, key 6, `A_FirePlasma`, `MT_PLASMA`, the refire and flash, `P_CheckAmmo`'s whole order with its mode reads (p_pspr.c:161-240, p_user.c:307-318) | `PLASFIRE`, `PLASOUT`, `PLASKEY`, `CELLS2`, `CELLS4`, `CELLS0` and their faults; new items for what Phase 1 left out: the rifle run out of cells with fire held, the switch on cells from 0, a second rifle; registered and retail where they differ |
| 3 | Skull keys held, in the state and the reader (38, 39, 40); a held key picked up again (Q-p_inter-421b) | `KEYSKULL`, `KEYBOTH` and their faults; new items for the locks 27, 28, 32 and 33 and a second skull of a held colour |
| 4 | Berserk (2023) and invulnerability (2022): the powers in the state, `A_Punch`, the fist and chainsaw toggle, damage under invulnerability, the fixed colour map and the palette in play | `BERSERK`, `INVUL` and their faults; new items for the toggle (Q-p_user-290) and the mid-change case (Q-p_inter-499) |
| 5 | Decorations: the 27 types in the lists, thing 23's removal, hanging things (spawn at the ceiling, `P_ZMovement` every tic, pushed down by a ceiling) and the load fit rule for them | `HANGING`, `HANGDOOR`, `DEADSOUL` and their faults; a new item for a moving floor under a fallen hanging thing |
| 6 | Presentation: the new sprites (our own art), the eight pickup messages, the status bar (arms digit 6, cells, skull boxes, the god face, the berserk tint), the inverse colour map | the rendered items' frames (`KEYBOTH`, `INVUL`) against the Rust frames; a picture or animation from a committed script |
| 7 | Carried over (J14): under wire 31 plats 20 and 22 refuse at the first read of the never-written `low` | one new genuine item with its planted fault; wires 23 to 30 keep H7 |
| 8 | Fuzz for the new reader, mutation testing in two passes, the independent read, the documents (the quirk rows, the roadmap's stricter-rule list, the `gamemode` census rows that wire 31 owns) and the record `docs/validation/WIRE31.md` | the record's figures from a fresh work folder at the final code |

**Choices taken (L).**

**L1. What the `DSIM` 47 reader checks of a wire 31 thing before its step.**
- *C:* each of the 35 new thing types is spawned by `P_SpawnMapThing` with its `mobjinfo` record (p_mobj.c:708-797, 480-534): a pickup at its floor in its spawn state, a hanging decoration (`MF_SPAWNCEILING`, info.c) at `ceilingz - height` (p_mobj.c:778-781, 524-525), thing 23 removed at its first state change (S_NULL, p_mobj.c:62-66), and the plasma ball (`MT_PLASMA`, info.c) is fired by `A_FirePlasma` (p_pspr.c:578-589).
- *Original:* every field of these actors follows from those rules.
- *Port:* at step 1 the reader admits such an actor by its type and by a state on its spawn or death chain (`things::reader_admits`), counts the eight pickups and the 27 decorations in the frame's bounds (`Episode1Bounds::from_thing_records_wire31`) and invulnerability and berserk among the counted items, but does not yet apply a pickup's or a decoration's field rules (height, flags, tics, `z`) to them: the existing rules name the Episode 1 types only. Steps 2 to 5 add those rules with each thing's role, without changing the format.
- *Why:* the field rules belong with the behaviour that sets the fields (the pickup, the hanging thing's `P_ZMovement`); written now they would be guesses the steps rewrite. The simulation refuses every such thing at load meanwhile (`Wire31Pending::Thing`), so no capture of the port carries one; only genuine-encoded captures do.
- *Evidence:* run, local (not committed): all 2,648 genuine-encoded `DSIM` 47 captures of the 13 items are read; Rust-only `wire31_tests` cover the reader's own rules.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L2. How `DSIM` 47 records `A_FirePlasma`'s flash draw.**
- *C:* `A_FirePlasma` takes a cell, then sets the flash to `flashstate + (P_Random() & 1)` before `P_SpawnPlayerMissile (MT_PLASMA)` (p_pspr.c:577-589); the draw is a gameplay `P_Random`.
- *Original:* the draw moves the random index; nothing records it.
- *Port:* the draw is recorded as the weapon event "random" (`WeaponEvent::Random`) with kind 0 and the drawn value, the form the fist's damage draw already uses (kind 0, `weapons::punch_shot`); the `DSIM` 47 reader admits it as it admits that one (kinds 0 to 2). No event kind and no format field is added.
- *Why:* events are evidence the reader checks for shape, not part of the state digest compared with the genuine engine (`wire31_genuine_tests::checked` keeps only the sound events); a new kind would widen the event vocabulary that `DSIM` 47 fixed at step 1.
- *Evidence:* run, local: `PLASFIRE`, `PLASOUT`, `PLASKEY`, `PLASDRY`, `PLASDRYR` and `PLASPACK` equal the genuine engine at every capture, and every Rust capture is read by the `DSIM` 47 reader; the planted fault `plasflash` (no draw) is caught at capture 45 of `PLASFIRE`, the variant's capture.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L3. What the `DSIM` 47 reader checks of a skull key and of a held one (L1's remainder for step 3).**
- *C:* the skull keys are `MF_SPECIAL|MF_NOTDMATCH` with the keycards' spawn loop of two 10-tic states and no action (info.c:970-975, 2408-2482); their pickup is the keycards' with indices 3 to 5 (p_inter.c:444-466; `P_GiveCard`, 274-283), and a lock reads the card or the skull of its colour (p_doors.c:369-410). `cards` is cleared at a level's end (g_game.c:786) and by `G_PlayerReborn` (g_game.c:815); outside deathmatch (p_mobj.c:688-691) only a pickup sets it.
- *Original:* a skull actor's fields follow from those rules; `cards[3..5]` are 0 or 1.
- *Port:* a skull actor is read under the keycard pickup rules (`world_pickups::kind_for` admits the three under wire 31: the state on its own spawn loop, the sprite, the flags, the height, the floor span), no longer by step 1's type-and-state admission. A held skull is the keycards' rule: each of `cards.3` to `.5` is 0 or 1 (step 1), with no rule tying a held key to a key the map places, as `DSIM` 39's keycards have none. The pickup events admit `SPR_BSKU`, `SPR_YSKU`, `SPR_RSKU`, card indices 3 to 5 and messages 34 to 36. No format change.
- *Why:* the skull's rules are the keycard's in the C, so the reader reuses them; a placement rule for the skulls alone would make the reader stricter for them than for the keycards, for no source rule the keycards lack.
- *Evidence:* run, local: `KEYSKULL`, `KEYBOTH`, `KEYLOCK` and `KEYRED` equal the genuine engine at every capture and every Rust capture, events included, is read by the `DSIM` 47 reader; Rust-only `the_dsim47_reader_holds_the_skull_keys` (another type's state and the flags without `MF_NOTDMATCH` refused).
- *Sign-off:* signed as written (owner, 2026-12-03).

**L4. Strength counted up from `INT_MAX`.**
- *C:* a live `P_PlayerThink` runs `if (player->powers[pw_strength]) player->powers[pw_strength]++;` with no bound (p_user.c:339-340); `P_GivePower` sets it to 1 (p_inter.c:319-323) and only a level's end or a reborn clears it (g_game.c:785, 815). From `INT_MAX` the `++` is a signed overflow, which C leaves undefined.
- *Original:* undefined; reaching it takes 2,147,483,646 live tics on one level after a berserk pack (about 708 days at 35 tics a second).
- *Port:* wire 31 admits any strength from 0 to `INT_MAX` (`episode1::validate_powers_for`, the `DSIM` 47 reader's bound from step 1); a live think whose strength is `INT_MAX` is refused before any write with `SimError::Wire31Stop(Wire31Stop::StrengthOverflow)`, the state of the tic before kept (the tic's staged plan is not committed). A dead player's think never counts (p_user.c:258-262), so it is never refused for this.
- *Why:* ruling K6's rule for what the original leaves undefined: a typed refusal at the tic rather than a chosen wrap or saturation that would pass for the original.
- *Evidence:* Rust-only `strength_at_int_max_refuses_the_tic` (from `INT_MAX - 1` the tic reaches `INT_MAX` and is read by `DSIM` 47; from `INT_MAX` the refusal, with the canonical bytes unchanged).
- *Sign-off:* signed as written (owner, 2026-12-03).

**L5. Damage of 1,000 or more to an invulnerable player.**
- *C:* `P_DamageMobj` ignores a player's damage when `damage < 1000` and invulnerability (or the god cheat) is set, after the sector-11 cap (p_inter.c:837-852); 1,000 or more goes through. Only `PIT_StompThing`'s 10,000 exceeds 1,000 (p_map.c:105), and a player is stomped only by a monster on map 30 (p_map.c:102-103) or by another player.
- *Original:* in single-player Doom 1 no damage of 1,000 or more reaches a player; the largest is a few hundred.
- *Port:* every damage request keeps the bound 0 to 1,000 under every policy (`CombatError::Damage` above it; combat.rs's three request checks); a telefrag whose victim is the player is refused (`DamagePlan::telefrag`). The test is the C's: invulnerable below 1,000 (after the cap), not at 1,000 (`things::invulnerable`). Nothing can differ silently: a request the port cannot follow is refused, typed.
- *Why:* the existing bound already refuses what single-player Doom 1 never produces; writing a separate path for it would be untestable against the genuine engine.
- *Evidence:* Rust-only `invulnerability_ignores_damage_below_1000_only` (999 ignored, 1,000 not; no power or wire 30: never); `INVHIT` and `INVUL` equal the genuine engine with sector damage, blast, bites and fireballs on an invulnerable player.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L6. What the `DSIM` 47 reader checks of invulnerability, berserk and the berserk punch (L1's remainder for step 4).**
- *C:* `MT_INV` is `MF_SPECIAL|MF_COUNTITEM` with a loop of four 6-tic states, `MT_MISC13` the same flags with one state of no end (info.c:984-988, 2564-2615); `P_GivePower` always gives `INVULNTICS` and, after `P_GiveBody (player, 100)`, strength 1 (p_inter.c:229-242, 294-298, 319-323); messages `GOTINVUL` and `GOTBERSERK` (p_inter.c:491, 498); `A_Punch` deals `(P_Random()%10+1)<<1`, times 10 with strength (p_pspr.c:476-479).
- *Original:* those fields and events follow from those rules.
- *Port:* the two actors are read under the pickup rules of their roles (`world_pickups::kind_for`: state, sprite, flags, height, floor span), no longer by step 1's admission. Pickup events admit `SPR_PINV` and `SPR_PSTR`, messages 37 and 38, and `P_GivePower` events for powers 0 (before 0 to 1,050, after 1,050, accepted) and 1 (before 0 or more, after 1, accepted); the `P_GiveBody` event is the existing one. A shot event's damage may also be 20 to 200 by 20 under `DSIM` 47, without tying it to the player's strength (the event check sees no player state, as for every earlier damage rule). No format change.
- *Why:* the rules of the roles are the C's; tying a punch's damage to strength would need the event check to read the player block, which no earlier event rule does.
- *Evidence:* run, local: `INVUL`, `BERSERK`, `BERTOGL`, `BERMID`, `BERMIDR`, `INVHIT` and `BERDIE` equal the genuine engine at every capture and every Rust capture, events included, is read; Rust-only `the_dsim47_reader_holds_invulnerability_and_berserk` (another type's state and the flags without `MF_COUNTITEM` refused, the pickup capture read). The planted `berserkx` (a punch of 4 to 40 by 4) is refused by the reader as well as caught at its capture.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L7. The load fit rule for the 27 decorations.**
- *C:* `P_SpawnMapThing` spawns a decoration with no fit test: on the floor, or a hanging one (`MF_SPAWNCEILING`) at `ceilingz - height` (p_mobj.c:779-782, 519-527), however low the sector. A hanging one below its floor stays there: each tic `P_ZMovement` (p_mobj.c:428-431) puts it on the floor (283-311) and back under the ceiling (328-335). Defined, not undefined.
- *Original:* such a map loads and plays; the body hangs through the floor.
- *Port:* under wire 31 a decoration is exempt from `MapScaleError::Fit`, as a monster is from wire 29 on, under the same condition that its sector's floor is not above its ceiling (`spawning.rs`, the load only). A decoration in a sector whose floor is above its ceiling is still refused at load: that rule is stricter than the C and is listed in ROADMAP's "Load rules stricter than the original". Wire 31's pickups and weapons keep the fit test, also listed there.
- *Why:* the monsters' exemption already carries the condition, and no genuine item or Episode 2 map places a thing in an inverted sector; the exemption follows the C everywhere else.
- *Evidence:* run, local: `HANGLOW` (bodies 61 and 50 in a sector 48 high, spawned 4 and 36 units below their floor) equals the genuine engine at every capture; its planted `spawnfit` (a ceiling spawn kept above the floor, p_mobj.c:525) is caught at capture 0.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L8. V′ case (f): a hanging body below its floor.**
- *C:* a hanging body pushed down by a lowered ceiling (p_map.c:548-552) or spawned in a low sector stays below its floor with its top at its ceiling; neither a rising ceiling nor a floor lifts it (p_map.c:542-552), until its own `P_ZMovement` finds room and puts it on the floor (p_mobj.c:283-311). A lowering floor carries it only from a step that lands exactly on its `z`: `P_ThingHeightClip` tests `z == floorz` before the step (p_map.c:534, 542-545), so a step past `z` leaves the body above its floor, where a no-gravity body stays (`P_ZMovement` moves it only at or below its floor or with its top above its ceiling, p_mobj.c:284-311, 328-335). The port follows this general rule (`planes.rs` `height_clip`, `multisector.rs` `move_z`); the items' floors move 1 unit a tic (`FLOORSPEED`, p_spec.h:600) between integral heights, so their steps land on `z`.
- *Original:* the states `z < floorz`, `z + height <= ceilingz` are reached on any map with a hanging body under a door or crusher whose ceiling steps past the body's bottom at the floor (an odd ceiling height with the movers' even speeds).
- *Port:* V′ gains case (f), tried after (e): `MF_SPAWNCEILING|MF_NOGRAVITY`, not shootable, `z < floor`, top at or under the ceiling (`player_map_scale::v_prime_case`). Cases (a) to (e) are unchanged and (f) is reached only where every earlier wire refused; only wire 31 admits a type with those flags. The per-tic decoration witness and the `DSIM` 47 reader admit a hanging decoration's `z` by the same rule (`things::z_admitted`); a top above the ceiling off the floor is refused, a state the original never shows.
- *Why:* the case is the C's exact state; widening case (c)'s Δ would also admit monsters below their floor, which the original never leaves there.
- *Evidence:* run, local: `HANGFALL` (a closing door pushes body 60 to 65 units below its floor; it lands at the reopening and rides a lowering and a rising floor), `HANGCRSH` (a fast crusher pushes bodies 52 and 63 down to 58 below, then they lie on the floor under it) and `HANGLOW` equal the genuine engine at every capture; planted `zbelow` (p_mobj.c:428) is caught at captures 108 and 88, `nopush` (p_map.c:550) at captures 17 and 26 and then refused by V′; Rust-only `a_hanging_body_below_its_floor_is_v_prime_case_f`.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L9. The 27 decorations' role, the reader's field rules (L1's remainder for step 5) and the end of the temporary refusals.**
- *C:* the 27 types have health 1000, radius 16 or 20, no action, flags 0, `MF_SOLID`, or `MF_SPAWNCEILING|MF_NOGRAVITY` with or without `MF_SOLID`, height 16 on the floor or 52, 68 and 84 hanging, and a spawn state that holds (-1 tics), loops (things 29, 36, 41, 45, 55 to 57, 49 and 63) or ends in `S_NULL` (thing 23 after 6 tics) (info.c, investigation section 3.7). No path they take reads the game mode (p_mobj.c, p_map.c, info.c; p_doors.c's two reads, 575 and 721, are Doom II's sliding doors).
- *Original:* each actor's fields follow from those rules.
- *Port:* the 27 take the E1M1 decoration role under wire 31 (`things::decoration`, checked against that shape by `things::decoration_definition` at type admission): spawn state, the per-tic witness, the registry's state roles and the `DSIM` 47 reader's decoration rules (flags, height, health, the spawn loop and its tics, `z` by L8's rule, `momz` 0, the spawnpoint), each reached only where a wire 30 type would have failed. Thing 23 after its `S_NULL` is read as the barrel's removal is: pending removal, the state sentinel, `tics` 0. The reader also admits the state changes of the nine looping decorations in the events. `Wire31Pending` (its last variant, `Thing`) and `things::reader_admits` are removed: every wire 31 actor is read by its role's rules. No format change; every step 5 item is registered, as nothing in this step's code reads the mode.
- *Why:* the decorations' rules already exist for E1M1's, which have the same shape apart from the hanging flags; reusing the role keeps one witness and one reader rule for every decoration.
- *Evidence:* run, local, at the step that wrote this decision (the golden has since grown; the final totals are in the [wire 31 record](validation/WIRE31.md#3-the-genuine-items-against-the-rust-simulation)): all 29 items of `wire31_state.txt` (7,895 captures) equal the genuine engine at every capture and every Rust capture is read by the `DSIM` 47 reader; `ALL27` places the 27 types (planted `twitch`, info.c:1025, caught at capture 1); `HANGING`, `HANGDOOR`, `DEADSOUL` run whole and their planted `spawnceil`, `hangfloor` and `soulnull` are caught at captures 0, 25 and 5 (`soulnull`'s loop is also refused by the reader); `HANGSHOT` and `TELEHANG` cover a solid body blocking the player at any height, bullets and a blast passing it, fireballs exploding on another, an imp walking round it and a player teleported onto one (planted `misspass` and `solidpass` caught at 209, 20 and 52); Rust-only `the_dsim47_reader_holds_the_decorations`.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L10. Episode 2 in the renderer for wire 31's frames, with the sky by game mode.**
- *C:* `G_InitNew` sets `skytexture` to `SKY2` for episode 2 (g_game.c:1466-1478); `G_DoLoadLevel` then, when `gamemode` equals `commercial`, `pack_tnt` or `pack_plut`, sets `SKY3` and, below map 12, `SKY1` (g_game.c:458-468). `retail` and `pack_plut` are both 3 in their enums (doomdef.h:38-57), so a retail game's Episode 2 has the sky `SKY1` (Q-g_game-458). Shareware never reaches episode 2 (g_game.c:1393-1397). No other presentation file read in this step (r_things.c, r_plane.c, r_data.c, st_stuff.c's palette, face, arms and key boxes, hu_stuff.c's messages) reads `gamemode` outside the cheats, the chat and the automap title.
- *Original:* registered and retail Episode 2 differ on screen only in the sky.
- *Port:* `Level::load` still refuses any episode but 1 (`ResourceError::SkyEpisode`), so the session and doom-play are unchanged; `Level::load_episode2` (the same body) and `Resources::select_episode2_sky` (`SKY2`, in retail `SKY3` looked up and then `SKY1`, shareware refused) serve wire 31's frame comparisons only. The tic's sound draws of `M_Random` are taken from the genuine Q row, a declared fixture projection as `tests/m6a_display.rs` takes them (doom-sound depends on doom-render, and the session's Episode 2 is pull request 5's).
- *Why:* the session's episode choice, its saved state and its music are pull request 5's; the frame comparisons need only the level, the sky and the display.
- *Evidence:* run, local and in CI: `wire31_frames_tests` compares all 2,567 frames of nine items (`E2START`, `E2STARTR`, `KEYBOTH`, `INVUL`, `PLASVIS`, `ALL27`, `GODVIS`, `BERVIS`, `MSGVIS`) with the genuine streams of `tools/reference/wire31_frames.py` (four pinned to `e2_genuine.txt`); the planted `sky2` and `plut` are caught at tic 0 of `E2START` and `E2STARTR`, and ten other presentation faults at their variants' frames (13 rows).
- *Sign-off:* signed as written (owner, 2026-12-03).

**L11. A display state holding a wire 31 message.**
- *C:* `player->message` points at one of the `d_englsh.h` texts; the eight wire 31 pickups set `GOTPLASMA`, `GOTCELL`, `GOTCELLBOX`, the three skull texts, `GOTINVUL` and `GOTBERSERK` (p_inter.c:447-633; d_englsh.h:92-97, 108-109, 118).
- *Original:* no saved display state exists; the message is a pointer.
- *Port:* the display shows the eight texts (`hu_stuff::message_text`). The `DDSP` display state's message table (`ALL_MESSAGES`, 31 entries) is not extended: a state whose stored message is one of the eight encodes its code and is refused at decode as `StateDecodeError::Invalid("stored")`. No format changes; a session that saves Episode 2 is pull request 5's, which extends the table under a new version.
- *Why:* extending the table now would change a frozen format's accepted set without a version; a typed refusal cannot pass for a restored state.
- *Evidence:* run, local and in CI: at the end of each of the nine items `wire31_frames_tests` encodes the state and requires the refusal exactly when the stored message is a wire 31 one.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L12. Leaving a level with powers, a key and the rifle: the two-level item `CARRY`.**
- *C:* `G_PlayerFinishLevel` clears the powers, the cards, `MF_SHADOW`, `extralight`, `fixedcolormap`, `damagecount` and `bonuscount` and keeps the rest (g_game.c:779-792); `P_SpawnPlayer` clears the two counts, `extralight` and `fixedcolormap` again and `P_SetupPsprites` brings up the ready weapon (p_mobj.c:675-686, p_pspr.c:831-842), so only the powers and the cards depend on `G_PlayerFinishLevel` alone. During the intermission `WI_checkForAccelerate` rewrites `attackdown` and `usedown` every tic (wi_stuff.c:1470-1498).
- *Original:* the next level's player has the weapons, ammunition, health, armour and backpack of the exit, no power, key or colour map, and the latches of the last intermission tic.
- *Port:* `wire31_genuine_tests::carry_play` loads E2M2 with `Simulation::level_finish`'s carried start (its `P_Random` index asserted equal to the genuine load's) and the two latches taken from the golden's `L` row, which `tools/reference/wire31_carry.py` reads from the genuine session's `C` row of the tic before the load: the intermission is the session layer's, not the simulation's (the same projection as `tests/wire26_chain.rs`). The DSIM47 encoder admits a carried plasma rifle in the start group, as the reader has since step 1. The variants `keepstr` (g_game.c:785) and `keepcard` (786) are matched in the test by giving the loaded player the first level's strength or cards: `CarriedStart` has no powers or cards, so no fault hook in release code could hold the kept value.
- *Why:* the latches are what the session layer writes, declared rather than modelled twice; a fault field in the carried start would widen a type for a test.
- *Evidence:* run, local: `CARRY` (registered) in the strict, overflow and address builds, identical and clean; E2M1's 102 captures and E2M2's 40 equal the genuine engine and each is read by the `DSIM47` reader; `keepstr` and `keepcard` are caught at E2M2's capture 0 with the variant's digest. The first design left the level with a fist ready and the address build stopped at st_stuff.c:1292 (Q-st_stuff-1292), so the rifle is raised before the exit. Registered and retail take the same branches here, by reading: `G_PlayerFinishLevel` reads no mode (g_game.c:779-792); the five `gamemode` reads of `G_DoCompleted` (1033, 1047, 1055, 1069 and 1116) each compare with `commercial` alone, and the three `!= commercial` branches act on maps 8 and 9 only, while `CARRY` leaves map 1; `wi_stuff.c`'s retail tests act on episode 4 only (`wbs->epsd` 3: 1550 and 1833) or bound `wbs->epsd` under `RANGECHECKING` (1804), which episode 2's 1 passes in both, and the rest compare with `commercial`; the exit switch's `SW1COMM` is in both modes' switch lists (p_switch.c:56, 113-119); `G_DoLoadLevel` gives retail's E2M2 the sky `SKY1` (g_game.c:458-468, L10), which no `DSIM` 47 field holds. *Run since ruling Q5:* `CARRYR`, the same demo in retail, in the same three builds, identical and clean: its dump set equals `CARRY`'s byte for byte (one digest), so every capture's state digest differs from the registered one only by `actors.game_mode` (3 for 1, the encoder's only mode-dependent field); Rust equals each mode at all 142 captures, and `keepstr` and `keepcard` are caught at E2M2's capture 0 in both. Each mode has its own rows in `tests/reference/wire31_carry.txt`.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L13. The `DSIM` 47 reader's colour map rule (the review's finding 3).**
- *C:* a live `P_PlayerThink` writes `fixedcolormap` from the invulnerability and visor counters after its countdowns (p_user.c:339-383); every player thinks before any thing moves (p_tick.c:148-152), so a pickup after the think sets `INVULNTICS` or `INFRATICS` over the map of a smaller count (p_inter.c:294-298, 307-311); a dead player's think returns first (p_user.c:258-262) and a dead toucher picks nothing up (p_inter.c:363-364); only damage of 1,000 or more kills an invulnerable player (p_inter.c:847-852).
- *Original:* the map is that function of the counters of the last live think; a dead player holds no invulnerability in single-player Doom 1 (L5).
- *Port:* `Diagnostic::validate_wire31` reads `fixed_colormap` as `things::fixed_colormap` of the capture's counters, where a counter at `INVULNTICS` (alive only) or `INFRATICS` stands for every smaller count; a dead player (`original_player.0.state` not 0) with any invulnerability is refused. Limitations, looser than the C: (1) under a fresh pickup the reader accepts the map of any smaller count; it does not read the pickup event's `before` (L6: the event check sees no player state); (2) the counters are not tied to the level's history (for example, invulnerability 500 needs a pickup 550 tics before).
- *Why:* each accepted combination is one the C reaches; each refused one is not. The reviewer's four inputs ((32, invulnerability 100), (1, 500), (1, the visor at 100), (0, 500)) are refused.
- *Evidence:* run, local: every wire 31 genuine comparison passes (8,344 captures compared and read, `CARRY` 142); Rust-only `the_colour_map_is_the_function_of_the_powers_the_think_saw` (the four inputs, the pickup lag, the blink, a dead player with the visor). The planted `deadmap` and `inv1000` now also reach states the reader refuses (captures 162 and 161), as `berserkx` did.
- *Sign-off:* signed as written (owner, 2026-12-03).

**L14. The older `DSIM` readers keep reading the colour map field as at master.**
- *C:* none: the choice concerns the Rust readers only.
- *Original:* no `DSIM` reader exists.
- *Port:* the readers of `DSIM` 20 to 46 read a frame holding `original_player.0.fixed_colormap` as they do at master `27cfea84` (seen there: a `DSIM` 46 frame with the field inserted after `backpack`, values 0, 1, 32 and 7, or appended, decodes as version 46); step 1 had made them refuse it with `Schema`, and commit `fd4b040c` removed that refusal because wires 1 to 30 are frozen (K1), as the wire 26 paragraph of STATE_FORMAT did for `level.start.*`. `DSIM` 47 alone defines the field ([format](STATE_FORMAT.md#dsim-v47--wire-31-the-episode-2-things)).
- *Why:* a frozen wire's reader and its state are what the historical fixtures pin; the new field needs a new version and no old one may start refusing.
- *Evidence:* run, local: the step 1 test now asserts the `DSIM` 46 reader reads such a frame; the frozen wires' checks are in [WIRE31 §10](validation/WIRE31.md#10-frozen-wires-and-compile-only-edits).
- *Sign-off:* signed as written (owner, 2026-12-03).

**L15. The `DSIM` 47 death event's frags equal the capture's (the third read's finding 2).**
- *C:* `frags` changes only in `P_KillMobj` (p_inter.c:690 for a player's kill, 703 for a death with no source) and `G_DoLoadLevel` (g_game.c:481, zeroed); `G_PlayerReborn` saves and restores it (g_game.c:809, 817). In single-player Doom 1 the one player is the only `target->player`, a dead body is no longer shootable (p_inter.c:675, 787), and the load and the rebirth come from a later tic's `G_Ticker` (g_game.c:612-622), so a capture's count is the one the death left.
- *Original:* the frags a death leaves are the player's frags at the end of that tic.
- *Port:* under `DSIM` 47 the reader reads a death event (tag 22, sub-kind 2) only when its frags equal the same capture's `original_player.0.frags`, which is never negative (the event's own "not negative" test is replaced by it); the simulation raises `frags` at combat.rs's one write, before it pushes the `Died` event with that value. Ruling Q3 asked for the down state to belong to the ready weapon; this goes one step further on the same reasoning: the event must agree with the capture that holds it. `DSIM` 46 and older read as before.
- *Why:* a death event whose count disagrees with its own capture is no state the original reaches.
- *Evidence:* run, local: the 11 ignored `wire31_genuine` tests pass with the rule (every death capture of the genuine items read); Rust-only rows in `wire31_tests::a_death_event_names_the_down_state_of_the_ready_weapon_and_no_other`: equal counts read, unequal ones refused both ways, and the row that expected 0 on a special-16 death (the C gives 1) refused.
- *Sign-off:* signed as written (owner, 2026-12-03).

### Wire 32: choices taken without a ruling (Y1 onward)

Each was taken by the step that met it, as the cautious reading under the rulings above; none changes a format, a frozen wire or a ruling. They await the owner's sign-off.

**Y1. What the `DSIM` 48 reader checks of the Episode 2 monsters before their steps (step 1; L1's precedent).**
- *C:* `MT_HEAD`, `MT_SKULL`, `MT_CYBORG` and `MT_HEADSHOT` are mobjinfo records at info.c:1472, 1576, 1654 and 1940; their states are reached by `nextstate` from the record's spawn, see, pain, melee, missile, death and extreme-death states (info.c:638-657, 721-736, 810-836); only the Arch-vile's `A_VileChase` enters a `raisestate` (p_enemy.c:1213). `PIT_ChangeSector` sets `S_GIBS` on any thing with health at most 0 that does not fit after a sector moved, clears `MF_SOLID` and zeroes its height and radius (p_map.c:1261-1275); each of the three monsters is shootable and can die. The Cacodemon and the Cyberdemon carry `MF_COUNTKILL` and the Lost Soul does not (info.c:1494, 1676, 1598), and `P_SpawnMapThing` counts it in `totalkills` (p_mobj.c:789-790). `P_DamageMobj` stores its source as the player's `attacker` (p_inter.c:874).
- *Port:* the `DSIM` 48 reader admits the four types in those states, and the three monsters in `S_GIBS` with the giblets' dimensions every type keeps (height and radius 0, health at most 0, `MF_SOLID` clear; `wire32_tests::the_dsim48_reader_admits_the_monsters_crunched_to_giblets`), with no other field rule of their own (flags, `z`, `momz`, radius, tics are not checked for them yet), counts the placed Cacodemons and Cyberdemons in the kill bound, and admits the three monsters as the player's attacker. Steps 2 to 6 add each type's rules as its behaviour is built; the reader's looseness is listed in [STATE_FORMAT](STATE_FORMAT.md#dsim-v48--wire-32-the-episode-2-monsters).
- *Evidence:* run, local: every one of the 5,019 captures the independent encoder writes from the genuine dumps of the 17 items is read by the `DSIM` 48 reader and refused by the `DSIM` 47 reader (`wire32_genuine_tests::the_dsim48_reader_reads_every_genuine_capture`); before the kill bound and the attacker were admitted, 2,588 were refused.

**Y2. A stale reference after the zone gives the block out again (step 1; the encoder).**
- *C:* a freed mobj's pointer keeps its address until code writes it; the writes that can store a mobj are p_inter.c:874 and 910, p_enemy.c:553 and 614 and a missile's spawn (p_mobj.c:905, 978); a monster's `target` never becomes NULL in Doom 1 play (p_inter.c:904-906 needs a source), the player's `attacker` does when the damage has no source (p_spec.c:1026-1059, p_map.c:1300). The genuine dump names whatever thinker occupies the address.
- *Port:* the `DSIM` 48 encoder keeps wire 29's representation (the stale handle of the freed mobj) for a reference that named it, also when the dump names a later occupant of the block, until the reference is written: a mobj spawned before the free is a write; a mobj spawned after it that could be a damage source (a type with a see state) is refused by the encoder as ambiguous; any other occupant, a sector thinker or none is the same stale pointer. In `SKULLFRE` the barrel's target names five later occupants (puffs) between the soul's free and the explosion and stays the soul's stale handle throughout. The simulation keeps generational handles, so its stale handle is the same value without any rule.
- *Evidence:* run, local: `wire32_goldens.py` projects all 17 items without an ambiguity; the `T` row `SKULLFRE,678,stale_blast` pins the first read (the explosion that kills a zombieman, as [section 2.3](#23-the-lost-soul-the-charge) reports).

**Y3. The two missiles have no refusal of their own (step 1).**
- *C:* `MT_HEADSHOT` is spawned by `A_HeadAttack` alone (p_enemy.c:966) and a monster's `MT_ROCKET` by `A_CyberAttack` alone (p_enemy.c:975).
- *Port:* both are reachable only from a Cacodemon or a Cyberdemon, which refuse the load (`MonsterPending::Thing`), so that refusal covers them until steps 3 and 5; a separate variant would be code no input reaches.

**Y4. `A_BossDeath` under episode 2 refuses until step 6 (step 1).**
- *C:* `switch (gameepisode)`: episode 2 returns unless the map is 8 and the mobj a Cyberdemon (p_enemy.c:1636-1643) and ends the level with `G_ExitLevel` (1755) where episode 1 lowers the tag-666 floor (1729-1734).
- *Port:* under the Episode 2 monster policy, `A_BossDeath` with an episode other than 1 is refused at its tic (`MonsterPending::BossDeath`), the state of the tic before kept; with episode 1 it runs the episode 1 rule as wire 31 does. The Baron's call on E2M8, which the C ends with no effect, is refused too, the cautious reading until step 6 builds the episode 2 rule.
- *Evidence:* run, local: `BARONM8` equals the genuine engine for its 71 captures and is refused at session tic 70, the Baron's `S_BOSS_DIE7`.

**Y5. The episode is a constructor argument, 1 or 2 (step 1).**
- *C:* `G_InitNew` clamps the episode to 1 to 4 in retail and to 1 to 3 in registered (g_game.c:1386-1402) and stores it (1448); nothing in a level writes it (1221 is a load).
- *Port:* `Simulation::original_player_episode2_v3_level_at` takes the episode and refuses any but 1 and 2 with `LevelStartError::Episode` before the map is read (episodes 3 and 4 are not this pull request's scope); the episode is DSIM48's `level.episode`. The genuine comparisons read the e2 demos with the episode 1 demo reader after setting the header's episode byte to 1, as wire 31's do; the episode they pass is the item's.

**Y6. What the `DSIM` 48 reader checks of a floater (step 3).**
- *C:* `P_Move` sets `MF_INFLOAT` on an `MF_FLOAT` mover alone (p_enemy.c:298-306), and the floating types the policy reaches are the Cacodemon and the Lost Soul (info.c:1494, 1598). `P_KillMobj` clears `MF_SHOOTABLE`, `MF_FLOAT` and `MF_SKULLFLY`, and `MF_NOGRAVITY` for every type but the Lost Soul (p_inter.c:675-678), and does not clear `MF_INFLOAT`. Nothing gives a live Cacodemon vertical momentum: it has no gravity, `P_DamageMobj` thrusts in x and y (p_inter.c:806-821) and `EV_Teleport` zeroes `momz` (p_telept.c:125); a dead one falls under gravity (p_mobj.c:320-326). No admitted type but those two is spawned with `MF_FLOAT` (info.c:1494, 1598) and nothing sets it later (`P_KillMobj` only clears it, p_inter.c:675). The float rule and the float branch move a floater to any height between its floor and its ceiling (p_mobj.c:263-279, p_enemy.c:298-307), and a ceiling can press one below its floor (p_map.c:543-552, Y8).
- *Port:* the reader refuses (`Identity`) `MF_FLOAT` or `MF_INFLOAT` on any type but those two (`wire32_tests::the_dsim48_reader_refuses_mf_float_outside_the_two_floaters`), and a Cacodemon whose `MF_FLOAT` or `MF_NOGRAVITY` differs from `MF_SHOOTABLE`, whose `momz` is not 0 while shootable, or is above 0. A floater's `z` gets no rule beyond the bounds every actor meets. The Lost Soul's own rules wait for step 4.
- *Evidence:* run, local: the reader reads all 10,496 genuine captures of the 28 items, the floating items, `CACOHIGH` and the five items of the second rulings included (`wire32_genuine_tests::the_dsim48_reader_reads_every_genuine_capture`); with the planted `cacograv` (p_inter.c:677) and `killfloat` (p_inter.c:675) it refuses the capture at which each genuine variant first differs (`the_cacograv_fault_is_caught_at_its_variants_capture`, `the_killfloat_fault_is_caught_at_its_variants_capture`).

**Y7. A floater whose target was freed refuses the tic at its float rule (step 2; K5's rule; corrected by the second rulings, 2 and 5).**
- *C:* `P_ZMovement` runs for a floater off its floor or with vertical momentum (p_mobj.c:428-436); its float rule tests the target pointer (p_mobj.c:263-264) and then the flags, and reads `mo->target->x`, `y` and `z` through the raw pointer only without `MF_SKULLFLY` and `MF_INFLOAT` (p_mobj.c:267-273). A monster's target can name a corpse that `P_NightmareRespawn` removed (p_mobj.c:408; respawn on Nightmare or with `-respawn`, g_game.c:1416-1417, p_mobj.c:450-470) or a Lost Soul removed at `S_NULL` (info.c:736; p_mobj.c:62-66), either freed by `P_RunThinkers` at its next turn (p_tick.c:107-113, `Z_Free` at 113). A Cacodemon keeps a dead target: `A_Chase` with a target that is not shootable looks for players and, finding none, goes to its spawn state (p_enemy.c:704-712), where `A_Look` writes `target` only from a sector's sound target (p_enemy.c:609-614), and nothing else clears it.
- *Port:* the float rule tests `MF_SKULLFLY` and `MF_INFLOAT` before it reads the target; the simulation refuses the tic (`SimError::FreedReadOf(FreedReadKind::FloatTarget)`, Y9, the state of the tic before kept) when the rule would read a target the store no longer holds; a target pending removal is still read, as the C reads it. The earlier sentence here, that no item reaches this read before the Lost Soul is built, was wrong: a respawned corpse reaches it, and the port read the target before the flag test, refusing a tic the original plays (the second read's should-fix 1).
- *Evidence:* run, local: `FLTFREE` (a Cacodemon hovering in its spawn state keeps a killed imp as its target; with `respawn` the corpse respawns and is freed) has the `T` row `FLTFREE,1153,float_freed` (Y10); the port equals the genuine engine at all 1,154 captures up to it and refuses session tic 1153 (`wire32_genuine_tests::the_float_rule_refusal_is_at_its_t_row` and the equality test). `FLTKEEP` (the same, the Cacodemon airborne with `MF_INFLOAT` when the corpse is freed) runs whole and equal at all 1,763 captures, refused before the fix at tic 1697; with the gate removed (`floatgate`, p_mobj.c:268) the port first differs at capture 805, equal to the variant there, and is refused at tic 1697 where it reads the freed corpse.

**Y8. The vertical invariant's case for a floater (step 2; widened by the third read's R3-1 and R3-5).**
- *C:* a successful `P_TryMove` up a step leaves a floater's `z` as it was, up to 24 units below its new floor with its top under its new ceiling (p_map.c:462-478; p_enemy.c:332-333). A lowering ceiling presses a thing off its floor to `ceilingz - height` (`P_ThingHeightClip`, p_map.c:543-552), below its floor when the gap is lower than its height, and its own `P_ZMovement` puts it there again after the floor clip while the gap stays lower (the ceiling clip comes after the floor clip, p_mobj.c:283-317, 328-335). A floor or ceiling that moves after the floater's turn in the thinker list leaves it below its floor with its top under its ceiling until its next turn. The float branch moves a floater `FLOATSPEED` up or down after a failed move (p_enemy.c:298-307) from any of these: past its own ceiling when it was pressed (its top on the ceiling) or crushed on its floor (its top above the ceiling, the case (d) of a shootable thing), and nothing presses it back before the boundary when the crusher is idle (a crusher that runs after it presses it again in the same tic, p_map.c:543-552). Its next `P_ZMovement` clips it.
- *Port:* V′ gains case (g), tried after (a) to (f): a Cacodemon or Lost Soul whose top is at most `FLOATSPEED` past its ceiling, at any height, or whose `z` is within `FLOATSPEED` of its floor. It is a Rust-only witness at the tic boundary, in no format; no older policy builds either type. **What it admits beyond the C:** below its floor the C's depth is `height` minus the gap at the press, or less by the movement of a plane after the floater's turn or by a float step of 4; the gap at the press is not in the state at the boundary, so no exact bound can be written from that state, and the case admits any depth (the `z` witness, `HEIGHTS_Z_UNITS`, still bounds it); and within `FLOATSPEED` of its floor it admits a top past the ceiling by any amount, which the C reaches only from case (d) by one float step. **Why it cannot diverge:** the case is consulted only by the boundary check; no simulation step reads it, so admitting a state the C cannot reach changes no tic's outcome; it only lets such a state, which a port fault could produce, pass this check, and the comparisons with the genuine engine would show it.
- *Evidence:* Rust-only `wire32_tests::a_floater_below_its_floor_or_past_its_ceiling_is_v_prime_case_g` and `wire32_tests::a_floater_pressed_or_crushed_and_stepped_by_the_float_branch_is_v_prime_case_g`; run, local: `FLTSTEP` reaches the step form against the genuine engine; `FLTCRUSH` the pressed form (a fast crusher presses a hovering Cacodemon to 48 units below its floor): the port, refused at session tic 147 before the second rulings, runs whole and equal at all 231 captures; with the push removed (`press`, p_map.c:550, the port's `nopush` hook) it first differs at capture 119, equal to the variant there, and then runs to its end, its top above its ceiling with its `z` near its floor. `FLTRISE` reaches the raised form: a stopped crusher (74) holds a woken Cacodemon 45 units below its floor, and its move west, out of the crusher's strip, has the opening but not the step, so the float branch raises it 4 units, its top 4 past its ceiling (session tic 202, then every third tic); the port, refused at session tic 203 before this widening, runs whole and equal at all 352 captures, and with the branch made to lower (`floatlow`, p_enemy.c:301) it first differs at capture 203, equal to the variant there. The crushed-on-its-floor form is read, not run.

**Y9. A freed read names its reader under the Episode 2 monster policy (the second read's note 4).**
- *C:* the reads of a freed mobj the policy can reach are `A_Chase`'s target (p_enemy.c:683-705), `A_FaceTarget`'s (p_enemy.c:789-794; also the first read of `A_HeadAttack`, p_enemy.c:957, after its pointer test at 954), the float rule's (p_mobj.c:263-273), `P_DeathThink`'s attacker (p_user.c:200-207), `P_DamageMobj`'s source (p_inter.c:806-809) and a missile's owner in `PIT_CheckThing` (p_map.c:298-301).
- *Port:* under the Episode 2 monster policy each refuses with `SimError::FreedReadOf(FreedReadKind)` naming its reader (`ChaseTarget`, `FaceTarget`, `FloatTarget`, `DeathThinkAttacker`, `DamageSource`, `MissileOwner`); the error is built on the cold refusal path only. Policies up to 31 keep the unit `SimError::FreedRead`. `A_HeadAttack` with a freed target refuses with `FaceTarget` (it gave `MonsterError::Target`), and the standalone `A_FaceTarget` action refuses with `FaceTarget` under the policy where older policies would stop on the missing handle. This is what the real-map counts by kind need.
- *Evidence:* Rust-only `wire32_tests::a_freed_read_names_its_reader_under_the_episode_2_monster_policy_only`; run, local: `FLTFREE` ends with `FreedReadOf(FloatTarget)` (Y7). No genuine item yet reaches the other five under this policy.

**Y10. The `T` row of a float rule's freed read is computed from the dumps (the encoder tool).**
- *C:* the float rule reads the target in the floater's own `P_MobjThinker`, before its state's action (p_mobj.c:415-436); a corpse is freed at its own turn in `P_RunThinkers` (p_tick.c:107-113), so in the tic of the free the read is of freed memory only if the corpse comes first in the thinker list.
- *Port:* `wire32_goldens.py`'s `float_freed` fact is the first session tic in which a floater whose `target` is the encoder's stale reference (Y2) runs the float rule, judged from its previous dump's flags, `z`, `floorz` and `momz`; it is exact for a floater with no x or y momentum whose `z` and `floorz` do not change in the tic, which the tool checks and otherwise refuses; in the free's own tic the thinker order decides. The fact is looked for in every item and is fatal in one whose `PINS` entry does not name it (a variant run may reach it).
- *Evidence:* run, local: only `FLTFREE` reaches it, at 1153, and the port refuses that tic.

**Y11. A slam inside `P_ThingHeightClip` refuses the tic (step 4).**
- *C:* `P_ThingHeightClip` runs a whole `P_CheckPosition` at the thing's own position (p_map.c:536), so a charging Lost Soul whose box overlaps a thing with `MF_SOLID`, `MF_SPECIAL` or `MF_SHOOTABLE` when a moving plane clips it slams that thing there (p_map.c:274-287); the slam's state entry runs `A_Look` and may run `A_Chase`, whose `P_TryMove` overwrites `tmfloorz` and `tmceilingz`, which the clip then stores as the soul's own (538-539).
- *Port:* refused with `MonsterPending::ClipSlam` at that tic, the state before kept; a slam in the soul's own move is built. The cautious reading: following the overwritten heights would mean running a nested move inside a sector mover.
- *Evidence:* read, not run: no item makes a charging soul overlap a thing while a plane moves over it (its own move slams any overlapped thing first).

**Y12. The Lost Soul in `K` and the DSIM48 reader's Lost Soul rules (step 4).**
- *C:* the Lost Soul has no `MF_COUNTKILL` (info.c:1598), so `totalkills` does not count it (p_mobj.c:789-790), but it is a monster that looks, chases and charges like the others. `MF_SKULLFLY` is set by `A_SkullAttack` alone (p_enemy.c:1429) and cleared by every end of a charge and by `P_KillMobj` (p_mobj.c:127, p_map.c:281, p_inter.c:675); `P_KillMobj` keeps `MF_NOGRAVITY` for the type (677); only `A_SkullAttack` gives it a `momz` (1441), and every end of a charge zeroes it (p_mobj.c:128, p_map.c:282, p_inter.c:795, before `P_KillMobj`; p_telept.c:125 with the flag kept).
- *Port:* placed Lost Souls count in `K` (the roster, the transient allowance and the sight budgets); the reader's `level.total_kills` rule compares the total with `K` less the placed Lost Souls. The DSIM48 reader admits the Lost Soul as a monster of the policy and adds stricter rules: `MF_SKULLFLY` only on a Lost Soul and only while shootable; a Lost Soul carries `MF_FLOAT` exactly while shootable and `MF_NOGRAVITY` always; its `momz` is 0 without `MF_SKULLFLY`. Never stricter than the genuine engine: every one of the 13,620 genuine captures reads (`the_dsim48_reader_reads_every_genuine_capture`, local).
- *Evidence:* run, local, and the step 1 test of the giblets now gives the Lost Soul's giblets `MF_NOGRAVITY`.

**Y13. Planted faults that build states the original cannot reach (step 4).**
- *C:* `walmomz` (p_mobj.c:128) keeps a `momz` after the flag is cleared, `soulgrav` (p_inter.c:677) clears `MF_NOGRAVITY` on a dead Lost Soul, and `soulswp` (p_mobj.c:65) clears `target` pointers that the original leaves.
- *Port:* their test-only hooks are compared capture by capture with the variants' DSIM48 digests without the DSIM48 reader, which refuses those states; `soulswp`, caught at its capture 411, is then refused by the port in that session tic with `PlayerBody(Invariant)` (its cause was not traced: the swept state is not the original's).
- *Evidence:* run, local: `wire32_genuine_tests::the_lost_soul_faults_are_caught_at_their_variants_captures` and `the_target_sweep_fault_is_caught_at_its_variants_capture`.

**Y14. The freed-read kinds a Lost Soul reaches (step 4).**
- *C:* a Lost Soul is removed at `S_NULL` (info.c:736, p_mobj.c:65) and freed at its next turn (p_tick.c:107-113). A barrel it slammed keeps it as `target` and passes it as its blast's source (p_enemy.c:1600; p_inter.c:806-809); a player it killed keeps it as `attacker`, which `P_DeathThink` reads every tic (p_user.c:200-205); a floater that kept it as `target` in its spawn state reads it in the float rule (p_mobj.c:263-273). `A_Chase` reads its target's flags at every call (p_enemy.c:704-705) and drops a dead target then, so a chaser reads a freed soul only if it makes no `A_Chase` call in the 33 to 36 tics from the soul's death to its free: a Cyberdemon's attack (step 5) or a monster held in pain; `A_FaceTarget` is reached from `A_Chase`'s attack choice only. A Lost Soul fires no missile, so a missile's owner is never a freed soul.
- *Port:* each refuses with its kind (Y9). Pinned from the genuine engine: `DamageSource` (`SKULLFRE`, 678), `DeathThinkAttacker` (`SOULATK`, 1025; the new `T` fact `attacker_freed`, the first session tic that starts with the player dead and his attacker freed), and `FloatTarget` (`FLTFREE`, 1153, a freed corpse). Not built: `ChaseTarget`, `FaceTarget` and `MissileOwner` for a freed Lost Soul; left for step 5 (the Cyberdemon's 66-tic attack) and noted for the owner.
- *Evidence:* run, local: the port equals every capture of both items before its refusal at the `T` row's tic.

**Step 4 evidence (the Lost Soul).** Run, local: the eight Phase 1 Lost Soul items equal the genuine engine capture by capture (`SKULLPL`, `SKULLSHT`, `SKULLWAL`, `SKULLPK`, `SKULLFLR`, `SKULLCEI`, `SKULLDIE` whole, `SKULLFRE` to its refusal at 678), and the port's test-only hooks reproduce every one of their eleven `V` rows at its capture (`slamdmg`, `nolook` twice, `pickup`, `walmomz`, `bounce`, `ceil`, `shotfly`, `soulnull`, `soulgrav`, `soulswp`). Five new items of `wire32_wad.py` (group `w32d`): `SOULSPL` (the second half of a split step after a slam moves the soul through a stimpack), `SOULSAW` (the chainsaw hits a charging soul at session tic 136: momenta zeroed, no thrust, the charge ends at its own turn), `SOULTELE` (a charge through a WR 97 teleport line at tic 225: the second half of the move goes on from the destination), `SOULGIB` (a crusher kills the soul and crushes it into `S_GIBS` at tic 104; it is never removed) and `SOULATK` (Y14); the port equals every capture of the four that run whole and of `SOULATK` up to its refusal. No planted variant was added for the five.

**The float rule's null test (p_mobj.c:264), the second rulings' 4, done after the third read.** A floater off its floor with a NULL target needs no stop line: a slow crusher (73) kills a barrel with `P_DamageMobj(thing,NULL,NULL,10)` (p_map.c:1298-1300), so the barrel's target stays NULL; while crushing it moves at `CEILSPEED/8` (p_ceilng.c:147-154), and the dead barrel, a quarter of its height (p_inter.c:681), is gibbed only when the gap falls under that (p_map.c:1260-1278), long after its `A_Explode` (S_BEXP4, 12 to 15 tics after the death), which passes the NULL target as the source (p_enemy.c:1600). The blast thrusts a sleeping Cacodemon off its ledge (p_inter.c:806-821) and leaves its target NULL (p_inter.c:904-910): it hovers, and `P_ZMovement` tests the pointer and reads nothing (p_mobj.c:263-264). Item `FLTRISE` (run, local) shows it from session tic 71. The variant without the test (`nulltgt`) dereferences NULL in that tic and dies by `SIGSEGV`, every dump before it byte for byte the genuine run's: `wire32_goldens.py` records such a variant as a `V` row with place `w32signal` and the first capture it did not produce (72). The port's test-only hook refuses session tic 71 (`wire32_genuine_tests::the_null_target_fault_stops_at_the_variants_signal`), every capture before equal. The earlier paragraph here, which said a stop line was needed and that no capture could show the fault, was wrong.


## 10. Step plan and size

Phase 2, each step pushed when done and compared with the genuine engine before the next; the pull requests are K2's.

**Pull request 2, wire 30.** (1) The profile, the `DSIM` version and its independent encoder; (2) ceilings, crushing in `PIT_ChangeSector`, the 30 slots; (3) the stop lines and stasis for plats and ceilings; (4) close and switch doors; (5) plats 10, 21, 14 and 87; (6) floors 19, 102, 37, 58, 59 and 30 with texture heights; (7) lights 13 and 104, the gun line, the -1 line; (8) the load rules of K8; (9) the load probe on the nine maps, as counts; (10) fuzz, mutation, the independent read, documents.

**Pull request 3, wire 31.** (1) Profile and encoder; (2) cells, the plasma rifle, `P_CheckAmmo`; (3) skull keys in the state and the reader; (4) berserk and invulnerability, with the colour map and palette in play; (5) decorations: lists, thing 23, hanging things and their fit; (6) sprites, messages, the status bar; (7) as (10) above. **Done on the draft [PR #101](https://github.com/Copgunn/mutara/pull/101) (2026-12-02): steps 1 to 7 and the carried J14 item; the evidence is [WIRE31](validation/WIRE31.md).** **Carried over from wire 30 by the owner's ruling of 2026-12-01 (decision J14):** under wire 31, plats 20 and 22 (`raiseToNearestAndChange`) move from refusing at the blocked step (decision H7) to refusing at the first read of the never-written `low`, as special 14 does under wire 30 (J13): two lines and one genuine item with its planted fault. Wires 23 to 30 keep H7 for them.

**Pull request 4, wire 32.** (1) Profile and encoder, the episode number; (2) floating; (3) the Cacodemon; (4) the Lost Soul: the charge, the slam, the removal, K5's rule; (5) the Cyberdemon, K7, monster rockets; (6) `A_BossDeath`; (7) the nine maps load: the scripts are recorded and compared at the simulation level, the freed-read counts taken, the limits of §7 counted again; (8) as (10) above.

**Wire 32: the step plan as written at its start** (2026-12-03, America/Los_Angeles, from master `3bb61d4c`, before any code). The scope is the paragraph above; everything the original does in that scope is in. Wires 1 to 31 and their formats are frozen, their readers included. A choice the rulings do not cover is written into [§9](#9-decisions-for-the-owner) as a numbered decision with the prefix Y (every other letter already carries numbers somewhere in these documents) when it is taken, with its C citation, for the owner's sign-off at the final report; a choice that would change a format, a frozen wire or a ruling stops the work instead. Each step is compared with the genuine engine on synthetic items before the next and reaches the pull request's branch only when every gate passes; every commit passes format, Clippy and a build of what it touched on its own.

| Step | What | Evidence it owes |
| ---: | --- | --- |
| 1 | The profile (policy 32, wire 31's successor), `DSIM` 48 with every field steps 2 to 6 need decided before any capture is pinned (the episode number, `MF_SKULLFLY` and `MF_INFLOAT`, a floater's height, the new monster and missile types, a removed thing and the references that outlive it), its independent encoder over the `e2` dumps and the golden file; temporary typed refusals for what later steps build | the Phase 1 items of this scope projected and their `V` rows caught by the encoder; the reader reads every genuine capture; a self-test that the comparison can fail |
| 2 | Floating: `P_Move`'s float branch and `MF_INFLOAT` (p_enemy.c:293-334), `P_ZMovement`'s float rule (p_mobj.c:263-279), the gate of p_mobj.c:428-436, no friction in the air (p_mobj.c:204-205), a floater teleported to its floor (p_telept.c:106) | `CACOFLR` and its fault; new items for the float branch at a step, a floater above and below its target, a hovering floater pushed by a hit, a floater through a teleport |
| 3 | The Cacodemon: its states, `A_HeadAttack` (the bite with no height test and the ball), `MT_HEADSHOT` with the fast table, the sounds | `CACOATK`, `CACOBITE` and their faults; a new item for the bite from above (Q-p_enemy-183) |
| 4 | The Lost Soul: `A_SkullAttack` and the eleven `MF_SKULLFLY` sites, the slam with its nested look and chase, the wall stop, the floor bounce and the ceiling slide, a hit in flight, a teleport in flight, the kept `MF_NOGRAVITY`, the removal at `S_NULL`, and ruling K5: every read of a freed thing after the free stops the tic with the typed refusal, state kept | `SKULLPL`, `SKULLSHT`, `SKULLWAL`, `SKULLPK`, `SKULLFLR`, `SKULLCEI`, `SKULLDIE`, `SKULLFRE` and their faults; new items for the second half of a split step after a slam (Q-p_mobj-150-3), the chainsaw on a charging soul, the charge through a teleport line, and a refusal tic pinned from the genuine dumps for each kind of freed read (a chaser's target, a floater's target, a barrel's target, the player's attacker) |
| 5 | The Cyberdemon: its states, `A_Hoof`, `A_Metal`, `A_CyberAttack`, a monster's `MT_ROCKET`, the range cap, blast immunity, the sounds with no origin, and ruling K7: the radius of 40 against every argument that used `MAXRADIUS` (the block search, the spawn fit, the blast window, the stomp, the sector block boxes) | `CYBATK`, `CYBRANGE` and their faults; a new item showing a thing overlapping the Cyberdemon's edge with a planted fault in `p_local.h` (the variant build is extended to recompile a header fault if it cannot); a volley at a target that dies after the first rocket |
| 6 | `A_BossDeath` with the episode: the Cyberdemon on E2M8, a live player, no other live Cyberdemon, `G_ExitLevel` from a thinker (p_enemy.c:1609-1755); Episode 1's rule unchanged | `BOSSE2M8`, `BOSSE2M7`, `BARONM8`, `BOSSDEAD` and their faults; a new item for the player killed later in the tic of the exit; registered and retail wherever the code reads the mode |
| 7 | Carried over from wire 31: a berserk pack picked up at full health (p_inter.c:233-238, 319-323, 495-502) | one new genuine item with its planted fault and a quirk row |
| 8 | The nine maps: the load on skills 0 to 4 in registered and retail (90 pairs); the real-map tool `tools/local/episode_real.py --episode N` with the kept genuine digests of `tools/local/wire29_genuine.py` through shared code; the scripted runs recorded and compared with the genuine engine at the simulation level in both modes; every freed-read stop counted by kind, map and skill for D50 (playing past one is not built); the limits of [§7](#7-static-limits) counted again on the recordings | the load table; the comparison counts; the freed-read counts; the limits table; counts and pass or fail facts only |
| 9 | Fuzz for the new reader (coverage-guided and sanitizer campaigns on the final code, a planted leak that must fail), mutation testing in passes (a narrow set, the full library, CI's judging set with doom-game's tests), an independent read of every production diff, a picture, the documents (the quirk rows, the roadmap's stricter-rule list, the `gamemode` census rows wire 32 owns, COMPATIBILITY, STATE_FORMAT, TESTING) and the record `docs/validation/WIRE32.md` | the record's figures from a fresh work folder at the final code with no kept digests |

**Pull request 5.** (1) The session's episode and the new session format versions; (2) the intermission tables and animations; (3) the sky by mode; (4) the finale; (5) the music names and the sound chain; (6) the demo reader and writer, `doom-play --episode`; (7) the session-level real-map runs in both modes, `DEMO2`, the job cap trial; (8) restore and continue, fuzz, mutation, the independent read; (9) the pictures, the evidence record, the hand test.

| Part | Hand-written lines |
| --- | ---: |
| This pull request | 3,234 added lines in all: documents 901, the tools, the example and the CI step 2,010, goldens 323. Counted as N11 counted, without `tests/reference`: 2,911 |
| Pull request 2 (wire 30): simulation 4,200, encoder and reader 900, tests 3,000, fuzz and tools 1,100, documents 1,800 | 11,000 |
| Pull request 3 (wire 31): simulation 2,400, renderer and status bar 600, encoder and reader 700, tests 2,000, fuzz and tools 700, documents 1,100 | 7,500 |
| Pull request 4 (wire 32): simulation 4,300, encoder and reader 900, tests 3,200, the real-map tool and scripts 1,200, fuzz 500, documents 1,400 | 11,500 |
| Pull request 5: session and formats 2,600, renderer 900, sound 300, `doom-play` 500, tests 2,400, tools and pictures 1,000, documents and the evidence record 1,800 | 9,500 |
| **Phase 2 total** | **39,500** |

The estimates are inferred from the sizes of wires 23, 24 and 29 and of M6a's session work; the test and document rows are the least certain, and pull request 4 is the one most likely to grow.

## 11. What was run and what was not

**Run** (2026-11-29, cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0, Linux). In CI's commands: `e2_wad.py --check`, `e2_build.py --check` and `e2_goldens.py --work DIR --check --selftest`, all exit 0 at the committed state; also `m6b_wad.py --check`, `m6b_build.py --check` and `m6a_build.py --check`, exit 0. Counts: 55 items in three builds (165 runs), 9 rendered runs, 62 variants with 66 `V` rows, one observer and two scrub runs, 2 self-tests, 68 generated input files. Locally on the owner's IWAD, from a scratch copy, counts only kept: `tools/local/episode2_census.py` and its self-check against Episode 1; the example `episode2_admission` on both episodes (all 45 Episode 2 pairs refused; all 45 Episode 1 pairs load); the load probe in a private copy of the tree, with its control (probe off: the same 45 first refusals; Episode 1 with the probe on: no failure); `iwad_counts.py` as an independent count; the IWAD's four demos with the version byte patched in scratch, `DEMO2` in both modes and three builds, `DEMO1` in both modes (and the overflow and address builds in registered), `DEMO3` and `DEMO4` in both modes in the strict build; 244 runs of the counters-only build for [§7](#7-static-limits); the freed-read observer on `DEMO2` in both modes and on 72 walks, with its two scrub builds. Not committed, and so not reproducible from the repository alone: the counters-only build, the freed-read observer and its scrub builds as used on the IWAD runs, the demo and walk scripts and their extraction, the scratch census of the map data and of Episode 1's switch textures (the static rows of [§7](#7-static-limits)), and the load probe. The first four patch or drive the genuine C and the last patches the Rust tree; they belong with Phase 2's tooling, which will build on them, and only their counts are quoted here. Binaries and outputs are under `~/scratch/e2` (the genuine side in `c`, the limits and demos in `limits`, the probe copy in `probe` and `probe-target`), on ext4, deleted at the end of the phase.

**Exited nonzero while authoring**, each resolved before the commit: in `e2_wad.py --out`, two assertions (two specials on one wall line; a 9-letter item name, which is not a lump name); importing `e2_goldens.py`, three variant windows that were not unique (line numbers corrected and the windows widened until unique; a widening bug found by reading and fixed before any run); a patch script with a Python syntax error; the first full `e2_goldens.py` run, exit 1: the address runs of `CHAIN2` and `SECRET2` were clean where an M6b-style declared stop had been expected (the stop was removed), four variants equalled the genuine run (`biteroll`, `immune`, `cybcap` and `tex0`; the rooms were changed until each differs), and `e2next` stopped with `W_GetNumForName: E2M4 not found!` (E2M4 added to the episode IWAD); two reruns of single items, exit 1, before those fixes; and, on purpose, `e2_build.py --check` with a tampered contract and `e2_wad.py --check` with a tampered digest (exit 1 each; restored and re-checked, exit 0). In the demo and limits work: a shell arithmetic line that matched two `grep` results; `cmp` of `DEMO4`'s two modes (exit 1: they differ, expected); a JSON read before the first row was written; the observer on wire 29's `STALE` without the shared sound WAD (exit 134, `W_GetNumForName: dspistol not found!`; rerun with it); the 32-bit strict runner given an option it lacks (exit 2); the 0xff scrub of the E2M8 walk at skill 4 (exit 139, SIGSEGV: a finding, [§9](#9-decisions-for-the-owner) K5); a final `grep` for a stale read in `MISS0` (exit 1: none, expected). The load probe had none. The census tool's self-check exited 1 twice while its admitted line list was incomplete (first empty, then ten Episode 1 specials short), and passes on the committed list. `cargo +1.85.0 clippy` on the new example exited with 9 errors in doom-sim's library from that toolchain's lint set (`comparison_chain`), which CI does not run; CI runs Clippy on stable, where the example is clean.

**Not run:** anything in Rust beyond the load example; an Episode 2 exit, intermission or finale on a real map (no walk reached an exit); the items left out in [§8.1](#81-the-genuine-side-built-in-this-phase), among them floor 37's search bound (Q-p_floor-411); the dynamic limit counts on authored Episode 2 scripts, which do not exist yet; timings other than the wall time of the CI commands. **The independent review.** A fresh reviewer that wrote none of this read the diff against the C and the goldens on 2026-11-29, re-ran the three CI commands (exit 0) and four items, sampled more than 120 C citations and checked every item's run sentence and every variant's patch text. Its 36 findings (1 blocker, 14 to fix, 21 small) are folded in above: the blocker was a second quirk in floor 37's search (Q-p_floor-411), which this note had read wrongly; others corrected `PERP87`'s and `CLOSE75`'s sentences, the float rule, the count of blood draws and of variants, K6's rule and two of its rows, and the run labels. After it the goldens tool got a guard against a misspelt item name and the census tool its `W` and `P` rows; both were re-run. The reviewer did not check any count taken from the IWAD, any cargo build, or the CI step on the GitHub runner.

## 12. Citations checked

Checked on 2026-11-29 (America/Los_Angeles) against `linuxdoom-1.10/` at `a77dfb96` and the Rust tree of this branch (master `b62629e4` plus the two Phase 1 tool commits, which change no crate source). A script extracted every `file:line` and `file:line-line` citation of this note, sections 1 to 11 (each range of a comma list counted separately), resolved the file and printed the cited lines; each was read against the sentence that cites it. Ranges longer than 14 lines were read at both ends and, where the claim is about the middle, opened in full. Bare line numbers that follow a file name in prose were found by a second scan and given their file name. Result: 375 C and 77 Rust or tool citations, distinct by file and range; the 44 new and 6 edited quirk rows add 52 more (39 C, 13 Rust or tool), checked the same way. Claims that nothing reads something were checked by `grep` over `linuxdoom-1.10/*.c`. Every quirk id in the note was checked to exist in `docs/quirks/` by script.

**Where the (run) facts come from.** Most are in the committed golden text: the facts of `tests/reference/e2_results.json` (for each watched field, its first ten changes and its last) and the rows of `e2_genuine.txt`. Some are pinned only inside the dump digests of `e2_genuine.txt` and were read from the dumps of a local run of the item: in `SKULLPL`, the 8-unit step (x 36 to 44) and the run state on the slam tic; in `SKULLWAL`, the run state after the wall; in `SKULLSHT`, no pain state in flight; in `SKULLFLR`, the height (about 95) at the slam; in `SKULLFRE`, the soul's death at tic 377 and the type of the mobj that held the freed block (a bullet puff); in `CRUSH56`, the Baron's 860 before the double hit; in `CYBATK`, that its rockets burst near it. The independent review of 2026-11-29 reran `SKULLPL`, `SKULLWAL`, `SKULLFRE` and `CLOSE75` in the strict build and confirmed the facts of the first three and corrected `CLOSE75`'s tic; the others rest on the item author's runs. A change of any of them changes a dump digest, which CI checks.

**Corrections after the independent review** (2026-11-29; each re-read at its C line or golden): special 37's search bound (Q-p_floor-411, new, and [§4.5](#45-floors-19-102-37-30-58-59)); the float rule's height (Q-p_mobj-273, new; `CACOFLR`'s target is 64 units up); 62 variants, not 63; `PERP87`'s 89 line froze the lift only; `CLOSE75` rested from tic 49; four momentum draws per crush blood; the Cyberdemon's attack (66 tics, rockets 48 tics apart) and what the free means for its second and third rocket; `SKULLFRE`'s kill credit, which does not depend on the stale pointer; `GUN24`'s tic 24; the pistol's line (p_pspr.c:653); `INVUL`'s blink; K6's rule and its rows for a crusher's door use and for floor 30; the labels **(run, local)** and **(run, Rust)**; the attribution of the census facts and of the uncommitted scratch tools ([§11](#11-what-was-run-and-what-was-not)).

Corrections to the four source notes this investigation was written from:

1. The Cyberdemon's radius is info.c:1671; a note cited 1670, which is its speed.
2. The bespoke sector-4 case is `pools_strobe_hurt` at `tools/reference/m3h7_cases.py:124` and the basin walk is at 113-115; a note cited 114 and 125 (125 is the comment of the next case).
3. Things 18 and 19 (dead former human and sergeant) are new to the port in Episode 2 (census) and were missing from a note's decoration list; Episode 2 adds 27 decoration types, not 25.
4. A note counted "eight" `MF_SKULLFLY` sites and listed ten; a grep finds eleven in seven functions.
5. Two notes proposed the same id, Q-info-736, for two quirks of one state; they are Q-info-736 (the Lost Soul removed at death) and Q-info-736-2 (thing 23). Other draft ids were renamed to the register's convention (letters mark one quirk's statuses; `-2` marks a second quirk on the same line).
6. Q-p_enemy-183 is limited to the Cacodemon's bite: the missing height test of `P_CheckMeleeRange` is also reached by Episode 1's melee monsters, whose Rust status this phase did not check.
7. Where a genuine run sharpened a reading, the sentence now states the observed fact and keeps the reading's citation: the floor bounce comes on the first tic of a charge from a floor ([§2.3](#23-the-lost-soul-the-charge) step 8); a soul shot in flight keeps its charge for as long as the run lasted (step 9); the freed Lost Soul's block was reused before the read, so no sanitizer saw it (Removal at death); the crushing floor's double hit needs the last step on a damage tic ([§4.1](#41-crushers-73-74-77)); a hanging body pushed down by a door stays on the floor ([§3.7](#37-decorations)); the retail switch runs and clears its special without a texture change or a sound, and no S1 switch starts a button ([§5.8](#58-retail-and-registered)).
