//! The vanilla profile (`Simulation::original_player_episode2_v4_level_at` with
//! episode 1, DSIM49) against the genuine engine on the synthetic mechanism WADs:
//! doors, floors, plats, stairs, donuts, exits, weapons, items, Spectres, a large map,
//! teleports, telefrags, Barons, `A_BossDeath`, the skills and special lines crossed at
//! once. `tests/reference/episode1_mechanisms_state.txt` comes from the genuine runner
//! and the independent encoder (`tools/reference/episode1_item_goldens.py --set
//! mechanisms`), never from Rust output. Each level is loaded from the item's WAD
//! alone, whose own texture directory holds every name the level uses.
//!
//! The reader check reads the encoder's captures from the directory
//! `EPISODE1_MECHANISM_CAPTURES` names (that tool's `--emit DIR`).
use crate::genuine_support_tests::*;
use crate::*;

fn golden() -> Golden {
    golden_set("mechanisms")
}

/// The items the port does not play to their end: the first down step of a blocked
/// `raiseToNearestAndChange` plat, whose `low` `EV_DoPlat` never wrote (p_plats.c:73-79,
/// 109, 185-195), and a blocked stair step, whose `crush` `EV_BuildStairs` never wrote
/// (p_floor.c:112-123, 484-504, 536-544). Every other item runs whole.
const REFUSED: [(&str, usize, SimError); 2] = [
    (
        "plats/PLATS2",
        92,
        SimError::MapScale(MapScaleError::PlatBlocked),
    ),
    (
        "stairs/STAIRS2",
        153,
        SimError::MapScale(MapScaleError::StairBlocked),
    ),
];

/// The altered genuine engines of the golden's `V` rows.
const VARIANTS: &str = "airfrict bosscorpse bossnone bossswap cellclip deathturn faceshadow headsky ownsec \
    packcell plat20up sawthrust slot1 solidpass telemom zbelow";

/// Every item equals the genuine engine at every capture up to its end or its
/// refusal; an exit, a secret exit and a rebirth end their levels, and a rebirth's
/// reloaded level is played on.
#[test]
fn every_mechanism_equals_the_genuine_engine_up_to_its_end() {
    let g = golden();
    let captures = g.items.iter().map(|i| i.captures().count()).sum::<usize>();
    let levels = g.items.iter().map(|i| i.levels.len()).sum::<usize>();
    assert_eq!((g.items.len(), levels, captures), (52, 56, 20_457));
    assert!(g.every_dump_is_compared() && g.every_input_is_the_genuine_runs());
    let ends = |end: &str| {
        let last = |i: &&Item| i.levels[0].end == end;
        g.items.iter().filter(last).count()
    };
    assert_eq!(["exit", "secret", "reborn"].map(ends), [3, 1, 4]);
    assert!(g.facts.iter().all(|f| f[0] == "T"));
    let pins: Vec<(&str, usize, &str)> = (g.facts.iter())
        .map(|f| (f[1].as_str(), f[3].parse().expect("a tic"), f[4].as_str()))
        .collect();
    let [plat, stair] = REFUSED.map(|r| (r.0, r.1));
    let want = [
        (plat.0, plat.1, "the first down step of a blocked plat"),
        (stair.0, stair.1, "a blocked stair step"),
        ("spech9/SPECH9", 75, "a ninth spechit entry"),
    ];
    assert_eq!(pins, want);
    let compared = compare(&g, &REFUSED);
    assert_eq!(compared.captures, 20_457 - 90 - 77);
    assert!(compared.unread.is_empty() && compared.loads.is_empty());
}

/// SPECH9 ends before the tic in which the original appends a ninth `spechit` entry
/// past its array (p_map.c:69-70, 239-243). On the longer demo, whose first commands
/// are SPECH9's, the port equals SPECH9's captures and refuses that tic.
#[test]
fn a_ninth_special_line_is_refused_with_the_state_kept() {
    let mut g = golden();
    let at = g.items.iter().position(|i| i.name == "spech9/SPECH9");
    let mut item = g.items.swap_remove(at.expect("SPECH9"));
    item.demo = item.demo.replace("SPECH9", "SPECH8");
    let p = play(&item, 1, &NONE);
    let end = SimError::MapScale(MapScaleError::SpecialCross);
    assert_eq!(
        (p.len(), p.difference(&item), p.refusal),
        (76, None, Some((75, end)))
    );
}

/// With each fault planted the port first differs from the genuine engine at the
/// capture where the genuine engine with that rule changed does, and there equals it.
#[test]
fn every_planted_fault_is_caught_at_its_variants_capture() {
    let g = golden();
    let mut faults =
        faults!(lines: Slot1 Plat20up Ownsec Zbelow Solidpass Cellclip Packcell).to_vec();
    faults.extend(
        faults!(floating: Sawthrust Headsky Faceshadow Deathturn Airfrict Bossnone
        Bosscorpse Bossswap Telemom),
    );
    let fault = |v: &Variant| faults.iter().find(|f| f.0 == v.name).map(|f| &f.1);
    let planted: Vec<_> = g.variants.iter().map(|v| (v, fault(v))).collect();
    assert!(planted.iter().all(|p| p.1.is_some()));
    assert_eq!((planted.len(), g.variant_names().as_str()), (29, VARIANTS));
    caught(&g, &planted, &NONE);
}

/// The comparison can fail at a command and at the skill: DOORS1 and TELE1 without
/// their first forward press, and SKILL3 played at medium, whose things are not the
/// hard skill's (p_mobj.c:743-751).
#[test]
fn a_changed_command_or_skill_is_caught() {
    let g = golden();
    let commands: fn(&mut [TicCommand]) = |c| {
        let first = c.iter_mut().find(|c| c.forward != 0);
        first.expect("a moving command").forward = 0;
    };
    for name in ["doors/DOORS1", "tele/TELE1"] {
        let p = play(g.item(name), 0, &Plant { commands, ..NONE });
        assert!(p.difference(g.item(name)).is_some(), "{name}");
    }
    let [medium, hard] = ["skill/SKILL2", "skill/SKILL3"].map(|n| g.item(n));
    let p = play(medium, 0, &NONE);
    assert_eq!(
        (medium.wads == hard.wads, p.difference(hard)),
        (true, Some((0, 0)))
    );
}

/// The DSIM49 reader reads every capture as the independent encoder writes it from
/// the genuine engine's dumps, the refused items' later captures included, and gives
/// back its bytes, whose digest is the golden's; it refuses one with its version word
/// changed, cut or lengthened, and
/// PLATS2's last 45: 46 tics after the port's refusal the blocked plat has gone down
/// to its unwritten `low` and waits with `wait` 0, so its count goes negative
/// (p_plats.c:108-118, 189), which the reader keeps out as no port run holds it.
#[test]
#[ignore = "needs EPISODE1_MECHANISM_CAPTURES from tools/reference/episode1_item_goldens.py --set mechanisms --emit DIR"]
fn the_reader_reads_every_genuine_capture() {
    let (files, refused) = read_captures(&golden(), "EPISODE1_MECHANISM_CAPTURES");
    let name = |j| format!("plats/PLATS2/0_{j:05}.bin: Identity");
    assert_eq!(files, 20_457);
    assert_eq!(refused, (138..183).map(name).collect::<Vec<_>>());
}
