//! Recordings of Episode 1 or 2 through the session doom-play runs, against the genuine engine's
//! streams that `tools/local/episode_session_real.py` writes (local only, never in CI).
//! `M7A_PLAY_CHECK` names the directory: `m7a_session.txt` (an I and L rows per recording), the
//! streams and DSIM48 digests under `m7a_session/` (the E2 stream with the X row of
//! `tools/reference/demo_end_state.py`), the WADs in `m7a_play_check.wads` and the demos under
//! `demos/`. Without it, or with no recording to drive, the checks fail. The lines printed are the
//! ones that tool and `tools/local/m7a_play_check.py` read. The harness is `mod.rs`.
#[path = "mod.rs"]
mod episode_session;

use doom_game::app::Mode;
use doom_game::input::keys::{KEY_LEFTARROW, KEY_PAUSE, KEY_RCTRL, KEY_RIGHTARROW, KEY_UPARROW};
use doom_game::session::SessionMode;
use doom_render::{SCREENHEIGHT, SCREENWIDTH};
use doom_sim::{GameParameters, Snapshot};
use doom_test_evidence::sha256;
use episode_session::table::int;
use episode_session::{
    Compared, Drive, GoldenFrame, Opts, Suite, compare_pixels, digest_with, drive, episode_2_app,
    golden, inputs, one_tic, read_frames,
};
use std::borrow::Cow;
use std::path::Path;

/// The play-check directory's digests are over the DSIM48 encoding, which differs from a DSIM49
/// capture's in the version word and in two values: `profile`, which is 32 there and 33 here, and
/// `context.schema`. The digest is taken with these two values in place of the capture's, which must
/// be DSIM49's; every other field is compared as the capture holds it.
const DSIM48_PROFILE: [u8; 4] = 32_u32.to_le_bytes();
const DSIM48_CONTEXT_SCHEMA: &[u8] = b"PLAYER-MONSTERS-EPISODE2-3-v1";

fn dsim48(s: &Snapshot) -> String {
    assert_eq!(s.version(), 49, "a DSIM49 capture");
    digest_with(s, 48, |path, value| match path {
        "profile" => {
            assert_eq!(value, 33_u32.to_le_bytes(), "a DSIM49 profile");
            Cow::Owned(DSIM48_PROFILE.to_vec())
        }
        "context.schema" => {
            assert_eq!(value, b"PLAYER-MONSTERS-EPISODE2-4-v1");
            Cow::Borrowed(DSIM48_CONTEXT_SCHEMA)
        }
        _ => Cow::Borrowed(value),
    })
}

const SUITE: Suite = Suite {
    root: || inputs("M7A_PLAY_CHECK"),
    index: "m7a_session.txt",
    streams: "m7a_session",
    captures: ("m7a_session", "dsim48"),
    digest: dsim48,
    files: |name| {
        let wads = SUITE.read("m7a_play_check.wads");
        let own = |l: &str| l.strip_prefix(&format!("{name},")).map(Into::into);
        let demo = inputs("M7A_PLAY_CHECK").join(format!("demos/{name}.lmp"));
        (wads.lines().filter_map(own).collect(), demo)
    },
    demo_end: true,
    unrendered: &[],
};

/// The recordings' names; fails when nothing can be compared.
fn recordings() -> Vec<String> {
    assert!(
        std::env::var_os("M7A_PLAY_CHECK").is_some(),
        "nothing was compared: M7A_PLAY_CHECK is not set; run tools/local/episode_session_real.py, \
         which sets it to each recording's play-check directory"
    );
    let rows = SUITE.index_rows();
    rows.of("I").iter().map(|i| i["item"].clone()).collect()
}

/// The first difference by tic of a recording's streams, its refusal and `counts` (what, compared,
/// genuine), or `equal`.
fn first(d: &Drive, counts: &[(&str, usize, usize)]) -> String {
    let mut diff: Vec<(i64, String)> = (d.first.iter())
        .map(|(k, (t, w))| (*t, format!("{k} at {t}: {w}")))
        .collect();
    let differ = counts.iter().filter(|c| c.1 != c.2);
    diff.extend(differ.map(|(what, got, want)| (i64::MAX, format!("{what} {got} genuine {want}"))));
    let refused = d.refusal.as_ref();
    diff.extend(refused.map(|(t, w)| (*t as i64, format!("refused at {t}: {w:?}"))));
    diff.into_iter().min().map_or("equal".into(), |d| d.1)
}

/// Each recording at screen size 10: a line `PLAYCHECK,item,tics,session rows,captures,frames,
/// frames masked,frames undefined,sound rows,E2 rows,paused frames,first difference` (by tic, or
/// `equal`), then `PLAYCHECKTOTAL,recordings,tics,ends` (the demo's ends whose left state is equal).
#[test]
#[ignore = "local only: M7A_PLAY_CHECK (tools/local/episode_session_real.py); fails without it"]
fn play_check_recordings_equal_the_genuine_engine() {
    let (mut total, mut failed) = ([0; 3], 0);
    for name in recordings() {
        let name = name.as_str();
        let d = drive(&SUITE, name, &Opts::default());
        let g = golden(&SUITE, name, 10);
        let tics = usize::try_from(int(&SUITE.index_row(name), "tics")).unwrap();
        let frames = g.frames.as_ref().map_or(0, |f| f.len());
        let counts = [
            ("tics", d.tics, tics),
            ("captures", d.captures, SUITE.seen_captures(name)),
            ("sound rows", d.sound_rows, g.sound_rows),
            ("frames", d.frames + d.frames_undefined, frames),
            ("E2 rows", d.e2_rows, g.e2.len()),
            ("paused frames", d.paused_frames, g.paused_frames()),
        ];
        let first = first(&d, &counts);
        println!(
            "PLAYCHECK,{name},{},{},{},{},{},{},{},{},{},{first}",
            d.tics,
            d.session_rows,
            d.captures,
            d.frames,
            d.frames_masked,
            d.frames_undefined,
            d.sound_rows,
            d.e2_rows,
            d.paused_frames
        );
        failed += usize::from(first != "equal");
        total = [total[0] + 1, total[1] + d.tics, total[2] + d.end_rows];
    }
    println!("PLAYCHECKTOTAL,{},{},{}", total[0], total[1], total[2]);
    assert!(
        total[0] > 0,
        "nothing was compared: no recording in the play-check directory"
    );
    assert_eq!(failed, 0, "recordings differing from the genuine engine");
}

/// Each recording whose genuine frames at screen size 11 the directory holds, at that size: a line
/// `PLAYCHECK11,item,tics,frames,frames masked,frames undefined,first difference`, then
/// `PLAYCHECK11TOTAL,recordings,tics`.
#[test]
#[ignore = "local only: M7A_PLAY_CHECK (tools/local/episode_session_real.py); fails without it"]
fn play_check_recordings_at_screen_size_11_equal_the_genuine_engine() {
    let (mut total, mut failed) = ([0; 2], 0);
    for name in recordings() {
        let name = name.as_str();
        if !SUITE.has_stream(&format!("{name}.sb11.frames")) {
            continue;
        }
        let o = Opts {
            sb: 11,
            ..Opts::default()
        };
        let d = drive(&SUITE, name, &o);
        let frames = read_frames(&SUITE, name, 11).map_or(0, |f| f.len());
        let first = first(&d, &[("frames", d.frames + d.frames_undefined, frames)]);
        let (m, u) = (d.frames_masked, d.frames_undefined);
        println!("PLAYCHECK11,{name},{},{},{m},{u},{first}", d.tics, d.frames);
        failed += usize::from(first != "equal");
        total = [total[0] + 1, total[1] + d.tics];
    }
    println!("PLAYCHECK11TOTAL,{},{}", total[0], total[1]);
    assert!(
        total[0] > 0,
        "nothing was compared: no recording with frames at screen size 11"
    );
    assert_eq!(failed, 0, "recordings differing at screen size 11");
}

/// A scripted Episode 2 session recorded through the app as doom-play records it, for
/// `tools/local/m7a_play_check.py` (`M7A_RECORD` is `DIR,MODE,MAP,SKILL,TICS,WAD[,WAD..]`; fails
/// without it): the up arrow held with turns, a shot, a use and a pause of ten tics, the demo
/// written to DIR under the app's name; the line `RECORDED,name,tics,mode`.
#[test]
#[ignore = "local only: M7A_RECORD (tools/local/m7a_play_check.py); fails without it"]
fn record_a_scripted_episode_session() {
    let spec = std::env::var("M7A_RECORD").expect("M7A_RECORD is not set: nothing recorded");
    let f: Vec<&str> = spec.split(',').collect();
    let mode = match f[1] {
        "retail" => SessionMode::Retail,
        _ => SessionMode::Registered,
    };
    let [map, skill] = [f[2], f[3]].map(|v| v.parse::<u8>().expect("a number"));
    let tics: u64 = f[4].parse().expect("tics");
    let files: Vec<Vec<u8>> = f[5..].iter().map(|p| std::fs::read(p).expect(p)).collect();
    let (mut app, mut host) = episode_2_app(&files, mode, map, skill, GameParameters::default());
    // (tic, key, down) in tic order; the pause pressed twice.
    let script = [
        (0, KEY_UPARROW, true),
        (60, KEY_RIGHTARROW, true),
        (72, KEY_RIGHTARROW, false),
        (100, KEY_RCTRL, true),
        (104, KEY_RCTRL, false),
        (120, KEY_PAUSE, true),
        (121, KEY_PAUSE, false),
        (130, KEY_PAUSE, true),
        (131, KEY_PAUSE, false),
        (150, KEY_LEFTARROW, true),
        (170, KEY_LEFTARROW, false),
        (200, b' ', true),
        (202, b' ', false),
        (240, KEY_UPARROW, false),
    ];
    while app.mode() == &Mode::Playing && app.tic() < tics {
        let t = app.tic();
        for &(_, key, down) in script.iter().filter(|s| s.0 == t) {
            app.key(key, down, &mut host);
        }
        one_tic(&mut app, &mut host);
    }
    let mode = format!("{:?}", app.mode());
    app.quit(&mut host);
    let (name, bytes) = host.saved.last().expect("a demo").clone();
    std::fs::write(Path::new(f[0]).join(&name), &bytes).expect("written");
    let tics = app.recorder().commands().len();
    println!("RECORDED,{name},{tics},{mode}");
}

/// The comparison of a frame with flagged columns of undefined reads, which only real maps reach:
/// the right masked digest is `Masked`; a wrong one, a digest other than `undefined` beside it, and
/// columns the port does not flag are differences.
#[test]
fn the_masked_digest_comparison_can_fail() {
    let mut px = vec![7u8; SCREENWIDTH * SCREENHEIGHT];
    px[5] = 9;
    let mut zeroed = px.clone();
    (0..SCREENHEIGHT).for_each(|y| zeroed[y * SCREENWIDTH + 5] = 0);
    let gf = |sha256: &str, masked| GoldenFrame {
        sha256: sha256.into(),
        masked,
        flagged: vec![5],
        ..GoldenFrame::default()
    };
    let right = gf("undefined", sha256(&zeroed));
    let compare =
        |g: &GoldenFrame, flagged: &[u16], unknown| compare_pixels(g, &px, flagged, unknown);
    assert_eq!(compare(&right, &[5], false), Ok(Compared::Masked));
    assert!(compare(&gf("undefined", sha256(&px)), &[5], false).is_err());
    assert!(compare(&gf(&sha256(&px), sha256(&zeroed)), &[5], false).is_err());
    assert!(compare(&right, &[], false).is_err());
    assert_eq!(compare(&right, &[5], true), Ok(Compared::Undefined));
}
