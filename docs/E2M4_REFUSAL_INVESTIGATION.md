# The E2M4 refusal: a Spectre's bite on an invisible player

An investigation of one refused tic the owner hit while hand-playing Episode 2 on 2026-12-18. Nothing under `crates/` changes here. The note says what the genuine engine does at that tic, why the port refuses it, which policies can reach it, and what the owner is asked to decide. It also adds one synthetic genuine-engine item so that a later fix has a golden to equal.

The behavioural authority is the original id Software Linux DOOM 1.10 at `a77dfb96cb91780ca334d0d4cfd86957558007e0`; every `file:line` without a directory is in `linuxdoom-1.10/`. Dates are America/Los_Angeles. Milestone status lives in [ROADMAP](ROADMAP.md) and support in [COMPATIBILITY](COMPATIBILITY.md); this note changes neither. The recording is the owner's and is not committed, as with every earlier hand test: only counts, tics and pass/fail facts from it appear here, and no map coordinates or geometry.

**Status (2026-12-18).** Investigated and written. The owner took decisions AA1 to AA6 as recommended on 2026-12-18 at 09:31 ([§8.1](#81-the-owners-rulings-2026-12-18)); the fix is wire 33. AA is this note's prefix (every single letter already numbers decisions somewhere in `docs`).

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
