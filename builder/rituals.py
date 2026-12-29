# Rituals (user's request, Dec 2026): learned like spells and at the same Karma cost (Core p.143), so they share the spell list and
# its free picks (Core p.65: "spells or rituals"; Companion p.29: spells, alchemical formulas and rituals). Hand-checked from the
# books' ritual headings; the toxic rituals (Deus ex Arcana p.169-170) and Body Shop's embryo ritual (p.153) aren't included.
# (name, keywords, threshold, source, printed page); build.py adds them to SPELLS as category "Ritual" (Drain column: the threshold).
RITUALS = [
    ("Circle of Healing", "Anchored, Spell", "7", "Core (HK)", 144),
    ("Circle of Protection", "Anchored", "6", "Core (HK)", 144),
    ("Curse", "Material Link, Spell", "5", "Core (HK)", 145),
    ("Prodigal Spell", "Spell, Spotter", "6", "Core (HK)", 145),
    ("Remote Sensing", "Spell, Spotter", "5", "Core (HK)", 145),
    ("Renascence", "Anchored, Spell", "6", "Core (HK)", 145),
    ("Ward", "Anchored", "6", "Core (HK)", 145),
    ("Watcher", "Minion", "4", "Core (HK)", 146),
    ("Exorcism Rites", "Spotter", "5", "Deus ex Arcana", 107),
    ("Hoist", "Anchored, Spell", "6", "Deus ex Arcana", 108),
    ("Homunculus Awaken", "Minion", "5", "Deus ex Arcana", 108),
    ("Lost and Found", "Anchored, Material Link", "3 + Object Resistance", "Deus ex Arcana", 108),
    ("Manifestation of Desire", "Anchored or Material Link", "7", "Deus ex Arcana", 108),
    ("Realm of Healing Energy", "Anchored", "7", "Deus ex Arcana", 108),
    ("Sealing Ritual", "Spell", "4", "Deus ex Arcana", 109),
    ("Stories of our Ancestors", "Spell", "5", "Deus ex Arcana", 109),
    ("Telling of Tales", "Spell", "5", "Deus ex Arcana", 109),
    ("Triage", "Anchored, Spell", "6", "Deadly Arts", 173),
    ("Circle of Defense", "Anchored", "8", "Deadly Arts", 173),
    ("Augury and Sortilege", "Material Link; needs Divination", "8", "Street Wyrd", 119),
    ("Spell Ward", "Anchored", "4", "Smooth Operations", 110),
]
assert len({r_[0] for r_ in RITUALS}) == len(RITUALS)
