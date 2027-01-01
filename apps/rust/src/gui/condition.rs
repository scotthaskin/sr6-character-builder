//! Condition page (user's request, Dec 2026): track damage in play on the character's Physical, Stun and Overflow
//! monitors (Core p.38, p.121), the Social monitor when its optional rule is on, and the monitors of the character's vehicles,
//! drones and Matrix devices (Core p.174, p.201; rules::condition_monitor). Damage is stored in the character:
//! ch["condition"] = {physical, stun, overflow, social, pain_editor} and a gear row's "damage".
use super::widgets::*;
use super::*;
use super::ui::*;
use crate::rules::n;

/// one track's boxes as text, rows of three: ■ damaged, □ free
pub fn boxes(dmg: i64, max: i64) -> String {
    (0..max.max(0)).map(|k| format!("{}{}", if k > 0 && k % 3 == 0 { " " } else { "" }, if k < dmg { "■" } else { "□" })).collect()
}

/// the wound modifier (Core p.38): -1 per full row of three boxes on the Physical and Stun monitors together; a damage
/// compensator ignores its Rating in boxes, spread to help most (Core p.293); High Pain Tolerance reduces it by 1 (Core p.72),
/// Low Pain Tolerance doubles it (Core p.78), an active pain editor ignores it (Core p.294). -> (penalty, how)
pub fn wound_modifier(ch: &V, phys: i64, stun: i64) -> (i64, String) {
    // Pain Resistance: the modifiers start one box later per level on each monitor (Core p.157)
    let pr = rules::power_level(ch, "Pain Resistance");
    let (phys, stun) = ((phys - pr).max(0), (stun - pr).max(0));
    let comp: i64 = ch["gear"].l().iter().filter(|g| g["name"].s() == "Damage compensator").map(|g| n(&g["rating"]).int()).max().unwrap_or(0);
    let rows = (0..=comp).map(|k| (phys - k).max(0) / 3 + (stun - (comp - k)).max(0) / 3).min().unwrap_or(0);
    let has_q = |q: &str| ch["positive"].l().iter().chain(ch["negative"].l()).any(|x| x["name"].s() == q);
    let mut how = vec![format!("{rows} full row{} of 3", if rows == 1 { "" } else { "s" })];
    if pr > 0 { how.push(format!("Pain Resistance {pr}: the first {pr} box{} of each monitor don't count", if pr == 1 { "" } else { "es" })); }
    if comp > 0 { how.push(format!("damage compensator ignores {comp} box{}", if comp == 1 { "" } else { "es" })); }
    let mut pen = rows;
    if has_q("High Pain Tolerance") && pen > 0 { pen -= 1; how.push("High Pain Tolerance -1".into()); }
    if has_q("Low Pain Tolerance") && pen > 0 { pen *= 2; how.push("Low Pain Tolerance doubles it".into()); }
    if ch["condition"]["pain_editor"].truthy() && pen > 0 { pen = 0; how.push("pain editor active: ignored".into()); }
    (pen, how.join("; "))
}

/// the character's wound modifier now (user's request, Jan 2027: applied to the side panel's and Matrix page's pools): the damage on
/// the Condition page, each track at most its boxes -> (penalty, how)
pub fn current_wounds(ch: &V, r: &V) -> (i64, String) {
    let d = &r["derived"];
    let (p, s) = (n(&ch["condition"]["physical"]).int(), n(&ch["condition"]["stun"]).int());
    wound_modifier(ch, p.min(d["Physical boxes"].int()).max(0), s.min(d["Stun boxes"].int()).max(0))
}
/// a shown pool with the wound modifier taken off each number ("11" -> "9", "8–12" -> "6–10"; at least 0); "+1"-style bonuses are left
pub fn minus_wounds(v: &str, pen: i64) -> String {
    if pen <= 0 || v.starts_with('+') { return v.to_string(); }
    regex::Regex::new(r"\d+").unwrap().replace_all(v, |c: &regex::Captures| (c[0].parse::<i64>().unwrap_or(0) - pen).max(0).to_string()).into_owned()
}
/// damage taken (Core p.38): Stun past a full Stun monitor becomes Physical, Physical past a full monitor becomes Overflow
pub fn take(ch: &mut V, r: &V, amount: i64, physical: bool) {
    let max = |k: &str| r["derived"][k].int();
    let get = |ch: &V, k: &str| n(&ch["condition"][k]).int();
    let mut left = amount;
    if !physical {
        let s = get(ch, "stun");
        let room = (max("Stun boxes") - s).max(0);
        let put = left.min(room);
        set_c(ch, "stun", s + put);
        left -= put;
    }
    let p = get(ch, "physical");
    let room = (max("Physical boxes") - p).max(0);
    let put = left.min(room);
    set_c(ch, "physical", p + put);
    left -= put;
    if left > 0 {
        let o = get(ch, "overflow");
        set_c(ch, "overflow", (o + left).min(max("Overflow boxes")));
    }
}

/// set one of the character's tracks (the "condition" entry is made on first use, so opening the page changes nothing)
pub(crate) fn set_c(ch: &mut V, k: &str, v: impl Into<V>) {
    if !ch["condition"].is_dict() { ch.set("condition", V::dict()); }
    ch["condition"].set(k, v);
}

pub fn page(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    ui.heading("Condition");
    ui.hint("Track damage in play. Rows of three boxes: each full row on the Physical and Stun monitors together is -1 die on every test except damage \
              resistance (Core p.38). A full monitor knocks the character out; Stun past a full monitor becomes Physical, and Physical past a full monitor \
              becomes Overflow (p.121). Overflow of Body × 2 boxes is death.");
    // ---- the character
    ui.group(|ui| {
        ui.strong(if app.ch["name"].truthy() { app.ch["name"].py() } else { "Character".into() });
        let mut tracks = vec![("Physical", "physical", "Physical boxes"), ("Stun", "stun", "Stun boxes"), ("Overflow", "overflow", "Overflow boxes")];
        if !r["social_boxes"].is_none() { tracks.push(("Social", "social", "")); }
        ui.grid(true, |ui| {
            for h in ["Monitor", "Boxes", "Damage", ""] { ui.strong(h); }
            ui.end_row();
            for (label, key, dkey) in tracks {
                let max = if dkey.is_empty() { r["social_boxes"].int() } else { r["derived"][dkey].int() };
                let d = n(&app.ch["condition"][key]).int().min(max);
                // hover: how the number of boxes was worked out, with the character's numbers (user's request, Dec 2026)
                let how = if dkey.is_empty() {
                    let w = &r["attrs"]["Willpower"]["augmented"];
                    format!("8 + Willpower ÷ 2, rounded up (optional rule: social condition monitor, Companion p.156)\n8 + {} (Willpower {} ÷ 2) = {max}",
                            (w.int() + 1) / 2, w.py())
                } else { r["derived_how"][dkey].py() };
                ui.strong(label).tip(&how);
                ui.colored(boxes(d, max), if d >= max && max > 0 { BAD_FG } else { FG }, false);
                ui.tip_last(&how);
                let mut v = V::Int(d);
                if int(ui, &mut v, 0, max, false) { set_c(&mut app.ch, key, v.int()); }
                if ui.button_e(d > 0, "Clear").clicked() { set_c(&mut app.ch, key, 0); }
                ui.end_row();
            }
        });
        // take damage: Stun overflows into Physical, Physical into Overflow
        ui.horizontal(|ui| {
            ui.label("Take damage:");
            if let Some(v) = ui.spin(app.st.c_amount, 0, 99) { app.st.c_amount = v; }
            let amt = app.st.c_amount;
            if ui.button_e(amt > 0, "Stun").tip("Adds to the Stun monitor; what doesn't fit goes to Physical, then Overflow").clicked() { take(&mut app.ch, &r, amt, false); }
            if ui.button_e(amt > 0, "Physical").tip("Adds to the Physical monitor; what doesn't fit goes to Overflow").clicked() { take(&mut app.ch, &r, amt, true); }
            if ui.button("Heal all").tip("Clears the Physical, Stun, Overflow and Social monitors").clicked() {
                for k in ["physical", "stun", "overflow", "social"] { set_c(&mut app.ch, k, 0); }
            }
        });
        if app.ch["gear"].l().iter().any(|g| g["name"].s() == "Pain editor") {
            let mut b = app.ch["condition"]["pain_editor"].truthy();
            if ui.checkbox(&mut b, "Pain editor active (no wound modifier; conscious with a full Stun monitor, Core p.294)") { set_c(&mut app.ch, "pain_editor", b); }
        }
        let (p, s, o) = (n(&app.ch["condition"]["physical"]).int(), n(&app.ch["condition"]["stun"]).int(), n(&app.ch["condition"]["overflow"]).int());
        let (pm, sm, om) = (r["derived"]["Physical boxes"].int(), r["derived"]["Stun boxes"].int(), r["derived"]["Overflow boxes"].int());
        let (pen, how) = wound_modifier(&app.ch, p.min(pm), s.min(sm));
        ui.horizontal(|ui| {
            ui.strong("Wound modifier:");
            ui.colored(if pen > 0 { format!("-{pen}") } else { "0".into() }, if pen > 0 { WARN_FG } else { OK_FG }, true);
            ui.hint(&how);
        });
        // the actions each combat round (Core p.40; user's request, Dec 2026); wounds don't change them
        let d = rules::init_dice(&r);
        ui.horizontal(|ui| {
            ui.strong("Actions per combat round:");
            ui.strong(rules::combat_actions_x(d, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch))).tip(&rules::combat_actions_how_x(d, "Initiative", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch)));
            ui.hint(&format!("({d}D6 Initiative; 4 Minor can be used as 1 Major)"));
        });
        let editor = app.ch["condition"]["pain_editor"].truthy();
        let state = if om > 0 && o >= om { Some("Dead (Overflow full)") }
                    else if o > 0 { Some("Dying: Overflow damage, unconscious until it's healed (p.121)") }
                    else if pm > 0 && p >= pm { Some("Unconscious (Physical monitor full); further damage is Overflow") }
                    else if sm > 0 && s >= sm && !editor { Some("Unconscious (Stun monitor full); further Stun damage is Physical") }
                    else { None };
        if let Some(t) = state { ui.colored(t, BAD_FG, true); }
    });
    // ---- vehicles, drones and Matrix devices
    let rows: Vec<usize> = (0..r["gear"].len()).filter(|&i| !r["gear"][i]["cm"].is_none()).collect();
    ui.group(|ui| {
        ui.strong("Vehicles, drones and devices");
        if rows.is_empty() { ui.muted("None: vehicles, drones, commlinks, cyberdecks and RCCs on the Gear page show up here."); return; }
        ui.grid(true, |ui| {
            for h in ["Item", "Monitor", "Boxes", "Damage", "", "Effect"] { ui.strong(h); }
            ui.end_row();
            for i in rows.iter().copied() {
                let g = &r["gear"][i];
                let max = g["cm"].int();
                let d = n(&app.ch["gear"][i]["damage"]).int().min(max);
                let label = app.ch["gear"][i]["label"].py().replace("None", "");
                ui.strong(if label.is_empty() { g["name"].py() } else { format!("{} ({label})", g["name"].py()) });
                let matrix = g["cm_kind"].s() == "Matrix";
                ui.label(if matrix { "Matrix" } else { "Damage" }).tip(&g["cm_how"].py());
                ui.colored(boxes(d, max), if d >= max { BAD_FG } else { FG }, false);
                let mut v = V::Int(d);
                if int(ui, &mut v, 0, max, false) { app.ch["gear"][i].set("damage", v.int()); }
                // repairing costs something in play (user's request, Dec 2026): asked, and the cost goes on the nuyen log; at creation
                // (no play yet) it's just cleared
                if ui.button_e(d > 0, "Repair").tip("Clear the damage (in play: asks what the repair cost)").clicked() {
                    if app.career() {
                        let nm = if label.is_empty() { g["name"].py() } else { format!("{} ({label})", g["name"].py()) };
                        app.dialogs.push(crate::gui::Dlg::Price { title: "Repair".into(),
                            text: format!("<p><b>{nm}</b></p><p>{d} boxes of {} damage. What did the repair cost?</p>", if matrix { "Matrix" } else { "physical" }),
                            label: "Cost:".into(), amount: 0, none: false, none_label: "No cost (repaired yourself / for free)".into(),
                            then: crate::gui::PriceThen::Repair { row: i, name: nm } });
                    } else { app.ch["gear"][i].set("damage", 0); }
                }
                let eff = if d >= max { if matrix { "Bricked (Core p.174)".to_string() } else { "Broken down (Core p.201)".to_string() } }
                          else if d / 3 == 0 { String::new() }
                          else if matrix { format!("-{} on tests using it", d / 3) } else { format!("Handling +{}", d / 3) };
                if d >= max { ui.colored(eff, BAD_FG, true); } else { ui.label(eff); }
                ui.end_row();
            }
        });
    });
}
