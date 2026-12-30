//! Mutation survivors of the Mutants run on `49245876` (the fold's step 2), each test naming what
//! it pins. Rust-only admission rules already written in `app/recorder.rs`: only the recorder of
//! the pause-key configuration admits the pause command ([`Recorder::admits`],
//! `G_BuildTiccmd`, g_game.c:426-430).
#![allow(clippy::unwrap_used, reason = "test code")]

use doom_game::app::{
    App, FinaleMeltSessionTicReport, GameData, GameParameters, Host, MeltStepShown, PAUSE_COMMAND,
    SessionConfig, Timestamp,
};
use doom_game::session::{ModeSetting, Session, SessionData, SessionSettings};
use doom_render::SessionDisplayStateV6;
use doom_render::SessionRestoreError;
use doom_render::d_display::DisplayRestoreError;
use doom_sim::TicCommand;
use std::path::Path;

struct H;
impl Host for H {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
    }
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn save(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn finale_melt_tic(&mut self, _: &FinaleMeltSessionTicReport<'_>) {}
    fn melt_step(&mut self, _: &MeltStepShown<'_>) {}
}

fn files() -> Vec<Vec<u8>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference");
    [
        "m6a_wads/episode.wad",
        "m5b_gfx.wad",
        "m5c_sfx.wad",
        "m6a_wads/m6a_gfx.wad",
        "m6a_wads/m6a_music.wad",
        "m6b_wads/m6b_gfx.wad",
    ]
    .iter()
    .map(|w| std::fs::read(dir.join(w)).expect("WAD"))
    .collect()
}

fn admits_pause(data: GameData) -> bool {
    let app = App::new(data, SessionConfig::default(), &mut H);
    let pause = TicCommand {
        buttons: PAUSE_COMMAND,
        ..TicCommand::default()
    };
    app.recorder().admits(&pause)
}

/// Pins `Configuration::episode_session` returning `true` (`session/finale_melt.rs:144`): the
/// recording of the earlier session configurations stays the earlier writers' (the plain,
/// finale-and-melt and wire 28 recorders admit no pause command), while the pause-key
/// configuration's recording admits it. Were every session configuration written by the episode
/// recorder, the three earlier ones would admit the pause command too. The public API reaches
/// it through the recorder the app holds.
#[test]
fn only_the_pause_key_configuration_records_the_pause_command() {
    let files = files();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let mode = ModeSetting::Probe;
    let older = [
        GameData::load_session(&refs, mode, 1, 2).unwrap(),
        GameData::load_finale_and_melt_session(&refs, mode, 1, 2).unwrap(),
        GameData::load_wire28_session(&refs, mode, 1, 2).unwrap(),
    ];
    for data in older {
        assert!(!admits_pause(data));
    }
    let both = GameParameters::default();
    let data = GameData::load_wire29_session(&refs, mode, 1, 2, both).unwrap();
    assert!(admits_pause(data));
}

/// Pins `SessionDisplayStateV6::check_episode_1_or_2` returning `Ok(())` (`d_display/episode.rs:193`).
/// The display of an episode session that admits Episode 1 restores a `DDSP` 6 state only after
/// the rules the state's `check` holds (`restore_session_v6`'s contract: version 5's field rules
/// apply to it too). A state whose paused-tic count no level tic can have (the level has run no
/// tic, so no tic of it was paused) is refused as inconsistent, and the display keeps its state.
/// The restore of the game's own layer applies the same rule through its decoder, so the render
/// crate's restore is reached only through the public display.
#[test]
fn an_episode_1_or_2_display_refuses_a_state_version_5_refuses() {
    let files = files();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let data = SessionData::load_episode_1_or_2(&refs, &[], ModeSetting::Probe, 1).unwrap();
    let settings = SessionSettings {
        map: 1,
        skill: 2,
        screenblocks: 10,
    };
    let session = Session::new_episode_bite_on_shadowed_body(
        data.into(),
        settings,
        GameParameters::default(),
        1,
    )
    .unwrap();
    let mut display = session.display().clone();
    let good: SessionDisplayStateV6 = display.session_state_v6_checked().unwrap();
    assert_eq!(good.check_episode_1_or_2(), Ok(()));
    let mut bad = good.clone();
    bad.pause.level_paused = 1 << 40;
    let refused = SessionRestoreError::Display(DisplayRestoreError::Inconsistent("level tic"));
    assert_eq!(bad.check_episode_1_or_2(), Err(refused.clone()));
    assert_eq!(display.restore_session_v6(bad, None), Err(refused));
    assert_eq!(display.session_state_v6_checked().unwrap(), good);
}
