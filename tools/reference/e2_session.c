/* ---------------- Episode 2 phase 1: the episode, the sky and the music, observed ----------------
 * tools/reference/e2_build.py includes this file into the Episode 2 driver, which is the generated M6b
 * driver text (m6b_build.driver_text) with the exact-once patches of e2_build.PATCHES. The genuine files
 * are compiled unchanged; nothing here changes the game. New here:
 *   - the E2 stream (--e2-out FILE, DOOM-E2-RUNNER-v1): an E row whenever the game state, gameepisode,
 *     gamemap, skytexture (r_sky.c:48, set by G_InitNew g_game.c:1464-1479 and, in the Doom II branch,
 *     by G_DoLoadLevel g_game.c:458-468) or skyflatnum (r_sky.c:47, g_game.c:454) differs from the last
 *     row, with the sky texture's name (textures[], r_data.c:142); an MU row per I_RegisterSong call
 *     (i_sound.c:875-881, called by S_ChangeMusic s_sound.c:680) with the name of the lump whose cached
 *     data it was given (lumpcache, w_wad.c:64): the music the original looks up, observed through
 *     -Wl,--wrap; a Z row of totals. */
static FILE* e2_out;
static int e2_last[5] = { -1, -1, -1, -1, -1 }, e2_rows, e2_songs;
extern void** lumpcache;
extern texture_t** textures;
extern int numtextures;
extern int skytexture, skyflatnum;                 /* r_sky.c:47-48 */

static const char* E2_COLUMNS =
 "#schema,DOOM-E2-RUNNER-v1\n"
 "#columns,E,tic,gamestate,gameepisode,gamemap,skytexture,skyname,skyflatnum\n"
 "#columns,MU,tic,lump\n"
 "#columns,Z,totals\n";

static int e2_option (int argc, char** argv, int* i)
{
    if (*i + 1 >= argc || strcmp (argv[*i], "--e2-out")) return 0;
    if (!(e2_out = fopen (argv[++*i], "w"))) { perror (argv[*i]); exit (4); }
    fputs (E2_COLUMNS, e2_out);
    return 1;
}

int __real_I_RegisterSong (void* data);
int __wrap_I_RegisterSong (void* data)
{
    int i;
    char name[9] = "?";
    for (i = 0; i < numlumps; i++)
        if (lumpcache[i] == data) { memcpy (name, lumpinfo[i].name, 8); name[8] = 0; break; }
    e2_songs++;
    if (e2_out) { fprintf (e2_out, "MU,%d,%s\n", snd_tic, name); fflush (e2_out); }
    return __real_I_RegisterSong (data);
}

/* After the tic's display: the E row when anything it holds changed. */
static void e2_tic_end (int tic)
{
    int now[5], k, changed = 0;
    char sky[9] = "-";
    now[0] = (int)gamestate; now[1] = gameepisode; now[2] = gamemap; now[3] = skytexture; now[4] = skyflatnum;
    for (k = 0; k < 5; k++) if (now[k] != e2_last[k]) changed = 1;
    if (!changed) return;
    memcpy (e2_last, now, sizeof now);
    if (skytexture >= 0 && skytexture < numtextures && textures) { memcpy (sky, textures[skytexture]->name, 8); sky[8] = 0; }
    e2_rows++;
    if (e2_out) {
        fprintf (e2_out, "E,%d,%d,%d,%d,%d,%s,%d\n", tic, now[0], now[1], now[2], now[3], sky, now[4]);
        fflush (e2_out);
    }
}

static void e2_finish (void)
{
    printf ("e2: rows %d songs %d episode %d map %d sky %d\n", e2_rows, e2_songs, gameepisode, gamemap, skytexture);
    if (!e2_out) return;
    fprintf (e2_out, "Z,rows,%d,songs,%d\n", e2_rows, e2_songs);
    fclose (e2_out);
}
