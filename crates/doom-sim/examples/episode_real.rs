//! The Episode 2 monster policy at the simulation level on one demo of a real map,
//! for `tools/local/episode_real.py` (local only on the IWAD; in CI on generated
//! synthetic maps). Explained in `docs/TESTING.md`, "The nine maps of Episode 2".
//!
//! `episode_real --wad <wad> --demo <lmp> --schedule <file> --mode registered|retail
//! [--fields K,T]` plays the demo under `PlayerMonstersEpisode2V3` from a new game on
//! the header's episode and map (bytes 2 and 3, g_game.c:1596-1598), at its skill
//! (byte 1, above 4 played as 4, g_game.c:1379-1380), `respawnparm` (byte 5) and
//! `fastparm` (byte 6), in the given game mode, with the WAD's `TEXTURE1` and
//! `TEXTURE2` as the texture table (`R_InitTextures`, r_data.c:462-472). It plays
//! one player with no deathmatch and monsters on: bytes 4, 7, 8 and 9 to 12
//! (g_game.c:1599-1606) must be 0, 0, 0 and 1, 0, 0, 0, or it exits with an error.
//! The commands end at the first 0x80 where a command starts, as
//! `G_ReadDemoTiccmd` ends the demo (g_game.c:1493). Each session tic either runs a
//! level tic or, after an exit, is an intermission tic. A reborn reloads the map
//! keeping the `P_Random` index (`G_DoReborn`, g_game.c:924-931; `M_ClearRandom` is
//! called only by `G_InitNew`, g_game.c:1414); an exit carries the player
//! (`level_finish`) with the latches of the last intermission tic
//! (`WI_checkForAccelerate`, wi_stuff.c:1470-1498) into the next map: the secret
//! exit to 9, 9 back to 4, 6, 7 or 3 in episodes 1 to 4, otherwise the next map
//! (g_game.c:1087-1109); a dead player's exit is a reborn. An exit on map 8 is the
//! victory (g_game.c:1034-1038), where the comparison ends. The one input from
//! the genuine engine is the schedule: one line `T,map` per genuine load after the
//! first, `T` the session tic at which an intermission ends. Every load starts at
//! `gametic` = its session tic.
//!
//! Prints `L,level,tic,map,kind` per level, `C,level,leveltime,digest` per capture
//! after a level tic (the state digest of `tests/reference/wire32_state.txt` over
//! DSIM48, every capture also read by `Diagnostic::decode_episode2_v3`) and one end
//! line: `E,marker,tic`, `E,victory,tic`, `E,refused,tic,error` (a refused tic, the
//! state kept, or a refused load) or `E,failed,tic,why`. `--fields LEVEL,LEVELTIME`
//! (diagnosis) also prints `F,path,hex` for every field of that capture but `map.*`.
//! `--selftest-refuse-load K` (the harness's self-test) refuses the load that would
//! start level `K` as if the load had refused, printing `E,refused,tic,Load(SelfTest)`.
//! Without `--wad` it prints its usage and exits successfully.
//!
//! `--policy 33` plays the demo under `PlayerMonstersEpisode2V4` instead, the policy of the
//! episode session (`original_player_episode2_v4_level_at`), from the start `G_InitNew`
//! makes of the header in the game mode (g_game.c:1379-1412: the skill at most 4, the
//! episode clamped to 1 to 4 in retail and 1 to 3 otherwise, the map to 1 to 9), as that
//! session's demo reader does. Each capture is read by `Diagnostic::decode_episode2_v4`,
//! and its digest is taken with policy 32's `profile` and `context.schema` put back, the
//! only values in which a DSIM49 capture differs from DSIM48, so the genuine DSIM48
//! digests are the expectation. `--policy 32` (the default) is the behaviour above.

use doom_sim::{
    CarriedStart, Diagnostic, DiagnosticLimits, GameMode, GameParameters, LevelExit, LevelStart,
    LevelStartError, MapContextOptions, PLAYER_EPISODE2_V3_CONTEXT_SCHEMA, Simulation, Skill,
    Snapshot, TextureHeights, TicCommand, demo::DemoHeaderEpisode,
};
use doom_test_evidence::sha256;
use std::{borrow::Cow, error::Error, path::PathBuf};

const USAGE: &str = "usage: episode_real --wad <wad> --demo <lmp> --schedule <file> \
                     --mode registered|retail [--policy 32|33] [--fields K,T] \
                     [--selftest-refuse-load K]";
const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];
/// `BT_SPECIAL` (d_event.h:80): a pause or save byte, which this harness does not play.
const BT_SPECIAL: u8 = 0x80;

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

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}

/// A capture's value of `path` as DSIM48 holds it: with `put_back`, a DSIM49 capture's
/// `profile` and `context.schema` are policy 32's; every other value is as it is.
fn as_dsim48<'a>(path: &str, value: &'a [u8], put_back: bool) -> Cow<'a, [u8]> {
    match (put_back, path) {
        (true, "profile") => Cow::Owned(32_u32.to_le_bytes().to_vec()),
        (true, "context.schema") => Cow::Borrowed(PLAYER_EPISODE2_V3_CONTEXT_SCHEMA),
        _ => Cow::Borrowed(value),
    }
}

/// The state digest of a DSIM48 capture (`wire32_genuine_tests.rs`); with `put_back`, of a
/// DSIM49 capture with policy 32's two values put back ([`as_dsim48`]).
fn digest(s: &Snapshot, put_back: bool) -> String {
    let kept = |f: &&doom_sim::StateField| {
        !f.path().starts_with("map.") && !f.path().starts_with("events.")
    };
    let mut body = b"DSIM".to_vec();
    body.extend(48_u32.to_le_bytes());
    body.extend((s.fields().filter(kept).count() as u64).to_le_bytes());
    for f in s.fields().filter(kept) {
        framed(
            &mut body,
            f.path(),
            &as_dsim48(f.path(), f.value(), put_back),
        );
    }
    for f in s
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}

/// The map after `map` of `episode` (g_game.c:1087-1109): the secret exit goes to 9;
/// 9 goes back to 4, 6, 7 or 3 in episodes 1 to 4 (`wminfo.next` 3, 5, 6 or 2,
/// g_game.c:1093-1106); any other map goes to the next. `None` for 9 in any other
/// episode, where the source leaves `wminfo.next` as it was.
fn next_map(episode: u8, map: u8, exit: LevelExit) -> Option<u8> {
    match (exit, map, episode) {
        (LevelExit::Secret, _, _) => Some(9),
        (LevelExit::Normal, 9, 1) => Some(4),
        (LevelExit::Normal, 9, 2) => Some(6),
        (LevelExit::Normal, 9, 3) => Some(7),
        (LevelExit::Normal, 9, 4) => Some(3),
        (LevelExit::Normal, 9, _) => None,
        (LevelExit::Normal, _, _) => Some(map + 1),
    }
}

/// The header bytes this harness requires, with what they are (g_game.c:1599-1606).
const ONE_PLAYER: [(usize, u8, &str); 7] = [
    (4, 0, "deathmatch"),
    (7, 0, "nomonsters"),
    (8, 0, "consoleplayer"),
    (9, 1, "playeringame[0]"),
    (10, 0, "playeringame[1]"),
    (11, 0, "playeringame[2]"),
    (12, 0, "playeringame[3]"),
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (mut wad, mut demo, mut schedule, mut mode) = (None::<PathBuf>, None, None, None);
    let mut fields = String::new();
    let mut refuse_load = None::<usize>;
    let mut v4 = false;
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--wad" => wad = Some(PathBuf::from(value()?)),
            "--demo" => demo = Some(PathBuf::from(value()?)),
            "--schedule" => schedule = Some(PathBuf::from(value()?)),
            "--mode" => {
                mode = Some(match value()?.as_str() {
                    "registered" => GameMode::Registered,
                    "retail" => GameMode::Retail,
                    m => return Err(format!("mode {m}\n{USAGE}").into()),
                })
            }
            "--policy" => {
                v4 = match value()?.as_str() {
                    "32" => false,
                    "33" => true,
                    p => return Err(format!("policy {p}\n{USAGE}").into()),
                }
            }
            "--fields" => fields = value()?,
            "--selftest-refuse-load" => refuse_load = Some(value()?.parse()?),
            _ => return Err(format!("unknown option {a}\n{USAGE}").into()),
        }
    }
    let Some(wad) = wad else {
        println!("{USAGE}");
        return Ok(());
    };
    let mode = mode.ok_or("--mode is required")?;
    let bytes = std::fs::read(wad)?;
    let wad =
        doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).map_err(|e| format!("{e:?}"))?;
    let table = textures(&wad);
    let lmp = std::fs::read(demo.ok_or("--demo is required")?)?;
    if lmp.len() < 13 || lmp[0] != 110 {
        return Err("not a version 110 demo".into());
    }
    for (at, want, what) in ONE_PLAYER {
        if lmp[at] != want {
            return Err(format!("header byte {at} ({what}) is {}, not {want}", lmp[at]).into());
        }
    }
    // G_ReadDemoTiccmd (g_game.c:1493, Q-g_game-1493): the demo ends at a 0x80 where a
    // command starts.
    let mut commands = Vec::new();
    let mut at = 13;
    while lmp.get(at) != Some(&0x80) {
        let c = lmp.get(at..at + 4).ok_or("the demo has no end marker")?;
        commands.push(TicCommand {
            forward: c[0] as i8,
            side: c[1] as i8,
            angle_turn: (u16::from(c[2]) << 8) as i16,
            buttons: c[3],
        });
        at += 4;
    }
    let parameters = GameParameters {
        respawn: lmp[5] != 0,
        fast: lmp[6] != 0,
    };
    // G_InitNew's clamps (g_game.c:1379-1412) under policy 33; the header's bytes otherwise.
    let (episode, first_map, skill) = if v4 {
        let header = DemoHeaderEpisode {
            skill: lmp[1],
            episode: lmp[2],
            map: lmp[3],
            parameters,
        };
        let start = header.start(mode);
        (start.episode, start.map, start.skill)
    } else {
        (lmp[2], lmp[3], lmp[1].min(4))
    };
    let skill = SKILLS[usize::from(skill)];
    let loads: Vec<(usize, u8)> =
        std::fs::read_to_string(schedule.ok_or("--schedule is required")?)?
            .lines()
            .map(|l| {
                let (t, m) = l.split_once(',').ok_or("schedule line")?;
                Ok((t.parse()?, m.parse()?))
            })
            .collect::<Result<_, Box<dyn Error>>>()?;
    // Ok(Ok(level)), Ok(Err(a refusal of the load)) or Err(a failure of the harness).
    let load = |map: u8, start: LevelStart, gametic: usize| {
        let m = doom_map::Map::from_wad(&wad, &format!("E{episode}M{map}"), Default::default())
            .map_err(|e| format!("map {e:?}"))?;
        let level_at = if v4 {
            Simulation::original_player_episode2_v4_level_at
        } else {
            Simulation::original_player_episode2_v3_level_at
        };
        match level_at(
            m,
            episode,
            map,
            skill,
            parameters,
            table.clone(),
            mode,
            MapContextOptions::default(),
            start,
            gametic as u64,
        ) {
            Ok(sim) => Ok(Ok(sim)),
            Err(e @ (LevelStartError::Setup(_) | LevelStartError::Episode(_))) => {
                Ok(Err(format!("Load({e:?})")))
            }
            Err(e) => Err(format!("load {e:?}")),
        }
    };
    let mut map = first_map;
    println!("L,0,0,{map},new");
    let mut level = match load(map, LevelStart::NewGame, 0) {
        Ok(Ok(l)) => l,
        Ok(Err(why)) => {
            println!("E,refused,0,{why}");
            return Ok(());
        }
        Err(why) => {
            println!("E,failed,0,{why}");
            return Ok(());
        }
    };
    let mut before = level.snapshot().canonical_bytes();
    let (mut k, mut intermission) = (0, None::<(Option<CarriedStart>, u8)>);
    let none = TicCommand::default();
    let end = 'run: {
        for (tic, c) in commands.iter().enumerate() {
            let fail = |why: String| format!("failed,{tic},{why}");
            if c.buttons & BT_SPECIAL != 0 {
                break 'run fail("a pause or save byte".into());
            }
            let mut start = None;
            if let Some((carried, next)) = intermission {
                let Some(&(_, m)) = loads.iter().find(|l| l.0 == tic) else {
                    continue;
                };
                if m != next {
                    break 'run fail(format!("the genuine load is of map {m}, not {next}"));
                }
                let p_random = level.rng().indices()[0];
                let b = commands[tic - 1].buttons;
                start = Some((
                    next,
                    match carried {
                        Some(c) => LevelStart::Carried(CarriedStart {
                            attack_down: b & 1 != 0,
                            use_down: b & 2 != 0,
                            p_random,
                            ..c
                        }),
                        None => LevelStart::Reborn { p_random },
                    },
                ));
                intermission = None;
            } else if level.reborn_requested() {
                let p_random = level.rng().indices()[0];
                start = Some((map, LevelStart::Reborn { p_random }));
            } else if let Some(exit) = level.level_exit_request() {
                if map == 8 {
                    break 'run format!("victory,{tic}");
                }
                let finish = match level.level_finish() {
                    Ok(f) => f,
                    Err(e) => break 'run fail(format!("level_finish {e:?}")),
                };
                let Some(next) = next_map(episode, map, exit) else {
                    break 'run fail(format!("no map after map 9 of episode {episode}"));
                };
                intermission = Some((finish.carried, next));
                continue;
            }
            if let Some((m, s)) = start {
                if refuse_load == Some(k + 1) {
                    break 'run format!("refused,{tic},Load(SelfTest)");
                }
                map = m;
                level = match load(m, s, tic) {
                    Ok(Ok(l)) => l,
                    Ok(Err(why)) => break 'run format!("refused,{tic},{why}"),
                    Err(why) => break 'run fail(why),
                };
                before = level.snapshot().canonical_bytes();
                k += 1;
                let kind = match s {
                    LevelStart::Carried(_) => "carried",
                    _ => "reborn",
                };
                println!("L,{k},{tic},{m},{kind}");
            }
            if let Err(e) = level.advance([*c, none, none, none]) {
                if level.snapshot().canonical_bytes() != before {
                    break 'run fail("the refused tic changed the state".into());
                }
                break 'run format!("refused,{tic},{e:?}");
            }
            let snap = level.snapshot();
            before = snap.canonical_bytes();
            let read = if v4 {
                Diagnostic::decode_episode2_v4(&before, DiagnosticLimits::default())
            } else {
                Diagnostic::decode_episode2_v3(&before, DiagnosticLimits::default())
            };
            if let Err(e) = read {
                let version = if v4 { 49 } else { 48 };
                break 'run fail(format!("the DSIM{version} reader refuses: {e:?}"));
            }
            println!("C,{k},{},{}", level.tic(), digest(&snap, v4));
            if fields == format!("{k},{}", level.tic()) {
                for f in snap.fields().filter(|f| !f.path().starts_with("map.")) {
                    let value = as_dsim48(f.path(), f.value(), v4);
                    let hex: String = value.iter().map(|b| format!("{b:02x}")).collect();
                    println!("F,{},{hex}", f.path());
                }
            }
        }
        format!("marker,{}", commands.len())
    };
    println!("E,{end}");
    Ok(())
}
