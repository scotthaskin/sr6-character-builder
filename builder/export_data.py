# Export the rules data used by the spreadsheet (build.py) to shared/sr6data.json for every app in apps/.
# It runs the data part of build.py (everything before the workbook is created), so the app gets exactly the same
# merged and corrected lists: Core data.py + supplements + audit_fix / ranged_types / melee_types / weapon_stats / incompat.
# Run from anywhere:  python3 builder/export_data.py
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUILDER = HERE
OUT = os.path.join(os.path.dirname(BUILDER), "shared", "sr6data.json")

src = open(os.path.join(BUILDER, "build.py"), encoding="utf-8").read()
cut = src.index('\nFONT = "Times New Roman"')          # data pipeline ends here; the rest writes the workbook
src = src[:cut]
# build.py imports openpyxl at the top; the data part never uses it, so stub it if it isn't installed
try:
    import openpyxl  # noqa: F401
except ImportError:
    import types
    for m in ("openpyxl", "openpyxl.styles", "openpyxl.worksheet", "openpyxl.worksheet.datavalidation", "openpyxl.formatting",
              "openpyxl.formatting.rule", "openpyxl.comments", "openpyxl.utils"):
        mod = types.ModuleType(m)
        mod.__getattr__ = lambda name: object
        sys.modules[m] = mod
sys.path.insert(0, BUILDER)
sys.argv = [os.path.join(BUILDER, "build.py"), os.devnull]
g = {"__file__": os.path.join(BUILDER, "build.py"), "__name__": "build_data"}
cwd = os.getcwd()
os.chdir(BUILDER)
try:
    exec(compile(src, os.path.join(BUILDER, "build.py"), "exec"), g)
finally:
    os.chdir(cwd)

import career as CAREER_   # noqa: E402  (ADV_TYPES)

GEAR_KEYS = ["name", "cat", "sub", "rmin", "rmax", "avail", "avail_r", "legal", "cost", "cost_r", "ess", "ess_r", "cap", "def",
             "battr", "bb", "br", "ib", "ir", "stats", "src", "area", "page", "dv", "ar"]
assert len(g["GEAR"][0]) == len(GEAR_KEYS), len(g["GEAR"][0])
META_KEYS = ["name", "Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma", "Edge", "built_tough",
             "racial", "karma", "A", "B", "C", "D", "E", "base", "src"]

def num(v):
    return None if v == "—" else v

metatypes = []
for m in g["METATYPES"]:
    d = dict(zip(META_KEYS, m[:20]))
    for k in "ABCDE":
        d[k] = num(d[k])
    rest = m[20:-2]
    d["magic_max"], d["page"] = m[-2], m[-1]
    d["racial_list"] = [{"name": rest[i], "detail": rest[i + 1], "level": rest[i + 2]} for i in range(0, len(rest), 3) if rest[i]]
    metatypes.append(d)

prio = [dict(zip(["letter", "adj", "attr", "skills", "resources", "Full Magician", "Aspected Magician", "Mystic Adept", "Adept", "Technomancer"], p))
        for p in g["PRIORITY"]]
for p in prio:
    p["Mundane"] = 0 if p["letter"] == "E" else None

gear = []
for row in g["GEAR"]:
    d = dict(zip(GEAR_KEYS, row))
    gear.append(d)

# gear area -> which item tab it sits on in the spreadsheet (used to group the catalog)
tab_of = {}
for a in g["WARE_AREAS"]: tab_of[a] = "Ware"
for a in g["WEAPON_AREAS"]: tab_of[a] = "Weapons"
for a in g["ARMOR_AREAS"]: tab_of[a] = "Armor"
for a in g["DRUG_AREAS"]: tab_of[a] = "Drugs"
for a in g["VEH_AREAS"]: tab_of[a] = "Vehicles"
for t, a in g["EXTRA_TABS"]: tab_of[a] = t[7:]
areas = [{"name": n, "cats": c, "tab": tab_of.get(n, "Misc")} for n, c, _ in g["AREAS"]]

data = {
    "attrs": g["ATTRS"],
    "magic_types": g["MAGIC_TYPES"],
    "priority": prio,
    "metatypes": metatypes,
    "collectives": [{"name": c[0], "region": c[1], "karma": c[2], "usual": c[3], "page": g["DS"].COLLECTIVE_PAGE,
                     "qualities": [{"name": q[0], "detail": q[1], "level": q[2]} for q in c[4]]} for c in g["DS"].COLLECTIVES],
    "skills": [{"name": s[0], "linked": s[1], "secondary": s[2], "untrained": s[3] == "Yes", "req": s[4], "specs": s[5]} for s in g["SKILLS"]],
    "qualities": [dict(zip(["name", "type", "karma", "max", "note", "src", "page", "effect"], q)) for q in g["QUALITIES"]],
    "spells": [dict(zip(["name", "category", "subtype", "type", "range", "duration", "drain", "damage", "src"], s)) for s in g["SPELLS"]],
    "powers": [dict(zip(["name", "pp", "max", "battr", "bonus", "init", "src", "page"], p)) for p in g["ADEPT_POWERS"]],
    "forms": [dict(zip(["name", "fade", "duration", "src"], c)) for c in g["COMPLEX_FORMS"]],
    "martial_arts": [dict(zip(["name", "categories", "signature", "src"], m)) for m in g["DS"].MARTIAL_ARTS],
    "ma_style_karma": g["DS"].MA_STYLE_KARMA, "ma_tech_karma": g["DS"].MA_TECH_KARMA,
    "lifestyles": [{"name": n, "cost": c} for n, c in g["LIFESTYLES"]],
    "grades": [dict(zip(["name", "ess", "cost", "avail"], gr)) for gr in g["GRADES"]],
    "areas": areas,
    "gear": gear,
    "incompatible": [list(p) for p in g["INC_"].pairs({x["name"] for x in gear})],
    "inj_doses": {"Auto-injector": 1, "Expanded reservoir (auto-injector)": 5, "Killswitch (1 dose)": 1},   # Body Shop p.39 (build.py INJ_DOSES)
    "inj_extra": ["Antidote patch", "Chem patch", "Trauma patch"],
    "adv_types": CAREER_.ADV_TYPES,
    "knowledge_suggestions": g["KNOWLEDGE_SUGGESTIONS"], "language_suggestions": g["LANGUAGE_SUGGESTIONS"],     # Core p.99
    "mounts": g["MOUNTS"],
    "limb_group": g["LIMB_GROUP"],          # one per side / one pair (build.py)
    "qty_one": sorted(g["QTY_ONE"]),          # quantity always 1 (qty_one.py)
    "dr_group": {k: list(v) for k, v in g["DR_GROUP"].items()},
    "qual_needs": g["QUAL_NEEDS"], "qual_detail": g["QUAL_DETAIL"], "qual_needs_msg": g["QUAL_NEEDS_MSG"], "metagenic": g["METAGENIC"], "metagenic_cat": g["METAGENIC_CAT"], "metagenic_cats": {t_: list(c_) for t_, c_ in g["METAGENIC_CATS"].items()}, "metagenic_msg": g["METAGENIC_MSG"], "metagenic_cap": g["METAGENIC_CAP"], "metagenic_cap_msg": g["METAGENIC_CAP_MSG"], "random_collective": g["RANDOM_COLL"], "foci": g["FOCI"], "metamagics": [dict(zip(["name", "who", "src", "page", "multi", "text"], m)) for m in g["METAMAGICS"]], "metamagic_who_msg": g["METAMAGIC_WHO_MSG"], "metamagic_needs": g["METAMAGIC_NEEDS"],
    "mentors": [dict(zip(["name", "src", "page", "all", "magician", "adept", "disadvantage"], m[:7]),
                     free=(dict(zip(["power", "count", "details"], m[7])) if m[7] else None)) for m in g["MENTORS"]],
    "mentor_know": g["MENTOR_KNOW"], "mentor_sides": g["MENTOR_SIDES"], "focus_bond": g["FOCUS_BOND"],
    "kn_price": g["KN_PRICE"], "kn_cheap": g["KN_CHEAP"], "kn_nuyen": g["KN_NUYEN"], "kn_nuyen_debt": g["KN_NUYEN_DEBT"], "lifepath": {"modules": g["LP_"].LIFE_MODULES, "contact_types": g["LP_"].CONTACT_TYPES, "growing_skills": g["LP_"].GROWING_SKILLS, "coming_nuyen": g["LP_"].COMING_NUYEN, "coming_contact": g["LP_"].COMING_CONTACT, "adult_modules": g["LP_"].ADULT_MODULES, "nationalities": [list(x) for x in g["LP_"].NATIONALITIES], "home_areas": [list(x) for x in g["LP_"].HOME_AREAS]}, "gm_rules": [dict(zip(["key", "section", "title", "src", "text", "kind"], x), origin=g["gm_origin"](x[3])) for x in g["GM_RULES"]],
    "gm_origins": g["GM_ORIGINS"],
    "gm_msg": {"needs": g["GM_NEEDS_MSG"], "banned": g["GM_BANNED_MSG"], "alt_ma": g["ALT_MA_MSG"]},
    "gm_data": {"group_membership": g["GROUP_MEMBERSHIP"], "sin_qualities": g["SIN_QUALITIES"], "sin_buyoff": g["SIN_BUYOFF"],
                "sin_criminal_contacts": g["SIN_CRIMINAL_CONTACTS"], "acclim_cyborg": g["ACCLIM_CYBORG"], "suprathyroid": g["SUPRATHYROID"],
                "loyalty0_karma": g["LOYALTY0_KARMA"]},          # magic-only qualities, foci          # adds to Defense Rating: one per group worn ([group, message])
    "cap_kind": g["CAP_KIND"], "host_accepts": g["HOST_ACCEPTS"], "cap_kind_label": g["CAP_KIND_LABEL"],          # cap_parts.py
    "vmod_slots": {k: list(v) for k, v in g["VMOD_SLOTS"].items()},     # vehicle mod -> [category, slots, slots per Rating]
    "vmod_hardpoints": g["VMOD_HARDPOINTS"],                            # vehicle mod -> standard hardpoints used
    "vehicles_only": sorted(g["VEHICLES_ONLY"]),
    "extra_hardpoints": g["EXTRA_HARDPOINTS"],                          # extra hardpoint mod -> standard hardpoints added
    "no_extra_hardpoints": list(g["NO_EXTRA_HARDPOINTS"]), "small_hardpoint_only": list(g["SMALL_HARDPOINT_ONLY"]),
    "body_rated": sorted(g["BODY_RATED"]), "rating_max_half_body": sorted(g["RATING_MAX_HALF_BODY"]),
    "rating_max_2x_body": sorted(g["RATING_MAX_2X_BODY"]), "vmod_exclusive": {k: [list(v[0]), v[1]] for k, v in g["VMOD_EXCLUSIVE"].items()},
    "stat_max_9": g["STAT_MAX_9"],
    "drone_areas_allowed": {k: list(v) for k, v in g["DRONE_AREAS_ALLOWED"].items()},
    "host_priced": {k: list(v) for k, v in g["HOST_PRICED"].items()}, "low_price_areas": list(g["LOW_PRICE_AREAS"]),
    "cost_per_rating_body": g["COST_PER_RATING_BODY"],
    "allowed_areas": {k: [list(v[0]), v[1]] for k, v in g["ALLOWED_AREAS"].items()}, "needs_on_drone": g["NEEDS_ON_DRONE"],
    "cost_per_body": g["COST_PER_BODY"], "cost_per_armor": g["COST_PER_ARMOR"],
    "host_slots": {k: list(v) for k, v in g["HOST_SLOTS"].items()}, "no_slots_areas": {k: list(v) for k, v in g["NO_SLOTS_AREAS"].items()},
    "pilot_min_2x": sorted(g["PILOT_MIN_2X"]),
    "cf": {"seat_factor": g["CF_SEAT_FACTOR"], "seat_factor_areas": g["CF_SEAT_FACTOR_AREAS"], "extra_areas": g["CF_EXTRA_AREAS"],
           "add": g["CF_ADD"], "use": {k: list(v) for k, v in g["CF_USE"].items()}},          # weapon accessory -> Top / Barrel / Under / Top or Under (mounts.py)
}
# permanent ids for what a saved character refers to (catalog_ids.py): each item gets "id"; old names and merged ids
# go in "catalog_ids" so the app can still find an item that was renamed or merged
import catalog_ids as CID_   # noqa: E402
_ids, _alias, _merged = CID_.assign({k: [x["name"] for x in data[k]] for k in CID_.KINDS})
for k_ in CID_.KINDS:
    for x_ in data[k_]:
        x_["id"] = _ids[k_][x_["name"]]
data["catalog_ids"] = {k_: {"alias": _alias[k_], "merged": _merged[k_]} for k_ in CID_.KINDS}
# printed pages of spells, adept powers, complex forms and martial arts styles (find_pages.py; facts only), so the app can
# point to them and read their text from the user's own PDFs
_ITEM_PAGES = os.path.join(BUILDER, "item_pages.json")
if os.path.exists(_ITEM_PAGES):
    _pg = json.load(open(_ITEM_PAGES, encoding="utf-8"))
    for _k in ("spells", "powers", "forms", "martial_arts"):
        for _x in data[_k]:
            if _x.get("page"): continue          # a page checked by hand wins (adept powers: build.py POWER_PAGE, Dec 2026)
            _x["page"] = _pg.get(_k, {}).get(_x["name"], "")
# the book's heading for items whose name in our data differs from it ("Cyberlimb: Foot (obvious)" -> "Cyberlimbs"),
# found with apps/rust/src/bin/find_aliases.rs and reviewed by hand (builder/item_aliases.json; names and pages only):
# the app reads that heading from the user's PDF when the item's own name isn't found (section = a broader heading)
_ALIASES = os.path.join(BUILDER, "item_aliases.json")
if os.path.exists(_ALIASES):
    _al = json.load(open(_ALIASES, encoding="utf-8"))
    for _k, _v in _al.items():
        for _x in data[_k]:
            if _x["name"] in _v:
                _a = _v[_x["name"]]
                _x["book_name"], _x["book_page"], _x["book_section"] = _a["heading"], _a["page"], _a["section"]
os.makedirs(os.path.dirname(OUT), exist_ok=True)
with open(OUT, "w", encoding="utf-8") as f:
    json.dump(data, f, ensure_ascii=False, separators=(",", ":"))
print("wrote", OUT, "gear", len(gear), "qualities", len(data["qualities"]), "spells", len(data["spells"]), "metatypes", len(metatypes))
