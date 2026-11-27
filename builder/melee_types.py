# Melee weapon sub-types: one Gear-tab section each (Core p.249-250 groups: blades, clubs, exotic, unarmed; plus shields).
# Sub-type comes from the item's table label, else from the type word in its stats ("Blades, 3P ..."), else by name.
TYPES = ["Blades", "Clubs", "Exotic Melee Weapons", "Unarmed Weapons", "Shields"]
BY_LABEL = {"blades": "Blades", "blade": "Blades", "bayonet": "Blades", "odachi (long sword)": "Blades",
            "clubs": "Clubs", "club": "Clubs", "assault alpenstock": "Clubs",
            "exotic": "Exotic Melee Weapons", "exotic melee": "Exotic Melee Weapons", "exotic melee weapons": "Exotic Melee Weapons",
            "pitchfork": "Exotic Melee Weapons", "torch": "Exotic Melee Weapons",
            "unarmed": "Unarmed Weapons", "shield": "Shields"}
BY_STATS = {"blades": "Blades", "blade": "Blades", "spear": "Blades", "club": "Clubs", "clubs": "Clubs",
            "exotic": "Exotic Melee Weapons", "kusarigama exotic": "Exotic Melee Weapons", "unarmed": "Unarmed Weapons"}
NAME_TYPE = {"Iron Bear Axe": "Blades", "Iron Fang Combat Knife": "Blades", "Horizon-Flynn Pilum Movie Prop": "Blades",
             "Steel Claw Combat Broadsword": "Blades", "Gunstock Clubs": "Clubs", "Kusarigama": "Exotic Melee Weapons",
             "Garrote (monowire)": "Exotic Melee Weapons", "Garrote (razorwire)": "Exotic Melee Weapons",
             "Yo-yo (bladed)": "Exotic Melee Weapons", "Yo-yo (hardened)": "Exotic Melee Weapons"}
# garbled names fixed from the source tables
RENAME = {"(Monowire) Goblin": "Garrote (monowire)", "(Razorwire) of Garrote": "Garrote (razorwire)",
          "Steel Fa": "Steel Claw Combat Broadsword", "Stomper his e": "Kusarigama", "Retractable": "Bayonet (retractable)",
          "Bladed": "Yo-yo (bladed)", "Hardened": "Yo-yo (hardened)"}          # Firing Squad p.40/72, Deadly Arts p.47, No Future p.156
# duplicates (a cleaner copy exists) and armor rows the parser put here (BDUs, Summit Suit already under Armor)
DROP = {"For an", "Etachable Blade", "Actical Hammer (Long)", "Anriki Chain", "Ugar Collapsible Staff/Spear", "Claymore",
        "BDUs)", "Crimson Sky Suit +3", "Summit Suit +2"}
# rows that belong in another Gear section: name -> (new name, category, subcategory)
MOVE = {"Arrow": ("Arrow", "Ranged", "Bow"), "Broadsword Iron Hawk Composite Bow": ("Iron Hawk Composite Bow", "Ranged", "Bow"),
        "AP Spikes": ("Weapon security system: AP spikes", "Weapon Accessory", "Weapon Accessory"),
        "Taser-Shock": ("Weapon security system: taser shock", "Weapon Accessory", "Weapon Accessory"),
        "Explosive": ("Weapon security system: explosive", "Weapon Accessory", "Weapon Accessory"),
        "RFID 1": ("Weapon security system: RFID tracker", "Weapon Accessory", "Weapon Accessory")}    # Firing Squad p.65, 40, 156

def melee_type(name, label, stats):
    if name in NAME_TYPE: return NAME_TYPE[name]
    t = BY_LABEL.get((label or "").strip().lower())
    if t: return t
    first = (stats or "").split(",")[0].strip().lower()
    return BY_STATS.get(first, "Exotic Melee Weapons")
