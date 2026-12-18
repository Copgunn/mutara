//! The episode session (`Configuration::EpisodeSession`, `Session::new_episode`) against the
//! genuine linuxdoom-1.10 Episode 2 session goldens (`tests/reference/m7a_session.txt` and
//! `tests/reference/m7a_session/`, written by `tools/reference/m7a_session_goldens.py` from the
//! genuine engine and the independent DSIM48 encoder; no Rust output feeds an expectation).
//!
//! The inputs are generated, never committed: `python3 tools/reference/e2_wad.py --out DIR` and
//! `python3 tools/reference/m7a_session_wad.py --out DIR`, then `M7A_SESSION_INPUTS=DIR`. Every
//! test here is ignored without it, and fails when an input it names is missing.
//!
//! Every tic, each stream against its golden: the session rows (`ITEM.session`: G, C, I, J and F,
//! the finale's stage, count, flat and text), the level's DSIM48 digest (`ITEM.dsim48`, the
//! capture of that session tic; a later level's capture 0 is inside its load tic and not seen by
//! the session), the frame (`ITEM.sbN.frames`: a level frame's F, M, P and Q rows, another's G row),
//! the sound rows (`ITEM.sound`), the E2 stream (`ITEM.e2`: an E row with the sky at tic 0 and at
//! each load or game-state change, an MU row at each change of the music, the start's at tic -1)
//! and, for PAUSE2, every paused frame and music call (`PAUSE2.sb10.pause`). A twin item (`rows_as`)
//! reads its twin's session and sound files, and its twin's frames where its own are not written.
//!
//! Each item's demo is read by the episode session's reader (`EpisodeDemo::parse`, the header's
//! episode byte and `G_InitNew`'s clamps in the item's mode). With `M7A_PLAY_CHECK=DIR` the goldens
//! and inputs are those `tools/local/m7a_play_check.py` wrote under DIR for doom-play recordings
//! (local only; the ignored test `play_check_recordings_equal_the_genuine_engine`).
mod m6a;
#[path = "../../doom-sound/tests/common/rows.rs"]
mod rows;

use doom_game::session::demo::{EpisodeDemo, EpisodeDemoError};
use doom_game::session::finale_melt::{Configuration, FinaleMeltTicKind as Kind};
use doom_game::session::intermission::{Anim, Intermission, Latches, WbPlayer, WbStart};
use doom_game::session::sound::SoundWitness;
use doom_game::session::state::DsesError;
use doom_game::session::state_v4::SessionStateV4;
use doom_game::session::state_v5::SessionStateV5;
use doom_game::session::{
    DataError, ModeSetting, PlantedFault, Session, SessionData, SessionMode, SessionSettings,
    SessionWitness, StartError,
};
use doom_render::f_finale::{DrawRefusal, E1TEXT, E2TEXT, FinaleScreens};
use doom_render::{
    Frame, GameState, ResourceError, SCREENHEIGHT, SCREENWIDTH, SessionDisplayStateV5,
    SessionDisplayStateV6, SessionError, StateDecodeError, WiFault,
};
use doom_sim::{GameParameters, PlayerBodyState, PlayerSlot, Snapshot, StateField, TicCommand};
use doom_sound::chain::ChainRefusal;
use doom_sound::chain_pause::{MUSIC_HANDLE, MusicCall};
use doom_sound::chain_state::ChainStateError;
use doom_sound::logic::{SoundOrigin, SoundRecord};
use doom_sound::music::Music;
use doom_test_evidence::sha256;
use doom_types::DoomRng;
use m6a::{Rows, int, list};
use rows::{Carry, stream_rows_with};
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
const ITEMS: [(&str, &str); 13] = [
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
    ("REBORN2", "m7rbn"),
    ("FINALE2", "m7fin"),
];

fn inputs() -> PathBuf {
    PathBuf::from(std::env::var_os("M7A_SESSION_INPUTS").expect("M7A_SESSION_INPUTS"))
}

/// The play-check directory `M7A_PLAY_CHECK` names, if any.
fn play_check() -> Option<PathBuf> {
    std::env::var_os("M7A_PLAY_CHECK").map(PathBuf::from)
}

/// A goldens file: under `tests/reference`, or under the play-check directory.
fn golden_path(path: &str) -> PathBuf {
    play_check().map_or_else(
        || m6a::root(&format!("tests/reference/{path}")),
        |d| d.join(path),
    )
}

fn read(path: &str) -> String {
    std::fs::read_to_string(golden_path(path))
        .expect(path)
        .replace("\r\n", "\n")
}

fn exists(path: &str) -> bool {
    golden_path(path).exists()
}

/// The item's `I` row of `m7a_session.txt`.
fn index_row(name: &str) -> BTreeMap<String, String> {
    let rows = Rows::parse(&read("m7a_session.txt"));
    let row = rows.of("I").iter().find(|r| r["item"] == name);
    row.unwrap_or_else(|| panic!("I row {name}")).clone()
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

/// Changes to an item's inputs for a planted fault or a refusal: lump names renamed in every WAD
/// (so the lump is missing, as `W_GetNumForName` would find it), single lumps appended after the
/// demo, the sky chosen by another mode's rule.
#[derive(Default)]
struct Inputs {
    rename: &'static [(&'static str, &'static str)],
    extra: Vec<(&'static str, Vec<u8>)>,
    sky: Option<SessionMode>,
}

/// Every 8-byte, NUL-padded occurrence of `from` in `bytes` made `to`.
fn rename(bytes: &mut [u8], from: &str, to: &str) {
    let pad = |n: &str| {
        let mut b = [0u8; 8];
        b[..n.len()].copy_from_slice(n.as_bytes());
        b
    };
    let (from, to) = (pad(from), pad(to));
    for i in 0..bytes.len().saturating_sub(7) {
        if bytes[i..i + 8] == from {
            bytes[i..i + 8].copy_from_slice(&to);
        }
    }
}

/// The header clamp items (`m7a_session_wad.ITEMS`) and their IWAD groups.
const CLAMPS: [(&str, &str); 3] = [
    ("CLAMPM0", "epi"),
    ("CLAMPM10", "epi"),
    ("CLAMPE0", "m7clmp"),
];

/// The item's WAD files in load order (`e2_wad.wads`, or the play check's list), lumps renamed as
/// `edit` says, and its demo.
fn files(name: &str, edit: &Inputs) -> (Vec<Vec<u8>>, Vec<u8>) {
    let (paths, lmp): (Vec<PathBuf>, PathBuf) = match play_check() {
        Some(dir) => (
            (read("m7a_play_check.wads").lines())
                .filter_map(|l| l.strip_prefix(&format!("{name},")))
                .map(PathBuf::from)
                .collect(),
            dir.join(format!("demos/{name}.lmp")),
        ),
        None => {
            let group = (ITEMS.iter().chain(&CLAMPS).find(|i| i.0 == name))
                .expect("an item")
                .1;
            let dir = inputs();
            let paths = std::iter::once(dir.join(format!("{group}.wad")))
                .chain(WADSET.iter().map(|w| m6a::root(w)))
                .chain([dir.join("e2_gfx.wad")]);
            (paths.collect(), dir.join(format!("{name}.lmp")))
        }
    };
    let mut files: Vec<Vec<u8>> = (paths.iter())
        .map(|p| std::fs::read(p).unwrap_or_else(|e| panic!("{p:?}: {e}")))
        .collect();
    for f in &mut files {
        edit.rename.iter().for_each(|(a, b)| rename(f, a, b));
    }
    (files, std::fs::read(&lmp).expect("demo"))
}

/// The game mode of the item's `I` row.
fn mode_of(name: &str) -> SessionMode {
    match index_row(name)["mode"].as_str() {
        "registered" => SessionMode::Registered,
        "retail" => SessionMode::Retail,
        m => panic!("mode {m}"),
    }
}

/// The item's session data (episode 2, its mode forced), commands, map, skill and parameters.
fn item(
    name: &str,
    sb: u8,
    edit: &Inputs,
) -> Result<
    (
        Arc<SessionData>,
        Vec<TicCommand>,
        SessionSettings,
        GameParameters,
    ),
    DataError,
> {
    let (files, lmp) = files(name, edit);
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let lmp_name = format!("{name}.lmp");
    let mode = mode_of(name);
    let mut lumps: Vec<(&str, &[u8])> = vec![(&lmp_name, &lmp)];
    lumps.extend(edit.extra.iter().map(|(n, b)| (*n, b.as_slice())));
    let setting = ModeSetting::Force(mode);
    let data = match edit.sky {
        None => SessionData::load_episode(&refs, &lumps, setting, 2),
        Some(sky) => SessionData::load_episode_with_sky_of(&refs, &lumps, setting, 2, sky),
    }?;
    // The episode session's reader: the header's episode byte and G_InitNew's clamps.
    let demo = EpisodeDemo::parse(&lmp, mode).expect("an Episode 2 demo");
    let settings = SessionSettings {
        map: demo.map,
        skill: demo.skill,
        screenblocks: sb,
    };
    Ok((Arc::new(data), demo.commands, settings, demo.parameters))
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

/// `gamestate` (doomdef.h:127-133).
fn state_of(s: &Session) -> i64 {
    [GameState::Level, GameState::Intermission, GameState::Finale]
        .iter()
        .position(|x| *x == s.gamestate())
        .unwrap() as i64
}

/// The session rows of tic `tic` (G, then C, F, I and J where the genuine stream has them):
/// the number compared.
fn tic_rows(
    s: &Session,
    g: &Rows,
    tic: i64,
    draws: &[i64; 4],
    counts: [i64; 2],
) -> Result<usize, String> {
    let at = |k: &str| g.at(k, tic);
    let state = state_of(s);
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
    let mut rows = 1;
    if at("C").is_some() {
        check(at("C"), "C", &player(s))?;
        rows += 1;
    }
    match (s.finale(), at("F")) {
        (None, None) => {}
        (Some(v), Some(f)) => {
            let screens = s.display().finale_screens().expect("a finale display");
            let text = [E1TEXT, E2TEXT].iter().position(|t| *t == screens.text);
            check(
                Some(f),
                "F",
                &[
                    ("finalestage", i64::from(v.stage)),
                    ("finalecount", i64::from(v.count)),
                    ("text", text.map_or(0, |k| k as i64 + 1)),
                ],
            )?;
            if f["flat"] != screens.flat {
                return Err(format!("F flat {} genuine {}", screens.flat, f["flat"]));
            }
            rows += 1;
        }
        (v, f) => return Err(format!("F: the port's {v:?}, genuine {f:?}")),
    }
    if at("I").is_none() {
        return match state {
            1 => Err("no genuine I row in the intermission".into()),
            _ => Ok(rows),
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
            ("snl_pointeron", i64::from(wi.snl_pointeron)),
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
    Ok(rows + 2)
}

/// A load's L row (`G_DoLoadLevel`): its episode, map, skill and `levelstarttic`. The random
/// indices before and after the load are inside the load tic, which the session does not show.
fn l_row(s: &Session, g: &Rows, tic: i64) -> Result<usize, String> {
    let got = [
        ("episode", i64::from(s.data().episode())),
        ("map", i64::from(s.map())),
        ("skill", i64::from(s.settings().skill)),
        ("levelstarttic", s.levelstarttic() as i64),
    ];
    check(g.at("L", tic), "L", &got).map(|()| 1)
}

/// A frame of a frames golden: the F row (or the G row's columns), the M, P, Q and U rows.
#[derive(Clone, Debug, Default)]
struct GoldenFrame {
    gamestate: i64,
    sha256: String,
    /// F's masked digest, then its columns `fuzzpos` to `vissprite_drop` and `whole`.
    masked: String,
    f: Vec<i64>,
    whole: bool,
    /// The columns of undefined reads the genuine runner flags (U rows, m5a_driver.c:896-927).
    flagged: Vec<u16>,
    mapped: Vec<u16>,
    status: Vec<i64>,
    noface: String,
    q: [i64; 6],
}

/// How a frame equal to its golden was compared.
#[derive(Debug, PartialEq)]
enum Compared {
    Digest,
    /// By the digest with the flagged columns zeroed (the frame holds undefined reads).
    Masked,
    /// Not by digest: the genuine frame is excluded whole or refused (its digest undefined),
    /// or the port does not know its switch parity.
    Undefined,
}

/// The frames golden of an item at screen size `sb` (its own file, else its twin's), by tic. Not
/// read, as Episode 1's session evidence does not: the origin names (N rows) and the messages the
/// HUD takes (X rows, m5b_driver.c:868-880), whose text every frame's digest holds and whose
/// `message_on` its P row.
fn read_frames(name: &str, sb: u8) -> Option<BTreeMap<i64, GoldenFrame>> {
    let own = format!("m7a_session/{name}.sb{sb}.frames");
    let twin = format!("m7a_session/{}.sb{sb}.frames", index_row(name)["rows_as"]);
    let path = [own, twin].into_iter().find(|p| exists(p))?;
    let mut out: BTreeMap<i64, GoldenFrame> = BTreeMap::new();
    let text = read(&path);
    let skip = |l: &&str| ["#", "N,", "X,"].iter().any(|p| l.starts_with(p));
    for l in text.lines().filter(|l| !skip(l)) {
        let c: Vec<&str> = l.split(',').collect();
        let n = |i: usize| {
            c[i].parse::<i64>()
                .unwrap_or_else(|_| panic!("{path}: {l}"))
        };
        let at = n(1);
        match c[0] {
            "F" => drop(out.insert(
                at,
                GoldenFrame {
                    sha256: c[2].into(),
                    masked: c[3].into(),
                    f: (4..14).map(n).collect(),
                    whole: n(14) != 0,
                    ..GoldenFrame::default()
                },
            )),
            "U" => out
                .get_mut(&at)
                .unwrap()
                .flagged
                .push(c[2].parse().unwrap()),
            "M" => {
                out.get_mut(&at).unwrap().mapped =
                    c[2].split(' ').map(|v| v.parse().unwrap()).collect()
            }
            "P" => out.get_mut(&at).unwrap().status = (2..=6).map(n).collect(),
            "Q" => {
                let g = out.get_mut(&at).unwrap();
                g.noface = c[2].into();
                g.q = std::array::from_fn(|i| n(3 + i));
            }
            "G" => drop(out.insert(
                at,
                GoldenFrame {
                    gamestate: n(2),
                    sha256: c[3].into(),
                    status: vec![n(4), n(5), n(6)],
                    ..GoldenFrame::default()
                },
            )),
            _ => panic!("{path}: unexpected row {l}"),
        }
    }
    for (tic, g) in &out {
        let flagged = g.f.get(2).copied().unwrap_or(0);
        assert_eq!(g.flagged.len() as i64, flagged, "{path}: U rows at {tic}");
    }
    Some(out)
}

/// The genuine goldens of one run.
struct Golden {
    session: Rows,
    captures: BTreeMap<i64, (i64, i64, String)>,
    frames: Option<BTreeMap<i64, GoldenFrame>>,
    sound: BTreeMap<i64, Vec<String>>,
    sound_rows: usize,
    /// The E2 stream's E and MU rows, in order.
    e2: Vec<String>,
    /// PAUSE2's B rows and its MP rows by tic.
    pause: Option<(Rows, BTreeMap<i64, Vec<String>>)>,
}

fn golden(name: &str, sb: u8) -> Golden {
    let twin = index_row(name)["rows_as"].clone();
    let mut sound: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let text = read(&format!("m7a_session/{twin}.sound"));
    let skip = |l: &&str| ["#", "Z,", "W,", "LV,"].iter().any(|p| l.starts_with(p));
    for l in text.lines().filter(|l| !skip(l)) {
        let tic = l.split(',').nth(1).and_then(|t| t.parse().ok()).expect(l);
        sound.entry(tic).or_default().push(l.to_owned());
    }
    let pause = format!("m7a_session/{name}.sb{sb}.pause");
    Golden {
        session: Rows::parse(&read(&format!("m7a_session/{twin}.session"))),
        captures: captures(name).0,
        frames: read_frames(name, sb),
        sound_rows: sound.values().map(Vec::len).sum(),
        sound,
        e2: (read(&format!("m7a_session/{name}.e2")).lines())
            .filter(|l| l.starts_with("E,") || l.starts_with("MU,"))
            .map(String::from)
            .collect(),
        pause: exists(&pause).then(|| {
            let text = read(&pause);
            let mut mp: BTreeMap<i64, Vec<String>> = BTreeMap::new();
            for l in text.lines().filter(|l| l.starts_with("MP,")) {
                let f: Vec<&str> = l.split(',').collect();
                mp.entry(f[1].parse().unwrap())
                    .or_default()
                    .push(format!("{},{}", f[2], f[3]));
            }
            (Rows::parse(&text), mp)
        }),
    }
}

/// How a run is made.
#[derive(Default)]
struct Opts {
    fault: Option<PlantedFault>,
    /// Saved as `DSES` 5 and restored before every tic and melt step.
    restore: bool,
    /// Screen size (10 when 0).
    sb: u8,
    inputs: Inputs,
    /// Stop after the tic in which this stream first differs.
    until: Option<&'static str>,
}

/// One drive of an item: the first difference of each stream (tic and what), the counts compared,
/// the tics run and the refusal.
#[derive(Debug, Default)]
struct Drive {
    first: BTreeMap<&'static str, (i64, String)>,
    tics: usize,
    session_rows: usize,
    captures: usize,
    /// Frames compared equal (`frames_masked` of them by the masked digest), and frames equal in
    /// every field but not compared by digest.
    frames: usize,
    frames_masked: usize,
    frames_undefined: usize,
    sound_rows: usize,
    e2_rows: usize,
    paused_frames: usize,
    music_calls: usize,
    l_rows: usize,
    z_totals: usize,
    refusal: Option<(usize, SessionWitness)>,
    restores: usize,
}

impl Drive {
    fn differ(&mut self, stream: &'static str, tic: i64, what: String) {
        self.first.entry(stream).or_insert((tic, what));
    }

    fn judge(&mut self, stream: &'static str, tic: i64, r: Result<usize, String>) -> usize {
        r.unwrap_or_else(|e| {
            self.differ(stream, tic, e);
            0
        })
    }
}

/// Per-run sound state: the handle bijection, the carried stream state, the level ordinal.
#[derive(Default)]
struct SoundRun {
    to_c: BTreeMap<String, String>,
    to_rust: BTreeMap<String, String>,
    carry: Carry,
    ordinal: usize,
    owed: usize,
}

impl SoundRun {
    /// One sound row against the genuine one (as `wire29_frames.rs`): equal but for actor
    /// handles, matched to serials one to one; an unplaced start's listener columns unrecorded.
    fn row(&mut self, rust: &str, genuine: &str) -> Result<(), String> {
        let (r, mut g): (Vec<&str>, Vec<&str>) =
            (rust.split(',').collect(), genuine.split(',').collect());
        let unplaced = |f: &[&str]| f.len() == 22 && f[0] == "S";
        if unplaced(&r)
            && unplaced(&g)
            && r[17..].iter().all(|f| *f == "-")
            && g[17..19] == ["-", "-"]
        {
            g.truncate(19);
            g.extend(["-", "-", "-"]);
        }
        if r.len() != g.len() {
            return Err("field count".into());
        }
        for (i, (a, b)) in r.iter().zip(&g).enumerate() {
            let Some(h) = a.strip_prefix('A') else {
                if a != b {
                    return Err(format!("field {i}"));
                }
                continue;
            };
            let (h, s) = (h.to_string(), b.to_string());
            match (self.to_c.get(&h), self.to_rust.get(&s)) {
                (None, None) => {
                    self.to_c.insert(h.clone(), s.clone());
                    self.to_rust.insert(s, h);
                }
                (Some(c), Some(x)) if *c == s && *x == h => {}
                _ => return Err(format!("field {i}: handle {h} against serial {s}")),
            }
        }
        Ok(())
    }
}

fn tag(rows: Vec<String>, n: usize) -> Vec<String> {
    let field = |f: &str| {
        f.strip_prefix('A')
            .map_or_else(|| f.to_string(), |h| format!("A{n}/{h}"))
    };
    rows.into_iter()
        .map(|r| r.split(',').map(field).collect::<Vec<_>>().join(","))
        .collect()
}

/// How a level frame's pixels are compared with its golden: by the digest and the face-zeroed
/// one, or, with flagged columns of undefined reads on either side, by the digest with those
/// columns zeroed (F's `sha256` then `undefined`); not at all for a `whole`, `refused2d` or
/// parity-unknown frame. Split out of `frame_rows` so a unit test can show it fails.
fn compare_pixels(
    gf: &GoldenFrame,
    px: &[u8],
    flagged: &[u16],
    parity_unknown: bool,
) -> Result<Compared, String> {
    let q = gf.q;
    let zeroed = |x0: usize, x1: usize, y0: usize, y1: usize| {
        let mut m = px.to_vec();
        for y in y0..y1.min(SCREENHEIGHT) {
            m[y * SCREENWIDTH + x0..y * SCREENWIDTH + x1.min(SCREENWIDTH)].fill(0);
        }
        sha256(&m)
    };
    if gf.whole || parity_unknown || gf.sha256 == "refused2d" {
        Ok(Compared::Undefined)
    } else if gf.flagged.is_empty() && flagged.is_empty() {
        let noface = zeroed(q[2] as usize, q[4] as usize, q[3] as usize, q[5] as usize);
        let equal = (gf.sha256 == sha256(px)) && gf.masked == "-" && gf.noface == noface;
        if !equal {
            return Err("level frame differs".into());
        }
        Ok(Compared::Digest)
    } else {
        let mut m = px.to_vec();
        for &x in flagged {
            (0..SCREENHEIGHT).for_each(|y| m[y * SCREENWIDTH + usize::from(x)] = 0);
        }
        if gf.sha256 != "undefined" || gf.masked != sha256(&m) {
            return Err("masked level frame differs".into());
        }
        Ok(Compared::Masked)
    }
}

/// The frame of tic `tic` against its golden. A level frame's pixels are compared by its digest
/// and the face-zeroed one; with flagged columns of undefined reads on either side by the digest
/// with those columns zeroed, the columns themselves equal (as `m6a_session.rs` compares Episode
/// 1's real maps); not at all when the genuine runner excludes the frame whole (F's `whole`,
/// m5a_driver.c:277, 386, 419) or refuses it (`refused2d`, m5c_reference.normalise) or the port
/// does not know the switch parity.
/// Every other field is compared in every frame.
fn frame_rows(
    s: &Session,
    r: &doom_game::session::finale_melt::FinaleMeltTicReport,
    gf: Option<&GoldenFrame>,
    draws: &[i64; 4],
) -> Result<Compared, String> {
    let gf = gf.ok_or("no genuine frame")?;
    let px = s.frame().pixels();
    let index = i64::from(s.display().random_index());
    let Some(f) = &r.level_frame else {
        let status = vec![
            i64::from(r.palette),
            r.palette_set.map_or(-1, i64::from),
            index,
        ];
        let state = state_of(s);
        return if state != 0
            && (gf.gamestate, gf.sha256.as_str(), &gf.status)
                == (state, sha256(px).as_str(), &status)
        {
            Ok(Compared::Digest)
        } else {
            Err(format!("game state {state} frame differs"))
        };
    };
    let (c, flagged) = (f.view.counters, &f.view.flagged_columns);
    let fields = [
        i64::from(f.view.fuzzpos),
        i64::from(c.mapped),
        flagged.len() as i64,
        i64::from(c.visplanes),
        i64::from(c.drawsegs),
        i64::from(c.vissprites),
        i64::from(c.openings),
        i64::from(c.solidsegs_peak),
        i64::from(c.drawseg_drops),
        i64::from(c.vissprite_drop),
    ];
    let compared = compare_pixels(gf, px, flagged, f.view.switch_parity_unknown)?;
    let status = [
        i64::from(f.palette),
        f.palette_set.map_or(-1, i64::from),
        i64::from(f.face),
        i64::from(f.message_on),
        index,
    ];
    if gf.gamestate == 0
        && fields[..] == gf.f[..]
        && *flagged == gf.flagged
        && [gf.q[0], gf.q[1]] == [draws[0], draws[2]]
        && f.view.newly_mapped == gf.mapped
        && status[..] == gf.status[..]
    {
        Ok(compared)
    } else {
        Err(format!(
            "level frame differs: F {fields:?} flagged {flagged:?}"
        ))
    }
}

/// Pins `compare_pixels`' masked-digest comparison (the branch for frames with flagged columns of
/// undefined reads, which no synthetic golden reaches): the right masked digest is `Masked`, a
/// wrong one, a digest other than `undefined` beside it, or a masked digest taken without the
/// golden's columns zeroed are differences. The public API cannot reach it: it runs only on the
/// real-map goldens.
#[test]
fn the_masked_digest_comparison_can_fail() {
    let mut px = vec![7u8; SCREENWIDTH * SCREENHEIGHT];
    px[5] = 9;
    let mut zeroed = px.clone();
    (0..SCREENHEIGHT).for_each(|y| zeroed[y * SCREENWIDTH + 5] = 0);
    let gf = GoldenFrame {
        sha256: "undefined".into(),
        masked: sha256(&zeroed),
        flagged: vec![5],
        ..GoldenFrame::default()
    };
    assert_eq!(compare_pixels(&gf, &px, &[5], false), Ok(Compared::Masked));
    let wrong = GoldenFrame {
        masked: sha256(&px),
        ..gf.clone()
    };
    assert!(compare_pixels(&wrong, &px, &[5], false).is_err());
    let full = GoldenFrame {
        sha256: sha256(&px),
        ..gf.clone()
    };
    assert!(compare_pixels(&full, &px, &[5], false).is_err());
    assert!(compare_pixels(&gf, &px, &[], false).is_err());
    assert_eq!(
        compare_pixels(&gf, &px, &[5], true),
        Ok(Compared::Undefined)
    );
}

/// The sound rows of tic `tic` (as `wire29_frames.rs` rebuilds them): the number equal.
#[allow(clippy::too_many_arguments, reason = "one tic's parts")]
fn sound_rows(
    s: &Session,
    r: &doom_game::session::finale_melt::FinaleMeltTicReport,
    run: &mut SoundRun,
    listener: Option<doom_sim::ActorId>,
    genuine: &[String],
    tic: i64,
    draws: &[i64; 4],
    d: &mut Drive,
) -> usize {
    let new_level = matches!(r.kind, Kind::Load { .. });
    let level = matches!(r.kind, Kind::Level | Kind::Load { .. });
    run.ordinal += usize::from(new_level);
    let lv = s.level();
    let records: Vec<SoundRecord> = if new_level && lv.tic() == 0 {
        run.owed = lv.load_sound_records().len();
        lv.load_sound_records().to_vec()
    } else if level && lv.tic() == 1 && run.owed > 0 {
        run.owed = 0;
        lv.sound_records()[lv.load_sound_records().len()..].to_vec()
    } else if level {
        lv.sound_records().to_vec()
    } else {
        (r.wi_starts.iter())
            .map(|x| SoundRecord::Start {
                sfx: x.sfx(),
                origin: SoundOrigin::None,
                at: None,
            })
            .collect()
    };
    let t = &r.sound.sound;
    let mut rows = stream_rows_with(
        t,
        &records,
        s.sound().sound(),
        lv.sound_listener().map(|l| l.actor),
        &mut run.carry,
        t.rndindex.wrapping_add(1),
        s.display().random_index(),
    );
    let origin = |o: SoundOrigin| match o {
        SoundOrigin::None => "none,-1".to_string(),
        SoundOrigin::Actor(a) => format!(
            "{},A{}:{}",
            if Some(a) == listener {
                "player"
            } else {
                "mobj"
            },
            a.slot(),
            a.generation()
        ),
        SoundOrigin::Sector(x) => format!("sector,{x}"),
        SoundOrigin::Button(b) => format!("button,{b}"),
    };
    let k_rows: Vec<String> = (r.sound.level_start.iter())
        .map(|k| {
            format!(
                "K,{tic},0,{},{},{},{},level_start,{}",
                k.cnum,
                k.entry.sfx.get(),
                origin(k.entry.origin),
                k.entry.handle,
                u8::from(k.playing)
            )
        })
        .collect();
    let last = rows.last_mut().expect("an R row");
    let mut f: Vec<String> = last.split(',').map(str::to_string).collect();
    (f[6], f[7]) = (draws[1].to_string(), draws[2].to_string());
    if !level {
        (f[2], f[3]) = ("-1".into(), "-1".into());
    }
    *last = f.join(",");
    let mut rows = tag(rows, run.ordinal);
    rows.splice(0..0, tag(k_rows, run.ordinal - usize::from(new_level)));
    let mut equal = 0;
    for i in 0..rows.len().max(genuine.len()) {
        let (a, b) = (
            rows.get(i).map_or("<none>", String::as_str),
            genuine.get(i).map_or("<none>", String::as_str),
        );
        match run.row(a, b) {
            Ok(()) => equal += 1,
            Err(e) => d.differ("sound", tic, format!("row {i} ({e}): {b} / {a}")),
        }
    }
    equal
}

/// The E2 stream's rows of the port at tic `tic`, as the genuine runner writes them: an MU row when
/// the music playing is not `music`'s (`S_ChangeMusic` registers a song only on a change,
/// s_sound.c:665-680), then, after a tic (`last` given), an E row when the game state, episode,
/// map, sky texture or sky flat differs from `last` (tools/reference/e2_session.c:45-60), so a
/// reborn reload of the same map writes neither row.
fn e2_rows(s: &Session, tic: i64, last: Option<&mut [i64; 5]>, music: &mut String) -> Vec<String> {
    let mut out = Vec::new();
    let playing = s.sound().music_playing().lump_name().to_uppercase();
    if playing != *music {
        out.push(format!("MU,{tic},{playing}"));
        *music = playing;
    }
    let res = s.data().resources();
    let sky = res.skyflatnum.map_or(-1, |n| n as i64);
    let now = [
        state_of(s),
        i64::from(s.data().episode()),
        i64::from(s.map()),
    ];
    let now = [now[0], now[1], now[2], res.skytexture as i64, sky];
    if let Some(last) = last.filter(|l| **l != now) {
        *last = now;
        let name = res.textures[res.skytexture].name;
        let name = String::from_utf8_lossy(&name);
        let name = name.trim_end_matches('\0');
        let [g, e, m, t, f] = now;
        out.push(format!("E,{tic},{g},{e},{m},{t},{name},{f}"));
    }
    out
}

/// Saves `s` as `DSES` 5, decodes it, restores it over `data` and a clone of its live level
/// (checked against the embedded capture) and checks the restored session saves the same bytes.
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

fn drive(name: &str, o: &Opts) -> Drive {
    let sb = if o.sb == 0 { 10 } else { o.sb };
    let (data, cmds, settings, parameters) = item(name, sb, &o.inputs).expect("session data");
    let g = golden(name, sb);
    let mut s = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
    assert_eq!(s.configuration(), Configuration::EpisodeSession);
    if let Some(f) = o.fault {
        s.plant_fault(f);
    }
    let mut d = Drive::default();
    let (mut draws, mut counts) = ([0i64; 4], [1i64, 0]);
    let compare = |d: &mut Drive, tic: i64, got: String| match g.captures.get(&tic) {
        Some((_, _, w)) if *w == got => d.captures += 1,
        Some((l, c, _)) => d.differ("capture", tic, format!("{l}:{c} {got}")),
        None => d.differ("capture", tic, "no golden capture".into()),
    };
    compare(&mut d, -1, digest(&s.level().snapshot()));
    d.l_rows += d.judge("session", -1, l_row(&s, &g.session, -1));
    let (mut music, mut e2, mut last_e) = (String::new(), Vec::new(), [-1i64; 5]);
    e2.extend(e2_rows(&s, -1, None, &mut music));
    let mut run = SoundRun::default();
    let mut listener = s.level().sound_listener().map(|l| l.actor);
    let mut unseen = Frame::new();
    for (t, &cmd) in cmds.iter().enumerate() {
        if o.restore {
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
        let load = matches!(r.kind, Kind::Load { .. });
        counts[0] += i64::from(load);
        counts[1] += i64::from(r.wiped);
        let add = [
            i64::from(r.sound.sound.draws),
            i64::from(level),
            320 * i64::from(r.wiped),
            i64::from(r.wi_draws),
        ];
        (0..4).for_each(|k| draws[k] += add[k]);
        let n = tic_rows(&s, &g.session, tic, &draws, counts);
        d.session_rows += d.judge("session", tic, n);
        if load {
            d.l_rows += d.judge("session", tic, l_row(&s, &g.session, tic));
        }
        if level {
            compare(&mut d, tic, digest(&s.level().snapshot()));
        }
        if let Some(frames) = &g.frames {
            match frame_rows(&s, &r, frames.get(&tic), &draws) {
                Ok(Compared::Undefined) => d.frames_undefined += 1,
                Ok(k) => {
                    d.frames += 1;
                    d.frames_masked += usize::from(k == Compared::Masked);
                }
                Err(e) => d.differ("frames", tic, e),
            }
        }
        let genuine = g.sound.get(&tic).map_or(&[][..], Vec::as_slice);
        d.sound_rows += sound_rows(&s, &r, &mut run, listener, genuine, tic, &draws, &mut d);
        listener = s.level().sound_listener().map(|l| l.actor);
        e2.extend(e2_rows(&s, tic, Some(&mut last_e), &mut music));
        if let Some((pause, mp)) = &g.pause {
            let b = pause.at("B", tic);
            let px = sha256(s.frame().pixels());
            match (s.paused(), b) {
                (false, None) => {}
                (true, Some(b)) => {
                    let lv = s.level();
                    let got = [
                        state_of(&s),
                        lv.tic() as i64,
                        s.gametic() as i64,
                        i64::from(lv.rng().indices()[0]),
                        i64::from(s.display().random_index()),
                        1,
                    ];
                    let want = [
                        "gamestate",
                        "leveltime",
                        "gametic",
                        "prndindex",
                        "rndindex",
                        "drawn",
                    ]
                    .map(|k| int(b, k));
                    if got == want && b["frame_sha256"] == px {
                        d.paused_frames += 1;
                    } else {
                        d.differ("pause", tic, format!("B {want:?} genuine, {got:?}"));
                    }
                }
                (p, b) => d.differ("pause", tic, format!("paused {p}, B row {}", b.is_some())),
            }
            let calls: Vec<String> = (s.sound().music_calls().iter())
                .map(|c| match c {
                    MusicCall::Pause => format!("pause,{MUSIC_HANDLE}"),
                    MusicCall::Resume => format!("resume,{MUSIC_HANDLE}"),
                })
                .collect();
            if calls != mp.get(&tic).cloned().unwrap_or_default() {
                d.differ("pause", tic, format!("music calls {calls:?}"));
            }
            d.music_calls += calls.len();
        }
        while s.melt_in_progress() {
            if o.restore {
                // A melt in progress is saved and restored too.
                s = round_trip(&s, &data);
                d.restores += 1;
            }
            s.melt_step(&mut unseen).expect("a melt step");
        }
        d.tics += 1;
        if o.until.is_some_and(|u| d.first.contains_key(u)) {
            break;
        }
    }
    // The sound file's Z totals the session counts: the draws by kind and the tics.
    if d.refusal.is_none() && o.until.is_none() {
        let text = read(&format!("m7a_session/{}.sound", index_row(name)["rows_as"]));
        let z: Vec<&str> = (text.lines().find(|l| l.starts_with("Z,")))
            .expect("a Z row")
            .split(',')
            .collect();
        let total = |k: &str| z.iter().position(|f| *f == k).map(|i| z[i + 1]);
        let got = [draws[0], draws[1], draws[2], 0, d.tics as i64];
        for (k, v) in [
            "snd_draws",
            "st_draws",
            "wipe_draws",
            "other_draws",
            "updates",
        ]
        .into_iter()
        .zip(got)
        {
            if total(k) == Some(v.to_string().as_str()) {
                d.z_totals += 1;
            } else {
                d.differ("sound", -1, format!("Z {k} {v} genuine {:?}", total(k)));
            }
        }
    }
    // A finished run has every genuine session row (G, C, F, I, J; the L rows are counted apart).
    let complete = d.refusal.is_none() && o.until.is_none();
    let total: usize = ["G", "C", "F", "I", "J"]
        .map(|k| g.session.of(k).len())
        .iter()
        .sum();
    if complete && d.session_rows != total {
        d.differ(
            "session",
            -1,
            format!("{} rows, genuine {total}", d.session_rows),
        );
    }
    // The E2 stream in order: equal rows counted, the first differing one by its tic; a port row
    // after the genuine stream's end differs, and a finished run lacking a genuine row too.
    let rows = if complete {
        e2.len().max(g.e2.len())
    } else {
        e2.len()
    };
    for k in 0..rows {
        let (a, b) = (e2.get(k), g.e2.get(k));
        if a != b {
            let tic = b
                .or(a)
                .and_then(|r| r.split(',').nth(1)?.parse().ok())
                .unwrap();
            let none = |r: Option<&String>| r.map_or("<none>".to_owned(), String::clone);
            d.differ(
                "e2",
                tic,
                format!("row {k}: {} genuine {}", none(a), none(b)),
            );
            break;
        }
        d.e2_rows += 1;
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

/// The genuine paused frames (B rows) of a run, 0 without its pause stream.
fn paused(g: &Golden) -> usize {
    g.pause.as_ref().map_or(0, |(p, _)| p.of("B").len())
}

/// Every item through the episode session, at screen size 10 (and CHAIN2S at 11), equals every
/// genuine stream at every tic to the end of its demo (the two E2M8 items through the finale's
/// text and art screen, FINALE2 into the text after E2M7's intermission, REBORN2 through its
/// reborn reload of E2M2 after E2M1's); every golden row and capture the session sees is compared.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_episode_session_equals_every_genuine_stream() {
    let mut total = Drive::default();
    let runs = ITEMS.iter().map(|i| (i.0, 10)).chain([("CHAIN2S", 11)]);
    for (name, sb) in runs {
        let d = drive(
            name,
            &Opts {
                sb,
                ..Opts::default()
            },
        );
        let i = index_row(name);
        assert_eq!(d.first, BTreeMap::new(), "{name} sb{sb}");
        let tics = usize::try_from(int(&i, "tics")).unwrap();
        assert_eq!((d.tics, &d.refusal), (tics, &None), "{name}");
        let g = golden(name, sb);
        assert_eq!(d.captures, seen_captures(name), "{name}: captures");
        assert_eq!(d.e2_rows, g.e2.len(), "{name}: E2 rows");
        assert_eq!(d.l_rows, g.session.of("L").len(), "{name}: L rows");
        assert_eq!(d.z_totals, 5, "{name}: Z totals");
        assert_eq!(d.sound_rows, g.sound_rows, "{name}: sound rows");
        let frames = g.frames.as_ref().map_or(0, BTreeMap::len);
        assert_eq!(d.frames, frames, "{name}: frames");
        assert_eq!(
            (d.frames_masked, d.frames_undefined),
            (0, 0),
            "{name}: a synthetic frame is compared by its digest, never masked or undefined"
        );
        assert!(
            sb == 11 || frames == tics,
            "{name}: a frames golden at size 10"
        );
        if let Some((pause, mp)) = &g.pause {
            assert_eq!(
                d.paused_frames,
                pause.of("B").len(),
                "{name}: paused frames"
            );
            assert_eq!(
                d.music_calls,
                mp.values().map(Vec::len).sum::<usize>(),
                "{name}"
            );
        }
        eprintln!(
            "{name} sb{sb}: {} tics, {} session rows, {} captures, {} frames, {} sound rows, {} E2 rows, {} paused frames, {} music calls",
            d.tics,
            d.session_rows,
            d.captures,
            d.frames,
            d.sound_rows,
            d.e2_rows,
            d.paused_frames,
            d.music_calls
        );
        total.tics += d.tics;
        total.session_rows += d.session_rows;
        total.captures += d.captures;
        total.frames += d.frames;
        total.sound_rows += d.sound_rows;
        total.e2_rows += d.e2_rows;
    }
    eprintln!("episode session totals: {total:?}");
}

/// CHAIN2, SECRET2, PAUSE2, the two E2M8 items (through the finale), REBORN2 and FINALE2 saved as `DSES` 5,
/// decoded and restored before every tic and melt step: the restored sessions follow every
/// genuine stream as the uninterrupted one. The session, its display (`DDSP` 6) and its sound
/// (`DSND` 4) are rebuilt from the bytes; the level is a clone of the live simulation, accepted
/// only when its canonical bytes are the embedded DSIM48 capture (no simulation decoder exists),
/// as in every earlier session restore test.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn a_session_restored_before_every_tic_follows_the_genuine_session() {
    let items = [
        "CHAIN2", "SECRET2", "PAUSE2", "BOSSE2M8", "BOSSE8R", "REBORN2", "FINALE2",
    ];
    for name in items {
        let o = Opts {
            restore: true,
            ..Opts::default()
        };
        let d = drive(name, &o);
        assert_eq!((&d.first, &d.refusal), (&BTreeMap::new(), &None), "{name}");
        assert!(d.restores > d.tics, "{name}: every tic and melt step");
        eprintln!("{name}: {} restores over {} tics", d.restores, d.tics);
    }
}

/// The finale an altered genuine engine shows: Episode 2's with one part replaced.
fn finale(flat: &'static str, text: &'static [u8], art: &'static str) -> PlantedFault {
    PlantedFault::Finale(FinaleScreens { flat, text, art })
}

/// The planted faults of the chain, the intermission, the sky, the finale and the music are
/// caught where the altered genuine engines of `tools/reference/m7a_session_goldens.py` and
/// `e2_goldens.py` first differ (`V` rows): the same stream, the same tic, the same row kind for
/// a session row; `mondo`, which stops the genuine engine, is refused at that tic.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_planted_faults_are_caught_at_the_variants_places() {
    let v = Rows::parse(&read("m7a_session.txt"));
    let place = |variant: &str, item: &str| {
        let r = v
            .of("V")
            .iter()
            .find(|r| r["variant"] == variant && r["item"] == item);
        r.unwrap_or_else(|| panic!("V {variant} {item}")).clone()
    };
    let at = |fault| Opts {
        fault: Some(fault),
        ..Opts::default()
    };
    let sky = |mode| Opts {
        inputs: Inputs {
            sky: Some(mode),
            ..Inputs::default()
        },
        ..Opts::default()
    };
    let node = WiFault::Node {
        node: 8,
        xy: [235, 150],
    };
    let cases: Vec<(&str, &str, Opts)> = vec![
        ("parsrow", "CHAIN2", at(PlantedFault::EpisodeOnePars)),
        ("parsrow", "SECRET2", at(PlantedFault::EpisodeOnePars)),
        (
            "victory8",
            "BOSSE2M8",
            at(PlantedFault::VictoryAsIntermission),
        ),
        ("epsd", "CHAIN2", at(PlantedFault::EpisodeZero)),
        ("animdraw", "CHAIN2", at(PlantedFault::LevelAnimationDraws)),
        ("hack7", "SECRET2", at(PlantedFault::AnimationSevenNotHeld)),
        ("lnodes", "SECRET2", at(PlantedFault::Intermission(node))),
        (
            "e1text",
            "BOSSE2M8",
            at(finale("SFLR6_1", E1TEXT, "VICTORY2")),
        ),
        (
            "e1text",
            "BOSSE8R",
            at(finale("SFLR6_1", E1TEXT, "VICTORY2")),
        ),
        (
            "e2flat",
            "BOSSE2M8",
            at(finale("FLOOR4_8", E2TEXT, "VICTORY2")),
        ),
        (
            "victory2",
            "BOSSE2M8",
            at(finale("SFLR6_1", E2TEXT, "HELP2")),
        ),
        (
            "victoryr",
            "BOSSE8R",
            at(finale("SFLR6_1", E2TEXT, "CREDIT")),
        ),
        ("sky2", "E2START", sky(SessionMode::Retail)),
        ("sky2", "CHAIN2S", sky(SessionMode::Retail)),
        ("plut", "E2STARTR", sky(SessionMode::Registered)),
        ("plut", "CHAIN2R", sky(SessionMode::Registered)),
        ("music", "E2START", at(PlantedFault::EpisodeOneMusic)),
        ("music", "CHAIN2", at(PlantedFault::EpisodeOneMusic)),
        ("music", "SECRET2", at(PlantedFault::EpisodeOneMusic)),
    ];
    for (variant, item, mut o) in cases {
        let p = place(variant, item);
        let stream = match p["stream"].as_str() {
            "session" => "session",
            "frames" => "frames",
            "e2" => "e2",
            s => panic!("{variant}: stream {s}"),
        };
        o.until = Some(stream);
        let (kind, tic) = p["genuine_row"].split_once(':').unwrap();
        let tic: i64 = tic.parse().unwrap();
        let d = drive(item, &o);
        let (t, what) = d
            .first
            .get(stream)
            .unwrap_or_else(|| panic!("{variant} on {item}: not caught: {d:?}"));
        assert_eq!(*t, tic, "{variant} on {item}: {what}");
        // A session row: its kind; the E2 stream: an E or MU row as the V row's; a frame: a level
        // frame (F) or another (G, or Y for a finale frame in the rendered stream).
        let frame = if kind == "F" {
            "level frame"
        } else {
            "game state"
        };
        assert!(
            match stream {
                "frames" => what.starts_with(frame),
                _ => what.starts_with(kind) || what.contains(&format!(" {kind},")),
            },
            "{variant} on {item}: {what}"
        );
        if stream == "e2" {
            // The port's row is the altered engine's, byte for byte.
            let row = what.split(' ').nth(2).expect("the port's row");
            assert_eq!(
                sha256(row.as_bytes()),
                p["variant_sha256"],
                "{variant} on {item}"
            );
        }
        eprintln!("planted {variant}: {item} caught at {stream} {kind}:{tic} ({what})");
    }
    // DSIM48 places (level:capture and the variant's digest).
    for (variant, item, fault) in [
        ("pause_keep", "PAUSE2", PlantedFault::PauseKeep),
        ("e2next", "SECRET2", PlantedFault::SecretReturnToFour),
    ] {
        let p = place(variant, item);
        let (l, c) = p["dsim48_place"].split_once(':').unwrap();
        let (l, c): (i64, i64) = (l.parse().unwrap(), c.parse().unwrap());
        let d = drive(item, &at(fault));
        let (_, got) = d.first.get("capture").expect(variant).clone();
        let got: Vec<&str> = got.split([':', ' ']).collect();
        // A later level's capture 0 is inside the load tic: the session's first view of the
        // level is its capture 1, whose variant digest the V row gives too.
        let (c, sha) = match (c, l) {
            (0, 1..) => (1, &p["dsim48_seen_sha256"]),
            _ => (c, &p["dsim48_variant_sha256"]),
        };
        assert_eq!(
            got,
            [l.to_string(), c.to_string(), sha.clone()],
            "{variant} on {item}"
        );
        eprintln!(
            "planted {variant}: {item} caught at DSIM48 {}:{}",
            got[0], got[1]
        );
    }
    // `mondo` stops the genuine engine at WI_loadData's lookup of WIA10800 (wi_stuff.c:1614-1615)
    // in the G_Ticker of the intermission's first tic: the port refuses that tic, typed.
    let p = place("mondo", "CHAIN2");
    let tic: i64 = p["genuine_row"].split_once(':').unwrap().1.parse().unwrap();
    let d = drive(
        "CHAIN2",
        &at(PlantedFault::Intermission(WiFault::NoMondoHack)),
    );
    let missing = ResourceError::LumpNotFound("WIA10800".into());
    let load = doom_render::wi_stuff::IntermissionLoadError::Resource(missing);
    let witness = SessionWitness::Display(SessionError::Load(load));
    assert_eq!(d.refusal, Some((tic as usize, witness)), "mondo: {d:?}");
    assert!(d.first.is_empty(), "mondo: equal up to the stop: {d:?}");
    eprintln!("planted mondo: CHAIN2 refused at tic {tic} (WIA10800 not found)");
}

/// A patch 320 wide and one row high, which fits at no node (as `m6a_display.rs`'s).
fn wide_patch() -> Vec<u8> {
    let mut wide = Vec::new();
    for x in [320i16, 1, 0, 0] {
        wide.extend(x.to_le_bytes());
    }
    let post: i32 = 8 + 4 * 320;
    for _ in 0..320 {
        wide.extend(post.to_le_bytes());
    }
    wide.extend([0u8, 1, 0, 4, 0, 0xff]);
    wide
}

/// Where the genuine engine stops, the port refuses, typed (Rust-only safety, from the C):
/// `SFLR6_1` missing stops the first finale frame (`F_TextWrite`'s `W_CacheLumpName`,
/// f_finale.c:274; w_wad.c:399-409) and `VICTORY2` missing the first art frame (f_finale.c:723-724),
/// each a refused frame that ends the session with the finale's state kept; a retail IWAD without
/// `SKY3` stops every load (`R_TextureNumForName`, g_game.c:462; r_data.c:718-729), refused when the
/// data loads, so no sky is ever shown; `D_E2M1` missing stops the first load (S_Start,
/// s_sound.c:235-236, 675), refused at the start. A splat that fits at no node of `lnodes[1]` is
/// refused rather than read past (`WI_drawOnLnode` tests `c[1]` of a one-patch array,
/// wi_stuff.c:455-499, 794; Q-wi_stuff-469).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn missing_lumps_and_an_unplaceable_splat_are_refused() {
    let renamed = |names: &'static [(&'static str, &'static str)]| Opts {
        inputs: Inputs {
            rename: names,
            ..Inputs::default()
        },
        ..Opts::default()
    };
    let missing = |n: &str| DrawRefusal::Lump(ResourceError::LumpNotFound(n.into()));
    let d = drive("BOSSE2M8", &renamed(&[("SFLR6_1", "SFLR6_X")]));
    let w = SessionWitness::FinaleText(missing("SFLR6_1"));
    assert_eq!((&d.refusal, d.first.is_empty()), (&Some((133, w)), true));
    let d = drive("BOSSE8R", &renamed(&[("VICTORY2", "VICTORYX")]));
    let w = SessionWitness::Display(SessionError::Finale(missing("VICTORY2")));
    assert_eq!((&d.refusal, d.first.is_empty()), (&Some((1781, w)), true));
    let no_sky3 = Inputs {
        rename: &[("SKY3", "SKZ3")],
        ..Inputs::default()
    };
    assert!(
        item("E2START", 10, &no_sky3).is_ok(),
        "registered never looks up SKY3"
    );
    assert!(matches!(
        item("E2STARTR", 10, &no_sky3),
        Err(DataError::Resources(ResourceError::TextureNotFound(n))) if n == "SKY3"
    ));
    let no_music = Inputs {
        rename: &[("D_E2M1", "D_E2MX")],
        ..Inputs::default()
    };
    let (data, _, settings, parameters) = item("E2START", 10, &no_music).expect("data");
    let e = Session::new_episode(data, settings, parameters, 2).err();
    assert!(
        matches!(&e, Some(StartError::Sound(w)) if format!("{w:?}").contains("MusicMissing")),
        "{e:?}"
    );
    let splat = Opts {
        inputs: Inputs {
            extra: vec![("WISPLAT", wide_patch())],
            ..Inputs::default()
        },
        ..Opts::default()
    };
    let d = drive("SECRET2", &splat);
    let j = Rows::parse(&read("m7a_session/SECRET2.session"));
    let shown = j
        .of("J")
        .iter()
        .find(|r| int(r, "state") == 1)
        .expect("ShowNextLoc");
    let refused = doom_render::wi_stuff::IntermissionRefusal::SplatDoesNotFit { node: 0 };
    let w = SessionWitness::Display(SessionError::Intermission(refused));
    assert_eq!(d.refusal, Some((int(shown, "tic") as usize, w)), "{d:?}");
}

/// The finale in `DSES` 5 (Rust-only safety): saved after stage 1 begins, its count is checked
/// against Episode 2's threshold (1648, f_finale.c:241), so Episode 1's (1570) is refused.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn dses_version_5_holds_the_episode_2_finale() {
    let (data, cmds, settings, parameters) = item("BOSSE2M8", 10, &Inputs::default()).unwrap();
    let mut s = Session::new_episode(data, settings, parameters, 2).expect("starts");
    for &c in &cmds[..1790] {
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
    }
    let state = s.save_v5().expect("saveable");
    let f = state.base.finale.expect("the finale");
    assert_eq!((f.stage, f.count), (1, 1790 - 1782));
    assert_eq!(
        SessionStateV5::decode(&state.encode()).expect("decodes"),
        state
    );
    for (stage, count) in [
        (1, f.count + 1),
        (0, 1790 - 133),
        (1, f.count + 1648 - 1570),
    ] {
        let mut x = state.clone();
        x.base.finale = Some(doom_render::FinaleView { stage, count });
        assert!(x.check().is_err(), "{stage} {count}");
    }
}

/// `DSES` 5 and `DDSP` 6 (Rust-only safety): round trips; every out-of-domain field refused;
/// versions 4 and 5, and `DDSP` 5 and 6, refusing each other; the configurations and the data's
/// episode kept apart.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn dses_version_5_and_ddsp_version_6_readers() {
    let (data, cmds, settings, parameters) = item("CHAIN2", 10, &Inputs::default()).unwrap();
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
    // A planted fault's display is not saved.
    s.plant_fault(PlantedFault::Intermission(WiFault::NoMondoHack));
    assert!(s.save_v5().is_err());
}

/// The intermission statics of a genuine J row and the `wminfo` of its tic's I row.
fn genuine_wi(
    j: &BTreeMap<String, String>,
    i: &BTreeMap<String, String>,
) -> (Intermission, WbStart) {
    let n = |r: &BTreeMap<String, String>, k: &str| i32::try_from(int(r, k)).unwrap();
    let mut wi = Intermission {
        state: n(j, "state"),
        acceleratestage: n(j, "acceleratestage"),
        cnt: n(j, "cnt"),
        bcnt: n(j, "bcnt"),
        firstrefresh: n(j, "firstrefresh"),
        sp_state: n(j, "sp_state"),
        cnt_kills: n(j, "cnt_kills"),
        cnt_items: n(j, "cnt_items"),
        cnt_secret: n(j, "cnt_secret"),
        cnt_time: n(j, "cnt_time"),
        cnt_par: n(j, "cnt_par"),
        cnt_pause: n(j, "cnt_pause"),
        snl_pointeron: n(j, "snl_pointeron") != 0,
        ..Intermission::default()
    };
    let anims = list(j, "anim_ctr").into_iter().zip(list(j, "anim_nexttic"));
    for (a, (ctr, nexttic)) in wi.anims.iter_mut().zip(anims) {
        *a = Anim {
            ctr: ctr as i32,
            nexttic: nexttic as i32,
        };
    }
    let wbs = WbStart {
        epsd: n(i, "epsd"),
        didsecret: n(i, "didsecret") != 0,
        last: n(i, "last"),
        next: n(i, "next"),
        maxkills: n(i, "maxkills"),
        maxitems: n(i, "maxitems"),
        maxsecret: n(i, "maxsecret"),
        partime: n(i, "partime"),
        plyr: WbPlayer {
            skills: n(i, "skills"),
            sitems: n(i, "sitems"),
            ssecret: n(i, "ssecret"),
            stime: n(i, "stime"),
        },
    };
    (wi, wbs)
}

/// `DSES` 5's animation rule (`Intermission::reachable`) against the genuine intermissions
/// (Rust-only safety, from the C): it takes every J row of CHAIN2, SECRET2 and PAUSE2, and each
/// bound on the `bcnt` of the last `WI_initAnimatedBack` is exact, shown on both sides from genuine
/// rows: at least 2 in "you are here" and in the last ten tics, which begin 1 to 140 tics after it
/// (wi_stuff.c:730-769, 1335-1345, 1413-1422, 1470-1498).
#[test]
fn the_animation_rule_takes_every_genuine_tic_and_its_bounds_are_exact() {
    let genuine = |name: &str| {
        let rows = Rows::parse(&read(&format!("m7a_session/{name}.session")));
        (rows.of("J").iter())
            .map(|j| {
                let tic = int(j, "tic");
                (tic, genuine_wi(j, rows.at("I", tic).expect("an I row")))
            })
            .collect::<BTreeMap<_, _>>()
    };
    let ok = |(wi, w): &(Intermission, WbStart)| wi.reachable(w) == Ok(());
    let mut rows = 0;
    for name in ["CHAIN2", "SECRET2", "PAUSE2"] {
        for (tic, x) in genuine(name) {
            assert!(ok(&x), "{name} tic {tic}: {:?}", x.0.reachable(&x.1));
            rows += 1;
        }
    }
    // `bcnt` and the reset's `nexttic`s `d` later: the same intermission reset `d` tics later.
    let shift = |(wi, w): &(Intermission, WbStart), d: i32| {
        let mut x = *wi;
        x.bcnt += d;
        x.anims[..9].iter_mut().for_each(|a| a.nexttic += d);
        (x, *w)
    };
    let (chain, secret) = (genuine("CHAIN2"), genuine("SECRET2"));
    // "You are here" at its first tic (CHAIN2 77: bcnt 6, reset at 6): a reset at 2, not at 1.
    let snl = chain[&77];
    assert_eq!((snl.0.state, snl.0.bcnt, snl.0.cnt), (1, 6, 140));
    assert!(ok(&shift(&snl, -4)) && !ok(&shift(&snl, -5)));
    // The last ten tics (CHAIN2 118: bcnt 47, reset at 6): a reset at 2, not at 1.
    let ns = chain[&118];
    assert_eq!((ns.0.state, ns.0.bcnt, ns.0.anims[1].nexttic), (-1, 47, 7));
    assert!(ok(&shift(&ns, -4)) && !ok(&shift(&ns, -5)));
    // Begun 2 tics after the reset (SECRET2 326: bcnt 121, cnt 10, reset at 119): 1, not 0.
    let mut x = secret[&326];
    assert_eq!(
        (x.0.state, x.0.bcnt, x.0.cnt, x.0.anims[0].nexttic),
        (-1, 121, 10, 120)
    );
    x.0.cnt = 9;
    assert!(ok(&x));
    x.0.cnt = 8;
    assert!(!ok(&x));
    // 140 tics after it, not 141: CHAIN2's "you are here" run out with no press.
    let (mut wi, w) = snl;
    let (mut latches, mut rng) = (Latches::default(), DoomRng::default());
    while wi.state == 1 {
        wi.ticker(&w, 0, &mut latches, &mut rng);
        assert!(ok(&(wi, w)), "bcnt {}", wi.bcnt);
    }
    assert_eq!((wi.bcnt, wi.cnt), (146, 10));
    wi.ticker(&w, 0, &mut latches, &mut rng);
    assert!(ok(&(wi, w)));
    wi.cnt = 10;
    assert!(!ok(&(wi, w)));
    // SECRET2 119 (the last ten tics begun at bcnt 49, reset at 8) read as reset at 0 or at 49.
    let as_reset = |ctr: [i32; 9], nexttic: [i32; 9]| {
        let mut x = secret[&119];
        for (k, a) in x.0.anims[..9].iter_mut().enumerate() {
            *a = Anim {
                ctr: ctr[k],
                nexttic: nexttic[k],
            };
        }
        x
    };
    assert!(ok(&secret[&119]));
    let at0 = as_reset(
        [-1, -1, -1, -1, -1, -1, -1, 2, 0],
        [1, 1, 1, 1, 1, 1, 1, 56, 56],
    );
    assert!(!ok(&at0));
    assert!(!ok(&as_reset([-1; 9], [50; 9])));
    eprintln!("animation rule: {rows} genuine J rows taken, 4 bounds shown on both sides");
}

/// A level state of `DSES` 5 with the tenth animation slot written (Rust-only safety): Episode 2's
/// map has nine animations (`NUMANIMS[1]`, wi_stuff.c:263-268), so SECRET2 in E2M9 (tic 136) with
/// the tenth slot made `ctr` 2, `nexttic` 12345 is refused by the check, the reader and the restore.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn a_level_state_with_the_tenth_animation_written_is_refused() {
    let (data, cmds, settings, parameters) = item("SECRET2", 10, &Inputs::default()).unwrap();
    let mut s = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
    for &c in &cmds[..=136] {
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
    }
    assert_eq!((s.gamestate(), s.map()), (GameState::Level, 9));
    let state = s.save_v5().expect("saveable");
    assert!(Session::restore_v5(data.clone(), &state, s.level().clone()).is_ok());
    let mut x = state;
    x.base.wi.anims[9] = Anim {
        ctr: 2,
        nexttic: 12345,
    };
    let refused = |e: &DsesError| matches!(e, DsesError::Inconsistent("the tenth animation"));
    assert!(x.check().is_err_and(|e| refused(&e)));
    assert!(SessionStateV5::decode(&x.encode()).is_err_and(|e| refused(&e)));
    assert!(Session::restore_v5(data, &x, s.level().clone()).is_err_and(|e| refused(&e)));
}

/// An item's episode session at screen size 10 after tic `tic` (melts included), and its data.
fn session_at(name: &str, tic: usize, edit: &Inputs) -> (Arc<SessionData>, Session) {
    let (data, cmds, settings, parameters) = item(name, 10, edit).expect("session data");
    let mut s = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
    for &c in &cmds[..=tic] {
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
    }
    (data, s)
}

/// `DSES` 5's rules on what an intermission leaves (Rust-only safety, from the C; Z21): SECRET2
/// after tic 136 is in E2M9 after E2M5's intermission, CHAIN2 after tic 73 in the tally at
/// `sp_state` 1 (`bcnt` 2, `cnt_pause` 33), after tic 100 in "you are here" at `cnt` 117, after
/// tic 118 at the last ten tics' first and after tic 140 in E2M2. Each genuine state is accepted;
/// each edit, a value no tic of the C leaves there, is refused by the check and the reader with
/// the rule named (`cnt_pause` 0 after the tally, wi_stuff.c:1427-1430; `snl_pointeron` against
/// `(cnt & 31) < 20`, 761-768).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn dses_version_5_refuses_intermission_statics_no_tic_leaves() {
    type Edit = fn(&mut SessionStateV5);
    let statics = "the intermission's statics";
    let cases: [(&str, usize, Edit, &str); 15] = [
        (
            "SECRET2",
            136,
            |x| x.base.wi.anims[0].ctr = 2,
            "anim nexttic",
        ),
        (
            "SECRET2",
            136,
            |x| x.base.wi.anims[0].nexttic = 99999,
            "anim nexttic",
        ),
        ("SECRET2", 136, |x| x.base.wminfo.epsd = 0, "wminfo map"),
        (
            "SECRET2",
            136,
            |x| x.base.wminfo.partime = 0,
            "wminfo partime",
        ),
        (
            "SECRET2",
            136,
            |x| x.base.wi.bcnt = 0,
            "firstrefresh or bcnt",
        ),
        (
            "SECRET2",
            136,
            |x| x.base.wi.sp_state = 1,
            "a finished tally",
        ),
        ("SECRET2", 136, |x| x.base.wi.snl_pointeron = false, statics),
        ("CHAIN2", 73, |x| x.base.wi.cnt_pause = 35, statics),
        ("CHAIN2", 73, |x| x.base.wi.cnt_pause = 34, statics),
        ("CHAIN2", 118, |x| x.base.wi.acceleratestage = 1, statics),
        ("CHAIN2", 118, |x| x.base.wi.snl_pointeron = false, statics),
        ("SECRET2", 136, |x| x.base.wi.cnt_pause = 0, statics),
        ("CHAIN2", 118, |x| x.base.wi.cnt_pause = 0, statics),
        ("CHAIN2", 140, |x| x.base.wi.cnt_pause = 0, statics),
        ("CHAIN2", 100, |x| x.base.wi.snl_pointeron ^= true, statics),
    ];
    let mut states: BTreeMap<(&str, usize), SessionStateV5> = BTreeMap::new();
    for (name, tic, edit, why) in cases {
        let state = states.entry((name, tic)).or_insert_with(|| {
            let state = session_at(name, tic, &Inputs::default()).1.save_v5();
            let state = state.expect("saveable");
            assert!(state.check().is_ok(), "{name} {tic}");
            state
        });
        let mut x = state.clone();
        edit(&mut x);
        let refused = |e: DsesError| matches!(e, DsesError::Inconsistent(w) if w == why);
        assert!(x.check().is_err_and(refused), "{name} {tic}: {why}");
        assert!(
            SessionStateV5::decode(&x.encode()).is_err_and(refused),
            "{why}"
        );
    }
}

/// The episode session's typed refusals (Rust-only safety): a session over data with a planted
/// sky (`sky2`) is not saved and no state is restored over that data, as every planted fault; an
/// episode display refuses `DDSP` 3, 4 and 5 saves; the chain refuses episodes 0, 3 and 4 at a
/// start and at a restore (`Music::level_in`, s_sound.c:218-238).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_episode_session_refusal_values_are_typed() {
    use doom_sound::chain::ChainSound;
    use doom_sound::chain_pause::ChainSoundStateV4;
    let sky = Inputs {
        sky: Some(SessionMode::Retail),
        ..Inputs::default()
    };
    let (planted, p) = session_at("CHAIN2S", 100, &sky);
    assert!(matches!(p.save_v5(), Err(DsesError::NotSaveable)));
    let (data, s) = session_at("CHAIN2S", 100, &Inputs::default());
    let state = s.save_v5().expect("saveable");
    let restore = |d: &Arc<SessionData>| Session::restore_v5(d.clone(), &state, s.level().clone());
    assert!(matches!(restore(&planted), Err(DsesError::PlantedData)));
    assert!(restore(&data).is_ok());
    let (d, v6) = (
        s.display(),
        Err(doom_render::SessionStateRefusal::EpisodeSavesVersion6),
    );
    assert_eq!(d.session_state_v3_checked().map(drop), v6);
    assert_eq!(d.session_state_v4_checked().map(drop), v6);
    assert_eq!(d.session_state_v5_checked().map(drop), v6);
    let mut dir = doom_render::LumpDirectory::new();
    for f in files("CHAIN2S", &Inputs::default()).0 {
        let wad = doom_wad::Wad::parse(&f, doom_wad::Limits::default()).expect("a WAD");
        dir.add_wad(&wad).expect("lumps");
    }
    let caps = doom_sound::lumps::SoundCaps::default();
    let set = Arc::new(doom_sound::lumps::SoundSet::load(&dir, caps).expect("sounds"));
    let (music, config) = (data.music(), s.sound().config());
    let sound = ChainSoundStateV4 {
        state: state.base.sound.state.clone(),
        pause: state.v4.sound,
    };
    for e in [0u8, 3, 4] {
        let start = ChainSound::new_pause_episode(set.clone(), music, config, 1, e);
        assert_eq!(start.err(), Some(ChainRefusal::Episode(e)));
        let back = ChainSound::restore_v4_episode(set.clone(), music, &sound, s.level(), config, e);
        assert_eq!(back.err(), Some(ChainStateError::Episode(e)));
    }
}

/// `F_StartFinale`'s episodes and Episode 2's text time (Rust-only, from the C): the finale of
/// episodes 1 and 2 starts, 0, 3 and 4 are refused with their value (f_finale.c:116-137); Episode
/// 2's stage 1 comes after `strlen(e2text) * TEXTSPEED + TEXTWAIT` = 466 * 3 + 250 tics
/// (f_finale.c:241).
#[test]
fn the_finale_starts_episodes_1_and_2_and_episode_2_waits_1648_tics() {
    use doom_game::session::finale::{FinaleRefusal, stage_threshold, start_episode};
    for e in [0, 3, 4] {
        assert_eq!(start_episode(e), Err(FinaleRefusal::Episode(e)), "{e}");
    }
    assert!(start_episode(1).is_ok() && start_episode(2).is_ok());
    assert_eq!((E2TEXT.len(), stage_threshold(E2TEXT)), (466, 1648));
}

/// A WAD set without `D_E2M2` (Rust-only safety, from the C): CHAIN2 runs E2M1 and its
/// intermission, and the load of E2M2 stops where `S_Start`'s lookup stops the genuine engine
/// (`mus_e1m1 + (gameepisode-1)*9 + gamemap-1`, s_sound.c:235-236, 675; w_wad.c:399-409), naming
/// `D_E2M2`; a state saved in E2M2 over every lump restores over that set with `D_E2M2` named too.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn a_missing_episode_2_music_lump_is_named_at_its_load_and_at_a_restore() {
    let missing = Music::EpisodeLevel { episode: 2, map: 2 };
    assert_eq!(missing.lump_name(), "d_e2m2");
    let no_e2m2 = || Inputs {
        rename: &[("D_E2M2", "D_E2MX")],
        ..Inputs::default()
    };
    let rows = Rows::parse(&read("m7a_session/CHAIN2.session"));
    let load = (rows.of("L").iter())
        .find(|r| int(r, "map") == 2)
        .map_or(-1, |r| int(r, "tic"));
    let d = drive(
        "CHAIN2",
        &Opts {
            inputs: no_e2m2(),
            ..Opts::default()
        },
    );
    let w = SessionWitness::Sound(SoundWitness::Chain(ChainRefusal::MusicMissing {
        music: missing,
        tic: Some(load as u64),
    }));
    assert_eq!(
        (&d.refusal, d.first.is_empty()),
        (&Some((load as usize, w)), true)
    );
    let (full, cmds, settings, parameters) = item("CHAIN2", 10, &Inputs::default()).unwrap();
    let mut s = Session::new_episode(full, settings, parameters, 2).expect("starts");
    for &c in &cmds {
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
    }
    assert_eq!((s.gamestate(), s.map()), (GameState::Level, 2));
    let state = s.save_v5().expect("saveable");
    let (data, ..) = item("CHAIN2", 10, &no_e2m2()).unwrap();
    assert!(matches!(
        Session::restore_v5(data, &state, s.level().clone()),
        Err(DsesError::SoundRestore(ChainStateError::MusicMissing(m))) if m == missing
    ));
}

/// The episode session's demo reader (Rust-only, from the C): a demo of any episode read with its
/// raw header bytes and started as `G_DoPlayDemo` starts it after `G_InitNew`'s clamps in the
/// mode (g_game.c:1379-1412), an episode other than 2 refused; the writer's bytes (g_game.c:1555-1566)
/// read back; the file names with the episode and the mode token.
#[test]
fn the_episode_demo_reader_clamps_as_g_initnew_and_names_its_file() {
    use doom_game::app::Timestamp;
    use doom_game::session::demo::{episode_session_name, mode_of_session_name};
    let (reg, ret) = (SessionMode::Registered, SessionMode::Retail);
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    let cmd = |b| TicCommand {
        forward: 25,
        side: -3,
        angle_turn: 0x0100,
        buttons: b,
    };
    let demo = EpisodeDemo {
        episode: 2,
        map: 5,
        skill: 4,
        parameters: both,
        commands: vec![cmd(0), cmd(0x81), cmd(1)],
    };
    let bytes = demo.bytes().expect("written");
    assert_eq!(bytes[..13], [110, 4, 2, 5, 0, 1, 1, 0, 0, 1, 0, 0, 0]);
    for mode in [reg, ret] {
        assert_eq!(EpisodeDemo::parse(&bytes, mode), Ok(demo.clone()));
    }
    let with = |i: usize, v: u8| {
        let mut b = bytes.clone();
        b[i] = v;
        b
    };
    // (byte, value, registered, retail): the clamped start, or the clamped episode refused
    let start = |e: u8, m: u8, s: u8| Ok((e, m, s));
    for (i, v, r, t) in [
        (3, 0, start(2, 1, 4), start(2, 1, 4)),
        (3, 10, start(2, 9, 4), start(2, 9, 4)),
        (3, 255, start(2, 9, 4), start(2, 9, 4)),
        (1, 9, start(2, 5, 4), start(2, 5, 4)),
        (1, 0, start(2, 5, 0), start(2, 5, 0)),
        (2, 0, Err(1), Err(1)),
        (2, 1, Err(1), Err(1)),
        (2, 3, Err(3), Err(3)),
        (2, 4, Err(3), Err(4)),
        (2, 200, Err(3), Err(4)),
    ] {
        let b = with(i, v);
        for (mode, want) in [(reg, r), (ret, t)] {
            let got = EpisodeDemo::parse(&b, mode)
                .map(|d| (d.episode, d.map, d.skill))
                .map_err(|e| match e {
                    EpisodeDemoError::Episode(e) => e,
                    other => panic!("{other:?}"),
                });
            assert_eq!(got, want, "byte {i} = {v}, {mode:?}");
        }
    }
    let header = doom_sim::demo::DemoError::Header { index: 8, value: 1 };
    assert_eq!(
        EpisodeDemo::parse(&with(8, 1), reg),
        Err(EpisodeDemoError::Demo(header))
    );
    let t = Timestamp {
        year: 2026,
        month: 12,
        day: 17,
        hour: 9,
        minute: 5,
        second: 7,
    };
    let name = episode_session_name(2, 5, 4, ret, t);
    assert_eq!(name, "E2M5-skill4-retail-20261217-090507.lmp");
    assert_eq!(mode_of_session_name(&name), None, "not an Episode 1 name");
    let e1 = doom_game::session::demo::session_mode_name(5, 4, reg, t);
    assert_eq!(e1, "E1M5-skill4-registered-20261217-090507.lmp");
}

/// `G_InitNew`'s clamp of a played demo's header (Z7): `CLAMPM0` (map byte 0) and `CLAMPM10`
/// (map byte 10) start where the genuine engine started them (their `L` rows: E2M1, E2M9) and
/// equal every genuine stream; `CLAMPE0` (episode byte 0) is episode 1, map 1 after the clamp, as
/// the genuine engine plays it, and the episode session refuses that before tic 0. The bytes
/// without the clamp, as the variants `mapclamp`, `mapclamp9` and `epclamp` take them, are
/// refused before the first level, where those variants stop (their `V` rows: session `L:-1`).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_demo_header_clamps_start_where_the_genuine_engine_starts() {
    let index = Rows::parse(&read("m7a_session.txt"));
    let level0 = |name: &str| {
        let l = (index.of("L").iter())
            .find(|r| r["item"] == name && int(r, "level") == 0)
            .expect("an L row")
            .clone();
        (int(&l, "episode") as u8, int(&l, "map") as u8)
    };
    for name in ["CLAMPM0", "CLAMPM10"] {
        let (_, cmds, settings, _) = item(name, 10, &Inputs::default()).expect("data");
        assert_eq!((2, settings.map), level0(name), "{name}");
        let d = drive(name, &Opts::default());
        assert_eq!(d.first, BTreeMap::new(), "{name}");
        assert_eq!((d.tics, cmds.len(), &d.refusal), (35, 35, &None), "{name}");
        assert_eq!(d.captures, seen_captures(name), "{name}");
        assert_eq!(d.sound_rows, golden(name, 10).sound_rows, "{name}");
        assert_eq!((d.e2_rows, d.z_totals), (golden(name, 10).e2.len(), 5));
        eprintln!(
            "{name}: E2M{}, {} tics, {} session rows, {} captures, {} sound rows equal",
            settings.map, d.tics, d.session_rows, d.captures, d.sound_rows
        );
    }
    let (files, lmp) = files("CLAMPE0", &Inputs::default());
    let (h, _) = doom_sim::demo::parse_demo_episode(&lmp).expect("a demo");
    let s = h.start(doom_sim::GameMode::Registered);
    assert_eq!((h.episode, (s.episode, s.map)), (0, level0("CLAMPE0")));
    let e = EpisodeDemo::parse(&lmp, SessionMode::Registered);
    assert_eq!(e, Err(EpisodeDemoError::Episode(1)));
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let setting = ModeSetting::Force(SessionMode::Registered);
    let raw = SessionData::load_episode(&refs, &[], setting, h.episode);
    assert!(matches!(raw, Err(DataError::Episode(0))), "{raw:?}");
    for (name, map) in [("CLAMPM0", 0), ("CLAMPM10", 10)] {
        let (data, _, settings, parameters) = item(name, 10, &Inputs::default()).unwrap();
        let raw = SessionSettings { map, ..settings };
        let e = Session::new_episode(data, raw, parameters, 2).err();
        assert_eq!(e, Some(StartError::Domain), "{name}");
    }
}

/// A host keeping every file the app saves, and a clock of one update a millisecond.
#[derive(Default)]
struct Files {
    saved: Vec<(String, Vec<u8>)>,
    now: u64,
}

impl doom_game::app::Host for Files {
    fn timestamp(&mut self) -> doom_game::app::Timestamp {
        doom_game::app::Timestamp::default()
    }
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn save(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        self.saved.push((name.to_owned(), bytes.to_vec()));
        Ok(())
    }
}

/// Runs the app until its session has run one more tic (melts included) or it stops playing.
fn one_tic(app: &mut doom_game::app::App, host: &mut Files) {
    let t = app.tic();
    while app.tic() == t && app.mode() == &doom_game::app::Mode::Playing {
        host.now += 1000;
        assert!(host.now < 1 << 40, "stalled at {t}");
        app.update(host.now, host);
    }
}

/// The app on the episode session's data of an item's WADs, as doom-play loads it.
fn episode_app(
    name: &str,
    edit: &Inputs,
    mode: SessionMode,
    map: u8,
    skill: u8,
    parameters: GameParameters,
) -> (doom_game::app::App, Files) {
    let (files, _) = files(name, edit);
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let setting = ModeSetting::Force(mode);
    let data =
        doom_game::app::GameData::load_episode_session(&refs, setting, 2, map, skill, parameters)
            .expect("the episode session");
    assert_eq!(data.episode(), 2);
    let mut host = Files::default();
    let cfg = doom_game::app::SessionConfig::default();
    (doom_game::app::App::new(data, cfg, &mut host), host)
}

/// The app records an Episode 2 session (Rust-only, through the same code as doom-play): in each
/// mode, walking E2M1 to its exit with the original's pause in the level and in the intermission
/// (Nightmare with `-respawn` and `-fast` in registered, skill 3 in retail). The demo is named
/// `E2M1-skill<n>-<mode>-...`, holds the episode byte 2, the skill, both parameter bytes and the
/// three pause commands (g_game.c:426-430, 1555-1566), reads back through `EpisodeDemo`, and
/// replays through a fresh episode session to the same `DSES` 5 state; a restart is a fresh
/// session of the same settings with an empty recording.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_app_records_an_episode_session_that_replays_in_both_modes() {
    use doom_game::app::PAUSE_COMMAND;
    use doom_game::input::keys::{KEY_PAUSE, KEY_UPARROW};
    use doom_game::session::demo::replay_finale_and_melt;
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    let none = GameParameters::default();
    for (mode, skill, p) in [
        (SessionMode::Registered, 4, both),
        (SessionMode::Retail, 3, none),
    ] {
        let (mut app, mut host) = episode_app("PAUSE2", &Inputs::default(), mode, 1, skill, p);
        let mut held = false;
        for t in 0..170 {
            let up = t < 20 || (36..120).contains(&t);
            if up != held {
                app.key(KEY_UPARROW, up, &mut host);
                held = up;
            }
            if [20, 36, 130].contains(&t) {
                app.key(KEY_PAUSE, true, &mut host);
                app.key(KEY_PAUSE, false, &mut host);
            }
            one_tic(&mut app, &mut host);
        }
        let played = app.session().expect("a session");
        assert_eq!(
            (played.gamestate(), played.map()),
            (GameState::Intermission, 1)
        );
        let pauses: Vec<usize> = (app.recorder().commands().iter().enumerate())
            .filter_map(|(t, c)| (c.buttons == PAUSE_COMMAND).then_some(t))
            .collect();
        assert_eq!(pauses, [20, 36, 130], "{mode:?}");
        let state = |s: &Session| s.save_v5().expect("saveable").encode();
        let (want, data) = (state(played), Arc::clone(played.data()));
        app.quit(&mut host);
        let (name, bytes) = host.saved.last().expect("a demo file").clone();
        assert!(
            name.starts_with(&format!("E2M1-skill{skill}-{}-", mode.word())),
            "{name}"
        );
        let (r, f) = (u8::from(p.respawn), u8::from(p.fast));
        assert_eq!(bytes[..7], [110, skill, 2, 1, 0, r, f]);
        let demo = EpisodeDemo::parse(&bytes, mode).expect("the episode reader");
        assert_eq!(demo.commands, app.recorder().commands());
        assert_eq!(demo.bytes().expect("written"), bytes);
        let settings = SessionSettings {
            map: 1,
            skill,
            screenblocks: 10,
        };
        let mut s = Session::new_episode(data.clone(), settings, p, 2).expect("starts");
        let end = replay_finale_and_melt(&mut s, &demo.commands, |_, _| {}, |_, _, _| {});
        assert_eq!((end, state(&s)), (None, want), "{mode:?}");
        app.restart(&mut host);
        let fresh = Session::new_episode(data, settings, p, 2).expect("a new game");
        let s = app.session().expect("restarted");
        assert_eq!((s.gametic(), state(s)), (0, state(&fresh)));
        assert!(app.recorder().is_empty());
        eprintln!(
            "{mode:?}: {name}, {} tics replayed equal",
            demo.commands.len()
        );
    }
}

/// The app's text for Episode 2's art screen (Rust-only): BOSSE8R played through the app with
/// `VICTORY2` missing (the up arrow held 30 tics, as its demo's walk) ends refused at session tic
/// 1781, where the genuine engine's `F_Drawer` stops (f_finale.c:722-725; the item's golden), and
/// the end line names `VICTORY2` and Episode 2's map, never Episode 1's art.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_app_names_victory2_when_episode_2_has_no_art_screen() {
    use doom_game::app::{Ending, Mode};
    let edit = Inputs {
        rename: &[("VICTORY2", "VICTORYX")],
        ..Inputs::default()
    };
    let none = GameParameters::default();
    let (mut app, mut host) = episode_app("BOSSE8R", &edit, SessionMode::Retail, 8, 3, none);
    app.key(doom_game::input::keys::KEY_UPARROW, true, &mut host);
    while app.mode() == &Mode::Playing {
        if app.tic() == 30 {
            app.key(doom_game::input::keys::KEY_UPARROW, false, &mut host);
        }
        one_tic(&mut app, &mut host);
    }
    let Mode::Ended(Ending::Refused { tic, .. }) = app.mode().clone() else {
        panic!("{:?}", app.mode());
    };
    let line = app.session_summary().expect("a session");
    assert_eq!(tic, 1781, "{line}");
    for want in [
        "game mode retail (forced by --game-mode), started at E2M8 skill 3, ended in the finale \
         (after E2M8) after 1782 tics",
        "its art screen (VICTORY2) was refused at session tic 1781",
        "The original stops here too. The art screen of Episode 2 is VICTORY2 in every mode.",
    ] {
        assert!(line.contains(want), "{line}");
    }
    assert!(
        !line.contains("HELP2") && !line.contains("CREDIT"),
        "{line}"
    );
    let (name, bytes) = host.saved.last().expect("the demo").clone();
    let demo = EpisodeDemo::parse(&bytes, SessionMode::Retail).expect("the reader");
    // the refused art tic's command is kept: its F_Ticker ran before the drawer stopped
    assert_eq!((demo.map, demo.commands.len()), (8, 1782), "{name}");
}

/// The episode session's launch refusals (Rust-only, each where the genuine engine's first load
/// stops): the start map missing (`P_SetupLevel`'s `W_GetNumForName`, p_setup.c:644), its music
/// missing (`S_Start`, s_sound.c:235-236; U10), `SKY3` missing in retail (`G_DoLoadLevel`,
/// g_game.c:458-464; Z15), Episode 1 asked of the episode session (Z10), and Episode 1's data
/// alone (as a shareware IWAD's) asked for Episode 2 (Z8).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_episode_session_refuses_a_launch_its_data_cannot_start() {
    use doom_game::app::{GameData, LoadError};
    let load = |files: Vec<Vec<u8>>, mode, episode| {
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let none = GameParameters::default();
        GameData::load_episode_session(&refs, ModeSetting::Force(mode), episode, 1, 3, none)
    };
    let renamed = |from: &'static str, to: &'static str| Inputs {
        rename: Box::leak(Box::new([(from, to)])),
        ..Inputs::default()
    };
    let reg = SessionMode::Registered;
    let e = load(files("E2START", &renamed("E2M1", "E2X1")).0, reg, 2).err();
    assert!(
        matches!(&e, Some(LoadError::SessionStart(StartError::Map(_)))),
        "{e:?}"
    );
    let e = load(files("E2START", &renamed("D_E2M1", "D_E2MX")).0, reg, 2).err();
    assert!(
        matches!(&e, Some(LoadError::SessionStart(StartError::Sound(_)))),
        "{e:?}"
    );
    assert!(e.unwrap().to_string().contains("a music lump is missing"));
    let e = load(
        files("E2STARTR", &renamed("SKY3", "SKZ3")).0,
        SessionMode::Retail,
        2,
    )
    .err();
    assert!(
        matches!(&e, Some(LoadError::Session(DataError::Resources(ResourceError::TextureNotFound(n)))) if n == "SKY3"),
        "{e:?}"
    );
    let e = load(files("E2START", &Inputs::default()).0, reg, 1).err();
    assert!(
        matches!(&e, Some(LoadError::Session(DataError::Episode(1)))),
        "{e:?}"
    );
    let episode1: Vec<Vec<u8>> = ["tests/reference/m6a_wads/episode.wad"]
        .into_iter()
        .chain(WADSET)
        .map(|w| std::fs::read(m6a::root(w)).expect("WAD"))
        .collect();
    // the first of Episode 2's lumps the load looks up and finds missing: the start's music
    let e = load(episode1, reg, 2).err();
    assert!(
        matches!(&e, Some(LoadError::SessionStart(StartError::Sound(_)))),
        "{e:?}"
    );
}

/// Recordings doom-play made, against the genuine engine (local only): `M7A_PLAY_CHECK` names the
/// directory `tools/local/m7a_play_check.py` wrote (its `m7a_session.txt` with an `I` and `L`
/// rows per recording, the genuine streams and DSIM48 digests under `m7a_session/`, the WADs in
/// `m7a_play_check.wads` and the demos under `demos/`). Each recording is driven as an item; one
/// line per recording, `PLAYCHECK,item,tics,session rows,captures,frames,frames masked,frames
/// undefined,sound rows,E2 rows,paused frames,first difference` (by tic, or `equal`; the frames
/// as `frame_rows` compares them, the paused frames where the directory holds the pause stream),
/// which the tool reads.
#[test]
#[ignore = "local only: M7A_PLAY_CHECK (tools/local/m7a_play_check.py); nothing without it"]
fn play_check_recordings_equal_the_genuine_engine() {
    // CI runs every ignored test of this file with M7A_SESSION_INPUTS only
    if play_check().is_none() {
        eprintln!("M7A_PLAY_CHECK is not set: no recordings to check");
        return;
    }
    let mut failed = 0;
    for i in Rows::parse(&read("m7a_session.txt")).of("I") {
        let name = i["item"].as_str();
        let (d, g) = (drive(name, &Opts::default()), golden(name, 10));
        let mut diff: Vec<(i64, String)> = (d.first.iter())
            .map(|(k, (t, w))| (*t, format!("{k} at {t}: {w}")))
            .collect();
        let tics = usize::try_from(int(i, "tics")).unwrap();
        let frames = g.frames.as_ref().map_or(0, BTreeMap::len);
        for (what, got, want) in [
            ("tics", d.tics, tics),
            ("captures", d.captures, seen_captures(name)),
            ("sound rows", d.sound_rows, g.sound_rows),
            ("frames", d.frames + d.frames_undefined, frames),
            ("E2 rows", d.e2_rows, g.e2.len()),
            ("paused frames", d.paused_frames, paused(&g)),
        ] {
            if got != want {
                diff.push((i64::MAX, format!("{what} {got} genuine {want}")));
            }
        }
        if let Some((t, w)) = &d.refusal {
            diff.push((*t as i64, format!("refused at {t}: {w:?}")));
        }
        diff.sort();
        let first = diff.first().map_or("equal".into(), |d| d.1.clone());
        println!(
            "PLAYCHECK,{name},{},{},{},{},{},{},{},{},{},{first}",
            d.tics,
            d.session_rows,
            d.captures,
            d.frames,
            d.frames_masked,
            d.frames_undefined,
            d.sound_rows,
            d.e2_rows,
            d.paused_frames
        );
        failed += usize::from(!diff.is_empty());
    }
    assert_eq!(failed, 0, "recordings differing from the genuine engine");
}

/// The play check's recordings at screen size 11, those whose genuine frames at that size the
/// directory holds (`ITEM.sb11.frames`, written by `tools/local/episode_session_real.py`): every
/// stream compared as at size 10, the frames at size 11. One line per recording,
/// `PLAYCHECK11,item,tics,frames,frames masked,frames undefined,first difference` (by tic, or
/// `equal`), which the tool reads.
#[test]
#[ignore = "local only: M7A_PLAY_CHECK (tools/local/episode_session_real.py); nothing without it"]
fn play_check_recordings_at_screen_size_11_equal_the_genuine_engine() {
    // CI runs every ignored test of this file with M7A_SESSION_INPUTS only
    if play_check().is_none() {
        eprintln!("M7A_PLAY_CHECK is not set: no recordings to check");
        return;
    }
    let mut failed = 0;
    for i in Rows::parse(&read("m7a_session.txt")).of("I") {
        let name = i["item"].as_str();
        if !exists(&format!("m7a_session/{name}.sb11.frames")) {
            continue;
        }
        let d = drive(
            name,
            &Opts {
                sb: 11,
                ..Opts::default()
            },
        );
        let frames = read_frames(name, 11).map_or(0, |f| f.len());
        let mut diff: Vec<(i64, String)> = (d.first.iter())
            .map(|(k, (t, w))| (*t, format!("{k} at {t}: {w}")))
            .collect();
        match &d.refusal {
            Some((t, w)) => diff.push((*t as i64, format!("refused at {t}: {w:?}"))),
            None if d.frames + d.frames_undefined != frames => {
                diff.push((
                    i64::MAX,
                    format!(
                        "frames {} (and {} undefined) genuine {frames}",
                        d.frames, d.frames_undefined
                    ),
                ));
            }
            None => {}
        }
        diff.sort();
        let first = diff.first().map_or("equal".into(), |d| d.1.clone());
        let (m, u) = (d.frames_masked, d.frames_undefined);
        println!("PLAYCHECK11,{name},{},{},{m},{u},{first}", d.tics, d.frames);
        failed += usize::from(!diff.is_empty());
    }
    assert_eq!(failed, 0, "recordings differing at screen size 11");
}

/// A scripted Episode 2 session recorded through the app as doom-play records it, for
/// `tools/local/m7a_play_check.py` (local only; nothing without `M7A_RECORD`, which is
/// `DIR,MODE,MAP,SKILL,TICS,WAD[,WAD..]`): the up arrow held with turns, a shot, a use and a pause
/// of ten tics, the demo written to DIR under the app's name.
#[test]
#[ignore = "local only: M7A_RECORD (tools/local/m7a_play_check.py); nothing without it"]
fn record_a_scripted_episode_session() {
    use doom_game::input::keys::{
        KEY_LEFTARROW, KEY_PAUSE, KEY_RCTRL, KEY_RIGHTARROW, KEY_UPARROW,
    };
    let Some(spec) = std::env::var_os("M7A_RECORD") else {
        eprintln!("M7A_RECORD is not set: nothing recorded");
        return;
    };
    let spec = spec.into_string().expect("UTF-8");
    let f: Vec<&str> = spec.split(',').collect();
    let mode = if f[1] == "retail" {
        SessionMode::Retail
    } else {
        SessionMode::Registered
    };
    let [map, skill] = [f[2], f[3]].map(|v| v.parse::<u8>().expect("a number"));
    let tics: i64 = f[4].parse().expect("tics");
    let files: Vec<Vec<u8>> = f[5..].iter().map(|p| std::fs::read(p).expect(p)).collect();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let none = GameParameters::default();
    let setting = ModeSetting::Force(mode);
    let data = doom_game::app::GameData::load_episode_session(&refs, setting, 2, map, skill, none)
        .expect("the episode session");
    let mut host = Files::default();
    let cfg = doom_game::app::SessionConfig::default();
    let mut app = doom_game::app::App::new(data, cfg, &mut host);
    // (tic, key, down) in tic order; the pause pressed twice
    let script = [
        (0, KEY_UPARROW, true),
        (60, KEY_RIGHTARROW, true),
        (72, KEY_RIGHTARROW, false),
        (100, KEY_RCTRL, true),
        (104, KEY_RCTRL, false),
        (120, KEY_PAUSE, true),
        (121, KEY_PAUSE, false),
        (130, KEY_PAUSE, true),
        (131, KEY_PAUSE, false),
        (150, KEY_LEFTARROW, true),
        (170, KEY_LEFTARROW, false),
        (200, b' ', true),
        (202, b' ', false),
        (240, KEY_UPARROW, false),
    ];
    while app.mode() == &doom_game::app::Mode::Playing && (app.tic() as i64) < tics {
        let t = app.tic() as i64;
        for &(_, key, down) in script.iter().filter(|s| s.0 == t) {
            app.key(key, down, &mut host);
        }
        one_tic(&mut app, &mut host);
    }
    let mode = format!("{:?}", app.mode());
    app.quit(&mut host);
    let (name, bytes) = host.saved.last().expect("a demo").clone();
    std::fs::write(std::path::Path::new(f[0]).join(&name), &bytes).expect("written");
    let tics = app.recorder().commands().len();
    println!("RECORDED,{name},{tics},{mode}");
}

/// Seeds for the fuzz targets `m7a_session_demo`, `m7a_session_dses5` and `m7a_session_ddsp6`,
/// written under `M7A_SESSION_FUZZ_SEEDS` (outside the repository; without it this does nothing,
/// so CI's `--ignored` run passes over it): every item's demo, and `DSES` 5 with its `DDSP` 6 at
/// tic 0, every 150th tic, either side of each change of game state or pause, and each melt's
/// start. Nothing here is an expectation.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS and M7A_SESSION_FUZZ_SEEDS"]
fn write_fuzz_seeds() {
    let Some(dir) = std::env::var_os("M7A_SESSION_FUZZ_SEEDS").map(PathBuf::from) else {
        return;
    };
    let put = |target: &str, name: &str, bytes: &[u8]| {
        std::fs::create_dir_all(dir.join(target)).expect("seed directory");
        std::fs::write(dir.join(target).join(name), bytes).expect("seed");
    };
    for (name, _) in ITEMS.iter().chain(&CLAMPS) {
        put("m7a_session_demo", name, &files(name, &Inputs::default()).1);
    }
    let save = |state: &SessionStateV5, tag: &str| {
        put("m7a_session_dses5", tag, &state.encode());
        let d = SessionDisplayStateV6 {
            display: state.base.display.clone(),
            pause: state.v4.display,
            episode: state.episode,
        };
        put("m7a_session_ddsp6", tag, &d.encode());
    };
    for name in [
        "CHAIN2", "CHAIN2R", "SECRET2", "PAUSE2", "BOSSE2M8", "REBORN2",
    ] {
        let (data, cmds, settings, parameters) = item(name, 10, &Inputs::default()).unwrap();
        let mut s = Session::new_episode(data, settings, parameters, 2).expect("starts");
        let mut prev: Option<((GameState, bool), SessionStateV5)> = None;
        for (t, &c) in cmds.iter().enumerate() {
            let (key, state) = ((s.gamestate(), s.paused()), s.save_v5().expect("saveable"));
            let changed = prev.as_ref().is_some_and(|p| p.0 != key);
            if let Some((_, p)) = prev.as_ref().filter(|_| changed) {
                save(p, &format!("{name}_{}", t - 1));
            }
            if t % 150 == 0 || changed {
                save(&state, &format!("{name}_{t}"));
            }
            prev = Some((key, state));
            if s.tic_finale_and_melt(c).is_err() {
                break;
            }
            if s.melt_in_progress() {
                save(&s.save_v5().expect("saveable"), &format!("{name}_{t}_melt"));
            }
            while s.melt_in_progress() {
                s.melt_step(&mut Frame::new()).expect("a melt step");
            }
        }
    }
}

use doom_render::SessionRestoreError;

/// `item`'s session with `fault` planted, run until the tic that enters the intermission: the
/// display's `M_Random` index before that tic, the intermission before it and the session after it.
fn first_intermission(name: &str, fault: PlantedFault) -> (u8, Intermission, Session) {
    let (data, cmds, settings, parameters) = item(name, 10, &Inputs::default()).expect("data");
    let mut s = Session::new_episode(data, settings, parameters, 2).expect("starts");
    s.plant_fault(fault);
    for &c in &cmds {
        let (index, wi, was) = (s.display().random_index(), *s.intermission(), s.gamestate());
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
        if was != GameState::Intermission && s.gamestate() == GameState::Intermission {
            return (index, wi, s);
        }
    }
    panic!("{name} never reaches an intermission");
}

/// What the planted faults of the intermission's start leave, from the C (Rust-only, pinned to the
/// altered engines' lines): `SecretReturnToFour` changes only E2M9's normal exit (g_game.c:1065,
/// 1087-1109, a normal exit from E2M1 has `next` = `gamemap`), and `LevelAnimationDraws` makes each of the nine
/// `ANIM_LEVEL` animations `nexttic = bcnt + 1 + (M_Random() % period)` with `period` TICRATE / 3
/// = 11 (wi_stuff.c:527, 240-251), the draws taken in animation order from the display's index.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_planted_intermission_start_faults_leave_the_altered_engines_values() {
    let (_, _, s) = first_intermission("CHAIN2", PlantedFault::SecretReturnToFour);
    assert_eq!((s.map(), s.wminfo().epsd, s.wminfo().next), (1, 1, 1));
    let (index, _, s) = first_intermission("CHAIN2", PlantedFault::LevelAnimationDraws);
    let mut rng = DoomRng::from_indices(0, index);
    for (i, a) in s.intermission().anims[..9].iter().enumerate() {
        // WI_Ticker has run once (bcnt 1): an animation drawn 0 is due at once and may have fired.
        let draw = i32::from(rng.m_random()) % 11;
        if draw != 0 {
            assert_eq!((a.ctr, a.nexttic), (-1, 1 + draw), "animation {i}");
        }
    }
}

/// `AnimationSevenNotHeld` (wi_stuff.c:566-575 with the hold of 568 removed): in the tally, on the
/// `bcnt` animation 7 is due while `wbs->next` is 8, it advances as the others do: `ctr` one more,
/// held at its last frame (`nanims` 3, so 2), and `nexttic = bcnt + period` (11).
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_planted_animation_seven_fault_advances_it_in_the_tally() {
    let (data, cmds, settings, parameters) = item("SECRET2", 10, &Inputs::default()).expect("data");
    let mut s = Session::new_episode(data, settings, parameters, 2).expect("starts");
    s.plant_fault(PlantedFault::AnimationSevenNotHeld);
    let mut advanced = 0;
    for &c in &cmds {
        // The first intermission tic starts from WI_Start's values: `bcnt` 0, `StatCount`, and each
        // animation `ctr` -1 and `nexttic` 1 (wi_stuff.c:519-527, 1327, 1819).
        let mut before = *s.intermission();
        if s.gamestate() != GameState::Intermission {
            before = Intermission {
                anims: [Anim {
                    ctr: -1,
                    nexttic: 1,
                }; 10],
                ..Intermission::default()
            };
        }
        s.tic_finale_and_melt(c).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut Frame::new()).expect("a melt step");
        }
        let wi = s.intermission();
        let due = s.gamestate() == GameState::Intermission
            && s.wminfo().next == 8
            && (before.state, wi.state) == (0, 0)
            && wi.bcnt == before.anims[7].nexttic;
        if due {
            let ctr = (before.anims[7].ctr + 1).min(2);
            assert_eq!(
                (wi.anims[7].ctr, wi.anims[7].nexttic),
                (ctr, wi.bcnt + 11),
                "tic {}",
                s.gametic()
            );
            advanced += 1;
        }
    }
    assert!(advanced > 0, "animation 7 was never due in a tally to E2M9");
}

/// `Intermission::reachable` in "you are here" takes the animations' reset from `cnt` and `bcnt`
/// (`cnt` is set to 140 by `WI_initShowNextLoc` and counts down with `bcnt` counting up,
/// wi_stuff.c:756, 765): CHAIN2's genuine J row at tic 77 is taken, and the same state with `cnt`
/// one lower, which no tic leaves with these animations (their reset was one tic later), is not.
#[test]
fn a_you_are_here_state_whose_count_disagrees_with_its_animations_is_refused() {
    let rows = Rows::parse(&read("m7a_session/CHAIN2.session"));
    let j = rows.at("J", 77).expect("a J row");
    let (wi, w) = genuine_wi(j, rows.at("I", 77).expect("an I row"));
    assert_eq!((wi.state, wi.cnt), (1, 140));
    assert_eq!(wi.reachable(&w), Ok(()));
    let mut off = wi;
    off.cnt -= 1;
    assert!(off.reachable(&w).is_err());
}

/// `files`' WADs with the first THINGS lump after the `map` marker given thing type `kind` (the
/// 10-byte records' type at offset 6).
fn with_thing_type(files: &mut [Vec<u8>], map: &str, kind: u16) {
    for f in files.iter_mut() {
        let le = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        let (n, dir) = (le(f, 4) as usize, le(f, 8) as usize);
        let name = |i: usize| f[dir + 16 * i + 8..dir + 16 * i + 16].to_vec();
        let mut want = map.as_bytes().to_vec();
        want.resize(8, 0);
        if let Some(i) = (0..n).find(|&i| name(i) == want) {
            let (at, size) = (
                le(f, dir + 16 * (i + 1)) as usize,
                le(f, dir + 16 * (i + 1) + 4),
            );
            assert!(size >= 10 && name(i + 1).starts_with(b"THINGS"));
            f[at + 6..at + 8].copy_from_slice(&kind.to_le_bytes());
        }
    }
}

/// The app's exit line for an Episode 2 session that stops at a level it cannot enter, and for
/// one in the intermission, names Episode 2 (Rust-only): CHAIN2's E2M1 is walked to its exit with
/// the up arrow, the intermission passed with the fire key, and E2M2 is then missing (its lump
/// renamed: the load stops, `P_SetupLevel`'s `W_GetNumForName`, p_setup.c:644) or holds a thing
/// of an unknown type (`P_SpawnMapThing`'s `I_Error`, p_mobj.c:759). The line says E2M2, never
/// the Episode 1 sentence's E1M2.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn the_exit_line_of_an_episode_2_session_names_episode_2() {
    use doom_game::app::{Ending, GameData, Mode};
    use doom_game::input::keys::{KEY_RCTRL, KEY_UPARROW};
    let rename = Inputs {
        rename: &[("E2M2", "E2MX")],
        ..Inputs::default()
    };
    for (what, edit, bad_thing, want) in [
        ("plain", Inputs::default(), false, ""),
        ("map", rename, false, "E2M2 could not be loaded"),
        (
            "thing",
            Inputs::default(),
            true,
            "E2M2 is not admitted at this skill yet",
        ),
    ] {
        let mut files = files("CHAIN2", &edit).0;
        if bad_thing {
            with_thing_type(&mut files, "E2M2", 9999);
        }
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let (mode, none) = (SessionMode::Registered, GameParameters::default());
        let data = GameData::load_episode_session(&refs, ModeSetting::Force(mode), 2, 1, 3, none)
            .expect("the episode session");
        let mut host = Files::default();
        let mut app =
            doom_game::app::App::new(data, doom_game::app::SessionConfig::default(), &mut host);
        app.key(KEY_UPARROW, true, &mut host);
        while app.session().expect("a session").gamestate() != GameState::Intermission {
            one_tic(&mut app, &mut host);
            assert!(app.tic() < 400, "{what}: no exit");
        }
        let line = app.session_summary().expect("a session");
        assert!(
            line.contains("in the intermission after E2M1"),
            "{what}: {line}"
        );
        if want.is_empty() {
            continue;
        }
        app.key(KEY_UPARROW, false, &mut host);
        while app.mode() == &Mode::Playing {
            let fire = app.tic() % 4 < 2;
            app.key(KEY_RCTRL, fire, &mut host);
            one_tic(&mut app, &mut host);
            assert!(app.tic() < 800, "{what}: no stop");
        }
        assert!(
            matches!(app.mode(), Mode::Ended(Ending::Refused { .. })),
            "{what}"
        );
        let line = app.session_summary().expect("a session");
        assert!(
            line.contains(want) && !line.contains("E1M2"),
            "{what}: {line}"
        );
    }
}

/// The committed synthetic WADs of an Episode 1 session.
fn episode_1_wads() -> Vec<Vec<u8>> {
    ["tests/reference/m6a_wads/episode.wad"]
        .into_iter()
        .chain(WADSET)
        .map(|w| std::fs::read(m6a::root(w)).expect("WAD"))
        .collect()
}

/// An Episode 1 session in the pause configuration (`DSES` 4, `DDSP` 5) after one tic, from the
/// committed synthetic WADs.
fn episode_1_pause_session() -> Session {
    let files = episode_1_wads();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let data =
        Arc::new(SessionData::load(&refs, ModeSetting::Force(SessionMode::Registered)).unwrap());
    let settings = SessionSettings {
        map: 1,
        skill: 2,
        screenblocks: 10,
    };
    let mut s = Session::new_finale_and_melt_wire29(data, settings, GameParameters::default())
        .expect("starts");
    s.tic_finale_and_melt(TicCommand::default()).expect("a tic");
    s
}

/// A `DSES` 4 state names its display with kind byte 5 (`DDSP` 5) and no other: 6 (the episode
/// display's kind, which only `DSES` 5 holds), 4 and 7 are `DisplayKind` whatever the blob after
/// them holds (the documented layout, `docs/STATE_FORMAT.md`).
#[test]
fn a_version_4_state_refuses_every_display_kind_but_5() {
    let s = episode_1_pause_session();
    let bytes = s.save_v4().expect("saveable").encode();
    // The display kind byte is the one before the display blob's length, which precedes its magic.
    let magic = (bytes.windows(4).position(|w| w == b"DDSP")).expect("the display blob");
    let kind = magic - 5;
    assert_eq!(bytes[kind], 5);
    assert!(SessionStateV4::decode(&bytes).is_ok());
    for k in [4u8, 6, 7] {
        let mut b = bytes.clone();
        b[kind] = k;
        assert!(matches!(SessionStateV4::decode(&b), Err(DsesError::DisplayKind(x)) if x == k));
    }
}

/// The `DDSP` 6 display state's rules (docs/STATE_FORMAT.md: version 5's layout and one byte, the
/// episode, which must be 2): `check` refuses another episode byte, and an Episode 1 pause display
/// refuses a version 6 state as `WrongConfig` and keeps its state, whatever the state holds.
#[test]
fn a_ddsp_6_state_is_checked_and_an_episode_1_display_refuses_it() {
    use doom_render::d_display::DisplayRestoreError;
    let mut d = episode_1_pause_session().display().clone();
    let v5 = d.session_state_v5().expect("a pause display's state");
    let v6 = |episode| SessionDisplayStateV6 {
        display: v5.display.clone(),
        pause: v5.pause,
        episode,
    };
    assert_eq!(v6(2).check(), Ok(()));
    let value = DisplayRestoreError::Value("episode");
    assert_eq!(v6(1).check(), Err(SessionRestoreError::Display(value)));
    assert_eq!(
        d.restore_session_v6(v6(2), None),
        Err(SessionRestoreError::WrongConfig)
    );
    assert_eq!(d.session_state_v5(), Some(v5));
}

/// An Episode 2 pause display refuses a `DDSP` 5 state as `WrongConfig` (it saves version 6 only,
/// docs/STATE_FORMAT.md), and keeps its state.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn an_episode_2_display_refuses_a_ddsp_5_state() {
    let v5 = episode_1_pause_session()
        .display()
        .session_state_v5()
        .expect("a pause display's state");
    let (_, s) = session_at("E2START", 0, &Inputs::default());
    let mut d = s.display().clone();
    let before = d.session_state_v6_checked().expect("saveable");
    assert_eq!(
        d.restore_session_v5(v5, None),
        Err(SessionRestoreError::WrongConfig)
    );
    assert_eq!(d.session_state_v6_checked(), Ok(before));
}

/// The pause chain sound's episode (`gameepisode`, s_sound.c:235-236) is the one it was made or
/// restored for, and a restore for Episode 1 names a missing level music lump as Episode 1's
/// (`d_e1m1`), not as an episode level's: Episode 1 and 2 sessions over the committed WADs, the
/// first level's music lump renamed away for the restore.
#[test]
fn the_pause_chain_sound_keeps_its_episode_and_names_its_missing_music() {
    use doom_sound::chain::ChainSound;
    use doom_sound::chain_pause::ChainSoundStateV4;
    let s = episode_1_pause_session();
    let state = s.save_v4().expect("saveable");
    let mut dir = doom_render::LumpDirectory::new();
    for f in episode_1_wads() {
        let wad = doom_wad::Wad::parse(&f, doom_wad::Limits::default()).expect("a WAD");
        dir.add_wad(&wad).expect("lumps");
    }
    let caps = doom_sound::lumps::SoundCaps::default();
    let set = Arc::new(doom_sound::lumps::SoundSet::load(&dir, caps).expect("sounds"));
    let music = s.data().music();
    let config = s.sound().config();
    let sound = ChainSoundStateV4 {
        state: state.base.sound.state.clone(),
        pause: state.v4.sound,
    };
    for e in [1u8, 2] {
        let made = ChainSound::new_pause_episode(set.clone(), music, config, 1, e).expect("made");
        assert_eq!(made.episode(), e);
        let back = ChainSound::restore_v4_episode(set.clone(), music, &sound, s.level(), config, e);
        assert_eq!(back.expect("restored").episode(), e);
    }
    let mut files = episode_1_wads();
    files.iter_mut().for_each(|f| rename(f, "D_E1M1", "D_E1MX"));
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let mode = ModeSetting::Force(SessionMode::Registered);
    let bare = SessionData::load(&refs, mode).expect("data").music();
    let back = ChainSound::restore_v4_episode(set, bare, &sound, s.level(), config, 1);
    assert_eq!(
        back.err(),
        Some(ChainStateError::MusicMissing(Music::Level(1)))
    );
}
