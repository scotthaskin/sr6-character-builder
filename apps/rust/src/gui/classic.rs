//! The classic interface (user's request, Dec 2026; View > Classic interface switches, kept in the settings): the same
//! character, rules and dialogs as the page list, laid out like Chummer5a: a toolbar, a row of tabs across the top, the
//! tab's contents on the left and a summary panel on the right, a status bar with Karma / nuyen / Essence. Drawn by
//! web/src/main.ts (drawClassic) with web/classic.css (our own look and code: nothing from Chummer is used). The gear
//! tabs are laid out the Chummer way (a tree of what the character has, the selected item's details, a Select dialog to
//! add items); the other tabs draw the page-list pages.
use super::pages;
use super::ui::{self, *};
use super::widgets::*;
use super::*;
use crate::rules::n;
use std::collections::BTreeMap;
use std::rc::Rc;

/// the tabs: title, and the page-list app's page whose issues mark the tab
pub const TABS: [(&str, usize); 15] = [
    ("Common", 0), ("Skills", 2), ("Contacts and Martial Arts", 4), ("Magic and Resonance", MAGIC_PAGE), ("Transhumanism", TRANSHUMAN_PAGE), ("Cyberware and Bioware", 6),
    ("Street Gear", 6), ("Vehicles and Drones", 6), ("Matrix", 10), ("Condition", 11), ("Options", 7), ("Karma and Nuyen", 9),
    ("Validation", 8), ("Character Sheet", 12), ("Life Path", LIFEPATH_PAGE),
];
/// Life Path (Companion p.31-48, app only): a tab of its own while the creation method is Life Path, shown after Common (added last so
/// the other tabs keep their numbers)
const LIFEPATH_TAB: usize = 14;
/// the order the tabs are shown in
const TAB_ORDER: [usize; 15] = [0, LIFEPATH_TAB, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
const MAGIC_TAB: usize = 3;
/// Transhumanism (Companion p.146): a tab of its own, only for a Mundane or before a type is chosen (user's request, Dec 2026)
const TRANSHUMAN_TAB: usize = 4;
/// Street Gear's sub-tabs (Chummer's Lifestyle / Armor / Weapons / Gear / Drugs): the gear groups (pages::GEAR_GROUPS) in each
pub const STREET: [(&str, &[&str]); 5] = [
    ("Lifestyle", &[]), ("Armor", &["Armor"]), ("Weapons", &["Weapons"]),
    ("Gear", &["Commlinks", "Cyberdecks", "Software", "Electronics", "ID", "Tools", "Magical", "Other gear"]), ("Drugs", &["Drugs"]),
];
const WARE: [&str; 4] = ["Cyberlimbs", "Cyberware", "Bioware", "Geneware"];
const VEHICLES: [&str; 1] = ["Vehicles"];

pub fn tab_shown(app: &App, k: usize) -> bool {
    let mt = app.ch["magic_type"].s();
    k < TABS.len() && !(k == MAGIC_TAB && mt == "Mundane") && !(k == TRANSHUMAN_TAB && !(mt.is_empty() || mt == "Mundane"))
        && !(k == LIFEPATH_TAB && !crate::lifepath::is_lp(&app.ch))
}
pub fn go_tab(app: &mut App, k: usize) { if tab_shown(app, k) { app.st.c_tab = k; } }

/// the open tab's contents
pub fn show(app: &mut App, ui: &mut Ui) {
    if !tab_shown(app, app.st.c_tab) { app.st.c_tab = 0; }          // became Mundane on the Magic tab
    // a context menu closes with the next event (after its own buttons are handled), unless that event opened one
    let closing = app.st.c_popup && ui.ev.is_some();
    app.st.c_popup_new = false;
    match app.st.c_tab {
        0 => {          // Chummer's Common tab: the character and its qualities side by side, the attributes under them
            ui.side(|ui| {
                ui.col_s(true, |ui| ui.group_t("Character", |ui| pages::identity(app, ui)));
                ui.col(|ui| ui.group_t("Qualities", |ui| qualities(app, ui)));
            });
            ui.group_t("Attributes", |ui| pages::attributes(app, ui));
        }
        1 => pages::skills(app, ui),
        2 => contacts(app, ui),
        3 => magic(app, ui),
        4 => pages::transhumanism(app, ui),
        5 => gear_tab(app, ui, &WARE, "cyberware and bioware", "Add ware…"),
        6 => street(app, ui),
        7 => gear_tab(app, ui, &VEHICLES, "vehicles and drones", "Add vehicle…"),
        8 => super::matrix::page(app, ui),
        9 => super::condition::page(app, ui),
        10 => pages::extras(app, ui),
        11 => karma_nuyen(app, ui),
        12 => pages::summary(app, ui),
        LIFEPATH_TAB => super::lifepath_ui::page(app, ui),
        _ => pages::sheet_page(app, ui),
    }
    if closing && !app.st.c_popup_new { app.st.c_popup = false; }
    if let Some(k) = app.st.undo_req.take() { app.undo_purchase(&k); }          // after drawing: it changes the character
}

/// Contacts and Martial Arts: the contacts as cards (three a row), then the contacts page's martial arts
fn contacts(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let career = app.career();
    ui.heading("Contacts");
    ui.horizontal(|ui| {
        if ui.button("Add contact…").clicked() { app.dialogs.push(super::Dlg::Contact { c: d! {"name" => "", "role" => "", "connection" => 1, "loyalty" => 1} }); }
        if !career { ui.label(format!("Points used / available: {} / {}", num(&r["contact_pts"]), num(&r["contact_avail"]))); }
        ui.status(pages::chk(&r, 13));
    });
    let count = app.ch["contacts"].len();
    if count == 0 { ui.hint("No contacts yet: Add contact… asks for one."); }
    let mut del = None;
    for start in (0..count).step_by(3) {
        ui.side(|ui| for i in start..(start + 3).min(count) {
            ui.col(|ui| {
                let title = if app.ch["contacts"][i]["name"].truthy() { app.ch["contacts"][i]["name"].py() } else { "New contact".into() };
                ui.group_t(&title, |ui| {
                    ui.grid(false, |ui| {
                        ui.label("Name"); text(ui, &mut app.ch["contacts"][i]["name"], "", 220.0); ui.end_row();
                        // Random / Undo like the character name's (user's request, Dec 2026), on their own line: the cards are narrow
                        ui.label("");
                        ui.horizontal(|ui| {
                            let hist = app.st.contact_name_hist.entry(i).or_default();
                            pages::name_buttons(ui, &mut app.ch["contacts"][i]["name"], hist, "A random name for the contact");
                        });
                        ui.end_row();
                        let c = &mut app.ch["contacts"][i];
                        ui.label("Role"); text(ui, &mut c["role"], "Fixer, Street doc…", 220.0); ui.end_row();
                        ui.label("Connection"); int(ui, &mut c["connection"], 0, 12, false); ui.end_row();
                        ui.label("Loyalty"); int(ui, &mut c["loyalty"], 0, 6, false); ui.end_row();
                        ui.label("Points"); ui.label(num(&r["contacts"][i]["points"])); ui.end_row();
                        ui.label("Status"); ui.status(r["contacts"][i]["status"].s()); ui.end_row();
                    });
                    if ui.button("Delete").tip("Remove this contact").clicked() { del = Some(i); }
                });
            });
        });
    }
    if let Some(i) = del { app.ch["contacts"].lm().remove(i); app.st.contact_name_hist.clear(); }
    ui.separator();
    app.st.part = 1;
    pages::contacts(app, ui);          // martial arts
    app.st.part = 0;
}

/// Karma and Nuyen: the career page's totals, then its Karma log, nuyen log and current ratings as sub-tabs
fn karma_nuyen(app: &mut App, ui: &mut Ui) {
    app.st.part = 1;
    pages::career(app, ui);
    if app.st.c_sub2 > 1 { app.st.c_sub2 = 0; }
    ui.horizontal(|ui| {
        for (k, t) in ["Karma and Nuyen log", "Spent on other pages"].iter().enumerate() {
            if ui.selectable(app.st.c_sub2 == k, t, app.st.c_sub2 == k).clicked() { app.st.c_sub2 = k; }
        }
    });
    ui.separator();
    app.st.part = if app.st.c_sub2 == 0 { 2 } else { 4 };
    pages::career(app, ui);
    app.st.part = 0;
}

fn group_ix(names: &[&str]) -> Vec<usize> { names.iter().filter_map(|nm| pages::GEAR_GROUPS.iter().position(|g| g == nm)).collect() }
/// the gear group a row is listed under: its outermost host's (an accessory sits under its weapon)
fn row_group(ch: &V, on: &BTreeMap<usize, usize>, i: usize) -> usize {
    pages::gear_group(rules::data().gear[ch["gear"][rules::root_host(on, i)]["name"].s()]["area"].s())
}

/// Street Gear: a row of sub-tabs, then the lifestyle or a gear tree
fn street(app: &mut App, ui: &mut Ui) {
    if app.st.c_sub >= STREET.len() { app.st.c_sub = 0; }
    ui.horizontal(|ui| {
        for (k, (t, _)) in STREET.iter().enumerate() {
            if ui.selectable(app.st.c_sub == k, t, app.st.c_sub == k).clicked() { app.st.c_sub = k; }
        }
    });
    ui.separator();
    match app.st.c_sub {
        0 => lifestyle(app, ui),
        1 => gear_tab(app, ui, STREET[1].1, "armor", "Add armor…"),
        2 => gear_tab(app, ui, STREET[2].1, "weapons", "Add weapon…"),
        3 => gear_tab(app, ui, STREET[3].1, "gear", "Add gear…"),
        _ => gear_tab(app, ui, STREET[4].1, "drugs", "Add drug…"),
    }
}

fn lifestyle(app: &mut App, ui: &mut Ui) {
    // the Lifestyle page's list (several lifestyles, a location each), then what the first one is
    pages::lifestyle_page(app, ui);
    let dt = rules::data();
    let life = rules::lifestyles(&app.ch).first().map(|l| l["name"].py()).unwrap_or_default();
    if let Some(l) = dt.data["lifestyles"].l().iter().find(|l| l["name"].py() == life) {
        ui.group_t("About the main lifestyle", |ui| ui.grid(false, |ui| {
            for (k, v) in l.d().unwrap().iter() {
                if k == "name" || v.is_none() || v.py().is_empty() { continue; }
                ui.label(k); ui.label(if k == "cost" { money(v) } else { v.py() }); ui.end_row();
            }
        }));
    }
}

/// one tree row (and, under it, what's fitted to it)
#[allow(clippy::too_many_arguments)]
fn add_rows(ch: &V, r: &V, on: &BTreeMap<usize, usize>, i: usize, level: usize, sel: Option<usize>, rows: &mut Vec<Row>, hits: &mut Vec<Option<usize>>) {
    let x = &ch["gear"][i];
    let mut t = x["name"].py();
    if x["label"].truthy() { t = format!("{t} \u{201c}{}\u{201d}", x["label"].py()); }
    if n(&x["rating"]).truthy() { t = format!("{t} (Rating {})", num(&x["rating"])); }
    if n(&x["qty"]) > 1 { t = format!("{t} ×{}", num(&x["qty"])); }
    let st = r["gear"][i]["status"].py();
    let bad = !(st == "OK" || st.is_empty() || st == rules::DASH || st == "None");
    rows.push(Row { cols: vec![if bad { format!("{t}  ⚠") } else { t }], level: level as i32, selected: sel == Some(i), tip: if bad { st } else { String::new() }, ..Default::default() });
    hits.push(Some(i));
    let kids: Vec<usize> = on.iter().filter(|(_, h)| **h == i).map(|(c, _)| *c).collect();
    for c in kids { add_rows(ch, r, on, c, level + 1, sel, rows, hits); }
}

/// a gear tab the Chummer way: Add buttons over a tree of what the character has (grouped, fitted items under their host),
/// the selected item's details on the right (the gear page's row on its side, so every box works as there)
fn gear_tab(app: &mut App, ui: &mut Ui, groups: &[&str], what: &str, add: &str) {
    let gi = group_ix(groups);
    let on = rules::mounted_on(&app.ch);
    let count = app.ch["gear"].len();
    let sel = app.st.o_sel.filter(|&i| i < count && gi.contains(&row_group(&app.ch, &on, i)));
    let mut rows: Vec<Row> = vec![];
    let mut hits: Vec<Option<usize>> = vec![];
    for &g in &gi {
        let items: Vec<usize> = (0..count).filter(|&i| !on.contains_key(&i) && row_group(&app.ch, &on, i) == g).collect();
        let head = if items.is_empty() { pages::GEAR_GROUPS[g].to_string() } else { format!("{} ({})", pages::GEAR_GROUPS[g], items.len()) };
        rows.push(Row { mark: "▾".into(), cols: vec![head], bold: true, ..Default::default() });
        hits.push(None);
        for i in items { add_rows(&app.ch, &app.r, &on, i, 1, sel, &mut rows, &mut hits); }
    }
    let host_ok = sel.is_some_and(|h| can_host(&app.ch, h));
    let can_split = sel.is_some_and(|i| { let x = &app.ch["gear"][i]; n(&x["qty"]) > 1 && rules::customizable(x) });
    let keys = pages::row_keys(&app.ch, &on);
    let merge_to = sel.and_then(|i| pages::merge_target(&app.ch, &on, &keys, i));
    let mut act: Option<&str> = None;
    ui.side(|ui| {
        ui.col(|ui| {
            ui.horizontal(|ui| {
                if ui.button(add).tip("Choose items to add (Add & More keeps the window open)").clicked() { act = Some("add"); }
                let tip = if host_ok { "Choose an accessory, modification or ware to fit to the selected item" }
                          else { "Select an item that takes accessories, modifications or fitted ware" };
                if ui.button_e(host_ok, "Add to selected…").tip(tip).clicked() { act = Some("add_to"); }
                if ui.button_e(sel.is_some(), "Delete").tip("Remove the selected item").clicked() { act = Some("delete"); }
            });
            match ui.list(0, rows, &[400.0], 560.0, 430.0) {
                Some(ListHit::Row(k, _, _)) => if let Some(Some(i)) = hits.get(k) { app.st.o_sel = Some(*i); app.st.g_sel = None; },
                Some(ListHit::Menu(k)) => if let Some(Some(i)) = hits.get(k) { app.st.o_sel = Some(*i); app.st.g_sel = None; open_popup(app); },
                _ => {}
            }
            if app.st.c_popup && sel.is_some() {
                ui.popup(|ui| {
                    if ui.button_e(host_ok, "Add to selected…").clicked() { act = Some("add_to"); }
                    if ui.button_e(can_split, "Split one off").tip("Move one of the stack to a row of its own").clicked() { act = Some("split"); }
                    if ui.button_e(merge_to.is_some(), "Merge with the same item").tip("Join this row to an identical one above it").clicked() { act = Some("merge"); }
                    if ui.button("Delete").clicked() { act = Some("delete"); }
                });
            }
        });
        ui.col_s(true, |ui| match sel {
            Some(i) => {
                let nm = app.ch["gear"][i]["name"].py();
                ui.heading(&nm);
                app.st.o_only = Some(i);
                pages::gear(app, ui);          // the row's boxes, on its side
                app.st.o_only = None;
                let notes = app.r["gear"][i]["notes"].py();          // in full (the row shows the start)
                if notes.chars().count() > 60 { ui.group_t("Notes", |ui| ui.para(&notes)); }
                let g = &rules::data().gear[nm.as_str()];
                if g.is_dict() { html_label(ui, &pages::gear_detail(g)); }
            }
            None => ui.hint(format!("Select an item in the list, or use {} to buy {what}.", add.trim_end_matches('…'))),
        });
    });
    if act.is_some() { app.st.c_popup = false; }
    match (act, sel) {
        (Some("add"), _) => app.dialogs.push(Dlg::Select(Select::new(&format!("Select {what}"), gi.clone(), None))),
        (Some("add_to"), Some(h)) => {
            let title = format!("Fit to {}", app.ch["gear"][h]["name"].py());
            app.dialogs.push(Dlg::Select(Select::new(&title, vec![], Some(h))));
        }
        (Some("split"), Some(i)) => app.st.o_sel = Some(pages::split_one(&mut app.ch, i).0),
        (Some("merge"), Some(i)) => app.st.o_sel = pages::merge_rows(&mut app.ch, i),
        (Some("delete"), Some(i)) => pages::gear_remove(app, i),
        _ => {}
    }
}

/// a right click opened a context menu (drawn by the tree; closed by the next event, classic::show)
fn open_popup(app: &mut App) { app.st.c_popup = true; app.st.c_popup_new = true; }

/// a row that takes accessories, mods or fitted ware (something in the catalog fits it)
fn can_host(ch: &V, h: usize) -> bool {
    let host = &ch["gear"][h];
    rules::data().data["gear"].l().iter().any(|g| fits(g, host))
}
fn fits(g: &V, host: &V) -> bool {
    let nm = g["name"].s();
    rules::acc_kind(nm).is_some() && rules::is_host_for(g, host) && rules::cap_fits(nm, host["name"].s())
}

/// what a Select dialog adds
#[derive(Clone, Debug, PartialEq)]
pub enum SelKind { Gear { groups: Vec<usize>, host: Option<usize> }, Quality(String), Spells, Powers, Forms }

/// the Select dialog (Chummer's "Select Cyberware / Gear / Quality / Spell"): category and search on top, the items on the
/// left, the chosen one's details on the right; OK, Add & More (stays open), Cancel
pub struct Select { pub title: String, pub kind: SelKind, pub search: String, pub cat: String, pub sel: Option<String>, pub avail6: bool }
impl Select {
    pub fn new(title: &str, groups: Vec<usize>, host: Option<usize>) -> Select { Select::of(title, SelKind::Gear { groups, host }) }
    pub fn of(title: &str, kind: SelKind) -> Select { Select { title: title.into(), kind, search: String::new(), cat: String::new(), sel: None, avail6: false } }
}
/// one entry of the Select dialog: name, the list's columns, category, text searched
struct Cand<'a> { v: &'a V, cols: Vec<String>, cat: String, hay: String }

/// draw / handle the Select dialog; true = keep it open
pub fn select_dialog(app: &mut App, ui: &mut Ui, s: &mut Select) -> bool {
    let dt = rules::data();
    ui.title = s.title.clone();
    ui.width = 1000.0;
    let host = match &s.kind { SelKind::Gear { host: Some(h), .. } => match app.ch["gear"].l().get(*h) { Some(x) => Some(x.clone()), None => return false }, _ => None };
    let is_gear = matches!(s.kind, SelKind::Gear { .. });
    let have = |k: &str| app.ch["magic"][k].l().iter().map(|x| x.py()).collect::<Vec<_>>();
    let fmt = |v: &V| if v.is_none() { String::new() } else { v.py() };
    let (heads, widths, cat_label): (&str, Vec<f32>, &str) = match &s.kind {
        SelKind::Gear { .. } => ("Name\tAvail\tCost", vec![300.0, 70.0, 110.0], "Category"),
        SelKind::Quality(_) => ("Quality\tKarma\tMax", vec![300.0, 60.0, 60.0], "Book"),
        SelKind::Spells => ("Spell\tType\tDrain", vec![260.0, 60.0, 90.0], "Category"),
        SelKind::Powers => ("Power\tPP\tMax", vec![300.0, 60.0, 60.0], "Book"),
        SelKind::Forms => ("Complex form\tFade\tDuration", vec![260.0, 70.0, 80.0], "Book"),
    };
    let mut seen = std::collections::HashSet::new();
    let cands: Vec<Cand> = match &s.kind {
        SelKind::Gear { groups, .. } => dt.data["gear"].l().iter().filter(|g| {
            let ok = match &host { Some(h) => fits(g, h), None => groups.contains(&pages::gear_group(g["area"].s())) };
            ok && seen.insert(g["name"].py())          // a repeated name: the first one (like the gear page)
        }).map(|g| {
            let av = if g["avail_r"].truthy() { format!("{}+R×{}", num(&g["avail"]), num(&vround(&g["avail_r"], 2))) } else { num(&g["avail"]) };
            let cost = if g["cost_r"].truthy() {
                format!("{}R×{}", if g["cost"].truthy() { format!("{}+", money(&g["cost"])) } else { String::new() }, money(&g["cost_r"]))
            } else { money(&g["cost"]) };
            Cand { v: g, cols: vec![g["name"].py(), format!("{av}{}", g["legal"].py().replace("None", "")), cost], cat: g["area"].py(),
                   hay: format!("{} {} {} {} {}", g["name"].py(), g["area"].py(), g["cat"].py(), g["sub"].py(), g["src"].py()) }
        }).collect(),
        SelKind::Quality(key) => {
            let kind = if key == "positive" { "Positive" } else { "Negative" };
            dt.data["qualities"].l().iter().filter(|q| q["type"].s() == kind).map(|q| Cand { v: q, cols: vec![q["name"].py(), fmt(&q["karma"]), fmt(&q["max"])],
                cat: q["src"].py(), hay: format!("{} {} {}", q["name"].py(), q["src"].py(), q["effect"].py()) }).collect()
        }
        SelKind::Spells => { let h = have("spells"); dt.data["spells"].l().iter().filter(|x| !h.contains(&x["name"].py())).map(|x| Cand { v: x,
            cols: vec![x["name"].py(), fmt(&x["type"]), fmt(&x["drain"])], cat: x["category"].py(),
            hay: format!("{} {} {} {}", x["name"].py(), x["category"].py(), x["range"].py(), x["src"].py()) }).collect() }
        SelKind::Powers => dt.data["powers"].l().iter().map(|x| Cand { v: x, cols: vec![x["name"].py(), fmt(&x["pp"]), fmt(&x["max"])], cat: x["src"].py(),
            hay: format!("{} {}", x["name"].py(), x["src"].py()) }).collect(),
        SelKind::Forms => { let h = have("forms"); dt.data["forms"].l().iter().filter(|x| !h.contains(&x["name"].py())).map(|x| Cand { v: x,
            cols: vec![x["name"].py(), fmt(&x["fade"]), fmt(&x["duration"])], cat: x["src"].py(), hay: format!("{} {}", x["name"].py(), x["src"].py()) }).collect() }
    };
    let mut cats: Vec<String> = cands.iter().map(|c| c.cat.clone()).filter(|c| !c.is_empty()).collect();
    cats.sort();
    cats.dedup();
    let words: Vec<String> = s.search.to_lowercase().split_whitespace().map(String::from).collect();
    let mut items: Vec<&Cand> = cands.iter().filter(|c| {
        let g = c.v;
        (s.cat.is_empty() || c.cat == s.cat) && words.iter().all(|w| c.hay.to_lowercase().contains(w))
            && !(is_gear && s.avail6 && (&g["avail"] + &(&g["avail_r"] * &vmax(&V::Int(1), &g["rmin"]))) > 6)
    }).collect();
    if !is_gear { items.sort_by_key(|c| nat_key(&c.cols[0])); }
    let mut done: Option<bool> = None;          // added: Some(close it?)
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(&format!("{cat_label}:"));
        let all = format!("All {}", if cat_label == "Book" { "books" } else { "categories" });
        let opts = [vec![all.clone()], cats.clone()].concat();
        let cur = if s.cat.is_empty() { all.clone() } else { s.cat.clone() };
        if let Some(c) = ui.dropdown(&cur, Rc::new(opts), 220.0, false) { s.cat = if c == all { String::new() } else { c }; }
        ui.label("Search:");
        ui.text_s(&mut s.search, "name, category, book…", 260.0);
        if is_gear { ui.checkbox(&mut s.avail6, "Availability 6 or less only"); }
    });
    ui.side(|ui| {
        ui.col(|ui| {
            // qualities the character can't take: red, the reason as hover text, not chosen (user's request, Dec 2026)
            let why = |c: &Cand| -> Option<String> { if matches!(s.kind, SelKind::Quality(_)) { rules::quality_unavailable(&app.ch, &app.r, c.v["name"].s()) } else { None } };
            let whys: Vec<Option<String>> = items.iter().map(|c| why(c)).collect();
            if whys.iter().zip(items.iter()).any(|(w, c)| w.is_some() && s.sel.as_deref() == Some(c.v["name"].s())) { s.sel = None; }
            let rows: Vec<Row> = items.iter().zip(whys.iter()).map(|(c, w)| Row { cols: c.cols.clone(), selected: s.sel.as_deref() == Some(c.v["name"].s()),
                tip: w.clone().unwrap_or_else(|| if is_gear { c.v["stats"].py() } else { String::new() }), bad: w.is_some(), ..Default::default() }).collect();
            let hit = ui.list(1, rows, &widths, 440.0, 520.0);
            ui.text_last(heads);
            if let Some(ListHit::Row(k, _, dbl)) = hit {
                if let Some(c) = items.get(k) { if whys[k].is_none() { s.sel = Some(c.v["name"].py()); if dbl { done = Some(true); } } }
            }
            let n_bad = whys.iter().filter(|w| w.is_some()).count();
            ui.hint(if n_bad > 0 { format!("{} items; {n_bad} in red can't be taken now (hover one for why)", items.len()) } else { format!("{} items", items.len()) });
        });
        ui.col_s(true, |ui| {
            let html = s.sel.as_ref().map(|nm| match &s.kind {
                SelKind::Gear { .. } => { let g = &dt.gear[nm.as_str()]; if g.is_dict() { pages::gear_detail(g) } else { String::new() } }
                SelKind::Quality(_) => { let q = &dt.quality[nm.as_str()]; if q.is_dict() { pages::quality_detail(q) } else { String::new() } }
                SelKind::Spells => pages::spell_detail(&dt.spell.get_or(nm, V::dict())),
                SelKind::Powers => { let p = &dt.power[nm.as_str()]; if p.is_dict() { pages::power_detail(p) } else { String::new() } }
                SelKind::Forms => pages::form_detail(&dt.form.get_or(nm, V::dict())),
            }).unwrap_or_default();
            if html.is_empty() { ui.hint("Select an item to see its details."); } else { html_label(ui, &html); }
        });
    });
    ui.horizontal(|ui| {
        let any = s.sel.is_some();
        if ui.button_e(any, "OK").tip("Add it and close").clicked() { done = Some(true); }
        if ui.button_e(any, "Add & More").tip("Add it and choose another").clicked() { done = Some(false); }
        if ui.button("Cancel").clicked() { close = true; }
    });
    if let (Some(c), Some(nm)) = (done, s.sel.clone()) {
        match &s.kind {
            SelKind::Gear { host, .. } => {
                app.st.g_sel = Some(nm);
                app.st.o_sel = *host;          // fitted to the host, or on its own
                pages::add_selected(app);
                app.st.g_sel = None;
            }
            SelKind::Quality(key) => pages::picked(app, PickFor::Quality(key.clone()), vec![nm]),
            SelKind::Spells => pages::picked(app, PickFor::Spells, vec![nm]),
            SelKind::Powers => pages::picked(app, PickFor::Powers, vec![nm]),
            SelKind::Forms => pages::picked(app, PickFor::Forms, vec![nm]),
        }
        if !matches!(s.kind, SelKind::Gear { .. } | SelKind::Quality(_) | SelKind::Powers) { s.sel = None; }          // gone from the list
        return !c;
    }
    !close
}

/// the summary panel on the right (read only: Karma / nuyen spent, then the figures Chummer's "Other Info" shows)
pub fn side(app: &mut App) -> Ui {
    let mut u = Ui::new(DLG_BASE / 2, None);
    draw_side(app, &mut u);
    u
}
fn draw_side(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let career = app.career();
    if career {
        ui.group_t("Karma and Nuyen", |ui| ui.grid(false, |ui| {
            let c = &r["career"];
            ui.label("Karma available"); ui.strong(num(&c["karma"]["available"])); ui.end_row();
            ui.label("Total Karma earned"); ui.label(num(&c["karma"]["tke"])); ui.end_row();
            ui.label("Nuyen"); ui.strong(money(&c["nuyen"]["balance"])); ui.end_row();
        }));
    } else {
        ui.group_t("Karma", |ui| ui.grid(false, |ui| {
            for (k, label) in [("start", "Starting Karma"), ("neg_bonus", "Negative qualities"), ("pos_cost", "Positive qualities"),
                               ("attributes", "Attributes"), ("skills", "Skills and specializations"), ("knowledge", "Knowledge skills"),
                               ("other_costs", "Other (metavariant, spells, …)")] {
                ui.label(label); ui.label(num(&r["karma"][k])); ui.end_row();
            }
            ui.strong("Karma remaining"); ui.strong(num(&r["karma"]["remaining"])); ui.end_row();
        }));
        ui.group_t("Nuyen", |ui| ui.grid(false, |ui| {
            for (k, label) in [("resources", "Resources"), ("from_karma", "From Karma"), ("gear", "Gear"), ("lifestyle", "Lifestyle")] {
                ui.label(label); ui.label(money(&r["nuyen"][k])); ui.end_row();
            }
            ui.strong("Nuyen remaining"); ui.strong(money(&r["nuyen"]["remaining"])); ui.end_row();
        }));
    }
    ui.group_t("Other Info", |ui| ui.grid(false, |ui| {
        ui.label("Essence"); ui.strong(ess(&r["essence"])); ui.end_row();
        for k in pages::DERIVED {
            ui.label(k); ui.label(num(&r["derived"][k])).tip(&r["derived_how"][k].py()); ui.end_row();
        }
    }));
    let bad: Vec<&V> = r["checks"].l().iter().filter(|c| c[1].s() != "OK").collect();
    ui.group_t(if bad.is_empty() { "Validation: all OK" } else { "Validation" }, |ui| {
        if bad.is_empty() { ui.label("Every check passes."); }
        for c in bad { ui.colored(format!("{}: {}", c[0].py(), c[1].py()), BAD_FG, false); }
    });
}

/// what the classic front end needs besides the page-list app's view
pub fn view_extra(app: &App, side: Option<&Vec<ui::Block>>) -> serde_json::Value {
    let r = &app.r;
    let tabs: Vec<serde_json::Value> = TAB_ORDER.iter().map(|&i| (i, &TABS[i])).filter(|(i, _)| tab_shown(app, *i))
        .map(|(i, (t, p))| serde_json::json!({"text": t, "i": i, "bad": pages::issues(*p, r) || (*t == "Street Gear" && pages::issues(LIFESTYLE_PAGE, r))})).collect();          // its Lifestyle sub-tab
    let (k, nu) = if app.career() { (r["career"]["karma"]["available"].clone(), r["career"]["nuyen"]["balance"].clone()) }
                  else { (r["karma"]["remaining"].clone(), r["nuyen"]["remaining"].clone()) };
    serde_json::json!({
        "tabs": tabs, "tab": app.st.c_tab, "side": side,
        "status": [format!("Karma: {}", num(&k)), format!("Nuyen: {}", money(&nu)), format!("Essence: {}", ess(&r["essence"])),
                   if app.career() { "Career mode".to_string() } else { format!("Creation: {}", app.ch["method"].py()) }],
        "char": if app.ch["name"].truthy() { app.ch["name"].py() } else { "New character".into() },
    })
}

/// a node title with its count
fn node(t: &str, k: usize) -> Row {
    Row { mark: "▾".into(), cols: vec![if k == 0 { t.to_string() } else { format!("{t} ({k})") }], bold: true, ..Default::default() }
}
fn leaf(t: String, sel: bool, status: &str) -> Row {
    let bad = !(status == "OK" || status.is_empty() || status == rules::DASH || status == "None");
    Row { cols: vec![if bad { format!("{t}  ⚠") } else { t }], level: 1, selected: sel, tip: if bad { status.to_string() } else { String::new() }, ..Default::default() }
}

/// Common tab, qualities the Chummer way: a tree (racial, positive, negative) with Add buttons, the chosen one's details beside it
fn qualities(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let career = app.career();
    let mut rows: Vec<Row> = vec![];
    let mut hits: Vec<Option<(String, usize)>> = vec![];
    let sel = app.st.q_sel.clone();
    let mut racial: Vec<usize> = (0..r["racial"].len()).collect();
    racial.sort_by_key(|&i| nat_key(r["racial"][i]["name"].s()));
    rows.push(node("Racial", racial.len())); hits.push(None);
    for i in racial {
        let q = &r["racial"][i];
        let t = if q["detail"].truthy() { format!("{} ({})", q["name"].py(), q["detail"].py()) } else { q["name"].py() };
        rows.push(leaf(t, sel == Some(("racial".into(), i)), "")); hits.push(Some(("racial".into(), i)));
    }
    for (key, title) in [("positive", "Positive"), ("negative", "Negative")] {
        let mut order: Vec<usize> = (0..app.ch[key].len()).collect();
        order.sort_by_key(|&i| nat_key(app.ch[key][i]["name"].s()));
        rows.push(node(title, order.len())); hits.push(None);
        for i in order {
            let q = &app.ch[key][i];
            let mut t = q["name"].py();
            if q["detail"].truthy() { t = format!("{t} ({})", q["detail"].py()); }
            if ival(&q["level"]) > 1 { t = format!("{t} {}", ival(&q["level"])); }
            rows.push(leaf(t, sel == Some((key.into(), i)), r[key][i]["status"].s())); hits.push(Some((key.into(), i)));
        }
    }
    let del = sel.as_ref().is_some_and(|(k, _)| k != "racial");
    let mut act: Option<&str> = None;
    {
        ui.horizontal(|ui| {
            if ui.button("Add positive…").tip("Choose a positive quality").clicked() { act = Some("positive"); }
            if ui.button("Add negative…").tip("Choose a negative quality").clicked() { act = Some("negative"); }
            if ui.button_e(del, "Delete").tip(if del { "Remove the selected quality" } else { "Select a positive or negative quality" }).clicked() { act = Some("delete"); }
        });
        match ui.list(0, rows, &[380.0], 300.0, 400.0) {
            Some(ListHit::Row(k, _, _)) => if let Some(Some(x)) = hits.get(k) { app.st.q_sel = Some(x.clone()); },
            Some(ListHit::Menu(k)) => if let Some(Some(x)) = hits.get(k) { app.st.q_sel = Some(x.clone()); open_popup(app); },
            _ => {}
        }
        if app.st.c_popup && sel.is_some() {
            ui.popup(|ui| {
                if ui.button("Add positive…").clicked() { act = Some("positive"); }
                if ui.button("Add negative…").clicked() { act = Some("negative"); }
                if ui.button_e(del, "Delete").clicked() { act = Some("delete"); }
            });
        }
        if !career { ui.horizontal(|ui| {
            ui.label(format!("{} qualities · cost {} · bonus {} Karma", r["qual_count"].py(), num(&r["qual_cost"]), num(&r["qual_bonus"])));
            ui.status(pages::chk(&r, 10)); ui.status(pages::chk(&r, 12));
        }); }
        ui.separator();
        quality_pane(app, ui);          // under the list (the Common tab has the character beside it)
    }
    if act.is_some() { app.st.c_popup = false; }
    match act {
        Some(k @ ("positive" | "negative")) => app.dialogs.push(Dlg::Select(Select::of(&format!("Select {k} quality"), SelKind::Quality(k.into())))),
        Some("delete") => if let Some((k, i)) = sel { pages::remove_quality(app, &k, i); },
        _ => {}
    }
}

fn quality_pane(app: &mut App, ui: &mut Ui) {
    let dt = rules::data();
    let r = app.r.clone();
    let career = app.career();
    let Some((key, i)) = app.st.q_sel.clone() else { ui.hint("Select a quality in the list, or add one."); return; };
    if key == "racial" {
        let Some(q) = r["racial"].l().get(i).cloned() else { app.st.q_sel = None; return; };
        ui.heading(q["name"].s());
        ui.grid(false, |ui| {
            ui.label("Racial"); ui.label("from the metatype: free, not counted toward the six-quality limit"); ui.end_row();
            if q["detail"].truthy() { ui.label("Detail"); ui.label(q["detail"].py()); ui.end_row(); }
            let lvl = if q["bought"].truthy() { format!("{} + {} bought", num(&q["level"]), num(&q["bought"])) } else { num(&q["level"]) };
            ui.label("Level"); ui.label(lvl); ui.end_row();
            ui.label("Book / page"); ui.label(q["page"].py()); ui.end_row();
        });
        if q.has("raise_max") {
            let total = n(&q["level"]) + &q["bought"];
            let cost = &q["karma_per_level"] * if career { 2 } else { 1 };
            let ok = total < q["raise_max"] && (!career || cost <= r["career"]["karma"]["available"]);
            if ui.button_e(ok, "Buy level").tip(&format!("{} Karma a level, up to level {}", num(&cost), num(&q["raise_max"]))).clicked() {
                pages::buy_racial_level(app, &q["name"].py());
            }
        }
        let d_ = &dt.quality[q["name"].s()];
        if d_.is_dict() { html_label(ui, &pages::quality_detail(d_)); }
        return;
    }
    let k = key.as_str();
    if i >= app.ch[k].len() { app.st.q_sel = None; return; }
    let qn = app.ch[k][i]["name"].py();
    let d_ = dt.quality[qn.as_str()].clone();
    ui.heading(&qn);
    ui.grid(false, |ui| {
        ui.label("Detail");
        let opts: Vec<String> = if qn.contains("(Attribute)") || qn == "Impaired" { [vec![String::new()], dt.attrs.clone()].concat() }
            else if qn.contains("(Skill)") { [vec![String::new()], dt.skills.l().iter().map(|s| s["name"].py()).collect()].concat() }
            else if qn == "Defective Attribute" { strs(&["", "Data Processing", "Firewall"]) } else { vec![] };
        if opts.is_empty() { text(ui, &mut app.ch[k][i]["detail"], "skill / attribute / etc.", 220.0); } else { combo(ui, ("cqd", k, i), &mut app.ch[k][i]["detail"], &opts, 220.0); }
        ui.end_row();
        let mx = if d_.is_dict() { d_["max"].int() } else { 1 };
        let cur = ival(&app.ch[k][i]["level"]);
        ui.label("Level");
        if career && d_.is_dict() && mx > 1 {
            let (lo, hi, tip) = rules::career_quality_limits(&app.ch, &r, k, i);
            let lo = if cur == 0 { 0 } else { cur.min(lo.int()) };
            if let Some(v) = int_value_b(ui, cur, lo, hi.int().max(cur), &tip, true) { pages::set_quality_level(app, k, i, v); }
        } else {
            ui.enabled(mx > 1 || cur > 1, |ui| {
                let mut v = app.ch[k][i]["level"].clone();
                if int(ui, &mut v, 0, mx.max(6), true) { pages::set_quality_level(app, k, i, v.int()); }
            });
        }
        ui.end_row();
        ui.label("Override Karma");
        ui.enabled(!career, |ui| {
            let mut s = if app.ch[k][i]["override"].truthy() { app.ch[k][i]["override"].py() } else { String::new() };
            if ui.text_s(&mut s, rules::DASH, 80.0) {
                let t = s.trim();
                let v = if t.is_empty() { Some(V::from("")) } else if let Ok(iv) = t.parse::<i64>() { Some(V::Int(iv)) } else { t.parse::<f64>().ok().map(V::Float) };
                if let Some(v) = v { app.ch[k][i]["override"] = v; }
            }
        });
        ui.end_row();
        let rq = &r[k][i];
        ui.label(if k == "positive" { "Karma cost" } else { "Karma bonus" }); ui.strong(num(if k == "positive" { &rq["cost"] } else { &rq["bonus"] })); ui.end_row();
        ui.label("Status"); ui.status(rq["status"].s()); ui.end_row();
        ui.label("Book / page"); ui.label(rq["page"].py()); ui.end_row();
    });
    if d_.is_dict() { html_label(ui, &pages::quality_detail(&d_)); }
}

/// Magic and Resonance tab: the magic page's overview and limits, then spells / powers / complex forms as a tree with a detail pane
fn magic(app: &mut App, ui: &mut Ui) {
    app.st.m_head = true;
    pages::magic(app, ui);
    app.st.m_head = false;
    let r = app.r.clone();
    let mt = app.ch["magic_type"].py();
    let techno = mt == "Technomancer";
    let adept = mt.contains("Adept");
    let caster = !techno && mt != "Adept";
    let sel = app.st.c_msel.clone();
    let mut rows: Vec<Row> = vec![];
    let mut hits: Vec<Option<(String, usize)>> = vec![];
    let mut lists: Vec<(&str, &str)> = vec![];
    if caster { lists.push(("spells", "Spells")); }
    if adept { lists.push(("powers", "Adept powers")); }
    if techno { lists.push(("forms", "Complex forms")); }
    for (key, title) in &lists {
        let items = app.ch["magic"][*key].l().to_vec();
        rows.push(node(title, items.len())); hits.push(None);
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|&i| nat_key(if *key == "powers" { items[i]["name"].s() } else { items[i].s() }));
        for i in order {
            let (t, st) = if *key == "powers" {
                let p = &items[i];
                let mut t = p["name"].py();
                if p["detail"].truthy() { t = format!("{t} ({})", p["detail"].py()); }
                if ival(&p["level"]) > 0 { t = format!("{t} {}", ival(&p["level"])); }
                (t, r["powers"][i]["status"].py())
            } else { (items[i].py(), String::new()) };
            rows.push(leaf(t, sel == Some((key.to_string(), i)), &st)); hits.push(Some((key.to_string(), i)));
        }
    }
    let mut act: Option<&str> = None;
    ui.enabled(app.ch["magic_type"].s() != "Mundane", |ui| ui.side(|ui| {
        ui.col(|ui| {
            ui.horizontal(|ui| {
                for (key, _) in &lists {
                    let label = match *key { "spells" => "Add spell…", "powers" => "Add power…", _ => "Add complex form…" };
                    if ui.button(label).tip("Choose one (Add & More keeps the window open)").clicked() { act = Some(key); }
                }
                if ui.button_e(sel.is_some(), "Delete").tip("Remove the selected entry").clicked() { act = Some("delete"); }
            });
            if lists.is_empty() { ui.hint("Choose a Magic / Resonance type on the Common tab."); }
            match ui.list(0, rows, &[380.0], 400.0, 400.0) {
                Some(ListHit::Row(k, _, _)) => if let Some(Some(x)) = hits.get(k) { app.st.c_msel = Some(x.clone()); },
                Some(ListHit::Menu(k)) => if let Some(Some(x)) = hits.get(k) { app.st.c_msel = Some(x.clone()); open_popup(app); },
                _ => {}
            }
            if app.st.c_popup && sel.is_some() {
                ui.popup(|ui| {
                    for (key, _) in &lists {
                        let label = match *key { "spells" => "Add spell…", "powers" => "Add power…", _ => "Add complex form…" };
                        if ui.button(label).clicked() { act = Some(key); }
                    }
                    if ui.button("Delete").clicked() { act = Some("delete"); }
                });
            }
        });
        ui.col_s(true, |ui| magic_pane(app, ui));
    }));
    if act.is_some() { app.st.c_popup = false; }
    match act {
        Some("spells") => app.dialogs.push(Dlg::Select(Select::of("Select spell", SelKind::Spells))),
        Some("powers") => app.dialogs.push(Dlg::Select(Select::of("Select adept power", SelKind::Powers))),
        Some("forms") => app.dialogs.push(Dlg::Select(Select::of("Select complex form", SelKind::Forms))),
        Some("delete") => if let Some((k, i)) = sel {
            if i < app.ch["magic"][k.as_str()].len() { app.ch["magic"][k.as_str()].lm().remove(i); }
            app.st.c_msel = None;
        },
        _ => {}
    }
}

fn magic_pane(app: &mut App, ui: &mut Ui) {
    let dt = rules::data();
    let r = app.r.clone();
    let Some((key, i)) = app.st.c_msel.clone() else { ui.hint("Select a spell, power or complex form, or add one."); return; };
    let k = key.as_str();
    if i >= app.ch["magic"][k].len() { app.st.c_msel = None; return; }
    match k {
        "powers" => {
            let p = app.ch["magic"]["powers"][i].clone();
            let d_ = dt.power[p["name"].s()].clone();
            ui.heading(p["name"].s());
            ui.grid(false, |ui| {
                ui.label("Detail");
                if d_.is_dict() && d_["battr"].s() == "DETAIL" { combo(ui, ("cpwd", i), &mut app.ch["magic"]["powers"][i]["detail"], &[vec![String::new()], dt.attrs.clone()].concat(), 200.0); }
                else { text(ui, &mut app.ch["magic"]["powers"][i]["detail"], "skill / sense / element", 200.0); }
                ui.end_row();
                let mx = if d_.is_dict() { d_["max"].int() } else { 1 };
                ui.label("Level");
                ui.enabled(mx > 1, |ui| {
                    let mut v = app.ch["magic"]["powers"][i]["level"].clone();
                    if int(ui, &mut v, 0, mx.max(1), true) { app.ch["magic"]["powers"][i]["level"] = if v.int() != 0 { v } else { V::from("") }; }
                });
                ui.end_row();
                let rp = &r["powers"][i];
                ui.label("Power points"); ui.strong(format!("{} ({} a level)", num_p(&rp["pp"], Some(2)), num_p(&rp["pp_level"], Some(2)))); ui.end_row();
                if rp["battr"].truthy() { ui.label("Bonus"); ui.label(format!("{} +{}", rp["battr"].py(), num(&rp["bonus"]))); ui.end_row(); }
                if rp["init"].truthy() { ui.label("Initiative dice"); ui.label(format!("+{}", num(&rp["init"]))); ui.end_row(); }
                ui.label("Status"); ui.status(rp["status"].s()); ui.end_row();
            });
            if d_.is_dict() { html_label(ui, &pages::power_detail(&d_)); }
        }
        _ => {
            let nm = app.ch["magic"][k][i].py();
            let (d_, fields, detail): (V, &[(&str, &str)], fn(&V) -> String) = if k == "spells" {
                (dt.spell.get_or(&nm, V::dict()), &[("Category", "category"), ("Subtype", "subtype"), ("Type", "type"), ("Range", "range"), ("Duration", "duration"), ("Drain", "drain"), ("Damage", "damage"), ("Source", "src")], pages::spell_detail)
            } else {
                (dt.form.get_or(&nm, V::dict()), &[("Fade value", "fade"), ("Duration", "duration"), ("Source", "src")], pages::form_detail)
            };
            ui.heading(&nm);
            ui.grid(false, |ui| {
                for (label, f) in fields {
                    let v = &d_[*f];
                    if v.is_none() || v.py().is_empty() { continue; }
                    ui.label(*label); ui.label(v.py()); ui.end_row();
                }
            });
            if d_.is_dict() && !d_.d().map(|x| x.is_empty()).unwrap_or(true) { html_label(ui, &detail(&d_)); }
        }
    }
}
