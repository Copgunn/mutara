//! Two rules of the single level on the vanilla profile, over the committed synthetic items: the
//! reader of its captures reads each one the items reach, and a tic that asks for the exit and the
//! reborn keeps both requests.
mod wire25;

use doom_sim::demo::parse_demo_episode;
use doom_sim::{Diagnostic, DiagnosticLimits, LevelExit, Skill, TicCommand};
use std::path::{Path, PathBuf};

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/reference")
}

/// The map a demo starts, its number and skill, and its commands.
fn item(wad: &str, lmp: &str) -> (doom_map::Map, u8, Skill, Vec<TicCommand>) {
    let read = |p: &str| std::fs::read(reference().join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let (header, demo) = parse_demo_episode(&read(lmp)).expect("a demo");
    let bytes = read(wad);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("a WAD");
    let name = format!("E1M{}", header.map);
    let map = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default());
    let skill = match header.skill {
        2 => Skill::Medium,
        3 => Skill::Hard,
        s => panic!("{lmp}: skill {s}"),
    };
    (map.expect("a map"), header.map, skill, demo.commands)
}

/// Every capture of the 64 items of the genuine sound streams and of the truncated `THINGS` lump
/// (p_setup.c:317-337) is read back and encodes to the same bytes; `wire25::ITEMS` is every stream.
#[test]
fn the_reader_reads_every_capture_of_the_synthetic_items() {
    let streams = std::fs::read_dir(reference().join("m5c_sound")).expect("the streams");
    let mut streams: Vec<String> = streams
        .map(|f| {
            f.expect("a file")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .collect();
    streams.sort_unstable();
    let mut names = wire25::ITEMS.map(|i| format!("{}.sound", i.0));
    names.sort_unstable();
    assert_eq!(streams, names);
    let truncated = ("TRUNC", "m5c_t4/truncate.wad", "m5c_t4/TRUNC.lmp");
    let mut captures = 0;
    for (name, wad, lmp) in wire25::ITEMS.into_iter().chain([truncated]) {
        let (map, number, skill, commands) = item(wad, lmp);
        let limits = DiagnosticLimits::default();
        let run = wire25::run_alone(&map, number, skill, &commands, |tic, s| {
            let bytes = s.snapshot().canonical_bytes();
            let read = Diagnostic::decode_episode2_v4(&bytes, limits);
            let read = read.unwrap_or_else(|e| panic!("{name} capture {tic}: {e:?}"));
            assert!(read.encode(limits).as_ref() == Ok(&bytes), "{name} {tic}");
        });
        captures += run.expect(name).captures;
    }
    assert_eq!(captures, 23_069);
}

/// A dead player's body crosses the exit in the tic in which he asks for the reborn: the genuine
/// row of tic 131 has `ga_completed` (6) and `PST_REBORN` (2), and `G_Ticker` runs the reborn first
/// (g_game.c:611-613, 924-932). The single level runs neither: both requests are kept and the next
/// `advance` names the exit.
#[test]
fn an_exit_and_a_reborn_of_one_tic_are_both_kept_and_the_exit_is_named() {
    let text = std::fs::read_to_string(reference().join("m6a_session/USEAT131.session"));
    let text = text.expect("the genuine rows");
    let row = |kind: &str| -> Vec<&str> {
        let row = text
            .lines()
            .find(|l| l.starts_with(&format!("{kind},131,")));
        row.expect("the row").split(',').collect()
    };
    assert_eq!((row("G")[3], row("C")[2]), ("6", "2"));
    let (map, number, skill, commands) = item("m6a_wads/rbx.wad", "m6a_scripts/USEAT131.lmp");
    let mut requests = Vec::new();
    let run = wire25::run_alone(&map, number, skill, &commands, |_, s| {
        requests.push((
            s.level_exit_request(),
            s.level_finish().expect("a player").reborn,
        ));
    });
    let run = run.expect("the level");
    assert_eq!(run.refused, Some((133, "LevelExited".into())));
    let (last, before) = requests.split_last().expect("captures");
    assert_eq!(
        (*last, before.len()),
        ((Some(LevelExit::Normal), true), 132)
    );
    assert!(before.iter().all(|r| *r == (None, false)));
}
