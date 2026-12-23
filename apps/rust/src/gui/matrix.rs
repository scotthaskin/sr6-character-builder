//! Matrix page (user's request, Dec 2026): the character's dice pools for every Matrix action (Core p.180-184), the
//! pools for defending and resisting damage, and the same for each agent the character owns (Hack & Slash p.60). The
//! persona's Matrix attributes come from the character's devices (Core p.174) or, for a technomancer, the living persona
//! (Core p.189); each can be overridden on the page (ch["matrix"]: attack, sleaze, dp, firewall, blank = worked out).
use super::widgets::*;
use super::*;
use super::ui::*;
use crate::rules::{self, n};

/// a Matrix action (Core p.180-184): name, legal, skill, attribute, what the target rolls, action, access, printed page
pub struct Action { pub name: &'static str, pub legal: bool, pub skill: &'static str, pub attr: &'static str, pub vs: &'static str,
                    pub kind: &'static str, pub access: &'static str, pub page: u32 }
const fn a(name: &'static str, legal: bool, skill: &'static str, attr: &'static str, vs: &'static str, kind: &'static str, access: &'static str, page: u32) -> Action {
    Action { name, legal, skill, attr, vs, kind, access, page }
}
/// the actions with a test (Change Icon, Enter/Exit Host, Reconfigure Matrix Attribute, Send Message and Switch Interface Mode
/// need none; Full Matrix Defense adds Firewall to defense tests; Hack is Brute Force or Probe)
pub const ACTIONS: [Action; 25] = [
    a("Backdoor Entry", false, "Cracking", "Logic", "Willpower + Firewall", "Major", "Outsider", 180),
    a("Brute Force", false, "Cracking", "Logic", "Willpower + Firewall", "Major", "Outsider / User / Admin", 180),
    a("Check OS", false, "Cracking", "Logic", "threshold 4", "Major", "Admin", 180),
    a("Control Device", true, "Electronics", "Logic", "Willpower + Firewall", "Major", "User / Admin", 180),
    a("Crack File", false, "Cracking", "Logic", "Encryption Rating x 2", "Major", "User / Admin", 180),
    a("Crash Program", false, "Cracking", "Logic", "Data Processing + Device Rating", "Major", "Admin", 181),
    a("Data Spike", false, "Cracking", "Logic", "Data Processing + Firewall", "Major", "Outsider / User / Admin", 181),
    a("Disarm Data Bomb", true, "Cracking", "Logic", "Data Bomb Rating x 2", "Major", "User / Admin", 181),
    a("Edit File", true, "Electronics", "Logic", "Intuition + Firewall or Firewall + Sleaze", "Major", "User / Admin", 181),
    a("Encrypt File", true, "Electronics", "Logic", "", "Major", "User / Admin", 181),
    a("Erase Matrix Signature", false, "Electronics", "Logic", "Willpower + Firewall or Firewall x 2", "Major", "User / Admin", 181),
    a("Format Device", true, "Electronics", "Logic", "Willpower + Firewall or Firewall x 2", "Major", "Admin", 181),
    a("Hash Check", false, "Electronics", "Logic", "", "Major", "User / Admin", 182),
    a("Hide", false, "Cracking", "Intuition", "Intuition + Data Processing or Data Processing + Sleaze", "Major", "Outsider / User / Admin", 182),
    a("Jack Out", true, "Electronics", "Willpower", "Charisma + Data Processing or Attack + Data Processing", "Major", "Outsider / User / Admin", 182),
    a("Jam Signals", false, "Cracking", "Logic", "", "Major", "Admin", 182),
    a("Jump into Rigged Device", true, "Electronics", "Logic", "Willpower + Firewall or Firewall x 2", "Major", "User / Admin", 182),
    a("Matrix Perception", true, "Electronics", "Intuition", "Willpower + Sleaze", "Major", "Outsider / User / Admin", 182),
    a("Matrix Search", true, "Electronics", "Intuition", "extended, 10 minutes", "Major", "Outsider / User / Admin", 183),
    a("Probe", false, "Cracking", "Logic", "Willpower + Firewall or Firewall x 2 (extended, 1 minute)", "Major", "Outsider / User / Admin", 183),
    a("Reboot Device", true, "Electronics", "Logic", "Willpower + Firewall or Firewall x 2", "Major", "Admin", 183),
    a("Set Data Bomb", false, "Electronics", "Logic", "Device Rating x 2", "Major", "Admin", 183),
    a("Snoop", false, "Cracking", "Logic", "Logic + Firewall or Data Processing + Firewall", "Major", "Admin", 184),
    a("Spoof Command", false, "Cracking", "Logic", "Data Processing or Pilot + Firewall", "Major", "Outsider / User / Admin", 184),
    a("Tarpit", false, "Cracking", "Logic", "Data Processing + Firewall", "Major", "Outsider / User / Admin", 184),
];
/// pools for being the target (the defense column of the actions above) and for resisting damage (Core p.179)
pub const DEFENSES: [(&str, &str, &str, &str); 9] = [
    ("Willpower + Firewall", "Willpower", "Firewall", "Brute Force, Backdoor Entry, Control Device, Format Device, Probe, Reboot Device, Jump into Rigged Device"),
    ("Intuition + Firewall", "Intuition", "Firewall", "Edit File"),
    ("Data Processing + Firewall", "", "Data Processing+Firewall", "Data Spike, Tarpit"),
    ("Intuition + Data Processing", "Intuition", "Data Processing", "Hide"),
    ("Willpower + Sleaze", "Willpower", "Sleaze", "Matrix Perception, Trace Icon"),
    ("Logic + Firewall", "Logic", "Firewall", "Snoop"),
    ("Data Processing + Device Rating", "", "Data Processing+Device Rating", "Crash Program"),
    ("Resist Matrix damage: Firewall", "", "Firewall", "Core p.179"),
    ("Resist biofeedback: Willpower", "Willpower", "", "Core p.179"),
];

/// the persona's Matrix attributes: (Attack, Sleaze, Data Processing, Firewall, Device Rating, where they come from)
pub fn persona(ch: &V, r: &V) -> (i64, i64, i64, i64, i64, String) {
    let dt = rules::data();
    let tm = ch["magic_type"].s() == "Technomancer";
    let (mut at, mut sl, mut dp, mut fw, mut dr, mut src) = (0, 0, 0, 0, 0, vec![]);
    if tm {          // the living persona (Core p.189): Charisma, Intuition, Logic, Willpower; Device Rating = Resonance; plus bonus points not counted here
        let av = |x: &str| attr(ch, r, x);
        (at, sl, dp, fw, dr) = (av("Charisma"), av("Intuition"), av("Logic"), av("Willpower"), r["magic_after_essence"].int());
        src.push("living persona (Core p.189; Resonance bonus points not added)".to_string());
    } else {
        let tok = |st: &str, key: &str| -> Option<(i64, i64)> {
            let i = st.find(key)? + key.len();
            let t: String = st[i..].chars().take_while(|c| c.is_ascii_digit() || *c == '/').collect();
            let mut p = t.split('/').map(|x| x.parse::<i64>().ok());
            Some((p.next()??, p.next()??))
        };
        for it in ch["gear"].l() {
            let nm = it["name"].s();
            let g = &dt.gear[nm];
            if !g.is_dict() { continue; }
            let st = g["stats"].s();
            if let Some((x, y)) = tok(st, "A/S ") { if x + y > at + sl { at = x; sl = y; src.push(format!("{nm}: A/S {x}/{y}")); } }
            if nm == "Attack Module" { at = at.max(n(&it["rating"]).int()); }
            if nm == "Sleaze Module" { sl = sl.max(n(&it["rating"]).int()); }
            if let Some((x, y)) = tok(st, "D/F ") { if x + y > dp + fw { dp = x; fw = y; src.push(format!("{nm}: D/F {x}/{y}")); } }
            let d = if nm == "Core" { n(&it["rating"]).int() } else { rules::comm_stats(g).0 };
            dr = dr.max(d);
        }
    }
    let ov = |k: &str, v: i64| if ch["matrix"][k].blank() { v } else { n(&ch["matrix"][k]).int() };
    (ov("attack", at), ov("sleaze", sl), ov("dp", dp), ov("firewall", fw), dr, src.join("; "))
}

/// a Mental attribute's current value (augmented; in play the career value)
pub fn attr(ch: &V, r: &V, a: &str) -> i64 {
    if ch["career"]["finished"].truthy() { r["career"]["attrs"][a]["augmented"].int() } else { r["attrs"][a]["augmented"].int() }
}
/// skill + attribute (Core p.92: untrained, the attribute - 1; Cracking can't be used untrained); None = can't
pub fn pool(ch: &V, r: &V, skill: &str, a: &str) -> Option<i64> {
    let fin = ch["career"]["finished"].truthy();
    let (cur, sr) = (r["career"]["skills"][skill]["current"].int(), &r["skills"][skill]);
    let rank = if fin { (cur + sr["recorder"].int() + rules::ia_boost(sr["ia"].int(), cur)).max(sr["eff_rank"].int()) } else { sr["eff_rank"].int() };
    let av = attr(ch, r, a);
    if rank > 0 { Some(rank + av) } else if rules::data().skill[skill]["untrained"].truthy() { Some((av - 1).max(0)) } else { None }
}

fn set_m(ch: &mut V, k: &str, v: V) {
    if !ch["matrix"].is_dict() { ch.set("matrix", V::dict()); }
    ch["matrix"].set(k, v);
}

/// the header bands of the Matrix entities: white on dark slate (the character), dark teal (agents)
const ENTITY_FG: u32 = 0xffffffff;
const ENTITY_BG: u32 = 0xff34495e;
const AGENT_BG: u32 = 0xff1d6b66;

pub fn page(app: &mut App, ui: &mut Ui) {
    let r = app.r.clone();
    let ch = app.ch.clone();
    ui.heading("Matrix");
    ui.hint("Dice pools for the Matrix actions (Core p.179-184): skill + attribute, against what the target rolls. Attack Rating is Attack + Sleaze, Defense \
              Rating Data Processing + Firewall. Wound modifiers and damage to the device (Condition page) and situational modifiers aren't included.");
    // ---- persona
    let (at, sl, dp, fw, dr, src) = persona(&ch, &r);
    // each Matrix entity (the character, each agent) starts with a coloured band (user's request, Dec 2026)
    let who = if ch["name"].truthy() { ch["name"].py() } else { "Character".into() };
    ui.banner(&format!("{who} · persona"), ENTITY_FG, ENTITY_BG, 16.0);
    ui.group(|ui| {
        ui.strong("Persona (Matrix attributes)");
        ui.grid(true, |ui| {
            for h in ["Attack", "Sleaze", "Data Processing", "Firewall", "Attack Rating", "Defense Rating"] { ui.strong(h); }
            ui.end_row();
            for (k, v) in [("attack", at), ("sleaze", sl), ("dp", dp), ("firewall", fw)] {
                let mut x = V::Int(v);
                if int(ui, &mut x, 0, 20, false) { set_m(&mut app.ch, k, x); }
            }
            ui.strong(format!("{}", at + sl)); ui.strong(format!("{}", dp + fw));
            ui.end_row();
        });
        ui.hint(&format!("From: {}. Change a box to override it; Reset to work them out again.", if src.is_empty() { "no device with Matrix attributes" } else { &src }));
        if app.ch["matrix"].is_dict() && ui.button("Reset").clicked() { app.ch.set("matrix", V::None); }
        // Matrix initiative (Core p.179): AR Reaction + Intuition + 1D6; VR Intuition + Data Processing + 2D6 cold / 3D6 hot; a
        // cyberjack's VR dice; a living persona Logic + Intuition (Core p.189); never more than 5D6
        let jack: i64 = ch["gear"].l().iter().filter_map(|g| rules::data().gear[g["name"].s()]["stats"].s().split("VR init dice +").nth(1)
            .and_then(|t| t.chars().next()).and_then(|c| c.to_digit(10))).map(|d| d as i64).max().unwrap_or(0);
        let tm = ch["magic_type"].s() == "Technomancer";
        let ar = attr(&ch, &r, "Reaction") + attr(&ch, &r, "Intuition");
        let vr = if tm { attr(&ch, &r, "Logic") } else { dp } + attr(&ch, &r, "Intuition");
        ui.label(format!("Matrix initiative: AR {ar} + 1D6 · VR cold sim {vr} + {}D6 · VR hot sim {vr} + {}D6{}", (2 + jack).min(5), (3 + jack).min(5),
                         if jack > 0 { format!(" (cyberjack +{jack}D6 in VR)") } else { String::new() }));
        // the actions each Initiative mode gives (Core p.40: 1 Major + 1 Minor, plus 1 Minor per die; user's request, Dec 2026)
        let (cold, hot) = ((2 + jack).min(5), (3 + jack).min(5));
        ui.label(format!("Actions per combat round: AR {} · VR cold sim {} · VR hot sim {}", rules::combat_actions_x(1, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch)), rules::combat_actions_x(cold, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch)), rules::combat_actions_x(hot, rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch))))
            .tip(&format!("{}\n{}\n{}", rules::combat_actions_how_x(1, "AR", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch)), rules::combat_actions_how_x(cold, "VR cold sim", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch)), rules::combat_actions_how_x(hot, "VR hot sim", rules::gm_on(&app.ch, "six_minor"), rules::extra_minor(&app.ch))));
        if dr > 0 { ui.label(format!("Device Rating {dr}")); }
    });
    // ---- the character's actions
    let action_rows = |ui: &mut Ui, pools: &dyn Fn(&Action) -> Option<i64>, teamwork: bool| {
        ui.grid(true, |ui| {
            let mut hs = vec!["Action", "Test", "Pool", "Target rolls", "Legal", "Access", "Book"];
            if teamwork { hs.insert(3, "Teamwork hits"); }
            for h in hs { ui.strong(h); }
            ui.end_row();
            for x in ACTIONS.iter() {
                ui.strong(x.name);
                ui.label(format!("{} + {}", x.skill, x.attr));
                match pools(x) { Some(p) => { ui.strong(p.to_string()); if teamwork { ui.label((p / 4).to_string()); } }
                                 None => { ui.muted("can't (untrained)"); if teamwork { ui.label(""); } } }
                ui.label(if x.vs.is_empty() { "—" } else { x.vs });
                ui.label(if x.legal { "Legal" } else { "Illegal" });
                ui.label(x.access);
                ui.label(format!("Core p.{}", x.page));
                ui.end_row();
            }
        });
    };
    ui.group(|ui| {
        ui.strong("Matrix actions");
        for s in ["Cracking", "Electronics"] {
            let sp = if ch["career"]["finished"].truthy() { r["career"]["skills"][s]["spec"].py() } else { r["skills"][s]["spec"].py() };
            if !sp.is_empty() && sp != "None" { ui.hint(&format!("{s} specialization: {sp} (+2 dice when it applies)")); }
        }
        action_rows(ui, &|x: &Action| pool(&ch, &r, x.skill, x.attr), false);
    });
    // ---- defending and resisting
    let mval = |k: &str| match k { "Firewall" => fw, "Sleaze" => sl, "Data Processing" => dp, "Data Processing+Firewall" => dp + fw,
                                   "Data Processing+Device Rating" => dp + dr, _ => 0 };
    let defense_rows = |ui: &mut Ui, mental: &dyn Fn(&str) -> i64| {
        ui.grid(true, |ui| {
            for h in ["Defense / resistance", "Pool", "Against"] { ui.strong(h); }
            ui.end_row();
            for (label, m, mx, vs) in DEFENSES {
                ui.strong(label);
                ui.strong((if m.is_empty() { 0 } else { mental(m) } + mval(mx)).to_string());
                ui.label(vs);
                ui.end_row();
            }
        });
    };
    ui.group(|ui| {
        ui.strong("When targeted (defense and damage resistance)");
        defense_rows(ui, &|m: &str| attr(&ch, &r, m));
        ui.hint("Full Matrix Defense (Major, Core p.182) adds Firewall to every Matrix defense test until the end of the combat round.");
    });
    // ---- agents (Hack & Slash p.60): Charisma, Intuition, Logic, Willpower, Cracking and Electronics = its Rating; the
    // persona's Matrix attributes; initiative Rating x 2 + 2D6; helping its owner it buys 1 hit per 4 dice (teamwork)
    let agents: Vec<(usize, i64)> = ch["gear"].l().iter().enumerate().filter(|(_, g)| g["name"].s() == "Agent").map(|(i, g)| (i, n(&g["rating"]).int())).collect();
    for (i, rt) in agents {
        let it = &ch["gear"][i];
        let label = it["label"].py().replace("None", "");
        let on = it["contents"].py().replace("None", "");
        ui.space(0.0);          // more room before each agent
        ui.banner(&format!("Agent{} (Rating {rt}){}", if label.is_empty() { String::new() } else { format!(" \"{label}\"") },
                           if on.is_empty() { " · not running".to_string() } else { format!(" · on {on}") }), ENTITY_FG, AGENT_BG, 16.0);
        ui.group(|ui| {
            ui.hint(&format!("Hack & Slash p.60: Charisma, Intuition, Logic, Willpower, Cracking and Electronics {rt}; the persona's Matrix attributes; \
                              initiative {} + 2D6 ({}). Helping you (teamwork) it buys 1 hit per 4 dice instead of rolling.", rt * 2, rules::combat_actions(2, rules::gm_on(&app.ch, "six_minor"))));
            ui.strong("Matrix actions");
            action_rows(ui, &|_: &Action| if rt > 0 { Some(rt * 2) } else { None }, true);
            ui.strong("When targeted (defense and damage resistance)");
            defense_rows(ui, &|_: &str| rt);
        });
    }
}
