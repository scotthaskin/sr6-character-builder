//! Shadowrun 6E rules engine: port of apps/python-qt/sr6/rules.py (by way of apps/cpp-qt/src/rules.cpp). Same data
//! (shared/sr6data.json), same .sr6 files, same results: tests/compare_python.py checks it against the Python app.
use crate::value::*;
use crate::{d, l};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;

// ---------------------------------------------------------------- data
pub struct Data {
    pub data: V,
    pub attrs: Vec<String>,
    pub all_attrs: Vec<String>,
    pub metatype: V, pub collective: V, pub priority: V, pub skills: V, pub skill: V, pub quality: V, pub spell: V, pub power: V, pub form: V,
    pub martial: V, pub lifestyle: V, pub grade: V, pub gear: V, pub area_tab: V, pub mounts: V,
    vmod_slots: V, vmod_hardpoints: V, vehicles_only: V, extra_hardpoints: V, no_extra_hardpoints: V, small_hardpoint_only: V,
    body_rated: V, rating_max_half_body: V, rating_max_2x_body: V, vmod_exclusive: V, stat_max_9: V, drone_areas_allowed: V,
    host_priced: V, low_price_areas: V, cost_per_rating_body: V, allowed_areas: V, needs_on_drone: V, cost_per_body: V,
    cost_per_armor: V, host_slots: V, no_slots_areas: V, pilot_min_2x: V, cf: V, incompatible: V,
    pub inj_doses: V, pub inj_extra: V,
    pub ids: BTreeMap<String, IdMap>,
}

/// One catalog's permanent ids, UUIDs (builder/catalog_ids.py): saved characters refer to items by name and id
#[derive(Default)]
pub struct IdMap { by_id: BTreeMap<String, String>, by_name: BTreeMap<String, String>, merged: BTreeMap<String, String> }
/// the catalogs whose items carry an id (sr6data.json lists, in the same order as catalog_ids.KINDS)
pub const ID_KINDS: [&str; 6] = ["gear", "qualities", "spells", "powers", "forms", "martial_arts"];
fn id_maps(dat: &V) -> BTreeMap<String, IdMap> {
    let mut out = BTreeMap::new();
    for k in ID_KINDS {
        let mut m = IdMap::default();
        for x in dat[k].l() {
            if !x["id"].is_str() { continue; }
            let id = x["id"].s().to_string();
            m.by_id.entry(id.clone()).or_insert_with(|| x["name"].s().to_string());
            m.by_name.entry(x["name"].s().to_string()).or_insert(id);
        }
        let ci = &dat["catalog_ids"][k];
        if let Some(a) = ci["alias"].d() { for (n, id) in a { m.by_name.entry(n.clone()).or_insert(id.py()); } }
        if let Some(a) = ci["merged"].d() { for (o, id) in a { m.merged.insert(o.clone(), id.py()); } }
        out.insert(k.to_string(), m);
    }
    out
}
/// a catalog item's id (current names only)
pub fn catalog_id(kind: &str, name: &str) -> Option<String> {
    let m = data().ids.get(kind)?;
    let id = m.by_name.get(name)?;
    (m.by_id.get(id).map(|s| s.as_str()) == Some(name)).then(|| id.clone())
}
/// the current name of what a saved (name, id) refers to: by id (following merges), else the name if it's current, else
/// the item an old name now goes by; else the name as saved
pub fn resolve_name(kind: &str, name: &str, id: &V) -> String {
    let Some(m) = data().ids.get(kind) else { return name.to_string(); };
    if id.is_str() && !id.s().is_empty() {
        let mut i = id.s().to_string();
        for _ in 0..16 { match m.merged.get(&i) { Some(j) => i = j.clone(), None => break } }
        if let Some(n) = m.by_id.get(&i) { return n.clone(); }
    }
    m.by_name.get(name).and_then(|i| m.by_id.get(i)).cloned().unwrap_or_else(|| name.to_string())
}

static DATA: OnceLock<Data> = OnceLock::new();
pub fn data() -> &'static Data { DATA.get().expect("rules data not loaded") }
pub fn loaded() -> bool { DATA.get().is_some() }

fn by_name(list: &V, first_wins: bool) -> V {
    let mut out = V::dict();
    for x in list.l() {
        let n = x["name"].s().to_string();
        if !first_wins || !out.has(&n) { out.set(&n, x.clone()); }
    }
    out
}

/// Load shared/sr6data.json (from the given JSON text).
pub fn load_data_text(text: &str) -> Result<(), String> {
    let dat = V::parse(text)?;
    let g = |k: &str, dflt: V| { let v = dat.get(k); if v.is_none() { dflt } else { v.clone() } };
    let attrs: Vec<String> = dat["attrs"].l().iter().map(|a| a.s().to_string()).collect();
    let mut all_attrs = attrs.clone();
    all_attrs.push("Edge".into());
    all_attrs.push("Magic/Resonance".into());
    let mut priority = V::dict();
    for p in dat["priority"].l() { priority.set(p["letter"].s(), p.clone()); }
    let mut lifestyle = V::dict();
    for x in dat["lifestyles"].l() { lifestyle.set(x["name"].s(), x["cost"].clone()); }
    let mut area_tab = V::dict();
    for a in dat["areas"].l() { area_tab.set(a["name"].s(), a["tab"].clone()); }
    let mut incompatible = V::dict();
    for t in dat["incompatible"].l() {
        let a = t[0].s().to_string();
        if !incompatible.has(&a) { incompatible.set(&a, V::list()); }
        incompatible[a.as_str()].push(l![t[1].clone(), t[2].clone()]);
    }
    let d_ = Data {
        attrs, all_attrs,
        metatype: by_name(&dat["metatypes"], false), collective: by_name(&dat["collectives"], false), priority, skills: dat["skills"].clone(), skill: by_name(&dat["skills"], false),
        quality: by_name(&dat["qualities"], true), spell: by_name(&dat["spells"], true), power: by_name(&dat["powers"], true),
        form: by_name(&dat["forms"], true), martial: by_name(&dat["martial_arts"], false), lifestyle, grade: by_name(&dat["grades"], false),
        gear: by_name(&dat["gear"], true), area_tab,
        mounts: g("mounts", V::dict()), vmod_slots: g("vmod_slots", V::dict()), vmod_hardpoints: g("vmod_hardpoints", V::dict()),
        vehicles_only: g("vehicles_only", V::list()), extra_hardpoints: g("extra_hardpoints", V::dict()),
        no_extra_hardpoints: g("no_extra_hardpoints", V::list()), small_hardpoint_only: g("small_hardpoint_only", V::list()),
        body_rated: g("body_rated", V::list()), rating_max_half_body: g("rating_max_half_body", V::list()),
        rating_max_2x_body: g("rating_max_2x_body", V::list()), vmod_exclusive: g("vmod_exclusive", V::dict()),
        stat_max_9: g("stat_max_9", V::dict()), drone_areas_allowed: g("drone_areas_allowed", V::dict()),
        host_priced: g("host_priced", V::dict()), low_price_areas: g("low_price_areas", V::list()),
        cost_per_rating_body: g("cost_per_rating_body", V::dict()), allowed_areas: g("allowed_areas", V::dict()),
        needs_on_drone: g("needs_on_drone", V::dict()), cost_per_body: g("cost_per_body", V::dict()),
        cost_per_armor: g("cost_per_armor", V::dict()), host_slots: g("host_slots", V::dict()), no_slots_areas: g("no_slots_areas", V::dict()),
        pilot_min_2x: g("pilot_min_2x", V::list()),
        cf: g("cf", d! {"seat_factor" => 1.5, "seat_factor_areas" => V::dict(), "extra_areas" => V::dict(), "add" => V::dict(), "use" => V::dict()}),
        incompatible, inj_doses: dat["inj_doses"].clone(), inj_extra: dat["inj_extra"].clone(),
        ids: id_maps(&dat),
        data: dat,
    };
    let _ = DATA.set(d_);
    Ok(())
}

pub const METHODS: [&str; 4] = ["Priority", "Sum-to-Ten", "Point Buy", "Life Path"];          // Life Path: app only (Companion p.31)
pub const PRIO_CATS: [(&str, &str); 5] = [("attributes", "Attributes (points)"), ("metatype", "Metatype (adjustment pts)"),
    ("skills", "Skills (points)"), ("magic", "Magic / Resonance (rating)"), ("resources", "Resources (nuyen)")];
const STT_COST: [(&str, i64); 5] = [("A", 4), ("B", 3), ("C", 2), ("D", 1), ("E", 0)];          // Companion p.27
pub const PB_MAX: [(&str, i64); 4] = [("metatype", 12), ("attributes", 20), ("skills", 20), ("resources", 22)];   // Companion p.28-29
const PB_CP: [(&str, i64); 4] = [("metatype", 4), ("attributes", 2), ("skills", 2), ("resources", 1)];
const PHYSICAL: [&str; 4] = ["Body", "Agility", "Reaction", "Strength"];
const MAGICIANS: [&str; 3] = ["Full Magician", "Aspected Magician", "Mystic Adept"];
const ASTRAL: [&str; 4] = ["Full Magician", "Aspected Magician", "Mystic Adept", "Adept"];
/// an aspected magician's one magical skill is one of these (Core p.65, p.159)
pub const ASPECT_SKILLS: [&str; 3] = ["Sorcery", "Conjuring", "Enchanting"];
pub const ASPECT_MSG: &str = "Aspected magicians have only one of Sorcery, Conjuring, Enchanting";
/// adepts and mystic adepts use the Astral skill only with the Astral Perception power (Core p.93)
pub const ASTRAL_PERC_MSG: &str = "Needs the Astral Perception power";
pub const WARE_CATS: [&str; 4] = ["Cyberware", "Bioware", "Cyberlimb", "Implant Weapon"];          // p.282
const CYBER_CATS: [&str; 3] = ["Cyberware", "Cyberlimb", "Implant Weapon"];                       // Body Shop p.92
pub const AUG_CATS: [&str; 6] = ["Cyberware", "Bioware", "Cyberlimb", "Implant Weapon", "Geneware", "Nanotech"];
const DR_BY_RATING: [&str; 2] = ["Dermal plating", "Orthoskin"];                                 // Core p.287, 293
/// a gear row is worn unless it says it isn't (older files and new rows: worn)
pub fn is_worn(item: &V) -> bool { !matches!(item["worn"], V::Bool(false)) }
/// a weapon listed in the career side panel's Combat box (user's request, Dec 2026): blank / true = listed; the Gear page's
/// "Combat panel" checkbox sets `"combat": false` to leave it out
pub fn in_combat_panel(item: &V) -> bool { !matches!(item["combat"], V::Bool(false)) }
/// the skill a weapon is used with (a compute() gear row; None: not a weapon of its own, e.g. an accessory, ammunition, a grenade):
/// firearms Firearms, throwing weapons and bows Athletics, heavy / vehicle weapons Engineering, melee and implant weapons Close Combat,
/// exotic melee weapons Exotic Weapons (Core p.92-97; as the Roll20 export)
pub fn weapon_skill(x: &V) -> Option<&'static str> {
    if !x["found"].truthy() || !x["on"].is_none() { return None; }
    let (cat, area) = (x["cat"].s(), x["area"].s());
    if cat == "Ranged" {
        if x["ar"].py().starts_with("as ") || area == "Grenades & Explosives" { return None; }
        Some(if area == "Throwing Weapons" || area == "Bows & Crossbows" { "Athletics" } else if area == "Heavy & Vehicle Weapons" { "Engineering" } else { "Firearms" })
    } else if (cat == "Melee" || cat == "Implant Weapon") && x["dv"].truthy() {
        Some(if area == "Exotic Melee Weapons" { "Exotic Weapons" } else { "Close Combat" })
    } else { None }
}
/// the unarmed attack's dice pool (user's request, Dec 2026): Close Combat + Agility, career values once creation is finished (Core p.94,
/// p.105); the hover gives the working and the Unarmed Combat specialization / expertise pools
pub fn unarmed_pool(ch: &V, r: &V) -> (V, String) {
    let fin = ch["career"]["finished"].truthy();
    let (s, cs) = (&r["skills"]["Close Combat"], &r["career"]["skills"]["Close Combat"]);
    let pool = if fin { cs["pool"].clone() } else { s["pool"].clone() };
    let rank = if fin { vmax(&s["eff_rank"], &(&cs["current"] + &s["recorder"] + ia_boost(s["ia"].int(), cs["current"].int()))) } else { s["eff_rank"].clone() };
    let mut how = vec![if rank > 0 { format!("Unarmed attack: Close Combat {} + Agility {} = {} dice", fmt_num(&rank), fmt_num(&(&pool - &rank)), fmt_num(&pool)) }
                       else { format!("Unarmed attack: Close Combat untrained, Agility − 1 = {} dice", fmt_num(&pool)) }];
    let specs: Vec<String> = if fin { cs["specs"].l().iter().map(|x| x.py()).collect() } else if s["rank"] > 0 && s["spec"].truthy() { vec![s["spec"].py()] } else { vec![] };
    if specs.iter().any(|x| x == "Unarmed Combat") { how.push(format!("+2 with your Unarmed Combat specialization: {}", fmt_num(&(&pool + 2)))); }
    if fin && cs["expertise"].s() == "Unarmed Combat" { how.push(format!("+3 with your Unarmed Combat expertise: {}", fmt_num(&(&pool + 3)))); }
    let pen = power_level(ch, "Penetrating Strike");
    how.push(format!("Attack Rating {} (Reaction + Strength, Core p.105{})", fmt_num(&r["derived"]["Attack Rating, unarmed"]),
        if pen > 0 { format!("; + {pen} Penetrating Strike, Street Wyrd p.83") } else { String::new() }));
    let crit = power_level(ch, "Critical Strike");
    if crit > 0 { how.push(format!("Critical Strike {crit}: +{crit} DV (Core p.156)")); }
    if power_level(ch, "Killing Hands") > 0 { how.push("Killing Hands: Physical or Stun damage, your choice; magical, so it hits astral forms (Core p.157)".into()); }
    how.push("Wound modifiers and other situational modifiers aren't added.".into());
    (pool, how.join("\n"))
}
/// the vehicle or drone a weapon is mounted on (user's request, Dec 2026; app only: gear row field `mount` = the vehicle's name, the
/// Gear page's "Mounted on" dropdown): the first vehicle / drone row of that name
pub fn weapon_mount(ch: &V, r: &V, i: usize) -> Option<usize> {
    let m = ch["gear"][i]["mount"].s();
    if m.is_empty() { return None; }
    r["gear"].l().iter().position(|g| g["found"].truthy() && (g["cat"].s() == "Vehicle" || g["cat"].s() == "Drone") && g["name"].s() == m)
}
/// a vehicle / drone row's stat with its mods (Body, Armor, Pilot, Sensor: "With mods" wins over the book value)
pub fn vehicle_stat(r_row: &V, key: &str) -> Option<i64> {
    tok_int(&stat_token(r_row["vstats"].s(), key)).or_else(|| tok_int(&stat_token(data().gear[r_row["name"].s()]["stats"].s(), key)))
}
/// the levels of an adept power the character has (a row without a level counts 1; rows of the same name add up)
pub fn power_level(ch: &V, name: &str) -> i64 {
    if data().power.get(name).is_none() { return 0; }
    ch["magic"]["powers"].l().iter().filter(|p| p["name"].s() == name).map(|p| n(&p["level"]).int().max(1)).sum()
}
/// boosted value at most 1.5 x the attribute, rounded up (Improved Physical Attribute Core p.157, Improved Mental Attribute
/// Street Wyrd p.81; rounding up is our reading, as Improved Ability's): the most those powers may add
pub fn attr_power_cap(rating: i64) -> i64 { if rating <= 0 { 0 } else { (rating + 1) / 2 } }
/// Improved Ability (Core p.158): the boost from `levels` that counts on a skill of rank `rank`: at most 1.5 x the rank (rounded up),
/// none without a rank
pub fn ia_boost(levels: i64, rank: i64) -> i64 { if rank <= 0 { 0 } else { levels.min((rank * 3 + 1) / 2 - rank).max(0) } }
/// adept powers on a weapon's DV and Attack Rating (user's request, Dec 2026), for the side panel: `dv` / `ar` add as they are,
/// Power Throw's `pt_dv` / `pt_ar` at most double the base (Street Wyrd p.83; the caller caps them)
pub struct WeaponPowers { pub dv: i64, pub ar: [i64; 5], pub pt_dv: i64, pub pt_ar: i64, pub lines: Vec<String> }
pub fn weapon_powers(ch: &V, x: &V, skill: &str, mounted: bool) -> WeaponPowers {
    let mut w = WeaponPowers { dv: 0, ar: [0; 5], pt_dv: 0, pt_ar: 0, lines: vec![] };
    if mounted { return w; }          // a weapon on a vehicle isn't wielded
    let lv = |n: &str| power_level(ch, n);
    let melee = x["cat"].s() == "Melee" || x["cat"].s() == "Implant Weapon";
    if lv("Enhanced Accuracy") > 0 { for a in w.ar.iter_mut() { *a += 2; } w.lines.push("Enhanced Accuracy: +2 Attack Rating (Core p.157)".into()); }
    if melee {
        let (c, p) = (lv("Critical Strike"), lv("Penetrating Strike"));
        if c > 0 { w.dv += c; w.lines.push(format!("Critical Strike {c}: +{c} DV (Core p.156)")); }
        if p > 0 { for a in w.ar.iter_mut() { *a += p; } w.lines.push(format!("Penetrating Strike {p}: +{p} Attack Rating (Street Wyrd p.83)")); }
    }
    if x["area"].s() == "Throwing Weapons" {
        let mm = lv("Missile Mastery") > 0;
        if mm { w.dv += 1; for a in w.ar.iter_mut() { *a += 1; } w.lines.push("Missile Mastery: +1 DV and +1 Attack Rating (Street Wyrd p.82)".into()); }
        if lv("Power Throw") > 0 {
            let re = regex::Regex::new(r"\+(\d+) DV, \+(\d+) AR").unwrap();
            let (mut d, mut a) = (0, 0);
            let mut unpicked = false;
            for p in ch["magic"]["powers"].l().iter().filter(|p| p["name"].s() == "Power Throw") {
                match re.captures(p["detail"].s()) { Some(m) => { d += m[1].parse::<i64>().unwrap_or(0); a += m[2].parse::<i64>().unwrap_or(0); } None => unpicked = true }
            }
            if mm { d = d.min(1); a = a.min(2); }
            w.pt_dv = d; w.pt_ar = a;
            w.lines.push(format!("Power Throw: +{d} DV, +{a} Attack Rating, at most double the weapon's own (Street Wyrd p.83){}{}",
                if mm { "; with Missile Mastery at most +1 DV and +2 AR" } else { "" }, if unpicked { "; pick the split of its levels in Detail" } else { "" }));
        }
    }
    if skill == "Firearms" && lv("Nail Driver") > 0 {
        w.ar[0] += 2; w.ar[1] += 2;
        w.lines.push("Nail Driver: +2 Attack Rating and +1 die at Close and Near range (Deadly Arts p.171)".into());
    }
    w
}
/// a DV string with `add` (and Power Throw's `pt`, at most the base) added to each number before P / S ("3P" + 1 = "4P")
pub fn add_dv(dv: &str, add: i64, pt: i64) -> String {
    if add == 0 && pt == 0 { return dv.to_string(); }
    regex::Regex::new(r"(\d+)([PS])").unwrap().replace_all(dv, |c: &regex::Captures| { let b: i64 = c[1].parse().unwrap_or(0); format!("{}{}", b + add + pt.min(b), &c[2]) }).into_owned()
}
/// an adept power's situational bonus (user's request, Jan 2027): shown beside the pools it applies to ("12 w/ Great Leap"), never added
/// to the pools the rules work out. `kind`: "skill" (`target` = skill names split by '|'), "resist" (defending / resisting), "combat",
/// "other"; `edge` = the power gives Edge in a situation (the Actions page's Edge section); `short` = a few words for a table cell,
/// `text` = the whole of it in our own words with the book page
pub struct Sit { pub power: String, pub kind: &'static str, pub target: String, pub edge: bool, pub short: String, pub text: String }
/// the situational adept powers the character has, worked out with its numbers (career values once creation is finished). Read from
/// Core p.156-158, Street Wyrd p.77-84, Deadly Arts p.170-172, Smooth Operations p.111-112, Deus ex Arcana p.168. Powers already
/// applied elsewhere (Combat Sense / Side Step on defense, Lie Detector on Judge Intentions, the weapon powers, Pain Resistance,
/// Multitasking, Sustenance, Mystic Armor, the attribute / ability powers) aren't repeated, except for their situational parts
pub fn situational_powers(ch: &V, r: &V) -> Vec<Sit> {
    let fin = ch["career"]["finished"].truthy();
    let at = |a: &str| if fin && r["career"]["attrs"][a].is_dict() { r["career"]["attrs"][a]["augmented"].int() } else { r["attrs"][a]["augmented"].int() };
    let magic = if r["magic_now"].is_none() { r["magic_after_essence"].int() } else { n(&r["magic_now"]).int() };
    let pool = |s: &str| if fin { r["career"]["skills"][s]["pool"].int() } else { r["skills"][s]["pool"].int() };
    let rank = |s: &str| (pool(s) - at(r["skills"][s]["linked"].s())).max(0);
    let lv = |p: &str| power_level(ch, p);
    let pl = |k: i64| if k == 1 { "" } else { "s" };
    let mut out: Vec<Sit> = vec![];
    let mut add = |power: &str, kind: &'static str, target: &str, edge: bool, short: String, text: String| {
        out.push(Sit { power: power.to_string(), kind, target: target.to_string(), edge, short, text });
    };
    // ---- senses and Perception
    if lv("Enhanced Perception") > 0 {
        add("Enhanced Perception", "skill", "Perception", true, "+1 Edge finding hidden things".into(),
            "Enhanced Perception (Core p.157): 1 Edge when you Observe in Detail, or make a Perception test to find something hidden or overhear what you aren't meant to.".into());
    }
    for p in ch["magic"]["powers"].l().iter().filter(|p| p["name"].s() == "Improved Sense") {
        let sense = p["detail"].py().replace("None", "");
        let s = if sense.trim().is_empty() { "the sense in Detail".to_string() } else { sense.trim().to_lowercase() };
        add("Improved Sense", "skill", "Perception", true, format!("+1 Edge ({s})"),
            format!("Improved Sense (Core p.157): a bonus Edge on a test using {s}, kept only if you spend it on that test; once per sense."));
    }
    if lv("Starlight Sight") > 0 {
        add("Starlight Sight", "skill", "Perception", false, format!("{} in the dark", pool("Perception") + 1),
            format!("Starlight Sight (Deadly Arts p.172): while on (a Minor Action), low-light vision and flare compensation, and +1 die on Perception tests in the dark: {} dice.", pool("Perception") + 1));
    }
    if lv("Linguistics") > 0 {
        add("Linguistics", "skill", "Perception", false, format!("{} understanding a language you know", pool("Perception") + 1),
            format!("Linguistics (Street Wyrd p.81): +1 die on Perception tests to understand a language you're trained in ({} dice); a new language at the basic level after an hour of hearing it, with no Karma.", pool("Perception") + 1));
    }
    if lv("Motion Sense") > 0 {
        let p = rank("Perception") + magic;
        add("Motion Sense", "skill", "Perception", false, format!("{p} sensing motion (3)"),
            format!("Motion Sense (Deadly Arts p.171): Perception + Magic = {p} dice, threshold 3 (against Stealth + Agility if the target is hiding), to sense movement within Magic × 2 = {} m; a target found this way cuts blind-fire penalties by 2. Astral barriers and spells stop it unless you use it as a Major Action.", magic * 2));
    }
    if lv("Bloodhound") > 0 {
        add("Bloodhound", "skill", "Perception|Outdoors", false, format!("sniff out {}, track {}", rank("Perception") + at("Intuition"), rank("Outdoors") + at("Intuition")),
            format!("Bloodhound (Deadly Arts p.170): sniff out danger or people nearby with Perception + Intuition ({} dice), track by scent with Outdoors (Tracking) + Intuition ({} dice), and know people by their smell (a Memory test). −1 die resisting inhaled irritants without a mask.",
                    rank("Perception") + at("Intuition"), rank("Outdoors") + at("Intuition")));
    }
    if lv("Empathic Sense") > 0 {
        add("Empathic Sense", "skill", "Perception", true, format!("read feelings {}", rank("Perception") + at("Intuition")),
            format!("Empathic Sense (Street Wyrd p.80): a Minor Action and Perception + Intuition ({} dice) read a visible target's feelings and health (the Assensing table, those parts only); using what you learn gives 1 Edge on an opposed social test against them.", rank("Perception") + at("Intuition")));
    }
    if lv("Direction Sense") > 0 {
        add("Direction Sense", "skill", "Outdoors", true, "+1 Edge finding the way".into(),
            "Direction Sense (Core p.156): 1 Edge on an Outdoors test about directions, spent on that test.".into());
    }
    // ---- movement
    let gl = lv("Great Leap");
    if gl > 0 {
        let p = rank("Athletics") + at("Strength") + gl;
        add("Great Leap", "skill", "Athletics", false, format!("{p} jumping"),
            format!("Great Leap {gl} (Street Wyrd p.81): after a Minor Action to focus, a Jumping test (Athletics + Strength) gets +{gl} dice = {p}, and each hit carries you 2 m running, 1 m standing, 0.5 m straight up."));
    }
    let da = lv("Dash");
    if da > 0 { add("Dash", "skill", "Athletics", false, format!("+{da} m sprinting"), format!("Dash {da} (Street Wyrd p.79): with a Minor Action to focus, a Sprint goes {da} m further.")); }
    let ff = lv("Freefall");
    if ff > 0 { add("Freefall", "other", "", false, format!("+{} m before falling damage", ff * 3), format!("Freefall {ff} (Street Wyrd p.81): you fall {} m further before working out falling damage (Core p.113).", ff * 3)); }
    // ---- social
    let inf = pool("Influence");
    let cv = lv("Commanding Voice");
    if cv > 0 {
        add("Commanding Voice", "skill", "Influence", false, format!("{} intimidating", inf + cv),
            format!("Commanding Voice {cv} (Street Wyrd p.78): a Major Action; +{cv} dice on an opposed Influence (Intimidation) test you start ({} dice), and a target who loses obeys the order for a moment (in danger, at most {cv} rounds; nothing directly self-harming).", inf + cv));
    }
    let clv = lv("Calming Voice");
    if clv > 0 {
        add("Calming Voice", "skill", "Influence", false, format!("{} calming", inf + clv),
            format!("Calming Voice {clv} (Smooth Operations p.111): a Major Action; +{clv} dice on Influence tests to calm people or defuse a situation ({} dice); Charisma + Influence (3) = {} dice lifts Confused, Frightened, Panicked, Misdirected, Smitten or Suckered from someone.",
                    inf + clv, at("Charisma") + rank("Influence")));
    }
    let at_ = lv("Authoritative Tone");
    if at_ > 0 {
        add("Authoritative Tone", "skill", "Influence", false, format!("{} leading", inf + at_),
            format!("Authoritative Tone {at_} (Smooth Operations p.111): a Major Action; +{at_} dice on Influence (Leadership) tests ({} dice), and those you lead gain the Follower status.", inf + at_));
    }
    if lv("Command Presence") > 0 {
        add("Command Presence", "skill", "Influence", true, format!("{} leading, +1 Edge", inf + 2),
            format!("Command Presence (Deadly Arts p.170): +2 dice and 1 Edge on Influence (Leadership) tests ({} dice); Small Unit Tactics thresholds 2 lower.", inf + 2));
    }
    if lv("Vocal Control") > 0 {
        add("Vocal Control", "skill", "Con|Influence", true, "+1 Edge using your voice".into(),
            "Vocal Control (Core p.158): 1 Edge on a Con or Influence test your voice plays a part in, once per encounter.".into());
    }
    let cc = lv("Cosmetic Control");
    if cc > 0 {
        add("Cosmetic Control", "skill", "Con", false, format!("Edge Boosts −{cc} (acting, disguise, impersonation)"),
            format!("Cosmetic Control {cc} (Street Wyrd p.78-79): Edge Boosts cost {cc} less on Con tests for acting, disguise or impersonation (the gamemaster may allow some Influence tests too)."));
    }
    let fs = lv("Facial Sculpt");
    if fs > 0 {
        add("Facial Sculpt", "skill", "Stealth", false, format!("{} disguised", pool("Stealth") + fs),
            format!("Facial Sculpt {fs} (Smooth Operations p.111): a Major Action, for Magic hours; +{fs} dice on Stealth (Disguise) tests: {} dice.", pool("Stealth") + fs));
    }
    let nf = lv("Nimble Fingers");
    if nf > 0 {
        let more = if nf > 1 { format!(", +{} dice", nf - 1) } else { String::new() };
        add("Nimble Fingers", "skill", "Stealth|Engineering|Con", false, format!("Edge Boosts −1 on fine handwork{more}"),
            format!("Nimble Fingers {nf} (Street Wyrd p.82-83): Edge Boosts cost 1 less on sleight of hand or pickpocketing (Stealth), lockpicking (Engineering) and fine handwork in a performance (Con){}.",
                    if nf > 1 { format!("; +{} dice on them, and {} extra Minor Action{} only for picking up or putting down, reloading, using a simple device and the like", nf - 1, nf - 1, pl(nf - 1)) } else { String::new() }));
    }
    let ae = lv("Animal Empathy");
    if ae > 0 {
        add("Animal Empathy", "other", "", false, format!("Edge Boosts −1 on Charisma tests vs {}critters", if ae >= 2 { "all " } else { "mundane " }),
            format!("Animal Empathy {ae} (Street Wyrd p.77): Edge Boosts cost 1 less on Charisma-based tests against mundane critters{}.", if ae >= 2 { ", and Awakened ones too" } else { "" }));
    }
    if lv("Enthralling Performance") > 0 {
        let p = rank("Con") + magic;
        add("Enthralling Performance", "skill", "Con", false, format!("enthrall {p}"),
            format!("Enthralling Performance (Street Wyrd p.80-81): a Minor Action with a performance; Con (Performance) + Magic = {p} dice by default, the hits added to the audience's Perception thresholds; they stay entranced up to (Charisma + Magic) × net hits = {} × net hits minutes unless shaken out of it.", at("Charisma") + magic));
    }
    let ld = lv("Lie Detector");
    if ld > 0 {
        add("Lie Detector", "other", "", false, format!("+{ld} spotting lies, assensing feelings"),
            format!("Lie Detector {ld} (Smooth Operations p.111): +{ld} on Judge Intentions (already counted there), and on assensing for feelings and tests to tell whether someone is lying."));
    }
    // ---- resisting and defending
    if lv("Kinesics") > 0 {
        let km = lv("Kinesics Mastery");
        add("Kinesics", "resist", "", true, format!("+1 Edge resisting social tests ({} time{} an encounter)", 1 + km, pl(1 + km)),
            format!("Kinesics (Core p.157): 1 Edge when resisting social tests or tests to read your feelings, intentions or honesty; {} time{} an encounter{}.",
                    1 + km, pl(1 + km), if km > 0 { format!(" with Kinesics Mastery {km} (Street Wyrd p.81)") } else { String::new() }));
    }
    if lv("Charismatic Endurance") > 0 {
        let comp = r["derived"]["Composure (WIL+CHA)"].int();
        add("Charismatic Endurance", "resist", "", true, "+1 Edge defending against social tests".into(),
            format!("Charismatic Endurance (Smooth Operations p.111): 1 Edge whenever you defend against an opposed social test, and a Composure (2) test ({comp} dice) shakes off an unwanted social status."));
    }
    let cr = lv("Cool Resolve");
    if cr > 0 { add("Cool Resolve", "resist", "", false, format!("+{cr} resisting Influence and Fear"), format!("Cool Resolve {cr} (Street Wyrd p.78): you may add +{cr} dice when resisting someone else's Influence and when resisting the Fear power.")); }
    let iw = lv("Iron Will");
    if iw > 0 { add("Iron Will", "resist", "", false, format!("+{iw} resisting magical mind control"), format!("Iron Will {iw} (Street Wyrd p.81): +{iw} dice resisting magical mind control or emotional manipulation (spells, critter powers, adept powers).")); }
    let cm = lv("Countermagic");
    if cm > 0 { add("Countermagic", "resist", "", false, format!("+{cm} resisting spells"), format!("Countermagic {cm} (Street Wyrd p.79): a Minor Action; +{cm} dice on tests to resist spells.")); }
    if lv("Spell Resistance") > 0 { add("Spell Resistance", "resist", "", true, "+1 Edge when a spell targets you".into(), "Spell Resistance (Core p.158): 1 Edge whenever a spell targets you.".into()); }
    let ssh = lv("Spell Shroud");
    if ssh > 0 { add("Spell Shroud", "resist", "", false, format!("+{ssh} against Detection spells"), format!("Spell Shroud {ssh} (Street Wyrd p.83): +{ssh} dice on tests against Detection spells.")); }
    let cl = lv("Cloak");
    if cl > 0 { add("Cloak", "resist", "", false, format!("−{cl} to read your aura"), format!("Cloak {cl} (Street Wyrd p.78): tests to read your aura may take −{cl} dice.")); }
    if lv("Missile Parry") > 0 {
        let p = at("Reaction") + at("Intuition") + rank("Close Combat");
        add("Missile Parry", "resist", "", false, format!("Block thrown weapons: {p}"),
            format!("Missile Parry (Street Wyrd p.82): Block (adding Close Combat) works against thrown and projectile weapons, not bullets: Reaction + Intuition + Close Combat = {p} dice before other bonuses; net hits above the weapon's DV let you catch it."));
    }
    if lv("Plague Cloud") > 0 {
        add("Plague Cloud", "resist", "", true, "+1 Edge vs ranged attacks while on".into(),
            "Plague Cloud (Deus ex Arcana p.168): while on (a Minor Action), 1 Edge when a ranged attack targets you, and whoever hits you in melee resists Pollutant damage.".into());
    }
    if lv("Blind Fighting") > 0 { add("Blind Fighting", "combat", "", false, "no vision Edge for melee foes".into(), "Blind Fighting (Street Wyrd p.78): poor vision never gives a close combat opponent Edge against you (ambush and surprise still do).".into()); }
    // ---- combat
    let surprise = at("Reaction") + at("Intuition") + lv("Combat Sense");
    if lv("Danger Sense") > 0 {
        add("Danger Sense", "combat", "", true, format!("Surprise test {surprise} (3), +1 Edge"),
            format!("Danger Sense (Core p.156): 1 Edge before a Surprise test (Reaction + Intuition{} = {surprise} dice, threshold 3, Core p.108).", if lv("Combat Sense") > 0 { " + Combat Sense" } else { "" }));
    } else if lv("Combat Sense") > 0 {
        add("Combat Sense", "combat", "", false, format!("Surprise test {surprise} (3)"),
            format!("Combat Sense {} (Core p.156): its dice also count on Surprise tests: Reaction + Intuition + {} = {surprise} dice, threshold 3 (Core p.108).", lv("Combat Sense"), lv("Combat Sense")));
    }
    let ab = lv("Adrenaline Boost");
    if ab > 0 { add("Adrenaline Boost", "combat", "", false, format!("+{} initiative for {magic} rounds", ab * 2), format!("Adrenaline Boost {ab} (Core p.156): a Minor Action; +{} initiative score for Magic ({magic}) combat rounds, then drain {ab}.", ab * 2)); }
    if lv("Air Dance") > 0 {
        let g = n(&ch["initiation"]).int();
        add("Air Dance", "combat", "", false, format!("+1 Minor per {} initiative ahead", (10 - g).max(1)),
            format!("Air Dance (Street Wyrd p.77): at the start of a round, +1 Minor Action for every {} points of initiative (10 − your initiate grade) you're ahead of the fastest opponent.", (10 - g).max(1)));
    }
    if lv("Quick Strike") > 0 { add("Quick Strike", "combat", "", false, "may act first".into(), "Quick Strike (Street Wyrd p.83): after rolling initiative you may act first that round instead (your score and actions are unchanged); two with it go by their initiative.".into()); }
    let ct = lv("Counterstrike");
    if ct > 0 {
        add("Counterstrike", "skill", "Close Combat", false, format!("+{ct} + Block's net hits after a Block"),
            format!("Counterstrike {ct} (Street Wyrd p.79): on your first turn after blocking a close combat attack, a Minor Action adds {ct} dice plus the Block's net hits to your next close combat attack on that attacker."));
    }
    if lv("Maneuver") > 0 {
        let p = rank("Close Combat") + at("Intuition");
        add("Maneuver", "skill", "Close Combat", false, format!("outmaneuver {p} vs Intuition"),
            format!("Maneuver (Street Wyrd p.82): a Major Action; Close Combat + Intuition = {p} dice against the opponent's Intuition; net hits become bonus dice on your next attack on them or your next defense against them, until the end of the next round."));
    }
    let bk = lv("Berserk");
    if bk > 0 { add("Berserk", "combat", "", false, format!("+{bk} Physical, −{bk} Mental for {} rounds", bk * 2),
        format!("Berserk {bk} (Street Wyrd p.77-78): a Minor Action; for {} rounds +{bk} to every Physical attribute (within the +4), −{bk} to every Mental one (not below 1), {bk} box{} of damage ignored for wound modifiers; you must attack; drain {} at the end.", bk * 2, if bk == 1 { "" } else { "es" }, bk * 2)); }
    if lv("Distance Strike") > 0 { add("Distance Strike", "combat", "", false, format!("unarmed attacks up to {magic} m"), format!("Distance Strike (Street Wyrd p.79): your unarmed attacks reach up to Magic ({magic}) metres, with their usual DV and Attack Rating; the target may defend as against melee or ranged.")); }
    let dg = lv("Distance Grasp");
    if dg > 0 { add("Distance Grasp", "other", "", false, format!("Strength {dg}, {} m", dg * magic), format!("Distance Grasp {dg} (Street Wyrd p.79): a Minor Action; handle things up to {} m away (levels × Magic) with Strength {dg}; no attacks.", dg * magic)); }
    if lv("Aid Sorcery") > 0 { let l = lv("Aid Sorcery"); add("Aid Sorcery", "other", "", false, format!("+{l} Sorcery dice to a caster you touch"), format!("Aid Sorcery {l} (Street Wyrd p.77): a Major Action, then a Minor each round to keep it; a spellcaster you touch adds {l} dice to Sorcery tests, and you resist {l} Stun drain each time.")); }
    // ---- rolls of the power itself
    for p in ch["magic"]["powers"].l().iter().filter(|p| p["name"].s() == "Attribute Boost (Attribute)" || p["name"].s() == "Attribute Boost: Mental") {
        let l = n(&p["level"]).int().max(1);
        let a = p["detail"].py().replace("None", "");
        let a = if a.trim().is_empty() { "the attribute in Detail".to_string() } else { a.trim().to_string() };
        let page = if p["name"].s() == "Attribute Boost: Mental" { "Street Wyrd p.77" } else { "Core p.156" };
        add(p["name"].s(), "combat", "", false, format!("Magic + {l} = {} to boost {a}", magic + l),
            format!("{} {l} ({page}): a Major Action; roll Magic + {l} = {} dice; each hit adds 1 to {a} for dice pools only (within the +4), for net hits rounds, then drain {l}.", p["name"].s(), magic + l));
    }
    if lv("Fortitude") > 0 { let p = at("Willpower") + magic; add("Fortitude", "other", "", false, format!("Willpower + Magic {p}"), format!("Fortitude (Deadly Arts p.170): a Minor Action and Willpower + Magic = {p} dice (threshold: the cause's net hits; a glitch fails) shake off Chilled, Confused, Dazed, Fatigued, Frightened, Immobilized, Nauseated, Panicked or Stilled.")); }
    if lv("Empathic Healing") > 0 { let p = magic + at("Willpower"); add("Empathic Healing", "other", "", false, format!("Magic + Willpower {p}"), format!("Empathic Healing (Street Wyrd p.80): touch and Magic + Willpower = {p} dice (threshold 5 − the target's Essence); each hit moves a box of Physical damage from them to you, one box per Major Action.")); }
    if lv("Pain Relief") > 0 { let p = at("Agility") + magic; add("Pain Relief", "other", "", false, format!("Agility + Magic {p}"), format!("Pain Relief (Street Wyrd p.83): a Major Action; Agility + Magic = {p} dice; each hit lets the target ignore a box of Stun for wound modifiers for Magic hours (or undoes Nerve Strike).")); }
    if lv("Sharp Tongue") > 0 { let p = at("Charisma") + magic; add("Sharp Tongue", "other", "", false, format!("Charisma + Magic {p}"), format!("Sharp Tongue (Smooth Operations p.111): a Major Action; Charisma + Magic = {p} dice against Intuition + Willpower; net hits are unresisted Stun damage (or Dazed, with net hits of at least their Willpower).")); }
    if lv("Pheromone Control") > 0 { let p = at("Charisma") + magic; add("Pheromone Control", "other", "", false, format!("Charisma + Magic {p}"), format!("Pheromone Control (Smooth Operations p.111): a Major Action; Charisma + Magic = {p} dice against Charisma + Willpower to give the chosen social status (net hits its level).")); }
    if lv("Three-Dimensional Memory") > 0 {
        let p = (at("Logic") + at("Intuition")).max(magic + at("Intuition")).max(at("Logic") + magic);
        add("Three-Dimensional Memory", "other", "", false, format!("Memory {p}"), format!("Three-Dimensional Memory (Street Wyrd p.84): remembering a place you studied (a Major Action or more), Magic may replace Logic or Intuition in the Memory test: {p} dice; threshold 1 within a day, 2 a week, 3 a month, 4 longer."));
    }
    let rh = lv("Rapid Healing");
    if rh > 0 { add("Rapid Healing", "other", "", false, format!("+{rh} hit{} on healing you", pl(rh)), format!("Rapid Healing {rh} (Core p.158): Healing tests on you get +{rh} hit{}.", pl(rh))); }
    let mo = lv("Momentum");
    if mo > 0 { add("Momentum", "other", "", false, format!("extended tests: {mo} step{} of the penalty ignored", pl(mo)), format!("Momentum {mo} (Street Wyrd p.82): in an extended test the −1 per interval starts {mo} interval{} later.", pl(mo))); }
    if lv("Stillness") > 0 { add("Stillness", "skill", "Stealth", false, "searchers −2 while you keep still".into(), format!("Stillness (Deadly Arts p.172): a Minor Action; while you keep completely still (up to Magic × 2 = {} hours) motion, bio and noise sensors miss you, Perception + Intuition to find you takes −2 dice and detection spells −1; astral means still work.", magic * 2)); }
    if lv("Traceless Walk") > 0 { add("Traceless Walk", "skill", "Stealth", false, "no tracks; trackers can't use Edge".into(), "Traceless Walk (Core p.158): you leave no tracks and set off no leg-triggered traps; Hearing tests to hear you and Outdoors tests to track you can't gain or spend Edge.".into()); }
    out
}
/// the situational notes of the adept powers for one skill (Skills page Augmented by): "Great Leap: 12 jumping"
pub fn situational_for_skill(sits: &[Sit], skill: &str) -> Vec<String> {
    sits.iter().filter(|s| s.kind == "skill" && s.target.split('|').any(|t| t == skill)).map(|s| format!("{}: {}", s.power, s.short)).collect()
}
/// a weapon's situational adept powers (user's request, Jan 2027): (power, dice it adds, what it gives in our words) for the side panel;
/// Hip Shooter on pistols (a holstered pistol: our reading, any pistol), Knife Fighter on blades (not implant weapons), Long Gunner on weapons
/// reaching Far and Extreme (not vehicle-mounted), Nail Driver's die at Close / Near (its AR is in the AR column), Counterstrike on melee
pub fn weapon_situational(ch: &V, x: &V, skill: &str, mounted: bool, pool: i64) -> Vec<(String, i64, String)> {
    let mut out = vec![];
    if mounted { return out; }
    let lv = |p: &str| power_level(ch, p);
    let area = x["area"].s();
    let ar: Vec<String> = x["ar"].py().split('/').map(|s| s.trim().to_string()).collect();
    let reaches = |k: usize| ar.get(k).map(|v| !(v.is_empty() || v == "—" || v == "-")).unwrap_or(false);
    let (hs, kf, lg) = (lv("Hip Shooter"), lv("Knife Fighter"), lv("Long Gunner"));
    if hs > 0 && area.contains("Pistol") {
        out.push(("Hip Shooter".into(), hs, format!("Hip Shooter {hs} (Deadly Arts p.170): drawn from a holster, +2 Attack Rating at Close and Near, and +{hs} dice on the first attack after a successful Quick Draw ({} dice); not while grappled.", pool + hs)));
    }
    if kf > 0 && area == "Blades" && x["cat"].s() == "Melee" {
        out.push(("Knife Fighter".into(), kf, format!("Knife Fighter {kf} (Deadly Arts p.170-171): drawn from a sheath, +3 Attack Rating at Close, and +{kf} dice on the first attack after a successful Quick Draw ({} dice); not while grappled.", pool + kf)));
    }
    if lg > 0 && x["cat"].s() == "Ranged" && reaches(3) && reaches(4) {
        out.push(("Long Gunner".into(), lg, format!("Long Gunner {lg} (Deadly Arts p.171): a Minor Action; +2 Attack Rating at Far and Extreme, and +{lg} dice on the first attack in an engagement ({} dice).", pool + lg)));
    }
    if skill == "Firearms" && lv("Nail Driver") > 0 {
        out.push(("Nail Driver".into(), 1, format!("Nail Driver (Deadly Arts p.171): +1 die at Close and Near range ({} dice; its +2 Attack Rating is in the AR column).", pool + 1)));
    }
    let ct = lv("Counterstrike");
    if ct > 0 && (skill == "Close Combat" || skill == "Exotic Weapons") {
        out.push(("Counterstrike".into(), ct, format!("Counterstrike {ct} (Street Wyrd p.79): after a successful Block, a Minor Action on your next turn adds {ct} dice plus the Block's net hits to your next attack on that attacker ({}+ dice).", pool + ct)));
    }
    out
}
/// rounds in one pack of ammunition (user's request, Dec 2026): the "Ammo: … (10 rounds)" / "(10)" items, bought by the pack
pub fn rounds_per_pack(name: &str) -> Option<i64> {
    if !name.starts_with("Ammo:") { return None; }
    regex::Regex::new(r"\((\d+)( rounds)?\)\s*$").unwrap().captures(name).and_then(|c| c[1].parse().ok())
}
/// an ammunition row's rounds left and the most it can hold (packs x rounds per pack): row field `rounds`, blank = all of them
/// (app only: the spreadsheet doesn't track it)
pub fn rounds_left(x: &V) -> Option<(i64, i64)> {
    let per = rounds_per_pack(x["name"].s())?;
    let max = n(&x["qty"]).int().max(1) * per;
    Some((if x["rounds"].blank() { max } else { n(&x["rounds"]).int().clamp(0, max) }, max))
}
/// the weapons for the career side panel's Combat box: {row, name, skill, pool, how} for each weapon row listed there; the pool is the
/// skill's (career values once creation is finished): rank + linked attribute, untrained attribute − 1 (Core p.92)
pub fn weapon_pools(ch: &V, r: &V) -> Vec<V> {
    let fin = ch["career"]["finished"].truthy();
    let mut out = vec![];
    for (i, x) in r["gear"].l().iter().enumerate() {
        let Some(mut sk) = weapon_skill(x) else { continue };
        if !in_combat_panel(&ch["gear"][i]) { continue; }
        // a weapon mounted on a vehicle or drone: Engineering + Logic (Core p.200; also Core p.105)
        let host = if x["cat"].s() == "Ranged" { weapon_mount(ch, r, i) } else { None };
        if host.is_some() { sk = "Engineering"; }
        let s = &r["skills"][sk];
        let cs = &r["career"]["skills"][sk];
        let pool = if fin { cs["pool"].clone() } else { s["pool"].clone() };
        let rank = if fin { vmax(&s["eff_rank"], &(&cs["current"] + &s["recorder"] + ia_boost(s["ia"].int(), cs["current"].int()))) } else { s["eff_rank"].clone() };
        let linked = s["linked"].py();
        let mut how = vec![if rank > 0 { format!("{sk} {} + {linked} {} = {} dice", fmt_num(&rank), fmt_num(&(&pool - &rank)), fmt_num(&pool)) }
                           else if s["untrained"].truthy() { format!("{sk} untrained: {linked} − 1 = {} dice", fmt_num(&pool)) }
                           else { format!("{sk}: no rank, and it can't be used untrained (Core p.92): 0 dice") }];
        let (spec, expert) = if fin { (cs["spec"].py(), cs["expertise"].py()) } else { (if s["rank"] > 0 { s["spec"].py() } else { String::new() }, String::new()) };
        let spec = spec.replace("None", "");
        if !spec.is_empty() { how.push(format!("+2 with your specialization ({spec}) when it applies: {}", fmt_num(&(&pool + 2)))); }
        if !expert.is_empty() && expert != "None" { how.push(format!("+3 with your expertise ({expert}) when it applies: {}", fmt_num(&(&pool + 3)))); }
        let wp = weapon_powers(ch, x, sk, host.is_some());
        let dv = add_dv(&x["dv"].py().replace("None", ""), wp.dv, wp.pt_dv);
        let ar = x["ar"].py().replace("None", "");
        if !dv.is_empty() || !ar.is_empty() { how.push(format!("DV {dv} · Attack Rating {ar}{}", if wp.lines.is_empty() { "" } else { " (book; with the adept powers in the AR column)" })); }
        how.extend(wp.lines.iter().cloned());
        let mut drone_pool = V::None;
        if let Some(h) = host {
            let hr = &r["gear"][h];
            how.insert(0, format!("Mounted on {}: fired with Engineering + Logic (Core p.200); Speed Interval penalties apply", hr["name"].py()));
            if hr["cat"].s() == "Drone" {          // the drone's autopilot: [Weapon] Targeting autosoft + Sensor, or Sensor − 1 (Core p.201)
                let sensor = vehicle_stat(hr, "Sensor").unwrap_or(0);
                let soft = (0..ch["gear"].len()).filter(|&k| ch["gear"][k]["name"].s() == "Autosoft" && ch["gear"][k]["contents"].s() == hr["name"].s())
                    .map(|k| n(&ch["gear"][k]["rating"]).int()).max();
                let p = match soft { Some(a) => a + sensor, None => (sensor - 1).max(0) };
                how.push(match soft {
                    Some(a) => format!("Drone autopilot: Targeting autosoft {a} + Sensor {sensor} = {p} dice (Core p.201; the autosoft must be for this weapon)"),
                    None => format!("Drone autopilot: no autosoft on it, Sensor {sensor} − 1 = {p} dice (Core p.201)"),
                });
                drone_pool = V::Int(p);
            }
        }
        how.push("Wound modifiers, smartlinks and other situational modifiers aren't added.".into());
        let label = ch["gear"][i]["label"].py().replace("None", "");
        let mut name = if label.is_empty() { x["name"].py() } else { format!("{} ({label})", x["name"].py()) };
        if let Some(h) = host { name = format!("{name} (on {})", r["gear"][h]["name"].py()); }
        out.push(d! {"row" => i as i64, "name" => name, "skill" => sk, "pool" => pool, "drone_pool" => drone_pool, "ar" => ar.as_str(), "dv" => dv.as_str(),
            "ar_add" => V::List(wp.ar.iter().map(|&a| V::Int(a)).collect()), "pt_ar" => wp.pt_ar, "how" => how.join("\n")});
    }
    out
}
pub const CUMULATIVE_ARMOR: [&str; 2] = ["Securetech AAS", "SecureTech Invisi-Shield Armor"];    // Firing Squad p.49-50
pub const KNOWLEDGE_TYPES: [&str; 5] = ["Knowledge", "Language", "Language (Specialist)", "Language (Expert)", "Native Language"];
const KNOWLEDGE_PICKS: [(&str, i64); 4] = [("Knowledge", 1), ("Language", 1), ("Language (Specialist)", 2), ("Language (Expert)", 3)];
pub const TRADITIONS: [&str; 4] = ["Hermetic (Logic)", "Shamanic (Charisma)", "Unified Magic Theory (Charisma)", "Unified Magic Theory (Logic)"];
const ASTRAL_TALENTS: [&str; 3] = ["Astral Sensitive", "Astral Explorer", "Astral Spark"];      // Deus ex Arcana p.116
pub const PERSONAL_FIELDS: [(&str, &str); 5] = [("real_name", "Real name"), ("gender", "Gender"), ("age", "Age"), ("size", "Size (height)"), ("weight", "Weight")];
pub const TH_MAX: i64 = 99;          // transhumanism has no maximum in the book (Companion p.146); only a box limit
const VMOD_CATS: [&str; 3] = ["Chassis", "Powertrain", "Electronic"];
pub const GO_ATTR: &str = "Genetic Optimization (attribute)";
pub const GO_SKILL: &str = "Genetic Optimization (skill)";
pub const DASH: &str = "—";

fn has(l: &[&str], x: &str) -> bool { l.contains(&x) }
fn strs(v: &V) -> Vec<String> { v.l().iter().map(|x| x.py()).collect() }

/// Body Shop p.44-45: custom fitting goes on a full arm, full leg or torso cyberlimb (Core p.289), never used grade, and
/// costs 7,000¥ per point of the user's unaugmented Strength and Agility above 2
pub const CUSTOM_FIT: &str = "Custom fitted cyberlimb";
pub const CUSTOM_FIT_HOSTS: [&str; 6] = ["Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Leg (obvious)",
                                         "Cyberlimb: Leg (synthetic)", "Cyberlimb: Torso (obvious)", "Cyberlimb: Torso (synthetic)"];
/// Core p.245: ware with a Capacity cost in brackets ([2], [Rating], [Rating x 2]; Bulk modification: +Rating, Body Shop
/// p.44) can sit in a cyberlimb, cybereyes, cyberears or other ware with a Capacity: then it uses Capacity, not Essence
pub const CAPACITY: &str = "Capacity";
/// armor modifications fitted into armor's Capacity (Core p.266): their own kind, so they only go into armor
pub const ARMOR_CAP: &str = "Armor capacity";
const ARMOR_CATS: [&str; 2] = ["Armor", "Armor Accessory"];
/// vision / audio enhancements fitted into worn optics and audio gear (Core p.274-276)
pub const SENSOR_CAP: &str = "Sensor capacity";
/// commlink upgrades and hacks on a commlink (Hack & Slash p.43-44)
pub const COMM_MOD: &str = "Commlink mod";
/// an agent program (Hack & Slash p.60; user's request, Dec 2026) runs on a cyberdeck (or a custom deck's Core) or on a commlink
/// hacked into an Agent Box (contents = the deck / commlink); an agent without contents is just owned
pub const AGENT: &str = "Agent";
/// programs (user's request, Dec 2026) run in a program slot of a cyberdeck, RCC, vehicle or drone (contents = the host; none = just owned)
pub const PROGRAM: &str = "Program";
/// skillsofts run on a skilljack (contents = "Skilljack"; none = just stored), Core p.284
pub const SKILLSOFT: &str = "Skillsoft";
pub const SKILLSOFTS: [&str; 3] = ["Activesoft", "Knowsoft", "Linguasoft"];
/// a device inside the implant made for it (user's request, Dec 2026): a commlink in a commlink implant, a cyberdeck in a
/// cyberdeck implant (Core p.283-284), an RCC in RCC headware (Double Clutch p.145), a medkit in a built-in medkit (Body Shop
/// p.44); the implant's price adds the device's, bought as its own row (contents = the implant; none = just carried). An
/// implant holds one device and needs one. (kind, implant, device word)
pub const IMPLANTS: [(&str, &str, &str); 4] = [("Implanted commlink", "Commlink implant", "commlink"), ("Implanted cyberdeck", "Cyberdeck implant", "cyberdeck"),
    ("Implanted RCC", "RCC headware", "RCC"), ("Built-in medkit", "Built-in medkit", "medkit")];
/// the implant kind of a device item, if it is one
pub fn implant_kind(name: &str) -> Option<&'static str> {
    let g = &data().gear[name];
    if !g.is_dict() { return None; }
    let k = match g["cat"].s() {
        "Commlink" => 0,
        "Cyberdeck" if name == "Core" || comm_stats(g).0 > 0 => 1,
        _ if name.starts_with("RCC: ") => 2,
        _ if name == "Medkit" => 3,
        _ => return None,
    };
    Some(IMPLANTS[k].0)
}
fn implant_of(kind: &str) -> Option<&'static (&'static str, &'static str, &'static str)> { IMPLANTS.iter().find(|x| x.0 == kind) }
pub const AUTOSOFT_HOST: &str = "Cyberprogram: Autosoft Host";
/// Core's generic programs and autosofts, and Hack & Slash's named cyberprograms (p.57-59, "Cyberprogram: ...")
pub fn is_program(name: &str) -> bool { ["Cyberprogram, basic", "Cyberprogram, hacking", "Autosoft"].contains(&name) || name.starts_with("Cyberprogram: ") }
/// the number after `key` in a stats text (up to `max` digits, as the sheet reads it)
fn num_after(st: &str, key: &str, max: usize) -> Option<i64> {
    let i = st.find(key)? + key.len();
    let d: String = st[i..].chars().take(max).take_while(|c| c.is_ascii_digit()).collect();
    d.parse().ok()
}
/// a host of programs (Core p.197, p.201; Hack & Slash p.35-38): a cyberdeck (Device Rating above 0, or a custom deck's Core),
/// an RCC (its Data Processing), a vehicle or drone with a Pilot
fn is_program_host(item: &V) -> bool {
    let g = &data().gear[item["name"].s()];
    match g["cat"].s() {
        "Cyberdeck" => agent_host_dr(item).is_some(),
        "Vehicle" | "Drone" => tok_int(&stat_token(g["stats"].s(), "Pilot")).is_some(),
        _ => item["name"].s().starts_with("RCC: ") && num_after(g["stats"].s(), "Data Processing ", 1).is_some(),
    }
}
fn qty1(x: &V) -> i64 { if x["qty"].blank() { 1 } else { n(&x["qty"]).int() } }
/// host row j's program slots: a deck's Programs (a custom deck's Core: its Rating + the internal / dedicated program slots),
/// an RCC's Data Processing, a vehicle / drone's Pilot (with Improved Pilot) / 2 rounded up
fn program_slots(ch: &V, on: &BTreeMap<usize, usize>, j: usize) -> i64 {
    let gear = ch["gear"].l();
    let h = &gear[j];
    let g = &data().gear[h["name"].s()];
    let st = g["stats"].s();
    match g["cat"].s() {
        "Cyberdeck" if h["name"].s() == "Core" => n(&h["rating"]).int()
            + gear.iter().filter(|x| ["Internal Program Slot", "Dedicated Program Slot"].contains(&x["name"].s())).map(qty1).sum::<i64>(),
        "Cyberdeck" => num_after(st, "Programs ", 2).or_else(|| num_after(st, "Active Program ", 2)).unwrap_or(0),
        "Vehicle" | "Drone" => {
            let p = tok_int(&stat_token(st, "Pilot")).unwrap_or(0)
                + on.iter().filter(|(&k, &hh)| hh == j && gear[k]["name"].s() == "Improved Pilot").map(|(&k, _)| n(&gear[k]["rating"]).int()).sum::<i64>();
            (p + 1).div_euclid(2)
        }
        _ => num_after(st, "Data Processing ", 1).unwrap_or(0),
    }
}
/// the program slots used on host row j (programs and agents, by quantity)
fn program_used(ch: &V, on: &BTreeMap<usize, usize>, j: usize) -> i64 {
    let gear = ch["gear"].l();
    on.iter().filter(|(&k, &h)| h == j && (is_program(gear[k]["name"].s()) || gear[k]["name"].s() == AGENT)).map(|(&k, _)| qty1(&gear[k])).sum()
}
fn slots_msg(ch: &V, on: &BTreeMap<usize, usize>, i: usize) -> Option<String> {
    let j = *on.get(&i)?;
    let (u, s) = (program_used(ch, on, j), program_slots(ch, on, j));
    (u > s).then(|| format!("Not enough program slots in {} ({u} of {s} used)", ch["gear"][i]["contents"].py()))
}
/// a program on its host: an autosoft on a deck needs an Autosoft Host there (Hack & Slash p.57); enough program slots
fn program_check(ch: &V, on: &BTreeMap<usize, usize>, i: usize) -> Option<String> {
    let gear = ch["gear"].l();
    let j = *on.get(&i)?;
    let contents = gear[i]["contents"].py();
    if gear[i]["name"].s() == "Autosoft" && data().gear[gear[j]["name"].s()]["cat"].s() == "Cyberdeck"
        && !on.iter().any(|(&k, &h)| h == j && gear[k]["name"].s() == AUTOSOFT_HOST) {
        return Some(format!("Run an Autosoft Host on {contents} first (Hack & Slash p.57)"));
    }
    slots_msg(ch, on, i)
}
/// a skillsoft on its skilljack (Core p.284): Rating at most the jack's; all of them at most its Rating x 4 (wireless; x 2 without);
/// a knowsoft has no Rating and counts 1 (our choice)
fn skillsoft_check(ch: &V, on: &BTreeMap<usize, usize>, i: usize, rating: &V) -> Option<String> {
    let gear = ch["gear"].l();
    let j = *on.get(&i)?;
    let contents = gear[i]["contents"].py();
    let jr = n(&gear[j]["rating"]).int();
    if gear[i]["name"].s() != "Knowsoft" && n(rating).int() > jr { return Some(format!("Rating at most {jr} (the skilljack's Rating)")); }
    let tot: i64 = on.iter().filter(|(&k, &h)| h == j && SKILLSOFTS.contains(&gear[k]["name"].s()))
        .map(|(&k, _)| (if gear[k]["name"].s() == "Knowsoft" { 1 } else { n(&gear[k]["rating"]).int() }) * qty1(&gear[k])).sum();
    (tot > 4 * jr).then(|| format!("Skillsofts on {contents}: Rating {tot}, at most {} (skilljack Rating x 4 with its wireless bonus, x 2 without)", 4 * jr))
}
/// a vehicle or drone designed from scratch (Double Clutch "Build Your Dream", p.147-157): its gear row carries the design
/// (`design`, a ShadowrunBAV `Design`), and ShadowrunBAV's rules (`bav_core`) work out its price, Availability and stats.
/// The spreadsheet can't, so there the item is a 0¥ placeholder: the app and the sheet differ on purpose for designed vehicles.
pub const DESIGNED: &str = "Designed vehicle";

/// a design (as the gear row stores it) worked out by ShadowrunBAV
pub fn evaluate_design(design: &V) -> Result<bav_core::Report, String> {
    let js: serde_json::Value = serde_json::from_str(&design.to_json(None)).map_err(|e| e.to_string())?;
    let d: bav_core::Design = serde_json::from_value(js).map_err(|e| e.to_string())?;
    bav_core::evaluate(&d, bav_core::Catalog::builtin())
}
/// ShadowrunBAV's stat line as our stats text: "Hand 4/5, Accel 12, ..."
pub fn design_stat_text(rep: &bav_core::Report) -> String {
    rep.stat_line.headers.iter().zip(rep.stat_line.values.iter()).map(|(h, v)| format!("{h} {v}")).collect::<Vec<_>>().join(", ")
}
/// "4(L)" -> (4, "L")
fn split_avail(a: &str) -> (i64, String) {
    let num: String = a.chars().take_while(|c| c.is_ascii_digit()).collect();
    let code: String = a.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    (num.parse().unwrap_or(0), code)
}
pub const COMM_UPG: [&str; 3] = ["Armorlink", "Securelink", "Stealthlink"];
pub const COMM_HACK: [&str; 3] = ["Agent Box", "Decoy Pod", "Persona Booster"];
/// a commlink's (Device Rating, Data Processing, Firewall) from its stats text
pub fn comm_stats(g: &V) -> (i64, i64, i64) {
    let st = g["stats"].py();
    let after = |k: &str, off: usize| st.find(k).and_then(|i| st[i + off..].chars().next()).and_then(|c| c.to_digit(10)).map(|d| d as i64).unwrap_or(0);
    (after("Device Rating ", 14), after("D/F ", 4), after("D/F ", 6))
}
/// arms, legs and their parts: one limb per row with a side (contents: Left / Right) instead of a quantity (same list in
/// builder/build.py); skulls, torsos, tails and the lower body replacement aren't sided
pub const LIMB_SIDED: [&str; 20] = ["Cyberlimb: Arm (obvious)", "Cyberlimb: Arm (synthetic)", "Cyberlimb: Forearm (obvious)", "Cyberlimb: Forearm (synthetic)",
    "Cyberlimb: Hand (obvious)", "Cyberlimb: Hand (synthetic)", "Cyberlimb: Leg (obvious)", "Cyberlimb: Leg (synthetic)",
    "Cyberlimb: Lower leg (obvious)", "Cyberlimb: Lower leg (synthetic)", "Cyberlimb: Foot (obvious)", "Cyberlimb: Foot (synthetic)",
    "Additional cyberarm, obvious", "Additional cyberarm, synthetic", "Digitigrade leg, obvious", "Digitigrade leg, synthetic",
    "Primitive cyberlimb, forearm", "Primitive cyberlimb, full arm", "Primitive cyberlimb, full leg", "Primitive cyberlimb, lower leg"];
pub fn is_sided(name: &str) -> bool { LIMB_SIDED.contains(&name) }
/// arm / leg / lowerbody / eyes / ears (builder/build.py LIMB_GROUP), "" for anything else
pub fn limb_group(name: &str) -> String { let g = &data().data["limb_group"][name]; if g.is_str() { g.py() } else { String::new() } }
/// a cybereyes / cyberears row: one pair, no quantity
pub fn is_pair(name: &str) -> bool { let g = limb_group(name); g == "eyes" || g == "ears" }
/// a row the character can have only one of, with no quantity: a pair of eyes / ears, the torso, the skull
pub fn is_single(name: &str) -> bool { matches!(limb_group(name).as_str(), "eyes" | "ears" | "torso" | "skull") }
/// gear whose quantity is always 1 (builder/qty_one.py, user's choice Dec 2026): treatments, implants and services had once
/// gear adding to Defense Rating on top of body armor: (group, message, how many may count) (build.py DR_GROUP)
pub fn dr_group(name: &str) -> Option<(String, String, i64)> {
    let g = &data().data["dr_group"][name];
    if g.is_list() { Some((g[0].py(), g[1].py(), g[2].int())) } else { None }
}
/// what a quality needs ("magician" / "awakened" / "emerged" / "either"; build.py QUAL_NEEDS), "" if anyone may take it
pub fn qual_needs(name: &str) -> String { let k = &data().data["qual_needs"][name]; if k.is_str() { k.py() } else { String::new() } }
/// a metagenic quality (Companion p.118-130): only with a SURGE collective chosen
pub fn is_metagenic(name: &str) -> bool { data().data["metagenic"].l().iter().any(|x| x.s() == name) }

/// the status message when a quality needs magic / resonance the character (of this magic type) doesn't have
pub fn qual_needs_unmet(name: &str, mtype: &str) -> Option<String> {
    let k = qual_needs(name);
    let unmet = match k.as_str() {
        "magician" => !has(&MAGICIANS, mtype),
        "awakened" => ["", "Mundane", "Technomancer"].contains(&mtype),
        "emerged" => mtype != "Technomancer",
        "either" => mtype.is_empty() || mtype == "Mundane",
        _ => false,
    };
    if unmet { Some(data().data["qual_needs_msg"][k.as_str()].py()) } else { None }
}
/// foci only work for the Awakened (flagged on a Mundane / technomancer; the gear is kept)
pub fn is_focus(name: &str) -> bool { data().data["foci"].l().iter().any(|f| f.s() == name) }
/// a focus marked bonded (gear row field "bonded"; Core p.154)
pub fn bonded(item: &V) -> bool { item["bonded"].truthy() && is_focus(item["name"].s()) }
/// bonding Karma per point of Force (Core p.153 table)
pub fn bond_mult(name: &str) -> i64 { let v = &data().data["focus_bond"][name]; if v.is_int() { v.int() } else { 0 } }
fn qty_of(item: &V) -> V { if item["qty"].blank() { V::Int(1) } else { n(&item["qty"]) } }
/// a mentor spirit by name (mentors.py), case as written
pub fn mentor_data(name: &str) -> Option<V> { data().data["mentors"].l().iter().find(|m| m["name"].s() == name).cloned() }
/// the mentor spirit's status (Magic tab C10): blank when none is chosen
pub fn mentor_status(ch: &V) -> String {
    let nm = if ch["magic"]["mentor"].is_str() { ch["magic"]["mentor"].s().to_string() } else { String::new() };
    let mt = ch["magic_type"].s();
    if nm.is_empty() { String::new() }
    else if mentor_data(&nm).is_none() { "Not in list (no rules applied)".into() }
    else if mt.is_empty() || mt == "Mundane" || mt == "Technomancer" { "The Awakened only".into() }
    else if !has_quality(ch, "positive", "Mentor Spirit") { "Take the Mentor Spirit quality (Core p.73)".into() }
    else if mt == "Mystic Adept" && !ch["magic"]["mentor_side"].truthy() { "Mystic adepts: choose the magician or adept advantage".into() }
    else { "OK".into() }
}
/// whether the mentor's adept advantage applies (adepts, and mystic adepts who chose it; Core p.162)
pub fn mentor_adept(ch: &V) -> bool {
    let mt = ch["magic_type"].s();
    mentor_status(ch) == "OK" && (mt == "Adept" || (mt == "Mystic Adept" && ch["magic"]["mentor_side"].s() == "Adept"))
}
/// whether the mentor's magician advantage applies (full and aspected magicians, and mystic adepts who chose it; Core p.162)
pub fn mentor_magician(ch: &V) -> bool {
    let mt = ch["magic_type"].s();
    mentor_status(ch) == "OK" && (mt == "Full Magician" || mt == "Aspected Magician" || (mt == "Mystic Adept" && ch["magic"]["mentor_side"].s() == "Magician"))
}
/// The mentor spirits' Edge Boost discounts (Core p.163-166, Smooth Operations p.112-113; app only, user's request, Dec 2026): mentor,
/// for every follower, for magicians. Targets: "skill:X" (X tests), "skill:X:q" (X tests when q), "pick:X|Y" (one of them, chosen
/// in magic.mentor_choice), "spell:C" / "spell:C:q" (spells, preparations and rituals of category C), "summon:T" (summoning
/// spirits of T), "test:what" (other tests).
pub const MENTOR_EDGE: [(&str, &[&str], &[&str]); 19] = [
    ("Bear", &["test:damage resistance tests (not Drain)"], &["spell:Health"]),
    ("Cat", &["pick:Athletics|Stealth"], &["spell:Illusion"]),
    ("Coyote", &["skill:Con"], &["spell:Manipulation"]),
    ("Dog", &["skill:Outdoors"], &["spell:Detection"]),
    ("Dragonslayer", &["skill:Influence"], &["spell:Combat"]),
    ("Eagle", &["skill:Perception"], &["summon:Air"]),
    ("Fire-Bringer", &["pick:Engineering|Enchanting"], &["spell:Manipulation"]),
    ("Mountain", &["skill:Outdoors"], &["test:Counterspelling tests and anchored rituals"]),
    ("Rat", &["skill:Stealth"], &["test:Enchanting tests to harvest reagents"]),
    ("Sea", &["skill:Athletics:swimming"], &["summon:Water"]),
    ("Seducer", &["skill:Con"], &["spell:Illusion"]),
    ("Shark", &["skill:Close Combat:with blades or unarmed"], &["spell:Combat"]),
    ("Snake", &[], &["spell:Detection"]),
    ("Thunderbird", &["skill:Influence"], &["summon:Air"]),
    ("Wise Warrior", &["skill:Influence"], &["spell:Combat"]),
    ("Wolf", &["test:Counterspelling tests"], &["spell:Combat"]),
    ("Chaos", &["skill:Con"], &["spell:Illusion"]),
    ("Moon", &["skill:Influence"], &["spell:Illusion", "spell:Manipulation:transformation spells only"]),
    ("Peacemaker", &["skill:Influence"], &["spell:Detection"]),
];
/// mentors giving dice instead (Deus ex Arcana p.133-134): mentor, for every follower, for magicians, as (target, dice)
pub const MENTOR_DICE: [(&str, &[(&str, i64)], &[(&str, i64)]); 3] = [
    ("Pestilence, War, Famine, and Doom", &[("test:Toxin Resistance tests against pathogens and toxins", 2)], &[]),
    ("The Red Bear", &[], &[("spell:Combat", 1), ("spell:Health", 1)]),
    ("Knowledge-Seeker", &[], &[("spell:Detection", 1), ("spell:Manipulation", 1)]),
];
/// a gift's target in a few words, for the mentor picker's columns ("Athletics (swimming)", "Illusion spells", "Air spirits")
pub fn mentor_target_short(t: &str) -> String {
    let mut parts = t.splitn(3, ':');
    let (kind, what, q) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let qs = if q.is_empty() { String::new() } else { format!(" ({})", q.trim_end_matches(" spells only")) };
    match kind {
        "skill" => format!("{what}{qs}"),
        "pick" => what.replace('|', " or "),
        "spell" => format!("{what} spells{qs}"),
        "summon" => format!("Summoning {what} spirits"),
        _ => { let mut c = what.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }
    }
}
/// a mentor's gifts by who gets them, in a few words each (the picker's columns): (all followers, magicians)
pub fn mentor_columns(name: &str) -> (String, String) {
    if let Some(m) = MENTOR_EDGE.iter().find(|m| m.0 == name) {
        let all = if m.1.is_empty() && data().data["mentor_know"][name].int() > 0 { format!("{} free knowledge skills", data().data["mentor_know"][name].int()) }
                  else { m.1.iter().map(|t| mentor_target_short(t)).collect::<Vec<_>>().join("; ") };
        return (all, m.2.iter().map(|t| mentor_target_short(t)).collect::<Vec<_>>().join("; "));
    }
    if let Some(m) = MENTOR_DICE.iter().find(|m| m.0 == name) {
        let f = |xs: &[(&str, i64)]| xs.iter().map(|(t, d_)| format!("+{d_} {}: {}", if *d_ == 1 { "die" } else { "dice" }, mentor_target_short(t))).collect::<Vec<_>>().join("; ");
        return (f(m.1), f(m.2));
    }
    ("(see details)".into(), String::new())
}
/// One of the mentor's gifts that apply to the character: kind (skill / spell / summon / test / pick = a skill still to choose),
/// target (a skill, a spell category, a spirit type; blank for "test"), a qualifier, dice (0 = Edge Boosts cost 1 less), the sentence
#[derive(Clone, Debug, PartialEq)]
pub struct MentorGift { pub kind: String, pub target: String, pub qual: String, pub dice: i64, pub text: String }
/// the choices of a mentor whose advantage is on one of two skills (Cat, Fire-Bringer)
pub fn mentor_picks(name: &str) -> Vec<String> {
    MENTOR_EDGE.iter().find(|m| m.0 == name).map(|m| m.1.iter().filter_map(|t| t.strip_prefix("pick:")).flat_map(|t| t.split('|').map(String::from)).collect()).unwrap_or_default()
}
/// the mentor's Edge Boost discounts and dice that apply to the character (status OK; the magician ones for magicians)
pub fn mentor_gifts(ch: &V) -> Vec<MentorGift> {
    if mentor_status(ch) != "OK" { return vec![]; }
    let nm = ch["magic"]["mentor"].s();
    let mage = mentor_magician(ch);
    let pick = ch["magic"]["mentor_choice"].py();
    let mut out = vec![];
    let mut add = |t: &str, dice: i64| {
        let mut parts = t.splitn(3, ':');
        let (kind, what, q) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let lead = if dice > 0 { format!("+{dice} dice") } else { "Edge Boosts cost 1 less".to_string() };
        let (kind, what) = if kind == "pick" {
            if !what.split('|').any(|x| x == pick) {
                out.push(MentorGift { kind: "pick".into(), target: String::new(), qual: String::new(), dice,
                                      text: format!("{lead} on {} tests: choose one", what.replace('|', " or ")) });
                return;
            }
            ("skill", pick.clone())
        } else { (kind, what.to_string()) };
        let qs = if q.is_empty() { String::new() } else { format!(" ({q})") };
        let text = match kind {
            "skill" => format!("{lead} on {what} tests{qs}"),
            "spell" => format!("{lead} on {what} spells, preparations and rituals{qs}"),
            "summon" => format!("{lead} summoning spirits of {what}"),
            _ => format!("{lead} on {what}"),
        };
        out.push(MentorGift { kind: kind.into(), target: if kind == "test" { String::new() } else { what }, qual: q.into(), dice, text });
    };
    if let Some(m) = MENTOR_EDGE.iter().find(|m| m.0 == nm) {
        for t in m.1 { add(t, 0); }
        if mage { for t in m.2 { add(t, 0); } }
    }
    if let Some(m) = MENTOR_DICE.iter().find(|m| m.0 == nm) {
        for (t, d_) in m.1 { add(t, *d_); }
        if mage { for (t, d_) in m.2 { add(t, *d_); } }
    }
    out
}
/// the mentor's gifts for one skill / spell category / spirit type, as short notes ("Edge Boosts −1 (mentor: Cat)")
pub fn mentor_notes(ch: &V, kind: &str, target: &str) -> Vec<String> {
    let nm = ch["magic"]["mentor"].py();
    mentor_gifts(ch).into_iter().filter(|g| g.kind == kind && g.target == target).map(|g| {
        let q = if g.qual.is_empty() { String::new() } else { format!(", {}", g.qual) };
        if g.dice > 0 { format!("+{} dice{q} (mentor: {nm})", g.dice) } else { format!("Edge Boosts \u{2212}1{q} (mentor: {nm})") }
    }).collect()
}
/// the attributes a mentor's drawback test rolls, from its text ("Willpower + Charisma (3)"), and the threshold (blank if none)
pub fn mentor_drawback_test(name: &str) -> Option<(String, String, String)> {
    let m = mentor_data(name)?;
    static R: OnceLock<Regex> = OnceLock::new();
    let re = R.get_or_init(|| Regex::new(r"(Body|Agility|Reaction|Strength|Willpower|Logic|Intuition|Charisma) \+ (Body|Agility|Reaction|Strength|Willpower|Logic|Intuition|Charisma)(?: \((\d+)\))?").unwrap());
    let c = re.captures(m["disadvantage"].s())?;
    Some((c[1].to_string(), c[2].to_string(), c.get(3).map(|x| x.as_str().to_string()).unwrap_or_default()))
}
/// power points the mentor spirit's free adept power saves (Magic tab E61)
fn mentor_free_pp(ch: &V, powers: &[V]) -> V {
    if !mentor_adept(ch) { return V::Int(0); }
    let m = mentor_data(ch["magic"]["mentor"].s()).unwrap();
    let f = &m["free"];
    if !f.is_dict() { return V::Int(0); }
    let pw = f["power"].s();
    let okd = |d: &V| { let d = if d.is_str() { d.s() } else { "" }; !f["details"].is_list() || f["details"].l().iter().any(|x| x.s().eq_ignore_ascii_case(d)) };
    let lv = pysum(powers.iter().filter(|p| p["name"].s().eq_ignore_ascii_case(pw) && okd(&p["detail"])).map(|p| vmax(&V::Int(1), &n(&p["level"]))).collect::<Vec<V>>().iter());
    let d_ = data().power.get(pw);
    if d_.is_none() { return V::Int(0); }
    &vmin(&f["count"], &lv) * &d_["pp"]
}

/// Game master's optional rules (builder/gm_rules.py; user's request, Dec 2026; off by default): `ch["gm_rules"]` = {key: true},
/// `ch["gm_all"]` turns every one on (the sheet's "Turn on every optional rule" cell). An older file's `soak_armor` still counts.
/// `ch["gm_all_book"]` / `ch["gm_all_house"]` turn on every rule of one block (the sheet's cells on the blocks' title rows).
pub fn gm_on(ch: &V, key: &str) -> bool {
    ch["gm_all"].truthy() || ch["gm_rules"][key].truthy() || (key == "soak_armor" && ch["soak_armor"].truthy())
        || gm_rules().iter().any(|g| g["key"].s() == key && ch[format!("gm_all_{}", g["origin"].s()).as_str()].truthy())
}
pub fn gm_rules() -> &'static [V] { data().data["gm_rules"].l() }
/// [origin, title]: the books' optional rules, then the table's house rules
pub fn gm_origins() -> &'static [V] { data().data["gm_origins"].l() }
fn gm_data(k: &str) -> &'static V { &data().data["gm_data"][k] }
fn gm_msg(k: &str) -> String { data().data["gm_msg"][k].py() }
/// Group Membership level (0 when that rule is off): each initiation / submersion grade costs 2 Karma less per level
fn gm_level(ch: &V, pos: &[V]) -> V {
    if !gm_on(ch, "group_membership") { return V::Int(0); }
    let g = gm_data("group_membership").s();
    V::Int(pos.iter().filter(|q| q["name"].s() == g).map(|q| vmax(&V::Int(1), &n(&q["level"])).int()).sum())
}
fn grade_cost_gm(g: &V, lvl: &V) -> V { grade_cost(g) - V::Int(2) * g * lvl }
/// the qualities only a game master's optional rule allows (Group Membership, the alternate SINner qualities): Some(rule key)
fn gm_quality_rule(name: &str) -> Option<&'static str> {
    if name == gm_data("group_membership").s() { Some("group_membership") }
    else if gm_data("sin_qualities").l().iter().any(|x| x.s() == name) { Some("alt_sin") } else { None }
}
/// Damage Resistance (soak, Core p.105): roll Body (augmented); bone lacing (Core p.287: plastic +1, aluminum / titanium +2) and bone
/// density augmentation (Core p.292: +Rating) add Body against physical damage only; Stone Bones (Deus ex Arcana p.114) +1 die.
/// Game master's ruling `soak_armor` (off by default): a positive Defense Rating from armor (DR less Body) replaces Body.
pub struct Soak { pub base: V, pub armor: V, pub use_armor: bool, pub bones: V, pub bone_lines: Vec<String>, pub stone: i64, pub tough: bool }
pub const LACING: [(&str, i64); 3] = [("Bone lacing (plastic)", 1), ("Bone lacing (aluminum)", 2), ("Bone lacing (titanium)", 2)];
/// bone lacing: its Defense adds to Defense Rating (Core p.287 table), only one installed at a time (DR group "lacing")
pub fn is_lacing(name: &str) -> bool { LACING.iter().any(|(l, _)| *l == name) }
pub const BONE_DENSITY: &str = "Bone density augmentation";
fn soak_parts(ch: &V, r: &V, pos: &[V], body: V, dermal: bool) -> Soak {
    // the armor part of Defense Rating (less Body), without bone lacing's Defense: lacing isn't armor
    let lacing = pysum(r["gear"].l().iter().filter(|x| x["found"].truthy() && is_lacing(x["name"].s())).map(|x| &x["defense"]));
    let armor = &(&(&r["armor_defense"] + if dermal { 1 } else { 0 }) - &lacing) + power_level(ch, "Mystic Armor");
    let use_armor = gm_on(ch, "soak_armor") && armor > 0;
    let (mut bones, mut bone_lines) = (V::Int(0), vec![]);
    for x in r["gear"].l().iter().filter(|x| x["found"].truthy()) {
        let nm = x["name"].s();
        if let Some((_, b)) = LACING.iter().find(|(l, _)| *l == nm) { bones = &bones + *b; bone_lines.push(format!("{nm} +{b}")); }
        if nm == BONE_DENSITY { bones = &bones + &x["rating"]; bone_lines.push(format!("{nm} {} +{}", fmt_num(&x["rating"]), fmt_num(&x["rating"]))); }
    }
    let has_q = |n: &str| pos.iter().any(|q| q["name"].s() == n);
    Soak { base: if use_armor { armor.clone() } else { body }, armor, use_armor, bones, bone_lines, stone: if has_q("Stone Bones") { 1 } else { 0 }, tough: has_q("Toughness") }
}
fn soak_how(out: &mut V, r: &V, sk: &Soak, a: &V) {
    let dd = &r["derived"];
    let body = &a["Body"]["augmented"];
    let base = if sk.use_armor { format!("Defense Rating from armor {} (game master's ruling: replaces Body {})", fmt_num(&sk.armor), fmt_num(body)) }
               else { format!("Body {}", fmt_num(body)) };
    let tail = |phys: bool| {
        let mut l = vec![base.clone()];
        if phys { l.extend(sk.bone_lines.iter().cloned()); }
        if sk.stone > 0 { l.push("Stone Bones +1 (Deus ex Arcana p.114)".into()); }
        if sk.tough { l.push("Toughness: +1 Edge on the test (Core p.73), not a die".into()); }
        l.join("\n")
    };
    out.set("Damage Resistance vs Physical (soak)", format!("Roll Body; each 5 or 6 takes 1 off the damage (Core p.105). Bone lacing / density add only against physical damage (Core p.287, p.292); armor adds nothing (it's in Defense Rating), wound penalties don't apply (p.39)\n{}\n= {} dice",
        tail(true), fmt_num(&dd["Damage Resistance vs Physical (soak)"])));
    out.set("Damage Resistance vs Stun (soak)", format!("Roll Body; each 5 or 6 takes 1 off the damage (Core p.105)\n{}\n= {} dice", tail(false), fmt_num(&dd["Damage Resistance vs Stun (soak)"])));
}
/// at most two wrist shields (the user's game master's ruling, Dec 2026)
pub const WRIST_MAX: usize = 2;
/// how many shields count toward Defense Rating (`ch["shield_max"]`, the game master's ruling; blank = 3; Body Shop p.49 says 2)
pub fn shield_max(ch: &V) -> i64 { let v = &ch["shield_max"]; if v.is_num() { v.num() as i64 } else { 3 } }
/// Body Shop p.49: +4 Defense Rating while deployed, one per arm, at most two shields count
pub const WRIST_SHIELD: &str = "Wrist shield";
/// a row counts as worn / in use for the DR groups: the Armor and Weapons tabs' choice, a wrist shield deployed; other implants always
fn dr_worn(item: &V) -> bool {
    let tab = data().area_tab.get_or(data().gear[item["name"].s()]["area"].s(), V::from("Misc"));
    !(["Armor", "Weapons"].contains(&tab.s()) || item["name"].s() == WRIST_SHIELD) || is_worn(item)
}
/// Tailored pheromones (Core p.293; user's request, Dec 2026): + Rating Charisma on Con and Influence tests against someone close
/// enough to smell them (no effect on magic). Augmentation tops out at +4 (Core p.67), so what's left of the +4 after the other
/// Charisma augmentation (e.g. Alpha Factor) is all they add. Returns (dice added, hover text); (0, "") without pheromones.
/// Not part of the pools the rules work out: shown beside them, as it's situational.
pub fn pheromone_bonus(ch: &V, r: &V) -> (i64, String) {
    let rating = ch["gear"].l().iter().filter(|g| g["name"].s() == "Tailored pheromones")
        .map(|g| if g["rating"].is_num() && g["rating"].int() > 0 { g["rating"].int() } else { 1 }).max().unwrap_or(0);
    if rating == 0 { return (0, String::new()); }
    let fin = ch["career"]["finished"].truthy();
    let (nat, aug) = if fin { let c = &r["career"]["attrs"]["Charisma"]; (c["current"].int(), c["augmented"].int()) }
                     else { let a = &r["attrs"]["Charisma"]; (a["rating"].int(), a["augmented"].int()) };
    let other = (aug - nat).max(0);
    let add = rating.min(4 - other).max(0);
    let how = if add < rating {
        format!("Tailored pheromones {rating}: +{add} Charisma (augmentation at most +4, Core p.67; +{other} already from other augmentation)")
    } else { format!("Tailored pheromones {rating}: +{add} Charisma") };
    (add, format!("{how}, on Con and Influence tests against someone close enough to smell you (Core p.293); not on magic"))
}
/// the skills tailored pheromones help (with Charisma, their linked attribute)
pub const PHEROMONE_SKILLS: [&str; 2] = ["Con", "Influence"];

pub fn is_qty_one(name: &str) -> bool {
    static SET: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    SET.get_or_init(|| data().data["qty_one"].l().iter().map(|v| v.py()).collect()).contains(name)
}
pub const ACC_KINDS: [&str; 14] = ["Weapon Accessory", "Vehicle Mod", CUSTOM_FIT, CAPACITY, ARMOR_CAP, SENSOR_CAP, COMM_MOD, AGENT, PROGRAM, SKILLSOFT,
    IMPLANTS[0].0, IMPLANTS[1].0, IMPLANTS[2].0, IMPLANTS[3].0];

/// an item's Capacity as the spreadsheet shows it ("15", "[2]", "[Rating]", "+Rating", "" ...)
fn cap_text(g: &V) -> String { if g["cap"].is_none() { String::new() } else { g["cap"].py() } }
/// ware that uses Capacity in a host ([..] or +Rating)
pub fn is_cap_item(g: &V) -> bool {
    let t = cap_text(g);
    g.is_dict() && ((has(&WARE_CATS, g["cat"].s()) && (t.starts_with('[') || t == "+Rating")) || is_armor_mod(g) || is_sensor_mod(g))
}
/// an armor modification with a Capacity cost in brackets (Core p.266, Firing Squad, Deadly Arts)
/// a vision / audio enhancement for glasses, goggles, earbuds ... (Misc gear with a bracketed Capacity cost)
pub fn is_sensor_mod(g: &V) -> bool { g.is_dict() && g["cat"].s() == "Misc" && cap_text(g).starts_with('[') }
pub fn is_armor_mod(g: &V) -> bool { g.is_dict() && g["cat"].s() == "Armor Accessory" && cap_text(g).starts_with('[') }
/// ware with a Capacity of its own (a plain number): cyberlimbs, cybereyes, cyberears ...
pub fn is_cap_host(g: &V) -> bool {
    let t = cap_text(g);
    g.is_dict() && (has(&WARE_CATS, g["cat"].s()) || has(&ARMOR_CATS, g["cat"].s()) || g["cat"].s() == "Misc") && !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}
/// Body Shop p.46: whether a Capacity item can go into this host (its body-part kind is one the host accepts, cap_parts.py);
/// an item without a kind (custom fitting: its own host list) fits any host
pub fn cap_fits(item_name: &str, host_name: &str) -> bool {
    let d = &data().data;
    let kind = &d["cap_kind"][item_name];
    if !kind.is_str() { return true; }
    d["host_accepts"][host_name].l().iter().any(|k| k.s() == kind.s())
}
/// eye (ear) ware implanted on its own while the character has cybereyes (cyberears): it must go into their Capacity
/// (user's ruling, Dec 2026)
fn eye_ear_unfitted(ch: &V, name: &str) -> Option<String> {
    let d = &data().data;
    let kind = d["cap_kind"][name].s();
    if kind != "eye" && kind != "ear" { return None; }
    let host = ch["gear"].l().iter().any(|g| d["host_accepts"][g["name"].s()].l().iter().any(|k| k.s() == kind));
    host.then(|| format!("You have {}: {kind} ware goes in their Capacity (choose them as its host)", if kind == "eye" { "cybereyes" } else { "cyberears" }))
}
/// where a Capacity item goes ("a cyberhand, forearm or arm"), for the status
fn cap_goes_in(item_name: &str) -> String { let d = &data().data; d["cap_kind_label"][d["cap_kind"][item_name].s()].py() }

/// the Capacity an item uses: [n] -> n, [Rating] -> Rating, [Rating x 2] -> 2 x Rating (0 for anything else)
fn cap_cost(g: &V, rating: &V) -> V {
    let t = cap_text(g);
    if !t.starts_with('[') { return V::Int(0); }
    match t.as_str() {
        "[Rating]" => rating.clone(),
        "[Rating x 2]" => rating * 2,
        "[Rating x 3]" => rating * 3,
        // "[2-3]" (a MEMS medkit pouch: 2, or 3 for a bigger medkit): the first number
        _ => t[1..t.len().saturating_sub(1)].split('-').next().unwrap_or("").trim().parse::<i64>().map(V::Int).unwrap_or(V::Int(0)),
    }
}

/// accessory kind (its category, or its name) -> (host categories / names, "a weapon", "weapon")
pub fn acc_host(kind: &str) -> Option<(&'static [&'static str], &'static str, &'static str)> {
    match kind {
        "Weapon Accessory" => Some((&["Melee", "Ranged"], "a weapon", "weapon")),
        "Vehicle Mod" => Some((&["Vehicle", "Drone"], "a vehicle or drone", "vehicle or drone")),
        CUSTOM_FIT => Some((&CUSTOM_FIT_HOSTS, "a full cyberarm, cyberleg or cybertorso", "full cyberarm, cyberleg or cybertorso")),
        CAPACITY => Some((&[], "ware with Capacity", "ware with Capacity")),          // hosts: is_cap_host
        ARMOR_CAP => Some((&[], "armor with Capacity", "armor with Capacity")),
        SENSOR_CAP => Some((&[], "optics or audio gear with Capacity", "optics or audio gear with Capacity")),
        COMM_MOD => Some((&["Commlink"], "a commlink", "commlink")),
        AGENT => Some((&[], "a cyberdeck or commlink", "cyberdeck or commlink")),          // hosts: agent_host_dr
        PROGRAM => Some((&[], "a cyberdeck, RCC, vehicle or drone", "cyberdeck, RCC, vehicle or drone")),          // hosts: is_program_host
        SKILLSOFT => Some((&["Skilljack"], "a skilljack", "skilljack")),
        "Implanted commlink" => Some((&["Commlink implant"], "a commlink implant", "commlink implant")),
        "Implanted cyberdeck" => Some((&["Cyberdeck implant"], "a cyberdeck implant", "cyberdeck implant")),
        "Implanted RCC" => Some((&["RCC headware"], "RCC headware", "RCC headware")),
        "Built-in medkit" => Some((&["Built-in medkit"], "a built-in medkit", "built-in medkit")),
        _ => None,
    }
}
/// the accessory kind of an item name: Custom fitted cyberlimb by name, weapon accessories / vehicle mods by category
pub fn acc_kind(name: &str) -> Option<String> {
    if name == CUSTOM_FIT { return Some(CUSTOM_FIT.into()); }
    if name == AGENT { return Some(AGENT.into()); }
    if is_program(name) { return Some(PROGRAM.into()); }
    if SKILLSOFTS.contains(&name) { return Some(SKILLSOFT.into()); }
    if COMM_UPG.contains(&name) || COMM_HACK.contains(&name) { return Some(COMM_MOD.into()); }
    if let Some(k) = implant_kind(name) { return Some(k.into()); }
    let g = &data().gear[name];
    let c = g["cat"].py();
    if c == "Weapon Accessory" || c == "Vehicle Mod" { Some(c) } else if is_armor_mod(g) { Some(ARMOR_CAP.into()) }
    else if is_sensor_mod(g) { Some(SENSOR_CAP.into()) }
    else if is_cap_item(g) { Some(CAPACITY.into()) } else { None }
}
/// item can carry an accessory of this kind (its category or its name is listed)
fn hosts_ok(kind: &str, item: &V) -> bool {
    if kind == CAPACITY || kind == ARMOR_CAP || kind == SENSOR_CAP {          // ware into ware, armor mods into armor, optics mods into optics
        let g = &data().gear[item["name"].s()];
        let fam = if has(&ARMOR_CATS, g["cat"].s()) { ARMOR_CAP } else if g["cat"].s() == "Misc" { SENSOR_CAP } else { CAPACITY };
        return is_cap_host(g) && fam == kind;
    }
    if kind == AGENT { return agent_host_dr(item).is_some(); }
    if kind == PROGRAM { return is_program_host(item); }
    // a designed vehicle's mods are part of its design (ShadowrunBAV), not ours; a "Designed vehicle" row without a design
    // is the spreadsheet's plain placeholder and takes mods as there
    if kind == "Vehicle Mod" && item["name"].s() == DESIGNED && item["design"].is_dict() { return false; }
    acc_host(kind).map(|h| { let c = cat_of(item); (!c.is_empty() && h.0.contains(&c.as_str())) || h.0.contains(&item["name"].s()) }).unwrap_or(false)
}

// ---------------------------------------------------------------- helpers
/// Excel N(): numbers stay, anything else is 0
pub fn n(v: &V) -> V {
    match v {
        V::Bool(b) => V::Int(*b as i64),
        V::Int(_) | V::Float(_) => v.clone(),
        V::Str(s) => {
            let t = s.trim();
            if s.contains('.') { t.parse::<f64>().map(V::Float).unwrap_or(V::Int(0)) }
            else { t.trim_start_matches('+').replace('_', "").parse::<i64>().map(V::Int).unwrap_or(V::Int(0)) }
        }
        _ => V::Int(0),
    }
}
pub fn roundup(x: &V) -> V { if *x >= 0 { vceil(x) } else { -vceil(&-x) } }
fn tri(n_: &V) -> V { n_ * &(n_ + 1) / 2i64 }
fn karma_ranks(new: &V, old: &V) -> V { V::Int(5) * (tri(new) - tri(old)) }
fn grade_cost(g: &V) -> V { V::Int(10) * g + tri(g) }
pub fn fmt_num(v: &V) -> String {
    if let V::Float(f) = v { if f.is_finite() && *f == f.floor() { return (*f as i64).to_string(); } }
    v.py()
}
fn isdigit(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_numeric()) }
fn opt_str(v: &V) -> String { if v.truthy() { v.py() } else { String::new() } }          // Python: x or ""

pub fn sin_name(item: &V) -> String {
    let l_ = item["label"].s().trim().to_string();
    if !l_.is_empty() { l_ } else { item["contents"].s().trim().to_string() }
}
pub fn sin_names(ch: &V) -> Vec<String> {
    let mut out = vec![];
    for it in ch["gear"].l() {
        let s = sin_name(it);
        if it["name"].s() == "Fake SIN" && !s.is_empty() && !out.contains(&s) { out.push(s); }
    }
    out
}
pub fn cat_of(item: &V) -> String { data().gear[item["name"].s()]["cat"].s().to_string() }
fn go_count(ch: &V, name: &str) -> V {
    let mut out = V::dict();
    for it in ch["gear"].l() {
        if it["name"].s() == name && it["contents"].truthy() {
            let c = it["contents"].py();
            let cur = out.get_or(&c, V::Int(0));
            out.set(&c, cur + 1);
        }
    }
    out
}
pub fn is_accessory(item: &V) -> bool { acc_kind(item["name"].s()).is_some() }
/// a row that can be customized one by one (user's request, Dec 2026: what the Gear page's split button is for): it can take
/// accessories / mods / fitted ware, be fitted itself, has a Rating or a ware grade; also an item that's one per row, so a
/// stack from an older file can be split up. Ammo, grenades, rockets and throwing weapons aren't (unless they have a Rating).
pub fn customizable(item: &V) -> bool {
    let g = &data().gear[item["name"].s()];
    if !g.is_dict() { return false; }
    // grenades, rockets / missiles and throwing weapons are used up like ammo: not hosts here
    let used_up = matches!(g["area"].s(), "Grenades & Explosives" | "Rockets & Missiles" | "Throwing Weapons");
    is_accessory(item) || (!used_up && ACC_KINDS.iter().any(|k| hosts_ok(k, item))) || g["rmax"].truthy() || WARE_CATS.contains(&g["cat"].s()) || is_qty_one(item["name"].s())
}
pub fn is_host_for(acc: &V, item: &V) -> bool { acc_kind(acc["name"].s()).map(|k| hosts_ok(&k, item)).unwrap_or(false) }

/// accessory row -> the host row it's on: the nearest host above with that name, else the first one
pub fn mounted_on(ch: &V) -> BTreeMap<usize, usize> {
    let gear = ch["gear"].l();
    let mut out = BTreeMap::new();
    for (i, it) in gear.iter().enumerate() {
        let want = it["contents"].s().trim().to_lowercase();
        if want.is_empty() || !is_accessory(it) { continue; }
        let cands: Vec<usize> = (0..gear.len()).filter(|&j| is_host_for(it, &gear[j]) && gear[j]["name"].s().to_lowercase() == want).collect();
        if !cands.is_empty() {
            let above: Vec<usize> = cands.iter().cloned().filter(|&j| j < i).collect();
            out.insert(i, *above.last().unwrap_or(&cands[0]));
        }
    }
    out
}

const SMARTLINKS: [&str; 2] = ["Smartlink (eye)", "Vision mod: Smartlink"];                  // Core p.285, p.275
const SMARTGUNS: [&str; 2] = ["Smartgun system, external", "Smartgun system, internal"];
const SHORT_BARREL: [i64; 5] = [2, 1, -2, 0, 0];                                               // Firing Squad p.63
const AR_CONDITIONAL: [(&str, &str); 6] = [
    ("Bipod", "Bipod: +2 AR when deployed (+3 wireless, prone or sitting)"),
    ("Tripod", "Tripod: no SA/BF AR penalty, +3 AR full-auto when deployed"),
    ("Gyro mount", "Gyro mount: no SA/BF AR penalty, +3 AR full-auto"),
    ("Smart firing platform", "Smart firing platform: no SA/BF AR penalty, +3 AR full-auto"),
    ("Gas-vent system", "Gas-vent: no SA AR penalty, BF penalty 2"),
    ("Shock pad", "Shock pad: SA/BF AR penalties -1")];

fn adjust_ar(ar: &str, flat: i64, short_barrel: bool, profile: [i64; 5]) -> String {
    let parts: Vec<&str> = if ar.is_empty() { vec![] } else { ar.split('/').collect() };
    if parts.len() != 5 || !(flat != 0 || short_barrel || profile.iter().any(|x| *x != 0)) { return ar.to_string(); }
    let num: Vec<bool> = parts.iter().map(|p| isdigit(p.trim())).collect();
    let mut out = vec![];
    for k in 0..5 {
        if !num[k] { out.push(parts[k].to_string()); }
        else if short_barrel && !num[k + 1..].iter().any(|x| *x) { out.push(DASH.to_string()); }
        else {
            let v = parts[k].trim().parse::<i64>().unwrap_or(0) + flat + if short_barrel { SHORT_BARREL[k] } else { 0 } + profile[k];
            out.push(v.max(0).to_string());
        }
    }
    out.join("/")
}

fn re(p: &str) -> Regex { Regex::new(p).unwrap() }
fn vehicle_body(g: &V) -> i64 {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| re(r"\bBody (\d+)")).captures(g["stats"].s()).map(|c| c[1].parse().unwrap_or(0)).unwrap_or(0)
}
fn free_hardpoints(g: &V) -> V {
    let body = vehicle_body(g);
    match g["area"].s() { "Microdrones" => V::Int(0), "Small Drones" => if body > 3 { V::Float(0.5) } else { V::Int(0) }, _ => V::Int(body / 3) }
}
/// 'Hand 4/4, Accel 30, ...' -> '4/4' for key 'Hand' ('' if missing)
pub fn stat_token(stats: &str, key: &str) -> String {
    re(&format!(r"\b{} ([^,]+)", regex::escape(key))).captures(stats).map(|c| c[1].trim().to_string()).unwrap_or_default()
}
fn tok_int(t: &str) -> Option<i64> { if isdigit(t) { t.parse().ok() } else { None } }

fn vehicle_stats(g: &V, mods: &V) -> String {
    let st = g["stats"].s();
    let r = |n_: &str| mods.get_or(n_, V::Int(0));
    let mut out = vec![];
    let hand = stat_token(st, "Hand");
    let parts: Vec<&str> = hand.split('/').collect();
    if !parts.is_empty() && parts.iter().all(|p| isdigit(p)) && (parts.len() == 1 || parts.len() == 2) {
        let mut nums: Vec<V> = parts.iter().map(|p| V::Int(p.parse().unwrap())).collect();
        if nums.len() == 2 {
            let k = vmin(&r("Multi-Terrain Suspension (Static)"), &vmax(&V::Int(0), &(&nums[1] - &nums[0])));      // p.126
            nums = vec![&nums[0] + &k, &nums[1] - &k];
        }
        let new: Vec<String> = nums.iter().map(|x| vmax(&V::Int(1), &(x - &r("Improved Handling") - r("Pilot-by-Wire"))).py()).collect();
        let new = new.join("/");
        if new != hand { out.push(format!("Hand {new}")); }
    }
    if let Some(a) = tok_int(&stat_token(st, "Accel")) {
        let new = vmax(&V::Int(0), &(V::Int(a) + r("Improved Acceleration") * vceil(&vround(&V::Float(a as f64 * 0.3), 6)) - floordiv(&r("Standard Armor"), &V::Int(2))));
        if new != V::Int(a) { out.push(format!("Accel {}", new.py())); }
    }
    if let Some(a) = tok_int(&stat_token(st, "Spd Int")) {
        let new = vmax(&V::Int(0), &(V::Int(a) - V::Int(5) * r("Milspec Plate")));
        if new != V::Int(a) { out.push(format!("Spd Int {}", new.py())); }
    }
    if let Some(a) = tok_int(&stat_token(st, "Top Spd")) {
        let new = vmax(&V::Int(0), &(V::Int(a) + vceil(&vround(&(V::Int(a) * 0.2 * r("Top Speed Increase")), 6)) - V::Int(10) * r("Standard Armor")));
        if new != V::Int(a) { out.push(format!("Top Spd {}", new.py())); }
    }
    for (key, m) in [("Body", "Increased Structural Integrity"), ("Armor", "Standard Armor"), ("Pilot", "Improved Pilot"), ("Sensor", "Enhanced Sensors")] {
        let add = r(m);
        if let Some(v) = tok_int(&stat_token(st, key)) { if add.truthy() { out.push(format!("{key} {}", (V::Int(v) + add).py())); } }
    }
    out.join(", ")
}
pub fn vehicle_seats(g: &V) -> i64 {
    let t = stat_token(g["stats"].s(), "Seats");
    let t = re(r"[ ;*]").split(&t).next().unwrap_or("").to_string();
    let parts: Vec<&str> = t.split('/').collect();
    if t.is_empty() || !(parts.len() == 1 || parts.len() == 2) || !parts.iter().all(|p| isdigit(p)) { return 0; }
    parts.iter().map(|p| p.parse::<i64>().unwrap()).max().unwrap_or(0)
}
fn vehicle_cf(g: &V) -> V {
    let cf = &data().cf;
    if g["cat"].s() != "Vehicle" { return V::Int(0); }
    let area = g["area"].s();
    V::Int(vehicle_seats(g)) * cf["seat_factor_areas"].get_or(area, cf["seat_factor"].clone()) + cf["extra_areas"].get_or(area, V::Int(0))
}
fn host_cf(ch: &V, j: usize, mounted: &BTreeMap<usize, usize>) -> (V, V, bool) {
    let gear = ch["gear"].l();
    let cf = &data().cf;
    let (mut used, mut added, mut anym) = (V::Int(0), V::Int(0), false);
    for (&i, &jj) in mounted {
        if jj != j { continue; }
        let nm = gear[i]["name"].s();
        let rt = n(&gear[i]["rating"]);
        if cf["use"].has(nm) { used = used + &cf["use"][nm][0] + &cf["use"][nm][1] * &rt; anym = true; }
        if cf["add"].has(nm) { added = added + &cf["add"][nm] * &rt; anym = true; }
    }
    (used, vehicle_cf(&data().gear[gear[j]["name"].s()]) + added, anym)
}
/// a gear row's condition monitor, if it has its own: vehicles and drones (Body / 2 + 8, Core p.201; Body with Increased
/// Structural Integrity; rounded up like the other monitors, our reading: the book doesn't say) and Matrix devices (commlinks,
/// cyberdecks or a custom deck's Core, RCCs, M-TOC tactical networks: Device Rating / 2 rounded up + 8, Core p.174)
/// -> (kind, boxes, how it was worked out)
pub fn condition_monitor(ch: &V, j: usize, mounted: &BTreeMap<usize, usize>) -> Option<(&'static str, i64, String)> {
    let it = &ch["gear"][j];
    let name = it["name"].s();
    let g = &data().gear[name];
    if !g.is_dict() { return None; }
    let cat = g["cat"].s();
    if cat == "Vehicle" || cat == "Drone" {
        let base = vehicle_body(g);
        if base == 0 && !g["stats"].s().contains("Body 0") { return None; }
        let isi = host_mods(ch, j, mounted).get_or("Increased Structural Integrity", V::Int(0)).int();
        let body = base + isi;
        let boxes = (body + 1) / 2 + 8;
        return Some(("damage", boxes, format!("Body {body} / 2 rounded up + 8, Core p.201; Handling +1 per 3 boxes filled")));
    }
    let device = cat == "Commlink" || (cat == "Cyberdeck" && (name == "Core" || comm_stats(g).0 > 0)) || name.starts_with("RCC: ") || name.starts_with("M-TOC");
    if !device { return None; }
    let dr = if name == "Core" { n(&it["rating"]).int() } else { comm_stats(g).0 };
    if dr <= 0 { return None; }
    Some(("Matrix", (dr + 1) / 2 + 8, format!("Device Rating {dr} / 2 rounded up + 8, Core p.174; -1 per 3 boxes filled, bricked when full")))
}
fn host_mods(ch: &V, j: usize, mounted: &BTreeMap<usize, usize>) -> V {
    let gear = ch["gear"].l();
    let mut out = V::dict();
    for (&i, &jj) in mounted {
        if jj == j && cat_of(&gear[i]) == "Vehicle Mod" {
            let nm = gear[i]["name"].s();
            let cur = out.get_or(nm, V::Int(0));
            out.set(nm, cur + n(&gear[i]["rating"]));
        }
    }
    out
}
fn host_armor(ch: &V, j: usize, mounted: &BTreeMap<usize, usize>) -> V {
    let base = tok_int(&stat_token(data().gear[ch["gear"][j]["name"].s()]["stats"].s(), "Armor")).unwrap_or(0);
    V::Int(base) + host_mods(ch, j, mounted).get_or("Standard Armor", V::Int(0))
}
fn host_slot_cost(name: &str, host: &V, armor: &V) -> V {
    let hs = data().host_slots.get(name);
    if !hs.truthy() || vin(&host["area"], &data().no_slots_areas.get_or(name, V::list())) { return V::Int(0); }
    let v = (if hs[0].s() == "Body" { V::Int(vehicle_body(host)) } else { armor.clone() }) * &hs[1];
    if hs[2].truthy() { vceil(&vround(&v, 6)) } else { v }
}

/// one vehicle mod row's (slot category, slots, hardpoints) on host row j (Double Clutch p.121-144: the same sums as vmod_clashes)
pub fn vmod_use(ch: &V, i: usize, j: usize, mounted: &BTreeMap<usize, usize>) -> (String, V, V) {
    let dt = data();
    let gear = ch["gear"].l();
    let host = &dt.gear[gear[j]["name"].s()];
    let name = gear[i]["name"].s();
    let c = &dt.vmod_slots[name];
    let (cat, slots) = if c.truthy() {
        let key = VMOD_CATS.iter().find(|x| **x == c[0].s()).copied().unwrap_or("Chassis");
        (key.to_string(), &c[1] + &(&c[2] * &n(&gear[i]["rating"])) + host_slot_cost(name, host, &host_armor(ch, j, mounted)))
    } else { (String::new(), V::Int(0)) };
    let hp = dt.vmod_hardpoints.get(name);
    (cat, slots, if hp.is_none() { V::Int(0) } else { hp.clone() })
}
/// a vehicle row's slot limit per category (its Body) and free hardpoints (with the extra hardpoints its mods add)
pub fn vehicle_room(ch: &V, j: usize, mounted: &BTreeMap<usize, usize>) -> (i64, V) {
    let dt = data();
    let gear = ch["gear"].l();
    let host = &dt.gear[gear[j]["name"].s()];
    let extra: Vec<&V> = mounted.iter().filter(|(_, &h)| h == j).map(|(&i, _)| &dt.extra_hardpoints[gear[i]["name"].s()]).filter(|v| v.truthy()).collect();
    (vehicle_body(host), free_hardpoints(host) + pysum(extra.into_iter()))
}

fn vmod_clashes(ch: &V, mounted: &BTreeMap<usize, usize>) -> BTreeMap<usize, String> {
    let dt = data();
    let gear = ch["gear"].l();
    let mut by_host: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (&i, &j) in mounted { if cat_of(&gear[i]) == "Vehicle Mod" { by_host.entry(j).or_default().push(i); } }
    let mut out = BTreeMap::new();
    for (&j, mods) in &by_host {
        let host = &dt.gear[gear[j]["name"].s()];
        let body = vehicle_body(host);
        let hp = pysum(mods.iter().map(|&i| dt.vmod_hardpoints.get(gear[i]["name"].s())).collect::<Vec<_>>().into_iter().map(|v| if v.is_none() { &ZERO } else { v }));
        let extra: Vec<usize> = mods.iter().cloned().filter(|&i| dt.extra_hardpoints[gear[i]["name"].s()].truthy()).collect();
        let hp_free = free_hardpoints(host) + pysum(extra.iter().map(|&i| &dt.extra_hardpoints[gear[i]["name"].s()]));
        let mut used: BTreeMap<&str, V> = VMOD_CATS.iter().map(|c| (*c, V::Float(0.0))).collect();
        let armor = host_armor(ch, j, mounted);
        for &i in mods {
            let c = &dt.vmod_slots[gear[i]["name"].s()];
            if c.truthy() {
                let key = VMOD_CATS.iter().find(|x| **x == c[0].s()).copied().unwrap_or("Chassis");
                let add = &c[1] + &(&c[2] * &n(&gear[i]["rating"])) + host_slot_cost(gear[i]["name"].s(), host, &armor);
                let cur = used[key].clone();
                used.insert(key, cur + add);
            }
        }
        let (cf_used, cf_avail, _) = host_cf(ch, j, mounted);
        let pilot = tok_int(&stat_token(host["stats"].s(), "Pilot"))
            .map(|p0| V::Int(p0) + pysum(mods.iter().filter(|&&i| gear[i]["name"].s() == "Improved Pilot").map(|&i| n(&gear[i]["rating"])).collect::<Vec<_>>().iter()));
        let over = pysum(VMOD_CATS.iter().map(|c| vmax(&V::Int(0), &(&used[c] - body))).collect::<Vec<_>>().iter());
        let spare = pysum(VMOD_CATS.iter().map(|c| vmax(&V::Int(0), &(V::Int(body) - &used[c]))).collect::<Vec<_>>().iter());
        let mut names: Vec<String> = vec![];
        for &i in mods { let s = gear[i]["name"].s().to_string(); if !names.contains(&s) { names.push(s); } }
        let mut rated: BTreeMap<String, V> = BTreeMap::new();
        for &i in mods { let s = gear[i]["name"].s().to_string(); let cur = rated.get(&s).cloned().unwrap_or(V::Int(0)); rated.insert(s, cur + n(&gear[i]["rating"])); }
        for &i in mods {
            let name = gear[i]["name"].s();
            let on = gear[i]["contents"].py();
            let on = if gear[i]["contents"].is_none() { String::new() } else { on };
            let c = &dt.vmod_slots[name];
            let rating = n(&gear[i]["rating"]);
            let mut excl = None;
            if let Some(vx) = dt.vmod_exclusive.d() {
                for (k, v) in vx {
                    let a = v[0].l().iter().any(|x| names.contains(&x.py()));
                    if (name == k && a) || (vin(&V::from(name), &v[0]) && names.contains(k)) { excl = Some(v[1].py()); break; }
                }
            }
            let stat = &dt.stat_max_9[name];
            let base = if stat.truthy() { tok_int(&stat_token(host["stats"].s(), stat.s())) } else { None };
            let (hcat, harea) = (host["cat"].s(), host["area"].s());
            let is_extra = extra.contains(&i);
            let msg = if vin(&V::from(name), &dt.vehicles_only) && hcat == "Drone" { Some(format!("{name}: vehicles only, not drones")) }
                else if dt.drone_areas_allowed.has(name) && hcat == "Drone" && !vin(&V::from(harea), &dt.drone_areas_allowed[name]) { Some("Valkyrie module: passenger vehicles or large drones only".into()) }
                else if dt.allowed_areas.has(name) && !vin(&V::from(harea), &dt.allowed_areas[name][0]) { Some(format!("{name}: only on {}", dt.allowed_areas[name][1].py())) }
                else if dt.needs_on_drone.has(name) && hcat == "Drone" && !names.contains(&dt.needs_on_drone[name].py()) { Some(format!("{name}: needs {} on a drone", dt.needs_on_drone[name].py())) }
                else if is_extra && vin(&V::from(harea), &dt.no_extra_hardpoints) { Some("Microdrones can't add hardpoints".into()) }
                else if is_extra && vin(&V::from(harea), &dt.small_hardpoint_only) && (name != "Small hardpoint" || extra.len() > 1) { Some("Small and mini drones can only add one small hardpoint".into()) }
                else if let Some(e) = excl.clone() { Some(e) }
                else if vin(&V::from(name), &dt.body_rated) && rating != V::Int(body) { Some(format!("Rating must equal the vehicle's Body ({body})")) }
                else if vin(&V::from(name), &dt.rating_max_half_body) && rating > V::Int(body / 2) { Some(format!("Rating up to half the vehicle's Body ({})", body / 2)) }
                else if vin(&V::from(name), &dt.rating_max_2x_body) && rating > V::Int(2 * body) { Some(format!("Rating up to twice the vehicle's Body ({})", 2 * body)) }
                else if stat.truthy() && base.is_some() && V::Int(base.unwrap()) + rated[name].clone() > 9 { Some(format!("{} can't go above 9", stat.py())) }
                else if vin(&V::from(name), &dt.pilot_min_2x) && pilot.is_some() && *pilot.as_ref().unwrap() < V::Int(2) * &rating { Some("Needs Pilot of at least 2 x Rating".into()) }
                else if dt.vmod_hardpoints[name].truthy() && hp > hp_free { Some(format!("Not enough hardpoints on {on}")) }
                else if c.truthy() && used.get(c[0].s()).map(|u| *u > V::Int(body)).unwrap_or(false) && V::Int(2) * &over > spare { Some(format!("Not enough {} mod slots on {on}", c[0].py())) }
                else if dt.cf["use"].has(name) && cf_used > cf_avail { Some(format!("Not enough cargo space on {on}")) }
                else { None };
            if let Some(m) = msg { out.insert(i, m); }
        }
    }
    out
}
static ZERO: V = V::Int(0);

fn mount_clashes(ch: &V, mounted: &BTreeMap<usize, usize>) -> BTreeMap<usize, String> {
    let gear = ch["gear"].l();
    let mut by_weapon: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (&i, &j) in mounted { by_weapon.entry(j).or_default().push(i); }
    let mut out = BTreeMap::new();
    for accs in by_weapon.values() {
        let slot: BTreeMap<usize, String> = accs.iter().map(|&i| (i, data().mounts.get_or(gear[i]["name"].s(), V::from("")).py())).collect();
        let cnt = |m: &str| accs.iter().filter(|i| slot[i] == m).count();
        let free = (cnt("Top") == 0) as usize + (cnt("Under") == 0) as usize;
        for &i in accs {
            let on = gear[i]["contents"].s();
            let s = slot[&i].as_str();
            if ["Top", "Barrel", "Under"].contains(&s) && cnt(s) > 1 { out.insert(i, format!("Two {} accessories on {on}", s.to_lowercase())); }
            else if s == "Top or Under" && cnt("Top or Under") > free { out.insert(i, format!("No free top or under mount on {on}")); }
        }
    }
    for (k, v) in vmod_clashes(ch, mounted) { out.insert(k, v); }
    out
}

/// a gear row's ware grade (blank = Standard)
pub fn grade_of(item: &V) -> String { if item["grade"].truthy() { item["grade"].py() } else { "Standard".to_string() } }

/// what an agent may run on (Hack & Slash p.60): a cyberdeck -> Some(its Device Rating; a custom deck's Core: its Rating),
/// a commlink -> Some(0) (it needs an Agent Box hack, checked in agent_check); anything else None
fn agent_host_dr(item: &V) -> Option<i64> {
    let g = &data().gear[item["name"].s()];
    match g["cat"].s() {
        "Commlink" => Some(0),
        "Cyberdeck" => {
            let dr = if item["name"].s() == "Core" { n(&item["rating"]).int() } else { comm_stats(g).0 };
            (dr > 0).then_some(dr)
        }
        _ => None,
    }
}
/// agent row i on its cyberdeck / agent box: what's wrong with it, if anything (Hack & Slash p.60: Rating at most the deck's
/// Device Rating or the box's Rating; one agent per deck or box at a time)
fn agent_check(ch: &V, on: &BTreeMap<usize, usize>, i: usize, rating: &V) -> Option<String> {
    let gear = ch["gear"].l();
    let j = *on.get(&i)?;
    let contents = gear[i]["contents"].py();
    let r = n(rating).int();
    let qn = |x: &V| if x["qty"].blank() { 1 } else { n(&x["qty"]).int() };
    if data().gear[gear[j]["name"].s()]["cat"].s() == "Commlink" {
        let boxes: Vec<usize> = on.iter().filter(|(_, &h)| h == j).map(|(&k, _)| k).filter(|&k| gear[k]["name"].s() == "Agent Box").collect();
        if boxes.is_empty() { return Some(format!("{contents} isn't an agent box (hack it into one first)")); }
        let b: i64 = boxes.iter().map(|&k| super_n(&gear[k]["rating"])).sum();
        if r > b { return Some(format!("Rating at most {b} (the agent box's Rating)")); }
    } else {
        let dr = agent_host_dr(&gear[j]).unwrap_or(0);
        if r > dr { return Some(format!("Rating at most {dr} (the cyberdeck's Device Rating)")); }
    }
    let agents: i64 = on.iter().filter(|(&k, &h)| h == j && gear[k]["name"].s() == AGENT).map(|(&k, _)| qn(&gear[k])).sum();
    if agents > 1 { return Some(format!("{contents} runs only one agent at a time")); }
    // on a deck it takes a program slot (p.60)
    if data().gear[gear[j]["name"].s()]["cat"].s() == "Cyberdeck" { return slots_msg(ch, on, i); }
    None
}

/// commlink upgrade / hack row i on its commlink: what's wrong with it, if anything
fn comm_check(ch: &V, on: &BTreeMap<usize, usize>, i: usize, name: &str, rating: &V) -> Option<String> {
    let gear = ch["gear"].l();
    let j = *on.get(&i)?;
    let host = gear[j]["name"].py();
    let (dr, dp, fw) = comm_stats(&data().gear[host.as_str()]);
    let hacks = on.iter().filter(|(&k, &h)| h == j && COMM_HACK.contains(&gear[k]["name"].s())).count();
    let r = rating.int();
    if COMM_HACK.contains(&name) && hacks > 1 { return Some(format!("{} is hacked more than once", gear[i]["contents"].py())); }
    if COMM_UPG.contains(&name) && hacks > 0 { return Some(format!("{} has been hacked: it takes no upgrades", gear[i]["contents"].py())); }
    match name {
        "Armorlink" if r > dr => Some(format!("Rating at most {dr} (the commlink's Device Rating)")),
        "Securelink" if r > fw => Some(format!("Rating at most {fw} (the commlink's Firewall)")),
        "Stealthlink" if r > dp => Some(format!("Rating at most {dp} (the commlink's Data Processing)")),
        "Agent Box" if r != dr => Some(format!("Rating {dr} (the commlink's Device Rating)")),
        "Persona Booster" if r != (dr + 1) / 2 => Some(format!("Rating {} (half the commlink's Device Rating, rounded up)", (dr + 1) / 2)),
        _ => None,
    }
}

/// a commlink's notes: the upgrades / hack on it (Hack & Slash p.44)
fn comm_notes(ch: &V, on: &BTreeMap<usize, usize>, j: usize) -> String {
    let gear = ch["gear"].l();
    let sum = |n: &str| on.iter().filter(|(&k, &h)| h == j && gear[k]["name"].s() == n).map(|(&k, _)| super_n(&gear[k]["rating"])).sum::<i64>();
    let has = |n: &str| on.iter().any(|(&k, &h)| h == j && gear[k]["name"].s() == n);
    let mut s = String::new();
    let (a, se, st) = (sum("Armorlink"), sum("Securelink"), sum("Stealthlink"));
    if a > 0 { s += &format!("Armorlink: +{a} dice vs Matrix damage. "); }
    if se > 0 { s += &format!("Securelink: +{se} Firewall vs Hack actions. "); }
    if st > 0 { s += &format!("Stealthlink: Sleaze {st} (stealth only). "); }
    for h in COMM_HACK { if has(h) { s += &format!("Hacked into: {h}. "); } }
    s
}
fn super_n(v: &V) -> i64 { n(v).int() }

/// how many devices implant row j holds (quantities count)
fn implanted(ch: &V, on: &BTreeMap<usize, usize>, j: usize) -> i64 {
    let gear = ch["gear"].l();
    on.iter().filter(|(&k, &h)| h == j && implant_kind(gear[k]["name"].s()).is_some()).map(|(&k, _)| qty1(&gear[k])).sum()
}
/// an implant's notes: the device in it; a commlink below Device Rating 5 isn't usually implanted (Core p.283)
fn implant_notes(ch: &V, on: &BTreeMap<usize, usize>, j: usize) -> String {
    let gear = ch["gear"].l();
    let mut s = String::new();
    for (&k, _) in on.iter().filter(|(&k, &h)| h == j && implant_kind(gear[k]["name"].s()).is_some()) {
        let g = &data().gear[gear[k]["name"].s()];
        let dr = comm_stats(g).0;
        s += &format!("Holds: {}{}. ", gear[k]["name"].py(), if dr > 0 { format!(" (Device Rating {dr})") } else { String::new() });
        if g["cat"].s() == "Commlink" && dr < 5 { s += "Commlinks below Device Rating 5 usually aren't implanted (Core p.283). "; }
    }
    if gear[j]["name"].s() == "Commlink implant" { s += "Includes a sim module. "; }
    s
}

/// Core p.289: the attribute increases, one per attribute
pub const LIMB_INC: [(&str, &str); 2] = [("Strength", "Cyberlimb attribute increase (Strength)"), ("Agility", "Cyberlimb attribute increase (Agility)")];
/// a full cyberlimb (it has Strength and Agility of its own: arm, leg, torso, not partial limbs or skulls, Core p.289, Body Shop p.43)
pub fn is_full_limb(name: &str) -> bool { data().data["host_accepts"][name].l().iter().any(|k| k.s() == "full") }
/// full limb row -> its (Strength, Agility): 2, or custom fitted the user's unaugmented value up to the fitting's Rating
/// (Body Shop p.44-45), plus the attribute increases fitted to it; and increase rows that take it above the user's + 4
fn limb_attrs(ch: &V, mounted: &BTreeMap<usize, usize>, user: &(V, V)) -> (BTreeMap<usize, (V, V)>, BTreeMap<usize, String>) {
    let gear = ch["gear"].l();
    let qty_of = |it: &V| { let q = &it["qty"]; if q.blank() || (q.is_num() && q.num() == 0.0) { V::Int(1) } else { n(q) } };
    let mut out = BTreeMap::new();
    let dt_ = data();
    let (redliner, pairs, red_bonus) = (has_quality(ch, "positive", "Redliner"), limb_pairs(ch), pair_bonus(ch));
    for (j, h) in gear.iter().enumerate() {
        if !is_full_limb(h["name"].s()) { continue; }
        let on_it: Vec<&V> = mounted.iter().filter(|(_, &k)| k == j).map(|(&i, _)| &gear[i]).collect();
        let fits: Vec<&&V> = on_it.iter().filter(|it| it["name"].s() == CUSTOM_FIT).collect();
        let fit_r = fits.iter().fold(V::Int(0), |a, it| a + n(&it["rating"]));
        let base = |u: &V| if fits.is_empty() { V::Int(2) } else { vmax(&V::Int(2), &vmin(&fit_r, u)) };
        let inc = |nm: &str| on_it.iter().filter(|it| it["name"].s() == nm).fold(V::Int(0), |a, it| a + n(&it["rating"]) * qty_of(it));
        // Redliner: a paired limb +1 Strength and Agility per pair, at most +2 (Body Shop p.168)
        let red = if redliner && match dt_.data["limb_group"][h["name"].s()].s() { "arm" => pairs.0, "leg" | "lowerbody" => pairs.1, _ => false } { V::Int(red_bonus) } else { V::Int(0) };
        out.insert(j, (base(&user.0) + inc(LIMB_INC[0].1) + red.clone(), base(&user.1) + inc(LIMB_INC[1].1) + red));
    }
    let mut clash = BTreeMap::new();
    for (&i, &j) in mounted {
        let Some(v) = out.get(&j) else { continue; };
        for (k, (a, nm)) in LIMB_INC.iter().enumerate() {
            let (have, u) = if k == 0 { (&v.0, &user.0) } else { (&v.1, &user.1) };
            if gear[i]["name"].s() == *nm && *have > u + &V::Int(4) {
                clash.insert(i, format!("Limb {a} {}: at most {} (your {a} + 4)", fmt_num(have), fmt_num(&(u + &V::Int(4)))));
            }
        }
    }
    (out, clash)
}

/// Capacity hosts: row -> (Capacity used, Capacity incl. Bulk modification), and items in an over-full host -> their status
fn capacity_use(ch: &V, mounted: &BTreeMap<usize, usize>) -> (BTreeMap<usize, (V, V)>, BTreeMap<usize, String>) {
    let gear = ch["gear"].l();
    let dt = data();
    let qty_of = |it: &V| { let q = &it["qty"]; if q.blank() || (q.is_num() && q.num() == 0.0) { V::Int(1) } else { n(q) } };
    let mut cap: BTreeMap<usize, (V, V)> = BTreeMap::new();
    for (j, w) in gear.iter().enumerate() {
        let g = &dt.gear[w["name"].s()];
        if is_cap_host(g) { cap.insert(j, (V::Int(0), V::Int(cap_text(g).parse::<i64>().unwrap_or(0)))); }
    }
    for (&i, &j) in mounted {
        let it = &gear[i];
        let g = &dt.gear[it["name"].s()];
        if !is_cap_item(g) { continue; }
        let Some(e) = cap.get_mut(&j) else { continue; };
        let (r, q) = (n(&it["rating"]), qty_of(it));
        if cap_text(g) == "+Rating" { e.1 = &e.1 + &(&r * &q); } else { e.0 = &e.0 + &(cap_cost(g, &r) * q); }
    }
    let mut clash = BTreeMap::new();
    for (&i, &j) in mounted {
        if !is_cap_item(&dt.gear[gear[i]["name"].s()]) { continue; }
        if let Some((used, max)) = cap.get(&j) {
            if used > max { clash.insert(i, format!("Not enough Capacity in {} ({} of {} used)", gear[j]["name"].py(), fmt_num(used), fmt_num(max))); }
        }
    }
    (cap, clash)
}

/// the user's unaugmented Strength and Agility (custom fitting, Body Shop p.44-45)
pub fn custom_fit_attrs(ch: &V, manual: bool) -> (V, V) {
    let nat = |a: &str| {
        let x = &ch["attributes"][a];
        if manual { if x["set"].blank() { V::Int(1) } else { n(&x["set"]) } } else { V::Int(1) + n(&x["adj"]) + n(&x["pts"]) + n(&x["karma"]) }
    };
    (nat("Strength"), nat("Agility"))
}
/// the highest custom-fitting Rating: the higher of Strength and Agility (the Rating runs from 2)
pub fn custom_fit_max(ch: &V, manual: bool) -> V { let (s, a) = custom_fit_attrs(ch, manual); vmax(&s, &a) }
/// Body Shop p.45: 7,000¥ per point of Strength and Agility above 2, each counted up to the Rating
fn custom_fit_cost(attrs: &(V, V), rating: &V) -> V {
    let pt = |x: &V| vmax(&V::Int(0), &(vmin(rating, x) - 2));
    (pt(&attrs.0) + pt(&attrs.1)) * 7000
}

/// Custom fitted cyberlimb row -> problem with the limb it's on: used grade, or fitted twice (Body Shop p.45); the limb is
/// the first row with that name, as in the spreadsheet
fn fit_clashes(ch: &V) -> BTreeMap<usize, String> {
    let gear = ch["gear"].l();
    let mut out = BTreeMap::new();
    let mut first: BTreeMap<String, usize> = BTreeMap::new();
    for (j, w) in gear.iter().enumerate() { if hosts_ok(CUSTOM_FIT, w) { first.entry(w["name"].s().to_lowercase()).or_insert(j); } }
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for it in gear { if it["name"].s() == CUSTOM_FIT && it["contents"].truthy() { *count.entry(it["contents"].py().trim().to_lowercase()).or_default() += 1; } }
    for (i, it) in gear.iter().enumerate() {
        if it["name"].s() != CUSTOM_FIT || !it["contents"].truthy() { continue; }
        let k = it["contents"].py().trim().to_lowercase();
        let Some(&j) = first.get(&k) else { continue; };
        if gear[j]["grade"].s() == "Used" { out.insert(i, "Used-grade limbs can't be custom fitted".to_string()); }
        else if count[&k] > 1 { out.insert(i, format!("{} is custom fitted twice", gear[j]["name"].py())); }
    }
    out
}

/// Fit accessory row i to host row j: set its contents and move it below the host and its other accessories.
pub fn attach_accessory(ch: &mut V, i: usize, j: usize) -> usize {
    // what's fitted to the row (an implanted commlink's upgrades ...) goes with it, in its order
    let on = mounted_on(ch);
    let mut block = vec![i];
    let mut k = 0;
    while k < block.len() {
        let p = block[k];
        let more: Vec<usize> = on.iter().filter(|(&c, &h)| h == p && !block.contains(&c) && c != j).map(|(&c, _)| c).collect();
        block.extend(more); k += 1;
    }
    block[1..].sort();
    if block.contains(&j) { block = vec![i]; }          // never move a row under something fitted to it
    let mut rows: Vec<V> = block.iter().map(|&b| ch["gear"][b].clone()).collect();
    let mut del = block.clone(); del.sort(); del.reverse();
    for &d in &del { ch["gear"].lm().remove(d); }
    let j = j - block.iter().filter(|&&b| b < j).count();
    rows[0].set("contents", ch["gear"][j]["name"].clone());
    // gear in a piece of ware takes its grade (the same-grade rule)
    if is_cap_item(&data().gear[rows[0]["name"].s()]) && rows[0]["name"].s() != CUSTOM_FIT { rows[0].set("grade", ch["gear"][j]["grade"].clone()); }
    let mut k = j + 1;
    while k < ch["gear"].len() && is_accessory(&ch["gear"][k]) && mounted_on(ch).get(&k) == Some(&j) { k += 1; }
    for (n_, r) in rows.into_iter().enumerate() { ch["gear"].lm().insert(k + n_, r); }
    k
}
/// the outermost host of a row (an upgrade on a commlink in a commlink implant: the implant); itself if not fitted
pub fn root_host(on: &BTreeMap<usize, usize>, i: usize) -> usize {
    let (mut r, mut n_) = (i, 0);
    while let Some(&h) = on.get(&r) { if h == i || n_ > 20 { break; } r = h; n_ += 1; }
    r
}

/// (label, row) for every row an accessory of this category fits on; repeated names get #1, #2 ...
pub fn host_choices(ch: &V, acc_cat: &str) -> Vec<(String, usize)> {
    let gear = ch["gear"].l();
    let idx: Vec<usize> = (0..gear.len()).filter(|&j| hosts_ok(acc_cat, &gear[j])).collect();
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    for &j in &idx { *total.entry(gear[j]["name"].s().to_string()).or_default() += 1; }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    idx.iter().map(|&j| {
        let nm = gear[j]["name"].s().to_string();
        let c = { let e = seen.entry(nm.clone()).or_default(); *e += 1; *e };
        (if total[&nm] > 1 { format!("{nm} #{c}") } else { nm }, j)
    }).collect()
}

// ---------------------------------------------------------------- becoming Mundane
/// What a character has that a Mundane can't keep (user's request, Dec 2026): choosing Mundane / Magic priority E removes it, which
/// gives back what it cost. Kept: Magic points (Adjustment Points / Karma) with Astral Sensitive / Explorer / Spark, the Astral skill
/// with Sensitive / Explorer (Deus ex Arcana p.116), transhumanism (mundanes only), gear (foci and reagents can still be owned).
fn mundane_plan(ch: &V) -> (Vec<String>, bool, bool) {
    let pos = ch["positive"].l();
    let talent = pos.iter().any(|q| has(&ASTRAL_TALENTS, q["name"].s()));
    let astral_ok = pos.iter().any(|q| q["name"].s() == "Astral Sensitive" || q["name"].s() == "Astral Explorer");
    let mg = &ch["magic"];
    let mut out = vec![];
    let count = |k: &str, one: &str, many: &str, out: &mut Vec<String>| {
        let c = mg[k].l().iter().filter(|x| x.truthy() && !(x.is_dict() && !x["name"].truthy())).count();
        if c > 0 { out.push(if c == 1 { format!("1 {one}") } else { format!("{c} {many}") }); }
    };
    count("spells", "spell", "spells", &mut out);
    count("formulas", "alchemical formula", "alchemical formulas", &mut out);
    count("preparations", "alchemical preparation", "alchemical preparations", &mut out);
    count("spirits", "spirit", "spirits", &mut out);
    count("sprites", "sprite", "sprites", &mut out);
    count("powers", "adept power", "adept powers", &mut out);
    count("forms", "complex form", "complex forms", &mut out);
    count("metamagics", "metamagic", "metamagics", &mut out);
    if n(&ch["init_pp"]).truthy() { out.push(format!("Initiate grades taken as power points: {}", fmt_num(&n(&ch["init_pp"])))); }
    if mg["tradition"].truthy() { out.push(format!("Tradition: {}", mg["tradition"].py())); }
    if mg["mentor"].truthy() { out.push(format!("Mentor spirit: {}", mg["mentor"].py())); }
    if n(&mg["mystic_pp"]).truthy() { out.push(format!("Magic put into powers: {}", fmt_num(&n(&mg["mystic_pp"])))); }
    if n(&mg["pb_pp"]).truthy() || n(&mg["pb_picks"]).truthy() { out.push("Point Buy power points / spells bought with CP".into()); }
    let m = &ch["attributes"]["Magic/Resonance"];
    let pts = ["adj", "pts", "karma", "other"].iter().map(|k| n(&m[*k]).int()).sum::<i64>();
    if !talent && (pts != 0 || n(&m["set"]).truthy()) { out.push("Points / Karma in Magic / Resonance".into()); }
    for sk in data().skills.l() {
        let req = sk["req"].s();
        if !(req == "MAG" || req == "RES" || (req == "AST" && !astral_ok)) { continue; }
        let x = &ch["skills"][sk["name"].s()];
        if n(&x["pts"]).truthy() || n(&x["karma"]).truthy() || n(&x["set"]).truthy() || x["spec"].truthy() { out.push(format!("{} skill", sk["name"].py())); }
    }
    if n(&ch["initiation"]).truthy() { out.push(format!("{} grade {}", if ch["magic_type"].s() == "Technomancer" { "Submersion" } else { "Initiation" }, fmt_num(&n(&ch["initiation"])))); }
    for k in ["positive", "negative"] {
        for q in ch[k].l() { if qual_needs_unmet(q["name"].s(), "Mundane").is_some() { out.push(format!("Quality: {}", q["name"].py())); } }
    }
    (out, talent, astral_ok)
}
/// what a Magic / Resonance type can have (user's request, Dec 2026): (spells and tradition; adept powers; complex forms; Magic put into
/// powers; mentor spirit). No type chosen: everything. The Magic page shows only these; a type change removes the rest (type_plan)
pub fn type_uses(mt: &str) -> (bool, bool, bool, bool, bool) {
    match mt {
        "Full Magician" | "Aspected Magician" => (true, false, false, false, true),
        "Adept" => (false, true, false, false, true),
        "Mystic Adept" => (true, true, false, true, true),
        "Technomancer" => (false, false, true, false, false),
        "Mundane" => (false, false, false, false, false),
        _ => (true, true, true, true, true),
    }
}
/// changing the Magic / Resonance type to `mt` (not Mundane: see mundane_plan): what the new type can't have, as lines for the question
/// (empty: nothing to ask); clear_for_type() removes them, which gives back what they cost
pub fn type_plan(ch: &V, mt: &str) -> Vec<String> {
    if mt == "Mundane" { return mundane_plan(ch).0; }
    let (sp, pw, cf, my, me) = type_uses(mt);
    let mg = &ch["magic"];
    let mut out = vec![];
    let count = |k: &str, one: &str, many: &str, out: &mut Vec<String>| {
        let c = mg[k].l().iter().filter(|x| x.truthy() && !(x.is_dict() && !x["name"].truthy())).count();
        if c > 0 { out.push(if c == 1 { format!("1 {one}") } else { format!("{c} {many}") }); }
    };
    if !sp { count("spells", "spell", "spells", &mut out); count("formulas", "alchemical formula", "alchemical formulas", &mut out);
             count("preparations", "alchemical preparation", "alchemical preparations", &mut out); count("spirits", "spirit", "spirits", &mut out); }
    if !cf { count("sprites", "sprite", "sprites", &mut out); }
    if !sp && mg["tradition"].truthy() { out.push(format!("Tradition: {}", mg["tradition"].py())); }
    if !pw { count("powers", "adept power", "adept powers", &mut out); }
    if !cf { count("forms", "complex form", "complex forms", &mut out); }
    if !me && mg["mentor"].truthy() { out.push(format!("Mentor spirit: {}", mg["mentor"].py())); }
    if !my && n(&mg["mystic_pp"]).truthy() { out.push(format!("Magic put into powers: {}", fmt_num(&n(&mg["mystic_pp"])))); }
    if !pw && n(&mg["pb_pp"]).truthy() { out.push(format!("Point Buy power points: {}", fmt_num(&n(&mg["pb_pp"])))); }
    if !pw && n(&ch["init_pp"]).truthy() { out.push(format!("Initiate grades taken as power points: {}", fmt_num(&n(&ch["init_pp"])))); }
    // transhumanism is for mundanes only (Companion p.146)
    if !mt.is_empty() && n(&ch["transhuman"]).truthy() { out.push(format!("Transhumanism grade {}", fmt_num(&n(&ch["transhuman"])))); }
    for m in mg["metamagics"].l() { if metamagic(m["name"].s()).map(|d| metamagic_unmet(&d, mt).is_some()).unwrap_or(false) { out.push(format!("Metamagic: {}", m["name"].py())); } }
    if !sp && !cf && n(&mg["pb_picks"]).truthy() { out.push(format!("Point Buy spells / forms bought with CP: {}", fmt_num(&n(&mg["pb_picks"])))); }
    for nm in type_skills_lost(ch, mt) { out.push(format!("{nm} skill")); }
    // initiation and submersion are one grade: it means the other thing across Awakened / technomancer
    let was_tm = ch["magic_type"].s() == "Technomancer";
    if n(&ch["initiation"]).truthy() && ch["magic_type"].truthy() && was_tm != (mt == "Technomancer") {
        out.push(format!("{} grade {}", if was_tm { "Submersion" } else { "Initiation" }, fmt_num(&n(&ch["initiation"]))));
    }
    for k in ["positive", "negative"] {
        for q in ch[k].l() { if qual_needs_unmet(q["name"].s(), mt).is_some() { out.push(format!("Quality: {}", q["name"].py())); } }
    }
    out
}
/// the Magic / Resonance skills with anything in them that type `mt` can't learn (Sorcery / Conjuring / Enchanting magicians, Astral the
/// Awakened, Tasking technomancers)
fn type_skills_lost(ch: &V, mt: &str) -> Vec<String> {
    let mut out = vec![];
    for sk in data().skills.l() {
        let req = sk["req"].s();
        let ok = match req { "MAG" => has(&MAGICIANS, mt), "AST" => has(&ASTRAL, mt), "RES" => mt == "Technomancer", _ => true };
        if ok || mt.is_empty() { continue; }
        let x = &ch["skills"][sk["name"].s()];
        if n(&x["pts"]).truthy() || n(&x["karma"]).truthy() || n(&x["set"]).truthy() || x["spec"].truthy() { out.push(sk["name"].py()); }
    }
    out
}
/// remove what type `mt` can't have (see type_plan); call before setting the new type
pub fn clear_for_type(ch: &mut V, mt: &str) {
    if mt == "Mundane" { clear_magic(ch); return; }
    let (sp, pw, cf, my, me) = type_uses(mt);
    let base = new_character();
    let mut reset = |k: &str| { let v = base["magic"][k].clone(); ch["magic"].set(k, v); };
    if !sp { reset("spells"); reset("tradition"); reset("formulas"); reset("preparations"); reset("spirits"); }
    if !cf { reset("sprites"); }
    if mt != "Mystic Adept" { reset("mentor_side"); }
    if !pw { reset("powers"); reset("pb_pp"); }
    if !cf { reset("forms"); }
    if !sp && !cf { reset("pb_picks"); }
    if !me { reset("mentor"); reset("mentor_side"); reset("mentor_choice"); }
    if !my { reset("mystic_pp"); }
    if !pw { ch.set("init_pp", 0); }
    if !mt.is_empty() { ch.set("transhuman", 0); }
    let keep: Vec<V> = ch["magic"]["metamagics"].l().iter().filter(|m| !metamagic(m["name"].s()).map(|d| metamagic_unmet(&d, mt).is_some()).unwrap_or(false)).cloned().collect();
    ch["magic"].set("metamagics", V::List(keep));
    for nm in type_skills_lost(ch, mt) { ch["skills"].set(nm.as_str(), base["skills"][nm.as_str()].clone()); }
    let was_tm = ch["magic_type"].s() == "Technomancer";
    if ch["magic_type"].truthy() && was_tm != (mt == "Technomancer") { ch.set("initiation", 0); }
    for k in ["positive", "negative"] {
        let keep: Vec<V> = ch[k].l().iter().filter(|q| qual_needs_unmet(q["name"].s(), mt).is_none()).cloned().collect();
        ch.set(k, V::List(keep));
    }
}
/// what a Mundane may still use: (Magic points: Astral Sensitive / Explorer / Spark; the Astral skill: Sensitive / Explorer), Deus ex Arcana p.116
pub fn mundane_allows(ch: &V) -> (bool, bool) { let (_, t, a) = mundane_plan(ch); (t, a) }
/// what choosing Mundane would remove (empty: nothing to ask about)
pub fn magic_to_remove(ch: &V) -> Vec<String> { mundane_plan(ch).0 }
/// remove everything a Mundane can't have (see `mundane_plan`)
pub fn clear_magic(ch: &mut V) {
    let (_, talent, astral_ok) = mundane_plan(ch);
    let base = new_character();
    for k in ["tradition", "mentor", "mentor_side", "mentor_choice", "mystic_pp", "pb_pp", "pb_picks", "spells", "formulas", "preparations", "powers", "forms", "metamagics", "spirits", "sprites"] { ch["magic"].set(k, base["magic"][k].clone()); }
    if !talent { for k in ["adj", "pts", "karma", "other", "set"] { ch["attributes"]["Magic/Resonance"].set(k, base["attributes"]["Magic/Resonance"][k].clone()); } }
    for sk in data().skills.l() {
        let req = sk["req"].s();
        if req == "MAG" || req == "RES" || (req == "AST" && !astral_ok) { ch["skills"].set(sk["name"].s(), base["skills"][sk["name"].s()].clone()); }
    }
    ch.set("initiation", 0);
    ch.set("init_pp", 0);
    for k in ["positive", "negative"] {
        let keep: Vec<V> = ch[k].l().iter().filter(|q| qual_needs_unmet(q["name"].s(), "Mundane").is_none()).cloned().collect();
        ch.set(k, V::List(keep));
    }
}

// ---------------------------------------------------------------- character
pub fn new_character() -> V {
    let dt = data();
    let mut pr = V::dict();
    for (k, _) in PRIO_CATS { pr.set(k, ""); }
    let mut attrs = V::dict();
    for a in &dt.all_attrs { attrs.set(a, d! {"adj" => 0, "pts" => 0, "karma" => 0, "other" => 0, "maxmod" => 0, "set" => ""}); }
    let mut sk = V::dict();
    for s in dt.skills.l() { sk.set(s["name"].s(), d! {"pts" => 0, "karma" => 0, "spec" => "", "spec_paid" => "", "set" => ""}); }
    d! {
        "version" => 1, "name" => "", "player" => "", "concept" => "", "metatype" => "", "collective" => "", "magic_type" => "", "method" => "Priority",
        "real_name" => "", "gender" => "", "age" => "", "size" => "", "weight" => "",
        "manual" => false, "manual_karma" => 0, "manual_tke" => 0, "manual_nuyen" => 0, "prime" => false, "prime_karma" => "", "shield_max" => "", "gm_rules" => V::dict(), "gm_all" => false,
        "priorities" => pr, "pointbuy" => d! {"metatype" => 0, "attributes" => 0, "skills" => 0, "resources" => 0},
        "attributes" => attrs, "skills" => sk, "knowledge" => V::list(), "positive" => V::list(), "negative" => V::list(),
        "contacts" => V::list(), "martial_arts" => V::list(), "transhuman" => 0, "initiation" => 0, "init_pp" => 0, "missions" => true,
        "karma_to_nuyen" => 0, "other_karma" => 0,
        "magic" => d! {"tradition" => "", "mentor" => "", "mentor_side" => "", "mentor_choice" => "", "mystic_pp" => 0, "pb_pp" => 0, "pb_picks" => 0, "spells" => V::list(), "formulas" => V::list(), "preparations" => V::list(), "powers" => V::list(), "forms" => V::list(), "metamagics" => V::list(), "spirits" => V::list(), "sprites" => V::list()},
        "gear" => V::list(), "lifestyle" => "", "months" => 0, "notes" => "",
        "career" => d! {"finished" => false, "start_date" => "", "karma_log" => V::list(), "nuyen_log" => V::list()}
    }
}

/// Fill in keys a saved file may be missing (older version, hand edits).
pub fn normalize(mut ch: V) -> V {
    let base = new_character();
    for (k, v) in base.d().unwrap() {
        if !ch.has(k) { ch.set(k, v.clone()); }
        else if v.is_dict() && ch[k.as_str()].is_dict() {
            for (kk, vv) in v.d().unwrap() { if !ch[k.as_str()].has(kk) { ch[k.as_str()].set(kk, vv.clone()); } }
        }
    }
    for a in &data().all_attrs {
        for (kk, vv) in base["attributes"][a.as_str()].d().unwrap() {
            if !ch["attributes"][a.as_str()].has(kk) { ch["attributes"][a.as_str()].set(kk, vv.clone()); }
        }
    }
    for s in data().skills.l() {
        let nm = s["name"].s();
        if !ch["skills"].has(nm) { ch["skills"].set(nm, base["skills"][nm].clone()); }
        for (kk, vv) in base["skills"][nm].d().unwrap() { if !ch["skills"][nm].has(kk) { ch["skills"][nm].set(kk, vv.clone()); } }
    }
    let keep = |v: &V, f: &dyn Fn(&V) -> bool| V::List(v.l().iter().filter(|x| f(x)).cloned().collect());
    ch["positive"] = keep(&ch["positive"], &|q| q["name"].truthy());
    ch["negative"] = keep(&ch["negative"], &|q| q["name"].truthy());
    ch["martial_arts"] = keep(&ch["martial_arts"], &|m| m["style"].truthy());
    ch["magic"]["spells"] = keep(&ch["magic"]["spells"], &|x| x.truthy());
    ch["magic"]["forms"] = keep(&ch["magic"]["forms"], &|x| x.truthy());
    ch["magic"]["powers"] = keep(&ch["magic"]["powers"], &|p| p["name"].truthy());
    ch
}

// ---------------------------------------------------------------- one gear row (build.py ~line 1353)
struct Ctx { manual: bool, adapsin: bool, incompat: V, names: V, recorders: V, sins: V, hosts: V, go: V, gos: V, mount_clash: BTreeMap<usize, String>,
             fit_clash: BTreeMap<usize, String>, fit_attrs: (V, V),
             cap: BTreeMap<usize, (V, V)>, cap_clash: BTreeMap<usize, String>, on: BTreeMap<usize, usize>,
             groups: BTreeMap<String, usize>, sides: BTreeMap<(String, String), usize>,
             limb: BTreeMap<usize, (V, V)>, limb_clash: BTreeMap<usize, String>, dr: BTreeMap<String, i64>,
             wrist: BTreeMap<String, usize>, wrist_n: usize }

fn rated(txt: &str, rating: &V) -> String {          // "(Rating/2)P" -> the chosen rating filled in, rounded up (Core p.250 bows)
    if txt.is_empty() || *rating <= 0 { return txt.to_string(); }
    let subs: [(&str, Box<dyn Fn(&V) -> V>); 7] = [
        ("(Rating +1)/2", Box::new(|r| roundup(&((r + 1) / 2)))), ("(Rating/2)+1", Box::new(|r| roundup(&(r / 2)) + 1)),
        ("(Rating+2)", Box::new(|r| r + 2)), ("(Rating/2)", Box::new(|r| roundup(&(r / 2)))), ("(Rating/3)", Box::new(|r| roundup(&(r / 3)))),
        ("(Rating/4)", Box::new(|r| roundup(&(r / 4)))), ("(Rating)", Box::new(|r| r.clone()))];
    let mut t = txt.to_string();
    for (a, f) in subs.iter() { t = t.replace(a, &fmt_num(&f(rating))); }
    t
}

fn gear_row(item: &V, ch: &V, ctx: &Ctx, i: usize) -> V {
    let dt = data();
    let g = dt.gear.get(item["name"].s());
    let mut out = d! {"found" => !g.is_none(), "name" => item.get_or("name", V::from(""))};
    if g.is_none() {
        out.update(&d! {"cat" => "", "area" => "", "avail" => 0, "legal" => "", "unit" => 0, "total" => 0, "ess" => 0, "bonus_attr" => "",
            "bonus" => 0, "init" => 0, "defense" => 0, "notes" => "", "dv" => "", "ar" => "", "page" => "", "play" => 0,
            "status" => if item["name"].truthy() { "Not in the gear list" } else { "" }});
        return out;
    }
    let rating = n(&item["rating"]);
    let qv = &item["qty"];
    let qty = if qv.blank() || (qv.is_num() && qv.num() == 0.0) { V::Int(1) } else { n(qv) };
    // fitted to a stack (user's choice, Dec 2026: "on all of them"): on each of the host's items, so bought once per host item
    // worn (user's request, Dec 2026): armor / clothing / helmets / shields count toward Defense Rating only while worn; a row
    // without the choice is worn; something fitted to armor goes with it
    // (the Armor tab's gear; shields on the Weapons tab always count, as in the spreadsheet)
    // weapons and shields: in use (same field); only a shield's counts for Defense Rating (Weapons tab, user's request Dec 2026)
    let qty_sheet = if item["qty"].blank() { V::Int(1) } else { n(&item["qty"]) };          // as the sheet's quantity (blank = 1)
    let worn = if item["name"].s() == WRIST_SHIELD { is_worn(item) }          // deployed (it sits in a cyberarm, which has no choice)
        else { !["Armor", "Weapons"].contains(&dt.area_tab.get_or(g["area"].s(), V::from("Misc")).s()) || is_worn(ctx.on.get(&i).map(|&h| &ch["gear"][h]).unwrap_or(item)) };
    // an agent / program / skillsoft is one program, whatever it runs on (the sheet doesn't multiply it either)
    // ... and a device in an implant is one device (implants are one per row)
    let host_qty = ctx.on.get(&i).filter(|_| ![Some(AGENT.to_string()), Some(PROGRAM.into()), Some(SKILLSOFT.into())].contains(&acc_kind(item["name"].s())) && implant_kind(item["name"].s()).is_none()).map(|&h| { let hv = &ch["gear"][h]["qty"]; if hv.blank() || (hv.is_num() && hv.num() == 0.0) { V::Int(1) } else { n(hv) } }).unwrap_or(V::Int(1));
    let gcat = g["cat"].s().to_string();
    let ware = has(&WARE_CATS, &gcat);
    let grade_name = if item["grade"].truthy() { item["grade"].py() } else { "Standard".to_string() };
    let gr = dt.grade.get_or(&grade_name, dt.grade["Standard"].clone());
    let avail = roundup(&vround(&(n(&g["avail"]) + n(&g["avail_r"]) * &rating), 6)) + if ware { gr["avail"].clone() } else { V::Int(0) };
    let name = g["name"].s().to_string();
    let contents = if item["contents"].truthy() { item["contents"].py() } else { String::new() };
    let inj = dt.inj_doses.has(&name);
    let cg = dt.gear.get(&contents);
    let is_drug = vin(&V::from(contents.as_str()), &dt.inj_extra) || (!cg.is_none() && cg["area"].s() == "Drugs");
    let contents_cost = if inj && is_drug && !cg.is_none() { &dt.inj_doses[name.as_str()] * &n(&cg["cost"]) } else { V::Int(0) };
    let fit = if name == CUSTOM_FIT { custom_fit_cost(&ctx.fit_attrs, &rating) } else { V::Int(0) };          // Body Shop p.45
    let unit = (n(&g["cost"]) + n(&g["cost_r"]) * &rating + fit) * if ware { gr["cost"].clone() } else { V::Int(1) } + contents_cost;
    // a designed vehicle: price (with its mods), Availability and stats from its design (ShadowrunBAV)
    let designed = if name == DESIGNED && item["design"].is_dict() { Some(evaluate_design(&item["design"])) } else { None };
    let (avail, unit, design_legal) = match &designed {
        Some(Ok(rep)) => { let (a, l) = split_avail(&rep.availability); (V::Int(a), V::Int(rep.total_cost), Some(l)) }
        _ => (avail, unit, None),
    };
    let adapsin = ctx.adapsin && has(&CYBER_CATS, &gcat);
    let ess_mult = if ware { &gr["ess"] - if adapsin { V::Float(0.1) } else { V::Int(0) } } else { V::Int(1) };
    let unit_ess = (n(&g["ess"]) + n(&g["ess_r"]) * &rating) * &ess_mult;
    let in_host = is_cap_item(g) && !contents.is_empty();          // in a cyberlimb / cybereyes ...: Capacity, not Essence
    let ess = if item["capacity"].truthy() || in_host { V::Int(0) } else { vround(&unit_ess, 5) * &qty };
    let play = if item["in_play"].truthy() && ch["career"]["finished"].truthy() { V::Int(1) } else { V::Int(0) };
    let bonus_attr = opt_str(&g["battr"]);
    let bonus = if !bonus_attr.is_empty() { n(&g["bb"]) + n(&g["br"]) * &rating } else { V::Int(0) };
    let init = n(&g["ib"]) + n(&g["ir"]) * &rating;
    let mut notes = String::new();
    let label = item["label"].s().trim().to_string();
    if !label.is_empty() { notes += &format!("Name: {label}. "); }
    if inj && !contents.is_empty() { notes += &format!("Loaded: {contents} x{}. ", dt.inj_doses[name.as_str()].py()); }
    if name == "Fake license" && !contents.is_empty() { notes += &format!("On SIN: {contents}. "); }
    let sided = is_sided(&name);
    let group = limb_group(&name);
    if sided && !contents.is_empty() { notes += &format!("{contents} side. "); }
    let kind = acc_kind(&name).unwrap_or_default();
    let acc = acc_host(&kind);
    if acc.is_some() && !contents.is_empty() { notes += &format!("On: {contents}. "); }
    if let Some((used, max)) = ctx.cap.get(&i) { if *used > 0 { notes += &format!("Capacity {} of {} used. ", fmt_num(used), fmt_num(max)); } }
    if let Some((s, a)) = ctx.limb.get(&i) { notes += &format!("Strength {}, Agility {}. ", fmt_num(s), fmt_num(a)); }
    if g["cat"].s() == "Commlink" { notes += &comm_notes(ch, &ctx.on, i); }
    if IMPLANTS.iter().any(|x| x.1 == name) { notes += &implant_notes(ch, &ctx.on, i); }
    if name == DESIGNED && item["design"].is_dict() {
        if let Ok(rep) = evaluate_design(&item["design"]) { notes += &format!("Designed: {}. ", design_stat_text(&rep)); }
    }
    if ware {
        notes += &format!("{grade_name}: Essence {}%{}, Cost {}%, Avail {}. ", vround0(&(&ess_mult * 100)).py(), if adapsin { " (Adapsin -10)" } else { "" },
                          vround0(&(&gr["cost"] * 100)).py(), fmt_signed(gr["avail"].int()));
    }
    notes += &opt_str(&g["stats"]);
    let (rmin, rmax) = (n(&g["rmin"]), n(&g["rmax"]));
    let hw = name == "Skill hardwires" || name == "Reflex recorder (Skill)";
    let sin_id = name == "Fake SIN" || name == "Fake license";
    let (go, gos) = (name == GO_ATTR, name == GO_SKILL);
    let lic_sin = if name == "Fake license" && !contents.is_empty() { ctx.sins.get(&contents.to_lowercase()).clone() } else { V::None };
    let st: String = if item["in_play"].truthy() && !ch["career"]["finished"].truthy() { "Bought in play: finish creation on the Career page first".into() }
        else if ctx.incompat[name.as_str()].truthy() { format!("Incompatible with {}", ctx.incompat[name.as_str()].py()) }
        else if hw && contents.is_empty() { "Choose the skill".into() }
        // an arm / leg / part: one per row, Left or Right
        else if sided && contents.is_empty() { "Choose Left or Right".into() }
        else if sided && !contents.eq_ignore_ascii_case("Left") && !contents.eq_ignore_ascii_case("Right") { "Left or Right".into() }
        else if sided && qty > 1 { "One limb per row (no quantity)".into() }
        // one arm part and one leg part per side (a full limb includes its lower parts), the lower body replacement replaces
        // both legs, one pair of cybereyes and of cyberears (they come as a pair: no quantity)
        else if (group == "eyes" || group == "ears") && qty > 1 { "One pair (no quantity)".into() }
        else if (group == "eyes" || group == "ears") && ctx.groups.get(&group).copied().unwrap_or(0) > 1 {
            format!("Only one pair of {}", if group == "eyes" { "cybereyes" } else { "cyberears" }) }
        else if (group == "arm" || group == "leg") && (contents.eq_ignore_ascii_case("Left") || contents.eq_ignore_ascii_case("Right"))
            && ctx.sides.get(&(contents.to_lowercase(), group.clone())).copied().unwrap_or(0)
               + if group == "leg" { ctx.groups.get("lowerbody").copied().unwrap_or(0) } else { 0 } > 1 {
            format!("Only one {} {group}{}", contents.to_lowercase(), if group == "arm" { " (an arm includes its forearm and hand)" } else { " (a leg includes its lower leg and foot)" }) }
        else if group == "lowerbody" && ctx.groups.get("leg").copied().unwrap_or(0) + ctx.groups.get("lowerbody").copied().unwrap_or(0) > 1 {
            "Replaces both legs: no other leg parts".into() }
        // one cybertorso, one cyberskull
        else if (group == "torso" || group == "skull") && (qty > 1 || ctx.groups.get(&group).copied().unwrap_or(0) > 1) { format!("Only one cyber{group}") }
        // treatments, implants and services had once: one per row (qty_one.py)
        else if qty > 1 && is_qty_one(&name) { "One per row (no quantity)".into() }
        // gear adding to Defense Rating: one of each group worn / in use (helmets / mask, shields, each cumulative armor, dermal plating / orthoskin)
        // a wrist shield: one per arm (Body Shop p.49; contents = the cyberarm it's in)
        else if name == WRIST_SHIELD && !contents.is_empty() && ctx.wrist.get(&contents.to_lowercase()).copied().unwrap_or(0) > 1 { "Only one wrist shield per arm (Body Shop p.49)".into() }
        else if name == WRIST_SHIELD && ctx.wrist_n > WRIST_MAX { format!("At most {WRIST_MAX} wrist shields (game master's ruling)") }
        else if let Some((_, msg, _)) = dr_group(&name).filter(|(dg, _, mx)| dr_worn(item) && ctx.dr.get(dg).copied().unwrap_or(0) > *mx) { msg }
        else if is_focus(&name) && ["Mundane", "Technomancer"].contains(&ch["magic_type"].s()) { "Foci only work for the Awakened".into() }
        else if !hw && !inj && !sin_id && acc.is_none() && !go && !gos && !sided && !contents.is_empty() {
            "Skill / contents only for hardwires, recorders, auto-injectors, fake SINs / licenses, weapon accessories, vehicle mods".into() }
        else if hw && !dt.skill.has(&contents) { "Pick a skill".into() }
        else if go && contents.is_empty() { "Choose the attribute".into() }
        else if go && !dt.attrs.contains(&contents) { "Pick a Physical or Mental attribute".into() }
        else if go && ctx.go.get_or(&contents, V::Int(0)) > 1 { "One per attribute".into() }
        else if gos && contents.is_empty() { "Choose the skill".into() }
        else if gos && !dt.skill.has(&contents) { "Pick an active skill".into() }
        else if gos && ctx.gos.get_or(&contents, V::Int(0)) > 1 { "One per skill".into() }
        else if inj && !contents.is_empty() && !is_drug { "Contents must be a drug, toxin or patch".into() }
        else if name == "Expanded reservoir (auto-injector)" && !vin(&V::from("Auto-injector"), &ctx.names) { "Needs an Auto-injector".into() }
        else if name == "Reflex recorder (Skill)" && !has(&PHYSICAL, dt.skill[contents.as_str()]["linked"].s()) { "Recorder needs a Physical-linked skill".into() }
        else if name == "Reflex recorder (Skill)" && ctx.recorders.get_or(&contents, V::Int(0)) > 1 { "One recorder per skill".into() }
        // Core p.273: each fake license is assigned to one of the character's fake SINs; its rating can't exceed that SIN's
        else if name == "Fake license" && contents.is_empty() { "Assign to a Fake SIN".into() }
        else if name == "Fake license" && lic_sin.is_none() { format!("No Fake SIN named {contents}") }
        else if name == "Fake license" && rating > lic_sin { format!("Rating above its SIN's ({})", fmt_num(&lic_sin)) }
        else if acc.is_some() && kind != CAPACITY && kind != ARMOR_CAP && kind != SENSOR_CAP && kind != AGENT && kind != PROGRAM && kind != SKILLSOFT && implant_of(&kind).is_none() && contents.is_empty() { format!("Attach to {}", acc.unwrap().1) }
        else if acc.is_some() && !contents.is_empty() && !vin(&V::from(contents.to_lowercase()), &ctx.hosts[kind.as_str()]) { format!("No {} named {contents}", acc.unwrap().2) }
        // Hack & Slash p.43-44: one hack per commlink, none with upgrades; ratings limited by the commlink
        else if let Some(msg) = (kind == COMM_MOD && !contents.is_empty()).then(|| comm_check(ch, &ctx.on, i, &name, &rating)).flatten() { msg }
        else if let Some(msg) = (kind == AGENT && !contents.is_empty()).then(|| agent_check(ch, &ctx.on, i, &rating)).flatten() { msg }
        else if let Some(msg) = (kind == PROGRAM && !contents.is_empty()).then(|| program_check(ch, &ctx.on, i)).flatten() { msg }
        else if let Some(msg) = (kind == SKILLSOFT && !contents.is_empty()).then(|| skillsoft_check(ch, &ctx.on, i, &rating)).flatten() { msg }
        // an implant holds one device (user's request, Dec 2026)
        else if let Some(imp) = implant_of(&kind).filter(|_| ctx.on.get(&i).map(|&j| implanted(ch, &ctx.on, j) > 1).unwrap_or(false)) { format!("{contents} holds only one {}", imp.2) }
        else if acc.is_some() && ctx.fit_clash.contains_key(&i) { ctx.fit_clash[&i].clone() }
        // its Rating: 1 to the points the limb matches (unaugmented Strength and Agility above 2, Body Shop p.44-45)
        else if name == CUSTOM_FIT && vmax(&ctx.fit_attrs.0, &ctx.fit_attrs.1) < 2 { "Strength and Agility are below 2".into() }
        else if name == CUSTOM_FIT && (rating < 2 || rating > vmax(&ctx.fit_attrs.0, &ctx.fit_attrs.1)) {
            format!("Rating 2-{} (the higher of Strength and Agility)", fmt_num(&vmax(&ctx.fit_attrs.0, &ctx.fit_attrs.1))) }
        // user's choice (Nov 2026): custom fitting has no grade (the limb needs Standard or better: no used grade, above)
        else if name == CUSTOM_FIT && item["grade"].truthy() { "Custom fitting has no grade".into() }
        // Body Shop p.46: it goes into the right cyber body part (eye gear in cybereyes, hand gear in a hand, forearm or arm ...)
        else if (kind == CAPACITY || kind == SENSOR_CAP) && !contents.is_empty() && ctx.on.get(&i).map(|&j| !cap_fits(&name, ch["gear"][j]["name"].s())).unwrap_or(false) {
            let j = ctx.on[&i];
            format!("Goes in {}, not {}", cap_goes_in(&name), ch["gear"][j]["name"].py())
        }
        // user's ruling (Dec 2026): with cybereyes (cyberears), eye (ear) ware goes into their Capacity, not on its own with Essence
        else if let Some(msg) = (kind == CAPACITY && contents.is_empty() && !item["capacity"].truthy()).then(|| eye_ear_unfitted(ch, &name)).flatten() { msg }
        // user's choice (Nov 2026): gear in a piece of ware has the same grade as it (blank = Standard); ware only, not
        // armor or optics mods (the sheet checks it on the Ware tab only)
        else if is_cap_item(g) && !is_armor_mod(g) && !is_sensor_mod(g) && name != CUSTOM_FIT && !contents.is_empty() && ctx.on.get(&i).map(|&j| grade_of(&ch["gear"][j]) != grade_name).unwrap_or(false) {
            let j = ctx.on[&i];
            format!("Must be the same grade as {} ({})", contents, grade_of(&ch["gear"][j]))
        }
        else if acc.is_some() && ctx.cap_clash.contains_key(&i) { ctx.cap_clash[&i].clone() }
        else if !contents.is_empty() && ctx.limb_clash.contains_key(&i) { ctx.limb_clash[&i].clone() }
        // an implant made for a device needs one in it (user's request, Dec 2026)
        else if let Some(imp) = IMPLANTS.iter().find(|x| x.1 == name).filter(|_| implanted(ch, &ctx.on, i) == 0) { format!("Holds no {}", imp.2) }
        else if acc.is_some() && ctx.mount_clash.contains_key(&i) { ctx.mount_clash[&i].clone() }
        else if let Some(Err(e)) = &designed { format!("Design: {e}") }
        else if let Some(p) = designed.as_ref().and_then(|d| d.as_ref().ok()).and_then(|r| r.problems.first()) { format!("Design: {p}") }
        else if rmax > 0 && (rating < rmin || rating > rmax) { format!("Rating {}-{}", fmt_num(&rmin), fmt_num(&rmax)) }
        else if rmax == 0 && rating > 0 { "No rating".into() }
        else if item["grade"].truthy() && !ware { "Grade only for ware".into() }
        else if avail > 6 && play == 0 && !ctx.manual { format!("Avail {} > 6", avail.py()) }
        else { "OK".into() };
    let page = if g["src"].truthy() { format!("{}{}", g["src"].py(), if g["page"].py() != "" { format!(" p.{}", g["page"].py()) } else { String::new() }) } else { String::new() };
    out.update(&d! {"cat" => gcat.as_str(), "area" => g["area"].clone(), "tab" => dt.area_tab.get_or(g["area"].s(), V::from("Misc")),
        "avail" => avail, "legal" => match &design_legal { Some(l) => V::from(l.as_str()), None => if g["legal"].truthy() { g["legal"].clone() } else { V::from("") } },
        "unit" => unit.clone(), "total" => &(&unit * &qty) * &host_qty, "worn" => worn,
        "ess" => ess, "bonus_attr" => bonus_attr, "bonus" => bonus, "init" => init, "defense" => if gcat == "Melee" { &n(&g["def"]) * &qty_sheet } else { n(&g["def"]) }, "notes" => notes,          // a stack of shields: each counts
        "dv" => rated(&opt_str(&g["dv"]), &rating), "ar" => rated(&opt_str(&g["ar"]), &rating), "page" => page, "play" => play, "status" => st,
        "cap" => opt_str(&g["cap"]),
        "cap_used" => ctx.cap.get(&i).map(|x| x.0.clone()).unwrap_or(V::None), "cap_max" => ctx.cap.get(&i).map(|x| x.1.clone()).unwrap_or(V::None),
        "limb_str" => ctx.limb.get(&i).map(|x| x.0.clone()).unwrap_or(V::None), "limb_agi" => ctx.limb.get(&i).map(|x| x.1.clone()).unwrap_or(V::None),
        "rating" => rating, "qty" => qty, "grade" => if ware { grade_name } else { String::new() }, "ware" => ware});
    out
}

// ---------------------------------------------------------------- derived stats: how each was worked out (Core p.67, p.38, p.121)
fn derived_how(r: &V, a: &V, neg: &[V], meta: &V, bt: &V, dermal: bool, defective: &V) -> V {
    let at = |x: &str| {
        let row = &a[x];
        let extra = &row["augmented"] - &row["rating"];
        format!("{x} {}{}", fmt_num(&row["augmented"]),
                if extra.truthy() { format!(" (rating {} + {} augmented)", fmt_num(&row["rating"]), fmt_num(&extra)) } else { String::new() })
    };
    let dd = &r["derived"];
    let mut out = V::dict();
    let found: Vec<&V> = r["gear"].l().iter().filter(|x| x["found"].truthy()).collect();
    let mut dice: Vec<String> = found.iter().filter(|x| x["init"].truthy()).map(|x| format!("{}D6 {}", fmt_num(&x["init"]), x["name"].py())).collect();
    if r["power_init"].truthy() { dice.push(format!("{}D6 adept powers", fmt_num(&r["power_init"]))); }
    out.set("Initiative", format!("Reaction + Intuition + 1D6 (Core p.67)\n{} + {} = {}\nDice: 1D6 base{}", at("Reaction"), at("Intuition"),
        fmt_num(&(&a["Reaction"]["augmented"] + &a["Intuition"]["augmented"])), dice.iter().map(|d_| format!(" + {d_}")).collect::<String>()));
    let body: Vec<&V> = found.iter().cloned().filter(|x| x["worn"].truthy() && x["cat"].s() == "Armor" && !has(&CUMULATIVE_ARMOR, x["name"].s())).collect();
    let mut best: Option<usize> = None;
    for (k, x) in body.iter().enumerate() { if best.map(|b| x["defense"] > body[b]["defense"]).unwrap_or(true) { best = Some(k); } }
    let mut lines = vec![at("Body")];
    if let Some(b) = best {
        lines.push(format!("{} +{} (best body armor; armor doesn't stack, Core p.266)", body[b]["name"].py(), fmt_num(&body[b]["defense"])));
        for (k, x) in body.iter().enumerate() {
            if k != b && x["defense"].truthy() { lines.push(format!("{} +{}: not counted (only the best body armor)", x["name"].py(), fmt_num(&x["defense"]))); }
        }
    }
    for x in &found {
        let (nm, c) = (x["name"].s(), x["cat"].s());
        if !x["worn"].truthy() && (c == "Armor" || c == "Armor Accessory" || c == "Melee" || nm == WRIST_SHIELD) && x["defense"].truthy() {
            lines.push(format!("{nm} +{}: not counted (not {})", fmt_num(&x["defense"]), if nm == WRIST_SHIELD { "deployed" } else if c == "Melee" { "in use" } else { "worn" })); }
        else if has(&CUMULATIVE_ARMOR, nm) && x["defense"].truthy() { lines.push(format!("{nm} +{} (adds to body armor)", fmt_num(&x["defense"]))); }
        else if !x["dr_counted"].is_none() {          // a shield: the best two count (Body Shop p.49)
            let each = n(&data().gear[nm]["def"]);
            let (c, q) = (x["dr_counted"].int(), if x["qty"].blank() { 1 } else { n(&x["qty"]).int() });
            let label = if q > 1 { format!("{nm} x{q}") } else { nm.to_string() };
            if c == 0 { lines.push(format!("{label} +{}: not counted (only {} shields count)", fmt_num(&(&each * q)), r["shield_max"].int())); }
            else if c < q { lines.push(format!("{label} +{} ({c} of {q} count: only {} shields count)", fmt_num(&(&each * c)), r["shield_max"].int())); }
            else { lines.push(format!("{label} +{}", fmt_num(&(&each * c)))); }
        }
        else if (c == "Armor Accessory" || c == "Melee" || nm == WRIST_SHIELD || is_lacing(nm)) && x["defense"].truthy() { lines.push(format!("{nm} +{}", fmt_num(&x["defense"]))); }
        else if has(&DR_BY_RATING, nm) && x["rating"].truthy() { lines.push(format!("{nm} +{} (its Rating)", fmt_num(&x["rating"]))); }
    }
    if dermal { lines.push("Dermal Deposits +1".into()); }
    let plv = |name: &str| -> i64 { r["powers"].l().iter().filter(|p| p["found"].truthy() && p["name"].s() == name).map(|p| n(&p["level"]).int().max(1)).sum() };
    if plv("Mystic Armor") > 0 { lines.push(format!("Mystic Armor +{} (adept power, Core p.157)", plv("Mystic Armor"))); }
    out.set("Defense Rating (Body + armor)", format!("Body + armor (Core p.67)\n{}\n= {}", lines.join("\n"), fmt_num(&dd["Defense Rating (Body + armor)"])));
    for (k, a1, a2) in [("Attack Rating, unarmed", "Reaction", "Strength"), ("Composure (WIL+CHA)", "Willpower", "Charisma"),
                        ("Judge Intentions (WIL+INT)", "Willpower", "Intuition"), ("Memory (LOG+INT)", "Logic", "Intuition"), ("Lift/Carry (BOD+WIL)", "Body", "Willpower")] {
        let extra = match k { "Attack Rating, unarmed" if plv("Penetrating Strike") > 0 => format!(" + {} Penetrating Strike (Street Wyrd p.83)", plv("Penetrating Strike")),
            "Judge Intentions (WIL+INT)" if plv("Lie Detector") > 0 => format!(" + {} Lie Detector (Smooth Operations p.111)", plv("Lie Detector")), _ => String::new() };
        out.set(k, format!("{a1} + {a2} (Core p.67)\n{} + {}{extra} = {}", at(a1), at(a2), fmt_num(&dd[k])));
    }
    let bt_meta = if meta.is_none() { V::Int(0) } else { meta["built_tough"].clone() };
    let alt = r["alt_monitors"].truthy();          // game master's optional rule: 6 + Body / 6 + Willpower
    let mut pb = if alt { format!("6 + Body (optional rule: alternative condition monitors)\n6 + {}", at("Body")) }
        else { format!("8 + Body ÷ 2, rounded up (Core p.38)\n8 + {} ({} ÷ 2)", fmt_num(&roundup(&(&a["Body"]["augmented"] / 2))), at("Body")) };
    if bt_meta.truthy() { pb += &format!(" + {} metatype Built Tough", fmt_num(&bt_meta)); }
    if (bt - &bt_meta).truthy() { pb += &format!(" + {} Built Tough quality", fmt_num(&(bt - &bt_meta))); }
    out.set("Physical boxes", format!("{pb} = {}", fmt_num(&dd["Physical boxes"])));
    let gj = neg.iter().filter(|q| q["name"].s() == "Glass Jaw").count();
    let sb = if alt { format!("6 + Willpower (optional rule: alternative condition monitors)\n6 + {}", at("Willpower")) }
        else { format!("8 + Willpower ÷ 2, rounded up (Core p.38)\n8 + {} ({} ÷ 2)", fmt_num(&roundup(&(&a["Willpower"]["augmented"] / 2))), at("Willpower")) };
    out.set("Stun boxes", format!("{sb}{} = {}", if gj > 0 { format!(" − {gj} Glass Jaw") } else { String::new() }, fmt_num(&dd["Stun boxes"])));
    let wtl = &dd["Overflow boxes"] - V::Int(2) * &a["Body"]["augmented"];
    out.set("Overflow boxes", format!("Body × 2 (Core p.121)\n{} × 2{} = {}", at("Body"),
        if wtl.truthy() { format!(" + {} Will to Live (2 per level)", fmt_num(&wtl)) } else { String::new() }, fmt_num(&dd["Overflow boxes"])));
    out.set("Matrix attribute restriction", if !defective.is_none() { "Defective Attribute: that Matrix attribute can't be boosted" } else { "No Defective Attribute quality" });
    out
}

// ---------------------------------------------------------------- compute
const METAGENIC_ATTR: &str = "Metagenic (Attribute) Improvement";
/// how many attributes (skills) may sit at their maximum at creation: one, two with Many Talents (Many Skills) (Companion
/// p.134), none with Limited Attributes (Limited Skills) (Companion p.138)
fn max_allowed(ch: &V, quality: &str) -> usize {
    let limited = if quality == "Many Talents" { "Limited Attributes" } else { "Limited Skills" };
    if has_quality(ch, "negative", limited) { 0 } else { 1 + has_quality(ch, "positive", quality) as usize }
}
/// a quality held, at creation or since (any row)
fn has_quality(ch: &V, list: &str, quality: &str) -> bool { ch[list].l().iter().any(|q| q["name"].s() == quality) }
/// pairs of cyberlimbs (Body Shop p.168: two cyberarms or two cyberlegs): a full arm on each side; a full leg on each side, or the
/// lower body replacement (both legs). Returns (arms paired, legs paired)
fn limb_pairs(ch: &V) -> (bool, bool) {
    let dt = data();
    let (mut al, mut ar, mut ll, mut lr, mut lower) = (false, false, false, false, false);
    for g in ch["gear"].l() {
        let nm = g["name"].s();
        let grp = dt.data["limb_group"][nm].s().to_string();
        if grp == "lowerbody" { lower = true; continue; }
        if !is_full_limb(nm) { continue; }
        let side = g["contents"].py().trim().to_lowercase();
        match (grp.as_str(), side.as_str()) {
            ("arm", "left") => al = true, ("arm", "right") => ar = true,
            ("leg", "left") => ll = true, ("leg", "right") => lr = true, _ => {}
        }
    }
    (al && ar, (ll && lr) || lower)
}
/// the bonus a pair of cyberlimbs gives with Cyber Singularity Seeker (Willpower) or Redliner (the paired limbs' Strength and
/// Agility): +1 per pair, at most +2 (Body Shop p.168)
fn pair_bonus(ch: &V) -> i64 { let (a, l) = limb_pairs(ch); (a as i64 + l as i64).min(2) }
pub fn compute(ch0: &V) -> V {
    let dt = data();
    let ch = normalize(ch0.clone());
    let mut r = V::dict();
    let meta = dt.metatype.get(ch["metatype"].s()).clone();
    // SURGE collective (Sixth World Companion p.117): chosen with the metatype; costs its Karma, its qualities are racial
    let coll = dt.collective.get(ch["collective"].s()).clone();
    let mtype = ch["magic_type"].s().to_string();
    let method = if ch["method"].truthy() { ch["method"].py() } else { "Priority".into() };
    let (pb, stt) = (method == "Point Buy", method == "Sum-to-Ten");
    // Life Path (Sixth World Companion p.31-48; app only): the modules give the starting ratings, nuyen, knowledge picks, contact points
    let lpm = method == crate::lifepath::METHOD;
    let mut lpr = if lpm { crate::lifepath::lifepath(&ch) } else { V::None };
    let awakened = !(mtype.is_empty() || mtype == "Mundane");
    let mundane = !awakened;
    let pr = ch["priorities"].clone();
    let pos: Vec<V> = ch["positive"].l().iter().filter(|q| q["name"].truthy()).cloned().collect();
    let neg: Vec<V> = ch["negative"].l().iter().filter(|q| q["name"].truthy()).cloned().collect();
    let astral_talent = pos.iter().any(|q| has(&ASTRAL_TALENTS, q["name"].s()));
    let manual = ch["manual"].truthy();
    r.set("manual", manual);
    let astral_skill_ok = mundane && pos.iter().any(|q| q["name"].s() == "Astral Sensitive" || q["name"].s() == "Astral Explorer");
    r.set("astral_skill_ok", astral_skill_ok);
    let gear_l = ch["gear"].l();

    // ---------- gear ----------
    let names = V::List(gear_l.iter().map(|it| it.get_or("name", V::from(""))).collect());
    let ware_areas = ["Cyberware", "Cyber Eyeware", "Cyber Earware", "Cyberlimbs", "Bioware", "Geneware", "Nanotech"];
    let mut ware_names: Vec<String> = vec![];
    for it in gear_l {
        let nm = it["name"].s().to_string();
        if ware_areas.contains(&dt.gear[nm.as_str()]["area"].s()) && !ware_names.contains(&nm) { ware_names.push(nm); }
    }
    let mut incompat = V::dict();
    // game master's optional rule (suprathyroid bonuses stack): the gland is no longer incompatible with anything
    let supra = if gm_on(&ch, "suprathyroid_stack") { gm_data("suprathyroid").s() } else { "\u{0}" };
    for nm in &ware_names {
        for o in dt.incompatible[nm.as_str()].l() {
            if nm == supra || o[0].s() == supra { continue; }
            if ware_names.contains(&o[0].py()) && !incompat.has(nm) { incompat.set(nm, o[0].clone()); }
        }
    }
    let mut recorders = V::dict();
    for it in gear_l {
        if it["name"].s() == "Reflex recorder (Skill)" && it["contents"].truthy() {
            let c = it["contents"].py();
            let cur = recorders.get_or(&c, V::Int(0));
            recorders.set(&c, cur + 1);
        }
    }
    let mut sins = V::dict();
    for it in gear_l {
        if it["name"].s() == "Fake SIN" {
            let nm = sin_name(it).to_lowercase();
            if !nm.is_empty() { let cur = sins.get_or(&nm, V::Int(0)); sins.set(&nm, vmax(&cur, &n(&it["rating"]))); }
        }
    }
    let mut hosts = V::dict();
    for k in ACC_KINDS {
        hosts.set(k, V::List(gear_l.iter().filter(|it| hosts_ok(k, it)).map(|it| V::from(it["name"].s().to_lowercase())).collect()));
    }
    let mounted = mounted_on(&ch);
    let cap_use = capacity_use(&ch, &mounted);
    let limb_use = limb_attrs(&ch, &mounted, &custom_fit_attrs(&ch, manual));
    // limbs / eyes / ears: rows per group, and arm / leg rows per (side, group)
    let mut limb_counts: (BTreeMap<String, usize>, BTreeMap<(String, String), usize>) = (BTreeMap::new(), BTreeMap::new());
    for it in gear_l {
        let gname = limb_group(it["name"].s());
        if gname.is_empty() { continue; }
        *limb_counts.0.entry(gname.clone()).or_default() += 1;
        let side = it["contents"].py().to_lowercase();
        if !it["contents"].is_none() && !side.is_empty() { *limb_counts.1.entry((side, gname)).or_default() += 1; }
    }
    // worn rows per Defense Rating group
    let mut dr: BTreeMap<String, i64> = BTreeMap::new();          // worn / in use x quantity (blank = 1), as the sheet's column CQ
    let mut wrist: BTreeMap<String, usize> = BTreeMap::new();     // wrist shields per cyberarm
    let wrist_n = gear_l.iter().filter(|it| it["name"].s() == WRIST_SHIELD).count();          // wrist shields in all (at most WRIST_MAX)
    for it in gear_l {
        if let Some((g, _, _)) = dr_group(it["name"].s()) {
            if dr_worn(it) { *dr.entry(g).or_default() += if it["qty"].blank() { 1 } else { n(&it["qty"]).int() }; }
        }
        if it["name"].s() == WRIST_SHIELD && !it["contents"].py().replace("None", "").is_empty() { *wrist.entry(it["contents"].py().to_lowercase()).or_default() += 1; }
    }
    let ctx = Ctx { manual, adapsin: ware_names.contains(&"Adapsin Therapy".to_string()), incompat, names, recorders: recorders.clone(), sins, hosts,
                    go: go_count(&ch, GO_ATTR), gos: go_count(&ch, GO_SKILL), mount_clash: mount_clashes(&ch, &mounted),
                    fit_clash: fit_clashes(&ch), fit_attrs: custom_fit_attrs(&ch, manual), cap: cap_use.0, cap_clash: cap_use.1, on: mounted.clone(),
                    groups: limb_counts.0, sides: limb_counts.1, limb: limb_use.0, limb_clash: limb_use.1, dr, wrist, wrist_n };
    let mut rows: Vec<V> = gear_l.iter().enumerate().map(|(i, it)| gear_row(it, &ch, &ctx, i)).collect();
    for x in rows.iter_mut() { x.set("on", V::None); }
    for (&i, &j) in &mounted { rows[i].set("on", j); }
    for j in 0..rows.len() {          // vehicles / drones: stats with their mods (Double Clutch p.125-142)
        rows[j].set("vstats", "");
        if rows[j]["found"].truthy() && (rows[j]["cat"].s() == "Vehicle" || rows[j]["cat"].s() == "Drone") {
            let mut txt = vehicle_stats(&dt.gear[gear_l[j]["name"].s()], &host_mods(&ch, j, &mounted));
            let (cu, ca, any) = host_cf(&ch, j, &mounted);
            if any { txt = format!("{}CF {}/{}", if txt.is_empty() { String::new() } else { format!("{txt}, ") }, fmt_num(&vround(&cu, 6)), fmt_num(&vround(&ca, 6))); }
            if !txt.is_empty() {
                let notes = format!("With mods: {txt}. {}", rows[j]["notes"].s());
                rows[j].set("vstats", txt.clone());
                rows[j].set("notes", notes);
            }
        }
    }
    for j in 0..rows.len() {          // condition monitors (user's request, Dec 2026)
        if !rows[j]["found"].truthy() { continue; }
        if let Some((kind, boxes, how)) = condition_monitor(&ch, j, &mounted) {
            let notes = format!("{} {kind} condition monitor {boxes} ({how}). ", rows[j]["notes"].s().trim_end());
            rows[j].set("cm", boxes); rows[j].set("cm_kind", kind); rows[j].set("cm_how", how);
            rows[j].set("notes", notes.trim_start());
        }
    }
    for i in 0..rows.len() {          // mods priced by their vehicle (Double Clutch p.121-122, p.132)
        if !rows[i]["found"].truthy() || rows[i]["cat"].s() != "Vehicle Mod" { continue; }
        let name = gear_l[i]["name"].s();
        let j = mounted.get(&i).copied();
        let host = j.map(|j| dt.gear[gear_l[j]["name"].s()].clone()).unwrap_or(V::None);
        let body = if host.is_none() { 0 } else { vehicle_body(&host) };
        let extra = if dt.host_priced.has(name) {
            let (lo, hi) = (dt.host_priced[name][0].clone(), dt.host_priced[name][1].clone());
            Some(if !host.is_none() && (host["cat"].s() == "Drone" || vin(&host["area"], &dt.low_price_areas)) { lo } else { hi })
        } else if dt.cost_per_rating_body.has(name) { Some(&rows[i]["rating"] * &V::Int(body) * &dt.cost_per_rating_body[name]) }
        else if dt.cost_per_body.has(name) { Some(V::Int(body) * &dt.cost_per_body[name]) }
        else if dt.cost_per_armor.has(name) { Some((if host.is_none() { V::Int(0) } else { host_armor(&ch, j.unwrap(), &mounted) }) * &dt.cost_per_armor[name]) }
        else { None };
        if let Some(e) = extra {
            let u = &rows[i]["unit"] + &e;
            let hq = j.map(|j| { let hv = &gear_l[j]["qty"]; if hv.blank() || (hv.is_num() && hv.num() == 0.0) { V::Int(1) } else { n(hv) } }).unwrap_or(V::Int(1));
            let t = &(&u * &rows[i]["qty"]) * &hq;          // on each vehicle of a stack
            rows[i].set("unit", u);
            rows[i].set("total", t);
        }
    }
    let smartlink = gear_l.iter().any(|it| has(&SMARTLINKS, it["name"].s()));
    for j in 0..rows.len() {          // accessories change their weapon's AR (Core p.261-262, Firing Squad p.62-63, Deadly Arts p.32)
        let cat = rows[j]["cat"].s().to_string();
        if !(rows[j]["found"].truthy() && (cat == "Melee" || cat == "Ranged")) { continue; }
        let on: Vec<&str> = mounted.iter().filter(|(_, &jj)| jj == j).map(|(&i, _)| gear_l[i]["name"].s()).collect();
        let anysg = on.iter().any(|x| has(&SMARTGUNS, x));
        let smart = smartlink && anysg;
        let laser = on.contains(&"Laser sight");
        let flat = if smart { 2 } else if laser { 1 } else { 0 };
        let sb = on.contains(&"Short Barrel");
        let prof = if on.contains(&"Ergonomic Optimization") { if cat == "Ranged" { [1, 1, 0, 0, 0] } else { [2, 0, 0, 0, 0] } } else { [0; 5] };
        let ar = rows[j]["ar"].s().to_string();
        let new = adjust_ar(&ar, flat, sb, prof);
        let mut got = vec![];
        if smart { got.push("smartgun +2"); }
        if laser && !smart { got.push("laser sight +1"); }
        if sb { got.push("short barrel"); }
        if prof.iter().any(|x| *x != 0) { got.push("ergonomic optimization"); }
        let mut note = String::new();
        if new != ar { note += &format!("AR includes {} (base {ar}). ", got.join(", ")); }
        if anysg && !smartlink { note += "Smartgun: +2 AR needs a smartlink. "; }
        let mut seen: Vec<&str> = vec![];
        for x in &on {
            if seen.contains(x) { continue; }
            seen.push(x);
            if let Some((_, t)) = AR_CONDITIONAL.iter().find(|(k, _)| k == x) { note += &format!("{t}. "); }
        }
        let notes = format!("{note}{}", rows[j]["notes"].s());
        rows[j].set("ar", new);
        rows[j].set("notes", notes);
    }
    let found_play = |x: &V, p: i64| x["found"].truthy() && x["play"] == p;
    // units added in play to a row bought at creation (user's request, Dec 2026: ammo packs): field play_qty, paid play_paid
    // (blank = the book price); they aren't creation spending
    let play_part = |i: usize| -> V { let q = n(&gear_l[i]["play_qty"]); if q > 0 { &rows[i]["unit"] * &q } else { V::Int(0) } };
    let creation_total = |i: usize| -> V { if found_play(&rows[i], 0) { &rows[i]["total"] - &play_part(i) } else { V::Int(0) } };
    let gear_cost = pysum((0..rows.len()).map(|i| creation_total(i)).collect::<Vec<_>>().iter());
    let mut by_tab = V::dict();
    for i in (0..rows.len()).filter(|&i| found_play(&rows[i], 0)) { let t = rows[i]["tab"].s(); let cur = by_tab.get_or(t, V::Int(0)); by_tab.set(t, cur + creation_total(i)); }
    let mut paid: Vec<V> = (0..rows.len()).filter(|&i| found_play(&rows[i], 1))
        .map(|i| if gear_l[i]["paid"].blank() { rows[i]["total"].clone() } else { n(&gear_l[i]["paid"]) }).collect();
    for i in (0..rows.len()).filter(|&i| found_play(&rows[i], 0) && n(&gear_l[i]["play_qty"]) > 0) {
        paid.push(if gear_l[i]["play_paid"].blank() { play_part(i) } else { n(&gear_l[i]["play_paid"]) });
    }
    let ware_ess = pysum(rows.iter().filter(|x| x["found"].truthy() && x["tab"].s() == "Ware").map(|x| &x["ess"]));
    let gear_init = pysum(rows.iter().filter(|x| x["found"].truthy()).map(|x| &x["init"]));
    let mut best: Option<V> = None;
    for x in rows.iter().filter(|x| x["found"].truthy() && x["worn"].truthy() && x["cat"].s() == "Armor" && !has(&CUMULATIVE_ARMOR, x["name"].s())) {
        best = Some(match best { None => x["defense"].clone(), Some(b) => vmax(&b, &x["defense"]) });
    }
    // what each worn piece on the Armor tab does for Defense Rating (user's request, Dec 2026), for the Gear page and the sheet's notes:
    // the best body armor (the first with the best Defense) is "used", other body armor isn't counted (armor doesn't stack, Core p.266),
    // cumulative armor, helmets / accessories and armor mods with a Defense add to it
    let used = (0..rows.len()).find(|&k| { let x = &rows[k]; x["found"].truthy() && x["worn"].truthy() && x["cat"].s() == "Armor"
                                          && !has(&CUMULATIVE_ARMOR, x["name"].s()) && Some(&x["defense"]) == best.as_ref() });
    for k in 0..rows.len() {
        let x = &rows[k];
        if !(x["found"].truthy() && x["worn"].truthy() && x["defense"] > 0
             && (x["tab"].s() == "Armor" || (x["tab"].s() == "Weapons" && x["cat"].s() == "Melee") || x["name"].s() == WRIST_SHIELD || is_lacing(x["name"].s()))) { continue; }
        let note = if x["cat"].s() == "Armor" && !has(&CUMULATIVE_ARMOR, x["name"].s()) { if Some(k) == used { "used" } else { "not counted" } }
                   else if ["Armor", "Armor Accessory", "Melee"].contains(&x["cat"].s()) || x["name"].s() == WRIST_SHIELD || is_lacing(x["name"].s()) { "adds" } else { continue };
        rows[k].set("dr_note", note);
    }
    // shields in use (hand-held, deployed wrist shields): the best N count (shield_max(): the game master's ruling, blank = 3; Body Shop p.49
    // says 2); per row, how many of its items count
    let smax = shield_max(&ch).max(0) as usize;
    let mut units: Vec<(f64, usize)> = vec![];
    for (k, x) in rows.iter().enumerate() {
        if !(x["found"].truthy() && x["worn"].truthy() && dr_group(x["name"].s()).map(|g| g.0 == "shield").unwrap_or(false)) { continue; }
        let q = if gear_l[k]["qty"].blank() { 1 } else { n(&gear_l[k]["qty"]).int().max(0) };
        let each = n(&data().gear[x["name"].s()]["def"]).num();
        for _ in 0..q { units.push((each, k)); }
    }
    units.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));          // best first, then row order
    let mut shield_count: BTreeMap<usize, (i64, i64)> = BTreeMap::new();          // row -> (counted, in use)
    for (pos, (_, k)) in units.iter().enumerate() { let e = shield_count.entry(*k).or_default(); e.1 += 1; if pos < smax { e.0 += 1; } }
    let shields: f64 = units.iter().take(smax).map(|u| u.0).sum();
    for (&k, &(c, t)) in &shield_count {
        rows[k].set("dr_note", if c == 0 { "not counted".to_string() } else if c < t { format!("adds ({c} of {t} count)") } else { "adds".to_string() });
        rows[k].set("dr_counted", c);
    }
    let armor = best.unwrap_or(V::Int(0))
        + pysum(rows.iter().filter(|x| x["found"].truthy() && x["worn"].truthy() && has(&CUMULATIVE_ARMOR, x["name"].s())).map(|x| &x["defense"]))
        + pysum(rows.iter().filter(|x| x["found"].truthy() && x["worn"].truthy() && (x["cat"].s() == "Armor Accessory" || (x["cat"].s() == "Melee" && dr_group(x["name"].s()).is_none()))).map(|x| &x["defense"]))
        + V::Int(shields as i64)
        + pysum(rows.iter().filter(|x| x["found"].truthy() && is_lacing(x["name"].s())).map(|x| &x["defense"]))          // bone lacing (Core p.287)
        + pysum(rows.iter().filter(|x| x["found"].truthy() && has(&DR_BY_RATING, x["name"].s())).map(|x| &x["rating"]));
    r.set("shield_max", smax as i64);          // shields counting toward DR (the game master's ruling)
    // foci bonded at creation (Core p.153 table: Force x 2 / 3 / 6): on the Karma budget; bonded in play: on the Karma log
    r.set("bond_karma", pysum(rows.iter().zip(gear_l.iter()).map(|(x, it)| if bonded(it) && !it["in_play"].truthy() && !it["bond_in_play"].truthy() {
        &(&n(&x["rating"]) * bond_mult(x["name"].s())) * &qty_of(it) } else { V::Int(0) }).collect::<Vec<V>>().iter()));
    r.set("gear", V::List(rows.clone()));
    r.set("adapsin", ctx.adapsin);
    r.set("gear_cost", gear_cost);
    r.set("gear_play_cost", pysum(paid.iter()));
    r.set("gear_cost_by_tab", by_tab);
    r.set("ware_essence", ware_ess);
    r.set("gear_init", gear_init);
    r.set("armor_defense", armor);

    // ---------- priorities ----------
    let mut gives = V::dict();
    let mut status = V::dict();
    for (key, _) in PRIO_CATS {
        let lt = pr.get_or(key, V::from("")).py();
        let p = dt.priority.get(&lt).clone();
        let v = match key {
            "metatype" => if pb { V::Int(1) + n(&ch["pointbuy"]["metatype"]) } else if !meta.is_none() && !lt.is_empty() && "ABCDE".contains(lt.as_str()) { meta[lt.as_str()].clone() } else { V::None },
            "attributes" => if pb { V::Int(4) + n(&ch["pointbuy"]["attributes"]) } else if p.truthy() { p["attr"].clone() } else { V::Int(0) },
            "skills" => if pb { V::Int(12) + n(&ch["pointbuy"]["skills"]) } else if p.truthy() { p["skills"].clone() } else { V::Int(0) },
            "magic" => if pb { if awakened { V::Int(if mtype == "Aspected Magician" { 2 } else { 1 }) } else { V::Int(0) } }
                       else if p.truthy() && p.has(&mtype) { p[mtype.as_str()].clone() } else { V::None },
            _ => if pb { V::Int(10000) + V::Int(20000) * n(&ch["pointbuy"]["resources"]) } else if p.truthy() { p["resources"].clone() } else { V::Int(0) },
        };
        let s: String = if pb {
            let pbmax = PB_MAX.iter().find(|(k, _)| *k == key).map(|x| x.1);
            if key == "magic" && mtype.is_empty() { "Pick a Magic type".into() }
            else if key == "metatype" && meta.is_none() { "Pick a metatype".into() }
            else if pbmax.is_some() && n(&ch["pointbuy"][key]) > pbmax.unwrap() { format!("Point Buy max {}", pbmax.unwrap()) }
            else { "OK".into() }
        } else {
            let cnt = PRIO_CATS.iter().filter(|(k, _)| pr.get_or(k, V::from("")).py() == lt).count();
            if lt.is_empty() { "Pick a priority".into() }
            else if !stt && cnt > 1 { "Letter used twice".into() }
            else if key == "metatype" { if meta.is_none() { "Pick a metatype".into() } else if v.is_none() { format!("Metatype not available at {lt}") } else { "OK".into() } }
            else if key == "magic" { if mtype.is_empty() { "Pick a Magic type".into() } else if v.is_none() { if lt == "E" { "Priority E = Mundane only".into() } else { "Mundane must be Priority E".into() } } else { "OK".into() } }
            else { "OK".into() }
        };
        let s = if key == "magic" && mtype == "Technomancer" && !meta.is_none() && meta["racial"].s().contains("Cannot have Resonance") {
            format!("{} can't have Resonance", meta["name"].py())          // Vazimbia (Deus ex Arcana p.152)
        } else { s };
        // Life Path: no priorities; the modules give Magic / Resonance and the nuyen, and there are no attribute, skill or adjustment points
        let (v, s) = if !lpm { (v, s) } else {
            let v = match key { "magic" => lpr["attrs"]["Magic/Resonance"].clone(), "resources" => lpr["nuyen"].clone(), _ => V::Int(0) };
            let s = if key == "metatype" && meta.is_none() { "Pick a metatype".to_string() } else if key == "magic" && mtype.is_empty() { "Pick a Magic type".into() }
                else if key == "magic" && s.contains("can't have Resonance") { s } else { "OK".into() };
            (v, s)
        };
        gives.set(key, v);
        status.set(key, s);
    }
    let numeric = |v: &V| matches!(v, V::Int(_) | V::Float(_));
    let adj_avail = if numeric(&gives["metatype"]) { gives["metatype"].clone() } else { V::Int(0) };
    let magbase = if numeric(&gives["magic"]) { gives["magic"].clone() } else { V::Int(0) };
    r.set("gives", gives.clone());
    r.set("prio_status", status.clone());
    r.set("magic_priority_rating", magbase.clone());
    let mut pb_cp = V::dict();
    for (k, c) in PB_CP { pb_cp.set(k, if pb { n(&ch["pointbuy"][k]) * c } else { V::Int(0) }); }
    pb_cp.set("magic", if pb && awakened { 10 } else { 0 });
    r.set("pb_cp", pb_cp.clone());

    // ---------- attributes ----------
    let mut aa = V::dict();
    let n_go = go_count(&ch, GO_ATTR);
    let mut powers: Vec<V> = vec![];
    for pw in ch["magic"]["powers"].l() {
        if !pw["name"].truthy() { continue; }
        let d_ = dt.power.get(pw["name"].s());
        let lvl = vmax(&V::Int(1), &n(&pw["level"]));
        let battr = if !d_.is_none() && d_["battr"].s() == "DETAIL" { opt_str(&pw.get_or("detail", V::from(""))) } else if !d_.is_none() { opt_str(&d_["battr"]) } else { String::new() };
        powers.push(d! {"name" => pw["name"].clone(), "detail" => pw.get_or("detail", V::from("")), "level" => n(&pw["level"]),
            "pp_level" => if d_.is_none() { V::Int(0) } else { d_["pp"].clone() }, "pp" => (if d_.is_none() { V::Int(0) } else { d_["pp"].clone() }) * &lvl,
            "battr" => battr.as_str(), "bonus" => if !d_.is_none() && !battr.is_empty() { n(&d_["bonus"]) * &lvl } else { V::Int(0) },
            "init" => if !d_.is_none() { n(&d_["init"]) * &lvl } else { V::Int(0) }, "max" => if d_.is_none() { V::Int(1) } else { d_["max"].clone() },
            "src" => if d_.is_none() { V::from("") } else { d_["src"].clone() }, "found" => !d_.is_none()});
    }
    r.set("powers", V::None);          // filled in below (keeps the key order of the Python dict)
    for a in &dt.all_attrs {
        let x = &ch["attributes"][a.as_str()];
        let mut row = V::dict();
        let is_pm = dt.attrs.contains(a);
        if a == "Magic/Resonance" {
            row.set("base", if mundane { V::Int(0) } else { magbase.clone() });
            let mag_max = if meta.is_none() { V::Int(6) } else { meta.get_or("magic_max", V::Int(6)) };          // Vazimbia 8
            row.set("meta_max", if mundane && !astral_talent { V::Int(0) } else { mag_max });
        } else {
            row.set("base", 1);
            row.set("meta_max", if meta.is_none() { V::Int(6) } else { meta[a.as_str()].clone() });
        }
        if is_pm {
            let n_exc = pos.iter().filter(|q| q["name"].s() == "Exceptional (Attribute)" && q["detail"].s() == a && q["detail"].is_str()).count() as i64;
            let n_imp = pysum_like_imp(&neg, a);
            // Metagenic (Attribute) Improvement: +1 max, once per attribute, on top of Exceptional (Companion p.120); bought, or racial
            // (a metatype's or SURGE collective's, e.g. Sobek's Body)
            let is_mg = |q: &V| q["name"].s() == METAGENIC_ATTR && q["detail"].s() == a && q["detail"].is_str();
            let n_mg = pos.iter().filter(|q| is_mg(q)).count() + coll["qualities"].l().iter().filter(|q| is_mg(q)).count()
                + if meta.is_none() { 0 } else { meta["racial_list"].l().iter().filter(|q| is_mg(q)).count() };
            let mm = vmin(&V::Int(1), &V::Int(n_exc)) + vmin(&V::Int(1), &V::Int(n_mg as i64)) + vmin(&V::Int(1), &n_go.get_or(a, V::Int(0))) - n_imp;          // + Genetic Optimization (Body Shop p.95)
            let mmax = row["meta_max"].clone();
            row.set("eff_max", if mm < 0 { vmax(&vmin(&mmax, &V::Int(2)), &(&mmax + &mm)) } else { &mmax + &mm });
            row.set("maxmod", mm);
        } else {
            row.set("maxmod", n(&x["maxmod"]));
            // the initiation / submersion grade raises the Magic / Resonance maximum (Core p.166: 6 + Initiate Grade; p.195), at creation too
            let grade = if a == "Magic/Resonance" && awakened { n(&ch["initiation"]) } else { V::Int(0) };
            let e = &row["meta_max"] + &row["maxmod"] + &grade;
            row.set("eff_max", e);
        }
        if lpm { row.set("base", lpr["attrs"].get_or(a, V::Int(1)).clone()); }
        row.set("adj", if lpm { V::Int(0) } else { n(&x["adj"]) });
        row.set("pts", if is_pm && !lpm { n(&x["pts"]) } else { V::Int(0) });
        row.set("karma", n(&x["karma"]));
        let rating = &row["base"] + &row["adj"] + &row["pts"] + &row["karma"];
        row.set("rating", rating);
        if manual {
            row.set("adj", 0); row.set("pts", 0); row.set("karma", 0);
            let rt = if x["set"].blank() { row["base"].clone() } else { n(&x["set"]) };
            row.set("rating", rt);
        }
        if is_pm {
            let aug = pysum(rows.iter().filter(|g| g["found"].truthy() && g["bonus_attr"].truthy() && g["bonus_attr"].s().contains(a.as_str())).map(|g| &g["bonus"]))
                + pysum(powers.iter().filter(|p| p["battr"].s() == a && p["name"].s() == "Improved Reflexes").map(|p| &p["bonus"]))
                // Improved Physical / Mental Attribute: at most 1.5 x the attribute (Core p.157, Street Wyrd p.81)
                + vmin(&pysum(powers.iter().filter(|p| p["battr"].s() == a && p["name"].s() != "Improved Reflexes").map(|p| &p["bonus"])), &V::Int(attr_power_cap(row["rating"].int())));
            // Cyber Singularity Seeker: +1 Willpower per pair of cyberlimbs, at most +2 (Body Shop p.168)
            let aug = if a == "Willpower" && has_quality(&ch, "positive", "Cyber Singularity Seeker") { aug + pair_bonus(&ch) } else { aug };
            row.set("aug", aug);
            row.set("other", n(&x["other"]));
            let augm = vmin(&(&row["rating"] + &row["aug"] + &row["other"]), &(&row["rating"] + 4));
            row.set("augmented", augm);
        } else { row.set("aug", 0); row.set("other", 0); let rt = row["rating"].clone(); row.set("augmented", rt); }
        let kc = karma_ranks(&row["rating"], &(&row["rating"] - &row["karma"]));
        row.set("karma_cost", kc);
        aa.set(a, row);
    }
    let at_max = dt.attrs.iter().filter(|a| aa[a.as_str()]["rating"] >= aa[a.as_str()]["eff_max"]).count();
    let at_max_ok = max_allowed(&ch, "Many Talents");
    for a in &dt.all_attrs {
        let row = &aa[a.as_str()];
        let s = if manual { if row["rating"] > row["eff_max"] { "Above max" } else { "OK" } }
            else if dt.attrs.contains(a) {
                if row["rating"] > row["eff_max"] { "Above max" }
                else if row["rating"] >= row["eff_max"] && at_max > at_max_ok { if at_max_ok == 0 { "No attribute at max (Limited Attributes)" } else { "Only one attribute at max (p.63; two with Many Talents)" } }
                else if row["adj"] > 0 && row["meta_max"] <= 6 { "Adj. pts only on special attributes" } else { "OK" }
            } else if a == "Edge" { if row["rating"] > row["eff_max"] { "Above max" } else { "OK" } }
            else if mundane && !astral_talent && (&row["adj"] + &row["karma"]) > 0 { "Mundane: no Magic" }
            else if row["rating"] > row["eff_max"] { "Above max" }
            // above its maximum before initiation (6, Vazimbia 8) only with Karma: the priority rating and adjustment points stop there;
            // initiation raises the maximum (Core p.166) and the ranks above it are bought with Karma (user's ruling, Dec 2026)
            else if (&row["base"] + &row["adj"]) > (&row["meta_max"] + &row["maxmod"]) { "\u{1}" } else { "OK" };
        if s == "\u{1}" { let m = &aa[a.as_str()]["meta_max"] + &aa[a.as_str()]["maxmod"]; aa[a.as_str()].set("status", format!("Above {} only with Karma", fmt_num(&m))); continue; }
        aa[a.as_str()].set("status", s);
    }
    r.set("attrs", aa.clone());
    r.set("adj_used", pysum(dt.all_attrs.iter().map(|a| &aa[a.as_str()]["adj"])));
    r.set("adj_avail", adj_avail.clone());
    r.set("attr_pts_used", pysum(dt.attrs.iter().map(|a| &aa[a.as_str()]["pts"])));
    r.set("attr_pts_avail", gives["attributes"].clone());
    r.set("attr_karma", pysum(dt.all_attrs.iter().map(|a| &aa[a.as_str()]["karma_cost"])));
    r.set("attrs_at_max", at_max);
    let av = |a: &str| aa[a]["augmented"].clone();
    let nv = |a: &str| aa[a]["rating"].clone();

    // ---------- essence ----------
    let th = n(&ch["transhuman"]);
    r.set("th_cost", grade_cost(&th));
    r.set("th_hole", &th * 1);
    let lost = vmax(&V::Int(0), &vround(&(&r["ware_essence"] - &r["th_hole"]), 5));
    r.set("th_ess_lost", lost);
    let th_status = if th == 0 { "OK".to_string() } else if awakened { "Mundanes only".into() }
        else if r["th_hole"] > r["ware_essence"] { format!("Hole {} unused", fmt_fixed((&r["th_hole"] - &r["ware_essence"]).num(), 1, false)) } else { "OK".into() };
    r.set("th_status", th_status.as_str());
    let essence = vround(&(V::Int(6) - &r["th_ess_lost"]), 5);
    r.set("essence", essence.clone());
    let mag_nat = aa["Magic/Resonance"]["rating"].clone();
    let ess_loss = roundup(&vmax(&V::Int(0), &vround(&(V::Int(6) - &essence), 5)));
    r.set("magic_after_essence", if mag_nat == 0 { V::Int(0) } else { vmax(&V::Int(0), &(&mag_nat - &ess_loss)) });
    r.set("essence_status", if essence <= 0 { "Essence at 0 = dead" } else { "OK" });

    // ---------- active skills ----------
    let apt: Vec<String> = pos.iter().filter(|q| q["name"].s().starts_with("Aptitude")).map(|q| q["detail"].py()).collect();
    let incompetent: Vec<String> = neg.iter().filter(|q| q["name"].s().starts_with("Incompetent")).map(|q| q["detail"].py()).collect();
    let go_skills = go_count(&ch, GO_SKILL);
    let mut hardwire = V::dict();
    for (i, it) in gear_l.iter().enumerate() {
        if it["name"].s() == "Skill hardwires" && rows[i]["tab"].s() == "Ware" && it["contents"].truthy() {
            let c = it["contents"].py();
            let cur = hardwire.get_or(&c, V::Int(0));
            hardwire.set(&c, vmax(&cur, &n(&it["rating"])));
        }
    }
    // Improved Ability (adept power, Core p.158): levels bought for each skill (its Detail), user's request Dec 2026
    let ia_levels = |nm: &str| -> i64 { powers.iter().filter(|p| p["name"].s().starts_with("Improved Ability") && p["detail"].py().trim().eq_ignore_ascii_case(nm))
        .map(|p| n(&p["level"]).int().max(1)).sum() };
    let mut sk = V::dict();
    for s in dt.skills.l() {
        let nm = s["name"].s();
        let x = &ch["skills"][nm];
        let linked = s["linked"].s();
        let mut row = d! {"linked" => s["linked"].clone(), "untrained" => s["untrained"].clone(), "pts" => n(&x["pts"]), "karma" => n(&x["karma"]),
            "spec" => if x["spec"].truthy() { x["spec"].clone() } else { V::from("") }, "spec_paid" => if x["spec_paid"].truthy() { x["spec_paid"].clone() } else { V::from("") }};
        // Life Path: the modules give the rank Karma raises from (no skill points)
        let lp_rank = if lpm { lpr["skills"].get_or(nm, V::Int(0)) } else { V::Int(0) };
        if lpm { row.set("pts", 0); }
        let rank = &row["pts"] + &row["karma"] + &lp_rank;
        row.set("rank", rank);
        row.set("lp", lp_rank.clone());
        if manual { row.set("pts", 0); row.set("karma", 0); row.set("rank", n(&x["set"])); }
        row.set("attr", if linked == "Magic" || linked == "Resonance" { r["magic_after_essence"].clone() } else if aa.has(linked) { av(linked) } else { V::Int(0) });
        row.set("hardwire", hardwire.get_or(nm, V::Int(0)));
        row.set("recorder", if recorders[nm].truthy() && has(&PHYSICAL, linked) { 1 } else { 0 });
        // the boost counts up to 1.5 x the rank (rounded up), and only with at least one rank
        row.set("ia", ia_levels(nm));
        let iab = ia_boost(row["ia"].int(), row["rank"].int());
        row.set("ia_boost", iab);
        let eff = vmax(&(&row["rank"] + &row["recorder"] + iab), &row["hardwire"]);
        row.set("eff_rank", eff.clone());
        let pool = if eff > 0 { &eff + &row["attr"] } else if s["untrained"].truthy() { vmax(&V::Int(0), &(&row["attr"] - 1)) } else { V::Int(0) };
        row.set("pool", pool.clone());
        row.set("pool_spec", if row["spec"].truthy() && row["rank"] > 0 { &pool + 2 } else { V::None });
        let kc = if manual { V::Int(0) } else { karma_ranks(&row["rank"], &(&row["pts"] + &lp_rank)) + if row["spec"].truthy() && row["spec_paid"].s() == "Karma" { V::Int(5) } else { V::Int(0) } };
        row.set("karma_cost", kc);
        let mx = 6 + apt.contains(&nm.to_string()) as i64 + go_skills.has(nm) as i64;          // Aptitude (Core p.71), Genetic Optimization (Body Shop p.95)
        row.set("max", mx);
        row.set("incompetent", incompetent.contains(&nm.to_string()));
        let mut aug = vec![];
        if apt.contains(&nm.to_string()) { aug.push("Aptitude (+1 max)".to_string()); }
        if go_skills.has(nm) { aug.push("Gen. optimization (+1 max)".into()); }
        if row["incompetent"].truthy() { aug.push("Incompetent".into()); }
        if row["hardwire"] > 0 { aug.push(format!("Hardwire {}", row["hardwire"].py())); }
        if row["recorder"] > 0 { aug.push("Reflex rec. +1".into()); }
        if row["ia_boost"] > 0 { aug.push(format!("Improved Ability +{}", row["ia_boost"].py())); }
        row.set("augmented_by", aug.join(", "));
        sk.set(nm, row);
    }
    let sk_at_max = sk.d().unwrap().values().filter(|x| x["rank"] >= x["max"]).count();
    let (alt_ma, alt_ma_msg) = (mtype == "Mystic Adept" && gm_on(&ch, "alt_mystic_adept"), gm_msg("alt_ma"));
    // an aspected magician has only one of Sorcery / Conjuring / Enchanting (Core p.65, p.159); an adept or mystic adept needs the
    // Astral Perception power for the Astral skill (Core p.93) (user's request, Dec 2026)
    let aspects = ASPECT_SKILLS.iter().filter(|a| sk[**a]["rank"] > 0).count();
    let astral_perc = ch["magic"]["powers"].l().iter().any(|p| p["name"].s() == "Astral Perception");
    for s in dt.skills.l() {
        let nm = s["name"].s();
        let row = &sk[nm];
        let f_ = row["rank"].clone();
        let req = s["req"].s();
        let st = if f_ > 0 && row["incompetent"].truthy() { "Incompetent: can't have ranks" }
            else if f_ > (&row["max"] + if manual { 3 } else { 0 }) { "Above max rank" }
            else if f_ >= row["max"] && sk_at_max > max_allowed(&ch, "Many Skills") && !manual { if max_allowed(&ch, "Many Skills") == 0 { "No skill at max (Limited Skills)" } else { "Only one skill at max (p.65; two with Many Skills)" } }
            else if row["spec"].truthy() && !row["spec_paid"].truthy() && !manual { "Choose how spec is paid" }
            else if lpm && row["spec"].truthy() && row["spec_paid"].s() == "Points" { "Life Path: pay the specialization with Karma" }
            else if row["spec"].truthy() && f_ == 0 { "Spec needs a rank" }
            else if f_ > 0 && req == "MAG" && !has(&MAGICIANS, &mtype) { "Needs a magician" }
            else if f_ > 0 && mtype == "Aspected Magician" && ASPECT_SKILLS.contains(&nm) && aspects > 1 { ASPECT_MSG }
            else if f_ > 0 && alt_ma && (nm == "Conjuring" || nm == "Enchanting") { alt_ma_msg.as_str() }
            else if f_ > 0 && req == "AST" && !has(&ASTRAL, &mtype) && !astral_skill_ok { "Needs astral access" }
            else if f_ > 0 && req == "AST" && (mtype == "Adept" || mtype == "Mystic Adept") && !astral_perc { ASTRAL_PERC_MSG }
            else if f_ > 0 && req == "RES" && mtype != "Technomancer" { "Needs a technomancer" } else { "OK" };
        sk[nm].set("status", st);
    }
    r.set("skills", sk.clone());
    // Life Path: an attribute or skill the modules take past its maximum flags every pick that raised it (user's request, Dec 2026);
    // Magic / Resonance at most 6 (Companion p.31)
    if lpm {
        let mut over: Vec<(String, i64, i64)> = vec![];
        for a in &dt.all_attrs {
            let row = &aa[a.as_str()];
            let mut mx = row["eff_max"].int();
            if a == "Magic/Resonance" { mx = mx.min(6); }
            let v = lpr["attrs"].get_or(a, V::Int(0)).int();
            if v > mx && lpr["contrib"].has(a) { over.push((a.clone(), v, mx)); }
        }
        for (nm, v) in lpr["skills"].d().map(|d| d.iter().map(|(k, v)| (k.clone(), v.int())).collect::<Vec<_>>()).unwrap_or_default() {
            let mx = sk[nm.as_str()]["max"].int();
            if sk.has(&nm) && v > mx { over.push((nm, v, mx)); }
        }
        if !over.is_empty() { crate::lifepath::flag_over(&mut lpr, &over); }
    }
    let nspec = sk.d().unwrap().values().filter(|x| x["spec_paid"].s() == "Points").count() as i64;
    r.set("skill_pts_used", pysum(sk.d().unwrap().values().map(|x| &x["pts"])) + nspec);
    r.set("skill_pts_avail", gives["skills"].clone());
    r.set("skill_karma", pysum(sk.d().unwrap().values().map(|x| &x["karma_cost"])));
    r.set("skills_at_max", sk_at_max);

    // ---------- knowledge ----------
    let kn: Vec<&V> = ch["knowledge"].l().iter().filter(|k| k["name"].truthy()).collect();
    let know_free = if lpm { lpr["know"].clone() } else { nv("Logic") };          // Life Path: the modules' picks, not Logic (p.31)
    // a mentor spirit's knowledge skills (Snake: two magic-related ones, Core p.166) count as free picks while it applies
    let know_free = &know_free + &V::Int(if mentor_status(&ch) == "OK" { mentor_data(ch["magic"]["mentor"].s()).map(|m| data().data["mentor_know"][m["name"].s()].int()).unwrap_or(0) } else { 0 });
    r.set("know_free", know_free.clone());
    let picks: Vec<V> = kn.iter().map(|k| V::Int(KNOWLEDGE_PICKS.iter().find(|(t, _)| k["type"].is_str() && *t == k["type"].s()).map(|x| x.1).unwrap_or(0))).collect();
    let used = pysum(picks.iter());
    r.set("know_used", used.clone());
    // extra picks 3 Karma each (Core p.99); Polyglot (Companion p.135): languages 2 a pick; Scholastic Mage (Street Wyrd p.114, creation
    // only): knowledge skills 2 a pick, or paid with nuyen (knowledge field "nuyen_picks": 1,000¥ each, 2,000¥ with In Debt). The free
    // picks go on knowledge skills first (the dearer ones; user's choice, Dec 2026)
    let kk_n = V::Int(kn.iter().filter(|k| k["type"].s() == "Knowledge").count() as i64);
    let kl_n = &used - &kk_n;
    let (poly, schol) = (has_quality(&ch, "positive", "Polyglot"), has_quality(&ch, "positive", "Scholastic Mage"));
    let ek = vmax(&V::Int(0), &(&kk_n - &know_free));
    let el = vmax(&V::Int(0), &(&kl_n - &vmax(&V::Int(0), &(&know_free - &kk_n))));
    let (kp, cheap) = (dt.data["kn_price"].int(), dt.data["kn_cheap"].int());
    let kn_nuy = if schol { vmin(&vmax(&V::Int(0), &n(&ch["kn_nuyen_picks"])), &(&ek + &el)) } else { V::Int(0) };
    let in_debt = ch["negative"].l().iter().any(|q| q["name"].s() == "In Debt");
    r.set("know_nuyen_picks", kn_nuy.clone());
    r.set("know_nuyen", &kn_nuy * dt.data[if in_debt { "kn_nuyen_debt" } else { "kn_nuyen" }].int());
    r.set("know_karma", if manual { V::Int(0) } else { &ek * if schol { cheap } else { kp } + &el * if poly || schol { cheap } else { kp } - &kn_nuy * cheap });
    let native = kn.iter().any(|k| k["type"].s() == "Native Language");
    let nnat = ch["knowledge"].l().iter().filter(|k| k["type"].s() == "Native Language").count();
    let rowbad = ch["knowledge"].l().iter().any(|k| k["name"].truthy() != k["type"].truthy());
    r.set("know_status", if !manual && !native { "No native language".to_string() } else if nnat > 1 { "Only 1 native".into() }
        else if rowbad { "Each row needs a name and a type".into() }
        else if used < know_free && !manual { format!("Unspent {} free", fmt_num(&(&know_free - &used))) } else { "OK".into() });

    // ---------- qualities ----------
    let mut racial: Vec<V> = vec![];
    let mut rl = V::dict();
    if !meta.is_none() {
        for t in meta["racial_list"].l() {
            let q = dt.quality.get(t["name"].s());
            racial.push(d! {"name" => t["name"].clone(), "detail" => t["detail"].clone(), "level" => t["level"].clone(),
                "type" => if q.is_none() { V::from("Racial trait") } else { q["type"].clone() },
                "page" => if !q.is_none() { format!("{} p.{}", q["src"].py(), q["page"].py()) } else { format!("{} p.{}", meta["src"].py(), meta.get_or("page", V::from("")).py()) },
                "effect" => if !q.is_none() { q["effect"].clone() } else { V::from("Racial trait of this metatype (see its description).") }});
            let nm = t["name"].s();
            if n(&t["level"]) > 0 && dt.quality.has(nm) && dt.quality[nm]["max"] > n(&t["level"]) { rl.set(nm, n(&t["level"])); }
        }
    }
    for t in coll["qualities"].l() {          // the SURGE collective's qualities: racial rows after the metatype's
        let q = dt.quality.get(t["name"].s());
        racial.push(d! {"name" => t["name"].clone(), "detail" => t["detail"].clone(), "level" => t["level"].clone(),
            "type" => if q.is_none() { V::from("Racial trait") } else { q["type"].clone() },
            "page" => if !q.is_none() { format!("{} p.{}", q["src"].py(), q["page"].py()) } else { format!("Companion p.{}", coll["page"].py()) },
            "effect" => if !q.is_none() { q["effect"].clone() } else { V::from("Racial trait of this SURGE collective (see its description).") },
            "collective" => coll["name"].clone()});
    }
    for t in racial.iter_mut() {          // racial levels below the quality's max can be raised with Karma (Built Tough, Core p.71)
        let nm = t["name"].s().to_string();
        if rl.has(&nm) {
            let bought = pysum(pos.iter().filter(|q| q["name"].s() == nm).map(|q| vmax(&V::Int(1), &n(&q["level"]))).collect::<Vec<_>>().iter());
            t.set("raise_max", dt.quality[nm.as_str()]["max"].clone());
            t.set("bought", bought);
            t.set("karma_per_level", dt.quality[nm.as_str()]["karma"].clone());
        }
    }
    r.set("racial", V::List(racial));
    r.set("racial_levels", rl.clone());
    let posneg: Vec<V> = pos.iter().chain(neg.iter()).cloned().collect();
    // a changeling with no collective: metagenic qualities bought at creation: at most 30 Karma, positive costs and negative bonuses
    // added (Companion p.118; user's reading, Dec 2026)
    let random_changeling = ch["collective"].s() == dt.data["random_collective"].s();
    // (a row counts only in its own block, as the sheet's G / H columns)
    let in_block = |q: &V, want: &str| dt.quality.has(q["name"].s()) && dt.quality[q["name"].s()]["type"].s() == want;
    let meta_rows: Vec<&V> = pos.iter().filter(|q| in_block(q, "Positive")).chain(neg.iter().filter(|q| in_block(q, "Negative"))).collect();
    let meta_tot = pysum(meta_rows.iter().filter(|q| !q["in_play"].truthy() && is_metagenic(q["name"].s())).map(|q| {
        if !q["override"].blank() { n(&q["override"]) } else { &dt.quality[q["name"].s()]["karma"] * &vmax(&V::Int(1), &n(&q["level"])) }
    }).collect::<Vec<_>>().iter());
    let meta_over = random_changeling && meta_tot > dt.data["metagenic_cap"];
    r.set("metagenic_total", meta_tot.clone());          // the Identity page's "N of 30 Karma"
    let qrow = |q: &V, want: &str| {
        let d_ = dt.quality.get(q["name"].s());
        let typ = if d_.is_none() { "Unknown".to_string() } else { d_["type"].py() };
        let kpl = if d_.is_none() { V::Int(0) } else { d_["karma"].clone() };
        let lvl = vmax(&V::Int(1), &n(&q["level"]));
        let ov = q["override"].clone();
        let total = if !ov.blank() { n(&ov) } else { &kpl * &lvl };
        let mx = if d_.is_none() { V::Int(1) } else { d_["max"].clone() };
        let nm = q["name"].s();
        let det = opt_str(&q["detail"]);
        let count = |l: &[V]| l.iter().filter(|x| x["name"].s() == nm).count();
        let dup = posneg.iter().filter(|x| x["name"].s() == nm && opt_str(&x["detail"]) == det).count();
        let st: String = if typ == "Unknown" { "Not in list".into() }
            else if typ != want { format!("Belongs in {} block", if want == "Positive" { "negative" } else { "positive" }) }
            else if has(&ASTRAL_TALENTS, nm) && !(mtype.is_empty() || mtype == "Mundane") { "Mundane only (Deus ex Arcana p.116)".into() }
            // game master's optional rules: their qualities need the rule on; banned options flagged
            else if gm_quality_rule(nm).is_some_and(|k| !gm_on(&ch, k)) { gm_msg("needs") }
            else if nm.starts_with("Infected:") && gm_on(&ch, "banned_options") { gm_msg("banned") }
            // qualities only for magic users / technomancers (build.py QUAL_NEEDS)
            else if let Some(msg) = qual_needs_unmet(nm, &mtype) { msg }
            // metagenic qualities (Companion p.118-130) only for a changeling: a SURGE collective chosen (build.py METAGENIC)
            else if is_metagenic(nm) && ch["collective"].blank() { data().data["metagenic_msg"].py() }
            else if is_metagenic(nm) && meta_over { format!("{}{}; Companion p.118)", dt.data["metagenic_cap_msg"].py(), fmt_num(&meta_tot)) }
            else if nm == "Fast Friend" && aa["Charisma"]["rating"] < 2 { "Needs Charisma 2 or more".into() }
            else if (nm == "Incompetent (Skill)" || nm == "Aptitude (Skill)") && !dt.skill.has(&det) { "Put a skill name in Detail".into() }
            else if nm == "Incompetent (Skill)" && ["Sorcery", "Conjuring", "Enchanting"].contains(&det.as_str()) && ["", "Mundane", "Technomancer"].contains(&mtype.as_str()) { "Needs a Magic rating for that skill".into() }
            else if nm == "Incompetent (Skill)" && det == "Tasking" && mtype != "Technomancer" { "Needs Resonance for Tasking".into() }
            else if nm == "Incompetent (Skill)" && count(&neg) > 1 { "Only once".into() }
            else if nm == "Defective Attribute" && det != "Data Processing" && det != "Firewall" { "Put Data Processing or Firewall in Detail".into() }
            else if nm == "Defective Attribute" && count(&neg) > 1 { "Only once".into() }
            else if ["Exceptional (Attribute)", "Impaired (Attribute)", "Impaired"].contains(&nm) && !dt.attrs.contains(&det) { "Put a Physical/Mental attribute in Detail".into() }
            else if lvl > mx { format!("Max level {}", mx.py()) }
            else if want == "Positive" && nm == "Built Tough" && rl[nm].truthy() && (&lvl + &rl[nm]) > mx { format!("Max level {} incl. {} racial", fmt_num(&mx), fmt_num(&rl[nm])) }
            else if dup > 1 { "Listed twice".into() } else { "OK".into() };
        let play = q["in_play"].truthy();
        d! {"name" => nm, "detail" => det, "level" => n(&q["level"]), "type" => typ.as_str(), "karma_per_level" => kpl, "override" => ov, "in_play" => play,
            "cost" => if typ == "Positive" && !play { total.clone() } else { V::Int(0) }, "bonus" => if typ == "Negative" && !play { total } else { V::Int(0) },
            "status" => st, "page" => if d_.is_none() { String::new() } else { format!("{} p.{}", d_["src"].py(), d_["page"].py()) },
            "effect" => if d_.is_none() { V::from("") } else { d_["effect"].clone() }, "note" => if d_.is_none() { V::from("") } else { d_["note"].clone() }}
    };
    let rpos: Vec<V> = pos.iter().map(|q| qrow(q, "Positive")).collect();
    let rneg: Vec<V> = neg.iter().map(|q| qrow(q, "Negative")).collect();
    let qc = posneg.iter().filter(|q| !q["in_play"].truthy()).count();
    let qcost = pysum(rpos.iter().map(|q| &q["cost"]));
    let qbonus = pysum(rneg.iter().map(|q| &q["bonus"]));
    r.set("positive", V::List(rpos.clone()));
    r.set("negative", V::List(rneg.clone()));
    r.set("qual_count", qc);
    r.set("qual_cost", qcost.clone());
    r.set("qual_bonus", qbonus.clone());

    // ---------- contacts ----------
    let fin = ch["career"]["finished"].truthy();
    let mut cons: Vec<V> = vec![];
    // game master's optional rule (Loyalty 0 contacts): Connection 1, Loyalty 0, 1 Karma each instead of contact points, up to
    // Charisma + 2 of them (creation limit)
    let l0_on = gm_on(&ch, "loyalty0");
    let is_l0 = |c: &V| l0_on && n(&c["connection"]) == 1 && n(&c["loyalty"]) == 0;
    let l0_n = ch["contacts"].l().iter().filter(|c| is_l0(c)).count() as i64;
    r.set("loyalty0_n", l0_n);
    // Life Path: module contact points by type, the rest Karma (p.31)
    let used_c = |c: &V| c["name"].truthy() || c["role"].truthy() || n(&c["connection"]) > 0 || n(&c["loyalty"]) > 0;
    let lp_flow = if lpm {
        let cl: Vec<V> = ch["contacts"].l().iter().filter(|c| used_c(c)).cloned().collect();
        Some(crate::lifepath::contact_flow_use(&cl, lpr["sources"].l(), nv("Charisma").int()))
    } else { None };
    let mut lp_j = 0usize;
    let mut contact_karma = V::Int(0);
    let fast_friend = has_quality(&ch, "positive", "Fast Friend") && !lpm;
    let trust_issues = has_quality(&ch, "negative", "Trust Issues");
    for c in ch["contacts"].l() {
        let l0 = is_l0(c);
        // Fast Friend taken at creation: every contact's Loyalty +1, up to Charisma (Smooth Operations p.162): the point above 1
        // costs nothing
        let ff = fast_friend && !fin && !l0 && n(&c["loyalty"]) >= 2;
        let pts = if l0 { V::Int(0) } else { n(&c["connection"]) + n(&c["loyalty"]) - if ff { 1 } else { 0 } };
        // a contact must be complete (name, role, Connection and Loyalty at least 1) before creation is finished; an empty row
        // doesn't count
        let (con, loy) = (n(&c["connection"]), n(&c["loyalty"]));
        let st = if !c["name"].truthy() && !c["role"].truthy() && con == 0 && loy == 0 { "" }
            else if !c["name"].truthy() { "Needs a name" }
            else if !c["role"].truthy() { "Needs a role" }
            else if l0 && V::Int(l0_n) > &nv("Charisma") + 2 && !fin { "At most Charisma + 2 Loyalty 0 contacts" }
            else if !l0 && (con < 1 || loy < 1) { "Connection and Loyalty at least 1" }
            // Trust Issues: no contact's Loyalty above 3 (Companion p.138)
            else if trust_issues && loy > 3 { "Loyalty at most 3 (Trust Issues)" }
            else if vmax(&con, &loy) > nv("Charisma") && !fin && !lpm { "Rating above Charisma" } else { "OK" };
        let mut st = st.to_string();
        let mut row = c.clone();
        if let Some((fl, _, fu)) = &lp_flow {
            if used_c(c) {
                let (cov, karma, prob) = &fl[lp_j];
                // how it's paid (user's request, Dec 2026): each module's points, then Karma for the rest
                let srcs = lpr["sources"].l();
                let from: Vec<V> = fu.per_contact[lp_j].iter().map(|(i, p)| crate::l![crate::lifepath::source_label(&srcs[*i]).as_str(), *p]).collect();
                let mut parts: Vec<String> = from.iter().map(|x| format!("{} {}", x[0].py(), x[1].py())).collect();
                if *karma > 0 { parts.push(format!("Karma {karma}")); }
                let total = (con.int() + loy.int()).max(0);
                let how = format!("Connection {} + Loyalty {} = {total} points ({} to buy the contact at 1 / 1, {} to raise the ratings). Paid with: {}.",
                    con.int(), loy.int(), total.min(2), (total - 2).max(0), if parts.is_empty() { "nothing yet".to_string() } else { parts.join(", ") });
                row.set("lp_from", V::List(from.clone()));
                // short for the table: the module when there's one, else how many; the hover (lp_how) lists them all
                let pts_from: i64 = from.iter().map(|x| x[1].int()).sum();
                let short = match from.len() {
                    0 => String::new(),
                    1 => format!("{} points: {}", pts_from, from[0][0].py()),
                    k => format!("{pts_from} points from {k} modules"),
                };
                let short = [short, if *karma > 0 { format!("Karma {karma}") } else { String::new() }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
                row.set("lp_paid", if short.is_empty() { DASH.to_string() } else { short });
                row.set("lp_how", how);
                lp_j += 1;
                if st == "OK" && !fin {
                    if vmax(&con, &loy) > 8 { st = "Rating above 8 (Life Path)".into(); } else if !prob.is_empty() { st = prob.clone(); }
                }
                row.set("lp_points", *cov);
                row.set("lp_karma", *karma);
                if !fin { contact_karma = &contact_karma + *karma; }
            }
        }
        row.set("points", pts);
        row.set("status", st);
        cons.push(row);
    }
    let cpts = pysum(cons.iter().map(|c| &c["points"]));
    r.set("contacts", V::List(cons.clone()));
    r.set("contact_pts", cpts.clone());
    r.set("contact_karma", contact_karma.clone());
    r.set("lp_contact_unspent", lp_flow.as_ref().map(|x| x.1).unwrap_or(0));
    // each module's contact points: used and left (user's request, Dec 2026)
    if let Some((_, _, fu)) = &lp_flow {
        let rows: Vec<V> = lpr["sources"].l().iter().enumerate().map(|(i, src)| {
            let pts = n(&src["points"]).int();
            let used = fu.per_source.get(i).copied().unwrap_or(0);
            let types = if !src["only"].py().is_empty() { format!("only {}", src["only"].py()) }
                else if src["event"].truthy() { "upgrades only, any type".to_string() }
                else { src["types"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(", ") };
            d! {"module" => crate::lifepath::source_label(src).as_str(), "types" => types.as_str(), "points" => pts, "used" => used, "left" => pts - used}
        }).collect();
        r.set("lp_contact_sources", V::List(rows));
    }
    r.set("lp_contact_supply", if lpm { pysum(lpr["sources"].l().iter().map(|x| &x["points"])) } else { V::Int(0) });
    // game master's optional rule (alternate SIN qualities): Criminal SINner taken at creation gives 3 more contact points
    let crim = gm_on(&ch, "alt_sin") && ch["negative"].l().iter().any(|q| q["name"].s() == gm_data("sin_qualities")[2].s());
    r.set("contact_avail", nv("Charisma") * 6 + if crim { gm_data("sin_criminal_contacts").int() } else { 0 });

    // ---------- martial arts ----------
    let mut mas: Vec<V> = vec![];
    for m in ch["martial_arts"].l() {
        if !m["style"].truthy() { continue; }
        let d_ = dt.martial.get(m["style"].s());
        let mut row = m.clone();
        row.set("categories", if d_.is_none() { V::from("?") } else { d_["categories"].clone() });
        row.set("signature", if d_.is_none() { V::from("?") } else { d_["signature"].clone() });
        row.set("karma", &dt.data["ma_style_karma"] + &(&dt.data["ma_tech_karma"] * &n(&m["extra"])));
        mas.push(row);
    }
    r.set("ma_karma", pysum(mas.iter().map(|m| &m["karma"])));
    r.set("martial_arts", V::List(mas));

    // ---------- initiation / submersion ----------
    let ig = n(&ch["initiation"]);
    let gml = gm_level(&ch, &pos);
    r.set("gm_level", gml.clone());
    r.set("init_cost", grade_cost_gm(&ig, &gml));
    let init_kind = if mtype == "Technomancer" { "Submersion" } else if mundane { DASH } else { "Initiation" };
    r.set("init_kind", init_kind);
    // grades taken as a power point instead of a metamagic (Core p.168, adepts and mystic adepts): checked at creation (in play the grade rises)
    let ipp = n(&ch["init_pp"]);
    let adeptish = mtype == "Adept" || mtype == "Mystic Adept";
    let finished = ch["career"]["finished"].truthy();
    r.set("init_pp", if adeptish { ipp.clone() } else { V::Int(0) });
    r.set("init_status", if ig == 0 && ipp == 0 { "OK".to_string() } else if init_kind == DASH { "Mundanes can't".into() }
        else if ig > mag_nat { format!("Grade above {}", if init_kind == "Submersion" { "Resonance" } else { "Magic" }) }
        else if ipp != 0 && !adeptish { "Power points: adepts and mystic adepts only".into() }
        else if !finished && ipp > ig { "More power points than grades".into() } else { "OK".into() });

    // ---------- Magic tab ----------
    let mg = &ch["magic"];
    let (pb_pp, pb_picks, mystic_pp) = (n(&mg["pb_pp"]), n(&mg["pb_picks"]), n(&mg["mystic_pp"]));
    let spells: Vec<&V> = mg["spells"].l().iter().filter(|s| s.truthy()).collect();
    // alchemical formulas (Core p.149; user's request, Dec 2026): learned like spells and counted with them (Core p.130)
    let formulas: Vec<&V> = mg["formulas"].l().iter().filter(|s| s.truthy()).collect();
    let nsp = spells.len() + formulas.len();
    r.set("formulas", V::List(formulas.iter().map(|s| { let mut x = d! {"name" => (*s).clone()}; let d_ = dt.spell.get(&s.py()); if d_.is_none() { x.set("category", "?"); } else { x.update(d_); } x }).collect()));
    let forms: Vec<&V> = mg["forms"].l().iter().filter(|f| f.truthy()).collect();
    r.set("spells", V::List(spells.iter().map(|s| { let mut x = d! {"name" => (*s).clone()}; let d_ = dt.spell.get(&s.py()); if d_.is_none() { x.set("category", "?"); } else { x.update(d_); } x }).collect()));
    r.set("forms", V::List(forms.iter().map(|f| { let mut x = d! {"name" => (*f).clone()}; let d_ = dt.form.get(&f.py()); if d_.is_none() { x.set("fade", "?"); x.set("duration", "?"); } else { x.update(d_); } x }).collect()));
    let magic_cp = if pb { &pb_pp * if mtype == "Mystic Adept" { 8 } else { 4 } + &pb_picks * 2 } else { V::Int(0) };
    r.set("magic_cp", magic_cp.clone());
    r.set("magic_karma", if pb { V::Int(5) * vmax(&V::Int(0), &(V::Int((nsp + forms.len()) as i64) - &pb_picks)) } else { V::Int(0) });
    let magician2 = mtype == "Full Magician" || mtype == "Aspected Magician";
    // Life Path (Companion p.31): spells / complex forms equal to Magic / Resonance free, more at 5 Karma each up to x 2; an adept's
    // power points = Magic; a mystic adept takes a power point or a spell per point of Magic ("Magic put into powers") and may buy more
    // of either at 5 Karma (power points up to Magic: lp_pp)
    let lp_pp = if lpm && mtype == "Mystic Adept" { n(&mg["lp_pp"]) } else { V::Int(0) };
    if lpm {
        let free_sp = if magician2 { mag_nat.clone() } else if mtype == "Mystic Adept" { vmax(&V::Int(0), &(&mag_nat - &mystic_pp)) } else { V::Int(0) };
        let free_cf = if mtype == "Technomancer" { mag_nat.clone() } else { V::Int(0) };
        let k = vmax(&V::Int(0), &(V::Int(nsp as i64) - &free_sp)) + vmax(&V::Int(0), &(V::Int(forms.len() as i64) - &free_cf)) + &lp_pp;
        r.set("magic_karma", V::Int(5) * k);
        r.set("lp_free_spells", free_sp);
        r.set("lp_free_forms", free_cf);
    }
    let (sp_allowed, pp_allowed) = if lpm {
        (if magician2 || mtype == "Mystic Adept" { &mag_nat * 2 } else { V::Int(0) },
         if mtype == "Adept" { r["magic_after_essence"].clone() } else if mtype == "Mystic Adept" { &mystic_pp + &lp_pp } else { V::Int(0) })
    } else if pb {
        (if magician2 { &mag_nat * 2 } else if mtype == "Mystic Adept" { vmax(&V::Int(0), &(&mag_nat - &pb_pp)) * 2 } else { V::Int(0) },
         if mtype == "Adept" || mtype == "Mystic Adept" { pb_pp.clone() } else { V::Int(0) })
    } else {
        (if magician2 { &magbase * 2 } else if mtype == "Mystic Adept" { vmax(&V::Int(0), &(&magbase - &ess_loss - &mystic_pp)) * 2 } else { V::Int(0) },
         if mtype == "Adept" { r["magic_after_essence"].clone() } else if mtype == "Mystic Adept" { vmin(&mystic_pp, &r["magic_after_essence"]) } else { V::Int(0) })
    };
    // game master's optional rule (alternate mystic adept, Companion p.149): 0.5 PP per point of Magic put into powers, plus 0.5 per
    // point Magic is raised (adjustment points or Karma at creation)
    let pp_allowed = if !pb && mtype == "Mystic Adept" && gm_on(&ch, "alt_mystic_adept") {
        let ma = &r["attrs"]["Magic/Resonance"];
        &pp_allowed * 0.5 + (&ma["adj"] + &ma["karma"]) * 0.5
    } else { pp_allowed };
    let pp_allowed = &pp_allowed + &r["init_pp"];          // initiate grades taken as power points (Core p.168)
    let cf_allowed = if mtype == "Technomancer" { (if pb || lpm { mag_nat.clone() } else { magbase.clone() }) * 2 } else { V::Int(0) };
    // the mentor spirit's free adept power (mentors.py; Core p.163-166): up to its free levels / rows cost nothing
    let mentor_free = mentor_free_pp(&ch, &powers);
    r.set("mentor_free_pp", mentor_free.clone());
    r.set("mentor_status", mentor_status(&ch));
    let pp_used = pysum(powers.iter().map(|p| &p["pp"])) - &mentor_free;
    r.set("spells_allowed", sp_allowed.clone());
    r.set("spells_chosen", nsp);
    r.set("pp_allowed", pp_allowed.clone());
    r.set("pp_used", pp_used.clone());
    r.set("forms_allowed", cf_allowed.clone());
    r.set("forms_chosen", forms.len());
    r.set("power_init", pysum(powers.iter().map(|p| &p["init"])));
    let (ns, nf) = (V::Int(nsp as i64), V::Int(forms.len() as i64));
    // the spell / complex form counts limit creation only: in play each new one costs 5 Karma on the Karma log (Core p.69)
    let magic_status = |ppa: &V| if !finished && ns > sp_allowed { "Too many spells" } else if pp_used > (ppa + 0.0001) { "Too many power points" }
        else if !finished && nf > cf_allowed { "Too many complex forms" } else if !pb && !lpm && mtype == "Mystic Adept" && mystic_pp > magbase { "Mystic PP > Magic" }
        else if lpm && mtype == "Mystic Adept" && (&mystic_pp + &lp_pp) > mag_nat { "Power points above Magic (Life Path)" }
        else if pb && pb_pp > mag_nat { "PP bought > Magic" } else if pb && pb_picks > (&ns + &nf) { "More CP picks than spells/forms chosen" } else { "OK" };
    r.set("magic_status", magic_status(&pp_allowed));
    let keys: Vec<(String, String)> = powers.iter().map(|p| (p["name"].py().to_lowercase(), p["detail"].py().to_lowercase())).collect();
    // ware boosting Initiative or Reaction (wired reflexes, synaptic booster, move-by-wire, ...)
    let boosts = r["gear"].l().iter().any(|x| x["found"].truthy() && (x["init"].truthy() || (x["bonus_attr"].s().contains("Reaction") && x["bonus"] > 0)));
    for (k, p) in powers.iter_mut().enumerate() {
        let st = if !p["found"].truthy() { "Not in list".to_string() }
            else if vmax(&V::Int(1), &p["level"]) > n(&p["max"]) { format!("Max level {}", p["max"].py()) }
            else if dt.power[p["name"].s()]["battr"].s() == "DETAIL" && !dt.attrs.contains(&p["detail"].py()) { "Pick the attribute in Detail".into() }
            // a single-level power taken again with the same detail adds nothing (user's request, Dec 2026): the later rows
            else if n(&p["max"]) == 1 && keys[..k].contains(&keys[k]) { "Already taken: a second one adds nothing".into() }
            // Improved Ability (Core p.158): a skill in Detail, with at least one rank (at creation; ranks only grow in play)
            else if p["name"].s().starts_with("Improved Ability") && p["detail"].py().trim().is_empty() { "Pick the skill in Detail".into() }
            else if p["name"].s().starts_with("Improved Ability") && !ch["career"]["finished"].truthy()
                && dt.skills.l().iter().any(|s| s["name"].s().eq_ignore_ascii_case(p["detail"].py().trim()) && !(sk[s["name"].s()]["rank"] > 0)) { "Needs a rank in the skill".into() }
            // Improved Reflexes can't be combined with other Initiative or Reaction boosts (Core p.157)
            else if p["name"].s() == "Improved Reflexes" && boosts { "Can't be combined with other Initiative or Reaction boosts".into() }
            // prerequisites: Killing Hands (Street Wyrd p.80, Deus ex Arcana p.168), Kinesics (Street Wyrd p.81)
            else if (p["name"].s() == "Elemental Strike (Element)" || p["name"].s() == "Toxic Strike") && power_level(&ch, "Killing Hands") == 0 { "Needs Killing Hands".into() }
            else if p["name"].s() == "Kinesics Mastery" && power_level(&ch, "Kinesics") == 0 { "Needs Kinesics".into() }
            // Multi-Targeting: no more levels than Improved Reflexes (Deadly Arts p.171)
            else if p["name"].s() == "Multi-Targeting" && power_level(&ch, "Improved Reflexes") == 0 { "Needs Improved Reflexes".into() }
            else if p["name"].s() == "Multi-Targeting" && power_level(&ch, "Multi-Targeting") > power_level(&ch, "Improved Reflexes") {
                format!("At most {} levels (your Improved Reflexes)", power_level(&ch, "Improved Reflexes")) }
            else { "OK".into() };
        p.set("status", st);
    }
    r.set("powers", V::List(powers.clone()));
    // metamagics (user's request, Dec 2026): one per initiate grade (Core p.166), less an adept's grades taken as power points (p.168);
    // who may learn each, learned once unless noted; the count is checked at creation only (in play the grade rises)
    let mm_allowed = vmax(&V::Int(0), &(&n(&ch["initiation"]) - &r["init_pp"]));
    r.set("metamagics_allowed", mm_allowed.clone());
    let mut mms = Vec::new();
    let mm_names: Vec<String> = mg["metamagics"].l().iter().map(|m| m["name"].py()).collect();
    for (k, m) in mg["metamagics"].l().iter().enumerate() {
        let nm = m["name"].py();
        if nm.is_empty() { continue; }
        let d_ = metamagic(&nm);
        let st = match &d_ {
            None => "Not in list".to_string(),
            Some(d_) => if let Some(msg) = metamagic_unmet(d_, &mtype) { msg }
                else if !d_["multi"].truthy() && mm_names[..k].contains(&nm) { "Already learned (once only)".into() }
                // an echo that needs others first (Hack & Slash p.67-69)
                else if let Some(nd) = dt.data["metamagic_needs"][nm.as_str()].l().iter().find(|x| !mm_names.contains(&x.py())) { format!("Needs {}", nd.py()) }
                else if !ch["career"]["finished"].truthy() && V::Int(mm_names[..=k].iter().filter(|x| !x.is_empty()).count() as i64) > mm_allowed { "More metamagics than grades allow".into() }
                else { "OK".into() },
        };
        mms.push(d! {"name" => nm.clone(), "src" => d_.as_ref().map(|d| format!("{} p.{}", d["src"].py(), d["page"].py())).unwrap_or_else(|| "?".into()), "status" => st});
    }
    r.set("metamagics", V::List(mms));
    let tradition = mg["tradition"].s();
    r.set("drain_pool", if !tradition.is_empty() { av("Willpower") + if tradition.contains("(Logic)") { av("Logic") } else { av("Charisma") } } else { V::None });
    r.set("fading_pool", if mtype == "Technomancer" { av("Willpower") + av("Logic") } else { V::None });

    // ---------- method total ----------
    let cpsum = pysum(pb_cp.d().unwrap().values());
    if stt {
        let tot: i64 = PRIO_CATS.iter().map(|(k, _)| { let lt = pr.get_or(k, V::from("")).py(); STT_COST.iter().find(|(l_, _)| *l_ == lt).map(|x| x.1).unwrap_or(0) }).sum();
        r.set("method_total", format!("{tot} pts"));
        r.set("method_status", if tot == 10 { "OK" } else { "Sum-to-Ten must total 10" });
    } else if pb {
        let tot = &cpsum + &magic_cp;
        r.set("method_total", format!("{} CP", tot.py()));
        r.set("method_status", if tot == 100 { "OK".to_string() } else if tot > 100 { "Over 100 CP".into() } else { format!("Unspent CP: {}", (V::Int(100) - &tot).py()) });
    } else if lpm {
        r.set("method_total", format!("{} modules", lpr["slots"].len()));
        r.set("method_status", "OK");          // the Life Path's own problems are in its check (last)
    } else { r.set("method_total", DASH); r.set("method_status", "OK"); }
    r.set("cp_total", &cpsum + &magic_cp);

    // ---------- Karma ----------
    let in_debt = neg.iter().any(|q| q["name"].s() == "In Debt");
    let k2n = n(&ch["karma_to_nuyen"]);
    let start = if ch["prime"].truthy() { if ch["prime_karma"].blank() { V::Int(100) } else { n(&ch["prime_karma"]) } } else { V::Int(50) };     // Core p.63, p.66
    let other_costs = (if meta.is_none() { V::Int(0) } else { meta["karma"].clone() }) + n(&coll["karma"]) + &r["ma_karma"] + &r["magic_karma"] + &r["th_cost"] + &r["init_cost"]
        + gm_data("loyalty0_karma") * &r["loyalty0_n"] + &r["contact_karma"] + &r["bond_karma"];
    let mut kk = d! {"start" => start, "neg_bonus" => qbonus.clone(), "pos_cost" => qcost.clone(), "attributes" => r["attr_karma"].clone(),
        "skills" => r["skill_karma"].clone(), "knowledge" => r["know_karma"].clone(), "other_costs" => other_costs, "to_nuyen" => k2n.clone(), "other" => n(&ch["other_karma"])};
    let rem = &kk["start"] + &kk["neg_bonus"] - &kk["pos_cost"] - &kk["attributes"] - &kk["skills"] - &kk["knowledge"] - &kk["other_costs"] - &kk["to_nuyen"] - &kk["other"];
    kk.set("remaining", rem.clone());
    r.set("karma_status", if rem < 0 { "Overspent" } else if rem > 5 { "Max 5 left over" } else { "OK" });
    if manual { kk.set("remaining", n(&ch["manual_karma"])); r.set("karma_status", "OK"); }
    r.set("karma", kk.clone());

    // ---------- nuyen ----------
    // every lifestyle's monthly cost x months prepaid (one lifestyle: as the spreadsheet)
    let mut life = V::Int(0);
    let mut lrows = V::list();
    let in_use = lifestyle_in_use(&lifestyles(&ch));
    for (li, l) in lifestyles(&ch).into_iter().enumerate() {
        let mut monthly = dt.lifestyle.get_or(l["name"].s(), V::Int(0));
        // Sustenance: the lifestyle costs 250¥ a month less (Street Wyrd p.83); the lifestyle in use
        if li == in_use && power_level(&ch, "Sustenance") > 0 { monthly = vmax(&V::Int(0), &(&monthly - 250)); }
        let total = &monthly * n(&l["months"]);
        life = &life + &total;
        lrows.push(d! {"name" => l["name"].clone(), "months" => n(&l["months"]), "location" => l["location"].clone(), "monthly" => monthly, "total" => total, "in_use" => li == in_use});
    }
    r.set("lifestyles", lrows);
    let rate = if in_debt { 5000 } else { 2000 };          // Core p.66 (In Debt: 5,000¥)
    r.set("karma_nuyen_rate", rate);
    let mut nu = d! {"resources" => gives["resources"].clone(), "from_karma" => &k2n * rate, "gear" => &r["gear_cost"] + &r["know_nuyen"], "lifestyle" => life};
    let nrem = &nu["resources"] + &nu["from_karma"] - &nu["gear"] - &nu["lifestyle"];
    nu.set("remaining", nrem.clone());
    r.set("nuyen_status", if nrem < 0 { "Overspent" } else if nrem > 5000 { "Max 5,000¥ left over" } else { "OK" });
    if manual { nu.set("remaining", n(&ch["manual_nuyen"])); r.set("nuyen_status", "OK"); }
    r.set("nuyen", nu.clone());

    // ---------- derived stats ----------
    let lvl_sum = |qs: &[V], name: &str| {
        pysum(qs.iter().filter(|q| q["name"].s() == name).map(|q| n(&q["level"])).collect::<Vec<_>>().iter())
            + V::Int(qs.iter().filter(|q| q["name"].s() == name && (q["level"].blank() || q["level"] == 0)).count() as i64)
    };
    let bt = (if meta.is_none() { V::Int(0) } else { meta["built_tough"].clone() }) + lvl_sum(&pos, "Built Tough");
    let dermal = (!meta.is_none() && meta["racial"].s().contains("Dermal Deposits")) || pos.iter().any(|q| q["name"].s() == "Dermal Deposits");
    let defective = neg.iter().find(|q| q["name"].s() == "Defective Attribute").map(|q| q.get_or("detail", V::from(""))).unwrap_or(V::None);
    let glass = neg.iter().filter(|q| q["name"].s() == "Glass Jaw").count() as i64;
    let soak = soak_parts(&ch, &r, &pos, av("Body"), dermal);
    let alt_mon = gm_on(&ch, "alt_monitors");
    let dd = d! {
        "Initiative" => format!("{} + {}D6", (av("Reaction") + av("Intuition")).py(), (V::Int(1) + &r["gear_init"] + &r["power_init"]).py()),
        // Mystic Armor: +1 Armor per level, cumulative with worn armor (Core p.157)
        "Defense Rating (Body + armor)" => av("Body") + &r["armor_defense"] + if dermal { 1 } else { 0 } + power_level(&ch, "Mystic Armor"),
        // Penetrating Strike: +1 Attack Rating per level with Close Combat attacks (Street Wyrd p.83)
        "Attack Rating, unarmed" => av("Reaction") + av("Strength") + power_level(&ch, "Penetrating Strike"),
        "Composure (WIL+CHA)" => av("Willpower") + av("Charisma"),
        // Lie Detector: +1 per level on Judge Intentions tests (Smooth Operations p.111)
        "Judge Intentions (WIL+INT)" => av("Willpower") + av("Intuition") + power_level(&ch, "Lie Detector"),
        "Memory (LOG+INT)" => av("Logic") + av("Intuition"),
        "Lift/Carry (BOD+WIL)" => av("Body") + av("Willpower"),
        // game master's optional rule (alternative condition monitors): 6 + Body / 6 + Willpower
        "Physical boxes" => (if alt_mon { V::Int(6) + av("Body") } else { V::Int(8) + roundup(&(av("Body") / 2)) }) + &bt,
        "Stun boxes" => (if alt_mon { V::Int(6) + av("Willpower") } else { V::Int(8) + roundup(&(av("Willpower") / 2)) }) - glass,
        "Overflow boxes" => V::Int(2) * av("Body") + V::Int(2) * lvl_sum(&pos, "Will to Live"),
        "Matrix attribute restriction" => if !defective.is_none() { V::from(format!("{} can't be boosted (Defective Attribute)", defective.py())) } else { V::from(DASH) },
        "Damage Resistance vs Physical (soak)" => &(&soak.base + &soak.bones) + soak.stone,
        "Damage Resistance vs Stun (soak)" => &soak.base + soak.stone
    };
    r.set("derived", dd);
    r.set("alt_monitors", alt_mon);
    r.set("expanded_specs", gm_on(&ch, "expanded_specs"));
    let mut how = derived_how(&r, &aa, &neg, &meta, &bt, dermal, &defective);
    soak_how(&mut how, &r, &soak, &aa);
    r.set("derived_how", how);

    // ---------- figures for the game master's optional rules of kind "show" (Summary page, printed sheet): [title, value] ----------
    let mut gshow: Vec<V> = vec![];
    let mut show = |key: &str, label: &str, val: String| if gm_on(&ch, key) { gshow.push(l![label, val]); };
    let (body, str_) = (av("Body"), av("Strength"));
    show("bleeding", "Bleeding threshold", format!("Bleeding when one hit does more than {} Physical boxes (Body)", fmt_num(&body)));
    let lsv = lifestyles(&ch);
    let first = lsv.get(lifestyle_in_use(&lsv)).map(|l| l["name"].py()).unwrap_or_default();          // the lifestyle in use
    let ls = first.split(' ').next().unwrap_or("").to_string();
    let heal = match ls.as_str() { "Street" => Some(-2), "Squatter" => Some(-1), "Low" => Some(0), "Middle" => Some(2), "High" => Some(4), "Luxury" => Some(6), _ => None };
    show("lifestyle_healing", "Healing modifier (lifestyle)", match heal {
        Some(h) => format!("{}{h} dice on healing tests ({ls} lifestyle)", if h > 0 { "+" } else { "" }), None => "No lifestyle chosen".into() });
    let dr = r["derived"]["Defense Rating (Body + armor)"].clone();
    show("armor_p_to_s", "Physical damage turned to Stun", format!("{} box(es) per hit; {} against blasts (Defense Rating {})",
        (dr.num() / 8.0).floor(), (dr.num() / 4.0).floor(), fmt_num(&dr)));
    let cc = &r["skills"]["Close Combat"];
    let cc_pool = |a: &V| if cc["eff_rank"] > 0 { &cc["eff_rank"] + a } else { vmax(&V::Int(0), &(a - 1)) };
    show("str_close_combat", "Close Combat + Strength", format!("{} dice (with Agility: {})", fmt_num(&cc_pool(&str_)), fmt_num(&cc_pool(&av("Agility")))));
    let rec = if str_ >= 10 { 2 } else if str_ >= 7 { 1 } else { 0 };
    show("str_recoil", "Recoil bonus (Strength)", format!("+{rec} Attack Rating past the first range with firearms used two-handed (Strength {})", fmt_num(&str_)));
    let dmg = if str_ >= 10 { 2 } else if str_ >= 7 { 1 } else { 0 };
    show("str_damage", "Close combat damage bonus (Strength)", format!("+{dmg} DV on close combat attacks, unarmed too (Strength {})", fmt_num(&str_)));
    let social = V::Int(8) + roundup(&(av("Willpower") / 2));
    r.set("social_boxes", if gm_on(&ch, "social_monitor") { social.clone() } else { V::None });
    show("social_monitor", "Social condition monitor", format!("{} boxes (8 + Willpower ÷ 2, rounded up)", fmt_num(&social)));
    show("twitchy_wires", "Twitchy wires", format!("{} penalty dice on social tests and fine work (initiative dice from gear)", fmt_num(&r["gear_init"])));
    r.set("gm_show", V::List(gshow));
    r.set("gm_in_use", V::List(gm_rules().iter().filter(|g| gm_on(&ch, g["key"].s())).map(|g| g["title"].clone()).collect()));

    // ---------- Missions (Missions Guide v2.4 p.11) ----------
    let msoff = !ch["missions"].truthy() || fin || ch["manual"].truthy();
    let ms = [("Initiation grade", 1, if init_kind == "Initiation" { ig.clone() } else { V::Int(0) }),
              ("Submersion grade", 2, if init_kind == "Submersion" { ig.clone() } else { V::Int(0) }),
              ("Transhumanism grade", 1, th.clone()), ("Magic / Resonance rating", 6, mag_nat.clone()),
              ("Karma carried into play", 5, vmax(&V::Int(0), &kk["remaining"]))];
    // each limit can be left out (user's request, Dec 2026): ch["missions_skip"] = the limits not applied
    let skip = |t: &str| ch["missions_skip"].l().iter().any(|x| x.s() == t);
    let missions: Vec<V> = ms.iter().map(|(t, mx, v)| d! {"limit" => *t, "max" => *mx, "value" => v.clone(), "on" => !skip(t),
        "status" => if msoff || skip(t) { DASH } else if *v > *mx as i64 { "Over Missions max" } else { "OK" }}).collect();
    r.set("missions", V::List(missions.clone()));

    // ---------- validation ----------
    let over = |u: &V, a: &V| if u > a { format!("Overspent {}/{}", fmt_num(u), fmt_num(a)) } else if u < a { format!("Unspent {}", fmt_num(&(a - u))) } else { "OK".into() };
    let prio_ok = r["method_status"].s() == "OK" && status.d().unwrap().values().all(|v| v.s() == "OK");
    // bonded foci (Core p.154; user's request, Dec 2026): no Force above Magic, no more bonded foci than Magic, total Force at most
    // Magic x 5; Magic now = after Essence loss, plus Magic raised in play. Checked after the checks before "Foci only work for the Awakened"
    let mut rows = rows;
    {
        let mut mnow = r["magic_after_essence"].clone();
        if ch["career"]["finished"].truthy() {
            let c0 = career(&ch, &r);
            mnow = &mnow + &(&c0["attrs"]["Magic/Resonance"]["current"] - &r["attrs"]["Magic/Resonance"]["rating"]);
        }
        let gl = ch["gear"].l();
        let nb = pysum(rows.iter().zip(gl.iter()).filter(|(_, it)| bonded(it)).map(|(_, it)| qty_of(it)).collect::<Vec<V>>().iter());
        let fb = pysum(rows.iter().zip(gl.iter()).filter(|(_, it)| bonded(it)).map(|(x, it)| &qty_of(it) * &n(&x["rating"])).collect::<Vec<V>>().iter());
        let earlier = ["Bought in play", "Not in", "Incompatible", "One per row", "Foci only work"];
        for (x, it) in rows.iter_mut().zip(gl.iter()) {
            if !bonded(it) || earlier.iter().any(|e| x["status"].s().starts_with(e)) { continue; }
            let st = if n(&x["rating"]) > mnow { format!("Force above your Magic ({}; Core p.154)", fmt_num(&mnow)) }
                else if nb > mnow { format!("More bonded foci than your Magic ({}; Core p.154)", fmt_num(&mnow)) }
                else if fb > &mnow * 5 { format!("Bonded foci's total Force above Magic x 5 ({}; Core p.154)", fmt_num(&(&mnow * 5))) } else { continue };
            x.set("status", st);
        }
        r.set("gear", V::List(rows.clone()));
        r.set("magic_now", mnow);
    }
    let gear_bad = rows.iter().any(|x| !(x["status"].s() == "OK" || x["status"].s().is_empty()));
    let qual_bad = rpos.iter().chain(rneg.iter()).any(|q| q["status"].s() != "OK");
    let attrs_ok = dt.all_attrs.iter().all(|a| aa[a.as_str()]["status"].s() == "OK");
    let skills_ok = sk.d().unwrap().values().all(|x| x["status"].s() == "OK");
    let nspec = sk.d().unwrap().values().filter(|x| x["spec"].truthy()).count();
    let cons_ok = cons.iter().all(|c| c["status"].s() == "OK" || c["status"].s().is_empty());
    let pw_bad = powers.iter().any(|p| p["status"].s() != "OK");
    let ms_over = missions.iter().any(|m| m["status"].s().starts_with("Over"));
    let mut checks: Vec<(String, String)> = vec![
        ("Priorities / creation method".into(), if prio_ok { "OK".into() } else { "See Priorities".into() }),
        ("Adjustment points".into(), over(&r["adj_used"], &adj_avail)),
        ("Attribute points".into(), over(&r["attr_pts_used"], &gives["attributes"])),
        ("Attribute rows".into(), if attrs_ok { "OK".into() } else { "See Attributes".into() }),
        ("One attribute at max".into(), if at_max > max_allowed(&ch, "Many Talents") { format!("{at_max} at max") } else { "OK".into() }),
        ("Skill points".into(), over(&r["skill_pts_used"], &gives["skills"])),
        ("Skill rows".into(), if skills_ok { "OK".into() } else { "See Skills".into() }),
        ("One skill at max".into(), if sk_at_max > max_allowed(&ch, "Many Skills") { format!("{sk_at_max} skills at max") } else { "OK".into() }),
        ("Specializations (Point Buy: max 1)".into(), if pb && nspec > 1 { "Point Buy allows 1 specialization".into() } else { "OK".into() }),
        ("Knowledge skills".into(), r["know_status"].py()),
        ("Qualities (max 6)".into(), if qc > 6 { format!("{qc} qualities") } else { "OK".into() }),
        ("Quality rows".into(), if qual_bad { "See Qualities".into() } else { "OK".into() }),
        ("Net quality bonus ≤ 20".into(), if (&qbonus - &qcost) > 20 { format!("Net bonus {}", fmt_num(&(&qbonus - &qcost))) } else { "OK".into() }),
        // Core p.67: Charisma x 6 points to spend on contacts at creation, all of them (like the free knowledge picks)
        ("Contacts".into(), if fin { "OK".into() } else if lpm {
                                let un = r["lp_contact_unspent"].int();
                                if !cons_ok { "See Contacts".into() } else if un > 0 { format!("Unspent {un} contact points (Life Path)") } else { "OK".into() }
                            } else if cpts > r["contact_avail"] { format!("Overspent {}/{}", cpts.py(), r["contact_avail"].py()) }
                            else if !cons_ok { "See Contacts".into() }
                            else if cpts < r["contact_avail"] { format!("Unspent {}/{}", cpts.py(), r["contact_avail"].py()) } else { "OK".into() }),
        ("Karma".into(), r["karma_status"].py()), ("Nuyen".into(), r["nuyen_status"].py()), ("Essence".into(), r["essence_status"].py()),
        ("Gear".into(), if gear_bad { "See Gear".into() } else { "OK".into() }),
        ("Spells / powers / forms".into(), if r["magic_status"].s() != "OK" { r["magic_status"].py() } else if pw_bad { "See Adept powers".into() } else { "OK".into() }),
        ("Transhumanism".into(), if th_status.starts_with("Hole") { "OK".into() } else { th_status.clone() }),
        ("Initiation / submersion".into(), r["init_status"].py()),
        ("Missions limits (if Missions play)".into(), if ms_over { "See Missions".into() } else { "OK".into() }),
        // user's choice (Nov 2026): a lifestyle with at least 1 month prepaid at creation (kept last: pages read checks by position)
        ("Lifestyle (at least 1 month)".into(), {
            let ls = lifestyles(&ch);
            if fin { "OK".into() } else if ls.iter().all(|l| l["name"].py().is_empty()) { "No lifestyle".into() }
            else if ls.iter().any(|l| l["name"].py().is_empty()) { "A lifestyle row has no lifestyle chosen".into() }
            else if ls.iter().any(|l| n(&l["months"]) < 1) { "Prepay at least 1 month".into() } else { "OK".into() } })];
    // Life Path (app only): its own check, after the others (pages read the others by position)
    if lpm { checks.push(("Life Path".into(), if ch["career"]["finished"].truthy() { "OK".into() } else { lpr["status"].py() })); }
    if fin && !ch["career"]["carry_karma"].blank() {
        for c in checks.iter_mut() { if ["Karma", "Nuyen", "Qualities (max 6)", "Net quality bonus ≤ 20"].contains(&c.0.as_str()) { c.1 = "OK".into(); } }
    }
    if manual {
        let skip = ["Priorities / creation method", "Adjustment points", "Attribute points", "One attribute at max", "Skill points", "One skill at max",
                    "Specializations (Point Buy: max 1)", "Qualities (max 6)", "Net quality bonus ≤ 20", "Contacts", "Karma", "Nuyen", "Spells / powers / forms",
                    "Lifestyle (at least 1 month)"];
        for c in checks.iter_mut() { if skip.contains(&c.0.as_str()) { c.1 = "OK".into(); } }
    }
    let legal = checks.iter().all(|c| c.1 == "OK");
    r.set("lifepath", lpr.clone());
    r.set("checks", V::List(checks.iter().map(|(t, s)| l![t.as_str(), s.as_str()]).collect()));
    r.set("legal", legal);
    let car = career(&ch, &r);
    // an adept gains a power point with each point of Magic (Core p.156), in play too: Magic raised on the Karma log once creation is
    // finished (user's request, Dec 2026). Mystic adepts don't: Core gives them power points only at creation (and from initiation)
    if ch["career"]["finished"].truthy() && mtype == "Adept" {
        let raised = vmax(&V::Int(0), &(&car["attrs"]["Magic/Resonance"]["current"] - &r["attrs"]["Magic/Resonance"]["rating"]));
        if raised != 0 {
            let ppa = &r["pp_allowed"] + &raised;
            r.set("magic_status", magic_status(&ppa));
            r.set("pp_allowed", ppa);
            r.set("pp_in_play", raised);
        }
    }
    r.set("career", car);
    r
}

fn pysum_like_imp(neg: &[V], a: &str) -> V {          // Impaired (Attribute) levels on one attribute (Python adds them with +=)
    let mut t = V::Int(0);
    for q in neg {
        if q["name"].s().starts_with("Impaired") && q["detail"].is_str() && q["detail"].s() == a {
            t = t + if q["level"].blank() || q["level"] == 0 { V::Int(1) } else { n(&q["level"]) };
        }
    }
    t
}

// ---------------------------------------------------------------- finishing creation
pub fn finish_check(r: &V, convert: i64) -> (Vec<(String, String)>, Vec<String>) {
    let (mut blockers, mut losses) = (vec![], vec![]);
    let k = &r["karma"]["remaining"] - convert;
    let nu = &r["nuyen"]["remaining"] + V::Int(convert) * r.get_or("karma_nuyen_rate", V::Int(2000));
    let manual = r["manual"].truthy();
    for c in r["checks"].l() {
        let (t, st) = (c[0].py(), c[1].py());
        if (t == "Karma" || t == "Nuyen") && !manual {
            let left = if t == "Karma" { k.clone() } else { nu.clone() };
            if left < 0 {
                blockers.push((t.clone(), if t == "Karma" { format!("Overspent by {}", fmt_num(&-&left)) } else { format!("Overspent by {}¥", fmt_fixed((-&left).num(), 0, true)) }));
            }
            continue;
        }
        if st == "OK" { continue; }
        if t == "Missions limits (if Missions play)" && r["missions"].l().iter().all(|m| ["OK", DASH].contains(&m["status"].s()) || m["limit"].s() == "Karma carried into play") { continue; }
        blockers.push((t, st));
    }
    if !manual {
        if k > 5 { losses.push(format!("{} Karma (only 5 of the {} left can be kept)", fmt_num(&(&k - 5)), fmt_num(&k))); }
        if nu > 5000 { losses.push(format!("{}¥ (only 5,000¥ of the {}¥ left can be kept)", fmt_fixed((&nu - 5000).num(), 0, true), fmt_fixed(nu.num(), 0, true))); }
    }
    (blockers, losses)
}

// ---------------------------------------------------------------- career mode: limits for the up arrows
pub fn career_raise(ch: &V, r: &V, kind: &str, name: &str) -> (V, V, String) {
    let c = &r["career"];
    let avail = &c["karma"]["available"];
    let (cur, cap, why) = if kind == "Attribute" {
        (c["attrs"][name]["current"].clone(), &r["attrs"][name]["eff_max"] + if name == "Magic/Resonance" { vmax(&V::Int(0), &(&c["initiation"] - &n(&ch["initiation"]))) } else { V::Int(0) }, String::new())
    } else {
        let cur = c["skills"][name]["current"].clone();
        let s = &r["skills"][name];
        let req = data().skill[name]["req"].s();
        let mt = ch["magic_type"].s();
        let why = if s["incompetent"].truthy() { "Incompetent: can't have ranks" } else if req == "MAG" && !has(&MAGICIANS, mt) { "Needs a magician" }
            else if mt == "Aspected Magician" && ASPECT_SKILLS.contains(&name) && ASPECT_SKILLS.iter().any(|a| *a != name && c["skills"][*a]["current"] > 0) { ASPECT_MSG }
            else if req == "AST" && (mt == "Adept" || mt == "Mystic Adept") && !ch["magic"]["powers"].l().iter().any(|p| p["name"].s() == "Astral Perception") { ASTRAL_PERC_MSG }
            else if req == "AST" && !has(&ASTRAL, mt) && !r["astral_skill_ok"].truthy() { "Needs astral access" }
            else if req == "RES" && mt != "Technomancer" { "Needs a technomancer" }
            else if (name == "Conjuring" || name == "Enchanting") && mt == "Mystic Adept" && gm_on(ch, "alt_mystic_adept") { "Alternate mystic adepts can't learn it" } else { "" };
        // game master's optional rule (unrestricted skill ranks): no maximum in play, only the Karma (99 = the box's limit)
        let cap = if !why.is_empty() { cur.clone() } else if gm_on(ch, "unrestricted_skills") { V::Int(99) } else { &s["max"] + 3 };
        (cur, cap, why.to_string())
    };
    let mut top = cur.clone();
    while top < cap && karma_ranks(&(&top + 1), &cur) <= *avail { top = top + 1; }
    let tip = if !why.is_empty() { format!("Can't be raised: {why}") } else if cur >= cap { format!("At its maximum ({})", fmt_num(&cap)) }
        else { format!("Up: {} costs {} Karma ({} available){}. Down isn't allowed in career mode.", fmt_num(&(&cur + 1)), fmt_num(&(V::Int(5) * (&cur + 1))),
                       fmt_num(avail), if top > cur { "" } else { " - not enough Karma" }) };
    (cur, top, tip)
}

/// Why a quality can't be added now (user's request, Dec 2026: the Add quality picker lists these in red, with this as the hover
/// text, and won't pick them), or None. The same rules as the quality status (a row added anyway reads the same problem), plus
/// the limits an added row would break: six qualities and the 20 net bonus at creation (Core p.66), the 30 Karma of metagenic qualities with no collective
/// Karma (Companion p.118), and in play the Karma for a positive one (2 x its Karma, Core p.69).
pub fn quality_unavailable(ch: &V, r: &V, name: &str) -> Option<String> {
    let dt = data();
    let d_ = dt.quality.get(name);
    if d_.is_none() { return None; }
    let typ = d_["type"].s();
    let key = if typ == "Positive" { "positive" } else { "negative" };
    let mtype = ch["magic_type"].py();
    let karma = d_["karma"].clone();
    let creation = !ch["career"]["finished"].truthy() && !ch["manual"].truthy();
    if has(&ASTRAL_TALENTS, name) && !(mtype.is_empty() || mtype == "Mundane") { return Some("Mundane only (Deus ex Arcana p.116)".into()); }
    if let Some(k) = gm_quality_rule(name) { if !gm_on(ch, k) { return Some(gm_msg("needs")); } }
    if name.starts_with("Infected:") && gm_on(ch, "banned_options") { return Some(gm_msg("banned")); }
    if let Some(msg) = qual_needs_unmet(name, &mtype) { return Some(msg); }
    if is_metagenic(name) && ch["collective"].blank() { return Some(dt.data["metagenic_msg"].py()); }
    if name == "Fast Friend" && r["attrs"]["Charisma"]["rating"] < 2 { return Some("Needs Charisma 2 or more".into()); }
    // already taken: a quality taken for something (Detail) may be taken again for something else
    let taken = ch[key].l().iter().any(|q| q["name"].s() == name);
    if taken && !dt.data["qual_detail"][name].is_str() {
        return Some(if d_["max"].int() > 1 { "Already taken: raise its level instead".into() } else { "Already taken".into() });
    }
    let racial = r["racial_levels"].get_or(name, V::Int(0)).int();
    if typ == "Positive" && racial > 0 && racial >= d_["max"].int() { return Some(format!("Already at its maximum level ({racial}, racial)")); }
    if is_metagenic(name) && ch["collective"].s() == dt.data["random_collective"].s() && creation {
        let now = r["positive"].l().iter().chain(r["negative"].l().iter()).filter(|q| is_metagenic(q["name"].s()) && !q["in_play"].truthy())
            .map(|q| (&q["cost"] + &q["bonus"]).num()).sum::<f64>();
        if now + karma.num() > dt.data["metagenic_cap"].num() {
            return Some(format!("Would take your metagenic qualities past 30 Karma with no collective ({} now; Companion p.118)", fmt_num(&V::Float(now))));
        }
    }
    if creation {
        if r["qual_count"].int() >= 6 { return Some("Six qualities already (Core p.66)".into()); }
        if typ == "Negative" && (&(&r["qual_bonus"] + &karma) - &r["qual_cost"]) > 20 {
            return Some(format!("Net quality bonus would pass 20 (now {}; Core p.66)", fmt_num(&(&r["qual_bonus"] - &r["qual_cost"]))));
        }
    }
    if ch["career"]["finished"].truthy() && typ == "Positive" {
        let avail = &r["career"]["karma"]["available"];
        let cost = V::Int(2) * &karma;
        if cost > *avail { return Some(format!("Not enough Karma: costs {} in play (2 x {}, Core p.69), {} available", fmt_num(&cost), fmt_num(&karma), fmt_num(avail))); }
    }
    None
}

pub fn career_quality_limits(ch: &V, r: &V, key: &str, i: usize) -> (V, V, String) {
    let q = &ch[key][i];
    let d_ = data().quality.get(q["name"].s());
    let lvl = vmax(&V::Int(1), &n(&q["level"]));
    if d_.is_none() { return (lvl.clone(), lvl, String::new()); }
    let mut mx = V::Int(d_["max"].int());
    let k = d_["karma"].clone();
    if key == "positive" { mx = mx - r["racial_levels"].get_or(q["name"].s(), V::Int(0)).int(); }
    let avail = &r["career"]["karma"]["available"];
    let step = V::Int(2) * &k;
    if key == "positive" {
        let mut hi = lvl.clone();
        while hi < mx && &step * &(&hi + 1 - &lvl) <= *avail { hi = hi + 1; }
        let tip = if lvl >= mx { format!("At its maximum level ({})", mx.py()) }
            else { format!("Up: level {} costs {} Karma (2 x {}, Core p.69; {} available){}. Down isn't allowed in career mode.", (&lvl + 1).py(), fmt_num(&step),
                           fmt_num(&k), fmt_num(avail), if hi > lvl { "" } else { " - not enough Karma" }) };
        return (lvl, hi, tip);
    }
    let mut lo = lvl.clone();
    while lo > 1 && &step * &(&lvl - &(&lo - 1)) <= *avail { lo = lo - 1; }
    let tip = format!("{}{}",
        if lvl > 1 { format!("Down: buying off a level costs {} Karma (2 x {}, Core p.69; {} available){}", fmt_num(&step), fmt_num(&k), fmt_num(avail),
                             if lo < lvl { "" } else { " - not enough Karma" }) } else { "Remove it (✕) to buy it off".into() },
        if lvl < mx { ". Up: earned in play, no Karma." } else { "." });
    (lo, mx, tip)
}

pub fn career_grade_limits(ch: &V, r: &V, which: &str) -> (V, V, String) {
    let c = &r["career"];
    let avail = &c["karma"]["available"];
    let (cur, cap, label, why) = if which == "transhuman" {
        let mt = ch["magic_type"].s();
        (c["transhuman"].clone(), V::Int(TH_MAX), "Transhumanism grade", if !(mt.is_empty() || mt == "Mundane") { "Mundanes only".to_string() } else { String::new() })
    } else {
        let kind = r["init_kind"].s();
        let cur = c["initiation"].clone();
        let cap = c["attrs"]["Magic/Resonance"]["current"].clone();
        let why = if kind == DASH { "Needs Magic or Resonance".to_string() }
            else if cur >= cap { format!("Can't go above {} ({})", if kind == "Submersion" { "Resonance" } else { "Magic" }, fmt_num(&cap)) } else { String::new() };
        (cur, cap, if kind == "Submersion" { "Submersion grade" } else { "Initiate grade" }, why)
    };
    if !why.is_empty() { return (cur.clone(), cur, format!("Can't be raised: {why}")); }
    let gml = if which == "transhuman" { V::Int(0) } else { r["gm_level"].clone() };          // Group Membership (optional rule)
    let gc = |g: &V| grade_cost_gm(g, &gml);
    let mut top = cur.clone();
    while top < cap && gc(&(&top + 1)) - gc(&cur) <= *avail { top = top + 1; }
    let step = gc(&(&cur + 1)) - gc(&cur);
    let tip = if cur >= cap { format!("At its maximum ({})", fmt_num(&cap)) }
        else { format!("Up: {} {} costs {} Karma (10 + grade; {} available){}. Down isn't allowed in career mode.", label.to_lowercase(), fmt_num(&(&cur + 1)),
                       fmt_num(&step), fmt_num(avail), if top > cur { "" } else { " - not enough Karma" }) };
    (cur, top, tip)
}

pub fn career_spec_options(r: &V, nm: &str) -> (Option<String>, String) {
    let c = &r["career"];
    let (cs, avail) = (&c["skills"][nm], &c["karma"]["available"]);
    if cs["current"] <= 0 { return (None, "Needs a rank in the skill first".into()); }
    // game master's optional rule (expanded specializations): up to rank ÷ 3 (rounded up) specializations, no expertise needed before a
    // second one; still one expertise. A specialization while there's room, then the expertise.
    if r["expanded_specs"].truthy() {
        let (n_, room) = (cs["specs"].len() as i64, roundup(&(&cs["current"] / 3)).int());
        let (step, txt) = if n_ < room { ("Specialization", format!("Buy a specialization (+2 dice; {} of {room} so far, optional rule): 5 Karma ({} available)", n_, fmt_num(avail))) }
            else if cs["expertise"].truthy() { return (None, format!("{n_} specializations (rank ÷ 3, rounded up) and an expertise: the most (optional rule)")); }
            else if cs["current"] < 5 { return (None, format!("{n_} specializations (rank ÷ 3, rounded up); an expertise needs rank 5 (p.69)")); }
            else { ("Expertise", format!("Turn {} into an expertise (+3 dice): 5 Karma ({} available)", cs["spec"].py(), fmt_num(avail))) };
        if *avail < 5 { return (None, format!("{txt} - not enough Karma")); }
        return (Some(step.into()), txt);
    }
    if cs["expertise"].truthy() && cs["spec"].truthy() {
        return (None, format!("Has an expertise ({}) and a specialization ({}): the most a skill can have (p.92)", cs["expertise"].py(), cs["spec"].py()));
    }
    let (step, txt) = if cs["expertise"].truthy() { ("Specialization", format!("Buy a second specialization (+2 dice): 5 Karma ({} available). It can't become an expertise.", fmt_num(avail))) }
        else if !cs["spec"].truthy() { ("Specialization", format!("Buy a specialization (+2 dice): 5 Karma ({} available)", fmt_num(avail))) }
        else if cs["current"] < 5 { return (None, format!("Turning {} into an expertise needs rank 5 (p.69); rank is {}", cs["spec"].py(), fmt_num(&cs["current"]))); }
        else { ("Expertise", format!("Turn {} into an expertise (+3 dice): 5 Karma ({} available)", cs["spec"].py(), fmt_num(avail))) };
    if *avail < 5 { return (None, format!("{txt} - not enough Karma")); }
    (Some(step.into()), txt)
}

pub fn career_gear_limits(ch: &V, r: &V, i: usize) -> V {
    let (item, row) = (&ch["gear"][i], &r["gear"][i]);
    let g = data().gear.get(item["name"].s());
    let qty = if n(&item["qty"]).truthy() { n(&item["qty"]) } else { V::Int(1) };
    let rating = n(&item["rating"]);
    if g.is_none() || !item["in_play"].truthy() {
        let lock = "Bought at creation: locked in career mode. Add a new row to buy more in play.";
        // more of it can be bought in play (user's request, Dec 2026: ammo packs) while nothing is fitted to it and it isn't fitted itself
        let fitted = mounted_on(ch).iter().any(|(&a, &h)| h == i || a == i);
        if !g.is_none() && !fitted && !is_qty_one(item["name"].s()) && !is_sided(item["name"].s()) && !is_single(item["name"].s()) {
            let (bal, unit) = (&r["career"]["nuyen"]["balance"], &row["unit"]);
            let top = &qty + if *unit > 0 { V::Int(floordiv(bal, unit).num().max(0.0) as i64) } else { V::Int(0) };
            let tip = format!("Bought at creation; more can be bought in play: one more costs {}¥ ({}¥ available){}. Down isn't allowed in career mode.",
                              fmt_fixed(unit.num(), 0, true), fmt_fixed(bal.num(), 0, true), if top > qty { "" } else { " - not enough nuyen" });
            return d! {"qty" => l![qty.clone(), vmax(&qty, &top), tip], "rating" => l![rating.clone(), rating, lock]};
        }
        return d! {"qty" => l![qty.clone(), qty, lock], "rating" => l![rating.clone(), rating, lock]};
    }
    let bal = &r["career"]["nuyen"]["balance"];
    let unit = &row["unit"];
    let q_top = &qty + if *unit > 0 { V::Int(floordiv(bal, unit).num() as i64) } else { V::Int(0) };
    let q_tip = format!("Up: one more costs {}¥ ({}¥ available){}. Down isn't allowed in career mode.", fmt_fixed(unit.num(), 0, true), fmt_fixed(bal.num(), 0, true),
                        if q_top > qty { "" } else { " - not enough nuyen" });
    let mult = if has(&WARE_CATS, g["cat"].s()) { data().grade.get_or(&if item["grade"].truthy() { item["grade"].py() } else { "Standard".into() }, data().grade["Standard"].clone())["cost"].clone() } else { V::Int(1) };
    let step = n(&g["cost_r"]) * &mult * &qty;
    let rmax = n(&g["rmax"]);
    let mut r_top = rating.clone();
    while r_top < rmax && &step * &(&r_top + 1 - &rating) <= *bal { r_top = r_top + 1; }
    let r_tip = if !rmax.truthy() { "No rating".to_string() } else if rating >= rmax { format!("At its maximum Rating ({})", fmt_num(&rmax)) }
        else { format!("Up: Rating {} costs {}¥ more ({}¥ available){}. Down isn't allowed in career mode.", fmt_num(&(&rating + 1)), fmt_fixed(step.num(), 0, true),
                       fmt_fixed(bal.num(), 0, true), if r_top > rating { "" } else { " - not enough nuyen" }) };
    d! {"qty" => l![qty.clone(), vmax(&qty, &q_top), q_tip], "rating" => l![rating, r_top, r_tip]}
}

pub fn freeze_carry(ch: &mut V, r: &V) -> bool {
    if ch["career"]["finished"].truthy() && ch["career"]["carry_karma"].blank() {
        ch["career"].set("carry_karma", r["career"]["karma"]["carried"].clone());
        ch["career"].set("carry_nuyen", r["career"]["nuyen"]["carried"].clone());
        return true;
    }
    false
}

pub fn conversion_range(ch: &V, r: &V) -> (i64, i64) {
    if r["manual"].truthy() { return (0, 0); }
    (-n(&ch["karma_to_nuyen"]).int(), r["karma"]["remaining"].int().max(0))
}
pub fn conversion_outcome(r: &V, c: i64) -> (bool, V, V, V) {
    let rate = r.get_or("karma_nuyen_rate", V::Int(2000));
    let (b, _) = finish_check(r, c);
    let k = &r["karma"]["remaining"] - c;
    let nu = &r["nuyen"]["remaining"] + V::Int(c) * &rate;
    let (kl, nl) = (vmax(&V::Int(0), &(&k - 5)), vmax(&V::Int(0), &(&nu - 5000)));
    (!b.is_empty(), &kl * &rate + &nl, kl, nl)
}
pub fn best_conversion(ch: &V, r: &V) -> i64 {
    let (lo, hi) = conversion_range(ch, r);
    let mut best: Option<(bool, V, i64, i64)> = None;
    for c in lo..=hi {
        let (b, lost, _, _) = conversion_outcome(r, c);
        let better = match &best { None => true, Some((bb, bl, ba, _)) => (b as i32) < (*bb as i32) || (b == *bb && (lost < *bl || (lost == *bl && c.abs() < *ba))) };
        if better { best = Some((b, lost, c.abs(), c)); }
    }
    best.map(|x| x.3).unwrap_or(lo)
}

// ---------------------------------------------------------------- career (Core p.68-69)
fn career(ch: &V, r: &V) -> V {
    let dt = data();
    let cr = &ch["career"];
    let fin = cr["finished"].truthy();
    let (aa, sk) = (&r["attrs"], &r["skills"]);
    let mut out = d! {"finished" => fin};
    out.set("status", if !fin { "Still in character creation" } else if !r["legal"].truthy() { "Build isn't legal yet: fix the Build" } else { "In play" });
    let mut rows: Vec<V> = vec![];
    let klog = cr["karma_log"].l();
    // Edge follows the log in order (user's request, Dec 2026): burning Edge (Core p.48) lowers it by 1, even to 0, and a later raise
    // starts from there; so Edge's "from" and current value are the last accepted Edge row's "To" (else the creation rating)
    let mut edge_run = aa["Edge"]["rating"].clone();
    for e in klog {
        let typ = opt_str(&e["type"]);
        let nm = opt_str(&e["what"]);
        let edge_row = typ == "Burn Edge" || (typ == "Attribute" && nm == "Edge");
        let gtyp = ["Initiation", "Submersion", "Transhumanism"].contains(&typ.as_str());
        let created = match typ.as_str() {
            "Attribute" => if aa.has(&nm) { aa[nm.as_str()]["rating"].clone() } else { V::Int(0) },
            "Active skill" => if sk.has(&nm) { sk[nm.as_str()]["rank"].clone() } else { V::Int(0) },
            "Initiation" | "Submersion" => n(&ch["initiation"]),
            "Transhumanism" => n(&ch["transhuman"]),
            _ => V::Int(0),
        };
        let mut prior = V::Int(0);
        for p in &rows { if p["type"].s() == typ && (gtyp || (!nm.is_empty() && p["what"].s() == nm)) { prior = vmax(&prior, &p["to"]); } }
        let frm = if !e["from"].blank() { n(&e["from"]) } else if edge_row { edge_run.clone() } else { vmax(&created, &prior) };
        let to = if typ == "Burn Edge" { &frm - &V::Int(1) } else { n(&e["to"]) };
        let auto = if typ.is_empty() { V::from("") } else {
            match typ.as_str() {
                "Attribute" | "Active skill" => if to > frm { karma_ranks(&to, &frm) } else { V::Int(0) },
                _ if gtyp => if to > frm { V::Int(10) * (&to - &frm) + tri(&to) - tri(&frm)
                    - if typ == "Transhumanism" { V::Int(0) } else { V::Int(2) * (&to - &frm) * &r["gm_level"] } } else { V::Int(0) },
                "Knowledge skill" => V::Int(3),
                // Polyglot (Companion p.135): a new language 2 Karma per rank, raising one 1 per rank (up to 4, native)
                "Language (Polyglot)" => if to > frm { if frm == 0 { &to * 2 } else { &to - &frm } } else { V::Int(0) },
                "Specialization" | "Expertise" | "Spell" | "Complex form" => V::Int(5),
                "Positive quality" | "Remove negative quality" => {
                    let q = dt.quality.get(&nm);
                    // game master's optional rules: Augmentation Acclimation / Cyborg and Group Membership not doubled in play; buying off a
                    // SINner quality 3 x (Criminal 4 x) with the alternate SIN qualities
                    let mul = if typ == "Positive quality" {
                        if (gm_on(ch, "acclim_cyborg") && gm_data("acclim_cyborg").l().iter().any(|x| x.s() == nm))
                            || (gm_on(ch, "group_membership") && nm == gm_data("group_membership").s()) { 1 } else { 2 }
                    } else if gm_on(ch, "alt_sin") && gm_data("sin_buyoff").has(&nm) { gm_data("sin_buyoff")[nm.as_str()].int() } else { 2 };
                    V::Int(mul) * (if q.is_none() { V::Int(0) } else { q["karma"].clone() }) * vmax(&V::Int(1), &to)
                }
                _ => V::Int(0),
            }
        };
        let ov = e["override"].clone();
        let used = if !ov.blank() { n(&ov) } else { n(&auto) };
        let req = if dt.skill.has(&nm) { dt.skill[nm.as_str()]["req"].s().to_string() } else { String::new() };
        let mt = ch["magic_type"].s();
        let st: String = if !n(&e["earned"]).truthy() && typ.is_empty() { String::new() }
            else if !fin { "Finish creation first".into() }
            else if typ.is_empty() { "OK".into() }
            else if typ == "Burn Edge" { if frm < 1 { "No Edge left to burn".into() } else { "OK".into() } }
            else if typ == "Attribute" && !aa.has(&nm) { "Pick an attribute".into() }
            else if typ == "Active skill" && !sk.has(&nm) { "Pick an active skill".into() }
            else if (typ == "Positive quality" || typ == "Remove negative quality") && !dt.quality.has(&nm) && ov.blank() { "Quality not found: use Cost override".into() }
            else if (typ == "Attribute" || typ == "Active skill" || gtyp) && to <= frm { format!("To must be above {}", fmt_num(&frm)) }
            else if typ == "Transhumanism" && !(mt.is_empty() || mt == "Mundane") { "Transhumanism: mundanes only".into() }
            else if typ == "Attribute" && nm != "Magic/Resonance" && to > aa[nm.as_str()]["eff_max"] { format!("Above attribute max ({})", fmt_num(&aa[nm.as_str()]["eff_max"])) }
            // game master's optional rule (unrestricted skill ranks, Companion p.153): no maximum in play
            else if typ == "Active skill" && !gm_on(ch, "unrestricted_skills") && to > (&sk[nm.as_str()]["max"] + 3) { format!("Above skill max ({})", (&sk[nm.as_str()]["max"] + 3).py()) }
            else if typ == "Active skill" && ((req == "MAG" && !has(&MAGICIANS, mt)) || (req == "AST" && !has(&ASTRAL, mt) && !r["astral_skill_ok"].truthy()) || (req == "RES" && mt != "Technomancer")) { "Needs magic / Resonance".into() }
            else if typ == "Active skill" && (nm == "Conjuring" || nm == "Enchanting") && mt == "Mystic Adept" && gm_on(ch, "alt_mystic_adept") { gm_msg("alt_ma") }
            else if typ == "Language (Polyglot)" && !has_quality(ch, "positive", "Polyglot") { "Needs the Polyglot quality".into() }
            else if typ == "Language (Polyglot)" && to <= frm { format!("To must be above {}", fmt_num(&frm)) }
            else if typ == "Language (Polyglot)" && to > 4 { "At most rank 4 (native)".into() }
            else if typ == "Other" && ov.blank() { "Enter the cost in Cost override".into() }
            else { "OK".into() };
        if edge_row && st == "OK" { edge_run = to.clone(); }
        rows.push(d! {"type" => typ.as_str(), "what" => nm.as_str(), "from" => frm, "to" => to, "auto" => auto, "used" => used, "status" => st, "earned" => n(&e["earned"])});
    }
    out.set("karma_rows", V::List(rows.clone()));
    let manual = r["manual"].truthy();
    let kr = &r["karma"]["remaining"];
    let mut carried = if fin { if manual { kr.clone() } else { vmax(&V::Int(0), &vmin(kr, &V::Int(5))) } } else { V::Int(0) };
    if fin && !cr["carry_karma"].blank() { carried = n(&cr["carry_karma"]); }
    let earned = pysum(rows.iter().map(|x| &x["earned"]));
    let spent = pysum(rows.iter().filter(|x| x["status"].s() == "OK").map(|x| &x["used"]));
    let tke0 = if manual && fin { n(&ch["manual_tke"]) } else { carried.clone() };
    let avail = &carried + &earned - &spent;
    out.set("karma_status", if avail < 0 { "Overspent" } else { "OK" });
    out.set("karma", d! {"carried" => carried, "earned" => earned.clone(), "spent" => spent, "available" => avail, "tke" => tke0 + earned});
    let nr = &r["nuyen"]["remaining"];
    let mut ncar = if fin { if manual { nr.clone() } else { vmax(&V::Int(0), &vmin(nr, &V::Int(5000))) } } else { V::Int(0) };
    if fin && !cr["carry_nuyen"].blank() { ncar = n(&cr["carry_nuyen"]); }
    let inc = pysum(cr["nuyen_log"].l().iter().map(|x| n(&x["income"])).collect::<Vec<_>>().iter());
    let exp = pysum(cr["nuyen_log"].l().iter().map(|x| n(&x["expense"])).collect::<Vec<_>>().iter());
    let bal = &ncar + &inc - &exp - &r["gear_play_cost"];
    out.set("nuyen_status", if bal < 0 { "Overspent" } else { "OK" });
    out.set("nuyen", d! {"carried" => ncar.clone(), "income" => inc, "expenses" => exp, "gear" => r["gear_play_cost"].clone(), "balance" => bal});
    let mut running = ncar;
    let mut nrows = vec![];
    for x in cr["nuyen_log"].l() { running = running + n(&x["income"]) - n(&x["expense"]); nrows.push(running.clone()); }
    out.set("nuyen_running", V::List(nrows));
    let raised = |kind: &str, name: Option<&str>| {
        let mut m: Option<V> = None;
        for x in &rows {
            if x["type"].s() == kind && x["status"].s() == "OK" && name.map(|nm| x["what"].s() == nm).unwrap_or(true) {
                m = Some(match m { None => x["to"].clone(), Some(v) => vmax(&v, &x["to"]) });
            }
        }
        m.unwrap_or(V::Int(0))
    };
    let mut cur_a = V::dict();
    for a in &dt.all_attrs {
        let c = if a == "Edge" { edge_run.clone() } else { vmax(&aa[a.as_str()]["rating"], &raised("Attribute", Some(a))) };
        cur_a.set(a, d! {"creation" => aa[a.as_str()]["rating"].clone(), "current" => c.clone(), "augmented" => &aa[a.as_str()]["augmented"] + &c - &aa[a.as_str()]["rating"]});
    }
    let mut cur_s = V::dict();
    for s in dt.skills.l() {
        let nm = s["name"].s();
        let sn = &sk[nm];
        let c = vmax(&sn["rank"], &raised("Active skill", Some(nm)));
        let linked = s["linked"].s();
        let att = if linked == "Magic" || linked == "Resonance" { "Magic/Resonance" } else { linked };
        let gain = if cur_a.has(att) { &cur_a[att]["current"] - &cur_a[att]["creation"] } else { V::Int(0) };
        let pool = if c > 0 { vmax(&sn["eff_rank"], &(&c + &sn["recorder"] + ia_boost(sn["ia"].int(), c.int()))) + &sn["attr"] + &gain } else { &sn["pool"] + &gain };
        let mut specs: Vec<String> = if sn["spec"].truthy() && sn["rank"] > 0 { vec![sn["spec"].py()] } else { vec![] };
        let mut expert = String::new();
        for (x, e) in rows.iter().zip(klog.iter()) {
            if x["status"].s() != "OK" || x["what"].s() != nm { continue; }
            let det = e["detail"].s().trim().to_string();
            if x["type"].s() == "Specialization" { specs.push(if det.is_empty() { "Specialization".into() } else { det }); }
            else if x["type"].s() == "Expertise" && expert.is_empty() {
                expert = if !det.is_empty() { det } else { specs.first().cloned().unwrap_or("Expertise".into()) };
                specs.retain(|y| *y != expert);
            }
        }
        let spec = specs.first().cloned().unwrap_or_default();
        cur_s.set(nm, d! {"creation" => sn["rank"].clone(), "current" => c, "pool" => pool.clone(), "spec" => spec.as_str(), "expertise" => expert.as_str(),
            "specs" => V::List(specs.iter().map(|x| V::from(x.as_str())).collect()),
            "pool_spec" => if !spec.is_empty() { &pool + 2 } else { V::None }, "pool_expert" => if !expert.is_empty() { &pool + 3 } else { V::None }});
    }
    out.set("attrs", cur_a);
    out.set("skills", cur_s);
    out.set("initiation", vmax(&vmax(&n(&ch["initiation"]), &raised("Initiation", None)), &raised("Submersion", None)));
    let th = vmax(&n(&ch["transhuman"]), &raised("Transhumanism", None));
    out.set("transhuman", th.clone());
    out.set("essence", vround(&(V::Int(6) - vmax(&V::Int(0), &vround(&(&r["ware_essence"] - &th), 5))), 5));
    out
}

// ---------------------------------------------------------------- files
pub fn load(path: &str) -> Result<V, String> {
    let text = crate::fsx::read_to_string(path).map_err(|e| e.to_string())?;
    let mut ch = V::parse(&text)?;
    if !ch.is_dict() { return Err("not a character file".into()); }
    ch.remove_key("app_version");
    resolve_ids(&mut ch);
    Ok(normalize(ch))
}

/// rows of a list field (empty if it isn't a list)
fn rows_mut<'a>(v: &'a mut V, k: &str) -> Option<&'a mut Vec<V>> { if v[k].is_list() { Some(v[k].lm()) } else { None } }

/// For saving: every catalog reference gets its id next to its name (gear, qualities, powers, martial arts, vehicle and
/// deck designs: an "id" field on the row, a vehicle design's base "base_id", a deck design's case "case_id"; spells and complex forms, kept as names: lists
/// "spell_ids" / "form_ids" beside them). An item the data doesn't know is saved by name only.
pub fn with_ids(ch: &V) -> V {
    let mut out = ch.clone();
    let tag = |row: &mut V, kind: &str, key: &str, idk: &str| {
        if !row.is_dict() { return; }
        match catalog_id(kind, row[key].s()) { Some(i) => row.set(idk, i.as_str()), None => { row.remove_key(idk); } }
    };
    for (list, kind, key) in [("gear", "gear", "name"), ("positive", "qualities", "name"), ("negative", "qualities", "name"),
                              ("martial_arts", "martial_arts", "style")] {
        if let Some(rows) = rows_mut(&mut out, list) { for r in rows { tag(r, kind, key, "id"); } }
    }
    if out["magic"].is_dict() {
        if let Some(rows) = rows_mut(&mut out["magic"], "powers") { for r in rows { tag(r, "powers", "name", "id"); } }
        for (list, kind, idk) in [("spells", "spells", "spell_ids"), ("forms", "forms", "form_ids")] {
            if out["magic"][list].is_list() {
                let ids: Vec<V> = out["magic"][list].l().iter().map(|x| catalog_id(kind, x.s()).map(V::Str).unwrap_or(V::None)).collect();
                out["magic"].set(idk, V::List(ids));
            }
        }
    }
    if let Some(designs) = rows_mut(&mut out, "vehicle_designs") {
        for d in designs {
            tag(d, "gear", "base", "base_id");
            if let Some(mods) = rows_mut(d, "mods") { for m in mods { tag(m, "gear", "name", "id"); } }
        }
    }
    if let Some(designs) = rows_mut(&mut out, "deck_designs") {
        for d in designs {
            tag(d, "gear", "case", "case_id");
            if let Some(b) = rows_mut(d, "builtins") { for m in b { tag(m, "gear", "name", "id"); } }
        }
    }
    out
}

/// For opening: each saved reference becomes the item's current name (by its id, else by its name or an old name, see
/// resolve_name), and the ids are dropped (the character in memory refers to items by name). A fitted item's contents
/// naming a renamed host follow the rename.
pub fn resolve_ids(ch: &mut V) {
    // the collective "Random (no collective)" is "No collective" since Jan 2027 (Companion p.118)
    if ch.is_dict() && ch["collective"].s() == "Random (no collective)" { ch.set("collective", "No collective"); }
    let mut renamed: BTreeMap<String, String> = BTreeMap::new();
    let fix = |row: &mut V, kind: &str, key: &str, idk: &str, renamed: &mut BTreeMap<String, String>| {
        if !row.is_dict() { return; }
        let old = row[key].py();
        let id = row.remove_key(idk);
        if old.is_empty() { return; }
        let new = resolve_name(kind, &old, &id);
        if new != old { row.set(key, new.as_str()); if kind == "gear" { renamed.insert(old, new); } }
    };
    for (list, kind, key) in [("gear", "gear", "name"), ("positive", "qualities", "name"), ("negative", "qualities", "name"),
                              ("martial_arts", "martial_arts", "style")] {
        if let Some(rows) = rows_mut(ch, list) { for r in rows { fix(r, kind, key, "id", &mut renamed); } }
    }
    if ch["magic"].is_dict() {
        if let Some(rows) = rows_mut(&mut ch["magic"], "powers") { for r in rows { fix(r, "powers", "name", "id", &mut renamed); } }
        for (list, kind, idk) in [("spells", "spells", "spell_ids"), ("forms", "forms", "form_ids")] {
            let ids = ch["magic"].remove_key(idk);
            if !ch["magic"][list].is_list() { continue; }
            let names: Vec<V> = ch["magic"][list].l().iter().enumerate()
                .map(|(i, x)| if x.is_str() { V::Str(resolve_name(kind, x.s(), if ids.is_list() && i < ids.len() { ids.at(i) } else { &V::None })) } else { x.clone() })
                .collect();
            ch["magic"].set(list, V::List(names));
        }
    }
    if let Some(designs) = rows_mut(ch, "vehicle_designs") {
        for d in designs {
            fix(d, "gear", "base", "base_id", &mut BTreeMap::new());
            if let Some(mods) = rows_mut(d, "mods") { for m in mods { fix(m, "gear", "name", "id", &mut BTreeMap::new()); } }
        }
    }
    if let Some(designs) = rows_mut(ch, "deck_designs") {
        for d in designs {
            fix(d, "gear", "case", "case_id", &mut BTreeMap::new());
            if let Some(b) = rows_mut(d, "builtins") { for m in b { fix(m, "gear", "name", "id", &mut BTreeMap::new()); } }
        }
    }
    if renamed.is_empty() { return; }
    if let Some(rows) = rows_mut(ch, "gear") {
        let labels: std::collections::BTreeSet<String> = rows.iter().map(|r| r["label"].py()).filter(|l| !l.is_empty()).collect();
        for r in rows {
            let c = r["contents"].py();
            if let Some(n) = renamed.get(&c) { if !labels.contains(&c) { r.set("contents", n.as_str()); } }
        }
    }
}

pub fn save(ch: &V, path: &str, version: &str) -> Result<(), String> {
    let mut out = with_ids(ch);
    out.set("app_version", version);          // records the app version that saved it
    let tmp = format!("{path}.tmp");
    crate::fsx::write(&tmp, out.to_json(Some(1))).map_err(|e| e.to_string())?;
    crate::fsx::rename(&tmp, path).map_err(|e| e.to_string())
}

/// The spreadsheet's example character (build.py, if EXAMPLE:): Razor, ork street samurai.
pub fn example_character() -> V {
    let mut ch = new_character();
    for (k, v) in [("name", "Razor"), ("player", "Example"), ("concept", "Street samurai"), ("metatype", "Ork"), ("magic_type", "Mundane"), ("method", "Priority")] { ch.set(k, v); }
    ch.set("priorities", d! {"attributes" => "B", "metatype" => "D", "skills" => "C", "magic" => "E", "resources" => "A"});
    for (a, f, g, h) in [("Body", 2, 3, 0), ("Agility", 0, 5, 0), ("Reaction", 0, 4, 0), ("Strength", 0, 1, 1), ("Willpower", 0, 1, 1), ("Logic", 0, 0, 0),
                         ("Intuition", 0, 1, 1), ("Charisma", 0, 1, 0), ("Edge", 2, 0, 0)] {
        ch["attributes"][a].update(&d! {"adj" => f, "pts" => g, "karma" => h});
    }
    for (nm, pts, sp, paid) in [("Firearms", 6, "Pistols (Heavy)", "Points"), ("Close Combat", 4, "Blades", "Karma"), ("Athletics", 3, "", ""),
                                ("Perception", 3, "", ""), ("Stealth", 2, "", ""), ("Piloting", 1, "", "")] {
        ch["skills"][nm].update(&d! {"pts" => pts, "spec" => sp, "spec_paid" => paid});
    }
    ch.set("knowledge", V::List([("English", "Native Language"), ("Street Gangs", "Knowledge"), ("Or'zet", "Language")].iter()
        .map(|(nm, t)| d! {"name" => *nm, "type" => *t, "notes" => ""}).collect()));
    ch.set("positive", V::List(["High Pain Tolerance", "Ambidextrous"].iter().map(|nm| d! {"name" => *nm, "detail" => "", "level" => "", "override" => ""}).collect()));
    ch.set("negative", V::List([("SINner", "National SIN"), ("Distinctive Style", "Chrome mohawk")].iter()
        .map(|(nm, de)| d! {"name" => *nm, "detail" => *de, "level" => "", "override" => ""}).collect()));
    ch.set("contacts", V::List([("Mama Lu", "Fixer"), ("Doc Wire", "Street doc"), ("Tank", "Bartender")].iter()
        .map(|(nm, ro)| d! {"name" => *nm, "role" => *ro, "connection" => 2, "loyalty" => 2}).collect()));
    let gear: [(&str, i64, i64, &str, bool); 33] = [("Wired reflexes 2", 0, 0, "Betaware", false), ("Cybereyes 2", 0, 0, "", false), ("Smartlink (eye)", 0, 0, "", true),
        ("Low-light vision (eye)", 0, 0, "", true), ("Muscle toner", 3, 0, "", false), ("Dermal plating", 2, 0, "", false), ("Datajack", 0, 0, "", false),
        ("Ares Predator VI", 0, 0, "", false), ("Ares Alpha", 0, 0, "", false), ("Katana", 0, 0, "", false), ("Armor jacket", 0, 0, "", false),
        ("Helmet", 0, 0, "", false), ("Erika Elite", 0, 0, "", false), ("Fake SIN", 4, 0, "", false), ("Fake license", 4, 0, "", false),
        ("Medkit", 3, 0, "", false), ("Trauma patch", 0, 3, "", false), ("Bone lacing (aluminum)", 0, 0, "", false), ("Survival kit", 0, 0, "", false),
        ("Ingram Smartgun XI", 0, 0, "", false), ("Throwing knives", 0, 0, "", false), ("Monofilament whip", 0, 0, "", false), ("Gas mask", 0, 0, "", false),
        ("Subvocal mic", 0, 0, "", false), ("Trodes", 0, 0, "", false), ("Lined coat", 0, 0, "", false), ("Climbing gear", 0, 0, "", false),
        ("Grapple gun", 0, 0, "", false), ("Flashlight", 0, 0, "", false), ("Myomeric rope (10m)", 0, 0, "", false), ("Throwing stars", 0, 0, "", false),
        ("Tool kit", 0, 0, "", false), ("Lockpick set", 0, 0, "", false)];
    let mut gl: Vec<V> = vec![];
    for (nm, rt, q, gr, cap) in gear {
        let mut it = d! {"name" => nm, "rating" => if rt != 0 { V::Int(rt) } else { V::from("") }, "qty" => if q != 0 { V::Int(q) } else { V::from("") },
                         "grade" => gr, "capacity" => cap, "contents" => "", "in_play" => false};
        if nm == "Fake SIN" { it.set("label", "Joe Chummer"); }
        if nm == "Fake license" {          // one license per row, both on the fake SIN
            it.set("contents", "Joe Chummer"); it.set("label", "Concealed carry");
            let mut fw = it.clone(); fw.set("label", "Firearms");
            gl.push(it); gl.push(fw); continue;
        }
        gl.push(it);
    }
    let k = gl.iter().position(|x| x["name"].s() == "Ares Predator VI").unwrap_or(0);
    gl.insert(k + 1, d! {"name" => "Laser sight", "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "Ares Predator VI", "in_play" => false});
    ch.set("gear", V::List(gl));
    ch.set("lifestyle", "Middle (15 LP)");
    ch.set("months", 12);
    ch
}

/// Data lists for the pages
/// actions in a combat round (Core p.40): 1 Major and 1 Minor, plus 1 more Minor per Initiative die; a Major can be used for a Minor,
/// 4 Minors for a Major. Returns "1 Major + N Minor".
/// actions per combat round: 1 Major + 1 Minor + 1 Minor per Initiative die (Core p.40); a turn starts with at most 5 Minor Actions
/// (Core p.107), 6 with the optional rule Up to six Minor Actions (Companion p.151; `six` = the rule is on)
pub fn minor_cap(six: bool) -> i64 { if six { 6 } else { 5 } }
pub fn combat_actions(dice: i64, six: bool) -> String { combat_actions_x(dice, six, 0) }
/// with `extra` Minor Actions from elsewhere (Multitasking +2, Deadly Arts p.171; still within the cap, our reading)
pub fn combat_actions_x(dice: i64, six: bool, extra: i64) -> String {
    let (got, cap) = (1 + dice + extra, minor_cap(six));
    if got > cap { format!("1 Major + {cap} Minor (+1 before your turn)") } else { format!("1 Major + {got} Minor") }
}
/// the hover text for combat_actions(): how it was worked out
pub fn combat_actions_how(dice: i64, what: &str, six: bool) -> String { combat_actions_how_x(dice, what, six, 0) }
pub fn combat_actions_how_x(dice: i64, what: &str, six: bool, extra: i64) -> String {
    let (got, cap) = (1 + dice + extra, minor_cap(six));
    let capped = if got > cap { format!("\nA turn starts with at most {cap} Minor Actions (Core p.107): the {}th is gained at the start of the round \
        and lost unless used before your turn (an anytime action).", got) } else { String::new() };
    let rule = if six { "\nOptional rule Up to six Minor Actions (Companion p.151): the cap is 6." } else { "" };
    let mt = if extra > 0 { format!(" + {extra} Multitasking (Deadly Arts p.171)") } else { String::new() };
    format!("Actions per combat round (Core p.40): 1 Major + 1 Minor, plus 1 Minor per Initiative die\n{what}: {dice}D6 = 1 Major + 1 + {dice}{mt} = {got} Minor{capped}{rule}\n\
             A Major Action can be used as a Minor one; 4 Minor Actions can be used as a Major one.")
}
/// the character's physical Initiative dice: 1D6 plus ware / adept powers, never more than 5D6
/// Minor Actions the character gets besides the Initiative dice: Multitasking +2 (Deadly Arts p.171)
pub fn extra_minor(ch: &V) -> i64 { if power_level(ch, "Multitasking") > 0 { 2 } else { 0 } }
pub fn init_dice(r: &V) -> i64 { (1 + n(&r["gear_init"]).int() + n(&r["power_init"]).int()).min(5) }
/// the lifestyle in use (user's request, Dec 2026: marked on the Lifestyle page, row field "current"; none marked: the first). It sets
/// the healing modifier
pub fn lifestyle_in_use(ls: &[V]) -> usize { ls.iter().position(|l| l["current"].truthy()).unwrap_or(0) }
/// the character's lifestyles (user's request, Dec 2026: several, each with a location): ch["lifestyles"] = [{name, months, location}];
/// an older file, and the spreadsheet (one lifestyle cell), have only ch["lifestyle"] / ch["months"]: read as one entry
pub fn lifestyles(ch: &V) -> Vec<V> {
    if ch["lifestyles"].is_list() { return ch["lifestyles"].l().to_vec(); }
    if ch["lifestyle"].truthy() || n(&ch["months"]).truthy() { vec![d! {"name" => ch["lifestyle"].clone(), "months" => ch["months"].clone(), "location" => ""}] } else { vec![] }
}
/// a metamagic's data row (builder metamagics.py)
pub fn metamagic(name: &str) -> Option<V> { data().data["metamagics"].l().iter().find(|m| m["name"].s() == name).cloned() }
/// why a magic type can't learn a metamagic (None: it can)
pub fn metamagic_unmet(m: &V, mt: &str) -> Option<String> {
    let who = m["who"].s();
    // echoes (Core p.195, Hack & Slash p.67-69): technomancers only
    if who == "technomancer" { return if mt == "Technomancer" { None } else { Some(data().data["metamagic_who_msg"]["technomancer"].py()) }; }
    let ok = match who {
        "adept" => mt == "Adept" || mt == "Mystic Adept",
        "magician" => MAGICIANS.contains(&mt),
        _ => !(mt.is_empty() || mt == "Mundane" || mt == "Technomancer"),
    };
    if ok && !(mt.is_empty() || mt == "Mundane" || mt == "Technomancer") { None }
    else { Some(data().data["metamagic_who_msg"][if ok { "awakened" } else { who }].py()) }
}
/// an adept power's max level when its book entry states none (builder data.NO_MAX): only power points limit it
pub const NO_MAX: i64 = 99;
pub fn magic_types() -> Vec<String> { strs(&data().data["magic_types"]) }
pub fn adv_types() -> Vec<String> { strs(&data().data["adv_types"]) }
/// knowledge skill name suggestions (Core p.99 examples), A-Z
pub fn knowledge_suggestions() -> Vec<String> {
    let mut k = strs(&data().data["knowledge_suggestions"]);
    k.sort_by_key(|v| v.to_lowercase().replace(['[', ']'], ""));
    k
}
/// language name suggestions, A-Z
pub fn language_suggestions() -> Vec<String> {
    let mut l = strs(&data().data["language_suggestions"]);
    l.sort_by_key(|v| v.to_lowercase());
    l
}
/// a knowledge row's type is a language (Language, Specialist, Expert, Native)
pub fn is_language_type(t: &str) -> bool { t.starts_with("Language") || t == "Native Language" }
pub fn drug_names() -> Vec<String> {
    let mut dn: Vec<String> = vec![];
    for g in data().data["gear"].l() { if g["area"].s() == "Drugs" && !dn.contains(&g["name"].py()) { dn.push(g["name"].py()); } }
    for x in strs(&data().inj_extra) { if !dn.contains(&x) { dn.push(x); } }
    dn.sort_by_key(|a| a.to_lowercase());
    dn
}

// ---------------------------------------------------------------- Reputation and Heat (Core p.235-237; user's request, Dec 2026; app only)
/// what a Reputation gives (Core p.235-236), in our words
pub fn reputation_effect(rep: i64) -> String {
    if rep >= 10 { "+10 or more: you gain an Edge at the start of social dealings with the law, ordinary residents and other runners; hardened criminals gain one on you".into() }
    else if rep <= -10 { "−10 or less: the law, ordinary residents and other runners gain an Edge at the start of social dealings with you; you gain one with hardened criminals".into() }
    else { "No effect between −9 and +9".into() }
}
/// what a Heat score brings (Core p.236 table), in our words: every band reached
pub fn heat_effects(heat: i64) -> Vec<String> {
    let mut out = vec![];
    if heat >= 4 { out.push(format!("Law enforcement responds {} faster", if heat >= 7 { "50%" } else { "25%" })); }
    if heat >= 10 { out.push("At 10 the team's lowest-rated SIN is burned (flagged criminal, alerts when used)".into()); }
    if heat >= 11 { out.push("Two extra officers answer any call involving you".into()); }
    if heat >= 14 { out.push("On a Most Wanted list (law, a Big Ten corp or a major nation): regular pursuit".into()); }
    if heat >= 17 { out.push("Pursued across any border by deniable assets".into()); }
    if out.is_empty() { out.push("No effect (0-3)".into()); }
    out
}
