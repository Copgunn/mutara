//! Episode 1 in the episode session that plays a bite on a shadowed player body
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`, `DSES` version 6): its loader
//! (`SessionData::load_episode_1_or_2`), its data check, its sky lookup in retail
//! (g_game.c:458-468), its demo reader's clamps (`G_InitNew`, g_game.c:1379-1412) and its saved
//! state, over the committed synthetic Episode 1 WADs and demos of the M6a items. Rust-only
//! safety and consistency: the load tics, maps and finale tics expected here are the genuine
//! engine's, read from `tests/reference/m6a_state.txt` and `m6a_results.json`
//! (`tools/reference/m6a_goldens.py`); no Rust output feeds an expectation. The sessions' tics
//! against the genuine streams are a separate comparison.
mod m6a;

use doom_game::session::demo::{EpisodeDemo, EpisodeDemoError};
use doom_game::session::finale_melt::{Configuration, FinaleMeltTicKind};
use doom_game::session::state::DsesError;
use doom_game::session::state_v5::SessionStateV5;
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{
    DataError, ModeSetting, Session, SessionData, SessionMode, SessionSettings, StartError,
};
use doom_render::{Frame, GameState, ResourceError};
use doom_sim::GameParameters;
use std::sync::Arc;

/// The committed synthetic Episode 1 WAD set of the M6a items (`m6a_manifest.json`, `episode`).
const WADS: [&str; 5] = [
    "tests/reference/m6a_wads/episode.wad",
    "tests/reference/m5b_gfx.wad",
    "tests/reference/m5c_sfx.wad",
    "tests/reference/m6a_wads/m6a_gfx.wad",
    "tests/reference/m6a_wads/m6a_music.wad",
];

fn wads() -> Vec<Vec<u8>> {
    WADS.iter()
        .map(|w| std::fs::read(m6a::root(w)).expect("a committed WAD"))
        .collect()
}

fn refs(files: &[Vec<u8>]) -> Vec<&[u8]> {
    files.iter().map(Vec::as_slice).collect()
}

fn settings(map: u8) -> SessionSettings {
    SessionSettings {
        map,
        skill: 2,
        screenblocks: 10,
    }
}

/// Every occurrence of `from` in `bytes` replaced by `to` (of the same length).
fn rename(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i + from.len() <= out.len() {
        if &out[i..i + from.len()] == from {
            out[i..i + from.len()].copy_from_slice(to);
            i += from.len();
        } else {
            i += 1;
        }
    }
    out
}

/// `load_episode_1_or_2` admits episodes 1 and 2 only; the episode session of `DSES` 5 keeps
/// refusing Episode 1 (its loader and its data check), and the session that admits Episode 1 runs
/// only over that loader's Episode 1 data.
#[test]
fn the_episode_1_or_2_loader_admits_episode_1_and_the_older_episode_session_refuses_it() {
    let files = wads();
    let refs = refs(&files);
    let reg = ModeSetting::Force(SessionMode::Registered);
    assert!(matches!(
        SessionData::load_episode(&refs, &[], reg, 1),
        Err(DataError::Episode(1))
    ));
    for e in [0u8, 3, 4, 255] {
        let r = SessionData::load_episode_1_or_2(&refs, &[], reg, e);
        assert!(matches!(r, Err(DataError::Episode(x)) if x == e), "{e}");
    }
    let data = SessionData::load_episode_1_or_2(&refs, &[], reg, 1).expect("Episode 1 data");
    assert_eq!(data.episode(), 1);
    let data = Arc::new(data);
    let p = GameParameters::default();
    assert_eq!(
        Session::new_episode(data.clone(), settings(1), p, 1).err(),
        Some(StartError::Domain)
    );
    assert_eq!(
        Session::new_episode_bite_on_shadowed_body(data.clone(), settings(1), p, 2).err(),
        Some(StartError::Domain)
    );
    for map in 1..=9 {
        let s = Session::new_episode_bite_on_shadowed_body(data.clone(), settings(map), p, 1)
            .expect("starts");
        assert_eq!(
            s.configuration(),
            Configuration::EpisodeSessionBiteOnShadowedBody
        );
        assert_eq!((s.data().episode(), s.map()), (1, map));
        assert!(matches!(
            s.save_v5(),
            Err(DsesError::Configuration(
                Configuration::EpisodeSessionBiteOnShadowedBody
            ))
        ));
        assert_eq!(s.save_v6().expect("saveable").episode, 1);
    }
    // The Episode 1 data of the older configurations' loader has not made the retail sky lookup.
    let older = Arc::new(SessionData::load(&refs, reg).expect("Episode 1 data"));
    assert_eq!(
        Session::new_episode_bite_on_shadowed_body(older.clone(), settings(1), p, 1).err(),
        Some(StartError::Domain)
    );
    let s = Session::new_episode_bite_on_shadowed_body(data, settings(1), p, 1).expect("starts");
    let state = s.save_v6().expect("saveable");
    assert!(matches!(
        Session::restore_v6(older, &state, s.level().clone()),
        Err(DsesError::Inconsistent("the session data's episode"))
    ));
}

/// In retail, `G_DoLoadLevel` compares the game mode with `pack_plut`, whose value is `retail`'s
/// (doomdef.h:38-57), and looks up `SKY3` at every load (g_game.c:458-462, `R_TextureNumForName`
/// stopping at a missing name, r_data.c:718-729): Episode 1 retail data without it is refused when
/// it loads; registered makes no such lookup.
#[test]
fn retail_episode_1_data_without_sky3_is_refused_when_it_loads() {
    let files = wads();
    let (reg, ret) = (
        ModeSetting::Force(SessionMode::Registered),
        ModeSetting::Force(SessionMode::Retail),
    );
    assert!(SessionData::load_episode_1_or_2(&refs(&files), &[], ret, 1).is_ok());
    let renamed: Vec<Vec<u8>> = files.iter().map(|f| rename(f, b"SKY3", b"SKZ3")).collect();
    let r = SessionData::load_episode_1_or_2(&refs(&renamed), &[], ret, 1);
    assert!(
        matches!(&r, Err(DataError::Resources(ResourceError::TextureNotFound(n))) if n == "SKY3"),
        "{r:?}"
    );
    assert!(SessionData::load_episode_1_or_2(&refs(&renamed), &[], reg, 1).is_ok());
}

/// The clamps of `G_InitNew` (g_game.c:1379-1412) on an Episode 1 header read by
/// `parse_episode_1_or_2`: an episode byte 0 is episode 1, a map byte 0 map 1 and above 9 map 9,
/// a skill above 4 is 4; an episode clamped to 3 (registered) or 4 (retail) is refused. The reader
/// of the `DSES` 5 session keeps refusing episode 1.
#[test]
fn the_episode_1_or_2_demo_reader_clamps_episode_1_headers_as_g_initnew() {
    let p = GameParameters {
        respawn: true,
        fast: false,
    };
    let cmds = [doom_sim::TicCommand::default(); 3];
    let base = doom_sim::demo::write_demo_episode(1, 4, 3, p, &cmds).expect("a demo");
    let header = |episode: u8, map: u8, skill: u8| {
        let mut b = base.clone();
        (b[1], b[2], b[3]) = (skill, episode, map);
        b
    };
    let (reg, ret) = (SessionMode::Registered, SessionMode::Retail);
    for (episode, map, skill, mode, want) in [
        (1, 4, 3, reg, Ok((1, 4, 3))),
        (0, 4, 3, reg, Ok((1, 4, 3))),
        (0, 4, 3, ret, Ok((1, 4, 3))),
        (1, 0, 3, reg, Ok((1, 1, 3))),
        (1, 10, 3, reg, Ok((1, 9, 3))),
        (1, 255, 3, ret, Ok((1, 9, 3))),
        (1, 4, 5, reg, Ok((1, 4, 4))),
        (0, 0, 255, ret, Ok((1, 1, 4))),
        (2, 10, 1, reg, Ok((2, 9, 1))),
        (3, 1, 2, reg, Err(EpisodeDemoError::Episode(3))),
        (9, 1, 2, reg, Err(EpisodeDemoError::Episode(3))),
        (4, 1, 2, ret, Err(EpisodeDemoError::Episode(4))),
        (9, 1, 2, ret, Err(EpisodeDemoError::Episode(4))),
    ] {
        let bytes = header(episode, map, skill);
        let got = EpisodeDemo::parse_episode_1_or_2(&bytes, mode);
        let line = format!("{episode} {map} {skill} {mode:?}");
        assert_eq!(
            got.as_ref()
                .map(|d| (d.episode, d.map, d.skill))
                .map_err(|e| *e),
            want,
            "{line}"
        );
        if let Ok(d) = got {
            assert_eq!((d.parameters, d.commands.len()), (p, 3), "{line}");
        }
    }
    for (episode, mode) in [(0, reg), (1, reg), (1, ret)] {
        assert_eq!(
            EpisodeDemo::parse(&header(episode, 4, 3), mode).err(),
            Some(EpisodeDemoError::Episode(1))
        );
    }
}

/// What a run through the session showed: the load tics and maps, and the tics of the victory and
/// of the finale's stage 1.
#[derive(Debug, Default, PartialEq)]
struct Run {
    loads: Vec<(u64, u8)>,
    victory: Option<u64>,
    art: Option<u64>,
    tics: usize,
    restores: usize,
}

/// An M6a item's demo through the session that admits Episode 1, saved as `DSES` 6, read back
/// and restored before every tic, the restored session going on.
fn run(name: &str) -> Run {
    let item = m6a::item(name);
    let files: Vec<Vec<u8>> = (item.wads.iter())
        .map(|w| std::fs::read(m6a::root(w)).expect("WAD"))
        .collect();
    let lmp = std::fs::read(m6a::root(&item.lmp)).expect("demo");
    let mode = match item.mode.as_str() {
        "retail" => SessionMode::Retail,
        _ => SessionMode::Registered,
    };
    let lumps: [(&str, &[u8]); 1] = [(&item.lmp, &lmp)];
    let data = SessionData::load_episode_1_or_2(&refs(&files), &lumps, ModeSetting::Force(mode), 1)
        .expect("Episode 1 data");
    let data = Arc::new(data);
    let demo = EpisodeDemo::parse_episode_1_or_2(&lmp, mode).expect("an Episode 1 demo");
    assert_eq!(
        (demo.episode, demo.map, demo.skill),
        (1, item.map, item.skill)
    );
    let settings = SessionSettings {
        map: demo.map,
        skill: demo.skill,
        screenblocks: 10,
    };
    let mut s =
        Session::new_episode_bite_on_shadowed_body(data.clone(), settings, demo.parameters, 1)
            .expect("starts");
    let mut out = Run::default();
    let mut picture = Frame::new();
    for (i, &cmd) in demo.commands.iter().enumerate() {
        let state = s.save_v6().expect("saveable");
        assert_eq!(state.episode, 1);
        let bytes = state.encode();
        let decoded = SessionStateV6::decode(&bytes).expect("decodes");
        assert_eq!(decoded, state, "{name} tic {i}");
        assert!(SessionStateV5::decode(&bytes).is_err());
        let restored = Session::restore_v6(data.clone(), &decoded, s.level().clone())
            .unwrap_or_else(|e| panic!("{name} tic {i}: {e:?}"));
        assert_eq!(
            restored.save_v6().expect("saveable").encode(),
            bytes,
            "{name} tic {i}"
        );
        s = restored;
        out.restores += 1;
        let r = s
            .tic_finale_and_melt(cmd)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        match r.kind {
            FinaleMeltTicKind::Load { map, .. } => out.loads.push((r.tic, map)),
            FinaleMeltTicKind::Victory => out.victory = Some(r.tic),
            _ => {}
        }
        if out.art.is_none() && r.finale.is_some_and(|f| f.stage == 1) {
            out.art = Some(r.tic);
        }
        while s.melt_in_progress() {
            s.melt_step(&mut picture).expect("a melt step");
        }
        out.tics += 1;
    }
    out
}

/// The genuine engine's loads of an item after its start (`m6a_state.txt`'s L rows: the load
/// tic and the map).
fn genuine_loads(name: &str) -> Vec<(u64, u8)> {
    let text = std::fs::read_to_string(m6a::reference("m6a_state.txt")).expect("state golden");
    text.lines()
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|f| f[0] == "L" && f[1] == name && f[2] != "0")
        .map(|f| (f[3].parse().expect("tic"), f[4].parse().expect("map")))
        .collect()
}

/// CHAIN (E1M1 to E1M8 by the normal exits) and SECRET (E1M3's secret exit to E1M9, E1M9's secret
/// exit to E1M9 again, its normal exit back to E1M4, g_game.c:1087-1099) through the session that
/// admits Episode 1, saved, read back and restored before every tic: every load at the genuine
/// engine's tic and map, every tic of the demo played, no refusal.
#[test]
fn an_episode_1_session_restored_from_dses_6_before_every_tic_loads_where_the_genuine_engine_loads()
{
    for name in ["CHAIN", "SECRET"] {
        let item = m6a::item(name);
        let r = run(name);
        assert_eq!(r.loads, genuine_loads(name), "{name}");
        assert!(!r.loads.is_empty(), "{name}");
        assert_eq!((r.tics, r.restores), (item.session_tics, item.session_tics));
        assert_eq!((r.victory, r.art), (None, None), "{name}");
    }
}

/// FINREG and FINRET (E1M8 in registered and in retail mode): the victory on the tic after E1M8's
/// exit (g_game.c:1033-1038, 639-641) and the art screen from finale tic 1,571 (f_finale.c:241),
/// at the genuine engine's tics (`m6a_results.json`), the session saved, read back and restored
/// before every tic.
#[test]
fn an_episode_1_session_reaches_the_finale_and_its_art_screen_at_the_genuine_tics() {
    let results = std::fs::read_to_string(m6a::reference("m6a_results.json")).expect("results");
    for (name, victory, art) in [("FINREG", 321, 1891), ("FINRET", 321, 1891)] {
        let witnesses = [
            format!("tic {victory} is the finale"),
            format!("stage 1 from tic {art}"),
        ];
        assert!(witnesses.iter().all(|w| results.contains(w.as_str())));
        let item = m6a::item(name);
        let r = run(name);
        assert_eq!(r.loads, Vec::new(), "{name}");
        assert_eq!((r.victory, r.art), (Some(victory), Some(art)), "{name}");
        assert_eq!(r.tics, item.session_tics, "{name}");
    }
}

/// A `DSES` 6 state of an Episode 1 session in a level after an intermission holds Episode 1's ten
/// animations (`NUMANIMS[0]`, wi_stuff.c:263-268): the rule that Episode 2's tenth animation slot
/// stays fresh is not applied to it, and a state whose episode byte is changed to 2 is refused.
#[test]
fn a_dses_6_state_of_episode_1_keeps_its_tenth_animation_and_its_episode() {
    let item = m6a::item("CHAIN");
    let files: Vec<Vec<u8>> = (item.wads.iter())
        .map(|w| std::fs::read(m6a::root(w)).expect("WAD"))
        .collect();
    let lmp = std::fs::read(m6a::root(&item.lmp)).expect("demo");
    let reg = ModeSetting::Force(SessionMode::Registered);
    let data = Arc::new(SessionData::load_episode_1_or_2(&refs(&files), &[], reg, 1).unwrap());
    let demo = EpisodeDemo::parse_episode_1_or_2(&lmp, SessionMode::Registered).unwrap();
    let p = demo.parameters;
    let mut s =
        Session::new_episode_bite_on_shadowed_body(data.clone(), settings(1), p, 1).unwrap();
    let mut picture = Frame::new();
    // The first load after an intermission (the genuine engine's tic 142) and one tic of E1M2.
    for &cmd in &demo.commands[..=143] {
        s.tic_finale_and_melt(cmd).expect("a tic");
        while s.melt_in_progress() {
            s.melt_step(&mut picture).expect("a melt step");
        }
    }
    assert_eq!((s.gamestate(), s.map()), (GameState::Level, 2));
    let state = s.save_v6().expect("saveable");
    assert!(state.base.wi.anims[9] != Default::default());
    assert!(state.check().is_ok());
    let mut two = state.clone();
    two.episode = 2;
    assert!(two.check().is_err());
    assert!(SessionStateV6::decode(&two.encode()).is_err());
    let mut zero = state.encode();
    zero[14] = 0;
    assert!(matches!(
        SessionStateV6::decode(&zero),
        Err(DsesError::Value("episode"))
    ));
}
