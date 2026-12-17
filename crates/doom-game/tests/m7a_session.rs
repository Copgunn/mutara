//! The episode session (`Configuration::EpisodeSession`, `Session::new_episode`) against the
//! genuine linuxdoom-1.10 Episode 2 session goldens (`tests/reference/m7a_session.txt` and
//! `tests/reference/m7a_session/`, written by `tools/reference/m7a_session_goldens.py` from the
//! genuine engine and the independent DSIM48 encoder; no Rust output feeds an expectation).
//!
//! The inputs are generated, never committed: `python3 tools/reference/e2_wad.py --out DIR` and
//! `python3 tools/reference/m7a_session_wad.py --out DIR`, then `M7A_SESSION_INPUTS=DIR`. Every
//! test here is ignored without it.
//!
//! Every tic: the G row (game state, `gameaction`, the episode, map, `leveltime`, `gametic`,
//! `levelstarttic`, both random indices, the cumulative draws, `secretexit`, `paused`, loads and
//! wipes), the C row (the player; outside a level the finished one), the I row (`wminfo`, `epsd`
//! included) and the J row (the wi_stuff.c statics and the nine `ANIM_LEVEL` counters). After every
//! tic in a level, the level's DSIM48 digest against the golden capture of that session tic (the
//! state after it; a later level's capture 0, its state before its first tic, is inside the load
//! tic and not seen by the session). BOSSE2M8 and BOSSE8R stop at the victory tic 133 with the
//! typed refusal of the Episode 2 finale (`FinaleRefusal::Episode(2)`), which a later step builds.
mod m6a;

use doom_game::session::demo::SessionDemo;
use doom_game::session::finale::FinaleRefusal;
use doom_game::session::finale_melt::{Configuration, FinaleMeltTicKind as Kind};
use doom_game::session::state::DsesError;
use doom_game::session::state_v4::SessionStateV4;
use doom_game::session::state_v5::SessionStateV5;
use doom_game::session::{
    ModeSetting, PlantedFault, Session, SessionData, SessionMode, SessionSettings, SessionWitness,
    StartError,
};
use doom_render::{
    Frame, GameState, SessionDisplayStateV5, SessionDisplayStateV6, StateDecodeError,
};
use doom_sim::{GameParameters, PlayerBodyState, PlayerSlot, Snapshot, StateField, TicCommand};
use doom_test_evidence::sha256;
use m6a::{Rows, int, list};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

/// The WADs between an item's IWAD and `e2_gfx.wad` (`e2_wad.WADSET`).
const WADSET: [&str; 4] = [
    "tests/reference/m5b_gfx.wad",
    "tests/reference/m5c_sfx.wad",
    "tests/reference/m6a_wads/m6a_gfx.wad",
    "tests/reference/m6a_wads/m6a_music.wad",
];
/// The items and their IWAD groups (`e2_wad.ITEMS`, `m7a_session_wad.ITEMS`).
const ITEMS: [(&str, &str); 11] = [
    ("E2START", "start"),
    ("E2STARTR", "start"),
    ("SWBLUE", "epi"),
    ("SWBLUER", "epi"),
    ("CHAIN2", "epi"),
    ("CHAIN2S", "m7sky"),
    ("CHAIN2R", "m7sky"),
    ("SECRET2", "epi"),
    ("PAUSE2", "m7pse"),
    ("BOSSE2M8", "boss"),
    ("BOSSE8R", "boss"),
];
/// The tic at which the two E2M8 items stop: the victory, whose Episode 2 finale is not built.
const VICTORY_TIC: usize = 133;

fn inputs() -> PathBuf {
    PathBuf::from(std::env::var_os("M7A_SESSION_INPUTS").expect("M7A_SESSION_INPUTS"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(m6a::root(&format!("tests/reference/{path}")))
        .expect(path)
        .replace("\r\n", "\n")
}

/// The item's `I` row of `m7a_session.txt`.
fn index_row(name: &str) -> BTreeMap<String, String> {
    let rows = Rows::parse(&read("m7a_session.txt"));
    let row = rows.of("I").iter().find(|r| r["item"] == name);
    row.unwrap_or_else(|| panic!("I row {name}")).clone()
}

/// The genuine session stream (the `rows_as` twin's for CHAIN2R and BOSSE8R).
fn stream(name: &str) -> Rows {
    let twin = &index_row(name)["rows_as"];
    Rows::parse(&read(&format!("m7a_session/{twin}.session")))
}

/// The golden DSIM48 digest of each session tic in a level: the last capture of that tic (the
/// state after it), with its level and capture; and the count of every capture.
fn captures(name: &str) -> (BTreeMap<i64, (i64, i64, String)>, usize) {
    let text = read(&format!("m7a_session/{name}.dsim48"));
    let mut out = BTreeMap::new();
    let mut count = 0;
    for f in text.lines().filter(|l| l.starts_with("C,")).map(|l| {
        let f: Vec<&str> = l.split(',').collect();
        (
            f[1].parse().unwrap(),
            f[2].parse().unwrap(),
            f[3].parse().unwrap(),
            f[4].to_owned(),
        )
    }) {
        out.insert(f.2, (f.0, f.1, f.3));
        count += 1;
    }
    (out, count)
}

/// The item's session data (episode 2, its mode forced), commands, map, skill and parameters.
fn item(
    name: &str,
) -> (
    Arc<SessionData>,
    Vec<TicCommand>,
    SessionSettings,
    GameParameters,
) {
    let group = ITEMS.iter().find(|i| i.0 == name).expect("an item").1;
    let dir = inputs();
    let files: Vec<Vec<u8>> = std::iter::once(dir.join(format!("{group}.wad")))
        .chain(WADSET.iter().map(|w| m6a::root(w)))
        .chain([dir.join("e2_gfx.wad")])
        .map(|p| std::fs::read(&p).unwrap_or_else(|e| panic!("{p:?}: {e}")))
        .collect();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let lmp_name = format!("{name}.lmp");
    let lmp = std::fs::read(dir.join(&lmp_name)).expect("demo");
    assert_eq!(lmp[2], 2, "{name}: an episode 2 demo");
    let mode = match index_row(name)["mode"].as_str() {
        "registered" => SessionMode::Registered,
        "retail" => SessionMode::Retail,
        m => panic!("mode {m}"),
    };
    let data = SessionData::load_episode(&refs, &[(&lmp_name, &lmp)], ModeSetting::Force(mode), 2)
        .expect("session data");
    // The wire 29 reader reads the header and commands; the episode byte is the session's.
    let mut header = lmp.clone();
    header[2] = 1;
    let (demo, parameters) = SessionDemo::parse_v4(&header).expect("the demo");
    let settings = SessionSettings {
        map: demo.map,
        skill: demo.skill,
        screenblocks: 10,
    };
    (Arc::new(data), demo.commands, settings, parameters)
}

/// The DSIM48 state digest (as doom-sim's `wire32_genuine_tests`).
fn digest(s: &Snapshot) -> String {
    assert_eq!(s.version(), 48, "a policy 32 capture");
    let framed = |out: &mut Vec<u8>, p: &str, v: &[u8]| {
        out.extend((p.len() as u32).to_le_bytes());
        out.extend(p.as_bytes());
        out.extend((v.len() as u64).to_le_bytes());
        out.extend(v);
    };
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(48_u32.to_le_bytes());
    body.extend((s.fields().filter(kept).count() as u64).to_le_bytes());
    for f in s.fields().filter(kept) {
        framed(&mut body, f.path(), f.value());
    }
    for f in s
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}

fn check(
    row: Option<&BTreeMap<String, String>>,
    kind: &str,
    got: &[(&str, i64)],
) -> Result<(), String> {
    let row = row.ok_or(format!("{kind}: no genuine row"))?;
    match got.iter().find(|(n, v)| int(row, n) != *v) {
        Some((n, v)) => Err(format!("{kind} {n} {v} genuine {}", row[*n])),
        None => Ok(()),
    }
}

/// The C row's columns (as `wire29_session.rs`'s `player`).
fn player(s: &Session) -> Vec<(&'static str, i64)> {
    let (l, outside) = (s.level(), s.gamestate() != GameState::Level);
    let one = PlayerSlot::One;
    let (p, armor) = (
        l.original_player(one).unwrap(),
        l.original_player_armor(one).unwrap(),
    );
    let w = l.original_player_weapons(one).unwrap().unwrap();
    let (pw, pick) = (
        l.original_player_powers(one).unwrap(),
        l.original_player_pickups(one).unwrap(),
    );
    let finish = l.level_finish().unwrap();
    let keep = i64::from(!outside);
    let state = match (p.state, finish.reborn) {
        (PlayerBodyState::Live, _) => 0,
        (PlayerBodyState::Dead, false) => 1,
        (PlayerBodyState::Dead, true) => 2,
    };
    let cards: i64 = (pw.cards.iter().enumerate())
        .map(|(k, c)| i64::from(*c) << k)
        .sum();
    let max = |v: i64| v << u32::from(w.backpack);
    let pwr = |k: usize| i64::from(pw.powers[k]) * keep;
    let mut m = vec![
        ("playerstate", state),
        ("health", i64::from(p.health)),
        ("armorpoints", i64::from(armor.points)),
        ("armortype", i64::from(armor.kind.wire_id())),
        ("readyweapon", w.ready as i64),
        ("pendingweapon", w.pending.map_or(10, |x| x as i64)),
        ("weaponowned", i64::from(w.owned)),
        ("ammo0", i64::from(w.bullets)),
        ("ammo1", i64::from(w.shells)),
        ("ammo2", i64::from(w.cells)),
        ("ammo3", i64::from(w.rockets)),
        ("maxammo0", max(200)),
        ("maxammo1", max(50)),
        ("maxammo2", max(300)),
        ("maxammo3", max(50)),
        ("backpack", i64::from(w.backpack)),
        ("cards", cards * keep),
        ("pw0", pwr(0)),
        ("pw1", pwr(1)),
        ("pw2", pwr(2)),
        ("pw3", pwr(3)),
        ("pw4", pwr(4)),
        ("pw5", pwr(5)),
        ("cheats", 0),
        (
            "killcount",
            i64::from(l.level_statistics().unwrap().single_player_kill_count),
        ),
        ("itemcount", i64::from(pick.item_count)),
        (
            "secretcount",
            i64::from(l.original_player_secret_count().unwrap()),
        ),
        ("refire", i64::from(w.refire)),
        ("damagecount", i64::from(p.damage_count) * keep),
        ("bonuscount", i64::from(pick.bonus_count) * keep),
        ("didsecret", i64::from(s.didsecret())),
    ];
    if outside {
        let c = s.carried().unwrap();
        m.extend([
            ("attackdown", i64::from(c.latches.attackdown)),
            ("usedown", i64::from(c.latches.usedown)),
            ("viewheight", i64::from(c.viewheight)),
            ("deltaviewheight", i64::from(c.deltaviewheight)),
        ]);
    } else {
        let snap = || {
            (l.snapshot().fields())
                .any(|f| f.path() == "original_player.0.use_down" && f.value() == [1])
        };
        let v = s.display().level_view().unwrap();
        m.extend([
            ("attackdown", i64::from(w.attack_down)),
            (
                "usedown",
                i64::from(finish.carried.map_or_else(snap, |c| c.use_down)),
            ),
            ("viewheight", i64::from(v.viewheight)),
            ("deltaviewheight", i64::from(v.deltaviewheight)),
        ]);
    }
    m
}

/// The G, C, I and J rows of tic `tic`.
fn tic_rows(
    s: &Session,
    g: &Rows,
    tic: i64,
    draws: &[i64; 4],
    counts: [i64; 2],
) -> Result<(), String> {
    let at = |k: &str| g.at(k, tic);
    let state = [GameState::Level, GameState::Intermission, GameState::Finale]
        .iter()
        .position(|x| *x == s.gamestate())
        .unwrap() as i64;
    let lv = s.level();
    check(
        at("G"),
        "G",
        &[
            ("gamestate", state),
            ("gameaction", i64::from(s.gameaction())),
            ("episode", i64::from(s.data().episode())),
            ("map", i64::from(s.map())),
            ("leveltime", lv.tic() as i64),
            ("gametic", s.gametic() as i64),
            ("levelstarttic", s.levelstarttic() as i64),
            ("prndindex", i64::from(lv.rng().indices()[0])),
            ("rndindex", i64::from(s.display().random_index())),
            ("snd_draws", draws[0]),
            ("st_draws", draws[1]),
            ("wipe_draws", draws[2]),
            ("wi_draws", draws[3]),
            ("fin_draws", 0),
            ("other_draws", 0),
            ("wipegamestate", state),
            ("secretexit", i64::from(s.secretexit())),
            ("paused", i64::from(s.paused())),
            ("loads", counts[0]),
            ("wipes", counts[1]),
        ],
    )?;
    if at("C").is_some() {
        check(at("C"), "C", &player(s))?;
    }
    if at("F").is_some() {
        return Err("a genuine F row".into());
    }
    if at("I").is_none() {
        return match state {
            1 => Err("no genuine I row in the intermission".into()),
            _ => Ok(()),
        };
    }
    let (w, wi, p) = (s.wminfo(), s.intermission(), &s.wminfo().plyr);
    check(
        at("I"),
        "I",
        &[
            ("epsd", i64::from(w.epsd)),
            ("last", i64::from(w.last)),
            ("next", i64::from(w.next)),
            ("maxkills", i64::from(w.maxkills)),
            ("maxitems", i64::from(w.maxitems)),
            ("maxsecret", i64::from(w.maxsecret)),
            ("partime", i64::from(w.partime)),
            ("didsecret", i64::from(w.didsecret)),
            ("skills", i64::from(p.skills)),
            ("sitems", i64::from(p.sitems)),
            ("ssecret", i64::from(p.ssecret)),
            ("stime", i64::from(p.stime)),
        ],
    )?;
    check(
        at("J"),
        "J",
        &[
            ("state", i64::from(wi.state)),
            ("acceleratestage", i64::from(wi.acceleratestage)),
            ("cnt", i64::from(wi.cnt)),
            ("bcnt", i64::from(wi.bcnt)),
            ("firstrefresh", i64::from(wi.firstrefresh)),
            ("sp_state", i64::from(wi.sp_state)),
            ("cnt_kills", i64::from(wi.cnt_kills)),
            ("cnt_items", i64::from(wi.cnt_items)),
            ("cnt_secret", i64::from(wi.cnt_secret)),
            ("cnt_time", i64::from(wi.cnt_time)),
            ("cnt_par", i64::from(wi.cnt_par)),
            ("cnt_pause", i64::from(wi.cnt_pause)),
            ("nanims", 9),
        ],
    )?;
    let j = at("J").unwrap();
    let ctr: Vec<i64> = wi.anims[..9].iter().map(|a| i64::from(a.ctr)).collect();
    let next: Vec<i64> = wi.anims[..9].iter().map(|a| i64::from(a.nexttic)).collect();
    if ctr != list(j, "anim_ctr") || next != list(j, "anim_nexttic") {
        return Err(format!(
            "J anims {ctr:?} {next:?} genuine {} {}",
            j["anim_ctr"], j["anim_nexttic"]
        ));
    }
    Ok(())
}

/// One drive of an item: the first differing row, the first differing level capture (level,
/// capture, the port's digest), the tics run, the captures compared and the refusal.
#[derive(Debug, Default)]
struct Drive {
    row: Option<(i64, String)>,
    capture: Option<(i64, i64, String)>,
    tics: usize,
    captures: usize,
    refusal: Option<(usize, SessionWitness)>,
    restores: usize,
}

/// Saves `s` as `DSES` 5, decodes it, restores it over `data` and checks the restored session
/// saves the same bytes.
fn round_trip(s: &Session, data: &Arc<SessionData>) -> Session {
    let bytes = s.save_v5().expect("saveable").encode();
    let decoded = SessionStateV5::decode(&bytes).expect("decodes");
    let r = Session::restore_v5(data.clone(), &decoded, s.level().clone()).expect("restores");
    assert_eq!(
        r.save_v5().expect("saveable").encode(),
        bytes,
        "tic {}",
        s.gametic()
    );
    r
}

fn drive(name: &str, fault: Option<PlantedFault>, restore: bool) -> Drive {
    let (data, cmds, settings, parameters) = item(name);
    let g = stream(name);
    let (want, _) = captures(name);
    let mut s = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
    assert_eq!(s.configuration(), Configuration::EpisodeSession);
    if let Some(f) = fault {
        s.plant_fault(f);
    }
    let mut d = Drive::default();
    let (mut draws, mut counts) = ([0i64; 4], [1i64, 0]);
    let compare = |d: &mut Drive, tic: i64, got: String| match want.get(&tic) {
        Some((_, _, w)) if *w == got => d.captures += 1,
        Some((l, c, _)) => {
            d.capture.get_or_insert((*l, *c, got));
        }
        None => {
            d.capture
                .get_or_insert((-1, tic, format!("no golden capture at tic {tic}")));
        }
    };
    compare(&mut d, -1, digest(&s.level().snapshot()));
    let mut unseen = Frame::new();
    for (t, &cmd) in cmds.iter().enumerate() {
        if restore {
            s = round_trip(&s, &data);
            d.restores += 1;
        }
        let r = match s.tic_finale_and_melt(cmd) {
            Ok(r) => r,
            Err(e) => {
                d.refusal = Some((t, e.witness));
                break;
            }
        };
        let tic = t as i64;
        let level = matches!(r.kind, Kind::Level | Kind::Load { .. });
        counts[0] += i64::from(matches!(r.kind, Kind::Load { .. }));
        counts[1] += i64::from(r.wiped);
        let add = [
            i64::from(r.sound.sound.draws),
            i64::from(level),
            320 * i64::from(r.wiped),
            i64::from(r.wi_draws),
        ];
        (0..4).for_each(|k| draws[k] += add[k]);
        if let (None, Err(e)) = (&d.row, tic_rows(&s, &g, tic, &draws, counts)) {
            d.row = Some((tic, e));
        }
        if level {
            compare(&mut d, tic, digest(&s.level().snapshot()));
        }
        while s.melt_in_progress() {
            if restore {
                // A melt in progress is saved and restored too.
                s = round_trip(&s, &data);
                d.restores += 1;
            }
            s.melt_step(&mut unseen).expect("a melt step");
        }
        d.tics += 1;
    }
    d
}

/// The genuine captures the session sees: every one but a later level's capture 0.
fn seen_captures(name: &str) -> usize {
    let (_, count) = captures(name);
    let later = Rows::parse(&read("m7a_session.txt"))
        .of("L")
        .iter()
        .filter(|r| r["item"] == name && int(r, "level") > 0)
        .count();
    count - later
}

/// Every item through the episode session equals the genuine session stream at every tic and the
/// DSIM48 golden at every capture the session sees, up to the end of the demo or, for the two E2M8
/// items, up to the victory tic, refused with the Episode 2 finale.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_episode_session_equals_every_genuine_session_stream() {
    let (mut tics, mut caps) = (0, 0);
    for (name, _) in ITEMS {
        let d = drive(name, None, false);
        let i = index_row(name);
        assert_eq!((&d.row, &d.capture), (&None, &None), "{name}");
        let all = usize::try_from(int(&i, "tics")).unwrap();
        if name.starts_with("BOSSE") {
            assert_eq!(d.tics, VICTORY_TIC, "{name}");
            assert_eq!(
                d.refusal,
                Some((
                    VICTORY_TIC,
                    SessionWitness::Finale(FinaleRefusal::Episode(2))
                )),
                "{name}"
            );
        } else {
            assert_eq!((d.tics, &d.refusal), (all, &None), "{name}");
        }
        assert_eq!(d.captures, seen_captures(name), "{name}: captures");
        eprintln!(
            "{name}: {} tics, {} captures, refusal {:?}",
            d.tics, d.captures, d.refusal
        );
        (tics, caps) = (tics + d.tics, caps + d.captures);
    }
    eprintln!(
        "episode session: {} items, {tics} tics, {caps} captures",
        ITEMS.len()
    );
}

/// CHAIN2 and SECRET2 saved as `DSES` 5, decoded and restored before every tic: the restored
/// sessions follow the genuine streams and captures exactly as the uninterrupted one.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn a_session_restored_before_every_tic_follows_the_genuine_session() {
    for name in ["CHAIN2", "SECRET2", "PAUSE2"] {
        let d = drive(name, None, true);
        assert_eq!(
            (&d.row, &d.capture, &d.refusal),
            (&None, &None, &None),
            "{name}"
        );
        assert!(d.restores > d.tics, "{name}: every tic and melt step");
        eprintln!("{name}: {} restores over {} tics", d.restores, d.tics);
    }
}

/// The planted faults of the chain are caught where the altered genuine engines of
/// `tools/reference/m7a_session_goldens.py` and `e2_goldens.py` first differ (`V` rows).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_chains_planted_faults_are_caught_at_the_variants_places() {
    let v = Rows::parse(&read("m7a_session.txt"));
    let place = |variant: &str, item: &str| {
        let r = v
            .of("V")
            .iter()
            .find(|r| r["variant"] == variant && r["item"] == item);
        r.unwrap_or_else(|| panic!("V {variant} {item}")).clone()
    };
    // Session-stream places: the first differing row, at the row kind and tic the V row names.
    for (variant, item, fault) in [
        ("parsrow", "CHAIN2", PlantedFault::EpisodeOnePars),
        ("parsrow", "SECRET2", PlantedFault::EpisodeOnePars),
        ("victory8", "BOSSE2M8", PlantedFault::VictoryAsIntermission),
        ("epsd", "CHAIN2", PlantedFault::EpisodeZero),
    ] {
        let p = place(variant, item);
        let (kind, tic) = p["genuine_row"].split_once(':').unwrap();
        let tic: i64 = tic.parse().unwrap();
        let d = drive(item, Some(fault), false);
        let found = match (&d.row, &d.refusal) {
            (Some((t, e)), _) => (*t, e.clone()),
            (None, Some((t, w))) => (*t as i64, format!("refused: {w:?}")),
            _ => panic!("{variant} on {item}: not caught"),
        };
        assert_eq!(found.0, tic, "{variant} on {item}: {}", found.1);
        assert!(
            found.1.starts_with(kind) || found.1.starts_with("refused"),
            "{variant} on {item}: {}",
            found.1
        );
        eprintln!(
            "planted {variant}: {item} caught at {kind}:{tic} ({})",
            found.1
        );
    }
    // DSIM48 places (level:capture and the variant's digest).
    for (variant, item, fault) in [
        ("pause_keep", "PAUSE2", PlantedFault::PauseKeep),
        ("e2next", "SECRET2", PlantedFault::SecretReturnToFour),
    ] {
        let p = place(variant, item);
        let (l, c) = p["dsim48_place"].split_once(':').unwrap();
        let (l, c): (i64, i64) = (l.parse().unwrap(), c.parse().unwrap());
        let d = drive(item, Some(fault), false);
        let got = d
            .capture
            .clone()
            .unwrap_or_else(|| panic!("{variant}: {d:?}"));
        if c == 0 && l > 0 {
            // A later level's capture 0 is inside the load tic: the session's first view of the
            // level is its capture 1, which the variant's other map makes differ too.
            assert_eq!((got.0, got.1), (l, 1), "{variant} on {item}: {got:?}");
        } else {
            assert_eq!(
                got,
                (l, c, p["dsim48_variant_sha256"].clone()),
                "{variant} on {item}"
            );
        }
        eprintln!(
            "planted {variant}: {item} caught at DSIM48 {}:{} (row {:?})",
            got.0, got.1, d.row
        );
    }
}

/// `DSES` 5 and `DDSP` 6 (Rust-only safety): round trips; every out-of-domain field refused;
/// versions 4 and 5, and `DDSP` 5 and 6, refusing each other; the configurations and the data's
/// episode kept apart.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn dses_version_5_and_ddsp_version_6_readers() {
    let (data, cmds, settings, parameters) = item("CHAIN2");
    let mut s = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
    assert!(matches!(
        Session::new_episode(data.clone(), settings, parameters, 1),
        Err(StartError::Domain)
    ));
    assert!(matches!(
        Session::new_finale_and_melt_wire29(data.clone(), settings, parameters),
        Err(StartError::Domain)
    ));
    assert!(matches!(
        s.save_v4(),
        Err(DsesError::Configuration(Configuration::EpisodeSession))
    ));
    for &c in &cmds[..100] {
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
    }
    assert_eq!(s.gamestate(), GameState::Intermission);
    let state = s.save_v5().expect("saveable");
    let bytes = state.encode();
    assert_eq!(SessionStateV5::decode(&bytes).expect("decodes"), state);
    assert!(matches!(
        SessionStateV4::decode(&bytes),
        Err(DsesError::Version(5))
    ));
    let mut v4 = bytes.clone();
    v4[4] = 4;
    assert!(matches!(
        SessionStateV5::decode(&v4),
        Err(DsesError::Version(4))
    ));
    // The episode byte (offset 14): 2 only.
    for e in [0u8, 1, 3, 255] {
        let mut b = bytes.clone();
        b[14] = e;
        assert!(
            matches!(SessionStateV5::decode(&b), Err(DsesError::Value("episode"))),
            "{e}"
        );
    }
    // The fields of the chain, each against its rule.
    let refused = |f: &dyn Fn(&mut SessionStateV5), why: &str| {
        let mut x = state.clone();
        f(&mut x);
        let e = x.check().expect_err(why);
        assert_eq!(format!("{e:?}"), why, "{why}");
        assert!(SessionStateV5::decode(&x.encode()).is_err(), "{why}");
    };
    refused(&|x| x.base.wminfo.epsd = 0, "Inconsistent(\"wminfo map\")");
    refused(&|x| x.base.wminfo.next = 2, "Inconsistent(\"wminfo next\")");
    refused(
        &|x| x.base.wminfo.partime = 35 * 30,
        "Inconsistent(\"wminfo partime\")",
    );
    refused(&|x| x.base.wi.anims[0].ctr = 3, "Value(\"anim ctr\")");
    refused(
        &|x| x.base.wi.anims[0].nexttic += 11,
        "Inconsistent(\"anim nexttic\")",
    );
    refused(
        &|x| x.base.wi.anims[3].nexttic += 1,
        "Inconsistent(\"anim nexttic\")",
    );
    refused(
        &|x| x.base.wi.anims[9].nexttic = 1,
        "Inconsistent(\"anim nexttic\")",
    );
    refused(&|x| x.episode = 1, "Value(\"episode\")");
    refused(
        &|x| {
            x.base.gamestate = GameState::Finale;
            x.base.finale = Some(doom_render::FinaleView { stage: 0, count: 1 });
        },
        "NotYetFinale",
    );
    // DDSP 6 inside: version 5's reader refuses it and version 6's reader version 5's bytes.
    let ddsp6 = s
        .display()
        .session_state_v6_checked()
        .expect("an episode display");
    let d6 = ddsp6.encode();
    assert_eq!(SessionDisplayStateV6::decode(&d6).expect("decodes"), ddsp6);
    assert_eq!(
        SessionDisplayStateV5::decode(&d6),
        Err(StateDecodeError::Version(6))
    );
    assert!(s.display().session_state_v5_checked().is_err());
    let d5 = SessionDisplayStateV5 {
        display: ddsp6.display.clone(),
        pause: ddsp6.pause,
    }
    .encode();
    assert_eq!(
        SessionDisplayStateV6::decode(&d5),
        Err(StateDecodeError::Version(5))
    );
    for e in [0u8, 1, 3] {
        let mut bad = d6.clone();
        bad[17] = e;
        assert_eq!(
            SessionDisplayStateV6::decode(&bad),
            Err(StateDecodeError::Invalid("episode"))
        );
    }
    // The display kind byte, before the display's length and bytes and the sound's kind, length
    // and bytes at the end: 6 only.
    let sound = doom_sound::chain_pause::ChainSoundStateV4 {
        state: state.base.sound.state.clone(),
        pause: state.v4.sound,
    }
    .encode();
    let kind = bytes.len() - (1 + 4 + sound.len()) - (4 + d6.len()) - 1;
    assert_eq!(bytes[kind], 6);
    for k in [4u8, 5, 7] {
        let mut b = bytes.clone();
        b[kind] = k;
        assert!(matches!(SessionStateV5::decode(&b), Err(DsesError::DisplayKind(x)) if x == k));
    }
    // The table of an episode display's messages: version 5's 31, then the eight Episode 2 codes.
    let all = doom_render::hu_stuff::ALL_MESSAGES_EPISODE2;
    assert_eq!(&all[..31], &doom_render::hu_stuff::ALL_MESSAGES[..]);
    assert!(all.iter().enumerate().all(|(k, m)| *m as usize == k));
    // Episode 1 data restores no version 5 state, and episode 2 data no version 4 state.
    let e1 = m6a::data(&m6a::item("CHAIN"), None);
    let decoded = SessionStateV5::decode(&bytes).unwrap();
    assert!(matches!(
        Session::restore_v5(e1, &decoded, s.level().clone()),
        Err(DsesError::Inconsistent("the session data's episode"))
    ));
    assert_eq!(state.episode, 2);
}
