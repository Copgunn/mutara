//! What today's wire 29 load does with each map of an episode, for
//! `tools/local/episode2_census.py` (local only: it reads the IWAD; Episode 2
//! phase 1, Part A item 3).
//!
//! `episode2_admission --wad <iwad> [--episode N]` parses `E<N>M1` to `E<N>M9`
//! with the default map limits and loads each on skills 0 to 4 through
//! `Simulation::original_player_episode1_v7_level_at`, the constructor the
//! session and `wire29_real` use, as a new game. It prints one line per pair:
//! `A,map,skill,loads` or `A,map,skill,refused,<the error's Debug text>`. The
//! map number given to the constructor is the map's number within its episode;
//! wire 29 knows Episode 1 only, so a load that succeeds here says the map passes
//! every load-time check, not that the session can play it. Nothing of the map
//! is printed but the refusal's own text. Without `--wad` it prints its usage and
//! exits successfully.

use doom_sim::{GameParameters, LevelStart, MapContextOptions, Simulation, Skill};
use std::{error::Error, path::PathBuf};

const USAGE: &str = "usage: episode2_admission --wad <iwad> [--episode N]";
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (mut wad, mut episode) = (None::<PathBuf>, 2_u8);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--wad" => wad = Some(PathBuf::from(value()?)),
            "--episode" => episode = value()?.parse()?,
            _ => return Err(format!("unknown option {a}\n{USAGE}").into()),
        }
    }
    let Some(wad) = wad else {
        println!("{USAGE}");
        return Ok(());
    };
    let bytes = std::fs::read(wad)?;
    let wad =
        doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).map_err(|e| format!("{e:?}"))?;
    for map in 1..=9_u8 {
        let name = format!("E{episode}M{map}");
        let parsed = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default());
        for (number, skill) in SKILLS.into_iter().enumerate() {
            let result = match &parsed {
                Err(e) => Err(format!("map {e:?}")),
                Ok(m) => Simulation::original_player_episode1_v7_level_at(
                    m.clone(),
                    map,
                    skill,
                    GameParameters::default(),
                    MapContextOptions::default(),
                    LevelStart::NewGame,
                    0,
                )
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
            };
            match result {
                Ok(()) => println!("A,{name},{number},loads"),
                Err(e) => println!("A,{name},{number},refused,{e}"),
            }
        }
    }
    Ok(())
}
