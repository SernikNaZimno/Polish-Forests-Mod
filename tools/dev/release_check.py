#!/usr/bin/env python3
"""Release checks of step HG1 (docs/06-wersja-1-0.md): the game log (S-7) and the release jar (S-9).

Usage:
  python tools/dev/release_check.py log <latest.log> [--conditional] [--allowlist <file>]
      Lists the WARN and ERROR entries of a game log that tools/dev/log-allowlist.txt does not allow, grouped with
      counts (numbers folded to N). Exit 1 when there is any. --conditional also accepts the "cond" section.
  python tools/dev/release_check.py jar <file.jar | file.mrpack> [...]
      Fails when the mod jar (or the polishforests jar inside a .mrpack) carries the game tests: classes or resources of
      src/gametest (package pl.polishforests.gametest, the mod polishforests-gametest) or a gametest entrypoint in
      fabric.mod.json. Exit 1 on a finding.

No game and no Gradle: the files come from a run of INT (ui gametest log, build/libs, build/distributions).
"""
import io
import json
import re
import sys
import zipfile
from collections import Counter
from pathlib import Path

ALLOWLIST = Path(__file__).with_name('log-allowlist.txt')
SECTIONS = ('dev', 'env', 'vanilla', 'cond')
# "[22:44:11] [main/WARN] (FabricLoader/Mixin) message"
HEADER = re.compile(r'^\[[0-9:.]+\] \[(?P<thread>[^\]]*)/(?P<level>[A-Z]+)\] (?P<rest>.*)$')


def load_allowlist(path, conditional):
    rules = []
    for n, line in enumerate(Path(path).read_text(encoding='utf-8').splitlines(), 1):
        if not line.strip() or line.lstrip().startswith('#'):
            continue
        body = line.split('  ## ', 1)[0].rstrip()
        section, _, regex = body.partition(' ')
        if section not in SECTIONS or not regex.strip():
            raise SystemExit(f'{path}:{n}: expected "<{"|".join(SECTIONS)}> <regex>  ## <reason>"')
        if section == 'cond' and not conditional:
            continue
        rules.append((section, re.compile(regex.strip())))
    return rules


def entries(text):
    """(level, "(logger) message", continuation lines) of every log entry."""
    current = None
    for line in text.splitlines():
        m = HEADER.match(line)
        if m:
            if current:
                yield current
            current = [m.group('level'), m.group('rest'), []]
        elif current:
            current[2].append(line)
    if current:
        yield current


def check_log(path, conditional, allowlist):
    rules = load_allowlist(allowlist, conditional)
    text = Path(path).read_text(encoding='utf-8', errors='replace')
    allowed = Counter()
    unexpected = Counter()
    for level, rest, more in entries(text):
        if level not in ('WARN', 'ERROR'):
            continue
        rule = next((s for s, r in rules if r.search(rest)), None)
        if rule:
            allowed[rule] += 1
            continue
        # An entry with an empty message (a multi-line warning) is shown with its first continuation line.
        detail = rest + ' ' + more[0].strip() if more and not rest.split(') ', 1)[-1].strip() else rest
        unexpected[f'{level} ' + re.sub(r'\d+', 'N', detail)[:220]] += 1
    print(f'{path}: allowed ' + (', '.join(f'{s} {allowed[s]}' for s in SECTIONS if allowed[s]) or 'none'))
    if unexpected:
        print(f'{sum(unexpected.values())} unexpected WARN/ERROR entries ({len(unexpected)} kinds):')
        for line, count in unexpected.most_common():
            print(f'  {count:5d}  {line}')
        return 1
    print('no unexpected WARN/ERROR entries')
    return 0


GAMETEST_ENTRY = re.compile(r'(^|/)pl/polishforests/gametest/|polishforests-gametest|(^|/)gametest/', re.IGNORECASE)


def jar_findings(name, data):
    findings = []
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        names = z.namelist()
        findings += [f'{name}: {n}' for n in names if GAMETEST_ENTRY.search(n)]
        if 'fabric.mod.json' not in names:
            return findings + [f'{name}: no fabric.mod.json']
        meta = json.loads(z.read('fabric.mod.json').decode('utf-8'))
        if meta.get('id') != 'polishforests':
            findings.append(f'{name}: fabric.mod.json id {meta.get("id")!r}, expected polishforests')
        for key in meta.get('entrypoints', {}):
            if 'gametest' in key:
                findings.append(f'{name}: entrypoint {key} in fabric.mod.json')
        print(f'{name}: {len(names)} entries, version {meta.get("version")}')
    return findings


def check_jar(paths):
    findings = []
    for p in paths:
        data = Path(p).read_bytes()
        if p.endswith('.mrpack'):
            with zipfile.ZipFile(io.BytesIO(data)) as pack:
                jars = [n for n in pack.namelist() if re.search(r'(^|/)polishforests-[^/]*\.jar$', n)]
                if not jars:
                    findings.append(f'{p}: no polishforests jar inside')
                for n in jars:
                    findings += jar_findings(f'{p}!{n}', pack.read(n))
        else:
            findings += jar_findings(p, data)
    for f in findings:
        print('FOUND ' + f)
    print('jar check: ' + ('FAIL' if findings else 'OK, no game test classes or entrypoints'))
    return 1 if findings else 0


def main(argv):
    if len(argv) < 2 or argv[0] not in ('log', 'jar'):
        print(__doc__)
        return 2
    if argv[0] == 'jar':
        return check_jar(argv[1:])
    allowlist = ALLOWLIST
    if '--allowlist' in argv:
        allowlist = argv[argv.index('--allowlist') + 1]
    return check_log(argv[1], '--conditional' in argv, allowlist)


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
