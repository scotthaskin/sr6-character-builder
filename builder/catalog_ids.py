"""Permanent ids for the catalog items a saved character refers to (gear, qualities, spells, adept powers, complex forms,
martial arts). The app saves every reference with its name and its id, and on opening finds the item by id, else by its
name, else by an old name, so renaming or merging an item doesn't break saved characters.

Ids are random UUIDs (uuid4, as text). catalog_ids.json (committed; export_data.py updates it): per kind, "ids" (name ->
id: every current name, plus old names, which keep pointing at the item) and "merged" (an id retired by a merge -> the id
it went into). An id is never reused. A new name gets a new UUID the first time the data is exported.

RENAMED below: when an item is renamed, or a duplicate row is dropped in favour of another, add old name -> new name here
(before exporting), so the new name keeps the old id (a rename) or the old id points at the kept item (a merge).
"""
import json, os, uuid

PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "catalog_ids.json")
KINDS = ("gear", "qualities", "spells", "powers", "forms", "martial_arts")

RENAMED = {
    "gear": {
        # book audit, Dec 2026 (audit_fix.py): Firing Squad p.33's Defense-Com line, a page header in a name
        "Hold-out Pistol": "Horizon-Flynn Defense-Com Hold-out Pistol",
        "Taser/Stun Gun": "Horizon-Flynn Defense-Com Taser/Stun Gun",
        "Garrote": "Horizon-Flynn Defense-Com Garrote",
        "SHADOW Microdeck Watchman": "Microdeck Watchman",
        # ... and duplicate rows dropped for the copy that's kept
        "Accepted": "Minor transgenic cosmetic infusion",
        "Gunstock Clubs": "Gunstock Warclub",
        "Crackshot Arms Roaring": "Crackshot Arms Roaring Thunder",
        "Thunder Ingram Black Knight": "Ingram Black Knight",
        "Model 69 Ultimax 83": "Ultimax 83",
        "“Springfield” Shiawase Arms Model 73": "Shiawase Arms Model 73",
        "Alpha/Beta Onotari Arms War Hound": "Onotari Arms War Hound",
        "Emergency Responder Shiawase Arms Tactical": "Shiawase Arms Tactical Model 72",
        "Increased spectrum nor Action": "Increased spectrum hearing",
        "SHADO Cosmetic Body Makeover": "Cosmetic Body Makeover",
        "Pulmonary arcane": "Pulmonary arcane arrester",
        "Gladius 998TI": "Saab Gladius 998TI",
        "Ranger Arms M-1400": "Ranger Arms M-1400 “Springfield”",
        "Kaltrops": "Krime Kaltrops",
        "Exhalation spray": "Chemical gland: exhalation spray",
        "Mimic option": "Chemical gland: mimic option",
        "Weapon reservoir": "Chemical gland: weapon reservoir",
        "Assault Alpenstock": "Dassault Alpenstock",
        "Pistol": "Ares Firebolt", "H. Pistol": "Terracotta Arms Ferrus Minor", "Launcher": "M8330 mortar",
        "Gustaf": "Carl Gustaf shell",
        "Pilum ATM": "Missile: Northrop-Lockheed Pilum (ATM)", "Vespae SAM": "Missile: Northrop-Lockheed Vespae (SAM)",
        "Ares Warhawk": "Missile: Ares Warhawk (SAM)", "Krupp Bombard": "Missile: Krupp Bombard (GRA)",
        "Krupp Onager": "Missile: Krupp Onager (RA)", "Krupp Trebuchet": "Missile: Krupp Trebuchet (GRA)",
        "Loral-Vaught Pit Viper": "Missile: Loral-Vaught Pit Viper (AAM)", "MCT-GM Kiba": "Missile: MCT-GM Kiba (ATG)",
        "Northrop-Lockheed Pilum": "Missile: Northrop-Lockheed Pilum (ATM)",
        "Northrop-Lockheed Scorpio": "Missile: Northrop-Lockheed Scorpio (ATM)",
        "Northrop-Lockheed Vespae": "Missile: Northrop-Lockheed Vespae (SAM)",
        "Saab-Saaker AIM-11V": "Missile: Saab-Saaker AIM-11V (AAM)",
    },
    "qualities": {
        # Companion p.123: the Metagenic Morphisms heading was read as a quality carrying 360 Degree Sight's cost (Jan 2027)
        "Metagenic Morphisms": "360 Degree Sight",
    },
}


def assign(names_by_kind):
    """names_by_kind: kind -> current names in data order. Updates catalog_ids.json and returns
    (ids: kind -> {current name: id}, alias: kind -> {old name: id}, merged: kind -> {old id: id})."""
    reg = json.load(open(PATH, encoding="utf-8")) if os.path.exists(PATH) else {}
    ids_out, alias_out, merged_out = {}, {}, {}
    for kind in KINDS:
        r = reg.setdefault(kind, {"ids": {}, "merged": {}})
        ids, merged = r["ids"], r["merged"]
        current = list(dict.fromkeys(names_by_kind[kind]))
        cur = set(current)
        for old, new in RENAMED.get(kind, {}).items():
            assert new in cur, f"catalog_ids.RENAMED[{kind!r}]: {new!r} isn't in the data"
            assert old not in cur, f"catalog_ids.RENAMED[{kind!r}]: {old!r} is still in the data"
            if old in ids and new not in ids:
                ids[new] = ids[old]                                        # a rename: the new name takes the old id
            elif old in ids and ids[old] != ids[new]:
                merged[ids[old]] = ids[new]                           # a merge: the old id points at the kept item
                ids[old] = ids[new]
        for n in current:
            if n not in ids:
                ids[n] = str(uuid.uuid4())
        for old, new in RENAMED.get(kind, {}).items():
            if old not in ids:
                ids[old] = ids[new]                                        # an old name never saved with an id
        ids_out[kind] = {n: ids[n] for n in current}
        alias_out[kind] = {n: i for n, i in sorted(ids.items()) if n not in cur}
        merged_out[kind] = dict(sorted(merged.items()))
        r["ids"] = dict(sorted(ids.items()))
        r["merged"] = merged_out[kind]
        assert len(set(ids_out[kind].values())) == len(current), f"two current {kind} share an id"
    tmp = PATH + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump({k: reg[k] for k in KINDS}, f, ensure_ascii=False, indent=1)
        f.write("\n")
    os.replace(tmp, PATH)
    return ids_out, alias_out, merged_out
