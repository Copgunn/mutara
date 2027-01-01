# Setting up a machine

How to take a machine from a fresh install to a passing test run, and then to the heavier proof.
Back to the [documentation index](README.md). This page owns what to install and in what order;
the build, test and reproduction commands belong to [TESTING](TESTING.md), and this page links to them.

**What was checked, and where.** The commands below were run on 2026-12-30 at master `2fed36e8`, in a
fresh clone on one machine: a Windows 11 laptop with WSL 2 and Ubuntu 26.04, set up on 2026-12-29.
Install steps were not repeated there; each is marked "as run on 2026-12-29" with what was seen
installed. **Nobody has walked through a setup on native Linux, macOS or native Windows.** CI builds
and tests on Linux, Windows and macOS; this page says no more about them than that. Every time given
is a single measurement, not a benchmark, and all but one were taken on that machine (24 logical
processors, about 16 GB of memory given to WSL).

## 1. The minimal path: build it and pass the tests

This path needs no game files.

1. **Windows only: install WSL.** In PowerShell opened as administrator, `wsl --install`; restart if
   asked, then create the Ubuntu user ([Microsoft's guide](https://learn.microsoft.com/windows/wsl/install);
   as run on 2026-12-29, not re-verified). Everything below is typed in the Ubuntu terminal.
2. **Install the system packages** (as run on 2026-12-29; all seen installed, with GCC 15.2.0, Git
   2.53.0 and Python 3.14.4):

   ```sh
   sudo apt install -y build-essential git curl pkg-config python3 unzip
   ```

   If `apt` cannot find a package, run `sudo apt update` first (not checked here; a fresh image was
   not at hand). The build needs a C compiler, and the tools under `tools/` are Python. Whether the
   build passes without `pkg-config` or `unzip` was not tested.
3. **Install Rust** with [rustup](https://rustup.rs/), taking its defaults, then load its path into
   this terminal or open a new one (as run on 2026-12-29, not re-verified; rustup 1.29.4, Rust
   1.101.0 and `~/.cargo/env` seen). The project supports Rust 1.85.0 and later.

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   . "$HOME/.cargo/env"
   ```

4. **Clone into the Linux filesystem**, for example under `~/src`, not under `/mnt/c`: the owner's
   clone lives there, and the project's timings are only taken from the Linux disk. Allow disk space:
   the clone used for this page was 16 GB after sections 1 and 3, nearly all of it build output.

   ```sh
   mkdir -p ~/src && cd ~/src
   git clone https://github.com/Copgunn/mutara
   cd mutara
   ```

5. **Build and test:**

   ```sh
   cargo build --workspace --locked
   cargo test --workspace --locked
   ```

   A pass is every `test result:` line saying `ok` with `0 failed`. Some tests are listed as
   `ignored`: most need inputs made by the tools of section 3, or game files, and none is part of
   this path.

Seen: both passed, with `DOOM_IWAD_DIR` unset. The clone took 6 s, the build 9 s with the crates
already downloaded (a new machine downloads them first), the first test run, which compiles the
tests, 454 s and a second test run 364 s.

## 2. To contribute: the first checks

Still no game files. These are where a contributor starts, not the whole gate: a change to behavior
also owes the evidence in [CONTRIBUTING](../CONTRIBUTING.md#workflow), step 4.

- **Rust 1.85.0**, which the minimum-version checks ask for by name: `rustup toolchain install 1.85.0`
  (as run on 2026-12-29; seen installed).
- **The checks every pull request starts with** are the [required Rust checks](TESTING.md#required-rust-checks)
  and the [documentation check](TESTING.md#documentation-and-preservation), `python3 tools/check_docs.py`.
  Seen passing for this page: the documentation check. The other required checks were not run again
  for it; their last run on this machine is in the
  [fold step 2 record](validation/FOLD_STEP2.md#125-the-gates-and-the-proof-runs-2026-12-30).
- **GitHub.** `sudo apt install -y gh`, then `gh auth login`, choosing HTTPS (as run on 2026-12-29;
  version 2.46.0 and a login seen). Work from your own fork. Set the name and address your commits
  carry; GitHub's noreply address, shown in your GitHub email settings, keeps your own out of the
  history (`--global` sets it for every repository on the machine; leave it out to set this one only):

  ```sh
  git config --global user.name "<your-github-login>"
  git config --global user.email "<id>+<your-github-login>@users.noreply.github.com"
  ```

- Read [CONTRIBUTING](../CONTRIBUTING.md) before opening a pull request.

## 3. The heavier proof

Each part is separate. All of it was run on Linux only: the original C is
built with GCC as a 64-bit Linux program ([host requirements](TESTING.md#original-c-and-independent-canonical-bytes)).

### The genuine engine (no game files)

The original source is preserved under `linuxdoom-1.10/`. The tools under `tools/reference/` build it
with GCC, run it on synthetic maps made by this project, and compare what it did with the committed
expected results that the Rust tests are held to. Nothing more needs installing. One such run
([what it covers](TESTING.md#episode-1-on-the-episode-session-fold-step-2)); `DIR` is a new folder
outside the repository:

```sh
python3 tools/reference/episode1_session_goldens.py --work DIR --check --selftest
```

Seen: passed in 10 s, the builds of the genuine engine included.

### The real maps (your own game files)

**The game data is never in the repository**, in CI or in a log, and no file is provided: you must
own the game ([assets](ASSETS.md)). The real-map runs use one file, the four-episode `DOOM.WAD`; the
tools hold it to recorded digests, so another release of the file may be refused:

- as `DOOM.WAD` in the folder that `DOOM_IWAD_DIR` names, for the older tools;
- as copies named `doomu.wad` (played in retail mode) and `doom.wad` (played in registered mode), in
  a folder outside the repository that is passed as `--iwad-dir`, for the episode tools. The same
  content is played in both modes.

Keep the files outside the clone. On the machine above they are kept on the Windows side, with a
copy in a scratch folder for the runs; the Windows build the owner plays is kept there too. Work
folders hold data derived from the game files, so they also stay outside the repository; only counts
and digests are ever committed. The episode tools refuse to start with less than 20 GB free on `/mnt/c`.
The opt-in test that ASSETS names fails on this file (seen 2026-12-30; known since the
[M3h6 record](validation/M3H6.md)): do not take it as a check of your copy.

The commands are in TESTING: [Episode 1 through the session](TESTING.md#episode-1-on-the-episode-session-fold-step-2)
and [Episode 2](TESTING.md#the-episode-2-session-on-the-real-maps-local-only). One unit of the
Episode 1 matrix is 61 recordings in one kind and one game mode, each played by the genuine engine
and by the Rust engine and compared tic by tic.

Seen: the unit of kind `own` in retail mode, with `--selftest`, passed in 837 s at 5 jobs, the most
the committed tool allowed then.
*Added 2026-12-30:* the cap is 12 since fold step 3 (the owner's ruling: 12 for every local batch on this machine; the 2-job rule was for the old laptop).
With the cap of 5 lifted by a wrapper that is not committed it took 481 s at
12 jobs and 430 s at 24 ([record](validation/FOLD_STEP2.md#125-the-gates-and-the-proof-runs-2026-12-30)).
On an older laptop with 6 cores, another unit of the same 61 recordings took 3,194 s at 5 jobs
([record](validation/FOLD_STEP2.md#2-the-real-map-matrix), unit 10).

### The instruction-count gate (Valgrind)

`sudo apt install -y valgrind` (as run on 2026-12-29; 3.26.0 seen). The gate counts instructions
under Callgrind in a build made with Rust 1.85.0 and one code-generation unit, in a target folder of
its own. It needs no game files. [What it measures and its rules](TESTING.md#advance-benchmarks-m4p):

```sh
CARGO_TARGET_DIR=~/scratch/ir/target CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
  cargo +1.85.0 build -p doom-sim --examples --release --locked
CARGO_TARGET_DIR=~/scratch/ir/target python3 -I tools/bench_advance.py ir --check
```

Seen: passed, the build in 23 s and the check in 8 s. It counts instructions, not speed; run it with
nothing else building or testing.

### Fuzzing (nightly Rust, cargo-fuzz)

```sh
rustup toolchain install nightly
cargo install cargo-fuzz
```

As run on 2026-12-29; nightly 1.103.0 and cargo-fuzz 0.13.2 seen. The commands, and what to
disclose when leak detection is off, are in [TESTING](TESTING.md#fuzzing-and-sanitizers). Seen: its
`map_scale` line, one target for 4,096 runs under AddressSanitizer with leak detection left on,
passed in 40 s with its build. It leaves an untracked `fuzz/corpus/map_scale/` folder in the clone;
do not commit it.

## 4. Optional: working with AI agents, as the owner does

The project is written by AI coding agents under the owner's direction ([how it's built](HOW_ITS_BUILT.md)).
None of this is needed to build, test or contribute, and a contributor answers for everything they
submit, however it was produced ([CONTRIBUTING](../CONTRIBUTING.md#machine-maintenance-and-human-direction)).

1. Install Claude Code, then open a new terminal (as run on 2026-12-29, not re-verified; version
   2.1.358 seen at `~/.local/bin/claude`):

   ```sh
   curl -fsSL https://claude.ai/install.sh | bash
   echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
   ```

2. Start it from the repository folder. There it reads the standing rules, [AGENTS.md](../AGENTS.md),
   and finds the agent definitions in `.claude/agents/`:

   ```sh
   cd ~/src/mutara
   claude
   ```

3. Put the deny rules in your own settings file, `~/.claude/settings.json`, merging them into the
   file if it exists. Merging is the owner's call and shared history is never force-pushed, so the
   agent is refused those commands:

   ```json
   {
     "permissions": {
       "deny": [
         "Bash(git merge *)",
         "Bash(gh pr merge *)",
         "Bash(git push --force *)",
         "Bash(git push -f *)",
         "Bash(git push --force-with-lease *)"
       ]
     }
   }
   ```

   These are the five rules in force on the machine above. They match the text of a command, so they
   are a backstop to AGENTS.md, not a guarantee: a force flag written after the branch name, for
   one, is not expected to match (not tested).

## 5. What does not travel to a new machine

A fresh clone brings the code, the tests, the documents and the agent definitions. It does not bring:

- **Scratch work outside the repository** (`~/scratch` on the machine above): work folders, kept
  genuine outputs, fuzz corpora, baseline checkouts and their logs. Record results before a machine
  is retired.
- **Local branches that were never pushed**, stashes and uncommitted changes.
- **The Claude Code settings file** above, and whatever else Claude Code keeps under `~/.claude`.
- **System packages**, the rustup toolchains, `cargo-fuzz`, the `gh` login and the Git name and address.
- **Game files and hand recordings**, which are never in the repository.
- **The `target/` folder**, which is rebuilt.
