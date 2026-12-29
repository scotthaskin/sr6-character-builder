//! Spirits and sprites in play (user's request, Dec 2026; app only): the spirits a magician has summoned or bound (Core p.146-148,
//! binding Street Wyrd p.62) and the sprites a technomancer has compiled or registered (Core p.191-194), with their stats worked out
//! from Force / Level, the services / tasks owed and the limits (active spirits' Force at most Magic x 3, Core p.147; one unregistered
//! sprite plus registered sprites up to Resonance, Core p.192). Stored in ch["magic"]["spirits"] / ["sprites"].
use super::{App, ui::Ui, widgets::*};
use crate::rules::n;
use crate::d;

/// spirit types (Core p.147-148): name, then Body, Agility, Reaction, Strength, Logic, Intuition modifiers to Force (Willpower,
/// Charisma, Magic and Essence = Force), and the extra Move sprint bonus
pub const SPIRITS: [(&str, [i64; 6], i64); 6] = [
    ("Air", [-2, 3, 4, -3, 0, 0], 5),
    ("Beasts", [2, 1, 0, 2, 0, 0], 3),
    ("Earth", [4, -2, -1, 4, -1, 0], 1),
    ("Fire", [1, 2, 3, -2, 0, 1], 5),
    ("Kin", [1, 0, 2, -2, 0, 1], 1),
    ("Water", [0, 1, 2, 0, 0, 0], 2),
];
/// sprite types (Core p.193-194): name, Attack / Sleaze / Data Processing / Firewall modifiers to Level, Initiative modifier,
/// skills, powers
pub const SPRITES: [(&str, [i64; 4], i64, &str, &str); 5] = [
    ("Courier", [0, 3, 1, 2], 1, "Electronics, Cracking", "Cookie, Hash"),
    ("Crack", [0, 3, 2, 1], 2, "Electronics, Cracking", "Phantom, Suppression"),
    ("Data", [-1, 0, 4, 1], 4, "Electronics, Cracking", "Camouflage, Watermark"),
    ("Fault", [3, 0, 1, 2], 1, "Electronics, Cracking", "Electron Storm, Trap"),
    ("Machine", [1, 0, 3, 2], 3, "Electronics, Engineering", "Diagnostics, Override, Stability"),
];

/// a spirit's stat line from its type and Force
pub fn spirit_stats(t: &str, f: i64) -> String {
    let Some(s) = SPIRITS.iter().find(|s| s.0 == t) else { return String::new() };
    let a: Vec<i64> = s.1.iter().map(|m| (f + m).max(1)).collect();
    format!("B {} A {} R {} S {} W {f} L {} I {} C {f} M {f} Ess {f} · Init {}+2D6, astral {}+3D6 · Defense Rating {} · Condition {} boxes · Move 5/10/+{}",
        a[0], a[1], a[2], a[3], a[4], a[5], a[2] + a[5], f * 2, a[0], (f + 1) / 2 + 8, s.2)
}
/// a sprite's stat line from its type and Level
pub fn sprite_stats(t: &str, l: i64) -> String {
    let Some(s) = SPRITES.iter().find(|s| s.0 == t) else { return String::new() };
    let m: Vec<i64> = s.1.iter().map(|x| (l + x).max(0)).collect();
    format!("A {} S {} D {} F {} · Init {}+4D6 · Defense Rating {l}, Resonance {l} · Matrix condition {} boxes · Skills {} {l} · Powers {}",
        m[0], m[1], m[2], m[3], l * 2 + s.2, (l + 1) / 2 + 8, s.3, s.4)
}

/// the Magic page's section, in play (or while something is listed)
pub fn section(app: &mut App, ui: &mut Ui) {
    let mt = app.ch["magic_type"].py();
    let career = app.career();
    let summoner = ["Full Magician", "Aspected Magician", "Mystic Adept"].contains(&mt.as_str());
    let tm = mt == "Technomancer";
    let magic = n(&app.r["magic_now"]).int();
    let has_sp = !app.ch["magic"]["spirits"].l().is_empty();
    if (summoner && career) || has_sp {
        ui.strong("Spirits summoned or bound");
        if !summoner { ui.colored("Only magicians summon spirits: remove them.", BAD_FG, false); }
        let mut del = None;
        let rows = app.ch["magic"]["spirits"].l().to_vec();
        let total: i64 = rows.iter().map(|s| n(&s["force"]).int()).sum();
        if !rows.is_empty() {
            ui.grid(true, |ui| {
                for h in ["Type", "Force", "Services owed", "Bound", "Stats", "Notes", ""] { ui.strong(h); }
                ui.end_row();
                for i in 0..rows.len() {
                    combo(ui, &format!("spt{i}"), &mut app.ch["magic"]["spirits"][i]["type"], &SPIRITS.iter().map(|s| s.0.to_string()).collect::<Vec<_>>(), 100.0);
                    int(ui, &mut app.ch["magic"]["spirits"][i]["force"], 1, 20, false);
                    int(ui, &mut app.ch["magic"]["spirits"][i]["services"], 0, 99, false);
                    ui.tip_last("Services: the net hits of the Summoning test; each use takes one (Core p.147).");
                    check(ui, &mut app.ch["magic"]["spirits"][i]["bound"], "");
                    ui.tip_last("Bound with the binding ritual (Street Wyrd p.62): it stays until its services are used up instead of leaving at the next sunrise or sunset.");
                    let (t, f) = (app.ch["magic"]["spirits"][i]["type"].py(), n(&app.ch["magic"]["spirits"][i]["force"]).int());
                    ui.label(spirit_stats(&t, f));
                    text(ui, &mut app.ch["magic"]["spirits"][i]["notes"], "", 160.0);
                    if ui.button(X).tip("Gone (services used, sunrise / sunset, dismissed): remove").clicked() { del = Some(i); }
                    ui.end_row();
                }
            });
        }
        if let Some(i) = del { app.ch["magic"]["spirits"].lm().remove(i); }
        ui.horizontal(|ui| {
            if summoner && ui.button("Add spirit").clicked() { app.ch["magic"]["spirits"].push(d! {"type" => "Air", "force" => magic.max(1), "services" => 1, "bound" => false, "notes" => ""}); }
            ui.label(format!("Force in all {total} of {} (Magic × 3)", magic * 3));
        });
        if total > magic * 3 { ui.status(&format!("Active spirits' Force above Magic × 3 ({}; Core p.147)", magic * 3)); }
        ui.hint("A summoned spirit leaves at the next sunrise or sunset unless bound; the combined Force of your active spirits can't pass Magic × 3 (Core p.147). Skills, powers and weaknesses: Core p.147-148.");
    }
    let has_sr = !app.ch["magic"]["sprites"].l().is_empty();
    if (tm && career) || has_sr {
        ui.strong("Sprites compiled or registered");
        if !tm { ui.colored("Only technomancers compile sprites: remove them.", BAD_FG, false); }
        let mut del = None;
        let rows = app.ch["magic"]["sprites"].l().to_vec();
        let reg = rows.iter().filter(|s| s["registered"].truthy()).count() as i64;
        let unreg = rows.len() as i64 - reg;
        if !rows.is_empty() {
            ui.grid(true, |ui| {
                for h in ["Type", "Level", "Tasks owed", "Registered", "Stats", "Notes", ""] { ui.strong(h); }
                ui.end_row();
                for i in 0..rows.len() {
                    combo(ui, &format!("srt{i}"), &mut app.ch["magic"]["sprites"][i]["type"], &SPRITES.iter().map(|s| s.0.to_string()).collect::<Vec<_>>(), 100.0);
                    int(ui, &mut app.ch["magic"]["sprites"][i]["level"], 1, 20, false);
                    int(ui, &mut app.ch["magic"]["sprites"][i]["tasks"], 0, 99, false);
                    ui.tip_last("Tasks: the net hits of the Compiling test; registering adds more (Core p.192).");
                    check(ui, &mut app.ch["magic"]["sprites"][i]["registered"], "");
                    ui.tip_last("Registered (Core p.192): it stays and can do the registered sprite tasks; you may have as many as your Resonance, plus one unregistered sprite.");
                    let (t, l) = (app.ch["magic"]["sprites"][i]["type"].py(), n(&app.ch["magic"]["sprites"][i]["level"]).int());
                    ui.label(sprite_stats(&t, l));
                    text(ui, &mut app.ch["magic"]["sprites"][i]["notes"], "", 160.0);
                    if ui.button(X).tip("Gone (tasks used, decompiled): remove").clicked() { del = Some(i); }
                    ui.end_row();
                }
            });
        }
        if let Some(i) = del { app.ch["magic"]["sprites"].lm().remove(i); }
        ui.horizontal(|ui| {
            if tm && ui.button("Add sprite").clicked() { app.ch["magic"]["sprites"].push(d! {"type" => "Courier", "level" => magic.max(1), "tasks" => 1, "registered" => false, "notes" => ""}); }
            ui.label(format!("Registered {reg} of {magic} (Resonance) · unregistered {unreg} of 1"));
        });
        if reg > magic { ui.status(&format!("More registered sprites than your Resonance ({magic}; Core p.192)")); }
        if unreg > 1 { ui.status("Only one unregistered sprite at a time (Core p.192)"); }
        ui.hint("An unregistered sprite lasts Level × 2 hours (Core p.191) or until its tasks are used; registering takes Level hours (Core p.192).");
    }
}
