//! The Actions page (user's request, Dec 2026): every Major and Minor Action of combat (Core p.41-44) with when it can be used, a
//! description (the book's, from the user's PDF) and the page; a tick box puts an action in the career side panel's Common Actions section
//! (character field `common_actions` = the names ticked, off by default). The public copy has no book text: there the description is
//! read from the user's Core Rulebook PDF (books.rs), or with no PDF just the book and page (user's request, Dec 2026).
use super::*;
use super::ui::*;

/// (name, major?, timing: 'I' = on your own turn (Initiative), 'A' = anytime, page, description: empty in the public copy)
pub const ACTIONS: [(&str, bool, char, i64, &str); 40] = [
    // ---- Major Actions (Core p.42-44)
    ("Assist", true, 'A', 42, ""),
    ("Astral Projection", true, 'I', 42, ""),
    ("Attack", true, 'I', 42, ""),
    ("Banish Spirit", true, 'I', 43, ""),
    ("Cast Spell", true, 'I', 43, ""),
    ("Cleanse", true, 'I', 43, ""),
    ("Counterspell", true, 'A', 43, ""),
    ("Full Defense", true, 'A', 43, ""),
    ("Manifest", true, 'I', 43, ""),
    ("Observe in Detail", true, 'I', 43, ""),
    ("Pick Up/Put Down Object", true, 'I', 43, ""),
    ("Ready Weapon", true, 'I', 43, ""),
    ("Reload Weapon", true, 'I', 44, ""),
    ("Rigger Jump In", true, 'I', 44, ""),
    ("Sprint", true, 'I', 44, ""),
    ("Summon Spirit", true, 'I', 44, ""),
    ("Use Simple Device", true, 'I', 44, ""),
    ("Use Skill", true, 'I', 44, ""),
    // ---- Minor Actions (Core p.41-42)
    ("Activate/Deactivate Focus", false, 'I', 41, ""),
    ("Avoid Incoming", false, 'A', 41, ""),
    ("Block", false, 'A', 41, ""),
    ("Call a Shot", false, 'I', 41, ""),
    ("Change Device Mode", false, 'A', 41, ""),
    ("Command Drone", false, 'I', 41, ""),
    ("Command Spirit", false, 'I', 41, ""),
    ("Dismiss Spirit", false, 'I', 41, ""),
    ("Dodge", false, 'A', 41, ""),
    ("Drop Object", false, 'A', 41, ""),
    ("Drop Prone", false, 'I', 41, ""),
    ("Hit the Dirt", false, 'A', 41, ""),
    ("Intercept", false, 'A', 41, ""),
    ("Move", false, 'I', 42, ""),
    ("Multiple Attacks", false, 'I', 42, ""),
    ("Quick Draw", false, 'I', 42, ""),
    ("Reload Smartgun", false, 'I', 42, ""),
    ("Shift Perception", false, 'I', 42, ""),
    ("Stand Up", false, 'I', 42, ""),
    ("Take Aim", false, 'I', 42, ""),
    ("Take Cover", false, 'I', 42, ""),
    ("Trip", false, 'I', 42, ""),
];

/// the actions ticked for the side panel (character field `common_actions`)
/// Edge Boosts (Core p.46-47; user's request, Dec 2026): (name, cost, when, page, what it does), in our own words
pub const EDGE_BOOSTS: [(&str, i64, &str, i64, &str); 14] = [
    ("Reroll one die", 1, "After the roll", 46, "Reroll any one die, yours or the opponent's; the new result stands."),
    ("+3 Initiative Score", 1, "Before or during combat", 46, "Raise your Initiative Score by 3, before the fight or to move up for the next Initiative Cycle."),
    ("1-Edge Action", 1, "Before the roll", 46, "Use one of the 1-Edge Actions below."),
    ("+1 to one die", 2, "After the roll", 46, "Add 1 to a single die: a 4 becomes a hit, or a 1 stops counting toward a glitch."),
    ("Give an ally 1 Edge", 2, "Any time", 46, "Spend 2 of your Edge to give a teammate 1."),
    ("Take 1 Edge from a foe", 2, "Any time", 46, "Spend 2 of your Edge to remove 1 from an opponent of your choice."),
    ("2-Edge Action", 2, "Before the roll", 46, "Use one of the 2-Edge Actions below."),
    ("Buy one automatic hit", 3, "Before the roll", 47, "Add one hit to whatever you roll (an extra hit, not an automatic success)."),
    ("Heal 1 Stun box", 3, "Any time", 46, "Clear one box of your Stun Condition Monitor."),
    ("Add Edge to the dice pool", 4, "Before the roll", 46, "Add your Edge rating to the pool, and 6s explode: each counts a hit and is rolled again (a 1 rolled that way doesn't count toward a glitch)."),
    ("Heal 1 Physical box", 4, "Any time", 46, "Clear one box of your Physical Condition Monitor: the hit wasn't as bad as it looked."),
    ("Reroll all failed dice", 4, "After the roll", 46, "Reroll every die that isn't a hit; not after a glitch or critical glitch."),
    ("4-Edge Action", 4, "Before the roll", 46, "Use one of the 4-Edge Actions below."),
    ("Opponent glitches on 1s and 2s", 5, "Before their roll", 46, "On the target's roll, 2s count toward a glitch as well as 1s."),
];
/// the 5-Edge boosts beyond the table's first: (name, cost, when, page, what it does)
pub const EDGE_BOOSTS_5: [(&str, i64, &str, i64, &str); 2] = [
    ("Special effect", 5, "Any time", 46, "Something lucky happens that tips the scene your way (burst pipes, sirens, a DocWagon crew): you and the game master decide what."),
    ("5-Edge Action", 5, "Before the roll", 46, "Use one of the 5-Edge Actions below."),
];
/// Edge Actions (Core p.46-48): (name, cost, taken with, page, what it does), in our own words; no Major or Minor Action of their own, but
/// chosen before the test of the action they go with
pub const EDGE_ACTIONS: [(&str, i64, &str, i64, &str); 12] = [
    ("Shank", 1, "Melee attack", 48, "With a blade, the Call a Shot penalty is only −2."),
    ("Sudden Insight", 1, "Any", 48, "Use a skill you have no ranks in without the untrained penalty (not one that can't be used untrained)."),
    ("Tactical Roll", 1, "Hit the Dirt", 48, "A melee attack this round takes no penalty from Prone or Hit the Dirt, and next round Close / Near attacks don't get the −2 against you for Prone."),
    ("Tumble", 1, "Melee attack", 48, "If the damage is more than the target's Body, they're knocked Prone."),
    ("Bring the Drama", 2, "Use Skill (Con)", 47, "A dramatic moment in the con: 200¥ from onlookers on a quick con, or 20% more from the mark on a long one."),
    ("Fire from Cover", 2, "Ranged attack, in Cover IV", 47, "Attack from cover without spending the Minor Action."),
    ("Knockout Blow", 2, "Melee attack", 47, "If the damage is more than the target's Willpower, their Stun monitor fills and they're out (nothing overflows to Physical)."),
    ("Wrest", 2, "Block", 48, "After a successful Block, roll Close Combat + Agility against the attacker's Strength: equal knocks the weapon down, more takes it."),
    ("Anticipation", 4, "Multiple ranged attacks", 46, "Double your whole dice pool before splitting it as evenly as you can between the targets."),
    ("Big Speech", 4, "Use Skill (Influence)", 47, "Roll Influence + Charisma twice: the first roll's hits add dice to the second, which counts."),
    ("Called Shot: Disarm", 5, "Any attack", 47, "A hit does no damage but knocks the target's weapon from their hands."),
    ("Called Shot: Vitals", 5, "Any attack", 47, "A hit does 3 more damage (plus net hits as usual)."),
];
/// Burning Edge (Core p.48): (name, what it does), in our own words
pub const BURN_USES: [(&str, &str); 2] = [
    ("Smackdown", "The test you're about to make succeeds automatically with 4 net hits (it must be one you can attempt)."),
    ("Not Dead Yet", "Something lets you survive a blow that would kill you; it doesn't get you out of the danger itself."),
];

/// Firing Squad's combat maneuvers (p.86-89; user's request, Dec 2026): (name, threshold, page, what it is, benefit), in our own words
pub const MANEUVERS: [(&str, &str, i64, &str, &str); 11] = [
    ("Bounding Overwatch", "2 (with cover), 3 (without)", 87, "One member lays down fire, best with a full-auto weapon, while the others move up; then a second shooter covers them.",
     "Enemy Attack Rating −3."),
    ("Counter Peel", "3", 87, "Pulling back along a slanted firing line: the member closest to the enemy falls back past the end of the line under the others' fire, and so on. Everyone needs a ranged weapon.",
     "Defense Rating +3."),
    ("Creeping Barrage", "4", 87, "Rockets, grenades or mortars land just ahead of the advancing team and move forward with it; a glitch can mean friendly fire.",
     "Once the fire support hits: the advancing team's Attack Rating +3, the enemy's Defense Rating −3."),
    ("Crossfire", "3", 87, "Placing the team so the enemy is shot at from two sides, as an ambush or mid-fight; the leader first rolls Perception + Intuition (2) to place everyone.",
     "Attackers' Attack Rating +2, targets' Defense Rating −3."),
    ("Diamond Formation", "2", 87, "Usually four members moving in a diamond, watching every direction.",
     "Perception thresholds against an ambush −2; set up before combat, +2 initiative score for everyone in it."),
    ("Dog Pile", "No test", 87, "Two or more attackers hold their actions and jump one target in melee at the same moment, as a Teamwork attack.",
     "+1 DV per two hits, to subdue."),
    ("Dynamic Entry", "3 (4 with thrown explosives)", 88, "Stacking up at a door, breaching it (shotgun, charge or entry tool), maybe a flash-bang, then rushing in. Two or three people at least.",
     "Attack Rating +2 (+3 as an ambush), plus the grenade's effect."),
    ("Flank", "3", 88, "One group keeps the enemy busy while another works around to their side or back.",
     "Attack Rating +2 (+3 if the flankers aren't spotted), the target's Defense Rating −2."),
    ("Shield Walk", "3", 88, "Moving under fire behind a ballistic shield, a drone or a vehicle.",
     "A shield covers one more member, a large drone or small vehicle two or three, a large armored vehicle three or four (game master's call): the shield's Defense Rating, or half the vehicle's Body rounded up."),
    ("Slicing the Pie", "Special", 89, "One operator at the corner of cover edges sideways, showing only enough of themself to see the target; best indoors or by surprise.",
     "Defense Rating +1 per two hits."),
    ("Suppressive Fire", "2 (special rules)", 89, "One or more shooters spray an area with full-auto fire; they need full-auto weapons and the ammunition.",
     "The hits set how many targets one attack can reach; each loses Defense Rating equal to the weapon's base DV and Attack Rating equal to half that, rounded up."),
];

/// the leader's roll for a combat maneuver (Firing Squad p.86: Influence + Logic; Combat Commander, Smooth Operations p.162:
/// Influence (Leadership) + Charisma), with the Leadership specialization / expertise and the adept powers that add dice
/// (Command Presence +2, Deadly Arts p.170; Authoritative Tone +1 per level, Smooth Operations p.111). (pool, working)
pub fn maneuver_pool(app: &App) -> Option<(i64, String)> {
    let (ch, r) = (&app.ch, &app.r);
    let cc = ch["positive"].l().iter().any(|q| q["name"].s() == "Combat Commander");
    let a = if cc { "Charisma" } else { "Logic" };
    let base = super::matrix::pool(ch, r, "Influence", a)?;
    let mut how = vec![format!("Influence + {a} {base}{}", if cc { " (Combat Commander)" } else { "" })];
    let mut p = base;
    // Firing Squad p.86: Leadership or Instruction bonuses count in maneuver tests (so the powers adding to Leadership tests too)
    let fin = ch["career"]["finished"].truthy();
    let (spec, exp) = if fin { let c = &r["career"]["skills"]["Influence"]; (c["spec"].py(), c["expertise"].py()) }
                      else { (ch["skills"]["Influence"]["spec"].py(), String::new()) };
    if exp == "Leadership" || exp == "Instruction" { p += 3; how.push(format!("+3 {exp} expertise")); }
    else if spec == "Leadership" || spec == "Instruction" { p += 2; how.push(format!("+2 {spec} specialization")); }
    if rules::power_level(ch, "Command Presence") > 0 { p += 2; how.push("+2 Command Presence".into()); }
    let at = rules::power_level(ch, "Authoritative Tone");
    if at > 0 { p += at; how.push(format!("+{at} Authoritative Tone (a Major Action to use)")); }
    Some((p, format!("{} = {p}", how.join(" "))))
}

pub fn common(ch: &V) -> Vec<String> { ch["common_actions"].l().iter().map(|x| x.py()).collect() }
/// why the character can't use an action, or None if they can (user's request, Dec 2026: the Actions page and the side panel show
/// only the actions the character can use). Magic by the Magic / Resonance type (no type chosen yet: all shown): astral projection
/// (and so Manifest) only full and aspected magicians (Core p.159: mystic adepts never project); Shift Perception needs astral access
/// (Astral skill rules, Core p.93: adepts with Astral Perception); spells need Sorcery, spirits Conjuring (an aspected magician only
/// the one skill, Core p.159); Cleanse and foci the Awakened. Gear: Rigger Jump In a control rig, Command Drone a drone, Reload
/// Smartgun a smartgun (an accessory or built in)
pub fn unusable(app: &App, name: &str) -> Option<&'static str> {
    let mt = app.ch["magic_type"].s();
    let typed = !mt.is_empty();
    let awakened = ["Full Magician", "Aspected Magician", "Adept", "Mystic Adept"].contains(&mt);
    let gear = |f: &dyn Fn(&V) -> bool| app.r["gear"].l().iter().any(|g| g["found"].truthy() && f(g));
    match name {
        "Astral Projection" | "Manifest" if typed && !["Full Magician", "Aspected Magician"].contains(&mt) => Some("only full and aspected magicians project astrally"),
        "Shift Perception" if !super::pages::skill_possible(app, &app.r, "Astral") => Some("needs astral perception"),
        "Cast Spell" | "Counterspell" if !super::pages::skill_possible(app, &app.r, "Sorcery") => Some("needs Sorcery (spellcasters)"),
        "Summon Spirit" | "Banish Spirit" | "Command Spirit" | "Dismiss Spirit" if !super::pages::skill_possible(app, &app.r, "Conjuring") => Some("needs Conjuring (summoners)"),
        "Cleanse" | "Activate/Deactivate Focus" if typed && !awakened => Some("the Awakened only"),
        "Rigger Jump In" if !gear(&|g| g["name"].s().to_lowercase().starts_with("control rig") && g["cat"].s() == "Cyberware") => Some("needs a control rig"),
        "Command Drone" if !gear(&|g| g["cat"].s() == "Drone") => Some("needs a drone"),
        "Reload Smartgun" if !gear(&|g| { let n = g["name"].s().to_lowercase(); n.starts_with("smartgun system")
            || (g["cat"].s() == "Ranged" && (n.contains("smartgun") || rules::data().gear[g["name"].s()]["stats"].s().to_lowercase().contains("smartgun"))) }) => Some("needs a smartgun"),
        _ => None,
    }
}
/// the dice an action gives, for the side panel's Common Actions section (user's request, Dec 2026): (what's shown, how it was worked
/// out); a choice (attacks with several weapons, Observe in Detail's Perception or Assensing) shows the range and lists each. Core p.41-44:
/// Defense test Reaction + Intuition (p.107), Block + Close Combat, Dodge + Athletics, Hit the Dirt +2, Full Defense + Willpower; Avoid
/// Incoming Reaction + Athletics − the Dodge penalty; Sprint Athletics + Agility; Observe in Detail Perception + Intuition (p.96) or
/// Assensing Astral + Intuition (p.159); spells Sorcery + Magic (p.130, Counterspell p.143); Summon / Banish Spirit Conjuring + Magic
/// (p.146-147); Take Aim +1; Attack / Intercept / Trip the weapon pools (Trip and Intercept: melee). Modifiers aren't added
pub fn dice(app: &App, name: &str) -> Option<(String, String)> {
    let (ch, r) = (&app.ch, &app.r);
    let at = |a: &str| super::matrix::attr(ch, r, a);
    let rank = |s: &str, a: &str| super::matrix::pool(ch, r, s, a).map(|p| (p - at(a)).max(0)).unwrap_or(0);
    let defense = at("Reaction") + at("Intuition");
    let def_how = format!("Defense test: Reaction {} + Intuition {}", at("Reaction"), at("Intuition"));
    let skill = |s: &str, a: &str| -> Option<(String, String)> {
        let p = super::matrix::pool(ch, r, s, a)?;
        Some((p.to_string(), if rank(s, a) > 0 { format!("{s} {} + {a} {} = {p}", rank(s, a), at(a)) } else { format!("{s} untrained: {a} − 1 = {p}") }))
    };
    // a choice: the range, each option in the hover
    let choice = |opts: Vec<(String, i64)>, head: &str| -> Option<(String, String)> {
        let lo = opts.iter().map(|o| o.1).min()?; let hi = opts.iter().map(|o| o.1).max()?;
        Some((if lo == hi { lo.to_string() } else { format!("{lo}–{hi}") },
              format!("{head}\n{}", opts.iter().map(|(n, p)| format!("{n}: {p}")).collect::<Vec<_>>().join("\n"))))
    };
    let attacks = |melee: bool| -> Vec<(String, i64)> {
        let mut o = vec![("Unarmed".to_string(), rules::unarmed_pool(ch, r).0.int())];
        for w in rules::weapon_pools(ch, r) {
            if melee && !["Close Combat", "Exotic Weapons"].contains(&w["skill"].s()) { continue; }
            o.push((format!("{} ({})", w["name"].s(), w["skill"].s()), w["pool"].int()));
        }
        o
    };
    let (v, how) = match name {
        "Block" => { let p = defense + rank("Close Combat", "Agility"); (p.to_string(), format!("{def_how} + Close Combat {} = {p}", rank("Close Combat", "Agility"))) }
        "Dodge" => { let p = defense + rank("Athletics", "Agility"); (p.to_string(), format!("{def_how} + Athletics {} = {p}", rank("Athletics", "Agility"))) }
        "Hit the Dirt" => (format!("{}", defense + 2), format!("{def_how} + 2 = {}", defense + 2)),
        "Full Defense" => { let p = defense + at("Willpower"); (p.to_string(), format!("{def_how} + Willpower {} = {p}, on every Defense test until the round ends", at("Willpower"))) }
        "Avoid Incoming" => { let p = at("Reaction") + rank("Athletics", "Agility");
            (p.to_string(), format!("Reaction {} + Athletics {} = {p}, less the Dodge penalty", at("Reaction"), rank("Athletics", "Agility"))) }
        "Sprint" => skill("Athletics", "Agility")?,
        "Cast Spell" | "Counterspell" => skill("Sorcery", "Magic")?,
        "Summon Spirit" | "Banish Spirit" => skill("Conjuring", "Magic")?,
        "Take Aim" => ("+1".into(), "+1 die on the next attack (carries over while you keep aiming)".into()),
        "Observe in Detail" => {
            let mut o = vec![];
            if let Some(p) = super::matrix::pool(ch, r, "Perception", "Intuition") { o.push(("Perception + Intuition".to_string(), p)); }
            if super::pages::skill_possible(app, r, "Astral") { if let Some(p) = super::matrix::pool(ch, r, "Astral", "Intuition") { o.push(("Assensing: Astral + Intuition".to_string(), p)); } }
            choice(o, "Observe in Detail:")?
        }
        "Attack" => choice(attacks(false), "Attack (your weapons):")?,
        "Intercept" | "Trip" => choice(attacks(true), &format!("{name} (a melee attack):"))?,
        _ => return None,
    };
    // adept powers: Combat Sense +1 die per level on every defensive test (Core p.156); Side Step +1 per level when effort is put
    // into Defense with an action (Street Wyrd p.83: Block, Dodge; Hit the Dirt and Full Defense by our reading)
    let (cs, ss) = (rules::power_level(ch, "Combat Sense"), rules::power_level(ch, "Side Step"));
    let mut add = 0; let mut parts = vec![];
    if ["Block", "Dodge", "Hit the Dirt", "Full Defense", "Avoid Incoming"].contains(&name) && cs > 0 { add += cs; parts.push(format!("+{cs} Combat Sense")); }
    if ["Block", "Dodge", "Hit the Dirt", "Full Defense"].contains(&name) && ss > 0 { add += ss; parts.push(format!("+{ss} Side Step")); }
    let (v, how) = if add > 0 { let t = v.parse::<i64>().unwrap_or(0) + add; (t.to_string(), format!("{how}\n{} (adept powers) = {t}", parts.join(" "))) } else { (v, how) };
    // the wound modifier (Core p.38; user's request, Jan 2027): taken off the dice shown, with a note
    let (pen, why) = super::condition::current_wounds(ch, r);
    if pen > 0 && !v.starts_with('+') {
        let w = super::condition::minus_wounds(&v, pen);
        return Some((format!("{w} (−{pen})"), format!("{how}\n−{pen} wound modifier ({why}) = {w}\nSituational modifiers aren't added.")));
    }
    Some((v, format!("{how}\nSituational modifiers aren't added.")))
}
/// the Defense test against an attack (Core p.41, p.105; user's request, Dec 2026: in the side panel's Combat box): Reaction + Intuition,
/// + Combat Sense (Core p.156); the hover lists what the defensive actions make of it
pub fn defense_test(app: &App) -> (i64, String) {
    let (ch, r) = (&app.ch, &app.r);
    let at = |a: &str| super::matrix::attr(ch, r, a);
    let cs = rules::power_level(ch, "Combat Sense");
    let full = at("Reaction") + at("Intuition") + cs;
    let (pen, why) = super::condition::current_wounds(ch, r);
    let v = (full - pen).max(0);
    let mut how = vec![format!("Defense test against an attack (Core p.105): Reaction {} + Intuition {}{} = {full} dice", at("Reaction"), at("Intuition"),
        if cs > 0 { format!(" + {cs} Combat Sense") } else { String::new() })];
    if pen > 0 { how.push(format!("−{pen} wound modifier ({why}) = {v}")); }
    how.push("Your hits are taken off the attacker's; what's left are the attacker's net hits (a tie or better: a miss).".into());
    for a in ["Block", "Dodge", "Full Defense", "Hit the Dirt"] {
        if let Some((d, _)) = dice(app, a) { how.push(format!("With {a}: {d}")); }
    }
    how.push("Situational modifiers aren't added.".into());
    (v, how.join("\n"))
}
/// the ticked actions the character can use, for the side panel
pub fn common_usable(app: &App) -> Vec<String> { common(&app.ch).into_iter().filter(|n| unusable(app, n).is_none()).collect() }
pub fn timing(t: char) -> &'static str { if t == 'A' { "Anytime" } else { "Your turn" } }
/// the action's text from the user's Core Rulebook PDF (books.rs), or None without the PDF (user's request, Dec 2026: then only the
/// book and page are shown)
pub fn book_text(a: &(&str, bool, char, i64, &str)) -> Option<String> {
    // headings that differ from the summary table's names: Activate (Deactivate) Focus; Dismiss Spirit is part of Command Spirit
    let look = match a.0 { "Activate/Deactivate Focus" => "Activate (Deactivate) Focus", "Dismiss Spirit" => "Command Spirit", n => n };
    crate::books::entry("Core (HK)", &a.3.to_string(), look).map(|e| e.text.replace('\n', " "))
}
pub fn tip(a: &(&str, bool, char, i64, &str)) -> String {
    let what = book_text(a).map(|t| format!(": {t}")).unwrap_or_default();
    format!("{} ({} Action, {}){what} (Core p.{})", a.0, if a.1 { "Major" } else { "Minor" }, timing(a.2).to_lowercase(), a.3)
}

pub fn page(app: &mut App, ui: &mut Ui) {
    ui.heading("Actions");
    ui.hint("Each combat round you get 1 Major and 1 Minor Action, plus a Minor Action per Initiative die (Core p.40). \"Your turn\" actions \
             can only be used on your own turn; \"Anytime\" actions also outside it, as long as you have that action left (Core p.40). \
             Tick an action to keep it in the side panel's Common Actions section in play. Only the actions your character can use \
             are listed.");
    let hidden: Vec<String> = ACTIONS.iter().filter_map(|a| unusable(app, a.0).map(|why| format!("{} ({why})", a.0))).collect();
    if !hidden.is_empty() { ui.hint(format!("Not listed: {}.", hidden.join(", "))); }
    let mut chosen = common(&app.ch);
    let before = chosen.clone();
    const SORTS: [&str; 4] = ["Book order", "Name", "When", "Page"];
    for (t, major) in [true, false].into_iter().enumerate() {
        // each table sorts on its own (user's request, Dec 2026)
        let (mut col, mut desc) = app.st.act_sort[t];
        ui.horizontal(|ui| {
            ui.strong(if major { "Major Actions" } else { "Minor Actions" });
            ui.space(20.0);
            ui.label("Sort by");
            let opts: Vec<String> = SORTS.iter().map(|x| x.to_string()).collect();
            let mut v = V::from(SORTS[col]);
            if super::widgets::combo(ui, ("actsort", t), &mut v, &opts, 120.0) { col = SORTS.iter().position(|x| *x == v.s()).unwrap_or(0); }
            if ui.button(if desc { "↓" } else { "↑" }).tip(if desc { "Descending: click for ascending" } else { "Ascending: click for descending" }).clicked() { desc = !desc; }
        });
        app.st.act_sort[t] = (col, desc);
        let mut rows: Vec<&(&str, bool, char, i64, &str)> = ACTIONS.iter().filter(|a| a.1 == major && unusable(app, a.0).is_none()).collect();
        match col {          // stable: ties keep the book order
            1 => rows.sort_by(|a, b| a.0.cmp(b.0)),
            2 => rows.sort_by_key(|a| timing(a.2)),
            3 => rows.sort_by_key(|a| a.3),
            _ => {}
        }
        if desc { rows.reverse(); }
        ui.grid(true, |ui| {
            for h in ["Side panel", "Action", "When", "What it does", "Page"] { ui.strong(h); }
            ui.end_row();
            for a in rows {
                let mut on = chosen.iter().any(|x| x == a.0);
                if ui.checkbox(&mut on, "") {
                    if on { chosen.push(a.0.to_string()); } else { chosen.retain(|x| x != a.0); }
                }
                ui.tip_last("Show this action in the side panel's Common Actions section (in play)");
                ui.strong(a.0).tip(&tip(a));
                ui.label(timing(a.2));
                // the book's text from the user's PDF (the first 200 characters; all of it in the hover), else the book and page
                match book_text(a) {
                    Some(t) => { let short: String = if t.chars().count() > 200 { format!("{}…", t.chars().take(200).collect::<String>()) } else { t.clone() };
                                 ui.label(short).tip(&t); }
                    None => { ui.label(format!("Core p.{}", a.3)).tip("Put your PDF of the Core Rulebook next to the program to read the text here (File > Rulebook PDFs)"); }
                }
                ui.label(format!("Core p.{}", a.3));
                ui.end_row();
            }
        });
    }
    edge(app, ui);
    maneuvers(app, ui);
    if chosen != before {
        // kept in the book's order (Major first), whatever order they were ticked in
        let order: Vec<V> = ACTIONS.iter().filter(|a| chosen.iter().any(|x| x == a.0)).map(|a| V::from(a.0)).collect();
        if order.is_empty() { app.ch.remove_key("common_actions"); } else { app.ch.set("common_actions", V::List(order)); }
    }
}

/// the combat maneuvers section (Firing Squad p.86-89; user's request, Dec 2026)
fn maneuvers(app: &mut App, ui: &mut Ui) {
    let ch = &app.ch;
    let sut = ch["knowledge"].l().iter().any(|k| k["name"].py().trim().eq_ignore_ascii_case("Small Unit Tactics"));
    let cc = ch["positive"].l().iter().any(|q| q["name"].s() == "Combat Commander");
    let cp = rules::power_level(ch, "Command Presence") > 0;
    ui.separator();
    ui.strong("Combat maneuvers (Firing Squad p.86-89)");
    ui.hint("A leader directs the team: on their turn they roll Influence + Logic against the maneuver's threshold, and the others hold a \
             Major Action to join in (helpers with the skills can make it a Teamwork test); Leadership or Instruction bonuses count. Someone on the team needs the Small Unit Tactics \
             knowledge skill and Influence. A maneuver is a Major Action, a Minor Action if everyone in it has Small Unit Tactics; it can \
             be prepared before Initiative is rolled and happens on the lowest initiative score among those taking part. Beating the \
             threshold by 2 or more gives a point of Edge, which the leader hands to one of them.");
    let mut you = vec![if sut { "You have Small Unit Tactics.".to_string() } else { "You don't have the Small Unit Tactics knowledge skill (add it on the Skills page to lead).".to_string() }];
    match maneuver_pool(app) {
        Some((p, how)) => {
            let (pen, _) = super::condition::current_wounds(&app.ch, &app.r);
            you.push(if pen > 0 { format!("Your roll as leader: {} dice with your wound modifier −{pen} ({p} unhurt: {how}).", (p - pen).max(0)) }
                     else { format!("Your roll as leader: {p} dice ({how}).") });
        }
        None => you.push("You can't make the leader's roll (no Influence).".into()),
    }
    if cc {
        you.push("Combat Commander (Smooth Operations p.162): you lead with Influence (Leadership) + Charisma, and leading or joining takes a Minor Action \
                  even when the others lack Small Unit Tactics. Each two hits on a successful maneuver give everyone in it +1 initiative score, +1 \
                  Defense Rating or +1 Attack Rating (choose each time; the same one may be taken again), until the scene ends, Initiative is \
                  rolled, the maneuver ends or another starts. It doesn't stack with another Combat Commander.".into());
    }
    if cp { you.push("Command Presence (Deadly Arts p.170): Small Unit Tactics thresholds are 2 lower (shown below), and +2 dice and +1 Edge on Leadership tests.".into()); }
    for t in you { ui.label(t); }
    ui.grid(true, |ui| {
        for h in ["Maneuver", "Threshold", "What it is", "Benefit", "Page"] { ui.strong(h); }
        ui.end_row();
        for m in MANEUVERS.iter() {
            ui.strong(m.0);
            ui.label(if cp { lower_threshold(m.1) } else { m.1.to_string() });
            ui.label(m.3);
            ui.label(m.4);
            ui.label(format!("Firing Squad p.{}", m.2));
            ui.end_row();
        }
    });
}
/// a threshold 2 lower (Command Presence), at least 1; text without a number is left as it is
pub fn lower_threshold(t: &str) -> String {
    let re = regex::Regex::new(r"\d+").unwrap();
    if !re.is_match(t) { return t.to_string(); }
    format!("{} (was {t})", re.replace_all(t, |c: &regex::Captures| (c[0].parse::<i64>().unwrap_or(0) - 2).max(1).to_string()))
}

/// the Edge section (Core p.44-48; user's request, Dec 2026): Edge Boosts, Edge Actions and burning Edge
fn edge(app: &mut App, ui: &mut Ui) {
    let r = &app.r;
    let fin = app.ch["career"]["finished"].truthy();
    let rating = if fin { r["career"]["attrs"]["Edge"]["current"].int() } else { r["attrs"]["Edge"]["rating"].int() };
    ui.separator();
    ui.strong("Edge (Core p.44-48)");
    ui.hint(format!("Your Edge rating is {rating}: at most that many Edge points at a time (Core p.44). You gain Edge from the situation (p.45) and spend it on \
                     Edge Boosts; some boosts let you use an Edge Action. A boost is usually chosen before the roll (the exceptions say so), an Edge \
                     Action always before the test of the action it goes with. Nothing makes an Edge Action cost 0."));
    // the mentor spirit's discounts (user's request, Dec 2026): a column with the cost where they apply
    let gifts: Vec<rules::MentorGift> = rules::mentor_gifts(&app.ch).into_iter().filter(|g| g.dice == 0 && g.kind != "pick").collect();
    if !gifts.is_empty() {
        ui.label(format!("Your mentor spirit ({}): {}.", app.ch["magic"]["mentor"].py(), gifts.iter().map(|g| g.text.clone()).collect::<Vec<_>>().join("; ")));
        ui.hint("The book gives no minimum: a 1-Edge boost is shown as still costing 1 (our reading).");
    }
    // adept powers that give Edge in a situation (user's request, Jan 2027)
    let gains: Vec<rules::Sit> = rules::situational_powers(&app.ch, &app.r).into_iter().filter(|s| s.edge).collect();
    if !gains.is_empty() {
        ui.label("Edge from your adept powers:");
        ui.grid(true, |ui| {
            for h in ["Power", "When"] { ui.strong(h); }
            ui.end_row();
            for g in &gains { ui.strong(&g.power).tip(&g.text); ui.label(&g.short).tip(&g.text); ui.end_row(); }
        });
        ui.hint("Edge still can't go above your Edge rating, and at most 2 Edge can be gained in a combat round (Core p.45).");
    }
    ui.strong("Edge Boosts");
    ui.grid(true, |ui| {
        for h in ["Boost", "Edge", "With your mentor", "When", "What it does", "Page"] { ui.strong(h); }
        ui.end_row();
        for b in EDGE_BOOSTS.iter().chain(EDGE_BOOSTS_5.iter()) {
            ui.strong(b.0); ui.label(b.1.to_string());
            ui.label(if gifts.is_empty() { String::new() } else { (b.1 as i64 - 1).max(1).to_string() });
            ui.label(b.2); ui.label(b.4); ui.label(format!("Core p.{}", b.3));
            ui.end_row();
        }
    });
    ui.strong("Edge Actions");
    ui.hint("No Major or Minor Action of their own: each goes with the action named, and is chosen before that action's test.");
    ui.grid(true, |ui| {
        for h in ["Edge Action", "Edge", "With", "What it does", "Page"] { ui.strong(h); }
        ui.end_row();
        for a in EDGE_ACTIONS.iter() {
            ui.strong(a.0); ui.label(a.1.to_string()); ui.label(a.2); ui.label(a.4); ui.label(format!("Core p.{}", a.3));
            ui.end_row();
        }
    });
    ui.strong("Burning Edge (Core p.48)");
    ui.hint("A last-ditch act: lose a point of your Edge rating for good (even the last) and all the Edge you hold; it works even when Edge can't \
             normally be spent. Bought back with Karma (5 × the new rating). In play, the Attributes page's \"Burn a point of Edge…\" records it.");
    ui.grid(true, |ui| {
        for h in ["Use", "What it does"] { ui.strong(h); }
        ui.end_row();
        for b in BURN_USES.iter() { ui.strong(b.0); ui.label(b.1); ui.end_row(); }
    });
}
