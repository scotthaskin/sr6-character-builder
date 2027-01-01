//! The pages (counterpart of the Page classes in apps/python-qt/sr6/gui.py), drawn from app.ch / app.r after every change (see ui.rs).
use super::widgets::*;
use super::*;
use crate::rules::{self, n};
use super::ui::{self, *};
use std::rc::Rc;

pub fn show(app: &mut App, ui: &mut Ui) {
    match app.page {
        0 => identity(app, ui), 1 => attributes(app, ui), 2 => skills(app, ui), 3 => qualities(app, ui), 4 => contacts(app, ui),
        5 => magic(app, ui), 6 => gear(app, ui), 7 => extras(app, ui), 8 => summary(app, ui), 9 => career(app, ui), 10 => super::matrix::page(app, ui), 11 => super::condition::page(app, ui), 12 => sheet_page(app, ui), 13 => martial_arts(app, ui), 14 => lifestyle_page(app, ui), 15 => transhumanism(app, ui), 16 => super::actions::page(app, ui), 17 => super::lifepath_ui::page(app, ui), _ => super::generate::page(app, ui),
    }
    if let Some(k) = app.st.undo_req.take() { app.undo_purchase(&k); }          // after drawing: it changes the character
}

/// career mode: "Undo last purchase" (nuyen) / "Undo last Karma spend", back to the last pay day
fn undo_spend(app: &mut App, ui: &mut Ui, kind: &str) {
    if !app.career() { return; }
    let last = app.last_purchase(kind);
    let (label, what) = if kind == "nuyen" { ("Undo last purchase", "nuyen") } else { ("Undo last Karma spend", "Karma") };
    let tip = match &last {
        Some(e) => format!("Undo: {} ({} back)", e["what"].py(), if kind == "nuyen" { money(&e["amount"]) } else { format!("{} Karma", num(&e["amount"])) }),
        None => format!("Nothing spent with {what} since the last pay day (income / Karma earned on the Career page)"),
    };
    if ui.button_e(last.is_some(), label).tip(&tip).clicked() { app.st.undo_req = Some(kind.to_string()); }
    let any = app.last_purchase("nuyen").is_some() || app.last_purchase("karma").is_some();
    if ui.button_e(any, "Lock purchases…").tip("Make everything bought or spent so far final (it can't be undone any more); adds a 0¥ and a 0 Karma row to the logs").clicked() {
        app.dialogs.push(Dlg::Ask { title: "Lock purchases?".into(),
            text: "Lock every purchase and Karma spend so far? They can't be undone with the Undo buttons afterwards.\n\nA 0¥ row (nuyen log) and a 0 Karma row (Karma log) mark the point.".into(),
            buttons: vec![("Lock".into(), Act::LockPurchases), ("Cancel".into(), Act::Nothing)] });
    }
}

/// how many names the character name's Undo can go back (Random keeps the names it replaces)
pub const NAME_HISTORY: usize = 10;

pub(crate) fn chk(r: &V, i: usize) -> &str { r["checks"][i][1].s() }
pub fn issues(page: usize, r: &V) -> bool {
    let any = |ix: &[usize]| ix.iter().any(|&i| chk(r, i) != "OK");
    match page {
        0 => any(&[0]), 1 => any(&[1, 2, 3, 4]), 2 => any(&[5, 6, 7, 8, 9]), 3 => any(&[10, 11, 12]), 4 => any(&[13]), 5 => any(&[18]),
        6 => any(&[17]) || r["nuyen_status"].s() != "OK", 17 => r["lifepath"]["status"].is_str() && r["lifepath"]["status"].s() != "OK" && !r["career"]["finished"].truthy(), 14 => any(&[22]), 15 => r["th_status"].s() != "OK", 7 => any(&[19, 20, 21]), 8 => !r["legal"].truthy(),
        9 => r["career"]["finished"].truthy() && (r["career"]["karma_status"].s() != "OK" || r["career"]["nuyen_status"].s() != "OK"
             || r["career"]["karma_rows"].l().iter().any(|x| !(x["status"].s() == "OK" || x["status"].s().is_empty()))),
        _ => false,
    }
}

/// the identity rows (name, player, concept, metatype, magic type, creation method), in a grid; drawn on the Identity &
/// Priorities page and the Generate Character page; the name's Random / Undo on both, the player only on Identity, the
/// other rows' Random buttons only on the Generate page (user's request, Dec 2026)
/// Random and Undo beside a name box (the character's, a contact's; user's request, Dec 2026): Random puts in a random runner name
/// (names.rs) and keeps the one it replaced, the last NAME_HISTORY of them, for Undo, which goes back one each click
pub fn name_buttons(ui: &mut Ui, v: &mut V, hist: &mut Vec<String>, tip: &str) {
    if ui.button("Random").tip(tip).clicked() {
        let cur = v.py();
        let mut avoid = hist.clone(); avoid.push(cur.clone());
        hist.push(cur);
        if hist.len() > NAME_HISTORY { hist.remove(0); }
        *v = V::from(super::names::random_name(&avoid));
    }
    let n = hist.len();
    let tip = match hist.last() {
        Some(p) => format!("Back to {} ({n} name{} to go back to)", if p.is_empty() { "no name".to_string() } else { format!("\"{p}\"") }, if n == 1 { "" } else { "s" }),
        None => "No earlier name to go back to".into(),
    };
    if ui.button_e(n > 0, "Undo").tip(&tip).clicked() {
        if let Some(p) = hist.pop() { *v = V::from(p); }
    }
}

pub fn identity_rows(app: &mut App, ui: &mut Ui, generate: bool) {
    let dt = rules::data();
    let manual = app.ch["manual"].truthy();
    ui.label("Character name");
    ui.horizontal(|ui| {
        text(ui, &mut app.ch["name"], "Street name", 320.0);
        // a random runner name (names.rs); the names replaced are kept, the last 10, for Undo; hidden once creation is
        // finished (user's request, Dec 2026)
        if app.career() { return; }
        name_buttons(ui, &mut app.ch["name"], &mut app.st.name_hist, "A random runner name");
    });
    ui.end_row();
    if !generate { ui.label("Player"); text(ui, &mut app.ch["player"], "", 320.0); ui.end_row(); }
    // Random beside concept, metatype, magic type and method (user's request, Dec 2026; no undo for these; Generate page only)
    use super::generate::random_below as rb;
    ui.label("Concept / role");
    ui.horizontal(|ui| {
        text(ui, &mut app.ch["concept"], "e.g. Street samurai, Decker, Face", 320.0);
        if generate && ui.button("Random").tip("A random archetype (the Generate Character page's list)").clicked() {
            let others: Vec<&str> = super::generate::ARCHETYPES.iter().map(|a| a.0).filter(|a| *a != app.ch["concept"].s()).collect();
            app.ch["concept"] = V::from(others[rb(others.len())]);
        }
    });
    ui.end_row();
    let metas = app.az(&[vec![String::new()], dt.metatype.keys()].concat());
    // each option's hover text gives its Karma cost (user's request, Dec 2026; "name\u{1f}tip", see the front end's selectNode)
    let colls: Vec<String> = app.az(&[vec![String::new()], dt.collective.keys()].concat()).into_iter()
        .map(|c| if c.is_empty() { c } else { let x = &dt.collective[c.as_str()]; format!("{c}\u{1f}{} Karma · usually {}", x["karma"].py(), x["usual"].py()) }).collect();
    // metatype, SURGE collective and Magic / Resonance type: locked (greyed out) once creation is finished (user's request, Dec 2026)
    let locked = app.career();
    ui.label("Metatype");
    ui.enabled(!locked, |ui| ui.horizontal(|ui| {
        combo(ui, "meta", &mut app.ch["metatype"], &metas, 300.0);
        if generate && ui.button("Random").tip("A random metatype; with Priority or Sum-to-Ten and a metatype priority chosen, one available at that priority").clicked() {
            let lt = app.ch["priorities"]["metatype"].py();
            let by_prio = !manual && !matches!(app.ch["method"].s(), "Point Buy" | "Life Path") && "ABCDE".contains(lt.as_str()) && !lt.is_empty();
            let cur = app.ch["metatype"].py();
            let c: Vec<String> = dt.metatype.keys().into_iter().filter(|m| *m != cur && (!by_prio || !dt.metatype[m.as_str()][lt.as_str()].is_none())).collect();
            if !c.is_empty() { app.ch["metatype"] = V::from(c[rb(c.len())].as_str()); }
        }
        // SURGE collective (Sixth World Companion p.117): optional, chosen with the metatype, so on the same row
        ui.label("SURGE collective").tip("Optional (Sixth World Companion p.117): a changeling's set of metagenic qualities found together in one \
            region. It costs its Karma and its qualities are racial (free, outside the six-quality limit). Each is usually seen in certain metatypes, but \
            isn't limited to them.");
        combo(ui, "collective", &mut app.ch["collective"], &colls, 220.0);
        ui.text_last("optional");          // the blank entry, in grey (user's request, Dec 2026)
        let cx = &dt.collective[app.ch["collective"].s()];
        if cx.is_dict() { ui.tip_last(&format!("{}: {} Karma (Sixth World Companion p.117)", cx["name"].py(), cx["karma"].py())); }
    }));
    ui.end_row();
    let mts = app.az(&[vec![String::new()], rules::magic_types()].concat());
    ui.label("Magic / Resonance type");
    let was = app.ch["magic_type"].py();
    let mut changed = false;
    ui.enabled(!locked, |ui| ui.horizontal(|ui| {
        changed = combo(ui, "mtype", &mut app.ch["magic_type"], &mts, 300.0);
        if generate && ui.button("Random").tip("A random Magic / Resonance type (Mundane asks first if there's magic to remove, as when chosen)").clicked() {
            let c: Vec<String> = rules::magic_types().into_iter().filter(|t| *t != was).collect();
            app.ch["magic_type"] = V::from(c[rb(c.len())].as_str()); changed = true;
        }
    }));
    if changed {
        if app.ch["magic_type"].s() == "Mundane" {
            app.ch.set("magic_type", was.replace("None", "").as_str());          // put back until confirmed (if there's magic to remove)
            ask_mundane(app, false);
        }
        // another type: what it can't have (spells for an Adept, adept powers for a magician, …) is removed after asking
        // (user's request, Dec 2026); removing it gives back what it cost
        else {
            let new = app.ch["magic_type"].py();
            app.ch.set("magic_type", was.as_str());
            ask_type(app, &new);
        }
    }
    ui.end_row();
    if locked { return; }          // the creation method: hidden once creation is finished (user's request, Dec 2026)
    ui.label("Creation method");
    ui.enabled(!manual, |ui| ui.horizontal(|ui| {
        let methods = app.methods();          // Life Path only with experimental features (user's request, Dec 2026)
        combo(ui, "method", &mut app.ch["method"], &methods, 300.0);
        if generate && ui.button("Random").tip("A random creation method").clicked() {
            let c: Vec<&String> = methods.iter().filter(|m| m.as_str() != app.ch["method"].s()).collect();
            app.ch["method"] = V::from(c[rb(c.len())].as_str());
        }
    }));
    ui.end_row();
}

// ============================================================================================== Identity & Priorities
pub(crate) fn identity(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    let manual = app.ch["manual"].truthy();
    ui.heading("Identity");
    ui.side(|ui| {
        ui.col(|ui| ui.grid(false, |ui| {
            identity_rows(app, ui, false);
        }));
        let m = &dt.metatype[app.ch["metatype"].s()];
        let c = &dt.collective[app.ch["collective"].s()];
        // the metatype / SURGE description (racial qualities, maximums, adjustment points, Karma): help for choosing, hidden once
        // creation is finished (user's request, Dec 2026)
        if (m.is_dict() || c.is_dict()) && !career {
            ui.col_s(true, |ui| {
                if m.is_dict() {
                    ui.para(format!("{} ({}) — racial: {}", m["name"].py(), m["src"].py(), m["racial"].py()));
                    // the metatype's attribute maximums (Core p.65), Magic / Resonance's from the metatype (6, or more for a few metavariants)
                    let maxes: Vec<String> = [("Body", "BOD"), ("Agility", "AGI"), ("Reaction", "REA"), ("Strength", "STR"), ("Willpower", "WIL"),
                                              ("Logic", "LOG"), ("Intuition", "INT"), ("Charisma", "CHA"), ("Edge", "EDG")]
                        .iter().map(|(a, ab)| format!("{ab} {}", m[*a].py())).collect();
                    ui.strong(format!("Maximums: {} · MAG/RES {}", maxes.join(" · "), m.get_or("magic_max", V::Int(6)).py()))
                        .tip("The metatype's natural attribute maximums; qualities such as Exceptional Attribute and Genetic Optimization raise them");
                    let avail: Vec<String> = ["A", "B", "C", "D", "E"].iter().filter(|l| !m[**l].is_none()).map(|l| format!("{l}: {}", m[*l].py())).collect();
                    ui.label(format!("Adjustment points by priority: {}", avail.join(", ")));
                    if m["karma"].truthy() { ui.label(format!("Metavariant Karma cost: {}", m["karma"].py())); }
                }
                if c.is_dict() {          // the SURGE collective, under the metatype (user's request, Dec 2026)
                    let qs: Vec<String> = c["qualities"].l().iter().map(|q| {
                        let mut t = q["name"].py();
                        if q["detail"].truthy() { t += &format!(" ({})", q["detail"].py()); }
                        if q["level"].truthy() { t += &format!(" {}", q["level"].py()); }
                        t }).collect();
                    ui.para(format!("SURGE collective {} ({}; Companion p.{}): {}", c["name"].py(), c["region"].py(), c["page"].py(), qs.join(", ")));
                    ui.label(format!("Karma cost: {} · usually: {}", c["karma"].py(), c["usual"].py()));
                    if c["name"].s() == dt.data["random_collective"].s() { metagenic_section(app, ui); }
                }
            });
        }
    });
    ui.grid(false, |ui| {          // optional personal details (free text)
        for (k, (key, label)) in rules::PERSONAL_FIELDS.iter().enumerate() {
            ui.label(*label);
            text(ui, &mut app.ch[*key], match *key { "size" => "e.g. 189 cm", "weight" => "e.g. 127 kg", _ => "optional" }, 200.0);
            if k % 3 == 2 { ui.end_row(); }
        }
    });
    // prime runner and manual entry: creation choices, hidden once creation is finished (user's request, Dec 2026; the values stay in the file and still count)
    if !career {
    ui.horizontal(|ui| {          // prime runner (Core p.63)
        check(ui, &mut app.ch["prime"], "Prime runner (Core p.63): starting Karma");
        let prime = app.ch["prime"].truthy();
        if app.ch["prime_karma"].blank() && prime { app.ch["prime_karma"] = V::Int(100); }
        ui.enabled(prime, |ui| { let mut v = if app.ch["prime_karma"].blank() { V::Int(100) } else { app.ch["prime_karma"].clone() };
            if int(ui, &mut v, 0, 9999, false) { app.ch["prime_karma"] = v; } });
        ui.hint("instead of 50 (the default 100 doubles it, as the book says; change it if your table uses another amount)");
    });
    ui.separator();
    let mut man = app.ch["manual"].clone();
    if check(ui, &mut man, "Manual entry: ignore the creation rules and type ratings directly") {
        app.ch["manual"] = man.clone();
        if man.truthy() {          // start the typed ratings from the current ones so nothing jumps
            for a in &dt.all_attrs { if app.ch["attributes"][a.as_str()]["set"].blank() { app.ch["attributes"][a.as_str()]["set"] = r["attrs"][a.as_str()]["rating"].clone(); } }
            for s in app.ch["skills"].keys() { if app.ch["skills"][s.as_str()]["set"].blank() { app.ch["skills"][s.as_str()]["set"] = r["skills"][s.as_str()]["rank"].clone(); } }
            if !["manual_karma", "manual_tke", "manual_nuyen"].iter().any(|k| n(&app.ch[*k]).truthy()) {
                app.ch["manual_karma"] = r["karma"]["remaining"].clone();
                app.ch["manual_nuyen"] = r["nuyen"]["remaining"].clone();
            }
        }
    }
    // Karma / Total Karma / nuyen now: the starting point of career mode, fixed when creation is finished
    if manual {
        ui.horizontal(|ui| {
            ui.label("Karma now"); int(ui, &mut app.ch["manual_karma"], -9999, 99999, false);
            ui.label("Total Karma earned"); int(ui, &mut app.ch["manual_tke"], 0, 99999, false);
            ui.label("Nuyen now"); if let Some(v) = ui.spin_w(ival(&app.ch["manual_nuyen"]), -99_999_999, 999_999_999, false, 140.0) { app.ch["manual_nuyen"] = V::Int(v); }
        });
    }
    ui.hint("For a character already in play: type attribute ratings and skill ranks on their pages (points and creation Karma are ignored), and enter the \
              Karma, Total Karma and nuyen the character has now. Priorities, points, budgets and creation limits aren't checked. Then set Creation finished on \
              the Career page and log play from there.");
    }
    // the priorities: hidden once creation is finished (user's request, Dec 2026; they no longer change anything)
    if career { return; }
    // Life Path (Companion p.31-48; app only): no priorities; the life modules are chosen on their own page
    if crate::lifepath::is_lp(&app.ch) && !manual {
        ui.separator();
        ui.heading("Life Path");
        ui.hint("Life Path (Sixth World Companion p.31-48) takes over most of creation: no priorities, attribute, skill or adjustment points. \
                 Choose the metatype and Mundane / Awakened / Emerged above, then the life modules on the Life Path page. The spreadsheet \
                 doesn't do Life Path: this method is the app's only.");
        ui.horizontal(|ui| {
            if ui.button("Open the Life Path page").clicked() { app.page = super::LIFEPATH_PAGE; }
            ui.status(r["lifepath"]["status"].s());
        });
        return;
    }
    ui.separator();
    ui.heading("Priorities");
    let pb = app.ch["method"].s() == "Point Buy";
    // in career mode the priorities are a record of how the character was made: no help text, statuses or totals (user's request, Dec 2026)
    if career { ui.hint("How the character was made. Creation is finished, so these no longer change anything."); }
    else {
        ui.hint(if manual { "Manual entry: priorities and the creation method aren't used." } else {
            match app.ch["method"].s() { "Sum-to-Ten" => "Letters may repeat; their costs must total 10.", "Point Buy" => "Spend exactly 100 CP. Priority letters are not used.", _ => "Assign each letter A–E once." } });
    }
    ui.enabled(!manual && !career, |ui| {
        ui.grid(true, |ui| {
            for h in ["Category", if pb { "Point Buy: bought" } else { "Priority" }, "Gives", if career { "" } else { "Status" }, if pb { "CP / max" } else { "" }] { ui.strong(h); }
            ui.end_row();
            for (k, label) in rules::PRIO_CATS {
                ui.strong(label).tip(&prio_tip(k, &app.ch));          // what each letter gives (user's request, Dec 2026)
                if pb {
                    if let Some((_, mx)) = rules::PB_MAX.iter().find(|(x, _)| *x == k) { int(ui, &mut app.ch["pointbuy"][k], 0, 40, false); let _ = mx; } else { ui.label("auto"); }
                } else {
                    let was = app.ch["priorities"][k].py();
                    if combo(ui, ("prio", k), &mut app.ch["priorities"][k], &strs(&["", "A", "B", "C", "D", "E"]), 60.0) && k == "magic" {
                        if app.ch["priorities"][k].s() == "E" {          // E: no magic (Core p.62), so Mundane
                            app.ch["priorities"].set(k, was.replace("None", "").as_str());
                            ask_mundane(app, true);
                        }
                        // moved off E: no longer Mundane, so the type is blanked to be chosen (a type chosen deliberately stays)
                        else if was == "E" && app.ch["magic_type"].s() == "Mundane" { app.ch.set("magic_type", ""); }
                    }
                }
                let g = &r["gives"][k];
                ui.strong(if g.is_none() { rules::DASH.to_string() } else if k == "resources" { money(g) } else { num(g) });
                if manual { ui.muted("Manual creation"); } else if career { ui.label(""); } else { ui.status(r["prio_status"][k].s()); }
                if pb { ui.label(format!("{} / {}", num(&r["pb_cp"].get_or(k, V::Int(0))), rules::PB_MAX.iter().find(|(x, _)| *x == k).map(|x| x.1.to_string()).unwrap_or("auto".into()))); }
                ui.end_row();
            }
        });
    });
    if !career { ui.horizontal(|ui| {
        ui.strong("Method total:");
        if manual { ui.muted("Manual creation"); } else {
            ui.label(format!("{}{}", r["method_total"].py(), if pb && r["magic_cp"].truthy() { format!("  (incl. {} CP on the Magic page)", num(&r["magic_cp"])) } else { String::new() }));
            ui.status(r["method_status"].s());
        }
    });
    ui.hint("Priority (Core p.62): assign A–E, each letter once.  Sum-to-Ten (Companion p.27): letters cost E 0, D 1, C 2, B 3, A 4 and must total 10; letters may \
              repeat.  Point Buy (Companion p.28-29): 100 CP, all spent. Awakened/Emerged costs 10 CP; free 1 adjustment point, 4 attribute points, 12 skill points, \
              10,000¥. Extra adjustment points 4 CP (max 12), attribute points 2 CP (max 20), skill points 2 CP (max 20), 20,000¥ per CP (max 22). Power points and \
              spells are bought on the Magic page.");
    }
}


// ============================================================================================== Attributes
pub(crate) fn attributes(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    let manual = app.ch["manual"].truthy();
    ui.heading("Attributes");
    undo_spend(app, ui, "karma");
    if app.career() {
        ui.hint("In play (Core p.69): raise a Rating in its box; each new rank costs 5 × that rank in Karma and goes on the Karma log. An attribute can't go above \
                  its creation maximum in play (Magic / Resonance can). Aug bonus comes from ware and adept powers; Augmented is capped at Rating + 4.");
    } else {
        ui.hint("Metatype adjustment points go on special attributes only: Edge, Magic/Resonance and attributes whose metatype max is above 6 (p.63). Only one Physical/Mental \
                  attribute may be at its max. Karma ranks cost 5 × each new rank. Max mod comes from Exceptional / Impaired (Attribute) qualities and Genetic Optimization. Aug bonus comes from ware and adept powers; Augmented is capped at Rating + 4.");
    }
    let normal = !career && !manual;
    // Life Path (Companion p.31): no attribute or adjustment points; the modules give the base, Karma raises it
    let lpm = crate::lifepath::is_lp(&app.ch);
    if lpm && !career { ui.hint("Life Path: the modules give each attribute's starting rating (Base, from the Life Path page); raise them with Karma ranks."); }
    // a Mundane has no Magic / Resonance (greyed out), unless an Astral talent lets them put points into Magic (Deus ex Arcana p.116)
    let no_magic = app.ch["magic_type"].s() == "Mundane" && !rules::mundane_allows(&app.ch).0;
    ui.grid(true, |ui| {
        // column order: user's request, Dec 2026; in play the creation points columns aren't shown (user's request, Dec 2026)
        for h in ["Attribute", "Augmented Rating", "Rating", "Effective Max", "Attribute pts", "Metatype Adj pts", "Karma ranks", "Max Mod",
                  "Aug bonus", "Metatype Max", "Base", "Karma cost", "Other bonus", "Status"] {
            if career && (h == "Attribute pts" || h == "Metatype Adj pts" || h == "Karma ranks" || h == "Karma cost") { continue; }
            if lpm && (h == "Attribute pts" || h == "Metatype Adj pts") { continue; }
            ui.strong(h);
        }
        ui.end_row();
        for a in &dt.all_attrs {
            let aa = &r["attrs"][a.as_str()];
            let pm = dt.attrs.contains(a);
            let open = !(no_magic && a == "Magic/Resonance");
            let normal = normal && open;
            ui.strong(a).tip(&attr_tip(a));
            ui.strong(num(&aa["augmented"]));
            if career {          // the current rating; raising it logs it on the Karma log (the spending dialog asks)
                let (cur, top, tip) = rules::career_raise(&app.ch, &r, "Attribute", a);
                let mut raised = None;
                ui.enabled(open, |ui| { raised = int_value(ui, cur.int(), cur.int(), top.int(), &tip); });
                if let Some(v) = raised { app.log_raise("Attribute", a, V::Int(v), "Raised on the Attributes page", ""); }
            } else if manual { ui.enabled(open, |ui| { int(ui, &mut app.ch["attributes"][a.as_str()]["set"], 0, 30, false); }); }
            else { ui.strong(num(&aa["rating"])); }
            ui.label(num(&aa["eff_max"]));
            if !career {
                if !lpm {
                    if pm { ui.enabled(normal, |ui| { int(ui, &mut app.ch["attributes"][a.as_str()]["pts"], 0, 20, false); }); } else { ui.label(""); }
                    ui.enabled(normal, |ui| { int(ui, &mut app.ch["attributes"][a.as_str()]["adj"], 0, 20, false); });
                }
                ui.enabled(normal, |ui| { int(ui, &mut app.ch["attributes"][a.as_str()]["karma"], 0, 20, false); });
            }
            // plain text on every row (user's request, Dec 2026): qualities set it for Physical / Mental attributes; nothing in the books changes
            // Edge's or Magic/Resonance's maximum, so theirs is only a value an older file or the spreadsheet may hold
            ui.label(if aa["maxmod"].truthy() { fmt_signed(aa["maxmod"].int()) } else { String::new() });
            ui.label(if pm { num(&aa["aug"]) } else { String::new() });
            ui.label(num(&aa["meta_max"]));
            ui.label(num(&aa["base"]));
            if !career { ui.label(num(&aa["karma_cost"])); }          // creation Karma: not shown in play (user's request, Dec 2026)
            if pm { int(ui, &mut app.ch["attributes"][a.as_str()]["other"], -10, 10, false); } else { ui.label(""); }
            let st = aa["status"].s();
            ui.status(st);
            // a row whose status is bad is red all along (user's request, Dec 2026)
            if !st.is_empty() && st != rules::DASH && !st.starts_with("OK") { ui.bad_row(); }
            ui.end_row();
        }
    });
    if career {
        // burning Edge (Core p.48): a last-ditch act to survive costs a point of Edge for good, even the last one; bought back with Karma
        let edge = r["career"]["attrs"]["Edge"]["current"].int();
        ui.horizontal(|ui| {
            if ui.button_e(edge >= 1, "Burn a point of Edge…").tip("Core p.48: in a last-ditch act to stay alive you lose a point of Edge for good \
                (even your last), and all the Edge points you hold. Adds a Burn Edge line to the Karma log (no Karma); buy it back later by raising Edge (5 × the new rating).").clicked() {
                app.dialogs.push(Dlg::Ask { title: "Burn Edge".into(),
                    text: format!("Burn a point of Edge? Your Edge goes from {edge} to {} for good (Core p.48); buying it back costs 5 × the new rating in Karma \
                                   ({} Karma for {edge} again). Edit > Undo can take it back until you save.", edge - 1, 5 * edge),
                    buttons: vec![("Burn Edge".into(), Act::BurnEdge), ("Cancel".into(), Act::Nothing)] });
            }
            if edge == 0 { ui.hint("Edge 0: raise it in its Rating box to buy it back (5 Karma for 1)."); }
        });
    }
    if !career { ui.grid(false, |ui| {
        if !lpm {
        ui.label("Adjustment points used / available:"); ui.label(format!("{} / {}", num(&r["adj_used"]), num(&r["adj_avail"]))); ui.status(chk(&r, 1)); ui.end_row();
        ui.label("Attribute points used / available:"); ui.label(format!("{} / {}", num(&r["attr_pts_used"]), num(&r["attr_pts_avail"]))); ui.status(chk(&r, 2)); ui.end_row();
        }
        ui.label("Karma spent on attributes:"); ui.label(num(&r["attr_karma"])); ui.end_row();
        ui.label("Attributes at max (only one allowed):"); ui.label(num(&r["attrs_at_max"])); ui.end_row();
    }); }
}

/// hover text for an attribute's name (user's request, Dec 2026): what it's for, in our words, and its page (Core p.37-38)
pub fn attr_tip(a: &str) -> String {
    let (what, page) = match a {
        "Body" => ("Toughness and health: resisting damage, toxins and drugs; your Physical boxes", 37),
        "Agility" => ("Coordination and hand-eye skill: the attribute of most combat, plus Stealth and many athletic tests", 37),
        "Reaction" => ("Quickness to respond: defense tests, Initiative (with Intuition), piloting vehicles and drones", 38),
        "Strength" => ("Muscle: lifting and carrying, some Athletics tests, unarmed combat", 38),
        "Willpower" => ("Staying power: resisting pain, illusions and some attacks; your Stun boxes; magicians and technomancers lean on it", 38),
        "Logic" => ("Reasoning and memory: technical skills (Biotech, Cracking, Electronics, Engineering); your free knowledge skills", 38),
        "Intuition" => ("Instinct and awareness: Perception, Outdoors, Initiative (with Reaction), sensing danger", 38),
        "Charisma" => ("Force of personality: Con and Influence; your contact points (Charisma x 6)", 38),
        "Edge" => ("Luck and nerve: Edge points boost tests (Edge rules p.44)", 38),
        "Magic/Resonance" => ("Magic: an Awakened character's power to channel mana. Resonance: a technomancer's power over the Matrix. Each lost point of Essence costs one", 38),
        "Essence" => ("Life force, 6 to start: augmentations use it up; each whole point lost lowers Magic / Resonance", 38),
        _ => return String::new(),
    };
    format!("{a}: {what}. (Core p.{page})")
}

/// hover text for an active skill's name (user's request, Dec 2026): what it covers, in our words, its attributes,
/// specializations, whether it can be used untrained, and its page (Core p.92-97)
/// what a specialization covers, in our own words (user's request, Dec 2026), with the skill's page (Core p.92-97): +2 dice on tests where
/// it applies (Core p.92), +3 as the expertise
pub fn spec_tip(skill: &str, spec: &str) -> String {
    let what = match (skill, spec) {
        ("Astral", "Astral Combat") => "fighting astral forms and projecting magicians on the astral plane",
        ("Astral", "Astral Signatures") => "reading and following the traces magic leaves behind",
        ("Astral", "Emotional States") => "reading a living being's mood and feelings from its aura",
        ("Astral", "Spirit Types") => "recognizing and understanding spirits by their astral form",
        ("Athletics", "Archery") => "shooting bows and crossbows",
        ("Athletics", "Climbing") => "climbing walls, ropes and cliffs",
        ("Athletics", "Flying") => "flying under your own power (wings, levitation)",
        ("Athletics", "Gymnastics") => "balance, tumbling, jumping and dodging falls",
        ("Athletics", "Sprinting") => "running fast over short distances",
        ("Athletics", "Swimming") => "swimming and staying afloat",
        ("Athletics", "Throwing") => "throwing knives, grenades and other objects at a target",
        ("Biotech", "Biotechnology") => "working with bioware and other living tech",
        ("Biotech", "Cybertechnology") => "installing, repairing and caring for cyberware",
        ("Biotech", "First Aid") => "treating wounds on the spot (medkits, trauma patches)",
        ("Biotech", "Medicine") => "longer-term treatment, surgery and diagnosis",
        ("Close Combat", "Blades") => "fighting with knives, swords and other edged weapons",
        ("Close Combat", "Clubs") => "fighting with clubs, batons, staffs and other blunt weapons",
        ("Close Combat", "Unarmed Combat") => "fighting with fists, feet and implant weapons",
        ("Con", "Acting") => "pretending to feel or believe something you don't",
        ("Con", "Disguise") => "changing your look so you aren't recognized",
        ("Con", "Impersonation") => "passing yourself off as a specific person or role",
        ("Con", "Performance") => "putting on a show to distract or win over a crowd",
        ("Conjuring", "Banishing") => "sending spirits away or weakening their hold",
        ("Conjuring", "Summoning") => "calling up spirits to serve you",
        ("Cracking", "Cybercombat") => "attacking devices, personas and IC in the Matrix",
        ("Cracking", "Electronic Warfare") => "jamming, intercepting and tracing signals",
        ("Cracking", "Hacking") => "breaking into devices and hosts without being noticed",
        ("Electronics", "Computer") => "using devices and the Matrix legitimately",
        ("Electronics", "Hardware") => "building and repairing electronic devices",
        ("Electronics", "Software") => "writing and modifying programs",
        ("Enchanting", "Alchemy") => "making preparations that hold a spell until triggered",
        ("Enchanting", "Artificing") => "making foci and other magical items",
        ("Enchanting", "Disenchanting") => "breaking or neutralizing magical items and preparations",
        ("Engineering", "Aeronautics Mechanic") => "repairing and modifying aircraft",
        ("Engineering", "Armorer") => "repairing and modifying weapons and armor",
        ("Engineering", "Automotive Mechanic") => "repairing and modifying ground vehicles",
        ("Engineering", "Demolitions") => "making, placing and disarming explosives",
        ("Engineering", "Gunnery") => "firing weapons mounted on vehicles and drones",
        ("Engineering", "Industrial Mechanic") => "working on industrial machinery and building systems",
        ("Engineering", "Lockpicking") => "opening mechanical locks without the key",
        ("Engineering", "Nautical Mechanic") => "repairing and modifying boats and ships",
        ("Exotic Weapons", "(name the specific weapon)") => "the skill covers one unusual weapon; a specialization refines it further",
        ("Firearms", "Tasers") => "shooting tasers",
        ("Firearms", "Holdouts") => "shooting hold-out pistols",
        ("Firearms", "Pistols (Light)") => "shooting light pistols",
        ("Firearms", "Pistols (Heavy)") => "shooting heavy pistols",
        ("Firearms", "Machine Pistols") => "shooting machine pistols",
        ("Firearms", "SMGs") => "shooting submachine guns",
        ("Firearms", "Rifles") => "shooting rifles, including sniper and sporting rifles",
        ("Firearms", "Shotguns") => "shooting shotguns",
        ("Firearms", "Assault Cannons") => "shooting assault cannons",
        ("Influence", "Etiquette") => "fitting in and saying the right thing in a social group",
        ("Influence", "Instruction") => "teaching skills to others",
        ("Influence", "Intimidation") => "getting your way through threats",
        ("Influence", "Leadership") => "inspiring and directing others",
        ("Influence", "Negotiation") => "bargaining for a better deal",
        ("Outdoors", "Navigation") => "finding your way with maps, stars or landmarks",
        ("Outdoors", "Survival") => "finding food, water and shelter in the wild",
        ("Outdoors", "Tracking") => "following the trail of a person or animal",
        ("Perception", "Visual") => "noticing things by sight",
        ("Perception", "Aural") => "noticing things by hearing",
        ("Perception", "Tactile") => "noticing things by touch",
        ("Perception", "Scent") => "noticing things by smell",
        ("Perception", "Taste") => "noticing things by taste",
        ("Piloting", "Ground Craft") => "driving cars, bikes, trucks and other ground vehicles",
        ("Piloting", "Aircraft") => "flying planes, helicopters and other aircraft",
        ("Piloting", "Watercraft") => "steering boats, ships and submarines",
        ("Sorcery", "Counterspelling") => "defending against spells and dispelling them",
        ("Sorcery", "Ritual Spellcasting") => "casting spells as long rituals, alone or in a group",
        ("Sorcery", "Spellcasting") => "casting spells",
        ("Stealth", "Camouflage") => "hiding yourself or things in the surroundings",
        ("Stealth", "Disguise") => "hiding who you are with costume and makeup",
        ("Stealth", "Palming") => "sleight of hand: lifting, hiding and passing small things",
        ("Stealth", "Sneaking") => "moving without being seen or heard",
        ("Tasking", "Compiling") => "creating sprites",
        ("Tasking", "Decompiling") => "breaking down sprites",
        ("Tasking", "Registering") => "binding sprites to you for longer service",
        _ => "",
    };
    let page = match skill { "Astral" => 92, "Athletics" => 92, "Biotech" => 94, "Close Combat" => 94, "Con" => 94, "Conjuring" => 94, "Cracking" => 94, "Electronics" => 94, "Enchanting" => 95, "Engineering" => 95, "Exotic Weapons" => 95, "Firearms" => 95, "Influence" => 96, "Outdoors" => 96, "Perception" => 96, "Piloting" => 97, "Sorcery" => 97, "Stealth" => 97, "Tasking" => 97, _ => 0 };
    let p = if page > 0 { format!(" (Core p.{page})") } else { String::new() };
    if what.is_empty() { format!("{spec}: +2 dice on {skill} tests where it applies{p}") }
    else { format!("{spec}: {what}. +2 dice on {skill} tests where it applies, +3 as an expertise{p}") }
}
/// the hover of a skill's specialization box: the chosen one's meaning, or every specialization's
pub fn spec_box_tip(skill: &str, specs: &[String], chosen: &str) -> String {
    if !chosen.is_empty() { return spec_tip(skill, chosen); }
    let mut t = vec![format!("A specialization adds +2 dice to {skill} tests it applies to (Core p.92). Choose one:")];
    for sp in specs.iter().filter(|x| !x.is_empty()) { t.push(spec_tip(skill, sp)); }
    t.join("\n")
}
pub fn skill_tip(s: &V) -> String {
    let n = s["name"].s();
    let (what, page) = match n {
        "Astral" => ("Working on the astral plane: assensing, astral combat, reading astral signatures (Awakened characters)", 92),
        "Athletics" => ("Running, climbing, swimming, jumping, throwing and archery", 92),
        "Biotech" => ("First aid, medicine and the care of cyberware and bioware", 94),
        "Close Combat" => ("Fighting hand to hand: blades, clubs and unarmed", 94),
        "Con" => ("Deceiving people: acting, disguise, impersonation, performance", 94),
        "Conjuring" => ("Summoning and banishing spirits (magicians)", 94),
        "Cracking" => ("Hacking, cybercombat and electronic warfare in the Matrix", 94),
        "Electronics" => ("Using and fixing computers, devices and software", 94),
        "Enchanting" => ("Alchemy, making magical items and disenchanting them (magicians)", 95),
        "Engineering" => ("Building and repairing machines, vehicles and weapons; vehicle gunnery, demolitions, lockpicking", 95),
        "Exotic Weapons" => ("One unusual weapon per skill (name the weapon)", 95),
        "Firearms" => ("Shooting guns, from tasers and pistols to rifles and assault cannons", 95),
        "Influence" => ("Getting your way openly: etiquette, negotiation, leadership, intimidation, teaching", 96),
        "Outdoors" => ("Navigation, survival and tracking in the wild", 96),
        "Perception" => ("Noticing things with any sense", 96),
        "Piloting" => ("Driving and flying vehicles and drones: ground craft, aircraft, watercraft", 97),
        "Sorcery" => ("Casting spells, counterspelling and ritual magic (magicians)", 97),
        "Stealth" => ("Sneaking, camouflage, palming and disguise", 97),
        "Tasking" => ("Compiling, registering and decompiling sprites (technomancers)", 97),
        _ => ("", 0),
    };
    let mut t = if what.is_empty() { n.to_string() } else { format!("{n}: {what}.") };
    let sec = s["secondary"].s();
    t += &format!(" Attribute: {}{}.", s["linked"].py(), if sec.is_empty() { String::new() } else { format!(" (sometimes {sec})") });
    t += if s["untrained"].truthy() { " Can be used untrained." } else { " Can't be used untrained." };
    let specs: Vec<String> = s["specs"].l().iter().map(|x| x.py()).collect();
    if !specs.is_empty() { t += &format!(" Specializations: {}.", specs.join(", ")); }
    if page > 0 { t += &format!(" (Core p.{page})"); }
    t
}

/// the hover text of a gear row's Skill / contents dropdown for an item fitted to / running on / implanted in another row,
/// by its accessory kind; `none`: there's nothing it could go in yet (the dropdown is greyed out)
fn contents_tip(kind: &str, name: &str, none: bool) -> String {
    let what = match kind {
        "Weapon Accessory" => "The weapon this accessory is fitted to",
        "Vehicle Mod" => "The vehicle or drone this mod is fitted to",
        rules::CUSTOM_FIT => "The full cyberarm, cyberleg or cybertorso this custom fitting is for (Body Shop p.44-45)",
        rules::CAPACITY => "The cyberlimb, cybereyes, cyberears or other ware with Capacity this sits in (it uses that Capacity, no Essence). Empty: implanted on its own (costs Essence)",
        rules::ARMOR_CAP => "The armor or helmet this modification is fitted to (it uses its Capacity, Core p.266). Empty: just owned",
        rules::SENSOR_CAP => "The glasses, goggles, contacts, binoculars, camera, earbuds or headphones this enhancement is fitted to (it uses their Capacity). Empty: just owned",
        rules::COMM_MOD => "The commlink this upgrade or hack is on (Hack & Slash p.43-44)",
        rules::AGENT => "The cyberdeck or agent box (a commlink hacked into one) this agent runs on (Hack & Slash p.60). Empty: just owned",
        rules::PROGRAM => "The cyberdeck, RCC, vehicle or drone this program runs on (it takes a program slot). Empty: just owned",
        rules::SKILLSOFT => "The skilljack this skillsoft runs on (Core p.284). Empty: stored, not running",
        _ => "",
    };
    if !what.is_empty() { return if none { format!("{what}. You have nothing it can go on yet.") } else { what.to_string() }; }
    // a device in its implant: a commlink in a commlink implant, a medkit in a built-in medkit …
    if let Some(&(_, imp, dev)) = rules::IMPLANTS.iter().find(|x| x.0 == kind) {
        let src = match imp { "RCC headware" => "Double Clutch p.145", "Built-in medkit" => "Body Shop p.44", _ => "Core p.283-284" };
        let base = format!("The {imp} this {dev} is in ({src}; the implant's price adds the {dev}'s). Empty: carried, not implanted");
        return if none { format!("{base}. To implant it, first add a {imp} (ware) to the character.") } else { base };
    }
    format!("What {name} is fitted to")
}

// ============================================================================================== Skills
pub(crate) fn skills(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let sits = rules::situational_powers(&app.ch, &r);          // adept powers' situational bonuses (user's request, Jan 2027)
    let dt = rules::data();
    let career = app.career();
    let manual = app.ch["manual"].truthy();
    let normal = !career && !manual;
    ui.heading("Active skills");
    undo_spend(app, ui, "karma");
    if career {
        ui.hint("In play (Core p.69): raise a rank in its box; each new rank costs 5 × that rank in Karma and goes on the Karma log. A specialization or expertise \
                  costs 5 Karma (Specialize… / Expertise…). Skill hardwires and reflex recorders on the Gear page raise the effective rank.");
    } else {
        ui.hint("Max rank 6 at creation (7 with Aptitude), and only one skill at max. A specialization costs 1 skill point or 5 Karma and adds +2 dice (p.65). Karma +ranks \
                  cost 5 × each new rank. Skill hardwires and reflex recorders on the Gear page raise the effective rank.");
    }
    let mut spec_click: Option<(String, String)> = None;
    // a Mundane can't use the Magic / Resonance skills: they aren't shown (user's request, Dec 2026), unless something is still
    // in one (an older file), shown greyed out so its status can be read; Astral stays with Astral Sensitive / Explorer (Deus ex Arcana p.116)
    // the same for every skill the character's type can't have (user's request, Dec 2026): the magicians' skills for anyone else,
    // Tasking for anyone but a technomancer, an aspected magician's other two once one has ranks (Core p.65), Conjuring /
    // Enchanting for an alternate mystic adept (optional rule), Astral without astral access (an adept or mystic adept: until
    // Astral Perception is bought, Core p.93); no type chosen yet: all shown
    let hidden: Vec<String> = dt.skills.l().iter().map(|s| s["name"].py()).filter(|nm| !skill_possible(app, &r, nm)).collect();
    if !hidden.is_empty() {
        let mt = app.ch["magic_type"].py();
        let astral_hint = if hidden.iter().any(|h| h == "Astral") && (mt == "Adept" || mt == "Mystic Adept") { " (Astral appears once you have the Astral Perception power)" } else { "" };
        ui.hint(format!("Not shown: {} ({} can't have {}){astral_hint}.", hidden.join(", "), if mt == "Mundane" { "a Mundane".to_string() } else { format!("a {mt}") },
                        if hidden.len() == 1 { "it" } else { "them" }));
    }
    ui.grid(true, |ui| {
        // column order: user's request, Dec 2026 (rank, specialization and pools first; how it was bought after)
        let mut hs = vec!["Skill", "Rank", "Specialization", "Dice pool", "Pool w/ spec", "Linked", "Attribute",
                          "Untrained?", "Karma cost", "Augmented by"];
        if career { hs.retain(|h| *h != "Karma cost"); }          // creation Karma: not shown in play (user's request, Dec 2026)
        // Life Path: the modules' rank instead of skill points (Companion p.31)
        let lpm = crate::lifepath::is_lp(&app.ch);
        if !career { for (k, h) in [if lpm { "Life Path" } else { "Skill pts" }, "Karma +ranks", "Spec paid with"].into_iter().enumerate() { hs.insert(5 + k, h); } }          // creation only (user's request, Dec 2026)
        if career { hs.push("Career specialization / expertise"); }
        hs.push("Status");
        if career { hs.push(""); }
        for h in hs { ui.strong(h); }
        ui.end_row();
        for s in dt.skills.l() {
            let nm = s["name"].s().to_string();
            let x = &r["skills"][nm.as_str()];
            let req = s["req"].s();
            let _ = req;
            let open = !hidden.contains(&nm);
            if !open {
                let sk = &app.ch["skills"][nm.as_str()];
                let used = ["pts", "karma", "set", "spec"].iter().any(|k| sk[*k].truthy() && sk[*k].py() != "0")
                    || (career && r["career"]["skills"][nm.as_str()]["current"].int() > 0);
                if !used { continue; }
            }
            let normal = normal && open;
            let career_open = career && open;
            ui.strong(&nm).tip(&skill_tip(s));
            if career {
                let (cur, top, tip) = rules::career_raise(&app.ch, &r, "Skill", &nm);
                let mut raised = None;
                ui.enabled(open, |ui| { raised = int_value(ui, cur.int(), cur.int(), top.int(), &tip); });
                if let Some(v) = raised { app.log_raise("Active skill", &nm, V::Int(v), "Raised on the Skills page", ""); }
            } else if manual { ui.enabled(open, |ui| { int(ui, &mut app.ch["skills"][nm.as_str()]["set"], 0, 15, false); }); } else { ui.strong(num(&x["rank"])); }
            let specs: Vec<String> = [vec![String::new()], s["specs"].l().iter().map(|v| v.py()).collect()].concat();
            ui.enabled(!career && open, |ui| { combo_edit(ui, ("spec", &nm), &mut app.ch["skills"][nm.as_str()]["spec"], &specs, 160.0); });
            ui.tip_last(&spec_box_tip(&nm, &specs, app.ch["skills"][nm.as_str()]["spec"].py().replace("None", "").trim()));
            // tailored pheromones: + their dice on Con and Influence when the target can smell you (situational, so beside the pool)
            let (ph, ph_how) = if rules::PHEROMONE_SKILLS.contains(&nm.as_str()) { rules::pheromone_bonus(&app.ch, &r) } else { (0, String::new()) };
            let ph_text = |pool: &V, spec: &V| -> String {
                let mut t = format!("{} w/ pheromones", pool.int() + ph);
                if spec.truthy() { t += &format!(" ({} w/ spec)", spec.int() + ph); }
                t
            };
            if career {          // the current pool, with specialization / expertise
                let cs = &r["career"]["skills"][nm.as_str()];
                ui.strong(num(&cs["pool"]));
                if ph > 0 { ui.tip_last(&ph_how); }
                let mut p = vec![];
                if cs["pool_expert"].truthy() { p.push(format!("{} exp", num(&cs["pool_expert"]))); }
                if cs["pool_spec"].truthy() { p.push(format!("{} spec", num(&cs["pool_spec"]))); }
                if ph > 0 { p.push(ph_text(&cs["pool"], if cs["pool_expert"].truthy() { &cs["pool_expert"] } else { &cs["pool_spec"] })); }
                ui.label(p.join(" / "));
                if ph > 0 { ui.tip_last(&ph_how); }
            } else {
                ui.strong(num(&x["pool"]));
                if ph > 0 { ui.tip_last(&ph_how); }
                let mut t = if x["pool_spec"].is_none() { String::new() } else { num(&x["pool_spec"]) };
                if ph > 0 { if !t.is_empty() { t += " / "; } t += &ph_text(&x["pool"], &x["pool_spec"]); }
                ui.label(t);
                if ph > 0 { ui.tip_last(&ph_how); }
            }
            if !career {
                if lpm { ui.label(if x["lp"].truthy() { num(&x["lp"]) } else { String::new() }); }
                else { ui.enabled(normal, |ui| { int(ui, &mut app.ch["skills"][nm.as_str()]["pts"], 0, 12, false); }); }
                ui.enabled(normal, |ui| { int(ui, &mut app.ch["skills"][nm.as_str()]["karma"], 0, 12, false); });
                ui.enabled(normal, |ui| { combo(ui, ("paid", &nm), &mut app.ch["skills"][nm.as_str()]["spec_paid"], &if lpm { strs(&["", "Karma"]) } else { strs(&["", "Points", "Karma"]) }, 80.0); });
            }
            ui.label(s["linked"].py());
            ui.label(num(&x["attr"]));
            ui.label(if s["untrained"].truthy() { "Yes" } else { "No" });
            if !career { ui.label(num(&x["karma_cost"])); }
            {          // the mentor spirit's Edge Boost discount on this skill (user's request, Dec 2026)
                let mut a = x["augmented_by"].py();
                for t in rules::mentor_notes(&app.ch, "skill", &nm) { if !a.is_empty() { a.push_str(", "); } a.push_str(&t); }
                // adept powers that help in a situation: shown, not added to the pool (user's request, Jan 2027)
                let st = rules::situational_for_skill(&sits, &nm);
                for t in &st { if !a.is_empty() { a.push_str(", "); } a.push_str(t); }
                ui.label(a);
                if !st.is_empty() {
                    let tips: Vec<String> = sits.iter().filter(|x| x.kind == "skill" && x.target.split('|').any(|t| t == nm)).map(|x| x.text.clone()).collect();
                    ui.tip_last(&format!("{}\nSituational: not added to the pool.", tips.join("\n")));
                }
            }
            if career {
                let cs = &r["career"]["skills"][nm.as_str()];
                let mut p = vec![];
                if cs["expertise"].truthy() { p.push(format!("Expertise: {} (+3)", cs["expertise"].py())); }
                if cs["spec"].truthy() { p.push(format!("Spec: {} (+2)", cs["spec"].py())); }
                ui.label(p.join(" · "));
                let mut tips = vec![];
                if cs["expertise"].truthy() { tips.push(spec_tip(&nm, cs["expertise"].s())); }
                for sp in cs["specs"].l() { tips.push(spec_tip(&nm, sp.s())); }
                if !tips.is_empty() { ui.tip_last(&tips.join("\n")); }
            }
            ui.status(x["status"].s());
            if career {
                let (step, tip) = rules::career_spec_options(&r, &nm);
                let label = if step.as_deref() == Some("Expertise") { "Expertise…" } else { "Specialize…" };
                if ui.button_e(step.is_some() && career_open, label).tip(&tip).clicked() {
                    spec_click = Some((nm.clone(), step.unwrap()));
                }
            }
            ui.end_row();
        }
    });
    if let Some((nm, step)) = spec_click {          // career mode: buy a specialization or turn it into the expertise (5 Karma)
        let cs = &r["career"]["skills"][nm.as_str()];
        if step == "Specialization" {
            let opts: Vec<String> = dt.skill[nm.as_str()]["specs"].l().iter().map(|v| v.py()).filter(|x| *x != cs["spec"].py() && *x != cs["expertise"].py()).collect();
            app.dialogs.push(Dlg::SpecName { skill: nm, opts, name: String::new() });
        } else {
            let spec = cs["spec"].py();
            app.log_raise("Expertise", &nm, V::from(""), &format!("Expertise: {spec} (Skills page)"), &spec);
        }
    }
    let lpm = crate::lifepath::is_lp(&app.ch);
    if !career { ui.horizontal(|ui| {
        if !lpm { ui.label(format!("Skill points used / available: {} / {}", num(&r["skill_pts_used"]), num(&r["skill_pts_avail"]))); ui.status(chk(&r, 5)); }
        ui.space(30.0); ui.label(format!("Karma on skills: {}", num(&r["skill_karma"])));
        ui.space(30.0); ui.label(format!("Skills at max: {}", num(&r["skills_at_max"])));
    }); }
    ui.separator();
    ui.heading("Knowledge & language skills");
    undo_spend(app, ui, "karma");
    ui.hint(if career { "In play, a new knowledge skill or language costs 3 Karma: add it here and log it on the Career page's Karma log (Knowledge skill)." }
            else { "Free knowledge/language skills = Logic, plus one Native language. Each extra one costs 3 Karma." });
    // name suggestions by the row's type: knowledge skills (Core p.99) or languages, not both
    let (know_sugg, lang_sugg) = ([vec![String::new()], rules::knowledge_suggestions()].concat(), [vec![String::new()], rules::language_suggestions()].concat());
    let mut del = None;
    ui.grid(true, |ui| {
        for h in ["Skill name", "Type", "Notes", ""] { ui.strong(h); }
        ui.end_row();
        for i in 0..app.ch["knowledge"].len() {
            let k = &mut app.ch["knowledge"][i];
            if k["type"].is_none() { k["type"] = V::from("Knowledge"); }
            let sugg = if rules::is_language_type(k["type"].s()) { &lang_sugg } else { &know_sugg };
            combo_edit(ui, ("kn", i), &mut k["name"], sugg, 260.0);
            combo(ui, ("kt", i), &mut k["type"], &strs(&rules::KNOWLEDGE_TYPES), 170.0);
            text(ui, &mut k["notes"], "", 300.0);
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["knowledge"].lm().remove(i); }
    ui.horizontal(|ui| {
        // a picker of the suggestions (knowledge skills, Core p.99 examples, and languages) with free-form entry for anything else
        // (user's request, Dec 2026); the row's name box still takes any text
        if ui.button("Add knowledge skill…").clicked() {
            let have: Vec<String> = app.ch["knowledge"].l().iter().map(|k| k["name"].py().to_lowercase()).collect();
            let mut rows: Vec<V> = rules::knowledge_suggestions().into_iter().map(|n| d! {"name" => n, "kind" => "Knowledge"})
                .chain(rules::language_suggestions().into_iter().map(|n| d! {"name" => n, "kind" => "Language"}))
                .filter(|r| !have.contains(&r["name"].py().to_lowercase())).collect();
            rows.sort_by(|a, b| sort_key(&a["name"]).partial_cmp(&sort_key(&b["name"])).unwrap_or(std::cmp::Ordering::Equal));
            app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add knowledge and language skills".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None,
                custom: vec!["as a knowledge skill".into(), "as a language".into()], detail: knowledge_detail,
                by: None, filter: Some(("kind".into(), vec!["All".into(), "Knowledge".into(), "Language".into()], 0)),
                columns: [("Skill", "name"), ("Kind", "kind")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::Knowledge });
        }
        // any name at all, without the picker (user's request, Dec 2026; players may make up their own, Core p.99)
        ui.label("or type any name:");
        ui.text_s(&mut app.st.kn_new, "e.g. Seattle Gangs", 220.0);
        let typed = app.st.kn_new.trim().to_string();
        for (k, label) in ["Add as knowledge", "Add as language"].iter().enumerate() {
            if ui.button_e(!typed.is_empty(), label).tip("Adds a row with the name typed in the box beside it").clicked() {
                picked_custom(app, PickFor::Knowledge, k, typed.clone());
                app.st.kn_new.clear();
            }
        }
    });
    ui.horizontal(|ui| {
        if !career { ui.label(format!("Free {}{} · used {} · extra Karma {}", num(&r["know_free"]), if crate::lifepath::is_lp(&app.ch) { " (from the life modules, not Logic)" } else { "" },
                                      num(&r["know_used"]), num(&r["know_karma"]))); }
        // free picks are a creation matter: unspent ones aren't flagged in play
        if !(career && r["know_status"].s().starts_with("Unspent")) { ui.status(r["know_status"].s()); }
    });
    // prices of extra picks (user's request, Dec 2026): Polyglot (Companion p.135), Scholastic Mage (Street Wyrd p.114), a mentor's picks
    let has_q = |q: &str| app.ch["positive"].l().iter().any(|x| x["name"].s() == q);
    let (poly, schol) = (has_q("Polyglot"), has_q("Scholastic Mage"));
    if !career && (poly || schol) {
        ui.hint(&format!("Extra picks: knowledge skills {} Karma each, languages {} Karma each{}.",
            if schol { 2 } else { 3 }, if poly || schol { 2 } else { 3 },
            if schol { " (Scholastic Mage: knowledge skills may be paid with nuyen instead)" } else { " (Polyglot)" }));
    }
    if !career && (schol || n(&app.ch["kn_nuyen_picks"]).truthy()) {
        ui.horizontal(|ui| {
            ui.label("Extra picks paid with nuyen (Scholastic Mage)");
            int(ui, &mut app.ch["kn_nuyen_picks"], 0, 30, false);
            ui.tip_last("Scholastic Mage (Street Wyrd p.114): at creation an extra knowledge skill may be bought for 1,000¥ (2,000¥ with In Debt) instead of Karma.");
            ui.label(format!("= {}¥", num(&r["know_nuyen"])));
        });
    }
    if career && poly { ui.hint("Polyglot (Companion p.135): in play log a new language or a higher language level as \"Language (Polyglot)\" on the Karma log: a new one 2 Karma per rank, raising one 1 Karma per rank, up to rank 4 (native)."); }
}

// ============================================================================================== Qualities
fn esc(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// An entry's own text, read from the user's PDF of its book when it's next to the program ("From your copy of …"):
/// this app ships no book text. Without the PDF (or if the entry isn't found in it) the book and page instead, with a hint.
pub fn book_html(src: &str, page: &str, name: &str) -> String {
    match crate::books::entry(src, page, name) {
        Some(e) => format!("<p><i>From your copy of {}{}{}:</i></p>{}", esc(crate::books::have(src, page).unwrap_or(src)),
                           if page.is_empty() { String::new() } else { format!(", p.{}", esc(page)) },
                           // an item that's only a row in a table: the text of the section the table is in
                           match &e.section { Some(h) => format!(", the section on {} (this item is in its table)", esc(h)), None => String::new() },
                           e.text.split('\n').map(|l| format!("<p>{}</p>", esc(l))).collect::<String>()),
        None => format!("<p>{}</p><p><i>{}</i></p>",
                        if page.is_empty() { format!("See {}.", esc(src)) } else { format!("See {} p.{}.", esc(src), esc(page)) },
                        if crate::books::have(src, page).is_some() { "Not found in your PDF: see the page." }
                        else { "Put your PDF of this book next to the program to read the text here (File > Rulebook PDFs)." }),
    }
}

/// a changeling with no SURGE collective (Companion p.118; user's request, Jan 2027): the metagenic qualities taken at creation, their
/// total against the 30 Karma cap (the engine's sum: positive costs plus negative bonuses), a picker of only the metagenic qualities, and
/// the book's random roll (a D6 for positive / negative, a second for the category), which opens the picker on that category
fn metagenic_section(app: &mut App, ui: &mut Ui) {
    let dt = rules::data();
    let cap = dt.data["metagenic_cap"].int();
    let tot = rules::n(&app.r["metagenic_total"]).num();
    let txt = format!("Metagenic qualities: {} of {cap} Karma", num(&V::Float(tot)));
    if tot > cap as f64 { ui.colored(txt, BAD_FG, true); } else { ui.strong(txt); }
    ui.tip_last("Without a collective, a changeling chooses metagenic qualities at creation up to 30 Karma: positive costs and negative \
                 bonuses added together (Companion p.118). They're bought on the Qualities page like any quality.");
    let mut taken = vec![];
    for (key, f) in [("positive", "cost"), ("negative", "bonus")] {
        for q in app.r[key].l() {
            if rules::is_metagenic(q["name"].s()) && !q["in_play"].truthy() { taken.push(format!("{} ({})", q["name"].py(), num(&q[f]))); }
        }
    }
    ui.label(if taken.is_empty() { "None taken yet.".to_string() } else { format!("Taken: {}", taken.join(", ")) });
    ui.horizontal(|ui| {
        if ui.button("Add metagenic quality…").tip("Only the metagenic qualities (Companion p.118-130), with their category").clicked() { open_metagenic_picker(app, None); }
        if ui.button("Roll a random trait").tip("Companion p.118: a D6, odd positive / even negative, then a D6 for the category; you pick the quality").clicked() {
            let (a, b) = (crate::gui::generate::random_below(6) + 1, crate::gui::generate::random_below(6) + 1);
            let kind = if a % 2 == 1 { "Positive" } else { "Negative" };
            let cat = dt.data["metagenic_cats"][kind].l()[b - 1].py();
            app.st.meta_roll = format!("Rolled {a} ({}) and {b}: {cat}", kind.to_lowercase());
            open_metagenic_picker(app, Some(cat));
        }
    });
    if !app.st.meta_roll.is_empty() { ui.hint(&app.st.meta_roll.clone()); }
}
/// the metagenic quality picker, filtered to a category when given (the random roll)
pub fn open_metagenic_picker(app: &mut App, cat: Option<String>) {
    let dt = rules::data();
    let mut rows: Vec<V> = dt.data["metagenic"].l().iter().map(|nm| {
        let q = &dt.quality[nm.s()];
        let mut r = q.clone();
        r.set("category", dt.data["metagenic_cat"][nm.s()].clone());
        r.set("kind", q["type"].clone());
        r.set("src_p", format!("{} p.{}", q["src"].py(), q["page"].py()));
        // red with the reason when it can't be taken (over the 30 Karma included)
        if let Some(w) = rules::quality_unavailable(&app.ch, &app.r, nm.s()) { r.set("_why", w); }
        r
    }).collect();
    rows.sort_by_key(|q| nat_key(q["name"].s()));
    let mut cats = vec!["All".to_string()];
    for k in ["Positive", "Negative"] { cats.extend(dt.data["metagenic_cats"][k].l().iter().map(|c| c.py())); }
    let chosen = cat.and_then(|c| cats.iter().position(|x| *x == c)).unwrap_or(0);
    app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![230.0, 60.0, 80.0, 220.0, 120.0], title: "Add metagenic quality".into(), rows,
        multi: false, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: Some(("category".into(), cats, chosen)),
        columns: [("Quality", "name"), ("Karma", "karma"), ("Type", "kind"), ("Category", "category"), ("Source", "src_p")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        detail: quality_detail }, target: PickFor::Metagenic });
}
/// the mentor spirit picker (user's request, Dec 2026): what every follower, magicians and adepts get and the drawback test in
/// columns, sortable by a header click
fn open_mentor_picker(app: &mut App) {
    let rows: Vec<V> = rules::data().data["mentors"].l().iter().map(|m| {
        let nm = m["name"].py();
        let (all, mage) = rules::mentor_columns(&nm);
        let f = &m["free"];
        let adept = if f.is_dict() { format!("{}{}{}", f["power"].py(), if f["count"].int() > 1 { format!(" \u{d7}{}", f["count"].py()) } else { String::new() },
                        if f["details"].is_list() { format!(" ({})", f["details"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(" or ")) } else { String::new() }) } else { String::new() };
        let dt_ = rules::mentor_drawback_test(&nm).map(|(a, b, th)| format!("{a} + {b}{}", if th.is_empty() { String::new() } else { format!(" ({th})") })).unwrap_or_default();
        let mut r = m.clone();
        let mut tip = vec![format!("All followers: {all}")];
        if !mage.is_empty() { tip.push(format!("Magicians: {mage}")); }
        if !adept.is_empty() { tip.push(format!("Adepts: {adept} free")); }
        if !dt_.is_empty() { tip.push(format!("Drawback test: {dt_}")); }
        r.set("_tip", tip.join("\n"));
        for (k, v) in [("all_on", all), ("mage_on", mage), ("adept_on", adept), ("drawback_test", dt_), ("src_p", format!("{} p.{}", m["src"].py(), m["page"].py()))] { r.set(k, v); }
        r
    }).collect();
    let cur = app.ch["magic"]["mentor"].py();
    let selected: Vec<usize> = rows.iter().position(|r| r["name"].s() == cur).into_iter().collect();
    app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![140.0, 190.0, 160.0, 150.0, 140.0, 90.0], title: "Choose a mentor spirit".into(), rows, multi: false, search: String::new(), selected, sort: None,
        custom: vec![], by: None, filter: None, detail: mentor_detail,
        columns: [("Mentor", "name"), ("All followers (Edge Boost \u{2212}1 on)", "all_on"), ("Magicians", "mage_on"), ("Adepts: free power", "adept_on"),
                  ("Drawback test", "drawback_test"), ("Source", "src_p")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::Mentor });
}
fn mentor_detail(m: &V) -> String {
    let mut h = format!("<h3>{} ({} p.{})</h3>", hesc(&m["name"].py()), m["src"].py(), m["page"].py());
    let split = m["magician"].truthy() || m["adept"].truthy();
    h += &format!("<p><b>{}</b> {}</p>", if split { "All followers:" } else { "Gifts:" }, hesc(&m["all"].py()));
    if m["magician"].truthy() { h += &format!("<p><b>Magicians:</b> {}</p>", hesc(&m["magician"].py())); }
    if m["adept"].truthy() { h += &format!("<p><b>Adepts:</b> {}</p>", hesc(&m["adept"].py())); }
    h += &format!("<p><b>Drawback:</b> {}</p><p><i>Needs the Mentor Spirit quality (Core p.73); a mystic adept takes the magician or the adept advantage (Core p.162).</i></p>", hesc(&m["disadvantage"].py()));
    h
}
fn hesc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }
pub fn quality_detail_pub(q: &V) -> String { quality_detail(q) }
pub(crate) fn quality_detail(q: &V) -> String {
    let (src, page, name) = (q["src"].py(), q["page"].py(), q["name"].py());
    format!("<h3>{}</h3><p><b>{}</b> · {} Karma per level · max level {} · {} p.{}</p>{}{}", esc(&name), q["type"].py(), q["karma"].py(), q["max"].py(),
            esc(&src), esc(&page), if q["note"].truthy() { format!("<p><i>{}</i></p>", esc(&q["note"].py())) } else { String::new() }, book_html(&src, &page, &name))
}

pub(crate) fn qualities(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    ui.heading("Qualities");
    undo_spend(app, ui, "karma");
    if career { ui.hint("Racial qualities come from the metatype and are free. Level 0 = not levelled (counts as 1). Override replaces the Karma value (e.g. Allergy severity)."); }
    else {
        ui.hint("Max 6 qualities in total; the net Karma bonus from negative qualities may be at most 20 (p.66). Racial qualities come from the metatype, are free and \
                  don't count. Level 0 = not levelled (counts as 1). Override replaces the Karma value (e.g. Allergy severity).");
    }
    if career {
        ui.hint("Career mode (Core p.69): a new positive quality or a level of one costs 2 x its Karma; buying off a negative quality or a level of one costs 2 x its \
                  bonus; negative qualities can only be earned in play (no Karma); removing a positive quality gives no Karma back. The costs go on the Karma log, and \
                  you're asked before Karma is spent. The six-quality and net-bonus limits apply at creation only (p.66).");
    }
    ui.text_s(&mut app.st.q_search, "Search your qualities (name, detail, book, game effect)…", 600.0);
    let words: Vec<String> = app.st.q_search.to_lowercase().split_whitespace().map(String::from).collect();
    let matches = |hay: &str| words.iter().all(|w| hay.to_lowercase().contains(w));
    ui.strong("Racial qualities (from your metatype)");
    let mut buy: Option<String> = None;
    ui.grid(true, |ui| {
        for h in ["Quality", "Detail", "Level", "Type", "Book / page", "Game effect", ""] { ui.strong(h); }
        ui.end_row();
        let mut racial: Vec<&V> = r["racial"].l().iter().collect();
        racial.sort_by_key(|q| nat_key(q["name"].s()));          // A-Z
        for q in racial {
            let lvl = if q["bought"].truthy() { format!("{} + {} bought", num(&q["level"]), num(&q["bought"])) } else { num(&q["level"]) };
            let cells = [q["name"].py(), q["detail"].py(), lvl, q["type"].py(), q["page"].py(), q["effect"].py()];
            if !matches(&cells.join(" ")) { continue; }
            for (c, t) in cells.iter().enumerate() {
                if c == 5 { ui.label(t.chars().take(70).collect::<String>()).tip(t); } else { ui.label(t); }
            }
            if q.has("raise_max") {          // a racial level that can be raised with Karma (e.g. Built Tough, max 4)
                let total = n(&q["level"]) + &q["bought"];
                let cost = &q["karma_per_level"] * if career { 2 } else { 1 };
                let avail = r["career"]["karma"]["available"].clone();
                let ok = total < q["raise_max"] && (!career || cost <= avail);
                let tip = if total >= q["raise_max"] { format!("At its maximum level ({})", num(&q["raise_max"])) } else {
                    format!("Level {} of {}: {} Karma{}{}", num(&(&total + 1)), num(&q["raise_max"]), num(&cost),
                            if career { format!(" (2 x {}, Core p.69; {} available)", num(&q["karma_per_level"]), num(&avail)) } else { format!(" ({}); goes in a positive {} row", q["page"].py(), q["name"].py()) },
                            if ok { "" } else { " - not enough Karma" }) };
                if ui.button_e(ok, "Buy level").tip(&tip).clicked() { buy = Some(q["name"].py()); }
            } else { ui.label(""); }
            ui.end_row();
        }
    });
    if let Some(name) = buy { buy_racial_level(app, &name); }
    for (key, label, kind) in [("positive", "Positive qualities (cost Karma)", "Positive"), ("negative", "Negative qualities (give Karma)", "Negative")] {
        ui.strong(label);
        let mut remove: Option<usize> = None;
        ui.grid(true, |ui| {
            for h in ["Quality", "Detail (skill / attribute / etc.)", "Level", "Override Karma", "Karma", "Status", "Book / page", ""] { ui.strong(h); }
            ui.end_row();
            let mut order: Vec<usize> = (0..app.ch[key].len()).collect();
            order.sort_by_key(|&i| nat_key(app.ch[key][i]["name"].s()));          // shown A-Z (the file keeps its order)
            for i in order {
                let qn = app.ch[key][i]["name"].py();
                let d_ = dt.quality[qn.as_str()].clone();
                let hay = [qn.clone(), app.ch[key][i]["detail"].py(), d_["type"].py(), d_["src"].py(), format!("p.{}", d_["page"].py()), d_["effect"].py(), d_["note"].py()].join(" ");
                if !matches(&hay) { continue; }
                if ui.selectable(app.st.q_sel == Some((key.to_string(), i)), &qn, true).tip(&d_["effect"].py()).clicked() {
                    app.st.q_sel = Some((key.to_string(), i));
                }
                let opts: Vec<String> = if qn.contains("(Attribute)") || qn == "Impaired" { [vec![String::new()], dt.attrs.clone()].concat() }
                    else if qn.contains("(Skill)") { [vec![String::new()], dt.skills.l().iter().map(|s| s["name"].py()).collect()].concat() }
                    else if qn == "Defective Attribute" { strs(&["", "Data Processing", "Firewall"]) } else { vec![] };
                // only a quality taken for something has a Detail (user's request, Dec 2026; `QUAL_DETAIL` in build.py: what goes there is
                // the placeholder); the others' box is greyed out, though a stray detail from an older file stays editable so it can be cleared
                let what = rules::data().data["qual_detail"][qn.as_str()].py();
                let has_detail = !rules::data().data["qual_detail"][qn.as_str()].is_none();
                if !opts.is_empty() { combo(ui, ("qd", key, i), &mut app.ch[key][i]["detail"], &opts, 200.0); }
                else if qn == "Natural Venom" && key == "positive" {          // its options chosen in a dialog (user's request, Jan 2027)
                    ui.horizontal(|ui| {
                        text(ui, &mut app.ch[key][i]["detail"], &what, 150.0);
                        if ui.button("Choose…").tip("Choose the venom's vectors, speed, power and effect; the level is set to their Karma").clicked() {
                            let v = venom_parse(app.ch[key][i]["detail"].s());
                            app.dialogs.push(Dlg::Venom { i, v });
                        }
                    });
                }
                else if has_detail { text(ui, &mut app.ch[key][i]["detail"], &what, 210.0); }
                else {
                    let stray = app.ch[key][i]["detail"].truthy();
                    ui.enabled(stray, |ui| { text(ui, &mut app.ch[key][i]["detail"], "", 210.0); });
                    ui.tip_last(if stray { "This quality isn't taken for anything: the detail can be cleared" } else { "This quality isn't taken for anything, so it has no detail" });
                }
                let mx = if d_.is_dict() { d_["max"].int() } else { 1 };
                let cur = ival(&app.ch[key][i]["level"]);
                if career && d_.is_dict() && mx > 1 {          // level limited by the Karma (Core p.69), cost in the hover text
                    let (lo, hi, tip) = rules::career_quality_limits(&app.ch, &r, key, i);
                    let lo = if cur == 0 { 0 } else { cur.min(lo.int()) };
                    if let Some(v) = int_value_b(ui, cur, lo, hi.int().max(cur), &tip, true) { set_quality_level(app, key, i, v); }
                } else {
                    ui.enabled(mx > 1 || cur > 1, |ui| {
                        let mut v = app.ch[key][i]["level"].clone();
                        if int(ui, &mut v, 0, mx.max(6), true) { set_quality_level(app, key, i, v.int()); }
                    });
                }
                ui.enabled(!career, |ui| {          // creation Karma: fixed in career mode
                    let mut s = if app.ch[key][i]["override"].truthy() { app.ch[key][i]["override"].py() } else { String::new() };
                    if ui.text_s(&mut s, rules::DASH, 80.0) {
                        let t = s.trim();
                        let v = if t.is_empty() { Some(V::from("")) } else if let Ok(iv) = t.parse::<i64>() { Some(V::Int(iv)) } else { t.parse::<f64>().ok().map(V::Float) };
                        if let Some(v) = v { app.ch[key][i]["override"] = v; }
                    }
                });
                let rq = &r[key][i];
                ui.label(num(if key == "positive" { &rq["cost"] } else { &rq["bonus"] }));
                ui.status(rq["status"].s());
                ui.label(rq["page"].py());
                if ui.button(X).tip("Remove").clicked() { remove = Some(i); }
                ui.end_row();
            }
        });
        if let Some(i) = remove { remove_quality(app, key, i); }
        if ui.button(&format!("Add {} quality…", kind.to_lowercase())).clicked() {
            let mut rows: Vec<V> = dt.data["qualities"].l().iter().filter(|q| q["type"].s() == kind).cloned().collect();
            rows.sort_by_key(|q| nat_key(q["name"].s()));          // A-Z
            // the ones the character can't take: red, the reason as hover text, not picked (user's request, Dec 2026)
            for q in rows.iter_mut() { if let Some(w) = rules::quality_unavailable(&app.ch, &app.r, q["name"].s()) { q.set("_why", w); } }
            app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: format!("Add {} quality", kind.to_lowercase()), rows, multi: false, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None,
                columns: [("Quality", "name"), ("Karma", "karma"), ("Max level", "max"), ("Source", "src"), ("Page", "page")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
                detail: quality_detail }, target: PickFor::Quality(key.into()) });
        }
    }
    ui.strong("Game effect (select a quality)");
    if let Some((k, i)) = app.st.q_sel.clone() {
        let qn = app.ch[k.as_str()][i]["name"].py();
        let d_ = &dt.quality[qn.as_str()];
        if d_.is_dict() { ui.group(|ui| html_label(ui, &quality_detail(d_))); }
    }
    if !career { ui.horizontal(|ui| {
        ui.label(format!("{} qualities · cost {} Karma · bonus {} Karma", r["qual_count"].py(), num(&r["qual_cost"]), num(&r["qual_bonus"])));
        ui.status(chk(&r, 10)); ui.status(chk(&r, 12));
    }); }
}

/// Natural Venom (Companion p.119): its Karma is the sum of the chosen vectors (one or more), speed, power and effect costs
pub const VENOM_VECTORS: [(&str, i64); 4] = [("Contact", 3), ("Exhaled", 3), ("Injected", 1), ("Spat", 5)];
pub const VENOM_SPEEDS: [(&str, i64); 2] = [("1 Turn", 3), ("Immediate", 5)];
pub const VENOM_EFFECTS: [(&str, i64); 2] = [("Stun", 3), ("Physical", 5)];
/// the choices read back from a Detail text such as "Injected + Spat, 1 Turn, Power 6, Stun" (anything missing: the cheapest)
pub fn venom_parse(detail: &str) -> V {
    let low = detail.to_lowercase();
    let mut v = d! {};
    for (n_, _) in VENOM_VECTORS { v.set(n_, low.contains(&n_.to_lowercase())); }
    v.set("speed", if low.contains("immediate") { "Immediate" } else { "1 Turn" });
    v.set("effect", if low.contains("physical") { "Physical" } else { "Stun" });
    let power = regex::Regex::new(r"power\s*(\d+)").unwrap().captures(&low).and_then(|c| c[1].parse::<i64>().ok()).unwrap_or(2);
    v.set("levels", ((power + 1) / 2).clamp(1, 4));
    v
}
/// (Karma, Power) of the choices
pub fn venom_cost(v: &V) -> (i64, i64) {
    let vec: i64 = VENOM_VECTORS.iter().filter(|(n_, _)| v[*n_].truthy()).map(|(_, c)| c).sum();
    let sp = VENOM_SPEEDS.iter().find(|(n_, _)| v["speed"].s() == *n_).map(|x| x.1).unwrap_or(3);
    let ef = VENOM_EFFECTS.iter().find(|(n_, _)| v["effect"].s() == *n_).map(|x| x.1).unwrap_or(3);
    let lv = v["levels"].int().clamp(1, 4);
    (vec + sp + 2 * lv + ef, 2 * lv)
}
/// the Detail text for the choices
pub fn venom_detail(v: &V) -> String {
    let vecs: Vec<&str> = VENOM_VECTORS.iter().filter(|(n_, _)| v[*n_].truthy()).map(|(n_, _)| *n_).collect();
    format!("{}, {}, Power {}, {}", vecs.join(" + "), v["speed"].s(), venom_cost(v).1, v["effect"].s())
}
/// the Natural Venom dialog; false = closed
pub fn venom_dialog(app: &mut App, ui: &mut Ui, i: usize, v: &mut V) -> bool {
    ui.title = "Natural Venom".into();
    ui.width = 560.0;
    let mut done: Option<bool> = None;
    ui.hint("Companion p.119: the quality's Karma is the sum of what you choose below.");
    ui.grid(false, |ui| {
        ui.label("Vectors (one or more)");
        ui.horizontal(|ui| { for (n_, c) in VENOM_VECTORS { check(ui, &mut v[n_], &format!("{n_} ({c})")); } });
        ui.end_row();
        ui.label("Speed");
        ui.horizontal(|ui| { for (n_, c) in VENOM_SPEEDS { let mut on = v["speed"].s() == n_; if ui.radio(&mut on, true, &format!("{n_} ({c})")) { v.set("speed", n_); } } });
        ui.end_row();
        ui.label("Power levels (2 Karma each)");
        ui.horizontal(|ui| { int(ui, &mut v["levels"], 1, 4, false); ui.label(format!("Power {}", venom_cost(v).1)); });
        ui.end_row();
        ui.label("Effect");
        ui.horizontal(|ui| { for (n_, c) in VENOM_EFFECTS { let mut on = v["effect"].s() == n_; if ui.radio(&mut on, true, &format!("{n_} ({c})")) { v.set("effect", n_); } } });
        ui.end_row();
    });
    let (karma, power) = venom_cost(v);
    let any = VENOM_VECTORS.iter().any(|(n_, _)| v[*n_].truthy());
    ui.strong(format!("Karma {karma} · Power {power}"));
    ui.hint(&format!("A hit leaves the target Dazed and Poisoned (level {power}), with {} damage.", v["effect"].s().to_lowercase()));
    let mut needs = vec![];
    if v["Injected"].truthy() { needs.push("Injected needs Fangs."); }
    if v["Contact"].truthy() { needs.push("Contact needs a touch attack (Close Combat, unarmed), or goes with Quills, Frog Tongue, Razor Claws or Thorns."); }
    if v["Spat"].truthy() { needs.push("Spat uses Exotic Weapons (Spittle), AR 5/—/—/—/—."); }
    for t in needs { ui.hint(t); }
    if v["Injected"].truthy() && !app.ch["positive"].l().iter().any(|q| q["name"].s() == "Fangs") {
        ui.colored("You don't have the Fangs quality yet (needed for Injected).", WARN_FG, false);
    }
    if !any { ui.colored("Choose at least one vector.", WARN_FG, false); }
    ui.horizontal(|ui| {
        if ui.button_e(any, "OK").tip("Set the quality's level to the Karma and write the choices in Detail").clicked() { done = Some(true); }
        if ui.button("Cancel").clicked() { done = Some(false); }
    });
    match done {
        None => true,
        Some(false) => false,
        Some(true) => {
            if i < app.ch["positive"].len() && app.ch["positive"][i]["name"].s() == "Natural Venom" {
                app.ch["positive"][i].set("detail", venom_detail(v).as_str());
                set_quality_level(app, "positive", i, karma);
            }
            false
        }
    }
}
pub(crate) fn set_quality_level(app: &mut App, key: &str, i: usize, v: i64) {
    let q = app.ch[key][i].clone();
    if app.career() {          // levels bought (positive) or bought off (negative) on the Karma log
        let (old, new) = (ival(&q["level"]).max(1), v.max(1));
        if key == "positive" && new > old { app.log_raise("Positive quality", q["name"].s(), V::Int(new - old), "Level bought on the Qualities page", ""); }
        else if key == "negative" && new < old { app.log_raise("Remove negative quality", q["name"].s(), V::Int(old - new), "Level bought off on the Qualities page", ""); }
    }
    app.ch[key][i]["level"] = if v != 0 { V::Int(v) } else { V::from("") };
}

pub(crate) fn remove_quality(app: &mut App, key: &str, i: usize) {
    let q = app.ch[key][i].clone();
    if app.career() {
        if key == "negative" {          // bought off: 2 x its bonus for every level (Core p.69)
            app.log_raise("Remove negative quality", q["name"].s(), V::Int(ival(&q["level"]).max(1)), "Bought off on the Qualities page", "");
        } else {
            app.dialogs.push(Dlg::Ask { title: "Remove quality".into(), text: format!("Remove {}? No Karma is given back in career mode.", q["name"].py()),
                buttons: vec![("Yes".into(), Act::RemoveQuality(key.into(), i)), ("No".into(), Act::Nothing)] });
            return;
        }
    }
    app.ch[key].lm().remove(i);
    app.st.q_sel = None;
}

/// Raise a racial quality (e.g. an ork's Built Tough 1) by one level: the bought levels go in a positive quality row of the same
/// name (creation: its Karma per level; career mode: 2 x, logged on the Karma log, Core p.69).
pub(crate) fn buy_racial_level(app: &mut App, name: &str) {
    if let Some(i) = app.ch["positive"].l().iter().position(|q| q["name"].s() == name) {
        let new = ival(&app.ch["positive"][i]["level"]).max(1) + 1;
        set_quality_level(app, "positive", i, new);
        return;
    }
    let career = app.career();
    let mut q = d! {"name" => name, "detail" => "", "level" => 1, "override" => ""};
    if career { q.set("in_play", true); }
    app.ch["positive"].push(q);
    if career { app.log_raise("Positive quality", name, V::Int(1), "Racial quality level bought on the Qualities page", ""); }
}

/// The picker's choice
/// a picker's free-form entry: the typed name, as the k-th custom button says (knowledge: 0 = knowledge skill, 1 = language)
pub fn picked_custom(app: &mut App, target: PickFor, k: usize, text: String) {
    if let PickFor::Knowledge = target { app.ch["knowledge"].push(d! {"name" => text, "type" => if k == 1 { "Language" } else { "Knowledge" }, "notes" => ""}); }
}
pub fn picked(app: &mut App, target: PickFor, names: Vec<String>) {
    let career = app.career();
    match target {
        PickFor::Quality(key) => {
            for nm in &names {
                let mut q = d! {"name" => nm.as_str(), "detail" => "", "level" => "", "override" => ""};
                if career { q.set("in_play", true); }
                app.ch[key.as_str()].push(q);
                if career && key == "positive" { app.log_raise("Positive quality", nm, V::Int(1), "Bought on the Qualities page", ""); }     // 2 x its Karma (Core p.69)
            }
            if career && key == "negative" { app.msg("Negative quality earned in play: no Karma (Core p.69)"); }
            app.st.q_search.clear();
        }
        // in play a new spell / complex form costs 5 Karma on the Karma log (Core p.69; p.68 table footnote: not bought at creation), asked like any spending
        // a metagenic quality from the no-collective picker: into the positive or negative block by its type
        PickFor::Metagenic => {
            for nm in names {
                let key = if rules::data().quality[nm.as_str()]["type"].s() == "Negative" { "negative" } else { "positive" };
                picked(app, PickFor::Quality(key.into()), vec![nm]);
            }
        }
        PickFor::Spells => { for nm in names { if !app.ch["magic"]["spells"].l().iter().any(|x| x.s() == nm) {
            app.ch["magic"]["spells"].push(nm.as_str());
            if career { app.log_raise("Spell", &nm, V::from(""), "Learned on the Magic page", ""); } } } app.st.sp_search.clear(); }
        // an alchemical formula is learned like a spell (Core p.130, p.149): 5 Karma in play
        PickFor::Formulas => { for nm in names { if !app.ch["magic"]["formulas"].l().iter().any(|x| x.s() == nm) {
            app.ch["magic"]["formulas"].push(nm.as_str());
            if career { app.log_raise("Spell", &nm, V::from(""), "Alchemical formula learned on the Magic page", ""); } } } }
        // the mentor spirit (one; a new one clears the skill chosen for the old one's discount)
        PickFor::Mentor => { if let Some(nm) = names.into_iter().next() {
            if app.ch["magic"]["mentor"].py() != nm { app.ch["magic"].set("mentor_choice", ""); }
            app.ch["magic"].set("mentor", nm.as_str());
        } }
        PickFor::Metamagics => { for nm in names { app.ch["magic"]["metamagics"].push(d! {"name" => nm}); } }
        PickFor::Forms => { for nm in names { if !app.ch["magic"]["forms"].l().iter().any(|x| x.s() == nm) {
            app.ch["magic"]["forms"].push(nm.as_str());
            if career { app.log_raise("Complex form", &nm, V::from(""), "Learned on the Magic page", ""); } } } app.st.cf_search.clear(); }
        PickFor::Knowledge => {          // a language suggestion comes in as a Language, anything else as Knowledge
            let langs = rules::language_suggestions();
            for nm in names { let t = if langs.contains(&nm) { "Language" } else { "Knowledge" }; app.ch["knowledge"].push(d! {"name" => nm, "type" => t, "notes" => ""}); }
        }
        PickFor::LifeModules => {
            for nm in names {
                if !app.ch["lifepath"].is_dict() { app.ch.set("lifepath", d! {"modules" => V::list()}); }
                if !app.ch["lifepath"]["modules"].is_list() { app.ch["lifepath"].set("modules", V::list()); }
                app.ch["lifepath"]["modules"].push(d! {"name" => nm, "picks" => V::list(), "quality" => ""});
            }
        }
        PickFor::MartialArts => { for nm in names { app.ch["martial_arts"].push(d! {"style" => nm, "extra" => 0, "names" => ""}); } }
        PickFor::Powers => {
            // a power bought per level that's already there gets a level more instead of a second row (user's request, Dec 2026);
            // one bought for an attribute / skill / … only when a row of it has no detail yet (else a new row, for another one)
            let dt = rules::data();
            for nm in names {
                let mx = dt.power[nm.as_str()]["max"].int();
                let per_detail = power_choices(&nm, 1).is_some();
                let pw = &app.ch["magic"]["powers"];
                let at = if mx > 1 { (0..pw.len()).find(|&k| pw[k]["name"].s() == nm && !(per_detail && pw[k]["detail"].truthy())) } else { None };
                match at {
                    Some(k) => {
                        let lv = n(&app.ch["magic"]["powers"][k]["level"]).int().max(1);
                        if lv < mx { app.ch["magic"]["powers"][k].set("level", lv + 1); app.msg(&format!("{nm}: level {} (a level added)", lv + 1)); }
                        else { app.msg(&format!("{nm} is already at its maximum level ({mx})")); }
                    }
                    None => app.ch["magic"]["powers"].push(d! {"name" => nm, "detail" => "", "level" => ""}),
                }
            }
            app.st.pw_search.clear();
        }
    }
}

// ============================================================================================== Contacts
/// role suggestions for a new contact (any text is fine): common contact roles, A-Z
pub const CONTACT_ROLES: [&str; 30] = ["Arms dealer", "Bartender", "Beat cop", "Bodyguard", "Bounty hunter", "Club owner", "Corporate manager", "Corporate wage slave",
    "Coyote (border smuggler)", "Decker", "Detective", "Doctor", "Fence", "Fixer", "Gang leader", "Journalist", "Lawyer", "Mechanic", "Media producer", "Mercenary",
    "Mr. Johnson", "Organized crime lieutenant", "Rigger", "Security guard", "Shaman", "Smuggler", "Street doc", "Street kid", "Talismonger", "Taxi driver"];
pub(crate) fn contacts(app: &mut App, ui: &mut Ui) {
    if app.st.part == 1 { martial_arts(app, ui); return; }          // the classic interface draws the contacts as cards (part 1: martial arts only)
    let r = app.r.clone();
    let career = app.career();
    ui.heading("Contacts");
    let lpm = crate::lifepath::is_lp(&app.ch);
    if !(lpm && !career) { ui.hint(if career { "Contacts are earned and improved in play. Every contact needs a name, a role, and Connection and Loyalty of at least 1." }
            else { "Spend all Charisma × 6 contact points at creation (Core p.67): Connection + Loyalty = points, neither rating above Charisma. Every contact needs a name, a role, and Connection and Loyalty of at least 1." }); }
    // Life Path (Companion p.31): contacts have types; the modules' contact points pay for them, the rest is Karma
    if lpm && !career {
        ui.hint("Life Path (Companion p.31): the life modules give the contact points, each module's only for contacts of its types (events: upgrades \
                 of any contact; Coming of Age: its one contact). A new contact costs 2 points (Connection and Loyalty 1), each rating point after \
                 that 1; ratings up to 8, not limited by Charisma. What the points don't cover costs 1 Karma per rating point, only up to Charisma. \
                 A contact may have two types. You don't assign the points: the app spends them the best way it can (first where Karma \
                 can't be used: buying a contact, ratings above Charisma), and \"Paid with\" says where each contact's points came from \
                 (hover it for each module's share) and the Karma for the rest; the table below shows what each module's points went to.");
        ui.label(format!("Contact points from the modules: {} · unspent {} · Karma on contacts {}", r["lp_contact_supply"].int(), r["lp_contact_unspent"].int(), num(&r["contact_karma"])));
    }
    let types: Vec<String> = crate::lifepath::contact_types();
    let mut del = None;
    ui.grid(true, |ui| {
        // contact points are a creation budget: the Points column isn't shown in play (user's request, Dec 2026)
        for h in ["Name", "Role", "Type", "Type 2", "Connection", "Loyalty", "Points", "Karma", "Paid with", "Favor points", "Status", ""] {
            if career && (h == "Points" || h == "Karma" || h == "Paid with") { continue; }
            if !career && h == "Favor points" { continue; }          // favors are earned in play (Companion p.172)
            if lpm && h == "Points" { continue; }          // Life Path: Connection + Loyalty, said in the Paid with hover
            if !lpm && (h == "Type" || h == "Type 2" || h == "Karma" || h == "Paid with") { continue; }
            ui.strong(h);
        }
        ui.end_row();
        for i in 0..app.ch["contacts"].len() {
            // the name with Random / Undo like the character's (user's request, Dec 2026; each row its own history)
            ui.horizontal(|ui| {
                text(ui, &mut app.ch["contacts"][i]["name"], "", if lpm { 150.0 } else { 220.0 });
                let hist = app.st.contact_name_hist.entry(i).or_default();
                name_buttons(ui, &mut app.ch["contacts"][i]["name"], hist, "A random name for the contact");
            });
            let c = &mut app.ch["contacts"][i];
            text(ui, &mut c["role"], "Fixer, Street doc…", if lpm { 140.0 } else { 220.0 });
            if lpm {
                let mut ts: Vec<V> = c["types"].l().to_vec();
                while ts.len() < 2 { ts.push(V::from("")); }
                let before = ts.clone();
                let opts = [vec![String::new()], types.clone()].concat();
                for k in 0..2 { combo(ui, ("ctype", i, k), &mut ts[k], &opts, 110.0); }
                if ts != before { c.set("types", V::List(ts.into_iter().filter(|x| x.truthy()).collect())); }
            }
            int(ui, &mut c["connection"], 0, 12, false);
            // 1-12 like Connection (Core p.51); at creation the rules check it against Charisma (p.67), under Life Path against 8
            int(ui, &mut c["loyalty"], 0, 12, false);
            if !career {
                if lpm {
                    let how = r["contacts"][i]["lp_how"].py();
                    ui.label(num(&r["contacts"][i].get_or("lp_karma", V::Int(0)))).tip(&how);
                    // which module's points pay for it, and the Karma for the rest (user's request, Dec 2026)
                    ui.label(if r["contacts"][i]["lp_paid"].truthy() { r["contacts"][i]["lp_paid"].py() } else { rules::DASH.into() }).tip(&how);
                }
                else { ui.label(num(&r["contacts"][i]["points"])); }
            }
            // Favor Points (Sixth World Companion p.172-174; user's request, Dec 2026): earned with Karma or nuyen, spent on favors,
            // or on raising Loyalty (as many points as the new Loyalty)
            if career { favor_cell(app, ui, i); }
            ui.status(r["contacts"][i]["status"].s());
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["contacts"].lm().remove(i); app.st.contact_name_hist.clear(); }          // the rows move: their name histories go
    // Life Path: each module's contact points, what they're for and how many went to contacts (user's request, Dec 2026)
    if lpm && !career && !r["lp_contact_sources"].l().is_empty() {
        ui.group_t("Contact points from the modules", |ui| {
            ui.grid(true, |ui| {
                for h in ["Module", "For contacts of type", "Points", "Used", "Left", "Went to"] { ui.strong(h); }
                ui.end_row();
                for x in r["lp_contact_sources"].l() {
                    ui.label(x["module"].py()); ui.label(x["types"].py()); ui.label(num(&x["points"])); ui.label(num(&x["used"]));
                    if x["left"].int() > 0 { ui.colored(num(&x["left"]), BAD_FG, false); ui.tip_last("Unspent: add or raise a contact of this type"); } else { ui.label(num(&x["left"])); }
                    // the contacts its points paid for
                    let m = x["module"].py();
                    let went: Vec<String> = r["contacts"].l().iter().filter_map(|c| c["lp_from"].l().iter().find(|f| f[0].py() == m)
                        .map(|f| format!("{} {}", if c["name"].truthy() { c["name"].py() } else { "(no name)".into() }, f[1].py()))).collect();
                    ui.label(if went.is_empty() { rules::DASH.to_string() } else { went.join(", ") });
                    ui.end_row();
                }
            });
            ui.hint("Points left over are lost (and fail the Contacts check): add or raise a contact of that module's type. Karma pays only for ratings up to Charisma.");
        });
    }
    ui.horizontal(|ui| {
        if ui.button("Add contact…").clicked() { app.st.dlg_name_hist.clear(); app.dialogs.push(Dlg::Contact { c: d! {"name" => "", "role" => "", "connection" => 1, "loyalty" => 1} }); }
        if !career && !lpm { ui.label(format!("Points used / available: {} / {}", num(&r["contact_pts"]), num(&r["contact_avail"]))); }
        ui.status(chk(&r, 13));
    });
    if career {
        ui.hint("Favor Points (Sixth World Companion p.172-174): buy them with 1 Karma (once a week) or 1,000¥ × Connection; a small favor uses 1, a large one 3, \
                 never more than the contact's Loyalty at a time; raising Loyalty by 1 takes as many points as the new Loyalty. Lower the box when you use a favor.");
    }
}

/// a contact's Favor Points in play (Companion p.172-174): the points, buying one with 1 Karma or 1,000¥ x Connection, and Loyalty + 1
/// for as many points as the new Loyalty
fn favor_cell(app: &mut App, ui: &mut Ui, i: usize) {
    let fp = n(&app.ch["contacts"][i]["favor"]).int();
    let (conn, loy) = (n(&app.ch["contacts"][i]["connection"]).int(), n(&app.ch["contacts"][i]["loyalty"]).int());
    let who = if app.ch["contacts"][i]["name"].truthy() { app.ch["contacts"][i]["name"].py() } else { "a contact".into() };
    let price = 1000 * conn.max(1);
    let (mut buy_k, mut buy_y, mut raise) = (false, false, false);
    ui.horizontal(|ui| {
        int(ui, &mut app.ch["contacts"][i]["favor"], 0, 99, false);
        ui.tip_last(&format!("Favor Points with this contact (Companion p.172): a small favor uses 1, a large one 3; at most {loy} (the Loyalty) at a time."));
        buy_k = ui.button("+1 Karma").tip("Buy a Favor Point with 1 Karma (once a week; Companion p.173): goes on the Karma log").clicked();
        buy_y = ui.button(&format!("+1 {}¥", fmt_fixed(price as f64, 0, true))).tip("Buy a Favor Point with 1,000¥ × Connection (Companion p.173): goes on the nuyen log").clicked();
        raise = ui.button_e(fp >= loy + 1 && loy < 12, "Loyalty +1").tip(&format!("Raise Loyalty to {} for {} Favor Points (Companion p.174)", loy + 1, loy + 1)).clicked();
    });
    if buy_k {
        app.ch["contacts"][i].set("favor", fp + 1);
        log_add(&mut app.ch, Some(d! {"date" => "", "reason" => format!("Favor Point with {who}: Contacts page"), "earned" => "", "type" => "Other",
            "what" => "", "from" => "", "to" => "", "override" => 1, "from_page" => "Contacts"}), None);
    }
    if buy_y {
        app.ch["contacts"][i].set("favor", fp + 1);
        log_add(&mut app.ch, None, Some(d! {"date" => "", "desc" => format!("Favor Point with {who}"), "income" => "", "expense" => price, "from_page" => "Contacts"}));
    }
    if raise {
        app.ch["contacts"][i].set("favor", fp - (loy + 1));
        app.ch["contacts"][i].set("loyalty", loy + 1);
    }
}

// ============================================================================================== Martial Arts
/// the Martial Arts page (its own page since Dec 2026, user's request; it shared the Contacts page before)
pub(crate) fn martial_arts(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    ui.heading("Martial Arts");
    undo_spend(app, ui, "karma");
    ui.hint(&format!("Firing Squad p.97-103, Deadly Arts p.48. A style costs {} Karma including its signature technique; each further technique {} Karma.",
                      dt.data["ma_style_karma"].py(), dt.data["ma_tech_karma"].py()));
    let styles = app.az(&dt.data["martial_arts"].l().iter().map(|m| m["name"].py()).collect::<Vec<_>>());
    let mut del = None;
    ui.grid(true, |ui| {
        for h in ["Style", "Categories", "Signature technique", "Extra techniques", "Technique names", "Karma", ""] { ui.strong(h); }
        ui.end_row();
        let mut ri = 0;
        for i in 0..app.ch["martial_arts"].len() {
            let m = &mut app.ch["martial_arts"][i];
            combo(ui, ("ma", i), &mut m["style"], &styles, 250.0);
            let rm = if m["style"].truthy() { let x = r["martial_arts"][ri].clone(); ri += 1; x } else { V::None };
            ui.label(rm["categories"].py()); ui.label(rm["signature"].py());
            int(ui, &mut m["extra"], 0, 20, false);
            text(ui, &mut m["names"], "", 260.0);
            ui.label(num(&rm["karma"]));
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["martial_arts"].lm().remove(i); }
    ui.horizontal(|ui| {
        // a picker like the other Add buttons (user's request, Dec 2026; it used to add the first style for the row's dropdown)
        if ui.button("Add martial art style…").clicked() {
            let have: Vec<String> = app.ch["martial_arts"].l().iter().map(|m| m["style"].py()).collect();
            let mut rows: Vec<V> = dt.data["martial_arts"].l().iter().filter(|m| !have.contains(&m["name"].py())).cloned().collect();
            rows.sort_by(|a, b| sort_key(&a["name"]).partial_cmp(&sort_key(&b["name"])).unwrap_or(std::cmp::Ordering::Equal));
            app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add martial art styles".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None,
                detail: martial_detail, columns: [("Style", "name"), ("Categories", "categories"), ("Signature technique", "signature"), ("Source", "src")]
                    .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::MartialArts });
        }
        ui.label(format!("Martial arts Karma: {}", num(&r["ma_karma"])));
    });
    // each chosen style's text (from the user's PDF of its book, or where to find it)
    let chosen: Vec<String> = app.ch["martial_arts"].l().iter().map(|m| m["style"].py()).filter(|n| !n.is_empty()).collect();
    for n in chosen {
        if let Some(st) = dt.data["martial_arts"].l().iter().find(|m| m["name"].py() == n) {
            ui.group(|ui| html_label(ui, &format!("<h3>{}</h3>{}", esc(&n), book_html(&st["src"].py(), &st["page"].py(), &n))));
        }
    }
}

// ============================================================================================== Magic & Resonance
pub(crate) fn spell_detail(s: &V) -> String {
    format!("<h3>{}</h3><p>{}{} · Type {} · Range {} · Duration {} · Drain {}{} · {}</p>", s["name"].py(), s["category"].py(),
            if s["subtype"].truthy() { format!(" · {}", s["subtype"].py()) } else { String::new() }, s["type"].py(), s["range"].py(), s["duration"].py(), s["drain"].py(),
            if s["damage"].truthy() { format!(" · Damage {}", s["damage"].py()) } else { String::new() }, s["src"].py())
        + &book_html(&s["src"].py(), &s["page"].py(), &s["name"].py())
}
/// the combat skills, for Improved Ability (Combat skill) (Core p.92-97: the weapon skills; our reading, the power's text
/// doesn't list them)
pub const COMBAT_SKILLS: [&str; 3] = ["Close Combat", "Exotic Weapons", "Firearms"];
/// the elemental damage types (Core p.109-110), for the Elemental powers (Street Wyrd p.79-80)
pub const ELEMENTS: [&str; 4] = ["Chemical", "Cold", "Electricity", "Fire"];
/// the choices for a power bought for one attribute, skill, sense, element or status (user's request, Dec 2026; each from the
/// power's text); None = the power takes no detail (the Detail box is greyed out). `level` = the power's level (Power Throw)
pub fn power_choices(name: &str, level: i64) -> Option<Vec<String>> {
    let v = |xs: &[&str]| -> Vec<String> { xs.iter().map(|x| x.to_string()).collect() };
    let skills = || rules::data().skills.l().iter().map(|x| x["name"].py()).collect::<Vec<String>>();
    const PHYSICAL: [&str; 4] = ["Body", "Agility", "Reaction", "Strength"];
    const MENTAL: [&str; 4] = ["Willpower", "Logic", "Intuition", "Charisma"];
    Some(match name {
        // Core p.156-158
        "Attribute Boost (Attribute)" | "Improved Physical Attribute" => v(&PHYSICAL),
        "Improved Ability (Combat skill)" => skills().into_iter().filter(|x| COMBAT_SKILLS.contains(&x.as_str())).collect(),
        "Improved Ability (Other skill)" => skills().into_iter().filter(|x| !COMBAT_SKILLS.contains(&x.as_str())).collect(),
        "Improved Sense" => v(&["Sight", "Hearing", "Touch", "Taste", "Smell"]),
        // Street Wyrd p.77-83
        "Attribute Boost: Mental" | "Improved Mental Attribute" => v(&MENTAL),
        "Elemental Strike (Element)" | "Elemental Weapon (Element)" => v(&ELEMENTS),
        "Elemental Missile (Element) (Weapon)" => {          // one element and one kind of ranged attack
            let kinds = ["Thrown Weapons", "Projectile Weapons", "Firearms: Automatics", "Firearms: Longarms", "Firearms: Pistols", "Firearms: Rifles",
                         "Firearms: Shotguns", "Exotic Weapons (one specialization)", "Engineering: Gunnery"];
            ELEMENTS.iter().flat_map(|e| kins(e, &kinds)).collect()
        }
        "Power Throw" => {          // each level +1 DV or +2 Attack Rating, chosen when bought
            let l = level.max(1);
            (0..=l).rev().map(|dv| format!("+{dv} DV, +{} AR", 2 * (l - dv))).collect()
        }
        // Smooth Operations p.44 (the social statuses), p.55
        "Pheromone Control" => v(&["Ace in the Hand", "Fish Out of Water", "Follower", "Misdirected", "Smitten", "Suckered"]),
        _ => return None,
    })
}
fn kins(e: &str, kinds: &[&str]) -> Vec<String> { kinds.iter().map(|k| format!("{e} · {k}")).collect() }
pub(crate) fn power_detail(p: &V) -> String {
    let mut extra = String::new();
    if p["battr"].truthy() { extra = format!(" · +{} {} per level", p["bonus"].py(), if p["battr"].s() == "DETAIL" { "chosen attribute".into() } else { p["battr"].py() }); }
    if p["init"].truthy() { extra += &format!(" · +{} initiative die per level", p["init"].py()); }
    let mx = p["max"].int();
    let lv = if mx <= 1 { format!("{} PP · one level only", p["pp"].py()) } else if mx >= rules::NO_MAX { format!("{} PP per level · no maximum level", p["pp"].py()) }
             else { format!("{} PP per level · max level {mx}", p["pp"].py()) };
    format!("<h3>{}</h3><p>{lv}{extra} · {}</p>", p["name"].py(), p["src"].py())
        + &book_html(&p["src"].py(), &p["page"].py(), &p["name"].py())
}
fn knowledge_detail(k: &V) -> String {
    format!("<h3>{}</h3><p>{}</p>", k["name"].py(), if k["kind"].s() == "Language" { "A language: added as Language (Basic). Change the Type to Specialist, Expert or Native Language on the row." }
                                                    else { "A knowledge skill (Core p.99)." })
}
fn martial_detail(m: &V) -> String {
    format!("<h3>{}</h3><p>{} · Signature technique: {} · {}</p>", m["name"].py(), m["categories"].py(), m["signature"].py(), m["src"].py())
}
pub(crate) fn form_detail(f: &V) -> String {
    format!("<h3>{}</h3><p>Fade {} · Duration {} · {}</p>", f["name"].py(), f["fade"].py(), f["duration"].py(), f["src"].py())
        + &book_html(&f["src"].py(), &f["page"].py(), &f["name"].py())
}
fn cell(v: &V) -> String { if v.is_none() { String::new() } else { v.py() } }

/// a Mundane has Magic / Resonance priority E (Core p.62): set it when Mundane is chosen (Priority / Sum-to-Ten; Point
/// Buy and manual entry have no letters). With Priority each letter is used once, so a category that had E gets the
/// magic row's old letter.
/// Choosing Mundane (or Magic priority E): everything magical is removed, giving back what it cost; if there's anything, ask first
/// (user's request, Dec 2026)
fn ask_mundane(app: &mut App, via_priority: bool) {
    let lose = rules::magic_to_remove(&app.ch);
    if lose.is_empty() { go_mundane(app, via_priority); return; }
    app.dialogs.push(Dlg::Ask { title: "Make the character Mundane?".into(),
        text: format!("{} means no magic or resonance. This removes:\n\n{}\n\nWhat they cost is given back (a negative quality's bonus Karma is taken back). Make the character Mundane?",
                      if via_priority { "Magic / Resonance priority E" } else { "Mundane" }, lose.iter().map(|l| format!("• {l}")).collect::<Vec<_>>().join("\n")),
        buttons: vec![("Make Mundane".into(), Act::GoMundane(via_priority)), ("Cancel".into(), Act::Nothing)] });
}

/// choosing another Magic / Resonance type (not Mundane): asks first when the character has something the new type can't have
fn ask_type(app: &mut App, new: &str) {
    let lose = rules::type_plan(&app.ch, new);
    if lose.is_empty() { change_type(app, new); return; }
    app.dialogs.push(Dlg::Ask { title: format!("Change to {new}?"),
        text: format!("{} can't have:\n\n{}\n\nThese are removed, and what they cost is given back (a negative quality's bonus Karma is taken back). Change the Magic / Resonance type?",
                      if new.is_empty() { "No type".to_string() } else { format!("{} {new}", if new.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" }) },
                      lose.iter().map(|l| format!("• {l}")).collect::<Vec<_>>().join("\n")),
        buttons: vec![("Change type".into(), Act::ChangeType(new.to_string())), ("Cancel".into(), Act::Nothing)] });
}
/// a dialog's answer (or nothing to ask): the new type, with what it can't have removed
pub fn change_type(app: &mut App, new: &str) {
    let was = app.ch["magic_type"].py();
    rules::clear_for_type(&mut app.ch, new);
    app.ch.set("magic_type", new);
    // no longer Mundane: the magic priority E no longer fits, so it's blanked to be chosen again
    if was == "Mundane" && app.ch["priorities"]["magic"].s() == "E" && !app.ch["manual"].truthy() && !matches!(app.ch["method"].s(), "Point Buy" | "Life Path") {
        app.ch["priorities"].set("magic", "");
    }
}
/// a dialog's answer (or nothing to ask): Mundane with priority E, and the magic removed
pub fn go_mundane(app: &mut App, via_priority: bool) {
    if via_priority { app.ch["priorities"].set("magic", "E"); } else { magic_priority_e(app); }
    app.ch.set("magic_type", "Mundane");
    rules::clear_magic(&mut app.ch);
}

fn magic_priority_e(app: &mut App) {
    let method = app.ch["method"].s().to_string();
    if app.ch["manual"].truthy() || method == "Point Buy" || method == "Life Path" { return; }
    let old = app.ch["priorities"]["magic"].py();
    if old == "E" { return; }
    if method != "Sum-to-Ten" {
        for (k, _) in rules::PRIO_CATS {
            if k != "magic" && app.ch["priorities"][k].s() == "E" { app.ch["priorities"].set(k, old.as_str()); }
        }
    }
    app.ch["priorities"].set("magic", "E");
}

/// what a Magic / Resonance type can use on the Magic page (rules::type_uses)
pub fn magic_uses(mt: &str) -> (bool, bool, bool, bool, bool) { rules::type_uses(mt) }
pub(crate) fn magic(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    ui.heading("Magic & Resonance");
    undo_spend(app, ui, "karma");
    if career { ui.hint("In play, a new spell, ritual or complex form costs 5 Karma (Core p.69): adding one here puts it on the Karma log and asks first."); }
    // a Mundane has no magic or resonance: everything here is greyed out (user's request Dec 2026)
    let mundane = app.ch["magic_type"].s() == "Mundane";
    // what the type can't use is hidden; anything already entered there stays shown so it can be removed
    let mt = app.ch["magic_type"].py();
    let (u_spells, u_powers, u_forms, u_mystic, u_mentor) = if mundane { (true, true, true, true, true) } else { magic_uses(&mt) };
    let a_mt = format!("{} {mt}", if mt.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" });
    let cant = |what: &str| format!("{a_mt} can't use {what}: remove them.");
    if mundane { ui.hint("Mundane: no magic or resonance, so nothing on this page applies. Choose another Magic / Resonance type on the Identity page to use it."); }
    ui.enabled(!mundane, |ui| {
    ui.side(|ui| { ui.col(|ui| {
        ui.group(|ui| {
            ui.strong("Overview");
            ui.grid(false, |ui| {
                ui.label("Magic / Resonance type"); ui.strong(if app.ch["magic_type"].truthy() { app.ch["magic_type"].py() } else { rules::DASH.into() }); ui.end_row();
                if !app.career() && !crate::lifepath::is_lp(&app.ch) { ui.label("Priority rating (free picks)"); ui.label(num(&r["magic_priority_rating"])); ui.end_row(); }          // creation only (user's request, Dec 2026)
                ui.label("Current rating after Essence"); ui.label(num(&r["magic_after_essence"])); ui.end_row();
                if u_spells || app.ch["magic"]["tradition"].truthy() {
                    ui.label("Tradition (magicians)"); combo(ui, "trad", &mut app.ch["magic"]["tradition"], &[vec![String::new()], strs(&rules::TRADITIONS)].concat(), 260.0); ui.end_row();
                    if !u_spells { ui.label(""); ui.colored(format!("{a_mt} has no tradition: clear it."), BAD_FG, false); ui.end_row(); }
                }
                if u_spells { ui.label("Drain pool (WIL + tradition attr.)"); ui.label(cell(&r["drain_pool"])); ui.end_row(); }
                if u_forms { ui.label("Fading pool (WIL + LOG)"); ui.label(cell(&r["fading_pool"])); ui.end_row(); }
                if u_mentor || app.ch["magic"]["mentor"].truthy() {
                    // chosen in a picker (user's request, Dec 2026: its gifts in columns to compare and sort); an older file's typed
                    // name stays shown (no rules applied) until another is chosen or it's cleared
                    let cur = app.ch["magic"]["mentor"].py();
                    ui.label("Mentor spirit");
                    ui.horizontal(|ui| {
                        if cur.is_empty() { ui.muted("none"); } else { ui.strong(&cur); }
                        if ui.button(if cur.is_empty() { "Choose…" } else { "Change…" }).tip("Pick a mentor spirit from the list, its gifts side by side").clicked() { open_mentor_picker(app); }
                        if !cur.is_empty() && ui.button("Clear").tip("No mentor spirit").clicked() { app.ch["magic"].set("mentor", ""); app.ch["magic"].set("mentor_choice", ""); }
                    });
                    ui.tip_last("Needs the Mentor Spirit quality (10 Karma, Core p.73). Each mentor gives every follower an advantage, plus one for magicians and one for adepts (a mystic adept chooses which, Core p.162), and a drawback.");
                    ui.end_row();
                    if mt == "Mystic Adept" || app.ch["magic"]["mentor_side"].truthy() {
                        ui.label("Mentor's advantage (mystic adept)"); combo(ui, "mentor_side", &mut app.ch["magic"]["mentor_side"], &[vec![String::new()], rules::data().data["mentor_sides"].l().iter().map(|x| x.py()).collect()].concat(), 160.0);
                        ui.tip_last("A mystic adept takes either the magician or the adept advantage of the mentor spirit (Core p.162)."); ui.end_row();
                    }
                    let ms = r["mentor_status"].py();
                    if !ms.is_empty() { ui.label(""); ui.status(&ms); ui.end_row(); }
                    if !u_mentor { ui.label(""); ui.colored(format!("{a_mt} can't have a mentor spirit: clear it."), BAD_FG, false); ui.end_row(); }
                }
                if u_mystic || n(&app.ch["magic"]["mystic_pp"]).truthy() {
                    ui.label("Mystic adept: Magic put into powers"); int(ui, &mut app.ch["magic"]["mystic_pp"], 0, 12, false); ui.end_row();
                    if !u_mystic { ui.label(""); ui.colored("Only a Mystic Adept puts Magic into powers: set it to 0.", BAD_FG, false); ui.end_row(); }
                }
            });
        });
        // the chosen mentor spirit: what it gives and its drawback (mentors.py, our summaries)
        if let Some(m) = rules::mentor_data(app.ch["magic"]["mentor"].s()) {
            ui.group(|ui| {
                ui.strong(format!("Mentor spirit: {} ({} p.{})", m["name"].py(), m["src"].py(), m["page"].py()));
                ui.grid(false, |ui| {
                    let side = app.ch["magic"]["mentor_side"].s().to_string();
                    let split = m["magician"].truthy() || m["adept"].truthy();
                    ui.label(if split { "All followers" } else { "Gifts" }); ui.label(m["all"].py()); ui.end_row();
                    if m["magician"].truthy() { ui.label(if mt == "Mystic Adept" && side == "Magician" { "Magicians (your choice)" } else { "Magicians" }); ui.label(m["magician"].py()); ui.end_row(); }
                    if m["adept"].truthy() { ui.label(if mt == "Mystic Adept" && side == "Adept" { "Adepts (your choice)" } else { "Adepts" }); ui.label(m["adept"].py()); ui.end_row(); }
                    ui.label("Drawback"); ui.label(m["disadvantage"].py()); ui.end_row();
                    // the drawback's test with the character's dice (user's request, Dec 2026)
                    if let Some((a, b, th)) = rules::mentor_drawback_test(m["name"].s()) {
                        let (x, y) = (super::matrix::attr(&app.ch, &r, &a), super::matrix::attr(&app.ch, &r, &b));
                        ui.label("Drawback test");
                        ui.label(format!("{a} + {b}{}: {} dice ({a} {x} + {b} {y})", if th.is_empty() { String::new() } else { format!(" ({th})") }, x + y));
                        ui.end_row();
                    }
                    // a mentor whose advantage is on one of two skills: the choice (Cat, Fire-Bringer)
                    let picks = rules::mentor_picks(m["name"].s());
                    if !picks.is_empty() {
                        ui.label("Skill chosen"); combo(ui, "mentor_choice", &mut app.ch["magic"]["mentor_choice"], &[vec![String::new()], picks].concat(), 160.0);
                        ui.tip_last("The mentor's Edge Boost discount is on one of these skills: choose it when taking the mentor (Core p.163-164)."); ui.end_row();
                    }
                    let gifts = rules::mentor_gifts(&app.ch);
                    if !gifts.is_empty() {
                        ui.label("Applied for you");
                        ui.label(gifts.iter().map(|g| g.text.clone()).collect::<Vec<_>>().join("; ") + ". Shown beside those skills, spells and spirits, on the Actions page and in the side panel.");
                        ui.tip_last("An Edge Boost costs 1 Edge less on these tests. The book gives no minimum; we show at least 1 Edge.");
                        ui.end_row();
                    }
                    if m["free"].is_dict() {
                        let f = &m["free"];
                        let applies = rules::mentor_adept(&app.ch);
                        ui.label("Free adept power");
                        ui.label(format!("{}{}{}: {}", f["power"].py(), if f["count"].int() > 1 { format!(" ×{}", f["count"].py()) } else { String::new() },
                            if f["details"].is_list() { format!(" ({})", f["details"].l().iter().map(|x| x.py()).collect::<Vec<_>>().join(" or ")) } else { String::new() },
                            if applies { format!("take it below; it costs no power points (saves {} PP now)", num(&r["mentor_free_pp"])) } else { "for adepts (a mystic adept who chose the adept advantage)".into() }));
                        ui.end_row();
                    }
                    let know = rules::data().data["mentor_know"][m["name"].s()].int();
                    if know > 0 { ui.label("Knowledge skills"); ui.label(format!("{know} free knowledge skill picks (magic-related), counted on the Skills page while the mentor applies.")); ui.end_row(); }
                });
            });
        }
        });
        ui.col(|ui| {
            // Life Path (Companion p.31): spells / complex forms equal to Magic / Resonance free, more at 5 Karma up to x 2; a mystic
            // adept's power points come from Magic put into powers, and more may be bought at 5 Karma (up to Magic)
            if crate::lifepath::is_lp(&app.ch) && !career {
                ui.group(|ui| {
                    ui.strong("Life Path (Companion p.31)");
                    ui.grid(false, |ui| {
                        if u_spells { ui.label("Free spells (Magic, less Magic put into powers)"); ui.label(num(&r["lp_free_spells"])); ui.end_row(); }
                        if u_forms { ui.label("Free complex forms (Resonance)"); ui.label(num(&r["lp_free_forms"])); ui.end_row(); }
                        if u_mystic || n(&app.ch["magic"]["lp_pp"]).truthy() { ui.label("Power points bought with Karma (5 each)"); int(ui, &mut app.ch["magic"]["lp_pp"], 0, 12, false); ui.end_row(); }
                        ui.label("Karma on spells / forms / power points"); ui.label(num(&r["magic_karma"])); ui.end_row();
                    });
                    ui.hint("More spells or complex forms than the free ones cost 5 Karma each, up to Magic / Resonance × 2.");
                });
            }
            if app.ch["method"].s() == "Point Buy" && !career {
                ui.group(|ui| {
                    ui.strong("Point Buy only (Companion p.29)");
                    ui.grid(false, |ui| {
                        if u_powers || n(&app.ch["magic"]["pb_pp"]).truthy() { ui.label("Power points bought (4 CP each; 8 for mystic adepts)"); int(ui, &mut app.ch["magic"]["pb_pp"], 0, 12, false); ui.end_row(); }
                        if u_spells || u_forms || n(&app.ch["magic"]["pb_picks"]).truthy() { ui.label("Spells / complex forms bought with CP (2 CP each)"); int(ui, &mut app.ch["magic"]["pb_picks"], 0, 40, false); ui.end_row(); }
                        ui.label("CP spent here"); ui.label(num(&r["magic_cp"])); ui.end_row();
                        ui.label("Spells / forms paid with Karma (5 each)"); ui.label(num(&r["magic_karma"])); ui.end_row();
                    });
                });
            }
            if !career { ui.group(|ui| {
                ui.strong("Limits");
                ui.grid(false, |ui| {
                    ui.label(""); ui.strong("Allowed"); ui.strong("Chosen"); ui.end_row();
                    for (label, a, c, u) in [("Spells / rituals", "spells_allowed", "spells_chosen", u_spells), ("Power points (adepts)", "pp_allowed", "pp_used", u_powers), ("Complex forms", "forms_allowed", "forms_chosen", u_forms)] {
                        if !u && !n(&r[c]).truthy() { continue; }
                        ui.label(label); ui.label(num_p(&r[a], Some(2))); ui.label(num_p(&r[c], Some(2))); ui.end_row();
                    }
                });
                ui.status(r["magic_status"].s());
                ui.label("Priority / Sum-to-Ten: spells & forms are free picks (Magic x 2), no Karma buys (p.69).");
                ui.label("Point Buy: none free; 2 CP or 5 Karma each.");
            }); }
        });
    });
    if app.st.m_head { return; }          // the classic interface draws the lists itself
    // spells
    let search_row = |ui: &mut Ui, title: &str, s: &mut String, ph: &str| { ui.horizontal(|ui| { ui.strong(title); ui.text_s(s, ph, 340.0); }); };
    let words = |s: &str| s.to_lowercase().split_whitespace().map(String::from).collect::<Vec<_>>();
    let (has_spells, has_powers, has_forms) = (!app.ch["magic"]["spells"].l().is_empty(), !app.ch["magic"]["powers"].l().is_empty(), !app.ch["magic"]["forms"].l().is_empty());
    if u_spells || has_spells {
    search_row(ui, "Spells", &mut app.st.sp_search, "Search your spells (name, category, type, range, damage, book)…");
    if !u_spells { ui.colored(cant("spells"), BAD_FG, false); }
    let sw = words(&app.st.sp_search);
    let mut del = None;
    ui.grid(true, |ui| {
        for h in ["Spell", "Category", "Subtype", "Type", "Range", "Duration", "Drain", "Damage", "Source", "Mentor spirit", ""] { ui.strong(h); }
        ui.end_row();
        for (i, nm) in app.ch["magic"]["spells"].l().iter().enumerate() {
            let s = dt.spell.get_or(nm.s(), V::dict());
            let cells: Vec<String> = ["category", "subtype", "type", "range", "duration", "drain", "damage", "src"].iter().map(|k| cell(&s.get_or(k, V::from("?")))).collect();
            if !sw.iter().all(|w| format!("{} {}", nm.py(), cells.join(" ")).to_lowercase().contains(w)) { continue; }
            ui.strong(nm.py());
            for c in &cells { ui.label(c); }
            ui.label(rules::mentor_notes(&app.ch, "spell", s["category"].s()).join(", "));          // its Edge Boost discount / dice (user's request, Dec 2026)
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["magic"]["spells"].lm().remove(i); }
    if u_spells && ui.button("Add spells…").clicked() {
        let have: Vec<String> = app.ch["magic"]["spells"].l().iter().map(|x| x.py()).collect();
        let rows = dt.data["spells"].l().iter().filter(|s| !have.contains(&s["name"].py())).cloned().collect();
        app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add spells".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None, detail: spell_detail,
            columns: [("Spell", "name"), ("Category", "category"), ("Type", "type"), ("Range", "range"), ("Duration", "duration"), ("Drain", "drain"), ("Source", "src")]
                .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::Spells });
    }
    ui.hint("Rituals (category Ritual: keywords and threshold) are learned like spells and count with them (Core p.143).");
    alchemy(app, ui, u_spells);
    }
    // adept powers
    if u_powers || has_powers {
    search_row(ui, "Adept powers", &mut app.st.pw_search, "Search your adept powers (name, detail, bonus attribute, book)…");
    if !u_powers { ui.colored(cant("adept powers"), BAD_FG, false); }
    let pw = words(&app.st.pw_search);
    let mut del = None;
    ui.grid(true, |ui| {
        for h in ["Power", "Detail (skill / attribute)", "Level", "PP per level", "PP total", "Bonus attribute", "Bonus", "Init dice", "Status", ""] { ui.strong(h); }
        ui.end_row();
        // A-Z by name (user's request, Dec 2026); the stored order (and the rules' rows, by index) stay as they are
        let mut order: Vec<usize> = (0..app.ch["magic"]["powers"].len()).collect();
        order.sort_by(|&a, &b| sort_key(&app.ch["magic"]["powers"][a]["name"]).partial_cmp(&sort_key(&app.ch["magic"]["powers"][b]["name"])).unwrap_or(std::cmp::Ordering::Equal));
        for i in order {
            let p = app.ch["magic"]["powers"][i].clone();
            let d_ = dt.power[p["name"].s()].clone();
            if !pw.iter().all(|w| format!("{} {} {} {}", p["name"].py(), p["detail"].py(), d_["battr"].py(), d_["src"].py()).to_lowercase().contains(w)) { continue; }
            ui.strong(p["name"].py());
            // a list where the power is bought for something (power_choices); greyed out where nothing goes here (a stray detail from an
            // older file stays editable so it can be cleared)
            if let Some(opts) = power_choices(p["name"].s(), n(&p["level"]).int()) {
                let mut opts = [vec![String::new()], opts].concat();
                if p["detail"].truthy() && !opts.contains(&p["detail"].py()) { opts.push(p["detail"].py()); }
                combo(ui, ("pwd", i), &mut app.ch["magic"]["powers"][i]["detail"], &opts, 230.0);
            } else {
                let stray = p["detail"].truthy();
                ui.enabled(stray, |ui| { text(ui, &mut app.ch["magic"]["powers"][i]["detail"], "", 230.0); });
                ui.tip_last(if stray { "This power isn't bought for anything: clear this" } else { "This power isn't bought for a skill, attribute or anything else" });
            }
            // a level box only for a power bought per level, up to its stated maximum (none stated: power points are the limit; user's
            // request, Dec 2026); a single-level power shows "—" (a stray level from an older file stays editable so it can be cleared)
            let mx = if d_.is_dict() { d_["max"].int() } else { 1 };
            if mx > 1 || n(&p["level"]) > 1 {
                let mut v = app.ch["magic"]["powers"][i]["level"].clone();
                if int(ui, &mut v, 0, mx.max(1).max(n(&p["level"]).int()), true) { app.ch["magic"]["powers"][i]["level"] = if v.int() != 0 { v } else { V::from("") }; }
                ui.tip_last(&if mx >= rules::NO_MAX { "Levels: no maximum in the book (power points are the limit)".to_string() } else { format!("Levels: at most {mx}") });
            } else { ui.label(rules::DASH).tip("One level only: this power isn't bought per level"); }
            let rp = &r["powers"][i];
            ui.label(num_p(&rp["pp_level"], Some(2))); ui.label(num_p(&rp["pp"], Some(2))); ui.label(rp["battr"].py());
            ui.label(if rp["battr"].truthy() { num(&rp["bonus"]) } else { String::new() });
            ui.label(if rp["init"].truthy() { num(&rp["init"]) } else { String::new() });
            ui.status(rp["status"].s());
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["magic"]["powers"].lm().remove(i); }
    if u_powers && ui.button("Add adept powers…").clicked() {
        let mut rows: Vec<V> = dt.data["powers"].l().iter().map(|p| {          // A-Z (user's request, Dec 2026); "no max" / "—" for the level limit
            let mut p = p.clone();
            let mx = p["max"].int();
            p.set("max_shown", if mx >= rules::NO_MAX { "no max".to_string() } else if mx <= 1 { rules::DASH.to_string() } else { mx.to_string() });
            p
        }).collect();
        rows.sort_by(|a, b| sort_key(&a["name"]).partial_cmp(&sort_key(&b["name"])).unwrap_or(std::cmp::Ordering::Equal));
        app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add adept powers".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None,
            detail: power_detail, columns: [("Power", "name"), ("PP (per level)", "pp"), ("Max level", "max_shown"), ("Source", "src")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
            target: PickFor::Powers });
    }
    }
    // complex forms
    if u_forms || has_forms {
    search_row(ui, "Complex forms", &mut app.st.cf_search, "Search your complex forms (name, fade, duration, book)…");
    if !u_forms { ui.colored(cant("complex forms"), BAD_FG, false); }
    let cw = words(&app.st.cf_search);
    let mut del = None;
    ui.grid(true, |ui| {
        for h in ["Complex form", "Fade value", "Duration", "Source", ""] { ui.strong(h); }
        ui.end_row();
        for (i, nm) in app.ch["magic"]["forms"].l().iter().enumerate() {
            let f = dt.form.get_or(nm.s(), V::dict());
            let cells: Vec<String> = ["fade", "duration", "src"].iter().map(|k| cell(&f.get_or(k, V::from("?")))).collect();
            if !cw.iter().all(|w| format!("{} {}", nm.py(), cells.join(" ")).to_lowercase().contains(w)) { continue; }
            ui.strong(nm.py());
            for c in &cells { ui.label(c); }
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["magic"]["forms"].lm().remove(i); }
    if u_forms && ui.button("Add complex forms…").clicked() {
        let have: Vec<String> = app.ch["magic"]["forms"].l().iter().map(|x| x.py()).collect();
        let rows = dt.data["forms"].l().iter().filter(|f| !have.contains(&f["name"].py())).cloned().collect();
        app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add complex forms".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None, detail: form_detail,
            columns: [("Complex form", "name"), ("Fade", "fade"), ("Duration", "duration"), ("Source", "src")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
            target: PickFor::Forms });
    }
    }
    // initiation / submersion grade, metamagics, and an adept's grades taken as power points (user's request, Dec 2026: on the Magic page)
    grade_entries(app, ui, "initiation");
    metamagics(app, ui);
    super::spirits::section(app, ui);          // spirits and sprites in play (user's request, Dec 2026)
    });
}

/// the Transhumanism page (user's request, Dec 2026: its own page, moved from Advanced options; hidden for anyone with a Magic /
/// Resonance type other than Mundane: App::page_shown)
pub(crate) fn transhumanism(app: &mut App, ui: &mut Ui) {
    ui.heading("Transhumanism");
    undo_spend(app, ui, "karma");
    ui.hint("An optional rule for mundanes (Sixth World Companion p.146): each grade opens an Essence hole that augmentations fill first, \
             so they cost less of your Essence. Your game master decides whether it's used.");
    grade_entries(app, ui, "transhuman");
}

/// whether the character's Magic / Resonance type can have a skill at all (the Skills page hides the others; user's request, Dec 2026)
pub(super) fn skill_possible(app: &App, r: &V, nm: &str) -> bool {
    let mt = app.ch["magic_type"].s();
    if mt.is_empty() { return true; }
    let req = rules::data().skill[nm]["req"].s();
    match req {
        "MAG" => {
            if !["Full Magician", "Aspected Magician", "Mystic Adept"].contains(&mt) { return false; }
            if mt == "Mystic Adept" && rules::gm_on(&app.ch, "alt_mystic_adept") && (nm == "Conjuring" || nm == "Enchanting") { return false; }
            // an aspected magician: once one of the three has ranks, the other two are out
            !(mt == "Aspected Magician" && rules::ASPECT_SKILLS.iter().any(|a| *a != nm && r["skills"][*a]["rank"] > 0))
        }
        "AST" => match mt {
            "Full Magician" | "Aspected Magician" => true,
            "Adept" | "Mystic Adept" => app.ch["magic"]["powers"].l().iter().any(|p| p["name"].s() == "Astral Perception"),
            "Mundane" => rules::mundane_allows(&app.ch).1,
            _ => false,
        },
        "RES" => mt == "Technomancer",
        _ => true,
    }
}

/// the grade entries (user's request, Dec 2026): Transhumanism on Advanced options; Initiation / Submersion on the Magic page (moved there
/// from Advanced options). Initiation and submersion are two entries, both kept in the one stored grade ("initiation"): only the one the
/// character can use is shown (Awakened initiate, technomancers submerge); a Mundane sees neither; with no Magic / Resonance type chosen
/// yet both are shown greyed out
fn grade_entries(app: &mut App, ui: &mut Ui, which: &str) {
    let mt = app.ch["magic_type"].py();
    let (mundane, techno, untyped) = (mt == "Mundane", mt == "Technomancer", mt.is_empty() || mt == "None");
    let r = app.r.clone();
    let career = app.career();
    let entries = [("transhuman", "Transhumanism (optional rule, Companion p.146; mundanes only)", "Transhumanism", true, true),
                   ("initiation", "Initiation (Core p.70, p.195; the Awakened)", "Initiation", !mundane && !techno, !untyped),
                   ("initiation", "Submersion (Core p.70, p.195; technomancers)", "Submersion", !mundane && (techno || untyped), !untyped)];
    for (key, title, kind, show, open) in entries {
        if !show || key != which { continue; }
        let hi = if key == "transhuman" { rules::TH_MAX } else { 12 };
        ui.group(|ui| {
            ui.strong(title);
            if !open { ui.hint("Choose a Magic / Resonance type on the Identity page first."); }
            ui.enabled(open, |ui| ui.horizontal(|ui| {
                ui.label(match kind { "Transhumanism" => "Transhuman grade", "Submersion" => "Submersion grade", _ => "Initiate grade" });
                if career {          // the current grade; only up, as far as the Karma pays for (10 + grade each), on the Karma log
                    let (cur, top, tip) = rules::career_grade_limits(&app.ch, &r, key);
                    if let Some(v) = int_value(ui, cur.int(), cur.int(), top.int(), &tip) {
                        app.log_raise(kind, "", V::Int(v), if key == "transhuman" { "Raised on the Transhumanism page" } else { "Raised on the Magic page" }, "");
                    }
                } else { int(ui, &mut app.ch[key], 0, hi, false); }
            }));
            if key == "transhuman" {
                let el = ess(&r["th_ess_lost"]);
                if career { ui.label(format!("Essence hole {} · Essence lost {}", num(&r["th_hole"]), if el.is_empty() { "0".into() } else { el })); }
                else { ui.label(format!("Cost / Essence hole / lost: {} Karma · hole {} · Essence lost {}", num(&r["th_cost"]), num(&r["th_hole"]), if el.is_empty() { "0".into() } else { el })); }
                ui.horizontal(|ui| { ui.label("Status"); ui.status(r["th_status"].s()); });
                ui.hint("Grade g costs 10 + g Karma (1 = 11, 2 = 23 total, 3 = 36 total). Each grade adds 1.0 to an Essence hole; augmentation Essence is paid from the \
                          hole first. Leave at 0 if your GM doesn't use the rule.");
            } else {
                if !career && open { ui.label(format!("Karma cost: {} Karma", num(&r["init_cost"]))); }
                if open { ui.horizontal(|ui| { ui.label("Status"); ui.status(r["init_status"].s()); }); }
                ui.hint(if kind == "Submersion" { "Grade g costs 10 + g Karma: grade 1 = 11, grade 2 = 23 total. Each grade raises the Resonance maximum by 1 and brings an echo." }
                        else { "Grade g costs 10 + g Karma: grade 1 = 11, grade 2 = 23 total. Each grade raises the Magic maximum by 1 and brings a metamagic (or for an adept or mystic adept a power point): choose them below." });
            }
        });
    }
}

/// the Magic page's initiation section: grade, grades taken as power points (adepts / mystic adepts, Core p.168), metamagics (one per grade,
/// Core p.166); for the Awakened, or while something is entered
fn metamagics(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    let mt = app.ch["magic_type"].py();
    let tm = mt == "Technomancer";          // echoes: one per submersion grade (Core p.195), in the same list
    let awakened = !(mt.is_empty() || mt == "Mundane");          // the Awakened, or a technomancer (echoes)
    let adeptish = mt == "Adept" || mt == "Mystic Adept";
    let has = !app.ch["magic"]["metamagics"].l().is_empty() || n(&app.ch["init_pp"]).truthy();
    if !awakened && !has { return; }
    let (what, whats) = if tm { ("echo", "echoes") } else { ("metamagic", "metamagics") };
    let grade = if career { n(&r["career"]["initiation"]).int() } else { n(&app.ch["initiation"]).int() };
    let ipp = n(&app.ch["init_pp"]).int();
    ui.strong(if tm { "Submersion: echoes" } else { "Initiation: metamagics" });
    if !awakened { ui.colored(format!("{} can't learn metamagics: remove them.", if mt.is_empty() { "A character without a Magic type".to_string() } else { format!("A {mt}") }), BAD_FG, false); }
    let allowed = (grade - if adeptish { ipp } else { 0 }).max(0);
    ui.horizontal(|ui| {
        ui.label(format!("{} grade {grade}", if tm { "Submersion" } else { "Initiate" }));
        ui.tip_last(if tm { "Bought above (10 + new grade Karma each). Each grade raises the Resonance maximum by 1 and brings one echo (Core p.195)." }
            else { "Bought above (10 + new grade Karma each). Each grade brings one metamagic, or for an adept or mystic adept a power point instead (Core p.166-168)." });
        if adeptish || ipp != 0 {
            ui.label("· Grades taken as power points");
            let mut v = app.ch["init_pp"].clone();
            if int(ui, &mut v, 0, grade.max(ipp), false) { app.ch.set("init_pp", v); }
            ui.tip_last("Instead of a metamagic, an adept or mystic adept may take a power point at each grade (Core p.168). Each adds a power point above.");
        }
        let used = app.ch["magic"]["metamagics"].l().len() as i64;
        ui.label(format!("· {} {used} of {allowed}", if tm { "Echoes" } else { "Metamagics" }));
    });
    if !adeptish && ipp != 0 { ui.status("Power points: adepts and mystic adepts only"); }
    let mut del = None;
    let rows = r["metamagics"].l().to_vec();
    ui.grid(true, |ui| {
        for h in [if tm { "Echo" } else { "Metamagic" }, "Who may learn it", "Source", "Status", ""] { ui.strong(h); }
        ui.end_row();
        for (i, m) in rows.iter().enumerate() {
            let d_ = rules::metamagic(m["name"].s());
            ui.strong(m["name"].py());
            if let Some(d_) = &d_ {
                let needs = rules::data().data["metamagic_needs"][m["name"].s()].l().iter().map(|x| x.py()).collect::<Vec<_>>();
                ui.tip_last(&format!("{}{}{}", d_["text"].py(), if d_["multi"].truthy() { " May be learned again." } else { "" },
                    if needs.is_empty() { String::new() } else { format!(" Needs {} first.", needs.join(" and ")) }));
            }
            ui.label(d_.as_ref().map(|d| who_label(d["who"].s())).unwrap_or("?"));
            ui.label(m["src"].py());
            // in play the grade rises, so the count is checked here (the rules check it at creation)
            let st = if career && m["status"].s() == "OK" && i as i64 >= allowed { format!("More {whats} than grades allow") } else { m["status"].py() };
            ui.status(&st);
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = del { app.ch["magic"]["metamagics"].lm().remove(i); }
    if awakened && ui.button(if tm { "Add echo…" } else { "Add metamagic…" }).clicked() {
        let have: Vec<String> = app.ch["magic"]["metamagics"].l().iter().map(|m| m["name"].py()).collect();
        let rows: Vec<V> = dt.data["metamagics"].l().iter()
            .filter(|m| (m["multi"].truthy() || !have.contains(&m["name"].py())) && rules::metamagic_unmet(m, &mt).is_none())
            .map(|m| { let mut m = m.clone(); m.set("who_shown", who_label(m["who"].s())); m.set("src_shown", format!("{} p.{}", m["src"].py(), m["page"].py())); m })
            .collect();
        let mut rows = rows;
        rows.sort_by(|a, b| sort_key(&a["name"]).partial_cmp(&sort_key(&b["name"])).unwrap_or(std::cmp::Ordering::Equal));
        app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: format!("Add {what}"), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None, detail: metamagic_detail,
            columns: [(if tm { "Echo" } else { "Metamagic" }, "name"), ("Who may learn it", "who_shown"), ("Source", "src_shown")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() },
            target: PickFor::Metamagics });
    }
    ui.hint(if tm { "One echo per submersion grade (Core p.195); each can be learned once unless noted, some need others first (Hack & Slash p.67-69)." }
        else { "One metamagic per initiate grade (Core p.166); each can be learned once unless noted. Only those your Magic type can learn are offered." });
}
fn who_label(who: &str) -> &'static str { match who { "adept" => "Adepts", "magician" => "Magicians", "technomancer" => "Technomancers (echo)", _ => "Any initiate" } }

pub const TRIGGERS: [&str; 3] = ["Command", "Contact", "Time"];          // Core p.150
/// alchemical formulas (learned like spells, counted with them) and the preparations made from them (in play; Core p.149-151;
/// user's request, Dec 2026; app only)
fn alchemy(app: &mut App, ui: &mut Ui, can: bool) {
    let dt = rules::data();
    let career = app.career();
    let have = app.ch["magic"]["formulas"].l().to_vec();
    if !can && have.is_empty() && app.ch["magic"]["preparations"].l().is_empty() { return; }
    ui.strong("Alchemical formulas");
    let mut del = None;
    if !have.is_empty() {
        ui.grid(true, |ui| {
            for h in ["Formula (spell)", "Category", "Type", "Drain", "Source", "Mentor spirit (preparations)", ""] { ui.strong(h); }
            ui.end_row();
            for (i, nm) in have.iter().enumerate() {
                let s = dt.spell.get_or(nm.s(), V::dict());
                ui.strong(nm.py());
                for k in ["category", "type", "drain", "src"] { ui.label(cell(&s.get_or(k, V::from("?")))); }
                ui.label(rules::mentor_notes(&app.ch, "spell", s["category"].s()).join(", "));
                if ui.button(X).tip("Remove").clicked() { del = Some(i); }
                ui.end_row();
            }
        });
    }
    if let Some(i) = del { app.ch["magic"]["formulas"].lm().remove(i); }
    if can && ui.button("Add alchemical formulas…").clicked() {
        let hv: Vec<String> = have.iter().map(|x| x.py()).collect();
        let rows = dt.data["spells"].l().iter().filter(|s| s["category"].s() != "Ritual" && !hv.contains(&s["name"].py())).cloned().collect();
        app.dialogs.push(Dlg::Picker { picker: Picker { hide_bad: false, widths: vec![], title: "Add alchemical formulas".into(), rows, multi: true, search: String::new(), selected: vec![], sort: None, custom: vec![], by: None, filter: None, detail: spell_detail,
            columns: [("Spell", "name"), ("Category", "category"), ("Type", "type"), ("Drain", "drain"), ("Source", "src")]
                .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }, target: PickFor::Formulas });
    }
    ui.hint(&format!("A formula is the spell learned for alchemy (Core p.149): {}. It counts with your spells.",
        if career { "in play it costs 5 Karma on the Karma log" } else { "at creation it takes one of the free spell picks" }));
    // preparations made (in play): spell, Potency, trigger, notes
    let preps = app.ch["magic"]["preparations"].l().to_vec();
    if !career && preps.is_empty() { return; }
    ui.strong("Alchemical preparations made");
    let mut del = None;
    let opts: Vec<String> = [vec![String::new()], have.iter().map(|x| x.py()).collect()].concat();
    if !preps.is_empty() {
        ui.grid(true, |ui| {
            for h in ["Formula", "Potency", "Trigger", "Full power for", "Notes (made when, object, …)", ""] { ui.strong(h); }
            ui.end_row();
            for i in 0..preps.len() {
                let mut o = opts.clone();
                let cur = app.ch["magic"]["preparations"][i]["spell"].py();
                if !cur.is_empty() && !o.contains(&cur) { o.push(cur); }
                combo(ui, &format!("prep_s{i}"), &mut app.ch["magic"]["preparations"][i]["spell"], &o, 200.0);
                int(ui, &mut app.ch["magic"]["preparations"][i]["potency"], 0, 30, false);
                ui.tip_last("Net hits on the Alchemy test (Core p.150).");
                combo(ui, &format!("prep_t{i}"), &mut app.ch["magic"]["preparations"][i]["trigger"], &[vec![String::new()], strs(&TRIGGERS)].concat(), 110.0);
                ui.tip_last("Command: the maker sets it off by will (+2 Drain; the only trigger for Health spells). Contact: goes off when touched (+1 Drain). Time: goes off after a set number of hours, at most its Potency (+2 Drain). Core p.150.");
                let pot = n(&app.ch["magic"]["preparations"][i]["potency"]).int();
                ui.label(if pot > 0 { format!("{} hours", pot * 2) } else { rules::DASH.into() });
                ui.tip_last("Full power for Potency × 2 hours; then Potency drops 1 every (current Potency × 2) hours until it fizzles at 0 (Core p.150).");
                text(ui, &mut app.ch["magic"]["preparations"][i]["notes"], "", 240.0);
                if ui.button(X).tip("Used up or fizzled: remove").clicked() { del = Some(i); }
                ui.end_row();
            }
        });
    }
    if let Some(i) = del { app.ch["magic"]["preparations"].lm().remove(i); }
    if career && !have.is_empty() && ui.button("Add preparation").tip("Note a preparation made with the Alchemy test (Core p.150). Making one costs no Karma.").clicked() {
        app.ch["magic"]["preparations"].push(d! {"spell" => have[0].clone(), "potency" => 1, "trigger" => "", "notes" => ""});
    }
}
fn metamagic_detail(m: &V) -> String {
    format!("<h3>{}</h3><p>{}{}</p><p>{} · {} p.{}</p>", m["name"].py(), m["text"].py(), if m["multi"].truthy() { " May be learned again." } else { "" },
            who_label(m["who"].s()), m["src"].py(), m["page"].py())
}

// ============================================================================================== Lifestyle
/// write the lifestyles back: ch["lifestyles"], with the one in use (the first unless another is marked) mirrored into
/// ch["lifestyle"] / ch["months"] (older readers, the spreadsheet's single lifestyle)
pub fn set_lifestyles(ch: &mut V, ls: Vec<V>) {
    let (name, months) = ls.get(rules::lifestyle_in_use(&ls)).map(|l| (l["name"].clone(), l["months"].clone())).unwrap_or((V::from(""), V::Int(0)));
    ch.set("lifestyles", V::List(ls));
    ch.set("lifestyle", name);
    ch.set("months", months);
}
fn pysum_v(v: Vec<V>) -> V { v.into_iter().fold(V::Int(0), |a, b| &a + &rules::n(&b)) }
/// the Lifestyle page (user's request, Dec 2026: its own page, several lifestyles, a location each; it was a line on the Gear page)
pub(crate) fn lifestyle_page(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    ui.heading("Lifestyle");
    undo_spend(app, ui, "nuyen");
    ui.hint(if career { "Each lifestyle costs its monthly price for every month prepaid. Mark the one you're living in now with In use (it sets the healing modifier)." }
            else { "Each lifestyle costs its monthly price for every month prepaid; at creation prepay at least 1 month of each (Core p.68 suggests spending leftover nuyen                     on it). Mark the one you're living in now with In use (it sets the healing modifier). Several are fine: a safehouse, a place in another city…" });
    let lifes = app.az(&[vec![String::new()], dt.data["lifestyles"].l().iter().map(|l| l["name"].py()).collect()].concat());
    let mut ls = rules::lifestyles(&app.ch);
    let before = ls.clone();
    let mut del = None;
    let in_use = rules::lifestyle_in_use(&ls);
    let mut pick = None;
    ui.grid(true, |ui| {
        for h in ["In use", "Lifestyle", "Months prepaid", "Location", "Per month", "Total", ""] { ui.strong(h); }
        ui.end_row();
        for (i, l) in ls.iter_mut().enumerate() {
            if !l.is_dict() { *l = V::dict(); }
            // the lifestyle in use now (user's request, Dec 2026): one at a time
            let mut cur = i == in_use;
            if ui.radio(&mut cur, true, "") { pick = Some(i); }
            ui.tip_last("The lifestyle you're living in now (it sets the healing modifier)");
            let mut v = l["name"].clone(); if combo_edit(ui, ("ls", i), &mut v, &lifes, 240.0) { l.set("name", v); }
            let mut v = n(&l["months"]); if int(ui, &mut v, 0, 120, false) { l.set("months", v); }
            let mut v = l["location"].clone(); if text(ui, &mut v, "city / district / address", 260.0) { l.set("location", v); }
            let rl = &r["lifestyles"][i];
            ui.label(money(&rl["monthly"])); ui.label(money(&rl["total"]));
            if ui.button(X).tip("Remove").clicked() { del = Some(i); }
            ui.end_row();
        }
    });
    if let Some(i) = pick { for (k, l) in ls.iter_mut().enumerate() { if k == i { l.set("current", true); } else if l.has("current") { l.remove_key("current"); } } }
    if let Some(i) = del { ls.remove(i); }
    ui.horizontal(|ui| {
        if ui.button("Add lifestyle").clicked() { ls.push(d! {"name" => "", "months" => if career { 0 } else { 1 }, "location" => ""}); }
        // pay one more month of every lifestyle (user's request, Dec 2026): at creation the months count in the creation nuyen; in play
        // the rent goes on the nuyen log as an expense (asked like any spending)
        let monthly: V = pysum_v(r["lifestyles"].l().iter().map(|l| l["monthly"].clone()).collect());
        let named = ls.iter().filter(|l| l["name"].truthy()).count();
        if ui.button_e(named > 0, "Pay a month for all").tip(&format!("Add one month to every lifestyle: {} in all", money(&monthly))).clicked() {
            for l in ls.iter_mut().filter(|l| l["name"].truthy()) { let m = n(&l["months"]) + 1; l.set("months", m); }
            if career {
                let names: Vec<String> = ls.iter().filter(|l| l["name"].truthy()).map(|l| l["name"].py()).collect();
                log_add(&mut app.ch, None, Some(d! {"date" => "", "desc" => format!("Lifestyle: a month of {}", names.join(", ")), "income" => "",
                                                     "expense" => monthly.clone(), "from_page" => "Lifestyle"}));
            }
        }
        ui.label(format!("Lifestyles in all: {}", money(&r["nuyen"]["lifestyle"])));
        if !career { ui.status(chk(&r, 22)); }          // at least 1 month of each at creation
    });
    if ls != before { set_lifestyles(&mut app.ch, ls); }
    if !career { ui.label(format!("Nuyen available {} · remaining {}", money(&(&r["nuyen"]["resources"] + &r["nuyen"]["from_karma"])), money(&r["nuyen"]["remaining"]))); }
    else { ui.label(format!("Nuyen balance {}", money(&r["career"]["nuyen"]["balance"]))); }
}

// ============================================================================================== Gear
pub(crate) const TAB_ORDER: [&str; 13] = ["Armor", "Weapons", "Ware", "Commlinks", "Cyberdecks", "Software", "Electronics", "ID", "Tools", "Misc", "Drugs", "Magical", "Vehicles"];
/// the Gear page's tables of your gear (the user's choice, Nov 2026)
pub(crate) const GEAR_GROUPS: [&str; 16] = ["Cyberlimbs", "Cyberware", "Bioware", "Geneware", "Weapons", "Armor", "Commlinks", "Cyberdecks", "Software",
                                  "Electronics", "ID", "Tools", "Drugs", "Magical", "Vehicles", "Other gear"];
/// the tables in the user's order (titles from the settings; unknown ones dropped, missing ones added in the default order)
pub(crate) fn gear_order(saved: &[String]) -> Vec<usize> {
    let mut o: Vec<usize> = vec![];
    for k in saved.iter().filter_map(|t| GEAR_GROUPS.iter().position(|g| g == t)).chain(0..GEAR_GROUPS.len()) { if !o.contains(&k) { o.push(k); } }
    o
}
pub(crate) fn gear_group(area: &str) -> usize {
    match area {
        "Cyberlimbs" => 0, "Cyberware" | "Cyber Eyeware" | "Cyber Earware" => 1, "Bioware" => 2, "Geneware" => 3,
        // the other tabs by name (Weapons, Armor, Commlinks ... Vehicles); Misc and Nanotech: Other gear
        _ => { let t = area_tab(area); GEAR_GROUPS[4..15].iter().position(|g| *g == t).map(|k| k + 4).unwrap_or(15) }
    }
}
pub(crate) fn area_tab(area: &str) -> String { let t = &rules::data().area_tab[area]; if t.is_none() { "Misc".into() } else { t.py() } }
pub(crate) fn type_match(area: &str, typ: &str) -> bool {
    if typ.is_empty() { return true; }
    let (kind, name) = typ.split_once(':').unwrap_or(("", ""));
    if kind == "area" { area == name } else { area_tab(area) == name }
}
pub(crate) fn gear_detail(g: &V) -> String {
    if !g.is_dict() { return String::new(); }
    let mut bits = vec![format!("<b>{}</b> / {} · area {}", g["cat"].py(), g["sub"].py(), g["area"].py())];
    if g["rmax"].truthy() { bits.push(format!("Rating {}-{}", num(&g["rmin"]), num(&g["rmax"]))); }
    bits.push(format!("Avail {}{}{}", num(&g["avail"]), if g["avail_r"].truthy() { format!(" + {}×Rating", num(&g["avail_r"])) } else { String::new() },
                      if g["legal"].truthy() { format!("({})", g["legal"].py()) } else { String::new() }));
    let mut cost = if g["cost"].truthy() || !g["cost_r"].truthy() { money(&g["cost"]) } else { String::new() };
    if g["cost_r"].truthy() { cost = format!("{}{}×Rating", if cost.is_empty() { String::new() } else { format!("{cost} + ") }, money(&g["cost_r"])); }
    bits.push(format!("Cost {cost}"));
    if g["ess"].truthy() || g["ess_r"].truthy() { bits.push(format!("Essence {}{}", if g["ess"].truthy() { num(&g["ess"]) } else { String::new() },
        if g["ess_r"].truthy() { format!("{}{}×Rating", if g["ess"].truthy() { " + " } else { "" }, num(&g["ess_r"])) } else { String::new() })); }
    if g["cap"].truthy() { bits.push(format!("Capacity {}", g["cap"].py())); }
    if g["def"].truthy() { bits.push(format!("Defense +{}", num(&g["def"]))); }
    if g["battr"].truthy() { bits.push(format!("Bonus {} +{}{}", g["battr"].py(), num(&g["bb"]), if g["br"].truthy() { format!(" +{}×Rating", num(&g["br"])) } else { String::new() })); }
    if g["ib"].truthy() || g["ir"].truthy() { bits.push(format!("Initiative dice +{}{}", num(&g["ib"]), if g["ir"].truthy() { format!(" +{}×Rating", num(&g["ir"])) } else { String::new() })); }
    if g["dv"].truthy() { bits.push(format!("DV {}", g["dv"].py())); }
    if g["ar"].truthy() { bits.push(format!("AR {}", g["ar"].py())); }
    format!("<h3>{}</h3><p>{}</p><p>{}</p>{}", g["name"].py(), bits.join(" · "), g["stats"].py(), book_html(&g["src"].py(), &g["page"].py(), &g["name"].py()))
}

pub(crate) fn gear(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let dt = rules::data();
    let career = app.career();
    // the classic interface's detail pane: only row `only`, drawn on its side, nothing else of the page
    let only = app.st.o_only.filter(|&k| k < app.ch["gear"].len());
    if only.is_none() {
    ui.horizontal(|ui| {
        ui.heading("Gear");
        if !career {
            ui.space(20.0);
            ui.label(format!("Nuyen available {} · remaining {}", money(&(&r["nuyen"]["resources"] + &r["nuyen"]["from_karma"])), money(&r["nuyen"]["remaining"])));
            ui.status(r["nuyen_status"].s());
        } else { ui.space(20.0); ui.label(format!("Nuyen balance {}", money(&r["career"]["nuyen"]["balance"]))); }
    });
    if career { ui.hint("Gear bought now is paid from the nuyen balance (you're asked the price) and isn't held to the Availability 6 limit. Ware grades set Essence, cost \
              and availability (p.282). Ware with a [Capacity] cost can sit in a cyberlimb, cybereyes or cyberears (Skill / contents): it then uses Capacity, not Essence. \
              Body armor doesn't stack: the best one counts, plus helmets, shields and accessories (p.266)."); }
    else { ui.hint("Availability above 6 isn't allowed at creation (p.66); at most 5,000¥ may be left over. Ware grades set Essence, cost and availability (p.282). Ware with a \
              [Capacity] cost can sit in a cyberlimb, cybereyes or cyberears (Skill / contents): it then uses Capacity, not Essence (Capacity column: used / total). Body armor doesn't stack: the best one counts, plus helmets, shields and accessories (p.266)."); }
    // catalog: search + type filter, tree by tab / area, details on the right
    ui.side(|ui| {
        ui.col(|ui| {
            ui.horizontal(|ui| {
                ui.text_s(&mut app.st.g_search, "Search gear (name, category, book)…", 280.0);
                let mut types = vec![("All types".to_string(), String::new())];
                for t in TAB_ORDER {
                    types.push((t.to_string(), format!("tab:{t}")));
                    let ars: Vec<String> = dt.data["areas"].l().iter().filter(|a| a["tab"].s() == t).map(|a| a["name"].py()).collect();
                    if ars.len() > 1 { for a in ars { types.push((format!("    {a}"), format!("area:{a}"))); } }
                }
                let cur = types.iter().find(|(_, v)| *v == app.st.g_type).map(|x| x.0.clone()).unwrap_or_default();
                let labels: Vec<String> = types.iter().map(|x| x.0.clone()).collect();
                if let Some(l_) = ui.dropdown(&cur, Rc::new(labels), 200.0, false) {
                    if let Some((_, v)) = types.iter().find(|(x, _)| *x == l_) { app.st.g_type = v.clone(); }
                }
                // the creation limit (Avail 6, Core p.68): gear bought in play isn't held to it, so the filter isn't shown (user's request, Dec 2026)
                if app.career() { app.st.g_avail = false; } else { ui.checkbox(&mut app.st.g_avail, "Avail ≤ 6 only"); }
            });
            let words: Vec<String> = app.st.g_search.to_lowercase().split_whitespace().map(String::from).collect();
            // the tree as list rows: tabs, areas (click to open / close), items (click to pick, double-click to add)
            enum Hit { Tab(String), Area(String), Item(String) }
            let mut rows: Vec<Row> = vec![];
            let mut hits: Vec<Hit> = vec![];
            let mut seen: Vec<String> = vec![];
            for t in TAB_ORDER {
                let areas: Vec<String> = dt.data["areas"].l().iter().filter(|a| a["tab"].s() == t).map(|a| a["name"].py()).collect();
                let mut tab_items: Vec<(String, Vec<&V>)> = vec![];
                for a in &areas {
                    let items: Vec<&V> = dt.data["gear"].l().iter().filter(|g| {
                        if g["area"].s() != a { return false; }
                        let hay = format!("{} {} {} {} {}", g["name"].py(), g["area"].py(), g["cat"].py(), g["sub"].py(), g["src"].py()).to_lowercase();
                        words.iter().all(|w| hay.contains(w)) && !(app.st.g_avail && (&g["avail"] + &(&g["avail_r"] * &vmax(&V::Int(1), &g["rmin"]))) > 6)
                            && type_match(a, &app.st.g_type)
                    }).collect();
                    if !items.is_empty() { tab_items.push((a.clone(), items)); }
                }
                if tab_items.is_empty() { continue; }
                let open = !words.is_empty() || !app.st.g_type.is_empty() || app.st.g_open.contains(&format!("tab:{t}"));
                rows.push(Row { mark: if open { "▾" } else { "▸" }.into(), cols: vec![t.to_string()], bold: true, ..Default::default() });
                hits.push(Hit::Tab(t.to_string()));
                if !open { continue; }
                for (a, items) in &tab_items {
                    let aopen = !words.is_empty() || app.st.g_type.starts_with("area:") || app.st.g_open.contains(&format!("area:{a}"));
                    rows.push(Row { mark: if aopen { "▾" } else { "▸" }.into(), cols: vec![format!("{a}  ({})", items.len())], italic: true, level: 1, ..Default::default() });
                    hits.push(Hit::Area(a.clone()));
                    if !aopen { continue; }
                    let mut items = items.clone();
                    if let Some((c, desc)) = app.st.g_sort {          // header click: by name, Avail or Cost (at the lowest Rating), numbers by value
                        let key = |g: &V| -> V {
                            let r = vmax(&V::Int(1), &g["rmin"]);
                            match c { 1 => &n(&g["avail"]) + &(&n(&g["avail_r"]) * &r), 2 => &n(&g["cost"]) + &(&n(&g["cost_r"]) * &r), _ => g["name"].clone() }
                        };
                        items.sort_by(|a, b| { let o = sort_key(&key(a)).partial_cmp(&sort_key(&key(b))).unwrap_or(std::cmp::Ordering::Equal); if desc { o.reverse() } else { o } });
                    }
                    for g in items {
                        let nm = g["name"].py();
                        if seen.contains(&nm) { continue; }          // duplicate name: the first one wins (like the spreadsheet)
                        seen.push(nm.clone());
                        let av = if g["avail_r"].truthy() { format!("{}+R×{}", num(&g["avail"]), num(&vround(&g["avail_r"], 2))) } else { num(&g["avail"]) };
                        let cost = if g["cost_r"].truthy() { format!("{}R×{}", if g["cost"].truthy() { format!("{}+", money(&g["cost"])) } else { String::new() }, money(&g["cost_r"])) } else { money(&g["cost"]) };
                        rows.push(Row { cols: vec![nm.clone(), format!("Avail {av}{}", g["legal"].py().replace("None", "")), cost], level: 2,
                                        selected: app.st.g_sel.as_deref() == Some(nm.as_str()), tip: g["stats"].py(), ..Default::default() });
                        hits.push(Hit::Item(nm));
                    }
                }
            }
            let hit = ui.list(0, rows, &[330.0, 90.0, 110.0], 280.0, 640.0);
            ui.text_last(&["Item", "Avail", "Cost"].iter().enumerate().map(|(k, h)| sort_label(h, k, app.st.g_sort)).collect::<Vec<_>>().join("\t"));
            if let Some(ListHit::Header(k)) = hit { if k < 3 { sort_click(&mut app.st.g_sort, k); } }
            if let Some(ListHit::Row(k, _, dbl)) = hit {
                match hits.get(k) {
                    Some(Hit::Tab(t)) => { let key = format!("tab:{t}"); if !app.st.g_open.remove(&key) { app.st.g_open.insert(key); } }
                    Some(Hit::Area(a)) => { let key = format!("area:{a}"); if !app.st.g_open.remove(&key) { app.st.g_open.insert(key); } }
                    Some(Hit::Item(nm)) => { app.st.g_sel = Some(nm.clone()); if dbl { add_selected(app); } }
                    None => {}
                }
            }
        });
        ui.col_s(true, |ui| {
            let sel = app.st.g_sel.clone().or_else(|| app.st.o_sel.and_then(|i| app.ch["gear"].l().get(i).map(|x| x["name"].py())));
            if let Some(nm) = sel { html_label(ui, &gear_detail(&dt.gear[nm.as_str()])); }
            if ui.button_e(app.st.g_sel.is_some(), "Add selected item").clicked() { add_selected(app); }
            if ui.button("Build custom deck / cyberhack…").tip("Design a Hack & Slash custom cyberdeck and / or cyberhack, then save the design or buy the parts").clicked() { super::deck::open(app); }
            if ui.button("Build custom vehicle / drone…").tip("Pick a vehicle or drone and add Double Clutch modifications, then save the design or buy it").clicked() { super::vehicle::open(app); }
        });
    });
    ui.separator();
    // your gear
    ui.horizontal(|ui| {
        ui.strong("Your gear"); ui.label("(double-click a catalog item or use Add)");
        // the tables: open / close all, back to the default order (kept in the app's settings, for every character)
        if ui.button("Expand all").tip("Open every gear table").clicked() { app.settings.gear_closed.clear(); app.settings.save(); }
        if ui.button("Collapse all").tip("Close every gear table (click a table's ▾ / ▸ to open one)").clicked() {
            app.settings.gear_closed = GEAR_GROUPS.iter().map(|x| x.to_string()).collect(); app.settings.save(); }
        if ui.button("Empty tables to end").tip("Move every gear table with nothing in it to the end and collapse it").clicked() { app.st.o_collapse_empty = true; }
        undo_spend(app, ui, "nuyen");
        let own = app.ch["gear_view"].is_dict();
        if ui.button("Default order").tip(if own { "Put the gear tables back in this character's saved order (and open / closed tables)" }
                                          else { "Put the gear tables back in their default order" }).clicked() {
            if !app.apply_gear_view() { app.settings.gear_order.clear(); app.settings.save(); }
        }
        if ui.button("Save order for character").tip("Keep the current order and open / closed tables in this character's file: they come back when it's opened, \
                                                      and Default order returns to them").clicked() {
            let order: Vec<V> = gear_order(&app.settings.gear_order).iter().map(|&k| V::from(GEAR_GROUPS[k])).collect();
            let closed: Vec<V> = app.settings.gear_closed.iter().map(|x| V::from(x.as_str())).collect();
            app.ch.set("gear_view", d! {"order" => V::List(order), "closed" => V::List(closed)});
            app.msg("Gear table order saved for this character (save the file to keep it)");
        }
        ui.text_s(&mut app.st.o_search, "Search your gear (name, type, book, SIN / label)…", 260.0);
        ui.label("Show:");
        let mut n_tab: BTreeMap<String, usize> = BTreeMap::new();
        let mut n_area: BTreeMap<String, usize> = BTreeMap::new();
        for x in app.ch["gear"].l() { let g = &dt.gear[x["name"].s()]; if g.is_dict() { *n_area.entry(g["area"].py()).or_default() += 1; *n_tab.entry(area_tab(g["area"].s())).or_default() += 1; } }
        let mut types = vec![(format!("All types ({})", app.ch["gear"].len()), String::new())];
        for t in TAB_ORDER {
            if let Some(c) = n_tab.get(t) {
                types.push((format!("{t} ({c})"), format!("tab:{t}")));
                let ars: Vec<String> = dt.data["areas"].l().iter().filter(|a| a["tab"].s() == t && n_area.contains_key(a["name"].s())).map(|a| a["name"].py()).collect();
                if ars.len() > 1 { for a in ars { types.push((format!("    {a} ({})", n_area[&a]), format!("area:{a}"))); } }
            }
        }
        if !types.iter().any(|(_, v)| *v == app.st.o_type) { app.st.o_type.clear(); }
        let cur = types.iter().find(|(_, v)| *v == app.st.o_type).map(|x| x.0.clone()).unwrap_or_default();
        let labels: Vec<String> = types.iter().map(|x| x.0.clone()).collect();
        if let Some(l_) = ui.dropdown(&cur, Rc::new(labels), 220.0, false) {
            if let Some((_, v)) = types.iter().find(|(x, _)| *x == l_) { app.st.o_type = v.clone(); }
        }
    });
    }
    let words: Vec<String> = app.st.o_search.to_lowercase().split_whitespace().map(String::from).collect();
    let mounted = rules::mounted_on(&app.ch);
    let grades: Vec<String> = [vec![String::new()], dt.data["grades"].l().iter().map(|g| g["name"].py()).collect()].concat();
    let skills: Vec<String> = [vec![String::new()], dt.skills.l().iter().map(|s| s["name"].py()).collect()].concat();
    let drugs: Vec<String> = [vec![String::new()], rules::drug_names()].concat();
    let hosts: BTreeMap<&str, Vec<(String, usize)>> = rules::ACC_KINDS.iter().map(|k| (*k, rules::host_choices(&app.ch, k))).collect();
    let sins = rules::sin_names(&app.ch);
    let mut remove: Option<usize> = None;
    let mut split: Option<usize> = None;
    let mut merge: Option<usize> = None;
    let keys = row_keys(&app.ch, &mounted);
    let mut attach: Option<(usize, usize)> = None;
    // one table per kind of gear; an accessory / fitted item goes in its host's table, under the host
    let shown: Vec<bool> = (0..app.ch["gear"].len()).map(|i| {
        if let Some(k) = only { return i == k; }
        let x = &app.ch["gear"][i];
        let nm = x["name"].py();
        let g = &dt.gear[nm.as_str()];
        let hay = format!("{} {} {} {} {} {} {} {}", nm, g["area"].py(), g["cat"].py(), g["sub"].py(), g["src"].py(), x["label"].py(), x["contents"].py(), x["grade"].py()).to_lowercase();
        (type_match(g["area"].s(), &app.st.o_type) || app.st.o_type.is_empty()) && words.iter().all(|w| hay.contains(w)) && (g.is_dict() || app.st.o_type.is_empty())
    }).collect();
    let grp_own = |i: usize| gear_group(dt.gear[app.ch["gear"][i]["name"].s()]["area"].s());
    let grp: Vec<usize> = (0..app.ch["gear"].len()).map(|i| grp_own(rules::root_host(&mounted, i))).collect();
    let filtering = only.is_some() || !words.is_empty() || !app.st.o_type.is_empty();
    if std::mem::take(&mut app.st.o_collapse_empty) {          // "Empty tables to end": tables with no gear rows at all (whatever the filter)
        for (gi, t) in GEAR_GROUPS.iter().enumerate() {
            if !grp.contains(&gi) && !app.settings.gear_closed.iter().any(|x| x == t) { app.settings.gear_closed.push(t.to_string()); }
        }
        // ... and moves them to the bottom, each part keeping its order
        let (full, empty): (Vec<usize>, Vec<usize>) = gear_order(&app.settings.gear_order).into_iter().partition(|gi| grp.contains(gi));
        app.settings.gear_order = full.into_iter().chain(empty).map(|k| GEAR_GROUPS[k].to_string()).collect();
        app.settings.save();
    }
    let order = gear_order(&app.settings.gear_order);
    let mut toggle: Option<usize> = None;
    let mut shift: Option<(usize, isize)> = None;
    ui.vert = only.is_some();
    for (pos, &gi) in order.iter().enumerate() {
        let title = GEAR_GROUPS[gi];
        let count = (0..grp.len()).filter(|&i| grp[i] == gi && shown[i]).count();
        if filtering && count == 0 { continue; }
        let closed = only.is_none() && app.settings.gear_closed.iter().any(|x| x == title);
        if only.is_none() { ui.horizontal(|ui| {
            if ui.button(if closed { "▸" } else { "▾" }).tip(if closed { "Show this table" } else { "Hide this table" }).clicked() { toggle = Some(gi); }
            ui.strong(if count > 0 { format!("{title} ({count})") } else { title.to_string() });
            if ui.button_e(pos > 0, "↑").tip("Move this table up").clicked() { shift = Some((pos, -1)); }
            if ui.button_e(pos + 1 < order.len(), "↓").tip("Move this table down").clicked() { shift = Some((pos, 1)); }
        }); }
        if closed { continue; }
        ui.grid(true, |ui| {
            let limbs = gi == 0;          // the Cyberlimbs table: each full limb's own Strength and Agility (Core p.289)
            for h in ["Item", "Rating", "Qty", "Grade", "In capacity", "Capacity"] { ui.strong(h); }
            if limbs { ui.strong("Strength"); ui.strong("Agility"); }
            let armor_t = GEAR_GROUPS[gi] == "Armor";          // the Armor table: what's worn (only that counts toward Defense Rating)
            if armor_t { ui.strong("Worn"); }
            let weap_t = GEAR_GROUPS[gi] == "Weapons";          // the Weapons table: what's in use (a shield counts toward Defense Rating only then)
            if weap_t { ui.strong("In use"); }
            // a table holding a wrist shield: deployed or not (Body Shop p.49: +4 Defense Rating while deployed)
            let wrist_t = (0..app.ch["gear"].len()).any(|k| grp[k] == gi && shown[k] && app.ch["gear"][k]["name"].s() == rules::WRIST_SHIELD);
            // a table holding a weapon: listed in the career side panel's Combat box or not (user's request, Dec 2026)
            let combat_t = (0..app.ch["gear"].len()).any(|k| grp[k] == gi && shown[k] && rules::weapon_skill(&r["gear"][k]).is_some());
            if combat_t { ui.strong("Combat panel"); }
            // a ranged weapon can be mounted on one of the character's vehicles / drones (user's request, Dec 2026; app only)
            let vehicles: Vec<String> = { let mut v: Vec<String> = r["gear"].l().iter().filter(|g| g["found"].truthy() && (g["cat"].s() == "Vehicle" || g["cat"].s() == "Drone"))
                .map(|g| g["name"].py()).collect(); let mut seen = std::collections::HashSet::new(); v.retain(|x| seen.insert(x.clone())); v };
            let mount_t = weap_t && !vehicles.is_empty();
            if mount_t { ui.strong("Mounted on"); }
            if wrist_t { ui.strong("Deployed"); }
            // a table holding a focus: bonded or not (Core p.154; user's request, Dec 2026)
            let focus_t = (0..app.ch["gear"].len()).any(|k| grp[k] == gi && shown[k] && rules::is_focus(app.ch["gear"][k]["name"].s()));
            if focus_t { ui.strong("Bonded"); }
            // a table holding ammunition: rounds left, to count them down one at a time (user's request, Dec 2026)
            let ammo_t = (0..app.ch["gear"].len()).any(|k| grp[k] == gi && shown[k] && rules::rounds_per_pack(app.ch["gear"][k]["name"].s()).is_some());
            if ammo_t { ui.strong("Rounds left"); }
            for h in ["Skill / contents", "Status", "Avail", "Total", "Essence", "Unit cost", "DV", "AR", "Condition", "Bought in play", "Area", "Book / page", "Notes", ""] { ui.strong(h); }
            ui.end_row();
            for i in 0..app.ch["gear"].len() {
                if grp[i] != gi || !shown[i] { continue; }
                let x = app.ch["gear"][i].clone();
                let nm = x["name"].py();
                let g = dt.gear[nm.as_str()].clone();
                let on = mounted.get(&i).copied();
                let label = if on.is_some() { format!("      • {nm}") } else { nm.clone() };          // accessories sit indented under their host
                let jump = app.st.o_jump && ui.drawing && app.st.o_sel == Some(i);          // just bought: scroll to it once
                if jump { app.st.o_jump = false; }
                if ui.selectable(app.st.o_sel == Some(i), &label, on.is_none()).tip(&g["stats"].py()).reveal(jump).clicked() { app.st.o_sel = Some(i); app.st.g_sel = None; }
                let lim = if career && i < r["gear"].len() { rules::career_gear_limits(&app.ch, &r, i) } else { V::None };
                let num_box = |ui: &mut Ui, app: &mut App, key: &str, lo: i64, hi: i64| {
                    // a quantity is never shown empty: blank means 1 (user's request, Dec 2026)
                    let qty = key == "qty";
                    let stored = if qty { ival(&app.ch["gear"][i][key]).max(1) } else { ival(&app.ch["gear"][i][key]) };
                    if lim.is_dict() {          // career mode: only up, as far as the nuyen balance allows; creation gear locked
                        let l_ = &lim[key];
                        let top = if l_[1] > l_[0] || stored != 0 { l_[1].int() } else { stored };
                        if let Some(v) = int_value_b(ui, stored, stored, top.max(stored), l_[2].s(), !qty) { set_gear_num(app, i, key, v); }
                    } else {
                        // the item's own range: a value outside it goes back in on the next edit
                        if let Some(v) = ui.spin_w(stored, lo, hi, !qty, 84.0) { set_gear_num(app, i, key, v); }
                    }
                };
                if g.is_dict() && (g["rmax"].truthy() || n(&x["rating"]).truthy()) {
                    // Rating limited to the item's range (a custom fitted limb: up to the higher of Strength and Agility, Body Shop p.45)
                    let hi = if nm == rules::CUSTOM_FIT { rules::custom_fit_max(&app.ch, app.ch["manual"].truthy()).int().max(2) } else { g["rmax"].int() };
                    let lo = if nm == rules::CUSTOM_FIT { 2 } else { g["rmin"].int() };
                    num_box(ui, app, "rating", if hi > 0 { lo.min(hi) } else { 0 }, hi);
                } else { ui.label(""); }
                if (rules::is_sided(&nm) || rules::is_single(&nm) || rules::is_qty_one(&nm)) && !(n(&x["qty"]) > 1) { ui.label(""); }          // an arm / leg (a side), a pair of eyes / ears, an item had once: no quantity
                else { num_box(ui, app, "qty", 1, 999); }
                let ware = g.is_dict() && rules::WARE_CATS.contains(&g["cat"].s());
                if (ware && nm != rules::CUSTOM_FIT) || x["grade"].truthy() { combo(ui, ("grade", i), &mut app.ch["gear"][i]["grade"], &grades, 100.0); } else { ui.label(""); }
                let in_host = g.is_dict() && rules::is_cap_item(&g) && !rules::is_armor_mod(&g) && !rules::is_sensor_mod(&g) && x["contents"].truthy();
                if in_host {          // in a cyberlimb / cybereyes ...: always in Capacity (no Essence)
                    ui.enabled(false, |ui| { let mut b = true; ui.checkbox(&mut b, ""); });
                    ui.tip_last("In the ware it's fitted to: uses its Capacity, no Essence");
                } else if (g.is_dict() && (g["ess"].truthy() || g["ess_r"].truthy())) || x["capacity"].truthy() { check(ui, &mut app.ch["gear"][i]["capacity"], ""); } else { ui.label(""); }
                // Capacity: a host's used / total (red when over), an item's cost ([2], [Rating] ...)
                let rr_ = &r["gear"][i];
                if !rr_["cap_max"].is_none() {
                    let (u, m) = (rr_["cap_used"].clone(), rr_["cap_max"].clone());
                    let t = format!("{} / {}", num(&u), num(&m));
                    if u > m { ui.status(&format!("{t} (over)")); } else { ui.label(&t).tip(&format!("{} of {} Capacity used, {} left", num(&u), num(&m), num(&(&m - &u)))); }
                } else { ui.label(if g.is_dict() && rules::is_cap_item(&g) { g["cap"].py() } else { String::new() }); }
                if limbs {
                    let tip = "The limb's own attribute: 2, or your unaugmented value if custom fitted, plus attribute increases (Core p.289, Body Shop p.44-45); \
                               it counts only for tests that use this limb";
                    ui.label(if rr_["limb_str"].is_none() { String::new() } else { num(&rr_["limb_str"]) }).tip(tip);
                    ui.label(if rr_["limb_agi"].is_none() { String::new() } else { num(&rr_["limb_agi"]) }).tip(tip);
                }
                let gcat = g["cat"].py();
                if armor_t || weap_t {
                    let cats: &[&str] = if armor_t { &["Armor", "Armor Accessory", "Melee"] } else { &["Melee", "Ranged", "Weapon Accessory"] };
                    let (host_tip, tip) = if armor_t {
                        ("Goes with the armor it's fitted to",
                         "Worn: only what's worn counts toward Defense Rating; the best body armor counts, plus helmets and accessories (Core p.266)")
                    } else {
                        ("Goes with the weapon it's fitted to",
                         "In use (in hand, readied): a shield counts toward Defense Rating only while in use; for other weapons it's shown on the character sheet")
                    };
                    if !cats.contains(&gcat.as_str()) || (weap_t && gcat == "Weapon Accessory" && on.is_none()) { ui.label(""); }
                    else if let Some(h) = on {          // an armor mod / weapon accessory: goes with its host
                        ui.horizontal(|ui| {
                            ui.enabled(false, |ui| { let mut b = rules::is_worn(&app.ch["gear"][h]); ui.checkbox(&mut b, ""); });
                            ui.tip_last(host_tip);
                            dr_hint(ui, &rr_);
                        });
                    } else {
                        let mut b = rules::is_worn(&x);
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            changed = ui.checkbox(&mut b, "");
                            ui.tip_last(tip);
                            dr_hint(ui, &rr_);
                        });
                        if changed { app.ch["gear"][i].set("worn", b); }
                    }
                }
                if combat_t {
                    if rules::weapon_skill(rr_).is_none() { ui.label(""); } else {
                        let mut b = rules::in_combat_panel(&x);
                        if ui.checkbox(&mut b, "") { app.ch["gear"][i].set("combat", b); }
                        ui.tip_last("Show this weapon and its dice pool in the Combat box of the side panel (in play)");
                    }
                }
                if mount_t {
                    if rr_["cat"].s() != "Ranged" || rules::weapon_skill(rr_).is_none() { ui.label(""); } else {
                        let opts: Vec<String> = [vec![String::new()], vehicles.clone()].concat();
                        let mut v = V::from(x["mount"].py().replace("None", "").as_str());
                        if combo(ui, ("mount", i), &mut v, &opts, 170.0) {
                            if v.s().is_empty() { app.ch["gear"][i].remove_key("mount"); } else { app.ch["gear"][i].set("mount", v); }
                        }
                        ui.tip_last("The vehicle or drone this weapon is mounted on: fired with Engineering + Logic (Core p.200), a drone's autopilot \
                                     uses its Targeting autosoft + Sensor (Core p.201). Fit a weapon mount to the vehicle too.");
                    }
                }
                if ammo_t {
                    match rules::rounds_left(&x) {
                        None => { ui.label(""); }
                        Some((left, max)) => { rounds_box(ui, app, i, left, max); }
                    }
                }
                if wrist_t {
                    if nm != rules::WRIST_SHIELD { ui.label(""); } else {
                        let mut b = rules::is_worn(&x);
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            changed = ui.checkbox(&mut b, "");
                            ui.tip_last("Deployed: its +4 counts toward Defense Rating (Body Shop p.49; a Minor Action to deploy, a Major Action to retract)");
                            dr_hint(ui, &rr_);
                        });
                        if changed { app.ch["gear"][i].set("worn", b); }
                    }
                }
                if focus_t {
                    if !rules::is_focus(&nm) { ui.label(""); } else {
                        let mut b = rules::bonded(&x);
                        let karma = n(&r["gear"][i]["rating"]).int() * rules::bond_mult(&nm) * if x["qty"].blank() { 1 } else { n(&x["qty"]).int().max(1) };
                        let tip = format!("Bonded: the focus works for you (Core p.154). Bonding costs Force × {} = {karma} Karma{}. At most Magic bonded foci, each Force up to Magic, total Force up to Magic × 5.",
                            rules::bond_mult(&nm), if app.career() { " on the Karma log" } else { " at creation" });
                        if ui.checkbox(&mut b, "") {
                            app.ch["gear"][i].set("bonded", b);
                            // bonded in play: the Karma goes on the Karma log (asked like any spending); at creation the rules count it
                            if b && app.career() {
                                app.ch["gear"][i].set("bond_in_play", true);
                                log_add(&mut app.ch, Some(d! {"date" => "", "reason" => format!("Bonded {nm} (Force {}): Gear page", n(&r["gear"][i]["rating"]).py()), "earned" => "",
                                    "type" => "Other", "what" => "", "from" => "", "to" => "", "override" => karma, "from_page" => "Gear"}), None);
                            }
                        }
                        ui.tip_last(&tip);
                    }
                }
                if rules::is_sided(&nm) { combo(ui, ("side", i), &mut app.ch["gear"][i]["contents"], &strs(&["", "Left", "Right"]), 110.0); ui.tip_last("Which side this limb is on: at most one arm part and one leg part per side"); }
                else if nm == "Skill hardwires" || nm == "Reflex recorder (Skill)" || nm == rules::GO_SKILL {
                    combo(ui, ("cont", i), &mut app.ch["gear"][i]["contents"], &skills, 190.0);
                    ui.tip_last(match nm.as_str() {
                        "Skill hardwires" => "The active skill these hardwires are for: its rank counts as at least the hardwires' Rating",
                        "Reflex recorder (Skill)" => "The skill this recorder is for: +1 to its rank (a Physical-linked skill; one recorder per skill)",
                        _ => "The active skill whose maximum this raises by 1 (one per skill)",
                    });
                }
                else if nm == rules::GO_ATTR {
                    combo(ui, ("cont", i), &mut app.ch["gear"][i]["contents"], &[vec![String::new()], dt.attrs.clone()].concat(), 190.0);
                    ui.tip_last("The Physical or Mental attribute whose metatype maximum this raises by 1 (one per attribute)");
                }
                else if let Some(hc0) = rules::acc_kind(&nm).and_then(|k| hosts.get(k.as_str())) {          // the weapon / vehicle / cyberlimb it's fitted to; picking one moves the row under it
                    // Capacity items: only the hosts they can go into (Body Shop p.46), plus the one it's on now
                    let hc: Vec<(String, usize)> = hc0.iter().filter(|(_, j)| rules::cap_fits(&nm, app.ch["gear"][*j]["name"].s()) || Some(*j) == on).cloned().collect();
                    let hc = &hc;
                    let cur = hc.iter().find(|(_, j)| Some(*j) == on).map(|x| x.0.clone()).unwrap_or(x["contents"].py().replace("None", ""));
                    let labels: Vec<String> = [vec![String::new()], hc.iter().map(|x| x.0.clone()).collect()].concat();
                    let kind = rules::acc_kind(&nm).unwrap_or_default();
                    let none = hc.is_empty() && cur.is_empty();          // nothing it could go in yet
                    let mut pick = None;
                    ui.enabled(!none, |ui| { pick = ui.dropdown(&cur, Rc::new(labels), 190.0, false); });
                    if let Some(l_) = pick {
                        if l_.is_empty() { app.ch["gear"][i]["contents"] = V::from(""); }
                        else if let Some((_, j)) = hc.iter().find(|(x, _)| *x == l_) { attach = Some((i, *j)); }
                    }
                    ui.tip_last(&contents_tip(&kind, &nm, none));
                }
                else if nm == "Fake license" {          // Core p.273: each license sits on one of the character's fake SINs
                    ui.horizontal(|ui| {
                        let cur = x["contents"].py().replace("None", "");
                        let mut items = [vec![String::new()], sins.clone()].concat();
                        if !cur.is_empty() && !sins.contains(&cur) { items.push(cur); }
                        combo(ui, ("lic", i), &mut app.ch["gear"][i]["contents"], &items, 100.0);
                        ui.tip_last(if sins.is_empty() { "The fake SIN this license is on: add a Fake SIN and give it a name first" } else { "The fake SIN this license is on (by the name on the SIN)" });
                        text(ui, &mut app.ch["gear"][i]["label"], "What for", 80.0);
                        ui.tip_last("What the license is for, e.g. Concealed carry or Firearms");
                    });
                }
                else if gcat == "ID" {
                    text(ui, &mut app.ch["gear"][i]["label"], if nm == "Fake SIN" { "Name on the SIN" } else { "Name / what for" }, 190.0);
                    ui.tip_last(if nm == "Fake SIN" { "The name on this fake SIN: fake licenses name it to show which SIN they're on" } else { "A name or note to tell this one apart (what it's for)" });
                }
                else if dt.inj_doses.has(&nm) || x["contents"].truthy() {
                    let items = if dt.inj_doses.has(&nm) { drugs.clone() } else { [vec![x["contents"].py(), String::new()], drugs[1..].to_vec()].concat() };
                    combo(ui, ("drug", i), &mut app.ch["gear"][i]["contents"], &items, 190.0);
                    ui.tip_last(if dt.inj_doses.has(&nm) { "The drug or toxin loaded: the price adds its doses (1, or 5 for an expanded reservoir)" }
                                else { "This item takes nothing here (an older file left something in it): choose the empty entry to clear it" });
                } else { ui.label(""); }
                let rr = &r["gear"][i];
                let f = rr["found"].truthy();
                ui.status(rr["status"].s());
                ui.label(if f { format!("{}{}", num(&rr["avail"]), rr["legal"].py()) } else { String::new() });
                ui.strong(if f { money(&rr["total"]) } else { String::new() });
                ui.label(if rr["ess"].truthy() { ess(&rr["ess"]) } else { String::new() });
                ui.label(if f { money(&rr["unit"]) } else { String::new() });
                ui.label(rr["dv"].py()); ui.label(rr["ar"].py());
                // its own condition monitor: a vehicle / drone's damage boxes or a device's Matrix boxes
                if rr["cm"].is_none() { ui.label(""); }
                else { ui.label(format!("{}{} boxes", if rr["cm_kind"].s() == "Matrix" { "Matrix " } else { "" }, num(&rr["cm"])))
                         .tip(&format!("{} condition monitor: {}", if rr["cm_kind"].s() == "Matrix" { "Matrix" } else { "Damage" }, rr["cm_how"].py())); }
                ui.enabled(!career, |ui| { check(ui, &mut app.ch["gear"][i]["in_play"], ""); });
                ui.label(if g.is_dict() { g["area"].py() } else { "?".into() });
                ui.label(rr["page"].py());
                let notes = rr["notes"].py();
                ui.label(notes.chars().take(60).collect::<String>()).tip(&notes);
                ui.horizontal(|ui| {
                    if merge_target(&app.ch, &mounted, &keys, i).is_some() && ui.button("⇱").tip("Merge: put this row (and what's fitted to it) together with the identical row above it").clicked() { merge = Some(i); }
                    if ival(&x["qty"]) > 1 && rules::customizable(&x) && ui.button("⇲").tip("Split one off: move one of these to a row of its own, to fit accessories to it, label it or change it on its own").clicked() { split = Some(i); }
                    if ui.button(X).tip("Remove").clicked() { remove = Some(i); }
                });
                ui.end_row();
            }
        });
    }
    ui.vert = false;
    if let Some(gi) = toggle {
        let t = GEAR_GROUPS[gi].to_string();
        if app.settings.gear_closed.contains(&t) { app.settings.gear_closed.retain(|x| *x != t); } else { app.settings.gear_closed.push(t); }
        app.settings.save();
    }
    if let Some((pos, d)) = shift {
        let mut o = order.clone();
        o.swap(pos, (pos as isize + d) as usize);
        app.settings.gear_order = o.iter().map(|&k| GEAR_GROUPS[k].to_string()).collect();
        app.settings.save();
    }
    if let Some((i, j)) = attach {
        if qty_of(&app.ch["gear"][j]) > 1 { let nm = app.ch["gear"][i]["name"].py(); ask_fit(app, &nm, j, Act::FitRow { i, host: j, split: false }, Act::FitRow { i, host: j, split: true }); }
        else { fit_row(app, i, j, false); }
    }
    if let Some(j) = merge { app.st.o_sel = merge_rows(&mut app.ch, j); }
    if let Some(i) = remove { gear_remove(app, i); }
    if let Some(i) = split { app.st.o_sel = Some(split_one(&mut app.ch, i).0); }
    if only.is_some() { return; }
    let by = &r["gear_cost_by_tab"];
    let parts: Vec<String> = TAB_ORDER.iter().filter(|t| by[**t].truthy()).map(|t| format!("{t}: {}", money(&by[*t]))).collect();
    ui.strong(format!("Gear total {}", money(&r["gear_cost"])));
    ui.label(format!("({}){}", if parts.is_empty() { "nothing yet".into() } else { parts.join(" · ") },
                     if r["gear_play_cost"].truthy() { format!(" · bought in play: {}", money(&r["gear_play_cost"])) } else { String::new() }));
    let we = ess(&r["ware_essence"]);
    ui.label(format!("Augmentation Essence {} · Essence left {} · Defense from armor +{}{}", if we.is_empty() { "0".into() } else { we }, ess(&r["essence"]),
                     num(&r["armor_defense"]), if r["adapsin"].truthy() { " · Adapsin Therapy active: cyberware Essence −10%" } else { "" }));
}
use std::collections::BTreeMap;

/// the rounds left of an ammunition row: a number box (its arrows count one at a time) and a −1 button (user's request, Dec 2026)
pub(super) fn rounds_box(ui: &mut Ui, app: &mut App, i: usize, left: i64, max: i64) {
    let tip = format!("Rounds left of {max} ({} packs of {}). Count them down as you fire; buying more packs adds theirs.",
                      max / rules::rounds_per_pack(app.ch["gear"][i]["name"].s()).unwrap_or(10), rules::rounds_per_pack(app.ch["gear"][i]["name"].s()).unwrap_or(10));
    ui.horizontal(|ui| {
        if let Some(v) = ui.spin_w(left, 0, max, false, 70.0) { app.ch["gear"][i].set("rounds", v); }
        ui.tip_last(&tip);
        if ui.button_e(left > 0, "−1").tip("One round used").clicked() { app.ch["gear"][i].set("rounds", left - 1); }
    });
}
pub(super) fn set_gear_num(app: &mut App, i: usize, key: &str, v: i64) {
    let it = app.ch["gear"][i].clone();
    // more packs bought: their rounds are added; fewer: the rounds left can't be more than they hold
    if key == "qty" && !it["rounds"].blank() {
        if let Some((left, _)) = rules::rounds_left(&it) {
            let per = rules::rounds_per_pack(it["name"].s()).unwrap_or(0);
            let (old, new) = (qty_of(&it), v.max(1));
            app.ch["gear"][i].set("rounds", (left + (new - old) * per).clamp(0, new * per));
        }
    }
    if app.career() && it["in_play"].truthy() && !it["paid"].blank() && i < app.r["gear"].len() {
        let old = if n(&it[key]).truthy() { n(&it[key]) } else { V::Int(if key == "qty" { 1 } else { 0 }) };
        let new = if v != 0 { V::Int(v) } else { V::Int(if key == "qty" { 1 } else { 0 }) };
        if new > old {          // the extra units / Rating steps at the book price
            let row = &app.r["gear"][i];
            let g = &rules::data().gear[it["name"].s()];
            let mult = if rules::WARE_CATS.contains(&g["cat"].s()) { rules::data().grade.get_or(&if it["grade"].truthy() { it["grade"].py() } else { "Standard".into() }, rules::data().grade["Standard"].clone())["cost"].clone() } else { V::Int(1) };
            let qty = if n(&it["qty"]).truthy() { n(&it["qty"]) } else { V::Int(1) };
            let extra = if key == "qty" { &row["unit"] * &(&new - &old) } else { n(&g["cost_r"]) * mult * qty * (&new - &old) };
            app.ch["gear"][i]["paid"] = n(&it["paid"]) + extra;
        }
    }
    // a row bought at creation, raised in play: the extra units are bought in play (play_qty, paid play_paid at the book price)
    if app.career() && key == "qty" && !it["in_play"].truthy() && i < app.r["gear"].len() {
        let (old, new) = (qty_of(&it), v.max(1));
        if new > old {
            let add = &app.r["gear"][i]["unit"] * &V::Int(new - old);
            let pq = n(&it["play_qty"]) + V::Int(new - old);
            let pp = if it["play_paid"].blank() && !n(&it["play_qty"]).truthy() { add } else { n(&it["play_paid"]) + add };
            app.ch["gear"][i].set("play_qty", pq); app.ch["gear"][i].set("play_paid", pp);
        }
    }
    // a stack growing in play: what's fitted to it goes on the new items too, at the price paid for it per item
    if app.career() && key == "qty" {
        let (old, new) = (qty_of(&it), if v < 1 { 1 } else { v });
        if new > old {
            for (a, _) in rules::mounted_on(&app.ch).into_iter().filter(|(_, h)| *h == i) {
                let acc = &app.ch["gear"][a];
                if acc["in_play"].truthy() && !acc["paid"].blank() {
                    let per = match &acc["paid"] { V::Int(p) => V::Int(p / old), x => V::Float(n(x).num() / old as f64) };
                    let s = n(&acc["paid"]) + &per * &V::Int(new - old);
                    app.ch["gear"][a].set("paid", s);
                }
            }
        }
    }
    app.ch["gear"][i][key] = if v != 0 { V::Int(v) } else { V::from("") };
}

pub(crate) fn add_selected(app: &mut App) {
    let Some(name) = app.st.g_sel.clone() else { return; };
    let g = rules::data().gear[name.as_str()].clone();
    let sel = app.st.o_sel.filter(|&i| i < app.ch["gear"].len() && rules::acc_kind(&name).is_some() && rules::cap_fits(&name, app.ch["gear"][i]["name"].s()) && rules::is_host_for(&d! {"name" => name.as_str()}, &app.ch["gear"][i]));
    if let Some(h) = sel { if qty_of(&app.ch["gear"][h]) > 1 {
        ask_fit(app, &name, h, Act::BuyFitted { name: name.clone(), host: h, split: false }, Act::BuyFitted { name: name.clone(), host: h, split: true });
        return;
    } }
    let _ = g;
    add_to(app, &name, sel);
}

/// buy `name` (fitted to `sel`): career mode asks what was paid first
fn add_to(app: &mut App, name: &str, sel: Option<usize>) {
    let name = name.to_string();
    let g = rules::data().gear[name.as_str()].clone();
    if app.career() {          // career mode: what was paid (default: the book price, on every item of a stack it's fitted to)
        let mut tmp = app.ch.clone();
        tmp["gear"].push(d! {"name" => name.as_str(), "rating" => start_rating(app, &g), "qty" => 1, "in_play" => true});
        let mut row = tmp["gear"].len() - 1;
        if let Some(h) = sel { row = rules::attach_accessory(&mut tmp, row, h); }
        let book = rules::compute(&tmp)["gear"][row]["total"].clone();
        app.dialogs.push(Dlg::Price { title: "Buy in play".into(), text: format!("<p><b>{name}</b></p><p>Book price {}. What was paid?</p>", money(&book)),
            label: "Paid:".into(), amount: book.num().round() as i64, none: false, none_label: "No cost (found, gift, trade)".into(), then: PriceThen::Buy { name, host: sel } });
        return;
    }
    buy(app, &name, sel, None);
}

/// a new row's Rating: the lowest, or for custom fitting a full fit (the higher of Strength and Agility)
#[cfg(test)]
pub(crate) fn start_rating_pub(app: &App, g: &V) -> V { start_rating(app, g) }
fn start_rating(app: &App, g: &V) -> V {
    if g["name"].s() == rules::CUSTOM_FIT { let m = rules::custom_fit_max(&app.ch, app.ch["manual"].truthy()); return if m < 2 { V::from("") } else { m }; }          // a full fit
    if g["rmax"].truthy() { V::Int(g["rmin"].int()) } else { V::from("") }
}

fn buy(app: &mut App, name: &str, host: Option<usize>, paid: Option<i64>) {
    let g = rules::data().gear[name].clone();
    let mut it = d! {"name" => name, "rating" => start_rating(app, &g), "qty" => 1, "grade" => "", "capacity" => false,
                     "contents" => "", "label" => "", "in_play" => app.career()};          // career mode: bought in play
    if let Some(p) = paid { it.set("paid", p); }
    app.ch["gear"].push(it);
    let mut row = app.ch["gear"].len() - 1;
    if let Some(h) = host { row = rules::attach_accessory(&mut app.ch, row, h); }          // fit it to the selected weapon / vehicle
    if !type_match(g["area"].s(), &app.st.o_type) { app.st.o_type.clear(); }
    app.st.o_search.clear();
    app.st.o_sel = Some(row);
    // jump to it: open its table (the host's for a fitted item) and scroll to the row
    let host_area = rules::data().gear[app.ch["gear"][rules::root_host(&rules::mounted_on(&app.ch), row)]["name"].s()]["area"].py();
    let t = GEAR_GROUPS[gear_group(&host_area)].to_string();
    if app.settings.gear_closed.contains(&t) { app.settings.gear_closed.retain(|x| *x != t); app.settings.save(); }
    app.st.o_jump = true;
}

/// a row's quantity (blank or 0 = 1)
/// a quiet note beside the Worn box: what this worn piece does for Defense Rating (rules' `dr_note`)
fn dr_hint(ui: &mut Ui, r: &V) {
    let note = r["dr_note"].s();
    if let Some(part) = note.strip_prefix("adds (") {          // a stack of shields: only part of it counts
        let part = part.trim_end_matches(')');
        ui.hint(format!("adds to DR ({part})")); ui.tip_last("Only so many shields count toward Defense Rating (Advanced options > Game master's rulings; default 3), the best first, so not every shield in this stack adds");
        return;
    }
    let (t, tip) = match note {
        "used" => ("used for DR", "The best body armor worn: it counts toward Defense Rating (armor doesn't stack, Core p.266)"),
        "not counted" if r["dr_counted"].is_none() => ("not counted", "Another body armor worn is better; armor doesn't stack, so this one doesn't add to Defense Rating (Core p.266)"),
        "not counted" => ("not counted", "Only so many shields count toward Defense Rating (Advanced options > Game master's rulings; default 3), and better ones are in use"),
        "adds" => ("adds to DR", "Adds its Defense to the best body armor's (helmets, shields in use (at most two, Body Shop p.49), accessories and cumulative armor, Core p.266)"),
        _ => return,
    };
    ui.hint(t); ui.tip_last(tip);
}

fn qty_of(x: &V) -> i64 { let q = ival(&x["qty"]); if q < 1 { 1 } else { q } }
/// take one unit's share of what was paid in play out of a row with `q` units (whole numbers stay whole); returns the share
fn take_share(row: &mut V, q: i64) -> V {
    let paid = row["paid"].clone();
    if paid.blank() || q < 1 { return V::None; }
    let share = match &paid { V::Int(p) => V::Int(p / q), _ => V::Float(n(&paid).num() / q as f64) };
    row.set("paid", &paid - &share);
    share
}

/// one of a stack (quantity above 1) moved to a row of its own, to be customized on its own (user's request, Dec 2026): the
/// copy has quantity 1 and the row's label, grade, Rating and contents. What's fitted to the stack is on every item of it
/// (user's choice, Dec 2026), so the copy takes copies of those accessories / mods, right under it (after the original's
/// own, which stay on the original: an accessory sits on the nearest host of that name above it). What was paid in play is
/// shared out, so the totals don't change. Returns (the new row, rows added).
pub fn split_one(ch: &mut V, i: usize) -> (usize, usize) {
    let q = ival(&ch["gear"][i]["qty"]);
    if q < 2 { return (i, 0); }
    let mut one = ch["gear"][i].clone();
    // ammunition: the pack taken off is a full one while there are enough rounds
    let rounds = if ch["gear"][i]["rounds"].blank() { None } else { rules::rounds_left(&ch["gear"][i]) };
    one.set("qty", 1);
    ch["gear"][i].set("qty", q - 1);
    if let Some((left, _)) = rounds {
        let per = rules::rounds_per_pack(ch["gear"][i]["name"].s()).unwrap_or(0);
        let take = left.min(per);
        one.set("rounds", take); ch["gear"][i].set("rounds", left - take);
    }
    let share = take_share(&mut ch["gear"][i], q);
    if !share.is_none() { one.set("paid", share); }
    let on = rules::mounted_on(ch);
    let fitted: Vec<usize> = on.iter().filter(|(_, &h)| h == i).map(|(&a, _)| a).collect();
    let mut copies = vec![one];
    for &a in &fitted {
        let mut c = ch["gear"][a].clone();
        let s = take_share(&mut ch["gear"][a], q);          // an accessory's price covers every item of the stack
        if !s.is_none() { c.set("paid", s); }
        copies.push(c);
    }
    let mut k = i + 1;
    while k < ch["gear"].len() && on.get(&k) == Some(&i) { k += 1; }
    let added = copies.len();
    for (d, c) in copies.into_iter().enumerate() { ch["gear"].lm().insert(k + d, c); }
    (k, added)
}

/// what makes two rows the same item: name, Rating, grade, label, contents (an accessory: the row it's on), in Capacity,
/// bought in play, a design, and the same accessories / mods fitted (each with its Rating, quantity, grade, label)
fn row_key(ch: &V, on: &BTreeMap<usize, usize>, i: usize) -> String {
    let x = &ch["gear"][i];
    let num_s = |v: &V| if n(v).truthy() { num(&n(v)) } else { String::new() };
    let one = |x: &V| format!("{}|{}|{}|{}|{}|{}|{}", x["name"].py(), num_s(&x["rating"]), x["grade"].py().replace("None", ""), x["label"].s().trim(),
                              x["capacity"].truthy(), x["in_play"].truthy(), rules::is_worn(x));
    let mut fitted: Vec<String> = on.iter().filter(|(_, &h)| h == i).map(|(&a, _)| format!("{}x{}", one(&ch["gear"][a]), qty_of(&ch["gear"][a]))).collect();
    fitted.sort();
    let place = match on.get(&i) { Some(h) => format!("on#{h}"), None => x["contents"].s().trim().to_lowercase() };
    format!("{}|{}|{}|[{}]", one(x), place, x["design"].to_json(None), fitted.join(";"))
}

/// the earlier row an identical one could be merged into
pub fn merge_target(ch: &V, on: &BTreeMap<usize, usize>, keys: &[String], j: usize) -> Option<usize> { let _ = (ch, on); (0..j).find(|&i| keys[i] == keys[j]) }
pub fn row_keys(ch: &V, on: &BTreeMap<usize, usize>) -> Vec<String> { (0..ch["gear"].len()).map(|i| row_key(ch, on, i)).collect() }

/// "unsplit" (user's request, Dec 2026): row j and its fitted accessories go into the identical row above it, whose quantity
/// grows by j's; what was paid in play is added up. Returns the row merged into.
pub fn merge_rows(ch: &mut V, j: usize) -> Option<usize> {
    let on = rules::mounted_on(ch);
    let keys = row_keys(ch, &on);
    let i = merge_target(ch, &on, &keys, j)?;
    let add_paid = |dst: &mut V, src: &V| { if !src["paid"].blank() { let s = if dst["paid"].blank() { n(&src["paid"]) } else { n(&dst["paid"]) + n(&src["paid"]) }; dst.set("paid", s); } };
    let src = ch["gear"][j].clone();
    let qi = qty_of(&ch["gear"][i]) + qty_of(&src);
    // ammunition: the rounds left of both stacks
    let rounds = match (rules::rounds_left(&ch["gear"][i]), rules::rounds_left(&src)) {
        (Some((a, _)), Some((b, _))) if !ch["gear"][i]["rounds"].blank() || !src["rounds"].blank() => Some(a + b), _ => None };
    ch["gear"][i].set("qty", qi);
    if let Some(t) = rounds { ch["gear"][i].set("rounds", t); }
    add_paid(&mut ch["gear"][i], &src);
    // j's accessories: each matches one of i's (same key apart from the host); their payments join it
    let mine: Vec<usize> = on.iter().filter(|(_, &h)| h == i).map(|(&a, _)| a).collect();
    let theirs: Vec<usize> = on.iter().filter(|(_, &h)| h == j).map(|(&a, _)| a).collect();
    let bare = |k: usize| keys[k].split("|on#").next().unwrap_or("").to_string();
    let mut used = vec![];
    for &b in &theirs {
        if let Some(&a) = mine.iter().find(|&&a| !used.contains(&a) && bare(a) == bare(b)) { used.push(a); let s = ch["gear"][b].clone(); add_paid(&mut ch["gear"][a], &s); }
    }
    let mut gone = theirs; gone.push(j); gone.sort_unstable_by(|a, b| b.cmp(a));
    for k in gone { ch["gear"].lm().remove(k); }
    Some(i)
}

/// fitting an accessory to a stack: on all of its items, or split one off and fit it to that one (user's choice, Dec 2026)
fn ask_fit(app: &mut App, what: &str, host: usize, on_all: Act, split: Act) {
    let h = &app.ch["gear"][host];
    let q = qty_of(h);
    app.dialogs.push(Dlg::Ask { title: "Fit to a stack".into(),
        text: format!("{} is a stack of {q}. Fit {what} to all {q} (one on each, bought {q} times), or split one off and fit it to that one?", h["name"].py()),
        buttons: vec![(format!("On all {q}"), on_all), ("Split one off".into(), split), ("Cancel".into(), Act::Nothing)] });
}

/// a dialog's answer: fit row `i` to host `j` (`split`: split one off the host first)
pub fn fit_row(app: &mut App, i: usize, j: usize, split: bool) {
    let (mut i, mut j) = (i, j);
    if split { let (k, added) = split_one(&mut app.ch, j); if i >= k { i += added; } j = k; }
    let k = rules::attach_accessory(&mut app.ch, i, j);
    app.st.o_sel = Some(k);
}

/// a dialog's answer: buy `name` fitted to host `j` (`split`: split one off the host first)
pub fn buy_fitted(app: &mut App, name: &str, j: usize, split: bool) {
    let j = if split { split_one(&mut app.ch, j).0 } else { j };
    add_to(app, name, Some(j));
}

pub(crate) fn gear_remove(app: &mut App, i: usize) {
    let it = app.ch["gear"][i].clone();
    if app.career() && it["name"].truthy() {
        let fitted: Vec<usize> = rules::mounted_on(&app.ch).iter().filter(|(_, &h)| h == i).map(|(&k, _)| k).collect();
        if !fitted.is_empty() {          // accessories / vehicle mods fitted to it: do they go with it?
            let names: Vec<String> = fitted.iter().map(|&k| app.ch["gear"][k]["name"].py()).collect();
            app.dialogs.push(Dlg::Ask { title: "Accessories / mods".into(),
                text: format!("{} has these fitted: {}.\n\nDo they go with it? (No keeps them, detached, to fit to something else.)", it["name"].py(), names.join(", ")),
                buttons: vec![("Yes".into(), Act::GearRemove { i, with_fitted: Some(true) }), ("No".into(), Act::GearRemove { i, with_fitted: Some(false) }), ("Cancel".into(), Act::Nothing)] });
            return;
        }
        gear_remove_price(app, i, None);
        return;
    }
    app.ch["gear"].lm().remove(i);
    app.st.o_sel = None;
}

/// Career mode: what the item was sold for; the sale goes in the nuyen log, what was paid for gear bought in play stays spent
pub fn gear_remove_price(app: &mut App, i: usize, with_fitted: Option<bool>) {
    let fitted: Vec<usize> = rules::mounted_on(&app.ch).iter().filter(|(_, &h)| h == i).map(|(&k, _)| k).collect();
    let mut gone = vec![i];
    match with_fitted { Some(true) => gone.extend(fitted), Some(false) => for k in fitted { app.ch["gear"][k]["contents"] = V::from(""); }, None => {} }
    let paid = pysum(gone.iter().map(|&k| {
        let x = &app.ch["gear"][k];
        if !x["in_play"].truthy() { n(&x["play_paid"]) } else if !x["paid"].blank() { n(&x["paid"]) } else if k < app.r["gear"].len() { app.r["gear"][k]["total"].clone() } else { V::Int(0) }
    }).collect::<Vec<_>>().iter());
    let it = &app.ch["gear"][i];
    let label = it["label"].s().trim().to_string();
    let with: Vec<String> = gone[1..].iter().map(|&k| app.ch["gear"][k]["name"].py()).collect();
    let name = format!("{}{}{}", it["name"].py(), if label.is_empty() { String::new() } else { format!(" ({label})") }, if with.is_empty() { String::new() } else { format!(" with {}", with.join(", ")) });
    app.dialogs.push(Dlg::Price { title: "Remove in play".into(), text: format!("<p><b>{name}</b></p><p>What was it sold for?</p>"), label: "Sold for:".into(), amount: 0,
        none: false, none_label: "Traded / given away / lost (0¥)".into(), then: PriceThen::Sell { gone, paid, name } });
}

pub fn price_done(app: &mut App, then: PriceThen, amount: i64) {
    match then {
        PriceThen::Buy { name, host } => buy(app, &name, host, Some(amount)),
        PriceThen::Sell { mut gone, paid, name } => {
            let desc = format!("{}{}", if amount != 0 { format!("Sold {name}") } else { format!("Traded / gave away / lost {name}") },
                               if paid.truthy() { format!(" (bought in play for {})", money(&paid)) } else { String::new() });
            log_add(&mut app.ch, None, Some(d! {"date" => "", "desc" => desc, "income" => if amount != 0 { V::Int(amount) } else { V::from("") },
                                                "expense" => if paid.truthy() { paid } else { V::from("") }, "from_page" => "Gear"}));
            gone.sort_unstable_by(|a, b| b.cmp(a));
            for k in gone { app.ch["gear"].lm().remove(k); }
            app.st.o_sel = None;
        }
        PriceThen::Repair { row, name } => {
            if row < app.ch["gear"].len() { app.ch["gear"][row].set("damage", 0); }
            if amount > 0 {
                log_add(&mut app.ch, None, Some(d! {"date" => "", "desc" => format!("Repaired {name}"), "income" => "", "expense" => amount, "from_page" => "Condition"}));
                app.preconfirmed = true;          // the dialog already asked
            }
        }
    }
}

// ============================================================================================== Advanced Options
pub(crate) fn extras(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let career = app.career();
    ui.heading("Advanced options");
    undo_spend(app, ui, "karma");
    // transhumanism has its own page (user's request, Dec 2026)
    // Game master's rulings (user's request, Dec 2026): table rulings that change the rules; the first is how many shields count toward
    // Defense Rating
    ui.group(|ui| {
        ui.strong("Game master's rulings");
        ui.hint("Rulings your game master makes that change the rules. Each one applies to this character only.");
        ui.label("Shields");
        ui.horizontal(|ui| {
            ui.label("Shields counting toward Defense Rating");
            if let Some(v) = int_value_b(ui, rules::shield_max(&app.ch), 0, 9,
                                         "The best ones count first: deployed wrist shields (+4), then hand-held ones (+2). Default 3; Body Shop p.49 says 2.", false) {
                app.ch.set("shield_max", v);
            }
        });
        ui.hint(format!("At most {} wrist shields either way. Default 3; Body Shop p.49 says two.", rules::WRIST_MAX));
    });
    // the optional rules (builder/gm_rules.py; user's request, Dec 2026): off by default, a checkbox each with its explanation; the
    // books' optional rules and the table's house rules apart (user's request, Dec 2026), each with Turn all on / off
    let rules_ = rules::gm_rules();
    ui.group(|ui| {
        ui.strong("Optional rules");
        let on = rules_.iter().filter(|g| rules::gm_on(&app.ch, g["key"].s())).count();
        ui.horizontal(|ui| {
            ui.label(format!("{on} of {} optional rules on", rules_.len()));
            if ui.button("Turn all on").tip("Turns every optional rule on, from the books and house rules").clicked() { set_all_gm(&mut app.ch, true, None); }
            if ui.button("Turn all off").tip("Back to the book: every optional rule off").clicked() { set_all_gm(&mut app.ch, false, None); }
        });
        ui.hint("All off by default. \"Changes the build\" rules change what the builder works out; \"shows figures\" rules add figures to \
                 the Summary page and the printed sheet.");
    });
    for o in rules::gm_origins() {
        let (origin, title) = (o[0].s(), o[1].s());
        ui.group(|ui| {
            ui.strong(title);
            let mine: Vec<&V> = rules_.iter().filter(|g| g["origin"].s() == origin).collect();
            let on = mine.iter().filter(|g| rules::gm_on(&app.ch, g["key"].s())).count();
            ui.horizontal(|ui| {
                ui.label(format!("{on} of {} on", mine.len()));
                if ui.button("Turn these on").clicked() { set_all_gm(&mut app.ch, true, Some(origin)); }
                if ui.button("Turn these off").clicked() { set_all_gm(&mut app.ch, false, Some(origin)); }
            });
            let mut sec = "";
            for g in mine {
                if g["section"].s() != sec { sec = g["section"].s(); ui.label(sec); }
                let key = g["key"].s();
                let mut b = rules::gm_on(&app.ch, key);
                if ui.checkbox(&mut b, &format!("{} ({})", g["title"].s(), g["src"].s())) { set_gm(&mut app.ch, key, b); }
                let kind = match g["kind"].s() { "calc" => "Changes the build.", _ => "Shows figures." };
                ui.hint(format!("{} {kind}", g["text"].s()));
            }
        });
    }
    ui.group(|ui| {
        ui.strong("Shadowrun Missions play (Missions Guide v2.4 p.11, Spending Karma)");
        let off = career || app.ch["manual"].truthy();          // creation limits: ignored in career mode / with manual entry
        ui.enabled(!off, |ui| {
            check(ui, &mut app.ch["missions"], "Apply the Shadowrun Missions creation limits");
            // each limit on or off (user's request, Dec 2026): ch["missions_skip"] lists the ones left out
            let all_on = app.ch["missions"].truthy();
            ui.grid(true, |ui| {
                for h in ["Use", "Missions limit", "Max", "This character", "Status"] { ui.strong(h); }
                ui.end_row();
                for m in r["missions"].l() {
                    let t = m["limit"].py();
                    let mut on = V::Bool(m["on"].truthy());
                    ui.enabled(all_on, |ui| {
                        if check(ui, &mut on, "") {
                            let mut sk: Vec<V> = app.ch["missions_skip"].l().iter().filter(|x| x.s() != t).cloned().collect();
                            if !on.truthy() { sk.push(V::from(t.as_str())); }
                            app.ch.set("missions_skip", V::List(sk));
                        }
                        ui.tip_last(&format!("Apply this limit ({t}, max {}). Untick to leave it out.", m["max"].py()));
                    });
                    ui.label(&t); ui.label(m["max"].py()); ui.label(num(&m["value"])); ui.status(m["status"].s()); ui.end_row();
                }
            });
            if off { ui.muted(if career { "Creation limits only: ignored in career mode" } else { "Ignored with manual entry" }); }
        });
        ui.hint("Missions also cap animalism at grade 2 (not tracked here), make spending Karma the last step (no Special Attribute Points after initiating or \
                  submerging), and drop any Karma above 5 when play starts.");
    });
    ui.group(|ui| {
        ui.strong("Notes");
        let mut s = app.ch["notes"].py().replace("None", "");
        if ui.multiline(&mut s, "Background, appearance, anything else…", 6) {
            app.ch["notes"] = V::Str(s);
        }
    });
}

// ============================================================================================== Summary & Validation
pub(crate) const DERIVED: [&str; 11] = ["Initiative", "Defense Rating (Body + armor)", "Attack Rating, unarmed", "Composure (WIL+CHA)", "Judge Intentions (WIL+INT)",
                             "Memory (LOG+INT)", "Lift/Carry (BOD+WIL)", "Physical boxes", "Stun boxes", "Overflow boxes", "Matrix attribute restriction"];
pub(crate) fn summary(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let career = app.career();
    let legal = r["legal"].truthy();
    ui.banner(if legal { "Character is legal ✔" } else { "Not legal yet — see the checks below" }, if legal { OK_FG } else { BAD_FG }, if legal { OK_BG } else { BAD_BG }, 22.0);
    ui.side(|ui| {
        ui.col(|ui| {
        // in career mode the creation budget is history: show what the character has now (user's request, Dec 2026)
        if career {
            ui.group(|ui| {
                ui.strong("In play (Career page)");
                ui.grid(false, |ui| {
                    let c = &r["career"];
                    ui.label("Karma available"); ui.strong(num(&c["karma"]["available"])); ui.end_row();
                    ui.label("Total Karma earned (TKE)"); ui.label(num(&c["karma"]["tke"])); ui.end_row();
                    ui.label("Nuyen balance"); ui.strong(money(&c["nuyen"]["balance"])); ui.end_row();
                });
            });
        }
        if !career {
        ui.group(|ui| {
            ui.strong("Karma");
            ui.grid(false, |ui| {
                for (k, label) in [("start", "Starting Karma"), ("neg_bonus", "+ Negative quality bonus"), ("pos_cost", "− Positive quality cost"),
                                   ("attributes", "− Attributes raised with Karma"), ("skills", "− Skills and specializations"), ("knowledge", "− Extra knowledge skills (3 each)"),
                                   ("other_costs", "− Metavariant, martial arts, spells, transhuman, initiation")] { ui.label(label); ui.label(num(&r["karma"][k])); ui.end_row(); }
                ui.label("− Karma converted to nuyen");
                ui.enabled(!career, |ui| { int(ui, &mut app.ch["karma_to_nuyen"], 0, 50, false); });
                if career { ui.tip_last("Career mode: use Work for the Man / Work for the People on the Career page"); }
                ui.end_row();
                ui.label("− Other Karma spent (GM-approved)"); int(ui, &mut app.ch["other_karma"], 0, 200, false); ui.end_row();
                ui.strong("Karma remaining"); ui.strong(num(&r["karma"]["remaining"])); ui.end_row();
                ui.label(""); ui.status(r["karma_status"].s()); ui.end_row();
            });
        });
        ui.group(|ui| {
            ui.strong("Nuyen");
            ui.grid(false, |ui| {
                for (k, label) in [("resources", "Resources"), ("from_karma", "+ From Karma (2,000¥ each; 5,000¥ with In Debt)"), ("gear", "− Gear"), ("lifestyle", "− Lifestyle")] {
                    ui.label(label); ui.label(money(&r["nuyen"][k])); ui.end_row();
                }
                ui.strong("Nuyen remaining"); ui.strong(money(&r["nuyen"]["remaining"])); ui.end_row();
                ui.label(""); ui.status(r["nuyen_status"].s()); ui.end_row();
            });
        });
        }
        ui.group(|ui| {
            ui.strong("Essence and Magic");
            ui.grid(false, |ui| {
                ui.label("Essence").tip(&attr_tip("Essence")); ui.strong(ess(&r["essence"])); ui.end_row();
                ui.label("Magic/Resonance after Essence loss"); ui.label(num(&r["magic_after_essence"])); ui.end_row();
                ui.label(""); ui.status(r["essence_status"].s()); ui.end_row();
            });
        });
        });
        ui.col(|ui| {
        ui.group(|ui| {
            ui.strong("Derived stats (Core p.67, p.38) · hover a value for how it was worked out");
            ui.grid(false, |ui| {
                for k in DERIVED {
                    ui.label(k).tip(&r["derived_how"][k].py());          // the label too (user's request, Dec 2026)
                    ui.strong(num(&r["derived"][k])).tip(&r["derived_how"][k].py());          // how it was worked out
                    ui.end_row();
                    if k == "Initiative" {          // the actions the Initiative dice give (Core p.40; user's request, Dec 2026)
                        let d = rules::init_dice(&r);
                        let how = rules::combat_actions_how_x(d, "Initiative", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch));
                        ui.label("Actions per combat round").tip(&how); ui.strong(rules::combat_actions_x(d, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch))).tip(&how); ui.end_row();
                    }
                }
            });
        });
        if !r["gm_show"].l().is_empty() {          // figures for the game master's optional rules (Advanced options)
            ui.group(|ui| {
                ui.strong("Optional rules (Advanced options)");
                ui.grid(false, |ui| {
                    for x in r["gm_show"].l() { ui.label(x[0].s()); ui.label(x[1].s()); ui.end_row(); }
                });
            });
        }
        ui.group(|ui| {
            ui.strong("Validation");
            ui.grid(true, |ui| {
                ui.strong("Check"); ui.strong("Status"); ui.end_row();
                for c in r["checks"].l() { ui.label(c[0].py()); ui.status(c[1].s()); ui.end_row(); }
            });
        });
        });
    });
}

// ============================================================================================== Career
pub(crate) fn career(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let fin = app.career();
    let c = &r["career"];
    let part = app.st.part;          // the classic interface draws the page in parts (0: all)
    let (p_head, p_karma, p_rat) = (part == 0 || part == 1, part == 0 || part == 2, part == 0 || part == 4);
    if p_head {
    ui.heading("Career");
    if fin {
        ui.hint("Log Karma earned on runs and what you spend it on (costs from Core p.68-69), and nuyen in and out. Gear bought in play is paid from the nuyen balance \
                  and isn't held to the Avail 6 limit.");
    } else {
        ui.hint("Finish creation once the character is legal, then log Karma earned on runs and what you spend it on (costs from Core p.68-69), and nuyen in and out. Gear \
                  ticked 'Bought in play' on the Gear page is paid from the career balance and isn't held to the Avail 6 limit. Up to 5 Karma and 5,000¥ carry over from creation.");
    }
    ui.horizontal(|ui| {
        let mut f = fin;
        if ui.enabled(!fin, |ui| ui.checkbox(&mut f, "Creation finished")) && f { app.dialogs.push(Dlg::Finish { conv: i64::MIN, sure: false }); }
        ui.space(20.0);
        ui.label("Date play started:");
        date(ui, &mut app.ch["career"]["start_date"]);
        ui.space(20.0);
        if fin { ui.status(if c["status"].s() == "In play" { "OK" } else { c["status"].s() }); if c["status"].s() == "In play" { ui.label("In play"); } }
        else { ui.italic(c["status"].py()); }
    });
    ui.side(|ui| {
        ui.col(|ui| ui.group(|ui| {
            ui.strong("Karma");
            ui.grid(false, |ui| {
                for (k, label) in [("carried", "Carried over from creation (max 5)"), ("earned", "Earned in play"), ("spent", "Spent in play (rows marked OK)"),
                                   ("available", "Karma available"), ("tke", "Total Karma Earned (TKE)")] { ui.label(label); ui.label(num(&c["karma"][k])); ui.end_row(); }
                ui.label(""); ui.status(c["karma_status"].s()); ui.end_row();
            });
        }));
        ui.col(|ui| ui.group(|ui| {
            ui.strong("Nuyen");
            ui.grid(false, |ui| {
                for (k, label) in [("carried", "Carried over (max 5,000¥)"), ("income", "Income"), ("expenses", "Expenses"), ("gear", "Gear bought in play"), ("balance", "Balance")] {
                    ui.label(label); ui.label(money(&c["nuyen"][k])); ui.end_row();
                }
                ui.label(""); ui.status(c["nuyen_status"].s()); ui.end_row();
            });
        }));
        ui.col(|ui| ui.group(|ui| {
            ui.strong("Grades");
            ui.grid(false, |ui| {
                // initiation or submersion, whichever the character can use; nothing for a Mundane (user's request, Dec 2026)
                if r["init_kind"].s() != rules::DASH { ui.label(format!("{} grade", r["init_kind"].py())); ui.label(num(&c["initiation"])); ui.end_row(); }
                ui.label("Transhumanism"); ui.label(num(&c["transhuman"])); ui.end_row();
                ui.label("Essence").tip(&attr_tip("Essence")); ui.label(ess(&c["essence"])); ui.end_row();
            });
        }));
        // Reputation and Heat (Core p.235-237; user's request, Dec 2026; app only): set by the game master after each session
        if fin {
            let (mut bribe, mut low) = (false, false);
            ui.col(|ui| ui.group(|ui| {
                ui.strong("Reputation and Heat");
                ui.grid(false, |ui| {
                    ui.label("Reputation"); int(ui, &mut app.ch["career"]["reputation"], -99, 99, false);
                    ui.tip_last("Changes right after the actions that earn it (Core p.235). It can add to the Heat roll when above 10 or below −10."); ui.end_row();
                    ui.label(""); ui.label(rules::reputation_effect(n(&app.ch["career"]["reputation"]).int())); ui.end_row();
                    ui.label("Heat"); int(ui, &mut app.ch["career"]["heat"], 0, 99, false);
                    ui.tip_last("After a session the game master rolls for Heat: +1, or +2 on 15 or more (Core p.236)."); ui.end_row();
                    for e in rules::heat_effects(n(&app.ch["career"]["heat"]).int()) { ui.label(""); ui.label(e); ui.end_row(); }
                });
                ui.horizontal(|ui| {
                    let h = n(&app.ch["career"]["heat"]).int();
                    bribe = ui.button_e(h > 0, "Pay a bribe (1,000¥)").tip("Each 1,000¥ in bribes takes 1 off one person's Heat (Core p.237): goes on the nuyen log").clicked();
                    low = ui.button_e(h > 0, "Lie low a month").tip("A month without shadowrunning takes 1 off Heat, at most 3 a year (Core p.237)").clicked();
                });
                ui.hint("Also lowers Heat (Core p.237): a major favor from a law enforcement or security contact with Connection 3+ (Heat −2, that contact's Loyalty −1), or pinning a crime on a fall guy (at least −3).");
            }));
            if bribe {
                let h = n(&app.ch["career"]["heat"]).int();
                app.ch["career"].set("heat", h - 1);
                log_add(&mut app.ch, None, Some(d! {"date" => "", "desc" => "Bribe: Heat −1", "income" => "", "expense" => 1000, "from_page" => "Career"}));
            }
            if low { let h = n(&app.ch["career"]["heat"]).int(); app.ch["career"].set("heat", (h - 1).max(0)); }
        }
    });
    }
    // one log for Karma and nuyen (user's request, Dec 2026): a line has a Karma part, a nuyen part or both. Saved as the two logs
    // as before, a line's rows sharing an "entry" number (log_entries()), so the rules, the spreadsheet and older files are unchanged.
    ui.strong("Karma and Nuyen log");
    ui.hint("What came in and went out: fill in Karma, nuyen or both on a line (e.g. a run's pay, a bribe). What's bought or sold on the other \
              pages is listed below it (Spent on other pages).");
    fn numfield(ui: &mut Ui, v: &mut V, hint_: &str) -> bool {
        let mut s = if v.is_none() { String::new() } else { v.py() };
        if ui.text_s(&mut s, hint_, 60.0) {
            let t = s.trim();
            if t.is_empty() { *v = V::from(""); } else if let Ok(iv) = t.parse::<i64>() { *v = V::Int(iv); } else if let Ok(f) = t.parse::<f64>() { *v = V::Float(f); }
            true
        } else { false }
    }
    // two lists (user's request, Dec 2026): this log only adds or takes away Karma and nuyen; what the other pages spend is listed below, read-only
    let all_entries = log_entries(&app.ch);
    let page_line = |ch: &V, (k, nn): (Option<usize>, Option<usize>)| k.is_some_and(|k| is_page_spend(&ch["career"]["karma_log"][k], true))
        || nn.is_some_and(|n| is_page_spend(&ch["career"]["nuyen_log"][n], false));
    let entries: Vec<(Option<usize>, Option<usize>)> = all_entries.iter().copied().filter(|&e| !page_line(&app.ch, e)).collect();
    let spends: Vec<(Option<usize>, Option<usize>)> = all_entries.iter().copied().filter(|&e| page_line(&app.ch, e)).collect();
    if p_karma {          // the Karma and Nuyen log (part 2)
    let mut del: Option<(Option<usize>, Option<usize>)> = None;
    let mut edited = false;
    let mut add_k: Vec<(usize, V)> = vec![];          // a Karma part for the line whose nuyen row is .0
    let mut add_n: Vec<(usize, V)> = vec![];          // a nuyen part for the line whose Karma row is .0
    ui.grid(true, |ui| {
        // only what came in and went out (user's request, Dec 2026): what a Karma line bought (Spend on, What, From, To) stays in the row,
        // written by the page it was bought on, and isn't shown as columns
        for h in ["Date", "Run / reason", "Karma earned", "Karma spent", "Income", "Expense", "Status", ""] { ui.strong(h); }
        ui.end_row();
        for &(k, nn) in &entries {
            // date and reason: shared by the line's parts
            let src = match k { Some(k) => app.ch["career"]["karma_log"][k].clone(), None => app.ch["career"]["nuyen_log"][nn.unwrap()].clone() };
            let mut when = src["date"].clone();
            let mut why = if k.is_some() { src["reason"].clone() } else { src["desc"].clone() };
            if date(ui, &mut when) | text(ui, &mut why, "", 300.0) {
                edited = true;
                if let Some(k) = k { let e = &mut app.ch["career"]["karma_log"][k]; e.set("date", when.clone()); e.set("reason", why.clone()); }
                if let Some(n) = nn { let e = &mut app.ch["career"]["nuyen_log"][n]; e.set("date", when.clone()); e.set("desc", why.clone()); }
            }
            // the Karma part (a blank one until something is typed in it)
            let rr = k.map(|k| c["karma_rows"][k].clone()).unwrap_or(V::None);
            let mut e = match k { Some(k) => app.ch["career"]["karma_log"][k].clone(), None => blank_karma_row() };
            let mut hit = numfield(ui, &mut e["earned"], "");
            // Karma spent: a purchase made on another page has its cost worked out (fixed here); any other line takes an amount
            let typ = e["type"].py();
            if k.is_some() && !typ.is_empty() && typ != "Other" {
                let bought = format!("{typ}{}{}: {} Karma (Core p.68-69)", if e["what"].truthy() { format!(" {}", e["what"].py()) } else { String::new() },
                                     if e["to"].truthy() { format!(", {} → {}", num(&rr["from"]), e["to"].py()) } else { String::new() }, num(&rr["used"]));
                ui.strong(num(&rr["used"])).tip(&bought);
            } else {
                let mut spent = e["override"].clone();
                if numfield(ui, &mut spent, "") {
                    hit = true;
                    e.set("type", if spent.is_none() || spent.py().is_empty() { "" } else { "Other" });
                    e.set("override", spent);
                }
            }
            // the nuyen part
            let mut ne = match nn { Some(n) => app.ch["career"]["nuyen_log"][n].clone(), None => blank_nuyen_row() };
            let mut n_hit = numfield(ui, &mut ne["income"], "");
            n_hit |= numfield(ui, &mut ne["expense"], "");
            // a problem with a Karma purchase (e.g. above the attribute's maximum); nothing when all is well
            let st = rr["status"].py();
            if k.is_some() && !(st.is_empty() || st == "OK" || st == "None" || st == rules::DASH) { ui.status(&st); } else { ui.label(""); }
            if hit {
                edited = true;
                match k { Some(k) => app.ch["career"]["karma_log"][k] = e, None => { e.set("date", when.clone()); e.set("reason", why.clone()); add_k.push((nn.unwrap(), e)); } }
            }
            if n_hit {
                let mut e = ne;
                edited = true;
                match nn { Some(n) => app.ch["career"]["nuyen_log"][n] = e, None => { e.set("date", when.clone()); e.set("desc", why.clone()); add_n.push((k.unwrap(), e)); } }
            }
            if ui.button(X).tip("Remove this line (its Karma and nuyen parts)").clicked() { del = Some((k, nn)); }
            ui.end_row();
        }
    });
    // a part typed into a line that hadn't one: a row of its own log, with the line's entry number
    for (n, mut e) in add_k {
        let id = entry_of(&mut app.ch, "nuyen_log", n);
        e.set("entry", id);
        app.ch["career"]["karma_log"].push(e);
    }
    for (k, mut e) in add_n {
        let id = entry_of(&mut app.ch, "karma_log", k);
        e.set("entry", id);
        app.ch["career"]["nuyen_log"].push(e);
    }
    // a part emptied on a line that has the other one goes away
    if edited {
        let (mut dk, mut dn) = (vec![], vec![]);
        for (k, nn) in log_entries(&app.ch) {
            if let (Some(k), Some(n)) = (k, nn) {
                let (ke, ne) = (&app.ch["career"]["karma_log"][k], &app.ch["career"]["nuyen_log"][n]);
                let blank = |v: &V| v.is_none() || v.py().trim().is_empty();
                if ["earned", "type", "what", "to", "override"].iter().all(|f| blank(&ke[*f])) { dk.push(k); }
                else if ["income", "expense"].iter().all(|f| blank(&ne[*f])) { dn.push(n); }
            }
        }
        dk.sort_unstable_by(|a, b| b.cmp(a)); dn.sort_unstable_by(|a, b| b.cmp(a));
        for k in dk { app.ch["career"]["karma_log"].lm().remove(k); }
        for n in dn { app.ch["career"]["nuyen_log"].lm().remove(n); }
    }
    if let Some((k, nn)) = del {
        if let Some(k) = k { app.ch["career"]["karma_log"].lm().remove(k); }
        if let Some(n) = nn { app.ch["career"]["nuyen_log"].lm().remove(n); }
    }
    ui.horizontal(|ui| {
        if ui.button("Add log entry").tip("A new line: fill in its Karma part, its nuyen part or both").clicked() { log_add(&mut app.ch, Some(blank_karma_row()), None); }
        if ui.button_e(fin, "Work for the Man / Work for the People…")
            .tip("Career mode: trade 1 Karma for 2,000¥ or 2,000¥ for 1 Karma, once between adventures (Missions Guide p.20)").clicked() {
            app.dialogs.push(Dlg::Convert { to_nuyen: true });
        }
    });
    }
    if p_rat {          // spent on other pages (part 4)
    // what the other pages spent (and gear sold): read-only here; undone with the Undo buttons
    ui.strong("Spent on other pages");
    ui.hint("Read-only: Karma and nuyen used on the other pages, and what for. Change them where they were bought (or undo the last one here).");
    let mut tot_k = V::Int(0);
    let mut tot_n = V::Int(0);
    ui.grid(true, |ui| {
        for h in ["Date", "What for", "Page", "Karma", "Nuyen", "Status"] { ui.strong(h); }
        ui.end_row();
        for &(k, nn) in &spends {
            let (row, kr) = match k { Some(k) => (app.ch["career"]["karma_log"][k].clone(), c["karma_rows"][k].clone()), None => (app.ch["career"]["nuyen_log"][nn.unwrap()].clone(), V::None) };
            ui.label(row["date"].py());
            ui.label(if k.is_some() { row["reason"].py() } else { row["desc"].py() });
            ui.label(spend_page(&row));
            let karma = match k { Some(_) => n(&row["earned"]) - &kr["used"], None => V::Int(0) };
            let nuyen = match nn { Some(nj) => { let x = &app.ch["career"]["nuyen_log"][nj]; n(&x["income"]) - n(&x["expense"]) } None => V::Int(0) };
            ui.label(if karma.truthy() { num(&karma) } else { String::new() });
            ui.label(if nuyen.truthy() { money(&nuyen) } else { String::new() });
            let st = kr["status"].py();
            if !(st.is_empty() || st == "OK" || st == "None" || st == rules::DASH) { ui.status(&st); } else { ui.label(""); }
            tot_k = &tot_k + &karma; tot_n = &tot_n + &nuyen;
            ui.end_row();
        }
        // gear bought in play (Gear page): what was paid, or the book price
        for (i, g) in app.ch["gear"].l().iter().enumerate() {
            let rg = &r["gear"][i];
            if !(g["in_play"].truthy() && fin && rg["found"].truthy()) { continue; }
            let cost = if g["paid"].blank() { rg["total"].clone() } else { n(&g["paid"]) };
            let mut what = format!("Bought {}", g["name"].py());
            if g["label"].truthy() { what = format!("{what} \u{201c}{}\u{201d}", g["label"].py()); }
            if n(&g["qty"]) > 1 { what = format!("{what} ×{}", num(&g["qty"])); }
            ui.label(""); ui.label(what); ui.label("Gear"); ui.label("");
            ui.label(if cost.truthy() { money(&(V::Int(0) - &cost)) } else { String::new() }); ui.label("");
            tot_n = &tot_n - &cost;
            ui.end_row();
        }
        // more bought in play of gear from creation (play_qty units, paid play_paid)
        for (i, g) in app.ch["gear"].l().iter().enumerate() {
            if !(fin && !g["in_play"].truthy() && n(&g["play_qty"]) > 0 && r["gear"][i]["found"].truthy()) { continue; }
            let cost = if g["play_paid"].blank() { &r["gear"][i]["unit"] * &n(&g["play_qty"]) } else { n(&g["play_paid"]) };
            ui.label(""); ui.label(format!("Bought {} more {}", num(&g["play_qty"]), g["name"].py())); ui.label("Gear"); ui.label("");
            ui.label(if cost.truthy() { money(&(V::Int(0) - &cost)) } else { String::new() }); ui.label("");
            tot_n = &tot_n - &cost;
            ui.end_row();
        }
    });
    if spends.is_empty() && !app.ch["gear"].l().iter().any(|g| g["in_play"].truthy()) { ui.hint("Nothing yet."); }
    ui.horizontal(|ui| {
        ui.label(format!("Karma: {} · Nuyen: {}", num(&tot_k), money(&tot_n)));
        ui.space(20.0);
        undo_spend(app, ui, "karma");
        undo_spend(app, ui, "nuyen");
    });
    }
}

/// a log row written by another page (a raise, a quality, a grade, a gear sale, the custom deck's Karma, a lock marker):
/// listed under "Spent on other pages", not in the editable log. Older rows: a Karma row with a purchase type.
fn is_page_spend(row: &V, karma: bool) -> bool {
    row["from_page"].truthy() || (karma && !matches!(row["type"].s(), "" | "Other"))
}
/// the page a log row came from
fn spend_page(row: &V) -> String {
    if row["from_page"].truthy() { return row["from_page"].py(); }
    match row["type"].s() {
        "Attribute" | "Burn Edge" => "Attributes", "Active skill" | "Knowledge skill" | "Specialization" | "Expertise" => "Skills",
        "Positive quality" | "Remove negative quality" => "Qualities", "Spell" | "Complex form" => "Magic",
        "Initiation" | "Submersion" | "Transhumanism" => "Advanced options", _ => "",
    }.into()
}
/// a priority category's hover text: what each letter A-E gives in it (Core p.62 priority table), with the character's own
/// metatype and Magic / Resonance type picked out
pub fn prio_tip(key: &str, ch: &V) -> String {
    let dt = rules::data();
    let letters = ["A", "B", "C", "D", "E"];
    let row = |l: &str| dt.priority.get(l).clone();
    let mut lines: Vec<String> = vec![];
    match key {
        "attributes" => { lines.push("Attribute points by priority:".into()); for l in letters { lines.push(format!("{l}: {} points", row(l)["attr"].py())); } }
        "skills" => { lines.push("Skill points by priority:".into()); for l in letters { lines.push(format!("{l}: {} points", row(l)["skills"].py())); } }
        "resources" => { lines.push("Starting nuyen by priority:".into()); for l in letters { lines.push(format!("{l}: {}", money(&row(l)["resources"]))); } }
        "metatype" => {
            lines.push("Adjustment points by priority (metatypes available at each letter):".into());
            for l in letters {
                // the five core metatypes, grouped by what they get at this letter
                let mut by: Vec<(String, Vec<&str>)> = vec![];
                for m in ["Human", "Elf", "Dwarf", "Ork", "Troll"] {
                    let v = &dt.metatype[m][l];
                    if v.is_none() { continue; }
                    match by.iter_mut().find(|(x, _)| *x == v.py()) { Some((_, ms)) => ms.push(m), None => by.push((v.py(), vec![m])) }
                }
                let txt: Vec<String> = by.iter().map(|(v, ms)| format!("{} {v}", ms.join(", "))).collect();
                lines.push(format!("{l}: {}", if txt.is_empty() { rules::DASH.to_string() } else { txt.join(" · ") }));
            }
            let m = &dt.metatype[ch["metatype"].s()];
            if m.is_dict() {
                let own: Vec<String> = letters.iter().map(|l| format!("{l} {}", if m[*l].is_none() { rules::DASH.to_string() } else { m[*l].py() })).collect();
                lines.push(format!("{} (yours): {}", m["name"].py(), own.join(", ")));
            }
            lines.push("Metavariants have their own numbers; — = not available at that letter.".into());
        }
        _ => {
            lines.push("Magic / Resonance rating by priority:".into());
            let types = ["Full Magician", "Aspected Magician", "Mystic Adept", "Adept", "Technomancer"];
            for l in letters {
                if l == "E" { lines.push("E: Mundane only".into()); continue; }
                let txt: Vec<String> = types.iter().filter(|t| !row(l)[**t].is_none()).map(|t| format!("{t} {}", row(l)[*t].py())).collect();
                lines.push(format!("{l}: {}", txt.join(" · ")));
            }
            if ch["magic_type"].truthy() && ch["magic_type"].s() != "Mundane" { lines.push(format!("Yours: {}", ch["magic_type"].py())); }
        }
    }
    if ch["method"].s() == "Sum-to-Ten" { lines.push("Sum-to-Ten (Companion p.27): A costs 4, B 3, C 2, D 1, E 0; the five must total 10.".into()); }
    if ch["method"].s() == "Point Buy" { lines.push("Point Buy doesn't use priorities (Companion p.28-29).".into()); }
    lines.join("\n")
}
fn blank_karma_row() -> V { d! {"date" => "", "reason" => "", "earned" => "", "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""} }
fn blank_nuyen_row() -> V { d! {"date" => "", "desc" => "", "income" => "", "expense" => ""} }
/// the lines of the combined Karma and nuyen log: (Karma row, nuyen row), at least one of them. Rows sharing an "entry" number are
/// one line; a row without one (older files) is a line of its own. Lines in entry order (rows without one first: the Karma log's,
/// then the nuyen log's, in their own order), so a new line goes at the bottom.
pub fn log_entries(ch: &V) -> Vec<(Option<usize>, Option<usize>)> {
    let mut keyed: Vec<((i64, u8, usize), (Option<usize>, Option<usize>))> = vec![];
    let mut by_id: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for (kind, log) in [(0u8, "karma_log"), (1, "nuyen_log")] {
        for (i, x) in ch["career"][log].l().iter().enumerate() {
            let id = x["entry"].int();
            let slot = if id > 0 { by_id.get(&id).copied() } else { None };
            match slot {
                Some(s) => { if kind == 0 { keyed[s].1 .0 = Some(i) } else { keyed[s].1 .1 = Some(i) } }
                None => {
                    if id > 0 { by_id.insert(id, keyed.len()); }
                    keyed.push(((id, kind, i), if kind == 0 { (Some(i), None) } else { (None, Some(i)) }));
                }
            }
        }
    }
    keyed.sort_by_key(|x| x.0);
    keyed.into_iter().map(|x| x.1).collect()
}
/// the next entry number of the combined log
pub fn next_entry(ch: &V) -> i64 {
    ch["career"]["karma_log"].l().iter().chain(ch["career"]["nuyen_log"].l().iter()).map(|x| x["entry"].int()).max().unwrap_or(0).max(0) + 1
}
/// a row's entry number; a row without one (an older file) first numbers every line in the order shown, so none moves
fn entry_of(ch: &mut V, log: &str, i: usize) -> i64 {
    let id = ch["career"][log][i]["entry"].int();
    if id > 0 { return id; }
    for (n, (k, nn)) in log_entries(ch).into_iter().enumerate() {
        if let Some(k) = k { ch["career"]["karma_log"][k].set("entry", n as i64 + 1); }
        if let Some(j) = nn { ch["career"]["nuyen_log"][j].set("entry", n as i64 + 1); }
    }
    ch["career"][log][i]["entry"].int()
}
/// add one line to the combined log: a Karma row, a nuyen row or both, sharing a new entry number
pub fn log_add(ch: &mut V, karma: Option<V>, nuyen: Option<V>) {
    let id = next_entry(ch);
    if let Some(mut e) = karma { e.set("entry", id); ch["career"]["karma_log"].push(e); }
    if let Some(mut e) = nuyen { e.set("entry", id); ch["career"]["nuyen_log"].push(e); }
}

/// burn a point of Edge (Core p.48): a Burn Edge row on the Karma log (no Karma; the rules lower Edge by 1)
pub fn burn_edge(app: &mut App) {
    log_add(&mut app.ch, Some(d! {"date" => "", "reason" => "Burned a point of Edge (Core p.48)", "earned" => "", "type" => "Burn Edge",
        "what" => "Edge", "from" => "", "to" => "", "override" => ""}), None);
    app.msg("Edge burned: a Burn Edge line is on the Karma log");
}

/// Work for the Man / the People (Missions Guide p.20), on both logs; the dialog is the confirmation
pub fn convert_done(app: &mut App, to_nuyen: bool) {
    let (k, y) = (1, WORK_RATE);
    let ys = format!("{}¥", fmt_fixed(y as f64, 0, true));
    if to_nuyen {
        log_add(&mut app.ch, Some(d! {"date" => "", "reason" => format!("Work for the Man: {k} Karma → {ys} (Missions Guide p.20)"), "earned" => "", "type" => "Other",
            "what" => "", "from" => "", "to" => "", "override" => k}), Some(d! {"date" => "", "desc" => format!("Work for the Man ({k} Karma)"), "income" => y, "expense" => ""}));
    } else {
        log_add(&mut app.ch, Some(d! {"date" => "", "reason" => format!("Work for the People: {ys} → {k} Karma (Missions Guide p.20)"), "earned" => k, "type" => "",
            "what" => "", "from" => "", "to" => "", "override" => ""}), Some(d! {"date" => "", "desc" => format!("Work for the People ({k} Karma)"), "income" => "", "expense" => y}));
    }
    app.preconfirmed = true;          // the dialog already asked
}

/// "Are you sure?" for finishing creation: open issues block (except Karma / nuyen left over, which is lost), Karma <-> nuyen
/// conversion when those are the only problems, and the "can't be undone" box. Returns (Some(conv), sure) while open.
pub fn finish_dialog(app: &mut App, ui: &mut Ui, conv0: i64, sure0: bool) -> (Option<i64>, bool) {
    let r = app.r.clone();
    let rate = r.get_or("karma_nuyen_rate", V::Int(2000)).int();
    let (lo, hi) = rules::conversion_range(&app.ch, &r);
    let best = rules::best_conversion(&app.ch, &r);
    let (b0, _) = rules::finish_check(&r, 0);
    let other: Vec<String> = b0.iter().filter(|(t, _)| t != "Karma" && t != "Nuyen").map(|(t, _)| t.clone()).collect();
    let (kr, nr) = (r["karma"]["remaining"].clone(), r["nuyen"]["remaining"].clone());
    let shown = (kr > 5 || nr > 5000 || kr < 0 || nr < 0) && lo < hi && other.is_empty();
    let mut conv = if conv0 == i64::MIN { if shown { best } else { 0 } } else { conv0 };
    let mut sure = sure0;
    let mut result: Option<bool> = None;
    let grp = |x: i64| fmt_fixed(x as f64, 0, true);
    ui.title = "Finish creation?".into();
    ui.width = 620.0;
    ui.sized("Finish character creation and start career mode?", 17.0, ui::FG, true);
    ui.para("This can't be undone. The creation values are locked in, Karma and nuyen carry over, and from now on changes are logged on the Career page.");
    // the conversion box first (in this pass it may change the amount the lists below are worked out with)
    let conv_ui = |ui: &mut Ui, conv: &mut i64| {
        ui.horizontal(|ui| {
            ui.label(format!("Convert Karma to nuyen ({}¥ each{}):", grp(rate), if lo < 0 { "; negative turns nuyen back into Karma" } else { "" }));
            if let Some(v) = ui.spin(*conv, lo, hi) { *conv = v; }
            ui.label(if *conv > 0 { format!("= {}¥", grp(*conv * rate)) } else if *conv < 0 { format!("= {} Karma back, −{}¥", -*conv, grp(-*conv * rate)) } else { String::new() });
            if best != 0 && ui.button("Use suggestion").clicked() { *conv = best; }
        });
    };
    // the lists below have no inputs, so the conversion box gets the same ids here as where it's drawn
    let mut probe = Ui::new(ui.next_id(), ui.ev.clone());
    if shown { conv_ui(&mut probe, &mut conv); if probe.ev.is_none() { ui.ev = None; } }
    let (blockers, losses) = rules::finish_check(&r, conv);
    if !blockers.is_empty() {
        ui.colored("The character can't be finished yet. Fix these first:", BAD_FG, true);
        for (t, s) in &blockers { ui.para(format!("• {t}: {s}")); }
        if !other.is_empty() && (!losses.is_empty() || blockers.iter().any(|(t, _)| t == "Karma" || t == "Nuyen")) {
            ui.italic("Karma / nuyen can be converted here once the other issues are fixed.");
        }
    } else { ui.colored("No open issues.", OK_FG, true); }
    if !losses.is_empty() {
        ui.colored("These will be lost (at most 5 Karma, Core p.66, and 5,000¥, p.68, carry over):", WARN_FG, true);
        for x in &losses { ui.para(format!("• {x}")); }
    } else if blockers.is_empty() { ui.label("Nothing is lost."); }
    if r["manual"].truthy() { ui.italic("Manual entry: the Karma and nuyen typed on the Identity page carry over in full."); }
    if shown {
        let mut c2 = conv;
        conv_ui(ui, &mut c2);          // drawn here (the event was applied above)
        let (bb, vb, klb, nlb) = rules::conversion_outcome(&r, best);
        let what = |c: i64| if c == 0 { "no conversion".to_string() } else if c > 0 { format!("convert {c} Karma ({}¥)", grp(c * rate)) } else { format!("convert {} Karma back (−{}¥)", -c, grp(-c * rate)) };
        let lost = |kl: &V, nl: &V| { let mut p = vec![]; if kl.truthy() { p.push(format!("{} Karma", rules::fmt_num(kl))); } if nl.truthy() { p.push(format!("{}¥", fmt_fixed(nl.num(), 0, true))); }
                                      if p.is_empty() { "nothing lost".to_string() } else { format!("{} lost", p.join(" and ")) } };
        ui.para_c(format!("Suggested: {}: {}.", what(best), if bb { "still blocked".to_string() } else { lost(&klb, &nlb) }), ui::FG, false, true);
        if conv != best {
            let (b, v, kl, nl) = rules::conversion_outcome(&r, conv);
            if b && !bb { ui.para_c("This amount leaves the character blocked; the suggestion doesn't.", BAD_FG, true, false); }
            else if v > vb { ui.para_c(format!("Not optimal: {}, worth {}¥ more than the suggestion (each Karma counted as {}¥).", lost(&kl, &nl),
                                               fmt_fixed((&v - &vb).num(), 0, true), grp(rate)), WARN_FG, true, false); }
        }
    }
    let (blockers, losses) = rules::finish_check(&r, conv);
    if !blockers.is_empty() { sure = false; }
    ui.enabled(blockers.is_empty(), |ui| ui.checkbox(&mut sure, &format!("I understand this can't be undone{}",
                   if losses.is_empty() { "" } else { ", and that the Karma / nuyen above will be lost" })));
    ui.horizontal(|ui| {
        if ui.button_e(sure && blockers.is_empty(), "Finish creation").clicked() { result = Some(true); }
        if ui.button("Cancel").clicked() { result = Some(false); }
    });
    match result {
        None => (Some(conv), sure),
        Some(false) => (None, false),
        Some(true) => {
            if conv != 0 { app.ch["karma_to_nuyen"] = n(&app.ch["karma_to_nuyen"]) + conv; }
            app.ch["career"]["finished"] = V::Bool(true);
            let r2 = rules::compute(&app.ch);
            rules::freeze_carry(&mut app.ch, &r2);          // Karma / nuyen carried into play are fixed from now on
            (None, false)
        }
    }
}

// ============================================================================================== Character Sheet
pub(crate) fn sheet_page(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.heading("Character sheet");
        for (label, what) in [("Export PDF…", "pdf"), ("Print…", "print"), ("Export HTML…", "html"), ("Export for Roll20…", "roll20"), ("Export for Foundry (untested)…", "foundry")] {
            if ui.button(label).clicked() { export(app, what); }
        }
    });
    let html = crate::sheet::html_sheet(&app.ch, &app.r, APP_VERSION);
    ui.html(&html);          // the sheet itself, as printed
}

fn base_name(app: &App) -> String { if app.ch["name"].truthy() { app.ch["name"].py() } else { "character".into() }.trim().replace('/', "-") }
/// The sheet / export menu items and buttons
pub fn export(app: &mut App, what: &str) {
    let html = crate::sheet::html_sheet(&app.ch, &app.r, APP_VERSION);
    let dir = app.start_dir_pub();
    let save = |ext: &str, filter: &str, suffix: &str| app.files.as_ref().and_then(|f| f.save(&dir, &format!("{}{suffix}.{ext}", base_name(app)), filter, ext))
        .map(|mut s| { if !s.to_lowercase().ends_with(&format!(".{ext}")) { s += &format!(".{ext}"); } s });
    let what = if what.contains("PDF") { "pdf" } else if what.contains("HTML") { "html" } else if what.contains("Roll20") { "roll20" } else if what.contains("Foundry") { "foundry" } else if what.contains("Print") { "print" } else { what };
    match what {
        "pdf" => if let Some(p) = save("pdf", "PDF", "") {
            let title = if app.ch["name"].truthy() { app.ch["name"].py() } else { "Character".into() };
            match crate::fsx::write(&p, crate::pdf::sheet_pdf(&html, &title, &format!("{APP_NAME} {APP_VERSION}"))) { Ok(()) => app.msg(&format!("Wrote {p}")), Err(e) => app.info(APP_NAME, &e.to_string()) }
        },
        "html" => if let Some(p) = save("html", "HTML", "") {
            match crate::fsx::write(&p, &html) { Ok(()) => app.msg(&format!("Wrote {p}")), Err(e) => app.info(APP_NAME, &e.to_string()) }
        },
        "roll20" => if let Some(p) = save("json", "JSON", "-roll20") {          // Genesis JSON for the Roll20 "Shadowrun, Sixth World" sheet's importer
            let text = crate::roll20::export_text(&app.ch, &app.r);
            match crate::fsx::write(&p, &text) {
                Ok(()) => {
                    app.clipboard = Some(text);
                    app.info("Export for Roll20", &format!("Saved {p} and copied it to the clipboard.\n\nIn Roll20, open a character that uses the \"Shadowrun, Sixth World\" sheet, go \
                        to its Options tab, paste into the import box (\"Paste Genesis JSON Here\") and click Import.\n\nThe import replaces the character's skills, qualities, gear, \
                        weapons, spells and other lists, so use a new or spare character. Attributes are exported with augmentations included."));
                }
                Err(e) => app.info(APP_NAME, &e.to_string()),
            }
        },
        "foundry" => if let Some(p) = save("json", "JSON", "-foundry") {          // a Foundry Actor document for the shadowrun6-eden system (untested)
            let text = crate::foundry::export_text(&app.ch, &app.r);
            match crate::fsx::write(&p, &text) {
                Ok(()) => app.info("Export for Foundry (untested)", &format!("Saved {p}.\n\nThis export hasn't been tried in Foundry yet: check the character after \
                    importing, and please report what's wrong.\n\nIn Foundry VTT with the \"Shadowrun 6 Eden\" (shadowrun6-eden) system, create a Player actor, \
                    right-click it in the Actors list, choose \"Import Data\" and pick this file. The import replaces the whole actor, so use a new or spare one. \
                    Attributes are exported unaugmented, with the augmentation as their modifier; accessories and vehicle mods are separate gear items \
                    that say what they're fitted to.")),
                Err(e) => app.info(APP_NAME, &e.to_string()),
            }
        },
        "print" => {          // the sheet opens in the browser, which prints it
            // (in a browser: a new tab)
            let ps = if cfg!(target_arch = "wasm32") { format!("/open/{}-sheet.html", base_name(app)) }
                     else { std::env::temp_dir().join(format!("{}-sheet.html", base_name(app))).to_string_lossy().to_string() };
            match crate::fsx::write(&ps, &html).and_then(|_| crate::fsx::open_external(&ps)) {
                Ok(()) => app.msg("The sheet opened in your browser: print it from there"),
                Err(e) => app.info(APP_NAME, &format!("Couldn't open the sheet in a browser ({e}). It was saved as {ps}.")),
            }
        }
        _ => app.info("Rules built in", crate::sheet::RULES_TEXT),
    }
}

/// one optional rule on or off; with every rule on (`gm_all`, e.g. from a file), the others stay on as their own choice
pub(crate) fn set_gm(ch: &mut V, key: &str, on: bool) {
    if ["gm_all", "gm_all_book", "gm_all_house"].iter().any(|k| ch[*k].truthy()) { set_all_gm(ch, true, Some("-")); }          // makes them each its own choice
    if !ch["gm_rules"].is_dict() { ch.set("gm_rules", V::dict()); }
    if on { ch["gm_rules"].set(key, true); } else { ch["gm_rules"].dm().shift_remove(key); }
    if key == "soak_armor" { ch.set("soak_armor", false); }          // the older field
}
/// Turn all on / Turn all off: every rule, or only the books' (`Some("book")`) or the house rules (`Some("house")`)
pub(crate) fn set_all_gm(ch: &mut V, on: bool, origin: Option<&str>) {
    if !ch["gm_rules"].is_dict() { ch.set("gm_rules", V::dict()); }
    // every rule on, or a block's (e.g. from a file): each becomes its own choice first
    for g in rules::gm_rules() { if rules::gm_on(ch, g["key"].s()) { ch["gm_rules"].set(g["key"].s(), true); } }
    for k in ["gm_all", "gm_all_book", "gm_all_house"] { ch.set(k, false); }
    for g in rules::gm_rules().iter().filter(|g| origin.is_none_or(|o| g["origin"].s() == o)) {
        if on { ch["gm_rules"].set(g["key"].s(), true); } else { ch["gm_rules"].dm().shift_remove(g["key"].s()); }
    }
    ch.set("gm_all", false);
    if !on && origin.is_none_or(|o| o == "house") { ch.set("soak_armor", false); }          // the older field (a house rule)
}
