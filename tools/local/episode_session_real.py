#!/usr/bin/env python3
"""Local-only: the episode session against the genuine linuxdoom-1.10 engine on recordings of the real maps of an
episode, in both game modes, tic for tic: session rows, DSIM48 level state digests, sound rows, E2 rows and frames at
screen sizes 10 and 11 (the sizes of M6a's session evidence). Never in CI: it reads the commercial IWAD from scratch
copies, and nothing it writes enters the repository.

Runs (--episode 2): the recordings of tools/local/episode_real.py (the 27 of tests/reference/episode2_real_runs.json and
the IWAD's second demo, its version byte made 110 under --work), each started on its map as a session, in the kinds
of episode_real.py (own, skill0, skill1, skill2, skill4, respawn, fast,
both: header bytes written in a copy) and `pause` (tools/local/wire29_real.with_pauses: pause pairs and a lone 0x80
inserted at seeded level tics of the run's `own` session, read from its genuine G rows); the second demo is played in
`own` only. In a session a death is reborn inside the session and an exit goes on into the intermission and the next
map; --matrix prints the run matrix with counts and runs nothing.

--episode 1: the 61 Episode 1 recordings of episode_real.py --episode 1 (tests/reference/m4b_real_results.json) in the
same kinds, through the episode session of DSES 6 (Configuration::EpisodeSessionBiteOnShadowedBody), which plays
episodes 1 and 2; the Rust side is crates/doom-game/tests/episode_session_play_check.rs (the same two play checks over
that session on the demo's episode, read by EpisodeDemo::parse_episode_1_or_2). Two more sets, kind `own` only, each
run in its own mode and logged as session_chain_<mode>_e1.jsonl and session_hand_<mode>_e1.jsonl:
  --set chains   the nine chains of M6a (tools/local/m6a_session_real.py CHAINS, CH1 to CH9: a map's walk to its
                 exit, the intermission, the next map's walk), each spliced in each mode by its build_chain with the M6a
                 runner as it built them, kept as --work/chains/<mode>/CH<n>.lmp and reused (the record's
                 chain_demo says built or kept, with the demo's SHA-256);
  --recording FILE ..  recordings doom-play made (hand recordings), each in the mode of its file name's token
                 (E<episode>M<map>-skill<n>-<retail|registered>-...) or, for a name without one (doom-play's names
                 before it had game modes), the mode of --untokened-mode; header bytes as recorded.

Per run, the comparison core of tools/local/m7a_play_check.py (imported, never edited): its goldens (the genuine
Episode 2 runner with the slot observer, every level projected by the independent DSIM48 encoder, and the runner
rendered at screen size 10 for the session, sound, E2, frame and pause streams), here also the runner rendered at screen
size 11 (its session, sound and E2 streams must equal size 10's; its frame and pause streams are size 11's), written as one play-check directory; then two ignored
tests of crates/doom-game/tests/m7a_session.rs (release, one thread), play_check_recordings_equal_the_genuine_engine and
play_check_recordings_at_screen_size_11_equal_the_genuine_engine, drive the episode session over it and print the counts
compared equal and the first difference by tic. A frame with columns of undefined reads (the runner's U rows) is
compared by its digest with those columns zeroed; one the runner excludes whole or refuses, or whose switch parity the
port does not know, in every field but its digest; both are counted. For --episode 1 the runner also writes what the
demo's end left (tools/reference/demo_end_state.py: paused, mus_paused, didsecret, secretexit) and the Rust side's end
must equal it. A Rust refusal before any difference is a typed stop, counted by its
witness, map, skill and mode; any other difference is a failure. Expected values come from the genuine engine and the
independent encoder, never from Rust output.

Every batch (a kind in a mode) logs a header (its recordings, the head), prints one `compared` line and one per typed
stop, and fails (COUNT FAIL) on no recording or tic compared, a recording short, typed stops other than --expect-stops
(default 0), a `pause` run with no insertion or paused frame, and, with no typed stop, on tics or (--episode 1) an end
row missing; a run fails on a missing or disagreeing Rust total line (--episode 1). --summary checks the logs the same
way and also fails on any failed run, a unit with no header and records of more than one head.

Kept genuine outputs (scratch only): the projected digests as wire29_genuine.py keeps them, and the rendered streams
under a key made by its cache_key (--work/session/g/digests and g/rendered), so a genuine run is made once and a pass
cut short resumes on them; a run that differs on kept outputs is run again in full and that result is reported.
--no-cache neither reads nor keeps them. Each record holds cache_hits, the kept outputs it read (0: its genuine side was
run fresh) and, of those, placement_hits, read only for the `own` run whose G rows place a `pause` run's insertions;
--summary names every unit with a compared run that read kept output, which is to be run again before its figures are
used. The work folder rules, the lock, the free-space
floor on /mnt/c and the job cap are episode_real.py's; --work must also be empty or hold the marker file
.episode_session_real (written into an empty one), and only the tool's own folders under it are deleted. Per-run records go to --work/logs/session_<kind>_<mode>_e<episode>.jsonl
(IWAD-derived digests stay there); the printed lines and --summary hold counts only (a FAIL line names the stream and tic of the first difference, no row values). --selftest, on the first run of
the selection in `own`: a changed command, an extra genuine P_Random draw, a changed frame (its pixel digest) at each
screen size, a changed masked digest on the first masked frame of the run (when it has one, at that frame's tic) and
a changed sound row, each at tic K, and for --episode 1 a changed end row at the demo's end (a run that
ends at a typed stop never reaches it), must each be the first difference, at its tic, and not a typed refusal (with --set or
--recording on the first run of the set in its kind). --summary also counts the freed-read stops by their kind, the
run's kind, the map, the skill and the mode.

    episode_session_real.py --iwad-dir DIR --work DIR [--episode 1|2] [--mode both] [--kind own,pause] [--only NAME,..]
                            [--maps 1,2] [--jobs N] [--cc CC] [--no-cache] [--selftest] [--keep] [--matrix]
    episode_session_real.py --iwad-dir DIR --work DIR --episode 1 --set chains [--mode both] [--only CH1,..] [...]
    episode_session_real.py --iwad-dir DIR --work DIR --episode 1 --recording FILE .. [--untokened-mode MODE] [...]
    episode_session_real.py --work DIR --summary
"""
import argparse, concurrent.futures as cf, fcntl, functools, gzip, hashlib, inspect, json, multiprocessing as mp, os, \
    re, shutil, subprocess, sys, time
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/local')); sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import wire29_genuine as GEN       # noqa: E402  first repository module, as it requires
import m7a_play_check as PC        # noqa: E402  (read-only: goldens, rendered, fresh; it closes the keyed set)
ER, EGEN = PC.ER, PC.EGEN          # episode_real.py, episode_genuine.py (read-only)

KINDS = (*ER.KINDS, 'pause')       # fixed order: a run's item number depends on it
SETS = ('chain', 'hand')           # the kinds of --set chains and --recording, numbered after KINDS
TOKEN = re.compile(r'^E([12])M[1-9]-skill[0-9]-(retail|registered)-')
MARKER = '.episode_session_real'
TESTS = ('play_check_recordings_equal_the_genuine_engine',
         'play_check_recordings_at_screen_size_11_equal_the_genuine_engine')
CTX = {}                           # read by the forked workers
_rendered = PC.rendered


def rendered(binary, item, out, extra):
    """m7a_play_check.rendered, kept (gzip) under wire29_genuine.cache_key with the switches as its `extra`."""
    C = GEN.CACHE
    if not C['on']: return _rendered(binary, item, out, extra)
    key = GEN.cache_key(binary, item, 0, 0, ('rendered', *extra), False)
    entry = CTX['work'] / 'session' / 'g' / 'rendered' / f'{key}.json.gz'
    if C['read'] and entry.exists():
        C['hits'] += 1
        return json.loads(gzip.decompress(entry.read_bytes()))
    r = _rendered(binary, item, out, extra)
    if 'fail' in r: return r
    if entry.exists() and json.loads(gzip.decompress(entry.read_bytes())) != r: C['stale'] += 1
    entry.parent.mkdir(parents=True, exist_ok=True)
    tmp = entry.with_suffix(f'.{os.getpid()}.tmp'); tmp.write_bytes(gzip.compress(json.dumps(r).encode()))
    os.replace(tmp, entry)
    C['stored'] += 1
    return r


PC.rendered = rendered             # in memory: m7a_play_check.goldens looks it up at each call


def number(kind, mode, ri):
    """The run's item number: Episode 2's 100 per kind and 50 per mode, twice that for Episode 1's sets."""
    span = CTX['span']
    return 2 * span * (KINDS + SETS).index(kind) + span * ER.MODES.index(mode) + ri


def demo_of(kind, mode, ri):
    """The run's recording with the kind's header bytes."""
    skill, respawn, fast = ER.KINDS.get(kind, (None, 0, 0))
    d = CTX['work'] / 'demos' / f'{kind}_{mode}'; d.mkdir(parents=True, exist_ok=True)
    data = bytearray(CTX['runs'][ri]['demo'](d).read_bytes())
    if kind in SETS: return data   # a chain or a recording plays its header as it is
    if skill is not None: data[1] = skill
    data[5], data[6] = respawn, fast
    return data


def goldens(kind, mode, ri, data, extra=(), tag=''):
    """The run's play-check directory (m7a_play_check.goldens and the screen size 11 frames) and its item name; exits
    (SystemExit) on a genuine failure."""
    work, k = CTX['work'], number(kind, mode, ri)
    rec = work / 'demos' / f'{kind}_{mode}' / f'E{data[2]}M{data[3]}-skill{data[1]}-{mode}-00000000-{k:06}.lmp'
    rec.write_bytes(bytes(data))
    x, out = work / 'session', work / 'check' / f'PC{k:02}{tag}'
    PC.fresh(out)
    name, _ = PC.goldens(CTX['binary'], rec, [CTX['iwad'][mode]], x, out, k, extra)
    item = EGEN.SR.item_for(name, x / f'{name}.lmp', mode, x / f'{name}.wad', data[1], data[3])
    r = PC.rendered(CTX['binary'], item, x / 'r11' / name, (*extra, '--screenblocks', '11'))
    if 'fail' in r: sys.exit(f'screen size 11: {r["fail"]}')
    m = out / 'm7a_session'
    rows = lambda t: [l for l in t.splitlines() if not l.startswith('#config,')]    # the screen size is noted there
    if [rows(t) for t in (r['session'], PC.G6.golden_sound(r['sound']), r['e2'])] != [
            rows((m / f'{name}.{s}').read_text()) for s in ('session', 'sound', 'e2')]:
        sys.exit('the screen size 11 session, sound or E2 rows differ from size 10\'s')
    (m / f'{name}.sb11.frames').write_text(PC.G6.golden_frames(r['frames']))
    (m / f'{name}.sb11.pause').write_text(r['m6b'])
    return out, name


def parse(text):
    """{line kind: {item: fields}} of the per-recording lines and {total kind: numbers} of the total lines."""
    rows = {}
    for line in text.splitlines():
        line = line[line.find('PLAYCHECK'):]     # one thread: after the harness's "test NAME ... "
        f = line.split(',', 11 if line.startswith('PLAYCHECK,') else 6)
        if f[0] in ('PLAYCHECK', 'PLAYCHECK11'): rows.setdefault(f[0], {})[f[1]] = f[2:]
        elif f[0] in ('PLAYCHECKTOTAL', 'PLAYCHECK11TOTAL'): rows[f[0]] = [int(x) for x in f[1:]]
    return rows


def totals_fault(rows):
    """What is wrong with the total lines of the episodes 1 and 2 play checks, or None: each must be there and agree
    with its per-recording lines in recordings and tics."""
    for kind in ('PLAYCHECK', 'PLAYCHECK11'):
        total, mine = rows.get(f'{kind}TOTAL'), rows.get(kind, {})
        if total is None: return f'no {kind}TOTAL line'
        if total[:2] != [len(mine), sum(int(f[0]) for f in mine.values())]:
            return f'the {kind}TOTAL line {total} disagrees with the per-recording lines'
    return None


def counted(unit, recs, expected, ends, expect_stops=0):
    """The lines of what a batch compared (one, then one per typed stop), and what fails it; `ends`: whether its runs
    have end rows (Episode 1)."""
    got = [r for r in recs if 'tics' in r]
    stops, full = [r for r in got if 'witness' in r], [r for r in got if 'witness' not in r]
    total = lambda rs, k: sum(r.get(k, 0) for r in rs)
    text = (f"compared {unit}: recordings {len(got)} of {expected}, tics {total(full, 'tics')} of "
            f"{total(full, 'session_tics')}, end rows "
            + (str(total(got, 'end_rows')) if ends else 'none (Episode 2: the m7a_session target has no end row)')
            + f"; at a typed stop {len(stops)} recordings, tics {total(stops, 'tics')} of "
            f"{total(stops, 'session_tics')}")
    text += ''.join(f"\n  typed stop {unit}: {r['name']} {ER.stop_name(r['witness'])} at tic {r['stop_tic']} of "
                    f"{r['session_tics']}" for r in stops)
    bad = [] if got else ['zero recordings compared']
    if len(got) < expected: bad.append(f'{len(got)} recordings compared, {expected} expected')
    if not total(got, 'tics'): bad.append('zero tics compared')
    if len(stops) != expect_stops: bad.append(f'{len(stops)} recordings at a typed stop, {expect_stops} expected')
    bad += [f"{r['name']}: {r.get('inserted', 0)} pause insertions, {r.get('paused', 0)} paused frames compared"
            for r in got if r.get('kind') == 'pause' and not (r.get('inserted') and r.get('paused'))]
    bad += [f"{r['name']}: {r['tics']} of {r['session_tics']} tics compared with no typed stop"
            for r in full if r['tics'] < r['session_tics']]
    if ends: bad += [f"{r['name']}: no end row compared with no typed stop" for r in full if not r.get('end_rows')]
    return text, [f'COUNT FAIL {unit}: {b}' for b in bad]


def log_faults(entries):
    """The compared lines of logged batches and what fails them: `entries` are the logs' records in order, each batch's
    header record before its runs."""
    unit = lambda r: (r['kind'], r['mode'], r.get('episode', 2))
    heads, last, bad = {}, {}, [] if entries else ['COUNT FAIL: no records in the logs']
    for r in entries:
        if 'header' in r: heads.setdefault(unit(r), []).append(r); continue
        last[(*unit(r), r['name'])] = r
        if 'fail' in r: bad.append(f"COUNT FAIL {r['kind']} {r['mode']} {r['name']}: a failed run in the log: {r['fail']}")
    texts = []
    for u in sorted({*heads, *(k[:3] for k in last)}):
        name, hs = f'{u[0]} {u[1]} e{u[2]}', heads.get(u, [])
        mine = [r for k, r in last.items() if k[:3] == u]
        want = {n: t for h in hs for n, t in h['runs'].items()}
        text, faults = counted(name, mine, len(want) if hs else len(mine), u[2] == 1, hs[-1]['expect_stops'] if hs else 0)
        if not hs: faults.append(f'COUNT FAIL {name}: no header in the log')
        seen = sorted({f"{r.get('head')}{' dirty' if r.get('dirty') else ''}" for r in mine})
        if len(seen) > 1: faults.append(f"COUNT FAIL {name}: records of more than one head: {', '.join(seen)}")
        faults += [f"COUNT FAIL {name}: {r['name']}: {r['session_tics']} session tics, the header expects {want[r['name']]}"
                   for r in mine if want.get(r['name']) not in (None, r.get('session_tics'))]
        texts.append(f"{text}\n  head {name}: {', '.join(seen) or 'no record'}"); bad += faults
    return texts, bad


def selection_faults(runs, batches, only):
    """Selected recordings that no batch holds (the IWAD's second demo is left out of kinds other than own unless
    --only names it) and requested batches that hold none."""
    placed = {i for _k, _m, idx in batches for i in idx}
    return ([f"{r['name']}: selected, but in no batch (its mode is {r.get('mode')})" for i, r in enumerate(runs)
             if i not in placed and (only or not r['name'].endswith('_DEMO2'))]
            + [f'{k} {m}: the batch holds no recording' for k, m, idx in batches if not idx])


def count_selftest():
    """Made-up records and Rust output: the good ones pass the count checks and each fault fails them."""
    one = dict(name='x', tics=9, session_tics=9, end_rows=1)
    out = 'PLAYCHECK,x,9\nPLAYCHECKTOTAL,1,9,1\nPLAYCHECK11,x,9\nPLAYCHECK11TOTAL,1,9'
    recs = [([], 1), ([one], 2), *(([dict(one, **{k: v})], 1) for k, v in (('tics', 0), ('tics', 8), ('end_rows', 0)))]
    ok = not counted('t', [one], 1, True)[1] and all(counted('t', r, n, True)[1] for r, n in recs)
    bad = ('\n'.join(out.split('\n')[1::2]), out.replace('PLAYCHECKTOTAL,1,9,1', ''), out.replace('11TOTAL,1,9', '11TOTAL,1,8'))
    ok &= totals_fault(parse(out)) is None and all(totals_fault(parse(x)) for x in bad)
    # the logs: a header's runs, a failed run, a second head
    head = dict(header=1, kind='own', mode='retail', episode=1, expect_stops=0, runs={'x': 9})
    run = dict(one, kind='own', mode='retail', episode=1, head='a')
    ok &= not log_faults([head, run])[1] and all(log_faults(x)[1] for x in (
        [dict(head, runs={'x': 9, 'y': 9}), run], [head, dict(run, fail='f')], [run],
        [dict(head, runs={'x': 9, 'y': 9}), run, dict(run, name='y', head='b')]))
    # typed stops, a pause run short of pauses, the selection and --maps
    stop = dict(one, tics=4, end_rows=0, witness='W(3)', stop_tic=4)
    ok &= not counted('t', [stop], 1, True, 1)[1] and bool(counted('t', [stop], 1, True)[1])
    ok &= not counted('t', [dict(one, kind='pause', inserted=5, paused=2)], 1, True)[1] and all(
        counted('t', [dict(one, kind='pause', inserted=i, paused=p)], 1, True)[1] for i, p in ((0, 2), (5, 0)))
    pair = [dict(name='x', mode='retail'), dict(name='y', mode='registered')]
    ok &= not selection_faults(pair[:1], [('hand', 'retail', [0])], None) and all(
        selection_faults(pair[:n], [('hand', 'retail', idx)], None) for n, idx in ((2, [0]), (1, [])))
    try: ER.check_maps({9}, pair[:0]); ok = False
    except SystemExit: pass
    print(f"selftest {'pass' if ok else 'FAIL'}: the count checks fail on missing or short counts, stops and selections")
    return ok


def rust(out):
    """parse() of the two Rust tests over `out`, and the tail of their error output."""
    p = subprocess.run([str(CTX['test']), '--ignored', '--exact', *TESTS, '--test-threads', '1', '--nocapture'],
                       capture_output=True, text=True, env={**os.environ, 'M7A_PLAY_CHECK': str(out)})
    return parse(p.stdout), p.stderr[-400:]


def once(kind, mode, ri, extra=()):
    """One run: the genuine goldens, the Rust drives, the counts (genuine levels, intermissions) and the verdict."""
    data = demo_of(kind, mode, ri)
    rec = dict(kind=kind, mode=mode, name=CTX['runs'][ri]['name'], map=data[3], skill=min(data[1], 4), episode=data[2],
               **CTX['runs'][ri].get('note', {}))
    try:
        if kind == 'pause':
            o, name = goldens('own', mode, ri, demo_of('own', mode, ri))
            rec['placement_hits'] = GEN.CACHE['hits']
            gs = {g['tic']: tuple(g[c] for c in GEN.SESSION_COLUMNS)
                  for g in GEN.S6.rows((o / 'm7a_session' / f'{name}.session').read_text(), 'G')}
            new, rec['inserted'] = EGEN.W29R.with_pauses(bytes(data), gs, ri)
            data = bytearray(new)
        out, name = goldens(kind, mode, ri, data, extra)
    except SystemExit as e:
        return dict(rec, fail=f'genuine side: {e}')
    rec['session_tics'] = (len(data) - 14) // 4
    levels = [l.split(',') for l in (out / 'm7a_session.txt').read_text().splitlines() if l.startswith('L,')]
    states = [g['gamestate'] for g in GEN.S6.rows((out / 'm7a_session' / f'{name}.session').read_text(), 'G')]
    rec.update(levels=dict(Counter(l[7] for l in levels)), maps=[int(l[4]) for l in levels],
               intermissions=sum(b == 1 != a for a, b in zip([0] + states, states)), victories=int(2 in states))
    rows, err = rust(out)
    p10, p11 = rows.get('PLAYCHECK', {}).get(name), rows.get('PLAYCHECK11', {}).get(name)
    if p10 is None or p11 is None: return dict(rec, fail=f'no PLAYCHECK line from a Rust test: {err}')
    rec.update(tics=int(p10[0]), session_rows=int(p10[1]), captures=int(p10[2]), frames10=int(p10[3]),
               masked10=int(p10[4]), undefined10=int(p10[5]), sound_rows=int(p10[6]), e2_rows=int(p10[7]),
               paused=int(p10[8]), frames11=int(p11[1]), masked11=int(p11[2]), undefined11=int(p11[3]), first=p10[9],
               first11=p11[4])
    if CTX['a'].episode == 1:     # its target prints total lines; m7a_session, Episode 2's, has none
        fault = totals_fault(rows)
        if fault: rec['fail'] = fault
        else: rec['end_rows'] = rows['PLAYCHECKTOTAL'][2]
    for f in (p10[9], p11[4]):
        m = re.fullmatch(r'refused at (\d+): (.*)', f)
        if m: rec.update(witness=m[2], stop_tic=int(m[1]))
        elif f != 'equal': rec['fail'] = f"differs: {f.split(':')[0]}"
    return rec


def clean(kind, mode, ri):
    """Deletes what a finished run leaves under --work but its kept outputs and the demo copies."""
    for k in {number(kind, mode, ri), number('own', mode, ri)}:
        x = CTX['work'] / 'session'
        for p in (CTX['work'] / 'check' / f'PC{k:02}', x / 'r' / f'PC{k:02}', x / 'r11' / f'PC{k:02}'):
            shutil.rmtree(p, ignore_errors=True)
        for p in (x / f'PC{k:02}.wad', x / f'PC{k:02}.lmp', x / 'obs' / f'PC{k:02}.w30'): p.unlink(missing_ok=True)


def job(kind, mode, ri, extra=()):
    """once, on the kept genuine outputs where there are any (as episode_real.one), timed."""
    t0, C = time.monotonic(), GEN.CACHE
    stamp = dict(CTX['head'], episode=CTX['a'].episode)
    C.update(on=not CTX['a'].no_cache, read=True, hits=0, stored=0, stale=0)
    try: rec = once(kind, mode, ri, extra)
    except Exception as e:     # a fault of the tool on one run fails that run, not the batch
        rec = dict(kind=kind, mode=mode, name=CTX['runs'][ri]['name'], fail=f'tool error: {e!r}')
    used = ('part' if C['stored'] else 'kept') if C['hits'] else 'stored' if C['stored'] else 'off'
    if 'fail' in rec and C['hits']:
        C.update(read=False)
        rec, used = once(kind, mode, ri, extra), 'full'
        if C['stale']: rec = dict(rec, fail=f"kept genuine outputs differ from a fresh run ({C['stale']} replaced)"
                                  + (f"; {rec['fail']}" if 'fail' in rec else ''))
    if not CTX['a'].keep: clean(kind, mode, ri)
    # every kept output read in any attempt, the pause placement's among them
    return dict(rec, **stamp, genuine_side=used, cache_hits=C['hits'], placement_hits=rec.get('placement_hits', 0),
                wall=round(time.monotonic() - t0, 1))


def read_kept(r):
    """Whether a run's compared genuine side read a kept output, in any attempt (a run read again in full counts; a record
    without cache_hits: by its genuine side)."""
    if 'cache_hits' in r: return r['cache_hits'] > r.get('placement_hits', 0) or r.get('genuine_side') == 'full'
    return r.get('genuine_side') in ('kept', 'part', 'full')


def line(r):
    verdict = f"FAIL {r['fail']}" if 'fail' in r else f"stop {ER.stop_name(r['witness'])} at {r['stop_tic']}" \
        if 'witness' in r else 'equal'
    return (f"{r['kind']} {r['mode']} {r['name']}: {verdict}; tics {r.get('tics', 0)} of {r.get('session_tics', '?')}, "
            f"session rows {r.get('session_rows', 0)}, captures {r.get('captures', 0)}, frames {r.get('frames10', 0)} "
            f"and {r.get('frames11', 0)} (masked {r.get('masked10', 0)} and {r.get('masked11', 0)}, not compared by "
            f"digest {r.get('undefined10', 0)} and {r.get('undefined11', 0)}), paused frames {r.get('paused', 0)}, sound "
            f"rows {r.get('sound_rows', 0)}, E2 rows {r.get('e2_rows', 0)}; levels "
            f"{r.get('levels', {})}, intermissions {r.get('intermissions', 0)}, victories {r.get('victories', 0)}"
            + (f", {r['inserted']} pause insertions" if 'inserted' in r else '')
            + f"; genuine side {r.get('genuine_side')}"
            + (f", kept outputs read {r['cache_hits']} ({r['placement_hits']} for the pause placement)"
               if r.get('cache_hits') else '')
            + f", {r.get('wall')} s")


COUNTS = ('tics', 'session_rows', 'captures', 'frames10', 'frames11', 'masked10', 'masked11', 'undefined10',
          'undefined11', 'paused', 'sound_rows', 'e2_rows', 'intermissions', 'victories')


def table(recs, title, key):
    print(f'\n| {title} | Runs | ' + ' | '.join(COUNTS)
          + ' | New/reborn/carried | Complete | Typed stops | Failures |')
    print('| --- ' + '| ---: ' * (len(COUNTS) + 5) + '|')
    for g in sorted({key(r) for r in recs}):
        mine = [r for r in recs if key(r) == g]
        lv = '/'.join(str(sum(r.get('levels', {}).get(k, 0) for r in mine)) for k in ('new', 'reborn', 'carried'))
        stops = sum('witness' in r and 'fail' not in r for r in mine)
        fails = sum('fail' in r for r in mine)
        print(f'| {g} | {len(mine)} | ' + ' | '.join(str(sum(r.get(c, 0) for r in mine)) for c in COUNTS)
              + f' | {lv} | {len(mine) - stops - fails} | {stops} | {fails} |')


def summary(work):
    """Markdown tables from the logs (the last record of every run): by kind and mode, map, skill; the typed stops."""
    entries = [json.loads(l) for f in sorted((work / 'logs').glob('session_*.jsonl')) for l in f.read_text().splitlines()]
    recs = list({(r['kind'], r['mode'], r['name']): r for r in entries if 'header' not in r}.values())
    texts, bad = log_faults(entries)
    for f in texts + bad: print(f)
    unit = lambda r: f"{r['kind']} {r['mode']}" + (f" e{r['episode']}" if r.get('episode', 2) != 2 else '')
    table(recs, 'Kind, mode', unit)
    table(recs, 'Map, mode', lambda r: f"E{r.get('episode', 2)}M{r.get('map', '?')} {r['mode']}")
    table(recs, 'Skill, mode', lambda r: f"{r.get('skill', '?')} {r['mode']}")
    stops = Counter((ER.stop_name(r['witness']), f"E{r.get('episode', 2)}M{r['map']}", r['skill'], r['mode'])
                    for r in recs if 'witness' in r and 'fail' not in r)
    print('\n| Typed stop | Map | Skill | Mode | Runs |\n| --- | --- | ---: | --- | ---: |')
    for key, n in sorted(stops.items()): print(f'| {" | ".join(map(str, key))} | {n} |')
    freed = Counter()
    for r in recs:
        m = re.search(r'FreedReadOf\((\w+)\)|FreedRead\b', r.get('witness', '')) if 'fail' not in r else None
        if m: freed[(m[1] or 'unnamed', r['kind'], f"E{r.get('episode', 2)}M{r['map']}", r['skill'], r['mode'])] += 1
    print('\n| Freed read (kind) | Run kind | Map | Skill | Mode | Runs |\n| --- | --- | --- | ---: | --- | ---: |')
    for key, n in sorted(freed.items()): print(f'| {" | ".join(map(str, key))} | {n} |')
    print(f'\nfreed-read stops: {sum(freed.values())}; by kind {dict(Counter(k[0] for k in freed.elements()))}')
    kept = Counter(unit(r) for r in recs if read_kept(r))
    print(f'\nunits with a compared run that read kept genuine output (run them again before using their figures): '
          + (', '.join(f'{u} ({n} runs)' for u, n in sorted(kept.items())) or 'none')
          + '; runs whose pause placement alone read kept output: '
          + str(sum(r.get('placement_hits', 0) > 0 and not read_kept(r) for r in recs)))
    und = [r.get('undefined10', 0) + r.get('undefined11', 0) for r in recs]
    print(f'\n{len(recs)} runs, {sum(stops.values())} typed stops, {sum("fail" in r for r in recs)} failures, frames not '
          f'compared by digest {sum(und)} in {sum(bool(u) for u in und)} runs, wall '
          f'{sum(r.get("wall", 0) for r in recs):.0f} s summed over runs')
    return 1 if bad else 0


def repo_head():
    """The repository's head and whether its tree differs from it."""
    git = lambda *c: subprocess.run(['git', *c], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    return dict(head=git('rev-parse', 'HEAD'), dirty=bool(git('status', '--porcelain', '--', '.', ':!.claude')))


def test_binary(target):
    p = subprocess.run(['cargo', 'test', '--release', '-p', 'doom-game', '--test', target, '--no-run',
                        '--message-format=json'], cwd=ROOT, capture_output=True, text=True)
    exe = [j['executable'] for j in (json.loads(l) for l in p.stdout.splitlines() if l.startswith('{'))
           if j.get('reason') == 'compiler-artifact' and j['target']['name'] == target and j.get('executable')]
    if p.returncode or len(exe) != 1: sys.exit(f'the Rust test build failed: {p.stderr[-600:]}')
    return Path(exe[0])


def selftest(mode, ri, run_kind='own'):
    """The faults of the module text on run `ri` in `run_kind`: the first difference must be at each one's tic."""
    data = demo_of(run_kind, mode, ri)
    out, name = goldens(run_kind, mode, ri, data)
    k = min(200, (len(data) - 14) // 8)
    m = f'm7a_session/{name}'

    def masked_tic(path):
        """The tic of the first masked frame (F's digest `undefined`, a masked digest beside it, and not excluded
        whole: column `whole`, f[14]) of the golden."""
        for l in (out / path).read_text().splitlines():
            f = l.split(',')
            if f[0] == 'F' and f[2] == 'undefined' and f[3] != '-' and f[14] == '0': return int(f[1])
        return None

    def frame(path, tic=k, col=None):
        def edit(d):
            p = d / path; rows = p.read_text().splitlines()
            i = next(i for i, l in enumerate(rows) if re.match(rf'[FG],{tic},', l))
            f = rows[i].split(','); at = col or (2 if f[0] == 'F' else 3)
            f[at] = ('0' if f[at][0] != '0' else '1') + f[at][1:]; rows[i] = ','.join(f)
            p.write_text('\n'.join(rows) + '\n')
        return edit

    def command(d):
        p = d / 'demos' / f'{name}.lmp'; b = bytearray(p.read_bytes()); b[13 + 4 * k] = (b[13 + 4 * k] + 7) % 256
        p.write_bytes(b)

    def sound(d):
        p = d / f'{m}.sound'; rows = p.read_text().splitlines()
        i = next(i for i, l in enumerate(rows) if l.startswith(f'R,{k},'))
        f = rows[i].split(','); f[2] = str(int(f[2]) + 1); rows[i] = ','.join(f)
        p.write_text('\n'.join(rows) + '\n')

    def end(d):
        p = d / f'{m}.e2'; t = p.read_text(); i = t.index('\nX,'); j = t.index('\n', i + 1)
        p.write_text(t[:j - 1] + str(1 - int(t[j - 1])) + t[j:])

    ok, kk = True, masked_tic(f'{m}.sb10.frames')
    faults = [('a changed command', command, 'PLAYCHECK', k), ('a changed sound row', sound, 'PLAYCHECK', k),
              ('a changed frame at screen size 10', frame(f'{m}.sb10.frames'), 'PLAYCHECK', k),
              ('a changed frame at screen size 11', frame(f'{m}.sb11.frames'), 'PLAYCHECK11', k),
              ('an extra genuine P_Random draw', None, 'PLAYCHECK', k)]
    if data[2] == 1: faults.append(('a changed end row', end, 'PLAYCHECK', (len(data) - 14) // 4))
    if kk is None: print('selftest note: no masked frame in this run, so no masked digest to change')
    else: faults.append(('a changed masked digest of the first masked frame at screen size 10',
                         frame(f'{m}.sb10.frames', kk, 3), 'PLAYCHECK', kk))
    for what, edit, kind, kt in faults:
        if edit is None: bad, name2 = goldens(run_kind, mode, ri, data, ('--selftest-extra-draw', str(k)), 'd')
        else:
            bad, name2 = CTX['work'] / 'check' / 'selftest', name
            shutil.rmtree(bad, ignore_errors=True); shutil.copytree(out, bad); edit(bad)
        f = rust(bad)[0].get(kind, {}).get(name2, ['?'])[-1]
        got = re.search(r' at (-?\d+)', f)
        good = got is not None and int(got[1]) == kt and not f.startswith('refused')
        print(f"selftest {'pass' if good else 'FAIL'}: {what} at tic {kt}: first difference {f.split(':')[0]}")
        ok &= good
        shutil.rmtree(bad, ignore_errors=True)
    return ok


def episode_goldens():
    """m7a_play_check.goldens for the recordings of any episode (in memory, its file unchanged; each replacement must
    occur exactly once): an E1M recording name admitted, and the I and L rows' episode and the count line's map name
    the header's (data[2]) where they say 2; and the runner's demo-end row."""
    src = inspect.getsource(PC.goldens)
    edits = [("f'I,{name},{mode},{skill},2,{map_number},", "f'I,{name},{mode},{skill},{data[2]},{map_number},"),
             ("f'L,{name},{i},2,{v[2]}", "f'L,{name},{i},{data[2]},{v[2]}"),
             ("E2M{map_number} skill", "E{data[2]}M{map_number} skill")]
    if PC.NAME.pattern.count('E2M') != 1 or any(src.count(old) != 1 for old, _ in edits):   # checked under -O too
        raise SystemExit('m7a_play_check.goldens or NAME changed: a replacement does not occur exactly once')
    PC.NAME = re.compile(PC.NAME.pattern.replace('E2M', 'E[12]M'))
    exec(EGEN._patched(src, edits), PC.__dict__)
    GEN.KEYED = None               # reopened for the module below, as m7a_play_check.py does
    import demo_end_state
    demo_end_state.install()       # the X row of the E2 stream: what the demo's end left
    GEN.KEYED = frozenset(GEN.READ | GEN.module_files())
    GEN.sources_sha.cache_clear()


def chain_runs(a, work, modes, only):
    """The nine chains of M6a in each mode: m6a_session_real.build_chain with the M6a runner (built only when a chain
    demo is not kept yet), kept under --work/chains/<mode>/ and reused."""
    specs, runs, runner = [c for c in EGEN.SR.CHAINS if not only or c[0] in only], [], None
    for mode in modes:
        d = work / 'chains' / mode; d.mkdir(parents=True, exist_ok=True)
        for spec in specs:
            path, built = d / f'{spec[0]}.lmp', 'kept'
            if not path.exists():
                runner = runner or EGEN.SR.ST.build(work / 'chains' / 'runner', a.cc)
                tmp = d / 'building'; shutil.rmtree(tmp, ignore_errors=True); tmp.mkdir()
                os.replace(EGEN.SR.build_chain(runner, spec, mode, ER.iwad_of(a, mode), tmp, tmp / 'work'), path)
                shutil.rmtree(tmp); built = 'built'
            sha = hashlib.sha256(path.read_bytes()).hexdigest()
            runs.append(dict(name=spec[0], map=spec[1], mode=mode, demo=lambda _d, p=path: p,
                             note=dict(chain_demo=built, chain_demo_sha256=sha)))
            print(f'  {mode} {spec[0]}: chain demo {built}, {(path.stat().st_size - 14) // 4} tics')
    return runs


def hand_runs(a, paths):
    """The recordings, each in its file name's mode or, without a token, --untokened-mode's; of --episode's episode."""
    runs = []
    for path in paths:
        data, m = path.read_bytes(), TOKEN.match(path.name)
        mode = m[2] if m else a.untokened_mode
        if mode is None: sys.exit(f'{path.name}: no mode token in the name; give --untokened-mode retail or registered')
        if len(data) < 14 or data[0] != 110 or data[2] != a.episode: sys.exit(f'{path}: not a version 110 demo of '
                                                                              f'episode {a.episode}')
        runs.append(dict(name=path.stem, map=data[3], mode=mode, demo=lambda _d, p=path: p))
    if len({r['name'] for r in runs}) != len(runs): sys.exit('two recordings have the same file name')
    return runs


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--iwad-dir', type=Path); ap.add_argument('--work', type=Path, required=True)
    ap.add_argument('--episode', type=int, default=2, choices=(1, 2)); ap.add_argument('--mode', default='both')
    ap.add_argument('--set', choices=('chains',), help='the nine chains of M6a (--episode 1)')
    ap.add_argument('--recording', type=Path, nargs='+', action='extend', default=[], help='hand recordings')
    ap.add_argument('--untokened-mode', choices=ER.MODES, help='the mode of a recording whose name has no mode token')
    ap.add_argument('--kind', default='own'); ap.add_argument('--only'); ap.add_argument('--maps')
    ap.add_argument('--jobs', type=int, default=2); ap.add_argument('--cc', default='cc')
    ap.add_argument('--no-cache', action='store_true', help='neither read nor keep genuine outputs')
    ap.add_argument('--selftest', action='store_true'); ap.add_argument('--matrix', action='store_true')
    ap.add_argument('--keep', action='store_true', help="keep each run's play-check directory under --work/check")
    ap.add_argument('--expect-stops', type=int, default=0, help='recordings of each batch that end at a typed stop')
    ap.add_argument('--summary', action='store_true'); ap.add_argument('--min-free-gb', type=float, default=20)
    a = ap.parse_args()
    a.synthetic = False
    work = PC.work_folder(ER.work_folder(a), MARKER)
    if a.summary: return summary(work)
    if a.iwad_dir is None or not ER.iwad_of(a, 'retail').is_file():
        print(f'skip: no IWAD copies under {a.iwad_dir} (local-only check): nothing was compared'); return 1
    kinds, modes = a.kind.split(','), list(ER.MODES) if a.mode == 'both' else [a.mode]
    if a.set or a.recording:
        if a.episode != 1 or (a.set and a.recording) or a.kind != 'own': sys.exit('--set and --recording: --episode 1, '
                                                                                  'kind own, one of the two')
        kinds = ['chain' if a.set else 'hand']
    elif any(k not in KINDS for k in kinds): sys.exit(f'--kind: one of {", ".join(KINDS)}')
    if any(m not in ER.MODES for m in modes): sys.exit('--mode: registered, retail or both')
    for d in (work / 'logs', work / 'session'): d.mkdir(parents=True, exist_ok=True)
    if a.episode == 1: episode_goldens()
    only = {x.upper() for x in a.only.split(',')} if a.only else None
    if a.maps and (a.set or a.recording): sys.exit('--maps: not with --set or --recording')
    runs = hand_runs(a, a.recording) if a.recording else ER.runs_of(a, work) if not a.set else [
        dict(name=c[0], map=c[1], mode=m) for m in modes for c in EGEN.SR.CHAINS if not only or c[0] in only]
    if only and only - {r['name'].upper() for r in runs}: sys.exit(f"--only: no recording named {sorted(only - {r['name'].upper() for r in runs})}")
    CTX['span'] = 50 if a.episode == 2 else 100
    if len(runs) > CTX['span']: sys.exit(f'{len(runs)} runs: at most {CTX["span"]} in one pass')
    batches = [(k, m, [i for i, r in enumerate(runs) if r.get('mode') in (None, m)
                       and (k == 'own' or not r['name'].endswith('_DEMO2'))]) for k in kinds for m in modes]
    if faults := selection_faults(runs, batches, only): sys.exit('COUNT FAIL: ' + '; '.join(faults))
    print(f'run matrix: {len(runs)} recordings ({sum(r["name"].endswith("_DEMO2") for r in runs)} the IWAD\'s second '
          f'demo, own only), kinds {",".join(kinds)}, modes {",".join(modes)}: {len(batches)} batches, '
          f'{sum(len(b[2]) for b in batches)} runs')
    for k, m, idx in batches: print(f'  {k} {m}: {len(idx)} runs')
    if a.matrix: return 0
    jobs = max(1, min(a.jobs, ER.JOBS_CAP))
    lock = (work / 'lock').open('w')
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError: sys.exit(f'another process is using {work}')
    ER.guard(a, work)
    if a.set: runs = chain_runs(a, work, modes, only)     # in the order of the matrix above
    target = 'm7a_session' if a.episode == 2 else 'episode_session_play_check'
    CTX.update(a=a, work=work, runs=runs, binary=EGEN.build(work / 'runner', a.cc), test=test_binary(target),
               iwad={m: ER.iwad_of(a, m) for m in ER.MODES}, head=repo_head())
    print(f'Rust side: cargo test --release -p doom-game --test {target}')
    GEN.sources_sha()   # before the pool forks: every worker keys on the same content of the keyed set
    fails, t0 = [], time.monotonic()
    if a.selftest and not count_selftest(): fails.append('count selftest')
    for kind, mode, idx in batches:
        ER.guard(a, work)
        log, recs, t1 = (work / 'logs' / f'session_{kind}_{mode}_e{a.episode}.jsonl').open('a'), [], time.monotonic()
        tics = {runs[i]['name']: None if kind == 'pause' else (len(demo_of(kind, mode, i)) - 14) // 4 for i in idx}
        log.write(json.dumps(dict(header=1, kind=kind, mode=mode, episode=a.episode, **CTX['head'], runs=tics,
                                  expect_stops=a.expect_stops, started=time.strftime('%Y-%m-%dT%H:%M:%S%z'))) + '\n')
        with cf.ProcessPoolExecutor(jobs, mp_context=mp.get_context('fork')) as ex:
            for rec in ex.map(functools.partial(job, kind, mode), idx):
                recs.append(rec); log.write(json.dumps(rec) + '\n'); log.flush(); print(line(rec), flush=True)
        stops = Counter(ER.stop_name(r['witness']) for r in recs if 'witness' in r and 'fail' not in r)
        print(f"{kind} {mode}: {len(recs)} runs, {sum('fail' in r for r in recs)} fail, {sum(stops.values())} end at a "
              f"typed stop {dict(stops)}; " + ', '.join(f'{c} {sum(r.get(c, 0) for r in recs)}' for c in COUNTS)
              + f"; frames not compared by digest {sum(r.get('undefined10', 0) + r.get('undefined11', 0) for r in recs)} "
              f"in {sum(bool(r.get('undefined10', 0) + r.get('undefined11', 0)) for r in recs)} runs"
              + f"; compared runs that read kept genuine output {sum(read_kept(r) for r in recs)}"
              + f'; wall {time.monotonic() - t1:.1f} s at {jobs} jobs', flush=True)
        fails += [line(r) for r in recs if 'fail' in r]
        text, faults = counted(f'{kind} {mode}', recs, len(idx), a.episode == 1, a.expect_stops)
        print(text, flush=True); fails += faults
    print(f'all batches: wall {time.monotonic() - t0:.1f} s at {jobs} jobs')
    if a.selftest:
        GEN.CACHE.update(on=not a.no_cache, read=True)
        k0, m0, idx0 = batches[0]
        if not selftest(m0, idx0[0], k0 if k0 in SETS else 'own'): fails.append('selftest')
    print(f'{len(fails)} failures'); [print(f) for f in fails]
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())
