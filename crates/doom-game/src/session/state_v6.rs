//! `DSES` version 6: the saved state of an episode session
//! ([`super::finale_melt::Configuration::EpisodeSessionBiteOnShadowedBody`]).
//!
//! The only version written and read: any other is refused (`Version(n)`). Its layout is
//! [`super::state_v2`]'s table with these fields (offsets from the start, little endian):
//!
//! | Field | Version 6 |
//! | --- | --- |
//! | version | u16 = 6 at 4 |
//! | skill | u8 at 9: 0..=4 |
//! | `respawnparm`, `fastparm`, `paused` | 3 x u8 (0 or 1) at 11, 12, 13 |
//! | episode | u8 at 14: `gameepisode`, 1 or 2 |
//! | level | `DSIM` 49 (`Diagnostic::decode_episode2_v4`) |
//! | display | u8 kind = 6, then u32 length and `DDSP` 6 (an episode display's state, `SessionDisplayStateV6::decode_episode_1_or_2`) |
//! | sound | u8 kind = 4, then u32 length and `DSND` 4 (a pause session's state) |
//!
//! The two kind bytes are the slots of the embedded formats; any other kind is
//! [`DsesError::DisplayKind`] or [`DsesError::SoundKind`]. [`SessionStateV2`] holds the embedded
//! states' `DDSP` 4 and `DSND` 3 parts, [`V4Fields`] the parameters and the pause fields.
//!
//! Rules of the parameters and the pause: the parameters equal the level's `actors.parameters`;
//! the level's paused tics, `level.gametic_lead` - `level.start.gametic`, are session tics the
//! simulation did not run, so the capture's tic plus them equals the session tics of the level and
//! they equal the sound's paused tics (and in a level the display's); a paused level has
//! `gameaction` 0 and at least one paused tic; `paused` equals the display's and the sound's
//! `mus_paused`.
//!
//! Rules of the episode: it is 1 or 2 and equals the level capture's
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
/// The sound slot kind of `DSND` version 4.
pub const SOUND_DSND4: u8 = 4;

/// A decoded `DSES` version 6 state, its `level` a DSIM49 capture.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionStateV6 {
    /// The shared fields ([`SessionStateV2`]).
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
        self.base.encode_with(self.layout(), self.v4)
    }

    /// Reads a version 6 state and checks it alone ([`Self::check`]): every length bounded before
    /// anything is allocated, every field in its domain. Never panics.
    pub fn decode(bytes: &[u8]) -> Result<Self, DsesError> {
        let (base, v4, layout) = SessionStateV2::decode_layout(bytes, Layout::V6 { episode: 0 })?;
        Ok(Self {
            base,
            v4,
            episode: layout.episode(),
        })
    }

    /// The rules a state keeps without its session data (module documentation).
    pub fn check(&self) -> Result<(), DsesError> {
        self.base.check_with(self.layout(), self.v4)
    }
}

impl Session {
    /// The saved state (`DSES` version 6) between two calls of an episode session, in a melt and
    /// a pause too. Refused after a
    /// rule-2 refusal or with a planted fault ([`DsesError::NotSaveable`]).
    pub fn save_v6(&self) -> Result<SessionStateV6, DsesError> {
        let episode = self.data.episode();
        let (base, (display, sound)) = self.save_parts()?;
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
    /// (the level's simulation at the state's tic, whose capture must be the embedded DSIM49 one).
    /// On an error nothing is built.
    pub fn restore_v6(
        data: Arc<SessionData>,
        state: &SessionStateV6,
        level: Simulation,
    ) -> Result<Self, DsesError> {
        let layout = state.layout();
        Self::restore_with(data, &state.base, level, layout, state.v4)
    }
}
