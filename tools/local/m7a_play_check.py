#!/usr/bin/env python3
"""Local-only: Episode 2 sessions recorded by doom-play (E2M<map>-skill<n>-<retail|registered>-<stamp>.lmp) checked
against the genuine engine tic for tic: session rows, DSIM48 level state digests, sound rows, E2 rows and frames.

The game mode is the file name's token; map and skill are the header's. Each recording is copied into --work under a
short name (W_AddFile takes at most 8 characters of a file's name as its lump name, w_wad.c:99-120), and the --wad
files (the IWAD first, as doom-play was given them) are written as one WAD with every lump in load order
(tools/local/episode_real.merged_wad), which the genuine runner and the Rust session both load. IWADs are only read;
every copy stays in --work.

Genuine: tools/local/episode_genuine.py's Episode 2 runner (the slot observer, the later loads' dumps) with
--render none, every level projected by the independent DSIM48 encoder level_snapshot_wire32.py (cut at the victory,
as there), and the same runner at screenblocks 10 for the session, sound, E2 and frame streams (golden rows of
m6a_goldens) and the pause stream (the M6b stream's B rows of paused tics and MP music calls); the E2 stream ends with
the X row of tools/reference/demo_end_state.py (what the demo's end left). The goldens go under --work in the layout of
tests/reference/m7a_session; then

    M7A_PLAY_CHECK=OUT cargo test --release -p doom-game --test episode_session_play_check -- --ignored --exact \\
        play_check_recordings_equal_the_genuine_engine --nocapture

drives each recording through the session doom-play runs and prints a PLAYCHECK line per recording: its counts and the first
difference by tic. Expected values come from the genuine engine and the independent encoder, never from Rust output.

--selftest proves the check can fail, on the first recording only (it needs 2 tics or more), at K = min(20, half its
tics): one command changed at tic K (the Rust side must first differ at K) and the genuine runs with
--selftest-extra-draw K (one more P_Random before session tic K; first difference at K). A recording of zero tics
compares only its load: the verdict is then ZERO TICS, not PASS. --work must be empty or hold the tool's marker file
.m7a_play_check (written into an empty one); only folders under it are replaced. --record builds a recording of ours first: the scripted session of that target's
record_a_scripted_episode_session through the app, as doom-play records it (--record MAP,SKILL,TICS,MODE).
--synthetic uses the generated Episode 2 WADs (tools/reference/e2_wad.py and m7a_session_wad.py: PAUSE2's set, E2M1
and E2M2 with a sky and M_PAUSE) in place of --wad. Only counts, tics and pass/fail are printed.

    m7a_play_check.py (--wad IWAD [--wad PWAD ..] | --synthetic) (--recording FILE .. | --record MAP,SKILL,TICS,MODE)
                      --work DIR [--selftest] [--cc CC]
"""
import argparse, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/local')); sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import wire29_genuine as GEN       # noqa: E402  first repository module (episode_genuine.py)
import episode_genuine as EGEN     # noqa: E402  (read-only: build, the DSIM48 projection of a run)
GEN.KEYED = None                   # reopened for the modules below, as episode_genuine.py does
import episode_real as ER          # noqa: E402  (read-only: merged_wad)
import m6a_goldens as G6           # noqa: E402  (read-only: golden_frames, golden_sound)
import e2_wad as WAD               # noqa: E402  (read-only: the synthetic inputs)
import m7a_session_wad as M7       # noqa: E402  (read-only: the synthetic inputs)
import demo_end_state              # noqa: E402  (install: the E2 stream's X row, which the Rust side reads)
demo_end_state.install()
GEN.KEYED = frozenset(GEN.READ | GEN.module_files())
GEN.sources_sha.cache_clear()
GEN.CACHE.update(on=False)
# wire29_genuine.py's levels for runs with paused tics (used for every run: a run without one has consecutive session
# tics too), with episode_genuine.py's two replacements for any episode, and each level's load dump kept as its capture 0
# (session tic -1 for the first level, the load tic for a later one, which the tic dump of that G_Ticker shares), as
# tests/reference/m7a_session's .dsim48 files hold it. In memory; every module file unchanged; each replacement must
# occur exactly once.
PATCHES = [
    ("f'E1M{l[\"map\"]}'", "f'E{l[\"episode\"]}M{l[\"map\"]}'"),
    ('Shifted(stream, max(T, 0)), (kind, p))', "Shifted(stream, max(T, 0)), (kind, p), episode=l['episode'])"),
    ('            if j == 0: continue\n', ''),
    ('        if caps and [c[1] for c in caps] != list(range(caps[0][1], caps[0][1] + len(caps))):',
     '        if caps[1:] and [c[1] for c in caps[1:]] != list(range(caps[1][1], caps[1][1] + len(caps) - 1)):')]
if any(GEN._SRC.count(old) != 1 for old, _new in PATCHES):    # checked even under python -O, which drops asserts
    raise SystemExit('wire29_genuine.levels_paused changed: a replacement does not occur exactly once')
exec(EGEN._patched(GEN._SRC, PATCHES), EGEN.ST.__dict__)

MARKER = '.m7a_play_check'
NAME = re.compile(r'E2M([1-9])-skill([0-9])-(retail|registered)-[0-9]{8}-[0-9]{6}(-[0-9]+)?\.lmp$')
TEST = ['cargo', 'test', '--release', '-p', 'doom-game', '--test', 'episode_session_play_check', '--', '--ignored', '--exact']
COLUMNS = ['#schema,DOOM-M7A-SESSION-v1', '#generator,tools/local/m7a_play_check.py (local only)',
           '#columns,I,item,mode,skill,episode_byte,map_byte,tics,captures,end,dumps_sha256,session_sha256,sound_sha256,'
           'm6b_sha256,e2_sha256,frames10_sha256,frames11_sha256,rows_as,e2_pinned',
           '#columns,L,item,level,episode,map,load_tic,start_gametic,kind,captures,map_sha256,sequence_sha256']


def rendered(binary, item, out, extra):
    """The session, sound, E2 and frame streams of the runner at screenblocks 10 (module text), or dict(fail)."""
    shutil.rmtree(out, ignore_errors=True); out.mkdir(parents=True)
    cmd = [str(binary), '--wad', str(item['wads'][0]), '--wad', str(item['lmp_path']), '--demo', item['lump'],
           '--game-mode', item['mode'], '--no-dump', *[x for kv in GEN.G.M5C.RECOMMENDED.items() for x in kv],
           '--render', 'every', '--screenblocks', '10', '--frames', str(out / 'frames.txt'),
           *[x for s in ('session', 'sound', 'e2', 'm6b') for x in (f'--{s}-out', str(out / f'{s}.txt'))], *extra]
    p = subprocess.run(cmd, capture_output=True, text=True, env=GEN.G.ENV, timeout=3600)
    if p.returncode or ' end=marker ' not in p.stdout: return dict(fail=f'rendered run exit {p.returncode}: {p.stderr[-300:]}')
    return {s: (out / f'{s}.txt').read_text() for s in ('session', 'sound', 'e2', 'frames', 'm6b')}


def goldens(binary, rec, wads, work, out, k, extra=()):
    """Writes one recording's genuine goldens under `out` as item PC<k>; returns (item name, count line) or exits."""
    m = NAME.search(rec.name) or sys.exit(f'{rec}: not an Episode 2 recording name')
    mode, name, data = m[3], f'PC{k:02}', rec.read_bytes()
    lmp = work / f'{name}.lmp'; lmp.write_bytes(data)
    skill, map_number, respawn, fast = data[1], data[3], int(data[5] != 0), int(data[6] != 0)
    pauses = sum(b == 0x81 for b in data[13 + 3:-1:4])
    wad = work / f'{name}.wad'
    ER.merged_wad(wads, wad)
    item = EGEN.SR.item_for(name, lmp, mode, wad, skill, map_number)
    EGEN.TL.obs, EGEN.TL.mode, EGEN.TL.slots = work / 'obs' / f'{name}.w30', mode, None
    EGEN.TL.obs.parent.mkdir(parents=True, exist_ok=True); EGEN.TL.obs.unlink(missing_ok=True)
    EGEN.TL.textures = EGEN.texture_heights((str(wad),))
    g = GEN.genuine(binary, item, work / 'g' / name, respawn, fast, None, ('--w30-out', str(EGEN.TL.obs), *extra), True)
    r = rendered(binary, item, work / 'r' / name, extra)
    for x in (g, r):
        if 'fail' in x: sys.exit(f'{rec.name}: {x["fail"]}')
    d = out / 'm7a_session'; d.mkdir(parents=True, exist_ok=True); (out / 'demos').mkdir(exist_ok=True)
    shutil.copy(lmp, out / 'demos' / lmp.name)
    files = {'session': r['session'], 'sound': G6.golden_sound(r['sound']), 'e2': r['e2'],
             'sb10.frames': G6.golden_frames(r['frames']), 'sb10.pause': r['m6b'],
             'dsim48': '#columns,C,level,capture,session_tic,state_sha256\n' + ''.join(
                 f'C,{i},{j},{c[2]},{c[1]}\n' for i, v in enumerate(g['levels']) for j, c in enumerate(v[4]))}
    for ext, text in files.items(): (d / f'{name}.{ext}').write_text(text)
    tics = (len(data) - 14) // 4
    caps = sum(len(v[4]) for v in g['levels'])
    rows = [f'I,{name},{mode},{skill},2,{map_number},{tics},{caps},-,' + ','.join('-' * 7) + f',{name},-']
    rows += [f'L,{name},{i},2,{v[2]},{v[1]},-,{v[3]},{len(v[4])},-,-' for i, v in enumerate(g['levels'])]
    with open(out / 'm7a_session.txt', 'a') as f: f.write(''.join(x + '\n' for x in rows))
    with open(out / 'm7a_play_check.wads', 'a') as f: f.write(f'{name},{wad}\n')
    return name, (f'{rec.name} as {name}: {mode}, E2M{map_number} skill {skill}, {tics} tics, levels '
                  f'{[v[2] for v in g["levels"]]}, {caps} genuine captures, {pauses} pause commands')


def work_folder(path, marker):
    """`path` resolved: outside the repository and /mnt, and empty (the marker file `marker` is then written) or
    holding `marker`, so every folder the tool replaces under it is the tool's own; exits otherwise."""
    work = path.resolve()
    if work == ROOT or ROOT in work.parents or work.parts[1:2] == ('mnt',):
        sys.exit('--work must lie outside the repository and /mnt')
    if work.is_dir() and any(work.iterdir()) and not (work / marker).is_file():
        sys.exit(f'--work {work}: not empty and without {marker}; give an empty folder or one this tool made')
    work.mkdir(parents=True, exist_ok=True); (work / marker).touch()
    return work


def fresh(out):
    if out.exists(): shutil.rmtree(out)
    out.mkdir(parents=True)
    (out / 'm7a_session.txt').write_text('\n'.join(COLUMNS) + '\n')


def rust(out):
    """{item: PLAYCHECK fields} of the Rust check over `out`, and its exit code."""
    p = subprocess.run([*TEST, 'play_check_recordings_equal_the_genuine_engine', '--nocapture'], cwd=ROOT,
                       capture_output=True, text=True, env={**os.environ, 'M7A_PLAY_CHECK': str(out)})
    rows = {f[1]: f[2:] for f in (l.split(',', 11) for l in p.stdout.splitlines() if l.startswith('PLAYCHECK,'))}
    if not rows: sys.exit(f'the Rust check printed no PLAYCHECK line: {p.stderr[-600:]}')
    return rows, p.returncode


def first_tic(fields):
    m = re.search(r' at (-?\d+)', fields[9])
    return int(m[1]) if m else None


def record(spec, wads, work):
    """A recording of ours: the scripted session through the app (module text)."""
    map_number, skill, tics, mode = spec.split(',')
    d = work / 'recorded'; shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
    wad = work / 'record.wad'; ER.merged_wad(wads, wad)
    env = {**os.environ, 'M7A_RECORD': ','.join([str(d), mode, map_number, skill, tics, str(wad)])}
    p = subprocess.run([*TEST, 'record_a_scripted_episode_session', '--nocapture'], cwd=ROOT, capture_output=True,
                       text=True, env=env)
    got = sorted(d.glob('E2M*.lmp'))
    if p.returncode or len(got) != 1: sys.exit(f'the recorder failed: {p.stderr[-600:]}')
    return got[0]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--wad', type=Path, action='append', default=[])
    ap.add_argument('--synthetic', action='store_true')
    ap.add_argument('--recording', type=Path, action='append', default=[])
    ap.add_argument('--record')
    ap.add_argument('--work', type=Path, required=True)
    ap.add_argument('--selftest', action='store_true')
    ap.add_argument('--cc', default='cc')
    a = ap.parse_args()
    work = work_folder(a.work, MARKER)
    if a.synthetic:
        inputs = work / 'inputs'; shutil.rmtree(inputs, ignore_errors=True); inputs.mkdir()
        for n, b in {**WAD.files(), **M7.files()}.items(): (inputs / n).write_bytes(b)
        M7.install()
        a.wad = [ROOT / w if w.startswith('tests/') else inputs / w for w in WAD.wads('PAUSE2')]
    if not a.wad: sys.exit('--wad or --synthetic is required')
    recs = list(a.recording) + ([record(a.record, a.wad, work)] if a.record else [])
    if not recs: sys.exit('--recording or --record is required')
    binary = EGEN.build(work / 'runner', a.cc)
    out = work / 'check'; fresh(out)
    names = []
    for k, rec in enumerate(recs):
        name, line = goldens(binary, rec, a.wad, work, out, k)
        names.append(name); print(line)
    rows, code = rust(out)
    if sorted(rows) != names: print(f'FAIL: PLAYCHECK lines for {sorted(rows)}, recordings {names}')
    for n, f in rows.items():
        print(f'{n}: {f[0]} tics, session rows {f[1]}, captures {f[2]}, frames {f[3]} (masked {f[4]}, not compared by '
              f'digest {f[5]}), sound rows {f[6]}, E2 rows {f[7]}, paused frames {f[8]}; first difference: {f[9]}')
    ok = code == 0 and sorted(rows) == names and all(f[9] == 'equal' for f in rows.values())
    zero = [n for n, f in rows.items() if f[0] == '0']
    for n in zero: print(f'{n}: a zero-tic recording: only its load is compared')
    if a.selftest:
        tics = (recs[0].stat().st_size - 14) // 4
        k = min(20, tics // 2)
        if k < 1: sys.exit('selftest: the first recording has fewer than 2 tics')
        bad = work / 'self_cmd'; shutil.rmtree(bad, ignore_errors=True); shutil.copytree(out, bad)
        demo = bytearray((bad / 'demos' / 'PC00.lmp').read_bytes())
        demo[13 + 4 * k] = (demo[13 + 4 * k] + 7) % 256
        (bad / 'demos' / 'PC00.lmp').write_bytes(demo)
        got = first_tic(rust(bad)[0]['PC00'])
        print(f'selftest {"pass" if got == k else "FAIL"}: one command changed at tic {k}: first difference at {got}')
        ok &= got == k
        draw = work / 'self_draw'; fresh(draw)
        goldens(binary, recs[0], a.wad, work, draw, 0, ('--selftest-extra-draw', str(k)))
        got = first_tic(rust(draw)[0]['PC00'])
        print(f'selftest {"pass" if got == k else "FAIL"}: an extra P_Random draw before tic {k}: first difference at {got}')
        ok &= got == k
    verdict = 'FAIL' if not ok else 'ZERO TICS' if zero else 'PASS'
    print(verdict)
    return 0 if verdict == 'PASS' else 1


if __name__ == '__main__':
    sys.exit(main())
