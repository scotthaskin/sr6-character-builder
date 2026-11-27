# Line-by-line row scanner for priced table rows the header-based parser (ptables.py) missed.
# A row = a name cell followed (within a dozen cells) by a price cell, all cells short and table-like.
# Usage: python3 prowscan.py rowscan.json <folder with PDFs>
import re, sys, json, subprocess, os
BOOKS = ['Core Rulebook (City Edition - Hong Kong)', 'Body Shop', 'Firing Squad', 'Street Wyrd', 'Double Clutch', 'Hack and Slash',
         'Sixth World Companion', 'Deadly Arts', 'No Future', 'Gun Rack']
COST = re.compile(r'^\+?\(?(Rating x |Force x |Body x )?[\d,]+(\.\d+)?\s?¥(\s*(each|per .{1,12}|x Rating))?\)?\*?$|^Rating x [\d,]+\s?¥$')
NAME = re.compile(r'^[A-Z][A-Za-z0-9’\'\-/&.:,+ ()!]{1,48}$')
HEADER = re.compile(r'\b(COST|PRICE)\b')
SKIPNAME = re.compile(r'^(Rating|RATING|AVAIL|COST|NAME|ITEM|WEAPON|Force x|Adds|MOD SLOTS|SHADOWRUN|Notes|Standard|Special|None|Low|Middle|High|Luxury|Street|Squatter|'
                      r'Clothing|Total|Example|See |The |This |If |When |Each |Note|Game|Cost|Avail)\b')

def stat_like(t):
    return len(t) <= 28 and not re.search(r'[a-z]{3,} [a-z]{3,} [a-z]{3,}', t)

def scan(pdf, src):
    L = subprocess.run(['pdftotext', '-layout', pdf, '-'], capture_output=True, text=True).stdout.split('\n')
    out = []
    for i, l in enumerate(L):
        if '¥' not in l: continue
        # split into cells with their start columns
        cells = [(m.start(), m.group(0).strip()) for m in re.finditer(r'\S(?:.*?\S)?(?=\s{2,}|$)', l)]
        for a in range(len(cells)):
            col, nm = cells[a]
            if not NAME.match(nm) or SKIPNAME.match(nm) or not re.search(r'[A-Za-z]{2,}', nm): continue
            for b in range(a + 1, min(a + 14, len(cells))):
                t = cells[b][1]
                if COST.match(t):
                    mid = [c[1] for c in cells[a + 1:b]]
                    if all(stat_like(x) for x in mid) and (len(mid) >= 1 or src == 'Core Rulebook (City Edition - Hong Kong)'):
                        # nearest header above, roughly in the same column band
                        hdr = []
                        for k in range(i - 1, max(i - 45, -1), -1):
                            seg = L[k][max(0, col - 6):max(0, col - 6) + 140]
                            if HEADER.search(seg) and len(re.findall(r'\b[A-Z]{2,}\b', seg)) >= 3:
                                hdr = [h for h in re.split(r'\s{2,}', seg.strip()) if h]; break
                        out.append(dict(src=src, line=i, name=nm, cells=mid + [t], hdr=hdr))
                    break
                if not stat_like(t): break
    return out

if __name__ == '__main__':
    outp, P = sys.argv[1], sys.argv[2]
    R = []
    for b in BOOKS:
        R += scan(f'{P}/Shadowrun 6E - {b}.pdf', b)
    json.dump(R, open(outp, 'w'), ensure_ascii=False)
    print(len(R))
