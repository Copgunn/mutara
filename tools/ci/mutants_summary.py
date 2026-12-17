#!/usr/bin/env python3
"""The Mutants workflow's summary (.github/workflows/mutants.yml).

    mutants_summary.py PLAN_DIR SHARDS_DIR SHARD_COUNT [SHARD_JOBS_RESULT]

PLAN_DIR holds the plan job's <group>.all.txt (every mutant of the diff); SHARDS_DIR holds one
folder mutants-shard-<k> per shard that uploaded, as tools/ci/mutants_shard.sh leaves it.
Prints the report as Markdown. A mutant counts as judged when some shard lists it as caught,
missed, timed out or unviable; every other planned mutant is "not judged" and is listed.

Exit status: 0 when every planned mutant was judged (missed mutants and timeouts are
findings, not failures); 1 when any was not judged, when the plan is absent, or when the
shards' lists and the plan disagree, so that a partial run cannot pass for a whole one.
"""
import collections
import pathlib
import sys

KINDS = ["caught", "missed", "timeout", "unviable"]


def read_lines(path):
    return [line.rstrip() for line in path.read_text().splitlines() if line.strip()]


def main(argv):
    if len(argv) not in (4, 5):
        print(__doc__, file=sys.stderr)
        return 64
    plan_dir, shards_dir, shard_count = pathlib.Path(argv[1]), pathlib.Path(argv[2]), int(argv[3])
    jobs_result = argv[4] if len(argv) == 5 else "unknown"
    problems = []

    plan_files = sorted(plan_dir.glob("*.all.txt")) if plan_dir.is_dir() else []
    planned = collections.Counter(line for f in plan_files for line in read_lines(f))
    if not plan_files:
        problems.append("the plan job's list of mutants is absent, so the number not judged is unknown")

    folders = {}
    for d in shards_dir.glob("mutants-shard-*") if shards_dir.is_dir() else []:
        folders[int(d.name.rsplit("-", 1)[1])] = d
    lines = {k: [] for k in KINDS}
    assigned = collections.Counter()
    rows = []
    for shard in range(shard_count):
        d = folders.get(shard)
        if d is None:
            rows.append((shard, None, None, "no results uploaded"))
            continue
        counts = []
        for k in KINDS:
            items = [line for f in sorted(d.glob(f"*.{k}.txt")) for line in read_lines(f)]
            lines[k] += items
            counts.append(len(items))
        given = [line for f in sorted(d.glob("*.assigned.txt")) for line in read_lines(f)]
        assigned.update(given)
        groups = d / "groups.txt"
        states = [line.split() for line in read_lines(groups)] if groups.is_file() else []
        notes = [f"{g} {s}" for g, s in states if s not in ("0", "2", "3")]
        if not states:
            notes.append("no group finished")
        rows.append((shard, counts, len(given), "; ".join(notes)))
    for shard in sorted(set(folders) - set(range(shard_count))):
        problems.append(f"results for shard {shard}, which is outside 0..{shard_count - 1}")

    judged = collections.Counter(line for k in KINDS for line in lines[k])
    twice = sorted(m for m, n in judged.items() if n > max(planned.get(m, 1), 1))
    stray = sorted(m for m in judged if plan_files and m not in planned)
    not_judged = sorted((planned - judged).elements())
    if not_judged:
        problems.append(f"{len(not_judged)} of {sum(planned.values())} mutants were not judged")
    if stray:
        problems.append(f"{len(stray)} judged mutants are not in the plan's list")
    if twice:
        problems.append(f"{len(twice)} mutants were judged more often than planned")
    if plan_files and len(folders) == shard_count and assigned != planned:
        problems.append("the shards' assigned lists together are not the plan's list")
    total_judged = sum(len(lines[k]) for k in KINDS)

    print("## Mutation testing (informational)\n")
    if problems:
        print("**INCOMPLETE RUN: " + "; ".join(problems) + ".** The figures below are partial.\n")
    else:
        print(f"Complete: all {sum(planned.values())} mutants of the diff were judged.\n")
    print("Judged by: doom-sim, doom-render and doom-sound mutants by their own crate's tests and doom-game's; doom-game mutants by doom-game's tests.\n")
    print(f"Shard jobs result: `{jobs_result}`; shards with results: {len(folders)} of {shard_count}.\n")
    print("| Planned | Judged | Caught | Missed | Timeout | Unviable | Not judged |")
    print("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    not_judged_cell = str(len(not_judged)) if plan_files else "unknown"
    planned_cell = str(sum(planned.values())) if plan_files else "unknown"
    print(f"| {planned_cell} | {total_judged} | " + " | ".join(str(len(lines[k])) for k in KINDS) + f" | {not_judged_cell} |\n")
    for k, title in (("missed", "Missed"), ("timeout", "Timeout")):
        print(f"### {title} ({len(lines[k])})\n")
        if lines[k]:
            print("```text\n" + "\n".join(sorted(lines[k])) + "\n```\n")
        else:
            print("None.\n")
    print(f"### Not judged ({not_judged_cell})\n")
    if not_judged:
        print("```text\n" + "\n".join(not_judged) + "\n```\n")
    elif plan_files:
        print("None.\n")
    else:
        print("Unknown: no plan.\n")
    for title, items in (("Judged but not planned", stray), ("Judged more than once", twice)):
        if items:
            print(f"### {title} ({len(items)})\n\n```text\n" + "\n".join(items) + "\n```\n")
    print("### Shards\n")
    print("| Shard | Assigned | Caught | Missed | Timeout | Unviable | Not judged | Note |")
    print("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |")
    for shard, counts, given, note in rows:
        if counts is None:
            print(f"| {shard}/{shard_count} | - | - | - | - | - | - | {note} |")
        else:
            print(f"| {shard}/{shard_count} | {given} | " + " | ".join(map(str, counts)) + f" | {given - sum(counts)} | {note} |")
    print("\nA missed or timed-out mutant is a finding to resolve, not a failure of this job; a mutant not judged makes this job fail. See docs/TESTING.md, Mutation testing.")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
