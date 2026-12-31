//! `P_InterceptVector`'s `int` arithmetic (p_maputl.c:231-251) where it wraps or divides by a
//! wrapped zero, through the session doom-play runs: the use, slide, aim and shot traces of eight
//! synthetic items. After the load and after every tic the level's state is the genuine engine's,
//! by the independent encoder's digests (`tests/reference/episode1_items_state.txt`, the
//! `intercept/` items). The WADs and demos are committed; no Rust output feeds an expectation.
#[path = "episode_session/mod.rs"]
mod episode_session;

use doom_game::session::SessionMode;
use episode_session::committed::{reference, state_digests};
use episode_session::table::root;
use episode_session::{dsim49, load_files, start, tic};
use std::collections::BTreeMap;

/// The digests of an item by session tic, the load's at -1.
type Digests = BTreeMap<i64, (i64, i64, String)>;

/// An item: its name, its WAD files and demo, its genuine session tics and digests.
struct Item {
    name: String,
    wads: Vec<Vec<u8>>,
    demo: Vec<u8>,
    tics: usize,
    genuine: Digests,
}

/// The items of the golden, in its order (its `I` rows: item, runner, tics, run captures, the
/// dumps' digest, WADs, demo).
fn items() -> Vec<Item> {
    let text = reference("episode1_items_state.txt");
    let read = |p: &str| std::fs::read(root(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let rows = text.lines().filter(|l| l.starts_with("I,intercept/"));
    let item = |l: &str| {
        let f: Vec<&str> = l.split(',').collect();
        Item {
            name: f[1].into(),
            wads: f[6].split(';').map(read).collect(),
            demo: read(f[7]),
            tics: f[3].parse().expect(l),
            genuine: state_digests(&text, f[1]),
        }
    };
    rows.map(item).collect()
}

/// Plays the item to its demo's end in the genuine run's mode (registered): the first session tic
/// whose state is not `genuine`'s.
fn first_difference(item: &Item, genuine: &Digests) -> Option<i64> {
    let mode = SessionMode::Registered;
    let (data, commands, settings, p) = load_files(&item.name, &item.wads, &item.demo, 10, mode);
    assert_eq!(
        (commands.len(), genuine.len()),
        (item.tics, item.tics + 1),
        "{}",
        item.name
    );
    let mut s = start(data, settings, p);
    let mut states = vec![dsim49(&s.level().snapshot())];
    for &c in &commands {
        tic(&mut s, c);
        states.push(dsim49(&s.level().snapshot()));
    }
    let mut compared = (-1..).zip(&states);
    compared.find_map(|(t, state)| (genuine[&t].2 != *state).then_some(t))
}

#[test]
fn every_wrapped_intercept_leaves_the_genuine_state_at_every_tic() {
    let items = items();
    let names: Vec<&str> = items
        .iter()
        .map(|i| &i.name["intercept/".len()..])
        .collect();
    let all = "USE SLIDE AIMSHOT SHOOTZ SATUR NUMWRAP SATNEG SHOOTC";
    assert_eq!(names.join(" "), all);
    for i in &items {
        assert_eq!(first_difference(i, &i.genuine), None, "{}", i.name);
    }
    assert_eq!(items.iter().map(|i| i.tics).sum::<usize>(), 261);
}

/// The comparison can fail: a digest changed at the load, in the middle or at the end is reported
/// at its tic.
#[test]
fn a_changed_digest_is_reported_at_its_tic() {
    let item = &items()[0];
    for at in [-1, 7, 15] {
        let mut changed = item.genuine.clone();
        changed.get_mut(&at).expect("a tic").2 = "0".repeat(64);
        assert_eq!(first_difference(item, &changed), Some(at));
    }
}
