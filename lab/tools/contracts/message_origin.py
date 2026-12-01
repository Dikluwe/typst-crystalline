"""For each English invented message, find in its origin commit a removed
Portuguese diagnostic that talks about the same thing (shared identifiers)."""
import collections, json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

REPO = '/repos/Antigravity/typst-crystalline'
CATALOG = REPO + '/lab/results/construction/diagnostics/message-catalog-2026-12-01/messages.json'
m = [x for x in json.load(open(CATALOG))['messages']
     if x['class'] == 'invented' and not x['portuguese']]
PT = re.compile(r'[ãõçáéíóúâêô]|\b(não|recebeu|espera|requer|exige|deve|inválid|suporta|argumento)\b', re.I)
DIAG = re.compile(r'SourceDiagnostic|err\(|format!|fail\(|with_hint|"\s*,?$')
STOP = set('the a an of to in is be must for and or with not found expected value argument '
           'requires required cannot only one at as by this that are'.split())
SHOW = {}


def idents(text):
    words = re.findall(r'[A-Za-z_][A-Za-z0-9_.\-]*', text)
    out = set()
    for w in words:
        w = w.lower().strip('.-')
        if len(w) >= 3 and w not in STOP:
            out.add(w)
    return out


def probe(x):
    frag = max(x['text'].split('\x00'), key=len).strip()[:60]
    if len(frag) < 8:
        return x, 'short', None, None
    log = subprocess.run(['git', 'log', '--format=%h', '-S', frag, '--', '01_core/src'],
                         cwd=REPO, capture_output=True, text=True).stdout.split()
    if not log:
        return x, 'unknown', None, None
    first = log[-1]
    if first not in SHOW:
        SHOW[first] = subprocess.run(['git', 'show', '--format=', first, '--', '01_core/src'],
                                     cwd=REPO, capture_output=True, text=True).stdout
    removed = [l[1:].strip() for l in SHOW[first].split('\n')
               if l.startswith('-') and not l.startswith('---') and '"' in l
               and PT.search(l) and DIAG.search(l)]
    mine = idents(x['text'])
    best, score = None, 0
    for line in removed:
        lit = ' '.join(re.findall(r'"((?:[^"\\]|\\.)*)"', line))
        common = mine & idents(lit)
        # A shared function or field name (with a dot or a hyphen) counts double.
        s = len(common) + sum(1 for c in common if '.' in c or '-' in c or '(' in c)
        if s > score:
            best, score = lit, s
    kind = 'translated' if score >= 2 else ('pt-elsewhere' if removed else 'born-english')
    return x, kind, first, best


with ThreadPoolExecutor(8) as ex:
    res = list(ex.map(probe, m))
print(dict(collections.Counter(k for _, k, _, _ in res)))
json.dump([(x['owner'], x['text'], k, h, b) for x, k, h, b in res], open(sys.argv[1], 'w'), ensure_ascii=False)
