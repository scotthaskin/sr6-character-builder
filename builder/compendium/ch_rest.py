"""The remaining chapters: weapons, armor, electronics & software, drugs, magical gear, vehicles & drones, miscellaneous.
Entries are composed from our own data (stats, damage, attack ratings, vehicle stats, our rules notes) in our own words;
hand-written entries in a chapter's ENTRIES replace the composed one. COMPOSE returns (text, thin): thin = only the
basics were available, so the item is worth a hand-written entry later."""
import json, os, re
from types import SimpleNamespace as NS
from fmt import natural, stat, capacity_text, essence_text

_D = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "shared", "sr6data.json")))
TAB = {a["name"]: a["tab"] for a in _D["areas"]}
AREAS = [a["name"] for a in _D["areas"]]


def clean_note(text, drop=()):
    """our rules note without what the tables already show, or "" if what's left is a fragment"""
    t = text or ""
    for p in drop: t = re.sub(p, "", t)
    t = re.sub(r"\s*,\s*,+", ",", t).strip(" ,;.—-")
    words = re.findall(r"[A-Za-z][A-Za-z'’-]+", t)
    if len(words) < 3 or not any(len(w) >= 5 for w in words): return ""
    last = t.split()[-1] if t.split() else ""
    if last.isalpha() and last.islower() and len(last) <= 3 and not t.endswith((")", ".")): return ""          # cut off mid-word
    if sum(c.isdigit() for c in t) > len(t) / 3: return ""          # table residue
    if re.search(r"Dv ,|Attack Ratings|Mode \(|—/|\(belt\)|km\)|\(tank\)|[–—]\s*,|^\W", t) or t.count("—") > 1: return ""          # parser leftovers
    t = t[0].upper() + t[1:]
    return t if t.endswith((".", ")", "!")) else t + "."


def legal_word(g):
    return {"I": " It's illegal.", "L": " It needs a license."}.get(g["legal"], "")


# ---------------------------------------------------------------- weapons
MODES = r"\b(SS|SA|BF|FA)(/(SS|SA|BF|FA))*\b"


def w_modes(g):
    m = re.search(MODES, g["stats"])
    return m.group(0) if m else "—"


def w_ammo(g): return stat(g, r"Ammo ([\w()]+(?:\s?\([a-z]+\))?)")


def ar_words(ar):
    parts = (ar or "").split("/")
    if len(parts) != 5: return ""
    names = ["close", "near", "medium", "far", "extreme"]
    used = [f"{v} at {n}" for v, n in zip(parts, names) if v not in ("—", "-", "")]
    return ", ".join(used)


WEAPON_KIND = {"Blades": "A bladed close combat weapon", "Clubs": "A blunt close combat weapon", "Exotic Melee Weapons": "An unusual close combat weapon",
               "Unarmed Weapons": "A weapon that adds to unarmed attacks", "Shields": "A shield, used to block and bash", "Tasers": "A taser that fires electrified darts",
               "Hold-out Pistols": "A small, easily hidden hold-out pistol", "Light Pistols": "A light pistol", "Heavy Pistols": "A heavy pistol",
               "Machine Pistols": "A machine pistol", "Submachine Guns": "A submachine gun", "Rifles": "A rifle", "Sniper Rifles": "A sniper rifle",
               "Shotguns": "A shotgun", "Special Weapons": "A special-purpose weapon", "Machine Guns": "A machine gun", "Launchers": "A launcher",
               "Rockets & Missiles": "A rocket or missile", "Grenades & Explosives": "A grenade or explosive", "Bows & Crossbows": "A bow or crossbow",
               "Throwing Weapons": "A throwing weapon", "Heavy & Vehicle Weapons": "A heavy or vehicle-mounted weapon"}


def compose_weapon(g):
    a = g["area"]
    if a.startswith("Ammo"):
        note = clean_note(g["stats"])
        return (f"Ammunition ({a[6:]}). {note or 'Changes the damage or effect of the weapon that fires it.'}{legal_word(g)}", not note)
    if a == "Weapon Accessories":
        note = clean_note(g["stats"], drop=[r"Mount:? ?\w+"])
        return (f"A weapon accessory. {note or ''}{legal_word(g)}".strip(), not note)
    bits = [WEAPON_KIND.get(a, "A weapon")]
    if g["dv"] and "/" in g["dv"]:          # explosives: damage at ground zero / close / near
        z = [x for x in g["dv"].split("/")]
        bits.append(f" dealing {z[0]} at the centre of the blast" if z[0] not in ("—", "") else " with no direct damage")
    elif g["dv"] and g["dv"][0].isdigit(): bits.append(f" dealing {g['dv']} damage")
    elif g["dv"]: bits.append(f" whose damage depends on the {g['dv'].split()[-1].lower()} fired")
    s = "".join(bits) + "."
    arw = ar_words(g["ar"])
    if arw: s += f" Attack Rating {arw}."
    mo, am = w_modes(g), w_ammo(g)
    if mo != "—": s += f" Firing modes {mo}."
    if am != "—": s += f" Holds {am} rounds."
    note = clean_note(g["stats"], drop=[r"DV:?\s*[\dA-Za-z()+/—-]+", r"AR:?\s*[\d/—†*-]+", MODES, r"Ammo [\w()]+(\s?\([a-z]+\))?", r"Close Combat( \(\w+\))?:?",
                                        r"\bDv \w+ [^,]*", r"\b\d+/[\d/—†-]+", r"\b\d+[PS](\(\w+\))?\b", r"\bMode\b,?"])
    if note: s += " " + note
    return (s + legal_word(g), not note)


W_COLS = [("DV", lambda g: g["dv"] or "—"), ("Attack Ratings", lambda g: g["ar"] or "—"), ("Modes", w_modes), ("Ammo", w_ammo)]
M_COLS = [("DV", lambda g: g["dv"] or "—"), ("Attack Ratings", lambda g: g["ar"] or "—")]


def _areas(*names): return [(n, (lambda n: lambda g: g["area"] == n)(n)) for n in names]


MELEE = ["Blades", "Clubs", "Exotic Melee Weapons", "Unarmed Weapons", "Shields"]
FIREARMS = ["Tasers", "Hold-out Pistols", "Light Pistols", "Heavy Pistols", "Machine Pistols", "Submachine Guns", "Rifles", "Sniper Rifles", "Shotguns",
            "Special Weapons", "Machine Guns"]
HEAVY = ["Launchers", "Rockets & Missiles", "Grenades & Explosives", "Heavy & Vehicle Weapons", "Bows & Crossbows", "Throwing Weapons"]
AMMO = [a for a in AREAS if a.startswith("Ammo")]

melee = NS(TITLE="Melee Weapons", SORT=natural, ENTRIES={}, COMPOSE=compose_weapon, SECTIONS=_areas(*MELEE), DEFAULT_COLS=M_COLS,
           INTRO="""Close combat weapons use the Close Combat skill (Blades, Clubs or Unarmed) or Exotic Weapons. Their
<b>Damage Value</b> (DV) is the base damage, P for Physical or S for Stun, and the <b>Attack Rating</b> (AR) is compared with the
target's Defense Rating to decide who gets Edge. Melee weapons only have an Attack Rating at close range.""",
           SECTION_INTRO={"Shields": "Shields add to Defense Rating while carried and can be used to bash."})
firearms = NS(TITLE="Firearms", SORT=natural, ENTRIES={}, COMPOSE=compose_weapon, SECTIONS=_areas(*FIREARMS), DEFAULT_COLS=W_COLS,
              INTRO="""Firearms list an Attack Rating for each range band: close, near, medium, far and extreme (a dash means
the weapon can't reach). <b>Firing modes</b> are single shot (SS), semi-automatic (SA), burst fire (BF) and full auto (FA).
<b>Ammo</b> gives the number of rounds and how the weapon is loaded: (c) clip, (b) break action, (m) internal magazine,
(belt) belt-fed, (d) drum, (cy) cylinder, (ml) muzzle-loader.""", SECTION_INTRO={})
heavy = NS(TITLE="Heavy Weapons, Explosives & Missile Weapons", SORT=natural, ENTRIES={}, COMPOSE=compose_weapon, SECTIONS=_areas(*HEAVY),
           DEFAULT_COLS=W_COLS, INTRO="""Launchers, rockets and missiles, grenades and demolition charges, mounted and vehicle
weapons, and muscle-powered bows, crossbows and throwing weapons. Explosives deal damage by distance from the blast;
a bow's Rating is the minimum Strength to use it.""", SECTION_INTRO={})
ammo = NS(TITLE="Ammunition", SORT=natural, ENTRIES={}, COMPOSE=compose_weapon, SECTIONS=_areas(*AMMO), DEFAULT_COLS=[],
          INTRO="""Special ammunition changes a weapon's damage, Attack Rating or effect. It's bought in packs for each
weapon class; the class decides which guns can fire it.""", SECTION_INTRO={})
accessories = NS(TITLE="Weapon Accessories", SORT=natural, ENTRIES={}, COMPOSE=compose_weapon, SECTIONS=_areas("Weapon Accessories"),
                 DEFAULT_COLS=[("Mount", lambda g: stat(g, r"Mount:? ?(\w+)"))], SECTION_INTRO={},
                 INTRO="""Accessories fit onto a weapon's mounts: top (scopes, sights), barrel (silencers, compensators) and
underbarrel (grips, launchers). Each mount takes one accessory. Smart accessories need a smartlink connection.""")

# ---------------------------------------------------------------- armor
def compose_armor(g):
    dr = g["def"]
    s = "Body armor" if g["area"] == "Armor" else "An armor accessory"
    if dr: s += f" giving +{dr} Defense Rating"
    c = capacity_text(g)
    if c not in ("—", "0"): s += f", with Capacity {c} for armor modifications"
    s += "."
    note = clean_note(g["stats"], drop=[r"DR \+?\d+", r"Defense \+?\d+", r"Capacity \d+"])
    if note: s += " " + note
    return (s + legal_word(g), not note and not dr)


armor = NS(TITLE="Armor", SORT=natural, ENTRIES={}, COMPOSE=compose_armor, SECTIONS=_areas("Armor", "Armor Accessories"),
           DEFAULT_COLS=[("Defense Rating", lambda g: f"+{g['def']}" if g["def"] else "—"), ("Capacity", capacity_text)],
           INTRO="""Armor adds to the wearer's <b>Defense Rating</b>. Body armor doesn't stack: only the best piece worn
counts, plus helmets, shields and accessories, and items marked cumulative. Many pieces also change the wearer's
<b>Social</b> standing, for better (designer wear) or worse (obvious military armor). Capacity holds armor modifications.""",
           SECTION_INTRO={"Armor Accessories": "Helmets, shields and add-ons worn with body armor; these do stack with it."})

# ---------------------------------------------------------------- electronics, software, ID, tools
def compose_generic(kind):
    def f(g):
        note = clean_note(g["stats"])
        r = f" It comes in Ratings {g['rmin']}–{g['rmax']}." if g["rmax"] else ""
        return (f"{note or kind}{r}{legal_word(g)}", not note)
    return f


electronics = NS(TITLE="Electronics, Software & Identity", SORT=natural, ENTRIES={},
                 COMPOSE=lambda g: compose_generic({"Electronics": "An electronic device.", "Software": "A program.", "ID": "An identity document.",
                                                    "Tools": "A tool set."}.get(g["area"], "Equipment."))(g),
                 SECTIONS=_areas("Electronics", "Software", "ID", "Tools"),
                 DEFAULT_COLS=[("Rating", lambda g: f"{g['rmin']}–{g['rmax']}" if g["rmax"] else "—")],
                 INTRO="""Sensors, communications, security and Matrix gear; the programs and skillsofts that run on them; fake
and real identities; and the tool kits, shops and facilities used with technical skills. A <b>Rating</b> sets quality
and usually adds dice or Device Rating.""",
                 SECTION_INTRO={"ID": "A SIN and the licences that ride on it. A fake SIN's Rating is how well it stands up to checks.",
                                "Tools": "A kit is portable, a shop fills a van or room, a facility is a whole workshop."})

# ---------------------------------------------------------------- drugs
def compose_drug(g):
    note = clean_note(g["stats"])
    return (f"{note or 'A drug, toxin or compound.'}{legal_word(g)}", not note)


drugs = NS(TITLE="Drugs, Toxins & Compounds", SORT=natural, ENTRIES={}, COMPOSE=compose_drug, SECTIONS=_areas("Drugs"), DEFAULT_COLS=[],
           INTRO="""Combat drugs, medicines, street highs, BTL chips, toxins and chemical compounds. Each has a vector (how it gets
in: contact, ingestion, inhalation or injection), a speed, a duration, its effects, and often an addiction rating and a
crash afterwards.""", SECTION_INTRO={})

# ---------------------------------------------------------------- magical
def compose_magic(g):
    st = g["stats"]
    m = re.match(r"Preparation: ([^,]+), ([^,]+(?:\([^)]*\))?), Drain (\S+)", st)
    if m:
        return (f"An alchemical preparation of <i>{m.group(1)}</i> with a {m.group(2).lower()} trigger (Drain {m.group(3)}).", False)
    note = clean_note(st)
    return (f"{note or 'Magical equipment.'}{legal_word(g)}", not note)


magical = NS(TITLE="Magical Gear", SORT=natural, ENTRIES={}, COMPOSE=compose_magic, SECTIONS=_areas("Magical"),
             DEFAULT_COLS=[("Rating", lambda g: f"{g['rmin']}–{g['rmax']}" if g["rmax"] else "—")],
             INTRO="""Foci, reagents, lodge materials, magical formulae and ready-made alchemical preparations. A focus has a
Force and must be bonded with Karma before use. A preparation holds a spell until its trigger (contact, command or
time) releases it.""", SECTION_INTRO={})

# ---------------------------------------------------------------- vehicles and drones
VSTATS = [("Handling", r"Hand (\S+?),"), ("Accel", r"Accel (\d+)"), ("Speed Int.", r"Spd Int (\d+)"), ("Top Speed", r"Top Spd (\d+)"),
          ("Body", r"Body (\d+)"), ("Armor", r"Armor (\d+)"), ("Pilot", r"Pilot (\d+)"), ("Sensor", r"Sensor (\d+)"), ("Seats", r"Seats (\d+)")]


def compose_vehicle(g):
    if g["area"] == "Vehicle & Drone Mods":
        note = clean_note(g["stats"])
        return (f"{note or 'A vehicle or drone modification.'}{legal_word(g)}", not note)
    v = {h: stat(g, p) for h, p in VSTATS}
    kind = {"Bikes": "motorbike", "Cars": "car", "Trucks & Vans": "truck or van", "Military & Security Vehicles": "military or security vehicle",
            "Boats & Submarines": "boat or submarine", "Fixed-wing Aircraft": "fixed-wing aircraft", "Rotorcraft & VTOL": "rotorcraft or VTOL",
            "Airships (LTAV)": "airship", "Gravdrive & Spacecraft": "gravdrive craft or spacecraft", "Microdrones": "microdrone",
            "Minidrones": "minidrone", "Small Drones": "small drone", "Medium Drones": "medium drone", "Large Drones": "large drone"}.get(g["area"], "vehicle")
    s = (f"{'An' if kind[0] in 'aeiou' else 'A'} {kind} with Body {v['Body']} and Armor {v['Armor']}, handling {v['Handling']}, "
         f"acceleration {v['Accel']} and a top speed of {v['Top Speed']}; Pilot {v['Pilot']}, Sensor {v['Sensor']}")
    if v["Seats"] != "—": s += f", seats {v['Seats']}"
    s += "."
    note = clean_note(re.sub(r"(Hand|Accel|Spd Int|Top Spd|Body|Armor|Pilot|Sensor|Seats) [\d/]+,?", "", g["stats"]))
    if note: s += " " + note
    return (s + legal_word(g), True)


VEH_AREAS = [a for a in AREAS if TAB[a] == "Vehicles" and a != "Vehicle & Drone Mods"]
vehicles = NS(TITLE="Vehicles & Drones", SORT=natural, ENTRIES={}, COMPOSE=compose_vehicle, SECTIONS=_areas(*VEH_AREAS),
              DEFAULT_COLS=[(h, (lambda p: lambda g: stat(g, p))(p)) for h, p in VSTATS],
              INTRO="""Vehicle stats: <b>Handling</b> (on-road / off-road threshold), <b>Acceleration</b> and <b>Speed
Interval</b> (how quickly speed changes), <b>Top Speed</b>, <b>Body</b> and <b>Armor</b> (toughness), <b>Pilot</b> (the autopilot
or drone brain), <b>Sensor</b>, and seats. Drones are run by their Pilot and autosofts, or by a rigger through a control
rig.""", SECTION_INTRO={})
vmods = NS(TITLE="Vehicle & Drone Modifications", SORT=natural, ENTRIES={}, COMPOSE=compose_vehicle, SECTIONS=_areas("Vehicle & Drone Mods"),
           DEFAULT_COLS=[("Slots", lambda g: stat(g, r"(\w+ [\d.]+ slots?(?: per Rating)?)", r"Mod Slots (\d+)"))],
           INTRO="""Double Clutch modifications. Each uses slots of one category (Powertrain, Protection, Weapons, Body,
Electronic, Cosmetic, Chassis) up to the vehicle's limits; weapon mounts also use hardpoints. Some are limited by the
vehicle's Body or to drones.""", SECTION_INTRO={})

# ---------------------------------------------------------------- miscellaneous
misc = NS(TITLE="Miscellaneous Gear", SORT=natural, ENTRIES={}, COMPOSE=compose_generic("General equipment."), SECTIONS=_areas("Misc"),
          DEFAULT_COLS=[("Rating", lambda g: f"{g['rmin']}–{g['rmax']}" if g["rmax"] else "—")],
          INTRO="""Everything else: survival and climbing gear, medical supplies, clothing, tools of the trade, and the
bundled gear packs from the Missions-era supplements.""", SECTION_INTRO={})

CHAPTERS = [melee, firearms, heavy, ammo, accessories, armor, electronics, drugs, magical, vehicles, vmods, misc]
