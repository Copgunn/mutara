//! The session demo across levels (ruling U7; M6a note §1.10, §4.7): one version-110 demo per
//! session, its header written once with the start map and the skill, then one command for every
//! session tic in every game state, intermission tics included (`G_Ticker` reads or writes a
//! command for every player before the game-state switch, g_game.c:656-670; there is no per-level
//! header or marker). The recording is the app's existing [`crate::app::Recorder`] unchanged:
//! started with the session's start map and skill it writes exactly that file, and the only
//! `BT_SPECIAL` byte it records is the pause command 0x81 (M6b ruling N5). This module adds the reading side
//! ([`EpisodeDemo::parse_episode_1_or_2`], which takes the header's map as the start and does not stop at a level
//! boundary; the single-level `DemoCommands::parse` and its files are unchanged), the replay
//! ([`replay_finale_and_melt`], the same session layer to the demo's end or a refusal), and the
//! game mode's place on the file (ruling U4).
//!
//! **Where the game mode is recorded.** The demo header has no room for it (version, skill,
//! episode, map, four option bytes, the console player and `playeringame`, g_game.c:1555-1566).
//! It is recorded twice: as a declared field of the saved session (`DSES`) and as a token in
//! the session demo's file name, [`session_mode_name`]
//! (`E1M<map>-skill<n>-<retail|registered>-<yyyymmdd-hhmmss>.lmp`), next to the unchanged
//! single-level [`crate::app::session_name`].
use super::finale_melt::{FinaleMeltTicReport, MeltStepReport};
use super::{Refusal, Session, SessionMode};
use crate::app::Timestamp;
use doom_render::Frame;
use doom_sim::demo::{
    DEMO_MAP_INDEX, DemoError, EPISODE1_DEMO_MAPS, parse_demo_episode, parse_demo_episode1_v4,
    write_demo_episode, write_demo_episode1_v4,
};
use doom_sim::{GameParameters, TicCommand};

/// A parsed session demo.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SessionDemo {
    /// The start map (the header's map byte, g_game.c:1592).
    pub map: u8,
    /// The skill byte (g_game.c:1590).
    pub skill: u8,
    /// One command per session tic, in order.
    pub commands: Vec<TicCommand>,
}

impl SessionDemo {
    /// Reads an Episode 1 session demo (doom-sim's `parse_demo_episode1_v4`, M6b
    /// rulings N1 and N5): the header's map is the start, any skill byte, played as at most 4
    /// (g_game.c:1379-1380), and the `respawnparm` and `fastparm` bytes, returned beside the demo.
    pub fn parse_v4(bytes: &[u8]) -> Result<(Self, GameParameters), DemoError> {
        let map = *bytes.get(DEMO_MAP_INDEX).ok_or(DemoError::Truncated)?;
        let map = if EPISODE1_DEMO_MAPS.contains(&map) {
            map
        } else {
            1
        };
        let (h, demo) = parse_demo_episode1_v4(bytes, map)?;
        let demo = Self {
            map: h.map,
            skill: h.skill,
            commands: demo.commands,
        };
        Ok((demo, h.parameters))
    }

    /// The demo's bytes, written by doom-sim's `write_demo_episode1_v4`: skills
    /// 0 to 4, the two parameter bytes, and every `BT_SPECIAL` byte but the save command.
    pub fn bytes_v4(&self, parameters: GameParameters) -> Result<Vec<u8>, DemoError> {
        write_demo_episode1_v4(self.map, self.skill, parameters, &self.commands)
    }
}

/// The file name of a session demo (ruling U4, module documentation):
/// `E1M<map>-skill<n>-<retail|registered>-<yyyymmdd-hhmmss>.lmp`.
pub fn session_mode_name(map: u8, skill: u8, mode: SessionMode, t: Timestamp) -> String {
    format!(
        "E1M{map}-skill{skill}-{}-{:04}{:02}{:02}-{:02}{:02}{:02}.lmp",
        mode.word(),
        t.year,
        t.month,
        t.day,
        t.hour,
        t.minute,
        t.second
    )
}

/// A session demo of the episode session ([`Session::new_episode_bite_on_shadowed_body`]): the
/// game `G_DoPlayDemo` starts from its header in a game mode, after `G_InitNew`'s clamps
/// (g_game.c:1379-1412).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EpisodeDemo {
    /// `gameepisode` after the clamp.
    pub episode: u8,
    /// The start map after the clamp.
    pub map: u8,
    /// The skill played (a byte above 4 is 4).
    pub skill: u8,
    /// `respawnparm` and `fastparm`.
    pub parameters: GameParameters,
    /// One command per session tic, in order.
    pub commands: Vec<TicCommand>,
}

/// Why [`EpisodeDemo::parse_episode_1_or_2`] refused a demo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeDemoError {
    /// doom-sim's reader refused the bytes.
    Demo(DemoError),
    /// The clamped episode is one the episode session does not play (it plays Episodes 1 and 2):
    /// the original plays it, the port refuses instead.
    Episode(u8),
}

impl EpisodeDemo {
    /// Reads a demo of any episode (doom-sim's `parse_demo_episode`) and starts it as
    /// `G_DoPlayDemo` does in `mode`: after `G_InitNew`'s clamps
    /// (g_game.c:1379-1412: a skill above 4 is 4, an episode byte 0 is episode 1, above 3 in
    /// registered 3 and above 4 in retail 4, a map byte 0 is map 1 and above 9 map 9), an episode
    /// other than 1 or 2 is refused ([`EpisodeDemoError::Episode`]).
    pub fn parse_episode_1_or_2(bytes: &[u8], mode: SessionMode) -> Result<Self, EpisodeDemoError> {
        let (h, demo) = parse_demo_episode(bytes).map_err(EpisodeDemoError::Demo)?;
        let mode = match mode {
            SessionMode::Registered => doom_sim::GameMode::Registered,
            SessionMode::Retail => doom_sim::GameMode::Retail,
        };
        let start = h.start(mode);
        if !matches!(start.episode, 1 | 2) {
            return Err(EpisodeDemoError::Episode(start.episode));
        }
        Ok(Self {
            episode: start.episode,
            map: start.map,
            skill: start.skill,
            parameters: h.parameters,
            commands: demo.commands,
        })
    }

    /// The demo's bytes, written by doom-sim's `write_demo_episode` (the recorder's writer).
    pub fn bytes(&self) -> Result<Vec<u8>, DemoError> {
        write_demo_episode(
            self.episode,
            self.map,
            self.skill,
            self.parameters,
            &self.commands,
        )
    }
}

/// The file name of an episode session's demo: [`session_mode_name`]'s with the episode,
/// `E<episode>M<map>-skill<n>-<retail|registered>-<yyyymmdd-hhmmss>.lmp`.
pub fn episode_session_name(
    episode: u8,
    map: u8,
    skill: u8,
    mode: SessionMode,
    t: Timestamp,
) -> String {
    let name = session_mode_name(map, skill, mode, t);
    format!("E{episode}{}", &name[2..])
}

/// Replays `commands` through `session` (a fresh one of the demo's start map
/// and skill, [`Session::new_episode_bite_on_shadowed_body`]): one command per session tic in every game state,
/// the finale's included (g_game.c:656-670), and after each tic every step of the melt its
/// display started, which reads no command (the melt loop runs no `G_Ticker`, d_main.c:329-344;
/// M6a note §1.16.5). Each committed tic goes to `on_tic` and each melt step, with its picture,
/// to `on_melt_step`. Ends at the demo's end (`None`) or the first refusal.
pub fn replay_finale_and_melt(
    session: &mut Session,
    commands: &[TicCommand],
    mut on_tic: impl FnMut(&Session, &FinaleMeltTicReport),
    mut on_melt_step: impl FnMut(&Session, &MeltStepReport, &Frame),
) -> Option<Refusal> {
    let mut picture = Frame::new();
    for &cmd in commands {
        match session.tic_finale_and_melt(cmd) {
            Ok(r) => on_tic(session, &r),
            Err(e) => return Some(e),
        }
        while session.melt_in_progress() {
            match session.melt_step(&mut picture) {
                Ok(m) => on_melt_step(session, &m, &picture),
                Err(e) => return Some(e),
            }
        }
    }
    None
}
