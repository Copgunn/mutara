//! Episode 2 in doom-play: `--episode` and `--map E2M<N>` read into the episode, the episode
//! refusals (the count of `G_InitNew`'s clamp, g_game.c:1386-1403, refused instead of clamped),
//! the launch line by game mode, the help's account, the start's clean-up of Episode 2 temporary
//! names and the loader's refusal of data without Episode 2. Rust-only;
//! the sessions themselves are compared with the genuine engine in doom-game's `m7a_session`
//! tests and, for doom-play's recordings, by `tools/local/m7a_play_check.py`.

use crate::episode::{EpisodeRefusal, admit, choose};
use crate::session_file::{
    is_episode_leftover_name, is_episode_session_name, is_leftover_name, remove_leftovers,
};
use crate::{HELP, launch_line, load, parse};
use doom_game::app::GameParameters;
use doom_game::session::{DeclaredMode, ModeSetting, ModeSource, SessionMode};
use std::path::Path;

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

/// The episode and map of a command line, or its error text.
fn episode(line: &str) -> Result<(u8, u8), String> {
    parse(args(&format!("--iwad a.wad {line}"))).map(|o| {
        let o = o.expect("options");
        (o.episode, o.map)
    })
}

#[test]
fn the_episode_comes_from_episode_or_from_the_map_and_both_must_agree() {
    let disagree = |flag, map| Err(EpisodeRefusal::Disagrees { flag, map }.to_string());
    let outside = |e| Err(EpisodeRefusal::Outside(e).to_string());
    let twice = |f| Err(EpisodeRefusal::Repeated(f).to_string());
    for (line, want) in [
        ("", Ok((1, 1))),
        ("--map 4", Ok((1, 4))),
        ("--map E1M4", Ok((1, 4))),
        ("--map e1m9", Ok((1, 9))),
        ("--episode 1", Ok((1, 1))),
        ("--episode 1 --map 3", Ok((1, 3))),
        ("--episode 1 --map E1M3", Ok((1, 3))),
        ("--episode 2", Ok((2, 1))),
        ("--episode 2 --map 5", Ok((2, 5))),
        ("--map 5 --episode 2", Ok((2, 5))),
        ("--map E2M5", Ok((2, 5))),
        ("--map e2m8", Ok((2, 8))),
        ("--map E2M8 --episode 2", Ok((2, 8))),
        ("--episode 3", Ok((3, 1))),
        ("--episode 4 --map 2", Ok((4, 2))),
        ("--episode 2 --map E1M3", disagree(2, 1)),
        ("--map E2M3 --episode 1", disagree(1, 2)),
        ("--episode 3 --map E2M1", disagree(3, 2)),
        ("--episode 0", outside(0)),
        ("--episode 5", outside(5)),
        ("--episode 255 --map E2M1", outside(255)),
        // M_CheckParm finds the first of a repeated flag (m_argv.c:45-49): refused
        ("--map E2M3 --map 4", twice("--map")),
        ("--map 4 --episode 2 --map 4", twice("--map")),
        ("--episode 9 --episode 2", twice("--episode")),
        ("--episode 2 --episode 2", twice("--episode")),
    ] {
        assert_eq!(episode(line), want, "{line}");
    }
    for line in [
        "--map E2M0",
        "--map E2M10",
        "--map E3M1",
        "--map E2",
        "--episode",
        "--episode two",
        "--episode -1",
        "--episode 256",
    ] {
        assert!(episode(line).is_err(), "{line}");
    }
    // the flags beside the episode are read as for Episode 1
    let o = parse(args(
        "--iwad a.wad --map E2M8 --skill 4 --respawn --fast --game-mode retail",
    ))
    .unwrap()
    .unwrap();
    let both = GameParameters {
        respawn: true,
        fast: true,
    };
    assert_eq!((o.episode, o.map, o.skill, o.parameters), (2, 8, 4, both));
    assert_eq!(o.game_mode, ModeSetting::Force(SessionMode::Retail));
}

#[test]
fn an_episode_the_mode_lacks_and_episodes_3_and_4_are_refused() {
    let (reg, ret) = (SessionMode::Registered, SessionMode::Retail);
    let above = |episode, mode| Err(EpisodeRefusal::AboveMode { episode, mode });
    for (e, mode, want) in [
        (1, reg, Ok(())),
        (2, reg, Ok(())),
        (1, ret, Ok(())),
        (2, ret, Ok(())),
        (3, reg, Err(EpisodeRefusal::NotBuilt(3))),
        (3, ret, Err(EpisodeRefusal::NotBuilt(3))),
        (4, ret, Err(EpisodeRefusal::NotBuilt(4))),
        (4, reg, above(4, reg)),
    ] {
        assert_eq!(admit(e, mode), want, "{e} {mode:?}");
    }
    assert_eq!(
        EpisodeRefusal::AboveMode {
            episode: 4,
            mode: reg
        }
        .to_string(),
        "episode 4 is above the registered mode's 3 episodes; linuxdoom-1.10 would play episode 3 \
         instead, doom-play refuses"
    );
    assert_eq!(
        EpisodeRefusal::NotBuilt(3).to_string(),
        "Episode 3 is not built yet: doom-play plays Episodes 1 and 2"
    );
    assert_eq!(
        choose(Some(0), None).unwrap_err().to_string(),
        "--episode: there is no episode 0; DOOM's are 1 to 4"
    );
    assert_eq!(
        EpisodeRefusal::Repeated("--map").to_string(),
        "--map is given twice; give it once"
    );
    assert_eq!(
        choose(Some(2), Some(1)).unwrap_err().to_string(),
        "--map names episode 1 but --episode is 2; give one or make them agree"
    );
}

/// The loader refuses before reading a lump when the mode does not admit the episode (forced, or
/// probed from the IWAD), and names the start map when the data has no Episode 2: an Episode 1
/// WAD set (as a shareware IWAD would be) asked for Episode 2 stops at the first of its lumps the
/// load looks up, the start's music `D_E2M1` (s_sound.c:235-236), where linuxdoom-1.10 clamps a
/// shareware game to Episode 1 (g_game.c:1395-1397) and a registered one stops there too.
#[test]
fn the_loader_refuses_episodes_it_does_not_play_and_data_without_episode_2() {
    let options = |line: &str| {
        parse(args(&format!("--iwad a.wad {line}")))
            .unwrap()
            .unwrap()
    };
    let not_a_wad: &[&[u8]] = &[b"not a wad"];
    for (line, want) in [
        (
            "--episode 3 --game-mode retail",
            EpisodeRefusal::NotBuilt(3),
        ),
        (
            "--episode 4 --game-mode registered",
            admit(4, SessionMode::Registered).unwrap_err(),
        ),
    ] {
        assert_eq!(
            load(&options(line), not_a_wad).err(),
            Some(want.to_string()),
            "{line}"
        );
    }
    let e = load(&options("--episode 2"), not_a_wad).err();
    assert!(
        e.as_ref()
            .is_some_and(|e| e.starts_with("a.wad: not a valid WAD")),
        "{e:?}"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files: Vec<Vec<u8>> = [
        "tests/reference/m6a_wads/episode.wad",
        "tests/reference/m5b_gfx.wad",
        "tests/reference/m5c_sfx.wad",
        "tests/reference/m6a_wads/m6a_gfx.wad",
        "tests/reference/m6a_wads/m6a_music.wad",
    ]
    .iter()
    .map(|p| std::fs::read(root.join(p)).expect("a committed WAD"))
    .collect();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let e = load(&options("--map E2M1"), &refs).err();
    let refused = |e: &String| e.starts_with("E2M1: a music lump is missing");
    assert!(e.as_ref().is_some_and(refused), "{e:?}");
    assert!(
        load(&options("--map E1M1"), &refs).is_ok(),
        "Episode 1 loads"
    );
}

#[test]
fn the_launch_line_says_what_the_mode_shows_on_episode_2() {
    let line = |mode, source, episode| {
        launch_line(
            DeclaredMode { mode, source },
            Path::new("doom.wad"),
            episode,
        )
    };
    let (reg, ret) = (SessionMode::Registered, SessionMode::Retail);
    let e1 = "game mode registered (the IWAD has no fourth episode); linuxdoom-1.10 decides by \
              the file name only and would run this file as registered";
    assert_eq!(line(reg, ModeSource::Probed, 1), e1);
    assert_eq!(
        line(reg, ModeSource::Probed, 2),
        format!(
            "{e1}. Episode 2 in registered mode shows its own sky (SKY2) and its switches change \
             their pictures, as linuxdoom-1.10 does in registered"
        )
    );
    assert_eq!(
        line(ret, ModeSource::Forced, 2),
        "game mode retail (forced by --game-mode); linuxdoom-1.10 decides by the file name only \
         and would run this file as registered. Episode 2 in retail mode shows the Episode 1 sky, \
         and its Episode 2 switches work without changing their pictures or clicking, as \
         linuxdoom-1.10 does in retail; --game-mode registered shows its own sky and switches that \
         change"
    );
}

#[test]
fn the_help_describes_episode_2() {
    for needle in [
        "--episode N          the episode, 1 (default) or 2",
        "and so is E2M1..E2M9, which chooses Episode 2 as --episode 2 does",
        "E2M5's secret exit leads to E2M9, which returns to E2M6",
        "the art screen VICTORY2 (in both modes)",
        "E2M<map>-skill<n>-<retail|registered>-<yyyymmdd-hhmmss>.lmp",
        "retail mode shows the Episode 1 sky over Episode 2",
        "its music D_E2M<N> or the sky\ntextures SKY1 and SKY2 (in retail also SKY3) is refused",
        "but SKY1 in registered mode",
        "shareware IWAD, which has no Episode 2, it plays Episode 1 instead",
    ] {
        assert!(HELP.contains(needle), "{needle}");
    }
}

/// Episode 2 recordings' names (`episode_session_name`, with the mode token) and their temporary
/// files are recognised beside Episode 1's, and nothing else is.
#[test]
fn episode_2_names_and_their_leftovers_are_recognised() {
    for name in [
        "E2M1-skill2-retail-20261217-090507.lmp",
        "E2M9-skill4-registered-20261217-090507.lmp",
        "E2M5-skill0-retail-20261217-090507-2.lmp",
        "E2M5-skill0-retail-20261217-090507-9999.lmp",
    ] {
        assert!(is_episode_session_name(name), "{name}");
        for tail in ["1.tmp", "4294967295.claim.tmp"] {
            let leftover = format!("{name}.{tail}");
            assert!(is_episode_leftover_name(&leftover), "{leftover}");
            assert!(!is_leftover_name(&leftover), "{leftover}: not Episode 1's");
        }
    }
    for name in [
        "E1M1-skill2-retail-20261217-090507.lmp",
        "E2M1-skill2-20261217-090507.lmp",
        "E2M1-skill2-shareware-20261217-090507.lmp",
        "E2M0-skill2-retail-20261217-090507.lmp",
        "E2M1-skill2-retail-20261217-090507-1.lmp",
        "E2M1-skill2-retail-20261217-090507-10000.lmp",
        "E2M1-skill2-retail-2026121-090507.lmp",
        "E2M1-skill2-retail-20261217-090507.lmpx",
        "E3M1-skill2-retail-20261217-090507.lmp",
        "E2M1-skill2-retail-20261217-090507",
        "",
    ] {
        assert!(!is_episode_session_name(name), "{name}");
        assert!(
            !is_episode_leftover_name(&format!("{name}.1.tmp")),
            "{name}"
        );
    }
    let name = "E2M1-skill2-retail-20261217-090507.lmp";
    for tail in [
        "0.tmp",
        "01.tmp",
        "4294967296.tmp",
        "1.claim",
        "1",
        "x.tmp",
        ".tmp",
    ] {
        let leftover = format!("{name}.{tail}");
        assert!(!is_episode_leftover_name(&leftover), "{leftover}");
    }
}

/// The start's clean-up removes stale Episode 2 temporary files and keeps the recording itself,
/// a fresh temporary file and every other name.
#[test]
fn the_start_removes_stale_episode_2_leftovers_only() {
    let dir = std::env::temp_dir().join(format!(
        "doom-play-m7a-session-leftovers-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let names = [
        "E2M1-skill2-retail-20261217-090507.lmp",
        "E2M1-skill2-retail-20261217-090507.lmp.41.tmp",
        "E2M1-skill2-registered-20261217-090507-2.lmp.42.claim.tmp",
        "E1M1-skill2-20261217-090507.lmp.43.tmp",
        "E2M1-skill2-20261217-090507.lmp.44.tmp",
        "notes.txt",
    ];
    for n in names {
        std::fs::write(dir.join(n), b"x").unwrap();
    }
    let now = std::time::SystemTime::now();
    assert_eq!(
        remove_leftovers(&dir, now),
        (0, vec![]),
        "nothing stale yet"
    );
    let later = now + std::time::Duration::from_secs(2 * 3_600);
    assert_eq!(remove_leftovers(&dir, later), (3, vec![]));
    let mut left: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(left, [names[4], names[0], names[5]]);
    std::fs::remove_dir_all(&dir).unwrap();
}
