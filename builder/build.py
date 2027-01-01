import sys, os, re
sys.path.insert(0, os.path.dirname(__file__))
from data import *
from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill, Alignment, Border, Side
from openpyxl.worksheet.datavalidation import DataValidation
from openpyxl.formatting.rule import FormulaRule, CellIsRule
from openpyxl.comments import Comment
from openpyxl.utils import get_column_letter as CL

OUT = sys.argv[1]
EXAMPLE = len(sys.argv) > 2 and sys.argv[2] == "example"
SPELLS = load_spells(os.path.join(os.path.dirname(__file__), "spells.jsonl"))
from rituals import RITUALS          # rituals, learned like spells (Core p.143)
import data_supp as DS
# Qualities: parsed from every book (Core first); curated Core max levels/notes kept
_cur = {q[0]: q for q in QUALITIES}
_ren = {"(Elemental) Resistance": "Elemental Resistance", "Allergy (Substance, Severity)": "Allergy"}
QUALITIES = []
for q in DS.load_qualities():
    n = _ren.get(q[0], q[0])
    if n in _cur:
        c = _cur[n]
        QUALITIES.append((n, q[1], q[2], c[3], c[4] or q[4], q[5], q[6], q[7]))
    else:
        QUALITIES.append((n, q[1], q[2], q[3], q[4], q[5], q[6], q[7]))
# qualities for the game master's optional rules (gm_rules.py): flagged unless the rule is on
from gm_rules import GROUP_MEMBERSHIP as _GMQ, SIN_QUALITIES as _SINQ
QUALITIES.append((_GMQ, "Positive", 8, 4, "", "Table rule", "—",
                  "Optional rule (Group Membership): you belong to a group, +2 Reputation with it; each initiation or submersion grade "
                  "costs 2 Karma less per level; you keep the group's strictures (maybe monthly dues). Not doubled when bought in play."))
for n_, e_ in zip(_SINQ, ["As the SINner quality (Core p.78).",
                          "As SINner; the shadows treat your Reputation as 10 lower, but you get bonus Edge acquiring gear.",
                          "As SINner; law enforcement and the law-abiding treat your Reputation as 10 lower (Heat checks too); "
                          "taken at creation, 3 more contact points."]):
    QUALITIES.append((n_, "Negative", 8, 1, "", "Companion", 155, "Optional rule (alternate SIN qualities). " + e_ +
                      " Any SINner quality: +1 on Heat checks. Buying it off costs 3 x its Karma (Criminal 4 x)."))
QUALITIES.sort(key=lambda q: (q[1] != "Positive", q[0].lower()))
SPELLS = [s_ + ("Core (HK)",) for s_ in SPELLS] + [x for x in DS.load_spells_supp() if x[0] not in {y[0] for y in SPELLS}]
# rituals (user's request, Dec 2026): learned like spells, same Karma cost (Core p.143), counted with the spells; Drain column = threshold
SPELLS += [(r_[0], "Ritual", f"{r_[1]} (p.{r_[4]})", "", "", "", f"Threshold {r_[2]}", "", r_[3]) for r_ in RITUALS]
assert len({s_[0] for s_ in SPELLS}) == len(SPELLS), "a ritual has a spell's name"
ADEPT_POWERS = [p + ("Core (HK)",) for p in ADEPT_POWERS] + DS.load_powers_supp()
# printed page of each adept power's entry in its book (user's request, Dec 2026: checked against the PDFs; the powers had none,
# so the public copy couldn't find their text in the user's PDF): Core p.156-158, Street Wyrd p.77-84, Deadly Arts p.170-172,
# Smooth Operations p.111-112, Deus ex Arcana p.168
POWER_PAGE = {
    "Adrenaline Boost": 156,
    "Astral Perception": 156,
    "Attribute Boost (Attribute)": 156,
    "Combat Sense": 156,
    "Critical Strike": 156,
    "Danger Sense": 156,
    "Direction Sense": 156,
    "Enhanced Accuracy": 157,
    "Enhanced Perception": 157,
    "Improved Ability (Combat skill)": 157,
    "Improved Ability (Other skill)": 157,
    "Improved Physical Attribute": 157,
    "Improved Reflexes": 157,
    "Improved Sense": 157,
    "Killing Hands": 157,
    "Kinesics": 157,
    "Mystic Armor": 157,
    "Pain Resistance": 157,
    "Rapid Healing": 158,
    "Spell Resistance": 158,
    "Traceless Walk": 158,
    "Vocal Control": 158,
    "Wall Running": 158,
    "Aid Sorcery": 77,
    "Air Dance": 77,
    "Animal Empathy": 77,
    "Attribute Boost: Mental": 77,
    "Berserk": 77,
    "Blind Fighting": 78,
    "Cloak": 78,
    "Commanding Voice": 78,
    "Cool Resolve": 78,
    "Cosmetic Control": 78,
    "Countermagic": 79,
    "Dash": 79,
    "Distance Grasp": 79,
    "Distance Strike": 79,
    "Elemental Missile (Element) (Weapon)": 79,
    "Elemental Strike (Element)": 80,
    "Elemental Weapon (Element)": 80,
    "Empathic Healing": 80,
    "Empathic Sense": 80,
    "Enthralling Performance": 80,
    "Improved Mental Attribute": 81,
    "Iron Will": 81,
    "Kinesics Mastery": 81,
    "Linguistics": 81,
    "Living Focus": 81,
    "Maneuver": 82,
    "Missile Mastery": 82,
    "Missile Parry": 82,
    "Momentum": 82,
    "Nerve Strike": 82,
    "Nimble Fingers": 82,
    "Pain Relief": 83,
    "Penetrating Strike": 83,
    "Power Throw": 83,
    "Quick Draw": 83,
    "Quick Strike": 83,
    "Side Step": 83,
    "Spell Shroud": 83,
    "Sustenance": 83,
    "Three-Dimensional Memory": 84,
    "Counterstrike": 79,
    "Freefall": 81,
    "Great Leap": 81,
    "Bloodhound": 170,
    "Command Presence": 170,
    "Fortitude": 170,
    "Hip Shooter": 170,
    "Knife Fighter": 170,
    "Long Gunner": 171,
    "Motion Sense": 171,
    "Multi-Targeting": 171,
    "Multitasking": 171,
    "Nail Driver": 171,
    "Radar Sense (Astral)": 172,
    "Radar Sense (Mundane)": 172,
    "Starlight Sight": 172,
    "Stillness": 172,
    "Authoritative Tone": 111,
    "Calming Voice": 111,
    "Charismatic Endurance": 111,
    "Facial Sculpt": 111,
    "Lie Detector": 111,
    "Pheromone Control": 111,
    "Sharp Tongue": 111,
    "Ventriloquism": 112,
    "Plague Cloud": 168,
    "Toxic Strike": 168,
}
assert set(POWER_PAGE) == {p[0] for p in ADEPT_POWERS}, set(POWER_PAGE) ^ {p[0] for p in ADEPT_POWERS}
ADEPT_POWERS = [p + (POWER_PAGE[p[0]],) for p in ADEPT_POWERS]
# Attribute Boost (Attribute): ranks up to 6 (Core p.156; the Mental version states no maximum)
ADEPT_POWERS = [(p[0], p[1], 6) + tuple(p[3:]) if p[0] == "Attribute Boost (Attribute)" else p for p in ADEPT_POWERS]
# levels of an adept power on the Magic tab (a row without a level counts 1: PP total / PP per level)
PWL = lambda n_: f'SUMPRODUCT((Magic!$A$45:$A$59="{n_}")*IFERROR(Magic!$E$45:$E$59/Magic!$D$45:$D$59,0))'

COMPLEX_FORMS = [c + ("Core (HK)",) for c in COMPLEX_FORMS] + DS.load_forms_supp()
GEAR = [(g_[0], g_[2] if g_[1] == "Cyberware" and g_[2] in ("Cyberlimb", "Implant Weapon") else g_[1]) + g_[2:] + ("Core (HK)",) for g_ in GEAR]
GEAR += DS.load_gear_supp([g_[0] for g_ in GEAR])
# software filed as Electronics by the parsers -> its own category; tidy a clipped name
GEAR = [((re.sub(r'^SH (?=Synthetic)', '', g_[0]),) + ('Software',) + g_[2:]) if DS.is_software(re.sub(r'^SH (?=Synthetic)', '', g_[0]), g_[2]) else g_
        for g_ in GEAR]
LIFESTYLES = DS.LIFESTYLES_ALL
import ranged_types as RT
import melee_types as MT_
import weapon_stats as WS
import incompat as INC_
from cap_parts import CAP_KIND, HOST_ACCEPTS, CAP_KIND_LABEL
LIMB_INC = {a_: f"Cyberlimb attribute increase ({a_})" for a_ in ("Strength", "Agility")}          # Core p.289          # which ware fits which Capacity host (Body Shop p.46)
from qty_one import QTY_ONE      # gear whose quantity is always 1 (user's choice, Dec 2026)
from metamagics import METAMAGICS, METAMAGIC_WHO_MSG, METAMAGIC_NEEDS          # metamagics learned at initiation (user's request, Dec 2026)
from mentors import MENTORS, MENTOR_KNOW, MENTOR_SIDES          # mentor spirits (user's request, Dec 2026)
import lifepath as LP_          # Life Path creation (Sixth World Companion p.31-48; app only, user's request Dec 2026)
assert all(l in LANGUAGE_SUGGESTIONS for _, l in LP_.NATIONALITIES), "a Life Path nationality's language isn't a language suggestion"
_lp_ok = set(ATTRS) | {"Edge", "Magic", "Resonance", "NUYEN", "*skill", "*attribute", "*physical", "*mental", "*drain"} | {s_[0] for s_ in SKILLS}
for m_ in LP_.LIFE_MODULES:
    for c_ in m_["choose"]:
        for o_ in c_[2]: assert o_ in _lp_ok, (m_["name"], o_)
    for t_ in m_["ctypes"]: assert t_ in LP_.CONTACT_TYPES + ["Any"], (m_["name"], t_)
assert all(s_ in {x[0] for x in SKILLS} for s_ in LP_.GROWING_SKILLS)
assert len({m_["name"] for m_ in LP_.LIFE_MODULES}) == len(LP_.LIFE_MODULES)
# Gear that adds to Defense Rating on top of body armor: one of each group worn / in use at a time (user's request, Dec 2026; armor
# doesn't stack unless noted, Core p.266). Helmets and the Ballistic Mask are one group: the mask's Cumulative quality excludes helmets
# (Firing Squad p.47). The two cumulative armors may be worn together (each is cumulative with other worn armor, p.49-50), one of each.
# Dermal plating and orthoskin are implants (always "worn"), already incompatible with each other (Core p.287, 293).
# Shields: Defense Rating never benefits from more than two at once, hand-held or wrist shields (Body Shop p.49): the best two count,
# any more aren't counted (no error: it's a cap, not a ban); the group only counts them (max 99 = never flagged).
_DR_HEAD = "Only one helmet or ballistic mask can be worn (they don't stack)"
_DR_SHIELD = ""
DR_GROUP = {
    "Helmet": ("head", _DR_HEAD), "Full body armor helmet": ("head", _DR_HEAD), "Mil-Spec Helmet": ("head", _DR_HEAD), "Ballistic Mask": ("head", _DR_HEAD),
    "Ballistic shield": ("shield", _DR_SHIELD, 99), "Riot shield": ("shield", _DR_SHIELD, 99), "Wrist shield": ("shield", _DR_SHIELD, 99),
    "Securetech AAS": ("aas", "Only one Securetech AAS can be worn"),
    "SecureTech Invisi-Shield Armor": ("invisi", "Only one SecureTech Invisi-Shield can be worn"),
    "Dermal plating": ("dermal", "Only one dermal plating or orthoskin"), "Orthoskin": ("dermal", "Only one dermal plating or orthoskin"),
    # bone lacing: only one installed at a time (Core p.287); an implant, always counted
    **{n_: ("lacing", "Only one bone lacing (Core p.287)") for n_ in ("Bone lacing (plastic)", "Bone lacing (aluminum)", "Bone lacing (titanium)")},
}
DR_GROUP = {k_: (v_ + (1,))[:3] for k_, v_ in DR_GROUP.items()}          # (group, message, how many may count)
WRIST_SHIELD = "Wrist shield"          # Body Shop p.49: +4 Defense Rating while deployed; one per arm
SOAK_LACING = [("Bone lacing (plastic)", 1), ("Bone lacing (aluminum)", 2), ("Bone lacing (titanium)", 2)]          # extra Body vs physical damage, Core p.287
SOAK_DENSITY = "Bone density augmentation"                 # +Rating Body vs physical damage, Core p.292
# Game master's rulings (gm_rules.py; user's request, Dec 2026): Gear - Summary section from row GM0: row GM0+1 turns every optional
# rule on, GM0+2 the shield count, then each section's title row and one Yes / No row per rule (column C), explanation in F:R
from gm_rules import (GM_RULES, GM_KEYS, GROUP_MEMBERSHIP, SIN_QUALITIES, SIN_BUYOFF, SIN_CRIMINAL_CONTACTS, ACCLIM_CYBORG,
                      SUPRATHYROID, LOYALTY0_KARMA)
GM0 = 19
GM_ALL = f"'Gear - Summary'!$C${GM0 + 1}"
# book rules first, then house rules (gm_rules.gm_origin), each under a title row, grouped by section in list order
from gm_rules import gm_origin, GM_ORIGINS
GM_ROW, GM_SEC_ROW, GM_ORIGIN_ROW = {}, {}, {}
_r = GM0 + 3
for o_, _t in GM_ORIGINS:
    GM_ORIGIN_ROW[o_] = _r; _r += 1
    for k_, sec_, _ti, src_, *_x in GM_RULES:
        if gm_origin(src_) != o_:
            continue
        if (o_, sec_) not in GM_SEC_ROW:
            GM_SEC_ROW[(o_, sec_)] = _r; _r += 1
        GM_ROW[k_] = _r; _r += 1
GM_NEEDS_MSG = "Optional rule: turn it on in the game master's rulings"
GM_BANNED_MSG = "Banned (game master's rulings)"
ALT_MA_MSG = "Alternate mystic adepts can't learn Conjuring or Enchanting"
GM_KEY_ORIGIN = {k_: gm_origin(src_) for k_, _s, _t, src_, *_x in GM_RULES}
def GM_ON(k_):
    """Formula: TRUE when the game master's optional rule k_ is on (its own cell, its block's all-on cell, or every rule turned on)."""
    return (f"OR({GM_ALL}=\"Yes\",'Gear - Summary'!$C${GM_ORIGIN_ROW[GM_KEY_ORIGIN[k_]]}=\"Yes\","
            f"'Gear - Summary'!$C${GM_ROW[k_]}=\"Yes\")")
WRIST_MAX = 2                          # at most two wrist shields (the user's game master's ruling, Dec 2026)
SHIELD_MAX = f"IF(ISNUMBER('Gear - Summary'!$C${GM0 + 2}),'Gear - Summary'!$C${GM0 + 2},3)"          # shields counting toward DR (Gear - Summary, blank = 3)
# Qualities only for magic users / technomancers (user's request, Dec 2026; from the quality texts): flagged on a character who can't
# use them, removed when the character becomes Mundane. "magician": spellcasting / summoning (Full, Aspected, Mystic Adept);
# "awakened": any magic type; "emerged": technomancers; "either": Awakened or Emerged. (guess) = the text doesn't say so, but the
# quality does nothing without it.
# qualities that are taken for something (user's request, Dec 2026: the app greys out the Detail box of every other quality): name ->
# what goes in Detail (the box's placeholder), hand-checked from the quality texts; a quality not here has no detail
QUAL_DETAIL = {
    "Natural Venom": "vector(s), speed, power, Stun or Physical",          # Companion p.119
    # positive
    "Affinity for Transit (Source)": "form of mass transit", "An Extension of Yourself": "the weapon", "Aptitude (Skill)": "skill",
    "Arcane Resilience Training (Attribute)": "Logic, Intuition or Charisma", "Attribute Mastery": "attribute",
    "Broadened Auditory Spectrum": "ultrasonic or infrasonic", "Climate Adaptation": "hot or cold", "Close-Minded Summoner": "spirit types given up",
    "Contact Network": "the three contacts", "Corporate Bushido": "the code", "Critter Bond: Initial Bond": "the critter",
    "Critter Bond: Greater Bond": "the critter", "Data Haven Membership": "the data haven", "Distinctive Style": "the look",
    "Elemental Resistance": "element", "Exceptional (Attribute)": "attribute", "Familiar (Awakened Only)": "the animal",
    "Focused Ambition": "the goal", "Grease Monkey (Engineering Spec.)": "Engineering specialization", "Group Membership": "the group",
    "Hacker Combo": "two Matrix actions", "Home Ground": "neighborhood or host", "Honorbound": "the code",
    "I'm Into It": "transgenic alteration type", "In a Previous Life, I Was a Unicorn": "the animal", "Inherent Program": "cyberprogram",
    "Long Con Pool": "the mark", "Matrix Attribute Advancement": "Matrix attribute", "Mentor Spirit": "the mentor spirit",
    "Metagenic (Attribute) Improvement": "attribute", "Signature Maneuver": "the maneuver", "Signature Maneuver Upgrade": "which maneuver",
    "Social Style": "Edge actions", "Spirit/Sprite Affinity": "spirit or sprite type", "Survival of the Fittest": "the geography",
    "Vehicle Empathy (Pilot Specialization)": "Piloting specialization",
    # negative
    "Achilles’ Heel": "the source", "Addiction (Substance)": "substance", "Allergy": "allergen and severity", "Bad Memories": "the subject",
    "Binary Mentality": "Electronics or Cracking", "Carrier (Type)": "the strain", "Compulsion (Behavior, 1 to 6)": "the behavior",
    "Defective Attribute": "Data Processing or Firewall", "Dependents": "who", "Flashbacks": "the event", "Fragmentation": "the effect",
    "Impaired (Attribute)": "attribute", "Impaired": "attribute", "In Debt": "to whom", "Incompetent (Skill)": "skill", "Mode Lock": "AR, cold or hot sim",
    "Obsession: Consumed": "the goal", "Pachy (Rhino, Elephant, Hippo)": "rhino, elephant or hippo", "Persnickety Renter": "the device type",
    "Phobia (Object)": "the object", "Prejudiced (Group)": "the group", "Program Dependency": "cyberprogram", "Social Stress": "the stressor",
    "Specialist": "skill", "Spirit/Sprite Bane": "spirit or sprite type", "Toxin Susceptibility": "the toxin",
}
QUAL_NEEDS = {
    "Arcane Resilience Training (Attribute)": "magician",   # Street Wyrd p.113: magicians' drain
    "Bad Qi": "magician",                                   # Core p.329: magic users sustaining spells (guess)
    "Close-Minded Summoner": "magician",                    # Street Wyrd p.23: summoning (guess)
    "Possession Tradition": "magician",                     # Street Wyrd p.114: only those who qualify for Conjuring
    "Pusillanimous Summoner": "magician",                   # Street Wyrd p.114: only those who qualify for Conjuring
    "Rote Alchemist": "magician",                           # Companion p.135: alchemy (Enchanting)
    "Scholastic Mage": "magician",                          # Street Wyrd p.114: mages
    "Shamanic Mask": "magician",                            # Street Wyrd p.114: mages
    "Shinto Summoner": "magician",                          # Power Plays p.146: must be able to summon spirits
    "Spell Components": "magician",                         # Companion p.135: casting spells
    "Familiar (Awakened Only)": "awakened",                 # Deus ex Arcana p.129
    "Mentor Spirit": "awakened",                            # Core p.73: channels your magic
    "Properly Aligned": "awakened",                         # Core p.329: channelling magic (guess)
    "Natural Hacker": "emerged",                            # Hack & Slash p.83: uses Resonance
    "Paragon": "emerged",                                   # Hack & Slash p.129: the technomancers' mentor
    "Resonance Burn": "emerged",                            # Hack & Slash p.86: Emerged-only
    "Focused Concentration": "either",                      # Core p.71: sustaining spells or complex forms
    "Spirit/Sprite Affinity": "either",                     # Core p.73: Conjuring or Tasking
}
QUAL_NEEDS_MSG = {"magician": "Magicians only (spellcasting / summoning)", "awakened": "Awakened only (needs Magic)",
                  "emerged": "Technomancers only (needs Resonance)", "either": "Needs Magic or Resonance"}
from mounts import MOUNTS        # weapon accessory mounts (Core p.260-262, Deadly Arts p.64)
from vmods import (VMOD_SLOTS, VMOD_HARDPOINTS, VEHICLES_ONLY, EXTRA_HARDPOINTS, NO_EXTRA_HARDPOINTS, SMALL_HARDPOINT_ONLY, BODY_RATED,
                   RATING_MAX_HALF_BODY, RATING_MAX_2X_BODY, VMOD_EXCLUSIVE, STAT_MAX_9, DRONE_AREAS_ALLOWED, HOST_PRICED,
                   LOW_PRICE_AREAS, COST_PER_RATING_BODY, CF_SEAT_FACTOR, CF_SEAT_FACTOR_AREAS, CF_EXTRA_AREAS, CF_ADD, CF_USE,
                   ALLOWED_AREAS, NEEDS_ON_DRONE, COST_PER_BODY, COST_PER_ARMOR, HOST_SLOTS, NO_SLOTS_AREAS, PILOT_MIN_2X)    # vehicle mod slots / hardpoints (Double Clutch p.120-142, Core p.295)


def az_key(x):
    """Dropdown A-Z: ignore case, numbers by value ("Street (2 LP)" before "Street (10 LP)")."""
    return [(0, int(t), "") if t.isdigit() else (1, 0, t) for t in re.split(r"(\d+)", str(x).lower()) if t]
import audit_fix as AUDIT
# ammunition sections by weapon class (Core p.262 classes; Deadly Arts heavy ammo; darts and DMSO)
AMMO_TYPES = ["Ammo: Light Pistols", "Ammo: Heavy Pistols & SMGs", "Ammo: Rifles", "Ammo: Shotguns", "Ammo: Machine Guns",
              "Ammo: Assault Cannons", "Ammo: Heavy & Vehicle Weapons", "Ammo: Darts & Special"]
AMMO_BEFORE = {"Tasers": ["Ammo: Darts & Special"], "Hold-out Pistols": ["Ammo: Light Pistols"], "Heavy Pistols": ["Ammo: Heavy Pistols & SMGs"],
               "Rifles": ["Ammo: Rifles"], "Shotguns": ["Ammo: Shotguns"], "Machine Guns": ["Ammo: Machine Guns"],
               "Heavy & Vehicle Weapons": ["Ammo: Assault Cannons", "Ammo: Heavy & Vehicle Weapons"]}   # ammo section(s) placed just before this ranged section
def ammo_type(name):
    for k, t_ in (("Hold-out/Light Pistol", "Ammo: Light Pistols"), ("Heavy Pistol/SMG", "Ammo: Heavy Pistols & SMGs"), ("Rifle,", "Ammo: Rifles"),
                  ("Shotgun", "Ammo: Shotguns"), ("Machine Gun", "Ammo: Machine Guns"), ("Assault Cannon", "Ammo: Assault Cannons"),
                  ("AC HEX", "Ammo: Assault Cannons"), (" ballistic", "Ammo: Heavy & Vehicle Weapons"), (" HEX", "Ammo: Heavy & Vehicle Weapons")):
        if k in name: return t_
    return "Ammo: Darts & Special"
# Gear areas: each gets its own block of rows and its own dropdown on the Gear tab
AREAS = [("Cyberware", ["Cyberware"], 25),
         ("Cyber Eyeware", ["Cyberware"], 25),       # cyberware split by where it goes (Core p.285-286, Body Shop p.36-37)
         ("Cyber Earware", ["Cyberware"], 25),
         ("Cyberlimbs", ["Cyberlimb", "Implant Weapon"], 25),
         ("Bioware", ["Bioware"], 25),
         ("Geneware", ["Geneware"], 25),
         ("Nanotech", ["Nanotech"], 25),
         ("Armor", ["Armor"], 25),
         ("Armor Accessories", ["Armor Accessory"], 25),
         *[(t, ["Melee"], 7) for t in MT_.TYPES],      # melee weapons: one section per sub-type (melee_types.py)
         *[x_ for t in RT.TYPES for x_ in [(a_, ["Ammo"], 7) for a_ in AMMO_BEFORE.get(t, [])] + [(t, ["Ranged"], 10)]],   # ranged weapons: one section per sub-type (ranged_types.py), each class's ammo just before it
         ("Weapon Accessories", ["Weapon Accessory"], 25),
         ("Commlinks", ["Commlink"], 25),
         ("Cyberdecks", ["Cyberdeck"], 25),
         ("Electronics", ["Electronics"], 25),
         ("Software", ["Software"], 25),
         ("ID", ["ID"], 25),
         ("Tools", ["Tools"], 25),
         ("Misc", ["Misc"], 25),
         ("Drugs", ["Drug", "Toxin"], 25),
         ("Magical", ["Magical"], 25),
         ("Bikes", ["Vehicle"], 25),
         ("Cars", ["Vehicle"], 25),
         ("Trucks & Vans", ["Vehicle"], 25),
         ("Military & Security Vehicles", ["Vehicle"], 25),
         ("Boats & Submarines", ["Vehicle"], 25),
         ("Fixed-wing Aircraft", ["Vehicle"], 25),
         ("Rotorcraft & VTOL", ["Vehicle"], 25),
         ("Airships (LTAV)", ["Vehicle"], 25),
         ("Gravdrive & Spacecraft", ["Vehicle"], 25),
         ("Microdrones", ["Drone"], 25),
         ("Minidrones", ["Drone"], 25),
         ("Small Drones", ["Drone"], 25),
         ("Medium Drones", ["Drone"], 25),
         ("Large Drones", ["Drone"], 25),
         ("Designed Vehicles & Drones", [], 10),          # designed from scratch in the app's vehicle builder (Double Clutch p.147-157)
         ("Vehicle & Drone Mods", ["Vehicle Mod"], 25)]
MISC_AREA = [a[0] for a in AREAS].index("Misc")   # unknown categories land here

CAT2AREA = {}
for i, (_, cats, _) in enumerate(AREAS):
    for c in cats: CAT2AREA.setdefault(c, i)
AREA_IDX = {a[0]: i for i, a in enumerate(AREAS)}
EYEWARE_NAMES = {"Vision Enhancement (4-6)"}
EARWARE_NAMES = {"Antennae", "Increased spectrum hearing", "Orientation system", "Perfect pitch", "Rolling audio recorder",
                 "Translation ear", "Vestibular stabilizer", "Audio Enhancement (4-6)", "AudioTune (1-6)", "AudioTune, hacked (1-6)"}
# vehicles by type and drones by size (Double Clutch / Core vehicle tables); type comes from the book's sub-type label, else from the name
VEHICLE_TYPES = ["Bikes", "Cars", "Trucks & Vans", "Military & Security Vehicles", "Boats & Submarines", "Fixed-wing Aircraft", "Rotorcraft & VTOL", "Airships (LTAV)", "Gravdrive & Spacecraft"]
DRONE_TYPES = ["Microdrones", "Minidrones", "Small Drones", "Medium Drones", "Large Drones"]
_VEH_NAME = {"BAE Centurion II": "Military & Security Vehicles", "GD-CAS Stonewall-A8": "Military & Security Vehicles",
             "Bondsman": "Military & Security Vehicles", "Otokar Jamal": "Military & Security Vehicles", "Devout": "Gravdrive & Spacecraft",
             "GTI Anubis": "Gravdrive & Spacecraft",                                       # Deadly Arts p.139 stealth grav-ship
             # untyped aircraft, by the heading they sit under in the Double Clutch aircraft table (p.89-90) or Core p.302
             **{n_: "Rotorcraft & VTOL" for n_ in ("AI PPS", "AI PPS w/PFS", "Krime Karrier", "Aztechnology Aguilar", "Eurocopter Tiger",
                                                  "Northrup Yellowjacket", "MCT-Sikorsky-Bell Seahawk")},
             **{n_: "Fixed-wing Aircraft" for n_ in ("AI PFS", "CASA J-239 Raven", "CASA J-239C Heron", "Cessna AirRider", "Cessna AirRider XL",
                                                    "Fiat-Fokker Cloud Nine", "Lear-Cessna Rover", "Moonlight Aerospace Avenger",
                                                    "WA Kanyuk Interceptor", "Artemis Industries Nightwing", "Cessna C750")}}
def vehicle_type(name, sub):
    if name in _VEH_NAME: return _VEH_NAME[name]
    s_ = sub.lower()
    for keys, t_ in ((("gravdrive", "spacecraft"), "Gravdrive & Spacecraft"), (("bike", "motorcycle", "jet-board"), "Bikes"),
                     (("boat", "submarine", "hovercraft"), "Boats & Submarines"),
                     (("armored personnel", "tank", "special operations", "military", "security vehicle", "mobile repair"), "Military & Security Vehicles"),
                     (("van", "truck", "pickup", "utv", "groundcraft"), "Trucks & Vans"),
                     (("car", "coupe", "suv", "limo", "gyro"), "Cars"),
                     (("ltav", "lav", "lta"), "Airships (LTAV)"), (("fixed", "wing"), "Fixed-wing Aircraft")):
        if any(k in s_ for k in keys): return t_
    return "Rotorcraft & VTOL"   # rotorcraft, helicopters, VTOL/VSTOL
def drone_type(sub):
    s_ = sub.lower()
    for k, t_ in (("micro", "Microdrones"), ("mini", "Minidrones"), ("small", "Small Drones"), ("medium", "Medium Drones")):
        if k in s_: return t_
    return "Large Drones"    # large, and the armored drone carrier
# slap patches (antidote, chem, trauma; Core p.282) are listed under Drugs on the Gear tab
def area_of(g_):
    if g_[0] == "Designed vehicle": return "Designed Vehicles & Drones"
    if g_[0].lower().endswith(" patch"): return "Drugs"
    if g_[1] == "Ranged": return RT.ranged_type(g_[0], g_[2])
    if g_[1] == "Ammo": return ammo_type(g_[0])
    if g_[1] == "Vehicle": return vehicle_type(g_[0], g_[2])
    if g_[1] == "Drone": return drone_type(g_[2])
    if g_[1] == "Melee": return MT_.melee_type(g_[0], g_[2], g_[19])
    if g_[0] == "Custom fitted cyberlimb": return "Cyberlimbs"          # it's work done on a cyberlimb (Body Shop p.44-45)
    if g_[1] == "Cyberware":
        if g_[2] == "Eyeware" or g_[0] in EYEWARE_NAMES: return "Cyber Eyeware"
        if g_[2] == "Earware" or g_[0] in EARWARE_NAMES: return "Cyber Earware"
    return AREAS[CAT2AREA.get(g_[1], MISC_AREA)][0]
GEAR = [g_ for g_ in GEAR if not (g_[20] == "Body Shop" and (g_[0] in ("Hand/foot", "Large", "Small", "Tail")
        or (g_[1] == "Cyberware" and g_[0] in ("Balance", "Prehensile", "Thagomizer", "Expanded reservoir"))))]   # vague / duplicate rows; named versions come from bodyshop_*.json   # vague sub-rows; named versions come from bodyshop_rename.json
GEAR = [g_ for g_ in GEAR if not (g_[1] == "Ranged" and g_[0] in RT.DROP) and not (g_[1] == "Melee" and g_[0] in MT_.DROP)]
_m = []
for g_ in GEAR:
    if g_[1] == "Melee" and g_[0] == "Murder Armor":        # Firing Squad p.50: DR +4, Social +2, capacity 4, Avail 4(L), 5,000¥
        g_ = ("Murder Armor", "Armor", "Armor", 0, 0, 4, 0, "L", 5000, 0, 0, 0, "4", 4, "", 0, 0, 0, 0,
              "DR +4, Social +2; can play dead (Minor Action, see text)", "Firing Squad")
    elif g_[1] == "Melee" and g_[0] in MT_.MOVE:
        n_, c_, s_ = MT_.MOVE[g_[0]]
        g_ = (n_, c_, s_) + g_[3:]
        if n_ == "Iron Hawk Composite Bow":
            g_ = g_[:8] + (250,) + g_[9:19] + ("Bow, DV (Rating +1)/2P, SS; cost 250¥ + Rating x 15¥",) + g_[20:]
    elif g_[1] == "Melee" and g_[0] in MT_.RENAME:
        g_ = (MT_.RENAME[g_[0]],) + g_[1:]
    _m.append(g_)
GEAR = _m
GEAR = [((RT.RENAME.get(g_[0], g_[0]),) + (("Melee", "Exotic") if g_[0] in RT.TO_MELEE else g_[1:3]) + g_[3:]) if g_[1] == "Ranged" else g_ for g_ in GEAR]
# weapon accessories filed under Misc by the parser; price/availability from the Core weapon accessory table (p.261-262)
_ACC_FIX = {"Imaging scope": (1, 350), "Periscope": (2, 70), "Wheeled Heavy Tripod": (None, None)}
GEAR = [((g_[0], "Weapon Accessory", "Weapon Accessory") + g_[3:5] + ((_ACC_FIX[g_[0]][0],) if _ACC_FIX[g_[0]][0] is not None else g_[5:6]) + g_[6:8]
         + ((_ACC_FIX[g_[0]][1],) if _ACC_FIX[g_[0]][1] is not None else g_[8:9]) + g_[9:]) if g_[0] in _ACC_FIX and g_[1] == "Misc" else g_
        for g_ in GEAR]
# Firing Squad's own arrow/bolt are brand ammo for the Iron Hawk bow / Steel Falcon crossbow; the generic Core ones follow
GEAR = [((("Arrow (Iron Hawk)" if g_[0] == "Arrow" else "Bolt (Steel Falcon)"),) + g_[1:]) if g_[20] == "Firing Squad" and g_[0] in ("Arrow", "Bolt") and g_[1] == "Ranged" else g_
        for g_ in GEAR]
# Core p.250 bows and ammo (missed by the table parser): Bow rating = minimum Strength, max 14 (p.251); avail Rating/3 is rounded up on the Gear tab
_E = ('', 0, '', 0, 0, 0, 0)
GEAR = [g_ for g_ in GEAR if not (g_[20] == "Core (HK)" and g_[0] in ("Bow", "Arrow", "Bolt", "Injection arrow", "Injection bolt"))]
GEAR = [g_[:4] + (14,) + g_[5:] if g_[0] in ("Iron Hawk Composite Bow", "Arrow (Iron Hawk)") else g_ for g_ in GEAR]   # bow ratings go to 14
GEAR += [("Bow", "Ranged", "Bow", 1, 14, 0, 1/3, "L", 100, 10, 0, 0) + _E + ("DV (Rating/2)P, AR (Rating/2)/(Rating)/(Rating/4)/—/—; Rating = min Strength (max 14)", "Core (HK)"),
         ("Arrow", "Ranged", "Bow", 1, 14, 0, 1/3, "", 0, 2, 0, 0) + _E + ("Ammo; rating must be at least the bow's rating", "Core (HK)"),
         ("Injection arrow", "Ranged", "Bow", 1, 14, 4, 0, "", 0, 20, 0, 0) + _E + ("Ammo; base damage plus 1 dose of a drug/toxin (p.251)", "Core (HK)"),
         ("Bolt", "Ranged", "Bow", 0, 0, 2, 0, "", 5, 0, 0, 0) + _E + ("Crossbow ammo", "Core (HK)"),
         ("Injection bolt", "Ranged", "Bow", 0, 0, 4, 0, "", 50, 0, 0, 0) + _E + ("Crossbow ammo; base damage plus 1 dose of a drug/toxin (p.251)", "Core (HK)")]
# Firing Squad armor the table parser missed (summary table p.55; DR, Social, Capacity, Avail, Cost)
_FS_ARMOR = [("SecureTech Invisi-Shield Armor", 2, "—", 4, 3, "", 5000, "; Cumulative: DR adds to other worn armor"),
             ("Securetech SkinShield", 2, "—", 2, 3, "", 3000, "; includes Concealable holster, RACS 2"),
             ('Ares "Bug Stomper"', 8, "–10", 12, 9, "I", 55000, ""),
             ("Mil-Spec Armor (Heavy)", 10, "–8", 14, 9, "I", 27000, ""),
             ("Armanté Suit/Dress", 3, "+10", 4, 7, "", 5000, ""),
             ("Rapid Transit Basic", 2, "–1", 2, 1, "", 200, ""), ("Rapid Transit Elite", 2, "—", 2, 2, "", 300, ""),
             ("Rapid Transit Platinum", 2, "+1", 2, 2, "", 400, ""), ("Rapid Transit Diamond", 2, "+2", 2, 2, "", 500, ""),
             ("Mortimer of London Berwick Suit", 3, "+4", 7, 6, "", 2300, ""), ("Mortimer of London Crimson Sky Suit", 3, "+5", 6, 6, "", 2600, ""),
             ("Steampunk", 4, "+4", 10, 4, "", 4500, ""), ("Actioneer Business Clothing", 2, "+2", 6, 2, "", 1500, "")]
_have = {g_[0].lower() for g_ in GEAR}
GEAR += [(n_, "Armor", "Armor", 0, 0, av_, 0, lg_, c_, 0, 0, 0, str(cap_), dr_, "", 0, 0, 0, 0, f"DR +{dr_}, Social {so_}{nt_}", "Firing Squad")
         for n_, dr_, so_, cap_, av_, lg_, c_, nt_ in _FS_ARMOR if n_.lower() not in _have]
# No Future p.158 clothing table: Fedora and Trilby sit on stacked lines the table parser skipped (no armor, no availability)
GEAR += [(n_, "Armor", "Clothing", 0, 0, 0, 0, "", c_, 0, 0, 0, "", 0, "", 0, 0, 0, 0, "Clothing (no armor); hat", "No Future")
         for n_, c_ in (("Fedora", 30), ("Trilby", 20)) if n_.lower() not in _have]
# No Future (p.156-160) rebuilt by hand: the parser lost F/R availability codes (F = forbidden -> I, R = restricted -> L),
# filed vehicles/milk/ID under the wrong categories, missed stacked rows and garbled several stat lines
_NF_DROP = {"Simple", "Professional", "Rising Star", "Big Time", "External Synth", "Hacked (as above)", "Vision Enhancement (4-6)", "Audio Enhancement (4-6)",
            "Bowler", "Homburg", "Trenchcoat", "Torch", "Yo-yo (bladed)", "Yo-yo (hardened)", "Molotov", "Milk (1 liter)", "ProCam (1-12)", "SmartCam External",
            "Ford Broadcast", "Graffiti Kit", "Press Pass", "S-B Condor"}
GEAR = [g_ for g_ in GEAR if not (g_[20] == "No Future" and g_[0] in _NF_DROP)]
def _nf(name, cat, sub, cost, av=0, legal="", stats="", rmin=0, rmax=0, av_r=0, cost_r=0, ess=0, ess_r=0, cap="", dr=0):
    return (name, cat, sub, rmin, rmax, av, av_r, legal, cost, cost_r, ess, ess_r, cap, dr, "", 0, 0, 0, 0, stats, "No Future")
_W = ", Near —, Medium —, Far —, Extreme —"
GEAR += [
    _nf("Instrument (Simple)", "Misc", "Instrument", 50, stats="Instrument: –1 dice pool"),
    _nf("Instrument (Professional)", "Misc", "Instrument", 500, stats="Instrument: no dice pool modifier"),
    _nf("Instrument (Rising Star)", "Misc", "Instrument", 5000, 8, stats="Instrument: ignore one 1 when checking for a glitch"),
    _nf("Instrument (Big Time)", "Misc", "Instrument", 50000, 12, stats="Instrument: +1 dice pool"),
    _nf("External Synth", "Misc", "Instrument", 2000, 4, stats="Instrument: +2 dice pool (link via trodes or datajack)"),
    _nf("Internal Synth (upgrade)", "Misc", "Instrument", 0, stats="Built into an instrument: its Avail +4 and cost x2 (add that by hand); +1 or +2 dice, one of them the wild die"),
    _nf("Yo-yo (hardened)", "Melee", "Melee", 600, 8, stats="DV 2S, Close 8" + _W + "; counts as a Professional instrument for tricks"),
    _nf("Yo-yo (bladed)", "Melee", "Melee", 625, 12, "L", "DV 2P, Close 8" + _W + "; counts as a Professional instrument for tricks"),
    _nf("Yo-yo (monofilament)", "Melee", "Melee", 12000, 12, "I", "DV 5P, Close 14" + _W + "; monofilament glitches"),
    _nf("Rolling blades (hardened)", "Melee", "Melee", 600, 8, stats="DV 2S, Close 8" + _W + "; Sprint +2 dice; hidden like a hold-out pistol"),
    _nf("Rolling blades (bladed)", "Melee", "Melee", 625, 12, "L", "DV 2P, Close 8" + _W + "; Sprint +2 dice; hidden like a hold-out pistol"),
    _nf("Torch", "Melee", "Torch", 10, stats="DV 3S, Close 11" + _W + "; Fire damage"),
    _nf("Molotov", "Ranged", "Molotov cocktail", 15, 6, "I", "10P, 4P, 2P, Fire damage (Impact, 2m, 5m)"),
    _nf("Milk (1 liter)", "Misc", "Biotech", 3, stats="Full action: removes Nausea (CS/Tear Gas, Pepper Punch) and Dazed (CS/Tear Gas)"),
    _nf("Trenchcoat", "Armor", "Clothing", 100, stats="Clothing (no armor); –2 Concealability for items hidden underneath"),
    _nf("Homburg", "Armor", "Clothing", 40, stats="Clothing (no armor); hat"),
    _nf("Bowler", "Armor", "Clothing", 10, stats="Clothing (no armor); hat"),
    _nf("Graffiti Kit", "Tools", "Tools", 100, 4, "I", "Paints, stencils and quick-cleaning solvents"),
    _nf("Press Pass", "ID", "ID", 50, 6, stats="Registered to your SIN; press access to crime scenes and events"),
    _nf("ProCam (1-12)", "Electronics", "Optical device", 0, 4, stats="Rating = Capacity", rmin=1, rmax=12, cost_r=250),
    _nf("SmartCam External", "Electronics", "Optical device", 200, 6, stats="+1 Edge on a test using the camera right away"),
    _nf("SmartCam Internal", "Electronics", "Optical device", 0, 8, stats="Cost = camera's cost x 2 (add by hand); +1 Edge, and +1 Perception with a datajack"),
    _nf("Ford Broadcast", "Vehicle", "Groundcraft (news van)", 50000, 8, "L", "Hand 3/3, Accel 12, Spd Int 20, Top Spd 180, Body 16, Armor 10, Pilot 3, Sensor 3, Seats 4"),
    _nf("S-B Condor", "Vehicle", "Aircraft (helicopter)", 120000, 12, "L", "Hand 4, Accel 14, Spd Int 25, Top Spd 200, Body 12, Armor 9, Pilot 2, Sensor 6, Seats 2"),
    _nf("Cybereyes 5 (expanded)", "Cyberware", "Eyeware", 18000, 15, stats="Capacity 20; obviously artificial", ess=0.6, cap=20),
    _nf("Cybereyes 6 (expanded)", "Cyberware", "Eyeware", 22000, 18, stats="Capacity 24; obviously artificial", ess=0.7, cap=24),
    _nf("Cyberears 5 (expanded)", "Cyberware", "Earware", 15500, 15, stats="Capacity 20; obviously artificial", ess=0.6, cap=20),
    _nf("Cyberears 6 (expanded)", "Cyberware", "Earware", 21000, 18, stats="Capacity 24; obviously artificial", ess=0.7, cap=24),
    _nf("Vision Enhancement (4-6)", "Cyberware", "Eyeware", 0, stats="Rating 4-6", rmin=4, rmax=6, av_r=3, cost_r=5000, ess=0.2, cap="[Rating x 2]"),
    _nf("Audio Enhancement (4-6)", "Cyberware", "Earware", 0, stats="Rating 4-6", rmin=4, rmax=6, av_r=3, cost_r=5000, ess=0.2, cap="[Rating x 2]"),
    _nf("AudioTune, hacked (1-6)", "Cyberware", "Cyberware", 0, 0, "I", "Hacked AudioTune: can mimic other voiceprints", rmin=1, rmax=6, av_r=3, cost_r=4000),
    _nf("Vocal Expansion (1-3)", "Bioware", "Bioware", 0, stats="+Rating to natural limit for Leadership (Influence) and Performance (singing) tests", rmin=1, rmax=3, av_r=6, cost_r=8000, ess=0.1),
]
# Smooth Operations, Deus ex Arcana and Shoot Straight gear, entered by hand from their tables (data_supp.HAND_GEAR_BOOKS drops
# any parsed rows from these books). Fields as _nf plus the book and printed page; "(I)"/"(L)" availability -> legality I/L.
def _hg(src, page, name, cat, sub, cost, av=0, legal="", stats="", rmin=0, rmax=0, av_r=0, cost_r=0, cap=""):
    return (name, cat, sub, rmin, rmax, av, av_r, legal, cost, cost_r, 0, 0, cap, 0, "", 0, 0, 0, 0, stats, src), page
_SO, _DEA = "Smooth Operations", "Deus ex Arcana"
_FASH = "; fashion accessory capacity "
_HS = "Hack & Slash"
_HAND_GEAR = [
    # Hack & Slash p.36-38 custom cyberdeck cases and case mods the parser missed (prices from the p.39 table)
    # a vehicle designed from scratch in the app's vehicle builder (Double Clutch "Build Your Dream", p.147-157, worked out by the
    # ShadowrunBAV library): its price, Availability and stats come from the design the gear row carries; the spreadsheet can't
    # work a design out, so here it's a 0¥ placeholder (the app and the sheet differ on purpose for this item)
    _hg("Double Clutch", 147, "Designed vehicle", "Vehicle", "designed", 0, 0,
        stats="A vehicle or drone designed from scratch in the app's vehicle builder (Double Clutch p.147-157): price, Availability and stats come from its design"),
    # Hack & Slash p.34: cyberhacks (an external cyberjack for a deck); Data Processing / Firewall by Rating
    _hg(_HS, 34, "Cyberhack", "Cyberdeck", "Cyberdeck", 0, 2, "I", rmin=1, rmax=4, av_r=1, cost_r=20000,
        stats="External cyberjack for a deck, wired to a datajack: Data Processing / Firewall 1/3, 2/4, 3/5, 3/6 at Rating 1-4; no Matrix initiative bonus or cyberjack-only Edge actions; biofeedback is always Stun"),
    _hg(_HS, 36, "Gonzo Case (cyberhack)", "Electronics", "Electronics", 5000, 5, "I", stats="Cyberhack case built into another device: Capacity 2 for case mods"),
    # Hack & Slash p.43-44 commlink hacks: they turn a commlink (column W) into another device; cost = the commlink's + Rating x 100
    _hg(_HS, 43, "Agent Box", "Electronics", "Electronics", 0, 3, "I", rmin=1, rmax=6, cost_r=100,
        stats="Commlink hack (column W: the commlink; add its cost): an agent box with the commlink's Device Rating, running one agent up to that Rating"),
    _hg(_HS, 43, "Decoy Pod", "Electronics", "Electronics", 0, 4, "I", rmin=1, rmax=6, cost_r=100,
        stats="Commlink hack (column W: the commlink): your Overwatch Score goes to it instead; at Rating x 2 overwatch it explodes (4P fire); Major Action to start"),
    _hg(_HS, 44, "Persona Booster", "Electronics", "Electronics", 0, 3, "I", rmin=1, rmax=3, cost_r=100,
        stats="Commlink hack (column W: the commlink): Rating = half its Device Rating, rounded up; a Minor Action adds Rating wild dice to the next Matrix action (half wireless); -1 Rating per use; the wild dice add to Overwatch"),
    # Hack & Slash p.60: an agent program (user's request, Dec 2026); it runs on a cyberdeck (column W: the deck, or a custom deck's
    # Core) or on a commlink hacked into an Agent Box (column W: the commlink), with a Rating at most the deck's Device Rating / the box's Rating;
    # one agent per deck or box at a time (p.60); an agent not named in column W is just owned
    _hg(_HS, 60, "Agent", "Software", "Software", 0, 0, "L", rmin=1, rmax=6, av_r=1, cost_r=1500,
        stats="Agent program (column W: the cyberdeck, or the commlink hacked into an Agent Box, it runs on): Charisma, Intuition, Logic, "
              "Willpower and Cracking / Electronics ranks = Rating; Matrix initiative Rating x 2 + 2D6; Matrix attributes and damage are its deck's"),
    _hg(_HS, 37, "Keytar Case", "Electronics", "Electronics", 2000, 3, "I", stats="Cyberdeck case: Capacity 10 for case mods (4 with a cyberhack too); a working keytar synth"),
    _hg(_HS, 36, "Gonzo Case", "Electronics", "Electronics", 1000, 5, "I", stats="Cyberdeck case built into another device (e.g. a weapon): Capacity 2 for case mods"),
    _hg(_HS, 38, "Shock Shield", "Electronics", "Electronics", 750, 5, "I", rmin=0, rmax=4, cost_r=250,
        stats="Case mod: 6S(e) to anyone touching the case (+2S(e) per Rating, max 14S(e)); uses 4 + Rating Capacity; using it shuts the deck down (dumpshock if jacked in); recharge 1 hour wireless or 1 minute by cable"),
    # Smooth Operations p.113: alchemical preparations (cost per charge)
    _hg(_SO, 113, "Cold Shower in a Bottle", "Magical", "Alchemical preparation", 200, stats="Preparation: Cold Shower, Material (Saliva), Drain 5"),
    _hg(_SO, 113, "Love Potion #10", "Magical", "Alchemical preparation", 450, stats="Preparation: Desire, Material (Saliva), Drain 6"),
    _hg(_SO, 113, "No Means NO!", "Magical", "Alchemical preparation", 350, stats="Preparation: Antipathy, Material (Saliva), Drain 6"),
    _hg(_SO, 113, "Fear of God!", "Magical", "Alchemical preparation", 450, stats="Preparation: Evil Eye, Material (Saliva), Drain 6"),
    # p.114-116 clothing table (outfits; Social Rating isn't tracked by the builder)
    _hg(_SO, 116, "Scavenged Rags", "Armor", "Clothing", 0, stats="Clothing (no armor); Social Rating –8; no Edge on Social tests except Con (Disguise) as a vagabond" + _FASH + "0"),
    _hg(_SO, 116, "Cheap Clothes", "Armor", "Clothing", 10, 1, stats="Clothing (no armor); Social Rating –4; Edge to blend in where Security Rating is B or lower" + _FASH + "0"),
    _hg(_SO, 116, "Blue Collar Clothes", "Armor", "Clothing", 50, 1, stats="Clothing (no armor); Social Rating –2; Edge to blend in at Security Rating D-A" + _FASH + "1"),
    _hg(_SO, 116, "Casual Wear", "Armor", "Clothing", 50, 1, stats="Clothing (no armor); Social Rating ±0" + _FASH + "2"),
    _hg(_SO, 116, "Business Casual", "Armor", "Clothing", 100, 1, stats="Clothing (no armor); Edge to blend in in a corporate environment" + _FASH + "2"),
    _hg(_SO, 116, "Uniform", "Armor", "Clothing", 0, 4, stats="Clothing (no armor); Social Rating +Rating in context; Edge to blend in or play the role" + _FASH + "1",
        rmin=1, rmax=6, cost_r=50),
    _hg(_SO, 116, "Power Suit", "Armor", "Clothing", 0, 0, stats="Clothing (no armor); Social Rating +Rating in a corporate setting (+2 more on Negotiation there, –Rating on Intimidation)" + _FASH + "3",
        rmin=1, rmax=12, av_r=0.5, cost_r=500),
    _hg(_SO, 116, "Très Chic", "Armor", "Clothing", 0, 0, stats="Clothing (no armor); Social Rating +Rating in its chosen social environment, half (round up) elsewhere" + _FASH + "Rating/2",
        rmin=1, rmax=12, av_r=0.5, cost_r=1000),
    _hg(_SO, 116, "Armor mod: Fashion Statement", "Armor Accessory", "Armor mod", 0, 3, stats="Social Rating +Rating or –Rating (choose when bought); uses Capacity = Rating x 2",
        rmin=1, rmax=6, cost_r=500),
    _hg(_SO, 116, "FaceBlind Trucker's Cap", "Armor", "Clothing", 50, 2, stats="Clothing (no armor); hat; hides microexpressions from cameras (Judge Intentions)" + _FASH + "2"),
    _hg(_SO, 116, "FaceBlind Glasses", "Armor", "Clothing", 100, 2, stats="Clothing (no armor); hides microexpressions from cameras (Judge Intentions)" + _FASH + "2"),
] + [_hg(_SO, 117, f"Krime Rave {n_}", "Armor", "Clothing", c_, 2, stats="Clothing (no armor); holoprojectors blind cameras (Judge Intentions); the complete suit: Social Rating +4" + _FASH + "0")
     for n_, c_ in (("slacks", 100), ("shirt", 75), ("vest", 125), ("jacket", 200), ("cane", 300), ("hat", 150), ("boots", 100))] + [
    # p.117 fashion accessories (1 fashion capacity each)
    _hg(_SO, 117, "Fashion accessory (standard)", "Armor Accessory", "Fashion accessory", 100, 2, stats="Social Rating ±1 (très chic ±2); general use"),
    _hg(_SO, 117, "Fashion accessory (specialized)", "Armor Accessory", "Fashion accessory", 200, 3, stats="Social Rating ±1 more, only with the chosen contact type / faction"),
    _hg(_SO, 117, "Fancy Weapon", "Weapon Accessory", "Fashion accessory", 500, 4, stats="Social Rating +1 where openly bearing a weapon is acceptable; add the weapon's cost by hand"),
    _hg(_SO, 117, "Brutal Weapon", "Weapon Accessory", "Fashion accessory", 250, 4, stats="Social Rating –1, even where you shouldn't have it; add the weapon's cost by hand"),
    # p.118 grooming, p.119 commlink apps, p.120 tailored perfume and cologne (30 doses of 10 hours; blocks tailored pheromones)
    _hg(_SO, 118, "Grooming (1 hour)", "Misc", "Grooming", 100, 1, stats="Social Rating +1 for the day or until Physical damage (free with High lifestyle or better)"),
    _hg(_SO, 118, "Grooming (2+ hours)", "Misc", "Grooming", 250, 4, stats="Social Rating +2 for the day or until Physical damage (free with High lifestyle or better)"),
] + [_hg(_SO, 119, n_, "Software", "Commlink app", 700, 4, "L", st_) for n_, st_ in (
    ("Comm Spoofer", "False commcode on caller ID; Edge on Con tests misrepresenting yourself on a call"),
    ("Facial Scanner", "Minor Action face scan with a camera; Edge on a Matrix Search to identify the person"),
    ("Social HUD", "Needs an image link; Matrix Search to identify people broadcasting their SIN; Edge on the first Social test with them"),
    ("Pheromone Detection", "Needs an olfactory sensor; Minor Action: Edge on a Judge Intentions test"),
    ("Thermal Mood Reading", "Needs thermographic vision; Minor Action: Edge on a Judge Intentions test"),
    ("Vocal Tension Detection", "Needs an aural sensor; Minor Action: Edge on a Judge Intentions test"))] + [
    _hg(_SO, 120, n_, "Misc", "Tailored perfume", c_, a_, stats=st_ + "; 30 doses of 10 hours; blocks tailored pheromones") for n_, a_, c_, st_ in (
    ("Aurelian Design Eau de Déguisement", 4, 750, "Hides pheromones and other organochemicals from olfactory scanners"),
    ("Aurelian Design Purple Reign", 2, 500, "+1 to Con (Seduction) tests vs metahumans"),
    ("Epoch Dragon's Gaze", 4, 400, "+1 to Influence (Intimidation) tests vs metahumans"),
    ("Epoch Essence of Le Tigre", 2, 350, "+1 to Social tests vs metahumans"),
    ("Hart Parfumerie Of the Pack", 6, 100, "+2 to Influence (Intimidation) vs animals"),
    ("Hart Parfumerie Sunglasses", 5, 250, "+2 to Outdoors (Tracking) tests using olfactory sensors"))] + [
    # p.126 espionage gear table
    _hg(_SO, 126, "Blur Mask", "Electronics", "Espionage gear", 0, 4, stats="Face is an unreadable blur to electronic sensors; Matrix Perception to spot it: Rating x 2 dice; 1 capacity",
        rmin=1, rmax=6, cost_r=500),
    _hg(_SO, 126, "Explosive Cosmetics: Lipstick", "Misc", "Explosive cosmetics", 800, 6, "I", "Stick of 4 grams (200¥ per gram); 1 DV per gram; with eyeliner and powder makes an explosive"),
    _hg(_SO, 126, "Explosive Cosmetics: Eyeliner", "Misc", "Explosive cosmetics", 100, 6, "I", "Raises the explosive's DV (Engineering (Demolitions) + Logic (3), +1 DV per net hit)"),
    _hg(_SO, 126, "Explosive Cosmetics: Finishing Powder", "Misc", "Explosive cosmetics", 100, 6, "I", "Activates the explosive (sets the delay)"),
    _hg(_SO, 126, "Explosive Cosmetics: Nail Polish Remover", "Misc", "Explosive cosmetics", 50, 4, stats="Deactivator: stops the reaction and ruins the explosive"),
    _hg(_SO, 126, "Injector Pen", "Misc", "Espionage gear", 250, 4, "I", "Single-use hidden syringe for one dose of a contact or injection drug/toxin"),
    _hg(_SO, 126, "Lipguard", "Misc", "Espionage gear", 0, 4, stats="10 uses; protects a small patch of skin from contact drugs/toxins for Rating x 2 hours",
        rmin=1, rmax=6, cost_r=50),
    _hg(_SO, 126, "Micro Stealth Tags", "Electronics", "Espionage gear", 0, 6, "I", "Perception / Matrix Perception threshold Rating + 3; Device Rating 1, capacity 1; lasts 24 hours",
        rmin=1, rmax=6, cost_r=100),
    _hg(_SO, 126, "Nanopaste Disguise", "Misc", "Espionage gear", 2000, 4, "I", "Major Action to apply; changes the face; Edge on Con (Disguise) or Con (Impersonation)"),
    _hg(_SO, 126, "Pixel Tags (pack of 1,000)", "Electronics", "Pixel tags", 50, 3, stats="Light-emitting tags for illusions on surfaces; jammed by 2+ noise"),
    _hg(_SO, 126, "Pixel Tag Recovery Kit", "Electronics", "Pixel tags", 500, 3, stats="Vacuums up pixel tags: 1 cm² per Minor Action; holds 100,000"),
    _hg(_SO, 126, "Pixel Tag Personal Controller", "Electronics", "Pixel tags", 750, 3, stats="Controls up to 100,000 pixel tags"),
    _hg(_SO, 126, "Pixel Tag Professional Controller", "Electronics", "Pixel tags", 5000, 4, stats="Controls up to one million pixel tags"),
    _hg(_SO, 126, "Pixel Tag Handheld Sprayer", "Electronics", "Pixel tags", 50, 3, stats="Deploys 10,000 pixel tags per Minor Action at up to 2 m; cartridges hold 100,000"),
    _hg(_SO, 126, "Pixel Tag Drone-Mounted Sprayer", "Electronics", "Pixel tags", 1000, stats="Micro-drone: 1,000 tags, mini-drone: 10,000; clip-on (Major Action, Handling +1, cancels realistic features) or a mod using 1 slot"),
    _hg(_SO, 126, "Poser Props", "Misc", "Espionage gear", 500, 4, stats="Horns, tusks, ear prosthetics etc. to pass as an elf, ork or troll (specify); Edge on Con or Stealth tests to pass as that metatype when scrutinized"),
    _hg(_SO, 126, "Smart Cosmetics", "Misc", "Espionage gear", 850, 4, stats="Programmable makeup; Social Rating +1 (or –1) presets"),
    _hg(_SO, 126, "Swindler Stick", "Misc", "Espionage gear", 250, 4, "I", "Fake certified credstick showing a set value; add the certified credstick's cost by hand"),
    _hg(_SO, 126, "Transforming Garment (1-2)", "Armor", "Clothing", 0, 5, stats="Rating = number of outfits it can turn into; add the cost of each outfit / armor form",
        rmin=1, rmax=2, cost_r=1000),
    _hg(_SO, 126, "Transforming Garment (3-4)", "Armor", "Clothing", 0, 6, stats="Rating = number of outfits it can turn into; add the cost of each outfit / armor form",
        rmin=3, rmax=4, cost_r=2500),
    _hg(_SO, 126, "Transforming Garment (5-6)", "Armor", "Clothing", 0, 7, stats="Rating = number of outfits it can turn into; add the cost of each outfit / armor form",
        rmin=5, rmax=6, cost_r=5000),
    # p.126 interrogation gear table (the Red Box is a plot device, not for sale)
    _hg(_SO, 126, "Wakabayashi Technologies Emotional Analyzer 7000", "Electronics", "Interrogation gear", 15000, 8,
        stats="Up to 4 Edge on a Judge Intentions test (1 per unblocked sensor: cameras, microphones, olfactory, atmospheric)"),
    _hg(_SO, 126, "Concealable Surveillance Gear", "Electronics", "Interrogation gear", 300, 4, stats="Everyday item housing one sensor (Rating 1-8); concealability threshold 8",
        rmin=1, rmax=8),
    # p.89 Shadowland BBS review host subscriptions (minimum Reputation in brackets)
    _hg(_SO, 89, "Shadowland BBS Basic (per month)", "Misc", "Subscription", 200, 3, stats="Rating 2 review agent; minimum Reputation 1"),
    _hg(_SO, 89, "Shadowland BBS Premium (per month)", "Misc", "Subscription", 500, 3, stats="Rating 4 review agent; minimum Reputation 3"),
    _hg(_SO, 89, "Shadowland BBS VIP (per month)", "Misc", "Subscription", 1000, 3, stats="Rating 6 review agent; minimum Reputation 6"),
    _hg(_SO, 89, "Shadowland BBS Single Use query", "Misc", "Subscription", 75, 3, stats="One query at Basic level; minimum Reputation 1"),
    # Deus ex Arcana p.180 awakened metals and weapon-focus materials
    _hg(_DEA, 180, "Orichalcum (per dram)", "Magical", "Awakened metal", 22000, 3, "L", "In artificing reagents: Object Resistance –2 per (Force) drams, minimum 6"),
    _hg(_DEA, 180, "Corinthian bronze (per 10 m²)", "Magical", "Awakened metal", 1700000, 8, "L", "Walls reflect spells (reflection with Structure Rating/2 dice)"),
    _hg(_DEA, 180, "Hepatizon (per 10 m²)", "Magical", "Awakened metal", 900000, 7, "L", "Walls: dual-natured mana barrier (pp. 161-162, SR6)"),
] + [_hg(_DEA, 180, f"{m_} ({sz_})", "Magical", "Weapon focus material", c_, a_, "L", st_) for m_, a_, st_, sizes_ in (
    ("Ukkru", 5, "Sharp-edged melee weapon focus: bonding Karma –2, Object Resistance 6; no wireless or electronic mods",
     (("small", 28000), ("medium", 43000), ("large", 67000))),
    ("Fool's mithril", 6, "Sharp-edged melee weapon focus: bonding Karma –2, Object Resistance 6, AR –1 (dikote negates it; adding dikote 2,000¥); "
     "no wireless or electronic mods", (("small", 34000), ("medium", 51000), ("large", 79000))))
    for sz_, c_ in sizes_] + [
    _hg(_DEA, 125, "Quicksilver Camera", "Magical", "Astral photography", 2500, 4, stats="Photographs the astral plane; Assensing an astral photo: threshold +2"),
    _hg(_DEA, 183, "Mana Redistribution Grenade", "Ranged", "Grenade", 0, 6, "I", "Blast 5; mana ebb at Ground Zero and Near, surge at Close, swapping each round for Rating x 2 rounds (book gives no maximum Rating)",
        rmin=1, rmax=6, cost_r=1200),
    _hg("Shoot Straight", 115, "Purification Straw", "Misc", "Survival gear", 250, 3, stats="Power of non-Awakened liquid toxins –3 when drunk through it"),
]
_have = {g_[0].lower() for g_ in GEAR}
# Core Rulebook, City Edition: Berlin: identical to the Hong Kong edition except the city chapter (printed p.321-344),
# whose gear is here (p.340 "Basic Gear" weapons, p.341 "Berlin drek cars" table, the vehicles on p.341-344).
# Vehicle Pilot / Sensor "—" (no autopilot) as printed; Availability "(Berlin)" is the city's.
_BER = "Core (Berlin)"
_HAND_GEAR += [
    _hg(_BER, 340, "Sorokin Predator I", "Ranged", "Heavy Pistol", 200, 2, "L", "DV 3P, SA, AR 10/9/8/—/—, Ammo 15(c)"),
    _hg(_BER, 340, "Altmayr White Star", "Ranged", "Heavy Pistol", 250, 5, "L", "DV 3P, SA, AR 10/8/6/—/—, Ammo 12(c)"),
    _hg(_BER, 340, "HaKa Skorpion", "Ranged", "Machine Pistol", 220, 4, "L", "DV 2P, SA/BF, AR 10/9/8/—/—, Ammo 30(c)"),
    _hg(_BER, 340, "HaKa MP2", "Ranged", "SMG", 375, 2, "L", "DV 3P, BF, AR 8/8/7/—/—, Ammo 24(c)"),
    _hg(_BER, 340, "Altmayr SP", "Ranged", "Shotgun", 200, 2, "L", "DV 5P(f), SA/BF, AR 7/10/4/—/—, Ammo 8(c)"),
    _hg(_BER, 340, "Barzani AK-47M1", "Ranged", "Assault Rifle", 1800, 2, "L", "DV 5P, SA/BF/FA, AR 5/11/7/5/1, Ammo 30(c)"),
    _hg(_BER, 340, "Samopal vz/88V", "Ranged", "Assault Rifle", 3000, 4, "L", "DV 4P, SA/BF/FA, AR 4/9/8/8/4, Ammo 30(c)"),
    _hg(_BER, 340, "Sorokin G9", "Ranged", "Assault Rifle", 2500, 3, "L", "DV 4P, SA/BF/FA, AR 4/10/9/7/1, Ammo 30(c)"),
    _hg(_BER, 341, "BÆR E-Sperber", "Vehicle", "Scooter (bike)", 500, 2, "", "Hand 5/7, Accel 3, Spd Int 10, Top Spd 80, Body 3, Armor 0, Pilot —, Sensor —, Seats 2"),
    _hg(_BER, 341, "Rat Bike", "Vehicle", "Bike", 1000, 2, "", "Hand 4/3, Accel 10, Spd Int 20, Top Spd 17, Body 4, Armor 2, Pilot —, Sensor —, Seats 2"),   # Top Spd 17 as printed
    _hg(_BER, 341, "E-Rickshaw", "Vehicle", "Bike (e-rickshaw)", 400, 2, "", "Hand 5/7, Accel 3, Spd Int 12, Top Spd 50, Body 1, Armor 0, Pilot —, Sensor —, Seats 3"),
    _hg(_BER, 341, "Tuk-Tuk", "Vehicle", "Car (auto rickshaw)", 800, 2, "", "Hand 4/5, Accel 5, Spd Int 10, Top Spd 70, Body 3, Armor 1, Pilot —, Sensor —, Seats 6"),
    _hg(_BER, 341, "Drek Car", "Vehicle", "Car", 4000, 2, "", "Hand 4/5, Accel 10, Spd Int 15, Top Spd 120, Body 8, Armor 2, Pilot —, Sensor —, Seats 4"),
    _hg(_BER, 341, "Better Drek Car", "Vehicle", "Car", 8000, 2, "", "Hand 4/4, Accel 12, Spd Int 20, Top Spd 150, Body 10, Armor 4, Pilot —, Sensor —, Seats 4"),
    _hg(_BER, 341, "Drek Van", "Vehicle", "Van", 10000, 2, "", "Hand 5/6, Accel 8, Spd Int 10, Top Spd 120, Body 14, Armor 8, Pilot —, Sensor —, Seats 2/8"),
    _hg(_BER, 341, "BÆR Schlachtkreuzer", "Vehicle", "Car (armored)", 32000, 6, "", "Hand 5/5, Accel 10, Spd Int 17, Top Spd 180, Body 15, Armor 12, Pilot 1, Sensor 1, Seats 4; "
        "Availability 6 in Berlin; standard: roof hatch with weapon mount (heavy, external, turret, manual), multifuel engine, battering ram"),
    _hg(_BER, 342, "Kuznechik Airbike", "Vehicle", "Rotorcraft (rider drone)", 3000, 6, "", "Hand 3, Accel 25, Spd Int 30, Top Spd 140, Body 6, Armor 2, Pilot 1, Sensor 2, Seats 1; "
        "Availability 6 in Berlin"),
    _hg(_BER, 344, "Ruhrmetall Selket Crowd Control Walker", "Vehicle", "Security vehicle (walker)", 130000, 4, "I",
        "Hand 4/3, Accel 8, Spd Int 10, Top Spd 60, Body 18, Armor 16, Pilot 4, Sensor 4, Seats 5; on wheels: Hand 3/5, Accel 15, Spd Int 15, Top Spd 140; "
        "standard: 2 RPK HMG (2 x 1,000 gel rounds), MGL-12 (200 smoke / CS grenades), drone rack for 8 MCT Hornets"),
    _hg(_BER, 344, "Junk Dog", "Drone", "Medium drone", 3500, 4, "", "Hand 3/3, Accel 6, Spd Int 15, Top Spd 40, Body 4, Armor 1, Pilot 3, Sensor 2, Seats —; "
        "bite DV 3P, AR 6/—/—/—/—; standard: olfactory scanner 5, weapon mount (small); similar models: Saab-Thyssen Bloodhound, Shiawase Inu"),
]
# Body Shop p.95 Increased Myelination (a genotype enhancement): described, but missing from the Augmentic Geneware
# table (p.97), so the parser never saw it; its numbers come from the Missions Guide v2.4 FAQ (p.67): treatment
# 2 weeks, Essence 0.1, Avail 4(L), 14,000¥
_mye = _hg("Body Shop", 95, "Increased Myelination", "Geneware", "Geneware", 14000, 4, "L",
           "Treatment Time 2 weeks; can't get the Zapped status; +1 Edge on Damage Resistance tests against electrical damage")
_HAND_GEAR.append((_mye[0][:10] + (0.1,) + _mye[0][11:], _mye[1]))          # its Essence (_hg sets none)
# Items the books describe but leave out of their tables (so the parser never saw them), with the figures the
# Shadowrun Missions Guide v2.4 FAQ gives for them (p.67-68, p.73); notes in our own words
def _ess(t, e): return (t[0][:10] + (e,) + t[0][11:], t[1])          # an Essence cost (_hg sets none)
_HAND_GEAR += [
    _ess(_hg("Body Shop", 65, "Frog Tongue", "Bioware", "Cultured", 8000, 4, "",
             "A long sticky tongue that shoots out to 1 m: Exotic Weapons (Tongue) melee attack; snatches objects up to 0.25 kg; "
             "with the Natural Venom quality it delivers the venom (AR 8/—/—/—/—)"), 0.1),
    _ess(_hg("Body Shop", 94, "DNA masking: GeneClear", "Geneware", "Geneware", 35000, 6, "I",
             "Treatment Time 2 months; shed hair and skin cells decay within minutes, useless for genetic profiling or ritual samples"), 0.1),
    _ess(_hg("Body Shop", 94, "DNA masking: Masque", "Geneware", "Geneware", 28000, 4, "I",
             "Treatment Time 2 weeks; gene scans find no match in ID databases (a Device Rating 6+ scanner reports tampering)"), 0.2),
    _ess(_hg("Body Shop", 94, "DNA masking: Reprint", "Geneware", "Geneware", 23000, 5, "I",
             "Treatment Time 1 month; a new, unique genetic fingerprint replaces the old one for good"), 0.1),
    _ess(_hg("Body Shop", 95, "DNA masking: Shuffle", "Geneware", "Geneware", 18000, 4, "I",
             "Treatment Time 2 weeks; hides geneware: +1 threshold to detect genetic modification, +2 to tell what it is"), 0.2),
    # Double Clutch p.145 (user's request, Dec 2026: implants holding a device): an RCC in the head, like the cyberdeck implant;
    # the RCC is bought as its own row (Electronics) and named there in column W
    _ess(_hg("Double Clutch", 145, "RCC headware", "Cyberware", "Headware", 4000, 3, "L", "+ cost of the RCC; 8P damage (resisted with Body) if bricked", cap="[3]"), 0.3),
    # Hack & Slash p.56: no Availability given anywhere; 2 like the other everyday apps (Personal Assistant)
    _hg(_HS, 56, "Mannequin", "Software", "Software", 100, 2, "", "App; makes a device look like it's running an active persona (needs a personal assistant app running)"),
    _hg(_HS, 56, "eParkour", "Software", "Software", 100, 2, "", "App; with a DNI or image link, a point of Edge on an Athletics test (not attack or defense tests)"),
    _hg(_HS, 56, "SimShare", "Software", "Software", 100, 2, "", "App; others subscribe to your simsense feed (sharing its biofeedback); not into Foundations or Resonance realms"),
]
# Gear the books give stats for but the parsers never read (Core, Body Shop, Firing Squad's accessory chapter,
# Double Clutch's vehicles, Companion PACKs, Deadly Arts): missing_gear.py, checked page by page (Dec 2026)
import missing_gear as MG_
def _mg(e):
    src_, page_, name_, cat_, sub_, cost_, av_, legal_, notes_, rmin_, rmax_, av_r_, cost_r_, ess_ = e
    t_ = _hg(src_, page_, name_, cat_, sub_, cost_, av_, legal_, notes_, rmin_, rmax_, av_r_, cost_r_)
    return _ess(t_, ess_) if ess_ else t_
_HAND_GEAR += [_mg(e_) for e_ in MG_.MISSING + MG_.VEHICLES + MG_.PACKS + MG_.DEADLY_ARTS]
assert len({g_[0][0].lower() for g_ in _HAND_GEAR}) == len(_HAND_GEAR), "repeated hand gear name"
GEAR += [g_ for g_, _p in _HAND_GEAR if g_[0].lower() not in _have]
for (n_, s_), f_ in MG_.FIXES.items():          # rows the parser got wrong
    assert any(g_[0] == n_ and g_[20] == s_ for g_ in GEAR), n_
    GEAR = [g_[:5] + (f_["av"],) + g_[6:7] + (f_["legal"], f_["cost"]) + g_[9:19] + (f_["stats"],) + g_[20:]
            if g_[0] == n_ and g_[20] == s_ else g_ for g_ in GEAR]
# Hack & Slash p.57 table: Personal Assistant costs Rating x 100¥ (the parser read no cost); its Rating is at most the
# commlink's Device Rating (Missions Guide v2.4 FAQ p.68)
GEAR = [g_[:3] + (1, 6) + g_[5:8] + (0, 100) + g_[10:19] + ("App; Rating at most the commlink's Device Rating",) + g_[20:]
        if g_[0] == "Personal Assistant" and g_[20] == "Hack & Slash" else g_ for g_ in GEAR]

# attribute bonuses the parsers missed: name -> (attribute, base, per rating, init dice base, per rating)
_BONUS_FIX = {
    "Alpha Factor": ("Charisma", 1, 0, 0, 0),                        # Body Shop p.95: +1 Charisma (and -1 to dice pools with Magic)
    # several attributes: the Build tab counts a bonus for every attribute named in it (SUMIF "*Body*")
    "Suprathyroid gland": ("Agility, Body, Reaction, Strength", 1, 0, 0, 0),   # Core p.293
    "Enhanced articulation": ("Agility", 1, 0, 0, 0),                # Core p.293
    "Move-by-wire system 1": ("Reaction & Agility", 2, 0, 0, 0),     # Body Shop p.42: +2 Reaction, +2 Agility per rating
    "Move-by-wire system 2": ("Reaction & Agility", 4, 0, 0, 0),
    "NeoElastian": ("Body", 1, 0, 0, 0),                             # Body Shop p.96 (+1 Physical box too)
    "Aggression pack": ("Reaction, Strength, Body", 1, 0, 0, 0),     # Body Shop p.103
    "Catlike reflexes": ("Reaction & Agility", 1, 0, 0, 0),          # Body Shop p.103
    "Cerebellum booster": ("Intuition", 0, 1, 0, 0),                 # Body Shop p.65
    "Cerebellum Booster Enhancer": ("Intuition", 1, 0, 0, 0),        # Body Shop p.98 (+1 rank to the booster, or +1 Intuition alone)
    "Cerebral Booster Enhancer": ("Logic", 1, 0, 0, 0),              # Body Shop p.98
    "Synaptic Booster Acceleration": ("Reaction", 1, 0, 1, 0),       # Body Shop p.98: +1 Reaction and +1 initiative die
    "Daredrenaline II": ("Willpower", 1, 0, 0, 0),                   # Body Shop p.95
    "Bio-Response Override": ("Willpower", 1, 0, 0, 0),              # Body Shop p.85
    "Muscle replacement": ("Strength & Agility", 0, 1, 0, 0),        # Core p.287: both attributes +Rating
}
GEAR = [g_[:4] + (4,) + g_[5:] if g_[0] == "Muscle replacement" else g_ for g_ in GEAR]   # Core p.287 table: Rating 1-4
_NOTE_FIX = {
    # Hack & Slash p.44 commlink upgrades (column W: the commlink)
    "Armorlink": "Commlink upgrade (column W: the commlink): +Rating dice to resist Matrix damage, for it and its PAN; Rating up to the commlink's Device Rating",
    "Securelink": "Commlink upgrade (column W: the commlink): +Rating Firewall against Hack actions; Rating up to its Firewall",
    "Stealthlink": "Commlink upgrade (column W: the commlink): Sleaze = Rating, only to resist Matrix Perception; Rating up to its Data Processing",
             "Custom fitted cyberlimb": "Fitted to a full cyberarm, cyberleg or cybertorso (column W; not primitive or used grade): the limb has your own Strength and Agility instead of 2, and attribute increases go up to +4 over them. Rating = the attribute level it's fitted up to, 2 to the higher of your unaugmented Strength and Agility; 7,000¥ for each point of Strength and Agility above 2, each counted up to the Rating (Body Shop p.44-45)",
             "Suprathyroid gland": "+1 Agility, Body, Reaction and Strength; Lifestyle costs +25% (add it to the lifestyle); eat twice as much (Core p.293)",
             "Enhanced articulation": "+1 Agility; Edge when moving through cramped spaces (Core p.293)",
             "Move-by-wire system 1": "Rating 1: +2 Reaction, +2 Agility, 2 extra Minor Actions for movement; not with other Reaction augmentations; can't be switched off (Body Shop p.42)",
             "Move-by-wire system 2": "Rating 2: +4 Reaction, +4 Agility, 4 extra Minor Actions for movement; not with other Reaction augmentations; can't be switched off (Body Shop p.42)",
             "NeoElastian": "+1 Body and +1 box on the Physical condition monitor (Body Shop p.96). Treatment Time 1 month",
             "Aggression pack": "+1 Reaction, +1 Strength, +1 Body; Edge on intimidation (Body Shop p.103)",
             "Catlike reflexes": "+1 Reaction, +1 Agility; Edge on balancing, falling and landing; not with move-by-wire or other cyber/bioware that modifies Reaction (Body Shop p.103)","Alpha Factor": "Charisma +1; -1 dice pool to all tests that include Magic (Body Shop p.95). Treatment Time 2 months",
             "Genetic Optimization (attribute)": "Raises one Physical or Mental attribute's metatype maximum by 1 (pick it in Skill / contents); "
                                                 "once per attribute, stacks with Exceptional (Body Shop p.95). Treatment Time 2 months",
             "Genetic Optimization (skill)": "Raises one active skill's maximum rating by 1 (pick it in Skill / contents); once per skill, "
                                             "stacks with Aptitude (Body Shop p.95). Treatment Time 2 months"}
# Vehicle mods from the Double Clutch mods chapter (book p.123-144) that the parser missed. Slot costs, hardpoints and stat
# effects are in vmods.py; here: name, rating min/max, Avail (+ per Rating), legality, cost (+ per Rating), page, stats.
_DC_MODS = [
    ("Small hardpoint", 0, 0, 2, 0, "", 800, 0, 124, "Chassis 0.5 slot; holds a small weapon mount, micro/mini-drone rack, small arm"),
    ("Standard hardpoint", 0, 0, 2, 0, "", 1500, 0, 125, "Chassis 1 slot; holds a standard weapon mount, small drone rack, trailer hitch, ram plate, winch"),
    ("Large hardpoint", 0, 0, 3, 0, "", 3000, 0, 125, "Chassis 2 slots; holds a large weapon mount, medium drone rack, fifth wheel"),
    ("Huge hardpoint", 0, 0, 4, 0, "", 8000, 0, 125, "Chassis 3 slots; holds a turreted large weapon mount, large drone rack"),
    # group 1: stat upgrades
    ("Increased Structural Integrity", 1, 99, 4, 0, "", 0, 5000, 125, "Chassis 1 slot per Rating; Body +Rating (Rating up to half the vehicle's Body; doesn't add mod slots)"),
    ("Improved Handling", 1, 2, 5, 0, "", 0, 18000, 125, "Chassis 2 slots per Rating; Handling -Rating on and off road (not below 1)"),
    ("Multi-Terrain Suspension (Static)", 1, 3, 2, 0, "", 0, 2500, 126, "Chassis 0.5 slot per Rating; moves Rating points of off-road Handling to on-road"),
    ("Multi-Terrain Suspension (Active)", 1, 3, 4, 0, "", 0, 4500, 126, "Chassis 1 slot per Rating; like the static version but switchable in play (Minor Action, 2 rounds)"),
    ("Standard Armor", 1, 99, 3, 0, "", 0, 800, 133, "No slots; Armor +Rating, Acceleration -1 per 2 points, Top Speed -10 per point (up to 2 x Body)"),
    ("Milspec Plate", 1, 3, 8, 1, "I", 20000, 10000, 133, "Chassis 2 slots per Rating; reduces attack DV by Rating; Speed Interval -5 x Rating"),
    ("Elemental Hardening", 1, 6, 0, 0, "", 0, 1000, 134, "Chassis 0.5 slot per Rating; resistance to one element (chemical, cold, fire or electricity): one mod per element"),
    ("Improved Acceleration", 1, 2, 3, 0, "", 0, 15000, 134, "Powertrain 1 slot per Rating; Acceleration +30% of base per Rating (rounded up)"),
    ("Nitro Boost", 0, 0, 3, 0, "I", 5000, 0, 134, "Powertrain 2 slots; Minor Action: Acceleration x2 for 1D6 rounds, one die becomes a Wild Die"),
    ("Improved Stability", 1, 3, 3, 0, "", 0, 7000, 137, "Powertrain 2 slots per Rating; Speed Interval penalty -Rating"),
    ("Racing Suspension", 0, 0, 6, 0, "L", 20000, 0, 137, "Powertrain 3 slots; Speed Interval penalty dice capped at Handling; not with improved stability or tuned suspension"),
    ("Tuned Suspension", 0, 0, 4, 0, "", 12000, 0, 137, "Powertrain 1 slot; halves Speed Interval modifiers on-road or off-road (choose)"),
    ("Top Speed Increase", 1, 3, 3, 0, "", 0, 8000, 138, "Powertrain 1 slot per Rating; Top Speed +20% of base per Rating"),
    ("Improved Pilot", 1, 8, 0, 1, "", 0, 5000, 141, "Electronic 1 slot per Rating; Pilot +Rating (max 9)"),
    ("Enhanced Sensors", 1, 8, 0, 1, "", 0, 5000, 142, "Electronic 1 slot per Rating; Sensor +Rating (max 9)"),
    # group 2: rigger and Matrix electronics
    ("Command and Control Comms (C3)", 0, 0, 4, 0, "", 7000, 0, 139, "Electronic 1 slot; a PAN with a C3 unit can protect any number of devices"),
    ("Electronic Control Lockout", 0, 0, 3, 0, "", 1500, 0, 140, "Electronic 0.5 slot; mechanical switch locking out all electronic control (manual only)"),
    ("Integrated Matrix Device", 0, 0, 2, 0, "", 800, 0, 140, "No slots; a commlink, cyberdeck, RCC, etc. built into the vehicle (add the device's own cost)"),
    ("Retrans Unit", 0, 0, 3, 0, "", 7000, 0, 141, "Electronic 1 slot; rebuilds and rebroadcasts signals without accumulated noise"),
    ("Network Sharing Enhancement", 0, 0, 9, 0, "L", 85000, 0, 141, "Electronic 4 slots; the rigged vehicle shares its network like a host"),
    # group 4: hardpoint-attached devices (no slots of their own; need hardpoints) and their add-ons
    ("Small Turreted Weapon Mount", 0, 0, 5, 0, "I", 6500, 0, 142, "Standard hardpoint; SMG or smaller, 360° arc, 100(c) rounds; mounted weapons AR +2"),
    ("Standard Turreted Weapon Mount", 0, 0, 6, 0, "I", 8500, 0, 142, "Large hardpoint; assault rifle or smaller, 360° arc, 250(c) rounds; mounted weapons AR +2"),
    ("Large Turreted Weapon Mount", 0, 0, 7, 0, "I", 12000, 0, 142, "Huge hardpoint; any man-portable weapon, 360° arc, 500(b) rounds; mounted weapons AR +2"),
    ("Drone Rack (Micro/Mini)", 0, 0, 3, 0, "", 1000, 0, 143, "Small hardpoint; 5 micro/mini drones"),
    ("Drone Rack (Small)", 0, 0, 3, 0, "", 2000, 0, 143, "Standard hardpoint; 3 small drones"),
    ("Drone Rack (Medium)", 0, 0, 4, 0, "", 5000, 0, 143, "Large hardpoint; 1 medium drone"),
    ("Drone Rack (Large)", 0, 0, 6, 0, "", 10000, 0, 143, "Huge hardpoint; 1 large drone"),
    ("Expanded Drone Storage (Micro/Mini)", 0, 0, 3, 0, "", 500, 0, 143, "Chassis 0.5 slot; +5 micro/mini drones in a drone rack"),
    ("Expanded Drone Storage (Small)", 0, 0, 3, 0, "", 1000, 0, 143, "Chassis 1 slot; +3 small drones in a drone rack"),
    ("Expanded Drone Storage (Medium)", 0, 0, 4, 0, "", 2000, 0, 143, "Chassis 1 slot; +1 medium drone in a drone rack"),
    ("Expanded Drone Storage (Large)", 0, 0, 4, 0, "", 5000, 0, 143, "Chassis 2 slots; +1 large drone in a drone rack"),
    ("Expanded Ammo Bins", 1, 3, 3, 0, "L", 0, 400, 143, "Chassis 0.5 slot per Rating; doubles a weapon mount's ammo (Rating 1/2/3 = small/standard/large mount)"),
    ("Blow-Away Panels", 1, 4, 2, 0, "I", 0, 100, 143, "No slots; hides a weapon mount until blown away (Rating = hardpoint size, 1 small - 4 huge); Perception (2) to spot"),
    ("Pop-Out Concealment (Small)", 0, 0, 2, 0, "I", 1500, 0, 144, "Chassis 0.5 slot; retractable cover for a small weapon mount; Perception (4) to spot"),
    ("Pop-Out Concealment (Standard)", 0, 0, 3, 0, "I", 3000, 0, 144, "Chassis 1 slot; retractable cover for a standard weapon mount; Perception (4) to spot"),
    ("Pop-Out Concealment (Large)", 0, 0, 3, 0, "I", 4500, 0, 144, "Chassis 2 slots; retractable cover for a large weapon mount; Perception (4) to spot"),
    ("Pop-Out Concealment (Huge)", 0, 0, 4, 0, "I", 6000, 0, 144, "Chassis 3 slots; retractable cover for a huge mount; Perception (4) to spot"),
    ("Mechanical Arm (Small)", 0, 0, 2, 0, "", 2000, 0, 144, "Small hardpoint; Strength 1-2, melee DV 2P"),
    ("Mechanical Arm (Medium)", 0, 0, 2, 0, "", 4000, 0, 144, "Standard hardpoint; Strength 3-5, melee DV 3P"),
    ("Mechanical Arm (Large)", 0, 0, 3, 0, "", 7000, 0, 144, "Large hardpoint; Strength 6-10, melee DV 4P"),
    ("Mechanical Arm (Huge)", 0, 0, 5, 0, "", 11000, 0, 144, "Huge hardpoint; Strength 11-20, melee DV 5P"),
    ("Ram Plate", 1, 99, 3, 0, "L", 0, 250, 144, "Standard hardpoint; Rating = the vehicle's Body (cost Body x 250¥); ramming adds Body to AR, halves the return damage"),
    ("Winch (Rating 1)", 0, 0, 2, 0, "", 750, 0, 144, "Standard hardpoint; ~100 m cable, up to 10 tons"),
    ("Winch (Rating 2)", 0, 0, 4, 0, "", 4000, 0, 144, "Standard hardpoint; gecko-grip/magnetic hook that attaches remotely"),
    ("Gun Ports", 0, 0, 3, 0, "L", 1000, 0, 123, "Chassis 0.5 slot; one passenger can fire out while protected by the vehicle's armor"),
    ("Integrated Cyberarm", 0, 0, 4, 0, "", 15000, 0, 130, "Chassis 1 slot; cyberware-grade arm a jumped-in rigger can use technical skills through"),
    # group 3: seating and cargo (CF mods use free cargo space; the slots in brackets are for a vehicle without the CF)
    ("Cargo Space (CF Mod)", 1, 50, 2, 0, "", 0, 400, 128, "Chassis 1 slot per 2 CF; Rating = CF of cargo space added (for CF mods that don't fit)"),
    ("Increased Seating (CF Mod)", 1, 20, 2, 0, "", 0, 1200, 128, "Rating = seats added: 1 CF each; vehicles only"),
    ("Metahuman Adjustments (pilot seat)", 0, 0, 2, 0, "", 500, 0, 128, "No slots; seat and controls for a dwarf or troll pilot (else -2 penalty); a troll seat takes two"),
    ("Metahuman Adjustments (other seat)", 0, 0, 2, 0, "", 250, 0, 128, "No slots; adjusted passenger seat (half price)"),
    ("Removed Manual Controls", 0, 0, 2, 0, "", 800, 0, 126, "Frees 1 Chassis slot; AR controls only, no unadapted-gear penalty for dwarfs and trolls"),
    ("Smuggling Compartment (CF Mod)", 1, 4, 4, 0, "I", 0, 1000, 129, "Rating = CF used (1-4); Perception threshold 8 - CF to find"),
    ("Rigger Cocoon (CF Mod)", 0, 0, 4, 0, "", 3000, 0, 129, "Uses 1 CF; protection rating 6, Fire Resistance 2, biomonitor, 4 h oxygen; not on drones"),
    ("Valkyrie Module (CF Mod)", 0, 0, 4, 0, "", 3000, 0, 129, "Uses 2 CF; automated ER: rating 6 medkit + Biotech 4 autosoft; passenger vehicles or large drones"),
    ("Portable Facility (CF Mod)", 0, 0, 8, 0, "", 75000, 0, 129, "Uses 50 CF; counts as a Facility for one skill specialization"),
    # group 5: stealth and skin
    ("Realistic Features", 1, 4, 0, 2, "", 0, 0, 132, "Chassis 1 slot per Rating; disguised as a living thing, Perception threshold = Rating; cost Rating x Body x 1,000¥"),
    ("Chameleon Coating", 1, 4, 8, 0, "I", 0, 4500, 138, "Electronic 2 slots; Invisible (Improved) status = Rating, lost in the second speed interval"),
    ("Electrochromic Paint", 0, 0, 2, 0, "", 1500, 0, 138, "Electronic 1 slot; change colour or livery with a Minor Action"),
    # group 6: accessories (no slots); tire sets and shredders are priced by vehicle (drone/bike vs car/truck)
    ("Smoke Projector", 0, 0, 3, 0, "L", 600, 0, 121, "No slots; smoke cloud: Blinded I through it, II inside (+100¥ thermal smoke)"),
    ("Tracking Strip", 0, 0, 3, 0, "", 500, 0, 121, "No slots; road strip that tags the first ten vehicles over it with stealth tags"),
    ("Searchlight", 0, 0, 2, 0, "", 800, 0, 121, "No slots; 3x flashlight range; low-light or thermographic at the same price"),
    ("Spoof Kit", 0, 0, 4, 0, "I", 1500, 0, 122, "No slots; fake vehicle ID transponder and morphing plate"),
    ("Shredders", 0, 0, 4, 0, "I", 0, 0, 122, "No slots; bladed tires: ramming adds Body to AR (half vs vehicles); 600¥ drone/bike, 1,200¥ car/truck"),
    ("Off-Road Tires", 0, 0, 2, 0, "", 0, 0, 121, "No slots; off-road Accel +5, Speed Interval +10 (on-road -5 / -10); 800¥ drone/bike, 1,600¥ car/truck"),
    ("Racing Tires", 0, 0, 2, 0, "", 0, 0, 121, "No slots; on-road Accel +5, Speed Interval +10 (off-road -5 / -10); 500¥ drone/bike, 1,000¥ car/truck"),
    ("Run-Flat Tires", 0, 0, 2, 0, "", 0, 0, 122, "No slots; keep going after a puncture; 400¥ drone/bike, 800¥ car/truck"),
    ("Smart Tires", 0, 0, 4, 0, "", 0, 0, 122, "No slots; switch between off-road and racing modes, self-repairing; 1,200¥ drone/bike, 2,400¥ car/truck"),
    # A: fits the existing checks
    ("Pilot-by-Wire", 1, 2, 6, 0, "L", 0, 24000, 126, "Chassis 3 slots per Rating; Handling -Rating (not below 1); +2 dice to vehicle tests (Rating 2: also +1 Edge), not with a control rig; needs Pilot of at least 2 x Rating; not with improved handling"),
    ("Ceramic Plate", 0, 0, 5, 0, "L", 0, 0, 133, "Chassis 0.25 slot per point of the vehicle's Armor; cost 1,500¥ x Armor; +1 die to Damage Resistance per 4 Armor"),
    ("Medevac Modifications", 0, 0, 5, 0, "", 3500, 0, 125, "Chassis 1 slot; medium and large drones only: carry a passenger (needed for a Valkyrie module on a drone); operating time / 4 while carrying"),
    ("Easy Assembly/Disassembly", 0, 0, 3, 0, "", 2000, 0, 123, "Chassis slots = Body / 3 rounded up (none on microdrones); break down or rebuild: Extended Engineering (Body, 1 min)"),
    ("Powered Breakdown", 1, 4, 6, 0, "L", 0, 1500, 125, "Chassis slots = Body / 2; medium drones and smaller; folds into a disguised shape, Perception threshold Rating + 1"),
    # B: security and safety
    ("Anti-Theft System (Rating 2)", 0, 0, 3, 0, "", 2000, 0, 139, "No slots; owner alert, GPS and camera broadcast, remote lockdown (Rating 1 is standard)"),
    ("Anti-Theft System (Rating 3)", 0, 0, 4, 0, "L", 3500, 0, 139, "Electronic 1 slot; as Rating 2 + triggers a gas dispersal system or zapper"),
    ("Anti-Theft System (Rating 4)", 0, 0, 6, 0, "I", 9000, 0, 139, "Electronic 2 slots; as Rating 3 + remote self-destruct"),
    ("Zapper", 0, 0, 4, 0, "L", 6000, 0, 139, "Electronic 1 slot; 6S(e) to anyone touching the vehicle's skin, Zapped status"),
    ("Zapper Security System", 0, 0, 5, 0, "L", 6000, 0, 130, "Chassis 2 slots; interior zapper: 6S(e) to everyone inside, 4 charges"),
    ("Ejection Seat", 0, 0, 6, 0, "L", 2000, 0, 130, "Chassis 1 slot; ejects one seat and its occupant (needs extra entry/exit points unless open construction)"),
    ("Extra Entry/Exit Points", 0, 0, 4, 0, "", 4000, 0, 123, "Chassis 1 slot; every occupant has an exit whatever the vehicle's state; vehicles only"),
    ("Extreme Environmental Mods", 0, 0, 3, 0, "", 3000, 0, 123, "Chassis 1 slot; protection from one environment (cold, heat, altitude, water pressure...): one mod per environment"),
    ("Life Safety System (Level 1)", 0, 0, 4, 0, "", 0, 0, 131, "Chassis 1 slot; cost Body x 1,000¥; rating 6 chemical protection for occupants"),
    ("Life Safety System (Level 2)", 0, 0, 6, 0, "", 0, 0, 131, "Chassis 2 slots; cost Body x 3,000¥; sealed, 1 hour of air (rating 6 chemical seal)"),
    ("Passenger Protection Systems", 1, 6, 3, 0, "", 0, 2500, 131, "Chassis 0.5 slot per Rating; +Rating to passengers' Damage Resistance against crashes"),
    # C: electronics
    ("xGuide Override", 0, 0, 4, 0, "I", 5000, 0, 141, "Electronic 1 slot; looks normal to xGuide but keeps manual control, can't be shut down remotely, rotating ID"),
    ("Nanomaintenance Repair System", 1, 4, 0, 2, "L", 0, 9000, 141, "Electronic 1 slot per Rating; repairs Rating dice of damage per hour, or +Rating to Repair tests"),
    # D: power and fuel
    ("Improved Economy/Capacity", 1, 3, 2, 0, "", 0, 6000, 135, "Powertrain 1 slot per Rating; operating time +33% of the base (6 h) per Rating"),
    ("Suncell", 0, 0, 2, 0, "", 9500, 0, 135, "Powertrain 1 slot (or Electronic); no operating time used under a clear sun"),
    ("Hydrocarbon Fuel Converter", 0, 0, 5, 0, "", 0, 0, 135, "Powertrain 2 slots; cost Body x 1,500¥; runs on any organic material"),
    ("Gecko Tips (Size Class 1)", 0, 0, 3, 0, "", 1500, 0, 135, "No slots; climb walls and ceilings (fliers can land on them); for size class 1 vehicles"),
    ("Gecko Tips (Size Class 2)", 0, 0, 3, 0, "", 3000, 0, 135, "Powertrain 1 slot; climb walls and ceilings; for size class 2 vehicles"),
    ("Gecko Tips (Size Class 3)", 0, 0, 3, 0, "", 6500, 0, 135, "Powertrain 2 slots; climb walls and ceilings; for size class 3 vehicles"),
    ("Gecko Tips (Size Class 4)", 0, 0, 3, 0, "", 9000, 0, 135, "Powertrain 3 slots; climb walls and ceilings; for size class 4 vehicles"),
    # F: accessories
    ("Emergency Light Bars/Siren", 0, 0, 4, 0, "L", 6000, 0, 120, "No slots; pop-up lights, siren, AR caster and GridGuide spoof chip of an emergency vehicle"),
    ("Distinctive Features", 0, 0, 2, 0, "", 4000, 0, 120, "No slots; +Edge and a Wild Die on Social tests; observers gain Edge to remember it"),
    # trailers and sidecars (p.127): Rating = CF of space; open construction versions half price
    ("Sidecar", 1, 4, 2, 0, "", 0, 1000, 127, "Standard hardpoint on a motorcycle; Rating = CF (1-4); size class 3, Body 1, Armor 0"),
    ("Extra-small trailer", 1, 9, 2, 0, "", 0, 300, 127, "Standard hardpoint; Rating = CF (1-9); size class 4, Body 2, Armor 1"),
    ("Small trailer", 10, 19, 2, 0, "", 0, 250, 127, "Standard hardpoint; Rating = CF (10-19); size class 5, Body 5, Armor 2"),
    ("Medium trailer", 20, 49, 2, 0, "", 0, 200, 127, "Standard hardpoint; Rating = CF (20-49); size class 6, Body 10, Armor 2"),
    ("Large trailer", 50, 99, 2, 0, "", 0, 150, 127, "Standard hardpoint; Rating = CF (50-99); size class 8, Body 15, Armor 3"),
    ("Semi-trailers", 100, 200, 3, 0, "", 0, 100, 127, "Large hardpoint (fifth wheel); Rating = CF (100-200); size class 10, Body 20, Armor 4"),
]
_dc_names = {m_[0] for m_ in _DC_MODS}
GEAR = [g_ for g_ in GEAR if g_[0] not in _dc_names and g_[0] != "Huge Weapon Mount"]   # "Huge Weapon Mount" was the large turreted one (p.142)
GEAR += [(n_, "Vehicle Mod", "Vehicle Mod", lo_, hi_, av_, avr_, lg_, c_, cr_, 0, 0, "", 0, "", 0, 0, 0, 0, st_, "Double Clutch")
         for n_, lo_, hi_, av_, avr_, lg_, c_, cr_, pg_, st_ in _DC_MODS]
# Electromagnetic Shielding (p.130): 0.5 slot, Avail 3(L), 1,000¥ per CF shielded -> Rating = CF
GEAR = [(g_[0], g_[1], g_[2], 1, 99, 3, 0, "L", 0, 1000) + g_[10:19] + ("Chassis 0.5 slot; Faraday cage over part of the cargo area; Rating = CF shielded (1,000¥ per CF)",) + g_[20:]
        if g_[0] == "Electromagnetic Shielding" and g_[1] == "Vehicle Mod" else g_ for g_ in GEAR]
import json as _json
_PAGES = _json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gear_pages.json")))   # made by pages.py
_PAGES["Cybertail, swimming"] = 40          # gear_pages.json had p.148 (a critter page): the audit dropped it as critter ware
GEAR = AUDIT.apply(GEAR, _PAGES)          # audit fixes against the PDFs (audit_fix.py)
# bonus / notes fixes after the audit, which adds items of its own (e.g. the Body Shop transgenics)
GEAR = [g_[:14] + _BONUS_FIX[g_[0]] + g_[19:] if g_[0] in _BONUS_FIX else g_ for g_ in GEAR]
GEAR = [g_[:19] + (_NOTE_FIX[g_[0]],) + g_[20:] if g_[0] in _NOTE_FIX else g_ for g_ in GEAR]
# bone lacing's Defense Rating (Core p.287 table: plastic +1, aluminum +1, titanium +2; user's request, Dec 2026): the parser read none
LACING_DEF = {"Bone lacing (plastic)": 1, "Bone lacing (aluminum)": 1, "Bone lacing (titanium)": 2}
GEAR = [g_[:13] + (LACING_DEF[g_[0]],) + g_[14:] if g_[0] in LACING_DEF else g_ for g_ in GEAR]
# the wrist shield's +4 Defense Rating while deployed (Body Shop p.49): the parser read none
GEAR = [g_[:13] + (4,) + g_[14:19] + ("+4 Defense Rating while deployed (a Minor Action; a Major Action to retract); one per arm; "
                                       "at most two wrist shields (game master's ruling); how many shields count: Advanced options / Gear - Summary, game master's rulings (default 3)",) + g_[20:] if g_[0] == WRIST_SHIELD else g_ for g_ in GEAR]
_PAGES.update(AUDIT.PAGES)
_PAGES.update({m_[0]: m_[8] for m_ in _DC_MODS})
_PAGES.update({g_[0]: p_ for g_, p_ in _HAND_GEAR})
_PAGES["Electromagnetic Shielding"] = 130
GEAR = [g_ + (area_of(g_),) for g_ in GEAR]
GEAR = [g_ + (_PAGES.get(g_[0], ""),) for g_ in GEAR]
GEAR = [g_ + (WS.parse(g_[0], g_[19]) if g_[1] in ("Melee", "Ranged", "Implant Weapon") else ("", "")) for g_ in GEAR]   # DV, AR (weapon_stats.py)
GEAR.sort(key=lambda g_: (AREA_IDX[g_[21]], AREAS[AREA_IDX[g_[21]]][1].index(g_[1]) if g_[1] in AREAS[AREA_IDX[g_[21]]][1] else 0, g_[0].lower()))
# Gear and Gear - Ware tab rows: one sub-header row per area, then its item rows; one continuous block per tab
WARE_AREAS = ("Cyberware", "Cyber Eyeware", "Cyber Earware", "Cyberlimbs", "Bioware", "Geneware", "Nanotech")   # these go on the Gear - Ware tab
def _layout(names, start=12):
    rows, r_ = [], start
    for name, cats, n in AREAS:
        if name in names:
            rows.append((name, r_, r_ + 2, r_ + 1 + n))      # colored bar, column headings, then n item rows
            r_ += n + 2
    return rows, r_ - 1
GF = AF = 12
WEAPON_AREAS = (*AMMO_TYPES, *MT_.TYPES, *RT.TYPES, "Weapon Accessories")   # these go on the Gear - Weapons tab
ARMOR_AREAS = ("Armor", "Armor Accessories")   # Gear - Armor tab
DRUG_AREAS = ("Drugs",)                         # Gear - Drugs tab
VEH_AREAS = (*VEHICLE_TYPES, *DRONE_TYPES, "Designed Vehicles & Drones", "Vehicle & Drone Mods")   # Gear - Vehicles tab: one section per vehicle type / drone size
# one-area tabs: (tab name, area) -- commlinks, electronics, tools, misc and magical gear each get their own tab
EXTRA_TABS = [("Gear - Commlinks", "Commlinks"), ("Gear - Cyberdecks", "Cyberdecks"), ("Gear - Software", "Software"), ("Gear - Electronics", "Electronics"), ("Gear - ID", "ID"), ("Gear - Tools", "Tools"), ("Gear - Misc", "Misc"), ("Gear - Magical", "Magical")]
AF = WF = ARF = DF = VF = 12
GF = 13 + len(EXTRA_TABS)                       # Gear tab starts lower: its totals box (rows 4..) lists every tab
AREA_ROWS_G, GLR = _layout([a[0] for a in AREAS if a[0] not in WARE_AREAS + WEAPON_AREAS + ARMOR_AREAS + DRUG_AREAS + VEH_AREAS + tuple(x_ for t_, x_ in EXTRA_TABS)], GF)
AREA_ROWS_W, WLR = _layout(WEAPON_AREAS)
AREA_ROWS_A, ALR = _layout(WARE_AREAS)
AREA_ROWS_AR, ARLR = _layout(ARMOR_AREAS)
AREA_ROWS_D, DLR = _layout(DRUG_AREAS)
AREA_ROWS_V, VLR = _layout(VEH_AREAS)
VT = VLR + 1
EXTRA = {}                                      # tab name -> (area rows, first, last, totals row)
for _t, _a in EXTRA_TABS:
    _rows, _l = _layout((_a,))
    EXTRA[_t] = (_rows, 12, _l, _l + 1)
GT, AT, WT, ART, DT = GLR + 1, ALR + 1, WLR + 1, ARLR + 1, DLR + 1
assert not AREA_ROWS_G, "every gear area has its own Gear - tab; the Gear - Summary tab holds only budget, lifestyle and totals"
AREA_ROWS = AREA_ROWS_G + AREA_ROWS_AR + AREA_ROWS_W + AREA_ROWS_D + AREA_ROWS_V + sum((v[0] for v in EXTRA.values()), []) + AREA_ROWS_A
# every item tab: (sheet name, first item row, last item row, totals row)
ITEM_TABS = [("Gear - Armor", ARF, ARLR, ART), ("Gear - Weapons", WF, WLR, WT), ("Gear - Drugs", DF, DLR, DT), ("Gear - Vehicles", VF, VLR, VT)] + [(t, v[1], v[2], v[3]) for t, v in EXTRA.items()] + [("Gear - Ware", AF, ALR, AT)]
# quoted sheet names for references to the Gear - tabs
QARM = "'Gear - Armor'"
QWP = "'Gear - Weapons'"
QDRG = "'Gear - Drugs'"
QVEH = "'Gear - Vehicles'"
QWARE = "'Gear - Ware'"
GO_ATTR = "Genetic Optimization (attribute)"
GO_SKILL = "Genetic Optimization (skill)"
def tabs_sum(col):        # e.g. Gear!$J$500+'Gear - Armor'!$J$80+...
    return "+".join(f"{q(n)}!${col}${t}" for n, f, l, t in ITEM_TABS)
def q(n):                 # sheet name as used in a reference ('Gear - Armor' needs quotes)
    return f"'{n}'" if " " in n else n   # (name, header_row, first_row, last_row)
SMARTLINK_ANY = "(" + "+".join(f'COUNTIF({q(n)}!$A${f}:$A${l},"Smartlink (eye)")+COUNTIF({q(n)}!$A${f}:$A${l},"Vision mod: Smartlink")'
                               for n, f, l, t in ITEM_TABS) + ")"     # the character has a smartlink (Core p.285 / p.275)
# Metatypes: core 5 + Companion metavariants/metasapients
_adj = {p[0]: p[1] for p in PRIORITY}
METATYPES = [(m[0],) + m[1:10] + (m[10], m[11], 0) + tuple(_adj[l] if m[0] in META_AT_PRIORITY[l] else "—" for l in "ABCDE") + (m[0], "Core (HK)") for m in METATYPES]
for v in DS.METAVARIANTS:
    METATYPES.append((v[0],) + v[2:11] + (v[11], v[14], v[12]) + tuple(x if x is not None else "—" for x in v[13]) + (v[1], v[15] if len(v) > 15 else "Companion"))
NMT = len(METATYPES)
# split each metatype's racial traits into (name, detail, level) entries, using Qualities names where one exists
RN = 8
_RACIAL_MAP = {"Prehensile Tail": ("Functional Tail (Prehensile)", ""), "Dermal Alteration (Bark)": ("Bark", ""),
               "Low Light Vision": ("Low-Light Vision", ""), "swim movement": ("Swim movement", "")}
def split_racial(s):
    s = re.split(r'\.\s', s)[0]                          # drop trailing notes ("... Bod/Agi/Str max adjusted ...")
    if s.strip() in ("", "None"): return []
    parts, depth, cur = [], 0, ""
    for ch in s:
        depth += (ch == "(") - (ch == ")")
        if ch == "," and depth == 0: parts.append(cur.strip()); cur = ""
        else: cur += ch
    parts.append(cur.strip())
    out = []
    for p in parts:
        if not p: continue
        if p in _RACIAL_MAP: out.append(_RACIAL_MAP[p] + ("",)); continue
        m = re.match(r"^(Built Tough|Armor)\s+(\d+)$", p)
        if m: out.append((m.group(1), "", int(m.group(2)))); continue
        m = re.match(r"^(.*?)\s*\((.+)\)$", p)
        if m and m.group(1) not in ("Functional Tail",):
            out.append((m.group(1).strip(), m.group(2).strip(), "")); continue
        m = re.match(r"^(Movement)\s+(.+)$", p)
        if m: out.append((m.group(1), m.group(2), "")); continue
        out.append((p, "", ""))
    return out[:RN]
_rc = []
for m in METATYPES:
    tr = split_racial(m[11])
    tr += [("", "", "")] * (RN - len(tr))
    _rc.append(tuple(x for t in tr for x in t))
METATYPES = [m + rc + (DS.METAVARIANT_MAGIC_MAX.get(m[0], 6), DS.METATYPE_PAGE.get(m[19], "")) for m, rc in zip(METATYPES, _rc)]
_MT_MAG = CL(21 + 3 * RN)       # Metatypes tab: Magic max column (after the racial columns), then the book page
_MT_PG = CL(22 + 3 * RN)
_area_pos = {}
for g_ in GEAR:
    _area_pos.setdefault(g_[21], len(_area_pos))
GEAR = sorted(GEAR, key=lambda g_: (_area_pos[g_[21]], az_key(g_[0])))     # each area's dropdown reads A-Z
_acc_names = {g_[0] for g_ in GEAR if g_[1] == "Weapon Accessory"}
# Body Shop p.44-45: custom fitting is applied to a full arm, full leg or torso cyberlimb (Core p.289); costs 7,000¥ per
# point of the user's unaugmented Strength and Agility above 2 (same constants in apps/python-qt/sr6/rules.py)
CUSTOM_FIT = "Custom fitted cyberlimb"
CUSTOM_FIT_HOSTS = ["Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Leg (obvious)",
                    "Cyberlimb: Leg (synthetic)", "Cyberlimb: Torso (obvious)", "Cyberlimb: Torso (synthetic)"]
CUSTOM_FIT_COST = 7000
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in CUSTOM_FIT_HOSTS + [CUSTOM_FIT])
# its Rating = the attribute level the limb is fitted up to: 2 to the higher of the user's Strength and Agility (user's choice);
# Rating 0-99 here, bounded per character by the status check; the cost is worked out per character (gear row column I)
GEAR = [g_[:3] + (0, 99) + g_[5:8] + (0, 0) + g_[10:] if g_[0] == CUSTOM_FIT else g_ for g_ in GEAR]
# armor modifications whose Capacity cost is only in their notes (Core p.266; Smooth Operations p.117 fashion accessories: 1)
_ARMOR_MOD_CAP = {"Armor mod: Chemical seal": "[6]", "Armor mod: Chemical protection": "[Rating]", "Armor mod: Cold resistance": "[Rating]",
                  "Armor mod: Electricity resistance": "[Rating]", "Armor mod: Fire resistance": "[Rating]", "Armor mod: Fashion Statement": "[Rating x 2]",
                  "Fashion accessory (standard)": "[1]", "Fashion accessory (specialized)": "[1]"}
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in _ARMOR_MOD_CAP)
GEAR = [g_[:12] + (_ARMOR_MOD_CAP[g_[0]],) + g_[13:] if g_[0] in _ARMOR_MOD_CAP and g_[1] == "Armor Accessory" else g_ for g_ in GEAR]
# worn optics / audio (Core p.274-276): the hosts' Capacity (from their names; a micro-camera has 1) and the enhancements' cost
_SENSOR_CAP = {"Glasses (capacity 4)": "4", "Goggles (capacity 6)": "6", "Contacts (capacity 3)": "3", "Binoculars (capacity 3)": "3",
               "Camera (capacity 6)": "6", "Micro-camera": "1", "Earbuds (capacity 3)": "3", "Headphones (capacity 6)": "6",
               "Vision mod: Low-light vision": "[1]", "Vision mod: Thermographic vision": "[1]", "Vision mod: Vision magnification": "[1]",
               "Vision mod: Smartlink": "[2]", "Vision mod: Vision enhancement": "[2]", "Audio mod: Spatial recognizer": "[2]",
               "Vision mod: Flare compensation": "[1]", "Vision mod: Image link": "[1]", "Vision mod: Ultrasound link": "[1]",
               "Audio mod: Audio enhancement": "[1]", "Audio mod: Select sound filter": "[Rating]"}
assert all(any(g_[0] == n_ and g_[1] == "Misc" for g_ in GEAR) for n_ in _SENSOR_CAP)
GEAR = [g_[:12] + (_SENSOR_CAP[g_[0]],) + g_[13:] if g_[0] in _SENSOR_CAP and g_[1] == "Misc" else g_ for g_ in GEAR]
fit_hosts = ",".join('"' + n_ + '"' for n_ in CUSTOM_FIT_HOSTS)
# arms, legs and their parts are one limb per row with a side (column W: Left / Right) instead of a quantity; skulls, torsos,
# tails and the lower body replacement aren't sided (same list in apps/rust/src/rules.rs)
LIMB_SIDED = ["Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Forearm (obvious)", "Cyberlimb: Forearm (synthetic)",
              "Cyberlimb: Hand (obvious)", "Cyberlimb: Hand (synthetic)", "Cyberlimb: Leg (obvious)", "Cyberlimb: Leg (synthetic)",
              "Cyberlimb: Lower leg (obvious)", "Cyberlimb: Lower leg (synthetic)", "Cyberlimb: Foot (obvious)", "Cyberlimb: Foot (synthetic)",
              "Additional cyberarm, obvious", "Additional cyberarm, synthetic", "Digitigrade leg, obvious", "Digitigrade leg, synthetic",
              "Primitive cyberlimb, forearm", "Primitive cyberlimb, full arm", "Primitive cyberlimb, full leg", "Primitive cyberlimb, lower leg"]
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in LIMB_SIDED)
# one per side / one per character: an arm part (a full arm includes its forearm and hand), a leg part (a full leg includes
# its lower leg and foot) per side; the lower body replacement replaces both legs; one pair of cybereyes and one of cyberears
# (they come as a pair: no quantity). Additional cyberarms are extra arms and aren't counted. Same table in the Rust app (data).
LIMB_GROUP = {**{n_: "arm" for n_ in ["Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Forearm (obvious)", "Cyberlimb: Forearm (synthetic)",
                                     "Cyberlimb: Hand (obvious)", "Cyberlimb: Hand (synthetic)", "Primitive cyberlimb, forearm", "Primitive cyberlimb, full arm"]},
              **{n_: "leg" for n_ in ["Cyberlimb: Leg (obvious)", "Cyberlimb: Leg (synthetic)", "Cyberlimb: Lower leg (obvious)", "Cyberlimb: Lower leg (synthetic)",
                                     "Cyberlimb: Foot (obvious)", "Cyberlimb: Foot (synthetic)", "Digitigrade leg, obvious", "Digitigrade leg, synthetic",
                                     "Primitive cyberlimb, full leg", "Primitive cyberlimb, lower leg"]},
              "Lower body replacement": "lowerbody",
              "Cyberlimb: Torso (obvious)": "torso", "Cyberlimb: Torso (synthetic)": "torso",          # one cybertorso, one cyberskull
              "Cyberlimb: Skull (obvious)": "skull", "Cyberlimb: Skull (synthetic)": "skull",
              **{f"Cybereyes {n_}": "eyes" for n_ in ("1", "2", "3", "4", "5", "5 (expanded)", "6 (expanded)")},
              **{f"Cyberears {n_}": "ears" for n_ in ("1", "2", "3", "4", "5", "5 (expanded)", "6 (expanded)")}}
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in LIMB_GROUP)
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in QTY_ONE), [n_ for n_ in QTY_ONE if not any(g_[0] == n_ for g_ in GEAR)]
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in DR_GROUP), [n_ for n_ in DR_GROUP if not any(g_[0] == n_ for g_ in GEAR)]
# every ware with a Capacity cost has a body-part kind, every ware with Capacity a list of kinds it accepts (cap_parts.py)
_ware_ = [g_ for g_ in GEAR if g_[1] in ("Cyberware", "Bioware", "Cyberlimb", "Implant Weapon")]
_capt_ = lambda g_: "" if g_[12] is None else str(g_[12])
_missing_ = [g_[0] for g_ in _ware_ if (_capt_(g_).startswith("[") or _capt_(g_) == "+Rating") and g_[0] != CUSTOM_FIT and g_[0] not in CAP_KIND]
assert not _missing_, f"cap_parts.CAP_KIND lacks {_missing_}"
_missing_ = [g_[0] for g_ in _ware_ if _capt_(g_).isdigit() and g_[0] not in HOST_ACCEPTS]
assert not _missing_, f"cap_parts.HOST_ACCEPTS lacks {_missing_}"
assert all(any(g_[0] == n_ for g_ in GEAR) for n_ in list(CAP_KIND) + list(HOST_ACCEPTS)) and set(CAP_KIND.values()) <= set(CAP_KIND_LABEL)
sided_names = ",".join('"' + n_ + '"' for n_ in LIMB_SIDED)
assert set(MOUNTS) <= _acc_names, set(MOUNTS) - _acc_names      # every mount entry names a real weapon accessory
_vmod_names = {g_[0] for g_ in GEAR if g_[1] == "Vehicle Mod"}
assert (set(VMOD_SLOTS) | set(VMOD_HARDPOINTS) | VEHICLES_ONLY | set(EXTRA_HARDPOINTS) | BODY_RATED | RATING_MAX_HALF_BODY | RATING_MAX_2X_BODY
        | set(VMOD_EXCLUSIVE) | {x_ for v_ in VMOD_EXCLUSIVE.values() for x_ in v_[0]} | set(STAT_MAX_9) | set(DRONE_AREAS_ALLOWED)
        | set(HOST_PRICED) | set(COST_PER_RATING_BODY) | set(CF_ADD) | set(CF_USE) | set(ALLOWED_AREAS) | set(NEEDS_ON_DRONE)
        | set(NEEDS_ON_DRONE.values()) | set(COST_PER_BODY) | set(COST_PER_ARMOR) | set(HOST_SLOTS) | PILOT_MIN_2X) <= _vmod_names, (set(VMOD_SLOTS) | set(VMOD_HARDPOINTS) | VEHICLES_ONLY) - _vmod_names


FOCI = sorted(g_[0] for g_ in GEAR if g_[1] == "Magical" and g_[2] == "Focus")          # foci: only work for the Awakened
# focus bonding (Core p.154 and the p.153 Magical goods table; user's request, Dec 2026): Karma = Force (the Rating) x this
FOCUS_BOND = {"Enchanting focus": 3, "Metamagic focus": 3, "Power focus": 6, "Qi focus": 2, "Spell focus": 2, "Spirit focus": 2, "Weapon focus": 3}
assert sorted(FOCUS_BOND) == FOCI, FOCI
# mentor spirits: every free power exists (mentors.py)
assert all(m_[7] is None or m_[7][0] in {p_[0] for p_ in ADEPT_POWERS} for m_ in MENTORS)
# knowledge skill prices (user's request, Dec 2026): Polyglot (Companion p.135) languages 2 Karma a pick, Scholastic Mage (Street Wyrd
# p.114, creation only) knowledge skills 2 Karma a pick or 1,000¥ (2,000¥ with In Debt); the free picks go on the dearer ones first
KN_PRICE, KN_CHEAP, KN_NUYEN, KN_NUYEN_DEBT = 3, 2, 1000, 2000
# the sheet counts shields by kind: every hand-held shield has the same Defense, and the wrist shield its own
_HAND_DEF = {g_[13] for g_ in GEAR if g_[0] in DR_GROUP and DR_GROUP[g_[0]][0] == "shield" and g_[0] != WRIST_SHIELD}
assert len(_HAND_DEF) == 1, _HAND_DEF
_HAND_DEF = _HAND_DEF.pop()
_WRIST_DEF = next(g_[13] for g_ in GEAR if g_[0] == WRIST_SHIELD)
assert all(any(q_[0] == n_ for q_ in QUALITIES) for n_ in QUAL_NEEDS), [n_ for n_ in QUAL_NEEDS if not any(q_[0] == n_ for q_ in QUALITIES)]
assert all(any(q_[0] == n_ for q_ in QUALITIES) for n_ in QUAL_DETAIL), [n_ for n_ in QUAL_DETAIL if not any(q_[0] == n_ for q_ in QUALITIES)]
# Metagenic qualities (Companion p.118-130, the positive and negative metagenic qualities): only for a changeling, so only
# with a SURGE collective chosen (user's request, Dec 2026; "No collective" for one that fits none, Jan 2027: was "Random (no collective)")
METAGENIC = sorted(q_[0] for q_ in QUALITIES if q_[5] == "Companion" and isinstance(q_[6], int) and 118 <= q_[6] <= 130)
assert len(METAGENIC) == 96 and "360 Degree Sight" in METAGENIC and not any(n_.startswith("Infected") for n_ in METAGENIC), len(METAGENIC)
METAGENIC_MSG = "Changelings only: choose a SURGE collective (Companion p.117)"
RANDOM_COLL = "No collective"
METAGENIC_CAP = 30          # Companion p.118: a changeling with no collective: metagenic qualities chosen at creation, up to 30 points
METAGENIC_CAP_MSG = "Metagenic qualities at most 30 Karma with no collective (now "
assert any(c_[0] == RANDOM_COLL for c_ in DS.COLLECTIVES)
# the categories of the metagenic qualities (Companion p.118-130 headings), in the book's order (p.118 Random Selection: a D6 picks one of
# the six positive or six negative categories, in this order; user's request, Jan 2027). Hand-checked from the pages; app only.
METAGENIC_CATS = {
    "Positive": {
        "Animal Pelage": ["Camouflage", "Insulating Coat", "Quills"],
        "Beneficial Secretions and Spittle": ["Corrosive Spit", "Defensive Secretion", "Greasy Skin", "Natural Venom"],
        "Complex Traits": ["Arcane Arrester", "Climate Adaptation", "Gills (Air)", "Gills (Freshwater)", "Gills (Saltwater)", "Glamour",
                           "Metagenic (Attribute) Improvement", "Metahuman Traits", "Nasty Vibe", "Photometabolism", "Tough Gut"],
        "Dermal Alterations": ["Bark", "Blubber", "Camouflage (Basic)", "Camouflage (Dynamic)", "Dragon", "Granite", "Rhino", "Thorns"],
        "Metagenic Senses": ["Balance Receptor", "Biosonar", "Broadened Auditory Spectrum", "Electrosense", "Magnetosense", "Manasense",
                             "Thermal Sense", "Underwater Vision", "Vomeronasal Gland"],
        "Metagenic Morphisms": ["360 Degree Sight", "Beak, Raptor", "Beak, Standard", "Bicardiac", "Bone Spikes", "Celerity", "Claws (Digging)",
                                "Claws (Razor)", "Claws (Retractable)", "Elongated Limbs", "Fangs", "Frog Tongue", "Functional Tail (Balance)",
                                "Functional Tail (Paddle)", "Functional Tail (Prehensile)", "Functional Tail (Thagomizer)", "Functional Tail (Whip)",
                                "Functional Wings (Type 1)", "Functional Wings (Type 2)", "Goring Horns", "Keen-Eared", "Larger Tusks",
                                "Marsupial Pouch", "Monkey Paws", "Proboscis", "Satyr Legs", "Setae", "Shiva Arms",
                                "Webbed Digits"],
    },
    "Negative": {
        "Aural Helix Dysmorphia (AHD)": ["Avian", "Canine/Feline", "Cephalopod", "Pachy (Rhino, Elephant, Hippo)"],
        "Biological Dysmorphia": ["Asymmetric Deformity (Picasso/Mild)", "Asymmetric Deformity (Quasimodo/Severe)", "Broad Feet", "Reflective Eyes",
                                  "Third Eye"],
        "Metagenic Anomalies": ["Bioluminescence", "Critter Spook", "Cyclopean Eye", "Mad Eyes", "Mood Hair", "Striking Skin Pigmentation",
                                "Unusual Hair"],
        "Metagenic Defects": ["Impaired", "Neoteny", "Poor Healer", "Progeria", "Symbiosis"],
        "Metagenic Throwbacks": ["Cold-Blooded", "Feathers", "Hairless", "Insectoid Features", "Scales", "Scent Gland", "Stubby Arms", "Vestigial Tail"],
        "Neuropathic Adjusted States (NAS)": ["Berserker", "Neuralgia", "Nocturnal"],
    },
}
METAGENIC_CAT = {q_: c_ for t_ in METAGENIC_CATS.values() for c_, qs_ in t_.items() for q_ in qs_}
assert sorted(METAGENIC_CAT) == METAGENIC and all(len(t_) == 6 for t_ in METAGENIC_CATS.values()), set(METAGENIC) ^ set(METAGENIC_CAT)
FONT = "Times New Roman"
MINSZ = 14
SCALE = 1.45
F = lambda **k: Font(name=FONT, size=max(MINSZ, k.pop("size", MINSZ)), **k)
HDR_FILL = PatternFill("solid", fgColor="1F2A44")
SEC_FILL = PatternFill("solid", fgColor="C0392B")
SUB_FILL = PatternFill("solid", fgColor="D9DEE8")
IN_FILL = PatternFill("solid", fgColor="FFF2CC")
OK_FILL = PatternFill("solid", fgColor="D5F0DC")
BAD_FILL = PatternFill("solid", fgColor="F8D0D0")
thin = Side(style="thin", color="B7BCC6")
BOX = Border(left=thin, right=thin, top=thin, bottom=thin)
CENTER = Alignment(horizontal="center", vertical="center")
WRAP = Alignment(wrap_text=True, vertical="top")

wb = Workbook()

def sheet(name, first=False):
    ws = wb.active if first else wb.create_sheet(name)
    ws.title = name
    ws.sheet_view.showGridLines = False
    return ws

def title(ws, text, sub=None, width=12):
    ws["A1"] = text
    ws["A1"].font = F(size=16, bold=True, color="C0392B")
    if sub:
        ws["A2"] = sub
        ws["A2"].font = F(size=9, italic=True, color="555555")

def section(ws, row, col, text, span):
    c = ws.cell(row=row, column=col, value=text)
    c.font = F(bold=True, color="FFFFFF", size=11)
    for j in range(col, col + span):
        ws.cell(row=row, column=j).fill = SEC_FILL

def header(ws, row, col, labels):
    for j, l in enumerate(labels):
        c = ws.cell(row=row, column=col + j, value=l)
        c.font = F(bold=True, color="FFFFFF")
        c.fill = HDR_FILL
        c.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)
        c.border = BOX

def inp(c, val=None, center=True):
    if val is not None:
        c.value = val
    c.fill = IN_FILL
    c.font = F(color="0000FF")
    c.border = BOX
    if center:
        c.alignment = CENTER

def fx(c, formula, fmt=None, bold=False, center=True):
    c.value = formula
    c.font = F(bold=bold)
    c.border = BOX
    if fmt:
        c.number_format = fmt
    if center:
        c.alignment = CENTER

def link(c, formula, fmt=None, bold=False, center=True):
    fx(c, formula, fmt, bold, center)
    c.font = F(bold=bold, color="008000")

def label(c, text, bold=False):
    c.value = text
    c.font = F(bold=bold)
    c.border = BOX

def dv_list(ws, rng, formula, prompt=None, strict=True):
    dv = DataValidation(type="list", formula1=formula, allow_blank=True)
    dv.error = "Pick a value from the list."
    dv.showErrorMessage = strict          # strict=False: the list is only suggestions, anything typed is accepted
    if prompt:
        dv.prompt = prompt
        dv.showInputMessage = True
    ws.add_data_validation(dv)
    dv.add(rng)

def status_fmt(ws, rng):
    ws.conditional_formatting.add(rng, CellIsRule(operator="equal", formula=['"OK"'], fill=OK_FILL, font=Font(name=FONT, color="1E7B34", bold=True)))
    ws.conditional_formatting.add(rng, FormulaRule(formula=[f'AND({rng.split(":")[0].replace("$","")}<>"OK",{rng.split(":")[0].replace("$","")}<>"")'],
                                                   fill=BAD_FILL, font=Font(name=FONT, color="9C0006", bold=True)))

def widths(ws, d):
    for k, v in d.items():
        ws.column_dimensions[k].width = round(v * SCALE, 1)

# =====================================================================
# Sheet order: Guide, Build, Magic, Gear - Summary and the other Gear - tabs (Armor, Weapons, Drugs, Vehicles, Commlinks, Electronics, Tools, Misc, Magical, Ware), Character Sheet, then data tabs
guide = sheet("Guide", first=True)
B = sheet("Build")
M = sheet("Magic")
G = sheet("Gear - Summary")
ARM = sheet("Gear - Armor")
WP = sheet("Gear - Weapons")
DRG = sheet("Gear - Drugs")
VEH = sheet("Gear - Vehicles")
EXW = {t: sheet(t) for t, a in EXTRA_TABS}
MSC = EXW["Gear - Misc"]
MAGW = EXW["Gear - Magical"]          # foci are bonded in its column E (user's request, Dec 2026)
CML, ELX = EXW["Gear - Commlinks"], EXW["Gear - Electronics"]          # commlinks and the commlink upgrades / hacks (Hack & Slash p.43-44)
COMM_UPG, COMM_HACK = ("Armorlink", "Securelink", "Stealthlink"), ("Agent Box", "Decoy Pod", "Persona Booster")
_cml_l, _elx_l = EXTRA["Gear - Commlinks"][2], EXTRA["Gear - Electronics"][2]
CML_A, CML_DR, CML_DP, CML_FW, CML_C = (f"'Gear - Commlinks'!${c_}$12:${c_}${_cml_l}" for c_ in ("A", "CL", "CM", "CN", "C"))
ELX_A, ELX_B, ELX_W = (f"'Gear - Electronics'!${c_}$12:${c_}${_elx_l}" for c_ in ("A", "B", "W"))          # worn optics / audio and their enhancements (Capacity, Core p.274-276)
# agents (Hack & Slash p.60) on the Software tab run on a cyberdeck (Cyberdecks tab; CL = its Device Rating, a custom deck's Core: its Rating)
# or a commlink hacked into an Agent Box; Software tab CO = how many agents a row holds
DCK, SWT = EXW["Gear - Cyberdecks"], EXW["Gear - Software"]
_dck_l = EXTRA["Gear - Cyberdecks"][2]
DCK_A, DCK_DR, DCK_CS = (f"'Gear - Cyberdecks'!${c_}$12:${c_}${_dck_l}" for c_ in ("A", "CL", "CS"))
# programs (user's request, Dec 2026) run in program slots: a cyberdeck's Programs (a custom deck's Core: its Rating + the internal /
# dedicated program slots, Hack & Slash p.35-38), an RCC's Data Processing (Core p.197), a vehicle / drone's Pilot / 2 rounded up
# (Core p.201); helper columns CS (slots) and CT (used) on the Cyberdecks, Electronics and Vehicles tabs. Software tab: CS = slots a
# program / agent row uses, CU = the Rating a skillsoft puts on its skilljack (Core p.284; a knowsoft has no Rating: 1, our choice)
PROGRAMS = ["Cyberprogram, basic", "Cyberprogram, hacking", "Autosoft"] + [e_[2] for e_ in MG_.MISSING if e_[2].startswith("Cyberprogram: ")]
SKILLSOFTS = ("Activesoft", "Knowsoft", "Linguasoft")
AUTOSOFT_HOST = "Cyberprogram: Autosoft Host"
_swt_l = EXTRA["Gear - Software"][2]
SWT_A, SWT_W, SWT_CS, SWT_CU = (f"'Gear - Software'!${c_}$12:${c_}${_swt_l}" for c_ in ("A", "W", "CS", "CU"))
ELX_CS = f"'Gear - Electronics'!$CS$12:$CS${_elx_l}"
VEH_A, VEH_CS = (f"'Gear - Vehicles'!${c_}${VF}:${c_}${VLR}" for c_ in ("A", "CS"))
DCK_CT, ELX_CT, VEH_CT = f"'Gear - Cyberdecks'!$CT$12:$CT${_dck_l}", f"'Gear - Electronics'!$CT$12:$CT${_elx_l}", f"'Gear - Vehicles'!$CT${VF}:$CT${VLR}"
AU_A, AU_B = (f"'Gear - Ware'!${c_}${AF}:${c_}${ALR}" for c_ in ("A", "B"))
# implants that hold a device (user's request, Dec 2026): a commlink in a commlink implant, a cyberdeck in a cyberdeck implant
# (Core p.283-284), an RCC in RCC headware (Double Clutch p.145), a medkit in a built-in medkit (Body Shop p.44). The device row
# names its implant in column W (blank = just carried); helper column CW on the device's tab = its quantity while it names one.
# An implant needs one device and holds only one; the grade prices the implant only (user's choices)
IMPLANT_DEV = {"Commlink implant": ("commlink", "Gear - Commlinks"), "Cyberdeck implant": ("cyberdeck", "Gear - Cyberdecks"),
               "RCC headware": ("RCC", "Gear - Electronics"), "Built-in medkit": ("medkit", "Gear - Misc")}
_trng = lambda t_, c_: f"'{t_}'!${c_}${EXTRA[t_][1]}:${c_}${EXTRA[t_][2]}"
AU = sheet("Gear - Ware")
CS = sheet("Character Sheet")
CR = sheet("Career")
KAR = sheet("Career - Karma Log")
NUY = sheet("Career - Nuyen Log")
LS = sheet("Lists")
PR = sheet("Priority")
MT = sheet("Metatypes")
SK = sheet("Skills")
QL = sheet("Qualities")
SP = sheet("Spells")
AP = sheet("AdeptPowers")
CF = sheet("ComplexForms")
MAS = sheet("MartialArts")
GL = sheet("GearList")
INCS = sheet("Incompatible")

# ---------------------------- DATA TABS -------------------------------
def table(ws, headers, rows, w=None, note=None):
    title(ws, ws.title, note)
    header(ws, 3, 1, headers)
    for i, r in enumerate(rows):
        for j, v in enumerate(r):
            c = ws.cell(row=4 + i, column=1 + j, value=v)
            c.font = F()
            c.border = BOX
    ws.freeze_panes = "B4"
    if w:
        widths(ws, w)
    return 4, 3 + len(rows)

src_note = f"Source: Shadowrun: Sixth World Core Rulebook (City Edition: Hong Kong). Data tab: edit with care; the Build tabs look values up here."

# Lists
title(LS, "Lists", "Dropdown sources.")
lists = {
    "A": ("Priority", ["A", "B", "C", "D", "E"]),
    "B": ("Metatype", [m[0] for m in METATYPES]),
    "C": ("Magic type", MAGIC_TYPES),
    "D": ("Grade", [g_[0] for g_ in GRADES]),
    # Unified Magic Theory (Deus ex Arcana p.99): the magician picks Charisma or Logic as the tradition attribute
    "E": ("Tradition", ["Hermetic (Logic)", "Shamanic (Charisma)", "Unified Magic Theory (Charisma)", "Unified Magic Theory (Logic)"]),
    # language levels (Core p.99): each level past the first costs one more knowledge pick (p.67)
    "F": ("Knowledge type", ["Knowledge", "Language", "Language (Specialist)", "Language (Expert)", "Native Language"]),
    "G": ("Spec paid with", ["Points", "Karma"]),
    "H": ("Yes/No", ["Yes", "No"]),
    "I": ("Lifestyle", [l[0] for l in sorted(LIFESTYLES, key=lambda l: l[1])]),     # cheapest first
    "J": ("Attribute", ATTRS),
    "K": ("Method", ["Priority", "Sum-to-Ten", "Point Buy"]),
}
LR = {}
for col, (h, vals) in lists.items():
    header(LS, 3, ord(col) - 64, [h])
    if h not in ("Attribute", "Lifestyle", "Grade", "Metatype", "Magic type", "Method", "Yes/No", "Spec paid with", "Knowledge type"):
        vals = sorted(vals, key=az_key)          # dropdowns read A-Z (these keep their order; lifestyles cheapest first)
    for i, v in enumerate(vals):
        LS[f"{col}{4+i}"] = v
        LS[f"{col}{4+i}"].font = F()
    LR[h] = f"Lists!${col}$4:${col}${3+len(vals)}"
widths(LS, {c: 20 for c in lists})
# Grade table with multipliers
header(LS, 3, 12, ["Grade", "Essence x", "Cost x", "Avail +"])
for i, gr in enumerate(GRADES):
    for j, v in enumerate(gr):
        LS.cell(row=4 + i, column=12 + j, value=v).font = F()
GRADE_T = "Lists!$L$4:$O$8"
header(LS, 3, 17, ["Lifestyle", "Nuyen / month"])
for i, (n, c) in enumerate(LIFESTYLES):
    LS.cell(row=4 + i, column=17, value=n).font = F()
    LS.cell(row=4 + i, column=18, value=c).font = F()
    LS.cell(row=4 + i, column=18).number_format = '#,##0"¥"'
LIFE_T = f"Lists!$Q$4:$R${3+len(LIFESTYLES)}"
widths(LS, {"L": 14, "M": 11, "N": 9, "O": 9, "Q": 14, "R": 14})

# Priority
title(PR, "Priority", src_note + " Priority Table p.64.")
header(PR, 3, 1, ["Priority", "Adjustment Pts", "Attribute Pts", "Skill Pts", "Resources (¥)", "Full Magician", "Aspected Magician", "Mystic Adept", "Adept", "Technomancer", "Mundane"])
for i, r in enumerate(PRIORITY):
    vals = list(r) + [0 if r[0] == "E" else None]
    for j, v in enumerate(vals):
        c = PR.cell(row=4 + i, column=1 + j, value=v if v is not None else "—")
        c.font = F(); c.border = BOX; c.alignment = CENTER
    PR.cell(row=4 + i, column=5).number_format = '#,##0"¥"'
PR["A11"] = "Metatype adjustment points per priority (incl. metavariants) are on the Metatypes tab, columns N-R."
PR["A11"].font = F(italic=True)
widths(PR, {"A": 14, "B": 14, "C": 13, "D": 10, "E": 14, "F": 14, "G": 16, "H": 13, "I": 9, "J": 14, "K": 10})
PRIO_ROWS = "Priority!$A$4:$A$8"
PRIO_MAGIC_HDR = "Priority!$F$3:$K$3"
PRIO_MAGIC = "Priority!$F$4:$K$8"

# Metatypes
table(MT, ["Metatype", "Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma", "Edge", "Built Tough",
          "Racial qualities", "Karma cost", "A", "B", "C", "D", "E", "Base metatype", "Source"]
          + [f"Racial {k} {p}" for k in range(1, RN + 1) for p in ("name", "detail", "level")] + ["Magic max", "Page"],
      METATYPES, {"A": 22, "L": 60, "M": 10, "S": 14, "T": 12},
      src_note + " Metatype maxima (Core p.64); metavariants & metasapients (Companion p.90-91, Vazimbia Deus ex Arcana p.152). N-R = adjustment points at Priority A-E (— = not available).")
META_T = f"Metatypes!$A$4:$T${3+NMT}"
META_HDR = "Metatypes!$A$3:$T$3"
MT_A = f"Metatypes!$A$4:$A${3+NMT}"

# Skills
sk_rows = []
for s in SKILLS:
    specs = s[5] + [""] * (9 - len(s[5]))
    sk_rows.append([s[0], s[1], s[2], s[3], s[4]] + specs)
table(SK, ["Skill", "Linked Attribute", "Secondary", "Untrained?", "Requires"] + [f"Spec {i}" for i in range(1, 10)], sk_rows,
      {"A": 16, "B": 15, "C": 12, "D": 10, "E": 9, **{CL(c): 18 for c in range(6, 15)}},
      src_note + " Skills p.92-98. Requires: MAG = magician, AST = astral access, RES = technomancer.")
SK_T = "Skills!$A$4:$N$22"

# Qualities
table(QL, ["Quality", "Type", "Karma per level", "Max level", "Notes", "Source", "Page", "Game Effect"], QUALITIES,
      {"A": 34, "B": 10, "C": 14, "D": 10, "E": 40, "F": 14, "G": 8, "H": 120},
      src_note + " Qualities p.70-81. Positive = Karma cost; Negative = Karma bonus.")
QL_N = f"Qualities!$A$4:$A${3+len(QUALITIES)}"
NPOS = sum(1 for q in QUALITIES if q[1] == "Positive")
QL_POS = f"Qualities!$A$4:$A${3+NPOS}"
QL_NEG = f"Qualities!$A${4+NPOS}:$A${3+len(QUALITIES)}"
QL_T = f"Qualities!$A$4:$E${3+len(QUALITIES)}"

# Spells
table(SP, ["Spell", "Category", "Subtype", "Type", "Range", "Duration", "Drain (DV)", "Damage", "Source"], SPELLS,
      {"A": 24, "B": 14, "C": 24, "D": 7, "E": 10, "F": 10, "G": 11, "H": 12, "I": 14},
      src_note + " Spells p.130-151. Type P = physical, M = mana. Duration I/S/P/L = instant/sustained/permanent/limited.")
SP_N = f"Spells!$A$4:$A${3+len(SPELLS)}"
SP_T = f"Spells!$A$4:$H${3+len(SPELLS)}"

# Adept powers
table(AP, ["Power", "PP per level", "Max level", "Bonus attribute", "Bonus per level", "Init dice per level", "Source", "Page"], ADEPT_POWERS,
      {"A": 36, "B": 13, "C": 10, "D": 16, "E": 15, "F": 17, "G": 14},
      src_note + " Adept powers p.157-158. Bonus attribute DETAIL = the attribute typed in the Detail column on the Magic tab.")
AP_N = f"AdeptPowers!$A$4:$A${3+len(ADEPT_POWERS)}"
AP_T = f"AdeptPowers!$A$4:$F${3+len(ADEPT_POWERS)}"

# Complex forms
table(CF, ["Complex form", "Fade value", "Duration", "Source"], COMPLEX_FORMS, {"A": 30, "B": 14, "C": 10, "D": 14},
      src_note + " Complex forms p.190-193.")
CF_N = f"ComplexForms!$A$4:$A${3+len(COMPLEX_FORMS)}"
CF_T = f"ComplexForms!$A$4:$C${3+len(COMPLEX_FORMS)}"

# Martial arts
table(MAS, ["Style", "Categories", "Signature technique", "Source"], DS.MARTIAL_ARTS, {"A": 34, "B": 30, "C": 32, "D": 14},
      src_note + f" Martial arts: Firing Squad p.97-103, Deadly Arts p.48. New style {DS.MA_STYLE_KARMA} Karma (includes signature technique), each further technique {DS.MA_TECH_KARMA} Karma.")

# Gear list
GH = ["Item", "Category", "Subcategory", "Rating min", "Rating max", "Avail base", "Avail per rating", "Legality", "Cost base (¥)", "Cost per rating (¥)",
      "Essence base", "Essence per rating", "Capacity", "Defense bonus", "Bonus attribute", "Bonus base", "Bonus per rating", "Init dice base", "Init dice per rating", "Stats / notes", "Source", "Gear area", "Page", "DV", "AR"]
table(GL, GH, GEAR, {"A": 40, "B": 15, "C": 22, "T": 60, "U": 14, "V": 20, "W": 8, "X": 16, "Y": 30, **{CL(c): 11 for c in range(4, 20)}},
      src_note + " Gear p.244-296. Cost = base + per-rating x Rating; ware grade multipliers are on the Lists tab.")
for r in range(4, 4 + len(GEAR)):
    GL.cell(row=r, column=9).number_format = '#,##0'
    GL.cell(row=r, column=10).number_format = '#,##0'
NG = 3 + len(GEAR)
GL_N = f"GearList!$A$4:$A${NG}"
AREA_DV = {}
for i, (name, cats, n) in enumerate(AREAS):
    idx = [k for k, g_ in enumerate(GEAR) if g_[21] == name]
    AREA_DV[name] = f"GearList!$A${4+min(idx)}:$A${4+max(idx)}"
INJ_EXTRA = ["Antidote patch", "Chem patch", "Trauma patch"]          # non-Drugs items that may also be loaded into an auto-injector (treated as a drug)
W_LIST = ["Left", "Right"] + [s[0] for s in SKILLS] + list(ATTRS) + sorted(set([g_[0] for g_ in GEAR if g_[21] == "Drugs"] + INJ_EXTRA), key=az_key)   # skills, attributes (Genetic Optimization), drugs
header(LS, 3, 20, ["Skill / contents"])
for i, v in enumerate(W_LIST):
    LS[f"T{4+i}"] = v; LS[f"T{4+i}"].font = F()
LS.column_dimensions["T"].width = 26
LR["Skill / contents"] = f"Lists!$T$4:$T${3+len(W_LIST)}"
header(LS, 3, 22, ["Accessory", "Mount"])          # weapon accessory mounts (mounts.py)
for i, (k_, v_) in enumerate(sorted(MOUNTS.items())):
    LS[f"V{4+i}"] = k_; LS[f"W{4+i}"] = v_
    LS[f"V{4+i}"].font = F(); LS[f"W{4+i}"].font = F()
LS.column_dimensions["V"].width = 32; LS.column_dimensions["W"].width = 14
MOUNT_T = f"Lists!$V$4:$W${3+len(MOUNTS)}"
# vehicle mod slots / hardpoints (vmods.py) for the Vehicles tab checks
header(LS, 3, 29, ["Vehicle mod", "Slot category", "Slots", "Slots per Rating"])
for i, (k_, (c_, n_, r_)) in enumerate(sorted(VMOD_SLOTS.items())):
    LS[f"AC{4+i}"], LS[f"AD{4+i}"], LS[f"AE{4+i}"], LS[f"AF{4+i}"] = k_, c_, n_, r_
VMOD_T = f"Lists!$AC$4:$AF${3+len(VMOD_SLOTS)}"
header(LS, 3, 34, ["Vehicle mod", "Hardpoints"])
for i, (k_, v_) in enumerate(sorted(VMOD_HARDPOINTS.items())):
    LS[f"AH{4+i}"], LS[f"AI{4+i}"] = k_, v_
HP_T = f"Lists!$AH$4:$AI${3+len(VMOD_HARDPOINTS)}"
header(LS, 3, 37, ["Extra hardpoint", "Adds"])
for i, (k_, v_) in enumerate(sorted(EXTRA_HARDPOINTS.items())):
    LS[f"AK{4+i}"], LS[f"AL{4+i}"] = k_, v_
LS.column_dimensions["AK"].width = 22
EXHP_T = f"Lists!$AK$4:$AL${3+len(EXTRA_HARDPOINTS)}"
header(LS, 3, 40, ["Rating = vehicle Body"])
for i, k_ in enumerate(sorted(BODY_RATED)):
    LS[f"AN{4+i}"] = k_
LS.column_dimensions["AN"].width = 32
BODYR_T = f"Lists!$AN$4:$AN${3+len(BODY_RATED)}"
header(LS, 3, 42, ["Priced by vehicle", "Drone / bike", "Car / truck"])
for i, (k_, (lo_, hi_)) in enumerate(sorted(HOST_PRICED.items())):
    LS[f"AP{4+i}"], LS[f"AQ{4+i}"], LS[f"AR{4+i}"] = k_, lo_, hi_
LS.column_dimensions["AP"].width = 22
HPRICE_T = f"Lists!$AP$4:$AR${3+len(HOST_PRICED)}"
header(LS, 3, 46, ["CF mod", "CF", "CF per Rating"])
for i, (k_, (b_, p_)) in enumerate(sorted(CF_USE.items())):
    LS[f"AT{4+i}"], LS[f"AU{4+i}"], LS[f"AV{4+i}"] = k_, b_, p_
LS.column_dimensions["AT"].width = 32
CFUSE_T = f"Lists!$AT$4:$AV${3+len(CF_USE)}"
CFUSE_N = f"Lists!$AT$4:$AT${3+len(CF_USE)}"
for c_ in ("AC", "AH"):
    LS.column_dimensions[c_].width = 34
# A-Z copies of the spell / adept power / complex form names for the Magic tab dropdowns (the data tabs keep book order)
for col_, h_, names_ in (("Y", "Spells A-Z", [x_[0] for x_ in SPELLS]), ("Z", "Adept powers A-Z", [x_[0] for x_ in ADEPT_POWERS]),
                         ("AA", "Complex forms A-Z", [x_[0] for x_ in COMPLEX_FORMS])):
    LS[f"{col_}3"] = h_
    for i, v in enumerate(sorted(names_, key=az_key)):
        LS[f"{col_}{4+i}"] = v; LS[f"{col_}{4+i}"].font = F()
    LS.column_dimensions[col_].width = 30
    LR[h_] = f"Lists!${col_}$4:${col_}${3+len(names_)}"
# suggested knowledge skills, then languages (Core p.99; data.py) -> Build tab knowledge names (suggestions only)
LS["AX3"] = "Knowledge suggestions"
LS["AY3"] = "Language suggestions"
# knowledge skill name suggestions (AX, A-Z) and languages (AY): a Knowledge row offers only the first, a language row the second
for i, v in enumerate(sorted(KNOWLEDGE_SUGGESTIONS, key=lambda v: v.lower().replace("[", "").replace("]", ""))):
    LS[f"AX{4+i}"] = v; LS[f"AX{4+i}"].font = F()
for i, v in enumerate(sorted(LANGUAGE_SUGGESTIONS, key=lambda v: v.lower())):          # A-Z
    LS[f"AY{4+i}"] = v; LS[f"AY{4+i}"].font = F()
LS.column_dimensions["AX"].width = 26
LS.column_dimensions["AY"].width = 18
LR["Knowledge suggestions"] = f"Lists!$AX$4:$AX${3+len(KNOWLEDGE_SUGGESTIONS)}"
LR["Language suggestions"] = f"Lists!$AY$4:$AY${3+len(LANGUAGE_SUGGESTIONS)}"
# arms / legs that take a side (Left / Right) instead of a quantity
LS["AZ3"] = "Sided limbs"
for i, v in enumerate(LIMB_SIDED):
    LS[f"AZ{4+i}"] = v; LS[f"AZ{4+i}"].font = F()
LS.column_dimensions["AZ"].width = 30
LR["Sided limbs"] = f"Lists!$AZ$4:$AZ${3+len(LIMB_SIDED)}"
# Capacity: BA-BC item / its kind / where it goes; BE-BF host / the kinds it accepts ("|eye|any|")
LS["BA3"], LS["BB3"], LS["BC3"], LS["BE3"], LS["BF3"] = "Capacity item", "Kind", "Goes in", "Capacity host", "Accepts"
for i, (k_, v_) in enumerate(sorted(CAP_KIND.items())):
    LS[f"BA{4+i}"], LS[f"BB{4+i}"], LS[f"BC{4+i}"] = k_, v_, CAP_KIND_LABEL[v_]
for i, (k_, v_) in enumerate(sorted(HOST_ACCEPTS.items())):
    LS[f"BE{4+i}"], LS[f"BF{4+i}"] = k_, "|" + "|".join(v_) + "|"
CAPKIND_T = f"Lists!$BA$4:$BC${3+len(CAP_KIND)}"
HOSTACC_T = f"Lists!$BE$4:$BF${3+len(HOST_ACCEPTS)}"
# BH-BI: limbs per side / eyes and ears per character (LIMB_GROUP)
LS["BH3"], LS["BI3"] = "Limb / pair", "Group"
for i, (k_, v_) in enumerate(sorted(LIMB_GROUP.items())):
    LS[f"BH{4+i}"], LS[f"BI{4+i}"] = k_, v_
LIMBGRP_T = f"Lists!$BH$4:$BI${3+len(LIMB_GROUP)}"
# BK: gear whose quantity is always 1 (qty_one.py)
LS["BK3"] = "Quantity always 1"
for i, v in enumerate(sorted(QTY_ONE)):
    LS[f"BK{4+i}"] = v
LS.column_dimensions["BK"].width = 30
QTY1_RNG = f"Lists!$BK$4:$BK${3+len(QTY_ONE)}"
# BM-BO: gear adding to Defense Rating, one per group worn (DR_GROUP)
LS["BM3"], LS["BN3"], LS["BO3"], LS["BP3"] = "Adds to DR", "Group", "Only one", "Max"
for i, (k_, v_) in enumerate(sorted(DR_GROUP.items())):
    LS[f"BM{4+i}"], LS[f"BN{4+i}"], LS[f"BO{4+i}"], LS[f"BP{4+i}"] = k_, v_[0], v_[1], v_[2]
DRGRP_T = f"Lists!$BM$4:$BP${3+len(DR_GROUP)}"
# BR-BS: qualities only for magic users / technomancers (QUAL_NEEDS); BU: foci (only work for the Awakened)
LS["BR3"], LS["BS3"] = "Quality needs", "Kind"
for i, (k_, v_) in enumerate(sorted(QUAL_NEEDS.items())):
    LS[f"BR{4+i}"], LS[f"BS{4+i}"] = k_, v_
QNEED_T = f"Lists!$BR$4:$BS${3+len(QUAL_NEEDS)}"
LS["BV3"] = "Metagenic"          # BV: metagenic qualities (only with a SURGE collective)
for i, v in enumerate(METAGENIC):
    LS[f"BV{4+i}"] = v
METAG_RNG = f"Lists!$BV$4:$BV${3+len(METAGENIC)}"
LS["BU3"] = "Foci"
for i, v in enumerate(FOCI):
    LS[f"BU{4+i}"] = v
FOCI_RNG = f"Lists!$BU$4:$BU${3+len(FOCI)}"
# DA-DD: metamagics A-Z (name, who may learn it, Yes = may be learned again, source and page)
LS["DA3"], LS["DB3"], LS["DC3"], LS["DD3"] = "Metamagics A-Z", "Who", "Again?", "Source"
for i, m_ in enumerate(sorted(METAMAGICS, key=lambda m: m[0].lower())):
    LS[f"DA{4+i}"], LS[f"DB{4+i}"], LS[f"DC{4+i}"], LS[f"DD{4+i}"] = m_[0], m_[1], "Yes" if m_[4] else "No", f"{m_[2]} p.{m_[3]}"
# DE-DF: what an echo needs learned first (Hack & Slash p.67-69)
LS["DE3"], LS["DF3"] = "Needs", "Needs (2)"
for i, m_ in enumerate(sorted(METAMAGICS, key=lambda m: m[0].lower())):
    for j_, nd_ in enumerate(METAMAGIC_NEEDS.get(m_[0], [])):
        LS.cell(row=4 + i, column=109 + j_, value=nd_)
LR["Metamagics A-Z"] = f"Lists!$DA$4:$DA${3+len(METAMAGICS)}"
MM_T = f"Lists!$DA$4:$DF${3+len(METAMAGICS)}"
# DG-DK: mentor spirits A-Z (mentors.py): name, free adept power, levels / rows free, details allowed ("|Con|Influence|", blank = any),
# knowledge picks given (Snake)
LS["DG3"], LS["DH3"], LS["DI3"], LS["DJ3"], LS["DK3"] = "Mentor spirits", "Free power", "Free levels", "Details", "Knowledge picks"
for i, m_ in enumerate(sorted(MENTORS, key=lambda m: m[0].lower())):
    LS[f"DG{4+i}"] = m_[0]
    if m_[7]:
        LS[f"DH{4+i}"], LS[f"DI{4+i}"] = m_[7][0], m_[7][1]
        if m_[7][2]: LS[f"DJ{4+i}"] = "|" + "|".join(m_[7][2]) + "|"
    LS[f"DK{4+i}"] = MENTOR_KNOW.get(m_[0], 0)
# DL-DM: focus bonding multipliers (Core p.153 table)
LS["DL3"], LS["DM3"] = "Focus", "Bonding Karma per Force"
for i, (k_, v_) in enumerate(sorted(FOCUS_BOND.items())):
    LS[f"DL{4+i}"], LS[f"DM{4+i}"] = k_, v_
BOND_T = f"Lists!$DL$4:$DM${3+len(FOCUS_BOND)}"
LR["Mentor spirits"] = f"Lists!$DG$4:$DG${3+len(MENTORS)}"
MEN_T = f"Lists!$DG$4:$DK${3+len(MENTORS)}"
# SURGE collectives (Sixth World Companion p.117): BW name, BX Karma, BY usual metatypes, BZ region, then (quality, detail, level)
# for each of its qualities from CA on
LS["BW3"], LS["BX3"], LS["BY3"], LS["BZ3"] = "SURGE collective", "Karma", "Usual metatypes", "Region"
NCOL = len(DS.COLLECTIVES)
for i, (cn, creg, ck, cus, cq) in enumerate(sorted(DS.COLLECTIVES, key=lambda c: c[0].lower())):          # A-Z
    LS[f"BW{4+i}"], LS[f"BX{4+i}"], LS[f"BY{4+i}"], LS[f"BZ{4+i}"] = cn, ck, cus, creg
    for k, (qn, qd, ql) in enumerate(cq):
        for j, v in enumerate((qn, qd, ql)):
            if v != "": LS.cell(row=4 + i, column=79 + 3 * k + j, value=v)
    assert all(q[0] in {x[0] for x in QUALITIES} for q in cq), cn
LR["SURGE collective"] = f"Lists!$BW$4:$BW${3+NCOL}"
COL_A = LR["SURGE collective"]
COLL = "$K$8"          # Build: the chosen SURGE collective
def COL_LOOK(col):          # the chosen collective's value in a Lists column
    return f'IFERROR(INDEX(Lists!${col}$4:${col}${3+NCOL},MATCH(Build!{COLL},{COL_A},0)),"")'
INJ_DOSES = {"Auto-injector": 1, "Expanded reservoir (auto-injector)": 5, "Killswitch (1 dose)": 1}   # Body Shop p.39
def GLC(col):  # column range in GearList
    return f"GearList!${col}$4:${col}${NG}"

# ------------------------------ BUILD ---------------------------------
title(B, "Shadowrun 6E Character Builder: Build",
      "Yellow cells with blue text are inputs. Everything else is calculated. Work top to bottom, then fill the Magic tab, the Gear - Summary tab and the other Gear - tabs. Checks are in column Q.")
widths(B, {"A": 27, "B": 13, "C": 12, "D": 12, "E": 10, "F": 11, "G": 11, "H": 11, "I": 10, "J": 10, "K": 10, "L": 11, "M": 11, "N": 26,
           "O": 3, "P": 36, "Q": 16, "R": 14})

# Identity
section(B, 4, 1, "1. IDENTITY", 4)
idf = [("Character name", 5), ("Player", 6), ("Concept / role", 7), ("Metatype", 8), ("Magic / Resonance type", 9), ("Creation method", 10)]
for t, r in idf:
    label(B.cell(row=r, column=1), t, bold=True)
    B.merge_cells(start_row=r, start_column=2, end_row=r, end_column=4)
    inp(B.cell(row=r, column=2), center=False)
for c in ("C", "D"):
    for r in range(5, 11):
        B[f"{c}{r}"].border = BOX
dv_list(B, "B8", "=" + LR["Metatype"])
dv_list(B, "B9", "=" + LR["Magic type"])
dv_list(B, "B10", "=" + LR["Method"], prompt="Priority (Core p.62), Sum-to-Ten or Point Buy (Sixth World Companion p.27-30). Blank = Priority.")
# optional personal details beside the identity block (row 8 stays free: the metatype's racial text in E8 runs into it)
PERSONAL = [("Real name", 5), ("Gender", 6), ("Age", 7), ("Size (height)", 9), ("Weight", 10)]
for t, r in PERSONAL:
    label(B.cell(row=r, column=9), t, bold=True)
    B.merge_cells(start_row=r, start_column=9, end_row=r, end_column=10)
    B.merge_cells(start_row=r, start_column=11, end_row=r, end_column=13)
    inp(B.cell(row=r, column=11), center=False)
    for c in ("L", "M"):
        B[f"{c}{r}"].border = BOX
B["I4"] = "Optional"; B["I4"].font = F(italic=True, size=9)
# SURGE collective (Sixth World Companion p.117; Missions Guide v2.4 p.56): chosen with the metatype, costs its Karma, its
# qualities are racial rows
label(B["I8"], "SURGE collective", bold=True)
B.merge_cells("I8:J8"); B.merge_cells("K8:M8")
inp(B["K8"], center=False)
for c in ("L", "M"): B[f"{c}8"].border = BOX
dv_list(B, "K8", "=" + LR["SURGE collective"], prompt="SURGE collective (Sixth World Companion p.117): a changeling's set of metagenic qualities, "
        "added as racial qualities for its Karma. Usually seen in the metatypes listed with it, but not limited to them. Blank = none.")
META, MTYPE = "$B$8", "$B$9"
PB = '$B$10="Point Buy"'
STT = '$B$10="Sum-to-Ten"'
fx(B["E8"], f'=IFERROR(INDEX({META_T},MATCH($B$8,{MT_A},0),12),"")', center=False)
B["E8"].font = F(italic=True, size=9); B["E8"].border = Border()

# Priorities / Sum-to-Ten / Point Buy
section(B, 11, 1, "2. PRIORITIES  (Priority: each letter once · Sum-to-Ten: letters cost E0 D1 C2 B3 A4, total 10 · Point Buy: use columns E-G, 100 CP)", 7)
header(B, 12, 1, ["Category", "Priority", "Gives", "Status", "Point Buy: bought", "CP", "Point Buy max"])
cats = ["Attributes (points)", "Metatype (adjustment pts)", "Skills (points)", "Magic / Resonance (rating)", "Resources (nuyen)"]
PROW = {}
for i, cname in enumerate(cats):
    r = 13 + i
    PROW[cname] = r
    label(B.cell(row=r, column=1), cname, bold=True)
    inp(B.cell(row=r, column=2))
dv_list(B, "B13:B17", "=" + LR["Priority"])
r_att, r_meta, r_sk, r_mag, r_res = 13, 14, 15, 16, 17
AWK = f'AND({MTYPE}<>"",{MTYPE}<>"Mundane")'
fx(B[f"C{r_meta}"], f'=IF({PB},1+N(E{r_meta}),IFERROR(INDEX(Metatypes!$N$4:$R${3+NMT},MATCH($B$8,{MT_A},0),MATCH(B{r_meta},Metatypes!$N$3:$R$3,0)),"—"))')
fx(B[f"C{r_att}"], f'=IF({PB},4+N(E{r_att}),IFERROR(INDEX(Priority!$C$4:$C$8,MATCH(B{r_att},{PRIO_ROWS},0)),0))')
fx(B[f"C{r_sk}"], f'=IF({PB},12+N(E{r_sk}),IFERROR(INDEX(Priority!$D$4:$D$8,MATCH(B{r_sk},{PRIO_ROWS},0)),0))')
fx(B[f"C{r_mag}"], f'=IF({PB},IF({AWK},IF({MTYPE}="Aspected Magician",2,1),0),IFERROR(INDEX({PRIO_MAGIC},MATCH(B{r_mag},{PRIO_ROWS},0),MATCH({MTYPE},Priority!$F$3:$K$3,0)),"—"))')
fx(B[f"C{r_res}"], f'=IF({PB},10000+20000*N(E{r_res}),IFERROR(INDEX(Priority!$E$4:$E$8,MATCH(B{r_res},{PRIO_ROWS},0)),0))', '#,##0"¥"')
# Point Buy columns (Sixth World Companion p.28-29)
pbmax = {r_meta: 12, r_att: 20, r_sk: 20, r_res: 22}
pbcp = {r_meta: 4, r_att: 2, r_sk: 2, r_res: 1}
for r in (r_meta, r_att, r_sk, r_res):
    inp(B[f"E{r}"])
    fx(B[f"F{r}"], f'=IF({PB},N(E{r})*{pbcp[r]},0)')
    fx(B[f"G{r}"], f'{pbmax[r]}')
    B[f"G{r}"].value = pbmax[r]
fx(B[f"E{r_mag}"], f'=IF(AND({PB},{AWK}),1,0)')
fx(B[f"F{r_mag}"], f'=E{r_mag}*10')
fx(B[f"G{r_mag}"], '="auto"')
B[f"E{r_mag}"].comment = Comment("Point Buy: being Awakened or Emerged costs 10 CP. Power points, spells and complex forms are bought on the Magic tab.", "Builder")
B[f"E{r_res}"].comment = Comment("Point Buy: CP spent on resources. Each CP = 20,000 nuyen on top of the free 10,000 (max 22 CP = 440,000).", "Builder")
B[f"E{r_meta}"].comment = Comment("Point Buy: extra adjustment points at 4 CP each (1 is free, max 12 extra).", "Builder")
B[f"E{r_att}"].comment = Comment("Point Buy: extra attribute points at 2 CP each (4 are free, max 20 extra).", "Builder")
B[f"E{r_sk}"].comment = Comment("Point Buy: extra skill points at 2 CP each (12 are free, max 20 extra).", "Builder")
for r in range(13, 18):
    if r == r_mag:
        need = f'IF({MTYPE}="","Pick a Magic type",'
    elif r == r_meta:
        need = f'IF({META}="","Pick a metatype",'
    else:
        need = 'IF(FALSE,"",'
    pbst = f'{need}IF(AND(ISNUMBER(G{r}),N(E{r})>N(G{r})),"Point Buy max "&G{r},"OK"))'
    base = f'IF(B{r}="","Pick a priority",IF(AND(NOT({STT}),COUNTIF($B$13:$B$17,B{r})>1),"Letter used twice"'
    if r == r_meta:
        f_ = f'=IF({PB},{pbst},{base},IF({META}="","Pick a metatype",IF(C{r}="—","Metatype not available at "&B{r},"OK")))))'
    elif r == r_mag:
        f_ = f'=IF({PB},{pbst},{base},IF({MTYPE}="","Pick a Magic type",IF(C{r}="—",IF(B{r}="E","Priority E = Mundane only","Mundane must be Priority E"),"OK")))))'
    else:
        f_ = f'=IF({PB},{pbst},{base},"OK")))'
    if r == r_mag:      # Vazimbia: "Cannot have Resonance" (Deus ex Arcana p.152), read from the racial text
        f_ = (f'=IF(AND({MTYPE}="Technomancer",ISNUMBER(SEARCH("Cannot have Resonance",IFERROR(INDEX(Metatypes!$L$4:$L${3+NMT},MATCH($B$8,{MT_A},0)),"")))),'
              f'$B$8&" can\'t have Resonance",' + f_[1:] + ')')
    fx(B[f"D{r}"], f_)
label(B["A18"], "Method total", bold=True)
fx(B["C18"], f'=IF({STT},SUMPRODUCT((B13:B17="A")*4+(B13:B17="B")*3+(B13:B17="C")*2+(B13:B17="D")*1)&" pts",IF({PB},SUM(F13:F17)+Magic!$H$6&" CP","—"))')
fx(B["D18"], (f'=IF({STT},IF(SUMPRODUCT((B13:B17="A")*4+(B13:B17="B")*3+(B13:B17="C")*2+(B13:B17="D")*1)=10,"OK","Sum-to-Ten must total 10"),'
              f'IF({PB},IF(SUM(F13:F17)+Magic!$H$6=100,"OK",IF(SUM(F13:F17)+Magic!$H$6>100,"Over 100 CP","Unspent CP: "&(100-SUM(F13:F17)-Magic!$H$6))),"OK"))'))
fx(B["F18"], "=SUM(F13:F17)+Magic!$H$6", bold=True)
B["F18"].comment = Comment("Total CP = this column + Point Buy CP spent on the Magic tab (power points, spells, complex forms).", "Builder")
status_fmt(B, "D13:D18")
ADJ = f'IF(ISNUMBER($C${r_meta}),$C${r_meta},0)'
MAGBASE = f'IF(ISNUMBER($C${r_mag}),$C${r_mag},0)'

# Attributes
section(B, 19, 1, "3. ATTRIBUTES", 14)
header(B, 20, 1, ["Attribute", "Base", "Metatype max", "Max mod (qualities)", "Effective max", "Adjustment pts", "Attribute pts", "Karma +ranks",
                  "Rating", "Aug bonus (gear/powers)", "Other bonus", "Augmented", "Karma cost", "Status"])
B.row_dimensions[20].height = 48
ATT_ROWS = {}
names = ATTRS + ["Edge", "Magic/Resonance"]
for i, a in enumerate(names):
    r = 21 + i
    ATT_ROWS[a] = r
    label(B.cell(row=r, column=1), a, bold=True)
    if a == "Magic/Resonance":
        fx(B[f"B{r}"], f'=IF(OR({MTYPE}="",{MTYPE}="Mundane"),0,{MAGBASE})')
        fx(B[f"C{r}"], f'=IF(OR({MTYPE}="",{MTYPE}="Mundane"),0,6)')
    else:
        B[f"B{r}"] = 1; B[f"B{r}"].font = F(); B[f"B{r}"].border = BOX; B[f"B{r}"].alignment = CENTER
        fx(B[f"C{r}"], f'=IFERROR(INDEX({META_T},MATCH($B$8,{MT_A},0),MATCH($A{r},{META_HDR},0)),6)')
    inp(B[f"D{r}"])
    fx(B[f"E{r}"], f"=C{r}+N(D{r})")
    inp(B[f"F{r}"])
    if a in ATTRS:
        inp(B[f"G{r}"])
    else:
        B[f"G{r}"].fill = PatternFill("solid", fgColor="EEEEEE"); B[f"G{r}"].border = BOX
    inp(B[f"H{r}"])
    fx(B[f"I{r}"], f"=B{r}+N(F{r})+N(G{r})+N(H{r})", bold=True)
    if a in ATTRS:
        fx(B[f"J{r}"], f'='+"+".join(f'SUMIF({q(n)}!$N${f}:$N${l},"*"&$A{r}&"*",{q(n)}!$O${f}:$O${l})' for n, f, l, t in ITEM_TABS)+f'+SUMIFS(Magic!$G$45:$G$59,Magic!$F$45:$F$59,$A{r},Magic!$A$45:$A$59,"Improved Reflexes")'
           # Improved Physical / Mental Attribute: at most 1.5 x the attribute, rounded up (Core p.157, Street Wyrd p.81)
           f'+MIN(SUMIFS(Magic!$G$45:$G$59,Magic!$F$45:$F$59,$A{r},Magic!$A$45:$A$59,"<>Improved Reflexes"),MAX(0,ROUNDUP(1.5*I{r},0)-I{r}))')
        inp(B[f"K{r}"])
        fx(B[f"L{r}"], f"=MIN(I{r}+J{r}+N(K{r}),I{r}+4)", bold=True)
    else:
        for c in "JK":
            B[f"{c}{r}"].fill = PatternFill("solid", fgColor="EEEEEE"); B[f"{c}{r}"].border = BOX
        fx(B[f"L{r}"], f"=I{r}", bold=True)
    fx(B[f"M{r}"], f"=5*(I{r}*(I{r}+1)/2-(I{r}-N(H{r}))*(I{r}-N(H{r})+1)/2)")
    if a in ATTRS:
        st = (f'=IF(I{r}>E{r},"Above max",IF(AND(I{r}>=E{r},SUMPRODUCT(--($I$21:$I$28>=$E$21:$E$28))>1),"Only one attribute at max (p.63)",'
              f'IF(AND(N(F{r})>0,C{r}<=6),"Adj. pts only on special attributes","OK")))')     # Core p.63, Companion p.29: max above 6
    elif a == "Edge":
        st = f'=IF(I{r}>E{r},"Above max","OK")'
    else:
        st = f'=IF(AND(OR({MTYPE}="",{MTYPE}="Mundane"),N(F{r})+N(H{r})>0),"Mundane: no Magic",IF(I{r}>E{r},"Above max","OK"))'
    fx(B[f"N{r}"], st)
status_fmt(B, "N21:N30")
B.cell(row=21, column=4).comment = Comment("Calculated from Qualities: Exceptional (Attribute) +1, Impaired (Attribute) minus its level (max can't go below 2); "
                                           "and Genetic Optimization (attribute) on the Gear - Ware tab +1 (attribute in its column W). "
                                           "Type the attribute name in that quality's Detail column. Edge and Magic/Resonance rows stay manual.", "Builder")
B["J21"].comment = Comment("Pulled from the Gear - tabs (e.g., wired reflexes, muscle toner) and adept powers (Improved Reflexes, Improved Physical Attribute). Augmented value is capped at Rating + 4.", "Builder")
R_T = 31
label(B[f"A{R_T}"], "Totals", bold=True)
fx(B[f"F{R_T}"], "=SUM(F21:F30)", bold=True)
fx(B[f"G{R_T}"], "=SUM(G21:G28)", bold=True)
fx(B[f"M{R_T}"], "=SUM(M21:M30)", bold=True)
label(B[f"A{R_T+1}"], "Available", bold=True)
fx(B[f"F{R_T+1}"], f"={ADJ}")
fx(B[f"G{R_T+1}"], f"=C{r_att}")
label(B[f"A{R_T+2}"], "Attributes at max", bold=True)
fx(B[f"B{R_T+2}"], "=SUMPRODUCT(--(I21:I28>=E21:E28))")
B[f"C{R_T+2}"] = "Only one Physical/Mental attribute may be at its max at creation."
B[f"C{R_T+2}"].font = F(italic=True, size=9)

def AV(a):  # augmented value of attribute
    return f"$L${ATT_ROWS[a]}"
def NV(a):  # natural rating
    return f"$I${ATT_ROWS[a]}"

# Skills
S0 = 36
section(B, S0, 1, "4. ACTIVE SKILLS", 14)
header(B, S0 + 1, 1, ["Skill", "Linked attribute", "Untrained?", "Skill pts", "Karma +ranks", "Rank", "Specialization", "Spec paid with",
                      "Attribute", "Dice pool", "Pool w/ spec", "Karma cost", "Augmented by", "Status"])
B.cell(row=S0 + 1, column=13).comment = Comment("What modifies this skill: Aptitude (Skill) and Genetic Optimization (skill) (Gear - Ware tab, skill in column W) each raise its max by 1; Incompetent (Skill) bars ranks; and ware on the Gear - Ware tab (column W). Skill hardwires: the skill uses the hardwire "
                                               "rating if higher (no Edge unless wireless, Body Shop p.42). Reflex recorder: +1 to the skill's rating, Physical-linked "
                                               "skills only, one per skill (Core p.293). Dice pool = max(rank + recorder, hardwire) + attribute.", "Builder")
for _c in "STUVWX":
    B.column_dimensions[_c].hidden = True   # helpers: hardwire rating, reflex recorder, effective rank, max rank
B.row_dimensions[S0 + 1].height = 48
SK_FIRST = S0 + 2
Q0 = 77
RC = max(len(c[4]) for c in DS.COLLECTIVES)          # rows for a SURGE collective's qualities
RF, RL = Q0 + 3, Q0 + 2 + RN + RC  # racial rows (from the metatype, then its SURGE collective; free)
PF, PL = RL + 2, RL + 7       # positive rows
NF, NL = PL + 2, PL + 7       # negative rows
QF, QLAST = PF, NL
# Many Talents / Many Skills (Companion p.134, creation only): two attributes / skills at their maximum instead of one
# Limited Attributes / Limited Skills (Companion p.138, creation only): none at their maximum
LIM_A = f'COUNTIF(Build!$A${NF}:$A${NL},"Limited Attributes")>0'
LIM_S = f'COUNTIF(Build!$A${NF}:$A${NL},"Limited Skills")>0'
MANY_T = f'IF({LIM_A},0,1+MIN(1,COUNTIF(Build!$A${PF}:$A${PL},"Many Talents")))'
MANY_S = f'IF({LIM_S},0,1+MIN(1,COUNTIF(Build!$A${PF}:$A${PL},"Many Skills")))'
# pairs of cyberlimbs (Body Shop p.168): a full arm on each side; a full leg on each side or the lower body replacement
_wr = lambda c: f"{QWARE}!${c}${AF}:${c}${ALR}"
_side = lambda grp, side: f'COUNTIFS({_wr("W")},"{side}",{_wr("CG")},"{grp}",{_wr("CF")},"*|full|*")>0'
PAIR_A = f'AND({_side("arm", "Left")},{_side("arm", "Right")})'
PAIR_L = f'OR(AND({_side("leg", "Left")},{_side("leg", "Right")}),COUNTIF({_wr("CG")},"lowerbody")>0)'
PAIR_N = f'MIN(2,IF({PAIR_A},1,0)+IF({PAIR_L},1,0))'          # +1 per pair, at most +2
HAS_POS = lambda q_: f'COUNTIF(Build!$A${PF}:$A${PL},"{q_}")>0'
# Cyber Singularity Seeker: +1 Willpower per pair (Body Shop p.168), an augmentation (within the +4)
_c = B[f"J{ATT_ROWS['Willpower']}"]
_c.value = _c.value + f'+IF({HAS_POS("Cyber Singularity Seeker")},{PAIR_N},0)'
for _a in ATTRS:          # the attribute rows were written before the quality rows existed
    _c = B[f"N{ATT_ROWS[_a]}"]
    assert _c.value.count("$E$21:$E$28))>1)") == 1
    _c.value = _c.value.replace("$E$21:$E$28))>1)", f"$E$21:$E$28))>{MANY_T})").replace('"Only one attribute at max (p.63)"', f'IF({LIM_A},"No attribute at max (Limited Attributes)","Only one attribute at max (p.63; two with Many Talents)")')
# Group Membership level (game master's optional rule; 0 when the rule is off): takes 2 Karma per level off each initiation /
# submersion grade (a blank or 0 level is 1)
_gq = f'Build!$A${PF}:$A${PL},"{GROUP_MEMBERSHIP}"'
GM_LEVEL = (f'IF({GM_ON("group_membership")},COUNTIF({_gq})+SUMIFS(Build!$C${PF}:$C${PL},{_gq},Build!$C${PF}:$C${PL},">1")'
            f'-COUNTIFS({_gq},Build!$C${PF}:$C${PL},">1"),0)')          # each row's level, at least 1
# Astral Sensitive / Explorer (Deus ex Arcana p.116): a Mundane with one may learn the Astral skill (Sparks may not)
ASTRAL_SE = f'AND(OR(Build!{MTYPE}="",Build!{MTYPE}="Mundane"),SUMPRODUCT(COUNTIF(Build!$A${PF}:$A${PL},{{"Astral Sensitive","Astral Explorer"}}))>0)'          # minor talents are for Mundanes (Deus ex Arcana p.116), as in the app
for i, s in enumerate(SKILLS):
    r = SK_FIRST + i
    label(B[f"A{r}"], s[0], bold=True)
    fx(B[f"B{r}"], f"=INDEX(Skills!$B$4:$B$22,MATCH($A{r},Skills!$A$4:$A$22,0))")
    fx(B[f"C{r}"], f"=INDEX(Skills!$D$4:$D$22,MATCH($A{r},Skills!$A$4:$A$22,0))")
    inp(B[f"D{r}"]); inp(B[f"E{r}"])
    fx(B[f"F{r}"], f"=N(D{r})+N(E{r})", bold=True)
    inp(B[f"G{r}"], center=False)
    dv = DataValidation(type="list", formula1=f"=OFFSET(Skills!$F$3,MATCH($A{r},Skills!$A$4:$A$22,0),0,1,9)", allow_blank=True)
    dv.showErrorMessage = False
    B.add_data_validation(dv); dv.add(f"G{r}")
    inp(B[f"H{r}"])
    fx(B[f"I{r}"], f'=IF(OR(B{r}="Magic",B{r}="Resonance"),$R$23,IFERROR(INDEX($L$21:$L$28,MATCH(B{r},$A$21:$A$28,0)),0))')
    fx(B[f"J{r}"], f'=IF(U{r}>0,U{r}+I{r},IF(C{r}="Yes",MAX(0,I{r}-1),0))', bold=True)
    fx(B[f"K{r}"], f'=IF(AND(G{r}<>"",F{r}>0),J{r}+2,"")')
    fx(B[f"L{r}"], f'=5*(F{r}*(F{r}+1)/2-N(D{r})*(N(D{r})+1)/2)+IF(AND(G{r}<>"",H{r}="Karma"),5,0)')
    # best skill hardwire for this skill (Gear - Ware tab, column W picks the skill; Body Shop p.42)
    B[f"S{r}"] = f'=IFERROR(_xlfn.MAXIFS({QWARE}!$B${AF}:$B${ALR},{QWARE}!$A${AF}:$A${ALR},"Skill hardwires",{QWARE}!$W${AF}:$W${ALR},$A{r}),0)'
    B[f"T{r}"] = f'=IF(AND(COUNTIFS({QWARE}!$A${AF}:$A${ALR},"Reflex recorder (Skill)",{QWARE}!$W${AF}:$W${ALR},$A{r})>0,OR(B{r}="Body",B{r}="Agility",B{r}="Reaction",B{r}="Strength")),1,0)'
    # Improved Ability (adept power, Core p.158): the skill named in its Detail is boosted by its level, up to 1.5 x the rank (rounded up),
    # and only with at least one rank (user's request, Dec 2026). W = the levels bought for this skill (Magic tab: E / D = the level)
    B[f"W{r}"] = (f'=SUMPRODUCT((LEFT(Magic!$A$45:$A$59,16)="Improved Ability")*(UPPER(TRIM(Magic!$B$45:$B$59))=UPPER($A{r}))'
                  f'*IFERROR(Magic!$E$45:$E$59/Magic!$D$45:$D$59,0))')
    B[f"X{r}"] = f"=IF(F{r}>0,MIN(W{r},ROUNDUP(1.5*F{r},0)-F{r}),0)"          # the boost that counts
    B[f"U{r}"] = f"=MAX(F{r}+X{r}+T{r},N(S{r}))"          # effective rank (Core p.293 reflex recorder, Body Shop p.42 hardwires)
    INC = f'COUNTIFS($A${NF}:$A${NL},"Incompetent*",$B${NF}:$B${NL},$A{r})>0'          # Incompetent (Skill): no ranks (Core p.76)
    APT_ = f'COUNTIFS($A${PF}:$A${PL},"Aptitude*",$B${PF}:$B${PL},$A{r})>0'
    GOS_ = f'COUNTIFS({QWARE}!$A${AF}:$A${ALR},"{GO_SKILL}",{QWARE}!$W${AF}:$W${ALR},$A{r})>0'
    # starting max rank: 6, +1 with Aptitude (Skill) (Core p.71), +1 with Genetic Optimization (skill) (Body Shop p.95)
    B[f"V{r}"] = f'=6+IF({APT_},1,0)+IF({GOS_},1,0)'
    MX = f"V{r}"
    fx(B[f"M{r}"], f'=_xlfn.TEXTJOIN(", ",TRUE,IF({APT_},"Aptitude (+1 max)",""),IF({GOS_},"Gen. optimization (+1 max)",""),IF({INC},"Incompetent",""),IF(N(S{r})>0,"Hardwire "&S{r},""),IF(T{r}>0,"Reflex rec. +1",""),IF(X{r}>0,"Improved Ability +"&X{r},""))', center=False)
    req = f"INDEX(Skills!$E$4:$E$22,MATCH($A{r},Skills!$A$4:$A$22,0))"
    fx(B[f"N{r}"], (f'=IF(AND(F{r}>0,{INC}),"Incompetent: can\'t have ranks",IF(F{r}>{MX},"Above max rank",IF(AND(F{r}>={MX},SUMPRODUCT(--($F${SK_FIRST}:$F${SK_FIRST+len(SKILLS)-1}>=$V${SK_FIRST}:$V${SK_FIRST+len(SKILLS)-1}))>{MANY_S}),IF({LIM_S},"No skill at max (Limited Skills)","Only one skill at max (p.65; two with Many Skills)"),IF(AND(G{r}<>"",H{r}=""),"Choose how spec is paid",IF(AND(G{r}<>"",F{r}=0),"Spec needs a rank",'
                    f'IF(AND(F{r}>0,{req}="MAG",ISNA(MATCH({MTYPE},{{"Full Magician","Aspected Magician","Mystic Adept"}},0))),"Needs a magician",'
                    # an aspected magician has only one of Sorcery / Conjuring / Enchanting (Core p.65, p.159; user's request, Dec 2026)
                    f'IF(AND(F{r}>0,{MTYPE}="Aspected Magician",OR($A{r}="Sorcery",$A{r}="Conjuring",$A{r}="Enchanting"),'
                    f'SUMPRODUCT((($A${SK_FIRST}:$A${SK_FIRST+len(SKILLS)-1}="Sorcery")+($A${SK_FIRST}:$A${SK_FIRST+len(SKILLS)-1}="Conjuring")+($A${SK_FIRST}:$A${SK_FIRST+len(SKILLS)-1}="Enchanting"))*($F${SK_FIRST}:$F${SK_FIRST+len(SKILLS)-1}>0))>1),'
                    f'"Aspected magicians have only one of Sorcery, Conjuring, Enchanting",'
                    # game master's optional rule (alternate mystic adept, Companion p.149)
                    f'IF(AND(F{r}>0,OR($A{r}="Conjuring",$A{r}="Enchanting"),{MTYPE}="Mystic Adept",{GM_ON("alt_mystic_adept")}),"{ALT_MA_MSG}",'
                    f'IF(AND(F{r}>0,{req}="AST",ISNA(MATCH({MTYPE},{{"Full Magician","Aspected Magician","Mystic Adept","Adept"}},0)),NOT({ASTRAL_SE})),"Needs astral access",'
                    # adepts and mystic adepts use Astral only with the Astral Perception power (Core p.93; user's request, Dec 2026)
                    f'IF(AND(F{r}>0,{req}="AST",OR({MTYPE}="Adept",{MTYPE}="Mystic Adept"),COUNTIF(Magic!$A$45:$A$59,"Astral Perception")=0),"Needs the Astral Perception power",'
                    f'IF(AND(F{r}>0,{req}="RES",{MTYPE}<>"Technomancer"),"Needs a technomancer","OK")))))))))))'))
    dv_list(B, f"H{r}", "=" + LR["Spec paid with"])
SK_LAST = SK_FIRST + len(SKILLS) - 1
status_fmt(B, f"N{SK_FIRST}:N{SK_LAST}")
rt = SK_LAST + 1
label(B[f"A{rt}"], "Skill points used", bold=True)
fx(B[f"D{rt}"], f'=SUM(D{SK_FIRST}:D{SK_LAST})+COUNTIF(H{SK_FIRST}:H{SK_LAST},"Points")', bold=True)
fx(B[f"E{rt}"], f"=C{r_sk}")
B[f"F{rt}"] = "← available"; B[f"F{rt}"].font = F(italic=True, size=9)
fx(B[f"L{rt}"], f"=SUM(L{SK_FIRST}:L{SK_LAST})", bold=True)
label(B[f"A{rt+1}"], "Skills at max rank", bold=True)
fx(B[f"B{rt+1}"], f'=SUMPRODUCT(--(F{SK_FIRST}:F{SK_LAST}>=V{SK_FIRST}:V{SK_LAST}))')      # skills at their own max (6, or 7 with Aptitude)
B[f"C{rt+1}"] = "Only one skill may be at 6 (7 with Aptitude) at creation. Specializations bought with points count 1 point each."
B[f"C{rt+1}"].font = F(italic=True, size=9)
SKP_ROW = rt
assert rt + 1 < 62

# Knowledge / language
K0 = 62
section(B, K0, 1, "5. KNOWLEDGE & LANGUAGE SKILLS (free = Logic, plus one Native language; Specialist uses 2, Expert 3)", 8)
header(B, K0 + 1, 1, ["Skill name", "Type", "Notes"])
B.merge_cells(start_row=K0 + 1, start_column=3, end_row=K0 + 1, end_column=6)
KF, KL = K0 + 2, K0 + 11
for r in range(KF, KL + 1):
    inp(B[f"A{r}"], center=False); inp(B[f"B{r}"])
    B.merge_cells(start_row=r, start_column=3, end_row=r, end_column=6)
    inp(B[f"C{r}"], center=False)
dv_list(B, f"B{KF}:B{KL}", "=" + LR["Knowledge type"])
for r in range(KF, KL + 1):          # the name list follows the row's Type: languages for a language row, knowledge skills otherwise
    dv_list(B, f"A{r}", f'=IF(OR(LEFT(Build!$B${r},8)="Language",Build!$B${r}="Native Language"),{LR["Language suggestions"]},{LR["Knowledge suggestions"]})', strict=False,
            prompt="Pick a suggestion (Core p.99; languages for a language Type) or type your own. Replace [bracketed] parts, e.g. Seattle Gangs.")
label(B[f"A{KL+1}"], "Free / used / extra Karma", bold=True)
# free picks: Logic, plus a mentor spirit's knowledge skills (Snake: two magic-related, Core p.166) while it applies (Magic tab C10 = OK)
fx(B[f"B{KL+1}"], f"={NV('Logic')}+IF(Magic!$C$10=\"OK\",IFERROR(INDEX({MEN_T},MATCH(Magic!$B$10,{LR['Mentor spirits']},0),5),0),0)")
# picks used: knowledge / language 1, Specialist 2, Expert 3, Native free (Core p.67, p.99)
fx(B[f"C{KL+1}"], f'=COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Knowledge")+COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Language")'
                  f'+2*COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Language (Specialist)")+3*COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Language (Expert)")')
# extra picks (Core p.99: 3 Karma each). Polyglot (Companion p.135): languages 2 a pick; Scholastic Mage (Street Wyrd p.114, creation
# only): every knowledge skill 2 a pick, or paid with nuyen (F: how many picks; 1,000¥ each, 2,000¥ with In Debt; G: the nuyen, in the
# nuyen budget). The free picks go on knowledge skills first (the dearer ones).
_kk = f'COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Knowledge")'
_kl = f'(C{KL+1}-{_kk})'
_poly, _schol = HAS_POS("Polyglot"), HAS_POS("Scholastic Mage")
_ek, _el = f"MAX(0,{_kk}-B{KL+1})", f"MAX(0,{_kl}-MAX(0,B{KL+1}-{_kk}))"
KN_NUY = f'IF({_schol},MIN(MAX(0,N(F{KL+1})),{_ek}+{_el}),0)'
fx(B[f"D{KL+1}"], f"={_ek}*IF({_schol},{KN_CHEAP},{KN_PRICE})+{_el}*IF(OR({_poly},{_schol}),{KN_CHEAP},{KN_PRICE})-{KN_NUY}*{KN_CHEAP}", bold=True)
inp(B[f"F{KL+1}"])
B[f"F{KL+1}"].comment = Comment("Scholastic Mage (Street Wyrd p.114): how many extra knowledge picks are paid with starting nuyen instead of Karma "
                                "(1,000¥ each, 2,000¥ with In Debt). Creation only.", "Builder")
fx(B[f"G{KL+1}"], f'={KN_NUY}*IF(COUNTIF($A${NF}:$A${NL},"In Debt")>0,{KN_NUYEN_DEBT},{KN_NUYEN})', '#,##0"¥"')
# complete: one native language (free, Core p.67), every row has a name and a type, all free picks used
fx(B[f"E{KL+1}"], f'=IF(COUNTIFS(A{KF}:A{KL},"<>",B{KF}:B{KL},"Native Language")=0,"No native language",'
                  f'IF(COUNTIF(B{KF}:B{KL},"Native Language")>1,"Only 1 native",'
                  f'IF(SUMPRODUCT((A{KF}:A{KL}<>"")*(B{KF}:B{KL}=""))+SUMPRODUCT((A{KF}:A{KL}="")*(B{KF}:B{KL}<>""))>0,"Each row needs a name and a type",'
                  f'IF(C{KL+1}<B{KL+1},"Unspent "&(B{KL+1}-C{KL+1})&" free","OK"))))')
status_fmt(B, f"E{KL+1}")
KN_ROW = KL + 1  # 74

# Qualities
section(B, Q0, 1, "6. QUALITIES (max 6 in total; net bonus from negatives max 20; racial qualities are free and listed first)", 18)
header(B, Q0 + 1, 1, ["Quality", "Detail (skill / attribute / etc.)", "Level", "Type", "Karma per level", "Override Karma", "Cost (positive)", "Bonus (negative)", "Status", "Book / page", "Game Effect"])
B.merge_cells(start_row=Q0 + 1, start_column=11, end_row=Q0 + 1, end_column=18)
B.row_dimensions[Q0 + 1].height = 48
RAC_FILL = PatternFill("solid", fgColor="5A5A5A")
POS_FILL = PatternFill("solid", fgColor="1E7B34")
NEG_FILL = PatternFill("solid", fgColor="9C0006")
for (sr, text, fill) in ((RF - 1, "RACIAL QUALITIES (from your metatype and SURGE collective; free, don't count toward the 6-quality limit)", RAC_FILL),
                         (PF - 1, "POSITIVE QUALITIES (cost Karma)", POS_FILL), (NF - 1, "NEGATIVE QUALITIES (give Karma)", NEG_FILL)):
    B.merge_cells(start_row=sr, start_column=1, end_row=sr, end_column=18)
    B[f"A{sr}"] = text
    B[f"A{sr}"].font = F(bold=True, color="FFFFFF")
    for j in range(1, 19):
        B.cell(row=sr, column=j).fill = fill
QN = 3 + len(QUALITIES)
for k in range(RN + RC):
    r = RF + k
    col = lambda j: CL(21 + 3 * k + j)            # Metatypes columns U.. (name, detail, level)
    look = lambda j: f'IFERROR(INDEX(Metatypes!${col(j)}$4:${col(j)}${3+NMT},MATCH($B$8,{MT_A},0))&"","")'
    if k >= RN:          # the SURGE collective's qualities (Lists CA..)
        look = lambda j: f'{COL_LOOK(CL(79 + 3 * (k - RN) + j))}&""'
    mq = f"MATCH(A{r},{QL_N},0)"
    fx(B[f"A{r}"], f'={look(0)}', center=False)
    fx(B[f"B{r}"], f'={look(1)}', center=False)
    fx(B[f"C{r}"], f'={look(2)}')
    fx(B[f"D{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$B$4:$B${QN},{mq}),"Racial trait"))')
    for c in "EGH":
        fx(B[f"{c}{r}"], f'=IF(A{r}="","",0)')
    B[f"F{r}"].border = BOX
    fx(B[f"I{r}"], f'=IF(A{r}="","","Racial (free)")')
    fx(B[f"J{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$F$4:$F${QN},{mq})&" p."&INDEX(Qualities!$G$4:$G${QN},{mq}),'
                   f'{('"Companion p.' + str(DS.COLLECTIVE_PAGE) + '"') if k >= RN else ('IFERROR(INDEX(Metatypes!$T$4:$T$' + str(3+NMT) + ',MATCH($B$8,' + MT_A + ',0))&" p."&INDEX(Metatypes!$' + _MT_PG + '$4:$' + _MT_PG + '$' + str(3+NMT) + ',MATCH($B$8,' + MT_A + ',0)),"")')}))', center=False)
    B[f"J{r}"].font = F(size=9); B[f"J{r}"].alignment = Alignment(wrap_text=True, vertical="top")
    B.merge_cells(start_row=r, start_column=11, end_row=r, end_column=18)
    fx(B[f"K{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$H$4:$H${QN},{mq})&"","Racial trait of this ' + ("SURGE collective" if k >= RN else "metatype") + ' (see its description)."))', center=False)
    B[f"K{r}"].alignment = Alignment(wrap_text=True, vertical="top"); B[f"K{r}"].font = F(size=9)
    B.row_dimensions[r].height = 48
for (a, b, want, dvr) in ((PF, PL, "Positive", QL_POS), (NF, NL, "Negative", QL_NEG)):
    for r in range(a, b + 1):
        inp(B[f"A{r}"], center=False); inp(B[f"B{r}"], center=False); inp(B[f"C{r}"])
        fx(B[f"D{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$B$4:$B${QN},MATCH(A{r},{QL_N},0)),"Unknown"))')
        fx(B[f"E{r}"], f'=IF(A{r}="",0,IFERROR(INDEX(Qualities!$C$4:$C${QN},MATCH(A{r},{QL_N},0)),0))')
        inp(B[f"F{r}"])
        tot = f'IF(F{r}<>"",F{r},E{r}*MAX(1,N(C{r})))'
        fx(B[f"G{r}"], f'=IF(D{r}="Positive",{tot},0)')
        fx(B[f"H{r}"], f'=IF(D{r}="Negative",{tot},0)')
        mx = f"IFERROR(INDEX(Qualities!$D$4:$D${QN},MATCH(A{r},{QL_N},0)),1)"
        # Built Tough bought on top of the metatype's racial levels: together at most the quality's max (Core p.71: 1 to 4)
        rbt = f"IFERROR(INDEX(Metatypes!$K$4:$K${3+NMT},MATCH($B$8,{MT_A},0)),0)"
        qk = f'IFERROR(VLOOKUP(A{r},{QNEED_T},2,FALSE()),"")'          # what the quality needs (QUAL_NEEDS)
        _mtot = (f"(SUMPRODUCT(COUNTIF({METAG_RNG},$A${PF}:$A${PL})*$G${PF}:$G${PL})"
                 f"+SUMPRODUCT(COUNTIF({METAG_RNG},$A${NF}:$A${NL})*$H${NF}:$H${NL}))")
        _sinq = ",".join(f'A{r}="{x_}"' for x_ in SIN_QUALITIES)
        fx(B[f"I{r}"], (f'=IF(A{r}="","",IF(D{r}="Unknown","Not in list",IF(D{r}<>"{want}","Belongs in {"negative" if want == "Positive" else "positive"} block",'
                        f'IF(AND(OR(A{r}="Astral Sensitive",A{r}="Astral Explorer",A{r}="Astral Spark"),{MTYPE}<>"",{MTYPE}<>"Mundane"),"Mundane only (Deus ex Arcana p.116)",'
                        # game master's optional rules (gm_rules.py): their qualities need the rule on; banned options flagged
                        f'IF(AND(A{r}="{GROUP_MEMBERSHIP}",NOT({GM_ON("group_membership")})),"{GM_NEEDS_MSG}",'
                        f'IF(AND(OR({_sinq}),NOT({GM_ON("alt_sin")})),"{GM_NEEDS_MSG}",'
                        f'IF(AND(LEFT(A{r},9)="Infected:",{GM_ON("banned_options")}),"{GM_BANNED_MSG}",'
                        # qualities only for magic users / technomancers (QUAL_NEEDS)
                        f'IF(AND({qk}="magician",{MTYPE}<>"Full Magician",{MTYPE}<>"Aspected Magician",{MTYPE}<>"Mystic Adept"),"{QUAL_NEEDS_MSG["magician"]}",'
                        f'IF(AND({qk}="awakened",OR({MTYPE}="",{MTYPE}="Mundane",{MTYPE}="Technomancer")),"{QUAL_NEEDS_MSG["awakened"]}",'
                        f'IF(AND({qk}="emerged",{MTYPE}<>"Technomancer"),"{QUAL_NEEDS_MSG["emerged"]}",'
                        f'IF(AND({qk}="either",OR({MTYPE}="",{MTYPE}="Mundane")),"{QUAL_NEEDS_MSG["either"]}",'
                        f'IF(AND(COUNTIF({METAG_RNG},A{r})>0,{COLL}=""),"{METAGENIC_MSG}",'
                        # a random changeling's metagenic qualities: at most 30 Karma at creation, positive costs and negative
                        # bonuses added (Companion p.118; user's reading, Dec 2026)
                        f'IF(AND(COUNTIF({METAG_RNG},A{r})>0,{COLL}="{RANDOM_COLL}",{_mtot}>{METAGENIC_CAP}),"{METAGENIC_CAP_MSG}"&{_mtot}&"; Companion p.118)",'
                        f'IF(AND(A{r}="Fast Friend",$I${ATT_ROWS["Charisma"]}<2),"Needs Charisma 2 or more",'
                        f'IF(AND(OR(A{r}="Incompetent (Skill)",A{r}="Aptitude (Skill)"),ISNA(MATCH(B{r},Skills!$A$4:$A$22,0))),"Put a skill name in Detail",'
                        f'IF(AND(A{r}="Incompetent (Skill)",OR(B{r}="Sorcery",B{r}="Conjuring",B{r}="Enchanting"),OR({MTYPE}="",{MTYPE}="Mundane",{MTYPE}="Technomancer")),"Needs a Magic rating for that skill",'
                        f'IF(AND(A{r}="Incompetent (Skill)",B{r}="Tasking",{MTYPE}<>"Technomancer"),"Needs Resonance for Tasking",'
                        f'IF(AND(A{r}="Incompetent (Skill)",COUNTIF($A${NF}:$A${NL},"Incompetent (Skill)")>1),"Only once",'
                        f'IF(AND(A{r}="Defective Attribute",B{r}<>"Data Processing",B{r}<>"Firewall"),"Put Data Processing or Firewall in Detail",'
                        f'IF(AND(A{r}="Defective Attribute",COUNTIF($A${NF}:$A${NL},"Defective Attribute")>1),"Only once",'
                        f'IF(AND(OR(A{r}="Exceptional (Attribute)",A{r}="Impaired (Attribute)",A{r}="Impaired"),ISNA(MATCH(B{r},{{"Body","Agility","Reaction","Strength","Willpower","Logic","Intuition","Charisma"}},0))),"Put a Physical/Mental attribute in Detail",'
                        f'IF(MAX(1,N(C{r}))>{mx},"Max level "&{mx},'
                        f'IF(AND(A{r}="Built Tough",N({rbt})>0,MAX(1,N(C{r}))+N({rbt})>{mx}),"Max level "&{mx}&" incl. "&N({rbt})&" racial",'
                        f'IF(COUNTIFS($A${PF}:$A${PL},A{r},$B${PF}:$B${PL},B{r}&"")+COUNTIFS($A${NF}:$A${NL},A{r},$B${NF}:$B${NL},B{r}&"")>1,"Listed twice","OK"))))))))))))))))))))))))'))
    dv_list(B, f"A{a}:A{b}", "=" + dvr)
    status_fmt(B, f"I{a}:I{b}")
    for r in range(a, b + 1):
        mq = f"MATCH(A{r},{QL_N},0)"
        fx(B[f"J{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$F$4:$F${QN},{mq})&" p."&INDEX(Qualities!$G$4:$G${QN},{mq}),""))', center=False)
        B[f"J{r}"].font = F(size=9)
        B[f"J{r}"].alignment = Alignment(wrap_text=True, vertical="top")
        B.merge_cells(start_row=r, start_column=11, end_row=r, end_column=18)
        fx(B[f"K{r}"], f'=IF(A{r}="","",IFERROR(INDEX(Qualities!$H$4:$H${QN},{mq})&"",""))', center=False)
        B[f"K{r}"].alignment = Alignment(wrap_text=True, vertical="top")
        B[f"K{r}"].font = F(size=9)
        B.row_dimensions[r].height = 64
QT = NL + 1
# Exceptional (Attribute) +1 max; Impaired (Attribute) -level max, min 2 (Core p.71, p.76) -> attribute rows
for a in ATTRS:
    r = ATT_ROWS[a]
    imp = (f'SUMIFS($C${NF}:$C${NL},$A${NF}:$A${NL},"Impaired*",$B${NF}:$B${NL},$A{r})'
           f'+COUNTIFS($A${NF}:$A${NL},"Impaired*",$B${NF}:$B${NL},$A{r},$C${NF}:$C${NL},"")')
    # + Genetic Optimization (attribute) on the Ware tab, column W = this attribute: +1 max, once (Body Shop p.95)
    go_ = f'MIN(1,COUNTIFS({QWARE}!$A${AF}:$A${ALR},"{GO_ATTR}",{QWARE}!$W${AF}:$W${ALR},$A{r}))'
    # + Metagenic (Attribute) Improvement: +1 max, once per attribute, with Exceptional (Companion p.120); bought or racial
    mg_ = (f'MIN(1,COUNTIFS($A${PF}:$A${PL},"Metagenic (Attribute) Improvement",$B${PF}:$B${PL},$A{r})'
           f'+COUNTIFS($A${RF}:$A${RL},"Metagenic (Attribute) Improvement",$B${RF}:$B${RL},$A{r}))')
    fx(B[f"D{r}"], f'=MIN(1,COUNTIFS($A${PF}:$A${PL},"Exceptional (Attribute)",$B${PF}:$B${PL},$A{r}))+{mg_}+{go_}-({imp})', '+0;-0;""')
    fx(B[f"E{r}"], f"=IF(D{r}<0,MAX(MIN(C{r},2),C{r}+D{r}),C{r}+D{r})")
    B[f"D{r}"].fill = PatternFill(fill_type=None)          # now calculated, not an input
# Astral Sensitive / Astral Explorer / Astral Spark (Deus ex Arcana p.116): a Mundane may put Adjustment Points or starting
# Karma into Magic, up to 6 (Essence loss lowers it as usual)
_r = ATT_ROWS["Magic/Resonance"]
_AT = f'SUMPRODUCT(COUNTIF($A${PF}:$A${PL},{{"Astral Sensitive","Astral Explorer","Astral Spark"}}))>0'
_MM = f'IFERROR(INDEX(Metatypes!${_MT_MAG}$4:${_MT_MAG}${3+NMT},MATCH($B$8,{MT_A},0)),6)'    # Vazimbia: 8 (Deus ex Arcana p.152)
fx(B[f"C{_r}"], f'=IF(OR({MTYPE}="",{MTYPE}="Mundane"),IF({_AT},{_MM},0),{_MM})')
# Magic / Resonance above its maximum before initiation (6, Vazimbia 8) only with Karma: the priority rating and adjustment points stop
# there; initiation raises the maximum (Core p.166), and the ranks above it are bought with Karma (user's ruling, Dec 2026)
fx(B[f"N{_r}"], f'=IF(AND(OR({MTYPE}="",{MTYPE}="Mundane"),NOT({_AT}),N(F{_r})+N(H{_r})>0),"Mundane: no Magic",IF(I{_r}>E{_r},"Above max",'
                f'IF(B{_r}+N(F{_r})>C{_r}+N(D{_r}),"Above "&(C{_r}+N(D{_r}))&" only with Karma","OK")))')
label(B[f"A{QT}"], "Totals", bold=True)
fx(B[f"C{QT}"], f'=COUNTIF(A{PF}:A{PL},"?*")+COUNTIF(A{NF}:A{NL},"?*")')
B[f"D{QT}"] = "qualities"; B[f"D{QT}"].font = F(italic=True, size=9)
fx(B[f"G{QT}"], f"=SUM(G{PF}:G{PL})", bold=True)
fx(B[f"H{QT}"], f"=SUM(H{NF}:H{NL})", bold=True)

# Contacts
C0 = QT + 3
section(B, C0, 1, "7. CONTACTS (spend all Charisma x 6 points; neither rating above Charisma; each needs a name, role, Connection and Loyalty; not checked once creation is finished)", 7)
header(B, C0 + 1, 1, ["Name", "Role", "Connection", "Loyalty", "Points", "Status"])
CF_, CL_ = C0 + 2, C0 + 9
L0_N = (f'IF({GM_ON("loyalty0")},COUNTIFS(Build!$C${CF_}:$C${CL_},1,Build!$D${CF_}:$D${CL_},0)'
        f'+COUNTIFS(Build!$C${CF_}:$C${CL_},1,Build!$D${CF_}:$D${CL_},""),0)')      # Loyalty 0 contacts (optional rule)
for r in range(CF_, CL_ + 1):
    inp(B[f"A{r}"], center=False); inp(B[f"B{r}"], center=False); inp(B[f"C{r}"]); inp(B[f"D{r}"])
    # game master's optional rule (Loyalty 0 contacts): Connection 1, Loyalty 0, 1 Karma each instead of contact points, up to
    # Charisma + 2 of them (creation limit)
    l0 = f'AND({GM_ON("loyalty0")},N(C{r})=1,N(D{r})=0)'
    # Fast Friend at creation: every contact's Loyalty +1 up to Charisma (Smooth Operations p.162): the point above 1 is free
    fx(B[f"E{r}"], f'=IF({l0},0,N(C{r})+N(D{r})-IF(AND(COUNTIF($A${PF}:$A${PL},"Fast Friend")>0,N(D{r})>=2,Career!$B$4<>"Yes"),1,0))')
    # a contact must be complete (name, role, Connection and Loyalty at least 1) before creation can be finished; an empty row
    # doesn't count. Creation limits only: once Career!B4 (Creation finished?) is Yes, contacts are earned and improved in play
    fx(B[f"F{r}"], f'=IF(AND(A{r}="",B{r}="",N(C{r})=0,N(D{r})=0),"",IF(A{r}="","Needs a name",IF(B{r}="","Needs a role",'
                   f'IF(AND({l0},{L0_N}>{NV("Charisma")}+2,Career!$B$4<>"Yes"),"At most Charisma + 2 Loyalty 0 contacts",'
                   f'IF(AND(NOT({l0}),OR(N(C{r})<1,N(D{r})<1)),"Connection and Loyalty at least 1",'
                   # Trust Issues: no contact's Loyalty above 3 (Companion p.138)
                   f'IF(AND(COUNTIF($A${NF}:$A${NL},"Trust Issues")>0,N(D{r})>3),"Loyalty at most 3 (Trust Issues)",'
                   f'IF(AND(MAX(N(C{r}),N(D{r}))>{NV("Charisma")},Career!$B$4<>"Yes"),"Rating above Charisma","OK")))))))')
status_fmt(B, f"F{CF_}:F{CL_}")
label(B[f"A{CL_+1}"], "Points used / available", bold=True)
fx(B[f"E{CL_+1}"], f"=SUM(E{CF_}:E{CL_})", bold=True)
# game master's optional rule (alternate SIN qualities): Criminal SINner taken at creation gives 3 more contact points
fx(B[f"F{CL_+1}"], f"={NV('Charisma')}*6+IF(AND({GM_ON('alt_sin')},COUNTIF($A${NF}:$A${NL},\"{SIN_QUALITIES[2]}\")>0),{SIN_CRIMINAL_CONTACTS},0)")
CON_ROW = CL_ + 1

# Martial arts (Firing Squad p.97-103; Deadly Arts p.48)
MA0 = CON_ROW + 3
section(B, MA0, 1, "8. MARTIAL ARTS (style 7 Karma incl. signature technique; extra techniques 5 Karma each)", 7)
header(B, MA0 + 1, 1, ["Style", "Categories", "Signature technique", "Extra techniques (#)", "Technique names", "Karma"])
B.merge_cells(start_row=MA0 + 1, start_column=5, end_row=MA0 + 1, end_column=5)
MAF, MAL = MA0 + 2, MA0 + 4
for r in range(MAF, MAL + 1):
    inp(B[f"A{r}"], center=False)
    fx(B[f"B{r}"], f'=IF(A{r}="","",IFERROR(INDEX(MartialArts!$B$4:$B${3+len(DS.MARTIAL_ARTS)},MATCH(A{r},MartialArts!$A$4:$A${3+len(DS.MARTIAL_ARTS)},0)),"?"))', center=False)
    fx(B[f"C{r}"], f'=IF(A{r}="","",IFERROR(INDEX(MartialArts!$C$4:$C${3+len(DS.MARTIAL_ARTS)},MATCH(A{r},MartialArts!$A$4:$A${3+len(DS.MARTIAL_ARTS)},0)),"?"))', center=False)
    inp(B[f"D{r}"]); inp(B[f"E{r}"], center=False)
    fx(B[f"F{r}"], f'=IF(A{r}="",0,{DS.MA_STYLE_KARMA})+{DS.MA_TECH_KARMA}*N(D{r})')
dv_list(B, f"A{MAF}:A{MAL}", f"=MartialArts!$A$4:$A${3+len(DS.MARTIAL_ARTS)}")
label(B[f"A{MAL+1}"], "Martial arts Karma", bold=True)
MA_T = MAL + 1
fx(B[f"F{MA_T}"], f"=SUM(F{MAF}:F{MAL})", bold=True)

# Transhumanism (optional rule, Sixth World Companion p.146): mundanes only
TH0 = MA_T + 3
section(B, TH0, 1, "9. TRANSHUMANISM (optional rule, Companion p.146; mundanes only; each grade costs 10 + new grade Karma and adds a 1.0 Essence hole)", 7)
header(B, TH0 + 1, 1, ["Transhuman grade", "Karma cost", "Essence hole", "Augmentation Essence", "Essence lost", "Status"])
TH_R = TH0 + 2
inp(B[f"A{TH_R}"])
B[f"A{TH_R}"].comment = Comment("Enter the transhumanist grade bought with creation Karma (0 = not used). Grade g costs 10 + g Karma, "
                                "so grade 1 = 11, grade 2 = 23 total, grade 3 = 36 total. Each grade adds 1.0 to an Essence hole: augmentation "
                                "Essence is paid from the hole first. Limb limits still apply (two arms, two legs, one head, one torso).", "Builder")
fx(B[f"B{TH_R}"], f"=10*N(A{TH_R})+N(A{TH_R})*(N(A{TH_R})+1)/2")
fx(B[f"C{TH_R}"], f"=N(A{TH_R})*1", "0.00###")
fx(B[f"D{TH_R}"], f"={QWARE}!$K${AT}", "0.00###")
fx(B[f"E{TH_R}"], f"=MAX(0,ROUND(D{TH_R}-C{TH_R},5))", "0.00###", bold=True)
fx(B[f"F{TH_R}"], f'=IF(N(A{TH_R})=0,"OK",IF(AND({MTYPE}<>"",{MTYPE}<>"Mundane"),"Mundanes only",IF(C{TH_R}>D{TH_R},"Hole "&TEXT(C{TH_R}-D{TH_R},"0.0")&" unused","OK")))')
status_fmt(B, f"F{TH_R}")

# Initiation / submersion (Core p.70 and p.195: costs 10 + new grade Karma; magicians and adepts initiate, technomancers submerge)
IN0 = TH_R + 2
section(B, IN0, 1, "10. INITIATION / SUBMERSION (Core p.70, p.195: each grade costs 10 + new grade Karma; Awakened initiate, technomancers submerge)", 7)
header(B, IN0 + 1, 1, ["Grade", "Karma cost", "Applies as", "Status", "As power points"])
IN_R = IN0 + 2
inp(B[f"A{IN_R}"])
B[f"A{IN_R}"].comment = Comment("Initiation grade (magicians, adepts, mystic adepts) or submersion grade (technomancers) bought with creation Karma. "
                                "Grade g costs 10 + g Karma: grade 1 = 11, grade 2 = 23 total.", "Builder")
fx(B[f"B{IN_R}"], f"=10*N(A{IN_R})+N(A{IN_R})*(N(A{IN_R})+1)/2-2*N(A{IN_R})*{GM_LEVEL}")
fx(B[f"C{IN_R}"], f'=IF({MTYPE}="Technomancer","Submersion",IF(OR({MTYPE}="",{MTYPE}="Mundane"),"—","Initiation"))')
_MAGROW = ATT_ROWS["Magic/Resonance"]
# grades taken as a power point instead of a metamagic (Core p.168, adepts and mystic adepts; checked at creation: in play the grade rises)
inp(B[f"E{IN_R}"])
B[f"E{IN_R}"].comment = Comment("Adepts and mystic adepts: how many initiate grades were taken as a power point instead of a metamagic (Core p.168). "
                                "Each adds 1 power point (Magic tab).", "Builder")
fx(B[f"D{IN_R}"], f'=IF(AND(N(A{IN_R})=0,N(E{IN_R})=0),"OK",IF(C{IN_R}="—","Mundanes can\'t",IF(N(A{IN_R})>N($I${_MAGROW}),"Grade above "&IF(C{IN_R}="Submersion","Resonance","Magic"),'
                  f'IF(AND(N(E{IN_R})<>0,{MTYPE}<>"Adept",{MTYPE}<>"Mystic Adept"),"Power points: adepts and mystic adepts only",'
                  f'IF(AND(Career!$B$4<>"Yes",N(E{IN_R})>N(A{IN_R})),"More power points than grades","OK")))))')
# the grade raises the Magic / Resonance maximum (Core p.166: 6 + Initiate Grade; p.195), at creation too
fx(B[f"E{_MAGROW}"], f'=C{_MAGROW}+N(D{_MAGROW})+IF(C{IN_R}="—",0,N(A{IN_R}))')
status_fmt(B, f"D{IN_R}")

# Shadowrun Missions (Missions Guide v2.4 p.11, Section 5 "Spending Karma"): optional limits switched on by B{MS_R}
MS0 = IN_R + 2
section(B, MS0, 1, "11. SHADOWRUN MISSIONS PLAY (Missions Guide v2.4 p.11, Spending Karma)", 7)
MS_R = MS0 + 1
label(B[f"A{MS_R}"], "Missions play?", True)
inp(B[f"B{MS_R}"], "Yes"); dv_list(B, f"B{MS_R}", "=" + LR["Yes/No"])
B[f"B{MS_R}"].comment = Comment("Yes = apply the Shadowrun Missions creation limits from the Missions Guide v2.4 p.11 (Spending Karma). "
                                "No = Core rules only.", "Builder")
header(B, MS_R + 1, 1, ["Missions limit", "Max", "This character", "Status", "Use? (No = leave out)"])
_ON = f'$B${MS_R}="Yes"'
_ms = [("Initiation grade", 1, f'=IF(C{IN_R}="Initiation",N(A{IN_R}),0)'),
       ("Submersion grade", 2, f'=IF(C{IN_R}="Submersion",N(A{IN_R}),0)'),
       ("Transhumanism grade", 1, f"=N(A{TH_R})"),
       ("Magic / Resonance rating", 6, f"=N(I{_MAGROW})"),
       ("Karma carried into play", 5, "=MAX(0,$Q$13)")]
MS_FIRST = MS_R + 2
for i_, (t_, mx_, f_) in enumerate(_ms):
    r_ = MS_FIRST + i_
    label(B[f"A{r_}"], t_)
    fx(B[f"B{r_}"], mx_)
    fx(B[f"C{r_}"], f_)
    # creation limits only: ignored ("—") once creation is finished (Career!B4 = Yes)
    # each limit can be left out (user's request, Dec 2026): E = No
    inp(B[f"E{r_}"]); dv_list(B, f"E{r_}", "=" + LR["Yes/No"])
    fx(B[f"D{r_}"], f'=IF(OR(NOT({_ON}),Career!$B$4="Yes",E{r_}="No"),"—",IF(C{r_}>B{r_},"Over Missions max","OK"))')
MS_LAST = MS_FIRST + len(_ms) - 1
status_fmt(B, f"D{MS_FIRST}:D{MS_LAST}")
_nr = MS_LAST + 1
B[f"A{_nr}"] = ("Missions also cap animalism at grade 2 (not tracked here), make spending Karma the last step (no Special Attribute Points "
                "after initiating or submerging), and drop any Karma above 5 when play starts.")
B[f"A{_nr}"].font = F(size=9, italic=True)
B.merge_cells(start_row=_nr, start_column=1, end_row=_nr, end_column=7)
B[f"A{_nr}"].alignment = Alignment(wrap_text=True, vertical="top")
B.row_dimensions[_nr].height = 36

# ------------------------- SUMMARY (P:R) ------------------------------
def srow(r, text, formula, fmt=None, bold=False, inpt=False):
    label(B[f"P{r}"], text, bold=bold)
    if inpt:
        inp(B[f"Q{r}"], formula)
    else:
        fx(B[f"Q{r}"], formula, fmt, bold)
    if fmt:
        B[f"Q{r}"].number_format = fmt

section(B, 3, 16, "KARMA", 3)
# Prime runner (Core p.63): customization Karma doubled from 50 to 100; R4 = Yes/No, R5 = a different amount (blank = 100)
srow(4, "Starting Karma (Prime runner? R4 · Karma R5)", '=IF($R$4="Yes",IF(ISNUMBER($R$5),$R$5,100),50)')
B["Q4"].comment = Comment("Every character receives 50 Karma (Core p.66); a prime runner 100 (Core p.63), or the amount in R5.", "Builder")
inp(B["R4"], "No"); dv_list(B, "R4", "=" + LR["Yes/No"], prompt="Prime runner (Core p.63)? Yes doubles the starting Karma to 100.")
B["R4"].comment = Comment("Prime runner (Core p.63): Yes = starting Karma 100 (or the amount in R5). Creation only: don't change "
                          "it once Creation finished? (Career tab) is Yes.", "Builder")
inp(B["R5"]); B["R5"].comment = Comment("Prime runner's starting Karma. Blank = 100 (Core p.63); type another amount if your table uses one.", "Builder")
srow(5, "+ Negative quality bonus", f"=H{QT}")
srow(6, "− Positive quality cost", f"=G{QT}")
srow(7, "− Attributes raised with Karma", f"=M{R_T}")
srow(8, "− Skills & specializations (Karma)", f"=L{SKP_ROW}")
srow(9, "− Extra knowledge skills (3 each; 2 with Polyglot / Scholastic Mage)", f"=D{KN_ROW}")
srow(10, "− Metavariant, martial arts, spells, transhuman, initiation, bonded foci", f"=IFERROR(INDEX(Metatypes!$M$4:$M${3+NMT},MATCH($B$8,{MT_A},0)),0)+N({COL_LOOK('BX')})+$F${MA_T}+Magic!$H$7+$B${TH_R}+$B${IN_R}+{LOYALTY0_KARMA}*{L0_N}+SUM('Gear - Magical'!$CX${EXTRA['Gear - Magical'][1]}:$CX${EXTRA['Gear - Magical'][2]})")
B["P10"].comment = Comment("Metavariant Karma cost + SURGE collective Karma (K8) + martial arts (section 8) + Point Buy spells/forms paid with Karma (Magic tab) + Transhumanism grades (section 9) + initiation / submersion grades (section 10) + Loyalty 0 contacts (1 Karma each, game master's optional rule) + foci bonded at creation (Gear - Magical tab column E: Force x 2, 3 or 6, Core p.153).", "Builder")
srow(11, "− Karma converted to nuyen", None, inpt=True)
srow(12, "− Other Karma spent (GM-approved)", None, inpt=True)
srow(13, "Karma remaining", "=Q4+Q5-Q6-Q7-Q8-Q9-Q10-N(Q11)-N(Q12)", bold=True)
fx(B["R13"], '=IF(Q13<0,"Overspent",IF(Q13>5,"Max 5 left over","OK"))')

section(B, 15, 16, "NUYEN", 3)
srow(16, "Resources (priority)", f"=C{r_res}", '#,##0"¥"')
srow(17, "+ From Karma", f'=N(Q11)*IF(COUNTIF($A${NF}:$A${NL},"In Debt")>0,5000,2000)', '#,##0"¥"')
srow(18, "− Gear & item tabs (see Gear totals); knowledge skills paid with nuyen", "=" + tabs_sum("J") + f"+G{KN_ROW}", '#,##0"¥"')
srow(19, "− Lifestyle", "='Gear - Summary'!$C$7", '#,##0"¥"')
srow(20, "Nuyen remaining", "=Q16+Q17-Q18-Q19", '#,##0"¥"', bold=True)
fx(B["R20"], '=IF(Q20<0,"Overspent",IF(Q20>5000,"Max 5,000¥ left over","OK"))')

section(B, 22, 16, "ESSENCE & MAGIC", 3)
srow(23, "Magic/Resonance after Essence loss", f'=IF(I{ATT_ROWS["Magic/Resonance"]}=0,0,MAX(0,I{ATT_ROWS["Magic/Resonance"]}-ROUNDUP(MAX(0,ROUND(6-Q24,5)),0)))')
srow(24, "Essence", f"=ROUND(6-$E${TH_R},5)", "0.00###", bold=True)
# Magic now (bonded foci limits, Core p.154): after Essence loss, plus Magic raised in play (Career tab current - creation rating)
MAGIC_NOW = f'(Build!$Q$23+IF(Career!$B$4="Yes",Career!$C${12+names.index("Magic/Resonance")}-Career!$B${12+names.index("Magic/Resonance")},0))'
B["Q24"].comment = Comment("6 − augmentation Essence (Gear - Ware tab), less any Transhumanism Essence hole (Build section 9).", "Builder")
fx(B["R24"], '=IF(Q24<=0,"Essence at 0 = dead","OK")')
B["R23"] = "=Q23"; B["R23"].font = F(color="FFFFFF")  # helper for skills (avoid circularity confusion)

section(B, 26, 16, "DERIVED STATS", 3)
bt = f'IFERROR(INDEX(Metatypes!$K$4:$K${3+NMT},MATCH($B$8,{MT_A},0)),0)+SUMIF($A${PF}:$A${PL},"Built Tough",$C${PF}:$C${PL})+COUNTIFS($A${PF}:$A${PL},"Built Tough",$C${PF}:$C${PL},"")'
srow(27, "Initiative", f'=({AV("Reaction")}+{AV("Intuition")})&" + "&(1+{tabs_sum("P")}+Magic!$H$60)&"D6"', bold=True)
# Dermal Deposits (racial or bought): +1 natural armor (Core p.71)
_dd = (f'IF(OR(ISNUMBER(SEARCH("Dermal Deposits",IFERROR(INDEX(Metatypes!$L$4:$L${3+NMT},MATCH($B$8,{MT_A},0)),""))),'
       f'COUNTIF($A${PF}:$A${PL},"Dermal Deposits")>0),1,0)')
# Mystic Armor +1 per level (Core p.157); Penetrating Strike +1 AR per level in close combat (Street Wyrd p.83)
srow(28, "Defense Rating (Body + armor)", f"={AV('Body')}+" + tabs_sum("Q") + "+" + _dd + "+" + PWL("Mystic Armor"))
srow(29, "Attack Rating, unarmed", f"={AV('Reaction')}+{AV('Strength')}+{PWL('Penetrating Strike')}")
srow(30, "Composure (WIL+CHA)", f"={AV('Willpower')}+{AV('Charisma')}")
srow(31, "Judge Intentions (WIL+INT)", f"={AV('Willpower')}+{AV('Intuition')}+{PWL('Lie Detector')}")     # Lie Detector, Smooth Operations p.111
srow(32, "Memory (LOG+INT)", f"={AV('Logic')}+{AV('Intuition')}")
srow(33, "Lift/Carry (BOD+WIL)", f"={AV('Body')}+{AV('Willpower')}")
# game master's optional rule (alternative condition monitors): 6 + Body / 6 + Willpower
srow(34, "Physical boxes 8+⌈BOD/2⌉ (+Built Tough)", f"=IF({GM_ON('alt_monitors')},6+{AV('Body')},8+ROUNDUP({AV('Body')}/2,0))+{bt}")
srow(35, "Stun boxes 8+⌈WIL/2⌉ (−Glass Jaw)", f'=IF({GM_ON("alt_monitors")},6+{AV("Willpower")},8+ROUNDUP({AV("Willpower")}/2,0))-COUNTIF($A${NF}:$A${NL},"Glass Jaw")')
srow(36, "Overflow boxes (BOD×2, +Will to Live)", f'=2*{AV("Body")}+2*SUMIF($A${PF}:$A${PL},"Will to Live",$C${PF}:$C${PL})+2*COUNTIFS($A${PF}:$A${PL},"Will to Live",$C${PF}:$C${PL},"")')
srow(37, "Matrix attribute restriction", f'=IFERROR(INDEX($B${NF}:$B${NL},MATCH("Defective Attribute",$A${NF}:$A${NL},0))&" can\'t be boosted (Defective Attribute)","—")')
B["Q37"].comment = Comment("Defective Attribute (Hack & Slash p.85): the chosen Matrix attribute (Data Processing or Firewall) can never be boosted by "
                           "cyberprograms, complex forms, echoes or sprite powers, on any device or living persona.", "Builder")
B["Q37"].alignment = Alignment(wrap_text=True, vertical="center")
# Damage Resistance (soak, Core p.105): Body; bone lacing (Core p.287: plastic +1, aluminum / titanium +2) and bone density augmentation
# (Core p.292: +Rating) add only against physical damage; Stone Bones (Deus ex Arcana p.114) +1 die. Game master's ruling (Gear - Summary
# game master's rulings, user's request Dec 2026, off by default): a positive Defense Rating from armor (DR less Body) replaces Body.
_wa = lambda n_: f"COUNTIF('Gear - Ware'!$A${AF}:$A${ALR},\"{n_}\")"
_bones = ("+".join(f"{b_}*{_wa(n_)}" for n_, b_ in SOAK_LACING)
          + f"+SUMIF('Gear - Ware'!$A${AF}:$A${ALR},\"{SOAK_DENSITY}\",'Gear - Ware'!$B${AF}:$B${ALR})")
# the armor part of Defense Rating (less Body), without bone lacing's Defense: lacing isn't armor
_armor_dr = tabs_sum("Q") + "+" + _dd + f"-SUMIFS('Gear - Ware'!$Q${AF}:$Q${ALR},'Gear - Ware'!$CP${AF}:$CP${ALR},\"lacing\")+" + PWL("Mystic Armor")
_soak = f"IF(AND({GM_ON('soak_armor')},({_armor_dr})>0),{_armor_dr},{AV('Body')})+IF(COUNTIF($A${PF}:$A${PL},\"Stone Bones\")>0,1,0)"
srow(38, "Damage Resistance vs Physical (soak)", f"={_soak}+{_bones}")
srow(39, "Damage Resistance vs Stun (soak)", f"={_soak}")
B["Q38"].comment = Comment("Roll Body; each 5 or 6 takes 1 off the damage (Core p.105). Bone lacing (Core p.287) and bone density augmentation (p.292) "
                           "add against physical damage; Stone Bones +1 die. Armor adds nothing (it's in Defense Rating) unless your game master "
                           "rules otherwise (Gear - Summary, game master's rulings). Toughness gives +1 Edge on the test, not a die.", "Builder")

section(B, 40, 16, "VALIDATION", 3)
checks = [
    ("Priorities / creation method", '=IF(COUNTIF($D$13:$D$18,"OK")=6,"OK","See section 2")'),
    ("Adjustment points", f'=IF(F{R_T}>F{R_T+1},"Overspent "&F{R_T}&"/"&F{R_T+1},IF(F{R_T}<F{R_T+1},"Unspent "&(F{R_T+1}-F{R_T}),"OK"))'),
    ("Attribute points", f'=IF(G{R_T}>G{R_T+1},"Overspent "&G{R_T}&"/"&G{R_T+1},IF(G{R_T}<G{R_T+1},"Unspent "&(G{R_T+1}-G{R_T}),"OK"))'),
    ("Attribute rows", '=IF(COUNTIF($N$21:$N$30,"OK")=10,"OK","See Attributes")'),
    ("One attribute at max", f'=IF(B{R_T+2}>{MANY_T},B{R_T+2}&" at max","OK")'),
    ("Skill points", f'=IF(D{SKP_ROW}>E{SKP_ROW},"Overspent "&D{SKP_ROW}&"/"&E{SKP_ROW},IF(D{SKP_ROW}<E{SKP_ROW},"Unspent "&(E{SKP_ROW}-D{SKP_ROW}),"OK"))'),
    ("Skill rows", f'=IF(COUNTIF($N${SK_FIRST}:$N${SK_LAST},"OK")={len(SKILLS)},"OK","See Skills")'),
    ("One skill at max", f'=IF(B{SKP_ROW+1}>{MANY_S},B{SKP_ROW+1}&" skills at max","OK")'),
    ("Specializations (Point Buy: max 1)", f'=IF(AND({PB},COUNTIF($G${SK_FIRST}:$G${SK_LAST},"?*")>1),"Point Buy allows 1 specialization","OK")'),
    ("Knowledge skills", f"=E{KN_ROW}"),
    ("Qualities (max 6)", f'=IF(C{QT}>6,C{QT}&" qualities","OK")'),
    ("Quality rows", f'=IF(COUNTIF($I${PF}:$I${PL},"?*")+COUNTIF($I${NF}:$I${NL},"?*")=COUNTIF($I${PF}:$I${PL},"OK")+COUNTIF($I${NF}:$I${NL},"OK"),"OK","See Qualities")'),
    ("Net quality bonus ≤ 20", f'=IF(H{QT}-G{QT}>20,"Net bonus "&(H{QT}-G{QT}),"OK")'),
    # Core p.67: Charisma x 6 points to spend on contacts at creation, all of them (like the free knowledge picks)
    ("Contacts", f'=IF(Career!$B$4="Yes","OK",IF(E{CON_ROW}>F{CON_ROW},"Overspent "&E{CON_ROW}&"/"&F{CON_ROW},IF(COUNTIF($F${CF_}:$F${CL_},"?*")<>COUNTIF($F${CF_}:$F${CL_},"OK"),"See Contacts",'
                 f'IF(E{CON_ROW}<F{CON_ROW},"Unspent "&E{CON_ROW}&"/"&F{CON_ROW},"OK"))))'),
    ("Karma", "=R13"),
    ("Nuyen", "=R20"),
    ("Essence", "=R24"),
    ("Gear & item tabs", "=" + "".join(f'IF(COUNTIF({q(n)}!$R${f}:$R${l},"?*")-COUNTIF({q(n)}!$R${f}:$R${l},"Status")<>COUNTIF({q(n)}!$R${f}:$R${l},"OK"),"See {n} tab",' for n, f, l, t in ITEM_TABS) + '"OK"' + ")" * len(ITEM_TABS)),
    ("Spells / powers / forms", '=IF(Magic!$C$17<>"OK",Magic!$C$17,IF(COUNTIFS(Magic!$A$45:$A$59,"<>",Magic!$I$45:$I$59,"<>OK")>0,"See Adept powers","OK"))'),
    ("Transhumanism", f'=IF(LEFT($F${TH_R},4)="Hole","OK",$F${TH_R})'),
    ("Initiation / submersion", f"=$D${IN_R}"),
    ("Missions limits (if Missions play)", f'=IF(COUNTIF($D${MS_FIRST}:$D${MS_LAST},"Over*")>0,"See section 11","OK")'),
    # user's choice (Nov 2026): a lifestyle with at least 1 month prepaid at creation (kept last: the app reads checks by position)
    ("Lifestyle (at least 1 month)", '=IF(Career!$B$4="Yes","OK",IF(\'Gear - Summary\'!$C$5="","No lifestyle",IF(N(\'Gear - Summary\'!$C$6)<1,"Prepay at least 1 month","OK")))'),
]
for i, (t, f_) in enumerate(checks):
    r = 41 + i
    label(B[f"P{r}"], t)
    fx(B[f"Q{r}"], f_)
CHK_LAST = 41 + len(checks) - 1
status_fmt(B, f"Q41:Q{CHK_LAST}")
status_fmt(B, "R13"); status_fmt(B, "R20"); status_fmt(B, "R24")
r = CHK_LAST + 2
label(B[f"P{r}"], "CHARACTER IS LEGAL?", bold=True)
fx(B[f"Q{r}"], f'=IF(COUNTIF(Q41:Q{CHK_LAST},"OK")={len(checks)},"OK","Not yet")', bold=True)
status_fmt(B, f"Q{r}")
LEGAL_CELL = f"Build!$Q${r}"
B.freeze_panes = "B4"

# ------------------------------ MAGIC ---------------------------------
title(M, "Magic & Resonance", "Spells, adept powers and complex forms. Limits follow Core p.65-66: spells = Magic x 2 (priority Magic), adepts get PP = Magic.")
widths(M, {"A": 30, "B": 20, "C": 16, "D": 11, "E": 11, "F": 14, "G": 11, "H": 12, "I": 28})
section(M, 3, 1, "OVERVIEW", 3)
mrows = [
    ("Magic / Resonance type", "=Build!$B$9", False),
    ("Priority rating (for free picks)", f"=IF(ISNUMBER(Build!$C${r_mag}),Build!$C${r_mag},0)", False),
    ("Current rating after Essence", "=Build!$Q$23", False),
    ("Tradition (magicians)", None, True),
    ("Drain pool (WIL + tradition attr.)", f'=IF(B7="","",{AV("Willpower").replace("$L","Build!$L")}+IF(ISNUMBER(SEARCH("(Logic)",B7)),{AV("Logic").replace("$L","Build!$L")},{AV("Charisma").replace("$L","Build!$L")}))', False),
    ("Fading pool (WIL + LOG)", f'=IF(B4="Technomancer",{AV("Willpower").replace("$L","Build!$L")}+{AV("Logic").replace("$L","Build!$L")},"")', False),
    ("Mentor spirit (if quality taken)", None, True),
    ("Mystic adept: Magic put into powers", None, True),
    ("Mentor: a mystic adept's advantage", None, True),
]
for i, (t, f_, isin) in enumerate(mrows):
    r = 4 + i
    label(M[f"A{r}"], t, bold=True)
    if isin:
        inp(M[f"B{r}"], center=False)
    else:
        link(M[f"B{r}"], f_)
dv_list(M, "B7", "=" + LR["Tradition"])
# mentor spirit (user's request, Dec 2026; mentors.py): pick one (typed names are kept but get no rules), with the Mentor Spirit
# quality (Core p.73), the Awakened only; a mystic adept chooses the magician or adept advantage (Core p.162, B12)
dv_list(M, "B10", "=" + LR["Mentor spirits"], strict=False, prompt="Pick your mentor spirit (needs the Mentor Spirit quality, Core p.73).")
dv_list(M, "B12", '"' + ",".join(MENTOR_SIDES) + '"', prompt="Mystic adepts: which advantage of the mentor spirit you took (Core p.162).")
MEN_I = f"MATCH($B$10,{LR['Mentor spirits']},0)"
fx(M["C10"], f'=IF(B10="","",IF(ISNA({MEN_I}),"Not in list (no rules applied)",IF(OR(B4="",B4="Mundane",B4="Technomancer"),"The Awakened only",'
             f'IF(COUNTIF(Build!$A${PF}:$A${PL},"Mentor Spirit")=0,"Take the Mentor Spirit quality (Core p.73)",'
             f'IF(AND(B4="Mystic Adept",B12=""),"Mystic adepts: choose the magician or adept advantage","OK")))))')
status_fmt(M, "C10")
# the adept advantage's free power applies to adepts, and to mystic adepts who chose it
MEN_ADEPT = 'AND($C$10="OK",OR($B$4="Adept",AND($B$4="Mystic Adept",$B$12="Adept")))'
MPB = 'Build!$B$10="Point Buy"'
MAGR = f"Build!$I${ATT_ROWS['Magic/Resonance']}"
section(M, 3, 4, "POINT BUY ONLY (Companion p.29)", 5)
pbrows = [("Power points bought (4 CP each; 8 for mystic adepts)", None),
          ("Spells / complex forms bought with CP (2 CP each)", None),
          ("CP spent on this tab", f'=IF({MPB},N(H4)*IF(B4="Mystic Adept",8,4)+N(H5)*2,0)'),
          ("Spells / forms paid with Karma (5 each)", f'=IF({MPB},5*MAX(0,C15+B18-N(H5)),0)')]
for i, (t, f_) in enumerate(pbrows):
    r = 4 + i
    M.merge_cells(start_row=r, start_column=4, end_row=r, end_column=7)
    label(M[f"D{r}"], t, bold=True)
    for c in "EFG":
        M[f"{c}{r}"].border = BOX
    if f_ is None:
        inp(M[f"H{r}"])
    else:
        fx(M[f"H{r}"], f_, bold=True)
section(M, 13, 1, "LIMITS", 3)
header(M, 14, 1, ["", "Allowed", "Chosen"])
label(M["A15"], "Spells / rituals", True)
fx(M["B15"], f'=IF({MPB},IF(OR(B4="Full Magician",B4="Aspected Magician"),{MAGR}*2,IF(B4="Mystic Adept",MAX(0,{MAGR}-N(H4))*2,0)),IF(OR(B4="Full Magician",B4="Aspected Magician"),B5*2,IF(B4="Mystic Adept",MAX(0,B5-ROUNDUP(MAX(0,ROUND(6-Build!$Q$24,5)),0)-N(B11))*2,0)))')     # mystic adept: Priority Magic less Essence loss (Core p.66)
fx(M["C15"], '=COUNTIF(A21:A40,"?*")')
label(M["A16"], "Power points (adepts)", True)
# game master's optional rule (alternate mystic adept, Companion p.149): 0.5 PP per point of Magic put into powers, plus 0.5 per
# point Magic is raised (adjustment points or Karma at creation)
fx(M["B16"], f'=IF({MPB},IF(OR(B4="Adept",B4="Mystic Adept"),N(H4),0),IF(B4="Adept",B6,IF(B4="Mystic Adept",IF({GM_ON("alt_mystic_adept")},'
             f'0.5*MIN(N(B11),B6)+0.5*(N(Build!$F${_MAGROW})+N(Build!$H${_MAGROW})),MIN(N(B11),B6)),0)))'
             f'+IF(OR(B4="Adept",B4="Mystic Adept"),N(Build!$E${IN_R}),0)'
             # an adept's Magic raised in play adds power points (Core p.156; Career tab current - creation rating, career.py AT0 = 12)
             f'+IF(AND(Career!$B$4="Yes",B4="Adept"),Career!$C${12+names.index("Magic/Resonance")}-Career!$B${12+names.index("Magic/Resonance")},0)', "0.00")          # initiate grades taken as power points (Core p.168)
fx(M["C16"], "=SUM(E45:E59)-E61", "0.00")          # less the mentor spirit's free power (row 61)
label(M["A17"], "Complex forms", True)
fx(M["B17"], f'=IF(B4="Technomancer",IF({MPB},{MAGR},B5)*2,0)')
# the spell / complex form counts limit creation only: in play each new one costs 5 Karma on the Karma log (Core p.69)
fx(M["C17"], (f'=IF(AND(C15>B15,Career!$B$4<>"Yes"),"Too many spells",IF(C16>B16+0.0001,"Too many power points",IF(AND(COUNTIF(A64:A75,"?*")>B17,Career!$B$4<>"Yes"),"Too many complex forms",'
               f'IF(AND(NOT({MPB}),B4="Mystic Adept",N(B11)>B5),"Mystic PP > Magic",'
               f'IF(AND({MPB},N(H4)>{MAGR}),"PP bought > Magic",IF(AND({MPB},N(H5)>C15+B18),"More CP picks than spells/forms chosen","OK"))))))'))
label(M["A18"], "Complex forms chosen", True)
fx(M["B18"], '=COUNTIF(A64:A75,"?*")')
status_fmt(M, "C17")
M["D15"] = "Priority / Sum-to-Ten: spells & forms are free picks (Magic×2), no Karma buys (Core p.69). Point Buy: none free; 2 CP or 5 Karma each."
M["D15"].font = F(italic=True, size=9)

section(M, 19, 1, "SPELLS", 8)
header(M, 20, 1, ["Spell / ritual", "Category", "Subtype", "Type", "Range", "Duration", "Drain", "Damage", "Learned as (blank = spell)"])
for r in range(21, 41):
    inp(M[f"A{r}"], center=False); inp(M[f"I{r}"])
    for j, col in enumerate("BCDEFGH"):
        fx(M[f"{col}{r}"], f'=IF($A{r}="","",IFERROR(INDEX({SP_T},MATCH($A{r},{SP_N},0),{j+2})&"","?"))')
dv_list(M, "A21:A40", "=" + LR["Spells A-Z"])
# an alchemical formula is learned on its own, like a spell (Core p.130, p.143; user's request, Dec 2026): a row of its own, counted with the spells
dv_list(M, "I21:I40", '"Spell,Alchemical formula"', prompt="Alchemical formula: the spell learned for making preparations (Core p.149), counted like a spell. Blank = a spell.")

section(M, 43, 1, "ADEPT POWERS", 9)
_mw = lambda n_: PWL(n_).replace("Magic!", "")
header(M, 44, 1, ["Power", "Detail (skill / attribute)", "Level", "PP per level", "PP total", "Bonus attribute", "Bonus", "Init dice", "Status"])
for r in range(45, 60):
    inp(M[f"A{r}"], center=False); inp(M[f"B{r}"], center=False); inp(M[f"C{r}"])
    idx = f"MATCH($A{r},{AP_N},0)"
    fx(M[f"D{r}"], f'=IF(A{r}="",0,IFERROR(INDEX({AP_T},{idx},2),0))', "0.00")
    fx(M[f"E{r}"], f"=D{r}*IF(A{r}=\"\",0,MAX(1,N(C{r})))", "0.00")
    fx(M[f"F{r}"], f'=IF(A{r}="","",IFERROR(IF(INDEX({AP_T},{idx},4)="DETAIL",B{r},INDEX({AP_T},{idx},4)),""))')
    fx(M[f"G{r}"], f'=IF(F{r}="",0,IFERROR(INDEX({AP_T},{idx},5),0)*MAX(1,N(C{r})))')
    fx(M[f"H{r}"], f'=IF(A{r}="",0,IFERROR(INDEX({AP_T},{idx},6),0)*MAX(1,N(C{r})))')
    # level may not exceed the power's max level (Core p.157-158 table); DETAIL powers (Improved Physical Attribute) need an attribute
    # a single-level power taken again with the same detail adds nothing (user's request, Dec 2026): the later rows are flagged
    dup = "FALSE" if r == 45 else f'AND(INDEX({AP_T},{idx},3)=1,SUMPRODUCT(($A$45:$A${r-1}=A{r})*($B$45:$B${r-1}=B{r}))>0)'
    fx(M[f"I{r}"], f'=IF(A{r}="","",IF(ISNA({idx}),"Not in list",IF(MAX(1,N(C{r}))>INDEX({AP_T},{idx},3),"Max level "&INDEX({AP_T},{idx},3),'
                   f'IF(AND(INDEX({AP_T},{idx},4)="DETAIL",ISNA(MATCH(B{r},{LR["Attribute"]},0))),"Pick the attribute in Detail",'
                   f'IF({dup},"Already taken: a second one adds nothing",'
                   # Improved Ability (Core p.158): a skill in Detail, with at least one rank (at creation; ranks only grow in play)
                   f'IF(AND(LEFT(A{r},16)="Improved Ability",TRIM(B{r})=""),"Pick the skill in Detail",'
                   f'IF(AND(LEFT(A{r},16)="Improved Ability",Career!$B$4<>"Yes",IFERROR(INDEX(Build!$F${SK_FIRST}:$F${SK_FIRST+len(SKILLS)-1},MATCH(TRIM(B{r}),Build!$A${SK_FIRST}:$A${SK_FIRST+len(SKILLS)-1},0))=0,FALSE)),"Needs a rank in the skill",'
                   # Improved Reflexes doesn't combine with other Initiative / Reaction boosts (Core p.157): ware with init dice or a Reaction bonus
                   f'IF(AND(A{r}="Improved Reflexes",SUM(\'Gear - Ware\'!$P${AF}:$P${ALR})+SUMIFS(\'Gear - Ware\'!$O${AF}:$O${ALR},\'Gear - Ware\'!$N${AF}:$N${ALR},"*Reaction*")>0),"Can\'t be combined with other Initiative or Reaction boosts",'
                   # prerequisites (Street Wyrd p.80-81, Deus ex Arcana p.168); Multi-Targeting at most the Improved Reflexes levels (Deadly Arts p.171)
                   f'IF(AND(OR(A{r}="Elemental Strike (Element)",A{r}="Toxic Strike"),{_mw("Killing Hands")}=0),"Needs Killing Hands",'
                   f'IF(AND(A{r}="Kinesics Mastery",{_mw("Kinesics")}=0),"Needs Kinesics",'
                   f'IF(AND(A{r}="Multi-Targeting",{_mw("Improved Reflexes")}=0),"Needs Improved Reflexes",'
                   f'IF(AND(A{r}="Multi-Targeting",{_mw("Multi-Targeting")}>{_mw("Improved Reflexes")}),"At most "&{_mw("Improved Reflexes")}&" levels (your Improved Reflexes)","OK"))))))))))))')
status_fmt(M, "I45:I59")
dv_list(M, "A45:A59", "=" + LR["Adept powers A-Z"])
dv_list(M, "B45:B59", "=" + LR["Attribute"].replace("$J$4", "$J$4"), prompt="For Improved Physical Attribute pick the attribute; otherwise type the skill/sense.")
for dvv in M.data_validations.dataValidation:
    if "B45" in str(dvv.sqref):
        dvv.showErrorMessage = False
label(M["A60"], "Totals", True)
fx(M["E60"], "=SUM(E45:E59)", "0.00", bold=True)
# the mentor spirit's free adept power (mentors.py): up to its free levels / rows of that power (with an allowed detail) cost nothing
label(M["A61"], "Free from the mentor spirit", True)
_mp = f"INDEX({MEN_T},{MEN_I},2)"
_md = f"INDEX({MEN_T},{MEN_I},4)&\"\""
fx(M["E61"], f'=IF({MEN_ADEPT},IFERROR(MIN(INDEX({MEN_T},{MEN_I},3),SUMPRODUCT(($A$45:$A$59={_mp})*((({_md})="")+ISNUMBER(SEARCH("|"&$B$45:$B$59&"|",{_md}))>0)'
             f'*(($C$45:$C$59>1)*($C$45:$C$59-1)+1)))*INDEX({AP_T},MATCH({_mp},{AP_N},0),2),0),0)', "0.00", bold=True)
fx(M["H60"], "=SUM(H45:H59)", bold=True)

section(M, 62, 1, "COMPLEX FORMS", 3)
header(M, 63, 1, ["Complex form", "Fade value", "Duration"])
for r in range(64, 76):
    inp(M[f"A{r}"], center=False)
    fx(M[f"B{r}"], f'=IF($A{r}="","",IFERROR(INDEX({CF_T},MATCH($A{r},{CF_N},0),2)&"","?"))')
    fx(M[f"C{r}"], f'=IF($A{r}="","",IFERROR(INDEX({CF_T},MATCH($A{r},{CF_N},0),3),"?"))')
dv_list(M, "A64:A75", "=" + LR["Complex forms A-Z"])

# metamagics (user's request, Dec 2026): one per initiate grade (Core p.166), less the grades an adept / mystic adept took as power points
# (Core p.168, Build E{IN_R}); who may learn each (METAMAGICS); learned once unless noted; the count is checked at creation only
section(M, 77, 1, "METAMAGICS / ECHOES (one per initiate grade, Core p.166; one echo per submersion grade, p.195)", 3)
header(M, 78, 1, ["Metamagic / echo", "Source", "Status"])
_MM_ALLOWED = f'MAX(0,N(Build!$A${IN_R})-IF(OR($B$4="Adept",$B$4="Mystic Adept"),N(Build!$E${IN_R}),0))'
for r in range(79, 91):
    inp(M[f"A{r}"], center=False)
    mi = f"MATCH($A{r},{LR['Metamagics A-Z']},0)"
    who = f"INDEX({MM_T},{mi},2)"
    again = "FALSE" if r == 79 else f'AND(INDEX({MM_T},{mi},3)="No",COUNTIF($A$79:$A${r-1},$A{r})>0)'
    fx(M[f"B{r}"], f'=IF($A{r}="","",IFERROR(INDEX({MM_T},{mi},4),"?"))')
    fx(M[f"C{r}"], f'=IF($A{r}="","",IF(ISNA({mi}),"Not in list",'
                   f'IF(AND({who}="adept",$B$4<>"Adept",$B$4<>"Mystic Adept"),"{METAMAGIC_WHO_MSG["adept"]}",'
                   f'IF(AND({who}="magician",$B$4<>"Full Magician",$B$4<>"Aspected Magician",$B$4<>"Mystic Adept"),"{METAMAGIC_WHO_MSG["magician"]}",'
                   f'IF(AND({who}="technomancer",$B$4<>"Technomancer"),"{METAMAGIC_WHO_MSG["technomancer"]}",'
                   f'IF(AND({who}<>"technomancer",OR($B$4="",$B$4="Mundane",$B$4="Technomancer")),"{METAMAGIC_WHO_MSG["awakened"]}",'
                   f'IF({again},"Already learned (once only)",'
                   # an echo that needs others first (Hack & Slash p.67-69): Lists DE / DF
                   f'IF(AND(INDEX({MM_T},{mi},5)&""<>"",COUNTIF($A$79:$A$90,INDEX({MM_T},{mi},5)&"")=0),"Needs "&INDEX({MM_T},{mi},5),'
                   f'IF(AND(INDEX({MM_T},{mi},6)&""<>"",COUNTIF($A$79:$A$90,INDEX({MM_T},{mi},6)&"")=0),"Needs "&INDEX({MM_T},{mi},6),'
                   f'IF(AND(Career!$B$4<>"Yes",COUNTIF($A$79:$A{r},"?*")>{_MM_ALLOWED}),"More metamagics than grades allow","OK"))))))))))')
status_fmt(M, "C79:C90")
dv_list(M, "A79:A90", "=" + LR["Metamagics A-Z"])
M.freeze_panes = "A4"

# ------------------------------- GEAR ---------------------------------
title(G, "Gear & Lifestyle", "Budget, lifestyle and the cost totals of every Gear - tab. Items are picked on the Gear - tabs (Armor, Weapons, Drugs, Vehicles, Commlinks, Cyberdecks, Software, Electronics, ID, Tools, Misc, Magical, Ware).")
for _ws in (G, ARM, WP, DRG, VEH, *EXW.values(), AU):
  widths(_ws, {"A": 34, "B": 8, "C": 7, "D": 12, "E": 10, "F": 15, "G": 7, "H": 8, "I": 12, "J": 13, "K": 9, "L": 46, "M": 10, "N": 12, "O": 8,
           "P": 8, "Q": 9, "R": 20, "S": 6, "T": 6, "U": 6, "V": 22, "W": 22, "X": 12, "Y": 22, "Z": 12, "AA": 6})
  for _c in ("S", "T", "U", "AB", "AC", "AD", "AE", "AF", "AG", "AH", "AI", "AJ", "AK", "AL", "AM", "AN", "AO", "AP", "AQ", "AR", "AS", "AT", "AU", "AV", "AW",
             "AX", "AY", "AZ", "BA", "BB", "BC", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BK", "BL", "BM", "BN", "BO", "BP", "BQ", "BR", "BS", "BT",
             "BU", "BV", "BW", "BX", "BY", "BZ"):
    _ws.column_dimensions[_c].hidden = True   # helper columns (lookup row, weapon/augmentation counters, weapon+accessory order)
section(G, 3, 1, "BUDGET", 3)
label(G["A4"], "Nuyen available (resources + Karma)", True)
link(G["C4"], "=Build!$Q$16+Build!$Q$17", '#,##0"¥"')
label(G["A5"], "Lifestyle", True); inp(G["C5"]); dv_list(G, "C5", "=" + LR["Lifestyle"])
label(G["A6"], "Months prepaid", True); inp(G["C6"])
label(G["A7"], "Lifestyle cost", True)
fx(G["C7"], f'=MAX(0,IFERROR(VLOOKUP(C5,{LIFE_T},2,FALSE),0)-IF(COUNTIF(Magic!$A$45:$A$59,"Sustenance")>0,250,0))*N(C6)', '#,##0"¥"')     # Sustenance: 250¥ a month less, Street Wyrd p.83
label(G["A8"], "Nuyen remaining", True)
link(G["C8"], "=Build!$Q$20", '#,##0"¥"', bold=True)
# GAME MASTER'S RULINGS (user's request, Dec 2026): optional rules, one row each (Yes / No, blank = No), with their explanation;
# a cell that turns every one on; the shield count first (blank = 3; Body Shop p.49 says 2)
section(G, GM0, 1, "GAME MASTER'S RULINGS (optional rules: Yes = in use; blank / No = by the book)", 18)
def _gm_row(r_, text, expl, yesno=True):
    label(G[f"A{r_}"], text, True); inp(G[f"C{r_}"])
    if yesno:
        dv_list(G, f"C{r_}", "=" + LR["Yes/No"])
    G.merge_cells(f"A{r_}:B{r_}"); G.merge_cells(f"C{r_}:E{r_}"); G.merge_cells(f"F{r_}:R{r_}")
    for c in "DE":
        G[f"{c}{r_}"].border = BOX
    G[f"F{r_}"] = expl
    G[f"F{r_}"].font = F(size=9); G[f"F{r_}"].alignment = Alignment(wrap_text=True, vertical="top")
    G.row_dimensions[r_].height = 14 * max(1, -(-len(expl) // 150), -(-len(text) // 38))          # A:B ~42 wide, F:R ~160
    G[f"A{r_}"].alignment = Alignment(wrap_text=True, vertical="top")
_gm_row(GM0 + 1, "Turn on every optional rule below", "Yes turns every optional rule below on, whatever its own cell says.")
_gm_row(GM0 + 2, "Shields counting toward DR (blank = 3)", "How many shields count toward Defense Rating at once, the best first "
        "(deployed wrist shields +4, then hand-held ones +2). Body Shop p.49 says two; blank = 3. At most two wrist shields either way.", False)
_KIND = {"calc": "Changes the build's numbers.", "show": "Shows extra figures in the app."}
for o_, t_ in GM_ORIGINS:          # title row: its C cell turns every rule of the block on
    _gm_row(GM_ORIGIN_ROW[o_], t_.upper(), f"Yes turns every rule in this block on, whatever its own cell says.")
    G[f"A{GM_ORIGIN_ROW[o_]}"].font = F(bold=True, size=12)
    G.row_dimensions[GM_ORIGIN_ROW[o_]].height = 30
for (o_, sec_), r_ in GM_SEC_ROW.items():
    label(G[f"A{r_}"], sec_.upper(), True)
    for c in "ABCDEFGHIJKLMNOPQR":
        G[f"{c}{r_}"].fill = HDR_FILL
    G[f"A{r_}"].font = F(bold=True, color="FFFFFF")
for k_, sec_, title_, src_, expl_, kind_ in GM_RULES:
    _gm_row(GM_ROW[k_], title_, f"({src_}) {expl_} {_KIND[kind_]}")
# Totals box (top right of the budget)
section(G, 3, 7, "TOTALS", 5)
tot_rows = [("Armor cost (Gear - Armor tab)", f"={QARM}!$J${ART}", '#,##0"¥"'),
            ("Weapons cost (Gear - Weapons tab)", f"={QWP}!$J${WT}", '#,##0"¥"'),
            ("Drugs cost (Gear - Drugs tab)", f"={QDRG}!$J${DT}", '#,##0"¥"'),
            ("Vehicles cost (Gear - Vehicles tab)", f"={QVEH}!$J${VT}", '#,##0"¥"'),
            *[(f"{t[7:]} cost ({t} tab)", f"={q(t)}!$J${EXTRA[t][3]}", '#,##0"¥"') for t, a in EXTRA_TABS],
            ("Ware cost (Gear - Ware tab)", f"={QWARE}!$J${AT}", '#,##0"¥"')]
tot_rows.sort(key=lambda t_: t_[0].lower())          # same order as the tabs (alphabetical)
tot_rows.append(("Total spent", f"=SUM(K4:K{3 + len(tot_rows)})", '#,##0"¥"'))
for i, (t, f_, fmt) in enumerate(tot_rows):
    r = 4 + i
    G.merge_cells(start_row=r, start_column=7, end_row=r, end_column=10)
    label(G[f"G{r}"], t, bold=True)
    for c in "HIJ":
        G[f"{c}{r}"].border = BOX
    fx(G[f"K{r}"], f_, fmt, bold=(i == len(tot_rows) - 1))
def _box(ws, rows, status):
    for i, (t, f_, fmt) in enumerate(rows):
        r = 4 + i
        ws.merge_cells(start_row=r, start_column=7, end_row=r, end_column=10)
        label(ws[f"G{r}"], t, bold=True)
        for c in "HIJ":
            ws[f"{c}{r}"].border = BOX
        fx(ws[f"K{r}"], f_, fmt, bold=(i in (0, 4)))
    fx(ws["K9"], status)
    ws.merge_cells(start_row=9, start_column=7, end_row=9, end_column=10)
    label(ws["G9"], "Essence status", bold=True)
    for c in "HIJ":
        ws[f"{c}9"].border = BOX
    status_fmt(ws, "K9")

for r in range(4, 10):
    G.merge_cells(start_row=r, start_column=1, end_row=r, end_column=2)
    G.merge_cells(start_row=r, start_column=3, end_row=r, end_column=5)
    for c in "DE":
        G[f"{c}{r}"].border = BOX

# ------------------------------- WEAPONS ----------------------------
title(WP, "Weapons", "Melee weapons, shields, ranged weapons and weapon accessories. Pick items from each area's dropdown. Availability above 6 is not allowed at creation (Core p.66).")
section(WP, 3, 1, "BUDGET", 3)
label(WP["A4"], "Nuyen remaining", True)
link(WP["C4"], "=Build!$Q$20", '#,##0"¥"', bold=True)
label(WP["A5"], "Weapons cost", True)
fx(WP["C5"], f"=$J${WT}", '#,##0"¥"')
for r in range(4, 6):
    WP.merge_cells(start_row=r, start_column=1, end_row=r, end_column=2)
    WP.merge_cells(start_row=r, start_column=3, end_row=r, end_column=5)
    for c in "DE":
        WP[f"{c}{r}"].border = BOX

def _simple_top(ws, ttl, sub, rows):
    title(ws, ttl, sub)
    section(ws, 3, 1, "BUDGET", 3)
    label(ws["A4"], "Nuyen remaining", True)
    link(ws["C4"], "=Build!$Q$20", '#,##0"¥"', bold=True)
    for i, (t, f_, fmt) in enumerate(rows):
        label(ws[f"A{5+i}"], t, True); fx(ws[f"C{5+i}"], f_, fmt)
    for r in range(4, 5 + len(rows)):
        ws.merge_cells(start_row=r, start_column=1, end_row=r, end_column=2)
        ws.merge_cells(start_row=r, start_column=3, end_row=r, end_column=5)
        for c in "DE":
            ws[f"{c}{r}"].border = BOX
_simple_top(ARM, "Armor", "Body armor, clothing, helmets and armor accessories. Armor doesn't stack: the best body armor counts, plus helmets/shields/accessories (Core p.266). Availability above 6 is not allowed at creation (Core p.66).",
            [("Armor cost", f"=$J${ART}", '#,##0"¥"'), ("Defense from armor", f"=$Q${ART}", "0")])
_simple_top(DRG, "Drugs", "Drugs, toxins and slap patches. Availability above 6 is not allowed at creation (Core p.66).",
            [("Drugs cost", f"=$J${DT}", '#,##0"¥"')])
for _t, _a in EXTRA_TABS:
    _simple_top(EXW[_t], _t[7:] if _a != "Magical" else "Magical Gear", {"Tools": "Tool kits, shops and facilities.", "Misc": "Everything else: survival, climbing and other general gear.",
                              "Commlinks": "Commlinks (Device Rating, Data Processing / Firewall).", "Cyberdecks": "Cyberdecks (Device Rating, Attack / Sleaze, Data Processing / Firewall).", "Software": "Programs, autosofts and skillsofts.", "ID": "Fake SINs, licenses and other identification.", "Electronics": "Sensors, audio/visual gear, security and other electronics.",
                              "Magical": "Foci, reagents, lodge materials and other magical gear."}.get(_a, "") + " Availability above 6 is not allowed at creation (Core p.66).",
                [(f"{_t[7:]} cost", f"=$J${EXTRA[_t][3]}", '#,##0"¥"')])
_simple_top(VEH, "Vehicles & Drones", "Vehicles, drones and vehicle modifications. Availability above 6 is not allowed at creation (Core p.66).",
            [("Vehicles cost", f"=$J${VT}", '#,##0"¥"')])

# -------------------------------- WARE ----------------------------
title(AU, "Ware", "Cyberware, cyberlimbs, bioware, geneware and nanotech. Pick items from each area's dropdown. Grade (column D) sets Essence, cost and availability (Core p.282). Availability above 6 is not allowed at creation (Core p.66).")
section(AU, 3, 1, "BUDGET", 3)
label(AU["A4"], "Nuyen remaining", True)
link(AU["C4"], "=Build!$Q$20", '#,##0"¥"', bold=True)
label(AU["A5"], "Adapsin Therapy (Body Shop p.92)", True)
fx(AU["C5"], f'=IF(COUNTIF($A${AF}:$A${ALR},"Adapsin Therapy")>0,"Active: cyberware Essence −10%","Not taken")', center=False)
AU["C5"].comment = Comment("Adapsin Therapy (geneware, Body Shop p.92) takes 10 points off the grade's Essence multiplier for cyberware, cyberlimbs and "
                           "implant weapons (not bioware): Used 100% instead of 110%, Standard 90%, Alphaware 70%, Betaware 60%, Deltaware 40%.", "Builder")
ADAPSIN = f"{QWARE}!$C$5"
for r in range(4, 6):
    AU.merge_cells(start_row=r, start_column=1, end_row=r, end_column=2)
    AU.merge_cells(start_row=r, start_column=3, end_row=r, end_column=5)
    for c in "DE":
        AU[f"{c}{r}"].border = BOX
section(AU, 3, 7, "TOTALS", 5)
_box(AU, [("Ware cost", f"=$J${AT}", '#,##0"¥"'),
          ("Augmentation Essence", f"=$K${AT}", "0.00###"),
          ("Transhumanism Essence hole", f"=Build!$C${TH_R}", "0.00###"),
          ("Essence lost (after hole)", f"=Build!$E${TH_R}", "0.00###"),
          ("Essence remaining", "=Build!$Q$24", "0.00###")],
     '=IF(K8<=0,"Essence at 0 = dead",IF(K6>K5,"Hole "&TEXT(K6-K5,"0.0")&" unused","OK"))')
AU["K9"].comment = Comment("Essence remaining = 6 − (augmentation Essence − Transhumanism Essence hole). The hole comes from Build section 9.", "Builder")

GEAR_COLS = ["Item", "Rating", "Qty", "Grade", "In capacity? (no Essence)", "Category", "Avail", "Legality", "Unit cost", "Total cost", "Essence",
             "Stats / notes", "Capacity", "Bonus attribute", "Bonus", "Init dice", "Defense", "Status", "#", "wpn#", "aug#", "Book / page", "Skill / contents (hardwire, reflex recorder, auto-injector) · Fake SIN: its name · Fake license: the SIN it is on · Weapon accessory / vehicle mod: the weapon / vehicle it is on · Ware with a [Capacity] cost: the cyberlimb, cybereyes, cyberears or other ware with Capacity it sits in", "DV", "AR (Close/Near/Medium/Far/Extreme)", "Bought in play?", "play", "wkey", "mount", "ar0", "ar1", "ar2", "ar3", "ar4", "ar5", "arflat", "arsb", "arergo",
             "vmcat", "vmslots", "vmhp", "vmhost", "vmbody", "vmfreehp", "vmdrone", "vmover", "vmspare", "vmstatus", "vmextra",
             "vsstats", "vshand", "vsaccel", "vssi", "vstop", "vsbody", "vsarmor", "vspilot", "vssensor", "vsISI", "vsIH", "vsMTS", "vsSA", "vsMIL", "vsIA", "vsTSI", "vsIP", "vsES", "vstext", "vshandnew", "vson", "vsoff", "vsk", "cfseats", "cfnseats", "cfbase", "cfadded", "cfused", "cfrow",
             "cpcost", "cpbonus", "cpmax", "cpused", "cpkind", "cpaccept", "cpgroup", "cpinc_s", "cpinc_a", "cplimb_s", "cplimb_a",
             "cpdr", "cpdp", "cpfw", "cpcomm"]
# Incompatible augmentations (incompat.py): one row per (item, conflicts with) pair; D = both items are taken (Ware or Gear tab), E = lookup key
INC_PAIRS = INC_.pairs({g_[0] for g_ in GEAR})
table(INCS, ["Augmentation", "Can't be combined with", "Source", "Both taken?", "key"], [p_ for p_ in INC_PAIRS],
      {"A": 36, "B": 36, "C": 22, "D": 12, "E": 8},
      "Augmentations the books say can't be combined. The Gear - Ware tab flags an item when something it conflicts with is also taken.")
for i_ in range(len(INC_PAIRS)):
    r_ = 4 + i_
    # game master's optional rule (suprathyroid bonuses stack): the gland's pairs don't count
    _st = f'AND({GM_ON("suprathyroid_stack")},OR($A{r_}="{SUPRATHYROID}",$B{r_}="{SUPRATHYROID}"))'
    fx(INCS[f"D{r_}"], f'=IF({_st},"",IF(COUNTIF({QWARE}!$A${AF}:$A${ALR},$B{r_})>0,IF(COUNTIF({QWARE}!$A${AF}:$A${ALR},$A{r_})>0,"Yes",""),""))')
    fx(INCS[f"E{r_}"], f'=IF(D{r_}="Yes",A{r_},"")')
    INCS[f"E{r_}"].font = F(size=8, color="999999")
INCS.column_dimensions["E"].hidden = True
INC_KEY = f"Incompatible!$E$4:$E${3+len(INC_PAIRS)}"
INC_B = f"Incompatible!$B$4:$B${3+len(INC_PAIRS)}"
def tok_(sx, key):
    """Formula: the value after '<key> ' in a stats text, up to the next comma ('' if missing)."""
    at = f'SEARCH("{key} ",{sx})'
    return f'IFERROR(TRIM(MID({sx},{at}+{len(key) + 1},FIND(",",{sx}&",",{at})-{at}-{len(key) + 1})),"")'
for ws, _AR, F0, L0, T0 in ((ARM, AREA_ROWS_AR, ARF, ARLR, ART), (WP, AREA_ROWS_W, WF, WLR, WT), (DRG, AREA_ROWS_D, DF, DLR, DT), (VEH, AREA_ROWS_V, VF, VLR, VT), *[(EXW[t], v[0], v[1], v[2], v[3]) for t, v in EXTRA.items()], (AU, AREA_ROWS_A, AF, ALR, AT)):
    ITEM_ROWS = []
    ws.row_dimensions[F0 - 1].height = 8      # spacer; each section has its own column headings
    AREA_FILLS = {"Melee Weapons": "7B2D26", "Blades": "7B2D26", "Clubs": "6E3B2A", "Exotic Melee Weapons": "8A3A3A", "Unarmed Weapons": "6B2F40", "Shields": "5E4A3A", "Ranged Weapons": "A0522D", "Weapon Accessories": "B8733F", **{a_: "8C6A2E" for a_ in AMMO_TYPES}, "Armor": "3D5A80", "Armor Accessories": "5C7FA8", "Cyberware": "5B3E8C", "Cyber Eyeware": "4E3F9E", "Cyber Earware": "6A3F8C",
                  "Cyberlimbs": "7A3E9D", "Bioware": "2E6B3A", "Geneware": "8A5A12", "Nanotech": "1C6E8C", "Commlinks": "1F6F78", "Cyberdecks": "2A7F62", "Electronics": "37718E", "Software": "3B5BA5",
                  **{v_: "6B5B2E" for v_ in VEHICLE_TYPES}, **{d_: "5A6B2E" for d_ in DRONE_TYPES}, "Vehicle & Drone Mods": "7A6A3E", "Magical": "8C3F7F", "ID": "5E5E5E", "Tools": "6E5A3C", "Misc": "4A4A4A", "Drugs": "7D3C5A"}
    ITEM_ROWS = []
    _RSUBS = [('(Rating +1)/2', 'ROUNDUP(({R}+1)/2,0)'), ('(Rating/2)+1', 'ROUNDUP({R}/2,0)+1'), ('(Rating+2)', '({R}+2)'), ('(Rating/2)', 'ROUNDUP({R}/2,0)'), ('(Rating/3)', 'ROUNDUP({R}/3,0)'), ('(Rating/4)', 'ROUNDUP({R}/4,0)'), ('(Rating)', '{R}')]
    for k, (name, hr, a, b) in enumerate(_AR):
        ws.merge_cells(start_row=hr, start_column=1, end_row=hr, end_column=26)
        ws[f"A{hr}"] = f"{name.upper()}  ·  {', '.join(AREAS[AREA_IDX[name]][1])}"
        ws[f"A{hr}"].font = F(bold=True, color="FFFFFF")
        for j in range(1, 27):
            ws.cell(row=hr, column=j).fill = PatternFill("solid", fgColor=AREA_FILLS.get(name, "A0522D"))
        # column headings repeated under each section bar
        for j, lab in enumerate(GEAR_COLS, 1):
            if lab in ("#", "wpn#", "aug#", "play", "wkey", "mount") or lab.startswith(("ar", "vm", "vs", "cf", "cp")): continue           # hidden helper columns stay blank
            c = ws.cell(row=hr + 1, column=j, value="Worn? (No = not worn)" if ws is ARM and lab.startswith("In capacity") else "In use? (No = not in use)" if ws is WP and lab.startswith("In capacity") else "Bonded? (foci; Yes = bonded)" if ws is MAGW and lab.startswith("In capacity") else lab)
            c.font = F(bold=True, color="FFFFFF"); c.fill = HDR_FILL; c.border = BOX
            c.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)
        ws.row_dimensions[hr + 1].height = 48
        ITEM_ROWS += [(r, name) for r in range(a, b + 1)]
        dv_list(ws, f"A{a}:A{b}", "=" + AREA_DV[name])
    for r, AREA in ITEM_ROWS:
        inp(ws[f"A{r}"], center=False); inp(ws[f"B{r}"]); inp(ws[f"C{r}"]); inp(ws[f"D{r}"]); inp(ws[f"E{r}"])
        fx(ws[f"S{r}"], f'=IF(A{r}="",0,IFERROR(MATCH(A{r},{GL_N},0),0))')
        def gl(col):
            return f"INDEX({GLC(col)},$S{r})"
        ware = f'OR(F{r}="Cyberware",F{r}="Bioware",F{r}="Cyberlimb",F{r}="Implant Weapon")'
        grade = f'IF(D{r}="","Standard",D{r})'
        gcol = lambda k: f"IFERROR(VLOOKUP({grade},{GRADE_T},{k},FALSE),{1 if k < 4 else 0})"
        rating = f"N(B{r})"
        comm = "OR(" + ",".join(f'A{r}="{n_}"' for n_ in COMM_UPG + COMM_HACK) + ")"          # a commlink upgrade / hack
        prog_ = "OR(" + ",".join(f'A{r}="{n_}"' for n_ in PROGRAMS) + ")"          # a program (runs in a program slot)
        skso_ = "OR(" + ",".join(f'A{r}="{n_}"' for n_ in SKILLSOFTS) + ")"          # a skillsoft (on a skilljack)
        # a device that can sit in an implant (IMPLANT_DEV), and the implant it goes in
        dev_, imp_ = {CML: (f'F{r}="Commlink"', "Commlink implant"), DCK: (f'AND(F{r}="Cyberdeck",OR(A{r}="Core",N(CL{r})>0))', "Cyberdeck implant"),
                      ELX: (f'LEFT(A{r},5)="RCC: "', "RCC headware"), MSC: (f'A{r}="Medkit"', "Built-in medkit")}.get(ws, ("FALSE()", ""))
        # a commlink's notes: the upgrades / hack on it (Hack & Slash p.44)
        comm_note = ((f'&IF(SUMIFS({ELX_B},{ELX_A},"Armorlink",{ELX_W},A{r})>0,"Armorlink: +"&SUMIFS({ELX_B},{ELX_A},"Armorlink",{ELX_W},A{r})&" dice vs Matrix damage. ","")'
                      f'&IF(SUMIFS({ELX_B},{ELX_A},"Securelink",{ELX_W},A{r})>0,"Securelink: +"&SUMIFS({ELX_B},{ELX_A},"Securelink",{ELX_W},A{r})&" Firewall vs Hack actions. ","")'
                      f'&IF(SUMIFS({ELX_B},{ELX_A},"Stealthlink",{ELX_W},A{r})>0,"Stealthlink: Sleaze "&SUMIFS({ELX_B},{ELX_A},"Stealthlink",{ELX_W},A{r})&" (stealth only). ","")'
                      + "".join(f'&IF(COUNTIFS({ELX_A},"{h_}",{ELX_W},A{r})>0,"Hacked into: {h_}. ","")' for h_ in COMM_HACK))
                     if ws is CML else "")
        limb_note = f'&IF(N(CJ{r})>0,"Strength "&CJ{r}&", Agility "&CK{r}&". ","")' if ws is AU else ""
        if ws is AU:          # an implant's notes: the device in it (the first one naming it)
            limb_note += "".join(f'&IF(A{r}="{i_}",IFERROR("Holds: "&INDEX({_trng(t_, "A")},MATCH(A{r},{_trng(t_, "W")},0))&". ",""),"")'
                                 for i_, (w_, t_) in IMPLANT_DEV.items())
            limb_note += f'&IF(A{r}="Commlink implant","Includes a sim module. ","")'
        qty = f"IF(C{r}=\"\",1,N(C{r}))"
        bonded_ = f'AND(COUNTIF({FOCI_RNG},A{r})>0,E{r}="Yes")'
        bond_ifs, bond_close = "", ""
        if ws is MAGW:          # foci are on the Magical tab: CY = bonded foci in the row, CZ = their Force
            fx(ws[f"CY{r}"], f'=IF({bonded_},{qty},0)')
            fx(ws[f"CZ{r}"], f'=IF({bonded_},{qty}*{rating},0)')
            _cy, _cz = f"SUM($CY${F0}:$CY${L0})", f"SUM($CZ${F0}:$CZ${L0})"
            bond_ifs = (f'IF(AND({bonded_},{rating}>{MAGIC_NOW}),"Force above your Magic ("&{MAGIC_NOW}&"; Core p.154)",'
                        f'IF(AND({bonded_},{_cy}>{MAGIC_NOW}),"More bonded foci than your Magic ("&{MAGIC_NOW}&"; Core p.154)",'
                        f'IF(AND({bonded_},{_cz}>5*{MAGIC_NOW}),"Bonded foci\'s total Force above Magic x 5 ("&5*{MAGIC_NOW}&"; Core p.154)",'
                        f'IF(AND(E{r}="Yes",COUNTIF({FOCI_RNG},A{r})=0),"Only foci are bonded (column E)",')
            bond_close = "))))"
            # bonding Karma at creation (Core p.153 table: Force x 2 / 3 / 6), not for a focus bought in play
            fx(ws[f"CX{r}"], f'=IF(AND({bonded_},Z{r}<>"Yes"),{rating}*IFERROR(VLOOKUP(A{r},{BOND_T},2,FALSE()),0)*{qty},0)')
        fx(ws[f"F{r}"], f'=IF(S{r}=0,"",{gl("B")})')
        fx(ws[f"G{r}"], f'=IF(S{r}=0,0,ROUNDUP(ROUND({gl("F")}+{gl("G")}*{rating},6),0)+IF({ware},{gcol(4)},0))', '0;-0;""')
        fx(ws[f"H{r}"], f'=IF(S{r}=0,"",{gl("H")}&"")')
        doses = "+".join(f'(A{r}="{k}")*{v}' for k, v in INJ_DOSES.items())
        inj = f'OR({",".join(f"A{r}=" + chr(34) + k + chr(34) for k in INJ_DOSES)})'
        wm = f"MATCH(W{r},{GL_N},0)"
        is_drug = f'OR({",".join(f"W{r}=" + chr(34) + x + chr(34) for x in INJ_EXTRA)},IFERROR(INDEX({GLC("V")},{wm})="Drugs",FALSE))'
        contents = f'IF(AND({inj},{is_drug}),({doses})*INDEX({GLC("I")},{wm}),0)'     # doses x drug price (no grade multiplier)
        host_price = ""
        if ws is VEH:      # Double Clutch p.121-122 tires (drone/bike vs car/truck price), p.132 realistic features (Rating x Body x 1,000)
            low_ = f'OR(INDEX({GLC("B")},AP{r})="Drone",' + ",".join(f'INDEX({GLC("V")},AP{r})="{a_}"' for a_ in LOW_PRICE_AREAS) + ")"
            hrow_c = f'MATCH(W{r},$A${F0}:$A${L0},0)'
            harmor_ = (f'IFERROR(IF(VALUE(INDEX($BD${F0}:$BD${L0},{hrow_c}))&""=INDEX($BD${F0}:$BD${L0},{hrow_c}),VALUE(INDEX($BD${F0}:$BD${L0},{hrow_c})),0)'
                       f'+INDEX($BJ${F0}:$BJ${L0},{hrow_c}),0)')      # the vehicle's Armor + added Standard Armor (p.133)
            host_price = (f'+IF(F{r}<>"Vehicle Mod",0,IFERROR(VLOOKUP(A{r},{HPRICE_T},IF(AP{r}=0,3,IF({low_},2,3)),FALSE),0)'
                          + "".join(f'+IF(A{r}="{n_}",{rating}*AQ{r}*{v_},0)' for n_, v_ in COST_PER_RATING_BODY.items())
                          + "".join(f'+IF(A{r}="{n_}",AQ{r}*{v_},0)' for n_, v_ in COST_PER_BODY.items())
                          + "".join(f'+IF(A{r}="{n_}",{harmor_}*{v_},0)' for n_, v_ in COST_PER_ARMOR.items()) + ')')
        # Body Shop p.45: custom fitting costs 7,000¥ per point of the user's unaugmented Strength and Agility above 2, each counted up to its Rating
        _st_, _ag_ = f'Build!$I${ATT_ROWS["Strength"]}', f'Build!$I${ATT_ROWS["Agility"]}'
        fit = f'IF(A{r}="{CUSTOM_FIT}",{CUSTOM_FIT_COST}*(MAX(0,MIN({rating},{_st_})-2)+MAX(0,MIN({rating},{_ag_})-2)),0)'
        fx(ws[f"I{r}"], f'=IF(S{r}=0,0,({gl("I")}+{gl("J")}*{rating}+{fit})*IF({ware},{gcol(3)},1)+{contents}{host_price})', '#,##0;-#,##0;""')
        fx(ws[f"J{r}"], f'=I{r}*{qty}', '#,##0;-#,##0;""')
        unit_ess = f'(({gl("K")}+{gl("L")}*{rating})*IF({ware},{gcol(2)},1))'
        cyber = f'OR(F{r}="Cyberware",F{r}="Cyberlimb",F{r}="Implant Weapon")'
        adapsin = f'AND({cyber},LEFT({ADAPSIN},6)="Active")'
        # Adapsin Therapy takes 10 points off the grade multiplier: Used 110%->100%, Standard 100%->90%, Alpha 80%->70%, Beta 70%->60%, Delta 50%->40%
        unit_ess = f'(({gl("K")}+{gl("L")}*{rating})*IF({ware},{gcol(2)}-IF({adapsin},0.1,0),1))'
        # ware with a Capacity cost in brackets (or Bulk modification's +Rating) can sit in a cyberlimb / cybereyes / cyberears /
        # other ware with Capacity (named in column W, Core p.245): then it costs Capacity instead of Essence
        cap_item = (f'AND(F{r}="Armor Accessory",LEFT(M{r},1)="[")' if ws is ARM          # armor mods in armor's Capacity (Core p.266)
                    else f'AND(F{r}="Misc",LEFT(M{r},1)="[")' if ws is MSC          # vision / audio mods in worn optics / audio (Core p.274-276)
                    else f'AND({ware},OR(LEFT(M{r},1)="[",M{r}="+Rating"))')
        sided = f'ISNUMBER(MATCH(A{r},{LR["Sided limbs"]},0))'
        # fitted to a stack (user's choice, Dec 2026: "on all of them"): an accessory / mod / fitted item is on each of its host's
        # items, so it's bought once per host item: Total x the host's quantity (the host = the first row with that name, as elsewhere)
        _rA, _rC, _rF, _rCC = (f"${c_}${F0}:${c_}${L0}" for c_ in ("A", "C", "F", "CC"))
        _hm = f"MATCH(W{r},{_rA},0)"
        _hq = lambda rc_, m_: f'IFERROR(IF(INDEX({rc_},{m_})="",1,N(INDEX({rc_},{m_}))),1)'
        _cap_host = f'IFERROR(INDEX({_rCC},{_hm})<>"",FALSE())'
        if ws is WP: fitted_, hq_ = f'AND(F{r}="Weapon Accessory",W{r}<>"",COUNTIFS({_rA},W{r},{_rF},"Melee")+COUNTIFS({_rA},W{r},{_rF},"Ranged")>0)', _hq(_rC, _hm)
        elif ws is VEH: fitted_, hq_ = f'AND(F{r}="Vehicle Mod",W{r}<>"",COUNTIFS({_rA},W{r},{_rF},"Vehicle")+COUNTIFS({_rA},W{r},{_rF},"Drone")>0)', _hq(_rC, _hm)
        elif ws is AU: fitted_, hq_ = (f'OR(AND({cap_item},W{r}<>"",{_cap_host}),AND(A{r}="{CUSTOM_FIT}",W{r}<>"",ISNUMBER(MATCH(W{r},{{{fit_hosts}}},0)),COUNTIF({_rA},W{r})>0))', _hq(_rC, _hm))
        elif ws is ARM or ws is MSC: fitted_, hq_ = f'AND({cap_item},W{r}<>"",{_cap_host})', _hq(_rC, _hm)
        elif ws is ELX: fitted_, hq_ = f'AND({comm},W{r}<>"",COUNTIF({CML_A},W{r})>0)', _hq(CML_C, f"MATCH(W{r},{CML_A},0)")
        else: fitted_, hq_ = "FALSE()", "1"
        fx(ws[f"J{r}"], f'=I{r}*{qty}*IF({fitted_},{hq_},1)', '#,##0;-#,##0;""')
        fx(ws[f"K{r}"], f'=IF(OR(S{r}=0,E{r}="Yes",AND({cap_item},W{r}<>"")),0,ROUND({unit_ess},5)*{qty})', '0.00###;-0.00###;""')
        # grade multipliers shown on every ware row, e.g. "Alphaware: Essence 70% (Adapsin −10), Cost 120%, Avail +1. "
        grade_note = (f'IF({ware},{grade}&": Essence "&TEXT({gcol(2)}-IF({adapsin},0.1,0),"0%")&IF({adapsin}," (Adapsin −10)","")'
                      f'&", Cost "&TEXT({gcol(3)},"0%")&", Avail "&TEXT({gcol(4)},"+0;-0;+0")&". ","")')
        # Armor tab: what each worn piece does for Defense Rating (Core p.266; body armor doesn't stack: the first with the best Defense
        # is used), as the app's Gear page shows it (user's request, Dec 2026)
        worn_note = ""
        if ws is ARM:
            _bc = f'$F${F0}:$F${L0},"Armor",$CB${F0}:$CB${L0},"Yes",' + ",".join(f'$A${F0}:$A${L0},"<>{c_}"' for c_ in ("Securetech AAS", "SecureTech Invisi-Shield Armor"))
            _bc_up = (f'$F${F0}:F{r},"Armor",$CB${F0}:CB{r},"Yes",' + ",".join(f'$A${F0}:A{r},"<>{c_}"' for c_ in ("Securetech AAS", "SecureTech Invisi-Shield Armor"))
                      + f',$Q${F0}:Q{r},Q{r}')
            _isbody = f'AND(F{r}="Armor",CB{r}="Yes",A{r}<>"Securetech AAS",A{r}<>"SecureTech Invisi-Shield Armor")'
            # every worn piece with a Defense: the best body armor "Used for DR", other body armor "Not counted", the rest (cumulative
            # armor, helmets / accessories, armor mods) "Adds to DR"
            worn_note = (f'IF(AND(CB{r}="Yes",N(Q{r})>0),IF({_isbody},IF(AND(Q{r}=_xlfn.MAXIFS($Q${F0}:$Q${L0},{_bc}),COUNTIFS({_bc_up})=1),'
                         f'"Used for DR. ","Not counted (armor doesn\'t stack). "),IF(OR(F{r}="Armor",F{r}="Armor Accessory",F{r}="Melee"),"Adds to DR. ","")),"")&')
        # shields: only the best two count (Body Shop p.49): deployed wrist shields (+4) first, then hand-held ones in row order;
        # a stack says how many of it count
        def _shield_note(cnt):
            return (f'IF({cnt}=0,"Not counted (only "&{SHIELD_MAX}&" shields count). ",'
                    f'IF({cnt}<CQ{r},"Adds to DR ("&{cnt}&" of "&CQ{r}&" count). ","Adds to DR. "))')
        _wrist_n = f"SUMIFS('Gear - Ware'!$CQ${AF}:$CQ${ALR},'Gear - Ware'!$A${AF}:$A${ALR},\"{WRIST_SHIELD}\")"
        if ws is WP:          # a shield in use adds its Defense
            _before = f'SUMIFS($CQ${F0}:CQ{r-1},$CP${F0}:CP{r-1},"shield")' if r > F0 else "0"
            _cnt = f'MIN(CQ{r},MAX(0,MAX(0,{SHIELD_MAX}-{_wrist_n})-{_before}))'
            worn_note = f'IF(AND(CB{r}="Yes",N(Q{r})>0,F{r}="Melee"),IF(CP{r}="shield",{_shield_note(_cnt)},"Adds to DR. "),"")&'
        if ws is AU:          # a deployed wrist shield adds its Defense
            _before = f'SUMIFS($CQ${F0}:CQ{r-1},$A${F0}:A{r-1},"{WRIST_SHIELD}")' if r > F0 else "0"
            _cnt = f'MIN(CQ{r},MAX(0,{SHIELD_MAX}-{_before}))'
            worn_note = f'IF(CP{r}="lacing","Adds to DR. ",IF(AND(A{r}="{WRIST_SHIELD}",CR{r}<>"No"),{_shield_note(_cnt)},""))&'
        fx(ws[f"L{r}"], f'=IF(S{r}=0,"",{worn_note}IF(AND({inj},W{r}<>""),"Loaded: "&W{r}&" x"&({doses})&". ","")&IF(AND(A{r}="Fake license",W{r}<>""),"On SIN: "&W{r}&". ","")&IF(AND({sided},W{r}<>""),W{r}&" side. ","")&IF(AND(OR(F{r}="Weapon Accessory",F{r}="Vehicle Mod",A{r}="{CUSTOM_FIT}",{cap_item},{comm},{dev_}),W{r}<>""),"On: "&W{r}&". ","")&IF(AND(CC{r}<>"",N(CD{r})>0),"Capacity "&CD{r}&" of "&CC{r}&" used. ",""){limb_note}{comm_note}&IF(AND(Y{r}<>AD{r},AD{r}<>""),"AR includes accessories (base "&AD{r}&"). ","")&IF(BP{r}<>"","With mods: "&BP{r}&". ","")&{grade_note}&{gl("T")}&"")', center=False)
        ws[f"L{r}"].font = F(size=9)
        fx(ws[f"M{r}"], f'=IF(S{r}=0,"",{gl("M")}&"")')
        fx(ws[f"N{r}"], f'=IF(S{r}=0,"",{gl("O")}&"")')
        fx(ws[f"O{r}"], f'=IF(N{r}="",0,{gl("P")}+{gl("Q")}*{rating})', '0;-0;""')
        fx(ws[f"P{r}"], f'=IF(S{r}=0,0,{gl("R")}+{gl("S")}*{rating})', '0;-0;""')
        # a stack of shields (Melee with a Defense): each counts (at most two shields, Body Shop p.49)
        fx(ws[f"Q{r}"], f'=IF(S{r}=0,0,{gl("N")}*IF(F{r}="Melee",{qty},1))', '0;-0;""')
        rmin, rmax = gl("D"), gl("E")
        # Ware tab: an item in a piece of ware with Capacity (column W) needs that host, with enough Capacity left (CC/CD below)
        hm_ = f'MATCH(W{r},$A${F0}:$A${L0},0)'
        cap_ifs = (f'IF(AND(A{r}="{CUSTOM_FIT}",D{r}<>""),"Custom fitting has no grade",'          # user's choice (Nov 2026)
                   f'IF(AND({cap_item},W{r}<>"",OR(COUNTIF($A${F0}:$A${L0},W{r})=0,IFERROR(INDEX($CC${F0}:$CC${L0},{hm_}),"")="")),"No ware with Capacity named "&W{r},'
                   f'IF(AND({cap_item},W{r}<>"",CE{r}<>"",ISERROR(SEARCH("|"&CE{r}&"|",INDEX($CF${F0}:$CF${L0},{hm_})))),"Goes in "&VLOOKUP(A{r},{CAPKIND_T},3,FALSE())&", not "&INDEX($A${F0}:$A${L0},{hm_}),'
                   # user's ruling (Dec 2026): with cybereyes (cyberears), eye (ear) ware goes into their Capacity, not on its own with Essence
                   f'IF(AND({cap_item},W{r}="",E{r}<>"Yes",OR(CE{r}="eye",CE{r}="ear"),SUMPRODUCT(--ISNUMBER(SEARCH("|"&CE{r}&"|",$CF${F0}:$CF${L0})))>0),'
                   f'"You have "&IF(CE{r}="eye","cybereyes: eye","cyberears: ear")&" ware goes in their Capacity (choose them as its host)",'
                   # user's choice (Nov 2026): gear in a piece of ware has the same grade as it (blank = Standard)
                   f'IF(AND({cap_item},A{r}<>"{CUSTOM_FIT}",W{r}<>"",IFERROR({grade}<>IF(INDEX($D${F0}:$D${L0},{hm_})="","Standard",INDEX($D${F0}:$D${L0},{hm_})),FALSE())),'
                   f'"Must be the same grade as "&W{r}&" ("&IF(INDEX($D${F0}:$D${L0},{hm_})="","Standard",INDEX($D${F0}:$D${L0},{hm_}))&")",'
                   f'IF(AND({cap_item},W{r}<>"",IFERROR(N(INDEX($CD${F0}:$CD${L0},{hm_}))>N(INDEX($CC${F0}:$CC${L0},{hm_})),FALSE())),"Not enough Capacity in "&INDEX($A${F0}:$A${L0},{hm_})&" ("&INDEX($CD${F0}:$CD${L0},{hm_})&" of "&INDEX($CC${F0}:$CC${L0},{hm_})&" used)",') if ws is AU else ""
        # a full limb's Strength / Agility above the user's unaugmented value + 4 (Body Shop p.44)
        lim_ = lambda a_, c_: (f'IF(AND(A{r}="{LIMB_INC[a_]}",W{r}<>"",IFERROR(N(INDEX(${c_}${F0}:${c_}${L0},{hm_}))>Build!$I${ATT_ROWS[a_]}+4,FALSE())),'
                               f'"Limb {a_} "&INDEX(${c_}${F0}:${c_}${L0},{hm_})&": at most "&(Build!$I${ATT_ROWS[a_]}+4)&" (your {a_} + 4)",')
        cap_ifs += (lim_("Strength", "CJ") + lim_("Agility", "CK")) if ws is AU else ""
        cap_close = "))))))))" if ws is AU else ""
        # Electronics tab: commlink upgrades / hacks (Hack & Slash p.43-44) on a commlink of the Commlinks tab (column W)
        comm_ifs = ""
        if ws is ELX:
            hmc = f"MATCH(W{r},{CML_A},0)"
            at = lambda rng_: f"INDEX({rng_},{hmc})"
            hack, upg = ("OR(" + ",".join(f'A{r}="{n_}"' for n_ in COMM_HACK) + ")"), ("OR(" + ",".join(f'A{r}="{n_}"' for n_ in COMM_UPG) + ")")
            hacks_on = f'COUNTIFS($W${F0}:$W${L0},W{r},$CO${F0}:$CO${L0},"hack")'
            comm_ifs = (f'IF(AND({comm},W{r}=""),"Attach to a commlink",'
                        f'IF(AND({comm},ISNA({hmc})),"No commlink named "&W{r},'
                        f'IF(AND({hack},{hacks_on}>1),W{r}&" is hacked more than once",'
                        f'IF(AND({upg},{hacks_on}>0),W{r}&" has been hacked: it takes no upgrades",'
                        f'IF(IFERROR(AND(A{r}="Armorlink",{rating}>{at(CML_DR)}),FALSE()),"Rating at most "&{at(CML_DR)}&" (the commlink\'s Device Rating)",'
                        f'IF(IFERROR(AND(A{r}="Securelink",{rating}>{at(CML_FW)}),FALSE()),"Rating at most "&{at(CML_FW)}&" (the commlink\'s Firewall)",'
                        f'IF(IFERROR(AND(A{r}="Stealthlink",{rating}>{at(CML_DP)}),FALSE()),"Rating at most "&{at(CML_DP)}&" (the commlink\'s Data Processing)",'
                        f'IF(IFERROR(AND(A{r}="Agent Box",{rating}<>{at(CML_DR)}),FALSE()),"Rating "&{at(CML_DR)}&" (the commlink\'s Device Rating)",'
                        f'IF(IFERROR(AND(A{r}="Persona Booster",{rating}<>ROUNDUP({at(CML_DR)}/2,0)),FALSE()),"Rating "&ROUNDUP({at(CML_DR)}/2,0)&" (half the commlink\'s Device Rating, rounded up)",')
            cap_close = cap_close + ")))))))))"
        if ws is SWT:          # Software tab: an agent on a cyberdeck or an agent box (Hack & Slash p.60)
            ag_ = f'AND(A{r}="Agent",W{r}<>"")'
            dk_ = f"COUNTIFS({DCK_A},W{r},{DCK_DR},\">0\")>0"
            ddr_ = f"INDEX({DCK_DR},MATCH(W{r},{DCK_A},0))"
            box_ = f'SUMIFS({ELX_B},{ELX_A},"Agent Box",{ELX_W},W{r})'
            comm_ifs = (f'IF(AND({ag_},NOT({dk_}),COUNTIF({CML_A},W{r})=0),"No cyberdeck or commlink named "&W{r},'
                        f'IF(AND({ag_},NOT({dk_}),COUNTIFS({ELX_A},"Agent Box",{ELX_W},W{r})=0),W{r}&" isn\'t an agent box (hack it into one first)",'
                        f'IF(IFERROR(AND({ag_},{dk_},{rating}>{ddr_}),FALSE()),"Rating at most "&{ddr_}&" (the cyberdeck\'s Device Rating)",'
                        f'IF(AND({ag_},NOT({dk_}),{rating}>{box_}),"Rating at most "&{box_}&" (the agent box\'s Rating)",'
                        f'IF(AND({ag_},SUMIFS($CO${F0}:$CO${L0},$W${F0}:$W${L0},W{r})>1),W{r}&" runs only one agent at a time",')
            pg_ = f'AND({prog_},W{r}<>"")'
            rc_ = f'COUNTIFS({ELX_A},W{r},{ELX_CS},">=0")>0'
            vh_ = f'COUNTIFS({VEH_A},W{r},{VEH_CS},">=0")>0'
            at_ = lambda d_, e_, v_: (f"IF({dk_},INDEX({d_},MATCH(W{r},{DCK_A},0)),IF({rc_},INDEX({e_},MATCH(W{r},{ELX_A},0)),"
                                      f"INDEX({v_},MATCH(W{r},{VEH_A},0))))")
            slots_, used_ = at_(DCK_CS, ELX_CS, VEH_CS), at_(DCK_CT, ELX_CT, VEH_CT)
            ss_ = f'AND({skso_},W{r}<>"")'
            jk_ = f'AND(LOWER(W{r})="skilljack",COUNTIF({AU_A},"Skilljack")>0)'
            jr_ = f'N(INDEX({AU_B},MATCH("Skilljack",{AU_A},0)))'
            sstot_ = f"SUMIFS($CU${F0}:$CU${L0},$W${F0}:$W${L0},W{r})"
            comm_ifs += (f'IF(AND({pg_},NOT({dk_}),NOT({rc_}),NOT({vh_})),"No cyberdeck, RCC, vehicle or drone named "&W{r},'
                         f'IF(AND(A{r}="Autosoft",W{r}<>"",{dk_},COUNTIFS($A${F0}:$A${L0},"{AUTOSOFT_HOST}",$W${F0}:$W${L0},W{r})=0),"Run an Autosoft Host on "&W{r}&" first (Hack & Slash p.57)",'
                         f'IF(IFERROR(AND(OR({pg_},AND({ag_},{dk_})),{used_}>{slots_}),FALSE()),"Not enough program slots in "&W{r}&" ("&{used_}&" of "&{slots_}&" used)",'
                         f'IF(AND({ss_},NOT({jk_})),"No skilljack named "&W{r},'
                         f'IF(IFERROR(AND({ss_},A{r}<>"Knowsoft",{rating}>{jr_}),FALSE()),"Rating at most "&{jr_}&" (the skilljack\'s Rating)",'
                         f'IF(IFERROR(AND({ss_},{sstot_}>4*{jr_}),FALSE()),"Skillsofts on "&W{r}&": Rating "&{sstot_}&", at most "&4*{jr_}&" (skilljack Rating x 4 with its wireless bonus, x 2 without)",')
            cap_close = cap_close + ")))))))))))"
        if ws is ARM:          # Armor tab: an armor mod in a piece of armor with Capacity (column W), with enough Capacity left
            cap_ifs = (f'IF(AND({cap_item},W{r}<>"",OR(COUNTIF($A${F0}:$A${L0},W{r})=0,IFERROR(INDEX($CC${F0}:$CC${L0},{hm_}),"")="")),"No armor with Capacity named "&W{r},'
                       f'IF(AND({cap_item},W{r}<>"",IFERROR(N(INDEX($CD${F0}:$CD${L0},{hm_}))>N(INDEX($CC${F0}:$CC${L0},{hm_})),FALSE())),"Not enough Capacity in "&INDEX($A${F0}:$A${L0},{hm_})&" ("&INDEX($CD${F0}:$CD${L0},{hm_})&" of "&INDEX($CC${F0}:$CC${L0},{hm_})&" used)",')
            cap_close = "))"
        if ws is MSC:          # Misc tab: a vision / audio mod in glasses, goggles, earbuds ... (column W), the right kind, with Capacity left
            cap_ifs = (f'IF(AND({cap_item},W{r}<>"",OR(COUNTIF($A${F0}:$A${L0},W{r})=0,IFERROR(INDEX($CC${F0}:$CC${L0},{hm_}),"")="")),"No optics or audio gear with Capacity named "&W{r},'
                       f'IF(AND({cap_item},W{r}<>"",CE{r}<>"",ISERROR(SEARCH("|"&CE{r}&"|",INDEX($CF${F0}:$CF${L0},{hm_})))),"Goes in "&VLOOKUP(A{r},{CAPKIND_T},3,FALSE())&", not "&INDEX($A${F0}:$A${L0},{hm_}),'
                       f'IF(AND({cap_item},W{r}<>"",IFERROR(N(INDEX($CD${F0}:$CD${L0},{hm_}))>N(INDEX($CC${F0}:$CC${L0},{hm_})),FALSE())),"Not enough Capacity in "&INDEX($A${F0}:$A${L0},{hm_})&" ("&INDEX($CD${F0}:$CD${L0},{hm_})&" of "&INDEX($CC${F0}:$CC${L0},{hm_})&" used)",')
            cap_close = ")))"
        if imp_:          # a device in an implant: the right implant, one device per implant
            w_ = IMPLANT_DEV[imp_][0]
            comm_ifs += (f'IF(AND({dev_},W{r}<>"",OR(LOWER(W{r})<>LOWER("{imp_}"),COUNTIF({AU_A},W{r})=0)),"No {imp_[0].lower() + imp_[1:] if imp_ != "RCC headware" else imp_} named "&W{r},'
                         f'IF(AND({dev_},W{r}<>"",SUMIFS($CW${F0}:$CW${L0},$W${F0}:$W${L0},W{r})>1),W{r}&" holds only one {w_}",')
            cap_close = cap_close + "))"
        # Ware tab: one arm part and one leg part per side, the lower body replacement replaces both legs, one pair of eyes / ears
        g_rng = f'$CG${F0}:$CG${L0}'
        limb_ifs = (f'IF(AND(OR(CG{r}="eyes",CG{r}="ears"),{qty}>1),"One pair (no quantity)",'
                    f'IF(AND(OR(CG{r}="eyes",CG{r}="ears"),COUNTIF({g_rng},CG{r})>1),"Only one pair of "&IF(CG{r}="eyes","cybereyes","cyberears"),'
                    f'IF(AND(OR(CG{r}="arm",CG{r}="leg"),OR(W{r}="Left",W{r}="Right"),COUNTIFS($W${F0}:$W${L0},W{r},{g_rng},CG{r})+IF(CG{r}="leg",COUNTIF({g_rng},"lowerbody"),0)>1),'
                    f'"Only one "&LOWER(W{r})&" "&CG{r}&IF(CG{r}="arm"," (an arm includes its forearm and hand)"," (a leg includes its lower leg and foot)"),'
                    f'IF(AND(CG{r}="lowerbody",COUNTIF({g_rng},"leg")+COUNTIF({g_rng},"lowerbody")>1),"Replaces both legs: no other leg parts",'
                    f'IF(AND(OR(CG{r}="torso",CG{r}="skull"),OR({qty}>1,COUNTIF({g_rng},CG{r})>1)),"Only one cyber"&CG{r},') if ws is AU else ""
        cap_close = cap_close + (")))))" if ws is AU else "")
        # Ware tab: an implant made for a device needs one in it (the devices naming it on their tab, column CW)
        imp_ifs = "".join(f'IF(AND(A{r}="{i_}",SUMIFS({_trng(t_, "CW")},{_trng(t_, "W")},A{r})=0),"Holds no {w_}",'
                          for i_, (w_, t_) in IMPLANT_DEV.items()) if ws is AU else ""
        cap_close = cap_close + ("))))" if ws is AU else "")
        fit_max = f'MAX(Build!$I${ATT_ROWS["Strength"]},Build!$I${ATT_ROWS["Agility"]})'          # the higher unaugmented one
        sin_r = f'IFERROR(_xlfn.MAXIFS($B${F0}:$B${L0},$A${F0}:$A${L0},"Fake SIN",$W${F0}:$W${L0},W{r}),0)'   # highest rating of the SIN(s) with that name
        inp(ws[f"W{r}"], center=False)
        # bought in play (Career tab): counts only once "Creation finished?" is Yes; then it's off the creation budget and Avail limit
        inp(ws[f"Z{r}"])
        fx(ws[f"AA{r}"], f'=IF(AND(Z{r}="Yes",Career!$B$4="Yes",S{r}>0),1,0)')
        ws[f"AA{r}"].font = F(size=8, color="999999")
        # CP: the row's Defense Rating group (DR_GROUP); worn = column CB on the Armor / Weapons tabs, always elsewhere (implants)
        fx(ws[f"CP{r}"], f'=IFERROR(VLOOKUP(A{r},{DRGRP_T},2,FALSE()),"")')
        ws[f"CP{r}"].font = F(size=8, color="999999")
        if ws in (ARM, WP):
            _drworn = f'CB{r}="Yes"'
        elif ws is AU:          # a wrist shield counts while deployed (column CR: No = retracted); other implants always
            _drworn = f'OR(A{r}<>"{WRIST_SHIELD}",CR{r}<>"No")'
        else:
            _drworn = "TRUE()"
        # CQ: how many of its group this row puts on (worn / in use x quantity); the group's total over the Armor, Weapons and Ware tabs
        fx(ws[f"CQ{r}"], f'=IF(AND(CP{r}<>"",{_drworn}),{qty},0)')
        ws[f"CQ{r}"].font = F(size=8, color="999999")
        _drcount = "+".join(f"SUMIFS('{t_}'!$CQ${a_}:$CQ${b_},'{t_}'!$CP${a_}:$CP${b_},CP{r})"
                            for t_, a_, b_ in (("Gear - Armor", ARF, ARLR), ("Gear - Weapons", WF, WLR), ("Gear - Ware", AF, ALR)))
        if ws is AU and r == F0:          # the wrist shield's Deployed? column
            ws[f"CR{F0-1}"] = "Deployed? (wrist shield; No = retracted)"
            ws[f"CR{F0-1}"].font = F(bold=True)
            dv_list(ws, f"CR{F0}:CR{L0}", "=" + LR["Yes/No"], prompt="Wrist shield only (Body Shop p.49): blank or Yes = deployed, its +4 counts "
                    "toward Defense Rating; No = retracted.")
            ws.column_dimensions["CR"].width = 16
        if ws is AU:
            inp(ws[f"CR{r}"])
        fx(ws[f"R{r}"], (f'=IF(A{r}="","",IF(AND(Z{r}="Yes",Career!$B$4<>"Yes"),"Bought in play: set Creation finished? on the Career tab",IF(S{r}=0,"Not in GearList",IF(ISNUMBER(MATCH(A{r},{INC_KEY},0)),"Incompatible with "&INDEX({INC_B},MATCH(A{r},{INC_KEY},0)),IF(AND(OR(A{r}="Skill hardwires",A{r}="Reflex recorder (Skill)"),W{r}=""),"Choose the skill (column W)",'
                        # an arm / leg / part: one per row, Left or Right in column W
                        f'IF(AND({sided},W{r}=""),"Choose Left or Right",IF(AND({sided},W{r}<>"Left",W{r}<>"Right"),"Left or Right",IF(AND({sided},{qty}>1),"One limb per row (no quantity)",'
                        + limb_ifs +
                        # treatments, implants and services had once: one per row (qty_one.py)
                        f'IF(AND(COUNTIF({QTY1_RNG},A{r})>0,{qty}>1),"One per row (no quantity)",'
                        # gear adding to Defense Rating: one of each group worn / in use (DR_GROUP; column CP = its group)
                        # a wrist shield: one per arm (Body Shop p.49; column W = the cyberarm it's in)
                        f'IF(AND(A{r}="{WRIST_SHIELD}",W{r}<>"",COUNTIFS($A${F0}:$A${L0},"{WRIST_SHIELD}",$W${F0}:$W${L0},W{r})>1),"Only one wrist shield per arm (Body Shop p.49)",'
                        f'IF(AND(A{r}="{WRIST_SHIELD}",COUNTIF($A${F0}:$A${L0},"{WRIST_SHIELD}")>{WRIST_MAX}),"At most {WRIST_MAX} wrist shields (game master\'s ruling)",'
                        + (f'IF(AND(CP{r}<>"",{_drworn},{_drcount}>IFERROR(VLOOKUP(A{r},{DRGRP_T},4,FALSE()),99)),VLOOKUP(A{r},{DRGRP_T},3,FALSE()),') +
                        # foci only work for the Awakened (user's request, Dec 2026: kept, but flagged)
                        f'IF(AND(COUNTIF({FOCI_RNG},A{r})>0,OR(Build!$B$9="Mundane",Build!$B$9="Technomancer")),"Foci only work for the Awakened",'
                        # bonded foci (Core p.154; user's request, Dec 2026; Magical tab column E): no Force above Magic, no more foci
                        # than Magic, total Force at most Magic x 5
                        + bond_ifs +
                        f'IF(AND(A{r}<>"Skill hardwires",A{r}<>"Reflex recorder (Skill)",A{r}<>"Fake SIN",A{r}<>"Fake license",F{r}<>"Weapon Accessory",F{r}<>"Vehicle Mod",A{r}<>"{CUSTOM_FIT}",NOT({cap_item}),NOT({comm}),A{r}<>"Agent",NOT({prog_}),NOT({skso_}),NOT({dev_}),NOT({sided}),A{r}<>"{GO_ATTR}",A{r}<>"{GO_SKILL}",NOT({inj}),W{r}<>""),"Column W only for hardwires, recorders, auto-injectors, fake SINs / licenses, weapon accessories, vehicle mods",'
                        f'IF(AND(OR(A{r}="Skill hardwires",A{r}="Reflex recorder (Skill)"),ISNA(MATCH(W{r},Skills!$A$4:$A$22,0))),"Pick a skill in column W",'
                        # Genetic Optimization (attribute): one Physical or Mental attribute, each only once (Body Shop p.95)
                        f'IF(AND(A{r}="{GO_ATTR}",W{r}=""),"Choose the attribute",IF(AND(A{r}="{GO_ATTR}",ISNA(MATCH(W{r},{{"Body","Agility","Reaction","Strength","Willpower","Logic","Intuition","Charisma"}},0))),"Pick a Physical or Mental attribute",'
                        f'IF(AND(A{r}="{GO_ATTR}",COUNTIFS($A${F0}:$A${L0},"{GO_ATTR}",$W${F0}:$W${L0},W{r})>1),"One per attribute",'
                        f'IF(AND(A{r}="{GO_SKILL}",W{r}=""),"Choose the skill",IF(AND(A{r}="{GO_SKILL}",ISNA(MATCH(W{r},Skills!$A$4:$A$22,0))),"Pick an active skill",'
                        f'IF(AND(A{r}="{GO_SKILL}",COUNTIFS($A${F0}:$A${L0},"{GO_SKILL}",$W${F0}:$W${L0},W{r})>1),"One per skill",'
                        f'IF(AND({inj},W{r}<>"",NOT({is_drug})),"Contents must be a drug, toxin or patch",'
                        f'IF(AND(A{r}="Expanded reservoir (auto-injector)",COUNTIF($A${F0}:$A${L0},"Auto-injector")=0),"Needs an Auto-injector",'
                        f'IF(AND(A{r}="Reflex recorder (Skill)",ISNA(MATCH(IFERROR(INDEX(Skills!$B$4:$B$22,MATCH(W{r},Skills!$A$4:$A$22,0)),""),{{"Body","Agility","Reaction","Strength"}},0))),"Recorder needs a Physical-linked skill",'
                        f'IF(AND(A{r}="Reflex recorder (Skill)",COUNTIFS($A${F0}:$A${L0},"Reflex recorder (Skill)",$W${F0}:$W${L0},W{r})>1),"One recorder per skill",'
                        # Core p.273: each fake license is assigned to one of the character's fake SINs (named in column W); rating <= that SIN's
                        f'IF(AND(A{r}="Fake license",W{r}=""),"Assign to a Fake SIN",IF(AND(A{r}="Fake license",COUNTIFS($A${F0}:$A${L0},"Fake SIN",$W${F0}:$W${L0},W{r})=0),"No Fake SIN named "&W{r},'
                        f'IF(AND(A{r}="Fake license",{rating}>{sin_r}),"Rating above its SIN\'s ("&{sin_r}&")",'
                        # a weapon accessory is fitted to one of the character's weapons (named in column W)
                        f'IF(AND(F{r}="Weapon Accessory",W{r}=""),"Attach to a weapon",IF(AND(F{r}="Weapon Accessory",COUNTIFS($A${F0}:$A${L0},W{r},$F${F0}:$F${L0},"Melee")+COUNTIFS($A${F0}:$A${L0},W{r},$F${F0}:$F${L0},"Ranged")=0),"No weapon named "&W{r},'
                        # a vehicle / drone mod is fitted to one of the character's vehicles or drones (named in column W)
                        f'IF(AND(F{r}="Vehicle Mod",W{r}=""),"Attach to a vehicle or drone",IF(AND(F{r}="Vehicle Mod",COUNTIFS($A${F0}:$A${L0},W{r},$F${F0}:$F${L0},"Vehicle")+COUNTIFS($A${F0}:$A${L0},W{r},$F${F0}:$F${L0},"Drone")=0),"No vehicle or drone named "&W{r},IF(AV{r}<>"",AV{r},'
                        # Body Shop p.44-45: custom fitting goes on a full cyberarm, cyberleg or cybertorso (named in column W), never used grade, once per limb
                        f'IF(AND(A{r}="{CUSTOM_FIT}",W{r}=""),"Attach to a full cyberarm, cyberleg or cybertorso",IF(AND(A{r}="{CUSTOM_FIT}",OR(ISNA(MATCH(W{r},{{{fit_hosts}}},0)),COUNTIF($A${F0}:$A${L0},W{r})=0)),"No full cyberarm, cyberleg or cybertorso named "&W{r},'
                        f'IF(AND(A{r}="{CUSTOM_FIT}",IFERROR(INDEX($D${F0}:$D${L0},MATCH(W{r},$A${F0}:$A${L0},0)),"")="Used"),"Used-grade limbs can\'t be custom fitted",'
                        f'IF(AND(A{r}="{CUSTOM_FIT}",COUNTIFS($A${F0}:$A${L0},"{CUSTOM_FIT}",$W${F0}:$W${L0},W{r})>1),INDEX($A${F0}:$A${L0},MATCH(W{r},$A${F0}:$A${L0},0))&" is custom fitted twice",'
                        # its Rating: 2 to the higher of the unaugmented Strength and Agility (user's choice; Body Shop p.44-45)
                        f'IF(AND(A{r}="{CUSTOM_FIT}",{fit_max}<2),"Strength and Agility are below 2",'
                        f'IF(AND(A{r}="{CUSTOM_FIT}",OR({rating}<2,{rating}>{fit_max})),"Rating 2-"&{fit_max}&" (the higher of Strength and Agility)",'
                        + comm_ifs + cap_ifs + imp_ifs +
                        # Core p.260: one accessory per mount (top, barrel, underbarrel); a "Top or Under" one needs a free top or underbarrel mount
                        f'IF(AND(F{r}="Weapon Accessory",OR(AC{r}="Top",AC{r}="Barrel",AC{r}="Under"),COUNTIFS($F${F0}:$F${L0},"Weapon Accessory",$W${F0}:$W${L0},W{r},$AC${F0}:$AC${L0},AC{r})>1),"Two "&LOWER(AC{r})&" accessories on "&W{r},'
                        f'IF(AND(F{r}="Weapon Accessory",AC{r}="Top or Under",COUNTIFS($F${F0}:$F${L0},"Weapon Accessory",$W${F0}:$W${L0},W{r},$AC${F0}:$AC${L0},"Top or Under")>'
                        f'(COUNTIFS($F${F0}:$F${L0},"Weapon Accessory",$W${F0}:$W${L0},W{r},$AC${F0}:$AC${L0},"Top")=0)+(COUNTIFS($F${F0}:$F${L0},"Weapon Accessory",$W${F0}:$W${L0},W{r},$AC${F0}:$AC${L0},"Under")=0)),"No free top or under mount on "&W{r},'
                        f'IF({gl("V")}<>"{AREA}","Belongs in "&{gl("V")},IF(AND({rmax}>0,OR({rating}<{rmin},{rating}>{rmax})),"Rating "&{rmin}&"-"&{rmax},'
                        f'IF(AND({rmax}=0,{rating}>0),"No rating",IF(AND(D{r}<>"",NOT({ware})),"Grade only for ware",IF(AND(G{r}>6,AA{r}=0),"Avail "&G{r}&" > 6","OK")))))))))))))))))))))))))))))))))))))))))' + cap_close + ")))))" + bond_close))
        if ws is CML:          # Commlinks tab: CL Device Rating, CM Data Processing, CN Firewall, from the stats text
            st_ = gl("T")
            fx(ws[f"CL{r}"], f'=IF(S{r}=0,"",IFERROR(VALUE(MID({st_},SEARCH("Device Rating ",{st_})+14,1)),""))')
            fx(ws[f"CM{r}"], f'=IF(S{r}=0,"",IFERROR(VALUE(MID({st_},SEARCH("D/F ",{st_})+4,1)),""))')
            fx(ws[f"CN{r}"], f'=IF(S{r}=0,"",IFERROR(VALUE(MID({st_},SEARCH("D/F ",{st_})+6,1)),""))')
            for c_ in ("CL", "CM", "CN"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is DCK:          # Cyberdecks tab: CL Device Rating (a custom deck's Core: its Rating), for the agents running on it;
            st_ = gl("T")      # CS its program slots, CT the slots used, CU the row's quantity
            fx(ws[f"CL{r}"], f'=IF(S{r}=0,"",IF(A{r}="Core",{rating},IFERROR(VALUE(MID({st_},SEARCH("Device Rating ",{st_})+14,1)),"")))')
            num2_ = lambda k_: (f'IFERROR(VALUE(MID({st_},SEARCH("{k_}",{st_})+{len(k_)},2)),IFERROR(VALUE(MID({st_},SEARCH("{k_}",{st_})+{len(k_)},1)),""))')
            fx(ws[f"CS{r}"], f'=IF(N(CL{r})<=0,"",IF(A{r}="Core",{rating}+SUMIFS($CU${F0}:$CU${L0},$A${F0}:$A${L0},"Internal Program Slot")'
                             f'+SUMIFS($CU${F0}:$CU${L0},$A${F0}:$A${L0},"Dedicated Program Slot"),IF({num2_("Programs ")}<>"",{num2_("Programs ")},{num2_("Active Program ")})))')
            fx(ws[f"CT{r}"], f'=IF(CS{r}="","",SUMIFS({SWT_CS},{SWT_W},A{r}))')
            fx(ws[f"CU{r}"], f'=IF(S{r}=0,0,{qty})')
            for c_ in ("CL", "CS", "CT", "CU"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is SWT:          # Software tab: CO agents in the row (its quantity), CS program slots it uses, CU skillsoft Rating on a skilljack
            fx(ws[f"CO{r}"], f'=IF(AND(A{r}="Agent",W{r}<>""),{qty},0)')
            fx(ws[f"CS{r}"], f'=IF(AND(OR({prog_},A{r}="Agent"),W{r}<>""),{qty},0)')
            fx(ws[f"CU{r}"], f'=IF(AND({skso_},W{r}<>""),IF(A{r}="Knowsoft",1,{rating})*{qty},0)')
            for c_ in ("CO", "CS", "CU"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is ELX:          # Electronics tab: an RCC's program slots (its Data Processing, Core p.197) and the slots used
            st_ = gl("T")
            fx(ws[f"CS{r}"], f'=IF(AND(S{r}>0,LEFT(A{r},5)="RCC: "),IFERROR(VALUE(MID({st_},SEARCH("Data Processing ",{st_})+16,1)),""),"")')
            fx(ws[f"CT{r}"], f'=IF(CS{r}="","",SUMIFS({SWT_CS},{SWT_W},A{r}))')
            for c_ in ("CS", "CT"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if imp_:          # CW: a device's quantity while it names an implant (counted by the implant's check on the Ware tab)
            fx(ws[f"CW{r}"], f'=IF(AND(S{r}>0,{dev_},W{r}<>""),{qty},0)')
            ws[f"CW{r}"].font = F(size=8, color="999999")
        if ws is ELX:          # Electronics tab: CO hack / upgrade
            fx(ws[f"CO{r}"], f'=IF(OR(' + ",".join(f'A{r}="{n_}"' for n_ in COMM_HACK) + '),"hack",IF(OR(' + ",".join(f'A{r}="{n_}"' for n_ in COMM_UPG) + '),"upgrade",""))')
            ws[f"CO{r}"].font = F(size=8, color="999999")
        if ws is MSC:          # Misc tab: CA Capacity a mod uses, CC a host's Capacity, CD used in it, CE the mod's kind, CF what a host accepts
            fx(ws[f"CA{r}"], f'=IF(AND({cap_item},W{r}<>""),IF(M{r}="[Rating]",{rating},IF(M{r}="[Rating x 2]",2*{rating},IFERROR(VALUE(MID(M{r},2,LEN(M{r})-2)),0)))*{qty},0)')
            fx(ws[f"CC{r}"], f'=IF(AND(S{r}>0,F{r}="Misc",IFERROR(VALUE(M{r})&""=M{r},FALSE())),VALUE(M{r}),"")')
            fx(ws[f"CD{r}"], f'=IF(CC{r}="","",SUMIFS($CA${F0}:$CA${L0},$W${F0}:$W${L0},A{r}))')
            fx(ws[f"CE{r}"], f'=IF({cap_item},IFERROR(VLOOKUP(A{r},{CAPKIND_T},2,FALSE()),""),"")')
            fx(ws[f"CF{r}"], f'=IF(CC{r}="","",IFERROR(VLOOKUP(A{r},{HOSTACC_T},2,FALSE()),""))')
            for c_ in ("CA", "CC", "CD", "CE", "CF"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is ARM:          # Armor tab: CA Capacity a mod uses in its armor, CC a piece of armor's Capacity, CD used in it
            fx(ws[f"CA{r}"], f'=IF(AND({cap_item},W{r}<>""),IF(M{r}="[Rating]",{rating},IF(M{r}="[Rating x 2]",2*{rating},IF(M{r}="[Rating x 3]",3*{rating},'
                             f'IFERROR(VALUE(MID(M{r},2,LEN(M{r})-2)),IFERROR(VALUE(MID(M{r},2,FIND("-",M{r})-2)),0)))))*{qty},0)')
            fx(ws[f"CC{r}"], f'=IF(AND(S{r}>0,OR(F{r}="Armor",F{r}="Armor Accessory"),IFERROR(VALUE(M{r})&""=M{r},FALSE())),VALUE(M{r}),"")')
            fx(ws[f"CD{r}"], f'=IF(CC{r}="","",SUMIFS($CA${F0}:$CA${L0},$W${F0}:$W${L0},A{r}))')
            # CB: worn (Yes / No): column E (blank = worn), for a mod fitted to armor the armor's (user's request, Dec 2026)
            fx(ws[f"CB{r}"], f'=IF(IF(AND({cap_item},W{r}<>"",{_cap_host}),INDEX($E${F0}:$E${L0},{_hm}),E{r})="No","No","Yes")')
            for c_ in ("CA", "CB", "CC", "CD"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is WP:          # CB: in use (Yes / No): column E (blank = in use), for a weapon accessory its weapon's (user's request, Dec 2026)
            fx(ws[f"CB{r}"], f'=IF(IF(AND(F{r}="Weapon Accessory",W{r}<>""),IFERROR(INDEX($E${F0}:$E${L0},MATCH(W{r},$A${F0}:$A${L0},0)),E{r}),E{r})="No","No","Yes")')
            ws[f"CB{r}"].font = F(size=8, color="999999")
        if ws is AU:          # CA: Capacity this row uses in its host; CB: Capacity it adds (+Rating); CC: a host's Capacity; CD: used in it
            fx(ws[f"CA{r}"], f'=IF(AND({cap_item},W{r}<>"",LEFT(M{r},1)="["),IF(M{r}="[Rating]",{rating},IF(M{r}="[Rating x 2]",2*{rating},IF(M{r}="[Rating x 3]",3*{rating},IFERROR(VALUE(MID(M{r},2,LEN(M{r})-2)),IFERROR(VALUE(MID(M{r},2,FIND("-",M{r})-2)),0)))))*{qty},0)')
            fx(ws[f"CB{r}"], f'=IF(AND({cap_item},W{r}<>"",M{r}="+Rating"),{rating}*{qty},0)')
            fx(ws[f"CC{r}"], f'=IF(AND(S{r}>0,{ware},IFERROR(VALUE(M{r})&""=M{r},FALSE())),VALUE(M{r})+SUMIFS($CB${F0}:$CB${L0},$W${F0}:$W${L0},A{r}),"")')
            fx(ws[f"CD{r}"], f'=IF(CC{r}="","",SUMIFS($CA${F0}:$CA${L0},$W${F0}:$W${L0},A{r}))')
            fx(ws[f"CE{r}"], f'=IF({cap_item},IFERROR(VLOOKUP(A{r},{CAPKIND_T},2,FALSE()),""),"")')          # its kind (cap_parts.py)
            fx(ws[f"CF{r}"], f'=IF(CC{r}="","",IFERROR(VLOOKUP(A{r},{HOSTACC_T},2,FALSE()),""))')               # a host: kinds it accepts
            fx(ws[f"CG{r}"], f'=IFERROR(VLOOKUP(A{r},{LIMBGRP_T},2,FALSE()),"")')                                # arm / leg / lowerbody / eyes / ears
            # CH/CI: the Strength / Agility this attribute increase adds to its limb; CJ/CK: a full limb's own Strength / Agility
            # (Core p.289: 2; custom fitted: the user's unaugmented value up to the fitting's Rating, Body Shop p.44-45)
            fx(ws[f"CH{r}"], f'=IF(AND(A{r}="{LIMB_INC["Strength"]}",W{r}<>""),{rating}*{qty},0)')
            fx(ws[f"CI{r}"], f'=IF(AND(A{r}="{LIMB_INC["Agility"]}",W{r}<>""),{rating}*{qty},0)')
            for c_, a_, inc_ in (("CJ", "Strength", "CH"), ("CK", "Agility", "CI")):
                fit_ = (f'IF(COUNTIFS($A${F0}:$A${L0},"{CUSTOM_FIT}",$W${F0}:$W${L0},A{r})>0,'
                        f'MAX(2,MIN(SUMIFS($B${F0}:$B${L0},$A${F0}:$A${L0},"{CUSTOM_FIT}",$W${F0}:$W${L0},A{r}),Build!$I${ATT_ROWS[a_]})),2)')
                # Redliner: a paired limb +1 Strength and Agility per pair, at most +2 (Body Shop p.168)
                red_ = f'IF(AND({HAS_POS("Redliner")},OR(AND(CG{r}="arm",{PAIR_A}),AND(OR(CG{r}="leg",CG{r}="lowerbody"),{PAIR_L}))),{PAIR_N},0)'
                fx(ws[f"{c_}{r}"], f'=IF(ISERROR(SEARCH("|full|",CF{r})),"",{fit_}+SUMIFS(${inc_}${F0}:${inc_}${L0},$W${F0}:$W${L0},A{r})+{red_})')
            for c_ in ("CA", "CB", "CC", "CD", "CE", "CF", "CG", "CH", "CI", "CJ", "CK"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        fx(ws[f"T{r}"], f'=IF(OR(F{r}="Melee",F{r}="Ranged"),MAX($T${F0-1}:T{r-1})+1,"")')
        fx(ws[f"U{r}"], f'=IF(AND(S{r}>0,OR(F{r}="Cyberware",F{r}="Bioware",F{r}="Cyberlimb",F{r}="Implant Weapon",F{r}="Geneware",F{r}="Nanotech")),MAX($U${F0-1}:U{r-1})+1,"")')
        for c in "STU":
            ws[f"{c}{r}"].font = F(size=8, color="999999")
        def _rated(txt):        # fill a chosen rating into "(Rating/2)P"-style text, rounding up (Core p.250 bows)
            e = txt
            for a_, b_ in _RSUBS:
                e = f'SUBSTITUTE({e},"{a_}",{b_.format(R=rating)})'
            return f'IF({rating}>0,{e},{txt})'
        fx(ws[f"X{r}"], f'=IF(S{r}=0,"",' + _rated(gl("X") + '&""') + ')')
        # AR: AD = the item's own AR (rating filled in); for weapons, accessories fitted to it (column W on the accessory) change it:
        # laser sight +1 (Core p.261), smartgun +2 with a smartlink, not cumulative with the laser (Core p.261-262), short barrel
        # removes the longest range then +2/+1/-2 (Firing Squad p.63), ergonomic optimization = personalized grip, firearm
        # +1/+1, melee +2 (Deadly Arts p.32, Firing Squad p.62). Ranges without an AR stay "—"; nothing below 0.
        fx(ws[f"AD{r}"], f'=IF(S{r}=0,"",' + _rated(gl("Y") + '&""') + ')')
        for k_, col_ in enumerate(("AE", "AF", "AG", "AH", "AI")):
            fx(ws[f"{col_}{r}"], f'=TRIM(MID(SUBSTITUTE(AD{r},"/",REPT(" ",50)),{k_ * 50 + 1},50))')
        acc_on = lambda n_: f'COUNTIFS($A${F0}:$A${L0},"{n_}",$W${F0}:$W${L0},A{r})'
        is_wpn = f'OR(F{r}="Melee",F{r}="Ranged")'
        fx(ws[f"AJ{r}"], f'=IF({is_wpn},IF(AND({SMARTLINK_ANY}>0,{acc_on("Smartgun system, external")}+{acc_on("Smartgun system, internal")}>0),2,IF({acc_on("Laser sight")}>0,1,0)),0)')
        fx(ws[f"AK{r}"], f'=IF({is_wpn},{acc_on("Short Barrel")},0)')
        fx(ws[f"AL{r}"], f'=IF({is_wpn},{acc_on("Ergonomic Optimization")},0)')
        parts_ = ["AE", "AF", "AG", "AH", "AI"]
        sb_ = (2, 1, -2, 0, 0); er_ = (1, 1, 0, 0, 0); em_ = (2, 0, 0, 0, 0)
        outs_ = []
        for k_, P_ in enumerate(parts_):
            later_none = "AND(" + ",".join(f"ISERROR(VALUE({q_}{r}))" for q_ in parts_[k_ + 1:]) + ")" if k_ < 4 else "TRUE()"
            outs_.append(f'IF(ISERROR(VALUE({P_}{r})),{P_}{r},IF(AND(AK{r}>0,{later_none}),"—",'
                         f'MAX(0,VALUE({P_}{r})+AJ{r}+IF(AK{r}>0,{sb_[k_]},0)+IF(AL{r}>0,IF(F{r}="Melee",{em_[k_]},{er_[k_]}),0))))')
        fx(ws[f"Y{r}"], f'=IF(OR(AJ{r}+AK{r}+AL{r}=0,LEN(AD{r})-LEN(SUBSTITUTE(AD{r},"/",""))<>4),AD{r},' + '&"/"&'.join(outs_) + ')')
        for c_ in ("AD", "AE", "AF", "AG", "AH", "AI", "AJ", "AK", "AL"):
            ws[f"{c_}{r}"].font = F(size=8, color="999999")
        if ws is VEH:
            # vehicle / drone mods (vmods.py): AM category, AN slots used, AO hardpoints, AP host's GearList row, AQ host Body,
            # AR free hardpoints (Body/3; microdrones 0; small drones 0.5 if Body > 3), AS host is a drone, AT/AU slots over / spare
            # on that host (all three categories; spare shifts at 2:1, Double Clutch p.120), AV the message for Status
            rng = lambda c_: f"${c_}${F0}:${c_}${L0}"
            used = lambda cat_: f'SUMIFS({rng("AN")},{rng("W")},W{r},{rng("AM")},"{cat_}")'
            stats_ = f"INDEX({GLC('T')},AP{r})"
            fx(ws[f"AM{r}"], f'=IF(F{r}="Vehicle Mod",IFERROR(VLOOKUP(A{r},{VMOD_T},2,FALSE),""),"")')
            hrow_ = f'MATCH(W{r},{rng("A")},0)'
            harmor2_ = (f'IFERROR(IF(VALUE(INDEX({rng("BD")},{hrow_}))&""=INDEX({rng("BD")},{hrow_}),VALUE(INDEX({rng("BD")},{hrow_})),0)'
                        f'+INDEX({rng("BJ")},{hrow_}),0)')
            hslots_ = ""
            for n_, (st_, f_, up_) in HOST_SLOTS.items():      # Easy Assembly Body/3 up (none on microdrones), Powered Breakdown Body/2, Ceramic Plate 0.25 x Armor
                v_ = f"AQ{r}*{f_!r}" if st_ == "Body" else f"{harmor2_}*{f_!r}"
                v_ = f"ROUNDUP(ROUND({v_},6),0)" if up_ else v_
                none_ = "OR(" + ",".join(f'INDEX({GLC("V")},AP{r})="{a_}"' for a_ in NO_SLOTS_AREAS.get(n_, ())) + ")" if NO_SLOTS_AREAS.get(n_) else "FALSE()"
                hslots_ += f'+IF(AND(A{r}="{n_}",AP{r}>0),IF({none_},0,{v_}),0)'
            fx(ws[f"AN{r}"], f'=IF(AM{r}="",0,VLOOKUP(A{r},{VMOD_T},3,FALSE)+VLOOKUP(A{r},{VMOD_T},4,FALSE)*N(B{r}){hslots_})')
            fx(ws[f"AO{r}"], f'=IF(F{r}="Vehicle Mod",IFERROR(VLOOKUP(A{r},{HP_T},2,FALSE),0),0)')
            fx(ws[f"AP{r}"], f'=IF(AND(F{r}="Vehicle Mod",W{r}<>""),IFERROR(MATCH(W{r},{GL_N},0),0),0)')
            # host Body: the leading number after "Body " (a "18(24)" Body reads 18, like rules.vehicle_body())
            _bx = f'MID({stats_},SEARCH("Body ",{stats_})+5,5)'
            fx(ws[f"AQ{r}"], f'=IF(AP{r}=0,0,IFERROR(VALUE(LEFT({_bx},MIN(FIND(",",{_bx}&","),FIND("(",{_bx}&"("))-1)),0))')
            # AW: standard hardpoints an extra-hardpoint mod adds; AR = free (Body/3 ...) + extra ones fitted to the same host
            fx(ws[f"AW{r}"], f'=IF(F{r}="Vehicle Mod",IFERROR(VLOOKUP(A{r},{EXHP_T},2,FALSE),0),0)')
            fx(ws[f"AR{r}"], f'=IF(AP{r}=0,0,IF(INDEX({GLC("V")},AP{r})="Microdrones",0,IF(INDEX({GLC("V")},AP{r})="Small Drones",IF(AQ{r}>3,0.5,0),INT(AQ{r}/3)))'
                             f'+SUMIFS({rng("AW")},{rng("W")},W{r}))')
            fx(ws[f"AS{r}"], f'=IF(AP{r}=0,FALSE(),INDEX({GLC("B")},AP{r})="Drone")')
            fx(ws[f"AT{r}"], f'=IF(AP{r}=0,0,' + "+".join(f"MAX(0,{used(c_)}-AQ{r})" for c_ in ("Chassis", "Powertrain", "Electronic")) + ')')
            fx(ws[f"AU{r}"], f'=IF(AP{r}=0,0,' + "+".join(f"MAX(0,AQ{r}-{used(c_)})" for c_ in ("Chassis", "Powertrain", "Electronic")) + ')')
            only_ = "OR(" + ",".join(f'A{r}="{n_}"' for n_ in sorted(VEHICLES_ONLY)) + ")"
            area_ = f'INDEX({GLC("V")},AP{r})'
            # Double Clutch p.125-142 rules (vmods.py): exclusive mods, Rating = Body, Rating limits, Pilot / Sensor max 9
            cnt_ = lambda n_: f'COUNTIFS({rng("W")},W{r},{rng("A")},"{n_}")'
            xmsg_ = lambda m_: m_.replace("'", "\'")
            excl_ = "".join(f'IF(AND(A{r}="{k_}",' + "+".join(cnt_(x_) for x_ in v_[0]) + f'>0),"{xmsg_(v_[1])}",' for k_, v_ in VMOD_EXCLUSIVE.items())
            excl_ += "".join(f'IF(AND(OR(' + ",".join(f'A{r}="{x_}"' for x_ in v_[0]) + f'),{cnt_(k_)}>0),"{xmsg_(v_[1])}",' for k_, v_ in VMOD_EXCLUSIVE.items())
            bodyr_ = f'IF(AND(COUNTIF({BODYR_T},A{r})>0,N(B{r})<>AQ{r}),"Rating must equal the vehicle\'s Body ("&AQ{r}&")",'
            half_ = "".join(f'IF(AND(A{r}="{n_}",N(B{r})>INT(AQ{r}/2)),"Rating up to half the vehicle\'s Body ("&INT(AQ{r}/2)&")",' for n_ in sorted(RATING_MAX_HALF_BODY))
            dbl_ = "".join(f'IF(AND(A{r}="{n_}",N(B{r})>2*AQ{r}),"Rating up to twice the vehicle\'s Body ("&2*AQ{r}&")",' for n_ in sorted(RATING_MAX_2X_BODY))
            # the vehicle's row on this tab holds its Pilot / Sensor (BE / BF) and its mods' Rating totals (BN / BO)
            stat_cols_ = {"Pilot": ("BE", "BN"), "Sensor": ("BF", "BO")}
            max9_ = "".join(f'IF(AND(A{r}="{n_}",IFERROR(VALUE(INDEX({rng(stat_cols_[k_][0])},{hrow_}))+INDEX({rng(stat_cols_[k_][1])},{hrow_}),0)>9),"{k_} can\'t go above 9",'
                            for n_, k_ in STAT_MAX_9.items())
            pil_ = f'IFERROR(VALUE(INDEX({rng("BE")},{hrow_}))+INDEX({rng("BN")},{hrow_}),99)'     # the vehicle's Pilot with Improved Pilot
            max9_ += "".join(f'IF(AND(A{r}="{n_}",{pil_}<2*N(B{r})),"Needs Pilot of at least 2 x Rating",' for n_ in sorted(PILOT_MIN_2X))
            # types of vehicle (p.125, p.127) and the valkyrie's medevac on a drone (p.129)
            areas_ = "".join(f'IF(AND(A{r}="{n_}",' + "AND(" + ",".join(f'{area_}<>"{a_}"' for a_ in v_[0]) + f')),"{n_}: only on {v_[1]}",'
                             for n_, v_ in ALLOWED_AREAS.items())
            areas_ += "".join(f'IF(AND(A{r}="{n_}",AS{r},{cnt_(v_)}=0),"{n_}: needs {v_} on a drone",' for n_, v_ in NEEDS_ON_DRONE.items())
            n_new_ = len(re.findall(r"(?<![A-Z])IF\(", excl_ + bodyr_ + half_ + dbl_ + max9_ + areas_)) + len(DRONE_AREAS_ALLOWED)     # IF( but not COUNTIF( / SUMIF(
            fx(ws[f"AV{r}"], f'=IF(OR(F{r}<>"Vehicle Mod",AP{r}=0),"",IF(AND({only_},AS{r}),A{r}&": vehicles only, not drones",'
                             + "".join(f'IF(AND(A{r}="{n_}",AS{r},' + "AND(" + ",".join(f'{area_}<>"{a_}"' for a_ in v_) + ')),"Valkyrie module: passenger vehicles or large drones only",'
                                       for n_, v_ in DRONE_AREAS_ALLOWED.items()) + areas_ +
                             f'IF(AND(AW{r}>0,' + "OR(" + ",".join(f'{area_}="{a_}"' for a_ in NO_EXTRA_HARDPOINTS) + ')),"Microdrones can\'t add hardpoints",'
                             f'IF(AND(AW{r}>0,' + "OR(" + ",".join(f'{area_}="{a_}"' for a_ in SMALL_HARDPOINT_ONLY) + f'),OR(A{r}<>"Small hardpoint",COUNTIFS({rng("W")},W{r},{rng("AW")},">0")>1)),"Small and mini drones can only add one small hardpoint",'
                             + excl_ + bodyr_ + half_ + dbl_ + max9_ +
                             f'IF(AND(AO{r}>0,SUMIFS({rng("AO")},{rng("W")},W{r})>AR{r}),"Not enough hardpoints on "&W{r},'
                             f'IF(AND(AM{r}<>"",SUMIFS({rng("AN")},{rng("W")},W{r},{rng("AM")},AM{r})>AQ{r},2*AT{r}>AU{r}),"Not enough "&AM{r}&" mod slots on "&W{r},'
                             f'IF(AND(COUNTIF({CFUSE_N},A{r})>0,INDEX({rng("BY")},{hrow_})>INDEX({rng("BW")},{hrow_})+INDEX({rng("BX")},{hrow_})),"Not enough cargo space on "&W{r},"")))))))' + ")" * n_new_)
            # vehicle / drone rows: AX its stats; AY-BF stat values; BG-BO total Rating of each stat mod fitted to it;
            # BR/BS/BT handling on/off/multi-terrain shift, BQ new handling; BP "Hand 3/3, Body 6" for the stats mods change
            is_host = f'OR(F{r}="Vehicle",F{r}="Drone")'
            fx(ws[f"AX{r}"], f'=IF({is_host},INDEX({GLC("T")},S{r})&"","")')
            for c_, k_ in zip(("AY", "AZ", "BA", "BB", "BC", "BD", "BE", "BF"), ("Hand", "Accel", "Spd Int", "Top Spd", "Body", "Armor", "Pilot", "Sensor")):
                fx(ws[f"{c_}{r}"], f'=IF(AX{r}="","",{tok_(f"AX{r}", k_)})')
            for c_, n_ in zip(("BG", "BH", "BI", "BJ", "BK", "BL", "BM", "BN", "BO"),
                              ("Increased Structural Integrity", ("Improved Handling", "Pilot-by-Wire"), "Multi-Terrain Suspension (Static)", "Standard Armor",
                               "Milspec Plate", "Improved Acceleration", "Top Speed Increase", "Improved Pilot", "Enhanced Sensors")):
                ns_ = n_ if isinstance(n_, tuple) else (n_,)        # BH: Improved Handling + Pilot-by-Wire both lower Handling (p.125-126)
                fx(ws[f"{c_}{r}"], f'=IF(AX{r}="",0,' + "+".join(f'SUMIFS({rng("B")},{rng("A")},"{x_}",{rng("W")},A{r})' for x_ in ns_) + ')')
            fx(ws[f"BR{r}"], f'=IF(AX{r}="","",IFERROR(VALUE(LEFT(AY{r},FIND("/",AY{r}&"/")-1)),"x"))')
            fx(ws[f"BS{r}"], f'=IF(OR(AX{r}="",ISERROR(FIND("/",AY{r}))),"",IFERROR(VALUE(MID(AY{r},FIND("/",AY{r})+1,9)),"x"))')
            fx(ws[f"BT{r}"], f'=IF(OR(BS{r}="",BS{r}="x",BR{r}="x"),0,MIN(BI{r},MAX(0,BS{r}-BR{r})))')
            fx(ws[f"BQ{r}"], f'=IF(OR(AX{r}="",BR{r}="x",BS{r}="x"),"",IF(BS{r}="",MAX(1,BR{r}-BH{r})&"",MAX(1,BR{r}+BT{r}-BH{r})&"/"&MAX(1,BS{r}-BT{r}-BH{r})))')
            num_ = lambda c_: f'IFERROR(VALUE({c_}{r})&""={c_}{r},FALSE())'      # a plain whole number, like the app ("(16)" is not)
            acc_ = f"MAX(0,VALUE(AZ{r})+BL{r}*ROUNDUP(ROUND(VALUE(AZ{r})*0.3,6),0)-INT(BJ{r}/2))"
            si_ = f"MAX(0,VALUE(BA{r})-5*BK{r})"
            top_ = f"MAX(0,VALUE(BB{r})+ROUNDUP(ROUND(VALUE(BB{r})*0.2*BM{r},6),0)-10*BJ{r})"
            parts_ = (f'IF(AND(BQ{r}<>"",BQ{r}<>AY{r}),"Hand "&BQ{r}&"|","")'
                      f'&IF({num_("AZ")},IF({acc_}<>VALUE(AZ{r}),"Accel "&{acc_}&"|",""),"")'
                      f'&IF({num_("BA")},IF({si_}<>VALUE(BA{r}),"Spd Int "&{si_}&"|",""),"")'
                      f'&IF({num_("BB")},IF({top_}<>VALUE(BB{r}),"Top Spd "&{top_}&"|",""),"")'
                      + "".join(f'&IF(AND({num_(sc_)},{mc_}{r}<>0),"{k_} "&(VALUE({sc_}{r})+{mc_}{r})&"|","")'
                                for sc_, mc_, k_ in (("BC", "BG", "Body"), ("BD", "BJ", "Armor"), ("BE", "BN", "Pilot"), ("BF", "BO", "Sensor"))))
            # cargo space (Double Clutch p.126-129): BU seating text, BV seats, BW base CF, BX CF from Cargo Space, BY CF the mods use;
            # BZ on a mod row: the CF it uses
            fx(ws[f"BZ{r}"], f'=IF(F{r}="Vehicle Mod",IFERROR(VLOOKUP(A{r},{CFUSE_T},2,FALSE)+VLOOKUP(A{r},{CFUSE_T},3,FALSE)*N(B{r}),0),0)')
            seat_ = f'SUBSTITUTE(SUBSTITUTE({tok_(f"AX{r}", "Seats")},";"," "),"*"," ")&" "'
            fx(ws[f"BU{r}"], f'=IF(AX{r}="","",LEFT({seat_},FIND(" ",{seat_})-1))')
            # program slots (Core p.201): half the Pilot (with Improved Pilot) rounded up; CT the slots the Software tab's programs use
            fx(ws[f"CS{r}"], f'=IF(AND(AX{r}<>"",{num_("BE")}),ROUNDUP((VALUE(BE{r})+BN{r})/2,0),"")')
            fx(ws[f"CT{r}"], f'=IF(CS{r}="","",SUMIFS({SWT_CS},{SWT_W},A{r}))')
            for c_ in ("CS", "CT"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
            a_ = f'LEFT(BU{r},FIND("/",BU{r}&"/")-1)'
            b_ = f'IF(ISERROR(FIND("/",BU{r})),"",MID(BU{r},FIND("/",BU{r})+1,99))'
            isn_ = lambda x_: f'IFERROR(VALUE({x_})&""={x_},FALSE())'
            fx(ws[f"BV{r}"], f'=IF(AX{r}="",0,IF(AND({isn_(a_)},OR({b_}="",{isn_(b_)})),IF({b_}="",VALUE({a_}),MAX(VALUE({a_}),VALUE({b_}))),0))')
            harea_ = f'INDEX({GLC("V")},S{r})'
            factor_ = "".join(f'IF({harea_}="{a2_}",{f_},' for a2_, f_ in CF_SEAT_FACTOR_AREAS.items()) + f"{CF_SEAT_FACTOR}" + ")" * len(CF_SEAT_FACTOR_AREAS)
            extra_ = "+".join(f'IF({harea_}="{a2_}",{e_},0)' for a2_, e_ in CF_EXTRA_AREAS.items()) or "0"
            fx(ws[f"BW{r}"], f'=IF(F{r}="Vehicle",BV{r}*{factor_}+{extra_},0)')
            fx(ws[f"BX{r}"], f'=IF(AX{r}="",0,' + "+".join(f'{v_}*SUMIFS({rng("B")},{rng("A")},"{n_}",{rng("W")},A{r})' for n_, v_ in CF_ADD.items()) + ')')
            fx(ws[f"BY{r}"], f'=IF(AX{r}="",0,SUMIFS({rng("BZ")},{rng("W")},A{r}))')
            cf_any = "+".join(f'COUNTIFS({rng("W")},A{r},{rng("A")},"{n_}")' for n_ in list(CF_USE) + list(CF_ADD))
            parts_ += f'&IF({cf_any}>0,"CF "&BY{r}&"/"&(BW{r}+BX{r})&"|","")'
            fx(ws[f"BP{r}"], f'=IF(AX{r}="","",IF(({parts_})="","",SUBSTITUTE(LEFT({parts_},LEN({parts_})-1),"|",", ")))')
            for c_ in ("BU", "BV", "BW", "BX", "BY", "BZ"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
            for c_ in ("AX", "AY", "AZ", "BA", "BB", "BC", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BK", "BL", "BM", "BN", "BO", "BP", "BQ", "BR", "BS", "BT"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
            for c_ in ("AM", "AN", "AO", "AP", "AQ", "AR", "AS", "AT", "AU", "AV", "AW"):
                ws[f"{c_}{r}"].font = F(size=8, color="999999")
        fx(ws[f"V{r}"], f'=IF(S{r}=0,"",{gl("U")}&IF({gl("W")}&""<>""," p."&{gl("W")},""))', center=False)
        # hidden order key for the Character Sheet's weapon list: weapon n -> n*100, its accessories n*100+1, +2, ... (first weapon with that name)
        fx(ws[f"AB{r}"], f'=IF(T{r}<>"",T{r}*100,IF(AND(F{r}="Weapon Accessory",W{r}<>""),IFERROR(INDEX($T${F0}:$T${L0},MATCH(W{r},$A${F0}:$A${L0},0))*100'
                         f'+COUNTIFS($F${F0}:F{r},"Weapon Accessory",$W${F0}:W{r},W{r}),""),""))')
        ws[f"AB{r}"].font = F(size=8, color="999999")
        fx(ws[f"AC{r}"], f'=IF(F{r}="Weapon Accessory",IFERROR(VLOOKUP(A{r},{MOUNT_T},2,FALSE),""),"")')     # hidden: the accessory's mount
        ws[f"AC{r}"].font = F(size=8, color="999999")
    ws[f"T{F0-1}"] = 0; ws[f"U{F0-1}"] = 0      # hidden seeds for the weapon/augmentation counters (columns T, U are hidden)
    dv_list(ws, f"D{F0}:D{L0}", "=" + LR["Grade"])
    if ws is ARM:          # Armor tab: column E = worn (user's request, Dec 2026); armor costs no Essence, so "In capacity" isn't needed here
        dv_list(ws, f"E{F0}:E{L0}", "=" + LR["Yes/No"], prompt="Worn? Blank or Yes = worn, No = owned but not worn. Only what's worn counts "
                "toward Defense Rating (the best body armor, plus helmets, shields and accessories, Core p.266). An armor mod goes with the armor it's fitted to.")
    elif ws is MAGW:       # Magical tab: column E = bonded (user's request, Dec 2026; Core p.154)
        dv_list(ws, f"E{F0}:E{L0}", "=" + LR["Yes/No"], prompt="Bonded? Yes = the focus is bonded to you (Karma = Force x 2, 3 or 6, Core p.153; "
                "at creation on the Karma budget, in play on the Karma log). At most Magic foci, Force up to Magic, total Force up to Magic x 5.")
    elif ws is WP:         # Weapons tab: column E = in use (user's request, Dec 2026): a shield not in use doesn't count toward Defense Rating
        dv_list(ws, f"E{F0}:E{L0}", "=" + LR["Yes/No"], prompt="In use? Blank or Yes = in use, No = owned but not in use. A shield counts toward "
                "Defense Rating only while in use. A weapon accessory goes with the weapon it's fitted to.")
    else:
        dv_list(ws, f"E{F0}:E{L0}", "=" + LR["Yes/No"])
    for _name, _hr, _a, _b in _AR:
        if _name == "Vehicle & Drone Mods":     # free text: the vehicle / drone it is fitted to
            dv_ = DataValidation(allow_blank=True, showInputMessage=True, prompt="Type the name of the vehicle or drone (on this tab) this mod is fitted to, e.g. Ford Americar.")
            ws.add_data_validation(dv_); dv_.add(f"W{_a}:W{_b}")
            continue
        if _name == "Weapon Accessories":     # free text: the weapon it is fitted to
            dv_ = DataValidation(allow_blank=True, showInputMessage=True, prompt="Type the name of the weapon (on this tab) this accessory is fitted to, e.g. Ares Predator VI.")
            ws.add_data_validation(dv_); dv_.add(f"W{_a}:W{_b}")
            continue
        if _name == "ID":     # free text: the fake SIN's name, or on a fake license the SIN it is issued on (Core p.273)
            dv_ = DataValidation(allow_blank=True, showInputMessage=True,
                                 prompt="Fake SIN: type the name on the SIN. Fake license: type the name of the fake SIN it is on (rating can't exceed the SIN's).")
            ws.add_data_validation(dv_); dv_.add(f"W{_a}:W{_b}")
            continue
        if ws is ELX:          # Electronics tab: free text, the commlink an upgrade / hack is on
            dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"], strict=False,
                    prompt="Commlink upgrades / hacks: the commlink (on the Commlinks tab) they're on. An RCC: RCC headware (Ware tab) if it's implanted. Auto-injector etc.: the drug.")
            continue
        if ws is CML or ws is DCK:          # free text: the implant a commlink / cyberdeck sits in (Ware tab)
            dev_w = "commlink: Commlink implant" if ws is CML else "cyberdeck: Cyberdeck implant"
            dv_ = DataValidation(allow_blank=True, showInputMessage=True,
                                 prompt=f"An implanted {dev_w} (on the Ware tab, Core p.283-284; its price adds this one's). Blank = carried.")
            ws.add_data_validation(dv_); dv_.add(f"W{_a}:W{_b}")
            continue
        if ws is SWT:          # Software tab: free text, the cyberdeck / commlink an agent runs on
            dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"], strict=False,
                    prompt="Agent: the cyberdeck (a custom deck: Core) or commlink hacked into an Agent Box it runs on. Programs / autosofts: the cyberdeck, RCC, vehicle or drone running them. Skillsofts: Skilljack. Blank = just owned.")
            continue
        if ws is MSC:          # Misc tab: free text, the glasses / goggles / earbuds ... a vision or audio mod sits in
            dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"], strict=False,
                    prompt="Vision / audio enhancements: the glasses, goggles, contacts, binoculars, camera, earbuds or headphones they're fitted to. A medkit: Built-in medkit (Ware tab) if it's built into a cyberlimb.")
            continue
        if ws is ARM:          # Armor tab: free text, the armor an armor mod sits in
            dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"], strict=False,
                    prompt="Armor modifications with a [Capacity] cost: the armor (or helmet) it's fitted to; it then uses that armor's Capacity.")
            continue
        if ws is AU:          # Ware tab: also free text (the cyberlimb / cybereyes ... an item sits in), so the list is only suggestions
            dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"], strict=False,
                    prompt="Arms / legs: Left or Right. Ware with a [Capacity] cost: the cyberlimb, cybereyes or cyberears it sits in. Custom fitted cyberlimb: the limb. Hardwires / recorders: the skill. Auto-injector: the drug.")
            continue
        dv_list(ws, f"W{_a}:W{_b}", "=" + LR["Skill / contents"],
                prompt="Skill hardwires / reflex recorders: pick the skill. Auto-injector, Expanded reservoir, Killswitch: pick the drug or toxin loaded (its dose cost is added).")
    for _name, _hr, _a, _b in _AR:      # item rows only, so the section heading rows keep their header style
        status_fmt(ws, f"R{_a}:R{_b}")
    dv_list(ws, f"Z{F0}:Z{L0}", "=" + LR["Yes/No"], prompt="Yes = bought during play. Counts once Creation finished? is Yes on the Career tab: then the cost "
            "comes off the career nuyen balance instead of the creation budget, and the Avail 6 limit doesn't apply.")
    ws.column_dimensions["AA"].hidden = True
    label(ws[f"A{T0}"], "Totals", True)
    fx(ws[f"J{T0}"], f'=SUMIF(AA{F0}:AA{L0},0,J{F0}:J{L0})', '#,##0"¥"', bold=True)      # creation spending (rows not bought in play)
    fx(ws[f"Z{T0}"], f'=SUMIF(AA{F0}:AA{L0},1,J{F0}:J{L0})', '#,##0"¥"', bold=True)      # bought in play (Career tab)
    ws[f"Z{T0}"].comment = Comment("Cost of items bought in play on this tab. Taken off the nuyen balance on the Career tab.", "Builder")
    fx(ws[f"K{T0}"], f"=SUM(K{F0}:K{L0})", "0.00###", bold=True)
    fx(ws[f"P{T0}"], f"=SUM(P{F0}:P{L0})", bold=True)
    # Cumulative armor (Firing Squad p.49-50) adds its DR on top of the best body armor
    _cum = ("Securetech AAS", "SecureTech Invisi-Shield Armor")
    # shields in use: deployed wrist shields (Ware tab CQ) and hand-held ones (Weapons tab CQ = in use x quantity)
    _WRIST_N = f"SUMIFS('Gear - Ware'!$CQ${AF}:$CQ${ALR},'Gear - Ware'!$A${AF}:$A${ALR},\"{WRIST_SHIELD}\")"
    _HAND_N = f"SUMIFS('Gear - Weapons'!$CQ${WF}:$CQ${WLR},'Gear - Weapons'!$CP${WF}:$CP${WLR},\"shield\")"
    # only what's worn (column CB, user's request Dec 2026: on the Armor tab; shields on the Weapons tab while in use)
    _w = f',CB{F0}:CB{L0},"Yes"' if ws in (ARM, WP) else ""          # Weapons tab: shields in use only
    fx(ws[f"Q{T0}"], f'=IFERROR(_xlfn.MAXIFS(Q{F0}:Q{L0},F{F0}:F{L0},"Armor"{_w},' + ",".join(f'A{F0}:A{L0},"<>{c_}"' for c_ in _cum) + ')' + ",0)"
                     + "".join(f'+SUMIFS(Q{F0}:Q{L0},A{F0}:A{L0},"{c_}"{_w})' for c_ in _cum)
                     + f'+SUMIFS(Q{F0}:Q{L0},F{F0}:F{L0},"Armor Accessory"{_w})+SUMIFS(Q{F0}:Q{L0},F{F0}:F{L0},"Melee",CP{F0}:CP{L0},"<>shield"{_w})'
                     # shields: the best N count (Gear - Summary GM0+2, blank = 3; Body Shop p.49 says 2): deployed wrist shields (+4) first, then hand-held ones (+2)
                     + (f'+{_HAND_DEF}*MIN({_HAND_N},MAX(0,{SHIELD_MAX}-{_WRIST_N}))' if ws is WP else "")
                     # dermal plating / orthoskin add their Rating (Core p.287, 293)
                     + "".join(f'+SUMIF(A{F0}:A{L0},"{d_}",B{F0}:B{L0})' for d_ in ("Dermal plating", "Orthoskin"))
                     # deployed wrist shields (Body Shop p.49; column CR on the Ware tab)
                     + (f'+{_WRIST_DEF}*MIN({_WRIST_N},{SHIELD_MAX})+SUMIFS(Q{F0}:Q{L0},CP{F0}:CP{L0},"lacing")' if ws is AU else ""), bold=True)
    ws[f"Q{T0}"].comment = Comment("Defense from armor = best body armor + helmets/shields/accessories, counting only what's worn (column E: No = not worn). Armor doesn't stack (Core p.266), except Cumulative armor (Securetech AAS, SecureTech Invisi-Shield; Firing Squad p.49-50). Dermal plating and orthoskin add their Rating (Core p.287, 293).", "Builder")
    ws.freeze_panes = f"B{F0}"


# ------------------------- CHARACTER SHEET ----------------------------
title(CS, "Character Sheet", "Read-only summary. Everything here comes from the Build, Magic and Gear - tabs.")
widths(CS, {"A": 24, "B": 11, "C": 11, "D": 3, "E": 22, "F": 17, "G": 10, "H": 3, "I": 30, "J": 42})
def kv(r, c, k, f_, fmt=None):
    label(CS.cell(row=r, column=c), k, bold=True)
    cell = CS.cell(row=r, column=c + 1)
    link(cell, f_, fmt, center=False)
kv(4, 1, "Name", "=Build!$B$5"); kv(5, 1, "Metatype", "=Build!$B$8"); kv(6, 1, "Concept", "=Build!$B$7"); kv(7, 1, "Magic/Res.", "=Build!$B$9")
kv(4, 5, "Player", "=Build!$B$6"); kv(5, 5, "Essence", "=Build!$Q$24", "0.00###"); kv(6, 5, "Karma left", "=Build!$Q$13"); kv(7, 5, "Nuyen left", "=Build!$Q$20", '#,##0"¥"')
kv(8, 5, "Transhuman grade", f'=IF(N(Build!$A${TH_R})=0,"—",Build!$A${TH_R}&" (Essence hole "&TEXT(Build!$C${TH_R},"0.0")&")")')
kv(4, 9, "Status", f"=IF({LEGAL_CELL}=\"OK\",\"Legal build\",\"Build has open issues (see Build!P40)\")")
CS.merge_cells("B4:C4"); CS.merge_cells("B5:C5"); CS.merge_cells("B6:C6"); CS.merge_cells("B7:C7")
kv(5, 9, "Real name", '=IF(Build!$K$5="","",Build!$K$5)')
kv(6, 9, "Gender / age", '=IF(Build!$K$6&Build!$K$7="","",Build!$K$6&IF(AND(Build!$K$6<>"",Build!$K$7<>""),", ","")&Build!$K$7)')
kv(7, 9, "Size / weight", '=IF(Build!$K$9&Build!$K$10="","",Build!$K$9&IF(AND(Build!$K$9<>"",Build!$K$10<>""),", ","")&Build!$K$10)')

section(CS, 9, 1, "ATTRIBUTES", 3)
header(CS, 10, 1, ["Attribute", "Rating", "Augmented"])
for i, a in enumerate(names):
    r = 11 + i
    label(CS[f"A{r}"], a, True)
    link(CS[f"B{r}"], f"=Build!$I${ATT_ROWS[a]}")
    link(CS[f"C{r}"], f"=Build!$L${ATT_ROWS[a]}")
section(CS, 9, 5, "DERIVED", 3)
for i, r_ in enumerate(range(27, 40)):
    r = 10 + i
    label(CS[f"E{r}"], f"=Build!$P${r_}")
    link(CS[f"F{r}"], f"=Build!$Q${r_}")
    CS.merge_cells(start_row=r, start_column=6, end_row=r, end_column=7)

section(CS, 9, 9, "QUALITIES", 2)
r = 10
label(CS[f"I{r}"], "Racial", True); link(CS[f"J{r}"], f'=IFERROR(INDEX(Metatypes!$L$4:$L${3+NMT},MATCH(Build!$B$8,{MT_A},0)),"")'
                                         f'&IF(Build!{COLL}<>"","; SURGE collective: "&Build!{COLL},"")', center=False)
for i, br in enumerate(list(range(PF, PL + 1)) + list(range(NF, NL + 1))):
    rr = 11 + i
    link(CS[f"I{rr}"], f'=IF(Build!$A${br}="","",Build!$A${br}&IF(Build!$B${br}<>""," ("&Build!$B${br}&")","")&IF(N(Build!$C${br})>1," "&Build!$C${br},""))', center=False)
    link(CS[f"J{rr}"], f'=IF(Build!$A${br}="","",Build!$D${br}&" ("&IF(Build!$D${br}="Positive",-Build!$G${br},"+"&Build!$H${br})&" Karma)")', center=False)

section(CS, 23, 1, "ACTIVE SKILLS (rank > 0)", 3)
header(CS, 24, 1, ["Skill", "Rank", "Dice pool"])
CS["E24"] = "Specialization"; CS["E24"].font = F(bold=True, color="FFFFFF"); CS["E24"].fill = HDR_FILL
# helper: running count on Build col O for skills with rank > 0
for i in range(len(SKILLS)):
    r = SK_FIRST + i
    B[f"O{r}"] = f'=IF(U{r}>0,COUNTIF($U${SK_FIRST}:U{r},">0"),"")'
    B[f"O{r}"].font = F(size=8, color="FFFFFF")
for i in range(len(SKILLS)):
    r = 25 + i
    m = f"MATCH({i+1},Build!$O${SK_FIRST}:$O${SK_LAST},0)"
    link(CS[f"A{r}"], f'=IFERROR(INDEX(Build!$A${SK_FIRST}:$A${SK_LAST},{m}),"")', center=False)
    link(CS[f"B{r}"], f'=IFERROR(IF(INDEX(Build!$U${SK_FIRST}:$U${SK_LAST},{m})<>INDEX(Build!$F${SK_FIRST}:$F${SK_LAST},{m}),INDEX(Build!$U${SK_FIRST}:$U${SK_LAST},{m})&" ("&INDEX(Build!$M${SK_FIRST}:$M${SK_LAST},{m})&")",INDEX(Build!$F${SK_FIRST}:$F${SK_LAST},{m})),"")')
    link(CS[f"C{r}"], f'=IFERROR(INDEX(Build!$J${SK_FIRST}:$J${SK_LAST},{m}),"")')
    link(CS[f"E{r}"], f'=IFERROR(IF(INDEX(Build!$G${SK_FIRST}:$G${SK_LAST},{m})="","",INDEX(Build!$G${SK_FIRST}:$G${SK_LAST},{m})&" (+2)"),"")', center=False)
section(CS, 23, 9, "KNOWLEDGE & LANGUAGES", 2)
for i in range(10):
    r = 24 + i
    link(CS[f"I{r}"], f'=IF(Build!$A${KF+i}="","",Build!$A${KF+i})', center=False)
    link(CS[f"J{r}"], f'=IF(Build!$A${KF+i}="","",Build!$B${KF+i})', center=False)
section(CS, 35, 9, "CONTACTS (Connection / Loyalty)", 2)
for i in range(8):
    r = 36 + i
    link(CS[f"I{r}"], f'=IF(Build!$A${CF_+i}="","",Build!$A${CF_+i}&" — "&Build!$B${CF_+i})', center=False)
    link(CS[f"J{r}"], f'=IF(Build!$A${CF_+i}="","",Build!$C${CF_+i}&" / "&Build!$D${CF_+i})', center=False)

W0 = 46
section(CS, W0, 1, "WEAPONS", 10)
header(CS, W0 + 1, 1, ["Weapon", "Category", "Qty"])
CS.cell(row=W0 + 1, column=5, value="DV").font = F(bold=True, color="FFFFFF")
CS.cell(row=W0 + 1, column=6, value="AR").font = F(bold=True, color="FFFFFF")
CS.cell(row=W0 + 1, column=7, value="Stats").font = F(bold=True, color="FFFFFF")
for c in range(4, 11):
    CS.cell(row=W0 + 1, column=c).fill = HDR_FILL
for i in range(25):
    r = W0 + 2 + i
    # weapons in tab order, each followed by its accessories (hidden key column AB on the Weapons tab)
    m = f"MATCH(SMALL({QWP}!$AB${WF}:$AB${WLR},{i+1}),{QWP}!$AB${WF}:$AB${WLR},0)"
    link(CS[f"A{r}"], f'=IFERROR(IF(INDEX({QWP}!$F${WF}:$F${WLR},{m})="Weapon Accessory","   ↳ ","")&INDEX({QWP}!$A${WF}:$A${WLR},{m}),"")', center=False)
    link(CS[f"B{r}"], f'=IFERROR(INDEX({QWP}!$F${WF}:$F${WLR},{m}),"")')
    link(CS[f"C{r}"], f'=IFERROR(IF(INDEX({QWP}!$C${WF}:$C${WLR},{m})="",1,INDEX({QWP}!$C${WF}:$C${WLR},{m})),"")')
    link(CS[f"E{r}"], f'=IFERROR(INDEX({QWP}!$X${WF}:$X${WLR},{m}),"")')
    link(CS[f"F{r}"], f'=IFERROR(INDEX({QWP}!$Y${WF}:$Y${WLR},{m}),"")')
    link(CS[f"G{r}"], f'=IFERROR(INDEX({QWP}!$L${WF}:$L${WLR},{m}),"")', center=False)
    CS.merge_cells(start_row=r, start_column=7, end_row=r, end_column=10)
A0 = W0 + 28
section(CS, A0, 1, "AUGMENTATIONS", 10)
header(CS, A0 + 1, 1, ["Augmentation", "Rating", "Essence"])
CS.cell(row=A0 + 1, column=5, value="Grade / notes").font = F(bold=True, color="FFFFFF")
for c in range(4, 11):
    CS.cell(row=A0 + 1, column=c).fill = HDR_FILL
for i in range(25):
    r = A0 + 2 + i
    def pick(col):            # augmentations come from the Gear - Ware tab
        return f"INDEX({QWARE}!${col}${AF}:${col}${ALR},MATCH({i+1},{QWARE}!$U${AF}:$U${ALR},0))"
    link(CS[f"A{r}"], f'=IFERROR({pick("A")},"")', center=False)
    link(CS[f"B{r}"], f'=IFERROR(IF({pick("B")}="","",{pick("B")}),"")')
    link(CS[f"C{r}"], f'=IFERROR({pick("K")},"")', "0.00###")
    link(CS[f"E{r}"], f'=IFERROR(IF({pick("D")}="","Standard",{pick("D")})&" — "&{pick("L")},"")', center=False)
    CS.merge_cells(start_row=r, start_column=5, end_row=r, end_column=10)
P0 = A0 + 28
section(CS, P0, 1, "SPELLS / POWERS / COMPLEX FORMS", 10)
for i in range(20):
    r = P0 + 1 + i
    link(CS[f"A{r}"], f'=IF(Magic!$A${21+i}="","",Magic!$A${21+i}&" (Drain "&Magic!$G${21+i}&")")', center=False)
    CS.merge_cells(start_row=r, start_column=1, end_row=r, end_column=3)
for i in range(15):
    r = P0 + 1 + i
    link(CS[f"E{r}"], f'=IF(Magic!$A${45+i}="","",Magic!$A${45+i}&IF(Magic!$B${45+i}<>""," ("&Magic!$B${45+i}&")","")&IF(N(Magic!$C${45+i})>0," "&Magic!$C${45+i},""))', center=False)
    CS.merge_cells(start_row=r, start_column=5, end_row=r, end_column=7)
for i in range(12):
    r = P0 + 1 + i
    link(CS[f"I{r}"], f'=IF(Magic!$A${64+i}="","",Magic!$A${64+i}&" (Fade "&Magic!$B${64+i}&")")', center=False)
MA_CS = P0 + 22
section(CS, MA_CS, 1, "MARTIAL ARTS", 10)
for i in range(3):
    r = MA_CS + 1 + i
    link(CS[f"A{r}"], f'=IF(Build!$A${MAF+i}="","",Build!$A${MAF+i}&" — signature: "&Build!$C${MAF+i}&IF(Build!$E${MAF+i}<>"","; also: "&Build!$E${MAF+i},""))', center=False)
    CS.merge_cells(start_row=r, start_column=1, end_row=r, end_column=10)
CS.print_area = f"A1:J{MA_CS+4}"
CS.page_setup.fitToWidth = 1
CS.sheet_properties.pageSetUpPr.fitToPage = True
CS.page_setup.fitToHeight = 0

# ------------------------------- CAREER --------------------------------
import career as CAREER_
CAREER = CAREER_.build(globals())
assert CAREER["AT0"] == 12, "Magic!B16 reads the Career tab's Magic row at 12 + its index"

# ------------------------------- GUIDE --------------------------------
title(guide, "Shadowrun 6E Character Builder", "Priority-system character creation for Shadowrun: Sixth World, built from the Core Rulebook (City Edition: Hong Kong) in your folder.")
guide.column_dimensions["A"].width = 6
guide.column_dimensions["B"].width = 170
lines = [
    ("HOW TO USE", None),
    ("1", "Build tab: enter name/metatype/Magic type, then assign A–E priorities. The 'Gives' column shows what each priority buys you."),
    ("2", "Spend adjustment points (special racial attributes, Edge, Magic/Resonance) and attribute points. Raise anything further with Karma +ranks."),
    ("3", "Spend skill points; add a specialization and choose whether it's paid with Points or Karma. Add knowledge/language skills (free = Logic)."),
    ("4", "Pick up to 6 qualities in total: positive ones in the green POSITIVE block, negative ones in the red NEGATIVE block (each dropdown lists only that type). "
          "Enter a level for levelled qualities; for Allergy type the Karma bonus in 'Override Karma'."),
    ("5", "Magic tab: pick spells / adept powers / complex forms. Gear - Summary tab: pick a lifestyle and see the totals. Gear - Armor, Weapons, Drugs, Vehicles, Commlinks, Cyberdecks, Software, Electronics, ID, Tools, Misc, Magical tabs: pick those items. Gear - Ware tab: pick cyberware, bioware, geneware, nanotech and grades."),
    ("6", "Spend Karma down to 5 or less (convert to nuyen at 2,000¥ each in Build!Q11) and nuyen down to 5,000¥ or less."),
    ("7", "When every line in Build ▸ VALIDATION says OK, the character is legal. Print the Character Sheet tab."),
    ("8", "Career tab: set 'Creation finished?' to Yes to go into play. Log Karma from runs and what you spend it on on the Career - Karma Log tab (costs fill in from Core p.68-69), and nuyen in and out on the Career - Nuyen Log tab. The Character Sheet then shows the current ratings, Karma and nuyen. To buy gear or ware in play, add it on its Gear tab and set 'Bought in play?' (column Z) to Yes: it's paid from the career nuyen balance and the Avail 6 limit doesn't apply."),
    ("", ""),
    ("CREATION METHODS (Build ▸ Creation method)", None),
    ("•", "Priority (Core p.62): assign A–E, each letter once."),
    ("•", "Sum-to-Ten (Companion p.27): letters cost E 0, D 1, C 2, B 3, A 4 and must total 10; letters may repeat."),
    ("•", "Point Buy (Companion p.28-29): 100 CP, all must be spent. Awakened/Emerged 10 CP (Magic/Resonance starts at 1, aspected 2). "
          "Free: 1 adjustment point, 4 attribute points, 12 skill points, 10,000¥. Buy extra adjustment points 4 CP (max 12), attribute points 2 CP (max 20), "
          "skill points 2 CP (max 20), 20,000¥ per CP (max 22). Power points 4 CP (8 for mystic adepts), up to Magic; spells/forms 2 CP or 5 Karma each, "
          "up to Magic×2 / Resonance×2. Max one specialization. Metatype is free in CP (metavariant Karma still applies). Enter purchases in Build columns E-G "
          "and on the Magic tab's Point Buy box."),
    ("", ""),
    ("TRANSHUMANISM (optional rule, Build section 9)", None),
    ("•", "Sixth World Companion p.146. Mundanes only. Grade g costs 10 + g Karma (1 = 11, 2 = 23 total, 3 = 36 total), paid from creation Karma. "
          "Each grade adds 1.0 to an Essence hole; augmentation Essence is paid from the hole first, so Essence = 6 − (augmentation Essence − hole). "
          "It doesn't allow extra limbs beyond the normal two arms, two legs, one head and one torso. Leave the grade at 0 if your GM doesn't use the rule."),
    ("", ""),
    ("COLOR KEY", None),
    ("■", "Yellow cell with blue text = input. Black text = formula. Green text = pulled from another tab. Green/red status cells = checks."),
    ("", ""),
    ("RULES BUILT IN (Core Rulebook page refs)", None),
    ("•", "Priority Table and metatype availability (p.64); metatype attribute maxima and racial qualities (p.64)."),
    ("•", "Adjustment points only on special racial attributes, Edge and Magic/Resonance (p.63). Only one Physical/Mental attribute at max (p.63)."),
    ("•", "Skills max 6 (7 with Aptitude), only one at max; specialization = 1 skill point or 5 Karma (p.65)."),
    ("•", "Karma: 50 starting (prime runner 100, Core p.63: Build R4, R5); attributes & skills cost 5 × new rank per rank; knowledge skills 3; max 5 left over (p.66-69)."),
    ("•", "Qualities: max 6, net bonus Karma max 20 (p.66). Karma → nuyen at 2,000¥ (5,000¥ with In Debt) (p.66)."),
    ("•", "Gear availability ≤ 6 at creation (p.66); max 5,000¥ left over (p.68); ware grades (p.282)."),
    ("•", "Spells = priority Magic × 2; adepts get PP = Magic; mystic adepts split Magic; complex forms = Resonance × 2 (p.65-66)."),
    ("•", "Derived: Initiative REA+INT + 1D6; Defense = Body + armor; Composure, Judge Intentions, Memory, Lift/Carry (p.67-68); "
          "monitors 8 + ⌈BOD/2⌉, 8 + ⌈WIL/2⌉, overflow BOD×2."),
    ("", ""),
    ("LIMITS / THINGS TO CHECK BY HAND", None),
    ("•", "Data comes from all the PDFs in the folder: Core Rulebook (City Ed. Hong Kong), Sixth World Companion, Street Wyrd, Firing Squad, Body Shop, Hack & Slash, "
          "Double Clutch, Deadly Arts, Power Plays, No Future, Lifestyles of the Shadowy & Infamous, Deus ex Arcana, Smooth Operations and Shoot Straight. "
          "Every data row has a Source column. Gun Rack is weapon cards that mostly repeat Core/Firing Squad stats. Null Value (factions and NPCs) and "
          "Wild Life (critters and critter qualities) add no character options. Deus ex Arcana, Smooth Operations and Shoot Straight spells, powers and gear "
          "were entered by hand from the books."),
    ("•", "Supplement data was machine-extracted from the PDFs' two-column text and tables, then spot-checked. Core values were checked by hand. Treat supplement rows "
          "(especially gear stats and qualities marked 'Cost varies') as a starting point and verify against the book before relying on them."),
    ("•", "Metavariants (Companion): pick them as the Metatype. Their Karma cost is charged in Build ▸ Karma, and their adjustment points per priority come from the "
          "Metatypes tab. Infected types (ghoul, vampire…) are listed as qualities named 'Infected: …'."),
    ("•", "Lifestyles use the Lifestyle Point tiers from Lifestyles of the Shadowy & Infamous (e.g., 'Middle (15 LP)')."),
    ("•", "Values were transcribed from the PDF's two-column text; a few quality costs and adept power costs were resolved from that layout. Spot-check anything that matters."),
    ("•", "Augmentation bonuses apply automatically only for wired reflexes, reaction enhancers, synaptic booster, muscle toner/augmentation, cerebral booster, "
          "Improved Reflexes and Improved Physical Attribute. Use 'Other bonus' on Build for anything else."),
    ("•", "Ware with a Capacity cost in brackets ([2], [Rating]...) can sit in a cyberlimb, cybereyes, cyberears or other ware with Capacity: put that item's name in column W (Gear - Ware tab). It then costs no Essence, the host's Notes show the Capacity used, and items in an over-full host are flagged (Core p.245). Left empty, the item is implanted on its own and costs Essence ('In capacity? = Yes' still makes any item free of Essence by hand)."),
    ("•", "Vehicles and drones are in the gear list (Double Clutch etc.) but vehicle mods, ammo types, spirits and sprites aren't modelled."),
]
r = 4
for a, b in lines:
    if b is None:
        guide[f"A{r}"] = a; guide[f"A{r}"].font = F(bold=True, color="C0392B", size=11)
    else:
        guide[f"A{r}"] = a; guide[f"B{r}"] = b
        guide[f"A{r}"].font = F(bold=True); guide[f"B{r}"].font = F()
        guide[f"B{r}"].alignment = Alignment(wrap_text=True, vertical="top")
    r += 1
guide[f"A{r+1}"] = "Example character included." if EXAMPLE else "Blank template."
guide[f"A{r+1}"].font = F(italic=True, color="555555")

# --------------------------- EXAMPLE DATA ------------------------------
if EXAMPLE:
    vals = {"B10": "Priority", "B5": "Razor", "B6": "Example", "B7": "Street samurai", "B8": "Ork", "B9": "Mundane",
            "B13": "B", "B14": "D", "B15": "C", "B16": "E", "B17": "A"}
    for k, v in vals.items():
        B[k].value = v
    att = {"Body": (2, 3, 0), "Agility": (0, 5, 0), "Reaction": (0, 4, 0), "Strength": (0, 1, 1), "Willpower": (0, 1, 1),
           "Logic": (0, 0, 0), "Intuition": (0, 1, 1), "Charisma": (0, 1, 0), "Edge": (2, 0, 0)}
    for a, (f_, g_, h_) in att.items():
        r = ATT_ROWS[a]
        if f_: B[f"F{r}"] = f_
        if g_: B[f"G{r}"] = g_
        if h_: B[f"H{r}"] = h_
    sks = {"Firearms": (6, "Pistols (Heavy)", "Points"), "Close Combat": (4, "Blades", "Karma"), "Athletics": (3, None, None),
           "Perception": (3, None, None), "Stealth": (2, None, None), "Piloting": (1, None, None)}
    for i, s in enumerate(SKILLS):
        if s[0] in sks:
            r = SK_FIRST + i
            pts, sp, paid = sks[s[0]]
            B[f"D{r}"] = pts
            if sp:
                B[f"G{r}"] = sp; B[f"H{r}"] = paid
    for i, (n, t) in enumerate([("English", "Native Language"), ("Street Gangs", "Knowledge"), ("Or'zet", "Language")]):
        B[f"A{KF+i}"] = n; B[f"B{KF+i}"] = t
    for i, n in enumerate(["High Pain Tolerance", "Ambidextrous"]):
        B[f"A{PF+i}"] = n
    for i, (n, d) in enumerate([("SINner", "National SIN"), ("Distinctive Style", "Chrome mohawk")]):
        B[f"A{NF+i}"] = n; B[f"B{NF+i}"] = d
    for i, (n, role, c, l) in enumerate([("Mama Lu", "Fixer", 2, 2), ("Doc Wire", "Street doc", 2, 2), ("Tank", "Bartender", 2, 2)]):
        B[f"A{CF_+i}"] = n; B[f"B{CF_+i}"] = role; B[f"C{CF_+i}"] = c; B[f"D{CF_+i}"] = l
    gear = [("Wired reflexes 2", None, None, "Betaware", None), ("Cybereyes 2", None, None, None, None),
            ("Smartlink (eye)", None, None, None, "Yes"), ("Low-light vision (eye)", None, None, None, "Yes"),
            ("Muscle toner", 3, None, None, None), ("Dermal plating", 2, None, None, None), ("Datajack", None, None, None, None),
            ("Ares Predator VI", None, None, None, None), ("Ares Alpha", None, None, None, None), ("Katana", None, None, None, None),
            ("Armor jacket", None, None, None, None), ("Helmet", None, None, None, None), ("Erika Elite", None, None, None, None),
            ("Fake SIN", 4, None, None, None), ("Fake license", 4, None, None, None), ("Fake license", 4, None, None, None), ("Medkit", 3, None, None, None),
            ("Trauma patch", None, 3, None, None), ("Bone lacing (aluminum)", None, None, None, None), ("Survival kit", None, None, None, None),
            ("Ingram Smartgun XI", None, None, None, None), ("Throwing knives", None, None, None, None), ("Monofilament whip", None, None, None, None),
            ("Gas mask", None, None, None, None), ("Subvocal mic", None, None, None, None), ("Trodes", None, None, None, None),
            ("Lined coat", None, None, None, None), ("Climbing gear", None, None, None, None), ("Grapple gun", None, None, None, None),
            ("Flashlight", None, None, None, None), ("Myomeric rope (10m)", None, None, None, None), ("Throwing stars", None, None, None, None),
            ("Tool kit", None, None, None, None), ("Lockpick set", None, None, None, None),
            ("Laser sight", None, None, None, None)]
    cat_of = {g_[0]: g_[21] for g_ in GEAR}
    nxt = {name: a for name, hr, a, b in AREA_ROWS}
    for (n, rt_, q, gr, cap) in gear:
        r = nxt[cat_of[n]]; nxt[cat_of[n]] += 1
        ws = AU if cat_of[n] in WARE_AREAS else WP if cat_of[n] in WEAPON_AREAS else ARM if cat_of[n] in ARMOR_AREAS else DRG if cat_of[n] in DRUG_AREAS else VEH if cat_of[n] in VEH_AREAS else {a: EXW[t] for t, a in EXTRA_TABS}.get(cat_of[n], G)
        ws[f"A{r}"] = n
        if rt_: ws[f"B{r}"] = rt_
        if q: ws[f"C{r}"] = q
        if gr: ws[f"D{r}"] = gr
        if cap: ws[f"E{r}"] = cap
        if n in ("Fake SIN", "Fake license"): ws[f"W{r}"] = "Joe Chummer"      # the licenses sit on the fake SIN (Core p.273)
        if n == "Laser sight": ws[f"W{r}"] = "Ares Predator VI"          # accessory fitted to its weapon
    G["C5"] = "Middle (15 LP)"; G["C6"] = 12

# Gear tabs: Gear - Summary first, then the other Gear - tabs alphabetically, kept where the Gear block sits in the tab order
_gi = [i_ for i_, ws_ in enumerate(wb._sheets) if ws_.title.startswith("Gear - ")]
_gs = sorted((wb._sheets[i_] for i_ in _gi), key=lambda ws_: (ws_.title != "Gear - Summary", ws_.title.lower()))
for i_, ws_ in zip(_gi, _gs):
    wb._sheets[i_] = ws_
wb.calculation.fullCalcOnLoad = True
wb.save(OUT)
print("saved", OUT, "gear items", len(GEAR), "spells", len(SPELLS))
