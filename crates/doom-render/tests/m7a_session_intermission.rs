//! `IntermissionGraphics::load_episode`'s guards (Rust-only, from the C): which episodes it admits
//! and that every animation frame lump it names is looked up. The public API reaches them, on the
//! committed synthetic WADs.
mod common;
mod m6a;

use doom_render::wi_stuff::IntermissionLoadError;
use doom_render::{IntermissionGraphics, LumpDirectory, ResourceError, Resources};

/// The resources of the INTFAST item's WADs, with every 8-byte occurrence of lump name `from`
/// renamed `to`.
fn resources_without(from: &str, to: &str) -> Resources {
    let item = m6a::items()
        .into_iter()
        .find(|i| i.name == "INTFAST")
        .expect("item");
    let pad = |n: &str| {
        let mut b = [0u8; 8];
        b[..n.len()].copy_from_slice(n.as_bytes());
        b
    };
    let (from, to) = (pad(from), pad(to));
    let mut dir = LumpDirectory::new();
    for w in &item.wads {
        let mut bytes = std::fs::read(m6a::root(w)).expect("WAD");
        for i in 0..bytes.len().saturating_sub(7) {
            if bytes[i..i + 8] == from {
                bytes[i..i + 8].copy_from_slice(&to);
            }
        }
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("WAD");
        dir.add_wad(&wad).expect("lumps");
    }
    Resources::load(dir, doom_render::GameMode::Registered).expect("resources")
}

/// `wbs->epsd` is 0 or 1 for the tables of Episodes 1 and 2 (`epsd0animinfo`, `epsd1animinfo`,
/// wi_stuff.c:240-262): 2 and -1 are refused as `Episode`, not looked up; and `WI_loadData` caches
/// the animation frame `WIA<epsd><j><i>` of every entry of Episode 1 (wi_stuff.c:1602-1620), so a
/// missing `WIA00800` is `LumpNotFound`.
#[test]
fn the_loader_admits_two_episodes_and_looks_up_every_animation_frame() {
    let res = resources_without("WIA00800", "WIAX0800");
    for epsd in [2, 3, -1] {
        assert_eq!(
            IntermissionGraphics::load_episode(&res, epsd).err(),
            Some(IntermissionLoadError::Episode(epsd))
        );
    }
    assert_eq!(
        IntermissionGraphics::load_episode(&res, 0).err(),
        Some(IntermissionLoadError::Resource(
            ResourceError::LumpNotFound("WIA00800".into())
        ))
    );
    let whole = resources_without("NOSUCH", "NOSUCH");
    assert!(IntermissionGraphics::load_episode(&whole, 0).is_ok());
}
