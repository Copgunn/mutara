"""What the G_Ticker that read a demo's end marker left behind, observed in the genuine Episode 2 runner: after its
reborn or game action has run and G_CheckDemoStatus has quit (g_game.c:611-667, 1657-1661), one X row at the end of the
E2 stream with the marker's tic, `paused` (cleared by G_DoLoadLevel, g_game.c:494), `mus_paused` (s_sound.c:121, by
S_Start, 214), the console player's `didsecret` (G_PlayerReborn's memset, g_game.c:815) and `secretexit` (written only
by an exit, g_game.c:1000-1018).

install() replaces, in memory, the driver text wire30_goldens.py makes and the sources e2_build.py compiles; no file
changes and the other tools' builds are not affected. `mus_paused` is static to s_sound.c, so the genuine text gets one
function after its end that only returns it; no genuine statement is changed.
"""
import e2_build as B            # (read-only: sources, replaced in memory)
import m6a_state as ST          # (read-only: patched)
import wire30_goldens as W30G   # (read-only: driver_text, replaced in memory)

ACCESSOR = '\nint demo_end_mus_paused (void) { return mus_paused; }\n'
INCLUDE = '#include "e2_session.c"                  /* Episode 2: the episode, the sky and the music observed */\n'
QUIT = '        if (stub_quit_flag) break;\n'
ROW = r'''
/* The marker's G_Ticker has quit (the stub I_Quit's longjmp): what its reborn or game action left. */
int demo_end_mus_paused (void);
static void demo_end_row (int tic)
{
    if (e2_out) fprintf (e2_out, "#columns,X,tic,paused,mus_paused,didsecret,secretexit\nX,%d,%d,%d,%d,%d\n", tic, (int)paused,
                         demo_end_mus_paused (), (int)players[consoleplayer].didsecret, (int)secretexit);
}
'''


def install():
    """The X row in every later build of wire31_carry.build and episode_genuine.build (module text); once a process."""
    driver, sources = W30G.driver_text, B.sources
    if getattr(driver, 'demo_end', False): return
    W30G.driver_text = lambda: ST.patched(driver(), [(INCLUDE, INCLUDE + ROW),
                                                     (QUIT, '        if (stub_quit_flag) { demo_end_row (tic); break; }\n')])
    W30G.driver_text.demo_end = True
    B.sources = lambda name: (lambda s: {**s, 's_sound.c': s['s_sound.c'] + ACCESSOR})(sources(name))
