//! The M4a plats room (`tests/reference/m4a_wads/plats.wad`) under the vanilla
//! profile, for the Rust-only tests of its movers: line 46 (special 62, tag 1)
//! names sector 1.
use crate::*;

fn reference(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/reference")
            .join(path),
    )
    .expect(path)
}
/// The plats room's texture table: its sidedef textures and every texture of the
/// registered switch list, which the constructor requires, 128 high.
fn textures() -> TextureHeights {
    let mut t = vec![
        (*b"AASTINKY", 72),
        (*b"STARTAN3", 128),
        (*b"STARTAN2", 128),
        (*b"PLAT1\0\0\0", 64),
    ];
    for name in lines::switch_pairs(GameMode::Registered).flatten() {
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name);
        t.push((n, 128));
    }
    t
}

/// The plats room at a new game, and the commands of its demo PLATS1.
pub(crate) fn level() -> (Simulation, Vec<TicCommand>) {
    let lmp = reference("m4a_scripts/PLATS1.lmp");
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, 1).expect("PLATS1");
    let skill = [Skill::Baby, Skill::Easy, Skill::Medium, Skill::Hard][usize::from(h.skill)];
    let bytes = reference("m4a_wads/plats.wad");
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let map = doom_map::Map::from_wad(&wad, "E1M1", doom_map::MapLimits::default()).expect("map");
    let s = Simulation::original_player_episode2_v4_level_at(
        map,
        1,
        1,
        skill,
        h.parameters,
        textures(),
        GameMode::Registered,
        MapContextOptions::default(),
        LevelStart::NewGame,
        0,
    );
    (s.expect("the room loads"), d.commands)
}
