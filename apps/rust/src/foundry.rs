//! Foundry VTT export (user's request, Dec 2026; UNTESTED: never imported into a real Foundry): a Foundry Actor document as
//! JSON for the community "shadowrun6-eden" system (github.com/yjeroen/foundry-shadowrun6-eden, 4.x). In Foundry, right-click
//! a Player actor and choose "Import Data" (Foundry's own import of a document file); the same route Genesis and Commlink 6
//! use with their "Shadowrun 6 Foundry Export".
//!
//! The field names and keys follow the system's template.json and module/config.js (keys only, nothing copied; the system is
//! GPL-3) and the MIT "chummer-sr6-foundry" converter's mapping (github.com/jbowensii/chummer-sr6-foundry). Only the
//! template-based types are written (actor Player; items gear, focus, quality, skill, spell, adeptpower, complexform,
//! contact, lifestyle, sin, martialartstyle, martialarttech), never the data-model types (mod, software), whose validation
//! we can't check here: accessories and vehicle mods are gear items saying what they're fitted to.
//!
//! Attributes: `base` = the unaugmented rating, `mod` = the augmentation (the system caps it at +4 itself); Magic /
//! Resonance after Essence loss; Essence is worked out by the system from the gear items' `essence`.
use crate::rules::{self, n};
use crate::value::*;
use crate::{d, l};
use regex::Regex;
use std::collections::BTreeMap;

/// the system's 19 active skill keys (template.json skill-template), by our skill name
const SKILLS: [(&str, &str); 19] = [("Astral", "astral"), ("Athletics", "athletics"), ("Biotech", "biotech"), ("Close Combat", "close_combat"),
    ("Con", "con"), ("Conjuring", "conjuring"), ("Cracking", "cracking"), ("Electronics", "electronics"), ("Enchanting", "enchanting"),
    ("Engineering", "engineering"), ("Exotic Weapons", "exotic_weapons"), ("Firearms", "firearms"), ("Influence", "influence"),
    ("Outdoors", "outdoors"), ("Perception", "perception"), ("Piloting", "piloting"), ("Sorcery", "sorcery"), ("Stealth", "stealth"), ("Tasking", "tasking")];
/// the system's specialization keys per skill (its localization keys); ours match after `norm_key`, or by the aliases below
const SPECS: [(&str, &str); 19] = [
    ("astral", "astral_combat astral_signatures emotional_stress spirit_types"),
    ("athletics", "archery climbing flying free_fall gymnastics sprinting swimming throwing"),
    ("biotech", "biotechnology cybertechnology first_aid medicine"),
    ("close_combat", "blades clubs unarmed"),
    ("con", "acting disguise impersonation performance"),
    ("conjuring", "banishing summoning"),
    ("cracking", "cybercombat electronic_warfare hacking"),
    ("electronics", "computer hardware software complex_forms"),
    ("enchanting", "alchemy artificing disenchanting"),
    ("engineering", "aeronautics_mechanic armorer automotive_mechanic demolitions gunnery industrial_mechanic lockpicking nautical_mechanic"),
    ("exotic_weapons", "chainsaws brawling air emitter laser launchers spray whips other"),
    ("firearms", "assault_cannons holdouts machine_pistols pistols_heavy pistols_light rifles shotguns submachine_guns machine_guns tasers"),
    ("influence", "etiquette instruction intimidation leadership negotiation"),
    ("outdoors", "navigation survival tracking"),
    ("perception", "aural scent tactile taste visual"),
    ("piloting", "aircraft ground_craft watercraft"),
    ("sorcery", "counterspelling ritual_spellcasting spellcasting"),
    ("stealth", "camouflage disguise palming sneaking"),
    ("tasking", "compiling decompiling registering"),
];
const SPEC_ALIASES: [(&str, &str); 4] = [("emotional_states", "emotional_stress"), ("unarmed_combat", "unarmed"), ("smgs", "submachine_guns"), ("taser", "tasers")];
const ATTRS: [(&str, &str); 8] = [("Body", "bod"), ("Agility", "agi"), ("Reaction", "rea"), ("Strength", "str"), ("Willpower", "wil"), ("Logic", "log"),
    ("Intuition", "int"), ("Charisma", "cha")];
/// our magic types -> the system's `mortype`
const MORTYPES: [(&str, &str); 6] = [("Full Magician", "magician"), ("Aspected Magician", "aspectedmagician"), ("Mystic Adept", "mysticadept"),
    ("Adept", "adept"), ("Technomancer", "technomancer"), ("Mundane", "mundane")];
const FAKE_SIN: [&str; 6] = ["ANYONE", "ROUGH_MATCH", "GOOD_MATCH", "SUPERFICIALLY_PLAUSIBLE", "HIGHLY_PLAUSIBLE", "SECOND_LIFE"];
const LIFESTYLES: [&str; 6] = ["street", "squatter", "low", "middle", "high", "luxury"];

/// lower case, runs of anything else as one "_" (as the system's keys are written)
pub fn norm_key(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() { out.push(c); } else if !out.ends_with('_') { out.push('_'); }
    }
    out.trim_matches('_').to_string()
}
fn spec_key(skill: &str, spec: &str) -> Option<String> {
    let k = norm_key(spec);
    let k = SPEC_ALIASES.iter().find(|(a, _)| *a == k).map(|x| x.1.to_string()).unwrap_or(k);
    SPECS.iter().find(|(s, _)| *s == skill).and_then(|(_, keys)| keys.split(' ').find(|x| *x == k)).map(|x| x.to_string())
}
fn int(s: &str) -> i64 { Regex::new(r"-?\d+").unwrap().find(s).and_then(|m| m.as_str().parse().ok()).unwrap_or(0) }
fn num_tok(t: &str) -> i64 { let t = t.trim(); if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) { t.parse().unwrap_or(0) } else { 0 } }
fn html(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").split('\n').filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{p}</p>")).collect()
}
fn s(v: &V) -> String { if v.is_none() { String::new() } else { v.py().replace("None", "") } }
fn has(hay: &str, words: &[&str]) -> bool { let h = hay.to_lowercase(); words.iter().any(|w| h.contains(w)) }

/// (gear type, subtype, weapon skill) for one of our gear rows, from its category, area and name
fn gear_type(cat: &str, area: &str, name: &str, sub: &str) -> (&'static str, &'static str, &'static str) {
    let nm = format!("{name} {sub}");
    match cat {
        "Ranged" => match area {
            "Tasers" => ("WEAPON_FIREARMS", "TASERS", "firearms"),
            "Hold-out Pistols" => ("WEAPON_FIREARMS", "HOLDOUTS", "firearms"),
            "Light Pistols" => ("WEAPON_FIREARMS", "PISTOLS_LIGHT", "firearms"),
            "Heavy Pistols" => ("WEAPON_FIREARMS", "PISTOLS_HEAVY", "firearms"),
            "Machine Pistols" => ("WEAPON_FIREARMS", "MACHINE_PISTOLS", "firearms"),
            "Submachine Guns" => ("WEAPON_FIREARMS", "SUBMACHINE_GUNS", "firearms"),
            "Shotguns" => ("WEAPON_FIREARMS", "SHOTGUNS", "firearms"),
            "Sniper Rifles" => ("WEAPON_FIREARMS", "RIFLE_SNIPER", "firearms"),
            "Rifles" => if has(&nm, &["assault"]) { ("WEAPON_FIREARMS", "RIFLE_ASSAULT", "firearms") } else { ("WEAPON_FIREARMS", "RIFLE_HUNTING", "firearms") },
            "Machine Guns" => if has(&nm, &["heavy", "hmg"]) { ("WEAPON_FIREARMS", "HMG", "firearms") }
                              else if has(&nm, &["medium", "mmg"]) { ("WEAPON_FIREARMS", "MMG", "firearms") } else { ("WEAPON_FIREARMS", "LMG", "firearms") },
            "Bows & Crossbows" => if has(&nm, &["crossbow"]) { ("WEAPON_RANGED", "CROSSBOWS", "athletics") } else { ("WEAPON_RANGED", "BOWS", "athletics") },
            "Throwing Weapons" => ("WEAPON_RANGED", "THROWING", "athletics"),
            "Grenades & Explosives" => if has(&nm, &["grenade"]) { ("AMMUNITION", "GRENADES", "athletics") } else { ("AMMUNITION", "EXPLOSIVES", "") },
            "Rockets & Missiles" => if has(&nm, &["missile"]) { ("AMMUNITION", "MISSILES", "") } else { ("AMMUNITION", "ROCKETS", "") },
            "Launchers" => ("WEAPON_SPECIAL", "LAUNCHERS", "engineering"),
            "Heavy & Vehicle Weapons" => if has(&nm, &["assault cannon"]) { ("WEAPON_FIREARMS", "ASSAULT_CANNON", "firearms") } else { ("WEAPON_SPECIAL", "OTHER_SPECIAL", "engineering") },
            _ => if has(&nm, &["dart"]) { ("WEAPON_SPECIAL", "DART", "exotic_weapons") } else { ("WEAPON_SPECIAL", "OTHER_SPECIAL", "exotic_weapons") },
        },
        "Melee" => match area {
            "Blades" => ("WEAPON_CLOSE_COMBAT", "BLADES", "close_combat"),
            "Clubs" => ("WEAPON_CLOSE_COMBAT", "CLUBS", "close_combat"),
            "Unarmed Weapons" => ("WEAPON_CLOSE_COMBAT", "UNARMED", "close_combat"),
            "Shields" => ("ARMOR", "ARMOR_SHIELD", ""),
            _ => if has(&nm, &["whip"]) { ("WEAPON_CLOSE_COMBAT", "WHIPS", "exotic_weapons") } else { ("WEAPON_CLOSE_COMBAT", "OTHER_CLOSE", "exotic_weapons") },
        },
        "Implant Weapon" => ("CYBERWARE", "CYBER_IMPLANT_WEAPON", "close_combat"),
        "Armor" => if has(&nm, &["helmet"]) { ("ARMOR", "ARMOR_HELMET", "") } else if has(&nm, &["shield"]) { ("ARMOR", "ARMOR_SHIELD", "") }
                   else if has(&nm, &["clothes", "clothing"]) { ("ARMOR", "ARMOR_CLOTHES", "") } else { ("ARMOR", "ARMOR_BODY", "") },
        "Armor Accessory" => if has(&nm, &["helmet"]) { ("ARMOR", "ARMOR_HELMET", "") } else if has(&nm, &["shield"]) { ("ARMOR", "ARMOR_SHIELD", "") } else { ("ARMOR_ADDITION", "", "") },
        "Cyberware" => match area {
            "Cyber Eyeware" => ("CYBERWARE", "CYBER_EYEWARE", ""),
            "Cyber Earware" => ("CYBERWARE", "CYBER_EARWARE", ""),
            "Cyberlimbs" => ("CYBERWARE", "CYBER_LIMBS", ""),
            _ => if has(&nm, &["cyberjack"]) { ("CYBERWARE", "CYBERJACK", "") } else if has(&nm, &["datajack"]) { ("CYBERWARE", "CYBER_HEADWARE", "") } else if has(&nm, &["commlink"]) { ("CYBERWARE", "COMMLINK", "") }
                 else if has(&nm, &["cyberdeck"]) { ("CYBERWARE", "CYBERDECK", "") } else if has(sub, &["head"]) { ("CYBERWARE", "CYBER_HEADWARE", "") }
                 else { ("CYBERWARE", "CYBER_BODYWARE", "") },
        },
        "Cyberlimb" => ("CYBERWARE", "CYBER_LIMBS", ""),
        "Bioware" => if has(&nm, &["cultured"]) { ("BIOWARE", "BIOWARE_CULTURED", "") } else { ("BIOWARE", "BIOWARE_STANDARD", "") },
        "Geneware" => if has(&nm, &["transgen"]) { ("GENETICS", "TRANSGENICS", "") } else { ("GENETICS", "AUGMENTICS", "") },
        "Nanotech" => if has(&nm, &["kit"]) { ("NANOWARE", "NANOTECH_KIT", "") } else { ("NANOWARE", "NANO_CYBERWARE", "") },
        "Commlink" => ("ELECTRONICS", "COMMLINK", ""),
        "Cyberdeck" => ("ELECTRONICS", "CYBERDECK", ""),
        "Electronics" => if name.starts_with("RCC") { ("ELECTRONICS", "RIGGER_CONSOLE", "") } else if has(&nm, &["rfid"]) { ("ELECTRONICS", "RFID", "") }
                         else { ("ELECTRONICS", "ELECTRONIC_ACCESSORIES", "") },
        "Software" => if name == "Autosoft" || has(&nm, &["autosoft"]) { ("SOFTWARE", "AUTOSOFT", "") }
                      else if has(&nm, &["activesoft", "knowsoft", "linguasoft"]) { ("SOFTWARE", "SKILLSOFT", "") }
                      else if name == "Cyberprogram, hacking" { ("SOFTWARE", "HACKING_PROGRAM", "") }
                      else if name == "Cyberprogram, basic" { ("SOFTWARE", "BASIC_PROGRAM", "") } else { ("SOFTWARE", "OTHER_PROGRAMS", "") },
        "ID" => ("ELECTRONICS", "ID_CREDIT", ""),
        "Drug" => ("CHEMICALS", "DRUGS", ""),
        "Toxin" => ("CHEMICALS", "TOXINS", ""),
        "Magical" => if has(&nm, &["formula"]) { ("MAGICAL", "MAGICAL_FORMULA", "") } else if has(&nm, &["lodge"]) { ("MAGICAL", "MAGIC_LODGE", "") }
                     else { ("MAGICAL", "MAGIC_SUPPLIES", "") },
        "Ammo" => ("AMMUNITION", "AMMUNITION", ""),
        "Vehicle Mod" | "Weapon Accessory" => ("ACCESSORY", "ACCESSORY", ""),
        "Vehicle" => ("VEHICLES", match area {
            "Bikes" => "BIKES", "Cars" => "CARS", "Trucks & Vans" => if has(&nm, &["van"]) { "VANS" } else { "TRUCKS" },
            "Boats & Submarines" => if has(&nm, &["submarine"]) { "SUBMARINES" } else if has(&nm, &["ship"]) { "SHIPS" } else { "BOATS" },
            "Fixed-wing Aircraft" => "FIXED_WING", "Rotorcraft & VTOL" => if has(&nm, &["vtol", "thunderbird", "t-bird"]) { "VTOL" } else { "ROTORCRAFT" },
            "Airships (LTAV)" => "LTAV", "Gravdrive & Spacecraft" => "GRAV", _ => "SPECIAL_VEHICLES" }, "piloting"),
        "Drone" => (match area { "Microdrones" => "DRONE_MICRO", "Minidrones" => "DRONE_MINI", "Medium Drones" => "DRONE_MEDIUM", "Large Drones" => "DRONE_LARGE", _ => "DRONE_SMALL" },
            if has(&nm, &["anthro"]) && !matches!(area, "Microdrones" | "Minidrones") { "ANTHRO" } else if has(&nm, &["boat", "aquatic", "water", "sub"]) { "AQUATIC" }
            else if has(&nm, &["air", "fly", "rotor", "wing", "copter", "plane", "kite"]) { "AIR" } else { "GROUND" }, "piloting"),
        "Tools" => ("TOOLS", "TOOLS", ""),
        _ => if has(&nm, &["survival", "climbing", "grapple", "rope"]) { ("SURVIVAL", "SURVIVAL_GEAR", "") }
             else if has(&nm, &["patch"]) { ("BIOLOGY", "SLAP_PATCHES", "") } else if has(&nm, &["medkit", "biomonitor"]) { ("BIOLOGY", "BIOTECH", "") }
             else { ("TOOLS", "TOOLS", "") },
    }
}
fn vtype(cat: &str, area: &str, name: &str) -> &'static str {
    let t = format!("{area} {name}");
    if cat == "Drone" { if has(&t, &["boat", "aquatic", "water"]) { "WATER" } else if has(&t, &["air", "fly", "rotor", "wing", "copter"]) { "AIR" } else { "GROUND" } }
    else if has(area, &["aircraft", "rotorcraft", "airship", "gravdrive"]) { "AIR" } else if has(area, &["boat"]) { "WATER" } else { "GROUND" }
}

pub fn export(ch: &V, r: &V) -> V {
    let dt = rules::data();
    let c = &r["career"];
    let fin = c["finished"].truthy();
    let mtype = ch["magic_type"].s();
    let gear = r["gear"].l();
    let src = &ch["gear"];
    let mut notes_extra: Vec<String> = vec![];
    // ---- attributes: base = unaugmented, mod = augmentation
    let mut attributes = V::dict();
    for (a, k) in ATTRS {
        let (base, aug) = if fin { (c["attrs"][a]["current"].clone(), c["attrs"][a]["augmented"].clone()) } else { (r["attrs"][a]["rating"].clone(), r["attrs"][a]["augmented"].clone()) };
        attributes.set(k, d! {"base" => base.clone(), "mod" => &aug - &base});
    }
    let mag = if fin { c["attrs"]["Magic/Resonance"]["augmented"].clone() } else { r["magic_after_essence"].clone() };
    let grade = if fin { c["initiation"].clone() } else { n(&ch["initiation"]) };
    let (techno, awakened) = (mtype == "Technomancer", !(mtype.is_empty() || mtype == "Mundane" || mtype == "Technomancer") || (mtype != "Technomancer" && mag.truthy()));
    attributes.set("mag", d! {"base" => if awakened { mag.clone() } else { V::Int(0) }, "mod" => 0, "initiation" => if techno { V::Int(0) } else { grade.clone() }});
    attributes.set("res", d! {"base" => if techno { mag.clone() } else { V::Int(0) }, "mod" => 0, "submersion" => if techno { grade.clone() } else { V::Int(0) }});
    let edge = if fin { c["attrs"]["Edge"]["augmented"].clone() } else { r["attrs"]["Edge"]["augmented"].clone() };
    // ---- active skills: every key, 0 when not had (the system's own list)
    let mut skills = V::dict();
    for (nm, k) in SKILLS {
        let rank = if fin { c["skills"][nm]["current"].clone() } else { r["skills"][nm]["eff_rank"].clone() };
        let spec_name = if fin { s(&c["skills"][nm]["spec"]) } else { s(&r["skills"][nm]["spec"]) };
        let expert_name = if fin { s(&c["skills"][nm]["expertise"]) } else { String::new() };
        let mut key = |name: &str, what: &str| -> String {
            if name.is_empty() { return String::new(); }
            match spec_key(k, name) { Some(x) => x, None => { notes_extra.push(format!("{nm} {what}: {name} (no matching key in the Foundry system, not set)")); String::new() } }
        };
        let (spec, expert) = (key(&spec_name, "specialization"), key(&expert_name, "expertise"));
        let rank = if rank.is_none() { V::Int(0) } else { rank };
        skills.set(k, d! {"points" => rank, "specialization" => spec, "expertise" => expert, "modifier" => 0});
    }
    let mut items = V::list();
    let item = |name: &str, typ: &str, sys: V| { let mut b = d! {"genesisID" => "", "product" => "", "page" => 0, "description" => ""}; b.update(&sys); d! {"name" => name, "type" => typ, "system" => b} };
    // ---- knowledge skills and languages (points: 1 language, 2 specialist, 3 expert, 4 native)
    for k in ch["knowledge"].l() {
        if !k["name"].truthy() { continue; }
        let t = s(&k["type"]);
        let pts = match t.as_str() { "Language" => 1, "Language (Specialist)" => 2, "Language (Expert)" => 3, "Native Language" => 4, _ => 0 };
        items.push(item(&k["name"].py(), "skill", d! {"genesisID" => if pts > 0 { "language" } else { "knowledge" }, "points" => pts, "modifier" => 0}));
    }
    // ---- qualities (racial ones marked as such)
    let quality = |q: &V, racial: bool| {
        let lv = n(&q["level"]);
        let mut desc = vec![];
        if racial { desc.push("Metatype trait (racial).".to_string()); }
        if q["page"].truthy() { desc.push(s(&q["page"])); }
        item(&q["name"].py(), "quality", d! {"category" => if q["type"].s() == "Negative" { "DISADVANTAGE" } else { "ADVANTAGE" }, "level" => lv > 0, "value" => lv,
            "explain" => s(&q["detail"]), "modifier" => V::list(), "description" => html(&desc.join("\n"))})
    };
    for q in r["racial"].l() { items.push(quality(q, true)); }
    for q in r["positive"].l().iter().chain(r["negative"].l()) { items.push(quality(q, false)); }
    // ---- gear: fitted rows as their own items that name their host; the host lists them in its accessories line
    let mut fitted: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for x in gear { if x["found"].truthy() && !x["on"].is_none() { fitted.entry(x["on"].int() as usize).or_default().push(x["name"].py()); } }
    let mut primary: Option<usize> = None;
    for (i, x) in gear.iter().enumerate() {
        if x["found"].truthy() && x["worn"].truthy() && x["cat"].s() == "Armor" && x["defense"] > 0 && !rules::CUMULATIVE_ARMOR.contains(&x["name"].s())
            && primary.map(|p| x["defense"] > gear[p]["defense"]).unwrap_or(true) { primary = Some(i); }
    }
    let mut licenses: Vec<(String, String)> = vec![];          // (SIN name, license text)
    let mut sins: Vec<(String, i64)> = vec![];
    for (i, x) in gear.iter().enumerate() {
        if !x["found"].truthy() { continue; }
        let name = x["name"].py();
        let g = &dt.gear[x["name"].s()];
        let stats = s(&g["stats"]);
        let (cat, area) = (x["cat"].s(), x["area"].s());
        let rating = n(&x["rating"]);
        let qty = { let q = n(&x["qty"]); if q.truthy() { q } else { V::Int(1) } };
        if name == "Fake SIN" {
            let nm = rules::sin_name(&src[i]);
            sins.push((if nm.is_empty() { "Fake SIN".to_string() } else { nm }, rating.int()));
            continue;
        }
        if name == "Fake license" {
            let lab = src[i]["label"].s().trim().to_string();
            licenses.push((src[i]["contents"].s().trim().to_string(), format!("License: {} (Rating {})", if lab.is_empty() { "License".to_string() } else { lab }, rules::fmt_num(&rating))));
            continue;
        }
        let mut desc: Vec<String> = vec![];
        if x["notes"].truthy() { desc.push(s(&x["notes"])); }
        if x["page"].truthy() { desc.push(s(&x["page"])); }
        if !x["on"].is_none() { desc.push(format!("Fitted to / on: {}.", gear[x["on"].int() as usize]["name"].py())); }
        if x["grade"].truthy() && x["grade"].s() != "Standard" { desc.push(format!("Grade: {}", x["grade"].py())); }
        if src[i]["label"].truthy() { desc.push(format!("Label: {}", src[i]["label"].py())); }
        let page = int(&s(&x["page"]).rsplit("p.").next().unwrap_or("").to_string());
        let common = d! {"page" => page, "description" => html(&desc.join("\n")), "count" => qty.clone(), "countable" => qty > 1,
            "rating" => rating.clone(), "needsRating" => rating > 0, "price" => x["unit"].clone(), "priceDef" => "", "avail" => x["avail"].clone(),
            "availDef" => format!("{}{}", rules::fmt_num(&x["avail"]), s(&x["legal"])), "notes" => "",
            "accessories" => fitted.get(&i).map(|v| v.join(", ")).unwrap_or_default()};
        if rules::is_focus(x["name"].s()) {
            let mut sys = common.clone();
            sys.set("rating", rating.clone());
            items.push(item(&name, "focus", sys));
            continue;
        }
        let (typ, sub, skill) = gear_type(cat, area, &name, &s(&g["sub"]));
        let mut sys = common;
        sys.update(&d! {"type" => typ, "subtype" => sub, "essence" => x["ess"].clone()});
        let dv = s(&x["dv"]);
        if !skill.is_empty() && !dv.is_empty() && cat != "Vehicle" && cat != "Drone" {          // a weapon
            let ar = s(&x["ar"]);
            let ars: Vec<i64> = ar.split('/').map(num_tok).collect();
            let modes = Regex::new(r"\b((?:SS|SA|BF|FA)(?:/(?:SS|SA|BF|FA))*)\b").unwrap().captures(&stats).map(|c| c[1].to_string()).unwrap_or_default();
            sys.update(&d! {"skill" => skill, "skillSpec" => "", "dmg" => int(&dv), "stun" => dv.contains('S'), "dmgDef" => dv.as_str(),
                "attackRating" => if ars.len() == 5 { V::List(ars.iter().map(|v| V::Int(*v)).collect()) } else { l![0, 0, 0, 0, 0] },
                "modes" => d! {"SS" => modes.contains("SS"), "SA" => modes.contains("SA"), "BF" => modes.contains("BF"), "FA" => modes.contains("FA")},
                "ammocap" => int(&rules::stat_token(&stats, "Ammo")), "strWeapon" => dv.contains("STR") || dv.contains("Str")});
        }
        if typ == "ARMOR" || cat == "Armor Accessory" {          // worn armor that counts toward Defense Rating
            let counted = x["worn"].truthy() && x["defense"] > 0 && (cat != "Armor" || Some(i) == primary || rules::CUMULATIVE_ARMOR.contains(&x["name"].s()));
            let social = Regex::new(r"Social ([+–-]?\d+)").unwrap().captures(&stats).map(|c| c[1].replace('–', "-").parse::<i64>().unwrap_or(0)).unwrap_or(0);
            sys.update(&d! {"defense" => x["defense"].clone(), "social" => social, "usedForPool" => counted});
        }
        if cat == "Commlink" || cat == "Cyberdeck" || sub == "RIGGER_CONSOLE" || sub == "COMMLINK" || sub == "CYBERDECK" || sub == "CYBERJACK" {
            let df: Vec<i64> = rules::stat_token(&stats, "D/F").split('/').map(num_tok).collect();
            let asl: Vec<i64> = rules::stat_token(&stats, "A/S").split('/').map(num_tok).collect();
            let slots = Regex::new(r"Programs (\d+)|(\d+) active program slots?").unwrap().captures(&stats)
                .map(|c| c.get(1).or(c.get(2)).map(|m| m.as_str().parse::<i64>().unwrap_or(0)).unwrap_or(0)).unwrap_or(0);
            let dr = num_tok(&rules::stat_token(&stats, "Device Rating"));
            sys.update(&d! {"isElectronicMatrixDevice" => true, "matrix" => d! {"deviceRating" => if dr > 0 { dr } else { rating.int().max(1) }},
                "a" => if asl.len() == 2 { asl[0] } else { 0 }, "s" => if asl.len() == 2 { asl[1] } else { 0 },
                "d" => if df.len() == 2 { df[0] } else { 0 }, "f" => if df.len() == 2 { df[1] } else { 0 }, "progSlots" => slots});
        }
        if cat == "Vehicle" || cat == "Drone" {
            let mut st = stats.clone();
            for t in s(&x["vstats"]).split(", ") {          // the stats with the vehicle's mods applied
                if let Some((k, v)) = t.rsplit_once(' ') {
                    st = Regex::new(&format!(r"\b{} [^,]+", regex::escape(k))).unwrap().replace_all(&st, regex::NoExpand(&format!("{k} {v}"))).to_string();
                }
            }
            let pair = |key: &str| { let t = rules::stat_token(&st, key); let p: Vec<&str> = t.split('/').collect(); (num_tok(p[0]), num_tok(p[p.len() - 1])) };
            let (h_on, h_off) = pair("Hand");
            let (a_on, a_off) = pair("Accel");
            let (s_on, s_off) = pair("Spd Int");
            sys.update(&d! {"handlOn" => h_on, "handlOff" => h_off, "accOn" => a_on, "accOff" => a_off, "spdiOn" => s_on, "spdiOff" => s_off,
                "tspd" => num_tok(&rules::stat_token(&st, "Top Spd")), "bod" => num_tok(&rules::stat_token(&st, "Body")), "arm" => num_tok(&rules::stat_token(&st, "Armor")),
                "pil" => num_tok(&rules::stat_token(&st, "Pilot")), "sen" => num_tok(&rules::stat_token(&st, "Sensor")), "sea" => rules::vehicle_seats(g),
                "vtype" => vtype(cat, area, &name), "vehicle" => d! {"opMode" => "manual"}});
        }
        items.push(item(&name, "gear", sys));
    }
    // ---- SINs (fake SIN rating -> the system's SIN quality), licenses in the SIN's description
    for x in sin_items(&sins, &licenses, &mut notes_extra) { items.push(x); }
    // ---- lifestyle (on the first SIN)
    if ch["lifestyle"].truthy() {
        let lname = ch["lifestyle"].py();
        let key = LIFESTYLES.iter().find(|k| lname.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| w == **k)).copied().unwrap_or("middle");
        let months = n(&ch["months"]);
        let total = &r["nuyen"]["lifestyle"];
        let monthly = if months > 0 && total.truthy() { V::Int((total.num() / months.num()).round() as i64) } else { V::Int(0) };
        let first_sin = sins.first().map(|x| x.0.clone()).unwrap_or_default();
        items.push(item(&lname, "lifestyle", d! {"type" => key, "paid" => months, "cost" => monthly, "sin" => first_sin}));
    }
    // ---- spells, adept powers, complex forms
    for sp in r["spells"].l() {
        let cat = s(&sp["category"]).to_lowercase();
        let du = s(&sp["duration"]);
        let duration = match du.as_str() { "I" => "instantaneous", "S" => "sustained", "P" => "permanent", "L" => "limited", _ => "special" };
        let range = match s(&sp["range"]).replace(' ', "").to_uppercase().as_str() { "LOS" => "line_of_sight", "LOS(A)" => "line_of_sight_area", "T" | "TOUCH" => "touch",
            "S(A)" | "SELF(A)" => "self_area", _ => "self" };
        let subtype = s(&sp["subtype"]).to_lowercase();
        let mut desc = vec![];
        if !subtype.is_empty() { desc.push(s(&sp["subtype"])); }
        if sp["drain"].truthy() { desc.push(format!("Drain {}", s(&sp["drain"]))); }
        if sp["src"].truthy() { desc.push(s(&sp["src"])); }
        items.push(item(&sp["name"].py(), "spell", d! {"category" => if ["combat", "detection", "health", "illusion", "manipulation"].contains(&cat.as_str()) { cat.clone() } else { "health".into() },
            "type" => if s(&sp["type"]).starts_with('M') { "mana" } else { "physical" }, "range" => range, "duration" => duration,
            "damage" => if s(&sp["damage"]).starts_with('S') { "stun" } else { "physical" }, "drain" => int(&s(&sp["drain"])),
            "combatSpellType" => if subtype.contains("indirect") { "spells_indirect" } else if subtype.contains("direct") { "spells_direct" } else { "spells_indirect" },
            "isSustained" => duration == "sustained", "multiSense" => subtype.contains("multi"), "alchemic" => false, "isOpposed" => true, "withEssence" => false, "wildDie" => false,
            "description" => html(&desc.join("\n"))}));
    }
    for p in r["powers"].l() {
        let lv = n(&p["level"]);
        let act = s(&p["activation"]).to_lowercase();
        items.push(item(&p["name"].py(), "adeptpower", d! {"hasLevel" => lv > 0, "level" => if lv > 0 { lv } else { V::Int(1) }, "choice" => s(&p["detail"]),
            "cost" => p["pp"].clone(), "activation" => if act.contains("major") { "major_action" } else if act.contains("minor") { "minor_action" } else { "passive" },
            "description" => html(&s(&p["src"]))}));
    }
    for f in r["forms"].l() {
        let du = s(&f["duration"]);
        items.push(item(&f["name"].py(), "complexform", d! {"duration" => match du.as_str() { "I" => "instantaneous", "P" => "permanent", "S" => "sustained", _ => "sustained" },
            "fading" => int(&s(&f["fade"])), "attrib" => "res", "description" => html(&s(&f["src"]))}));
    }
    // ---- contacts
    for x in ch["contacts"].l() {
        if !x["name"].truthy() { continue; }
        items.push(item(&x["name"].py(), "contact", d! {"rating" => n(&x["connection"]), "loyalty" => n(&x["loyalty"]), "type" => s(&x["role"]), "favors" => 0}));
    }
    // ---- martial arts: a style (the system ties its techniques to the style's genesisID) and its techniques
    for (mi, m) in r["martial_arts"].l().iter().enumerate() {
        let id = format!("sr6builder-style-{}", mi + 1);
        let style = s(&m["style"]);
        if style.is_empty() { continue; }
        items.push(item(&style, "martialartstyle", d! {"genesisID" => id.as_str()}));
        let mut techs: Vec<String> = vec![];
        if m["signature"].truthy() { techs.push(s(&m["signature"])); }
        for t in Regex::new("[,;]").unwrap().split(&s(&m["names"])) { if !t.trim().is_empty() { techs.push(t.trim().to_string()); } }
        for t in techs { items.push(item(&t, "martialarttech", d! {"style" => id.as_str(), "choice" => ""})); }
    }
    // ---- the actor
    let karma = if fin { c["karma"]["available"].clone() } else { r["karma"]["remaining"].clone() };
    let nuyen = if fin { c["nuyen"]["balance"].clone() } else { r["nuyen"]["remaining"].clone() };
    let mut notes = vec![];
    if ch["concept"].truthy() { notes.push(format!("Concept: {}", ch["concept"].py())); }
    if ch["notes"].truthy() { notes.push(ch["notes"].py()); }
    if ch["collective"].truthy() { notes.push(format!("SURGE collective: {}", ch["collective"].py())); }
    if ch["magic"]["mentor"].truthy() { notes.push(format!("Mentor spirit: {}", ch["magic"]["mentor"].py())); }
    notes.extend(notes_extra);
    notes.push(format!("Exported by {} {} (Foundry export, untested).", crate::gui::APP_NAME, crate::gui::APP_VERSION));
    let trad = s(&ch["magic"]["tradition"]);
    let mut system = d! {"name" => s(&ch["real_name"]), "gender" => s(&ch["gender"]), "metatype" => s(&ch["metatype"]),
        "mortype" => MORTYPES.iter().find(|(a, _)| *a == mtype).map(|x| x.1).unwrap_or("mundane"),
        "nuyen" => V::Int(nuyen.num().max(0.0) as i64), "karma" => V::Int(karma.num().max(0.0) as i64),
        "karma_total" => if fin { c["karma"]["tke"].clone() } else { V::Int(0) },
        "attributes" => attributes, "edge" => d! {"max" => edge.clone(), "value" => edge},
        "tradition" => d! {"genesisID" => "", "name" => trad.as_str(), "attribute" => if trad.contains("(Logic)") { "log" } else { "cha" }},
        "skills" => skills, "description" => "", "notes" => html(&notes.join("\n"))};
    // extra condition-monitor boxes beyond the system's own formula (8 + Body / Willpower halved, rounded up)
    let body = &system["attributes"]["bod"]["base"] + &system["attributes"]["bod"]["mod"];
    let wil = &system["attributes"]["wil"]["base"] + &system["attributes"]["wil"]["mod"];
    let (pb, sb) = (n(&r["derived"]["Physical boxes"]), n(&r["derived"]["Stun boxes"]));
    if pb > 0 { system.set("physical", d! {"mod" => pb.int() - (8 + (body.int() + 1) / 2)}); }
    if sb > 0 { system.set("stun", d! {"mod" => sb.int() - (8 + (wil.int() + 1) / 2)}); }
    let name = if ch["name"].truthy() { ch["name"].py() } else { "Runner".into() };
    d! {"name" => name, "type" => "Player", "system" => system, "items" => items, "prototypeToken" => d! {"actorLink" => true},
        "flags" => d! {"sr6-character-builder" => d! {"untested" => true, "version" => crate::gui::APP_VERSION}}}
}

fn sin_items(sins: &[(String, i64)], licenses: &[(String, String)], notes: &mut Vec<String>) -> Vec<V> {
    let mut out = vec![];
    let names: Vec<String> = sins.iter().map(|x| x.0.clone()).collect();
    for (nm, rt) in sins {
        let (nm, rt) = (nm.clone(), *rt);
        let lic: Vec<&str> = licenses.iter().filter(|(s, _)| *s == nm).map(|(_, t)| t.as_str()).collect();
        out.push(d! {"name" => nm.as_str(), "type" => "sin", "system" => d! {"genesisID" => "", "quality" => FAKE_SIN[(rt.clamp(1, 6) - 1) as usize],
            "description" => html(&format!("Fake SIN (Rating {rt})\n{}", lic.join("\n")))}});
    }
    for (sin, t) in licenses { if !names.contains(sin) { notes.push(format!("{t}, on SIN \"{sin}\" (not found)")); } }
    out
}

pub fn export_text(ch: &V, r: &V) -> String { export(ch, r).to_json(Some(1)) }
