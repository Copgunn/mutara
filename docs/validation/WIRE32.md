# Wire 32 evidence record (the Episode 2 monsters)

**Pinned to tag `wires-1-33` (line added 2026-12-19).** This record was made under one or more of the policies 23 to 32, which the [fold into one vanilla profile](../ROADMAP.md#the-fold-into-one-vanilla-profile) removes from master. It describes the tree at that tag (commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`), and its commands run in a checkout of the tag.

Observed results of wire 32 (`PlayerMonstersEpisode2V3`, captures `DSIM` 48, context `PLAYER-MONSTERS-EPISODE2-3-v1`), drafted 2026-12-15 and completed 2026-12-16
(America/Los_Angeles) on branch `feat/m7a-wire32` and its working branch `wip/m7a-wire32`, [draft PR #103](https://github.com/Copgunn/mutara/pull/103).
The rule and what is admitted are in [COMPATIBILITY](../COMPATIBILITY.md#wire-32-the-episode-2-monsters), the format in
[STATE_FORMAT](../STATE_FORMAT.md#dsim-v48--wire-32-the-episode-2-monsters), the C facts, the owner's rulings, the decisions Y1 to Y37 and the `gamemode` census
in the [M7a note](../M7A_REFERENCE_INVESTIGATION.md), the commands in
[TESTING](../TESTING.md#wire-32-the-episode-2-monsters-against-the-genuine-engine) and the quirk rows in the [register](../QUIRKS.md). Exact review commits and CI
belong to GitHub. Only counts, pass/fail facts and digest prefixes appear here; nothing from the commercial IWAD. Every genuine item is synthetic: our own maps
and art, generated at check time and pinned by digest (`tests/reference/wire32_inputs.txt`); the real-map recordings of §6 are played from local IWAD copies and only
counts are kept.

**Status of this record: complete for the final code, `6571bdce`; the pull request (#103) was merged on 2026-12-17.** The text and the figures that come from committed files (§3, §5) were written on 2026-12-15 from the repository at its head; the fuzz figures (§8) and the mutation figures (§9) are of
commit `57f1f46c` (2026-12-16), whose only successor in code, `6571bdce`, changes test modules and an example's documentation alone. The figures that need a fresh work folder (the load table and the real-map counts of §6,
the limits of §7 and the generator and comparison checks of §13) are of a cold run at `6571bdce` on 2026-12-16 with no kept digests; the instruction counts (§10) and the gates (§12) are of `6571bdce` too.
CI's judging set for mutation is the Mutants run on `be9f71a7` (§9.4); the exact-head CI (§12) belongs to GitHub and is not recorded here. Lines labelled "earlier observation" quote
a recorded run of an earlier head and say so. **Everything labelled Rust-only is Rust-only:** no genuine engine ran it. **Decisions Y1 to Y37 are in §2: Y22 and Y26 were taken by the
owner (2026-12-16); he signed every other one as written on 2026-12-18.**

**Tic convention (as in [WIRE31](WIRE31.md)).** A session tic is the 0-based index of a `G_Ticker`; capture j is the state after j session tics.

<p align="center"><img src="../media/wire32-cyberdemon-volley.gif" alt="The Rust display plays a synthetic hall in which a Cyberdemon fires its three rockets, the later two at the dead player's body" width="640"></p>

*A synthetic run drawn by the Rust display: the Cyberdemon's rocket volley (item CYBVOLL).* The frames are **not** compared with the genuine engine's (no genuine frame stream exists for this item);
the simulation behind them is inferred to equal the genuine engine's, not checked by the picture tool: the item is built by the same constructor and configuration as the §3 comparison, but the tool does not compare its states with the golden (§3's comparison does that for the item itself). The animation is made by `tools/media/wire32_readme_visual.py` (41 frames, 3.84 s, 769,156 bytes; `--check`
regenerates it and compares).

<p align="center"><img src="../media/wire32-e2m8-exit.gif" alt="The readout of a synthetic E2M8 run: the telefragged Cyberdemon walks through its death states and the level exit is requested" width="640"></p>

*The E2M8 boss death that ends the level (item BOSSE2M8).* The player stands inside the telefragged Cyberdemon, so the 3D view is the arena wall; the readout carries the death states and the exit request.
Same tool (57 frames, 4.76 s, 163,221 bytes); the same limit: the frames are not compared with the genuine engine's, the state is.

## 1. What wire 32 is

`PlayerMonstersEpisode2V3` (policy 32) is wire 31 plus the Episode 2 monsters: floating (the float branch of `P_Move`, `P_ZMovement`'s float rule, no friction in the air, a floater put
on its floor by a teleport), the Cacodemon with its bite and `MT_HEADSHOT`, the Lost Soul's charge, slam, floor bounce, ceiling slide and removal, the Cyberdemon with its radius of 40 (ruling K7),
`A_Hoof`, `A_Metal`, the three-rocket volley and a monster's `MT_ROCKET`, `A_BossDeath` by episode with the E2M8 exit, the episode number as a constructor argument (1 or 2), and a monster's line
clears outside its own turn. A read of a mobj the original has freed (a removed Lost Soul, a respawned corpse) is a typed refusal that names its reader (ruling K5). Wires 1 to 31 are frozen (§10).
The session, the intermission, the finale, the sky by episode, the BFG, the super shotgun and the other monsters are not in it. The capture is `DSIM` 48: `DSIM` 47 plus one field, `level.episode`,
with every other change a widened domain.

## 2. Decisions and rulings

Decisions Y1 to Y37 are in the [note](../M7A_REFERENCE_INVESTIGATION.md#wire-32-choices-taken-without-a-ruling-y1-onward), each with its C citation, what the original does, the port, why and the
evidence. **Sign-off: the owner took Y22 and Y26 on 2026-12-16 (Y22 as a widening of a value domain inside wire 32's own unfrozen format, not a format change; Y26 as written) and signed every other one as written on 2026-12-18 (03:31 America/Los_Angeles).** The right-hand column says what kind of evidence each rests on, as the note states it.

| Decision | Subject | Evidence the note gives |
| --- | --- | --- |
| Y1 | What the `DSIM` 48 reader checks of the monsters before their steps | the reader reads every genuine capture (a consistency check, not an equality) |
| Y2 | A stale reference after the zone gives the block out again (the encoder) | run: the `T` row `SKULLFRE,678,stale_blast` |
| Y3 | The two missiles have no refusal of their own (superseded at step 5) | read |
| Y4 | `A_BossDeath` under episode 2 refuses until step 6 (superseded by Y24) | run: BARONM8 to its refusal |
| Y5 | The episode is a constructor argument, 1 or 2 | read |
| Y6 | What the reader checks of a floater | run (reader on genuine captures); Rust-only for the two refusing fault hooks' reader refusals |
| Y7 | A floater whose target was freed refuses the tic at its float rule | run: FLTFREE, FLTKEEP |
| Y8 | The vertical invariant's case (g) for a floater | **Rust-only** tests; run: FLTSTEP, FLTCRUSH, FLTRISE reach the forms |
| Y9 | A freed read names its reader | **Rust-only** test; run: FLTFREE for `FloatTarget`, no genuine item for the other readers |
| Y10 | The `T` row of a float rule's freed read is computed from the dumps | run: FLTFREE at 1153 |
| Y11 | A slam inside `P_ThingHeightClip` is followed | run: SOULCLIP, SOULNEST, SOULWCLP |
| Y12 | The Lost Soul in `K` and the reader's Lost Soul rules | run (reader on genuine captures) |
| Y13 | Planted faults that build states the original cannot reach | run: variants caught by test-only hooks |
| Y14 | The freed-read kinds a Lost Soul reaches | run: SKULLFRE, SOULATK, CHASEFRE; `FaceTarget` and `MissileOwner` not built for a freed soul |
| Y15 | `P_ChangeSector` reads each cell's list live | run: SOULNEST (the relink); **Rust-only** `wire32_change_sector_tests` for the rest |
| Y16 | A W1 line a nested move cleared reads 0 for the rest of the turn | **Rust-only**: no genuine item reaches the changed read |
| Y17 | A line the player used or shot reads 0 to a monster's later move | **Rust-only**: read, not run |
| Y18 | A Cyberdemon's `A_BossDeath` is refused until step 6 (replaced by Y24) | run to the refusal |
| Y19 | The type envelope binds the Cyberdemon's height of 110 | read |
| Y20 | The reader's Cyberdemon rules | run (reader on Rust captures; genuine captures carry no events) |
| Y21 | Planted faults in a header: a header variant builder and a test hook | run: `maxrad` caught at 71, 17 and 10 |
| Y22 | The boss-death record gains outcomes 4 and 5 after step 1 pinned `DSIM` 48 (taken by the owner) | **Rust-only** reader tests; the genuine captures carry no events |
| Y23 | The E2M8 exit is the tic's exit by the existing rule | run: BOSSE2M8, BOSSRET, BOSSTWO, BOSSLATE |
| Y24 | The Cyberdemon's `A_BossDeath` follows the C under both episodes | run: CYBE1M8; **Rust-only** `the_boss_death_rule_follows_the_episode` |
| Y25 | The berserk item is also played under policy 31 | run: BERFULL over `DSIM` 47 and 48 |
| Y26 | The real-map tool's genuine side re-keys through `wire29_genuine.py`'s globals (taken by the owner) | tool design |
| Y27 | Script tiers: Tier 1 generated, Tier 2 hand-authored | evidence choice |
| Y28 | The Episode 1 control under policy 32 | §6 |
| Y29 | The limits probe is committed as `tools/local/episode_limits.py` | §7 |
| Y30 | The simulation-level kinds of recording | §6 |
| Y31 | The harness runs in CI on synthetic items (CHAIN2, SECRET2) | CI; §12 |
| Y32 | A freed-read stop is not confirmed by the genuine observer on the real maps | deferred to D50 |
| Y33 | The synthetic items' WADs are played as one merged file | the harness's `--selftest` |
| Y34 | The Tier 1 recordings and the IWAD's second demo | §6 |
| Y35 | Tier 2 is not authored in this step | §14 |
| Y36 | The names of the episode tools | naming |
| Y37 | The live `P_ChangeSector` walk has a visit budget, and a walk past it refuses the tic (`StoreError::VisitLimit`) | **Rust-only**: a test-only cut of the budget reaches the refusal; no walk on any map reached it (§9.3) |

The owner's rulings that wire 32 carries are K1 to K12 and the rulings of 2026-12-01 to 2026-12-03 in the note's [Rulings](../M7A_REFERENCE_INVESTIGATION.md#rulings) (among them K5, a read of a freed
thing stops the tic with a typed refusal, and K7, the Cyberdemon's radius of 40 against every argument that used `MAXRADIUS`).

## 3. The genuine items against the Rust simulation

53 items, each run in the strict, overflow and address builds of the genuine engine (identical and clean; the address runs have leak detection disabled, `detect_leaks=0`, which is not LeakSanitizer
coverage), their states encoded by the independent `DSIM` 48 encoder (`tools/reference/level_snapshot_wire32.py`) and compared with the Rust capture at every tic. The first 17 are
`tools/reference/e2_wad.py`'s (Phase 1: their dump sets are pinned by the frozen `tests/reference/e2_genuine.txt`), the other 36 are `tools/reference/wire32_wad.py`'s. The golden is
`tests/reference/wire32_state.txt`: 53 `I` rows, 17,629 `C` rows (the sum of the captures column below), 73 `V` rows and 5 `T` rows (read from the committed file on 2026-12-15). The comparison is
`wire32_genuine_tests::wire_32_equals_the_genuine_engine_up_to_each_items_end` (ignored; CI's commands in
[TESTING](../TESTING.md#wire-32-the-episode-2-monsters-against-the-genuine-engine)): equal at every capture of every item to its end, where an item the port refuses stops at the refusal tic of its `T` row and
BOSSE2M8, BOSSRET, BOSSTWO and BOSSLATE end at the exit tic. The goldens' check figures at the final code, from a fresh work folder, are in §13.

| Item | Mode, map, skill | What it does | Tics | Captures | Planted faults (first differing capture) |
| --- | --- | --- | ---: | ---: | --- |
| SKULLPL | registered, E2M1, 3 | a Lost Soul charges and slams the player: the damage draw, the thrust, the nested A_Look and A_Chase | 200 | 201 | `slamdmg` 113; `nolook` 113 |
| SKULLSHT | registered, E2M9, 3 | a charging Lost Soul shot by the pistol: momentum zeroed, thrust, no pain, MF_SKULLFLY kept | 300 | 301 | `shotfly` 145 |
| SKULLWAL | registered, E2M2, 3 | the charge stopped by an ML_BLOCKMONSTERS line: momz carried one tic, then the slam path | 200 | 201 | `walmomz` 124 |
| SKULLPK | registered, E2M3, 3 | the charge meets a stimpack: a slam (draw, no damage) and a stop | 300 | 301 | `nolook` 82; `pickup` 82 |
| SKULLFLR | registered, E2M4, 3 | the charge meets a raised floor: momz negated (a bounce) and the charge goes on | 200 | 201 | `bounce` 148 |
| SKULLCEI | registered, E2M5, 3 | the charge meets the ceiling: momz zeroed, then negated (no bounce) | 200 | 201 | `ceil` 178 |
| SKULLDIE | registered, E2M6, 3 | a Lost Soul shot dead: no kill counted, MF_NOGRAVITY kept, removed at S_NULL | 237 | 238 | `soulnull` 155; `soulgrav` 122 |
| SKULLFRE | registered, E2M7, 3 | a barrel slammed by a Lost Soul keeps it as `target` after the skull is removed and freed; the barrel's explosion passes it as the damage source | 744 | 745 | `soulswp` 411 |
| CACOATK | registered, E2M1, 4 | a Cacodemon on Nightmare: MT_HEADSHOT at speed 20 | 200 | 201 | `headfast` 21 |
| CACOBITE | registered, E2M5, 3 | a Cacodemon beside the player: A_HeadAttack bites, (P_Random()%6+1)*10, with no sound | 150 | 151 | `biteroll` 48 |
| CACOFLR | registered, E2M2, 3 | a Cacodemon resting on its floor never floats toward the player on a balcony above | 300 | 301 | `floatrest` 15 |
| CYBATK | registered, E2M3, 3 | a Cyberdemon close to the player: rockets, A_Hoof, its own blast does not hurt it | 200 | 201 | `immune` 54 |
| CYBRANGE | registered, E2M4, 3 | a Cyberdemon 1,536 units away: P_CheckMissileRange halved and capped at 160 | 702 | 703 | `cybcap` 251 |
| BOSSE2M8 | registered, E2M8, 3 | the Cyberdemon telefragged on E2M8: A_BossDeath, G_ExitLevel, the victory with no intermission, the E2TEXT finale and VICTORY2 | 1980 | 134 | `bossmap` 133; `e1text` (stream only) |
| BOSSE2M7 | registered, E2M7, 3 | the Cyberdemon telefragged on E2M7: A_BossDeath does nothing | 280 | 281 | `bossany` 133 |
| BARONM8 | registered, E2M8, 3 | a Baron telefragged on E2M8: A_BossDeath does nothing on episode 2 | 280 | 281 | `bossmap` 71 |
| BOSSDEAD | registered, E2M8, 3 | the Cyberdemon telefragged on E2M8 by a player who dies on a 20-damage floor before its DIE10: no exit | 376 | 377 | `bossalive` 230 |
| FLTSTEP | registered, E2M1, 3 | a Cacodemon blocked by a step 64 high rises 4 units a move with MF_INFLOAT, crosses, and is put on the step by P_ZMovement; registered | 250 | 251 | `stepfloat` 101; `inflt` 146; `infset` 101; `floatret` 101; `floatgate` 102 |
| FLTLEDGE | registered, E2M2, 3 | a Cacodemon leaves a ledge 96 high at that height, lowers itself under a doorway 112 high, and floats down to its target once near; registered | 402 | 403 | `ceilfloat` 203; `zsnap` 59; `floatdist` 387; `dropfloat` 38 |
| FLTUP | registered, E2M3, 3 | a Cacodemon off a ledge 64 high floats up toward the player on a balcony 128 high; registered | 352 | 353 | `floatup` 240 |
| FLTPUSH | registered, E2M4, 3 | a hovering Cacodemon hit by rockets drifts with no friction, and killed it falls; registered | 452 | 453 | `airfrict` 214; `cacograv` 298; `killfloat` 298 |
| CACOHIGH | registered, E2M6, 3 | a Cacodemon whose bottom is above the player's top bites him: P_CheckMeleeRange has no height test; registered | 200 | 201 | `biteheight` 42 |
| FLTTELE | registered, E2M5, 3 | a hovering Cacodemon crosses a WR 97 teleport line, lands on its floor and stays there; registered | 250 | 251 | `teleflr` 147 |
| FLTFREE | registered, E2M1, 3 | a Cacodemon hovering in its spawn state keeps a killed imp as its target; the corpse respawns (respawnparm) and is freed, and the float rule reads it; registered | 1202 | 1203 | - |
| FLTKEEP | registered, E2M2, 3 | a Cacodemon held in the air with MF_INFLOAT keeps a killed imp as its target; the corpse respawns (respawnparm) and is freed, and the float rule never reads it; registered | 1762 | 1763 | `floatgate` 805 |
| FLTCRUSH | registered, E2M3, 3 | a fast crusher presses a hovering Cacodemon below its floor and lets it up; registered | 230 | 231 | `press` 119 |
| CACOFACE | registered, E2M4, 3 | a Cacodemon turns to a strafing player in A_HeadAttack; its balls cross a W1 plat line inertly; registered | 214 | 215 | `headface` 84; `headline` 92 |
| CACOSKY | registered, E2M5, 3 | a Cacodemon ball meets a line whose back sector has a sky ceiling and is removed with no explosion; registered | 152 | 153 | `headsky` 96 |
| FLTRISE | registered, E2M1, 3 | a Cacodemon thrown off a ledge by a barrel's blast hovers with no target; a crusher stopped low keeps it pressed below its floor, and woken, its float branch raises it past its ceiling; registered | 351 | 352 | `floatlow` 203; `nulltgt` 72 |
| SOULSPL | registered, E2M1, 3 | a charging Lost Soul slams a stimpack in the first half of a split move and the second half still moves it; registered | 400 | 401 | `splitstop` 58 |
| SOULSAW | registered, E2M2, 3 | the chainsaw hits a charging Lost Soul: momenta zeroed, no thrust, no pain, and the charge ends at its next turn; registered | 403 | 404 | `sawthrust` 137 |
| SOULTELE | registered, E2M3, 3 | a charging Lost Soul crosses a teleport line: momenta zeroed, MF_SKULLFLY kept, the second half of its move from the destination; registered | 400 | 401 | `telemom` 226 |
| SOULGIB | registered, E2M4, 3 | a fast crusher kills a Lost Soul and crushes it into giblets before S_NULL: never removed; registered | 410 | 411 | `gibskull` 105 |
| SOULATK | registered, E2M5, 3 | a Lost Soul kills the player; a crusher kills it and its removal frees it, and P_DeathThink reads the freed attacker; registered | 1154 | 1155 | `deathturn` 666 |
| SOULCLIP | registered, E2M1, 3 | a Lost Soul starts a charge over a stimpack and a crusher's P_ThingHeightClip slams it there in the same tic, with the nested look and chase step; registered | 264 | 265 | `clipcheck` 218 |
| SOULNEST | registered, E2M1, 3 | a crusher's clip slams under a Lost Soul at a step: the clip keeps a failed nested attempt's heights; a nested move into the next block skips the old block's things; it crosses a W1 plat line, cleared at once; registered | 403 | 404 | `platkeep` 285; `clipheights` 71; `iterkeep` 285 |
| CHASEFRE | registered, E2M1, 3 | a Baron in its spawn state keeps a Lost Soul it killed as its target; the soul is freed; a crusher's pain sends the Baron to A_Chase, which reads the freed soul; registered | 257 | 258 | - |
| SOULWAKE | registered, E2M1, 3 | a Lost Soul's slam wakes a sleeping Demon into a chase step: the epilogue stops the Demon and the soul keeps its charge; registered | 160 | 161 | `slamself` 92 |
| SOULWCLP | registered, E2M2, 3 | a crusher's clip slams a sleeping Demon under a charging Lost Soul and wakes it into a chase step: the epilogue stops the Demon, the soul keeps its charge and takes the Demon's heights; fastparm; registered | 124 | 125 | `slamself` 60; `clipother` 60 |
| WAKEHIT | registered, E2M1, 3 | a sleeping Baron shot by the pistol in its spawn state wakes in the players phase; its chase step crosses a W1 plat line, which reads 0 when it crosses back; registered | 451 | 452 | `platkeep` 35 |
| WAKEROCK | registered, E2M2, 3 | a sleeping Baron hit by a rocket in its spawn state wakes in the rocket's turn; its chase step crosses a W1 plat line, cleared at once; registered | 263 | 264 | `platkeep` 94 |
| CYBEDGE | registered, E2M1, 3 | the player walks 6 units into a sleeping Cyberdemon's box: MAXRADIUS 32 against its radius 40; registered | 140 | 141 | `maxrad` 71 |
| CYBBOX | registered, E2M2, 3 | a floor rises under a sleeping Cyberdemon's edge, outside the sector's block box: not clipped; registered | 112 | 113 | `maxrad` 17 |
| CYBSTOMP | registered, E2M3, 3 | the player teleports 4 units into a sleeping Cyberdemon's box: no telefrag; registered | 72 | 73 | `maxrad` 10 |
| CYBVOLL | registered, E2M4, 3 | a Cyberdemon's volley turns to the strafing player and fires on at his body; registered | 130 | 131 | `cybdead` 74; `cybface` 50 |
| CYBFREE | registered, E2M5, 3 | a Cyberdemon woken by a Lost Soul's slam kills it with a rocket; the soul is freed and the volley turns toward it; fastparm; registered | 202 | 203 | `cybdead` 147 |
| BOSSLATE | registered, E2M8, 3 | the Cyberdemon telefragged on E2M8 enters S_CYBER_DIE10 and A_BossDeath exits; later in that tic the player's rocket explodes at a wall in its own turn and kills him: the exit stands; registered | 144 | 134 | `deathexit` 133 |
| BOSSSOON | registered, E2M8, 3 | the player, against a wall, fires a rocket that explodes at its spawn and kills him in the players phase of the tic the Cyberdemon enters S_CYBER_DIE10: no live player, no exit; registered | 185 | 186 | `soonalive` 133 |
| BOSSTWO | registered, E2M8, 3 | two Cyberdemons on E2M8 telefragged in turn: the first's S_CYBER_DIE10 with the second alive does nothing, the second's with the first dead exits; registered | 292 | 257 | `bossnone` 131; `bosscorpse` 256 |
| BOSSRET | retail, E2M8, 3 | the Cyberdemon telefragged on E2M8 in retail: A_BossDeath exits | 280 | 134 | `retmap` 133 |
| CYBE1M8 | registered, E1M8, 3 | a Cyberdemon telefragged on E1M8 (episode 1): A_BossDeath returns at the type test, the tag-666 floor stays; registered | 280 | 281 | `bossswap` 133 |
| BOSSE1M8 | retail, E1M8, 3 | a Baron telefragged on E1M8 (episode 1): A_BossDeath lowers the tag-666 floor; retail | 280 | 281 | `bossswap` 71 |
| BERFULL | registered, E2M1, 3 | berserk at 100 health (taken, no health), a second pack (the strength counter reset to 1), a soulsphere (200) and a third pack (200 kept); registered | 145 | 146 | `bergive` 10; `berstr` 84; `berclamp` 118 |

The `T` rows (the session tic at which the port must refuse a read of a freed mobj, pinned from the genuine dumps): `SKULLFRE,678,stale_blast`, `FLTFREE,1153,float_freed`,
`SOULATK,1025,attacker_freed`, `CHASEFRE,168,chase_freed`, `CYBFREE,170,face_freed`. Three more items run the same policy over frozen wires: WAKEHIT and WAKEROCK (a sleeping monster woken by the player's
damage outside its own turn, whose first `A_Chase` step crosses a W1 plat line) and BERFULL, projected over `DSIM` 46 and 47 by `tools/reference/wire32_wake_goldens.py` into
`tests/reference/wire32_wake_state.txt`; wires 30 and 31 first differ from the genuine engine on the two wake items (the known gap in
[COMPATIBILITY](../COMPATIBILITY.md#silent-divergence-in-wires-30-and-31-a-line-crossed-or-cleared-outside-a-monsters-own-turn)), wire 32 equals it, and wire 31 equals it on BERFULL.

**Rust-only evidence, not compared with the genuine engine** (also the right-hand column of §2): Y8's `wire32_tests` cases beyond the items that reach them; Y9's freed-read kinds that no item reaches
(`FaceTarget`, `MissileOwner`, `MeleeTarget`); Y15's live walk beyond a relink (`wire32_change_sector_tests`); **Y16** (`wire32_line_clear_tests`, four tests); **Y17**
(`wire32_line_clear_tests`: a use and a gun shot cleared in the players phase, the ninth-entry case; read, not run, and each of seven hand mutations fails at least one of the tests); **Y22**'s outcomes 4 and 5
of the boss-death record (the genuine captures carry no events); the `DSIM` 48 reader's refusals (`wire32_tests`, `wire32_reader_boundary_tests`, `wire32_reader_mutation_tests`); the mutation survivors' tests of §9 (`wire32_mutation_tests`, `wire32_reader_mutation_tests`); the instance of Y24 for episode 1.

## 4. Faults caught

73 `V` rows. Each is a planted fault in the genuine C (a patched copy of one `.c` file, or of `p_local.h` for `maxrad`) that must first differ from the genuine run at a capture the tool pins; the port's
test-only hooks, which behave like the variant, are compared with the variant's digests and are caught at the same capture (the last column of §3 gives each first differing capture).
Faults that build a state the original cannot reach are compared by bare digest, since the `DSIM` 48 reader refuses the state (Y13). The tool's self-test shows the comparison can fail; the figures from
the fresh run are in §13. The hooks are `#[cfg(test)]`; they are not in a release build.

## 5. Registered and retail

Two of the items run in retail (BOSSRET, BOSSE1M8); every other item runs in registered. The paths these items run (`p_enemy.c`, `p_mobj.c`, `p_map.c`, `p_inter.c` and `p_telept.c`) read the game mode in the two tests of
`A_BossDeath` (p_enemy.c:1616 and 1708) and in `A_PlayerScream` (p_enemy.c:1999, which picks the player's death sound below -50 health in commercial mode only; the
[census](../M7A_REFERENCE_INVESTIGATION.md#the-gamemode-census-ruling-r3) marks that read handled and the same in both modes), so registered proves the rest and the two boss items in retail prove the `A_BossDeath` tests. The rows of the `gamemode` census that wire 32 owns are p_enemy.c:1616 and 1708 and g_game.c:1389 and 1394, in the
[note's census](../M7A_REFERENCE_INVESTIGATION.md#the-gamemode-census-ruling-r3). The real-map recordings of §6 are played in both modes.

## 6. The nine maps: the load table and the real recordings

The harness is `tools/local/episode_real.py` with `crates/doom-sim/examples/episode_real.rs` and the genuine side `tools/local/episode_genuine.py` (Y26, Y36); the commands are in
[TESTING](../TESTING.md#the-nine-maps-of-episode-2). Tier 1 recordings (Y27, Y34): for each of the nine maps, three of 2,100 tics (idle, seeded chaos, chaos without use), in the kinds `own`, `skill0`, `skill1`, `skill2`, `skill4`,
`respawn`, `fast` and `both` (Y30), in registered and retail, plus the IWAD's second demo, and the Episode 1 control (Y28). Each run is compared with the genuine engine at the simulation level, level by level and capture by
capture. A Rust refusal on a real map is a typed stop, counted by its error, map, skill and mode; playing past one is not built (D50, Y32). The synthetic form, CHAIN2 and SECRET2 through the same tool with no IWAD,
runs in CI (Y31).

**The cold run.** The figures below are of the final code, `6571bdce`, run on 2026-12-16 (America/Los_Angeles) by the evidence agent from a detached worktree at that commit, in a work folder made new for the run: no
genuine digest was kept from any earlier run, and every genuine run of this pass was run (the harness reports the genuine side of each run as "run and kept", never "kept"). The stages ran one after another in one script,
nothing else heavy on the machine; the harness used its committed job cap of 5.

**The load table** (`--load-table`, the load probe on each mode's IWAD copy at every map and skill of Episode 2):

| Mode | (map, skill) pairs | Load | Refused |
| --- | ---: | ---: | ---: |
| registered | 45 | 45 | 0 |
| retail | 45 | 45 | 0 |

All 90 load; no `Dimensions` refusal (Y19) or any other refusal occurs on the nine maps, and the two copies give the same lines. The control on Episode 1, run as an extra step while the limits stage ran (the probe binary
called directly with `--episode 1` on each copy, outside the harness's commands): 45 of 45 pairs load in each mode, 90 of 90, and the two copies give the same lines.

**The comparison** (`--episode 2 --mode both --kind own,skill0,skill1,skill2,skill4,respawn,fast,both --jobs 5 --selftest`): exit 0, wall time 13,185 s (measured by the stage script).

| Kind | Skill | Registered: runs, captures equal | Retail: runs, captures equal |
| --- | ---: | ---: | ---: |
| `own` | 3 | 28, 59,047 | 28, 59,047 |
| `skill0` | 0 | 28, 59,047 | 28, 59,047 |
| `skill1` | 1 | 28, 59,047 | 28, 59,047 |
| `skill2` | 2 | 28, 59,047 | 28, 59,047 |
| `skill4` | 4 | 28, 59,047 | 28, 59,047 |
| `respawn` | 3 | 28, 59,047 | 28, 59,047 |
| `fast` | 3 | 28, 59,047 | 28, 59,047 |
| `both` | 3 | 28, 59,047 | 28, 59,047 |

448 runs (16 batches of the 28 recordings: the 27 Tier 1 recordings and the IWAD's second demo) and 944,752 captures compared, **every one equal**; 448 runs complete (each ends at its recording's end), **0 typed stops**
and **0 failures**. The genuine engine's level list equals the port's in 448 of 448 runs: 448 new levels and 490 reborn reloads, **0 exits** and **0 victories**; 10 genuine respawns (`skill4` 2 and 2, `respawn` 1 and 1,
`both` 2 and 2, registered and retail).

| Freed read (kind) | Map | Skill | Mode | Runs |
| --- | --- | ---: | --- | ---: |
| none | | | | 0 |

**Freed-read stops: 0**, of any kind, map, skill or mode; **other typed stops: 0** (decision D50 stays open: there is nothing to play past on these recordings). The harness's self-test passed both checks: a changed Rust command at
session tic 100 first differs at (level 0, leveltime 101), and an extra genuine `P_Random` draw at session tic 200 first differs at (level 0, leveltime 201), each on `own` E2M1_E21IDLE.

**The Episode 1 control** (Y28; `--episode 1 --mode retail --kind own --jobs 5`, the 61 recordings of `m4b_real_results.json` played under policy 32): exit 0, wall time 2,843 s; 61 runs, 196,833 captures compared, all
equal; 61 complete, 0 typed stops, 0 failures; the level lists equal in 61 of 61 (61 new, 42 reborn, 0 victories, 0 respawns).

The harness's `--summary` over the folder: 509 runs, 0 freed-read stops, 0 other typed stops, 0 failures.

**The synthetic self-tests** (`--synthetic --selftest --no-cache --jobs 2`, the CI form; no IWAD): exit 0. CHAIN2, 97 of 97 captures equal, 2 genuine levels; SECRET2, 310 of 310 captures equal, 4 genuine levels; both complete.
The five planted checks each behave as required: a changed Rust command at session tic 20 first differs at (0, 21); an extra genuine `P_Random` draw at session tic 30 first differs at (0, 31); a Rust refusal of the first
carried load **fails** the item (72 of 97 captures equal, then `Load(SelfTest)` at session tic 129), not a typed stop; and CHAIN2's and SECRET2's dump sets from the merged WAD equal `e2_genuine.txt`'s. The harness can fail.

**The job-cap trial (jobs 5, 8, 5) was measured once, and not at the final code.** *It is an earlier observation, not this record's figures:* it ran on 2026-12-15 with the pre-fix tool version at `ae85a4b5`,
warm, with nothing else heavy on the machine, the work folder `~/scratch/m7a/real32` and the binaries (built from `~/src/DOOM`) both on ext4. It ran
the same 448 Episode 2 runs three times, every genuine run read from its kept digest, so it times the port's side and the digest comparison and not the genuine engine. Wall 2,732.6 s at 5 jobs,
2,198.3 s at 8 and 2,712.3 s at 5 again; peak summed Pss of the process tree 261 MiB, 385 MiB and 261 MiB; no swap; the per-run results identical in all three and 0 failures. It was not repeated for the
cold run at `6571bdce`, and no trial was ever run cold (with the genuine engine running). The committed cap stays 5: the trial's rule leaves raising it to the owner, who has not ruled.

*Earlier observation, not this record's figures (kept-digest runs of the pre-fix tool version at `ae85a4b5`, logged in the session's scratch notes on 2026-12-15; the cold run above agrees with it in every count it
gives):* 509 runs (448 on Episode 2 in 16 batches of 28, 61 on Episode 1), all complete, 0 typed stops, 0 failures; the genuine level lists equal the port's in 509 of 509; on Episode 2,
448 new levels, 490 reborn, 0 exits and 0 victories, and 10 respawns. The 27 recordings regenerated from their scripts matched their digests. The warm job-cap trial of the same tool version is the paragraph above.
**No recording reached an exit on a real map (0 exits in the cold run above); §14 says what covers the paths a Tier 2 walk would reach.**

## 7. Limits

The static limits of the [note's §7](../M7A_REFERENCE_INVESTIGATION.md#7-static-limits) counted again on the recordings by `tools/local/episode_limits.py` (Y29), a counters variant of the strict Episode 2 runner, in both modes at
screen size 10.

From the cold run of §6 (`episode_limits.py --jobs 5`, a work folder made new for it, at `6571bdce`, 2026-12-16): exit 0, wall time 772 s; 432 runs (the 27 Tier 1 recordings in the eight kinds, both modes; the IWAD's
second demo is not among the limit runs), 0 not clean. The two modes give the same figures in every row, so one column serves both:

| Limit | Highest, registered and retail | Map | Limit in the C |
| --- | ---: | --- | ---: |
| intercepts | 30 | E2M6 | 128 |
| spechit | 2 | E2M5 | 8 |
| plats, ceilings, buttons, `P_FindNextHighestFloor`'s list | no value: the counter never fired on any recording | - | 30, 30, 16, 20 |
| thinkers | 336 | E2M5 | - |
| mobjs | 318 | E2M5 | - |
| zone, `PU_LEVEL` and `PU_LEVSPEC` bytes | 563,268 | E2M7 | 6,291,456 |
| zone, non-purgeable bytes | 1,837,888 | E2M7 | 6,291,456 |
| zone at load, level bytes | 563,056 | E2M7 | 6,291,456 |
| zone at load, non-purgeable bytes | 1,837,676 | E2M7 | 6,291,456 |
| savegame on the 32-bit layout, bytes | 80,982 | E2M2 | 180,224 |
| visplanes | 30 | E2M4 | 128 |
| drawsegs | 44 | E2M5 | 256 |
| vissprites | 39 | E2M3 | 128 |
| openings | 1,330 | E2M3 | 20,480 |
| solid segments (peak) | 11 | E2M5 | 32 |

Events, in each mode: 0 intercept overflows, 0 spechit overflows, 0 ceilings dropped for want of a slot, 0 stops of `P_FindNextHighestFloor`'s list, 0 frames that drop a drawseg, 0 frames that drop a vissprite. No limit
is reached on these recordings; this is a count over generated recordings, not a bound for a player's own play of the maps.

## 8. Fuzzing and sanitizers

The target is `fuzz/fuzz_targets/wire32_dsim48.rs`, which calls `Diagnostic::decode_episode2_v3` (the `DSIM` 48 reader); its seeds come from `tools/reference/wire32_fuzz_seeds.py`, which writes them from the genuine
items' captures. The figures are of commit `57f1f46c`, run on 2026-12-16 (America/Los_Angeles) with `cargo-fuzz 0.13.2` and rustc `1.101.0-nightly` (`1c3a65069`, 2026-11-02), in a fresh scratch folder with copies of the corpus.
The commit `6571bdce` that follows it changes only test modules and an example's documentation, so the campaigns ran at the code the final head has. **Four things are
distinguished here, as they are not the same:**

- **Target compiled.** All 79 fuzz targets built with `cargo +nightly fuzz build --sanitizer address`, exit 0; the coverage build of `wire32_dsim48` (`--sanitizer none`) built, exit 0. `cargo fmt --manifest-path fuzz/Cargo.toml --all -- --check` exits 0.
- **Seed replay.** The seed tool wrote 237 seed files ("53 items, 237 seeds", every one of its 16 cases reached; exit 0). `wire32_dsim48` with `-runs=0` on the address-sanitizer build: exit 0, "Done 238 runs in 3 second(s)", coverage 2451, features 5716, corpus 147.
  This is a replay of the seeds, not a campaign.
- **Sanitizer campaign (address sanitizer with LeakSanitizer on).** `ASAN_OPTIONS` and `LSAN_OPTIONS` unset (leak detection on), `-max_total_time=1201 -max_len=131072 -seed=1 -timeout=20 -rss_limit_mb=2048`: exit 0, "Done 1,052,781 runs in 1202 second(s)",
  coverage 2451 to 3262, features 5716 to 8296, corpus 147 to 874; no crash, leak, timeout or out-of-memory, and no artifact.
- **Coverage-guided campaign (`--sanitizer none`).** The same options and a fresh copy of the 237 seeds: exit 0, "Done 3,397,089 runs in 1202 second(s)", coverage 1386 to 2213, features 3286 to 5076, corpus 144 to 962; no crash, timeout or out-of-memory, and no artifact.
  There is no leak detection in this build.

**The planted leak.** A temporary line in the target (`std::mem::forget(capture)`, after its assertions), not committed, built with the address sanitizer: the seed replay with leak detection on fails, LeakSanitizer reporting "detected memory leaks"
and "8600 byte(s) leaked in 2 allocation(s)", libFuzzer exit status 77, `cargo fuzz` exit 1, one `leak-` artifact. The same replay with `ASAN_OPTIONS=detect_leaks=0` passes (exit 0, "Done 475 runs"): **disabled leak detection is not LeakSanitizer
coverage**, and the campaign above is LeakSanitizer coverage only because it ran with leak detection on. The line was reverted (`git diff` empty, tree clean), the target rebuilt and the replay passed again (exit 0, "Done 238 runs").

**Limits.** Both campaigns ran beside a mutation pass on the same machine, so their run counts are not speed figures and the two counts are not comparable as throughput. Not run: fuzzing on Windows or macOS; the seed tool's failure self-test
(an impossible case must fail) was not repeated at this commit (it was seen to fail, exit 1, on 2026-12-15 at `b6986581`); the seeds were not compared byte for byte with the earlier captures.

## 9. Mutation testing

`cargo-mutants 27.1.0` with `cargo-nextest`, `-j 2`, over `git diff 3bb61d4 b6986581` of `crates/doom-sim/src` without the six wire 32 test files (4,582 patch lines, 33 files; `doom-render`'s
sources do not change in the range), in a clone at `b6986581`; line numbers are those of that tree, except in the visit-budget paragraph of §9.3, whose `planes.rs` numbers are those of `57f1f46c` (the hook it adds moves the later lines of that file down by five). Passes 1 and 3 ran beside the cold real-map pass or other work, so their durations are not timing figures.

| Pass | Tests | Mutants | Caught | Missed | Unviable | Timeout |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | the non-ignored tests whose names contain `wire32`, library only | 981 | 349 | 540 | 92 | 0 |
| 3 | the ignored genuine comparisons (CI's wire 32 filter list, `wire32_wake_genuine_tests` and `the_dsim48_reader_reads`), on the 440 pass-1 misses outside `diagnostic.rs` and `original_registry.rs` | 440 | 317 | 123 | - | 0 |

Pass 3 ran in two parts (197 mutants, then the other 243 after a pause; 148 and 169 caught). The 100 pass-1 misses in `diagnostic.rs` (48) and `original_registry.rs` (52) are reader checks and
type predicates, which a genuine capture cannot fail; they are answered by Rust-only tests or a stated equivalence. After passes 1 and 3: 666 caught, 92 unviable, 223 surviving (123 and the 100).
**The full-library pass.** By the owner's ruling of 2026-12-16 (option 1) the whole `doom-sim` library's non-ignored tests (1,129) were run against the
not-killed mutants only: 71, not 79, since the 8 visit-budget mutants of §9.3 are now killed. At `57f1f46c`, cargo-mutants 27.1.0 with nextest, library tests only, two jobs:

| Pass | Tests | Mutants | Caught | Missed | Unviable | Timeout |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| full library | every non-ignored `doom-sim` library test | 71 | 0 | 71 | 0 | 0 |

No test anywhere in the library fails under any of the 71, so the table of §9.3 stands as it is: 32 equivalent, 22 inside test-only fault hooks, 17 unreachable
(16 of them compiled only outside the test build, which no library test contains, so this pass cannot judge them either way). The later test-only commit `6571bdce`
changed no code outside tests. Final accounting of the 981: 818 caught (666 by passes 1 and 3, 152 by the new tests), 92 unviable, 71 not killed, 0 surviving without an argument.

**CI's judging set.** By the owner's ruling (option A) the set with `doom-game`'s tests is judged on GitHub, by the `run-mutants` label on PR #103. Its result and the reconciliation
with the accounting above are in §9.4. No local hand run of that set was made.

### 9.1 The new tests and the accounting so far

Five commits add Rust-only safety tests, all non-ignored: `4c58d02e` (`crates/doom-sim/src/wire32_reader_mutation_tests.rs`, 15 tests, for the 100 reader survivors), `8b17c0a4`, `1c531a2d`, `fc97928c` and `57f1f46c`
(`crates/doom-sim/src/wire32_mutation_tests.rs`, 25 tests, for the 123 simulation survivors; `57f1f46c` adds the two tests of the visit budget and a `cfg(test)` cut of that budget in `planes.rs`). The later commit `6571bdce` tightens the assertions
and citations of both modules and changes no production code. They are Rust-only safety tests, not source equivalence; where a test's expected value is a C rule it is cited in the table of arguments in
the survivors' notes, which is kept in scratch (`keep_mutation/w32/reader_survivors.tsv` and `sim_survivors.tsv`) and is summarized below. Each of the 223 survivors was applied alone (its `cargo-mutants` diff, the patch applied, only the new module run,
the patch reversed); **a kill counts only when a test fails by assertion** (a panic or a build failure does not count: one test catches the panic of `player_monsters.rs:739`'s mutant and fails by assertion itself).

| Survivors | Count | Killed by the new tests | Equivalent | Hook (group T) | Unreachable | Surviving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| reader: `diagnostic.rs` 48, `original_registry.rs` 52 | 100 | 93 | 7 | - | - | - |
| simulation (pass 3's 123) | 123 | 59 | 25 | 22 | 17 | 0 |

Accounting after passes 1 and 3 and the new tests: 981 mutants = 349 + 317 + 152 caught (818) + 92 unviable + 71 not killed (32 equivalent, 22 hooks, 17 unreachable, 0 surviving). Checked against the tables: 349 + 317 = 666 caught
before the new tests; 223 - 152 = 71; 7 + 25 = 32 and 32 + 22 + 17 = 71; 818 + 92 + 71 = 981; every figure reconciles. The 152 are the 93 reader mutants, the 51 simulation mutants killed before `57f1f46c` and its 8. The full-library pass above caught none of the 71, so this is the final accounting of the local passes; CI's judging set is §9.4.

### 9.2 The reader survivors (100)

93 are killed by the 15 reader tests, grouped by the rule each pins (each mutant counted once, as the survivors' notes have it: the 93 are the sum): the capability predicates of the registry by profile (41, `each_capability_predicate_holds_from_its_profile_on`), the missile spawns and flags of the monsters (13), the sky events of the missiles
(11), the Lost Soul's float, gravity, charge and momentum rules (7), the Cacodemon's (6), the floater type rule (2), the cyborg-state predicates (2), the optional-handle rule (2, `an_unissued_target_handle_is_refused_by_dsim48_alone`), the player and attacker ranges (4), role admission (2), and singles for the registry
validation (1) and the bonus-statistics bound and statistics (2). (An earlier wording listed some mutants under two rules and its groups added to 82.) **7 are equivalent and survive**:

- `diagnostic.rs:2623:34` `|` to `^` in `validate_floaters`: `MF_FLOAT` (0x4000) and `MF_INFLOAT` (0x200000) share no bit, so `flags & (A | B)` equals `flags & (A ^ B)` for every `flags`.
- `original_registry.rs:1609:13` and `:1667:13`, `<` to `==`, `>` and `<=` (6): the loop bound of a compile-time `const _` assertion (1607-1621, 1664-1684). `<=` adds `t = 256`, where every predicate is false, so the assertion
  still holds; `==` and `>` make the loop vacuous, which no run observes. The same agreement is checked at run time by `the_type_masks_agree_with_their_predicates_on_every_ordinal`, which does not kill them.

### 9.3 The simulation survivors (123), by kind

**Killed (59)**, each by a test that fails by assertion with the mutant applied: the actor registry's closure and admission rules (10: `validate_state_with`, `admit_type`, `validate_state_cyborg`, `cyborg_callback`, the radius-zero
bound, with altered registries copied in the tests because no map can load one), `PlaneHost::clip_slam` (7: the clip puts the charging thing under the new ceiling, puts the ceiling back when no room is left, and takes the landing's heights when a
victim teleports or its teleport is refused), the Lost Soul's `move_z` and `slam_victim` (10, p_mobj.c:297-332 and p_map.c:258), the line-use predicates of `pursuit.rs` (5), `sector_block_boxes` and the dropoff bound (6), the freed-target reads
of the attacks (5), the monster policy's state entry (2), the active-roster profile gates (2), the placed monster's skill bit (2), the missile policy (1), the map preflight's live target outside the roster (1) and the 8 visit-budget mutants of the live `P_ChangeSector` walk (below).

**Equivalent (25), survive.**

| Mutants | Argument |
| --- | --- |
| `combat.rs:1245` (2), `floating.rs:116`, `lifecycle.rs:1075-1083` (the seven `\|` to `^` of `validate_type_original`), `skull.rs:43` (2) | the or-ed flags (`MF_SHOOTABLE`, `MF_FLOAT`, `MF_SKULLFLY`, `MF_SOLID`, `MF_SPECIAL`, `MF_INFLOAT`, the admission flags) are disjoint bits, so `\|` equals `^` |
| `lifecycle.rs:1076`, `:1077` and `:1078` (the three `\|` to `&`) | the mutant drops two of the bits 64, 128, 0x80000, 0x200000 from the flags admitted for an extended monster; none of the nine extended monsters in info.c carries any, and the extended path spawns no target; only an altered registry could tell, and no C or documented contract gives its answer |
| `floating.rs:95:18` and `:97:25` | differ only when `delta == 0` and `dist < 0`; `approx_distance` is not negative for any sum that fits `i32` and a larger sum panics in the tested build. Qualified: in a release build (wrapping, as in C) a target 16,384 units or more away on both axes gives `dist < 0`, outside every admitted map's coordinates |
| `skull.rs:226:23` `<` to `<=`, `skull.rs:246:48` and `planes.rs:758:36` `>` to `>=` | the result is the same: `momz == 0` is set to 0 either way (p_mobj.c:297-310, 331-332), and at `z + height == ceiling` the assignment gives `z` (p_map.c:550-551) |
| `pursuit.rs:329:5` `cleared_in_turn` to `vec![]` | `move_actor`'s hit already excludes the lines cleared earlier in the tic; only a sector movement, which records no clear, is pushed in between |
| `planes.rs:404:25` `\|\|` to `&&` | without the `Ownsec` fault no visited thing is pending: every removal unlinks at once (lib.rs:1308-1309, lifecycle.rs:1604-1606, world_pickups.rs:1390-1393, projectiles.rs:559-560) |
| `planes.rs:416:40` and `:416:63` (match guard and `&&` to `\|\|`) | the guard decides only for a thing whose own clip relinked it, a charging Lost Soul stepping after its slam; both versions refuse the same tic with `MapScaleError::Position` because a position outside the BLOCKMAP is outside the room, and an escaped missile's clip raises no error (p_map.c:1290-1291). Observed by a scratch probe, not committed: with the plats room's west wall made two-sided, a soul stopped by its slam that steps to x = -644 refuses the tic with `MapScale(Position)` at every RNG index |
| `teleport.rs:451:39` `\|\|` to `&&` | the one caller (movement.rs:771-774) calls `slam` only for a charging thing, a Lost Soul (p_enemy.c:1429), never the player body or a barrel, so the mover is `Other` whenever the guard is reached |

**Unreachable by a library unit test (17), survive here.** 16 are lines compiled only under `cfg(not(test))`: `floating.rs:94` (8), `skull.rs:241:23` (3), `movement.rs:1094:34` (3), `barrels.rs:507:36` and `multisector.rs:315:29`. Each has a
`cfg(test)` twin holding the same expression (`floating.rs:91`, `skull.rs:246`, `movement.rs:1091-1092`, `barrels.rs:504-505`, `multisector.rs:309-313`) whose mutants were caught. No library unit test, the ignored genuine comparisons included, links these
lines; only other crates' tests and `crates/doom-sim/tests` do, which is what CI's judging set with `doom-game`'s tests is for (§9.4: it caught 5 of the 16 and missed 11). The 17th, `movement.rs:664:9` (`MotionAccess::slam` to `Ok(true)`): the trait's default
`slam` is called only for a charging mover (movement.rs:771-774); only the Episode 2 monster policy builds one, and its world teleports, so every `P_XYMovement` with momentum goes through `teleport::Motion`, which overrides `slam`
(thinkers.rs:249-295); zero momentum returns before any attempt (movement.rs:1043-1045) and missiles never charge.

**Group T, planted-fault hooks (22), not killed** (ruling Q2 of wire 31; these are `cfg(test)` statements that plant a fault and have no killing test): `monsters.rs:202` (8, `Biteheight`), `boss.rs:217-221` (5, `Bosscorpse`), `floating.rs:89` (5, `Floatdist`),
`pursuit.rs:200` (2, `Floatret`), `demon_expanded_map.rs:1113` (`Deathexit`) and `planes.rs:409:58` (`Ownsec`): each runs only with its fault planted. For the visit-budget hook of `57f1f46c` (below) a release-build expansion was run: `cargo +nightly rustc --locked -p doom-sim --lib --release -- -Zunpretty=expanded` has no match of the hook's names, and the budget is followed directly by `let mut nofit`. For the other hooks no release-build expansion was run for this record; the statement that hooks are not in a release build is the one in §4 and stands on that.

**The 8 visit-budget mutants of the live `P_ChangeSector` walk are killed.** They were the only survivors of pass 3 that were neither equivalent, nor hooks, nor unreachable (`change_sector_live`, `planes.rs`). With `n` the things linked, the budget is
`B = 4 x cells x (n+1)` (planes.rs:380-384), and a walk past it refuses the tic with `StoreError::VisitLimit`; the C has no such bound (p_map.c:1330-1334, p_maputl.c:529-534), which is decision Y37. Without a slam a walk makes at most
`n` visits, and no walk on any map or genuine item reached the budget. Whether a genuine walk can exceed it is **not proven either way**: each slam adds at most four victim relinks plus one drop, and a soul's own step after its slam leads the walk along
its new cell's whole list (head insertion, p_maputl.c:436-441), so several charging Lost Souls in one walk could pass `4n`; none was built. The tests do not build such a walk. A `cfg(test)` cut, subtracted from the budget after it is computed
(`cut_visit_budget`, one-shot, taken by the first live walk), reaches the refusal on the plats room (sector 10 lowered by plat 88; block box columns 5 to 6, row 3, so 2 cells and `n` = 6, `B` = 56; the walk makes `V` = 3 visits, three lamps):
`a_walk_that_spends_its_whole_visit_budget_runs` (cut `B - V`: the tic runs) and `a_walk_past_its_visit_budget_refuses_the_tic_with_the_state_kept` (cut `B - V + 1`: `VisitLimit`, the snapshot and the random index equal to before).
Each mutant was applied alone: `planes.rs` 380:44, 381:13, 381:36, 395:28 (`+=` and `/=`) are killed by the refusal test and 384:61, 396:31 (`<=` and `==`) by the test that runs; the hook's own six obvious mutants (`+=` and `/=` on the cut line, `take_visit_budget_cut` to 0, 1 and -1, the cut made a no-op) are killed too.
These are Rust-only tests: they show the refusal and the kept state, not that a genuine walk reaches it.

### 9.4 CI's judging set: the Mutants run on GitHub, and its reconciliation

[Run 50003714982](https://github.com/Copgunn/mutara/actions/runs/50003714982) of the `Mutants` workflow on `be9f71a7` (the `run-mutants` label, 2026-12-16 23:46 to 2026-12-17 03:28 Pacific): 120 shards, every job green,
the summary "Complete: all 983 mutants of the diff were judged". Each mutant was judged by `doom-sim`'s non-ignored tests and `doom-game`'s (`--test-package doom-sim --test-package doom-game`); the ignored genuine-engine comparisons are not run there.
A shard took 17.4 to 47.7 minutes (median 32.4). Line numbers in this section are those of `be9f71a7`.

| Planned | Judged | Caught | Missed | Timeout | Unviable | Not judged |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 983 | 983 | 689 | 202 | 0 | 92 | 0 |

**The two runs before it gave no result** and are not evidence: run 49949395992 (`b5446328`) stopped every shard in seconds, because the parent of cargo-mutants' output folder did not exist; run 49952168861 (`c5e8f1c0`) lost 19 of 24 shards
to the 120-minute job limit and the other 5 to the step's shell, which GitHub starts with `-e` and which therefore stopped at cargo-mutants' status 2 ("mutants missed") before the script read it. Nothing was uploaded by either.
The workflow was fixed in this pull request ([TESTING](../TESTING.md#ci-mutation-workflow-m4b)): the shard count went from 24 to 120, sized from the second run's logs, and a run in which any mutant is not judged now fails.

**983 against 981.** CI's diff is the whole of `crates/` at the head; the local passes used the tree at `b6986581`. The 983 are the 981, mutant for mutant (56 `planes.rs` names five lines lower at the head), and two more:
`planes.rs:388:20`, `-=` to `+=` and to `/=`, on the `cfg(test)` line that subtracts the visit budget's cut, which `57f1f46c` added. §9.3 records them among the hook's own mutants killed by hand; CI caught both.

**Reconciliation,** each of CI's 983 verdicts set beside the local accounting of the same mutant:

| Local accounting | Count | CI caught | CI missed | CI unviable |
| --- | ---: | ---: | ---: | ---: |
| caught by pass 1 | 349 | 349 | 0 | 0 |
| caught by pass 3, the ignored genuine comparisons | 317 | 181 | 136 | 0 |
| killed by the new Rust-only tests | 152 | 152 | 0 | 0 |
| unviable | 92 | 0 | 0 | 92 |
| not killed: equivalent | 32 | 0 | 32 | 0 |
| not killed: planted-fault hooks | 22 | 0 | 22 | 0 |
| not killed: unreachable | 17 | 5 | 12 | 0 |
| the two hook mutants outside the 981 | 2 | 2 | 0 | 0 |
| **Total** | **983** | **689** | **202** | **92** |

**Every mutant CI missed is accounted for: 136 are caught locally by the genuine comparisons, which CI's set does not run, and 66 are among the 71 argued in §9.3. None is neither, so the run adds no finding.** No mutant caught or
killed locally by a non-ignored test was missed, and the unviable sets are the same 92. The 136 are in `player_monsters.rs` (31), `skull.rs` (20), `floating.rs` (16), `thinkers.rs` (11), `boss.rs` (8), `combat.rs` (8),
`lifecycle.rs` (6), `pursuit.rs` (5), `planes.rs` (5), `world_pickups.rs` (4), `teleport.rs` (4), `projectiles.rs` (3), `demon_expanded_map.rs` (3), `monsters.rs` (3), `nightmare.rs` (2), `multisector.rs` (2),
`line_triggers.rs` (2), `barrels.rs` (2) and `movement.rs` (1); the lists are in the run's artifacts (`mutants-summary` and `mutants-shard-k`, kept 30 days).

**The 16 mutants compiled only outside the test build** (§9.3), which no library test contains and which this run was the first to judge:

| Mutant | CI |
| --- | --- |
| `barrels.rs:507:36`, `==` to `!=` in `pit_radius_attack` | caught |
| `movement.rs:1094:34`, `>` to `<` in `move_xy_profile` | caught |
| `movement.rs:1094:34`, `>` to `==` | caught |
| `movement.rs:1094:34`, `>` to `>=` | caught |
| `multisector.rs:315:29`, `<<` to `>>` in `sector_block_boxes` | caught |
| `floating.rs:94:25`, `<` to `<=` in `move_z` | missed |
| `floating.rs:94:25`, `<` to `==` | missed |
| `floating.rs:94:25`, `<` to `>` | missed |
| `floating.rs:94:27`, delete `-` | missed |
| `floating.rs:94:35`, `+` to `*` | missed |
| `floating.rs:94:35`, `+` to `-` | missed |
| `floating.rs:94:43`, `+` to `*` | missed |
| `floating.rs:94:43`, `+` to `-` | missed |
| `skull.rs:241:23`, `>` to `<` in `move_z` | missed |
| `skull.rs:241:23`, `>` to `==` | missed |
| `skull.rs:241:23`, `>` to `>=` | missed |

5 caught, 11 missed, 0 unviable. The 17th unreachable mutant, `movement.rs:664:9`, was missed, as §9.3 argues. **What the 11 mean:** `floating.rs:94` (how far below its target a floating monster must be to rise or sink) and `skull.rs:241`
(the upward momentum cleared at the ceiling) as they are compiled for a shipped build are run by no non-ignored test of `doom-sim` or `doom-game`. The same expressions in their `cfg(test)` twins (`floating.rs:91`, `skull.rs:246`) are
tested, and the mutants of the twins were caught, so the rule is pinned; a slip that touched only the shipped line would not be seen by these tests. They stay among the 71 as unreachable, under the brief's rule; a test in
`doom-game` or `crates/doom-sim/tests` that floats a Cacodemon and a Lost Soul through those lines would close it, and is not written.

## 10. Frozen wires and compile-only edits

The wire 32 diff is `3bb61d4c..HEAD` (the head of wire 31's branch). Observed with `git diff --name-status 3bb61d4c..HEAD` on 2026-12-15: every file the diff **modifies** (the rest are added) is one of 30
non-test files of `crates/doom-sim/src` (`actions.rs`, `barrels.rs`, `boss.rs`, `carried_start.rs`, `combat.rs`, `demon_expanded_map.rs`, `demon_map_spawn.rs`, `diagnostic.rs`, `geometry.rs`, `level.rs`, `lib.rs`,
`lifecycle.rs`, `line_triggers.rs`, `monsters.rs`, `movement.rs`, `multisector.rs`, `nightmare.rs`, `original_registry.rs`, `planes.rs`, `player_map_scale.rs`, `player_monsters.rs`, `player_roster.rs`,
`projectiles.rs`, `pursuit.rs`, `pursuit/chase.rs`, `snapshot.rs`, `spawning.rs`, `teleport.rs`, `thinkers.rs`, `world_pickups.rs`), `.github/workflows/rust.yml`, `AGENTS.md`, or a document. **No existing test file,
golden, fixture or reader of wire 31 or earlier is modified**: the wire 32 tests, goldens and encoder are new files. Wires 1 to 31 and `DSIM` 42 to 47 bytes, encoders and fixtures are unchanged; the edits to the 30 files are gated on the
new policy where behaviour differs (for example `P_ChangeSector`'s snapshot walk and the unit `SimError::FreedRead` stay for policies up to 31, Y15 and Y9), and the existing tests and goldens, which are not modified, are what pins the older policies.

**The instruction-count gate at `6571bdce`** (the gate of [Advance benchmarks](../TESTING.md#advance-benchmarks-m4p): `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`, Rust 1.85.0, a target directory of its own on
ext4 under `~/scratch`, run alone on the machine by the orchestrator on 2026-12-16; threshold 3.0 percent against the gate's recorded baseline, which is not re-recorded per wire): return code 0, "threshold 3.0%: ok". The counts are of
the gate's build, **not the shipped binary, and not a speed figure.** The allocation counts are unchanged from the baseline in every row.

| Workload | Advance Ir excl. libc, baseline | At `6571bdce` | Change | malloc | realloc | memcpy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SYNCHAOS_wire22 | 1,249,169,202 | 1,261,815,702 | +1.01% | 41,851 | 9,351 | 1,728,233 |
| SCALE2_episode1v2 | 284,238,781 | 288,012,774 | +1.33% | 27,318 | 9,517 | 376,134 |
| MTELE1_wire24 | 4,285,645 | 4,370,334 | +1.98% | 3,403 | 503 | 8,325 |
| TFRAG1_wire24 | 7,615,523 | 7,783,866 | +2.21% (largest) | 4,714 | 713 | 13,822 |
| BVB1_wire24 | 15,416,302 | 15,732,366 | +2.05% | 7,511 | 590 | 33,079 |
| M4a_dense64_lift | 1,423,993,848 | 1,432,857,701 | +0.62% | 351,226 | 323,313 | 1,322,866 |
| M4a_dense64_fight | 938,996,184 | 949,160,324 | +1.08% | 415,934 | 154,671 | 1,389,175 |
| M4a_gallery_patrol | 147,906,721 | 149,316,619 | +0.95% | 231,303 | 81,328 | 254,100 |
| M4a_corpse_continuation | 3,460,725 | 3,483,727 | +0.66% | 3,736 | 242 | 8,343 |

**The older wires' readers and goldens** are pinned by the existing tests, which the range does not modify. At `6571bdce` the workspace tests passed on Rust stable and on 1.85.0 (2,516 passed, 0 failed,
67 ignored on each) and the wire 30 and wire 31 genuine-engine CI steps exited 0, run locally in their CI form (§12).

## 11. The independent reads

Fresh reviewers that wrote none of the code read each step's diff against the C and the goldens (reads 1 to 12 over steps 1 to 8); their findings were fixed in commits named in the git history, and the second
rulings of 2026-12-03 answered the first reads' (the owner's rulings 1 to 8, in the note's [Rulings](../M7A_REFERENCE_INVESTIGATION.md#rulings)). The findings of reads 1 to 12 and how each was answered are in the
session's scratch notes and the git history; they are not repeated here.

**Read 13, the step 9 diff** (`321fb585..57f1f46c`; a fresh reviewer, read-only, 2026-12-16): **no must-fix**, and no behaviour change outside `cfg(test)`. Five should-fix: the health range test could not fail on
the range rule, and two of its C citations were wrong; COMPATIBILITY's refusal list lacked `StoreError::VisitLimit` (now decision Y37); §8 of this record was stale; the status wording of Q-p_mobj-273; and §5's
sentence on the game mode. Notes: tests that asserted less than their names said, three citations off by one line, citation ranges, and lists that missed the two new test modules. All were answered, the tests in
`6571bdce` and the documents in `d6db659a`.

**Read 14, the review fixes and the Mutants workflow** (`6571bdce`, `d6db659a`, `c5e8f1c0`, `3bc54e09`, `f3cf5c41`; a fresh reviewer, read-only, 2026-12-16): no finding in `6571bdce` (no production code touched, every C citation
checked against the source, each tightened assertion able to fail on its rule; the tests were not run by the reviewer) or in `c5e8f1c0`. **One must-fix:** a code fence in TESTING.md that `3bc54e09` broke. Four should-fix: this record's
line numbers named one tree and used two (§9); the shard script's exit trap could not save the lists of a job cancelled from outside; `timeout --kill-after` kills at once under the uutils coreutils of Ubuntu 26.04, so cargo-mutants was
never asked to stop; and the job-cap paragraph of §6 lacked its "earlier observation" label and the path. All were answered in `5d39ff7d` and `7d0c58e5`. One note is **not answered**: the group counts in §9.2's first sentence add up to 82, not 93
(the total of 93 killed is from the per-mutant runs and stands; the breakdown by rule is what does not add up).
**Read 15, the answer to read 14's workflow findings** (`5d39ff7d`; another fresh reviewer, 2026-12-16): no must-fix and no should-fix; six notes, three answered in `be9f71a7` (a run that ends by itself as the budget runs out is not a cut; two comments).
Not answered: the self-test's stand-in is not named `cargo-mutants`, so the self-test exercises the fallback signal path and not the one GitHub uses (the reviewer and the author each tested that path by hand), and its check for a stray process would accept a zombie.

## 12. Commits that fail a gate alone, and CI

**Per commit, step 9** (the 14 commits `321fb585..6571bdce`, the orchestrator's gate run of 2026-12-16): `cargo fmt --all -- --check`, the fuzz workspace's format check and
`cargo clippy --workspace --all-targets --locked -- -D warnings` each exited 0 on every commit alone. **At `6571bdce`:** the workspace tests on Rust stable, 2,516 passed, 0 failed, 67 ignored, and the same on 1.85.0;
the release tests of `doom-sim` and `doom-types`, 1,666 passed, 0 failed, 51 ignored; `RUSTDOCFLAGS="-D warnings" cargo doc`, exit 0. The genuine-engine CI steps of Episode 2 phase 1 and wires 30 to 32 were run
locally in their CI form and exited 0, with one difference: `episode_real.py --synthetic` needed `--example` pointing at a scratch target directory, because the build was not in the repository's own
`target/`; that step was therefore not run verbatim to success.

**Exact-head CI** on Linux, Windows, native macOS (`macos-26-intel`) and Minimum Rust 1.85.0 belongs to GitHub: see the [checks of PR #103](https://github.com/Copgunn/mutara/pull/103/checks) for the head
that carries this record. This record does not claim a CI result for any head.
CI's wire 32 steps are in the "M6a genuine session" job (the goldens, the wake goldens, the `DSIM` 48 reader check and the real-map harness on CHAIN2 and SECRET2) and the stable and Minimum Rust jobs (the genuine comparisons).

## 13. The fresh-folder run at the final code, and what was not run

The commits of the range are `git log 321fb585..6571bdce` (GitHub holds the history; the Rust-only test commits are named in §9.1, the fuzz target and seed tool are `d4d992d4`, the pictures `1420a040`). `6571bdce` is the final
code: the commits after it change only documents. The figures below are of a run at `6571bdce` on 2026-12-16 by the evidence agent, in a detached worktree at that commit (clean) and a work folder made new for the run,
with no kept digests and nothing copied in from earlier runs (the stable target directory already held builds; Rust 1.85.0 built in a new one). The generator and comparison commands are CI's wire 32 commands
(the Rust filter lists were checked equal to the workflow's, character for character).

- `e2_wad.py --check`: exit 0, "68 generated files match their digests (55 items, 12 IWADs)". `e2_build.py --check`: exit 0, the runner contract matches. `wire32_wad.py --check`: exit 0, "51 generated files match their digests (36 items)".
- `wire32_goldens.py --check --selftest --emit`: exit 0, "wire32_state.txt matches (53 items, 17629 captures, 73 variant rows)": the 17 Phase 1 items' dump sets equal to `e2_genuine.txt`, the 36 others in three builds, all 73
  variant lines "first differs" at the captures of §3, the five `T` rows at 678 (`stale_blast`), 1153 (`float_freed`), 1025 (`attacker_freed`), 168 (`chase_freed`) and 170 (`face_freed`), and 5 of 5 self-test checks pass
  (a changed episode field is caught, a projection with a `T` row withheld is refused, a header rebuild with no change equals the genuine run, and two corrupted signal runs are refused). 17,629 capture files written for the reader check.
- `wire32_wake_goldens.py --check --selftest`: exit 0, "wire32_wake_state.txt matches (3 items, 1578 captures)"; `platkeep` first differs at 35 (WAKEHIT) and 94 (WAKEROCK) over `DSIM` 46 and 47; 5 of 5 self-test checks pass.
- `episode_real.py --check-scripts`: exit 0, "27 Episode 2 recordings: 27 match their scripts and digests; 0 scripts unlisted; 0 recordings unlisted".
- The Rust comparisons with CI's 19 filters: Rust stable in release, 21 passed, 0 failed; Rust 1.85.0 in debug, 21 passed, 0 failed. The `DSIM` 48 reader on the 17,629 genuine captures (`the_dsim48_reader_reads`):
  1 passed on stable in release (CI's form) and 1 passed on 1.85.0 in debug (not a CI step).
- The workspace, release and rustdoc gates at `6571bdce` are in §12 (the orchestrator's run, not this fresh folder).

**Run by this document's author (2026-12-15, step 9):** `cargo fmt --all -- --check` and the fuzz workspace's, exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings`, exit 0 before each Rust commit
(a comment-only change and the `wire32_frames` example); `python3 tools/check_docs.py`; the picture example built in release and `tools/media/wire32_readme_visual.py` with and without `--check` (identical on regeneration).
**Not run by this document's author:** the workspace tests, the release tests, rustdoc, MSRV, the sanitizer and fuzz campaigns, mutation, the instruction-count gate and the real-map passes (§6 to §10 are the evidence agent's).

**Not run for the final code** (2026-12-16): the job-cap trial of §6; the harness's `--diagnose` (nothing differed); the release-build expansion for the hooks other than the
visit budget's (§9.3); the exact-head CI, which is GitHub's (§12). A local hand run of CI's judging set for mutation was not made (§9.4 is GitHub's run). The cold run's wall times (§6, §7) were measured with nothing else heavy on the machine, but they are
the times of a run, not benchmarks.

## 14. What was not run, and the Tier 2 walks

**Tier 2 (decision Y35) is not authored.** Y27 planned hand-authored closed loops against the genuine runner (walks to the exit, the secret route, the Cyberdemon's kill); no tool in the repository makes routes on a real
map, and hand-authoring them map by map was judged unreasonable for step 8. Each goal is reported here as **not attempted**, to be done under the session's pull request (see
[ROADMAP](../ROADMAP.md#current-milestone)), where a recording can be played:

| Tier 2 goal | Maps | Status | What covers the path meanwhile |
| --- | --- | --- | --- |
| A walk to the normal exit | E2M1 to E2M8 (E2M9 returns to E2M6) | not attempted | the synthetic CHAIN2 (two levels), SECRET2 (four) and CARRY across exits; the E2M8 exit items of step 6 (§3) |
| The secret route | E2M5 to E2M9 and back to E2M6 | not attempted | SECRET2 (the secret exit, the route and the return from E2M9) |
| The Cyberdemon's kill on E2M8 ending the level | E2M8 | not attempted | BOSSE2M8, BOSSRET, BOSSTWO and BOSSLATE (§3): the exit on a synthetic arena |
| A reborn reload as a level | any | partly covered | every level a Tier 1 recording or the IWAD's second demo reaches counts as a level in §6, a reborn reload included |

**Not built, by design:** playing past a read of a freed mobj (decision D50); a session, intermission, finale, sky or music for Episode 2 (pull request 5); the BFG and the super shotgun; every monster of Doom II.
**Not compared with the genuine engine:** the Rust display's frames of the two pictures above; Y16, Y17 and Y22's outcomes and the other Rust-only items of §3; a real Episode 2 map's play by a person (no hand test of wire 32
exists).
