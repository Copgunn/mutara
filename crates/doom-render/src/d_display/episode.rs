//! The display of an episode session, saved as `DDSP` version 6 ([`SessionDisplayStateV6`]).
//!
//! An episode display ([`Display::new_session_pause_episode`]) is a pause display
//! ([`super::pause`]) of an episode other than 1: its intermission graphics are those of
//! `wbs->epsd`, `gameepisode - 1` (g_game.c:1065; wi_stuff.c:1548-1620), on a restore too, and
//! its HUD may hold the eight Episode 2 pickup messages (p_inter.c:447, 455, 463, 491, 498, 568,
//! 574, 633), which `DDSP` version 5's reader refuses.
//!
//! **`DDSP` version 6** is version 5's layout ([`SessionDisplayStateV5::encode`]) with the version
//! 6 and one byte inserted at offset 17, after version 5's fields: u8 the episode, which must be
//! 2, or 1 or 2 for an episode display that admits Episode 1
//! ([`Display::new_session_pause_episode_1_or_2`], read by
//! [`SessionDisplayStateV6::decode_episode_1_or_2`]). The HUD's stored message is read from [`crate::hu_stuff::ALL_MESSAGES_EPISODE2`]. Rules:
//! version 5's. Versions 1 to 5 keep their bytes and readers; each refuses version 6, and this
//! reader refuses them.
use super::SessionRestoreError;
use super::finale_melt::{SessionDisplayStateV4, SessionStateRefusal};
use super::pause::{PauseFields, SessionDisplayStateV5, VERSION_PAUSE};
use crate::d_display::{Display, DisplayConfig, DisplayRestoreError, MAGIC};
use crate::f_finale::{FinaleScreens, episode_screens};
use crate::wi_stuff::WiFault;
use crate::{GameMode, Level, ResourceError, Resources, SessionConfig, StateDecodeError};
use doom_sim::Simulation;
use std::sync::Arc;

/// `DDSP` version 6: the session display state of an episode display.
pub const VERSION_EPISODES: u32 = 6;
/// The episode an episode display admits.
pub const DISPLAY_EPISODE: u8 = 2;
/// The episodes an episode display made by [`Display::new_session_pause_episode_1_or_2`] admits.
pub const DISPLAY_EPISODES_1_OR_2: [u8; 2] = [1, 2];
/// Where the episode byte is.
const AT: usize = 17;

/// A fault planted by the evidence self-tests in an episode display (the altered genuine engines
/// of `tools/reference/m7a_session_goldens.py`). Never set by the app; a display holding one
/// cannot be saved.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeFault {
    /// The finale shows these instead of its episode's (`e1text`, `e2flat`, `victory2`,
    /// `victoryr`).
    Finale(FinaleScreens),
    /// The intermission graphics are loaded with this fault (`mondo`, `lnodes`).
    Intermission(WiFault),
}

/// The saved state of an episode display, `DDSP` version 6 (module documentation).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionDisplayStateV6 {
    /// Everything version 4 holds.
    pub display: SessionDisplayStateV4,
    /// The fields version 5 adds.
    pub pause: PauseFields,
    /// `gameepisode`.
    pub episode: u8,
}

impl Display {
    /// A pause display of game mode `mode` for episode `episode` (module documentation); an
    /// episode other than [`DISPLAY_EPISODE`] is refused as [`ResourceError::SkyEpisode`].
    pub fn new_session_pause_episode(
        res: Arc<Resources>,
        level: Arc<Level>,
        cfg: DisplayConfig,
        mode: GameMode,
        episode: u8,
    ) -> Result<Self, ResourceError> {
        if episode != DISPLAY_EPISODE {
            return Err(ResourceError::SkyEpisode(episode));
        }
        let mut d = Self::new_session_pause(res, level, cfg, mode)?;
        if let Some(s) = d.session.as_deref_mut() {
            s.episode = episode;
        }
        Ok(d)
    }

    /// [`Self::new_session_pause_episode`] for episode 1 or 2 ([`DISPLAY_EPISODES_1_OR_2`]; another
    /// is refused as [`ResourceError::SkyEpisode`]): an episode display in every respect, Episode
    /// 1's included, which saves `DDSP` version 6 with its episode and restores only a version 6
    /// state of it. Episode 1's intermission graphics are `wbs->epsd` 0's (wi_stuff.c:1548-1620)
    /// and its finale `E1TEXT` on `FLOOR4_8` (f_finale.c:117-120).
    pub fn new_session_pause_episode_1_or_2(
        res: Arc<Resources>,
        level: Arc<Level>,
        cfg: DisplayConfig,
        mode: GameMode,
        episode: u8,
    ) -> Result<Self, ResourceError> {
        if !DISPLAY_EPISODES_1_OR_2.contains(&episode) {
            return Err(ResourceError::SkyEpisode(episode));
        }
        let mut d = Self::new_session_pause(res, level, cfg, mode)?;
        if let Some(s) = d.session.as_deref_mut() {
            (s.episode, s.episode_1_or_2) = (episode, true);
        }
        Ok(d)
    }

    /// The episode of a session display (None for a display that is not one).
    pub fn session_episode(&self) -> Option<u8> {
        self.session.as_deref().map(|s| s.episode)
    }

    /// What the finale of a finale-and-melt session display shows (`F_StartFinale`'s
    /// `finaleflat` and `finaletext` and `F_Drawer`'s art screen, f_finale.c:117-125, 712-725):
    /// its episode's in its game mode ([`episode_screens`]), or a planted fault's. None for another
    /// display.
    pub fn finale_screens(&self) -> Option<FinaleScreens> {
        let s = self.session.as_deref()?;
        let SessionConfig::FinaleAndMelt { mode } = s.config else {
            return None;
        };
        match s.episode_fault {
            Some(EpisodeFault::Finale(f)) => Some(f),
            _ => episode_screens(mode, s.episode),
        }
    }

    /// The planted intermission fault, if any.
    pub(crate) fn wi_fault(&self) -> Option<WiFault> {
        match self.session.as_deref()?.episode_fault {
            Some(EpisodeFault::Intermission(f)) => Some(f),
            _ => None,
        }
    }

    /// Plants a fault ([`EpisodeFault`]); ignored by a display that is not an episode display.
    #[doc(hidden)]
    pub fn plant_episode_fault(&mut self, fault: EpisodeFault) {
        if let Some(s) = self.session.as_deref_mut().filter(|s| s.episode_display()) {
            s.episode_fault = Some(fault);
        }
    }

    /// The saveable state of an episode display (`DDSP` version 6), with the reason for a
    /// refusal named.
    pub fn session_state_v6_checked(&self) -> Result<SessionDisplayStateV6, SessionStateRefusal> {
        let s = self
            .session
            .as_deref()
            .ok_or(SessionStateRefusal::NotSession)?;
        let episode = s.episode;
        if !s.episode_display() {
            return Err(SessionStateRefusal::NotEpisodeDisplay);
        }
        if self
            .session
            .as_deref()
            .is_some_and(|s| s.episode_fault.is_some())
        {
            return Err(SessionStateRefusal::PlantedFault);
        }
        let v5 = self.pause_state()?;
        Ok(SessionDisplayStateV6 {
            display: v5.display,
            pause: v5.pause,
            episode,
        })
    }

    /// Restores a `DDSP` version 6 state after [`SessionDisplayStateV6::check`], as
    /// [`Self::restore_session_v5`] restores version 5. Refused with
    /// [`SessionRestoreError::WrongConfig`] unless the display is an episode display of the
    /// state's episode and game mode. On an error the display keeps its state.
    pub fn restore_session_v6(
        &mut self,
        state: SessionDisplayStateV6,
        level: Option<(Arc<Level>, &Simulation)>,
    ) -> Result<(), SessionRestoreError> {
        if self.pause_part().is_none() || self.session_episode() != Some(state.episode) {
            return Err(SessionRestoreError::WrongConfig);
        }
        if self.session.as_deref().is_some_and(|s| s.episode_1_or_2) {
            state.check_episode_1_or_2()?;
        } else {
            state.check()?;
        }
        self.restore_v4_with(state.display, level, Some(state.pause))
    }
}

impl SessionDisplayStateV6 {
    /// The checks that need no simulation: the episode, then version 5's.
    pub fn check(&self) -> Result<(), SessionRestoreError> {
        self.check_with(&[DISPLAY_EPISODE])
    }

    /// [`Self::check`] of a state of an episode display that admits Episode 1: the episode 1 or 2
    /// ([`DISPLAY_EPISODES_1_OR_2`]), then version 5's.
    pub fn check_episode_1_or_2(&self) -> Result<(), SessionRestoreError> {
        self.check_with(&DISPLAY_EPISODES_1_OR_2)
    }

    fn check_with(&self, episodes: &[u8]) -> Result<(), SessionRestoreError> {
        if !episodes.contains(&self.episode) {
            return Err(SessionRestoreError::Display(DisplayRestoreError::Value(
                "episode",
            )));
        }
        SessionDisplayStateV5::check_parts(&self.display, self.pause)
    }

    /// The `DDSP` version 6 encoding (module documentation).
    pub fn encode(&self) -> Vec<u8> {
        let mut o = SessionDisplayStateV5::encode_parts(&self.display, self.pause);
        o[4..8].copy_from_slice(&VERSION_EPISODES.to_le_bytes());
        o.insert(AT, self.episode);
        o
    }

    /// Decodes a `DDSP` version 6 encoding: the episode, then the rest with version 5's decoder
    /// and the Episode 2 message table. Every other version is refused as `Version`; the rules
    /// across fields are [`Self::check`]'s.
    pub fn decode(bytes: &[u8]) -> Result<Self, StateDecodeError> {
        Self::decode_with(bytes, &[DISPLAY_EPISODE])
    }

    /// [`Self::decode`] of a state of an episode display that admits Episode 1: the episode byte
    /// 1 or 2 ([`DISPLAY_EPISODES_1_OR_2`]).
    pub fn decode_episode_1_or_2(bytes: &[u8]) -> Result<Self, StateDecodeError> {
        Self::decode_with(bytes, &DISPLAY_EPISODES_1_OR_2)
    }

    fn decode_with(bytes: &[u8], episodes: &[u8]) -> Result<Self, StateDecodeError> {
        if bytes.get(..4).ok_or(StateDecodeError::Truncated)? != MAGIC {
            return Err(StateDecodeError::Magic);
        }
        let version = bytes.get(4..8).ok_or(StateDecodeError::Truncated)?;
        let version = u32::from_le_bytes(version.try_into().expect("4 bytes"));
        if version != VERSION_EPISODES {
            return Err(StateDecodeError::Version(version));
        }
        let episode = *bytes.get(AT).ok_or(StateDecodeError::Truncated)?;
        if !episodes.contains(&episode) {
            return Err(StateDecodeError::Invalid("episode"));
        }
        let mut v5 = bytes.to_vec();
        v5.remove(AT);
        v5[4..8].copy_from_slice(&VERSION_PAUSE.to_le_bytes());
        let s = SessionDisplayStateV5::decode_with(&v5, &crate::hu_stuff::ALL_MESSAGES_EPISODE2)?;
        Ok(Self {
            display: s.display,
            pause: s.pause,
            episode,
        })
    }
}
