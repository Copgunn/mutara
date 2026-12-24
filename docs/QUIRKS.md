# Quirks of the original

> **Machine-Maintained, Human-Directed Project**
>
> This project is developed and maintained primarily by AI coding agents under
> human direction and oversight. Agents implement code, write tests, maintain
> documentation, and assist with development workflows.
>
> Changes are subject to automated validation and human-defined review
> requirements. AI-generated code can contain mistakes, and passing tests does
> not guarantee correctness. This project is not affiliated with id Software or
> Bethesda.
>
> This register was assembled by agents from a machine sweep of the repository,
> revised after an independent agent review and the owner's rulings, and has
> not been read line by line by a person.

This page is the index of the register of quirks of id Software's linuxdoom-1.10
(the behavioural authority of this repository, commit
`a77dfb96cb91780ca334d0d4cfd86957558007e0`) that a careful reader would call a
bug, an accident or a surprise, and the authoritative home of that list. It holds the quirks found
by the 2026-11-21 sweep described below; it is not claimed to be complete. One row is one quirk: the quirk in a plain sentence, the C file and line
that causes it, what a player sees or hears, its status in this project, and
whether a small change to the C would remove it. **Nothing here fixes anything.**
The register records the original; it does not change what any note, record,
comment, test or tool says.

The rows are split by C file into pages under [quirks/](quirks/): this page carries
the totals, the status table and a link per file. It is not the home of support
status. What the Rust engine supports, refuses or declares stays in
[COMPATIBILITY](COMPATIBILITY.md); a row's status column quotes or cites COMPATIBILITY, or
the investigation note or evidence record that COMPATIBILITY rests on, and is a
summary, not a second authority. If a row and COMPATIBILITY disagree about
support, COMPATIBILITY is right and the row is stale. Milestone planning is in
[ROADMAP](ROADMAP.md); the roadmap's
[limits, overflows and quirks checklist](ROADMAP.md#limits-overflows-and-quirks)
links here.

**Keeping it current.** A pull request that finds or reproduces a quirk of the
original updates its row in the register (this index and the pages under
`docs/quirks/`) in the same pull request, and adds the row if there is none
(standing rule in [AGENTS](../AGENTS.md)).

## Totals

Updated on 2026-12-22 (America/Los_Angeles; fold step 2 added three rows; certificate audit 1 added one row, M6b phase 1 ten, M6b phase 2 seven, M7a phase 1 forty-four, wire 30 seven, wire 31 ten and wire 32 eight, below; the Episode 2 session pull request added no row and changed three statuses).

- **Rows: 598**, of which 589 are on the 54 C-file pages and 9 are on the [64-bit build only](quirks/64-bit-only.md) page.
- How the number came about: the sweep wrote 890 raw entries; the merge made 443 rows; the first assembly (commit 2c2ee84) joined 23 pairs into 420 rows; the revision after the independent review and the owner's rulings joined 10 more (listed below), split 10 of the 11 mixed-status rows into 23 rows by status (one row per status; the 11th, Q-p_setup-536, became a row of the 64-bit page), moved 3 rows to the 64-bit page and added 6 rows there: 420 - 10 + 13 + 6 = 429. The later 2026-11-22 splits and additions raised it to 474, the M6a pull request to 486, M6a part 2 to 489 and then, by splitting seven rows by status, to 496, and wire 27 to 500 (below).
- Added on 2026-11-22 (America/Los_Angeles) at the owner's ruling: one row, Q-g_game-779 (the stale `attacker` pointer across a level exit; status not reproduced (declared)), one more row on the C-file pages (included in the counts here).
- Added on 2026-11-22 (America/Los_Angeles) by the M6a pull request (#65, the "U8" quirk list of the playable level chain): 11 new rows on the C-file pages (Q-g_game-611, Q-g_game-779-2, Q-g_game-1033, Q-g_game-1039, Q-wi_stuff-749, Q-wi_stuff-1338, Q-wi_stuff-1413, Q-p_pspr-145, Q-s_sound-209, Q-p_user-227 and Q-f_finale-207, which opens the f_finale.c page) and one row split by status (Q-g_game-472, below): 12 more rows, 474 + 12 = 486. Four existing rows changed status because the session now runs what they describe: Q-wi_stuff-588, Q-wi_stuff-1482 and Q-g_game-660 (from not yet ported to reproduced) and, by the split, Q-g_game-472 (reproduced in the session, still refused in the single-level configurations). The carried status-bar face of the session (U8's extra item 13) is already covered by Q-st_stuff-384a and Q-st_stuff-384b, whose statuses were not re-examined here. The twelve U8 quirks, each with its status, are listed in [COMPATIBILITY](COMPATIBILITY.md#episode-1-as-one-session-m6a).
- Added on 2026-11-23 (America/Los_Angeles) by M6a part 2 (step 2, the pure Episode 1 finale drawer, which no configuration reaches yet): three rows on the f_finale.c page (Q-f_finale-314, Q-f_finale-321 and Q-f_finale-714), each not yet ported: 486 + 3 = 489.
- Updated on 2026-11-23 (America/Los_Angeles) by M6a part 2 (steps 3 and 4, the display): Q-f_finale-314, Q-f_finale-321, Q-f_finale-714 and Q-f_wipe-210 now name the finale-and-melt session display configuration that reaches the finale drawer and the melt step; no row is added and no status changes, since the session does not use that configuration yet.
- Updated on 2026-11-23 (America/Los_Angeles) by M6a part 2 (steps 3 and 4, the sound): Q-d_main-331-2 now names the finale-and-melt sound configuration, which mixes nothing during melt steps; no row is added and no status changes, since the session does not use that configuration yet.
- Updated on 2026-11-24 (America/Los_Angeles) by M6a part 2 (the part 2 golden set, ruling V9): Q-f_finale-321's evidence now names the full-crawl items FULLREG and FULLRET (a narrow font that fits every line, so the whole text is drawn) beside the edge-break items, and the computed break point of the M5b font; no row is added and no status changes.
- Updated on 2026-11-24 (America/Los_Angeles) by M6a part 2 (steps 3 and 4, the session): Q-f_finale-207, Q-f_finale-314, Q-f_finale-321, Q-f_finale-714, Q-g_game-1033, Q-f_wipe-210, Q-d_main-331 and Q-d_main-331-2 now name the finale-and-melt session configuration (`Session::new_finale_and_melt`), which reaches the finale and every melt and is compared with the genuine goldens; no row is added and no status changes, since the app and `doom-play` do not use that configuration yet.
- Updated on 2026-11-24 (America/Los_Angeles) by M6a part 2 (step 4, the app; pull request #80, not merged, the owner's hand test pending): `doom-play` now plays the finale-and-melt configuration, which reaches the finale and every melt, while part 1's configuration stays in the libraries with its refusals, so seven rows are split by status (below): Q-f_finale-207 and Q-g_game-1033 (reproduced; refused in part 1's configuration), Q-f_finale-321, Q-f_wipe-210 and Q-d_main-331-2 (reproduced; not yet ported or not reproduced (declared) there), and Q-f_finale-314 and Q-f_finale-714 (refused; not yet ported there): 489 + 7 = 496. Q-d_main-331 keeps its status, not reproduced (declared), and now says what the played configuration does.
- Added on 2026-11-24 (America/Los_Angeles) by wire 27 (PR #82): 4 new rows on the C-file pages, all counted above: Q-p_maputl-240a and Q-p_maputl-240b (one quirk split by status), Q-p_maputl-846c (the block-walk overshoot; the one row whose status is "not determined") and Q-m_fixed-62-4 (FixedDiv's `abs(INT_MIN)`, the row that Q-p_sight-125 pointed to as `fixeddiv-abs-intmin`); Q-p_sight-117, Q-p_sight-125, Q-m_fixed-62 and Q-m_fixed-69 were corrected. With M6a part 2's rows: 496 + 4 = 500.
- Added on 2026-11-25 (America/Los_Angeles) by the M6a part 2 follow-up (the victory-tic display stop): Q-f_finale-274a (refused) and Q-f_finale-274b (not yet ported), one quirk split by status: 500 + 2 = 502.
- Added on 2026-11-25 (America/Los_Angeles) by wire 28 (PR #86): 4 new rows on the C-file pages, all counted above: Q-p_inter-799 (the skill 0 halving and the blow of 1 that stays a hit; reproduced), Q-p_mobj-777 (things spawn with no position check; reproduced for monsters under wire 28), Q-g_game-828 (the starting bullets are not doubled; reproduced) and Q-p_enemy-1909 (`A_BrainSpit`'s easy-skill test, Doom II only; not yet ported): 502 + 4 = 506. Updated, no row added: Q-p_inter-838 (the bite takes the cap under wire 28; wires 23 to 27 skipped it), Q-p_inter-894, Q-p_mobj-152, Q-p_pspr-255 and Q-p_map-189, whose status changes from not yet ported to refused (the monster escape witness): reproduced 288 + 3 = 291, refused 97 + 1 = 98, not yet ported 49 - 1 + 1 = 49, 493 + 4 = 497.
- Added on 2026-11-26 (America/Los_Angeles) by certificate audit 1 (PR #87): 1 new row on a C-file page, counted above: Q-p_maputl-868 (the `int` sums of `P_PathTraverse`'s intercept steps; not determined): 506 + 1 = 507. Updated, no row added: Q-p_maputl-846c (the block-walk overshoot, now compared with the genuine engine; its status changes from not determined to reproduced, so "reproduced" is 292 and "not determined" stays 1) and Q-p_inter-838 (the cap checked per damage path on wires 23 to 28).
- Added on 2026-11-26 (America/Los_Angeles) by M6b phase 1 (draft PR #88; an investigation and the genuine-engine items, nothing built in Rust): 10 new rows on C-file pages, all counted above and all `not yet ported`: Q-p_mobj-370, Q-p_mobj-398, Q-p_mobj-400 (a separate row from Q-p_mobj-794a and 794b because its status differs), Q-p_mobj-459 and Q-p_mobj-467 (the corpse respawn), Q-g_game-494 (a level load clears the pause without resuming the sound code), Q-g_game-704 (any byte with bit 7 and low bits 01 pauses), Q-g_game-1421-2 (the table edit across games), Q-wi_stuff-1480 (the pause command is a fire press in the intermission) and Q-p_user-227-2 (a special byte read raw by a dead player; read, not run): 507 + 10 = 517. Updated, no row added and no status word changed: Q-p_mobj-789 (item RESP4 shows 4 kills of 2), Q-wi_stuff-1338 (the percentage half is witnessed in the genuine engine; the "sucks" half is not) and Q-st_stuff-992 (item PAUSE; it also covers g_game.c:729-734, so no separate row). Status counts: not yet ported 49 + 10 = 59, 498 + 10 = 508. The per-file table's total cell said 493 where its lines summed to 498 (not corrected before); it now sums to 508.
- Added on 2026-11-26 (America/Los_Angeles) by M6b phase 2 step 4 (wire 29, the corpse respawn; draft PR #89): 2 new rows on C-file pages, Q-p_inter-680 (the corpse at rest; reproduced) and Q-p_mobj-408 (the pointers left naming a respawned corpse, read after the free; refused, items STALE and STALE2), and Q-p_mobj-479 split by status into Q-p_mobj-479a (refused) and Q-p_mobj-479b (reproduced for a map monster at wire 29): 517 + 3 = 520. Status changed from not yet ported to reproduced: Q-p_mobj-370, Q-p_mobj-398, Q-p_mobj-400, Q-p_mobj-459 and Q-p_mobj-467. Updated, no status changed: Q-p_user-200 (wire 29's pending read and freed-read refusal). Status counts: reproduced 292 + 5 + 2 = 299, refused 98 + 1 = 99, not yet ported 59 - 5 = 54, 508 + 3 = 511.
- Updated on 2026-11-27 (America/Los_Angeles) by M6b phase 2 step 6 (wire 29, the pause; draft PR #89): Q-st_stuff-992 split by status into Q-st_stuff-992a (the app's pause, not reproduced (declared)) and Q-st_stuff-992b (reproduced in the wire 29 session): 520 + 1 = 521. Status changed from not yet ported to reproduced: Q-g_game-704, Q-p_user-227-2 (now run in the genuine engine, item DEADSPEC) and Q-wi_stuff-1480. Updated, no status changed: Q-g_game-494, Q-g_game-672 (item TURBOP) and Q-wi_stuff-1338 (compared in the wire 29 session). Status counts: reproduced 299 + 4 = 303, not yet ported 54 - 3 = 51, 511 + 1 = 512.
- Added on 2026-11-27 (America/Los_Angeles) by M6b phase 2 step 7 (wire 29, the pause picture, `DDSP` 5 and `DSND` 4; draft PR #89): 1 new row, Q-p_setup-604 (a carried player's first view from viewz 1, seen only when a load tic is paused; reproduced), and Q-s_sound-497 split by status into Q-s_sound-497a (reproduced in the wire 29 session) and Q-s_sound-497b (the app's pause, not reproduced (declared)): 521 + 2 = 523. Status counts: reproduced 303 + 2 = 305, 512 + 2 = 514.
- Updated on 2026-11-27 (America/Los_Angeles) by M6b phase 2 step 10 (wire 29, the block-walk overshoot wrap, ruling N9 (a); draft PR #89): Q-p_maputl-868 split by status into Q-p_maputl-868a (reproduced at wire 29, the wrapping sum; owner ruling D44 (b)) and Q-p_maputl-868b (not determined, the older wires): 523 + 1 = 524. Updated, no status changed: Q-p_maputl-240a and Q-p_maputl-846c (WRAP compared under wire 29). Status counts: reproduced 305 + 1 = 306, 514 + 1 = 515.
- Added on 2026-11-27 (America/Los_Angeles) by M6b phase 2 step 11 (wire 29, the documents; draft PR #89): 1 new row, Q-g_game-1220 (the loaded save and the level-warp cheat as routes into `G_InitNew`'s table edit; not yet ported, read not run), and Q-g_game-1559 split by status into Q-g_game-1559a (header bytes 5 and 6 hold `M_CheckParm`'s argument number; reproduced by the wire 29 demo reader) and Q-g_game-1559b (`nomonsters`, and bytes 5 and 6 before wire 29; refused): 524 + 2 = 526. Status changed from not yet ported to reproduced: Q-g_game-1421b (the fast table as a function of the options, ruling N4 (a)). Q-g_game-1421-2 now names the ruling. Recounted by script: reproduced 306 + 2 = 308, 515 + 2 = 517; refused 99, not yet ported 51.
- Updated on 2026-11-27 (America/Los_Angeles) by the M6b phase 2 review fixes (findings R1 to R3 of the independent review; draft PR #89), no row added and no status changed (recounted: 517 C-file rows, statuses as above): Q-p_mobj-408 (a barrel's explosion and a missile's contact read a respawned corpse only for a victim or a touched thing; items BARRELP, BARRELF, BARRELN, MISS0, MISSP and MISSF), Q-p_setup-604 (item DEADEXIT, a reborn after a dead player's exit, drawn from viewz 0) and Q-p_maputl-868a (step 10c's STEPREAD, an overflowed step sum read again).
- Added on 2026-11-29 (America/Los_Angeles) by M7a phase 1 (the Episode 2 investigation, [M7A](M7A_REFERENCE_INVESTIGATION.md); nothing built in Rust): 44 new rows on 18 C-file pages, counted above. 41 are `not yet ported`: the Lost Soul's charge and removal (Q-p_map-275, Q-p_map-284, Q-p_mobj-150-3, Q-p_mobj-189, Q-p_mobj-291, Q-p_inter-793, Q-info-736), floating (Q-p_mobj-204, Q-p_mobj-273, Q-p_mobj-428-2, Q-p_enemy-183, Q-p_enemy-298, Q-p_telept-106), the Cyberdemon wider than `MAXRADIUS` (Q-p_map-420), the pickups and decorations (Q-p_inter-421b, Q-p_inter-499, Q-p_pspr-169, Q-p_spec-1056, Q-info-736-2, Q-p_map-550), the line specials (Q-p_map-1113b, Q-p_map-1298-2, Q-p_map-1307-2, Q-p_floor-139, Q-p_floor-295, Q-p_floor-368, Q-p_floor-374, Q-p_floor-385, Q-p_floor-411, Q-p_floor-422, Q-p_plats-197, Q-p_plats-284, Q-p_ceilng-154, Q-p_ceilng-190, Q-p_doors-177, Q-p_lights-249) and the episode (Q-g_game-458, the retail sky; Q-g_game-1119, Q-d_main-998, Q-wi_stuff-568, Q-st_stuff-615); 22 of the 41 were run in the genuine engine on synthetic items, as each row says. Q-p_floor-411 (special 37's search bound) and Q-p_mobj-273 (the float rule uses the floater's own height) were found by the phase's independent review. One is `reproduced`, Q-p_inter-421a (a held key card picked up again, wire 23); two are `refused`: Q-wi_stuff-469 (the one-element splat array, refused by the intermission drawer) and Q-p_switch-189 (the 16 button slots, kept unreachable by the `MoverCount` load rule, which Episode 2's E2M5 fails). Q-p_map-1113 is split by status into Q-p_map-1113a (reproduced) and Q-p_map-1113b (not yet ported: the -1 line). Edited, no status changed: Q-p_inter-680 (the Lost Soul is removed at death), Q-p_doors-416 (the ceiling alias, run), Q-p_floor-242b (also reached through Q-p_floor-411), Q-wi_stuff-588 (Episode 2's animations make no draws), Q-p_switch-113c (the census and the retail switch, run). The g_game.c page's heading said 46 rows where its table held 48; it now says 50. Status counts: reproduced 308 + 1 = 309, refused 99 + 2 = 101, not yet ported 51 + 41 = 92, 517 + 44 = 561.
- Added on 2026-12-01 (America/Los_Angeles) by wire 30 (draft PR #98; Episode 2's line specials and movers, built in Rust and compared with the genuine engine on synthetic items): 7 new rows on C-file pages, all counted above: Q-p_floor-374b (the signed overflow of a floor 30 above 0; refused), Q-p_floor-383a and Q-p_floor-383b (special 30 reads the bottom textures that a pressed switch changes, ruling D2: followed when the pair's heights are equal, refused otherwise), Q-p_floor-411b (special 37's search reading past `P_GroupLines`' buffer; refused), Q-p_doors-416b (a door use on a crusher writes -1 or 1 into its speed; reproduced), Q-p_spec-503c (a monster, barrel or crush blood crossing a W1 10 lowers the lift; reproduced) and Q-p_setup-375 (the inert linedef flag bits 9 to 15; reproduced): 570 + 7 = 577, and 561 + 7 = 568 on the C-file pages. Moved from `not yet ported` to `reproduced` (18 rows, counting the new ones as not moved): Q-p_ceilng-154, Q-p_ceilng-190, Q-p_ceilng-251, Q-p_floor-139, Q-p_floor-295, Q-p_floor-368, Q-p_floor-374a, Q-p_floor-385, Q-p_floor-411a, Q-p_floor-422, Q-p_doors-177, Q-p_lights-249, Q-p_plats-284, Q-p_map-1113b, Q-p_map-1298-2, Q-p_map-1307, Q-p_map-1307-2 and Q-p_switch-113c; to `refused`: Q-p_floor-242b and Q-p_plats-197. Updated with no status change (a sentence each): Q-p_floor-73, Q-p_spec-543, Q-p_spec-966, Q-p_map-141, Q-p_plats-298, Q-p_switch-189, Q-p_switch-113a, Q-p_switch-224b and Q-p_switch-228. Q-p_map-1307-2's text is corrected from what the genuine engine does (only the blood of a crush that kills a player moves). The status words are recounted from the rows: reproduced 309 + 22 = 331, refused 101 + 5 = 106, not yet ported 92 - 20 = 72, the others unchanged, total 568.
- Added on 2026-12-02 (America/Los_Angeles) by wire 31 (draft PR #101; the Episode 2 things, built in Rust and compared with the genuine engine on synthetic items): 10 new rows on C-file pages, all counted above: Q-p_pspr-343 (the plasma rifle re-fires at once with fire held and drops the instant the last cell is gone), Q-p_pspr-582 (`A_FirePlasma`'s decrement has no test), Q-p_pspr-584 (the flash frame is a gameplay draw), Q-p_inter-140 (cells from 0 switch to the rifle from the fist or the pistol only), Q-p_inter-198 (a second rifle and `P_GiveAmmo`'s switch), Q-p_user-362 (the colour map starts one tic after the pickup), Q-p_map-85 (no telefrag of a solid hanging body), Q-p_map-554 (a hanging body on a rising floor pokes through the ceiling), Q-p_mobj-524 (a hanging body spawns through the floor of a low sector; all reproduced) and Q-g_game-458 split by status into Q-g_game-458a (reproduced in wire 31's frame comparisons) and Q-g_game-458b (the session; not yet ported): 568 + 10 = 578 on the C-file pages, 577 + 10 = 587 in all. Moved from `not yet ported` to `reproduced` (8 rows): Q-g_game-458a, Q-info-736-2, Q-p_inter-421b, Q-p_inter-499, Q-p_inter-806b (for invulnerability), Q-p_map-550, Q-r_plane-398b and Q-st_stuff-1010. Status counts: reproduced 331 + 8 + 9 = 348, not yet ported 72 - 8 + 1 = 65, the others unchanged. Updated with no status change (a sentence each): Q-p_pspr-169 (the plasma line of its function is reproduced; the BFG and super shotgun are not), Q-p_inter-281 (the skulls), Q-p_inter-820, Q-p_user-290, Q-p_user-258 (with its mirror case, item VISDIE), Q-p_plats-185 and Q-p_plats-197 (plats 20 and 22 refuse at the read of the never-written `low` under wire 31 and at the blocked step under wires 23 to 30, decision J14), Q-g_game-779-2 (Episode 2's carried level, items CARRY and CARRYR) and Q-st_stuff-1292. Not recorded as rows: berserk's strength even at full health (`P_GivePower` ignores `P_GiveBody`'s result, p_inter.c:319-323; read, no run), because no genuine item takes berserk at 100 health or more.
- Added on 2026-12-03 (America/Los_Angeles) by wire 32 step 4 (the Lost Soul, built in Rust and compared with the genuine engine on synthetic items): 1 new row, Q-p_map-1269-2 (a Lost Soul crushed while dying becomes permanent giblets and is never removed; reproduced): 578 + 1 = 579. Status changed from not yet ported to reproduced: Q-p_map-275, Q-p_map-284, Q-p_mobj-150-3, Q-p_mobj-189, Q-p_mobj-291, Q-p_inter-793 and Q-info-736.
- Added on 2026-12-15 (America/Los_Angeles) by wire 32 (the Lost Soul's slam fixes after the independent reads; draft PR #103): 3 new rows on C-file pages, all reproduced: Q-p_map-281 (the slam's epilogue acts on the global `tmthing`, which a woken victim's chase step makes the victim: SOULWAKE, SOULWCLP), Q-p_map-538 (a clip slam stores the heights of the last position check of any thing, a failed nested attempt's or the victim's: SOULCLIP, SOULNEST, SOULWCLP) and Q-p_spec-582 (a W1 10 a monster crosses inside another thing's move is spent for the rest of the tic: SOULNEST; the later reads Rust-only, decision Y16); and Q-info-736 split by status into Q-info-736a (the removal; reproduced) and Q-info-736b (the reads after the free; refused, with CHASEFRE at 168 added): 579 + 4 = 583 on the C-file pages, 588 + 4 = 592 in all. Updated with no status change: Q-p_mobj-150-3 (now run, SOULSPL, and its `splitstop` variant) and Q-p_maputl-529 (the relinked walk in `P_ChangeSector`: SOULNEST, the old block's things after the soul skipped; `iterkeep` caught). Status counts: reproduced 356 + 3 = 359, refused 106 + 1 = 107, the others unchanged.
- Added on 2026-12-15 (America/Los_Angeles) by wire 32 (the wake items; draft PR #103): 1 new row, Q-p_switch-212 (a line the player used or shot is spent at once, so a monster the player's shot wakes later in the same players phase finds no special on it; reproduced under wire 32 by Rust-only tests, read, not run, decision Y17; wires 30 and 31 keep it, a known gap): 583 + 1 = 584 on the C-file pages, 592 + 1 = 593 in all. Updated with no status change: Q-p_spec-582 now also covers a monster woken outside its own turn, by the player's shot or a rocket's blast, whose first chase step crosses the W1 10 (run: WAKEHIT and WAKEROCK equal the genuine engine under wire 32; wires 30 and 31 keep the line, a known gap in [compatibility](COMPATIBILITY.md#silent-divergence-in-wires-30-and-31-a-line-crossed-or-cleared-outside-a-monsters-own-turn)). Status counts, recounted from the rows: reproduced 359 + 1 = 360, the others unchanged.
- Added on 2026-12-15 (America/Los_Angeles) by wire 32 step 5 (the Cyberdemon; draft PR #103): 1 new row, Q-p_enemy-971 (`A_CyberAttack` tests only the pointer, so a volley's later rockets go at a target the first killed; reproduced: CYBVOLL equals the genuine engine and the planted `cybdead` is caught): 584 + 1 = 585 on the C-file pages, 593 + 1 = 594 in all. Status changed: Q-p_map-420 (`MAXRADIUS` smaller than the Cyberdemon's radius) from not yet ported to reproduced (CYBEDGE, CYBBOX and CYBSTOMP equal the genuine engine; the planted `maxrad` is caught). Updated with no status change: Q-info-736b names `A_CyberAttack`'s read of a freed target (CYBFREE at 170, `FaceTarget`). Status counts, recounted from the rows: reproduced 360 + 2 = 362, not yet ported 58 - 1 = 57, the others unchanged.
- Updated on 2026-12-15 (America/Los_Angeles) by wire 32 step 6 (`A_BossDeath` by episode; draft PR #103), no row added and no status changed: Q-p_enemy-1682 (the E2M8 form, items BOSSDEAD, BOSSSOON and BOSSLATE: a player killed in the boss's last tic stops the exit only when killed before the boss's turn), Q-p_enemy-1692 (the E2M8 form, item BOSSTWO) and Q-g_game-1033a (E2M8's exit in the simulation; its victory is the session's).
- Added on 2026-12-15 (America/Los_Angeles) by wire 32 step 7 (a berserk pack at full health; draft PR #103): 1 new row, Q-p_inter-321 (`P_GivePower` ignores `P_GiveBody`'s result, so berserk is taken at full health with no health and resets the strength counter; reproduced: BERFULL equals the genuine engine under policies 31 and 32, and the planted `bergive`, `berstr` and `berclamp` are caught): 585 + 1 = 586 on the C-file pages, 594 + 1 = 595 in all. This is the row wire 31's entry above left out for want of a genuine item. Status counts, recounted from the rows: reproduced 362 + 1 = 363, the others unchanged.
- Updated on 2026-12-15 (America/Los_Angeles) by wire 32 step 9 (the documents; draft PR #103), no row added: six rows from M7a phase 1 move from not yet ported to reproduced, the floating and the Cacodemon built at steps 2 and 3 and compared with the genuine engine: Q-p_enemy-183 (CACOHIGH), Q-p_enemy-298 (FLTSTEP), Q-p_mobj-204 (FLTPUSH), Q-p_mobj-273 (FLTLEDGE and FLTUP; the genuine targets are 56 high, so the run does not tell the two readings apart; see the correction below), Q-p_mobj-428-2 (CACOFLR, FLTKEEP) and Q-p_telept-106 (FLTTELE). Status counts: reproduced 363 + 6 = 369, not yet ported 57 - 6 = 51. Q-p_spec-1056 still says invulnerability is refused, which wire 31 made stale; it is not changed here (read, not run).
- Corrected on 2026-12-16 (America/Los_Angeles) by wire 32 step 9 (the documents; draft PR #103), no row added or removed and no count changed: Q-p_mobj-273's effect text said a Cacodemon fighting a Cyberdemon hovers near its knees "(run, FLTLEDGE)", but no item ran a target taller than the floater (every genuine target was 56 high). The effect is now read from the formula and the status says "by reading" inside the reproduced status, as the register's rows that were read and not run do; the 369 reproduced rows stay 369.
- Updated on 2026-12-17 (America/Los_Angeles) by the M7a session pull request (step 9, the real-map sessions; draft PR #104), no row added and no status changed: Q-p_maputl-544a now names a real-map witness in the genuine engine, a generated E2M1 recording on which the genuine engine crashes in `PIT_AddThingIntercepts` during the tic the episode session refuses with the intercept witness.
- Updated on 2026-12-17 (America/Los_Angeles) by the M7a session pull request (the Episode 2 session and `doom-play --episode 2`; draft PR #104; evidence in [M7A_SESSION](validation/M7A_SESSION.md)), no row added or removed (586 on the C-file pages). Status changed from not yet ported to reproduced: Q-wi_stuff-568 (the nine `ANIM_LEVEL` entries and the held entry 7; hack7 caught), Q-g_game-494 (the load clears the pause: PAUSE2) and Q-g_game-458b (the sky by mode in the session). Q-d_main-998 stays not yet ported; its text now says what `doom-play`'s own `--map` does with a value that has no map number. Updated, no status changed: Q-wi_stuff-469 (the session refuses the splat that does not fit), Q-wi_stuff-588 and Q-wi_stuff-1480 (Episode 2's animations and PAUSE2), Q-g_game-458a, Q-g_game-1033a (E2M8 to the finale) and Q-g_game-1039 (E2M9 back to E2M6), Q-f_finale-207a, Q-f_finale-314a, Q-f_finale-321a, Q-f_finale-714a (Episode 2's art, `VICTORY2` in both modes), Q-f_finale-274a and Q-f_finale-274b (also `SFLR6_1`), Q-p_switch-113a, Q-p_switch-113b, Q-p_switch-113c and Q-p_switch-224a (the launch line in retail), Q-p_enemy-1682 (the exit to the finale). Status counts, recounted from the rows: reproduced 369 + 3 = 372, not yet ported 51 - 3 = 48, not reproduced (declared) 57 unchanged.
- Added on 2026-12-22 (America/Los_Angeles) by fold step 2 (Episode 1 on the episode session; draft PR #111): one quirk in three rows by status, Q-g_game-617a (a demo's last tic is followed by the pending reborn or game action before the marker is read; reproduced in the episode session's `Session::end_demo`, which only the comparison harnesses run) and Q-g_game-617b (the session configurations before it end at the marker; not yet ported) and Q-g_game-617c (a load at the end that starts a sound; refused): 595 + 3 = 598, 586 + 3 = 589 on the C-file pages; reproduced 372 + 1 = 373, refused 107 + 1 = 108, not yet ported 48 + 1 = 49. Later the same day, with no row added and no status changed: Q-g_game-617a names the new genuine items (Episode 1's reborn, a secret exit from map 8, a reborn on an exit's tic, the load after an exit by a dead player, the load after the secret map's intermission) and Q-g_game-611 its end-of-demo items, ENDRBX1 and ENDRBS1.
- Corrected on 2026-11-25 (America/Los_Angeles) by the M6a part 2 closeout, with no row added or removed: the status table below said 287 reproduced and 50 not yet ported where the rows give 288 and 49. The row is Q-i_video-641a: commit `77a0b6b9` (2026-11-24) changed its status from not yet ported to reproduced (the fresh-segment case) and left the table as it was, and the follow-up's Q-f_finale-274b then raised the stale 49 to 50. The rows were right and the index wrong. The total under the per-file table said 491 where its lines sum to 493 (the follow-up's two f_finale.c rows had not been added to it). The nine rows that still called pull request #80 unmerged with the hand test pending now say it merged on 2026-11-25 after the hand test of 2026-11-24; no status changed.
- The separate lists: [recorded in only one place and in no note](quirks/only-one-place.md) (12 whole or partial rows and a list of readings); [not traced to a C line](quirks/not-traced.md) (none left); [dropped, and why](quirks/dropped.md) (54 entries); [where the documents disagree](quirks/disagreements.md) (76 entries, 7 marked policy claim); [the 64-bit build only](quirks/64-bit-only.md) (9 rows).

The 2026-11-22 follow-up split 24 more rows into 48 and classified 48 rows from the Rust code and existing tests. A separate refusal row records the historical endpoint policy for a stalled trace. A further audit split 19 remaining mixed-status rows into 38, distinguished the R4 flagged-column contract from a refusal, and settled the two 64-bit harness-exposure unknowns by reading the builders. The status counts below describe the current register.

### Status of the 589 rows on the C-file pages

Each row carries one status. The 64-bit page records whether the reference harness is affected.

| Status | Rows |
| --- | ---: |
| reproduced | 373 |
| refused | 108 |
| not yet ported | 49 |
| not reproduced (declared …) | 57 |
| comment only | 1 |
| not determined (the row says what is observed) | 1 |
| Total | 589 |

## Rows by C file

One page per C file (a header counts as its own file); each page carries its own table and its own Notes.

| C file | Rows |
| --- | --- |
| [d_main.c](quirks/d_main.c.md) | 13 |
| [d_net.c](quirks/d_net.c.md) | 5 |
| [doomdef.h](quirks/doomdef.h.md) | 1 |
| [f_finale.c](quirks/f_finale.c.md) | 10 |
| [f_wipe.c](quirks/f_wipe.c.md) | 4 |
| [g_game.c](quirks/g_game.c.md) | 54 |
| [hu_lib.c](quirks/hu_lib.c.md) | 3 |
| [hu_stuff.c](quirks/hu_stuff.c.md) | 7 |
| [i_sound.c](quirks/i_sound.c.md) | 21 |
| [i_system.c](quirks/i_system.c.md) | 2 |
| [i_video.c](quirks/i_video.c.md) | 13 |
| [info.c](quirks/info.c.md) | 4 |
| [m_bbox.c](quirks/m_bbox.c.md) | 1 |
| [m_fixed.c](quirks/m_fixed.c.md) | 3 |
| [m_menu.c](quirks/m_menu.c.md) | 3 |
| [m_misc.c](quirks/m_misc.c.md) | 3 |
| [p_ceilng.c](quirks/p_ceilng.c.md) | 3 |
| [p_doors.c](quirks/p_doors.c.md) | 8 |
| [p_enemy.c](quirks/p_enemy.c.md) | 32 |
| [p_floor.c](quirks/p_floor.c.md) | 24 |
| [p_inter.c](quirks/p_inter.c.md) | 35 |
| [p_lights.c](quirks/p_lights.c.md) | 3 |
| [p_map.c](quirks/p_map.c.md) | 53 |
| [p_maputl.c](quirks/p_maputl.c.md) | 24 |
| [p_mobj.c](quirks/p_mobj.c.md) | 52 |
| [p_plats.c](quirks/p_plats.c.md) | 6 |
| [p_pspr.c](quirks/p_pspr.c.md) | 14 |
| [p_saveg.c](quirks/p_saveg.c.md) | 4 |
| [p_setup.c](quirks/p_setup.c.md) | 10 |
| [p_sight.c](quirks/p_sight.c.md) | 7 |
| [p_spec.c](quirks/p_spec.c.md) | 26 |
| [p_switch.c](quirks/p_switch.c.md) | 10 |
| [p_telept.c](quirks/p_telept.c.md) | 4 |
| [p_tick.c](quirks/p_tick.c.md) | 1 |
| [p_user.c](quirks/p_user.c.md) | 10 |
| [r_bsp.c](quirks/r_bsp.c.md) | 1 |
| [r_data.c](quirks/r_data.c.md) | 12 |
| [r_defs.h](quirks/r_defs.h.md) | 1 |
| [r_draw.c](quirks/r_draw.c.md) | 9 |
| [r_main.c](quirks/r_main.c.md) | 5 |
| [r_plane.c](quirks/r_plane.c.md) | 5 |
| [r_segs.c](quirks/r_segs.c.md) | 9 |
| [r_sky.c](quirks/r_sky.c.md) | 1 |
| [r_things.c](quirks/r_things.c.md) | 4 |
| [s_sound.c](quirks/s_sound.c.md) | 23 |
| [sndserv/wadread.c](quirks/sndserv-wadread.c.md) | 2 |
| [sounds.h](quirks/sounds.h.md) | 1 |
| [st_lib.c](quirks/st_lib.c.md) | 4 |
| [st_stuff.c](quirks/st_stuff.c.md) | 19 |
| [st_stuff.h](quirks/st_stuff.h.md) | 1 |
| [tables.c](quirks/tables.c.md) | 4 |
| [v_video.c](quirks/v_video.c.md) | 5 |
| [w_wad.c](quirks/w_wad.c.md) | 2 |
| [wi_stuff.c](quirks/wi_stuff.c.md) | 8 |

| **Total** | **589** |

No page: p_local.h (its two rows were joined into rows of p_map.c and p_maputl.c; see the lists below).

Other pages: [recorded in only one place](quirks/only-one-place.md), [not traced to a C line](quirks/not-traced.md), [dropped, and why](quirks/dropped.md), [where the documents disagree](quirks/disagreements.md) and [the 64-bit build only](quirks/64-bit-only.md).

### Finding a row from its id

An id is `Q-<file>-<line>`: the file name with `.` written `_` (`p_map` for p_map.c, `p_local_h` for p_local.h, `wadread` for sndserv/wadread.c) and the first C line it concerns; a second row on the same line takes `-2`, and the rows of a quirk with several statuses take a letter, `a`, `b`, `c`. The row is on the page of that C file, at `quirks/<file>.md#<id>`, for example `quirks/p_map.c.md#Q-p_map-189` (an id anchor, written as text here because the link checker resolves only heading anchors). Every id of the first assembly still resolves as an anchor; the ids that moved are listed here:

- **joined** rows keep the absorbed id as an extra anchor on the surviving row;
- **split** rows keep the original id as an anchor on the first of the new rows (`a`);
- **moved** rows (the 64-bit faults) are on the [64-bit page](quirks/64-bit-only.md) under the same id.

Later pull requests should cite ids as text, not as links to an id anchor.

#### Ids joined into another row (10)

| Absorbed id | Now an anchor on | Page |
| --- | --- | --- |
| Q-i_sound-213 | Q-s_sound-364 | [s_sound.c.md](quirks/s_sound.c.md) |
| Q-m_fixed-62-2 | Q-p_sight-125 | [p_sight.c.md](quirks/p_sight.c.md) |
| Q-m_fixed-62-3 | Q-r_main-412 | [r_main.c.md](quirks/r_main.c.md) |
| Q-p_inter-675 | Q-p_inter-705 | [p_inter.c.md](quirks/p_inter.c.md) |
| Q-p_inter-914 | Q-p_maputl-529 | [p_maputl.c.md](quirks/p_maputl.c.md) |
| Q-p_local_h-154 | Q-p_maputl-544 | [p_maputl.c.md](quirks/p_maputl.c.md) |
| Q-p_local_h-51 | Q-p_map-1221 | [p_map.c.md](quirks/p_map.c.md) |
| Q-p_mobj-152-2 | Q-p_map-191c | [p_map.c.md](quirks/p_map.c.md) |
| Q-p_mobj-152-3 | Q-p_map-191a | [p_map.c.md](quirks/p_map.c.md) |
| Q-p_mobj-819-2 | Q-p_enemy-795 | [p_enemy.c.md](quirks/p_enemy.c.md) |

#### Ids split by status (10 rows into 23)

| Original id | Now the rows |
| --- | --- |
| Q-p_map-191 | Q-p_map-191a, Q-p_map-191b, Q-p_map-191c |
| Q-g_game-1589 | Q-g_game-1589a, Q-g_game-1589b |
| Q-p_floor-242 | Q-p_floor-242a, Q-p_floor-242b |
| Q-p_inter-806 | Q-p_inter-806a, Q-p_inter-806b |
| Q-p_inter-902 | Q-p_inter-902a, Q-p_inter-902b |
| Q-p_switch-113 | Q-p_switch-113a, Q-p_switch-113b, Q-p_switch-113c |
| Q-r_draw-528 | Q-r_draw-528a, Q-r_draw-528b |
| Q-s_sound-330 | Q-s_sound-330a, Q-s_sound-330b, Q-s_sound-330c |
| Q-s_sound-367 | Q-s_sound-367a, Q-s_sound-367b |
| Q-v_video-171 | Q-v_video-171a, Q-v_video-171b |

#### More ids split by status on 2026-11-22 (24 rows into 48)

| Original id | Now the rows |
| --- | --- |
| Q-f_wipe-159 | Q-f_wipe-159a, Q-f_wipe-159b |
| Q-g_game-579 | Q-g_game-579a, Q-g_game-579b |
| Q-g_game-1421 | Q-g_game-1421a, Q-g_game-1421b |
| Q-g_game-1508 | Q-g_game-1508a, Q-g_game-1508b |
| Q-i_video-641 | Q-i_video-641a, Q-i_video-641b |
| Q-m_menu-1131 | Q-m_menu-1131a, Q-m_menu-1131b |
| Q-p_floor-169 | Q-p_floor-169a, Q-p_floor-169b |
| Q-p_inter-476 | Q-p_inter-476a, Q-p_inter-476b |
| Q-p_map-240 | Q-p_map-240a, Q-p_map-240b |
| Q-p_map-1290 | Q-p_map-1290a, Q-p_map-1290b |
| Q-p_maputl-472 | Q-p_maputl-472a, Q-p_maputl-472b |
| Q-p_maputl-846 | Q-p_maputl-846a, Q-p_maputl-846b |
| Q-p_mobj-150-2 | Q-p_mobj-150-2a, Q-p_mobj-150-2b |
| Q-p_mobj-672 | Q-p_mobj-672a, Q-p_mobj-672b |
| Q-p_mobj-794 | Q-p_mobj-794a, Q-p_mobj-794b |
| Q-p_pspr-542 | Q-p_pspr-542a, Q-p_pspr-542b |
| Q-p_spec-503 | Q-p_spec-503a, Q-p_spec-503b |
| Q-p_spec-658 | Q-p_spec-658a, Q-p_spec-658b |
| Q-p_switch-224 | Q-p_switch-224a, Q-p_switch-224b |
| Q-r_data-685 | Q-r_data-685a, Q-r_data-685b |
| Q-r_main-484 | Q-r_main-484a, Q-r_main-484b |
| Q-r_plane-398 | Q-r_plane-398a, Q-r_plane-398b |
| Q-s_sound-364 | Q-s_sound-364a, Q-s_sound-364b |
| Q-tables-59 | Q-tables-59a, Q-tables-59b |

The corner follow-up also split Q-p_maputl-871 into Q-p_maputl-871a and Q-p_maputl-871b.

#### Further status audit on 2026-11-22 (19 rows into 38)

| Original id | Now the rows |
| --- | --- |
| Q-g_game-186 | Q-g_game-186a, Q-g_game-186b |
| Q-g_game-409 | Q-g_game-409a, Q-g_game-409b |
| Q-g_game-1512 | Q-g_game-1512a, Q-g_game-1512b |
| Q-hu_stuff-518 | Q-hu_stuff-518a, Q-hu_stuff-518b |
| Q-m_misc-282-2 | Q-m_misc-282-2a, Q-m_misc-282-2b |
| Q-p_map-81 | Q-p_map-81a, Q-p_map-81b |
| Q-p_map-1298 | Q-p_map-1298a, Q-p_map-1298b |
| Q-p_maputl-544 | Q-p_maputl-544a, Q-p_maputl-544b |
| Q-p_maputl-866 | Q-p_maputl-866a, Q-p_maputl-866b |
| Q-p_enemy-1994 | Q-p_enemy-1994a, Q-p_enemy-1994b |
| Q-p_inter-808 | Q-p_inter-808a, Q-p_inter-808b |
| Q-p_setup-336 | Q-p_setup-336a, Q-p_setup-336b |
| Q-p_spec-988 | Q-p_spec-988a, Q-p_spec-988b |
| Q-p_spec-1040 | Q-p_spec-1040a, Q-p_spec-1040b |
| Q-r_data-351 | Q-r_data-351a, Q-r_data-351b |
| Q-r_data-394 | Q-r_data-394a, Q-r_data-394b |
| Q-r_draw-142 | Q-r_draw-142a, Q-r_draw-142b |
| Q-st_stuff-384 | Q-st_stuff-384a, Q-st_stuff-384b |
| Q-w_wad-370 | Q-w_wad-370a, Q-w_wad-370b |

#### Id split by status by the M6a pull request on 2026-11-22 (1 row into 2)

| Original id | Now the rows |
| --- | --- |
| Q-g_game-472 | Q-g_game-472a, Q-g_game-472b |

#### Ids split by status by M6a part 2 on 2026-11-24 (7 rows into 14)

| Original id | Now the rows |
| --- | --- |
| Q-d_main-331-2 | Q-d_main-331-2a, Q-d_main-331-2b |
| Q-f_finale-207 | Q-f_finale-207a, Q-f_finale-207b |
| Q-f_finale-314 | Q-f_finale-314a, Q-f_finale-314b |
| Q-f_finale-321 | Q-f_finale-321a, Q-f_finale-321b |
| Q-f_finale-714 | Q-f_finale-714a, Q-f_finale-714b |
| Q-f_wipe-210 | Q-f_wipe-210a, Q-f_wipe-210b |
| Q-g_game-1033 | Q-g_game-1033a, Q-g_game-1033b |

#### Id split by status by wire 27 on 2026-11-24 (1 row into 2)

| Original id | Now the rows |
| --- | --- |
| Q-p_maputl-240 | Q-p_maputl-240a, Q-p_maputl-240b |

#### Ids split by status by M6b phase 2 on 2026-11-26 and 2026-11-27 (3 rows into 6)

| Original id | Now the rows |
| --- | --- |
| Q-p_mobj-479 | Q-p_mobj-479a, Q-p_mobj-479b |
| Q-st_stuff-992 | Q-st_stuff-992a, Q-st_stuff-992b |
| Q-s_sound-497 | Q-s_sound-497a, Q-s_sound-497b |

#### Id split by status by M7a phase 1 on 2026-11-29 (1 row into 2)

| Original id | Now the rows |
| --- | --- |
| Q-p_map-1113 | Q-p_map-1113a, Q-p_map-1113b |

#### Ids split by status by wire 30 on 2026-12-01 (4 rows into 8, and one new quirk as 2)

| Original id | Now the rows |
| --- | --- |
| Q-p_floor-374 | Q-p_floor-374a, Q-p_floor-374b |
| Q-p_floor-411 | Q-p_floor-411a, Q-p_floor-411b |
| Q-p_doors-416 | Q-p_doors-416a, Q-p_doors-416b |
| Q-p_spec-503b | Q-p_spec-503b, Q-p_spec-503c |
| (new) Q-p_floor-383 | Q-p_floor-383a, Q-p_floor-383b |

#### Ids split by status by wire 31 on 2026-12-02 (1 row into 2)

| Original id | Now the rows |
| --- | --- |
| Q-g_game-458 | Q-g_game-458a, Q-g_game-458b |

#### Ids split by status by wire 32 on 2026-12-15 (1 row into 2)

| Original id | Now the rows |
| --- | --- |
| Q-info-736 | Q-info-736a, Q-info-736b |

#### Ids moved to the 64-bit page (3)

| Id | Page |
| --- | --- |
| Q-m_misc-229 | [64-bit-only.md](quirks/64-bit-only.md) |
| Q-p_setup-536 | [64-bit-only.md](quirks/64-bit-only.md) |
| Q-r_data-642 | [64-bit-only.md](quirks/64-bit-only.md) |

## How this register was built

Built on 2026-11-21 (America/Los_Angeles) from a read-only sweep followed by a merge, then revised the same day. This describes that day's build.

1. **The sweep.** Nineteen sweep passes read the investigation notes, the evidence records, COMPATIBILITY, the frozen records under [validation/archive](validation/archive/README.md), the comments and test names of the Rust source and the tools, and the commit messages on master, and wrote 890 raw entries. Each entry names a quirk, the C line the document cites, and where it came from. Quirks are often not labelled "quirk", so the sweepers looked for any behaviour of the original that is described as a bug, an accident, an overflow, an undefined or stale read, a limit, an asymmetry or a comment that contradicts the code.
2. **The merge.** The entries were grouped by the C file they cite and merged by seven passes into 443 rows. The merger opened `linuxdoom-1.10/` for every citation (see "What verified means"). Entries that are not quirks of the original (plain design, faults of the Rust port, harness artefacts, aggregate list entries, documentation slips) were dropped and are listed in [Dropped, and why](quirks/dropped.md).
3. **The assembly.** A script (kept outside the repository) turned the row files into tables with no row or source retyped, and the same quirk found by two passes under two C files was joined into one row that keeps every source: 23 pairs, leaving 420 rows. At assembly, a row whose status had no source used "not determined from the documents". The follow-up checked those statuses against code and tests.
4. **The revision.** An independent review of the assembled register and the owner's three rulings of 2026-11-21 were applied together: (a) faults of building the source on a 64-bit host get their own section, never a fixes-profile candidate, with the reference harness's exposure stated per row; (b) the register is split by C file with this index; (c) each row of mixed status became one row per status. The review's findings were applied: one cause was corrected (the `MAXRADIUS` double shift), duplicate rows were joined, overclaims in the surrounding pages were softened, run counts and test totals were removed from rows in favour of links to the evidence, quoted fragments were checked against their sources, IWAD-derived detail was removed, and the list of disagreements was rebuilt so that each entry carries its documents, the C line and the side that matches the C.

**Line numbers of evidence records (2026-12-19).** A row that cites an evidence record by line cites the tree at the tag `wires-1-33`. On master, 18 records under `docs/validation` have two more lines under their title, so the cited line is two further down ([the fold](ROADMAP.md#the-fold-into-one-vanilla-profile)).

## What "verified" means

For a citation, "verified" means an agent opened the C at the cited lines during the merge, the assembly or this revision and the lines hold what the row says. Every citation was opened this way except the rows whose C column says "not reopened", "not opened", "not re-read", "not re-checked", "not verified" or "not re-counted": 9 rows at this revision (Q-i_video-218, Q-p_inter-681, Q-p_map-776, Q-p_mobj-566, Q-p_saveg-232, Q-r_data-701, Q-r_main-870, Q-wadread-206, Q-wi_stuff-1482), and the 64-bit page's Q-p_saveg-40 (a count not re-counted). It does not mean the row's effect on a player was observed: the "what a player sees or hears" column comes from the documents or is evident from the C, and says "not stated" when neither gives it. The C for the `sndserv/` rows is in the top-level `sndserv/` folder, not in `linuxdoom-1.10/`. The revision re-opened the C for the rows it changed and for a further sample of 30 rows that neither the assembly's sample nor the review named; those results are in the pull request, not here, because they are one-time observations.

## What was not read in full

This register is only as complete as its sources and the sweeps, and the sweeps did not read everything.

- **Documents.** Read in full: COMPATIBILITY, ROADMAP, the M5B, M5C, M4A, M4B and M4P notes and evidence records, the M3H1-M3H9C notes and records (the large timing and per-slot tables and the `*_IWAD_COUNTS` per-slot rows were skimmed, not read row by row), and the M2, M3A-M3G notes and records (the evidence records for M3F2-M3G10 and the ZSTD maintenance record were read in full by a second pass). The M5A note and record, ARCHITECTURE, ACTOR_IDENTITIES and VALIDATION were read in two passes that together cover every line. WEAPON_FORMULAS, ASSETS, EVIDENCE_STORAGE and README were read in full.
- **The archive.** The archived guides and notes under [validation/archive](validation/archive/README.md) were read in full except the manifest (headings and digests only), the `.txt` twins of the `.md` copies (not read separately; they differ in banners and links), and the data files (`.json`, `.csv`, `.txt` evidence under the `m3g*` and `maintenance-zstd` subdirectories), which hold no prose.
- **Rust source and fuzz targets.** Only comments and test names were read, never the code bodies. In `crates/doom-sim` roughly 5,600 comment lines that had no C citation and no keyword were read in a second pass; the generated tables `identity/names.rs` and `fine_sine.rs` were not read. In `doom-game`, `doom-play`, `doom-render`, `doom-sound` and the fuzz targets the first pass read a keyword-filtered extract plus every test name, and a second pass read the comment lines the first had not; "quirks stated in unlabelled prose with none of the filter words may have been missed" is the sweepers' own limit. A quirk mentioned only in code, with no comment or test name, would not appear here.
- **Tools.** The comments and docstrings of 371 files under `tools/` were read (about 9,400 lines kept after dropping empty ones); the code bodies, the two `source_suite*.json` data files and the pure data tables were not read.
- **Commit messages.** Three passes read the log of master's commit messages, newest first. The local clone is shallow: its log holds 898 commits and ends at the merge of PR #39. *Pass 1* read the first 1,600 log lines (the newest commits; the passes count them as 150 and as 127 commits, because they counted differently) in full, and read the remaining older commits of the clone only through filters (a C citation, or one of the words quirk, undefined, overflow, uninitialised, stale, bug, surprise, accident, "does not match", contradict, `I_Error`, crash, "the original" or "genuine engine"), plus the subject lines of some of them. *Pass 2* then read every subject and body in full, with no filter, from log line 1,590 to the end of the clone's log, which covers every commit from about the 128th newest on. *Pass 3* read the 325 commits older than the clone's log, back to the original release, from a full log obtained separately; almost all of them are subject-only. So every commit message was read in full at least once; the newest 127 to 150 were read in full by one pass only.
- **STATE_FORMAT and TESTING.** Searched with a keyword grep only (quirk, undefined, overflow, uninitialised, stale, dangling, freed, accident, out of bounds, `I_Error`, never reset, zero-fill), not read. Every hit is either a Rust policy or already a row (the never-reset wall-step globals, the zero-filled mover allocations, the diagonal-wall reading quirks, the THING angle overflow); the grep found no new quirk.
- **M6a rows.** The quirk list of milestone M6a ("U8") went in with pull request #65 on 2026-11-22 (see Totals); the rows were taken from the investigation note and the step reports; the writer opened the C lines they cite except wi_stuff.c:1350-1385 and 1470-1498, p_user.c:113-136 and p_mobj.c:642-700, which are as the step 7 report cites them (not reopened). They were not re-swept. Q-g_game-779 was added the same day at the owner's ruling.

## How to read a row

- **Id.** `Q-<file>-<line>` is stable; a later pull request points at a row by its id, written in text. Each row carries an HTML anchor of its id, so `quirks/p_map.c.md#Q-p_map-189` works in a browser. Paths of Rust source in the sources column are written without the leading `crates/`.
- **C file and line.** The lines were opened in `linuxdoom-1.10/` (or `sndserv/`). A document that cites a different line is noted under the table of the file, or in [Where the documents disagree](quirks/disagreements.md) when the difference is the point.
- **Status.** One of these words first, then the document's own words; a row has one status, and a quirk with several has one row per status:
  - `reproduced (...)` the Rust engine does what the C does, under the wire or milestone named (the wire numbers are the policy table of [COMPATIBILITY](COMPATIBILITY.md#policies)); its row gives the admitted scope;
  - `refused (...)` the Rust engine does not run the situation: it rejects the map at load, or refuses the tic with a named error or witness and the state preserved, instead of doing what the C does;
  - `not yet ported` the behaviour belongs to a system the project does not have yet, or to a mechanism not admitted under any wire;
  - `not reproduced (declared ...)` a document states that the project deliberately does something else (a declared contract of the playable build, or an adapter of the reference harness, for example); the row cites the contract or adapter;
  - `comment only` the original comment contains the quirk and has no executable effect.
- **Small C change removes it?** `yes`, `no` or `unknown`, with at most a few words of why. This is a judgement from reading the C, not a claim that the change is safe: a "yes" never means the project should make it.
- **Sources.** The documents the row came from. Abbreviations: `COMPAT` is [COMPATIBILITY](COMPATIBILITY.md); `M5A`, `M5B`, `M5C`, `M4A`, `M4B` (a bare one, or "note") are the milestone notes such as [M5B_REFERENCE_INVESTIGATION.md](M5B_REFERENCE_INVESTIGATION.md); "record" or `VAL-M5A` and similar are the evidence records such as [validation/M5B.md](validation/M5B.md); `§` numbers and decision labels such as `S4`, `R3`, `T11` or `H3` are the note's own. "(line from the sweep)" marks a line number the sweep supplied for a document that names only the file. Source files, tools and commits are cited by path and line or SHA. A joined row lists the sources of every row it absorbed, marked "joined from".
