# The E2M4 refusal: a Spectre's bite on an invisible player

An investigation of one refused tic the owner hit while hand-playing Episode 2 on 2026-12-18. Nothing under `crates/` changes here. The note says what the genuine engine does at that tic, why the port refuses it, which policies can reach it, and what the owner is asked to decide. It also adds one synthetic genuine-engine item so that a later fix has a golden to equal.

The behavioural authority is the original id Software Linux DOOM 1.10 at `a77dfb96cb91780ca334d0d4cfd86957558007e0`; every `file:line` without a directory is in `linuxdoom-1.10/`. Dates are America/Los_Angeles. Milestone status lives in [ROADMAP](ROADMAP.md) and support in [COMPATIBILITY](COMPATIBILITY.md); this note changes neither. The recording is the owner's and is not committed, as with every earlier hand test: only counts, tics and pass/fail facts from it appear here, and no map coordinates or geometry.

**Status (2026-12-18).** Investigated and written. The owner took decisions AA1 to AA6 as recommended on 2026-12-18 at 09:31 ([§8.1](#81-the-owners-rulings-2026-12-18)); the fix is wire 33, planned in [§10](#10-wire-33-the-step-plan). AA is this note's prefix (every single letter already numbers decisions somewhere in `docs`).

## Summary

- **Classification: (a), a gap.** The player had picked up the partial-invisibility sphere, and a Spectre bit him. The original handles that as an ordinary bite, with the monster's aim wobbling because it cannot see him well. The port's bite code has a safety check, written before the sphere was supported, that only accepts a player body without the invisibility flag, so it stopped the tic instead.
- **No difference before the refusal.** The Rust session equals the genuine engine on every stream at every one of the recording's 38,224 tics. The refusal is the first and only difference.
- **The genuine engine plays the tic and goes on.** The refused tic's command is not in the recording (a refused tic is never recorded), so the recording alone ends one tic short. With one more command appended to a scratch copy the Rust side refuses at exactly session tic 38224, as the Windows build did, and the genuine engine bites the player there and plays every appended tic.
- **It is not new with Episode 2.** The check is in every policy from wire 23, where the sphere and the Spectre arrived, through wire 32. Episode 1 play can stop the same way.
- **A synthetic item reproduces it** in the genuine engine, with two planted faults that it catches ([§5](#5-the-synthetic-item)).
- **Recommended fix:** a small new policy, wire 33, that accepts the invisibility flag in the bite's check and changes nothing else ([§8](#8-decisions-for-the-owner)).

## 1. The finding

The owner played `doom-play.exe` (Windows build of artifact run 50275412032 at `46754e21`, the build of PR #104's hand test) with his retail IWAD in registered mode, starting on E2M2 at skill 2. He played E2M2 and E2M3 through their exits into E2M4. There, mobbed and backing away, the session stopped with `TIC REFUSED, session tic 38224: simulation: PlayerBody(Invariant)`. The recording was saved whole: 38,224 tics.

`doom-play` also reported two audio underruns (at session tic 31313, right after a melt, and at the session's end). They are not part of this investigation and were not looked into.

## 2. The replay

The recording was copied to scratch (SHA-256 of the copy equal to the original's; the original was only read) and replayed with `tools/local/m7a_play_check.py` in registered mode, with its self-test, from a tree whose code is master `662012fb`.

| Question | Answer |
| --- | --- |
| Is the Rust session equal to the genuine engine before tic 38224? | Yes, on every stream: 38,224 tics, 76,956 session rows, 37,971 `DSIM` 48 captures, 38,224 frames at screen size 10 (110 masked, 0 not compared by digest), 50,614 sound rows, 10 E2 rows, 0 paused frames. First difference: none |
| Does the tool's self-test show the check can fail? | Yes: one command changed at tic 20 gives a first difference at 20, and one extra `P_Random` draw in the genuine engine before tic 20 gives a first difference at 20. The tool runs its self-test after the comparison, in the same invocation; the verdict was PASS |
| Does the Rust side refuse at exactly 38224? | Yes, once the tic has a command. The recording holds tics 0 to 38223; `doom-play` does not record a tic the simulation refused (`crates/doom-game/src/app/mod.rs`, the `Refused` ending). On two scratch copies with one command appended (no keys; the attack button, which was the last recorded command) the Rust session refuses at 38224 with `Simulation(PlayerBody(Invariant))`, after the same equal counts |
| Does the genuine engine play that tic? | Yes. On two scratch copies with 70 commands appended (70 idle; 70 with the attack button) the genuine runner (strict build) plays all 38,294 tics and ends normally. Nothing in the recording itself carries it past 38223 |

The owner's actual command at tic 38224 is not known. It does not matter to the refusal: the bite is the Spectre's own action, and both appended commands give the same bite and the same refusal.

The recording also shows a death and a restart on a real map: the player died in E2M2 and was reborn there at session tic 5781, and both sides stayed equal through it.

## 3. The facts at the tic

### 3.1 The genuine engine

From the genuine dumps of the recording (to tic 38223) and of the scratch copy with idle commands appended (from 38224). A dump numbered *t* is the state after session tic *t*.

**The player.** He is on E2M4, 6,911 level tics in, alive, standing on the floor (z equal to floorz, vertical momentum 0) under a ceiling 120 units above it, height 56, with health 62 and green armour 100. His flags are `MF_SOLID|MF_SHOOTABLE|MF_DROPOFF|MF_PICKUP|MF_NOTDMATCH` (the player's spawn flags, info.c:1130) plus `MF_JUSTHIT` and **`MF_SHADOW`**: the invisibility counter stands at 1,612 of 2,100 tics. No cheat is set.

**Things near him.** Two things lie within 16 units of touching his box, and neither overlaps it:

- a live Spectre (health 150), almost straight behind his line of retreat, its box 3.8 units clear of his on one axis. He is pressed toward it: his position on that axis has not changed for 13 tics, and in the last eight his momentum toward it was between 6.8 and 10.1 units a tic.
- a Demon's corpse, not solid, a few units clear on both axes.

**Movers.** No floor, door, plat or ceiling is moving in his sector or the Spectre's. The level's only mover records are three ceilings in other sectors, none of them running.

**The Spectre's attack.** Its melee cycle is three 8-tic states (info.c:621-623), and the dumps show each entered on time with its random draws:

| Session tic | Spectre enters | Action | Random index (`prndindex`) before, after |
| --- | --- | --- | --- |
| 38208 | `S_SARG_ATK1` | `A_FaceTarget` | 113, 117 |
| 38216 | `S_SARG_ATK2` | `A_FaceTarget` | 177, 179 |
| 38224 | `S_SARG_ATK3` | `A_SargAttack` | 189, 193 |

The index is the whole tic's, so other things' draws are in it too. The first two tics are in the recording and the Rust session equals them. The third is the refused tic. In the genuine engine, in that tic:

| Field | Tic 38223 | Tic 38224 |
| --- | --- | --- |
| Health | 62 | 35 |
| Armour points | 100 | 87 |
| `damagecount` | 0 | 27 |
| `attacker` | an earlier attacker | the Spectre |
| Momentum toward the Spectre, units a tic | 6.83 | 1.20 |
| Body state | running | `S_PLAY_PAIN` |
| `prndindex` | 189 | 193 |

So the bite did 40 points: the green armour took a third, 13 (p_inter.c:854-868), and health lost 27. The thrust away from the Spectre is 40 × (1/8) × 100 / mass 100 = 5 units a tic (p_inter.c:817, 830-831), which with friction gives the 1.20 observed. The tic's four draws match the two of `A_FaceTarget`, the damage and the pain chance (p_inter.c:894), as each bite of the synthetic items draws ([§5](#5-the-synthetic-item)). The player is not moved through anything, his z does not change, and in the following tics he slides away. After the 70 appended idle tics he is alive with health 16, after two more hits.

### 3.2 The Rust side

An instrumented scratch build (a backtrace printed where `PlayerBodyError::Invariant` becomes a `SimError`; not committed) names the place: `doom_sim::demon::strike_player`, reached from the Spectre's state entry in the thinker pass. That function is the port's `A_SargAttack`. Before it does anything it requires the bitten body to be in a known condition (`crates/doom-sim/src/demon.rs`, the test that ends in `PlayerBodyError::Invariant`):

- the target is the player's body, of type `MT_PLAYER`;
- the player's health equals the body's;
- dead exactly when health is 0 or less;
- **no flag outside the allowed set**: the spawn flags, `MF_JUSTHIT`, `MF_CORPSE` and, from wire 24, `MF_JUSTATTACKED`;
- on the floor, under the policies without heights.

The same scratch build, printing the terms at the refusal, shows which one fails: the target is the player's body, the type is `MT_PLAYER`, health is 62 on both, the player is alive, the heights policy is on, and the body's flags are `0x2040c46` against an allowed set of `0x2100cc6`. The one bit outside it is `0x40000`, **`MF_SHADOW`** (p_mobj.h:167). Every other term holds.

The step that produced the flag is the sphere's pickup, many tics earlier, which sets `MF_SHADOW` on the body as `P_GivePower` does (`crates/doom-sim/src/world_pickups.rs`; p_inter.c:300-305). Nothing in the refused tic produced a wrong value: the state going into the tic equals the genuine engine's, capture for capture.

## 4. Why, and the classification

**What the original does.** `P_GivePower` sets `MF_SHADOW` on the player's body for 2,100 tics (p_inter.c:300-305); `P_PlayerThink` clears it when the counter reaches 0 (p_user.c:345-347). `A_SargAttack` (p_enemy.c:935-948) returns if there is no target, calls `A_FaceTarget`, and if `P_CheckMeleeRange` holds draws the damage, `((P_Random()%10)+1)*4`, and calls `P_DamageMobj`. `A_FaceTarget` (782-796) is the only code on that path that reads `MF_SHADOW`: for a shadowed target it adds `(P_Random()-P_Random())<<21` to the facing angle (794-795). `P_CheckMeleeRange` reads no flag (174-192), and `P_DamageMobj` reads `MF_SHOOTABLE`, `MF_SKULLFLY` and `MF_NOCLIP` only (p_inter.c:775-918). So a bite on an invisible player is an ordinary bite with two more random draws.

**What the port does.** Its facing code already makes those two draws for a shadowed target (`monsters::face`), which is why the `S_SARG_ATK1` and `S_SARG_ATK2` tics equal the genuine engine. Only the bite's own entry check is stale: its comment still says "Powers/SHADOW ... are unadmitted", from before wire 23 admitted the sphere. Wire 24 widened the same check once already, for a body carrying `MF_JUSTATTACKED` (`has_bite_on_lunging_body`); `MF_SHADOW` was not added then.

**Classification: (a), a gap.** The genuine engine reaches this state by defined behaviour, and the port's check does not admit it. What decides it:

- *Not (b), a port fault.* The Rust state equals the genuine state at every capture up to and including the one before the refused tic, on every stream, so the check did not catch an earlier error. There is no silent divergence at any tic.
- *Not (c), undefined behaviour at that tic.* The genuine engine plays the tic in the strict build, and the synthetic items of [§5](#5-the-synthetic-item) play the same bite in the overflow and address sanitizer builds with no report. The one known quirk on the path, the unspecified order and signed shift of `(P_Random()-P_Random())<<21`, is register row Q-p_enemy-795 ([p_enemy.c page](quirks/p_enemy.c.md)), already reproduced since wire 23 at every other shadow draw, including this Spectre's own two `A_FaceTarget` states just before the bite.
- *(a).* Every term of the check but the flag term holds on the genuine values of [§3.1](#31-the-genuine-engine), and the one extra flag is the one the original sets by a documented pickup.

**Is the allowed set complete with `MF_SHADOW`?** Read from the C: a live or dying player body in a single-player game can gain `MF_JUSTHIT` (p_inter.c:897), `MF_JUSTATTACKED` (p_pspr.c:542), `MF_SHADOW` (p_inter.c:303) and `MF_CORPSE` (p_inter.c:675-680), and lose `MF_SOLID` and `MF_SHOOTABLE` at death; `MF_NOCLIP` needs a cheat, which the session does not take. With `MF_SHADOW` added the set covers them all. The other flag tests in `crates/doom-sim/src` that look at a bite's or an attack's target were read: `monsters.rs`'s `TARGET_FLAGS` already contains `MF_SHADOW`, and no other test rejects it.

## 5. The synthetic item

Two items reproduce the bite in the genuine engine: **SHADBITE** (a Demon) and **SHADSPEC** (a Spectre, the hand-played case). Each is a small synthetic Episode 2 map: the player walks onto a partial-invisibility sphere and stands; the monster walks up and bites him. Registered mode, skill 3, 130 tics, 131 captures each.

- New files only: [shadow_bite_wad.py](../tools/reference/shadow_bite_wad.py) (the generated inputs, digests in [shadow_bite_inputs.txt](../tests/reference/shadow_bite_inputs.txt)) and [shadow_bite_goldens.py](../tools/reference/shadow_bite_goldens.py), which writes [shadow_bite_state.txt](../tests/reference/shadow_bite_state.txt). The commands are in [TESTING](TESTING.md#a-demons-bite-on-a-shadowed-player-against-the-genuine-engine); CI runs them with `--check --selftest` beside the wire 32 goldens.
- **The golden** is a `DSIM` 48 state digest per capture, from the genuine engine and the frozen independent encoder of wire 32, never from Rust output. No Rust test reads it yet: under wire 32 the port refuses both items at the first bite, which is the gap.
- **Facts pinned from the dumps.** The body carries `MF_SHADOW` from capture 1, with the counter at 2,100. In the 130 tics the monster runs four melee cycles; each `A_FaceTarget` state draws twice. The bites land at captures 36 (health 100 to 64), 94 (64 to 52) and 120 (52 to 20), each with four draws; the cycle at capture 66 is out of range after the first bite's thrust and draws only the two facing numbers. The two items have the same health and random-index series and differ in the monster's type and flags.
- **Planted faults**, each a strict build with one rule of the original changed in the build directory:

  | Variant | Change | First differing capture, both items |
  | --- | --- | --- |
  | `faceshadow` | `A_FaceTarget` without the shadow draws (p_enemy.c:794-795) | 20 |
  | `shadowmiss` | `A_SargAttack` never in range of a shadowed target (p_enemy.c:943) | 36 |

- **Self-test:** clearing `MF_SHADOW` in the capture-36 dump in memory changes that capture's digest and no other, in both items.
- **Builds:** strict, overflow (UBSan) and address (ASan with UBSan) give identical dumps and streams with no report. The address runs use `ASAN_OPTIONS=detect_leaks=0`: leak detection is disabled, so this is not LeakSanitizer coverage.

The real-map tic itself is not a committed item: it is on the owner's IWAD and in his recording.

## 6. Reach, and claims already merged

**Which policies.** The check is the same in every policy that has both the sphere and a biting monster:

| Policies | Can the state arise? |
| --- | --- |
| Wires 1 to 22 | No. The partial-invisibility sphere is not admitted, so the body never carries `MF_SHADOW` |
| Wires 23 to 29 (Episode 1) | **Yes.** Wire 23 admitted the sphere and the Spectre. The Episode 1 session and `doom-play` run on wire 29 |
| Wires 30 to 32 (Episode 2) | **Yes** for the policy; on real maps it needs wire 32 with its session, since no Episode 2 map loads before it |

So this is not Episode 2's content. On the owner's IWAD, 5 of Episode 1's 9 maps and 5 of Episode 2's 9 have at least one sphere and at least one Demon or Spectre at every skill. It had not been met because it needs the player to be bitten within the sphere's 60 seconds: no scripted run of any matrix was, and no earlier hand-played session was.

**Claims already merged.** No equality claim is affected: every figure in the evidence records counts tics that were compared and found equal, and a refusal keeps the state of the tic before. Three statements are now incomplete, and none is changed by this note:

- [COMPATIBILITY](COMPATIBILITY.md), the Spectre's row of the Episode 1 part 1 section: "the shadow aim fuzz applies when a monster attacks an invisible player". True of every attack but the Demon's and the Spectre's bite, which is refused.
- `doom-play --help` names one possible stop in play (a monster or corpse shoved through a one-sided wall). This is a second.
- [The M7a session record](validation/M7A_SESSION.md) §9 lists the exits of E2M2 and E2M3 as never reached on a real map. This recording reaches both ([§7](#7-what-the-recording-adds-on-real-maps)).

## 7. What the recording adds on real maps

For a later documents change; counts only. One recording, registered mode, skill 2, 38,224 tics, every stream equal ([§2](#2-the-replay)), four level starts, six melts, no pause command.

| Session tics | What | Shown |
| --- | --- | --- |
| 0 to 5780 | E2M2 | the player dies |
| 5781 to 20677 | E2M2 again, a reborn start | 14,897 level tics to the **normal exit** |
| 20678 to 20784 | intermission, 107 tics | kills 65 of 75 (86%), items 21 of 48 (43%), secrets 3 of 12 (25%), time 425 s, par 90 s; next map E2M3; music `D_INTER` |
| 20785 to 31165 | E2M3, a carried start | 10,381 level tics to the **normal exit** |
| 31166 to 31312 | intermission, 147 tics | kills 63 of 66 (95%), items 24 of 31 (77%), secrets 1 of 6 (16%), time 296 s, par 90 s; next map E2M4; music `D_INTER` |
| 31313 to 38223 | E2M4, a carried start | 6,911 level tics, then the refusal |

Compared equal before the refusal: 38,224 tics, 76,956 session rows, 37,971 captures, 38,224 frames at size 10, 50,614 sound rows, 10 E2 rows. With the three recordings of PR #104 the real-map exits now shown are E2M1, E2M2, E2M3, E2M5 (secret), E2M9 and E2M8's victory; E2M4, E2M6, E2M7 and E2M5's normal exit still have none. Frames at screen size 11 were not compared.

## 8. Decisions for the owner

**AA1. The classification.** Options: (a) a gap; (b) a port fault; (c) undefined behaviour in the original. **Recommendation: (a)**, on the evidence of [§4](#4-why-and-the-classification).

**AA2. How it gets fixed.** Wire 32 and every earlier wire are frozen. Options: (a) a new policy, wire 33, in a pull request of its own, as wire 27 answered the E1M8 refusals; (b) hold it for the next wire that is cut for other reasons; (c) leave it as a documented stop. **Recommendation: (a).** It can stop ordinary play on 10 of the 18 maps, whenever a common pickup meets a common monster, the cause is one term of one check, and the golden already exists.

**AA3. Wire 33's scope.** Facts: the only behaviour to change is the bite's entry check accepting `MF_SHADOW`; facing, range, damage, thrust and armour are already built and already equal the genuine engine on every other path. Options: (a) that one term only, with `DSIM` 49 equal to `DSIM` 48 field for field (the ruling wire 27 had for `DSIM` 43), wires 23 to 32 proven unchanged and still refusing SHADBITE and SHADSPEC at the first bite; (b) the same plus other items waiting for a wire. **Recommendation: (a).** Evidence to require: the Rust session equal to both synthetic items on every capture, wires 23 to 32 refusing them at capture 36, this recording with appended commands replayed equal past tic 38224, and mutation testing of the new predicate.

**AA4. Episode 1.** The Episode 1 session runs on wire 29, which has the same gap, and wire 33 would extend wire 32. Options: (a) wire 33 serves the Episode 2 session only, and Episode 1 keeps the stop, stated as a limit; (b) the Episode 1 session moves to wire 33 too, which needs its evidence re-run on the new wire; (c) a second new policy beside wire 29. **Recommendation: (b), as the second step of the same pull request if the re-run is equal and the ceiling holds, else a follow-up pull request.** A stop the owner can meet on E1M3 should not outlive the fix. What moving the Episode 1 session costs was not measured here; that is the first thing wire 33's plan should establish.

**AA5. The line ceiling.** Counted as N11 counts. Facts: wire 27 had a 3,000 ceiling for a new arithmetic function with five callers; this is one flag in one mask, and most of the lines will be the policy's plumbing, the tests and the record. This investigation's pull request adds 534 lines counted that way, against its limit of 2,500. **Recommendation: 1,500 for scope AA3 (a), 2,500 if AA4 (b) lands in the same pull request.** These are estimates inferred from wire 27, not measurements.

**AA6. What else found on the way belongs in it.** Three things: the three incomplete statements of [§6](#6-reach-and-claims-already-merged); the real-map exit counts of [§7](#7-what-the-recording-adds-on-real-maps) for the README and the M7a session record; the two audio underruns. Options: (a) wire 33's documents step corrects the statements and adds the counts, and the underruns get a look of their own; (b) a separate documents pull request now. **Recommendation: (a).** The statements become true again only when the fix lands, and the underruns are a `doom-play` audio matter with no evidence yet that they are a fault.

### 8.1 The owner's rulings (2026-12-18)

The owner ruled on 2026-12-18 at 09:31 (America/Los_Angeles): AA1 to AA6 are taken as recommended.

| Decision | Ruling |
| --- | --- |
| AA1 | A gap |
| AA2 | Fixed by a new policy, wire 33, in one pull request |
| AA3 | That one term only: the bite's entry check accepts `MF_SHADOW`, and nothing else changes behaviour. `DSIM` 49 equals `DSIM` 48 field for field. Wires 23 to 32 are proven unchanged and still refuse SHADBITE and SHADSPEC at the first bite |
| AA4 | The Episode 1 session moves to the fix too: as the second step of the same pull request if its evidence re-runs equal and the ceiling holds, otherwise as a follow-up pull request. The plan first establishes what the move costs, in lines and in machine time, measured or sized from the records |
| AA5 | 1,500 lines, counted as N11 counts, for the fix alone; 2,500 if Episode 1 lands in the same pull request |
| AA6 | Wire 33's documents step corrects the three statements of [§6](#6-reach-and-claims-already-merged) and adds the real-map exit counts of [§7](#7-what-the-recording-adds-on-real-maps). The two audio underruns are not part of it |

With the rulings the owner set two limits on the Episode 1 step: if its re-run would take more than two hours of his machine or pass the ceiling, the work stops after the fix's evidence is pushed and he is given numbered options.

## 9. Not run, and limits

- The owner's real command at tic 38224 is unknown; the two appended commands are stand-ins.
- The genuine runs with appended commands were made with the strict build only, and their later tics were not compared with Rust (the Rust side refuses at the first).
- The frames of the recording at screen size 11, any sanitizer build on the real recording, fuzzing and mutation testing were not run. Nothing in Rust was changed or added, so no Rust test reads the new goldens.
- The count of maps with a sphere and a biting monster is from the owner's retail IWAD; the list of flags a player body can carry is read from the C, not run.
- The audio underruns were not investigated.

## 10. Wire 33: the step plan

Written 2026-12-18 before any code. Choices the rulings leave open are numbered AB1 onward (AB is this plan's prefix; no document uses it). Each has a recommendation, and the work goes on by it; the owner signs or changes them at the review. Observed results go in the evidence record `docs/validation/WIRE33.md`, not here.

### 10.1 What moving Episode 1 costs

Sized from the records; nothing was run for this.

**What would have to be built.** The Episode 1 session and `doom-play`'s Episode 1 run on wire 29 with `DSES` 4 and `DDSP` 5 ([WIRE29](validation/WIRE29.md)). Wire 33 extends wire 32, whose level policy already takes episode 1 ([WIRE32 §6](validation/WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings), the control Y28), but the episode session refuses it: `DSES` 5 requires episode 2, and its intermission, finale and display rules are Episode 2's. Moving Episode 1 therefore needs a session configuration for Episode 1 over wire 33 with a saved-state version of its own, and genuine goldens for the Episode 1 session items over `DSIM` 49. Estimated at 600 to 900 lines counted as N11 counts, on top of the fix; an estimate from wire 29's and the M7a session's diffs, not a measurement.

**What its records claim, and what a re-run takes.** Wall times are from the records, which say the machine was not idle; they size the work and are not speed figures.

| Evidence the Episode 1 records claim | Where | Recorded wall time |
| --- | --- | --- |
| 305 real-map replays at the simulation level (61 recordings in five kinds), 61 pause replays through the session, six hand recordings | [WIRE29 §8](validation/WIRE29.md#8-real-maps-and-the-session) | 4 h 21 min with up to five jobs at once (the second complete run); the first took 8 h 42 min |
| The same 61 recordings in kind `own` alone under policy 32, simulation level | [WIRE32 §6](validation/WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings) | 2,843 s with five jobs |
| The 80 earlier hand-played Episode 1 sessions, 281,990 session tics | [M6A §14.2](validation/M6A.md#142-the-readmes-evidence-figures-summed-from-the-records) | not recorded as one figure |
| The synthetic session items and frames that CI runs (24 items, 14 frame runs) | [WIRE29 §5](validation/WIRE29.md#5-the-session-frames-sound-and-mixer) | minutes, on GitHub |

The control alone is 61 runs in 2,843 s at five jobs. The brief for this work allows two heavy jobs at a time, so one kind of five would already take about two hours, before the session-level replays and the hand recordings.

**Conclusion.** The re-run is several times the owner's two-hour limit. Episode 1 does not land in this pull request; this pull request's ceiling is 1,500 lines. By the owner's rule the work stops after step 2 is pushed, with numbered options for Episode 1. Until Episode 1 moves, its session keeps the stop, and the documents say so.

### 10.2 How the fix is built

| Part | What | Format |
| --- | --- | --- |
| The policy | a new execution profile, `PlayerMonstersEpisode2V4`, wire 33: wire 32 in every respect, and the bite's entry check also accepts `MF_SHADOW` on the bitten body (a new predicate true for wire 33 only) | `DSIM` 49: `DSIM` 48's layout with three values different, the version word, the profile and the context string `PLAYER-MONSTERS-EPISODE2-4-v1` (the same length), as wire 27 did for `DSIM` 43. Its reader is new; the `DSIM` 48 reader refuses it and it refuses `DSIM` 48 |
| The session | a second episode-session configuration beside the frozen one, over wire 33 | `DSES` 6: `DSES` 5 with the version word 6 and the level read as `DSIM` 49. `DDSP` 6, `DSND` and the version 110 demo are unchanged: none holds a level capture or names a policy |
| `doom-play` | Episode 2 runs the new configuration. Its options, file names and recordings do not change; a recording made by the wire 32 build replays under wire 33, since wire 33 differs only where wire 32 refuses. Episode 1 stays on wire 29 | none |
| The independent encoder | `tools/reference/level_snapshot_wire33.py`: wire 32's projection, imported read-only, with the three values | `DSIM` 49 |

The frozen configuration (`EpisodeSession`, wire 32, `DSES` 5) stays constructible and keeps its tests, goldens and refusals. No file of tests or fixtures on master is edited.

### 10.3 Steps

1. **The policy and `DSIM` 49** (`doom-sim`): the profile, the predicate, the constructor, the reader, and the unit tests: the predicate by policy, the three differing values pinned by byte range, each reader refusing the other's version.
2. **The genuine comparisons at the simulation level:** the Rust simulation under wire 33 equal to SHADBITE and SHADSPEC at all 131 captures each, against the existing `DSIM` 48 golden (with the three values put back) and against a new `DSIM` 49 golden from the new encoder; the two planted faults caught at captures 20 and 36; policies 23 to 32 run on both items, each refusing at the capture it refuses at on master; wire 32's 53 CI items equal under wire 33.
3. **The session and `doom-play`:** the configuration, `DSES` 6, the app and the launch; the M7a session's CI evidence (every stream, the restore before every tic, the planted faults) equal under the new configuration; SHADBITE and SHADSPEC through the session.
4. **The owner's recording**, local only: scratch copies with commands appended, as [§2](#2-the-replay) made them, replayed through the new session against the genuine engine on every stream through and past session tic 38224, with the tool's self-test.
5. Gates, push, draft pull request. **Stop for the owner's choice on Episode 1** ([§10.1](#101-what-moving-episode-1-costs)).
6. After his word: mutation testing through GitHub and the local pass on what it reports missed, fuzzing of the two new readers, a fresh independent read of the production diff and of its fixes.
7. The documents of ruling AA6 and the brief's list, the picture if one shows the bite well, the Windows build and the hand-test commands.

### 10.4 Decisions

**AB1. The names.** The profile is `PlayerMonstersEpisode2V4` with context `PLAYER-MONSTERS-EPISODE2-4-v1`, continuing the frozen profile names; the predicate and the session configuration are named for what they do (a bite on a shadowed body), with no wire number. **Recommendation: as stated.**

**AB2. Which golden the Rust side must equal.** The existing golden of SHADBITE and SHADSPEC is over `DSIM` 48, and the Rust side under wire 33 writes `DSIM` 49. Options: (a) compare a wire 33 capture with the three values put back against the existing `DSIM` 48 golden, with a test pinning that those three values are the only difference; (b) a new `DSIM` 49 golden from the genuine engine and a new independent encoder; (c) both. **Recommendation: (c) for the two shadow items, (a) for wire 32's and the session's existing items.** Every expectation still comes from the genuine engine and an independent encoder; (a) also proves "field for field" on every capture it compares, and it adds no second copy of 59 items' goldens.

**AB3. How the existing comparisons run under wire 33 without editing a test.** The harnesses that compare with the genuine engine (`wire32_genuine_tests.rs`, `tests/m7a_session.rs`) build wire 32 by name, their helpers are private, and no test on master may be edited. Options: (a) a build script writes each harness a second time with the constructor, the reader and the saved-state calls replaced, each replacement required to occur an exact number of times, and only the named comparisons kept as tests; the files on master stay byte for byte (the Python tools already reuse frozen modules this way, by the owner's ruling for wire 27); (b) edit the harness helpers to take the policy, leaving every test body alone, and name the touched tests; (c) write second harnesses by hand, about 1,500 lines, which alone passes the ceiling. **Recommendation: (a).** If it proves unworkable, the work stops for a ruling between (b) and (c).

**AB4. The Episode 2 real-map matrix under wire 33.** The 488 runs of [the M7a session record](validation/M7A_SESSION.md) were made on wire 32; their replay alone took 8,805.7 s at two jobs with the genuine side kept, and that scratch has since been deleted. Wire 33's code differs from wire 32's in one predicate, which only turns a refusal into a played tic, and no run of the matrix refused. Options: (a) not re-run; the record says the matrix is wire 32's, and what was run under wire 33 is the CI items, the two shadow items and the owner's recording; (b) re-run all 488, fresh genuine side included, about ten hours of the machine by the record. **Recommendation: (a)**, with (b) offered again at the stop.

**AB5. The local replay tool.** `tools/local/m7a_play_check.py` drives the frozen session's test. A new local tool reuses it read-only and points it at the wire 33 comparison; the genuine side and its `DSIM` 48 encoder are the same. **Recommendation: as stated.**

**AB6. Episode 1 in the meantime.** `doom-play` on Episode 1 keeps the typed stop on wire 29 until the follow-up. `doom-play --help` and COMPATIBILITY say so: fixed on Episode 2, still a stop on Episode 1. **Recommendation: as stated**; it follows from [§10.1](#101-what-moving-episode-1-costs).

**AB7. Wire 23 on the shadow items.** Wire 23 takes no skill but medium and refuses the items' skill 3 at the load (`PlayerBody(Unsupported)`). It is also run at skill 2 as a stand-in, which spawns the same things (every thing of the items has the skill bits 1, 2 and 4), and there it refuses the bite at session tic 35 as wires 24 to 32 do. **Recommendation: keep.**

**AB8. One build for the `DSIM` 49 golden.** `wire33_goldens.py` runs the strict build only and ties itself to `shadow_bite_state.txt`'s dump-set digest, whose three builds (strict, overflow, address) were proved identical when that golden was made. **Recommendation: keep.**

**AB9. The shadow-bite inputs' variable.** A new environment variable, `SHADOW_BITE_INPUTS`, names the generated inputs of the two shadow items, beside each wire's own. **Recommendation: keep.**

**AB10. Wire 32's separate wake golden.** `wire32_wake_genuine_tests` is not run under wire 33. Read when step 3 was built: its comparisons are of policies 30 and 31 only (`DSIM` 46 and 47, `wire32_wake_state.txt`), pinning their known gap; it holds no policy 32 capture. The wake items under policy 32 (WAKEHIT, WAKEROCK, SOULWAKE, BERFULL) are among wire 32's 53 items, which `wire33_on_wire32_items_tests` already runs under wire 33. So there is nothing of it to run under wire 33, and nothing was added. **Recommendation: leave it.**

**AB11. The session's names.** `Configuration::EpisodeSessionBiteOnShadowedBody`, `Session::new_episode_bite_on_shadowed_body`, `GameData::load_episode_session_bite_on_shadowed_body`, after the predicate `has_bite_on_shadowed_body`; the saved state keeps its format's version in its names (`state_v6`, `SessionStateV6`, `save_v6`, `restore_v6`). **Recommendation: as stated.**

**AB12. Which of the M7a session harness's tests run again.** Of its 30 tests, `crates/doom-game/build.rs` keeps six: the three comparisons the plan names (every stream, the restore before every tic, the planted faults), the two local play checks, and the scripted recorder `record_a_scripted_episode_session`, which `wire33_play_check.py --record` needs on the new session. The 24 others check the frozen configuration's own formats, readers, refusals and app, or write fuzz seeds; two of them are comparisons with altered genuine engines (the intermission-start faults and the animation-seven fault), left out because the plan does not name them. **Recommendation: keep as built**; each of those two could be added with one more counted replacement. **Correction (2026-12-18), after the independent read:** the 24 also held a third genuine comparison, `the_demo_header_clamps_start_where_the_genuine_engine_starts`, which compares the unaltered genuine streams `CLAMPM0` and `CLAMPM10` (35 tics each) that the every-stream test does not run; it is now kept, with `the_app_records_an_episode_session_that_replays_in_both_modes` so that a CI test reaches doom-play's Episode 2 loader, session and recorder. `build.rs` keeps eight and leaves out 22. This widens AB12 as ruled; see AB17.

**AB13. The build script runs on every build.** `crates/doom-game/build.rs`, like `crates/doom-sim/build.rs`, runs whenever the crate builds, doom-play's release build included, and stops it if `tests/m7a_session.rs` changes where a replacement applies. **Recommendation: keep**: it is what makes a change to the harness impossible to miss.

**AB14. Where `DSES` 6 is compared with `DSES` 5 byte for byte.** In lock step on the shadow items' 72 level states before the frozen session's refusal. The intermission, finale and melt states of `DSES` 6 are saved, read and restored before every tic and melt step of seven M7a items (`wire33_session`), but not compared with `DSES` 5 there. **Recommendation: keep**; a lock-step comparison over the M7a items would be about 30 more lines.

**AB15. The play check's work folder.** `wire33_play_check.py` uses `m7a_play_check.py`'s work folder rules and marker file `.m7a_play_check` unchanged, so a folder made by either tool can be given to the other; each run replaces the folders it writes. **Recommendation: keep.**

**AB16. How the build scripts are kept out of a plain build.** Made after the owner's ruling on AB13 ([§10.5](#105-the-owners-rulings-on-wire-33-2026-12-18)). Each of `doom-sim` and `doom-game` has a cargo feature, `generated-harnesses`, and its build script writes nothing without it. Each crate lists itself as a dev-dependency with the feature on, so cargo turns it on whenever the crate's tests are built and never for a build of the library or of `doom-play` alone; no command in TESTING or CI changes. `Cargo.lock` gains the two self-references. Options: (a) this; (b) a feature that every test command and CI step must name. **Recommendation: (a)**: with (b), a test command that forgets the feature would skip the comparisons or fail for a reason unrelated to the code.

**AB17. Two more of the harness's tests kept after the independent read.** The owner ruled AB12 as recommended (six kept). The independent read then found that the dropped `the_demo_header_clamps_start_where_the_genuine_engine_starts` compares two items with the unaltered genuine engine that no kept test covered, and that no CI test reached the app path doom-play ships for Episode 2. Both tests are now kept (eight kept, 22 left out) through counted replacements, the harness file unchanged. Options: (a) keep eight; (b) go back to six and state the two gaps as limits. **Recommendation: (a)**: each is a comparison or an app path that would otherwise go untested in CI.

### 10.5 The owner's rulings on wire 33 (2026-12-18)

The owner ruled on 2026-12-18 (America/Los_Angeles), after the stop of step 5:

| Matter | Ruling |
| --- | --- |
| The line ceiling | 3,500 lines for this pull request, counted as N11 counts |
| Episode 1 | A follow-up pull request after this one merges, with its full evidence re-run. Nothing of it is built here; Episode 1 keeps the stop, stated as a limit |
| The 488-run Episode 2 matrix (AB4) | Not re-run. The record says it is wire 32's and says what was run under wire 33 |
| AB1 to AB12, AB15 | As recommended |
| AB13 | Changed: the build scripts must not be able to stop a plain build of the shipped binary. If it costs under about 60 lines they write the second harnesses only when tests are built, with a check that fails loudly if a generated harness is missing or a replacement stops matching; otherwise AB13 stays and is recorded as debt |
| AB14 | Changed: the lock-step comparison of `DSES` 6 with `DSES` 5 on the intermission, finale and melt states over the M7a items is added |
| AB16 | Taken (ruled later the same day): the feature is turned on by a self dev-dependency |
| AB17 | Taken (ruled later the same day): eight harness tests are kept, not six |
| The `--policy 33` option of the `wire32_frames` example | Kept (ruled later the same day): the existing example of `doom-render` keeps its optional `--policy 33` flag, which the picture's script uses ([record §11](validation/WIRE33.md#11-the-picture)) |
| The hand test | Done by the owner that evening on E2M4: no refusal, and his three recordings replay equal, the third with 35 bites on the shadowed player ([record §12.1](validation/WIRE33.md#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)) |

**What was done on AB13.** Built as AB16 describes, in 32 added lines. Proved by planting a change at one replacement site of each harness in the working tree (reverted, never committed): `cargo build -p doom-play` and its `--release` build finished, and the test builds of both crates stopped in their build scripts naming the replacement. With the feature off a test build stops at a `compile_error!` in the including file.

**What was done on AB14.** `wire33_session` has a test of its own, `dses_6_is_dses_5_in_the_intermission_the_finale_and_the_melt`: the frozen session and the new one in lock step over the seven items of the restore comparison, the saved bytes compared before every tic and melt step. CI runs it with the target's other comparisons. The counts are in the evidence record.
