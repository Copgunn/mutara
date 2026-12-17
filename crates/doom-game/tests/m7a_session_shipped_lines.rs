//! The shipped (`cfg(not(test))`) lines of `floating.rs:94` and `skull.rs:241`, which no library test
//! compiles, run through the public API of `doom-sim` on the plats room patched in place.
use doom_sim::*;
fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
fn textures() -> TextureHeights {
    let mut t = vec![
        (*b"AASTINKY", 72),
        (*b"STARTAN3", 128),
        (*b"STARTAN2", 128),
        (*b"PLAT1\0\0\0", 64),
    ];
    for suffix in [
        "BRCOM", "BRN1", "BRN2", "BRNGN", "BROWN", "COMM", "COMP", "DIRT", "EXIT", "GRAY", "GRAY1",
        "METAL", "PIPE", "SLAD", "STARG", "STON1", "STON2", "STONE", "STRTN",
    ] {
        for side in ['1', '2'] {
            let mut n = [0; 8];
            let name = format!("SW{side}{suffix}");
            n[..name.len()].copy_from_slice(name.as_bytes());
            t.push((n, 128));
        }
    }
    t
}
fn map(things: &[[i16; 5]], sectors: &[(usize, [i16; 2])]) -> doom_map::Map {
    let bytes = reference("m4a_wads/plats.wad");
    let u32at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (count, directory) = (u32at(4), u32at(8));
    let mut out = bytes[..12].to_vec();
    let mut entries = Vec::new();
    for i in 0..count {
        let at = directory + 16 * i;
        let offset = out.len();
        out.extend_from_slice(&bytes[u32at(at)..u32at(at) + u32at(at + 4)]);
        match &bytes[at + 8..at + 16] {
            b"THINGS\0\0" => {
                out.truncate(offset);
                out.extend(things.iter().flatten().flat_map(|v| v.to_le_bytes()));
            }
            b"SECTORS\0" => {
                for &(s, h) in sectors {
                    for (k, v) in h.iter().enumerate() {
                        let at = offset + 26 * s + 2 * k;
                        out[at..at + 2].copy_from_slice(&v.to_le_bytes());
                    }
                }
            }
            _ => {}
        }
        entries.extend((offset as u32).to_le_bytes());
        entries.extend(((out.len() - offset) as u32).to_le_bytes());
        entries.extend_from_slice(&bytes[at + 8..at + 16]);
    }
    let directory = out.len() as u32;
    out[8..12].copy_from_slice(&directory.to_le_bytes());
    out.extend(entries);
    let wad = doom_wad::Wad::parse(&out, doom_wad::Limits::default()).expect("wad");
    doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map")
}
fn sim(things: &[[i16; 5]], sectors: &[(usize, [i16; 2])]) -> Simulation {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, _) = doom_sim::demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    Simulation::original_player_episode2_v3_level_at(
        map(things, sectors),
        2,
        1,
        Skill::Baby,
        h.parameters,
        textures(),
        GameMode::Retail,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    )
    .expect("loads")
}
/// p_maputl.c:52-63.
fn approx(dx: i32, dy: i32) -> i32 {
    let (dx, dy) = (dx.abs(), dy.abs());
    dx + dy - (dx.min(dy) >> 1)
}
/// `MF_INFLOAT` and `MF_SKULLFLY` (p_mobj.h): the float rule does not read its target under either
/// (p_mobj.c:267-268).
const NO_FLOAT_RULE: u32 = 0x2_0000 | 0x100_0000;
const FLOATSPEED: i32 = 4 << 16;

/// Floats a Cacodemon down toward a player on a lower floor through the shipped float rule
/// (p_mobj.c:263-279, `P_ZMovement`). The Cacodemon starts on a 64-high ledge (sector 2 patched),
/// walks off it toward the player and hovers 64 above the room floor; its `delta` is then
/// `target->z + (height>>1) - z` = 0 + 28 - 64 = -36 units and it sinks `FLOATSPEED` (4) per tic exactly
/// while `dist < -3*delta` (p_mobj.c:274-275), not at `dist == -3*delta`, not beyond. Every tic's
/// movement is compared with that rule on the tic's own state (the Cacodemon's position and `z`
/// before the tic, the player's after it: the player's thinker runs first), and the run must contain
/// sinking tics, tics held by distance and exact ties, which pins `<` and each `+` and the `-` of the
/// shipped line (floating.rs:94), whose `cfg(test)` twin is the only one the library tests run.
#[test]
fn a_cacodemon_floats_down_by_the_shipped_float_rule() {
    let mut s = sim(
        &[[-144, 150, 90, 1, 7], [-144, 266, 270, 3005, 7]],
        &[(2, [64, 128])],
    );
    let mut seen = [0u32; 3];
    for _ in 0..140 {
        let ids: Vec<_> = s.actor_order().collect();
        let (player, caco) = (ids[0], ids[1]);
        let before = *s.actor(caco).unwrap();
        s.advance([TicCommand::default(); 4]).unwrap();
        let (p, c) = (*s.actor(player).unwrap(), *s.actor(caco).unwrap());
        let life = before.life().unwrap();
        if life.target.is_none() || life.flags & NO_FLOAT_RULE != 0 {
            continue;
        }
        let [bx, by] = before.position().map(|v| v.bits());
        let dist = approx(bx - p.position()[0].bits(), by - p.position()[1].bits());
        let delta = p.z().bits() + (before.height().bits() >> 1) - before.z().bits();
        let floor = before.constraints()[0].bits();
        let expected = if delta < 0 && dist < -3 * delta {
            (before.z().bits() - FLOATSPEED).max(floor)
        } else if delta > 0 && dist < 3 * delta {
            before.z().bits() + FLOATSPEED
        } else {
            before.z().bits()
        };
        assert_eq!(c.z().bits(), expected, "dist {dist} delta {delta}");
        if delta < 0 {
            seen[usize::from(dist >= -3 * delta) + usize::from(dist > -3 * delta)] += 1;
        }
    }
    assert!(
        seen.iter().all(|&n| n > 0),
        "sinking, tie and held tics: {seen:?}"
    );
}

/// Stops a charging Lost Soul at a ceiling through the shipped `P_ZMovement` branch
/// (p_mobj.c:328-334): `z + height > ceilingz` zeroes a positive `momz` and puts the soul at
/// `ceilingz - height`; `momz = -momz` (p_mobj.c:336-337) then leaves 0, so it slides along the
/// ceiling instead of bouncing off it (skull.rs:241, whose `cfg(test)` twin is the only one the
/// library tests run). The room's ceiling is patched to 64 over a 56-high soul, so a charge at a
/// player at floor level (`momz` = (28)/(dist/SKULLSPEED) > 0, p_enemy.c:1437-1441) reaches it.
#[test]
fn a_charging_lost_soul_stops_at_the_ceiling_by_the_shipped_line() {
    let mut s = sim(
        &[[-144, 150, 90, 1, 7], [-144, 266, 270, 3006, 7]],
        &[(0, [0, 64])],
    );
    let mut hits = 0;
    for _ in 0..400 {
        let ids: Vec<_> = s.actor_order().collect();
        let soul = *s.actor(ids[1]).unwrap();
        s.advance([TicCommand::default(); 4]).unwrap();
        let after = *s.actor(ids[1]).unwrap();
        let charging = soul.life().unwrap().flags & 0x100_0000 != 0;
        let ceiling = soul.constraints()[1].bits();
        if charging
            && soul.vertical_momentum().bits() > 0
            && soul.z().bits() + soul.vertical_momentum().bits() + soul.height().bits() > ceiling
        {
            hits += 1;
            assert_eq!(after.vertical_momentum().bits(), 0);
            assert_eq!(after.z().bits(), ceiling - soul.height().bits());
        }
    }
    assert!(hits > 0, "the soul reached the ceiling charging upward");
}
