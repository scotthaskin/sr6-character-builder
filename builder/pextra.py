# Extra gear formats not covered by ptables.py / pveh.py:
#   Gun Rack weapon cards, Street Wyrd alchemical preparations, Sixth World Companion PACKs.
# Usage: python3 pextra.py extra.json <folder with PDFs> <flow folder>
import re, sys, json, subprocess, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pquals import is_heading

def layout(pdf):
    return subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')

def norm(s):
    return re.sub(r'[^a-z0-9]', '', s.lower())

def avail_cost(line):
    a = re.search(r'Availability:\s*([\dR]+\s*(?:\([LI]\))?)', line)
    c = re.search(r'Cost:\s*(\+?[\d,]+)\s*¥', line)
    return (a.group(1).replace(' ', '') if a else ''), (float(c.group(1).replace(',', '').lstrip('+')) if c else None)

def gun_rack(pdf):
    L = [l for l in layout(pdf) if l.strip()]
    # names from the contents page
    names = []
    for l in L:
        m = re.match(r'^\s*([A-Z0-9][A-Z0-9 .\-’\'/&]+?)\s*\.{3,}\s*\d+\s*$', l)
        if m: names.append(m.group(1).strip())
    body = [l.strip() for l in L if 'CONTENTS' not in l and not re.search(r'\.{5,}', l)]
    flat = [norm(x) for x in body]
    starts = []
    pos = 0
    for n in names:
        key = norm(n)
        found = None
        for i in range(pos, len(body)):
            acc = ''
            for k in range(0, 4):
                if i + k >= len(body): break
                acc += flat[i + k]
                if acc == key: found = (i, k + 1); break
                if not key.startswith(acc): break
            if found: break
        if found:
            starts.append((n, found[0], found[0] + found[1])); pos = found[0] + found[1]
    out = []
    for idx, (n, s, e) in enumerate(starts):
        end = starts[idx + 1][1] if idx + 1 < len(starts) else len(body)
        seg = body[e:end]
        typ = seg[0] if seg else ''
        variant = None; stat = {}
        for t in seg[1:]:
            if re.match(r'^[a-z]+$', t) and len(t) < 12:
                variant = t; continue
            if re.match(r'^[a-z][a-z \-]+$', t):
                continue
            for k, v in re.findall(r'(DV|Rating|Mode|Ammo|Armor|Capacity|Defense Rating):\s*(\S+)', t):
                stat[k] = v
            if 'Availability' in t or 'Cost' in t:
                av, cost = avail_cost(t)
                if cost is None: continue
                nm = n.title() + (f' ({variant})' if variant else '')
                if any(o['name'] == nm for o in out):
                    stat = {}; variant = None; continue
                st = ', '.join(f'{k} {v}' for k, v in stat.items() if k != 'Rating')
                if 'Rating' in stat: st += (', ' if st else '') + f"AR {stat['Rating']}"
                out.append(dict(name=nm, type=typ, avail=av, cost=cost, stats=st))
                stat = {}; variant = None
    return out

def preparations(flow):
    L = open(flow).read().split('\n'); out = []
    for i, l in enumerate(L):
        m = re.match(r'^•?\s*Cost:\s*([\d,]+)\s*¥', l.strip())
        if not m: continue
        formula = drain = ''; name = None
        for j in range(i - 1, max(i - 12, -1), -1):
            t = L[j].strip()
            if not t or t.startswith('====='): continue
            if t.startswith('• Formula:'): formula = t[10:].strip(); continue
            if t.startswith('• Drain Value:'): drain = t[14:].strip(); continue
            if t.startswith('•'): continue
            if re.search(r'Verbal|Somatic|Material|Increase|Combat Round|Delayed|\(NPA\)|^\(|^\[|,$', t): continue
            if is_heading(t) and not re.match(r'^(Ectomagic Pulse|Manabolt|Powerball)', t): name = t; break
        if name and formula:
            out.append(dict(name=name, cost=float(m.group(1).replace(',', '')), stats=f'Preparation: {formula}, Drain {drain}'.strip(', ')))
    return out

def packs(flow):
    L = open(flow).read().split('\n'); out = []
    for i, l in enumerate(L):
        m = re.match(r'^\(([\d,]+) nuyen\)$', l.strip())
        if not m: continue
        prev = [L[j].strip() for j in range(i - 1, max(i - 4, -1), -1) if L[j].strip() and not L[j].startswith('=====')]
        if not prev: continue
        l1 = prev[0]; name = l1
        if len(l1.split()) < 4 and len(prev) > 1:
            l2 = prev[1]
            if is_heading(l2) and len(l2.split()) <= 3 and 'PACK' not in l2 and not re.search(r'\d|nuyen|Essence', l2):
                name = l2 + ' ' + l1
        if not name[0].isupper() and not name[0] == '[': continue
        name = re.sub(r'^\[[^\]]*\]\s*', '', name)
        name = ' '.join(w for w in name.split() if not (w[0].islower() and w not in ('of', 'and', 'in', 'the', 'for', 'a')))
        name = re.sub(r'PACK ([A-F]) PACK$', r'PACK \1', name)
        gear = ''
        for j in range(i + 1, min(i + 60, len(L))):
            if L[j].strip().startswith(('Gear:', 'Augmentations:', 'Vehicle:', 'Drone:')):
                gear = L[j].strip()
                for k in range(j + 1, min(j + 8, len(L))):
                    if not L[k].strip() or L[k].strip().startswith(('=====', 'Included PACK')): break
                    gear += ' ' + L[k].strip()
                break
        if not name.upper().endswith('PACK'): name += ' PACK'
        out.append(dict(name=name, cost=float(m.group(1).replace(',', '')), stats=gear[:200]))
    return out

def dc_mods(pdf):
    """Double Clutch vehicle/drone modification boxes."""
    L = layout(pdf); out = []; seen = set()
    for i, l in enumerate(L):
        for m in re.finditer(r'AVAILABILITY\s+COST', l):
            a, b = m.start(), m.end()
            lo, hi = max(0, a - 12), b + 30
            val = None
            for j in range(i + 1, min(i + 4, len(L))):
                seg = L[j][lo:hi].strip()
                if seg:
                    val = re.split(r'\s{2,}', seg); break
            if not val or len(val) < 2: continue
            av = val[0].replace(' ', ''); cost = ' '.join(val[1:])
            if not re.match(r'^\d{1,2}(\([LI]\))?$', av) or not re.search(r'\d.*¥|¥', cost): continue
            name = None; extra = []
            for k in range(i - 1, max(i - 14, -1), -1):
                seg = L[k][max(0, a - 30):hi].strip()
                seg = re.split(r'\s{3,}', seg)[0] if seg else ''
                if not seg: continue
                if re.match(r'^Rating \d+$', seg): extra.insert(0, seg); continue
                if re.search(r'MOD SLOTS|RATING|AVAILABILITY|COST', seg): continue
                if re.match(r'^[\d—\- ]+(per|$)', seg) or re.match(r'^(Adds|\d)', seg): continue
                if is_heading(seg) and not re.search(r'//', seg):
                    name = seg; break
                if seg.startswith('(') and seg.endswith(')') and k > 0:
                    continue
            if not name: continue
            nm = name + (f' ({extra[0]})' if extra else '')
            if nm in seen: continue
            seen.add(nm)
            out.append(dict(name=nm, avail=av, cost=cost))
    return out

if __name__ == '__main__':
    outp, P, FLOW = sys.argv[1], sys.argv[2], sys.argv[3]
    res = dict(gunrack=gun_rack(f'{P}/Shadowrun 6E - Gun Rack.pdf'),
               preps=preparations(f'{FLOW}/Street Wyrd.txt'),
               packs=packs(f'{FLOW}/Sixth World Companion.txt'),
               dcmods=dc_mods(f'{P}/Shadowrun 6E - Double Clutch.pdf'))
    json.dump(res, open(outp, 'w'), ensure_ascii=False, indent=0)
    for k, v in res.items():
        print(f'== {k}: {len(v)}')
        for x in v: print('   ', x)
