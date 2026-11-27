import re, sys, json, subprocess, os
def parse(pdf, src):
    L = subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')
    out = []; seen = set()
    for i, l in enumerate(L):
        mm = re.match(r'^\s*(GROUNDCRAFT|AIRCRAFT|WATERCRAFT|DRONES?)\s+HANDL', l)
        if mm:
            for j in range(i + 1, min(i + 3, len(L))):
                t = re.split(r'\s{2,}', L[j].strip())
                if len(t) >= 11 and t[-1 if t[-1].endswith('¥') else -2].endswith('¥'):
                    if not t[-1].endswith('¥'): t = t[:-1]
                    out.append(dict(src=src, name=t[0], type=mm.group(1).lower(), stats=t[1:-2], avail=t[-2], cost=t[-1])); break
            continue
        for m in re.finditer(r'\bHAND(L)?\b\s+ACC', l):
            h = m.start()
            val = None
            for j in range(i + 1, min(i + 8, len(L))):
                seg = L[j][max(0, h - 4):h + 75]
                t = seg.split()
                if len(t) >= 9 and re.match(r'^\d+(/\d+)?$', t[0]) and re.search(r'¥$', seg.strip()):
                    val = t; vline = j; break
            if not val:
                # two-part layout (Deadly Arts): HAND..PILOT row, then SENSOR SEAT AVAIL COST row
                a = b = None
                for j in range(i + 1, min(i + 4, len(L))):
                    t = L[j][max(0, h - 4):h + 75].split()
                    if len(t) >= 6 and re.match(r'^\d+(/\d+)?$', t[0]): a = t[:7]; break
                for j in range(i + 1, min(i + 9, len(L))):
                    seg = L[j][max(0, h - 4):h + 90]
                    if 'SENSOR' in seg:
                        for k in range(j + 1, min(j + 3, len(L))):
                            t = L[k][max(0, h - 4):h + 90].split()
                            if t and t[-1].endswith('¥'): b = t; break
                        break
                if a and b: val = a + b
                else: continue
            name = typ = None
            for k in range(i - 1, max(i - 9, -1), -1):
                seg = L[k][max(0, h - 6):h + 60].strip()
                seg = re.split(r'\s{3,}', seg)[0] if seg else seg
                if not seg: continue
                if typ is None and re.match(r'^\(.+\)$', seg): typ = seg[1:-1]; continue
                if re.match(r'^[A-Z0-9][\w\-’\'&. /“”"]+$', seg) and typ is None and k == i - 1 and not re.match(r'^(SPD|INT|TOP|HAND)', seg):
                    name = seg; break
                if typ is not None and re.match(r'^[A-Z0-9][\w\-’\'&. /“”"]+$', seg) and not re.match(r'^(SPD|INT|TOP|HAND)', seg):
                    name = seg; break
            if not name or (name, val[-1]) in seen: continue
            seen.add((name, val[-1]))
            cost = val[-1]; avail = val[-2]
            out.append(dict(src=src, name=name, type=typ, stats=val[:-2], avail=avail, cost=cost))
    return out
if __name__ == '__main__':
    R = []
    for p in sys.argv[2:]: R += parse(p, os.path.basename(p).replace('Shadowrun 6E - ', '')[:-4])
    json.dump(R, open(sys.argv[1], 'w'), ensure_ascii=False)
    from collections import Counter
    print(Counter(r['src'] for r in R))
    for r in R[:12] + R[-8:]: print(r)


# ---- Table-style vehicle lists (Core Rulebook p.300-303): one stat row per vehicle, names may wrap above/below ----
VROW = re.compile(r'^(\s*)(?:(\S(?:.*?\S)?)\s{2,})?((?:[\d/—\-]+\s+){8,}[\d/—\-]+(?:\s+[\d,]+¥)?)\s*$')
SECTIONS = r'^(BIKES|CARS|TRUCKS AND|VANS|BOATS|SUBMARINES|FIXED-WING|AIRCRAFT|ROTORCRAFT|VTOL/VSTOL|MICRODRONES|MINIDRONES|SMALL DRONES|MEDIUM DRONES|LARGE DRONES|HAND|OFF ROAD|INTERVAL|SPEED)'
def parse_table(pdf, src, first, last):
    L = subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')
    kind = None; rows = {}; nameonly = {}; order = []
    for i in range(first, last):
        l = L[i][:240]
        s = l.strip()
        if not s: continue
        order.append(i)
        m = re.match(SECTIONS, s)
        if m:
            if m.group(1) not in ('HAND', 'OFF ROAD', 'INTERVAL', 'SPEED'): kind = m.group(1)
            continue
        vm = VROW.match(l)
        if vm and len(vm.group(3).split()) >= 9:
            inline = (vm.group(2) or '').strip()
            stats = vm.group(3).split()
            if inline and not re.search(r'[A-Za-z]', inline):        # no name on this line: the 'name' is really the Hand value
                stats = inline.split() + stats; inline = ''
            inline = re.sub(r'^\d+\s+', '', inline)                   # page number in the margin
            rows[i] = dict(kind=kind, inline=inline, stats=stats)
            continue
        seg = re.split(r'\s{3,}', s)
        seg = seg[-1] if re.match(r'^\d+$', seg[0]) and len(seg) > 1 else seg[0]
        if re.match(r'^[A-Za-z][\w\-/ .]*$', seg) and not re.search(r'SHADOWRUN|GEAR|//', seg) and len(seg) < 30 \
           and not re.search(r'\b[a-z]{3,} [a-z]{3,}\b', seg):
            nameonly[i] = seg
    pos = {i: k for k, i in enumerate(order)}                       # adjacency ignores blank lines
    def adj(a, b): return abs(pos[a] - pos[b]) == 1
    parts = {i: [] for i in rows}; used = set()
    for i, r in rows.items():
        if not r['inline']:
            for j in nameonly:
                if adj(i, j) and j not in used: parts[i].append((j, nameonly[j])); used.add(j)
    for j, t in sorted(nameonly.items()):
        if j in used: continue
        near = [i for i in rows if adj(i, j)]
        if not near: continue
        if len(near) > 1:   # between two rows: '-' ending / capitalised -> belongs below; lowercase start -> above
            near = sorted(near, key=lambda i: (i < j) if (t.endswith('-') or t.endswith('/')) else (i > j))
        parts[near[0]].append((j, t)); used.add(j)
    out = []
    for i, r in sorted(rows.items()):
        segs = sorted(parts[i] + ([(i, r['inline'])] if r['inline'] else []))
        name = ''
        for _, t in segs:
            name = name + t if (name.endswith('-') or name.endswith('/') or (name and t[0].islower())) else (name + ' ' + t).strip()
        st = r['stats']
        cost = st[-1] if st[-1].endswith('¥') else ''
        if cost: st = st[:-1]
        out.append(dict(src=src, name=name, kind=r['kind'], stats=st, cost=cost, line=i))
    return out

if __name__ == '__main__' and len(sys.argv) > 2 and sys.argv[1] == '--table':
    pass
