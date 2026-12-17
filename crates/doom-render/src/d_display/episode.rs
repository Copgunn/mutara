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
//! 2. The HUD's stored message is read from [`crate::hu_stuff::ALL_MESSAGES_EPISODE2`]. Rules:
//! version 5's. Versions 1 to 5 keep their bytes and readers; each refuses version 6, and this
//! reader refuses them.
use super::SessionRestoreError;
use super::finale_melt::{SessionDisplayStateV4, SessionStateRefusal};
use super::pause::{PauseFields, SessionDisplayStateV5, VERSION_PAUSE};
use crate::d_display::{Display, DisplayConfig, DisplayRestoreError, MAGIC};
use crate::{GameMode, Level, ResourceError, Resources, StateDecodeError};
use doom_sim::Simulation;
use std::sync::Arc;

/// `DDSP` version 6: the session display state of an episode display.
pub const VERSION_EPISODES: u32 = 6;
/// The episode an episode display admits.
pub const DISPLAY_EPISODE: u8 = 2;
/// Where the episode byte is.
const AT: usize = 17;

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

    /// The episode of a session display (None for a display that is not one).
    pub fn session_episode(&self) -> Option<u8> {
        self.session.as_deref().map(|s| s.episode)
    }

    /// The saveable state of an episode display (`DDSP` version 6), with the reason for a
    /// refusal named.
    pub fn session_state_v6_checked(&self) -> Result<SessionDisplayStateV6, SessionStateRefusal> {
        let episode = self
            .session_episode()
            .ok_or(SessionStateRefusal::NotSession)?;
        if episode == 1 {
            return Err(SessionStateRefusal::NotEpisodeDisplay);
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
        state.check()?;
        self.restore_v4_with(state.display, level, Some(state.pause))
    }
}

impl SessionDisplayStateV6 {
    /// The checks that need no simulation: the episode, then version 5's.
    pub fn check(&self) -> Result<(), SessionRestoreError> {
        if self.episode != DISPLAY_EPISODE {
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
        if bytes.get(..4).ok_or(StateDecodeError::Truncated)? != MAGIC {
            return Err(StateDecodeError::Magic);
        }
        let version = bytes.get(4..8).ok_or(StateDecodeError::Truncated)?;
        let version = u32::from_le_bytes(version.try_into().expect("4 bytes"));
        if version != VERSION_EPISODES {
            return Err(StateDecodeError::Version(version));
        }
        let episode = *bytes.get(AT).ok_or(StateDecodeError::Truncated)?;
        if episode != DISPLAY_EPISODE {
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
