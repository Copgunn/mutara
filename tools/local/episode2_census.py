#!/usr/bin/env python3
"""Local-only census of one episode of the owner's IWAD (never in CI: it reads the commercial IWAD).

    python3 -I tools/local/episode2_census.py --iwad IWAD [--episode 2] [--against 1] [--admission BINARY] [--json OUT]

Prints counts only: no coordinate, no texture or flat name of a map, no digest, and no lump byte but the 13 header
bytes of each DEMO lump (as the M4b note records DEMO1's). What it prints:

  T rows  every THING type on the episode's maps: its mobjinfo name (parsed from linuxdoom-1.10/info.c), whether
          wire 29 admits it, whether a map of the --against episode places it, on how many maps it stands, and how
          many `P_SpawnMapThing` spawns in single player on the easy, medium and hard bit (p_mobj.c:740-751:
          bit 16 is skipped outside a net game; skills 0 and 1 use bit 1, skill 2 bit 2, skills 3 and 4 bit 4)
  M rows  the same counts per map for the monsters, the weapons and the keys
  L rows  every linedef special, S rows every sector special: lines or sectors per map, admitted or not
  W rows  per map, the lines whose front side carries one of the episode 2 switch textures (the rows of p_switch.c's
          alphSwitchList with episode 2, parsed from the C; registered loads them, retail does not,
          p_switch.c:113-119): those with a special whose case calls P_ChangeSwitchTexture (56 specials, parsed
          from p_switch.c and p_spec.c), those with any special, and all
  P rows  whether lumps and textures an Episode 2 session looks up are present, and how many WIA<e-1>* and
          D_E<e>M* lumps there are (names of id's own constants only)
  D rows  the IWAD's DEMO lumps: length, the 13 header bytes (g_game.c:1590-1601) and the tic count
  A rows  with --admission (crates/doom-sim's example `episode2_admission`, built first): what today's wire 29
          load does with each map on each skill, its first refusal or `loads`

"Admitted" is the wire 29 rule set as read from the Rust source on 2026-11-29 (ADMITTED_* below, each with the
file it was read from); it is a reading, and the A rows are the run. The self-check: every type and special that a
map of the --against episode (1) spawns must be in the admitted sets, because those maps load today; the tool exits 1
if one is not.
"""
import argparse, collections, json, re, struct, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# crates/doom-sim/src/episode1.rs (EPISODE1_MONSTERS, EPISODE1_PICKUPS, EPISODE1_BARREL, EPISODE1_EXTRA_STATICS,
# LANDING, BARON), crates/doom-sim/src/e1m1_rules.rs (the seven decorations and the starts)
ADMITTED_THINGS = frozenset(
    [3004, 9, 65, 3001, 3002, 58, 3003]                                         # monsters; 65 is admitted and not placed
    + [2007, 2048, 2008, 2049, 2011, 2012, 2001, 2002, 2018, 2019, 2014, 2015]  # wire 22 pickups
    + [5, 6, 13, 2013, 2024, 2025, 2026, 2045, 8, 2010, 2046, 2005, 2003]       # wire 23 pickups
    + [2035, 34, 46, 14]                                                        # barrel, two statics, the landing
    + [10, 12, 15, 24, 35, 48, 2028]                                            # E1M1's seven decorations
    + [1, 2, 3, 4, 11])                                                         # the starts
# crates/doom-sim/src/mover_rules.rs:482-535 (the `match line.special` of validate_episode1; anything else is
# `PursuitError::Specials` at line 534); 52 is wire 26's, 97 wire 24's
ADMITTED_LINES = frozenset([0, 1, 2, 5, 7, 8, 9, 11, 16, 18, 20, 22, 23, 26, 27, 28, 31, 32, 33, 34, 35, 36, 38, 46, 48, 51,
                            52, 62, 63, 70, 76, 82, 86, 88, 90, 91, 97, 98, 103, 109, 124])
# crates/doom-sim/src/demon_expanded_map.rs:335-344 against sector_thinkers.rs:39
ADMITTED_SECTORS = frozenset([0, 1, 2, 3, 4, 5, 7, 8, 9, 11, 12, 13, 16, 17])
SKILL_BITS = (('easy', 1), ('medium', 2), ('hard', 4))
SHOWN_PER_MAP = (3004, 9, 3001, 3002, 58, 3003, 3005, 3006, 16, 2001, 2002, 2003, 2004, 2005, 2006,
                 5, 6, 13, 38, 39, 40)


def episode2_switches():
    """Both names of every alphSwitchList row whose episode is 2 (p_switch.c:72-81)."""
    text = (ROOT / 'linuxdoom-1.10/p_switch.c').read_text(errors='replace')
    rows = re.findall(r'\{"(SW1\w+)",\s*"(SW2\w+)",\s*2\}', text)
    if len(rows) != 10: sys.exit(f'expected ten episode 2 switch rows in p_switch.c, found {len(rows)}')
    return frozenset(n for row in rows for n in row)


def switch_specials():
    """The line specials whose case calls P_ChangeSwitchTexture: the switches and buttons of P_UseSpecialLine
    (p_switch.c) and the gun lines of P_ShootSpecialLine (p_spec.c). For each `break;`-ended block that makes the
    call, the last unbroken run of `case N:` lines."""
    found = set()
    for name in ('p_switch.c', 'p_spec.c'):
        text = (ROOT / 'linuxdoom-1.10' / name).read_text(errors='replace')
        for block in re.split(r'\bbreak;', text):
            if 'P_ChangeSwitchTexture' not in block.split('case')[-1]: continue
            run, last = False, []
            for line in block.splitlines():
                label = re.match(r'\s*case\s+(\d+):', line)
                if label:
                    if not run: last = []
                    run = True
                    last.append(int(label.group(1)))
                elif line.strip() and not line.strip().startswith('//'):
                    run = False
            found.update(last)
    if len(found) != 56: sys.exit(f'expected 56 specials that change a switch texture, found {len(found)}')
    return frozenset(found)


EPISODE2_SWITCHES = episode2_switches()
SWITCH_SPECIALS = switch_specials()


def mobj_names():
    """doomednum -> MT_ name, from the `{ // MT_X` and `N, // doomednum` line pairs of info.c."""
    text = (ROOT / 'linuxdoom-1.10/info.c').read_text(errors='replace')
    names = {int(n): mt for mt, n in re.findall(r'\{\s*// (MT_\w+)\s*\n\s*(-?\d+),\s*// doomednum', text)}
    names.pop(-1, None)
    names.update({1: 'player 1 start', 2: 'player 2 start', 3: 'player 3 start', 4: 'player 4 start',
                  11: 'deathmatch start'})
    return names


class Wad:
    def __init__(self, path):
        self.data = Path(path).read_bytes()
        if self.data[:4] != b'IWAD': sys.exit('not an IWAD')
        count, at = struct.unpack_from('<ii', self.data, 4)
        self.lumps = [(self.data[at + 16 * i + 8:at + 16 * i + 16].rstrip(b'\0').decode('ascii'),)
                      + struct.unpack_from('<ii', self.data, at + 16 * i) for i in range(count)]
        self.names = [l[0] for l in self.lumps]
        self.switch_lines = []                  # per map read, in order: (switch special, any special, in all)

    def switch_count(self, lines, sides):
        """Lines whose front side has an episode 2 switch texture: (those with a special, all)."""
        special = switch = total = 0
        for j in range(0, len(lines), 14):
            kind, front = struct.unpack_from('<h', lines, j + 6)[0], struct.unpack_from('<H', lines, j + 10)[0]
            if front * 30 + 30 > len(sides): continue
            names = {sides[front * 30 + k:front * 30 + k + 8].rstrip(b'\0').decode('ascii', 'replace').upper()
                     for k in (4, 12, 20)}
            if names & EPISODE2_SWITCHES:
                total += 1
                special += kind != 0
                switch += kind in SWITCH_SPECIALS
        return switch, special, total

    def textures(self):
        """The names in TEXTURE1 and TEXTURE2."""
        found = set()
        for lump in ('TEXTURE1', 'TEXTURE2'):
            if lump not in self.names: continue
            d = self.lump(self.names.index(lump))
            for k in range(struct.unpack_from('<i', d, 0)[0]):
                at = struct.unpack_from('<i', d, 4 + 4 * k)[0]
                found.add(d[at:at + 8].rstrip(b'\0').decode('ascii', 'replace').upper())
        return found

    def lump(self, index):
        _, at, size = self.lumps[index]
        return self.data[at:at + size]

    def map(self, episode, number):
        """(things as (type, options), line specials, sector specials) of ExMy, or None."""
        name = f'E{episode}M{number}'
        if name not in self.names: return None
        i = self.names.index(name)
        if self.names[i + 1:i + 9] != ['THINGS', 'LINEDEFS', 'SIDEDEFS', 'VERTEXES', 'SEGS', 'SSECTORS', 'NODES',
                                       'SECTORS']: sys.exit(f'{name}: unexpected lump order')
        things, lines, sectors, sides = self.lump(i + 1), self.lump(i + 2), self.lump(i + 8), self.lump(i + 3)
        self.switch_lines.append(self.switch_count(lines, sides))
        return ([struct.unpack_from('<hH', things, j + 6) for j in range(0, len(things), 10)],
                [struct.unpack_from('<h', lines, j + 6)[0] for j in range(0, len(lines), 14)],
                [struct.unpack_from('<h', sectors, j + 22)[0] for j in range(0, len(sectors), 26)])


def census(wad, episode):
    maps = [wad.map(episode, m) for m in range(1, 10)]
    if None in maps: sys.exit(f'episode {episode} is not complete in this IWAD')
    things = collections.defaultdict(lambda: [[0, 0, 0, 0] for _ in range(9)])   # type -> per map [placed, e, m, h]
    lines = collections.defaultdict(lambda: [0] * 9)
    sectors = collections.defaultdict(lambda: [0] * 9)
    for m, (th, li, se) in enumerate(maps):
        for kind, options in th:
            row = things[kind][m]
            row[0] += 1
            if options & 16: continue
            for k, (_, bit) in enumerate(SKILL_BITS):
                row[k + 1] += bool(options & bit)
        for s in li: lines[s][m] += 1
        for s in se: sectors[s][m] += 1
    return things, lines, sectors


def mark(flag):
    return 'yes' if flag else 'NO'


def main():
    p = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    p.add_argument('--iwad', required=True)
    p.add_argument('--episode', type=int, default=2)
    p.add_argument('--against', type=int, default=1)
    p.add_argument('--admission', help='the built example episode2_admission')
    p.add_argument('--json')
    a = p.parse_args()
    wad, names = Wad(a.iwad), mobj_names()
    things, lines, sectors = census(wad, a.episode)
    switch_lines = list(wad.switch_lines)
    base_things, base_lines, base_sectors = census(wad, a.against)
    bad = [f'thing {t}' for t, rows in base_things.items() if t not in ADMITTED_THINGS and any(sum(r[1:]) for r in rows)]
    bad += [f'line special {s}' for s in base_lines if s not in ADMITTED_LINES]
    bad += [f'sector special {s}' for s in base_sectors if s not in ADMITTED_SECTORS]
    out = dict(episode=a.episode, things={}, lines={}, sectors={}, demos={}, admission=[])
    print(f'# episode {a.episode}; "also E{a.against}" = a map of episode {a.against} places it')
    print('T,type,name,admitted,also E%d,maps,placed,easy,medium,hard' % a.against)
    for t in sorted(things):
        rows = things[t]
        total = [sum(r[k] for r in rows) for k in range(4)]
        out['things'][t] = dict(name=names.get(t, '?'), admitted=t in ADMITTED_THINGS, base=t in base_things,
                                per_map=rows)
        print(f'T,{t},{names.get(t, "?")},{mark(t in ADMITTED_THINGS)},{mark(t in base_things)},'
              f'{sum(1 for r in rows if r[0])},{total[0]},{total[1]},{total[2]},{total[3]}')
    print('M,type,name,skill bit,' + ','.join(f'M{m}' for m in range(1, 10)))
    for t in SHOWN_PER_MAP:
        if t not in things: continue
        for k, (label, _) in enumerate(SKILL_BITS):
            print(f'M,{t},{names.get(t, "?")},{label},' + ','.join(str(r[k + 1]) for r in things[t]))
    for tag, table, admitted, base, key in (('L', lines, ADMITTED_LINES, base_lines, 'lines'),
                                            ('S', sectors, ADMITTED_SECTORS, base_sectors, 'sectors')):
        print(f'{tag},special,admitted,also E{a.against},total,' + ','.join(f'M{m}' for m in range(1, 10)))
        for s in sorted(table):
            out[key][s] = dict(admitted=s in admitted, base=s in base, per_map=table[s])
            print(f'{tag},{s},{mark(s in admitted)},{mark(s in base)},{sum(table[s])},'
                  + ','.join(map(str, table[s])))
    print('W,lines with an episode 2 switch texture on the front side,total,' + ','.join(f'M{m}' for m in range(1, 10)))
    for k, label in enumerate(('with a special that changes the switch picture', 'with any special', 'in all')):
        print(f'W,{label},{sum(r[k] for r in switch_lines)},' + ','.join(str(r[k]) for r in switch_lines))
    out['switch_lines'] = switch_lines
    textures = wad.textures()
    print('P,name,kind,present or count')
    for name in ('HELP2', 'CREDIT', f'VICTORY{a.episode}', f'WIMAP{a.episode - 1}', 'ENDPIC'):
        print(f'P,{name},lump,{mark(name in wad.names)}')
    for prefix in (f'WIA{a.episode - 1}', f'D_E{a.episode}M'):
        print(f'P,{prefix}*,lumps,{sum(n.startswith(prefix) for n in wad.names)}')
    for name in ('SKY1', 'SKY2', 'SKY3', 'SKY4'):
        print(f'P,{name},texture,{mark(name in textures)}')
    print('D,lump,bytes,header,tics,episode,map,skill')
    for i, name in enumerate(wad.names):
        if not re.fullmatch(r'DEMO\d', name): continue
        d = wad.lump(i)
        body = len(d) - 13 - 1
        tics = body // 4 if body % 4 == 0 and d[-1] == 0x80 else None
        out['demos'][name] = dict(bytes=len(d), header=list(d[:13]), tics=tics)
        print(f'D,{name},{len(d)},{" ".join(map(str, d[:13]))},{tics},{d[2]},{d[3]},{d[1]}')
    if a.admission:
        run = subprocess.run([a.admission, '--wad', a.iwad, '--episode', str(a.episode)], capture_output=True, text=True)
        if run.returncode: sys.exit(f'{a.admission} failed: {run.stderr[-400:]}')
        sys.stdout.write(run.stdout)
        out['admission'] = [l.split(',', 4)[1:] for l in run.stdout.splitlines() if l.startswith('A,')]
    if a.json: Path(a.json).write_text(json.dumps(out, indent=1, sort_keys=True))
    if bad:
        print('self-check FAILED, episode %d spawns what the admitted sets lack: %s' % (a.against, ', '.join(bad)))
        return 1
    print(f'self-check passed: every type and special episode {a.against} spawns is in the admitted sets')
    return 0


if __name__ == '__main__':
    sys.exit(main())
