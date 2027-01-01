//! The right-hand panel in career mode (user's request, Dec 2026; like Chummer5a's side panel): always beside the page once
//! creation is finished, with what's needed at the table: the damage tracks (editable), wound modifier,
//! Initiative and actions, Defense Rating and soak, the attributes as they are now, and the other derived stats.
use super::widgets::*;
use super::*;
use super::ui::*;
use crate::rules::n;

/// the range categories (Core p.261: Close 0-3 m, Near 4-50 m, Medium 51-250 m, Far 251-500 m, Extreme 500+ m)
const RANGES: [&str; 5] = ["Close (0-3 m)", "Near (4-50 m)", "Medium (51-250 m)", "Far (251-500 m)", "Extreme (500+ m)"];
/// weapons whose Attack Rating carries a footnote mark: the maximum range the mark stands for (hand-checked: Core p.250-251, Firing
/// Squad p.15-16 and p.70, Deadly Arts p.47)
const AR_MARKS: [(&str, &str, i64); 8] = [("Knife", "*", 20), ("Combat/survival knife", "*", 20), ("Defiance Super Shock", "*", 20),
    ("Tomahawk", "*", 20), ("Urban Tribe Tomahawk Mk II", "*", 20), ("Spear (polearm)", "*", 4), ("Pike (polearm)", "†", 7),
    ("Bayonet (retractable)", "*", 25)];
/// a weapon's Attack Rating worked out for the side panel (user's request, Dec 2026): Strength formulas filled in (Bates-Brown Combat
/// Boots, Firing Squad p.14: Strength x 2), the ranges it can't reach left off, a footnote mark explained (its maximum range);
/// (what's shown: the ratings from Close on, hover: each range)
pub fn ar_shown(app: &App, r: &V, w: &V) -> (String, String) {
    let raw = w["ar"].py().replace("None", "");
    let name = r["gear"][w["row"].int() as usize]["name"].py();
    if raw.is_empty() { return (String::new(), String::new()); }
    let st = super::matrix::attr(&app.ch, r, "Strength");
    let mark = AR_MARKS.iter().find(|m| m.0 == name);
    let mut how = vec![format!("Attack Rating of {name}:")];
    let mut short = vec![];
    let parts: Vec<String> = raw.split('/').map(|x| x.trim().to_string()).collect();
    if parts.len() != 5 { return (raw.clone(), format!("Attack Rating {raw}")); }
    for (k, p) in parts.iter().enumerate() {
        let mut v = p.replace(' ', "");
        let mut note = String::new();
        // (STRx2) / (STR x 2): your Strength x 2
        if let Some(m) = regex::Regex::new(r"^\(STRx(\d+)\)$").unwrap().captures(&v) {
            let f: i64 = m[1].parse().unwrap_or(1);
            note = format!(" (Strength {st} x {f})"); v = (st * f).to_string();
        }
        if let Some((_, mk, max)) = mark { if v.ends_with(mk) { v = v.trim_end_matches(mk).to_string(); note = format!(" (maximum range {max} m)"); } }
        if v == "—" || v == "-" || v.is_empty() { how.push(format!("{}: can't reach", RANGES[k])); short.push("—".to_string()); continue; }
        // adept powers (Enhanced Accuracy, Penetrating Strike, Missile Mastery, Power Throw at most double, Nail Driver)
        if let Ok(b) = v.parse::<i64>() {
            let add = w["ar_add"][k].int() + w["pt_ar"].int().min(b);
            if add > 0 { note = format!("{note} ({b} + {add} adept powers)"); v = (b + add).to_string(); }
        }
        how.push(format!("{}: {v}{note}", RANGES[k]));
        short.push(if note.contains("(maximum") { format!("{v}*") } else { v });
    }
    while short.last().map(|x| x == "—").unwrap_or(false) { short.pop(); }
    if mark.is_some() { how.push(format!("* only to {} m", mark.unwrap().2)); }
    how.push("Accessories that change it (smartgun, laser sight, …) are included; other modifiers aren't.".into());
    (short.join(" / "), how.join("\n"))
}
pub fn show(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let c = &r["career"];
    let d = &r["derived"];
    let how = |k: &str| r["derived_how"][k].py();
    // Karma, nuyen and Essence aren't repeated here: the bar at the top shows them (user's request, Dec 2026)
    // order (user's request, Dec 2026): Combat, Other, Condition, Attributes
    // ---- combat
    ui.group(|ui| {
        ui.strong("Combat");
        ui.grid(false, |ui| {
            let dice = rules::init_dice(&r);
            let act = rules::combat_actions_how_x(dice, "Initiative", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch));
            for (label, key) in [("Initiative", "Initiative"), ("Defense Rating", "Defense Rating (Body + armor)"), ("Soak vs Physical", "Damage Resistance vs Physical (soak)"),
                                 ("Soak vs Stun", "Damage Resistance vs Stun (soak)"), ("Unarmed Attack Rating", "Attack Rating, unarmed")] {
                ui.label(label).tip(&how(key)); ui.strong(num(&d[key])).tip(&how(key)); ui.end_row();
                // the Defense test dice (user's request, Dec 2026), after Defense Rating
                if key.starts_with("Defense Rating") { let (v, h) = super::actions::defense_test(app); ui.label("Defense test").tip(&h); ui.strong(v.to_string()).tip(&h); ui.end_row(); }
                if key == "Initiative" { ui.label("Actions").tip(&act); ui.strong(rules::combat_actions_x(dice, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch))).tip(&act); ui.end_row(); }
            }
        });
    });
    // ---- the weapons: dice pool and Attack Rating each (user's request, Dec 2026: a section of its own; the Gear page's Combat panel
    // checkbox leaves one out); unarmed first (its AR is also in the Combat box)
    let weapons = rules::weapon_pools(&app.ch, &r);
    // the wound modifier (user's request, Jan 2027): taken off the pools shown, "(−N)" beside them, amber
    let (pen, why) = super::condition::current_wounds(&app.ch, &r);
    let wounded = |p: i64, how: &str| -> (String, String) {
        if pen > 0 { (format!("{} (−{pen})", (p - pen).max(0)), format!("{how}\n−{pen} wound modifier ({why}) = {}", (p - pen).max(0))) } else { (p.to_string(), how.to_string()) }
    };
    {
        ui.group(|ui| {
            ui.strong("Weapons");
            ui.grid(false, |ui| {
                ui.label(""); ui.label("Pool").tip("Dice pool (hover a weapon for how it was worked out)"); ui.label("AR").tip("Attack Rating at close / near / medium / far / extreme range"); ui.end_row();
                let (p, h) = rules::unarmed_pool(&app.ch, &r);
                let ar_h = how("Attack Rating, unarmed");
                // situational adept powers beside the weapon: "13 w/ Hip Shooter" (user's request, Jan 2027; not added to the pool)
                let sit_label = |name: String, sits: &[(String, i64, String)], p: i64| -> String {
                    if sits.is_empty() { return name; }
                    format!("{name} — {}", sits.iter().map(|(pw, dv, _)| format!("{} w/ {pw}", (p - pen).max(0) + dv)).collect::<Vec<_>>().join(", "))
                };
                let sit_how = |h: &str, sits: &[(String, i64, String)]| -> String {
                    if sits.is_empty() { h.to_string() } else { format!("{h}\n{}\n(situational: not in the pool)", sits.iter().map(|x| x.2.clone()).collect::<Vec<_>>().join("\n")) }
                };
                let us = rules::weapon_situational(&app.ch, &crate::d! {"cat" => "Melee", "area" => "Unarmed", "ar" => ""}, "Close Combat", false, p.int());
                let (uv, uh) = wounded(p.int(), &sit_how(&h, &us));
                ui.label(sit_label("Unarmed".into(), &us, p.int())).tip(&uh);
                if pen > 0 { ui.colored(uv, WARN_FG, true); ui.tip_last(&uh); } else { ui.strong(uv).tip(&uh); }
                ui.label(num(&d["Attack Rating, unarmed"])).tip(&ar_h); ui.end_row();
                for w in &weapons {
                    let row = w["row"].int() as usize;
                    let mounted = !w["drone_pool"].is_none() || w["name"].s().contains(" (on ");
                    let sits = rules::weapon_situational(&app.ch, &r["gear"][row], w["skill"].s(), mounted, w["pool"].int());
                    let (pv, how) = wounded(w["pool"].int(), &sit_how(&w["how"].py(), &sits));
                    // a weapon on a drone: your pool / the drone's autopilot pool (the drone isn't hurt by your wounds)
                    let v = if w["drone_pool"].is_none() { pv } else { format!("{pv} / drone {}", num(&w["drone_pool"])) };
                    let (ar, ar_how) = ar_shown(app, &r, w);
                    ui.label(sit_label(w["name"].py(), &sits, w["pool"].int())).tip(&how);
                    if pen > 0 { ui.colored(v, WARN_FG, true); ui.tip_last(&how); } else { ui.strong(v).tip(&how); }
                    ui.label(ar).tip(&ar_how); ui.end_row();
                }
                // ammunition: rounds left, counted down one at a time (user's request, Dec 2026)
                for i in 0..app.ch["gear"].len() {
                    let x = app.ch["gear"][i].clone();
                    if let Some((left, max)) = rules::rounds_left(&x) {
                        let nm = x["name"].py().trim_start_matches("Ammo:").trim().to_string();
                        ui.label(&nm).tip(&format!("{} rounds left of {max}", left));
                        super::pages::rounds_box(ui, app, i, left, max);
                        ui.label("");
                        ui.end_row();
                    }
                }
            });
        });
    }
    // ---- the actions ticked on the Actions page (user's request, Dec 2026; not shown when none is ticked)
    let chosen = super::actions::common_usable(app);
    if !chosen.is_empty() {
        ui.group(|ui| {
            ui.strong("Common Actions");
            ui.grid(false, |ui| {
                for a in super::actions::ACTIONS.iter().filter(|a| chosen.iter().any(|x| x == a.0)) {
                    let t = super::actions::tip(a);
                    ui.label(a.0).tip(&t); ui.label(if a.1 { "Major" } else { "Minor" }).tip(&t);
                    // the dice it gives, or the choice of them (user's request, Dec 2026)
                    match super::actions::dice(app, a.0) { Some((v, how)) => { ui.strong(v).tip(&how); } None => { ui.label(""); } }
                    ui.end_row();
                }
            });
        });
    }
    // ---- the other derived stats
    ui.group(|ui| {
        ui.strong("Other");
        ui.grid(false, |ui| {
            for (label, key) in [("Composure", "Composure (WIL+CHA)"), ("Judge Intentions", "Judge Intentions (WIL+INT)"), ("Memory", "Memory (LOG+INT)"),
                                 ("Lift / Carry", "Lift/Carry (BOD+WIL)")] {
                ui.label(label).tip(&how(key)); ui.label(num(&d[key])).tip(&how(key)); ui.end_row();
            }
            // the mentor spirit (user's request, Dec 2026): its drawback test's dice, and what it gives in the hover
            if r["mentor_status"].s() == "OK" {
                let nm = app.ch["magic"]["mentor"].py();
                let m = rules::mentor_data(&nm).unwrap_or(V::None);
                let gifts: Vec<String> = rules::mentor_gifts(&app.ch).into_iter().map(|g| g.text).collect();
                let tip = format!("Mentor spirit {nm}.{}\nDrawback: {}", if gifts.is_empty() { String::new() } else { format!("\n{}.", gifts.join("; ")) }, m["disadvantage"].py());
                ui.label("Mentor drawback test").tip(&tip);
                match rules::mentor_drawback_test(&nm) {
                    Some((a, b, th)) => { let v = super::matrix::attr(&app.ch, &r, &a) + super::matrix::attr(&app.ch, &r, &b);
                                          ui.label(format!("{v}{}", if th.is_empty() { String::new() } else { format!(" ({th})") })).tip(&format!("{a} + {b}\n\n{tip}")); }
                    None => { ui.label("—").tip(&tip); }
                }
                ui.end_row();
            }
        });
    });
    // ---- adept powers that help in a situation (user's request, Jan 2027): shown, not added to any pool
    let sits = rules::situational_powers(&app.ch, &r);
    if !sits.is_empty() {
        ui.group(|ui| {
            ui.strong("Adept powers (situational)");
            ui.grid(false, |ui| {
                for s_ in &sits {
                    let t = format!("{}{}", s_.text, if s_.edge { "\nGives Edge (at most 2 gained in a combat round, Core p.45)." } else { "" });
                    ui.label(&s_.power).tip(&t); ui.label(&s_.short).tip(&t); ui.end_row();
                }
            });
        });
    }
    // ---- the damage tracks: boxes, and the damage taken (the same values as the Condition page)
    ui.group(|ui| {
        ui.strong("Condition");
        let mut tracks = vec![("Physical", "physical", "Physical boxes"), ("Stun", "stun", "Stun boxes"), ("Overflow", "overflow", "Overflow boxes")];
        if !r["social_boxes"].is_none() { tracks.push(("Social", "social", "")); }
        ui.grid(false, |ui| {
            for (label, key, dkey) in tracks {
                let max = if dkey.is_empty() { r["social_boxes"].int() } else { d[dkey].int() };
                let dmg = n(&app.ch["condition"][key]).int().min(max);
                let tip = if dkey.is_empty() { format!("{max} boxes (optional rule: social condition monitor)") } else { how(dkey) };
                ui.label(label).tip(&tip);
                let mut v = V::Int(dmg);
                if int(ui, &mut v, 0, max, false) { super::condition::set_c(&mut app.ch, key, v.int()); }
                ui.end_row();
                ui.label("");
                ui.colored(super::condition::boxes(dmg, max), if dmg >= max && max > 0 { BAD_FG } else { FG }, false);
                ui.tip_last(&tip);
                ui.end_row();
            }
        });
        let (p, s) = (n(&app.ch["condition"]["physical"]).int(), n(&app.ch["condition"]["stun"]).int());
        let (pen, why) = super::condition::wound_modifier(&app.ch, p.min(d["Physical boxes"].int()), s.min(d["Stun boxes"].int()));
        ui.horizontal(|ui| {
            ui.label("Wound modifier");
            ui.colored(if pen > 0 { format!("-{pen}") } else { "0".into() }, if pen > 0 { WARN_FG } else { OK_FG }, true);
            ui.tip_last(&why);
        });
    });
    // ---- the attributes now (career raises and augmentation)
    ui.group(|ui| {
        ui.strong("Attributes");
        ui.grid(false, |ui| {
            let dt = rules::data();
            for (k, a) in dt.all_attrs.iter().enumerate() {
                if a == "Magic/Resonance" && app.ch["magic_type"].s() == "Mundane" && !n(&r["attrs"][a.as_str()]["rating"]).truthy() { continue; }
                let cur = &c["attrs"][a.as_str()];
                let v = if cur.is_dict() && !cur["augmented"].is_none() { cur["augmented"].clone() } else { r["attrs"][a.as_str()]["augmented"].clone() };
                let base = if cur.is_dict() && !cur["current"].is_none() { cur["current"].clone() } else { r["attrs"][a.as_str()]["rating"].clone() };
                ui.label(a).tip(&super::pages::attr_tip(a));
                ui.strong(if v != base { format!("{} ({})", num(&v), num(&base)) } else { num(&v) })
                    .tip(if v != base { "Augmented (natural rating in brackets)" } else { "Rating" });
                if k % 2 == 1 { ui.end_row(); }
            }
        });
    });
}
