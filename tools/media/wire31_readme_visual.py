#!/usr/bin/env python3
"""Writes docs/media/wire31-plasma-invulnerability.gif (wire 31): the plasma rifle firing and the inverse colour map.

    wire31_readme_visual.py [--work DIR] [--cargo-target DIR] [--check]

Two of wire 31's rendered items on synthetic maps with our own generated art (tools/reference/wire31_wad.py's w31v
rooms and the shared synthetic WADs; no IWAD), played by the Rust display over the wire 31 simulation at screen size
10 (the doom-render test `wire_31_frames_equal_the_genuine_frames`, run with WIRE31_DUMP so that it writes each frame
it has found equal to the genuine one): PLASVIS (the rifle fired down a dark corridor: its full-bright flash, the
balls in flight and bursting, the cells on the status bar and arms digit 6) and GODVIS (invulnerability: the inverse
colour map on the walls, floors and things while the sky stays as it is, the god face, the rampage face and the evil
grin that beat it). Every 2nd tic at real speed. Panels: the frame, a readout and the pixels that changed since the
previous tic (red).

Only the Rust frames are drawn; no genuine-engine run is made here. What backs them: the test compares every frame
of both items with the committed genuine streams tests/reference/wire31_frames/*.sb10.frames and dumps none unless
it is equal; here every dumped frame must again hash to its F row, and each readout's palette, face and message code
must be the genuine P and X rows'. The readout's fixed colour map is the Rust view's (the test checks it equals the
simulation's DSIM47 field). The palette is the PLAYPAL of the synthetic WADs, at the tic's palette number. The file
has no timestamp or path, so a rerun writes the same bytes. --check compares with the committed file (a local
check: it runs cargo). --work must be outside the repository.
"""
import argparse, hashlib, os, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
for d in ('tools/reference', 'tools/media'):
    sys.path.insert(0, str(ROOT / d))
import e2_wad as WAD, wire31_wad as W31, m5b_readme_visual as B, m6a2_readme_visual as V   # noqa: E402

REF, OUT = ROOT / 'tests/reference', ROOT / 'docs/media/wire31-plasma-invulnerability.gif'
W, H = 320, 200
# item, first and last tic shown, caption
SHOWN = [('PLASVIS', 30, 84, 'PLASVIS: THE PLASMA RIFLE FIRED DOWN A DARK CORRIDOR, CELLS COUNTING DOWN'),
         ('GODVIS', 42, 167, 'GODVIS: INVULNERABILITY, THE INVERSE COLOUR MAP (THE SKY STAYS), GOD FACE, RAMPAGE, GRIN')]
HOLD_CS, EVERY = 100, 2
sha = lambda b: hashlib.sha256(b).hexdigest()


def rows(item, kind):
    return [l.split(',') for l in (REF / f'wire31_frames/{item}.sb10.frames').read_text().splitlines() if l[:2] == f'{kind},']


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/wire31-readme-visual')
    ap.add_argument('--cargo-target', type=Path, default=None)
    ap.add_argument('--check', action='store_true')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents:
        sys.exit('--work must lie outside the repository')
    inputs, dump = work / 'inputs', work / 'dump'
    for d in (inputs, dump):
        shutil.rmtree(d, ignore_errors=True)
        d.mkdir(parents=True)
    for n, b in {**WAD.files(), **W31.files()}.items():
        (inputs / n).write_bytes(b)
    env = dict(os.environ, CARGO_TARGET_DIR=str((a.cargo_target or work / 'target').resolve()),
               WIRE31_INPUTS=str(inputs), WIRE31_DUMP=str(dump))
    p = subprocess.run(['cargo', 'test', '-p', 'doom-render', '--release', '--locked', '--lib',
                        'wire_31_frames_equal_the_genuine_frames', '--', '--ignored'], cwd=ROOT, env=env,
                       capture_output=True, text=True)
    if p.returncode:
        sys.exit(f'the Rust frame test failed:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
    W31.install()
    out_frames, checked = [], 0
    for item, first, last, caption in SHOWN:
        gold = {int(f[1]): f[2] for f in rows(item, 'F')}
        status = {int(f[1]): (int(f[2]), int(f[4])) for f in rows(item, 'P')}
        msg = {int(f[1]): int(f[2]) for f in rows(item, 'X')}
        idx = {int(r[0]): [int(x) for x in r[1:]] for r in (l.split(',') for l in (dump / f'{item}.txt').read_text().splitlines())}
        if sorted(idx) != sorted(gold):
            sys.exit(f'{item}: the dumped tics are not those of the genuine stream')
        pics = {t: (dump / f'{item}_{t}.raw').read_bytes() for t in idx}
        for t, g in gold.items():
            pal, face, fixed, code = idx[t]
            if sha(pics[t]) != g or (pal, face) != status[t] or code != msg.get(t, -1):
                sys.exit(f'{item} tic {t}: the Rust frame or readout differs from the genuine stream')
            checked += 1
        wads = [inputs / w if not w.startswith('tests/') else ROOT / w for w in WAD.wads(item)]
        pal_bytes = V.playpal({'wads': wads})
        for t in range(first, last + 1, EVERY):
            pal_no, face, fixed, code = idx[t]
            cur, prev = pics[t], pics[t - 1]
            n = sum(x != y for x, y in zip(cur, prev))
            free = [i for i in range(255, -1, -1) if i not in set(cur) | set(prev)]
            table = bytearray(pal_bytes[pal_no * 768:(pal_no + 1) * 768])
            ui = {}
            for name, i in zip(B.UI, free):
                ui[name] = i
                table[3 * i:3 * i + 3] = bytes(B.UI[name])
            cv = bytearray([ui['bg']]) * (B.SCREEN_W * B.SCREEN_H)
            diff = bytes(ui['red'] if x != y else ui['black'] for x, y in zip(cur, prev))
            for k, img in enumerate((cur, bytes([ui['black']]) * (W * H), diff)):
                for y in range(H):
                    at = (B.LABEL_H + y) * B.SCREEN_W + k * (W + B.GAP)
                    cv[at:at + W] = img[y * W:(y + 1) * W]
            for k, s in enumerate(('THE FRAME', 'THE READOUT', 'CHANGED SINCE LAST TIC')):
                B.text(cv, k * (W + B.GAP), 4, s, ui['white'], 1 if k == 2 else 2)
            x2, y2 = W + B.GAP + 12, B.LABEL_H + 16
            B.text(cv, x2, y2, f'{item} TIC {t}', ui['white'])
            B.text(cv, x2, y2 + 32, f'PALETTE {pal_no}', ui['white'])
            B.text(cv, x2, y2 + 64, f'FACE    {face}', ui['white'])
            B.text(cv, x2, y2 + 96, 'INVERSE COLOUR MAP' if fixed == 32 else f'COLOUR MAP {fixed}',
                   ui['green'] if fixed == 32 else ui['white'])
            B.text(cv, x2, y2 + 128, f'MESSAGE {code}' if code >= 0 else '', ui['white'])
            y = B.LABEL_H + H + 4
            B.text(cv, 0, y, caption, ui['white'], 1)
            B.text(cv, 0, y + 18, f'TIC {t}: {n} OF {W * H} PIXELS CHANGED SINCE THE PREVIOUS TIC', ui['green'])
            B.text(cv, 0, y + 44, 'RUST FRAMES, EACH EQUAL TO THE GENUINE ENGINE FRAME. EVERY 2ND TIC, REAL SPEED. SYNTHETIC MAPS AND ART',
                   ui['grey'], 1)
            out_frames.append((bytes(table), bytes(cv), free[len(B.UI)]))
    ends = [round((k + 1) * EVERY * 100 / 35) for k in range(len(out_frames))]
    ds = [ends[0]] + [b - x for x, b in zip(ends, ends[1:])]
    ds[-1] += HOLD_CS
    gif, shown = B.write_gif(out_frames, ds)
    B.self_check(gif, shown, ds)
    secs = sum(ds) / 100
    if len(gif) >= 2_000_000 or secs >= 15:
        sys.exit(f'exceeds 2 MB or 15 s ({len(gif)} bytes, {secs} s)')
    print(f'{OUT.name}: {len(out_frames)} frames, {secs:.2f} s, {len(gif)} bytes, sha256 {sha(gif)}; '
          f'{checked} frames equal to the genuine stream digests')
    if a.check:
        if not OUT.exists() or OUT.read_bytes() != gif:
            sys.exit(f'{OUT.relative_to(ROOT)} differs from the regenerated animation')
        print(f'{OUT.relative_to(ROOT)}: identical to the regenerated animation')
    else:
        OUT.write_bytes(gif)
        print(f'wrote {OUT}')


if __name__ == '__main__':
    main()
