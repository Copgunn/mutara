//! Episode 1 fuzz seeds for `fuzz/fuzz_targets/episode_dses6.rs`: `DSES` 6 states of the episode
//! session that plays Episodes 1 and 2, over the committed synthetic Episode 1 WADs and demos of
//! five M6a items. The Episode 2 seeds are `wire33_session.rs`'s `write_dses_6_fuzz_seeds`.
//! Rust-only: the states are the session's own, saved for a fuzz corpus.
mod m6a;

use doom_game::session::demo::EpisodeDemo;
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{ModeSetting, Session, SessionData, SessionMode, SessionSettings};
use doom_render::{Frame, GameState};
use std::path::PathBuf;
use std::sync::Arc;

/// Written to `EPISODE_DSES6_FUZZ_SEEDS/episode_dses6` (a no-op without it): CHAIN, SECRET,
/// REBHELD, FINREG and FINRET through the session on episode 1, saved every 100 tics, after each
/// tic that changes the game state, and at the start of each melt. Each seed decodes as
/// an Episode 1 state; each of level, intermission, finale and melt in progress is saved at least
/// once, and a refused tic fails the writer rather than ending its item early.
#[test]
#[ignore = "writes seeds: EPISODE_DSES6_FUZZ_SEEDS"]
fn write_episode_1_dses_6_fuzz_seeds() {
    let Some(dir) = std::env::var_os("EPISODE_DSES6_FUZZ_SEEDS")
        .map(|d| PathBuf::from(d).join("episode_dses6"))
    else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("seed directory");
    let mut seen = [0usize; 4];
    let mut save = |s: &Session, tag: &str| {
        let bytes = s.save_v6().expect("saveable").encode();
        let kind = match (s.melt_in_progress(), s.gamestate()) {
            (true, _) => 3,
            (_, GameState::Level) => 0,
            (_, GameState::Intermission) => 1,
            (_, GameState::Finale) => 2,
        };
        seen[kind] += 1;
        let decoded = SessionStateV6::decode(&bytes).expect("a seed decodes");
        assert_eq!(decoded.episode, 1, "{tag}");
        std::fs::write(dir.join(tag), &bytes).expect("seed");
    };
    for name in ["CHAIN", "SECRET", "REBHELD", "FINREG", "FINRET"] {
        let item = m6a::item(name);
        let files: Vec<Vec<u8>> = (item.wads.iter())
            .map(|w| std::fs::read(m6a::root(w)).expect("WAD"))
            .collect();
        let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
        let lmp = std::fs::read(m6a::root(&item.lmp)).expect("demo");
        let mode = match item.mode.as_str() {
            "retail" => SessionMode::Retail,
            _ => SessionMode::Registered,
        };
        let data = SessionData::load_episode_1_or_2(&refs, &[], ModeSetting::Force(mode), 1)
            .expect("Episode 1 data");
        let demo = EpisodeDemo::parse_episode_1_or_2(&lmp, mode).expect("an Episode 1 demo");
        let settings = SessionSettings {
            map: demo.map,
            skill: demo.skill,
            screenblocks: 10,
        };
        let mut s = Session::new_episode_bite_on_shadowed_body(
            Arc::new(data),
            settings,
            demo.parameters,
            1,
        )
        .expect("starts");
        let mut picture = Frame::new();
        for (t, &c) in demo.commands.iter().enumerate() {
            let state = s.gamestate();
            if t % 100 == 0 {
                save(&s, &format!("{name}_{t}"));
            }
            if let Err(e) = s.tic_finale_and_melt(c) {
                panic!("{name} tic {t} refused: {e:?}");
            }
            if s.gamestate() != state {
                save(&s, &format!("{name}_{t}_changed"));
            }
            if s.melt_in_progress() {
                save(&s, &format!("{name}_{t}_melt"));
            }
            while s.melt_in_progress() {
                s.melt_step(&mut picture).expect("a melt step");
            }
        }
    }
    eprintln!("Episode 1 DSES 6 seeds [level, intermission, finale, melt]: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}
