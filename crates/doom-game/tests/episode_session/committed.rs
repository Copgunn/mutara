//! The items whose genuine streams are committed, played by the session doom-play runs.
//!
//! The streams of an item are the genuine linuxdoom-1.10 runner's: the session rows, the frames at
//! each screen size, the sound rows, every melt's screens and step pictures, the paused frames and
//! music calls, and the genuine mixer's buffers on that sound stream. The state digests, and each
//! load's map digest and kind of start, are the independent DSIM49 encoder's over the genuine dumps. An item is compared with every stream it
//! has; [`equal`] checks that each genuine row is compared.
use super::*;

/// An item: its inputs, and where each stream is under `tests/reference` (`{sb}` is the screen
/// size). A path of a stream the item lacks names no file.
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub name: String,
    pub mode: Option<SessionMode>,
    pub wads: Vec<String>,
    pub lmp: String,
    session: String,
    frames: String,
    sound: String,
    mixer: String,
    melts: String,
    pause: String,
    /// The file of the state digests and the item's name there.
    state: Option<(&'static str, String)>,
    /// The genuine run's end: `marker`, or `error:` and `I_Error`'s message.
    end: String,
    /// The genuine run's tics, where a manifest gives them (0: the demo's commands).
    tics: usize,
    /// A WAD file by its place in `wads`, changed in memory.
    changed: Option<(usize, Vec<u8>)>,
}

const EPISODE_1_STATE: &str = "episode1_items_state.txt";
const SKILLS_STATE: &str = "episode1_skills_state.txt";
/// The skill 0 and 1 runs of FINRET's demo (tools/reference/wire28_fin.py).
const EASY_FINALES: [&str; 2] = ["FIN0", "FIN1"];
/// The Nightmare and pause items whose WAD is `m6b.wad`, those on `episode.wad` or `rbx.wad`, and
/// those whose every stream is in `wire29_session/`.
const NIGHTMARE: [&str; 17] = [
    "AMMO4", "BITS4", "BITS3", "CLAMP5", "REACT4", "REACT3", "REACT3F", "FAST4", "FAST3", "FAST3F",
    "RESP4", "RESP3", "RESP3R", "GIB4", "BLOCK4", "PAUSE", "PAUSE0",
];
const PAUSED_CHAINS: [&str; 2] = ["PAUSEWI", "PAUSEFIN"];
const PAUSED_LOADS: [&str; 6] = [
    "DEADSPEC", "LOADP", "TURBOP", "REBORNP", "MELTP", "DEADEXIT",
];

/// A file of `tests/reference`.
pub fn reference(path: &str) -> String {
    let text = std::fs::read_to_string(root(&format!("tests/reference/{path}"))).expect(path);
    text.replace("\r\n", "\n")
}

fn exists(path: &str) -> bool {
    !path.is_empty() && root(&format!("tests/reference/{path}")).exists()
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    let v = v.as_array().expect("an array").iter();
    v.map(|w| w.as_str().expect("text").to_owned()).collect()
}

/// An item of a manifest (`m6a_manifest.json`, `m6a2_manifest.json`) with its genuine run's record
/// (`results`), its streams under `dir`_session and so on.
fn listed(name: &str, manifest: &str, dir: &str, results: &serde_json::Value) -> Option<Item> {
    let m: serde_json::Value = serde_json::from_str(&reference(manifest)).expect(manifest);
    let items = m["items"].as_array().expect("items").iter();
    let i = items.into_iter().find(|i| i["name"] == name)?;
    let r = &results[name];
    let stream = |kind: &str, file: &str| format!("{dir}_{kind}/{name}{file}");
    Some(Item {
        name: name.into(),
        mode: Some(if i["mode"] == "retail" {
            SessionMode::Retail
        } else {
            SessionMode::Registered
        }),
        wads: strings(&m["wadsets"][i["wadset"].as_str().expect("a WAD set")]),
        lmp: i["lmp"].as_str().expect("a demo").into(),
        session: stream("session", ".session"),
        frames: stream("frames", ".sb{sb}.frames"),
        sound: stream("sound", ".sound"),
        mixer: format!("m6a_mixer/goldens/{name}.golden"),
        melts: format!("m6a2_melt/{name}.sb{{sb}}.melt"),
        end: r["end"].as_str().expect("an end").into(),
        tics: r["session_tics"].as_u64().expect("tics") as usize,
        ..Item::default()
    })
}

fn paused(name: &str) -> Item {
    let own = PAUSED_LOADS.contains(&name);
    let first = match name {
        "DEADEXIT" => "m6a_wads/rbx",
        _ if (own && name != "TURBOP") || PAUSED_CHAINS.contains(&name) => "m6a_wads/episode",
        _ => "m6b_wads/m6b",
    };
    let first = format!("tests/reference/{first}.wad");
    let gfx = "tests/reference/m6b_wads/m6b_gfx.wad";
    let shared = WADSET.iter().copied().chain([gfx]).map(String::from);
    let stream = |kind: &str, file: &str| format!("{kind}/{name}{file}");
    let dir = |kind| if own { "wire29_session" } else { kind };
    let session = stream("m6b_session", ".session");
    let mut item = Item {
        name: name.into(),
        mode: Some(SessionMode::Registered),
        wads: std::iter::once(first).chain(shared).collect(),
        lmp: format!("tests/reference/{}/{name}.lmp", dir("m6b_scripts")),
        session: if exists(&session) {
            session
        } else {
            stream("wire29_session", ".session")
        },
        frames: stream(dir("m6b_frames"), ".sb{sb}.frames"),
        sound: stream(dir("m6b_sound"), ".sound"),
        mixer: stream("wire29_mixer/goldens", ".golden"),
        melts: stream("wire29_session", ".sb{sb}.melt"),
        pause: stream("m6b_pause", ".sb{sb}.txt"),
        state: Some((EPISODE_1_STATE, format!("nightmare/{name}"))),
        end: "marker".into(),
        ..Item::default()
    };
    if own {
        item.pause = stream("wire29_session", ".sb{sb}.pause");
        item.state = Some((EPISODE_1_STATE, format!("pause/{name}")));
    }
    item
}

/// The item `name`.
pub fn item(name: &str) -> Item {
    if NIGHTMARE.contains(&name) || PAUSED_CHAINS.contains(&name) || PAUSED_LOADS.contains(&name) {
        return paused(name);
    }
    let json = |p: &str| -> serde_json::Value { serde_json::from_str(&reference(p)).expect(p) };
    if name.starts_with("FULL") {
        let results = &json("m6a2_results.json")["full_crawl"];
        let i = listed(name, "m6a2_manifest.json", "m6a2", results).expect(name);
        // The mixer's buffers follow from the sound stream and the sound lumps alone: these items
        // are FINREG and FINRET with another font, and their genuine sound streams are the same.
        let twin = name.replace("FULL", "FIN");
        assert_eq!(
            reference(&i.sound),
            reference(&format!("m6a_sound/{twin}.sound"))
        );
        return Item {
            mixer: format!("m6a_mixer/goldens/{twin}.golden"),
            ..i
        };
    }
    let base = if EASY_FINALES.contains(&name) {
        "FINRET"
    } else {
        name
    };
    let results = &json("m6a_results.json")["items"];
    let i = listed(base, "m6a_manifest.json", "m6a", results).expect(name);
    if name != base {
        let r = &json("wire28_fin/results.json")["items"][name];
        let under = |p: &str| format!("wire28_fin/{}", p.replace(base, name));
        return Item {
            name: name.into(),
            lmp: format!("tests/reference/wire28_fin/{name}.lmp"),
            session: under(&i.session),
            frames: under(&i.frames),
            sound: under(&i.sound),
            mixer: under(&i.mixer),
            melts: under(&i.melts),
            state: Some((SKILLS_STATE, format!("skills/{name}"))),
            tics: r["session_tics"].as_u64().expect("tics") as usize,
            ..i
        };
    }
    let state = match name {
        "SKILL0" | "SKILL1" => Some((SKILLS_STATE, format!("skills/{name}"))),
        "SKILL2" | "SKILL3" | "FINREG" | "FINRET" | "NOHELP2" | "NOVICTOR" => None,
        _ => Some((EPISODE_1_STATE, format!("session/{name}"))),
    };
    Item { state, ..i }
}

/// FINREG with a lump of the finale's text renamed in its WAD, as the genuine run `name` of
/// `m6a2_victory_stops/stops.json` had it, and that run's record: it ends in `I_Error` at the
/// record's `stop_tic`, -1 before tic 0.
pub fn victory_stop(name: &str) -> (Item, serde_json::Value) {
    let stops: serde_json::Value =
        serde_json::from_str(&reference("m6a2_victory_stops/stops.json")).expect("JSON");
    let rec = stops["items"][name].clone();
    let renamed = match name {
        "NOFLAT" => "FLOOR4_8",
        "NOGLYPH" => "STCFN079",
        "NOFONT" => "STCFN",
        n => panic!("{n}: no such run"),
    };
    let mut finreg = item("FINREG");
    let wad = finreg.wads.iter().position(|w| rec["wad"] == **w).unwrap();
    let mut b = finreg.files()[wad].clone();
    let word = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let (count, directory) = (word(&b, 4), word(&b, 8));
    for at in (0..count).map(|k| directory + 16 * k + 8) {
        if b[at..at + 8].starts_with(renamed.as_bytes()) {
            b[at] = b'_';
        }
    }
    let run = rec["wad_sha256"].as_str();
    assert_eq!(run, Some(&*sha256(&b)), "{name}: the genuine run's WAD");
    let (tic, stop) = (rec["stop_tic"].as_i64(), rec["stop"].as_str());
    finreg.change(wad, b, tic.unwrap().max(0) as usize, stop.unwrap());
    (finreg, rec)
}

impl Item {
    /// The tics and the message of a genuine run that ends in `I_Error`.
    pub fn stop(&self) -> Option<(usize, &str)> {
        let message = self.end.strip_prefix("error:");
        message.map(|m| (self.tics, m))
    }

    /// The item with the WAD at `at` replaced and its run ending in `I_Error` at `tic`: the rows
    /// before it are the item's own.
    pub fn change(&mut self, at: usize, wad: Vec<u8>, tic: usize, message: &str) {
        self.changed = Some((at, wad));
        (self.tics, self.end) = (tic, format!("error:{message}"));
    }

    /// The bytes of the item's WAD files, in load order.
    pub fn files(&self) -> Vec<Vec<u8>> {
        let read = |p: &String| std::fs::read(root(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
        let mut files: Vec<Vec<u8>> = self.wads.iter().map(read).collect();
        if let Some((at, wad)) = &self.changed {
            files[*at].clone_from(wad);
        }
        files
    }

    /// The item's committed demo.
    pub fn demo(&self) -> Vec<u8> {
        std::fs::read(root(&self.lmp)).unwrap_or_else(|e| panic!("{}: {e}", self.lmp))
    }

    /// The item's data, commands, settings and parameters at screen size `sb`, in its own mode.
    pub fn loaded(&self, sb: u8) -> Loaded {
        load_files(
            &self.name,
            &self.files(),
            &self.demo(),
            sb,
            self.mode.unwrap(),
        )
    }

    /// The genuine streams at screen size `sb`.
    pub fn golden(&self, sb: u8) -> Golden {
        let at = |p: &str| p.replace("{sb}", &sb.to_string());
        let some = |p: &str| exists(&at(p)).then(|| reference(&at(p)));
        let (session, heard) = (reference(&self.session), some(&self.sound));
        let sound = parse_sound(heard.as_deref().unwrap_or_default());
        // The melts at size 10 have a directory of their own.
        let melts = match sb {
            10 => self
                .melts
                .replace("m6a2_melt", "m6a_melt")
                .replace(".sb{sb}", ""),
            _ => self.melts.clone(),
        };
        let melts = some(&melts).or_else(|| some(&self.melts));
        let device = |l: &&str| !l.starts_with("d ") && !l.starts_with("q ");
        let rows = |t: String| t.lines().filter(device).map(String::from).collect();
        Golden {
            captures: self.captures(),
            loads: self.loads(),
            frames: some(&self.frames).map(|t| parse_frames(&self.frames, &t)),
            sound_rows: sound.values().map(Vec::len).sum(),
            sound,
            totals: [z_row(&session), z_row(heard.as_deref().unwrap_or_default())],
            session: Rows::parse(&session),
            e2: vec![],
            pause: some(&self.pause).map(|t| parse_pause(&t)),
            melts: melts.map(|t| parse_melts(&self.melts, &t)),
            mixer: some(&self.mixer).map(rows),
            stop: self.stop().map(|(t, m)| (t, m.to_owned())),
        }
    }

    /// The state digest of each session tic in a level but a later level's capture 0, which is
    /// inside its load tic: capture `j` of a level is its state after `j` session tics.
    fn captures(&self) -> BTreeMap<i64, (i64, i64, String)> {
        let Some((file, name)) = &self.state else {
            return BTreeMap::new();
        };
        state_digests(&reference(file), name)
    }

    /// Each load of the item, where a file of state digests has the item (its L rows: item, level,
    /// map, load tic, the start's `gametic` and kind; the map digest is the twelfth column).
    fn loads(&self) -> BTreeMap<i64, Load> {
        let Some((file, name)) = &self.state else {
            return BTreeMap::new();
        };
        let (text, mut out) = (reference(file), BTreeMap::new());
        for l in text.lines() {
            let f: Vec<&str> = l.split(',').collect();
            if f[0] == "L" && f[1] == *name {
                let n = |i: usize| f[i].parse::<i64>().expect(l);
                let load = Load {
                    map: n(3),
                    start: f[6].into(),
                    map_sha256: f[12].into(),
                };
                out.insert(load_tic(n(2), n(4)), load);
            }
        }
        assert!(!out.is_empty(), "{name}: no loads");
        out
    }
}

/// The digests of `item` in a file of state digests (`episode1_items_state.txt`): its L rows give
/// each level's load tic, a C row up to 16 digests from a first capture on.
pub fn state_digests(text: &str, item: &str) -> BTreeMap<i64, (i64, i64, String)> {
    let (mut loads, mut out) = (Vec::new(), BTreeMap::new());
    for l in text.lines() {
        let f: Vec<&str> = l.split(',').collect();
        let n = |i: usize| f[i].parse::<i64>().expect(l);
        match (f[0], f.get(1)) {
            ("L", Some(i)) if *i == item => loads.push(n(4)),
            ("C", Some(i)) if *i == item => {
                for (j, digest) in (n(3)..).zip(&f[4..]) {
                    if n(2) == 0 || j > 0 {
                        let tic = loads[n(2) as usize] + j - 1;
                        out.insert(tic, (n(2), j, (*digest).to_owned()));
                    }
                }
            }
            _ => {}
        }
    }
    assert!(!out.is_empty(), "{item}: no state digests");
    out
}

/// The V row of an altered genuine engine on `item` in `episode1_items_state.txt`: the first
/// differing capture as `level:capture` and its digest there.
pub fn state_variant(variant: &str, item: &str) -> String {
    let text = reference(EPISODE_1_STATE);
    let row = text
        .lines()
        .find_map(|l| l.strip_prefix(&format!("V,{variant},{item},")));
    let f: Vec<&str> = row.expect(variant).split(',').collect();
    format!("{}:{} {}", f[0], f[1], f[2])
}

/// Drives an item with `o` against its goldens.
pub fn drive_item(name: &str, o: &Opts) -> Drive {
    let (item, sb) = (item(name), if o.sb == 0 { 10 } else { o.sb });
    drive_run(item.loaded(sb), &item.golden(sb), dsim49, None, o)
}

/// What [`equal`] compared, over its runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub tics: usize,
    pub session_rows: usize,
    pub loads: usize,
    /// The loads whose map digest and kind of start a file of state digests gives.
    pub map_digests: usize,
    pub captures: usize,
    pub frames: usize,
    pub sound_rows: usize,
    pub buffers: u64,
    pub melts: usize,
    pub melt_steps: usize,
    pub paused_frames: usize,
    pub music_calls: usize,
}

/// The first difference of each stream: its tic and what differs.
pub type Differences = BTreeMap<&'static str, (i64, String)>;

/// Plays an item at screen size `sb` against its genuine streams, `change` applied to them first:
/// the first differences, or, with none, the drive, every genuine row, capture, melt and buffer
/// having been compared, to the demo's end or the tic of the genuine engine's `I_Error`.
pub fn compare(item: &Item, sb: u8, change: impl Fn(&mut Golden)) -> Result<Drive, Differences> {
    let run = format!("{} sb{sb}", item.name);
    let (loaded, mut g) = (item.loaded(sb), item.golden(sb));
    change(&mut g);
    let tics = if item.tics == 0 {
        loaded.1.len()
    } else {
        item.tics
    };
    let o = Opts {
        sb,
        ..Opts::default()
    };
    let d = drive_run(loaded, &g, dsim49, None, &o);
    if !d.first.is_empty() {
        return Err(d.first);
    }
    d.assert_equals(&g, tics, &run);
    assert_eq!(d.captures, g.captures.len(), "{run}: captures");
    let totals = if g.totals[1].is_empty() { 0 } else { 5 };
    assert_eq!(d.z_totals, totals, "{run}: Z totals");
    Ok(d)
}

/// Every run (an item and a screen size) equals each of its genuine streams at every tic
/// ([`compare`]); what was compared in all.
pub fn equal<'a>(runs: impl IntoIterator<Item = (&'a str, u8)>) -> Totals {
    let mut total = Totals::default();
    for (name, sb) in runs {
        let d = compare(&item(name), sb, |_| {}).unwrap_or_else(|e| panic!("{name} sb{sb}: {e:?}"));
        let t = &mut total;
        t.tics += d.tics;
        t.session_rows += d.session_rows;
        t.loads += d.l_rows;
        t.map_digests += d.loads;
        t.captures += d.captures;
        t.frames += d.frames;
        t.sound_rows += d.sound_rows;
        t.buffers += d.buffers;
        t.melts += d.melts;
        t.melt_steps += d.melt_steps;
        t.paused_frames += d.paused_frames;
        t.music_calls += d.music_calls;
    }
    eprintln!("{total:?}");
    total
}
