"""Optional rules a game master may use (user's request, Dec 2026: the rules on the table's custom rules wiki page that change the build or add figures, off by default;
the rules only for play at the table were removed on the user's request, Dec 2026).

Each entry: (key, section, title, source, explanation, kind)
  kind "calc":    turning it on changes what the builder works out (sheet and app)
  kind "show":    turning it on shows extra figures (app Summary page and printed sheet)
Explanations are in our own words (the public copy must hold no rulebook text). "6WC" = Sixth World Companion.
The spreadsheet lists them on Gear - Summary under GAME MASTER'S RULINGS (Yes / No each, plus a cell that turns them all on);
the app on Advanced options > Game master's rulings (a checkbox each, plus Turn all on / Turn all off). Character field `gm_rules`
= {key: true}, `gm_all` = every rule on.
"""

GM_RULES = [
    # ---- Magic
    ("alt_mystic_adept", "Magic", "Alternate mystic adept", "6WC p.149",
     "A mystic adept gets 0.5 Power Points per point of Magic put into powers, plus 0.5 Power Points each time Magic is raised with "
     "Karma (at creation and in play), but can't learn Conjuring or Enchanting and, like an adept, can't astrally project.", "calc"),
    # ---- Combat
    ("six_minor", "Combat", "Up to six Minor Actions", "6WC p.151",
     "A character may start their turn with 6 Minor Actions instead of at most 5, so the extra Minor Action from a fifth Initiative "
     "die isn't lost when it wasn't used before the turn. Shows the actions per combat round with the higher cap.", "show"),
    # ---- Damage and healing
    ("bleeding", "Damage and healing", "Bleeding", "6WC p.145",
     "Taking more Physical boxes than Body in one hit (after the resistance test) causes Bleeding: 1 unresisted Physical box at the "
     "end of each combat round, until healed, a trauma patch, or a Biotech + Logic (4, 1 round) extended test (+2 threshold without "
     "a first aid or medkit). Shows the character's bleeding threshold.", "show"),
    ("lifestyle_healing", "Damage and healing", "Lifestyle and healing", "6WC p.145",
     "Lifestyle changes healing tests: Street −2, Squatter −1, Low 0, Middle +2, High +4, Luxury +6. Shows the character's modifier.",
     "show"),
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
    ("twitchy_wires", "Augmentations", "Twitchy wires", "6WC p.154",
     "Initiative dice from augmentations are also penalty dice on social tests, lockpicking and other careful work; a Minor Action "
     "switches a non-drug augmentation off or on. Shows the penalty.", "show"),
    # ---- Downtime, skills and attributes
    ("expanded_specs", "Downtime, skills and attributes", "Expanded specializations", "6WC p.153 (table variant)",
     "In play a skill may have up to rank ÷ 3 (rounded up) specializations, plus one expertise, and a second specialization doesn't "
     "need an expertise first (app only: the spreadsheet's Karma log doesn't count specializations).", "calc"),
    ("unrestricted_skills", "Downtime, skills and attributes", "Unrestricted skill ranks", "6WC p.153",
     "In play, skills have no maximum rank: only the Karma (and time) it costs limits them. Never at creation.", "calc"),
    ("alt_monitors", "Downtime, skills and attributes", "Alternative condition monitors", "Table rule",
     "Physical boxes 6 + Body and Stun boxes 6 + Willpower, instead of 8 + half the attribute, so a high Body counts for more; "
     "Overflow stays 2 × Body. Built Tough, Glass Jaw and Will to Live still apply.", "calc"),
    # ---- Gear
    ("alt_sin", "Gear", "Alternate SIN qualities", "6WC p.155",
     "Three SINner qualities: National, Corporate, Criminal (8 Karma bonus each). Buying one off in play costs 3 × (National, "
     "Corporate, and the plain SINner) or 4 × (Criminal) its Karma, not 2 ×; Criminal SINner taken at creation adds 3 contact points.",
     "calc"),
    # ---- Social and contacts
    ("group_membership", "Social and contacts", "Group Membership quality (no group contacts)", "Table rule",
     "No group contacts; instead a Group Membership quality, 8 Karma per level (max 4): +2 Reputation with the group, and each "
     "initiation or submersion grade costs 2 Karma less per level. Not doubled when bought in play.", "calc"),
    ("social_monitor", "Social and contacts", "Social condition monitor", "6WC p.156",
     "Social encounters are played like combat, with a third condition monitor of Willpower ÷ 2 (rounded up) + 8 boxes; every full "
     "row is −1 die on social tests, and a full monitor takes you out of the encounter. Shows the boxes.", "show"),
    ("loyalty0", "Social and contacts", "Loyalty 0 contacts", "Table rule",
     "Non-criminal contacts with Connection 1 and Loyalty 0, for 1 Karma each (not contact points), up to Charisma + 2 of them; each "
     "knows up to two knowledge skills.", "calc"),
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
