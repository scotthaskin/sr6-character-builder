# Vehicle / drone mod slots and hardpoints.
# Double Clutch p.120: a vehicle or drone has Chassis, Powertrain and Electronic mod slots, each equal to its unmodified
# Body; spare slots can be shifted permanently to another category at 2:1. Accessories (p.120-122) use no slots.
# Weapon mounts and trailers don't use mod slots, they attach to hardpoints: one free standard hardpoint per 3 full points
# of Body (Body/3 rounded down; Core p.295 gives the same number of weapon mounts); a small hardpoint is half a standard
# one, a large one two, a huge one three (Double Clutch p.124). Microdrones get none; small drones with Body over 3 get one
# free small hardpoint instead. Extra hardpoints are bought as mods (EXTRA_HARDPOINTS) and use Chassis slots.

# mod -> (category, slots, slots per Rating)
VMOD_SLOTS = {
    # Powertrain: secondary propulsion systems table, Double Clutch p.137
    "Amphibious, Submarine (propulsion)": ("Powertrain", 4, 0),
    "Amphibious, Surface (propulsion)": ("Powertrain", 3, 0),
    "Glide Package (propulsion)": ("Powertrain", 2, 0),
    "Hovercraft (propulsion)": ("Powertrain", 3, 0),
    "Rocket Booster (propulsion)": ("Powertrain", 3, 0),
    "Rotor (propulsion)": ("Powertrain", 4, 0),
    "Tracked (propulsion)": ("Powertrain", 2, 0),
    "Vector Thrust (LAV) (propulsion)": ("Powertrain", 5, 0),
    "Walker (propulsion)": ("Powertrain", 4, 0),
    "Wheeled (propulsion)": ("Powertrain", 2, 0),
    "Winged (propulsion)": ("Powertrain", 4, 0),
    # Chassis (skin mods use Chassis slots too)
    "Electromagnetic Shielding": ("Chassis", 0.5, 0),            # Double Clutch p.130
    "Gas dispersal security system": ("Chassis", 1, 0),          # Double Clutch p.130 (Extreme Interior Security, version 1)
    "RAM Plating": ("Chassis", 0, 0.5),                          # Double Clutch p.134: 0.5 x Rating
    # Electronic
    "Countermeasures (ECM)": ("Electronic", 1, 0),               # Double Clutch p.140
    "Passive Stealth Features": ("Electronic", 1, 0),            # Double Clutch p.135
    "MDS (Missile Defense System)": ("Electronic", 2, 0),        # Deadly Arts p.150 ("Electronic Mod")
    # Double Clutch p.123-144 (book pages), added from the mods chapter
    "Increased Structural Integrity": ("Chassis", 0, 1),         # p.125
    "Improved Handling": ("Chassis", 0, 2),                      # p.125
    "Multi-Terrain Suspension (Static)": ("Chassis", 0, 0.5),    # p.126
    "Multi-Terrain Suspension (Active)": ("Chassis", 0, 1),      # p.126
    "Milspec Plate": ("Chassis", 0, 2),                          # p.133: 2 / 4 / 6 slots for Rating 1 / 2 / 3
    "Elemental Hardening": ("Chassis", 0, 0.5),                  # p.134 (skin mod; one per element)
    "Improved Acceleration": ("Powertrain", 0, 1),               # p.134
    "Nitro Boost": ("Powertrain", 2, 0),                         # p.134
    "Improved Stability": ("Powertrain", 0, 2),                  # p.137
    "Racing Suspension": ("Powertrain", 3, 0),                   # p.137
    "Tuned Suspension": ("Powertrain", 1, 0),                    # p.137
    "Top Speed Increase": ("Powertrain", 0, 1),                  # p.138
    "Command and Control Comms (C3)": ("Electronic", 1, 0),      # p.139
    "Electronic Control Lockout": ("Electronic", 0.5, 0),        # p.140
    "Retrans Unit": ("Electronic", 1, 0),                        # p.141
    "Improved Pilot": ("Electronic", 0, 1),                      # p.141
    "Network Sharing Enhancement": ("Electronic", 4, 0),         # p.141
    "Enhanced Sensors": ("Electronic", 0, 1),                    # p.142
    "Expanded Ammo Bins": ("Chassis", 0, 0.5),                   # p.143 (outside the hardpoint, so Chassis slots)
    "Expanded Drone Storage (Micro/Mini)": ("Chassis", 0.5, 0),  # p.143
    "Expanded Drone Storage (Small)": ("Chassis", 1, 0),
    "Expanded Drone Storage (Medium)": ("Chassis", 1, 0),
    "Expanded Drone Storage (Large)": ("Chassis", 2, 0),
    "Pop-Out Concealment (Small)": ("Chassis", 0.5, 0),          # p.144: same slots as the matching hardpoint
    "Pop-Out Concealment (Standard)": ("Chassis", 1, 0),
    "Pop-Out Concealment (Large)": ("Chassis", 2, 0),
    "Pop-Out Concealment (Huge)": ("Chassis", 3, 0),
    "Gun Ports": ("Chassis", 0.5, 0),                            # p.123
    # seating and cargo (p.126-129). CF mods use the vehicle's cargo space (CF_USE below); more CF comes from Cargo Space,
    # which uses Chassis slots (that's what the CF mods' slot costs in the book stand for).
    "Cargo Space (CF Mod)": ("Chassis", 0, 0.5),                 # p.128: 1 slot per 2 CF added (Rating = CF)
    "Removed Manual Controls": ("Chassis", -1, 0),               # p.126: frees one Chassis slot
    # skin and electronic coatings (p.132, p.138)
    "Realistic Features": ("Chassis", 0, 1),                     # p.132: 1 slot per level
    "Chameleon Coating": ("Electronic", 2, 0),                   # p.138
    "Electrochromic Paint": ("Electronic", 1, 0),                # p.138
    "Integrated Cyberarm": ("Chassis", 1, 0),                    # p.130
    # more chassis / skin mods (slots that depend on the vehicle are in HOST_SLOTS)
    "Pilot-by-Wire": ("Chassis", 0, 3),                          # p.126: 3 x Rating
    "Ceramic Plate": ("Chassis", 0, 0),                          # p.133: 0.25 x Armor (HOST_SLOTS)
    "Medevac Modifications": ("Chassis", 1, 0),                  # p.125
    "Easy Assembly/Disassembly": ("Chassis", 0, 0),              # p.123: Body/3 rounded up (HOST_SLOTS)
    "Powered Breakdown": ("Chassis", 0, 0),                      # p.125: Body/2 (HOST_SLOTS)
    "Zapper Security System": ("Chassis", 2, 0),                 # p.130 (Extreme Interior Security, version 2)
    "Ejection Seat": ("Chassis", 1, 0),                          # p.130
    "Extra Entry/Exit Points": ("Chassis", 1, 0),                # p.123
    "Extreme Environmental Mods": ("Chassis", 1, 0),             # p.123
    "Life Safety System (Level 1)": ("Chassis", 1, 0),           # p.131
    "Life Safety System (Level 2)": ("Chassis", 2, 0),
    "Passenger Protection Systems": ("Chassis", 0, 0.5),         # p.131
    # electronics (p.139-141)
    "Anti-Theft System (Rating 3)": ("Electronic", 1, 0),        # p.139 (Rating 2 uses no slots)
    "Anti-Theft System (Rating 4)": ("Electronic", 2, 0),
    "Zapper": ("Electronic", 1, 0),                              # p.139
    "xGuide Override": ("Electronic", 1, 0),                     # p.141
    "Nanomaintenance Repair System": ("Electronic", 0, 1),       # p.141
    # power and fuel (p.135-136)
    "Improved Economy/Capacity": ("Powertrain", 0, 1),
    "Suncell": ("Powertrain", 1, 0),                             # may use Powertrain or Electronic slots: Powertrain here
    "Hydrocarbon Fuel Converter": ("Powertrain", 2, 0),
    "Gecko Tips (Size Class 2)": ("Powertrain", 1, 0),           # size class 1 uses no slots
    "Gecko Tips (Size Class 3)": ("Powertrain", 2, 0),
    "Gecko Tips (Size Class 4)": ("Powertrain", 3, 0),
    # extra hardpoints, Double Clutch p.124
    "Small hardpoint": ("Chassis", 0.5, 0),
    "Standard hardpoint": ("Chassis", 1, 0),
    "Large hardpoint": ("Chassis", 2, 0),
    "Huge hardpoint": ("Chassis", 3, 0),
}

# extra hardpoint mod -> standard hardpoints it adds (Double Clutch p.124: small = half a standard, large = two, huge = three).
# Small drones and minidrones may only add a small hardpoint (one); microdrones can't add any.
EXTRA_HARDPOINTS = {"Small hardpoint": 0.5, "Standard hardpoint": 1, "Large hardpoint": 2, "Huge hardpoint": 3}
NO_EXTRA_HARDPOINTS = ("Microdrones",)
SMALL_HARDPOINT_ONLY = ("Minidrones", "Small Drones")
# No slots: Gas Dispersal System, Oil Slick Sprayer, Road Strip Ejector, Spike Strip, Zapper Strip, Racing Tires (accessories,
# Double Clutch p.120-122), GridLink (p.135, "—"), Rigger interface and Manual operation (Core p.295).

# mod -> standard hardpoints it takes
VMOD_HARDPOINTS = {
    "Small Weapon Mount": 0.5,           # small hardpoint (Double Clutch p.124, p.142)
    "Standard weapon mount": 1,          # Core p.295 / standard hardpoint
    "Large Weapon Mount": 2,             # large hardpoint
    "Heavy weapon mount": 2,             # Core p.295: counts as two weapon mounts
    "Small Turreted Weapon Mount": 1,    # Double Clutch p.142: a turret needs a hardpoint one size larger
    "Standard Turreted Weapon Mount": 2,
    "Large Turreted Weapon Mount": 3,
    "Drone Rack (Micro/Mini)": 0.5,      # p.143 drone racks table
    "Drone Rack (Small)": 1,
    "Drone Rack (Medium)": 2,
    "Drone Rack (Large)": 3,
    "Mechanical Arm (Small)": 0.5,       # p.144 mechanical arm table
    "Mechanical Arm (Medium)": 1,
    "Mechanical Arm (Large)": 2,
    "Mechanical Arm (Huge)": 3,
    "Ram Plate": 1,                      # p.144: standard hardpoint
    "Winch (Rating 1)": 1,               # p.144: standard hardpoint
    "Winch (Rating 2)": 1,
    "Sidecar": 1,                        # p.127: on a bike with the right hardpoint (standard)
    "Extra-small trailer": 1,
    "Small trailer": 1,                  # Double Clutch p.127: trailers attach with a hitch on a standard hardpoint
    "Medium trailer": 1,
    "Large trailer": 1,
    "Semi-trailers": 2,                  # fifth wheel on a large hardpoint
}

VEHICLES_ONLY = {"Manual operation (weapon mount)",       # Core p.295: manual operation only for vehicles, not drones
                 "Rigger Cocoon (CF Mod)",                # Double Clutch p.129: may not be installed on a drone
                 "Increased Seating (CF Mod)",            # p.127: seating may never be added to a drone
                 "Metahuman Adjustments (pilot seat)", "Metahuman Adjustments (other seat)",
                 "Extra Entry/Exit Points"}               # p.123: passenger vehicles, not drones
# mods that only fit some kinds of vehicle: name -> (GearList areas allowed, how the message describes them)
ALLOWED_AREAS = {"Medevac Modifications": (("Medium Drones", "Large Drones"), "medium and large drones"),          # p.125
                 "Powered Breakdown": (("Microdrones", "Minidrones", "Small Drones", "Medium Drones"), "medium drones and smaller"),
                 "Sidecar": (("Bikes",), "motorcycles")}                                                          # p.127
# p.129: on a drone, a Valkyrie module also needs medevac modifications
NEEDS_ON_DRONE = {"Valkyrie Module (CF Mod)": "Medevac Modifications"}
# p.129: a Valkyrie module only fits a passenger vehicle or a large drone (with medevac modifications)
DRONE_AREAS_ALLOWED = {"Valkyrie Module (CF Mod)": ("Large Drones",)}
# price by the vehicle it's fitted to: (drones and motorcycles, cars and trucks) — tires p.121-122 ("drone and motorcycle
# tire sets / car and truck tire sets"); unattached rows use the car price
HOST_PRICED = {"Off-Road Tires": (800, 1600), "Racing Tires": (500, 1000), "Run-Flat Tires": (400, 800),
               "Smart Tires": (1200, 2400), "Shredders": (600, 1200)}
LOW_PRICE_AREAS = ("Bikes",)                              # plus every drone
# cost = Rating x the vehicle's Body x this (p.132 realistic features)
COST_PER_RATING_BODY = {"Realistic Features": 1000}
# cost = the vehicle's Body x this (p.131 life safety, p.135 hydrocarbon fuel converter)
COST_PER_BODY = {"Life Safety System (Level 1)": 1000, "Life Safety System (Level 2)": 3000, "Hydrocarbon Fuel Converter": 1500}
# cost = the vehicle's Armor (with added Standard Armor) x this (p.133 ceramic plate)
COST_PER_ARMOR = {"Ceramic Plate": 1500}
# slots that depend on the vehicle: name -> (stat, factor, round up); Easy Assembly uses no slots on microdrones (p.123)
HOST_SLOTS = {"Easy Assembly/Disassembly": ("Body", 1 / 3, True), "Powered Breakdown": ("Body", 0.5, False),
              "Ceramic Plate": ("Armor", 0.25, False)}
NO_SLOTS_AREAS = {"Easy Assembly/Disassembly": ("Microdrones",)}

# Rating must equal the vehicle's Body (the cost is Body x ...): propulsion systems (p.137), ram plate (p.144)
BODY_RATED = {"Amphibious, Submarine (propulsion)", "Amphibious, Surface (propulsion)", "Glide Package (propulsion)",
              "Hovercraft (propulsion)", "Rocket Booster (propulsion)", "Rotor (propulsion)", "Tracked (propulsion)",
              "Vector Thrust (LAV) (propulsion)", "Walker (propulsion)", "Wheeled (propulsion)", "Winged (propulsion)", "Ram Plate"}
# Rating limits that depend on the vehicle
RATING_MAX_HALF_BODY = {"Increased Structural Integrity"}      # p.125: up to 1/2 the factory Body (rounded down)
RATING_MAX_2X_BODY = {"Standard Armor"}                         # p.133: up to 2 x Body
# mods that can't be combined: name -> (the others, message). p.137: racing suspension vs improved stability / tuned
# suspension; p.126: pilot-by-wire vs improved handling (they share most of the same modifications)
VMOD_EXCLUSIVE = {"Racing Suspension": (("Improved Stability", "Tuned Suspension"),
                                        "Racing suspension can't go with improved stability or tuned suspension"),
                  "Pilot-by-Wire": (("Improved Handling",), "Pilot-by-wire can't go with improved handling")}
# p.126: pilot-by-wire needs the vehicle's Pilot (with Improved Pilot) to be at least 2 x its Rating
PILOT_MIN_2X = {"Pilot-by-Wire"}
# mods that change the vehicle's stats (applied in rules.vehicle_stats / the Vehicles tab):
#   Increased Structural Integrity: Body +R (p.125); Improved Handling: Handling -R on and off road, min 1 (p.125);
#   Pilot-by-Wire: Handling -R like improved handling (p.126);
#   Multi-Terrain Suspension (Static): moves R points of off-road Handling to on-road, off-road no lower than the original
#   on-road (p.126); Standard Armor: Armor +R, Acceleration -1 per 2 points, Top Speed -10 per point (p.133);
#   Milspec Plate: Speed Interval -5 x R (p.133); Improved Acceleration: +30% of base Acceleration per rank, rounded up
#   (p.134); Top Speed Increase: +20% of base Top Speed per rank (p.138); Improved Pilot / Enhanced Sensors: Pilot /
#   Sensor +R, max 9 (p.141-142)
STAT_MAX_9 = {"Improved Pilot": "Pilot", "Enhanced Sensors": "Sensor"}

# Cargo space (Double Clutch p.126-128): a passenger vehicle has CF = 1.5 x Seating (1.25 x for motorcycles; the higher
# value when two are listed), trucks +4; drones have no seating, so no CF of their own. Cargo Space adds Rating CF.
CF_SEAT_FACTOR = 1.5
CF_SEAT_FACTOR_AREAS = {"Bikes": 1.25}
CF_EXTRA_AREAS = {"Trucks & Vans": 4}
CF_ADD = {"Cargo Space (CF Mod)": 1}                     # CF added per Rating
CF_USE = {"Increased Seating (CF Mod)": (0, 1),          # (CF, CF per Rating): 1 CF per seat (p.128)
          "Smuggling Compartment (CF Mod)": (0, 1),      # Rating = CF (p.129)
          "Rigger Cocoon (CF Mod)": (1, 0),              # p.129
          "Valkyrie Module (CF Mod)": (2, 0),            # p.129
          "Portable Facility (CF Mod)": (50, 0)}         # p.129
