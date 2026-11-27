import re, sys, json
sys.path.insert(0, sys.path[0])
from pquals import is_heading
SEC = re.compile(r'^(Combat|Detection|Health|Illusion|Manipulation|Blood|Focus|Environmental)\s+Spells$', re.I)
VAL0 = re.compile(r'^(LOS ?\(A\)|LOS|Touch|T|Self|Special|S)\b')
def parse(path, src):
    L = open(path).read().split('\n')
    out = []; sec = None
    for i, l in enumerate(L):
        s = l.strip()
        m = SEC.match(s)
        if m: sec = m.group(1).title(); continue
        if not re.match(r'^RANGE\s+TYPE\s+DURATION(\s+DV)?\b', s, re.I): continue
        hdr = re.split(r'\s{2,}|\s(?=[A-Z]{2,})', s)
        vals = None
        for j in range(i + 1, min(i + 4, len(L))):
            t = L[j].strip()
            if t and VAL0.match(t):
                vals = [x for x in re.split(r'\s{2,}', t) if x]
                if len(vals) < 4:
                    vals = re.split(r'\s+', t)
                    # re-merge "LOS (A)"
                    if len(vals) > 1 and vals[1] == '(A)': vals = [vals[0] + ' (A)'] + vals[2:]
                break
        cat = name = None
        for j in range(i - 1, max(i - 8, -1), -1):
            t = L[j].strip()
            if not t or t.startswith('====='): continue
            if cat is None and t.startswith('(') and t.endswith(')'): cat = t[1:-1]; continue
            if is_heading(t) or re.match(r'^[A-Z][\w’\'\- /!]+$', t) and len(t) < 40:
                name = t; break
            break
        if vals: out.append(dict(name=name, sec=sec, cat=cat, vals=vals, src=src, line=i))
    return out
if __name__ == '__main__':
    import os
    res = []
    for p in sys.argv[2:]: res += parse(p, os.path.basename(p)[:-4])
    json.dump(res, open(sys.argv[1], 'w'))
    for r in res: print(r['src'][:10], '|', r['name'], '|', r['sec'], '|', r['cat'], '|', r['vals'])
