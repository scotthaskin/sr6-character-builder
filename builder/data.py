# Shadowrun 6E rules data, transcribed from the Shadowrun: Sixth World Core Rulebook
# (City Edition: Hong Kong) PDF in the user's folder. Mechanics only (names, numbers).
import json, os

SRC = "SR6 Core (City Ed. HK)"

ATTRS = ["Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma"]

# Priority table (p.64)
PRIORITY = [
    # letter, adj pts, attributes, skills, resources, Full, Aspected, Mystic, Adept, Techno
    ("A", 13, 24, 32, 450000, 4, 5, 4, 4, 4),
    ("B", 11, 16, 24, 275000, 3, 4, 3, 3, 3),
    ("C", 9, 12, 20, 150000, 2, 3, 2, 2, 2),
    ("D", 4, 8, 16, 50000, 1, 2, 1, 1, 1),
    ("E", 1, 2, 10, 8000, None, None, None, None, None),
]
META_AT_PRIORITY = {  # which metatypes are allowed at each priority
    "A": ["Dwarf", "Ork", "Troll"],
    "B": ["Dwarf", "Elf", "Ork", "Troll"],
    "C": ["Human", "Dwarf", "Elf", "Ork", "Troll"],
    "D": ["Human", "Dwarf", "Elf", "Ork", "Troll"],
    "E": ["Human", "Dwarf", "Elf", "Ork", "Troll"],
}
MAGIC_TYPES = ["Mundane", "Full Magician", "Aspected Magician", "Mystic Adept", "Adept", "Technomancer"]

# Metatype attributes table (p.64) – maxima; all minima are 1
METATYPES = [
    # name, Bod, Agi, Rea, Str, Wil, Log, Int, Cha, Edge, built tough, racial qualities
    ("Human", 6, 6, 6, 6, 6, 6, 6, 6, 7, 0, "None"),
    ("Dwarf", 7, 6, 5, 8, 7, 6, 6, 6, 6, 0, "Toxin Resistance, Thermographic Vision"),
    ("Elf", 6, 7, 6, 6, 6, 6, 6, 8, 6, 0, "Low-Light Vision"),
    ("Ork", 8, 6, 6, 8, 6, 6, 6, 5, 6, 1, "Low-Light Vision, Built Tough 1"),
    ("Troll", 9, 5, 6, 9, 6, 6, 6, 5, 6, 2, "Dermal Deposits, Thermographic Vision, Built Tough 2"),
]

# Skills (p.92-98): name, linked, secondary, untrained, requirement, specializations
# Suggested knowledge skills: the example list on Core p.99 (players may make up their own); bracketed parts are
# placeholders to replace. Then (user's request, Dec 2026) the knowledge skills the books name elsewhere: Small Unit Tactics
# (Firing Squad p.86, Smooth Operations' Combat Commander), the Life Path modules' suggestions (Companion p.33-47) and the
# sample characters' and NPCs' knowledge skills (Core, Companion, Smooth Operations, No Future, Double Clutch), a place-bound
# one written with a placeholder ("Local Politics", "Seattle Gangs" -> "[Area] Politics", "[Area] Gangs").
# Languages: the Sixth World languages named on p.99 plus common real-world languages (p.99).
KNOWLEDGE_SUGGESTIONS = ["Aerospace Technology", "Arcana", "[Area] Gangs", "Automobile Models", "Combat Biker", "Corporate Personalities",
                         "Espionage Techniques", "Hacker Groups", "Law Enforcement Corps", "Magical Societies", "Magical Traditions",
                         "Metaplanes", "[Nation] Politics", "Ork Cuisine", "Orkxploitation Music", "[Region/Era] History", "Security Systems",
                         "Sixth World History", "Spirit Types", "[Sprawl] Streets", "Tech Companies", "Trideo Series", "Troll Thrash Rock",
                         "Urban Brawl", "Virtual Nightclubs", "Weapons Manufacturers"] + [
    # other books
    "Small Unit Tactics",
    "Accounting", "Agriculture", "Alcohol", "Animal Behavior", "Antique Blades", "Architecture", "[Area] Border Patrol",
    "[Area] Geography", "[Area] Government", "[Area] Johnsons", "[Area] Knowledge", "[Area] Law Enforcement",
    "[Area] Medical Facilities", "[Area] Nightclubs", "[Area] Organized Crime", "[Area] Politics", "[Area] Rumor Mill",
    "[Area] Street Scene", "[Area] Terrain", "[Area] Underworld", "[Art Form]", "Astral Theory", "Ballistics", "Banking",
    "Biology", "Biotechnology", "Black Market", "Black Market Goods Value", "Bomb Design", "Bureaucracy", "Bushido",
    "Business", "Campus Politics", "Chemical Wholesalers", "Chop Shops", "Cocktails", "Coffee and Soykaf", "Commlink Design",
    "Conspiracy Theories", "Corporate Databases", "Corporate Finances", "Corporate Law", "[Megacorp] Politics",
    "Corporate Rumors", "Corporate Security Tactics", "Creative Writing", "Crime Syndicates", "Criminal Organizations",
    "Criminology", "Critters", "Cuisine", "[Culture] Customs", "Current Events", "Current Fashions", "Cybertechnology",
    "Dance Clubs", "Data Havens", "Decker Bars", "Desert Wars", "Diplomacy", "Discordian Cults", "Dive Bars", "Dragons",
    "Drone Designers", "Drone Manufacturers", "Drone and Vehicle Models", "Economics", "Educational Theory",
    "Entertainment Rumor Mill", "Fashion", "Fences", "[Field of Research]", "Fight Clubs", "Fitness", "Forensics",
    "Gambling", "Gear Values", "Gem Cutting", "Gunsmithing", "High Society Who's Who", "Horizon Culture", "Host Design",
    "HTR Protocols", "Illegal Goods", "[Industry]", "Infiltration Techniques", "International Law", "Law",
    "Lab Equipment Manufacturers", "Legal Procedures", "Magical History", "Magical Security", "Magical Theory",
    "Maintenance Procedures", "Mark Appraisal", "Martial Arts", "Mathematics", "Matrix Clubs", "Matrix Equipment Manufacturers",
    "Matrix Rumor Mill", "Media Stars", "Medical Advances", "Meditation Techniques", "Metalworking", "Military Procedures",
    "Mob Politics", "Money Laundering", "[Music Genre]", "Mystic Lore", "Mythology", "Notorious Hackers", "Organleggers",
    "Ork Culture", "Paydata Value", "Philosophy", "Pick-Up Lines", "Police Procedures", "Psychology", "Psy-ops",
    "Resonance Lore", "Rigger Clubs", "Shadow Scene", "Shadowrunner Reputations", "Shadowrunner Teams", "Smuggling Routes",
    "[Sport]", "Sports", "Street Rumors", "Structural Architecture", "Tattooing", "Technomancer Hangouts", "Theology",
    "Torture Techniques", "Triads", "Trivia", "Types of Cons", "Urban Combat", "Virtual Hangouts", "Wanted Criminals",
    "Who's Who", "Wizzer Gangs"]
assert len(KNOWLEDGE_SUGGESTIONS) == len({k.lower() for k in KNOWLEDGE_SUGGESTIONS}), "duplicate knowledge suggestion"
LANGUAGE_SUGGESTIONS = ["Cityspeak", "Or'zet", "Sperethiel",
                        "Arabic", "Cantonese", "English", "French", "German", "Hindi", "Italian", "Japanese", "Korean", "Mandarin",
                        "Portuguese", "Russian", "Spanish"]

SKILLS = [
    ("Astral", "Intuition", "Willpower", "No", "AST", ["Astral Combat", "Astral Signatures", "Emotional States", "Spirit Types"]),
    ("Athletics", "Agility", "Strength", "Yes", "", ["Archery", "Climbing", "Flying", "Gymnastics", "Sprinting", "Swimming", "Throwing"]),
    ("Biotech", "Logic", "Intuition", "No", "", ["Biotechnology", "Cybertechnology", "First Aid", "Medicine"]),
    ("Close Combat", "Agility", "", "Yes", "", ["Blades", "Clubs", "Unarmed Combat"]),
    ("Con", "Charisma", "", "Yes", "", ["Acting", "Disguise", "Impersonation", "Performance"]),
    ("Conjuring", "Magic", "", "No", "MAG", ["Banishing", "Summoning"]),
    ("Cracking", "Logic", "", "No", "", ["Cybercombat", "Electronic Warfare", "Hacking"]),
    ("Electronics", "Logic", "", "Yes", "", ["Computer", "Hardware", "Software"]),
    ("Enchanting", "Magic", "", "No", "MAG", ["Alchemy", "Artificing", "Disenchanting"]),
    ("Engineering", "Logic", "Intuition", "Yes", "", ["Aeronautics Mechanic", "Armorer", "Automotive Mechanic", "Demolitions", "Gunnery", "Industrial Mechanic", "Lockpicking", "Nautical Mechanic"]),
    ("Exotic Weapons", "Agility", "", "No", "", ["(name the specific weapon)"]),
    ("Firearms", "Agility", "", "Yes", "", ["Tasers", "Holdouts", "Pistols (Light)", "Pistols (Heavy)", "Machine Pistols", "SMGs", "Rifles", "Shotguns", "Assault Cannons"]),
    ("Influence", "Charisma", "Logic", "Yes", "", ["Etiquette", "Instruction", "Intimidation", "Leadership", "Negotiation"]),
    ("Outdoors", "Intuition", "", "Yes", "", ["Navigation", "Survival", "Tracking"]),
    ("Perception", "Intuition", "Logic", "Yes", "", ["Visual", "Aural", "Tactile", "Scent", "Taste"]),
    ("Piloting", "Reaction", "", "Yes", "", ["Ground Craft", "Aircraft", "Watercraft"]),
    ("Sorcery", "Magic", "", "No", "MAG", ["Counterspelling", "Ritual Spellcasting", "Spellcasting"]),
    ("Stealth", "Agility", "", "Yes", "", ["Camouflage", "Disguise", "Palming", "Sneaking"]),
    ("Tasking", "Resonance", "", "No", "RES", ["Compiling", "Decompiling", "Registering"]),
]

# Qualities (p.70-81): name, type, karma per level, max level, note
QUALITIES = [
    ("Ambidextrous", "Positive", 4, 1, ""),
    ("Analytical Mind", "Positive", 3, 1, ""),
    ("Aptitude (Skill)", "Positive", 12, 1, "Raises one skill's max to 7 at creation (10 in play)"),
    ("Astral Chameleon", "Positive", 9, 1, ""),
    ("Blandness", "Positive", 8, 1, ""),
    ("Built Tough", "Positive", 4, 4, "+1 Physical box per level"),
    ("Catlike", "Positive", 12, 1, ""),
    ("Dermal Deposits", "Positive", 7, 1, ""),
    ("Double-Jointed", "Positive", 12, 1, ""),
    ("Elemental Resistance", "Positive", 12, 1, "Choose an element"),
    ("Exceptional (Attribute)", "Positive", 12, 1, "Raise one attribute max by 1 (enter +1 in Max Mod)"),
    ("First Impression", "Positive", 12, 1, ""),
    ("Focused Concentration", "Positive", 12, 3, "Sustain 1 extra spell/form per level"),
    ("Gearhead", "Positive", 10, 1, ""),
    ("Guts", "Positive", 12, 1, ""),
    ("Hardening", "Positive", 10, 1, ""),
    ("High Pain Tolerance", "Positive", 7, 1, ""),
    ("Home Ground", "Positive", 10, 1, ""),
    ("Human-Looking", "Positive", 8, 1, ""),
    ("Indomitable", "Positive", 12, 1, ""),
    ("Juryrigger", "Positive", 12, 1, ""),
    ("Long Reach", "Positive", 12, 1, ""),
    ("Low-Light Vision", "Positive", 6, 1, ""),
    ("Magic Resistance", "Positive", 8, 1, ""),
    ("Mentor Spirit", "Positive", 10, 1, "Name the mentor on the Magic tab"),
    ("Photographic Memory", "Positive", 12, 1, ""),
    ("Quick Healer", "Positive", 8, 1, ""),
    ("Resistance to Pathogens", "Positive", 12, 1, ""),
    ("Spirit/Sprite Affinity", "Positive", 14, 1, ""),
    ("Thermographic Vision", "Positive", 8, 1, ""),
    ("Toughness", "Positive", 12, 1, ""),
    ("Toxin Resistance", "Positive", 12, 1, ""),
    ("Will to Live", "Positive", 8, 3, "+2 Overflow boxes per level"),
    ("Addiction (Substance)", "Negative", 2, 6, ""),
    ("Allergy", "Negative", 2, 1, "Bonus 2-20 by severity: type it in Override"),
    ("AR Vertigo", "Negative", 10, 1, ""),
    ("Astral Beacon", "Negative", 10, 1, ""),
    ("Bad Luck", "Negative", 10, 1, ""),
    ("Bad Rep", "Negative", 8, 1, ""),
    ("Combat Paralysis", "Negative", 8, 1, ""),
    ("Dependents", "Negative", 4, 3, ""),
    ("Distinctive Style", "Negative", 6, 1, ""),
    ("Elf Poser", "Negative", 6, 1, ""),
    ("Glass Jaw", "Negative", 4, 1, "-1 Stun box"),
    ("Gremlins", "Negative", 6, 1, ""),
    ("Honorbound", "Negative", 10, 1, ""),
    ("Impaired (Attribute)", "Negative", 8, 4, "Lower one attribute max (enter -level in Max Mod)"),
    ("Incompetent (Skill)", "Negative", 10, 1, ""),
    ("In Debt", "Negative", 0, 1, "No Karma; Karma buys 5,000 nuyen instead of 2,000"),
    ("Insomnia", "Negative", 4, 1, ""),
    ("Loss of Confidence", "Negative", 6, 1, ""),
    ("Low Pain Tolerance", "Negative", 10, 1, ""),
    ("Ork Poser", "Negative", 6, 1, ""),
    ("Prejudiced (Group)", "Negative", 8, 1, ""),
    ("Scorched", "Negative", 10, 1, ""),
    ("Sensitive System", "Negative", 8, 1, ""),
    ("Simsense Vertigo", "Negative", 6, 1, ""),
    ("SINner", "Negative", 8, 1, ""),
    ("Social Stress", "Negative", 8, 1, ""),
    ("Spirit/Sprite Bane", "Negative", 12, 1, ""),
    ("Uncouth", "Negative", 6, 1, ""),
    ("Uneducated", "Negative", 6, 1, ""),
    ("Unsteady Hands", "Negative", 4, 1, ""),
    ("Weak Immune System", "Negative", 8, 1, ""),
]

# Adept powers (p.157-158): name, PP/level, max level (1 = no levels), bonus attr, bonus/level, init dice/level
# a per-level adept power whose book entry states no maximum level: no maximum (only power points limit it; user's request, Dec 2026:
# it was 6, our choice). The stated ones: Improved Reflexes 4 (Core p.158), Animal Empathy / Cosmetic Control 2, Freefall 3 (Street Wyrd),
# Hip Shooter / Knife Fighter / Long Gunner 3 (Deadly Arts), Facial Sculpt 4 (Smooth Operations)
NO_MAX = 99
ADEPT_POWERS = [
    ("Adrenaline Boost", 0.25, NO_MAX, "", 0, 0),
    ("Astral Perception", 1.0, 1, "", 0, 0),
    ("Attribute Boost (Attribute)", 0.25, NO_MAX, "", 0, 0),
    ("Combat Sense", 0.5, NO_MAX, "", 0, 0),
    ("Critical Strike", 1.0, NO_MAX, "", 0, 0),
    ("Danger Sense", 0.5, 1, "", 0, 0),
    ("Direction Sense", 0.25, 1, "", 0, 0),
    ("Enhanced Accuracy", 0.5, 1, "", 0, 0),
    ("Enhanced Perception", 0.5, 1, "", 0, 0),
    ("Improved Ability (Combat skill)", 1.0, NO_MAX, "", 0, 0),
    ("Improved Ability (Other skill)", 0.5, NO_MAX, "", 0, 0),
    ("Improved Physical Attribute", 1.0, NO_MAX, "DETAIL", 1, 0),
    ("Improved Reflexes", 1.0, 4, "Reaction", 1, 1),
    ("Improved Sense", 0.25, 1, "", 0, 0),
    ("Killing Hands", 0.5, 1, "", 0, 0),
    ("Kinesics", 0.25, 1, "", 0, 0),
    ("Mystic Armor", 0.25, NO_MAX, "", 0, 0),
    ("Pain Resistance", 0.25, NO_MAX, "", 0, 0),
    ("Rapid Healing", 0.5, NO_MAX, "", 0, 0),
    ("Spell Resistance", 0.5, 1, "", 0, 0),
    ("Traceless Walk", 0.5, 1, "", 0, 0),
    ("Vocal Control", 0.5, 1, "", 0, 0),
    ("Wall Running", 0.5, 1, "", 0, 0),
]

# Complex forms (p.190-193): name, fade, duration
COMPLEX_FORMS = [
    ("Cleaner", "2", "P"), ("Diffusion (Matrix Attribute)", "4", "S"), ("Editor", "3", "P"),
    ("Emulate (Program)", "—", "S"), ("Infusion (Matrix Attribute)", "4", "S"),
    ("Mirrored Persona", "3", "S"), ("Pulse Storm", "3", "I"), ("Puppeteer", "5", "S"),
    ("Resonance Channel", "2", "S"), ("Resonance Spike", "4", "I"), ("Resonance Veil", "4", "S"),
    ("Static Bomb", "6", "I"), ("Static Veil", "3", "S"), ("Stitches", "4", "P"), ("Tattletale", "3", "P"),
]

LIFESTYLES = [("Street", 0), ("Squatter", 500), ("Low", 2000), ("Middle", 5000), ("High", 10000), ("Luxury", 100000)]

GRADES = [  # grade, ess mult, cost mult, avail mod  (p.282)
    ("Standard", 1.0, 1.0, 0), ("Used", 1.1, 0.5, -1), ("Alphaware", 0.8, 1.2, 1),
    ("Betaware", 0.7, 1.5, 2), ("Deltaware", 0.5, 2.5, 3),
]


def load_spells(path):
    fix_name = {}
    out = []
    seen = set()
    rows = [json.loads(l) for l in open(path)]
    mage = iter(["Lightning Bolt", "Lightning Ball"])
    los = iter(["Chaos", "Shape Plastic", "Shape Stone"])
    sec_fix = {"Analyze Device": "Detection", "Detect Magic": "Detection", "Increase Reflexes": "Health",
               "Resist Pain": "Health", "Stabilize": "Health", "Warming Heal": "Health"}
    for r in rows:
        n = r["name"]
        if n == "MAGE":
            n = next(mage)
        elif n is None:
            n = "Overclock"
        elif n.startswith("LOS"):
            n = next(los)
        v = r["vals"]
        sec = sec_fix.get(n, r["sec"])
        cat = r["cat"] or ""
        dmg = v[4] if len(v) > 4 and re.match(r"^(P|S)(,| |$)", v[4]) else ""
        if n in seen:
            continue
        seen.add(n)
        out.append((n, sec, cat, v[1], v[0].replace("LOS(A)", "LOS (A)"), v[2], v[3], dmg))
    return out

import re

# ---------------- Gear ----------------
# columns: name, category, sub, rmin, rmax, avail_base, avail_per_r, legal, cost_base, cost_per_r,
#          ess_base, ess_per_r, capacity, def_bonus, bonus_attr, bonus_base, bonus_per_r, init_base, init_per_r, stats
GEAR = []
def g(name, cat, sub, avail, legal, cost, stats="", rmin=0, rmax=0, avail_r=0, cost_r=0, ess=0, ess_r=0,
      cap="", dr=0, battr="", bb=0, br=0, ib=0, ir=0):
    GEAR.append((name, cat, sub, rmin, rmax, avail, avail_r, legal, cost, cost_r, ess, ess_r, cap, dr, battr, bb, br, ib, ir, stats))

def melee(name, sub, dv, ar, av, lg, cost):
    g(name, "Melee", sub, av, lg, cost, f"DV {dv}, AR {ar}")
for r in [("Combat axe", "Blades", "5P", "9/—/—/—/—", 4, "", 500), ("Combat/survival knife", "Blades", "3P", "8/2*/—/—/—", 2, "", 220),
          ("Forearm snap blades", "Blades", "3P", "6/—/—/—/—", 3, "", 185), ("Knife", "Blades", "2P", "6/1*/—/—/—", 1, "", 20),
          ("Katana", "Blades", "4P", "10/—/—/—/—", 3, "", 350), ("Polearm", "Blades", "4P", "8/—/—/—/—", 2, "", 210),
          ("Sword", "Blades", "3P", "9/—/—/—/—", 3, "", 320),
          ("Club", "Clubs", "3S", "6/—/—/—/—", 1, "", 65), ("Extendable baton", "Clubs", "2S", "5/—/—/—/—", 2, "", 52),
          ("Sap", "Clubs", "2S", "6/—/—/—/—", 1, "", 75), ("Staff", "Clubs", "4S", "8/—/—/—/—", 1, "", 150),
          ("Stun baton", "Clubs", "5S(e)", "6/—/—/—/—", 2, "", 600), ("Telescoping staff", "Clubs", "4S", "8/—/—/—/—", 2, "", 250),
          ("Bike chain", "Unarmed", "2S", "5/—/—/—/—", 1, "", 15), ("Bullwhip", "Exotic", "1P", "6/—/—/—/—", 4, "", 255),
          ("Knucks", "Unarmed", "3P", "6/—/—/—/—", 1, "", 100), ("Shock gloves", "Unarmed", "4S(e)", "5/—/—/—/—", 4, "", 790),
          ("Monofilament whip", "Exotic", "6P", "14/—/—/—/—", 6, "I", 1300),
          ("Ballistic shield", "Shield", "2S", "4/—/—/—/—", 4, "", 900), ("Riot shield", "Shield", "4S(e)", "4/—/—/—/—", 4, "", 1200)]:
    melee(*r)
# make shields also give Defense
GEAR[:] = [x if x[0] not in ("Ballistic shield", "Riot shield") else x[:13] + (2,) + x[14:] for x in GEAR]

def ranged(name, sub, dv, modes, ar, ammo, av, lg, cost):
    g(name, "Ranged", sub, av, lg, cost, f"DV {dv}, {modes}, AR {ar}, Ammo {ammo}")
for r in [
    ("Crossbow, Light", "Bows/Crossbows", "2P", "SS", "6/8/2/—/—", "—", 3, "", 150),
    ("Crossbow, Standard", "Bows/Crossbows", "3P", "SS", "2/10/4/2/—", "—", 3, "L", 290),
    ("Crossbow, Heavy", "Bows/Crossbows", "4P", "SS", "2/8/6/4/—", "—", 4, "L", 425),
    ("Throwing knives", "Throwing", "2P", "—", "10/9/3/—/—", "—", 2, "", 155),
    ("Throwing stars", "Throwing", "2P", "—", "9/11/5/—/—", "—", 2, "", 160),
    ("Defiance Super Shock", "Taser", "6S(e)", "SS", "10/6*/—/—/—", "4(m)", 1, "", 340),
    ("Yamaha Pulsar I", "Taser", "4S(e)", "SS", "9/9/—/—/—", "4(m)", 1, "", 325),
    ("Yamaha Pulsar II", "Taser", "4S(e)", "SS", "9/9/—/—/—", "4(m)", 1, "", 350),
    ("Fichetti Tiffani Needler", "Hold-out", "3P", "SS", "10/6/2/—/—", "4(c)", 2, "", 435),
    ("Streetline Special", "Hold-out", "2P", "SS", "8/8/—/—/—", "6(c)", 2, "", 200),
    ("Walther Palm Pistol", "Hold-out", "2P", "SS/BF", "12/7/—/—/—", "6(b)", 2, "", 345),
    ("Ares Light Fire 70", "Light Pistol", "2P", "SA", "10/7/6/—/—", "16(c)", 3, "L", 350),
    ("Ares Light Fire 75", "Light Pistol", "2P", "SA", "10/7/6/—/—", "16(c)", 3, "L", 400),
    ("Beretta 101T", "Light Pistol", "2P", "SA", "9/8/6/—/—", "21(c)", 2, "L", 260),
    ("Beretta 201T", "Light Pistol", "2P", "SA/FA", "9/8/6/—/—", "21(c)", 3, "L", 460),
    ("Colt America L36", "Light Pistol", "2P", "SA", "8/8/6/—/—", "11(c)", 2, "L", 230),
    ("Fichetti Security 600", "Light Pistol", "2P", "SA", "10/9/6/—/—", "30(c)", 3, "L", 390),
    ("Ruger Redhawk", "Light Pistol", "3P", "SA/BF", "7/10/7/—/—", "8(cy)", 2, "L", 250),
    ("Ares Crusader II", "Machine Pistol", "2P", "SA/BF", "9/9/7/—/—", "40(c)", 4, "L", 520),
    ("Ceska Black Scorpion", "Machine Pistol", "2P", "SA/BF", "10/9/8/—/—", "35(c)", 3, "L", 510),
    ("Steyr TMP", "Machine Pistol", "2P", "SA/FA", "8/8/6/—/—", "30(c)", 3, "L", 690),
    ("Ares Predator VI", "Heavy Pistol", "3P", "SA/BF", "10/10/8/—/—", "15(c)", 2, "L", 750),
    ("Ares Viper Slivergun", "Heavy Pistol", "2P(fl)", "SA/BF", "13/9/7/—/—", "30(c)", 4, "L", 610),
    ("Browning Ultra Power", "Heavy Pistol", "3P", "SA", "10/9/6/—/—", "10(c)", 2, "L", 315),
    ("Colt Government 2076", "Heavy Pistol", "3P", "SA", "10/8/6/—/—", "14(c)", 3, "L", 275),
    ("Colt Manhunter", "Heavy Pistol", "3P", "SA", "10/8/6/—/—", "14(c)", 3, "L", 500),
    ("Ruger Super Warhawk", "Heavy Pistol", "4P", "SA", "8/11/8/—/—", "6(cy)", 3, "L", 400),
    ("Colt Cobra TZ-100", "SMG", "3P", "SA/BF", "9/9/6/—/—", "32(c)", 2, "L", 730),
    ("Colt Cobra TZ-110", "SMG", "3P", "SA/BF", "10/10/7/—/—", "32(c)", 2, "L", 785),
    ("Colt Cobra TZ-120", "SMG", "3P", "SA/BF", "10/11/8/—/—", "32(c)", 3, "L", 840),
    ("FN P93 Praetor", "SMG", "4P", "SA/BF/FA", "9/12/7/—/—", "50(c)", 4, "L", 925),
    ("HK-227", "SMG", "3P", "SA/BF", "10/11/8/—/—", "28(c)", 3, "L", 825),
    ("Ingram Smartgun XI", "SMG", "3P", "SA/BF", "11/9/6/—/—", "32(c)", 3, "L", 750),
    ("SCK Model 100", "SMG", "3P", "SA/BF", "10/10/7/—/—", "30(c)", 3, "L", 725),
    ("Uzi V", "SMG", "3P", "SA/BF/FA", "8/8/7/—/—", "24(c)", 2, "L", 455),
    ("Defiance T-250", "Shotgun", "4P", "SS/SA", "7/10/6/—/—", "5(m)", 2, "L", 330),
    # Core p.255: also sold short-barreled (Concealability threshold 3, DV 3, AR 8/8/4/—/—); no price or Availability of its own: the
    # normal version's (user's request, Dec 2026)
    ("Defiance T-250 (short-barreled)", "Shotgun", "3P", "SS/SA", "8/8/4/—/—", "5(m)", 2, "L", 330),
    ("Mossberg CMDT", "Shotgun", "4P", "SA/BF", "4/11/7/—/—", "10(c)", 4, "L", 700),
    ("PJSS Model 55", "Shotgun", "4P", "SA/BF(short)", "3/12/8/—/—", "2(b)", 5, "L", 325),
    ("Remington Roomsweeper", "Shotgun", "5P", "SA", "9/8/4/—/—", "8(m)", 2, "L", 325),
    ("AK-97", "Rifle", "5P", "SA/BF/FA", "4/11/9/7/1", "38(c)", 2, "L", 2100),
    ("Ares Alpha", "Rifle", "4P", "SA/BF/FA", "4/10/9/7/2", "42(c)", 5, "L", 3400),
    ("Colt M23", "Rifle", "4P", "SA/BF/FA", "5/8/8/8/1", "40(c)", 2, "L", 2100),
    ("FN-HAR", "Rifle", "5P", "SA/BF/FA", "3/11/10/6/1", "35(c)", 3, "L", 2100),
    ("Yamaha Raiden", "Rifle", "4P", "SA/BF/FA", "4/11/10/7/2", "60(c)", 5, "L", 3200),
    ("Ares Desert Strike", "Sniper Rifle", "5P", "SA", "3/10/10/10/10", "14(c)", 4, "I", 11000),
    ("Cavalier Arms Crockett EBR", "Sniper Rifle", "5P", "SA/BF", "3/8/11/8/8", "20(c)", 5, "I", 9050),
    ("Ranger Arms SM-5", "Sniper Rifle", "5P", "SA", "3/6/9/11/12", "15(c)", 5, "I", 13200),
    ("Remington 900", "Sniper Rifle", "5P", "SS", "2/7/10/12/11", "5(m)", 3, "L", 12000),
    ("Ruger 101", "Sniper Rifle", "5P", "SA", "2/6/10/12/11", "8(m)", 2, "L", 11100),
    ("Barret Model 122", "Sniper Rifle", "6P", "SA", "1/8/11/16/14", "10(c)", 6, "I", 15200),
    ("Ingram Valiant", "Machine Gun", "4P", "SA/BF/FA", "2/11/12/7/3", "50(c)/100(belt)", 4, "L", 4175),
    ("Stoner-Ares M202", "Machine Gun", "5P", "SA/BF/FA", "1/10/11/7/6", "50(c)/100(belt)", 4, "L", 6900),
    ("RPK HMG", "Machine Gun", "6P", "SA/BF/FA", "1/10/12/8/7", "50(c)/100(belt)", 5, "L", 8000),
    ("Panther XXL", "Assault Cannon", "7P", "SA", "1/9/12/8/6", "15(c)", 6, "I", 10000),
]:
    ranged(*r)
# Core p.263 grenades table. Minigrenades (for grenade launchers) have the same effects (p.263); the book gives no separate price.
_MINI = "; also as a minigrenade for grenade launchers (same effects)"
g("Grenade, stun", "Ranged", "Grenade", 4, "L", 100, "DV 10S/8S/6S (GZ/Close/Near), blast 15m; flash-bang: Blinded I, Deafened I, Dazed" + _MINI)
g("Grenade, fragmentation", "Ranged", "Grenade", 4, "I", 150, "DV 16P/12P/8P (GZ/Close/Near), blast 20m" + _MINI)
g("Grenade, high explosive", "Ranged", "Grenade", 4, "I", 150, "DV 16P/10P/4P (GZ/Close/Near), blast 15m" + _MINI)
g("Grenade, gas", "Ranged", "Grenade", 4, "I", 50, "Gas cloud of a chosen chemical or toxin (p.121), about 10 combat rounds; add the cost of 20 doses of the chemical" + _MINI)
g("Grenade, smoke/thermal", "Ranged", "Grenade", 4, "I", 50, "Smoke: Blinded I acting through it, Blinded II from within, about 10 combat rounds" + _MINI)
g("Flash-pak", "Ranged", "Grenade", 4, "L", 125, "Blinded III/II/I (GZ/Close/Near), blast 10m (Normal vision; low-light +1 level, flare compensation -1, "
  "no effect on thermographic/ultrasound); 10 charges, one per combat round")

def armor(name, dr, cap, av, lg, cost, cat="Armor"):
    g(name, cat, "Armor" if cat == "Armor" else "Helmet", av, lg, cost, f"Defense +{dr}, Capacity {cap}", cap=cap, dr=dr)
for r in [("Armor clothing", 2, 4, 2, "", 500), ("Armor jacket", 4, 8, 2, "", 1000), ("Armor vest", 3, 6, 2, "", 750),
          ("Chameleon suit", 2, 4, 4, "I", 2000), ("Full body armor", 5, 10, 4, "L", 2000), ("Lined coat", 3, 7, 2, "", 900),
          ("Urban explorer jumpsuit", 3, 6, 2, "", 800)]:
    armor(*r)
armor("Full body armor helmet", 2, 6, 4, "L", 500, cat="Armor Accessory")
armor("Helmet", 1, 4, 1, "", 200, cat="Armor Accessory")
for n in ["Chemical protection", "Cold resistance", "Fire resistance", "Electricity resistance"]:
    g(f"Armor mod: {n}", "Armor Accessory", "Armor mod", 3, "", 0, "Uses Capacity = rating", rmin=1, rmax=6, cost_r=250)
g("Armor mod: Chemical seal", "Armor Accessory", "Armor mod", 5, "", 3000, "Capacity 6")

for n, dr, df, prog, av, cost in [("Meta Link", 1, "1/0", 0, 2, 100), ("Sony Emperor", 2, "1/1", 1, 2, 700), ("Renraku Sensei", 3, "2/0", 1, 2, 1000),
                                  ("Erika Elite", 4, "2/1", 2, 2, 2500), ("Hermes Ikon", 5, "3/0", 2, 3, 5000), ("Transys Avalon", 6, "3/1", 3, 3, 8000)]:
    g(n, "Commlink", "Commlink", av, "", cost, f"Device Rating {dr}, D/F {df}, Programs {prog}")
for n, dr, at, prog, av, cost in [("Erika MCD-6", 1, "4/3", 2, 3, 24750), ("Spinrad Falcon", 2, "5/4", 4, 3, 61500), ("MCT 360", 3, "6/5", 6, 3, 95000),
                                  ("Renraku Kitsune", 4, "7/6", 8, 4, 107000), ("Shiawase Cyber-6", 5, "8/7", 10, 5, 172500), ("Fairlight Excalibur", 6, "9/8", 12, 6, 410600)]:
    g(n, "Cyberdeck", "Cyberdeck", av, "I", cost, f"Device Rating {dr}, A/S {at}, Programs {prog}")
for n, av, lg, cost, st, rr in [("AR gloves", 1, "", 150, "Device Rating 3", 0), ("Printer", 1, "", 25, "", 0), ("Satellite link", 3, "", 500, "", 0),
                            ("Sim module", 0, "", 100, "Add to commlink/deck", 0), ("Sim module (hot sim)", 2, "I", 250, "Add to commlink/deck", 0),
                            ("Simrig", 4, "", 1000, "", 0), ("Subvocal mic", 2, "", 50, "", 0), ("Trid projector", 1, "", 200, "", 0), ("Trodes", 1, "", 70, "", 0),
                            ("Micro-transceiver", 1, "", 100, "", 0), ("Tag eraser", 3, "", 450, "", 0), ("Security/stealth tags (10)", 2, "", 10, "", 0),
                            ("Sensor tags (10)", 2, "", 40, "", 0), ("Cyberprogram, hacking", 4, "I", 250, "", 0), ("Datasoft", 2, "", 120, "", 0),
                            ("Mapsoft", 2, "", 100, "", 0), ("Shopsoft", 2, "", 150, "", 0), ("Knowsoft", 2, "", 2500, "", 0)]:
    g(n, "Electronics", "Electronics", av, lg, cost, st)
g("Headjammer", "Electronics", "Countermeasure", 5, "I", 0, "", rmin=1, rmax=6, cost_r=150)
g("Jammer, area", "Electronics", "Countermeasure", 4, "L", 0, "", rmin=1, rmax=6, cost_r=200)
g("Jammer, directional", "Electronics", "Countermeasure", 4, "L", 0, "", rmin=1, rmax=6, cost_r=200)
g("White noise generator", "Electronics", "Countermeasure", 3, "", 0, "", rmin=1, rmax=6, cost_r=50)
g("Activesoft", "Electronics", "Skillsoft", 4, "", 0, "", rmin=1, rmax=6, cost_r=5000)
g("Linguasoft", "Electronics", "Skillsoft", 1, "", 0, "", rmin=1, rmax=4, cost_r=1500)   # Core p.272: no higher than Rating 4
g("Fake SIN", "ID", "Identification", 4, "I", 0, "", rmin=1, rmax=6, cost_r=2500)
g("Fake license", "ID", "Identification", 4, "I", 0, "", rmin=1, rmax=6, cost_r=200)
for n, av, cost in [("Tool kit", 1, 500), ("Tool shop", 4, 5000)]:
    g(n, "Tools", "Tools", av, "", cost)
for n, av, lg, cost in [("Binoculars (capacity 3)", 1, "", 150), ("Camera (capacity 6)", 1, "", 600), ("Micro-camera", 1, "", 100),
                        ("Contacts (capacity 3)", 2, "", 600), ("Glasses (capacity 4)", 1, "", 400), ("Goggles (capacity 6)", 1, "", 300),
                        ("Endoscope", 3, "", 250), ("Imaging scope", 1, "", 300), ("Periscope", 2, "", 50),
                        ("Vision mod: Low-light vision", 2, "", 500), ("Vision mod: Smartlink", 2, "", 2000), ("Vision mod: Thermographic vision", 2, "", 500),
                        ("Vision mod: Vision enhancement", 1, "", 500), ("Vision mod: Vision magnification", 1, "", 250),
                        ("Vision mod: Flare compensation", 1, "", 250), ("Vision mod: Image link", 1, "", 25), ("Vision mod: Ultrasound link", 1, "", 300),
                        ("Earbuds (capacity 3)", 1, "", 150), ("Headphones (capacity 6)", 1, "", 300), ("Audio mod: Spatial recognizer", 2, "", 1000),
                        ("Audio mod: Audio enhancement", 1, "", 500),
                        ("Lockpick set", 2, "", 250), ("Keycard copier", 4, "I", 600), ("Monofilament chainsaw", 3, "", 500), ("Miniwelder", 1, "", 250),
                        ("Thermite burning bar", 5, "L", 500), ("Climbing gear", 1, "", 200), ("Diving gear", 3, "", 2000), ("Flashlight", 1, "", 25),
                        ("Gas mask", 1, "", 200), ("Gecko tape gloves", 3, "", 250), ("Hazmat suit", 3, "", 3000), ("Microflare launcher", 1, "", 175),
                        ("Rappelling gloves", 1, "", 50), ("Survival kit", 2, "", 200), ("Grapple gun", 3, "", 500), ("Myomeric rope (10m)", 4, "", 200),
                        ("Biomonitor", 2, "", 300), ("Medkit supplies", 1, "", 100), ("Antidote patch", 3, "", 150), ("Trauma patch", 3, "", 500),
                        ("Metal restraints", 1, "", 20), ("Plasteel restraints", 2, "", 50)]:
    g(n, "Misc", "Misc", av, lg, cost)
g("Audio mod: Select sound filter", "Misc", "Misc", 3, "", 0, "", rmin=1, rmax=3, cost_r=250)          # Core p.276: Rating 1 to 3
g("Maglock passkey", "Misc", "B&E", 3, "I", 0, "", rmin=1, rmax=4, cost_r=2000)
g("Sequencer", "Misc", "B&E", 4, "I", 0, "", rmin=1, rmax=6, cost_r=250)
g("Medkit", "Misc", "Medical", 3, "", 0, "", rmin=1, rmax=6, cost_r=250)
g("Respirator", "Misc", "Survival", 1, "", 0, "", rmin=1, rmax=6, cost_r=50)
g("Chemsuit", "Misc", "Survival", 4, "", 0, "", rmin=1, rmax=6, cost_r=150)

# ---- Cyberware ----
def cw(name, sub, ess, cap, av, lg, cost, **kw):
    g(name, "Cyberware", sub, av, lg, cost, kw.pop("stats", f"Capacity {cap}" if cap else ""), ess=ess, cap=cap, **kw)
cw("Commlink implant", "Headware", 0.2, "[2]", 2, "", 2000, stats="+ cost of the commlink")
cw("Control rig", "Headware", 0, "", 4, "L", 0, rmin=1, rmax=3, cost_r=30000, ess_r=1.0)
cw("Cortex bomb, kink", "Headware", 0, "[1]", 6, "I", 10000)
cw("Cortex bomb, micro", "Headware", 0, "[2]", 6, "I", 25000)
cw("Cyberdeck implant", "Headware", 0.4, "[4]", 4, "L", 5000, stats="+ cost of the cyberdeck")
for r, (df, init, av, ess, cost) in enumerate([("4/3", 1, 3, 1, 45000), ("5/4", 1, 3, 1.5, 65000), ("6/5", 1, 3, 2, 80000),
                                              ("7/6", 2, 4, 2.3, 95000), ("8/7", 2, 5, 2.6, 140000), ("9/8", 2, 6, 3, 210000)], 1):
    cw(f"Cyberjack {r}", "Headware", ess, "", av, "L", cost, stats=f"D/F {df}, VR init dice +{init}")
cw("Datajack", "Headware", 0.1, "", 2, "", 1000)
cw("Datalock", "Headware", 0.1, "", 4, "", 0, rmin=1, rmax=12, cost_r=1000)
cw("Olfactory booster", "Headware", 0.2, "", 3, "", 0, rmin=1, rmax=3, cost_r=4000)
cw("Simrig implant", "Headware", 0.2, "", 4, "L", 4000)
cw("Skilljack", "Headware", 0, "", 4, "", 0, rmin=1, rmax=6, cost_r=20000, ess_r=0.1)
cw("Taste booster", "Headware", 0.2, "", 3, "", 0, rmin=1, rmax=3, cost_r=3000)
cw("Tooth compartment", "Headware", 0, "", 4, "", 800)
cw("Ultrasound sensor", "Headware", 0.3, "[2]", 4, "", 3600)
cw("Voice modulator", "Headware", 0.2, "", 4, "L", 0, rmin=1, rmax=3, cost_r=5000)
for r, (ess, cap, av, cost) in enumerate([(0.1, 1, 2, 1000), (0.2, 4, 2, 4000), (0.3, 8, 3, 6000), (0.4, 12, 3, 10000), (0.5, 16, 3, 16000)], 1):
    cw(f"Cybereyes {r}", "Eyeware", ess, cap, av, "", cost, stats=f"Capacity {cap}")
for n, ess, cap, av, lg, cost in [("Flare compensation", 0.1, "[1]", 2, "", 1000), ("Image link", 0.1, "", 2, "", 800),
                                  ("Low-light vision (eye)", 0.1, "[2]", 2, "", 1500), ("Ocular drone", 0.3, "[6]", 3, "", 6000),
                                  ("Smartlink (eye)", 0.2, "[3]", 3, "L", 4000), ("Thermographic vision (eye)", 0.1, "[2]", 2, "", 2000),
                                  ("Vision enhancement (eye)", 0.1, "[2]", 3, "", 4000), ("Vision magnification (eye)", 0.1, "[2]", 3, "", 2000)]:
    cw(n, "Eyeware", ess, cap, av, lg, cost)
cw("Retinal duplication", "Eyeware", 0.1, "[1]", 5, "I", 0, rmin=1, rmax=6, cost_r=20000)
for r, (ess, cap, av, cost) in enumerate([(0.1, 1, 2, 1000), (0.2, 4, 2, 3000), (0.3, 8, 3, 4500), (0.4, 12, 3, 7500), (0.5, 16, 3, 11000)], 1):
    cw(f"Cyberears {r}", "Earware", ess, cap, av, "", cost, stats=f"Capacity {cap}")
for n, ess, cap, av, cost in [("Audio enhancement (ear)", 0.1, "[1]", 2, 4000), ("Balance augmenter", 0.1, "[4]", 3, 8000),
                              ("Damper", 0.1, "[1]", 2, 2250), ("Sound link", 0.1, "", 2, 1000), ("Spatial recognizer (ear)", 0.1, "[2]", 3, 4000)]:
    cw(n, "Earware", ess, cap, av, "", cost)
cw("Select sound filter", "Earware", 0.1, "[Rating]", 4, "", 0, rmin=1, rmax=6, cost_r=3500)
cw("Bone lacing (plastic)", "Bodyware", 0.5, "", 3, "L", 8000)
cw("Bone lacing (aluminum)", "Bodyware", 1.0, "", 4, "L", 18000)
cw("Bone lacing (titanium)", "Bodyware", 1.5, "", 6, "L", 30000)
cw("Dermal plating", "Bodyware", 0, "", 4, "L", 0, rmin=1, rmax=4, cost_r=4000, ess_r=0.3, stats="Defense Rating +Rating (check p.288)")
cw("Fingertip compartment", "Bodyware", 0.1, "[1]", 2, "", 3000)
cw("Grapple gun implant", "Bodyware", 0.5, "[4]", 3, "", 5000)
cw("Reaction enhancers", "Bodyware", 0, "", 4, "L", 0, rmin=1, rmax=4, cost_r=15000, ess_r=0.3, battr="Reaction", br=1)
cw("Skillwires", "Bodyware", 0, "", 4, "", 0, rmin=1, rmax=6, cost_r=20000, ess_r=0.1)
cw("Smuggling compartment", "Bodyware", 0.2, "", 3, "", 7500)
for r, (av, lg, cost) in enumerate([(3, "L", 40000), (3, "L", 150000), (4, "I", 250000), (6, "I", 400000)], 1):
    cw(f"Wired reflexes {r}", "Bodyware", float(r), "", av, lg, cost, battr="Reaction", bb=r, ib=r, stats=f"+{r} Reaction, +{r} Initiative die")
for n, ess, av, sc, sc_cap, oc, oc_cap in [("Skull", 0.75, 5, 15000, 2, 10000, 4), ("Torso", 1.5, 4, 25000, 5, 20000, 10),
                                          ("Arm", 1.0, 4, 20000, 8, 15000, 15), ("Forearm", 0.45, 3, 12000, 5, 10000, 10),
                                          ("Hand", 0.25, 3, 6000, 2, 5000, 4), ("Leg", 1.0, 4, 20000, 10, 15000, 20),
                                          ("Lower leg", 0.45, 4, 12000, 6, 10000, 12), ("Foot", 0.25, 4, 6000, 2, 5000, 4)]:
    cw(f"Cyberlimb: {n} (synthetic)", "Cyberlimb", ess, sc_cap, av, "", sc, stats=f"Capacity {sc_cap}")
    cw(f"Cyberlimb: {n} (obvious)", "Cyberlimb", ess, oc_cap, av, "", oc, stats=f"Capacity {oc_cap}")
cw("Cyberlimb armor", "Cyberlimb", 0, "[Rating]", 0, "L", 0, rmin=1, rmax=6, avail_r=1, cost_r=5000)
# Core p.289: an increase raises one attribute of the limb (Strength or Agility), up to +4 over the user's unaugmented value
# (Body Shop p.44); one item per attribute, fitted to a full cyberlimb (column W); Rating 1-4: the maximum augmented increase is 4 (Core p.289)
for _a in ("Strength", "Agility"):
    cw(f"Cyberlimb attribute increase ({_a})", "Cyberlimb", 0, "[Rating]", 0, "", 0, rmin=1, rmax=4, avail_r=1, cost_r=5000,
       stats=f"Raises the {_a} of the full cyberlimb it's fitted to (column W) by its Rating, to at most your unaugmented {_a} + 4; applies to that limb only")
cw("Cyberlimb gyromount", "Cyberlimb", 0, "[8]", 5, "I", 6000)
cw("Cyberlimb holster", "Cyberlimb", 0, "[5]", 4, "", 2000)
cw("Cyberlimb hydraulic jacks", "Cyberlimb", 0, "[Rating]", 4, "", 0, rmin=1, rmax=6, cost_r=2500)
cw("Cyberlimb smuggling compartment", "Cyberlimb", 0, "[5]", 2, "", 6000)
for n, ess, cap, av, lg, cost in [("Shock limb", 0.25, "[1]", 3, "", 5000), ("Handblade", 0.15, "[1]", 4, "I", 2000),
                                  ("Handblade, retractable", 0.25, "[2]", 4, "I", 2500), ("Hand razors", 0.15, "[1]", 3, "I", 1000),
                                  ("Hand razors, retractable", 0.25, "[2]", 3, "I", 1250), ("Spurs", 0.15, "[1]", 4, "I", 3000),
                                  ("Spurs, retractable", 0.25, "[3]", 4, "I", 5000), ("Implant hold-out pistol", 0.1, "[2]", 3, "L", 2000),
                                  ("Implant light pistol", 0.25, "[4]", 3, "L", 3000), ("Implant machine pistol", 0.5, "[6]", 4, "L", 3500),
                                  ("Implant heavy pistol", 0.5, "[6]", 4, "L", 4300), ("Implant SMG", 1.0, "[8]", 5, "L", 4800),
                                  ("Implant shotgun", 1.25, "[10]", 5, "L", 8500), ("Implant weapon: external clip port", 0.1, "[1]", 1, "", 1000),
                                  ("Implant weapon: laser sight", 0.1, "[1]", 1, "", 1000), ("Implant weapon: silencer/suppressor", 0.1, "[2]", 4, "I", 1000)]:
    cw(n, "Implant Weapon", ess, cap, av, lg, cost, stats=f"Capacity {cap} (if in a cyberlimb)")

def bw(name, sub, ess, av, lg, cost, **kw):
    g(name, "Bioware", sub, av, lg, cost, kw.pop("stats", ""), ess=ess, **kw)
bw("Adrenaline pump", "Bioware", 0, 5, "I", 0, rmin=1, rmax=3, cost_r=55000, ess_r=0.75)
bw("Bone density augmentation", "Bioware", 0, 4, "L", 0, rmin=1, rmax=4, cost_r=5000, ess_r=0.3)
bw("Cat's eyes", "Bioware", 0.1, 3, "", 4000)
bw("Enhanced articulation", "Bioware", 0.2, 4, "", 30000)
bw("Muscle augmentation", "Bioware", 0, 4, "L", 0, rmin=1, rmax=4, cost_r=31000, ess_r=0.2, battr="Strength", br=1)
bw("Muscle toner", "Bioware", 0, 4, "L", 0, rmin=1, rmax=4, cost_r=32000, ess_r=0.2, battr="Agility", br=1)
bw("Orthoskin", "Bioware", 0, 4, "L", 0, rmin=1, rmax=4, cost_r=6000, ess_r=0.25)
bw("Platelet factories", "Bioware", 0.2, 4, "", 17000)
bw("Skin pocket", "Bioware", 0.1, 4, "", 12000)
bw("Suprathyroid gland", "Bioware", 0.7, 5, "L", 140000)
bw("Symbiotes", "Bioware", 0, 4, "", 0, rmin=1, rmax=4, cost_r=3500, ess_r=0.2)
bw("Synthacardium", "Bioware", 0, 3, "", 0, rmin=1, rmax=3, cost_r=30000, ess_r=0.1)
bw("Tailored pheromones", "Bioware", 0, 4, "L", 0, rmin=1, rmax=4, cost_r=31000, ess_r=0.2)
bw("Toxin extractor", "Bioware", 0, 4, "", 0, rmin=1, rmax=6, cost_r=4800, ess_r=0.2)
bw("Tracheal filter", "Bioware", 0, 4, "", 0, rmin=1, rmax=6, cost_r=4500, ess_r=0.1)
bw("Cerebral booster", "Cultured Bioware", 0, 5, "", 0, rmin=1, rmax=3, cost_r=31500, ess_r=0.2, battr="Logic", br=1)
bw("Damage compensator", "Cultured Bioware", 0, 5, "L", 0, rmin=1, rmax=12, cost_r=2000, ess_r=0.1)
bw("Mnemonic enhancer", "Cultured Bioware", 0, 5, "", 0, rmin=1, rmax=3, cost_r=9000, ess_r=0.1)
bw("Pain editor", "Cultured Bioware", 0.3, 5, "I", 48000)
bw("Reflex recorder (Skill)", "Cultured Bioware", 0.1, 5, "", 14000)
bw("Sleep regulator", "Cultured Bioware", 0.1, 5, "", 12000)
bw("Synaptic booster", "Cultured Bioware", 0, 5, "L", 0, rmin=1, rmax=3, cost_r=95000, ess_r=0.5, battr="Reaction", br=1, ir=1,
   stats="+Rating Reaction, +Rating Initiative dice")

for n, mult, plus, cost in [("Enchanting focus", 3, 0, 5000), ("Metamagic focus", 3, 0, 9000), ("Power focus", 6, 3, 18000),
                            ("Qi focus", 2, 0, 3000), ("Spell focus", 2, 0, 4000), ("Spirit focus", 2, 0, 4000), ("Weapon focus", 3, 3, 7000)]:
    g(n, "Magical", "Focus", plus, "L", 0, f"Bonding Karma = Force x {mult}", rmin=1, rmax=6, avail_r=1, cost_r=cost)
g("Magical lodge materials", "Magical", "Lodge", 0, "L", 0, "Rating = Force", rmin=1, rmax=6, avail_r=1, cost_r=500)
g("Reagents (per dram)", "Magical", "Reagents", 2, "", 50)
for n, av, cost in [("Spell formula: Combat", 3, 2000), ("Spell formula: Detection", 2, 500), ("Spell formula: Health", 2, 500),
                    ("Spell formula: Illusion", 3, 1000), ("Spell formula: Manipulation", 3, 1500)]:
    g(n, "Magical", "Formula", av, "L", cost)
