#![no_main]
//! `DDSP` version 6 (an episode display's state: `DDSP` 5 with the episode byte at offset 17 and
//! the Episode 2 messages): `SessionDisplayStateV6::decode` on arbitrary bytes. Never a panic, in
//! `decode` or in `check` (which replays a melt in progress); an accepted state's episode is 2,
//! its encoding decodes to an equal state and encodes to itself (run counts need not be canonical
//! in the input), and the version 4 and 5 readers refuse it. Rust-only safety. Restore is not
//! driven here (it needs the resources and the level). Run with `-max_len=200000` (a melt in
//! progress holds three 64,000-byte screens).
use doom_render::{SessionDisplayStateV4, SessionDisplayStateV5, SessionDisplayStateV6};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(state) = SessionDisplayStateV6::decode(data) else {
        return;
    };
    assert_eq!(state.episode, 2);
    let _ = state.check();
    let bytes = state.encode();
    let again = SessionDisplayStateV6::decode(&bytes).expect("an accepted state re-encodes to one");
    assert_eq!(again, state);
    assert_eq!(again.encode(), bytes);
    assert!(SessionDisplayStateV5::decode(&bytes).is_err());
    assert!(SessionDisplayStateV4::decode(&bytes).is_err());
});
