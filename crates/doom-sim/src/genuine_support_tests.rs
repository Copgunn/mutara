//! What the vanilla profile's comparisons with the genuine engine share: the
//! goldens' rows, `R_InitTextures`' table, the DSIM49 state digest and reader, and
//! the planted faults (`episode1_items_genuine_tests`,
//! `episode1_mechanisms_genuine_tests`, `episode2_items_genuine_tests`).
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
    digest_of(&snap.canonical_bytes())
}
/// The golden's `#state` digest of a capture's canonical bytes, whose framing is read
/// here and not by the reader under test: `DSIM`, the version word, the number of
/// fields, then per field its path and value, each after its length.
pub(crate) fn digest_of(bytes: &[u8]) -> String {
    assert_eq!(
        (&bytes[..4], bytes[4..8] == [49, 0, 0, 0]),
        (&b"DSIM"[..], true)
    );
    let long = |at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap()) as usize;
    let (mut at, mut kept, mut state, mut sounds) = (16, 0_u64, Vec::new(), Vec::new());
    for _ in 0..long(8) {
        let from = at;
        let path = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let name = &bytes[at + 4..at + 4 + path];
        at += 4 + path;
        at += 8 + long(at);
        if name.starts_with(b"events.sounds.") {
            sounds.extend_from_slice(&bytes[from..at]);
        } else if !name.starts_with(b"map.") && !name.starts_with(b"events.") {
            kept += 1;
            state.extend_from_slice(&bytes[from..at]);
        }
    }
    assert_eq!(at, bytes.len(), "the capture's end");
    let mut body = [&b"DSIM"[..], &49_u32.to_le_bytes(), &kept.to_le_bytes()].concat();
    body.extend(state);
    body.extend(sounds);
    sha256(&body)
}
pub(crate) fn map_digest(s: &Simulation) -> String {
    map_digest_of(&s.snapshot())
}
pub(crate) fn map_digest_of(snap: &Snapshot) -> String {
    let mut body = Vec::new();
    framed(
        &mut body,
        snap.fields().filter(|f| f.path().starts_with("map.")),
    );
    sha256(&body)
}
pub(crate) fn read(bytes: &[u8]) -> Result<u32, DiagnosticError> {
    Diagnostic::decode_episode2_v4(bytes, DiagnosticLimits::default()).map(|d| d.version())
}
/// Reads the encoder's captures `files` (path and golden digest): each must have its
/// golden digest and, read by the DSIM49 reader, encode to the same bytes; the first
/// is refused with its version word changed, cut by a byte and with a byte added.
/// Returns those not read, by their path under `dir`.
pub(crate) fn read_files(dir: &Path, files: &[(PathBuf, &String)]) -> Vec<String> {
    let bytes = |path: &Path| std::fs::read(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let mut refused = each(files.len(), |i| {
        let (path, want) = &files[i];
        let (b, limits) = (bytes(path), DiagnosticLimits::default());
        assert_eq!(&&digest_of(&b), want, "{path:?}");
        let error = match Diagnostic::decode_episode2_v4(&b, limits) {
            Ok(d) => {
                assert_eq!(d.encode(limits).as_ref(), Ok(&b), "{path:?}");
                return None;
            }
            Err(e) => e,
        };
        let name = path.strip_prefix(dir).expect("under the directory");
        Some(format!("{}: {error:?}", name.display()))
    });
    let first = bytes(&files[0].0);
    let mut other = first.clone();
    other[4] = 48;
    assert_eq!(read(&other), Err(DiagnosticError::Version(48)));
    assert!(read(&first[..first.len() - 1]).is_err(), "a byte cut");
    assert!(read(&[&first[..], &[0]].concat()).is_err(), "a byte added");
    refused.sort_unstable();
    let (n, all) = (files.len() - refused.len(), files.len());
    eprintln!("{n} of {all} genuine captures read");
    refused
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

/// An `L` row and its captures.
pub(crate) struct Level {
    pub(crate) map: u8,
    /// The first session tic of the level.
    pub(crate) tic: usize,
    pub(crate) gametic: u64,
    pub(crate) start: String,
    pub(crate) p_random: u8,
    /// `attackdown` and `usedown` after the intermission (wi_stuff.c:1470-1498).
    pub(crate) latches: (bool, bool),
    pub(crate) end: String,
    pub(crate) map_sha256: String,
    pub(crate) captures: Vec<String>,
}
#[derive(Default)]
pub(crate) struct Item {
    pub(crate) name: String,
    pub(crate) wads: Vec<String>,
    pub(crate) demo: String,
    /// The `D` row: the SHA-256 of the demo and of each WAD, and the `gameskill` of
    /// every dump of the genuine run (none without a dump).
    pub(crate) demo_sha256: String,
    pub(crate) wads_sha256: Vec<String>,
    pub(crate) gameskill: Option<u8>,
    /// The strict run's load and tic dumps (a later level's load is not among them).
    pub(crate) run_captures: usize,
    pub(crate) levels: Vec<Level>,
}
impl Item {
    pub(crate) fn captures(&self) -> impl Iterator<Item = &String> {
        self.levels.iter().flat_map(|l| &l.captures)
    }
}
pub(crate) struct Variant {
    pub(crate) name: String,
    pub(crate) item: String,
    /// The first capture (level, capture) differing from the genuine run.
    pub(crate) first: Option<(usize, usize)>,
    pub(crate) digest: String,
}
#[derive(Default)]
pub(crate) struct Golden {
    pub(crate) items: Vec<Item>,
    pub(crate) variants: Vec<Variant>,
    /// The `U`, `T`, `W`, `O` and `F` rows.
    pub(crate) facts: Vec<Vec<String>>,
}
/// The golden of `tools/reference/episode1_item_goldens.py`'s set `set`.
pub(crate) fn golden_set(set: &str) -> Golden {
    let mut g = Golden::default();
    let schema = format!("DOOM-EPISODE1-{}-STATE-v1", set.to_uppercase());
    for f in rows(&format!("episode1_{set}_state.txt"), &schema) {
        let int = |k: usize| f[k].parse::<usize>().unwrap_or_else(|_| panic!("{f:?}"));
        match f[0].as_str() {
            "I" => g.items.push(Item {
                name: f[1].clone(),
                wads: f[6].split(';').map(str::to_owned).collect(),
                demo: f[7].clone(),
                demo_sha256: String::new(),
                wads_sha256: Vec::new(),
                gameskill: None,
                run_captures: int(4),
                levels: Vec::new(),
            }),
            "D" => {
                let item = g.items.last_mut().expect("an I row");
                assert_eq!(item.name, f[1]);
                item.demo_sha256.clone_from(&f[2]);
                item.gameskill = f[3].parse().ok();
                item.wads_sha256 = f[4].split(';').map(str::to_owned).collect();
            }
            "L" => g.items.last_mut().expect("an I row").levels.push(Level {
                map: int(3) as u8,
                tic: int(4),
                gametic: int(5) as u64,
                start: f[6].clone(),
                p_random: int(7) as u8,
                latches: (f[8] == "1", f[9] == "1"),
                end: f[10].clone(),
                map_sha256: f[12].clone(),
                captures: Vec::with_capacity(int(11)),
            }),
            "C" => {
                let level = g.items.last_mut().and_then(|i| i.levels.last_mut());
                let captures = &mut level.expect("an L row").captures;
                assert_eq!(captures.len(), int(3));
                captures.extend_from_slice(&f[4..]);
            }
            "V" => g.variants.push(Variant {
                name: f[1].clone(),
                item: f[2].clone(),
                first: f[3].parse().ok().zip(f[4].parse().ok()),
                digest: f[5].clone(),
            }),
            _ => g.facts.push(f),
        }
    }
    g
}
impl Golden {
    pub(crate) fn item(&self, name: &str) -> &Item {
        self.items.iter().find(|i| i.name == name).expect(name)
    }
    /// The rows of `kind` about `item`, from the third column on.
    pub(crate) fn about(&self, kind: &str, item: &str) -> Vec<&[String]> {
        let of = self.facts.iter().filter(|f| f[0] == kind && f[1] == item);
        of.map(|f| &f[2..]).collect()
    }
    /// The value of the `O` row `fact` of `item`.
    pub(crate) fn fact(&self, item: &str, fact: &str) -> &str {
        let rows = self.about("O", item);
        let row = rows.iter().find(|f| f[0] == fact);
        &row.unwrap_or_else(|| panic!("{item} {fact}"))[1]
    }
    /// The variants' names, in order.
    pub(crate) fn variant_names(&self) -> String {
        names(self.variants.iter().map(|v| v.name.as_str()))
    }
    /// Every item's demo and WADs are the files the genuine engine ran, and the skill
    /// the port starts them with is the genuine `gameskill`.
    pub(crate) fn every_input_is_the_genuine_runs(&self) -> bool {
        self.items.iter().all(|i| {
            let demo = file(&i.demo);
            let (h, _) = demo::parse_demo_episode(&demo).expect("a demo");
            let skill = h.start(GameMode::Registered).skill;
            let wads = i.wads.iter().map(|w| sha256(&file(w)));
            sha256(&demo) == i.demo_sha256
                && wads.eq(i.wads_sha256.iter().cloned())
                && i.gameskill.map_or(i.levels.is_empty(), |g| g == skill)
        })
    }
    /// Every dump of every run is a capture, each later level's load dump added.
    pub(crate) fn every_dump_is_compared(&self) -> bool {
        let of = |i: &Item| i.run_captures + i.levels.len().saturating_sub(1);
        self.items.iter().all(|i| i.captures().count() == of(i))
    }
}
/// The distinct names, sorted, with a space between.
pub(crate) fn names<'a>(all: impl Iterator<Item = &'a str>) -> String {
    let all: std::collections::BTreeSet<&str> = all.collect();
    all.into_iter().collect::<Vec<_>>().join(" ")
}

/// `rbx.wad` with every line special 52 of `E1M1` made 124, as the golden's tool
/// makes it (`maplinedef_t`: 14 bytes, the special at 6).
pub(crate) fn secret_wad() -> Vec<u8> {
    let mut bytes = input("tests/reference/m6a_wads/rbx.wad", "");
    let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
    let directory = word(&bytes, 8);
    let map = wad(&bytes).find("E1M1").expect("E1M1");
    let entry = directory + 16 * (map + 2);
    assert!(bytes[entry + 8..].starts_with(b"LINEDEFS"));
    let (at, size) = (word(&bytes, entry), word(&bytes, entry + 4));
    for line in bytes[at..at + size].chunks_exact_mut(14) {
        if line[6..8] == [52, 0] {
            line[6] = 124;
        }
    }
    bytes
}
pub(crate) fn file(name: &str) -> Vec<u8> {
    match name {
        "rbx124.wad" => secret_wad(),
        name => input(name, ""),
    }
}

/// Changes planted in a play: a level's start, a loaded level, the demo's commands.
pub(crate) struct Plant {
    pub(crate) start: fn(usize, &mut LevelStart),
    pub(crate) level: fn(&mut Simulation),
    pub(crate) commands: fn(&mut [TicCommand]),
}
pub(crate) const NONE: Plant = Plant {
    start: |_, _| {},
    level: |_| {},
    commands: |_| {},
};

/// One play of an item over all its levels.
#[derive(Default)]
pub(crate) struct Play {
    pub(crate) digests: Vec<Vec<String>>,
    /// How each level starts and its `P_Random` index, before any planted change.
    pub(crate) starts: Vec<(&'static str, u8)>,
    /// How each level played to its last capture ended, in the golden's words.
    pub(crate) ends: Vec<&'static str>,
    /// The refused session tic, the state before it kept.
    pub(crate) refusal: Option<(usize, SimError)>,
    /// The captures the DSIM49 reader refuses.
    pub(crate) unread: Vec<(usize, usize)>,
    /// Each later level's load capture with the command of the tic before the load.
    pub(crate) commanded: Vec<(usize, String)>,
    /// The digest of the map fields at each level's load, and whether every later
    /// capture of the level has the same.
    pub(crate) maps: Vec<(String, bool)>,
}
impl Play {
    pub(crate) fn take(&mut self, s: &Simulation) {
        let snap = s.snapshot();
        let level = self.digests.len() - 1;
        let captures = &mut self.digests[level];
        if read(&snap.canonical_bytes()) != Ok(49) {
            self.unread.push((level, captures.len()));
        }
        captures.push(digest(&snap));
        let map = map_digest_of(&snap);
        match self.maps.get_mut(level) {
            Some((load, same)) => *same &= *load == map,
            None => self.maps.push((map, true)),
        }
    }
    /// The captures (level, capture) whose digest is not the golden's.
    pub(crate) fn differences(&self, item: &Item) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (k, (a, l)) in self.digests.iter().zip(&item.levels).enumerate() {
            let both = a.iter().zip(&l.captures).enumerate();
            out.extend(both.filter(|(_, (a, b))| a != b).map(|(j, _)| (k, j)));
        }
        out
    }
    pub(crate) fn difference(&self, item: &Item) -> Option<(usize, usize)> {
        self.differences(item).first().copied()
    }
    pub(crate) fn len(&self) -> usize {
        self.digests.iter().map(Vec::len).sum()
    }
}

pub(crate) fn load(
    item: &Item,
    k: usize,
    start: LevelStart,
) -> Result<Simulation, LevelStartError> {
    let (h, _) = demo::parse_demo_episode(&file(&item.demo)).expect("a demo");
    let level = &item.levels[k];
    assert_eq!(h.episode, 1);
    let bytes = file(&item.wads[0]);
    let name = format!("E1M{}", level.map);
    let m = doom_map::Map::from_wad(&wad(&bytes), &name, doom_map::MapLimits::default());
    Simulation::original_player_episode2_v4_level_at(
        m.expect("map"),
        1,
        level.map,
        SKILLS[usize::from(h.start(GameMode::Registered).skill)],
        h.parameters,
        textures(&item.wads, file),
        GameMode::Registered,
        MapContextOptions::default(),
        start,
        level.gametic,
    )
}

/// One session tic: `G_Ticker` toggles `paused` on a byte with bit 7 and low bits 01
/// (g_game.c:698-708), then `P_Ticker` returns at once when it is set (p_tick.c:135-136).
pub(crate) fn session_tic(
    s: &mut Simulation,
    paused: &mut bool,
    c: TicCommand,
) -> Result<(), SimError> {
    let none = TicCommand::default();
    let next = *paused ^ (c.buttons & 0x83 == 0x81);
    let r = if next {
        s.paused_tic([c, none, none, none])
    } else {
        s.advance([c, none, none, none])
    };
    *paused = next;
    r
}

/// The digest of a load capture whose four command fields hold `c`. `G_Ticker` runs the
/// load before it writes `players[0].cmd` (g_game.c:617-650, 662-667), so the original's
/// load holds the command of the tic before, which nothing reads before it is written.
fn commanded(s: &Simulation, c: TicCommand) -> String {
    let mut bytes = s.snapshot().canonical_bytes();
    let values: [(&str, &[u8]); 4] = [
        ("player.0.forward", &c.forward.to_le_bytes()),
        ("player.0.side", &c.side.to_le_bytes()),
        ("player.0.angle_turn", &c.angle_turn.to_le_bytes()),
        ("player.0.buttons", &[c.buttons]),
    ];
    for (path, value) in values {
        let head = [&(path.len() as u32).to_le_bytes()[..], path.as_bytes()].concat();
        let head = [&head[..], &(value.len() as u64).to_le_bytes()].concat();
        let at = bytes.windows(head.len()).position(|w| w == head);
        let at = at.expect(path) + head.len();
        bytes[at..at + value.len()].copy_from_slice(value);
    }
    digest_of(&bytes)
}

/// Plays every level of the item to its last capture, and `past` tics on. A later
/// level starts with what [`Simulation::level_finish`] says the player carries and
/// the genuine latches of the intermission (wi_stuff.c:1470-1498), or reborn when he
/// is dead (g_game.c:479-480, p_mobj.c:659-660), and unpaused (g_game.c:494).
pub(crate) fn play(item: &Item, past: usize, plant: &Plant) -> Play {
    let (_, d) = demo::parse_demo_episode(&file(&item.demo)).expect("a demo");
    let mut commands = d.commands;
    (plant.commands)(&mut commands);
    let mut p = Play::default();
    let mut start = LevelStart::NewGame;
    for (k, level) in item.levels.iter().enumerate() {
        let (kind, p_random) = match &start {
            LevelStart::NewGame => ("new", 0),
            LevelStart::Carried(c) => ("carried", c.p_random),
            LevelStart::Reborn { p_random } => ("reborn", *p_random),
        };
        p.starts.push((kind, p_random));
        (plant.start)(k, &mut start);
        let mut s = load(item, k, start).expect(&item.name);
        (plant.level)(&mut s);
        p.digests.push(Vec::new());
        p.take(&s);
        if k > 0 {
            p.commanded
                .push((k, commanded(&s, commands[level.tic - 1])));
        }
        let mut paused = false;
        let tics = commands.iter().enumerate().skip(level.tic);
        for (tic, c) in tics.take(level.captures.len() - 1 + past) {
            let mut again = paused;
            if let Err(e) = session_tic(&mut s, &mut paused, *c) {
                assert_eq!(session_tic(&mut s, &mut again, *c), Err(e), "a retry");
                let kept = digest(&s.snapshot());
                assert_eq!(Some(&kept), p.digests[k].last(), "the state kept");
                p.refusal = Some((tic, e));
                return p;
            }
            p.take(&s);
        }
        let finish = s.level_finish().expect("finish");
        let (end, stop) = match (finish.exit, finish.reborn) {
            (Some(LevelExit::Normal), _) => ("exit", Some(SimError::LevelExited)),
            (Some(LevelExit::Secret), _) => ("secret", Some(SimError::LevelExited)),
            (None, true) => ("reborn", Some(SimError::PlayerReborn)),
            (None, false) => ("demo", None),
        };
        p.ends.push(end);
        if let Some(stop) = stop {
            assert_eq!(s.advance([TicCommand::default(); 4]), Err(stop), "{end}");
        }
        if let Some(next) = item.levels.get(k + 1) {
            start = match finish.carried {
                Some(mut c) if !finish.reborn => {
                    (c.attack_down, c.use_down) = next.latches;
                    LevelStart::Carried(c)
                }
                _ => LevelStart::Reborn {
                    p_random: finish.p_random,
                },
            };
        }
    }
    p
}

/// Plays every item to its end, or to its row of `refused` (the refused session tic,
/// the state before it kept), and requires of it: the golden's digest at every
/// capture, each read by the DSIM49 reader; each level's map fields at every capture,
/// its start and `P_Random` index; the genuine end of each level. A later level's load
/// capture may instead equal the golden's with the command of the tic before the load
/// ([`commanded`]).
pub(crate) fn compare(g: &Golden, refused: &[(&str, usize, SimError)]) -> Compared {
    let (compared, apart) = (AtomicUsize::new(0), Mutex::new((Vec::new(), Vec::new())));
    let wrong = each(g.items.len(), |i| {
        let item = &g.items[i];
        let end = refused.iter().find(|r| r.0 == item.name);
        // BARRELF's freed read is in the tic the runner's witness ends before its dump.
        let past = usize::from(end.is_some_and(|e| e.1 + 1 == item.captures().count()));
        let p = play(item, past, &NONE);
        compared.fetch_add(p.len(), Ordering::Relaxed);
        let taken = end.map_or(item.captures().count(), |e| e.1 + 1);
        let ends = item.levels.iter().map(|l| l.end.as_str());
        let mut good = p.len() == taken && p.refusal == end.map(|e| (e.1, e.2));
        good &= end.is_some() || ends.eq(p.ends.iter().copied());
        let but_command = |(k, j): (usize, usize)| {
            let of = p.commanded.iter().find(|c| j == 0 && c.0 == k);
            of.is_some_and(|c| c.1 == item.levels[k].captures[0])
        };
        good &= p.differences(item).into_iter().all(but_command);
        let named = |at: &(usize, usize)| format!("{} {}:{}", item.name, at.0, at.1);
        {
            let mut apart = apart.lock().unwrap();
            apart.0.extend(p.unread.iter().map(named));
            apart.1.extend(p.differences(item).iter().map(named));
        }
        for (k, l) in item.levels.iter().enumerate() {
            good &= p.starts[k] == (&l.start, l.p_random);
            good &= p.maps[k] == (l.map_sha256.clone(), true);
        }
        let what = (p.len(), p.refusal, p.difference(item), p.ends);
        (!good).then(|| format!("{}: {what:?}", item.name))
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (captures, (mut unread, mut loads)) = (compared.into_inner(), apart.into_inner().unwrap());
    unread.sort_unstable();
    loads.sort_unstable();
    let equal = captures - loads.len();
    eprintln!(
        "{} items, {equal} captures equal, {loads:?} but for the command",
        g.items.len()
    );
    Compared {
        captures,
        unread,
        loads,
    }
}
/// What [`compare`] found, the captures as `item level:capture`.
pub(crate) struct Compared {
    pub(crate) captures: usize,
    /// Those the DSIM49 reader refuses.
    pub(crate) unread: Vec<String>,
    /// The later levels' load captures equal but for the command before the load.
    pub(crate) loads: Vec<String>,
}

/// Plays each variant's item with its fault planted, or without one as `other`
/// changes it, and requires the first capture unlike the golden's to be the variant's
/// and to have the altered genuine engine's digest.
pub(crate) fn caught(g: &Golden, planted: &[(&Variant, Option<&Under>)], other: &Plant) {
    let wrong = each(planted.len(), |i| {
        let (v, fault) = planted[i];
        let (item, mut p) = (g.item(&v.item), None);
        match fault {
            Some(under) => under(&mut || p = Some(play(item, 0, &NONE))),
            None => p = Some(play(item, 0, other)),
        }
        let (p, first) = (p.expect("a play"), v.first.expect("a differing capture"));
        let got = p.digests.get(first.0).and_then(|l| l.get(first.1));
        (p.difference(item) != Some(first) || got != Some(&v.digest)).then(|| {
            let what = (p.difference(item), p.refusal);
            format!("{} on {}: {what:?}, not {first:?}", v.name, v.item)
        })
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// [`read_files`] on every capture under the directory the environment variable `dir`
/// names (`--emit` of the golden's tool): their number and those refused.
pub(crate) fn read_captures(g: &Golden, dir: &str) -> (usize, Vec<String>) {
    let dir = std::env::var_os(dir).unwrap_or_else(|| panic!("{dir} is not set"));
    let (dir, mut files) = (Path::new(&dir), Vec::new());
    for item in &g.items {
        for (k, l) in item.levels.iter().enumerate() {
            let of = |j: usize| dir.join(&item.name).join(format!("{k}_{j:05}.bin"));
            files.extend(l.captures.iter().enumerate().map(|(j, d)| (of(j), d)));
        }
    }
    (files.len(), read_files(dir, &files))
}
