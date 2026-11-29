"""Local-only: the genuine side of tools/local/wire29_real.py (never in CI: it reads the commercial IWAD): the M6b strict
runner's build, a run of it, the independent DSIM45 projection of every level of the run, and the kept digests.

The kept digests (--work/g/digests, scratch only, never committed): what genuine_run returns for a run, the per-capture
digests and per-tic G columns, is kept under a key of everything that determines it (cache_key): the runner binary, the
IWAD's content and file name, the recording, the mode, skill, parameters and switches, and the content of the keyed set.
The keyed set is made as this module loads, by an audit hook: every repository file opened for reading while it and its
imports load (the C text and tables the projection parses among them) and the source of every repository module then
loaded but the main script's (wire29_real.py passes arguments only, each a key field or a hashed file; a bytecode file
stands for its source). This module is therefore imported before any other repository module. The hook stays: a
repository file outside the keyed set that genuine_run opens for reading, or a module it loads, makes that run a
failure naming the file, which is never kept. Not covered: the system's libc and libm and the Python standard library
beyond sys.version; a fresh run depends on them the same way. --no-cache neither reads nor writes entries.
"""
import functools, hashlib, inspect, json, os, shutil, subprocess, sys, threading, types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
READ, LATE, RUN, KEYED = set(), [], dict(on=False), None


def module_files():
    """The source files of the loaded repository modules, but the main script's."""
    main = getattr(sys.modules.get('__main__'), '__file__', None)
    files = {Path(m.__file__).resolve() for m in list(sys.modules.values()) if getattr(m, '__file__', None)}
    return {f for f in files if ROOT in f.parents and f != (main and Path(main).resolve())}


def audit(event, args):
    """Repository files opened for reading: the keyed set while this module loads, the late reads of a genuine_run."""
    if event != 'open' or not isinstance(args[0], (str, bytes, os.PathLike)): return
    if (args[2] & os.O_ACCMODE == os.O_WRONLY) if args[1] is None else not set(args[1]) & set('r+'): return
    p = Path(os.path.realpath(os.fsdecode(args[0])))
    if ROOT not in p.parents or p.suffix == '.pyc' or not p.is_file(): return
    if KEYED is None: READ.add(p)
    elif RUN['on'] and p not in KEYED: LATE.append(p)


if module_files() - {Path(__file__).resolve()}: sys.exit('wire29_genuine must be imported before any other repository module')
sys.addaudithook(audit)
sys.path.insert(0, str(ROOT / 'tools/reference')); sys.path.insert(0, str(ROOT / 'tools/local'))
sys.dont_write_bytecode = True
import m6a_state as ST                # noqa: E402  (read-only: the state patches, levels)
import m6a_build as B6A               # noqa: E402
import m6b_build as B6B               # noqa: E402  (read-only)
import m6b_goldens as G               # noqa: E402  (read-only: RECOMMENDED switches, ENV, tables_of)
import level_snapshot_m6a as S6       # noqa: E402
import level_snapshot_wire29 as E     # noqa: E402
import wire29_goldens as W29          # noqa: E402  (read-only: check_table)
import m6a_session_real as SR         # noqa: E402  (read-only: cut_at)

SESSION_COLUMNS = ('gamestate', 'map', 'leveltime', 'gametic', 'levelstarttic', 'prndindex', 'rndindex', 'paused')
# m6a_state.levels for runs with paused tics (in memory, the module file unchanged): a paused tic's dump repeats its
# leveltime, so the captures are those after the load dump and their session tics must be consecutive
_SRC = inspect.getsource(ST.levels).replace('def levels(', 'def levels_paused(')
for _old, _new in (('            if d.tic == 0: continue\n', '            if j == 0: continue\n'),
                   ('        if [c[0] for c in caps] != list(range(1, len(caps) + 1)):',
                    '        if caps and [c[1] for c in caps] != list(range(caps[0][1], caps[0][1] + len(caps))):')):
    assert _SRC.count(_old) == 1, _old
    _SRC = _SRC.replace(_old, _new)
exec(_SRC, ST.__dict__)
TL = threading.local()        # per genuine run: the parameters, the capture to record (diagnosis), what was recorded


def projector(mapdata, skill, map_number, sounds, start):
    """m6a_state.levels' projector, over DSIM45 (the declared override, as wire28_real.py's over DSIM44)."""
    pr = E.Projector(mapdata, skill, map_number, sounds, start, *TL.parameters)
    step, k, TL.made = pr.step, TL.made, TL.made + 1

    def recorded(d, following=None):
        out = step(d, following)
        if (k, d.tic) == TL.at: TL.seen['fields'] = out[0]
        return out
    pr.step = recorded
    found = pr.respawned

    def counted(d):
        out = found(d)
        TL.respawns += len(out)
        return out
    pr.respawned = counted
    return pr


SHIM = types.SimpleNamespace(**{k: getattr(S6, k) for k in dir(S6) if not k.startswith('__')})
SHIM.VERSION, SHIM.Projector = E.VERSION, projector
KEYED = frozenset(READ | module_files())      # complete here: nothing below imports or reads a repository file


def build(work, cc):
    """The M6b strict runner with m6a_state's later-load dumps (module text)."""
    session = work / 'patched' / B6A.SESSION_C.name
    session.parent.mkdir(parents=True, exist_ok=True)
    session.write_bytes(ST.patched(B6A.text(B6A.SESSION_C), ST.SESSION_PATCHES).encode('latin-1'))
    plain_driver, plain_session = B6A.driver_text, B6A.SESSION_C
    B6A.driver_text, B6A.SESSION_C = (lambda: ST.patched(plain_driver(), [ST.DRIVER_PATCH])), session
    try: return B6B.build('strict', work / 'build', cc)
    finally: B6A.driver_text, B6A.SESSION_C = plain_driver, plain_session


CACHE = dict(on=False, read=True, hits=0, stored=0, stale=0)    # per process (a pool worker runs one replay at a time)


@functools.lru_cache(maxsize=None)
def file_sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


@functools.lru_cache(maxsize=None)
def sources_sha():
    """One digest of the content of the keyed set (module text)."""
    return hashlib.sha256(''.join(f'{f.relative_to(ROOT)}:{file_sha(f)}\n' for f in sorted(KEYED)).encode()).hexdigest()


def cache_key(binary, item, respawn, fast, extra, paused):
    """The digest of everything that determines genuine()'s result for a run."""
    what = dict(format=2, runner=file_sha(str(binary)), wads=[file_sha(str(w)) for w in item['wads']],
                wadnames=[Path(w).name for w in item['wads']],
                recording=hashlib.sha256(Path(item['lmp_path']).read_bytes()).hexdigest(), name=item['name'],
                lump=item['lump'], mode=item['mode'], skill=item['skill'], map=item['map'], respawn=respawn, fast=fast,
                extra=list(extra), paused=bool(paused), switches=G.M5C.RECOMMENDED,
                env={k: G.ENV.get(k) for k in ('ASAN_OPTIONS', 'UBSAN_OPTIONS')}, sources=sources_sha(),
                python=sys.version)
    return hashlib.sha256(json.dumps(what, sort_keys=True).encode()).hexdigest()


def restored(j):
    """A kept entry with genuine()'s own types (tuples, integer keys)."""
    return dict(j, levels=[(*v[:4], [tuple(c) for c in v[4]]) for v in j['levels']],
                grows={int(t): tuple(c) for t, c in j['grows'].items()})


def genuine(binary, item, out, respawn, fast, at=None, extra=(), paused=False):
    """genuine_run's result, from the kept digests when the run's key has an entry (never for a diagnosis)."""
    if not CACHE['on'] or at is not None: return genuine_run(binary, item, out, respawn, fast, at, extra, paused)
    entry = out.parent / 'digests' / f'{cache_key(binary, item, respawn, fast, extra, paused)}.json'
    if CACHE['read'] and entry.exists():
        CACHE['hits'] += 1
        return restored(json.loads(entry.read_text()))
    g = genuine_run(binary, item, out, respawn, fast, at, extra, paused)
    if 'fail' in g: return g
    text = json.dumps(g)
    assert restored(json.loads(text)) == g, 'a kept entry must read back as the run'
    if entry.exists() and restored(json.loads(entry.read_text())) != g: CACHE['stale'] += 1
    entry.parent.mkdir(parents=True, exist_ok=True)
    tmp = entry.with_suffix(f'.{os.getpid()}.tmp'); tmp.write_text(text); os.replace(tmp, entry)
    CACHE['stored'] += 1
    return g


def genuine_run(binary, item, out, respawn, fast, at=None, extra=(), paused=False):
    """projected_run's result, or dict(fail) when the run read a repository file outside the keyed set (module text)."""
    LATE.clear(); RUN.update(on=True)
    try: g = projected_run(binary, item, out, respawn, fast, at, extra, paused)
    finally: RUN.update(on=False)
    late = sorted({*LATE, *(module_files() - KEYED)})
    if not late: return g
    return dict(fail='genuine side: read after import, outside the cache key: ' + ', '.join(str(f.relative_to(ROOT)) for f in late))


def projected_run(binary, item, out, respawn, fast, at, extra, paused):
    """dict(levels [(load, tic, map, kind, [(leveltime, digest)])], tics, end) or dict(fail); with `at` (level,
    leveltime) also the projected fields of that capture (diagnosis)."""
    ST.S = SHIM
    if out.exists(): shutil.rmtree(out)
    (out / 'dumps' / 'loads').mkdir(parents=True)
    cmd = [str(binary), '--wad', str(item['wads'][0]), '--wad', str(item['lmp_path']), '--demo', item['lump'],
           '--game-mode', item['mode'], '--out', str(out / 'dumps'), *[x for kv in G.M5C.RECOMMENDED.items() for x in kv],
           '--render', 'none', '--sound-out', str(out / 'sound.txt'), '--session-out', str(out / 'session.txt'),
           '--m6b-out', str(out / 'm6b.txt'), *extra]
    p = subprocess.run(cmd, capture_output=True, text=True, env=G.ENV)
    rd = lambda n: (out / n).read_text() if (out / n).exists() else ''
    r = dict(session=rd('session.txt'), sound=rd('sound.txt'), m6b=rd('m6b.txt'), dumps=out / 'dumps')
    try:
        if p.returncode or ' end=marker ' not in p.stdout: return dict(fail=f'genuine exit {p.returncode}: {p.stderr[-300:]}')
        W29.check_table(item['name'], r, item['skill'], respawn, fast)
        gs = S6.rows(r['session'], 'G')
        victory = next((g['tic'] for g in gs if g['gamestate'] == 2), None)
        if victory is not None: r = dict(r, session=SR.cut_at(r['session'], victory), sound=SR.cut_at(r['sound'], victory))
        TL.made, TL.seen, TL.parameters, TL.at, TL.respawns = 0, {}, (respawn, fast), at, 0
        lv = (ST.levels_paused if paused else ST.levels)(r, item)
    except (ST.L.ProjectionError, SystemExit) as e:
        return dict(fail=f'genuine side: {e}')
    finally:
        shutil.rmtree(out, ignore_errors=True)
    return dict(levels=[(v['load'], max(v['tic'], 0), v['map'], v['kind'], [(c[0], c[2].hex(), c[1]) for c in v['captures']])
                        for v in lv], tics=len(gs), victory=victory, fields=TL.seen.get('fields'), respawns=TL.respawns,
                grows={g['tic']: tuple(g[c] for c in SESSION_COLUMNS) for g in gs})
