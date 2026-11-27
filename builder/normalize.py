import re, json, sys
SKIP_HDR = re.compile(r'GRADE|LIFESTYLE|(STREET|SQUATTER|LOW|MIDDLE|HIGH|LUXURY) RATING|^HAND|\bHAND\b|BODY ARM|^BOD|SENSOR SEAT|SPD INT|KARMA', re.I)
NUM = r'[\d,]+(?:\.\d+)?'

def parse_cost(s):
    s = s.replace(' ¥', '¥').strip()
    if re.search(r'Body x', s): return (0, 0)
    if re.search(r'x\s?\d+(\.\d+)?$|^x', s): return None
    m = re.search(r'Rating\s*x\s*(' + NUM + r')', s)
    if m: return (0, float(m.group(1).replace(',', '')))
    if re.match(r'^Free', s): return (0, 0)
    m = re.search(r'(' + NUM + r')\s*¥', s)
    if m: return (float(m.group(1).replace(',', '')), 0)
    return None

def parse_avail(s):
    s = s.strip().replace(' ', '')
    if s in ('—', '-', '–', 'n/a', ''): return (0, 0, '')
    if re.match(r'^\(?Rating\)?$', s, re.I): return (0, 1, '')
    m = re.match(r'^\(?Rating\)?\(?([LI])\)?$', s, re.I)
    if m: return (0, 1, m.group(1).upper())
    m = re.match(r'^\+?(\d{1,2})\(?([LIR])?\)?$', s)
    if m:
        lg = (m.group(2) or '').upper()
        return (int(m.group(1)), 0, 'L' if lg == 'R' else lg)
    return None

def parse_ess(s):
    s = s.strip()
    m = re.search(r'Rating\s*x\s*\.?(\d*\.?\d+)', s)
    if m: return (0, float(m.group(1)))
    m = re.match(r'^(\d*\.\d+|\d+)$', s)
    if m: return (float(m.group(1)), 0)
    if s in ('—', '-', '–'): return (0, 0)
    return None

GOODNAME = re.compile(r'^[A-Z0-9“"(][\w\s\-’\'.,/&()“”":+!#]{1,60}$')
BADNAME = re.compile(r'^(Rating|Standard|ATTACK|SPD|Blade|Club|Clubs|Blades|Exotic|Unarmed|Thrown|Hold-out|Light Pistol|Heavy Pistol|SMG|Rifle|Shotgun|LMG|MMG|HMG|NAME|ITEM|WEAPON|COST|AVAIL|None|[\d.,/\-–—+ ]+)$')

def category(hdr, title, src, cells):
    H = ' '.join(hdr).upper()
    t = (title or '').lower()
    if re.search(r'SYSTEM|TRAILER|HARDPOINT|ARM STRENGTH|MOD SLOTS|# DRONES', H): return 'Vehicle Mod'
    if 'ESSENCE' in H or re.search(r'\bESS\b', H):
        if re.search(r'BIO|GENE|SYMBIONT|NANO', H) or re.search(r'bio|gene|symbiont|nano|transgen', t):
            return 'Bioware'
        return 'Cyberware'
    if 'GRENADE' in H or 'BLAST' in H: return 'Ranged'
    if re.search(r'\bDV\b', H):
        if re.search(r'AMMO|MODE', H): return 'Ranged'
        if any(c in ('Thrown', 'Throwing', 'Bow', 'Crossbow') for c in cells): return 'Ranged'
        return 'Melee'
    if 'ATTRIBUTES (A/S)' in H or H.count('ATTRIBUTES') >= 2 or 'PROCESSING' in H or 'CORE SLOTS' in H: return 'Cyberdeck'
    if 'ATTRIBUTES (D/F)' in H: return 'Commlink'
    if src == 'Firing Squad' and hdr[0] == 'GEAR': return 'Weapon Accessory'
    if 'DEFENSE RATING' in H or re.search(r'\bDR\b', H) or 'SOCIAL' in H or 'CLOTHING' in H or ('ARMOR' in H and 'CAPACITY' in H) or H.startswith('ARMOR'): return 'Armor'
    if 'DRUG' in H: return 'Drug'
    if re.search(r'PROGRAM|APP\b|CYBERPROGRAM|AUTOSOFT|DATA TAP|DEVICE|ELECTRONIC|COMMLINK|DECK|CASE', H) or src == 'Hack and Slash': return 'Electronics'
    return 'Misc'

def normalize(rows):
    out = []; prev = None
    for r in rows:
        hdr = [h.strip() for h in r['hdr']]; c = [(x or '').strip() for x in r['cells']]
        H = ' '.join(hdr)
        if SKIP_HDR.search(H.replace('DV GZ', '')) and 'GRENADES' not in H and 'ESS' not in H: continue
        if len(c) < 3: continue
        # locate cost cell (last parseable)
        ci = None
        for k in range(len(c) - 1, 0, -1):
            if parse_cost(c[k]) is not None: ci = k; break
        if ci is None:
            # merged "28(c) 4(L) 900¥"
            continue
        # handle merged avail+cost
        cost = parse_cost(c[ci])
        av = None; ai = None
        mm = re.match(r'^(.*?)\s+(\+?\d{1,2}\s*\(?[LIR]?\)?)\s+([\d,]+\s*¥)$', c[ci])
        if mm:
            av = parse_avail(mm.group(2)); ai = ci
        else:
            for k in range(ci - 1, 0, -1):
                a = parse_avail(c[k].split()[-1] if ' ' in c[k] and re.search(r'\d\(?[LI]?\)?$', c[k]) else c[k])
                if a is not None: av = a; ai = k; break
        if av is None: continue
        name = c[0]
        if r['hdr'][0] == 'NAME' and name and name == r.get('title'):
            name = name.title()
        if not name or BADNAME.match(name) or not GOODNAME.match(name):
            if name and re.match(r'^Rating \d+$', name) and prev:
                name = prev + ' ' + name
            else:
                continue
        if name[0].islower(): name = name.title()
        name = re.sub(r'\s+', ' ', name).strip(' ,')
        cat = category(hdr, r.get('title'), r['src'], c)
        # essence / capacity / rating / defense
        ess = (0, 0); cap = ''; rmin = rmax = 0; dr = 0
        labels = hdr[1:] if hdr[0] not in ('NAME',) else hdr[1:]
        mid = c[1:ai]
        stats_parts = []
        if len(labels) == len(c) - 1:
            pairs = list(zip(labels, c[1:]))
        else:
            pairs = [(None, x) for x in c[1:]]
        for lab, val in pairs:
            L = (lab or '').upper()
            if val == c[ci] or (ai is not None and val == c[ai]): continue
            if L in ('ESSENCE', 'ESS') or (lab is None and cat in ('Cyberware', 'Bioware') and parse_ess(val) and ess == (0, 0) and '.' in val):
                e = parse_ess(val)
                if e: ess = e; continue
            if L in ('CAP', 'CAPACITY') or re.match(r'^\[.+\]$', val):
                cap = val; continue
            if L == 'RATING' or re.match(r'^\d+\s*[–-]\s*\d+$', val):
                m = re.match(r'^(\d+)\s*[–-]\s*(\d+)$', val)
                if m: rmin, rmax = int(m.group(1)), int(m.group(2)); continue
            if L in ('DEFENSE RATING', 'ARMOR', 'DR') and re.match(r'^\+?\d+$', val):
                dr = int(val.lstrip('+'))
            stats_parts.append(f'{lab.title()} {val}' if lab and L not in ('TYPE',) else val)
        if cost[1] and not rmax: rmin, rmax = 1, 6
        if av[1] and not rmax: rmin, rmax = 1, 6
        if ess[1] and not rmax: rmin, rmax = 1, 6
        sub = (r.get('title') or '').strip().capitalize()[:30]
        if 'Body x' in c[ci]: stats_parts.append('Cost ' + c[ci])
        stats = ', '.join(stats_parts)[:160]
        out.append(dict(name=name, cat=cat, sub=sub, rmin=rmin, rmax=rmax, avail=av[0], avail_r=av[1], legal=av[2],
                        cost=cost[0], cost_r=cost[1], ess=ess[0], ess_r=ess[1], cap=cap, dr=dr, stats=stats, src=r['src'], line=r['line']))
        prev = name
    return out

if __name__ == '__main__':
    rows = [r for r in json.load(open(sys.argv[1])) if r['src'] != 'Core Rulebook (City Edition - Hong Kong)']
    G = normalize(rows)
    json.dump(G, open(sys.argv[2], 'w'), ensure_ascii=False)
    from collections import Counter
    print(len(G), Counter((g['src'], g['cat']) for g in G))
