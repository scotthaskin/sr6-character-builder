import re, sys, json, os
sys.path.insert(0, sys.path[0])
from pquals import is_heading
def powers(path, src):
    L = open(path).read().split('\n'); out = []
    for i, l in enumerate(L):
        m = re.search(r'Cost:\s*(.*?PP.*)$', l.strip())
        if not m: continue
        val = m.group(1)
        name = None
        for j in range(i - 1, max(i - 25, -1), -1):
            t = L[j].strip()
            if not t or t.startswith('====='): continue
            if re.search(r'Cost:|Activation:', t): break
            if is_heading(t): name = t; break
        pp = re.search(r'([\d.]+)\s*PP', val)
        lvl = 'per level' in val
        mx = re.search(r'max(?:imum)?\.?\s*(?:of\s*)?(\d+)', val)
        out.append(dict(name=name, pp=float(pp.group(1)) if pp else None, lvl=lvl, raw=val[:70], src=src, line=i))
    return out
def forms(path, src):
    L = open(path).read().split('\n'); out = []
    for i, l in enumerate(L):
        if not re.match(r'^FADE VALUE\s+DURATION', l.strip(), re.I): continue
        vals = None
        for j in range(i + 1, min(i + 4, len(L))):
            t = L[j].strip()
            if t: vals = re.split(r'\s+', t); break
        name = None
        for j in range(i - 1, max(i - 6, -1), -1):
            t = L[j].strip()
            if not t or t.startswith('====='): continue
            name = t; break
        out.append(dict(name=name, vals=vals, src=src, line=i))
    return out
if __name__ == '__main__':
    b = sys.argv[1]
    P = []
    for f in ['Core Rulebook (City Edition - Hong Kong)', 'Street Wyrd', 'Deadly Arts']:
        P += powers(f'{b}/flow/{f}.txt', f)
    C = []
    for f in ['Core Rulebook (City Edition - Hong Kong)', 'Hack and Slash']:
        C += forms(f'{b}/flow/{f}.txt', f)
    json.dump(dict(powers=P, forms=C), open(f'{b}/pc.json', 'w'))
    for p in P: print('P', p['src'][:10], '|', p['name'], '|', p['pp'], 'lvl' if p['lvl'] else '', '|', p['raw'])
    for c in C: print('C', c['src'][:10], '|', c['name'], '|', c['vals'])
