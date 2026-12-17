#!/usr/bin/env bash
# The Mutants workflow's per-crate cargo-mutants runs (.github/workflows/mutants.yml).
#
#   mutants_shard.sh list PATCH OUT_DIR
#       writes OUT_DIR/<group>.all.txt: every mutant of the diff, one group per crate
#   mutants_shard.sh run PATCH SHARD SHARDS RESULTS_DIR WORK_DIR
#       judges shard SHARD of SHARDS and leaves in RESULTS_DIR, per group, the list it was
#       given (<group>.assigned.txt), cargo-mutants' lists (<group>.<kind>.txt),
#       <group>.outcomes.json, and one "<group> <status>" line in groups.txt
#
# The status of `run`: 0 when every group was judged, whether or not mutants were missed or
# timed out (those are findings for the summary); 1 when the time budget cut a group off or
# left one unstarted (what finished is still in RESULTS_DIR); cargo-mutants' own status for
# anything else (1 usage, 4 the unmutated baseline failed, and so on).
#
# No `set -e`: every status below is read. GitHub starts `shell: bash` steps as `bash -e`,
# and under it a shell that called cargo-mutants directly stopped at "mutants missed"
# (status 2) before the status could be read, so each call below is also guarded by `||`.
set -uo pipefail

# One line per group: name, cargo-mutants --timeout in seconds, then the package arguments.
# A mutant of doom-sim, doom-render or doom-sound is judged by its own crate's tests and
# doom-game's; a missed mutant there runs both suites to the end, hence the longer limit.
# doom-play (window and device code) is left out.
GROUPS_TABLE='doom-sim 1500 -p doom-sim --test-package doom-sim --test-package doom-game
doom-render 1500 -p doom-render --test-package doom-render --test-package doom-game
doom-sound 1500 -p doom-sound --test-package doom-sound --test-package doom-game
doom-game 300 -p doom-game'
KINDS='caught missed timeout unviable'

usage() {
  echo "usage: $0 list PATCH OUT_DIR | run PATCH SHARD SHARDS RESULTS_DIR WORK_DIR" >&2
  exit 64
}

# list_mutants PATCH OUT_FILE [--shard K/N --sharding round-robin] -- PACKAGE ARGS...
# An empty patch has no mutants; cargo-mutants is not asked.
list_mutants() {
  local patch=$1 out=$2 rc=0
  shift 2
  local extra=()
  while [ "$1" != -- ]; do extra+=("$1"); shift; done
  shift
  if [ ! -s "$patch" ]; then : > "$out"; return 0; fi
  cargo mutants "$@" --in-diff "$patch" "${extra[@]}" --list --colors never > "$out" < /dev/null || rc=$?
  return "$rc"
}

mode_list() {
  [ $# -eq 2 ] || usage
  local patch=$1 out=$2 group limit args rc
  mkdir -p "$out"
  while read -r group limit args; do
    # shellcheck disable=SC2086  # the package arguments are words
    list_mutants "$patch" "$out/$group.all.txt" -- $args
    rc=$?
    if [ "$rc" -ne 0 ]; then
      echo "::error::$group: cargo mutants --list exit status $rc"
      exit "$rc"
    fi
    echo "$group: $(wc -l < "$out/$group.all.txt") mutants in the diff"
  done <<< "$GROUPS_TABLE"
}

mode_run() {
  [ $# -eq 5 ] || usage
  local patch=$1 shard=$2 shards=$3 results=$4 work=$5
  # Seconds this script may spend; the job's own limit must leave room above it for setup
  # and the upload. A group still running at the end is interrupted and its finished
  # mutants are kept.
  local budget=${MUTANTS_BUDGET_SECONDS:-5400}
  local deadline=$((SECONDS + budget))
  local group limit args rc remaining cut=0 failed=0
  mkdir -p "$results" "$work/out"   # cargo-mutants creates --output itself, not its parent
  : > "$results/groups.txt"

  collect() {   # copy what cargo-mutants has written so far for one group
    local kind
    for kind in $KINDS; do
      cp "$work/out/$1/mutants.out/$kind.txt" "$results/$1.$kind.txt" 2>/dev/null || true
    done
    cp "$work/out/$1/mutants.out/outcomes.json" "$results/$1.outcomes.json" 2>/dev/null || true
  }
  # The job being cancelled from outside (its own limit, a newer run) still keeps the lists.
  # shellcheck disable=SC2317  # reached through the trap
  on_exit() { [ -n "${group:-}" ] && collect "$group"; return 0; }
  trap on_exit EXIT

  while read -r group limit args; do
    if [ "$cut" -ne 0 ]; then
      echo "$group not-started" >> "$results/groups.txt"
      continue
    fi
    # shellcheck disable=SC2086
    list_mutants "$patch" "$results/$group.assigned.txt" \
      --shard "$shard/$shards" --sharding round-robin -- $args
    rc=$?
    if [ "$rc" -ne 0 ]; then
      echo "::error::shard $shard/$shards, $group: cargo mutants --list exit status $rc"
      echo "$group error-$rc" >> "$results/groups.txt"
      failed=$rc
      break
    fi
    if [ ! -s "$results/$group.assigned.txt" ]; then
      echo "$group: no mutants in this shard"
      echo "$group 0" >> "$results/groups.txt"
      continue
    fi
    remaining=$((deadline - SECONDS))
    if [ "$remaining" -lt 60 ]; then
      echo "::error::shard $shard/$shards, $group: not started, the time budget of $budget s is spent"
      echo "$group not-started" >> "$results/groups.txt"
      cut=1
      continue
    fi
    # Cap each test process (per process, not per job). The memory cap protects the runner:
    # a mutant that makes a loop endless and allocating must abort instead of starving the
    # runner before any timeout fires. The time limit is a backstop for a test that outlives
    # cargo-mutants: it sits 30 s above cargo-mutants' own --timeout, so that cargo-mutants
    # reports an endless loop as a timeout itself (a lower limit here reported it as
    # caught). The cap reaches test executables only (cargo runner), not rustc. Bound:
    # --jobs 2 x 2 test threads x 1.5 GB = 6 GB on the 16 GB runner.
    printf '#!/bin/bash\nulimit -v 1500000\nexec timeout %s "$@"\n' "$((limit + 30))" > "$work/capped-runner.sh"
    chmod +x "$work/capped-runner.sh"
    export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="$work/capped-runner.sh"
    echo "::group::$group: $(wc -l < "$results/$group.assigned.txt") mutants, cargo mutants $args"
    rc=0
    # shellcheck disable=SC2086
    timeout --signal=INT --kill-after=60 "$remaining" \
      cargo mutants $args --test-tool nextest --jobs 2 \
      --cargo-test-arg=--test-threads=2 \
      --timeout "$limit" --build-timeout 900 \
      --in-diff "$patch" \
      --shard "$shard/$shards" --sharding round-robin \
      --output "$work/out/$group" < /dev/null || rc=$?
    echo "::endgroup::"
    echo "$group: cargo-mutants exit status: $rc"
    collect "$group"
    # cargo-mutants: 0 all caught, 2 mutants missed, 3 timeouts; anything else is an error.
    # timeout(1): 124 the budget ran out, 137 the interrupt was not obeyed and it was killed.
    case "$rc" in
      0) echo "$group 0" >> "$results/groups.txt" ;;
      2)
        echo "$group 2" >> "$results/groups.txt"
        echo "::warning::shard $shard/$shards, $group: missed mutants (see the summary job)"
        ;;
      3)
        echo "$group 3" >> "$results/groups.txt"
        echo "::warning::shard $shard/$shards, $group: mutant timeouts (see the summary job)"
        ;;
      124 | 137)
        echo "$group cut-off" >> "$results/groups.txt"
        echo "::error::shard $shard/$shards, $group: cut off by the time budget of $budget s; the mutants it finished are uploaded"
        cut=1
        ;;
      *)
        echo "$group error-$rc" >> "$results/groups.txt"
        echo "::error::shard $shard/$shards, $group: cargo-mutants exit status $rc"
        failed=$rc
        break
        ;;
    esac
  done <<< "$GROUPS_TABLE"
  group=""
  if [ "$failed" -ne 0 ]; then exit "$failed"; fi
  if [ "$cut" -ne 0 ]; then exit 1; fi
  exit 0
}

[ $# -ge 1 ] || usage
mode=$1
shift
case "$mode" in
  list) mode_list "$@" ;;
  run) mode_run "$@" ;;
  *) usage ;;
esac
