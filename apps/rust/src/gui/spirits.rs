//! Spirits and sprites in play (user's request, Dec 2026; app only): the spirits a magician has summoned or bound (Core p.146-148,
//! binding Street Wyrd p.62) and the sprites a technomancer has compiled or registered (Core p.191-194), with their stats worked out
//! from Force / Level, the services / tasks owed and the limits (active spirits' Force at most Magic x 3, Core p.147; one unregistered
//! sprite plus registered sprites up to Resonance, Core p.192). Stored in ch["magic"]["spirits"] / ["sprites"].
use super::{App, ui::Ui, widgets::*};
use crate::rules::{self, n};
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


/// each spirit type's skills, powers, weaknesses, optional powers (one per 3 full points of Force, chosen at summoning) and attacks
/// (Core p.147-148): attacks as (name, kind, the optional power it needs or "") where kind is "elemental:<element>" (DV F P,
/// AR 2F / 2F-2 / 2F-8 / 2F-10), "engulf" (DV F+2 S plus Fatigued I, AR 2F+1, as the stat blocks print it) or "half:<P|S>" (DV F/2,
/// AR 2F; claws and bite, fists)
pub struct SpiritInfo { pub skills: &'static [&'static str], pub powers: &'static [&'static str], pub weak: &'static [&'static str],
                        pub optional: &'static [&'static str], pub attacks: &'static [(&'static str, &'static str, &'static str)] }
pub fn spirit_info(t: &str) -> Option<SpiritInfo> {
    Some(match t {
        "Air" => SpiritInfo { skills: &["Astral", "Athletics", "Close Combat", "Exotic Ranged Weapon", "Perception"],
            powers: &["Accident", "Astral Form", "Concealment", "Confusion", "Engulf (Air)", "Materialization", "Movement", "Sapience", "Search"],
            weak: &["Allergy (inhalation-vector toxins, severe)"],
            optional: &["Elemental Attack (Cold)", "Elemental Attack (Electricity)", "Energy Aura (Cold)", "Energy Aura (Electricity)", "Fear", "Guard", "Noxious Breath", "Psychokinesis"],
            attacks: &[("Elemental Attack (Cold)", "elemental:Cold", "Elemental Attack (Cold)"), ("Elemental Attack (Electricity)", "elemental:Electricity", "Elemental Attack (Electricity)"), ("Engulf (Air)", "engulf", "")] },
        "Beasts" => SpiritInfo { skills: &["Astral", "Close Combat", "Perception"],
            powers: &["Animal Control", "Astral Form", "Fear", "Materialization", "Movement", "Sapience", "Enhanced Senses (hearing, low-light vision, smell)"],
            weak: &["Allergy (silver, severe)"],
            optional: &["Concealment", "Confusion", "Guard", "Natural Weapon (claws / bite)", "Noxious Breath", "Search", "Venom"],
            attacks: &[("Claws / bite", "half:P", "Natural Weapon (claws / bite)")] },
        "Earth" => SpiritInfo { skills: &["Astral", "Close Combat", "Exotic Ranged Weapon", "Perception"],
            powers: &["Astral Form", "Binding", "Guard", "Materialization", "Movement", "Sapience", "Search"],
            weak: &["Allergy (electricity, severe)"],
            optional: &["Concealment", "Confusion", "Elemental Attack (Chemical)", "Engulf (Earth)", "Fear"],
            attacks: &[("Elemental Attack (Chemical)", "elemental:Chemical", "Elemental Attack (Chemical)"), ("Engulf (Earth)", "engulf", "Engulf (Earth)")] },
        "Fire" => SpiritInfo { skills: &["Astral", "Athletics", "Close Combat", "Exotic Ranged Weapon", "Perception"],
            powers: &["Elemental Attack (Fire)", "Energy Aura (Fire)", "Engulf (Fire)", "Accident", "Astral Form", "Confusion", "Materialization", "Sapience"],
            weak: &["Allergy (cold, severe)", "Vulnerability (fire extinguishers)"],
            optional: &["Fear", "Guard", "Noxious Breath", "Search"],
            attacks: &[("Elemental Attack (Fire)", "elemental:Fire", ""), ("Engulf (Fire)", "engulf", "")] },
        "Kin" => SpiritInfo { skills: &["Astral", "Close Combat", "Perception", "Sorcery"],
            powers: &["Accident", "Astral Form", "Concealment", "Confusion", "Enhanced Senses (low-light, thermographic vision)", "Guard", "Influence", "Materialization", "Sapience", "Search"],
            weak: &["Allergy (ferrous metal, severe)"],
            optional: &["Fear", "Innate Spell", "Movement", "Psychokinesis"],
            attacks: &[("Fists", "half:S", "")] },
        "Water" => SpiritInfo { skills: &["Astral", "Athletics (swimming)", "Close Combat", "Exotic Ranged Weapon", "Perception"],
            powers: &["Astral Form", "Concealment", "Confusion", "Engulf (Water)", "Materialization", "Movement", "Sapience", "Search"],
            weak: &["Allergy (fire, severe)"],
            optional: &["Accident", "Binding", "Elemental Attack (Cold)", "Energy Aura (Cold)", "Guard", "Weather Control"],
            attacks: &[("Elemental Attack (Cold)", "elemental:Cold", "Elemental Attack (Cold)"), ("Engulf (Water)", "engulf", "")] },
        _ => return None,
    })
}
/// how many optional powers a spirit of Force F has (one per 3 full points, Core p.147)
pub fn optional_count(f: i64) -> usize { (f.max(0) / 3) as usize }

/// a spirit's attributes from its type and Force: B, A, R, S, W, L, I, C, M (at least 1, Core p.147)
fn spirit_attrs(t: &str, f: i64) -> Option<[i64; 9]> {
    let s = SPIRITS.iter().find(|s| s.0 == t)?;
    let a: Vec<i64> = s.1.iter().map(|m| (f + m).max(1)).collect();
    Some([a[0], a[1], a[2], a[3], f.max(1), a[4], a[5], f.max(1), f.max(1)])
}
/// one attack worked out for Force F ("DV 4P (Cold), AR 8/6/0/—/—: Magic + Agility 11 dice")
pub fn attack_line(t: &str, f: i64, name: &str, kind: &str) -> String {
    let Some(a) = spirit_attrs(t, f) else { return String::new() };
    let (agi, mag) = (a[1], a[8]);
    let ar = |x: i64| if x > 0 { x.to_string() } else { "—".to_string() };
    if let Some(el) = kind.strip_prefix("elemental:") {
        format!("{name}: DV {f}P ({el}), AR {}/{}/{}/{}/—, Magic + Agility {} dice, plus the element's status", ar(f * 2), ar(f * 2 - 2), ar(f * 2 - 8), ar(f * 2 - 10), mag + agi)
    } else if kind == "engulf" {
        format!("{name}: DV {}S plus Fatigued I, AR {}/—/—/—/—, Close Combat {f} + Agility {agi} = {} dice; the target escapes with Strength + Athletics vs Magic + Body ({} dice)", f + 2, f * 2 + 1, f + agi, mag + a[0])
    } else if let Some(d) = kind.strip_prefix("half:") {
        format!("{name}: DV {}{d}, AR {}/—/—/—/—, Close Combat {f} + Agility {agi} = {} dice", (f + 1) / 2, f * 2, f + agi)
    } else { String::new() }
}
/// what a spirit power does, in our words, with the spirit's numbers (Core p.221-228)
pub fn power_tip(t: &str, f: i64, power: &str) -> String {
    let Some(a) = spirit_attrs(t, f) else { return String::new() };
    let (bod, agi, wil, int_, cha, mag) = (a[0], a[1], a[4], a[6], a[7], a[8]);
    let base = power.split(" (").next().unwrap_or(power);
    let what = power.split(" (").nth(1).map(|x| x.trim_end_matches(')')).unwrap_or("");
    match base {
        "Accident" => format!("Makes an everyday mishap happen to someone: Magic + Willpower ({} dice) against their Reaction + Charisma. A win counts as a glitch on what they're doing, 4 or more net hits as a critical glitch.", mag + wil),
        "Animal Control" => format!("Directs ordinary animals in ways natural to them: up to {} small ones (Charisma × 5), {cha} larger ones, or a single paranormal critter; never a sapient one.", cha * 5),
        "Astral Form" => "Exists on the astral plane: only astral attacks, mana spells and mana powers reach it until it materializes.".into(),
        "Binding" => format!("Sticks a target fast: at range Magic + Agility ({} dice) against Athletics + Reaction, Immobilized on a hit. Breaking free takes a Major Action, Strength + Body against its Magic + Willpower ({} dice).", mag + agi, mag + wil),
        "Concealment" => format!("Hides itself, others or a thing being looked for: Invisible (Improved) at {mag}, for up to {mag} people of normal size or {} small ones, while it keeps it up. Spotting them in combat needs Observe in Detail.", mag * 5),
        "Confusion" => format!("Clouds a mind: Magic + Willpower ({} dice) against Willpower + Logic; with net hits the target is Dazed and Confused at the net hits.", mag + wil),
        "Elemental Attack" => format!("A ranged bolt of {}: see the attack line. The target also takes the element's status (Zapped, Burning, Corroded or Chilled).", if what.is_empty() { "an element".to_string() } else { what.to_lowercase() }),
        "Energy Aura" => format!("A field of {} around it: its close combat attacks add {} to DV and {mag} to the Attack Rating, with the element's status; anyone who hits it unarmed resists {mag}P.", if what.is_empty() { "energy".to_string() } else { what.to_lowercase() }, (mag + 1) / 2),
        "Engulf" => format!("Wraps a target up in itself ({}): Immobilized, damaged again each of its turns (see the attack line). Escaping takes a Major Action, Strength + Athletics against its Magic + Body ({} dice).", what.to_lowercase(), mag + bod),
        "Enhanced Senses" => format!("Senses beyond the normal ({what}), working like the gear of the same name (Core p.275)."),
        "Fear" => format!("Terror: Willpower + Magic ({} dice) against Willpower + Logic. The target flees for a round per net hit and stays Panicked and Frightened for twice that; facing it again takes a Willpower + Logic ({}) test.", wil + mag, (mag + 1) / 2),
        "Guard" => format!("Shields up to {mag} people from bad luck: glitches become plain failures, critical glitches become glitches, and the Accident power does nothing."),
        "Influence" => format!("Plants a suggestion the target thinks is their own idea: Magic + Charisma ({} dice) against Willpower + Logic.", mag + cha),
        "Innate Spell" => format!("Casts one spell its summoner knows, with Sorcery + Magic ({} dice), drain as usual; note which in Notes.", f + mag),
        "Materialization" => "Takes on a physical body (Major Action; going back to astral is a Minor Action); while materialized, normal weapons can't hurt it.".into(),
        "Movement" => format!("Speeds up or slows down a person, critter or vehicle, up to ×{mag}. An unwilling target: Magic + Willpower ({} dice) against Logic + Willpower, Hobbled for the net hits in rounds.", mag + wil),
        "Natural Weapon" => "Claws and bite: see the attack line.".into(),
        "Noxious Breath" => format!("A sickening spray: Agility + Magic ({} dice), Attack Rating {}/{}/—/—/—; an inhaled toxin of Power {mag}: Stun damage, Dazed and Nauseated. Armor doesn't help, a chemical seal does.", agi + mag, mag * 2, mag),
        "Psychokinesis" => format!("Moves things by will: Magic + Willpower ({} dice); the hits are the unseen hand's Strength and Agility, 10 m a round.", mag + wil),
        "Sapience" => "Self-aware: it can try skills it doesn't have (untrained) and learn new ones.".into(),
        "Search" => format!("Finds a person or thing its summoner can picture: Magic + Intuition ({} dice), extended test (5, 10 minutes); distance, wards and concealment make it harder.", mag + int_),
        "Venom" => format!("Its bite poisons: a toxin of Power {mag}, Dazed and Poisoned ({mag}P)."),
        "Weather Control" => format!("Brings on weather that could happen there: Magic + Willpower ({} dice), extended test (10, 30 minutes); it calls up the weather but can't aim it.", mag + wil),
        _ => String::new(),
    }
}
/// what a weakness means (Core p.74, p.228-229)
pub fn weakness_tip(t: &str, f: i64, w: &str) -> String {
    let mag = spirit_attrs(t, f).map(|a| a[8]).unwrap_or(f);
    if w.starts_with("Allergy") { "Works like the Allergy quality (Core p.74) at the severity named.".into() }
    else if w.starts_with("Vulnerability") { format!("Attacks with it add {} to DV (its Magic or 3, whichever is higher) and get past its immunities.", mag.max(3)) }
    else { String::new() }
}
/// what a sprite power does, in our words, with the sprite's numbers (Core p.194-195)
pub fn sprite_power_tip(power: &str, l: i64) -> String {
    match power {
        "Camouflage" => "Hides a file inside another file: only a Matrix Perception test looking for it finds it, even for the sprite.".into(),
        "Cookie" => format!("Tags a persona with a hidden tracking file: Cracking + Resonance ({} dice) against Intuition + Firewall. The file (protection {l}) records where the icon goes and what it does, then comes back to the sprite.", l * 2),
        "Diagnostics" => format!("Checks a device inside out: Electronics + Level ({} dice); each hit gives +1 die to someone using or repairing it (Electronics, Engineering, Piloting), while the sprite keeps at it.", l * 2),
        "Electron Storm" => format!("Swamps a persona in corrupt data: Cracking + Resonance ({} dice) against Intuition + Firewall; then {l} Matrix damage each action it keeps it up, and 2 levels of noise for the target.", l * 2),
        "Hash" => format!("Locks a file so only the sprite can open it, for up to {} combat rounds; lost if the sprite is destroyed.", l * 10),
        "Override" => format!("Takes over a device on autopilot: Electronics + Level ({} dice) against Device Rating + Firewall; it then flies it with Pilot {l}.", l * 2),
        "Phantom" => format!("Hides a persona or device from Matrix searches; its Electronics + Resonance ({} dice) hits set the threshold to find it.", l * 2),
        "Stability" => "Keeps a persona or device it has access to from glitching: plain glitches are ignored, critical glitches become glitches.".into(),
        "Suppression" => format!("In a host, IC launched there starts {} combat rounds late and can't act or be targeted meanwhile.", l / 2),
        "Trap" => format!("Holds a target still: Cracking + Level ({} dice) against Willpower + Firewall; the target can't act while the sprite does nothing else.", l * 2),
        "Watermark" => "Leaves a mark on an icon only Resonance beings see: a hidden message that lasts as long as the icon.".into(),
        _ => String::new(),
    }
}
/// the full description of a spirit for the printed sheet and the Magic page: skills, powers (and optional ones chosen), weaknesses, attacks
pub fn spirit_lines(t: &str, f: i64, chosen: &[String]) -> Vec<String> {
    let Some(info) = spirit_info(t) else { return vec![] };
    let mut out = vec![format!("Skills (rank {f}): {}", info.skills.join(", "))];
    let mut pw: Vec<String> = info.powers.iter().map(|x| x.to_string()).collect();
    pw.extend(chosen.iter().filter(|x| !x.is_empty()).cloned());
    out.push(format!("Powers: {}", pw.join(", ")));
    out.push(format!("Weaknesses: {}", info.weak.join(", ")));
    for (nm, kind, need) in info.attacks {
        if need.is_empty() || chosen.iter().any(|c| c == need) { out.push(attack_line(t, f, nm, kind)); }
    }
    out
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
        // each spirit's skills, powers (optional ones chosen here), weaknesses and attacks, with hovers (user's request, Dec 2026)
        for i in 0..rows.len() {
            let (t, f) = (app.ch["magic"]["spirits"][i]["type"].py(), n(&app.ch["magic"]["spirits"][i]["force"]).int());
            let Some(info) = spirit_info(&t) else { continue };
            let k = optional_count(f);
            let mut chosen: Vec<String> = app.ch["magic"]["spirits"][i]["optional"].l().iter().map(|x| x.py()).collect();
            ui.group(|ui| {
                ui.strong(format!("{} · spirit of {t}, Force {f}", if rows.len() > 1 { format!("Spirit {}", i + 1) } else { "Spirit".into() }));
                ui.grid(false, |ui| {
                    ui.label("Skills"); ui.label(format!("{} (rank {f} each)", info.skills.join(", "))); ui.end_row();
                    ui.label("Powers");
                    ui.horizontal(|ui| { for p in info.powers { ui.label(format!("{p} ·")).tip(&power_tip(&t, f, p)); } });
                    ui.end_row();
                    ui.label("Optional powers");
                    ui.horizontal(|ui| {
                        if k == 0 { ui.muted("none below Force 3 (one per 3 full points of Force, chosen at summoning)"); }
                        chosen.resize(k.max(chosen.len()), String::new());
                        for j in 0..k {
                            let taken: Vec<String> = chosen.iter().enumerate().filter(|(x, c)| *x != j && !c.is_empty()).map(|(_, c)| c.clone()).collect();
                            let opts: Vec<String> = [vec![String::new()], info.optional.iter().map(|x| x.to_string()).filter(|x| !taken.contains(x)).collect()].concat();
                            let mut v = crate::value::V::from(chosen[j].as_str());
                            if combo(ui, &format!("spo{i}_{j}"), &mut v, &opts, 210.0) { chosen[j] = v.py(); }
                            let tip = if chosen[j].is_empty() { format!("Choose: {}", info.optional.join(", ")) } else { power_tip(&t, f, &chosen[j]) };
                            ui.tip_last(&tip);
                        }
                        if chosen.len() > k && chosen[k..].iter().any(|c| !c.is_empty()) { ui.colored(format!("More optional powers than Force {f} allows ({k})"), BAD_FG, false); }
                    });
                    ui.end_row();
                    ui.label("Weaknesses");
                    ui.horizontal(|ui| { for w in info.weak { ui.label(format!("{w} ·")).tip(&weakness_tip(&t, f, w)); } });
                    ui.end_row();
                    let got: Vec<String> = chosen.iter().take(k).cloned().collect();
                    for (nm, kind, need) in info.attacks {
                        if need.is_empty() || got.iter().any(|c| c == need) { ui.label("Attack"); ui.label(attack_line(&t, f, nm, kind)); ui.end_row(); }
                    }
                });
            });
            // stored as the chosen names (row field "optional"); trailing blanks dropped, so an untouched spirit isn't changed
            while chosen.last().is_some_and(|c| c.is_empty()) { chosen.pop(); }
            let new = crate::value::V::List(chosen.iter().map(|c| crate::value::V::from(c.as_str())).collect());
            let old = &app.ch["magic"]["spirits"][i]["optional"];
            if *old != new && !(new.l().is_empty() && old.is_none()) { app.ch["magic"]["spirits"][i].set("optional", new); }
        }
        if let Some(i) = del { app.ch["magic"]["spirits"].lm().remove(i); }
        ui.horizontal(|ui| {
            if summoner && ui.button("Add spirit").clicked() { app.ch["magic"]["spirits"].push(d! {"type" => "Air", "force" => magic.max(1), "services" => 1, "bound" => false, "notes" => ""}); }
            ui.label(format!("Force in all {total} of {} (Magic × 3)", magic * 3));
        });
        if total > magic * 3 { ui.status(&format!("Active spirits' Force above Magic × 3 ({}; Core p.147)", magic * 3)); }
        for g in rules::mentor_gifts(&app.ch).into_iter().filter(|g| g.kind == "summon") { ui.label(format!("Mentor spirit ({}): {}.", app.ch["magic"]["mentor"].py(), g.text)); }
        ui.hint("A summoned spirit leaves at the next sunrise or sunset unless bound; the combined Force of your active spirits can't pass Magic × 3 (Core p.147). Hover a power or weakness for what it does (Core p.221-229).");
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
        // each sprite's powers with what they do (user's request, Dec 2026)
        if !rows.is_empty() {
            ui.grid(false, |ui| {
                for (i, x) in rows.iter().enumerate() {
                    let (t, l) = (x["type"].py(), n(&x["level"]).int());
                    let Some(sp) = SPRITES.iter().find(|s| s.0 == t) else { continue };
                    ui.label(format!("{t} sprite (Level {l}){}", if rows.len() > 1 { format!(", row {}", i + 1) } else { String::new() }));
                    ui.horizontal(|ui| {
                        ui.label(format!("Skills {} (rank {l}) · Powers:", sp.3));
                        for p in sp.4.split(", ") { ui.label(format!("{p} ·")).tip(&sprite_power_tip(p, l)); }
                    });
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
