#!/usr/bin/env bash
# Self-test of tools/ci/mutants_shard.sh and tools/ci/mutants_summary.py with a stand-in for
# cargo: no build and no cargo-mutants. It shows that "mutants missed" (status 2) and
# timeouts (3) are results, that a real error still fails, that a shard cut off by the time
# budget keeps what it finished and leaves no process behind, and that the summary fails on a
# partial set and says how many mutants were not judged. Takes a little over two minutes (it
# waits out two budgets of 61 seconds). The stand-in is named cargo-mutants and reached through
# `cargo`, so the script signals it as it does the real one.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
fails=0
check() {   # check NAME COMMAND...: the command must succeed
  local name=$1
  shift
  if "$@"; then echo "ok    $name"; else echo "FAIL  $name"; fails=$((fails + 1)); fi
}
is() { [ "$1" = "$2" ] || { echo "      got '$1', want '$2'"; return 1; }; }

# A process of the run that is left: a live one, and a defunct one too (state Z answers
# `kill -0`, and an unreaped process means the sweep did not finish). Reaping of an orphan by
# init is asynchronous to the kill, so a process is given TRIES half-seconds to be gone.
proc_state() {   # proc_state PID: gone, zombie or live
  local s
  s=$(ps -o stat= -p "$1" 2> /dev/null | tr -d ' ')
  case "$s" in "") echo gone ;; Z*) echo zombie ;; *) echo live ;; esac
}
no_stray() {   # no_stray PID [TRIES]: succeeds only when PID is gone
  local i st
  for ((i = 0; i < ${2:-6}; i++)); do
    st=$(proc_state "$1")
    [ "$st" = gone ] && return 0
    sleep 0.5
  done
  echo "      process $1 is left ($st)"
  return 1
}

# The stand-in. Its mutants are the lines of $FAKE/<package>.list, dealt round-robin like
# --sharding round-robin; a mutant's outcome is the last word of its line. Statuses are
# cargo-mutants': 2 when any is missed, else 3 when any timed out, else 0; $FAKE/<package>.rc
# overrides the status of a run, $FAKE/<package>.listrc that of --list, and
# $FAKE/<package>.hang makes the run write half its outcomes and then wait, deaf to the
# request to stop, beside a child in a process group of its own (the worst case); with
# $FAKE/<package>.obeys too it stops when asked, with status 1, as cargo-mutants does.
# `cargo mutants ...` is, as with the real one, a `cargo` that replaces itself with the
# `cargo-mutants` (arguments "mutants ..."): the process the shard script signals is named
# cargo-mutants and leads its own session. A script's process is named after its
# interpreter, so the stand-in runs under a copy of bash that is itself named cargo-mutants.
mkdir -p "$tmp/bin" "$tmp/fake" "$tmp/elf"
cp "$(command -v bash)" "$tmp/elf/cargo-mutants"
cat > "$tmp/bin/cargo" <<STUB
#!/usr/bin/env bash
exec "$tmp/elf/cargo-mutants" "$tmp/bin/stand-in" "\$@"
STUB
cat > "$tmp/bin/stand-in" <<'STUB'
#!/usr/bin/env bash
set -u
[ "$1" = mutants ] || { echo "stand-in cargo-mutants: only 'mutants'" >&2; exit 99; }
shift
pkg="" list=0 out="" k=0 n=1
while [ $# -gt 0 ]; do
  case "$1" in
    -p) [ -z "$pkg" ] && pkg=$2; shift ;;
    --list) list=1 ;;
    --output) out=$2; shift ;;
    --shard) k=${2%/*}; n=${2#*/}; shift ;;
  esac
  shift
done
mine() { awk -v k="$k" -v n="$n" '(NR - 1) % n == k' "$FAKE/$pkg.list" 2>/dev/null; }
if [ "$list" -eq 1 ]; then
  [ -f "$FAKE/$pkg.listrc" ] && exit "$(cat "$FAKE/$pkg.listrc")"
  mine
  exit 0
fi
[ -f "$FAKE/$pkg.rc" ] && exit "$(cat "$FAKE/$pkg.rc")"
mkdir -p "$out/mutants.out"
for kind in caught missed timeout unviable; do : > "$out/mutants.out/$kind.txt"; done
echo '{}' > "$out/mutants.out/outcomes.json"
total=$(mine | wc -l) done_=0
while read -r line; do
  if [ -f "$FAKE/$pkg.hang" ] && [ "$done_" -ge $((total / 2)) ]; then
    echo "$$" > "$FAKE/$pkg.pid"
    cat "/proc/$$/comm" > "$FAKE/$pkg.comm"
    if [ -f "$FAKE/$pkg.obeys" ]; then trap 'exit 1' TERM; sleep 600 & wait; exit 70; fi
    trap '' TERM INT
    set -m
    sleep 601 &
    set +m
    echo "$!" > "$FAKE/$pkg.child"
    sleep 600
    exit 70
  fi
  echo "$line" >> "$out/mutants.out/${line##* }.txt"
  done_=$((done_ + 1))
done < <(mine)
[ -s "$out/mutants.out/missed.txt" ] && exit 2
[ -s "$out/mutants.out/timeout.txt" ] && exit 3
exit 0
STUB
chmod +x "$tmp/bin/cargo" "$tmp/bin/stand-in"
export FAKE="$tmp/fake" PATH="$tmp/bin:$PATH"
echo "a patch" > "$tmp/patch"
reset_fake() {
  rm -f -- "$FAKE"/*
  {
    for i in 1 2 3 4 5 6; do echo "crates/doom-sim/src/a.rs:$i:1: replace x with caught"; done
    echo "crates/doom-sim/src/a.rs:7:1: replace x with missed"
    echo "crates/doom-sim/src/a.rs:8:1: replace x with unviable"
  } > "$FAKE/doom-sim.list"
  echo "crates/doom-game/src/b.rs:1:1: replace y with caught" > "$FAKE/doom-game.list"
  echo "crates/doom-game/src/b.rs:2:1: replace y with timeout" >> "$FAKE/doom-game.list"
}
# run_shard NAME SHARD SHARDS: as the workflow step does, from a `bash -e` shell.
run_shard() {
  bash -eo pipefail -c '"$0" run "$1" "$2" "$3" "$4" "$5" > "$6" 2>&1' \
    "$here/mutants_shard.sh" "$tmp/patch" "$2" "$3" "$tmp/$1/shards/mutants-shard-$2" "$tmp/$1/work-$2" "$tmp/$1.log-$2"
}
groups_of() { tr '\n' ',' < "$tmp/$1/shards/mutants-shard-$2/groups.txt"; }
count() { cat "$tmp/$1/shards/mutants-shard-"*/*."$2".txt 2>/dev/null | wc -l; }
summary() {   # summary NAME SHARD_COUNT: writes $tmp/NAME.md, returns the script's status
  python3 "$here/mutants_summary.py" "$tmp/$1/plan" "$tmp/$1/shards" "$2" test > "$tmp/$1.md"
}

# 1. A whole run of two shards: missed and timed-out mutants do not fail a shard.
reset_fake; mkdir -p "$tmp/whole"
"$here/mutants_shard.sh" list "$tmp/patch" "$tmp/whole/plan" > /dev/null; rc=$?
check "list: exit 0" is "$rc" 0
check "list: 8 doom-sim mutants planned" is "$(wc -l < "$tmp/whole/plan/doom-sim.all.txt")" 8
run_shard whole 0 2; rc0=$?
run_shard whole 1 2; rc1=$?
check "missed (status 2) does not fail the shard" is "$rc0" 0
check "timeout (status 3) does not fail the shard" is "$rc1" 0
check "shard 0 groups: sim missed, others clean" is "$(groups_of whole 0)" "doom-sim 2,doom-render 0,doom-sound 0,doom-game 0,"
check "shard 1 groups: game timed out" is "$(groups_of whole 1)" "doom-sim 0,doom-render 0,doom-sound 0,doom-game 3,"
check "7 caught uploaded" is "$(count whole caught)" 7
check "1 missed uploaded" is "$(count whole missed)" 1
summary whole 2; rc=$?
check "summary of the whole run: exit 0" is "$rc" 0
check "summary says complete" grep -q "^Complete: all 10 mutants" "$tmp/whole.md"
check "summary totals row" grep -q "^| 10 | 10 | 7 | 1 | 1 | 1 | 0 |$" "$tmp/whole.md"

# 2. The same run with one shard's upload absent: the summary fails and counts the gap.
mkdir -p "$tmp/gap"; cp -r "$tmp/whole/plan" "$tmp/gap/plan"; mkdir -p "$tmp/gap/shards"
cp -r "$tmp/whole/shards/mutants-shard-0" "$tmp/gap/shards/"
summary gap 2; rc=$?
check "summary with a shard absent: exit 1" is "$rc" 1
check "summary says incomplete, 5 of 10 not judged" grep -q "^\*\*INCOMPLETE RUN: 5 of 10 mutants were not judged" "$tmp/gap.md"
check "summary lists a mutant not judged" grep -q "^crates/doom-game/src/b.rs:2:1: replace y with timeout$" "$tmp/gap.md"
check "summary names the absent shard" grep -q "^| 1/2 | - .* no results uploaded |$" "$tmp/gap.md"

# 3. No plan: the summary fails instead of reporting figures as whole.
mkdir -p "$tmp/noplan"; cp -r "$tmp/whole/shards" "$tmp/noplan/shards"
summary noplan 2; rc=$?
check "summary without the plan: exit 1" is "$rc" 1
check "summary says the plan is absent" grep -q "INCOMPLETE RUN: the plan job's list of mutants is absent" "$tmp/noplan.md"

# 4. A judged mutant the plan does not hold (a shard run on another diff) fails the summary.
mkdir -p "$tmp/stray"; cp -r "$tmp/whole/plan" "$tmp/whole/shards" "$tmp/stray/"
echo "crates/doom-sim/src/z.rs:1:1: replace z with caught" >> "$tmp/stray/shards/mutants-shard-0/doom-sim.caught.txt"
summary stray 2; rc=$?
check "summary with a stray mutant: exit 1" is "$rc" 1
check "summary counts the stray mutant" grep -q "INCOMPLETE RUN: 1 judged mutants are not in the plan" "$tmp/stray.md"

# 5. Real errors still fail: a failing baseline (4), and a usage error from --list (1).
reset_fake; echo 4 > "$FAKE/doom-sim.rc"
run_shard base 0 1; rc=$?
check "baseline failure (status 4) fails the shard with 4" is "$rc" 4
check "baseline failure is recorded" is "$(groups_of base 0)" "doom-sim error-4,"
reset_fake; echo 1 > "$FAKE/doom-sim.listrc"
run_shard usage 0 1; rc=$?
check "usage error (status 1) fails the shard with 1" is "$rc" 1
check "usage error is recorded as an error, not a cut" is "$(groups_of usage 0)" "doom-sim error-1,"
check "list mode fails on it too" is "$("$here/mutants_shard.sh" list "$tmp/patch" "$tmp/usage/plan" > /dev/null; echo $?)" 1

# 6. An empty diff: nothing to judge, a whole (empty) run.
reset_fake; : > "$tmp/empty.patch"; mkdir -p "$tmp/empty"
"$here/mutants_shard.sh" list "$tmp/empty.patch" "$tmp/empty/plan" > /dev/null
"$here/mutants_shard.sh" run "$tmp/empty.patch" 0 1 "$tmp/empty/shards/mutants-shard-0" "$tmp/empty/work" > /dev/null 2>&1; rc=$?
check "empty diff: shard exit 0" is "$rc" 0
summary empty 1; rc=$?
check "empty diff: summary exit 0, 0 mutants" grep -q "^Complete: all 0 mutants" "$tmp/empty.md"

# 7. A shard cut off by its budget: fails, keeps what finished, and the summary counts the rest.
reset_fake; touch "$FAKE/doom-sim.hang"; mkdir -p "$tmp/cut"
"$here/mutants_shard.sh" list "$tmp/patch" "$tmp/cut/plan" > /dev/null
MUTANTS_BUDGET_SECONDS=61 MUTANTS_GRACE_SECONDS=3 run_shard cut 0 1; rc=$?
check "cut-off shard: exit 1" is "$rc" 1
check "cut-off shard: group states" is "$(groups_of cut 0)" "doom-sim cut-off,doom-render 0,doom-sound 0,doom-game not-started,"
check "cut-off shard: the 4 finished mutants are kept" is "$(count cut caught)" 4
child=$(cat "$FAKE/doom-sim.child")
check "cut-off shard: the stand-in was named cargo-mutants" is "$(cat "$FAKE/doom-sim.comm")" cargo-mutants
check "cut-off shard: and led the session the script signals" is "$(cat "$FAKE/doom-sim.pid")" "$(cat "$tmp/cut/work-0/doom-sim.sid")"
check "cut-off shard: the run's stray child is gone" no_stray "$child"
check "cut-off shard: no process is left in the run's session" is "$(ps -s "$(cat "$tmp/cut/work-0/doom-sim.sid")" -o pid= 2> /dev/null | wc -l)" 0
check "cut-off shard: the stand-in itself is gone" no_stray "$(cat "$FAKE/doom-sim.pid")"
check "cut-off shard: no stand-in in the process table" is "$(pgrep -f "^$tmp/elf/cargo-mutants " > /dev/null; echo $?)" 1
summary cut 1; rc=$?
check "summary of the cut-off run: exit 1" is "$rc" 1
check "summary: 6 of 10 not judged" grep -q "INCOMPLETE RUN: 6 of 10 mutants were not judged" "$tmp/cut.md"
check "summary totals row of the cut-off run" grep -q "^| 10 | 4 | 4 | 0 | 0 | 0 | 6 |$" "$tmp/cut.md"
check "summary: the shard's row counts its 6 unjudged" grep -q "^| 0/1 | 10 | 4 | 0 | 0 | 0 | 6 | doom-sim cut-off; doom-game not-started |$" "$tmp/cut.md"

# 8. A run that stops when asked (as cargo-mutants does, with status 1) is a cut, not an error.
reset_fake; touch "$FAKE/doom-sim.hang" "$FAKE/doom-sim.obeys"
t0=$SECONDS
MUTANTS_BUDGET_SECONDS=61 run_shard obey 0 1; rc=$?
took=$((SECONDS - t0))
check "obedient cut-off: exit 1" is "$rc" 1
check "obedient cut-off: the stand-in was named cargo-mutants" is "$(cat "$FAKE/doom-sim.comm")" cargo-mutants
check "obedient cut-off: it went when asked, well inside the 30 s of grace" [ "$took" -lt 75 ]
check "obedient cut-off: recorded as a cut" is "$(groups_of obey 0)" "doom-sim cut-off,doom-render 0,doom-sound 0,doom-game not-started,"
check "obedient cut-off: the 4 finished mutants are kept" is "$(count obey caught)" 4

# 8b. Planted breaks of the stray-process check: a live process and a defunct one must each
# fail it, and a process that is gone must pass (as M1 to M3 of the notes: the check can fail).
sleep 60 & live=$!
check "planted live stray: the check fails" is "$(no_stray "$live" 1 > /dev/null; echo $?)" 1
kill "$live" 2> /dev/null; wait "$live" 2> /dev/null
check "a process that is gone: the check passes" no_stray "$live" 1
# A parent that never waits leaves its finished child defunct.
bash -c 'sleep 0 & echo "$!"; exec sleep 60' > "$tmp/zombie.pid" &
parent=$!
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$tmp/zombie.pid" ] && break; sleep 0.2; done
zombie=$(cat "$tmp/zombie.pid")
sleep 0.5
check "the planted zombie is in state Z" is "$(proc_state "$zombie")" zombie
check "planted zombie: the check fails" is "$(no_stray "$zombie" 1 > /dev/null; echo $?)" 1
kill "$parent" 2> /dev/null; wait "$parent" 2> /dev/null

# 9. collect alone (the workflow's step for a job stopped from outside) copies the lists.
mkdir -p "$tmp/coll/work/out/doom-sim/mutants.out"
echo "crates/doom-sim/src/a.rs:1:1: replace x with caught" > "$tmp/coll/work/out/doom-sim/mutants.out/caught.txt"
"$here/mutants_shard.sh" collect "$tmp/coll/results" "$tmp/coll/work"; rc=$?
check "collect: exit 0" is "$rc" 0
check "collect: the list is copied" is "$(wc -l < "$tmp/coll/results/doom-sim.caught.txt")" 1

if [ "$fails" -ne 0 ]; then echo "$fails check(s) failed"; exit 1; fi
echo "all checks passed"
