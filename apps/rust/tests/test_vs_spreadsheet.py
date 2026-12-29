"""Differential test: random characters are written into the real spreadsheet (build.py), LibreOffice calculates every
formula, and the results are compared with the Rust rules engine (sr6compute: rules::compute for every character).
Needs openpyxl (builder/venv) and LibreOffice (soffice) on the PATH.
Run from apps/rust:  ../../builder/venv/bin/python tests/test_vs_spreadsheet.py [cases=20] [seed=1] [sr6compute=target/host/quick/sr6compute]
The Rust app is the reference implementation (the Python and C++ apps are no longer developed, Nov 2026); this file
started as the original Python app's test and still uses that app's rules module (tests/pyrules.py) for the data and
small helpers (gear lookups, the example character) to generate and write characters, never for the results.
Differences in wording that the app changed on purpose are compared as pass/fail only."""
import sys, os, random, subprocess, json, shutil, copy, tempfile
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))                 # apps/rust
BUILDER = os.path.join(os.path.dirname(os.path.dirname(HERE)), "builder")          # spreadsheet generator
EXE = os.path.abspath(sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "target", "host", "quick", "sr6compute"))
S = tempfile.mkdtemp(prefix="sr6fuzz")
if not os.environ.get("SR6_KEEP"):          # the workbooks take hundreds of MB: removed at the end (SR6_KEEP=1 keeps them)
    import atexit; atexit.register(shutil.rmtree, S, True)
sys.path.insert(0, os.path.join(HERE, "tests")); sys.path.insert(0, BUILDER)
import pyrules as rules                                                             # data helpers only
import openpyxl

N_CASES = int(sys.argv[1]) if len(sys.argv) > 1 else 20
SEED = int(sys.argv[2]) if len(sys.argv) > 2 else 1
# layout constants from build.py
g = {"__file__": BUILDER + "/build.py", "__name__": "b"}
sys.argv = [BUILDER + "/build.py", S + "/blank.xlsx"]
os.chdir(BUILDER)
exec(compile(open(BUILDER + "/build.py").read(), "build.py", "exec"), g)
ATT_ROWS, SK_FIRST, KF, PF, NF, CF_, MAF, TH_R, IN_R, MS_R = (g[k] for k in "ATT_ROWS SK_FIRST KF PF NF CF_ MAF TH_R IN_R MS_R".split())
GM0, GM_ROW, GM_KEYS, GM_Q, SIN_Q, GM_ORIGIN_ROW = g["GM0"], g["GM_ROW"], g["GM_KEYS"], g["GROUP_MEMBERSHIP"], g["SIN_QUALITIES"], g["GM_ORIGIN_ROW"]
CAR = g["CAREER"]
LIMB_SIDED = g["LIMB_SIDED"]
KN_ROW, FOCI = g["KN_ROW"], g["FOCI"]
MENTOR_NAMES = [m[0] for m in g["MENTORS"]]
SHEET_OF = {}
for nm, rows in [("Gear - Armor", g["AREA_ROWS_AR"]), ("Gear - Weapons", g["AREA_ROWS_W"]), ("Gear - Drugs", g["AREA_ROWS_D"]),
                 ("Gear - Vehicles", g["AREA_ROWS_V"]), ("Gear - Ware", g["AREA_ROWS_A"])] + [(t, v[0]) for t, v in g["EXTRA"].items()]:
    for (area, hr, a, b) in rows:
        SHEET_OF[area] = (nm, a, b)

WARE = ("Cyberware", "Bioware", "Cyberlimb", "Implant Weapon")
def _cap(g): return "" if g.get("cap") is None else str(g["cap"])
ARMOR_CATS = ("Armor", "Armor Accessory")
def is_armor_mod(g): return g["cat"] == "Armor Accessory" and _cap(g).startswith("[")          # armor mods in armor's Capacity (Core p.266)
def is_sensor_mod(g): return g["cat"] == "Misc" and _cap(g).startswith("[")          # vision / audio mods (Core p.274-276)
def is_cap_item(g): return (g["cat"] in WARE and (_cap(g).startswith("[") or _cap(g) == "+Rating")) or is_armor_mod(g) or is_sensor_mod(g)
def is_cap_host(g): return (g["cat"] in WARE or g["cat"] in ARMOR_CATS or g["cat"] == "Misc") and _cap(g).isdigit()
COMM_MODS = ("Armorlink", "Securelink", "Stealthlink", "Agent Box", "Decoy Pod", "Persona Booster")
def fam(g): return "armor" if g["cat"] in ARMOR_CATS else "misc" if g["cat"] == "Misc" else "ware"
IMPLANT_NAMES = ("Commlink implant", "Cyberdeck implant", "RCC headware", "Built-in medkit")
def implant_for(n):          # the implant a device can sit in (user's request, Dec 2026), or None
    g = rules.GEAR[n]
    if g["cat"] == "Commlink": return "Commlink implant"
    if g["cat"] == "Cyberdeck" and (n == "Core" or "Device Rating " in (g.get("stats") or "")): return "Cyberdeck implant"
    if n.startswith("RCC: "): return "RCC headware"
    if n == "Medkit": return "Built-in medkit"
    return None

rnd = random.Random(SEED)
D = rules.DATA
POSQ = [q["name"] for q in D["qualities"] if q["type"] == "Positive"]
NEGQ = [q["name"] for q in D["qualities"] if q["type"] == "Negative"]
GEARN = [x["name"] for x in D["gear"]]
SPECIAL_POS = ["Exceptional (Attribute)", "Aptitude (Skill)", "Built Tough", "Will to Live"]
SPECIAL_NEG = ["Impaired (Attribute)", "Incompetent (Skill)", "Glass Jaw", "In Debt", "Defective Attribute"]
SPECIAL_GEAR = ["Skill hardwires", "Reflex recorder (Skill)", "Auto-injector", "Expanded reservoir (auto-injector)", "Adapsin Therapy",
                "Wired reflexes 1", "Synaptic booster", "Muscle replacement", "Muscle toner", "Armor jacket", "Lined coat", "Helmet", "Riot shield",
                "Securetech AAS", "Dermal plating", "Orthoskin", "Cybereyes 3", "Cat's eyes", "Bow", "Reaction enhancers", "Cerebral booster",
                "Fake SIN", "Fake license", "Fake license", "Silencer/suppressor", "Laser sight", "Bipod", "Ares Predator VI", "Katana",
                "Imaging scope", "Gas-vent system", "Smartgun system, external", "Periscope", "Tripod", "Silencer/suppressor", "Laser sight",
                "Rigger interface", "Racing Tires", "Oil Slick Sprayer", "RAM Plating",
                "Cyberlimb: Arm (obvious)", "Cyberlimb: Leg (synthetic)", "Cyberlimb: Hand (obvious)", "Custom fitted cyberlimb",
                "Custom fitted cyberlimb", "Cyberlimb: Hand (synthetic)", "Cybereyes 2", "Cyberears 1",
                "Flare compensation", "Low-light vision (eye)", "Damper", "Cyberlimb armor", "Cyberlimb gyromount", "Bulk modification",
                "Cyberlimb holster", "Microscopic lenses", "Audio Enhancement (4-6)", "Cyberlimb attribute increase (Strength)", "Cyberlimb attribute increase (Agility)",
                "Erika Elite", "Transys Avalon", "Armorlink", "Securelink", "Stealthlink", "Agent Box", "Decoy Pod", "Persona Booster",
                "Agent", "Agent", "Erika MCD-6", "Core", "Fairlight Excalibur",
                "Autosoft", "Autosoft", "Cyberprogram, basic", "Cyberprogram: Autosoft Host", "Cyberprogram: Bomb Kit", "Internal Program Slot",
                "RCC: Scratch-built junk", "Skilljack", "Activesoft", "Knowsoft", "Linguasoft",
                "Commlink implant", "Cyberdeck implant", "RCC headware", "Built-in medkit", "Commlink implant", "Medkit", "Hermes Ikon", "Meta Link",
                "Glasses (capacity 4)", "Earbuds (capacity 3)", "Micro-camera", "Vision mod: Smartlink", "Vision mod: Vision enhancement",
                "Vision mod: Low-light vision", "Audio mod: Spatial recognizer", "Armor jacket", "Helmet", "Armor mod: Chemical seal", "Mystic Weave", "Holster", "Thermal Dissipation", "ToughWeave", "MEMS Medkit Pouch",
                "Lower body replacement", "Cyberlimb: Torso (synthetic)", "Cyberlimb: Skull (obvious)", "Cyberlimb: Torso (obvious)", "Cyberlimb: Foot (obvious)", "Cyberlimb: Lower leg (synthetic)", "Cybereyes 3", "Cyberears 2",
                "Short Barrel", "Ergonomic Optimization", "Smartgun system, internal", "Smartlink (eye)", "Vision mod: Smartlink", "Laser sight",
                "Standard weapon mount", "Heavy weapon mount", "Large Turreted Weapon Mount", "Small Weapon Mount", "Semi-trailers",
                "Rotor (propulsion)", "Winged (propulsion)", "Vector Thrust (LAV) (propulsion)", "RAM Plating", "Countermeasures (ECM)",
                "MDS (Missile Defense System)", "Manual operation (weapon mount)", "Electromagnetic Shielding", "Dodge Scoot", "MCT Gnat",
                "Small hardpoint", "Standard hardpoint", "Large hardpoint", "Huge hardpoint", "Aztechnology Crawler", "Standard weapon mount",
                "GMC Bulldog", "Ares Roadmaster", "Increased Structural Integrity", "Improved Handling", "Multi-Terrain Suspension (Static)",
                "Standard Armor", "Milspec Plate", "Improved Acceleration", "Top Speed Increase", "Improved Pilot", "Enhanced Sensors",
                "Racing Suspension", "Improved Stability", "Tuned Suspension", "Ram Plate", "Drone Rack (Small)", "Mechanical Arm (Large)",
                "Network Sharing Enhancement", "Expanded Ammo Bins", "Pop-Out Concealment (Large)",
                "Racing Tires", "Smart Tires", "Shredders", "Realistic Features", "Rigger Cocoon (CF Mod)", "Valkyrie Module (CF Mod)",
                "Removed Manual Controls", "Cargo Space (CF Mod)", "Chameleon Coating", "Increased Seating (CF Mod)", "Smoke Projector",
                "Smuggling Compartment (CF Mod)", "Portable Facility (CF Mod)", "Ford Americar", "Rigger Cocoon (CF Mod)",
                "Pilot-by-Wire", "Ceramic Plate", "Medevac Modifications", "Easy Assembly/Disassembly", "Powered Breakdown",
                "Life Safety System (Level 1)", "Hydrocarbon Fuel Converter", "Passenger Protection Systems", "Sidecar", "Large trailer",
                "Anti-Theft System (Rating 3)", "Nanomaintenance Repair System", "Improved Economy/Capacity", "Extra Entry/Exit Points",
                "Alpha Factor", "Genetic Optimization (attribute)", "Genetic Optimization (attribute)", "Genetic Optimization (attribute)",
                "Genetic Optimization (skill)", "Genetic Optimization (skill)", "Genetic Optimization (skill)",
                "Suprathyroid gland", "Enhanced articulation", "Move-by-wire system 1", "Move-by-wire system 2", "NeoElastian",
                "Aggression pack", "Catlike reflexes"]
VEHICLES = [x["name"] for x in D["gear"] if x["cat"] in ("Vehicle", "Drone")]

def pick(lst): return rnd.choice(lst)
MS_LIMITS = ["Initiation grade", "Submersion grade", "Transhumanism grade", "Magic / Resonance rating", "Karma carried into play"]
METAMAGIC_NAMES = [m["name"] for m in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "shared", "sr6data.json")))["metamagics"]]

def rand_char():
    ch = rules.new_character()
    ch["method"] = pick(rules.METHODS)
    ch["metatype"] = pick(list(rules.METATYPE))
    ch["collective"] = pick([c["name"] for c in D["collectives"]]) if rnd.random() < 0.3 else ""          # SURGE collective (Companion p.117)
    ch["magic_type"] = pick(rules.MAGIC_TYPES + [""] if rnd.random() < 0.1 else rules.MAGIC_TYPES)
    if ch["method"] == "Priority":
        L = list("ABCDE"); rnd.shuffle(L)
        if rnd.random() < 0.15: L[0] = L[1]
    else:
        L = [pick("ABCDE") for _ in range(5)]
    for (k, _), l in zip(rules.PRIO_CATS, L):
        ch["priorities"][k] = l if rnd.random() > 0.03 else ""
    for k in ch["pointbuy"]:
        ch["pointbuy"][k] = rnd.randint(0, 14)
    for a in rules.ALL_ATTRS:
        x = ch["attributes"][a]
        x["adj"] = rnd.choice([0, 0, 0, 1, 2])
        x["pts"] = rnd.randint(0, 4) if a in rules.ATTRS else 0
        x["karma"] = rnd.choice([0, 0, 0, 1, 2])
        x["other"] = rnd.choice([0, 0, 0, 1]) if a in rules.ATTRS else 0
        x["maxmod"] = rnd.choice([0, 0, 0, 1, -1]) if a not in rules.ATTRS else 0
    for s in rnd.sample(rules.SKILLS, rnd.randint(0, 8)):
        x = ch["skills"][s["name"]]
        x["pts"] = rnd.randint(0, 7); x["karma"] = rnd.choice([0, 0, 1, 2])
        if rnd.random() < 0.3:
            x["spec"] = pick(s["specs"]); x["spec_paid"] = pick(["Points", "Karma", ""])
    ch["knowledge"] = [{"name": f"K{i}", "type": pick(rules.KNOWLEDGE_TYPES + [""]), "notes": ""} for i in range(rnd.randint(0, 8))]
    def q(names, special):
        out = []
        for _ in range(rnd.randint(0, 5)):
            n = pick(special) if rnd.random() < 0.4 else pick(names)
            det = ""
            if "Attribute" in n: det = pick(rules.ATTRS + ["Data Processing", "Firewall", "Edge"])
            if "Skill" in n: det = pick([s["name"] for s in rules.SKILLS])
            lvl = pick(["", "", 1, 2, 3, 5])
            ov = pick(["", "", "", 7])
            out.append({"name": n, "detail": det, "level": lvl, "override": ov})
        return out
    ch["positive"] = q(POSQ, SPECIAL_POS)
    ch["negative"] = q(NEGQ, SPECIAL_NEG)
    if rnd.random() < 0.1: ch["positive"].append({"name": pick(NEGQ), "detail": "", "level": "", "override": ""})
    ch["contacts"] = [{"name": pick([f"C{i}"] * 6 + [""]), "role": pick(["x"] * 6 + [""]), "connection": pick([rnd.randint(1, 6)] * 6 + [0]),
                       "loyalty": pick([rnd.randint(1, 6)] * 6 + [0])} for i in range(rnd.randint(0, 5))]
    ch["martial_arts"] = [{"style": pick(list(rules.MARTIAL)), "extra": rnd.randint(0, 2), "names": ""} for _ in range(rnd.randint(0, 2))]
    ch["transhuman"] = pick([0, 0, 0, 1, 2]); ch["initiation"] = pick([0, 0, 0, 1, 2]); ch["init_pp"] = pick([0, 0, 1, 2, 3])          # 3: sometimes more than the grade
    ch["missions"] = rnd.random() < 0.3
    ch["missions_skip"] = [t for t in MS_LIMITS if rnd.random() < 0.3]          # limits left out
    ch["karma_to_nuyen"] = pick([0, 0, 1, 3, 10]); ch["other_karma"] = pick([0, 0, 2])
    mg = ch["magic"]
    mg["tradition"] = pick(rules.TRADITIONS + [""]); mg["mystic_pp"] = pick([0, 1, 2, 3])
    mg["pb_pp"] = pick([0, 1, 2, 4]); mg["pb_picks"] = pick([0, 1, 3])
    mg["spells"] = rnd.sample(list(rules.SPELL), rnd.randint(0, 9))
    mg["powers"] = [{"name": n, "detail": pick(rules.ATTRS + ["", "Firearms"]), "level": pick(["", 1, 2, 3])} for n in rnd.sample(list(rules.POWER), rnd.randint(0, 5))]
    if mg["powers"] and rnd.random() < 0.3: mg["powers"].append(dict(pick(mg["powers"])))          # the same power twice (flagged if single-level)
    mg["metamagics"] = [{"name": pick(METAMAGIC_NAMES)} for _ in range(rnd.choice([0, 0, 1, 2, 3]))]          # random: some not allowed / twice / too many
    mg["forms"] = rnd.sample(list(rules.FORM), rnd.randint(0, 6))
    # mentor spirits, alchemical formulas, knowledge prices (user's request, Dec 2026)
    mg["mentor"] = pick(MENTOR_NAMES + ["", "", "", "Nope"]); mg["mentor_side"] = pick(["", "Magician", "Adept"])
    mg["formulas"] = rnd.sample(list(rules.SPELL), rnd.choice([0, 0, 1, 2]))
    ch["kn_nuyen_picks"] = pick(["", "", 0, 1, 3])
    count = {}
    gear = []
    for _ in range(rnd.randint(0, 18)):
        n = pick(SPECIAL_GEAR) if rnd.random() < 0.4 else pick(VEHICLES) if rnd.random() < 0.08 else pick(GEARN)
        gi = rules.GEAR[n]
        area = gi["area"]
        sh, a, b = SHEET_OF[area]
        if count.get(area, 0) >= b - a + 1: continue
        count[area] = count.get(area, 0) + 1
        rmax = gi["rmax"]
        rating = (rnd.randint(int(gi["rmin"]), int(rmax)) if rmax and rnd.random() < 0.85 else pick(["", 0, 3, 20])) if rmax else pick(["", "", "", 2])
        cont = ""
        if n in ("Skill hardwires", "Reflex recorder (Skill)"): cont = pick([s["name"] for s in rules.SKILLS] + [""])
        if n in rules.INJ_DOSES: cont = pick(rules.DRUG_NAMES + ["", "Firearms"])
        if n in ("Fake SIN", "Fake license"): cont = pick(["Joe", "Jane", "joe", ""])
        if n == rules.GO_ATTR: cont = pick(rules.ATTRS * 2 + ["", "Firearms", "Edge"])
        if n == rules.GO_SKILL: cont = pick([x["name"] for x in rules.SKILLS] + ["Firearms", "Close Combat", "", "Charisma"])
        if n in COMM_MODS:          # commlink upgrades / hacks (Hack & Slash p.43-44): on a commlink
            cs = [x["name"] for x in gear if rules.GEAR[x["name"]]["cat"] == "Commlink"]
            cont = pick(cs * 3 + ["", "Nope"])
        elif n == "Agent":          # an agent (Hack & Slash p.60): on a cyberdeck / Core or a commlink (with an Agent Box), or just owned
            hs = [x["name"] for x in gear if rules.GEAR[x["name"]]["cat"] in ("Cyberdeck", "Commlink")]
            cont = pick(hs * 3 + ["", "", "Nope"])
        elif n in ("Autosoft", "Cyberprogram, basic", "Cyberprogram, hacking") or n.startswith("Cyberprogram: "):
            # programs: in a cyberdeck / Core, an RCC, a vehicle or drone (program slots), or just owned
            hs = [x["name"] for x in gear if rules.GEAR[x["name"]]["cat"] in ("Cyberdeck", "Vehicle", "Drone") or x["name"].startswith("RCC: ")]
            cont = pick(hs * 3 + ["", "", "Nope"])
        elif n in ("Activesoft", "Knowsoft", "Linguasoft"):          # skillsofts: on a skilljack, or stored
            cont = pick(["Skilljack", "Skilljack", "skilljack", "", "Nope"])
        elif implant_for(n):          # a device: in its implant, a wrong one, or just carried
            hs = [x["name"] for x in gear if x["name"] in IMPLANT_NAMES]
            cont = pick(hs * 3 + [h.lower() for h in hs] + ["", "", "", "Nope", "Datajack"])
        elif rules.acc_kind(n):
            wns = [x["name"] for x in gear if rules._hosts_ok(rules.acc_kind(n), x)]
            cont = pick(wns * 3 + [w.lower() for w in wns] + ["", "Nope", "Ares Predator VI"])
        elif n in LIMB_SIDED:          # an arm / leg: Left or Right (sometimes missing or wrong)
            cont = pick(["Left", "Right", "Left", "Right", "left", "", "Up"])
        elif is_cap_item(gi):          # ware with a [Capacity] cost: in a cyberlimb / cybereyes ... (or on its own)
            hs = [x["name"] for x in gear if is_cap_host(rules.GEAR[x["name"]]) and fam(rules.GEAR[x["name"]]) == fam(gi)]
            cont = pick(hs * 3 + ["", "", "", "Nope", "Katana"])
        gear.append({"name": n, "rating": rating, "qty": pick(["", "", 1, 2, 3]),
                     "grade": pick([""] * 3 + [x["name"] for x in D["grades"]]) if (gi["cat"] in rules.WARE_CATS or rnd.random() < 0.05) else "",
                     "capacity": rnd.random() < 0.15, "contents": cont, "in_play": rnd.random() < 0.1})
        if rnd.random() < 0.3: gear[-1]["worn"] = False          # armor / clothing owned but not worn (only worn armor counts)
    for _ in range(rnd.choice([0, 0, 1, 2, 3])):          # foci, bonded or not (Core p.154)
        if count.get("Magical", 0) < SHEET_OF["Magical"][2] - SHEET_OF["Magical"][1] + 1:
            count["Magical"] = count.get("Magical", 0) + 1
            gear.append({"name": pick(FOCI), "rating": pick([1, 2, 3, 4, 6, 8]), "qty": pick(["", "", 1, 2]), "grade": "", "capacity": False, "contents": "", "in_play": rnd.random() < 0.1})
    for x in gear:
        if x["name"] in FOCI and rnd.random() < 0.7: x["bonded"] = True
    # hosts sharing a name get the same quantity: the sheet prices a fitted item by the first host with that name, the app by the
    # nearest one above it (mods on a stack are bought once per item), a known difference (see compare())
    first_qty = {}
    for x in gear:
        if is_cap_host(rules.GEAR[x["name"]]) or rules.GEAR[x["name"]]["cat"] in ("Melee", "Ranged", "Vehicle", "Drone", "Commlink", "Armor"):
            x["qty"] = first_qty.setdefault(x["name"].lower(), x["qty"])
    ch["gear"] = gear
    ch["lifestyle"] = pick([l["name"] for l in D["lifestyles"]] + [""]); ch["months"] = pick([0, 1, 3, 12])
    cr = ch["career"]
    cr["finished"] = rnd.random() < 0.5
    ch["prime"] = rnd.random() < 0.3                                      # prime runner (Core p.63)
    ch["prime_karma"] = pick(["", "", 80, 150])
    # game master's optional rules (gm_rules.py): each on 30% of the time, every one on 10%; their qualities and Loyalty 0 contacts
    # added now and then so the rules get exercised
    ch["gm_rules"] = {k: True for k in GM_KEYS if rnd.random() < 0.3}
    ch["gm_all"] = rnd.random() < 0.1
    ch["gm_all_book"] = rnd.random() < 0.1; ch["gm_all_house"] = rnd.random() < 0.1          # a block's all-on cell
    for q_ in ("Mentor Spirit", "Polyglot", "Scholastic Mage"):
        if rnd.random() < 0.25 and len(ch["positive"]) < 6 and q_ not in [x["name"] for x in ch["positive"]]: ch["positive"].append({"name": q_, "detail": "", "level": "", "override": ""})
    if rnd.random() < 0.3 and len(ch["positive"]) < 6: ch["positive"].append({"name": GM_Q, "detail": "", "level": pick(["", 1, 2, 3]), "override": ""})
    if rnd.random() < 0.3 and len(ch["negative"]) < 6: ch["negative"].append({"name": pick(SIN_Q), "detail": "", "level": "", "override": ""})
    if rnd.random() < 0.3:
        ch["contacts"] += [{"name": f"L{i}", "role": "x", "connection": 1, "loyalty": 0} for i in range(rnd.randint(1, max(1, 8 - len(ch["contacts"]))))][:8 - len(ch["contacts"])]
    ch["shield_max"] = pick(["", "", "", 1, 2, 4])                       # shields counting toward DR (game master's ruling; blank = 3)
    for _ in range(rnd.randint(0, 6)):
        t = pick(rules.ADV_TYPES + ["", "Burn Edge", "Burn Edge"])          # burning Edge (Core p.48), new in Dec 2026
        what = {"Attribute": pick(rules.ALL_ATTRS + ["Foo", "Edge", "Edge"]), "Burn Edge": pick(["Edge", ""]), "Active skill": pick([s["name"] for s in rules.SKILLS]),
                "Positive quality": pick(POSQ + ["Nope"]), "Remove negative quality": pick(NEGQ), "Language (Polyglot)": pick(["Japanese", "Or'zet"])}.get(t, "")
        cr["karma_log"].append({"date": "", "reason": "run", "earned": pick(["", 5, 10]), "type": t, "what": what,
                                "from": pick(["", "", "", 2]), "to": pick(["", 2, 3, 4, 5, 7]), "override": pick(["", "", "", 4])})
    cr["nuyen_log"] = [{"date": "", "desc": "x", "income": pick(["", 1000, 5000]), "expense": pick(["", 300])} for _ in range(rnd.randint(0, 4))]
    return ch

def blank(v): return None if v in ("", None) else v

def write(ch, path):
    wb = openpyxl.load_workbook(S + "/blank.xlsx")
    B, M = wb["Build"], wb["Magic"]
    B["B5"], B["B6"], B["B7"], B["B8"], B["B9"], B["B10"] = ch["name"], ch["player"], ch["concept"], blank(ch["metatype"]), blank(ch["magic_type"]), ch["method"]
    B["K8"] = blank(ch.get("collective", ""))
    B["R4"] = "Yes" if ch.get("prime") else "No"
    B["R5"] = blank(ch.get("prime_karma", ""))
    for (k, _), r in zip(rules.PRIO_CATS, (13, 14, 15, 16, 17)):
        B[f"B{r}"] = blank(ch["priorities"][k])
        if k in ch["pointbuy"]: B[f"E{r}"] = ch["pointbuy"][k]
    for a in rules.ALL_ATTRS:
        r, x = ATT_ROWS[a], ch["attributes"][a]
        B[f"F{r}"] = x["adj"]; B[f"H{r}"] = x["karma"]
        if a in rules.ATTRS: B[f"G{r}"] = x["pts"]; B[f"K{r}"] = x["other"]
        else: B[f"D{r}"] = x["maxmod"]
    for i, s in enumerate(rules.SKILLS):
        r, x = SK_FIRST + i, ch["skills"][s["name"]]
        B[f"D{r}"] = x["pts"]; B[f"E{r}"] = x["karma"]; B[f"G{r}"] = blank(x["spec"]); B[f"H{r}"] = blank(x["spec_paid"])
    for i, k in enumerate(ch["knowledge"]):
        B[f"A{KF+i}"] = k["name"]; B[f"B{KF+i}"] = blank(k["type"])
    for base, lst in ((PF, ch["positive"]), (NF, ch["negative"])):
        assert len(lst) <= 6
        for i, q in enumerate(lst):
            B[f"A{base+i}"] = q["name"]; B[f"B{base+i}"] = blank(q["detail"]); B[f"C{base+i}"] = blank(q["level"]); B[f"F{base+i}"] = blank(q["override"])
    for i, c in enumerate(ch["contacts"]):
        B[f"A{CF_+i}"] = c["name"]; B[f"B{CF_+i}"] = c["role"]; B[f"C{CF_+i}"] = c["connection"]; B[f"D{CF_+i}"] = c["loyalty"]
    for i, m in enumerate(ch["martial_arts"]):
        B[f"A{MAF+i}"] = m["style"]; B[f"D{MAF+i}"] = m["extra"]
    B[f"A{TH_R}"] = ch["transhuman"]; B[f"A{IN_R}"] = ch["initiation"]; B[f"E{IN_R}"] = ch["init_pp"] or None; [M.__setitem__(f"A{79+i}", m["name"]) for i, m in enumerate(ch["magic"].get("metamagics", []))]; B[f"B{MS_R}"] = "Yes" if ch["missions"] else "No"; [B.__setitem__(f"E{MS_R+2+i}", "No") for i, t in enumerate(MS_LIMITS) if t in ch.get("missions_skip", [])]
    B["Q11"] = ch["karma_to_nuyen"]; B["Q12"] = ch["other_karma"]
    mg = ch["magic"]
    M["B7"] = blank(mg["tradition"]); M["B11"] = mg["mystic_pp"]; M["H4"] = mg["pb_pp"]; M["H5"] = mg["pb_picks"]
    for i, s in enumerate(mg["spells"]): M[f"A{21+i}"] = s
    for i, s in enumerate(mg.get("formulas", [])): M[f"A{21+len(mg['spells'])+i}"] = s; M[f"I{21+len(mg['spells'])+i}"] = "Alchemical formula"
    M["B10"] = blank(mg.get("mentor", "")); M["B12"] = blank(mg.get("mentor_side", "")); B[f"F{KN_ROW}"] = blank(ch.get("kn_nuyen_picks", ""))
    for i, p in enumerate(mg["powers"]): M[f"A{45+i}"] = p["name"]; M[f"B{45+i}"] = blank(p["detail"]); M[f"C{45+i}"] = blank(p["level"])
    for i, f in enumerate(mg["forms"]): M[f"A{64+i}"] = f
    nxt = {}
    locs = []
    pick_yes = lambda r: "Yes" if r % 2 else None          # worn: written as Yes or left blank (both mean worn)
    for it in ch["gear"]:
        area = rules.GEAR[it["name"]]["area"]
        sh, a, b = SHEET_OF[area]
        r = nxt.get(area, a); nxt[area] = r + 1
        ws = wb[sh]
        ws[f"A{r}"] = it["name"]; ws[f"B{r}"] = blank(it["rating"]); ws[f"C{r}"] = blank(it["qty"]); ws[f"D{r}"] = blank(it["grade"])
        ws[f"E{r}"] = ("No" if it.get("worn") is False else pick_yes(r)) if sh in ("Gear - Armor", "Gear - Weapons") else ("Yes" if it.get("bonded") else pick(["No", None])) if sh == "Gear - Magical" else "Yes" if it["capacity"] else None; ws[f"W{r}"] = blank(rules.sin_name(it) if it["name"] == "Fake SIN" else it["contents"]); ws[f"Z{r}"] = "Yes" if it["in_play"] else None          # Armor tab: E = worn; Weapons tab: E = in use
        if sh == "Gear - Ware" and it["name"] == "Wrist shield":          # Ware tab CR: deployed (Body Shop p.49)
            ws[f"CR{r}"] = "No" if it.get("worn") is False else pick_yes(r)
        locs.append((sh, r))
    G = wb["Gear - Summary"]
    G["C5"] = blank(ch["lifestyle"]); G["C6"] = ch["months"]
    G[f"C{GM0 + 1}"] = "Yes" if ch.get("gm_all") else pick(["No", None])          # game master's rulings: every optional rule on
    G[f"C{GM0 + 2}"] = blank(ch.get("shield_max", ""))                              # shields counting toward DR (blank = 3)
    for o, r in GM_ORIGIN_ROW.items():
        G[f"C{r}"] = "Yes" if ch.get(f"gm_all_{o}") else pick(["No", None])
    for k in GM_KEYS:
        G[f"C{GM_ROW[k]}"] = "Yes" if ch.get("gm_rules", {}).get(k) else pick(["No", None])
    C = wb["Career"]; C["B4"] = "Yes" if ch["career"]["finished"] else "No"
    KL, NL = wb["Career - Karma Log"], wb["Career - Nuyen Log"]
    for i, e in enumerate(ch["career"]["karma_log"]):
        r = CAR["LF"] + i
        KL[f"B{r}"] = e["reason"]; KL[f"C{r}"] = blank(e["earned"]); KL[f"D{r}"] = blank(e["type"]); KL[f"E{r}"] = blank(e["what"])
        KL[f"F{r}"] = blank(e["from"]); KL[f"G{r}"] = blank(e["to"]); KL[f"I{r}"] = blank(e["override"])
    for i, e in enumerate(ch["career"]["nuyen_log"]):
        r = CAR["NF"] + i
        NL[f"B{r}"] = e["desc"]; NL[f"C{r}"] = blank(e["income"]); NL[f"D{r}"] = blank(e["expense"])
    wb.save(path)
    return locs

REWORD = {"See section 2": "See Priorities"}
def eq(a, b):
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool):
        return abs(a - b) < 1e-6
    if a in (None, "") and b in (None, "", 0):
        return True
    if isinstance(a, str) and isinstance(b, str):
        return REWORD.get(a, a) == b
    return a == b

def okish(a, b):    # statuses with different wording: compare pass/fail only
    return (a in ("OK", "", None)) == (b in ("OK", "", None))

def compare(ch, xlsx, locs, R=None):
    wb = openpyxl.load_workbook(xlsx, data_only=True)
    B, M, C = wb["Build"], wb["Magic"], wb["Career"]
    if R is None:          # one character: ask the Rust engine
        R = rust_compute([ch])[0]
    d = []
    def c(name, a, b, f=eq):
        if not f(a, b): d.append((name, a, b))
    K = R["karma"]
    for cell, val in (("Q13", K["remaining"]), ("Q5", K["neg_bonus"]), ("Q6", K["pos_cost"]), ("Q7", K["attributes"]), ("Q8", K["skills"]),
                      ("Q9", K["knowledge"]), ("Q10", K["other_costs"]), ("Q16", R["nuyen"]["resources"]), ("Q17", R["nuyen"]["from_karma"]),
                      ("Q18", R["nuyen"]["gear"]), ("Q19", R["nuyen"]["lifestyle"]), ("Q20", R["nuyen"]["remaining"]),
                      ("Q23", R["magic_after_essence"]), ("Q24", R["essence"]), ("R13", R["karma_status"]), ("R20", R["nuyen_status"]),
                      ("C18", R["method_total"]), ("D18", R["method_status"]), ("F18", R["cp_total"])):
        c(cell, B[cell].value, val)
    for i, k in enumerate(R["derived"]): c(k, B[f"Q{27+i}"].value, R["derived"][k])
    for i, (t, s) in enumerate(R["checks"]):
        c("chk " + t, B[f"Q{41+i}"].value, s, okish if t in ("Gear", "Spells / powers / forms", "Priorities / creation method", "Missions limits (if Missions play)") else eq)
    for (k, _), r in zip(rules.PRIO_CATS, (13, 14, 15, 16, 17)):
        gv = R["gives"][k]
        c(f"gives {k}", B[f"C{r}"].value, "—" if gv is None else gv); c(f"prio st {k}", B[f"D{r}"].value, R["prio_status"][k])
    for a in rules.ALL_ATTRS:
        r, A = ATT_ROWS[a], R["attrs"][a]
        for col, key in zip("BCDEIJLMN", ["base", "meta_max", "maxmod", "eff_max", "rating", "aug", "augmented", "karma_cost", "status"]):
            if a not in rules.ATTRS and col == "J": continue
            c(f"{a}.{key}", B[f"{col}{r}"].value, A[key])
    for i, s in enumerate(rules.SKILLS):
        r, X = SK_FIRST + i, R["skills"][s["name"]]
        for col, key in zip("FIJKLMN", ["rank", "attr", "pool", "pool_spec", "karma_cost", "augmented_by", "status"]):
            c(f"{s['name']}.{key}", B[f"{col}{r}"].value, X[key])
    for base, lst in ((PF, R["positive"]), (NF, R["negative"])):
        for i, q in enumerate(lst):
            r = base + i
            c(f"q {q['name']} st", B[f"I{r}"].value, q["status"]); c(f"q {q['name']} cost", B[f"G{r}"].value, q["cost"]); c(f"q {q['name']} bonus", B[f"H{r}"].value, q["bonus"])
    for col, key in (("B15", "spells_allowed"), ("B16", "pp_allowed"), ("C16", "pp_used"), ("B17", "forms_allowed"), ("H6", "magic_cp"), ("H7", "magic_karma"), ("C17", "magic_status")):
        c(col, M[col].value, R[key])
    for i, p in enumerate(R["powers"]):
        c(f"power {p['name']} status", M[f"I{45+i}"].value, p["status"])
    for i, m in enumerate(R.get("metamagics", [])):
        c(f"metamagic {m['name']} status", M[f"C{79+i}"].value, m["status"]); c(f"metamagic {m['name']} src", M[f"B{79+i}"].value, m["src"])
    c("mentor", M["C10"].value, R["mentor_status"]); c("know nuyen", B[f"G{KN_ROW}"].value, R["know_nuyen"]); c("know free", B[f"B{KN_ROW}"].value, R["know_free"])
    c("drain", M["B8"].value, R["drain_pool"]); c("fading", M["B9"].value, R["fading_pool"])
    wnames = [x["name"].lower() for x in ch["gear"] if rules.is_weapon(x) or rules._cat(x) in ("Vehicle", "Drone") or x["name"] in rules.CUSTOM_FIT_HOSTS
              or is_cap_host(rules.GEAR[x["name"]]) or rules.GEAR[x["name"]]["cat"] in ("Commlink", "Cyberdeck")
              or x["name"].startswith("RCC: ") or x["name"] == "Skilljack" or x["name"] in IMPLANT_NAMES]
    dup_weapons = {n for n in wnames if wnames.count(n) > 1}     # the sheet matches accessories to weapons by name only
    for (sh, r), gr, it in zip(locs, R["gear"], ch["gear"]):
        ws = wb[sh]
        for col, key in zip("GIJKOPQXY", ["avail", "unit", "total", "ess", "bonus", "init", "defense", "dv", "ar"]):
            if key == "ar" and rules.is_weapon(it) and it["name"].lower() in dup_weapons:
                continue                 # accessories: the app changes the copy they're fitted to, the sheet every copy with that name
            c(f"gear {gr['name']} {key}", ws[f"{col}{r}"].value, gr[key])
        if (rules.is_accessory(it) or it["name"] in ("Agent", "Autosoft", "Cyberprogram, basic", "Activesoft", "Knowsoft", "Linguasoft")
                or it["name"].startswith("Cyberprogram: ") or is_cap_item(rules.GEAR[it["name"]]) or implant_for(it["name"])) and (it.get("contents") or "").lower() in dup_weapons:
            continue                     # mount check: the app checks each copy of the weapon, the sheet all copies together
        if it["name"] in IMPLANT_NAMES and it["name"].lower() in dup_weapons:
            continue                     # two implants with one name: the app puts a device in the nearest one above, the sheet in all of them
        if gr.get("cat") in ("Vehicle", "Drone") and it["name"].lower() not in dup_weapons:
            c(f"gear {gr['name']} vstats", ws[f"BP{r}"].value or "", gr.get("vstats") or "")
        c(f"gear {gr['name']} status", ws[f"R{r}"].value, gr["status"], okish if gr["status"].startswith(("Bought in play", "Skill / contents", "Choose the skill")) else eq)
    CR = R["career"]
    for cell, val in (("E4", CR["karma"]["carried"]), ("E5", CR["karma"]["earned"]), ("E6", CR["karma"]["spent"]), ("E7", CR["karma"]["available"]),
                      ("J4", CR["nuyen"]["carried"]), ("J7", CR["nuyen"]["gear"]), ("J8", CR["nuyen"]["balance"])):
        c("career " + cell, C[cell].value, val)
    AT0, SK0 = CAR["AT0"], CAR["SK0"]
    for i, a in enumerate(rules.ALL_ATTRS):
        c(f"career {a} cur", C[f"C{AT0+i}"].value, CR["attrs"][a]["current"]); c(f"career {a} aug", C[f"D{AT0+i}"].value, CR["attrs"][a]["augmented"])
    for i, s in enumerate(rules.SKILLS):
        c(f"career {s['name']} cur", C[f"C{SK0+1+i}"].value, CR["skills"][s["name"]]["current"]); c(f"career {s['name']} pool", C[f"D{SK0+1+i}"].value, CR["skills"][s["name"]]["pool"])
    KL = wb["Career - Karma Log"]
    for i, kr in enumerate(CR["karma_rows"]):
        r = CAR["LF"] + i
        c(f"klog{i} from", KL[f"L{r}"].value, kr["from"]); c(f"klog{i} auto", KL[f"H{r}"].value, kr["auto"]); c(f"klog{i} used", KL[f"J{r}"].value, kr["used"])
        c(f"klog{i} st", KL[f"K{r}"].value, kr["status"])
    return d

def rust_compute(chs):
    """rules::compute (Rust) for each character, through sr6compute"""
    p = os.path.join(S, "rust_in.json")
    json.dump(chs, open(p, "w"))
    out = subprocess.run([EXE, "--data", os.path.join(os.path.dirname(BUILDER), "shared", "sr6data.json"), p], capture_output=True, text=True, check=True)
    return json.loads(out.stdout)

# Parallel: characters are generated in order (same seed -> same characters), then written, recalculated by LibreOffice and
# compared on all cores. Each LibreOffice process needs its own user profile to run alongside the others.
# Jobs: SR6_JOBS (default: number of CPUs).
import multiprocessing as mp
JOBS = max(1, int(os.environ.get("SR6_JOBS") or os.cpu_count() or 1))
out = S + "/fz"; shutil.rmtree(out, ignore_errors=True); os.makedirs(out + "/in"); os.makedirs(out + "/calc")
chars = [rand_char() for _ in range(N_CASES)]

def _write(i):
    p = f"{out}/in/c{i}.xlsx"
    return write(chars[i], p), p

def _compare(i):
    return compare(chars[i], f"{out}/calc/c{i}.xlsx", cases[i][1], RUST[i])

import time
ctx = mp.get_context("fork")
_t = [time.time()]
with ctx.Pool(min(JOBS, N_CASES)) as pool:
    cases = [(chars[i],) + r for i, r in enumerate(pool.map(_write, range(N_CASES)))]
_t.append(time.time())
batches = [list(range(N_CASES))[k::JOBS] for k in range(min(JOBS, N_CASES))]
procs = [subprocess.Popen(["soffice", f"-env:UserInstallation=file://{S}/lo{k}", "--headless", "--calc", "--convert-to",
                           "xlsx:Calc MS Excel 2007 XML", "--outdir", out + "/calc"] + [cases[i][2] for i in b],
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) for k, b in enumerate(batches)]
for pr in procs:
    pr.wait(timeout=3000)
RUST = rust_compute(chars)
_t.append(time.time())
with ctx.Pool(min(JOBS, N_CASES)) as pool:
    diffs = pool.map(_compare, range(N_CASES))
_t.append(time.time())
print(f"{JOBS} jobs: write {_t[1]-_t[0]:.0f}s, LibreOffice {_t[2]-_t[1]:.0f}s, compare {_t[3]-_t[2]:.0f}s")
tot = 0
for i, (ch, locs, p) in enumerate(cases):
    d = diffs[i]
    tot += len(d)
    for x in d[:12]:
        print(f"case {i}:", x)
    if d:
        json.dump(ch, open(f"{out}/c{i}.json", "w"), indent=1)
print(N_CASES, "cases,", tot, "differences" + ("" if not tot else f" (failing characters saved in {out})"))
if not tot:
    shutil.rmtree(S, ignore_errors=True)
sys.exit(1 if tot else 0)
