"""Chapter: Bioware, Geneware & Nanotech. Original write-ups: short summaries of what each item does in play, in our own
words. Where the exact numbers matter, the linked book page has the full rules."""
from fmt import natural as SORT, essence_text, stat

TITLE = "Bioware, Geneware & Nanotech"

INTRO = """Bioware is grown, not built: cultured organs, glands and tissue that improve the body from the inside. It costs
less Essence than comparable cyberware and is hard to detect, but it has no Capacity and can't be switched off.
<b>Cultured</b> bioware (brain and nervous system) is made for one recipient and costs more.

<p><b>Geneware</b> rewrites the body's own genes through treatments that take weeks or months. Most of it costs little or
no Essence. <b>Transgenics</b> borrow traits from animals and plants, and can leave the user looking less than human.</p>

<p><b>Nanotech</b> uses colonies of microscopic machines. A <b>nanohive</b> implant produces and controls colonies from
templates; <i>pre-built</i> colonies are cheaper but fixed, and <i>transient</i> nanites work for a while and then
break down. Kits apply nanites from outside the body.</p>"""

SYMBIONT = ("Endosymbiont", "Leech symbiont")
BIOWEAPON_SUBS = ("Bioweapons", "Allow o")
COSMETIC = {"Clean metabolism", "Dietware", "Hair growth", "Hair growth, full body", "Hair growth, head or small area", "Metahuman glamor",
            "Perfect eyes", "Skin pigmentation", "Skin pigmentation, permanent", "Skin pigmentation, temporary", "Gender/ethnicity modification",
            "Metatype change", "Minor modification", "Moderate modification", "Severe modification", "Troll/ork reduction", "Biochromatic tattoos"}
SURGE_SKIN = {"Bark", "Blubber", "Camouflage", "Camouflage (dynamic)", "Chameleon skin, basic", "Chameleon skin, dynamic", "Chemical repulsion",
              "Chloroplast", "Climate adaptation", "Defensive secretion", "Dragon hide", "Granite", "Greasy skin", "Insulation coat", "Rhino", "Thorns"}


def _cultured(g): return g["area"] == "Bioware" and ("Cultured" in g["sub"] or g["sub"] == "Er impulse")


def _sense(g): return g["area"] == "Bioware" and g["sub"].startswith("Biosenses")


def _weapon(g):
    return g["area"] == "Bioware" and (g["sub"] in BIOWEAPON_SUBS or g["name"].startswith(("Biospike", "Biosprayer", "Tusk", "Stinger", "Fangs (bioware)"))
                                       or g["name"] in ("Corrosive spit", "Horns (bioware)", "Natural venom", "Quills", "Striking callus"))


def _symbiont(g): return g["area"] == "Bioware" and g["name"].startswith(SYMBIONT)


def _cosmetic(g): return g["area"] == "Bioware" and (g["name"] in COSMETIC or "Posits racial" in g["sub"])


def _skin(g): return g["area"] == "Bioware" and g["name"] in SURGE_SKIN


SECTIONS = [
    ("Basic Bioware", lambda g: g["area"] == "Bioware" and not (_cultured(g) or _sense(g) or _weapon(g) or _symbiont(g) or _cosmetic(g) or _skin(g))),
    ("Cultured Bioware", lambda g: _cultured(g) and not (_weapon(g) or _symbiont(g))),
    ("Biosenses", lambda g: _sense(g) and not _weapon(g)),
    ("Dermal Alterations", _skin),
    ("Cosmetic Bioware & Body Sculpting", _cosmetic),
    ("Bioweapons", _weapon),
    ("Symbionts", _symbiont),
    ("Gene Therapy & Phenotype Alteration", lambda g: g["area"] == "Geneware" and g["sub"] != "Transgenics"
                                                     and g["name"] not in ("Skeletal pneumaticity", "Aggression pack", "Digitigrade legs")),
    ("Transgenics", lambda g: g["area"] == "Geneware" and (g["sub"] == "Transgenics" or g["name"] in ("Skeletal pneumaticity", "Aggression pack", "Digitigrade legs"))),
    ("Nanohives & Controllers", lambda g: g["area"] == "Nanotech" and g["name"] in ("Nanohive", "Distributed construction", "Nanite pilot program", "Precursor compounds")),
    ("Nanite Colonies", lambda g: g["area"] == "Nanotech" and "Colonies" in g["sub"]),
    ("Transient Nanites & Nanotech Kits", lambda g: g["area"] == "Nanotech" and "Colonies" not in g["sub"]
                                                   and g["name"] not in ("Nanohive", "Distributed construction", "Nanite pilot program", "Precursor compounds")),
]

SECTION_INTRO = {
    "Basic Bioware": "Organs, glands and tissue that work below the skin to make the body tougher, faster or more capable.",
    "Cultured Bioware": """Brain and nerve bioware grown from the recipient's own cells; the cell culture makes it more
expensive.""",
    "Biosenses": "New or sharpened senses, many copied from animals: heat, electricity, magnetism, smell and more.",
    "Dermal Alterations": """Body Shop's SURGE-style skin changes. They protect, camouflage or adapt the user, and are
usually obvious. Most don't combine with other skin augmentations.""",
    "Cosmetic Bioware & Body Sculpting": """Changes to appearance, from hair and skin colour to a new metatype look.
Many cost no Essence.""",
    "Bioweapons": """Natural weapons grown into the body: spikes, fangs, horns, stingers and sprayers. Most use Close
Combat (Unarmed); sprayers and spit use Exotic Weapons.""",
    "Symbionts": "Engineered organisms living in or on the body that trade nutrients for useful services.",
    "Gene Therapy & Phenotype Alteration": """Genetic treatments that take time to work (the treatment time is part of
the item). Some cure or protect, others tune the body and mind.""",
    "Transgenics": "Animal and plant genes spliced in for new abilities, often at a social cost.",
    "Nanohives & Controllers": """The hardware that makes and runs nanite colonies: the nanohive implant, a way to hide
it, the pilot programs that steer colonies, and the raw materials they are made from.""",
    "Nanite Colonies": """Colony templates for a nanohive, each with a cheaper pre-built version (a fixed colony that
can't be reprogrammed). Many are illegal.""",
    "Transient Nanites & Nanotech Kits": "One-off nanite applications and kits that apply nanites from outside the body.",
}

DEFAULT_COLS = [("Essence", essence_text)]
COLS = {
    "Bioweapons": [("Essence", essence_text), ("DV", lambda g: g.get("dv") or stat(g, r"DV (\w+)")),
                   ("AR", lambda g: g.get("ar") or stat(g, r"AR ([\d/—–-]+)"))],
    "Gene Therapy & Phenotype Alteration": [("Essence", essence_text), ("Treatment", lambda g: stat(g, r"Treatment Time ([^;,]+)"))],
}

E = {}
# ---------------- basic bioware
E.update({
    "Adrenaline pump": """A gland that floods the body with adrenaline on demand: a short boost to Strength, Agility,
Reaction and Willpower, followed by a crash. The boost is its rating.""",
    "Amplified immune system": "Adds its rating to Body when resisting disease. It doesn't combine with other immune-system changes.",
    "Balance receptor alteration": "Refined balance organs give a point of Edge on balance tests.",
    "Bone density augmentation": """Denser bones: extra Body when resisting damage, stronger unarmed hits and a higher
unarmed AR. It doesn't combine with bone lacing.""",
    "Cat's eyes": "Reshaped eyes with low-light vision and a reflective look.",
    "Chemical gland": """A gland that produces a chosen drug or toxin (bought separately, priced per 100 doses). It needs
an output option: spit, exhalation spray or a weapon reservoir.""",
    "Chemical gland: exhalation spray": "Lets a chemical gland spray its compound by breathing out.",
    "Chemical gland: expanded reservoir": "Lets a chemical gland store more doses.",
    "Chemical gland: mimic option": "Lets a chemical gland copy a compound it's exposed to.",
    "Chemical gland: spit": "Lets a chemical gland spit its compound at a target.",
    "Chemical gland: weapon reservoir": "Feeds the chemical gland's compound into a natural or implant weapon.",
    "Exhalation spray": "Output option for a chemical gland: spray the compound by breathing out.",
    "Spit": "Output option for a chemical gland: spit the compound at a target.",
    "Weapon reservoir": "Output option for a chemical gland: coat a weapon with the compound.",
    "Mimic option": "Chemical gland option that can reproduce compounds it's exposed to.",
    "Signal drug (per dose)": "A dose of the trigger drug that makes a chemical gland release its compound.",
    "Mimic signal drug (per dose)": "A forged trigger drug that sets off someone else's chemical gland.",
    "Enhanced articulation": """More flexible joints: +1 Agility and Edge when moving through cramped spaces.""",
    "Expanded volume": "Larger lung capacity; the rating helps with holding breath and with endurance.",
    "False front": """Artificial muscle groups that let the user change their whole appearance in minutes. Very
illegal.""",
    "Gills (freshwater, saltwater, air)": "Breathe underwater (choose the type of water).",
    "Hand and foot webbing": "Webbing between fingers or toes, implanted in pairs, for faster swimming.",
    "Joint replacement": "A regrown, strengthened joint (knee, shoulder, wrist), curing wear and injury.",
    "Metabolic arrester": "Slows the body almost to a stop: the user looks dead and needs far less air, food and time to bleed out.",
    "Muscle augmentation": "Adds its rating to Strength. It doesn't combine with other Strength augmentations such as muscle replacement.",
    "Muscle toner": "Adds its rating to Agility. It doesn't combine with other Agility augmentations.",
    "Nephritic screen": "Improved kidneys that filter toxins from the blood and help resist them.",
    "Nictitating membrane": "A clear inner eyelid that protects the eyes underwater and from irritants.",
    "Orthoskin": "Reinforced skin that adds its rating to Defense Rating. It doesn't combine with other skin augmentations that add Defense Rating.",
    "Platelet factories": "Faster blood clotting, so the user bleeds less from wounds.",
    "Quadmod": "Strengthened leg muscles, with a bonus to running and jumping per point of rating.",
    "Range expander": "Vocal change that throws the voice far or fools sound sensors.",
    "Replacement limb (cultured)": "A grown, fully natural replacement body part (see the cultured options).",
    "Replacement limb Type-0, finger/toe": "A grown replacement finger or toe.",
    "Replacement limb Type-0, full arm/leg": "A grown replacement full arm or leg.",
    "Replacement limb Type-0, hand/foot": "A grown replacement hand or foot.",
    "Replacement limb Type-0, partial arm/leg": "A grown replacement forearm or lower leg.",
    "Finger/nose/toe": "Cultured replacement of a finger, nose or toe.",
    "Partial arm/leg": "Cultured replacement of a forearm or lower leg.",
    "Full arm/leg": "Cultured replacement of a full arm or leg.",
    "Skin pocket": "A hidden pouch under the skin for small items.",
    "Sleep regulator": "The user needs far less sleep and doesn't suffer for it.",
    "Spidersilk gland": "Glands that spin strong silk thread for climbing, binding or making lines.",
    "Spinal realignment": "A strengthened spine, curing back problems and preventing wear for years.",
    "Suprathyroid gland": """A souped-up metabolism: +1 Agility, Body, Reaction and Strength, but the user eats twice as
much and lifestyle costs 25% more.""",
    "Symbiotes": "Microorganisms in the blood that speed up healing, by more per point of rating.",
    "Synthacardium": "A stronger heart that helps with physical effort and endurance.",
    "Tail, balance": "A grown tail that helps with balance.",
    "Tail, paddle": "A paddle-shaped tail for swimming.",
    "Tail, prehensile": "A grown tail that can grip.",
    "Tail, thagomizer": "A spiked tail usable as a weapon.",
    "Tail, whip": "A long whip-like tail usable as a weapon.",
    "Tailored critter pheromones": "Pheromones aimed at one chosen animal species, to calm or influence it.",
    "Tailored pheromones": "Pheromones that give the user's rating as a bonus to social tests in person.",
    "Toxin extractor": "A filtering liver that adds its rating to resisting toxins.",
    "Tracheal filter": "Filters in the windpipe that add their rating to resisting inhaled toxins.",
    "Vocal modification, banshee": "A voice that can scream at painful, disorienting volume.",
    "Vocal modification, growler": "A deep, menacing animal-like voice that helps intimidate.",
    "Vocal modification, range enhancer": "Extends the vocal range for singing and mimicry.",
    "Vocal modification, range expander": "Lets the user throw their voice or fool sound sensors.",
    "Wings": "Grown wings that allow flight.",
    "Vocal Expansion (1-3)": "No Future: raises the natural limit for Leadership and singing tests by its rating.",
})
# ---------------- cultured bioware
E.update({
    "Biolink": "A wireless datajack grown in the brain, giving a wireless Matrix connection without hardware.",
    "Cerebellum booster": "Adds its rating to Intuition.",
    "Cerebral booster": "Adds its rating to Logic.",
    "Damage compensator": """Blocks pain signals: the user ignores as many boxes of damage (Physical, Stun or both) as its
rating when working out wound modifiers.""",
    "Knowledge infusion": "Speeds up long-term memory so new knowledge sticks, making knowledge skills cheaper to learn.",
    "Mnemonic enhancer": "Better memory: a bonus on memory tests and to learning knowledge skills and languages.",
    "Myonuclear permanence": "Muscles keep their condition without exercise.",
    "Neuro-retention amplification": "Improved retention of training.",
    "Pain editor": "Shuts off pain entirely: the user ignores wound modifiers, but may not notice how hurt they are.",
    "Pulmonary arcane": "Short listing for the pulmonary arcane arrester.",
    "Pulmonary arcane arrester": "Evo's lung modification that helps resist airborne magical effects.",
    "Reception enhancer": "Better processing of sensory input, adding to Perception by its rating.",
    "Reflex recorder (Skill)": "Muscle memory for one chosen skill, raising it by one rank.",
    "Replacement limb (cultured), finger/nose/toe": "Cultured replacement finger, nose or toe.",
    "Replacement limb (cultured), full arm/leg": "Cultured replacement full arm or leg.",
    "Replacement limb (cultured), hand/foot": "Cultured replacement hand or foot.",
    "Replacement limb (cultured), partial arm/leg": "Cultured replacement forearm or lower leg.",
    "Reproductive replacement": "Restores reproductive function (removed by some augmentations).",
    "Synaptic booster": "Faster nerves: adds its rating to Reaction and to initiative dice. It doesn't combine with other Reaction boosters.",
    "Tough gut": "Digest almost any organic matter, which lowers the cost of necessities.",
    "Tremor reducer": "Steadies the hands, helping with aimed shots and fine work: the sniper's favourite.",
})
# ---------------- biosenses
E.update({
    "Awareness, basic": "New receptors around the skull that give the user a general sense of their surroundings.",
    "Awareness, tactical": "Advanced awareness, rated 1 to 3, for spotting threats and ambushes.",
    "Cognitive shield": """Helps the nervous system reject outside control of the body, such as hijacked implants or
mind-controlling effects.""",
    "Echolocation": "Sense surroundings by sound, like a bat, after training.",
    "Electrosense organs": """Sense electrical fields nearby (devices, engines, security systems). They don't combine with a
cyberskull or the awareness bioware.""",
    "Hearing enhancement": "Animal-like ears that hear into infrasound and ultrasound.",
    "Hearing expansion": "Hear a wider band of frequencies, from very low to ultrasonic.",
    "Magnetosense organ": "Sense magnetic fields and direction, like a migrating bird.",
    "Manasense": "Feel the presence of magic nearby.",
    "Setae (hands or feet)": "Gecko-like hairs on the hands or feet that help with climbing.",
    "Tactile sensitivity": "Finer touch on one hand-sized area, for detailed work and reading surfaces.",
    "Technosense": "Sense active electronic devices and wireless signals.",
    "Thermosense organs": "Snake-like heat-sensing pits that let the user perceive heat.",
    "Troll eyes": "Eyes reconstructed to give thermographic vision.",
    "Vomeronasal gland": "A sense of smell rivalling a bloodhound's.",
})
# ---------------- dermal alterations
E.update({
    "Bark": "Rough, bark-like skin that adds a little Defense Rating.",
    "Blubber": "A thick fat layer that protects against cold, but makes the user overheat easily.",
    "Camouflage": "Skin that shifts towards the background colour, helping Stealth while still.",
    "Camouflage (dynamic)": "Camouflage skin that keeps adjusting as the user moves.",
    "Chameleon skin, basic": "Slow, heat-based colour-change skin that helps with hiding.",
    "Chameleon skin, dynamic": "Faster colour-change skin that keeps up with movement.",
    "Chemical repulsion": "Sealed skin that resists contact chemicals, at the cost of normal sweating.",
    "Chloroplast": "Skin that photosynthesises, lowering the cost of necessities.",
    "Climate adaptation": "Adapted to hot or cold climates: Edge on Survival tests there and less fatigue from exposure.",
    "Defensive secretion": "Skin that oozes an irritating liquid when the user is threatened.",
    "Dragon hide": "Flame-resistant skin that protects against fire.",
    "Granite": "Stone-hard skin: +6 Defense Rating (not with worn armor), but clumsier fine manipulation.",
    "Greasy skin": "Slippery skin that helps escape grabs and restraints.",
    "Insulation coat": "A thick fur pelt for cold and water, with Edge on Survival tests in freezing places.",
    "Rhino": "Thick leathery skin that adds +3 Defense Rating.",
    "Thorns": "Skin covered in thorns: more AR in close combat and pain for anyone grabbing the user.",
})
# ---------------- cosmetic
E.update({
    "Biochromatic tattoos": "Tattoos linked to the nervous system that change with the user's mood or on command.",
    "Clean metabolism": "Improved digestion that keeps body odour and waste low.",
    "Dietware": "Limits how much food is absorbed, for weight control.",
    "Gender/ethnicity modification": "Extensive surgery that changes gender or ethnic appearance.",
    "Hair growth": "Hair grown where the user wants it.",
    "Hair growth, full body": "Hair or fur grown over the whole body.",
    "Hair growth, head or small area": "Hair grown on the head or another small area.",
    "Metahuman glamor": "Minor changes to muscles, joints and voice that make the user strikingly graceful and attractive.",
    "Metatype change": "Surgery to look like another metatype (only appearance; the metatype doesn't change).",
    "Minor modification": "A small body-sculpting change.",
    "Moderate modification": "A noticeable body-sculpting change.",
    "Severe modification": "A major body-sculpting change.",
    "Perfect eyes": "Corrected natural vision.",
    "Skin pigmentation": "Painted skin colours or patterns.",
    "Skin pigmentation, permanent": "Permanent skin colouring.",
    "Skin pigmentation, temporary": "Skin colouring that lasts about a week.",
    "Troll/ork reduction": "Surgery that makes an ork or troll look more human (not metavariants).",
})
# ---------------- bioweapons
E.update({
    "Biospike, blade": "A retractable bone blade grown from the arm.",
    "Biospike, claws": "Retractable bone claws.",
    "Biosprayer, blind": "Sprays a fluid that leaves the target Blinded.",
    "Biosprayer, confused": "Sprays a fluid that leaves the target Confused.",
    "Biosprayer, dazed": "Sprays a fluid that leaves the target Dazed.",
    "Biosprayer, nauseated": "Sprays a fluid that leaves the target Nauseated.",
    "Corrosive spit": "Spit acid at a target for chemical damage and the Corrosive status.",
    "Fangs (bioware), non-retractable": "Grown fangs for biting attacks.",
    "Fangs (bioware), retractable": "Grown fangs that retract when not in use.",
    "Horns (bioware)": "Grown horns for charging attacks; more AR with Strength 6 or more.",
    "Natural venom": """Venom glands for a delivery weapon (biospikes, fangs, quills, stingers or thorns). The venom causes
Stun damage and can leave the target Dazed and Poisoned.""",
    "Quills": "Sharp quills that raise close combat defence and can be used as a weapon.",
    "Stinger, large": "A large non-retractable stinger.",
    "Stinger, medium": "A medium stinger.",
    "Stinger, tiny": "A tiny stinger, mostly for delivering venom.",
    "Striking callus": "Toughened hands or feet that hit much harder than they look.",
    "Tusk, large": "Large tusks for goring.",
    "Tusk, medium": "Medium tusks.",
    "Tusk, small": "Small tusks.",
})
# ---------------- symbionts
for n, t in [("booster", "a general boost to health and stamina"), ("diagester", "better digestion and nutrition"),
             ("electrocore", "a bioelectric charge"), ("electroreceptor", "a sense for electrical fields"), ("gain", "faster muscle gain"),
             ("halcyon", "calm and stress relief"), ("mender", "faster healing"), ("slimworm", "weight control"), ("stalwart", "better endurance")]:
    E[f"Endosymbiont: {n}"] = f"An organism living inside the body that provides {t}."
for n, t in [("carapace", "adds a protective shell"), ("cleaner", "keeps the skin clean and healthy"), ("cypher", "stores data"),
             ("glow", "gives off light"), ("sac", "stores a chosen compound (bought per 100 doses)")]:
    E[f"Leech symbiont: {n}"] = f"An organism attached to the skin that {t}."
# ---------------- geneware
E.update({
    "Adapsin Therapy": "Reduces the Essence cost of cyberware installed afterwards by 10%.",
    "Age Rejuvenation: Leónization": "The famous, hugely expensive treatment that reverses ageing.",
    "Allergen Tolerance": "Removes an allergy.",
    "Alpha Factor": "+1 Charisma, but -1 die on all tests that use Magic.",
    "Arcane Inhibitor": "Makes the user harder for magic to affect, and less able to use it.",
    "Cancer Prevention": "Protects against cancer.",
    "Cellular Repair": "Repairs cell damage from age, radiation and toxins.",
    "Cerebellum Booster Enhancer": "Genetically improves a cerebellum booster's effect.",
    "Cerebral Booster Enhancer": "Genetically improves a cerebral booster's effect.",
    "Cold Adaptation": "Adapts the body to cold climates.",
    "Cosmetic Alteration": "Genetic changes to appearance.",
    "Cosmetic Body Makeover": "A full genetic body makeover.",
    "SHADO Cosmetic Body Makeover": "A full genetic makeover with false records, for shadow identities.",
    "Daredrenaline II": "Modified stress response that keeps the user calm and sharp in danger.",
    "Enhanced Senses": "Sharpens one sense: a bonus on Perception with it.",
    "Expanded Visual Range": "Adds low-light or thermographic vision genetically.",
    "Fear Response Dampener (basic)": "Lessens fear, helping against intimidation and Fear effects.",
    "Fear Response Dampener (enhanced)": "A stronger fear dampener.",
    "Genetic Optimization (attribute)": "Raises one Physical or Mental attribute's maximum by 1.",
    "Genetic Optimization (skill)": "Raises one active skill's maximum rating by 1.",
    "Genetic Regeneration": "Restores a lost body part by regrowing it.",
    "Genetic Regeneration (with implants)": "Regeneration for someone with implants in the way.",
    "Heat Adaptation": "Adapts the body to hot climates.",
    "High Altitude Adaptation": "Adapts the body to thin air at altitude.",
    "Hyper-Glucagon": "Faster energy release for short bursts of effort.",
    "Lifespan Extension": "Slows ageing and extends life.",
    "Metaposer": "Lets the user pass as a different metatype genetically.",
    "Myostatin Inhibitor": "Easier muscle growth from training.",
    "Narco": "Genetic tolerance to narcotics.",
    "NDI": "A genetic treatment with an illegal effect; see the book for details.",
    "NeoElastian": "+1 Body and +1 box on the Physical Condition Monitor.",
    "Optimized Trauma Response": "Better healing after injury, by rating.",
    "Pathogen Resistance (general)": "Better resistance to diseases in general.",
    "Pathogen Resistance (specific)": "Strong resistance to one disease.",
    "Pentachromacy": "Seeing more colours than a normal metahuman.",
    "Physical Vigor": "Restores youthful health and energy.",
    "Print Removal": "Removes fingerprints and other prints permanently.",
    "PuSHeD": "A cognitive genetic treatment; see the book for its effect.",
    "Qualia": "A mental genetic treatment; see the book for its effect.",
    "Radiation Tolerance": "Better resistance to radiation.",
    "Reakt": "Faster reactions through genetic tuning.",
    "Revitalization (initial)": "The first round of an anti-ageing treatment.",
    "Revitalization (follow-up)": "Follow-up anti-ageing treatment.",
    "Synaptic Booster Acceleration": "Genetically improves a synaptic booster, making time seem to slow.",
    "Synch": "Better coordination of senses and thought.",
    "Toxin Resistance (general)": "Better resistance to toxins in general.",
    "Toxin Resistance (specific)": "Strong resistance to one toxin.",
    # transgenics
    "Aggression pack": "+1 Reaction, +1 Strength and +1 Body, with Edge on intimidation, but an aggressive temperament.",
    "Animal olfaction": "An animal's sense of smell.",
    "Catlike reflexes": "+1 Reaction and +1 Agility, and Edge on balancing, falling and landing.",
    "Claws/talons": "Grown claws or talons.",
    "Digitigrade legs": "Legs reshaped genetically to stand on extended feet.",
    "Minor transgenic cosmetic infusion": "Small animal traits for looks.",
    "Moderate transgenic cosmetic infusion": "Clearly visible animal traits.",
    "Skeletal pneumaticity": "Hollow, light bird-like bones.",
    "Solus": "Plant-like photosynthesis, reducing the need for food.",
})
# ---------------- nanotech
E.update({
    "Nanohive": """The implant that builds and controls nanite colonies. Its rating limits how many colonies can be active
at once.""",
    "Distributed construction": "Splits a nanohive into smaller parts disguised as other implants, making it harder to find.",
    "Nanite pilot program": "Software that steers one nanite colony; its rating is limited by the controlling commlink's Data Processing.",
    "Precursor compounds": "The monthly raw materials a nanohive uses to build nanites.",
    "Etchers": "Nanites that etch patterns on the bones, such as a criminal SIN.",
    "Markers": "Microscopic data carriers for hiding valuable data on a courier.",
    "Nanoscanner": "A handheld scanner that detects nanites, by rating.",
    "Demolisher Spray Kit": "A spray of nanites that eats through materials.",
    "Demolisher Spray Refill": "A refill for the demolisher spray kit.",
    "Dynamic Handprint Kit": "Applies nanites that copy someone else's handprint.",
    "Dynamic Handprint Refill": "A refill for the dynamic handprint kit.",
    "Nanocosmetics Kit": "Nanite make-up that changes look on command.",
    "Nanocosmetics Refill": "A refill for the nanocosmetics kit.",
    "Nanopaste Disguise Kit": "Nanite paste that reshapes the face into a disguise.",
    "Nanopaste Disguise Refill": "A refill for the nanopaste disguise kit.",
    "Nanospy Kit": "Nanites that spy on a target.",
    "Nanospy Refill": "A refill for the nanospy kit.",
    "Nanotat Spray Kit": "Sprays nanite tattoos that can change.",
    "Nanotat Spray Refill": "A refill for the nanotat spray kit.",
    "Savior Medkit": "A medkit using medical nanites.",
    "Savior Medkit Refill": "A refill for the Savior medkit.",
    "Universal Sealant Kit": "Nanite goo that spreads over about a metre and seals it.",
    "Universal Sealant Refill": "A refill for the universal sealant kit.",
})
for n, t in [("Anti-Rad", "protect against radiation"), ("Augmented Neural Network", "speed up thought and reactions"),
             ("Bio-Response Override", "override the body's natural responses"), ("Control Rig Booster", "improve a control rig"),
             ("Demolishers", "eat away at materials"), ("Dynamic Features", "reshape the face for disguise and copy biometrics"),
             ("Dynamic Handprints", "copy other people's handprints"), ("Extracellular Reinforcement", "toughen tissue against damage"),
             ("Gastrocutter", "attack a victim's digestive system"), ("Implant Medic", "repair the host's implants"),
             ("Limbic Neural Amplifier", "boost emotional and instinctive responses"), ("Nano Health Suites", "keep the host healthy"),
             ("Nanite Hunter", "hunt down other nanites"), ("Nanotattoos", "form changeable tattoos"),
             ("Neocortical Neural Amplifier", "boost higher thinking"), ("Neural Pattern Reinforcement", "strengthen neural patterns"),
             ("Neurochemical Regulator", "balance brain chemistry"), ("Neuromuscular Amplifier", "strengthen nerve-muscle links"),
             ("Oxyrush", "supply extra oxygen"), ("Savior System", "treat injuries from inside"), ("Tech Blast", "attack electronics"),
             ("Tech Infestation", "infest and take over electronics"), ("Toughskin", "harden the skin")]:
    E[n] = f"A nanite colony template whose nanites {t}."
    E[f"{n} (pre-built)"] = f"A pre-built {n} colony: cheaper, but fixed."
ENTRIES = E
