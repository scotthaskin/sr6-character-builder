//! Custom vehicle / drone builder: a dialog opened from the Gear page (user's request, Nov 2026).
//!
//! A design is a base vehicle or drone plus Double Clutch modifications ({name, base, mods: [{name, rating, qty}]}). The
//! builder doesn't hold rules of its own: it runs the rules engine on a scratch copy of the character that has only the
//! vehicle and its mods, so slots, hardpoints, mount sizes, drone-only mods, Body / Rating limits, vehicle-dependent prices
//! and the stats with mods all come from `rules::compute` (Double Clutch p.121-144). Designs can be saved in the character
//! (`ch["vehicle_designs"]`) or to a file, and bought: the vehicle (labelled with the design's name) and its mods become gear
//! rows, the mods fitted to it. Bought in play, the whole price is the vehicle row's `paid`.
use super::ui::*;
use super::widgets::*;
use super::{App, Dlg};
use crate::{d, l};
use crate::rules;
use crate::value::*;

pub fn blank() -> V { d! {"name" => "", "base" => "", "mods" => V::list()} }

fn vehicles() -> Vec<String> {
    let mut v: Vec<String> = rules::data().data["gear"].l().iter().filter(|g| g["cat"].s() == "Vehicle" || g["cat"].s() == "Drone")
        .map(|g| g["name"].py()).collect();
    v.sort_by_key(|x| x.to_lowercase());
    v
}
fn mods() -> Vec<String> {
    let mut v: Vec<String> = rules::data().data["gear"].l().iter().filter(|g| g["cat"].s() == "Vehicle Mod").map(|g| g["name"].py()).collect();
    v.sort_by_key(|x| x.to_lowercase());
    v
}

fn row(name: &str, rating: V, qty: V, contents: &str, label: &str, in_play: bool) -> V {
    d! {"name" => name, "rating" => rating, "qty" => qty, "grade" => "", "capacity" => false, "contents" => contents, "label" => label, "in_play" => in_play}
}

/// the gear rows a design becomes: the vehicle first, then its mods fitted to it
pub fn rows(d: &V, in_play: bool) -> Vec<V> {
    let base = d["base"].py();
    let mut out = vec![row(&base, V::from(""), V::from(""), "", d["name"].s().trim(), in_play)];
    for m in d["mods"].l() {
        let r = if m["rating"].int() > 0 { V::Int(m["rating"].int()) } else { V::from("") };
        let q = if m["qty"].int() > 1 { V::Int(m["qty"].int()) } else { V::from("") };
        out.push(row(m["name"].s(), r, q, &base, "", in_play));
    }
    out
}

/// the rules engine's view of a design: its gear rows (status, unit, total, avail, notes, vstats ...)
pub fn computed(ch: &V, d: &V, in_play: bool) -> Vec<V> {
    if d["base"].py().is_empty() { return vec![]; }
    let mut tmp = ch.clone();
    tmp["gear"] = V::List(rows(d, in_play));
    rules::compute(&tmp)["gear"].l().to_vec()
}

pub enum Done { Open, Close }

pub fn show(app: &mut App, ui: &mut Ui, d: &mut V) -> Done {
    let career = app.career();
    ui.title = "Build a custom vehicle or drone".into();
    ui.width = 860.0;
    ui.hint("Pick a vehicle or drone, then add Double Clutch modifications (p.121-144). Slots, hardpoints, weapon mounts, drone-only mods and \
             Body / Rating limits are checked as on the Gear page, and the stats are shown with the mods applied.");
    let mut name = d["name"].py();
    let designs: Vec<String> = app.ch["vehicle_designs"].l().iter().map(|x| x["name"].py()).collect();
    ui.horizontal(|ui| {
        ui.strong("Design name:").tip("Needed to save the design or buy the vehicle");
        if ui.text_s(&mut name, "Required to save or buy", 220.0) { d.set("name", name.as_str()); }
        if name.trim().is_empty() { ui.colored("A name is needed to save the design or buy the vehicle", BAD_FG, false); }
    });
    ui.horizontal(|ui| {
        ui.label("Load saved design:");
        if designs.is_empty() {
            ui.enabled(false, |ui| { ui.dropdown("(none saved yet)", std::rc::Rc::new(vec!["(none saved yet)".to_string()]), 220.0, false); });
        } else {
            let cur = if designs.contains(&d["name"].py()) { d["name"].py() } else { String::new() };
            if let Some(n) = ui.dropdown(&cur, std::rc::Rc::new([vec![String::new()], designs.clone()].concat()), 220.0, false) {
                if let Some(x) = app.ch["vehicle_designs"].l().iter().find(|x| x["name"].py() == n) { *d = x.clone(); app.msg(&format!("Loaded design {n}")); }
            }
        }
        if ui.button("Load from file…").tip("Open a vehicle design saved to a file (for example from another character)").clicked() {
            app.pick_file("Vehicle design", "json", |app, p| {
                let name = p.rsplit(['/', '\\']).next().unwrap_or(&p).to_string();
                match crate::fsx::read_to_string(&p).ok().and_then(|t| V::parse(&t).ok()).filter(|v| v["vehicle_design"].is_dict()) {
                    Some(v) => {
                        let mut w = d! {"vehicle_designs" => l![v["vehicle_design"].clone()]};      // names by id, as in a character file
                        rules::resolve_ids(&mut w);
                        if let Some(super::Dlg::Vehicle { d }) = app.dialogs.last_mut() { let mut x = blank(); x.update(w["vehicle_designs"].at(0)); *d = x; }
                        app.msg(&format!("Loaded design from {name}"));
                    }
                    None => app.info("Load design", &format!("{name} isn't a vehicle design file.")),
                }
            });
        }
        if ui.button_e(!d["name"].py().trim().is_empty(), "Save to file…").tip("Save this design to a file you can load into any character").clicked() {
            let base = d["name"].py().trim().replace(['/', '\\'], "-");
            if let Some(p) = app.files.as_ref().and_then(|f| f.save(&app.start_dir_pub(), &format!("{base}.json"), "Vehicle design", "json")) {
                let w = rules::with_ids(&d! {"vehicle_designs" => l![d.clone()]});
                match crate::fsx::write(&p, d! {"vehicle_design" => w["vehicle_designs"].at(0).clone()}.to_json(Some(1))) {
                    Ok(()) => app.msg(&format!("Saved design to {p}")),
                    Err(e) => app.info("Save design", &format!("Couldn't save {p}:\n{e}")),
                }
            }
        }
    });
    // two ways to build: a stock vehicle with mods (our rules, checked against the spreadsheet), or a design from scratch
    // (Double Clutch "Build Your Dream", worked out by ShadowrunBAV; app only)
    let mut scratch = d["mode"].s() == "scratch";
    ui.horizontal(|ui| {
        ui.radio(&mut scratch, false, "Stock vehicle + mods");
        ui.radio(&mut scratch, true, "Design from scratch (Double Clutch p.147-157, worked out by ShadowrunBAV)");
    });
    d.set("mode", if scratch { "scratch" } else { "stock" });
    if scratch { return super::vehicle_design::show(app, ui, d, career); }
    ui.horizontal(|ui| {
        ui.strong("Vehicle / drone:");
        if let Some(b) = ui.dropdown(d["base"].s(), std::rc::Rc::new([vec![String::new()], vehicles()].concat()), 300.0, false) { d.set("base", b.as_str()); }
        ui.label("Add a modification:");
        if let Some(m) = ui.dropdown("", std::rc::Rc::new([vec![String::new()], mods()].concat()), 300.0, false) {
            if !m.is_empty() {
                let g = &rules::data().gear[m.as_str()];
                if !d["mods"].is_list() { d.set("mods", V::list()); }
                d["mods"].lm().push(d! {"name" => m.as_str(), "rating" => g["rmin"].int().max(if g["rmax"].truthy() { 1 } else { 0 }), "qty" => 1});
            }
        }
    });
    let base = d["base"].py();
    if base.is_empty() { ui.hint("Choose a vehicle or drone to start."); }
    else { ui.label(format!("{base}: {}", rules::data().gear[base.as_str()]["stats"].py())); }
    let comp = computed(&app.ch, d, career);
    // the running totals: each mod's slots (by category) and hardpoints, and the totals so far against the vehicle's limits
    let use_: Vec<(String, V, V)>;
    let (body, hp_free);
    {
        let mut tmp = app.ch.clone();
        tmp["gear"] = V::List(rows(d, career));
        let mounted = rules::mounted_on(&tmp);
        use_ = if comp.is_empty() { vec![] } else { (1..tmp["gear"].len()).map(|i| rules::vmod_use(&tmp, i, 0, &mounted)).collect() };
        let room = if comp.is_empty() { (0, V::Int(0)) } else { rules::vehicle_room(&tmp, 0, &mounted) };
        body = room.0; hp_free = room.1;
    }
    // the mods with their status and cost, and the running total (the vehicle's own price first)
    let mut drop: Option<usize> = None;
    let mut total = comp.first().map(|v| v["total"].num()).unwrap_or(0.0);
    if !comp.is_empty() {
        ui.grid(true, |ui| {
            for h in ["Part", "Rating", "Qty", "Status", "Cost", "Running total", "Slots", "Slots used so far", "Hardpoints", "Hardpoints so far", ""] { ui.strong(h); }
            ui.end_row();
            ui.strong(&base); ui.label(""); ui.label(""); ui.status(comp[0]["status"].s()); ui.label(money(&comp[0]["total"])); ui.strong(money(&V::Float(total)));
            ui.label(format!("Body {body} per category")); ui.label("—"); ui.label(format!("{} free", rules::fmt_num(&hp_free))); ui.label("—"); ui.label("");
            ui.end_row();
            for k in 0..d["mods"].len() {
                let m = d["mods"][k].clone();
                let g = rules::data().gear[m["name"].s()].clone();
                let c = &comp[k + 1];
                total += c["total"].num();
                ui.label(m["name"].py()).tip(&g["stats"].py());
                if g["rmax"].truthy() { if let Some(v) = ui.spin_w(m["rating"].int(), g["rmin"].int().max(1), g["rmax"].int(), false, 70.0) { d["mods"][k].set("rating", v); } }
                else { ui.label(""); }
                if let Some(v) = ui.spin_w(m["qty"].int().max(1), 1, 99, false, 60.0) { d["mods"][k].set("qty", v); }
                ui.status(c["status"].s());
                ui.label(money(&c["total"]));
                ui.strong(money(&V::Float(total)));
                let (cat, sl, hp) = use_.get(k).cloned().unwrap_or((String::new(), V::Int(0), V::Int(0)));
                ui.label(if cat.is_empty() || sl == 0 { "—".to_string() } else { format!("{cat} {}", rules::fmt_num(&sl)) });
                if cat.is_empty() { ui.label("—"); } else {
                    let so_far = use_[..=k].iter().filter(|u| u.0 == cat).fold(V::Int(0), |a, u| a + u.1.clone());
                    let t = format!("{cat} {} of {body}", rules::fmt_num(&so_far));
                    if so_far > body { ui.colored(t, BAD_FG, true); } else { ui.label(t); }
                }
                ui.label(if hp == 0 { "—".to_string() } else { rules::fmt_num(&hp) });
                let hp_so_far = use_[..=k].iter().fold(V::Int(0), |a, u| a + u.2.clone());
                let t = format!("{} of {}", rules::fmt_num(&hp_so_far), rules::fmt_num(&hp_free));
                if hp_so_far > hp_free { ui.colored(t, BAD_FG, true); } else { ui.label(t); }
                if ui.button("×").tip("Remove").clicked() { drop = Some(k); }
                ui.end_row();
            }
        });
    }
    if let Some(k) = drop { d["mods"].lm().remove(k); }
    let problems: Vec<String> = comp.iter().filter(|c| c["status"].s() != "OK").map(|c| format!("{}: {}", c["name"].py(), c["status"].py())).collect();
    if let Some(v) = comp.first() {
        let with = v["vstats"].py();
        ui.separator();
        ui.strong(if with.is_empty() { "Stats: unchanged by the mods".to_string() } else { format!("With mods: {with}") });
        let mut cats: Vec<(String, V)> = vec![];
        for (cat, sl, _) in &use_ {
            if cat.is_empty() { continue; }
            match cats.iter_mut().find(|x| x.0 == *cat) { Some(x) => x.1 = x.1.clone() + sl.clone(), None => cats.push((cat.clone(), sl.clone())) }
        }
        let hp_used = use_.iter().fold(V::Int(0), |a, u| a + u.2.clone());
        ui.label(format!("Slots used (Body {body} per category): {} · Hardpoints {} of {}",
                         if cats.is_empty() { "none".into() } else { cats.iter().map(|(c, v)| format!("{c} {}", rules::fmt_num(v))).collect::<Vec<_>>().join(", ") },
                         rules::fmt_num(&hp_used), rules::fmt_num(&hp_free)));
        let av = comp.iter().map(|c| c["avail"].int()).max().unwrap_or(0);
        ui.label(format!("Cost {} · Availability {av}", money(&V::Float(total))));
    }
    for p in &problems { ui.colored(p, BAD_FG, false); }
    let money_left = if career { app.r["career"]["nuyen"]["balance"].num() } else { app.r["nuyen"]["remaining"].num() };
    let afford = total <= money_left;
    if !comp.is_empty() && !afford {
        ui.colored(format!("Not enough nuyen: {} needed, {} available", money(&V::Float(total)), money(&V::Float(money_left))), BAD_FG, true);
    }
    let named = !d["name"].py().trim().is_empty();
    let mut done = Done::Open;
    ui.horizontal(|ui| {
        if ui.button_e(named && !base.is_empty(), "Save design").tip("Keep this design in the character file").clicked() { save(app, d); }
        if ui.button_e(named && designs.contains(&d["name"].py()), "Delete design").clicked() {
            let n = d["name"].py();
            app.ch["vehicle_designs"].lm().retain(|x| x["name"].py() != n);
            app.msg(&format!("Deleted design {n}"));
        }
        let can = named && !comp.is_empty() && problems.is_empty() && afford;
        let why = if !named { "Give the design a name" } else if comp.is_empty() { "Choose a vehicle or drone" }
                  else if !problems.is_empty() { "Fix the problems listed first" } else if !afford { "Not enough nuyen" } else { "Add the vehicle and its mods to your gear" };
        if ui.button_e(can, "Buy").tip(why).clicked() { buy(app, d, total, career); done = Done::Close; }
        if ui.button("Close").clicked() { done = Done::Close; }
    });
    done
}

pub fn save_pub(app: &mut App, d: &V) { save(app, d) }
fn save(app: &mut App, d: &V) {
    if !app.ch["vehicle_designs"].is_list() { app.ch.set("vehicle_designs", V::list()); }
    let n = d["name"].py();
    let list = app.ch["vehicle_designs"].lm();
    match list.iter().position(|y| y["name"].py() == n) { Some(i) => list[i] = d.clone(), None => list.push(d.clone()) }
    app.msg(&format!("Saved design {n}"));
}

fn buy(app: &mut App, d: &V, total: f64, career: bool) {
    let mut rs = rows(d, career);
    if career {          // the whole price on the vehicle row
        rs[0].set("paid", V::Int(total.round() as i64));
        for r in rs.iter_mut().skip(1) { r.set("paid", V::Int(0)); }
        app.preconfirmed = true;          // the dialog showed the price
    }
    let n = rs.len();
    for r in rs { app.ch["gear"].push(r); }
    app.msg(&format!("Bought {}: {} with {} modifications", d["name"].py(), d["base"].py(), n - 1));
}

pub fn open(app: &mut App) { app.dialogs.push(Dlg::Vehicle { d: blank() }); }
