//! Simulation-only timing companion to `player_level_run` (M4a, H12).
//!
//! The same public setup and demo commands run without per-tic snapshots,
//! hashing or I/O. Only successful `Simulation::advance` calls contribute to
//! `advance_ns`; a refused call has its own duration. Final capture/hash work,
//! parsing, admission and spawning are outside the interval. Clock overhead is
//! reported, not subtracted. This is a developer measurement, not a time gate.
//!
//! `--policy 33` builds the level as doom-game's episode session builds it
//! under `PlayerMonstersEpisode2V4` (`Simulation::original_player_episode2_v4_level_at`),
//! from a new game, with the WAD's texture table and the game mode that session
//! declares for it; the timing loop, the output line and the projection are the
//! same as under every other policy.
use doom_sim::{
    GameMode, LevelStart, MapContextOptions, PlayerSlot, Simulation, Skill, Snapshot,
    TextureHeights, TicCommand, WeaponInventory,
    demo::{Demo, parse_demo, parse_demo_episode, parse_demo_episode1, parse_demo_episode1_v2},
};
use std::{error::Error, fs, hint::black_box, path::PathBuf, time::Instant};

type HostResult<T> = Result<T, Box<dyn Error>>;
const USAGE: &str = "player_level_advance --wad PATH --map E1Mn --demo PATH \
    [--policy level|episode1|episode1v2|33] (wire 22 default, wire 23 episode1, wire 24 \
    episode1v2: skill 2 or 3 from the demo header; 33: the episode session's level, any \
    skill); no captures";
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

#[derive(Default)]
struct Args {
    wad: Option<PathBuf>,
    demo: Option<PathBuf>,
    map: String,
    episode1: bool,
    v2: bool,
    episode_session: bool,
}

fn args() -> HostResult<Option<Args>> {
    let mut args = Args {
        map: "E1M1".into(),
        ..Args::default()
    };
    let mut input = std::env::args().skip(1);
    while let Some(flag) = input.next() {
        match flag.as_str() {
            "--wad" => args.wad = Some(input.next().ok_or(USAGE)?.into()),
            "--demo" => args.demo = Some(input.next().ok_or(USAGE)?.into()),
            "--map" => args.map = input.next().ok_or(USAGE)?,
            "--policy" => {
                (args.episode1, args.v2, args.episode_session) = match input.next().as_deref() {
                    Some("episode1") => (true, false, false),
                    Some("episode1v2") => (true, true, false),
                    Some("level") => (false, false, false),
                    Some("33") => (false, false, true),
                    _ => return Err(USAGE.into()),
                };
            }
            "--help" => return Ok(None),
            _ => return Err(USAGE.into()),
        }
    }
    Ok(args.wad.is_some().then_some(args))
}

// The C comparator's projection (level_compare.py::stripped), after timing.
fn stripped(snapshot: &Snapshot) -> Vec<u8> {
    let fields: Vec<_> = snapshot
        .fields()
        .filter(|field| !field.path().starts_with("map.") && !field.path().starts_with("events."))
        .collect();
    let mut bytes = b"DSIM".to_vec();
    bytes.extend(snapshot.version().to_le_bytes());
    bytes.extend((fields.len() as u64).to_le_bytes());
    for field in fields {
        bytes.extend((field.path().len() as u32).to_le_bytes());
        bytes.extend(field.path().as_bytes());
        bytes.extend((field.value().len() as u64).to_le_bytes());
        bytes.extend(field.value());
    }
    bytes
}

/// `TEXTURE1` then `TEXTURE2`, each texture's name and `maptexture_t` height in
/// `numtextures` order (`R_InitTextures`, r_data.c:462-472; `maptexture_t`,
/// r_data.c:84-93): the table the episode session reads from its renderer's
/// resources.
fn textures(wad: &doom_wad::Wad) -> HostResult<TextureHeights> {
    let word = |b: &[u8], at: usize| -> HostResult<usize> {
        let bytes = b.get(at..at + 4).ok_or("texture lump truncated")?;
        Ok(usize::try_from(i32::from_le_bytes(bytes.try_into()?))?)
    };
    let mut out = Vec::new();
    for name in ["TEXTURE1", "TEXTURE2"] {
        let Some(lump) = wad.find(name).and_then(|i| wad.data(i)) else {
            continue;
        };
        for k in 0..word(lump, 0)? {
            let at = word(lump, 4 + 4 * k)?;
            let def = lump.get(at..at + 16).ok_or("texture lump truncated")?;
            out.push((def[..8].try_into()?, i16::from_le_bytes([def[14], def[15]])));
        }
    }
    Ok(out)
}

/// The level and commands of `--policy 33`. The game mode is the one doom-game's
/// episode session declares for a WAD (`probe_game_mode`; linuxdoom itself tests
/// file names only, d_main.c:563-717): retail when the WAD has a lump named
/// exactly `E4M1`, registered otherwise. The demo is read as that session reads
/// one (`parse_demo_episode`): `G_DoPlayDemo` takes the skill, episode, map,
/// `respawnparm` and `fastparm` bytes (g_game.c:1596-1601) and starts the game
/// through `G_InitNew` (g_game.c:1615), whose clamps in the mode decide the
/// skill, episode and map played (g_game.c:1379-1412). That start must be the
/// level named by `--map`.
fn episode_session_level(
    wad: &doom_wad::Wad,
    map_name: &str,
    demo_bytes: &[u8],
) -> HostResult<(Simulation, Demo)> {
    let mode = if wad.find("E4M1").is_some() {
        GameMode::Retail
    } else {
        GameMode::Registered
    };
    let (header, demo) = parse_demo_episode(demo_bytes)?;
    let start = header.start(mode);
    if map_name != format!("E{}M{}", start.episode, start.map) {
        return Err(format!(
            "33: the demo starts on E{}M{}, not {map_name}",
            start.episode, start.map
        )
        .into());
    }
    let map = doom_map::Map::from_wad(wad, map_name, doom_map::MapLimits::default())?;
    let simulation = Simulation::original_player_episode2_v4_level_at(
        map,
        start.episode,
        start.map,
        SKILLS[usize::from(start.skill)],
        header.parameters,
        textures(wad)?,
        mode,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .map_err(|e| format!("33: the level load is refused: {e:?}"))?;
    Ok((simulation, demo))
}

fn main() -> HostResult<()> {
    let Some(args) = args()? else {
        println!("{USAGE}");
        return Ok(());
    };
    let demo_bytes = fs::read(args.demo.ok_or(USAGE)?)?;
    if args.episode_session {
        let bytes = fs::read(args.wad.ok_or(USAGE)?)?;
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default())?;
        let (simulation, demo) = episode_session_level(&wad, &args.map, &demo_bytes)?;
        doom_sim::take_level_run_stats();
        return timed(simulation, &demo);
    }
    let number = match args.map.as_bytes() {
        [b'E', b'1', b'M', number @ b'1'..=b'9'] => number - b'0',
        _ if args.episode1 => return Err("episode1 needs E1M1..E1M9".into()),
        _ => 0,
    };
    let mut skill = Skill::Medium;
    let demo = if args.v2 {
        let (header, demo) = parse_demo_episode1_v2(&demo_bytes, number)?;
        // The reader admits skill bytes 2 and 3 only (M4b decision I4).
        skill = match header.skill {
            2 => Skill::Medium,
            3 => Skill::Hard,
            other => return Err(format!("episode1v2: skill {other} is not admitted").into()),
        };
        demo
    } else if args.episode1 {
        parse_demo_episode1(&demo_bytes, number)?.1
    } else {
        parse_demo(&demo_bytes)?
    };
    let bytes = fs::read(args.wad.ok_or(USAGE)?)?;
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default())?;
    let map = doom_map::Map::from_wad(&wad, &args.map, doom_map::MapLimits::default())?;
    let mut simulation = if args.v2 {
        Simulation::original_player_episode1_v2_map(
            map,
            number,
            skill,
            MapContextOptions::default(),
        )?
    } else if args.episode1 {
        Simulation::original_player_episode1_map(map, MapContextOptions::default())?
    } else {
        Simulation::original_player_level_map(map, MapContextOptions::default())?
    };
    simulation.spawn_map_things()?;
    simulation.initialize_player_weapons(PlayerSlot::One, WeaponInventory::default())?;
    simulation.spawn_level_specials()?;
    doom_sim::take_level_run_stats();
    timed(simulation, &demo)
}

/// Plays `demo`'s commands, timing each `Simulation::advance`, then prints the
/// result line.
fn timed(mut simulation: Simulation, demo: &Demo) -> HostResult<()> {
    let mut clocks = [0u128; 1001];
    for clock in &mut clocks {
        *clock = Instant::now().elapsed().as_nanos();
    }
    clocks.sort_unstable();
    let (mut admitted, mut advance_ns, mut refused_ns, mut refused_at) =
        (0usize, 0u128, 0u128, None);
    let loop_start = Instant::now();
    for (index, command) in demo.commands.iter().enumerate() {
        let commands = black_box([
            *command,
            TicCommand::default(),
            TicCommand::default(),
            TicCommand::default(),
        ]);
        let start = Instant::now();
        let result = black_box(simulation.advance(commands));
        let elapsed = start.elapsed().as_nanos();
        if result.is_err() {
            refused_ns = elapsed;
            refused_at = Some(index + 1);
            break;
        }
        advance_ns += elapsed;
        admitted += 1;
    }
    let loop_ns = loop_start.elapsed().as_nanos();
    let snapshot = simulation.snapshot();
    let refused_at = refused_at.map_or_else(|| "null".into(), |tic| tic.to_string());
    println!(
        "{{\"commands\":{},\"admitted\":{admitted},\"refused_at\":{refused_at},\
        \"advance_ns\":{advance_ns},\"refused_ns\":{refused_ns},\"loop_ns\":{loop_ns},\
        \"clock_floor_ns\":{},\"clock_median_ns\":{},\"final_tic\":{},\
        \"final_fnv\":\"{:016x}\",\"final_sha_stripped\":\"{}\"}}",
        demo.commands.len(),
        clocks[0],
        clocks[clocks.len() / 2],
        snapshot.tic(),
        snapshot.digest(),
        doom_test_evidence::sha256(&stripped(&snapshot)),
    );
    Ok(())
}
