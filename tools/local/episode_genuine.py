"""The genuine side of tools/local/episode_real.py: the Episode 2 runner's build, a run of it and the independent DSIM48
projection of every level of the run, with tools/local/wire29_genuine.py's kept digests (imported, never edited).

wire29_genuine.py keys what a genuine run returns on everything that determines it, the content of the repository
files read while it loads among them (its keyed set, made by an audit hook), and refuses a run that reads a repository
file outside that set or loads a repository module late. Its keyed set is made once, at the end of its own load, for
the M6b runner and DSIM45. This module reopens it through the module's own globals (`KEYED = None`, so the hook records
reads again), imports what the Episode 2 side needs (the Episode 2 runner with wire 30's slot observer, the DSIM48
encoder and its imports, the C text and tables they read, the synthetic Episode 2 inputs, the comparison, the
recordings' generator and the Episode 1 runs list), and closes it again with this module's file and every module then
loaded in it. So a change to any of them changes every key. What is reused from wire 29 is the machinery, the entry
format and the folder (--work/g/digests); its own entries (DSIM45 digests of Episode 1 on the M6b runner) are never
hits here, because the runner, the sources and the projection differ.

Then, in memory (no file changes), with the exact-once replacement wire29_genuine.py itself uses on m6a_state:
  - m6a_state.levels (the multi-level driver: loads, carried and reborn starts, the stale attacker) names each level's
    map `E<episode>M<map>` from its L row instead of `E1M<map>`, and passes the episode to the projector;
  - its start (level_snapshot_m6a.start_from_rows) reads the player's slot from that map's THINGS;
  - the projector is level_snapshot_wire32.Projector (DSIM48) with the run's parameters, the texture heights of the
    item's WADs (level_snapshot_wire30.texture_heights), the observer's active slots and the game mode, and the state
    digest is DSIM48's (wire29_genuine.SHIM.VERSION).
The observer stream (--w30-out, wire30_goldens.py) has one block of slot rows per dump ending in a D row with the dump's
session tic. A later load's dump and the tic dump that follows it in the same G_Ticker share a session tic
(m6a_state.py, "the runner"), so that tic has two blocks: the load's comes first and is empty (P_SpawnSpecials clears
every activeceilings and activeplats slot, p_spec.c:1350-1355, and nothing else in P_SetupLevel starts a plat or a
ceiling), and the projector reads the second. A repeated tic whose first block is not empty is a failure of the run.

The runner is wire30_goldens.build's (the Episode 2 runner, e2_build.py, with the slot observer) with m6a_state's two
exact-once state patches (the dump of each later load, loads/load_NNNNN.txt), as wire31_carry.py builds it.

wire29_genuine.py must be the first repository module loaded, so the main script imports it first and this module
right after it.
"""
import functools, inspect, struct, sys, threading
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference')); sys.path.insert(0, str(ROOT / 'tools/local'))
sys.path.insert(0, str(ROOT / 'tools'))
sys.dont_write_bytecode = True
import wire29_genuine as GEN          # noqa: E402  the main script imports it first, then this module
GEN.KEYED = None                      # its audit hook records the reads below into GEN.READ
import level_snapshot as L            # noqa: E402
import level_snapshot_m6a as S6       # noqa: E402
import level_snapshot_wire30 as E30   # noqa: E402  (read-only: texture_heights)
import level_snapshot_wire32 as E32   # noqa: E402  (read-only: the DSIM48 projector)
import m6a_state as ST                # noqa: E402  (read-only: the state patches, levels)
import m6b_build as MB                # noqa: E402  (read-only: session_text, replaced in memory for the build)
import e2_build as B                  # noqa: E402  (read-only)
import e2_goldens as EG               # noqa: E402  (read-only: GENUINE, the pinned dump sets)
import e2_wad as WAD                  # noqa: E402  (read-only: the synthetic Episode 2 inputs)
import wire30_goldens as W30G         # noqa: E402  (read-only: driver_text, pinned)
import wire29_real as W29R            # noqa: E402  (read-only: compare)
import m5a_real as M5A                # noqa: E402  (read-only: runs_selected, demo_path)
import m6a_session_real as SR         # noqa: E402  (read-only: item_for, IWAD_NAME)
import e1m1_scripts as SCRIPTS        # noqa: E402  (read-only: the recordings' generator)
GEN.KEYED = frozenset(GEN.READ | GEN.module_files())
GEN.sources_sha.cache_clear()

TL = threading.local()                # per genuine run: the observer file, the game mode, the texture heights, the slots


def _patched(src, replacements):
    for old, new in replacements:
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    return src


exec(_patched(inspect.getsource(ST.levels).replace('def levels(', 'def levels_episode('), [
    ("f'E1M{l[\"map\"]}'", "f'E{l[\"episode\"]}M{l[\"map\"]}'"),
    ('Shifted(stream, max(T, 0)), (kind, p))', "Shifted(stream, max(T, 0)), (kind, p), episode=l['episode'])")]),
     ST.__dict__)
ST.levels = ST.levels_episode


def map_things(wad, episode, map_number):
    """The THINGS lump of E<episode>M<map_number> in `wad` (level_snapshot_m6a.map_things for any episode)."""
    data = Path(wad).read_bytes()
    unpack = struct.unpack_from
    count, offset = unpack('<ii', data, 4)
    names = [unpack('<8s', data, offset + 16 * k + 8)[0].split(b'\0')[0] for k in range(count)]
    at = len(names) - 1 - names[::-1].index(f'E{episode}M{map_number}'.encode())     # W_GetNumForName: the last one
    pos, size = unpack('<ii', data, offset + 16 * (at + 1))
    if names[at + 1] != b'THINGS': raise L.ProjectionError('Unadmitted', 'load', 'no THINGS after the map marker')
    return data[pos:pos + size]


_START = dict(S6.__dict__, map_things_episode=map_things)
exec(_patched(inspect.getsource(S6.start_from_rows),
              [("map_things(wad, l['map'])", "map_things_episode(wad, l['episode'], l['map'])")]), _START)


def slots(text):
    """{dump tic: {'AC': {slot: index}, 'AP': {slot: index}}} of the observer stream (module text)."""
    out, empty, cur = {}, set(), {'AC': {}, 'AP': {}}
    for line in text.splitlines():
        f = line.split(',')
        if f[0] in ('AC', 'AP'): cur[f[0]][int(f[2])] = int(f[3])
        elif f[0] == 'D':
            t = int(f[1])
            if t in out and t not in empty:
                raise L.ProjectionError('DumpDeficiency', t, 'the observer wrote two blocks for a dump tic, the first not empty')
            if t in out: empty.discard(t)
            elif not cur['AC'] and not cur['AP']: empty.add(t)
            out[t], cur = cur, {'AC': {}, 'AP': {}}
    return out


def projector(mapdata, skill, map_number, sounds, start, episode):
    """m6a_state.levels' projector over DSIM48 (wire29_genuine.projector's recording and counting, the DSIM48 class)."""
    T = GEN.TL
    if TL.slots is None: TL.slots = slots(TL.obs.read_text()) if TL.obs.exists() else {}
    pr = E32.Projector(mapdata, skill, map_number, sounds, start, *T.parameters, TL.textures, TL.slots, TL.mode,
                       episode=episode)
    step, k, T.made = pr.step, T.made, T.made + 1

    def recorded(d, following=None):
        out = step(d, following)
        if (k, d.tic) == T.at: T.seen['fields'] = out[0]
        return out
    pr.step = recorded
    found = pr.respawned

    def counted(d):
        out = found(d)
        T.respawns += len(out)
        return out
    pr.respawned = counted
    return pr


GEN.SHIM.VERSION, GEN.SHIM.Projector, GEN.SHIM.start_from_rows = E32.VERSION, projector, _START['start_from_rows']


def build(work, cc):
    """The strict Episode 2 runner with the slot observer and the later loads' dumps (module text)."""
    plain_d, plain_s = B.driver_text, MB.session_text
    B.driver_text = lambda: ST.patched(W30G.driver_text(), [ST.DRIVER_PATCH])
    MB.session_text = lambda: ST.patched(plain_s(), ST.SESSION_PATCHES)
    try: return B.build('strict', work / 'build', cc)
    finally: B.driver_text, MB.session_text = plain_d, plain_s


@functools.lru_cache(maxsize=None)
def texture_heights(wads):
    return E30.texture_heights(list(wads))


def genuine(binary, item, out, respawn, fast, at=None, extra=()):
    """wire29_genuine.genuine with the observer stream (its path a key field through `extra`) read by the projector."""
    obs = out.parent / 'obs' / f'{out.name}.w30'
    obs.parent.mkdir(parents=True, exist_ok=True)
    obs.unlink(missing_ok=True)
    TL.obs, TL.mode, TL.slots = obs, item['mode'], None
    TL.textures = texture_heights(tuple(str(w) for w in item['wads']))
    try: return GEN.genuine(binary, item, out, respawn, fast, at, ('--w30-out', str(obs), *extra))
    finally: obs.unlink(missing_ok=True)
