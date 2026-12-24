//! Generate Character page (user's request, Dec 2026): random characters that are legal and make sense, built from an
//! archetype. First step: choosing the archetype (dropdown or random), the character's name, concept, metatype, magic type and
//! creation method (the Identity page's fields and Random buttons, pages::identity_rows); the page shows the settings
//! of the open character that generation follows (the game master's rulings and optional rules, prime runner).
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

pub fn page(app: &mut App, ui: &mut Ui) {
    ui.heading("Generate Character");
    ui.colored("Experimental (Interface > Experimental features): in progress, nothing is generated yet.", 0x9a6700, false);
    ui.hint("Makes a random character that's legal and fits its archetype.");
    let labels: Vec<String> = (0..ARCHETYPES.len()).map(label).collect();
    ui.group(|ui| {
        ui.strong("Archetype");
        ui.horizontal(|ui| {
            let cur = app.st.gen_arch.map(label).unwrap_or_default();
            if let Some(x) = ui.dropdown(&cur, std::rc::Rc::new(labels.clone()), 340.0, false) {
                app.st.gen_arch = labels.iter().position(|l| *l == x);
            }
            if ui.button("Random").tip("Pick an archetype at random").clicked() { app.st.gen_arch = Some(random_below(ARCHETYPES.len())); }
        });
        ui.hint("The first 16 are the books' sample characters (Core Rulebook p.80-90, Smooth Operations p.98-106); the rest are our own.");
    });
    // the character's identity (the same fields and Random buttons as on Identity & Priorities; the creation method is the character's)
    ui.group(|ui| {
        ui.strong("Character");
        ui.grid(false, |ui| super::pages::identity_rows(app, ui, true));
    });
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
    ui.horizontal(|ui| {
        let _ = ui.button_e(false, "Generate character").tip("Not built yet: the next step");
    });
}
