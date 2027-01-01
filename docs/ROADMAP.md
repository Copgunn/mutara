# Roadmap

This is the authoritative development summary and plan. The [documentation index](README.md#documentation-authority)
identifies the other information owners. Exact review state, commits, CI and merge
history belong to GitHub; supported behavior and limits belong to [COMPATIBILITY](COMPATIBILITY.md).
Progress is measured in proven features, not weeks.

## Done

Method since M4a: whole systems, proven by the whole-engine harness on the real maps
(local-only) and by synthetic WADs through the same harness in CI; bespoke C scenarios
only for quirks the maps do not reach.

The merged baseline provides:

- WAD and classic-map parsing with checked references and resource budgets.
- Deterministic simulation, fixed-point arithmetic and original random-number streams.
- Ordered actors, state changes, static-sector movement and collision.
- Selected weapon/monster combat, sight, hearing and pursuit.
- Demon stand/run, melee, pain/death and persistent corpses.
- Bounded classic THING spawning (M3d3i, merged), independently checked against
  original C and versioned simulation snapshots.
- Demon map context and statistics (M3d3j): original kill-count flags, separate
  map and credited-kill totals, and fresh level reset with RNG continuity.
  See the [source investigation](M3D3J_REFERENCE.md) and
  [observed tests](validation/M3D3J.md) for technical evidence.
- M3f1 bounded line/sector scale, regularly merged: reusable source-ordered static
  collision and read-only sight preparation. See [source findings](M3F1_REFERENCE.md)
  and [observations](validation/M3F1.md).

- M3f2 expanded coordinates and spatial work, regularly merged: checked arithmetic,
  bounded collision preparation and fallible sight. See [source findings](M3F2_REFERENCE.md)
  and [observations](validation/M3F2.md).

- M3f3 expanded-map Demon composition is merged. Its opt-in profile reuses
  larger static geometry with bounded map-spawned Demon perception, pursuit,
  melee and lifecycle. See [support](COMPATIBILITY.md#expanded-map-demon-profile),
  [source findings](M3F3_REFERENCE.md) and [observations](validation/M3F3.md).

- M3f4 original actor/state identity admission is merged. Complete original
  identity metadata and checked registry resolution preserve existing execution.
  See [mapping](ACTOR_IDENTITIES.md), [source findings](M3F4_REFERENCE.md) and
  [observations](validation/M3F4.md).

- M3f5 canonical MT_SERGEANT execution binding is merged. Typed source requests
  use the existing native closure, with independent canonical C observations and
  explicit DSIM projection. See [investigation](M3F5_REFERENCE.md) and
  [observations](validation/M3F5.md).

- M3f6 original-ID runtime storage audit is merged. Its native representation
  guards preserve all historical aliases and diagnostics; see
  [audit](M3F6_REFERENCE.md) and [observations](validation/M3F6.md).

- M3f7 original-ID registry/profile and diagnostic contract is merged. Actual
  source IDs, explicit context definitions and root-derived state permissions use
  shared execution services; bounded v20/v21 readers preserve historical meaning.
  See [investigation](M3F7_REFERENCE.md) and [observations](validation/M3F7.md).

- M3f8 context and target-lifetime ownership is merged. Scoped access, derived
  reference availability and compact independent lifetime inputs preserve existing
  gameplay. See [design](M3F8_REFERENCE.md) and [observations](validation/M3F8.md).

M3f9 game-instance provenance is merged. Opaque incarnation keys qualify boundary
references while the same actor store and execution context remain authoritative;
see [design](M3F9_REFERENCE.md) and [observations](validation/M3F9.md).

These foundations support controlled headless tests, not a complete playable game.
Earlier findings and milestones are retained in the [historical records](validation/archive/README.md).

### M3h9c: The real E1M1 run, tic for tic

Merged 2026-11-05 (PR #56). The separately selected `PlayerMonstersLevelV1` (wire 22,
DSIM38) spawns the player at its place in the THINGS lump, runs the full player think
(damage-count decay, `P_DeathThink`), and the local-only whole-engine harness runs the
owner's E1M1 under the genuine linuxdoom-1.10 engine and the Rust simulation from one
version-110 demo, comparing every tic and committing only counts, pass/fail and digests.
All five scripted runs (idle, walking to the exit, fighting, barrels, random commands)
matched tic for tic. See the [source investigation](M3H9C_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-level-runs-the-player-start-in-lump-order-and-the-full-player-think-wire-22),
[observations](validation/M3H9C.md) and
[commands](TESTING.md#m3h9c-whole-engine-runner-and-the-real-e1m1-comparison). The
timing regression and the still-open intercept and `P_ChangeSector` observations are
carried in the M3h9c follow-ups below.

### M3g5: Active original-player roster and canonical Demon acquisition

Opt-in PlayerDemonAcquisitionV1 composes one active genuine player and at most one
map-THING Demon. Existing commands precede shared thinkers; source visual search,
lastlook/stop-slot behavior, wake sound/state entry and bounded autonomous pursuit
use the same simulation. Death retains activity and corpse ownership. The actual
melee branch rejects transactionally; full PlayerThink, roster deactivation and
autonomous combat are not claimed by that capability. M3g5 is merged. See
[source investigation](M3G5_REFERENCE.md), [support](COMPATIBILITY.md#active-original-player-and-demon-acquisition)
and [observations](validation/M3G5.md). Exact review/CI state belongs to GitHub.

M3g4 command/reaction movement, M3g3 physical knockback/corpses, M3g2 genuine-player
lifecycle and M3g1 diagnostic-free stepping are merged. Their investigations and
observations remain linked from the [evidence index](README.md).

### M4a: Episode 1, part 1, proven against the genuine engine

Status: done; merged into master as
[PR #57](https://github.com/Copgunn/DOOM/pull/57) on 2026-11-10. Facts are in the
[investigation note](M4A_REFERENCE_INVESTIGATION.md), observations in
[validation/M4A.md](validation/M4A.md). The owner confirmed decisions H1-H12 of the note on
2026-11-05.

**Strategy change.** Earlier mover, monster and weapon milestones proved each mechanism with
bespoke C scenarios, one small mechanism at a time. With the whole-engine harness of M3h9c
in place, M4a ports whole systems (every Episode 1 door, floor and plat kind, not the
census-minimal subset), proves them with the whole-engine harness on the real maps
(local-only; genuine engine against Rust, tic for tic), and covers CI with synthetic
WADs run through the same harness. Bespoke C scenarios remain only for quirks the maps do
not reach, and the self-tests must prove the harness can fail.

**Targets.** A new separately selected `PlayerMonstersEpisode1V1` (wire 23, DSIM39, context
`PLAYER-MONSTERS-EPISODE1-1-MEDIUM-v1`; wires 22 and below stay frozen) for medium skill,
single player:

- the 29 Episode 1 line specials as whole systems (every door kind including locked,
  D1 and the shot door, every floor kind, the three plat kinds, stairs, the donut, the light
  trigger, the secret exit) and sector special 11;
- the Spectre, the chainsaw and the rocket launcher, with the generalised missile and
  explosion paths;
- keys and locked doors, backpack, soulsphere, invisibility, radiation suit, computer map and
  light amplifier, and the candle and tall red firestick;
- load-time proofs that real maps fail become per-tic witnesses, bounds are derived per
  map, and the command domain widens to the full byte range with weapon indices 0-7 (H3-H5);
- primary real-map targets E1M2, E1M3 and E1M4; E1M6 and E1M7 are secondary, admitted if
  they load and every script authored for them matches.

Verified so far in Phase 2 (steps 1-8 done on 2026-11-05): the movers, items, keys, powers,
chainsaw, rocket launcher, Spectre, command domain and demo header under wire 23, and Rust matching
the genuine engine tic for tic on all 30 real scripts (E1M2-E1M4, E1M6, E1M7 and E1M1 re-run), with
the `strict32` build identical; see the [evidence record](validation/M4A.md). The fuzz campaigns were
re-run clean on the final crates. Mutation survivor work, idle matched timings and simulation-only
per-tic measurements are recorded. The independent review and the full gates from clean followed
before the merge. Support is in
[COMPATIBILITY](COMPATIBILITY.md#original-episode-1-part-1-every-door-floor-plat-stair-donut-light-and-exit-special-keys-items-powers-chainsaw-rocket-launcher-and-spectre-wire-23);
the schema is [DSIM v39](STATE_FORMAT.md#dsim-v39--episode-1-part-1-every-special-keys-items-powers-and-the-rocket-launcher).
The owner reviewed and merged it (above).

### Previous gameplay foundation — M3h9b: Exploding barrels, pickup scale and every thing angle

The separately selected `PlayerMonstersBarrelsV1` (wire 21, DSIM37) is the E1M1 world plus
the last four things that kept E1M1 from loading: exploding barrels in full (the source's
damage, death chain, `A_Explode` and `P_RadiusAttack` with its wrapped 3 × 3 block window,
link-order walk, chain explosions, thrust, the first-wounder bomb source and the kill
credit it implies), pickups raised to 64 with 384 actor slots under this policy only, every
THING angle admitted as the original build's wrapped product (decision E9), and the
spawn rule S′, which admits the 16 E1M1 THINGs whose closed box touches a wall while
keeping the M3h5 invariant (decision F3). DSIM37 is the DSIM36 layout with barrels as
ordinary actor records and `store.max_slots` 384, no new field or event. **E1M1 on medium
skill passes every load rule it is measured against** (the note's
[§10](M3H9B_REFERENCE_INVESTIGATION.md#10-e1m1-medium-load-admission-under-the-new-policy));
the real-map run that confirms it is M3h9c (above). Two new fidelity-gap witnesses: an explosion
whose bomb source handle is stale refuses the tic, and so does a barrel whose step would
carry its centre through a wall corner (the barrel counterpart of the player's corner-jump
witness). Older policies keep their admission,
digests and DSIM bytes. Maintenance in the same milestone (owner request, 2026-11-04): the
docs-only CI fast path, a detect-changes job that lets a documentation-only push skip the
heavy steps inside each required job so every required check still reports.

Status: done; merged into master as pull request #55 on 2026-11-05 (branch
`feat/m3h9b-barrels`); every local gate, the matched timings, the fuzz campaigns and the independent
review are recorded. See [source investigation](M3H9B_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-with-exploding-barrels-pickup-scale-and-every-thing-angle)
and [observations](validation/M3H9B.md). Decisions F1–F11 are adopted; the owner
confirmed them on 2026-11-05.

### Previous gameplay foundation — M3h9a: Two-sided scrolling walls and static decorations

The separately selected PlayerMonstersE1M1V1 (wire 20, DSIM36) is the movers world plus
two parts of E1M1 that need no new state: the scrolling wall 48 on two-sided lines,
blocking or not, with the source's three game-code effects (a `spechit` entry, the
monster's direction reset with a failed use, the player's use stopped with no effect),
and the seven static decoration types E1M1 spawns (floor lamps, tech pillars and
candelabras that block with no height test; pools of blood, dead players and bloody
messes that everything passes through), at most 32 per map. Decorations spawn with
their single `P_Random` draw in lump order, ride movers, stop fireballs when solid,
let hitscans through and are never damaged, gibbed, removed or targeted. DSIM36 is the
DSIM35 layout with no new field or event. Barrels, more than 8 monsters or 16 pickups,
every other THING type and THING angles outside the inherited `[-4,3]` octants stay
rejected at load, so **E1M1 itself still does not load**: on skill 3 its blockers are 6
barrels, 52 pickups and 45 THINGs with angle octants 4..7, and its spawn-box rule is
unmeasured. No
new fidelity gap is added. Older policies keep their admission, digests and DSIM bytes.

Merged as PR #54. The C evidence (22 scenarios), the
independent DSIM36 projection, the policy, the full replay, the Rust-only tests, the
example, the tools, the fuzz target with its seed replay and this documentation are
complete, the independent review's findings are fixed, and the bounded fuzz campaigns,
the matched timings and the local gates are recorded. The owner confirmed decisions E1–E9
(E9 applies to M3h9b), kept wire 19 frozen with its pickup vertical-momentum gap as a
known limitation, and kept damage with no inflictor and no source faithful (accepted
and ignored). This branch stops at owner review; exact commits and CI belong to
GitHub. See [source investigation](M3H9_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-with-two-sided-scrolling-walls-and-static-decorations)
and [observations](validation/M3H9.md).

### Previous gameplay foundation — M3h8: Doors, lifts, floors, switches and the exit (Stage B)

The separately selected PlayerMonstersMoversV1 (wire 19, DSIM35) is the specials world
plus E1M1's seven tag, use and crossing line types: the DR door 1, the SR door switch 63,
the W1 blazing door 109, the WR lift 88, the W1 floors 36 and 38 and the S1 exit switch
11. It adds `BT_USE` with the source's use latch, moving floors and ceilings staged with
the checked tic, `P_ChangeSector` (re-clipping, giblets, dropped-item removal, pickups
inside a clip), crossing through the source's `spechit`, monster door use, switches with
their button slots and the exit. The exit tic completes and the next `advance` is refused
with `SimError::LevelExited`; `BT_USE` held while dead completes its tic and the next is
refused with `SimError::PlayerReborn`. Load rules reject what the source leaves undefined
or what is deferred: one-sided DR lines, shared mover families, doors without neighbors,
inverting and self-referencing doors, reachable heights beyond ±512, more than 30 lifts,
16 SR switches or 8 special lines in a BLOCKMAP window, sky ceilings over movers,
switches without a switch texture, crushers and every other line type; a two-sided
scrolling wall stays rejected under this policy (decision N1, option iii). V′ and a relaxed
item witness replace the vertical and item witnesses under this policy only, and the
ninth `spechit` write is a refuse-the-tic witness (an M4 fidelity gap like the corner
jump and the intercepts). Older policies keep their admission, digests and DSIM bytes.

M3h8 is merged. See [source investigation](M3H8_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-with-doors-lifts-floors-switches-and-the-exit)
and [observations](validation/M3H8.md).

### Previous gameplay foundation — M3h7: Sky and static specials

The separately selected PlayerMonstersSpecialsV1 is the real-map world plus the parts of
E1M1's specials that move no plane: sky ceilings and the static sector specials. It
admits the light sector specials 1, 2, 3, 8, 12, 13 and 17 (blinking, strobing, glowing
and flickering lights, with their random draws), the damage floors 4, 5, 7 and 16 on the
source's 32-tic gate, the secret 9, the scrolling wall 48 on at most 64 one-sided lines,
and `F_SKY1` ceilings with their two game-code effects: a fireball refused at a sky
ceiling line is removed without exploding, and a hitscan reaching a sky ceiling ends
without a puff. Light thinkers share one processing order with the actors, in their own
slot class bounded at load and spawned by an explicit `spawn_level_specials` after the
THINGs and the player body; environmental damage and death go through the shared damage
path with no source. Every other line special, a two-sided 48, sector specials 10, 11,
14 and unknown values, `BT_USE` and every moving plane stay rejected; sector lights
outside the range the light arithmetic needs are refused at load. DSIM34 adds the
shared thinker order, the light thinkers, the runtime sector light and special and the
player's secret count. E1M1 still needs the roster scale, eight decoration and barrel
types and the doors, lifts, floors and exit switch of Stage B. M3h7 is merged. See
[source investigation](M3H7_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-with-sky-and-static-specials) and
[observations](validation/M3H7.md).

### Previous gameplay foundation — M3h6: Real-map scale — classic map limits toward E1M1

The separately selected PlayerMonstersRealMapV1 raises the static-geometry limits of the
diagonal world from test-room size to the scale of classic maps. Every cap that stood in
for an allocation or CPU budget (95 linedefs, 256 sectors, 4,096 nodes and subsectors,
8,192 BLOCKMAP cells, 256 THINGs, ±2,048 coordinates, 1,536-unit lines, fixed sight and
collision work) becomes the WAD format's own `short` bound or a value derived from the
loaded map; the arithmetic envelope becomes a certificate computed from the map against
the same source expressions; `MAXINTERCEPTS` becomes a runtime witness that refuses the
tic which would write the source's 129th intercept (`MapScaleError::Intercepts`, the
second refused legal source behavior after the corner jump, a known fidelity gap for
demo compatibility), with a slide-window admission rule that proves slides never reach
it. Player starts are kept as records, the hitscan collector's 128-line buffer is fixed
so maps above 128 lines can fire, and the noise flood reads per-sector line lists.
Roster, slots, fireballs, heights, specials, sky and the boundary rules are unchanged;
E1M1's geometry, BLOCKMAP, REJECT, boundary and arithmetic are inside the new policy,
its THING roster, decorations, sky and specials are not. DSIM33 adds no persistent
field. M3h6 is merged. See
[source investigation](M3H6_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-at-classic-map-scale) and
[observations](validation/M3H6.md).

### Previous gameplay foundation — M3h5: Non-axis (diagonal) walls

The separately selected PlayerMonstersDiagonalV1 takes the heights world off the
axis-aligned grid: one- and two-sided linedefs of any direction inside a closed
boundary of one-sided walls, so wall slides at any angle, convex and concave diagonal
corners, diagonal risers and windows, an octagonal pillar and a 45° corridor execute
through the angle-general bodies the engine already carried (`P_HitSlideLine`'s
projection, `P_BoxOnLineSide`'s corner tests, the intercepts, sight, hitscan, autoaim,
fireballs and `P_NewChaseDir`). The closed boundary is defined by three exact integer
rules (endpoint-only contacts, even vertex degree, front sides facing odd parity) and
the wall invariant is proved for every move of at most `2r − 2` units per axis; the one
move outside that bound, a player's projected slide of more than 30 units per axis, can
jump a corner in the source and is the one legal source move the policy refuses
(`MapScaleError::Escape`, a known fidelity gap to revisit for demo compatibility).
DSIM32 adds no persistent field. Moving sectors, specials, sky ceilings and cap
increases stay rejected at load. M3h5 is merged. See
[source investigation](M3H5_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-among-diagonal-walls) and
[observations](validation/M3H5.md).

### Previous gameplay foundation — M3h4: Two-sided lines, static floor/ceiling heights and vertical movement

The separately selected PlayerMonstersHeightsV1 takes the canonical player and monster
world off flat floors inside the M3h3 walled rectangle: axis-aligned sectors with
different static heights joined by two-sided lines, so steps, ledges, drop-offs,
windows, closed sectors and fences execute through the original bodies the engine
already carried (`P_LineOpening`, `P_TryMove`'s fit, step and dropoff rules,
`P_ZMovement`, sight and hitscan slopes, fireball chords, `P_RecursiveSound`). The
vertical invariant extends the wall invariant to openings and is checked before every
tic; spawns must fit their sector. The landing sound, cross-sector weapon noise and the
fall-forward damage branch become reachable. DSIM31 adds no persistent field. Moving
sectors, specials, sky ceilings and non-axis walls stay rejected at load. This branch
stops at owner review; exact commits and CI belong to GitHub. See
[source investigation](M3H4_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-with-static-heights) and
[observations](validation/M3H4.md).

### Previous gameplay foundation — M3h3: Wall-aware travel bounds, no-stall guarantees and real-map scale

The separately selected PlayerMonstersMapScaleV1 replaces the conservative `160M/3`
travel envelope and the 994-unit actor margins with bounds derived from the loaded
map: a walled rectangle of up to 2,048 units whose one-sided axis walls keep every
mover inside, exactly as the original's `P_TryMove` does. Both M3h2 stalls (a hit
near a wall, and a fireball past 994, which was confirmed rather than refuted) are
reproduced on the historical policies and progress on the new one. Slot and
fireball budgets (320 slots and 208 fireballs) are derived from flight time and attack cadence, so
ordinary play cannot reach a cap, and immutable definitions are validated once
instead of every tic. DSIM30 adds no persistent field. This branch stops at owner
review; exact commits and CI belong to GitHub. See
[source investigation](M3H3_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-monsters-at-real-map-scale) and
[observations](validation/M3H3.md).

### Previous gameplay foundation — M3h2: Original Imp, fireballs and roster maintenance

The separately selected PlayerMonstersImpV1 brings projectiles into the canonical
player world: the original MT_TROOP chooses melee or missile, and MT_TROOPSHOT flies,
collides and explodes through one shared missile service, so fights gain dodgeable
shots and projectile infighting with the source same-species rule. Imps join the
eight-monster roster, at most 24 fireballs are live, and exceeding a bound rolls back
the whole tic. Canonical action dispatch is now typed. DSIM29 adds no persistent
field. This branch stops at owner review; exact commits and CI belong to GitHub. See
[source investigation](M3H2_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-imps-and-fireballs) and
[observations](validation/M3H2.md).

### Previous gameplay foundation — M3h1: Original former humans and multi-monster encounters

PlayerMonstersV1 adds original MT_POSSESSED, MT_SHOTGUY and MT_CHAINGUY beside the
Demon, up to eight monsters, source infighting and P_KillMobj drops with DSIM28.
M3h1 is merged; exact review/CI state belongs to GitHub. See
[source investigation](M3H1_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-former-humans-and-multi-monster-encounters) and
[observations](validation/M3H1.md).

### Previous gameplay foundation — M3g11: Original health/armor bonuses and counted items

PlayerDemonBonusesV1 adds genuine animated health and armor bonuses (+1 up to 200)
and COUNTITEM statistics to the armor world with DSIM27. M3g11 is merged; exact
review/CI state belongs to GitHub. See
[source investigation](M3G11_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-health-and-armor-bonuses) and
[observations](validation/M3G11.md).

### Previous gameplay foundation — M3g10: Original armor, damage absorption and sustained combat

PlayerDemonArmorV1 composes genuine animated green/blue world armor with the
existing player, weapons, contacts and autonomous Demon, using shared damage
planning for absorption, depletion and rollback with DSIM26. M3g10 is merged;
exact review/CI state belongs to GitHub. See
[source investigation](M3G10_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-armor-and-damage-absorption) and
[observations](validation/M3G10.md).

The zstd/formula maintenance milestone is merged. Its independent migration and
formula proofs, unchanged gameplay and preserved DSIM contracts remain in
[storage](EVIDENCE_STORAGE.md), [formulas](WEAPON_FORMULAS.md) and
[observations](validation/ZSTD_WEAPON_MAINTENANCE.md).

### Previous gameplay foundation — M3g9: Original world pickups and combat sustain

PlayerDemonPickupsV1 adds bounded original world items to the existing genuine
player/four-weapon/Demon world. Ammo, healing and source-gated shotgun/chaingun
acquisition share actor storage, collision, inventory, retirement and transactions.
Source-first observations and DSIM25 make pickup ordering and player resource
changes explicit. M3g9 is merged; exact review/CI state belongs to GitHub. See [source investigation](M3G9_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-world-pickups) and
[observations](validation/M3G9.md).

### Previous gameplay foundation — M3g8: Original weapon expansion

M3g8 is merged. Its separately selected no-pickup four-weapon capability and
DSIM24 retain their original contract. See
[investigation](M3G8_REFERENCE_INVESTIGATION.md),
[support](COMPATIBILITY.md#original-player-weapon-expansion) and
[observations](validation/M3G8.md).

### Previous gameplay foundation — M3g7: Genuine canonical player pistol combat

M3g7 is merged. PlayerDemonPistolV1 retains its separately bounded no-switching,
no-fallback contract and DSIM23. See [source investigation](M3G7_REFERENCE.md),
[support](COMPATIBILITY.md#genuine-player-pistol-combat) and
[observations](validation/M3G7.md).

### Previous gameplay foundation — M3g6: Autonomous canonical Demon-to-player melee

Opt-in PlayerDemonMeleeV1 composes the same genuine player, fixed active roster,
commands, sight, pursuit and thinker transaction with original delayed SARG melee.
The attack rechecks current range, then applies damage/physical impulse through
the shared DamagePlan, including pain, death, target retention and persistent
corpses. Misses and dead-body ignored damage retain distinct RNG behavior. Older
policies keep their admission and rejection contracts. M3g6 is merged; exact
commits and CI belong to GitHub. See
[source investigation](M3G6_REFERENCE.md),
[support](COMPATIBILITY.md#autonomous-original-demon-player-melee) and
[observations](validation/M3G6.md).

## Current milestone

The current milestone is **M7a: Episode 2, The Shores of Hell** (E2M1 to E2M9, played as exactly as Episode 1 is
now). The owner ruled on its name and plan on 2026-11-29 (K1 to K12, in the
[investigation note](M7A_REFERENCE_INVESTIGATION.md#rulings)). **Phase 1**, the investigation (merged as PR #97), is
written. **Wire 30**, lines and movers, was built in [PR #98](https://github.com/Copgunn/mutara/pull/98), merged: the 23 line specials Episode 2 uses that no earlier wire admitted, the three load rules of K8 and the game mode as
a simulation input, compared with the genuine engine on synthetic items ([support](COMPATIBILITY.md#wire-30-episode-2s-line-specials-and-movers), [evidence](validation/WIRE30.md);
the owner ruled on the choices it took without a ruling, J1 to J23 in the note, on 2026-12-01).
**Wire 31**, the things, was built in [PR #101](https://github.com/Copgunn/mutara/pull/101), merged: the plasma rifle and cells,
the three skull keys, berserk and invulnerability with the colour map in play, the 27 decorations with thing 23 and the hanging things, and plats 20 and
22 refusing at the read of the never-written `low` (J14), compared with the genuine engine on synthetic items in both game modes
([support](COMPATIBILITY.md#wire-31-the-episode-2-things), [evidence](validation/WIRE31.md); the choices it took without a ruling, L1 to L15 in the note,
were signed as written by the owner on 2026-12-03).
**Wire 32**, the monsters, is built and merged ([PR #103](https://github.com/Copgunn/mutara/pull/103), 2026-12-17): the Cacodemon and floating, the Lost Soul, the Cyberdemon, `A_BossDeath` by episode with the E2M8 exit,
the episode number as a constructor input and a monster's line clears outside its own turn, compared with the genuine engine on 53 synthetic items in both game modes, and the nine real maps played from recordings and
compared at the simulation level, every capture equal and no typed stop in the cold run at the final code ([support](COMPATIBILITY.md#wire-32-the-episode-2-monsters), [evidence](validation/WIRE32.md); the choices it took without a ruling, Y1 to Y37 in the note, were signed by the owner as written on 2026-12-18, Y22 and Y26 on 2026-12-16). The pull request is merged.
The load rules that are stricter than the original are [listed below](#load-rules-stricter-than-the-original). **The Episode 2 session** (the fifth pull request) is built and merged ([PR #104](https://github.com/Copgunn/mutara/pull/104), 2026-12-18): `doom-play --episode 2` plays E2M1 to E2M9 in registered and retail mode, with the chain, the secret exit to E2M9 and the return to E2M6, Episode 2's intermission, sky by mode, E2M8's exit into the finale and the demo with its episode byte, compared with the genuine engine tic for tic on synthetic items and, on real maps, by scripted session runs in both modes that reach no exit and by the owner's three hand-played recordings, which reach E2M1's exit, the secret route and E2M8's finale ([support](COMPATIBILITY.md#the-episode-2-session-m7a), [evidence](validation/M7A_SESSION.md); the choices it took without a ruling, Z1 to Z23 in the note, were signed by the owner as written on 2026-12-18). The owner's hand test of the Windows build was done on 2026-12-18 and his recordings replay equal to the genuine engine ([record §8.1](validation/M7A_SESSION.md#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).
**Tier 2 walks (decision Y35), moved to the owner's recordings (Z9).** One bounded search on E2M1 reached no exit, so no scripted route to any exit, the secret exit or E2M8's is committed, and no scripted real-map run has reached an intermission or a finale. The goals stay those of [the wire 32 record](validation/WIRE32.md#14-what-was-not-run-and-the-tier-2-walks) (a walk to each exit, the secret route E2M5 to E2M9 and back to E2M6, the Cyberdemon's kill on E2M8); the owner's three hand-played recordings of 2026-12-18, replayed with `tools/local/m7a_play_check.py` and equal to the genuine engine, give E2M1's exit, the secret route E2M5 to E2M9 and back to E2M6, and the Cyberdemon's kill on E2M8 with the finale ([record §8.1](validation/M7A_SESSION.md#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18). The exits of E2M4, E2M6 and E2M7 and E2M5's normal exit still have no real-map run (the owner's fourth recording of 2026-12-18 reaches the normal exits of E2M2 and E2M3: [addendum](validation/M7A_SESSION.md#91-addendum-the-owners-fourth-recording-2026-12-18)).
**Signed and merged (2026-12-18):** the owner signed Z1 to Z23 and Y1 to Y37 as written (Y22 and Y26 he took on 2026-12-16) and merged the session pull request. Decision D50 stays open and unsigned; it is a design question. M7a stays the current milestone: a refused tic the owner met in hand play on E2M4 (a Spectre's bite on a player holding partial invisibility) was investigated ([note](E2M4_REFUSAL_INVESTIGATION.md), merged as PR #106) and is fixed in wire 33 (merged 2026-12-19), below. Music playback is a later milestone; the session carries the music names as data only.
**Wire 33** (`PlayerMonstersEpisode2V4`, `DSIM` 49, `DSES` 6; [PR #108](https://github.com/Copgunn/mutara/pull/108), merged 2026-12-19): a Demon's or Spectre's bite on a player holding partial invisibility is played as the original plays it, and the Episode 2 session runs on it ([support](COMPATIBILITY.md#wire-33-a-bite-on-a-shadowed-player), [evidence](validation/WIRE33.md); the choices AB1 to AB17 are in the [note](E2M4_REFUSAL_INVESTIGATION.md#104-decisions); the owner ruled on all of them on 2026-12-18). Wires 23 to 32 still refuse that bite. **The follow-up, Episode 1 moves to the fix, is not started:** by the owner's ruling it is its own pull request, with its evidence re-run in full, and since 2026-12-19 it is step 2 of [the fold](#the-fold-into-one-vanilla-profile); until then Episode 1 (wire 29) keeps the stop. **Added 2026-12-23:** step 2 is in draft [PR #111](https://github.com/Copgunn/mutara/pull/111), where Episode 1 plays on wire 33 ([record](validation/FOLD_STEP2.md)). **The owner's hand test was done on 2026-12-18** (E2M4, no refusal; his three recordings replay equal against the genuine engine, [record §12.1](validation/WIRE33.md#121-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)).

Before it: M6a (Episode 1 as one session, with the finale, the easy skills and E1M7 on skill 3, wires 26 to 28) and M6b
(Nightmare, `-fast`, `-respawn` and the original's pause, wire 29) are merged; both are described under
[Later](#later), with the merged M4b to M5d milestones before them. The items of the
[vanilla completeness checklist](#vanilla-completeness-checklist) that waited for a ruling were ruled on on
2026-11-21 (declined, or in M6b, or in a later milestone the owner will name). Exact review state belongs to GitHub.

### The fold into one vanilla profile

Beside M7a, the 33 per-wire policies and the profiles before them are being folded into one vanilla profile: wire 33's behaviour, exactly, with
wires 1 to 32 removed from master (wires 1 to 22 and the older profiles only if the owner so rules, decision AC7). The [investigation](FOLD_INVESTIGATION.md) (PR #109, merged 2026-12-19) has the inventory, the costs and decisions
AC1 to AC17, which the owner took as recommended on 2026-12-19. The rule it works under, "a proof is pinned to a tagged commit", is in
[AGENTS.md](../AGENTS.md#old-proofs-and-the-fold); what it means for support is in [COMPATIBILITY](COMPATIBILITY.md#the-fold-proofs-pinned-to-a-tag).
Tag `wires-1-33` (commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`, pushed 2026-12-19) is the last commit that holds every policy and profile.

| Step | What it does | Ceiling (added lines) | Status |
| ---: | --- | ---: | --- |
| 1 | The rule change, the tag, the one line on the records of policies 23 to 32 (18 records), corrections, a manifest of the owner's hand recordings. No engine code | 600 | **Merged** ([PR #110](https://github.com/Copgunn/mutara/pull/110), 2026-12-19) |
| 2 | Episode 1 moves onto the existing episode session and wire 33's rules, with no new wire, configuration or `DSES` version, proven by the full Episode 1 matrix against the genuine engine ([plan](FOLD_INVESTIGATION.md#14-the-plan-for-step-2), [record](validation/FOLD_STEP2.md)) | 5,000 | **Merged** ([PR #111](https://github.com/Copgunn/mutara/pull/111), 2026-12-29); the owner's hand test of Episode 1 passed on 2026-12-29 ([record §10](validation/FOLD_STEP2.md#10-the-owners-hand-test-and-the-replay-of-its-recordings-2026-12-29)). A review follow-up, which is not a fold step, is in [record §12](validation/FOLD_STEP2.md#12-the-review-follow-up-2026-12-29-and-2026-12-30) |
| 3 | Remove wires 23 to 32, session configurations 1 to 5 and their formats. Every digest equal before and after | 20,000, new files counted whole (4,000 at first; 16,000 by the owner's ruling AE1 of 2026-12-30 and 20,000 by his ruling later that day, [investigation §15](FOLD_INVESTIGATION.md#15-step-3-decisions-ae1-to-ae7-and-the-owners-rulings-2026-12-30)); 23,000 by his ruling of 2026-12-30 ([§15.6](FOLD_INVESTIGATION.md#156-the-owners-rulings-of-2026-12-30-on-the-ceiling-the-mutation-run-and-two-points-on-existing-tests)) | In progress, draft [PR #114](https://github.com/Copgunn/mutara/pull/114) ([record](validation/FOLD_STEP3.md)) |
| 4 | Remove wires 1 to 22 and the profiles before them, if the owner so rules after the carry-forward census (decision AC7); the second tag comes first | 1,000 | Not decided |
| 5 | Names and comments to the [comments and names rule](../AGENTS.md#comments-and-names), the limits value (AC11 puts it here, AC14 keeps it out of the fold: for the owner), CI job names together with the ruleset | 2,000 | Not started |

A ceiling decides which pull request something lands in, never whether it lands. No step is merged by an agent.

**Owed after step 2, in a later pull request (the owner's ruling on AD22, 2026-12-29):** `tools/local/episode_session_real.py` is taught a declared genuine stop, so that a recording on which the genuine engine itself stops can be given to it whole. Until then the registered finale recording, where the original stops on the last command for lack of `HELP2`, is compared on its first 4,842 commands ([record §4](validation/FOLD_STEP2.md#4-the-hand-recordings)).
**Owed after step 3, each in a pull request of its own (the owner's rulings on AE11 and AE12, 2026-12-30, [investigation §15.3](FOLD_INVESTIGATION.md#153-decisions-ae8-to-ae12-with-the-rulings-given-so-far-2026-12-30)):** first, the DSIM 49 reader and the format text are corrected for a level entered with a carried chainsaw and paused at its first tic, whose captures the reader refuses today although the genuine engine and the simulation agree on them. Second, the command the genuine engine still holds at the load capture of a later level, where the simulation holds zeros: the follow-up also shows by a run, not by reading, that nothing reads those four fields before the next tic writes them. Third (ruling on AE16, 2026-12-30): the end screen's friendly line for a read of freed memory, which `doom-play` has not shown since it moved onto the episode session (it shows the error's raw name), is restored with a new test. Fourth (ruling of 2026-12-30 on the mutation run): a full mutation run of the kept code, as its own job on GitHub's runners; step 3's local run covers only the functions that lost line coverage.

## Open follow-ups and plans from earlier milestones

### Next narrow gameplay milestone

- **M3h9c follow-ups.** The real-E1M1 harness is merged (M3h9c, above). The
  matched timings found a codegen-split regression of 6-13% in time on the older Demon-profile
  workloads (`canonical_demon`, `demon_expanded_map`, `diagnostic_free`; identical digests),
  accepted as explained in decision G13 and to be reconsidered with the owner in a maintenance
  milestone. Still open after it: the actual intercept maximum, the `P_ChangeSector` work at 129 linked
  things and whether any per-tic witness fires on the real map, to be observed by the
  matched runs and recorded in its evidence record.
- **Later bounds and skills.** Barrels beyond 16 and pickups beyond 64 for the rest of
  Episode 1 need more actor slots (the M3h9b note's §5.3 formula) and their own evidence.
  Easy and hard skill (E4 option ii) were deferred by decision F10, not dropped: hard skill came
  with M4b, and easy skill is ruled into M6a (owner's ruling, 2026-11-21, under [Later](#later); parts 1 and 2 merged without it, and by his ruling of 2026-11-24 it is wire 28, built in [PR #86](https://github.com/Copgunn/DOOM/pull/86)).
- **A faster `DSIM` reader (parked; a later, separate PR that starts with an investigation).** The reader check on every capture was 53% of the real-map replay example's instructions in one Callgrind run ([PR #91](https://github.com/Copgunn/mutara/pull/91)); the reader is in `crates/doom-sim`.

Also revisit the rules the 14 other IWAD maps break (13 with one-sided walls of odd
degree, crossing or facing away from their sector, one BLOCKMAP with missing listings)
and the 22 maps that fail the sight certificate. Require source-first evidence and
unchanged earlier contracts. This is future work, not admission in M3h9b.

### Focused maintenance acceptance criteria

- Inventory production panic paths reachable from public inputs; replace recoverable
  failures with checked errors and preserve complete-state rejection evidence.
  Name remaining gameplay flags/constants with source references, without broad
  unrelated refactoring or changing historical profile semantics.
- Measure reference bytes against independently useful input/event coverage before
  adding large traces. Prefer compact uniquely useful evidence while retaining
  immutable historical fixtures/tools/archives. Any storage migration needs its own
  preservation proof and reviewed scope.

- Inventory repeated preflight walks and transaction staging against the measured
  component/allocation baseline. Any removal must preserve late-error rollback,
  bounded resources and complete source/event/RNG observations, with matched
  three-process timings and actual allocation counters. Do not add an unchecked
  release mode or fragile timing gate. Prioritize a separately reviewed bounded
  scratch reuse or one proven redundant validation over broad redesign.

### Map Scale, Limits, and Real-Map Readiness

**Broader readiness remains planned.** M3f1 supplies the merged line/sector
foundation; M3f2 supplies bounded coordinates/work and M3f3 composes a controlled
Demon gameplay subset; M3h6 replaces the static-geometry caps of the player and monster
world with the format's bounds, a per-map arithmetic certificate and derived work
values, so E1M1-sized geometry is admitted. Further stages
require separate owner direction. The longer-term
purpose is practical support for increasingly complex classic maps,
not unlimited geometry or arbitrarily larger constants.

Start from the [code-backed limits inventory](COMPATIBILITY.md#map-size-and-processing-limits).
It distinguishes original encoding/source constraints, parser allocation budgets,
temporary simulation restrictions, and CPU/traversal work bounds. Parsing a map
successfully does not mean a simulation configuration can execute it.

Acceptance for that future milestone:

- Inventory line, sidedef, sector, vertex, seg, node, subsector, BLOCKMAP and THING
  limits, including interactions between individual table and aggregate budgets.
- Identify unnecessarily restrictive bounds for valid classic maps; document
  encoding/source constraints that must remain and where wider internal indexes,
  dynamic work buffers or other representation changes are required.
- Keep classic compatibility distinct from extended map formats. Specify the
  intended supported slice and compatibility implications before changing limits.
- Preserve checked indexing/arithmetic/allocation, bounded memory and recoverable
  error atomicity; choose justified capacities and work budgets.
- Benchmark larger synthetic or legally redistributable public maps. Verify BSP,
  collision, sight, thinker/spatial ordering and deterministic runtime capacities.
- Add boundary, rejection and regression tests; preserve original-C evidence and
  historical canonical fixtures. Publish measurements and remaining restrictions.

This plan does not authorize commercial-asset access, new map formats or broader
monster/player behavior. Further stages require separate owner direction.

### Load rules stricter than the original

The owner asked for this list on 2026-12-01 (the ruling on decision J15 of the
[M7a note](M7A_REFERENCE_INVESTIGATION.md#wire-30-choices-taken-without-a-ruling-j1-to-j23)), for the later work on other people's
maps. A row is a rule that refuses, **when a map is loaded**, a map that linuxdoom-1.10 loads and plays with a defined result. None
is a silent difference: each is a typed refusal. None refuses a map of Episode 1, and the wire 30 rules refuse nothing on the nine
Episode 2 maps (the [load probe](validation/WIRE30.md#5-the-load-rules-and-the-load-probe)). What each rule admits and its limits
stay in [COMPATIBILITY](COMPATIBILITY.md); this list only says where the port is stricter than the C and what the C does instead.

How it was made: by reading the load rules in `crates/doom-sim` and the C on 2026-12-01, one rule at a time. "Read" means the C was
read and not run; "run" names a recorded genuine-engine run. The C citations are `linuxdoom-1.10/file:line`. Rule numbers are the
[M3h8 note's](M3H8_REFERENCE_INVESTIGATION.md#7-mover-load-rules-refining-m3h7-44); "wires" says which profiles apply the rule (a
frozen wire keeps a rule that a later wire lifted). The list is as complete as that read could make it, and what the read left
open is named under the table.

| Rule (error) | Wires | What it refuses at load | What the C does | Recorded in |
| --- | --- | --- | --- | --- |
| Rule 3, `MapScaleError::MoverNeighbor`, on special 24's sectors | 30 to 32 | a sector tagged by a G1 24 line that has no two-sided neighbour | `raiseFloor` aims at `P_FindLowestCeilingSurrounding`, which starts from `MAXINT` (p_spec.c:382-400), clamped to the sector's own ceiling (p_floor.c:317-329): the floor rises to its own ceiling. Read | J8 (b) |
| Rule 3, `MoverNeighbor`, on special 56's sectors | 30 to 32 | a sector moved only by W1 56 that has no neighbour | `raiseFloorCrush`: the same, minus 8 units (p_floor.c:317-328; p_spec.c:382-400). Read | J15 |
| Rule 5, `MapScaleError::MoverCount`, the plat count | 19 to 22: sectors of 88; 23 to 29: 88, 62, 20, 22; 30 to 32: the same four (not 10, 21, 14, 87) | more than 30 such sectors | `P_AddActivePlat` stops with `I_Error` only when a 31st plat is active at once (p_plats.c:288-299, called at 251; `MAXPLATS` 30, p_spec.h:306); defined until then. Read; the 31st plat was not run (J1) | J15, J1; rule 5 |
| Rules 3 and 4c (`MoverNeighbor`, `MapScaleError::SelfReferencingDoor`) on the door sectors of 3, 75, 29 and 61 | 30 to 32 | a close or switch door sector with no neighbour, or with a two-sided line that has the sector on both sides | a close door's top is `MAXINT` minus 4 units (p_doors.c:305-307; p_spec.c:387); the door goes down to its floor and the top is read only if it is later sent up. With a self-referencing line `getNextSector` returns the sector itself (p_spec.c:258-259). Read | J10 |
| Rule 3 on the plat sectors of 10, 21, 14 and 87 | 30 to 32 | a plat sector with no neighbour | 10 and 21: `low` and `high` are both the sector's own floor (p_spec.c:275; p_plats.c:207-214), so it does not move; 14 reads no neighbour (p_plats.c:197-205); 87: both end at the own floor (p_plats.c:235-243; p_spec.c:302). Read | J10 |
| Rule 3 on door sectors reached by tag | 19 to 32 (19 to 22: 63 and 109; 23 to 32 add 2, 46, 86, 103, 90, 16, 76) | a tagged door sector with no neighbour | normal and open doors: top is `MAXINT` minus 4 units (p_doors.c:331-335) and the door rises towards it; close-then-open reads no neighbour (p_doors.c:313-314). Read. A blazing door (109) is not in this list: see below | rule 3 |
| Rule 3 on plat sectors | 19 to 32 (19 to 22: 88; 23 to 32 add 62, 20, 22) | a plat sector with no neighbour | 88 and 62: `low` and `high` are the own floor (p_plats.c:207-214; p_spec.c:275); 20 and 22: `high` is the own floor (p_plats.c:188; p_spec.c:364-365). Read | rule 3 |
| Rule 3 on floor sectors | 19 to 32 (19 to 22: 36, 38; 23 to 32 add 70, 98, 23, 82, 5, 91, 18; under 30 to 32 also a sector of 19, 102, 37, 30, 58 or 59 that another kind moves too, where J4's exemption does not apply) | a floor sector with no neighbour | turbo lowering: -500 + 8 = -492 units (p_spec.c:302; p_floor.c:311-314); lowest floor: the own floor (p_floor.c:303-304; p_spec.c:275); raise: the own ceiling (p_floor.c:323-326); next floor: the own floor (p_spec.c:364-365). Read | rule 3 |
| Rule 4c, `SelfReferencingDoor`, the older door specials | 19 to 32 | a door sector with a line that has it on both sides | `getNextSector` returns the sector (p_spec.c:258-259); if the top is below the ceiling the upward move sets the ceiling to it at once (p_floor.c:169-180). Read | rule 4c |
| Rule 2, `MapScaleError::MoverFamily`, where no door use is involved | 19 to 22 | a sector in two mover families (door, plat, floor) | each starter skips a busy sector (p_doors.c:278-279; p_plats.c:168-169; p_floor.c:277-278). Run: E1M4 has such a sector and is compared with the genuine engine under wire 23 | rule 2; M4a decision H3 |
| Rule 4, `MapScaleError::MoverHeights` | 19 to 22 | a height a mover can reach beyond +-512 units | heights are full `fixed_t` values (p_setup.c:247-248). Run: E1M3 under wire 23 | rule 4 |
| Rule 4b, `MapScaleError::InvertingDoor` | 19 to 22 | a door whose smallest top is below its floor | the ceiling is set to that destination (p_floor.c:169-180). Read | rule 4b |
| Rule 5, `MoverCount`, reusable switch lines | 19 to 22: 63; 23 to 29: 46, 62, 63, 70; lifted under 30 to 32 (ruling K8) | more than 16 such lines | `P_StartButton` stops only when 17 buttons count down at once (p_switch.c:164-189; `BUTTONTIME` 35, p_spec.h:247). Run: wire 30's BUTTONS (20 lines) plays whole, BUTTON17 stops | rule 5; J9 (a) |
| Rule 8, `MapScaleError::SkyMover` | 19 to 22 | a mover sector with a sky ceiling | movers never read `ceilingpic`; the sky is read only for missiles and puffs (p_mobj.c:177-178; p_map.c:963). Run: E1M3 and E1M6 under wire 23 | rule 8, decision N4 |
| Rule 9, `MapScaleError::SwitchTexture` | 19 to 22: an 11 or 63 line with no Episode 1 switch texture; 23 to 29: a switch line whose front matches only a later episode's name; lifted under 30 to 32 (J5) | those lines | the search finds nothing: no picture change, no sound, no button, and the line still acts (p_switch.c:211-212, 224-262); registered does list the later names (p_switch.c:113-119, 130). Run: wire 30's SWBLUER | rule 9, decision N9a; M4a D3; J5 |
| `MapScaleError::Geometry`, linedef flag bits 9 to 15 | 15 to 29; lifted under 30 to 32 (ruling K8) | any linedef that carries them | the word is kept (p_setup.c:375) and nothing reads those bits. Run: wire 30's FLAGS | K8 |
| `Geometry`, a back side on a line without the two-sided flag | 15 to 32 | that line | defined: movement uses the back sector (p_map.c:211; p_maputl.c:305, 313) while sight, shots, sliding and sound treat the line as one-sided (p_sight.c:198; p_map.c:645, 829, 922; p_enemy.c:128). Read | M3h5 note §4.1 |
| `MapScaleError::Boundary` | 16 to 22 (optional on 23 to 32) | one-sided walls that do not form a closed boundary facing its room | the C has no such rule. Run: E1M3 fails it and is compared under wire 23 | M3h5 note §4.1 |
| The spawn position (`MonsterError::Arithmetic`) | 16 to 32 (the wall margin from 21; dropped for monsters under 28 to 32) | a thing whose centre is outside the vertex rectangle or the boundary's region, or a moving thing nearer a wall than the margin | `P_SpawnMapThing` places any thing with no test (p_mobj.c:776-784); one off the grid is left unlinked (p_maputl.c:431-447). Read | M3h9b decision F3 |
| `MapScaleError::Fit` | 15 to 28: every spawn; 29: all but a monster in a sector with `floor <= ceiling`; 30: the same, landings exempt too; 31 and 32: the same, the 27 decorations exempt too (its pickups and weapons are still tested) | a thing taller than its sector's opening | `P_SpawnMobj` sets `z` from the floor or the ceiling with no test (p_mobj.c:519-527). Run: GIB4 (wire 29), LANDC and LANDM (wire 30), HANGLOW (wire 31: hanging bodies in a sector 48 high) | wire 29; K8, J9 (b); L7 |
| A second player 1 start (`PlayerBodyError::Binding`) | 22 to 32 | a map with two type 1 things | `P_SpawnPlayer` points the player at the new body and the first keeps its `player` pointer (p_mobj.c:672-675): a "voodoo doll". Read | M4b note |
| The actor store (`StoreError::Capacity`) | 23 to 32 | more placed things, drops counted, than 1,024 slots hold | the only limit is zone memory: 6 MB (i_system.c:51), `Z_Malloc` stops when it is full (z_zone.c:220). Read | M4a decision H4 |
| Sector heights beyond +-1,024 units (`GeometryError::CoordinateOverflow`) | 17 to 32 | any such height | any `short` loads (p_setup.c:247-248). Read; play near +-32,767 units was not traced | M4a decision H3 |
| Sector heights beyond +-512 units | 14 to 22 | any such height | as above. Run: E1M3 (528 units) under wire 23 | M3h6 note §4.2 |
| `MapScaleError::Light` | 18 to 32 | a sector light outside +-32,704 | loaded as a `short` (p_setup.c:251); only the light thinkers do arithmetic on it (p_lights.c:320, 330). Read | M3h7 note §4.2 |
| The arithmetic certificate's 8,192-unit clause (`MapScaleError::Arithmetic`) | 17 to 32 | a map spanning 8,192 units or more on an axis, or a line that long | `SlopeDiv` takes unsigned arguments, so its shift wraps with a defined result (tables.c:50-61). Read | M3h6 note §4.2 |
| BLOCKMAP coverage (`MapScaleError::Blockmap`, the certificate's grid clause) | 17 to 32 | a vertex outside the BLOCKMAP grid, or a line missing from a cell it crosses | a cell outside the grid holds no lines (p_maputl.c:481-487); a missing line is simply not tested there. Read | M3h6 note §4.2, §4.5 |
| A BLOCKMAP above 32,768 words whose offsets all fit (`GeometryError::WorkLimit`) | 17 to 32 | that BLOCKMAP | the lists are read in bounds (p_maputl.c:478, 491-495). Read | M3h6 note §2.1 |
| Work and memory budgets (`GeometryError::WorkLimit`) | 17 to 32 | a map above them | no loader in the C counts anything. Read | [limits inventory](COMPATIBILITY.md#map-size-and-processing-limits) |
| A line special value no C `switch` names (`PursuitError::Specials`) | every wire with specials | such a line | ignored: `P_CrossSpecialLine` has no default case (p_spec.c:539-950) and `P_UseSpecialLine` does nothing for it (p_switch.c:323-652). Read | rule 1 |
| A sector special value the C does not name (`PursuitError::Specials`) | 18 to 32 | such a sector | ignored at load (p_spec.c:1276-1331); the game stops with `I_Error` only when a player stands on that floor (p_spec.c:1016-1017, 1065-1068), a defined stop. Read | M3h7 note §4.2 |
| The donut whose outer sector is its inner one (`DonutGeometry`) | 23 to 32 | a special 9 sector whose first line has it on both sides | both floors are started on the one sector and the second replaces the first; defined when the ring line found is two-sided (p_spec.c:1184-1217). Read | M4a decision H8 |
| `Wire30Stop::GameMode` for shareware | 30 to 32 | a shareware game | shareware keeps the Episode 1 switch list, as retail does (p_switch.c:113-119, 130). Read | J6 |
| The type envelope (`ActorError::Dimensions`) on the Cyberdemon's height | 32 | a map whose tallest sector is lower than 110 units when the skill spawns a Cyberdemon (its height, info.c:1672; each type's height is admitted against the map's tallest sector when its first thing spawns) | `P_SpawnMobj` tests no fit (p_mobj.c:515-527); the Cyberdemon stands in any sector. Read; step 8's load probe tries each of the nine maps on skills 0 to 4 in both game modes (90 (map, skill, mode) triples, 45 per mode); its result is in the [wire 32 record](validation/WIRE32.md#6-the-nine-maps-the-load-table-and-the-real-recordings) | Y19 |
| `LevelStartError::Episode` (constructor argument) | 32 | an episode other than 1 or 2 | `G_InitNew` clamps to 1-4 in retail and 1-3 in registered (g_game.c:1386-1402) and loads that episode's maps. Read | Y5 |
| The single-room rules of the first wires (`Walls`, `Lines`, axis-aligned `Geometry`, one sector) | 2 to 16 | any map that is not that kind of room | `P_SetupLevel` loads every lump with no such test (p_setup.c:649-664). Read | the M3h3 to M3h5 notes |

**Wire 31** adds no load rule beyond the `Fit` row above (a decoration in a sector whose floor is above its ceiling; its pickups and weapons keep the fit test the C
does not have). Its other refusals happen while a game runs, not at the load, and are in [COMPATIBILITY](COMPATIBILITY.md#wire-31-the-episode-2-things): strength
counted past `INT_MAX` (`Wire31Stop::StrengthOverflow`), a blocked plat 20 or 22 at the read of `low` (`PlatBlocked`, J14), a damage request above 1,000 and the
telefrag of a player (the C does neither in single-player Doom 1), and the states the `DSIM` 47 reader refuses
([STATE_FORMAT](STATE_FORMAT.md#dsim-v47--wire-31-the-episode-2-things)). The two `Wire31Pending` rows that an earlier draft of this list held are gone: the type
was removed when the last wire 31 thing was admitted (decision L9).

**Wire 32** adds the two rows above (the Cyberdemon's height against the map's tallest sector, and the episode argument). Its other refusals happen while a game runs and are in
[COMPATIBILITY](COMPATIBILITY.md#wire-32-the-episode-2-monsters): a read of a freed mobj by kind (`SimError::FreedReadOf`) and the states the `DSIM` 48 reader refuses
([STATE_FORMAT](STATE_FORMAT.md#dsim-v48--wire-32-the-episode-2-monsters)). A map that places a Cacodemon, a Lost Soul or a Cyberdemon no longer refuses at load.

**The Episode 2 session** adds no load rule; its refusals are at launch, in the session or at a restore, and are listed in
[COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a): episodes 3 and 4 and an episode above the mode's count (the original clamps or plays them),
registered Episode 2 without `SKY1` (the original never looks it up), retail without `SKY3` (the original stops there too, later), a shareware or
Episode 1-only IWAD given `--episode 2`, a demo whose clamped episode is not 2, a repeated `--map` or `--episode`, and a splat that fits at no node.

**Not in the list, because the original is undefined or stops there too** (the load refusal only moves the stop earlier; for most of
them the C misbehaves only if play reaches the state, so these too can refuse a map that happens to play): a DR door line with no
back side (rule 1, `DoorLine`: `sides[-1]`, p_doors.c:413); a DR door's sector that also takes a plat or a floor (rule 2:
p_doors.c:416-436, layout-dependent); a blazing door 109 with no neighbour (rule 3: `ceilingheight + speed` can overflow near
`MAXINT`, p_doors.c:320-325, p_floor.c:169); more than 64 scrolling lines (p_spec.c:1235, 1343-1344); more than eight special lines
in one window (rule 6, wires 19 to 22: p_map.c:242-243); a mover sector whose box arithmetic overflows (rule 10: p_setup.c:560-572);
the donut's null sectors (p_spec.c:1184-1190, 1202); a two-sided flag with no back side (p_setup.c:189-190) and a line with no front
side (p_setup.c:526); more than 128 lines in a slide window (p_maputl.c:544, 603-606); the certificate's overflow clauses
(p_maputl.c:56-57, 240, 246-248; p_map.c:155-158, 1034-1035, 1076-1077, 1144-1145); a BLOCKMAP offset above 32,767 (p_maputl.c:491,
493); a short REJECT (p_sight.c:315-320); an unknown thing number (`I_Error`, p_mobj.c:758-761); no player 1 start (p_mobj.c:675 is
never reached); a texture name missing from the table (`I_Error`, r_data.c:718-728).

**Not a rule but work not yet built:** thing types, line specials and sector specials that a later wire admits, skills and options
before their wires, and commercial mode.

**Not established by this read** (so in neither group): a zero-length linedef; the certificate's side-test and node-origin clauses;
heights near +-32,767 units; `Wire30Stop::GameMode` for the indetermined mode; a donut whose inner sector has no lines; the map
parser's own checks other than REJECT (reference ranges, BSP cycles, budgets).

## Later

The entries marked merged below are done; they keep their place here because this list is in dependency order
(see the note at its end). Where the project is now is under [Current milestone](#current-milestone).

- **M4b (merged as PR #58, 2026-11-14; decisions I1–I13 confirmed by the owner on 2026-11-10; see the
  [investigation note](M4B_REFERENCE_INVESTIGATION.md)).** Teleportation (line 97 and the landing thing), the
  Baron and `A_BossDeath`, hard skill, and with them E1M5, E1M8 and E1M9; the `DEMO1`
  (E1M5, skill 3) of the four-episode `DOOM.WAD`, which the genuine engine runs as registered because of its file
  name, is runnable here. Wire 24 (`PlayerMonstersEpisode1V2`, DSIM40) admits
  teleportation, the Baron, `A_BossDeath` and hard skill, and E1M5, E1M8 and E1M9 load on skills 2 and 3; the
  real-map runs (61, all matched against the genuine engine, local-only) and `DEMO1` are recorded in the
  [evidence record](validation/M4B.md#real-maps-and-demo1); the independent review is in the
  [review record](validation/M4B.md#independent-review-step-14); the Baron fireball wall tunnel is a declared
  refuse-the-tic witness ([COMPATIBILITY](COMPATIBILITY.md#the-baron-fireball-wall-tunnel-wire-24)); mutation
  testing, fuzzing and matched timings are recorded in the evidence record (the short-workload slowdown
  reproduces only from the 9p mount, not on ext4, so it is not a code regression; it is carried to the
  performance milestone below).
- **M4c (proposed, pending the owner): superseded by the owner's rulings of 2026-11-21.** It proposed pause, easy
  skill and the reborn reload as an admitted transition. By the rulings, pause goes to M6b below, and easy skills
  and the reborn reload to M6a (the reborn reload merged with part 1, PR #65; easy skills were not in part 2, merged 2026-11-25, and are wire 28, PR #86, merged 2026-11-26); no M4c will be made. Level transitions stay a
  later direction.
- **M6b, nightmare skill and the original's pause (named by the owner's ruling of 2026-11-21; phase 1, the
  [investigation note](M6B_REFERENCE_INVESTIGATION.md) and the genuine-engine items, merged as pull request #88; the owner ruled on
  decisions N1 to N11 on 2026-11-26; phase 2 is wire 29, merged as PR #89 on 2026-11-28, below).**
  Nightmare: respawning monsters (`P_NightmareRespawn`, `p_mobj.c:356-409`, with its trigger at `p_mobj.c:452-470`
  and the unchanged reaction time at `p_mobj.c:503-504`), fast monsters and the skill's other sites
  (the spawn option bit `p_mobj.c:743-751`; the skill limit and the respawn and fast set-up in `G_InitNew`,
  `g_game.c:1379-1380` and `g_game.c:1416-1436`; double ammunition `p_inter.c:95-101`; the chase and missile rules
  `p_enemy.c:719-720` and `p_enemy.c:738-742`), together with the original's pause command (the Pause key and the
  pause command in the tic command, `g_game.c:426-430`, `g_game.c:561-565`, `g_game.c:698-712`; the stopped game,
  `p_tick.c:135-136`). Citations checked against `linuxdoom-1.10/` on 2026-11-21. Its own investigation, owner
  decisions and evidence come first, as for every milestone.
- **M4p, simulation performance (merged as PR #60, merge commit 82e2207, 2026-11-15; decisions P1–P9 confirmed
  by the owner on 2026-11-15; see the [investigation note](M4P_REFERENCE_INVESTIGATION.md)).** Make
  `Simulation::advance` faster on the real Episode 1 maps without changing any digest, DSIM byte, refusal or
  event. Plan steps 1–10 are done: eleven optimisations (O1–O7, O9a–O9c, O10; O8 and O9d dropped because they made
  some workload costlier), each with its equivalence proof, a Callgrind regression guard in CI (`simulation-ir`)
  and its baseline. In a matched run on rustc 1.85.0, advance-only medians fell from 64–829 µs per tic on master
  to 33–150 µs (1.8× to 7.1× faster), with every real-map digest unchanged; P1's 150 µs target is met there and
  missed by 0.9 µs on E1M6 in an earlier run
  ([evidence record](validation/M4P.md#matched-timing)). The independent review found no behaviour difference.
  Mutation testing, fuzzing and the full gates from clean passed. Whether `simulation-ir` becomes a required
  check is the owner's call.
- Complete player/gameplay integration and broader monster/THING support.
- The remaining moving sectors and map specials (the established M3e direction) beyond
  the doors, lifts, floors, switches and exit of M3h8: crushers, ceilings, teleporters
  and the other triggers (stairs, locked doors and the other Episode 1 door, floor and plat
  kinds belong to M4a).
- **M4 — Demo compatibility:** version-specific playback and divergence diagnostics;
  keep DOS and Linux behavior claims separate.
- **M5 — Rendering and platform integration:** presentation/input/audio, with a
  custom Vulkan-first rendering direction across supported platforms as a future
  direction, not a commitment. Presentation must not change authoritative
  simulation or RNG.
  - **M5a (faithful software renderer; merged as [PR #61](https://github.com/Copgunn/DOOM/pull/61), merge commit 9a598b8, 2026-11-17; the post-merge CI run on master is green).**
    Phase 2 is implemented: the `doom-render` crate draws `R_RenderPlayerView`'s 3D view at high
    detail (screenblocks 9-11) and matches linuxdoom-1.10 on every synthetic frame in CI and on every
    frame of the scripted real Episode 1 runs (local-only); a local GIF viewer, a CI job for the
    genuine renderer, unit and contract tests and two fuzz targets are in. Owner decisions R1-R16 were
    confirmed 2026-11-15. Mutation testing (with an independent review of its dispositions), the
    independent code review, fuzz campaigns and timings are recorded. See the
    [investigation note](M5A_REFERENCE_INVESTIGATION.md) status
    line, [support](COMPATIBILITY.md#software-renderer-m5a) and the
    [evidence record](validation/M5A.md). Not part of M5a (M5b and later): status bar, HUD, automap,
    menus, palette flashes, window, input, sound, low detail, a modern renderer.
  - **M5b (playable: window, input, status bar, HUD messages, palette flashes and the real-time loop on
    the wire-24 simulation and the M5a renderer).** Phase 1, the investigation, is done (2026-11-17); owner
    decisions S1–S23 were confirmed by the owner on 2026-11-17, and Phase 2 was merged as
    [PR #62](https://github.com/Copgunn/DOOM/pull/62) on 2026-11-18. Done and recorded in the
    [evidence record](validation/M5B.md): the genuine status bar, HUD and input harnesses, the Rust status bar,
    HUD and `Display`, the input core, the app core and the `doom-play` window (a first play check and a
    focus-loss check ran under WSLg), session verification against the genuine engine, all 61 real Episode 1
    runs through the Rust display, the opt-in unrecorded full-resolution turning mode (S3 (ii)), the CI jobs
    and the Windows artifact job (it ran successfully on the pull request), both fuzz targets, the README
    animation, two pairs of independent reviews with their fixes, the mutation runs (every survivor of the first
    three is killed by a test or argued equivalent), and frame-time and tic-jitter timings (WSLg only, recorded, not
    gated). The final gates were all run from a clean clone at `d5a4c4a` (2026-11-17/18; every one passed, including the
    fourth mutation run; see [step 15](validation/M5B.md#step-15-final-gates-from-clean)). What remained then (CI on the exact final head, the
    Windows artifact rebuilt on it, the pull request marked ready and the owner's review) was done before the merge. [Support](COMPATIBILITY.md#playable-build-m5b) is written. The owner played the
    M5c build (M5b's input and picture included) on 2026-11-18 on Windows 11 and under WSLg (see [the owner's playtest](validation/M5C.md#the-owners-playtest-2026-11-18)); beyond that, a human has to judge feel, latency and looks. See the
    [investigation note](M5B_REFERENCE_INVESTIGATION.md#4-owner-decisions-s1s23-with-recommendations).
  - **M5c (sound effects matched to linuxdoom-1.10, and the closing of the status bar face's idle glance
    gap, S15).** Merged as [PR #63](https://github.com/Copgunn/DOOM/pull/63) on 2026-11-19 (branch
    `feat/m5c-sound`). Sound starts and the level-start wipe draw `M_Random`, so modelling both makes the idle
    face's left, ahead or right glance match the genuine engine replaying the session's demo. The owner confirmed
    decisions T1-T16 on 2026-11-18 (the reference is "linuxdoom-1.10 built with its in-process sound code (one define
    removed)"). **Done and recorded** in the [evidence record](validation/M5C.md): the genuine sound-logic and mixer
    harnesses with their goldens (steps 1 and 2); the proof that the audio library compiles and links in CI on all
    three systems (T7); wire 25 with canonical sound records, the corrected scream and the THING-loading truncation,
    compared with the genuine engine on the 64 synthetic items and the 61 real runs (step 3); the crate `doom-sound`
    (step 4); **the display contract with sound, `DDSP` version 2 and the sound session in the game loop, with every
    frame of the 64 items (45,540) equal and the face equal on every frame (step 5 part 1); restore and continue
    (step 6); the 61 real runs through the whole pipeline locally (158,966 tics: every sound row, every frame at both
    sizes and 98,578 mixer buffers equal, step 5 part 2); nine scripted app sessions against the genuine engine (step 5
    part 3); and sound in `doom-play` (a device sink that never waits for the device to play anything, `--volume`,
    `--no-sound`, End to mute, step 7)**; the CI job `M5c genuine sound (not required)` and the mutation workflow's coverage of `doom-sound`
    (step 8, part 1); five fuzz targets, the fifth for `DDSP` version 2 (step 11); timings (step 12); **and the independent
    review (step 13): three reviewers, no blocker, one major finding (the DSIM41 reader refused every capture of a map the
    THING truncation cuts short), 11 minor and 19 notes, each fixed or documented, with a test that failed before the change wherever a behaviour was fixed** ([record](validation/M5C.md#step-13-independent-review)). **The status bar face's idle glance gap (S15) is closed** in the
    owner's T14 wording ([COMPATIBILITY](COMPATIBILITY.md#the-status-bar-faces-idle-glance-is-closed-with-sound-decision-s15-t14)).
    **Mutation testing is done**: the first run's 74 survivors each have a disposition (60 killed by new tests, 12 equivalent,
    2 unreachable) and an independent check agreed; the final run at `a8abf0c` (999 mutants: 865 caught, 28 missed, 3 timeouts, 103
    unviable) had 14 new survivors, all killed by new tests; the confirming run at `937cf9d` (879 caught, 14 missed, 3 timeouts, 103
    unviable) missed only the 14 equivalent or unreachable mutants ([step 10](validation/M5C.md#step-10-mutation-testing)); a local verifier for
    `doom-play` sessions with sound exists (not in CI). One check failed on the branch: `Simulation instruction counts` at
    `3c1cc5d`, a code-generation effect of a review fix on one case; a code-only fix is on the branch (instruction counts end up
    0.01 to 0.34 percentage points higher in all nine cases, inside the threshold; the baseline is unchanged). **The job is green
    at `a8abf0c`, with all nine jobs of that run**, and the owner accepted the fix on 2026-11-18, which changed one call-site line of
    an existing test and no assertion, on the condition that every frozen wire's goldens pass in CI on that head, which they did
    ([record](validation/M5C.md#the-instruction-count-check)). The README gains a sound visual (waveforms of the genuine and Rust
    mixers for one synthetic session, 0 of 30,720 samples differing; [record](validation/M5C.md#the-sound-visual-and-the-session-checks-label)).
    CI was green on all nine jobs at `937cf9d` ([record](validation/M5C.md#the-ci-record)). **The final gates** were all run from a clean clone at `a15e0dc` on 2026-11-19 and every one passed (1,876 workspace tests; the Linux steps of the Stable job;
    the M5a, M5b and M5c genuine-engine jobs; all 60 fuzz targets built, 7 seed replays and 10 bounded campaigns on the five M5c targets with no finding; the 61 real runs
    through every local tool; the owner's 13 session demos, all passing) ([record](validation/M5C.md#step-14-final-gates-from-clean); a first run at `937cf9d` was
    stopped and is superseded). **What remained then** (the pull request marked ready with its rewritten body, the Windows artifact and CI on the final head, GitHub's
    record, and the owner's review) was done before the merge. The melt picture is not built: it is original behaviour, so not optional, and no milestone is named for it yet ([checklist](#vanilla-completeness-checklist)). **Observed by the owner on 2026-11-18** (one person, one evening, release builds of
    `3c1cc5d`; [the owner's playtest](validation/M5C.md#the-owners-playtest-2026-11-18)): on Windows 11 the window opens, the game
    plays at 35 frames a second, the mouse is captured and sound plays, with a delay on every sound that he judged normal for the
    original and left unchanged (the arithmetic puts the Windows range above the original's; both are in the
    [record](validation/M5C.md#sound-latency-the-arithmetic-in-full)); under WSLg sound plays but the pointer is not captured, so WSLg is
    keyboard-only for now; his 12 session files replay equal to the genuine in-process build (12 of 12). **Not judged:** macOS, long
    sessions, every map, every weapon and monster, vanilla bindings. **A fault he reported on Windows,** left mouse fire sticking
    while the mouse moves, did not reproduce in the app's event layer on Linux. He retested on Windows 11 on 2026-11-19 with the logging
    option `doom-play --input-log FILE`: the log shows three left-button releases that never reached doom-play (summary line Left 18/15) and
    points, as an inference, to the hidden cursor resting on the window's border at 125% display scaling. **By his ruling it is not fixed in M5c;**
    the fix is the first item of the next milestone, below ([record](validation/M5C.md#the-owners-windows-retest-with-the-input-log-2026-11-19)). Nobody has listened to the visual's WAV file, the SVG was not rendered on
    the development machine, and no MP4 was written (ffmpeg is not installed, so that code path has never run). **Owner rulings
    of 2026-11-18 (second set):** a game under WSLg that occasionally opens already paused stays as it is, and the owner will judge it
    when he plays; when sound or display refuses a tic the simulation's tic stays committed and its command stays in the demo while
    sound and display stay at the last good tic (a future save must never combine a simulation at tic N with sound or display at
    tic N-1); the layout-dependent label in `doom-play`'s exit line is enough, with nothing drawn on screen; the device queue's two-buffer
    start is accepted as presentation, unmeasured, and the owner will judge lag and crackle by ear; the macOS job's limit is 90
    minutes (the follow-up is below). Support is in [COMPATIBILITY](COMPATIBILITY.md#sound-effects-m5c). See the
    [investigation note](M5C_REFERENCE_INVESTIGATION.md) and its
    [owner decisions](M5C_REFERENCE_INVESTIGATION.md#5-owner-decisions-t1t16-with-recommendations).
  - **M5d (play fixes), merged as [PR #64](https://github.com/Copgunn/DOOM/pull/64) on 2026-11-21 (branch `feat/m5d-play-fixes`; [evidence record](validation/M5D.md)); the first item of the next milestone, by the owner's ruling of 2026-11-19.** *Status 2026-11-20: after the owner's Windows session a second round followed (re-grab and cursor-left report, writer threads, settle at a session's end; [record](validation/M5D.md#a7-the-owners-windows-session-of-2026-11-20-and-the-second-round)); on his retest the same day he accepted the stuck-fire fix and the slow-disk fix ([record](validation/M5D.md#a9-the-owners-retest-of-2026-11-20-his-rulings-and-the-close)); the pull request was then at his review gate, and he merged it on 2026-11-21. Follow-ups by his rulings are listed after item (d).* In this order: (a) **the stuck-fire fix** (proposed, untested):
    ask the window library for DPI awareness (`Conf { high_dpi: true, .. }` in `crates/doom-play/src/window.rs`) so that the client rectangle, the clip
    rectangle and the cursor share physical pixels and the clip holds the cursor inside the window; the requested size and the picture's fit are then in
    physical pixels and must be checked. Acceptance: on Windows at 100%, 125% and 150% scaling, a session of drag-firing against every edge with
    `--input-log` ends with left downs equal to ups and no resize line. If a release can still be lost, a real mouse capture is needed, which miniquad
    0.4.11 does not offer: a library change or upgrade, or a reviewed exception to the no-unsafe rule, which is the owner's decision
    ([record](validation/M5C.md#the-owners-windows-retest-with-the-input-log-2026-11-19)). (b) **Measuring the real sound latency on Windows and trying the cheapest way to shorten it**
    (the candidates and their costs are in the [evidence record](validation/M5C.md#sound-latency-the-arithmetic-in-full): the start threshold, a smaller callback
    or period, WASAPI with two periods, WASAPI at the mix rate with the library's resampler, drift control); which is cheapest is decided after measuring, and
    the declared schedule itself is part of the claim, not a presentation knob. (c) **Writing the session demo so that Ctrl+C or a closed console loses
    nothing** (options in the [lost-connection record](validation/M5C.md#the-lost-display-connection-under-wslg-what-is-saved): writing the demo incrementally,
    one tic at a time, is the safe-Rust candidate; the X connection loss under WSLg is the same class of exit). (d) **In that code change, by the owner's
    ruling:** the mouse-forwarding logic moves out of `crates/doom-play/src/input_log.rs` into a file named for what it does, and the review's three minor
    points are closed (M1: the log gains a line for each committed tic's command or fire bit and names the session; M2: the stale test comment at
    `crates/doom-play/src/audio.rs:601`; M3: the log's module comment states the exceptions to its pump rule and what position a button line carries on Windows).
    **Follow-ups, by the owner's rulings of 2026-11-20 ([record](validation/M5D.md#a9-the-owners-retest-of-2026-11-20-his-rulings-and-the-close)):**
    (1) **the default sound period becomes 128 frames, with the two-buffer start kept**: done in its own small pull request after M5d merged (branch
    `feat/audio-period-128`, [PR #67](https://github.com/Copgunn/DOOM/pull/67), merged by the owner on 2026-11-21); it edited the master test `the_numbers_are_those_of_the_specification` openly
    ([record](validation/M5D.md#the-default-period-becomes-128-frames-2026-11-21-its-own-pull-request)). (2) **A panic of the session writer's thread** (accepted as a documented limit in
    M5d): the exit names every session whose file is short and what it holds, but nothing is rewritten after the panic, so the writes still queued and
    the earlier sessions awaiting a rewrite are lost. The candidate fix is a synchronous rewrite by the loop thread at exit, from the app's own recording
    and from copies of the earlier sessions kept where both threads can reach them; two smaller points go with it (while play continues after a panic the
    pause box can still be wrong until exit, and a panic inside the rewrite at exit has no test). (3) **Code signing of the Windows build, for the first
    release:** Windows Smart App Control refused to start the unsigned build on the owner's machine
    ([limit](COMPATIBILITY.md#windows-smart-app-control-blocks-the-unsigned-build)).
- **M6a (Episode 1 from start to finish, in one session).** Phase 1 is written (2026-11-20, branch
  `feat/m6a-episode1-continuous`); rulings received 2026-11-21 on decisions U1–U15 of the
  [investigation note](M6A_REFERENCE_INVESTIGATION.md#5-owner-decisions-u1u15-with-recommendations); parts 1 and 2 of Phase 2 are merged, the easy skills and E1M7 on skill 3 remain (below).
  The owner ruled on 2026-11-22 that the 22,000-line cap holds and M6a lands in two parts; nothing is dropped.
  - **Part 1 (PR #65, merged 2026-11-23):** the level chain under wire 26. One session plays any
    Episode 1 map on skills 2 and 3 through both exits, the intermission, the next map with the carried player, the reborn
    reload and the secret route; it stops with a plain screen at E1M8's exit and at a load of E1M7 on skill 3. The wipe's
    draws are made and compared, its pictures are not shown. Compared with the genuine engine on synthetic maps in CI and on
    the owner's IWAD locally, his hand-test sessions included ([evidence record](validation/M6A.md)).
  - **Part 2 (a separate pull request, #80, on the branch `feat/m6a-part2` since 2026-11-23: built, hand-tested by the owner on 2026-11-24, merged 2026-11-25; [plan and rulings](M6A_REFERENCE_INVESTIGATION.md#7-part-2-plan-size-and-decisions-for-the-owner-2026-11-23)), under new format versions and, for its session, wire 27:** the
    finale and the melt pictures. Not in it, and a later pull request: the easy skills 0 and 1, and E1M7 on skill 3 (the spawn margin dropped for monsters; the
    earlier rulings said wire 26, then wire 27, and by the owner's ruling of 2026-11-24 the easy skills and E1M7 take wire 28,
    wire 27 being the intercept wrap below). Two known gaps of part 1 are recorded for part 2 (owner's
    rulings of 2026-11-23; neither changes a tic): **a session ended by restart and saved cleanly is not listed at exit**
    (`doom-play`'s closing lines name the last session only, though every session's file is written), and the screen at
    E1M8's exit still says the finale "comes after the hand test", where it now comes with part 2.
- **Wire 27 (the wrapping `P_InterceptVector`; [PR #82](https://github.com/Copgunn/DOOM/pull/82), merged 2026-11-24).**
  Implemented and compared with the genuine engine on eight synthetic items and locally on the owner's two E1M8 skill 2
  sessions that wire 26 refuses ([rule](COMPATIBILITY.md#wire-27-the-wrapping-p_interceptvector),
  [evidence](validation/WIRE27.md)). Not done, by the owner's rulings:
  - **Refused caller and wrap-class pairs are known gaps for a later wire**; the E1M8 finale is expected, not guaranteed.
  - **Wire 28:** the easy skills and E1M7 on skill 3, [merged as PR #86 on 2026-11-26](COMPATIBILITY.md#wire-28-the-easy-skills-and-e1m7-on-skill-3)
    (see the Wire 28 item below). PR #80 (M6a part 2, merged 2026-11-25) ran its finale-and-melt session on wire 27.
  - **A later pull request audits what the old certificate argument covers** (**done in draft PR #87, 2026-11-26**:
    [record](validation/AUDIT1.md)). It added tests, tools, synthetic goldens and CI steps, and no engine line. Results: the sector-11 cap
    is run per damage path and wire (only the Demon and Spectre bite on wires 23 to 27 is uncapped, as known; E1M8 only); the overshoot is shown in a
    full-engine run and the Rust walks visit the same cells (an overshoot that wraps is refused, not silent; no wire 29 item at that date: wire 29 later follows the wrapping sum, ruling D44 (b), [COMPATIBILITY](COMPATIBILITY.md#known-gap-the-block-walk-can-overshoot-its-end-cell)); the `movement.rs:869`
    survivor is killed; the reader's harness and the flaky test are done. No silent divergence reachable in play on wire 28 was found. The owner alone
    decides on a wire 29. The items as first written (history, kept): Its first item: a full-engine
    synthetic case where a short slide or use trace overshoots its block walk, compared tic for tic against Rust under wires
    26 and 27, and whether any Rust path substitutes a reach-bounded set of lines or things for the C's actual block walk
    ([the gap](COMPATIBILITY.md#known-gap-the-block-walk-can-overshoot-its-end-cell)). A named item of that audit: the
    open mutation survivor at `movement.rs:869` (`&&` replaced with `||` in the slide's `checked` flag), not proven
    equivalent, to be closed by a test or by a proof with a C citation ([record](validation/WIRE27.md)). Another named
    item: committing the independent reader's Rust-against-C harness ([record](validation/WIRE27.md#11-the-independent-read-2026-11-24)).
    Added from wire 28 by the owner's rulings of 2026-11-26, none changed now ([the list and the damage census](validation/WIRE28.md#12-the-owners-rulings-of-2026-11-26)):
    the public `damage_actor` on the player without the sector-11 cap; the Demon and Spectre bite without that cap on wires 23 to 27; the demo
    version-3 parsers accepting a button byte the writers refuse; `Snapshot::diagnostic_bytes` refusing version 44; the unexplained M7FIGHT timing.
  - **The independent read** of the bound derivation and of its premise (every actor's centre stays inside the map's vertex
    rectangle) was done on 2026-11-24; what it did not cover is in the record.
  - **A `doom-play` wall-clock test** (`a_stalled_disk_keeps_the_queue_bounded_and_loses_no_tic`) failed once on macOS
    in an unrelated run; **changed in draft PR #87** (the measurement, not the bound or the assertions;
    [AUDIT1 section 7](validation/AUDIT1.md#7-the-flaky-doom-play-wall-clock-test)).
- **Wire 28: the easy skills and E1M7 on skill 3 (PR #86, merged 2026-11-26).** `PlayerMonstersEpisode1V6`, `DSIM` 44, `DSES` 3: skills
  0 and 1 (double ammunition and half damage at skill 0), the Demon bite taking the sector-11 cap, and E1M7 on skill 3 through spawn rule S'' and
  the monster escape witness; `doom-play` plays skills 0 to 3 and refuses nightmare. Built and compared with the genuine engine on twelve
  synthetic items, SKILL0 and SKILL1, and locally on E1M7 at skill 3, the owner's five sessions of 2026-11-25, the 61 committed recordings replayed on skills 0 and 1 (2026-11-26, [§5.3](validation/WIRE28.md#53-real-maps-on-skills-0-and-1)) and the owner's hand test of 2026-11-26 (E1M7 on skill 3, E1M8 to the finale on skills 0 and 1; [§5.4](validation/WIRE28.md#54-e1m8-on-the-easy-skills))
  ([rule](COMPATIBILITY.md#wire-28-the-easy-skills-and-e1m7-on-skill-3), [evidence](validation/WIRE28.md),
  [source note](M6A_REFERENCE_INVESTIGATION.md#8-wire-28-the-easy-skills-and-e1m7-on-skill-3-source-investigation-2026-11-25)). Not done, by design:
  the witness is a refuse-the-tic stop, not the original's behaviour, and no recorded run has reached it; three engine questions were ruled on by the owner on 2026-11-26 (a direct monster spawn follows S''; `DSES` 3 refuses a skill byte its level does not have; `damage_actor` without the sector-11 cap stays, a known divergence: [record §12](validation/WIRE28.md#12-the-owners-rulings-of-2026-11-26)); nightmare is M6b; the wires 23 to 27
  keep the bite divergence ([COMPATIBILITY](COMPATIBILITY.md#silent-divergence-in-wires-23-to-27-the-bite-on-a-sector-of-special-11)).
- **Wire 29: Nightmare, `-respawn`, `-fast` and the original's pause (M6b phase 2, PR #89, merged 2026-11-28).** `PlayerMonstersEpisode1V7`, `DSIM` 45,
  `DSES` 4, `DDSP` 5, `DSND` 4 and demo version 4: skill 4 (double ammunition, spawn bit, reaction time, the fast table, both `A_Chase` rules, the corpse
  respawn), the two options, kills above the level total, the pause (command byte, paused tic, turbo message, the stopped level with its picture and
  sound calls) and the block-walk's wrapping step sum; `doom-play` plays skills 0 to 4 with `--respawn`, `--fast` and the Pause key (`P` too under modern bindings;
  Esc and focus loss keep the app's pause). Built and compared with the genuine engine on the 19 synthetic items of phase 1 and nine more
  (`STALE`, `STALE2`, `BOSS2`, `FASTOUT`, `WRAP`, `DEADSPEC`, `LOADP`, `TURBOP`, `REBORNP`, `STEPREAD`, `MELTP`, `DEADEXIT`, `BARRELP`, `BARRELF`, `BARRELN`, `MISS0`, `MISSP`, `MISSF`), on frames, sound and mixer, on real maps and on
  the owner's hand test of 2026-11-27 (six recordings) ([rule](COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause), [evidence](validation/WIRE29.md)). Not done, by design: a read of a
  freed respawned corpse (four readers: the dead player's turn, a monster's chase, a barrel's explosion, a missile's contact) is a refuse-the-tic stop (`FreedRead`), not the original's behaviour, and a non-vanilla option to play on is decision D50, for a later milestone; the other fast-table histories wait for menus, saves and cheats;
  mutation testing of the diff is done, six survivors answered ([record §12](validation/WIRE29.md#12-mutation-testing)); cheats are not in
  this milestone, and no Nightmare lockout exists; the independent read's eight findings are answered in [record §17](validation/WIRE29.md#17-the-independent-read-eight-findings).
- **M7a, Episode 2 (current; phase 1 merged as PR #97 on 2026-11-29 and K1 to K12 ruled that day; see the
  [investigation note](M7A_REFERENCE_INVESTIGATION.md)).** The Cacodemon, the Lost Soul and the Cyberdemon; the plasma
  rifle, cells, skull keys, berserk and invulnerability; crushers, stop lines, perpetual lifts, close doors and the
  other line specials Episode 2 uses; a game started on episode 2, the secret route through E2M9, the boss death on
  E2M8, the Episode 2 intermission, sky and finale; both game modes. Split (ruling K2): wire 30 lines and
  movers, wire 31 things, wire 32 monsters, then the episode in the session, one pull request each.
  **Wire 30** (`PlayerMonstersEpisode2V1`, `DSIM` 46; [PR #98](https://github.com/Copgunn/mutara/pull/98), merged):
  crushers and their stop line, the crushing floor, close and switch doors, perpetual lifts and their stop line, six floor
  types with texture heights, two light types, the gun line and the -1 line; the three load rules of K8; registered and
  retail as a simulation input. Built and compared with the genuine engine on synthetic items, with planted faults, a load
  probe of the nine maps, a fuzz target and an independent review ([rule](COMPATIBILITY.md#wire-30-episode-2s-line-specials-and-movers), [evidence](validation/WIRE30.md)).
  Not done, by design: no Episode 2 map loads (things and monsters are wires 31 and 32); states the original leaves
  undefined are refuse-the-tic stops, not its behaviour (the 31st plat, the 17th button, a floor 37 with no model, a floor 30
  whose pressed switch changes the destination, a blocked plat 14); the runtime sidedef textures a switch changes are not in
  the state (they belong to the saving milestone, ruling D2); shareware, commercial and indetermined modes are refused. The
  owner ruled on the choices taken without a ruling (J1 to J23) on 2026-12-01: plats 20 and 22 move to the read under
  wire 31 (J14), and the instruction-count gate is to measure one codegen unit in a pull request of its own (J22, done
  there: [the measurements](M7A_REFERENCE_INVESTIGATION.md#wire-30-choices-taken-without-a-ruling-j1-to-j23)).
  **Wire 31** (`PlayerMonstersEpisode2V2`, `DSIM` 47; [PR #101](https://github.com/Copgunn/mutara/pull/101), merged): the plasma rifle and cells with
  `P_CheckAmmo`'s whole order, the three skull keys and their locks, berserk and invulnerability (the powers, the punch, the fist and chainsaw toggle, damage
  under invulnerability, the colour map, the palette and the status bar), the 27 decorations with thing 23 and the hanging things, a carried level with the rifle
  and no power or key, and plats 20 and 22 refusing at the read of the never-written `low` (J14). Built and compared with the genuine engine on 34 synthetic
  items, two two-level items (registered and retail) and nine rendered items, with planted faults, a fuzz target, mutation testing in two passes, three independent
  reads and the owner's rulings of 2026-12-02 ([rule](COMPATIBILITY.md#wire-31-the-episode-2-things), [evidence](validation/WIRE31.md)). Not done, by design: the
  BFG and the super shotgun, the monsters (wire 32), the episode number and the session (pull request 5); a strength past `INT_MAX` and a damage request above 1,000 are
  refuse-the-tic stops; the owner signed the choices L1 to L15 as written on 2026-12-03.
  **Wire 32** (`PlayerMonstersEpisode2V3`, `DSIM` 48; merged [PR #103](https://github.com/Copgunn/mutara/pull/103), 2026-12-17): floating, the Cacodemon, the Lost Soul's charge, slam and removal, the Cyberdemon with its radius of 40, `A_BossDeath`
  by episode with the E2M8 exit, the episode number as a constructor input, a monster's line clears outside its own turn and a berserk pack at full health. Built and compared with the genuine engine on 53 synthetic items, with planted faults, a
  real-map harness over the nine maps in both modes and the Episode 1 control ([rule](COMPATIBILITY.md#wire-32-the-episode-2-monsters), [evidence](validation/WIRE32.md)). Not done, by design: a read of a freed mobj (a removed Lost Soul, a respawned corpse) is a
  refuse-the-tic stop, not the original's behaviour (decision D50 for a later milestone); no Episode 2 map is played by a person or by the session, and no recording reached an exit (0 exits in the cold run at the final code; the record has the counts); Episode 2's
  session, intermission, finale and sky are the next entry; the owner signed the choices Y1 to Y37 as written on 2026-12-18 (Y22 and Y26 on 2026-12-16).
  **The Episode 2 session** ([PR #104](https://github.com/Copgunn/mutara/pull/104), merged 2026-12-18; `DSES` 5, `DDSP` 6, the demo's episode byte): `doom-play --episode 2` and `--map E2M<N>` in both modes, the chain and the E2M9 return, Episode 2's intermission, the sky by mode, E2M8's finale, the music names as data. Compared with the genuine engine on synthetic items and, on real maps, by scripted session runs that reach no exit and by the owner's three hand-played recordings of 2026-12-18 (E2M1's exit, the secret route, E2M8's finale; [rule](COMPATIBILITY.md#the-episode-2-session-m7a), [evidence](validation/M7A_SESSION.md#81-the-hand-test-and-the-replay-of-its-recordings-2026-12-18)). Not done, by design: music playback, Episodes 3 and 4, a scripted route to any exit on a real map (the Tier 2 walks are the owner's recordings, Z9); the owner signed the choices Z1 to Z23 as written on 2026-12-18.
  **Wire 33** (`PlayerMonstersEpisode2V4`, `DSIM` 49, `DSES` 6; [PR #108](https://github.com/Copgunn/mutara/pull/108), merged 2026-12-19): a bite on a shadowed player, for the Episode 2 session only ([rule](COMPATIBILITY.md#wire-33-a-bite-on-a-shadowed-player), [evidence](validation/WIRE33.md)). Not done when it merged: Episode 1's move to it (step 2 of [the fold](#the-fold-into-one-vanilla-profile), in draft PR #111 as of 2026-12-23).
- **Simulation follow-up (decided: the THING-loading truncation is closed under wire 25 only).** `P_LoadThings` ends the
  whole THINGS loop at the first Doom II type (doomednums 64-69, 71, 84, 88, 89) when `gamemode != commercial`
  (p_setup.c:317-337). Wire 25 (decision T4, confirmed 2026-11-18) stops loading there, with a synthetic map and
  genuine-engine evidence; wires 12-24 still spawn a type-65 THING and everything after it, and stay as they are. The
  gap is recorded in
  [COMPATIBILITY](COMPATIBILITY.md#known-gap-thing-loading-stops-at-the-first-doom-ii-type-outside-commercial-mode);
  no Episode 1 map is affected. Wire 25 is part of the M5c pull request.
- **CI follow-up (owner ruling, 2026-11-18): split or trim the `Stable / macos-latest` job.** It took 38 to 50 minutes on the
  M5c heads; its limit was raised from 60 to 90 minutes in M5c as a stopgap. A later milestone splits the job or trims what
  it repeats, without dropping a validation step or changing a required check's name. *2026-12-29:* the limit is 120 minutes,
  and Ubuntu's 80 (were 90 and 60), by the owner's ruling on AD24 in fold step 2; the item stands. Windows' limit is 60 (was 45) by
  his ruling of the same day on the review of step 2 ([FOLD_INVESTIGATION §14.11](FOLD_INVESTIGATION.md#1411-the-owners-rulings-on-the-review-of-step-2-2026-12-29)).
- **CI follow-ups (owner's rulings on AD24, 2026-12-29).** *Find what slowed the tests in CI run 52664514339, the first on Rust
  1.101.0:* the logs and a same-machine timing do not show the compiler to be the cause; the slow Ubuntu job was slower in its
  Python and C steps too ([record](validation/FOLD_STEP2.md#11-the-slow-ci-run-the-time-limits-and-the-pin-that-was-not-made-2026-12-29)).
  *Pin CI's stable Rust:* not done in fold step 2. Eleven `tools/reference/check_*.py` scripts ask for `cargo +stable` by name and
  the migration check (`evidence_storage.py verify-git`) protects their bytes, so the Stable jobs cannot be pinned from the
  workflow and `rust-toolchain.toml` alone; it needs the owner's ruling on those scripts first.
- Multiplayer and deathmatch, after their source/game-context dependencies can be
  independently validated. They are original behaviour, so not optional; no milestone is named
  for them yet ([checklist](#vanilla-completeness-checklist)). Later experiments follow the same
  validation rule.
- **A guide for modders and for people building on the engine** is planned after full Doom 1 (the owner's word of 2026-12-30; no milestone is named for it yet).

The established historical labels are retained; this order expresses dependencies,
not old document append order. Current exclusions remain in [COMPATIBILITY](COMPATIBILITY.md#deferred-systems).
An exclusion of original behaviour means "not yet", never "optional": the
[vanilla completeness checklist](#vanilla-completeness-checklist) below lists every feature of the original and
where it stands.

## Vanilla completeness checklist

**The owner's standing rule (2026-11-21): nothing linuxdoom-1.10 does is optional.** A size cap decides which
milestone something lands in, never whether it lands. The only exceptions are the items the owner declined by
explicit ruling on 2026-11-21: separate DOS programs (the IPX and the serial and modem drivers), a separate
process (the sound server), build options (timer-driven sound, the French build), the X11 window and its
options, and id's in-house or DOS-only paths (`-statcopy`, `-cdrom`, the development-directory options); the
memory zone is not ported as a mechanism. Each is marked on its row with its reason. Nothing else is optional.

The list was built file by file from the original source at the repository's upstream commit
`a77dfb96cb91780ca334d0d4cfd86957558007e0` (the directories `linuxdoom-1.10/`, `sndserv/`, `ipx/` and `sersrc/`),
so the original defines it, and every `.c` file of those four directories (62, 4, 3 and 3 files) is cited by at
least one line. A file name without a directory is in `linuxdoom-1.10/`; `file:line` points at the function,
option or table meant. One line per item: what it is, where it lives, and its status as recorded in this roadmap
and in [COMPATIBILITY](COMPATIBILITY.md) on 2026-11-21:

- **done (M…)**: delivered by that milestone, within the support and limits COMPATIBILITY gives it. "Baseline"
  means the merged foundations at the top of [Done](#done).
- **partly done (M…)**: what is done, then what is not.
- **in M6a (wire 28, PR #86, merged 2026-11-26)** and **in M6b**: the milestone the owner's rulings of 2026-11-21 name for the item
  (see [Later](#later)). M6a part 2 and its follow-up merged on 2026-11-25 (pull requests #80 and #84): the finale and the melt are marked "(M6a part 2)"; the easy skills and E1M7 on skill 3 (wire 28) merged as PR #86 on 2026-11-26; what part 1 delivered
  ([PR #65](https://github.com/Copgunn/DOOM/pull/65), merged 2026-11-23) is marked "(M6a part 1)". Two broader directions under Later are
  also named where they apply: "M4 — Demo compatibility" and the M3e direction for moving sectors.
- **in M7a**: Episode 2 ([Current milestone](#current-milestone)); "phase 1 investigated" means read in the source and, where the
  row says so, run in the genuine engine on synthetic items, with nothing built in Rust yet (rows updated 2026-11-29); "built in
  wire 30" means built in [PR #98](https://github.com/Copgunn/mutara/pull/98) and compared with the genuine engine (rows
  updated 2026-12-01); "built in wire 31" means the same in [PR #101](https://github.com/Copgunn/mutara/pull/101) (rows updated 2026-12-02).
- **in a later milestone, to be named by the owner**: ruled in on 2026-11-21, no milestone named yet.
- **not started**: no milestone is named for it yet. It is not optional; it waits for the owner to name one.
- **declined by the owner's ruling (2026-11-21)**: code in the source that is a separate DOS program, a separate
  process, a build option or id's in-house path, declined by the owner's explicit ruling; the reason is given on
  each row. These rows are the only exceptions to the standing rule, and the list is closed. The memory zone is
  a variant: not ported as a mechanism, with the behaviour that depends on it listed
  [below](#zone-dependent-behaviour).

Work still on a branch is not counted until it is merged. M6a part 2 is merged (2026-11-25): Episode 1's finale and the melt
pictures are counted below; the easy skills were not in it. Not items: code the source compiles out or never calls (the sliding
doors at `p_doors.c:557-764` are inside `#if 0`; the colour-fade wipe at `f_wipe.c:73-129` is never chosen,
because `D_Display` asks only for the melt at `d_main.c:339`), and an end-of-game text screen, which
linuxdoom-1.10 does not have (no file in the source refers to one).

### Start-up, game modes and files

| What | C files | Status |
| --- | --- | --- |
| Game mode from the IWAD's file name: shareware, registered, retail, commercial (Doom II, Plutonia and TNT all run as commercial) | `d_main.c:563` (`IdentifyVersion`), `doomdef.c`, `doomstat.c` | partly done (M5b): `doom-play` takes shareware, registered or retail from the file name; the Doom II, Plutonia, TNT and French names not started |
| French Doom II: its file name sets the language, which changes only which quit message is shown | `d_main.c:658-667`, `m_menu.c:1100-1105` | not started; it lands with Doom II (the owner's ruling of 2026-11-21 declined only the `-DFRENCH` build, below) |
| French text, compiled only with a `-DFRENCH` define | `dstrings.h:34`, `d_french.h` | **declined by the owner's ruling (2026-11-21)**: the shipped `Makefile:9` does not set the define |
| Finding the IWAD through `DOOMWADDIR`, and the configuration file `~/.doomrc` through `HOME` | `d_main.c:575-615` | not started |
| WAD files: the directory, lump lookup and caching | `w_wad.c:292`, `w_wad.c:325`, `w_wad.c:351` | done (baseline) |
| Extra WAD files (`-file`), the "modified game" notice that waits for Enter, the shareware refusal and the registered-lump check | `d_main.c:938-946`, `d_main.c:1024-1061`, `w_wad.c:141` | not started |
| Response files (`@file` on the command line) | `d_main.c:722` (`FindResponseFile`) | not started |
| Start-up text: the version banner, the shareware or commercial notice, the start-up messages | `d_main.c:817-875`, `d_main.c:1064-1113` | not started |
| The command line itself | `i_main.c`, `m_argv.c:41` (`M_CheckParm`) | not started: `doom-play` has its own options; the next table says where one stands in for an original option |
| The configuration file: the defaults table (keys, mouse, volumes, screen size, detail, gamma, chat macros, sound server, memory), read at start, written at quit | `m_misc.c:234`, `m_misc.c:340`, `m_misc.c:308`, `i_system.c:116` | not started (`doom-play` reads no configuration file, M5b decision S7) |
| The memory zone and its size (`mb_used`) | `z_zone.c`, `i_system.c:71-76` | not ported as a mechanism (owner's ruling, 2026-11-21); behaviour that depends on it is handled case by case and listed ([the list](#zone-dependent-behaviour)). Reason: Rust ownership replaces it; only its errors and its memory layout can be observed |
| Error exits (`I_Error`) | `i_system.c:162` | partly done (M5c): the errors the admitted features reach are refusals that keep the state (decision T11) |
| The clock and quitting: `I_GetTime` at 35 tics a second; `I_Quit` leaves the net game, stops sound and writes the configuration | `i_system.c:88`, `i_system.c:116` | partly done (M5b): the app's own loop runs 35 tics a second; the net and configuration steps of quitting not started |

### Command-line options

Every `M_CheckParm` call in `linuxdoom-1.10/`; the DOS drivers' own options are under
[multiplayer](#multiplayer-and-deathmatch).

| Option | C files | Status |
| --- | --- | --- |
| `-nomonsters` | `d_main.c:808` | not started |
| `-respawn` | `d_main.c:809` | not started |
| `-fast` | `d_main.c:810` | not started |
| `-devparm`: the development banner, F1 screenshots, the tic dots | `d_main.c:811`, `m_menu.c:1511`, `i_video.c:361` | not started |
| `-deathmatch`, `-altdeath` | `d_main.c:812-815` | not started |
| `-skill` | `d_main.c:967` | partly done (M5b): `doom-play --skill` picks medium or hard; the option itself not started |
| `-episode` | `d_main.c:974` | partly done (M7a session): `doom-play --episode 1` or `2`; the option itself not started |
| `-warp` | `d_main.c:997` | partly done (M5b; Episode 2 in the M7a session): `doom-play --map` starts E1M1-E1M9 and E2M1-E2M9 directly; the option itself not started |
| `-turbo` | `d_main.c:885` | not started (the turbo message is done; see [single-player](#playing-a-single-player-game)) |
| `-file` | `d_main.c:938` | not started |
| `-playdemo` | `d_main.c:948`, `d_main.c:1135` | partly done (M4b): see [demos](#demos); the option itself not started |
| `-timedemo` | `d_main.c:951`, `d_main.c:1143`, `g_game.c:1625` | not started |
| `-record` | `d_main.c:1127`, `g_game.c:1530` | partly done (M5b): every recorded `doom-play` session is a version-110 demo; the option itself not started |
| `-maxdemo` | `g_game.c:1539` | not started |
| `-loadgame` | `d_main.c:1150` | not started |
| `-timer`, `-avg` | `d_main.c:982-995`, `p_spec.c:1253-1264` | not started |
| `-config` | `m_misc.c:357` | not started |
| `-debugfile` | `d_main.c:359`, `d_net.c:166` | not started |
| `-nodraw`, `-noblit` | `g_game.c:1627-1628`, `d_main.c:209` | not started |
| `-net`, `-port`, `-dup`, `-extratic` | `i_net.c:255-316` | not started |
| `-statcopy` | `d_main.c:1116`, `g_game.c:1137` | **declined by the owner's ruling (2026-11-21)**: it passes a memory address to an external DOS statistics program |
| `-cdrom` | `d_main.c:877`, `g_game.c:1278`, `m_menu.c:520`, `m_menu.c:583` | **declined by the owner's ruling (2026-11-21)**: it writes to the DOS directory `c:\doomdata` |
| `-shdev`, `-regdev`, `-comdev`, `-wart` (with the reloadable `~` WAD files) | `d_main.c:617-656`, `d_main.c:909-936`, `w_wad.c:236` | **declined by the owner's ruling (2026-11-21)**: they load from id Software's in-house development directories |
| `-2`, `-3`, `-4`, `-disp`, `-geom`, `-grabmouse` | `i_video.c:719-744` | **declined by the owner's ruling (2026-11-21)**: options of the X11 window (see [platform](#platform)) |

### Title screen, demo loop and menus

| What | C files | Status |
| --- | --- | --- |
| The title and demo loop: title, credits and help pages by game mode, the demos in turn, their timing, the title music | `d_main.c:423-530` | not started |
| Any key during the demo loop opens the menu | `g_game.c:521-532` | not started |
| The main menu (new game, options, load, save, read this, quit), the skull cursor and the menu sounds | `m_menu.c:856`, `m_menu.c:1740` (`M_Drawer`), `m_menu.c:1834` (`M_Ticker`), `m_menu.c:1847` (`M_Init`) | not started |
| The episode menu, with the shareware and registered limits | `m_menu.c:893-948`, `m_menu.c:1866-1888` | not started |
| The skill menu, with the nightmare confirmation | `m_menu.c:867-917` | not started |
| The options menu: end game, messages on or off, detail, screen size, mouse sensitivity, sound volumes | `m_menu.c:800-850`, `m_menu.c:951-1180` | not started |
| The load and save menus: six slots with descriptions | `m_menu.c:511-680` | not started |
| Quick save and quick load | `m_menu.c:681-750` | not started |
| The help pages ("read this"), by game mode | `m_menu.c:752-800`, `m_menu.c:1030-1046` | not started |
| Quitting: the confirmation, a random quit message, a quit sound | `m_menu.c:1054-1110`, `dstrings.c:35` | not started |
| The function keys F1-F11 and the `-` and `=` screen-size keys | `m_menu.c:1511-1610` | not started |
| Message boxes and the thermometer bars | `m_menu.c:1183`, `m_menu.c:1228` | not started |
| Menu control by joystick and mouse | `m_menu.c:1362-1440` | not started |
| The open menu pauses a single-player game | `p_tick.c:138-145` | not started |

### In-game screen

| What | C files | Status |
| --- | --- | --- |
| The 3D view: walls, floors and ceilings, sky, sprites, weapon sprites, the Spectre's fuzz, light levels, the light-amplification colormap | `r_main.c:870` (`R_RenderPlayerView`), `r_bsp.c`, `r_segs.c`, `r_plane.c`, `r_things.c`, `r_draw.c`, `r_sky.c`, `r_data.c` | done (M5a): high detail, screen sizes 9-11 |
| Screen sizes 3-8, with the view border | `r_main.c:658` (`R_SetViewSize`), `r_draw.c:731`, `r_draw.c:843` | not started (M5a draws sizes 9-11 and never the border) |
| Low detail | `r_draw.c:211`, `r_draw.c:643`, `r_main.c:654` | not started (M5a refuses it: this source's low-detail column drawer is broken, decision R2) |
| The invulnerability colormap | `p_user.c:362-369` | built in wire 31 (PR #101): the inverse map, its blink and the sky left alone, equal to the genuine frames of a synthetic item; no game shows it yet, because the session refuses episode 2 |
| Player colours 2-4 | `r_draw.c:385`, `r_draw.c:459` | not started (M5a refuses it) |
| The status bar: numbers, keys, weapons owned, the face and its idle glance | `st_stuff.c:1108` (`ST_Drawer`), `st_stuff.c:988` (`ST_Ticker`), `st_lib.c` | done (M5b; the glance with sound in M5c) for single player |
| Palette flashes for damage, pickups, berserk and the radiation suit | `st_stuff.c:1000` | partly done (M5b, M7a wire 31): every palette wire 24 can reach, and under wire 31 the berserk term, compared with the genuine frames (BERVIS) |
| The HUD message line | `hu_stuff.c:486`, `hu_stuff.c:505`, `hu_lib.c` | done (M5b) |
| Messages on or off, and Enter to show the last message again | `hu_stuff.c:659`, `m_menu.c:978`, `m_menu.c:1582` | not started |
| Gamma correction | `v_video.c:51`, `m_menu.c:109`, `m_menu.c:1597` | partly done (M5b): `--gamma 0-4` picks the five genuine tables; F11 and its message not started |
| Drawing 2D pictures | `v_video.c:204`, `v_video.c:271-493` | partly done (M5b): everything the status bar and HUD draw; flipped pictures (the cast call) and the rest not started |
| The automap: follow, pan, zoom, grid, marks, the map title, the computer map's display | `am_map.c:614` (`AM_Responder`), `am_map.c:805`, `am_map.c:1332`, `hu_stuff.c:442-470` | not started |
| Map names for the automap title, for each game | `hu_stuff.c:115-286` | not started |
| Screenshots (PCX files) | `m_misc.c:442`, `m_misc.c:503`, `g_game.c:970` | not started |
| The screen melt between screens | `f_wipe.c:141-227`, `d_main.c:222-344` | partly done (M5c): the melt's 320 `M_Random` draws at the level start are accounted for (decision T6), and under wire 26 the draws of every transition are made and compared (M6a part 1); done (M6a part 2) in the finale-and-melt configuration that `doom-play` plays: every melt's pictures, one step per tic of wall time, compared step by step with the genuine engine ([COMPATIBILITY](COMPATIBILITY.md#the-finale-and-the-melt-m6a-part-2)) |

### Sound and music

| What | C files | Status |
| --- | --- | --- |
| Sound effects: which sound starts, on which channel, with which priority, volume, stereo position and pitch | `s_sound.c:255`, `s_sound.c:519`, `s_sound.c:753`, `sounds.c` | done (M5c) |
| The in-process mixer at 11,025 Hz, and handing its buffers to the device | `i_sound.c:539`, `i_sound.c:666`, `i_sound.c:738` | done (M5c): the reference is linuxdoom-1.10 with its in-process sound code (decision T2); what the device adds is presentation |
| The separate sound server the shipped build uses | `sndserv/soundsrv.c`, `sndserv/linux.c`, `sndserv/sounds.c`, `sndserv/wadread.c`, `i_sound.c:62-65`, `doomdef.h:84` | **declined by the owner's ruling (2026-11-21)**: a separate process; M5c's reference is the in-process mixer (decision T2) |
| Timer-driven sound output (`SNDINTR`) | `i_sound.c:917-985`, `doomdef.h:85` | **declined by the owner's ruling (2026-11-21)**: a build option the shipped build leaves off |
| The sound-effect and music volume settings | `s_sound.c:616`, `s_sound.c:631`, `m_menu.c:816-850` | not started (`doom-play --volume` is the app's own option) |
| Music selection: the song of each map, the intermission, the finale and the title; pausing; `idmus` | `s_sound.c:497-515`, `s_sound.c:644-706`, `sounds.c` | not started |
| Music playback | `i_sound.c:830-890`, `sndserv/linux.c:67` | in a later milestone, to be named by the owner (owner's ruling, 2026-11-21): linuxdoom-1.10 has no music reference (these functions are empty), so a music player cannot be compared with the original |

### Playing a single-player game

| What | C files | Status |
| --- | --- | --- |
| Skill: Hurt Me Plenty (medium) | `p_mobj.c:743-751` | done (M3h9c, M4a) |
| Skill: Ultra-Violence (hard) | `p_mobj.c:743-751` | done (M4b) |
| Skills: I'm Too Young To Die (double ammunition, half damage) and Hey, Not Too Rough | `p_mobj.c:743-751`, `p_inter.c:95-101`, `p_inter.c:799-800` | partly done (M6a, wire 28, PR #86, merged 2026-11-26): skills 0 and 1 built and compared on synthetic items, the session items and, locally, the 61 recordings replayed on both skills (63 demos each; none reached the E1M8 victory) and the owner's hand test of 2026-11-26, which reached the E1M8 finale on both skills ([WIRE28 §5.4](validation/WIRE28.md#54-e1m8-on-the-easy-skills)) ([COMPATIBILITY](COMPATIBILITY.md#wire-28-the-easy-skills-and-e1m7-on-skill-3)); the owner ruled them into M6a on 2026-11-21 and parts 1 and 2 merged without them |
| Skill: Nightmare: fast monsters, respawning monsters, double ammunition, its own chase rules | `g_game.c:1379-1380`, `g_game.c:1416-1436`, `p_mobj.c:356-409` (`P_NightmareRespawn`), `p_mobj.c:452-470`, `p_mobj.c:503-504`, `p_enemy.c:672` (`A_Chase`), `p_enemy.c:719-720`, `p_enemy.c:738-742`, `m_menu.c:898` | in M6b (owner's ruling, 2026-11-21); investigated in phase 1 ([note](M6B_REFERENCE_INVESTIGATION.md)); built in wire 29 (PR #89, merged 2026-11-28) and compared with the genuine engine on synthetic items, and on real maps ([rule](COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause), [evidence](validation/WIRE29.md)) |
| A new game: the skill and episode limits of each game mode, the random reset, each episode's sky | `g_game.c:1345`, `g_game.c:1365` (`G_InitNew`) | partly done (M4b, M5b): a new game straight onto an Episode 1 map on medium or hard; the rest not started |
| The level exit and the secret exit | `g_game.c:1002`, `g_game.c:1009` | done (M3h8, M4a, M6a part 1): the exit tic completes and is recorded; under wire 26 the session goes on to the intermission, under wires 1-25 the next tic is still refused ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)) |
| Finishing a level: the players finish, statistics and par times go to the intermission | `g_game.c:779`, `g_game.c:978-998`, `g_game.c:1020` | partly done (M6a part 1): one player, Episode 1 ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)); the rest not started |
| The next map: the normal order, the secret level and the way back, Doom II's maps 15, 31 and 32 | `g_game.c:1064-1110`, `g_game.c:1147-1179` | partly done (M6a part 1): Episode 1's order, E1M3's secret exit to E1M9 and the way back to E1M4 ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)); after E1M8 the finale follows (M6a part 2); Episode 2's chain, its secret route through E2M9 and E2M8's exit into the finale in the M7a session ([COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a)); episodes 3 and 4 and Doom II not started |
| What the player carries to the next map (health, armour, weapons, ammunition, backpack) and loses (keys, powers) | `g_game.c:779-792`, `p_mobj.c:642` | done (M6a part 1), on skills 2 and 3 ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)) |
| Every Episode 1 map on every skill (E1M1-E1M9 x skills 0-4): each pair loads and plays, with no thing refused at spawn | `p_mobj.c:743-751` (the skill spawn bits) | partly done (M4b, M5b): skills 2 and 3 load on 17 of the 18 pairs and E1M7 on skill 3 is refused at load, skills 0 and 1 are not admitted, skill 4 is not admitted ([the table](COMPATIBILITY.md#skills-and-maps-load-table)); under wire 28 (PR #86, merged 2026-11-26) skills 0 and 1 are admitted and E1M7 on skill 3 loads, skill 4 is admitted under wire 29 (PR #89 (merged 2026-11-28); real-map runs equal the genuine engine, [evidence](validation/WIRE29.md)). Milestones, confirmed by the owner on 2026-11-21: **M6a** for skills 0-3 (its load report for all 36 pairs, naming the refusing thing and rule for each refusal, comes before easy skills are admitted; if M6a's size cap is reached first, the owner names the milestone the remainder moves to, and nothing is dropped) and **M6b** for skill 4. Proving a refused spawn takes: (a) the thing and the bound that refuses it (M6a's report); (b) a source investigation of what linuxdoom-1.10 does for that case, cited by file:line; (c) a synthetic scene reproducing it, run through the genuine engine and Rust in CI; (d) admission under a new explicit configuration (wire 26; wires 1-25 keep refusing, their rules are frozen); (e) real-map runs on that map and skill compared tic for tic, locally |
| A monster or a corpse ending up behind a one-sided wall, with the game continuing: a move is refused only when the thing's box would straddle a one-sided line, so a thing whose box already overlaps such a wall can be carried wholly behind it in one move, for example by the thrust of damage | `p_map.c:189-212` (`PIT_CheckLine`), `p_mobj.c:137-164` (`P_XYMovement`), `p_inter.c:817-831` (the damage thrust) | not started, milestone to be named by the owner: not optional. By the owner's ruling of 2026-11-21, M6a (not in its merged parts 1 and 2; with E1M7 on skill 3 under wire 28, PR #86, merged 2026-11-26) admits such a monster at spawn under its new configuration only and refuses the tic, with the state preserved, if a move would put its centre behind the walls; that refusal is a declared limit, not this behaviour. Built in wire 28 as the monster escape witness ([COMPATIBILITY](COMPATIBILITY.md#wire-28-the-easy-skills-and-e1m7-on-skill-3)). Its size and a proposed milestone follow M6a's investigation |
| Death and the reborn reload | `p_user.c:182` (`P_DeathThink`), `g_game.c:800`, `g_game.c:924` (`G_DoReborn`) | done (M3h9c, M6a part 1): the death view and the reborn request; the reload in a `doom-play` session under wire 26 ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)) |
| The original's pause: the Pause key, the pause command in the demo, the stopped game, the pause picture, paused music | `g_game.c:426-430`, `g_game.c:561-565`, `g_game.c:698-712`, `p_tick.c:135-136`, `d_main.c:303-311`, `s_sound.c:497` | in M6b (owner's ruling, 2026-11-21); investigated in phase 1 ([note](M6B_REFERENCE_INVESTIGATION.md)); built in wire 29 (PR #89, merged 2026-11-28): the Pause key (and `P` under modern bindings) sends the command, compared on synthetic items, frames, sound and the owner's hand test ([rule](COMPATIBILITY.md#wire-29-nightmare-respawn-fast-and-the-originals-pause), [evidence](validation/WIRE29.md)); `doom-play`'s Esc pause stays the app's own (M5b) |
| The turbo message | `g_game.c:671-679` | done (M4a) |
| The game states and what each draws (level, intermission, finale, demo screen) | `g_game.c:605` (`G_Ticker`), `d_main.c:193` (`D_Display`) | partly done (M5b, M6a parts 1 and 2, M7a session): the level, the intermission and the finale of Episodes 1 and 2 ([Episode 1](COMPATIBILITY.md#episode-1-as-one-session-m6a), [Episode 2](COMPATIBILITY.md#the-episode-2-session-m7a)); the demo screen not started |

### Intermission and finale

| What | C files | Status |
| --- | --- | --- |
| The single-player tally: kills, items, secrets, time and par, with the counting sounds and the skip on a press | `wi_stuff.c:1318-1468`, `wi_stuff.c:1470` | done (M6a part 1), for Episode 1, and in the M7a session for Episode 2 (E2M1 to E2M7 and E2M9, both modes; [COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a)); percentages above 100 and "sucks" are reproduced by construction, not witnessed ([COMPATIBILITY](COMPATIBILITY.md#the-twelve-quirks-of-the-transitions-ruling-u8-reproduce-all-twelve)) |
| The maps of episodes 1-3: "you are here", the marks on finished levels, the animated backgrounds (whose drawing never runs, `wi_stuff.c:588`, while their random draws do) | `wi_stuff.c:421-602`, `wi_stuff.c:752-816` | partly done (M6a part 1, M7a session): episode 1's ([COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a)) and episode 2's, `WIMAP1` with its nine animations and the splats ([COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a)); episode 3 not started |
| The intermission of episode 4 and Doom II (no map) | `wi_stuff.c:771-811`, `wi_stuff.c:1538-1706` | not started |
| The intermission music | `wi_stuff.c:1503-1515` | not started: the session chooses the name `D_INTER` as data and plays nothing |
| The Doom 1 finale: each episode's text crawl | `f_finale.c:96-191`, `f_finale.c:261` | partly done (M6a part 2, M7a session): episode 1's ([COMPATIBILITY](COMPATIBILITY.md#the-finale-and-the-melt-m6a-part-2)) and episode 2's (`E2TEXT` over `SFLR6_1`, [COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a)); episodes 3 and 4 not started |
| The Doom 1 end screens: episode 1's picture (by game mode), episode 2's, episode 3's bunny scroll, episode 4's | `f_finale.c:644`, `f_finale.c:700-738` | partly done (M6a part 2, M7a session): episode 1's picture, by game mode, and episode 2's `VICTORY2` in both modes ([COMPATIBILITY](COMPATIBILITY.md#the-episode-2-session-m7a)); episode 3's bunny scroll and episode 4's not started |
| The Doom II text screens after maps 6, 11, 20 and 30 and the secret maps 15 and 31 | `f_finale.c:142-191`, `g_game.c:1154-1168` | not started |
| The Doom II cast call, with its sounds | `f_finale.c:377-643` | not started |
| The finale music | `f_finale.c:96-191` | not started: the session chooses the names `D_VICTOR` and the like as data and plays nothing |

### Saving and loading

| What | C files | Status |
| --- | --- | --- |
| Saving a game: six slots, a description, a version string, the 0x2c000-byte buffer limit | `g_game.c:74-75`, `g_game.c:1261-1320` | not started |
| What a save holds: players, the world, thinkers and specials, **and the runtime sidedef textures** (a switch press writes one, `p_switch.c:229, 241, 253`; wire 30's `DSIM` 46 does not carry them, ruling D2 of M7a, so a floor 30 whose destination depends on a pressed switch is refused there) | `p_saveg.c:47-586` | not started |
| Loading a game, with the version check | `g_game.c:1192-1252` | not started |
| Saving through the game command, so a network game saves on every machine | `g_game.c:435`, `g_game.c:714-720` | not started |

### Demos

| What | C files | Status |
| --- | --- | --- |
| Recording a demo (version 110) | `g_game.c:1506`, `g_game.c:1549` | partly done (M5b): every recorded `doom-play` session; `q` to stop (`g_game.c:1508-1509`) and the buffer limit not started |
| Playing a demo back | `g_game.c:1491`, `g_game.c:1582-1622` | partly done (M4b): Episode 1 demos within what wire 24 admits, `DEMO1` among them; general playback is the "M4 — Demo compatibility" direction under [Later](#later) |
| The end of a demo, the `-timedemo` result and quitting after `-playdemo` | `g_game.c:1647` | not started |

### Cheats

| What | C files | Status |
| --- | --- | --- |
| The cheat matcher (scrambled key sequences) | `m_cheat.c` | not started (`doom-play` passes cheat keys on as ordinary keys, M5b) |
| `iddqd`: god mode | `st_stuff.c:549-562` | not started |
| `idfa` and `idkfa`: weapons, ammunition, armour and keys | `st_stuff.c:564-593` | not started |
| `idmus`: change the music | `st_stuff.c:595-623` | not started |
| `idspispopd` and `idclip`: walk through walls | `st_stuff.c:625-634`, `p_user.c:242` | not started |
| `idbehold` and its six powers | `st_stuff.c:636-655` | not started |
| `idchoppers` | `st_stuff.c:657-662` | not started |
| `idmypos` | `st_stuff.c:664-674` | not started |
| `idclev`: change level | `st_stuff.c:676-721` | not started |
| `iddt`: the whole map and its things on the automap | `am_map.c:287`, `am_map.c:701-706` | not started |

### Multiplayer and deathmatch

| What | C files | Status |
| --- | --- | --- |
| Starting a network game and keeping the tics in step: packets, resending, `ticdup` | `d_net.c:368` (`NetUpdate`), `d_net.c:476`, `d_net.c:555`, `d_net.c:602`, `d_net.c:636` (`TryRunTics`) | not started |
| The Linux UDP network driver | `i_net.c:90-348` | not started |
| The DOS IPX driver (`-nodes`, `-port`, `-vector`) | `ipx/IPXSETUP.C`, `ipx/IPXNET.C`, `ipx/DOOMNET.C` | **declined by the owner's ruling (2026-11-21)**: a separate DOS program that starts DOOM and talks to it through an interrupt vector |
| The DOS serial and modem driver (`-com2` to `-com4`, `-port`, `-irq`, `-8250`, `-dial`, `-answer`, the baud rates) | `sersrc/SERSETUP.C`, `sersrc/PORT.C`, `sersrc/DOOMNET.C` | **declined by the owner's ruling (2026-11-21)**: a separate DOS program that drives the serial port's hardware |
| The consistency check between players | `g_game.c:681-695` | not started |
| Co-operative play: up to four players, their starts, respawning at a start, the body queue | `g_game.c:210`, `g_game.c:844` (`G_CheckSpot`), `g_game.c:924-966`, `p_mobj.c:740` | not started |
| Deathmatch and altdeath: random starts, weapons that stay, items that come back, frags | `g_game.c:897`, `p_setup.c:109`, `p_mobj.c:578`, `p_inter.c:168`, `p_inter.c:668` | not started |
| The level timer (`-timer`, `-avg`) | `p_spec.c:1092-1097`, `p_spec.c:1253-1264` | not started |
| Chat, with its macros and destinations | `hu_stuff.c:65`, `hu_stuff.c:587`, `hu_stuff.c:617` | not started |
| Watching another player (F12) | `g_game.c:506-518` | not started |
| The multiplayer status bar: frags and the face's background colour | `st_stuff.c:499-507`, `st_stuff.c:971` | not started |
| The multiplayer intermission: the co-operative and deathmatch tables | `wi_stuff.c:818-1316` | not started |
| Network demos | `g_game.c:1582-1622` | not started |

### Episodes 2 to 4

| What | C files | Status |
| --- | --- | --- |
| The Lost Soul | `p_enemy.c:1419` (`A_SkullAttack`) | in M7a (built at wire 32 step 4 and compared with the genuine engine; merged, PR #103) |
| The Cacodemon | `p_enemy.c:950` (`A_HeadAttack`) | in M7a (built at wire 32 step 3 and compared with the genuine engine; merged, PR #103) |
| The Cyberdemon | `p_enemy.c:969`, `p_enemy.c:1759`, `p_enemy.c:1765` | in M7a (built at wire 32 step 5 and compared with the genuine engine, its `A_BossDeath` at step 6; merged, PR #103) |
| The Spider Mastermind | `p_enemy.c:821`, `p_enemy.c:882`, `p_enemy.c:1765` | not started |
| The boss deaths of E2M8, E3M8, E4M6 and E4M8 | `p_enemy.c:1609` (`A_BossDeath`) | partly done (M4b, M7a wire 32 step 6): E1M8's; E2M8's exit in the simulation is in M7a (built at wire 32 step 6 and compared with the genuine engine; merged, PR #103), its finale is in M7a's session (PR #104, merged 2026-12-18); the rest not started |
| The plasma rifle and the BFG 9000 | `p_pspr.c:564`, `p_pspr.c:578`, `p_pspr.c:781`, `p_pspr.c:818` | the plasma rifle is built in wire 31 (PR #101), compared with the genuine engine on synthetic items; the BFG is not placed in Episode 2 and is not started |
| Items wire 24 does not admit: berserk, invulnerability, skull keys, cells | `p_inter.c:339` (`P_TouchSpecialThing`) | built in wire 31 (PR #101), compared with the genuine engine on synthetic items |
| The skies of episodes 2-4, and the level load that replaces them in retail | `g_game.c:1464-1479`, `g_game.c:458-468` | episode 2's is built in M7a's session (PR #104, merged 2026-12-18; both modes compared with the genuine engine); the rest not started |
| Switch textures by game mode (registered: episodes 1-2; retail: episode 1 only; commercial: all) | `p_switch.c:107-131` | partly done (M4a, M7a wire 30): the episode 1 list, and under wire 30 the list of the game mode (registered 29 pairs, retail 19), proven in both modes on synthetic items; a texture only in another list is still refused on wires 23 to 29 (decision D3); commercial is refused |
| Episode 2's line specials that Episode 1 does not use: crushers and their stop line, the crushing floor, close and switch doors, perpetual lifts and their stop line, six floor types, two light types, a gun line | `p_ceilng.c:172`, `p_plats.c:139`, `p_doors.c:264`, `p_floor.c:260`, `p_lights.c:236` | built in wire 30 (PR #98): all 23, compared with the genuine engine on synthetic items; no Episode 2 map loads yet |
| Episode 2 as a game: the start on episode 2, the secret route through E2M9, the Episode 2 intermission and finale | `g_game.c:1386-1481`, `g_game.c:1097-1099`, `wi_stuff.c:240-251`, `f_finale.c:122-124` | built in M7a's session (PR #104, merged 2026-12-18): E2M1 to E2M9 in both modes, the E2M5 secret route, the intermission, E2M8's finale; hand-tested by the owner on 2026-12-18, his three recordings equal to the genuine engine (E2M1's exit, the secret route, E2M8's finale; the other maps' exits have no real-map run) |
| Episode 4 (retail only) and the shareware limit of one episode | `g_game.c:1389-1403`, `m_menu.c:919-948` | not started |

### Doom II

| What | C files | Status |
| --- | --- | --- |
| The Heavy Weapon Dude (Chaingunner) | `p_enemy.c:845`, `p_enemy.c:865` | done (M3h1) |
| The Hell Knight | `p_enemy.c:979` (`A_BruisAttack`), `info.c` | not started |
| The Revenant | `p_enemy.c:1002-1120` | not started |
| The Mancubus | `p_enemy.c:1351-1418` | not started |
| The Arachnotron | `p_enemy.c:898` (`A_BspiAttack`), `p_enemy.c:1771` | not started |
| The Pain Elemental | `p_enemy.c:1512`, `p_enemy.c:1522` | not started |
| The Arch-vile and resurrection | `p_enemy.c:1129-1350` | not started |
| The Wolfenstein SS | `info.c` (`MT_WOLFSS`) | not started |
| Commander Keen and its door | `p_enemy.c:566` (`A_KeenDie`) | not started |
| The boss brain and the cube spawner | `p_enemy.c:1813-1993` | not started |
| The super shotgun and its weapon-change rule | `p_pspr.c:366`, `p_pspr.c:696`, `p_enemy.c:1778-1810`, `p_user.c:298-304` | not started |
| The megasphere | `p_inter.c:409` | not started |
| MAP07's boss deaths | `p_enemy.c:1609` (`A_BossDeath`) | not started |
| A telefrag that kills the player: on the last map (MAP30) a monster's teleport stomps whatever stands on its landing, the player included | `p_map.c:102-105`, `p_inter.c:847-852` | not started; refused today (decision L5 of the [M7a note](M7A_REFERENCE_INVESTIGATION.md#wire-31-step-plan-and-choices-taken-without-a-ruling-l1-onward)) |
| The Doom II line specials (blazing doors and lifts, fast stairs and the rest); the W1 blazing door 109 is done (M3h8) | `p_spec.c:492`, `p_switch.c:276`, `p_doors.c:264`, `p_plats.c:139`, `p_floor.c:453` | not started |
| The Doom II skies by map range | `g_game.c:1455-1463` | not started |
| The Doom II map names (Plutonia's and TNT's are compiled out, so those games show Doom II's) | `hu_stuff.c:169-286`, `hu_stuff.c:453-460` | not started |
| THING loading stops at the first Doom II type outside commercial mode | `p_setup.c:317-337` | done (M5c, wire 25) |

### Simulation systems

| What | C files | Status |
| --- | --- | --- |
| Fixed-point arithmetic, the trigonometry tables, the two random streams | `m_fixed.c`, `tables.c`, `m_random.c:57-72` | done (baseline; `M_Random` with M5b and M5c) |
| Bounding boxes and byte order | `m_bbox.c`, `m_swap.c` | done (baseline) |
| Thinkers and the order of a tic | `p_tick.c:53-157` | done (baseline, M3h7) |
| Loading a map | `p_setup.c:122-700` | done (M3h6, M3h9c, M4a) for single player |
| Spawning map things: the skill bits and the multiplayer-only things | `p_mobj.c:708` (`P_SpawnMapThing`), `p_mobj.c:740-751` | partly done (M3h9c, M4b): single player on medium and hard |
| Movement, collision, sliding, use, hitscans, radius damage and the crush check | `p_map.c`, `p_maputl.c` | done (baseline-M4b) for every admitted thing, with the refusals listed under [limits](#limits-overflows-and-quirks) |
| Sight | `p_sight.c:135`, `p_sight.c:257` | done (baseline-M3h6) |
| Thing physics, missiles, puffs and blood | `p_mobj.c:90-546`, `p_mobj.c:812-988` | done (baseline-M4b) for every admitted thing |
| The player think: movement, the view, powers, the weapon change | `p_user.c:77-386` | partly done (M3g4, M3h9c): everything wire 24 admits and, under wire 31, invulnerability, berserk and the strength toggle; walking through walls and the super shotgun rule not started |
| The weapons of Episode 1: fist, chainsaw, pistol, shotgun, chaingun, rocket launcher | `p_pspr.c:282-760`, `d_items.c` | done (M3g7, M3g8, M4a) |
| Monster thinking: looking, chasing, attacking, pain and death | `p_enemy.c:174-782` | done (baseline-M4b) for the seven monsters wire 24 admits |
| The monsters of Episode 1: Zombieman, Shotgun Guy, Imp, Demon, Spectre, Baron of Hell (with E1M8's boss death) | `p_enemy.c:802`, `p_enemy.c:821`, `p_enemy.c:913`, `p_enemy.c:935`, `p_enemy.c:979`, `p_enemy.c:1609`, `info.c` | done (M3g6, M3h1, M3h2, M4a, M4b) |
| Pickups, damage, death and drops for Episode 1 | `p_inter.c:74-918` | done (M3g9-M4a) for what wire 24 admits |
| Exploding barrels | `p_enemy.c:1598` (`A_Explode`), `p_map.c:1164` | done (M3h9b) |
| Doors | `p_doors.c:63-499` | partly done (M3h8, M4a, M7a wire 30): every Episode 1 kind, and under wire 30 the close doors and the switch doors; the others not started |
| Floors, stairs and the donut | `p_floor.c:209-555`, `p_spec.c:1163` | partly done (M3h8, M4a, M7a wire 30): every Episode 1 kind, and under wire 30 the floors 19, 102, 37, 30, 58, 59 and 56 and the gun line 24; the others not started |
| Lifts and platforms | `p_plats.c:52-314` | partly done (M3h8, M4a, M7a wire 30): the three Episode 1 kinds, and under wire 30 the perpetual and raise-and-change lifts and their stop line; the others not started |
| Ceilings and crushers | `p_ceilng.c:52-335` | partly done (M7a wire 30): the crush-and-raise types 3 and 4 (specials 73, 74 and 77), their 30 slots and the stop line; the other ceiling types (lower to floor, raise to highest, silent crushers) are not started |
| Lights | `p_lights.c:46-357` | partly done (M3h7, M4a, M7a wire 30): every sector light and the line specials 35, 13 and 104; the other light lines not started |
| Switches and buttons | `p_switch.c:155-654` | partly done (M3h8, M4a, M7a wire 30): Episode 1's switches and Episode 2's (registered and retail lists); the rest not started |
| Teleporters | `p_telept.c:48` (`EV_Teleport`) | done (M4b) |
| Line specials by crossing, use and shot | `p_spec.c:492`, `p_switch.c:276`, `p_spec.c:959` | partly done (M3h8-M4b): the 38 specials Episode 1 uses; the rest not started |
| Sector specials | `p_spec.c:1009`, `p_spec.c:1239` | partly done (M3h7, M4a): all but 10 (a door that closes after 30 seconds) and 14 (one that opens after 5 minutes) |
| Animated walls and floors, the scrolling wall | `p_spec.c:148`, `p_spec.c:1083-1160` | partly done (M3h7, M5a): what the Episode 1 maps show; the rest not checked |

### Platform

| What | C files | Status |
| --- | --- | --- |
| The X11 window with shared memory, the palette upload, 2x to 4x scaling | `i_video.c:352`, `i_video.c:538-594`, `i_video.c:692`, `i_video.c:920-930` | **declined by the owner's ruling (2026-11-21)**: `doom-play` has its own window (M5b); the frame and palette it shows are the original's |
| Keyboard and mouse events from X11: key translation, mouse grab and motion | `i_video.c:97`, `i_video.c:194`, `i_video.c:309` | partly done (M5b): the key translation was checked against a declared stand-in for Xlib; the app feeds its own event stream (decision S4) |
| Building each tic's command from keys and mouse, double-click use included | `g_game.c:237` (`G_BuildTiccmd`), `g_game.c:504` (`G_Responder`) | done (M5b), cheat keys excepted |
| The joystick | `g_game.c:583-590`, `m_menu.c:1362` | in a later milestone, to be named by the owner (owner's ruling, 2026-11-21): the handling in `g_game.c` and the menus, fed by a modern controller, because no linuxdoom-1.10 driver produces the events |

### Limits, overflows and quirks

The [quirk register](QUIRKS.md) lists the quirks of the original that the 2026-11-21 sweep found, with the C line and the status of each (one page per C file under [quirks/](quirks/));
it is not claimed to be complete. The rows below are the checklist of what this project still has to do about the limits and overflows.

| What | C files | Status |
| --- | --- | --- |
| 128 intercepts | `p_local.h:154`, `p_maputl.c:562` | partly done (M3h6): the tic that would write the 129th is refused (a declared fidelity gap) |
| 8 special lines crossed in one move | `p_map.c:67` | partly done (M3h8): the ninth is refused |
| A long player slide that jumps a wall corner | `p_map.c:695` (`P_SlideMove`) | partly done (M3h5): refused |
| A Baron fireball that passes through a thin wall | `p_map.c:191-195` | partly done (M4b): refused ([COMPATIBILITY](COMPATIBILITY.md#the-baron-fireball-wall-tunnel-wire-24)) |
| 128 visplanes, 20,480 openings, 32 solid segments | `r_plane.c:52`, `r_plane.c:59`, `r_bsp.c:88` | partly done (M5a): refused with a named witness |
| 256 drawsegs and 128 vissprites, dropped silently | `r_defs.h:55`, `r_things.h:31` | done (M5a) |
| Tables that stop the original when full: 30 lifts, 30 ceilings, 16 buttons | `p_spec.h:244`, `p_spec.h:306`, `p_spec.h:518` | partly done (M3h8, M7a wire 30): wires 19 to 29 refuse more than 30 lifts or 16 switch lines at load; wire 30 stops at the tic that needs a 31st plat or a 17th button, and follows the 31st ceiling's silent drop (Q-p_ceilng-251) |

### Zone-dependent behaviour

The memory zone (`z_zone.c`) is not ported (owner's ruling, 2026-11-21). Behaviour of the original that depends on
it is handled case by case and listed here, each case with its own decision and evidence. So far COMPATIBILITY
records these two, both refused by Rust instead of modelled: a blocked stair step and a blocked
`raiseToNearestAndChange` plat, where the genuine C runner reads zero-filled zone memory
([runtime witnesses](COMPATIBILITY.md#runtime-witnesses)). No other case is recorded yet; none is invented here.

## Ideas under consideration

These are ideas, not commitments. None is scheduled except the fold below, which is under way, and each would need its own
investigation, owner decision and evidence before it became a milestone. The exception is
anything the original does (original demo playback, the full original game and Doom II): by the
owner's standing rule of 2026-11-21 it is not optional (apart from the items he declined by ruling that day), only its milestone is still open (see the
[vanilla completeness checklist](#vanilla-completeness-checklist)). They are listed
here so that the README can summarize them in one place; the README's "Where it's (maybe)
going" list changes only with the owner's approval. They fall into three tracks.

**Which kind of Doom?** (This list lived in the README until 2026-11-22.) There are four
broad ways classic Doom is played today, and the tracks below map onto them: **vanilla**
(the original 1993 game's behavior, limits and quirks: what this project builds) is what
the per-milestone policies implement and what Track 1 keeps exact; **limit-removing** (the
same game with the original's hard limits on map size lifted) is Track 1's separate
profile; **Boom, MBF21 and ID24**
(the successive extensions of the original map format that most new community maps
target, ID24 being id Software's 2024 extension) is a possible later profile under Track
3, not a promise; and **advanced, ZDoom-style** engines are what Track 3 would build its
own way rather than copy. Every kind is a separate opt-in mode, so vanilla never changes.

### Track 1: Faithful

Vanilla behavior stays exact forever; everything here either proves it or builds on it.

- **Original demo playback.** Play back recorded vanilla demos (`.lmp` files, the
  original game's recordings of player input) without desyncing. A demo replays only if
  every tic matches, so it is the strongest end-to-end proof of exactness. It builds on
  the M4 demo-compatibility direction under [Later](#later), with DOS and Linux claims
  kept separate. Playing back the original's demos is original behaviour, so not optional.
- **Porting whole systems at once.** Port complete systems in one step (all monsters, all
  line types, all weapons) and check them by running real maps and demos against the
  original C. The detailed per-mechanic C evidence would be kept for the tricky quirks
  rather than written for every behavior.
- **One complete vanilla profile, plus a limit-removing profile.** Fold the
  per-milestone policies into one complete vanilla profile: **under way since 2026-12-19**
  ([the steps](#the-fold-into-one-vanilla-profile)). A separate limit-removing
  profile would lift the original's hard limits (visplanes, intercepts, things and the
  like) without otherwise changing gameplay; it is not part of the fold's first steps.
  The per-milestone policies stay reproducible at the tag `wires-1-33`, and on master until the fold removes them.
  The fold's fifth step is when existing code is renamed and re-commented to the [comments and names rule](../AGENTS.md#comments-and-names).
- **An optional "fixed" mode.** A separate opt-in mode, off unless chosen, would correct known
  original bugs. The [quirk register](QUIRKS.md) and the fidelity gaps and quirks documented in
  [compatibility](COMPATIBILITY.md) become its to-do list, much like the compatibility levels of
  other source ports. The README summarizes this idea under Track 1 of "Where it's (maybe) going".
- **The full original game and Doom II.** After Episode 1, the remaining episodes and then
  Doom II, each with the same source-first evidence and exactness. Not optional: they are what
  the original does; no milestone is named for them yet.

### Track 2: Presentation

How it looks and feels. None of this can change gameplay, because the renderer only
reads game state, which the architecture already requires.

- **A 1:1 vanilla-faithful software renderer first**, so the game looks exactly like the
  original Linux DOOM 1.10 renderer, the same source reference the simulation follows. DOS
  presentation claims would need their own reference.
- **Then a modern renderer.** The simulation still runs at 35 tics per second while the
  renderer interpolates between tics, giving smooth high frame rates on any display, plus
  sector-based dynamic lighting. Other ports already flood-fill exactly which sectors a
  light touches, then shade every pixel in them anyway; this idea stops at the sector
  step, changing each touched sector's light, which costs almost nothing.
- **VR.** A headset handles looking around while the mouse turns and aims. This suits
  Doom, whose original has no vertical aiming, so head movement need not change gameplay.
- **A fully offline engine.** Play your own copy of Doom with your own game files, with
  no internet connection, account, launcher or login ever required. (In 2019 the official
  console and mobile re-releases briefly required an online account login to play; it was
  reversed within days after player backlash.)

### Track 3: Beyond vanilla

A new engine built on the verified core, in separate opt-in modes so that vanilla is
never affected. This is the reason for the painstaking verification: an exact Doom core
that wild new things can be built on without losing what makes Doom feel like Doom.

- **Boom, MBF21 and ID24 map features** (new door, lift and scrolling-floor types, deep
  water and the rest of those map-format extensions) as a possible later profile, not a
  promise; the owner decides whether and when.
- **ZDoom-style features done cleanly**, without decades-old code underneath, going the
  project's own way rather than copying ZDoom.
- **Simulation features the original never had**, such as fluid simulation (water, blood
  and nukage that flow) and very large monster crowds.
- **A scripting layer** for new game logic, and **other platforms** such as mobile.
- **A live editor with rewind.** Change anything while the game runs (move a monster, edit
  a sector, alter a rule), then rewind and replay from any moment. Because the simulation
  is deterministic with a small, fully canonical state, a rewind is a restore plus a replay
  of recorded commands.
- **"Why did that happen?"** Click a monster and see the exact decisions and random rolls
  behind what it did: which sound woke it, which state it chose, which draw of the random
  stream set its damage. The canonical state and event streams already record much of this.
- **TAS tools that are vanilla-legal by construction.** Build a run frame by frame here, with
  every input restricted to what the original game accepts, so the result plays back on the
  original executable as a demo.
- **Map and demo checks.** Report exactly which line, sector or thing breaks a vanilla limit,
  and which recorded demos a map change would desync, by replaying them before and after.
- **Headless bot playthroughs.** Thousands of automated runs of a map, aggregated into
  encounter heatmaps (where players die, which fights are decisive, which areas go unseen).
- **Edits as replayable operations, with bisect.** Record each edit as an operation applied
  to a timeline, so a set of edits can be replayed, reordered and bisected to find the one
  that broke a demo or a run.
- **A divergence view.** Compare a modded timeline against verified vanilla and show the
  first tic and the first state that differ, and why.

Edits made through any of these tools always live in a mod layer or a branched timeline,
never in vanilla: the verified vanilla core stays unchanged and every branch can be
compared with it. On prior art, deterministic rewind editors already exist inside
proprietary engines; what is proposed here is an open-source one built on a Doom core whose
vanilla behavior is verified against the original.
