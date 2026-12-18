#!/usr/bin/env python3
"""Local-only: m7a_play_check.py with the Rust side on the episode session that plays a bite on a shadowed player body
(Configuration::EpisodeSessionBiteOnShadowedBody, wire 33, the session doom-play runs on Episode 2).

tools/local/m7a_play_check.py is imported read-only and run as it is: the genuine Episode 2 runner, its DSIM48 encoder
and goldens, the options (--wad, --synthetic, --recording, --record, --work, --selftest, --cc), the work folder and its
marker file .m7a_play_check, the PLAYCHECK lines and the verdict are all its own. One in-memory replacement, which must
occur exactly once in its cargo command TEST: the test target m7a_session becomes wire33_session
(crates/doom-game/tests/wire33_session.rs, the m7a_session harness written again by crates/doom-game/build.rs over the
new session, comparing each DSIM49 capture with wire 32's profile and context.schema put back against the DSIM48
goldens). wire29_genuine is imported first, as m7a_play_check.py imports it first when it runs alone. So the play
check and the scripted recorder (--record) run on the new session:

    M7A_PLAY_CHECK=OUT cargo test --release -p doom-game --test wire33_session -- --ignored --exact \\
        play_check_recordings_equal_the_genuine_engine --nocapture

    wire33_play_check.py (--wad IWAD [--wad PWAD ..] | --synthetic) (--recording FILE .. | --record MAP,SKILL,TICS,MODE)
                         --work DIR [--selftest] [--cc CC]
"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import wire29_genuine  # noqa: E402,F401  first repository module, as m7a_play_check.py imports it
import m7a_play_check as PC  # noqa: E402  (read-only; its module text runs unchanged)

if PC.TEST.count('m7a_session') != 1:    # checked even under python -O, which drops asserts
    raise SystemExit('m7a_play_check.TEST changed: the test target m7a_session does not occur exactly once')
PC.TEST = ['wire33_session' if x == 'm7a_session' else x for x in PC.TEST]

if __name__ == '__main__':
    print('Rust side:', ' '.join(PC.TEST))
    sys.exit(PC.main())
