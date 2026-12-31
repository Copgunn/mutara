//! `DSES` version 6: the saved state of an episode session
//! ([`super::finale_melt::Configuration::EpisodeSessionBiteOnShadowedBody`]).
//!
//! **Versions 1 to 4 keep their bytes and rules** ([`super::state`] to [`super::state_v4`]):
//! their readers refuse version 6 (`Version(6)`), this reader refuses them and version 5, and each
//! configuration saves only its own version ([`DsesError::Configuration`] for another). Version 6
//! is version 4's layout ([`super::state_v4`]) with these differences and nothing else (offsets
//! from the start, little endian):
//!
//! | Field | Version 4 | Version 6 |
//! | --- | --- | --- |
//! | version | u16 = 4 at 4 | u16 = 6 at 4 |
//! | episode | absent | u8 at 14: `gameepisode`, 1 or 2; every later field 1 byte later |
//! | level | `DSIM` 45 | `DSIM` 49 (`Diagnostic::decode_episode2_v4`) |
//! | display | u8 kind = 5, `DDSP` 5 | u8 kind = 6, then u32 length and `DDSP` 6 (an episode display's state, `SessionDisplayStateV6::decode_episode_1_or_2`) |
//!
//! Rules (besides version 4's): the episode is 1 or 2 and equals the level capture's
//! `level.episode` and the display's; in the intermission `wminfo.epsd` is the episode less one,
//! `next` and `partime` are the episode's (g_game.c:978-984, 1065, 1084-1119), and the animations
//! (ten in Episode 1, nine in Episode 2, `NUMANIMS`, wi_stuff.c:263-268) are exactly those of the
//! episode's table after the last `WI_initAnimatedBack` (wi_stuff.c:506-575;
//! `Intermission::reachable`). Episode 2's are all `ANIM_LEVEL` (wi_stuff.c:240-251): their `bcnt`
//! is 0 in the tally, at least 2 in "you are here" and, in the last ten tics, at least 2 and 1 to
//! 140 tics before their first (wi_stuff.c:730-769, 1335-1345, 1413-1422), and the tenth animation
//! slot is as a fresh process has it in every state, a level's and the finale's too; `NoState` has
//! `snl_pointeron` set (wi_stuff.c:812-816) and, at `cnt` 10, `acceleratestage` 0 (730-735), and
//! `sp_state` 1 has `cnt_pause` = 35 - `bcnt` (1325, 1425-1431); in a level or the finale after an
//! intermission, its leftover `wminfo` and statics pass the intermission's rules for a map whose
//! either exit leads to the current one, finished (`state` -1, `cnt` 0) and drawn (`snl_pointeron`
//! set); in the finale `finalecount` and the tic of stage 1 follow the episode's text (`E1TEXT`,
//! f_finale.c:117-120; 466 * 3 + 250 = 1648 for Episode 2, f_finale.c:122-124, 241). A restore also
//! needs session data of the episode ([`super::SessionData::load_episode_1_or_2`]).
use super::Session;
use super::SessionData;
use super::state::DsesError;
use super::state_v2::{Layout, SessionStateV2, V4Fields};
use doom_sim::Simulation;
use std::sync::Arc;

/// The version written and read here.
pub const VERSION: u16 = 6;
/// The display slot kind of `DDSP` version 6.
pub const DISPLAY_DDSP6: u8 = 6;

/// A decoded `DSES` version 6 state: version 4's fields and the episode, its `level` a DSIM49 capture.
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

    /// Version 4's rules with the level read as DSIM49 and version 6's (module documentation).
    pub fn check(&self) -> Result<(), DsesError> {
        self.base.check_with(self.layout(), Some(self.v4))
    }
}

impl Session {
    /// The saved state (`DSES` version 6) between two calls of an episode session, in a melt and
    /// a pause too. Refused: in another configuration ([`DsesError::Configuration`]), and after a
    /// rule-2 refusal or with a planted fault ([`DsesError::NotSaveable`]).
    pub fn save_v6(&self) -> Result<SessionStateV6, DsesError> {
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

    /// An episode session rebuilt from `state` over `data` (of the state's episode) and `level`
    /// (the level's simulation at the state's tic, whose capture must be the embedded DSIM49 one):
    /// [`Session::restore_v4`]'s checks under version 6's rules. On an error nothing is built.
    pub fn restore_v6(
        data: Arc<SessionData>,
        state: &SessionStateV6,
        level: Simulation,
    ) -> Result<Self, DsesError> {
        let layout = state.layout();
        Self::restore_with(data, &state.base, level, layout, Some(state.v4))
    }
}
