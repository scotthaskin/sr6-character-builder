//! Generate Character page (user's request, Dec 2026): random characters that are legal and make sense, built from an
//! archetype by gen.rs. The page: the archetype (dropdown or random), the character's name, concept, metatype, magic type and
//! creation method (the Identity page's fields and Random buttons, pages::identity_rows) with "Keep" boxes, how spare Karma and
//! nuyen are spent, gear and augmentation, qualities and contacts, books, things that must be included (gear with what it runs
//! on, qualities, skill ranks, spells, powers, forms, martial arts, contacts), the seed, and Generate (into the open character,
//! with Undo) or a batch saved to a folder. The settings of the open character that generation follows are shown too.
use super::*;
use super::ui::*;
use crate::rules;

/// (name, where it comes from): the books' sample characters first (Core p.80-90, Smooth Operations p.98-106), then our own
pub const ARCHETYPES: [(&str, &str); 37] = [
    ("Adept", "Core p.81"), ("Combat Mage", "Core p.82"), ("Covert-Ops Specialist", "Core p.83"), ("Decker", "Core p.84"),
    ("Face", "Core p.85"), ("Rigger", "Core p.86"), ("Street Samurai", "Core p.87"), ("Street Shaman", "Core p.88"),
    ("Technomancer", "Core p.89"), ("Weapons Specialist", "Core p.90"),
    ("Bodyguard", "Smooth Operations p.99"), ("Fast-talker", "Smooth Operations p.100"), ("Impersonator", "Smooth Operations p.101"),
    ("Negotiator", "Smooth Operations p.103"), ("Networker", "Smooth Operations p.105"), ("Playboi", "Smooth Operations p.106"),
    ("Aspected Magician", ""), ("Mystic Adept", ""), ("Drone Rigger", ""), ("Conjurer", ""), ("Enchanter / Alchemist", ""),
    ("Astral Sensitive Investigator", ""), ("Gunslinger Adept", ""), ("Martial Artist", ""), ("Sniper", ""), ("Tank", ""),
    ("Mercenary / Ex-military", ""), ("Combat Biker", ""), ("Street Doc", ""), ("Infiltrator / Cat Burglar", ""),
    ("Demolitions Expert", ""), ("Wheelman / Smuggler", ""), ("Hacker-Face", ""), ("Bounty Hunter", ""), ("Ganger", ""),
    ("Corporate Defector", ""), ("Occult Investigator", ""),
];

/// the dropdown's text for an archetype
pub fn label(i: usize) -> String {
    let (n, src) = ARCHETYPES[i];
    if src.is_empty() { format!("{n} (not from a book)") } else { format!("{n} ({src})") }
}

thread_local! {
    /// random state (splitmix64), seeded from the clock once; no random crate
    static RNG: std::cell::Cell<u64> = std::cell::Cell::new(
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
}
/// a random index below n
pub fn random_below(n: usize) -> usize {
    let x = RNG.with(|s| { let v = s.get().wrapping_add(0x9E37_79B9_7F4A_7C15); s.set(v); v });
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % n.max(1) as u64) as usize
}

/// the Generate page's choices: the app setting (gen.rs default_opts() filled in for anything missing)
pub fn opts(app: &mut App) -> &mut V {
    if !app.settings.gen.is_dict() { app.settings.gen = super::gen::default_opts(); }
    for (k, v) in super::gen::default_opts().d().unwrap() { if !app.settings.gen.has(k) { app.settings.gen.set(k, v.clone()); } }
    &mut app.settings.gen
}
fn strs_of(a: &[&str]) -> Vec<String> { a.iter().map(|x| x.to_string()).collect() }
thread_local! {
    /// every gear name A-Z (the Must include table's suggestions)
    static GEAR_NAMES: std::rc::Rc<Vec<String>> = {
        let mut v: Vec<String> = rules::data().data["gear"].l().iter().map(|g| g["name"].py()).collect();
        v.sort_by_key(|x| x.to_lowercase()); v.dedup(); std::rc::Rc::new(v)
    };
}
/// the names offered for a Must include row of this kind
fn force_names(kind: &str) -> Vec<String> {
    let dt = rules::data();
    let from = |k: &str| { let mut v: Vec<String> = dt.data[k].l().iter().map(|x| x["name"].py()).collect(); v.sort_by_key(|x| x.to_lowercase()); v };
    match kind {
        "Gear" => GEAR_NAMES.with(|g| g.to_vec()),
        "Quality" => from("qualities"),
        "Skill" => dt.skills.l().iter().map(|x| x["name"].py()).collect(),
        "Spell" => from("spells"),
        "Adept power" => from("powers"),
        "Complex form" => from("forms"),
        "Martial art" => from("martial_arts"),
        "Contact" => strs_of(&super::pages::CONTACT_ROLES),
        _ => vec![],
    }
}
/// a new seed from the clock-seeded generator
fn new_seed() -> u64 { (0..4).fold(0u64, |a, _| (a << 16) | random_below(65536) as u64) }
/// the seed to use: the one typed, or a new one
fn seed_of(o: &V) -> u64 {
    let t = o["seed"].py();
    let t = t.trim();
    if t.is_empty() || o["seed"].blank() { return new_seed(); }
    t.parse::<u64>().unwrap_or_else(|_| t.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)))
}
/// the options with the page's archetype in them; the concept always follows the archetype (they're kept in sync)
fn run_opts(app: &mut App) -> V {
    let arch = app.st.gen_arch.map(|i| i as i64).unwrap_or(-1);
    let mut o = opts(app).clone();
    o.set("arch", arch);
    o["keep"].set("concept", false);
    o
}
/// the archetype whose name is the concept (case and spaces ignored), if any
pub fn arch_of(concept: &str) -> Option<usize> { ARCHETYPES.iter().position(|a| a.0.eq_ignore_ascii_case(concept.trim())) }
/// the archetype chosen: the concept becomes its name ("Any": the concept is cleared), so the two stay in sync
pub fn set_arch(app: &mut App, a: Option<usize>) {
    app.st.gen_arch = a;
    app.ch.set("concept", a.map(|i| ARCHETYPES[i].0).unwrap_or(""));
}

/// every choice back to its default (user's request, Dec 2026): the options, the Must include table, the archetype (Any) and the
/// seed (blank), and the character fields on the page (name, concept, metatype, SURGE collective, Magic / Resonance type: blank;
/// creation method: Priority; user's request, Dec 2026); the character before is kept for Undo. A blank type removes nothing
/// (it allows everything), so the rest of the character is untouched until the next Generate.
pub fn reset(app: &mut App) {
    app.settings.gen = super::gen::default_opts();
    app.st.gen_arch = None;
    app.settings.save();
    let before = (app.ch.clone(), app.path.clone(), app.dirty);
    for k in ["name", "concept", "metatype", "collective", "magic_type"] { app.ch.set(k, ""); }
    if !app.ch["manual"].truthy() { app.ch.set("method", "Priority"); }
    if app.ch.to_json(None) != before.0.to_json(None) { app.st.gen_prev = Some(before); app.dirty = true; app.recompute(); }
    app.st.gen_report.clear();
    app.st.name_hist.clear();
    app.msg("Generator reset to its defaults");
}

pub fn page(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.heading("Generate Character");
        if ui.button("Reset to defaults").tip("Every choice on this page back to its default: the options, the Must include table, the archetype (Any), the seed, and the character's name, concept, metatype, SURGE collective, Magic / Resonance type and creation method (Undo generate / reset brings them back)").clicked() {
            app.dialogs.push(Dlg::Ask { title: "Reset the generator".into(),
                text: "Put every choice on the Generate Character page back to its default? The options, the Must include table, the archetype and the seed are reset, and the character's name, concept, metatype, SURGE collective and Magic / Resonance type are cleared (creation method: Priority). Undo generate / reset brings the character fields back.".into(),
                buttons: vec![("Reset".into(), Act::ResetGenerator), ("Cancel".into(), Act::Nothing)] });
        }
    });
    ui.hint("Makes a random character that's legal and fits its archetype: priorities, attributes, skills, qualities, contacts, magic \
             and gear, checked with the same rules as the other pages. Gear is made usable: programs and agents run on a deck, commlink \
             or RCC with room for them, accessories and eye mods are fitted, ammunition fits a weapon the character has.");
    // the archetype follows the concept (typed here, on the Identity page or picked at random) and the other way round
    app.st.gen_arch = arch_of(app.ch["concept"].s());
    let mut labels: Vec<String> = vec!["Any (random)".into()];
    labels.extend((0..ARCHETYPES.len()).map(label));
    ui.group(|ui| {
        ui.strong("Archetype");
        ui.horizontal(|ui| {
            let cur = app.st.gen_arch.map(label).unwrap_or_else(|| labels[0].clone());
            if let Some(x) = ui.dropdown(&cur, std::rc::Rc::new(labels.clone()), 340.0, false) {
                let a = labels.iter().position(|l| *l == x).and_then(|p| p.checked_sub(1));
                set_arch(app, a);
            }
            if ui.button("Random").tip("Pick an archetype at random").clicked() { set_arch(app, Some(random_below(ARCHETYPES.len()))); }
        });
        ui.hint("The first 16 are the books' sample characters (Core Rulebook p.80-90, Smooth Operations p.98-106); the rest are our own. \
                 \"Any\" picks one each time (one of the kept Magic type's, if it's kept). The concept / role below is the archetype's name: \
                 choosing one sets the other, and a concept that isn't an archetype's name means Any.");
    });
    // the character's identity (the same fields and Random buttons as on Identity & Priorities; the creation method is the character's)
    ui.group(|ui| {
        ui.strong("Character");
        let fields = ["name", "metatype", "magic_type"];
        let before: Vec<String> = fields.iter().map(|k| app.ch[*k].py()).collect();
        ui.grid(false, |ui| super::pages::identity_rows(app, ui, true));
        // a field changed here is kept when generating (the concept follows the archetype instead)
        for (i, key) in ["name", "metatype", "magic"].iter().enumerate() {
            if app.ch[fields[i]].py() != before[i] && app.ch[fields[i]].truthy() { opts(app)["keep"].set(key, true); }
        }
        ui.horizontal(|ui| {
            ui.label("Keep when generating:");
            let o = opts(app);
            for (key, lab) in [("name", "Name"), ("metatype", "Metatype"), ("magic", "Magic / Resonance type")] {
                check(ui, &mut o["keep"][key], lab);
                ui.tip_last("Ticked: the character's own (above) is used. Not ticked: one that fits the archetype is picked each time. Changing it above ticks it.");
            }
        });
        ui.hint("Creation method: Priority or Sum-to-Ten (Point Buy and Life Path aren't generated yet: Priority is used).");
    });
    let o = opts(app);
    ui.group(|ui| {
        ui.strong("Spending");
        ui.grid(false, |ui| {
            ui.label("Skills"); combo(ui, "gfocus", &mut o["focus"], &strs_of(&super::gen::FOCUS), 200.0);
            ui.tip_last("Specialist: one skill at 6, the archetype's key skills high. Balanced: none above 5. Generalist: more skills, none above 4."); ui.end_row();
            // an attribute and a skill to maximize (user's request, Dec 2026)
            ui.label("Focus attribute");
            let mut fa = vec!["None".to_string()]; fa.extend(rules::data().attrs.iter().cloned());
            if !o["focus_attr"].is_str() { o.set("focus_attr", "None"); }
            combo(ui, "gfattr", &mut o["focus_attr"], &fa, 200.0);
            ui.tip_last("Raised to its maximum (points, adjustment points, then Karma). With the metatype not kept, the metatype with the highest maximum for it is chosen."); ui.end_row();
            ui.label("Focus skill");
            let mut fs = vec!["None".to_string()]; fs.extend(rules::data().skills.l().iter().map(|x| x["name"].py()));
            if !o["focus_skill"].is_str() { o.set("focus_skill", "None"); }
            combo(ui, "gfskill", &mut o["focus_skill"], &fs, 200.0);
            ui.tip_last("Raised to 6 (the creation maximum; the other skills stay at 5 or less), with Karma if the points don't reach it, and a specialization if it has none."); ui.end_row();
            // Edge: the archetype's, or kept between at least / at most (user's request, Dec 2026)
            ui.label("Edge");
            ui.horizontal(|ui| {
                if o["edge_fit"].is_none() { o.set("edge_fit", true); }
                check(ui, &mut o["edge_fit"], "Fits the archetype");
                ui.tip_last("The Edge the archetype usually has. Untick to set the least and the most Edge.");
                let on = !o["edge_fit"].truthy();
                ui.enabled(on, |ui| {
                    ui.label("at least"); int(ui, &mut o["edge_min"], 1, 7, false);
                    ui.tip_last("Edge at least this: adjustment points, then Karma (7: a metatype with Edge maximum 7, a human, unless the metatype is kept)");
                    ui.label("at most"); int(ui, &mut o["edge_max"], 1, 7, false);
                    ui.tip_last("Edge no more than this; the adjustment points go elsewhere (a human's can only go to Edge or Magic, so they may still end up in Edge)");
                });
            });
            ui.end_row();
            ui.label("Attributes at least"); int(ui, &mut o["attr_min"], 1, 6, false);
            ui.tip_last("Every attribute but Magic / Resonance at least this: attribute points go there first, then Karma. At most one below the metatype's maximum (only one attribute may be at its maximum)"); ui.end_row();
            ui.label("Spare Karma on"); combo(ui, "gkarma", &mut o["karma"], &strs_of(&super::gen::KARMA_USE), 260.0);
            ui.tip_last("Karma left after creation's costs, down to at most 5 (the most carried into play, Core p.66). A positive quality first (if the Karma and the six-quality limit allow), then skill and / or attribute ranks."); ui.end_row();
            ui.label("Spare nuyen on");
            ui.horizontal(|ui| {
                combo(ui, "gnuyen", &mut o["nuyen"], &strs_of(&super::gen::NUYEN_USE), 260.0);
                // with More gear: what kind of gear (user's request, Dec 2026)
                if o["nuyen"].s() == "More gear" {
                    if !o["gear_kind"].is_str() { o.set("gear_kind", super::gen::GEAR_KINDS[0]); }
                    combo(ui, "ggkind", &mut o["gear_kind"], &strs_of(&super::gen::GEAR_KINDS), 220.0);
                    ui.tip_last("The kind of gear spare nuyen buys first: one item from each part of the catalog, the dearest the money pays for (at most 6); Augmentation: ware for the archetype's work (mundanes). Then the archetype's extras.");
                }
            });
            ui.tip_last("Nuyen left after the gear, down to at most 5,000¥ (the most carried into play, Core p.68). More gear: the archetype's extras and better ware grades. Whatever is still left buys better grades and useful gear."); ui.end_row();
            ui.label("Lifestyle"); combo(ui, "glife", &mut o["life"], &strs_of(&super::gen::LIFE_LEVELS), 200.0); ui.end_row();
            ui.label("Months prepaid, at most"); int(ui, &mut o["months"], 1, 12, false);
            ui.tip_last("Only exceeded (up to a year) when the money can't be spent any other way"); ui.end_row();
            ui.label(""); check(ui, &mut o["convert"], "Turn Karma into nuyen when the gear needs it (Core p.66)"); ui.end_row();
        });
    });
    ui.group(|ui| {
        ui.strong("Gear and augmentation");
        ui.grid(false, |ui| {
            ui.label("Augmentation"); combo(ui, "gaug", &mut o["aug"], &strs_of(&super::gen::AUG_LEVELS), 160.0);
            ui.tip_last("None: no cyberware or bioware. Light: half the archetype's. Heavy: more, down to Essence 1. Maximize: as much as possible (the best Resources letter, down to Essence 0.1 or the floor below; on the Awakened ware still costs Magic)."); ui.end_row();
            ui.label("Essence at least"); int(ui, &mut o["ess_floor"], 0, 6, false);
            ui.tip_last("Ware is left out, the most Essence first, until the Essence is at least this"); ui.end_row();
            // ware grades between at least / at most (user's request, Dec 2026; default any: Used to Deltaware)
            ui.label("Ware grades");
            ui.horizontal(|ui| {
                let gs = strs_of(&super::gen::GRADES);
                if !o["grade_min"].is_str() { o.set("grade_min", "Used"); }
                if !o["grade_max"].is_str() { o.set("grade_max", "Deltaware"); }
                ui.label("at least"); combo(ui, "ggmin", &mut o["grade_min"], &gs, 130.0);
                ui.label("at most"); combo(ui, "ggmax", &mut o["grade_max"], &gs, 130.0);
            });
            ui.tip_last("Each piece of cyberware, bioware, cyberlimb and implant weapon gets a random grade in this range (Core p.283: used is cheaper and costs more Essence; alpha, beta and delta cost more and less Essence, and are harder to get). A grade whose Availability is too high at creation isn't used: a cheaper one in the range is, or the ware is left out. Spare money buys better grades. Geneware and nanotech have no grades."); ui.end_row();
            ui.label("Ware kinds allowed");
            ui.horizontal(|ui| {
                for (cat, lab) in super::gen::WARE_KINDS {
                    let mut on = V::Bool(!o["ware_off"].l().iter().any(|x| x.s() == cat));
                    if check(ui, &mut on, lab) {
                        let mut off: Vec<V> = o["ware_off"].l().iter().filter(|x| x.s() != cat).cloned().collect();
                        if !on.truthy() { off.push(V::from(cat)); }
                        o.set("ware_off", V::List(off));
                    }
                }
            });
            ui.tip_last("Only these kinds are bought: the archetype's own ware and the extra ware for Heavy. Ware listed under Must include is bought anyway."); ui.end_row();
            ui.label("Weapons"); combo(ui, "gweap", &mut o["weapons"], &strs_of(&super::gen::WEAPON_LEVELS), 160.0);
            ui.tip_last("Light: only the first weapon. Heavy: one more for the character's combat skill."); ui.end_row();
            ui.label("Always include");
            ui.horizontal(|ui| { check(ui, &mut o["sin"], "Fake SIN and licenses"); check(ui, &mut o["commlink"], "Commlink"); check(ui, &mut o["medkit"], "Medkit"); }); ui.end_row();
            ui.label("Leave out");
            ui.horizontal(|ui| { check(ui, &mut o["no_illegal"], "Illegal items (I)"); check(ui, &mut o["no_license"], "Items needing a license (L)"); });
            ui.tip_last("The fake SIN and licenses are illegal but still included when ticked above"); ui.end_row();
        });
    });
    ui.group(|ui| {
        ui.strong("Qualities and contacts");
        ui.grid(false, |ui| {
            ui.label("Qualities"); combo(ui, "gq", &mut o["quals"], &strs_of(&super::gen::QUAL_LEVELS), 160.0);
            ui.tip_last("Few: one positive and one negative (and a SIN). Several: two of each. Many: three positive and two negative (with the SIN, the six allowed at creation, Core p.66); positive ones the Karma can't pay for are left out."); ui.end_row();
            ui.label(""); check(ui, &mut o["negative"], "Negative qualities allowed"); ui.end_row();
            ui.label("Contacts"); int(ui, &mut o["contacts"], 1, 12, false);
            ui.tip_last("More are added when Charisma x 6 contact points need them (each rating is at most Charisma, Core p.67)"); ui.end_row();
            ui.label("Contact points"); combo(ui, "gspread", &mut o["spread"], &strs_of(&super::gen::SPREADS), 160.0);
            ui.tip_last("Few strong: the first contacts get the most. Even: shared out. Many weak: two more contacts."); ui.end_row();
        });
    });
    // books: the gear and the hosts bought for it come only from the ones ticked
    ui.group(|ui| {
        ui.strong("Books");
        ui.hint("Gear (and anything bought to run it on) comes only from the books ticked. The Core Rulebook is always used.");
        let mut srcs: Vec<String> = rules::data().data["gear"].l().iter().map(|g| g["src"].py()).collect();
        srcs.sort(); srcs.dedup();
        srcs.retain(|x| x != "Core (HK)");          // always used: most of every archetype's gear
        ui.horizontal(|ui| {
            for src in srcs {
                let mut on = V::Bool(!o["books_off"].l().iter().any(|x| x.s() == src));
                if check(ui, &mut on, &src) {
                    let mut off: Vec<V> = o["books_off"].l().iter().filter(|x| x.s() != src).cloned().collect();
                    if !on.truthy() { off.push(V::from(src.as_str())); }
                    o.set("books_off", V::List(off));
                }
            }
        });
    });
    force_table(app, ui);
    // what generation follows: the open character's settings
    let ch = &app.ch;
    let prime = ch["prime"].truthy();
    let pk = if ch["prime_karma"].blank() { 100 } else { ch["prime_karma"].num() as i64 };
    let on: Vec<String> = rules::gm_rules().iter().filter(|g| rules::gm_on(ch, g["key"].s())).map(|g| g["title"].py()).collect();
    ui.group(|ui| {
        ui.strong("Settings generation follows");
        ui.hint("The character is generated with the game master's rulings and optional rules (Advanced options) and the prime runner \
                 setting (Identity & Priorities) of the character open now, so it's legal under them. Change those first if needed.");
        ui.label(format!("Prime runner: {}", if prime { format!("Yes, starting Karma {pk}") } else { "No (starting Karma 50)".into() }));
        ui.label(format!("Shadowrun Missions creation limits: {}", if ch["missions"].truthy() { "On" } else { "Off" }));
        ui.label(format!("Shields counting toward Defense Rating: {}", rules::shield_max(ch)));
        ui.label(format!("Optional rules on: {}", if on.is_empty() { "none".into() } else { format!("{} ({})", on.len(), on.join(", ")) }));
    });
    ui.group(|ui| {
        ui.strong("Generate");
        let o = opts(app);
        ui.horizontal(|ui| {
            ui.label("Seed");
            text(ui, &mut o["seed"], "blank = a new one each time", 200.0);
            ui.tip_last("The same seed and choices make the same character again");
        });
        ui.horizontal(|ui| {
            if ui.button("Generate character").tip("Replaces the open character's build with a generated one (Undo generate / reset puts it back)").clicked() { generate_one(app); }
            if app.st.gen_prev.is_some() && ui.button("Undo generate / reset").tip("Back to the character as it was before the last Generate or Reset to defaults").clicked() {
                if let Some((ch, path, dirty)) = app.st.gen_prev.take() { app.ch = ch; app.path = path; app.dirty = dirty; app.recompute(); app.st.gen_report.clear(); }
            }
            let o = opts(app);
            ui.label("  or");
            int(ui, &mut o["batch"], 1, 10_000, false);
            let nb = n_of(&o["batch"]);
            check(ui, &mut o["batch_pdf"], "and a PDF of each");
            ui.tip_last("Also saves each character sheet as a PDF beside its .sr6 file (same name)");
            let busy = app.st.gen_batch.is_some();
            if ui.button_e(!busy, &format!("Generate {nb} to a folder…")).tip("Saves each as \"Archetype - Name.sr6\" in a folder you choose; the open character isn't changed").clicked() { generate_batch(app, nb); }
        });
        batch_progress(app, ui);
        for line in app.st.gen_report.clone() {
            if let Some(t) = line.strip_prefix('!') { ui.colored(t, 0xb00020, false); } else if let Some(t) = line.strip_prefix('+') { ui.colored(t, 0x1a7f37, true); } else { ui.hint(&line); }
        }
    });
}
/// the batch size: 1 to 10,000 (user's request, Dec 2026)
fn n_of(v: &V) -> i64 { if v.is_num() { v.int().clamp(1, 10_000) } else { 1 } }

/// the Must include table: gear (with its Rating, quantity and what it runs on), qualities, skill ranks, spells, powers, forms,
/// martial arts, contacts
fn force_table(app: &mut App, ui: &mut Ui) {
    let o = opts(app);
    ui.group(|ui| {
        ui.strong("Must include");
        ui.hint("Things the character must have. Gear goes on something it works on: e.g. an Agent, Rating 4, on a Commlink gets a commlink \
                 with Device Rating 4 or more and the Agent Box it needs; a program gets a deck or RCC with a free slot; a skillsoft a \
                 skilljack. \"On\" can also name an item (it's bought if the character has none). Rating: the item's Rating, a skill's \
                 minimum rank, a quality's or power's level, a contact's Connection.");
        let mut del = None;
        if o["force"].len() > 0 {
            ui.grid(true, |ui| {
                for h in ["Kind", "Name", "Rating", "Qty", "On", "Detail", ""] { ui.strong(h); }
                ui.end_row();
                for i in 0..o["force"].len() {
                    let f = &mut o["force"][i];
                    let kind = f["kind"].py();
                    if combo(ui, ("gfk", i), &mut f["kind"], &strs_of(&super::gen::FORCE_KINDS), 130.0) { f.set("name", ""); f.set("on", ""); }
                    let names = force_names(&kind);
                    combo_edit(ui, ("gfn", i), &mut f["name"], &names, 280.0);
                    let nm = f["name"].py();
                    let g = &rules::data().gear[nm.as_str()];
                    let (lo, hi) = match kind.as_str() {
                        "Gear" => (rules::n(&g["rmin"]).int(), rules::n(&g["rmax"]).int()),
                        "Skill" => (1, 6), "Quality" | "Adept power" => (0, 6), "Contact" => (1, 12), _ => (0, 0),
                    };
                    ui.enabled(hi > 0, |ui| { int(ui, &mut f["rating"], lo, hi.max(lo), true); });
                    ui.enabled(kind == "Gear", |ui| { int(ui, &mut f["qty"], 1, 99, false); });
                    let hosts = if kind == "Gear" { super::gen::host_choices(&nm) } else { vec![] };
                    ui.enabled(hosts.len() > 1, |ui| { combo_edit(ui, ("gfo", i), &mut f["on"], &hosts, 200.0); });
                    ui.tip_last("What it runs on or is fitted to: a kind, or an item's name (Any: whatever works)");
                    text(ui, &mut f["detail"], match kind.as_str() { "Gear" => "label", "Quality" | "Adept power" => "detail", _ => "" }, 140.0);
                    if ui.button(X).tip("Remove").clicked() { del = Some(i); }
                    ui.end_row();
                }
            });
        }
        if let Some(i) = del { o["force"].lm().remove(i); }
        if ui.button("Add a must-include row").clicked() {
            o["force"].push(crate::d! {"kind" => "Gear", "name" => "", "rating" => "", "qty" => 1, "on" => "Any", "detail" => ""});
        }
    });
}

/// generate into the open character (the one before is kept for Undo)
pub fn generate_one(app: &mut App) {
    let o = run_opts(app);
    let seed = seed_of(&o);
    let out = super::gen::generate(&app.ch, &o, seed);
    app.st.gen_prev = Some((app.ch.clone(), app.path.clone(), app.dirty));
    app.st.gen_report = report(&out, seed);
    app.ch = out.ch;
    app.path = None;
    app.dirty = true;
    app.st.name_hist.clear();
    app.st.contact_name_hist.clear();
    app.recompute();
    app.settings.save();
}
fn report(out: &super::gen::GenOut, seed: u64) -> Vec<String> {
    let mut v = vec![];
    if out.problems.is_empty() { v.push(format!("+{} ({}) is legal. Seed {seed}.", out.ch["name"].py(), out.ch["concept"].py())); }
    else { v.push(format!("!{} ({}) isn't legal yet (seed {seed}):", out.ch["name"].py(), out.ch["concept"].py())); for p in &out.problems { v.push(format!("!  {p}")); } }
    for x in &out.notes { v.push(x.clone()); }
    v
}
/// a batch generated in the background (up to 10,000 characters, about 40 ms each: minutes, so the window stays usable): the page
/// shows the progress (the front end redraws while App::pending()) and can stop it
pub struct Batch {
    pub total: usize,
    pub done: std::sync::atomic::AtomicUsize,
    pub legal: std::sync::atomic::AtomicUsize,
    pub stop: std::sync::atomic::AtomicBool,
    pub finished: std::sync::atomic::AtomicBool,
    /// the report when finished (same form as gen_report)
    pub report: std::sync::Mutex<Vec<String>>,
}
/// generate `nb` characters (seeds one after another) and save each in a folder, in the background
pub fn generate_batch(app: &mut App, nb: i64) {
    if app.st.gen_batch.is_some() { return; }
    let Some(dir) = app.files.as_ref().and_then(|f| f.pick_dir(&app.start_dir())) else { return; };
    app.settings.lastdir = dir.clone();
    app.settings.save();
    let o = run_opts(app);
    let seed = seed_of(&o);
    let base = app.ch.clone();
    let b = std::sync::Arc::new(Batch { total: nb as usize, done: Default::default(), legal: Default::default(), stop: Default::default(),
                                        finished: Default::default(), report: Default::default() });
    app.st.gen_batch = Some(b.clone());
    app.st.gen_report.clear();
    std::thread::spawn(move || run_batch(&b, &base, &o, seed, &dir));
}
/// the batch's work (its own thread; also called directly by the tests)
pub fn run_batch(b: &Batch, base: &V, o: &V, seed: u64, dir: &str) {
    use std::sync::atomic::Ordering::Relaxed;
    let mut bad = vec![];
    let mut k = 0;
    while k < b.total && !b.stop.load(Relaxed) {
        let out = super::gen::generate(base, o, seed.wrapping_add(k as u64));
        let name = format!("{} - {}", out.ch["concept"].py(), out.ch["name"].py()).replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-");
        let mut p = std::path::Path::new(dir).join(format!("{name}.sr6"));
        let mut c = 2;
        while p.exists() { p = std::path::Path::new(dir).join(format!("{name} ({c}).sr6")); c += 1; }
        let ps = p.to_string_lossy().to_string();
        // a PDF of the character sheet beside it, when asked for (user's request, Dec 2026)
        let saved = rules::save(&out.ch, &ps, APP_VERSION).and_then(|()| {
            if !o["batch_pdf"].truthy() { return Ok(()); }
            let html = crate::sheet::html_sheet(&out.ch, &rules::compute(&out.ch), APP_VERSION);
            let title = out.ch["name"].py();
            std::fs::write(p.with_extension("pdf"), crate::pdf::sheet_pdf(&html, &title, &format!("{APP_NAME} {APP_VERSION}"))).map_err(|e| e.to_string())
        });
        match saved {
            Ok(()) => { if out.problems.is_empty() { b.legal.fetch_add(1, Relaxed); } else if bad.len() < 50 { bad.push(format!("!  {name}: {}", out.problems.join("; "))); } }
            Err(e) => { bad.push(format!("!  Couldn't save {ps}: {e}")); b.done.fetch_add(1, Relaxed); break; }
        }
        k += 1;
        b.done.store(k, Relaxed);
    }
    let (done, legal) = (b.done.load(Relaxed), b.legal.load(Relaxed));
    let mut rep = vec![format!("+{legal} of {done} legal characters saved in {dir} (seeds {seed} to {}){}.", seed.wrapping_add(done.max(1) as u64 - 1),
                               if done < b.total { format!("; stopped after {done} of {}", b.total) } else { String::new() })];
    if !bad.is_empty() { rep.push("!Not legal yet (the first 50 listed):".into()); rep.extend(bad); }
    *b.report.lock().unwrap_or_else(|e| e.into_inner()) = rep;
    b.finished.store(true, Relaxed);
}
/// the batch's progress on the page, and its report once finished
fn batch_progress(app: &mut App, ui: &mut Ui) {
    use std::sync::atomic::Ordering::Relaxed;
    let Some(b) = app.st.gen_batch.clone() else { return };
    if b.finished.load(Relaxed) {
        app.st.gen_report = b.report.lock().unwrap_or_else(|e| e.into_inner()).clone();
        app.st.gen_batch = None;
        return;
    }
    ui.horizontal(|ui| {
        let (d, l) = (b.done.load(Relaxed), b.legal.load(Relaxed));
        ui.strong(format!("Generating: {d} of {} saved ({l} legal)…", b.total));
        if b.stop.load(Relaxed) { ui.hint("stopping…"); }
        else if ui.button("Stop").tip("Stop after the character being made now (those saved stay)").clicked() { b.stop.store(true, Relaxed); }
    });
}
