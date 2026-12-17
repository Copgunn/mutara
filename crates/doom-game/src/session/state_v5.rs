//! `DSES` version 5: the saved state of an episode session
//! ([`super::finale_melt::Configuration::EpisodeSession`]).
//!
//! **Versions 1 to 4 keep their bytes and rules** ([`super::state`] to [`super::state_v4`]):
//! their readers refuse version 5 (`Version(5)`), this reader refuses them, and each configuration
//! saves only its own version ([`DsesError::Configuration`] for another). Version 5 is version 4's
//! layout ([`super::state_v4`]) with these differences and nothing else (offsets from the start,
//! little endian):
//!
//! | Field | Version 4 | Version 5 |
//! | --- | --- | --- |
//! | version | u16 = 4 at 4 | u16 = 5 at 4 |
//! | episode | absent | u8 at 14: `gameepisode`, 2; every later field 1 byte later |
//! | level | `DSIM` 45 | `DSIM` 48 (`Diagnostic::decode_episode2_v3`) |
//! | display | u8 kind = 5, `DDSP` 5 | u8 kind = 6, then u32 length and `DDSP` 6 (an episode display's state) |
//!
//! Rules (besides version 4's): the episode is 2 and equals the level capture's `level.episode`
//! and the display's; in the intermission `wminfo.epsd` is the episode less one, `next` and
//! `partime` are the episode's (g_game.c:1065, 1084-1119), and the nine animations are exactly
//! those of the episode's `ANIM_LEVEL` table after the last `WI_initAnimatedBack`
//! (wi_stuff.c:240-251, 506-575; `Intermission::reachable`), whose `bcnt` is 0 in the tally, at
//! least 2 in "you are here" and, in the last ten tics, at least 2 and 1 to 140 tics before their
//! first (wi_stuff.c:730-769, 1335-1345, 1413-1422); the tenth animation slot is as a fresh
//! process has it in every state, a level's and the finale's too (`NUMANIMS[1]` is 9,
//! wi_stuff.c:263-268); `NoState` has `snl_pointeron` set (wi_stuff.c:812-816) and, at `cnt` 10,
//! `acceleratestage` 0 (730-735), and `sp_state` 1 has `cnt_pause` = 35 - `bcnt` (1325,
//! 1425-1431); in a level or the finale after an intermission, its leftover `wminfo` and statics
//! pass the intermission's rules for a map whose either exit leads to the current one, finished
//! (`state` -1, `cnt` 0) and drawn (`snl_pointeron` set); in the finale `finalecount` and the
//! tic of stage 1 follow the episode's text (466 * 3 + 250 = 1648 for Episode 2,
//! f_finale.c:122-124, 241). A restore also needs session data of the episode
//! ([`super::SessionData::load_episode`]) without a planted sky.
use super::Session;
use super::SessionData;
use super::state::DsesError;
use super::state_v2::{Layout, SessionStateV2, V4Fields};
use doom_sim::Simulation;
use std::sync::Arc;

/// The version written and read here.
pub const VERSION: u16 = 5;
/// The display slot kind of `DDSP` version 6.
pub const DISPLAY_DDSP6: u8 = 6;

/// A decoded `DSES` version 5 state: version 4's fields and the episode.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionStateV5 {
    /// Version 2's fields ([`SessionStateV2`], its `level` a DSIM48 capture).
    pub base: SessionStateV2,
    /// The parameters, `paused` and the embedded pause fields.
    pub v4: V4Fields,
    /// `gameepisode`.
    pub episode: u8,
}

impl SessionStateV5 {
    /// The encoding (module documentation).
    pub fn encode(&self) -> Vec<u8> {
        let layout = Layout::V5 {
            episode: self.episode,
        };
        self.base.encode_with(layout, Some(self.v4))
    }

    /// Reads a version 5 state and checks it alone ([`Self::check`]), with version 2's bounds.
    /// Never panics.
    pub fn decode(bytes: &[u8]) -> Result<Self, DsesError> {
        let (base, v4, layout) = SessionStateV2::decode_layout(bytes, Layout::V5 { episode: 0 })?;
        let v4 = v4.ok_or(DsesError::Inconsistent("version 4 fields"))?;
        Ok(Self {
            base,
            v4,
            episode: layout.episode(),
        })
    }

    /// Version 4's rules with the level read as DSIM48 and version 5's (module documentation).
    pub fn check(&self) -> Result<(), DsesError> {
        let layout = Layout::V5 {
            episode: self.episode,
        };
        self.base.check_with(layout, Some(self.v4))
    }
}

impl Session {
    /// The saved state (`DSES` version 5) between two calls of an episode session, in a melt and
    /// a pause too. Refused: in another configuration ([`DsesError::Configuration`]), and after a
    /// rule-2 refusal or with a planted fault, a planted sky of its data included
    /// ([`DsesError::NotSaveable`]).
    pub fn save_v5(&self) -> Result<SessionStateV5, DsesError> {
        if self.data.planted_sky() {
            return Err(DsesError::NotSaveable);
        }
        let episode = self.data.episode();
        let (base, pause) = self.save_parts(Layout::V5 { episode })?;
        let (display, sound) = pause.ok_or(DsesError::NotSaveable)?;
        Ok(SessionStateV5 {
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

    /// An episode session rebuilt from `state` over `data` (of the state's episode) and `level`
    /// (the level's simulation at the state's tic, whose capture must be the embedded one):
    /// [`Session::restore_v4`]'s checks under version 5's rules; data with a planted sky is
    /// refused ([`DsesError::PlantedData`]). On an error nothing is built.
    pub fn restore_v5(
        data: Arc<SessionData>,
        state: &SessionStateV5,
        level: Simulation,
    ) -> Result<Self, DsesError> {
        if data.planted_sky() {
            return Err(DsesError::PlantedData);
        }
        let layout = Layout::V5 {
            episode: state.episode,
        };
        Self::restore_with(data, &state.base, level, layout, Some(state.v4))
    }
}
