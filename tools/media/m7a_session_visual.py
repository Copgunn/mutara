#!/usr/bin/env python3
"""Writes the four Episode 2 session animations of docs/validation/M7A_SESSION.md (docs/media/m7a-session-*.gif).

    m7a_session_visual.py [--work DIR] [--cargo-target DIR] [--check]

Synthetic items only (tools/reference/e2_wad.py and m7a_session_wad.py, our own maps and art; no IWAD): the start
(E2START), the intermission (CHAIN2), E2M8's exit into the finale (BOSSE2M8) and the sky (CHAIN2S), each in registered
mode (left) and retail mode (right, the twin item with the same demo). The Rust episode session plays each demo
(doom-game's m7a_session_frames example, release build, screen size 10) and every tic frame drawn here must equal the
digest of the genuine engine's frame in tests/reference/m7a_session/ (the F and G rows), else the script exits. Every
animation is built and checked in memory first and the files are written only after all four passed. The melt steps are not in those goldens and are not compared. Each caption counts the shown pictures that
differ between the two modes. The files have no timestamp or path, so a rerun writes the same bytes; --check compares
with the committed files (a local check: it runs cargo). --work must lie outside the repository and /mnt, and be empty or
hold the marker file .m7a_session_visual (written into an empty one); only its inputs, dump_* and target folders are replaced.
"""
import argparse, hashlib, os, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
for d in ('tools/reference', 'tools/media'):
    sys.path.insert(0, str(ROOT / d))
import e2_wad as WAD, m7a_session_wad as M7, m5b_readme_visual as B, m6a2_readme_visual as V   # noqa: E402

W, H, GAP, LABEL_H, CAPTION_H, HOLD_CS = 320, 200, 4, 22, 58, 150
B.SCREEN_W, B.SCREEN_H = 2 * W + GAP, LABEL_H + H + CAPTION_H
GENUINE = ROOT / 'tests/reference/m7a_session'
# name, (registered item, retail item), zoom, segments (tic range, every, centiseconds; melt every, centiseconds), caption
SEG = lambda lo, hi, e, cs, me=0, mcs=0: dict(lo=lo, hi=hi, e=e, cs=cs, me=me, mcs=mcs)
JOBS = [
    ('start', ('E2START', 'E2STARTR'), False, [SEG(0, 34, 1, 6, 2, 11)],
     'THE FIRST LEVEL OF AN EPISODE 2 SESSION: THE LEVEL-START MELT, THEN E2M1 TIC BY TIC, HALF SPEED'),
    ('intermission', ('CHAIN2', 'CHAIN2R'), False, [SEG(64, 136, 1, 6, 2, 11)],
     'E2M1 EXIT, MELT, THE INTERMISSION (FINISHED, THEN ENTERING WITH ITS ANIMATIONS), MELT, E2M2. HALF SPEED'),
    ('e2m8-exit', ('BOSSE2M8', 'BOSSE8R'), False, [SEG(100, 133, 2, 6, 2, 11), SEG(134, 1780, 30, 10), SEG(1781, 1979, 40, 10, 2, 11)],
     'E2M8 EXIT: MELT TO THE TEXT SCREEN (EVERY 30TH TIC, 0.1 S EACH), THEN THE MELT TO THE PICTURE'),
    ('sky', ('CHAIN2S', 'CHAIN2R'), True, [SEG(130, 153, 1, 6)],
     'E2M2 AFTER THE LOAD, FAR WALL ZOOMED 4X: THE SKY STRIP BY MODE (REGISTERED SKY2, RETAIL SKY1). HALF SPEED'),
]
MARKER = '.m7a_session_visual'
sha = lambda b: hashlib.sha256(b).hexdigest()


def rows_as(item):
    """The item whose frames golden `item` reads (the `rows_as` column of its I row in episode2_session.txt)."""
    cols, found = None, None
    for l in (ROOT / 'tests/reference/episode2_session.txt').read_text().splitlines():
        f = l.split(',')
        if f[0] == '#columns' and f[1] == 'I':
            cols = f[2:]
        elif f[0] == 'I' and f[1] == item:
            found = dict(zip(cols, f[1:]))['rows_as']
    if found is None:
        sys.exit(f'{item}: no I row in episode2_session.txt')
    return item if found == '-' else found


def golden(item):
    path = GENUINE / f'{item}.sb10.frames'
    if not path.exists():                                   # a twin item reads its twin's frames (rows_as)
        path = GENUINE / f'{rows_as(item)}.sb10.frames'
    g = {}
    for l in path.read_text().splitlines():
        f = l.split(',')
        if f[0] == 'F': g[int(f[1])] = f[2]
        if f[0] == 'G': g[int(f[1])] = f[3]
    return g


def rows(dump):
    out = []
    for l in (dump / 'index.txt').read_text().splitlines():
        f = l.split(',')
        out.append(('D', int(f[1]), 0, int(f[2])) if f[0] == 'D' else ('M', int(f[1]), int(f[2]), int(f[3]), f[4] == '1'))
    return out


def pick(rs, segs):
    """(row, centiseconds) for each shown picture."""
    out = []
    for r in rs:
        for s in segs:
            if s['lo'] <= r[1] <= s['hi']:
                if r[0] == 'D' and (r[1] - s['lo']) % s['e'] == 0:
                    out.append((r, s['cs']))
                if r[0] == 'M' and s['me'] and (r[2] % s['me'] == 0 or r[4]):
                    out.append((r, s['mcs']))
                break
    return out


def zoom(px):
    """Columns 120 to 199 and rows 15 to 64 of the frame at 4x (the far wall's sky strip)."""
    return b''.join(bytes(v for v in px[y * W + 120:y * W + 200] for _ in range(4)) * 4 for y in range(15, 65))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/m7a-session-visual')
    ap.add_argument('--cargo-target', type=Path, default=None)
    ap.add_argument('--check', action='store_true')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents or work.parts[1:2] == ('mnt',):
        sys.exit('--work must lie outside the repository and /mnt')
    if work.is_dir() and any(work.iterdir()) and not (work / MARKER).is_file():
        sys.exit(f'--work {work}: not empty and without {MARKER}; give an empty folder or one this tool made')
    work.mkdir(parents=True, exist_ok=True)
    (work / MARKER).touch()
    inputs = work / 'inputs'
    shutil.rmtree(inputs, ignore_errors=True)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **M7.files()}.items():
        (inputs / n).write_bytes(b)
    M7.install()
    target = (a.cargo_target or work / 'target').resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    p = subprocess.run(['cargo', 'build', '--release', '--locked', '-p', 'doom-game', '--example', 'm7a_session_frames'],
                       cwd=ROOT, env=env, capture_output=True, text=True)
    if p.returncode:
        sys.exit(f'the example did not build:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
    exe = target / 'release/examples/m7a_session_frames'
    paths = lambda it: [inputs / w if not w.startswith('tests/') else ROOT / w for w in WAD.wads(it)]
    dumps = {}
    for it in sorted({i for _, items, _, _, _ in JOBS for i in items}):
        dump = work / f'dump_{it}'
        shutil.rmtree(dump, ignore_errors=True)
        cmd = [str(exe), '--demo', str(inputs / f'{it}.lmp'), '--mode', WAD.ITEMS[it]['mode'], '--out', str(dump)]
        for w in paths(it):
            cmd += ['--wad', str(w)]
        p = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True)
        if p.returncode or p.stderr:
            sys.exit(f'{it}: the Rust frames failed:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
        dumps[it] = dump
    failed, built = False, []
    for name, (left, right), zoomed, segs, caption in JOBS:
        rs, rr = rows(dumps[left]), rows(dumps[right])
        if [r[:4] for r in rs] != [r[:4] for r in rr]:
            sys.exit(f'{name}: the two modes do not give the same tics, melt steps and palettes')
        for it in (left, right):                            # every drawn tic frame equals the genuine engine's digest
            g = golden(it)
            for r, _ in pick(rows(dumps[it]), segs):
                if r[0] == 'D' and sha((dumps[it] / f'd_{r[1]}.raw').read_bytes()) != g[r[1]]:
                    sys.exit(f'{name}: {it} tic {r[1]} differs from the genuine digest')
        pal = V.playpal({'wads': paths(left)})
        frames, delays, differ = [], [], 0
        for r, cs in pick(rs, segs):
            f = f'd_{r[1]}.raw' if r[0] == 'D' else f'm_{r[1]}_{r[2]}.raw'
            pics = [(dumps[it] / f).read_bytes() for it in (left, right)]
            differ += pics[0] != pics[1]
            pal_no = r[3]
            if zoomed:
                pics = [zoom(x) for x in pics]
            frames.append((r, pal_no, pics))
            delays.append(cs)
        shown = []
        for r, pal_no, pics in frames:
            used = set(pics[0]) | set(pics[1])
            free = [i for i in range(255, -1, -1) if i not in used]
            table = bytearray(pal[pal_no * 768:(pal_no + 1) * 768])
            ui = {}
            for k, i in zip(('bg', 'white', 'grey', 'green'), free):
                ui[k] = i
                table[3 * i:3 * i + 3] = bytes(B.UI[k])
            if len(free) < 5:
                sys.exit(f'{name}: not enough unused palette entries')
            cv = bytearray([ui['bg']]) * (B.SCREEN_W * B.SCREEN_H)
            for k, img in enumerate(pics):
                w, h = (W, 50 * 4) if zoomed else (W, H)
                for y in range(h):
                    at = (LABEL_H + y) * B.SCREEN_W + k * (W + GAP)
                    cv[at:at + W] = img[y * w:(y + 1) * w]
                B.text(cv, k * (W + GAP), 4, ('REGISTERED', 'RETAIL')[k], ui['white'])
            y = LABEL_H + H + 4
            what = f'TIC {r[1]}' if r[0] == 'D' else f'MELT OF TIC {r[1]} STEP {r[2]}'
            B.text(cv, 0, y, caption, ui['white'], 1)
            B.text(cv, 0, y + 14, f'{what}.  {differ} OF {len(frames)} SHOWN PICTURES DIFFER BETWEEN THE MODES', ui['green'], 1)
            B.text(cv, 0, y + 28, 'RUST FRAMES. THE TIC FRAMES EQUAL THE GENUINE ENGINE (DIGESTS), THE MELT STEPS ARE NOT COMPARED', ui['grey'], 1)
            B.text(cv, 0, y + 40, 'SYNTHETIC MAP AND ART. NO IWAD.', ui['grey'], 1)
            shown.append((bytes(table), bytes(cv), free[4]))
        delays[-1] += HOLD_CS
        gif, seen = B.write_gif(shown, delays)
        B.self_check(gif, seen, delays)
        secs = sum(delays) / 100
        out_name = f'm7a-session-{name}.gif'
        if len(gif) >= 2_000_000 or secs >= 15:
            sys.exit(f'{out_name} exceeds 2 MB or 15 s ({len(gif)} bytes, {secs} s)')
        print(f'{out_name}: {len(shown)} frames, {secs:.2f} s, {len(gif)} bytes, {differ} pictures differ between modes, sha256 {sha(gif)}')
        built.append((ROOT / 'docs/media' / out_name, gif))
    for dest, gif in built:                                 # every animation passed its checks: now compare or write
        if a.check:
            same = dest.exists() and dest.read_bytes() == gif
            print(f'{dest.relative_to(ROOT)}: {"identical to" if same else "differs from"} the regenerated animation')
            failed |= not same
        else:
            dest.write_bytes(gif)
            print(f'wrote {dest}')
    if failed:
        sys.exit(1)


if __name__ == '__main__':
    main()
