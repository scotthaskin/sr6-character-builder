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

/// the device the persona runs on (Core p.174: its Matrix damage gives −1 per 3 full boxes on every test using it), among the devices
/// with a Matrix condition monitor (the ones the Condition page tracks): a cyberdeck (A/S or a custom deck's Core: a decker goes in with
/// it, our reading), else the one giving the best Data Processing / Firewall, else the highest Device Rating; none for a living persona
pub fn persona_device(ch: &V) -> Option<usize> {
    if ch["magic_type"].s() == "Technomancer" { return None; }
    let dt = rules::data();
    let df = |st: &str| -> i64 {
        let Some(i) = st.find("D/F ") else { return 0 };
        st[i + 4..].chars().take_while(|c| c.is_ascii_digit() || *c == '/').collect::<String>().split('/').filter_map(|x| x.parse::<i64>().ok()).sum()
    };
    let none = Default::default();
    (0..ch["gear"].len()).filter_map(|i| {
        let (kind, boxes, _) = rules::condition_monitor(ch, i, &none)?;
        if kind != "Matrix" { return None; }
        let it = &ch["gear"][i];
        let st = dt.gear[it["name"].s()]["stats"].s();
        let deck = it["name"].s() == "Core" || st.contains("A/S ");
        Some((i, (deck as i64, df(st), boxes)))
    }).max_by_key(|x| (x.1, std::cmp::Reverse(x.0))).map(|x| x.0)
}
/// the Matrix page's modifiers (user's request, Jan 2027): (wound modifier, device damage modifier, situational) as dice to add (wounds and
/// damage negative), with how each was worked out; each of the first two can be switched off on the page (ch["matrix"]: no_wounds,
/// no_device_damage; situational ± dice)
pub fn modifiers(ch: &V, r: &V) -> (i64, i64, i64, Vec<String>) {
    let mut how = vec![];
    let (pen, why) = super::condition::current_wounds(ch, r);
    let w = if ch["matrix"]["no_wounds"].truthy() { 0 } else { pen };
    if w > 0 { how.push(format!("−{w} wound modifier ({why}; Core p.38)")); }
    let mut dm = 0;
    if let Some(d) = persona_device(ch) {
        let dmg = n(&ch["gear"][d]["damage"]).int();
        if dmg >= 3 && !ch["matrix"]["no_device_damage"].truthy() { dm = dmg / 3; how.push(format!("−{dm} Matrix damage on {} ({dmg} boxes: −1 per 3, Core p.174)", ch["gear"][d]["name"].py())); }
    }
    let sit = n(&ch["matrix"]["situational"]).int();
    if sit != 0 { how.push(format!("{sit:+} situational")); }
    (-w, -dm, sit, how)
}

/// an agent's Matrix damage modifier: from the device it runs on (host row `h`), −1 per 3 full boxes (Core p.174); none while the page's
/// device damage box is off or the agent isn't running
pub fn agent_damage(ch: &V, h: Option<usize>) -> (i64, Vec<String>) {
    let Some(h) = h else { return (0, vec![]) };
    let dmg = n(&ch["gear"][h]["damage"]).int();
    if dmg < 3 || ch["matrix"]["no_device_damage"].truthy() { return (0, vec![]); }
    (-(dmg / 3), vec![format!("−{} Matrix damage on {} ({dmg} boxes: −1 per 3, Core p.174)", dmg / 3, ch["gear"][h]["name"].py())])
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
              Rating Data Processing + Firewall. Your wound modifier and the Matrix damage on your device (Condition page) are taken off, with a situational \
              modifier of your own (Modifiers, below the persona); hover a pool for how it was worked out.");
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
        // Reset clears the overrides only (the modifiers below are kept)
        if ["attack", "sleaze", "dp", "firewall"].iter().any(|k| !app.ch["matrix"][*k].blank()) && ui.button("Reset").clicked() {
            for k in ["attack", "sleaze", "dp", "firewall"] { app.ch["matrix"].remove_key(k); }
            if app.ch["matrix"].is_dict() && app.ch["matrix"].len() == 0 { app.ch.set("matrix", V::None); }
        }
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
    // ---- modifiers (user's request, Jan 2027): wounds, the device's Matrix damage, a situational modifier
    ui.group(|ui| {
        ui.strong("Modifiers");
        ui.grid(false, |ui| {
            let (pen, why) = super::condition::current_wounds(&ch, &r);
            let mut on = !ch["matrix"]["no_wounds"].truthy();
            ui.label("Wound modifier");
            if ui.checkbox(&mut on, &format!("Apply ({})", if pen > 0 { format!("−{pen}") } else { "none now".into() })) { set_m(&mut app.ch, "no_wounds", if on { V::None } else { V::Bool(true) }); }
            ui.tip_last(&format!("Damage on the Condition page: {why}. Not on damage resistance (Core p.38)."));
            ui.end_row();
            match persona_device(&ch) {
                Some(dv) => {
                    let g = &ch["gear"][dv];
                    let dmg = n(&g["damage"]).int();
                    let cm = rules::condition_monitor(&ch, dv, &Default::default()).map(|c| c.1).unwrap_or(0);
                    let mut on = !ch["matrix"]["no_device_damage"].truthy();
                    ui.label(format!("Matrix damage on {}", g["name"].py()));
                    if ui.checkbox(&mut on, &format!("Apply ({})", if dmg >= 3 { format!("−{}", dmg / 3) } else { "none now".into() })) { set_m(&mut app.ch, "no_device_damage", if on { V::None } else { V::Bool(true) }); }
                    ui.tip_last(&format!("{dmg} of {cm} boxes (Condition page): −1 per 3 full boxes on every test using the device, Core p.174"));
                    if cm > 0 && dmg >= cm { ui.colored("Bricked: it doesn't work until repaired (Core p.175)", BAD_FG, false); }
                    ui.end_row();
                }
                None => { ui.label("Matrix damage"); ui.muted(if ch["magic_type"].s() == "Technomancer" { "living persona: Matrix damage goes on your Stun or Physical monitor (Core p.174)" } else { "no device" }); ui.end_row(); }
            }
            ui.label("Situational modifier");
            let mut sv = V::Int(n(&ch["matrix"]["situational"]).int());
            if int(ui, &mut sv, -20, 20, false) { set_m(&mut app.ch, "situational", if sv.int() == 0 { V::None } else { sv }); }
            ui.tip_last("Dice added to (or taken from) every pool on this page, the agents' too: noise, the gamemaster's modifiers, …");
            ui.end_row();
        });
    });
    let (mw, md, msit, mhow) = modifiers(&app.ch, &r);
    // a pool with the modifiers: (shown, hover); `wounds` false for damage resistance and agents, `device` false for pools not using it
    let apply = |base: i64, how: &str, wounds: bool, device: bool| -> (i64, String) {
        let t = (base + if wounds { mw } else { 0 } + if device { md } else { 0 } + msit).max(0);
        let parts: Vec<&String> = mhow.iter().filter(|h| (wounds || !h.contains("wound")) && (device || !h.contains("Matrix damage"))).collect();
        (t, if parts.is_empty() { how.to_string() } else { format!("{how}\n{}\n= {t}", parts.iter().map(|x| x.as_str()).collect::<Vec<_>>().join("\n")) })
    };
    // ---- the character's actions
    let action_rows = |ui: &mut Ui, pools: &dyn Fn(&Action) -> Option<(i64, String)>, teamwork: bool| {
        ui.grid(true, |ui| {
            let mut hs = vec!["Action", "Test", "Pool", "Target rolls", "Legal", "Access", "Book"];
            if teamwork { hs.insert(3, "Teamwork hits"); }
            for h in hs { ui.strong(h); }
            ui.end_row();
            for x in ACTIONS.iter() {
                ui.strong(x.name);
                ui.label(format!("{} + {}", x.skill, x.attr));
                match pools(x) { Some((p, h)) => { ui.strong(p.to_string()).tip(&h); if teamwork { ui.label((p / 4).to_string()); } }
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
        action_rows(ui, &|x: &Action| pool(&ch, &r, x.skill, x.attr).map(|p| apply(p, &format!("{} + {} = {p}", x.skill, x.attr), true, true)), false);
    });
    // ---- defending and resisting
    let mval = |k: &str| match k { "Firewall" => fw, "Sleaze" => sl, "Data Processing" => dp, "Data Processing+Firewall" => dp + fw,
                                   "Data Processing+Device Rating" => dp + dr, _ => 0 };
    let defense_rows = |ui: &mut Ui, mental: &dyn Fn(&str) -> i64, person: bool| {
        ui.grid(true, |ui| {
            for h in ["Defense / resistance", "Pool", "Against"] { ui.strong(h); }
            ui.end_row();
            for (label, m, mx, vs) in DEFENSES {
                ui.strong(label);
                let base = if m.is_empty() { 0 } else { mental(m) } + mval(mx);
                // wound modifiers don't touch damage resistance (Core p.38); biofeedback is resisted without the device
                let resist = label.starts_with("Resist");
                let (t, h) = apply(base, &format!("{label} = {base}"), person && !resist, !mx.is_empty());
                ui.strong(t.to_string()).tip(&h);
                ui.label(vs);
                ui.end_row();
            }
        });
    };
    ui.group(|ui| {
        ui.strong("When targeted (defense and damage resistance)");
        defense_rows(ui, &|m: &str| attr(&ch, &r, m), true);
        ui.hint("Full Matrix Defense (Major, Core p.182) adds Firewall to every Matrix defense test until the end of the combat round.");
    });
    // ---- agents (Hack & Slash p.60): Charisma, Intuition, Logic, Willpower, Cracking and Electronics = its Rating; the
    // persona's Matrix attributes; initiative Rating x 2 + 2D6; helping its owner it buys 1 hit per 4 dice (teamwork)
    let agents: Vec<(usize, i64)> = ch["gear"].l().iter().enumerate().filter(|(_, g)| g["name"].s() == "Agent").map(|(i, g)| (i, n(&g["rating"]).int())).collect();
    let hosts = rules::mounted_on(&ch);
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
            // agents aren't hurt by your wounds; the Matrix damage of the device the agent runs on (its host row, Core p.174) and your
            // situational modifier count (our reading)
            let (ad, ahow) = agent_damage(&ch, hosts.get(&i).copied());
            let aplay = |base: i64, how: &str| -> (i64, String) {
                let t = (base + ad + msit).max(0);
                let mut parts: Vec<String> = ahow.iter().cloned().collect();
                if msit != 0 { parts.push(format!("{msit:+} situational")); }
                (t, if parts.is_empty() { how.to_string() } else { format!("{how}\n{}\n= {t}", parts.join("\n")) })
            };
            action_rows(ui, &|_: &Action| if rt > 0 { Some(aplay(rt * 2, &format!("Rating {rt} × 2 = {}", rt * 2))) } else { None }, true);
            ui.strong("When targeted (defense and damage resistance)");
            defense_rows(ui, &|_: &str| rt, false);
        });
    }
}
