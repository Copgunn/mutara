//! doom-play's app on Episode 1, played by key events made from the committed scripts, against the
//! genuine linuxdoom-1.10 engine: one update a tic of wall time, every tic's session row, every
//! picture the window shows (a tic's frame, or each step of the melt it starts, d_main.c:320-344),
//! the demo it records and the tic and message of a run that ends in `I_Error`. A forward move of
//! 25 is the up arrow, `USE` the space bar and `ATTACK` the Ctrl key (g_game.c:237-420).
#[path = "episode_session/mod.rs"]
mod episode_session;

use doom_game::app::{App, Ending, FinaleMeltSessionTicReport, GameData, Host, Mode};
use doom_game::app::{SessionConfig, Timestamp};
use doom_game::input::keys::{KEY_ESCAPE, KEY_RCTRL, KEY_UPARROW};
use doom_game::session::finale_melt::FinaleMeltTicKind;
use doom_game::session::{ModeSetting, SessionMode};
use doom_render::GameState;
use doom_test_evidence::sha256;
use episode_session::committed::{Item, item, reference, victory_stop};
use episode_session::table::int;

/// The up arrow, the space bar and the Ctrl key held in a tic.
type Keys = [bool; 3];

/// The keys a script holds in each tic, up to its first command no key gives.
fn script(item: &Item) -> Vec<Keys> {
    let path = item.lmp.replace(".lmp", ".txt");
    let text = reference(path.strip_prefix("tests/reference/").unwrap());
    let mut out = Vec::new();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split_whitespace().collect();
        let (n, held) = match f[..] {
            ["map", _] => continue,
            ["idle", n] => (n, [false; 3]),
            [
                "cmd",
                n,
                forward @ ("0" | "25"),
                "0",
                "0",
                b @ ("0" | "USE" | "ATTACK"),
            ] => (n, [forward == "25", b == "USE", b == "ATTACK"]),
            _ => break,
        };
        out.extend(std::iter::repeat_n(held, n.parse().unwrap()));
    }
    out
}

/// A host that keeps the demo file and each tic's session row (`gamestate`, `map`, `leveltime`,
/// `gametic` and both random indices).
#[derive(Default)]
struct Seen {
    demo: Vec<u8>,
    rows: Vec<[i64; 6]>,
    load: bool,
}

const ROW: [&str; 6] = [
    "gamestate",
    "map",
    "leveltime",
    "gametic",
    "prndindex",
    "rndindex",
];

impl Host for Seen {
    fn timestamp(&mut self) -> Timestamp {
        Timestamp::default()
    }
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn save(&mut self, _: &str, bytes: &[u8]) -> Result<(), String> {
        self.demo = bytes.to_vec();
        Ok(())
    }
    fn finale_melt_tic(&mut self, r: &FinaleMeltSessionTicReport<'_>) {
        let s = r.session;
        self.load = matches!(r.report.kind, FinaleMeltTicKind::Load { .. });
        self.rows.push([
            match s.gamestate() {
                GameState::Level => 0,
                GameState::Intermission => 1,
                GameState::Finale => 2,
            },
            i64::from(s.map()),
            s.level().tic() as i64,
            s.gametic() as i64,
            i64::from(s.level().rng().indices()[0]),
            i64::from(s.display().random_index()),
        ]);
    }
}

/// Plays `keys` on the app, one update a tic of wall time: the app, its host and the pictures the
/// window showed, each with its palette. A load forgets the held keys (g_game.c:490-496), so they
/// are pressed again after it.
fn play(item: &Item, screenblocks: u8, keys: &[Keys]) -> (App, Seen, Vec<(String, i64)>) {
    play_capped(item, screenblocks, keys, SessionConfig::default().tic_cap)
}

/// [`play`] with the session's length bounded at `tic_cap` tics.
fn play_capped(
    item: &Item,
    screenblocks: u8,
    keys: &[Keys],
    tic_cap: usize,
) -> (App, Seen, Vec<(String, i64)>) {
    let files = item.files();
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    let (_, _, settings, p) = item.loaded(screenblocks);
    let mode = match item.mode {
        Some(SessionMode::Retail) => ModeSetting::Force(SessionMode::Retail),
        _ => ModeSetting::Probe,
    };
    let (map, skill) = (settings.map, settings.skill);
    let data = GameData::load_episode_session_bite_on_shadowed_body(&refs, mode, 1, map, skill, p);
    let config = SessionConfig {
        screenblocks,
        tic_cap,
        ..SessionConfig::default()
    };
    let mut host = Seen::default();
    let mut app = App::new(data.expect("game data"), config, &mut host);
    let (mut now, mut held, mut shown) = (0u64, [false; 3], Vec::new());
    assert_eq!(app.update(0, &mut host).ran, 0);
    let mut k = 0;
    while app.mode() == &Mode::Playing && (k < keys.len() || app.melt_in_progress()) {
        let want = keys.get(k).copied().unwrap_or(held);
        for (i, code) in [KEY_UPARROW, b' ', KEY_RCTRL].into_iter().enumerate() {
            if want[i] != held[i] {
                app.key(code, want[i], &mut host);
            }
        }
        (held, now) = (want, now + 1);
        let u = app.update((now * 1_000_000).div_ceil(35), &mut host);
        if app.mode() != &Mode::Playing {
            break;
        }
        let slot = (u.ran, u.melt_steps, u.dropped);
        assert!(matches!(slot, (1, 0 | 1, 0) | (0, 1, 0)), "{slot:?}");
        let (pixels, palette) = app.frame().expect("a picture");
        shown.push((sha256(pixels), i64::from(palette)));
        k += u.ran as usize;
        if u.ran == 1 && host.load {
            for (i, code) in [KEY_UPARROW, b' ', KEY_RCTRL].into_iter().enumerate() {
                if held[i] {
                    app.key(code, false, &mut host);
                }
            }
            held = [false; 3];
        }
    }
    (app, host, shown)
}

/// The app's run of `tics` tics equals the genuine engine's first: every row and every picture shown.
/// Returns the pictures and the melt steps among them.
fn against(item: &Item, sb: u8, tics: usize, host: &Seen, shown: &[(String, i64)]) -> [usize; 2] {
    let g = item.golden(sb);
    let (frames, melts) = (g.frames.expect("frames"), g.melts.expect("melts"));
    assert_eq!(host.rows.len(), tics, "{}: tics", item.name);
    let (mut want, mut steps) = (Vec::new(), 0);
    for (t, row) in (0..).zip(&host.rows) {
        let genuine = g.session.at("G", t).expect("a genuine row");
        assert_eq!(*row, ROW.map(|c| int(genuine, c)), "{} tic {t}", item.name);
        match melts.get(&t) {
            None => want.push((frames[&t].sha256.clone(), frames[&t].status[0])),
            Some(m) => {
                want.extend(m.steps.iter().map(|s| (s.0.clone(), m.palette)));
                steps += m.steps.len();
            }
        }
    }
    let first = (0..want.len().max(shown.len())).find(|&i| want.get(i) != shown.get(i));
    assert_eq!(first, None, "{}: the first differing picture", item.name);
    [want.len(), steps]
}

/// The genuine tic at which the finale, or with `stage` 1 its art screen, begins.
fn finale_tic(item: &Item, stage: i64) -> Option<u64> {
    let g = item.golden(10).session;
    let f = g.of("F").iter().find(|f| int(f, "finalestage") == stage)?;
    Some(int(f, "tic") as u64)
}

/// Two exits with their intermissions and carried loads, a death and a reborn, the finale to CREDIT
/// and the whole crawl to HELP2: every tic and every picture is the genuine engine's, and the demo
/// the app records is the item's (its first tics where the script then turns the player).
#[test]
fn played_sessions_show_the_genuine_pictures_and_record_the_genuine_demos() {
    let mut total = [0; 3];
    for (name, sb) in [
        ("CHAIN", 10),
        ("REBHELD", 10),
        ("REBHELD", 11),
        ("FINRET", 10),
        ("FULLREG", 11),
    ] {
        let item = item(name);
        let keys = script(&item);
        let (mut app, mut host, shown) = play(&item, sb, &keys);
        assert_eq!(app.mode(), &Mode::Playing, "{name}");
        let [pictures, steps] = against(&item, sb, keys.len(), &host, &shown);
        app.quit(&mut host);
        let (genuine, end) = (item.demo(), 13 + 4 * keys.len());
        assert_eq!(
            host.demo.split_last(),
            Some((&0x80, &genuine[..end])),
            "{name}"
        );
        assert_eq!(
            end + 1 == genuine.len(),
            name != "CHAIN",
            "{name}: the whole demo"
        );
        assert_eq!(app.finale_began(), finale_tic(&item, 0), "{name}");
        assert_eq!(app.art_screen_began(), finale_tic(&item, 1), "{name}");
        (0..3).for_each(|k| total[k] += [keys.len(), pictures, steps][k]);
    }
    assert_eq!(total, [4862, 5581, 738], "tics, pictures, melt steps");
}

/// The finale does not end by itself (`F_Ticker` leaves it only in Doom 2, f_finale.c:207-251): after
/// FINRET's demo the art screen's picture stays.
#[test]
fn the_art_screen_stays() {
    let item = item("FINRET");
    let mut keys = script(&item);
    let tics = keys.len();
    keys.extend([[false; 3]; 1000]);
    let (app, host, shown) = play(&item, 10, &keys);
    assert_eq!((app.mode(), host.rows.len()), (&Mode::Playing, tics + 1000));
    let frames = item.golden(10).frames.unwrap();
    let last = &frames[&(tics as i64 - 1)];
    let art = (last.sha256.clone(), last.status[0]);
    assert!(shown[shown.len() - 1001..].iter().all(|p| *p == art));
}

/// The app's own pause on the art screen shows and keeps the genuine art screen, before and after the
/// first tic that follows it; a restart from there shows first the genuine first step of the melt the
/// session starts with (d_main.c:320-344).
#[test]
fn a_pause_on_the_art_screen_keeps_it_and_a_restart_shows_the_first_melt_step() {
    let item = item("FINRET");
    let (keys, g) = (script(&item), item.golden(10));
    let (frames, melts) = (g.frames.expect("frames"), g.melts.expect("melts"));
    let last = &frames[&(keys.len() as i64 - 1)];
    let art = (last.sha256.clone(), last.status[0]);
    let step = (melts[&0].steps[0].0.clone(), melts[&0].palette);
    assert_ne!(art, step);
    let (mut app, mut host, shown) = play(&item, 10, &keys);
    assert_eq!(app.art_screen_began(), finale_tic(&item, 1));
    let picture = |app: &App| {
        let (pixels, palette) = app.frame().expect("a picture");
        (sha256(pixels), i64::from(palette))
    };
    let at = |tics: usize| (tics as u64 * 1_000_000).div_ceil(35);
    app.key(KEY_ESCAPE, true, &mut host);
    app.key(KEY_ESCAPE, false, &mut host);
    assert_eq!(app.mode(), &Mode::Paused);
    let mut now = at(shown.len() + 2100);
    assert_eq!(
        (app.update(now, &mut host).ran, picture(&app)),
        (0, art.clone())
    );
    // The clock starts again with the first update after a pause or a restart.
    app.key(KEY_ESCAPE, true, &mut host);
    assert_eq!(app.mode(), &Mode::Playing);
    assert_eq!(app.update(now, &mut host).ran, 0);
    now += at(1);
    assert_eq!((app.update(now, &mut host).ran, picture(&app)), (1, art));
    app.key(KEY_ESCAPE, true, &mut host);
    app.key(b'r', true, &mut host);
    assert_eq!(app.mode(), &Mode::Playing);
    assert_eq!(app.update(now, &mut host).ran, 0);
    assert_eq!(keys[0], [true, false, false], "the script's first tic");
    app.key(KEY_UPARROW, true, &mut host);
    let u = app.update(now + at(1), &mut host);
    assert_eq!(((u.ran, u.melt_steps), picture(&app)), ((1, 1), step));
}

/// Runs the genuine engine ends in `I_Error`: the app ends at the same tic with the engine's message,
/// every row and picture before it the engine's. The demo holds that tic's command where the engine
/// had read it (the finale's flat and the art screen's picture are loaded by the display after the
/// tic) and not where the load stops it first (g_game.c:617-650, 662-667). The app names the tic the
/// finale began, and the art screen's as refused where its picture is the missing lump.
#[test]
fn a_missing_lump_ends_the_played_session_where_the_genuine_engine_stops() {
    let finreg = victory_stop("NOFLAT").0;
    for (name, item, sb, read, says) in [
        ("NOHELP2", item("NOHELP2"), 11, 1, "HELP2"),
        ("NOE1M2", item("NOE1M2"), 11, 0, "D_E1M2"),
        ("NOFLAT", finreg, 10, 1, "FLOOR4_8"),
    ] {
        let (tic, message) = item.stop().expect("an I_Error");
        assert!(message.to_uppercase().contains(says), "{message}");
        let (app, host, shown) = play(&item, sb, &script(&item));
        let Mode::Ended(Ending::Refused { tic: at, witness }) = app.mode() else {
            panic!("{name}: {:?}", app.mode());
        };
        let text = witness.to_string();
        assert_eq!(*at, tic as u64, "{name}: {text}");
        assert!(
            text.contains(says) && text.contains("original stops here too"),
            "{text}"
        );
        against(&item, sb, tic, &host, &shown);
        let end = 13 + 4 * (tic + read);
        assert_eq!(host.demo[..end], item.demo()[..end], "{name}");
        assert_eq!(host.demo.len(), end + 1, "{name}");
        // FINREG's finale begins at the tic NOFLAT ends at, the first that draws the flat.
        let began = finale_tic(&item, 0);
        assert_eq!(began.is_some(), read == 1, "{name}");
        assert!(name != "NOFLAT" || began == Some(tic as u64));
        assert_eq!(app.finale_began(), began, "{name}");
        let refused = (says == "HELP2").then_some(tic as u64);
        assert_eq!(app.art_screen_refused(), refused, "{name}");
        assert_eq!(app.art_screen_began(), None, "{name}");
    }
}

/// The session length cap applies in the finale, and the melt steps take no tic of it: the exit
/// line names the finale's genuine first tic and the cap (the line and the cap are the port's
/// own).
#[test]
fn the_length_cap_ends_a_session_in_its_finale() {
    let item = item("FINRET");
    let (app, _, _) = play_capped(&item, 10, &script(&item), 400);
    assert_eq!(app.mode(), &Mode::Ended(Ending::TicCap));
    assert_eq!(app.recorder().len(), 400);
    let began = finale_tic(&item, 0).expect("a finale");
    assert_eq!(
        app.session_summary().expect("a session"),
        format!(
            "session: game mode retail (forced by --game-mode), started at E1M8 skill 2, ended in \
             the finale (after E1M8) after 400 tics; the finale began at session tic {began}, its \
             art screen had not begun; at the session length cap"
        )
    );
}
