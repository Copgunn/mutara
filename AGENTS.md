# Standing engineering instructions

## Scope and source authority

- Work only within this repository and explicitly authorized resources. Do not
  access unrelated private repositories, proprietary assets, private cloud
  storage, credentials or confidential files. Public tests use synthetic or
  legally redistributable fixtures; commercial IWADs never enter Git, CI or logs.
- IWADs are read-only at `/mnt/d/DoomIWADs`, used locally only, with copies only in
  scratch. Committed results are counts, pass/fail facts and state digests only: never
  lump contents, names beyond the counts pages, coordinates or geometry.
- Preserve all 165 original upstream files, original history, attribution,
  `README.TXT` and `LICENSE.TXT`. Keep the repository public and GPL-2.0-only.
  Never import GPLv3-only implementation code.
- Original id Software Linux DOOM 1.10 at
  `a77dfb96cb91780ca334d0d4cfd86957558007e0` is behavioral authority. Read the
  relevant source investigation before changing an admitted behavior. Metadata
  recognition, executable admission and full compatibility are distinct claims.

## Architecture and determinism

- Prefer idiomatic safe Rust and explicit ownership. Workspace lints forbid
  unsafe code; exceptions require a separately reviewed policy and safety proof.
- Preserve 35 logical tics/second, fixed-point/integer semantics, original RNG
  ordering and deterministic actor/thinker/spatial order. No gameplay-critical
  unordered iteration, floating-point substitution or wall-clock dependency.
- Keep simulation separate from parsing, I/O, audio and future rendering.
  Presentation reads must not consume gameplay RNG or change outcomes.
- Validate offsets, sizes, counts, arithmetic, actor roles and generational
  references. Never sort handles to select blockers or rebuild source BLOCKMAP.
- Recoverable simulation errors preserve complete canonical state. Preflight
  bounded work before mutation; no full-simulation clone per tic. General user
  thinker budgets retain their separately documented nontransactional contract.
- Reuse actor storage, geometry, state entry, shared damage and lifecycle services.
  Unsupported actions must reject explicitly; callbacks must never silently no-op.
- A policy, profile, canonical schema or format reader that is on master is changed only
  as [old proofs and the fold](#old-proofs-and-the-fold) allows, and a file of expected
  bytes is never edited. A change to a format's layout needs a new version. Preserve actor
  roles and existing admission/resource bounds; see [compatibility](docs/COMPATIBILITY.md).
  Source-compatible original state entry is immediate; raw spawn has no action.

## Validation

- Run build, format (including fuzz workspace), Clippy with warnings denied,
  workspace tests, release simulation/type tests and warnings-denied rustdoc.
  Verify Rust 1.85.0 and exact-head Linux, Windows, native macOS and MSRV CI.
  Preserve `macos-26-intel`, required check names and existing validation steps.
- Run every original-C generator and independent DSIM encoder with `--check`,
  all historical/new asserted examples in debug/release, all fuzz builds and a
  bounded relevant sanitizer campaign. Commands are in [testing](docs/TESTING.md).
- Evidence hierarchy (from M4a): primary evidence is the whole-engine harness (genuine
  engine against Rust on real maps, tic for tic, local-only) plus synthetic WADs through
  the same harness in CI; bespoke C scenarios cover quirks the maps do not reach; self-tests
  must prove the harness can fail.
- Expected C traces come from genuine source bodies and declared adapters;
  canonical expectations come from independent encoders, never Rust output.
  Preserve fixtures, helper bytes, provenance and qualified evidence as
  [old proofs and the fold](#old-proofs-and-the-fold) says.
- Distinguish source equivalence, explicit fixture projection, independent DSIM
  consistency and Rust-only safety tests. Report actual counts, sanitizer options,
  findings and limitations. Disabled leak detection is not LeakSanitizer coverage.

## Old proofs and the fold

A proof is pinned to a tagged commit. This replaces the older rule that every policy is
frozen forever and stays on master (owner's ruling of 2026-12-19, decision AC2 of the
[fold investigation](docs/FOLD_INVESTIGATION.md#121-the-owners-rulings-2026-12-19)). The
33 per-wire policies and the profiles before them are being folded into one vanilla
profile, in the steps listed in the [roadmap](docs/ROADMAP.md#the-fold-into-one-vanilla-profile).
Records and investigation notes keep the line numbers of the tree they were written at.

- **The tag.** `wires-1-33` (commit `1c9f286ef3e96ed608f38c9387b0ebf1ef7d61a7`) is the last
  commit at which every policy from 1 to 33 and every older profile exists as its record
  describes. A proof made under a policy that has left master is reproduced in a checkout
  of that tag, with the commands as they stood there. A second tag is made on the commit
  before the oldest layers are removed. A tag is created only on the owner's word, and a
  pushed tag is never moved or deleted.
- **Policies.** Until a fold step removes it, a policy, profile or format reader on
  master keeps its behaviour and its bytes. The one exception is a change the owner rules
  for what `doom-play` plays, such as Episode 1 moving onto the episode session in step 2
  (decisions AC4 and AC14). Such a change is new behaviour: it is proven against the
  genuine engine in the same pull request and gets new tests. No new wire is made to keep
  older Rust behaviour reproducible: the tag does that.
- **Files of expected bytes.** A file of expected bytes is never edited. It is kept byte
  for byte, or it is removed whole in the same pull request as its last reader, after the
  commit before that removal is tagged. The check, at any head after the tag:
  `git diff --no-renames --diff-filter=MT --name-only wires-1-33 HEAD -- tests/reference`
  prints nothing.
- **Existing tests.** A pull request does not edit an existing test; new behaviour gets
  new tests. A fold step, and only a fold step, may do two things to an existing test
  file: delete it whole, when the code it tests is removed; or change the constructor it
  calls and nothing else. *Added 2026-12-30 (owner's ruling AE7):* set-up calls that the
  new constructor itself makes are part of the constructor, so taking exactly those calls
  out of the caller counts as changing the constructor it calls. Step 5 may also rename,
  in a test, a type or function that it renames in the code, and nothing else. The pull request's description names every such
  file. A fold step may not change an assertion, an expected value or an input, and may
  not remove, skip or weaken single tests inside a file it keeps. A comparison that is to
  read a different golden file is a new test; the old one goes whole with its reader.
- **Behaviour.** A step that deletes adds no behaviour of its own: every digest is the
  same before and after it.
- **Records.** Evidence records and investigation notes are never rewritten: what was
  observed stays as it was written. A later fact is added with its date. The record of a
  policy the fold removes carries one line under its title that points at the tag; nothing
  in it is presented as run again.
- **No wire history in new code.** Code written for the vanilla profile does not record
  which wire a behaviour came from; existing wire labels go in step 5, as the comments and
  names rule below says. The history is the [policy table](docs/COMPATIBILITY.md#policies),
  each row with its record.

## Branches, review and documentation

- Inspect status, master and open PRs first. Implement on focused feature branches,
  never directly on master; preserve unrelated changes and shared history.
- Merges require every applicable fresh local/exact-head gate; after the owner merges,
  verify post-merge CI when required. Exception: documentation-only commits after a
  green exact head are covered by the CI fast path; batch docs fixes into one push.
- Record dates in local time (America/Los_Angeles).
- Open/update a focused PR with behavior, evidence, restrictions and unresolved
  issues. Do not claim unobserved passes.
- Maintain human-readable README, architecture, compatibility, roadmap, testing,
  source investigation and schema documentation. Use the
  [documentation review checklist](docs/DOC_REVIEW_CHECKLIST.md). Archive historical
  evidence with digests and working links instead of deleting or rewriting it.
- Documentation is an equal engineering gate alongside source and tests. A milestone
  is not ready when its guides are stale, contradictory, incomplete, misleading
  or difficult for humans to understand; resolving links alone is insufficient.
- **Quirk register:** [docs/QUIRKS.md](docs/QUIRKS.md) (the index) and the per-C-file pages
  under `docs/quirks/` are the home of the list of linuxdoom-1.10 quirks. A PR that finds or
  reproduces a quirk of the original updates its row there in the same PR, and adds the row
  if it is new.
- **Documentation authority:** Each information category has one authoritative
  home, mapped in the [documentation index](docs/README.md#documentation-authority).
  Milestone status belongs in ROADMAP, support/limits in COMPATIBILITY, schemas in
  STATE_FORMAT, commands in TESTING, observations in milestone evidence records,
  and exact review commits/CI/history in GitHub. Other pages summarize briefly and
  link; never maintain duplicate status tables, hashes, test totals or logs.
  Before editing, identify the authoritative home and check existing information
  there rather than creating another copy because a milestone changed.
- README describes current state only, in plain language for newcomers, in under 150
  lines. A milestone edits the "Where it stands" list and adds or edits one row of the
  [policy table](docs/COMPATIBILITY.md#policies) (it lives in COMPATIBILITY; the README
  links to it once), and never appends prose history (history lives in
  [COMPATIBILITY.md](docs/COMPATIBILITY.md) and [ROADMAP.md](docs/ROADMAP.md)). Caveat
  counts are links to the evidence, never repeated figures (rounded "more than" figures are allowed
  in "Where it stands"; exact counts stay behind links), and no claim may get
  stronger by being shortened. "Where it's (maybe) going" changes only with the owner's
  approval.
- Keep the prominent machine-maintained/human-directed disclosure accurate. Do not
  imply universal manual review, absent human oversight or guaranteed correctness.
- Visuals. When a milestone adds anything that can be shown visually (rendering, the
  status bar, automap, menus, a playable loop, a new effect or monster on screen), its
  docs step adds a short animation to the README or the milestone's evidence record:
  under about 15 seconds and 2 MB, in a format GitHub renders, generated by a committed
  script so anyone can reproduce it. Use the synthetic test maps and our own generated
  graphics; never commit IWAD-derived images unless the owner approves that specific
  image. Existing visuals stay; new ones are added alongside, with a one-line plain caption.
- Stop at the assigned milestone's owner-review gate; no unrelated systems.

## Comments and names

Code says what it does; the history lives in the milestone notes. This applies to code
written from wire 32 on.

- A comment says what the code does and why, and cites the original C it matches by file
  and line. Quirk register ids (`Q-...`) may be cited: the register is a stable public page.
- A comment does not open with a wire or milestone label and does not cite rulings (K6, R3
  and the like), investigation sections, pull request numbers or dates. Those belong in the
  milestone note and the evidence record. A module's header comment may say in one line
  which note explains it.
- Where the code itself branches on the wire or profile, the comment may say which wires
  behave which way, because that is what the code does.
- New types, functions, variants and modules are named for what they are, not for when
  they were added: no wire numbers or milestone names. Identifiers that are part of a
  frozen format or profile name (a profile's name, a `DSIM` version) are the exception.
- Test modules, tools, golden files and evidence records that belong to one wire's evidence
  keep the wire number in their file names (for example `wire32_tests.rs`,
  `wire32_goldens.py`, `WIRE32.md`). The naming rule above is for production types,
  functions, variants and modules.
- Existing code is not renamed or re-commented to fit this rule yet. The fold of the
  per-wire profiles into one vanilla profile is under way, and its fifth step does that
  clean-up, after the older policies are removed
  ([roadmap](docs/ROADMAP.md#the-fold-into-one-vanilla-profile)).

Example, from `crates/doom-sim/src/lines.rs`. Before:

```rust
/// Wire 30: a tic the original cannot be followed through (ruling K6) or whose
/// result depends on state the simulation does not hold (ruling D2); the tic is
/// refused with the state of the tic before kept.
pub enum Wire30Stop {
```

After, as it would be written today:

```rust
/// A tic the original cannot be followed through (for example `I_Error` at
/// p_switch.c:189) or whose result depends on state the simulation does not
/// hold; the tic is refused with the state of the tic before kept.
pub enum LineSpecialStop {
```

## Session conventions

- Commit identity comes from the repo-local git config set by the owner (a GitHub
  noreply address, no personal name or email). Never add `Co-Authored-By` trailers,
  "Generated with" lines or any AI attribution to commits, PR titles or PR bodies.
- Commit subject lines are at most 72 characters; the details go in the body after a
  blank line. This applies from 2026-11-18 on: existing history is never rewritten.
- Never commit to or push `master`. Never force-push, rebase or squash shared history,
  delete branches or enable auto-merge. Never merge a PR; merging is the owner's call.
- Open one focused PR per milestone, draft until every gate passes; mark it ready only
  after the gates, then leave it unmerged.
- Run every performance measurement alone on an idle machine (no concurrent builds,
  tests or fuzzing) and say so in the record.
- Run every timing, benchmark and Callgrind measurement from binaries built on and run from
  the Linux filesystem (ext4, for example `~/scratch`), never from `/mnt/*`; record the path
  in the evidence.
- The instruction-count gate measures builds made with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`
  and Rust 1.85.0 in a target directory of their own (ruling J22). Its threshold is 3.0%; its
  baseline is not re-recorded per wire, except once during the fold (decision AC15, in
  [testing](docs/TESTING.md#advance-benchmarks-m4p)). It is not the shipped binary: never quote it as speed.
- Keep scratch builds, baseline checkouts and fuzz corpora outside the working tree;
  delete them at the end of a milestone after their results are recorded.
- Subagent models follow [model routing](#model-routing-for-subagents).
- Report only observed results; distinguish target compiled, seed replay, coverage-guided
  campaign and sanitizer campaign, and disclose disabled leak detection.
- Push the branch to origin after every completed plan step (no PR until gates pass).
- Check free disk space before large builds, baseline worktrees or fuzzing; keep at least
  20 GB free; clean scratch first or stop and report. Under WSL, `df ~` reports the
  virtual disk's ceiling, not real space: the real limit is the Windows drive that
  hosts it. Check `df -h /mnt/c` and keep at least 20 GB free there at all times.
- Long sessions: use fresh subagents per step, never two writers on one tree, and never
  leave background jobs running across the end of a reply. Run at most 2 parallel C
  reference jobs while the owner is using the machine; no limit when the owner says it is
  idle (halve and re-run on an OOM kill). Owner's ruling of 2026-12-30: the 2-job rule for
  the chains and hand recordings was made for the old laptop's freezes and does not bind
  the new laptop. That day's remaining runs went 12 at once, watching `free`'s "available"
  memory, not "used": below 2 GB, stop, drop to 6 jobs and say so.
- Waiting on a process: wait on its PID (`wait PID`, or
  `while kill -0 PID 2>/dev/null; do sleep N; done`), never `pgrep -f PATTERN`, which
  matches its own command line and never exits. Every wait loop must have a timeout. An
  agent that finishes must leave no shell running.
- Deleting files: never `cd DIR; rm ...` or `rm -rf *`. Delete by absolute path under
  ~/scratch only (`rm -rf -- "$HOME/scratch/<milestone>/<dir>"`), with `set -u` so an
  empty variable fails, and never delete inside the repo, /mnt/*, or a path built from
  an unchecked variable. Download into a fresh empty directory instead of clearing one.
- Unattended rule: continue past an investigation phase only if every new decision has a
  clear recommendation consistent with prior owner decisions and admits no silent
  divergence; otherwise stop, commit, push and report.

## Model routing for subagents

Agent definitions live in `.claude/agents/` (Claude Code) and `.codex/agents/` (Codex).

| Role | Agent | Claude Code (model, effort) | Codex (model, effort) |
| --- | --- | --- | --- |
| Orchestrator (main session) | main session | whichever model the owner launched | whichever model the owner launched |
| Independent review | reviewer | opus, xhigh | gpt-6.1-sol, xhigh |
| C evidence, simulation code, DSIM encoder; tests needing new C citations | c-evidence | opus, high | gpt-6.1-sol, high |
| Tests from facts already cited; mutation-survivor tests | tester | sonnet, medium | gpt-6.1-sol, medium |
| Docs, status lines, census/count tools, scripts, CI plumbing | docs-tools | sonnet, medium | gpt-6.1-sol, medium |
| Watching long runs, log tailing, file inventory | watcher | haiku, low | gpt-6-luna, high |

- Effort names do not mean the same across vendors, so the two columns are set per vendor
  guidance, not copied across.
- Model names are as of 2026-11-18 (gpt-6.2-sol and gpt-6.2-astra launched in Codex on
  2026-11-17) and are checked with `/model` before a Codex handoff. The owner confirmed on
  2026-11-18 that Sol offers Extra High.

Rules:

- Name the agent on every spawn; no unnamed subagents for heavy work.
- A subagent never upgrades its own model.
- After two failed reviews or gates a piece may move up one tier, with the reason recorded.
  The one-tier escalation is fable on Claude Code and gpt-6-astra on Codex.
- A reviewer is always a fresh agent that did not write the code under review.
- The instruction bodies in `.claude/agents` and `.codex/agents` stay word-for-word
  identical, and a change to one is made to both in the same commit.
- Watchers poll at most every 30 minutes and do not re-read docs or code.
- When stopping an agent, keep long-running jobs its shell owns alive.
