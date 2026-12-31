//! The probe of the declared game mode (`probe_game_mode`): retail exactly when the IWAD's own
//! directory has a lump named `E4M1`. linuxdoom makes no such probe (`IdentifyVersion`,
//! d_main.c:563-717, tests file names only): the rule is the port's own.

use doom_game::session::{SessionMode, probe_game_mode};

/// An IWAD of empty lumps.
fn iwad(names: &[&str]) -> Vec<u8> {
    let mut b = b"IWAD".to_vec();
    b.extend((names.len() as u32).to_le_bytes());
    b.extend(12_u32.to_le_bytes());
    for name in names {
        b.extend([0; 8]); // position and size
        let mut n = [0; 8];
        n[..name.len()].copy_from_slice(name.as_bytes());
        b.extend(n);
    }
    b
}

#[test]
fn retail_is_declared_for_a_lump_named_e4m1_alone() {
    use SessionMode::{Registered, Retail};
    for (names, want) in [
        (&["E1M1", "E3M9"][..], Registered),
        (&["E1M1", "E4M1"], Retail),
        (&["E4M10", "E4M", "E4M2"], Registered),
    ] {
        assert_eq!(probe_game_mode(&iwad(names)).unwrap(), want, "{names:?}");
    }
}
