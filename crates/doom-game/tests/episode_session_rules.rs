//! The rules of a saved episode session (`DSES` version 6) that tie the fields of the
//! intermission to the rest of the state, each broken alone by a forged state, and the calls a
//! melt refuses. The port's own admission rules, documented at `SessionStateV2::check_with`;
//! the sessions are CHAIN's on the committed synthetic episode.
#![allow(clippy::unwrap_used, reason = "test code")]
mod m6a;

use doom_game::session::demo::EpisodeDemo;
use doom_game::session::intermission::Intermission;
use doom_game::session::state::{DsesError, MAX_BYTES};
use doom_game::session::state_v6::SessionStateV6;
use doom_game::session::{Session, SessionData, SessionMode, SessionSettings, SessionWitness};
use doom_render::{Frame, GameState};
use doom_sound::schedule::Schedule;
use std::sync::Arc;

fn start(name: &str) -> (Session, EpisodeDemo, Arc<SessionData>) {
    let item = m6a::item(name);
    let data = m6a::data(&item, None);
    let lmp = std::fs::read(m6a::root(&item.lmp)).unwrap();
    let mode = match item.mode.as_str() {
        "retail" => SessionMode::Retail,
        _ => SessionMode::Registered,
    };
    let demo = EpisodeDemo::parse_episode_1_or_2(&lmp, mode).unwrap();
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
    session_of("CHAIN", pred)
}

/// The session of item `name` on its demo until `pred` holds with no melt in progress.
fn session_of(
    name: &str,
    pred: impl Fn(&Session, &SessionStateV6) -> bool,
) -> (Session, SessionStateV6, Arc<SessionData>) {
    let (mut s, demo, data) = start(name);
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

/// In the intermission `wminfo` is the finished map's (g_game.c:1064-1131): its episode and
/// `last` the map, maxima at least 1 (wi_stuff.c:1824-1831); and on restore its counts are the
/// finished level's. That `last` is never 8, whose exit is the victory (g_game.c:1036-1038,
/// 1045-1052), is pinned by `a_map_8_intermission_is_refused`.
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
    let (mut s, demo, _) = start("CHAIN");
    let before = s.save_v6().unwrap();
    let refused = s.melt_step(&mut Frame::new()).map(|_| ()).unwrap_err();
    assert!(matches!(refused.witness, SessionWitness::NoMelt));
    assert_eq!(s.save_v6().unwrap(), before);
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

/// The reader takes a state of `MAX_BYTES` (and refuses these zeros for their magic) and refuses
/// one byte more as too large, before reading anything.
#[test]
fn the_reader_size_bound_is_exact() {
    let at = SessionStateV6::decode(&vec![0; MAX_BYTES]);
    assert!(matches!(at, Err(DsesError::Magic)), "{at:?}");
    let past = SessionStateV6::decode(&vec![0; MAX_BYTES + 1]);
    assert!(matches!(past, Err(DsesError::TooLarge)), "{past:?}");
}

/// The session mixes the owed buffer exactly when the melt ends, so a saved pending display and a
/// melt in progress must agree, in a melt and outside one, for `check` and for the reader.
#[test]
fn a_pending_display_and_a_melt_must_agree() {
    // Tics that owe no buffer, so that flipping the pending flag keeps the sound's own rule.
    let owes_none = |s: &Session| {
        let t = s.gametic();
        t > 0 && Schedule::buffers_before(t) == Schedule::buffers_before(t - 1)
    };
    let (mut s, demo, _) = start("CHAIN");
    let (mut melting, mut outside) = (None, None);
    let mut commands = demo.commands.into_iter();
    while melting.is_none() || outside.is_none() {
        finish_melt(&mut s);
        s.tic_finale_and_melt(commands.next().unwrap()).unwrap();
        if owes_none(&s) {
            let slot = if s.melt_in_progress() {
                &mut melting
            } else {
                &mut outside
            };
            slot.get_or_insert_with(|| s.save_v6().unwrap());
        }
    }
    for st in [outside.unwrap(), melting.unwrap()] {
        st.check().unwrap();
        let mut f = st.clone();
        f.base.sound.state.melt = !f.base.sound.state.melt;
        let r = f.check();
        assert!(matches!(r, Err(DsesError::MeltAndPendingDisplay)), "{r:?}");
        let r = SessionStateV6::decode(&f.encode());
        assert!(matches!(r, Err(DsesError::MeltAndPendingDisplay)), "{r:?}");
    }
}

/// `finalecount` is the session tics since the victory tic (f_finale.c:230, 241-248): one more is
/// refused.
#[test]
fn a_finale_count_off_the_session_tics_is_refused() {
    let (_, st, _) = session_of("FINRET", |s, _| {
        s.gamestate() == GameState::Finale && s.gametic() == 1000
    });
    let finale = |s: &mut SessionStateV6| {
        let f = s.base.finale.as_mut().unwrap();
        f.count += 1;
    };
    refused(&st, &[(finale, "finalecount and the finale's tics")]);
}

/// Map 8's exit is the victory and no intermission follows it (g_game.c:1036-1038, 1045-1052). The
/// level capture's map, the state's map and the sound's `gamemap` are forged to 8 as well, so that
/// only the rule on `wminfo.last` can refuse.
#[test]
fn a_map_8_intermission_is_refused() {
    let (_, inter, _) = session_where(|_, st| {
        st.base.gamestate == GameState::Intermission && st.base.wi.state == 0
    });
    let map_8 = |s: &mut SessionStateV6| {
        let key = b"\x09\0\0\0level.map\x01\0\0\0\0\0\0\0";
        let mut keys = s.base.level.windows(key.len());
        let at = keys.position(|w| w == key).unwrap() + key.len();
        s.base.level[at] = 8;
        s.base.map = 8;
        s.base.sound.state.gamemap = 8;
        s.base.wminfo.last = 7;
    };
    refused(&inter, &[(map_8, "wminfo last")]);
}

/// A state restores only over the level it captured.
#[test]
fn restore_refuses_another_level() {
    let (_, st, data) = session_where(|s, _| s.gametic() == 5);
    let (other, _, _) = session_where(|s, _| s.gametic() == 6);
    let r = Session::restore_v6(data, &st, other.level().clone());
    assert!(matches!(r, Err(DsesError::LevelMismatch)), "{:?}", r.err());
}

/// The reader's answer to `bytes` is the named refusal of a value or a rule.
fn reader_refuses(bytes: &[u8], want: &DsesError) {
    let r = SessionStateV6::decode(bytes);
    let got = r.as_ref().err().map(|e| format!("{e:?}"));
    assert_eq!(got, Some(format!("{want:?}")));
}

/// The encoding of `st` with the byte at which `other` first differs from it set to `byte`: the
/// place of the one field `other` changes, found without counting the layout's offsets.
fn with_byte(st: &SessionStateV6, other: Forge, byte: u8) -> Vec<u8> {
    let mut changed = st.clone();
    other(&mut changed);
    let (mut bytes, changed) = (st.encode(), changed.encode());
    let at = bytes.iter().zip(&changed).position(|(a, b)| a != b);
    bytes[at.unwrap()] = byte;
    bytes
}

/// The reader takes only 0, 1 or 2 for the carried player's tag and the game state, only 0 or 1
/// for the finale's tag, and no byte after the sound's blob.
#[test]
fn unknown_tags_and_trailing_bytes_are_refused() {
    let (_, level, _) = session_where(|s, _| s.gamestate() == GameState::Level && s.gametic() == 5);
    SessionStateV6::decode(&level.encode()).unwrap();
    let (_, inter, _) = session_where(|_, st| st.base.gamestate == GameState::Intermission);
    let (_, finale, _) = session_of("FINRET", |s, _| s.gamestate() == GameState::Finale);
    reader_refuses(
        &with_byte(&inter, |s| s.base.carried = None, 3),
        &DsesError::Value("carried"),
    );
    reader_refuses(
        &with_byte(&level, |s| s.base.gamestate = GameState::Finale, 3),
        &DsesError::Value("gamestate"),
    );
    reader_refuses(
        &with_byte(&finale, |s| s.base.finale = None, 2),
        &DsesError::Value("finale"),
    );
    let mut longer = level.encode();
    longer.push(0);
    reader_refuses(&longer, &DsesError::Trailing);
}

/// The reader's domains of `screenblocks` (10 or 11), `gameaction` (0, 6 or 8), `finalestage`
/// (0 or 1) and `finalecount` (not negative), each refused by name before any rule that ties the
/// field to another.
#[test]
fn values_outside_their_domains_are_refused() {
    let (_, st, _) = session_of("FINRET", |s, _| s.gamestate() == GameState::Finale);
    let forgeries: [(Forge, &str); 5] = [
        (|s| s.base.settings.screenblocks = 9, "screenblocks"),
        (|s| s.base.settings.screenblocks = 12, "screenblocks"),
        (|s| s.base.gameaction = 7, "gameaction"),
        (|s| s.base.finale.as_mut().unwrap().stage = 2, "finalestage"),
        (
            |s| s.base.finale.as_mut().unwrap().count = -1,
            "finalecount",
        ),
    ];
    for (forge, name) in forgeries {
        let mut f = st.clone();
        forge(&mut f);
        reader_refuses(&f.encode(), &DsesError::Value(name));
    }
}

/// On the art screen (`finalestage` 1, f_finale.c:244) `finalecount` restarts at 0
/// (f_finale.c:243) and is still fixed by the session tics: one more is refused.
#[test]
fn an_art_screen_count_off_the_session_tics_is_refused() {
    let (_, st, _) = session_of("FINRET", |_, st| {
        st.base.finale.is_some_and(|f| f.stage == 1)
    });
    SessionStateV6::decode(&st.encode()).unwrap();
    let mut f = st.clone();
    f.base.finale.as_mut().unwrap().count += 1;
    reader_refuses(
        &f.encode(),
        &DsesError::Inconsistent("finalecount and the finale's tics"),
    );
}
