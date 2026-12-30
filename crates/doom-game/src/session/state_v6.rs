//! `DSES` version 6: the saved state of an episode session in which a bite on a shadowed player
//! body is played ([`super::finale_melt::Configuration::EpisodeSessionBiteOnShadowedBody`]).
//!
//! **Versions 1 to 5 keep their bytes and rules** ([`super::state`] to [`super::state_v5`]):
//! their readers refuse version 6 (`Version(6)`), this reader refuses them, and each configuration
//! saves only its own version ([`DsesError::Configuration`] for another). Version 6 is version 5's
//! layout and rules ([`super::state_v5`]) with these differences and nothing else:
//!
//! | Field | Version 5 | Version 6 |
//! | --- | --- | --- |
//! | version | u16 = 5 at 4 | u16 = 6 at 4 |
//! | level | `DSIM` 48 (`Diagnostic::decode_episode2_v3`) | `DSIM` 49 (`Diagnostic::decode_episode2_v4`) |
//! | episode | 2 | 1 or 2, the display's `DDSP` 6 episode byte likewise (`SessionDisplayStateV6::decode_episode_1_or_2`) |
//!
//! An Episode 1 state follows Episode 1's tables: its finale text `E1TEXT` (f_finale.c:117-120,
//! 241), its `wminfo` (g_game.c:978-984, 1084-1119) and its ten intermission animations
//! (`NUMANIMS[0]`, wi_stuff.c:263-268), so the rule that the tenth slot stays fresh is Episode 2's
//! only. A restore of an Episode 1 state needs data of [`super::SessionData::load_episode_1_or_2`].
//!
//! `DSIM` 49 is `DSIM` 48 field for field; its version word, `profile` and `context.schema` are
//! the only values that differ, so for the same session the two encodings differ in those values
//! and in the version word here.
use super::Session;
use super::SessionData;
use super::state::DsesError;
use super::state_v2::{Layout, SessionStateV2, V4Fields};
use doom_sim::Simulation;
use std::sync::Arc;

/// The version written and read here.
pub const VERSION: u16 = 6;

/// A decoded `DSES` version 6 state: version 5's fields, its `level` a DSIM49 capture.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionStateV6 {
    /// Version 2's fields ([`SessionStateV2`], its `level` a DSIM49 capture).
    pub base: SessionStateV2,
    /// The parameters, `paused` and the embedded pause fields.
    pub v4: V4Fields,
    /// `gameepisode`.
    pub episode: u8,
}

impl SessionStateV6 {
    fn layout(&self) -> Layout {
        Layout::V6 {
            episode: self.episode,
        }
    }

    /// The encoding (module documentation).
    pub fn encode(&self) -> Vec<u8> {
        self.base.encode_with(self.layout(), Some(self.v4))
    }

    /// Reads a version 6 state and checks it alone ([`Self::check`]), with version 2's bounds.
    /// Never panics.
    pub fn decode(bytes: &[u8]) -> Result<Self, DsesError> {
        let (base, v4, layout) = SessionStateV2::decode_layout(bytes, Layout::V6 { episode: 0 })?;
        let v4 = v4.ok_or(DsesError::Inconsistent("version 4 fields"))?;
        Ok(Self {
            base,
            v4,
            episode: layout.episode(),
        })
    }

    /// Version 5's rules with the level read as DSIM49 (module documentation).
    pub fn check(&self) -> Result<(), DsesError> {
        self.base.check_with(self.layout(), Some(self.v4))
    }
}

impl Session {
    /// The saved state (`DSES` version 6) between two calls of a session of
    /// [`super::finale_melt::Configuration::EpisodeSessionBiteOnShadowedBody`]: as
    /// [`Session::save_v5`] in its own configuration.
    pub fn save_v6(&self) -> Result<SessionStateV6, DsesError> {
        if self.data.planted_sky() {
            return Err(DsesError::NotSaveable);
        }
        let episode = self.data.episode();
        let (base, pause) = self.save_parts(Layout::V6 { episode })?;
        let (display, sound) = pause.ok_or(DsesError::NotSaveable)?;
        Ok(SessionStateV6 {
            base,
            v4: V4Fields {
                parameters: self.parameters,
                paused: self.paused,
                display,
                sound,
            },
            episode,
        })
    }

    /// A session of [`super::finale_melt::Configuration::EpisodeSessionBiteOnShadowedBody`]
    /// rebuilt from `state` over `data` and `level` (whose capture must be the embedded DSIM49
    /// one): [`Session::restore_v5`]'s checks under version 6's rules. On an error nothing is
    /// built.
    pub fn restore_v6(
        data: Arc<SessionData>,
        state: &SessionStateV6,
        level: Simulation,
    ) -> Result<Self, DsesError> {
        if data.planted_sky() {
            return Err(DsesError::PlantedData);
        }
        let layout = state.layout();
        Self::restore_with(data, &state.base, level, layout, Some(state.v4))
    }
}
