//! Runner names for generated characters (user's request, Dec 2026): words from 21 categories, used alone, joined into one word,
//! or as two words; any category, whatever the archetype. at least 50 words each (more can be added); a word appears in one category only.

pub const BODY_PARTS: &[&str] = &[
    "Knuckle", "Spine", "Jaw", "Elbow", "Rib", "Skull", "Tooth", "Thumb", "Vein", "Heel",
    "Fist", "Marrow", "Tendon", "Iris", "Pulse", "Lung", "Wrist", "Temple", "Brow", "Gut",
    "Ankle", "Shin", "Knee", "Hip", "Collar", "Throat", "Tongue", "Lip", "Cheek", "Chin",
    "Palm", "Nail", "Sinew", "Cortex", "Nerve", "Pupil", "Lash", "Scalp", "Neck", "Shoulder",
    "Spleen", "Liver", "Kidney", "Blood", "Bone", "Flesh", "Scar", "Freckle", "Clavicle", "Cartilage",
];

pub const ANIMALS: &[&str] = &[
    "Coyote", "Mantis", "Heron", "Jackal", "Moth", "Viper", "Badger", "Raven", "Lynx", "Wasp",
    "Marlin", "Ferret", "Stag", "Gecko", "Hornet", "Mongoose", "Owl", "Shrike", "Weasel", "Magpie",
    "Wolverine", "Cobra", "Hyena", "Vulture", "Barracuda", "Scorpion", "Tarantula", "Mink", "Otter", "Falcon",
    "Kestrel", "Crane", "Rat", "Mamba", "Panther", "Ocelot", "Jaguar", "Bison", "Ox", "Mule",
    "Beetle", "Locust", "Cicada", "Lamprey", "Eel", "Squid", "Shark", "Gull", "Crow", "Fox",
    "Leech",
];

pub const ANIMAL_PARTS: &[&str] = &[
    "Talon", "Fang", "Quill", "Antler", "Claw", "Stinger", "Scale", "Feather", "Hoof", "Mane",
    "Scute", "Beak", "Gill", "Whisker", "Pelt", "Horn", "Fin", "Venom", "Shell", "Tail",
    "Wing", "Paw", "Snout", "Muzzle", "Hackle", "Crest", "Plume", "Barb", "Spur", "Wattle",
    "Carapace", "Pincer", "Mandible", "Tentacle", "Fluke", "Blubber", "Hide", "Fleece", "Down", "Gizzard",
    "Udder", "Trunk", "Dewclaw", "Spinneret", "Antenna", "Proboscis", "Ink", "Musk", "Eyestalk", "Crop",
    "Tusk",
];

pub const OBJECTS: &[&str] = &[
    "Anvil", "Socket", "Lantern", "Rivet", "Ratchet", "Compass", "Needle", "Crowbar", "Hinge", "Spindle",
    "Lockpick", "Chisel", "Fuse", "Kettle", "Bolt", "Cinder", "Ledger", "Gasket", "Prism", "Anchor",
    "Wrench", "Piston", "Sprocket", "Valve", "Lever", "Pulley", "Chain", "Hook", "Rope", "Tripwire",
    "Mirror", "Candle", "Bell", "Whistle", "Dial", "Gauge", "Toggle", "Wire", "Cable", "Battery",
    "Bullet", "Shrapnel", "Brick", "Rebar", "Girder", "Shovel", "Hammer", "Scalpel", "Razorwire", "Padlock",
    "Switch",
];

pub const EMOTIONS: &[&str] = &[
    "Spite", "Grief", "Envy", "Dread", "Glee", "Rage", "Sorrow", "Bliss", "Malice", "Pride",
    "Shame", "Fury", "Hope", "Gall", "Woe", "Zeal", "Scorn", "Panic", "Rapture", "Mercy",
    "Joy", "Wrath", "Angst", "Awe", "Guilt", "Lust", "Greed", "Calm", "Doubt", "Pity",
    "Regret", "Bitterness", "Vexation", "Gloom", "Rancor", "Longing", "Yearning", "Remorse", "Elation", "Disdain",
    "Contempt", "Terror", "Horror", "Trust", "Wonder", "Mirth", "Despair", "Resolve", "Ennui", "Hubris",
    "Ire",
];

pub const NATURAL_EVENTS: &[&str] = &[
    "Monsoon", "Quake", "Squall", "Sinkhole", "Avalanche", "Tremor", "Blizzard", "Riptide", "Wildfire", "Hail",
    "Sleet", "Tsunami", "Mudslide", "Drought", "Aurora", "Thunder", "Undertow", "Gale", "Sandstorm", "Frostbite",
    "Lightning", "Cyclone", "Typhoon", "Tornado", "Hurricane", "Flood", "Landslide", "Rockfall", "Whirlwind", "Dust Devil",
    "Heatwave", "Cold Snap", "Downpour", "Deluge", "Fog", "Mist", "Rainbow", "Dawn", "Dusk", "Nightfall",
    "Solstice", "Equinox", "Waterspout", "Firestorm", "Permafrost", "Flare", "Eruption", "Geyser", "Ashfall", "Whiteout",
];

pub const MATERIALS: &[&str] = &[
    "Chrome", "Iron", "Copper", "Brass", "Bronze", "Titanium", "Cobalt", "Nickel", "Tin", "Lead",
    "Mercury", "Silver", "Gold", "Platinum", "Carbon", "Graphite", "Kevlar", "Nylon", "Rubber", "Latex",
    "Vinyl", "Leather", "Denim", "Velvet", "Wool", "Linen", "Canvas", "Concrete", "Asphalt", "Granite",
    "Marble", "Basalt", "Obsidian", "Flint", "Slate", "Quartz", "Glass", "Ceramic", "Porcelain", "Clay",
    "Plaster", "Resin", "Tar", "Rust", "Oak", "Bamboo", "Steel", "Tungsten", "Zinc", "Polymer",
];

pub const COLORS: &[&str] = &[
    "Crimson", "Scarlet", "Ochre", "Neon", "Ivory", "Ebony", "Azure", "Indigo", "Violet", "Magenta",
    "Teal", "Cyan", "Amber", "Saffron", "Umber", "Sepia", "Mauve", "Lilac", "Lavender", "Maroon",
    "Burgundy", "Vermilion", "Cerulean", "Sapphire", "Emerald", "Jade", "Olive", "Khaki", "Tan", "Beige",
    "Taupe", "Charcoal", "Onyx", "Pearl", "Opal", "Ruby", "Garnet", "Coral", "Salmon", "Peach",
    "Lemon", "Lime", "Chartreuse", "Turquoise", "Aqua", "Navy", "Midnight Blue", "Fuchsia", "Rose", "Cream",
];

pub const GAMES: &[&str] = &[
    "Rook", "Joker", "Ace", "Gambit", "Dice", "Checkmate", "Pawn", "Bishop", "Knight", "Queen",
    "King", "Jack", "Deuce", "Trey", "Spade", "Club", "Diamond", "Heart", "Trump", "Bluff",
    "Wager", "Ante", "Jackpot", "Snake Eyes", "Boxcars", "Domino", "Roulette", "Blackjack", "Poker", "Wildcard",
    "Stalemate", "Castling", "Endgame", "Opening", "Gamble", "Lottery", "Bingo", "Keno", "Craps", "Baccarat",
    "Mahjong", "Hopscotch", "Shot", "Tarot", "Arcana", "Meeple", "Token", "Chip", "Hustle", "Solitaire",
];

pub const MATRIX: &[&str] = &[
    "Glitch", "Static", "Cipher", "Kernel", "Packet", "Proxy", "Firewall", "Daemon", "Botnet", "Exploit",
    "Payload", "Rootkit", "Backdoor", "Buffer Overflow", "Hash", "Checksum", "Bitrate", "Bandwidth", "Latency", "Ping",
    "Spoof", "Trojan", "Worm", "Malware", "Script", "Syntax", "Byte", "Pixel", "Vector", "Router",
    "Node", "Host", "Uplink", "Downlink", "Datastream", "Codec", "Cache", "Cookie", "Token Ring", "Handshake",
    "Loopback", "Null", "Sector", "Firmware", "Opcode", "Bytecode", "Sandbox", "Override", "Kilobyte", "Subroutine",
];

pub const MYTHICAL: &[&str] = &[
    "Wraith", "Banshee", "Ghoul", "Golem", "Kraken", "Wyvern", "Basilisk", "Chimera", "Griffin", "Hydra",
    "Cyclops", "Minotaur", "Centaur", "Harpy", "Siren", "Gorgon", "Manticore", "Phoenix", "Djinn", "Ifrit",
    "Kitsune", "Tengu", "Oni", "Kappa", "Wendigo", "Yeti", "Sasquatch", "Selkie", "Kelpie", "Sprite",
    "Pixie", "Imp", "Gremlin", "Troll", "Ogre", "Giant", "Leviathan", "Behemoth", "Roc", "Thunderbird",
    "Valkyrie", "Kirin", "Specter", "Phantom", "Revenant", "Lich", "Vampire", "Werewolf", "Doppelganger", "Changeling",
];

pub const PLACES: &[&str] = &[
    "Gutter", "Alley", "Canyon", "Delta", "Harbor", "Bayou", "Badlands", "Barrens", "Bridge", "Tunnel",
    "Sewer", "Rooftop", "Overpass", "Underpass", "Junkyard", "Dock", "Pier", "Quarry", "Mine", "Ridge",
    "Cliff", "Mesa", "Gulch", "Ravine", "Marsh", "Swamp", "Fen", "Moor", "Tundra", "Steppe",
    "Prairie", "Desert", "Dune", "Oasis", "Glacier", "Fjord", "Lagoon", "Reef", "Atoll", "Crater",
    "Summit", "Hollow", "Grotto", "Cavern", "Arroyo", "Wharf", "Freeway", "Interchange", "Subway", "Stairwell",
    "Sea",
];

pub const SOUNDS: &[&str] = &[
    "Crackle", "Hum", "Snap", "Rattle", "Hiss", "Buzz", "Clang", "Clank", "Thud", "Thump",
    "Boom", "Bang", "Crash", "Screech", "Shriek", "Howl", "Growl", "Snarl", "Purr", "Whir",
    "Whine", "Drone", "Click", "Clack", "Tick", "Tock", "Pop", "Fizz", "Sizzle", "Hush",
    "Murmur", "Whisper", "Echo", "Rumble", "Roar", "Chime", "Clatter", "Squeal", "Twang", "Thrum",
    "Plink", "Bleep", "Crunch", "Chirp", "Croak", "Wail", "Yelp", "Ripple", "Patter", "Jingle",
];

pub const ACTIONS: &[&str] = &[
    "Drift", "Dash", "Smash", "Lurch", "Slip", "Sprint", "Vault", "Dodge", "Feint", "Lunge",
    "Parry", "Pounce", "Prowl", "Stalk", "Sneak", "Creep", "Crawl", "Climb", "Leap", "Bounce",
    "Swerve", "Skid", "Spin", "Twist", "Grind", "Slash", "Stab", "Punch", "Kick", "Shove",
    "Grab", "Snatch", "Swipe", "Steal", "Fade", "Vanish", "Blink", "Hover", "Glide", "Soar",
    "Plunge", "Dive", "Surge", "Rush", "Hurtle", "Scramble", "Tumble", "Sidestep", "Juke", "Ricochet",
];

pub const TIME: &[&str] = &[
    "Midnight", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday", "Twilight", "Zero Hour",
    "Noon", "Daybreak", "Sundown", "Witching Hour", "Overtime", "Deadline", "Countdown", "Doomsday", "Tomorrow", "Yesterday",
    "Someday", "Weekend", "Holiday", "Season", "Winter", "Spring", "Summer", "Autumn", "Harvest", "Lunar",
    "Decade", "Century", "Millennium", "Epoch", "Era", "Moment", "Instant", "Second", "Minute", "Hourglass",
    "Clockwork", "Alarm", "Curfew", "Shift", "Night Shift", "Graveyard Shift", "Last Call", "Encore", "Afterhours", "Sunup",
];

pub const NUMBERS: &[&str] = &[
    "Zero", "Nine", "Seven", "Double", "One", "Two", "Three", "Four", "Five", "Six",
    "Eight", "Ten", "Eleven", "Twelve", "Thirteen", "Twenty", "Forty", "Hundred", "Thousand", "Million",
    "Single", "Triple", "Quad", "Dozen", "Score", "Gross", "Half", "Quarter", "Prime", "Odd",
    "Even", "Infinity", "Negative", "Ninety", "Fifty", "Sixty", "Seventy", "Eighty", "Thirty", "Fourteen",
    "Fifteen", "Sixteen", "Seventeen", "Eighteen", "Nineteen", "Twin", "Trio", "Quartet", "Pair", "Solo",
];

pub const PLANTS: &[&str] = &[
    "Thorn", "Nettle", "Hemlock", "Nightshade", "Briar", "Bramble", "Thistle", "Ivy", "Moss", "Fern",
    "Lichen", "Kudzu", "Ragweed", "Hogweed", "Foxglove", "Belladonna", "Mandrake", "Wolfsbane", "Yarrow", "Sage",
    "Thyme", "Rue", "Clover", "Dandelion", "Poppy", "Lotus", "Orchid", "Lily", "Heather", "Tulip",
    "Hazel", "Willow", "Birch", "Cedar", "Pine", "Juniper", "Cypress", "Elm", "Maple", "Aspen",
    "Rowan", "Yew", "Holly", "Mistletoe", "Sumac", "Cactus", "Agave", "Sorrel", "Reed", "Bracken",
];

pub const TITLES: &[&str] = &[
    "Doc", "Preacher", "Saint", "Judge", "Professor", "Captain", "Sergeant", "Major", "Colonel", "General",
    "Admiral", "Chief", "Boss", "Baron", "Duke", "Count", "Earl", "Lord", "Lady", "Duchess",
    "Prince", "Princess", "Cardinal", "Deacon", "Abbot", "Monk", "Nun", "Sheriff", "Marshal", "Deputy",
    "Ranger", "Scout", "Pilot", "Driver", "Courier", "Butcher", "Baker", "Tailor", "Smith", "Mason",
    "Miner", "Sailor", "Hunter", "Fisher", "Farmer", "Teacher", "Nurse", "Medic", "Mechanic", "Clerk",
];

pub const SPACE: &[&str] = &[
    "Black Hole", "Event Horizon", "Wormhole", "Supernova", "Nova", "Nebula", "Quasar", "Pulsar", "Neutron", "Void",
    "Vacuum", "Orbit", "Gravity", "Zenith", "Nadir", "Apogee", "Perigee", "Starfall", "Stardust", "Dark Matter",
    "Red Giant", "White Dwarf", "Singularity", "Satellite", "Moonshot", "Galaxy", "Cosmos", "Asteroid", "Corona", "Eclipse",
    "Meteor", "Comet", "Sunspot", "Starlight", "Moonlight", "Halo", "Parsec", "Lightyear", "Redshift", "Big Bang",
    "Polaris", "Andromeda", "Constellation", "Starburst", "Cosmic Ray", "Solar Wind", "Magnetar", "Blazar", "Exoplanet", "Moon",
    "Star", "Planet", "Orbiter", "Gamma Ray",
];

pub const SPIRITS: &[&str] = &[
    "Angel", "Demon", "Ghost", "Spirit", "Shade", "Seraph", "Cherub", "Wisp", "Poltergeist", "Ancestor",
    "Deity", "Avatar", "Herald", "Reaper", "Shadow", "Archangel", "Nephilim", "Spook", "Haunt", "Apparition",
    "Wight", "Familiar", "Totem", "Guardian", "Muse", "Fetch", "Genius", "Loa", "Kami", "Orisha",
    "Elemental", "Incubus", "Succubus", "Fiend", "Devil", "Archon", "Aeon", "Eidolon", "Visitor", "Presence",
    "Entity", "Soul", "Psychopomp", "Lemure", "Hob", "Boggart", "Bogeyman", "Phantasm", "Spirit Guide", "Thrall",
    "Ghost Light",
];

pub const PEOPLE: &[&str] = &[
    "Stranger", "Wanderer", "Drifter", "Nomad", "Outlaw", "Outcast", "Pariah", "Exile", "Rogue", "Rebel",
    "Renegade", "Heretic", "Zealot", "Prophet", "Hermit", "Pilgrim", "Martyr", "Orphan", "Widow", "Vagrant",
    "Fugitive", "Deserter", "Mercenary", "Assassin", "Thief", "Smuggler", "Saboteur", "Spy", "Witness", "Survivor",
    "Stray", "Loner", "Maverick", "Upstart", "Prodigy", "Savant", "Fanatic", "Lunatic", "Dreamer", "Sleeper",
    "Watcher", "Keeper", "Seeker", "Nobody", "Somebody", "Anyone", "Insider", "Rookie", "Veteran", "Mystic",
    "Skeptic", "Gambler", "Trickster", "Liar", "Vandal", "Bandit", "Ronin", "Recluse", "Squatter",
];

pub const CATEGORIES: &[(&str, &[&str])] = &[("Body parts", BODY_PARTS), ("Animals", ANIMALS), ("Animal parts", ANIMAL_PARTS),
    ("Objects", OBJECTS), ("Emotions", EMOTIONS), ("Natural events", NATURAL_EVENTS), ("Materials", MATERIALS),
    ("Colors", COLORS), ("Games", GAMES), ("Matrix terms", MATRIX), ("Mythical creatures", MYTHICAL), ("Places and terrain", PLACES), ("Sounds", SOUNDS), ("Actions", ACTIONS), ("Time", TIME), ("Numbers", NUMBERS), ("Plants", PLANTS), ("Titles and roles", TITLES), ("Space", SPACE), ("Spirits", SPIRITS), ("People", PEOPLE)];

/// handles of the books' own characters (their shadowtalk posts), kept only as hashes (FNV-1a 64 of the lower-case handle;
/// this public copy holds no book text): a generated name equal to one (case ignored) is skipped; a word may still be part
/// of a longer name (Steel Moth)
pub const HANDLE_HASHES: &[u64] = &[
    0x00304267c3cbe6b8, 0x01537014ec41c870, 0x0185f881ac1e0fb7, 0x022c8361509eba14, 0x026a683aa75f8e75, 0x02743f3dc53e7662,
    0x033e3b9f45e3c1fa, 0x035e572b8b72817c, 0x037aa2feda694b4d, 0x037f22a475f4e5f1, 0x03c75db6e18f29d2, 0x0468c2d93284a85d,
    0x047982c8417a065b, 0x04a05cc074e8a41b, 0x04f23ffcb5b11ca0, 0x04fbd17634a6cde8, 0x05c36cdaf1e57b98, 0x063a9360d89a0c16,
    0x063f513659618d12, 0x071579bd57584385, 0x07502b650fbe468f, 0x08195a19177583c9, 0x082d6a97ecc3491c, 0x083862b596c58677,
    0x085cc3c2425b487c, 0x088e2c07b5393246, 0x089c3c07b5458ad2, 0x08be3d07b56272eb, 0x08eb672ec893550c, 0x092595fc9e31a387,
    0x099d2cfc28646310, 0x09ecbbb21208db20, 0x09ff35259843e03f, 0x0a7365cc5f821e54, 0x0aa65acc5fad653c, 0x0b152854683256f6,
    0x0b601852be4ac50b, 0x0b77693c25e05672, 0x0b996b2dbfc7f57f, 0x0bd108911963a54f, 0x0be3b1b83bc68e44, 0x0ce18b2be5efb89d,
    0x0dd2eeaf26b2887c, 0x0ec7dd13df373d5f, 0x10401f74499f0810, 0x11483c194a05317d, 0x11c9673416541bb4, 0x11fb31ad5a1f35c4,
    0x120ccfda0e209374, 0x126582191dc1c9b8, 0x12a840b62a85ab98, 0x12b640b62a91e8f4, 0x12c88b122493c058, 0x131f47ce531eeaf4,
    0x138837cce4f12af0, 0x145cf3323d175f59, 0x1478b16482d0ad4a, 0x150bb5f2026937a5, 0x151bece13293fa6e, 0x15fb8bb9682847ea,
    0x1613a5e1ff83074f, 0x1623dfb6a5054cda, 0x169cc871de999acd, 0x182a99b313c21da5, 0x18b3fb5899e0d4e6, 0x191498655a0b00c2,
    0x19f666142aa43266, 0x1a1d531921dc24e4, 0x1a7c43dd8d35b775, 0x1becce66e79da085, 0x1c8cab9e9818dcec, 0x1cc18a5a920ab9b6,
    0x1cf5ed71a4ec2ebd, 0x1d8fd4d15b33280b, 0x1e6a020b370783df, 0x1eceb4eb7826394c, 0x1ee195127c80df0c, 0x1f6e505f6ea2d917,
    0x203f1c77695972b8, 0x20e58b39b81b4be5, 0x215b1c19258f163c, 0x215b2319258f2221, 0x220bcce27242e1e9, 0x237d43d8483b23c7,
    0x2401ff8cbe2bdd13, 0x244de9383904f142, 0x25a1b30c310ecce9, 0x278a7440ff695740, 0x27c7f832a701adca, 0x280576ae78294534,
    0x281d6d17af5b52d9, 0x28247517af617f1f, 0x292f83a64e0bc251, 0x29ec7b893cec6800, 0x2a87680a34c8dc11, 0x2a8dcf626b4006ec,
    0x2ab5eae465594c8b, 0x2ad314b47d75298a, 0x2b0a6ed6d81a4d0d, 0x2b6051f6a50fae2e, 0x2b84a5192bbd6798, 0x2ba2c694b89142d9,
    0x2bbe5ce6a5772aab, 0x2bc8e0192bf798a5, 0x2c7340bbdd57cd1f, 0x2d0190bd25d540cc, 0x2d3e6ef2a81e92f2, 0x2dd58f7577a3e26c,
    0x2df220156cc7162d, 0x2e55a5cc742f15d7, 0x2e57442adca81430, 0x2e95a7c0d66485d2, 0x2ec52b31d3538e2e, 0x2f3db521919ef0b1,
    0x2ff4f1ef38b0c7ad, 0x3000e56026044164, 0x314de620714ce18d, 0x31f5bd2b2809e046, 0x3204462e13fcf169, 0x324501dc78669e2f,
    0x3250a3b48351fca9, 0x32ab7b2977c68a4b, 0x3313ee2b3c76a932, 0x331decddbf4b258c, 0x331dfcddbf4b40bc, 0x334a24192fe374ca,
    0x338d98d3b02f2d98, 0x343ecdd74817490a, 0x3445cdd7481d67b8, 0x3460cbae3ad8be88, 0x34cd52242a65800d, 0x356999ced40abec2,
    0x359e8b1bc9da6a9e, 0x35c95b48350f367b, 0x369b68760315eb5e, 0x369f6ddf90e81a92, 0x36c12e3654c60799, 0x370dc7b575edeef8,
    0x3742cd19e4c48b7f, 0x3805a186f76a80db, 0x3947cfa4ef88cc41, 0x39c3a298a3087cc5, 0x39d9164ed569256e, 0x39ed01c922162c5f,
    0x3b0f8a191eff4801, 0x3b3bb7490dee3f4c, 0x3bcb6880facfa133, 0x3bd13d5b2a52e7c5, 0x3bdf75d69e9f5e50, 0x3c9f20708610f2d0,
    0x3d9794c2cbefd496, 0x3da05a1936382708, 0x3dbb5219364ee128, 0x3dbb5619364ee7f4, 0x3e516931d2eeae2c, 0x3fd387e1babd2c58,
    0x3fff95e1bae27f0d, 0x401f52cc7e63bd87, 0x4028e2c821d16ca4, 0x41804d728eb78f02, 0x41b39cc076eb8373, 0x41ddd066e6d870d8,
    0x41f44e26b90ca06b, 0x4290b7c04c58a3c0, 0x42c2479e9ab7ecea, 0x4357fee79650fc90, 0x43b742c1a5ff0519, 0x43da998bbc350256,
    0x447625d80006f3c6, 0x447de838f3ffccf6, 0x44b7961ce78c6fe0, 0x45062e6dc6a81ee5, 0x453254ad76ea8a5a, 0x456dbc8b91be2612,
    0x457d44cf360b67d0, 0x45e6027a300b8b24, 0x4676a030b135a9f5, 0x46c4c35993a81766, 0x46cec9e19293f406, 0x46fbe05993d78b1d,
    0x4728e453fd815f00, 0x475da6deec5e41f3, 0x495c81bb4d19d261, 0x4a2fd952a005a3ae, 0x4a7a15a8ca84ebc4, 0x4aad8ddd0850c44e,
    0x4abbaca40bb6fe75, 0x4b1ed78470ab4431, 0x4bac4db07392fc8e, 0x4bc7cfe51a68b2e3, 0x4bee1896a299c1d5, 0x4c2529866d6be956,
    0x4c2e16b76a23b700, 0x4c9aa37043752c7f, 0x4ccc32dca95ac80c, 0x4d0e6e1fbfff55fa, 0x4d1a631a19965ca6, 0x4d88d974fc3fbb90,
    0x4e278418e64c3dc4, 0x4f1f18664814d121, 0x4f3d65cda7a42e12, 0x4f40fc8e75bee965, 0x4f895fea129d89f5, 0x5151cf951be662e4,
    0x51862de35225d253, 0x51911257c9eac1af, 0x51a58e800e2d6410, 0x525eecacbcd07359, 0x52adf2589fa035c7, 0x5382d9a847814c60,
    0x547362fb0945561e, 0x5480ae61587b64cd, 0x55288f94a5a1d17e, 0x555c980a6353c409, 0x556d44e1cea0f26a, 0x561b9e8a8a63a830,
    0x5731ce73f1c3138f, 0x580f125ae78a069c, 0x582358aca69bc1db, 0x59f6e6bb328f88dd, 0x5a8c0586853cd97b, 0x5aa314c7cc27edc3,
    0x5b9f594711b49793, 0x5bac225b9925d895, 0x5d0871107f51e339, 0x5e1156d7544133da, 0x5edd4c18b11e71f6, 0x630e62505863164e,
    0x6373f07d73160f61, 0x63b11b49bba99d2a, 0x63e579179323b9a1, 0x64a75618be1d4c52, 0x65b4c526d8d8fe32, 0x65ef1057b89e4ea2,
    0x67aeb2bc11fd5bfa, 0x6843004d5982e419, 0x6887238df4a4d36a, 0x68a3531085402307, 0x68bbee05d3f4d18b, 0x6922cf194eeb91c2,
    0x6965df9f77a618c0, 0x69a599cbdc1bcbc6, 0x6a9b423083c75547, 0x6aac19902c15636a, 0x6ac844a48fc32932, 0x6b606fe31e6d9f05,
    0x6b8ac3173f59b970, 0x6bee1b58e7e1dd15, 0x6c482390613e9da2, 0x6c49200e27333474, 0x6c4c6e78279e8711, 0x6d9bdb452e8ad78b,
    0x6dcd62968a810a3a, 0x6de592493a8ba3aa, 0x6edf15b821e1bccc, 0x6f604b793cbf08c8, 0x70380dfabcb03626, 0x705ba6eab0f096c6,
    0x70c3e0520997aabb, 0x71661ac85fbb8771, 0x719de27fedcff6d3, 0x723a1e7aae1b5354, 0x73da6f9f0ae80cbb, 0x74bfae6bd65cb3e6,
    0x75c2ce0a5b944796, 0x76484fcbb3b2c434, 0x7670901f9461c455, 0x76b36d98d4751166, 0x76bc2426251f2dd3, 0x76e31ad642f7b8f9,
    0x77fd5e1956a203dd, 0x7959b96a32f0ceaa, 0x796498bc9b9af45e, 0x7a426f70bcf26a03, 0x7a50d6fadcc5bc82, 0x7b6118aa4e1424c0,
    0x7b7f0aadd33cdac4, 0x7b81a30f3c60d7f7, 0x7bc6be8a208407b8, 0x7bd00f882a57e828, 0x7c86b8dddbcfc06b, 0x7c943749776b37da,
    0x7dcb81233999106b, 0x7de3e0cec77f50d3, 0x7e2f2f9486fb93fb, 0x7e501bbb904e60f6, 0x7e6ada4e09c15a38, 0x7ed42892fe4e038a,
    0x7f0fe14a3a83e8cb, 0x7f7736af068aaa43, 0x7fdcbd140cbb81bb, 0x8033a4d93755da72, 0x80e6284ab960f13c, 0x80f5d6c7de9b3c6a,
    0x8191fc6e7f2be235, 0x81b948a8b6521422, 0x822b417cc96509cb, 0x824a8a3f9b107c51, 0x8253c8ef165fff04, 0x82657b3f9b272a8c,
    0x82c6d8dfbb87db25, 0x8363b4d8534d14ac, 0x8442877b5ef0aca7, 0x849dff387919661f, 0x85497f309c398678, 0x85657e6730abe435,
    0x85bdfb2db9bdf73b, 0x8652676dc49c1ff5, 0x869e67ef69ca2c58, 0x88517a162dc7ad6a, 0x88dda1bfa885d487, 0x88edcc6edaefc7ff,
    0x88f748ef8f8da67d, 0x89052f5b28f30963, 0x893985bfa8d403a0, 0x898eeeb1aaf431eb, 0x89bfca009f44310a, 0x89cab11960d9fb76,
    0x89e9be1960f4c21c, 0x8a0db9938af065b5, 0x8abd037720238fcb, 0x8ac625bb85ed202b, 0x8b8d134362952022, 0x8c263f6c3a3f2cea,
    0x8c4cb8ce0d65effb, 0x8d4775c2fa7190c3, 0x8dd5e20681836979, 0x8eba28b72a8c3695, 0x8f0e0b9e6ed4a392, 0x8f101e8cb2e5d020,
    0x8f2635ed09969d25, 0x8fa9d7e51028e453, 0x8fbafc37c713cad1, 0x8fc3097e519b8903, 0x9024e671e6e4fd68, 0x9053da3bcca8513a,
    0x9077d0a4e172675d, 0x90d66acea95b1dfb, 0x90e0e2a4e1cb6efc, 0x9130ed9ec3ce4f98, 0x92127850f613ae0f, 0x9247d9669e97eb6e,
    0x93949d7e6d5d7d39, 0x941928c7ecab1043, 0x9447a0b6a1ca4097, 0x947030bd4454d37e, 0x94e34b5bb404f0fc, 0x9546a32d1f916994,
    0x959f98b78df883ec, 0x96171bcd2e89f52b, 0x97a82300f3cb83eb, 0x980b99ade42277d6, 0x980e3a0800c29a02, 0x9822c43cf558b966,
    0x98421081b4c0dfa9, 0x9a7e850dd6f66519, 0x9b3d61536c578569, 0x9b92dad36a1821ee, 0x9bdfb9e52e9ece1c, 0x9be8c5f64f26c30f,
    0x9c2e658a5b9a09fe, 0x9c59bad77a77ca12, 0x9c9f4b3e6d265637, 0x9d1120753d7e1a91, 0x9d63fc5d5f4e5a9f, 0x9d7bc2c1564a99bc,
    0x9e1e2b5c07b073d9, 0x9e32a9622c9849d7, 0x9eca2dde13903d98, 0x9f43864c2a4dbec5, 0x9f799a747d170659, 0x9fc6d87395a1a135,
    0xa051bc1cc301d805, 0xa079e4659e49f95b, 0xa0c66dc180f60812, 0xa0d8bb498c6b6d44, 0xa146a3ed21d8cc21, 0xa1c297d42b5d9688,
    0xa1c6b0f7ffbfbd54, 0xa1e48c91a2c4231f, 0xa2243cae26743791, 0xa2bdaeb4decb1ae9, 0xa30b4e5fc9b57896, 0xa39a1e08d34c31f6,
    0xa43ac667d175d05c, 0xa44326222a5af5d1, 0xa44e8ae8ad65ab5e, 0xa49a1919173694ac, 0xa4b27e7f8f5c2d06, 0xa5a87ac5b0b379b1,
    0xa5d028482d736a84, 0xa5e84c0db713a4b2, 0xa622c9a602d1a0f8, 0xa6744d568d2ac7c0, 0xa68a308f8f5aa006, 0xa6d71f78ccaa3834,
    0xa75e3dd8181e269a, 0xa75f68bd237499e5, 0xa7649f9370630641, 0xa7b5000a0516379a, 0xa82d3b811a3fb27f, 0xa8425eeddeeb1532,
    0xa9611f724e7efcc5, 0xa9aacce77116c010, 0xaa19a78e404dea20, 0xaabbf578f0199185, 0xab2ff4c0893f5aa0, 0xab6ee7831693ce68,
    0xac5dbc94234842df, 0xac6270c2e890ca99, 0xaca1c12bf961e2be, 0xad0be44eb73e601b, 0xad5013358aaa20f0, 0xadd8f636db2a2770,
    0xae550be3a09641c9, 0xae6849fd803df642, 0xaf125c2ac5baae5f, 0xaf8501610306dcd0, 0xafbd02440b65502f, 0xafd3465be0ac8d6a,
    0xb090590d885fe3cf, 0xb0fb2e83eca96c52, 0xb16fd82eeb6571c3, 0xb2459d4cd464f3f6, 0xb25731efac9ac1df, 0xb25f4b1ff8a38f2f,
    0xb28d5e45ff26f8ce, 0xb2ca1b8335861ae1, 0xb2d7c18e27010b81, 0xb373c46c6d9c00b3, 0xb38ec22373a62bf9, 0xb4c67a3d6004b47a,
    0xb51f09503c235e22, 0xb64714d0854998ad, 0xb6b2833641758555, 0xb75191ddc3ea58d1, 0xb7526d9ef1234f62, 0xb7597ecd3a694637,
    0xb7e3bf12b69028d7, 0xb7f3f0a40247d9a7, 0xb832cf1b47abbe09, 0xb8c50f6e9f93e3d5, 0xb95cd8cf21a32fe1, 0xba9cb59bb6bd3397,
    0xbaa4fecd4bd97116, 0xbae0f5f541018423, 0xbc4e8087c5b56924, 0xbd4bc38de045c859, 0xbe20524776b54a0a, 0xbe35e7bf5cbf7c8a,
    0xbf26f20dc52ad1ba, 0xbfbf324b1264d0cd, 0xbfedd21f6f583ddd, 0xbff79e1980291593, 0xc02567b7ef6d3916, 0xc12de145ffb9d8d6,
    0xc2a7597d39be648a, 0xc2b12bfaaa3042a8, 0xc391d8edabc71b15, 0xc3bf829d697eb50a, 0xc3e61f8e4edcce44, 0xc4d8338b82c46998,
    0xc4f55fa86d182678, 0xc506473a8462ebdd, 0xc54862fd753bb73d, 0xc5ffeabde46eecf6, 0xc63a4f152ca53c58, 0xc7b103ad15cf9930,
    0xc866b13bd2835377, 0xc8eef5517cdeae31, 0xc8fe76a8d8b0a3dc, 0xc9844219ac5e518d, 0xc98b061a8f5730cf, 0xc9f2c08f86c640fa,
    0xca3b74348eefe1a7, 0xca9a2e18f46206c8, 0xcaa92057fb7736c5, 0xcaaf3f18f4747fb5, 0xcb2ec6e2328b470f, 0xcb2f5b79448851d2,
    0xcc0ebdab7e1d4157, 0xcc69875325d601b6, 0xcc6aaa6c72f075d4, 0xcdd0201c211a9f9f, 0xce21b5c30ba1257c, 0xce46eb1987694819,
    0xce532ec0b11610f6, 0xce56ab54899fae03, 0xce6d244da81c8a7e, 0xcf26ed7dc2c15b1a, 0xcf50ff22e5542ed1, 0xd01b35534609e3af,
    0xd086d707125a00e0, 0xd0d88faf8e743a2b, 0xd139a71ac6bc73e0, 0xd142ebe83007f63c, 0xd28fc8bf5dae87ad, 0xd2ae7fe8fcea22c0,
    0xd32197a5dcd0850b, 0xd38e022af2d0efa5, 0xd4139f541fe28a66, 0xd46b2052638adf85, 0xd47e43a675da1955, 0xd4ddda2496fb93c1,
    0xd58a4d9d432883a3, 0xd6580efb62c7f1af, 0xd69ac4996798c8f7, 0xd7e70154cc17e6bc, 0xd7f351ff1b180229, 0xd8114892a6bead5d,
    0xd8b891be2fe279b0, 0xd8dc56489cfa021b, 0xda3d1ba2a7807595, 0xda3d1da2a78078fb, 0xdb1091d60c14f4d1, 0xdb6cf2c36c74a905,
    0xdb8b2b7793528b4c, 0xdbea6db639002eab, 0xdcf44ba7082d71b2, 0xdd3ed5978d807a4c, 0xddcca92680c6cc1e, 0xdf78a95392af52e1,
    0xe0486b3ea5958d71, 0xe1591a5e96201d9a, 0xe160397908eac266, 0xe36683643dfc3a46, 0xe3c94459ebd9f48e, 0xe403bd025f0d1e1a,
    0xe490e1379fc44268, 0xe4e0e36b72b39514, 0xe5709aaf5b30a1e3, 0xe5bdb611133e64e7, 0xe5c283197707b4ca, 0xe6bb4563bc429bb6,
    0xe6d3c2260a27db10, 0xe7080ab00636fbdd, 0xe7c182223def3d83, 0xe851b96f7733170a, 0xe8a8d624c98d52f5, 0xe8ac004d42ea3ac8,
    0xe951c444e4a433b1, 0xe95d0e7e94964ff6, 0xe97710042dd06aed, 0xea6195fd365ac956, 0xec33336c130f7dea, 0xecc8748bd6983875,
    0xece474b2c6478b22, 0xed90f48bd7428f82, 0xeddf495d08422715, 0xedf46b09d8d10c70, 0xeed53962dcbc7dd1, 0xef273979169a7bf3,
    0xef31c1a02a964965, 0xefd84ab28c7ffc98, 0xefda10c162379898, 0xf003abe13eab5ddc, 0xf0b85669091895a5, 0xf0cc9878b435d453,
    0xf26147f8a00af2fb, 0xf27313282936c16c, 0xf2f8e21702e65c99, 0xf3253fdf662e1e6e, 0xf33f818e7754af54, 0xf3693ee04f37133b,
    0xf40f3c00c24da9b0, 0xf48726ded4141b3e, 0xf48e785c29e0f022, 0xf6654a48f75c7fb9, 0xf6f800738739ead1, 0xf7e1cda47e4fe6fb,
    0xf8608e17d0b52029, 0xf874a80764244042, 0xf876019befc3c4a9, 0xf972d3d5350d8840, 0xf9fee16607c21e7c, 0xfaaab3e7764d32f3,
    0xfb4d907243d73306, 0xfb99ba8af198eadf, 0xfc53862719a68f61, 0xfcb30b563d5d631a, 0xfd298a9b1e1cfe92, 0xfde72492eff5806f,
    0xfdf38cebfd2879fd, 0xfe07b70916e088cc, 0xfe44a743754f960b, 0xfe728dc4d2b36e26, 0xfee6a405c7314c6c, 0xff1f87c603194a23,
    0xff829f5cb84e5125, 0xffcae49be2f70668, 0xffd0ef9be2fb84c7,
];

/// FNV-1a 64
pub fn handle_hash(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
/// whether a name (case ignored) is a book character's handle
pub fn is_book_handle(name: &str) -> bool { HANDLE_HASHES.binary_search(&handle_hash(&name.to_lowercase())).is_ok() }

/// A random runner name: one word (40%) or two words from any categories (60%); two short words (6 letters or fewer, no
/// space) are joined into one ("Clang" + "Raven" = "Clangraven"), others stay two words; never a book character's handle,
/// never one of `avoid` (case ignored).
pub fn random_name(avoid: &[String]) -> String { random_name_with(&mut super::generate::random_below, avoid) }
/// the same with the caller's random numbers (`rb(n)` = a number below n), so a seeded character gets the same name again
pub fn random_name_with(rb: &mut dyn FnMut(usize) -> usize, avoid: &[String]) -> String {
    fn pick(rb: &mut dyn FnMut(usize) -> usize) -> &'static str { let (_, ws) = CATEGORIES[rb(CATEGORIES.len())]; ws[rb(ws.len())] }
    for _ in 0..200 {
        let x = pick(rb);
        let n = if rb(10) < 4 { x.to_string() } else {
            let y = pick(rb);
            if y == x { continue; }
            if !x.contains(' ') && !y.contains(' ') && x.len() <= 6 && y.len() <= 6 { format!("{x}{}", y.to_lowercase()) } else { format!("{x} {y}") }
        };
        let low = n.to_lowercase();
        if is_book_handle(&low) || avoid.iter().any(|a| a.to_lowercase() == low) { continue; }
        return n;
    }
    "Nobody".into()
}
