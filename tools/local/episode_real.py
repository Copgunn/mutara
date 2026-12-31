#!/usr/bin/env python3
"""The Episode 2 monster policy (policy 32, DSIM48) against the genuine linuxdoom-1.10 engine on recordings of the real
maps of an episode, at the simulation level; on the IWAD local only (scratch copies, never committed), and on generated
synthetic maps (--synthetic) in CI. Explained in docs/TESTING.md, "The nine maps of Episode 2".

Runs (--episode N):
  2   the recordings of tests/reference/episode2_real_runs.json (scripts tests/reference/e2mN_scripts/*.txt, made into
      the committed .lmp by tools/e1m1_scripts.py), in each game mode of --mode (the same IWAD content under the file
      names of m6a_session_real.IWAD_NAME in --iwad-dir; the game mode is the runner's --game-mode and the Rust
      side's GameMode);
  1   the 61 Episode 1 recordings of tests/reference/m4b_real_results.json (tools/local/m5a_real.py's runs and demos):
      policy 32 on Episode 1, the control, or with --policy 33 the episode session's policy on Episode 1;
  and with --episode 2 the IWAD's second demo, played locally from the IWAD copy (never committed) if its header
      names episode 2;
  --synthetic: the two-level items CHAIN2 (E2M1 to E2M2) and SECRET2 (E2M5's secret exit to E2M9, back to E2M6, on to
      E2M7) of tools/reference/e2_wad.py, generated under --work, no IWAD. Their WADs (an IWAD of ours and the WAD set
      every Episode 2 item loads) are written as ONE file with every lump in load order, so that the runner and the
      Rust side read one WAD: W_AddFile appends each file's lumps (w_wad.c:141-226) and a name resolves to its last
      lump (W_CheckNumForName, w_wad.c:351-390), so the lump list is the same. --selftest also requires each item's
      dump set from that file to be the one pinned in tests/reference/e2_genuine.txt. On these items nothing may end
      early: a Rust refusal (a typed stop) is a failure, Rust's levels must be the genuine engine's, and each item must
      give its pinned captures and levels and reach the end marker (SYNTHETIC).
Kinds (--kind; header bytes written in a copy of each recording under --work; every kind writes bytes 5 and 6): own
(the recording's skill, bytes 5 and 6 written 0), skill0, skill1, skill2, skill4 (byte 1 that skill, bytes 5 and 6 0),
respawn (byte 5 1), fast (byte 6 1), both (5 and 6 1); skills above 4 play as 4 (g_game.c:1379-1380).

Genuine: tools/local/episode_genuine.py (the Episode 2 runner with the slot observer and the later loads' dumps, every
level projected by the independent DSIM48 encoder, kept digests in --work/g/digests). Rust:
crates/doom-sim/examples/episode_real.rs (release) plays the same demo under policy 32, takes the genuine load tics
after the first, and prints its levels and capture digests (--policy 33: under policy 33, the example's --policy 33,
from G_InitNew's start of the header, g_game.c:1379-1412, each DSIM49 capture's digest taken with policy 32's profile
and context.schema put back, so the same DSIM48 projection is the expectation; --policy 32, the default, passes no
switch); tools/local/wire29_real.compare compares them level by
level, capture by capture. On the real maps a Rust refusal is no failure: it is a typed stop, counted by its error (a
freed read by its kind, FreedReadOf(kind)), by the map at the stop, the skill played and the mode, with the fraction of
the run reached (on --synthetic it is a failure). Failures: a differing capture or level, a complete run whose levels
are not the genuine engine's, a projection refusal, an unclean genuine run, a failed Rust run, output after its end
line. Playing past a
freed read is not built: a run ends there and every capture before it is compared.

Per-run records go to --work/logs/<kind>_<mode>_e<episode>.jsonl (with --policy 33 <kind>_<mode>_e<episode>_p33.jsonl,
each record holding policy 33), and those of --synthetic to
--work/logs/<kind>_synthetic_es.jsonl (IWAD-derived digests, scratch only); the printed lines and --summary (markdown
tables from the real-map logs, not the synthetic ones: the last record of each run) hold counts only. --load-table runs
crates/doom-sim/examples/episode_load_probe.rs on each mode's IWAD copy. --check-scripts regenerates every committed
recording from its script and compares bytes and manifest digests (no IWAD; CI). Before every batch the tool refuses
to start with less than --min-free-gb free on /mnt/c (WSL: the Windows drive that holds the virtual disk; where there
is no /mnt/c, as in CI, it says so and checks no floor) and prints the work folder's size. --work must lie outside
the repository, /mnt and the IWAD folder and contain neither, and one process at a time holds it (a lock file). The
replay job cap is 12 (--jobs is clamped to it); --cap-trial lifts it for one measured pass
and marks the pass TRIAL; --measure (implied by --cap-trial) samples the process tree every 0.5 s and prints the wall
time, the peak of the summed Pss (Rss where Pss is unreadable), the largest single VmHWM, the lowest MemAvailable and
the swap used.

    episode_real.py --iwad-dir DIR --work DIR --episode 2 --mode both --kind own,skill0 [--only NAME,..] [--maps 1,2]
                    [--jobs N] [--cc CC] [--no-cache] [--selftest] [--diagnose] [--measure | --cap-trial] [--policy 33]
    episode_real.py --iwad-dir DIR --work DIR --load-table [--episode N]
    episode_real.py --work DIR --synthetic [--selftest]
    episode_real.py --work DIR --summary
    episode_real.py --check-scripts
"""
import argparse, concurrent.futures as cf, fcntl, functools, hashlib, json, multiprocessing as mp, os, re, shutil, struct, \
    subprocess, sys, threading, time
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference')); sys.path.insert(0, str(ROOT / 'tools/local'))
sys.dont_write_bytecode = True
import wire29_genuine as GEN          # noqa: E402  first: the first repository module, as it requires
import episode_genuine as EGEN        # noqa: E402  right after it: it reopens and closes the keyed set
from episode_genuine import M5A, SCRIPTS, SR, W29R, W30G, WAD   # noqa: E402

MANIFEST = ROOT / 'tests/reference/episode2_real_runs.json'
KINDS = {'own': (None, 0, 0), 'skill0': (0, 0, 0), 'skill1': (1, 0, 0), 'skill2': (2, 0, 0), 'skill4': (4, 0, 0),
         'respawn': (None, 1, 0), 'fast': (None, 0, 1), 'both': (None, 1, 1)}
MODES = ('registered', 'retail')
JOBS_CAP = 12
# The synthetic items and what each must give: its level-tic captures (the level_tics of its I row in
# tests/reference/e2_genuine.txt, checked against that row on every run) and the levels it plays (CHAIN2 E2M1 then E2M2;
# SECRET2 E2M5, E2M9, E2M6, E2M7), every one to the end marker at the row's session tics.
SYNTHETIC = {'CHAIN2': (97, 2), 'SECRET2': (310, 4)}
sha = lambda b: hashlib.sha256(b).hexdigest()


def manifest_runs():
    """The Episode 2 recordings: dict(name, map, txt, lmp, sha256, tics)."""
    return [dict(r, txt=ROOT / r['txt'], lmp=ROOT / r['lmp']) for r in json.loads(MANIFEST.read_text())['runs']]


def merged_wad(paths, out):
    """One IWAD holding the lumps of `paths` in load order (module text)."""
    lumps = []
    for p in paths:
        data = Path(p).read_bytes()
        count, offset = struct.unpack_from('<ii', data, 4)
        for k in range(count):
            pos, size, name = struct.unpack_from('<ii8s', data, offset + 16 * k)
            lumps.append((name, data[pos:pos + size]))
    body, directory, at = b'', b'', 12
    for name, data in lumps:
        directory += struct.pack('<ii8s', at, len(data), name)
        body, at = body + data, at + len(data)
    out.write_bytes(b'IWAD' + struct.pack('<ii', len(lumps), at) + body + directory)
    return out


def runs_of(a, work):
    """[dict(name, map, demo (a function of the demo folder giving the recording), wads or None, mode or None)]."""
    only = {x.upper() for x in a.only.split(',')} if a.only else None
    maps = {int(m) for m in a.maps.split(',')} if a.maps else None
    if a.synthetic:
        inputs = work / 'synthetic'
        inputs.mkdir(parents=True, exist_ok=True)
        for n, b in WAD.files().items(): (inputs / n).write_bytes(b)
        out = []
        for name in SYNTHETIC:   # dict order: CHAIN2 first, the self-test's item
            files = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads(name)]
            wad = merged_wad(files, inputs / f'{name}_merged.wad')
            out.append(dict(name=name, map=WAD.ITEMS[name]['map'], demo=lambda d, n=name: inputs / f'{n}.lmp', wads=[wad],
                            mode=WAD.ITEMS[name]['mode']))
    elif a.episode == 1:
        out = [dict(name=f"{r['map']}_{Path(r['script']).stem.upper()}", map=int(r['map'][3]),
                    demo=lambda d, r=r: Path(M5A.demo_path(r, d, iwad_of(a, 'retail'))), wads=None, mode=None)
               for r in M5A.runs_selected(None, None)]
    else:
        out = [dict(name=f"E2M{r['map']}_{r['name']}", map=r['map'], demo=lambda d, r=r: r['lmp'], wads=None, mode=None)
               for r in manifest_runs()]
        # the IWAD's second demo, read from the IWAD copy and written under --work, never committed: its header gives the
        # map; it is played when its header names this episode (version 109 played as 110, as tools/local/m5a_real.py
        # plays DEMO1: the 110 reader reads the same 13-byte header, g_game.c:1589-1606)
        demo = iwad_demo(iwad_of(a, 'retail'), 'DEMO2')
        if demo[2] != a.episode:
            print(f'  the IWAD\'s second demo names episode {demo[2]}: not played with --episode {a.episode}')
        else:
            out.append(dict(name=f'E{demo[2]}M{demo[3]}_DEMO2', map=demo[3], wads=None, mode=None,
                            demo=lambda d: write_demo(d, 'DEMO2', iwad_demo(iwad_of(a, 'retail'), 'DEMO2'))))
    check_maps(maps, out)
    return [r for r in out if (not only or r['name'] in only) and (not maps or r['map'] in maps)]


def check_maps(maps, runs):
    """Stops when a map of --maps has no recording."""
    if unknown := (maps or set()) - {r['map'] for r in runs}: sys.exit(f'--maps: no recording on map {sorted(unknown)}')


def iwad_demo(iwad, name):
    """The IWAD's demo lump `name` (the last of that name), its version byte 109 made 110."""
    data = Path(iwad).read_bytes()
    count, offset = struct.unpack_from('<ii', data, 4)
    for k in reversed(range(count)):
        pos, size, lump = struct.unpack_from('<ii8s', data, offset + 16 * k)
        if lump.rstrip(b'\0') == name.encode():
            demo = bytearray(data[pos:pos + size])
            if size < 14 or demo[0] != 109 or demo[-1] != 0x80 or (size - 14) % 4:
                sys.exit(f'{name}: not a version 109 demo with an end marker')
            demo[0] = 110
            return bytes(demo)
    sys.exit(f'no {name} lump in the IWAD')


def write_demo(d, name, demo):
    out = d / f'{name}.lmp'; out.write_bytes(demo)
    return out


def iwad_of(a, mode):
    return (a.iwad_dir / SR.IWAD_NAME[mode]).resolve()


def policy_args(a):
    """The example's switch for --policy 33; none for policy 32, whose command line is as it was."""
    return ('--policy', '33') if a.policy == 33 else ()


def rust(example, item, sched, at=None, extra=()):
    """The example's levels [(load, tic, map, kind, [(leveltime, digest)])], its end (kind, tic, detail) and, with `at`,
    the fields of that capture; `extra`: the example's own switches (the self-test's faults)."""
    p = subprocess.run([str(example), '--wad', str(item['wads'][0]), '--demo', str(item['lmp_path']), '--schedule',
                        str(sched), '--mode', item['mode'], *(['--fields', f'{at[0]},{at[1]}'] if at else []), *extra],
                       capture_output=True, text=True)
    if p.returncode: return [], ('failed', -1, f'exit {p.returncode}: {p.stderr[-300:]}'), []
    lv, end = [], None
    for line in p.stdout.splitlines():
        f = line.split(',', 4)
        if end is not None and f[0] in ('L', 'C', 'E'):
            return [], ('failed', -1, 'a level, capture or end line after the end line'), []
        if f[0] == 'L': lv.append((int(f[1]), int(f[2]), int(f[3]), f[4], []))
        elif f[0] == 'C': lv[int(f[1])][4].append((int(f[2]), f[3]))
        elif f[0] == 'E': end = (f[1], int(f[2]), ','.join(f[3:]))
    return lv, end, [tuple(l.split(',')[1:3]) for l in p.stdout.splitlines() if l.startswith('F,')]


CTX = {}


def job(kind, mode, k):
    """Run k of CTX's runs in a forked worker (the runs hold functions, so only the index crosses the pool)."""
    run = CTX['runs'][k]
    return one(kind, mode or run['mode'], CTX['a'], CTX['binary'], CTX['work'], (k, run))


def one(kind, mode, a, binary, work, kr, **faults):
    """once, on the kept genuine digests where there are any; a run that fails on them is run again in full and that
    result is the one reported (tools/local/wire29_real.py, `one`)."""
    CACHE = GEN.CACHE
    CACHE.update(on=not a.no_cache, read=True, hits=0, stored=0, stale=0)
    rec = once(kind, mode, a, binary, work, kr, **faults)
    used = ('part' if CACHE['stored'] else 'kept') if CACHE['hits'] else 'stored' if CACHE['stored'] else 'off'
    if 'fail' in rec and CACHE['hits']:
        CACHE.update(read=False)
        rec, used = once(kind, mode, a, binary, work, kr, **faults), 'full'
        if CACHE['stale']: rec = dict(rec, fail=f"kept genuine digests differ from a fresh run ({CACHE['stale']} replaced)"
                                      + (f"; {rec['fail']}" if 'fail' in rec else ''))
    return dict(rec, genuine_side=used)


def once(kind, mode, a, binary, work, kr, flip=None, extra=(), rust_extra=()):
    """One run of a kind in a mode; `flip` (a session tic whose Rust command is changed), `extra` (the genuine
    runner's switches) and `rust_extra` (the example's switches) are the self-test's faults."""
    k, run = kr
    skill, respawn, fast = KINDS[kind]
    d = work / 'demos' / f'{kind}_{mode}'; d.mkdir(parents=True, exist_ok=True)
    data = bytearray(run['demo'](d).read_bytes())
    if skill is not None: data[1] = skill
    data[5], data[6] = respawn, fast
    lmp = d / f'W{k:02}.lmp'; lmp.write_bytes(bytes(data))
    name = run['name']
    item = dict(SR.item_for(name, lmp, mode, run['wads'][0] if run['wads'] else iwad_of(a, mode), min(data[1], 4), data[3]))
    rec = dict(kind=kind, mode=mode, name=name, map=item['map'], episode=data[2], skill=min(data[1], 4),
               session_tics=(len(data) - 14) // 4, **({'policy': 33} if a.policy == 33 else {}))
    g = EGEN.genuine(binary, item, work / 'g' / f'{kind}_{mode}_{name}', respawn, fast, extra=extra)
    if 'fail' in g: return dict(rec, fail=g['fail'])
    sched = work / 'g' / f'{kind}_{mode}_{name}.sched'
    sched.write_text(''.join(f'{v[1]},{v[2]}\n' for v in g['levels'][1:]))
    ritem = item
    if flip is not None:
        x = bytearray(data); x[13 + 4 * flip] = 0 if x[13 + 4 * flip] else 25
        ritem = dict(item, lmp_path=d / f'F{k:02}.lmp'); ritem['lmp_path'].write_bytes(bytes(x))
    r, end, _ = rust(a.example, ritem, sched, extra=(*policy_args(a), *rust_extra))
    equal, diff = W29R.compare(g['levels'], r)
    first = W29R.compare.at
    gcaps = sum(len(v[4]) for v in g['levels'])
    rec.update(genuine_captures=gcaps, respawns=g['respawns'], genuine_levels=[f'{v[3]}@{v[1]}:{v[2]}' for v in g['levels']],
               victory=g['victory'], rust_levels=[f'{v[3]}@{v[1]}:{v[2]}' for v in r], equal=equal, diff=diff, end=end,
               first=first, stop_map=r[-1][2] if r else item['map'])
    if end is None or end[0] == 'failed': rec['fail'] = f'Rust run failed: {end}'
    elif diff: rec['fail'] = f'differs: {diff}'
    elif end[0] == 'refused': rec['witness'] = end[2]
    elif rec['rust_levels'] != rec['genuine_levels']: rec['fail'] = 'Rust plays other levels than the genuine engine'
    elif equal != gcaps: rec['fail'] = f'{equal} of {gcaps} genuine captures compared without a refusal'
    if a.synthetic and 'fail' not in rec: synthetic_check(rec, end)
    if a.diagnose and first:
        gf = EGEN.genuine(binary, item, work / 'g' / f'{kind}_{mode}_{name}_d', respawn, fast, first)['fields']
        rf = dict(rust(a.example, item, sched, first, policy_args(a))[2])
        gd = {p: v.hex() for p, v in gf if not p.startswith('map.')}
        rec['fields'] = [(p, gd.get(p), rf.get(p)) for p in dict.fromkeys([*gd, *rf]) if gd.get(p) != rf.get(p)]
    sched.unlink(missing_ok=True)
    return rec


def synthetic_check(rec, end):
    """A synthetic item must play to its end: no typed stop, Rust's levels the genuine engine's, its pinned captures
    and levels, the end marker at its I row's session tics."""
    captures, levels = SYNTHETIC[rec['name']]
    row = W30G.pinned()[rec['name']]
    if row['end'] != f'level_tics:{captures}': rec['fail'] = f"e2_genuine.txt's I row ends {row['end']}, not level_tics:{captures}"
    elif 'witness' in rec: rec['fail'] = f"a synthetic item ends at a typed stop: {rec.pop('witness')}"
    elif rec['rust_levels'] != rec['genuine_levels']: rec['fail'] = 'Rust plays other levels than the genuine engine'
    elif (rec['equal'], len(rec['genuine_levels'])) != (captures, levels):
        rec['fail'] = f"{rec['equal']} captures equal in {len(rec['genuine_levels'])} levels, not {captures} in {levels}"
    elif (end[0], end[1]) != ('marker', row['tics']): rec['fail'] = f"Rust ends {end[0]} at {end[1]}, not marker at {row['tics']}"


def pinned_dumps(binary, run, work):
    """Whether a synthetic item's dump set from the one merged WAD is e2_genuine.txt's (its I row's D column)."""
    out = work / 'pin' / run['name']
    if out.exists(): shutil.rmtree(out)
    (out / 'loads').mkdir(parents=True)
    lmp = run['demo'](out)
    cmd = [str(binary), '--wad', str(run['wads'][0]), '--wad', str(lmp), '--demo', run['name'], '--game-mode', run['mode'],
           '--out', str(out), *[x for kv in GEN.G.M5C.RECOMMENDED.items() for x in kv], '--render', 'none']
    p = subprocess.run(cmd, capture_output=True, text=True, env=GEN.G.ENV)
    names = ['load.txt'] + sorted(n for n in os.listdir(out) if n.startswith('tic_'))
    got = sha(''.join(sha((out / n).read_bytes()) for n in names).encode())
    shutil.rmtree(out)
    return p.returncode == 0 and got == W30G.pinned()[run['name']]['dumps']


class Sampler(threading.Thread):
    """The process tree's memory every 0.5 s from /proc (module text)."""
    def __init__(self):
        super().__init__(daemon=True)
        self.stop, self.peak, self.hwm, self.avail, self.swap0, self.swap = threading.Event(), 0, 0, 1 << 62, None, 0

    @staticmethod
    def meminfo():
        return {l.split(':')[0]: int(l.split()[1]) for l in Path('/proc/meminfo').read_text().splitlines()}

    def tree(self):
        parent = {}
        for p in Path('/proc').iterdir():
            if p.name.isdigit():
                try: parent[int(p.name)] = int((p / 'stat').read_text().rsplit(')', 1)[1].split()[1])
                except (OSError, IndexError, ValueError): pass
        out, todo = set(), [os.getpid()]
        while todo:
            q = todo.pop(); out.add(q); todo += [c for c, pp in parent.items() if pp == q and c not in out]
        return out

    def run(self):
        while not self.stop.is_set():
            total = 0
            for q in self.tree():
                try:
                    roll = Path(f'/proc/{q}/smaps_rollup')
                    text = roll.read_text() if roll.exists() else ''
                    m = re.search(r'^Pss:\s+(\d+)', text, re.M)
                    status = Path(f'/proc/{q}/status').read_text()
                    total += int(m[1]) if m else int(re.search(r'^VmRSS:\s+(\d+)', status, re.M)[1])
                    h = re.search(r'^VmHWM:\s+(\d+)', status, re.M)
                    self.hwm = max(self.hwm, int(h[1]) if h else 0)
                except (OSError, TypeError): pass
            mi = self.meminfo()
            self.peak, self.avail = max(self.peak, total), min(self.avail, mi['MemAvailable'])
            used = mi['SwapTotal'] - mi['SwapFree']
            if self.swap0 is None: self.swap0 = used
            self.swap = max(self.swap, used - self.swap0)
            self.stop.wait(0.5)


def guard(a, work):
    """Refuses to go on below --min-free-gb free on /mnt/c; prints the work folder's size; says so where there is no
    /mnt/c (not WSL, as in CI) and checks no floor there."""
    size = subprocess.run(['du', '-sh', str(work)], capture_output=True, text=True).stdout.split()[0]
    if not Path('/mnt/c').is_dir():
        print(f'  disk: no /mnt/c here, no free-space floor checked; --work {size}', flush=True); return
    free = shutil.disk_usage('/mnt/c').free / 1e9
    if free < a.min_free_gb: sys.exit(f'/mnt/c has {free:.1f} GB free, below {a.min_free_gb} GB: stopped')
    print(f'  disk: /mnt/c {free:.1f} GB free; --work {size}', flush=True)


def work_folder(a):
    """--work resolved; it must lie outside the repository, /mnt and the IWAD folder."""
    work = a.work.resolve()
    for where, root in (('the repository', ROOT), ('/mnt', Path('/mnt')),
                        ('the IWAD folder', a.iwad_dir.resolve() if a.iwad_dir else None)):
        if root is not None and (work == root or root in work.parents): sys.exit(f'--work must lie outside {where}')
        if root is not None and work in root.parents: sys.exit(f'--work must not contain {where}')
    return work


def load_table(a):
    """The load probe on each mode's IWAD copy: the 45 pairs of each, which must agree between the copies."""
    probe = a.example.with_name('episode_load_probe')
    if not probe.is_file(): sys.exit('build it first: cargo build --release -p doom-sim --example episode_load_probe')
    outs = {}
    for mode in MODES:
        p = subprocess.run([str(probe), '--wad', str(iwad_of(a, mode)), '--episode', str(a.episode)], capture_output=True, text=True)
        if p.returncode: sys.exit(f'the load probe failed on the {mode} copy: {p.stderr[-300:]}')
        outs[mode] = p.stdout.splitlines()
    if outs['registered'] != outs['retail']: print('the two copies give different lines')
    rows = [l.split(',', 4) for l in outs['registered'] if l.startswith('A,')]
    print(f'| Mode | Pairs | Load | Refused |\n| --- | ---: | ---: | --- |')
    for mode in MODES:
        mine = [r for r in rows if r[3] == mode]
        why = Counter(re.sub(r'\d+', 'N', r[4].split(',', 1)[1]) for r in mine if r[4] != 'loads')
        print(f"| {mode} | {len(mine)} | {sum(r[4] == 'loads' for r in mine)} | "
              + (', '.join(f'{n} {w}' for w, n in why.most_common()) or '0') + ' |')
    for l in outs['registered']:
        if l.startswith('K,'): print(f'  {l}')
    return 0


def check_scripts():
    """Every committed recording regenerated from its script: bytes, digest, tics; every script and recording listed."""
    runs, bad = manifest_runs(), []
    for r in runs:
        data, tics = SCRIPTS.lump(r['txt'].read_text())
        data = data[:1] + bytes([r['skill']]) + data[2:]
        if not r['lmp'].exists() or r['lmp'].read_bytes() != data or sha(data) != r['sha256'] or tics != r['tics'] \
                or (data[2], data[3]) != (2, r['map']):
            bad.append(r['name'])
    listed = {r['txt'] for r in runs}
    lmps = {r['lmp'] for r in runs}
    folders = [ROOT / f'tests/reference/e2m{n}_scripts' for n in range(1, 10)]
    extra = [p for f in folders for p in sorted(f.iterdir()) if p.suffix.lower() == '.txt' and p not in listed]
    stray = [p for f in folders for p in sorted(f.iterdir()) if p.suffix.lower() == '.lmp' and p not in lmps]
    print(f'{len(runs)} Episode 2 recordings: {len(runs) - len(bad)} match their scripts and digests; {len(extra)} scripts '
          f'unlisted; {len(stray)} recordings unlisted')
    for b in bad: print(f'  differs: {b}')
    for p in extra + stray: print(f'  unlisted: {p.relative_to(ROOT)}')
    return 1 if bad or extra or stray else 0


def stop_name(text):
    return re.sub(r'\d+', 'N', text)


def summary(work):
    """Markdown tables from the real-map logs (not --synthetic's *_es.jsonl): the last record of every (kind, mode,
    run)."""
    last = {}
    for f in sorted(f for f in (work / 'logs').glob('*.jsonl') if not f.name.endswith('_es.jsonl')):
        for line in f.read_text().splitlines():
            r = json.loads(line)
            last[(r['episode'], r.get('policy', 32), r['kind'], r['mode'], r['name'])] = r
    recs = list(last.values())
    # the Episode column names policy 33's runs apart from the default's
    ep = lambda r: f"{r['episode']}" + (' (policy 33)' if r.get('policy') == 33 else '')
    print('| Episode | Mode | Kind | Runs | Captures equal | Complete | End at a typed stop | Failures |\n'
          '| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |')
    for (episode, mode, kind), n in sorted(Counter((ep(r), r['mode'], r['kind']) for r in recs).items()):
        mine = [r for r in recs if (ep(r), r['mode'], r['kind']) == (episode, mode, kind)]
        print(f"| {episode} | {mode} | {kind} | {n} | {sum(r.get('equal', 0) for r in mine)} | "
              f"{sum('fail' not in r and 'witness' not in r for r in mine)} | {sum('witness' in r for r in mine)} | "
              f"{sum('fail' in r for r in mine)} |")
    freed = Counter()
    other = Counter()
    for r in recs:
        if 'witness' not in r: continue
        w, at = r['witness'], (f"E{r['episode']}M{r['stop_map']}" + (' (policy 33)' if r.get('policy') == 33 else ''),
                               r['skill'], r['mode'])
        m = re.fullmatch(r'FreedReadOf\((\w+)\)', w)
        if m or w == 'FreedRead': freed[(m[1] if m else 'unnamed', *at)] += 1
        else: other[(stop_name(w), *at)] += 1
    print('\n| Freed read (kind) | Map | Skill | Mode | Runs |\n| --- | --- | ---: | --- | ---: |')
    for key, n in sorted(freed.items()): print(f'| {" | ".join(map(str, key))} | {n} |')
    print(f'\nfreed-read stops: {sum(freed.values())}; by kind {dict(Counter(k[0] for k in freed.elements()))}')
    print('\n| Other typed stop | Map | Skill | Mode | Runs |\n| --- | --- | ---: | --- | ---: |')
    for key, n in sorted(other.items()): print(f'| {" | ".join(map(str, key))} | {n} |')
    print(f'\nother typed stops: {sum(other.values())}; failures: {sum("fail" in r for r in recs)} of {len(recs)} runs')
    return 0


def report(kind, mode, recs, trial):
    ok = [r for r in recs if 'fail' not in r]
    wit = Counter(r['witness'] for r in ok if 'witness' in r)
    print(f"{'TRIAL ' if trial else ''}{kind} {mode}: {len(recs)} runs, {sum(r.get('equal', 0) for r in recs)} captures compared "
          f"equal, {len(ok) - sum(wit.values())} complete, {sum(r.get('respawns', 0) for r in recs)} genuine respawns, "
          f"{sum(wit.values())} end at a typed stop, {len(recs) - len(ok)} fail", flush=True)
    side = Counter(r['genuine_side'] for r in recs)
    print(f"  genuine side: {side['kept']} kept, {side['part']} partly kept, {side['stored']} run and kept, {side['full']} run "
          f"again in full, {side['off']} without kept digests")
    for w, n in wit.most_common():
        fr = sorted(r['end'][1] / r['session_tics'] for r in ok if r.get('witness') == w)
        print(f'  {stop_name(w)}: {n} runs, at {fr[0]:.0%} to {fr[-1]:.0%} of the run (median {fr[len(fr) // 2]:.0%})')


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--iwad-dir', type=Path); ap.add_argument('--work', type=Path)
    ap.add_argument('--episode', type=int, default=2, choices=(1, 2)); ap.add_argument('--mode', default='both')
    ap.add_argument('--kind', default='own'); ap.add_argument('--only'); ap.add_argument('--maps')
    ap.add_argument('--example', type=Path, default=ROOT / 'target/release/examples/episode_real')
    ap.add_argument('--jobs', type=int, default=2); ap.add_argument('--cc', default='cc')
    ap.add_argument('--no-cache', action='store_true', help='neither read nor keep genuine digests (--work/g/digests)')
    ap.add_argument('--selftest', action='store_true', help='faults on the first run of the first kind must be caught '
                    '(with --synthetic also a Rust refusal of the first carried load)')
    ap.add_argument('--diagnose', action='store_true', help='at a differing capture, rerun both sides and log the fields')
    ap.add_argument('--synthetic', action='store_true', help='CHAIN2 and SECRET2 of e2_wad.py, no IWAD')
    ap.add_argument('--load-table', action='store_true'); ap.add_argument('--check-scripts', action='store_true')
    ap.add_argument('--summary', action='store_true'); ap.add_argument('--min-free-gb', type=float, default=20)
    ap.add_argument('--measure', action='store_true'); ap.add_argument('--cap-trial', action='store_true')
    ap.add_argument('--policy', type=int, default=32, choices=(32, 33),
                    help="the Rust side's policy: 32 (the default) or 33, the episode session's")
    a = ap.parse_args()
    if a.check_scripts: return check_scripts()
    if a.work is None: sys.exit('--work is required')
    work = work_folder(a)
    if a.summary: return summary(work)
    if not a.synthetic:
        if a.iwad_dir is None or not iwad_of(a, 'retail').is_file():
            print(f'skip: no IWAD copies under {a.iwad_dir} (local-only check)'); return 0
        if a.load_table: return load_table(a)
    kinds = a.kind.split(',')
    if any(k not in KINDS for k in kinds): sys.exit(f'--kind: one of {", ".join(KINDS)}')
    modes = [None] if a.synthetic else (list(MODES) if a.mode == 'both' else [a.mode])
    if any(m not in MODES + (None,) for m in modes): sys.exit('--mode: registered, retail or both')
    if not a.example.is_file(): sys.exit('build it first: cargo build --release -p doom-sim --example episode_real')
    jobs = max(1, a.jobs if a.cap_trial else min(a.jobs, JOBS_CAP))
    work.mkdir(parents=True, exist_ok=True); (work / 'logs').mkdir(exist_ok=True)
    lock = (work / 'lock').open('w')
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)      # the runner is rebuilt below: one process per --work
    except BlockingIOError: sys.exit(f'another episode_real.py is using {work}')
    guard(a, work)
    binary = EGEN.build(work / 'runner', a.cc)
    runs = runs_of(a, work)
    if not runs: sys.exit('no runs selected')
    CTX.update(a=a, binary=binary, work=work, runs=runs)     # read by the forked workers (job)
    GEN.sources_sha()   # before the pool forks: every worker keys on the same content of the keyed set
    sampler = Sampler() if a.measure or a.cap_trial else None
    if sampler: sampler.start()
    t0, fails, total = time.monotonic(), [], 0
    for kind in kinds:
        for mode in modes:
            guard(a, work)
            p33 = '_p33' if a.policy == 33 else ''
            log = (work / 'logs' / f"{kind}_{mode or 'synthetic'}_e{'s' if a.synthetic else a.episode}{p33}.jsonl").open('a')
            recs = []
            with cf.ProcessPoolExecutor(jobs, mp_context=mp.get_context('fork')) as ex:
                for rec in ex.map(functools.partial(job, kind, mode), range(len(runs))):
                    recs.append(rec); log.write(json.dumps(rec) + '\n'); log.flush()
                    at = f"{rec['end'][0]} at session tic {rec['end'][1]} of {rec['session_tics']}" if rec.get('end') else '-'
                    print(f"{kind} {rec['mode']} {rec['name']}: {'FAIL ' + rec['fail'] if 'fail' in rec else 'ok'}; "
                          f"{rec.get('equal', 0)} of {rec.get('genuine_captures', '?')} captures equal; Rust {at}; genuine levels "
                          f"{len(rec.get('genuine_levels', []))}" + ('; victory' if rec.get('victory') is not None else '')
                          + (f"; stop {stop_name(rec['witness'])}" if 'witness' in rec else ''), flush=True)
                    for path, gv, rv in rec.get('fields', []): print(f'  field {path}: genuine {gv} Rust {rv}')
            report(kind, mode or 'synthetic', recs, a.cap_trial)
            total += len(recs)
            fails += [f"{r['kind']} {r['mode']} {r['name']}: {r['fail']}" for r in recs if 'fail' in r]
    if sampler:
        sampler.stop.set(); sampler.join()
        print(f"{'TRIAL ' if a.cap_trial else ''}measured: jobs {jobs}, {total} runs, wall {time.monotonic() - t0:.1f} s, peak summed "
              f"Pss {sampler.peak / 1024:.0f} MiB, largest VmHWM {sampler.hwm / 1024:.0f} MiB, lowest MemAvailable "
              f"{sampler.avail / 1024:.0f} MiB of {Sampler.meminfo()['MemTotal'] / 1024:.0f} MiB, swap used {sampler.swap / 1024:.0f} MiB")
    if a.selftest:
        # the harness can fail: a changed Rust command and an extra genuine P_Random draw, each in the first level,
        # must first differ in that level at the capture after the tic or later
        flip, draw = (20, 30) if a.synthetic else (100, 200)
        for what, kw, t in (('a changed Rust command', dict(flip=flip), flip),
                            ('an extra genuine P_Random draw', dict(extra=('--selftest-extra-draw', str(draw))), draw)):
            rec = one(kinds[0], modes[0] or runs[0]['mode'], a, binary, work, (0, runs[0]), **kw)
            ok = rec.get('first') is not None and rec['first'][0] == 0 and rec['first'][1] >= t + 1
            print(f"selftest {'pass' if ok else 'FAIL'}: {what} at session tic {t} ({kinds[0]} {rec['name']}): first difference "
                  f"at (level, leveltime) {rec.get('first')} [genuine side {rec['genuine_side']}]")
            if not ok: fails.append(f'selftest: {what}')
        if a.synthetic:
            # a Rust refusal of the first carried load (CHAIN2's level 1) must fail the item, not end it at a typed stop
            rec = one(kinds[0], runs[0]['mode'], a, binary, work, (0, runs[0]), rust_extra=('--selftest-refuse-load', '1'))
            levels = rec.get('genuine_levels', [])
            ok = 'fail' in rec and (rec.get('end') or ('',))[0] == 'refused' and len(levels) > 1 and levels[1].startswith('carried@')
            print(f"selftest {'pass' if ok else 'FAIL'}: a Rust refusal of the first carried load ({kinds[0]} {rec['name']}): "
                  f"{'FAIL ' + rec['fail'] if 'fail' in rec else 'not failed'}; {rec.get('equal', 0)} of "
                  f"{rec.get('genuine_captures', '?')} captures equal; Rust {rec.get('end')}")
            if not ok: fails.append('selftest: a refused carried load')
            for run in runs:
                ok = pinned_dumps(binary, run, work)
                print(f"selftest {'pass' if ok else 'FAIL'}: {run['name']}'s dump set from the merged WAD is e2_genuine.txt's")
                if not ok: fails.append(f"selftest: {run['name']} dump set")
    print(f'{len(fails)} failures'); [print(f) for f in fails]
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())
