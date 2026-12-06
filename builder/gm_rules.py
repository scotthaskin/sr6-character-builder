"""Optional rules a game master may use (user's request, Dec 2026: every rule on the table's custom rules wiki page, off by default).

Each entry: (key, section, title, source, explanation, kind)
  kind "calc":    turning it on changes what the builder works out (sheet and app)
  kind "show":    turning it on shows extra figures (app Summary page and printed sheet)
  kind "table":   a rule for play at the table; the builder only records that it's in use (listed on the printed sheet)
Explanations are in our own words (the public copy must hold no rulebook text). "6WC" = Sixth World Companion.
The spreadsheet lists them on Gear - Summary under GAME MASTER'S RULINGS (Yes / No each, plus a cell that turns them all on);
the app on Advanced options > Game master's rulings (a checkbox each, plus Turn all on / Turn all off). Character field `gm_rules`
= {key: true}, `gm_all` = every rule on.
"""

GM_RULES = [
    # ---- Edge, wild die and glitches
    ("faster_edge", "Edge, wild die and glitches", "Faster Edge resets", "6WC p.143",
     "Edge goes back to its starting value at the start of every scene.", "table"),
    ("edge_quality_temp", "Edge, wild die and glitches", "Edge from cheap qualities is temporary", "6WC p.144",
     "Edge that a quality costing less than 8 Karma gives is temporary Edge.", "table"),
    ("edge_actions", "Edge, wild die and glitches", "New Edge actions", "6WC p.144",
     "More ways to spend Edge: ammunition doing more damage, shotgun choke options, silent takedowns (threshold 4), and declaring "
     "a grenade or rocket a dud.", "table"),
    ("wild_die_actions", "Edge, wild die and glitches", "Wild die actions", "6WC p.159",
     "Spend a Minor Action to add a wild die to: a reckless next action; a spell pushed for more effect; an untrained test of a "
     "skill that normally needs training (which this makes possible).", "table"),
    ("glitch_rank", "Edge, wild die and glitches", "Glitches when 1s exceed skill rank", "Table rule",
     "A glitch happens when the 1s rolled are more than Skill rank minus wound penalty, instead of more than half the pool. "
     "Defaulting doesn't cost a die, but skills that need training can't be defaulted.", "table"),
    # ---- Magic
    ("custom_spells", "Magic", "Custom spells", "Table rule",
     "Players may design their own spells, reviewed with the game master.", "table"),
    ("burnout", "Magic", "Burning out", "6WC p.146",
     "A magician or technomancer whose Magic or Resonance reaches 0 becomes a burnout: no Magic / Resonance attribute or maximum, "
     "initiation / submersion grades and their powers lost, foci unbound, spirits or sprites gone.", "table"),
    ("latent_awakening", "Magic", "Latent Awakening", "6WC p.146",
     "A character can Awaken in play and gain Magic, for Karma, with a reason worked out with the game master. Not for technomancers.",
     "table"),
    ("spirit_doorways", "Magic", "Spirit doorways", "6WC p.147",
     "Spirits can only materialize in places that match their domain.", "table"),
    ("fast_alchemy", "Magic", "Faster alchemical preparations", "6WC p.148",
     "Making an alchemical preparation takes five minutes instead of hours.", "table"),
    ("aspected_plus", "Magic", "Enhanced aspected magicians", "6WC p.148",
     "Enchanters make batches of preparations (up to Magic) in the time of one, with a Drain test each; sorcerers and conjurers "
     "can spend a reagent for an automatic hit on the Drain test.", "table"),
    ("alt_mystic_adept", "Magic", "Alternate mystic adept", "6WC p.149",
     "A mystic adept gets 0.5 Power Points per point of Magic put into powers, plus 0.5 Power Points each time Magic is raised with "
     "Karma (at creation and in play), but can't learn Conjuring or Enchanting and, like an adept, can't astrally project.", "calc"),
    ("spell_adjust_drain", "Magic", "Spell adjustment rebalance", "Table rule",
     "For each spell adjustment, a Minor Action spent while casting lowers the Drain increase by 1.", "table"),
    ("guard_power", "Magic", "Guard critter power", "Table rule",
     "Ignore the part of the Guard power that turns glitches into failures.", "table"),
    # ---- Damage and healing
    ("first_aid_aug", "Damage and healing", "First aid for the augmented", "6WC p.145",
     "First aid on an augmented character doesn't take the Essence penalty.", "table"),
    ("bleeding", "Damage and healing", "Bleeding", "6WC p.145",
     "Taking more Physical boxes than Body in one hit (after the resistance test) causes Bleeding: 1 unresisted Physical box at the "
     "end of each combat round, until healed, a trauma patch, or a Biotech + Logic (4, 1 round) extended test (+2 threshold without "
     "a first aid or medkit). Shows the character's bleeding threshold.", "show"),
    ("lifestyle_healing", "Damage and healing", "Lifestyle and healing", "6WC p.145",
     "Lifestyle changes healing tests: Street −2, Squatter −1, Low 0, Middle +2, High +4, Luxury +6. Shows the character's modifier.",
     "show"),
    ("cover_blasts", "Damage and healing", "Cover shields blasts", "6WC p.148",
     "Cover adds double its rating to resisting blast damage; being prone takes 2 off the damage.", "table"),
    ("avoid_incoming", "Damage and healing", "Alternate Avoid Incoming", "6WC p.148",
     "Avoid Incoming becomes an anytime Major Action: Athletics + Reaction − dodge penalty, moving net hits in meters.", "table"),
    ("armor_p_to_s", "Damage and healing", "Armor lessens Physical damage", "6WC p.149",
     "After soaking, 1 Physical box becomes Stun for every full 8 points of Defense Rating (every full 4 against blasts). Shows how "
     "many for this character.", "show"),
    ("str_close_combat", "Damage and healing", "Strength instead of Agility for close combat", "6WC p.150",
     "Melee attacks may roll Close Combat + Strength instead of Agility. Shows that pool.", "show"),
    ("str_recoil", "Damage and healing", "High Strength reduces recoil", "6WC p.150 (table variant)",
     "Firearms used two-handed get +1 Attack Rating at every positive range with Strength 7+, +2 with Strength 10+ (the book "
     "lessens the firing-mode recoil penalties instead). Shows the bonus.", "show"),
    ("str_damage", "Damage and healing", "High Strength adds to damage", "6WC p.150",
     "Close combat attacks, unarmed ones too, do +1 damage with Strength 7+ and +2 with Strength 10+ (like cyberlimb hardening "
     "does for limbs). Shows the bonus.", "show"),
    ("soak_armor", "Damage and healing", "Defense Rating from armor replaces Body for soak", "Table rule",
     "Damage Resistance rolls the armor part of Defense Rating (Defense Rating less Body) instead of Body, when it's above 0; bone "
     "lacing, bone density and Stone Bones still add. Defense Rating itself is worked out as usual.", "calc"),
    # ---- Augmentations
    ("acclim_cyborg", "Augmentations", "Augmentation Acclimation and Cyborg not doubled in play", "6WC p.132-133",
     "These two qualities cost their normal Karma when bought after creation, instead of twice as much.", "calc"),
    ("suprathyroid_stack", "Augmentations", "Suprathyroid bonuses stack", "6WC p.149",
     "The suprathyroid gland's bonuses stack with other augmentations: it's no longer incompatible with them (augmented maximums "
     "still apply).", "calc"),
    ("addiction_bs", "Augmentations", "Body Shop addiction rules", "Body Shop p.109-111",
     "Use Body Shop's fuller addiction rules (overdoses, interactions, tolerance, recovery) instead of the Companion's (6WC p.154).",
     "table"),
    ("minor_prosthetics", "Augmentations", "Minor prosthetics", "Body Shop p.21",
     "A prosthetic that gives no advantage (no Capacity, no bonus) costs no Essence.", "table"),
    ("dying_cyberware", "Augmentations", "Dying cyberware", "Body Shop p.22",
     "The Dying Cyberware quality: one piece of cyberware may fail completely each month.", "table"),
    ("state_of_art", "Augmentations", "State of the art", "Body Shop p.23",
     "Gear goes out of date: depending on lifestyle, an Edge test each period or it gives a dice penalty; staying on the bleeding "
     "edge costs 500¥ a month for +1 wild die.", "table"),
    ("trauma_essence", "Augmentations", "Trauma causes Essence loss", "Body Shop p.16",
     "Serious damage in play calls for an Edge test against losing Essence permanently.", "table"),
    ("twitchy_wires", "Augmentations", "Twitchy wires", "6WC p.154",
     "Initiative dice from augmentations are also penalty dice on social tests, lockpicking and other careful work; a Minor Action "
     "switches a non-drug augmentation off or on. Shows the penalty.", "show"),
    # ---- Combat
    ("overwatch", "Combat", "Overwatch actions", "6WC p.150",
     "Spend 3 Edge to hold an action until a chosen trigger.", "table"),
    ("dual_wield", "Combat", "Dual wielding", "6WC p.151",
     "A Dual Wield Minor Action gives +1 Attack Rating and +1 DV.", "table"),
    ("practice", "Combat", "Practice makes perfect", "6WC p.154",
     "Rehearsing a plan on a mock-up (built with an Engineering test from current intelligence, in a large or remote space, or in VR "
     "with High-lifestyle resources and Electronics) helps the real run, as the game master allows.", "table"),
    # ---- Rigging
    ("speed_intervals", "Rigging", "Gentler speed interval penalties", "6WC p.153 (table variant)",
     "Instead of the book's change, every vehicle's speed intervals are doubled.", "table"),
    ("av_rockets", "Rigging", "More lethal anti-vehicle rockets and missiles", "6WC p.150",
     "One primary target (barrier, motorcycle-sized or bigger vehicle or drone, or a critter with Body 10+) at Ground Zero after "
     "scatter takes double the Ground Zero DV; anything else in the blast as normal.", "table"),
    # ---- Downtime, skills and attributes
    ("expanded_specs", "Downtime, skills and attributes", "Expanded specializations", "6WC p.153 (table variant)",
     "In play a skill may have up to rank ÷ 3 (rounded up) specializations, plus one expertise, and a second specialization doesn't "
     "need an expertise first (app only: the spreadsheet's Karma log doesn't count specializations).", "calc"),
    ("unrestricted_skills", "Downtime, skills and attributes", "Unrestricted skill ranks", "6WC p.153",
     "In play, skills have no maximum rank: only the Karma (and time) it costs limits them. Never at creation.", "calc"),
    ("training_times", "Downtime, skills and attributes", "Training times", "Table rule",
     "Training takes no time if planned: done at the end of a job or in the week after it. Training during a run takes the book's "
     "time.", "table"),
    ("work_for_contacts", "Downtime, skills and attributes", "Work for the Man through contacts", "6WC p.154",
     "Trading Karma and nuyen (Work for the Man / the People) only through contacts the game master approves, or as a contact's offer "
     "at the end of a run.", "table"),
    ("alt_monitors", "Downtime, skills and attributes", "Alternative condition monitors", "Table rule",
     "Physical boxes 6 + Body and Stun boxes 6 + Willpower, instead of 8 + half the attribute, so a high Body counts for more; "
     "Overflow stays 2 × Body. Built Tough, Glass Jaw and Will to Live still apply.", "calc"),
    ("discount_knowledge", "Downtime, skills and attributes", "Discount knowledge skills", "Table rule",
     "At the end of a session the game master may offer some knowledge skills for 1 Karma less (2 instead of 3); use the Karma log's "
     "cost override for them.", "table"),
    # ---- Gear
    ("expanded_sins", "Gear", "Expanded SINs and licenses", "6WC p.154-155",
     "SIN scanners roll Rating x 2 against a fake SIN; extra tests for planting DNA or talking a SIN out of being burned.", "table"),
    ("alt_sin", "Gear", "Alternate SIN qualities", "6WC p.155",
     "Three SINner qualities: National, Corporate, Criminal (8 Karma bonus each). Buying one off in play costs 3 × (National, "
     "Corporate, and the plain SINner) or 4 × (Criminal) its Karma, not 2 ×; Criminal SINner taken at creation adds 3 contact points.",
     "calc"),
    ("extra_lifestyles", "Gear", "Cheaper additional lifestyles", "Table rule",
     "With more than one lifestyle, the most expensive costs 100% and each other one 50%. The builder holds one lifestyle: add the "
     "others' half cost as other expenses.", "table"),
    ("assault_cannon", "Gear", "Assault cannon blasts", "6WC p.150",
     "Assault cannon rounds are a blast (GZ 6P, Close 4P, Blast 3 m); assault cannons can also fire standard and APDS ammunition at "
     "machine-gun prices, without a blast.", "table"),
    ("armor_mod_repair", "Gear", "Replacing used-up armor modifications", "Table rule",
     "Armor mods used up by an attack (like chemical protection) are bought again at book price and fitted with Engineering + Logic "
     "(6, 1 hour), or by an armorer for 200¥.", "table"),
    # ---- Social and contacts
    ("contact_availability", "Social and contacts", "Getting hold of contacts", "6WC p.164",
     "A contact can be reached if 1D6 + Loyalty is higher than their Connection.", "table"),
    ("group_membership", "Social and contacts", "Group Membership quality (no group contacts)", "Table rule",
     "No group contacts; instead a Group Membership quality, 8 Karma per level (max 4): +2 Reputation with the group, and each "
     "initiation or submersion grade costs 2 Karma less per level. Not doubled when bought in play.", "calc"),
    ("point_counterpoint", "Social and contacts", "Point and counterpoint", "6WC p.157",
     "A social encounter is two opposed tests: the attacker's Influence or Con, then the other side's counterpoint with Con or "
     "Influence; the difference in net hits decides it.", "table"),
    ("social_monitor", "Social and contacts", "Social condition monitor", "6WC p.156",
     "Social encounters are played like combat, with a third condition monitor of Willpower ÷ 2 (rounded up) + 8 boxes; every full "
     "row is −1 die on social tests, and a full monitor takes you out of the encounter. Shows the boxes.", "show"),
    ("loyalty0", "Social and contacts", "Loyalty 0 contacts", "Table rule",
     "Non-criminal contacts with Connection 1 and Loyalty 0, for 1 Karma each (not contact points), up to Charisma + 2 of them; each "
     "knows up to two knowledge skills.", "calc"),
    # ---- Matrix
    ("alt_noise", "Matrix", "Alternative noise", "6WC p.153",
     "Noise is described in levels, like background count.", "table"),
    ("pan_banshee", "Matrix", "PANs and their devices", "Table rule",
     "Personal area networks follow the Banshee guide's rules.", "table"),
    ("remote_decker", "Matrix", "Remote deckers need a spotter", "Table rule",
     "Hacking a device remotely needs someone within 100 m to mark it (Matrix Perception), or a Hash Check (threshold 1 for a known "
     "device ID, 4 if unknown).", "table"),
    # ---- Character options
    ("banned_options", "Character options", "Banned character options", "Table rule",
     "Not allowed: bug and toxic traditions, cyberzombies, dissonant technomancers, drakes, Infected. Allowed: AI / EI, cyborgs, "
     "metasapients, metavariants, monads, shifters, SURGE, Tandorans. Flags the Infected qualities (the others aren't in the builder).",
     "calc"),
]
def gm_origin(src):
    """'book' for a rule as a book prints it, 'house' for the table's own rules and its changed versions of book rules"""
    return "house" if src == "Table rule" or "variant" in src else "book"
GM_ORIGINS = [("book", "Optional rules from the books"), ("house", "House rules (your table's own, or changed from the book)")]
GM_KEYS = [r[0] for r in GM_RULES]
assert len(set(GM_KEYS)) == len(GM_KEYS)

# rules' data
GROUP_MEMBERSHIP = "Group Membership"                    # the table's quality: 8 Karma per level, max 4
SIN_QUALITIES = ["SINner (National)", "SINner (Corporate)", "SINner (Criminal)"]          # 6WC p.155, 8 Karma each
SIN_BUYOFF = {"SINner": 3, "SINner (National)": 3, "SINner (Corporate)": 3, "SINner (Criminal)": 4}          # x Karma to buy off
SIN_CRIMINAL_CONTACTS = 3                                # extra contact points for Criminal SINner at creation
ACCLIM_CYBORG = ["Augmentation Acclimation", "Cyborg"]   # not doubled in play
SUPRATHYROID = "Suprathyroid gland"
LOYALTY0_KARMA = 1                                       # Karma per Loyalty 0 contact; at most Charisma + 2 of them
