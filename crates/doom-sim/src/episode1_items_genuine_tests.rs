//! The vanilla profile (`Simulation::original_player_episode2_v4_level_at` with
//! episode 1, DSIM49) against the genuine engine on the Episode 1 items: sessions of
//! several levels, the block walk's `int` arithmetic, the easiest skill, Nightmare,
//! respawning and the pause, references to freed corpses, and the sector-11 cap.
//! Every item has captures but one: `session/NOE1M2AT`, whose first load ends in
//! `I_Error`.
//! `tests/reference/episode1_items_state.txt` comes from the genuine runner and the
//! independent encoder (`tools/reference/episode1_item_goldens.py`), never from Rust
//! output.
//!
//! Capture `j` of a level is its state after `j` session tics from its load; a
//! refusal at session tic `N` keeps the capture before it. The WADs and demos are
//! committed; the reader check reads the encoder's captures from the directory
//! `EPISODE1_ITEM_CAPTURES` names (that tool's `--emit DIR`), and STALESPC's inputs
//! come from `STALE_SPECHIT_INPUTS` (`stale_spechit_goldens.py --out DIR`).
use crate::genuine_support_tests::*;
use crate::*;
use doom_test_evidence::sha256;

fn golden() -> Golden {
    golden_set("items")
}

const fn freed(kind: FreedReadKind) -> SimError {
    SimError::FreedReadOf(kind)
}
/// The items the port does not play to their end, each refused at the session tic of
/// its `T` row: a body leaves the room through a wall, where the map's certificate
/// ends (the original goes on), and the original's first read of a freed corpse,
/// through the dead player's `attacker` (p_user.c:200-205), a chasing monster's
/// `target` (p_enemy.c:704-705), a blast's source (p_inter.c:806-809) and a
/// missile's owner (p_map.c:298-301). Every other item runs whole.
const REFUSED: [(&str, usize, SimError); 5] = [
    ("baby/ESCAPE", 77, SimError::MapScale(MapScaleError::Escape)),
    (
        "freed/STALE",
        1410,
        freed(FreedReadKind::DeathThinkAttacker),
    ),
    ("freed/STALE2", 3226, freed(FreedReadKind::ChaseTarget)),
    ("freed/BARRELF", 961, freed(FreedReadKind::DamageSource)),
    ("freed/MISSF", 804, freed(FreedReadKind::MissileOwner)),
];

/// The altered genuine engines of the golden's `V` rows.
const VARIANTS: &str = "ambush baby_half_after_cap baby_half_after_thrust baby_nodouble baby_nohalf bit \
    chase_count chase_dir clamp clock count fast_speeds fast_states fog_spot gate nocap \
    nocheck nodouble pause_btn pause_keep pause_mask pause_run pause_wi reachbound react \
    react18 respawn_flag saturate sweep timer wrapzero";

/// MELTP's second level is paused on its second tic, at level tic 1, with a carried
/// chainsaw: the port's captures are the genuine ones, but the DSIM49 reader refuses
/// them. It wants the load's `sfx_sawup` first in the last tic's sounds at every capture
/// of level tic 1, and a paused tic has none (g_game.c:698-708, p_tick.c:135-136).
const UNREAD: [usize; 4] = [2, 3, 4, 5];

/// Every item equals the genuine engine at every capture of every level up to its
/// end, each level's map fields at its load included, each capture read by the
/// DSIM49 reader; each level ends as the genuine one does and refuses the next tic;
/// each later level's `P_Random` index is the genuine one. The refusals are
/// [`REFUSED`], each with the state before it kept. The reader refuses [`UNREAD`]. Two
/// second levels are loaded after a tic with a command (INTCMD's in the intermission,
/// MELTP's pause), which the genuine load capture still holds and a level of the port,
/// which starts with no command, does not: the only difference there.
#[test]
fn every_item_equals_the_genuine_engine_up_to_its_end() {
    let g = golden();
    let compared = compare(&g, &REFUSED);
    let lost = |r: &(&str, usize, SimError)| g.item(r.0).captures().count() - r.1 - 1;
    let all = 35_538 - REFUSED.iter().map(lost).sum::<usize>();
    assert_eq!(compared.captures, all);
    assert_eq!(
        compared.unread,
        UNREAD.map(|j| format!("pause/MELTP 1:{j}"))
    );
    assert_eq!(compared.loads, ["pause/MELTP 1:0", "session/INTCMD 1:0"]);
}

/// The golden's shape: its items and captures, a refusal of [`REFUSED`] for each `T`
/// row and no other, the runs that ended in `I_Error` or at the runner's witness and
/// the sanitizer builds' declared stops, each after how many dumps, the secret exit's
/// WAD, and each variant's digest unlike the golden's at its first differing capture.
#[test]
fn the_golden_pins_every_refusal_and_every_variant() {
    let g = golden();
    let families = [
        "session",
        "intercept",
        "baby",
        "overshoot",
        "nightmare",
        "pause",
        "freed",
        "cap",
    ];
    let counts = families.map(|f| {
        let of = |i: &&Item| i.name.split('/').next() == Some(f);
        g.items.iter().filter(of).count()
    });
    assert_eq!(counts, [22, 8, 12, 3, 19, 6, 10, 10]);
    let captures = g.items.iter().map(|i| i.captures().count()).sum::<usize>();
    let levels = g.items.iter().map(|i| i.levels.len()).sum::<usize>();
    assert_eq!((g.items.len(), levels, captures), (90, 138, 35_538));
    assert!(g.every_dump_is_compared() && g.every_input_is_the_genuine_runs());
    let empty: Vec<_> = g
        .items
        .iter()
        .filter(|i| i.captures().count() == 0)
        .collect();
    assert_eq!(
        (empty.len(), empty[0].name.as_str()),
        (1, "session/NOE1M2AT")
    );
    let pins: Vec<(&str, usize, &str)> = (g.facts.iter().filter(|f| f[0] == "T"))
        .map(|f| (f[1].as_str(), f[3].parse().expect("a tic"), f[4].as_str()))
        .collect();
    let facts = [
        "a body leaves the room",
        "attacker read freed",
        "chase read freed",
        "source read freed",
        "missile read freed",
    ];
    let refused: Vec<_> = (REFUSED.iter().zip(facts).map(|(r, f)| (r.0, r.1, f))).collect();
    assert_eq!(pins, refused);
    let stops = |build: &str| -> Vec<(&str, &str, usize)> {
        let of = g.facts.iter().filter(|f| f[0] == "U" && f[2] == build);
        of.map(|f| (f[1].as_str(), f[3].as_str(), f[5].parse().expect("dumps")))
            .collect()
    };
    let every_build = [
        ("session/NOINTER", "I_Error", 57),
        ("session/NOE1M2", "I_Error", 127),
        ("session/NOE1M2AT", "I_Error", 0),
        ("freed/BARRELP", "witness", 962),
        ("freed/BARRELF", "witness", 962),
    ];
    assert_eq!(stops("all"), every_build);
    let step = [
        ("overshoot/WRAP", "p_maputl.c:873", 54),
        ("overshoot/STEPREAD", "p_maputl.c:868", 8),
    ];
    assert_eq!(stops("overflow"), step);
    // The ready weapon's ammunition count at the second level's load (st_stuff.c:1292).
    let (ammo, walk): (Vec<_>, Vec<_>) =
        (stops("address").into_iter()).partition(|s| s.1 == "st_stuff.c:1292");
    assert_eq!(walk, step);
    let at: Vec<_> = ammo.iter().map(|s| (s.0, s.2)).collect();
    let carried = [
        "session/CHAIN",
        "session/INTSTA",
        "session/INTHELD",
        "session/TURBO",
        "nightmare/PAUSEWI",
        "pause/LOADP",
        "pause/MELTP",
    ];
    assert_eq!(at, carried.map(|n| (n, 127)));
    let secret = g.facts.iter().find(|f| f[0] == "F").expect("an F row");
    assert_eq!(
        (secret[1].as_str(), &secret[2]),
        ("rbx124.wad", &sha256(&secret_wad()))
    );
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(g.items.iter().all(|i| i.captures().all(|d| hex(d))));
    // CLAMP5's skill byte is 5, played as Nightmare (g_game.c:1379-1380): BITS4's captures.
    let [clamped, plain] = ["nightmare/CLAMP5", "nightmare/BITS4"].map(|n| g.item(n));
    assert_eq!((file(&clamped.demo)[1], file(&plain.demo)[1]), (5, 4));
    assert!(clamped.captures().eq(plain.captures()));
    assert_eq!(
        (g.variants.len(), g.variant_names().as_str()),
        (64, VARIANTS)
    );
    for v in &g.variants {
        let name = (v.name.as_str(), v.item.as_str());
        match v.first {
            // An altered engine no item can tell from the original's (module text of the tools).
            None => assert!(
                [
                    ("reachbound", "overshoot/WRAP"),
                    ("saturate", "overshoot/STEPREAD")
                ]
                .contains(&name)
            ),
            Some((k, j)) => {
                assert_ne!(v.digest, g.item(&v.item).levels[k].captures[j], "{name:?}");
                let odd = [("clamp", "refused"), ("pause_wi", "-")];
                assert!(
                    hex(&v.digest) || odd.contains(&(name.0, &v.digest)),
                    "{name:?}"
                );
            }
        }
    }
}

/// With each fault planted the port first differs from the genuine engine at the
/// capture where the genuine engine with that rule changed does, and there equals it.
/// The rows without a fault of the port: `half_after_thrust` and `half_after_cap`
/// (p_inter.c:799-842), `nocap` (p_inter.c:837-842) and `reachbound`
/// (p_maputl.c:846-876) show that the altered engine's capture is not the port's
/// (the golden's shape test); the pause's toggle, clear and intermission press and
/// the skill clamp are the session's (g_game.c:494, 704, 1379-1380, wi_stuff.c:1480).
#[test]
fn every_planted_fault_is_caught_at_its_variants_capture() {
    let g = golden();
    let faults: [(String, Under); 20] = faults!(nightmare: Bit NoDouble React FastStates FastSpeeds
        ChaseDir ChaseCount RespawnFlag Timer Clock Gate NoCheck FogSpot React18 Ambush Count PauseBtn
        PauseRun WrapZero Sweep);
    let easy = Plant {
        level: |s| s.original_player.as_mut().expect("a player").baby = false,
        ..NONE
    };
    let planted: Vec<(&Variant, Option<&Under>)> = (g.variants.iter())
        .filter_map(|v| {
            let name = v.name.replace('_', "");
            let fault = faults.iter().find(|f| f.0 == name).map(|f| &f.1);
            let baby = ["babynodouble", "babynohalf"].contains(&name.as_str());
            (baby || fault.is_some()).then_some((v, fault))
        })
        .collect();
    caught(&g, &planted, &easy);
    assert_eq!(planted.len(), 31 + 7 + 5);
}

/// The comparison can fail at a later level's start and at a command: a carried
/// value changed in CHAIN's second start is caught there and nowhere before, and
/// USE's play without its use press at the tic after the press.
#[test]
fn a_changed_start_or_command_is_caught_where_it_is_planted() {
    fn carried(k: usize, start: &mut LevelStart) -> Option<&mut CarriedStart> {
        match start {
            LevelStart::Carried(c) if k == 1 => Some(c),
            _ => None,
        }
    }
    let g = golden();
    let chain = g.item("session/CHAIN");
    let starts: [fn(usize, &mut LevelStart); 4] = [
        |k, s| {
            carried(k, s)
                .into_iter()
                .for_each(|c| c.p_random = c.p_random.wrapping_add(1))
        },
        |k, s| carried(k, s).into_iter().for_each(|c| c.health -= 1),
        |k, s| {
            carried(k, s)
                .into_iter()
                .for_each(|c| c.attack_down = !c.attack_down)
        },
        |k, s| {
            carried(k, s)
                .into_iter()
                .for_each(|c| c.ready_weapon = Weapon::Pistol)
        },
    ];
    for start in starts {
        let p = play(chain, 0, &Plant { start, ..NONE });
        assert_eq!(p.difference(chain), Some((1, 0)));
    }
    let item = g.item("intercept/USE");
    let commands: fn(&mut [TicCommand]) = |c| {
        assert_eq!(c[5].buttons, 2, "BT_USE, d_event.h");
        c[5].buttons = 0;
    };
    let p = play(item, 0, &Plant { commands, ..NONE });
    assert_eq!((p.difference(item), p.refusal), (Some((0, 6)), None));
}

/// ESCAPE's refusal is the escape witness's alone: without it the port follows the
/// corpse out of the room and equals the genuine engine to the demo's end.
#[test]
fn without_the_escape_witness_the_escape_item_is_followed_to_its_end() {
    let g = golden();
    let item = g.item("baby/ESCAPE");
    let level: fn(&mut Simulation) = |s| s.world.escape_witness = None;
    let p = play(item, 0, &Plant { level, ..NONE });
    assert_eq!((p.difference(item), p.refusal, p.len()), (None, None, 171));
}

/// A barrel and a player that stand in a wall at the load are refused there: slots 8
/// and 9 of the easiest skill's WAD (`tools/reference/wire28_wad.py`).
#[test]
fn a_barrel_or_player_embedded_in_a_wall_is_refused_at_the_load() {
    let g = golden();
    let from = g.item("baby/SMALL");
    for (map, error) in [
        (8, SimError::from(MonsterError::Arithmetic)),
        (9, PlayerBodyError::Binding.into()),
    ] {
        let mut item = Item {
            wads: from.wads.clone(),
            demo: from.demo.clone(),
            levels: golden().items.swap_remove(0).levels,
            ..Item::default()
        };
        item.levels[0].map = map;
        let got = load(&item, 0, LevelStart::NewGame).map(|_| ());
        assert_eq!(got, Err(LevelStartError::Setup(error)), "E1M{map}");
    }
}

/// Every last Baron's death on E1M8 calls the tag-666 floor again (p_enemy.c:1693-1733,
/// which keeps no memory): the port's calls are in the tics of the genuine engine's,
/// where the first and the third start the floor and the second finds it moving.
#[test]
fn a_repeated_boss_death_calls_the_floor_in_the_genuine_tics() {
    let g = golden();
    let item = g.item("freed/BOSS2");
    let fact = |name: &str| g.fact("freed/BOSS2", name);
    let genuine = (fact("boss_calls"), fact("boss_started"));
    assert_eq!(genuine, ("146 1494 2343", "1 0 1"));
    let (_, d) = demo::parse_demo_episode(&file(&item.demo)).expect("a demo");
    let mut s = load(item, 0, LevelStart::NewGame).expect("loads");
    let (mut calls, mut paused) = (Vec::new(), false);
    for (tic, c) in d.commands.iter().enumerate() {
        session_tic(&mut s, &mut paused, *c).expect("a tic");
        let floor =
            |e: &&Event| matches!(e, Event::Mover(MoverEvent::BossDeath { outcome: 3, .. }));
        calls.extend(s.events().iter().filter(floor).map(|_| tic));
    }
    assert_eq!(calls, [146, 1494, 2343]);
}

/// What the genuine engine did in the items made for it, from its observers
/// (`tools/reference/episode1_item_goldens.py`): a removed mobj read while it is still in
/// the thinker list (`pending_reads`, which the port follows) and from its freed block
/// (`freed_reads`, whose first is the refused tic); the fireball that leaves the map and
/// explodes there; the block walk's step sums past the `int` range (p_maputl.c:868, 873)
/// and the one tested again (866); the reborn player's stale `attacker`.
#[test]
fn the_genuine_engine_shows_what_each_item_is_made_for() {
    let g = golden();
    let wrap = [53, 53, 53, 54, 54, 55, 56].map(|tic| format!("873 {tic} 1 0 1"));
    let rows: [(&str, &[(&str, &str)]); 15] = [
        (
            "freed/STALE",
            &[
                ("pending_reads", "1"),
                ("freed_reads", "108"),
                ("first_freed_read", "1410"),
            ],
        ),
        (
            "freed/STALE2",
            &[
                ("pending_reads", "0"),
                ("freed_reads", "1"),
                ("first_freed_read", "3226"),
            ],
        ),
        (
            "freed/BARRELP",
            &[
                ("pending_reads", "2"),
                ("freed_reads", "0"),
                ("first_read", "source 960"),
                ("runner_end", "AttackerRemoved"),
            ],
        ),
        (
            "freed/BARRELF",
            &[
                ("pending_reads", "0"),
                ("freed_reads", "2"),
                ("first_freed_read", "961"),
                ("runner_end", "AttackerRemoved"),
            ],
        ),
        (
            "freed/BARRELN",
            &[
                ("pending_reads", "0"),
                ("freed_reads", "0"),
                ("runner_end", "marker"),
            ],
        ),
        (
            "freed/MISS0",
            &[
                ("pending_reads", "0"),
                ("freed_reads", "0"),
                ("runner_end", "marker"),
            ],
        ),
        (
            "freed/MISSP",
            &[
                ("pending_reads", "2"),
                ("freed_reads", "0"),
                ("first_read", "missile 768"),
                ("runner_end", "marker"),
            ],
        ),
        (
            "freed/MISSF",
            &[
                ("pending_reads", "0"),
                ("freed_reads", "2"),
                ("first_freed_read", "804"),
                ("runner_end", "marker"),
            ],
        ),
        (
            "freed/BOSS2",
            &[("pending_reads", "0"), ("freed_reads", "0")],
        ),
        (
            "freed/FASTOUT",
            &[
                ("fireballs", "3"),
                ("outside_captures", "24 0 0"),
                ("first_outside", "55 -1 -1"),
                ("explode_capture", "64 89 129"),
                ("explode_outside", "True False False"),
                ("oob_lines", "22"),
                ("oob_things", "32"),
                ("unlinked", "0"),
            ],
        ),
        (
            "overshoot/SLIDE",
            &[
                ("overshoot_tic", "38"),
                ("overshoot_lines", "10:28619"),
                ("step_overflows", "-"),
                ("step_reads", "-"),
            ],
        ),
        (
            "overshoot/WRAP",
            &[
                ("overshoot_tic", "52"),
                ("overshoot_lines", "-"),
                ("step_overflows", &wrap.join(";")),
                ("step_reads", "-"),
            ],
        ),
        (
            "overshoot/STEPREAD",
            &[
                ("step_overflows", "868 7 1 0 0;868 7 1 0 1"),
                ("step_reads", "868 7 1 1 -32767 1"),
            ],
        ),
        ("session/ATTACK", &[("stale_attacker_cleared", "1:235")]),
        ("nightmare/PAUSEFIN", &[("boss_floors", "70:1")]),
    ];
    for (item, facts) in rows {
        for (name, value) in facts {
            assert_eq!(g.fact(item, name), *value, "{item} {name}");
        }
    }
    // Every freed read is the refusal's tic, and no other item reads a freed mobj.
    let reads = |f: &&Vec<String>| f[0] == "O" && f[2] == "freed_reads" && f[3] != "0";
    let read = names(g.facts.iter().filter(reads).map(|f| f[1].as_str()));
    let refused = REFUSED.iter().filter(|r| r.0.starts_with("freed/"));
    assert_eq!(read, names(refused.clone().map(|r| r.0)));
    for r in refused {
        assert_eq!(g.fact(r.0, "first_freed_read"), r.1.to_string());
    }
    // The block cells outside the map that a missile's move tests: `P_BlockLinesIterator`
    // and `P_BlockThingsIterator` pass them by (p_maputl.c:481-487, 520-526).
    let outside = |f: &&Vec<String>| f[0] == "O" && f[2] == "cells_outside";
    let cells = g.facts.iter().filter(outside);
    let cells: Vec<_> = cells.map(|f| (f[1].as_str(), f[3].as_str())).collect();
    let want = [
        ("nightmare/AMMO4", "36"),
        ("nightmare/REACT4", "58"),
        ("nightmare/REACT3F", "54"),
        ("nightmare/FAST4", "51"),
        ("nightmare/FAST3F", "10"),
    ];
    assert_eq!(cells, want);
    let cleared = |f: &&Vec<String>| f[2] == "stale_attacker_cleared";
    assert_eq!(
        g.facts
            .iter()
            .filter(|f| f.len() > 3)
            .filter(cleared)
            .count(),
        1
    );
}

/// `P_InterceptVector` (p_maputl.c:231-251) wraps in the genuine play of every
/// `intercept` item and for every caller that can wrap: the aim and shot traces against
/// a line, the slide and the use. The classes are the `int` den and num's against the
/// exact values (`tools/reference/wire27_goldens.py`), each with its calls; no trace
/// against a thing wraps.
#[test]
fn the_genuine_intercepts_wrap_for_every_caller_that_can() {
    let g = golden();
    let wraps = |family: &str| -> Vec<String> {
        let of =
            |f: &&Vec<String>| f[0] == "W" && f[1].starts_with(family) && f[3].starts_with("wrap.");
        (g.facts.iter().filter(of).map(|f| f[1..].join(" "))).collect()
    };
    let intercept = [
        "intercept/USE use wrap.den_exact.num_exact.div2 1",
        "intercept/SLIDE slide wrap.den_exact.num_exact.div2 15",
        "intercept/AIMSHOT aim_line wrap.den_exact.num_exact.div2 2",
        "intercept/AIMSHOT aim_line wrap.den_wrong.num_exact.div2 1",
        "intercept/AIMSHOT shoot_line wrap.den_wrong.num_exact.div2 1",
        "intercept/SHOOTZ shoot_line wrap.den_zero 1",
        "intercept/SATUR shoot_line wrap.den_wrong.num_wrong.max 1",
        "intercept/NUMWRAP shoot_line wrap.den_wrong.num_wrong.div2 1",
        "intercept/SATNEG shoot_line wrap.den_wrong.num_wrong.min 1",
        "intercept/SHOOTC aim_line wrap.den_exact.num_exact.div2 2",
        "intercept/SHOOTC shoot_line wrap.den_exact.num_exact.div2 1",
    ];
    assert_eq!(wraps("intercept/"), intercept);
    let far = ["overshoot/WRAP slide wrap.den_exact.num_wrong.div2 6"];
    assert_eq!(wraps("overshoot/"), far);
    for item in g.items.iter().filter(|i| i.name.starts_with("intercept/")) {
        let start = format!("{} ", item.name);
        assert!(intercept.iter().any(|w| w.starts_with(&start)), "{start}");
    }
    let of = |f: &&Vec<String>| f[0] == "W";
    let callers = names(g.facts.iter().filter(of).map(|f| f[2].as_str()));
    assert_eq!(
        callers,
        "aim_line aim_thing shoot_line shoot_thing slide use"
    );
}

/// The one walk of the slide and use traces (p_maputl.c:772-876), on the slide trace
/// the genuine observer recorded in the tic it passes its end cell, collects the genuine
/// lines: the dip's line 10, far past the end, and none where the fractions are negative.
#[test]
fn the_walk_past_its_end_cell_collects_the_genuine_lines() {
    use crate::intercept_vector::InterceptCaller::{Slide, Use};
    let g = golden();
    for name in ["overshoot/SLIDE", "overshoot/WRAP"] {
        let numbers = |fact: &str| -> Vec<i32> {
            let parts = g.fact(name, fact).split([' ', ':']);
            parts.filter_map(|v| v.parse().ok()).collect()
        };
        let (t, lines) = (numbers("overshoot_trace"), numbers("overshoot_lines"));
        let s = load(g.item(name), 0, LevelStart::NewGame).expect("loads");
        let start = [t[0], t[1]].map(Fixed::from_bits);
        let end = [t[0] + t[2], t[1] + t[3]].map(Fixed::from_bits);
        for caller in [Slide, Use] {
            let hits = movement::path(&s.world, start, end, Some(128), false, caller);
            let hits = hits.expect("a walk").into_iter();
            let got: Vec<i32> = hits.flat_map(|(f, i)| [i as i32, f.bits()]).collect();
            assert_eq!(got, lines, "{name} {caller:?}");
        }
    }
}

/// The blow the sector-11 cap stops (p_inter.c:836-842): in the genuine play it leaves
/// 1 health, where the engine without the cap (`nocap`) first differs with the player
/// dead. The port's player has the genuine health before the blow and 1 after it.
#[test]
fn the_capped_blow_leaves_the_genuine_health() {
    let g = golden();
    let health = |s: &Simulation| -> i32 {
        let snap = s.snapshot();
        let mut fields = snap.fields();
        let of = fields.find(|f| f.path() == "original_player.0.health");
        i32::from_le_bytes(of.expect("the health").value().try_into().expect("an i32"))
    };
    let want = [
        ("baby/BITE2", "96 40 SERGEANT"),
        ("cap/FLOOR", "128 20 none"),
        ("cap/ZOMBIE", "81 13 POSSESSED"),
        ("cap/SHOTGUY", "97 14 SHOTGUY"),
        ("cap/IMPBALL", "103 14 TROOP"),
        ("cap/IMPCLAW", "88 13 TROOP"),
        ("cap/BARONFB", "61 20 BRUISER"),
        ("cap/BARONCL", "59 40 BRUISER"),
        ("cap/BARREL", "65 40 PLAYER"),
        ("cap/ROCKET", "61 60 PLAYER"),
        ("cap/SPECTRE", "96 40 SHADOWS"),
    ];
    let blow = |f: &&Vec<String>| f[0] == "O" && f[2] == "capped_blow";
    let rows: Vec<_> = (g.facts.iter().filter(blow))
        .map(|f| (f[1].as_str(), f[3].as_str()))
        .collect();
    assert_eq!(rows, want);
    for (name, row) in want {
        let mut parts = row.split(' ').map_while(|v| v.parse::<usize>().ok());
        let (tic, before) = (parts.next().expect("tic"), parts.next().expect("health"));
        let nocap = g
            .variants
            .iter()
            .find(|v| v.name == "nocap" && v.item == name);
        assert_eq!(nocap.expect(name).first, Some((0, tic + 1)), "{name}");
        let item = g.item(name);
        let (_, d) = demo::parse_demo_episode(&file(&item.demo)).expect("a demo");
        let mut s = load(item, 0, LevelStart::NewGame).expect("loads");
        for c in &d.commands[..tic] {
            session_tic(&mut s, &mut false, *c).expect("a tic");
        }
        assert_eq!(health(&s), before as i32, "{name}");
        session_tic(&mut s, &mut false, d.commands[tic]).expect("the blow");
        assert_eq!(health(&s), 1, "{name}");
    }
}

/// The DSIM49 reader reads every capture as the independent encoder writes it from
/// the genuine engine's dumps, the refused items' later captures included, and gives
/// back its bytes, whose digest is the golden's, but for [`UNREAD`]; it refuses one with
/// its version word changed, cut or lengthened.
#[test]
#[ignore = "needs EPISODE1_ITEM_CAPTURES from tools/reference/episode1_item_goldens.py --emit DIR"]
fn the_reader_reads_every_genuine_capture() {
    let read = read_captures(&golden(), "EPISODE1_ITEM_CAPTURES");
    let unread = UNREAD.map(|j| format!("pause/MELTP/1_{j:05}.bin: Schema"));
    assert_eq!(read, (35_538, unread.to_vec()));
}

/// STALESPC (`tools/reference/stale_spechit_goldens.py`): the player's use clears the
/// S1 line 23 at once (p_switch.c:211-212), before the pistol's shot of the same tic
/// (p_user.c:326, 334) wakes a Demon (p_inter.c:912-914) whose blocked move then finds
/// no special line and keeps `movedir` (p_map.c:239-244, p_enemy.c:310-313). The port
/// equals the genuine engine at every capture, the wake included, where the engine
/// with the clear held until the players phase ends first differs.
#[test]
#[ignore = "needs STALE_SPECHIT_INPUTS from tools/reference/stale_spechit_goldens.py --out DIR"]
fn a_monster_woken_after_a_spent_use_keeps_movedir_as_the_original_does() {
    let all = rows("stale_spechit_state.txt", "DOOM-STALE-SPECHIT-STATE-v1");
    let of = |kind: &str| all.iter().filter(|f| f[0] == kind).collect::<Vec<_>>();
    let genuine: Vec<&String> = of("C").iter().map(|f| &f[3]).collect();
    let fact = |name: &str| &of("W").iter().find(|f| f[2] == name).expect(name)[3];
    let input = |name: &str| input(name, "STALE_SPECHIT_INPUTS");
    let i = of("I")[0];
    let wads: Vec<String> = i[10].split(';').map(str::to_owned).collect();
    let (h, d) = demo::parse_demo_episode(&input("STALESPC.lmp")).expect("a demo");
    let (bytes, name) = (input(&wads[0]), format!("E{}M{}", h.episode, h.map));
    let m = doom_map::Map::from_wad(&wad(&bytes), &name, doom_map::MapLimits::default());
    let mut s = Simulation::original_player_episode2_v4_level_at(
        m.expect("map"),
        h.episode,
        h.map,
        SKILLS[usize::from(h.skill)],
        h.parameters,
        textures(&wads, input),
        mode(&i[2]),
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("the map loads");
    assert_eq!((h.episode, genuine.len(), d.commands.len()), (1, 612, 611));
    let none = TicCommand::default();
    let mut got = vec![digest(&s.snapshot())];
    for c in &d.commands {
        s.advance([*c, none, none, none]).expect("a tic");
        assert_eq!(read(&s.snapshot().canonical_bytes()), Ok(49));
        got.push(digest(&s.snapshot()));
    }
    assert!(got.iter().eq(genuine.iter().copied()));
    // The original's observer: `numspechit` 0 and `olddir` 0 (east) in the wake tic.
    assert_eq!(
        (fact("wake").as_str(), fact("genuine").as_str()),
        ("581", "0:0:0:3=0;7=0")
    );
    let v = of("V")[0];
    assert_eq!((v[1].as_str(), v[3].as_str()), ("staleuse", "581"));
    assert_ne!(v[4], got[581]);
}
