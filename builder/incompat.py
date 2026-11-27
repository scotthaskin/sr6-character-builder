# Augmentations the books say can't be combined. Each rule: (items, conflicts with, source).
# A rule with conflicts=None means every pair inside `items` conflicts.
WIRED = [f"Wired reflexes {i}" for i in range(1, 5)]
MBW = ["Move-by-wire system 1", "Move-by-wire system 2"]
LACING = ["Bone lacing (aluminum)", "Bone lacing (plastic)", "Bone lacing (titanium)"]
CYBEREYES = [f"Cybereyes {i}" for i in range(1, 6)]
CYBEREARS = [f"Cyberears {i}" for i in range(1, 6)]
CHAMELEON = ["Chameleon skin, basic", "Chameleon skin, dynamic"]
PIGMENT = ["Skin pigmentation", "Skin pigmentation, permanent", "Skin pigmentation, temporary"]
HAIR = ["Hair growth", "Hair growth, full body", "Hair growth, head or small area", "Electrochromic hair"]

RULES = [
    (["Muscle replacement"], ["Muscle toner", "Muscle augmentation"], "Core p.287"),
    # Reaction / Initiative. Wired reflexes: nothing else that affects Reaction or Initiative (Core p.288), but its
    # wireless bonus allows reaction enhancers. Reaction enhancers: no other Reaction enhancement (Core p.287-288).
    # Synaptic booster: no other Reaction or Initiative enhancement (Core p.294), but synaptic booster acceleration
    # adds a rank to it (Body Shop p.98). Move-by-wire: no other augmentation that modifies Reaction, but its wireless
    # bonus allows reaction enhancers (Body Shop p.42). Catlike reflexes: no move-by-wire or cyber/bioware that
    # modifies Reaction (Body Shop p.103). The +4 augmented maximum still applies (rules.compute / Build tab).
    (WIRED, ["Synaptic booster", "Synaptic Booster Acceleration", "Suprathyroid gland", "Aggression pack"] + MBW,
     "Core p.287-288"),
    (["Synaptic booster"], ["Reaction enhancers", "Suprathyroid gland", "Aggression pack"] + MBW, "Core p.294"),
    (["Reaction enhancers"], ["Synaptic Booster Acceleration", "Suprathyroid gland", "Aggression pack"], "Core p.287-288"),
    (["Synaptic Booster Acceleration"], MBW, "Body Shop p.98"),
    (MBW, ["Suprathyroid gland", "Aggression pack", "Catlike reflexes"], "Body Shop p.42"),
    (["Catlike reflexes"], WIRED + ["Reaction enhancers", "Synaptic booster", "Suprathyroid gland"], "Body Shop p.103"),
    # muscle augmentation: nothing else that increases Strength; muscle toner: nothing else that increases Agility
    # (Core p.292-293; muscle replacement is covered above)
    (["Muscle augmentation"], ["Suprathyroid gland", "Aggression pack"], "Core p.292"),
    (["Muscle toner"], ["Enhanced articulation", "Suprathyroid gland", "Catlike reflexes"] + MBW, "Core p.292-293"),
    (WIRED, None, "one wired reflexes system"),
    (MBW, None, "one move-by-wire system"),
    (["Dermal plating"], ["Orthoskin"], "Core p.287, 293"),
    (LACING, None, "Core p.288"),
    (LACING, ["Bone density augmentation"], "Core p.288, 290"),
    (["Wings"], LACING + ["Bone density augmentation", "Skeletal pneumaticity"], "Body Shop p.66"),
    (["Prehensile foot", "Raptor foot"], None, "Body Shop p.47"),
    (["Prehensile foot", "Raptor foot"], ["Retractable skates", "Foot anchor"], "Body Shop p.47"),
    (["Snake fingers"], ["Keypad sequencing fingers", "Fingertip compartment", "Morphing fingerprints"], "Body Shop p.47"),
    (["Clean metabolism"], ["Tailored pheromones"], "Body Shop p.56"),
    (["Metabolic arrester"], ["Suprathyroid gland", "Adrenaline pump"], "Body Shop p.59"),
    (["Climate adaptation"], ["Dermal plating", "Greasy skin", "Insulation coat"] + CHAMELEON + PIGMENT, "Body Shop p.63"),
    (["Greasy skin"], ["Insulation coat", "Hair growth, full body"] + CHAMELEON + PIGMENT, "Body Shop p.64"),
    (["Insulation coat"], HAIR + CHAMELEON + PIGMENT, "Body Shop p.64"),
    (["Cat's eyes"], CYBEREYES, "Core p.293"),
    (["Hearing expansion"], CYBEREARS + ["Audio enhancement (ear)", "Audio Enhancement (4-6)", "Hearing enhancement", "Increased spectrum hearing"], "Body Shop p.68"),
]

def pairs(known):
    """[(item, incompatible item, source)] in both directions, only for names in `known`."""
    out = {}
    for items, other, src in RULES:
        for a in items:
            for b in (other if other is not None else items):
                if a == b: continue
                missing = [x for x in (a, b) if x not in known]
                assert not missing, f"incompat.py: unknown gear name(s) {missing}"
                out.setdefault((a, b), src); out.setdefault((b, a), src)
    return sorted([(a, b, s) for (a, b), s in out.items()], key=lambda t: (t[0].lower(), t[1].lower()))
