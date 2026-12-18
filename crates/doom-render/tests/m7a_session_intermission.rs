//! `IntermissionGraphics::load_episode`'s guards (Rust-only): which episodes it admits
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

/// The port admits `epsd` 0 and 1 only (`load_episode`), the two tables `epsd0animinfo` and
/// `epsd1animinfo` (wi_stuff.c:226-251). The original also loads Episode 3's table for `epsd` 2
/// (wi_stuff.c:253-261, 1602) and no frame for `epsd` 3, so 2, 3 and -1 are the port's refusals
/// as `Episode`, not the C's. `WI_loadData` caches the animation frame `WIA<epsd><j><i>` of every
/// entry of Episode 1 (wi_stuff.c:1602-1620), and the MONDO hack skips only `epsd` 1, entry 8
/// (wi_stuff.c:1610), so a missing `WIA00800` is `LumpNotFound`.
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
