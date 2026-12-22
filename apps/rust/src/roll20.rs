//! Roll20 export: port of apps/python-qt/sr6/roll20.py (see its docstring for what the "Shadowrun, Sixth World" sheet's
//! importer needs). tests/compare_python.py checks the output matches the Python app's.
use crate::rules::{self, n};
use crate::value::*;
use crate::{d, l};
use regex::Regex;
use std::collections::BTreeMap;

fn skill_id(nm: &str) -> String { nm.to_lowercase().replace(' ', "_") }
fn look(m: &[(&str, &str)], k: &str, dflt: &str) -> String { m.iter().find(|(a, _)| *a == k).map(|x| x.1.to_string()).unwrap_or(dflt.to_string()) }
const GRADES: [(&str, &str); 5] = [("Standard", "STANDARD"), ("Alphaware", "ALPHA"), ("Betaware", "BETA"), ("Deltaware", "DELTA"), ("Used", "USED")];
const VEHICLE_SUBTYPES: [(&str, &str); 9] = [("Bikes", "BIKES"), ("Cars", "CARS"), ("Trucks & Vans", "TRUCKS"), ("Military & Security Vehicles", "OTHER"),
    ("Boats & Submarines", "BOATS"), ("Fixed-wing Aircraft", "FIXED_WING"), ("Rotorcraft & VTOL", "ROTORCRAFT"), ("Airships (LTAV)", "LTAV"), ("Gravdrive & Spacecraft", "GRAV")];
const DRONE_TYPES: [(&str, &str); 5] = [("Microdrones", "DRONE_MICRO"), ("Minidrones", "DRONE_MINI"), ("Small Drones", "DRONE_SMALL"), ("Medium Drones", "DRONE_MEDIUM"), ("Large Drones", "DRONE_LARGE")];
const SPELL_CATEGORIES: [(&str, &str); 5] = [("Combat", "Combat spells"), ("Detection", "Detection spells"), ("Health", "Heal spells"), ("Illusion", "Illusion spells"), ("Manipulation", "Manipulation spells")];
const SPELL_DURATIONS: [(&str, &str); 4] = [("I", "Instantaneous"), ("S", "Sustained"), ("L", "Limited"), ("P", "Permanent")];
const FORM_DURATIONS: [(&str, &str); 3] = [("I", "Immediate"), ("S", "Sustained"), ("P", "Permanent")];
const ATTR_IDS: [(&str, &str); 9] = [("Body", "BODY"), ("Agility", "AGILITY"), ("Reaction", "REACTION"), ("Strength", "STRENGTH"), ("Willpower", "WILLPOWER"),
    ("Logic", "LOGIC"), ("Intuition", "INTUITION"), ("Charisma", "CHARISMA"), ("Edge", "EDGE")];
const LANGUAGE_LEVELS: [(&str, &str); 4] = [("Language", ""), ("Language (Specialist)", " (Specialist)"), ("Language (Expert)", " (Expert)"), ("Native Language", " (Native)")];

fn or_blank(v: &V) -> V { if v.truthy() { v.clone() } else { V::from("") } }
fn spell_range(r: &V) -> &'static str {
    match r.py().replace("None", "").replace("LOS(A)", "LOS (A)").as_str() { "LOS" => "Line of sight", "LOS (A)" => "Line of sight (Area)", "Touch" | "T" => "Touch", _ => "Special" }
}
fn spell_features(sub: &V) -> V {
    let s = if sub.is_none() { String::new() } else { sub.py().to_lowercase() };
    let mut out = V::list();
    if s.contains("indirect") { out.push("indirect"); } else if s.contains("direct") { out.push("direct"); }
    else if s.contains("single") { out.push("sense_single"); } else if s.contains("multi") { out.push("sense_multi"); }
    if s.contains("area") { out.push("area"); }
    out
}
fn social(stats: &str) -> i64 { Regex::new(r"Social ([+–-]?\d+)").unwrap().captures(stats).map(|c| c[1].replace('–', "-").parse().unwrap_or(0)).unwrap_or(0) }
fn modes(stats: &str) -> String { Regex::new(r"\b((?:SS|SA|BF|FA)(?:/(?:SS|SA|BF|FA))*)\b").unwrap().captures(stats).map(|c| c[1].to_string()).unwrap_or_default() }
fn num_tok(t: &str) -> i64 { let t = t.trim(); if !t.is_empty() && t.chars().all(|c| c.is_numeric()) { t.parse().unwrap_or(0) } else { 0 } }
fn with(base: &V, kv: V) -> V { let mut o = base.clone(); o.update(&kv); o }

pub fn export(ch: &V, r: &V) -> V {
    let dt = rules::data();
    let c = &r["career"];
    let fin = c["finished"].truthy();
    let mtype = ch["magic_type"].s();
    let gear = r["gear"].l();
    let src = &ch["gear"];
    let mut attrs = V::list();          // Genesis "modifiedValue": the augmented value
    for (a, gid) in ATTR_IDS { attrs.push(d! {"id" => gid, "modifiedValue" => if fin { c["attrs"][a]["augmented"].clone() } else { r["attrs"][a]["augmented"].clone() }}); }
    let mag = if fin { c["attrs"]["Magic/Resonance"]["augmented"].clone() } else { r["magic_after_essence"].clone() };
    if !(mtype.is_empty() || mtype == "Mundane") || mag.truthy() { attrs.push(d! {"id" => if mtype == "Technomancer" { "RESONANCE" } else { "MAGIC" }, "modifiedValue" => mag}); }
    let mut skills = V::list();          // skills, knowledge, languages
    for s in dt.skills.l() {
        let nm = s["name"].s();
        let x = &r["skills"][nm];
        let rating = if fin { c["skills"][nm]["current"].clone() } else { x["eff_rank"].clone() };
        if rating <= 0 { continue; }
        let mut specs = V::list();
        if fin && c["skills"][nm]["expertise"].truthy() { specs.push(d! {"name" => c["skills"][nm]["expertise"].clone(), "expertise" => true}); }
        if fin && c["skills"][nm]["spec"].truthy() { specs.push(d! {"name" => c["skills"][nm]["spec"].clone(), "expertise" => false}); }
        if !fin && x["spec"].truthy() { specs.push(d! {"name" => x["spec"].clone(), "expertise" => false}); }
        skills.push(d! {"id" => skill_id(nm), "name" => nm, "attribute" => format!("@{{{}}}", s["linked"].s().to_lowercase()), "rating" => rating, "specializations" => specs,
            "influencedBy" => if x["augmented_by"].truthy() { l![x["augmented_by"].clone()] } else { V::list() }, "description" => ""});
    }
    for k in ch["knowledge"].l() {
        if !k["name"].truthy() { continue; }
        let t = if k["type"].truthy() { k["type"].py() } else { "Knowledge".into() };
        let lang = LANGUAGE_LEVELS.iter().find(|(a, _)| *a == t).map(|x| x.1);
        skills.push(d! {"id" => if lang.is_some() { "language" } else { "knowledge" }, "name" => format!("{}{}", k["name"].py(), lang.unwrap_or("")), "rating" => 0,
            "influencedBy" => if k["notes"].truthy() { l![k["notes"].clone()] } else { V::list() }, "description" => ""});
    }
    let mut quals = V::list();          // qualities (racial ones first)
    for q in r["racial"].l() {
        quals.push(d! {"name" => format!("{} (racial)", q["name"].py()), "choice" => or_blank(&q["detail"]), "positive" => q["type"].s() != "Negative",
            "page" => q.get_or("page", V::from("")), "description" => q.get_or("effect", V::from("")), "rating" => or_blank(&q["level"])});
    }
    for q in r["positive"].l().iter().chain(r["negative"].l()) {
        quals.push(d! {"name" => q["name"].clone(), "choice" => or_blank(&q["detail"]), "positive" => q["type"].s() == "Positive",
            "page" => q.get_or("page", V::from("")), "description" => q.get_or("effect", V::from("")), "rating" => or_blank(&q["level"])});
    }
    let mut fitted: BTreeMap<i64, Vec<&V>> = BTreeMap::new();          // host row -> accessory / mod rows
    for x in gear { if x["found"].truthy() && !x["on"].is_none() { fitted.entry(x["on"].int()).or_default().push(x); } }
    let acc = |i: usize| V::List(fitted.get(&(i as i64)).map(|v| v.iter().map(|a| d! {"name" => format!("{}{}", a["name"].py(), if a["rating"].truthy() { format!(" {}", rules::fmt_num(&a["rating"])) } else { String::new() }),
        "rating" => or_blank(&a["rating"])}).collect()).unwrap_or_default());
    let sk_pool = |nm: &str| if fin { c["skills"][nm]["pool"].clone() } else { r["skills"][nm]["pool"].clone() };
    let (mut ranged, mut melee, mut armors, mut augs, mut vehicles, mut drones, mut items, mut sins, mut licenses, mut matrix) =
        (V::list(), V::list(), V::list(), V::list(), V::list(), V::list(), V::list(), V::list(), V::list(), V::list());
    let mut primary: Option<usize> = None;
    for (i, x) in gear.iter().enumerate() {
        if x["found"].truthy() && x["worn"].truthy() && x["cat"].s() == "Armor" && x["defense"] > 0 && !rules::CUMULATIVE_ARMOR.contains(&x["name"].s()) {
            if primary.map(|p| x["defense"] > gear[p]["defense"]).unwrap_or(true) { primary = Some(i); }
        }
    }
    let dash5 = "—/—/—/—/—";
    for (i, x) in gear.iter().enumerate() {
        // fitted rows go in their host's accessories; an implanted device is also its own item (a commlink in the Matrix list)
        if !x["found"].truthy() || (!x["on"].is_none() && rules::implant_kind(x["name"].s()).is_none()) { continue; }
        let g = &dt.gear[x["name"].s()];
        let stats = if g["stats"].truthy() { g["stats"].py() } else { String::new() };
        let base = d! {"name" => x["name"].clone(), "page" => or_blank(&x["page"]), "description" => x["notes"].clone()};
        let (cat, area) = (x["cat"].s(), x["area"].s());
        let ar = x["ar"].py().replace("None", "");
        let ar_ok = ar.matches('/').count() == 4;          // "as bow", "by firearm": not five ranges
        if cat == "Ranged" && !ar_ok && ar.starts_with("as ") {
            items.push(with(&base, d! {"rating" => or_blank(&x["rating"]), "count" => x["qty"].clone(), "type" => area, "subType" => g.get_or("sub", V::from("")), "accessories" => acc(i)}));
        } else if cat == "Ranged" && area != "Grenades & Explosives" {
            let skill = if area == "Throwing Weapons" || area == "Bows & Crossbows" { "athletics" } else if area == "Heavy & Vehicle Weapons" { "engineering" } else { "firearms" };
            let title = format!("{}{}", skill[..1].to_uppercase(), &skill[1..]);
            ranged.push(with(&base, d! {"pool" => sk_pool(&title), "damage" => x["dv"].clone(), "skill" => skill, "type" => area, "subtype" => g.get_or("sub", V::from("")),
                "mode" => modes(&stats), "attackRating" => if ar_ok { ar.clone() } else { dash5.to_string() }, "ammunition" => rules::stat_token(&stats, "Ammo"),
                "wifi" => V::list(), "accessories" => acc(i)}));
        } else if (cat == "Melee" || cat == "Implant Weapon") && x["dv"].truthy() {
            let exotic = area == "Exotic Melee Weapons";
            melee.push(with(&base, d! {"pool" => sk_pool(if exotic { "Exotic Weapons" } else { "Close Combat" }), "damage" => x["dv"].clone(),
                "skill" => if exotic { "exotic_weapons" } else { "close_combat" }, "type" => area, "subtype" => g.get_or("sub", V::from("")),
                "attackRating" => if ar_ok { ar.clone() } else { dash5.to_string() }, "wifi" => V::list(), "accessories" => acc(i)}));
            if cat == "Implant Weapon" {
                augs.push(with(&base, d! {"level" => if x["rating"].truthy() { x["rating"].clone() } else { V::from("-") }, "quality" => look(&GRADES, x["grade"].s(), "STANDARD"), "essence" => x["ess"].clone()}));
            }
        } else if cat == "Armor" || cat == "Armor Accessory" {
            armors.push(with(&base, d! {"rating" => x["defense"].clone(), "socialrating" => social(&stats), "primary" => Some(i) == primary,
                "isIgnored" => (cat == "Armor" && Some(i) != primary && !rules::CUMULATIVE_ARMOR.contains(&x["name"].s())) || x["defense"] == 0 || !x["worn"].truthy()}));
        } else if rules::AUG_CATS.contains(&cat) {
            augs.push(with(&base, d! {"level" => if x["rating"].truthy() { x["rating"].clone() } else { V::from("-") }, "quality" => look(&GRADES, x["grade"].s(), "STANDARD"),
                "essence" => x["ess"].clone(), "accessories" => acc(i)}));
        } else if cat == "Vehicle" || cat == "Drone" {
            let mut st = stats.clone();
            for t in x["vstats"].py().replace("None", "").split(", ") {          // stats with the vehicle's mods applied
                if let Some((k, v)) = t.rsplit_once(' ') {
                    st = Regex::new(&format!(r"\b{} [^,]+", regex::escape(k))).unwrap().replace_all(&st, regex::NoExpand(&format!("{k} {v}"))).to_string();
                }
            }
            let hand_t = rules::stat_token(&st, "Hand");
            let hand: Vec<&str> = hand_t.split('/').collect();
            let mut v = with(&base, d! {"handlOn" => num_tok(hand[0]), "handlOff" => num_tok(hand[hand.len() - 1]), "accelOn" => num_tok(&rules::stat_token(&st, "Accel")),
                "speedIntOn" => num_tok(&rules::stat_token(&st, "Spd Int")), "speed" => num_tok(&rules::stat_token(&st, "Top Spd")), "body" => num_tok(&rules::stat_token(&st, "Body")),
                "armor" => num_tok(&rules::stat_token(&st, "Armor")), "pilot" => num_tok(&rules::stat_token(&st, "Pilot")), "sensor" => num_tok(&rules::stat_token(&st, "Sensor")),
                "seats" => rules::vehicle_seats(g), "accessories" => acc(i)});
            if cat == "Vehicle" { v.set("type", "VEHICLES"); v.set("subtype", look(&VEHICLE_SUBTYPES, area, "OTHER")); vehicles.push(v); }
            else { v.set("type", look(&DRONE_TYPES, area, "DRONE_SMALL")); v.set("subtype", ""); drones.push(v); }
        } else if x["name"].s() == "Fake SIN" {
            let nm = rules::sin_name(&src[i]);
            sins.push(d! {"name" => if nm.is_empty() { "Fake SIN".to_string() } else { nm }, "quality" => x["rating"].clone(), "description" => x["notes"].clone()});
        } else if x["name"].s() == "Fake license" && !src[i]["contents"].s().trim().is_empty() {
            let lab = src[i]["label"].s().trim().to_string();
            licenses.push(d! {"name" => format!("{} (Rating {})", if lab.is_empty() { "License".to_string() } else { lab }, rules::fmt_num(&x["rating"])), "sin" => src[i]["contents"].s().trim()});
        } else if cat == "Commlink" || cat == "Cyberdeck" {
            let dft = rules::stat_token(&stats, "D/F");
            let df: Vec<&str> = dft.split('/').collect();
            let ast = rules::stat_token(&stats, "A/S");
            let asl: Vec<&str> = ast.split('/').collect();
            let slots = Regex::new(r"Programs (\d+)|(\d+) active program slots?").unwrap().captures(&stats)
                .map(|c| c.get(1).or(c.get(2)).map(|m| m.as_str().parse::<i64>().unwrap_or(0)).unwrap_or(0)).unwrap_or(0);
            matrix.push(with(&base, d! {"subType" => cat.to_uppercase(), "deviceRating" => num_tok(&rules::stat_token(&stats, "Device Rating")), "concurrentPrograms" => slots,
                "attack" => if asl.len() == 2 { num_tok(asl[0]) } else { 0 }, "sleaze" => if asl.len() == 2 { num_tok(asl[1]) } else { 0 },
                "dataProcessing" => if df.len() == 2 { num_tok(df[0]) } else { 0 }, "firewall" => if df.len() == 2 { num_tok(df[1]) } else { 0 },
                "accessories" => acc(i), "programs" => V::list()}));
        } else {
            items.push(with(&base, d! {"rating" => or_blank(&x["rating"]), "count" => x["qty"].clone(), "type" => area, "subType" => g.get_or("sub", V::from("")), "accessories" => acc(i)}));
        }
    }
    let sin_names: Vec<String> = sins.l().iter().map(|s| s["name"].py()).collect();          // licenses need a SIN of that name
    let mut keep = V::list();
    for lic in licenses.l() {
        if sin_names.contains(&lic["sin"].py()) { keep.push(lic.clone()); continue; }
        items.push(d! {"name" => format!("Fake license: {}", lic["name"].py()), "rating" => "", "count" => 1, "type" => "ID", "subType" => "", "page" => "",
            "description" => format!("On SIN {}", lic["sin"].py()), "accessories" => V::list()});
    }
    let mut lifestyles = V::list();          // lifestyles: on the first fake SIN; without one, gear rows; the location in the custom name
    for l in rules::lifestyles(ch).iter().filter(|l| l["name"].truthy()) {
        let months = rules::fmt_num(&n(&l["months"]));
        let custom = if l["location"].truthy() { format!("{} ({})", l["name"].py(), l["location"].py()) } else { l["name"].py() };
        if sins.len() > 0 { lifestyles.push(d! {"customName" => custom.as_str(), "name" => l["name"].clone(), "paidMonths" => months.as_str(), "sin" => sins[0]["name"].clone()}); }
        else { items.push(d! {"name" => format!("Lifestyle: {custom}"), "rating" => "", "count" => 1, "type" => "Lifestyle", "subType" => "", "page" => "",
                              "description" => format!("{months} month(s) prepaid"), "accessories" => V::list()}); }
    }
    let spells = V::List(r["spells"].l().iter().map(|s| {          // magic / resonance
        let mut desc = vec![];
        if s.get_or("subtype", V::from("")).truthy() { desc.push(s["subtype"].py()); }
        if s["damage"].truthy() { desc.push(format!("Damage {}", s["damage"].py())); }
        let cat = s.get_or("category", V::from("")).py().replace("None", "");
        let du = s.get_or("duration", V::from("")).py().replace("None", "");
        d! {"name" => s["name"].clone(), "category" => look(&SPELL_CATEGORIES, &cat, &cat), "type" => s.get_or("type", V::from("")),
            "duration" => look(&SPELL_DURATIONS, &du, &du), "range" => spell_range(&s["range"]), "drain" => s.get_or("drain", V::from("")),
            "features" => spell_features(&s["subtype"]), "influencedBy" => V::list(), "page" => s.get_or("src", V::from("")), "description" => desc.join(", ")}
    }).collect());
    let powers = V::List(r["powers"].l().iter().map(|p| d! {"name" => format!("{}{}", p["name"].py(), if p["detail"].truthy() { format!(" ({})", p["detail"].py()) } else { String::new() }),
        "level" => or_blank(&p["level"]), "cost" => p["pp"].clone(), "page" => p.get_or("src", V::from("")), "description" => ""}).collect());
    let forms = V::List(r["forms"].l().iter().map(|f| {
        let du = f.get_or("duration", V::from("")).py().replace("None", "");
        d! {"name" => f["name"].clone(), "duration" => look(&FORM_DURATIONS, &du, &du), "fading" => f.get_or("fade", V::from("")), "influences" => V::list(),
            "page" => f.get_or("src", V::from("")), "description" => ""}
    }).collect());
    let arts = V::List(r["martial_arts"].l().iter().map(|m| {
        let mut techs = V::list();
        if m["signature"].truthy() { techs.push(m["signature"].clone()); }
        for t in Regex::new("[,;]").unwrap().split(&m["names"].py().replace("None", "")) { if !t.trim().is_empty() { techs.push(t.trim()); } }
        d! {"name" => m["style"].clone(), "techniques" => techs, "page" => "", "description" => ""}
    }).collect());
    let karma = if fin { c["karma"]["available"].clone() } else { r["karma"]["remaining"].clone() };
    let nuyen = if fin { c["nuyen"]["balance"].clone() } else { r["nuyen"]["remaining"].clone() };
    let grade = if fin { c["initiation"].clone() } else { n(&ch["initiation"]) };
    let mut notes = vec![];
    if ch["concept"].truthy() { notes.push(format!("Concept: {}", ch["concept"].py())); }
    if ch["notes"].truthy() { notes.push(ch["notes"].py()); }
    if ch["magic"]["tradition"].truthy() { notes.push(format!("Tradition: {}", ch["magic"]["tradition"].py())); }
    if ch["magic"]["mentor"].truthy() { notes.push(format!("Mentor spirit: {}", ch["magic"]["mentor"].py())); }
    let contacts = V::List(ch["contacts"].l().iter().filter(|x| x["name"].truthy()).map(|x| d! {"name" => x["name"].clone(), "type" => x.get_or("role", V::from("")),
        "loyalty" => n(&x["loyalty"]), "influence" => n(&x["connection"]), "description" => ""}).collect());
    let mut out = d! {"streetName" => ch["name"].clone(), "name" => ch.get_or("real_name", V::from("")), "gender" => ch.get_or("gender", V::from("")), "age" => ch.get_or("age", V::from("")),
        "size" => ch.get_or("size", V::from("")), "weight" => ch.get_or("weight", V::from("")), "metaType" => ch["metatype"].clone(), "freeKarma" => karma, "nuyen" => nuyen,
        "notes" => notes.join("\n"), "attributes" => attrs, "skills" => skills, "qualities" => quals, "armors" => armors, "items" => items, "augmentations" => augs,
        "vehicles" => vehicles, "drones" => drones, "sins" => sins, "lifestyles" => lifestyles, "licenses" => keep, "contacts" => contacts, "longRangeWeapons" => ranged,
        "closeCombatWeapons" => melee, "spells" => spells, "rituals" => V::list(), "adeptPowers" => powers, "complexForms" => forms, "martialArts" => arts, "matrixItems" => matrix};
    if fin { out.set("karma", c["karma"]["tke"].clone()); }
    if grade.truthy() { out.set(if mtype == "Technomancer" { "submersion" } else { "initiation" }, grade); }
    out
}
pub fn export_text(ch: &V, r: &V) -> String { export(ch, r).to_json(Some(1)) }
