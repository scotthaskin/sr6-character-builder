"""Chapter: Cyberware. Original write-ups: short summaries of what each item does in play, in our own words."""
from fmt import natural as SORT, essence_text, capacity_text, stat

TITLE = "Cyberware"

INTRO = """Cyberware is machinery built into the body. Every implant costs <b>Essence</b>, and lost Essence lowers Magic
and Resonance and can't be recovered. Implants come in grades (standard, used, alphaware, betaware, deltaware) that
change their Essence cost, price and Availability.

<p>Cybereyes, cyberears and cyberlimbs have <b>Capacity</b>: room for further enhancements, which then use Capacity
instead of Essence. An enhancement's Capacity cost is shown in brackets, such as [2]. Each one has to go in the right
body part: eye gear in cybereyes, hand gear in a hand, forearm or arm. Many implants have a <b>wireless bonus</b>
that only works while they are connected to the Matrix.</p>

<p>Body Shop adds <b>cyberware overdrive</b>: pushing an implant past its limits for one test, usually for extra dice
including a wild die, at some risk to the implant.</p>"""

IMPLANT_WEAPONS = {"Buzzsaw", "Crab claw", "Fangs", "Flametosser", "Goring horns", "Heavy implanted weapon", "Oral slasher", "Shotgun knee",
                   "Tesla coil", "Wrist shield", "Wrecker (implant)", "Extra fuel capacity (5 shots)", "Fuel (per 5 shots)", "Replacement battery (5 shots)",
                   "Grapple gun implant"}
SECURITY = {"Anti-tamper", "Kill switch", "Killswitch (1 dose)", "Cortex area bomb", "Cortex bomb, area", "Cortex bomb, kink", "Cortex bomb, micro",
            "Cortex kink bomb", "Cortex microbomb", "Cyber restraint", "Headjammers"}
LIMB_BODIES = ("Cyberlimb:", "Additional cyberarm", "Digitigrade leg", "Primitive cyberlimb", "Lower body replacement", "Cybertail")


def _limb_body(g): return g["area"] == "Cyberlimbs" and g["name"].startswith(LIMB_BODIES)


def _limb_mod(g):
    return (g["area"] == "Cyberlimbs" and g["cat"] == "Cyberlimb" and not _limb_body(g)) or g["sub"] == "Cyberlimb accessory"


def _implant_weapon(g): return g["cat"] == "Implant Weapon" or g["sub"] == "Implant weapon" or g["name"] in IMPLANT_WEAPONS


def _headware(g):
    return g["area"] == "Cyberware" and g["sub"] in ("Headware", "Digitally") and not _implant_weapon(g) and g["name"] not in SECURITY


SECTIONS = [
    ("Headware", _headware),
    ("Eyeware", lambda g: g["area"] == "Cyber Eyeware"),
    ("Earware", lambda g: g["area"] == "Cyber Earware"),
    ("Bodyware", lambda g: g["area"] == "Cyberware" and not (_headware(g) or _implant_weapon(g) or _limb_mod(g) or g["name"] in SECURITY)),
    ("Cyberlimbs", _limb_body),
    ("Cyberlimb Enhancements & Accessories", _limb_mod),
    ("Implant Weapons", lambda g: (g["area"] in ("Cyberware", "Cyberlimbs")) and _implant_weapon(g) and not _limb_mod(g)),
    ("Security & Control Implants", lambda g: g["name"] in SECURITY),
]

SECTION_INTRO = {
    "Headware": "Implants in and around the skull: Matrix and rigging interfaces, skill systems and enhanced senses.",
    "Eyeware": """Cybereyes replace both eyes and come in ratings 1 to 5 (No Future adds obviously artificial 5 and 6
models), each with more Capacity. They include a camera and image link. The enhancements below fit into that Capacity,
or can be implanted on their own for Essence.""",
    "Earware": """Cyberears replace both ears and work the same way: higher ratings bring more Capacity for the
enhancements listed here. All cyberears give an edge against opponents whose hearing is impaired.""",
    "Bodyware": "Implants in the torso, skin, skeleton and nervous system.",
    "Cyberlimbs": """A cyberlimb replaces part of the body. Full limbs (arm, leg, torso) have their own Strength and
Agility of 2, raised by enhancements; partial limbs (hand, forearm, foot, lower leg) and skulls have none. Each full
limb adds a box to the Physical Condition Monitor. <i>Obvious</i> limbs are clearly machines and have more Capacity;
<i>synthetic</i> limbs pass for flesh. A character has at most one arm and one leg part per side.""",
    "Cyberlimb Enhancements & Accessories": """Upgrades that go into a cyberlimb's Capacity. Strength, Agility and armor
upgrades count only for actions that use that limb.""",
    "Implant Weapons": """Weapons built into the body or into a cyberlimb. In a cyberlimb they use its Capacity, otherwise
Essence. Retractable versions are hidden until used.""",
    "Security & Control Implants": """Implants that are put into people, not chosen by them: bombs, kill switches and
restraints used by employers, prisons and airport security.""",
}

COLS_WARE = [("Essence", essence_text), ("Capacity", capacity_text)]
COLS = {
    "Implant Weapons": COLS_WARE + [("DV", lambda g: g.get("dv") or "—"), ("AR", lambda g: g.get("ar") or "—")],
}
DEFAULT_COLS = COLS_WARE

ENTRIES = {
    # ---------------- headware
    "Attention coprocessor": """A cranial processor that sharpens focus. Its rating helps the user notice things and also
adds to Surprise tests.""",
    "Casemodding": """Custom artwork, lights and AR decoration on visible cyberware. It makes chrome a fashion statement
and raises the user's Social rating among people who appreciate it.""",
    "Commlink implant": """A commlink built into the head (bought separately and added to the price). It can't be dropped
or taken away and works hands-free through thought.""",
    "Control rig": """The rigger's core implant. It lets the user jump into rigged vehicles, drones and other devices with a
rigger interface and control them directly, and includes a retractable cable for wired links. Each point of rating
costs a full point of Essence.""",
    "Cosmetic implants": """Adjustable implants that reshape one area of the body on demand. Mostly for looks, they also
help with social situations and disguise.""",
    "Cranial sculpting": """Cybernetic reshaping of the face and head into animal-like features, a popular body-mod
alternative to genuine metagenic changes.""",
    "Cyberdeck implant": """A cyberdeck housed in the head or a cyberskull (the deck is bought separately). It's always
with the decker and hard to find or take away.""",
    "Cyberjack 1": """A neural Matrix interface that gives a decker Data Processing 4 / Firewall 3 and +1 initiative die in
VR, and unlocks the Matrix Edge actions reserved for cyberjack users.""",
    "Cyberjack 2": "As the cyberjack 1, with Data Processing 5 / Firewall 4 and +1 initiative die in VR.",
    "Cyberjack 3": "Data Processing 6 / Firewall 5 and +1 initiative die in VR.",
    "Cyberjack 4": "Data Processing 7 / Firewall 6 and +2 initiative dice in VR.",
    "Cyberjack 5": "Data Processing 8 / Firewall 7 and +2 initiative dice in VR.",
    "Cyberjack 6": """The best cyberjack: Data Processing 9 / Firewall 8 and +2 initiative dice in VR, at 3 points of
Essence.""",
    "Datajack": """A universal data port in the head for a direct cable connection to devices. It allows direct neural
control and avoids wireless exposure.""",
    "Datalock": """A sealed datajack that turns the user into a walking data safe for couriers and spies. Its rating is
its Device Rating, it isn't wireless, and the data is guarded even from the user.""",
    "Increased spectrum nor Action": """An implanted sensor upgrade from Body Shop; see the book for its exact effect.""",
    "Infrasound emitter": """Emits sound below the range of normal hearing. It can unsettle people nearby and allows speech
only augmented ears can hear. The wireless bonus lets the user choose who is affected.""",
    "Math SPU": """A sub-processor that handles calculations. It helps with tests that depend on hard maths, such as
engineering, navigation and hacking calculations.""",
    "Olfactory booster": """A greatly improved sense of smell that can identify, record and replay scents, even emotions in
sweat. It gives Edge on smell-based Perception; wireless, its rating adds dice too.""",
    "Simrig implant": """Records the user's full sensory experience as simsense, for entertainment, evidence or
training.""",
    "Skilljack": """Runs skillsofts in the brain. Knowsofts and linguasofts work as the user's own skills; activesofts need
skillwires as well. The rating limits each skill, and all running skills together can't pass twice the rating.""",
    "Taste booster": """Enhanced taste that can also experience taste tracks in AR and VR. It gives Edge on taste-based
Perception; wireless, its rating adds dice.""",
    "Tooth compartment": """A hollow tooth that hides a tiny item, or a breakable version that triggers something when bitten
(a tracking signal, or a poison).""",
    "Ultrasound sensor": """An implanted ultrasound sensor that replaces normal vision while it's on, letting the user
'see' with sound in darkness and smoke.""",
    "Voice modulator": """Total control of the voice: volume up to 100 dB, perfect pitch, and convincing impressions or
replays of recorded voices.""",
    "Electrochromic hair": """Hair made of colour-changing filaments that can show any colour or even images, and change
length.""",
    # ---------------- eyeware
    "Cybereyes 1": "Rating 1 cybereyes: Capacity 1 for enhancements, built-in camera and image link.",
    "Cybereyes 2": "Rating 2 cybereyes with Capacity 4.",
    "Cybereyes 3": "Rating 3 cybereyes with Capacity 8.",
    "Cybereyes 4": "Rating 4 cybereyes with Capacity 12.",
    "Cybereyes 5": "Rating 5 cybereyes with Capacity 16, the best that still pass for natural eyes.",
    "Cybereyes 5 (expanded)": "An obviously artificial rating 5 model from No Future with Capacity 20.",
    "Cybereyes 6 (expanded)": "An obviously artificial rating 6 model from No Future with Capacity 24.",
    "Flare compensation": """Shields the eyes from glare and blinding flashes. It cuts the penalty from flash effects and
can give Edge against opponents without similar protection.""",
    "Image link": "Shows text, images and video in the user's field of view, the basis of AR.",
    "Light emitters": "Lights in the eyes that give low-light, black light or coloured illumination.",
    "Low-light vision (eye)": "Implanted low-light vision: see in very dim light.",
    "Microscopic lenses": """Magnification for very small detail, giving Edge on fine work such as surgery or electronics
repair.""",
    "Ocular drone": """One eye is a tiny flying drone. It works as a normal cybereye until removed, then is flown like a
drone. It is clearly artificial.""",
    "Retinal duplication": """Stores recorded retinas and copies them to fool retinal scanners: an Opposed test of its
rating against the scanner's. Highly illegal.""",
    "Rolling video recorder": """Keeps the last stretch of what the eyes see on a loop. A Minor Action saves it for
good.""",
    "Smartlink (eye)": """An implanted smartlink that links the eyes to a smartgun system, giving the smartlink bonuses with
compatible weapons.""",
    "Spider eyes": """Clusters of simple extra eyes, good at spotting movement around the user. They go in a cyberskull,
not in cybereyes.""",
    "Thermographic vision (eye)": "Implanted thermographic vision: see heat.",
    "Vision Enhancement (4-6)": """No Future's higher-rated vision enhancement (ratings 4-6), using twice its rating in
Capacity.""",
    "Vision enhancement (eye)": "Implanted vision enhancement that adds dice to visual Perception.",
    "Vision magnification (eye)": "Implanted optical zoom.",
    # ---------------- earware
    "Cyberears 1": "Rating 1 cyberears: Capacity 1 for enhancements, with a built-in sound link.",
    "Cyberears 2": "Rating 2 cyberears with Capacity 4.",
    "Cyberears 3": "Rating 3 cyberears with Capacity 8.",
    "Cyberears 4": "Rating 4 cyberears with Capacity 12.",
    "Cyberears 5": "Rating 5 cyberears with Capacity 16.",
    "Cyberears 5 (expanded)": "An obviously artificial rating 5 model from No Future with Capacity 20.",
    "Cyberears 6 (expanded)": "An obviously artificial rating 6 model from No Future with Capacity 24.",
    "Antennae": """Visible antennae on the head that boost the user's wireless reception. They only work while wireless is
on.""",
    "Audio Enhancement (4-6)": "No Future's higher-rated audio enhancement (ratings 4-6), using twice its rating in Capacity.",
    "Audio enhancement (ear)": "Implanted audio enhancement that adds dice to hearing-based Perception.",
    "AudioTune (1-6)": "No Future voice and audio tuning implant, rated 1 to 6.",
    "AudioTune, hacked (1-6)": "A hacked AudioTune that can mimic other people's voiceprints, which makes it illegal.",
    "Balance augmenter": "Improves the inner ear's balance: a bonus die on balance-related tests such as climbing or landing.",
    "Damper": "Protects against sudden loud noise, reducing the Deafened status by one level each time it's applied.",
    "Increased spectrum hearing": """Hearing from deep infrasound to high ultrasound. Combined with voice implants it
allows speech that ordinary ears can't hear.""",
    "Orientation system": "Keeps track of direction and position, so the user always knows where they are.",
    "Perfect pitch": """Gives Edge on musical performance; wireless, it syncs with instruments and makes Edge boosts on
performances cheaper.""",
    "Rolling audio recorder": "Keeps the last minute of what the ears hear on a loop; a Minor Action saves it.",
    "Select sound filter": """Filters out background noise and picks out specific sounds or words. It holds as many sound
patterns as its rating.""",
    "Sound link": "Plays audio from the user's devices straight into the cyberears.",
    "Spatial recognizer (ear)": "Implanted spatial recognizer that pinpoints where sounds come from.",
    "Translation ear": """Translates speech it hears in real time and plays the translation to the user, like the brand-name
Translat-Ear.""",
    "Vestibular stabilizer": "Makes the user immune to the Nauseated status, from motion sickness to spinning.",
    # ---------------- bodyware
    "Accepted": """A transgenic modification (Body Shop) that makes the user look less than human. It gives Karma like a
negative quality, but brings social penalties with ordinary metahumans and makes the user easier to remember.""",
    "Auto-injector": """Holds one dose of a drug or medicine and releases it on command. It is refilled through an external
port.""",
    "Biomonitor (cyberware)": """An implanted biomonitor that tracks vital signs, taking the user's other augmentations into
account. Wireless, it syncs with auto-injectors.""",
    "Biowaste storage": """Stores bodily waste internally for days at a time. Wireless, it warns a biomonitor of toxins or
disease.""",
    "Bone lacing (aluminum)": """Metal-reinforced bones: extra Body to resist Physical damage, Physical unarmed damage and
more weight. Only one kind of bone lacing can be installed.""",
    "Bone lacing (plastic)": "The lightest bone lacing, with the smallest bonus to resisting damage.",
    "Bone lacing (titanium)": "The strongest bone lacing, with the biggest bonus to resisting damage and the highest Essence cost.",
    "Chameleon processor": "Upgrades skin toner to show patterns and match surroundings closely, for camouflage.",
    "Cyberfins": """Retractable webbing in the hands or feet, implanted in pairs. Deployed, they give Edge on swimming and
add 2 m per round to swimming speed. A Minor Action deploys or retracts them.""",
    "Cybergills": "Lets the user breathe underwater, even at depths where tanks become impractical.",
    "Cyberwings": """Folding mechanical wings about the size of a backpack. Extended, they allow flight at 10/30/+3 for a
limited time based on Body, but they make tight spaces and doorways awkward.""",
    "Dermal plating": """Hard plates bonded to the skin give Defense Rating equal to the rating. They're obvious and don't
combine with other skin augmentations that add Defense Rating.""",
    "Dream link": "Records dreams as simsense for playback, used for entertainment, therapy or monitoring.",
    "Drone rack": """A body-mounted rack with Capacity for implanted mini, micro and small drones that launch from the
user's body.""",
    "Expanded reservoir (auto-injector)": "An add-on that lets an auto-injector hold five doses of one drug.",
    "False face": """Lets the user reshape their face into another look of the same metatype in about a minute: a powerful
disguise tool.""",
    "Fingertip compartment": """A hidden storage space in a fingertip for tiny items such as a datachip, tag or micro-drone.
Taking things in or out is a Major Action.""",
    "Flex hands": """Reshapeable hand bones that help with slipping out of restraints. They can't go into cyberhands or
hands with other bone augmentations.""",
    "Foot anchor": """Spikes that fire from the feet into the floor, holding the user in place (Immobilized) against being
moved or knocked down. A Minor Action fires or retracts one.""",
    "Gastric pulverizer": """A grinding stomach that can digest almost anything, including inorganic matter, and can't be
made to vomit.""",
    "Grey Mana armor": """A runic upgrade to dermal plating. Each point of rating adds a boosted defense die against spells
and magical effects aimed at the user.""",
    "Internal air tank": """Replaces part of a lung with an air reserve for up to (rating) hours, for long underwater work
and full protection from inhaled toxins while in use.""",
    "Internal router": "A built-in router that improves the user's defence against Matrix attacks on their devices.",
    "Keypad sequencing fingers": """Fingers that split into sixteen probes to crack keypad maglocks: an Opposed test of the
implant's rating against the lock's.""",
    "Magnetic system": """Electromagnets in the skeleton let the user stick to ferrous metal, or metal objects to them. One
per limb and up to two in the torso.""",
    "Matrix visualizer": "Turns the user's imagination into Matrix icons and AR art, a tool for designers and sculptors of VR.",
    "Medullan Parallel": """Double Clutch's parallel simsense processors: each point of rating adds to Intuition, but only
in VR.""",
    "Morphing fingerprints": """Synthetic fingertips that copy other fingerprints. Scanners make an Opposed test against the
implant's rating to spot the fake.""",
    "Move-by-wire system 1": """Body Shop's successor to wired reflexes: +2 Reaction, +2 Agility and extra Minor Actions for
movement. It can't be switched off and doesn't combine with other Reaction augmentations.""",
    "Move-by-wire system 2": "The stronger move-by-wire system: +4 Reaction, +4 Agility and more movement actions.",
    "Muscle replacement": """Synthetic muscle that raises Strength and Agility by its rating. It doesn't combine with other
muscle augmentations.""",
    "Nutrition storage system": "Reservoirs of food paste and water, a day's supply per point of rating.",
    "Radar sensor": """An implanted radar that works like an ultrasound sensor in a 60-degree arc, seeing through smoke and
darkness.""",
    "Reaction enhancers": """Replaced vertebrae that add their rating to Reaction. They don't combine with other Reaction
boosters, except a wireless wired reflexes system.""",
    "Retractable claws": "Claws that extend from the fingers for close combat and slide back out of sight.",
    "Sensor dazzler": """Emits signals that confuse sensors trying to scan the user. It needs wireless to work at
all.""",
    "Skill hardwires": """A built-in single skill at its rating, with its own processors (no skilljack needed). As with
skillwires, the user can't gain or spend Edge on those tests.""",
    "Skillwires": """Neuromuscular controllers that let activesofts from a skilljack drive the body, up to the skillwires'
rating.""",
    "Skin toner": """Colour-changing skin. The user can change their apparent skin tone, though not to fine patterns
(that needs a chameleon processor).""",
    "Simsense Interface": "Double Clutch implant for VR users, rated 1 to 6; see the book for the exact effect.",
    "Smuggling compartment": """A hidden storage space in the body (between ribs, in a hip or shoulder blade) for items too
big for a fingertip compartment.""",
    "Speed Booster": """Movement processors that let the user take the Move and Avoid Incoming Minor Actions one more time
per round per point of rating, without changing movement rate.""",
    "Touchlink": "Implants that let the user feel texture and touch through connected devices; bought in pairs.",
    "Wired reflexes 1": "Boosted nerves: +1 Reaction and +1 initiative die. Doesn't combine with other Reaction boosters.",
    "Wired reflexes 2": "+2 Reaction and +2 initiative dice.",
    "Wired reflexes 3": "+3 Reaction and +3 initiative dice.",
    "Wired reflexes 4": "+4 Reaction and +4 initiative dice, the top model, with an Essence cost to match.",
    # ---------------- cyberlimbs
    "Cyberlimb: Arm (obvious)": "A full cyberarm that is clearly a machine: Capacity 15.",
    "Cyberlimb: Arm (synthetic)": "A full cyberarm made to look natural: Capacity 8.",
    "Cyberlimb: Foot (obvious)": "An obvious cyberfoot, Capacity 4. A partial limb, so no Strength or Agility of its own.",
    "Cyberlimb: Foot (synthetic)": "A natural-looking cyberfoot, Capacity 2.",
    "Cyberlimb: Forearm (obvious)": "An obvious forearm and hand, Capacity 10.",
    "Cyberlimb: Forearm (synthetic)": "A natural-looking forearm and hand, Capacity 5.",
    "Cyberlimb: Hand (obvious)": "An obvious cyberhand, Capacity 4.",
    "Cyberlimb: Hand (synthetic)": "A natural-looking cyberhand, Capacity 2.",
    "Cyberlimb: Leg (obvious)": "A full cyberleg that is clearly a machine: Capacity 20.",
    "Cyberlimb: Leg (synthetic)": "A full cyberleg made to look natural: Capacity 10.",
    "Cyberlimb: Lower leg (obvious)": "An obvious lower leg and foot, Capacity 12.",
    "Cyberlimb: Lower leg (synthetic)": "A natural-looking lower leg and foot, Capacity 6.",
    "Cyberlimb: Skull (obvious)": """An obvious cyberskull, Capacity 4, which includes a cyberjaw. Upgrades to Strength and
Agility in a skull do nothing.""",
    "Cyberlimb: Skull (synthetic)": "A natural-looking cyberskull, Capacity 2, with a cyberjaw.",
    "Cyberlimb: Torso (obvious)": "An obvious cybertorso protecting the internal organs, Capacity 10.",
    "Cyberlimb: Torso (synthetic)": "A natural-looking cybertorso, Capacity 5.",
    "Additional cyberarm, obvious": """An extra arm on a reinforced torso, beyond the user's natural ones. Every two extra
arms give a bonus Minor Action outside VR or astral projection.""",
    "Additional cyberarm, synthetic": "A natural-looking extra cyberarm with less Capacity.",
    "Cybertail, balance": """A tail that helps with balance. Tails need tailored clothing, which costs 10% more.""",
    "Cybertail, prehensile": "A tail that can grip and hold things.",
    "Cybertail, thagomizer": "A spiked tail used as a weapon.",
    "Digitigrade leg, obvious": """A leg that stands on the ball of an extended foot. A pair improves movement; a single one
works as a normal cyberleg.""",
    "Digitigrade leg, synthetic": "A more natural-looking digitigrade leg with less Capacity.",
    "Lower body replacement": """Replaces everything from the abdomen down with one large cyberlimb (in many styles), with
Capacity 40 and a free biowaste storage. Paired leg upgrades must be installed twice.""",
    "Primitive cyberlimb, forearm": """A crude, cheap forearm ending in a clamp. Primitive limbs are always hardened, slow
the user down, can't use Edge for Agility tests, and can't be custom fitted.""",
    "Primitive cyberlimb, full arm": "A crude full arm with clamp hand; cheap and robust.",
    "Primitive cyberlimb, full leg": "A crude full leg; each primitive leg costs a metre of movement.",
    "Primitive cyberlimb, lower leg": "A crude lower leg; cheap but slow.",
    # ---------------- limb enhancements and accessories
    "Cyberlimb armor": "Armor plating in a cyberlimb that adds its rating to the user's Defense Rating.",
    "Cyberlimb attribute increase (Agility)": """Raises a full cyberlimb's Agility by its rating, up to 4 above the user's
natural Agility. It counts only for actions using that limb.""",
    "Cyberlimb attribute increase (Strength)": """Raises a full cyberlimb's Strength by its rating, up to 4 above the user's
natural Strength, for actions using that limb (an unarmed strike with that arm, not a kick).""",
    "Cyberlimb gyromount": "A stabilising weapon mount in the limb, like the gyro mount weapon accessory.",
    "Cyberlimb holster": "A hidden compartment in the limb that holds a pistol-sized weapon and presents it on demand.",
    "Cyberlimb hydraulic jacks": """Hydraulics in the legs for jumping: they lower the threshold of jumping tests by their
rating. One is needed in each leg, at the same rating.""",
    "Cyberlimb smuggling compartment": "A hidden storage space in the cyberlimb.",
    "Articulated weapon mount": """A small robotic arm on the shoulder that holds and fires a gun, so the user has an extra
weapon without extra limbs.""",
    "Built-in medkit": """Housing and controls for a medkit built into a cyberlimb (the medkit is bought separately).
Wireless, it helps with treatment.""",
    "Built-in utility kit": """A tool kit for one chosen skill built into a cyberlimb, controlled by thought. Wireless, it
helps with delicate work.""",
    "Bulk modification": """A bulkier limb: each point of rating adds 1 to its Capacity (half price for exoware).""",
    "Custom fitted cyberlimb": """Tailors a full limb to the user. Instead of 2, the limb's Strength and Agility match the
user's natural values, and upgrades can go up to 4 above them. It costs 7,000¥ per point of the user's Strength and
Agility above 2. It can't be applied to used-grade or primitive limbs.""",
    "Cyberfinger": "A single replacement finger with room for small built-in devices.",
    "Gecko tips": "Adhesive finger or toe tips that help with climbing.",
    "Grapple hand": """A cyberhand that fires on a 30 m cable as a grappling hook and winches the user up. It goes in a full
arm or forearm.""",
    "Modular connector": "Lets cyberlimb parts be detached and swapped quickly.",
    "Modular mount": "A mount that accepts swappable modular limbs and tools.",
    "Prehensile foot": "A cyberfoot that can grip like a hand.",
    "Raptor foot": """A taloned bird-like foot with excellent grip. A pair doubles the movement bonus of digitigrade legs,
and the talons work as hand razors.""",
    "Retractable skates": "Wheels in the feet; with both feet fitted, movement becomes 10/30/+2. A Minor Action deploys them.",
    "Simian modification": """Lengthens a forearm or full arm so the hand nearly reaches the ground, giving Long Reach in
close combat with that arm.""",
    "Sinister/dexter coprocessor": "A processor that improves the user's coordination with that limb, for off-hand use.",
    "Snake fingers": """Fingers that rotate and extend. They make escaping restraints easier and give Edge for sleight of
hand, but don't combine with other finger upgrades.""",
    "Telescoping modification, level 1": "Lets the limb extend by 1 m, though it's weaker while extended.",
    "Telescoping modification, level 2": "Lets the limb extend by 2 m.",
    "Tentacle modification": """Turns a cyberarm into a many-jointed tentacle, which makes Edge boosts cheaper while
grappling.""",
    "Water jet": "A water jet in a cyberlimb gives a bonus hit on swimming tests; one per limb.",
    # ---------------- implant weapons
    "Hand razors": "Blades under or in place of the fingernails, for clawing attacks.",
    "Hand razors, retractable": "Hand razors that retract out of sight (Concealability threshold 8).",
    "Handblade": "A blade along the edge of the hand for swinging cuts.",
    "Handblade, retractable": "A handblade that retracts out of sight.",
    "Spurs": "Spikes on the wrist or knuckles that turn punches into stabs.",
    "Spurs, retractable": "Spurs that retract out of sight.",
    "Shock limb": "Electrodes in a limb deliver a taser-like jolt in close combat.",
    "Implant hold-out pistol": "A hold-out pistol built into a limb.",
    "Implant light pistol": "A light pistol built into a limb.",
    "Implant heavy pistol": "A heavy pistol built into a limb.",
    "Implant machine pistol": "A machine pistol built into a limb.",
    "Implant SMG": "A submachine gun built into a limb.",
    "Implant shotgun": "A shotgun built into a limb.",
    "Implant weapon: external clip port": "Lets an implanted gun feed from an external magazine.",
    "Implant weapon: laser sight": "A laser sight for an implanted gun.",
    "Implant weapon: silencer/suppressor": "Quietens an implanted gun.",
    "Buzzsaw": "A spinning saw blade in place of the hand and forearm. Brutal, obvious and unwelcome anywhere civilised.",
    "Crab claw": """A huge hydraulic cutting claw in place of forearm and hand. In a grapple it deals its DV plus net hits,
and it does double damage against barriers it can cut.""",
    "Fangs": "Retractable fangs that can inject a drug or toxin on a successful bite; two doses.",
    "Flametosser": "An implanted flamethrower that makes spray attacks from two fuel tanks.",
    "Extra fuel capacity (5 shots)": "Extra fuel tanks for a flametosser.",
    "Fuel (per 5 shots)": "Refuel for a flametosser.",
    "Goring horns": """Permanent horns. A charge of 3 m or more before the attack adds +4 AR; they rule out helmets and
hats.""",
    "Grapple gun implant": "An implanted grapple gun with 60 m of microwire.",
    "Heavy implanted weapon": """A reinforced housing for a large weapon (rifle, machine gun, assault cannon or missile
launcher) bought separately.""",
    "Oral slasher": "A spike that shoots out of the mouth. It is devastating against someone at kissing distance.",
    "Replacement battery (5 shots)": "A fresh battery for a tesla coil.",
    "Shotgun knee": "A single shotgun round fired from the knee. It must be reloaded after each shot.",
    "Tesla coil": """An implant that sprays electricity like a flamethrower, draining a battery that can't be
recharged.""",
    "Wrecker (implant)": "A crude blunt or spiked impact weapon, usually replacing the forearm and hand.",
    "Wrist shield": "A forearm implant that springs open into a one-metre shield: +4 Defense Rating while deployed.",
    "Mini/micro drone": "A mini or micro drone carried in a drone rack.",
    "Small drone": "A small drone carried in a drone rack.",
    "Cattle Prod": "A Deadly Arts cyberweapon: electric pins along the limb that shock whoever is struck.",
    "Electrocutioner": "A cyberlimb rigged to discharge electricity through its surface into whatever it hits.",
    "Meat Grinder": "Rotating screws or toothed wheels in place of a hand that grind and pull in a target.",
    "Red-Hot Poker": "Heated metal studs that burn and brand targets on a hit, sometimes the user too.",
    "Wicked Flail": "Instead of damage, a hit leaves the target Dazed for rounds equal to net hits (up to 4).",
    "Wild Wave": "Weighted, cable-linked phalanges several metres long that entangle whatever they strike.",
    # ---------------- security and control
    "Anti-tamper": """Protects an implanted bomb or kill switch: its rating adds to the threshold of attempts to remove or
disarm it, and any failure sets it off.""",
    "Kill switch": "A remote shutdown that disables chosen implants on its owner's signal.",
    "Killswitch (1 dose)": "An auto-injector the user doesn't control: it releases its dose on set conditions or on its owner's signal.",
    "Cortex bomb, kink": "A small head bomb meant to destroy a piece of headware or cause a disability (5P).",
    "Cortex bomb, micro": "A head bomb that kills the user when triggered.",
    "Cortex bomb, area": "A head bomb that kills the user and everyone close by.",
    "Cortex kink bomb": "Body Shop listing of the kink bomb, with anti-tamper options.",
    "Cortex microbomb": "Body Shop listing of the microbomb.",
    "Cortex area bomb": "Body Shop listing of the area bomb.",
    "Cyber restraint": """A clamp that shuts down the cyberware in a body part, often used at airports. Ripping it off takes
a Strength + Willpower (8) test and causes 6 Stun.""",
    "Headjammers": "Devices that jam the user's headware connections, used to control prisoners.",
}
