#!/usr/bin/env python3
"""Writes docs/media/wire33-shadow-bite.gif (wire 33): a Demon biting a player whose body carries MF_SHADOW.

    wire33_readme_visual.py [--work DIR] [--cargo-target DIR] [--check]

The synthetic genuine-engine item SHADBITE (tools/reference/shadow_bite_wad.py with e2_wad.py's WADs and our own generated
art; no IWAD): the player takes the partial-invisibility sphere and a Demon bites him; each A_FaceTarget draws the random
number generator twice for a shadowed target (p_enemy.c:794-795). Played by the Rust simulation under policy 33 and drawn
by the Rust display at screen size 10 (the doom-render example wire32_frames with --policy 33, a release build). Panels: the
frame, a readout that sets the original's recorded numbers (the M rows of tests/reference/shadow_bite_state.txt: the
player's health and the random index before and after each entry into a melee state) beside Rust's, and the pixels that
changed since the previous tic (red). Every 2nd tic at real speed.

What is and is not shown equal. Before writing anything this script requires Rust's health and random index to equal the
golden's at every M row of the item. The state equality of every capture (the golden's digests, over DSIM49 and DSIM48) is
proved by wire33_genuine_tests, not recomputed here. No genuine frame stream exists for the item, so the frames are NOT
shown equal to the original's pictures, and the display's sound-draw index is not the original's; the numbers in the
readout are the original's and Rust's, and they agree. The palette is the PLAYPAL of the synthetic WADs. The file has no
timestamp or path, so a rerun writes the same bytes. --check compares with the committed file (a local check: it runs
cargo). --work must be outside the repository. --selftest alters one expected value in memory and requires the refusal.
"""
import argparse, hashlib, os, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
for d in ('tools/reference', 'tools/media'):
    sys.path.insert(0, str(ROOT / d))
import e2_wad as WAD, shadow_bite_wad as SB, m5b_readme_visual as B, m6a2_readme_visual as V   # noqa: E402

MEDIA, GOLDEN = ROOT / 'docs/media', ROOT / 'tests/reference/shadow_bite_state.txt'
W, H = 320, 200
ITEM, OUT_NAME, FIRST, LAST, EVERY, HOLD_CS = 'SHADBITE', 'wire33-shadow-bite.gif', 12, 124, 2, 150
CAPTION = 'SHADBITE: A DEMON BITES THE PLAYER WHILE HE IS INVISIBLE (MF_SHADOW): THE ORIGINAL AND RUST AGREE ON HEALTH AND RANDOM INDEX'
sha = lambda b: hashlib.sha256(b).hexdigest()


def golden_rows(selftest):
    """The item's M rows: (capture, state, health before, after, random index before, after)."""
    rows = [l.split(',') for l in GOLDEN.read_text().splitlines() if l.startswith(f'M,{ITEM},')]
    rows = [(int(r[2]), r[3], *map(int, r[4:8])) for r in rows]
    if selftest:
        rows[2] = rows[2][:3] + (rows[2][3] + 1,) + rows[2][4:]
    return rows


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/wire33-readme-visual')
    ap.add_argument('--cargo-target', type=Path, default=None)
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--selftest', action='store_true')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents:
        sys.exit('--work must lie outside the repository')
    inputs = work / 'inputs'
    shutil.rmtree(inputs, ignore_errors=True)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **SB.files()}.items():
        (inputs / n).write_bytes(b)
    SB.install()
    target = (a.cargo_target or work / 'target').resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), WIRE32_INPUTS=str(inputs))
    p = subprocess.run(['cargo', 'build', '--release', '--locked', '-p', 'doom-render', '--example', 'wire32_frames'],
                       cwd=ROOT, env=env, capture_output=True, text=True)
    if p.returncode:
        sys.exit(f'the example did not build:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
    meta, wads, dump = WAD.ITEMS[ITEM], WAD.wads(ITEM), work / f'dump_{ITEM}'
    shutil.rmtree(dump, ignore_errors=True)
    p = subprocess.run([str(target / 'release/examples/wire32_frames'), '--lmp', ITEM, '--map', str(meta['map']),
                        '--skill', str(meta['skill']), '--mode', meta['mode'], '--wads', ','.join(wads), '--policy', '33',
                        '--out', str(dump)], cwd=ROOT, env=env, capture_output=True, text=True)
    if p.returncode:
        sys.exit(f'{ITEM}: the Rust frames failed:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
    ro = [l.split() for l in (dump / 'readout.txt').read_text().splitlines()]
    if len(ro) < LAST or int(ro[LAST - 1][0]) != LAST - 1:
        sys.exit(f'{ITEM}: no frame for capture {LAST}')
    # capture j is the state after j session tics: readout line j - 1 (health at [3], random index at [7])
    rust = lambda j: (int(ro[j - 1][3]), int(ro[j - 1][7]))
    rows = golden_rows(a.selftest)
    for j, state, h0, h1, p0, p1 in rows:
        if (*rust(j - 1), *rust(j)) != (h0, p0, h1, p1):
            sys.exit(f'{ITEM} capture {j} ({state}): Rust health/index {rust(j - 1)} -> {rust(j)}, the original {(h0, p0)} -> {(h1, p1)}')
    print(f'{ITEM}: Rust equals the original at all {len(rows)} melee-state entries (health, random index)')
    pics = {int(r[0]) + 1: (dump / f'frame_{int(r[0]):05d}.raw').read_bytes() for r in ro}
    pal_bytes = V.playpal({'wads': [inputs / w if not w.startswith('tests/') else ROOT / w for w in wads]})
    out_frames = []
    for j in range(FIRST, LAST + 1, EVERY):
        pal_no = int(ro[j - 1][1])
        cur, prev = pics[j], pics[j - 1]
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
        for k, s in enumerate(('THE FRAME (RUST)', 'THE READOUT', 'CHANGED SINCE LAST TIC')):
            B.text(cv, k * (W + B.GAP), 4, s, ui['white'], 1 if k == 2 else 2)
        x2, y2 = W + B.GAP + 12, B.LABEL_H + 8
        B.text(cv, x2, y2, f'CAPTURE {j}', ui['white'])
        B.text(cv, x2, y2 + 24, f'HEALTH {rust(j)[0]} INDEX {rust(j)[1]} (RUST)', ui['white'], 1)
        done = [r for r in rows if r[0] <= j]
        if done:
            c, state, h0, h1, p0, p1 = done[-1]
            B.text(cv, x2, y2 + 48, f'LAST MELEE STATE {state[2:]}', ui['white'], 1)
            B.text(cv, x2, y2 + 64, f'ENTERED AT CAPTURE {c}', ui['white'], 1)
            B.text(cv, x2, y2 + 88, f'ORIGINAL HEALTH {h0} TO {h1}', ui['green'], 1)
            B.text(cv, x2, y2 + 104, f'ORIGINAL INDEX {p0} TO {p1}', ui['green'], 1)
            B.text(cv, x2, y2 + 120, f'RUST     HEALTH {rust(c - 1)[0]} TO {rust(c)[0]}', ui['white'], 1)
            B.text(cv, x2, y2 + 136, f'RUST     INDEX {rust(c - 1)[1]} TO {rust(c)[1]}', ui['white'], 1)
        y = B.LABEL_H + H + 4
        B.text(cv, 0, y, CAPTION, ui['white'], 1)
        B.text(cv, 0, y + 18, f'CAPTURE {j}: {n} OF {W * H} PIXELS CHANGED SINCE THE PREVIOUS CAPTURE', ui['green'])
        B.text(cv, 0, y + 44, 'RUST FRAMES, NOT COMPARED WITH THE ORIGINAL PICTURES (THE STATE IS). EVERY 2ND TIC AT REAL SPEED. SYNTHETIC MAP AND ART',
               ui['grey'], 1)
        out_frames.append((bytes(table), bytes(cv), free[len(B.UI)]))
    ends = [round((k + 1) * EVERY * 100 / 35) for k in range(len(out_frames))]
    ds = [ends[0]] + [b - x for x, b in zip(ends, ends[1:])]
    ds[-1] += HOLD_CS
    gif, shown = B.write_gif(out_frames, ds)
    B.self_check(gif, shown, ds)
    secs = sum(ds) / 100
    if len(gif) >= 2_000_000 or secs >= 15:
        sys.exit(f'{OUT_NAME} exceeds 2 MB or 15 s ({len(gif)} bytes, {secs} s)')
    print(f'{OUT_NAME}: {len(out_frames)} frames, {secs:.2f} s, {len(gif)} bytes, sha256 {sha(gif)}')
    dest = MEDIA / OUT_NAME
    if a.check:
        if not dest.exists() or dest.read_bytes() != gif:
            sys.exit(f'{dest.relative_to(ROOT)} differs from the regenerated animation')
        print(f'{dest.relative_to(ROOT)}: identical to the regenerated animation')
    else:
        dest.write_bytes(gif)
        print(f'wrote {dest}')


if __name__ == '__main__':
    main()
