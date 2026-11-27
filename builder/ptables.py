import re, sys, json, subprocess, os
def layout(pdf):
    return subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')
STAT = {'TYPE','DV','ATTACK RATINGS','ATTACK RATING','AVAIL','AVAILABILITY','COST','PRICE','RATING','ESSENCE','ESS','CAPACITY','MODES','AMMO',
        'HAND','HANDLING','ACCEL','SPEED INTERVAL','TOP SPEED','BODY','ARMOR','PILOT','SENSOR','SEATS','DEVICE RATING','DEFENSE RATING',
        'ATTRIBUTES (D/F)','ATTRIBUTES (A/S)','PROGRAMS','SLOTS','DV GZ','BLAST','DR','MOUNT','CONCEAL','SKILL','REACH'}
def cells(seg):
    return [c for c in re.split(r'\s{2,}', seg.strip()) if c]
def headers_in(line):
    out = []; start = 0
    for m in re.finditer(r'\b(COST|PRICE)\b', line):
        seg = line[start:m.end()]
        mm = re.search(r'[A-Z][A-Z]', seg)
        if mm: out.append((start + mm.start(), m.end()))
        start = m.end()
    return out
def valrow(c):
    s = ' '.join(c)
    return bool(re.search(r'\d', s)) and (('¥' in s) or re.search(r'Rating|\d,\d{3}|\d+\s*$', s))
def isheader(l):
    if not re.search(r'\b(COST|PRICE)\b', l): return False
    caps = re.findall(r'\b[A-Z]{2,}\b', l)
    lows = re.findall(r'\b[a-z]{4,}\b', re.sub(r'\(.*?\)', '', l))
    return len(caps) >= 3 and len(lows) <= 2
def parse(pdf, src):
    L = layout(pdf); recs = []
    for i, l in enumerate(L):
        if not isheader(l): continue
        for (a, b) in headers_in(l):
            labels = cells(l[a:b])
            if len(labels) < 2: continue
            hasname = labels[0] not in STAT
            lo, hi = max(0, a - 3), b + 16
            title = None
            for k in range(i - 1, max(i - 4, -1), -1):
                t = L[k][lo:hi].strip()
                if t and re.match(r'^[a-z][a-z0-9 ,/&()\-’\'.]+$', t): title = t; break
            if hasname:
                pend = ''; miss = 0
                for j in range(i + 1, min(i + 70, len(L))):
                    if isheader(L[j][lo:hi]): break
                    c = cells(L[j][max(0, a - 12):hi])
                    if not c: continue
                    if len(c) >= len(labels) - 1 and valrow(c):
                        if len(c) == len(labels) - 1 and pend: c = [pend] + c
                        elif pend and len(c) == len(labels): c[0] = pend + ' ' + c[0]
                        recs.append(dict(src=src, line=j, title=title, hdr=labels, cells=c)); pend = ''; miss = 0
                    elif len(c) == 1 and len(c[0]) < 40 and not c[0].endswith('.') and not c[0].startswith(('*', '†', '>')):
                        pend = (pend + ' ' + c[0]).strip() if pend else c[0]
                    else:
                        miss += 1
                        if miss > 4: break
            else:
                name = title
                if not name:
                    for k in range(i - 1, max(i - 5, -1), -1):
                        seg = L[k][max(0, a - 30):hi]
                        parts = [p for p in re.split(r'\s{2,}', seg.strip()) if p]
                        if parts:
                            # choose the part closest to header start
                            best = None; pos = 0
                            for p in parts:
                                idx = seg.find(p, pos); pos = idx + len(p)
                                if best is None or abs((max(0, a - 30) + idx) - a) < best[0]: best = (abs((max(0, a - 30) + idx) - a), p)
                            name = best[1]; break
                for j in range(i + 1, min(i + 4, len(L))):
                    c = cells(L[j][lo:hi])
                    if c and len(c) >= len(labels) - 1:
                        recs.append(dict(src=src, line=j, title=title, hdr=['NAME'] + labels, cells=[name] + c)); break
    return recs
if __name__ == '__main__':
    out = sys.argv[1]; R = []
    for p in sys.argv[2:]:
        R += parse(p, os.path.basename(p).replace('Shadowrun 6E - ', '')[:-4])
    json.dump(R, open(out, 'w'), ensure_ascii=False)
    from collections import Counter
    print(Counter(r['src'] for r in R))
