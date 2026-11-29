//! The vehicle builder's "Design from scratch" mode: Double Clutch's "Build Your Dream" (p.147-157) and the mods on the
//! design, worked out by ShadowrunBAV's rules (`bav_core`, MIT, by reverend0). The design (a `bav_core::Design`, as JSON in a
//! `V`) lives in the builder's `d["scratch"]`; buying adds a "Designed vehicle" gear row that carries it, and the rules engine
//! prices that row with `bav_core` too (rules::DESIGNED). The spreadsheet can't work a design out (it shows the item at 0¥),
//! so designed vehicles are an app-only feature: the app and the sheet differ here on purpose.
use super::ui::*;
use super::widgets::*;
use super::vehicle::Done;
use super::App;
use crate::d;
use crate::rules;
use crate::value::*;
use bav_core::{Catalog, Design};

fn cat() -> &'static Catalog { Catalog::builtin() }

/// the design in the builder, as a bav_core Design (defaults where it's missing)
pub fn design_of(v: &V) -> Design {
    let js: serde_json::Value = serde_json::from_str(&v.to_json(None)).unwrap_or(serde_json::Value::Null);
    serde_json::from_value(js).unwrap_or_default()
}
pub fn to_v(des: &Design) -> V { V::from_json(&serde_json::to_value(des).unwrap_or(serde_json::Value::Null)) }

fn kind_name(k: bav_core::catalog::Kind) -> &'static str {
    use bav_core::catalog::Kind::*;
    match k { Ground => "ground", Water => "water", Air => "air", Drone => "drone" }
}

/// the form, the worked-out design, and Save / Buy; the name and loading are drawn by vehicle::show
pub fn show(app: &mut App, ui: &mut Ui, d: &mut V, career: bool) -> Done {
    let c = cat();
    let mut des = design_of(&d["scratch"]);
    des.name = d["name"].py().trim().to_string();
    // the base: chassis, powertrain, console (the labels carry each one's main numbers)
    let ch_names: Vec<String> = c.chassis.iter().map(|x| format!("{} ({}, Body {}, {} BP)", x.name, kind_name(x.kind), x.body, x.build_points)).collect();
    let pt_names: Vec<String> = c.powertrain.iter().map(|x| format!("{} ({}, Top {}, {} BP)", x.name, kind_name(x.medium), x.top_speed, x.build_points)).collect();
    let co_names: Vec<String> = c.console.iter().map(|x| format!("{} (Pilot {}, Sensor {}, {} BP)", x.name, x.pilot, x.sensor, x.build_points)).collect();
    let pick = |ui: &mut Ui, label: &str, names: &[String], ids: Vec<&String>, cur: &mut String| {
        ui.label(label);
        let shown = ids.iter().position(|i| **i == *cur).map(|k| names[k].clone()).unwrap_or_default();
        if let Some(n) = ui.dropdown(&shown, std::rc::Rc::new([vec![String::new()], names.to_vec()].concat()), 420.0, false) {
            *cur = names.iter().position(|x| *x == n).map(|k| ids[k].clone()).unwrap_or_default();
        }
        ui.end_row();
    };
    ui.grid(false, |ui| {
        pick(ui, "Chassis", &ch_names, c.chassis.iter().map(|x| &x.id).collect(), &mut des.chassis);
        pick(ui, "Powertrain", &pt_names, c.powertrain.iter().map(|x| &x.id).collect(), &mut des.powertrain);
        pick(ui, "Console", &co_names, c.console.iter().map(|x| &x.id).collect(), &mut des.console);
    });
    // other books
    ui.horizontal(|ui| {
        ui.label("Other books:");
        for b in &c.book {
            let mut on = des.books.contains(&b.id);
            if ui.checkbox(&mut on, &b.name) {
                if on { des.books.push(b.id.clone()); } else { des.books.retain(|x| *x != b.id); }
            }
        }
    });
    // design options: a level each (negative = the improvement in reverse, p.149)
    ui.strong("Design options (levels; negative works in reverse)");
    let mut lv = serde_json::to_value(&des.improvements).unwrap_or_default();
    ui.grid(false, |ui| {
        for (k, imp) in c.improvement.iter().enumerate() {
            let cur = lv.get(&imp.id).and_then(|x| x.as_i64()).unwrap_or(0);
            ui.label(&imp.name).tip(&format!("{} Build Points per level{}", imp.per_level, if imp.max_level > 0 { format!(", at most {}", imp.max_level) } else { String::new() }));
            if let Some(v) = ui.spin_w(cur, -20, 20, false, 70.0) { lv[&imp.id] = serde_json::json!(v); }
            if k % 3 == 2 { ui.end_row(); }
        }
        ui.end_row();
    });
    if let Ok(x) = serde_json::from_value(lv) { des.improvements = x; }
    // design modifications and quality factors
    let tick_list = |ui: &mut Ui, title: &str, items: Vec<(&String, &String)>, list: &mut Vec<String>| {
        ui.strong(title);
        ui.grid(false, |ui| {          // four to a row, so long lists don't run off the dialog
            for (k, (id, name)) in items.into_iter().enumerate() {
                let mut on = list.contains(id);
                if ui.checkbox(&mut on, name) { if on { list.push(id.clone()); } else { list.retain(|x| x != id); } }
                if k % 4 == 3 { ui.end_row(); }
            }
            ui.end_row();
        });
    };
    tick_list(ui, "Design modifications", c.modification.iter().map(|m| (&m.id, &m.name)).collect(), &mut des.modifications);
    tick_list(ui, "Quality factors", c.quality.iter().map(|q| (&q.id, &q.name)).collect(), &mut des.qualities);
    // mods ("Making It Yours"), installed afterward or built into the design
    ui.horizontal(|ui| {
        ui.strong("Mods:");
        let offered: Vec<&bav_core::catalog::Mod> = c.mods.iter().filter(|m| m.book.as_ref().map(|b| des.books.contains(b)).unwrap_or(true)).collect();
        let names: Vec<String> = offered.iter().map(|m| m.name.clone()).collect();
        if let Some(n) = ui.dropdown("", std::rc::Rc::new([vec![String::new()], names.clone()].concat()), 320.0, false) {
            if let Some(m) = offered.iter().find(|m| m.name == n) {
                des.mods.push(bav_core::design::InstalledMod { id: m.id.clone(), rating: m.rating_min.unwrap_or(0), count: 1, ..Default::default() });
            }
        }
    });
    let mut drop: Option<usize> = None;
    if !des.mods.is_empty() {
        ui.grid(true, |ui| {
            for h in ["Mod", "Rating", "Count", "Built in", ""] { ui.strong(h); }
            ui.end_row();
            for (k, m) in des.mods.iter_mut().enumerate() {
                let info = c.vehicle_mod(&m.id);
                ui.label(info.map(|x| x.name.clone()).unwrap_or(m.id.clone()));
                match info.and_then(|x| Some((x.rating_min?, x.rating_max?))) {
                    Some((lo, hi)) => { if let Some(v) = ui.spin_w(m.rating as i64, lo as i64, hi as i64, false, 60.0) { m.rating = v as i32; } }
                    None => { ui.label(""); }
                }
                if info.map(|x| x.many).unwrap_or(false) { if let Some(v) = ui.spin_w(m.count as i64, 1, 99, false, 60.0) { m.count = v as i32; } } else { ui.label(""); }
                ui.checkbox(&mut m.built_in, "");
                if ui.button("×").tip("Remove").clicked() { drop = Some(k); }
                ui.end_row();
            }
        });
    }
    if let Some(k) = drop { des.mods.remove(k); }
    d.set("scratch", to_v(&des));
    // the worked-out design
    let rep = bav_core::evaluate(&des, c);
    let mut problems: Vec<String> = vec![];
    let mut total = 0i64;
    ui.separator();
    match &rep {
        Err(e) => { ui.hint(if des.chassis.is_empty() || des.powertrain.is_empty() || des.console.is_empty() { "Choose a chassis, powertrain and console." } else { e.as_str() }); }
        Ok(r) => {
            total = r.total_cost;
            ui.strong(rules::design_stat_text(r));
            ui.label(format!("Build Points {} × {} = Build Point Value {} · Price {} (parts {}) · With mods installed afterward {} · Availability {}",
                             r.base_points, r.multiplier, r.build_point_value, money(&V::Int(r.cost)), money(&V::Int(r.parts_cost)), money(&V::Int(r.total_cost)), r.availability));
            // the running totals: Build Points line by line (then the quality factors), and the mods' slots and price
            ui.grid(true, |ui| {
                for h in ["Build Points", "Points", "Running total"] { ui.strong(h); }
                ui.end_row();
                let mut run = 0;
                for l in &r.build_points {
                    run += l.points;
                    ui.label(&l.label); ui.label(l.points.to_string()); ui.strong(run.to_string());
                    ui.end_row();
                }
                for f in &r.multipliers { ui.label(format!("× {}", f.label)); ui.label(format!("× {}", f.factor)); ui.label(""); ui.end_row(); }
                ui.strong("Build Point Value"); ui.label(""); ui.strong(format!("{} → {}", r.build_point_value, money(&V::Int(r.cost))));
                ui.end_row();
            });
            if !r.mods.lines.is_empty() {
                ui.grid(true, |ui| {
                    for h in ["Mod", "Slots", "Slots so far", "Price", "Running total", "Built in"] { ui.strong(h); }
                    ui.end_row();
                    let (mut sl, mut pr) = (0.0, r.cost);
                    ui.label("The vehicle"); ui.label(""); ui.label(""); ui.label(money(&V::Int(r.cost))); ui.strong(money(&V::Int(pr))); ui.label("");
                    ui.end_row();
                    for m in &r.mods.lines {
                        sl += m.slots;
                        if !m.built_in { pr += m.price; }          // a built-in mod's price is in the vehicle's (its Build Points)
                        ui.label(&m.label);
                        ui.label(bav_core::mods::number(m.slots));
                        ui.label(bav_core::mods::number(sl));
                        ui.label(if m.built_in { format!("{} BP", m.build_points) } else { money(&V::Int(m.price)) });
                        ui.strong(money(&V::Int(pr)));
                        ui.label(if m.built_in { "yes" } else { "" });
                        ui.end_row();
                    }
                });
            }
            ui.label(format!("Design test: Engineering + Logic ({} with a 1-day interval, {} 1-week, {} 1-month); build: threshold {}, 1-week interval",
                             r.design_test.day, r.design_test.week, r.design_test.month, r.design_test.build_threshold));
            if !r.mods.lines.is_empty() || r.mods.hardpoints.used > 0.0 {
                let slots: Vec<String> = r.mods.slots.iter().map(|s| format!("{} {} of {}", s.category, bav_core::mods::number(s.used), s.available)).collect();
                ui.label(format!("Mod slots: {} · Hardpoints {} of {}", slots.join(", "), bav_core::mods::number(r.mods.hardpoints.used),
                                 bav_core::mods::number(r.mods.hardpoints.free + r.mods.hardpoints.added)));
            }
            for n in &r.notes { ui.hint(n); }
            problems = r.problems.clone();
        }
    }
    for p in &problems { ui.colored(p, BAD_FG, false); }
    let money_left = if career { app.r["career"]["nuyen"]["balance"].num() } else { app.r["nuyen"]["remaining"].num() };
    let afford = (total as f64) <= money_left;
    if rep.is_ok() && !afford { ui.colored(format!("Not enough nuyen: {} needed, {} available", money(&V::Int(total)), money(&V::Float(money_left))), BAD_FG, true); }
    let named = !des.name.is_empty();
    let mut done = Done::Open;
    ui.horizontal(|ui| {
        if ui.button_e(named, "Save design").tip("Keep this design in the character file").clicked() { super::vehicle::save_pub(app, d); }
        if ui.button("Import .bav…").tip("Open a design made in ShadowrunBAV").clicked() {
            app.pick_file("ShadowrunBAV design", "bav", |app, p| {
                let name = p.rsplit(['/', '\\']).next().unwrap_or(&p).to_string();
                match crate::fsx::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| bav_core::files::from_text(&t)) {
                    Ok(x) => {
                        if let Some(super::Dlg::Vehicle { d }) = app.dialogs.last_mut() {
                            if !x.name.is_empty() { d.set("name", x.name.as_str()); }
                            d.set("scratch", to_v(&x));
                        }
                        app.msg(&format!("Imported {name}"));
                    }
                    Err(e) => app.info("Import .bav", &format!("Couldn't read {name}:\n{e}")),
                }
            });
        }
        if ui.button_e(named, "Export .bav…").tip("Save this design as a ShadowrunBAV file").clicked() {
            let base = des.name.replace(['/', '\\'], "-");
            if let Some(p) = app.files.as_ref().and_then(|f| f.save(&app.start_dir_pub(), &format!("{base}.bav"), "ShadowrunBAV design", "bav")) {
                match crate::fsx::write(&p, bav_core::files::to_text(&des)) {
                    Ok(()) => app.msg(&format!("Exported {p}")),
                    Err(e) => app.info("Export .bav", &format!("Couldn't save {p}:\n{e}")),
                }
            }
        }
        let can = named && rep.is_ok() && problems.is_empty() && afford;
        let why = if !named { "Give the design a name" } else if rep.is_err() { "Choose a chassis, powertrain and console" }
                  else if !problems.is_empty() { "Fix the problems listed first" } else if !afford { "Not enough nuyen" } else { "Add the vehicle to your gear" };
        if ui.button_e(can, "Buy").tip(why).clicked() {
            let mut row = d! {"name" => rules::DESIGNED, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "",
                              "label" => des.name.as_str(), "in_play" => career, "design" => to_v(&des)};
            if career { row.set("paid", V::Int(total)); app.preconfirmed = true; }
            app.ch["gear"].push(row);
            app.msg(&format!("Bought {}", des.name));
            done = Done::Close;
        }
        if ui.button("Close").clicked() { done = Done::Close; }
    });
    done
}
