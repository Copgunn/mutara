//! Frames of a synthetic Episode 2 monster item as the Rust display draws them: the item's demo
//! is played through the Episode 2 monster policy (`Simulation::original_player_episode2_v3_level_at`)
//! and each tic is observed and drawn at screen size 10 by [`Display`], over the item's own WADs
//! (our generated maps and graphics; no IWAD). It writes the 64,000 palette indices of each frame
//! to `DIR/frame_NNNNN.raw` and a line per tic to `DIR/readout.txt`:
//! `tic palette face health exit cyber_health cyber_state` (`exit` is 1 once the level's exit
//! has been requested; the last two are the health and state name of the Cyberdemon in the
//! lowest occupied slot, -1 and `-` when there is none).
//!
//! No genuine-engine frame stream exists for these items, so the frames are not compared with
//! the original's: this is a picture of the Rust display, not evidence of equality. The sound
//! draws of the tic are not modelled (the display's default contract), so the status bar's
//! random-number index is not the original's.
//!
//! With `--policy 33` the item is played under policy 33
//! (`original_player_episode2_v4_level_at`) and each readout line ends with the gameplay random
//! index (`rng.gameplay`) after the tic; without it the output is unchanged.
//!
//! ```sh
//! WIRE32_INPUTS=DIR cargo run -p doom-render --release --example wire32_frames -- \
//!     --lmp CYBVOLL --map 4 --skill 3 --mode registered --wads a.wad,b.wad --out OUT
//! ```
//!
//! `tools/media/wire32_readme_visual.py` drives it.
use doom_render::{Display, DisplayConfig, GameMode, Level, LumpDirectory, Resources};
use doom_sim::identity::{OriginalActorType, OriginalState};
use doom_sim::{LevelStart, MapContextOptions, SimError, Simulation, Skill, TicCommand};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

fn usage() -> ! {
    eprintln!(
        "usage: WIRE32_INPUTS=DIR wire32_frames --lmp NAME --map N --skill 0-4 \
         --mode registered|retail --wads A,B,... --out DIR"
    );
    std::process::exit(2);
}

fn main() {
    let (mut lmp, mut map, mut skill, mut mode, mut wads, mut out) =
        (None, None, None, None, None, None);
    let mut policy33 = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| usage());
        match a.as_str() {
            "--lmp" => lmp = Some(value()),
            "--map" => map = Some(value().parse::<u8>().unwrap_or_else(|_| usage())),
            "--skill" => skill = Some(value().parse::<usize>().unwrap_or_else(|_| usage())),
            "--mode" => mode = Some(value()),
            "--wads" => wads = Some(value()),
            "--out" => out = Some(PathBuf::from(value())),
            "--policy" => policy33 = value() == "33",
            _ => usage(),
        }
    }
    let (Some(lmp), Some(map_no), Some(skill), Some(mode), Some(wads), Some(out)) =
        (lmp, map, skill, mode, wads, out)
    else {
        usage()
    };
    let inputs = PathBuf::from(std::env::var_os("WIRE32_INPUTS").unwrap_or_else(|| usage()));
    let read = |name: &str| {
        let path = if name.starts_with("tests/") {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(name)
        } else {
            inputs.join(name)
        };
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let (game_mode, sim_mode) = match mode.as_str() {
        "registered" => (GameMode::Registered, doom_sim::GameMode::Registered),
        "retail" => (GameMode::Retail, doom_sim::GameMode::Retail),
        _ => usage(),
    };
    let names: Vec<&str> = wads.split(',').collect();
    let files: Vec<Vec<u8>> = names.iter().map(|w| read(w)).collect();
    let mut lump = read(&format!("{lmp}.lmp"));
    assert_eq!((lump[2], lump[3]), (2, map_no), "{lmp}: episode 2, the map");
    let mut dir = LumpDirectory::new();
    for b in &files {
        let wad = doom_wad::Wad::parse(b, doom_wad::Limits::default()).expect("WAD");
        dir.add_wad(&wad).expect("WAD lumps");
    }
    dir.add_single_lump(&lmp, &lump).expect("demo lump");
    let mut res = Resources::load(dir, game_mode).expect("resources");
    res.select_episode2_sky(game_mode).expect("sky");
    let wad = doom_wad::Wad::parse(&files[0], doom_wad::Limits::default()).expect("WAD");
    let map =
        doom_map::Map::from_wad(&wad, &format!("E2M{map_no}"), Default::default()).expect("map");
    let level = Level::load_episode2(&res, &map).expect("level");
    lump[2] = 1;
    let (header, demo) = doom_sim::demo::parse_demo_episode1_v4(&lump, map_no).expect("demo");
    let skills = [
        Skill::Baby,
        Skill::Easy,
        Skill::Medium,
        Skill::Hard,
        Skill::Nightmare,
    ];
    let textures = res.textures.iter().map(|t| (t.name, t.height)).collect();
    let start = if policy33 {
        Simulation::original_player_episode2_v4_level_at
    } else {
        Simulation::original_player_episode2_v3_level_at
    };
    let mut sim = start(
        map,
        2,
        map_no,
        skills[skill],
        header.parameters,
        textures,
        sim_mode,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("the wire 32 level");
    let mut display = Display::new(
        Arc::new(res),
        Arc::new(level),
        DisplayConfig { screenblocks: 10 },
    )
    .expect("display");
    display.begin_level(&sim).expect("level start");
    std::fs::create_dir_all(&out).expect("--out");
    let none = TicCommand::default();
    let mut frame = doom_render::Frame::new();
    let mut readout = String::new();
    let mut exited = false;
    for (tic, c) in demo.commands.iter().enumerate() {
        match sim.advance([*c, none, none, none]) {
            Ok(_) => {}
            Err(SimError::LevelExited) => break,
            Err(e) => panic!("tic {tic}: {e:?}"),
        }
        display
            .observe_after(&sim, c, 0)
            .unwrap_or_else(|e| panic!("tic {tic}: {e:?}"));
        let f = display
            .draw(&sim, &mut frame)
            .unwrap_or_else(|e| panic!("tic {tic}: {e:?}"));
        let snapshot = sim.snapshot();
        let number = |path: &str| {
            snapshot.fields().find(|f| f.path() == path).map(|f| {
                let mut b = [0; 4];
                b[..f.value().len()].copy_from_slice(f.value());
                i32::from_le_bytes(b)
            })
        };
        let health = number("original_player.0.health").unwrap_or(0);
        let cyborg = OriginalActorType::from_name("MT_CYBORG")
            .expect("MT_CYBORG")
            .ordinal();
        let (mut cyber_health, mut cyber_state) = (-1, String::from("-"));
        for f in snapshot.fields() {
            let Some(slot) = f
                .path()
                .strip_prefix("actor.")
                .and_then(|r| r.strip_suffix(".type"))
            else {
                continue;
            };
            if u16::from_le_bytes(f.value().try_into().expect("type")) == cyborg
                && number(&format!("actor.{slot}.occupied")) == Some(1)
            {
                cyber_health = number(&format!("actor.{slot}.health")).unwrap_or(-1);
                cyber_state = number(&format!("actor.{slot}.state"))
                    .and_then(|s| OriginalState::try_from(s as u16).ok())
                    .map_or(String::from("?"), |s| s.name().to_owned());
                break;
            }
        }
        exited |= sim.level_finish().is_ok_and(|finish| finish.exit.is_some());
        std::fs::write(out.join(format!("frame_{tic:05}.raw")), frame.pixels()).expect("frame");
        write!(
            readout,
            "{tic} {} {} {health} {} {cyber_health} {cyber_state}",
            f.palette,
            f.face,
            u8::from(exited)
        )
        .expect("readout");
        if policy33 {
            write!(readout, " {}", number("rng.gameplay").unwrap_or(-1)).expect("readout");
        }
        readout.push('\n');
    }
    std::fs::write(out.join("readout.txt"), readout).expect("readout.txt");
}
