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
pub fn common(ch: &V) -> Vec<String> { ch["common_actions"].l().iter().map(|x| x.py()).collect() }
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
             Tick an action to keep it in the side panel's Common Actions section in play.");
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
        let mut rows: Vec<&(&str, bool, char, i64, &str)> = ACTIONS.iter().filter(|a| a.1 == major).collect();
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
    if chosen != before {
        // kept in the book's order (Major first), whatever order they were ticked in
        let order: Vec<V> = ACTIONS.iter().filter(|a| chosen.iter().any(|x| x == a.0)).map(|a| V::from(a.0)).collect();
        if order.is_empty() { app.ch.remove_key("common_actions"); } else { app.ch.set("common_actions", V::List(order)); }
    }
}
