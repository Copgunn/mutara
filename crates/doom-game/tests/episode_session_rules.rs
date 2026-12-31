//! The rules of a saved episode session (`DSES` version 6) that tie the fields of the
//! intermission to the rest of the state, each broken alone by a forged state, and the calls a
//! melt refuses. The port's own admission rules, documented at `SessionStateV2::check_with`;
//! the sessions are CHAIN's on the committed synthetic episode.
#![allow(clippy::unwrap_used, reason = "test code")]
mod m6a;

use doom_game::session::demo::EpisodeDemo;
use doom_game::session::intermission::Intermission;
use doom_game::session::state::DsesError;
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{Session, SessionData, SessionMode, SessionSettings, SessionWitness};
use doom_render::{Frame, GameState};
use std::sync::Arc;

fn chain() -> (Session, EpisodeDemo, Arc<SessionData>) {
    let item = m6a::item("CHAIN");
    let data = m6a::data(&item, None);
    let lmp = std::fs::read(m6a::root(&item.lmp)).unwrap();
    let demo = EpisodeDemo::parse_episode_1_or_2(&lmp, SessionMode::Registered).unwrap();
    let settings = SessionSettings {
        map: item.map,
        skill: item.skill,
        screenblocks: 10,
    };
    let s = Session::new_episode_bite_on_shadowed_body(data.clone(), settings, demo.parameters, 1);
    (s.unwrap(), demo, data)
}

fn finish_melt(s: &mut Session) {
    while s.melt_in_progress() {
        s.melt_step(&mut Frame::new()).unwrap();
    }
}

/// CHAIN's session on its demo until `pred` holds with no melt in progress.
fn session_where(
    pred: impl Fn(&Session, &SessionStateV6) -> bool,
) -> (Session, SessionStateV6, Arc<SessionData>) {
    let (mut s, demo, data) = chain();
    for c in demo.commands {
        finish_melt(&mut s);
        let st = s.save_v6().unwrap();
        if pred(&s, &st) {
            return (s, st, data);
        }
        s.tic_finale_and_melt(c).unwrap();
    }
    panic!("no such state");
}

type Forge = fn(&mut SessionStateV6);

/// Each forged copy of `st` is refused by the named rule, and `st` itself is accepted.
fn refused(st: &SessionStateV6, forgeries: &[(Forge, &str)]) {
    st.check().unwrap();
    for (forge, name) in forgeries {
        let mut f = st.clone();
        forge(&mut f);
        let r = f.check();
        assert!(
            matches!(&r, Err(DsesError::Inconsistent(n)) if n == name),
            "want {name}: {r:?}"
        );
    }
}

/// `gameaction` 6 only in a level and 8 only in the intermission (d_event.h:54-63); outside the
/// intermission a fresh `wi` has a fresh `wminfo`, and a finished one led to the current map.
#[test]
fn forged_states_outside_the_intermission_are_refused() {
    const STATICS: &str = "the last intermission's statics";
    let (_, level, _) = session_where(|s, _| s.gamestate() == GameState::Level && s.gametic() == 5);
    refused(
        &level,
        &[
            (|s| s.base.gameaction = 8, "gameaction and gamestate"),
            (|s| s.base.wminfo.next = 3, STATICS),
        ],
    );
    let (_, after, _) = session_where(|s, st| {
        s.gamestate() == GameState::Level && s.map() == 2 && st.base.wi != Intermission::default()
    });
    refused(
        &after,
        &[
            (|s| s.base.wi.cnt = 1, STATICS),
            (|s| s.base.wi.state = 0, STATICS),
            (|s| s.base.wminfo.next += 1, STATICS),
        ],
    );
}

/// In the intermission `wminfo` is the finished map's (g_game.c:1039-1042, 1064-1131): its
/// episode and `last` the map, no intermission after map 8, maxima at least 1; and on restore
/// its counts are the finished level's.
#[test]
fn forged_intermissions_are_refused() {
    let (s, inter, data) = session_where(|_, st| {
        st.base.gamestate == GameState::Intermission && st.base.wi.state == 0
    });
    refused(
        &inter,
        &[
            (|s| s.base.gameaction = 6, "gameaction and gamestate"),
            (|s| s.base.wminfo.epsd = 1, "wminfo map"),
            (|s| s.base.wminfo.last += 1, "wminfo map"),
            (|s| s.base.wminfo.maxkills = 0, "wminfo maxima"),
            (|s| s.base.wminfo.maxitems = 0, "wminfo maxima"),
            (|s| s.base.wminfo.maxsecret = 0, "wminfo maxima"),
            (|s| s.base.wminfo.next += 1, "wminfo next"),
            (|s| s.base.wminfo.plyr.skills = -1, "wminfo counts"),
        ],
    );
    Session::restore_v6(data.clone(), &inter, s.level().clone()).unwrap();
    let mut counts = inter.clone();
    counts.base.wminfo.plyr.skills += 1;
    counts.check().unwrap();
    let mut skill = inter.clone();
    skill.base.settings.skill = 3;
    let r = skill.check();
    assert!(
        matches!(r, Err(DsesError::SkillAndLevel { skill: 3, .. })),
        "{r:?}"
    );
    let retail = m6a::data(&m6a::item("CHAIN"), Some(SessionMode::Retail));
    let r = Session::restore_v6(retail, &inter, s.level().clone());
    assert!(matches!(r, Err(DsesError::Mode)), "{:?}", r.err());
    let r = Session::restore_v6(data, &counts, s.level().clone());
    let want = "wminfo and the finished level's counts";
    assert!(
        matches!(&r, Err(DsesError::Inconsistent(n)) if *n == want),
        "{:?}",
        r.err()
    );
}

/// During a melt no tic runs, and without one no melt step does (d_main.c:329-344); each is
/// refused with the session unchanged.
#[test]
fn a_tic_in_a_melt_and_a_melt_step_without_one_are_refused() {
    let (mut s, demo, _) = chain();
    let refused = s.melt_step(&mut Frame::new()).map(|_| ()).unwrap_err();
    assert!(matches!(refused.witness, SessionWitness::NoMelt));
    s.tic_finale_and_melt(demo.commands[0]).unwrap();
    assert!(s.melt_in_progress());
    let before = s.save_v6().unwrap();
    let refused = s
        .tic_finale_and_melt(demo.commands[1])
        .map(|_| ())
        .unwrap_err();
    assert!(matches!(refused.witness, SessionWitness::MeltInProgress));
    assert_eq!(s.save_v6().unwrap(), before);
}
