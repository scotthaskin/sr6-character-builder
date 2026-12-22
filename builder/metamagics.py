# Metamagics (user's request, Dec 2026): learned one per initiate grade (Core p.166), instead of which an adept or mystic adept may take
# a power point (Core p.168: the "Grades taken as power points" box, not a row here). Hand-checked from the books' headings; summaries in
# our own words. Who may learn one: "adept" (adepts and mystic adepts: the books' "Adepts Only"), "magician" (spellcasting / summoning /
# enchanting / ritual techniques: full and aspected magicians, mystic adepts; "(guess)" where the text doesn't say), "awakened" (any
# initiate). Unless noted a metamagic can be learned only once (Core p.166); `multi` = may be learned again.
# (name, who, source, printed page, multi, summary)
METAMAGICS = [
    # Core p.167-168
    ("Adept Centering", "adept", "Core", 167, False, "A centering action denies opponents Edge from the surroundings or illusions."),
    ("Centering", "magician", "Core", 167, False, "A centering activity adds the Initiate Grade to Drain resistance."),
    ("Fixation", "magician", "Core", 167, False, "Karma put into an alchemical preparation slows its decay (revised in Deus ex Arcana p.111)."),
    ("Flexible Signature", "awakened", "Core", 167, False, "Astral signatures can be changed or made to fade faster."),
    ("Masking", "awakened", "Core", 168, False, "Hides or disguises the initiate's aura."),
    ("Quickening", "magician", "Core", 168, False, "Makes a sustained spell permanent with Karma."),
    ("Shielding", "magician", "Core", 168, False, "Counterspelling also protects against mana-based critter powers and rituals (guess: needs Sorcery)."),
    ("Spell Shaping", "magician", "Core", 168, False, "Shapes an area spell to leave out part of the area."),
    # Street Wyrd p.84-85: adept metamagics
    ("Animal Attunement", "adept", "Street Wyrd", 84, False, "A bond with animals: bonuses when dealing with them."),
    ("Astral Projection (adept)", "adept", "Street Wyrd", 84, False, "An adept with Astral Perception can project into the astral plane."),
    ("Finding Your Way", "adept", "Street Wyrd", 84, False, "Gains an adept way (Street Wyrd p.76) without paying for it."),
    ("Infusion", "adept", "Street Wyrd", 84, False, "Shares an adept power's effect with another person for a while."),
    ("Item Attunement", "adept", "Street Wyrd", 84, True, "Attunes an item so it works with the adept's powers (Missions: one item each time it's learned)."),
    ("Virtuoso", "adept", "Street Wyrd", 85, False, "Artistic performances carry a magical emotional effect."),
    # Street Wyrd p.117-124: metamagic techniques
    ("Cleansing", "magician", "Street Wyrd", 117, False, "Removes astral signatures and background count (guess: magicians)."),
    ("Divination", "awakened", "Street Wyrd", 117, False, "Glimpses of the future through a divination ritual (guess: any initiate)."),
    ("Durable Astral Form", "awakened", "Street Wyrd", 119, False, "The astral form holds up better while projecting."),
    ("Extended Masking", "awakened", "Street Wyrd", 119, False, "Masking extends to foci, spells and companions (needs Masking)."),
    ("Improved Astral Form", "awakened", "Street Wyrd", 119, False, "Better astral combat while projecting."),
    ("Paradigm Shift", "magician", "Street Wyrd", 119, True, "Switches the magician's tradition (may be learned again for each shift)."),
    ("Psychometry", "awakened", "Street Wyrd", 120, False, "Reads the history of an object's astral impressions."),
    ("Channeling", "magician", "Street Wyrd", 121, False, "Lets a spirit possess the magician's body."),
    ("Exorcism", "magician", "Street Wyrd", 121, False, "Drives a possessing spirit out."),
    ("Great Form Channeling", "magician", "Street Wyrd", 122, False, "Channels a great form spirit (needs Channeling)."),
    ("Invocation", "magician", "Street Wyrd", 122, False, "Summons great form spirits."),
    ("Master Summoner", "magician", "Street Wyrd", 122, False, "Better control over summoned spirits."),
    ("Absorption", "magician", "Street Wyrd", 122, False, "Counterspelling soaks up spell energy for the magician's own use."),
    ("Reflection", "magician", "Street Wyrd", 123, False, "Counterspelling sends a spell back at its caster."),
    ("Severing", "magician", "Street Wyrd", 123, False, "Cuts a sustained spell's link to its caster."),
    ("Resilient Artificing", "magician", "Street Wyrd", 124, False, "Foci made by the initiate resist damage and dispelling."),
    ("Advanced Rites", "magician", "Street Wyrd", 124, False, "Ritual bonuses for the ritual leader."),
    ("Efficient Ritual", "magician", "Street Wyrd", 124, False, "Rituals take less time."),
    ("Sympathetic Linking", "magician", "Street Wyrd", 124, False, "Rituals can target through a sympathetic link."),
    ("Sacrifice", "magician", "Street Wyrd", 156, False, "Blood magic: generates Blood Magic Points (Missions: Life Blood Magic only)."),
    # Deus ex Arcana p.110-111 (astral constructs) and p.168 (toxic magicians)
    ("Filtering", "magician", "Deus ex Arcana", 110, False, "An astral construct that filters background count (guess: magicians)."),
    ("Accumulator", "magician", "Deus ex Arcana", 110, False, "An astral construct that stores mana."),
    ("Blood Accumulator", "magician", "Deus ex Arcana", 111, False, "An accumulator fed by blood magic (needs Sacrifice)."),
    ("Anchoring", "magician", "Deus ex Arcana", 111, False, "Anchors spells into an object to go off later."),
    ("Corruption", "awakened", "Deus ex Arcana", 168, False, "Toxic magicians only: corrupts the mana around them."),
    ("Taint", "awakened", "Deus ex Arcana", 168, False, "Toxic magicians only: needed for toxic rituals."),
    # Deadly Arts p.172-173
    ("Spell Blade", "magician", "Deadly Arts", 172, False, "Channels a spell through a melee weapon (guess: magicians)."),
    ("Spell Grenade", "magician", "Deadly Arts", 172, False, "Stores a spell to be thrown and set off later, like a preparation."),
    ("Stealth Effect", "magician", "Deadly Arts", 173, False, "Hides a spell's visible effect until it hits; costs a Minor Action and +2 Drain."),
    # Smooth Operations p.112
    ("Charlatan", "awakened", "Smooth Operations", 112, False, "Passes the initiate off as a different kind of magic user (guess: any initiate)."),
    ("Astral Bluff", "awakened", "Smooth Operations", 112, False, "Bluffs on the astral plane."),
    ("Astral Scrutiny", "awakened", "Smooth Operations", 112, False, "Reads people better by assensing."),
    ("Astral Camouflage", "awakened", "Smooth Operations", 112, False, "Blends the aura into its surroundings."),
    ("Empathy", "awakened", "Smooth Operations", 112, False, "Senses the emotions of living and astral beings."),
    # Body Shop p.173
    ("Cybermancy", "magician", "Body Shop", 173, False, "Keeps a body alive with little or no Essence (needs Cleansing, Sacrifice and Invocation)."),
]
METAMAGIC_WHO_MSG = {"adept": "Adepts and mystic adepts only", "magician": "Magicians only (spellcasting / summoning)", "awakened": "Initiates only (needs Magic)"}
assert len({m[0] for m in METAMAGICS}) == len(METAMAGICS)
