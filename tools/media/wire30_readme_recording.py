#!/usr/bin/env python3
"""Writes docs/media/wire30-crushb-side-by-side.svg, the animation of wire 30's crusher item.

    wire30_readme_recording.py [--work DIR] [--out FILE] [--cc CC] [--check]

CRUSHB is a synthetic room (tools/reference/wire30_wad.py, generated here, no IWAD): a fast crusher (special 77)
comes down on the player and on a Baron beside it. The recording replays the item through both engines and shows
them side by side, tic by tic: the genuine engine (the original linuxdoom-1.10 sources, built and run by
tools/reference/wire30_goldens.py, its dumps projected to DSIM46 by the independent encoder) and the Rust engine
(wire 30, `crates/doom-sim/examples/wire30_item_run.rs`, canonical DSIM46 bytes per tic). Every value drawn is read from
those snapshots: the player's and the Baron's health, the crusher's ceiling height and direction. The match mark is
computed from the whole stripped snapshots (the same bytes the goldens digest), not from the digest prefix.

Drawn as a CSS-animated SVG of text frames, by the helpers of make_readme_recording.py (no script, no external file,
no timestamp). `--check` regenerates and compares with the committed file. It needs a C compiler and cargo and runs both
engines under --work (default ~/scratch/wire30-recording; outside the repository). It shows numbers, not the game's picture.
"""
import argparse, hashlib, os, struct, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/media'))
sys.path.insert(0, str(ROOT / 'tools/reference'))
sys.dont_write_bytecode = True
import make_readme_recording as R        # noqa: E402  (text, svg and the colours)
import wire30_goldens as W               # noqa: E402

OUT = ROOT / 'docs/media/wire30-crushb-side-by-side.svg'
COMMAND = 'python3 tools/media/wire30_readme_recording.py'
ITEM, STEP, WINDOW, SHOWN = 'CRUSHB', 6, (76, 83), 9
TITLE = 'Genuine C engine versus Rust engine, one synthetic run (CRUSHB: a crusher comes down on the player)'


def genuine(work, cc):
    """The item's DSIM46 fields per capture from the genuine engine, through the independent encoder."""
    inputs = work / 'inputs'
    inputs.mkdir(parents=True, exist_ok=True)
    for n, b in {**W.WAD.files(), **W.W30.files()}.items(): (inputs / n).write_bytes(b)
    W.W30.install()
    r = W.run(W.build(work, cc), ITEM, inputs, work)
    if not W.G.clean(r): sys.exit('the genuine run is not clean')
    kept, real = [], W.digest
    W.digest = lambda fields: (kept.append(fields), real(fields))[1]
    try: W.project(ITEM, r, inputs)
    finally: W.digest = real
    wads = [str(ROOT / w) if w.startswith('tests/') else str(inputs / w) for w in W.WAD.wads(ITEM)]
    return kept, wads, inputs / f'{ITEM}.lmp'


def rust(work, wads, lmp, target):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    subprocess.run(['cargo', 'build', '-p', 'doom-sim', '--example', 'wire30_item_run', '--release', '--locked', '--quiet'],
                   cwd=ROOT, env=env, check=True)
    out = work / 'rust'
    cmd = [str(target / 'release/examples/wire30_item_run'), '--demo', str(lmp), '--mode', 'registered', '--out', str(out)]
    for w in wads: cmd += ['--wad', w]
    subprocess.run(cmd, check=True)
    return [W.L.decode((out / f'tic_{j:05}.bin').read_bytes())[1] for j in range(len(list(out.glob('tic_*.bin'))))]


def i32(fields, key, none=None):
    v = dict(fields).get(key)
    return none if v is None else struct.unpack('<i', v)[0]


def view(f):
    return dict(hp=i32(f, 'actor.0.health'), baron=i32(f, 'actor.1.health'), ceil=i32(f, 'sector.0.ceiling') / 65536,
                dir=i32(f, 'sector_thinker.0.direction', 0))


def collect(gen, rus):
    rows = []
    for j, (g, r) in enumerate(zip(gen, rus)):
        bg, bs = W.K.stripped(W.E.VERSION, g)[0], W.K.stripped(W.E.VERSION, r)[0]
        rows.append(dict(tic=j, c=view(g), r=view(r), dc=hashlib.sha256(bg).hexdigest()[:8], dr=hashlib.sha256(bs).hexdigest()[:8], same=bg == bs))
    return rows


def cell(v): return f"you {v['hp']:>3} baron {v['baron']:>4} ceiling {v['ceil']:>5.1f} dir {v['dir']:>2}"


def frames(rows):
    total, by = len(rows), {r['tic']: r for r in rows}
    lo, hi = WINDOW
    order = sorted({r['tic'] for r in rows if r['tic'] % STEP == 0 and not lo <= r['tic'] <= hi} | set(range(lo, hi + 1)) | {total - 1})
    out, shown = [], []
    for t in order:
        shown.append(by[t])
        detail = lo <= t <= hi
        body = [R.text(24, 30, TITLE, R.HEAD, 1),
                R.text(24, 52, 'One row per tic: health, the crusher\'s ceiling height (map units), its direction (-1 down, 1 up).', R.DIM),
                R.text(24, 86, 'tic', R.DIM), R.text(86, 86, 'genuine C engine (original code)', R.DIM), R.text(520, 86, 'Rust engine', R.DIM),
                R.text(900, 86, 'digest C | Rust', R.DIM), R.text(1090, 86, 'match', R.DIM)]
        for k, r in enumerate(shown[-SHOWN:]):
            col = R.HOT if r['tic'] == 80 else R.FG
            body += [R.text(24, 112 + 24 * k, f"{r['tic']:>3}", col), R.text(86, 112 + 24 * k, cell(r['c']), col), R.text(520, 112 + 24 * k, cell(r['r']), col),
                     R.text(900, 112 + 24 * k, f"{r['dc']} | {r['dr']}", col), R.text(1090, 112 + 24 * k, '✓' if r['same'] else 'X', R.OK if r['same'] else '#f85149', 1)]
        y = 112 + 24 * SHOWN + 14
        body.append(R.text(24, y, 'now showing every tic' if detail else f'fast-forward: every {STEP}th tic shown (all are compared)', R.DIM))
        body.append(R.text(24, y + 28, f"snapshots compared so far: {sum(1 for r in rows if r['tic'] <= t)} of {total}    mismatches: {sum(1 for r in rows if r['tic'] <= t and not r['same'])}", R.OK, 1))
        if detail and any(r['tic'] == 80 for r in shown[-SHOWN:]):
            body.append(R.text(24, y + 56, 'tic 80: the crusher reaches its bottom step; the player and the Baron are each hit twice in one tic.', R.HOT))
        out.append((0.5 if detail else 0.12, body))
    bad = sum(1 for r in rows if not r['same'])
    out.append((5.0, [R.text(24, 30, TITLE, R.HEAD, 1), R.text(24, 90, 'Result', R.DIM),
                      R.text(24, 130, f'snapshots compared: {total} (the loaded level, then tics 1 to {total - 1})', R.FG, 1),
                      R.text(24, 164, f'mismatches: {bad}', R.OK if not bad else '#f85149', 1),
                      R.text(24, 198, f"the player ends at health {rows[-1]['c']['hp']}, the Baron at {rows[-1]['c']['baron']}", R.FG),
                      R.text(24, 250, 'C side: the original DOOM 1.10 code, built and run here; its dumps are encoded by an independent program.', R.DIM),
                      R.text(24, 274, 'Rust side: the Rust engine, wire 30 (DSIM46). Room and script: generated, synthetic, no IWAD.', R.DIM),
                      R.text(24, 298, 'This shows state numbers, not the game\'s picture.', R.DIM),
                      R.text(24, 342, f'Reproduce: {COMMAND}', R.HEAD)]))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/wire30-recording')
    ap.add_argument('--out', type=Path, default=OUT)
    ap.add_argument('--cc', default='cc')
    ap.add_argument('--check', action='store_true', help='compare with the committed file instead of writing it')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents: sys.exit('--work must lie outside the repository')
    gen, wads, lmp = genuine(work, a.cc)
    rus = rust(work, wads, lmp, work / 'target')
    if len(gen) != len(rus): sys.exit(f'{len(gen)} genuine captures, {len(rus)} Rust')
    rows = collect(gen, rus)
    if any(not r['same'] for r in rows): sys.exit('the engines disagree: no recording is written')
    data, seconds = R.svg(frames(rows))
    data = data.replace('width="1080" height="440"', 'width="1180" height="440"').replace('0 0 1080 440', '0 0 1180 440').encode()
    if a.check:
        same = a.out.exists() and a.out.read_bytes() == data
        print(f"{a.out}: {'identical' if same else 'DIFFERS'} ({len(data)} bytes, {seconds:.1f} s)")
        return 0 if same else 1
    a.out.write_bytes(data)
    print(f'wrote {a.out}: {len(data)} bytes, {seconds:.1f} s of playback, {len(rows)} snapshots compared')
    return 0


if __name__ == '__main__':
    sys.exit(main())
