//! The session doom-play runs (`Session::new_episode_bite_on_shadowed_body`, saved as `DSES`
//! version 6) driven over an item's demo and compared with the genuine linuxdoom-1.10 engine at
//! every tic. A [`Suite`] names the goldens and the inputs; no Rust output feeds an expectation.
//!
//! Each stream against its golden: the session rows (`ITEM.session`: G, C, I, J, F and a load's L),
//! the level's state digest (the capture of that session tic; a later level's capture 0 is inside its
//! load tic and not seen by the session), each load's map digest and kind of start, the frame (`ITEM.sbN.frames`: a level frame's F, M, P and Q
//! rows, another's G row), the sound rows (`ITEM.sound`), the sky and music (`ITEM.e2`: an E row at
//! tic 0 and at each load or game-state change, an MU row at each change of the music, the start's at
//! tic -1), the paused frames and music calls (`ITEM.sbN.pause`) and, where the suite says so, what
//! the demo's end runs and leaves. An item whose I row names a twin (`rows_as`) reads the twin's
//! session and sound files, and the twin's frames where it has none.
//!
//! [`committed`] plays the items whose streams are committed under another layout, with every melt's
//! pictures and every mixer buffer.
#![allow(dead_code, reason = "each test target uses a subset")]

pub mod committed;
#[path = "../../../doom-sound/tests/common/rows.rs"]
mod rows;
pub mod table;

use doom_game::app::{App, GameData, Host, Mode, SessionConfig, Timestamp};
use doom_game::session::demo::EpisodeDemo;
use doom_game::session::demo_end::DemoEndKind;
use doom_game::session::finale_melt::{
    Configuration, FinaleMeltTicKind as Kind, FinaleMeltTicReport,
};
use doom_game::session::sound::SoundWitness;
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{
    ModeSetting, PlantedFault, Session, SessionData, SessionMode, SessionSettings, SessionWitness,
};
use doom_render::f_finale::{DrawRefusal, E1TEXT, E2TEXT, FinaleScreens};
use doom_render::{Frame, GameState, ResourceError, SCREENHEIGHT, SCREENWIDTH, SessionError};
use doom_sim::{
    ActorId, GameParameters, PlayerBodyState, PlayerSlot, Snapshot, StartKind, StateField,
    TicCommand,
};
use doom_sound::chain::ChainRefusal;
use doom_sound::chain_pause::{MUSIC_HANDLE, MusicCall};
use doom_sound::logic::{ChannelStop, SoundOrigin, SoundRecord};
use doom_test_evidence::sha256;
use rows::{Carry, GoldenWriter, drain, stream_rows_with};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use table::{Row, Rows, int, list, root};

/// Where a set of items has its goldens and inputs.
pub struct Suite {
    /// The directory of the goldens.
    pub root: fn() -> PathBuf,
    /// The file of the I, L and V rows.
    pub index: &'static str,
    /// The directory of the streams.
    pub streams: &'static str,
    /// The directory and the extension of the state digests (`C` rows).
    pub captures: (&'static str, &'static str),
    /// The digest of a capture as those rows hold it.
    pub digest: fn(&Snapshot) -> String,
    /// An item's WAD files in load order, and its demo.
    pub files: fn(&str) -> (Vec<PathBuf>, PathBuf),
    /// Whether the genuine streams hold what the demo's end leaves (the `ITEM.e2` X row).
    pub demo_end: bool,
    /// The items without frames at screen size 10; every other run has one golden frame a tic.
    pub unrendered: &'static [&'static str],
}

/// The WADs between an item's IWAD and `e2_gfx.wad` (`tools/reference/e2_wad.py`, `WADSET`).
pub const WADSET: [&str; 4] = [
    "tests/reference/m5b_gfx.wad",
    "tests/reference/m5c_sfx.wad",
    "tests/reference/m6a_wads/m6a_gfx.wad",
    "tests/reference/m6a_wads/m6a_music.wad",
];

/// The directory of generated inputs the environment variable `var` names.
pub fn inputs(var: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_else(|| panic!("{var} is not set")))
}

/// A generated item's files: its IWAD (`items` gives its group), [`WADSET`], `e2_gfx.wad`, and its
/// demo.
pub fn generated(var: &str, items: &[(&str, &str)], name: &str) -> (Vec<PathBuf>, PathBuf) {
    let group = items.iter().find(|i| i.0 == name).expect("an item").1;
    let dir = inputs(var);
    let paths = std::iter::once(dir.join(format!("{group}.wad")))
        .chain(WADSET.iter().map(|w| root(w)))
        .chain([dir.join("e2_gfx.wad")]);
    (paths.collect(), dir.join(format!("{name}.lmp")))
}

/// A state digest's body: `DSIM`, the version word, the number of state fields (neither `map.*` nor
/// `events.*`), those fields and then `events.sounds.*`, each a path and a value after their lengths;
/// `value` gives the bytes to write for a field.
pub fn digest_with(
    s: &Snapshot,
    version: u32,
    value: for<'a> fn(&str, &'a [u8]) -> Cow<'a, [u8]>,
) -> String {
    let state = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let sounds = |f: &&StateField| f.path().starts_with("events.sounds.");
    let mut body = b"DSIM".to_vec();
    body.extend(version.to_le_bytes());
    body.extend((s.fields().filter(state).count() as u64).to_le_bytes());
    for f in s.fields().filter(state).chain(s.fields().filter(sounds)) {
        let v = value(f.path(), f.value());
        body.extend((f.path().len() as u32).to_le_bytes());
        body.extend(f.path().as_bytes());
        body.extend((v.len() as u64).to_le_bytes());
        body.extend(&*v);
    }
    sha256(&body)
}

/// The digest of a capture's `map.*` fields, each a path and a value after their lengths: the
/// geometry and special lines the level was loaded with, which the state digests leave out.
pub fn map_digest(s: &Snapshot) -> String {
    let mut body = Vec::new();
    for f in s.fields().filter(|f| f.path().starts_with("map.")) {
        body.extend((f.path().len() as u32).to_le_bytes());
        body.extend(f.path().as_bytes());
        body.extend((f.value().len() as u64).to_le_bytes());
        body.extend(f.value());
    }
    sha256(&body)
}

/// The digest of a DSIM49 capture.
pub fn dsim49(s: &Snapshot) -> String {
    assert_eq!(s.version(), 49, "a DSIM49 capture");
    digest_with(s, 49, |_, v| Cow::Borrowed(v))
}

/// An item's session data, demo commands, settings and parameters.
pub type Loaded = (
    Arc<SessionData>,
    Vec<TicCommand>,
    SessionSettings,
    GameParameters,
);

impl Suite {
    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string((self.root)().join(path))
            .expect(path)
            .replace("\r\n", "\n")
    }

    /// The item's file `file` of the streams' directory (`ITEM.session` and so on).
    pub fn stream(&self, file: &str) -> String {
        self.read(&format!("{}/{file}", self.streams))
    }

    pub fn has_stream(&self, file: &str) -> bool {
        (self.root)().join(self.streams).join(file).exists()
    }

    pub fn index_rows(&self) -> Rows {
        Rows::parse(&self.read(self.index))
    }

    /// The item's I row.
    pub fn index_row(&self, name: &str) -> Row {
        let rows = self.index_rows();
        let row = rows.of("I").iter().find(|r| r["item"] == name);
        row.unwrap_or_else(|| panic!("I row {name}")).clone()
    }

    /// The V row of an altered genuine engine on an item. The columns of the first differing state
    /// digest carry the encoding's version in some files (`dsim48_place`, `dsim49_place`): here
    /// they are `state_place`, `state_variant_sha256` and `state_seen_sha256`.
    pub fn place(&self, variant: &str, item: &str) -> Row {
        let rows = self.index_rows();
        let row = (rows.of("V").iter()).find(|r| r["variant"] == variant && r["item"] == item);
        let row = row.unwrap_or_else(|| panic!("V {variant} {item}"));
        let name = |n: &str| match n.strip_prefix("dsim").map(|n| n.split_at(2)) {
            Some(("48" | "49", rest)) => format!("state{rest}"),
            _ => n.to_owned(),
        };
        row.iter().map(|(n, v)| (name(n), v.clone())).collect()
    }

    /// The golden digest of each session tic in a level: the last capture of that tic (the state
    /// after it), with its level and capture; and the number of captures.
    fn captures(&self, name: &str) -> (BTreeMap<i64, (i64, i64, String)>, usize) {
        let (dir, ext) = self.captures;
        let (mut out, mut count) = (BTreeMap::new(), 0);
        for l in self.read(&format!("{dir}/{name}.{ext}")).lines() {
            if let Some(row) = l.strip_prefix("C,") {
                let f: Vec<&str> = row.split(',').collect();
                let n = |i: usize| f[i].parse::<i64>().expect(l);
                out.insert(n(2), (n(0), n(1), f[3].to_owned()));
                count += 1;
            }
        }
        (out, count)
    }

    /// Each load of the item, from the index's L rows.
    fn loads(&self, name: &str) -> BTreeMap<i64, Load> {
        let rows = self.index_rows();
        let of = rows.of("L").iter().filter(|r| r["item"] == name);
        of.map(|r| {
            let load = Load {
                map: int(r, "map"),
                start: r["kind"].clone(),
                map_sha256: r["map_sha256"].clone(),
            };
            (load_tic(int(r, "level"), int(r, "load_tic")), load)
        })
        .collect()
    }

    /// The genuine captures the session sees: every one but a later level's capture 0.
    pub fn seen_captures(&self, name: &str) -> usize {
        let rows = self.index_rows();
        let later = |r: &&BTreeMap<_, _>| r["item"] == name && int(r, "level") > 0;
        self.captures(name).1 - rows.of("L").iter().filter(later).count()
    }

    /// The game mode of the item's I row.
    pub fn mode_of(&self, name: &str) -> SessionMode {
        match self.index_row(name)["mode"].as_str() {
            "registered" => SessionMode::Registered,
            "retail" => SessionMode::Retail,
            m => panic!("mode {m}"),
        }
    }

    /// The bytes of the item's WAD files and demo.
    pub fn bytes(&self, name: &str) -> (Vec<Vec<u8>>, Vec<u8>) {
        let read = |p: &PathBuf| std::fs::read(p).unwrap_or_else(|e| panic!("{p:?}: {e}"));
        let (wads, lmp) = (self.files)(name);
        (wads.iter().map(read).collect(), read(&lmp))
    }

    /// The item loaded in `mode` as doom-play loads it: the demo's header with `G_InitNew`'s clamps
    /// (g_game.c:1379-1412), the data of the episode it starts.
    pub fn load(&self, name: &str, sb: u8, mode: SessionMode) -> Loaded {
        let (files, lmp) = self.bytes(name);
        load_files(name, &files, &lmp, sb, mode)
    }

    /// The item in its own mode at screen size 10.
    pub fn item(&self, name: &str) -> Loaded {
        self.load(name, 10, self.mode_of(name))
    }

    /// The session after every command of the item's demo, each melt stepped through, and the
    /// number of commands.
    pub fn played(&self, name: &str) -> (Session, u64) {
        let (data, cmds, settings, parameters) = self.item(name);
        let mut s = start(data, settings, parameters);
        cmds.iter().for_each(|&c| tic(&mut s, c));
        (s, cmds.len() as u64)
    }
}

/// [`Suite::load`] of an item's files.
pub fn load_files(name: &str, files: &[Vec<u8>], lmp: &[u8], sb: u8, mode: SessionMode) -> Loaded {
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let demo = EpisodeDemo::parse_episode_1_or_2(lmp, mode).expect("an Episode 1 or 2 demo");
    let (lump, setting) = (format!("{name}.lmp"), ModeSetting::Force(mode));
    let lumps = [(lump.as_str(), lmp)];
    let data = SessionData::load_episode_1_or_2(&refs, &lumps, setting, demo.episode)
        .expect("session data");
    let settings = SessionSettings {
        map: demo.map,
        skill: demo.skill,
        screenblocks: sb,
    };
    (Arc::new(data), demo.commands, settings, demo.parameters)
}

/// A new session on the data's episode.
pub fn start(data: Arc<SessionData>, settings: SessionSettings, p: GameParameters) -> Session {
    let episode = data.episode();
    let s = Session::new_episode_bite_on_shadowed_body(data, settings, p, episode).expect("starts");
    assert_eq!(
        s.configuration(),
        Configuration::EpisodeSessionBiteOnShadowedBody
    );
    s
}

/// One tic and every step of the melt it starts.
pub fn tic(s: &mut Session, command: TicCommand) {
    s.tic_finale_and_melt(command).expect("a tic");
    while s.melt_in_progress() {
        s.melt_step(&mut Frame::new()).expect("a melt step");
    }
}

fn check(row: Option<&Row>, kind: &str, got: &[(&str, i64)]) -> Result<(), String> {
    let row = row.ok_or(format!("{kind}: no genuine row"))?;
    match got.iter().find(|(n, v)| int(row, n) != *v) {
        Some((n, v)) => Err(format!("{kind} {n} {v} genuine {}", row[*n])),
        None => Ok(()),
    }
}

/// The C row's columns: `players[0]`, the powers, cards and counters `G_PlayerFinishLevel` clears
/// (g_game.c:785-803) read as 0 outside a level.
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
    let (finish, statistics) = (l.level_finish().unwrap(), l.level_statistics().unwrap());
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
    let secrets = l.original_player_secret_count().unwrap();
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
        ("killcount", i64::from(statistics.single_player_kill_count)),
        ("itemcount", i64::from(pick.item_count)),
        ("secretcount", i64::from(secrets)),
        ("refire", i64::from(w.refire)),
        ("damagecount", i64::from(p.damage_count) * keep),
        ("bonuscount", i64::from(pick.bonus_count) * keep),
        ("didsecret", i64::from(s.didsecret())),
    ];
    let (attack, using, viewheight, delta) = if outside {
        let c = s.carried().unwrap();
        let (a, u) = (c.latches.attackdown, c.latches.usedown);
        (a, u, c.viewheight, c.deltaviewheight)
    } else {
        let snap = || {
            (l.snapshot().fields())
                .any(|f| f.path() == "original_player.0.use_down" && f.value() == [1])
        };
        let v = s.display().level_view().unwrap();
        let using = finish.carried.map_or_else(snap, |c| c.use_down);
        (w.attack_down, using, v.viewheight, v.deltaviewheight)
    };
    m.extend([
        ("attackdown", i64::from(attack)),
        ("usedown", i64::from(using)),
        ("viewheight", i64::from(viewheight)),
        ("deltaviewheight", i64::from(delta)),
    ]);
    m
}

/// `gamestate` (doomdef.h:127-133).
fn state_of(s: &Session) -> i64 {
    match s.gamestate() {
        GameState::Level => 0,
        GameState::Intermission => 1,
        GameState::Finale => 2,
    }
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
    let (state, lv) = (state_of(s), s.level());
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
            // One player and no frags (g_game.c:1115-1130); `score` is never written.
            ("maxfrags", 0),
            ("pnum", 0),
            ("in", 1),
            ("score", 0),
            ("partime", i64::from(w.partime)),
            ("didsecret", i64::from(w.didsecret)),
            ("skills", i64::from(p.skills)),
            ("sitems", i64::from(p.sitems)),
            ("ssecret", i64::from(p.ssecret)),
            ("stime", i64::from(p.stime)),
        ],
    )?;
    // The map's animations: ten in Episode 1, nine in Episode 2 (NUMANIMS, wi_stuff.c:226-268).
    let nanims = if s.data().episode() == 1 { 10 } else { 9 };
    check(
        at("J"),
        "J",
        &[
            ("state", i64::from(wi.state)),
            ("acceleratestage", i64::from(wi.acceleratestage)),
            // `wbs` is `&wminfo` and `me` its `pnum` (g_game.c:1140; wi_stuff.c:1799, 1821).
            ("me", 0),
            ("wbs_is_wminfo", 1),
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
            ("nanims", nanims as i64),
        ],
    )?;
    let (j, anims) = (at("J").unwrap(), &wi.anims[..nanims]);
    let ctr: Vec<i64> = anims.iter().map(|a| i64::from(a.ctr)).collect();
    let next: Vec<i64> = anims.iter().map(|a| i64::from(a.nexttic)).collect();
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

/// A load in a file of state digests (an L row): the map loaded, how its player started (`new`,
/// `carried` or `reborn`) and the digest of the level's `map.*` fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load {
    pub map: i64,
    pub start: String,
    pub map_sha256: String,
}

/// The tic of a load in the session's rows: the first level is loaded before tic 0.
pub fn load_tic(level: i64, tic: i64) -> i64 {
    if level == 0 { -1 } else { tic }
}

/// The level just loaded against the genuine load of tic `tic`, where the goldens have the loads:
/// the number compared.
fn load_row(s: &Session, g: &Golden, tic: i64) -> Result<usize, String> {
    if g.loads.is_empty() {
        return Ok(0);
    }
    let start = match s.level().level_start_kind() {
        Some(StartKind::NewGame) => "new",
        Some(StartKind::Carried) => "carried",
        Some(StartKind::Reborn) => "reborn",
        None => return Err("a level without its kind of start".into()),
    };
    let port = Load {
        map: i64::from(s.map()),
        start: start.into(),
        map_sha256: map_digest(&s.level().snapshot()),
    };
    // the local tools write `-` for the digest of a commercial map: the map and the start remain
    match g.loads.get(&tic) {
        Some(l)
            if (l.map, &l.start) == (port.map, &port.start)
                && (l.map_sha256 == "-" || l.map_sha256 == port.map_sha256) =>
        {
            Ok(1)
        }
        l => Err(format!("{port:?} genuine {l:?}")),
    }
}

/// A frame of a frames golden: the F row (or the G row's columns), the M, P, Q and U rows.
#[derive(Clone, Debug, Default)]
pub struct GoldenFrame {
    pub gamestate: i64,
    pub sha256: String,
    /// F's masked digest, then its columns `fuzzpos` to `vissprite_drop` and `whole`.
    pub masked: String,
    pub f: Vec<i64>,
    pub whole: bool,
    /// The columns of undefined reads the genuine runner flags (U rows, m5a_driver.c).
    pub flagged: Vec<u16>,
    pub mapped: Vec<u16>,
    pub status: Vec<i64>,
    pub noface: String,
    pub q: [i64; 6],
}

/// How a frame equal to its golden was compared.
#[derive(Debug, PartialEq)]
pub enum Compared {
    Digest,
    /// By the digest with the flagged columns zeroed (the frame holds undefined reads).
    Masked,
    /// Not by digest: the genuine frame is excluded whole or refused (its digest undefined),
    /// or the port does not know its switch parity.
    Undefined,
}

/// The frames golden of an item at screen size `sb` (its own file, else its twin's), by tic. Not
/// read: the origin names (N rows) and the messages the HUD takes (X rows), whose text every frame's
/// digest holds and whose `message_on` its P row; nor the message a run ends with (an E row).
pub fn read_frames(suite: &Suite, name: &str, sb: u8) -> Option<BTreeMap<i64, GoldenFrame>> {
    let file = |n: &str| format!("{n}.sb{sb}.frames");
    let names = [file(name), file(&suite.index_row(name)["rows_as"])];
    let path = names.into_iter().find(|p| suite.has_stream(p))?;
    Some(parse_frames(&path, &suite.stream(&path)))
}

/// The frames of a golden's text by tic (`path` names it in a failure).
fn parse_frames(path: &str, text: &str) -> BTreeMap<i64, GoldenFrame> {
    let mut out: BTreeMap<i64, GoldenFrame> = BTreeMap::new();
    let skip = |l: &&str| (["#", "N,", "X,", "E,"].iter()).any(|p| l.starts_with(p));
    for l in text.lines().filter(|l| !skip(l)) {
        let c: Vec<&str> = l.split(',').collect();
        let n = |i: usize| -> i64 { c[i].parse().unwrap_or_else(|_| panic!("{path}: {l}")) };
        let at = n(1);
        if matches!(c[0], "F" | "G") {
            let (masked, f, whole, gamestate, status) = if c[0] == "F" {
                (c[3], (4..14).map(n).collect(), n(14) != 0, 0, vec![])
            } else {
                ("", vec![], false, n(2), (4..=6).map(n).collect())
            };
            let frame = GoldenFrame {
                gamestate,
                sha256: c[if c[0] == "F" { 2 } else { 3 }].into(),
                masked: masked.into(),
                f,
                whole,
                status,
                ..GoldenFrame::default()
            };
            out.insert(at, frame);
            continue;
        }
        let g = out.get_mut(&at).expect("an F row first");
        match c[0] {
            "U" => g.flagged.push(c[2].parse().unwrap()),
            "M" => g.mapped = c[2].split(' ').map(|v| v.parse().unwrap()).collect(),
            "P" => g.status = (2..=6).map(n).collect(),
            "Q" => {
                g.noface = c[2].into();
                g.q = std::array::from_fn(|i| n(3 + i));
            }
            _ => panic!("{path}: unexpected row {l}"),
        }
    }
    for (tic, g) in &out {
        let flagged = g.f.get(2).copied().unwrap_or(0);
        assert_eq!(g.flagged.len() as i64, flagged, "{path}: U rows at {tic}");
    }
    out
}

/// A melt of a melt golden: its Y row and the picture's digest and `done` of each V row.
#[derive(Clone, Debug)]
pub struct GoldenMelt {
    pub start: String,
    pub end: String,
    pub palette: i64,
    pub palette_set: i64,
    pub steps: Vec<(String, bool)>,
}

/// The melts of a golden's text by the tic whose display started them. The genuine runner's clock
/// gives each step one tick there (`--melt-clock unit`; d_main.c:329-344 waits for the next tick).
fn parse_melts(path: &str, text: &str) -> BTreeMap<i64, GoldenMelt> {
    let rows = Rows::parse(text);
    let mut melts: BTreeMap<i64, GoldenMelt> = BTreeMap::new();
    for y in rows.of("Y") {
        assert_eq!(y["clock"], "unit", "{path}");
        let melt = GoldenMelt {
            start: y["start_sha256"].clone(),
            end: y["end_sha256"].clone(),
            palette: int(y, "palette"),
            palette_set: int(y, "palette_set"),
            steps: Vec::new(),
        };
        melts.insert(int(y, "tic"), melt);
    }
    for v in rows.of("V") {
        let m = melts.get_mut(&int(v, "tic")).expect("a Y row's melt");
        let at = (int(v, "step"), int(v, "tics"));
        assert_eq!(at, (m.steps.len() as i64 + 1, 1), "{path}: {v:?}");
        m.steps.push((v["sha256"].clone(), int(v, "done") == 1));
    }
    melts
}

/// The sound rows of a golden's text by tic.
fn parse_sound(text: &str) -> BTreeMap<i64, Vec<String>> {
    let mut sound: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let skip = |l: &&str| (["#", "Z,", "W,", "LV,", "E,"].iter()).any(|p| l.starts_with(p));
    for l in text.lines().filter(|l| !skip(l)) {
        let tic = l.split(',').nth(1).and_then(|t| t.parse().ok()).expect(l);
        sound.entry(tic).or_default().push(l.to_owned());
    }
    sound
}

/// The B rows of a pause golden's text, and its MP rows by tic.
fn parse_pause(text: &str) -> (Rows, BTreeMap<i64, Vec<String>>) {
    let mut mp: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for l in text.lines().filter(|l| l.starts_with("MP,")) {
        let f: Vec<&str> = l.split(',').collect();
        let calls = mp.entry(f[1].parse().unwrap()).or_default();
        calls.push(format!("{},{}", f[2], f[3]));
    }
    (Rows::parse(text), mp)
}

/// The genuine goldens of one run; a stream a set of items lacks is `None` or empty, and is not
/// compared.
#[derive(Default)]
pub struct Golden {
    pub session: Rows,
    /// Each session tic's state digest, with its level and capture.
    pub captures: BTreeMap<i64, (i64, i64, String)>,
    /// Each load by its tic.
    pub loads: BTreeMap<i64, Load>,
    pub frames: Option<BTreeMap<i64, GoldenFrame>>,
    sound: BTreeMap<i64, Vec<String>>,
    pub sound_rows: usize,
    /// The Z rows (the totals) of the session and sound files.
    totals: [String; 2],
    /// The E and MU rows, in order.
    pub e2: Vec<String>,
    /// The B rows of the paused frames, and the MP rows (the music calls) by tic.
    pub pause: Option<(Rows, BTreeMap<i64, Vec<String>>)>,
    pub melts: Option<BTreeMap<i64, GoldenMelt>>,
    /// The mixer golden's rows, without the driver's device and queue rows (`d`, `q`).
    pub mixer: Option<Vec<String>>,
    /// The tic at which the genuine engine ends in `I_Error`, and its message.
    stop: Option<(usize, String)>,
}

impl Golden {
    /// Leaves the rows before `tic`: a run that ends in `I_Error` there has no totals, and its mixer
    /// golden is another run's.
    pub fn keep_before(&mut self, tic: i64) {
        self.session = self.session.before(tic);
        self.frames.as_mut().map(|f| f.split_off(&tic));
        self.melts.as_mut().map(|m| m.split_off(&tic));
        self.sound.split_off(&tic);
        self.sound_rows = self.sound.values().map(Vec::len).sum();
        (self.totals, self.mixer) = (Default::default(), None);
    }

    pub fn paused_frames(&self) -> usize {
        self.pause.as_ref().map_or(0, |p| p.0.of("B").len())
    }

    fn music_calls(&self) -> usize {
        let calls = self.pause.as_ref().map(|p| p.1.values().map(Vec::len));
        calls.map_or(0, Iterator::sum)
    }

    /// The number of genuine session rows of the kinds compared at every tic.
    fn session_rows(&self) -> usize {
        let kinds = ["G", "C", "F", "I", "J"].map(|k| self.session.of(k).len());
        kinds.iter().sum()
    }

    /// The genuine buffers: the mixer golden's `b` rows and the repeats of its `r` rows.
    fn buffers(&self) -> u64 {
        let rows = self.mixer.iter().flatten();
        rows.map(|l| match l.split(' ').collect::<Vec<_>>()[..] {
            ["b", ..] => 1,
            ["r", n, ..] => n.parse().expect("a repeat"),
            _ => 0,
        })
        .sum()
    }
}

pub fn golden(suite: &Suite, name: &str, sb: u8) -> Golden {
    let twin = suite.index_row(name)["rows_as"].clone();
    let [session, heard] = ["session", "sound"].map(|x| suite.stream(&format!("{twin}.{x}")));
    let sound = parse_sound(&heard);
    let pause = format!("{name}.sb{sb}.pause");
    let e2 = suite.stream(&format!("{name}.e2"));
    let rows = |l: &&str| l.starts_with("E,") || l.starts_with("MU,");
    let e2: Vec<String> = e2.lines().filter(rows).map(String::from).collect();
    assert!(!e2.is_empty() && !sound.is_empty(), "{name}: empty streams");
    Golden {
        session: Rows::parse(&session),
        captures: suite.captures(name).0,
        loads: suite.loads(name),
        frames: read_frames(suite, name, sb),
        sound_rows: sound.values().map(Vec::len).sum(),
        sound,
        totals: [z_row(&session), z_row(&heard)],
        e2,
        pause: (suite.has_stream(&pause)).then(|| parse_pause(&suite.stream(&pause))),
        ..Golden::default()
    }
}

/// How a run is made.
#[derive(Clone, Default)]
pub struct Opts {
    pub fault: Option<PlantedFault>,
    /// Saved as `DSES` 6 and restored before every tic, every melt step and the demo's end.
    pub restore: bool,
    /// Screen size (10 when 0).
    pub sb: u8,
    /// Another game mode than the item's, for a fault in what the mode chooses.
    pub mode: Option<SessionMode>,
    /// Stop after the tic in which this stream first differs.
    pub until: Option<&'static str>,
}

/// One drive of an item: the first difference of each stream (tic and what), the counts compared,
/// the tics run and the refusal.
#[derive(Debug, Default)]
pub struct Drive {
    pub first: BTreeMap<&'static str, (i64, String)>,
    pub tics: usize,
    pub session_rows: usize,
    pub captures: usize,
    /// Frames compared equal (`frames_masked` of them by the masked digest), and frames equal in
    /// every field but not compared by digest.
    pub frames: usize,
    pub frames_masked: usize,
    pub frames_undefined: usize,
    pub sound_rows: usize,
    pub e2_rows: usize,
    pub paused_frames: usize,
    pub music_calls: usize,
    pub l_rows: usize,
    /// Loads whose map digest and kind of start are equal.
    pub loads: usize,
    pub z_totals: usize,
    /// Melts whose screens, palette and every step's picture are equal, and those steps.
    pub melts: usize,
    pub melt_steps: usize,
    /// Mixer buffers, once every mixer row is equal.
    pub buffers: u64,
    /// The demo's ends whose X row is equal.
    pub end_rows: usize,
    pub refusal: Option<(usize, SessionWitness)>,
    /// States saved and restored: in a level, the intermission and the finale, and during a melt.
    pub restores: [usize; 4],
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

    /// Every stream equal to the genuine run's end (`tics` tics, then its stop, if any), and each
    /// count the goldens' own.
    fn assert_equals(&self, g: &Golden, tics: usize, run: &str) {
        assert_eq!(self.first, BTreeMap::new(), "{run}");
        let stopped = self.refusal.as_ref().map(|(t, w)| (*t, stop_text(w, *t)));
        let stop = g.stop.clone().map(|(t, m)| (t, Some(m)));
        assert_eq!((self.tics, stopped), (tics, stop), "{run}");
        assert_eq!(self.session_rows, g.session_rows(), "{run}: session rows");
        assert_eq!(self.e2_rows, g.e2.len(), "{run}: E2 rows");
        // The load at a demo's end has an L row too.
        assert_eq!(self.l_rows, g.session.of("L").len(), "{run}: L rows");
        assert_eq!(self.loads, g.loads.len(), "{run}: loads");
        assert_eq!(self.sound_rows, g.sound_rows, "{run}: sound rows");
        assert_eq!(self.paused_frames, g.paused_frames(), "{run}: paused");
        assert_eq!(self.music_calls, g.music_calls(), "{run}: music calls");
        let steps = g
            .melts
            .iter()
            .flat_map(|m| m.values().map(|m| m.steps.len()));
        let melts = g.melts.as_ref().map_or(0, BTreeMap::len);
        let want = (melts, steps.sum(), g.buffers());
        assert_eq!((self.melts, self.melt_steps, self.buffers), want, "{run}");
        assert_eq!(
            (self.frames, self.frames_masked, self.frames_undefined),
            (g.frames.as_ref().map_or(0, BTreeMap::len), 0, 0),
            "{run}: a synthetic frame is compared by its digest, never masked or undefined"
        );
    }

    /// [`Self::assert_equals`] for an item of a suite: every capture its index counts, the sound
    /// totals, the demo's end where the suite has it, and one frame a tic.
    fn assert_whole(&self, suite: &Suite, name: &str, sb: u8) {
        let g = golden(suite, name, sb);
        let tics = usize::try_from(int(&suite.index_row(name), "tics")).unwrap();
        self.assert_equals(&g, tics, &format!("{name} sb{sb}"));
        assert_eq!(self.captures, suite.seen_captures(name), "{name}: captures");
        assert_eq!(self.loads, self.l_rows, "{name}: a load without its digest");
        assert_eq!(self.z_totals, 5, "{name}: Z totals");
        assert_eq!(self.end_rows, usize::from(suite.demo_end), "{name}: end");
        let frames = if suite.unrendered.contains(&name) {
            0
        } else {
            tics
        };
        assert_eq!(self.frames, frames, "{name}");
    }
}

/// The message of the `I_Error` a refusal at tic `tic` stands for: a missing song at its
/// `S_ChangeMusic` (`W_GetNumForName`, w_wad.c:405-406) or a missing lump of the finale's display.
fn stop_text(w: &SessionWitness, tic: usize) -> Option<String> {
    match w {
        SessionWitness::Display(SessionError::Finale(e)) => Some(e.to_string()),
        SessionWitness::FinaleText(DrawRefusal::Lump(ResourceError::LumpNotFound(name))) => {
            Some(format!("W_GetNumForName: {name} not found!"))
        }
        SessionWitness::Sound(SoundWitness::Chain(ChainRefusal::MusicMissing {
            music,
            tic: Some(t),
        })) if *t == tic as u64 => {
            Some(format!("W_GetNumForName: {} not found!", music.lump_name()))
        }
        _ => None,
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
    /// One sound row against the genuine one: equal but for actor handles, matched to serials one
    /// to one; an unplaced start's listener columns are not recorded.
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

    /// A tic's rows against the genuine ones, in order: the number equal.
    fn rows(&mut self, d: &mut Drive, tic: i64, rust: &[String], genuine: &[String]) -> usize {
        let mut equal = 0;
        for i in 0..rust.len().max(genuine.len()) {
            let at = |rows: &[String]| rows.get(i).map_or("<none>".to_owned(), String::clone);
            let (a, b) = (at(rust), at(genuine));
            match self.row(&a, &b) {
                Ok(()) => equal += 1,
                Err(e) => d.differ("sound", tic, format!("row {i} ({e}): {b} / {a}")),
            }
        }
        equal
    }
}

/// The actor handles of the level loaded `n`th, told apart from another level's.
fn tag(rows: Vec<String>, n: usize) -> Vec<String> {
    let field = |f: &str| {
        f.strip_prefix('A')
            .map_or_else(|| f.to_string(), |h| format!("A{n}/{h}"))
    };
    rows.into_iter()
        .map(|r| r.split(',').map(field).collect::<Vec<_>>().join(","))
        .collect()
}

/// The K row of a channel `S_Start` stops at a load (s_sound.c:209-211).
fn k_row(tic: i64, k: &ChannelStop, listener: Option<ActorId>) -> String {
    let (e, p) = (&k.entry, u8::from(k.playing));
    let origin = match e.origin {
        SoundOrigin::None => "none,-1".to_string(),
        SoundOrigin::Actor(a) => {
            let who = if Some(a) == listener {
                "player"
            } else {
                "mobj"
            };
            format!("{who},A{}:{}", a.slot(), a.generation())
        }
        SoundOrigin::Sector(x) => format!("sector,{x}"),
        SoundOrigin::Button(b) => format!("button,{b}"),
    };
    let (cnum, sfx, handle) = (k.cnum, e.sfx.get(), e.handle);
    format!("K,{tic},0,{cnum},{sfx},{origin},{handle},level_start,{p}")
}

/// How a level frame's pixels are compared with its golden: by the digest and the face-zeroed
/// one, or, with flagged columns of undefined reads on either side, by the digest with those
/// columns zeroed (F's `sha256` then `undefined`); not at all when the genuine runner excludes the
/// frame whole (F's `whole`) or refuses it (`refused2d`), or the port does not know the switch
/// parity.
pub fn compare_pixels(
    gf: &GoldenFrame,
    px: &[u8],
    flagged: &[u16],
    parity_unknown: bool,
) -> Result<Compared, String> {
    let q = gf.q.map(|v| v as usize);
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
        let noface = gf.noface == zeroed(q[2], q[4], q[3], q[5]);
        if gf.sha256 != sha256(px) || gf.masked != "-" || !noface {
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

/// The frame of a tic against its golden: the pixels as [`compare_pixels`] compares them, every
/// other field (the flagged columns too) in every frame.
fn frame_rows(
    s: &Session,
    r: &FinaleMeltTicReport,
    gf: Option<&GoldenFrame>,
    draws: &[i64; 4],
) -> Result<Compared, String> {
    let gf = gf.ok_or("no genuine frame")?;
    let (px, index) = (s.frame().pixels(), i64::from(s.display().random_index()));
    let Some(f) = &r.level_frame else {
        let (palette, set) = (i64::from(r.palette), r.palette_set.map_or(-1, i64::from));
        let (state, status) = (state_of(s), [palette, set, index]);
        let equal = state != 0
            && (gf.gamestate, &gf.sha256, &gf.status[..]) == (state, &sha256(px), &status[..]);
        return if equal {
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
    let compared = compare_pixels(gf, px, flagged, f.view.switch_parity_unknown);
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
        && compared.is_ok()
    {
        return compared;
    }
    // The port's F row after its tic, as the genuine runner writes a frame without undefined reads.
    let fields = fields.map(|v| v.to_string()).join(",");
    let row = format!("{},-,{fields},0", sha256(px));
    Err(format!("level frame differs: {row}, flagged {flagged:?}"))
}

/// The sound rows of tic `tic` rebuilt from the session's report.
fn sound_rows(
    s: &Session,
    r: &FinaleMeltTicReport,
    run: &mut SoundRun,
    listener: Option<ActorId>,
    tic: i64,
    draws: &[i64; 4],
) -> Vec<String> {
    let new_level = matches!(r.kind, Kind::Load { .. });
    let level = new_level || r.kind == Kind::Level;
    run.ordinal += usize::from(new_level);
    let lv = s.level();
    // A load's own records go with its tic; the level's first tic then has only the rest.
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
    let last = rows.last_mut().expect("an R row");
    let mut f: Vec<String> = last.split(',').map(str::to_string).collect();
    (f[6], f[7]) = (draws[1].to_string(), draws[2].to_string());
    if !level {
        (f[2], f[3]) = ("-1".into(), "-1".into());
    }
    *last = f.join(",");
    let mut rows = tag(rows, run.ordinal);
    let k_rows = (r.sound.level_start.iter()).map(|k| k_row(tic, k, listener));
    let before = run.ordinal - usize::from(new_level);
    rows.splice(0..0, tag(k_rows.collect(), before));
    rows
}

/// The sky and music rows of the port at tic `tic`, as the genuine runner writes them: an MU row
/// when the music playing is not `music`'s (`S_ChangeMusic` registers a song only on a change,
/// s_sound.c:665-680), then, after a tic (`last` given), an E row when the game state, episode,
/// map, sky texture or sky flat differs from `last` (tools/reference/e2_session.c), so a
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
    let (e, m) = (i64::from(s.data().episode()), i64::from(s.map()));
    let now = [state_of(s), e, m, res.skytexture as i64, sky];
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

/// Saves `s` as `DSES` 6, decodes it, restores it over `data` and a clone of its live level
/// (checked against the embedded capture: no simulation decoder exists) and checks that the restored
/// session saves the same bytes.
fn round_trip(s: &Session, data: &Arc<SessionData>, d: &mut Drive) -> Session {
    let bytes = s.save_v6().expect("saveable").encode();
    let decoded = SessionStateV6::decode(&bytes).expect("decodes");
    let r = Session::restore_v6(data.clone(), &decoded, s.level().clone()).expect("restores");
    let again = r.save_v6().expect("saveable").encode();
    assert!(again == bytes, "tic {}: other bytes", s.gametic());
    let melt = s.melt_in_progress();
    d.restores[if melt { 3 } else { state_of(s) as usize }] += 1;
    r
}

/// The paused frame of tic `tic` (its B row) and the tic's music calls (the MP rows).
fn pause_rows(
    s: &Session,
    (pause, mp): &(Rows, BTreeMap<i64, Vec<String>>),
    tic: i64,
    d: &mut Drive,
) {
    match (s.paused(), pause.at("B", tic)) {
        (false, None) => {}
        (true, Some(b)) => {
            let lv = s.level();
            let got = [
                ("gamestate", state_of(s)),
                ("leveltime", lv.tic() as i64),
                ("gametic", s.gametic() as i64),
                ("prndindex", i64::from(lv.rng().indices()[0])),
                ("rndindex", i64::from(s.display().random_index())),
                ("drawn", 1),
            ];
            let frame = sha256(s.frame().pixels());
            match check(Some(b), "B", &got) {
                Ok(()) if b["frame_sha256"] == frame => d.paused_frames += 1,
                e => d.differ("pause", tic, format!("{e:?}, frame {frame}")),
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

/// The Z row of a golden's text (empty when the run ends in `I_Error`).
fn z_row(text: &str) -> String {
    let z = text.lines().find(|l| l.starts_with("Z,"));
    z.unwrap_or_default().to_owned()
}

/// The value after `key` in a Z row's name-value pairs.
fn z_value<'a>(z: &'a str, key: &str) -> Option<&'a str> {
    let mut fields = z.split(',').skip_while(|f| *f != key);
    fields.nth(1)
}

/// The melt that tic `tic`'s display started, stepped to its end: its screens, palette and pictures
/// against the genuine rows (d_main.c:327-344), and the buffer owed after its last step.
fn melt_rows(
    s: &mut Session,
    r: &FinaleMeltTicReport,
    melts: &BTreeMap<i64, GoldenMelt>,
    writer: Option<&mut GoldenWriter>,
    tic: i64,
) -> Result<usize, String> {
    let (Some(g), true) = (melts.get(&tic), s.melt_in_progress()) else {
        let (port, genuine) = (s.melt_in_progress(), melts.contains_key(&tic));
        return match (port, genuine) {
            (false, false) => Ok(0),
            _ => Err(format!("a melt {port} genuine {genuine}")),
        };
    };
    let (start, end) = s.display().melt_screens().expect("a melt");
    let palette = i64::from(s.display().melt_palette().expect("a melt"));
    let set = r.palette_set.map_or(-1, i64::from);
    let screens = (sha256(start), sha256(end), palette, set);
    if screens != (g.start.clone(), g.end.clone(), g.palette, g.palette_set) {
        return Err(format!("the screens or palette {palette} set {set} differ"));
    }
    let (mut picture, mut steps) = (Frame::new(), Vec::new());
    while s.melt_in_progress() {
        let m = s.melt_step(&mut picture).expect("a melt step");
        steps.push((sha256(picture.pixels()), m.done));
        if let Some(b) = &m.buffer {
            if !m.done {
                return Err(format!("a buffer at step {}", m.step));
            }
            if let Some(w) = writer {
                w.buffer(tic as u64, b, s.sound().sound().mixer().mask());
            }
            break;
        }
    }
    if steps != g.steps {
        let k = (0..).find(|k| steps.get(*k) != g.steps.get(*k)).unwrap();
        return Err(format!("the picture of step {} differs", k + 1));
    }
    Ok(steps.len())
}

pub fn drive(suite: &Suite, name: &str, o: &Opts) -> Drive {
    let sb = if o.sb == 0 { 10 } else { o.sb };
    let mode = o.mode.unwrap_or_else(|| suite.mode_of(name));
    let end = suite.demo_end.then(|| {
        let pause = format!("{name}.sb{sb}.pause");
        let held = suite.has_stream(&pause).then(|| suite.stream(&pause));
        let e2 = suite.stream(&format!("{name}.e2"));
        (
            e2,
            held.is_none_or(|z| !z.lines().any(|l| l.ends_with(",paused_at_end,0"))),
        )
    });
    let loaded = suite.load(name, sb, mode);
    drive_run(loaded, &golden(suite, name, sb), suite.digest, end, o)
}

/// Drives a loaded item against its goldens; `end` is the text with the X row of the demo's end and
/// whether the pause holds there, where the genuine streams have it.
fn drive_run(
    (data, cmds, settings, parameters): Loaded,
    g: &Golden,
    digest: fn(&Snapshot) -> String,
    end: Option<(String, bool)>,
    o: &Opts,
) -> Drive {
    let mut s = start(data.clone(), settings, parameters);
    if let Some(f) = o.fault {
        s.plant_fault(f);
    }
    let mut d = Drive::default();
    // The M_Random draws (sound, status bar, wipe, intermission); the loads and wipes.
    let (mut draws, mut counts) = ([0i64; 4], [1i64, 0]);
    let compare = |d: &mut Drive, tic: i64, s: &Session| {
        if g.captures.is_empty() {
            return;
        }
        let got = digest(&s.level().snapshot());
        match g.captures.get(&tic) {
            Some((_, _, w)) if *w == got => d.captures += 1,
            Some((l, c, _)) => d.differ("capture", tic, format!("{l}:{c} {got}")),
            None => d.differ("capture", tic, "no golden capture".into()),
        }
    };
    compare(&mut d, -1, &s);
    d.l_rows += d.judge("session", -1, l_row(&s, &g.session, -1));
    d.loads += d.judge("load", -1, load_row(&s, g, -1));
    let (mut music, mut last_e) = (String::new(), [-1i64; 5]);
    let mut e2 = e2_rows(&s, -1, None, &mut music);
    let mut run = SoundRun::default();
    let actor = |s: &Session| s.level().sound_listener().map(|l| l.actor);
    let mut listener = actor(&s);
    let mut unseen = Frame::new();
    let new_writer = |s: &Session| GoldenWriter::new(s.sound().sound().mixer().sound_set());
    let mut writer = g.mixer.as_ref().map(|_| new_writer(&s));
    for (t, &cmd) in cmds.iter().enumerate() {
        if o.restore {
            s = round_trip(&s, &data, &mut d);
        }
        let r = match s.tic_finale_and_melt(cmd) {
            Ok(r) => r,
            Err(e) => {
                d.refusal = Some((t, e.witness));
                break;
            }
        };
        let tic = t as i64;
        let load = matches!(r.kind, Kind::Load { .. });
        let level = load || r.kind == Kind::Level;
        counts[0] += i64::from(load);
        counts[1] += i64::from(r.wiped);
        draws[0] += i64::from(r.sound.sound.draws);
        draws[1] += i64::from(level);
        draws[2] += 320 * i64::from(r.wiped);
        draws[3] += i64::from(r.wi_draws);
        let n = tic_rows(&s, &g.session, tic, &draws, counts);
        d.session_rows += d.judge("session", tic, n);
        if load {
            d.l_rows += d.judge("session", tic, l_row(&s, &g.session, tic));
            d.loads += d.judge("load", tic, load_row(&s, g, tic));
        }
        if level {
            compare(&mut d, tic, &s);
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
        let first_seq = run.carry.seq;
        let rust = sound_rows(&s, &r, &mut run, listener, tic, &draws);
        if let Some(w) = &mut writer {
            w.starts(&r.sound.sound, first_seq);
            if let Some(b) = &r.sound.sound.buffer {
                w.buffer(tic as u64, b, s.sound().sound().mixer().mask());
            }
        }
        if !g.sound.is_empty() {
            d.sound_rows += run.rows(&mut d, tic, &rust, genuine);
        }
        listener = actor(&s);
        e2.extend(e2_rows(&s, tic, Some(&mut last_e), &mut music));
        if let Some(pause) = &g.pause {
            pause_rows(&s, pause, tic, &mut d);
        }
        if let Some(melts) = &g.melts {
            let steps = melt_rows(&mut s, &r, melts, writer.as_mut(), tic);
            let steps = d.judge("melt", tic, steps);
            d.melts += usize::from(steps > 0);
            d.melt_steps += steps;
        }
        while s.melt_in_progress() {
            if o.restore {
                s = round_trip(&s, &data, &mut d);
            }
            let m = s.melt_step(&mut unseen).expect("a melt step");
            if let (Some(w), Some(b)) = (&mut writer, &m.buffer) {
                w.buffer(tic as u64, b, s.sound().sound().mixer().mask());
            }
        }
        d.tics += 1;
        if o.until.is_some_and(|u| d.first.contains_key(u)) {
            break;
        }
    }
    // The demo's end: the G_Ticker that reads the marker runs the pending reborn or game action
    // first (g_game.c:611-667), and the runner stops inside it: the music, a load's L row, capture
    // 0 and S_Start's stops, the session's totals, and the state left.
    let ended = d.refusal.is_none() && o.until.is_none();
    if let Some((x, held)) = end.filter(|_| ended) {
        let tic = d.tics as i64;
        if o.restore {
            s = round_trip(&s, &data, &mut d);
        }
        match s.end_demo() {
            Err(e) => d.refusal = Some((d.tics, e.witness)),
            Ok(r) => {
                let load = matches!(r.kind, DemoEndKind::WorldDone { .. } | DemoEndKind::Reborn);
                draws[3] += i64::from(r.wi_draws);
                counts[0] += i64::from(load);
                e2.extend(e2_rows(&s, tic, None, &mut music));
                if load {
                    d.l_rows += d.judge("session", tic, l_row(&s, &g.session, tic));
                    d.loads += d.judge("load", tic, load_row(&s, g, tic));
                    let got = digest(&s.level().snapshot());
                    if g.captures
                        .get(&tic)
                        .is_none_or(|c| (c.1, &c.2) != (0, &got))
                    {
                        d.differ("capture", tic, format!("the load's capture 0 {got}"));
                    }
                }
                let k = r.level_start.iter().map(|k| k_row(tic, k, listener));
                let k = tag(k.collect(), run.ordinal);
                let genuine = g.sound.get(&tic).map_or(&[][..], Vec::as_slice);
                d.sound_rows += run.rows(&mut d, tic, &k, genuine);
                d.end_rows += d.judge("end", tic, x_row(&x, tic, end_state(&s)));
                if let Some((_, mp)) = &g.pause {
                    let calls = s.sound().music_calls().len();
                    if (s.paused(), calls) != (held, mp.get(&tic).map_or(0, Vec::len)) {
                        d.differ(
                            "pause",
                            tic,
                            format!("paused {}, {calls} calls", s.paused()),
                        );
                    }
                    d.music_calls += calls;
                }
            }
        }
    }
    // A run the genuine engine ends in I_Error at that tic has every row too, but no totals.
    let stopped = (d.refusal.as_ref()).and_then(|(t, w)| Some((*t, stop_text(w, *t)?)));
    let genuine_stop = stopped.is_some() && stopped == g.stop;
    let complete = o.until.is_none() && (d.refusal.is_none() || genuine_stop);
    let last = d.tics as i64;
    if complete && !g.totals[0].is_empty() {
        let (e, m) = (s.data().episode(), s.map());
        let got = format!(
            "Z,loads,{},wipes,{},snd_draws,{},st_draws,{},wipe_draws,{},wi_draws,{},\
             fin_draws,0,other_draws,0,gamestate,{},episode,{e},map,{m}",
            counts[0],
            counts[1],
            draws[0],
            draws[1],
            draws[2],
            draws[3],
            state_of(&s)
        );
        if g.totals[0] != got {
            d.differ("session", last, format!("{got} genuine {}", g.totals[0]));
        }
    }
    if complete && !g.totals[1].is_empty() {
        // The sound file's Z totals the session counts: the draws by kind and the tics.
        for (k, v) in [
            ("snd_draws", draws[0]),
            ("st_draws", draws[1]),
            ("wipe_draws", draws[2]),
            ("other_draws", 0),
            ("updates", last),
        ] {
            let genuine = z_value(&g.totals[1], k);
            if genuine == Some(v.to_string().as_str()) {
                d.z_totals += 1;
            } else {
                d.differ("sound", -1, format!("Z {k} {v} genuine {genuine:?}"));
            }
        }
    }
    if complete {
        // A finished run has every genuine session row (the L rows are counted apart).
        let (rows, total) = (d.session_rows, g.session_rows());
        if rows != total {
            d.differ("session", -1, format!("{rows} rows, genuine {total}"));
        }
    }
    if let (Some(mut w), Some(want), true) = (writer, &g.mixer, complete) {
        drain(s.sound().sound(), &mut w);
        let (buffers, got) = (w.buffers(), w.finish());
        match (0..want.len().max(got.len())).find(|i| want.get(*i) != got.get(*i)) {
            None => d.buffers = buffers,
            Some(i) => {
                let what = format!("row {i}: {:?} genuine {:?}", got.get(i), want.get(i));
                d.differ("mixer", -1, what);
            }
        }
    }
    // The sky and music rows in order: equal rows counted, the first differing one by its tic; a
    // port row after the genuine stream's end differs, and a finished run lacking a row too.
    let rows = match (g.e2.is_empty(), complete) {
        (true, _) => 0,
        (_, true) => e2.len().max(g.e2.len()),
        (_, false) => e2.len(),
    };
    for k in 0..rows {
        let (a, b) = (e2.get(k), g.e2.get(k));
        if a != b {
            let tic = b.or(a).and_then(|r| r.split(',').nth(1)?.parse().ok());
            let show = |r: Option<&String>| r.map_or("<none>".to_owned(), String::clone);
            let what = format!("row {k}: {} genuine {}", show(a), show(b));
            d.differ("e2", tic.expect("a tic"), what);
            break;
        }
        d.e2_rows += 1;
    }
    d
}

/// `paused`, `mus_paused`, `didsecret` and `secretexit` of the session.
pub fn end_state(s: &Session) -> [bool; 4] {
    let music = s.sound().pause_fields().expect("a chain with the pause");
    [s.paused(), music.mus_paused, s.didsecret(), s.secretexit()]
}

/// The state `got` after the end at tic `tic` equals the genuine X row
/// (tools/reference/demo_end_state.py), which must be there.
pub fn end_row(suite: &Suite, name: &str, tic: i64, got: [bool; 4]) -> Result<usize, String> {
    x_row(&suite.stream(&format!("{name}.e2")), tic, got)
}

fn x_row(text: &str, tic: i64, got: [bool; 4]) -> Result<usize, String> {
    let x: Vec<&str> = text.lines().filter(|l| l.starts_with("X,")).collect();
    let [p, m, d, e] = got.map(u8::from);
    let got = format!("X,{tic},{p},{m},{d},{e}");
    if x == [got.as_str()] {
        Ok(1)
    } else {
        Err(format!("{got} genuine {x:?}"))
    }
}

/// Every run (an item and a screen size) equals every genuine stream at every tic to the end of its
/// demo, and every golden row and capture the session sees is compared. Returns the totals: tics,
/// session rows, captures, frames, sound rows, sky and music rows, paused frames, music calls.
pub fn equal_every_stream(
    suite: &Suite,
    runs: impl IntoIterator<Item = (&'static str, u8)>,
) -> [usize; 8] {
    let mut total = [0; 8];
    for (name, sb) in runs {
        let d = drive(
            suite,
            name,
            &Opts {
                sb,
                ..Opts::default()
            },
        );
        d.assert_whole(suite, name, sb);
        let counts = [
            d.tics,
            d.session_rows,
            d.captures,
            d.frames,
            d.sound_rows,
            d.e2_rows,
            d.paused_frames,
            d.music_calls,
        ];
        eprintln!(
            "{name} sb{sb}: tics, rows, captures, frames, sound, sky and music, paused, calls {counts:?}"
        );
        (0..8).for_each(|k| total[k] += counts[k]);
    }
    total
}

/// Every item saved as `DSES` 6, decoded and restored before every tic, melt step and demo's end
/// follows every genuine stream as the uninterrupted session: the session, its display and its sound
/// are rebuilt from the bytes. Returns the states restored, by kind ([`Drive::restores`]).
pub fn equal_when_restored(
    suite: &Suite,
    names: impl IntoIterator<Item = &'static str>,
) -> [usize; 4] {
    let mut kinds = [0; 4];
    for name in names {
        let d = drive(
            suite,
            name,
            &Opts {
                restore: true,
                ..Opts::default()
            },
        );
        d.assert_whole(suite, name, 10);
        assert!(d.restores.iter().sum::<usize>() > d.tics, "{name}");
        (0..4).for_each(|k| kinds[k] += d.restores[k]);
    }
    eprintln!("restored in a level, the intermission, the finale and a melt: {kinds:?}");
    kinds
}

/// A fault first differs from the genuine engine where the altered engine `variant` does on `item`
/// (its V row): the same stream, the same tic, the same row kind and, for the sky and music rows,
/// the altered engine's row byte for byte.
pub fn caught(suite: &Suite, variant: &str, item: &str, o: Opts) {
    let p = suite.place(variant, item);
    let stream = ["session", "frames", "e2"]
        .into_iter()
        .find(|s| *s == p["stream"]);
    let stream = stream.unwrap_or_else(|| panic!("{variant}: stream {}", p["stream"]));
    let (kind, tic) = p["genuine_row"].split_once(':').unwrap();
    let d = drive(
        suite,
        item,
        &Opts {
            until: Some(stream),
            ..o
        },
    );
    let first = d.first.get(stream);
    let (t, what) = first.unwrap_or_else(|| panic!("{variant} on {item}: not caught: {d:?}"));
    assert_eq!(t.to_string(), tic, "{variant} on {item}: {what}");
    assert!(
        match stream {
            // A level frame (F) or another (G, or Y for a finale frame in the rendered stream).
            "frames" if kind == "F" => what.starts_with("level frame"),
            "frames" => what.starts_with("game state"),
            "e2" => what.contains(&format!(" {kind},")),
            _ => what.starts_with(kind),
        },
        "{variant} on {item}: {what}"
    );
    if stream == "e2" {
        let row = what.split(' ').nth(2).expect("the port's row");
        let sha = sha256(row.as_bytes());
        assert_eq!(sha, p["variant_sha256"], "{variant} on {item}");
    }
    eprintln!("planted {variant}: {item} caught at {stream} {kind}:{tic} ({what})");
}

/// A fault's first differing capture is the altered engine's (its V row's level:capture) and has its
/// digest. A later level's capture 0 is inside its load tic: the session's first view of the level is
/// its capture 1, whose digest the V row gives too.
pub fn caught_at_capture(suite: &Suite, variant: &str, item: &str, fault: PlantedFault) {
    let p = suite.place(variant, item);
    let d = drive(
        suite,
        item,
        &Opts {
            fault: Some(fault),
            ..Opts::default()
        },
    );
    let want = match p["state_place"].split_once(':').expect("a capture") {
        (l, "0") if l != "0" => format!("{l}:1 {}", p["state_seen_sha256"]),
        (l, c) => format!("{l}:{c} {}", p["state_variant_sha256"]),
    };
    assert_eq!(d.first.get("capture").expect(variant).1, want, "{variant}");
    eprintln!("planted {variant}: {item} caught at capture {want}");
}

/// The finale an altered genuine engine shows: one with a part replaced.
pub fn finale(flat: &'static str, text: &'static [u8], art: &'static str) -> PlantedFault {
    PlantedFault::Finale(FinaleScreens { flat, text, art })
}

/// A host keeping every file the app saves, and a clock of one update a millisecond.
#[derive(Default)]
pub struct Files {
    pub saved: Vec<(String, Vec<u8>)>,
    now: u64,
}

impl Host for Files {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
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
pub fn one_tic(app: &mut App, host: &mut Files) {
    let t = app.tic();
    while app.tic() == t && app.mode() == &Mode::Playing {
        host.now += 1000;
        assert!(host.now < 1 << 40, "stalled at {t}");
        app.update(host.now, host);
    }
}

/// The app on a new Episode 2 game over `files`, loaded by doom-play's loader.
pub fn episode_2_app(
    files: &[Vec<u8>],
    mode: SessionMode,
    map: u8,
    skill: u8,
    p: GameParameters,
) -> (App, Files) {
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let mode = ModeSetting::Force(mode);
    let data = GameData::load_episode_session_bite_on_shadowed_body(&refs, mode, 2, map, skill, p);
    let data = data.expect("the episode session");
    assert_eq!(data.episode(), 2);
    let mut host = Files::default();
    (App::new(data, SessionConfig::default(), &mut host), host)
}
