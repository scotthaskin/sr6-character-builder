"""Entries for melee weapons, firearms, heavy weapons and vehicles: a hand-written line for well-known models (our own
words), or a line worked out from the item's stats, put in front of the composed stat sentence."""
import re
import ch_rest
from fmt import stat

BANDS = ["close", "near", "medium", "far", "extreme"]

HAND_W = {
    # melee
    "Katana": "The samurai sword: a two-handed blade, sharp and well balanced, and a street-samurai favourite.",
    "Combat axe": "A heavy two-handed axe that trades finesse for raw damage.",
    "Combat/survival knife": "A sturdy fighting knife that doubles as a tool; it can be thrown in a pinch.",
    "Knife": "A plain knife: cheap, concealable and always useful.",
    "Sword": "A one-handed sword for anyone who can't stretch to a katana.",
    "Polearm": "A long-hafted blade that keeps enemies at a distance.",
    "Forearm snap blades": "Blades strapped to the forearm that spring out on command.",
    "Monofilament whip": "A weighted monofilament line that slices through almost anything; dangerous to its user, too.",
    "Club": "A blunt stick that deals Stun damage.",
    "Extendable baton": "A collapsible baton that fits in a pocket.",
    "Sap": "A weighted blackjack for knocking people out.",
    "Staff": "A two-handed fighting staff.",
    "Stun baton": "Security's standard tool: an electrified baton that deals electrical Stun damage.",
    "Telescoping staff": "A staff that collapses to a carryable size.",
    "Telescoping ladder staff": "A collapsible staff that also works as a short ladder.",
    "Bullwhip": "A long leather whip, more for show and disarming than damage.",
    "Knucks": "Brass knuckles: punches deal Physical damage.",
    "Shock gloves": "Gloves that deliver an electrical jolt with each punch.",
    "Bike chain": "A length of chain swung as a weapon.",
    "Ballistic shield": "A bullet-resistant shield that adds to Defense Rating and can bash.",
    "Riot shield": "A riot-control shield that can deliver an electric shock.",
    # firearms
    "Ares Predator VI": "The classic shadowrunner sidearm: a reliable heavy pistol with a built-in smartgun system.",
    "Ares Viper Slivergun": "A heavy pistol that fires flechettes: brutal at close range against unarmored targets.",
    "Browning Ultra Power": "A dependable heavy pistol popular with security.",
    "Colt Government 2076": "A modern take on the classic Colt service pistol.",
    "Colt Manhunter": "A heavy pistol favoured by bounty hunters and police.",
    "Ruger Super Warhawk": "A big-bore revolver with stopping power to spare.",
    "Ares Light Fire 70": "A light pistol designed to take a silencer.",
    "Ares Light Fire 75": "The Light Fire 70 with an integrated silencer and smartgun.",
    "Beretta 101T": "A light pistol for everyday carry.",
    "Beretta 201T": "A light pistol that can fire full auto in short spurts.",
    "Colt America L36": "A cheap, common light pistol.",
    "Fichetti Security 600": "A light pistol with a large magazine, popular with security guards.",
    "Ruger Redhawk": "A light revolver that hits harder than most light pistols.",
    "Fichetti Tiffani Needler": "A tiny, elegant hold-out that fires flechette needles.",
    "Streetline Special": "A cheap hold-out pistol that's easy to hide.",
    "Walther Palm Pistol": "A two-shot hold-out that can fire both barrels at once.",
    "Defiance Super Shock": "A taser that fires on a wire for electrical Stun damage.",
    "Yamaha Pulsar I": "A wireless taser pistol.",
    "Yamaha Pulsar II": "An improved Pulsar taser pistol.",
    "Ares Crusader II": "A machine pistol with a smartgun system, good in bursts.",
    "Ceska Black Scorpion": "A compact machine pistol that can fold into a small package.",
    "Steyr TMP": "A machine pistol that can spray full auto.",
    "Colt Cobra TZ-100": "A compact SMG for close-in work.",
    "Colt Cobra TZ-110": "The mid-range model of the Cobra SMG line.",
    "Colt Cobra TZ-120": "The top Cobra SMG, with the best range of the family.",
    "FN P93 Praetor": "A high-end SMG that hits harder than most, with full auto.",
    "HK-227": "A security favourite: a reliable SMG with a smartgun system.",
    "Ingram Smartgun XI": "An SMG built around its smartgun system, with a gas-vent for bursts.",
    "SCK Model 100": "A Japanese SMG with a smartgun, popular with corporate security.",
    "Uzi V": "A cheap, compact full-auto SMG.",
    "AK-97": "The rugged, reliable assault rifle found everywhere.",
    "Ares Alpha": "An assault rifle with an underbarrel grenade launcher and smartgun.",
    "Colt M23": "A cheap assault rifle.",
    "FN-HAR": "A high-end assault rifle with a smartgun system.",
    "Yamaha Raiden": "A modern bullpup assault rifle with a smartgun.",
    "Ares Desert Strike": "A semi-automatic sniper rifle built for long range.",
    "Barret Model 122": "A huge anti-materiel rifle that can punch through vehicles.",
    "Cavalier Arms Crockett EBR": "A battle rifle that does double duty as a sniper rifle.",
    "Ranger Arms SM-5": "A precision sniper rifle that breaks down for carrying.",
    "Remington 900": "A bolt-action hunting rifle.",
    "Ruger 101": "A hunting rifle that also serves as a cheap sniper rifle.",
    "Defiance T-250": "A pump shotgun that comes in short-barrelled versions.",
    "Mossberg CMDT": "A combat shotgun with burst fire.",
    "PJSS Model 55": "A double-barrelled sporting shotgun.",
    "Remington Roomsweeper": "A shotgun pistol that clears a room at very short range.",
    "Ares Super Squirt": "A squirt gun for chemical payloads; damage depends on the compound.",
    "Parashield DART pistol": "A dart pistol for delivering drugs and toxins.",
    "Ingram Valiant": "A light machine gun.",
    "RPK HMG": "A heavy machine gun, usually mounted on a vehicle or tripod.",
    "Stoner-Ares M202": "A medium machine gun.",
    "Panther XXL": "An assault cannon: a man-portable cannon that wrecks vehicles.",
    # heavy
    "ArmTech MGL-12": "A rotary grenade launcher with a twelve-round drum.",
    "Aztechnology Striker (missile launcher)": "A shoulder-fired missile launcher.",
    "Onotari Interceptor (missile launcher)": "A missile launcher that tracks fast targets.",
    "Grenade, fragmentation": "A classic frag grenade: heavy damage that falls off with distance from the blast.",
    "Grenade, high explosive": "A high-explosive grenade with a tighter, harder blast.",
    "Grenade, flash-bang": "A grenade that stuns with light and sound.",
    "Flash-pak": "A flashing device that dazzles anyone looking at it.",
    "Grenade, gas": "A grenade that releases a gas (bought separately).",
    "Grenade, smoke/thermal": "A smoke grenade; the thermal version also blocks thermographic vision.",
    "Grenade, stun": "A grenade that deals Stun damage in a blast.",
    "Rocket, anti-vehicle": "An armor-piercing rocket for vehicles.",
    "Rocket, fragmentation": "A rocket that sprays fragments over a wide area.",
    "Rocket, high explosive": "A high-explosive rocket.",
    "Molotov": "A bottle of fuel with a burning rag: cheap, nasty fire damage.",
    "Bow": "A bow; its Rating is the minimum Strength to use it and sets its damage.",
    "Arrow": "Standard arrows; damage and AR as the bow.",
    "Bolt": "Standard crossbow bolts; damage and AR as the crossbow.",
    "Injection arrow": "An arrow that injects a drug or toxin.",
    "Injection bolt": "A crossbow bolt that injects a drug or toxin.",
    "Crossbow, Light": "A light crossbow.",
    "Crossbow, Standard": "A standard crossbow.",
    "Crossbow, Heavy": "A heavy crossbow that hits like a rifle at near range.",
    "Throwing knives": "Balanced knives made for throwing.",
    "Throwing stars": "Shuriken for throwing.",
}

HAND_V = {
    "Dodge Scoot": "A cheap electric scooter for getting around the city.",
    "Harley-Davidson Scorpion": "A heavy cruiser bike, tough and loud.",
    "Suzuki Mirage": "A fast racing bike.",
    "Yamaha Growler": "An off-road trike.",
    "Chrysler-Nissan Jackrabbit": "A tiny, cheap electric city car.",
    "Eurocar Westwind X80": "A high-end sports car.",
    "Ford Americar": "The everywhere sedan: blends in anywhere.",
    "Honda Spirit": "A small economy car.",
    "Hyundai Shin-hyung": "A fast, cheap sports compact with good on-road handling.",
    "Mitsubishi Nightsky": "A luxury limousine with armor for executives.",
    "Saeder-Krupp-Bentley Concordat": "A luxury executive car.",
    "Ares Roadmaster": "An armored transport truck.",
    "GMC Bulldog": "A step van: common, roomy and tough.",
    "Range Rover Model 2080": "A tough, high-end SUV.",
    "Toyota Gopher": "A pickup truck.",
    "Aztechnology Sunrunner/Nightrunner": "A fast boat; the Nightrunner is the quiet smuggler's version.",
    "GMC Riverine": "An armored river patrol boat.",
    "Proteus Lamprey/Sea Snake": "A small underwater vehicle.",
    "Samuvani Criscraft Otter": "A small motorboat.",
    "YNT Delfin": "A small submarine.",
    "Artemis Industries Nightwing": "A one-person flying wing.",
    "Cessna C750": "A small passenger plane.",
    "Ares Dragon": "A heavy cargo helicopter.",
    "Ares Venture": "A business VTOL.",
    "Federated Boeing Commuter": "A passenger tilt-wing aircraft.",
    "Federated Boeing Osprey X": "A tilt-rotor transport.",
    "GMC Banshee": "A military assault VTOL.",
    "MCT-Sikorsky-Bell Seahawk": "A utility helicopter.",
    "MCT-Sikorsky-Bell Wolfhound": "A security and police helicopter.",
    "Northrup Wasp": "A one-person attack helicopter.",
    "GMC Micromachine": "A microdrone the size of a toy car.",
    "MCT Gnat": "A tiny flying microdrone for spying.",
    "Shiawase Kanmushi": "An insect-sized crawling microdrone.",
    "Sikorsky-Bell Microskimmer XXS": "A tiny hovering microdrone.",
    "GM-Nissan Flip-Flop": "A minidrone that flips between rolling and walking.",
    "Horizon Flying Eye": "A flying minidrone camera.",
    "MCT Hornet": "A small flying minidrone.",
    "Shiawase Inu": "A dog-like minidrone.",
    "Aztechnology Crawler": "A four-legged walker drone, a cheap patrol drone for security.",
    "Chrysler-Nissan Pursuit V": "A small wheeled pursuit drone.",
    "Cyberspace Designs Quadrotor": "A small four-rotor drone.",
    "Lockheed Optic-X2": "A stealthy flying surveillance drone.",
    "Federated Boeing Blackhawk": "A medium flying drone that carries a heavy weapon.",
    "GM-Nissan Doberman": "A popular wheeled security drone with a weapon mount.",
    "MCT-Nissan Roto-Drone": "One of the most popular combat drones: a cheap rotor drone that mounts heavy weapons.",
    "Nissan Oni": "A heavy anthroform drone.",
    "Nissan Samurai": "A human-sized anthroform drone.",
    "Ares Black Sky": "A large flying combat drone.",
    "Ares Packmule": "A large cargo drone.",
    "Cyberspace Designs Dalmatian": "A large flying drone.",
    "Steel Lynx Combat Drone": "A ground combat drone like a small tank on wheeled legs, with heavy armor.",
}


def _int(x):
    try: return int(re.sub(r"[^\d]", "", x) or -1)
    except ValueError: return -1


def weapon_line(g):
    parts = (g["ar"] or "").split("/")
    nums = [_int(p) for p in parts] if len(parts) == 5 else []
    bits = []
    if nums and max(nums) > 0:
        best = max(nums)
        where = [BANDS[i] for i, v in enumerate(nums) if v == best]
        reach = [BANDS[i] for i, v in enumerate(nums) if v > 0]
        bits.append(f"Best at {' and '.join(where)} range" + (f", reaching to {reach[-1]}" if reach[-1] not in where else ""))
    m = re.match(r"(\d+)([PS])", g["dv"] or "")
    if m:
        bits.append("deals Stun" if m.group(2) == "S" else "deals Physical damage")
        if "(e)" in g["dv"]: bits[-1] += " (electrical)"
    modes = ch_rest.w_modes(g)
    if "FA" in modes: bits.append("can fire full auto")
    elif "BF" in modes: bits.append("can fire bursts")
    t = ", ".join(bits) + "."
    return t[0].upper() + t[1:] if bits else ""


def vehicle_line(g):
    v = {k: _int(stat(g, p)) for k, p in [("top", r"Top Spd (\d+)"), ("body", r"Body (\d+)"), ("armor", r"Armor (\d+)"), ("seats", r"Seats (\d+)")]}
    bits = []
    if v["top"] >= 300: bits.append("very fast")
    elif v["top"] >= 180: bits.append("fast")
    elif 0 < v["top"] <= 60: bits.append("slow")
    if v["armor"] >= 12: bits.append("heavily armored")
    elif v["armor"] >= 6: bits.append("armored")
    elif v["armor"] == 0: bits.append("unarmored")
    if v["seats"] >= 10: bits.append(f"carries {v['seats']} people")
    return ("Built to be " + " and ".join(bits[:2]) + (f"; {bits[2]}" if len(bits) > 2 else "") + ".") if bits else ""


def wrap(ch, hand, line):
    base = ch.COMPOSE

    def f(g):
        txt, _ = base(g)
        lead = hand.get(g["name"]) or line(g)
        return ((lead + " " if lead else "") + txt, False)
    ch.COMPOSE = f


for ch in ch_rest.CHAPTERS:
    if ch.TITLE in ("Melee Weapons", "Firearms", "Heavy Weapons, Explosives & Missile Weapons"): wrap(ch, HAND_W, weapon_line)
    if ch.TITLE == "Vehicles & Drones": wrap(ch, HAND_V, vehicle_line)
