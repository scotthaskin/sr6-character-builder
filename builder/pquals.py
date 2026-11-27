import re, sys, json, os
SMALL = {'of','the','a','an','and','or','to','in','on','for','with','vs','at','by','from'}
def is_heading(s):
    s = s.strip()
    if not (2 < len(s) <= 48) or s.endswith(('.', ',', ':', ';')) or s.startswith(('•', '=')): return False
    if not re.match(r"^[A-Z(][\w’'()\-/,&:!. ]+$", s): return False
    words = re.findall(r"[A-Za-z’']+", s)
    if not words or len(words) > 7: return False
    caps = sum(1 for w in words if w[0].isupper() or w.lower() in SMALL)
    return caps == len(words) and not s.isupper()
COST = re.compile(r"(Cost|Bonus):\s*(.+)")
def parse(path, src):
    L = open(path).read().split('\n')
    out = []
    last = -1
    for i, l in enumerate(L):
        m = COST.search(l)
        if not m or 'Karma' not in l and 'None' not in l and 'Varies' not in l and 'level' not in l: continue
        val = m.group(2)
        # continuation
        if not re.search(r'Karma|None|Varies', val) and i + 1 < len(L): val += ' ' + L[i+1]
        name = None
        for j in range(i - 1, max(last, i - 60), -1):
            s = L[j].strip()
            if s.startswith('=====PAGE') or not s: continue
            if COST.search(s): break
            if is_heading(s) and not re.match(r'^(Game Effect|Wireless|Positive Qualities|Negative Qualities|Qualities)$', s):
                # require prev line to be blank/page/sentence end (heading-ish)
                name = s; break
        last = i
        typ = 'Positive' if m.group(1) == 'Cost' else 'Negative'
        km = re.search(r'(\d+)\s*(?:to\s*(\d+)\s*)?Karma', val)
        karma = int(km.group(1)) if km else 0
        per = bool(re.search(r'per (level|rank|point)', val))
        lv = re.search(r'\((\d+)\s*(?:to|-|–)\s*(\d+)\)', name or '')
        out.append(dict(name=name, type=typ, karma=karma, per=per, raw=val.strip()[:60], src=src, line=i))
    return out
if __name__ == '__main__':
    res = []
    for p in sys.argv[2:]:
        res += parse(p, os.path.basename(p)[:-4])
    json.dump(res, open(sys.argv[1], 'w'), indent=0)
    for r in res: print(r['src'][:12], '|', r['name'], '|', r['type'], r['karma'], 'per' if r['per'] else '', '|', r['raw'])
