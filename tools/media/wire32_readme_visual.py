#!/usr/bin/env python3
"""Writes docs/media/wire32-cyberdemon-volley.gif and docs/media/wire32-e2m8-exit.gif (wire 32): the Cyberdemon's rocket
volley and the E2M8 boss death that ends the level.

    wire32_readme_visual.py [--work DIR] [--cargo-target DIR] [--check]

Two of wire 32's synthetic genuine-engine items (tools/reference/wire32_wad.py's CYBVOLL and tools/reference/e2_wad.py's
BOSSE2M8, with the shared synthetic WADs and our own generated art; no IWAD), played by the Rust simulation under the
vanilla profile and drawn by the Rust display at screen size 10 (the doom-render example wire32_frames, a
release build). Panels: the frame, a readout (the player's and the Cyberdemon's health, the Cyberdemon's state name, the
exit request) and the pixels that changed since the previous tic (red). Every 2nd tic at real speed.

What is and is not shown equal. The simulation behind each picture equals the genuine engine at every capture of the
item (the goldens tests/reference/episode2_items_state.txt, compared by episode2_items_genuine_tests): that is the evidence, and it is
about the state, not about these pixels. No genuine frame stream exists for either item, so the frames are NOT shown
equal to the genuine engine's (as wire 31's PLASVIS and GODVIS were), and the display's sound-draw index is not the
original's. In BOSSE2M8 the player stands inside the telefragged Cyberdemon, so the 3D view shows only the arena wall;
the readout carries the death. The palette is the PLAYPAL of the synthetic WADs, at the tic's palette number. The files
have no timestamp or path, so a rerun writes the same bytes. --check compares with the committed files (a local check:
it runs cargo). --work must be outside the repository.
"""
import argparse, hashlib, os, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
for d in ('tools/reference', 'tools/media'):
    sys.path.insert(0, str(ROOT / d))
import e2_wad as WAD, wire32_wad as W32, m5b_readme_visual as B, m6a2_readme_visual as V   # noqa: E402

MEDIA = ROOT / 'docs/media'
W, H = 320, 200
# item, output, first and last tic shown, caption
SHOWN = [('CYBVOLL', 'wire32-cyberdemon-volley.gif', 44, 125,
          'CYBVOLL: THE CYBERDEMON FIRES ITS THREE ROCKETS (A_CYBERATTACK), THE LATER TWO AT THE BODY'),
         ('BOSSE2M8', 'wire32-e2m8-exit.gif', 20, 132,
          'BOSSE2M8: THE TELEFRAGGED CYBERDEMON DIES AND A_BOSSDEATH ENDS E2M8. THE PLAYER STANDS INSIDE IT, SO THE VIEW IS THE WALL')]
HOLD_CS, EVERY = 150, 2
sha = lambda b: hashlib.sha256(b).hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--work', type=Path, default=Path.home() / 'scratch/wire32-readme-visual')
    ap.add_argument('--cargo-target', type=Path, default=None)
    ap.add_argument('--check', action='store_true')
    a = ap.parse_args()
    work = a.work.resolve()
    if work == ROOT or ROOT in work.parents:
        sys.exit('--work must lie outside the repository')
    inputs = work / 'inputs'
    shutil.rmtree(inputs, ignore_errors=True)
    inputs.mkdir(parents=True)
    for n, b in {**WAD.files(), **W32.files()}.items():
        (inputs / n).write_bytes(b)
    W32.install()
    target = (a.cargo_target or work / 'target').resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), WIRE32_INPUTS=str(inputs))
    p = subprocess.run(['cargo', 'build', '--release', '--locked', '-p', 'doom-render', '--example', 'wire32_frames'],
                       cwd=ROOT, env=env, capture_output=True, text=True)
    if p.returncode:
        sys.exit(f'the example did not build:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
    exe = target / 'release/examples/wire32_frames'
    failed = False
    for item, out_name, first, last, caption in SHOWN:
        meta = WAD.ITEMS[item]
        dump = work / f'dump_{item}'
        shutil.rmtree(dump, ignore_errors=True)
        wads = WAD.wads(item)
        p = subprocess.run([str(exe), '--lmp', item, '--map', str(meta['map']), '--skill', str(meta['skill']),
                            '--mode', meta['mode'], '--wads', ','.join(wads), '--out', str(dump)],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        if p.returncode:
            sys.exit(f'{item}: the Rust frames failed:\n{p.stdout[-1500:]}{p.stderr[-1500:]}')
        ro = [l.split() for l in (dump / 'readout.txt').read_text().splitlines()]
        if len(ro) <= last or int(ro[last][0]) != last:
            sys.exit(f'{item}: no frame for tic {last}')
        pics = {int(r[0]): (dump / f'frame_{int(r[0]):05d}.raw').read_bytes() for r in ro}
        pal_bytes = V.playpal({'wads': [inputs / w if not w.startswith('tests/') else ROOT / w for w in wads]})
        out_frames = []
        for t in range(first, last + 1, EVERY):
            _, pal_no, face, health, exited, cyber_health, cyber_state, _rng = ro[t]
            pal_no, face = int(pal_no), int(face)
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
            for k, s in enumerate(('THE FRAME (RUST)', 'THE READOUT', 'CHANGED SINCE LAST TIC')):
                B.text(cv, k * (W + B.GAP), 4, s, ui['white'], 1 if k == 2 else 2)
            x2, y2 = W + B.GAP + 12, B.LABEL_H + 16
            B.text(cv, x2, y2, f'{item} TIC {t}', ui['white'])
            B.text(cv, x2, y2 + 32, f'PLAYER HEALTH {health}', ui['white'])
            B.text(cv, x2, y2 + 64, f'CYBERDEMON HEALTH {cyber_health}', ui['red'] if int(cyber_health) <= 0 else ui['white'])
            B.text(cv, x2, y2 + 96, cyber_state, ui['white'])
            B.text(cv, x2, y2 + 128, 'LEVEL EXIT REQUESTED' if exited == '1' else '', ui['green'])
            y = B.LABEL_H + H + 4
            B.text(cv, 0, y, caption, ui['white'], 1)
            B.text(cv, 0, y + 18, f'TIC {t}: {n} OF {W * H} PIXELS CHANGED SINCE THE PREVIOUS TIC', ui['green'])
            B.text(cv, 0, y + 44, 'RUST FRAMES, NOT COMPARED WITH THE GENUINE ENGINE (THE STATE IS). EVERY 2ND TIC AT REAL SPEED. SYNTHETIC MAP AND ART',
                   ui['grey'], 1)
            out_frames.append((bytes(table), bytes(cv), free[len(B.UI)]))
        ends = [round((k + 1) * EVERY * 100 / 35) for k in range(len(out_frames))]
        ds = [ends[0]] + [b - x for x, b in zip(ends, ends[1:])]
        ds[-1] += HOLD_CS
        gif, shown = B.write_gif(out_frames, ds)
        B.self_check(gif, shown, ds)
        secs = sum(ds) / 100
        if len(gif) >= 2_000_000 or secs >= 15:
            sys.exit(f'{out_name} exceeds 2 MB or 15 s ({len(gif)} bytes, {secs} s)')
        print(f'{out_name}: {len(out_frames)} frames, {secs:.2f} s, {len(gif)} bytes, sha256 {sha(gif)}')
        dest = MEDIA / out_name
        if a.check:
            if not dest.exists() or dest.read_bytes() != gif:
                print(f'{dest.relative_to(ROOT)} differs from the regenerated animation')
                failed = True
            else:
                print(f'{dest.relative_to(ROOT)}: identical to the regenerated animation')
        else:
            dest.write_bytes(gif)
            print(f'wrote {dest}')
    if failed:
        sys.exit(1)


if __name__ == '__main__':
    main()
