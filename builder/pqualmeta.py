# Page number for each parsed quality (aligned with qall.json). The rulebook's Game Effect text is found but not
# stored: this repository ships no book text (the app shows "See <book> p.N" instead).
# Usage: python3 pqualmeta.py <flow folder>  -> qual_meta.json
import json, re, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pquals import is_heading
FLOW = sys.argv[1]
D = os.path.dirname(os.path.abspath(__file__))
OFFSET = 1          # printed page = PDF page - 1 for every book with qualities (cover page)
Q = json.load(open(os.path.join(D, 'qall.json')))
cache = {}
out = []
for q in Q:
    if q['src'] not in cache:
        cache[q['src']] = open(os.path.join(FLOW, q['src'] + '.txt')).read().split('\n')
    L = cache[q['src']]
    i = q['line']
    page = None
    for j in range(i, -1, -1):
        m = re.match(r'^=====PAGE (\d+)=====', L[j])
        if m: page = int(m.group(1)) - OFFSET; break
    eff = ''
    window = list(range(i, min(i + 30, len(L)))) + list(range(i - 1, max(i - 8, -1), -1))
    for n_, j in enumerate(window):
        if n_ and j > i and re.search(r'(Cost|Bonus):\s*\d', L[j]): break      # next quality starts
        m = re.search(r'Game Effects?:\s*(.*)', L[j], re.I)
        if m:
            parts = [m.group(1).strip()]
            for k in range(j + 1, min(j + 40, len(L))):
                t = L[k].strip()
                if not t or t.startswith(('•', '=====', '>')) or is_heading(t) or re.match(r'^[A-Z][A-Z /&//-]{6,}$', t): break
                if re.match(r'^(SHADOWRUN|\d+$)', t): continue
                parts.append(t)
            eff = ' '.join(parts)
            eff = re.sub(r'(\w)- (\w)', r'\1\2', eff)          # re-join hyphenated line breaks
            eff = re.sub(r'\s+', ' ', eff).strip()
            break
    if not eff:     # no 'Game Effect:' label (e.g. Sixth World Companion): use the text after the cost line
        parts = []
        for k in range(i + 1, min(i + 30, len(L))):
            t = L[k].strip()
            if not t:
                if parts: break
                continue
            if t.startswith('=====') or re.match(r'^(SHADOWRUN|[A-Z][A-Z /&’\'-]{6,}( //.*)?|\d+)$', t): continue
            if re.search(r'(Cost|Bonus):\s*\d', t) or (is_heading(t) and parts and parts[-1].endswith('.')): break
            parts.append(t)
        eff = re.sub(r'\s+', ' ', re.sub(r'(\w)- (\w)', r'\1\2', ' '.join(parts))).strip()
    out.append(dict(page=page))
json.dump(out, open(os.path.join(D, 'qual_meta.json'), 'w'), ensure_ascii=False, indent=0)
print(len(out), 'with page:', sum(1 for o in out if o['page']))
