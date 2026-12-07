# Ranged weapon sub-types: one Gear-tab section each. Sub-type comes from the item's table label (column C of GearList);
# items whose label is just "Ranged" (or garbled) are classified by name from their stats (DV, modes, ranges, ammo).
TYPES = ["Tasers", "Hold-out Pistols", "Light Pistols", "Heavy Pistols", "Machine Pistols", "Submachine Guns", "Rifles",
         "Sniper Rifles", "Shotguns", "Special Weapons", "Machine Guns", "Launchers", "Rockets & Missiles",
         "Grenades & Explosives", "Bows & Crossbows", "Throwing Weapons", "Heavy & Vehicle Weapons"]
BY_LABEL = {
    "taser": "Tasers", "hold-out": "Hold-out Pistols", "hold-out pistols": "Hold-out Pistols",
    "light pistol": "Light Pistols", "light pistols": "Light Pistols", "heavy pistol": "Heavy Pistols", "heavy pistols": "Heavy Pistols",
    "machine pistol": "Machine Pistols", "machine pistols": "Machine Pistols", "smg": "Submachine Guns", "submachine guns": "Submachine Guns",
    "rifle": "Rifles", "rifles": "Rifles", "assault rifle": "Rifles", "sporting rifle": "Rifles",
    "sniper rifle": "Sniper Rifles", "shotgun": "Shotguns", "shotguns": "Shotguns", "special": "Special Weapons",
    "machine gun": "Machine Guns", "machine guns": "Machine Guns", "hmg": "Machine Guns",
    "aunchers": "Launchers", "launchers": "Launchers", "rockets and missiles": "Rockets & Missiles",
    "grenade": "Grenades & Explosives", "grenades": "Grenades & Explosives",
    "bow": "Bows & Crossbows", "bows/crossbows": "Bows & Crossbows", "collapsible crossbows": "Bows & Crossbows",
    "throwing": "Throwing Weapons", "heritage line": "Throwing Weapons",
    "heavy weapon": "Heavy & Vehicle Weapons", "assault cannon": "Heavy & Vehicle Weapons",
}
BY_NAME = {
    "Tasers": ["Horizon-Flynn Defense-Com Taser/Stun Gun"],
    "Hold-out Pistols": ["Fire Ant", "Horizon-Flynn Defense-Com Hold-out Pistol"],
    "Light Pistols": ["Raven", "Horizon-Flynn Defense-Com Light Pistol"],
    "Heavy Pistols": ["Iron Eagle", "Cavalier Marshal", "Nemesis Arms Praetorian II"],
    "Machine Pistols": ["Ocelot", "Ultimax 71"],
    "Submachine Guns": ["Cheetah", "Emergency Responder", "Shiawase Arms Tactical Model 72"],
    "Rifles": ["Black Wolf", "Megaladon", "Onotari Arms Kali II", "Ranger Arms M-1400 “Springfield”"],
    "Sniper Rifles": ["Steel Tiger", "Onotari Arms JP-K51"],
    "Shotguns": ["Iron Bull", "Colt Ms-27"],
    "Special Weapons": ["Ares Super Squirt", "Parashield DART pistol", "PULSE", "Red Fox", "Hell Turtle", "Crimson Wasp"],
    "Machine Guns": ["Behemoth MMG", "Juggernaut HMG", "Rhino LMG", "Ultimax 83", "Shiawase Arms Model 73", "Ingram Black Knight",
                     "Crackshot Arms Roaring Thunder", "FN MAG-6 MMG"],
    "Launchers": ["ArmTech MGL-12", "Krime Thumper", "Honey Badger", "Tarantula Hawk"],
    "Rockets & Missiles": ["Missile, AAM", "Missile, ATG", "Missile, ATM", "Missile, GRA", "Missile, RA", "Missile, SAM"],
    "Grenades & Explosives": ["Caltrops", "Krime Kaltrops", "Chemical", "Glitter", "Incendiary", "Zapper", "Molotov", "Directional mine",
                              "Landmine modification", "Paint Grenade (large)", "Paint Grenade (mini)", "Paint Grenade (standard)"],
    "Bows & Crossbows": ["Steel Falcon Crossbow", "Bolt", "Bolt (Steel Falcon)"],
    "Heavy & Vehicle Weapons": ["BAE - LG105", "BAE - LG155", "BAE - LG203", "Black Mamba M40", "Bushmaster M25", "Copperhead M30",
                                "Diamondback MBRC-40", "Donnergrolle-120", "Erdbeben-160", "Estolica", "Fire Blossom MB", "Fire Serpent",
                                "Firelance II", "Firestorm", "GDC-105", "GDC-120", "GDC-130", "GDC-140", "Hammerschlag-80", "Hellfire",
                                "King Cobra M50", "Massasauga MBRC-30", "Oerlikon-90", "Sidewinder MBRC-20", "Xicohtencatl"],
}
NAME_TYPE = {n: t for t, ns in BY_NAME.items() for n in ns}
# duplicate / garbled rows dropped (a cleaner copy of each exists, or the row is a PDF fragment)
DROP = {"Ares M-22A1 “Mad Mamma”", "Behemoth", "Juggernaut", "Dauntless", "Super Rapid 75", "Grenade", "Make", "Light",
        "SHADOWRUN: Heavy", "Landmine", "Directional mine grenade grenade grenade grenade"}
RENAME = {"SHADOWR GDC-130": "GDC-130", "SHADO Oerlikon-90": "Oerlikon-90"}
TO_MELEE = {"Garrote"}

def ranged_type(name, label):
    if name in NAME_TYPE: return NAME_TYPE[name]
    t = BY_LABEL.get((label or "").strip().lower())
    if t: return t
    lab = (label or "").lower()
    if "grenade" in lab or "explosive" in lab: return "Grenades & Explosives"
    return "Special Weapons"
