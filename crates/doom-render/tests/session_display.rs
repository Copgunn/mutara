//! The session display (`Display::new_session`) and the single-player intermission drawer
//! (`doom_render::wi_stuff`) on the vanilla profile, against the genuine engine's goldens
//! (`tests/reference/m6a_frames` and `m6a_session`, written by the genuine runner only,
//! `tools/reference/m6a_goldens.py`). Every expected frame, palette row and random index is
//! read from them.
//!
//! - **The drawer alone**: every intermission frame at screenblocks 10 and 11, drawn from the
//!   state the genuine session rows record (an explicit fixture projection), against the genuine
//!   whole-frame digest. `snl_pointeron` follows the logic's rule and the drawer's own write
//!   (wi_stuff.c:749-768, 814) and is checked against the rows on every frame.
//! - **The `M_Random` index across level changes**: a session display driven through every tic of
//!   each item up to the finale. The draws made outside the display (sound, intermission) are taken
//!   from the session rows; the display decides where the wipes fall. The first level is the
//!   simulation playing the item's demo on the unmodified map, walk exits included, and each of
//!   its frames is compared. Later levels are an idle simulation of the map loaded there, so their
//!   indices are compared and their frames are not.
mod common;
mod m6a;

use doom_render::wi_stuff;
use doom_render::{
    Display, DisplayConfig, Frame, IntermissionGraphics, Level, LevelChange, Resources, WiState,
};
use doom_sim::demo::parse_demo_episode1_v4;
use doom_sim::{GameParameters, LevelStart, MapContextOptions, Simulation, Skill, TicCommand};
use doom_test_evidence::sha256;
use m6a::{FrameRow, Item, Session, items, read_frames, read_session, resources, root};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Counted from the genuine rows alone: the G rows with `gamestate` 1 of every item at both screen
/// sizes, and the ShowNextLoc entry frames (`cnt` 140) with the pointer hidden (the first of a
/// process) and shown (later ones).
const INTERMISSION_FRAMES: usize = 6428;
const POINTER_ENTRIES: (usize, usize) = (36, 48);

#[test]
fn intermission_frames_equal_the_genuine_digests() {
    let (mut compared, mut genuine_rows, mut hidden, mut shown) = (0, 0, 0, 0);
    for item in items() {
        let s = read_session(&item.name);
        let res = resources(&item);
        for sb in [10u8, 11] {
            let frames = read_frames(&item.name, sb);
            genuine_rows += frames.values().filter(|r| r.gamestate == 1).count();
            if s.wi.is_empty() {
                continue;
            }
            let g = IntermissionGraphics::load(&res, 0).expect("graphics");
            let mut pointer = false;
            let mut screen = vec![0u8; 64000];
            for (tic, w) in &s.wi {
                let at = format!("{} sb{sb} tic {tic}", item.name);
                let row = &frames[tic];
                assert_eq!(row.gamestate, 1, "{at}");
                let before = m6a::pointer_before(w, pointer);
                if (w.state, w.cnt) == (1, 140) {
                    if before { shown += 1 } else { hidden += 1 }
                }
                let f = wi_stuff::draw(&res, &g, &w.view(before), &mut screen).expect("drawn");
                assert_eq!(f.snl_pointeron, w.snl_pointeron, "{at}: snl_pointeron");
                pointer = f.snl_pointeron;
                assert_eq!(row.palette[0], 0, "{at}: palette");
                assert_eq!(sha256(&screen), row.sha256, "{at}: frame");
                compared += 1;
            }
        }
    }
    eprintln!("{compared} intermission frames; next-level entries {hidden} hidden, {shown} shown");
    assert_eq!(compared, genuine_rows, "every genuine intermission frame");
    assert_eq!(compared, INTERMISSION_FRAMES);
    assert_eq!((hidden, shown), POINTER_ENTRIES);
}

/// What a drive compared.
#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    tics: usize,
    wipes: usize,
    intermission_frames: usize,
    level_frames: usize,
    finales: usize,
}

/// The totals of the 28 driven items, counted from the genuine rows alone: the G rows before the
/// first finale row, those with 320 wipe draws (f_wipe.c:159-166), those with `gamestate` 1, and the
/// F rows before the second load, none of which is flagged undefined.
const TOTALS: Counts = Counts {
    tics: 12095,
    wipes: 120,
    intermission_frames: 3214,
    level_frames: 4193,
    finales: 3,
};

/// One item driven through the session display, tic by tic.
struct Driver {
    item: Item,
    res: Arc<Resources>,
    session: Session,
    frames: BTreeMap<i64, FrameRow>,
    commands: Vec<TicCommand>,
    skill: Skill,
    display: Display,
    sim: Simulation,
    /// The next session tic.
    tic: i64,
    /// Whether the current level is the first, played from the demo.
    first: bool,
    pointer: bool,
    frame: Frame,
}

impl Driver {
    /// `None` for an item whose genuine run ends before its first tic.
    fn new(item: &Item) -> Option<Self> {
        let session = read_session(&item.name);
        let first = session.tics.get(&0)?.map;
        let lmp = std::fs::read(root(&item.lmp)).expect("demo");
        let (header, demo) = parse_demo_episode1_v4(&lmp, item.map).expect("demo");
        assert_eq!(header.parameters, GameParameters::default());
        let skill =
            [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(header.skill)];
        let res = resources(item);
        let (sim, level) = Self::level(item, &res, first, skill);
        let mut display =
            Display::new_session(res.clone(), level, DisplayConfig { screenblocks: 10 })
                .expect("display");
        display.begin_level(&sim).expect("level start");
        Some(Self {
            item: item.clone(),
            frames: read_frames(&item.name, 10),
            session,
            commands: demo.commands,
            res,
            skill,
            display,
            sim,
            tic: 0,
            first: true,
            pointer: false,
            frame: Frame::new(),
        })
    }

    /// `E1M<map>` of the item's first WAD as a new game starts it, with the texture table of the
    /// item's whole lump list, which is the genuine run's.
    fn level(item: &Item, res: &Arc<Resources>, map: u8, skill: Skill) -> (Simulation, Arc<Level>) {
        let bytes = std::fs::read(root(&item.wads[0])).expect("WAD");
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("WAD");
        let m =
            doom_map::Map::from_wad(&wad, &format!("E1M{map}"), Default::default()).expect("map");
        let level = Arc::new(Level::load(res, &m, 1).expect("level"));
        let mode = match item.mode.as_str() {
            "registered" => doom_sim::GameMode::Registered,
            _ => doom_sim::GameMode::Retail,
        };
        let sim = Simulation::original_player_episode2_v4_level_at(
            m,
            1,
            map,
            skill,
            GameParameters::default(),
            res.textures.iter().map(|t| (t.name, t.height)).collect(),
            mode,
            MapContextOptions::default(),
            LevelStart::NewGame,
            0,
        )
        .unwrap_or_else(|e| panic!("{} E1M{map}: {e}", item.name));
        (sim, level)
    }

    /// Runs the next session tic; false at the end of the rows or on reaching the finale.
    fn step(&mut self, n: &mut Counts) -> bool {
        let t = self.tic;
        let at = format!("{} tic {t}", self.item.name);
        let Some(g) = self.session.tics.get(&t).copied() else {
            return false;
        };
        let prev = self.session.tics.get(&(t - 1)).copied();
        let prev_state = prev.map_or(0, |p| p.gamestate);
        let before = prev.map_or([0; 6], |p| p.draws);
        let delta: [i64; 6] = std::array::from_fn(|i| g.draws[i] - before[i]);
        // The draws the display does not make itself: sound, intermission, finale, other.
        let outside = (delta[0] + delta[3] + delta[4] + delta[5]) as u16;
        let wipe = |d: &Display| d.session_state().expect("state").wipe;
        let (wiped, shown) = match g.gamestate {
            0 => {
                if let Some(&map) = self.session.loads.get(&t).filter(|_| t > 0) {
                    let change = if prev_state == 1 {
                        LevelChange::WorldDone
                    } else {
                        LevelChange::Reborn
                    };
                    let (sim, level) = Self::level(&self.item, &self.res, map, self.skill);
                    self.display
                        .begin_next_level(level, &sim, change)
                        .expect("next level");
                    (self.sim, self.first) = (sim, false);
                } else {
                    assert_eq!(prev_state, 0, "{at}: a level without a load");
                }
                assert_eq!(delta[1], 1, "{at}: one ST_Ticker draw");
                assert_eq!(delta[3] + delta[4] + delta[5], 0, "{at}");
                let cmd = if self.first {
                    self.commands[t as usize]
                } else {
                    TicCommand::default()
                };
                let none = TicCommand::default();
                self.sim.advance([cmd, none, none, none]).expect("tic");
                self.display
                    .observe_after(&self.sim, &cmd, outside)
                    .expect("observed");
                let wiped = wipe(&self.display);
                let f = self
                    .display
                    .draw(&self.sim, &mut self.frame)
                    .expect("drawn");
                n.level_frames += usize::from(self.first);
                let compared = self.first.then_some((f.palette, f.palette_set));
                (wiped, compared)
            }
            1 => {
                if prev_state == 0 {
                    self.display.begin_intermission().expect("intermission");
                }
                self.display.observe_non_level(outside).expect("observed");
                let wiped = wipe(&self.display);
                let w = &self.session.wi[&t];
                let view = w.view(m6a::pointer_before(w, self.pointer));
                let f = self
                    .display
                    .draw_intermission(&view, &mut self.frame)
                    .expect("drawn");
                self.pointer = f.snl_pointeron;
                n.intermission_frames += 1;
                (wiped, Some((f.palette, f.palette_set)))
            }
            2 => {
                n.finales += 1;
                return false;
            }
            s => panic!("{at}: gamestate {s}"),
        };
        assert_eq!(delta[2], if wiped { 320 } else { 0 }, "{at}: wipe draws");
        n.wipes += usize::from(wiped);
        if let Some((palette, set)) = shown {
            let row = &self.frames[&t];
            assert_eq!(row.gamestate, g.gamestate, "{at}");
            assert_eq!(sha256(self.frame.pixels()), row.sha256, "{at}: frame");
            let set = set.map_or(-1, i64::from);
            let index = i64::from(self.display.random_index());
            assert_eq!([i64::from(palette), set, index], row.palette, "{at}: P row");
        }
        assert_eq!(self.display.random_index(), g.rndindex, "{at}: M_Random");
        assert_eq!(self.display.session_tic(), Some(t as u64 + 1));
        n.tics += 1;
        self.tic += 1;
        true
    }
}

#[test]
fn frames_and_random_index_through_every_session() {
    let mut n = Counts::default();
    let mut not_driven = Vec::new();
    for item in items() {
        let Some(mut d) = Driver::new(&item) else {
            not_driven.push(item.name);
            continue;
        };
        while d.step(&mut n) {}
    }
    eprintln!("{n:?}; not driven {not_driven:?}");
    assert_eq!(n, TOTALS);
    // Its first level's music lump is missing: the genuine run ends in I_Error before tic 0.
    assert_eq!(not_driven, ["NOE1M2AT"]);
}

/// The comparisons can fail: the pointer drawn the other way on a ShowNextLoc frame, a kill count
/// off by two on a counted statistics frame, and a level change started as a new game, which
/// clears the index (`M_ClearRandom`, m_random.c:69-72) where the original keeps it.
#[test]
fn a_planted_fault_is_caught() {
    let find = |name: &str| items().into_iter().find(|i| i.name == name).expect("item");
    let item = find("INTSTA");
    let (s, res) = (read_session(&item.name), resources(&item));
    let frames = read_frames(&item.name, 10);
    let g = IntermissionGraphics::load(&res, 0).expect("graphics");
    let mut screen = vec![0u8; 64000];
    let (mut caught, mut pointer) = ([false; 2], false);
    for (tic, w) in &s.wi {
        let mut v = w.view(m6a::pointer_before(w, pointer));
        pointer = wi_stuff::draw(&res, &g, &v, &mut screen)
            .expect("drawn")
            .snl_pointeron;
        let fault = match v.state {
            WiState::ShowNextLoc => {
                v.snl_pointeron = !v.snl_pointeron;
                0
            }
            WiState::StatCount if v.cnt_kills >= 0 => {
                v.cnt_kills += 2;
                1
            }
            _ => continue,
        };
        wi_stuff::draw(&res, &g, &v, &mut screen).expect("drawn");
        caught[fault] |= sha256(&screen) != frames[tic].sha256;
    }
    assert_eq!(caught, [true, true]);

    // INTFAST loads E1M8 on tic 69.
    let mut d = Driver::new(&find("INTFAST")).expect("driver");
    while d.tic < 69 {
        assert!(d.step(&mut Counts::default()));
    }
    assert_eq!(d.session.loads[&69], 8);
    let (sim, level) = Driver::level(&d.item, &d.res, 8, d.skill);
    let mut kept = d.display.clone();
    kept.begin_next_level(level.clone(), &sim, LevelChange::WorldDone)
        .expect("kept");
    let config = DisplayConfig { screenblocks: 10 };
    let mut cleared = Display::new_session(d.res.clone(), level, config).expect("display");
    cleared.begin_level(&sim).expect("new game");
    let (row, last) = (d.session.tics[&69], d.session.tics[&68]);
    let draws = (row.draws[0] - last.draws[0]) as u16;
    let none = TicCommand::default();
    let equal = [kept, cleared].map(|mut display| {
        let mut sim = sim.clone();
        sim.advance([none; 4]).expect("tic");
        display.observe_after(&sim, &none, draws).expect("observed");
        display.draw(&sim, &mut d.frame).expect("drawn");
        display.random_index() == row.rndindex
    });
    assert_eq!(equal, [true, false]);
}
