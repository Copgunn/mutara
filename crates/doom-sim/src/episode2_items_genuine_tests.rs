//! The vanilla profile (`Simulation::original_player_episode2_v4_level_at`, DSIM49)
//! against the genuine engine on the Episode 2 items: line and sector specials,
//! things, monsters, a bite on a shadowed body, and two levels with what the
//! player carries. `tests/reference/episode2_items_state.txt` and
//! `episode2_carry_state.txt` come from the genuine runner and the independent
//! encoder (`tools/reference/episode2_item_goldens.py`), never from Rust output.
//!
//! The comparisons are `#[ignore]`d: they read the generated WADs and demos from
//! the directory `EPISODE2_ITEM_INPUTS` names (that tool's `--inputs DIR`) and,
//! for the reader check, the encoder's captures from `EPISODE2_ITEM_CAPTURES`
//! (its `--emit DIR`). Capture `j` is the state after `j` session tics; a refusal
//! at session tic `N` keeps capture `N`. The digest is the golden's `#state` rule.
use crate::genuine_support_tests::*;
use crate::*;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Item {
    name: String,
    family: String,
    mode: GameMode,
    episode: u8,
    map: u8,
    skill: Skill,
    wads: Vec<String>,
    /// SHA-256 of the encoder's `map.*` fields of capture 0.
    map_sha256: String,
    run_captures: usize,
    captures: Vec<String>,
}
struct Variant {
    name: String,
    item: String,
    place: String,
    /// The first capture differing from the genuine run, and the digest there.
    first: Option<usize>,
    digest: String,
}
#[derive(Default)]
struct Golden {
    items: Vec<Item>,
    variants: Vec<Variant>,
    /// `U` rows: item, build, error, captures written before the stop.
    stops: Vec<(String, String, String, usize)>,
    /// `T` rows: item, the session tic a port must refuse, the genuine fact.
    pins: Vec<(String, usize, String)>,
    /// The `S` and `M` rows, joined with spaces.
    bites: Vec<String>,
}
fn golden() -> Golden {
    let mut g = Golden::default();
    for f in rows("episode2_items_state.txt", "DOOM-EPISODE2-ITEMS-STATE-v1") {
        let int = |k: usize| f[k].parse::<usize>().unwrap_or_else(|_| panic!("{f:?}"));
        match f[0].as_str() {
            "I" => g.items.push(Item {
                name: f[1].clone(),
                family: f[2].clone(),
                mode: mode(&f[3]),
                episode: int(4) as u8,
                map: int(5) as u8,
                skill: SKILLS[int(6)],
                wads: f[11].split(';').map(str::to_owned).collect(),
                map_sha256: f[12].clone(),
                run_captures: int(8),
                captures: Vec::with_capacity(int(10)),
            }),
            "C" => {
                let item = g.items.last_mut().expect("an I row first");
                assert_eq!((&item.name, item.captures.len()), (&f[1], int(2)));
                item.captures.push(f[3].clone());
            }
            "V" => g.variants.push(Variant {
                name: f[1].clone(),
                item: f[2].clone(),
                place: f[3].clone(),
                first: f[4].parse().ok(),
                digest: f[5].clone(),
            }),
            "U" => g
                .stops
                .push((f[1].clone(), f[2].clone(), f[4].clone(), int(5))),
            "T" => g.pins.push((f[1].clone(), int(2), f[3].clone())),
            "S" | "M" => g.bites.push(f.join(" ")),
            _ => panic!("row {f:?}"),
        }
    }
    g
}
impl Golden {
    fn item(&self, name: &str) -> &Item {
        self.items.iter().find(|i| i.name == name).expect(name)
    }
}

/// A file of `episode2_item_goldens.py --inputs DIR`.
fn input(name: &str) -> Vec<u8> {
    genuine_support_tests::input(name, "EPISODE2_ITEM_INPUTS")
}
/// The item's demo commands and its episode's map `map` loaded with `start`.
fn load(
    item: &Item,
    map: u8,
    start: LevelStart,
    gametic: u64,
    table: TextureHeights,
) -> (Simulation, Vec<TicCommand>) {
    let lmp = input(&format!("{}.lmp", item.name));
    let (h, d) = demo::parse_demo_episode(&lmp).expect("a demo");
    assert_eq!(
        (h.episode, h.map, SKILLS[usize::from(h.skill)]),
        (item.episode, item.map, item.skill)
    );
    let bytes = input(&item.wads[0]);
    let name = format!("E{}M{map}", item.episode);
    let m = doom_map::Map::from_wad(&wad(&bytes), &name, doom_map::MapLimits::default());
    let s = Simulation::original_player_episode2_v4_level_at(
        m.expect("map"),
        item.episode,
        map,
        item.skill,
        h.parameters,
        table,
        item.mode,
        MapContextOptions::default(),
        start,
        gametic,
    );
    (s.expect(&item.name), d.commands)
}
fn level(item: &Item) -> (Simulation, Vec<TicCommand>) {
    let table = textures(&item.wads, input);
    load(item, item.map, LevelStart::NewGame, 0, table)
}
fn step(s: &mut Simulation, c: TicCommand) -> Result<(), SimError> {
    assert_eq!(c.buttons & BT_SPECIAL, 0, "no pause or save byte");
    let none = TicCommand::default();
    s.advance([c, none, none, none])
}

/// One play of an item to its last capture (one tic past it when the genuine run
/// ended in `I_Error`).
struct Play {
    digests: Vec<String>,
    /// The first capture whose digest is not the golden's.
    difference: Option<usize>,
    /// The refused session tic, the state before it kept.
    refusal: Option<(usize, SimError)>,
    /// The first capture the DSIM49 reader refuses.
    unread: Option<usize>,
    /// Whether every capture's map fields are the golden's.
    maps: bool,
}
fn play(item: &Item, past: usize) -> Play {
    let (mut s, commands) = level(item);
    let mut p = Play {
        digests: Vec::new(),
        difference: None,
        refusal: None,
        unread: None,
        maps: true,
    };
    let take = |s: &Simulation, p: &mut Play| {
        let snap = s.snapshot();
        if p.unread.is_none() && read(&snap.canonical_bytes()) != Ok(49) {
            p.unread = Some(p.digests.len());
        }
        p.maps &= map_digest_of(&snap) == item.map_sha256;
        p.digests.push(digest(&snap));
    };
    take(&s, &mut p);
    for (tic, c) in commands
        .iter()
        .take(item.captures.len() - 1 + past)
        .enumerate()
    {
        if let Err(e) = step(&mut s, *c) {
            assert_eq!(digest(&s.snapshot()), p.digests[tic], "the state kept");
            p.refusal = Some((tic, e));
            break;
        }
        take(&s, &mut p);
    }
    p.difference = (p.digests.iter().zip(&item.captures)).position(|(a, b)| a != b);
    p
}
const fn scale(e: MapScaleError) -> SimError {
    SimError::MapScale(e)
}
const fn freed(kind: FreedReadKind) -> SimError {
    SimError::FreedReadOf(kind)
}
const PLAT: SimError = scale(MapScaleError::PlatBlocked);
const VERTICAL: SimError = scale(MapScaleError::Vertical);
const NO_MODEL: SimError = SimError::Wire30Stop(Wire30Stop::NoModel);
const TEXTURE: SimError = SimError::Wire30Stop(Wire30Stop::SwitchTexture);
const WEAPON: SimError = SimError::Weapon(WeaponError::Definition);
const BARREL: SimError = SimError::PlayerBody(PlayerBodyError::Invariant);
const NO_TARGET: SimError = SimError::Monster(MonsterError::Target);
const EXITED: SimError = SimError::LevelExited;
/// The items the port does not play to their end, each refused at the session tic
/// where the original's result is not defined by its source or it stops:
/// `newspecial` never written (p_floor.c:241-243), a signed overflow
/// (p_floor.c:399), a bottom texture whose height a switch press decides
/// (p_floor.c:383-396, p_switch.c:250-253), no free button (`I_Error`, p_switch.c:189), a blocked
/// plat's `low` never written (p_plats.c:108-109) and a read of a freed mobj: a
/// blast's source (p_inter.c:806-809), a floater's target (p_mobj.c:263-273), the
/// dead player's attacker (p_user.c:200-205), `A_Chase`'s target
/// (p_enemy.c:704-705) and `A_CyberAttack`'s (p_enemy.c:971-974, 782-796).
/// Every other item runs whole.
const REFUSED: [(&str, usize, SimError); 16] = [
    ("LACEARLY", 89, NO_MODEL),
    ("RAISE30P", 25, scale(MapScaleError::Arithmetic)),
    ("D2NEP", 24, TEXTURE),
    ("D2NEU", 24, TEXTURE),
    ("D2BLUE", 24, TEXTURE),
    ("BUTTON17", 52, scale(MapScaleError::MoverCount)),
    ("P14B", 47, PLAT),
    ("P14R", 76, PLAT),
    ("P20B", 47, PLAT),
    ("P20R", 76, PLAT),
    ("P22B", 58, PLAT),
    ("SKULLFRE", 678, freed(FreedReadKind::DamageSource)),
    ("FLTFREE", 1153, freed(FreedReadKind::FloatTarget)),
    ("SOULATK", 1025, freed(FreedReadKind::DeathThinkAttacker)),
    ("CHASEFRE", 168, freed(FreedReadKind::ChaseTarget)),
    ("CYBFREE", 170, freed(FreedReadKind::FaceTarget)),
];
/// The genuine fact of each `T` row, read from the dumps of its refused tic.
const FACTS: [(&str, &str); 14] = [
    ("LACEARLY", "mover_gone:2"),
    ("D2NEP", "cleared:30"),
    ("D2NEU", "cleared:30"),
    ("D2BLUE", "cleared:30"),
    ("P14B", "plat_lowered:3"),
    ("P14R", "plat_lowered:3"),
    ("P20B", "plat_lowered:3"),
    ("P20R", "plat_lowered:3"),
    ("P22B", "plat_lowered:3"),
    ("SKULLFRE", "stale_blast"),
    ("FLTFREE", "float_freed"),
    ("SOULATK", "attacker_freed"),
    ("CHASEFRE", "chase_freed"),
    ("CYBFREE", "face_freed"),
];
/// The altered genuine engines of the golden's `V` rows.
const VARIANTS: &str = "airfrict babydbl berclamp berfist bergive bermid berserkx berstr biteheight biteroll \
    bloodx bossalive bossany bosscorpse bossmap bossnone bossswap bounce cacograv ceil \
    ceilfloat cellclip celldbl cellsw chgdown clipcheck clipheights clipother close3 \
    close75 copy59 crush56 cybcap cybdead cybface deadcmap deadmap deadstr deathexit \
    deathturn dropfloat drpun e1text faceshadow fast77 flag9 floatdist floatgate floatlow \
    floatrest floatret floatup gaveammo gibskull gun24 hangfloor headface headfast \
    headline headsky heldskull immune inflt infset inv1000 invblink invthrust iterkeep \
    key6 keybox killfloat lacbound lacbreak landfit lights104 lower19 maxint30 maxrad \
    meat2h minus1 misspass nodown nolook nopush nulltgt ownsec packcell perpdraw pickup \
    plasdmg plasdown plasfirst plasflash plat10 plat14 plat14up plat20up platkeep press \
    retmap sawthrust shadowmiss shotfly side1 skull27 skull28 skulldoor slamdmg slamself \
    slime5 slot1 slow73 solidpass soonalive soulgrav soulnull soulswp spawnceil spawnfit \
    spechit1 splitstop stepfloat stop74 stopany strtoggle sw29 swbot swmode swmode63 \
    teleflr telemom tex0 twitch undo77 upabs walmomz zbelow zsnap";
fn refused(item: &str) -> Option<(usize, SimError)> {
    let row = REFUSED.iter().find(|r| r.0 == item);
    row.map(|r| (r.1, r.2))
}

/// Every item equals the genuine engine at every capture up to its end, its map
/// fields at each included, each capture read by the DSIM49 reader; and the
/// refusals are [`REFUSED`], each with the state before it kept.
#[test]
#[ignore = "needs EPISODE2_ITEM_INPUTS from tools/reference/episode2_item_goldens.py --inputs DIR"]
fn every_item_equals_the_genuine_engine_up_to_its_end() {
    let g = golden();
    let compared = AtomicUsize::new(0);
    let wrong = each(g.items.len(), |i| {
        let item = &g.items[i];
        let error = (g.stops.iter()).any(|s| s.0 == item.name && s.2 == "I_Error");
        let p = play(item, usize::from(error));
        compared.fetch_add(p.digests.len(), Ordering::Relaxed);
        let end = refused(&item.name);
        let taken = end.map_or(item.captures.len(), |(tic, _)| tic + 1);
        let what = (p.digests.len(), p.refusal, p.difference, p.unread);
        (what != (taken, end, None, None) || !p.maps)
            .then(|| format!("{}: {what:?}, map fields equal: {}", item.name, p.maps))
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
    let lost = |r: &(&str, usize, SimError)| g.item(r.0).captures.len() - r.1 - 1;
    let want = 33_669 - REFUSED.iter().map(lost).sum::<usize>();
    assert_eq!(compared.into_inner(), want);
    eprintln!("{} items, {want} captures equal", g.items.len());
    // One texture's height changed changes the map digest: the comparison can fail.
    let mut table = textures(&g.items[0].wads, input);
    table[0].1 += 1;
    let (s, _) = load(&g.items[0], g.items[0].map, LevelStart::NewGame, 0, table);
    assert_ne!(map_digest(&s), g.items[0].map_sha256);
}

/// The golden without the inputs: its items and captures, each refusal of
/// [`REFUSED`] at the tic a `T` row reads from the genuine dumps or one capture
/// before every build's stop (`U` rows), no `T` or `U` row without a refusal,
/// and each variant's digest unlike the golden's at its first differing capture.
#[test]
fn the_golden_pins_every_refusal_and_every_variant() {
    let g = golden();
    let count = |f: &str| g.items.iter().filter(|i| i.family == f).count();
    let families = ["specials", "things", "monsters", "shadow"].map(count);
    assert_eq!((families, g.items.len()), ([46, 35, 53, 2], 136));
    let captures = g.items.iter().map(|i| i.captures.len()).sum::<usize>();
    assert_eq!((captures, g.variants.len()), (33_669, 171));
    let whole = |i: &Item| i.captures.len() == i.run_captures;
    assert!(g.items.iter().all(whole), "every dump is compared");
    let variants = names(g.variants.iter().map(|v| v.name.as_str()));
    assert_eq!(variants, VARIANTS);
    let facts = g.pins.iter().map(|p| (p.0.as_str(), p.2.as_str()));
    assert!(facts.eq(FACTS));
    for (name, tic, _) in REFUSED {
        let mut at: Vec<usize> = (g.stops.iter().filter(|s| s.0 == name))
            .map(|s| s.3 - 1)
            .collect();
        at.extend(g.pins.iter().filter(|p| p.0 == name).map(|p| p.1));
        assert!(!at.is_empty() && at.iter().all(|t| *t == tic), "{name}");
    }
    let named = g
        .stops
        .iter()
        .map(|s| &s.0)
        .chain(g.pins.iter().map(|p| &p.0));
    assert!(named.clone().all(|n| refused(n).is_some()));
    assert_eq!((g.stops.len(), g.pins.len()), (5, 14));
    let hex = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(g.items.iter().all(|i| i.captures.iter().all(|d| hex(d))));
    for v in &g.variants {
        let (name, captures) = (&v.name, &g.item(&v.item).captures);
        match (v.first, v.place.split_once(':')) {
            (Some(k), Some(("capture", at))) => assert_eq!(at.parse(), Ok(k), "{name}"),
            (Some(k), None) if v.place == "signal" => {
                assert!(v.digest == "SIGSEGV" && k < captures.len(), "{name}");
                continue;
            }
            (Some(_), None) if v.place == "new" => {}
            // The finale's text (f_finale.c) and the status bar's key box (st_stuff.c:957).
            (None, Some(_)) => {
                assert!(["e1text", "keybox"].contains(&name.as_str()), "{name}");
                continue;
            }
            _ => panic!("{name}: {}", v.place),
        }
        let k = v.first.expect(name);
        assert!(hex(&v.digest) && v.digest != captures[k], "{name}");
    }
}

/// The bites on the shadowed player in the genuine dumps (`S` and `M` rows): invisible
/// from capture 1, he is bitten in both items alike; each `A_FaceTarget` draws two
/// numbers for his shadow (p_enemy.c:794-795), and `A_SargAttack` (935-948), which faces
/// him first, draws two more when it bites: its damage and his pain (p_inter.c:894).
#[test]
fn the_genuine_bites_draw_for_the_shadow() {
    let g = golden();
    let bites = "20 1 100 100 16 18;28 2 100 100 18 20;36 3 100 64 20 24;50 1 64 64 27 29;\
        58 2 64 64 29 31;66 3 64 64 31 33;78 1 64 64 37 39;86 2 64 64 39 41;94 3 64 52 41 45;\
        104 1 52 52 46 48;112 2 52 52 48 50;120 3 52 20 50 54";
    let mut want = Vec::new();
    for item in ["SHADBITE", "SHADSPEC"] {
        want.push(format!("S {item} 1 2100"));
        want.extend(bites.split(';').map(|b| {
            let (capture, rest) = b.split_once(' ').expect("a capture");
            format!("M {item} {capture} S_SARG_ATK{rest}")
        }));
    }
    assert_eq!(g.bites, want);
}

/// The planted faults, each named for the genuine engine's variant it is the
/// port's form of (the C line of each is at its definition).
fn planted() -> [Vec<(String, Under)>; 2] {
    let lines = faults!(lines: Slime5 Slow73 Fast77 Stop74 Crush56 Drpun Close3 Close75 Sw29 Plat10
        Plat14 Perpdraw Stopany Lower19 Tex0 Lacbreak Copy59 Lacbound Maxint30 Side1 Swmode
        Lights104 Gun24 Minus1 Spechit1 Bloodx Ownsec Undo77 Flag9 Slot1 Landfit Plat14up Upabs
        Plasflash Plasdmg Plasfirst Key6 Cellclip Celldbl Babydbl Nodown Cellsw Packcell Gaveammo
        Skulldoor Skull27 Skull28 Heldskull Berserkx Inv1000 Invblink Strtoggle Berfist Bermid
        Invthrust Deadstr Deadmap Deadcmap Spawnceil Hangfloor Soulnull Zbelow Nopush Spawnfit
        Misspass Solidpass Twitch Plat20up Plasdown Chgdown);
    let floating = faults!(floating: Stepfloat Inflt Ceilfloat Zsnap Floatdist Dropfloat Floatup
        Airfrict Cacograv Teleflr Biteroll Headfast Floatrest Biteheight Infset Floatret Floatgate
        Killfloat Headface Headline Headsky Floatlow Nulltgt Slamdmg Nolook Walmomz Pickup Bounce
        Ceil Shotfly Soulnull Soulgrav Soulswp Splitstop Sawthrust Telemom Gibskull Deathturn
        Clipcheck Platkeep Clipheights Iterkeep Slamself Clipother PhaseClearsUnstaged
        MissileClearsUnstaged Maxradius Immune Cybcap Cybdead Cybface Deathexit Bossmap Bossany
        Bossalive Bossswap Bossnone Bosscorpse Bergive Berstr Berclamp Faceshadow Shadowmiss);
    [lines.into(), floating.into()]
}
/// The fault that plants `variant` on an item of `family`, if there is one.
/// `swbot` (p_switch.c:253) first differs at the capture D2NEP's refusal does not
/// reach, and `meat2h` (info.c:3778, a thing's height) has no fault.
fn fault_of(variant: &str, family: &str) -> Option<String> {
    let name = match variant {
        "e1text" | "keybox" | "swbot" | "meat2h" => return None,
        "swmode63" => "swmode",
        "retmap" => "bossmap",
        "soonalive" => "bossalive",
        "maxrad" => "maxradius",
        "press" => "nopush",
        name => name,
    };
    let floating = ["monsters", "shadow"].contains(&family) && variant != "press";
    Some(format!(
        "{}{name}",
        if floating { "floating::" } else { "" }
    ))
}

type Odd = (
    &'static str,
    &'static str,
    Option<(usize, SimError)>,
    Option<usize>,
);
/// Faulty plays that end early or build a state the DSIM49 reader refuses:
/// variant, item, refusal, first capture not read. The errors, their tics and the
/// captures not read are the port's own behaviour with a fault planted: no genuine row
/// holds them. Every other fault's play runs whole and is read whole.
const ODD: [Odd; 26] = [
    ("fast77", "CRUSH77", None, Some(62)),
    ("lacbound", "LACFAR", Some((25, NO_MODEL)), None),
    ("swmode", "D2BLUER", Some((24, TEXTURE)), None),
    ("berserkx", "BERSERK", None, Some(154)),
    ("inv1000", "INVUL", None, Some(161)),
    ("invblink", "INVUL", None, Some(923)),
    ("deadmap", "BERDIE", None, Some(162)),
    ("nopush", "HANGFALL", Some((17, VERTICAL)), Some(17)),
    ("nopush", "HANGCRSH", Some((26, VERTICAL)), Some(26)),
    ("plasdown", "PLASDIE", Some((160, WEAPON)), None),
    ("chgdown", "CHGDIE", Some((160, WEAPON)), None),
    ("walmomz", "SKULLWAL", None, Some(124)),
    ("soulgrav", "SKULLDIE", None, Some(122)),
    ("soulswp", "SKULLFRE", Some((411, BARREL)), Some(411)),
    ("bossmap", "BARONM8", Some((71, EXITED)), None),
    ("bossany", "BOSSE2M7", Some((133, EXITED)), None),
    ("bossalive", "BOSSDEAD", Some((230, EXITED)), None),
    ("soonalive", "BOSSSOON", Some((133, EXITED)), None),
    ("bossnone", "BOSSTWO", Some((131, EXITED)), None),
    ("cacograv", "FLTPUSH", None, Some(298)),
    ("killfloat", "FLTPUSH", None, Some(298)),
    (
        "floatgate",
        "FLTKEEP",
        Some((1697, freed(FreedReadKind::FloatTarget))),
        None,
    ),
    (
        "cybdead",
        "CYBFREE",
        Some((170, freed(FreedReadKind::FaceTarget))),
        None,
    ),
    ("berstr", "BERFULL", None, Some(84)),
    ("berclamp", "BERFULL", None, Some(10)),
    ("nulltgt", "FLTRISE", Some((71, NO_TARGET)), None),
];

/// The four of [`ODD`] refused in the tic that makes the variant's capture: every
/// capture they take equals the genuine engine's, and the variant's is never compared.
const REFUSED_BEFORE: [(&str, &str); 4] = [
    ("lacbound", "LACFAR"),
    ("plasdown", "PLASDIE"),
    ("chgdown", "CHGDIE"),
    ("nulltgt", "FLTRISE"),
];

/// With each variant's fault planted the port first differs from the genuine
/// engine at the variant's capture and there equals the variant, or, for
/// [`REFUSED_BEFORE`], refuses the tic before that capture; so the comparison can
/// fail at every rule the items show.
#[test]
#[ignore = "needs EPISODE2_ITEM_INPUTS from tools/reference/episode2_item_goldens.py --inputs DIR"]
fn every_planted_fault_is_caught_or_refused_by_its_variants_capture() {
    let g = golden();
    let [lines, floating] = planted();
    let mut plays: Vec<(String, &Variant)> = (g.variants.iter())
        .filter_map(|v| Some((fault_of(&v.name, &g.item(&v.item).family)?, v)))
        .collect();
    // The clear of the W1 line a monster crosses when the player's shot or a missile wakes it
    // outside its own turn (p_inter.c:912-914, p_spec.c:579-583), left out where it is applied.
    for (name, item) in [("phase", "WAKEHIT"), ("missile", "WAKEROCK")] {
        let v = (g.variants.iter()).find(|v| v.name == "platkeep" && v.item == item);
        plays.push((format!("floating::{name}clearsunstaged"), v.expect(item)));
    }
    let find = |name: &str| match name.strip_prefix("floating::") {
        Some(n) => floating.iter().find(|f| f.0 == n),
        None => lines.iter().find(|f| f.0 == name),
    };
    let before = |v: &Variant| REFUSED_BEFORE.contains(&(v.name.as_str(), v.item.as_str()));
    for (name, item) in REFUSED_BEFORE {
        let v = (g.variants.iter()).find(|v| v.name == name && v.item == item);
        let odd = ODD.iter().find(|o| o.0 == name && o.1 == item);
        let refused = odd.and_then(|o| o.2).expect("a refusal").0;
        assert_eq!(Some(refused + 1), v.expect(name).first, "{name}");
    }
    let wrong = each(plays.len(), |i| {
        let (name, v) = &plays[i];
        let (_, under) = find(name).unwrap_or_else(|| panic!("no fault {name}"));
        let mut p = None;
        under(&mut || p = Some(play(g.item(&v.item), 0)));
        let (p, k) = (p.expect("a play"), v.first.expect("a differing capture"));
        let odd = ODD.iter().find(|o| o.0 == v.name && o.1 == v.item);
        let (refusal, unread) = odd.map_or((None, None), |o| (o.2, o.3));
        let equal = match p.digests.get(k) {
            Some(d) => *d == v.digest,
            None => before(v),
        };
        let difference = (!before(v)).then_some(k);
        let what = (p.refusal, p.unread, p.difference);
        (what != (refusal, unread, difference) || !equal)
            .then(|| format!("(\"{}\", \"{}\", {what:?}) k {k} {equal}", v.name, v.item))
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
    for (list, prefix) in [(&lines, ""), (&floating, "floating::")] {
        for f in list {
            let name = format!("{prefix}{}", f.0);
            assert!(plays.iter().any(|p| p.0 == name), "{name} is not planted");
        }
    }
    let swbot = g
        .variants
        .iter()
        .find(|v| v.name == "swbot")
        .expect("swbot");
    assert_eq!(swbot.first, refused("D2NEP").map(|r| r.0 + 1));
    eprintln!("{} faulty plays caught", plays.len());
}

/// The boss items' `A_BossDeath` results in call order (0 not map 8, 1 no live
/// player, 2 another boss alive, 3 the tag 666 floor, 4 not the episode's boss, 5
/// the exit; p_enemy.c:1627-1755), which no capture's digest holds, and the exit:
/// `G_ExitLevel` (g_game.c:1002-1006) ends the level at the last capture, with
/// BOSSLATE's player killed later in that tic, and the next tic is refused.
#[test]
#[ignore = "needs EPISODE2_ITEM_INPUTS from tools/reference/episode2_item_goldens.py --inputs DIR"]
fn the_boss_deaths_and_exits_follow_the_episode() {
    let g = golden();
    for (name, results, dead) in [
        ("BOSSE2M8", &[5][..], Some(false)),
        ("BOSSE2M7", &[0], None),
        ("BARONM8", &[4], None),
        ("BOSSDEAD", &[1], None),
        ("BOSSLATE", &[5], Some(true)),
        ("BOSSSOON", &[1], None),
        ("BOSSTWO", &[2, 5], Some(false)),
        ("BOSSRET", &[5], Some(false)),
        ("CYBE1M8", &[4], None),
        ("BOSSE1M8", &[3], None),
    ] {
        let item = g.item(name);
        let (mut s, commands) = level(item);
        let mut seen = Vec::new();
        for c in &commands[..item.captures.len() - 1] {
            step(&mut s, *c).expect(name);
            let mut exit = false;
            for e in s.events() {
                match e {
                    Event::Mover(MoverEvent::Exit { secret }) => exit = !secret,
                    Event::Mover(MoverEvent::BossDeath { outcome, .. }) => {
                        assert_eq!(exit, *outcome == 5, "{name}: the exit first");
                        seen.push(*outcome);
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(seen, results, "{name}");
        let finish = s.level_finish().expect(name);
        assert_eq!(finish.map, item.map, "{name}");
        assert_eq!(finish.exit, dead.map(|_| LevelExit::Normal), "{name}");
        if let Some(dead) = dead {
            assert_eq!(finish.player_dead, dead, "{name}");
            let next = commands.get(item.captures.len() - 1).copied();
            let next = step(&mut s, next.unwrap_or_default());
            assert_eq!(next, Err(SimError::LevelExited), "{name}");
        }
    }
}

/// A player killed with the plasma rifle ready drops it through its down state
/// (`P_DropWeapon`, p_pspr.c:265-270), which the `Died` event names. No digest
/// holds that event, but the DSIM49 reader compares it with the weapon's state: it
/// reads PLASDIE and CHGDIE whole (the comparison above) and refuses the death
/// capture with the pistol's down state named instead.
#[test]
#[ignore = "needs EPISODE2_ITEM_INPUTS from tools/reference/episode2_item_goldens.py --inputs DIR"]
fn the_reader_refuses_a_death_that_names_another_weapons_state() {
    use crate::lines::{Fault, with_fault};
    let g = golden();
    let p = with_fault(Fault::Diedrifle, || play(g.item("PLASDIE"), 0));
    assert_eq!((p.refusal, p.difference, p.unread), (None, None, Some(161)));
}

/// A level of a two-level item: its `L` row and captures.
struct Level {
    map: u8,
    tic: usize,
    gametic: u64,
    p_random: u8,
    /// `attackdown` and `usedown` after the intermission (wi_stuff.c:1470-1498).
    latches: (bool, bool),
    captures: Vec<String>,
}
/// Plays `item` over its exit: the second level starts with the first's
/// [`Simulation::level_finish`] and the genuine latches, `plant` changes its player.
fn carried(
    item: &Item,
    levels: &[Level],
    plant: impl Fn(&mut Simulation, &Simulation),
) -> Vec<String> {
    let take = |s: &Simulation| {
        let snap = s.snapshot();
        assert_eq!(read(&snap.canonical_bytes()), Ok(49), "tic {}", s.tic());
        digest(&snap)
    };
    let (mut s, commands) = level(item);
    let mut out = vec![take(&s)];
    let exit = levels[0].captures.len() - 1;
    for c in &commands[..exit] {
        step(&mut s, *c).expect("a tic of the first level");
        out.push(take(&s));
    }
    assert_eq!(
        step(&mut s, commands[exit]),
        Err(SimError::LevelExited),
        "the exit"
    );
    let mut start = s.level_finish().expect("finish").carried.expect("alive");
    let next = &levels[1];
    assert_eq!(start.p_random, next.p_random);
    (start.attack_down, start.use_down) = next.latches;
    let (start, table) = (LevelStart::Carried(start), textures(&item.wads, input));
    let (mut t, _) = load(item, next.map, start, next.gametic, table);
    plant(&mut t, &s);
    out.push(take(&t));
    for c in &commands[next.tic..][..next.captures.len() - 1] {
        step(&mut t, *c).expect("a tic of the second level");
        out.push(take(&t));
    }
    out
}

/// The player leaves E2M1 with invulnerability, strength, the blue skull and the
/// plasma rifle and plays E2M2 with what `G_PlayerFinishLevel` kept
/// (g_game.c:779-792): both levels equal the genuine engine at every capture, in
/// registered and retail, and a port that keeps strength (`keepstr`, 785) or the
/// keys (`keepcard`, 786) is caught at the variant's capture.
#[test]
#[ignore = "needs EPISODE2_ITEM_INPUTS from tools/reference/episode2_item_goldens.py --inputs DIR"]
fn a_level_exit_carries_what_the_genuine_engine_carries() {
    let all = rows("episode2_carry_state.txt", "DOOM-EPISODE2-CARRY-STATE-v1");
    for (name, retail) in [("CARRY", false), ("CARRYR", true)] {
        let of = |kind: &str| -> Vec<&Vec<String>> {
            let at = 1 + usize::from(kind == "V");
            all.iter()
                .filter(|f| f[0] == kind && f[at] == name)
                .collect()
        };
        let i = of("I")[0];
        assert_eq!(mode(&i[2]) == GameMode::Retail, retail);
        let item = Item {
            name: name.to_owned(),
            family: String::new(),
            mode: mode(&i[2]),
            episode: 2,
            map: 1,
            skill: SKILLS[i[3].parse::<usize>().unwrap()],
            wads: i[7].split(';').map(str::to_owned).collect(),
            map_sha256: String::new(),
            run_captures: 0,
            captures: Vec::new(),
        };
        let mut levels: Vec<Level> = (of("L").iter())
            .map(|f| Level {
                map: f[3].parse().unwrap(),
                tic: f[4].parse().unwrap(),
                gametic: f[5].parse().unwrap(),
                p_random: f[6].parse().unwrap(),
                latches: (f[7] == "1", f[8] == "1"),
                captures: Vec::new(),
            })
            .collect();
        for f in of("C") {
            levels[f[2].parse::<usize>().unwrap()]
                .captures
                .push(f[4].clone());
        }
        let want: Vec<String> = levels.iter().flat_map(|l| l.captures.clone()).collect();
        assert_eq!((levels[0].captures.len(), want.len()), (102, 142));
        assert_eq!(carried(&item, &levels, |_, _| {}), want, "{name}");
        assert_eq!(of("V").len(), 2);
        for v in of("V") {
            let got = carried(&item, &levels, |now, before| {
                let was = before.original_player.as_ref().and_then(|p| p.powers);
                let was = was.expect("powers");
                let now = now.original_player.as_mut();
                let now = now.and_then(|p| p.powers.as_mut()).expect("powers");
                match v[1].as_str() {
                    "keepstr" => now.powers[1] = was.powers[1],
                    _ => now.cards = was.cards,
                }
            });
            assert_eq!((v[3].as_str(), v[4].as_str()), ("1", "0"));
            let first = got.iter().zip(&want).position(|(a, b)| a != b);
            assert_eq!((first, &got[102]), (Some(102), &v[5]), "{name} {}", v[1]);
        }
        eprintln!("{name}: {} captures equal", want.len());
    }
}

/// The DSIM49 reader reads every capture as the independent encoder writes it
/// from the genuine engine's dumps, the refused items' later captures included, and
/// gives back its bytes, whose digest is the golden's; it refuses one with its version
/// word changed, cut or lengthened.
#[test]
#[ignore = "needs EPISODE2_ITEM_CAPTURES from tools/reference/episode2_item_goldens.py --emit DIR"]
fn the_reader_reads_every_genuine_capture() {
    let dir = std::env::var_os("EPISODE2_ITEM_CAPTURES").expect("EPISODE2_ITEM_CAPTURES");
    let (dir, g) = (Path::new(&dir), golden());
    let carry = rows("episode2_carry_state.txt", "DOOM-EPISODE2-CARRY-STATE-v1");
    let level = |name: &str| -> Vec<String> {
        let of = carry.iter().filter(|f| f[0] == "C" && f[1] == name);
        of.map(|f| f[4].clone()).collect()
    };
    let levels = ["CARRY", "CARRYR"].map(|n| (n, level(n)));
    let items = g.items.iter().map(|i| (i.name.as_str(), &i.captures));
    let mut files = Vec::new();
    for (name, captures) in items.chain(levels.iter().map(|(n, c)| (*n, c))) {
        let of = |j: usize| dir.join(name).join(format!("{j:05}.bin"));
        files.extend(captures.iter().enumerate().map(|(j, d)| (of(j), d)));
    }
    assert_eq!(files.len(), 33_953);
    let refused = read_files(dir, &files);
    assert!(
        refused.is_empty(),
        "{} refused: {:?}",
        refused.len(),
        refused[0]
    );
}
