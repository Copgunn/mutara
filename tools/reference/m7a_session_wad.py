#!/usr/bin/env python3
"""Demos (and small IWADs) of the Episode 2 session items that e2_wad.py's items leave out: the chain and the E2M8
exit into the finale in retail, the chain into a sky room in both modes, a pause on an Episode 2 session, G_InitNew's clamp of the demo header's episode and
map bytes (g_game.c:1386-1412), a death and reborn reload after an intermission, and the finale after an intermission.
Read by tools/reference/m7a_session_goldens.py and episode2_session_goldens.py.

Everything is drawn or written by this tool and e2_wad.py (imported read-only; its tables are extended in memory by
install(), the module file is not changed); nothing comes from any IWAD. The files are generated, not committed:
tests/reference/m7a_session_inputs.txt (DOOM-M7A-SESSION-INPUTS-v1) holds the SHA-256 of each, which --check compares
byte for byte with a fresh generation.

  m7pse.wad   e2_wad's E2M1 and E2M2 corridors of the group `epi` and an M_PAUSE picture (m6b_wad.pause_picture,
              read-only), which D_Display draws while paused (d_main.c:302-311)
  m7sky.wad   e2_wad's E2M1 corridor and, on E2M2, e2_wad's start room, open to the sky
  m7clmp.wad  an E1M1 corridor (e2_wad.epi_map), the map a demo whose episode byte is 0 plays (g_game.c:1386-1387)
  m7rbn.wad   e2_wad's E2M1 corridor and, on E2M2, a corridor whose floor is sector special 16 (20 damage every 32
              tics, p_spec.c:1036-1046)
  m7fin.wad   e2_wad's E2M7 corridor and its E2M8 boss room (the Cyberdemon telefragged, A_BossDeath, p_enemy.c:1609-1756)
  ITEM.lmp    e2_wad.lump's version-110 demo, then the header bytes of `header` set ({offset: value}), and for every
              tic in `pauses` the ticcmd's buttons byte set to 0x81 (BT_SPECIAL | BTS_PAUSE, d_event.h:80, 91), on which
              G_Ticker toggles `paused` (g_game.c:701-711); the script line at such a tic is a still `cmd 1 0 0 0 0`

    m7a_session_wad.py              write tests/reference/m7a_session_inputs.txt (the digests)
    m7a_session_wad.py --check      regenerate in memory and compare every digest (writes nothing)
    m7a_session_wad.py --out DIR    write every file under DIR
"""
import argparse, hashlib, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/reference'))
import e2_wad as WAD             # noqa: E402  (read-only: rooms, items, lump, map_lumps)
import m6a_wad as W              # noqa: E402  (read-only: the WAD writer)
import m6b_wad as M6B            # noqa: E402  (read-only: pause_picture)

INPUTS, INPUTS_SCHEMA = ROOT / 'tests/reference/m7a_session_inputs.txt', 'DOOM-M7A-SESSION-INPUTS-v1'
PAUSE, TICCMD, HEADER = 0x81, 4, 13             # g_game.c:1555-1566 (the header), 1499-1502 (a ticcmd)
STILL = 'cmd 1 0 0 0 0'
ROOMS = {'m7pse': {'E2M1': WAD.ROOMS['epi']['E2M1'], 'E2M2': WAD.ROOMS['epi']['E2M2']},
         'm7sky': {'E2M1': WAD.ROOMS['epi']['E2M1'], 'E2M2': WAD.start_room},
         'm7clmp': {'E1M1': lambda: WAD.epi_map('e1m1')},
         'm7rbn': {'E2M1': WAD.ROOMS['epi']['E2M1'], 'E2M2': lambda: death_hall()},
         'm7fin': {'E2M7': WAD.ROOMS['epi']['E2M7'], 'E2M8': WAD.ROOMS['boss']['E2M8']}}
EXTRA = {'m7pse': [('M_PAUSE', M6B.pause_picture())]}
# PAUSE2: paused at tic 20 while walking, unpaused at 36 (the level stands still in between, p_tick.c:135-136); E2M1's
# exit; in the intermission three 0x81 presses, each also a fire press there (WI_checkForAccelerate reads the raw byte,
# wi_stuff.c:1480-1486): paused with the tally ended, unpaused into "you are here", paused into the wait, and the load
# of E2M2 clears it (g_game.c:494).
PAUSE_LINES = ['cmd 20 25 0 0 0', STILL, 'cmd 15 25 0 0 0', STILL, 'cmd 60 25 0 0 0', 'idle 8', STILL, 'idle 1', STILL,
               'idle 20', STILL, 'idle 40']


def death_hall():
    p = WAD.Room('death', wall='M5WALLA')
    WAD.hall(p, 'HALL', -64, 512, special=16)
    p.thing(0, 0, WAD.E, WAD.PLAYER)
    return p


ITEMS = {
    'REBORN2': WAD.item('m7rbn', 1, WAD.ITEMS['CHAIN2']['lines'][:-1] + ['idle 200', 'cmd 1 0 0 0 USE', 'idle 40'],
                        'CHAIN2\'s route, then a death on E2M2\'s damaging floor and a use: the reborn reload of E2M2 '
                        '(G_DoReborn, g_game.c:924-931) after an intermission'),
    'FINALE2': WAD.item('m7fin', 7, WAD.ITEMS['CHAIN2']['lines'][:-1] + ['cmd 35 25 0 0 0', 'idle 260'],
                        'E2M7\'s exit, the intermission, E2M8\'s Cyberdemon telefragged: the victory and the E2TEXT finale '
                        'after an intermission'),
    'CHAIN2S': WAD.item('m7sky', 1, WAD.ITEMS['CHAIN2']['lines'], 'CHAIN2\'s demo into a sky room on E2M2 (e2_wad.start_room): '
                        'the sky after a load, registered'),
    'CHAIN2R': WAD.item('m7sky', 1, WAD.ITEMS['CHAIN2']['lines'], 'the same in retail: G_DoLoadLevel\'s sky at the load '
                        '(g_game.c:458-464)', mode='retail'),
    'BOSSE8R': WAD.item('boss', 8, WAD.ITEMS['BOSSE2M8']['lines'],
                        'BOSSE2M8 in retail: the victory, the E2TEXT finale and VICTORY2 (no mode branch, f_finale.c:722-725)',
                        mode='retail'),
    'PAUSE2': WAD.item('m7pse', 1, PAUSE_LINES, 'the pause on an Episode 2 session: in E2M1, in the intermission, cleared by the '
                       'load of E2M2', pauses=[20, 36, 105, 107, 128]),
    'CLAMPM0': WAD.item('epi', 1, ['idle 35'], 'a header map byte 0 played as E2M1 (g_game.c:1407-1408)', header={3: 0}),
    'CLAMPM10': WAD.item('epi', 1, ['idle 35'], 'a header map byte 10 played as E2M9 (g_game.c:1410-1412)', header={3: 10}),
    'CLAMPE0': WAD.item('m7clmp', 1, ['idle 35'], 'a header episode byte 0 played as episode 1, E1M1 (g_game.c:1386-1387)',
                        header={2: 0}),
}


def install():
    """Registers the rooms and items in e2_wad's tables in memory (the module file is not changed); returns a
    function that undoes it."""
    WAD.ROOMS.update(ROOMS); WAD.ITEMS.update(ITEMS)
    def undo():
        for k in ROOMS: WAD.ROOMS.pop(k)
        for k in ITEMS: WAD.ITEMS.pop(k)
    return undo


def lump(name):
    """(the demo lump, its tic count): e2_wad.lump's, then the header bytes and the pause presses (module text)."""
    it = WAD.ITEMS[name]
    data, tics = WAD.lump(name)
    data = bytearray(data)
    for at, value in it.get('header', {}).items(): data[at] = value
    for t in it.get('pauses', []):
        assert data[HEADER + TICCMD * t:HEADER + TICCMD * t + TICCMD] == bytes(TICCMD), (name, t)
        data[HEADER + TICCMD * t + 3] = PAUSE
    return bytes(data), tics


def files():
    out = {f'{g}.wad': W.wad(b'IWAD', W.R.framing() + [x for slot, build in sorted(ROOMS[g].items())
                                                       for x in [(slot, b'')] + WAD.map_lumps(build())] + EXTRA.get(g, []))
           for g in ROOMS}
    undo = install()
    try:
        for name in ITEMS:
            assert len(name) <= 8, name
            out[f'{name}.lmp'] = lump(name)[0]
    finally: undo()
    return out


def inputs_text(fs):
    return f'#schema,{INPUTS_SCHEMA}\n#columns,file,bytes,sha256\n' + ''.join(
        f'{n},{len(b)},{hashlib.sha256(b).hexdigest()}\n' for n, b in sorted(fs.items()))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--out', type=Path, help='write every generated file under DIR')
    a = ap.parse_args()
    fs = files()
    if a.out:
        out = a.out.resolve()
        if out == ROOT or ROOT in out.parents: sys.exit('--out must lie outside the repository')
        out.mkdir(parents=True, exist_ok=True)
        for n, b in fs.items(): (out / n).write_bytes(b)
        print(f'wrote {len(fs)} files under {out}')
        return 0
    text = inputs_text(fs)
    if a.check:
        if not INPUTS.exists() or INPUTS.read_text() != text:
            print(f'{INPUTS.relative_to(ROOT)} differs from the regenerated files'); return 1
        print(f'{len(fs)} generated files match their digests ({len(ITEMS)} items)')
        return 0
    INPUTS.write_text(text)
    print(f'wrote {INPUTS.relative_to(ROOT)} ({len(fs)} files)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
