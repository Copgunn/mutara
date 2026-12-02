//! What wire 30's load does with each map of an episode, for the M7a load probe
//! (local only: it reads the IWAD; pull request 2, step 9). Counts and refusal
//! names only.
//!
//! `episode2_wire30_admission --wad <iwad> [--episode N]` parses `E<N>M1` to
//! `E<N>M9` with the default map limits and loads each on skills 0 to 4, in the
//! registered and the retail game mode, through
//! `Simulation::original_player_episode2_v1_level_at` as a new game, with the
//! IWAD's `TEXTURE1` and `TEXTURE2` as the texture table (`R_InitTextures`,
//! r_data.c). It prints `A,map,skill,mode,loads` or
//! `A,map,skill,mode,refused,<the error's Debug text>`, then per map the counts
//! two load rules of ruling K8 read: `K,map,flag_bits,<lines with a flag bit of
//! 9 to 15>` and `K,map,reusable_switches,<lines with special 46, 61, 62, 63 or
//! 70>` (the landings' fit is `tools/iwad_counts.py --spawn-fit`'s). No episode
//! is a simulation input: the map number given is
//! the map's number within its episode. Without `--wad` it prints its usage and
//! exits successfully.

use doom_sim::{
    GameMode, GameParameters, LevelStart, MapContextOptions, Simulation, Skill, TextureHeights,
};
use std::{error::Error, path::PathBuf};

const USAGE: &str = "usage: episode2_wire30_admission --wad <iwad> [--episode N]";
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

/// `TEXTURE1` then `TEXTURE2`: each texture's name and `maptexture_t` height.
fn textures(wad: &doom_wad::Wad) -> TextureHeights {
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for name in ["TEXTURE1", "TEXTURE2"] {
        let Some(lump) = wad.find(name).and_then(|i| wad.data(i)) else {
            continue;
        };
        for k in 0..word(lump, 0) as usize {
            let at = word(lump, 4 + 4 * k) as usize;
            let name: [u8; 8] = lump[at..at + 8].try_into().unwrap();
            out.push((name, i16::from_le_bytes([lump[at + 14], lump[at + 15]])));
        }
    }
    out
}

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
    let table = textures(&wad);
    for map in 1..=9_u8 {
        let name = format!("E{episode}M{map}");
        let parsed = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default());
        for (mode, label) in [
            (GameMode::Registered, "registered"),
            (GameMode::Retail, "retail"),
        ] {
            for (number, skill) in SKILLS.into_iter().enumerate() {
                let result = match &parsed {
                    Err(e) => Err(format!("map {e:?}")),
                    Ok(m) => Simulation::original_player_episode2_v1_level_at(
                        m.clone(),
                        map,
                        skill,
                        GameParameters::default(),
                        table.clone(),
                        mode,
                        MapContextOptions::default(),
                        LevelStart::NewGame,
                        0,
                    )
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}")),
                };
                match result {
                    Ok(()) => println!("A,{name},{number},{label},loads"),
                    Err(e) => println!("A,{name},{number},{label},refused,{e}"),
                }
            }
        }
        let Ok(m) = &parsed else { continue };
        let lines = m.linedefs();
        let flags = lines.iter().filter(|l| l.flags & 0xfe00 != 0).count();
        let switches = lines
            .iter()
            .filter(|l| matches!(l.special, 46 | 61 | 62 | 63 | 70))
            .count();
        println!("K,{name},flag_bits,{flags}");
        println!("K,{name},reusable_switches,{switches}");
    }
    Ok(())
}
