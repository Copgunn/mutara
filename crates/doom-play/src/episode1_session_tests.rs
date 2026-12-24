//! Episode 1 in doom-play runs on the episode session that plays a bite on a shadowed player body
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`), as Episode 2 does: every flag reaches it,
//! and its demo keeps Episode 1's bytes (the header of `G_BeginRecording`, g_game.c:1555-1566,
//! episode byte 1) and file name. Rust-only; the session itself is compared with the genuine engine
//! elsewhere.

use crate::melt_tests::at;
use crate::{load, parse};
use doom_game::app::{App, GameParameters, Host, Mode, PAUSE_COMMAND, SessionConfig, Timestamp};
use doom_game::input::keys::{KEY_PAUSE, KEY_UPARROW};
use doom_game::session::demo::{EpisodeDemo, SessionDemo, replay_finale_and_melt};
use doom_game::session::finale_melt::Configuration;
use doom_game::session::{ModeSource, Session, SessionMode, SessionSettings};
use std::path::Path;
use std::sync::Arc;

fn options(line: &str) -> crate::Options {
    let args = format!("--iwad a.wad {line}");
    parse(args.split_whitespace().map(String::from))
        .unwrap()
        .unwrap()
}

/// The committed synthetic Episode 1 WADs.
fn files() -> Vec<Vec<u8>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    [
        "m6a_wads/episode.wad",
        "m5b_gfx.wad",
        "m5c_sfx.wad",
        "m6a_wads/m6a_gfx.wad",
        "m6a_wads/m6a_music.wad",
        "m6b_wads/m6b_gfx.wad",
    ]
    .iter()
    .map(|p| std::fs::read(root.join(p)).expect("a committed WAD"))
    .collect()
}

#[test]
fn episode_1_loads_the_episode_session_with_every_flag() {
    let files = files();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    let none = GameParameters::default();
    let (reg, ret) = (SessionMode::Registered, SessionMode::Retail);
    for (line, map, skill, parameters, mode, source) in [
        ("", 1, 2, none, reg, ModeSource::Probed),
        ("--map 9", 9, 2, none, reg, ModeSource::Probed),
        ("--map E1M3 --skill 0", 3, 0, none, reg, ModeSource::Probed),
        (
            "--episode 1 --map 8 --skill 1",
            8,
            1,
            none,
            reg,
            ModeSource::Probed,
        ),
        (
            "--skill uv --respawn",
            1,
            3,
            GameParameters {
                respawn: true,
                fast: false,
            },
            reg,
            ModeSource::Probed,
        ),
        (
            "--skill 4 --respawn --fast",
            1,
            4,
            both,
            reg,
            ModeSource::Probed,
        ),
        (
            "--map e1m5 --fast --game-mode retail",
            5,
            2,
            GameParameters {
                respawn: false,
                fast: true,
            },
            ret,
            ModeSource::Forced,
        ),
        (
            "--game-mode registered",
            1,
            2,
            none,
            reg,
            ModeSource::Forced,
        ),
    ] {
        let data = load(&options(line), &refs).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(
            data.session_configuration(),
            Configuration::EpisodeSessionBiteOnShadowedBody,
            "{line}"
        );
        assert_eq!(data.episode(), 1, "{line}");
        assert_eq!(data.parameters(), parameters, "{line}");
        let m = data.session_mode().expect("a session mode");
        assert_eq!((m.mode, m.source), (mode, source), "{line}");
        let mut host = FileHost::default();
        let app = App::new(data, SessionConfig::default(), &mut host);
        let s = app.session().expect("a session");
        assert_eq!((s.map(), s.settings().skill), (map, skill), "{line}");
        assert_eq!(s.parameters(), parameters, "{line}");
    }
    let e = load(&options("--map E1M2"), &[b"not a wad"]).err();
    assert!(
        e.as_ref()
            .is_some_and(|e| e.starts_with("a.wad: not a valid WAD")),
        "{e:?}"
    );
}

#[derive(Default)]
struct FileHost {
    saved: Vec<(String, Vec<u8>)>,
}

impl Host for FileHost {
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

/// An Episode 1 session through the app with the Pause key pressed twice: its demo is named
/// `E1M1-skill4-registered-<time>.lmp`, has the header `G_BeginRecording` writes (version 110,
/// skill 4, episode 1, map 1, both parameter bytes, g_game.c:1555-1566), reads back by the wire 29
/// reader with the same bytes and by the episode session's reader as episode 1, and replays
/// through a fresh session of the same configuration to the same saved state (`DSES` 6).
#[test]
fn an_episode_1_recording_keeps_its_name_and_bytes_and_replays() {
    let files = files();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let data = load(&options("--skill 4 --respawn --fast"), &refs).expect("loads");
    let mut host = FileHost::default();
    let mut app = App::new(data, SessionConfig::default(), &mut host);
    let mut k = 0;
    let mut run_to = |app: &mut App, host: &mut FileHost, tics: u64| {
        while app.tic() < tics && app.mode() == &Mode::Playing {
            k += 1;
            assert!(k < 10_000, "{tics} tics not reached");
            app.update(at(k), host);
        }
    };
    app.key(KEY_UPARROW, true, &mut host);
    run_to(&mut app, &mut host, 40);
    for _ in 0..2 {
        let t = app.tic();
        app.key(KEY_PAUSE, true, &mut host);
        app.key(KEY_PAUSE, false, &mut host);
        run_to(&mut app, &mut host, t + 20);
    }
    let pauses = (app.recorder().commands().iter())
        .filter(|c| c.buttons == PAUSE_COMMAND)
        .count();
    assert_eq!(pauses, 2);
    app.quit(&mut host);
    let (name, bytes) = host.saved.last().expect("a demo file").clone();
    assert!(name.starts_with("E1M1-skill4-registered-"), "{name}");
    assert_eq!(bytes[..7], [110, 4, 1, 1, 0, 1, 1]);
    let (demo, parameters) = SessionDemo::parse_v4(&bytes).expect("the wire 29 reader");
    assert_eq!(demo.commands, app.recorder().commands());
    assert_eq!(demo.bytes_v4(parameters).expect("written"), bytes);
    let e = EpisodeDemo::parse_episode_1_or_2(&bytes, SessionMode::Registered).expect("read");
    assert_eq!(
        (e.episode, e.map, e.skill, e.parameters),
        (1, 1, 4, parameters)
    );
    assert_eq!(e.bytes().expect("written"), bytes);
    let played = app.session().expect("session");
    let settings = SessionSettings {
        map: 1,
        skill: 4,
        screenblocks: 10,
    };
    let data = Arc::clone(played.data());
    let mut fresh = Session::new_episode_bite_on_shadowed_body(data, settings, parameters, 1)
        .expect("a fresh session");
    let end = replay_finale_and_melt(&mut fresh, &e.commands, |_, _| {}, |_, _, _| {});
    assert_eq!((end, fresh.gametic()), (None, played.gametic()));
    let state = |s: &Session| s.save_v6().expect("saveable").encode();
    assert_eq!(state(&fresh), state(played));
}
