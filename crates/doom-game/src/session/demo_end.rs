//! The end of a session demo. The `G_Ticker` that finds the demo's end marker first runs the
//! reborns and the pending game action (g_game.c:611-652), then reads the command, where
//! `G_CheckDemoStatus` ends the playback (g_game.c:656-667, 1493-1497, 1657-1661; `I_Quit` under
//! `-playdemo`, d_main.c:1135-1138). [`Session::end_demo`] runs that part of the tic; nothing
//! after it runs: no ticker, no sound update and no display.
use super::finale_melt::Configuration;
use super::{Completed, Refusal, Session, SessionWitness};
use doom_render::{GameState, LevelChange};
use doom_sim::{LevelExit, LevelStart, StartKind};
use doom_sound::logic::ChannelStop;

/// What the end of a demo ran.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DemoEndKind {
    /// Nothing was pending.
    Nothing,
    /// `G_DoCompleted` of a map other than 8 (g_game.c:1020-1140): `WI_Start`, no `WI_Ticker`.
    Completion,
    /// `G_DoCompleted` on map 8 and `F_StartFinale` (g_game.c:1033-1038, 639-641;
    /// f_finale.c:96-191), no `F_Ticker`.
    Victory,
    /// `G_DoWorldDone` (g_game.c:1172-1179): the next map loaded, none of its tics run.
    WorldDone {
        /// The map loaded.
        map: u8,
    },
    /// `G_DoReborn` (g_game.c:611-614, 924-931): the map reloaded, none of its tics run.
    Reborn,
}

/// What [`Session::end_demo`] did.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DemoEndReport {
    /// The session tic of the marker (`gametic`, which the tic does not advance).
    pub tic: u64,
    /// What ran.
    pub kind: DemoEndKind,
    /// `WI_Start`'s `M_Random` draws (`WI_initAnimatedBack`, wi_stuff.c:514-528).
    pub wi_draws: u16,
    /// For a load, the channels `S_Start` stopped (s_sound.c:209-211), in channel order.
    pub level_start: Vec<ChannelStop>,
}

impl Session {
    /// Runs the end of the demo (module documentation) in
    /// [`Configuration::EpisodeSessionBiteOnShadowedBody`] and ends the session: every later tic,
    /// melt step or save is refused ([`SessionWitness::Ended`],
    /// [`super::state::DsesError::NotSaveable`]). Refused with nothing
    /// changed in another configuration, after the session ended, during a melt, for a load
    /// whose `P_SetupLevel` starts a sound (a carried chainsaw's `sfx_sawup`, p_pspr.c:145-146),
    /// which is not followed ([`SessionWitness::DemoEndLoadSound`]), and wherever the pending
    /// action would be refused in a tic: a level that does not load, a missing music lump or
    /// intermission picture (where the genuine engine stops), a display or sound refusal, or the
    /// display's random index disagreeing with the level's ([`SessionWitness::RandomIndex`]).
    pub fn end_demo(&mut self) -> Result<DemoEndReport, Refusal> {
        let tic = self.gametic;
        let refuse = |witness| Refusal { tic, witness };
        if self.config != Configuration::EpisodeSessionBiteOnShadowedBody {
            return Err(refuse(SessionWitness::Configuration(self.config)));
        }
        if self.ended.is_some() {
            return Err(refuse(SessionWitness::Ended));
        }
        if self.display.melt_in_progress() {
            return Err(refuse(SessionWitness::MeltInProgress));
        }
        let mut report = DemoEndReport {
            tic,
            kind: DemoEndKind::Nothing,
            wi_draws: 0,
            level_start: Vec::new(),
        };
        if self.fault != Some(super::PlantedFault::DemoEndStops) {
            self.pending_action(&mut report).map_err(refuse)?;
        }
        self.ended = Some(refuse(SessionWitness::Ended));
        Ok(report)
    }

    /// The reborn, else the pending game action, committed only when it succeeds.
    fn pending_action(&mut self, report: &mut DemoEndReport) -> Result<(), SessionWitness> {
        let state = self.gamestate();
        if state == GameState::Level && self.level.reborn_requested() {
            // G_DoReborn's ga_loadlevel overwrites a same-tic ga_completed (g_game.c:929-931).
            let p_random = self.level.rng().indices()[0];
            let start = LevelStart::Reborn { p_random };
            report.level_start = self.load_at_end(self.map, start, LevelChange::Reborn, 0)?;
            report.kind = DemoEndKind::Reborn;
            return Ok(());
        }
        if state == GameState::Intermission && self.world_done {
            let (map, start, dvh) = self.world_done_start()?;
            report.level_start = self.load_at_end(map, start, LevelChange::WorldDone, dvh)?;
            report.kind = DemoEndKind::WorldDone { map };
            return Ok(());
        }
        let Some(exit) = (state == GameState::Level)
            .then(|| self.level.level_exit_request())
            .flatten()
        else {
            return Ok(());
        };
        if self.map == 8 && self.fault != Some(super::PlantedFault::VictoryAsIntermission) {
            let (carried, display, view) = self.start_finale()?;
            let mut sound = self.sound.clone();
            sound
                .demo_end(None)
                .map_err(|e| SessionWitness::Sound(e.into()))?;
            (self.display, self.sound, self.finale) = (display, sound, Some(view));
            self.secretexit = exit == LevelExit::Secret;
            self.carried = Some(carried);
            report.kind = DemoEndKind::Victory;
            return Ok(());
        }
        let mut c: Completed = self.do_completed(exit)?;
        // WI_Start's M_Random draws (wi_stuff.c:514-528), as a completion tic observes them.
        c.display
            .observe_non_level(c.pre)
            .map_err(SessionWitness::Display)?;
        let (expected, display) = (c.rng.indices()[1], c.display.random_index());
        if display != expected {
            return Err(SessionWitness::RandomIndex { expected, display });
        }
        (self.display, self.wi, self.wminfo) = (c.display, c.wi, c.wminfo);
        (self.secretexit, self.didsecret) = (c.secretexit, c.didsecret);
        self.carried = Some(c.carried);
        report.kind = DemoEndKind::Completion;
        report.wi_draws = c.pre;
        Ok(())
    }

    /// `G_DoLoadLevel` of `map` at the demo's end: the level loaded and `S_Start` run, no tic.
    fn load_at_end(
        &mut self,
        map: u8,
        start: LevelStart,
        change: LevelChange,
        deltaviewheight: i32,
    ) -> Result<Vec<ChannelStop>, SessionWitness> {
        let (sim, mut display) = self.load_level(map, start, change, deltaviewheight)?;
        // G_DoLoadLevel clears `paused` (g_game.c:494); S_Start clears `mus_paused` (s_sound.c:214).
        if display.pause_fields().is_some() {
            display.set_paused(false).map_err(SessionWitness::Display)?;
        }
        if !sim.load_sound_records().is_empty() {
            return Err(SessionWitness::DemoEndLoadSound);
        }
        let mut sound = self.sound.clone();
        let (stops, _) = sound
            .demo_end(Some(i32::from(map)))
            .map_err(|e| SessionWitness::Sound(e.into()))?;
        if let Some(e) = self.level.level_exit_request() {
            // `secretexit` is written only by an exit (g_game.c:1002-1018) and no load clears it.
            // After an intermission this is the value the completion already stored; for a reborn
            // that beat a same-tic exit it is the lost exit's.
            self.secretexit = e == LevelExit::Secret;
        }
        if start.kind() == StartKind::Reborn {
            // G_PlayerReborn's memset (g_game.c:815), also for a player dead at the exit
            // (g_game.c:477-480; p_mobj.c:659-660).
            self.didsecret = false;
        }
        (self.level, self.display, self.sound) = (sim, display, sound);
        self.map = map;
        self.carried = None;
        self.world_done = false;
        // G_DoLoadLevel clears `paused` (g_game.c:494).
        self.paused = false;
        Ok(stops)
    }
}
