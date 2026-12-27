# Fixes from an audit of the gear list against the PDFs (parser damage the table parsers left behind).
# apply(GEAR) -> new GEAR; PAGES = printed pages for items added or renamed here.
# Gear tuple: (name, cat, sub, rmin, rmax, av, av_r, legal, cost, cost_r, ess, ess_r, cap, dr, battr, bb, br, ib, ir, stats, src)
import re

def _g(name, cat, sub, cost, av=0, legal="", stats="", src="", rmin=0, rmax=0, av_r=0, cost_r=0, ess=0, ess_r=0, cap="", dr=0):
    return (name, cat, sub, rmin, rmax, av, av_r, legal, cost, cost_r, ess, ess_r, cap, dr, "", 0, 0, 0, 0, stats, src)

# ---- 1. Body Shop "Taming the Wild" (p.134-164): augmentations for animals, not characters; the tables also parsed badly
def _critter(g, pages):
    pg = pages.get(g[0])
    return g[20] == "Body Shop" and (g[0].startswith(("Critter", "Augmentation Additional Critter", "Enhancement ")) or "critter" in g[2].lower()
                                     or "exoframe" in g[2].lower() or (isinstance(pg, int) and 134 <= pg <= 164))

# ---- 2. junk rows: garbled duplicates of items that exist under their proper name
_JUNK = {("Firing Squad", "Clewear"), ("Firing Squad", "Medium"), ("Hack & Slash", "Xiao Homestation"), ("Double Clutch", "They’re known for messes like that."), ("Double Clutch", "SU-41 Fixer"),
         # Gun Rack cards whose parse ran into the next card (its name has curly quotes the contents-page match missed), so
         # they carry that weapon's stats: PJSS Model 55 got the AA-16 'Warhammer' (p.31), the War Hound's underbarrel shotgun
         # got the M-1400 'Springfield' (p.39), the Raiden got the M-22A1 'Mad Mamma' (p.44). The real weapons are listed from
         # Core / Firing Squad; the War Hound's shotgun is part of the rifle (see _STATS).
         ("Gun Rack", "PJSS Model 55 (shotgun)"), ("Gun Rack", "Onotari Arms War Hound (shotgun)"), ("Gun Rack", "Yamaha Raiden (shotgun)"),
         # rows read from contents pages (p.3): critter augmentations (Body Shop p.142, "Taming the Wild") and a copy of the
         # Ares-DocWagon First Responder (Double Clutch p.96) whose name lost its second line
         ("Body Shop", "Natural Weapon"), ("Body Shop", "Physical Attribute"), ("Double Clutch", "Ares-DocWagon"),
         # the critter "Corrosive Spit Glands" (Body Shop p.139), which took the bioware's page and so missed the critter filter
         ("Body Shop", "Corrosive Spit"),
         # book audit (Dec 2026): "Accepted" is a copy of the minor transgenic cosmetic infusion (Body Shop p.104, a table
         # heading read as a name); Deadly Arts' "Pistol" / "H. Pistol" / "Launcher" are the Firebolt (p.63), Ferrus Minor
         # (p.61) and M8330 mortar (p.60) rows cut in two; Firing Squad's p.152-156 summary tables repeat weapons listed from
         # their own pages, with the name run into the next row's (Roaring Thunder, Black Knight, Ultimax 83, Model 73,
         # War Hound = Gun Rack's card, Tactical Model 72); "Gunstock Clubs" is the Gunstock Warclub's p.16 row, garbled
         ("Body Shop", "Accepted"), ("Deadly Arts", "Pistol"), ("Deadly Arts", "H. Pistol"), ("Deadly Arts", "Launcher"),
         ("Firing Squad", "Crackshot Arms Roaring"), ("Firing Squad", "Thunder Ingram Black Knight"), ("Firing Squad", "Model 69 Ultimax 83"),
         ("Firing Squad", "“Springfield” Shiawase Arms Model 73"), ("Firing Squad", "Alpha/Beta Onotari Arms War Hound"),
         ("Firing Squad", "Emergency Responder Shiawase Arms Tactical"), ("Firing Squad", "Gunstock Clubs"),
         # second copies of an item under a cut or run-together name (same book, page and price): Increased spectrum hearing,
         # Cosmetic Body Makeover, Microdeck Watchman (the Electronics row; the cyberdeck row is renamed below), Pulmonary
         # arcane arrester, Saab Gladius 998TI, Ranger Arms M-1400 "Springfield", Krime Kaltrops, the chemical gland options,
         # Dassault Alpenstock (Firing Squad p.13), the Carl Gustaf shell (missing_gear.py), and Deadly Arts p.143's missiles
         # (listed as "Missile: <name> (<type>)" below; "Pilum ATM" / "Vespae SAM" are their p.58 launcher-table rows)
         ("Body Shop", "Increased spectrum nor Action"), ("Body Shop", "SHADO Cosmetic Body Makeover"), ("Hack & Slash", "Microdeck Watchman"),
         ("Body Shop", "Pulmonary arcane"), ("Double Clutch", "Gladius 998TI"), ("Firing Squad", "Ranger Arms M-1400"),
         ("Firing Squad", "Kaltrops"), ("Body Shop", "Exhalation spray"), ("Body Shop", "Mimic option"), ("Body Shop", "Weapon reservoir"),
         ("Firing Squad", "Assault Alpenstock"), ("Deadly Arts", "Gustaf"), ("Deadly Arts", "Pilum ATM"), ("Deadly Arts", "Vespae SAM"),
         *{("Deadly Arts", m_) for m_ in ("Ares Warhawk", "Krupp Bombard", "Krupp Onager", "Krupp Trebuchet", "Loral-Vaught Pit Viper",
                                          "MCT-GM Kiba", "Northrop-Lockheed Pilum", "Northrop-Lockheed Scorpio", "Northrop-Lockheed Vespae",
                                          "Saab-Saaker AIM-11V")}}   # Revolution's stats under a sentence from the text; SU-41 Fixer = summary-table copy of Sukhoi Su-41 Fixer (p.87)   # last: duplicate of the dataterm row

# ---- 3. armor: (DR, Social, Capacity, Avail, legality, cost, extra note) from the books' armor tables
_ARMOR = {  # Firing Squad p.55 summary table
    "Ace of Cups": (4, "+3", 8, 5, "", 1500, ""), "Ace of Swords": (3, "+2", 6, 4, "", 1000, ""), "Ace of Wands": (3, "+4", 9, 5, "", 1400, ""),
    "Ace of Coins": (3, "+6", 6, 5, "", 2100, ""), "Ace of Spades": (3, "+3", 8, 4, "", 1100, ""), "Ace of Clubs": (3, "+3", 7, 5, "", 1200, ""),
    "Ace of Hearts": (3, "+4", 7, 5, "", 1300, ""), "Ace of Diamonds": (4, "+3", 7, 6, "", 1400, ""), "Big Game Hunter": (4, "–4", 7, 3, "", 3500, ""),
    "CycleWear": (3, "–5", 8, 3, "", 500, ""), "ReaLeather Jacket": (2, "+5", 2, 4, "", 3000, ""),
    "Securetech AAS": (1, "–1", 2, 3, "", 500, "; Cumulative: DR adds to other worn armor"),
    "Sleeping Tiger": (3, "+5", 6, 4, "", 4500, ""), "Summit Suit": (3, "+4", 6, 5, "", 2400, " (p.52; the p.55 table says Social +5, 2,600¥)"),
    "Synergist Business Line": (2, "+3", 4, 4, "", 1900, ""), "Synthleather Jacket": (1, "–2", 3, 1, "", 300, ""),
    "Ballistic Mask": (1, "–2", 4, 2, "", 200, "; Cumulative: DR adds to other worn armor, but not to a helmet"), "Mil-Spec Armor (Light)": (8, "–6", 10, 9, "I", 17000, ""),
    "Mil-Spec Armor (Medium)": (9, "–7", 12, 9, "I", 22000, ""), "Mil-Spec Helmet": (2, "–4", 8, 9, "I", 12000, ""),
    "Mystic Tough": (4, "–2", 6, 6, "L", 11000, "; Mystic Weave 2; –4 dice pool on the wearer's own magic"),
    "MEMS Tactical Armor Vest": (3, "–2", 20, 2, "", 900, ""),
    # Deadly Arts p.176
    "Ares Armored Survivalist": (3, "–3", 6, 3, "", 1500, ""), "Armored Backpack": (2, "–1", 2, 3, "", 250, ""), "Backpack (armor)": (0, "0", 2, 2, "", 50, ""),
    "Body Armor Bag": (2, "–4", 3, 2, "", 750, ""), "Ghillie Suit": (2, "–4", 4, 4, "", 600, ""),
    "Basic (military armor)": (4, "–7", 0, 5, "I", 45000, ""), "Recovery (military armor)": (4, "–8", 4, 6, "I", 100000, ""),
    "Shield Bearer": (6, "–8", 2, 6, "I", 47500, ""), "Twitch (military armor)": (2, "–7", 0, 5, "I", 35000, ""),
    "Vulture (military armor)": (2, "–8", 2, 8, "I", 110000, "; cyberwing-like glide device on the back"),
    "Wrecker (military armor)": (4, "–8", 4, 7, "I", 105000, ""),
    # Core p.338 (Hong Kong)
    "Dragonsilk Clothing": (1, "—", 8, 6, "", 5000, ""), "DragonThread Vest": (3, "—", 8, 4, "", 2000, ""),
}
_ARMOR_SRC = {"Firing Squad", "Deadly Arts", "Core (HK)"}
_ARMOR_PAGE = {"Wrecker (military armor)": 176, "Ares Armored Survivalist": 176, "Ghillie Suit": 176, "Shield Bearer": 176,
               "Twitch (military armor)": 176, "Body Armor Bag": 176, "Armored Backpack": 176}

# ---- 4. renames / relabels
_RENAME = {("Deadly Arts", "LK1"): "Railgun ammo LK1 (each)", ("Deadly Arts", "LK2"): "Railgun ammo LK2 (each)",
           ("Deadly Arts", "LK3"): "Railgun ammo LK3 (each)", ("Deadly Arts", "LK4"): "Railgun ammo LK4 (each)",
           ("Deadly Arts", "Option for"): "Guided option (Class 0 rocket)",
           ("Hack & Slash", "SLOTS Eastern Electronics"): "Eastern Electronics Term", ("Hack & Slash", "Term Xiao Homestation"): "Xiao Homestation",
           ("Deadly Arts", "Haym"): "Ergonomic Optimization",
           ("Companion", "Roto-Drone PACK"): "Grenade Barrage Roto-Drone PACK",     # Companion p.68 (name lost its first line)
           # Firing Squad p.33: the Horizon-Flynn Defense-Com line (hold-out pistol, taser, garrote; the light pistol and knife
           # are added in missing_gear.py); the p.154 summary table lost the line's name
           ("Firing Squad", "Hold-out Pistol"): "Horizon-Flynn Defense-Com Hold-out Pistol",
           ("Firing Squad", "Taser/Stun Gun"): "Horizon-Flynn Defense-Com Taser/Stun Gun",
           ("Firing Squad", "Garrote"): "Horizon-Flynn Defense-Com Garrote",
           ("Hack & Slash", "SHADOW Microdeck Watchman"): "Microdeck Watchman",          # Hack & Slash p.53 (a page header ran into the name)
           ("Firing Squad", "Mark I"): "M-TOC Mark I", ("Firing Squad", "Mark II"): "M-TOC Mark II", ("Firing Squad", "Mark III"): "M-TOC Mark III"}
_DATATERM = {"Eastern Electronics Term": (1, "1/0", 1), "Xiao Homestation": (2, "1/1", 1), "Novatech Edge": (3, "2/1", 1), "Spectrum VVX": (4, "2/2", 2),
             "Leviathan Executive": (5, "3/2", 2), "Hermes Home Connect": (6, "3/3", 3)}   # Hack & Slash p.52 dataterms
# garbled sub-category labels -> readable ones
_SUBFIX = {"Kind patter": "Armor", "Rms": "Dataterm", "Re": "Cyberware", "Rugs": "Drug", "Mos": "Electronics", "Stats": "Tactical network", "Essor codemods": "AI codemods",
           "Posits racial quality.": "Body modification", "Er impulse": "Bioware", "Ity and restraints": "Security and restraints",
           "Nanotech": "Nanotech", "Incendiary grenade": "Grenade", "Horizon-flynn defense-com weap": "Horizon-Flynn Defense-Com",
           "Crackshot arms roaring thunder": "Machine gun",
           "Ld hunt": "Armor", "Tial tr": "Armor", "Wireless l": "Military armor", "Allow o": "Bioweapons", "Erminals": "Cyberterminal",
           "Used)": "Cyberdeck part", "Digitally": "Cyberware", "Gital weapon codemods": "Digital weapon codemods", "Ink apps": "Link apps",
           "P stats": "Tac-app", "Re codemods": "Core codemods", "Nd entering gear": "Breaking and entering gear", "Aunchers": "Launchers",
           "These": "Machine gun", "To explosive": "Grenade", "And drugs": "Toxins and drugs", "Icle modding": "Vehicle Mod",
           "To which it": "Vehicle Mod", "Steel tiger": "Sniper rifle", "Red fox": "Special", "Cheetah": "SMG", "Cavalier marshal": "Heavy pistol",
           "Colt ms-27": "Shotgun", "Iron bull": "Shotgun", "Krime kaltrops": "Grenade", "Ultimax 71": "Machine pistol",
           "Ingram black knight": "Machine gun", "Molotov cocktail": "Grenade", "Biosenses table": "Biosenses", "Symbiont table": "Symbionts",
           "Command console table": "Rigger command console", "Odachi (long sword)": "Blades", "Assault alpenstock": "Clubs",
           "Pitchfork": "Blades", "Torch": "Clubs", "Btl and ripjacks": "BTL"}   # keys without the trailing spaces some labels carry
_STATS = {"Ergonomic Optimization": "Weapon modification: 1 slot",
          # Body Shop p.72 Bioweapons Stats table (the parsed stats were scraps of the next column's text)
          "Biospike, blade": "Close Combat (Unarmed): DV 3P, AR 7/—/—/—/—", "Biospike, claws": "Close Combat (Unarmed): DV 2P, AR 7/—/—/—/—",
          "Biosprayer, blind": "AR 4/1/—/—/—; Blinded status", "Biosprayer, confused": "AR 4/1/—/—/—; Confused status",
          "Biosprayer, dazed": "AR 4/1/—/—/—; Dazed status", "Biosprayer, nauseated": "AR 4/1/—/—/—; Nauseated status",
          "Fangs (bioware), non-retractable": "DV 2P, AR 2/—/—/—/—", "Fangs (bioware), retractable": "DV 2P, AR 3/—/—/—/—",
          "Horns (bioware)": "DV 3P, AR 7/—/—/—/— (+2 AR with Strength 6+)",
          "Natural venom": "Venom glands for biospikes, fangs, frog tongue, quills, stingers or thorns: Injection, Speed 1 Turn, Power 3, Effect Stun (+ Dazed, Poisoned)",
          "Stinger, tiny": "DV 1P, AR 4/—/—/—/—", "Stinger, medium": "DV 2P, AR 5/—/—/—/—", "Stinger, large": "DV 3P, AR 6/—/—/—/—",
          "Tusk, small": "Close Combat (Unarmed): DV 1P, AR 2/—/—/—/—", "Tusk, medium": "Close Combat (Unarmed): DV 1P, AR 3/—/—/—/—",
          "Tusk, large": "Close Combat (Unarmed): DV 2P, AR 4/—/—/—/—",
          "Corrosive spit": "Exotic Weapons (Spitter): DV 2P Chemical, AR 4/—/—/—/—; Corrosive status",
          # Gun Rack p.38: the card's underbarrel shotgun (not bought separately)
          "Onotari Arms War Hound": "DV 5P, Mode SA/BF/FA, Ammo 38(c), AR 4/11/9/6/2; underbarrel shotgun DV 3P, Mode SS/SA, AR 7/10/6/—/—, Ammo 6(c)",
          "Skeletal pneumaticity": "","M-TOC Mark I": "Tactical network: Device Rating 3, D/F 4/3, 2 active program slots; up to 9 users",
          "M-TOC Mark II": "Tactical network: Device Rating 5, D/F 6/5, 4 active program slots",
          "M-TOC Mark III": "Tactical network: Device Rating 7, D/F 7/6, 6 active program slots",
          "Guided option (Class 0 rocket)": "Upgrade for a rocket: Avail +1 (I), +2,500¥",
          "Railgun ammo LK1 (each)": "Vehicle railgun ammo (Estolica)", "Railgun ammo LK2 (each)": "Vehicle railgun ammo (Xicohtencatl)",
          "Railgun ammo LK3 (each)": "Vehicle railgun ammo (Relampago)", "Railgun ammo LK4 (each)": "Vehicle railgun ammo (Mixcoatl, Dornenwerfer)",
          # book audit (Dec 2026): notes that were scraps of the next column's text, replaced by the table's stats (or left
          # empty where the row has none beyond its price)
          # Companion p.50, p.61-62: PACKs whose notes held another PACK's contents (or only their end)
          "Cyberears PACK C": "Essence 0.3. Contains: cyberears (Rating 4) with audio enhancement, damper, select sound filter 4 and spatial recognizer",
          "Cyberears PACK D": "Essence 0.3. Contains: cyberears (Rating 3) with audio enhancement, balance augmenter, damper and spatial recognizer",
          "Cyberears PACK E": "Essence 0.2. Contains: cyberears (Rating 2) with audio enhancement, damper and spatial recognizer",
          "Dirt Poor PACK": "Contains: armor vest (chemical protection 1, cold resistance 1, electricity resistance 2, fire resistance 2); contacts (Rating 3: flare compensation, image link, low-light or thermographic); Defiance Super-Shock Taser with hidden arm slide and taser darts x10; Low lifestyle (1 month); micro-transceiver; shock gloves; Sony Emperor commlink",
          "Full Magician PACK": "Contains: armor jacket (chemical protection 2, cold resistance 2, electricity resistance 2, fire resistance 2); Chrysler-Nissan Jackrabbit (Maneuvering 2); contacts (flare compensation, image link, low-light or thermographic); fake licenses (Rating 4: Magician, Stun Grenades); fragmentation grenades x2; helmet; magical lodge materials (Force 6); mage-sight goggles; Medium lifestyle (1 month); optical binoculars; periscope; reagents x100; Shadowrunner Starter PACK; stim patches (Rating 6) x10; stun grenades x2; thermal smoke grenades x2; throwing knives x4. Suggested skills: Athletics, Conjuring, Enchanting, Sorcery",
          "Ranger Arms M-1400 “Springfield”": "Rifle, DV 5P, SA/BF, AR 1/7/10/9/8, Ammo 20(m)",
          "Katar": "Unarmed, DV 3P, AR 8/—/—/—/—", "War Fan": "Exotic, DV 1P, AR 6/—/—/—/—",
          "Tomahawk": "Blades, DV 2P, AR 10/9*/—/—/— (* thrown, max range 20 m)",
          "Chakram": "Thrown, DV 2P, AR 10/9/3/—/— (max range 100 m)",
          "Gunstock Warclub": "Clubs, DV 4S, AR 10/6/—/—/— (Near: thrown)",
          "Steel Tiger": "Sniper rifle, DV 5P, SA, AR 1/8/8/12/12, Ammo 10(c)",
          "FN MAG-6 MMG": "MMG, DV 5P, BF/FA, AR 2/11/11/8/7, Ammo 50(c) or 100(belt); gas vent, internal smartgun",
          "Ingram Black Knight": "HMG, DV 6P, BF/FA, AR 1/10/11/8/8, Ammo 10(m)",
          "Shiawase Arms Model 73": "DV 4P, SA/BF/FA, AR 4/11/10/8/3, Ammo 100(c)",
          "Shiawase Arms Tactical Model 72": "SMG, DV 2P, SA/BF/FA, AR 10/11/9/—/—, Ammo 28(c)",
          "Crackshot Arms Roaring Thunder": "DV 3P, BF/FA, AR 4/12/10/—/—, Ammo 100(belt)",
          "Ultimax 83": "DV 5P, FA, AR 4/8/8/6/4, Ammo 48(c)",
          "Caltrops": "DV 1P, blast 2 m", "Incendiary": "DV 6P/4P/2P (GZ/Close/Near), blast 15 m; fire damage",
          "Horizon-Flynn Defense-Com Taser/Stun Gun": "DV 5S(e), SS, AR 8/8/6/—/— (max range 20 m), Ammo 4(m); looks like a commlink",
          "Horizon-Flynn Defense-Com Hold-out Pistol": "DV 2P, SS, AR 10/10/—/—/—, Ammo 8(m); looks like a commlink",
          "Horizon-Flynn Defense-Com Garrote": "Exotic, DV 3P, AR 8/—/—/—/—; uses the wild die; looks like a commlink",
          **{n_: "" for n_ in ("Antennae", "Translation ear", "Knowledge infusion", "Metatype change", "Minor modification",
                                "Moderate modification", "Severe modification", "Myonuclear permanence", "Neuro-retention amplification",
                                "Troll/ork reduction", "Replacement limb (cultured), finger/nose/toe", "Replacement limb (cultured), full arm/leg",
                                "Replacement limb (cultured), hand/foot", "Replacement limb (cultured), partial arm/leg",
                                "Demolisher Spray Kit", "Demolisher Spray Refill", "Dynamic Handprint Kit", "Dynamic Handprint Refill",
                                "Nanocosmetics Kit", "Nanocosmetics Refill", "Nanopaste Disguise Kit", "Nanopaste Disguise Refill",
                                "Universal Sealant Refill", "Nanoscanner", "Biometric reader", "Card reader", "Keypad", "Lock", "Maglock",
                                "Chem patch", "MD-3X", "MD-9")}}
# notes that only repeat the row's Essence / Capacity / Availability (or a dash) as read from the table: dropped
_TOK = r"(?:[\d.]+|\[\d+\]|\d+\([LI]\)|\d+[LI]|—)"
_ECHO = re.compile(r"^[—–\s,•]*(?:" + _TOK + r"[\s,]*)*$")
_ECHO_CATS = {"Cyberware", "Bioware", "Geneware", "Nanotech", "Implant Weapon"}

# ---- 5. Double Clutch p.137 secondary propulsion: cost is Body x N; rating = the vehicle's Body
_PROP = {"Amphibious, Submarine": (5, 5, 10, 40, 4, 6, "L", 3000), "Amphibious, Surface": (4, 10, 15, 60, 3, 3, "", 1000),
         "Glide Package": (5, 5, 10, 60, 2, 3, "", 1500), "Hovercraft": (4, 10, 15, 90, 3, 6, "", 3000), "Rocket Booster": (7, 100, 50, 300, 3, 8, "I", 6000),
         "Rotor": (5, 10, 20, 120, 4, 6, "L", 5000), "Tracked": ("4/2", 4, 15, 60, 2, 5, "", 2000), "Vector Thrust (LAV)": (4, 25, 50, 300, 5, 7, "L", 9000),
         "Walker": ("3/3", 10, 15, 30, 4, 6, "", 4000), "Wheeled": ("3/4", 10, 15, 120, 2, 3, "", 1000), "Winged": (5, 15, 25, 150, 4, 5, "L", 4500)}

# ---- 6. Deadly Arts p.143 rockets & missiles: one row per missile (the parser kept one row per type)
_MISSILES = [("Loral-Vaught Pit Viper", "AAM", "4 (90mm x 4m)", "40 km", 20, 7, 5, 12, 112000), ("Saab-Saaker AIM-11V", "AAM", "4 (130mm x 3.5m)", "10 km", 25, 8, 7, 15, 145500),
             ("MCT-GM Kiba", "ATG", "1 (90mm x 1m)", "10 km", 20, 0, 0, 6, 4200), ("Northrop-Lockheed Pilum", "ATM", "2 (130mm x 1m)", "5 km", 30, 3, 2, 7, 12500),
             ("Northrop-Lockheed Scorpio", "ATM", "3 (150mm x 2m)", "10 km", 30, 5, 3, 10, 45500), ("Krupp Bombard", "GRA", "5 (320mm x 3m)", "160 km", 40, 5, 3, 11, 47000),
             ("Krupp Onager", "RA", "3 (140mm x 3m)", "40 km", 30, 0, 0, 7, 9800), ("Krupp Trebuchet", "GRA", "3 (140mm x 3m)", "40 km", 30, 3, 2, 9, 27000),
             ("Ares Warhawk", "SAM", "3 (130mm x 3m)", "10 km", 25, 7, 5, 14, 82500), ("Northrop-Lockheed Vespae", "SAM", "2 (60mm x 1.5m)", "5 km", 20, 5, 3, 8, 11000)]
_WARHEADS = {"AAM": "APDS, FRAG, HEAT, HEX", "ATG": "CBU, CHEM, FAE, FRAG, HEX, HEX-P", "ATM": "APDS, FRAG, HEAT, HEX",
             "GRA": "CBU, CHEM, FAE, FRAG, HEX, HEX-P, ILL, SMOK", "RA": "CBU, CHEM, FAE, FRAG, HEX, HEX-P, ILL, SMOK", "SAM": "APDS, FRAG, HEAT, HEX"}

# ---- 7. Body Shop p.87 colonies & nanites: the "pre-built nanites" price columns were dropped
_PREBUILT = {"Neural Pattern Reinforcement": (5, "I", 7000), "Neurochemical Regulator": (5, "I", 4500), "Neuromuscular Amplifier": (4, "I", 1500),
             "Control Rig Booster": (3, "L", 1000), "Demolishers": (4, "I", 1500), "Gastrocutter": (3, "L", 600), "Implant Medic": (3, "", 1200),
             "Nanite Hunter": (4, "L", 700), "Tech Blast": (5, "I", 3000), "Tech Infestation": (5, "I", 3500), "Toughskin": (3, "", 1200),
             "Dynamic Features": (2, "L", 1200), "Dynamic Handprints": (4, "L", 1500), "Nanotattoos": (2, "", 300), "Anti-Rad": (2, "", 400),
             "Nano Health Suites": (2, "", 600), "Oxyrush": (2, "L", 300), "Savior System": (3, "", 700), "Augmented Neural Network": (4, "I", 4000),
             "Bio-Response Override": (5, "I", 3500), "Extracellular Reinforcement": (4, "I", 2500), "Limbic Neural Amplifier": (4, "I", 6500),
             "Neocortical Neural Amplifier": (3, "I", 5500)}

# ---- 8. items missing from the parsed lists
_V = "Hand {}, Accel {}, Spd Int {}, Top Spd {}, Body {}, Armor {}, Pilot {}, Sensor {}, Seats {}"
_ADD = [
    # Core
    _g("Monocle (1-4)", "Misc", "Vision", 0, 1, "", "Vision enhancement; Rating = Capacity", "Core (HK)", 1, 4, cost_r=120),
    _g("Single sensor", "Electronics", "Sensor", 0, 2, "", "Capacity [1]; Rating = sensor rating", "Core (HK)", 1, 8, cost_r=100),
    _g("Chisel/wrecking bar", "Tools", "B&E", 20, 1, "", "Breaking & entering tool", "Core (HK)"),
    _g("Explosive package (1-3)", "Misc", "Explosives", 0, 1, "I", "Conventional explosive; Rating 1-3", "Core (HK)", 1, 3, cost_r=10),
    _g("Explosive package (4-6)", "Misc", "Explosives", 0, 2, "I", "Conventional explosive; Rating 4-6", "Core (HK)", 4, 6, cost_r=50),
    _g("Explosive package (7-9)", "Misc", "Explosives", 0, 3, "I", "Conventional explosive; Rating 7-9", "Core (HK)", 7, 9, cost_r=100),
    _g("Explosive package (10-12)", "Misc", "Explosives", 0, 4, "I", "Conventional explosive; Rating 10-12", "Core (HK)", 10, 12, cost_r=250),
    _g("Explosive package (13-15)", "Misc", "Explosives", 0, 5, "I", "Conventional explosive; Rating 13-15", "Core (HK)", 13, 15, cost_r=500),
    _g("Explosive package (16-18)", "Misc", "Explosives", 0, 6, "I", "Conventional explosive; Rating 16-18", "Core (HK)", 16, 18, cost_r=1000),
    _g("Explosive package (19-20)", "Misc", "Explosives", 0, 7, "I", "Conventional explosive; Rating 19-20", "Core (HK)", 19, 20, cost_r=5000),
    _g("DragonThread Jacket", "Armor", "Armor", 3000, 4, "", "DR +3; highly moddable", "Core (HK)", cap=10, dr=3),
    _g("DragonThread Duster", "Armor", "Armor", 4000, 5, "", "DR +3; highly moddable", "Core (HK)", cap=12, dr=3),
    _g("Ballistic tent", "Misc", "Shelter", 1100, 2, "", "Self-inflating shelter, Armor 4, size Large", "Core (HK)"),
    _g("Ballistic tent (military grade)", "Misc", "Shelter", 4500, 4, "", "Self-inflating shelter, Armor 8, size Large", "Core (HK)"),
    _g("Cyberette (pack of 8)", "Drug", "Drug", 20, 2, "", "Herbal vape; a blended drug cyberette halves the drug's Power and duration", "Core (HK)"),
    _g("Telescoping ladder staff", "Melee", "Club", 750, 4, "", "DV 3S, Close 8, Near —, Medium —, Far —, Extreme —", "Core (HK)"),
    # Body Shop geneware (transgenics, p.104) and drugs (p.123)
    _g("Minor transgenic cosmetic infusion", "Geneware", "Transgenics", 35000, 4, "", "Cosmetic animal traits", "Body Shop"),
    _g("Moderate transgenic cosmetic infusion", "Geneware", "Transgenics", 55000, 5, "", "Cosmetic animal traits", "Body Shop", ess=0.2),
    _g("Animal olfaction", "Geneware", "Transgenics", 40000, 3, "", "Animal sense of smell", "Body Shop", ess=0.1),
    _g("Catlike reflexes", "Geneware", "Transgenics", 60000, 4, "", "", "Body Shop", ess=0.3),
    _g("Claws/talons", "Geneware", "Transgenics", 6500, 5, "", "Natural claws or talons", "Body Shop", ess=0.15),
    _g("Solus", "Geneware", "Transgenics", 90000, 5, "", "", "Body Shop", ess=0.6),
    _g("Manaproof IPA", "Drug", "Awakened drug", 280, 6, "", "Power 10", "Body Shop"),
    _g("Oneiro", "Drug", "Awakened drug", 1200, 3, "I", "Power 12", "Body Shop"),
    _g("Overdrive", "Drug", "Awakened drug", 800, 5, "I", "Power 9", "Body Shop"),
    _g("Laés", "Drug", "Awakened drug", 750, 6, "I", "Power 12", "Body Shop"),
    _g("Leäl", "Drug", "Awakened drug", 500, 5, "I", "Power 6", "Body Shop"),
    _g("Shade", "Drug", "Awakened drug", 1000, 3, "I", "Power 6", "Body Shop"),
    _g("The Exploding Boy", "Drug", "Resonant drug", 1800, 4, "I", "Power 8", "Body Shop"),
    # Double Clutch aircraft (p.89-90) and drone (p.117)
    _g("Lear-Cessna Platinum X", "Vehicle", "fixed wing", 2400000, 3, "", _V.format(4, 40, 60, 700, 8, 2, 3, 3, 12) + "; Amenities (luxury), life safety system (1), rigger interface", "Double Clutch"),
    _g("Ares TR-55 Cargo", "Vehicle", "vtol", 830000, 2, "", _V.format(5, 20, 30, 350, 14, 6, 2, 2, 2) + "; Increased CF", "Double Clutch"),
    _g("GMC Gryphon", "Vehicle", "vtol", 1800000, 4, "", _V.format(4, 50, 80, 800, 24, 20, 4, 4, "2/10") + "; ceramic plate armor, hardpoints, rigger interface", "Double Clutch"),
    _g("Hughes WK-6 Clydesdale", "Vehicle", "vtol", 1450000, 3, "", _V.format(2, 15, 30, 300, 18, 12, 3, 3, "4/20") + "; rigger interface, winch", "Double Clutch"),
    _g("Luftschiffbau Zeppelin 2079", "Vehicle", "ltav", 400000, 2, "", _V.format(5, 5, 30, 115, 30, 2, 2, 2, "2/50") + "; Increased CF", "Double Clutch"),
    _g("Devotee", "Vehicle", "gravdrive", 2300000000, 9, "", _V.format(3, 20, 100, 1000, 50, 10, 5, 5, 50) + "; amenities, hardpoints (4 huge), suncell", "Double Clutch"),
    _g("Malevolent", "Vehicle", "gravdrive", 7500000, 9, "", _V.format(2, 50, 250, 1000, 16, 16, 5, 3, "2/12") + "; ceramic plate armor, ejection seat, hardpoints", "Double Clutch"),
    _g("Revolution", "Vehicle", "gravdrive", 23000000, 9, "", _V.format(2, 120, 400, 2000, 20, 18, 5, 4, "2/8") + "; ceramic plate armor, hardpoints, milspec plate armor (2)", "Double Clutch"),
    _g("Mitsuhama Automatronics Bust-A-Move and Friends", "Drone", "small anthro drone", 2500, 2, "", _V.format("4/4", 2, 5, 6, 2, 0, 3, 2, 1) + "; anthroform cyberlimbs (Strength 1)", "Double Clutch"),
    # Hack & Slash p.128 AI codemod
    _g("PAN Emulator", "Software", "AI codemods", 0, 3, "", "AI codemod; Spark Loss Rating x 0.2", "Hack & Slash", 1, 3, cost_r=14000),
    # Deadly Arts p.142 vehicle railguns the parser dropped
    _g("Relampago", "Ranged", "Heavy weapon", 282000, 9, "I", "Dv 18P, Size 3, Mode SS (1), Attack Ratings —/—/10/12/12 (16km), Ammo 40(br) + Energy, LK3", "Deadly Arts"),
    _g("Mixcoatl", "Ranged", "Heavy weapon", 345000, 10, "I", "Dv 24P, Size 4, Mode SS (1), Attack Ratings —/—/8/14/12 (24km), Ammo 40(br) + Energy, LK4", "Deadly Arts"),
    # Deadly Arts p.176
    _g("PAG", "Armor", "Armor", 500, 3, "", "DR +0, Social 0", "Deadly Arts", cap=4),
]
# ---- 9. ammunition (missing entirely): Core p.262 base price per 10 rounds by weapon class x ammo-type multiplier,
#         Firing Squad p.39 handloaded / match-grade, Deadly Arts p.140 heavy ballistic and HEX assault cannon ammo
_AMMO_CLASS = [("Hold-out/Light Pistol/Machine Pistol", 1, "", 5), ("Heavy Pistol/SMG", 1, "", 10), ("Rifle", 2, "L", 20),
               ("Machine Gun", 2, "L", 15), ("Shotgun", 2, "L", 15), ("Assault Cannon", 4, "I", 50)]
_AMMO_TYPE = [("Regular", "", 1, 0, "", "Core (HK)"), ("APDS", "AR +2, DV –1", 3, 0, "", "Core (HK)"), ("Explosive", "DV +1", 2, 0, "", "Core (HK)"),
              ("Flechette", "AR +1, DV –1", 1.5, 0, "", "Core (HK)"), ("Gel", "Stun damage; Agility (2) or Body (4) test or Prone", 1.5, 0, "", "Core (HK)"),
              ("Stick-n-Shock", "AR +1, DV –1, Stun (electricity), Zapped", 2, 0, "", "Core (HK)"), ("Caseless", "Caseless version of regular ammo", 2, 0, "", "Core (HK)"),
              ("Handloaded", "AR +1/+1/+1/+1/+1", 1.5, 2, "L", "Firing Squad"), ("Match-Grade", "DV –1, AR +1/+2/+3/+3/+2", 4, 3, "L", "Firing Squad")]
_LEG = {"": 0, "L": 1, "I": 2}
def _ammo():
    out, pages = [], {}
    for cl, cav, clg, base in _AMMO_CLASS:
        for ty, eff, mult, tav, tlg, src in _AMMO_TYPE:
            n = f"Ammo: {cl}, {ty} (10 rounds)"
            lg = max(clg, tlg, key=lambda x: _LEG[x])
            note = f"{eff}; " if eff else ""
            out.append(_g(n, "Ammo", "Ammunition", round(base * mult, 2), max(cav, tav), lg,
                          f"{note}Qty = packs of 10 rounds; {base}¥ base x{mult}", src))
            pages[n] = 39 if src == "Firing Squad" else 262
    for n, av, lg, cost, note, pg, src in [("Ammo: Taser darts (10)", 1, "", 10, "", 262, "Core (HK)"),
                                          ("Ammo: Injection darts (10)", 2, "", 5, "Add the cost of the toxin or drug loaded", 262, "Core (HK)"),
                                          ("Ammo: DMSO rounds (10)", 1, "", 10, "Carries a contact drug/toxin as injection", 262, "Core (HK)")]:
        out.append(_g(n, "Ammo", "Ammunition", cost, av, lg, note or "Qty = packs of 10", src)); pages[n] = pg
    for sz, av, cost, hav, hcost, blast in [("AC", 2, 15, 4, 50, "6P(1m)/4P(3m)"), ("B25", 3, 130, 5, 450, "7P(1m)/4P(3m)"), ("B30", 4, 350, 6, 1200, "8P(1m)/5P(3m)/1P(4m)"),
                                            ("B40", 6, 800, 7, 2600, "9P(1m)/5P(3m)/1P(4m)"), ("B50", 7, 1250, 8, 4400, "10P(1m)/6P(3m)/1P(5m)")]:
        if sz != "AC":
            n = f"Ammo: {sz} ballistic, regular (10 rounds)"
            out.append(_g(n, "Ammo", "Ammunition", cost, av, "I", "Heavy/vehicle weapon ammo; Qty = packs of 10", "Deadly Arts")); pages[n] = 140
        n = f"Ammo: {sz} HEX (10 rounds)"
        out.append(_g(n, "Ammo", "Ammunition", hcost, hav, "I", f"Blast {blast}; Qty = packs of 10", "Deadly Arts")); pages[n] = 140
    return out, pages
_AMMO_ITEMS, _AMMO_PAGES = _ammo()
_AI_CODEMODS = {"Active Signal Filter": "0.1", "ECM Integration": "0.1", "Control Rig Integration": "0.8", "Smartlink Adapter": None}

PAGES = {
    "Defiance T-250 (short-barreled)": 255,          # Core p.255 (the description; the table on p.256 lists only the normal one)
    "Internal air tank": 287,          # Core p.287 (gear_pages.json had p.280, the hazmat suit's air tank)
    # cited pages that pointed at a contents page or an NPC stat block: page of the item's entry instead
    # Firing Squad: the AAS's entry is on p.49 and Mil-Spec Armor's (incl. the helmet) starts on p.47; p.55 is the summary table
    # Core p.275-276: the vision / audio enhancements for worn gear; the cybereye flare compensation is in the cyberware table (p.285)
    "Vision mod: Flare compensation": 275, "Vision mod: Image link": 275, "Vision mod: Ultrasound link": 275,
    "Audio mod: Audio enhancement": 276, "Audio mod: Select sound filter": 276, "Flare compensation": 285,
    "Securetech AAS": 49, "Mil-Spec Armor (Light)": 47, "Mil-Spec Armor (Medium)": 47, "Mil-Spec Helmet": 47,
    "Colt Manhunter": 254, "Grenade, high explosive": 263, "Grenade, stun": 263, "Grenade, fragmentation": 263, "Grenade, gas": 263,
    "Grenade, smoke/thermal": 263, "Flash-pak": 263, "Ruger 101": 256, "Containment manacles": 278,
    "Armed Aztechnology Nightrunner PACK": 66, "Armed Samuvani Criscraft Otter PACK": 66, "Armed Small Rotor Drone PACK": 67,
    "Armed Small Walker Drone PACK": 67, "Armed Small Wheeled Drone PACK": 67, "Stealthy Medium Wheeled Drone PACK": 67,
    "Loud Medium Wheeled Drone PACK": 68, "Light Anthro Drone PACK": 68, "Fire Support Roto-Drone PACK": 68,
    "Rocket Launcher Roto-Drone PACK": 68, "Grenade Barrage Roto-Drone PACK": 68, "Budget Heavy Combat Drone PACK": 69,
    "Ultimate Combat Drone PACK": 69, "Corrosive spit": 71,
    "Monocle (1-4)": 274, "Single sensor": 276, "Chisel/wrecking bar": 278, "DragonThread Jacket": 338, "DragonThread Duster": 338,
         "Ballistic tent": 338, "Ballistic tent (military grade)": 338, "Cyberette (pack of 8)": 338, "Telescoping ladder staff": 338,
         "Minor transgenic cosmetic infusion": 104, "Moderate transgenic cosmetic infusion": 104, "Animal olfaction": 104, "Catlike reflexes": 104,
         "Claws/talons": 104, "Solus": 104, "Manaproof IPA": 123, "Oneiro": 123, "Overdrive": 123, "Laés": 123, "Leäl": 123, "Shade": 123,
         "The Exploding Boy": 125, "Lear-Cessna Platinum X": 89, "Ares TR-55 Cargo": 89, "GMC Gryphon": 90, "Hughes WK-6 Clydesdale": 90,
         "Luftschiffbau Zeppelin 2079": 90, "Devotee": 90, "Malevolent": 90, "Revolution": 90, "Mitsuhama Automatronics Bust-A-Move and Friends": 117,
         "PAN Emulator": 128, "Relampago": 142, "Mixcoatl": 142, "Eastern Electronics Term": 52, "Xiao Homestation": 52, "Ergonomic Optimization": 32, "PAG": 176, "Guided option (Class 0 rocket)": 143, "M-TOC Mark I": 90, "M-TOC Mark II": 90, "M-TOC Mark III": 90,
         **{f"Railgun ammo LK{i} (each)": 142 for i in range(1, 5)}, **{f"Explosive package ({r})": 305 for r in ("1-3", "4-6", "7-9", "10-12", "13-15", "16-18", "19-20")},
         **{f"{n} (pre-built)": 87 for n in _PREBUILT}, **{f"Missile: {m[0]} ({m[1]})": 143 for m in _MISSILES}, **_ARMOR_PAGE}
PAGES.update(_AMMO_PAGES)
# book audit (Dec 2026): pages that pointed elsewhere (another item's table, the summary tables, the contents page)
PAGES.update({"Rocket, anti-vehicle": 264, "Rocket, fragmentation": 264, "Rocket, high explosive": 264,     # Core
              "Grapple gun implant": 288, "Cyberlimb: Arm (obvious)": 288, "Cyberlimb: Arm (synthetic)": 288,
              "Cyberlimb attribute increase (Agility)": 289, "Cyberlimb attribute increase (Strength)": 289, "Cyberlimb armor": 289,
              "Cyberarm: Secret Handshake PACK": 63,                                                           # Companion
              "Bayonet (retractable)": 70, "Ash Arms Monofilament Combat Chainsaw": 14, "Iron Bear Axe": 39,  # Firing Squad
              "Gunstock Warclub": 16, "Horizon-Flynn Defense-Com Hold-out Pistol": 33, "Horizon-Flynn Defense-Com Taser/Stun Gun": 33,
              "Horizon-Flynn Defense-Com Garrote": 33, "Directional mine": 38, "Noise": 38,
              "Paint Grenade (standard)": 35, "Paint Grenade (large)": 35, "Paint Grenade (mini)": 35,
              "Behemoth MMG": 42, "Juggernaut HMG": 42, "Rhino LMG": 42,
              "Ares Thunderstruck Gauss Rifle": 61})                                                         # Deadly Arts

def _clean_mod_stats(s):
    """Vehicle-mod stat lines that only repeat the price or hold cut-off text."""
    s2 = re.sub(r'\+?[\d,]+¥(\s*x Rating|/[\d,]+¥)?', '', s).strip(' ,;')
    if re.search(r'\(\s|\sx\s*\)|\(\s*\)', s2): return s          # a price inside a sentence ("cost Body x 250¥"): keep it
    if re.search(r'x [\d,]+¥|[\d,]+¥ x|¥ (drone|car)|¥ per', s): return s   # a hand-written price rule ("cost 1,500¥ x Armor")
    return "" if len(s2) < 6 or re.search(r'\b(MOD SL|are Acceleration|out any additi|motorcycle tire)\b|\($', s2) else s2

def apply(GEAR, pages):
    out = []
    for g in GEAR:
        if _critter(g, pages) or (g[20], g[0]) in _JUNK:
            continue
        if (g[20], g[0]) in _RENAME:
            g = (_RENAME[(g[20], g[0])],) + g[1:]
        if g[20] == "Double Clutch" and g[0] == "Ares-DocWagon" and g[1] == "Vehicle":   # listed among the drones (medium walker drone)
            g = g[:1] + ("Drone", "medium walker drone") + g[3:]
        if g[2].strip() in _SUBFIX:
            g = g[:2] + (_SUBFIX[g[2].strip()],) + g[3:]
        if g[20] == "Hack & Slash" and g[0] in _DATATERM:
            dr_, df_, sl_ = _DATATERM[g[0]]
            g = g[:19] + (f"Dataterm: Device Rating {dr_}, D/F {df_}, {sl_} active program slot{'s' if sl_ > 1 else ''}",) + g[20:]
        if g[20] == "Deadly Arts" and g[0] in ("Fire Blossom MB", "Firestorm"):     # the p.142 laser table's cost column also holds the railgun table's costs
            g = g[:8] + ({"Fire Blossom MB": 97000, "Firestorm": 172500}[g[0]],) + g[9:]
        if g[20] == "Body Shop" and g[0] == "The q Corrosive Spit timeters Rating x 0.1":   # Body Shop p.71-72: Rating 1-3, ESS Rating x 0.1, Avail 5, Rating x 5,000
            g = ("Corrosive spit", "Bioware", g[2], 1, 3, 5, 0, "", 0, 5000, 0, 0.1) + g[12:]
        if g[20] == "Firing Squad" and g[0] == "Steel Claw Combat Broadsword":   # p.40: 500¥ (the parse had the Iron Fang knife's row)
            g = g[:8] + (500,) + g[9:19] + ("Blade, DV 4P, Attack Rating 10/—/—/—/—; uses the wild die",) + g[20:]
        if g[20] == "No Future" and g[0] == "Pitchfork":
            g = g[:19] + ("DV 3P, Close 10, Near 4, Medium —, Far —, Extreme —",) + g[20:]
        if g[0] == "Internal air tank" and g[1] == "Cyberware":   # Core p.288 table: Rating 1-4 (the data had 1-6)
            g = g[:4] + (4,) + g[5:]
        if g[0] == "Heavy weapon mount" and g[1] == "Vehicle Mod":   # Core p.295 table 5(I) (p.200's text says 6I; Double Clutch's Large Weapon Mount is 5(I))
            g = g[:5] + (5,) + g[6:]
        if g[0] == "Ergonomic Optimization":
            g = g[:1] + ("Weapon Accessory", "Weapon Accessory") + g[3:5] + (3,) + g[6:]
        if g[0].startswith("IC specialization: ") and re.match(r"^\+\d$", g[19]):
            g = g[:19] + (f"Avail {g[19]} to the IC",) + g[20:]
        if g[0] in _STATS:
            g = g[:19] + (_STATS[g[0]],) + g[20:]
        elif g[1] in _ECHO_CATS and g[19] and _ECHO.match(g[19]):
            g = g[:19] + ("",) + g[20:]
        if re.search(r"[a-z]- [a-z]", g[19]):          # words split by the book's line hyphenation ("compen- sation")
            g = g[:19] + (re.sub(r"([a-z])- ([a-z])", r"\1\2", g[19]),) + g[20:]
        if g[1] == "Drug" and g[20] == "Body Shop":    # Power, then scraps of the text or the Avail column: keep the Power
            m_ = re.match(r"(?:Power )?(Rating \+ \d+|\d+)\b", g[19])
            if m_ and not re.fullmatch(r"Power (Rating \+ )?\d+", g[19]):
                g = g[:19] + ("Power " + m_.group(1),) + g[20:]
        if g[1] in ("Armor", "Armor Accessory") and g[0] in _ARMOR and g[20] in _ARMOR_SRC:
            dr, so, cap, av, lg, cost, note = _ARMOR[g[0]]
            g = g[:5] + (av, 0, lg, cost, 0) + g[10:12] + (cap, dr) + g[14:19] + (f"DR +{dr}, Social {so}{note}",) + g[20:]
        if g[1] == "Vehicle Mod" and g[0].endswith("(propulsion)") and g[0][:-13] in _PROP:
            oo, ac, si, ts, slots, av, lg, per = _PROP[g[0][:-13]]
            g = g[:3] + (1, 40, av, 0, lg, 0, per) + g[10:19] + (f"Rating = vehicle Body (cost Body x {per:,}¥); On/Off {oo}, Accel {ac}, Spd Int {si}, Top Spd {ts}, {slots} mod slots",) + g[20:]
        elif g[1] == "Vehicle Mod" and "¥" in g[19]:
            g = g[:19] + (_clean_mod_stats(g[19]),) + g[20:]
        if g[1] == "Nanotech" and g[0] in _PREBUILT:
            g = g[:19] + ("Colony template (the pre-built version is listed separately)",) + g[20:]
        if g[0] in _AI_CODEMODS and g[20] == "Hack & Slash":
            sl = _AI_CODEMODS[g[0]]
            g = g[:1] + ("Software", "AI codemods") + g[3:19] + ("AI codemod" + (f"; Spark Loss Rating x {sl}" if sl else "; Spark Loss 0.2"),) + g[20:]
        if g[20] == "Deadly Arts" and g[0].startswith("Missile, "):
            continue                                   # replaced by the named missiles below
        out.append(g)
    for n_, (av, lg, cost) in _PREBUILT.items():
        base = next((g for g in out if g[0] == n_ and g[1] == "Nanotech"), None)
        if base:
            out.append((f"{n_} (pre-built)",) + base[1:5] + (av, 0, lg, cost, 0) + base[10:19] + ("Pre-built nanites (cheaper, fixed colony)",) + base[20:])
    for nm, ty, cls, rng, cap, pil, sen, av, cost in _MISSILES:
        out.append(_g(f"Missile: {nm} ({ty})", "Ranged", "Rockets and missiles", cost, av, "I",
                      f"DV by warhead ({_WARHEADS[ty]}); Class {cls}, Range {rng}, Capacity {cap}, Pilot {pil}, Sensor {sen}", "Deadly Arts"))
    have = {g[0].lower() for g in out}
    out += [a for a in _ADD + _AMMO_ITEMS if a[0].lower() not in have]
    return out
