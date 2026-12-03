#!/usr/bin/env python3
"""Look up a diagnostic message key (ADR-0133).

    message_key.py <Key|substring>

The key name is the link between code and text. For every key whose name equals
or contains the argument (case-insensitive), print its English and pt-BR text,
its arity, its origin (a key absent from `origin` is vanilla text) and the
`file:line` sites that use `MessageKey::<Key>`.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LOCALES = ROOT / '02_shell' / 'locales'
SOURCE_RESULT = ROOT / '01_core' / 'src' / 'entities' / 'source_result.rs'
LAYERS = ['01_core', '02_shell', '03_infra', '04_wiring']


def declared_keys():
    text = SOURCE_RESULT.read_text(encoding='utf-8')
    body = text[text.index('message_keys! {') + len('message_keys! {'):]
    body = body[:body.index('\n}\n')]
    return re.findall(r'^\s*([A-Za-z0-9_]+),\s*$', body, re.M)


def sites(key):
    pattern = rf'MessageKey::{key}\b'
    found = subprocess.run(
        ['grep', '-rnE', '--include=*.rs', pattern, *LAYERS],
        cwd=ROOT, capture_output=True, text=True,
    ).stdout.splitlines()
    result = []
    for line in found:
        path, number, _ = line.split(':', 2)
        result.append(f'{path}:{number}')
    return result


def main(argv):
    if len(argv) != 2:
        print(__doc__)
        return 2
    needle = argv[1].lower()
    en = json.loads((LOCALES / 'en.json').read_text(encoding='utf-8'))
    pt = json.loads((LOCALES / 'pt-BR.json').read_text(encoding='utf-8'))
    keys = declared_keys()
    exact = [key for key in keys if key.lower() == needle]
    matches = exact or [key for key in keys if needle in key.lower()]
    if not matches:
        print(f'no message key matches {argv[1]!r}')
        return 1
    for key in matches:
        origin = en.get('origin', {}).get(key)
        print(key)
        print(f"  en:     {en['messages'].get(key, '(missing)')}")
        print(f"  pt-BR:  {pt['messages'].get(key, '(missing: falls back to en)')}")
        print(f"  arity:  {en['arity'].get(key, '(missing)')}")
        if origin:
            print(f"  origin: {origin['kind']}: {origin['reason']}")
        else:
            print('  origin: vanilla text')
        uses = sites(key)
        print(f'  sites:  {len(uses)}')
        for site in uses:
            print(f'    {site}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
