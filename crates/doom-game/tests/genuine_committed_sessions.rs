//! The committed Episode 1 items in the session doom-play runs, against every genuine stream of
//! linuxdoom-1.10 they have: the level chain and its intermissions, a reborn's reload, the finale
//! and its art screen, the whole crawl, the easiest skills, Nightmare, respawning monsters and the
//! pause. The harness is `episode_session/committed.rs`; no Rust output feeds an expectation.
#[path = "episode_session/mod.rs"]
mod episode_session;

use doom_game::app::{GameData, LoadError};
use doom_game::session::sound::SoundWitness;
use doom_game::session::{ModeSetting, PlantedFault, Session, SessionMode, StartError};
use doom_render::d_display::session::pause::pause_origin_for;
use doom_render::f_finale::E1TEXT;
use doom_render::r_main::ViewSize;
use doom_render::{ConfigError, Detail, RenderConfig};
use doom_sim::GameParameters;
use doom_sound::chain::ChainRefusal;
use doom_test_evidence::sha256;
use episode_session::committed::{
    Totals, compare, drive_item, equal, item, reference, state_variant, victory_stop,
};
use episode_session::table::{Rows, int};
use episode_session::{Drive, Golden, Load, Opts};

/// The level chain: every exit and secret exit, the intermission skipped, idle and held, a reborn
/// in between, the exit and reborn requests of one tic, a song missing at a load, at the
/// intermission and at the victory, the turbo message and the intermission's commands, an attacker
/// freed by a load.
const CHAINS: [&str; 24] = [
    "CHAIN", "INTSTA", "INTSTB", "INTIDLE", "INTHELD", "INTFAST", "REBHELD", "REBLATE", "SECRET",
    "REBSECRT", "PROBE", "USEAT130", "USEAT131", "USEAT132", "RBXDEAD", "NOINTER", "NOE1M2",
    "NOVICTOR", "SKILL2", "SKILL3", "TURBO", "INTCMD", "ATTACK", "NOHELP2",
];
const FINALES: [&str; 4] = ["FINREG", "FINRET", "FULLREG", "FULLRET"];
const EASY: [&str; 4] = ["SKILL0", "SKILL1", "FIN0", "FIN1"];
/// Without frames, sound or both: their genuine runs have the streams the harness finds.
const NIGHTMARE: [&str; 15] = [
    "AMMO4", "BITS4", "BITS3", "CLAMP5", "REACT4", "REACT3", "REACT3F", "FAST4", "FAST3", "FAST3F",
    "RESP4", "RESP3", "RESP3R", "GIB4", "BLOCK4",
];
/// Paused in a level, the intermission and the finale.
const PAUSES: [(&str, u8); 7] = [
    ("PAUSE", 10),
    ("PAUSE", 11),
    ("PAUSE0", 10),
    ("PAUSEWI", 10),
    ("PAUSEWI", 11),
    ("PAUSEFIN", 10),
    ("PAUSEFIN", 11),
];
/// Paused on a dead player's tics, on load tics and around the melts, the turbo message included.
const PAUSED_LOADS: [&str; 6] = [
    "DEADSPEC", "LOADP", "TURBOP", "REBORNP", "MELTP", "DEADEXIT",
];

/// Each name at screen sizes 10 and 11.
fn both_sizes<'a>(names: &'a [&'a str]) -> impl Iterator<Item = (&'a str, u8)> {
    names.iter().flat_map(|n| [(*n, 10), (*n, 11)])
}

#[test]
fn every_level_chain_equals_the_genuine_engine() {
    let genuine = Totals {
        tics: 24590,
        session_rows: 65048,
        loads: 138,
        map_digests: 126,
        captures: 12450,
        frames: 24590,
        sound_rows: 33532,
        buffers: 15150,
        melts: 226,
        melt_steps: 8944,
        paused_frames: 0,
        music_calls: 0,
    };
    assert_eq!(equal(both_sizes(&CHAINS)), genuine);
}

#[test]
fn every_finale_and_the_whole_crawl_equal_the_genuine_engine() {
    let genuine = Totals {
        tics: 15608,
        session_rows: 44256,
        loads: 8,
        map_digests: 0,
        captures: 0,
        frames: 15608,
        sound_rows: 17648,
        buffers: 9608,
        melts: 24,
        melt_steps: 944,
        paused_frames: 0,
        music_calls: 0,
    };
    assert_eq!(equal(both_sizes(&FINALES)), genuine);
}

/// Skills 0 and 1 over a level exit and to the victory.
#[test]
fn the_easiest_skills_equal_the_genuine_engine() {
    let genuine = Totals {
        tics: 9516,
        session_rows: 25680,
        loads: 12,
        map_digests: 12,
        captures: 2940,
        frames: 9516,
        sound_rows: 11836,
        buffers: 5858,
        melts: 24,
        melt_steps: 954,
        paused_frames: 0,
        music_calls: 0,
    };
    assert_eq!(equal(both_sizes(&EASY)), genuine);
}

#[test]
fn nightmare_and_the_respawning_monsters_equal_the_genuine_engine() {
    let genuine = Totals {
        tics: 9069,
        session_rows: 19338,
        loads: 15,
        map_digests: 15,
        captures: 8484,
        frames: 3032,
        sound_rows: 7409,
        buffers: 3535,
        melts: 0,
        melt_steps: 0,
        paused_frames: 0,
        music_calls: 0,
    };
    assert_eq!(equal(NIGHTMARE.map(|n| (n, 10))), genuine);
}

#[test]
fn every_pause_equals_the_genuine_engine() {
    let runs = PAUSES.into_iter().chain(PAUSED_LOADS.map(|n| (n, 10)));
    let genuine = Totals {
        tics: 6340,
        session_rows: 16094,
        loads: 20,
        map_digests: 20,
        captures: 3016,
        frames: 6340,
        sound_rows: 9115,
        buffers: 3909,
        melts: 3,
        melt_steps: 115,
        paused_frames: 941,
        music_calls: 52,
    };
    assert_eq!(equal(runs), genuine);
}

/// CHAIN in the retail game mode: `gamemode` changes no row of a run that ends in a level or Episode
/// 1's intermission (`other_mode` of `m6a_results.json`: the genuine retail run's streams are the
/// registered run's but for the lines that name the mode). The state digests are the registered run's
/// and name the mode, so they are left out here.
#[test]
fn the_level_chain_is_the_same_in_the_retail_mode() {
    let text = reference("m6a_results.json");
    let results: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let other = &results["items"]["CHAIN"]["other_mode"];
    assert_eq!(other["mode"], "retail");
    assert_eq!(other["identical_but_the_mode_lines"], true);
    let mut chain = item("CHAIN");
    chain.mode = Some(SessionMode::Retail);
    for sb in [10, 11] {
        assert_eq!(
            compare(&chain, sb, |g| g.captures.clear())
                .expect("equal")
                .tics,
            831
        );
    }
}

/// A level whose song is missing does not start: the genuine engine ends in `I_Error` at its load,
/// before any tic (`S_Start`, s_sound.c:235-245; `W_GetNumForName`, w_wad.c:405-406).
#[test]
fn a_first_level_without_its_song_does_not_start() {
    let i = item("NOE1M2AT");
    let stop = Some((0, "W_GetNumForName: d_e1m2 not found!"));
    assert_eq!(i.stop(), stop);
    let (data, _, settings, parameters) = i.loaded(10);
    let e = Session::new_episode_bite_on_shadowed_body(data, settings, parameters, 1);
    let Err(StartError::Sound(SoundWitness::Chain(ChainRefusal::MusicMissing { music, tic }))) = e
    else {
        panic!("{e:?}");
    };
    assert_eq!((music.lump_name().as_str(), tic), ("d_e1m2", None));
}

/// The crawl reaches the end of the text in the genuine frames, read from the goldens alone: in the
/// text stage the picture changes exactly when a character is first drawn (finale tic 1, then
/// 13 + 3i for each character `i` with a glyph, f_finale.c:298-324), so the last of them on finale
/// tic 1,327, and holds until the art screen on finale tic 1,571 (f_finale.c:241).
#[test]
fn the_genuine_crawl_reaches_the_last_character() {
    let glyph = |c: &u8| (b'!'..=b'_').contains(&c.to_ascii_uppercase());
    let drawn = (E1TEXT.iter().enumerate()).filter(|(_, c)| glyph(c));
    let want: Vec<i64> = std::iter::once(1)
        .chain(drawn.map(|(i, _)| 13 + 3 * i as i64))
        .collect();
    assert_eq!((want.len(), want.last()), (357, Some(&1327)));
    for (name, sb) in both_sizes(&["FULLREG", "FULLRET"]) {
        let g = item(name).golden(sb);
        let (finale, frames) = (g.session.of("F"), g.frames.expect("frames"));
        let first = int(&finale[0], "tic");
        let picture = |n: i64| &frames[&(first + n - 1)].sha256;
        let changes = (1..1571).filter(|&n| n == 1 || picture(n) != picture(n - 1));
        assert_eq!(changes.collect::<Vec<_>>(), want, "{name} sb{sb}");
        assert_ne!(picture(1571), picture(1570));
        let stage = finale.iter().position(|f| int(f, "finalestage") == 1);
        assert_eq!(stage, Some(1570), "{name}");
    }
}

/// What the pause items are made for, in the genuine rows: 0x81 on a dead player's tic pauses and
/// asks for no reborn, 0x83 asks for it (`BT_USE`, p_user.c:227-228), loaded on the next tic; 0x81
/// on a load tic holds the new level before its tic 0; around two melts the paused tics are those of
/// the commands, the load clearing `paused` (g_game.c:494); the turbo message is taken on a paused
/// tic (g_game.c:671-679, 733).
#[test]
fn the_genuine_pause_rows_show_what_each_item_is_made_for() {
    let paused = |name: &str| -> Vec<i64> {
        let g = item(name).golden(10).session;
        let on = g.of("G").iter().filter(|r| int(r, "paused") == 1);
        on.map(|r| int(r, "tic")).collect()
    };
    let loads = |name: &str| -> Vec<i64> {
        let g = item(name).golden(10).session;
        g.of("L").iter().map(|r| int(r, "tic")).collect()
    };
    assert_eq!(loads("DEADSPEC"), [-1, 186]);
    assert_eq!(paused("DEADSPEC"), (170..180).collect::<Vec<i64>>());
    assert_eq!(loads("LOADP"), [-1, 142]);
    let g = item("LOADP").golden(10).session;
    let held = (142..147).map(|t| ["leveltime", "paused"].map(|c| int(g.at("G", t).unwrap(), c)));
    let want = [[0, 1], [0, 1], [0, 1], [0, 1], [1, 0]];
    assert_eq!(held.collect::<Vec<_>>(), want);
    assert_eq!(paused("MELTP"), [126, 127, 138, 140, 141, 142, 143]);
    let turbo = reference("wire29_session/TURBOP.sb10.frames");
    let shown = |tic: i64| {
        let row = |l: &&str| l.starts_with(&format!("X,{tic},"));
        turbo.lines().find(row).is_some_and(|l| l.contains("turbo"))
    };
    let tics = paused("TURBOP");
    assert!(tics.contains(&256) && shown(256) && !shown(160), "{tics:?}");
}

fn planted(name: &str, fault: PlantedFault) -> Drive {
    let o = Opts {
        fault: Some(fault),
        ..Opts::default()
    };
    drive_item(name, &o)
}

/// Each fault of the pause first differs where the genuine engine altered in the same way does.
#[test]
fn the_pause_faults_are_caught_at_the_altered_engines_places() {
    use PlantedFault as P;
    for (variant, name, fault) in [
        ("pause_mask", "PAUSE", P::PauseMask),
        ("pause_run", "PAUSE", P::PauseRun),
        ("pause_run", "PAUSE0", P::PauseRun),
        ("pause_keep", "PAUSEWI", P::PauseKeep),
    ] {
        let want = state_variant(variant, &format!("nightmare/{name}"));
        let d = planted(name, fault);
        assert_eq!(d.first["capture"].1, want, "{variant} on {name}");
    }
    let genuine = reference("m6b_genuine.txt");
    let place = |variant: &str| -> Vec<&str> {
        let row = genuine
            .lines()
            .find(|l| l.starts_with(&format!("V,{variant},")));
        row.expect(variant).split(',').collect()
    };
    // The place in the session stream is a line of it without the `#config` lines.
    let stream = reference("m6b_session/PAUSE.session");
    let mut lines = stream.lines().filter(|l| !l.starts_with("#config"));
    let line = lines.nth(place("pause_st")[4].parse().unwrap()).unwrap();
    let at: i64 = line.split(',').nth(1).unwrap().parse().unwrap();
    let d = planted("PAUSE", P::PauseSt);
    let (t, what) = &d.first["session"];
    assert_eq!(*t, at, "{what}");
    // The altered engine's frame row is the port's, by its digest.
    let d = planted("PAUSE", P::PauseHu);
    let (t, what) = &d.first["frames"];
    let row = what.strip_prefix("level frame differs: ").expect(what);
    let row = format!("F,{t},{}", row.split_once(", flagged").unwrap().0);
    assert_eq!(sha256(row.as_bytes()), place("pause_hu")[5], "{row}");
    // The altered engine never loads the next level: its captures end before the port's load.
    let d = planted("PAUSEWI", P::PauseWi);
    let g = item("PAUSEWI").golden(10);
    let load = g.session.of("L").iter().map(|l| int(l, "tic")).max();
    assert!(Some(d.first["session"].0) < load, "{:?}", d.first);
    assert_eq!(place("pause_wi")[5], "-");
    // The picture one row lower: the first paused frame (d_main.c:303-311).
    let d = planted("PAUSE", P::PausePictureLower);
    let first = int(&item("PAUSE").golden(10).pause.unwrap().0.of("B")[0], "tic");
    assert_eq!(d.first["pause"].0, first);
    // A reborn player's level drawn from viewz 1 (g_game.c:815, p_setup.c:604).
    let text = reference("wire29_session/deadexit_state.txt");
    let v: Vec<&str> = (text
        .lines()
        .find(|l| l.starts_with("V,"))
        .unwrap()
        .split(','))
    .collect();
    let d = planted("DEADEXIT", P::WorldDoneViewzOne);
    let (t, what) = &d.first["pause"];
    assert!(
        *t == v[3].parse::<i64>().unwrap() && what.ends_with(v[4]),
        "{t} {what}"
    );
}

/// Where the genuine engine draws `M_PAUSE` at screen sizes 10 and 9 (d_main.c:303-311, the patch's
/// offsets subtracted, v_video.c:219-220) is where the renderer's view tables put it. The renderer
/// has no tables for the sizes 5 and 3, and nothing is compared there.
#[test]
fn the_pause_picture_has_the_genuine_place_at_the_smaller_screen_sizes() {
    let text = reference("wire29_border/border.txt");
    let rows = |kind: &str| -> Vec<Vec<&str>> {
        let rows = text.lines().filter(|l| l.starts_with(kind));
        rows.map(|l| l.split(',').collect()).collect()
    };
    let head = rows("#patch,").remove(0);
    let (left, top): (i32, i32) = (head[7].parse().unwrap(), head[9].parse().unwrap());
    let (mut compared, mut refused) = (Vec::new(), Vec::new());
    for f in rows("O,") {
        let screenblocks: u8 = f[2].parse().unwrap();
        let detail = Detail::High;
        match ViewSize::new(RenderConfig {
            screenblocks,
            detail,
        }) {
            Ok(v) => {
                let (x, y) = pause_origin_for(&v);
                assert_eq!([(x - left).to_string(), (y - top).to_string()], f[4..6]);
                compared.push(screenblocks);
            }
            Err(e) => {
                assert_eq!(e, ConfigError::ScreenBlocks(screenblocks));
                refused.push(screenblocks);
            }
        }
    }
    assert_eq!((compared, refused), (vec![10, 9], vec![5, 3]));
}

type Change = fn(&mut Load);

/// A golden load whose map digest is `-` (what the local tools write for a commercial map) is
/// compared by its map and kind of start alone; one with a digest is compared by the digest too.
#[test]
fn a_load_without_a_map_digest_is_compared_by_its_map_and_start() {
    let secret = item("SECRET");
    let load = secret.golden(10).loads.keys().copied().nth(1).unwrap();
    let run = |dash: bool, change: Change| {
        compare(&secret, 10, |g| {
            if dash {
                g.loads.values_mut().for_each(|l| l.map_sha256 = "-".into());
            }
            change(g.loads.get_mut(&load).unwrap());
        })
    };
    run(true, |_| {}).expect("the same map and start");
    let changes: [(bool, Change); 3] = [
        (true, |l| l.start = "reborn".into()),
        (true, |l| l.map += 1),
        (false, |l| l.map_sha256.push('0')),
    ];
    for (dash, change) in changes {
        let e = run(dash, change).unwrap_err();
        assert!(e["load"].0 == load && e.len() == 1, "{e:?}");
    }
}

/// The comparison fails on what it compares: the skill 1 demo against skill 0's streams, one changed
/// melt picture, mixer row, state digest, map digest, kind of start and constant of the intermission,
/// and a buffer mixed during a melt.
#[test]
fn a_changed_stream_is_caught_where_it_is_changed() {
    let mut other = item("SKILL0");
    other.lmp = item("SKILL1").lmp;
    let e = compare(&other, 10, |_| {}).expect_err("another skill");
    assert!(
        e.contains_key("session") && e.contains_key("capture"),
        "{e:?}"
    );
    let secret = item("SECRET");
    let caught = |change: fn(&mut Golden)| compare(&secret, 10, change).unwrap_err();
    let e = caught(|g| g.melts.as_mut().unwrap().get_mut(&142).unwrap().steps[4].1 = true);
    assert_eq!(e["melt"], (142, "the picture of step 5 differs".into()));
    let e = caught(|g| g.mixer.as_mut().unwrap()[6].push('0'));
    assert!(e["mixer"].1.starts_with("row 6: ") && e.len() == 1, "{e:?}");
    let e = caught(|g| g.captures.get_mut(&20).unwrap().2.push('0'));
    assert!(e["capture"].0 == 20 && e.len() == 1, "{e:?}");
    let load = secret.golden(10).loads.keys().copied().nth(1).unwrap();
    let changes: [fn(&mut Load); 2] = [|l| l.map_sha256.push('0'), |l| l.start = "reborn".into()];
    for change in changes {
        let e = compare(&secret, 10, |g| change(g.loads.get_mut(&load).unwrap())).unwrap_err();
        assert!(e["load"].0 == load && e.len() == 1, "{e:?}");
    }
    let text = reference("m6a_session/SECRET.session");
    let rows = |kind: &str| Rows::parse(&text).of(kind)[0].clone();
    for (kind, columns) in [
        ("I", &["maxfrags", "pnum", "in", "score"][..]),
        ("J", &["me", "wbs_is_wminfo"]),
    ] {
        let tic = int(&rows(kind), "tic");
        for column in columns {
            let e = compare(&secret, 10, |g| {
                *g.session
                    .at_mut(kind, tic)
                    .unwrap()
                    .get_mut(*column)
                    .unwrap() = "7".into();
            });
            let e = e.unwrap_err();
            assert_eq!(e["session"].0, tic, "{e:?}");
            assert!(
                e["session"].1.starts_with(&format!("{kind} {column} ")),
                "{e:?}"
            );
        }
    }
    let d = planted("SECRET", PlantedFault::MixInMelt);
    assert!(d.first.contains_key("mixer"), "{:?}", d.first);
}

/// FINREG's WAD set with a lump of the finale's text renamed ends where the genuine engine does
/// (`tools/reference/m6a2_victory_stops.py`): without the flat at the display of the victory's tic
/// (`F_TextWrite`, f_finale.c:274), every row before it FINREG's; without a glyph, or the font, the
/// session does not start (`HU_Init`, hu_stuff.c:404-410).
#[test]
fn a_finale_without_its_flat_or_font_ends_where_the_genuine_engine_does() {
    for name in ["NOFLAT", "NOGLYPH", "NOFONT"] {
        let (finreg, rec) = victory_stop(name);
        let (tic, stop) = (rec["stop_tic"].as_i64().unwrap(), &rec["stop"]);
        if name == "NOFLAT" {
            let d = compare(&finreg, 10, |g| g.keep_before(tic)).expect("equal to the stop");
            assert_eq!(rec["tics_run"], tic);
            assert_eq!((d.tics, d.frames), (321, 321));
            continue;
        }
        assert!(tic == -1 && rec["tics_run"] == 0);
        let files = finreg.files();
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let (mode, p) = (ModeSetting::Probe, GameParameters::default());
        let data = GameData::load_episode_session_bite_on_shadowed_body(&refs, mode, 1, 8, 2, p);
        let e = data.expect_err(name);
        assert!(matches!(e, LoadError::SessionStart(StartError::Display(_))));
        assert_eq!(
            e.to_string(),
            format!("the display could not be built: {}", stop.as_str().unwrap())
        );
    }
}
