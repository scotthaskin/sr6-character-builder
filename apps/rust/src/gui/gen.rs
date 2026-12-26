//! Character generation (user's request, Dec 2026): a random character that's legal and fits its archetype, made the way a
//! player would: pick the identity, priorities, attributes, skills, qualities, contacts, magic and gear, then check everything
//! with the rules engine (rules::compute) and repair what doesn't pass. No rules of its own: whatever the engine flags is fixed
//! or reported. The archetype templates are gen_archetypes.json (our own builds; the books' sample characters supply only the
//! concept and the metatype). Options and things that must be included: `default_opts()`.
//!
//! Gear is made usable: every program, agent, skillsoft, weapon accessory, vehicle mod, commlink hack and Capacity item goes
//! onto a host it can run on (the engine's own host rules: rules::is_host_for), within the host's program slots / Capacity;
//! when there's no such host one is bought (an agent on a commlink also gets the Agent Box it needs); what still can't be used
//! is left out, or, when it must be included, reported.
use crate::rules::{self, data, n};
use crate::value::*;
use crate::{d, l};

static ARCH_JSON: &str = include_str!("gen_archetypes.json");
/// the archetype templates (gen_archetypes.json), in the order of generate::ARCHETYPES
pub fn archetypes() -> &'static V {
    static A: std::sync::OnceLock<V> = std::sync::OnceLock::new();
    A.get_or_init(|| V::parse(ARCH_JSON).expect("gen_archetypes.json"))
}

/// a small seeded random generator (splitmix64), so a seed gives the same character again
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng { Rng(seed ^ 0x5DEE_CE66_D1CE_4E5B) }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    pub fn chance(&mut self, pct: u64) -> bool { self.next() % 100 < pct }
    pub fn shuffle<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); } }
}

/// the choices on the Generate Character page (saved in the app settings, so they stay from one run to the next)
pub fn default_opts() -> V {
    d! {"arch" => -1, "keep" => d!{"name" => false, "concept" => false, "metatype" => false, "magic" => false},
        "focus" => "Specialist", "attr_min" => 1, "focus_attr" => "None", "focus_skill" => "None", "edge_fit" => true, "edge_min" => 1, "edge_max" => 7, "karma" => "Skills", "nuyen" => "Lifestyle months", "gear_kind" => "Fits the archetype", "life" => "Fits the archetype", "months" => 6, "convert" => true,
        "aug" => "Normal", "ess_floor" => 0, "grade_min" => "Used", "grade_max" => "Deltaware", "weapons" => "Normal",
        "sin" => true, "commlink" => true, "medkit" => true, "no_illegal" => false, "no_license" => false,
        "quals" => "Few", "negative" => true, "contacts" => 3, "spread" => "Even",
        "books_off" => V::list(), "ware_off" => V::list(), "seed" => "", "batch" => 5, "batch_pdf" => false, "force" => V::list()}
}
pub const FOCUS: [&str; 3] = ["Specialist", "Balanced", "Generalist"];
pub const KARMA_USE: [&str; 5] = ["Skills", "Attributes", "Skills and attributes", "Positive quality, then skills", "Positive quality, skills and attributes"];
pub const NUYEN_USE: [&str; 3] = ["Lifestyle months", "More gear", "Better lifestyle"];
/// what kind of gear spare nuyen buys with "More gear" (user's request, Dec 2026)
pub const GEAR_KINDS: [&str; 8] = ["Fits the archetype", "Augmentation", "Weapons", "Armor", "Matrix and electronics", "Vehicles and drones", "Magical", "Tools and survival"];
/// the catalog areas of each kind (Augmentation: the ware pools instead)
fn kind_areas(kind: &str) -> &'static [&'static str] {
    match kind {
        "Weapons" => &["Blades", "Clubs", "Exotic Melee Weapons", "Unarmed Weapons", "Hold-out Pistols", "Light Pistols", "Heavy Pistols", "Machine Pistols",
                       "Submachine Guns", "Rifles", "Shotguns", "Sniper Rifles", "Machine Guns", "Tasers", "Bows & Crossbows", "Throwing Weapons", "Special Weapons"],
        "Armor" => &["Armor", "Armor Accessories", "Shields"],
        "Matrix and electronics" => &["Commlinks", "Cyberdecks", "Electronics", "Software"],
        "Vehicles and drones" => &["Bikes", "Cars", "Trucks & Vans", "Boats & Submarines", "Rotorcraft & VTOL", "Fixed-wing Aircraft", "Microdrones", "Minidrones",
                                   "Small Drones", "Medium Drones", "Large Drones"],
        "Magical" => &["Magical"],
        "Tools and survival" => &["Tools", "Misc"],
        _ => &[],
    }
}
pub const LIFE_LEVELS: [&str; 7] = ["Fits the archetype", "Street", "Squatter", "Low", "Middle", "High", "Luxury"];
/// the kinds of ware the Generate page can leave out (gear categories; rules::AUG_CATS)
pub const WARE_KINDS: [(&str, &str); 6] = [("Cyberware", "Cyberware"), ("Bioware", "Bioware"), ("Geneware", "Geneware"), ("Cyberlimb", "Cyberlimbs"),
    ("Implant Weapon", "Implant weapons"), ("Nanotech", "Nanotech")];
/// extra ware by the archetype's kind of work, then for anyone (each only if it fits with what's installed: the engine's
/// incompatibility checks; rated items take the highest Rating that's allowed and paid for). Shuffled for every character, so
/// characters differ (user's request, Dec 2026: cybereyes came almost every time, geneware rarely)
const AUG_COMBAT: [&str; 34] = ["Wired reflexes 2", "Wired reflexes 1", "Wired reflexes 3", "Reaction enhancers", "Synaptic booster", "Muscle replacement",
    "Muscle augmentation", "Dermal plating", "Orthoskin", "Smartlink (eye)", "Bone lacing (plastic)", "Bone lacing (aluminum)", "Bone lacing (titanium)",
    "Bone density augmentation", "Platelet factories", "Synthacardium", "Damage compensator", "Enhanced articulation", "Spurs", "Hand razors",
    "Retractable claws", "Biospike, blade", "Adrenaline pump", "Pain editor", "Suprathyroid gland", "Cerebellum booster", "Catlike reflexes",
    "Myostatin Inhibitor", "Reakt", "Daredrenaline II", "Fear Response Dampener (basic)", "Optimized Trauma Response", "Granite", "Awareness, tactical"];
const AUG_STEALTH: [&str; 22] = ["Muscle toner", "Enhanced articulation", "Synaptic booster", "Gecko tips", "Balance augmenter", "Cat's eyes", "Orthoskin",
    "Ultrasound sensor", "Chameleon skin, basic", "Camouflage", "Setae (hands or feet)", "Catlike reflexes", "Print Removal", "DNA masking: Masque",
    "Skin pocket", "Smuggling compartment", "Fingertip compartment", "Enhanced Senses", "Animal olfaction", "Olfactory booster", "NeoElastian",
    "Hearing enhancement"];
const AUG_SOCIAL: [&str; 15] = ["Tailored pheromones", "Cerebral booster", "Mnemonic enhancer", "Voice modulator", "Metahuman glamor",
    "Alpha Factor", "Cerebral Booster Enhancer", "Cosmetic Alteration", "Synch", "Knowledge infusion", "Translation ear", "Electrochromic hair",
    "Fear Response Dampener (basic)", "Cosmetic implants", "Clean metabolism"];
const AUG_TECH: [&str; 14] = ["Cerebral booster", "Attention coprocessor", "Math SPU", "Mnemonic enhancer", "Datajack",
    "Cerebral Booster Enhancer", "Increased Myelination", "Simrig implant", "Matrix visualizer", "Touchlink", "Internal router",
    "Sinister/dexter coprocessor", "Knowledge infusion", "Neocortical Neural Amplifier (pre-built)"];
/// "Cybereyes" / "Cyberears": one entry each, bought as a package with mods in them (`eye_package()` / `ear_package()`)
const AUG_ANY: [&str; 30] = ["Cybereyes", "Datajack", "Synaptic booster", "Orthoskin", "Muscle toner",
    "Bone density augmentation", "Platelet factories", "Toxin extractor", "Tracheal filter", "Nephritic screen", "Sleep regulator", "Orientation system",
    "Cyberears", "Cat's eyes", "Hearing enhancement", "Clean metabolism", "Cancer Prevention", "Pathogen Resistance (general)",
    "Toxin Resistance (general)", "Amplified immune system", "Symbiotes", "Tough gut", "Adapsin Therapy", "Allergen Tolerance", "Expanded Visual Range",
    "Pentachromacy", "Nano Health Suites (pre-built)", "Implant Medic (pre-built)", "Toughskin (pre-built)", "Biomonitor (cyberware)"];
/// ware grades, cheapest first (Core p.283), and how often each is picked (user's request, Dec 2026: a spread from used to
/// deltaware where they're legal)
pub const GRADES: [&str; 5] = ["Used", "Standard", "Alphaware", "Betaware", "Deltaware"];
const GRADE_WEIGHT: [u64; 5] = [15, 35, 25, 15, 10];
/// leftover money: useful gear for anyone, after the archetype's extras
const SPARE_GEAR: [(&str, i64); 10] = [("Medkit", 6), ("Biomonitor", 0), ("Trauma patch", 0), ("Antidote patch", 0), ("Respirator", 6), ("Lined coat", 0),
    ("White noise generator", 6), ("Jammer, area", 4), ("Grapple gun", 0), ("Survival kit", 0)];
/// nuyen left at the end, at most (when there's gear to spend it on)
const LEFT_TARGET: f64 = 1000.0;
pub const AUG_LEVELS: [&str; 5] = ["None", "Light", "Normal", "Heavy", "Maximize"];
pub const WEAPON_LEVELS: [&str; 3] = ["Light", "Normal", "Heavy"];
pub const QUAL_LEVELS: [&str; 4] = ["None", "Few", "Several", "Many"];
pub const SPREADS: [&str; 3] = ["Few strong", "Even", "Many weak"];
/// what can be forced into the character (the "Must include" table)
pub const FORCE_KINDS: [&str; 8] = ["Gear", "Quality", "Skill", "Spell", "Adept power", "Complex form", "Martial art", "Contact"];

/// the result of one generation
pub struct GenOut { pub ch: V, pub notes: Vec<String>, pub problems: Vec<String> }

/// a text field, "" when it's missing (V::py() would give "None")
fn txt(v: &V) -> String { if v.is_str() { v.s().to_string() } else if v.blank() { String::new() } else { v.py() } }
fn strs(v: &V) -> Vec<String> { v.l().iter().map(|x| x.py()).collect() }
fn qty1(x: &V) -> i64 { if x["qty"].blank() { 1 } else { n(&x["qty"]).int() } }
fn gear_data(name: &str) -> &'static V { &data().gear[name] }
fn avail_of(name: &str, rating: i64) -> i64 { let g = gear_data(name); n(&g["avail"]).int() + n(&g["avail_r"]).int() * rating }
fn cost_of(name: &str, rating: i64) -> f64 { let g = gear_data(name); n(&g["cost"]).num() + n(&g["cost_r"]).num() * rating as f64 }
fn row(name: &str, rating: i64, qty: i64) -> V {
    d! {"name" => name, "rating" => if rating > 0 { V::Int(rating) } else { V::from("") }, "qty" => if qty > 1 { V::Int(qty) } else { V::from("") },
        "grade" => "", "capacity" => false, "contents" => "", "in_play" => false}
}
/// ware whose use is an attribute bonus or Initiative dice (Wired reflexes, Reaction enhancers, Muscle replacement ...)
fn gives_boost(g: &V) -> bool { rules::AUG_CATS.contains(&g["cat"].s()) && (g["battr"].truthy() || n(&g["ib"]).num() > 0.0 || n(&g["ir"]).num() > 0.0) }
/// what such ware gives: every augmented attribute and the Initiative dice
fn aug_sig(r: &V) -> Vec<i64> {
    let mut v: Vec<i64> = data().attrs.iter().map(|a| n(&r["attrs"][a.as_str()]["augmented"]).int()).collect();
    v.push(rules::init_dice(r));
    v
}
fn status_ok(st: &V) -> bool { let t = st.s(); t.is_empty() || t == "OK" || t == "—" || t.starts_with("OK") }
/// the names of the creation checks that fail
fn bad_names(r: &V) -> Vec<String> { r["checks"].l().iter().filter(|c| c[1].s() != "OK").map(|c| c[0].py()).collect() }
fn bad_checks(r: &V) -> Vec<String> { r["checks"].l().iter().filter(|c| c[1].s() != "OK").map(|c| format!("{}: {}", c[0].py(), c[1].py())).collect() }

/// what the options allow of an item (books, legality, Availability at creation)
struct Allow { books_off: Vec<String>, no_illegal: bool, no_license: bool }
impl Allow {
    fn ok(&self, name: &str, rating: i64) -> bool {
        let g = gear_data(name);
        if !g.is_dict() { return false; }
        if self.books_off.contains(&g["src"].py()) { return false; }
        let legal = g["legal"].s();
        if self.no_illegal && legal == "I" { return false; }
        if self.no_license && legal == "L" { return false; }
        avail_of(name, rating) <= 6
    }
}

/// the hosts a forced item may be asked to go on ("On" in the Must include table), by its accessory kind
pub fn host_choices(name: &str) -> Vec<String> {
    let mut out = vec!["Any".to_string()];
    match rules::acc_kind(name).as_deref() {
        Some(rules::AGENT) => out.extend(["Commlink", "Cyberdeck"].map(String::from)),
        Some(rules::PROGRAM) => out.extend(["Cyberdeck", "RCC", "Vehicle or drone"].map(String::from)),
        Some(rules::SKILLSOFT) => out.push("Skilljack".into()),
        Some(rules::COMM_MOD) => out.push("Commlink".into()),
        Some("Weapon Accessory") => out.extend(["Pistol", "Rifle", "Submachine gun", "Shotgun", "Melee weapon"].map(String::from)),
        Some("Vehicle Mod") => out.extend(["Vehicle", "Drone"].map(String::from)),
        Some(rules::CAPACITY) | Some(rules::SENSOR_CAP) | Some(rules::ARMOR_CAP) => {
            let mut hs: Vec<String> = data().data["gear"].l().iter().filter(|g| rules::is_host_for(&row(name, 0, 1), &row(g["name"].s(), 0, 1))
                && rules::cap_fits(name, g["name"].s())).map(|g| g["name"].py()).collect();
            hs.sort(); hs.dedup(); out.extend(hs);
        }
        _ => {}
    }
    out
}
/// a host row matches the "On" choice (a kind word or an item name)
fn host_matches(want: &str, host: &V) -> bool {
    if want.is_empty() || want == "Any" { return true; }
    let nm = host["name"].s();
    let g = gear_data(nm);
    let (cat, area) = (g["cat"].s(), g["area"].s());
    match want {
        "Commlink" => cat == "Commlink",
        "Cyberdeck" => cat == "Cyberdeck",
        "RCC" => nm.starts_with("RCC: "),
        "Vehicle or drone" => cat == "Vehicle" || cat == "Drone",
        "Vehicle" => cat == "Vehicle",
        "Drone" => cat == "Drone",
        "Skilljack" => nm == "Skilljack",
        "Pistol" => area.contains("Pistol"),
        "Rifle" => area.contains("Rifle"),
        "Submachine gun" => area.contains("Submachine"),
        "Shotgun" => area.contains("Shotgun"),
        "Melee weapon" => cat == "Melee",
        _ => nm == want,
    }
}

/// the generation state: the character being made and the rows' roles
struct Gen<'a> {
    ch: V,
    o: &'a V,
    a: &'a V,
    rng: Rng,
    allow: Allow,
    notes: Vec<String>,
    problems: Vec<String>,
    /// an aspected magician's one magician skill
    aspect: String,
    /// letters to raise Resources by (the gear didn't fit)
    res_up: usize,
}

/// make a character: up to six tries with different random choices; the first legal one, else the one with fewest problems
pub fn generate(base: &V, o: &V, seed: u64) -> GenOut {
    let mut best: Option<GenOut> = None;
    for t in 0..6u64 {
        let out = attempt(base, o, seed.wrapping_add(t.wrapping_mul(1_000_003)));
        if out.problems.is_empty() { return out; }
        if best.as_ref().map(|b| out.problems.len() < b.problems.len()).unwrap_or(true) { best = Some(out); }
    }
    best.unwrap()
}

fn attempt(base: &V, o: &V, seed: u64) -> GenOut {
    let mut rng = Rng::new(seed);
    let arches = archetypes();
    let keep = &o["keep"];
    let base_mt = base["magic_type"].py();
    // the archetype: chosen, or random (one of the kept Magic type's when it's kept)
    let ai = {
        let k = o["arch"].int();
        if k >= 0 && (k as usize) < arches.len() { k as usize } else {
            let pool: Vec<usize> = (0..arches.len()).filter(|&i| !(keep["magic"].truthy() && !base_mt.is_empty()) || arches[i]["magic"].s() == base_mt).collect();
            let pool = if pool.is_empty() { (0..arches.len()).collect() } else { pool };
            pool[rng.below(pool.len())]
        }
    };
    let a = &arches[ai];
    let allow = Allow { books_off: strs(&o["books_off"]), no_illegal: o["no_illegal"].truthy(), no_license: o["no_license"].truthy() };
    // when the gear costs more than the Resources priority gives, start again with a better letter for Resources (up to two)
    let rng_state = rng.0;
    let mut g = Gen { ch: rules::new_character(), o, a, rng, allow, notes: vec![], problems: vec![], aspect: String::new(), res_up: 0 };
    for up in 0..3 {
        g = Gen { ch: rules::new_character(), o, a, rng: Rng(rng_state), allow: Allow { books_off: g.allow.books_off.clone(), no_illegal: g.allow.no_illegal, no_license: g.allow.no_license },
                  notes: vec![], problems: vec![], aspect: String::new(), res_up: up };
        g.identity(base);
        g.priorities();
        g.attributes();
        g.attr_min_karma();
        g.skills();
        g.focus_karma();
        g.knowledge();
        g.qualities();
        g.contacts();
        g.magic();
        g.martial();
        g.gear();
        let r = g.compute();
        if n(&r["nuyen"]["remaining"]).num() >= 0.0 || g.ch["priorities"]["resources"].s() == "A" || up == 2 { break; }
    }
    g.spend();
    g.attr_min_check();
    let r = rules::compute(&g.ch);
    for c in bad_checks(&r) { if !g.problems.contains(&c) { g.problems.push(c); } }
    // the generator's own marks off the rows
    for it in g.ch["gear"].lm() { for k in ["_forced", "_opt", "_host", "_on", "_fill"] { it.remove_key(k); } }
    for key in ["positive", "negative", "martial_arts"] { for it in g.ch[key].lm() { it.remove_key("_forced"); } }
    GenOut { ch: g.ch, notes: g.notes, problems: g.problems }
}

impl<'a> Gen<'a> {
    fn compute(&self) -> V { rules::compute(&self.ch) }
    fn magic_type(&self) -> String { self.ch["magic_type"].py() }
    /// a kind of ware the options allow (anything else: true)
    /// the ware grades allowed (the page's "Ware grades" at least / at most)
    fn grade_range(&self) -> Vec<&'static str> {
        let i = |k: &str| GRADES.iter().position(|g| *g == self.o[k].s());
        let lo = i("grade_min").unwrap_or(0);
        let hi = i("grade_max").unwrap_or(GRADES.len() - 1).max(lo);
        GRADES[lo..=hi].to_vec()
    }
    /// a random grade within the range, by GRADE_WEIGHT
    fn pick_grade(&mut self) -> &'static str {
        let r = self.grade_range();
        let w: Vec<u64> = r.iter().map(|g| GRADE_WEIGHT[GRADES.iter().position(|x| x == g).unwrap()]).collect();
        let mut x = self.rng.below(w.iter().sum::<u64>() as usize) as u64;
        for (g, k) in r.iter().zip(w) { if x < k { return g; } x -= k; }
        r[0]
    }
    /// grades to try for a new piece of ware: a random one, then Standard (or the cheapest allowed)
    fn grades_to_try(&mut self) -> Vec<&'static str> {
        let g = self.pick_grade();
        let r = self.grade_range();
        let fb = if r.contains(&"Standard") { "Standard" } else { r[0] };
        if g == fb { vec![g] } else { vec![g, fb] }
    }
    /// a ware host and the ware fitted in it take a grade together (Capacity ware must match its host's grade)
    fn set_grade(&mut self, i: usize, g: &str) {
        let host = self.ch["gear"][i]["name"].py();
        let gv = if g == "Standard" { "" } else { g };
        for k in 0..self.ch["gear"].len() {
            let x = &self.ch["gear"][k];
            let fitted = k != i && rules::is_accessory(x) && txt(&x["contents"]) == host && rules::WARE_CATS.contains(&gear_data(x["name"].s())["cat"].s());
            if k == i || fitted { self.ch["gear"][k].set("grade", gv); }
        }
    }
    fn ware_ok(&self, nm: &str) -> bool { let c = gear_data(nm)["cat"].py(); !rules::AUG_CATS.contains(&c.as_str()) || !self.o["ware_off"].l().iter().any(|x| x.s() == c) }
    fn forced(&self, kind: &str) -> Vec<V> { self.o["force"].l().iter().filter(|f| f["kind"].s() == kind && f["name"].truthy()).cloned().collect() }

    // ------------------------------------------------------------------ identity
    fn identity(&mut self, base: &V) {
        let keep = &self.o["keep"];
        // the open character's table settings: generated under them
        for k in ["player", "prime", "prime_karma", "missions", "missions_skip", "shield_max", "gm_rules", "gm_all", "gm_all_book", "gm_all_house", "soak_armor"] {
            if base.has(k) { self.ch.set(k, base[k].clone()); }
        }
        let method = base["method"].py();
        let method = if method == "Sum-to-Ten" { method } else {
            if !method.is_empty() && method != "Priority" { self.notes.push(format!("{method} isn't generated yet: the character uses Priority.")); }
            "Priority".into()
        };
        self.ch.set("method", method);
        let mt = if keep["magic"].truthy() && base["magic_type"].truthy() { base["magic_type"].py() } else { self.a["magic"].py() };
        self.ch.set("magic_type", mt.as_str());
        let meta = if keep["metatype"].truthy() && base["metatype"].truthy() { base["metatype"].py() } else if let Some(m) = self.focus_meta() { m } else {
            let m = strs(&self.a["meta"]);
            // the first (the archetype's own) about half the time, the others share the rest
            if m.len() == 1 || self.rng.chance(50) { m[0].clone() } else { m[1 + self.rng.below(m.len() - 1)].clone() }
        };
        self.ch.set("metatype", meta.as_str());
        let name = if keep["name"].truthy() && base["name"].truthy() { base["name"].py() } else {
            let rng = &mut self.rng;
            super::names::random_name_with(&mut |k| rng.below(k), &[])
        };
        self.ch.set("name", name.as_str());
        let concept = if keep["concept"].truthy() && base["concept"].truthy() { base["concept"].py() } else { self.a["name"].py() };
        self.ch.set("concept", concept.as_str());
    }

    /// the attribute to maximize (the page's "Focus attribute"; user's request, Dec 2026), if any
    fn focus_attr(&self) -> Option<String> { let f = self.o["focus_attr"].py(); data().attrs.contains(&f).then_some(f) }
    /// the skill to maximize ("Focus skill"), if any
    fn focus_skill(&self) -> Option<String> { let f = self.o["focus_skill"].py(); data().skill[f.as_str()].is_dict().then_some(f) }
    /// Edge between at least / at most (the page's Edge row with "Fits the archetype" unticked; user's request, Dec 2026)
    fn edge_range(&self) -> Option<(i64, i64)> {
        if self.o["edge_fit"].is_none() || self.o["edge_fit"].truthy() { return None; }
        let lo = n(&self.o["edge_min"]).int().clamp(1, 7);
        Some((lo, n(&self.o["edge_max"]).int().clamp(lo, 7)))
    }
    /// the Edge the archetype usually has
    fn edge_usual(&self) -> i64 { n(&self.a["edge"]).int().max(2) }
    /// the Edge aimed at: the archetype's, kept within the range, up to the metatype's maximum
    fn edge_want(&self, emax: i64) -> i64 { match self.edge_range() { Some((lo, hi)) => self.edge_usual().clamp(lo, hi).min(emax), None => self.edge_usual() } }
    /// a metatype's maximum for an attribute (Magic / Resonance: its magic_max)
    fn meta_max(m: &V, a: &str) -> i64 { if a == "Magic/Resonance" { n(&m.get_or("magic_max", V::Int(6))).int() } else { n(&m[a]).int() } }
    /// with a focus attribute and the metatype not kept: the metatype with the highest maximum for it (the archetype's own
    /// metatypes first, then the cheapest in Karma; a SURGE-free choice, Core p.64, Companion p.91)
    fn focus_meta(&mut self) -> Option<String> {
        // a focus attribute, else maximum Edge: the metatype with the highest maximum for it
        let f = self.focus_attr().or_else(|| self.edge_range().filter(|(lo, _)| *lo > 6).map(|_| "Edge".to_string()))?;
        let mts = data().data["metatypes"].l();
        let best = mts.iter().map(|m| Self::meta_max(m, &f)).max()?;
        let own = strs(&self.a["meta"]);
        let mut c: Vec<&V> = mts.iter().filter(|m| Self::meta_max(m, &f) == best).collect();
        c.sort_by_key(|m| (own.iter().position(|x| x == m["name"].s()).unwrap_or(99), n(&m["karma"]).int()));
        let m = c.first()?["name"].py();
        self.notes.push(format!("Metatype {m}: the highest {f} maximum ({best})"));
        Some(m)
    }

    // ------------------------------------------------------------------ priorities
    /// the letters: Magic / Resonance from the archetype (E for a Mundane), Resources the lowest that pays for the gear,
    /// the rest in the archetype's order; a human never gets more than D for the metatype (the points would be lost)
    fn priorities(&mut self) {
        let mt = self.magic_type();
        let tp = &self.a["prio"];
        let mut left: Vec<char> = vec!['A', 'B', 'C', 'D', 'E'];
        let mut p: Vec<(String, char)> = vec![];
        let magic = if mt == "Mundane" { 'E' } else {
            let t = tp["magic"].s().chars().next().unwrap_or('A');
            if t == 'E' { 'B' } else { t }
        };
        left.retain(|c| *c != magic);
        p.push(("magic".into(), magic));
        // the gear the archetype needs, priced roughly, and a month of its lifestyle
        let need = self.kit_estimate() + 2000.0;
        let pr = &data().data["priority"];
        let res_of = |c: char| pr.l().iter().find(|x| x["letter"].s() == c.to_string()).map(|x| n(&x["resources"]).num()).unwrap_or(0.0);
        let mut res = *left.last().unwrap();
        for c in left.iter().rev() { if res_of(*c) >= need { res = *c; break; } res = *c; }
        // raised after a try whose gear didn't fit
        for _ in 0..self.res_up { if let Some(b) = left.iter().rev().find(|c| **c < res) { res = *b; } }
        // with "More gear" spending, one letter more when there's one to spare
        left.retain(|c| *c != res);
        p.push(("resources".into(), res));
        let mut rest: Vec<String> = ["attributes", "skills", "metatype"].iter().map(|x| x.to_string()).collect();
        rest.sort_by_key(|k| tp[k.as_str()].s().to_string());
        for (k, c) in rest.iter().zip(left.iter()) { p.push((k.clone(), *c)); }
        let get = |p: &Vec<(String, char)>, k: &str| p.iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        // a human's metatype letter: at most D (only Edge takes adjustment points), swapped with the worse of attributes / skills
        let md_ = &data().metatype[self.ch["metatype"].s()];
        let edge_up = self.edge_range().is_some() && md_.is_dict() && self.edge_want(n(&md_["Edge"]).int()) > self.edge_usual();
        if self.ch["metatype"].s() == "Human" && get(&p, "metatype") < 'D' && !edge_up {
            let worst = ["attributes", "skills", "resources"].iter().copied().max_by_key(|k| get(&p, k)).unwrap_or("attributes");
            if get(&p, worst) > get(&p, "metatype") {
                let (m, w) = (get(&p, "metatype"), get(&p, worst));
                for x in p.iter_mut() { if x.0 == "metatype" { x.1 = w; } else if x.0 == worst { x.1 = m; } }
            }
        }
        // Edge raised above the archetype's: the metatype gets the letter of attributes / skills that gives it the most
        // adjustment points (they raise Edge; a human: C at best, Core p.63)
        if edge_up {
            let md = &data().metatype[self.ch["metatype"].s()];
            let adj_at = |c: char| n(&md[c.to_string().as_str()]).int();
            let cur = adj_at(get(&p, "metatype"));
            // what the points are needed for: Edge from 1 to the Edge wanted, Magic / Resonance up to 6
            let mag = if mt == "Mundane" { 0 } else { (6 - n(&pr.l().iter().find(|x| x["letter"].s() == get(&p, "magic").to_string()).map(|x| x[mt.as_str()].clone()).unwrap_or(V::None)).int()).max(0) };
            let need = self.edge_want(n(&md["Edge"]).int()) - 1 + mag;
            // only attributes / skills give way (never Magic or Resources), and for a metatype whose only other use for the points
            // is Magic (a human) only a letter that leaves none unspent; otherwise Edge goes as far as the points and Karma allow
            let cands: Vec<&str> = ["attributes", "skills"].iter().copied().filter(|k| adj_at(get(&p, k)) > cur).collect();
            let human_like = ["Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma"].iter().all(|a| n(&md[*a]).int() <= 6);
            let pick = if human_like && cur > need {
                // more points than Edge and Magic can take: a worse letter that leaves none unspent (the other category gains)
                ["attributes", "skills", "resources"].iter().copied().filter(|k| { let x = adj_at(get(&p, k)); x <= need && get(&p, k) > get(&p, "metatype") && (x > 0 || md[get(&p, k).to_string().as_str()].is_num()) })
                    .max_by_key(|k| adj_at(get(&p, k)))
            } else if human_like { cands.iter().copied().filter(|k| adj_at(get(&p, k)) <= need).max_by_key(|k| adj_at(get(&p, k))) }
            else { cands.iter().copied().max_by_key(|k| adj_at(get(&p, k))) };          // others put the rest on attributes above 6
            if let Some(k) = pick {
                let (m, w) = (get(&p, "metatype"), get(&p, k));
                for x in p.iter_mut() { if x.0 == "metatype" { x.1 = w; } else if x.0 == k { x.1 = m; } }
            }
        }
        // a metatype not offered at its letter (a metavariant chosen for a focus attribute): swap with the worse of attributes /
        // skills whose letter offers it
        let md = &data().metatype[self.ch["metatype"].s()];
        if md.is_dict() && md[get(&p, "metatype").to_string().as_str()].is_none() {
            let ok = ["attributes", "skills"].iter().copied().filter(|k| md[get(&p, k).to_string().as_str()].is_num()).max_by_key(|k| get(&p, k));
            if let Some(k) = ok {
                let (m, w) = (get(&p, "metatype"), get(&p, k));
                for x in p.iter_mut() { if x.0 == "metatype" { x.1 = w; } else if x.0 == k { x.1 = m; } }
            }
        }
        let mut pd = V::dict();
        for (k, c) in p { pd.set(&k, c.to_string()); }
        self.ch.set("priorities", pd);
    }
    /// the rough price of the archetype's gear and the forced gear
    fn kit_estimate(&self) -> f64 {
        let mut t = 0.0;
        for e in self.a["gear"].l() {
            let nm = if e["n"].is_list() { e["n"][0].py() } else { e["n"].py() };
            if !gear_data(&nm).is_dict() { continue; }
            let q = if e["fill"].truthy() { 2 } else if e["q"].is_num() { e["q"].int() } else { 1 };
            t += cost_of(&nm, n(&e["r"]).int()) * q as f64;
        }
        for f in self.forced("Gear") { if gear_data(f["name"].s()).is_dict() { t += cost_of(f["name"].s(), n(&f["rating"]).int()) * qty1(&f) as f64; } }
        if self.o["sin"].truthy() { t += 2500.0 * 2.0; }
        match self.o["aug"].s() {
            "None" => t *= 0.8,
            "Heavy" => { t *= 1.3; if self.magic_type() == "Mundane" { t += 300_000.0; } }          // money for the ware augment() adds
            // as much ware as possible: the best Resources letter left (not for the Awakened: ware would cost their Magic and power
            // points, so most of the money would be left over)
            "Maximize" => { if self.magic_type() == "Mundane" { t += 1e9; } else { t *= 1.3; } }
            _ => {}
        }
        t
    }

    // ------------------------------------------------------------------ attributes
    fn attributes(&mut self) {
        let r = self.compute();
        let at = r["attrs"].clone();
        let mut tgt = self.a["attrs"].clone();
        let focus = self.focus_attr();
        if let Some(f) = &focus { if at.has(f) { tgt.set(f, n(&at[f.as_str()]["meta_max"]).int()); } }
        let mut order: Vec<String> = tgt.keys().into_iter().chain(data().attrs.iter().filter(|x| !tgt.has(x)).cloned()).collect();
        // the focus attribute first: it's the one allowed at its maximum
        if let Some(f) = &focus { if let Some(i) = order.iter().position(|x| x == f) { let x = order.remove(i); order.insert(0, x); } }
        let ma = "Magic/Resonance";
        let mt = self.magic_type();
        let awakened = mt != "Mundane";
        let base = |a: &str| n(&at[a]["base"]).int();
        let mmax = |a: &str| n(&at[a]["meta_max"]).int();
        let rating = |ch: &V, a: &str| base(a) + n(&ch["attributes"][a]["adj"]).int() + n(&ch["attributes"][a]["pts"]).int();
        // adjustment points: Magic / Resonance up to 6 first for the Awakened and technomancers, then Edge to the archetype's
        // level, then attributes whose metatype maximum is above 6, then Edge
        let mut adj = n(&r["adj_avail"]).int();
        let range = self.edge_range();
        let want_edge = self.edge_want(mmax("Edge"));
        let edge_hi = range.map(|r| r.1).unwrap_or(99);
        let edge_first = range.is_some() && want_edge > self.edge_usual();
        let elig: Vec<String> = order.iter().filter(|a| mmax(a) > 6).cloned().collect();
        let fcap = |a: &str| if focus.as_deref() == Some(a) { mmax(a) } else { mmax(a) - 1 };
        while adj > 0 {
            // maximum Edge: Edge before Magic / Resonance
            if edge_first && rating(&self.ch, "Edge") < want_edge { self.inc("attributes", "Edge", "adj"); adj -= 1; continue; }
            if awakened && at.has(ma) && rating(&self.ch, ma) < 6.min(mmax(ma)) { self.inc("attributes", ma, "adj"); adj -= 1; continue; }
            if rating(&self.ch, "Edge") < want_edge.min(mmax("Edge")) { self.inc("attributes", "Edge", "adj"); adj -= 1; continue; }
            let c: Vec<&String> = elig.iter().filter(|a| rating(&self.ch, a) < n(&tgt[a.as_str()]).int().min(fcap(a))).collect();
            let c = if c.is_empty() { elig.iter().filter(|a| rating(&self.ch, a) < mmax(a) - 1).collect() } else { c };
            if let Some(x) = c.first() { let x = x.to_string(); self.inc("attributes", &x, "adj"); adj -= 1; continue; }
            if rating(&self.ch, "Edge") < (mmax("Edge") - 1).min(edge_hi) { self.inc("attributes", "Edge", "adj"); adj -= 1; continue; }
            if awakened && at.has(ma) && rating(&self.ch, ma) < 6 { self.inc("attributes", ma, "adj"); adj -= 1; continue; }
            // Edge at most a value, but the points can go nowhere else (a human's go only to Edge and Magic / Resonance, Core p.63)
            if range.is_some() && rating(&self.ch, "Edge") < mmax("Edge") {
                self.inc("attributes", "Edge", "adj"); adj -= 1;
                if adj == 0 { let e = rating(&self.ch, "Edge"); self.notes.push(format!("Edge {e}, above its \"at most\": the metatype's adjustment points can go nowhere else")); }
                continue;
            }
            break;
        }
        // attribute points toward the targets (one attribute may reach its maximum), the rest where it helps most; first every
        // attribute up to the page's "Attributes at least" (user's request, Dec 2026)
        let mut pts = n(&r["attr_pts_avail"]).int();
        let mut at_max = 0;
        let lo = self.attr_min();
        for a in order.iter().filter(|a| a.as_str() != ma) {
            let want = lo.min(mmax(a) - 1).max(rating(&self.ch, a));
            while pts > 0 && rating(&self.ch, a) < want { self.inc("attributes", a, "pts"); pts -= 1; }
        }
        while pts > 0 {
            let cap = |a: &str, at_max: i64| if at_max == 0 && a == order[0] { mmax(a) } else { mmax(a) - 1 };
            let short: Vec<(i64, i64, String)> = tgt.keys().into_iter().filter(|a| rating(&self.ch, a) < n(&tgt[a.as_str()]).int().min(cap(a, at_max)))
                .map(|a| (n(&tgt[a.as_str()]).int() - rating(&self.ch, &a), -(order.iter().position(|x| *x == a).unwrap() as i64), a)).collect();
            let pick = if let Some(x) = short.iter().max() { x.2.clone() } else {
                match order.iter().filter(|a| rating(&self.ch, a) < cap(a, at_max)).min_by_key(|a| (rating(&self.ch, a) - n(&tgt.get_or(a, V::Int(2))).int(), order.iter().position(|x| x == *a))) {
                    Some(x) => x.clone(), None => break }
            };
            self.inc("attributes", &pick, "pts"); pts -= 1;
            if rating(&self.ch, &pick) == mmax(&pick) { at_max += 1; }
        }
    }
    /// the page's "Attributes at least": every attribute (not Magic / Resonance) at least this, up to one below its maximum
    /// (only one attribute may be at its maximum at creation, Core p.65)
    fn attr_min(&self) -> i64 { n(&self.o["attr_min"]).int().clamp(1, 6) }
    /// the attributes still below "Attributes at least" after the points: raised with Karma (5 x the new rating, Core p.68),
    /// as far as the Karma goes; the rest is reported
    fn attr_min_karma(&mut self) {
        let lo = self.attr_min();
        if lo <= 1 { return; }
        for a in data().attrs.clone() {
            if a == "Magic/Resonance" { continue; }
            loop {
                let r = self.compute();
                let x = &r["attrs"][a.as_str()];
                let (rt, want) = (n(&x["rating"]).int(), lo.min(n(&x["eff_max"]).int() - 1));
                if rt >= want { break; }
                let before = self.ch.clone();
                self.inc("attributes", &a, "karma");
                if n(&self.compute()["karma"]["remaining"]).num() < 0.0 { self.ch = before; break; }
            }
        }
    }
    /// the focus attribute and skill: what the points didn't reach, with Karma (5 x the new rating, Core p.68), and a
    /// specialization for the skill when it has none (+2 dice, Core p.92); undone if a creation check would fail
    fn focus_karma(&mut self) {
        let try_inc = |g: &mut Self, sect: &str, k: &str, f: &str| -> bool {
            let before = g.ch.clone();
            let bad0 = bad_checks(&g.compute()).into_iter().filter(|c| !c.starts_with("Karma")).count();
            g.inc(sect, k, f);
            let r = g.compute();
            if n(&r["karma"]["remaining"]).num() < 0.0 || bad_checks(&r).into_iter().filter(|c| !c.starts_with("Karma")).count() > bad0 { g.ch = before; false } else { true }
        };
        if let Some(f) = self.focus_attr() {
            loop {
                let x = &self.compute()["attrs"][f.as_str()];
                if !x.is_dict() || n(&x["rating"]).int() >= n(&x["eff_max"]).int() || !try_inc(self, "attributes", &f, "karma") { break; }
            }
            let x = &self.compute()["attrs"][f.as_str()];
            if x.is_dict() && n(&x["rating"]).int() < n(&x["eff_max"]).int() { self.notes.push(format!("Focus attribute {f}: {} of {} (not enough points or Karma)", n(&x["rating"]).py(), n(&x["eff_max"]).py())); }
        }
        if let Some((lo, _)) = self.edge_range() {
            let want = self.edge_want(n(&self.compute()["attrs"]["Edge"]["eff_max"]).int());
            loop {
                let x = &self.compute()["attrs"]["Edge"];
                if n(&x["rating"]).int() >= want || !try_inc(self, "attributes", "Edge", "karma") { break; }
            }
            let e = n(&self.compute()["attrs"]["Edge"]["rating"]).int();
            if e < lo { self.notes.push(format!("Edge {e}, below its \"at least\" {lo} (not enough adjustment points or Karma)")); }
        }
        if let Some(f) = self.focus_skill() {
            if !self.skill_ok(&f) { return; }
            loop {
                let rk = n(&self.compute()["skills"][f.as_str()]["rank"]).int();
                if rk >= 6 || !try_inc(self, "skills", &f, "karma") { break; }
            }
            if !self.ch["skills"][f.as_str()]["spec"].truthy() {
                if let Some(sp) = data().skill[f.as_str()]["specs"].l().first() {
                    let before = self.ch.clone();
                    self.ch["skills"][f.as_str()].update(&d! {"spec" => sp.clone(), "spec_paid" => "Karma"});
                    let r = self.compute();
                    if n(&r["karma"]["remaining"]).num() < 0.0 || bad_checks(&r).iter().any(|c| c.starts_with("Skills") || c.starts_with("Active")) { self.ch = before; }
                }
            }
            let rk = n(&self.compute()["skills"][f.as_str()]["rank"]).int();
            if rk < 6 { self.notes.push(format!("Focus skill {f}: rank {rk} of 6 (not enough points or Karma)")); }
        }
    }
    fn attr_min_check(&mut self) {
        let lo = self.attr_min();
        if lo <= 1 { return; }
        let r = self.compute();
        for a in data().attrs.iter().filter(|a| a.as_str() != "Magic/Resonance") {
            let x = &r["attrs"][a.as_str()];
            let (rt, mx) = (n(&x["rating"]).int(), n(&x["eff_max"]).int());
            if rt < lo.min(mx - 1) { self.problems.push(format!("Attributes at least {lo}: {a} is {rt} (not enough points or Karma)")); }
            else if rt < lo { self.notes.push(format!("{a} {rt}: its maximum is {mx}, and only one attribute may be at its maximum")); }
        }
    }
    fn inc(&mut self, sect: &str, k: &str, f: &str) { let v = n(&self.ch[sect][k][f]).int(); self.ch[sect][k].set(f, v + 1); }

    // ------------------------------------------------------------------ skills
    fn skill_ok(&self, nm: &str) -> bool {
        let mt = self.magic_type();
        match data().skill[nm]["req"].s() {
            "MAG" => ["Full Magician", "Aspected Magician", "Mystic Adept"].contains(&mt.as_str()),
            "AST" => ["Full Magician", "Aspected Magician"].contains(&mt.as_str()),
            "RES" => mt == "Technomancer",
            _ => true,
        }
    }
    /// the skills to raise and how high: the archetype's (only those the Magic type can have; an aspected magician's one
    /// magician skill), what the focus asks for, the forced minimums
    fn skill_targets(&mut self) -> Vec<(String, i64)> {
        let mt = self.magic_type();
        let mut sk: Vec<(String, i64)> = self.a["skills"].l().iter().map(|x| (x[0].py(), x[1].int())).collect();
        // a Magic type the archetype doesn't have: its key skills first
        if mt != self.a["magic"].s() {
            let add: &[(&str, i64)] = match mt.as_str() {
                "Full Magician" | "Mystic Adept" => &[("Sorcery", 5), ("Astral", 3), ("Conjuring", 3)],
                "Aspected Magician" => &[("Sorcery", 5), ("Astral", 3)],
                "Technomancer" => &[("Tasking", 5), ("Electronics", 4), ("Cracking", 3)],
                _ => &[],
            };
            for (k, v) in add.iter().rev() { if !sk.iter().any(|x| x.0 == *k) { sk.insert(0, (k.to_string(), *v)); } }
        }
        if mt == "Aspected Magician" {
            let asp = strs(&self.a["magic_data"]["aspect"]);
            let asp = if asp.is_empty() { vec!["Sorcery".to_string()] } else { asp };
            let one = asp[self.rng.below(asp.len())].clone();
            if !sk.iter().any(|x| x.0 == one) { sk.insert(0, (one.clone(), 6)); }
            sk.retain(|x| !rules::ASPECT_SKILLS.contains(&x.0.as_str()) || x.0 == one);
            self.aspect = one;
        }
        sk.retain(|x| self.skill_ok(&x.0));
        match self.o["focus"].s() {
            "Balanced" => { for x in sk.iter_mut() { x.1 = x.1.min(5); } }
            "Generalist" => {
                for x in sk.iter_mut() { x.1 = x.1.min(4); }
                for extra in ["Perception", "Athletics", "Stealth", "Influence", "Electronics", "Firearms", "Close Combat", "Biotech"] {
                    if sk.len() >= 10 { break; }
                    if !sk.iter().any(|x| x.0 == extra) && self.skill_ok(extra) { sk.push((extra.into(), 3)); }
                }
            }
            _ => {}
        }
        if let Some(f) = self.focus_skill() {
            if self.skill_ok(&f) {
                sk.retain(|x| x.0 != f);
                for x in sk.iter_mut() { x.1 = x.1.min(5); }          // only one skill at 6 at creation (Core p.65)
                sk.insert(0, (f, 6));
            } else { self.problems.push(format!("Focus skill {f}: the Magic / Resonance type can't have it")); }
        }
        for f in self.forced("Skill") {
            let (nm, r) = (f["name"].py(), n(&f["rating"]).int().max(1));
            if !data().skill[nm.as_str()].is_dict() { self.problems.push(format!("Must include: no skill named {nm}")); continue; }
            sk.retain(|x| x.0 != nm);
            sk.insert(0, (nm, r));
        }
        sk
    }
    fn skills(&mut self) {
        let sk = self.skill_targets();
        let r = self.compute();
        let mut pts = n(&r["skill_pts_avail"]).int();
        let mut rank: Vec<(String, i64, i64)> = sk.iter().map(|(s_, t)| (s_.clone(), *t, 0)).collect();
        let mut six = false;
        while pts > 0 {
            let short = rank.iter().enumerate().filter(|(_, x)| x.2 < x.1 && (x.2 < 5 || !six)).max_by_key(|(i, x)| (x.1 - x.2, -(*i as i64))).map(|(i, _)| i);
            let i = match short.or_else(|| rank.iter().enumerate().filter(|(_, x)| x.2 < 5).min_by_key(|(i, x)| (x.2, *i)).map(|(i, _)| i)) {
                Some(i) => i,
                None => {          // every skill at its cap: another one
                    let more = ["Perception", "Athletics", "Stealth", "Firearms", "Influence", "Electronics", "Close Combat", "Con", "Biotech", "Piloting", "Outdoors", "Engineering"]
                        .iter().find(|x| !rank.iter().any(|r| r.0 == **x) && self.skill_ok(x));
                    match more { Some(m) => { rank.push((m.to_string(), 2, 0)); continue; } None => break }
                }
            };
            rank[i].2 += 1; pts -= 1;
            if rank[i].2 == 6 { six = true; }
        }
        for (nm, _, v) in &rank { if *v > 0 { self.ch["skills"][nm.as_str()].set("pts", *v); } }
        let specs = self.a["specs"].clone();
        for k in specs.keys() {
            if rank.iter().any(|x| x.0 == k && x.2 > 0) { self.ch["skills"][k.as_str()].update(&d! {"spec" => specs[k.as_str()].clone(), "spec_paid" => "Karma"}); }
        }
    }

    // ------------------------------------------------------------------ knowledge
    fn knowledge(&mut self) {
        let langs = strs(&self.a["langs"]);
        let mut kn: Vec<V> = vec![d! {"name" => "English", "type" => "Native Language", "notes" => ""}];
        let mut want = strs(&self.a["know"]);
        let k = 1.min(want.len());
        self.rng.shuffle(&mut want[k..]);
        for k in want { kn.push(d! {"name" => k.as_str(), "type" => if langs.contains(&k) { "Language" } else { "Knowledge" }, "notes" => ""}); }
        self.ch.set("knowledge", V::List(kn));
        let free = n(&self.compute()["know_free"]).int();
        while n(&self.compute()["know_used"]).int() > free && self.ch["knowledge"].len() > 1 { self.ch["knowledge"].lm().pop(); }
        let pads = ["Seattle Area Knowledge", "Street Gangs", "Corporate Politics", "Bars and Clubs", "Sports", "Shadowrunner Haunts", "Law Enforcement", "Smuggling Routes"];
        while n(&self.compute()["know_used"]).int() < free {
            let have: Vec<String> = self.ch["knowledge"].l().iter().map(|k| k["name"].py()).collect();
            let Some(p) = pads.iter().find(|x| !have.contains(&x.to_string())) else { break };
            self.ch["knowledge"].push(d! {"name" => *p, "type" => "Knowledge", "notes" => ""});
        }
    }

    // ------------------------------------------------------------------ qualities
    fn qualities(&mut self) {
        let (np, nn) = match self.o["quals"].s() { "None" => (0, 0), "Several" => (2, 2), "Many" => (3, 2), _ => (1, 1) };          // Many: with the SIN, the six allowed (Core p.66)
        let nn = if self.o["negative"].truthy() { nn } else { 0 };
        let mt = self.magic_type();
        let det = self.a["detail"].clone();
        let lv = self.a["levels"].clone();
        let usable = |nm: &str| -> bool {
            let q = &data().quality[nm];
            q.is_dict() && rules::qual_needs_unmet(nm, &mt).is_none()
                && (det.has(nm) || !data().data["qual_detail"].has(nm))          // one taken for something: only with a detail
        };
        for (key, cnt, pool, generic) in [("positive", np, "pos", vec!["High Pain Tolerance", "Guts", "Toughness", "Analytical Mind", "Quick Healer", "Ambidextrous"]),
                                          ("negative", nn, "neg", vec!["Insomnia", "Uncouth", "Simsense Vertigo", "Social Stress", "Uneducated"])] {
            let mut cand: Vec<String> = strs(&self.a[pool]);
            let mut more: Vec<String> = generic.iter().map(|x| x.to_string()).collect();
            self.rng.shuffle(&mut more);
            cand.extend(more);
            let mut out: Vec<V> = vec![];
            for nm in cand {
                if out.len() >= cnt { break; }
                if !usable(&nm) || out.iter().any(|q| q["name"].s() == nm) { continue; }
                out.push(d! {"name" => nm.as_str(), "detail" => det.get_or(&nm, V::from("")), "level" => lv.get_or(&nm, V::from("")), "override" => ""});
            }
            self.ch.set(key, V::List(out));
        }
        // the SIN the character was born with (or a criminal record): the books' runners nearly always have one
        if self.o["negative"].truthy() && nn > 0 && self.ch["negative"].len() < 3 { self.ch["negative"].push(d! {"name" => "SINner", "detail" => "National SIN", "level" => "", "override" => ""}); }
        for f in self.forced("Quality") {
            let nm = f["name"].py();
            let q = &data().quality[nm.as_str()];
            if !q.is_dict() { self.problems.push(format!("Must include: no quality named {nm}")); continue; }
            let key = if q["type"].s() == "Negative" { "negative" } else { "positive" };
            if self.ch[key].l().iter().any(|x| x["name"].s() == nm) { continue; }
            self.ch[key].push(d! {"name" => nm.as_str(), "detail" => f["detail"].clone(), "level" => if n(&f["rating"]).int() > 0 { f["rating"].clone() } else { V::from("") }, "override" => "", "_forced" => true});
        }
    }

    // ------------------------------------------------------------------ contacts
    /// the contacts and their Connection / Loyalty: all of Charisma x 6 points spent, each rating up to Charisma (Core p.67)
    fn contacts(&mut self) {
        let r = self.compute();
        let cha = n(&r["attrs"]["Charisma"]["rating"]).int().max(1);
        let avail = n(&r["contact_avail"]).int();
        let mut roles: Vec<String> = strs(&self.a["contacts"]);
        let mut generic: Vec<String> = ["Fixer", "Street doc", "Bartender", "Fence", "Arms dealer", "Talismonger", "Mechanic", "Beat cop", "Reporter", "Club owner"]
            .iter().map(|x| x.to_string()).collect();
        self.rng.shuffle(&mut generic);
        for gx in generic { if !roles.contains(&gx) { roles.push(gx); } }
        let forced = self.forced("Contact");
        let mut want = (n(&self.o["contacts"]).int().clamp(1, 12)) as usize + if self.o["spread"].s() == "Many weak" { 2 } else { 0 };
        // enough contacts to take every point, no more than there are points for
        want = want.max(((avail + 2 * cha - 1) / (2 * cha)) as usize).max(forced.len()).min((avail / 2).max(1) as usize);
        let mut list: Vec<V> = vec![];
        let mut names: Vec<String> = vec![self.ch["name"].py()];
        for (i, role) in forced.iter().map(|f| f["name"].py()).chain(roles.into_iter()).take(want).enumerate() {
            let nm = { let rng = &mut self.rng; super::names::random_name_with(&mut |k| rng.below(k), &names) };
            names.push(nm.clone());
            let min_c = forced.get(i).map(|f| n(&f["rating"]).int().clamp(1, cha)).unwrap_or(1);
            list.push(d! {"name" => nm, "role" => role, "connection" => min_c, "loyalty" => 1});
        }
        let mut used: i64 = list.iter().map(|c| c["connection"].int() + c["loyalty"].int()).sum();
        let strong = self.o["spread"].s() == "Few strong";
        let mut k = 0usize;
        while used < avail {
            // few strong: the first contacts up to Charisma before the next; even / many weak: round the table
            let order: Vec<usize> = if strong { (0..list.len()).collect() } else { (0..list.len()).map(|i| (i + k) % list.len()).collect() };
            let mut done = false;
            for i in order {
                let (c, l_) = (list[i]["connection"].int(), list[i]["loyalty"].int());
                let f = if l_ <= c && l_ < cha { "loyalty" } else if c < cha { "connection" } else if l_ < cha { "loyalty" } else { continue };
                let v = list[i][f].int();
                list[i].set(f, v + 1); used += 1; done = true; break;
            }
            k += 1;
            if !done { break; }
        }
        self.ch.set("contacts", V::List(list));
    }

    // ------------------------------------------------------------------ magic
    fn magic(&mut self) {
        let mt = self.magic_type();
        let (spells_ok, powers_ok, forms_ok, mystic, _) = rules::type_uses(&mt);
        let md = self.a["magic_data"].clone();
        if mt == "Mundane" { return; }
        if spells_ok {
            let tr = strs(&md["tradition"]);
            let tr = if tr.is_empty() { rules::TRADITIONS.iter().map(|x| x.to_string()).collect() } else { tr };
            let t = tr[self.rng.below(tr.len())].clone();
            self.ch["magic"].set("tradition", t);
        }
        if mystic {
            let m = n(&md["mystic_pp"]).int().max(1);
            let mag = n(&self.compute()["attrs"]["Magic/Resonance"]["rating"]).int();
            self.ch["magic"].set("mystic_pp", m.min((mag - 1).max(0)));
        }
        let r = self.compute();
        // spells: as many as are free (an aspected magician only with Sorcery)
        let aspect = self.aspect.clone();
        if spells_ok && (mt != "Aspected Magician" || aspect == "Sorcery") {
            let mut pool = strs(&md["spells"]);
            if pool.is_empty() { pool = ["Stunbolt", "Manabolt", "Heal", "Detect Enemies", "Increase Reflexes", "Armor", "Invisibility", "Clairvoyance", "Confusion", "Levitate"].map(String::from).to_vec(); }
            let keep_first = 3.min(pool.len());
            self.rng.shuffle(&mut pool[keep_first..]);
            let forced: Vec<String> = self.forced("Spell").iter().map(|f| f["name"].py()).collect();
            let allowed = n(&r["spells_allowed"]).int().max(forced.len() as i64) as usize;
            let mut sp: Vec<String> = forced.clone();
            for x in pool { if sp.len() >= allowed { break; } if !sp.contains(&x) && data().spell[x.as_str()].is_dict() { sp.push(x); } }
            self.ch["magic"].set("spells", V::List(sp.iter().map(V::from).collect()));
        }
        if forms_ok {
            let mut pool = strs(&md["forms"]);
            if pool.is_empty() { pool = data().data["forms"].l().iter().map(|f| f["name"].py()).collect(); }
            self.rng.shuffle(&mut pool);
            let forced: Vec<String> = self.forced("Complex form").iter().map(|f| f["name"].py()).collect();
            let allowed = n(&r["forms_allowed"]).int().max(forced.len() as i64) as usize;
            let mut fm = forced.clone();
            for x in pool { if fm.len() >= allowed { break; } if !fm.contains(&x) { fm.push(x); } }
            self.ch["magic"].set("forms", V::List(fm.iter().map(V::from).collect()));
        }
        if powers_ok { self.powers(); }
    }
    /// adept powers: the forced ones, then the archetype's in order (shuffled after the first two) while power points last
    fn powers(&mut self) {
        let md = self.a["magic_data"].clone();
        let mut pool: Vec<V> = md["powers"].l().to_vec();
        if pool.is_empty() { pool = ["Improved Reflexes", "Combat Sense", "Danger Sense", "Mystic Armor", "Killing Hands"].iter().map(|x| l![*x, "", ""]).collect(); }
        let k = 2.min(pool.len());
        self.rng.shuffle(&mut pool[k..]);
        let mut list: Vec<V> = vec![];
        for f in self.forced("Adept power") {
            list.push(d! {"name" => f["name"].clone(), "detail" => f["detail"].clone(), "level" => if n(&f["rating"]).int() > 0 { f["rating"].clone() } else { V::from("") }});
        }
        self.ch["magic"].set("powers", V::List(list));
        let fits = |g: &Gen| { let r = g.compute(); n(&r["pp_used"]).num() <= n(&r["pp_allowed"]).num() + 1e-9 && r["powers"].l().iter().all(|p| status_ok(&p["status"])) };
        for p in pool {
            let nm = p[0].py();
            if !data().power[nm.as_str()].is_dict() || self.ch["magic"]["powers"].l().iter().any(|x| x["name"].s() == nm && x["detail"].s() == p[2].s()) { continue; }
            self.ch["magic"]["powers"].push(d! {"name" => nm.as_str(), "detail" => p[2].clone(), "level" => p[1].clone()});
            if !fits(self) { self.ch["magic"]["powers"].lm().pop(); }
        }
        // spare power points: more levels of the per-level powers
        loop {
            let mut grew = false;
            for i in 0..self.ch["magic"]["powers"].len() {
                let lv = &self.ch["magic"]["powers"][i]["level"];
                if !lv.is_num() { continue; }
                let v = lv.int();
                self.ch["magic"]["powers"][i].set("level", v + 1);
                if fits(self) { grew = true; } else { self.ch["magic"]["powers"][i].set("level", v); }
            }
            if !grew { break; }
        }
    }
    fn martial(&mut self) {
        let mut ma: Vec<V> = strs(&self.a["martial"]).iter().map(|x| d! {"style" => x.as_str(), "extra" => 0}).collect();
        for f in self.forced("Martial art") { if !ma.iter().any(|m| m["style"].s() == f["name"].s()) { ma.push(d! {"style" => f["name"].clone(), "extra" => 0, "_forced" => true}); } }
        self.ch.set("martial_arts", V::List(ma));
    }

    // ------------------------------------------------------------------ gear
    /// one of an entry's names the options allow (alternatives picked at random)
    fn pick_name(&mut self, e: &V) -> Option<String> {
        let mut names = if e["n"].is_list() { strs(&e["n"]) } else { vec![e["n"].py()] };
        self.rng.shuffle(&mut names);
        let r = n(&e["r"]).int();
        names.into_iter().find(|nm| self.allow.ok(nm, r))
    }
    fn gear(&mut self) {
        let aug = self.o["aug"].s().to_string();
        let weapons = self.o["weapons"].s().to_string();
        let mut rows: Vec<V> = vec![];
        let mut tags: Vec<(String, String)> = vec![];          // tag / template name -> the row's name
        let mut weapon_n = 0;
        let entries: Vec<V> = self.a["gear"].l().to_vec();
        for e in &entries {
            let Some(nm) = self.pick_name(e) else { continue };
            let g = gear_data(&nm);
            let is_ware = rules::AUG_CATS.contains(&g["cat"].s());
            let is_weapon = matches!(g["cat"].s(), "Melee" | "Ranged") && !rules::is_accessory(&row(&nm, 0, 1));
            if is_ware && (aug == "None" || !self.ware_ok(&nm)) { continue; }
            if is_weapon { weapon_n += 1; if weapons == "Light" && weapon_n > 1 { continue; } }
            let mut x = row(&nm, n(&e["r"]).int(), if e["q"].is_num() { e["q"].int() } else { 1 });
            if e["label"].truthy() { x.set("label", e["label"].clone()); }
            if e["fill"].truthy() { x.set("_fill", true); }
            x.set("_opt", true);
            if e["on"].truthy() { x.set("contents", e["on"].clone()); }
            tags.push((txt(&e["tag"]), nm.clone()));
            if let V::List(alts) = &e["n"] { for a_ in alts { tags.push((a_.py(), nm.clone())); } } else { tags.push((e["n"].py(), nm.clone())); }
            rows.push(x);
        }
        // "on" naming a tag or a template name: the row actually chosen
        for x in rows.iter_mut() {
            let c = txt(&x["contents"]);
            if c.is_empty() { continue; }
            if let Some((_, real)) = tags.iter().find(|(t, _)| !t.is_empty() && *t == c) { x.set("contents", real.as_str()); }
        }
        // light augmentation: only the first half of the archetype's ware
        if aug == "Light" {
            let ware: Vec<usize> = (0..rows.len()).filter(|&i| rules::AUG_CATS.contains(&gear_data(rows[i]["name"].s())["cat"].s()) && !rules::is_accessory(&rows[i])).collect();
            let drop: Vec<String> = ware.iter().skip((ware.len() + 1) / 2).map(|&i| rows[i]["name"].py()).collect();
            rows.retain(|x| !drop.contains(&x["name"].py()) && !drop.contains(&x["contents"].py()));
        }
        if weapons == "Heavy" {
            let skill = if n(&self.ch["skills"]["Firearms"]["pts"]).int() > 0 { "Firearms" } else { "Close Combat" };
            let pool: &[&str] = if skill == "Firearms" { &["Colt Cobra TZ-120", "AK-97", "Defiance T-250", "Ares Predator VI"] } else { &["Katana", "Combat axe", "Stun baton"] };
            if let Some(nm) = pool.iter().find(|nm| !rows.iter().any(|x| x["name"].s() == **nm) && self.allow.ok(nm, 0)) { let mut x = row(nm, 0, 1); x.set("_opt", true); rows.push(x); }
        }
        // must-haves
        let has_cat = |rows: &Vec<V>, c: &str| rows.iter().any(|x| gear_data(x["name"].s())["cat"].s() == c);
        if self.o["commlink"].truthy() && !has_cat(&rows, "Commlink") {
            if let Some(nm) = ["Sony Emperor", "Renraku Sensei", "Erika Elite"].iter().find(|nm| self.allow.ok(nm, 0)) { rows.push(row(nm, 0, 1)); }
        }
        if self.o["medkit"].truthy() && !rows.iter().any(|x| x["name"].s() == "Medkit") { rows.push(row("Medkit", 2, 1)); }
        if self.o["sin"].truthy() {
            let label = { let rng = &mut self.rng; super::names::random_name_with(&mut |k| rng.below(k), &[]) };
            let mut sin = row("Fake SIN", 4, 1); sin.set("label", label.as_str()); rows.push(sin);
            for lic in strs(&self.a["licenses"]).iter().take(2) {
                let mut x = row("Fake license", 4, 1); x.set("label", lic.as_str()); x.set("contents", label.as_str()); rows.push(x);
            }
        }
        // forced gear
        for f in self.forced("Gear") {
            let nm = f["name"].py();
            if !gear_data(&nm).is_dict() { self.problems.push(format!("Must include: no gear named {nm}")); continue; }
            let g = gear_data(&nm);
            let (lo, hi) = (n(&g["rmin"]).int(), n(&g["rmax"]).int());
            let r = if hi > 0 { n(&f["rating"]).int().clamp(lo.max(1), hi) } else { 0 };
            let mut x = row(&nm, r, qty1(&f).max(1));
            x.set("_forced", true);
            let on = txt(&f["on"]);
            if !on.is_empty() && on != "Any" { x.set("_on", on.as_str()); }
            if f["detail"].truthy() { x.set("label", f["detail"].clone()); }
            rows.push(x);
        }
        self.ch.set("gear", V::List(rows));
        self.ammo();
        self.order_fitted();
        self.host_all();
        self.fill_programs();
        self.repair_gear();
        self.essence_floor();
    }
    /// ammunition fits a weapon the character carries; forced ammunition gets the cheapest weapon it fits
    fn ammo(&mut self) {
        let fits = |ammo_area: &str| -> &'static [&'static str] {
            match ammo_area {
                "Ammo: Heavy Pistols & SMGs" => &["Heavy Pistols", "Submachine Guns"],
                "Ammo: Light Pistols" => &["Light Pistols", "Hold-out Pistols", "Machine Pistols"],
                "Ammo: Rifles" => &["Rifles", "Sniper Rifles"],
                "Ammo: Shotguns" => &["Shotguns"],
                "Ammo: Machine Guns" => &["Machine Guns"],
                "Ammo: Assault Cannons" | "Ammo: Heavy & Vehicle Weapons" => &["Heavy & Vehicle Weapons"],
                "Ammo: Darts & Special" => &["Special Weapons", "Tasers"],
                _ => &[],
            }
        };
        let mut i = 0;
        while i < self.ch["gear"].len() {
            let it = self.ch["gear"][i].clone();
            let area = gear_data(it["name"].s())["area"].py();
            let want = fits(&area);
            if want.is_empty() || self.ch["gear"].l().iter().any(|x| want.contains(&gear_data(x["name"].s())["area"].s())) { i += 1; continue; }
            if it["_forced"].truthy() {
                let mut c: Vec<(f64, String)> = data().data["gear"].l().iter().filter(|g| want.contains(&g["area"].s()) && self.allow.ok(g["name"].s(), 0))
                    .map(|g| (cost_of(g["name"].s(), 0), g["name"].py())).collect();
                c.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                if let Some((_, w)) = c.first() { self.notes.push(format!("Added {w} to use {} in", it["name"].py())); let mut x = row(w, 0, 1); x.set("_forced", true); self.ch["gear"].push(x); }
                else { self.problems.push(format!("Must include: no weapon allowed that fires {}", it["name"].py())); }
                i += 1; continue;
            }
            self.notes.push(format!("Left out {}: no weapon it fits", it["name"].py()));
            self.ch["gear"].lm().remove(i);
        }
    }
    /// fitted rows right after their host (the engine takes the nearest host above with that name)
    fn order_fitted(&mut self) {
        let rows = self.ch["gear"].l().to_vec();
        let names: Vec<String> = rows.iter().map(|x| x["name"].py()).collect();
        let is_fitted = |x: &V| { let c = x["contents"].py(); !c.is_empty() && names.contains(&c) && rules::is_accessory(x) };
        let mut out: Vec<V> = vec![];
        for x in rows.iter().filter(|x| !is_fitted(x)) {
            out.push(x.clone());
            for y in rows.iter().filter(|y| is_fitted(y) && y["contents"].s() == x["name"].s()) { out.push(y.clone()); }
        }
        self.ch.set("gear", V::List(out));
    }
    fn gear_status(&self, r: &V, i: usize) -> String { r["gear"][i]["status"].py() }
    /// put row i on host j (moved right after the host and what's fitted to it); returns the row's new index
    fn fit(&mut self, i: usize, j: usize) -> usize {
        let host = self.ch["gear"][j]["name"].py();
        let mut it = self.ch["gear"].lm().remove(i);
        it.set("contents", host.as_str());
        let j = if j > i { j - 1 } else { j };
        let mut k = j + 1;
        while k < self.ch["gear"].len() && self.ch["gear"][k]["contents"].s() == host && rules::is_accessory(&self.ch["gear"][k]) { k += 1; }
        self.ch["gear"].lm().insert(k, it);
        k
    }
    /// every item that must run on or be fitted to something: onto a host it works on (existing first, else a bought one)
    fn host_all(&mut self) {
        let mut i = 0;
        while i < self.ch["gear"].len() {
            let it = self.ch["gear"][i].clone();
            let kind = rules::acc_kind(it["name"].s());
            let needs = matches!(kind.as_deref(), Some(rules::AGENT) | Some(rules::PROGRAM) | Some(rules::SKILLSOFT) | Some(rules::COMM_MOD)
                | Some("Weapon Accessory") | Some("Vehicle Mod") | Some(rules::SENSOR_CAP));
            let wants = needs || matches!(kind.as_deref(), Some(rules::CAPACITY));          // eye / ear mods go into their cybereyes / ears when there are some
            let c = txt(&it["contents"]);
            if kind.is_none() || it["capacity"].truthy() || (!c.is_empty() && self.ch["gear"].l().iter().any(|h| h["name"].s() == c)) || !wants { i += 1; continue; }
            // a template "on" naming an item that isn't there: find a host like any other
            if !c.is_empty() { self.ch["gear"][i].set("contents", ""); }
            let forced = it["_forced"].truthy();
            let on = txt(&it["_on"]);
            if let Some(k) = self.host_existing(i, &on) { let _ = k; i += 1; continue; }
            if (needs || forced) && self.host_new(i, &on) { i += 1; continue; }
            if forced { self.problems.push(format!("Must include: nowhere to put {} ({})", it["name"].py(), if on.is_empty() { "no host it can run on".into() } else { format!("on {on}") })); i += 1; continue; }
            if needs { self.notes.push(format!("Left out {}: nothing to run it on or fit it to", it["name"].py())); self.ch["gear"].lm().remove(i); continue; }
            i += 1;
        }
    }
    /// is row k (just fitted) fine, and its host?
    fn fitted_ok(&self, k: usize) -> bool {
        let r = self.compute();
        let host = self.ch["gear"][k]["contents"].py();
        status_ok(&r["gear"][k]["status"]) && (0..self.ch["gear"].len()).filter(|&h| self.ch["gear"][h]["name"].s() == host).all(|h| status_ok(&r["gear"][h]["status"]))
    }
    fn host_existing(&mut self, i: usize, on: &str) -> Option<usize> {
        let it = self.ch["gear"][i].clone();
        let snap = self.ch["gear"].clone();
        for j in 0..self.ch["gear"].len() {
            if j == i { continue; }
            let h = self.ch["gear"][j].clone();
            let hn = h["name"].py();
            if !rules::is_host_for(&it, &h) || !rules::cap_fits(it["name"].s(), &hn) || !host_matches(on, &h) { continue; }
            if it["name"].s() == "Autosoft" && gear_data(&hn)["cat"].s() == "Cyberdeck" { continue; }          // needs an Autosoft Host there
            let k = self.fit(i, j);
            if self.agent_box(k) && self.fitted_ok(k) { return Some(k); }
            self.ch.set("gear", snap.clone());
        }
        None
    }
    /// an agent on a commlink needs an Agent Box hacked into it (Hack & Slash p.43): add one with the commlink's Device Rating
    fn agent_box(&mut self, k: usize) -> bool {
        if self.ch["gear"][k]["name"].s() != rules::AGENT { return true; }
        let host = self.ch["gear"][k]["contents"].py();
        if gear_data(&host)["cat"].s() != "Commlink" { return true; }
        if self.ch["gear"].l().iter().any(|x| x["name"].s() == "Agent Box" && x["contents"].s() == host) { return true; }
        let dr = rules::comm_stats(gear_data(&host)).0;
        if dr < 1 || !self.allow.ok("Agent Box", dr) && !self.ch["gear"][k]["_forced"].truthy() { return false; }
        let mut b = row("Agent Box", dr, 1);
        b.set("contents", host.as_str());
        if self.ch["gear"][k]["_forced"].truthy() { b.set("_forced", true); }
        self.ch["gear"].lm().insert(k, b);
        true
    }
    /// buy a host for row i: the cheapest item the options allow that row i works on (a skilljack / deck Rating high enough)
    fn host_new(&mut self, i: usize, on: &str) -> bool {
        let it = self.ch["gear"][i].clone();
        let r_it = n(&it["rating"]).int();
        let mut cands: Vec<(f64, String, i64)> = vec![];
        for g in data().data["gear"].l() {
            let nm = g["name"].py();
            let (lo, hi) = (n(&g["rmin"]).int(), n(&g["rmax"]).int());
            let rt = if hi > 0 { r_it.clamp(lo.max(1), hi) } else { 0 };
            let h = row(&nm, rt, 1);
            if !rules::is_host_for(&it, &h) || !rules::cap_fits(it["name"].s(), &nm) || !host_matches(on, &h) { continue; }
            if it["name"].s() == "Autosoft" && g["cat"].s() == "Cyberdeck" { continue; }
            if it["name"].s() == rules::AGENT && g["cat"].s() == "Commlink" && rules::comm_stats(g).0 < r_it { continue; }
            if !self.allow.ok(&nm, rt) && !(on == nm) { continue; }
            cands.push((cost_of(&nm, rt), nm, rt));
        }
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
        let snap = self.ch["gear"].clone();
        for (_, nm, rt) in cands.into_iter().take(12) {
            let mut h = row(&nm, rt, 1);
            h.set("_host", true);
            if it["_forced"].truthy() { h.set("_forced", true); } else { h.set("_opt", true); }
            self.ch["gear"].lm().insert(i, h);
            let k = self.fit(i + 1, i);
            if self.agent_box(k) && self.fitted_ok(k) {
                self.notes.push(format!("Added {nm} to run {} on", it["name"].py()));
                return true;
            }
            self.ch.set("gear", snap.clone());
        }
        false
    }
    /// programs marked to fill a host: as many as its program slots take, the kinds taking turns
    fn fill_programs(&mut self) {
        let fill: Vec<usize> = (0..self.ch["gear"].len()).filter(|&i| self.ch["gear"][i]["_fill"].truthy() && self.ch["gear"][i]["contents"].truthy()).collect();
        for &i in &fill { self.ch["gear"][i].remove_key("_fill"); }
        if fill.is_empty() { return; }
        let mut active = fill.clone();
        while !active.is_empty() {
            let mut next = vec![];
            for &i in &active {
                let q = qty1(&self.ch["gear"][i]);
                self.ch["gear"][i].set("qty", q + 1);
                let r = self.compute();
                if status_ok(&r["gear"][i]["status"]) && q + 1 <= 20 { next.push(i); }
                else { self.ch["gear"][i].set("qty", if q > 1 { V::Int(q) } else { V::from("") }); }
            }
            active = next;
        }
    }
    /// rows the engine still flags: left out (with what's fitted to them), unless they must be included
    fn repair_gear(&mut self) {
        for _ in 0..40 {
            let r = self.compute();
            let bad = (0..self.ch["gear"].len()).find(|&i| !status_ok(&r["gear"][i]["status"]) && !self.ch["gear"][i]["_forced"].truthy());
            let Some(i) = bad else { break };
            let it = self.ch["gear"][i].clone();
            self.notes.push(format!("Left out {}: {}", it["name"].py(), self.gear_status(&r, i)));
            self.remove_row(i);
        }
        let r = self.compute();
        for i in 0..self.ch["gear"].len() {
            if !status_ok(&r["gear"][i]["status"]) { self.problems.push(format!("Must include: {}: {}", self.ch["gear"][i]["name"].py(), self.gear_status(&r, i))); }
        }
    }
    /// remove row i and the rows fitted to it
    fn remove_row(&mut self, i: usize) {
        let it = self.ch["gear"].lm().remove(i);
        let nm = it["name"].py();
        if self.ch["gear"].l().iter().any(|x| x["name"].s() == nm) { return; }          // another of the same name still hosts them
        let fitted: Vec<usize> = (0..self.ch["gear"].len()).filter(|&k| self.ch["gear"][k]["contents"].s() == nm && rules::is_accessory(&self.ch["gear"][k])).collect();
        for k in fitted.into_iter().rev() {
            if self.ch["gear"][k]["_forced"].truthy() { self.ch["gear"][k].set("contents", ""); } else { self.ch["gear"].lm().remove(k); }
        }
    }
    /// at least the Essence asked for: the most Essence-hungry ware goes first
    fn essence_floor(&mut self) {
        let floor = n(&self.o["ess_floor"]).num().max(0.01);
        for _ in 0..20 {
            let r = self.compute();
            if n(&r["essence"]).num() >= floor { break; }
            let worst = (0..self.ch["gear"].len()).filter(|&i| !self.ch["gear"][i]["_forced"].truthy())
                .max_by(|&a, &b| n(&r["gear"][a]["ess"]).num().partial_cmp(&n(&r["gear"][b]["ess"]).num()).unwrap_or(std::cmp::Ordering::Equal));
            match worst { Some(i) if n(&r["gear"][i]["ess"]).num() > 0.0 => { self.notes.push(format!("Left out {} (Essence)", self.ch["gear"][i]["name"].py())); self.remove_row(i); } _ => break }
        }
    }

    // ------------------------------------------------------------------ Karma and nuyen
    fn spend(&mut self) {
        self.set_lifestyle();
        self.eyes_sense(false);
        self.vary_grades(false);
        // overspent Karma: drop what costs it (positive qualities, martial arts, specializations), never what must be included
        for _ in 0..20 {
            let r = self.compute();
            if n(&r["karma"]["remaining"]).num() >= 0.0 { break; }
            if let Some(i) = self.ch["positive"].l().iter().rposition(|q| !q["_forced"].truthy()) { let q = self.ch["positive"].lm().remove(i); self.notes.push(format!("Left out {} (Karma)", q["name"].py())); continue; }
            if let Some(i) = self.ch["martial_arts"].l().iter().rposition(|q| !q["_forced"].truthy()) { self.ch["martial_arts"].lm().remove(i); continue; }
            let sk: Vec<String> = self.ch["skills"].keys().into_iter().filter(|k| self.ch["skills"][k.as_str()]["spec"].truthy()).collect();
            if let Some(k) = sk.last() { self.ch["skills"][k.as_str()].update(&d! {"spec" => "", "spec_paid" => ""}); continue; }
            break;
        }
        // overspent nuyen: optional gear goes, the dearest first; then (if allowed) Karma turned into nuyen
        for _ in 0..60 {
            let r = self.compute();
            if n(&r["nuyen"]["remaining"]).num() >= 0.0 { break; }
            let hosts: Vec<String> = self.ch["gear"].l().iter().filter(|x| rules::is_accessory(x)).map(|x| txt(&x["contents"])).collect();
            let opt = (0..self.ch["gear"].len()).filter(|&i| self.ch["gear"][i]["_opt"].truthy() && !self.ch["gear"][i]["_forced"].truthy()
                    && !hosts.contains(&self.ch["gear"][i]["name"].py()))
                .max_by(|&a, &b| n(&r["gear"][a]["total"]).num().partial_cmp(&n(&r["gear"][b]["total"]).num()).unwrap_or(std::cmp::Ordering::Equal));
            match opt { Some(i) => { self.notes.push(format!("Left out {} (nuyen)", self.ch["gear"][i]["name"].py())); self.remove_row(i); } None => break }
        }
        if self.o["convert"].truthy() {
            let r = self.compute();
            let short = -n(&r["nuyen"]["remaining"]).num();
            if short > 0.0 {
                let rate = n(&r.get_or("karma_nuyen_rate", V::Int(2000))).num().max(1.0);
                let k = (short / rate).ceil() as i64;
                if (k as f64) <= n(&r["karma"]["remaining"]).num() { self.ch.set("karma_to_nuyen", k); self.notes.push(format!("{k} Karma turned into nuyen")); }
            }
        }
        if ["Heavy", "Maximize"].contains(&self.o["aug"].s()) { self.augment(); }
        self.trim_ware();
        self.spend_karma();
        self.spend_nuyen();
        self.eyes_sense(true);
        self.vary_grades(true);
    }
    /// the archetype's kind of work, from its skills: combat, stealth, social, tech (each that applies, in skill order)
    fn roles(&self) -> Vec<&'static str> {
        let mut v = vec![];
        for x in self.a["skills"].l().iter().take(4) {
            let r = match x[0].s() {
                "Firearms" | "Close Combat" | "Exotic Weapons" => "combat",
                "Stealth" | "Athletics" => "stealth",
                "Influence" | "Con" => "social",
                "Electronics" | "Cracking" | "Engineering" | "Biotech" | "Piloting" => "tech",
                _ => continue,
            };
            if !v.contains(&r) { v.push(r); }
        }
        v
    }
    /// add one ware or gear row at the highest allowed Rating that keeps everything OK, the money at least `keep` and
    /// the Essence at least `ess_min`; true if added
    fn try_add(&mut self, nm: &str, max_r: i64, keep: f64, ess_min: f64) -> bool {
        if nm == "Cybereyes" { return self.eye_package(keep, ess_min); }
        if nm == "Cyberears" { return self.ear_package(keep, ess_min); }
        if self.redundant_eye(nm) { return false; }
        let g = gear_data(nm);
        if !g.is_dict() || self.ch["gear"].l().iter().any(|x| x["name"].s() == nm) || !self.ware_ok(nm) { return false; }
        let (lo, hi) = (n(&g["rmin"]).int(), n(&g["rmax"]).int());
        let hi = if max_r > 0 { hi.min(max_r) } else { hi };
        let ratings: Vec<i64> = if hi > 0 { (lo.max(1)..=hi).rev().collect() } else { vec![0] };
        let r0 = self.compute();
        let bad0 = r0["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count();
        let fails = |r: &V| -> Vec<String> { r["checks"].l().iter().filter(|c| c[1].s() != "OK" && !c[0].s().starts_with("Nuyen")).map(|c| c[0].py()).collect() };
        let checks0 = fails(&r0);
        let snap = self.ch["gear"].clone();
        let boosts = gives_boost(g);
        let sig0 = aug_sig(&r0);
        // Capacity ware: into a host the character has first (no Essence; with cybereyes / cyberears, eye / ear ware must go
        // there, user's ruling Dec 2026), else on its own
        let ware = rules::WARE_CATS.contains(&g["cat"].s());
        let cap = rules::is_cap_item(g) && ware;
        let range = self.grade_range();
        let grades = if ware { self.grades_to_try() } else { vec!["Standard"] };
        let (left0, ess0) = (n(&r0["nuyen"]["remaining"]).num(), n(&r0["essence"]).num());
        for (gi, gr) in grades.iter().enumerate() {
        let gd = &data().grade[*gr];
        let (gc, ge, ga) = if ware && gd.is_dict() { (n(&gd["cost"]).num(), n(&gd["ess"]).num(), n(&gd["avail"]).int()) } else { (1.0, 1.0, 0) };
        for &r in &ratings {
            if !self.allow.ok(nm, r) { continue; }
            // quick checks before the engine's: the price, the Availability with the grade, the Essence (none in a host)
            if cost_of(nm, r) * gc > left0 - keep + 1e-9 || avail_of(nm, r) + ga > 6 { continue; }
            let ess = (n(&g["ess"]).num() + n(&g["ess_r"]).num() * r as f64) * ge;
            let host_only = cap && gi == 0 && ess > ess0 - ess_min + 1e-9;
            if !cap && ess > ess0 - ess_min + 1e-9 { continue; }
            // in a host: the host's grade (tried once)
            for in_host in if cap && gi == 0 { if host_only { vec![true] } else { vec![true, false] } } else if cap && ess > ess0 - ess_min + 1e-9 { vec![] } else { vec![false] } {
                let mut x = row(nm, r, 1); x.set("_opt", true);
                if ware && *gr != "Standard" { x.set("grade", *gr); }
                self.ch["gear"].push(x);
                if in_host {
                    match self.host_existing(self.ch["gear"].len() - 1, "") {
                        Some(k) => {
                            let hg = (0..self.ch["gear"].len()).find(|&h| h != k && self.ch["gear"][h]["name"].s() == self.ch["gear"][k]["contents"].s()).map(|h| rules::grade_of(&self.ch["gear"][h])).unwrap_or_else(|| "Standard".into());
                            if !range.contains(&hg.as_str()) { self.ch.set("gear", snap.clone()); continue; }
                            self.ch["gear"][k].set("grade", if hg == "Standard" { "".to_string() } else { hg });
                        }
                        None => { self.ch.set("gear", snap.clone()); continue; }
                    }
                }
                let rr = self.compute();
                let bad = rr["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count();
                // ware that only raises attributes / Initiative dice must raise something (an attribute's augmentation tops out at +4)
                if boosts && aug_sig(&rr) == sig0 { self.ch.set("gear", snap.clone()); continue; }
                // nothing newly wrong: no gear row, no creation check (e.g. an adept's power points after the Essence loss)
                if bad <= bad0 && fails(&rr).iter().all(|c| checks0.contains(c)) && n(&rr["nuyen"]["remaining"]).num() >= keep && n(&rr["essence"]).num() >= ess_min - 1e-9 {
                    if boosts { self.trim_ware(); }
                    return true;
                }
                self.ch.set("gear", snap.clone());
            }
        }
        }
        false
    }
    /// the archetype's own ware: a random grade within the range each (with the ware fitted in it). Here only a cheaper grade (used)
    /// or, when Standard isn't allowed, one in the range (the cheapest that's legal at creation and makes nothing worse); the dearer
    /// grades come from spare money later (upgrade_grades), so the gear is bought first. Left out when no allowed grade works (not
    /// what must be included). `all`: every piece of ware outside the range, also the ones bought since (the last pass)
    fn vary_grades(&mut self, all: bool) {
        let range = self.grade_range();
        let mut i = 0;
        while i < self.ch["gear"].len() {
            let it = self.ch["gear"][i].clone();
            if !rules::WARE_CATS.contains(&gear_data(it["name"].s())["cat"].s()) || (rules::is_accessory(&it) && !txt(&it["contents"]).is_empty()) { i += 1; continue; }
            let cur = rules::grade_of(&it);
            if if all { range.contains(&cur.as_str()) } else { it["grade"].truthy() } { i += 1; continue; }
            let r0 = self.compute();
            let bad0 = r0["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count();
            let checks0 = bad_names(&r0);
            let left0 = n(&r0["nuyen"]["remaining"]).num();
            let want = if all { range[0] } else { self.pick_grade() };
            let std_ok = range.contains(&"Standard");
            let mut order = if want == "Used" || !std_ok { vec![want] } else { vec![] };
            if std_ok { order.push("Standard"); }
            for g in &range { if !order.contains(g) { order.push(g); } }
            let before = self.ch["gear"].clone();
            let mut done = false;
            for g in order {
                if g == "Standard" { done = true; break; }
                self.set_grade(i, g);
                let r = self.compute();
                let left = n(&r["nuyen"]["remaining"]).num();
                if r["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() <= bad0 && bad_names(&r).iter().all(|c| checks0.contains(c) || c.starts_with("Nuyen"))
                    && (left >= 0.0 || left >= left0) { done = true; break; }
                self.ch.set("gear", before.clone());
            }
            if !done {
                if it["_forced"].truthy() { self.notes.push(format!("{}: no allowed grade is legal at creation (kept Standard)", it["name"].py())); }
                else { self.notes.push(format!("Left out {}: no allowed grade is legal at creation", it["name"].py())); self.remove_row(i); continue; }
            }
            i += 1;
        }
    }
    /// spare money on better ware grades within the range (the ware fitted in a host changes with it), each while the money stays at
    /// least `keep` and no row's status gets worse; hosts in random order, a random better grade first
    fn upgrade_grades(&mut self, keep: f64) {
        let range = self.grade_range();
        let mut idx: Vec<usize> = (0..self.ch["gear"].len()).collect();
        self.rng.shuffle(&mut idx);
        for i in idx {
            if i >= self.ch["gear"].len() { continue; }
            let it = self.ch["gear"][i].clone();
            if !rules::WARE_CATS.contains(&gear_data(it["name"].s())["cat"].s()) || (rules::is_accessory(&it) && !txt(&it["contents"]).is_empty()) { continue; }
            let cur = GRADES.iter().position(|g| *g == rules::grade_of(&it)).unwrap_or(1);
            let mut better: Vec<&str> = range.iter().copied().filter(|g| GRADES.iter().position(|x| x == g).unwrap() > cur).collect();
            if better.is_empty() { continue; }
            self.rng.shuffle(&mut better);
            let r0 = self.compute();
            let bad0 = r0["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count();
            let before = self.ch["gear"].clone();
            for g in better {
                self.set_grade(i, g);
                let r = self.compute();
                if n(&r["nuyen"]["remaining"]).num() >= keep && r["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() <= bad0 { break; }
                self.ch.set("gear", before.clone());
            }
        }
    }
    /// the eye mods matching the metatype's natural vision (elf / ork low-light, dwarf / troll thermographic): cybereyes replace the
    /// natural eyes, so they need these to see as well as before
    fn natural_vision(&self) -> Vec<&'static str> {
        let m = &data().metatype[self.ch["metatype"].s()];
        let r = if m.is_dict() { m["racial"].py().to_lowercase() } else { String::new() };
        let mut v = vec![];
        if r.contains("low-light") { v.push("Low-light vision (eye)"); }
        if r.contains("thermographic") { v.push("Thermographic vision (eye)"); }
        v
    }
    /// the cybereyes row, if any
    fn cybereyes(&self) -> Option<usize> { self.ch["gear"].l().iter().position(|x| x["name"].s().starts_with("Cybereyes")) }
    /// the rows fitted in a host
    fn fitted_in(&self, host: &str) -> Vec<usize> {
        (0..self.ch["gear"].len()).filter(|&k| rules::is_accessory(&self.ch["gear"][k]) && txt(&self.ch["gear"][k]["contents"]) == host).collect()
    }
    /// vision the character already has naturally, as an implant in the natural eyes (only in cybereyes it replaces what they lose)
    fn redundant_eye(&self, nm: &str) -> bool {
        let nat = self.natural_vision();
        let ll = nm == "Low-light vision (eye)" || nm == "Cat's eyes";
        let th = nm == "Thermographic vision (eye)";
        (ll && nat.contains(&"Low-light vision (eye)") || th && nat.contains(&"Thermographic vision (eye)")) && (nm == "Cat's eyes" || self.cybereyes().is_none())
    }
    /// cybereyes only as a package that makes sense (user's request, Dec 2026: an elf with cybereyes holding only a smartlink pays
    /// more and loses natural low-light vision): a model with room, the mods for the natural vision first, then one to three more;
    /// undone unless the natural vision and at least two mods in all (one beyond the natural vision) are in
    fn eye_package(&mut self, keep: f64, ess_min: f64) -> bool {
        if self.cybereyes().is_some() || !self.ware_ok("Cybereyes 2") { return false; }
        let snap = self.ch["gear"].clone();
        let model = ["Cybereyes 2", "Cybereyes 3", "Cybereyes 4"][self.rng.below(3)];
        if !self.try_add(model, 0, keep, ess_min) { return false; }
        let nat = self.natural_vision();
        let mut extra: Vec<&str> = ["Smartlink (eye)", "Low-light vision (eye)", "Thermographic vision (eye)", "Vision enhancement (eye)",
            "Vision magnification (eye)", "Flare compensation"].into_iter().filter(|x| !nat.contains(x)).collect();
        self.rng.shuffle(&mut extra);
        let want = 1 + self.rng.below(3);
        let mut got = 0;
        let mut ok = true;
        for m in &nat { if !self.try_add(m, 0, keep, ess_min) { ok = false; break; } }
        if ok { for m in extra { if got >= want { break; } if self.try_add(m, 0, keep, ess_min) { got += 1; } } }
        let host = self.ch["gear"][self.cybereyes().unwrap_or(0)]["name"].py();
        if !ok || got == 0 || self.fitted_in(&host).len() < 2 { self.ch.set("gear", snap); return false; }
        true
    }
    /// cyberears the same way: a model with room and at least two mods in it
    fn ear_package(&mut self, keep: f64, ess_min: f64) -> bool {
        if self.ch["gear"].l().iter().any(|x| x["name"].s().starts_with("Cyberears")) || !self.ware_ok("Cyberears 2") { return false; }
        let snap = self.ch["gear"].clone();
        let model = ["Cyberears 2", "Cyberears 3"][self.rng.below(2)];
        if !self.try_add(model, 0, keep, ess_min) { return false; }
        let mut mods = vec!["Audio enhancement (ear)", "Spatial recognizer (ear)", "Damper", "Select sound filter", "Translation ear", "Sound link"];
        self.rng.shuffle(&mut mods);
        let want = 2 + self.rng.below(2);
        let mut got = 0;
        for m in mods { if got >= want { break; } if self.try_add(m, 0, keep, ess_min) { got += 1; } }
        let host = self.ch["gear"].l().iter().find(|x| x["name"].s().starts_with("Cyberears")).map(|x| x["name"].py()).unwrap_or_default();
        if self.fitted_in(&host).len() < 2 { self.ch.set("gear", snap); return false; }
        true
    }
    /// the archetype's own cybereyes (user's request, Dec 2026): kept when they hold two or more mods beyond the natural vision (or
    /// sometimes one), with the natural vision's mods added (a bigger model if they don't fit); otherwise the natural eyes are kept and
    /// the mods become implants of their own (the ones copying natural vision go). `last`: the final check, nothing random
    fn eyes_sense(&mut self, last: bool) {
        let Some(i) = self.cybereyes() else { return };
        if self.ch["gear"][i]["_forced"].truthy() { return; }
        let host = self.ch["gear"][i]["name"].py();
        let nat = self.natural_vision();
        let fitted = self.fitted_in(&host);
        let beyond = fitted.iter().filter(|&&k| !nat.contains(&self.ch["gear"][k]["name"].s())).count();
        let keep_eyes = beyond >= 2 || (beyond == 1 && (last || self.rng.chance(25)));
        let before = self.ch.clone();
        if keep_eyes {
            let missing: Vec<&str> = nat.iter().copied().filter(|m| !fitted.iter().any(|&k| self.ch["gear"][k]["name"].s() == *m)).collect();
            if missing.is_empty() { return; }
            // the natural vision's mods; with no room, the next model up (the mods follow their host's new name)
            let models = ["Cybereyes 2", "Cybereyes 3", "Cybereyes 4"];
            let start = models.iter().position(|m| *m == host).unwrap_or(0);
            for m in &models[start..] {
                self.ch = before.clone();
                if *m != host {
                    self.ch["gear"][i].set("name", *m);
                    for &k in &fitted { self.ch["gear"][k].set("contents", *m); }
                }
                if missing.iter().all(|x| self.try_add(x, 0, 0.0, 0.0)) { self.notes.push(format!("{m}: with {} for the natural vision they replace", missing.join(", "))); return; }
            }
            self.ch = before.clone();
        }
        // the natural eyes: the cybereyes go; their mods become implants of their own, except those copying natural vision
        self.ch["gear"].lm().remove(i);
        let mut k = 0;
        while k < self.ch["gear"].len() {
            let x = &self.ch["gear"][k];
            if rules::is_accessory(x) && txt(&x["contents"]) == host {
                if nat.contains(&x["name"].s()) { self.ch["gear"].lm().remove(k); continue; }
                self.ch["gear"][k].set("contents", "");
            }
            k += 1;
        }
        let r = self.compute();
        if r["gear"].l().iter().any(|x| !status_ok(&x["status"])) && !before["gear"].l().is_empty() {
            let r0 = rules::compute(&before);
            if r["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() > r0["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() { self.ch = before; return; }
        }
        self.notes.push(format!("Natural eyes kept: {host} left out (the eye mods are implants of their own)"));
    }
    /// the extra ware pool: the archetype's kinds of work first, then (with `any`) ware for anyone; each part shuffled
    fn ware_pool(&mut self, any: bool) -> Vec<&'static str> {
        let mut pool: Vec<&'static str> = vec![];
        for r in self.roles() {
            let mut p: Vec<&'static str> = match r { "combat" => AUG_COMBAT.to_vec(), "stealth" => AUG_STEALTH.to_vec(), "social" => AUG_SOCIAL.to_vec(), _ => AUG_TECH.to_vec() };
            self.rng.shuffle(&mut p);
            for x in p { if !pool.contains(&x) { pool.push(x); } }
        }
        if any {
            let mut p = AUG_ANY.to_vec();
            self.rng.shuffle(&mut p);
            for x in p { if !pool.contains(&x) { pool.push(x); } }
        }
        pool
    }
    /// no money on ware that gives nothing (user's request, Dec 2026): an attribute's augmentation tops out at +4 (Core p.36),
    /// Initiative at 5D6, so e.g. Reaction enhancers 4 with Wired reflexes 1 give no more than Reaction enhancers 3. Each piece of
    /// boosting ware goes down to the lowest Rating giving the same attributes and dice, and one giving nothing is left out
    /// (not what must be included, nor a host something is fitted to)
    fn trim_ware(&mut self) {
        let mut i = 0;
        while i < self.ch["gear"].len() {
            let it = self.ch["gear"][i].clone();
            let g = gear_data(it["name"].s());
            if !gives_boost(g) || it["_forced"].truthy() { i += 1; continue; }
            let r0 = self.compute();
            let sig0 = aug_sig(&r0);
            let bad0 = r0["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count();
            let lo = n(&g["rmin"]).int().max(1);
            let mut rt = n(&it["rating"]).int();
            while n(&g["rmax"]).int() > 0 && rt > lo {
                self.ch["gear"][i].set("rating", rt - 1);
                let r = self.compute();
                if aug_sig(&r) != sig0 || r["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() > bad0 { self.ch["gear"][i].set("rating", rt); break; }
                rt -= 1;
            }
            if rt != n(&it["rating"]).int() { self.notes.push(format!("{} lowered to Rating {rt}: more adds nothing (augmentation tops out at +4)", it["name"].py())); }
            let fitted = self.ch["gear"].l().iter().any(|x| rules::is_accessory(x) && txt(&x["contents"]) == it["name"].s());
            if !fitted {
                let before = self.ch.clone();
                self.ch["gear"].lm().remove(i);
                let r = self.compute();
                if aug_sig(&r) == sig0 && r["gear"].l().iter().filter(|x| !status_ok(&x["status"])).count() <= bad0 {
                    self.notes.push(format!("Left out {}: it adds nothing (augmentation tops out at +4)", it["name"].py()));
                    continue;
                }
                self.ch = before;
            }
            i += 1;
        }
    }
    /// heavy augmentation: ware for the archetype's work, then for anyone, down to Essence 1 (or the floor asked for, if higher);
    /// Maximize (user's request, Dec 2026): as much as possible, down to Essence 0.1 (or the floor), a month of the lifestyle
    /// kept, then any other ware the options allow, the most Essence first
    fn augment(&mut self) {
        let max = self.o["aug"].s() == "Maximize";
        let ess_min = n(&self.o["ess_floor"]).num().max(if max { 0.1 } else { 1.0 });
        let pool = self.ware_pool(true);
        // two more months of the lifestyle stay paid for
        let life = { let l = self.ch["lifestyle"].py(); data().data["lifestyles"].l().iter().find(|x| x["name"].py() == l).map(|x| n(&x["cost"]).num()).unwrap_or(0.0) };
        let mut added = vec![];
        let keep = if max { life } else { 2.0 * life };
        for nm in pool.iter() {
            if n(&self.compute()["essence"]).num() < ess_min + 0.1 { break; }
            if !max && self.rng.chance(30) { continue; }          // not every item every time
            if self.try_add(nm, 0, keep, ess_min) { added.push(nm.to_string()); }
        }
        if max {
            // every other ware item, the most Essence first (skipping what the money or Essence left can't pay for at its lowest Rating)
            let mut rest: Vec<(f64, String)> = data().data["gear"].l().iter()
                .filter(|g| rules::AUG_CATS.contains(&g["cat"].s()) && n(&g["ess"]).num() + n(&g["ess_r"]).num() > 0.0 && !pool.contains(&g["name"].s()))
                .map(|g| (n(&g["ess"]).num() + n(&g["ess_r"]).num() * n(&g["rmax"]).num().max(1.0), g["name"].py())).collect();
            rest.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            for (_, nm) in rest {
                let r = self.compute();
                let ess = n(&r["essence"]).num();
                if ess < ess_min + 0.05 { break; }
                let g = gear_data(&nm);
                let lo = n(&g["rmin"]).int().max(if n(&g["rmax"]).int() > 0 { 1 } else { 0 });
                if cost_of(&nm, lo) > n(&r["nuyen"]["remaining"]).num() - keep { continue; }
                if n(&g["ess"]).num() + n(&g["ess_r"]).num() * lo as f64 > ess - ess_min + 1e-9 { continue; }
                if self.try_add(&nm, 0, keep, ess_min) { added.push(nm); }
            }
        }
        if !added.is_empty() { self.notes.push(format!("{} augmentation: added {}", if max { "Maximum" } else { "Heavy" }, added.join(", "))); }
    }
    /// the lifestyle level asked for (or the archetype's) for one month
    fn set_lifestyle(&mut self) {
        let want = self.o["life"].s();
        let life = if want.is_empty() || want == "Fits the archetype" { self.a["life"].py() } else {
            data().data["lifestyles"].l().iter().find(|l| l["name"].s().starts_with(want)).map(|l| l["name"].py()).unwrap_or_else(|| self.a["life"].py())
        };
        self.ch.set("lifestyle", life.as_str());
        self.ch.set("months", 1);
    }
    /// spare Karma (above 5, the most carried into play, Core p.66): skill and / or attribute ranks, cheapest first
    fn spend_karma(&mut self) {
        let how = self.o["karma"].s().to_string();
        if how.starts_with("Positive quality") {
            let r = self.compute();
            let left = n(&r["karma"]["remaining"]).num();
            let mt = self.magic_type();
            let mut pool: Vec<String> = strs(&self.a["pos"]);
            pool.extend(["Guts", "High Pain Tolerance", "Quick Healer", "Analytical Mind", "Toughness"].map(String::from));
            for nm in pool {
                let q = &data().quality[nm.as_str()];
                if !q.is_dict() || self.ch["positive"].l().iter().any(|x| x["name"].s() == nm) || rules::qual_needs_unmet(&nm, &mt).is_some() || data().data["qual_detail"].has(&nm) { continue; }
                if n(&q["karma"]).num() <= left - 5.0 && self.ch["positive"].len() + self.ch["negative"].len() < 6 {
                    self.ch["positive"].push(d! {"name" => nm.as_str(), "detail" => "", "level" => "", "override" => ""});
                    if bad_checks(&self.compute()).iter().any(|c| c.starts_with("Quality") || c.starts_with("Net quality")) { self.ch["positive"].lm().pop(); } else { break; }
                }
            }
        }
        let skills_first = !how.starts_with("Attributes");
        let attrs_too = how != "Skills" && how != "Positive quality, then skills";          // (user's request, Dec 2026: the last option)
        let attrs_only = how == "Attributes";
        for _ in 0..60 {
            let r = self.compute();
            let left = n(&r["karma"]["remaining"]).num();
            if left <= 5.0 { break; }
            let mut cands: Vec<(i64, i64, String, String)> = vec![];          // (cost, order, section, name)
            if !attrs_only {
                let six = n(&r["skills_at_max"]).int() > 0;
                let listed: Vec<String> = self.a["skills"].l().iter().map(|x| x[0].py()).collect();
                for (o_, nm) in data().skills.l().iter().map(|x| x["name"].py()).enumerate() {
                    if !self.skill_ok(&nm) { continue; }
                    let rank = n(&r["skills"][nm.as_str()]["rank"]).int();
                    if rank >= 6 || (rank >= 5 && six) { continue; }
                    let ord = listed.iter().position(|x| *x == nm).map(|p| p as i64).unwrap_or(50 + o_ as i64);
                    if (5 * (rank + 1)) as f64 > left { continue; }
                    if rank == 0 && ord >= 50 && cands.iter().any(|c| c.2 == "skills" && c.1 < 50) { continue; }
                    cands.push((5 * (rank + 1), if skills_first { ord } else { ord + 100 }, "skills".into(), nm));
                }
            }
            if attrs_too || attrs_only {
                let at_max = n(&r["attrs_at_max"]).int() > 0;
                for (o_, a) in data().attrs.iter().enumerate() {
                    let x = &r["attrs"][a.as_str()];
                    let rt = n(&x["rating"]).int();
                    let cap = n(&x["eff_max"]).int() - if at_max { 1 } else { 0 };
                    if rt >= cap { continue; }
                    cands.push((5 * (rt + 1), if skills_first { 100 + o_ as i64 } else { o_ as i64 }, "attributes".into(), a.clone()));
                }
            }
            // affordable, preferring the archetype's order; cheapest among the first few keeps ranks spread
            cands.retain(|c| (c.0 as f64) <= left);
            if cands.is_empty() { break; }
            cands.sort_by_key(|c| (c.1, c.0));
            let pick = cands.iter().take(4).min_by_key(|c| c.0).unwrap().clone();
            let before = self.ch.clone();
            self.inc(&pick.2, &pick.3, "karma");
            let r2 = self.compute();
            if n(&r2["karma"]["remaining"]).num() < 0.0 || bad_checks(&r2).len() > bad_checks(&r).len() { self.ch = before; break; }
        }
    }
    /// spare nuyen (above 5,000¥, the most carried into play, Core p.68): lifestyle months, a better lifestyle or more gear
    fn spend_nuyen(&mut self) {
        let how = self.o["nuyen"].s().to_string();
        if how == "More gear" { self.more_gear(); }
        let max_m = n(&self.o["months"]).int().clamp(1, 12);
        let lifes: Vec<(String, f64)> = data().data["lifestyles"].l().iter().map(|l| (l["name"].py(), n(&l["cost"]).num())).collect();
        let i0 = lifes.iter().position(|l| l.0 == self.ch["lifestyle"].s()).unwrap_or(0);
        // what's left before the lifestyle is paid
        let left = { let mut c = self.ch.clone(); c.set("months", 0); n(&rules::compute(&c)["nuyen"]["remaining"]).num() };
        let fits = |cost: f64, m: i64| { let x = left - cost * m as f64; (0.0..=5000.0).contains(&x) };
        let mut tries: Vec<(usize, i64)> = vec![];
        if how == "Better lifestyle" {
            // the best lifestyle that some months of fit, within the months asked for
            for li in (i0..lifes.len()).rev() { for m in 1..=max_m { tries.push((li, m)); } }
        } else {
            // months of the chosen lifestyle first, then better ones, within the months asked for
            for li in i0..lifes.len() { for m in 1..=max_m { tries.push((li, m)); } }
        }
        // then anything that fits: up to a year, or a cheaper lifestyle when the chosen one can't be paid
        for li in i0..lifes.len() { for m in 1..=12 { tries.push((li, m)); } }
        for li in (0..i0).rev() { for m in 1..=12 { tries.push((li, m)); } }
        if let Some((li, m)) = tries.iter().copied().find(|(li, m)| fits(lifes[*li].1, *m)) {
            self.ch.set("lifestyle", lifes[li].0.as_str());
            self.ch.set("months", m);
            self.use_leftover();
            return;
        }
        // nothing uses it up: the dearest lifestyle / months within the months asked for that's paid for, then the rest on gear,
        // then (still too much) the closest lifestyle up to a year
        let best = |cap_m: i64, left: f64| (0..lifes.len()).flat_map(|li| (1..=cap_m).map(move |m| (li, m)))
            .filter(|(li, m)| left - lifes[*li].1 * *m as f64 >= 0.0 && *li >= i0.min(lifes.len() - 1))
            .min_by(|a, b| (left - lifes[a.0].1 * a.1 as f64).partial_cmp(&(left - lifes[b.0].1 * b.1 as f64)).unwrap_or(std::cmp::Ordering::Equal));
        if left > 5000.0 {
            if how != "More gear" { self.more_gear(); }
            self.spare_gear();
            let left2 = { let mut c = self.ch.clone(); c.set("months", 0); n(&rules::compute(&c)["nuyen"]["remaining"]).num() };
            let pick = tries.iter().copied().find(|(li, m)| { let x = left2 - lifes[*li].1 * *m as f64; (0.0..=5000.0).contains(&x) })
                .or_else(|| best(max_m, left2)).or_else(|| best(12, left2));
            if let Some((li, m)) = pick { self.ch.set("lifestyle", lifes[li].0.as_str()); self.ch.set("months", m); }
        }
        self.use_leftover();
        let over = n(&self.compute()["nuyen"]["remaining"]).num();
        if over > 5000.0 { self.notes.push(format!("{}¥ more than can be carried into play", rules::fmt_num(&V::Float(over - 5000.0)))); }
    }
    /// what's left after the lifestyle (user's request, Dec 2026: often a few thousand nuyen unspent): better ware grades, useful gear,
    /// then medkit supplies and trauma patches, down to at most LEFT_TARGET
    fn use_leftover(&mut self) {
        let left = |g: &mut Self| n(&g.compute()["nuyen"]["remaining"]).num();
        if left(self) <= LEFT_TARGET { return; }
        self.upgrade_grades(0.0);
        let mut spare: Vec<(&str, i64)> = SPARE_GEAR.to_vec();
        self.rng.shuffle(&mut spare);
        for (nm, r) in spare {
            if left(self) <= LEFT_TARGET { break; }
            self.try_add(nm, r, 0.0, 0.0);
        }
        let over = left(self) - LEFT_TARGET;
        if over > 0.0 {
            // trauma patches (500¥) for at most half, medkit supplies (100¥) for the rest (a medkit is bought when there's none)
            let patches = ((over / 2.0) / 500.0).floor() as i64;
            if patches > 0 && self.allow.ok("Trauma patch", 0) { self.add_qty("Trauma patch", patches); }
            if !self.ch["gear"].l().iter().any(|x| x["name"].s() == "Medkit") { self.try_add("Medkit", 6, 0.0, 0.0); }
            let rest = left(self) - LEFT_TARGET;
            let supplies = (rest / 100.0).floor() as i64;
            if supplies > 0 && self.allow.ok("Medkit supplies", 0) { self.add_qty("Medkit supplies", supplies); }
            if left(self) < 0.0 {          // overshot: fewer supply packs
                while left(self) < 0.0 {
                    let Some(x) = self.ch["gear"].lm().iter_mut().find(|x| x["name"].s() == "Medkit supplies") else { break };
                    let q0 = qty1(x); if q0 <= 1 { break; } x.set("qty", q0 - 1);
                }
            }
        }
    }
    /// more of a plain item: its row's quantity, or a new row
    fn add_qty(&mut self, nm: &str, q: i64) {
        if let Some(x) = self.ch["gear"].lm().iter_mut().find(|x| x["name"].s() == nm) { let q0 = qty1(x); x.set("qty", q0 + q); }
        else { let mut x = row(nm, 0, q); x.set("_opt", true); self.ch["gear"].push(x); }
    }
    /// leftover money on useful gear for anyone: ware for the archetype's work first (with augmentation allowed), then SPARE_GEAR,
    /// each only while the money above a month of the lifestyle stays more than 5,000¥
    fn spare_gear(&mut self) {
        self.ch.set("months", 1);
        let keep = 5000.0;
        let mut added = vec![];
        if self.o["aug"].s() != "None" {
            let ess_min = n(&self.o["ess_floor"]).num().max(match self.o["aug"].s() { "Maximize" => 0.1, "Heavy" => 1.0, _ => 3.0 });
            let pool = self.ware_pool(true);
            if self.magic_type() == "Mundane" {
                for nm in pool { if !self.rng.chance(30) && self.try_add(nm, 0, keep, ess_min) { added.push(nm.to_string()); } }
            }
        }
        for (nm, r) in SPARE_GEAR { if self.try_add(nm, r, keep, 0.0) { added.push(nm.to_string()); } }
        if !added.is_empty() { self.notes.push(format!("Spare nuyen: added {}", added.join(", "))); }
    }
    /// spare money on gear of the kind asked for (before the archetype's extras): Augmentation = ware for the archetype's work,
    /// then for anyone (mundanes only: on the Awakened it would cost Magic), down to the augmentation level's Essence; any other
    /// kind = one item from each of its catalog areas in random order, the dearest the money above 5,000¥ pays for, at most 6;
    /// only items whose status is OK (no accessory without a host, no focus on a mundane)
    fn kind_gear(&mut self, kind: &str) {
        let keep = 5000.0;
        let mut added = vec![];
        if kind == "Augmentation" {
            if self.magic_type() != "Mundane" { self.notes.push("Spare nuyen on augmentation: not for the Awakened (it would cost Magic)".into()); return; }
            if self.o["aug"].s() == "None" { self.notes.push("Spare nuyen on augmentation: the augmentation level is None".into()); return; }
            let ess_min = n(&self.o["ess_floor"]).num().max(match self.o["aug"].s() { "Maximize" => 0.1, "Heavy" => 1.0, "Light" => 4.0, _ => 3.0 });
            let pool = self.ware_pool(true);
            for nm in pool { if self.try_add(nm, 0, keep, ess_min) { added.push(nm.to_string()); } }
            if added.is_empty() { self.notes.push(format!("Spare nuyen on augmentation: nothing more fits (Essence at least {ess_min} for this augmentation level)")); }
        } else {
            let mut areas: Vec<&str> = kind_areas(kind).to_vec();
            self.rng.shuffle(&mut areas);
            for area in areas {
                if added.len() >= 6 { break; }
                let left = n(&self.compute()["nuyen"]["remaining"]).num() - keep;
                if left <= 0.0 { break; }
                let mut c: Vec<(f64, String)> = data().data["gear"].l().iter()
                    .filter(|g| g["area"].s() == area && !self.ch["gear"].l().iter().any(|x| x["name"].s() == g["name"].s()))
                    .map(|g| (cost_of(g["name"].s(), n(&g["rmin"]).int()), g["name"].py())).filter(|(c, _)| *c > 0.0 && *c <= left).collect();
                c.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
                for (_, nm) in c.into_iter().take(8) { if self.try_add(&nm, 0, keep, 0.0) { added.push(nm); break; } }
            }
        }
        if !added.is_empty() { self.notes.push(format!("Spare nuyen on {}: added {}", kind.to_lowercase(), added.join(", "))); }
    }
    /// spare money on the archetype's extras, then better ware grades (within the range), each while it leaves money
    fn more_gear(&mut self) {
        let kind = self.o["gear_kind"].s().to_string();
        if !kind.is_empty() && kind != GEAR_KINDS[0] { self.kind_gear(&kind); }
        let extras: Vec<V> = self.a["extras"].l().to_vec();
        for e in extras {
            let Some(nm) = self.pick_name(&e) else { continue };
            if self.ch["gear"].l().iter().any(|x| x["name"].s() == nm) { continue; }
            let left = n(&self.compute()["nuyen"]["remaining"]).num();
            if left - cost_of(&nm, n(&e["r"]).int()) < 5000.0 { continue; }
            let mut x = row(&nm, n(&e["r"]).int(), 1); x.set("_opt", true);
            self.ch["gear"].push(x);
            let r = self.compute();
            if !status_ok(&r["gear"][self.ch["gear"].len() - 1]["status"]) { self.ch["gear"].lm().pop(); }
        }
        self.upgrade_grades(5000.0);
    }
}
