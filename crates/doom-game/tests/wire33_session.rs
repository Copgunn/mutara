//! The episode session that plays a bite on a shadowed player body
//! (`Configuration::EpisodeSessionBiteOnShadowedBody`, doom-sim's `PlayerMonstersEpisode2V4`)
//! against the genuine Episode 2 session goldens of `m7a_session.rs`: that harness, written a
//! second time by `build.rs` with the new session's constructor, `DSES` version 6 in the restore
//! round trip and the app test's save, the app's loader of it in the recorder and the app recording,
//! the constructors the app and clamp tests call, and each DSIM49 capture's DSIM48 digest
//! taken with wire 32's `profile` and `context.schema` put back ([`put_back`]), so the existing
//! DSIM48 goldens are the expectation. Kept as tests: every stream equal, the restore before every
//! tic and melt step, the planted faults caught at the variants' places, the demo header's clamps,
//! the app's Episode 2 recording through doom-play's loader replayed to equal `DSES` 6 states, the
//! two local play checks and the scripted recorder. Run with `M7A_SESSION_INPUTS` (and
//! `M7A_PLAY_CHECK` or `M7A_RECORD`) as that harness is.
#![allow(
    dead_code,
    unused_imports,
    reason = "the harness's helpers and imports serve its tests left out too"
)]

use doom_game::session::state_v6::SessionStateV6;
use doom_sim::{PLAYER_EPISODE2_V3_CONTEXT_SCHEMA, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA};

/// A DSIM49 capture's value of `path` with wire 32's `profile` and `context.schema` put back;
/// every other value as it is. The two values must be wire 33's.
fn put_back(path: &str, value: &[u8]) -> Vec<u8> {
    match path {
        "profile" => {
            assert_eq!(value, 33_u32.to_le_bytes(), "policy 33");
            32_u32.to_le_bytes().to_vec()
        }
        "context.schema" => {
            assert_eq!(value, PLAYER_EPISODE2_V4_CONTEXT_SCHEMA);
            PLAYER_EPISODE2_V3_CONTEXT_SCHEMA.to_vec()
        }
        _ => value.to_vec(),
    }
}

#[cfg(not(feature = "generated-harnesses"))]
compile_error!(
    "the tests need the feature `generated-harnesses` (the crate's own dev-dependency turns it on): without it build.rs writes no second harness and these comparisons would not run"
);
include!(concat!(
    env!("OUT_DIR"),
    "/m7a_session_bite_on_shadowed_body.rs"
));

/// The frozen episode session and this one in lock step over the seven items of the restore
/// comparison, before every tic and every melt step: the `DSES` 6 bytes are the `DSES` 5 bytes
/// with the version word 6 and, where a level capture is embedded, the DSIM49 capture in place of
/// the DSIM48 one, that capture equal to the DSIM48 one field by field once its `profile` and
/// `context.schema` are put back ([`put_back`]) and its version 49 where the other's is 48. States
/// are counted as level, intermission, finale and melt in progress, and each kind must be reached.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS (tools/reference/e2_wad.py and m7a_session_wad.py --out)"]
fn dses_6_is_dses_5_in_the_intermission_the_finale_and_the_melt() {
    let mut seen = [0usize; 4];
    let mut same = |f: &Session, s: &Session, name: &str| {
        let a = f.save_v5().expect("v5").encode();
        let mut b = s.save_v6().expect("v6").encode();
        assert_eq!(b[4..6], 6u16.to_le_bytes(), "the version word");
        b[4..6].copy_from_slice(&5u16.to_le_bytes());
        if let Some(at) = b.windows(4).position(|w| w == b"DSIM") {
            let (l5, l6) = (f.level().snapshot(), s.level().snapshot());
            assert_eq!((l5.version(), l6.version()), (48, 49), "{name}");
            let back = l6
                .fields()
                .map(|x| (x.path(), put_back(x.path(), x.value())));
            let want = l5.fields().map(|x| (x.path(), x.value().to_vec()));
            assert!(
                back.eq(want),
                "{name} tic {}: the levels differ in more than three values",
                s.gametic()
            );
            let (c5, c6) = (l5.canonical_bytes(), l6.canonical_bytes());
            assert_eq!(b[at..at + c6.len()], c6[..], "{name}: the level embedded");
            assert_eq!(c5.len(), c6.len());
            b[at..at + c5.len()].copy_from_slice(&c5);
        }
        assert_eq!((f.gamestate(), f.gametic()), (s.gamestate(), s.gametic()));
        assert!(
            a == b,
            "{name} tic {}: DSES 6 differs elsewhere",
            s.gametic()
        );
        let kind = if s.melt_in_progress() {
            3
        } else {
            state_of(s) as usize
        };
        seen[kind] += 1;
    };
    for name in [
        "CHAIN2", "SECRET2", "PAUSE2", "BOSSE2M8", "BOSSE8R", "REBORN2", "FINALE2",
    ] {
        let (data, cmds, settings, parameters) =
            item(name, 10, &Inputs::default()).expect("session data");
        let mut f = Session::new_episode(data.clone(), settings, parameters, 2).expect("starts");
        let mut s = Session::new_episode_bite_on_shadowed_body(data, settings, parameters, 2)
            .expect("starts");
        let mut unseen = Frame::new();
        for cmd in cmds {
            same(&f, &s, name);
            let both = f.tic_finale_and_melt(cmd).is_ok() && s.tic_finale_and_melt(cmd).is_ok();
            assert!(both, "{name} tic {}", s.gametic());
            while s.melt_in_progress() {
                assert!(f.melt_in_progress(), "{name}");
                same(&f, &s, name);
                f.melt_step(&mut unseen).expect("a melt step");
                s.melt_step(&mut unseen).expect("a melt step");
            }
        }
        same(&f, &s, name);
    }
    eprintln!("DSES 6 against DSES 5 in lock step, [level, intermission, finale, melt]: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}

/// Fuzz seeds for `fuzz/fuzz_targets/wire33_dses6.rs`, written to `WIRE33_FUZZ_SEEDS/wire33_dses6`
/// (a no-op without it): the new session's `DSES` 6 states over six items every 150 tics, either
/// side of each change of game state or pause, and at the start of each melt. Each of level,
/// intermission, finale, melt in progress and paused must be saved at least once, and a refused tic
/// fails the writer rather than ending its item early.
#[test]
#[ignore = "needs M7A_SESSION_INPUTS and WIRE33_FUZZ_SEEDS"]
fn write_dses_6_fuzz_seeds() {
    let Some(dir) =
        std::env::var_os("WIRE33_FUZZ_SEEDS").map(|d| PathBuf::from(d).join("wire33_dses6"))
    else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("seed directory");
    let mut seen = [0usize; 5];
    let mut save = |s: &Session, write: bool, tag: &str| {
        let bytes = s.save_v6().expect("saveable").encode();
        if write {
            let kind = if s.melt_in_progress() {
                3
            } else {
                state_of(s) as usize
            };
            seen[kind] += 1;
            seen[4] += usize::from(s.paused());
            SessionStateV6::decode(&bytes).expect("a seed decodes");
            std::fs::write(dir.join(tag), &bytes).expect("seed");
        }
        bytes
    };
    for name in [
        "CHAIN2", "CHAIN2R", "SECRET2", "PAUSE2", "BOSSE2M8", "REBORN2",
    ] {
        let (data, cmds, settings, parameters) =
            item(name, 10, &Inputs::default()).expect("session data");
        let mut s = Session::new_episode_bite_on_shadowed_body(data, settings, parameters, 2)
            .expect("starts");
        let mut last: Option<((GameState, bool), Vec<u8>)> = None;
        for (t, &c) in cmds.iter().enumerate() {
            let key = (s.gamestate(), s.paused());
            let changed = last.as_ref().is_some_and(|(k, _)| *k != key);
            if let Some((_, bytes)) = last.as_ref().filter(|_| changed) {
                std::fs::write(dir.join(format!("{name}_{}", t - 1)), bytes).expect("seed");
            }
            last = Some((
                key,
                save(&s, t % 150 == 0 || changed, &format!("{name}_{t}")),
            ));
            if let Err(e) = s.tic_finale_and_melt(c) {
                panic!("{name} tic {t} refused: {e:?}");
            }
            if s.melt_in_progress() {
                save(&s, true, &format!("{name}_{t}_melt"));
            }
            while s.melt_in_progress() {
                s.melt_step(&mut Frame::new()).expect("a melt step");
            }
        }
    }
    eprintln!("DSES 6 seeds [level, intermission, finale, melt, paused]: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}
