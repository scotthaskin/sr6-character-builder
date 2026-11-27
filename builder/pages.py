# Work out printed page numbers for gear items. Usage: python3 pages.py <folder with PDFs>  -> gear_pages.json
import re, sys, json, subprocess, os
from collections import Counter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
BOOKS = {'Core (HK)': 'Core Rulebook (City Edition - Hong Kong)', 'Body Shop': 'Body Shop', 'Firing Squad': 'Firing Squad',
         'Double Clutch': 'Double Clutch', 'Hack & Slash': 'Hack and Slash', 'Companion': 'Sixth World Companion',
         'Deadly Arts': 'Deadly Arts', 'No Future': 'No Future', 'Street Wyrd': 'Street Wyrd', 'Gun Rack': 'Gun Rack',
         'Power Plays': 'Power Plays', 'Lifestyles': 'Lifestyles of the Shadowy & Infamous'}

def load(P, book):
    t = subprocess.run(['pdftotext', '-layout', f'{P}/Shadowrun 6E - {book}.pdf', '-'], capture_output=True, text=True).stdout
    pages = t.split('\f')
    # printed page number: standalone 1-3 digit numbers at a line's start or end; offset = most common (pdf - printed)
    diffs = Counter()
    for i, p in enumerate(pages, 1):
        for l in p.split('\n'):
            for m in re.finditer(r'^\s*(\d{1,3})\s{2,}|\s{2,}(\d{1,3})\s*$|^\s*(\d{1,3})\s*$', l):
                n = int(next(g for g in m.groups() if g))
                if 0 < n <= len(pages) and 0 <= i - n <= 6: diffs[i - n] += 1
    off = diffs.most_common(1)[0][0] if diffs else 0
    starts = []; n = 0
    for p in pages:
        starts.append(n); n += len(p.split('\n')) - 1
    return pages, starts, off

def page_of_line(starts, line):
    import bisect
    return bisect.bisect_right(starts, line)  # 1-based pdf page

if __name__ == '__main__':
    P = sys.argv[1]
    D = os.path.dirname(os.path.abspath(__file__))
    import data, data_supp
    core = [(g[0], 'Core (HK)') for g in data.GEAR]
    supp = [(g[0], g[20]) for g in data_supp.load_gear_supp([g[0] for g in data.GEAR])]
    lines = {}  # (name, src) -> layout line, from table extraction
    for g in json.load(open(os.path.join(D, 'sgear.json'))):
        lines.setdefault(g['name'].lower(), g.get('line'))
    for extra in ('multi.json',):                             # multi-line table rows (pmulti.py)
        if os.path.exists(os.path.join(D, extra)):
            for r in json.load(open(os.path.join(D, extra))):
                lines.setdefault(re.sub(r'\s*\(rating \d+\s*[–-]\s*\d+\)', '', r['cells'][0], flags=re.I).lower(), r['line'])
    if os.path.exists(os.path.join(D, 'veh_core.json')):
        for v in json.load(open(os.path.join(D, 'veh_core.json'))): lines.setdefault(v['name'].lower(), v['line'])
    if os.path.exists(os.path.join(D, 'rowscan.json')):     # row-scanned items (incl. renamed ones)
        for r in json.load(open(os.path.join(D, 'rowscan.json'))):
            lines.setdefault(data_supp.ROW_RENAME.get(r['name'], r['name']).lower(), r['line'])
    cache = {}; heads = {}
    core_lines = {v['name'].lower() for v in json.load(open(os.path.join(D, 'veh_core.json')))} if os.path.exists(os.path.join(D, 'veh_core.json')) else set()
    CORE_SPECIAL = [(r'^Cybereyes \d', r'EYEWARE\s+ESSENCE'), (r'^Cyberears \d', r'EARWARE\s+ESSENCE'), (r'^Cyberjack \d', r'CYBERJACK\s+ATTRIBUTES'),
                    (r'^Tool (kit|shop)', r'Facility\s+\d'), (r'^Knowsoft', r'Knowsofts'), (r'^Wired reflexes \d', r'Wired Reflexes 1'),
                    (r'.*\(eye\)$', r'EYEWARE\s+ESSENCE'), (r'.*\(ear\)$', r'EARWARE\s+ESSENCE'),
                    (r'^(Activesoft|Knowsoft|Linguasoft|Tutorsoft|Datasoft|Mapsoft|Shopsoft|Autosoft|Cyberprogram)', r'SOFTWARE\s+AVAIL')]
    # Gun Rack: page numbers straight from its contents page
    gunrack = {}
    t = subprocess.run(['pdftotext', '-layout', f'{P}/Shadowrun 6E - Gun Rack.pdf', '-'], capture_output=True, text=True).stdout
    for m in re.finditer(r'^\s*([A-Z0-9][A-Z0-9 .\-’\'/&]+?)\s*\.{3,}\s*(\d+)\s*$', t, re.M):
        gunrack[m.group(1).strip().lower()] = int(m.group(2))
    out = {}; offs = {}; miss = []
    for name, src in core + supp:
        book = BOOKS.get(src)
        if not book: continue
        if book not in cache:
            cache[book] = load(P, book); offs[src] = cache[book][2]
        pages, starts, off = cache[book]
        pdfpage = None
        if book not in heads:
            h = {}
            for i, p in enumerate(pages, 1):
                if i <= 3: continue
                for l in p.split('\n'):
                    for seg in re.split(r'\s{3,}', l.strip()):
                        k = re.sub(r'[^a-z0-9]', '', seg.lower())
                        if 3 < len(k) and k not in h: h[k] = i
                        k2 = re.sub(r'[^a-z0-9]', '', re.sub(r'\s*\((rating|level)[^)]*\)|\s*\(\d+\s*[-–]\s*\d+\)', '', seg, flags=re.I).lower())
                        if 3 < len(k2) and k2 not in h and k2 != k: h[k2] = i      # 'Internal Router (Rating 1-4)' heading
            heads[book] = h
        if src == 'Gun Rack':
            base = re.sub(r'\s*\(.*\)$', '', name).lower()
            if base in gunrack: out[name] = gunrack[base]; continue
        if src != 'Core (HK)':
            for cand in (name, re.sub(r'\s*\(.*\)$', '', name), re.sub(r'\s+PACK$', '', name)):
                k = re.sub(r'[^a-z0-9]', '', re.sub(r'^Critter ', '', cand).lower())
                pdfpage = heads[book].get(k)
                if pdfpage: break
        else:
            for rx, tok in CORE_SPECIAL:
                if re.match(rx, name, re.I):
                    for i in range(245, 301):
                        if re.search(tok, pages[i - 1]): pdfpage = i; break
                    break
        ln = lines.get(name.lower())
        if pdfpage is None and ln is not None and (src != 'Core (HK)' or name.lower() in core_lines):
            pdfpage = page_of_line(starts, ln)
        if pdfpage is None:
            base = re.sub(r'\s*\((obvious|synthetic|eye|ear|capacity \d+|\d+m|per dram|hot sim|military armor|armor|weapon mount|missile launcher|general|specific|with implants)\)', '', name, flags=re.I)
            base = re.sub(r'^(Cyberlimb: |Cyberlimb |Vision mod: |Audio mod: |Armor mod: |Implant weapon: |Implant |Spell formula: |RCC: |Critter )', '', base)
            base = re.sub(r'\s+(implant|\d+)$', '', base).strip()
            keys = [base]
            if ',' in base:
                a, b = [x.strip() for x in base.split(',', 1)]
                keys += [f'{b} {a}', a]
            if ':' in base: keys += [base.split(':', 1)[1].strip(), base.split(':', 1)[0].strip()]
            words = base.split()
            if len(words) >= 3: keys += [' '.join(words[:2]), ' '.join(words[-2:])]
            best = None
            for key in keys:
                pat = re.compile(r'(?<![A-Za-z])' + re.escape(key).replace(r'\ ', r'\s+').replace("'", "['’]").replace("\\'", "['’]") + r'(?![a-z])', re.I)
                order = list(range(1, len(pages) + 1))
                if src == 'Core (HK)':   # Gear chapter first (printed p.244-296)
                    order = [i for i in order if 245 <= i <= 300] + [i for i in order if not 245 <= i <= 300]
                for i in order:
                    p = pages[i - 1]
                    if i <= 3: continue
                    for l in p.split('\n'):
                        m = pat.search(l)
                        if m:
                            rest = l[m.end():]
                            if re.match(r'^\s{2,}\S', rest) and re.search(r'¥|\d', rest) and not re.search(r'[a-z]{4,} [a-z]{4,}', rest[:40]):
                                score = 3      # table row: name, then stat columns
                            elif re.search(r'¥', l):
                                score = 2
                            else:
                                score = 1
                            if best is None or score > best[0]: best = (score, i)
                            if score == 3: break
                    if best and best[0] == 3: break
                if best: break
            pdfpage = best[1] if best else None
        if pdfpage:
            out[name] = pdfpage - off
        else:
            miss.append((src, name))
    out.update(json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'bodyshop_pages.json'))))   # hand-checked Body Shop rows
    out.update({'Garrote (monowire)': 47, 'Garrote (razorwire)': 47, 'Steel Claw Combat Broadsword': 40, 'Kusarigama': 47, 'Bayonet (retractable)': 72, 'Yo-yo (bladed)': 156, 'Yo-yo (hardened)': 156, 'Iron Hawk Composite Bow': 40, 'Arrow (Iron Hawk)': 40, 'Bolt (Steel Falcon)': 40, 'Bow': 250, 'Arrow': 250, 'Injection arrow': 250, 'Bolt': 250, 'Injection bolt': 250, 'Murder Armor': 50, 'Instrument (Simple)': 156, 'Instrument (Professional)': 156, 'Instrument (Rising Star)': 156, 'Instrument (Big Time)': 156, 'External Synth': 156, 'Internal Synth (upgrade)': 156, 'Yo-yo (hardened)': 156, 'Yo-yo (bladed)': 156, 'Yo-yo (monofilament)': 156, 'Rolling blades (hardened)': 157, 'Rolling blades (bladed)': 157, 'Torch': 157, 'Molotov': 157, 'Milk (1 liter)': 157, 'Trenchcoat': 158, 'Homburg': 158, 'Bowler': 158, 'Graffiti Kit': 158, 'Press Pass': 159, 'ProCam (1-12)': 159, 'SmartCam External': 159, 'SmartCam Internal': 159, 'Ford Broadcast': 159, 'S-B Condor': 159, 'Cybereyes 5 (expanded)': 160, 'Cybereyes 6 (expanded)': 160, 'Cyberears 5 (expanded)': 160, 'Cyberears 6 (expanded)': 160, 'Vision Enhancement (4-6)': 160, 'Audio Enhancement (4-6)': 160, 'AudioTune, hacked (1-6)': 160, 'Vocal Expansion (1-3)': 160, 'Fedora': 158, 'Trilby': 158, "SecureTech Invisi-Shield Armor": 50, "Securetech SkinShield": 49, "Ares \"Bug Stomper\"": 46, "Mil-Spec Armor (Heavy)": 47, "Armanté Suit/Dress": 50, "Rapid Transit Basic": 51, "Rapid Transit Elite": 51, "Rapid Transit Platinum": 51, "Rapid Transit Diamond": 51, "Mortimer of London Berwick Suit": 52, "Mortimer of London Crimson Sky Suit": 52, "Steampunk": 52, "Actioneer Business Clothing": 52, 'Weapon security system: AP spikes': 65, 'Weapon security system: taser shock': 65, 'Weapon security system: explosive': 65, 'Weapon security system: RFID tracker': 65})
    out.update({'GDC-130': 141, 'Oerlikon-90': 147})
    out.update({'Airburst link': 261, 'Bipod': 261, 'Quick-draw holster (weapon)': 261})
    out.update({'Biomonitor (cyberware)': 39, 'Expanded reservoir (auto-injector)': 39, 'Killswitch (1 dose)': 39, 'Adapsin Therapy': 92, 'War Hammer (double)': out.get('War Hammer (exotic)', '')})   # description page (Body Shop index); the search finds the summary table on p.93
    json.dump(out, open(os.path.join(D, 'gear_pages.json'), 'w'), ensure_ascii=False, indent=0)
    print('offsets', offs)
    print('pages found', len(out), 'missing', len(miss))
    for m in miss[:40]: print('  missing', m)
