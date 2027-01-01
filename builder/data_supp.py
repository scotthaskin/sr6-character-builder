# Supplement data merged from the other PDFs in the user's folder.
import json, os, re
from data import NO_MAX          # an adept power with no stated max level
D = os.path.dirname(__file__)
SHORT = {'Core Rulebook (City Edition - Hong Kong)': 'Core (HK)', 'Body Shop': 'Body Shop', 'Firing Squad': 'Firing Squad',
         'Street Wyrd': 'Street Wyrd', 'Double Clutch': 'Double Clutch', 'Hack and Slash': 'Hack & Slash',
         'Sixth World Companion': 'Companion', 'Deadly Arts': 'Deadly Arts', 'No Future': 'No Future',
         'Power Plays': 'Power Plays', 'Lifestyles of the Shadowy & Infamous': 'Lifestyles', 'Gun Rack': 'Gun Rack',
         'Deus ex Arcana': 'Deus ex Arcana', 'Smooth Operations (Core Face Rulebook)': 'Smooth Operations',
         'Shoot Straight (Runner Resource Book)': 'Shoot Straight', 'Null Value (Runner Resource Book)': 'Null Value',
         'Wild Life (Core Critter Rulebook)': 'Wild Life'}
# books whose gear is entered by hand in build.py (their parsed table rows are dropped)
HAND_GEAR_BOOKS = {'Deus ex Arcana', 'Smooth Operations', 'Shoot Straight', 'Null Value', 'Wild Life'}
def short(s):
    for k, v in SHORT.items():
        if s.startswith(k[:10]): return v
    return s

# ---------------- QUALITIES ----------------
Q_RENAME = {  # (src prefix, parsed name, karma) -> new name
    ('Body Shop', 'New Positive and', 2): "I'm Into It",
    ('Body Shop', 'Syndrome (CDS)', 10): 'Chronic Dissociation Syndrome (CDS)',
    ('Double Clutch', 'Affinity for', 6): 'Affinity for Transit (Source)',
    ('Double Clutch', '(Engineering Spec.)', 8): 'Grease Monkey (Engineering Spec.)',
    ('Double Clutch', '(Pilot Specialization)', 8): 'Vehicle Empathy (Pilot Specialization)',
    ('Firing Squad', '(Behavior, 1 to 6)', 2): 'Compulsion (Behavior, 1 to 6)',
    ('Firing Squad', 'Something', 2): 'Maybe You Missed Something',
    ('Hack and Slash', 'Advancement', 15): 'Matrix Attribute Advancement',
    ('Power Plays', 'Game Information', 10): 'rEVOlutionary',
    ('Power Plays', 'Game Information', 4): 'MCT Born and Raised',
    ('Street Wyrd', '(Attribute)', 7): 'Arcane Resilience Training (Attribute)',
    ('Sixth World Companion', '(Elemental) Resistance', 12): 'Elemental Resistance',
    ('Smooth Operations', 'New Positive', 5): 'Façade',                          # Smooth Operations p.45
    ('Smooth Operations', 'Maneuver Upgrade', 6): 'Signature Maneuver Upgrade',  # Smooth Operations p.164
    ('Smooth Operations', 'Easy Mark', 4): 'Easy Mark (Judge Intentions)',     # p.165; not Double Clutch's Easy Mark (p.172, Perception vs Stealth)
    ('Deus ex Arcana', 'Antibiotic', 6): 'Antibiotic Secretions',               # p.114 (name on two lines)
}
Q_NONE = {  # unnamed entries resolved from context: (src, karma, order among Nones of that src+karma) -> name
    ('Body Shop', 'Positive', 10): ['In a Previous Life, I Was a Unicorn'],
    ('Body Shop', 'Positive', 15): ['Chimeric Soul'],
    ('Body Shop', 'Negative', 8): ['Conspicuous Alterations (1 or 2)', 'A Lifetime of Rejection (1 or 2)'],
    ('Body Shop', 'Negative', 10): ['Misaligned Souls', 'TLE-X'],
    ('Body Shop', 'Negative', 4): ['Fine Young Cannibal', 'Sensitive Nose'],
    ('Body Shop', 'Negative', 2): ["Doesn't Quite Fit"],
    ('Double Clutch', 'Positive', 8): ['Driving Style: Reckless Driver'],
    ('Firing Squad', 'Negative', 3): ['Bad Memories'],
    ('Hack and Slash', 'Positive', 3): ['ICU'],
    ('Hack and Slash', 'Negative', 5): ['Curiosity Killed the Cat'],
    ('Hack and Slash', 'Negative', 8): ['Real World Naïveté'],
    ('Sixth World Companion', 'Positive', 22): ['Infected: Fomóraig'],
    ('Sixth World Companion', 'Positive', 15): ['Metagenic (Attribute) Improvement'],
    ('Sixth World Companion', 'Positive', 7): ['Discreet Smuggler'],
    # Deus ex Arcana p.114 metagenic qualities with lower-case names, p.129 Hardened Will ("6 karma", lower case)
    ('Deus ex Arcana', 'Positive', 10): ['Bamboo Bones (Faster Healing)'],
    ('Deus ex Arcana', 'Positive', 5): ['Chelating Acids'],
    ('Deus ex Arcana', 'Positive', 12): ['Gelatinous Body'],
    ('Deus ex Arcana', 'Positive', 0): ['Hardened Will'],
}
# entries whose heading is on the page before their cost line (the parsed page is the cost line's)
Q_PAGE = {'Astral Sensitive': 115, 'Signature Maneuver Upgrade': 164}
Q_KARMA = {'Hardened Will': 6}       # Deus ex Arcana p.129: 6 Karma per level, max 3
Q_NOTE = {'Anti-Augmentation Bias': '6 Karma with the Sensitive System quality: type 6 in Override Karma',   # Smooth Operations p.165
          'Social Style': 'Max level = your Charisma'}                                                         # Smooth Operations p.165
# Wild Life qualities are for critters, not characters (Wild Life p.185-187)
Q_SKIP_SRC = ('Wild Life', 'Missions Guide')   # Missions Guide: only Section 5 is used (CLAUDE.md)
# qualities whose cost line the parser can't read: (name, type, karma, max, note, src, page, effect)
Q_EXTRA = [('Brumeur', 'Positive', 12, 1, '6 Karma for Awakened characters: type 6 in Override Karma', 'Deus ex Arcana', 81,
            'See Deus ex Arcana p.81.'),
           # Companion p.123 (a Metagenic Morphism; the parser skips a name starting with a digit): 5 Karma, or 10 for the version
           # without the drawbacks: level 2 here (user's request, Dec 2026)
           ('360 Degree Sight', 'Positive', 5, 2, 'Level 1 (5 Karma): with the drawbacks; level 2 (10 Karma): without them', 'Companion', 123,
            'See Companion p.123.'),
           # Companion p.119 (Beneficial Secretions and Spittle; cost "see text", so the parser skipped it; user's request, Jan 2027):
           # Karma = the sum of the chosen vector(s), speed, power and effect costs, 9 to 30: 1 Karma per level, the level = that total
           ('Natural Venom', 'Positive', 1, 30, 'Level = the Karma: vectors (contact 3, exhaled 3, injected 1, spat 5; one or more) + '
            'speed (1 turn 3, immediate 5) + power (2 per level of Power, up to 4 levels) + effect (Stun 3, Physical 5); put the choices in Detail',
            'Companion', 119, 'See Companion p.119.')]
INFECTED = {'Bandersnatch', 'Banshee', 'Chiron', 'Dzoo-Noo-Qua', 'Ghoul', 'Gnawer', 'Goblin', 'Grendel', 'Harvester', 'Jabbawock',
            'Lamia', 'Loup-Garou', 'Mutaqua', 'Nibiinaabe', 'Nosferatu', 'Vampire', 'Wendigo'}
Q_DROP = re.compile(r'^(Metagenic Morphisms$|Improved (Body|Armor|Handling|Seating|Size|Acceleration|Speed Interval|Top Speed|Cargo Space)|Easily Modified|Own Qualities|'
                    r'Customization|Dependents, SINner\)|Always Late\)|Affiliation \(Group\)|Infestation|Counterstrike|Freefall|Great Leap|'
                    r'Adrenaline Boost|Attribute Boost|Combat Sense|Critical Strike|Improved Ability|Improved Physical|Improved Reflexes|'
                    r'Mystic Armor|Pain Resistance|Rapid Healing|Representation I/II)')

def load_qualities():
    R = json.load(open(os.path.join(D, 'qall.json')))
    out = []; none_seen = {}
    in_custom = False
    META = json.load(open(os.path.join(D, 'qual_meta.json'))) if os.path.exists(os.path.join(D, 'qual_meta.json')) else [{}] * len(R)
    for r, meta in zip(R, META):
        src = r['src']; name = r['name']; k = r['karma']; typ = r['type']
        if 'PP' in r['raw'] or ' LP' in r['raw'] or src.startswith(Q_SKIP_SRC): continue
        if src.startswith('Sixth World'):
            if name == 'Own Qualities': in_custom = True
            if name == 'Tactical Genius': in_custom = False
            if in_custom: continue
        if name is None:
            key = (src if not src.startswith('Sixth') else 'Sixth World Companion', typ, k)
            for kk in Q_NONE:
                if src.startswith(kk[0][:10]) and kk[1] == typ and kk[2] == k:
                    idx = none_seen.get(kk, 0)
                    if idx < len(Q_NONE[kk]):
                        name = Q_NONE[kk][idx]; none_seen[kk] = idx + 1
                    break
            if name is None: continue
        for (s, n, kk), new in Q_RENAME.items():
            if src.startswith(s[:10]) and name == n and k == kk: name = new
        if Q_DROP.match(name): continue
        name = re.sub(r'^(Positive|Negative) Quality:\s*', '', name)
        name = re.sub(r'\s*\((Positive|Negative)( Quality)?\)$', '', name)
        if name in INFECTED: name = 'Infected: ' + name
        mx = 1
        m = re.search(r'\((\d+)\s*(?:to|or|-|–)\s*(\d+)\)', name) or re.search(r'max(?:imum)?\s*(?:level\s*)?(\d+)', r['raw'], re.I)
        if m: mx = int(m.groups()[-1])
        elif src.startswith(('Smooth', 'Deus')) and (m := re.search(r'per level \((?:1|one) to (\d+)\)', r['raw'])): mx = int(m.group(1))   # e.g. Impeccable Style (1 to 4)
        elif r['per'] or re.search(r'/\s*level|per level', r['raw'], re.I): mx = 6
        name = re.sub(r'\s*\((\d+)\s*(?:to|or|-|–)\s*(\d+)\)', '', name).replace('(Substance, 1 to 6)', '(Substance)')
        name = name.replace('Addiction (Substance,', 'Addiction (Substance)').strip()
        note = ''
        if re.search(r'\d+\s*(or|,|to)\s*\d+', r['raw']) and not r['per']: note = 'Cost varies: ' + r['raw'][:50]
        if name.startswith('Infected:'): note = 'Infected metatype option (Companion). ' + r['raw'][:50]
        if name in Q_KARMA: k = Q_KARMA[name]
        note = Q_NOTE.get(name, note)
        if name == 'Allergy (Substance, Severity)': name = 'Allergy (Substance, Severity)'; note = 'Bonus 2-20 by severity: type it in Override'
        if name == 'In Debt': note = 'No Karma; Karma buys 5,000 nuyen instead of 2,000'
        page = Q_PAGE.get(name, meta.get('page') or '')
        eff = QUAL_EFFECT_FIX.get(name, f"See {short(src)} p.{page}." if page else f"See {short(src)}.")
        out.append((name, typ, k, mx, note, short(src), page, eff))
    out += Q_EXTRA
    # dedupe: keep first occurrence (Core first) per (name)
    seen = set(); res = []
    for q in out:
        key = q[0].lower()
        if key in seen: continue
        seen.add(key); res.append(q)
    return res

# ---------------- SPELLS ----------------
SW_SECTIONS = [(2400, 2900, 'Combat'), (2900, 3340, 'Health'), (3340, 3600, 'Detection'), (3600, 3900, 'Illusion'),
               (3900, 4400, 'Manipulation'), (5100, 5300, 'Health'), (16300, 16500, 'Blood')]
def load_spells_supp():
    R = json.load(open(os.path.join(D, 'spall.json')))
    out = []
    for r in R:
        if r['src'].startswith('Core'): continue
        name = r['name']
        if not name and r['src'].startswith('Street') and r['line'] == 4343: name = 'Loki’s Musical Number'   # Street Wyrd p.43 (name split over two lines)
        if not name: continue
        cat = r['cat'] or ''
        sec = r['sec']
        if r['src'].startswith('Street'):
            sec = next((s for a, b, s in SW_SECTIONS if a <= r['line'] < b), sec)
            if 'Blood' in cat: sec = 'Blood'
        else:
            m = re.match(r'^(.*?)\s*\((Combat|Detection|Health|Illusion|Manipulation)\)$', name)
            if m: name, sec = m.group(1), m.group(2)
            elif cat in ('Manipulation', 'Detection', 'Health', 'Illusion', 'Combat'): sec = cat; cat = ''
            sec = sec or 'Manipulation'
        v = r['vals'] + ['', '', '', '', '']
        rng = 'Touch' if v[0] == 'T' else v[0].replace('LOS(A)', 'LOS (A)')
        typ, dur, dv = v[1], v[2], v[3]
        dmg = v[4] if re.match(r'^(P|S)\b', v[4] or '') else ''
        dv = dv or SPELL_DV_FIX.get(name, '')
        out.append((name, sec or '', cat, typ, rng, dur, dv, dmg, short(r['src'])))
    return out + HAND_SPELLS

# spells whose DV sits in another column of the page (read from the PDF)
SPELL_DV_FIX = {'Anaphylaxis': '5', 'Ephedrine': '4',                   # Street Wyrd p.29
                'Babble': '3', 'Thieves’ Cant': '4', 'Chaff': '5',      # Street Wyrd p.35-36
                'Loki’s Musical Number': '5',                           # Street Wyrd p.43
                'Death Replay': '4'}                                    # Deadly Arts p.182
# Deus ex Arcana (p.102-107, 113) and Smooth Operations (p.108-110), checked by hand against the pages (the multi-column
# layout scrambles the parser): name, category, subtype, type, range, duration, DV, damage, source
_DA, _SO = 'Deus ex Arcana', 'Smooth Operations'
HAND_SPELLS = [
    ('Ansuz', 'Manipulation', '', 'M', 'LOS', 'I', '4', '', _DA),
    ('Binding of Peace', 'Manipulation', '', 'M', 'LOS', 'S', '4', '', _DA),
    ('Bless Weapon', 'Manipulation', '', 'P', 'Touch', 'S', '4', '', _DA),
    ('Cleansing', 'Manipulation', '', 'M', 'LOS (A)', 'L', '5', '', _DA),
    ("Druid's Mist", 'Manipulation', '', 'P', 'LOS (A)', 'S', '4', '', _DA),
    ('Fehu', 'Health', '', 'P', 'Touch', 'S', '5', '', _DA),
    ('Five Elements Blast', 'Combat', 'Indirect Combat', 'P', 'LOS', 'I', '9', 'P, Special', _DA),
    ('Force Multiplier', 'Illusion', '', 'M', 'Touch', 'S', '5', '', _DA),
    ('Friend or Foe', 'Manipulation', '', 'M', 'LOS', 'L', '6', '', _DA),
    ('Halt', 'Manipulation', '', 'P', 'LOS', 'I', '4', '', _DA),
    ('Ku', 'Combat', 'Direct Combat', 'P', 'LOS', 'I', '5', '', _DA),
    ('Malos Aires', 'Combat', 'Indirect Combat', 'P', 'LOS (A)', '5 (misprint)', '3', '', _DA),   # p.104 prints Duration "5"
    ("Nature's Bounty", 'Health', '', 'P', 'Touch', 'P', '4', '', _DA),
    ('Purify the Blood', 'Health', '', 'P', 'Touch', 'P', '5', '', _DA),
    ('Rainmaker', 'Manipulation', '', 'P', 'LOS (A)', 'L', '5', '', _DA),
    ('Romance', 'Health', '', 'M', 'Touch', 'S', '3', '', _DA),
    ('Sensory Projection', 'Illusion', '', 'P', 'Touch', 'S', '5', '', _DA),
    ('Shapechange', 'Manipulation', '', 'P', 'LOS', 'S', '5', '', _DA),
    ('Shape Earth', 'Manipulation', '', 'P', 'LOS', 'S', '4', '', _DA),
    ('Sound Barrier II', 'Manipulation', '', 'P', 'LOS (A)', 'S', '4', '', _DA),
    ('Detect Enemies, Extended', 'Detection', '', 'M', 'Touch', 'S', '4', '', _DA),
    ('Detect Enemies, Tactical', 'Detection', '', 'M', 'Touch', 'S', '5', '', _DA),
    ('Spatial Sense', 'Detection', '', 'P', 'Touch', 'S', '4', '', _DA),
    ('Spatial Sense, Extended', 'Detection', '', 'P', 'Touch', 'S', '5', '', _DA),
    ('Spatial Sense, Tactical', 'Detection', '', 'P', 'Touch', 'S', '6', '', _DA),
    ('Shift', 'Illusion', '', 'P', 'Touch', 'S', '5', '', _DA),
    ('Spirit Hold', 'Manipulation', '', 'M', 'LOS', 'S', '4', '', _DA),
    ('Stall Out', 'Manipulation', '', 'P', 'LOS', 'I', '5', '', _DA),
    ('Turn to Mud', 'Manipulation', '', 'P', 'LOS (A)', 'S', '5', '', _DA),
    ('Vacuum', 'Manipulation', '', 'P', 'LOS (A)', 'S', '6', '', _DA),
    ('Ward Evil', 'Voodoo', '', 'M', 'Touch', 'S', '4', '', _DA),                 # p.107 lists the category as Voodoo
    ('Find Scanners', 'Detection', '', 'P', 'LOS (A)', 'S', '3', '', _DA),
    ('Mind Jammer', 'Detection', '', 'P', 'Touch or LOS (A)', 'S', '4 (LOS (A): 5)', '', _DA),
    ('Messenger', 'Detection', '', 'M', 'Touch', 'I', '4', '', _DA),
    ('Antipathy', 'Health', '', 'M', 'Touch', 'S', '4', '', _SO),
    ('Arousal', 'Health', '', 'M', 'Touch', 'S', '3', '', _SO),
    ('Blackout', 'Manipulation', '', 'M', 'Touch', 'L', '5', '', _SO),
    ('Charm', 'Illusion', '', 'M', 'Touch', 'S', '5', '', _SO),
    ('Clear Thoughts', 'Health', '', 'M', 'Touch', 'P', '3', '', _SO),
    ('Cold Shower', 'Health', '', 'M', 'Touch', 'P', '3', '', _SO),
    ('Compel Truth', 'Manipulation', '', 'M', 'LOS', 'L', '4', '', _SO),
    ('Desire', 'Illusion', '', 'M', 'LOS', 'S', '4', '', _SO),
    ('Evil Eye', 'Illusion', '', 'M', 'LOS', 'S', '4', '', _SO),
    ('Paranoia', 'Illusion', '', 'M', 'LOS (A)', 'S', '6', '', _SO),
    ('Mental Fortitude', 'Health', '', 'M', 'Touch', 'S', '3', '', _SO),
    ('Nudge', 'Manipulation', '', 'M', 'Touch', 'L', '5', '', _SO),
    ('SideShow', 'Illusion', '', 'M', 'LOS', 'S', '3', '', _SO),
    ('Three Ring Circus', 'Illusion', '', 'M', 'LOS (A)', 'S', '5', '', _SO),
    ('Thought Recognition', 'Detection', '', 'M', 'Touch', 'S', '4', '', _SO),
    ('Area Thought Recognition', 'Detection', '', 'M', 'Touch', 'S', '6', '', _SO),
    ('Wingman', 'Detection', '', 'M', 'Touch', 'S', '3', '', _SO),
]

# ---------------- ADEPT POWERS / COMPLEX FORMS ----------------
def load_powers_supp():
    P = json.load(open(os.path.join(D, 'pc.json')))['powers']
    fix = {'(Element) (Weapon)': 'Elemental Missile (Element) (Weapon)', '(Element)': None}
    out = []; elem = iter(['Elemental Strike (Element)', 'Elemental Weapon (Element)'])
    for p in P:
        if p['src'].startswith('Core') or p['pp'] is None: continue
        n = p['name']
        if n == '(Element)': n = next(elem)
        elif n in fix: n = fix[n]
        if not n: continue
        m = re.search(r'max(?:imum)?\.?\s*(?:of\s*)?(\d+)', p['raw'])
        mx = int(m.group(1)) if m else (NO_MAX if p['lvl'] else 1)          # no stated max: none (data.NO_MAX)
        out.append((n, p['pp'], mx, '', 0, 0, short(p['src'])))
    # Smooth Operations p.110-112 and Deus ex Arcana p.168 (toxic adepts), entered by hand: name, PP, max level, ...
    out += [('Authoritative Tone', 0.5, NO_MAX, '', 0, 0, 'Smooth Operations'), ('Calming Voice', 0.5, NO_MAX, '', 0, 0, 'Smooth Operations'),
            ('Charismatic Endurance', 0.25, 1, '', 0, 0, 'Smooth Operations'), ('Facial Sculpt', 0.25, 4, '', 0, 0, 'Smooth Operations'),
            ('Lie Detector', 0.25, NO_MAX, '', 0, 0, 'Smooth Operations'), ('Pheromone Control', 0.5, 1, '', 0, 0, 'Smooth Operations'),
            ('Sharp Tongue', 1.0, 1, '', 0, 0, 'Smooth Operations'), ('Ventriloquism', 0.25, 1, '', 0, 0, 'Smooth Operations'),
            ('Plague Cloud', 0.5, 1, '', 0, 0, 'Deus ex Arcana'), ('Toxic Strike', 0.5, 1, '', 0, 0, 'Deus ex Arcana')]
    out += [('Counterstrike', 0.5, NO_MAX, '', 0, 0, 'Street Wyrd'), ('Freefall', 0.25, 3, '', 0, 0, 'Street Wyrd'),
            ('Great Leap', 0.25, NO_MAX, '', 0, 0, 'Street Wyrd'), ('Improved Mental Attribute', 1.0, NO_MAX, 'DETAIL', 1, 0, 'Street Wyrd')]
    seen = set(); res = []
    for o in out:
        if o[0] in seen: continue
        seen.add(o[0]); res.append(o)
    # use DETAIL for Improved Mental Attribute
    return [o if o[0] != 'Improved Mental Attribute' else ('Improved Mental Attribute', 1.0, NO_MAX, 'DETAIL', 1, 0, 'Street Wyrd') for o in res]

def load_forms_supp():
    C = json.load(open(os.path.join(D, 'pc.json')))['forms']
    out = []
    for c in C:
        if c['src'].startswith('Core'): continue
        n = 'Cyber Spike' if c['name'] == 'SHADOW' else c['name']
        v = c['vals']
        if n == 'Unravel Encryption': fv, dur = 'Encryption Rating', 'P'
        else: fv, dur = v[0], v[1].upper()
        out.append((n, fv, dur, 'Hack & Slash'))
    return out

# ---------------- MARTIAL ARTS (Firing Squad p.97-103, Deadly Arts p.48) ----------------
MARTIAL_ARTS = [
    ('52 Blocks', 'Mobility, Striking', 'Elbows In', 'Firing Squad'),
    ('Aikido', 'Grappling', 'Sacrifice Throw', 'Firing Squad'),
    ('Arnis', 'Weapon', 'Two-Weapon Fighting', 'Firing Squad'),
    ('Bartitsu', 'Weapon', 'Parry', 'Firing Squad'),
    ('Boxing', 'Mobility, Striking', 'Mean Right Hook', 'Firing Squad'),
    ('Capoeira', 'Mobility, Striking', 'Feint', 'Firing Squad'),
    ('Carromeleg', 'Mobility, Striking, Weapon', 'Bending of the Reed (Melee)', 'Firing Squad'),
    ('Chakram Fighting', 'Ranged', 'Pin', 'Firing Squad'),
    ('Close Quarters Combat/Combatives', 'Grappling, Mobility', 'Releasing Talons', 'Firing Squad'),
    ('European Fencing', 'Weapon', 'Half-Sword', 'Firing Squad'),
    ('European Fencing (Ballestra)', 'Weapon', 'Ballestra', 'Firing Squad'),
    ('European Fencing (Polearms)', 'Weapon (polearms only)', 'Multiple Opponent Offense', 'Deadly Arts'),
    ('Gun Kata/Gun Fu', 'Mobility, Ranged', 'Close-Quarters Firearms', 'Firing Squad'),
    ('Hapsum-Do', 'Grappling, Striking', 'Meridian Strike', 'Firing Squad'),
    ('Jeet Kune Do/Mixed Martial Arts', 'Grappling, Striking', 'Sweep the Leg', 'Firing Squad'),
    ('Jogo do Pau', 'Weapon', 'Threatening Edge', 'Firing Squad'),
    ('Jujutsu', 'Grappling', 'Joint Lock', 'Firing Squad'),
    ('Karate', 'Striking', 'Tameshiwari', 'Firing Squad'),
    ('Kenjutsu', 'Weapon', 'Iaijutsu', 'Firing Squad'),
    ('Kickboxing', 'Grappling, Striking', 'Ti Khao', 'Firing Squad'),
    ('Knight Errant Tactical', 'Grappling, Ranged, Striking', 'Multiple Opponent', 'Firing Squad'),
    ('Kung Fu', 'Mobility, Striking', 'Drunken Boxing', 'Firing Squad'),
    ('Kung Fu (Eighteen Weapons)', 'Mobility, Weapon', 'Tricking', 'Firing Squad'),
    ('Kyujutsu', 'Ranged', 'Pin', 'Firing Squad'),
    ('Naginatajutsu', 'Weapon (polearms only)', "Adder's Ambush", 'Deadly Arts'),
    ('Ninjutsu', 'Mobility, Striking', 'Dim Mak', 'Firing Squad'),
    ('Okichitaw', 'Grappling, Ranged', 'Close-Quarter Firearms', 'Firing Squad'),
    ('Oni-ryu Taijutsu', 'Grappling, Mobility, Striking', 'Oaken Stance', 'Firing Squad'),
    ('Parkour', 'Mobility', 'Rolling Clouds', 'Firing Squad'),
    ('Sangre y Acero', 'Striking, Weapon', 'Iron Limbs', 'Firing Squad'),
    ('Tae Kwon Do', 'Striking', 'Flying Kick', 'Firing Squad'),
    ('The Cowboy Way', 'Weapon', 'Entanglement', 'Firing Squad'),
    ('Tokushinryu', 'Weapon (polearms only)', 'Whirlwind Slash', 'Deadly Arts'),
    ('Wildcat', 'Grappling, Ranged, Striking', 'Releasing Talons', 'Firing Squad'),
    ('Wrestling', 'Grappling', 'Sacrifice Throw', 'Firing Squad'),
]
MA_STYLE_KARMA, MA_TECH_KARMA = 7, 5   # Firing Squad, Learning Martial Arts table

# ---------------- METATYPES + METAVARIANTS (Companion p.90-91) ----------------
# name, base, Bod, Agi, Rea, Str, Wil, Log, Int, Cha, Edge, built tough, karma, adj A-E (None = n/a), racial, source
METAVARIANTS = [
    ('Duende (Dour)', 'Dwarf', 7, 6, 8, 6, 7, 6, 7, 6, 6, 0, 10, (13, 11, 9, 4, 1), 'Allergy (Sunlight, Extreme), Low-Light Vision, Thermographic Vision, Toxin Resistance, Unusual Hair'),
    ('Gnome', 'Dwarf', 4, 6, 6, 4, 7, 7, 6, 6, 6, 0, 5, (13, 11, 9, 4, 1), 'Magic Resistance, Neoteny, Thermographic Vision, Toxin Resistance'),
    ('Hanuman', 'Dwarf', 6, 7, 6, 7, 6, 6, 7, 6, 6, 0, 5, (12, 10, 9, 4, 1), 'Low-Light Vision, Monkey Paws, Prehensile Tail, Toxin Resistance, Unusual Hair (Body)'),
    ('Koborokuru', 'Dwarf', 7, 6, 6, 7, 7, 6, 6, 6, 6, 0, 5, (13, 11, 9, 4, 1), 'Celerity, Thermographic Vision, Toxin Resistance, Unusual Hair'),
    ('Menehune', 'Dwarf', 7, 7, 5, 7, 6, 6, 6, 6, 6, 0, 5, (12, 10, 9, 4, None), 'Thermographic Vision, Toxin Resistance, Underwater Vision, Webbed Digits'),
    # Deus ex Arcana p.152 gives only the maxima (Magic 8: METAVARIANT_MAGIC_MAX) and "Cannot have Resonance, Low-Light Vision";
    # the Karma cost and adjustment points are set like Companion's dwarf metavariants (not in the book)
    ('Vazimbia', 'Dwarf', 6, 6, 5, 5, 8, 5, 6, 8, 5, 0, 5, (13, 11, 9, 4, 1),
     'Low-Light Vision. Cannot have Resonance. Karma cost and adjustment points are not in the book: set like the Companion dwarf metavariants',
     'Deus ex Arcana'),
    ('Dalakitnon', 'Elf', 6, 7, 6, 6, 6, 8, 7, 8, 6, 0, 5, (None, 11, 9, 4, 1), 'Allergy (Spices, Moderate), Gender Transmorphism, Low-Light Vision'),
    ('Dryad', 'Elf', 6, 7, 6, 5, 6, 6, 6, 8, 6, 0, 5, (None, 11, 9, 4, 1), 'Glamour, Low-Light Vision, Symbiosis'),
    ('Nocturna', 'Elf', 5, 8, 6, 6, 6, 6, 6, 7, 6, 0, 5, (None, 10, 8, 4, 1), 'Allergy (Sunlight, Mild), Low-Light Vision, Keen-Eared, Nocturnal, Unusual Hair (Colored Fur)'),
    ('Wakyambi', 'Elf', 6, 7, 6, 6, 6, 6, 6, 7, 7, 0, 10, (None, 12, 9, 4, None), 'Celerity, Elongated Limbs, Low-Light Vision'),
    ('Xapiri Thëpé', 'Elf', 6, 7, 6, 6, 6, 6, 6, 7, 6, 0, 5, (None, 10, 8, 4, 1), 'Allergy (Pollutants, Mild), Bioluminescence (UV Spectrum), Low-Light Vision, Photometabolism'),
    ('Nartaki', 'Human', 8, 8, 6, 8, 6, 6, 6, 6, 6, 0, 10, (None, None, 10, 4, None), 'Shiva Arms (1 or 2), Striking Skin Pigmentation. Bod/Agi/Str max adjusted for Shiva Arms; Karma 5 or 10'),
    ('Valkyrie', 'Human', 7, 6, 6, 7, 6, 6, 6, 6, 6, 0, 15, (None, 11, 10, 4, None), 'Functional Wings (Type 2)'),
    ('Hobgoblin', 'Ork', 6, 6, 6, 7, 6, 6, 6, 7, 6, 0, 5, (13, 11, 9, 4, 1), 'Fangs, Low-Light Vision, Extravagant Eyes, Poor Self Control (Vindictive)'),
    ('Ogre', 'Ork', 9, 6, 5, 8, 7, 6, 6, 6, 6, 0, 5, (13, 11, 9, 4, 1), 'Low-Light Vision, Ogre Stomach'),
    ('Oni', 'Ork', 8, 7, 6, 7, 6, 6, 6, 7, 6, 0, 5, (13, 11, 9, 4, 1), 'Low-Light Vision, Striking Skin Pigmentation'),
    ('Satyr', 'Ork', 7, 6, 7, 7, 6, 6, 6, 6, 6, 0, 10, (13, 11, 9, 4, None), 'Low-Light Vision, Satyr Legs'),
    ('Cyclops', 'Troll', 9, 5, 6, 10, 6, 6, 6, 5, 6, 2, 5, (13, 11, 9, 4, 1), 'Built Tough 2, Cyclopean Eye, Thermographic Vision'),
    ('Fomorian', 'Troll', 9, 6, 6, 8, 6, 6, 6, 7, 6, 2, 10, (14, 11, 9, 4, None), 'Built Tough 2, Magic Resistance, Thermographic Vision'),
    ('Giant', 'Troll', 9, 5, 6, 10, 6, 6, 6, 5, 6, 2, 5, (14, 11, 9, 4, 1), 'Built Tough 2, Dermal Alteration (Bark), Thermographic Vision'),
    ('Minotaur', 'Troll', 10, 5, 6, 9, 6, 6, 6, 5, 6, 2, 5, (13, 11, 9, 4, 1), 'Built Tough 2, Goring Horns, Thermographic Vision'),
    ('Centaur (metasapient)', 'Metasapient', 8, 6, 6, 9, 6, 6, 6, 6, 6, 0, 15, (13, 11, 9, 4, None), 'Low-Light Vision, Magic Sense, Search, Thermographic Vision, Natural Weapon (Kick 3S), Movement 10/20/+4'),
    ('Merrow (metasapient)', 'Metasapient', 9, 6, 6, 9, 6, 6, 6, 6, 6, 2, 15, (13, 11, 9, 5, None), 'Biosonar, Built Tough 2, Dual Natured, Low-Light Vision, Underwater Vision, swim movement'),
    ('Naga (metasapient)', 'Metasapient', 8, 7, 6, 9, 7, 6, 6, 7, 6, 2, 15, (11, 9, 4, 2, None), 'Armor 4, Built Tough 2, Cold-Blooded, Dual Natured, Guard, Natural Weapon (Bite 3P), Venom'),
    ('Pixie (metasapient)', 'Metasapient', 3, 8, 8, 2, 8, 7, 7, 8, 6, 0, 10, (12, 10, 9, 4, None), 'Astral Perception, Allergy (Iron, Medium), Concealment (Self), Flight, Vanishing'),
    ('Sasquatch (metasapient)', 'Metasapient', 10, 6, 6, 10, 6, 6, 6, 6, 6, 0, 10, (14, 11, 9, 4, None), 'Dual Natured, Mimicry, Movement as Troll, Natural Weapon (Claws 3P)'),
]
METAVARIANT_MAGIC_MAX = {'Vazimbia': 8}          # Magic max when not 6
METATYPE_PAGE = {'Companion': 90, 'Deus ex Arcana': 152, 'Core (HK)': 64}

# ---------------- LIFESTYLES (Lifestyles of the Shadowy & Infamous p.3) ----------------
LIFESTYLE_TIERS = [('Street', 0, 0), ('Street', 100, 1), ('Street', 200, 2), ('Street', 300, 3), ('Street', 400, 4),
                   ('Squatter', 500, 5), ('Squatter', 800, 6), ('Squatter', 1100, 7), ('Squatter', 1400, 8), ('Squatter', 1700, 9),
                   ('Low', 2000, 10), ('Low', 2600, 11), ('Low', 3200, 12), ('Low', 3800, 13), ('Low', 4400, 14),
                   ('Middle', 5000, 15), ('Middle', 6000, 16), ('Middle', 7000, 17), ('Middle', 8000, 18), ('Middle', 9000, 19),
                   ('High', 10000, 20), ('High', 15000, 21), ('High', 20000, 22), ('High', 25000, 23), ('High', 30000, 24),
                   ('High', 35000, 25), ('High', 40000, 26), ('High', 45000, 27), ('High', 50000, 28), ('High', 55000, 29),
                   ('Luxury', 100000, 30)]
LIFESTYLES_ALL = [(f'{n} ({lp} LP)' if True else n, c) for n, c, lp in LIFESTYLE_TIERS]

# ---------------- GEAR (normalized tables + vehicles) ----------------
JUNK = re.compile(r'\b(their|with the|the ha|to rem|standb|also|Strikes|Recharge|Sacri|Rect|On Security|A Wireless|Warclub their)\b|^With |^\d|>', re.I)
# Extra Core tables not in the hand-checked list (name fixes / category overrides)
CORE_EXTRA = {
    'Scratch-built junk': ('RCC: Scratch-built junk', 'Electronics'), 'Allegiance Control': ('RCC: Allegiance Control Center', 'Electronics'),
    'Center Essy Motors': ('RCC: Essy Motors DroneMaster', 'Electronics'), 'DroneMaster Horizon Overseer': ('RCC: Horizon Overseer', 'Electronics'),
    'Maersk Spider': ('RCC: Maersk Spider', 'Electronics'), 'Vulcan Liegelord': ('RCC: Vulcan Liegelord', 'Electronics'),
    'Proteus Poseidon': ('RCC: Proteus Poseidon', 'Electronics'), 'Transys Eidolon': ('RCC: Transys Eidolon', 'Electronics'),
    'Ares Red Dog Series': ('RCC: Ares Red Dog Series', 'Electronics'), 'Aztechnology Tlaloc': ('RCC: Aztechnology Tlaloc', 'Electronics'),
    'Rigger Interface': ('Rigger interface', 'Vehicle Mod'), 'Standard Weapon Mount': ('Standard weapon mount', 'Vehicle Mod'),
    'Heavy Weapon Mount': ('Heavy weapon mount', 'Vehicle Mod'), 'Manual Operation': ('Manual operation (weapon mount)', 'Vehicle Mod'),
    'Gas-vent system': ('Gas-vent system', 'Weapon Accessory'), 'Gyro mount': ('Gyro mount', 'Weapon Accessory'),
    'Hidden arm slide': ('Hidden arm slide', 'Weapon Accessory'), 'Laser sight': ('Laser sight', 'Weapon Accessory'),
    'Quick-draw holster': ('Quick-draw holster', 'Weapon Accessory'), 'Shock pad': ('Shock pad', 'Weapon Accessory'),
    'Silencer/suppressor': ('Silencer/suppressor', 'Weapon Accessory'), 'Smart firing platform': ('Smart firing platform', 'Weapon Accessory'),
    'Smartgun system, internal': ('Smartgun system, internal', 'Weapon Accessory'), 'Smartgun system, external': ('Smartgun system, external', 'Weapon Accessory'),
    'Spare clip': ('Spare clip', 'Weapon Accessory'), 'Speed loader': ('Speed loader', 'Weapon Accessory'), 'Tripod': ('Tripod', 'Weapon Accessory'),
    'Anti-vehicle Rocket': ('Rocket, anti-vehicle', 'Ranged'), 'Fragmentation': ('Rocket, fragmentation', 'Ranged'),
    'Rocket High Explosive': ('Rocket, high explosive', 'Ranged'), 'Ares Super Squirt': ('Ares Super Squirt', 'Ranged'),
    'Parashield DART': ('Parashield DART pistol', 'Ranged'), 'Aztechnology': ('Aztechnology Striker (missile launcher)', 'Ranged'),
    'Striker Onotari Interceptor': ('Onotari Interceptor (missile launcher)', 'Ranged'),
    'Internal Air Tank (Rating 1-4)': ('Internal air tank', 'Cyberware'), 'Muscle Replacement (Rating 1-4)': ('Muscle replacement', 'Cyberware'),
    'Cortex area bomb': ('Cortex bomb, area', 'Cyberware'), 'Biochromatic Tattoos': ('Biochromatic tattoos', 'Bioware'),
    'Tutorsoft': ('Tutorsoft', 'Electronics'), 'Directional microphone': ('Directional microphone', 'Electronics'),
    'They’r Laser mic': ('Laser microphone', 'Electronics'), 'Lock': ('Lock', 'Misc'), 'Maglock': ('Maglock', 'Misc'), 'Keypad': ('Keypad', 'Misc'),
    'Card reader': ('Card reader', 'Misc'), 'Biometric reader': ('Biometric reader', 'Misc'), 'Miniwelder fuel canister': ('Miniwelder fuel canister', 'Misc'),
    'Glue sprayer': ('Glue sprayer', 'Misc'), 'Chem patch': ('Chem patch', 'Misc'),
}
for n in ['CS/Tear Gas', 'Gamma-Scopolamine', 'Narcoject', 'Nausea Gas', 'Neuro-Stun VIII', 'Neuro-Stun IX', 'Neuro-Stun X', 'Pepper Punch', 'Seven-7']:
    CORE_EXTRA[n] = (n, 'Toxin')
for n in ['Alcohol', 'Bliss', 'Cram', 'Deepweed', 'Jazz', 'Kamikaze', 'Long Haul', 'Nitro', 'Novacoke', 'Psyche', 'Zen']:
    CORE_EXTRA[n] = (n, 'Drug')
DC_MODS_OK = {'Oil Slick Sprayer', 'Road Strip Ejector', 'Spike Strip', 'Gas Dispersal System', 'Zapper Strip', 'Racing Tires', 'RAM Plating',
              'GridLink', 'Passive Stealth Features', 'Countermeasures (ECM)', 'Version 1 (Gas Dispersal Security System)'}
GUNRACK_MELEE = ('blade', 'club', 'exotic melee', 'unarmed', 'clothing')

def _avail(s):
    m = re.match(r'^(\d+)\s*\(?([LIR])?\)?', (s or '').replace(' ', ''))
    return (int(m.group(1)), (m.group(2) or '').replace('R', 'L')) if m else (0, '')

# Body Shop sections by line range of `pdftotext -layout` output (PDF pages 88-93 = Nanotech, 94-104 = Geneware)
BODY_SHOP_NANOTECH = (5905, 6328)
BODY_SHOP_GENEWARE = (6328, 7088)
GENE_FIX = {'Age Rejuvenation Leónization': 'Age Rejuvenation: Leónization', 'Augmented Healing Cellular Repair': 'Cellular Repair',
            'Genetic Regeneration (with': 'Genetic Regeneration (with implants)', 'Pathogen Resistance': 'Pathogen Resistance (general)',
            '(general) Pathogen Resistance': 'Pathogen Resistance (specific)', '(specific) Radiation Tolerance': 'Radiation Tolerance',
            'Genotype Enhancement Alpha Factor': 'Alpha Factor', 'Sensory Enhancements Enhanced Senses': 'Enhanced Senses',
            'Complementary Genetic Mods Cerebellum Booster Enhancer': 'Cerebellum Booster Enhancer'}
# cyberware rows the table parser lost (Body Shop p.39): name, avail, legal, cost (+ contents), essence, capacity, notes
CYBER_EXTRA = [('Biomonitor (cyberware)', 3, '', 5000, 0.1, '[1]', 'Implanted biomonitor; factors your other augmentations into its readings. Wireless: syncs with auto-injectors'),
               ('Expanded reservoir (auto-injector)', 1, '', 250, 0, '', 'Add-on for an auto-injector: holds 5 doses of one drug (cost + 5 doses of contents)'),
               ('Killswitch (1 dose)', 4, 'I', 750, 0, '', 'Auto-injector the user cannot control: dispenses on preset conditions or its owner\'s signal (cost + contents)')]
# rows the table parser lost (Body Shop p.94): name, rmin, rmax, avail, legal, cost, cost/rating, ess, ess/rating, stats
GENE_EXTRA = [('Optimized Trauma Response', 1, 4, 3, '', 0, 15000, 0, 0.05, 'Treatment Time Rating x 2 weeks'),
              ('Adapsin Therapy', 0, 0, 5, 'L', 30000, 0, 0.1, 0, 'Treatment Time 2 weeks')]

# Armor fixes: real names for armor rows whose names were clipped in the PDF layout; None = drop (ambiguous)
ARMOR_FIX = {('Firing Squad', 'Sacri'): 'Murder Armor', ('Firing Squad', 'Ld Hunt'): 'Wild Hunt', ('Firing Squad', 'Combat'): 'Globetrotter',
             ('Firing Squad', 'Kind Patter'): 'NightShade/Moonsilver Line', ('Firing Squad', 'Secu'): None, ('Firing Squad', 'The Nuy'): None,
             ('Deadly Arts', 'Armored'): 'Ares Armored Survivalist', ('Deadly Arts', 'Backpack'): None, ('Deadly Arts', 'GEA Shield 6'): 'Shield Bearer',
             ('Deadly Arts', 'Basic'): 'Basic (military armor)', ('Deadly Arts', 'Recovery'): 'Recovery (military armor)',
             ('Deadly Arts', 'Twitch'): 'Twitch (military armor)', ('Deadly Arts', 'Vulture'): 'Vulture (military armor)',
             ('Deadly Arts', 'Wrecker'): 'Wrecker (military armor)', ('Deadly Arts', 'Citadel'): None}
# armor rows the parser lost (Deadly Arts p.~120): name, DR, social, capacity, avail, legal, cost
ARMOR_EXTRA = [('Armored Backpack', 2, -1, 2, 3, '', 250), ('Backpack (armor)', 0, 0, 2, 2, '', 50), ('Body Armor Bag', 2, -4, 3, 2, '', 750)]
# armor accessories (Deadly Arts): name, capacity, avail, legal, cost, cost per rating
ARMOR_ACC_EXTRA = [('Flotation Collar', '[3]', 3, '', 100, 0), ('Groin Protection Panel', '[2]', 2, '', 75, 0),
                   ('ParaPlate', '[Rating x 2]', 9, 'I', 0, 3000), ('Quick Release', '[3]', 2, '', 400, 0)]

def load_gear_supp(existing_names):
    import normalize
    G = [g for g in json.load(open(os.path.join(D, 'sgear.json'))) if short(g['src']) not in HAND_GEAR_BOOKS]
    # Body Shop sub-rows named only by their variant ("Basic", "Small", ...): give them their parent's name; None = drop (bad row)
    REN = {(l, o): n for l, o, n, _ in json.load(open(os.path.join(D, 'bodyshop_rename.json')))}
    G2 = []
    for g in G:
        k = (g['line'], g['name'])
        if g['src'] == 'Body Shop' and k in REN:
            if REN[k] is None: continue
            g = dict(g, name=REN[k])
        G2.append(g)
    G = G2
    # multi-line table rows (pmulti.py): rated items like Internal router, Skill hardwires, Cerebellum booster
    if os.path.exists(os.path.join(D, 'multi.json')):
        import normalize
        MULTI_RENAME = {'(5 doses)': None, 'Leónization': None, 'Swimming': 'Cybertail, swimming', 'Dynamic': 'Camouflage (dynamic)',
                        'Reproductive': 'Reproductive replacement', 'Replacement limb': 'Replacement limb (cultured)',
                        'Attribute Ra': 'Critter augmentation: Attribute', 'Critter Power Ra': 'Critter augmentation: Critter Power',
                        'Natural Bioware': 'Critter augmentation: Natural Bioware', 'Awakening': 'Critter augmentation: Awakening',
                        'Critter Power': 'Critter augmentation: Critter Power (implanted)', 'Dampening': 'Critter augmentation: Dampening',
                        'Severing': 'Critter augmentation: Severing', 'Move-by-wire system': 'Move-by-wire system 1',
                        'Move-by-wire system (2)': 'Move-by-wire system 2'}
        rows = json.load(open(os.path.join(D, 'multi.json')))
        rated = {}; av_mult = {}
        for r in rows:
            for lab, c in zip(r['hdr'][1:], r['cells'][1:]):     # availability given as 'Rating x N'
                m2 = re.match(r'^Rating x (\d+)\s*\(?([LI])?\)?$', c.strip())
                if lab.startswith('AVAIL') and m2: av_mult[r['line']] = (int(m2.group(1)), m2.group(2) or '')          # pull '(rating 1–3)' out of the name (the en dash fails the name check)
            m = re.search(r'\s*\(rating (\d+)\s*[–-]\s*(\d+)\)', r['cells'][0], re.I)
            if m:
                r['cells'][0] = r['cells'][0][:m.start()] + r['cells'][0][m.end():]
                rated[r['line']] = (int(m.group(1)), int(m.group(2)))
        existing = {x.lower() for x in existing_names} | {g_['name'].lower() for g_ in G}
        for g in normalize.normalize(rows):
            n = g['name']
            if n in MULTI_RENAME:
                n = MULTI_RENAME[n]
                if n is None: continue
                g['name'] = n
            if g['line'] in rated: g['rmin'], g['rmax'] = rated[g['line']]
            if g['line'] in av_mult: g['avail'], g['avail_r'], g['legal'] = 0, av_mult[g['line']][0], av_mult[g['line']][1]
            if ('critter ' + n.lower()) in existing or n.lower() in existing: continue   # critter-limb tables duplicate the Critter … items
            if n.startswith('Critter augmentation'): g['cat'] = 'Bioware'
            G.append(g)
    core = normalize.normalize([r for r in json.load(open(os.path.join(D, 'tall.json'))) if r['src'].startswith('Core')])
    for g in core:
        if g['name'] in CORE_EXTRA:
            g['name'], g['cat'] = CORE_EXTRA[g['name']]
            G.append(g)
    out = []; seen = {n.lower() for n in existing_names}
    for g in G:
        n = re.sub(r'^(\w+(?: \w+)?) \1\b', r'\1', g['name']).strip()
        n = re.sub(r'^(CODEMODS|PROCESSOR CODEMODS|ATTRIBUTE CODEMODS|CORE CODEMODS)\s+', '', n)
        n = re.sub(r'^SH (?=Synthetic)', '', n)
        if re.match(r'^(Adds|Removes|Reduces) ', n): continue
        if n == 'In Urge Stopper': continue      # garbled duplicate of 'Urge Stopper'
        if JUNK.search(n) or len(n) < 3 or re.match(r'^[A-Z]{3,}$', n) or re.match(r'^[A-Z] ', n): continue
        if re.match(r'^Rating \d+$', n): continue
        if (g['src'], n) in ARMOR_FIX:
            n = ARMOR_FIX[(g['src'], n)]
            if n is None: continue
        if g['src'] == 'Deadly Arts' and n in {x[0] for x in ARMOR_ACC_EXTRA}:
            g['cat'] = 'Armor Accessory'
        # Firing Squad's GEAR|CAPACITY tables are armor accessories (harness pouches, holsters, weaves, plates)
        if g['src'] == 'Firing Squad' and g['cat'] == 'Weapon Accessory':
            g['cat'] = 'Armor Accessory'
            n = re.sub(r'^(Notes: Gear Access|Holster) (MEMS)', r'\2', n)
        # cyberlimbs (Body Shop): limbs, skulls, torsos, tails, exoframes and critter-limb accessories
        if g['src'] == 'Body Shop' and (re.search(r'Cyberlimb|Cyberskull|Cybertorso|Cybertail|Exoframe', n) or re.search(r'cyberlimb|exoframe', g['sub'] or '', re.I)):
            g['cat'] = 'Cyberlimb'
            n = {'Augmented Cyberlimb, Synthetic Augmented Cyberlimb, Obvious': 'Augmented Cyberlimb, Obvious',
                 'Augmented Cyberlimb, Synthetic Augmented Cyberlimb': 'Augmented Cyberlimb, Synthetic',
                 'Obvious Aquatic Cybertail, Synthetic': 'Aquatic Cybertail, Synthetic'}.get(n, n)
            if (g['sub'] or '').lower().startswith('critter') and not n.startswith('Critter'):
                n = 'Critter ' + n
        if n.lower() in seen: continue
        stats = re.sub(r'\s*,?\s*>.*$', '', g['stats']).strip(' ,')
        if g['src'] == 'Body Shop' and 'line' in g:
            if BODY_SHOP_NANOTECH[0] <= g['line'] < BODY_SHOP_NANOTECH[1]: g['cat'] = 'Nanotech'
            elif BODY_SHOP_GENEWARE[0] <= g['line'] < BODY_SHOP_GENEWARE[1]:
                g['cat'] = 'Geneware'
                n = GENE_FIX.get(n, n)
                if n.lower() in seen: continue
        seen.add(n.lower())
        out.append((n, g['cat'], g['sub'] or g['cat'], g['rmin'], g['rmax'], g['avail'], g['avail_r'], g['legal'], g['cost'], g['cost_r'],
                    g['ess'], g['ess_r'], g['cap'], g['dr'], '', 0, 0, 0, 0, stats, short(g['src'])))
    for n, dr, soc, cap, av, lg, cost in ARMOR_EXTRA:
        if n.lower() not in seen:
            seen.add(n.lower())
            out.append((n, 'Armor', 'Armor', 0, 0, av, 0, lg, cost, 0, 0, 0, str(cap), dr, '', 0, 0, 0, 0, f'Dr +{dr}, Social {soc}', 'Deadly Arts'))
    for n, cap, av, lg, cost, cost_r in ARMOR_ACC_EXTRA:
        if n.lower() not in seen:
            seen.add(n.lower())
            out.append((n, 'Armor Accessory', 'Armor accessory', 1 if cost_r else 0, 3 if cost_r else 0, av, 0, lg, cost, cost_r, 0, 0, cap, 0, '', 0, 0, 0, 0,
                        'Reduces DV by Rating (magical/dual-natured attacks), single use' if n == 'ParaPlate' else '', 'Deadly Arts'))
    # Body Shop rows the table parsers missed (bodyshop_extra.json, checked by hand against the tables)
    for n, cat, sub, rmin, rmax, av, av_r, lg, cost, cost_r, ess, ess_r, cap, st, _pg in json.load(open(os.path.join(D, 'bodyshop_extra.json'))):
        if n.lower() not in seen:
            seen.add(n.lower())
            out.append((n, cat, sub, rmin, rmax, av, av_r, lg, cost, cost_r, ess, ess_r, cap, 0, '', 0, 0, 0, 0, st, 'Body Shop'))
    for n, av, lg, cost, ess, cap, st in CYBER_EXTRA:
        if n.lower() not in seen:
            seen.add(n.lower())
            out.append((n, 'Cyberware', 'Cyberware', 0, 0, av, 0, lg, cost, 0, ess, 0, cap, 0, '', 0, 0, 0, 0, st, 'Body Shop'))
    for n, rmin, rmax, av, lg, cost, cost_r, ess, ess_r, st in GENE_EXTRA:
        if n.lower() not in seen:
            seen.add(n.lower())
            out.append((n, 'Geneware', 'Gene therapy', rmin, rmax, av, 0, lg, cost, cost_r, ess, ess_r, '', 0, '', 0, 0, 0, 0, st, 'Body Shop'))
    E = json.load(open(os.path.join(D, 'extra.json')))
    def add(n, cat, sub, av, lg, cost, cost_r, stats, src):
        n = re.sub(r'PACK ([A-F]) PACK$', r'PACK \1', n)
        if n.lower() in seen: return
        seen.add(n.lower())
        out.append((n, cat, sub, 1 if cost_r else 0, 6 if cost_r else 0, av, 0, lg, cost, cost_r, 0, 0, '', 0, '', 0, 0, 0, 0, stats, src))
    for g in E['gunrack']:
        cat = 'Melee' if g['type'].lower() in GUNRACK_MELEE else 'Ranged'
        nm = re.sub(r'\b(Ii|Iii|Vi|Xi|Xxl|Tmp|Cmdt|Ebr|Ms|Hk|Pjss|Ak)\b', lambda m: m.group(1).upper(), g['name'])
        av, lg = _avail(g['avail'])
        add(nm, cat, g['type'].capitalize(), av, lg, g['cost'], 0, g['stats'], 'Gun Rack')
    for p in E['preps']:
        add(p['name'], 'Magical', 'Alchemical preparation', 0, '', p['cost'], 0, p['stats'], 'Street Wyrd')
    for p in E['packs']:
        add(p['name'], 'Misc', 'PACK (gear bundle)', 0, '', p['cost'], 0, p['stats'], 'Companion')
    for m in E['dcmods']:
        if m['name'] not in DC_MODS_OK: continue
        nm = 'Gas dispersal security system' if m['name'].startswith('Version 1') else m['name']
        av, lg = _avail(m['avail'])
        c = re.search(r'([\d,]+)\s*¥', m['cost'])
        per = bool(re.search(r'Rating|x Rating', m['cost']))
        cost = float(c.group(1).replace(',', '')) if c else 0
        add(nm, 'Vehicle Mod', 'Vehicle mod', av, lg, 0 if per else cost, cost if per else 0, re.sub(r'\s{2,}.*$', '', m['cost']), 'Double Clutch')
    # Core vehicle/drone tables (pveh.parse_table -> veh_core.json): before row-scan so these cleaner rows win
    vc = os.path.join(D, 'veh_core.json')
    if os.path.exists(vc):
        for v in json.load(open(vc)):
            n = v['name'].strip()
            if n.lower() in seen: continue
            seen.add(n.lower())
            s = v['stats'] + [''] * 10
            stats = ', '.join(f'{l} {x}' for l, x in zip(['Hand', 'Accel', 'Spd Int', 'Top Spd', 'Body', 'Armor', 'Pilot', 'Sensor', 'Seats'], s[:9]))
            m = re.match(r'^(\d+)', s[9] or '')
            cost = float(v['cost'].replace('¥', '').replace(',', '')) if v['cost'] else 0
            cat = 'Drone' if 'DRONE' in (v['kind'] or '') else 'Vehicle'
            out.append((n, cat, (v['kind'] or '').title(), 0, 0, int(m.group(1)) if m else 0, 0, '', cost, 0, 0, 0, '', 0, '', 0, 0, 0, 0, stats, 'Core (HK)'))
    # software the parsers missed: name, rmin, rmax, avail, avail/rating, legal, cost, cost/rating, stats, source
    for (n, rmin, rmax, av, avr, lg, cost, costr, st, src) in SOFTWARE_EXTRA:
        if n.lower() in seen: continue
        seen.add(n.lower())
        out.append((n, 'Software', 'Software', rmin, rmax, av, avr, lg, cost, costr, 0, 0, '', 0, '', 0, 0, 0, 0, st, src))
    # clearly-identified items whose table rows the parsers mangled (values as printed in the books)
    for (n, cat, sub, av, lg, cost, stats, src) in MANUAL_EXTRA:
        if n.lower() in seen: continue
        seen.add(n.lower())
        out.append((n, cat, sub, 0, 0, av, 0, lg, cost, 0, 0, 0, '', 0, '', 0, 0, 0, 0, stats, src))
    out += load_rowscan(seen)
    V = json.load(open(os.path.join(D, 'veh.json')))
    for v in V:
        n = v['name'].strip()
        if n.lower() in seen: continue
        seen.add(n.lower())
        s = v['stats'] + [''] * 9
        stats = f"Hand {s[0]}, Accel {s[1]}, Spd Int {s[2]}, Top Spd {s[3]}, Body {s[4]}, Armor {s[5]}, Pilot {s[6]}, Sensor {s[7]}, Seats {s[8]}"
        m = re.match(r'^(\d+)\s*\(?([LIR])?\)?', v['avail'])
        av = int(m.group(1)) if m else 0
        lg = (m.group(2) or '').replace('R', 'L') if m else ''
        cost = float(v['cost'].replace('¥', '').replace(',', ''))
        sub = (v['type'] or 'vehicle').replace('RA) (', '')
        cat = 'Drone' if 'drone' in sub.lower() else 'Vehicle'
        out.append((n, cat, sub[:30], 0, 0, av, 0, lg, cost, 0, 0, 0, '', 0, '', 0, 0, 0, 0, stats, short(v['src'])))
    return out


# ---------------- Row-scan additions (prowscan.py -> rowscan.json) ----------------
ROW_JUNK = {'SA', 'SS', 'SA/BF', 'SA/FA', 'SA/BF/FA', 'SS/SA', 'SS/SA/BF', 'BF/FA', 'FA', 'Exotic', 'Thrown', 'Unarmed', 'Blade', 'Blades', 'Clubs',
            'Missile', 'Rifle', 'Rifles', 'Assault Cannon', 'BIII', 'BII', 'BI', 'Top or Under', 'Under', 'RATINGS', 'AMMO', 'AVAILABILITY', 'SPD',
            'TOP', 'Mini/Micro', 'Energy', 'AC', 'MG', 'HMG', 'LMG', 'MMG', 'Gun', 'Heavy', 'Platinum', 'Diamond', 'Synthetic', 'Swimming',
            'Permanent', 'Temporary', 'Cybernetic', 'One-hand', 'Armor', 'Attribute increase', 'Slide', 'Attribute', 'Critter Power',
            'Natural Bioware', 'I/ID', 'CM', 'MOVE', 'Defense Rating: 1', 'As grenade', 'All stats as weapon', 'By Shell', 'By Bomb', 'Guided',
            'Light Pistol 2P', 'Heavy Bow 4P', 'Kusarigama Exotic', 'Head or small area', 'Cleaner', 'Ex', 'Shade', 'Severing', 'INDEX //',
            'Lamprey/Sea', 'Sunrunner/', 'Grenade launcher', 'Retractable handblade', 'Retractable hand razors', 'Retractable spurs',
            'Water Jet', 'Armored', 'PAG', 'Citadel', 'Ranger', 'Monofilament', 'Missile', 'Mundane', 'Combat', 'Detection', 'Health', 'Illusion',
            'Manipulation', 'Ritual Spellcasting', 'Gold', 'Platinum', 'Ebony', 'Conventional Explosives', 'Spray', 'Relampago', 'Mixcoatl',
            'GDC-130', 'Oerlikon-90', 'Rapid Transit Platinum', 'Rapid Transit Diamond', 'Rapid Transit Basic',
            'Multinational corporation (A or AA)', 'Bargain basement', 'Stuffer Shack', 'Residential', 'SA/BF(short)', 'Shotgun', 'Mini',
            'Gecko grip modification', 'Bow', 'Launcher Missile', 'MEMS Basic Harness', 'Manual Operation'}
ROW_RENAME = {'Huge': 'Huge Weapon Mount', 'Rocket Booster:': 'Rocket Booster (propulsion)', 'Walker:': 'Walker (propulsion)',
              'Amphibious, Submarine': 'Amphibious, Submarine (propulsion)', 'Amphibious, Surface': 'Amphibious, Surface (propulsion)',
              'Glide Package': 'Glide Package (propulsion)', 'Hovercraft': 'Hovercraft (propulsion)', 'Rotor': 'Rotor (propulsion)',
              'Tracked': 'Tracked (propulsion)', 'Vector Thrust (LAV)': 'Vector Thrust (LAV) (propulsion)', 'Wheeled': 'Wheeled (propulsion)',
              'Winged': 'Winged (propulsion)', 'AAM': 'Missile, AAM', 'ATG': 'Missile, ATG', 'ATM': 'Missile, ATM', 'GRA': 'Missile, GRA',
              'RA': 'Missile, RA', 'SAM': 'Missile, SAM', 'Small Chest': 'Alchemy chest, small', 'Large Chest': 'Alchemy chest, large',
              'Cabinet': 'Alchemy cabinet', 'Secure safehouse': 'Host: Secure safehouse', 'AAA corporate security host': 'Host: AAA corporate security',
              'Ultra-max R&D facility': 'Host: Ultra-max R&D facility', 'Secure facility w/ remote access': 'Host: Secure facility w/ remote access',
              'AAA corporate central host': 'Host: AAA corporate central', 'Cascading': 'IC specialization: Cascading',
              'Disguised': 'IC specialization: Disguised', 'Omnipresence': 'IC specialization: Omnipresence', 'Passive': 'IC specialization: Passive',
              'Proprietary': 'IC specialization: Proprietary', 'Quick': 'IC specialization: Quick', 'Hammer': 'War Hammer (exotic)',
              'Spear': 'Spear (polearm)', 'Pike': 'Pike (polearm)', 'Mil-Spec Helmet': 'Mil-Spec Helmet', 'Fuel': 'Flamethrower fuel'}
_PRE = r'^(cyberlimb: |cyberlimb |vision mod: |audio mod: |armor mod: |implant weapon: |implant |spell formula: |rcc: |critter |rocket, )'
def _nfull(n): return re.sub(r'[^a-z0-9]', '', re.sub(_PRE, '', n.lower()))
def _nstrip(n): return re.sub(r'[^a-z0-9]', '', re.sub(r'\s*\(.*?\)', '', re.sub(_PRE, '', n.lower())))
VEH_LABELS = ['Hand', 'Accel', 'Spd Int', 'Top Spd', 'Body', 'Armor', 'Pilot', 'Sensor', 'Seats']

def _row_category(r, n, H):
    src, ln = r['src'], r['line']
    if src.startswith('Core') and 20600 <= ln <= 20810: return 'VEH'
    if src == 'Double Clutch':
        if re.search(r'SYSTEM|TRAILER|HARDPOINT|ARM STRENGTH|MOD SLOTS|# DRONES|RATING AVAILABILITY|AVAILABILITY COST', H) or 'Mount' in n or n.endswith('(propulsion)'):
            return 'Vehicle Mod'
        return 'VEH'
    if src == 'Body Shop':
        if 8100 <= ln <= 8900 or 'DRUG' in H: return 'Drug'
        if BODY_SHOP_NANOTECH[0] <= ln < BODY_SHOP_NANOTECH[1]: return 'Nanotech'
        if BODY_SHOP_GENEWARE[0] <= ln < 7140 or 'GENEWARE' in H: return 'Geneware'
        if 2280 <= ln <= 3300: return 'Cyberware'
        if 3800 <= ln <= 4500: return 'Bioware'
        if 10100 <= ln <= 10900:
            if 'MODULE' in H: return 'Vehicle Mod'
            if 'EQUIPMENT' in H: return 'Misc'
            return 'Cyberware' if re.search(r'jack|Fangs', n) else 'Bioware'
    if src == 'Firing Squad':
        if 3400 <= ln <= 4070 or re.search(r'\bDR\b|SOCIAL', H):
            return 'Armor Accessory' if re.search(r'Helmet|Mask', n) else 'Armor'
        if 'GEAR' in H and 'CAPACITY' in H: return 'Armor Accessory'
        if n in ('Short Barrel', 'Tactical sling'): return 'Weapon Accessory'
        if 'APP' in H: return 'Electronics'
    if src == 'Deadly Arts':
        if 3020 <= ln <= 3050: return 'Implant Weapon'
        if 'MOD' in H or 'ENERGY' in H: return 'Weapon Accessory'
        if 'POTENCY' in H: return 'Magical'
        if 'CLASS' in H and 'RANGE' in H: return 'Ranged'
        if 'DRUG' in H: return 'Drug'
    if src == 'Hack and Slash': return 'Electronics'
    import normalize
    return normalize.category(r['hdr'] or [''], None, src, r['cells'])

def load_rowscan(seen):
    import normalize
    p = os.path.join(D, 'rowscan.json')
    if not os.path.exists(p): return []
    out = []
    ex_full = {_nfull(s) for s in seen}; ex_strip = {_nstrip(s) for s in seen}
    for r in json.load(open(p)):
        n = r['name'].strip()
        if n in ROW_JUNK or re.search(r'\b[a-z]{2,}\s+[a-z]{2,}\s+[a-z]{2,}\b', n) or re.match(r'^(BF/FA|LK\d|M\d|B\d|C\d)', n):
            continue
        if len(re.findall(r'\b[a-z]+\b', n)) >= 4: continue          # sentence fragment
        if _nfull(n) in ex_full or _nfull(n) in ex_strip or _nstrip(n) in ex_full: continue
        n = ROW_RENAME.get(n, n)
        H = ' '.join(r['hdr']).upper()
        cells = [re.sub(r'\s{2,}', ' ', c).strip() for c in r['cells']]
        cells[-1] = re.sub(r'(\d)\.(\d{3})(?=\s?¥)', r'\1,\2', cells[-1])      # '1.200¥' typos = 1,200¥
        cost = normalize.parse_cost(cells[-1].split(' per ')[0].replace(' each', '').replace('*', '').lstrip('+'))
        if cost is None: continue
        mid = ' '.join(cells[:-1]).split()
        cat = _row_category(r, n, H)
        if r['src'].startswith('Core') and cat == 'Vehicle Mod': cat = 'Misc'
        if n in ('Concealable holster', 'Gecko grip', 'Gun gauntlet'): cat = 'Weapon Accessory'
        k = _nfull(n)
        if n.lower() in seen or k in ex_full: continue
        av = (0, 0, '')
        if mid:
            a = normalize.parse_avail(mid[-1]) or (normalize.parse_avail(' '.join(mid[-2:])) if len(mid) > 1 else None)
            if a: av = a; mid = mid[:-1] if normalize.parse_avail(mid[-1]) else mid[:-2]
        ess = (0, 0); cap = ''; dr = 0; rmin = rmax = 0
        if cat == 'VEH':
            nums = mid[:9]
            stats = ', '.join(f'{l} {v}' for l, v in zip(VEH_LABELS, nums))
            cat = 'Drone' if (len(nums) >= 9 and nums[8] in ('—', '-')) or 'drone' in n.lower() else 'Vehicle'
        else:
            txt = ' '.join(mid)
            m = re.search(r'Rating x (\d*\.\d+)', txt)
            if m and cat in ('Cyberware', 'Bioware', 'Implant Weapon', 'Geneware'): ess = (0, float(m.group(1)))
            else:
                m = re.search(r'(?<![\d/])(\d*\.\d+|\d+\.\d)(?![\d/])', txt)
                if m and cat in ('Cyberware', 'Bioware', 'Implant Weapon', 'Geneware'): ess = (float(m.group(1)), 0)
            m = re.search(r'\[[^\]]+\]', txt)
            if m: cap = m.group(0)
            if cat in ('Armor', 'Armor Accessory'):
                m = re.match(r'^\+?(\d+)', txt)
                if m: dr = int(m.group(1))
            m = re.search(r'\b(\d+)\s*[–-]\s*(\d+)\b', txt)
            if m and (cost[1] or ess[1]): rmin, rmax = int(m.group(1)), int(m.group(2))
            if (cost[1] or ess[1] or av[1]) and not rmax: rmin, rmax = 1, 6
            stats = ', '.join(cells[:-1])[:160]
            if ' per ' in cells[-1] or 'each' in cells[-1]: stats = (stats + '; cost ' + cells[-1]).strip('; ')
        seen.add(n.lower()); ex_full.add(k); ex_strip.add(_nstrip(n))
        sub = cat
        out.append((n, cat, sub, rmin, rmax, av[0], av[1], av[2], cost[0], cost[1], ess[0], ess[1], cap, dr, '', 0, 0, 0, 0, stats,
                    short(r['src'])))
    return out


# name, category, subcategory, avail, legality, cost, stats, source
MANUAL_EXTRA = [
    ('Ingram Grey Knight', 'Ranged', 'MMG', 5, 'L', 7500, 'DV 5P, BF/FA, AR 2/10/10/8/6, Ammo 50(c) or 100(belt)', 'Firing Squad'),
    ('Behemoth MMG', 'Ranged', 'MMG', 6, 'L', 6000, 'DV 5P, SA/BF/FA, AR 2/10/10/8/5, Ammo 50(c) or 100(belt)', 'Firing Squad'),
    ('Black Wolf', 'Ranged', 'Rifle', 5, 'L', 2500, 'DV 5P, SA/BF/FA, AR 5/9/10/9/1, Ammo 40(c)', 'Firing Squad'),
    ('Juggernaut HMG', 'Ranged', 'HMG', 6, 'L', 9500, 'DV 6P, SA/BF/FA, AR 1/8/12/10/8, Ammo 50(c) or 100(belt)', 'Firing Squad'),
    ('Megaladon', 'Ranged', 'Rifle', 6, 'I', 12000, 'DV 7P, SA/BF, AR 3/8/12/8/8, Ammo 8(c)', 'Firing Squad'),
    ('Rhino LMG', 'Ranged', 'LMG', 6, 'L', 5200, 'DV 4P, SA/BF/FA, AR 3/10/11/6/4, Ammo 50(c) or 100(belt)', 'Firing Squad'),
    ('Steel Falcon Crossbow', 'Ranged', 'Crossbow', 4, 'L', 650, 'DV 3P, SA, AR 1/10/6/5/1, Ammo 6(c)', 'Firing Squad'),
    ('Steel Tiger', 'Ranged', 'Sniper rifle', 6, 'L', 14000, 'DV 5P, SA, AR 1/8/8/12/12, Ammo 10(c)', 'Firing Squad'),
    ('Ultimax 83', 'Ranged', 'LMG', 2, 'L', 1800, 'DV 5P, FA, AR 4/8/8/6/4, Ammo 48(c)', 'Firing Squad'),
    ('Ares M-22A1 "Mad Mamma"', 'Ranged', 'HMG', 6, 'I', 15000, 'DV 7P, FA, AR 1/10/10/10/8, Ammo 100(belt)', 'Firing Squad'),
    ('Grenade, cryo', 'Ranged', 'Grenade', 5, 'I', 200, 'DV 6S/4S/2S (GZ/Close/Near), blast 15m', 'Firing Squad'),
    ('Grenade, incendiary', 'Ranged', 'Grenade', 4, 'I', 200, 'DV 6P/4P/2P (GZ/Close/Near), blast 15m', 'Firing Squad'),
    ('Grenade, chemical', 'Ranged', 'Grenade', 4, 'I', 200, 'DV 6P/4P/2P (GZ/Close/Near), blast 15m', 'Firing Squad'),
    ('War Hammer (double)', 'Melee', 'Exotic', 5, 'I', 500, 'DV 2P, AR 6/—/—/—/—', 'Deadly Arts'),
    ('Firelance II', 'Ranged', 'Laser', 9, 'I', 43500, 'DV 12P, SA/BF(4), AR 16/18/20/18/14, Ammo Energy', 'Deadly Arts'),
    ('Dauntless (naval gun)', 'Ranged', 'Heavy weapon', 6, 'I', 34500, 'DV 12P, SS/BF(4), AR 6/6/8/12/14 (14km), Ammo 100(belt) B60', 'Deadly Arts'),
    ('Super Rapid 75 (naval gun)', 'Ranged', 'Heavy weapon', 7, 'I', 49000, 'DV 15P, SS/BF(4), AR 4/6/10/12/14 (20km), Ammo 75(belt) B75', 'Deadly Arts'),
    ('Airburst link', 'Weapon Accessory', 'Weapon Accessory', 3, '', 600, 'Mount: —; grenade launchers, wireless only', 'Core (HK)'),
    ('Bipod', 'Weapon Accessory', 'Weapon Accessory', 1, '', 200, 'Mount: Under', 'Core (HK)'),
    ('Quick-draw holster (weapon)', 'Weapon Accessory', 'Weapon Accessory', 2, '', 175, 'Mount: —', 'Core (HK)'),
    ('Electronic paper', 'Electronics', 'Electronics', 1, '', 200, 'Device Rating 3', 'Core (HK)'),
    ('Data tap', 'Electronics', 'Electronics', 2, '', 200, '', 'Core (HK)'),
    ('Mage sight goggles', 'Magical', 'Optics', 5, '', 3000, 'Lets the wearer use astral perception through them (Core p.275)', 'Core (HK)'),
    ('Containment manacles', 'Misc', 'Restraints', 3, '', 250, '', 'Core (HK)'),
    ('Basic Press', 'Misc', 'Printing', 4, '', 500, '', 'No Future'),
    ('Small Press', 'Misc', 'Printing', 6, '', 5000, '', 'No Future'),
    ('Industrial Press', 'Misc', 'Printing', 8, '', 50000, '', 'No Future'),
    ('Paper (per 500 sheets)', 'Misc', 'Printing', 0, '', 1, '', 'No Future'),
    ('Black Ink (per 500 sheets)', 'Misc', 'Printing', 0, '', 5, '', 'No Future'),
    ('Color Ink (per 500 sheets)', 'Misc', 'Printing', 0, '', 20, '', 'No Future'),
]

SOFTWARE_EXTRA = [
    ('Autosoft', 1, 9, 0, 1, '', 0, 500, 'Rating 1-9; availability = Rating', 'Core (HK)'),
    ('Cyberprogram, basic', 0, 0, 1, 0, '', 60, 0, '', 'Core (HK)'),
    ('Hopper (tac-app)', 0, 0, 5, 0, 'I', 300, 0, 'M-TOC tac-app: reduces ECM noise', 'Deadly Arts'),
    ('Flicker (tac-app)', 0, 0, 5, 0, 'I', 300, 0, 'M-TOC tac-app', 'Deadly Arts'),
    ('MeFeed!', 0, 0, 1, 0, '', 0, 0, 'Free (in-app purchases available)', 'Hack & Slash'),
    ('Personal Assistant', 1, 6, 2, 0, '', 0, 100, 'App', 'Hack & Slash'),
]
# items that are software but come out of the parsers as Electronics
SOFTWARE_NAMES = {'Cyberprogram, hacking', 'Datasoft', 'Mapsoft', 'Shopsoft', 'Knowsoft', 'Activesoft', 'Linguasoft', 'Tutorsoft',
                  'Artillery Barrage', 'Co-Pilot', 'Door Gunner', 'ECM Warrior II', 'Junk Wall', 'Mobile Medic', 'Sneak-Sneak', 'Team Leader',
                  'Target Artist', 'Nexus Protocol Program'}
def is_software(name, sub):
    s = (sub or '').lower()
    return (name in SOFTWARE_NAMES or name.startswith(('IC specialization', 'Synthetic Skill Driver', 'P-ICE')) or
            'codemod' in s or s.endswith('apps') or s in ('skillsoft', 'software'))

# Game Effect text cut off by a page break in the PDF (Core p.76-77)
QUAL_EFFECT_FIX = {}   # no book text in this repository: qualities point to their book and page instead

# SURGE collectives (Sixth World Companion p.117; user's request, Dec 2026): a changeling's set of metagenic qualities that
# appear together in one region, chosen with the metatype (Missions Guide v2.4 p.56) for the listed Karma; their qualities
# are racial (free, outside the six-quality limit). The metatypes column is only the usual ones (the book: not a
# restriction). Where the book leaves a choice, each option is its own entry: Raptor's Feathers or Unusual Hair, and the
# gill type of Humboldt and Merfolk (Missions Guide p.56: air, freshwater or saltwater). "Beak" is Beak, Standard (the
# Missions Guide's Beak: Raptor isn't applied); AHD (Aural Helix Dysmorphia) Canine / Feline / Tigrine is the
# "Canine/Feline" quality with that detail; Dermal Alteration (X) is the quality X.
# (name, region, Karma, usual metatypes, [(quality, detail, level)])
def _gills(base, karma, usual, before, after):
    return [(f"{base} ({g.lower()} gills)", "Aquarian", karma, usual, before + [(f"Gills ({g})", "", "")] + after)
            for g in ("Air", "Freshwater", "Saltwater")]
COLLECTIVES = [
    # not every changeling fits a collective (Companion p.118, Random Selection): no qualities of its own, its metagenic
    # qualities bought as usual (user's request, Dec 2026)
    ("No collective", "Any", 0, "Any", []),          # Companion p.118: a changeling fitting none (was "Random (no collective)")
    ("Monolith", "Andean and Alpine", 15, "Human, ork, troll",
     [("Granite", "", ""), ("Magnetosense", "", ""), ("Thermographic Vision", "", ""), ("Stubby Arms", "", "")]),
    ("Raptor (feathers)", "Andean and Alpine", 15, "Elf, human",
     [("Beak, Standard", "", ""), ("Functional Wings (Type 1)", "", ""), ("Feathers", "", "")]),
    ("Raptor (unusual hair)", "Andean and Alpine", 15, "Elf, human",
     [("Beak, Standard", "", ""), ("Functional Wings (Type 1)", "", ""), ("Unusual Hair", "", "")]),
    *_gills("Humboldt", 15, "Elf, human, ork", [("Beak, Standard", "", ""), ("Electrosense", "", "")],
            [("Webbed Digits", "", ""), ("Underwater Vision", "", ""), ("Cephalopod", "", ""), ("Bioluminescence", "", "")]),
    *_gills("Merfolk", 15, "Any but dwarf", [("Biosonar", "", "")],
            [("Underwater Vision", "", ""), ("Webbed Digits", "", ""), ("Scales", "", "")]),
    ("Shellback", "Aquarian", 15, "Any",
     [("Rhino", "", ""), ("Functional Tail (Paddle)", "", ""), ("Underwater Vision", "", ""), ("Poor Healer", "", ""), ("Vestigial Tail", "", "")]),
    ("Anubis", "Egyptian", 8, "Elf, human",
     [("Fangs", "", ""), ("Low-Light Vision", "", ""), ("Canine/Feline", "Canine", ""), ("Unusual Hair", "", "")]),
    ("Bast", "Egyptian", 8, "Elf, human, ork",
     [("Balance Receptor", "", ""), ("Fangs", "", ""), ("Low-Light Vision", "", ""), ("Canine/Feline", "Feline", ""), ("Unusual Hair", "", "")]),
    ("Sobek", "Egyptian", 12, "Human, ork, troll",
     [("Rhino", "", ""), ("Functional Tail (Paddle)", "", ""), ("Metagenic (Attribute) Improvement", "Body", ""), ("Underwater Vision", "", ""),
      ("Reflective Eyes", "", ""), ("Berserker", "", "")]),
    ("Ganesh", "Indus", 15, "Any but dwarf",
     [("Rhino", "", ""), ("Keen-Eared", "", ""), ("Larger Tusks", "", ""), ("Proboscis", "", ""), ("Vestigial Tail", "", "")]),
    ("Kali-Ani", "Indus", 15, "Any but dwarf, plus naga",
     [("Dragon", "", ""), ("Shiva Arms", "", 3), ("Berserker", "", ""), ("Critter Spook", "", ""), ("Scales", "", ""),
      ("Unusual Hair", "Bright Red or Ebony Black", "")]),
    ("Rakshasa", "Indus", 15, "Elf, human, ork",
     [("Fangs", "", ""), ("Functional Tail (Prehensile)", "", ""), ("Canine/Feline", "Tigrine", ""), ("Unusual Hair", "", "")]),
]
COLLECTIVE_PAGE = 117          # Sixth World Companion
