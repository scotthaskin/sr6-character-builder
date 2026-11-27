"""Chapter: Commlinks & Cyberdecks. Original write-ups (rules summaries in our own words, not the books' text)."""

TITLE = "Commlinks & Cyberdecks"

INTRO = """Every runner carries a device that ties them to the Matrix. Commlinks are the everyday version: phone, wallet,
AR display and personal area network hub in one. Cyberdecks are the illegal tools of the decker, built to attack and slip
past other devices. Dataterms are fixed home and office computers that work like a commlink but stay on the desk.

<p>A device's <b>Device Rating</b> sets its overall quality and how hard it is to damage or hack. Commlinks and dataterms
have two Matrix attributes: <b>Data Processing</b> (how well it handles Matrix work) and <b>Firewall</b> (how well it
defends itself), written D/F. Cyberdecks add <b>Attack</b> and <b>Sleaze</b> (written A/S) for hostile actions and
stealth. <b>Program slots</b> say how many programs can run at the same time.</p>

<p>Hack &amp; Slash also lets a decker build a custom cyberdeck from parts, each taking core slots in the deck's core.
Custom parts can be bought with Karma instead of nuyen (1 Karma per 4,000¥ of the part's cost) once the plans have been
found and the part has been built, each step an extended test.</p>"""

from fmt import device_rating_order as SORT

SECTIONS = [
    ("Commlinks", lambda g: g["area"] == "Commlinks" and not g["stats"].startswith("Dataterm")),
    ("Dataterms", lambda g: g["area"] == "Commlinks" and g["stats"].startswith("Dataterm")),
    ("Cyberdecks", lambda g: g["area"] == "Cyberdecks" and "Device Rating" in g["stats"]),
    ("Custom Cyberdeck Components", lambda g: g["area"] == "Cyberdecks" and "Device Rating" not in g["stats"]),
]

SECTION_INTRO = {
    "Commlinks": """Each step up the list raises the Device Rating by one. The cheaper models give up Firewall for
Data Processing, or the other way round, so pick by what the commlink will be doing.""",
    "Dataterms": """Dataterms are boxy, book-sized computers that need mains power and can't be carried around.
They run any commlink program and drive the home's AR, phone, entertainment and appliances, or sit on an office desk.
Rating for rating they are much cheaper than commlinks and their Firewall is better, but they stay where they are.""",
    "Cyberdecks": """All cyberdecks are illegal. The Core Rulebook decks give Attack and Sleaze only and take their
Data Processing and Firewall from the commlink or cyberjack they work with. The Hack &amp; Slash models carry a
Data Processing / Firewall pair of their own and have one program slot fewer than a Core deck of the same rating.""",
    "Custom Cyberdeck Components": """A custom deck is built around a core, which gives the Device Rating and
three core slots per point of it. Every other part, and every device connected to the deck, uses core slots, so a
deck full of modules has room for fewer connected devices. A custom deck starts with as many program slots as its
Device Rating. Custom parts don't work with factory-built decks.""",
}

ENTRIES = {
    # commlinks (Core p.267)
    "Meta Link": """The cheapest commlink sold. It handles calls, messages, AR and payments, but with Data Processing 1,
no Firewall and no program slots it can't run any programs. It's the throwaway phone of the Sixth World.""",
    "Sony Emperor": """A Device Rating 2 commlink with Data Processing 1 and Firewall 1. Its one program slot lets
it run a single program, enough for an owner who wants basic protection.""",
    "Renraku Sensei": """A Device Rating 3 commlink built for processing rather than defence: Data Processing 2 but no
Firewall, with one program slot. It works well as a work tool and poorly as a shield against hackers.""",
    "Erika Elite": """A Device Rating 4 commlink with Data Processing 2 and Firewall 1 and two program slots. It's the
first model on the list that can run two programs at once, which makes it a common choice for runners on a budget.""",
    "Hermes Ikon": """A Device Rating 5 status piece with Data Processing 3 and no Firewall. It's fast and has two
program slots, but it relies on programs or a decker to protect it.""",
    "Transys Avalon": """The top of the commlink range: Device Rating 6, Data Processing 3, Firewall 1 and three
program slots. Riggers and deckers who need their commlink to keep up with them carry it.""",
    # dataterms (Hack & Slash p.52)
    "Eastern Electronics Term": """A basic Device Rating 1 dataterm (Data Processing 1, no Firewall) with one program
slot. It costs very little and runs a household's calls, media and appliances.""",
    "Xiao Homestation": """A Device Rating 2 home dataterm with Data Processing 1, Firewall 1 and one program slot.""",
    "Novatech Edge": """A Device Rating 3 dataterm with Data Processing 2, Firewall 1 and one program slot, a common
office workstation.""",
    "Spectrum VVX": """A Device Rating 4 dataterm with Data Processing 2, Firewall 2 and two program slots. It costs far
less than a Rating 4 commlink and defends itself better.""",
    "Leviathan Executive": """A Device Rating 5 executive dataterm with Data Processing 3, Firewall 2 and two program
slots.""",
    "Hermes Home Connect": """The best dataterm listed: Device Rating 6 with Data Processing 3, Firewall 3 and three
program slots, a high-end home or office hub.""",
    # cyberdecks (Core p.267)
    "Erika MCD-6": """The entry-level cyberdeck: Device Rating 1, Attack 4 / Sleaze 3, two program slots. It's
illegal like every deck, cheap by deck standards and easily outclassed.""",
    "Spinrad Falcon": """A Device Rating 2 deck with Attack 5 / Sleaze 4 and four program slots, a step up for a
decker starting out.""",
    "MCT 360": """A Device Rating 3 deck with Attack 6 / Sleaze 5 and six program slots, a solid working deck.""",
    "Renraku Kitsune": """A Device Rating 4 deck with Attack 7 / Sleaze 6 and eight program slots. For its rating it
costs little more than the MCT 360.""",
    "Shiawase Cyber-6": """A Device Rating 5 professional's deck with Attack 8 / Sleaze 7 and ten program slots.""",
    "Fairlight Excalibur": """The best Core Rulebook deck: Device Rating 6, Attack 9 / Sleaze 8 and twelve program
slots, priced for elite deckers.""",
    # cyberdecks (Hack & Slash p.53)
    "Radio Shack CT-200": """A Device Rating 2 deck with Attack 5 / Sleaze 4 plus its own Data Processing 3 /
Firewall 2, and three program slots.""",
    "SHADOW Microdeck Watchman": """A Device Rating 3 deck with Attack 6 / Sleaze 5, Data Processing 4 / Firewall 3
and five program slots.""",
    "Renraku Shugosha": """A Device Rating 4 deck with Attack 7 / Sleaze 6, Data Processing 5 / Firewall 4 and seven
program slots.""",
    "Shiawase Gunso": """A Device Rating 5 deck with Attack 8 / Sleaze 7, Data Processing 6 / Firewall 5 and nine
program slots.""",
    "Fairlight Falchion": """The top Hack &amp; Slash deck: Device Rating 6, Attack 9 / Sleaze 8, Data Processing 7 /
Firewall 6 and eleven program slots. At Availability 7 it's beyond reach at character creation.""",
    # custom components (Hack & Slash p.35-38)
    "Core": """The heart of a custom deck. Its rating is the deck's Device Rating, it gives three core slots per point of
rating for the other parts and for connected devices, and it caps any Attack or Sleaze module at twice that rating.""",
    "Attack Module": """Gives the custom deck an Attack attribute equal to the module's rating. It uses core slots equal
to its rating divided by 3, rounded up, and its rating can't be more than twice the deck's Device Rating.""",
    "Sleaze Module": """Gives the custom deck a Sleaze attribute equal to the module's rating, with the same core slot
use (rating ÷ 3, rounded up) and the same limit as the attack module.""",
    "Internal Program Slot": """Adds one program slot to a custom deck, beyond the ones it starts with (equal to its
Device Rating), for one core slot each.""",
    "Dedicated Program Slot": """A program slot fixed to one program, which can only be changed by swapping the
hardware. It takes half a core slot. Deckers use it for a program they always run, such as an agent or Baby Monitor.""",
    "Reality Filter": """Uses 2 core slots to redraw the whole Matrix in a look the decker chooses, with key icons
standing out. Used with a cyberhack, it lets the decker take the Matrix Edge actions that normally need an implanted
cyberjack.""",
    "Response Increase": """Extra processors and cooling that add initiative dice in VR, one per point of rating (maximum
3), for 2 core slots per point. It only works with a cyberhack and not with a cyberjack. Turning it on or off is a Minor
Action that takes effect at the start of the next combat round. While it runs, the deck takes 1 box of Matrix damage for
every 1 rolled on the initiative dice.""",
    "Turbo-Charger": """An overclocking module, one core slot per point of rating. Switching it on or off is a Minor Action
that works at once. While it's on, every Matrix action adds wild dice equal to its rating, and the deck takes 1 box of
Matrix damage each time one of those wild dice shows 1, 5 or 6.""",
}
