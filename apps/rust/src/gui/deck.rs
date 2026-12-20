//! Custom cyberdeck builder (Hack & Slash p.35-38), a dialog opened from the Gear page.
//!
//! A design is a dict of part counts / ratings (`blank()`); `summary()` works out the deck from the gear data: Device Rating =
//! the core's rating, core slots = Device Rating x 3, program slots = Device Rating + internal + dedicated slots, Attack /
//! Sleaze modules at most twice the Device Rating, case Capacity for case mods, cost and Availability. Designs can be saved
//! in the character (`ch["deck_designs"]`) and bought: the parts become gear rows labelled with the deck's name (so the
//! rules engine prices and checks them as usual). In career mode part of the price can be paid in Karma, 1 Karma per
//! 4,000¥ (Hack & Slash p.35), logged on the Karma log; the nuyen part goes on the core row as the price paid.
use super::ui::*;
use super::widgets::*;
use super::{App, Dlg};
use crate::{d, l};
use crate::rules;
use crate::rules::fmt_num;
use crate::value::*;

pub const KARMA_RATE: i64 = 4000;          // Hack & Slash p.35: each Karma covers 4,000¥ of a part's cost
pub const CASES: [&str; 7] = ["Commlink Case", "Briefcase", "RCC Case", "Keytar Case", "Gonzo Case", "Wearable Case", "Breadbox Case"];
const CASE_CAP: [i64; 7] = [4, 12, 8, 10, 2, 0, 999];          // capacity for case mods with a cyberdeck only (Hack & Slash p.36-37)
/// with a cyberhack in the case (Hack & Slash p.39 table): -1 = can't hold one; RCC 0 and then no room for a deck
const CASE_CAP_HACK: [i64; 7] = [-1, 4, 0, 4, 2, -1, 999];
/// Hack & Slash p.34: a cyberhack's (Data Processing, Firewall) by Rating 1-4
pub const HACK_DF: [(i64, i64); 4] = [(1, 3), (2, 4), (3, 5), (3, 6)];

/// (field, gear name, rated (true) or counted (false), core slots per unit (x2: halves), case capacity per unit)
const PARTS: [(&str, &str, bool, i64, i64); 13] = [
    ("hack", "Cyberhack", true, 0, 0),          // an external cyberjack (Hack & Slash p.34)
    ("core", "Core", true, 0, 0),
    ("attack", "Attack Module", true, -1, 0),          // -1: Rating / 3 rounded up
    ("sleaze", "Sleaze Module", true, -1, 0),
    ("internal", "Internal Program Slot", false, 2, 0),
    ("dedicated", "Dedicated Program Slot", false, 1, 0),
    ("reality", "Reality Filter", false, 4, 0),
    ("response", "Response Increase", true, -2, 0),          // -2: Rating x 2
    ("turbo", "Turbo-Charger", true, -3, 0),          // -3: Rating
    ("jacks", "Additional Jacks", false, 0, 1),
    ("hardening", "Hardening", false, 0, 1),
    ("gonzo", "Gonzo Hardening", false, 0, 2),
    ("darts", "Dart Launcher", false, 0, 1),
];
/// the builder's rows in order (the shock shield and built-in accessories after the PARTS case mods)
pub const ROWS: [&str; 16] = ["case", "hack", "core", "attack", "sleaze", "internal", "dedicated", "reality", "response", "turbo", "jacks", "hardening",
                              "gonzo", "darts", "shock", "builtins"];

pub fn blank() -> V {
    d! {"name" => "", "case" => "Commlink Case", "hack" => 0, "core" => 1, "attack" => 0, "sleaze" => 0, "internal" => 0, "dedicated" => 0, "reality" => 0,
        "response" => 0, "turbo" => 0, "jacks" => 0, "hardening" => 0, "gonzo" => 0, "darts" => 0, "shock" => 0, "shock_r" => 0,
        "builtins" => V::list(), "karma" => 0}
}

fn gear(name: &str) -> V { rules::data().gear[name].clone() }
fn price(g: &V, r: i64) -> f64 { g["cost"].num() + g["cost_r"].num() * r as f64 }
fn avail(g: &V, r: i64) -> i64 { g["avail"].int() + g["avail_r"].int() * r }

/// Hack & Slash p.37: a built-in accessory uses its own listed Capacity, else the higher of its Rating and 2
pub fn builtin_cap(g: &V, rating: i64) -> i64 {
    let c = g["cap"].py().trim_matches(|c| c == '[' || c == ']').to_string();
    c.parse::<i64>().unwrap_or(rating.max(2))
}

/// one bought part: (row field, gear name, rating, quantity, core slots, case Capacity, cost, availability)
pub struct Item { pub field: &'static str, pub name: String, pub rating: i64, pub qty: i64, pub slots: f64, pub cap: i64, pub cost: f64, pub avail: i64 }

/// every part in a design, in the builder's row order (the case first)
pub fn items(d: &V) -> Vec<Item> {
    let breadbox = d["case"].s() == "Breadbox Case";
    let mut out = vec![];
    // Hack & Slash p.39: a gonzo case built around a cyberhack costs more
    let case = if d["case"].s() == "Gonzo Case" && d["hack"].int() > 0 { "Gonzo Case (cyberhack)".to_string() } else { d["case"].py() };
    let cg = gear(&case);
    out.push(Item { field: "case", name: case.clone(), rating: 0, qty: 1, slots: 0.0, cap: 0, cost: price(&cg, 0), avail: avail(&cg, 0) });
    for (f, name, rated, per_slot, per_cap) in PARTS {
        let v = d[f].int();
        if v <= 0 { continue; }
        let g = gear(name);
        let (r, q) = if rated { (v, 1) } else { (0, v) };
        let slots = match per_slot { -1 => ((v + 2) / 3) as f64, -2 => (v * 2) as f64, -3 => v as f64, n => n as f64 / 2.0 * q as f64 };
        // Hack & Slash p.36: a breadbox case halves the price of the deck's hardware (not the case mods)
        let cost = price(&g, r) * q as f64 * if breadbox && per_cap == 0 { 0.5 } else { 1.0 };
        out.push(Item { field: f, name: name.into(), rating: r, qty: q, slots, cap: per_cap * q, cost, avail: avail(&g, r) });
    }
    if d["shock"].truthy() {          // Hack & Slash p.38: 4 Capacity, +1 per Rating (extra damage)
        let (g, r) = (gear("Shock Shield"), d["shock_r"].int().clamp(0, 4));
        out.push(Item { field: "shock", name: "Shock Shield".into(), rating: r, qty: 1, slots: 0.0, cap: 4 + r, cost: price(&g, r), avail: avail(&g, r) });
    }
    for b in d["builtins"].l() {
        let g = gear(b["name"].s());
        if !g.is_dict() { continue; }
        let r = b["rating"].int();
        out.push(Item { field: "builtins", name: b["name"].py(), rating: r, qty: 1, slots: 0.0, cap: builtin_cap(&g, r), cost: price(&g, r), avail: avail(&g, r) });
    }
    out
}

/// everything about a design: slots, capacity, cost, availability and what's wrong with it
pub struct Summary { pub dr: i64, pub slots: f64, pub slots_max: i64, pub programs: i64, pub cap: i64, pub cap_max: i64, pub cost: f64,
                     pub avail: i64, pub problems: Vec<String>, pub rows: Vec<(String, i64, i64)> }

/// one row's (cost, core slots, case Capacity) in a design (0s when it isn't used); "builtins" sums the built-in accessories
pub fn part(d: &V, f: &str) -> (f64, f64, i64) {
    items(d).iter().filter(|i| i.field == f).fold((0.0, 0.0, 0), |a, i| (a.0 + i.cost, a.1 + i.slots, a.2 + i.cap))
}

/// the builder's rows: (field, cost, slots, running cost, running slots) for each
pub fn running(d: &V) -> Vec<(&'static str, f64, f64, f64, f64)> {
    let (mut c, mut s) = (0.0, 0.0);
    ROWS.iter().map(|f| {
        let (pc, ps, _) = part(d, f);
        c += pc; s += ps;
        (*f, pc, ps, c, s)
    }).collect()
}

pub fn summary(d: &V, creation: bool) -> Summary {
    let dr = d["core"].int().max(0);
    let it = items(d);
    let slots: f64 = it.iter().map(|i| i.slots).sum();
    let cap: i64 = it.iter().map(|i| i.cap).sum();
    let cost: f64 = it.iter().map(|i| i.cost).sum();
    let av = it.iter().map(|i| i.avail).max().unwrap_or(0);
    // the case last in the bought rows, as before
    let mut rows: Vec<(String, i64, i64)> = it.iter().skip(1).map(|i| (i.name.clone(), i.rating, i.qty)).collect();
    rows.push((it[0].name.clone(), 0, 1));
    let case = d["case"].py();
    let ci = CASES.iter().position(|c| *c == case).unwrap_or(0);
    let hack = d["hack"].int();
    let (slots_max, cap_max) = (dr * 3, if hack > 0 { CASE_CAP_HACK[ci].max(0) } else { CASE_CAP[ci] });
    let mut problems = vec![];
    if dr < 1 && hack < 1 { problems.push("Nothing to build: add a core (for a deck) or a cyberhack".into()); }
    if dr < 1 && ["attack", "sleaze", "internal", "dedicated", "reality", "response", "turbo"].iter().any(|f| d[*f].int() > 0) {
        problems.push("Deck parts need a core".into());
    }
    if hack > 0 && CASE_CAP_HACK[ci] < 0 { problems.push(format!("A {} can't hold a cyberhack", case.to_lowercase())); }
    if hack > 0 && case == "RCC Case" && dr > 0 { problems.push("An RCC case with a cyberhack has no room for a deck".into()); }
    for (f, label) in [("attack", "Attack"), ("sleaze", "Sleaze")] {
        if d[f].int() > dr * 2 { problems.push(format!("{label} module above twice the Device Rating ({})", dr * 2)); }
    }
    if dr > 0 && d["attack"].int() < 1 { problems.push("No attack module: the deck has no Attack".into()); }
    if dr > 0 && d["sleaze"].int() < 1 { problems.push("No sleaze module: the deck has no Sleaze".into()); }
    if slots > slots_max as f64 { problems.push(format!("Too many parts: {} core slots used of {}", fmt_num(&V::Float(slots)), slots_max)); }
    if cap > cap_max { problems.push(format!("Case mods need {cap} Capacity; the {case} has {cap_max}")); }
    if d["hardening"].truthy() && d["gonzo"].truthy() { problems.push("Gonzo hardening already includes hardening: take one or the other".into()); }
    if d["response"].int() > 0 && hack < 1 { problems.push("Response increase only works with a cyberhack, and not with a cyberjack".into()); }
    if creation && av > 6 { problems.push(format!("Availability {av} is above 6, too high at creation")); }
    let programs = dr + d["internal"].int() + d["dedicated"].int();
    Summary { dr, slots, slots_max, programs, cap, cap_max, cost, avail: av, problems, rows }
}

/// the warnings that don't stop a purchase (the response increase note); the rest block "Buy"
fn blocking(s: &Summary) -> Vec<String> { s.problems.iter().filter(|p| !p.starts_with("Response increase")).cloned().collect() }

pub enum Done { Open, Close }

/// the dialog: returns whether it stays open
pub fn show(app: &mut App, ui: &mut Ui, d: &mut V) -> Done {
    let career = app.career();
    let creation = !career && !app.ch["manual"].truthy();
    ui.title = "Build a custom cyberdeck or cyberhack".into();
    ui.width = 760.0;
    ui.hint("Hack & Slash p.35-38: a custom deck is built around a core (its Device Rating, with three core slots per point). Every other part \
             uses core slots, and so does every device connected to the deck. Case mods use the case's Capacity. All parts are illegal.");
    let mut name = d["name"].py();
    let designs: Vec<String> = app.ch["deck_designs"].l().iter().map(|x| x["name"].py()).collect();
    ui.horizontal(|ui| {
        ui.strong("Deck name:").tip("Needed to save the design or buy the deck");
        if ui.text_s(&mut name, "Required to save or buy", 220.0) { d.set("name", name.as_str()); }
        if name.trim().is_empty() { ui.colored("A name is needed to save the design or buy the deck", BAD_FG, false); }
    });
    // loading: a design saved in this character, or a design file (shared between characters)
    ui.horizontal(|ui| {
        ui.label("Load saved design:");
        if designs.is_empty() {
            ui.enabled(false, |ui| { ui.dropdown("(none saved yet)", std::rc::Rc::new(vec!["(none saved yet)".to_string()]), 220.0, false); });
        } else {
            let cur = if designs.contains(&d["name"].py()) { d["name"].py() } else { String::new() };
            let mut opts = vec![String::new()];
            opts.extend(designs.iter().cloned());
            if let Some(n) = ui.dropdown(&cur, std::rc::Rc::new(opts), 220.0, false) {
                if let Some(x) = app.ch["deck_designs"].l().iter().find(|x| x["name"].py() == n) { *d = x.clone(); app.msg(&format!("Loaded design {n}")); }
            }
        }
        if ui.button("Load from file…").tip("Open a deck design saved to a file (for example from another character)").clicked() {
            app.pick_file("Deck design", "json", |app, p| {
                let name = p.rsplit(['/', '\\']).next().unwrap_or(&p).to_string();
                match crate::fsx::read_to_string(&p).ok().and_then(|t| V::parse(&t).ok()).filter(|v| v["deck_design"].is_dict()) {
                    Some(v) => {
                        let mut w = d! {"deck_designs" => l![v["deck_design"].clone()]};      // names by id, as in a character file
                        rules::resolve_ids(&mut w);
                        if let Some(super::Dlg::Deck { d }) = app.dialogs.last_mut() { let mut x = blank(); x.update(w["deck_designs"].at(0)); *d = x; }
                        app.msg(&format!("Loaded design from {name}"));
                    }
                    None => app.info("Load design", &format!("{name} isn't a deck design file.")),
                }
            });
        }
        if ui.button_e(!d["name"].py().trim().is_empty(), "Save to file…").tip("Save this design to a file you can load into any character").clicked() {
            let base = d["name"].py().trim().replace(['/', '\\'], "-");
            if let Some(p) = app.files.as_ref().and_then(|f| f.save(&app.start_dir_pub(), &format!("{base}.json"), "Deck design", "json")) {
                let mut x = d.clone();
                x.set("karma", 0);
                let w = rules::with_ids(&d! {"deck_designs" => l![x]});
                match crate::fsx::write(&p, d! {"deck_design" => w["deck_designs"].at(0).clone()}.to_json(Some(1))) {
                    Ok(()) => app.msg(&format!("Saved design to {p}")),
                    Err(e) => app.info("Save design", &format!("Couldn't save {p}:\n{e}")),
                }
            }
        }
    });
    // the running total: each part's cost and core slots, and the totals so far, down the right of the rows
    let run = running(d);
    let slots_max = d["core"].int().max(0) * 3;
    let tail = |ui: &mut Ui, f: &str| {
        if let Some((_, c, sl, rc, rs)) = run.iter().find(|x| x.0 == f) {
            ui.label(if *c > 0.0 { money(&V::Float(*c)) } else { "—".into() });
            ui.label(if *sl > 0.0 { fmt_num(&V::Float(*sl)) } else { "—".into() });
            ui.strong(money(&V::Float(*rc)));
            if *rs > slots_max as f64 { ui.colored(format!("{} of {slots_max}", fmt_num(&V::Float(*rs))), BAD_FG, true); }
            else { ui.label(format!("{} of {slots_max}", fmt_num(&V::Float(*rs)))); }
        }
        ui.end_row();
    };
    let num_row = |ui: &mut Ui, d: &mut V, f: &str, label: &str, lo: i64, hi: i64, tip: &str| {
        ui.label(label).tip(tip);
        if let Some(v) = ui.spin_w(d[f].int(), lo, hi, false, 70.0) { d.set(f, v); }
        tail(ui, f);
    };
    let dr = d["core"].int();
    ui.grid(false, |ui| {
        for h in ["Part", "", "Cost", "Core slots", "Running total", "Core slots used"] { ui.strong(h); }
        ui.end_row();
        ui.label("Case:");
        if let Some(c) = ui.dropdown(d["case"].s(), std::rc::Rc::new(strs(&CASES)), 200.0, false) { d.set("case", c.as_str()); }
        tail(ui, "case");
        num_row(ui, d, "hack", "Cyberhack (Rating)", 0, 4, "An external cyberjack wired to a datajack: Data Processing / Firewall 1/3, 2/4, 3/5, 3/6; 20,000¥ per Rating; 0 = none");
        num_row(ui, d, "core", "Core (Device Rating; 0 = no deck)", 0, 4, "The deck's Device Rating: 5,000¥ per point");
        num_row(ui, d, "attack", "Attack module (Attack)", 0, (dr * 2).min(4), "Attack = its rating, up to twice the Device Rating; Rating ÷ 3 core slots");
        num_row(ui, d, "sleaze", "Sleaze module (Sleaze)", 0, (dr * 2).min(4), "Sleaze = its rating, up to twice the Device Rating; Rating ÷ 3 core slots");
        num_row(ui, d, "internal", "Internal program slots", 0, 12, "One more program slot each, 1 core slot each");
        num_row(ui, d, "dedicated", "Dedicated program slots", 0, 12, "A slot for one fixed program, ½ core slot each");
        let mut rf = d["reality"].int() > 0;
        ui.label("Reality filter").tip("2 core slots; with a cyberhack, unlocks the cyberjack Matrix Edge actions");
        if ui.checkbox(&mut rf, "") { d.set("reality", rf as i64); }
        tail(ui, "reality");
        num_row(ui, d, "response", "Response increase", 0, 3, "+1 VR initiative die per point; 2 core slots per point; cyberhack only, runs hot");
        num_row(ui, d, "turbo", "Turbo-charger", 0, 3, "Wild dice on Matrix actions while on (risking Matrix damage); 1 core slot per point");
        num_row(ui, d, "jacks", "Additional jacks (case mod)", 0, 12, "An extra universal dataport each, 1 Capacity each");
        let mut hd = d["hardening"].int() > 0;
        ui.label("Hardening (case mod)").tip("The hardware can't be damaged unless targeted directly; 1 Capacity");
        if ui.checkbox(&mut hd, "") { d.set("hardening", hd as i64); }
        tail(ui, "hardening");
        let mut gz = d["gonzo"].int() > 0;
        ui.label("Gonzo hardening (case mod)").tip("Hardening that also lets the case be used for melee attacks and blocks; 2 Capacity");
        if ui.checkbox(&mut gz, "") { d.set("gonzo", gz as i64); }
        tail(ui, "gonzo");
        num_row(ui, d, "darts", "Dart launcher shots (case mod)", 0, 12, "A hidden dart launcher, 1 Capacity per shot");
        let mut sh = d["shock"].truthy();
        ui.label("Shock shield (case mod)").tip("Shocks anyone touching the case for 6S(e), +2S(e) per Rating (max 14S(e)); 4 + Rating Capacity; using it shuts the deck down");
        ui.horizontal(|ui| {
            if ui.checkbox(&mut sh, "") { d.set("shock", sh as i64); }
            ui.enabled(sh, |ui| { ui.label("Rating"); if let Some(v) = ui.spin_w(d["shock_r"].int(), 0, 4, false, 60.0) { d.set("shock_r", v); } });
        });
        tail(ui, "shock");
        // built-in accessories (Hack & Slash p.37): any electronic device, Capacity = its listed Capacity or the higher of Rating and 2
        ui.label("Built-in accessories (case mod)").tip("A device built into the case doesn't use core slots or count as a connected device");
        let opts = builtin_options();
        if let Some(n) = ui.dropdown("", std::rc::Rc::new([vec![String::new()], opts].concat()), 200.0, false) {
            if !n.is_empty() {
                let g = gear(&n);
                if !d["builtins"].is_list() { d.set("builtins", V::list()); }
                d["builtins"].lm().push(d! {"name" => n.as_str(), "rating" => g["rmin"].int().max(if g["rmax"].truthy() { 1 } else { 0 })});
            }
        }
        tail(ui, "builtins");
        let mut drop: Option<usize> = None;
        for k in 0..d["builtins"].len() {
            let (n, r) = (d["builtins"][k]["name"].py(), d["builtins"][k]["rating"].int());
            let g = gear(&n);
            ui.label(format!("    • {n}"));
            ui.horizontal(|ui| {
                if g["rmax"].truthy() { if let Some(v) = ui.spin_w(r, g["rmin"].int().max(1), g["rmax"].int(), false, 60.0) { d["builtins"][k].set("rating", v); } }
                if ui.button("×").tip("Remove").clicked() { drop = Some(k); }
            });
            ui.label(money(&V::Float(price(&g, r))));
            ui.label(format!("{} Cap.", builtin_cap(&g, r)));
            ui.end_row();
        }
        if let Some(k) = drop { d["builtins"].lm().remove(k); }
    });
    let s = summary(d, creation);
    ui.separator();
    ui.strong(format!("Device Rating {} · Attack {} · Sleaze {} · Program slots {} · Core slots {} of {} used ({} left for devices) · Case Capacity {} of {}",
                      s.dr, d["attack"].int(), d["sleaze"].int(), s.programs, fmt_num(&V::Float(s.slots)), s.slots_max,
                      fmt_num(&V::Float((s.slots_max as f64 - s.slots).max(0.0))), s.cap, if s.cap_max >= 999 { "unlimited".into() } else { s.cap_max.to_string() }));
    if d["hack"].int() > 0 {          // Hack & Slash p.34
        let (dp, fw) = HACK_DF[(d["hack"].int().clamp(1, 4) - 1) as usize];
        ui.strong(format!("Cyberhack Rating {}: Data Processing {dp} · Firewall {fw} (no Matrix initiative bonus; biofeedback always Stun)", d["hack"].int()));
    }
    ui.label(format!("Cost {} · Availability {}(I){}", money(&V::Float(s.cost)), s.avail,
                     if d["case"].s() == "Breadbox Case" { " · breadbox: hardware at half price, but not portable" } else { "" }));
    for p in &s.problems { ui.colored(p, if p.starts_with("Response increase") { HINT } else { BAD_FG }, false); }
    // paying: nuyen, and in career mode Karma at 4,000¥ each (Hack & Slash p.35)
    let (nuyen, karma) = if career { (app.r["career"]["nuyen"]["balance"].num(), app.r["career"]["karma"]["available"].int()) }
                         else { (app.r["nuyen"]["remaining"].num(), 0) };
    let kmax = ((s.cost / KARMA_RATE as f64).ceil() as i64).min(karma.max(0));
    if d["karma"].int() > kmax { d.set("karma", kmax); }
    let k = d["karma"].int();
    let pay_nuyen = (s.cost - (k * KARMA_RATE) as f64).max(0.0);
    if career {
        ui.horizontal(|ui| {
            ui.label("Pay with Karma:").tip("Hack & Slash p.35: once the plans are found and the parts built (extended tests), each Karma covers 4,000¥");
            if let Some(v) = ui.spin_w(k, 0, kmax, false, 70.0) { d.set("karma", v); }
            ui.label(format!("Karma (of {karma}) → nuyen to pay {}", money(&V::Float(pay_nuyen))));
        });
    } else {
        ui.hint("At creation the deck is paid in nuyen; Karma can be turned into nuyen on the Summary page.");
    }
    let afford = pay_nuyen <= nuyen && k <= karma;
    let block = blocking(&s);
    if !afford { ui.colored(format!("Not enough nuyen: {} needed, {} available", money(&V::Float(pay_nuyen)), money(&V::Float(nuyen))), BAD_FG, true); }
    let named = !d["name"].py().trim().is_empty();
    let mut done = Done::Open;
    ui.horizontal(|ui| {
        if ui.button_e(named, "Save design").tip("Keep this design in the character file").clicked() { save(app, d); }
        if ui.button_e(named && designs.contains(&d["name"].py()), "Delete design").clicked() {
            let n = d["name"].py();
            app.ch["deck_designs"].lm().retain(|x| x["name"].py() != n);
            app.msg(&format!("Deleted design {n}"));
        }
        let can = named && afford && block.is_empty();
        let why = if !named { "Give the deck a name" } else if !block.is_empty() { "Fix the problems listed first" } else if !afford { "Not enough nuyen" } else { "Add the parts to your gear" };
        if ui.button_e(can, "Buy").tip(why).clicked() { buy(app, d, &s, pay_nuyen, k, career); done = Done::Close; }
        if ui.button("Close").clicked() { done = Done::Close; }
    });
    done
}

fn save(app: &mut App, d: &V) {
    if !app.ch["deck_designs"].is_list() { app.ch.set("deck_designs", V::list()); }
    let n = d["name"].py();
    let mut x = d.clone();
    x.set("karma", 0);
    let list = app.ch["deck_designs"].lm();
    match list.iter().position(|y| y["name"].py() == n) { Some(i) => list[i] = x, None => list.push(x) }
    app.msg(&format!("Saved design {n}"));
}

fn buy(app: &mut App, d: &V, s: &Summary, pay_nuyen: f64, karma: i64, career: bool) {
    let n = d["name"].py();
    for (i, (name, r, q)) in s.rows.iter().enumerate() {
        let mut it = d! {"name" => name.as_str(), "rating" => if *r > 0 { V::Int(*r) } else { V::from("") }, "qty" => if *q > 1 { V::Int(*q) } else { V::from("") },
                         "grade" => "", "capacity" => false, "contents" => "", "label" => n.as_str(), "in_play" => career};
        if career { it.set("paid", if i == 0 { V::Int(pay_nuyen.round() as i64) } else { V::Int(0) }); }          // the whole nuyen price on the core
        app.ch["gear"].push(it);
    }
    if career && karma > 0 {
        super::pages::log_add(&mut app.ch, Some(d! {"date" => "", "reason" => format!("Custom cyberdeck {n}: parts paid with Karma (Hack & Slash p.35)"),
            "earned" => "", "type" => "Other", "what" => "", "from" => "", "to" => "", "override" => karma, "from_page" => "Gear (custom deck)"}), None);
    }
    if career { app.preconfirmed = true; }          // the dialog showed the price
    app.msg(&format!("Bought {n}: {} parts{}", s.rows.len(), if karma > 0 { format!(", {karma} Karma") } else { String::new() }));
}

/// electronic devices that can be built into a deck case: the Electronics catalogue without the deck's own parts and cases
fn builtin_options() -> Vec<String> {
    let skip: Vec<&str> = PARTS.iter().map(|p| p.1).chain(CASES.iter().copied()).chain(["Shock Shield"]).collect();
    let mut v: Vec<String> = rules::data().data["gear"].l().iter().filter(|g| g["area"].s() == "Electronics" && !skip.contains(&g["name"].s()))
        .map(|g| g["name"].py()).collect();
    v.sort_by_key(|x| x.to_lowercase());
    v
}

pub fn open(app: &mut App) { app.dialogs.push(Dlg::Deck { d: blank() }); }
