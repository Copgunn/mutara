#!/usr/bin/env python3
"""Independent DSIM46 projection (profile `episode2v1`): wire 30's canonical schema from the genuine engine's dumps.

DSIM46 is the canonical schema of wire 30 (`PlayerMonstersEpisode2V1`: wire 29 plus the Episode 2 line specials and
movers, docs/M7A_REFERENCE_INVESTIGATION.md sections 4, 6.3 and 9, rulings K2, K6, K8). It is the DSIM45 layout of
level_snapshot_wire29.py (imported read-only, never edited) with these differences and nothing else:

- the version word is 46, `profile` is 30 and `context.schema` is `PLAYER-MONSTERS-EPISODE2-1-v1` (same length);
- sector-thinker records (`sector_thinker.{slot}.*`, after `.occupied`), written from the dump's thinker rows:
  - door (kind 5): DSIM39's fields; `type` may also be 2 (`close`, vldoor_e p_spec.h:328-339);
  - plat (kind 6): DSIM39's `status`, `count`, `low`, `high`, `type`, then `oldstatus` (u8), `tag` (i16) and
    `active_slot` (u8: the index i with activeplats[i] == the plat, p_plats.c:288-299). `status` may be 3
    (`in_stasis`, p_spec.h:262-268), which is exactly a NULL thinker function (EV_StopPlat, P_ActivateInStasis,
    p_plats.c:258-286: the dump's `running` must be its negation); `type` 0..3 (perpetualRaise, downWaitUpStay,
    raiseAndChange, raiseToNearestAndChange, p_spec.h:272-279). `speed`, `wait` and `crush` (false, p_plats.c:180)
    follow from the type and are checked, not written. `low` is never written for types 2 and 3 (p_plats.c:185-205)
    and `count`/`oldstatus` before their first write (T_PlatRaise, P_StopPlat): the driver's ZeroFill gives 0;
  - floor (kind 7): DSIM39's `type`, `floordestheight`, `direction`, `speed`, then `crush` (u8; true for
    raiseFloorCrush alone, p_floor.c:287, 317-318), then `texture` (normalized flat name) and `newspecial` (i16)
    exactly for lowerAndChange (6, p_floor.c:403-438: `texture` always written, `newspecial` only with a model sector)
    and donutRaise (11);
  - ceiling (kind 9, new): `sector` (u16), `type` (u8, ceiling_e p_spec.h:480-488), `bottomheight`, `topheight`,
    `speed` (i32), `crush` (u8), `direction` (i32), `tag` (i16), `olddirection` (i32), `stasis` (u8: a NULL thinker
    function, EV_CeilingCrushStop p_ceilng.c:314-335, the dump's `running` negated; direction 0 exactly then) and
    `active_slot` (u8: the index i with activeceilings[i] == the ceiling, p_ceilng.c:251-263, or 255 when the ceiling
    found no free slot; P_AddActiveCeiling drops it silently, Q-p_ceilng-251);
  - a removed mover (kind 8) keeps its sector only, ceilings included (the R row's fn 4);
- `actors.game_mode` (u8), right after `actors.parameters`: the run's `gamemode` (GameMode_t, doomdef.h:38-47:
  registered 1, retail 3; the runner's --game-mode, echoed in its session stream's #config line), which picks the
  switch list P_InitSwitchList builds (p_switch.c:113-119: Episode 2's switch textures in registered only; retail
  falls through to the shareware list, ruling R3). Wire 30 admits registered and retail alone;
- `map.texture_heights`, after the last `map.*` field: per texture in R_InitTextures order (TEXTURE1 then TEXTURE2,
  r_data.c:452-530, the last lump of each name in W_AddFile order), its 8-byte name as stored and its height (i16, the
  maptexture_t `height`; textureheight[] is it << FRACBITS), the table raiseToTexture reads (p_floor.c:372-400).

The active slots come from the wire 30 runner's observer stream (tools/reference/wire30_goldens.py, `AC` and `AP`
rows per dump), never from a rule: each plat must hold exactly one slot, each ceiling at most one, and every listed
slot must name a plat or ceiling of the dump. The base chain refuses thinker kinds outside its MOVERS table; for the
duration of a step the module tables `level_snapshot.MOVERS` and `REMOVED_FN` are extended with the ceiling (CE, R-row
fn 4) in memory and put back after (the module file is not changed). A ceiling created and removed within one tic
stays refused by the chain (none of wire 30's ceiling types is ever removed).

The demo of an Episode 2 item names episode 2 (header byte 2); the projection reads the map slot E2M<map> and needs no
episode, which DSIM46 does not hold (the simulation has a map number only). Library only: `Projector`, `VERSION`,
`texture_heights`, `GAME_MODES`.
"""
import struct, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path: sys.path.insert(0, str(HERE))
import level_snapshot as L           # noqa: E402
import level_snapshot_wire29 as W29  # noqa: E402  the DSIM45 projection (read-only)

n = L.n
VERSION = 46
POLICY = 30
CONTEXT = b'PLAYER-MONSTERS-EPISODE2-1-v1'
EPISODE2V1 = L.Profile('episode2v1', VERSION, POLICY, CONTEXT, W29.EPISODE1V7.max_slots, W29.EPISODE1V7.messages, True)
assert len(CONTEXT) == len(W29.CONTEXT)
FRAC = 65536
DOOR_TYPES = {0: 2 * FRAC, 1: 2 * FRAC, 2: 2 * FRAC, 3: 2 * FRAC, 6: 8 * FRAC}   # p_doors.c:291-337, 465, 492
# plattype_e: (speed, wait) of EV_DoPlat (p_plats.c:183-249)
PLAT_TYPES = {0: (FRAC, 105), 1: (4 * FRAC, 105), 2: (FRAC // 2, 0), 3: (FRAC // 2, 0)}
FLOOR_TYPES = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11}       # floor_e p_spec.h:537-570 met by wire 30's starters
CHANGE_FLOORS = (6, 11)                               # lowerAndChange, donutRaise
RAISE_FLOOR_CRUSH = 9
# ceiling_e (p_spec.h:480-488) of 73 and 77 (p_spec.c:740-745, 773-776); their speeds: CEILSPEED, CEILSPEED*2,
# CEILSPEED/8 after a crushed step (p_ceilng.c:150-156), and the 1 and -1 a DR use writes through vldoor_t
# `direction` (p_doors.c:416-436, Q-p_doors-416)
CEILING_TYPES = (3, 4)
CEILING_SPEEDS = (FRAC, 2 * FRAC, FRAC // 8, 1, -1)
NO_SLOT = 255
GAME_MODES = {'registered': 1, 'retail': 3}          # GameMode_t (doomdef.h:38-47) of the modes wire 30 admits
GAME_MODE = 'actors.game_mode'


def texture_heights(wads):
    """map.texture_heights from the WAD files in W_AddFile order: TEXTURE1 then TEXTURE2 (the last lump of each name),
    per texture its stored 8-byte name and its height (maptexture_t: name[8], masked, width, height, r_data.c)."""
    last = {}
    for w in wads:
        data = Path(w).read_bytes()
        count, offset = struct.unpack_from('<ii', data, 4)
        for k in range(count):
            pos, size, name = struct.unpack_from('<ii8s', data, offset + 16 * k)
            name = name.split(b'\0')[0].upper()
            if name in (b'TEXTURE1', b'TEXTURE2'): last[name] = data[pos:pos + size]
    if b'TEXTURE1' not in last: raise L.ProjectionError('DumpDeficiency', 0, 'no TEXTURE1 lump')
    out = b''
    for name in (b'TEXTURE1', b'TEXTURE2'):
        lump = last.get(name)
        if lump is None: continue
        count = struct.unpack_from('<i', lump, 0)[0]
        for k in range(count):
            at = struct.unpack_from('<i', lump, 4 + 4 * k)[0]
            out += lump[at:at + 8] + struct.pack('<h', struct.unpack_from('<h', lump, at + 14)[0])
    return out


class Projector(W29.Projector):
    """The DSIM45 projector with the DSIM46 profile, the wire 30 mover records and the texture table."""
    def __init__(self, mapdata, skill, map_number, sounds, start, respawn, fast, textures, slots, mode):
        super().__init__(mapdata, skill, map_number, sounds, start, respawn, fast)
        if mode not in GAME_MODES: raise L.ProjectionError('Unadmitted', 0, f'game mode {mode!r}')
        self.profile = EPISODE2V1
        self.textures, self.slots, self.records, self.mode = textures, slots, {}, GAME_MODES[mode]

    def step(self, dump, following=None):
        saved = L.MOVERS, L.REMOVED_FN
        L.MOVERS, L.REMOVED_FN = dict(saved[0], CE=9), {**saved[1], 4: 'CE'}
        self.records, self.dump = {}, dump
        try: fields, report = super().step(dump, following)
        finally: L.MOVERS, L.REMOVED_FN = saved
        out = []
        slot_of = {self.sthinkers.handles[k][0]: k for k in self.records}
        for path, value in fields:
            parts = path.split('.')
            if parts[0] == 'sector_thinker' and int(parts[1]) in slot_of and parts[2] not in ('generation', 'occupied'):
                if parts[2] == 'kind':
                    out += [(f'sector_thinker.{parts[1]}.{name}', v) for name, v in self.records[slot_of[int(parts[1])]]]
                continue
            out.append((path, value))
        k = 1 + max(i for i, (p, _) in enumerate(out) if p.startswith('map.'))
        out.insert(k, ('map.texture_heights', self.textures))
        k = [p for p, _ in out].index(W29.PARAMETERS) + 1
        out.insert(k, (GAME_MODE, n('B', self.mode)))
        return out, report

    def _active(self, tic, kind, e):
        """The active slot of a plat (AP) or ceiling (AC) entry from the observer stream of this dump."""
        listed = self.slots.get(self.dump.h['tic'])
        if listed is None: raise L.ProjectionError('DumpDeficiency', tic, 'no observer rows for this dump')
        index = next(i for i, x in enumerate(self.entries) if x is e)
        mine = [s for s, i in listed[kind].items() if i == index]
        kinds = {'AC': 'CE', 'AP': 'PL'}
        if any(i < 0 or i >= len(self.entries) or self.entries[i].kind != kinds[kind] for i in listed[kind].values()):
            raise L.ProjectionError('DumpDeficiency', tic, f'an {kind} slot names no live {kinds[kind]} thinker')
        if len(mine) > 1 or (kind == 'AP' and not mine):
            raise L.ProjectionError('DumpDeficiency', tic, f'a {kinds[kind]} thinker holds {len(mine)} active slots')
        return mine[0] if mine else NO_SLOT

    def _episode1_mover(self, tic, e):
        """The DSIM46 record of a mover (module text), kept for step; the base chain is given a removed record of the
        same sector (encodable by its frozen encoder, then replaced)."""
        r = e.row
        if e.kind == 'removed': return dict(kind=8, key=e.key)
        sector = [('kind', None), ('sector', n('H', r['sector']))]
        if e.kind == 'DR':
            e.waited = e.waited or r['direction'] == 0
            top = self._zero(tic, e, 'door topcountdown before the first wait', r['topcountdown'], not e.waited)
            if DOOR_TYPES.get(r['type']) != r['speed'] or r['topwait'] != 150 or r['direction'] not in (-1, 0, 1):
                raise L.ProjectionError('Unadmitted', tic, f'door type {r["type"]} outside the DSIM46 domain')
            rec = [('kind', n('B', 5)), sector[1], ('type', n('B', r['type'])), ('direction', n('i', r['direction'])),
                   ('topheight', n('i', r['topheight'])), ('topcountdown', n('i', top))]
        elif e.kind == 'PL':
            if PLAT_TYPES.get(r['type']) != (r['speed'], r['wait']) or r['crush'] != 0 or r['status'] not in (0, 1, 2, 3) \
                    or r['oldstatus'] not in (0, 1, 2) or r['running'] != (r['status'] != 3) \
                    or r['tag'] != self.prev.sectors[r['sector']]['tag']:
                raise L.ProjectionError('Unadmitted', tic, f'plat type {r["type"]} outside the DSIM46 domain')
            if r['type'] in (2, 3): self._zero(tic, e, 'raise-and-change plat low', r['low'], True)
            elif r['low'] > r['high']: raise L.ProjectionError('Unadmitted', tic, 'a plat with low above high')
            rec = [('kind', n('B', 6)), sector[1], ('status', n('B', r['status'])), ('count', n('i', r['count'])),
                   ('low', n('i', r['low'])), ('high', n('i', r['high'])), ('type', n('B', r['type'])),
                   ('oldstatus', n('B', r['oldstatus'])), ('tag', n('h', r['tag'])),
                   ('active_slot', n('B', self._active(tic, 'AP', e)))]
        elif e.kind == 'FL':
            if r['type'] not in FLOOR_TYPES or r['direction'] not in (-1, 1) or r['speed'] <= 0 \
                    or r['crush'] != (r['type'] == RAISE_FLOOR_CRUSH):
                raise L.ProjectionError('Unadmitted', tic, f'floor type {r["type"]} outside the DSIM46 domain')
            rec = [('kind', n('B', 7)), sector[1], ('type', n('B', r['type'])),
                   ('floordestheight', n('i', r['floordestheight'])), ('direction', n('i', r['direction'])),
                   ('speed', n('i', r['speed'])), ('crush', n('B', r['crush']))]
            if r['type'] in CHANGE_FLOORS:
                name = self.map.flat_name(r['texture'])
                if name is None: raise L.ProjectionError('Unadmitted', tic, f'floor texture {r["texture"]} names no flat')
                rec += [('texture', name), ('newspecial', n('h', r['newspecial']))]
            else:
                self._zero(tic, e, 'floor newspecial', r['newspecial'], True)
                self._zero(tic, e, 'floor texture', r['texture'], True)
        elif e.kind == 'CE':
            if r['type'] not in CEILING_TYPES or r['crush'] != 1 or r['speed'] not in CEILING_SPEEDS \
                    or r['direction'] not in (-1, 0, 1) or r['running'] != (r['direction'] != 0) \
                    or r['tag'] != self.prev.sectors[r['sector']]['tag']:
                raise L.ProjectionError('Unadmitted', tic, f'ceiling type {r["type"]} outside the DSIM46 domain')
            rec = [('kind', n('B', 9)), sector[1], ('type', n('B', r['type'])), ('bottomheight', n('i', r['bottomheight'])),
                   ('topheight', n('i', r['topheight'])), ('speed', n('i', r['speed'])), ('crush', n('B', r['crush'])),
                   ('direction', n('i', r['direction'])), ('tag', n('h', r['tag'])),
                   ('olddirection', n('i', r['olddirection'])), ('stasis', n('B', 1 - r['running'])),
                   ('active_slot', n('B', self._active(tic, 'AC', e)))]
        else:
            raise L.ProjectionError('Unadmitted', tic, f'a {e.kind} mover')
        self.records[e.key] = rec
        return dict(kind=8, key=e.key)
