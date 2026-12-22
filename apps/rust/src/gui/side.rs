//! The right-hand panel in career mode (user's request, Dec 2026; like Chummer5a's side panel): always beside the page once
//! creation is finished, with what's needed at the table: Karma and nuyen, the damage tracks (editable), wound modifier,
//! Initiative and actions, Defense Rating and soak, the attributes as they are now, and the other derived stats.
use super::widgets::*;
use super::*;
use super::ui::*;
use crate::rules::n;

pub fn show(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let c = &r["career"];
    let d = &r["derived"];
    let how = |k: &str| r["derived_how"][k].py();
    // ---- Karma and nuyen
    ui.group(|ui| {
        ui.strong("In play");
        ui.grid(false, |ui| {
            ui.label("Karma available"); ui.strong(num(&c["karma"]["available"])); ui.end_row();
            ui.label("Total Karma earned"); ui.label(num(&c["karma"]["tke"])); ui.end_row();
            ui.label("Nuyen"); ui.strong(money(&c["nuyen"]["balance"])); ui.end_row();
            ui.label("Essence").tip(&super::pages::attr_tip("Essence")); ui.label(ess(&r["essence"])); ui.end_row();
        });
    });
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
    // ---- combat
    ui.group(|ui| {
        ui.strong("Combat");
        ui.grid(false, |ui| {
            let dice = rules::init_dice(&r);
            let act = rules::combat_actions_how(dice, "Initiative", rules::gm_on(&app.ch, "six_minor"));
            for (label, key) in [("Initiative", "Initiative"), ("Defense Rating", "Defense Rating (Body + armor)"), ("Soak vs Physical", "Damage Resistance vs Physical (soak)"),
                                 ("Soak vs Stun", "Damage Resistance vs Stun (soak)"), ("Unarmed Attack Rating", "Attack Rating, unarmed")] {
                ui.label(label).tip(&how(key)); ui.strong(num(&d[key])).tip(&how(key)); ui.end_row();
                if key == "Initiative" { ui.label("Actions").tip(&act); ui.strong(rules::combat_actions(dice, rules::gm_on(&app.ch, "six_minor"))).tip(&act); ui.end_row(); }
            }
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
    // ---- the other derived stats
    ui.group(|ui| {
        ui.strong("Other");
        ui.grid(false, |ui| {
            for (label, key) in [("Composure", "Composure (WIL+CHA)"), ("Judge Intentions", "Judge Intentions (WIL+INT)"), ("Memory", "Memory (LOG+INT)"),
                                 ("Lift / Carry", "Lift/Carry (BOD+WIL)")] {
                ui.label(label).tip(&how(key)); ui.label(num(&d[key])).tip(&how(key)); ui.end_row();
            }
        });
    });
}
