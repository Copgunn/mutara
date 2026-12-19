//! Wire 33 (`PlayerMonstersEpisode2V4`, DSIM49) against the genuine engine on the
//! shadow-bite items SHADBITE and SHADSPEC of `tools/reference/shadow_bite_wad.py`:
//! a Demon and a Spectre bite a player whose body carries `MF_SHADOW`
//! (`P_GivePower`, p_inter.c:300-305; `A_SargAttack`, p_enemy.c:935-948).
//!
//! Two goldens, both from the genuine engine and an independent encoder, never
//! from Rust output: `tests/reference/shadow_bite_state.txt` over DSIM48 (the
//! wire 32 encoder), which a wire 33 capture equals with its version word,
//! `profile` and `context.schema` put back to wire 32's, and
//! `tests/reference/wire33_state.txt` over DSIM49
//! (`tools/reference/wire33_goldens.py`, `level_snapshot_wire33.py`). Policies 23
//! to 32 are run on the same items for their refusals.
//!
//! **Inputs.** The WADs and demos are generated, not committed: the comparisons
//! read them from the directory `SHADOW_BITE_INPUTS` names, written by
//! `python3 tools/reference/e2_wad.py --out DIR` and `shadow_bite_wad.py --out
//! DIR`, and are `#[ignore]`d without it. WAD paths starting `tests/` are the
//! repository's. Capture `j` is the state after `j` session tics; the digest is
//! `wire29_state.txt`'s.
use crate::*;
use doom_test_evidence::sha256;
use std::path::{Path, PathBuf};

type P = OriginalExecutionProfile;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// One item of a golden: its `I` row and `C` rows.
struct Item {
    name: String,
    episode: u8,
    map: u8,
    wads: Vec<String>,
    captures: Vec<String>,
}
/// A `V` row: variant, item, first differing capture, digest.
type Variant = (String, String, usize, String);

/// The items and `V` rows of the golden at `path` with the schema line `schema`.
fn golden(path: &str, schema: &str) -> (Vec<Item>, Vec<Variant>) {
    let text = std::fs::read_to_string(repo(path)).expect("golden");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(format!("#schema,{schema}").as_str()));
    let (mut items, mut variants) = (Vec::<Item>::new(), Vec::new());
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        match f[0] {
            "I" => {
                assert_eq!((f[2], f[5]), ("registered", "3"), "{line}");
                items.push(Item {
                    name: f[1].to_owned(),
                    episode: f[3].parse().expect(line),
                    map: f[4].parse().expect(line),
                    wads: f[10].split(';').map(str::to_owned).collect(),
                    captures: Vec::new(),
                });
            }
            "C" => {
                let item = items.last_mut().expect("an I row first");
                assert_eq!(f[2].parse::<usize>().ok(), Some(item.captures.len()));
                item.captures.push(f[3].to_owned());
            }
            "V" => variants.push((
                f[1].to_owned(),
                f[2].to_owned(),
                f[3].parse().expect(line),
                f[4].to_owned(),
            )),
            "S" | "M" => {}
            _ => panic!("row {line}"),
        }
    }
    (items, variants)
}
fn dsim49() -> (Vec<Item>, Vec<Variant>) {
    golden("tests/reference/wire33_state.txt", "DOOM-WIRE33-STATE-v1")
}
fn dsim48() -> (Vec<Item>, Vec<Variant>) {
    golden(
        "tests/reference/shadow_bite_state.txt",
        "DOOM-SHADOW-BITE-STATE-v1",
    )
}

fn input(name: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(
            std::env::var_os("SHADOW_BITE_INPUTS")
                .expect("SHADOW_BITE_INPUTS: run e2_wad.py and shadow_bite_wad.py --out DIR"),
        )
        .join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
/// `R_InitTextures`' table from the item's WADs in load order (the last
/// `TEXTURE1` and `TEXTURE2`, r_data.c: each `maptexture_t`'s name and height).
fn textures(wads: &[String]) -> TextureHeights {
    let mut last: [Option<Vec<u8>>; 2] = [None, None];
    for w in wads {
        let bytes = input(w);
        let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
        for (k, name) in ["TEXTURE1", "TEXTURE2"].into_iter().enumerate() {
            if let Some(i) = wad.find(name) {
                last[k] = wad.data(i).map(<[u8]>::to_vec);
            }
        }
    }
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for lump in last.iter().flatten() {
        for k in 0..word(lump, 0) as usize {
            let at = word(lump, 4 + 4 * k) as usize;
            let name: [u8; 8] = lump[at..at + 8].try_into().unwrap();
            out.push((name, i16::from_le_bytes([lump[at + 14], lump[at + 15]])));
        }
    }
    out
}

/// The item's level loaded under `policy` at the demo's skill (3, hard), and the
/// demo's commands. Wire 23 takes no skill but medium
/// (`PlayerBodyError::Unsupported`); with `medium` it is loaded at skill 2 instead,
/// which spawns the same things (every THING of the items has the skill bits 1, 2
/// and 4, p_mobj.c:743-751). Wires 23 to 25 run their setup calls here.
fn level(item: &Item, policy: P, medium: bool) -> (Result<Simulation, SimError>, Vec<TicCommand>) {
    let mut lmp = input(&format!("{}.lmp", item.name));
    assert_eq!((lmp[2], lmp[3]), (item.episode, item.map), "{}", item.name);
    lmp[2] = 1;
    let (h, d) = demo::parse_demo_episode1_v4(&lmp, item.map).expect("a wire-29 demo");
    assert_eq!(h.skill, 3);
    let bytes = input(&item.wads[0]);
    let wad = doom_wad::Wad::parse(&bytes, doom_wad::Limits::default()).expect("wad");
    let name = format!("E{}M{}", item.episode, item.map);
    let m = doom_map::Map::from_wad(&wad, &name, doom_map::MapLimits::default()).expect("map");
    let (n, skill, ctx, new) = (
        item.map,
        Skill::Hard,
        MapContextOptions::default(),
        LevelStart::NewGame,
    );
    let (t, mode, prm) = (textures(&item.wads), GameMode::Registered, h.parameters);
    let setup = |s: Result<Simulation, SimError>| {
        let mut s = s?;
        s.spawn_map_things()?;
        s.initialize_player_weapons(PlayerSlot::One, WeaponInventory::default())?;
        s.spawn_level_specials()?;
        Ok(s)
    };
    let registry = |e: OriginalRegistryError| match e {
        OriginalRegistryError::Runtime(e) => e,
        e => panic!("{e:?}"),
    };
    let start = |s: Result<Simulation, LevelStartError>| match s {
        Ok(s) => Ok(s),
        Err(LevelStartError::Setup(e)) => Err(e),
        Err(e) => panic!("{e:?}"),
    };
    let s = match policy.wire_id() {
        23 if medium => setup(Simulation::original_player_episode1_map(m, ctx).map_err(registry)),
        23 => setup(Simulation::with_original_registry(
            m,
            crate::player_map_scale::actor_slots(policy),
            OriginalExecutionRegistry::new(policy).expect("the package"),
            ActorOptions {
                skill,
                ..ActorOptions::default()
            },
            ctx,
        )),
        24 => {
            setup(Simulation::original_player_episode1_v2_map(m, n, skill, ctx).map_err(registry))
        }
        25 => {
            setup(Simulation::original_player_episode1_v3_map(m, n, skill, ctx).map_err(registry))
        }
        26 => start(Simulation::original_player_episode1_v4_level_at(
            m, n, skill, ctx, new, 0,
        )),
        27 => start(Simulation::original_player_episode1_v5_level_at(
            m, n, skill, ctx, new, 0,
        )),
        28 => start(Simulation::original_player_episode1_v6_level_at(
            m, n, skill, ctx, new, 0,
        )),
        29 => start(Simulation::original_player_episode1_v7_level_at(
            m, n, skill, prm, ctx, new, 0,
        )),
        30 => start(Simulation::original_player_episode2_v1_level_at(
            m, n, skill, prm, t, mode, ctx, new, 0,
        )),
        31 => start(Simulation::original_player_episode2_v2_level_at(
            m, n, skill, prm, t, mode, ctx, new, 0,
        )),
        33 => start(Simulation::original_player_episode2_v4_level_at(
            m,
            item.episode,
            n,
            skill,
            prm,
            t,
            mode,
            ctx,
            new,
            0,
        )),
        32 => start(Simulation::original_player_episode2_v3_level_at(
            m,
            item.episode,
            n,
            skill,
            prm,
            t,
            mode,
            ctx,
            new,
            0,
        )),
        id => panic!("policy {id}"),
    };
    (s, d.commands)
}

fn framed(out: &mut Vec<u8>, path: &str, value: &[u8]) {
    out.extend((path.len() as u32).to_le_bytes());
    out.extend(path.as_bytes());
    out.extend((value.len() as u64).to_le_bytes());
    out.extend(value);
}
/// The golden's `#state` digest of a capture with the version word `version`,
/// each kept field's value passed through `value`.
fn digest_with(snap: &Snapshot, version: u32, value: impl Fn(&str, &[u8]) -> Vec<u8>) -> String {
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(version.to_le_bytes());
    body.extend((snap.fields().filter(kept).count() as u64).to_le_bytes());
    for f in snap.fields().filter(kept) {
        framed(&mut body, f.path(), &value(f.path(), f.value()));
    }
    for f in snap
        .fields()
        .filter(|f| f.path().starts_with("events.sounds."))
    {
        framed(&mut body, f.path(), f.value());
    }
    sha256(&body)
}
/// The digest of a wire 32 capture, read by the DSIM48 reader.
fn digest48(s: &Simulation) -> String {
    let snap = s.snapshot();
    assert_eq!(snap.version(), 48);
    Diagnostic::decode_episode2_v3(&snap.canonical_bytes(), DiagnosticLimits::default())
        .expect("the DSIM48 reader reads the capture");
    digest_with(&snap, 48, |_, v| v.to_vec())
}
/// A wire 33 capture's value of `path` with wire 32's `profile` and
/// `context.schema` put back; every other value as it is.
pub(crate) fn put_back(path: &str, value: &[u8]) -> Vec<u8> {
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
/// The digests of a wire 33 capture: over DSIM49, and over DSIM48 with the
/// version word, `profile` and `context.schema` put back. With `read` the DSIM49
/// reader must read the capture.
fn digests33(s: &Simulation, read: bool) -> (String, String) {
    let snap = s.snapshot();
    assert_eq!(snap.version(), 49);
    if read {
        Diagnostic::decode_episode2_v4(&snap.canonical_bytes(), DiagnosticLimits::default())
            .unwrap_or_else(|e| panic!("the DSIM49 reader refuses tic {}: {e:?}", s.tic()));
    }
    (
        digest_with(&snap, 49, |_, v| v.to_vec()),
        digest_with(&snap, 48, put_back),
    )
}

/// An item's end: refused at the load, refused at a session tic (capture `N`
/// kept), or run whole.
#[derive(Debug, PartialEq)]
enum End {
    Load(SimError),
    Tic(usize, SimError),
    Whole,
}
/// Plays `item`'s commands on `s` to the golden's last capture, taking each
/// capture's digests with `digests`; each refusal keeps the state before it.
fn play<D: PartialEq + std::fmt::Debug>(
    item: &Item,
    s: Result<Simulation, SimError>,
    commands: &[TicCommand],
    digests: impl Fn(&Simulation) -> D,
) -> (End, Vec<D>) {
    let mut s = match s {
        Ok(s) => s,
        Err(e) => return (End::Load(e), Vec::new()),
    };
    let mut out = vec![digests(&s)];
    let none = TicCommand::default();
    for (tic, c) in commands.iter().take(item.captures.len() - 1).enumerate() {
        if let Err(e) = s.advance([*c, none, none, none]) {
            assert_eq!(digests(&s), out[tic], "the state kept after the refusal");
            return (End::Tic(tic, e), out);
        }
        out.push(digests(&s));
    }
    assert_eq!(out.len(), item.captures.len());
    (End::Whole, out)
}

/// Policies 23 to 32 refuse both items at the first bite, in session tic 35 (the
/// capture 36 that the genuine engine takes is never taken), with
/// `PlayerBodyError::Invariant`: the bitten body carries `MF_SHADOW`, which their
/// bite's entry check does not admit. Wire 23 refuses skill 3 at the load, and
/// at skill 2 refuses the bite in the same tic. Under wire 32 every capture
/// before the refusal equals the DSIM48 golden.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS from tools/reference/e2_wad.py and shadow_bite_wad.py --out DIR"]
fn policies_23_to_32_refuse_the_shadow_bite_items_at_the_first_bite() {
    let (items, _) = dsim48();
    let bite = End::Tic(35, SimError::PlayerBody(PlayerBodyError::Invariant));
    for item in &items {
        for id in 23..=32 {
            let policy = crate::wire32_reader_mutation_tests::PROFILES[id - 1];
            let (s, commands) = level(item, policy, false);
            let end = if id == 32 {
                let (end, digests) = play(item, s, &commands, digest48);
                assert_eq!(digests[..], item.captures[..digests.len()], "{}", item.name);
                end
            } else {
                play(item, s, &commands, |_| ()).0
            };
            eprintln!("{}: wire {id}: {end:?}", item.name);
            if id == 23 {
                assert_eq!(
                    end,
                    End::Load(SimError::PlayerBody(PlayerBodyError::Unsupported))
                );
                let (s, commands) = level(item, policy, true);
                let end = play(item, s, &commands, |_| ()).0;
                eprintln!("{}: wire 23 at skill 2: {end:?}", item.name);
                assert_eq!(end, bite, "{}: wire 23 at skill 2", item.name);
            } else {
                assert_eq!(end, bite, "{}: wire {id}", item.name);
            }
        }
    }
}

/// Wire 33 plays both items whole, the three bites included, and equals the
/// genuine engine at all 131 captures of each: over DSIM49 against
/// `wire33_state.txt`, and with the three values put back against
/// `shadow_bite_state.txt` (DSIM48); the DSIM49 reader reads every capture. Up
/// to wire 32's refusal its capture bytes are wire 33's but for the three values.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS from tools/reference/e2_wad.py and shadow_bite_wad.py --out DIR"]
fn wire_33_equals_the_genuine_engine_on_the_shadow_bite_items() {
    let ((items48, _), (items, _)) = (dsim48(), dsim49());
    assert_eq!(items.len(), 2);
    let bytes = |s: &Simulation| s.snapshot().canonical_bytes();
    for (item, item48) in items.iter().zip(&items48) {
        assert_eq!((&item.name, item.captures.len()), (&item48.name, 131));
        let (s, commands) = level(item, P::PlayerMonstersEpisode2V4, false);
        let (end, digests) = play(item, s, &commands, |s| digests33(s, true));
        assert_eq!(end, End::Whole, "{}", item.name);
        let (d49, d48): (Vec<_>, Vec<_>) = digests.into_iter().unzip();
        assert_eq!(d49, item.captures, "{}: DSIM49", item.name);
        assert_eq!(d48, item48.captures, "{}: DSIM48", item.name);
        let (s, commands) = level(item, P::PlayerMonstersEpisode2V4, false);
        let b49 = play(item, s, &commands, bytes).1;
        let (s, commands) = level(item, P::PlayerMonstersEpisode2V3, false);
        let b48 = play(item, s, &commands, bytes).1;
        assert_eq!(b48.len(), 36);
        for (b49, b48) in b49.iter().zip(&b48) {
            crate::wire33_tests::assert_three_values_differ(b49, b48);
        }
        eprintln!("{}: 131 captures equal over DSIM49 and DSIM48", item.name);
    }
}

/// With A_FaceTarget's shadow draws removed (`faceshadow`, p_enemy.c:794-795)
/// and with no bite of a shadowed target (`shadowmiss`, p_enemy.c:943), wire 33
/// first differs from the genuine engine at the variants' captures, 20 and 36,
/// and there equals the variant's capture in both goldens; each item then runs
/// whole.
#[test]
#[ignore = "needs SHADOW_BITE_INPUTS from tools/reference/e2_wad.py and shadow_bite_wad.py --out DIR"]
fn the_shadow_faults_are_caught_at_their_variants_captures() {
    use crate::floating::{Fault, with_fault};
    let ((items48, variants48), (items, variants)) = (dsim48(), dsim49());
    for (fault, name, at) in [
        (Fault::Faceshadow, "faceshadow", 20),
        (Fault::Shadowmiss, "shadowmiss", 36),
    ] {
        for (item, item48) in items.iter().zip(&items48) {
            let row = |v: &[Variant]| {
                let r = v
                    .iter()
                    .find(|r| r.0 == name && r.1 == item.name)
                    .expect(name);
                (r.2, r.3.clone())
            };
            let ((k, d49), (k48, d48)) = (row(&variants), row(&variants48));
            assert_eq!((k, k48), (at, at), "{name}: {}", item.name);
            let (end, digests) = with_fault(fault, || {
                let (s, commands) = level(item, P::PlayerMonstersEpisode2V4, false);
                play(item, s, &commands, |s| digests33(s, false))
            });
            assert_eq!(end, End::Whole, "{name}: {}", item.name);
            let first = |golden: &[String], d: &dyn Fn(&(String, String)) -> String| {
                digests.iter().zip(golden).position(|(a, b)| d(a) != *b)
            };
            assert_eq!(
                first(&item.captures, &|d| d.0.clone()),
                Some(k),
                "{name}: {}",
                item.name
            );
            assert_eq!(
                first(&item48.captures, &|d| d.1.clone()),
                Some(k),
                "{name}: {}",
                item.name
            );
            assert_eq!(
                (&digests[k].0, &digests[k].1),
                (&d49, &d48),
                "{name}: {}",
                item.name
            );
            eprintln!("planted {name}: {} caught at capture {k}", item.name);
        }
    }
}

/// The DSIM49 reader reads every capture of both items as the independent
/// encoder writes it from the genuine engine's dumps, and the DSIM48 reader
/// refuses each of them by its version.
#[test]
#[ignore = "needs WIRE33_CAPTURES from tools/reference/wire33_goldens.py --emit DIR"]
fn the_dsim49_reader_reads_every_genuine_capture() {
    let dir = PathBuf::from(std::env::var_os("WIRE33_CAPTURES").expect("WIRE33_CAPTURES"));
    let (items, _) = dsim49();
    let mut read = 0;
    for item in &items {
        for j in 0..item.captures.len() {
            let path = dir.join(&item.name).join(format!("{j:05}.bin"));
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let limits = DiagnosticLimits::default();
            assert_eq!(
                Diagnostic::decode_episode2_v3(&bytes, limits).err(),
                Some(DiagnosticError::Version(49))
            );
            match Diagnostic::decode_episode2_v4(&bytes, limits) {
                Ok(d) => assert_eq!(d.version(), 49),
                Err(e) => panic!("{}: capture {j} refused: {e:?}", item.name),
            }
            read += 1;
        }
    }
    eprintln!("DSIM49 reader: {read} captures read");
    assert_eq!(read, 262);
}

/// The two goldens, without the inputs: the same items, runs and variant
/// captures, and a different digest at every capture (the three values differ).
#[test]
fn the_wire_33_golden_repeats_the_shadow_bite_golden_over_dsim49() {
    let ((items48, variants48), (items, variants)) = (dsim48(), dsim49());
    let names = |i: &[Item]| {
        i.iter()
            .map(|i| (i.name.clone(), i.episode, i.map, i.wads.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&items), names(&items48));
    for (a, b) in items.iter().zip(&items48) {
        assert_eq!((a.captures.len(), b.captures.len()), (131, 131));
        assert!(
            a.captures.iter().zip(&b.captures).all(|(x, y)| x != y),
            "{}",
            a.name
        );
    }
    let rows = |v: &[Variant]| {
        v.iter()
            .map(|r| (r.0.clone(), r.1.clone(), r.2))
            .collect::<Vec<_>>()
    };
    assert_eq!(rows(&variants), rows(&variants48));
    assert_eq!(
        variants.iter().map(|v| v.2).collect::<Vec<_>>(),
        [20, 36, 20, 36]
    );
}
