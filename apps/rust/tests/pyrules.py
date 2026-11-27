# Data tables and small helpers for tests/test_vs_spreadsheet.py: a copy of the original Python app's rules module
# (apps/python-qt/sr6/rules.py, frozen at 0.3.1 and not part of this repository). The test uses it only to generate and
# write random characters; results always come from the Rust engine and the spreadsheet.
"""Shadowrun 6E character rules: a straight port of the spreadsheet's Build / Magic / Gear / Career formulas (builder/build.py,
builder/career.py). No GUI code here, so it can be tested on its own. Page references are to the Core Rulebook (City Edition:
Hong Kong) unless another book is named.

A character is a plain dict (see new_character()); compute(ch) returns every derived value plus a status string per check.
"OK" means the check passes, like the green cells in the spreadsheet.
"""
import json, math, os, copy, re

HERE = os.path.dirname(os.path.abspath(__file__))


def _load():
    # built program: bundled next to this module; from source: the repo's shared/sr6data.json (builder/export_data.py)
    _data = os.path.join(HERE, "sr6data.json")
    if not os.path.exists(_data):
        _data = os.path.join(HERE, "..", "..", "..", "shared", "sr6data.json")
    with open(_data, encoding="utf-8") as f:
        return json.load(f)


DATA = _load()
ATTRS = DATA["attrs"]                                   # the 8 physical/mental attributes
ALL_ATTRS = ATTRS + ["Edge", "Magic/Resonance"]
PHYSICAL = ("Body", "Agility", "Reaction", "Strength")
MAGIC_TYPES = DATA["magic_types"]
METHODS = ["Priority", "Sum-to-Ten", "Point Buy"]
PRIO_CATS = [("attributes", "Attributes (points)"), ("metatype", "Metatype (adjustment pts)"), ("skills", "Skills (points)"),
             ("magic", "Magic / Resonance (rating)"), ("resources", "Resources (nuyen)")]
LETTERS = "ABCDE"
STT_COST = {"A": 4, "B": 3, "C": 2, "D": 1, "E": 0}    # Sum-to-Ten letter costs (Companion p.27)
PB_MAX = {"metatype": 12, "attributes": 20, "skills": 20, "resources": 22}   # Point Buy (Companion p.28-29)
PB_CP = {"metatype": 4, "attributes": 2, "skills": 2, "resources": 1}
MAGICIANS = ("Full Magician", "Aspected Magician", "Mystic Adept")
ASTRAL = MAGICIANS + ("Adept",)
WARE_CATS = ("Cyberware", "Bioware", "Cyberlimb", "Implant Weapon")           # grades apply (p.282)
CYBER_CATS = ("Cyberware", "Cyberlimb", "Implant Weapon")                    # Adapsin Therapy applies (Body Shop p.92)
AUG_CATS = WARE_CATS + ("Geneware", "Nanotech")
DR_BY_RATING = ("Dermal plating", "Orthoskin")                              # + Rating to Defense Rating (Core p.287, 293)
CUMULATIVE_ARMOR = ("Securetech AAS", "SecureTech Invisi-Shield Armor")      # Firing Squad p.49-50
KNOWLEDGE_SUGGESTIONS = sorted(DATA.get("knowledge_suggestions", []), key=lambda v: v.lower().replace("[", "").replace("]", "")) + DATA.get("language_suggestions", [])   # Core p.99
KNOWLEDGE_TYPES = ["Knowledge", "Language", "Language (Specialist)", "Language (Expert)", "Native Language"]
KNOWLEDGE_PICKS = {"Knowledge": 1, "Language": 1, "Language (Specialist)": 2, "Language (Expert)": 3}   # Core p.67, p.99
TRADITIONS = ["Hermetic (Logic)", "Shamanic (Charisma)", "Unified Magic Theory (Charisma)", "Unified Magic Theory (Logic)"]   # Deus ex Arcana p.99
ASTRAL_TALENTS = ("Astral Sensitive", "Astral Explorer", "Astral Spark")   # Deus ex Arcana p.116: Mundane may put adjustment points or Karma in Magic
ADV_TYPES = DATA["adv_types"]

METATYPE = {m["name"]: m for m in DATA["metatypes"]}
PRIORITY = {p["letter"]: p for p in DATA["priority"]}
SKILLS = DATA["skills"]
SKILL = {s["name"]: s for s in SKILLS}
QUALITY = {}
for _q in DATA["qualities"]:
    QUALITY.setdefault(_q["name"], _q)
SPELL = {}
for _s in DATA["spells"]:
    SPELL.setdefault(_s["name"], _s)
POWER = {}
for _p in DATA["powers"]:
    POWER.setdefault(_p["name"], _p)
FORM = {}
for _c in DATA["forms"]:
    FORM.setdefault(_c["name"], _c)
MARTIAL = {m["name"]: m for m in DATA["martial_arts"]}
LIFESTYLE = {l["name"]: l["cost"] for l in DATA["lifestyles"]}
GRADE = {g["name"]: g for g in DATA["grades"]}
GEAR = {}
for _g in DATA["gear"]:
    GEAR.setdefault(_g["name"], _g)                     # first match wins, like MATCH() on the GearList tab
AREAS = DATA["areas"]
AREA_TAB = {a["name"]: a["tab"] for a in AREAS}
MOUNTS = DATA.get("mounts", {})     # weapon accessory mounts (builder/mounts.py; Core p.260-262)
VMOD_SLOTS = DATA.get("vmod_slots", {})            # vehicle mod -> [category, slots, per Rating] (builder/vmods.py)
VMOD_HARDPOINTS = DATA.get("vmod_hardpoints", {})  # vehicle mod -> standard hardpoints used
VEHICLES_ONLY = set(DATA.get("vehicles_only", []))
EXTRA_HARDPOINTS = DATA.get("extra_hardpoints", {})          # Double Clutch p.124
NO_EXTRA_HARDPOINTS = set(DATA.get("no_extra_hardpoints", []))
SMALL_HARDPOINT_ONLY = set(DATA.get("small_hardpoint_only", []))
BODY_RATED = set(DATA.get("body_rated", []))                          # Rating = vehicle Body (Double Clutch p.137, p.144)
RATING_MAX_HALF_BODY = set(DATA.get("rating_max_half_body", []))      # p.125
RATING_MAX_2X_BODY = set(DATA.get("rating_max_2x_body", []))          # p.133
VMOD_EXCLUSIVE = DATA.get("vmod_exclusive", {})                       # p.137
STAT_MAX_9 = DATA.get("stat_max_9", {})                               # p.141-142
DRONE_AREAS_ALLOWED = DATA.get("drone_areas_allowed", {})             # p.129 valkyrie module
HOST_PRICED = DATA.get("host_priced", {})                             # p.121-122 tires: (drone/bike, car/truck)
LOW_PRICE_AREAS = set(DATA.get("low_price_areas", []))
COST_PER_RATING_BODY = DATA.get("cost_per_rating_body", {})           # p.132 realistic features
ALLOWED_AREAS = DATA.get("allowed_areas", {})                         # name -> [areas, description]
NEEDS_ON_DRONE = DATA.get("needs_on_drone", {})                       # p.129 valkyrie needs medevac on a drone
COST_PER_BODY = DATA.get("cost_per_body", {})                         # p.131, p.135
COST_PER_ARMOR = DATA.get("cost_per_armor", {})                       # p.133 ceramic plate
HOST_SLOTS = DATA.get("host_slots", {})                               # name -> [stat, factor, round up]
NO_SLOTS_AREAS = DATA.get("no_slots_areas", {})
PILOT_MIN_2X = set(DATA.get("pilot_min_2x", []))                      # p.126 pilot-by-wire
CF = DATA.get("cf", {"seat_factor": 1.5, "seat_factor_areas": {}, "extra_areas": {}, "add": {}, "use": {}})   # p.126-129 cargo space
VMOD_CATS = ("Chassis", "Powertrain", "Electronic")
INCOMPATIBLE = {}
for _a, _b, _src in DATA["incompatible"]:
    INCOMPATIBLE.setdefault(_a, []).append((_b, _src))
INJ_DOSES = DATA["inj_doses"]
INJ_EXTRA = DATA["inj_extra"]
DRUG_NAMES = sorted({g["name"] for g in DATA["gear"] if g["area"] == "Drugs"} | set(INJ_EXTRA), key=str.lower)
CONTENTS_CHOICES = [s["name"] for s in SKILLS] + DRUG_NAMES        # column W on the Gear tabs
SPELL_LIMIT_NOTE = ("Priority / Sum-to-Ten: spells & forms are free picks (Magic x 2), no Karma buys (p.69). "
                    "Point Buy: none free; 2 CP or 5 Karma each.")


# ----------------------------------------------------------------------------------------------------------------------
PERSONAL_FIELDS = [("real_name", "Real name"), ("gender", "Gender"), ("age", "Age"), ("size", "Size (height)"), ("weight", "Weight")]


def new_character():
    return {
        "version": 1,
        "name": "", "player": "", "concept": "", "metatype": "", "magic_type": "", "method": "Priority",
        "real_name": "", "gender": "", "age": "", "size": "", "weight": "",     # optional, free text
        # manual entry: ignore the creation rules and type ratings / ranks directly (attributes[a]["set"], skills[n]["set"]);
        # Karma, Total Karma and nuyen at that point seed career mode (for porting a character already in play)
        "manual": False, "manual_karma": 0, "manual_tke": 0, "manual_nuyen": 0,
        "prime": False, "prime_karma": "",      # prime runner (Core p.63): starting Karma 100, or prime_karma when set
        "priorities": {k: "" for k, _ in PRIO_CATS},
        "pointbuy": {"metatype": 0, "attributes": 0, "skills": 0, "resources": 0},
        "attributes": {a: {"adj": 0, "pts": 0, "karma": 0, "other": 0, "maxmod": 0, "set": ""} for a in ALL_ATTRS},
        "skills": {s["name"]: {"pts": 0, "karma": 0, "spec": "", "spec_paid": "", "set": ""} for s in SKILLS},
        "knowledge": [],          # {"name", "type", "notes"}
        "positive": [],           # {"name", "detail", "level", "override"}
        "negative": [],
        "contacts": [],           # {"name", "role", "connection", "loyalty"}
        "martial_arts": [],       # {"style", "extra", "names"}
        "transhuman": 0, "initiation": 0, "missions": True,
        "karma_to_nuyen": 0, "other_karma": 0,
        "magic": {"tradition": "", "mentor": "", "mystic_pp": 0, "pb_pp": 0, "pb_picks": 0,
                  "spells": [], "powers": [], "forms": []},       # powers: {"name", "detail", "level"}
        "gear": [],               # {"name", "rating", "qty", "grade", "capacity", "contents", "label", "in_play"}
        "lifestyle": "", "months": 0,
        "notes": "",
        "career": {"finished": False, "start_date": "", "karma_log": [], "nuyen_log": []},
        # karma_log: {"date", "reason", "earned", "type", "what", "from", "to", "override"}
        # nuyen_log: {"date", "desc", "income", "expense"}
    }


def normalize(ch):
    """Fill in keys a saved file may be missing (older version, hand edits)."""
    base = new_character()
    for k, v in base.items():
        if k not in ch:
            ch[k] = copy.deepcopy(v)
        elif isinstance(v, dict) and isinstance(ch[k], dict):
            for kk, vv in v.items():
                ch[k].setdefault(kk, copy.deepcopy(vv))
    for a in ALL_ATTRS:
        for kk, vv in base["attributes"][a].items():
            ch["attributes"][a].setdefault(kk, vv)
    for s in SKILLS:
        ch["skills"].setdefault(s["name"], copy.deepcopy(base["skills"][s["name"]]))
        for kk, vv in base["skills"][s["name"]].items():
            ch["skills"][s["name"]].setdefault(kk, vv)
    # rows the GUI can't show without a name
    ch["positive"] = [q for q in ch["positive"] if q.get("name")]
    ch["negative"] = [q for q in ch["negative"] if q.get("name")]
    ch["martial_arts"] = [m for m in ch["martial_arts"] if m.get("style")]
    ch["magic"]["spells"] = [x for x in ch["magic"]["spells"] if x]
    ch["magic"]["forms"] = [x for x in ch["magic"]["forms"] if x]
    ch["magic"]["powers"] = [p for p in ch["magic"]["powers"] if p.get("name")]
    return ch


def N(v):
    """Excel N(): numbers stay, anything else is 0."""
    if isinstance(v, bool):
        return int(v)
    if isinstance(v, (int, float)):
        return v
    try:
        return float(v) if "." in str(v) else int(v)
    except (TypeError, ValueError):
        return 0


def roundup(x):
    """Excel ROUNDUP(x, 0): away from zero."""
    return math.ceil(x) if x >= 0 else -math.ceil(-x)


def tri(n):
    return n * (n + 1) / 2


def karma_ranks(new, old):
    """Karma for raising a rating from old to new: 5 x each new rank (p.68)."""
    return 5 * (tri(new) - tri(old))


def grade_cost(g):
    """Initiation / submersion / transhumanism: grade g costs 10 + g each (p.70, p.195; Companion p.146)."""
    return 10 * g + tri(g)


def fmt_num(v):
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


def sin_name(item):
    """Name on a Fake SIN row: the app keeps it in label; the spreadsheet (column W) and older files use contents."""
    return (item.get("label") or "").strip() or (item.get("contents") or "").strip()


def sin_names(ch):
    out = []
    for it in ch["gear"]:
        if it.get("name") == "Fake SIN" and sin_name(it) and sin_name(it) not in out:
            out.append(sin_name(it))
    return out


# Body Shop p.44-45: custom fitting is applied to a full arm, full leg or torso cyberlimb (Core p.289; not primitive
# limbs), never used grade; the limb matches the user's unaugmented Strength and Agility, and the fitting costs 7,000¥
# per point of the user's Strength and Agility above 2.
CUSTOM_FIT = "Custom fitted cyberlimb"
CUSTOM_FIT_HOSTS = ("Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Leg (obvious)",
                    "Cyberlimb: Leg (synthetic)", "Cyberlimb: Torso (obvious)", "Cyberlimb: Torso (synthetic)")
CUSTOM_FIT_COST = 7000

# accessory kind (its category, or its name) -> the categories / names of item it is fitted to, and the words used in its
# status messages
ACC_HOSTS = {"Weapon Accessory": (("Melee", "Ranged"), "a weapon", "weapon"),
             "Vehicle Mod": (("Vehicle", "Drone"), "a vehicle or drone", "vehicle or drone"),
             CUSTOM_FIT: (CUSTOM_FIT_HOSTS, "a full cyberarm, cyberleg or cybertorso", "full cyberarm, cyberleg or cybertorso")}


def _cat(item):
    return GEAR.get(item.get("name", ""), {}).get("cat")


def acc_kind(name):
    """The ACC_HOSTS key of an item name: Custom fitted cyberlimb by name, weapon accessories / vehicle mods by category."""
    if name == CUSTOM_FIT:
        return CUSTOM_FIT
    c = GEAR.get(name or "", {}).get("cat")
    return c if c in ACC_HOSTS else None


def _hosts_ok(kind, item):
    """item can carry an accessory of this kind (its category or its name is listed)"""
    if kind not in ACC_HOSTS:
        return False
    return _cat(item) in ACC_HOSTS[kind][0] or item.get("name") in ACC_HOSTS[kind][0]


GO_ATTR = "Genetic Optimization (attribute)"
GO_SKILL = "Genetic Optimization (skill)"


def go_count(ch, name=GO_ATTR):
    """attribute (skill) -> number of Genetic Optimization (attribute) ((skill)) rows naming it (Body Shop p.95)."""
    out = {}
    for it in ch["gear"]:
        if it.get("name") == name and it.get("contents"):
            out[it["contents"]] = out.get(it["contents"], 0) + 1
    return out


def is_weapon(item):
    return _cat(item) in ("Melee", "Ranged")


def is_accessory(item):
    """Weapon accessory or vehicle/drone mod: fitted to another row (its contents names the weapon / vehicle)."""
    return acc_kind(item.get("name")) is not None


def is_host_for(acc_item, item):
    return _hosts_ok(acc_kind(acc_item.get("name")), item)


def mounted_on(ch):
    """Accessory row index -> index of the weapon row it's on: the nearest weapon above it with the name in its contents,
    else the first weapon with that name (so with two of the same gun, the accessory goes with the copy it sits under)."""
    gear = ch["gear"]
    out = {}
    for i, it in enumerate(gear):
        want = (it.get("contents") or "").strip().lower()
        if not want or not is_accessory(it):
            continue
        cands = [j for j, w in enumerate(gear) if is_host_for(it, w) and w["name"].lower() == want]
        if cands:
            above = [j for j in cands if j < i]
            out[i] = above[-1] if above else cands[0]
    return out


# Attack Rating changes from accessories fitted to a weapon (per range: Close/Near/Medium/Far/Extreme)
SMARTLINKS = ("Smartlink (eye)", "Vision mod: Smartlink")          # Core p.285, p.275
SMARTGUNS = ("Smartgun system, external", "Smartgun system, internal")
SHORT_BARREL = (2, 1, -2, 0, 0)                                    # Firing Squad p.63 (and the longest range is removed)
ERGO = {"Ranged": (1, 1, 0, 0, 0), "Melee": (2, 0, 0, 0, 0)}       # Deadly Arts p.32 = Personalized Grip, Firing Squad p.62
AR_CONDITIONAL = {                                                 # not in the AR shown: deployment / fire-mode / wireless only
    "Bipod": "Bipod: +2 AR when deployed (+3 wireless, prone or sitting)",
    "Tripod": "Tripod: no SA/BF AR penalty, +3 AR full-auto when deployed",
    "Gyro mount": "Gyro mount: no SA/BF AR penalty, +3 AR full-auto",
    "Smart firing platform": "Smart firing platform: no SA/BF AR penalty, +3 AR full-auto",
    "Gas-vent system": "Gas-vent: no SA AR penalty, BF penalty 2",
    "Shock pad": "Shock pad: SA/BF AR penalties -1",
}


def adjust_ar(ar, flat=0, short_barrel=False, profile=(0, 0, 0, 0, 0)):
    """'9/9/7/—/—' with flat (all ranges) + profile bonuses; short barrel removes the longest range first.
    Ranges without an AR stay '—'; nothing goes below 0 (Firing Squad p.63). Non-standard ARs are left alone."""
    parts = ar.split("/") if ar else []
    if len(parts) != 5 or not (flat or short_barrel or any(profile)):
        return ar
    num = [p.strip().isdigit() for p in parts]
    out = []
    for k, p in enumerate(parts):
        if not num[k]:
            out.append(p)
        elif short_barrel and not any(num[k + 1:]):
            out.append("—")
        else:
            out.append(str(max(0, int(p) + flat + (SHORT_BARREL[k] if short_barrel else 0) + profile[k])))
    return "/".join(out)


def mount_clashes(ch):
    """Accessory row index -> status, for accessories whose weapon has no room on their mount. Core p.260: one accessory per
    mount (top, barrel, underbarrel); a "Top or Under" accessory needs a top or underbarrel mount nothing fixed uses."""
    by_weapon = {}
    for i, j in mounted_on(ch).items():
        by_weapon.setdefault(j, []).append(i)
    out = {}
    for j, accs in by_weapon.items():
        slot = {i: MOUNTS.get(ch["gear"][i]["name"], "") for i in accs}
        n = {m: sum(1 for i in accs if slot[i] == m) for m in ("Top", "Barrel", "Under", "Top or Under")}
        free = (n["Top"] == 0) + (n["Under"] == 0)
        for i in accs:
            on = ch["gear"][i].get("contents", "")
            if slot[i] in ("Top", "Barrel", "Under") and n[slot[i]] > 1:
                out[i] = f"Two {slot[i].lower()} accessories on {on}"
            elif slot[i] == "Top or Under" and n["Top or Under"] > free:
                out[i] = f"No free top or under mount on {on}"
    out.update(vmod_clashes(ch))
    return out


def vehicle_body(g):
    m = re.search(r"\bBody (\d+)", g.get("stats") or "")
    return int(m.group(1)) if m else 0


def free_hardpoints(g):
    """Double Clutch p.124: Body/3 standard hardpoints (Core p.295 weapon mounts); microdrones none; small drones one small
    hardpoint (0.5) if Body > 3."""
    body = vehicle_body(g)
    if g["area"] == "Microdrones":
        return 0
    if g["area"] == "Small Drones":
        return 0.5 if body > 3 else 0
    return body // 3


def stat_token(stats, key):
    """'Hand 4/4, Accel 30, ...' -> '4/4' for key 'Hand' ('' if missing)."""
    m = re.search(r"\b" + re.escape(key) + r" ([^,]+)", stats or "")
    return m.group(1).strip() if m else ""


def _int(t):
    return int(t) if t.isdigit() else None


def vehicle_stats(g, mods):
    """Stats of vehicle g with its mods applied. mods: {mod name: total Rating}. Returns (text, changed) where text is
    'Hand 3/3, Body 6' for the stats that changed (Double Clutch p.125-142, see vmods.py). Non-numeric stats are left alone."""
    st = g.get("stats") or ""
    R = lambda n: mods.get(n, 0)
    out = []
    hand = stat_token(st, "Hand")
    parts = hand.split("/")
    if parts and all(p.isdigit() for p in parts) and len(parts) in (1, 2):
        nums = [int(p) for p in parts]
        if len(nums) == 2:
            k = min(R("Multi-Terrain Suspension (Static)"), max(0, nums[1] - nums[0]))     # p.126
            nums = [nums[0] + k, nums[1] - k]
        nums = [max(1, x - R("Improved Handling") - R("Pilot-by-Wire")) for x in nums]   # p.125-126, not below 1
        new = "/".join(str(x) for x in nums)
        if new != hand:
            out.append(f"Hand {new}")
    accel = _int(stat_token(st, "Accel"))
    if accel is not None:
        new = max(0, accel + R("Improved Acceleration") * math.ceil(round(accel * 0.3, 6)) - R("Standard Armor") // 2)
        if new != accel:
            out.append(f"Accel {new}")
    si = _int(stat_token(st, "Spd Int"))
    if si is not None:
        new = max(0, si - 5 * R("Milspec Plate"))
        if new != si:
            out.append(f"Spd Int {new}")
    top = _int(stat_token(st, "Top Spd"))
    if top is not None:
        new = max(0, top + math.ceil(round(top * 0.2 * R("Top Speed Increase"), 6)) - 10 * R("Standard Armor"))
        if new != top:
            out.append(f"Top Spd {new}")
    for key, add in (("Body", R("Increased Structural Integrity")), ("Armor", R("Standard Armor")),
                     ("Pilot", R("Improved Pilot")), ("Sensor", R("Enhanced Sensors"))):
        v = _int(stat_token(st, key))
        if v is not None and add:
            out.append(f"{key} {v + add}")
    return ", ".join(out)


def vehicle_seats(g):
    """Seating: the leading number (the higher of 'N/N'), 0 for '—' or anything else."""
    t = re.split(r"[ ;*]", stat_token(g.get("stats"), "Seats"))[0]
    parts = t.split("/")
    return max(int(p) for p in parts) if t and len(parts) in (1, 2) and all(p.isdigit() for p in parts) else 0


def vehicle_cf(g):
    """Base cargo space (Double Clutch p.126): passenger vehicles 1.5 x Seating (1.25 x for motorcycles), trucks +4; drones 0."""
    if g.get("cat") != "Vehicle":
        return 0
    return vehicle_seats(g) * CF["seat_factor_areas"].get(g["area"], CF["seat_factor"]) + CF["extra_areas"].get(g["area"], 0)


def host_cf(ch, j):
    """(CF used, CF available, any CF mods) for gear row j: CF mods fitted to it vs base CF + Cargo Space mods."""
    used = added = 0
    anym = False
    for i, jj in mounted_on(ch).items():
        if jj != j:
            continue
        n, rt = ch["gear"][i]["name"], N(ch["gear"][i].get("rating"))
        if n in CF["use"]:
            used += CF["use"][n][0] + CF["use"][n][1] * rt
            anym = True
        if n in CF["add"]:
            added += CF["add"][n] * rt
            anym = True
    return used, vehicle_cf(GEAR[ch["gear"][j]["name"]]) + added, anym


def host_armor(ch, j):
    """The vehicle's Armor with added Standard Armor (ceramic plate slots and cost, Double Clutch p.133)."""
    base = _int(stat_token(GEAR[ch["gear"][j]["name"]].get("stats"), "Armor"))
    return (base or 0) + host_mods(ch, j).get("Standard Armor", 0)


def host_slot_cost(name, host, armor):
    """Slots of a mod whose cost depends on the vehicle (HOST_SLOTS), else 0."""
    hs = HOST_SLOTS.get(name)
    if not hs or host["area"] in NO_SLOTS_AREAS.get(name, ()):
        return 0
    v = (vehicle_body(host) if hs[0] == "Body" else armor) * hs[1]
    return math.ceil(round(v, 6)) if hs[2] else v


def host_mods(ch, j):
    """{mod name: total Rating} of the vehicle mods fitted to gear row j."""
    out = {}
    for i, jj in mounted_on(ch).items():
        if jj == j and _cat(ch["gear"][i]) == "Vehicle Mod":
            n = ch["gear"][i]["name"]
            out[n] = out.get(n, 0) + N(ch["gear"][i].get("rating"))
    return out


def rated_all(gear, rows, name):
    return sum(N(gear[i].get("rating")) for i in rows if gear[i]["name"] == name)


def vmod_clashes(ch):
    """Vehicle / drone mods that don't fit: manual operation on a drone (Core p.295), more hardpoints than Body/3
    (Double Clutch p.124), or a mod slot category over Body after shifting spare slots at 2:1 (Double Clutch p.120)."""
    gear = ch["gear"]
    by_host = {}
    for i, j in mounted_on(ch).items():
        if _cat(gear[i]) == "Vehicle Mod":
            by_host.setdefault(j, []).append(i)
    out = {}
    for j, mods in by_host.items():
        host = GEAR[gear[j]["name"]]
        body = vehicle_body(host)
        on = None
        hp = sum(VMOD_HARDPOINTS.get(gear[i]["name"], 0) for i in mods)
        extra = [i for i in mods if EXTRA_HARDPOINTS.get(gear[i]["name"])]
        hp_free = free_hardpoints(host) + sum(EXTRA_HARDPOINTS[gear[i]["name"]] for i in extra)
        used = {c: 0.0 for c in VMOD_CATS}
        armor = host_armor(ch, j)
        for i in mods:
            c = VMOD_SLOTS.get(gear[i]["name"])
            if c:
                used[c[0]] += c[1] + c[2] * N(gear[i].get("rating")) + host_slot_cost(gear[i]["name"], host, armor)
        cf_used, cf_avail, _ = host_cf(ch, j)
        p0 = _int(stat_token(host.get("stats"), "Pilot"))
        pilot = None if p0 is None else p0 + rated_all(gear, mods, "Improved Pilot")
        over = sum(max(0, used[c] - body) for c in VMOD_CATS)
        spare = sum(max(0, body - used[c]) for c in VMOD_CATS)
        names = {gear[i]["name"] for i in mods}
        rated = {}
        for i in mods:
            rated[gear[i]["name"]] = rated.get(gear[i]["name"], 0) + N(gear[i].get("rating"))
        for i in mods:
            name, on = gear[i]["name"], gear[i].get("contents", "")
            c = VMOD_SLOTS.get(name)
            rating = N(gear[i].get("rating"))
            excl = next((v[1] for k, v in VMOD_EXCLUSIVE.items()
                         if (name == k and any(x in names for x in v[0])) or (name in v[0] and k in names)), None)
            stat = STAT_MAX_9.get(name)
            base = _int(stat_token(host.get("stats"), stat)) if stat else None
            if name in VEHICLES_ONLY and host["cat"] == "Drone":
                out[i] = f"{name}: vehicles only, not drones"
            elif name in DRONE_AREAS_ALLOWED and host["cat"] == "Drone" and host["area"] not in DRONE_AREAS_ALLOWED[name]:
                out[i] = "Valkyrie module: passenger vehicles or large drones only"
            elif name in ALLOWED_AREAS and host["area"] not in ALLOWED_AREAS[name][0]:
                out[i] = f"{name}: only on {ALLOWED_AREAS[name][1]}"
            elif name in NEEDS_ON_DRONE and host["cat"] == "Drone" and NEEDS_ON_DRONE[name] not in names:
                out[i] = f"{name}: needs {NEEDS_ON_DRONE[name]} on a drone"
            elif i in extra and host["area"] in NO_EXTRA_HARDPOINTS:
                out[i] = "Microdrones can't add hardpoints"
            elif i in extra and host["area"] in SMALL_HARDPOINT_ONLY and (name != "Small hardpoint" or len(extra) > 1):
                out[i] = "Small and mini drones can only add one small hardpoint"
            elif excl:
                out[i] = excl
            elif name in BODY_RATED and rating != body:
                out[i] = f"Rating must equal the vehicle's Body ({body})"
            elif name in RATING_MAX_HALF_BODY and rating > body // 2:
                out[i] = f"Rating up to half the vehicle's Body ({body // 2})"
            elif name in RATING_MAX_2X_BODY and rating > 2 * body:
                out[i] = f"Rating up to twice the vehicle's Body ({2 * body})"
            elif stat and base is not None and base + rated[name] > 9:
                out[i] = f"{stat} can't go above 9"
            elif name in PILOT_MIN_2X and pilot is not None and pilot < 2 * rating:
                out[i] = "Needs Pilot of at least 2 x Rating"
            elif VMOD_HARDPOINTS.get(name) and hp > hp_free:
                out[i] = f"Not enough hardpoints on {on}"
            elif c and used[c[0]] > body and 2 * over > spare:
                out[i] = f"Not enough {c[0]} mod slots on {on}"
            elif name in CF["use"] and cf_used > cf_avail:
                out[i] = f"Not enough cargo space on {on}"
    return out


def custom_fit_points(ch, manual=False):
    """Body Shop p.45: the user's unaugmented Strength and Agility above 2 (each point costs 7,000¥ of custom fitting)."""
    pts = 0
    for a in ("Strength", "Agility"):
        x = ch["attributes"][a]
        if manual:
            r = N(x.get("set")) if x.get("set") not in (None, "") else 1
        else:
            r = 1 + N(x["adj"]) + N(x["pts"]) + N(x["karma"])
        pts += max(0, r - 2)
    return pts


def fit_clashes(ch):
    """Custom fitted cyberlimb row -> problem with the limb it's on: used grade, or fitted twice (Body Shop p.45). The
    limb is the first row with that name, as in the spreadsheet."""
    gear, out = ch["gear"], {}
    first = {}
    for j, w in enumerate(gear):
        if _hosts_ok(CUSTOM_FIT, w):
            first.setdefault(w["name"].lower(), j)
    count = {}
    for it in gear:
        if it.get("name") == CUSTOM_FIT and it.get("contents"):
            k = it["contents"].strip().lower()
            count[k] = count.get(k, 0) + 1
    for i, it in enumerate(gear):
        if it.get("name") != CUSTOM_FIT or not it.get("contents"):
            continue
        k = it["contents"].strip().lower()
        j = first.get(k)
        if j is None:
            continue
        if (gear[j].get("grade") or "") == "Used":
            out[i] = "Used-grade limbs can't be custom fitted"
        elif count[k] > 1:
            out[i] = f"{gear[j]['name']} is custom fitted twice"
    return out


def attach_accessory(ch, i, j):
    """Fit accessory row i to weapon row j: set its contents and move it to just below the weapon and its other accessories.
    Returns the accessory's new row index."""
    gear = ch["gear"]
    acc = gear.pop(i)
    if i < j:
        j -= 1
    acc["contents"] = gear[j]["name"]
    k = j + 1
    while k < len(gear) and is_accessory(gear[k]) and mounted_on({"gear": gear}).get(k) == j:
        k += 1
    gear.insert(k, acc)
    return k


def host_choices(ch, acc_cat="Weapon Accessory"):
    """(label, row index) for every row an accessory of this category can be fitted to; repeated names get #1, #2 ..."""
    gear = ch["gear"]
    idx = [j for j, w in enumerate(gear) if _hosts_ok(acc_cat, w)]
    total = {}
    for j in idx:
        total[gear[j]["name"]] = total.get(gear[j]["name"], 0) + 1
    seen, out = {}, []
    for j in idx:
        n = gear[j]["name"]
        seen[n] = seen.get(n, 0) + 1
        out.append((f"{n} #{seen[n]}" if total[n] > 1 else n, j))
    return out


# ----------------------------------------------------------------------------------------------------------------------
def gear_row(item, ch, ctx):
    """One Gear-tab row (build.py ~line 1353). ctx: adapsin flag, ware names, career flag."""
    g = GEAR.get(item.get("name", ""))
    out = {"found": g is not None, "name": item.get("name", "")}
    if g is None:
        out.update(cat="", area="", avail=0, legal="", unit=0, total=0, ess=0, bonus_attr="", bonus=0, init=0, defense=0,
                   notes="", dv="", ar="", page="", play=0, status="Not in the gear list" if item.get("name") else "")
        return out
    rating = N(item.get("rating"))
    qty = 1 if item.get("qty") in (None, "", 0) else N(item.get("qty"))
    ware = g["cat"] in WARE_CATS
    grade_name = item.get("grade") or "Standard"
    gr = GRADE.get(grade_name, GRADE["Standard"])
    avail = roundup(round(N(g["avail"]) + N(g["avail_r"]) * rating, 6)) + (gr["avail"] if ware else 0)
    name = g["name"]
    contents = item.get("contents", "") or ""
    inj = name in INJ_DOSES
    cg = GEAR.get(contents)
    is_drug = contents in INJ_EXTRA or (cg is not None and cg["area"] == "Drugs")
    contents_cost = INJ_DOSES[name] * N(cg["cost"]) if (inj and is_drug and cg is not None) else 0
    fit = CUSTOM_FIT_COST * ctx.get("fit_points", 0) if name == CUSTOM_FIT else 0          # Body Shop p.45
    unit = (N(g["cost"]) + N(g["cost_r"]) * rating + fit) * (gr["cost"] if ware else 1) + contents_cost
    adapsin = ctx["adapsin"] and g["cat"] in CYBER_CATS
    ess_mult = (gr["ess"] - (0.1 if adapsin else 0)) if ware else 1
    unit_ess = (N(g["ess"]) + N(g["ess_r"]) * rating) * ess_mult
    ess = 0 if item.get("capacity") else round(unit_ess, 5) * qty
    play = 1 if (item.get("in_play") and ch["career"]["finished"]) else 0
    bonus_attr = g["battr"] or ""
    bonus = (N(g["bb"]) + N(g["br"]) * rating) if bonus_attr else 0
    init = N(g["ib"]) + N(g["ir"]) * rating
    notes = ""
    label = (item.get("label") or "").strip()
    if label:
        notes += f"Name: {label}. "
    if inj and contents:
        notes += f"Loaded: {contents} x{INJ_DOSES[name]}. "
    if name == "Fake license" and contents:
        notes += f"On SIN: {contents}. "
    kind = acc_kind(g["name"])
    acc = kind is not None
    if acc and contents:
        notes += f"On: {contents}. "
    if ware:
        notes += (f"{grade_name}: Essence {round(ess_mult * 100)}%" + (" (Adapsin -10)" if adapsin else "") +
                  f", Cost {round(gr['cost'] * 100)}%, Avail {gr['avail']:+d}. ")
    notes += g["stats"] or ""

    def rated(txt):        # "(Rating/2)P" -> chosen rating filled in, rounded up (Core p.250 bows)
        if not txt or rating <= 0:
            return txt or ""
        for a, f in (("(Rating +1)/2", lambda r: roundup((r + 1) / 2)), ("(Rating/2)+1", lambda r: roundup(r / 2) + 1),
                     ("(Rating+2)", lambda r: r + 2), ("(Rating/2)", lambda r: roundup(r / 2)), ("(Rating/3)", lambda r: roundup(r / 3)),
                     ("(Rating/4)", lambda r: roundup(r / 4)), ("(Rating)", lambda r: r)):
            txt = txt.replace(a, fmt_num(f(rating)))
        return txt

    # status, in the spreadsheet's order
    rmin, rmax = N(g["rmin"]), N(g["rmax"])
    hw = name in ("Skill hardwires", "Reflex recorder (Skill)")
    sin_id = name in ("Fake SIN", "Fake license")
    go = name == GO_ATTR                              # Genetic Optimization (attribute): contents = the attribute (Body Shop p.95)
    gos = name == GO_SKILL                            # Genetic Optimization (skill): contents = the active skill     # contents = the SIN's name (Fake SIN) / the SIN it's on (Fake license)
    lic_sin = ctx["sins"].get(contents.lower()) if name == "Fake license" and contents else None
    st = "OK"
    if item.get("in_play") and not ch["career"]["finished"]:
        st = "Bought in play: finish creation on the Career page first"
    elif ctx["incompat"].get(name):
        st = "Incompatible with " + ctx["incompat"][name]
    elif hw and not contents:
        st = "Choose the skill"
    elif not hw and not inj and not sin_id and not acc and not go and not gos and contents:
        st = "Skill / contents only for hardwires, recorders, auto-injectors, fake SINs / licenses, weapon accessories, vehicle mods"
    elif hw and contents not in SKILL:
        st = "Pick a skill"
    elif go and not contents:
        st = "Choose the attribute"
    elif go and contents not in ATTRS:
        st = "Pick a Physical or Mental attribute"
    elif go and ctx["go"].get(contents, 0) > 1:
        st = "One per attribute"
    elif gos and not contents:
        st = "Choose the skill"
    elif gos and contents not in SKILL:
        st = "Pick an active skill"
    elif gos and ctx["gos"].get(contents, 0) > 1:
        st = "One per skill"
    elif inj and contents and not is_drug:
        st = "Contents must be a drug, toxin or patch"
    elif name == "Expanded reservoir (auto-injector)" and "Auto-injector" not in ctx["names"]:
        st = "Needs an Auto-injector"
    elif name == "Reflex recorder (Skill)" and SKILL[contents]["linked"] not in PHYSICAL:
        st = "Recorder needs a Physical-linked skill"
    elif name == "Reflex recorder (Skill)" and ctx["recorders"].get(contents, 0) > 1:
        st = "One recorder per skill"
    # Core p.273: each fake license is assigned to one of the character's fake SINs; its rating can't exceed that SIN's
    elif name == "Fake license" and not contents:
        st = "Assign to a Fake SIN"
    elif name == "Fake license" and lic_sin is None:
        st = f"No Fake SIN named {contents}"
    elif name == "Fake license" and rating > lic_sin:
        st = f"Rating above its SIN's ({fmt_num(lic_sin)})"
    # a weapon accessory is fitted to one of the character's weapons (named in contents)
    elif acc and not contents:
        st = f"Attach to {ACC_HOSTS[kind][1]}"
    elif acc and contents.lower() not in ctx["hosts"][kind]:
        st = f"No {ACC_HOSTS[kind][2]} named {contents}"
    elif acc and ctx.get("fit_clash", {}).get(ctx.get("i")):
        st = ctx["fit_clash"][ctx["i"]]
    elif acc and ctx.get("mount_clash", {}).get(ctx.get("i")):
        st = ctx["mount_clash"][ctx["i"]]
    elif rmax > 0 and (rating < rmin or rating > rmax):
        st = f"Rating {fmt_num(rmin)}-{fmt_num(rmax)}"
    elif rmax == 0 and rating > 0:
        st = "No rating"
    elif item.get("grade") and not ware:
        st = "Grade only for ware"
    elif avail > 6 and play == 0 and not ctx.get("manual"):
        st = f"Avail {avail} > 6"
    page = (g["src"] + (f" p.{g['page']}" if str(g["page"]) != "" else "")) if g["src"] else ""
    out.update(cat=g["cat"], area=g["area"], tab=AREA_TAB.get(g["area"], "Misc"), avail=avail, legal=g["legal"] or "", unit=unit,
               total=unit * qty, ess=ess, bonus_attr=bonus_attr, bonus=bonus, init=init, defense=N(g["def"]), notes=notes,
               dv=rated(str(g["dv"] or "")), ar=rated(str(g["ar"] or "")), page=page, play=play, status=st, cap=str(g["cap"] or ""),
               rating=rating, qty=qty, grade=grade_name if ware else "", ware=ware)
    return out


# ----------------------------------------------------------------------------------------------------------------------
def compute(ch):
    ch = normalize(ch)
    R = {}
    meta = METATYPE.get(ch["metatype"])
    mtype = ch["magic_type"]
    method = ch["method"] or "Priority"
    PB, STT = method == "Point Buy", method == "Sum-to-Ten"
    awakened = mtype not in ("", "Mundane")
    mundane = not awakened
    pr = ch["priorities"]
    pos, neg = [q for q in ch["positive"] if q.get("name")], [q for q in ch["negative"] if q.get("name")]
    astral_talent = any(q["name"] in ASTRAL_TALENTS for q in pos)
    manual = R["manual"] = bool(ch.get("manual"))         # creation rules ignored, ratings typed in (see new_character)
    # Deus ex Arcana p.116: a Mundane with Astral Sensitive / Explorer may learn the Astral skill (Sparks may not)
    astral_skill_ok = R["astral_skill_ok"] = mundane and any(q["name"] in ("Astral Sensitive", "Astral Explorer") for q in pos)

    # ---------- gear (needed early: attribute bonuses, essence, hardwires) ----------
    names = [it.get("name", "") for it in ch["gear"]]
    ware_names = {it.get("name") for it in ch["gear"] if GEAR.get(it.get("name", ""), {}).get("area") in
                  ("Cyberware", "Cyber Eyeware", "Cyber Earware", "Cyberlimbs", "Bioware", "Geneware", "Nanotech")}
    incompat = {}
    for n in ware_names:
        for other, _src in INCOMPATIBLE.get(n, []):
            if other in ware_names:
                incompat.setdefault(n, other)
    recorders = {}
    for it in ch["gear"]:
        if it.get("name") == "Reflex recorder (Skill)" and it.get("contents"):
            recorders[it["contents"]] = recorders.get(it["contents"], 0) + 1
    sins = {}             # fake SIN name (lower case) -> highest rating among SINs with that name
    for it in ch["gear"]:
        if it.get("name") == "Fake SIN":
            nm = sin_name(it).lower()
            if nm:
                sins[nm] = max(sins.get(nm, 0), N(it.get("rating")))
    hosts = {k: {it.get("name", "").lower() for it in ch["gear"] if _hosts_ok(k, it)} for k in ACC_HOSTS}
    ctx = {"manual": manual, "adapsin": "Adapsin Therapy" in ware_names, "incompat": incompat, "names": set(names), "recorders": recorders, "sins": sins,
           "hosts": hosts, "go": go_count(ch), "gos": go_count(ch, GO_SKILL)}
    ctx["mount_clash"] = mount_clashes(ch)
    ctx["fit_clash"] = fit_clashes(ch)
    ctx["fit_points"] = custom_fit_points(ch, manual)
    rows = [gear_row(it, ch, dict(ctx, i=i)) for i, it in enumerate(ch["gear"])]
    for i, r in enumerate(rows):
        r["on"] = None
    mounted = mounted_on(ch)
    for i, j in mounted.items():
        rows[i]["on"] = j
    # vehicles / drones: stats with their mods applied (Double Clutch p.125-142)
    for j, w in enumerate(rows):
        w["vstats"] = ""
        if w["found"] and w["cat"] in ("Vehicle", "Drone"):
            txt = vehicle_stats(GEAR[ch["gear"][j]["name"]], host_mods(ch, j))
            cf_used, cf_avail, cf_any = host_cf(ch, j)
            if cf_any:
                txt = (txt + ", " if txt else "") + f"CF {fmt_num(round(cf_used, 6))}/{fmt_num(round(cf_avail, 6))}"
            if txt:
                w["vstats"] = txt
                w["notes"] = f"With mods: {txt}. " + w["notes"]
    # mods priced by the vehicle they're fitted to (Double Clutch p.121-122 tires, p.132 realistic features)
    for i, r in enumerate(rows):
        if not r["found"] or r["cat"] != "Vehicle Mod":
            continue
        name = ch["gear"][i]["name"]
        j = mounted.get(i)
        host = GEAR[ch["gear"][j]["name"]] if j is not None else None
        extra = None
        if name in HOST_PRICED:
            low, high = HOST_PRICED[name]
            extra = low if host and (host["cat"] == "Drone" or host["area"] in LOW_PRICE_AREAS) else high
        elif name in COST_PER_RATING_BODY:
            extra = r["rating"] * (vehicle_body(host) if host else 0) * COST_PER_RATING_BODY[name]
        elif name in COST_PER_BODY:
            extra = (vehicle_body(host) if host else 0) * COST_PER_BODY[name]
        elif name in COST_PER_ARMOR:
            extra = (host_armor(ch, j) if host else 0) * COST_PER_ARMOR[name]
        if extra is not None:
            r["unit"] += extra
            r["total"] = r["unit"] * r["qty"]
    # accessories change their weapon's Attack Rating (Core p.261-262, Firing Squad p.62-63, Deadly Arts p.32)
    smartlink = any(it.get("name") in SMARTLINKS for it in ch["gear"])
    for j, w in enumerate(rows):
        if not (w["found"] and w["cat"] in ("Melee", "Ranged")):
            continue
        on = [ch["gear"][i]["name"] for i, jj in mounted.items() if jj == j]
        smart = smartlink and any(n in SMARTGUNS for n in on)
        laser = "Laser sight" in on
        flat = 2 if smart else 1 if laser else 0          # laser +1 "not cumulative with smartlink modifiers"
        sb = "Short Barrel" in on
        prof = ERGO[w["cat"]] if "Ergonomic Optimization" in on else (0, 0, 0, 0, 0)
        new = adjust_ar(w["ar"], flat, sb, prof)
        got = ([f"smartgun +2"] if smart else []) + (["laser sight +1"] if laser and not smart else []) + \
              (["short barrel"] if sb else []) + (["ergonomic optimization"] if any(prof) else [])
        note = ""
        if new != w["ar"]:
            note += f"AR includes {', '.join(got)} (base {w['ar']}). "
        if any(n in SMARTGUNS for n in on) and not smartlink:
            note += "Smartgun: +2 AR needs a smartlink. "
        note += "".join(AR_CONDITIONAL[n] + ". " for n in dict.fromkeys(on) if n in AR_CONDITIONAL)
        w["ar"] = new
        w["notes"] = note + w["notes"]
    R["gear"] = rows
    R["adapsin"] = ctx["adapsin"]
    creation_rows = [r for r in rows if r["found"] and r["play"] == 0]
    R["gear_cost"] = sum(r["total"] for r in creation_rows)
    # gear bought in play: what was actually paid when the price was entered on buying (career mode), else the book total
    R["gear_play_cost"] = sum((N(it["paid"]) if it.get("paid") not in (None, "") else r["total"])
                              for it, r in zip(ch["gear"], rows) if r["found"] and r["play"] == 1)
    R["gear_cost_by_tab"] = {}
    for r in creation_rows:
        R["gear_cost_by_tab"][r["tab"]] = R["gear_cost_by_tab"].get(r["tab"], 0) + r["total"]
    R["ware_essence"] = sum(r["ess"] for r in rows if r["found"] and r.get("tab") == "Ware")
    R["gear_init"] = sum(r["init"] for r in rows if r["found"])
    body_armor = [r["defense"] for r in rows if r["found"] and r["cat"] == "Armor" and r["name"] not in CUMULATIVE_ARMOR]
    R["armor_defense"] = ((max(body_armor) if body_armor else 0)
                          + sum(r["defense"] for r in rows if r["found"] and r["name"] in CUMULATIVE_ARMOR)
                          + sum(r["defense"] for r in rows if r["found"] and r["cat"] in ("Armor Accessory", "Melee"))
                          + sum(r["rating"] for r in rows if r["found"] and r["name"] in DR_BY_RATING))

    # ---------- section 2: priorities ----------
    gives, status = {}, {}
    magic_numeric = None
    for key, _label in PRIO_CATS:
        L = pr.get(key, "")
        p = PRIORITY.get(L)
        if key == "metatype":
            v = 1 + N(ch["pointbuy"]["metatype"]) if PB else (meta[L] if (meta and L and L in LETTERS) else None)
        elif key == "attributes":
            v = 4 + N(ch["pointbuy"]["attributes"]) if PB else (p["attr"] if p else 0)
        elif key == "skills":
            v = 12 + N(ch["pointbuy"]["skills"]) if PB else (p["skills"] if p else 0)
        elif key == "magic":
            if PB:
                v = (2 if mtype == "Aspected Magician" else 1) if awakened else 0
            else:
                v = p.get(mtype) if (p and mtype in p) else None
        else:
            v = 10000 + 20000 * N(ch["pointbuy"]["resources"]) if PB else (p["resources"] if p else 0)
        gives[key] = v
        # status
        if PB:
            if key == "magic" and mtype == "":
                s = "Pick a Magic type"
            elif key == "metatype" and not meta:
                s = "Pick a metatype"
            elif key in PB_MAX and N(ch["pointbuy"][key]) > PB_MAX[key]:
                s = f"Point Buy max {PB_MAX[key]}"
            else:
                s = "OK"
        else:
            letters = [pr.get(k, "") for k, _ in PRIO_CATS]
            if L == "":
                s = "Pick a priority"
            elif not STT and letters.count(L) > 1:
                s = "Letter used twice"
            elif key == "metatype":
                s = "Pick a metatype" if not meta else (f"Metatype not available at {L}" if v is None else "OK")
            elif key == "magic":
                s = ("Pick a Magic type" if mtype == "" else
                     (("Priority E = Mundane only" if L == "E" else "Mundane must be Priority E") if v is None else "OK"))
            else:
                s = "OK"
        if key == "magic" and mtype == "Technomancer" and meta and "Cannot have Resonance" in meta["racial"]:
            s = f"{meta['name']} can't have Resonance"          # Vazimbia (Deus ex Arcana p.152)
        status[key] = s
    R["gives"], R["prio_status"] = gives, status
    adj_avail = gives["metatype"] if isinstance(gives["metatype"], (int, float)) else 0
    magbase = gives["magic"] if isinstance(gives["magic"], (int, float)) else 0
    R["magic_priority_rating"] = magbase
    pb_cp = {k: N(ch["pointbuy"][k]) * PB_CP[k] if PB else 0 for k in PB_CP}
    pb_cp["magic"] = 10 if (PB and awakened) else 0
    R["pb_cp"] = pb_cp

    # ---------- section 3: attributes ----------
    A = {}
    n_exc = {a: 0 for a in ATTRS}
    n_imp = {a: 0 for a in ATTRS}
    n_go = go_count(ch)
    for q in pos:
        if q["name"] == "Exceptional (Attribute)" and q.get("detail") in n_exc:
            n_exc[q["detail"]] += 1
    for q in neg:
        if q["name"].startswith("Impaired") and q.get("detail") in n_imp:
            n_imp[q["detail"]] += N(q.get("level")) if q.get("level") not in (None, "", 0) else 1
    # augmentation bonuses: gear bonus attribute contains the attribute name (e.g. "Strength & Agility"), adept powers by name
    powers = []
    for pw in ch["magic"]["powers"]:
        if not pw.get("name"):
            continue
        d = POWER.get(pw["name"])
        lvl = max(1, N(pw.get("level")))
        battr = (pw.get("detail", "") if d and d["battr"] == "DETAIL" else (d["battr"] if d else "")) or ""
        powers.append({"name": pw["name"], "detail": pw.get("detail", ""), "level": N(pw.get("level")),
                       "pp_level": d["pp"] if d else 0, "pp": (d["pp"] if d else 0) * lvl, "battr": battr,
                       "bonus": (N(d["bonus"]) * lvl) if (d and battr) else 0, "init": (N(d["init"]) * lvl) if d else 0,
                       "max": d["max"] if d else 1, "src": d["src"] if d else "", "found": d is not None})
    R["powers"] = powers
    for a in ALL_ATTRS:
        x = ch["attributes"][a]
        row = {}
        if a == "Magic/Resonance":
            row["base"] = 0 if mundane else magbase
            mag_max = meta.get("magic_max", 6) if meta else 6          # Vazimbia: 8 (Deus ex Arcana p.152)
            row["meta_max"] = 0 if (mundane and not astral_talent) else mag_max
        else:
            row["base"] = 1
            row["meta_max"] = meta[a] if meta else 6
        if a in ATTRS:
            row["maxmod"] = min(1, n_exc[a]) + min(1, n_go.get(a, 0)) - n_imp[a]     # + Genetic Optimization (Body Shop p.95)
            row["eff_max"] = max(min(row["meta_max"], 2), row["meta_max"] + row["maxmod"]) if row["maxmod"] < 0 else row["meta_max"] + row["maxmod"]
        else:
            row["maxmod"] = N(x.get("maxmod"))
            row["eff_max"] = row["meta_max"] + row["maxmod"]
        row["adj"], row["pts"], row["karma"] = N(x["adj"]), (N(x["pts"]) if a in ATTRS else 0), N(x["karma"])
        row["rating"] = row["base"] + row["adj"] + row["pts"] + row["karma"]
        if manual:          # the typed rating; points and creation Karma don't count
            row["adj"] = row["pts"] = row["karma"] = 0
            row["rating"] = N(x.get("set")) if x.get("set") not in (None, "") else row["base"]
        if a in ATTRS:
            row["aug"] = (sum(r["bonus"] for r in rows if r["found"] and r["bonus_attr"] and a in r["bonus_attr"])
                          + sum(p["bonus"] for p in powers if p["battr"] == a))
            row["other"] = N(x.get("other"))
            row["augmented"] = min(row["rating"] + row["aug"] + row["other"], row["rating"] + 4)
        else:
            row["aug"], row["other"], row["augmented"] = 0, 0, row["rating"]
        row["karma_cost"] = karma_ranks(row["rating"], row["rating"] - row["karma"])
        A[a] = row
    at_max = sum(1 for a in ATTRS if A[a]["rating"] >= A[a]["eff_max"])
    for a in ALL_ATTRS:
        row = A[a]
        if manual:
            row["status"] = "Above max" if row["rating"] > row["eff_max"] else "OK"
            continue
        if a in ATTRS:
            s = ("Above max" if row["rating"] > row["eff_max"] else
                 "Only one attribute at max (p.63)" if (row["rating"] >= row["eff_max"] and at_max > 1) else
                 "Adj. pts only on special attributes" if (row["adj"] > 0 and row["meta_max"] <= 6) else "OK")
        elif a == "Edge":
            s = "Above max" if row["rating"] > row["eff_max"] else "OK"
        else:
            s = ("Mundane: no Magic" if (mundane and not astral_talent and row["adj"] + row["karma"] > 0) else
                 "Above max" if row["rating"] > row["eff_max"] else "OK")
        row["status"] = s
    R["attrs"] = A
    R["adj_used"] = sum(A[a]["adj"] for a in ALL_ATTRS)
    R["adj_avail"] = adj_avail
    R["attr_pts_used"] = sum(A[a]["pts"] for a in ATTRS)
    R["attr_pts_avail"] = gives["attributes"]
    R["attr_karma"] = sum(A[a]["karma_cost"] for a in ALL_ATTRS)
    R["attrs_at_max"] = at_max
    AV = lambda a: A[a]["augmented"]
    NV = lambda a: A[a]["rating"]

    # ---------- essence / magic after essence loss ----------
    th = N(ch["transhuman"])
    R["th_cost"], R["th_hole"] = grade_cost(th), th * 1
    R["th_ess_lost"] = max(0, round(R["ware_essence"] - R["th_hole"], 5))
    th_status = ("OK" if th == 0 else "Mundanes only" if awakened else
                 f"Hole {R['th_hole'] - R['ware_essence']:.1f} unused" if R["th_hole"] > R["ware_essence"] else "OK")
    R["th_status"] = th_status
    R["essence"] = round(6 - R["th_ess_lost"], 5)
    mag_nat = A["Magic/Resonance"]["rating"]
    ess_loss = roundup(max(0, round(6 - R["essence"], 5)))
    R["magic_after_essence"] = 0 if mag_nat == 0 else max(0, mag_nat - ess_loss)
    R["essence_status"] = "Essence at 0 = dead" if R["essence"] <= 0 else "OK"

    # ---------- section 4: active skills ----------
    S = {}
    apt = {q.get("detail") for q in pos if q["name"].startswith("Aptitude")}
    go_skills = set(go_count(ch, GO_SKILL))
    incompetent = {q.get("detail") for q in neg if q["name"].startswith("Incompetent")}
    hardwire = {}
    for it, r in zip(ch["gear"], rows):
        if it.get("name") == "Skill hardwires" and r.get("tab") == "Ware" and it.get("contents"):
            hardwire[it["contents"]] = max(hardwire.get(it["contents"], 0), N(it.get("rating")))
    for s in SKILLS:
        n = s["name"]
        x = ch["skills"][n]
        row = {"linked": s["linked"], "untrained": s["untrained"], "pts": N(x["pts"]), "karma": N(x["karma"]),
               "spec": x.get("spec", "") or "", "spec_paid": x.get("spec_paid", "") or ""}
        row["rank"] = row["pts"] + row["karma"]
        if manual:          # the typed rank
            row["pts"] = row["karma"] = 0
            row["rank"] = N(x.get("set"))
        row["attr"] = R["magic_after_essence"] if s["linked"] in ("Magic", "Resonance") else (AV(s["linked"]) if s["linked"] in A else 0)
        row["hardwire"] = hardwire.get(n, 0)
        row["recorder"] = 1 if (recorders.get(n) and s["linked"] in PHYSICAL) else 0
        row["eff_rank"] = max(row["rank"] + row["recorder"], row["hardwire"])
        row["pool"] = (row["eff_rank"] + row["attr"]) if row["eff_rank"] > 0 else (max(0, row["attr"] - 1) if s["untrained"] else 0)
        row["pool_spec"] = row["pool"] + 2 if (row["spec"] and row["rank"] > 0) else None
        row["karma_cost"] = 0 if manual else karma_ranks(row["rank"], row["pts"]) + (5 if (row["spec"] and row["spec_paid"] == "Karma") else 0)
        row["max"] = 6 + (n in apt) + (n in go_skills)            # +1 Aptitude (Core p.71), +1 Genetic Optimization (Body Shop p.95)
        row["incompetent"] = n in incompetent
        aug = []
        if n in apt: aug.append("Aptitude (+1 max)")
        if n in go_skills: aug.append("Gen. optimization (+1 max)")
        if row["incompetent"]: aug.append("Incompetent")
        if row["hardwire"] > 0: aug.append(f"Hardwire {row['hardwire']}")
        if row["recorder"] > 0: aug.append("Reflex rec. +1")
        row["augmented_by"] = ", ".join(aug)
        S[n] = row
    sk_at_max = sum(1 for n in S if S[n]["rank"] >= S[n]["max"])
    for s in SKILLS:
        row = S[s["name"]]
        F_ = row["rank"]
        st = ("Incompetent: can't have ranks" if (F_ > 0 and row["incompetent"]) else
              "Above max rank" if F_ > row["max"] + (3 if manual else 0) else          # manual: the in-play cap, max + 3
              "Only one skill at max (p.65)" if (F_ >= row["max"] and sk_at_max > 1 and not manual) else
              "Choose how spec is paid" if (row["spec"] and not row["spec_paid"] and not manual) else
              "Spec needs a rank" if (row["spec"] and F_ == 0) else
              "Needs a magician" if (F_ > 0 and s["req"] == "MAG" and mtype not in MAGICIANS) else
              "Needs astral access" if (F_ > 0 and s["req"] == "AST" and mtype not in ASTRAL and not astral_skill_ok) else
              "Needs a technomancer" if (F_ > 0 and s["req"] == "RES" and mtype != "Technomancer") else "OK")
        row["status"] = st
    R["skills"] = S
    R["skill_pts_used"] = sum(S[n]["pts"] for n in S) + sum(1 for n in S if S[n]["spec_paid"] == "Points")
    R["skill_pts_avail"] = gives["skills"]
    R["skill_karma"] = sum(S[n]["karma_cost"] for n in S)
    R["skills_at_max"] = sk_at_max

    # ---------- section 5: knowledge ----------
    kn = [k for k in ch["knowledge"] if k.get("name")]
    R["know_free"] = NV("Logic")
    R["know_used"] = sum(KNOWLEDGE_PICKS.get(k.get("type"), 0) for k in kn)
    R["know_karma"] = 0 if manual else max(0, R["know_used"] - R["know_free"]) * 3
    # complete: one native language (free, Core p.67), every row has a name and a type, all free picks used
    R["know_status"] = ("No native language" if not manual and not any(k.get("type") == "Native Language" for k in kn) else
                        "Only 1 native" if sum(1 for k in ch["knowledge"] if k.get("type") == "Native Language") > 1 else
                        "Each row needs a name and a type" if any(bool(k.get("name")) != bool(k.get("type")) for k in ch["knowledge"]) else
                        f"Unspent {fmt_num(R['know_free'] - R['know_used'])} free" if (R["know_used"] < R["know_free"] and not manual) else "OK")

    # ---------- section 6: qualities ----------
    racial = []
    if meta:
        for t in meta["racial_list"]:
            q = QUALITY.get(t["name"])
            racial.append({"name": t["name"], "detail": t["detail"], "level": t["level"],
                           "type": q["type"] if q else "Racial trait",
                           "page": (f"{q['src']} p.{q['page']}" if q else (f'{meta["src"]} p.{meta.get("page", "")}')),
                           "effect": (q["effect"] if q else "Racial trait of this metatype (see its description).")})
    # racial qualities with a level below the quality's max (Built Tough: ork 1, troll 2; max 4, Core p.71) can be raised with
    # Karma: the bought levels go in a positive quality row of the same name, and racial + bought may not pass the max
    RL = {t["name"]: N(t["level"]) for t in (meta["racial_list"] if meta else [])
          if N(t["level"]) > 0 and t["name"] in QUALITY and QUALITY[t["name"]]["max"] > N(t["level"])}
    for t in racial:
        if t["name"] in RL:
            mx_ = QUALITY[t["name"]]["max"]
            bought = sum(max(1, N(q.get("level"))) for q in pos if q["name"] == t["name"])
            t.update(raise_max=mx_, bought=bought, karma_per_level=QUALITY[t["name"]]["karma"])
    R["racial"] = racial
    R["racial_levels"] = RL

    def qrow(q, want, block):
        d = QUALITY.get(q["name"])
        typ = d["type"] if d else "Unknown"
        kpl = d["karma"] if d else 0
        lvl = max(1, N(q.get("level")))
        ov = q.get("override")
        total = N(ov) if ov not in (None, "") else kpl * lvl
        mx = d["max"] if d else 1
        n, det = q["name"], q.get("detail", "") or ""
        if typ == "Unknown":
            st = "Not in list"
        elif typ != want:
            st = f"Belongs in {'negative' if want == 'Positive' else 'positive'} block"
        elif n in ASTRAL_TALENTS and mtype not in ("", "Mundane"):
            st = "Mundane only (Deus ex Arcana p.116)"
        elif n in ("Incompetent (Skill)", "Aptitude (Skill)") and det not in SKILL:
            st = "Put a skill name in Detail"
        elif n == "Incompetent (Skill)" and det in ("Sorcery", "Conjuring", "Enchanting") and mtype in ("", "Mundane", "Technomancer"):
            st = "Needs a Magic rating for that skill"
        elif n == "Incompetent (Skill)" and det == "Tasking" and mtype != "Technomancer":
            st = "Needs Resonance for Tasking"
        elif n == "Incompetent (Skill)" and sum(1 for x in neg if x["name"] == n) > 1:
            st = "Only once"
        elif n == "Defective Attribute" and det not in ("Data Processing", "Firewall"):
            st = "Put Data Processing or Firewall in Detail"
        elif n == "Defective Attribute" and sum(1 for x in neg if x["name"] == n) > 1:
            st = "Only once"
        elif n in ("Exceptional (Attribute)", "Impaired (Attribute)", "Impaired") and det not in ATTRS:
            st = "Put a Physical/Mental attribute in Detail"
        elif lvl > mx:
            st = f"Max level {mx}"
        elif want == "Positive" and n == "Built Tough" and RL.get(n) and lvl + RL[n] > mx:
            st = f"Max level {fmt_num(mx)} incl. {fmt_num(RL[n])} racial"
        elif sum(1 for x in pos + neg if x["name"] == n and (x.get("detail", "") or "") == det) > 1:
            st = "Listed twice"
        else:
            st = "OK"
        play = bool(q.get("in_play"))          # taken in career mode: paid on the Karma log (Core p.69), not creation Karma
        return {"name": n, "detail": det, "level": N(q.get("level")), "type": typ, "karma_per_level": kpl, "override": ov, "in_play": play,
                "cost": total if (typ == "Positive" and not play) else 0, "bonus": total if (typ == "Negative" and not play) else 0, "status": st,
                "page": f"{d['src']} p.{d['page']}" if d else "", "effect": d["effect"] if d else "", "note": d["note"] if d else ""}
    R["positive"] = [qrow(q, "Positive", "pos") for q in pos]
    R["negative"] = [qrow(q, "Negative", "neg") for q in neg]
    R["qual_count"] = sum(1 for q in pos + neg if not q.get("in_play"))          # the creation limit counts creation qualities
    R["qual_cost"] = sum(q["cost"] for q in R["positive"])
    R["qual_bonus"] = sum(q["bonus"] for q in R["negative"])

    # ---------- section 7: contacts ----------
    cons = []
    for c in ch["contacts"]:          # every row counts its points, named or not (like the spreadsheet)
        pts = N(c.get("connection")) + N(c.get("loyalty"))
        # creation limits (Charisma x 6 points, ratings up to Charisma) don't apply in play: contacts are earned and improved
        st = "" if not c.get("name") else ("Rating above Charisma" if (max(N(c.get("connection")), N(c.get("loyalty"))) > NV("Charisma")
                                                                     and not ch["career"]["finished"]) else "OK")
        cons.append({**c, "points": pts, "status": st})
    R["contacts"] = cons
    R["contact_pts"] = sum(c["points"] for c in cons)
    R["contact_avail"] = NV("Charisma") * 6

    # ---------- section 8: martial arts ----------
    mas = []
    for m in ch["martial_arts"]:
        if not m.get("style"):
            continue
        d = MARTIAL.get(m["style"])
        mas.append({**m, "categories": d["categories"] if d else "?", "signature": d["signature"] if d else "?",
                    "karma": DATA["ma_style_karma"] + DATA["ma_tech_karma"] * N(m.get("extra"))})
    R["martial_arts"] = mas
    R["ma_karma"] = sum(m["karma"] for m in mas)

    # ---------- section 10: initiation / submersion ----------
    ig = N(ch["initiation"])
    R["init_cost"] = grade_cost(ig)
    R["init_kind"] = "Submersion" if mtype == "Technomancer" else ("—" if mundane else "Initiation")
    R["init_status"] = ("OK" if ig == 0 else "Mundanes can't" if R["init_kind"] == "—" else
                        ("Grade above " + ("Resonance" if R["init_kind"] == "Submersion" else "Magic")) if ig > mag_nat else "OK")

    # ---------- Magic tab ----------
    mg = ch["magic"]
    pb_pp, pb_picks, mystic_pp = N(mg["pb_pp"]), N(mg["pb_picks"]), N(mg["mystic_pp"])
    spells = [s for s in mg["spells"] if s]
    forms = [f for f in mg["forms"] if f]
    R["spells"] = [{"name": s, **(SPELL.get(s) or {"category": "?"})} for s in spells]
    R["forms"] = [{"name": f, **(FORM.get(f) or {"fade": "?", "duration": "?"})} for f in forms]
    R["magic_cp"] = (pb_pp * (8 if mtype == "Mystic Adept" else 4) + pb_picks * 2) if PB else 0
    R["magic_karma"] = 5 * max(0, len(spells) + len(forms) - pb_picks) if PB else 0
    if PB:
        sp_allowed = (mag_nat * 2 if mtype in ("Full Magician", "Aspected Magician") else
                      max(0, mag_nat - pb_pp) * 2 if mtype == "Mystic Adept" else 0)
        pp_allowed = pb_pp if mtype in ("Adept", "Mystic Adept") else 0
    else:
        sp_allowed = (magbase * 2 if mtype in ("Full Magician", "Aspected Magician") else
                      max(0, magbase - ess_loss - mystic_pp) * 2 if mtype == "Mystic Adept" else 0)
        pp_allowed = (R["magic_after_essence"] if mtype == "Adept" else
                      min(mystic_pp, R["magic_after_essence"]) if mtype == "Mystic Adept" else 0)
    cf_allowed = ((mag_nat if PB else magbase) * 2) if mtype == "Technomancer" else 0
    pp_used = sum(p["pp"] for p in powers)
    R.update(spells_allowed=sp_allowed, spells_chosen=len(spells), pp_allowed=pp_allowed, pp_used=pp_used,
             forms_allowed=cf_allowed, forms_chosen=len(forms), power_init=sum(p["init"] for p in powers))
    R["magic_status"] = ("Too many spells" if len(spells) > sp_allowed else
                         "Too many power points" if pp_used > pp_allowed + 0.0001 else
                         "Too many complex forms" if len(forms) > cf_allowed else
                         "Mystic PP > Magic" if (not PB and mtype == "Mystic Adept" and mystic_pp > magbase) else
                         "PP bought > Magic" if (PB and pb_pp > mag_nat) else
                         "More CP picks than spells/forms chosen" if (PB and pb_picks > len(spells) + len(forms)) else "OK")
    for p in powers:
        p["status"] = ("Not in list" if not p["found"] else
                       f"Max level {p['max']}" if max(1, p["level"]) > N(p["max"]) else
                       "Pick the attribute in Detail" if (POWER[p["name"]]["battr"] == "DETAIL" and p["detail"] not in ATTRS) else "OK")
    tradition = mg.get("tradition", "")
    R["drain_pool"] = (AV("Willpower") + (AV("Logic") if "(Logic)" in tradition else AV("Charisma"))) if tradition else None
    R["fading_pool"] = AV("Willpower") + AV("Logic") if mtype == "Technomancer" else None

    # ---------- method total (needs Magic CP) ----------
    if STT:
        tot = sum(STT_COST.get(pr.get(k, ""), 0) for k, _ in PRIO_CATS)
        R["method_total"] = f"{tot} pts"
        R["method_status"] = "OK" if tot == 10 else "Sum-to-Ten must total 10"
    elif PB:
        tot = sum(pb_cp.values()) + R["magic_cp"]
        R["method_total"] = f"{tot} CP"
        R["method_status"] = "OK" if tot == 100 else ("Over 100 CP" if tot > 100 else f"Unspent CP: {100 - tot}")
    else:
        R["method_total"], R["method_status"] = "—", "OK"
    R["cp_total"] = sum(pb_cp.values()) + R["magic_cp"]

    # ---------- Karma ----------
    in_debt = any(q["name"] == "In Debt" for q in neg)
    k2n = N(ch["karma_to_nuyen"])
    R["karma"] = {
        "start": ((100 if ch.get("prime_karma") in (None, "") else N(ch["prime_karma"])) if ch.get("prime") else 50),   # Core p.63, p.66
        "neg_bonus": R["qual_bonus"], "pos_cost": R["qual_cost"], "attributes": R["attr_karma"],
        "skills": R["skill_karma"], "knowledge": R["know_karma"],
        "other_costs": (meta["karma"] if meta else 0) + R["ma_karma"] + R["magic_karma"] + R["th_cost"] + R["init_cost"],
        "to_nuyen": k2n, "other": N(ch["other_karma"]),
    }
    K = R["karma"]
    K["remaining"] = (K["start"] + K["neg_bonus"] - K["pos_cost"] - K["attributes"] - K["skills"] - K["knowledge"]
                      - K["other_costs"] - K["to_nuyen"] - K["other"])
    R["karma_status"] = "Overspent" if K["remaining"] < 0 else ("Max 5 left over" if K["remaining"] > 5 else "OK")
    if manual:
        K["remaining"], R["karma_status"] = N(ch.get("manual_karma")), "OK"

    # ---------- Nuyen ----------
    life = LIFESTYLE.get(ch["lifestyle"], 0) * N(ch["months"])
    R["karma_nuyen_rate"] = 5000 if in_debt else 2000                       # Core p.66 (In Debt: 5,000¥)
    R["nuyen"] = {"resources": gives["resources"], "from_karma": k2n * R["karma_nuyen_rate"], "gear": R["gear_cost"], "lifestyle": life}
    NU = R["nuyen"]
    NU["remaining"] = NU["resources"] + NU["from_karma"] - NU["gear"] - NU["lifestyle"]
    R["nuyen_status"] = "Overspent" if NU["remaining"] < 0 else ("Max 5,000¥ left over" if NU["remaining"] > 5000 else "OK")
    if manual:
        NU["remaining"], R["nuyen_status"] = N(ch.get("manual_nuyen")), "OK"

    # ---------- derived stats (p.67-68) ----------
    def lvl_sum(qs, name):
        return sum(N(q.get("level")) for q in qs if q["name"] == name) + sum(1 for q in qs if q["name"] == name and q.get("level") in (None, "", 0))
    bt = (meta["built_tough"] if meta else 0) + lvl_sum(pos, "Built Tough")
    dermal_deposits = ("Dermal Deposits" in (meta["racial"] if meta else "")) or any(q["name"] == "Dermal Deposits" for q in pos)
    defective = next((q.get("detail", "") for q in neg if q["name"] == "Defective Attribute"), None)
    R["derived"] = {
        "Initiative": f"{AV('Reaction') + AV('Intuition')} + {1 + R['gear_init'] + R['power_init']}D6",
        "Defense Rating (Body + armor)": AV("Body") + R["armor_defense"] + (1 if dermal_deposits else 0),
        "Attack Rating, unarmed": AV("Reaction") + AV("Strength"),
        "Composure (WIL+CHA)": AV("Willpower") + AV("Charisma"),
        "Judge Intentions (WIL+INT)": AV("Willpower") + AV("Intuition"),
        "Memory (LOG+INT)": AV("Logic") + AV("Intuition"),
        "Lift/Carry (BOD+WIL)": AV("Body") + AV("Willpower"),
        "Physical boxes": 8 + roundup(AV("Body") / 2) + bt,
        "Stun boxes": 8 + roundup(AV("Willpower") / 2) - sum(1 for q in neg if q["name"] == "Glass Jaw"),
        "Overflow boxes": 2 * AV("Body") + 2 * lvl_sum(pos, "Will to Live"),
        "Matrix attribute restriction": (f"{defective} can't be boosted (Defective Attribute)" if defective is not None else "—"),
    }
    R["derived_how"] = derived_how(R, A, pos, neg, meta, bt, dermal_deposits, defective)

    # ---------- Missions (Missions Guide v2.4 p.11): creation limits, ignored once creation is finished ----------
    ms = [("Initiation grade", 1, ig if R["init_kind"] == "Initiation" else 0),
          ("Submersion grade", 2, ig if R["init_kind"] == "Submersion" else 0),
          ("Transhumanism grade", 1, th),
          ("Magic / Resonance rating", 6, mag_nat),
          ("Karma carried into play", 5, max(0, K["remaining"]))]
    R["missions"] = [{"limit": t, "max": mx, "value": v, "status": ("—" if not ch["missions"] or ch["career"]["finished"] or ch.get("manual") else "Over Missions max" if v > mx else "OK")}
                     for t, mx, v in ms]

    # ---------- validation (Build!P38) ----------
    def over(used, avail):
        return f"Overspent {fmt_num(used)}/{fmt_num(avail)}" if used > avail else (f"Unspent {fmt_num(avail - used)}" if used < avail else "OK")
    prio_ok = all(v == "OK" for v in status.values()) and R["method_status"] == "OK"
    gear_bad = [r for r in rows if r["status"] not in ("OK", "")]
    qual_bad = [q for q in R["positive"] + R["negative"] if q["status"] != "OK"]
    checks = [
        ("Priorities / creation method", "OK" if prio_ok else "See Priorities"),
        ("Adjustment points", over(R["adj_used"], adj_avail)),
        ("Attribute points", over(R["attr_pts_used"], gives["attributes"])),
        ("Attribute rows", "OK" if all(A[a]["status"] == "OK" for a in ALL_ATTRS) else "See Attributes"),
        ("One attribute at max", f"{at_max} at max" if at_max > 1 else "OK"),
        ("Skill points", over(R["skill_pts_used"], gives["skills"])),
        ("Skill rows", "OK" if all(S[n]["status"] == "OK" for n in S) else "See Skills"),
        ("One skill at max", f"{sk_at_max} skills at max" if sk_at_max > 1 else "OK"),
        ("Specializations (Point Buy: max 1)", "Point Buy allows 1 specialization" if (PB and sum(1 for n in S if S[n]["spec"]) > 1) else "OK"),
        ("Knowledge skills", R["know_status"]),
        ("Qualities (max 6)", f"{R['qual_count']} qualities" if R["qual_count"] > 6 else "OK"),
        ("Quality rows", "OK" if not qual_bad else "See Qualities"),
        ("Net quality bonus ≤ 20", f"Net bonus {fmt_num(R['qual_bonus'] - R['qual_cost'])}" if R["qual_bonus"] - R["qual_cost"] > 20 else "OK"),
        ("Contacts", "OK" if ch["career"]["finished"] else (f"Overspent {R['contact_pts']}/{R['contact_avail']}" if R["contact_pts"] > R["contact_avail"] else
                      "OK" if all(c["status"] in ("OK", "") for c in cons) else "See Contacts")),
        ("Karma", R["karma_status"]),
        ("Nuyen", R["nuyen_status"]),
        ("Essence", R["essence_status"]),
        ("Gear", "OK" if not gear_bad else "See Gear"),
        ("Spells / powers / forms", R["magic_status"] if R["magic_status"] != "OK" else
            ("See Adept powers" if any(p["status"] != "OK" for p in powers) else "OK")),
        ("Transhumanism", "OK" if th_status.startswith("Hole") else th_status),
        ("Initiation / submersion", R["init_status"]),
        ("Missions limits (if Missions play)", "See Missions" if any(m["status"].startswith("Over") for m in R["missions"]) else "OK"),
    ]
    if ch["career"]["finished"] and ch["career"].get("carry_karma") not in (None, ""):
        # career mode with the carry-over fixed (app): the creation budget and the creation-only quality limits no longer apply
        checks = [(t, "OK" if t in ("Karma", "Nuyen", "Qualities (max 6)", "Net quality bonus ≤ 20") else v) for t, v in checks]
    if manual:          # creation budgets and limits don't apply (same list and order: pages look checks up by position)
        skip = {"Priorities / creation method", "Adjustment points", "Attribute points", "One attribute at max", "Skill points",
                "One skill at max", "Specializations (Point Buy: max 1)", "Qualities (max 6)", "Net quality bonus ≤ 20", "Contacts",
                "Karma", "Nuyen", "Spells / powers / forms"}
        checks = [(t, "OK" if t in skip else v) for t, v in checks]
    R["checks"] = checks
    R["legal"] = all(v == "OK" for _, v in checks)

    # ---------- career (Core p.68-69) ----------
    R["career"] = career(ch, R)
    return R


# ----------------------------------------------------------------------------------------------------------------------
LEFTOVER_STATUSES = ("Max 5 left over", "Max 5,000¥ left over")      # Karma / nuyen kept above the creation limit (Core p.66, p.68)


def finish_check(ch, R, convert=0):
    """Finishing creation: (blocking issues, losses). Every failed check blocks except Karma or nuyen left over above what
    may be kept, which is lost instead (Core p.66: max 5 Karma; p.68: max 5,000¥); for Missions play that also covers the
    'Karma carried into play' limit. Overspending still blocks. convert: Karma to turn into nuyen first (p.66); negative
    turns earlier converted nuyen back into Karma (at most what was converted)."""
    blockers, losses = [], []
    K = R["karma"]["remaining"] - convert
    NU = R["nuyen"]["remaining"] + convert * R.get("karma_nuyen_rate", 2000)
    for t, st in R["checks"]:
        if t in ("Karma", "Nuyen") and not R.get("manual"):         # judged after any conversion: only overspending blocks
            left = K if t == "Karma" else NU
            if left < 0:
                blockers.append((t, f"Overspent by {fmt_num(-left)}" if t == "Karma" else f"Overspent by {-left:,.0f}¥"))
            continue
        if st == "OK":
            continue
        if t == "Missions limits (if Missions play)" and all(m["status"] == "OK" or m["status"] == "—" or m["limit"] == "Karma carried into play"
                                                            for m in R["missions"]):
            continue
        blockers.append((t, st))
    if not R.get("manual"):
        if K > 5:
            losses.append(f"{fmt_num(K - 5)} Karma (only 5 of the {fmt_num(K)} left can be kept)")
        if NU > 5000:
            losses.append(f"{NU - 5000:,.0f}¥ (only 5,000¥ of the {NU:,.0f}¥ left can be kept)")
    return blockers, losses


# ---------- career mode: how far the up arrows may go (down is never allowed in career mode) ----------
def career_raise(ch, R, kind, name):
    """(current, highest affordable value, hover text) for raising an attribute or active skill in career mode with Karma
    (Core p.68: 5 x each new rank; the Karma log records it). Caps: attribute max (Magic: + initiation grade), skill max + 3."""
    C = R["career"]
    avail = C["karma"]["available"]
    if kind == "Attribute":
        cur = C["attrs"][name]["current"]
        cap = R["attrs"][name]["eff_max"] + (C["initiation"] if name == "Magic/Resonance" else 0)
        why = None
    else:
        cur = C["skills"][name]["current"]
        S = R["skills"][name]
        cap = S["max"] + 3
        req, mt = SKILL[name]["req"], ch["magic_type"]
        why = ("Incompetent: can't have ranks" if S["incompetent"] else
               "Needs a magician" if req == "MAG" and mt not in MAGICIANS else
               "Needs astral access" if req == "AST" and mt not in ASTRAL and not R["astral_skill_ok"] else
               "Needs a technomancer" if req == "RES" and mt != "Technomancer" else None)
        if why:
            cap = cur
    top = cur
    while top < cap and karma_ranks(top + 1, cur) <= avail:
        top += 1
    if why:
        tip = f"Can't be raised: {why}"
    elif cur >= cap:
        tip = f"At its maximum ({fmt_num(cap)})"
    else:
        step = 5 * (cur + 1)
        tip = (f"Up: {fmt_num(cur + 1)} costs {fmt_num(step)} Karma ({fmt_num(avail)} available)"
               + ("" if top > cur else " - not enough Karma") + ". Down isn't allowed in career mode.")
    return cur, top, tip


def career_quality_limits(ch, R, key, i):
    """Career mode: (lowest, highest, hover text) for the level of quality row i in ch[key] (Core p.69): a positive quality's
    level only goes up, at 2 x its Karma per level; a negative one goes down at 2 x its bonus per level bought off, or up
    for free (earned in play)."""
    q = ch[key][i]
    d = QUALITY.get(q["name"])
    lvl = max(1, N(q.get("level")))
    if not d:
        return lvl, lvl, ""
    mx, k = int(d["max"]), d["karma"]
    if key == "positive":
        mx -= int(R.get("racial_levels", {}).get(q["name"], 0))          # racial levels count toward the max (e.g. ork Built Tough 1)
    avail = R["career"]["karma"]["available"]
    step = 2 * k
    if key == "positive":
        hi = lvl
        while hi < mx and step * (hi + 1 - lvl) <= avail:
            hi += 1
        tip = (f"At its maximum level ({mx})" if lvl >= mx else
               f"Up: level {lvl + 1} costs {fmt_num(step)} Karma (2 x {fmt_num(k)}, Core p.69; {fmt_num(avail)} available)"
               + ("" if hi > lvl else " - not enough Karma") + ". Down isn't allowed in career mode.")
        return lvl, hi, tip
    lo = lvl
    while lo > 1 and step * (lvl - (lo - 1)) <= avail:
        lo -= 1
    tip = ((f"Down: buying off a level costs {fmt_num(step)} Karma (2 x {fmt_num(k)}, Core p.69; {fmt_num(avail)} available)"
            + ("" if lo < lvl else " - not enough Karma") if lvl > 1 else "Remove it (✕) to buy it off")
           + (". Up: earned in play, no Karma." if lvl < mx else "."))
    return lo, mx, tip


TH_MAX = 99          # transhumanism has no maximum in the book (Companion p.146); only a technical box limit


def derived_how(R, A, pos, neg, meta, bt, dermal_deposits, defective):
    """Hover text for each derived stat (Core p.67; condition monitors p.38, Overflow p.121): the formula with this character's numbers."""
    def at(a):
        row = A[a]
        extra = row["augmented"] - row["rating"]
        return f"{a} {fmt_num(row['augmented'])}" + (f" (rating {fmt_num(row['rating'])} + {fmt_num(extra)} augmented)" if extra else "")
    def plus(*parts):
        return " + ".join(p for p in parts if p)
    D, out = R["derived"], {}
    found = [r for r in R["gear"] if r["found"]]
    # Initiative (Core p.67): Reaction + Intuition + 1D6, plus dice from ware / powers
    dice = [f"{fmt_num(r['init'])}D6 {r['name']}" for r in found if r["init"]]
    if R["power_init"]:
        dice.append(f"{fmt_num(R['power_init'])}D6 adept powers")
    out["Initiative"] = (f"Reaction + Intuition + 1D6 (Core p.67)\n{at('Reaction')} + {at('Intuition')} = "
                         f"{fmt_num(A['Reaction']['augmented'] + A['Intuition']['augmented'])}\nDice: 1D6 base" + "".join(f" + {d}" for d in dice))
    # Defense Rating (Core p.67, p.266): Body + best body armor (doesn't stack) + cumulative armor + accessories / shields + DR by rating
    body = [r for r in found if r["cat"] == "Armor" and r["name"] not in CUMULATIVE_ARMOR]
    best = max(body, key=lambda r: r["defense"]) if body else None
    lines = [at("Body")]
    if best:
        lines.append(f"{best['name']} +{fmt_num(best['defense'])} (best body armor; armor doesn't stack, Core p.266)")
        for r in body:
            if r is not best and r["defense"]:
                lines.append(f"{r['name']} +{fmt_num(r['defense'])}: not counted (only the best body armor)")
    for r in found:
        if r["name"] in CUMULATIVE_ARMOR and r["defense"]:
            lines.append(f"{r['name']} +{fmt_num(r['defense'])} (adds to body armor)")
        elif r["cat"] in ("Armor Accessory", "Melee") and r["defense"]:
            lines.append(f"{r['name']} +{fmt_num(r['defense'])}")
        elif r["name"] in DR_BY_RATING and r["rating"]:
            lines.append(f"{r['name']} +{fmt_num(r['rating'])} (its Rating)")
    if dermal_deposits:
        lines.append("Dermal Deposits +1")
    out["Defense Rating (Body + armor)"] = "Body + armor (Core p.67)\n" + "\n".join(lines) + f"\n= {fmt_num(D['Defense Rating (Body + armor)'])}"
    for k, a1, a2, pg in (("Attack Rating, unarmed", "Reaction", "Strength", "Core p.67"), ("Composure (WIL+CHA)", "Willpower", "Charisma", "Core p.67"),
                          ("Judge Intentions (WIL+INT)", "Willpower", "Intuition", "Core p.67"), ("Memory (LOG+INT)", "Logic", "Intuition", "Core p.67"),
                          ("Lift/Carry (BOD+WIL)", "Body", "Willpower", "Core p.67")):
        out[k] = f"{a1} + {a2} ({pg})\n{at(a1)} + {at(a2)} = {fmt_num(D[k])}"
    bt_meta = meta["built_tough"] if meta else 0
    out["Physical boxes"] = (f"8 + Body ÷ 2, rounded up (Core p.38)\n8 + {fmt_num(roundup(A['Body']['augmented'] / 2))} "
                             f"({at('Body')} ÷ 2)" + (f" + {fmt_num(bt_meta)} metatype Built Tough" if bt_meta else "")
                             + (f" + {fmt_num(bt - bt_meta)} Built Tough quality" if bt - bt_meta else "") + f" = {fmt_num(D['Physical boxes'])}")
    gj = sum(1 for q in neg if q["name"] == "Glass Jaw")
    out["Stun boxes"] = (f"8 + Willpower ÷ 2, rounded up (Core p.38)\n8 + {fmt_num(roundup(A['Willpower']['augmented'] / 2))} "
                         f"({at('Willpower')} ÷ 2)" + (f" − {gj} Glass Jaw" if gj else "") + f" = {fmt_num(D['Stun boxes'])}")
    wtl = D["Overflow boxes"] - 2 * A["Body"]["augmented"]
    out["Overflow boxes"] = (f"Body × 2 (Core p.121)\n{at('Body')} × 2"
                             + (f" + {fmt_num(wtl)} Will to Live (2 per level)" if wtl else "") + f" = {fmt_num(D['Overflow boxes'])}")
    out["Matrix attribute restriction"] = ("Defective Attribute: that Matrix attribute can't be boosted" if defective is not None
                                           else "No Defective Attribute quality")
    return out


def career_grade_limits(ch, R, which):
    """Career mode: (current grade, highest affordable grade, hover text) for "transhuman" (Companion p.146: mundanes only)
    or "initiation" (initiation / submersion, Core p.70, p.195: not above Magic / Resonance). Grade g costs 10 + g Karma."""
    C = R["career"]
    avail = C["karma"]["available"]
    if which == "transhuman":
        cur, label, why = C["transhuman"], "Transhumanism grade", ("Mundanes only" if ch["magic_type"] not in ("", "Mundane") else None)
        cap = TH_MAX          # no book maximum (Companion p.146); TH_MAX is only the box limit
    else:
        cur = C["initiation"]
        label = "Submersion grade" if R["init_kind"] == "Submersion" else "Initiate grade"
        why = "Needs Magic or Resonance" if R["init_kind"] == "—" else None
        cap = C["attrs"]["Magic/Resonance"]["current"]
        if not why and cur >= cap:
            why = f"Can't go above {'Resonance' if R['init_kind'] == 'Submersion' else 'Magic'} ({fmt_num(cap)})"
    if why:
        return cur, cur, f"Can't be raised: {why}"
    top = cur
    while top < cap and grade_cost(top + 1) - grade_cost(cur) <= avail:
        top += 1
    step = grade_cost(cur + 1) - grade_cost(cur)
    tip = (f"At its maximum ({fmt_num(cap)})" if cur >= cap else
           f"Up: {label.lower()} {fmt_num(cur + 1)} costs {fmt_num(step)} Karma (10 + grade; {fmt_num(avail)} available)"
           + ("" if top > cur else " - not enough Karma") + ". Down isn't allowed in career mode.")
    return cur, top, tip


def career_spec_options(ch, R, n):
    """Career mode: the next specialization step allowed for skill n (Core p.69, p.92): ("Specialization" | "Expertise" |
    None, hover text). One specialization first; with rank 5+ it can become the expertise; then one more specialization.
    5 Karma each."""
    C = R["career"]
    cs, avail = C["skills"][n], C["karma"]["available"]
    if cs["current"] <= 0:
        return None, "Needs a rank in the skill first"
    if cs["expertise"] and cs["spec"]:
        return None, f"Has an expertise ({cs['expertise']}) and a specialization ({cs['spec']}): the most a skill can have (p.92)"
    if cs["expertise"]:
        step, txt = "Specialization", f"Buy a second specialization (+2 dice): 5 Karma ({fmt_num(avail)} available). It can't become an expertise."
    elif not cs["spec"]:
        step, txt = "Specialization", f"Buy a specialization (+2 dice): 5 Karma ({fmt_num(avail)} available)"
    elif cs["current"] < 5:
        return None, f"Turning {cs['spec']} into an expertise needs rank 5 (p.69); rank is {fmt_num(cs['current'])}"
    else:
        step, txt = "Expertise", f"Turn {cs['spec']} into an expertise (+3 dice): 5 Karma ({fmt_num(avail)} available)"
    if avail < 5:
        return None, txt + " - not enough Karma"
    return step, txt


def career_gear_limits(ch, R, i):
    """In career mode: {"qty": (min, max, tip), "rating": (min, max, tip)} for gear row i. Gear bought at creation is
    locked; gear bought in play can only go up, as far as the nuyen balance pays for (one unit / one Rating step at a time)."""
    item, row = ch["gear"][i], R["gear"][i]
    g = GEAR.get(item.get("name", ""))
    qty, rating = (N(item.get("qty")) or 1), N(item.get("rating"))
    if not g or not item.get("in_play"):
        lock = "Bought at creation: locked in career mode. Add a new row to buy more in play."
        return {"qty": (qty, qty, lock), "rating": (rating, rating, lock)}
    bal = R["career"]["nuyen"]["balance"]
    unit = row["unit"]
    q_top = qty + (int(bal // unit) if unit > 0 else 0)
    q_tip = (f"Up: one more costs {unit:,.0f}¥ ({bal:,.0f}¥ available)" + ("" if q_top > qty else " - not enough nuyen")
             + ". Down isn't allowed in career mode.")
    mult = GRADE.get(item.get("grade") or "Standard", GRADE["Standard"])["cost"] if g["cat"] in WARE_CATS else 1
    step = N(g["cost_r"]) * mult * qty
    rmax = N(g["rmax"])
    r_top = rating
    while r_top < rmax and step * (r_top + 1 - rating) <= bal:
        r_top += 1
    if not rmax:
        r_tip = "No rating"
    elif rating >= rmax:
        r_tip = f"At its maximum Rating ({fmt_num(rmax)})"
    else:
        r_tip = (f"Up: Rating {fmt_num(rating + 1)} costs {step:,.0f}¥ more ({bal:,.0f}¥ available)" + ("" if r_top > rating else " - not enough nuyen")
                 + ". Down isn't allowed in career mode.")
    return {"qty": (qty, max(qty, q_top), q_tip), "rating": (rating, r_top, r_tip)}


def freeze_carry(ch, R):
    """Record the Karma and nuyen carried into play (call when creation is finished, and for career files that predate this):
    afterwards removing creation gear or other build edits don't hand back money or Karma."""
    cr = ch["career"]
    if cr["finished"] and cr.get("carry_karma") in (None, ""):
        cr["carry_karma"] = R["career"]["karma"]["carried"]
        cr["carry_nuyen"] = R["career"]["nuyen"]["carried"]
        return True
    return False


def conversion_range(ch, R):
    """Karma -> nuyen conversion the finish dialog allows: back (negative) up to the Karma converted earlier, forward up to
    the Karma left. (0, 0) for manual entry."""
    if R.get("manual"):
        return 0, 0
    return -int(N(ch.get("karma_to_nuyen"))), max(0, int(R["karma"]["remaining"]))


def conversion_outcome(ch, R, c):
    """(blocked, value lost in nuyen with each lost Karma counted at the conversion rate, Karma lost, nuyen lost) after
    converting c Karma to nuyen (negative: back)."""
    rate = R.get("karma_nuyen_rate", 2000)
    b, _ = finish_check(ch, R, c)
    K, NU = R["karma"]["remaining"] - c, R["nuyen"]["remaining"] + c * rate
    kl, nl = max(0, K - 5), max(0, NU - 5000)
    return bool(b), kl * rate + nl, kl, nl


def best_conversion(ch, R):
    """The conversion with no blockers and the least lost (Karma valued at the conversion rate); ties: the smallest change."""
    lo, hi = conversion_range(ch, R)
    return min(range(lo, hi + 1), key=lambda c: conversion_outcome(ch, R, c)[:2] + (abs(c),))


# ----------------------------------------------------------------------------------------------------------------------
def career(ch, R):
    cr = ch["career"]
    fin = bool(cr["finished"])
    A, S = R["attrs"], R["skills"]
    out = {"finished": fin}
    out["status"] = "Still in character creation" if not fin else ("Build isn't legal yet: fix the Build" if not R["legal"] else "In play")
    rows = []
    best = {}          # (type, name) -> highest OK "To" so far
    for i, e in enumerate(cr["karma_log"]):
        typ, nm = e.get("type", "") or "", e.get("what", "") or ""
        gtyp = typ in ("Initiation", "Submersion", "Transhumanism")
        if typ == "Attribute":
            created = A[nm]["rating"] if nm in A else 0
        elif typ == "Active skill":
            created = S[nm]["rank"] if nm in S else 0
        elif typ in ("Initiation", "Submersion"):
            created = N(ch["initiation"])
        elif typ == "Transhumanism":
            created = N(ch["transhuman"])
        else:
            created = 0
        # the spreadsheet takes the highest earlier "To" for the same thing, whatever its status
        prior = 0
        for p in rows:
            if p["type"] == typ and (gtyp or (nm and p["what"] == nm)):     # an empty name matches nothing (MAXIFS)
                prior = max(prior, p["to"])
        frm = N(e["from"]) if e.get("from") not in (None, "") else max(created, prior)
        to = N(e.get("to"))
        auto = ""
        if typ:
            if typ in ("Attribute", "Active skill"):
                auto = karma_ranks(to, frm) if to > frm else 0
            elif gtyp:
                auto = (10 * (to - frm) + tri(to) - tri(frm)) if to > frm else 0
            elif typ == "Knowledge skill":
                auto = 3
            elif typ in ("Specialization", "Expertise", "Spell", "Complex form"):
                auto = 5
            elif typ in ("Positive quality", "Remove negative quality"):
                q = QUALITY.get(nm)
                auto = 2 * (q["karma"] if q else 0) * max(1, to)
            else:
                auto = 0
        ov = e.get("override")
        used = N(ov) if ov not in (None, "") else N(auto)
        req = SKILL[nm]["req"] if nm in SKILL else ""
        mt = ch["magic_type"]
        if not N(e.get("earned")) and not typ:
            st = ""
        elif not fin:
            st = "Finish creation first"
        elif not typ:
            st = "OK"
        elif typ == "Attribute" and nm not in A:
            st = "Pick an attribute"
        elif typ == "Active skill" and nm not in S:
            st = "Pick an active skill"
        elif typ in ("Positive quality", "Remove negative quality") and nm not in QUALITY and ov in (None, ""):
            st = "Quality not found: use Cost override"
        elif typ in ("Attribute", "Active skill") + ("Initiation", "Submersion", "Transhumanism") and to <= frm:
            st = f"To must be above {fmt_num(frm)}"
        elif typ == "Transhumanism" and mt not in ("", "Mundane"):
            st = "Transhumanism: mundanes only"
        elif typ == "Attribute" and nm != "Magic/Resonance" and to > A[nm]["eff_max"]:     # metatype max (+ qualities), Core p.64
            st = f"Above attribute max ({fmt_num(A[nm]['eff_max'])})"
        elif typ == "Active skill" and to > S[nm]["max"] + 3:          # 9 in play, +1 per creation max increase
            st = f"Above skill max ({S[nm]['max'] + 3})"
        elif typ == "Active skill" and ((req == "MAG" and mt not in MAGICIANS) or (req == "AST" and mt not in ASTRAL and not R["astral_skill_ok"]) or (req == "RES" and mt != "Technomancer")):
            st = "Needs magic / Resonance"
        elif typ == "Other" and ov in (None, ""):
            st = "Enter the cost in Cost override"
        else:
            st = "OK"
        rows.append({"type": typ, "what": nm, "from": frm, "to": to, "auto": auto, "used": used, "status": st, "earned": N(e.get("earned"))})
    out["karma_rows"] = rows
    manual = R.get("manual")
    carried = (R["karma"]["remaining"] if manual else max(0, min(R["karma"]["remaining"], 5))) if fin else 0
    if fin and cr.get("carry_karma") not in (None, ""):         # fixed when creation was finished (app): later edits don't change it
        carried = N(cr["carry_karma"])
    earned = sum(r["earned"] for r in rows)
    spent = sum(r["used"] for r in rows if r["status"] == "OK")
    tke0 = N(ch.get("manual_tke")) if (manual and fin) else carried          # manual: Total Karma when ported
    out["karma"] = {"carried": carried, "earned": earned, "spent": spent, "available": carried + earned - spent, "tke": tke0 + earned}
    out["karma_status"] = "Overspent" if out["karma"]["available"] < 0 else "OK"
    ncar = (R["nuyen"]["remaining"] if manual else max(0, min(R["nuyen"]["remaining"], 5000))) if fin else 0
    if fin and cr.get("carry_nuyen") not in (None, ""):
        ncar = N(cr["carry_nuyen"])
    inc = sum(N(n.get("income")) for n in cr["nuyen_log"])
    exp = sum(N(n.get("expense")) for n in cr["nuyen_log"])
    bal = ncar + inc - exp - R["gear_play_cost"]
    out["nuyen"] = {"carried": ncar, "income": inc, "expenses": exp, "gear": R["gear_play_cost"], "balance": bal}
    out["nuyen_status"] = "Overspent" if bal < 0 else "OK"
    running, nrows = ncar, []
    for n in cr["nuyen_log"]:
        running = running + N(n.get("income")) - N(n.get("expense"))
        nrows.append(running)
    out["nuyen_running"] = nrows

    def raised(kind, name=None):
        v = [r["to"] for r in rows if r["type"] == kind and r["status"] == "OK" and (name is None or r["what"] == name)]
        return max(v) if v else 0
    cur_a = {}
    for a in ALL_ATTRS:
        c = max(A[a]["rating"], raised("Attribute", a))
        cur_a[a] = {"creation": A[a]["rating"], "current": c, "augmented": A[a]["augmented"] + c - A[a]["rating"]}
    cur_s = {}
    for s in SKILLS:
        n = s["name"]
        c = max(S[n]["rank"], raised("Active skill", n))
        att = "Magic/Resonance" if s["linked"] in ("Magic", "Resonance") else s["linked"]
        gain = cur_a[att]["current"] - cur_a[att]["creation"] if att in cur_a else 0
        pool = (max(S[n]["eff_rank"], c + S[n]["recorder"]) + S[n]["attr"] + gain) if c > 0 else S[n]["pool"] + gain
        # specializations / expertise (Core p.92): the creation specialization, then Specialization / Expertise rows on the
        # Karma log (their "detail" names it; an Expertise row turns the first specialization into the expertise)
        specs = [S[n]["spec"]] if (S[n]["spec"] and S[n]["rank"] > 0) else []
        expert = ""
        for r_, e in zip(rows, cr["karma_log"]):
            if r_["status"] != "OK" or r_["what"] != n:
                continue
            if r_["type"] == "Specialization":
                specs.append((e.get("detail") or "").strip() or "Specialization")
            elif r_["type"] == "Expertise" and not expert:
                expert = (e.get("detail") or "").strip() or (specs[0] if specs else "Expertise")
                specs = [x for x in specs if x != expert]
        spec = specs[0] if specs else ""
        cur_s[n] = {"creation": S[n]["rank"], "current": c, "pool": pool, "spec": spec, "expertise": expert,
                    "pool_spec": pool + 2 if spec else None, "pool_expert": pool + 3 if expert else None}
    out["attrs"], out["skills"] = cur_a, cur_s
    out["initiation"] = max(N(ch["initiation"]), raised("Initiation"), raised("Submersion"))
    out["transhuman"] = max(N(ch["transhuman"]), raised("Transhumanism"))
    out["essence"] = round(6 - max(0, round(R["ware_essence"] - out["transhuman"], 5)), 5)
    return out


def load(path):
    with open(path, encoding="utf-8") as f:
        ch = json.load(f)
    ch.pop("app_version", None)              # file metadata, not character data
    return normalize(ch)


def save(ch, path):
    from . import __version__
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump({**ch, "app_version": __version__}, f, ensure_ascii=False, indent=1)   # records the app version that saved it
    os.replace(tmp, path)


def example_character():
    """The spreadsheet's example character (build.py, if EXAMPLE:) — Razor, ork street samurai."""
    ch = new_character()
    ch.update(name="Razor", player="Example", concept="Street samurai", metatype="Ork", magic_type="Mundane", method="Priority")
    ch["priorities"] = {"attributes": "B", "metatype": "D", "skills": "C", "magic": "E", "resources": "A"}
    for a, (f_, g_, h_) in {"Body": (2, 3, 0), "Agility": (0, 5, 0), "Reaction": (0, 4, 0), "Strength": (0, 1, 1), "Willpower": (0, 1, 1),
                           "Logic": (0, 0, 0), "Intuition": (0, 1, 1), "Charisma": (0, 1, 0), "Edge": (2, 0, 0)}.items():
        ch["attributes"][a].update(adj=f_, pts=g_, karma=h_)
    for n, (pts, sp, paid) in {"Firearms": (6, "Pistols (Heavy)", "Points"), "Close Combat": (4, "Blades", "Karma"), "Athletics": (3, "", ""),
                               "Perception": (3, "", ""), "Stealth": (2, "", ""), "Piloting": (1, "", "")}.items():
        ch["skills"][n].update(pts=pts, spec=sp, spec_paid=paid)
    ch["knowledge"] = [{"name": n, "type": t, "notes": ""} for n, t in [("English", "Native Language"), ("Street Gangs", "Knowledge"), ("Or'zet", "Language")]]
    ch["positive"] = [{"name": n, "detail": "", "level": "", "override": ""} for n in ["High Pain Tolerance", "Ambidextrous"]]
    ch["negative"] = [{"name": n, "detail": d, "level": "", "override": ""} for n, d in [("SINner", "National SIN"), ("Distinctive Style", "Chrome mohawk")]]
    ch["contacts"] = [{"name": n, "role": r, "connection": c, "loyalty": l} for n, r, c, l in
                      [("Mama Lu", "Fixer", 2, 2), ("Doc Wire", "Street doc", 2, 2), ("Tank", "Bartender", 2, 2)]]
    gear = [("Wired reflexes 2", None, None, "Betaware", None), ("Cybereyes 2", None, None, None, None),
            ("Smartlink (eye)", None, None, None, "Yes"), ("Low-light vision (eye)", None, None, None, "Yes"),
            ("Muscle toner", 3, None, None, None), ("Dermal plating", 2, None, None, None), ("Datajack", None, None, None, None),
            ("Ares Predator VI", None, None, None, None), ("Ares Alpha", None, None, None, None), ("Katana", None, None, None, None),
            ("Armor jacket", None, None, None, None), ("Helmet", None, None, None, None), ("Erika Elite", None, None, None, None),
            ("Fake SIN", 4, None, None, None), ("Fake license", 4, 2, None, None), ("Medkit", 3, None, None, None),
            ("Trauma patch", None, 3, None, None), ("Bone lacing (aluminum)", None, None, None, None), ("Survival kit", None, None, None, None),
            ("Ingram Smartgun XI", None, None, None, None), ("Throwing knives", None, None, None, None), ("Monofilament whip", None, None, None, None),
            ("Gas mask", None, None, None, None), ("Subvocal mic", None, None, None, None), ("Trodes", None, None, None, None),
            ("Lined coat", None, None, None, None), ("Climbing gear", None, None, None, None), ("Grapple gun", None, None, None, None),
            ("Flashlight", None, None, None, None), ("Myomeric rope (10m)", None, None, None, None), ("Throwing stars", None, None, None, None),
            ("Tool kit", None, None, None, None), ("Lockpick set", None, None, None, None)]
    ch["gear"] = [{"name": n, "rating": rt or "", "qty": q or "", "grade": gr or "", "capacity": cap == "Yes", "contents": "", "in_play": False}
                  for n, rt, q, gr, cap in gear]
    for it in ch["gear"]:          # the fake licenses sit on the fake SIN (Core p.273)
        if it["name"] == "Fake SIN": it["label"] = "Joe Chummer"
        if it["name"] == "Fake license": it["contents"], it["label"] = "Joe Chummer", "Concealed carry / firearms"
    k = next(i for i, it in enumerate(ch["gear"]) if it["name"] == "Ares Predator VI")      # accessory fitted to its weapon
    ch["gear"].insert(k + 1, {"name": "Laser sight", "rating": "", "qty": "", "grade": "", "capacity": False,
                              "contents": "Ares Predator VI", "in_play": False})
    ch["lifestyle"], ch["months"] = "Middle (15 LP)", 12
    return ch
