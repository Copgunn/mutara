//! Plays one wire 30 item (a synthetic Episode 2 room and its demo) and writes the
//! simulation's canonical DSIM46 bytes after every tic, for
//! `tools/media/wire30_readme_recording.py`. No IWAD is read.
//!
//! `wire30_item_run --wad W [--wad W ...] --demo D.lmp --mode registered|retail --out DIR [--tics N]`
//! The first WAD holds the map `E2M<n>` (`n` is the demo header's map); the texture table is
//! `R_InitTextures`' over all WADs in order (the last TEXTURE1 and TEXTURE2). The demo names
//! episode 2; the commands are read with the wire 29 reader from a copy whose episode byte is 1
//! (decision J12). `DIR/tic_00000.bin` is the loaded level, `tic_<j>.bin` the state after tic `j`.

use doom_sim::{
    GameMode, LevelStart, MapContextOptions, Simulation, Skill, TextureHeights, TicCommand, demo,
};
use std::{error::Error, path::PathBuf};

fn textures(wads: &[doom_wad::Wad]) -> TextureHeights {
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for name in ["TEXTURE1", "TEXTURE2"] {
        let Some(lump) = wads
            .iter()
            .rev()
            .find_map(|w| w.find(name).and_then(|i| w.data(i)))
        else {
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
    let (mut wads, mut demo_path, mut out, mut tics) = (Vec::new(), None, None, usize::MAX);
    let mut mode = GameMode::Registered;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--wad" => wads.push(std::fs::read(value()?)?),
            "--demo" => demo_path = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--tics" => tics = value()?.parse()?,
            "--mode" => {
                mode = match value()?.as_str() {
                    "registered" => GameMode::Registered,
                    "retail" => GameMode::Retail,
                    m => return Err(format!("mode {m}").into()),
                }
            }
            _ => return Err(format!("unknown option {a}").into()),
        }
    }
    let (Some(demo_path), Some(out)) = (demo_path, out) else {
        return Err(
            "usage: wire30_item_run --wad W [--wad W ...] --demo D --mode M --out DIR".into(),
        );
    };
    let parsed: Vec<_> = wads
        .iter()
        .map(|b| doom_wad::Wad::parse(b, doom_wad::Limits::default()).map_err(|e| format!("{e:?}")))
        .collect::<Result<_, _>>()?;
    let mut lmp = std::fs::read(demo_path)?;
    let map = lmp[3];
    if lmp[2] != 2 {
        return Err("the demo must name episode 2".into());
    }
    lmp[2] = 1;
    let (header, parsed_demo) =
        demo::parse_demo_episode1_v4(&lmp, map).map_err(|e| format!("{e:?}"))?;
    let skill = [
        Skill::Baby,
        Skill::Easy,
        Skill::Medium,
        Skill::Hard,
        Skill::Nightmare,
    ][usize::from(header.skill)];
    let m = doom_map::Map::from_wad(
        &parsed[0],
        &format!("E2M{map}"),
        doom_map::MapLimits::default(),
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut sim = Simulation::original_player_episode2_v1_level_at(
        m,
        map,
        skill,
        header.parameters,
        textures(&parsed),
        mode,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .map_err(|e| format!("{e:?}"))?;
    std::fs::create_dir_all(&out)?;
    let write = |j: usize, s: &Simulation| {
        std::fs::write(
            out.join(format!("tic_{j:05}.bin")),
            s.snapshot().canonical_bytes(),
        )
    };
    write(0, &sim)?;
    let none = TicCommand::default();
    for (j, c) in parsed_demo.commands.iter().take(tics).enumerate() {
        sim.advance([*c, none, none, none])
            .map_err(|e| format!("tic {j}: {e:?}"))?;
        write(j + 1, &sim)?;
    }
    Ok(())
}
