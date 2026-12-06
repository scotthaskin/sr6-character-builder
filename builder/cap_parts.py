"""Which ware with a Capacity cost can go into which host (hand-checked, Nov 2026).

Every item that uses Capacity ([n], [Rating], +Rating) has one body-part kind; every host (ware with a Capacity of its own)
accepts a set of kinds. An item fits a host when the host accepts its kind. Book basis:
- Core p.285-286: cybereyes have Capacity for vision enhancements, cyberears for ear modifications and enhancements.
- Core p.289-290: cyberlimbs take cyberlimb accessories and enhancements; implant weapons go into cyberlimbs.
- Body Shop p.46 ("implanting gear in cyberware"): gear goes into the appropriate cyber body part (eye, skull, hand,
  arm ...); a full arm or forearm also has a hand, so hand gear fits them too. Spider eyes go into a cyberskull, not
  cybereyes (Body Shop p.37).
Where the books name no body part the kind is a judgement call (marked "guess"); "limb" = any cyberlimb, "any" = any host.
The same tables go to shared/sr6data.json (cap_kind, host_accepts, cap_kind_label) for the apps.
"""

# what a host accepts
_EYE, _EAR = ["eye", "any"], ["ear", "any"]
# "full": a full limb, which has Strength and Agility of its own (Core p.289; not partial limbs or skulls, Body Shop p.43)
_SKULL, _TORSO = ["skull", "limb", "any"], ["torso", "full", "limb", "any"]
_ARM, _FOREARM, _HAND = ["arm", "forearm", "hand", "full", "limb", "any"], ["forearm", "hand", "limb", "any"], ["hand", "limb", "any"]
_LEG, _LOWERLEG, _FOOT = ["leg", "lowerleg", "foot", "full", "limb", "any"], ["lowerleg", "foot", "limb", "any"], ["foot", "limb", "any"]

HOST_ACCEPTS = {
    **{f"Cybereyes {n}": _EYE for n in ("1", "2", "3", "4", "5", "5 (expanded)", "6 (expanded)")},
    **{f"Cyberears {n}": _EAR for n in ("1", "2", "3", "4", "5", "5 (expanded)", "6 (expanded)")},
    "Cyberlimb: Skull (obvious)": _SKULL, "Cyberlimb: Skull (synthetic)": _SKULL,
    "Cyberlimb: Torso (obvious)": _TORSO, "Cyberlimb: Torso (synthetic)": _TORSO,
    "Cyberlimb: Arm (obvious)": _ARM, "Cyberlimb: Arm (synthetic)": _ARM,
    "Additional cyberarm, obvious": _ARM, "Additional cyberarm, synthetic": _ARM, "Primitive cyberlimb, full arm": _ARM,
    "Cyberlimb: Forearm (obvious)": _FOREARM, "Cyberlimb: Forearm (synthetic)": _FOREARM, "Primitive cyberlimb, forearm": _FOREARM,
    "Cyberlimb: Hand (obvious)": _HAND, "Cyberlimb: Hand (synthetic)": _HAND,
    "Cyberlimb: Leg (obvious)": _LEG, "Cyberlimb: Leg (synthetic)": _LEG, "Digitigrade leg, obvious": _LEG,
    "Digitigrade leg, synthetic": _LEG, "Primitive cyberlimb, full leg": _LEG, "Lower body replacement": _LEG,
    "Cyberlimb: Lower leg (obvious)": _LOWERLEG, "Cyberlimb: Lower leg (synthetic)": _LOWERLEG, "Primitive cyberlimb, lower leg": _LOWERLEG,
    "Cyberlimb: Foot (obvious)": _FOOT, "Cyberlimb: Foot (synthetic)": _FOOT,
    "Drone rack": ["drone"],                                  # Body Shop p.50: implanted drones
    # worn optics and audio gear (Core p.274-276): vision / audio enhancements in their Capacity
    **{n: ["vision"] for n in ("Glasses (capacity 4)", "Goggles (capacity 6)", "Contacts (capacity 3)", "Binoculars (capacity 3)",
                               "Camera (capacity 6)", "Micro-camera")},
    **{n: ["audio"] for n in ("Earbuds (capacity 3)", "Headphones (capacity 6)")},
}

# where an item of each kind goes (for the status message "Goes in ..., not <host>")
CAP_KIND_LABEL = {
    "eye": "cybereyes", "ear": "cyberears", "skull": "a cyberskull", "torso": "a cybertorso",
    "arm": "a full cyberarm", "forearm": "a cyberarm or forearm", "hand": "a cyberhand, forearm or arm",
    "leg": "a full cyberleg", "lowerleg": "a cyberleg or lower leg", "foot": "a cyberfoot, lower leg or leg",
    "limb": "a cyberlimb", "full": "a full cyberarm, cyberleg or cybertorso",
    "vision": "glasses, goggles, contacts, binoculars or a camera", "audio": "earbuds or headphones", "drone": "a drone rack", "any": "ware with Capacity",
}

_EYEWARE = ["Flare compensation", "Light emitters", "Low-light vision (eye)", "Microscopic lenses", "Ocular drone", "Retinal duplication",
            "Rolling video recorder", "Smartlink (eye)", "Thermographic vision (eye)", "Vision Enhancement (4-6)", "Vision enhancement (eye)",
            "Vision magnification (eye)"]
_EARWARE = ["Antennae", "Audio Enhancement (4-6)", "Audio enhancement (ear)", "Balance augmenter", "Damper", "Increased spectrum hearing",
            "Orientation system", "Perfect pitch", "Rolling audio recorder", "Select sound filter", "Spatial recognizer (ear)", "Translation ear",
            "Vestibular stabilizer"]

CAP_KIND = {
    **{n: "eye" for n in _EYEWARE},
    **{n: "ear" for n in _EARWARE},
    "Spider eyes": "skull",                                   # Body Shop p.37: not in cybereyes, can be placed in cyberskulls
    # cyberlimb enhancements (Core p.288-289)
    "Cyberlimb armor": "limb", "Cyberlimb attribute increase (Strength)": "full", "Cyberlimb attribute increase (Agility)": "full", "Cyberlimb gyromount": "limb", "Cyberlimb holster": "limb",
    "Cyberlimb smuggling compartment": "limb",
    "Cyberlimb hydraulic jacks": "lowerleg",                  # in the legs: a full leg or lower leg
    # cyberlimb accessories (Body Shop p.43-48)
    "Articulated weapon mount": "limb", "Built-in medkit": "limb", "Built-in utility kit": "limb", "Bulk modification": "limb",
    "Cyberfinger": "hand", "Snake fingers": "hand", "Gecko tips": "limb",          # gecko tips: fingers or toes
    "Modular connector": "limb", "Sinister/dexter coprocessor": "limb", "Telescoping modification, level 1": "limb",
    "Telescoping modification, level 2": "limb", "Tentacle modification": "limb", "Water jet": "limb",
    "Prehensile foot": "foot", "Raptor foot": "foot", "Retractable skates": "foot", "Simian modification": "foot",
    # implant weapons (Core p.290-291; Deadly Arts p.35-45)
    "Hand razors": "hand", "Hand razors, retractable": "hand", "Handblade": "hand", "Handblade, retractable": "hand",
    "Spurs": "hand", "Spurs, retractable": "hand", "Electrocutioner": "hand",
    "Implant hold-out pistol": "forearm", "Implant light pistol": "forearm",
    "Implant heavy pistol": "arm", "Implant machine pistol": "arm", "Implant SMG": "arm", "Implant shotgun": "arm",
    "Implant weapon: external clip port": "limb", "Implant weapon: laser sight": "limb", "Implant weapon: silencer/suppressor": "limb",
    "Shock limb": "limb",
    "Cattle Prod": "forearm", "Red-Hot Poker": "forearm", "Wild Wave": "forearm",          # guess: forearm weapons
    "Meat Grinder": "arm", "Wicked Flail": "arm",                                           # guess
    # Body Shop / Core cyberware with a Capacity cost
    "Anti-tamper": "any", "Kill switch": "any", "Sensor dazzler": "any",
    "Attention coprocessor": "skull", "Commlink implant": "skull", "Cortex area bomb": "skull", "Cortex bomb, area": "skull",
    "Cortex bomb, kink": "skull", "Cortex bomb, micro": "skull", "Cortex kink bomb": "skull", "Cortex microbomb": "skull",
    "Cosmetic implants": "skull", "Cranial sculpting": "skull", "Cyberdeck implant": "skull", "Electrochromic hair": "skull",
    "False face": "skull", "Fangs": "skull", "Goring horns": "skull", "Increased spectrum nor Action": "skull",
    "Infrasound emitter": "skull", "Math SPU": "skull", "Oral slasher": "skull", "Radar sensor": "skull", "Ultrasound sensor": "skull",
    "Biomonitor (cyberware)": "torso", "Biowaste storage": "torso", "Chameleon processor": "torso", "Internal air tank": "torso",
    "Fingertip compartment": "hand", "Keypad sequencing fingers": "hand", "Morphing fingerprints": "hand", "Retractable claws": "hand",
    "Grapple hand": "hand",
    "Buzzsaw": "arm", "Crab claw": "arm", "Flametosser": "arm", "Tesla coil": "arm", "Wrecker (implant)": "arm",
    "Wrist shield": "forearm", "Shotgun knee": "leg", "Foot anchor": "foot",
    "Cyberfins": "limb", "Extra fuel capacity (5 shots)": "limb", "Grapple gun implant": "limb", "Heavy implanted weapon": "limb",
    "Magnetic system": "limb",
    "Mini/micro drone": "drone", "Small drone": "drone",
    # vision / audio enhancements for worn gear (Core p.276-277)
    "Vision mod: Low-light vision": "vision", "Vision mod: Thermographic vision": "vision", "Vision mod: Vision magnification": "vision",
    "Vision mod: Smartlink": "vision", "Vision mod: Vision enhancement": "vision", "Audio mod: Spatial recognizer": "audio",
    "Vision mod: Flare compensation": "vision", "Vision mod: Image link": "vision", "Vision mod: Ultrasound link": "vision",
    "Audio mod: Audio enhancement": "audio", "Audio mod: Select sound filter": "audio",
}
