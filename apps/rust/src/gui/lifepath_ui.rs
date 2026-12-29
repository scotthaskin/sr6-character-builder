//! The Life Path page (Sixth World Companion p.31-48; user's request, Dec 2026): shown while the creation method is Life Path. The
//! three opening modules, then the eight adult modules with their choices; the engine (lifepath.rs) works the ratings out. Qualities
//! are bought on the Qualities page (a slot records which one it gave), knowledge skills on the Skills page, contacts (with their
//! types) on the Contacts page.
use super::*;
use super::ui::*;
use super::widgets::*;
use crate::lifepath as lp;
use crate::rules::{self, n};
use std::rc::Rc;
use crate::d;

fn ensure(app: &mut App) {
    if !app.ch["lifepath"].is_dict() {
        app.ch.set("lifepath", crate::d! {"nationality" => "", "born_q" => crate::l![], "grow_skills" => crate::l![], "grow_area" => "", "grow_q" => crate::l![],
            "coming_skill" => "", "coming_attr" => "", "coming_attr2" => "", "coming_contact" => "", "coming_q" => crate::l![], "modules" => crate::l![]});
    }
}

/// a dropdown writing a string field (blank first)
fn pick(ui: &mut Ui, v: &mut V, opts: &[String], width: f32) -> bool {
    let mut items = vec![String::new()];
    items.extend(opts.iter().cloned());
    let cur = if v.is_none() { String::new() } else { v.py() };
    if let Some(x) = ui.dropdown(&cur, Rc::new(items), width, false) { *v = V::Str(x); true } else { false }
}

/// a button to the Qualities page, where qualities are bought (user's request, Dec 2026)
fn qualities_button(app: &mut App, ui: &mut Ui) {
    if ui.button("Qualities page…").tip("Open the Qualities page to add or remove qualities").clicked() { app.page = super::QUALITIES_PAGE; }
}
/// a button to the Contacts page, where contacts are made (user's request, Dec 2026)
fn contacts_button(app: &mut App, ui: &mut Ui) {
    if ui.button("Contacts page…").tip("Open the Contacts page to add contacts and spend the contact points").clicked() { app.page = super::CONTACTS_PAGE; }
}

/// how many qualities an opening module takes (Sixth World Companion p.32), said plainly so that "none" is clear
fn quality_rule(key: &str) -> &'static str {
    match key {
        "born_q" => "Take 1 or 2 (not none). Two = one positive and one negative.",
        "grow_q" => "Optional: none, 1 or 2. Two = one positive and one negative.",
        _ => "Take 1 or 2 (not none), positive or negative.",
    }
}

/// every quality named in a Life Path slot: (slot key, its index, the name); the adult modules' as ("module", i)
fn chosen_qualities(app: &App) -> Vec<(String, usize, String)> {
    let lp = &app.ch["lifepath"];
    let mut v = vec![];
    for key in ["born_q", "grow_q", "coming_q"] {
        for (k, q) in lp[key].l().iter().enumerate() { if q.truthy() { v.push((key.to_string(), k, q.py())); } }
    }
    for (i, m) in lp["modules"].l().iter().enumerate() { if m["quality"].truthy() { v.push(("module".to_string(), i, m["quality"].py())); } }
    v
}
/// the qualities one slot may offer: those not chosen in any other slot (user's request, Dec 2026), its own choice kept
fn offer(qs: &[String], chosen: &[(String, usize, String)], key: &str, k: usize) -> Vec<String> {
    qs.iter().filter(|q| !chosen.iter().any(|(ck, ci, cq)| cq == *q && !(ck == key && *ci == k))).cloned().collect()
}

/// one or two qualities of an opening module (from the character's qualities)
fn quality_slots(app: &mut App, ui: &mut Ui, key: &str) {
    let mut qs: Vec<String> = app.ch["positive"].l().iter().chain(app.ch["negative"].l().iter()).map(|q| q["name"].py()).filter(|x| !x.is_empty()).collect();
    qs.sort(); qs.dedup();
    let cur: Vec<V> = app.ch["lifepath"][key].l().to_vec();
    let mut new = cur.clone();
    while new.len() < 2 { new.push(V::from("")); }
    ui.horizontal(|ui| {
        ui.label("Qualities");
        let chosen = chosen_qualities(app);
        for k in 0..2 { pick(ui, &mut new[k], &offer(&qs, &chosen, key, k), 220.0); }
        qualities_button(app, ui);
    });
    // the qualities are bought on the Qualities page; here they're only named (user's request, Dec 2026)
    ui.hint(&format!("{} {}", quality_rule(key), if qs.is_empty() { "Add the qualities on the Qualities page first, then choose them here." }
            else { "Choose from the qualities on the Qualities page (add them there first)." }));
    let new: Vec<V> = new.into_iter().filter(|x| x.truthy()).collect();
    if new != cur { app.ch["lifepath"].set(key, V::List(new)); }
}

fn skill_names() -> Vec<String> { rules::data().skills.l().iter().map(|s| s["name"].py()).collect() }

pub fn page(app: &mut App, ui: &mut Ui) {
    ensure(app);
    let r = app.r.clone();
    let lr = r["lifepath"].clone();
    let career = app.career();
    ui.heading("Life Path");
    ui.colored("Experimental (Interface > Experimental features): still being worked on; check the result against the book.", 0x9a6700, false);
    ui.hint("Sixth World Companion p.31-48: build the character from their life. The three opening modules set the metatype, \
             the first skills and the best attribute; then choose eight adult modules (one may be taken twice). The modules give the \
             starting attributes and skills, the nuyen, the knowledge skills and the contact points; afterwards spend the 50 Karma \
             on the other pages as usual. Qualities: add them on the Qualities page, then name here the module they came from.");
    // how many qualities (p.31-32), so that taking none is clear (user's request, Dec 2026)
    {
        let (np, nn) = (r["positive"].l().iter().filter(|q| !q["in_play"].truthy()).count(), r["negative"].l().iter().filter(|q| !q["in_play"].truthy()).count());
        ui.horizontal(|ui| {
            ui.label(format!("Qualities: {np} positive, {nn} negative ({} of at most 6; net bonus Karma at most 20)", np + nn));
            qualities_button(app, ui);
        });
        ui.hint("Born This Way: 1 or 2. Growing Up: none, 1 or 2. Coming of Age: 1 or 2. Events: each says whether it must or may give one. \
                 Two in Born This Way or Growing Up are one positive and one negative. Every quality counts toward the six, racial ones aside.");
    }
    if career { ui.hint("Creation is finished: the life path is a record now."); }
    ui.enabled(!career, |ui| {
        let st = lr["status"].py();
        if st != "OK" && !st.is_empty() { ui.status(&st); }
        let probs: Vec<String> = lr["problems"].l().iter().map(|p| p.py()).collect();
        if probs.len() > 1 { ui.muted(format!("{} more: {}", probs.len() - 1, probs[1..].join(" · "))); }
        let supply = r["lp_contact_supply"].int();
        ui.horizontal(|ui| {
            ui.label(format!("From the modules: {} · knowledge picks {} · contact points {} ({} unspent) · contact Karma {}",
                             money(&lr["nuyen"]), num(&lr["know"]), supply, r["lp_contact_unspent"].int(), num(&r["contact_karma"])));
            contacts_button(app, ui);
        });

        // ---------- Born This Way
        ui.group_t("Born This Way (p.32)", |ui| {
            let meta = app.ch["metatype"].py();
            let mt = app.ch["magic_type"].py();
            ui.label(format!("Metatype: {} · {} (choose them on the Identity page)", if meta.is_empty() { "—" } else { &meta },
                             if mt.is_empty() { "Mundane / Awakened / Emerged not chosen" } else { &mt }));
            ui.hint("Attributes start at 1, or 2 where the metatype's maximum is above 6; full magicians, mystic adepts and adepts get Magic 1, \
                     aspected magicians Magic 2, technomancers Resonance 1; a mundane gets +1 Edge. The native language goes on the Skills page.");
            // nationality: suggestions with each nation's language, or any text (user's request, Dec 2026)
            let nats = lp::nationalities();
            let opts: Vec<String> = [vec![String::new()], nats.iter().map(|(n, l)| format!("{n} ({l})")).collect()].concat();
            ui.horizontal(|ui| {
                ui.label("Nationality");
                let mut v = app.ch["lifepath"]["nationality"].clone();
                if combo_edit(ui, "lp_nat", &mut v, &opts, 300.0) {
                    let t = v.py();
                    // a suggestion picked: keep the nation's name, its language is shown beside it
                    let nm = nats.iter().find(|(n, l)| t == format!("{n} ({l})")).map(|(n, _)| n.clone()).unwrap_or(t);
                    app.ch["lifepath"].set("nationality", nm.as_str());
                }
                let nat = app.ch["lifepath"]["nationality"].py();
                if let Some((_, lang)) = nats.iter().find(|(n, _)| n.eq_ignore_ascii_case(&nat)) {
                    let has = app.ch["knowledge"].l().iter().any(|k| k["type"].s() == "Native Language");
                    if has { ui.muted(format!("Language: {lang}")); }
                    else if ui.button(&format!("Add {lang} as the native language")).tip("Adds it to the knowledge skills on the Skills page (free: the native language)").clicked() {
                        app.ch["knowledge"].push(d! {"name" => lang.as_str(), "type" => "Native Language", "notes" => ""});
                    }
                }
            });
            quality_slots(app, ui, "born_q");
        });

        // ---------- Growing Up
        ui.group_t("Growing Up (p.32)", |ui| {
            ui.hint("Four of these skills at rank 2, and the [Area] Knowledge of where you grew up (a free knowledge skill).");
            let gs = lp::growing_skills();
            let mut cur: Vec<V> = app.ch["lifepath"]["grow_skills"].l().to_vec();
            while cur.len() < 4 { cur.push(V::from("")); }
            let before = cur.clone();
            // a skill chosen in one dropdown isn't offered in the others (they're four different skills)
            ui.horizontal(|ui| {
                ui.label("Skills");
                for k in 0..4 {
                    let opts: Vec<String> = gs.iter().filter(|s| !(0..4).any(|j| j != k && cur[j].py() == **s)).cloned().collect();
                    pick(ui, &mut cur[k], &opts, 150.0);
                }
            });
            if cur != before { app.ch["lifepath"].set("grow_skills", V::List(cur)); }
            // the area: suggestions or any text (user's request, Dec 2026); its Area Knowledge is a free knowledge skill on the Skills page
            // each suggestion shows the nation it lies in, "Seattle (UCAS)"; the area's name is kept (user's request, Dec 2026)
            let hs = lp::home_areas();
            let label = |(a, n): &(String, String)| if n.is_empty() { a.clone() } else { format!("{a} ({n})") };
            let areas: Vec<String> = [vec![String::new()], hs.iter().map(label).collect()].concat();
            ui.horizontal(|ui| {
                ui.label("Grew up in");
                let mut v = app.ch["lifepath"]["grow_area"].clone();
                if combo_edit(ui, "lp_area", &mut v, &areas, 300.0) {
                    let t = v.py();
                    let nm = hs.iter().find(|h| label(h) == t).map(|h| h.0.clone()).unwrap_or(t);
                    app.ch["lifepath"].set("grow_area", nm.as_str());
                }
                let cur = app.ch["lifepath"]["grow_area"].py();
                if let Some((_, nat)) = hs.iter().find(|(a, n)| !n.is_empty() && a.eq_ignore_ascii_case(cur.trim())) { ui.muted(format!("in {nat}")); }
                let area = app.ch["lifepath"]["grow_area"].py();
                if !area.trim().is_empty() {
                    let kn = format!("{} Knowledge", area.trim());
                    let has = app.ch["knowledge"].l().iter().any(|k| k["name"].py().eq_ignore_ascii_case(&kn));
                    if has { ui.muted(format!("{kn} is on the Skills page")); }
                    else if ui.button(&format!("Add {kn}")).tip("Adds it to the knowledge skills on the Skills page (one of the free knowledge picks)").clicked() {
                        app.ch["knowledge"].push(d! {"name" => kn.as_str(), "type" => "Knowledge", "notes" => ""});
                    }
                }
            });
            quality_slots(app, ui, "grow_q");
        });

        // ---------- Coming of Age
        ui.group_t("Coming of Age (p.32)", |ui| {
            ui.hint("Your strongest skill at rank 4 (6 if it's one of the Growing Up skills); your best attribute +5 (if its maximum is lower, \
                     it goes to the maximum and another attribute gets +1); 25,000¥; one contact of any type with 4 points between \
                     Connection and Loyalty.");
            let skills = skill_names();
            let attrs: Vec<String> = lp::ATTRS8.iter().map(|x| x.to_string()).collect();
            let contacts: Vec<String> = app.ch["contacts"].l().iter().map(|c| c["name"].py()).filter(|x| !x.is_empty()).collect();
            ui.grid(false, |ui| {
                ui.label("Strongest skill"); pick(ui, &mut app.ch["lifepath"]["coming_skill"], &skills, 200.0); ui.end_row();
                ui.label("Best attribute (+5)"); pick(ui, &mut app.ch["lifepath"]["coming_attr"], &attrs, 200.0); ui.end_row();
                let ca = app.ch["lifepath"]["coming_attr"].py();
                let meta = rules::data().metatype.get(app.ch["metatype"].s()).clone();
                let base = if !meta.is_none() && n(&meta[ca.as_str()]).int() > 6 { 2 } else { 1 };
                let mx = if meta.is_none() || ca.is_empty() { 6 } else { n(&meta[ca.as_str()]).int() };
                if !ca.is_empty() && base + lp::COMING_BONUS > mx {
                    ui.label(format!("{ca}'s maximum is {mx}: +1 to")); pick(ui, &mut app.ch["lifepath"]["coming_attr2"], &attrs, 200.0); ui.end_row();
                }
                ui.label("Their contact (4 points)");
                ui.horizontal(|ui| {
                    pick(ui, &mut app.ch["lifepath"]["coming_contact"], &contacts, 200.0);
                    ui.tip_last("The contact you've known the longest: add them on the Contacts page first");
                    contacts_button(app, ui);
                    // the contact is made on the Contacts page; here it's only named (user's request, Dec 2026)
                    ui.hint(if contacts.is_empty() { "Create the contact on the Contacts page first, then choose them here." }
                            else { "Choose one of your contacts (create them on the Contacts page)." });
                });
                ui.end_row();
            });
            quality_slots(app, ui, "coming_q");
        });

        // ---------- adult modules
        let want = lp::adult_count();
        let nmods = app.ch["lifepath"]["modules"].len();
        ui.group_t(&format!("Adult life modules ({nmods} of {want}, p.33-48)"), |ui| {
            let mtype = app.ch["magic_type"].py();
            let mut names: Vec<String> = lp::lp_data()["modules"].l().iter().filter(|m| lp::req_ok(m["req"].s(), &mtype)).map(|m| m["name"].py()).collect();
            names.sort_by(|a, b| sort_key(&V::from(a.as_str())).partial_cmp(&sort_key(&V::from(b.as_str()))).unwrap_or(std::cmp::Ordering::Equal));
            let mut qs: Vec<String> = app.ch["positive"].l().iter().chain(app.ch["negative"].l().iter()).map(|q| q["name"].py()).filter(|x| !x.is_empty()).collect();
            qs.sort(); qs.dedup();
            let mut act: Option<(usize, i32)> = None;          // (slot, -1 up / 1 down / 0 remove)
            for i in 0..nmods {
                let slot = lr["slots"][i].clone();
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong(format!("{}.", i + 1));
                    let mut v = app.ch["lifepath"]["modules"][i]["name"].clone();
                    if pick(ui, &mut v, &names, 320.0) {
                        app.ch["lifepath"]["modules"][i] = crate::d! {"name" => v, "picks" => crate::l![], "quality" => ""};
                    }
                    if ui.button_e(i > 0, "↑").tip("Earlier in life").clicked() { act = Some((i, -1)); }
                    if ui.button_e(i + 1 < nmods, "↓").tip("Later in life").clicked() { act = Some((i, 1)); }
                    if ui.button(X).tip("Remove").clicked() { act = Some((i, 0)); }
                    let st = slot["status"].py();
                    if st != "OK" { ui.status(&st); }
                });
                let nm = app.ch["lifepath"]["modules"][i]["name"].py();
                let Some(md) = lp::module(&nm) else { continue; };
                // what it gives
                let mut gives = vec![if md["kind"].s() == "event" { "Event".to_string() } else { "Choice".into() }];
                if md["req"].truthy() { gives.push(lp::req_label(md["req"].s()).into()); }
                if n(&md["nuyen"]) > 0 { gives.push(money(&md["nuyen"])); }
                if n(&md["cp"]) > 0 {
                    gives.push(format!("{} contact points ({})", md["cp"].py(), if md["kind"].s() == "event" { "upgrades of contacts you have, any type".to_string() }
                        else { md["ctypes"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(", ") }));
                }
                if n(&md["know"]) > 0 {
                    let sug: Vec<String> = md["ksugg"].l().iter().map(|x| x.py()).collect();
                    gives.push(format!("{} knowledge pick{}{}{}", md["know"].py(), if md["know"].int() > 1 { "s" } else { "" },
                        if md["langonly"].truthy() { " (a language level)".to_string() } else if md["academic"].truthy() { " (academic)".into() } else { String::new() },
                        if sug.is_empty() { String::new() } else { format!(": {}{}", sug.join(", "), if md["lang"].truthy() { ", or a language level" } else { "" }) }));
                }
                gives.push(format!("Companion p.{}", md["page"].py()));
                ui.muted(gives.join(" · "));
                if md["after"].truthy() {
                    let before: Vec<String> = app.ch["lifepath"]["modules"].l()[..i].iter().map(|m| m["name"].py()).collect();
                    let after: Vec<String> = md["after"].l().iter().map(|x| x.py()).collect();
                    if !after.iter().any(|a| before.contains(a)) { ui.hint(&format!("The book suggests taking {} before this one.", after.join(" or "))); }
                }
                if md["martial"].truthy() { ui.hint("You may also buy a martial art style with Karma (Martial Arts page)."); }
                // the choices
                let choose = md["choose"].l().to_vec();
                let mut picks: Vec<V> = app.ch["lifepath"]["modules"][i]["picks"].l().to_vec();
                while picks.len() < choose.len() { picks.push(V::list()); }
                let before = picks.clone();
                ui.grid(false, |ui| {
                    for (k, c) in choose.iter().enumerate() {
                        let cnt = c[0].int().max(1) as usize;
                        ui.label(lp::choice_label(c));
                        let mut vals: Vec<String> = vec![];
                        for o in c[2].l() { for v in lp::option_values(&app.ch, o.s()) { if !vals.contains(&v) { vals.push(v); } } }
                        let labels: Vec<String> = vals.iter().map(|v| if v == "NUYEN" { "25,000¥".to_string() } else { v.clone() }).collect();
                        let mut cur: Vec<V> = picks[k].l().to_vec();
                        while cur.len() < cnt { cur.push(V::from("")); }
                        ui.horizontal(|ui| {
                            for j in 0..cnt {
                                let shown = if cur[j].s() == "NUYEN" { V::from("25,000¥") } else { cur[j].clone() };
                                let mut v = shown.clone();
                                if pick(ui, &mut v, &labels, 190.0) { cur[j] = if v.s() == "25,000¥" { V::from("NUYEN") } else { v }; }
                                // a pick taking an attribute / skill past its maximum (user's request, Dec 2026)
                                if let Some(o) = slot["over"].l().iter().find(|o| o[0].int() == k as i64 && o[1].int() == j as i64) { ui.status(o[2].s()); }
                            }
                        });
                        picks[k] = V::List(cur);
                        ui.end_row();
                    }
                    if md["flavor"].truthy() {
                        ui.label("Your cause (no game effect)");
                        let opts: Vec<String> = md["flavor"].l().iter().map(|x| x.py()).collect();
                        pick(ui, &mut app.ch["lifepath"]["modules"][i]["flavor"], &opts, 190.0);
                        ui.end_row();
                    }
                    let qual = md["qual"].py();
                    if !qual.is_empty() && qual != "None" {
                        if qual == "obsession" {
                            ui.label("Quality");
                            ui.hint("You may start the Obsession quality path (Consumed, Companion p.140): not modeled yet, note it yourself.");
                        } else {
                            let (must, want) = qual.split_once(':').unwrap_or(("may", "either"));
                            ui.label(format!("{} {} quality", if must == "must" { "Takes a" } else { "May take a" },
                                             match want { "neg" => "negative", "pos" => "positive", _ => "positive or negative" }));
                            ui.horizontal(|ui| {
                                let opts = offer(&qs, &chosen_qualities(app), "module", i);
                                pick(ui, &mut app.ch["lifepath"]["modules"][i]["quality"], &opts, 220.0);
                                ui.tip_last(if must == "must" { "Required: add the quality on the Qualities page, then name it here" }
                                            else { "Optional: leave it blank for none, or add the quality on the Qualities page and name it here" });
                                qualities_button(app, ui);
                                if must != "must" { ui.hint("optional: blank = none"); }
                            });
                        }
                        ui.end_row();
                    }
                });
                if picks != before { app.ch["lifepath"]["modules"][i].set("picks", V::List(picks)); }
            }
            if let Some((i, d)) = act {
                let mods = app.ch["lifepath"]["modules"].lm();
                if d == 0 { mods.remove(i); } else { let j = (i as i32 + d) as usize; mods.swap(i, j); }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button_e(nmods < want, "Add module…").tip("Choose adult life modules (one may be taken twice)").clicked() {
                    let mut rows: Vec<V> = lp::lp_data()["modules"].l().iter().filter(|m| lp::req_ok(m["req"].s(), &mtype)).map(|m| {
                        let mut x = m.clone();
                        x.set("kind_l", if m["kind"].s() == "event" { "Event" } else { "Choice" });
                        x.set("gives", module_gives(m));
                        x.set("req_l", lp::req_label(m["req"].s()));
                        x.set("_gives", module_gives_map(m));
                        x
                    }).collect();
                    // "Modules that give:" an attribute or skill (user's request, Dec 2026)
                    let mut by = vec!["Any".to_string()];
                    by.extend(rules::data().all_attrs.iter().cloned());
                    by.extend(skill_names());
                    rows.sort_by(|a, b| sort_key(&a["name"]).partial_cmp(&sort_key(&b["name"])).unwrap_or(std::cmp::Ordering::Equal));
                    app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add life modules".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None,
                        custom: vec![], by: Some(("_gives".into(), by, 0)), filter: Some(("kind_l".into(), strs(&["All", "Choice", "Event"]), 0)), detail: module_detail,
                        columns: [("Module", "name"), ("Kind", "kind_l"), ("Only for", "req_l"), ("Gives", "gives"), ("Page", "page")]
                            .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::LifeModules });
                }
                ui.label(format!("{nmods} of {want} chosen"));
            });
        });

        // ---------- what the modules give
        ui.group_t("Starting ratings from the life path", |ui| {
            let a = &lr["attrs"];
            let mut parts: Vec<String> = lp::ATTRS8.iter().map(|x| format!("{} {}", &x[..3].to_uppercase(), a[*x].py())).collect();
            parts.push(format!("EDG {}", a["Edge"].py()));
            if a["Magic/Resonance"].int() > 0 { parts.push(format!("{} {}", if app.ch["magic_type"].s() == "Technomancer" { "RES" } else { "MAG" }, a["Magic/Resonance"].py())); }
            ui.label(parts.join(" · "));
            let mut sk: Vec<(String, i64)> = lr["skills"].d().map(|d| d.iter().map(|(k, v)| (k.clone(), v.int())).collect()).unwrap_or_default();
            sk.sort();
            ui.label(if sk.is_empty() { "Skills: none yet".to_string() } else { format!("Skills: {}", sk.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(" · ")) });
            ui.hint("Raise any of them with creation Karma on the Attributes and Skills pages. Limits (p.31): one attribute and one skill at its maximum, \
                     Magic / Resonance at most 6, at most six qualities and 20 net bonus Karma from them.");
        });
    });
}

fn module_gives(m: &V) -> String {
    let mut g: Vec<String> = m["choose"].l().iter().map(|c| lp::choice_label(c)).collect();
    if n(&m["nuyen"]) > 0 { g.push(money(&m["nuyen"])); }
    if n(&m["cp"]) > 0 { g.push(format!("{} contact pts", m["cp"].py())); }
    if n(&m["know"]) > 0 { g.push(format!("{} knowledge", m["know"].py())); }
    g.join("; ")
}
/// what a module may give, name -> the most of it (an attribute or skill in one of its choices; "any skill" / "any attribute" and
/// the physical / mental groups count for each one they cover)
fn module_gives_map(m: &V) -> V {
    let mut d = V::dict();
    let phys = ["Body", "Agility", "Reaction", "Strength"];
    let ment = ["Willpower", "Logic", "Intuition", "Charisma"];
    for c in m["choose"].l() {
        let amt = c[1].int();
        let mut names: Vec<String> = vec![];
        for o in c[2].l() {
            match o.s() {
                "*skill" => names.extend(skill_names()),
                "*attribute" => names.extend(phys.iter().chain(ment.iter()).map(|x| x.to_string())),
                "*physical" => names.extend(phys.iter().map(|x| x.to_string())),
                "*mental" => names.extend(ment.iter().map(|x| x.to_string())),
                "NUYEN" | "*drain" => {}
                x => names.push(if x == "Magic" || x == "Resonance" { "Magic/Resonance".to_string() } else { x.to_string() }),
            }
        }
        for nm in names { let cur = if d[nm.as_str()].is_num() { d[nm.as_str()].int() } else { 0 }; if amt > cur { d.set(nm.as_str(), amt); } }
    }
    d
}
fn module_detail(m: &V) -> String {
    let mut h = format!("<h3>{}</h3><p>{} · Sixth World Companion p.{}</p>", m["name"].py(), m["kind_l"].py(), m["page"].py());
    for c in m["choose"].l() { h += &format!("<p>{}</p>", lp::choice_label(c)); }
    if n(&m["nuyen"]) > 0 { h += &format!("<p>Resources {}</p>", money(&m["nuyen"])); }
    if n(&m["cp"]) > 0 {
        h += &format!("<p>{} contact points: {}</p>", m["cp"].py(), if m["kind"].s() == "event" { "upgrades of contacts you have, any type".to_string() }
            else { m["ctypes"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(", ") });
    }
    if n(&m["know"]) > 0 {
        let sug: Vec<String> = m["ksugg"].l().iter().map(|x| x.py()).collect();
        h += &format!("<p>{} knowledge pick(s){}</p>", m["know"].py(), if sug.is_empty() { String::new() } else { format!(": {}", sug.join(", ")) });
    }
    if m["after"].truthy() { h += &format!("<p>Best after: {}</p>", m["after"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(" or ")); }
    h
}
