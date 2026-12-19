#!/usr/bin/env python3
"""Counts of what in the repository is keyed on a simulation policy (a "wire"), for docs/FOLD_INVESTIGATION.md.

Reads tracked files only (git ls-files); builds and runs nothing and needs no IWAD. Every table the note quotes from
this tool is printed by one section below:

    python3 tools/fold_census.py                 # every section
    python3 tools/fold_census.py policies sites  # the sections named: policies sites variants lines labels reference

Test code is a file named *_tests.rs or *_test.rs, a file under a tests/, examples/, fuzz/ or tools/ folder, a file
declared by a `#[cfg(test)] mod name;`, the files those declare, and inside any other file the item that follows a
`#[cfg(test)]` attribute (a mod, fn, impl, enum or use). Everything else is production code. A `#[cfg(test)]` on a
single statement is not subtracted.
"""
import collections, functools, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REGISTRY = 'crates/doom-sim/src/original_registry.rs'
LIB = 'crates/doom-sim/src/lib.rs'
TRACKED = [f for f in subprocess.check_output(['git', 'ls-files'], cwd=ROOT, text=True).split('\n') if f]
RUST = [f for f in TRACKED if f.endswith('.rs')]
ITEM = re.compile(r'(?:pub(?:\([^)]*\))?\s+)?(mod|fn|impl|enum|thread_local|use)\b')
# A wire or milestone label in a file name: wire33, m3h9c, m6a2, audit1, episode1_v2, dsim49, dses6, e1m1, e2m4 ...
LABEL = re.compile(r'(?:^|[_\-.])(wire\d+|m\d[a-z]\d*[a-z]?\d*|m\d+[a-z]\d*|audit\d+|episode[12]_v\d|dsim\d+|dses\d*|'
                   r'ddsp\d+|dsnd\d+|e1m1|e2m\d|episode\d)(?=[_\-.]|$)')


@functools.lru_cache(None)
def lines_of(path):
    with open(os.path.join(ROOT, path), errors='replace') as f:
        return f.read().split('\n')


@functools.lru_cache(None)
def test_regions(path):
    """[(first line, last line, the item's first line)] of every item that follows a #[cfg(test)] attribute."""
    text, out, i = lines_of(path), [], 0
    while i < len(text):
        if re.match(r'\s*#\[cfg\(test\)\]', text[i]):
            j = i + 1
            while j < len(text) and (text[j].strip().startswith('#[') or not text[j].strip()):
                j += 1
            if j < len(text):
                if re.search(r';\s*$', text[j]) and '{' not in text[j]:
                    out.append((i + 1, j + 1, text[j].strip()))
                else:
                    depth, k, opened = 0, j, False
                    while k < len(text):
                        depth += text[k].count('{') - text[k].count('}')
                        opened = opened or '{' in text[k]
                        if opened and depth <= 0:
                            break
                        k += 1
                    out.append((i + 1, k + 1, text[j].strip()))
                    i = k
        i += 1
    return out


def test_path(path):
    base = os.path.basename(path)
    return (base.endswith(('_tests.rs', '_test.rs')) or base == 'test_support.rs' or '/tests/' in path
            or '/examples/' in path or path.startswith(('fuzz/', 'tools/', 'tests/')))


@functools.lru_cache(None)
def test_files():
    """Files that are test code as a whole: by path, or declared (directly or not) by a #[cfg(test)] mod."""
    tracked, found = set(RUST), set()
    for path in RUST:
        folder, stem = os.path.dirname(path), os.path.basename(path)[:-3]
        for _, _, item in test_regions(path):
            m = re.match(r'(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', item)
            if m:
                names = [f'{folder}/{m[1]}.rs', f'{folder}/{m[1]}/mod.rs']
                if stem not in ('lib', 'mod', 'main'):
                    names += [f'{folder}/{stem}/{m[1]}.rs', f'{folder}/{stem}/{m[1]}/mod.rs']
                found.update(n for n in names if n in tracked)
    grew = True
    while grew:
        grew = False
        for path in list(found):
            folder, stem = os.path.dirname(path), os.path.basename(path)[:-3]
            for line in lines_of(path):
                m = re.match(r'\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', line)
                if m:
                    for n in (f'{folder}/{m[1]}.rs', f'{folder}/{stem}/{m[1]}.rs', f'{folder}/{m[1]}/mod.rs'):
                        if n in tracked and n not in found:
                            found.add(n)
                            grew = True
    return found | {f for f in RUST if test_path(f)}


def is_test(path, line):
    return path in test_files() or any(a <= line <= b and ITEM.match(item) for a, b, item in test_regions(path))


def code_lines(path):
    """(line number, text without a trailing comment) of every line that is not a comment line."""
    for n, line in enumerate(lines_of(path), 1):
        if not line.strip().startswith('//'):
            yield n, re.sub(r'//.*$', '', line)


def wires():
    """({variant: wire id}, {variant: line}, {predicate: (sorted wire ids, line)}) read from the registry."""
    text = lines_of(REGISTRY)
    start = next(i for i, l in enumerate(text) if l.startswith('pub enum OriginalExecutionProfile'))
    end = next(i for i in range(start, len(text)) if text[i] == '}')
    at = {m[1]: i + 1 for i in range(start, end) if (m := re.match(r'    ([A-Z]\w+),$', text[i]))}
    ids = {}
    for line in text[end:]:
        m = re.match(r'\s+Self::(\w+) => (\d+),', line)
        if m and m[1] in at and m[1] not in ids:
            ids[m[1]] = int(m[2])
    preds, i = {}, 0
    while i < len(text):
        m = re.match(r'    pub\(crate\) const fn (has_\w+)\(self\) -> bool \{', text[i])
        if m:
            depth, j, body = 0, i, []
            while True:
                body.append(text[j])
                depth += text[j].count('{') - text[j].count('}')
                if depth == 0:
                    break
                j += 1
            preds[m[1]] = (sorted(ids[v] for v in set(re.findall(r'Self::(\w+)', '\n'.join(body))) if v in ids), i + 1)
            i = j
        i += 1
    if 'has_weapon_pack' in preds:  # defined as has_player_weapons without the pistol policy (wire 7)
        preds['has_weapon_pack'] = (sorted(set(preds['has_player_weapons'][0]) - {7}), preds['has_weapon_pack'][1])
    return ids, at, preds


def legacy_predicates():
    return [m[1] for l in lines_of(LIB) if (m := re.match(r'\s*pub\(crate\) const fn (uses_\w+)', l))]


def predicate_sites():
    """{predicate: [(file, line, is test)]} of every call outside the predicates' own definition lines."""
    names = set(wires()[2]) | set(legacy_predicates())
    sites = collections.defaultdict(list)
    for path in RUST:
        for n, code in code_lines(path):
            if path in (REGISTRY, LIB) and re.match(r'\s*pub\(crate\) const fn', code):
                continue
            for m in re.finditer(r'\b(has_\w+|uses_\w+)\s*\(', code):
                if m[1] in names:
                    sites[m[1]].append((path, n, is_test(path, n)))
    return sites


def section_policies():
    ids, at, preds = wires()
    first = collections.defaultdict(list)
    for name, (members, _) in preds.items():
        first[members[0]].append(name)
    suffixes = sum(1 for members, _ in preds.values() if members == list(range(members[0], len(ids) + 1)))
    print(f'policies: {len(ids)}; has_* predicates: {len(preds)}, of which {suffixes} hold for exactly "this wire and '
          f'every later one"; uses_* predicates: {len(legacy_predicates())}')
    print('| wire | variant | registry line | predicates it is the first member of |')
    print('| ---: | --- | ---: | --- |')
    for variant, wire in sorted(ids.items(), key=lambda kv: kv[1]):
        print(f'| {wire} | {variant} | {at[variant]} | {", ".join(sorted(first[wire])) or "none"} |')


def section_sites():
    _, _, preds = wires()
    sites = predicate_sites()
    per_wire, files = collections.Counter(), set()
    print('| predicate | first wire | production call sites | test call sites |')
    print('| --- | ---: | ---: | ---: |')
    total = {'has': [0, 0], 'uses': [0, 0]}
    for name in sorted(preds, key=lambda n: (preds[n][0][0], n)) + legacy_predicates():
        prod = [s for s in sites[name] if not s[2]]
        test = len(sites[name]) - len(prod)
        wire = preds[name][0][0] if name in preds else '-'
        print(f'| {name} | {wire} | {len(prod)} | {test} |')
        kind = 'has' if name in preds else 'uses'
        total[kind][0] += len(prod)
        total[kind][1] += test
        files.update(s[0] for s in prod)
        if name in preds:
            per_wire[wire] += len(prod)
    for kind in ('has', 'uses'):
        print(f'{kind}_* call sites: production {total[kind][0]}, test {total[kind][1]}')
    print(f'production files with a call: {len(files)}; outside crates/doom-sim: '
          f'{sum(1 for f in files if not f.startswith("crates/doom-sim/"))}')
    print('production has_* call sites by the wire that introduced the predicate: '
          + ', '.join(f'{w}: {n}' for w, n in sorted(per_wire.items())))


def section_variants():
    patterns = {'OriginalExecutionProfile::X': r'OriginalExecutionProfile::[A-Z]\w+',
                'Profile::X': r'(?<![A-Za-z])Profile::[A-Z]\w+', 'Configuration::X': r'(?<![A-Za-z])Configuration::[A-Z]\w+',
                'SessionConfig::X': r'SessionConfig::[A-Z]\w+', 'ChainMode::X': r'ChainMode::[A-Z]\w+',
                'Layout::X': r'(?<![A-Za-z])Layout::[A-Z]\w+'}
    text = lines_of(REGISTRY)
    registry_end = next(i for i, l in enumerate(text) if 'const fn has_' in l)       # the enum, wire_id, context_schema
    lib_end = max(i for i, l in enumerate(lines_of(LIB)) if 'const fn uses_' in l) + 12  # the enum and its predicates
    counts = {k: [0, 0] for k in patterns}
    for path in RUST:
        for n, code in code_lines(path):
            for key, pattern in patterns.items():
                found = len(re.findall(pattern, code))
                if not found or (key.startswith('Original') and path == REGISTRY and n <= registry_end) \
                        or (key == 'Profile::X' and path == LIB and n <= lib_end):
                    continue
                counts[key][is_test(path, n)] += found
    print('| reference (outside the enum\'s own definition) | production | test |')
    print('| --- | ---: | ---: |')
    for key, (prod, test) in counts.items():
        print(f'| {key} | {prod} | {test} |')


def section_lines():
    totals = collections.defaultdict(lambda: [0, 0])
    for path in RUST:
        text = lines_of(path)
        count = len(text) - (1 if text and text[-1] == '' else 0)
        top = path.split('/')[1] if path.startswith('crates/') else path.split('/')[0] + '/'
        if path in test_files():
            totals[top][1] += count
        else:
            inside = sum(b - a + 1 for a, b, item in test_regions(path) if ITEM.match(item))
            totals[top][0] += count - inside
            totals[top][1] += inside
    print('| crate or folder | production lines | test lines |')
    print('| --- | ---: | ---: |')
    for top, (prod, test) in sorted(totals.items()):
        print(f'| {top} | {prod:,} | {test:,} |')
    print(f'| total | {sum(v[0] for v in totals.values()):,} | {sum(v[1] for v in totals.values()):,} |')


def line_count(path):
    with open(os.path.join(ROOT, path), 'rb') as f:
        data = f.read()
    return data.count(b'\n') + (0 if data.endswith(b'\n') or not data else 1)


def section_labels():
    groups = collections.defaultdict(lambda: [0, 0, 0, 0])   # files, lines, files without wire33 in the name, lines
    for path in TRACKED:
        top = path.split('/')[0]
        if top not in ('crates', 'fuzz', 'tests', 'tools') or path.startswith('tests/reference/'):
            continue
        if not LABEL.search(os.path.basename(path)):
            continue
        if path.startswith('tools/reference/'):
            key = 'tools/reference'
        elif top == 'crates':
            key = 'crates: tests, examples' if path in test_files() or not path.endswith('.rs') else 'crates: production'
        else:
            key = {'fuzz': 'fuzz', 'tests': 'tests/support', 'tools': 'tools (outside tools/reference)'}[top]
        n = line_count(path)
        g = groups[key]
        g[0] += 1
        g[1] += n
        if 'wire33' not in os.path.basename(path):
            g[2] += 1
            g[3] += n
    print('| files whose name carries a wire or milestone label | files | lines | without wire33: files | lines |')
    print('| --- | ---: | ---: | ---: | ---: |')
    for key, g in sorted(groups.items()):
        print(f'| {key} | {g[0]} | {g[1]:,} | {g[2]} | {g[3]:,} |')
    print(f'| total | {sum(g[0] for g in groups.values())} | {sum(g[1] for g in groups.values()):,} | '
          f'{sum(g[2] for g in groups.values())} | {sum(g[3] for g in groups.values()):,} |')


def section_reference():
    classes = [('m3a to m3f (the profiles before the wires)', r'm3[a-f]'), ('m3g, m3h (wires 2 to 22)', r'm3[gh]'),
               ('m4, m5', r'm[45]'), ('m6, m7', r'm[67]'), ('wire27 to wire33', r'wire\d'),
               ('e1m, e2m, e2, episode2, audit1, shadow, overshoot', r'(e[12]m\d|e2_|episode2|audit1|shadow|overshoot)')]
    totals = collections.defaultdict(lambda: [0, 0])
    for path in TRACKED:
        if not path.startswith('tests/reference/'):
            continue
        name = path.split('/')[2]
        key = next((label for label, pattern in classes if re.match(pattern, name)), 'everything else')
        totals[key][0] += 1
        totals[key][1] += os.path.getsize(os.path.join(ROOT, path))
    files, size = sum(v[0] for v in totals.values()), sum(v[1] for v in totals.values())
    print('| tests/reference, by the start of the name | files | bytes | share of bytes |')
    print('| --- | ---: | ---: | ---: |')
    for key in [label for label, _ in classes] + ['everything else']:
        print(f'| {key} | {totals[key][0]:,} | {totals[key][1]:,} | {100 * totals[key][1] / size:.1f}% |')
    print(f'| total | {files:,} | {size:,} | 100.0% |')


SECTIONS = {'policies': section_policies, 'sites': section_sites, 'variants': section_variants, 'lines': section_lines,
            'labels': section_labels, 'reference': section_reference}

if __name__ == '__main__':
    chosen = sys.argv[1:] or list(SECTIONS)
    unknown = [name for name in chosen if name not in SECTIONS]
    if unknown:
        sys.exit(f'unknown section {unknown[0]}: one of {", ".join(SECTIONS)}')
    for name in chosen:
        print(f'## {name}')
        SECTIONS[name]()
        print()
