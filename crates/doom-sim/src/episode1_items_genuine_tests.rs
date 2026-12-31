//! The vanilla profile (`Simulation::original_player_episode2_v4_level_at` with
//! episode 1, DSIM49) against the genuine engine on the Episode 1 items: sessions of
//! several levels, the block walk's `int` arithmetic, the easiest skill, Nightmare,
//! respawning and the pause, references to freed corpses, and the sector-11 cap.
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

/// Every item equals the genuine engine at every capture of every level up to its
/// end, each level's map fields at its load included, each capture read by the
/// DSIM49 reader; each level ends as the genuine one does and refuses the next tic;
/// each later level's `P_Random` index is the genuine one. The refusals are
/// [`REFUSED`], each with the state before it kept.
#[test]
fn every_item_equals_the_genuine_engine_up_to_its_end() {
    let g = golden();
    let compared = compare(&g, &REFUSED);
    let lost = |r: &(&str, usize, SimError)| g.item(r.0).captures().count() - r.1 - 1;
    assert_eq!(compared, 32_854 - REFUSED.iter().map(lost).sum::<usize>());
}

/// The golden's shape: its items and captures, a refusal of [`REFUSED`] for each `T`
/// row and no other, the runs that ended in `I_Error` or at the runner's witness,
/// the sanitizer builds' declared stops, the secret exit's WAD, and each variant's
/// digest unlike the golden's at its first differing capture.
#[test]
fn the_golden_pins_every_refusal_and_every_variant() {
    let g = golden();
    let families = [
        "session",
        "intercept",
        "baby",
        "overshoot",
        "nightmare",
        "freed",
        "cap",
    ];
    let counts = families.map(|f| {
        let of = |i: &&Item| i.name.split('/').next() == Some(f);
        g.items.iter().filter(of).count()
    });
    assert_eq!(counts, [19, 8, 12, 3, 19, 10, 10]);
    let captures = g.items.iter().map(|i| i.captures().count()).sum::<usize>();
    let levels = g.items.iter().map(|i| i.levels.len()).sum::<usize>();
    assert_eq!((g.items.len(), levels, captures), (81, 119, 32_854));
    let mut pins: Vec<(&str, usize)> = (g.facts.iter().filter(|f| f[0] == "T"))
        .map(|f| (f[1].as_str(), f[3].parse().expect("a tic")))
        .collect();
    pins.sort_unstable();
    let mut refused = REFUSED.map(|r| (r.0, r.1));
    refused.sort_unstable();
    assert_eq!(pins, refused);
    let stops = |build: &str| -> Vec<&str> {
        let of = g.facts.iter().filter(|f| f[0] == "U" && f[2] == build);
        of.map(|f| f[1].as_str()).collect()
    };
    let none = ["session/NOINTER", "session/NOE1M2", "session/NOE1M2AT"];
    let witness = ["freed/BARRELP", "freed/BARRELF"];
    assert_eq!(stops("all"), [&none[..], &witness[..]].concat());
    assert_eq!(stops("overflow"), ["overshoot/WRAP", "overshoot/STEPREAD"]);
    assert_eq!(stops("address").len(), 6);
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
    assert_eq!(g.variants.len(), 64);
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
            name: String::new(),
            wads: from.wads.clone(),
            demo: from.demo.clone(),
            levels: golden().items.swap_remove(0).levels,
        };
        item.levels[0].map = map;
        let got = load(&item, 0, LevelStart::NewGame).map(|_| ());
        assert_eq!(got, Err(LevelStartError::Setup(error)), "E1M{map}");
    }
}

/// Every last Baron's death on E1M8 calls the tag-666 floor again (p_enemy.c:1693-1733,
/// which keeps no memory): the port's calls are in the tics of the genuine engine's.
#[test]
fn a_repeated_boss_death_calls_the_floor_in_the_genuine_tics() {
    let g = golden();
    let item = g.item("freed/BOSS2");
    let floors = g.about("O", "freed/BOSS2");
    let floors = floors.iter().find(|f| f[0] == "boss_floors").expect("O");
    assert_eq!(floors[1], "146:1 1494:0 2343:1");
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

/// The DSIM49 reader reads every capture as the independent encoder writes it from
/// the genuine engine's dumps, the refused items' later captures included, and
/// refuses one with its version word changed.
#[test]
#[ignore = "needs EPISODE1_ITEM_CAPTURES from tools/reference/episode1_item_goldens.py --emit DIR"]
fn the_reader_reads_every_genuine_capture() {
    let read = read_captures(&golden(), "EPISODE1_ITEM_CAPTURES");
    assert_eq!(read, (32_854, Vec::new()));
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
