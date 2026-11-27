# Parser for tables whose rows wrap over several lines (Body Shop style):
#                            Rating x                      Rating x
#   Internal router  1–4                   —         2
#                              0.2                         2,000¥
# Columns come from the header's label positions; each row collects the lines around its name
# until it has a price. Output rows use the same {hdr, cells} format as ptables.py.
# Usage: python3 pmulti.py multi.json <folder with PDFs> [book ...]
import re, sys, json, subprocess, os

HDR = re.compile(r'^\s*([A-Z][A-Z /()&.-]+?)\s{2,}.*\b(AVAIL|AVAILABILITY)\b.*\bCOST\b')
LABELS = ['TREATMENT TIME', 'ESSENCE', 'ESS', 'RATING', 'CAPACITY', 'CAP', 'AVAILABILITY', 'AVAIL', 'COST', 'POWER', 'TYPE']

def header_cols(line):
    """Return [(label, start_col)] for a table header line."""
    cols = []
    m = re.match(r'^(\s*)([A-Z][A-Z /()&.-]*?)(?=\s{2,})', line)
    cols.append((m.group(2).strip(), len(m.group(1))))       # table type, e.g. CYBERWARE / BIOWARE
    for mm in re.finditer(r'\b(' + '|'.join(LABELS) + r')\b', line):
        if mm.start() <= cols[0][1] + 2: continue
        if any(abs(mm.start() - c) < 3 for _, c in cols): continue
        cols.append((mm.group(1), mm.start()))
        if mm.group(1) == 'COST': break
    return cols

def bands(line, cols, width):
    out = []
    for j, (lab, start) in enumerate(cols):
        a = max(0, start - (2 if j else 4))
        b = cols[j + 1][1] - 2 if j + 1 < len(cols) else start + width
        out.append(line[a:b].strip() if len(line) > a else '')
    return out

def parse(pdf, src):
    L = subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')
    rows = []
    for i, l in enumerate(L):
        if not HDR.match(l) or 'COST' not in l: continue
        cols = header_cols(l)
        if len(cols) < 3 or cols[-1][0] != 'COST': continue
        width = 18
        recs = []; cur = None; blank = 0
        for j in range(i + 1, min(i + 80, len(L))):
            line = L[j]
            if HDR.match(line) and 'COST' in line: break
            if '=' in line[:5] or re.search(r'//\s*[A-Z]', line[:cols[-1][1] + width]): break
            bd = bands(line, cols, width)
            name, data = bd[0], bd[1:]
            if not name and not any(data):
                blank += 1
                if blank > 4 and cur and cur['done']: break
                continue
            blank = 0
            if name and len(re.findall(r'\b[a-z]{3,}\b', name)) >= 4: break        # prose reached
            is_cont = bool(name) and (name[0].islower() or name[0] == '(') and cur is not None and \
                      (not cur['done'] or (not any(data) and j - cur.get('last', j) <= 2))
            if name and not is_cont:
                # pending data lines (above this name) belong to this new record
                cur = dict(name=name, cells=[[] for _ in data], line=j, done=False, done_name=False)
                if recs and recs[-1].get('pending'):
                    for k, v in enumerate(recs[-1]['pending']): cur['cells'][k] += v
                    recs[-1]['pending'] = None
                recs.append(cur)
            elif is_cont:
                cur['name'] += ' ' + name
            elif cur is not None and cur['done']:
                if '¥' in data[-1] and any(data[:-1]):
                    # another full row without its own name = a variant of the previous item
                    v = dict(name=f"{cur['base'] if 'base' in cur else cur['name']} ({data[0] or 'variant'})", cells=[[x] if x else [] for x in data],
                             line=j, done=True, done_name=True, base=cur.get('base', cur['name']))
                    recs.append(v); cur = v
                    continue
                cur['pending'] = [a + ([x] if x else []) for a, x in zip(cur.get('pending') or [[] for _ in data], data)]
                continue
            if cur is None: continue
            cur['last'] = j
            for k, x in enumerate(data):
                if x: cur['cells'][k].append(x)
            if name: pass
            else: cur['done_name'] = True
            if '¥' in ' '.join(cur['cells'][-1]): cur['done'] = True
        hdr = [c[0] for c in cols]
        for r in recs:
            if not r.get('done'): continue
            cells = [re.sub(r'\s+', ' ', ' '.join(c)).strip() for c in r['cells']]
            # rejoin words split by the column cut ("Rat ing x" -> "Rating x") and strip prose bleeding in from the next column
            cells = [re.sub(r'\bRat\s+ing\b', 'Rating', c) for c in cells]
            for k in range(len(cells) - 1):                      # 'Rat' | 'ing x ...' split across two columns
                if re.search(r'\bRat$', cells[k]) and cells[k + 1].startswith('ing'):
                    cells[k] = cells[k][:-3].strip(); cells[k + 1] = 'Rat' + cells[k + 1]
            cells = [re.sub(r'^x ', 'Rating x ', c) if hdr[k + 1] == 'COST' else c for k, c in enumerate(cells)]
            def clean(c, lab):
                toks = c.split()
                keep = [t for t in toks if re.search(r'[\d¥—–\[\]]', t) or t in ('Rating', 'x', '+', '(Rating)', 'Rating)', '(Rating', 'months', 'month', 'weeks', 'week', 'per', 'each', '(L)', '(I)')]
                return ' '.join(keep)
            cells = [clean(c, lab) for c, lab in zip(cells, hdr[1:])]
            nm = re.sub(r'\s+', ' ', r['name']).strip()
            rows.append(dict(src=src, line=r['line'], title=None, hdr=hdr, cells=[nm] + cells))
    return rows

if __name__ == '__main__':
    outp, P = sys.argv[1], sys.argv[2]
    books = sys.argv[3:] or ['Body Shop']
    R = []
    for b in books:
        R += parse(f'{P}/Shadowrun 6E - {b}.pdf', b)
    json.dump(R, open(outp, 'w'), ensure_ascii=False)
    print(len(R))
