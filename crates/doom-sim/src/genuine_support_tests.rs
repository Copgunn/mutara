//! What the vanilla profile's comparisons with the genuine engine share: the
//! goldens' rows, `R_InitTextures`' table, the DSIM49 state digest and reader, and
//! the planted faults (`episode1_items_genuine_tests`, `episode2_items_genuine_tests`).
use crate::*;
use doom_test_evidence::sha256;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) const SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];

pub(crate) fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}
/// The fields of a golden's rows, its schema line checked.
pub(crate) fn rows(name: &str, schema: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(repo("tests/reference").join(name)).expect(name);
    assert_eq!(
        text.lines().next(),
        Some(format!("#schema,{schema}").as_str())
    );
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}
pub(crate) fn mode(name: &str) -> GameMode {
    match name {
        "registered" => GameMode::Registered,
        "retail" => GameMode::Retail,
        _ => panic!("game mode {name}"),
    }
}
pub(crate) fn wad(bytes: &[u8]) -> doom_wad::Wad<'_> {
    doom_wad::Wad::parse(bytes, doom_wad::Limits::default()).expect("wad")
}
/// An input file: a committed one by its repository path, a generated one from the
/// directory the environment variable `dir` names.
pub(crate) fn input(name: &str, dir: &str) -> Vec<u8> {
    let path = if name.starts_with("tests/") {
        repo(name)
    } else {
        PathBuf::from(std::env::var_os(dir).unwrap_or_else(|| panic!("{dir} is not set")))
            .join(name)
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
/// `R_InitTextures`' table from the item's WADs in load order: the last
/// `TEXTURE1` and `TEXTURE2`, each `maptexture_t`'s name and height (r_data.c:463-533).
pub(crate) fn textures(wads: &[String], input: impl Fn(&str) -> Vec<u8>) -> TextureHeights {
    let mut last: [Option<Vec<u8>>; 2] = [None, None];
    for w in wads {
        let bytes = input(w);
        let wad = wad(&bytes);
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
pub(crate) fn framed<'a>(out: &mut Vec<u8>, fields: impl Iterator<Item = &'a StateField>) {
    for f in fields {
        out.extend((f.path().len() as u32).to_le_bytes());
        out.extend(f.path().as_bytes());
        out.extend((f.value().len() as u64).to_le_bytes());
        out.extend(f.value());
    }
}
pub(crate) fn digest(snap: &Snapshot) -> String {
    assert_eq!(snap.version(), 49);
    let kept = |f: &&StateField| !f.path().starts_with("map.") && !f.path().starts_with("events.");
    let mut body = b"DSIM".to_vec();
    body.extend(49_u32.to_le_bytes());
    body.extend((snap.fields().filter(kept).count() as u64).to_le_bytes());
    framed(&mut body, snap.fields().filter(kept));
    let sounds = |f: &&StateField| f.path().starts_with("events.sounds.");
    framed(&mut body, snap.fields().filter(sounds));
    sha256(&body)
}
pub(crate) fn map_digest(s: &Simulation) -> String {
    let (snap, mut body) = (s.snapshot(), Vec::new());
    framed(
        &mut body,
        snap.fields().filter(|f| f.path().starts_with("map.")),
    );
    sha256(&body)
}
pub(crate) fn read(bytes: &[u8]) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v4(bytes, DiagnosticLimits::default()).map(|d| d.version())
}

/// Runs `f` for 0 to `n` on four threads and returns what it reported.
pub(crate) fn each(n: usize, f: impl Fn(usize) -> Option<String> + Sync) -> Vec<String> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    if let Some(what) = f(i) {
                        out.lock().unwrap().push(what);
                    }
                }
            });
        }
    });
    out.into_inner().unwrap()
}

/// Runs a play with one fault planted.
pub(crate) type Under = fn(&mut dyn FnMut());
macro_rules! faults {
    ($m:ident: $($f:ident)*) => {
        [$((
            stringify!($f).to_lowercase(),
            (|f: &mut dyn FnMut()| crate::$m::with_fault(crate::$m::Fault::$f, f)) as Under,
        )),*]
    };
}
pub(crate) use faults;
