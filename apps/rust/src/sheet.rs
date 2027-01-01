//! Printable character sheet: port of apps/python-qt/sr6/sheet.py (tests/compare_python.py checks the HTML is identical).
use crate::rules::{self, n};
use crate::value::*;

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;") }
fn escv(v: &V) -> String { if v.is_none() { String::new() } else { esc(&v.py()) } }
fn strip0(s: String) -> String { let mut s = s; if s.contains('.') { while s.ends_with('0') { s.pop(); } if s.ends_with('.') { s.pop(); } } s }
fn num(v: &V) -> String {
    match v { V::Float(f) if f.is_finite() && *f == f.floor() => (*f as i64).to_string(), V::Float(f) => strip0(fmt_fixed(*f, 2, false)), _ => v.py() }
}
fn money(v: &V) -> String { format!("{}¥", fmt_fixed(v.num(), 0, true)) }

pub const RULES_TEXT: &str = "Rules built in (Core Rulebook City Edition: Hong Kong unless noted):\n\n\
• Priority Table and metatype availability (p.64); metatype maxima and racial qualities (p.64). Sum-to-Ten (Companion p.27), Point Buy (Companion p.28-29).\n\
• Adjustment points only on special attributes, Edge and Magic/Resonance; only one Physical/Mental attribute at max (p.63).\n\
• Skills max 6 (7 with Aptitude), only one at max; specialization = 1 skill point or 5 Karma (p.65).\n\
• Karma: 50 starting (prime runner 100, p.63); attributes and skills cost 5 × each new rank; extra knowledge skills 3; max 5 left over (p.66-69).\n\
• Qualities: max 6, net bonus Karma max 20 (p.66). Karma → nuyen at 2,000¥ (5,000¥ with In Debt).\n\
• Gear availability ≤ 6 at creation (p.66); max 5,000¥ left over; ware grades (p.282); Adapsin Therapy (Body Shop p.92).\n\
• Spells = priority Magic × 2; adepts get PP = Magic; mystic adepts split Magic; complex forms = Resonance × 2 (p.65-66).\n\
• Derived: Initiative REA+INT + 1D6; Defense = Body + armor (best body armor + helmets/shields/accessories, p.266); Composure, Judge Intentions, Memory, Lift/Carry; monitors 8 + ⌈BOD/2⌉, 8 + ⌈WIL/2⌉, overflow BOD×2.\n\
• Transhumanism (Companion p.146), initiation/submersion (p.70, p.195), Shadowrun Missions limits (Missions Guide v2.4 p.11).\n\
• Career advancement costs (p.68-69).\n\n\
Supplement data was machine-extracted from the PDFs and spot-checked; Core values were checked by hand. Verify supplement rows (especially gear stats and 'Cost varies' qualities) against the book before relying on them. Augmentation bonuses apply automatically only where the data lists a bonus attribute; use 'Other bonus' on Attributes for anything else. Ware with a [Capacity] cost can be fitted into a cyberlimb, cybereyes or cyberears (Gear page, Skill / contents): it then uses that Capacity instead of Essence, and an over-full host is flagged. Arms and legs are one per row with a side (Left / Right).";

const CSS: &str = "
body { font-family: 'Segoe UI', 'DejaVu Sans', Arial, sans-serif; font-size: 9.5pt; color: #111; }
h1 { font-size: 18pt; color: #a5281b; margin: 0 0 2px 0; }
h2 { font-size: 11pt; color: #fff; background: #a5281b; padding: 2px 6px; margin: 10px 0 4px 0; }
table { border-collapse: collapse; }
td, th { border: 1px solid #b7bcc6; padding: 2px 5px; vertical-align: top; }
th { background: #1f2a44; color: #fff; font-weight: bold; }
.k { font-weight: bold; background: #eef0f4; }
.ok { color: #1e5b2c; font-weight: bold; }
.bad { color: #8a0010; font-weight: bold; }
.small { font-size: 8pt; color: #444; }
";

fn table(headers: &[&str], rows: &[Vec<String>], widths: &[&str]) -> String {
    let mut o = String::from("<table width=\"100%\" cellspacing=\"0\" cellpadding=\"3\">");
    if !headers.is_empty() {
        o += "<tr>";
        for (i, h) in headers.iter().enumerate() {
            let w = widths.get(i).filter(|w| !w.is_empty()).map(|w| format!(" width=\"{w}\"")).unwrap_or_default();
            o += &format!("<th{w}>{}</th>", esc(h));
        }
        o += "</tr>";
    }
    for r in rows { o += "<tr>"; for c in r { o += &format!("<td>{c}</td>"); } o += "</tr>"; }
    o + "</table>"
}
fn small(v: &V) -> String { format!("<span class='small'>{}</span>", escv(v)) }

/// the quantity cell of gear row i: an ammunition row adds its rounds left (user's request, Dec 2026)
fn qty_cell(ch: &V, i: usize, x: &V) -> String {
    match crate::rules::rounds_left(&ch["gear"][i]) {
        Some((left, max)) if left < max => format!("{} <span class='small'>({left} of {max} rounds left)</span>", num(&x["qty"])),
        _ => num(&x["qty"]),
    }
}
pub fn html_sheet(ch: &V, r: &V, version: &str) -> String {
    let dt = rules::data();
    let c = &r["career"];
    let fin = c["finished"].truthy();
    let a = &r["attrs"];
    let mut parts = format!("<html><head><meta charset='utf-8'><style>{CSS}</style></head><body>");
    let status = if fin { format!("{} (TKE {})", c["status"].py(), num(&c["karma"]["tke"])) } else if r["legal"].truthy() { "Legal build".into() } else { "Build has open issues".into() };
    let karma = if fin { &c["karma"]["available"] } else { &r["karma"]["remaining"] };
    let nuyen = if fin { &c["nuyen"]["balance"] } else { &r["nuyen"]["remaining"] };
    let essence = if fin { &c["essence"] } else { &r["essence"] };
    parts += &format!("<h1>{}</h1>", esc(&if ch["name"].truthy() { ch["name"].py() } else { "Unnamed runner".into() }));
    let mut ident: Vec<(String, String)> = vec![
        ("Metatype".into(), escv(&ch["metatype"])), ("Concept".into(), escv(&ch["concept"])),
        ("Magic/Res.".into(), esc(&if ch["magic_type"].truthy() { ch["magic_type"].py() } else { rules::DASH.into() })), ("Player".into(), escv(&ch["player"])),
        ("Essence".into(), esc(&strip0(fmt_fixed(essence.num(), 2, false)))), ("Karma left".into(), esc(&num(karma))), ("Nuyen left".into(), esc(&money(nuyen))),
        ("Status".into(), format!("<span class='{}'>{}</span>", if r["legal"].truthy() { "ok" } else { "bad" }, esc(&status)))];
    if rules::data().collective.has(ch["collective"].s()) { ident.insert(1, ("SURGE collective".into(), escv(&ch["collective"]))); }
    for (k, label) in rules::PERSONAL_FIELDS {
        let v = &ch[k];
        if v.truthy() && !v.py().trim().is_empty() { ident.push((label.into(), escv(v))); }
    }
    let th = if fin { c["transhuman"].clone() } else { n(&ch["transhuman"]) };
    if th.truthy() { ident.push(("Transhuman grade".into(), esc(&format!("{} (Essence hole {})", th.py(), fmt_fixed(th.num(), 1, false))))); }
    let ig = if fin { c["initiation"].clone() } else { n(&ch["initiation"]) };
    if ig.truthy() { ident.push(("Initiate / submersion grade".into(), esc(&num(&ig)))); }
    let cells: Vec<String> = ident.iter().map(|(k, v)| format!("<td class='k'>{}</td><td>{v}</td>", esc(k))).collect();
    parts += "<table width=\"100%\" cellspacing=\"0\" cellpadding=\"3\">";
    for ch4 in cells.chunks(4) { parts += &format!("<tr>{}</tr>", ch4.join("")); }
    parts += "</table>";
    // Life Path (Companion p.31-48): the life modules, in the order lived
    if crate::lifepath::is_lp(ch) {
        let lp = &ch["lifepath"];
        let mods: Vec<String> = lp["modules"].l().iter().map(|m| m["name"].py()).filter(|x| !x.is_empty()).collect();
        let mut line = format!("<b>Life Path</b> (Sixth World Companion p.31): Born This Way{}, Growing Up{}, Coming of Age",
            if lp["nationality"].truthy() { format!(" ({})", esc(&lp["nationality"].py())) } else { String::new() },
            if lp["grow_area"].truthy() { format!(" ({})", esc(&lp["grow_area"].py())) } else { String::new() });
        for m in &mods { line += &format!(", {}", esc(m)); }
        parts += &format!("<p>{line}.</p>");
    }
    // attributes + derived side by side
    let att_rows: Vec<Vec<String>> = dt.all_attrs.iter().map(|x| {
        let rating = if fin { &c["attrs"][x.as_str()]["current"] } else { &a[x.as_str()]["rating"] };
        let aug = if fin { &c["attrs"][x.as_str()]["augmented"] } else { &a[x.as_str()]["augmented"] };
        vec![format!("<b>{}</b>", esc(x)), num(rating), if aug != rating { num(aug) } else { String::new() }]
    }).collect();
    let att = table(&["Attribute", "Rating", "Augmented"], &att_rows, &[]);
    let der_rows: Vec<Vec<String>> = r["derived"].d().unwrap().iter().filter(|(k, v)| !(k.starts_with("Matrix") && **v == V::from(rules::DASH)))
        .map(|(k, v)| vec![esc(k), format!("<b>{}</b>", esc(&num(v)))]).collect();
    let der = table(&["Derived", ""], &der_rows, &[]);
    parts += "<h2>Attributes &amp; derived stats</h2>";
    parts += &format!("<table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\" style=\"border:none\"><tr><td style=\"border:none\" width=\"45%\">{att}</td>\
                       <td style=\"border:none\" width=\"3%\"></td><td style=\"border:none\">{der}</td></tr></table>");
    let mut mons = vec![("Physical", &r["derived"]["Physical boxes"]), ("Stun", &r["derived"]["Stun boxes"]), ("Overflow", &r["derived"]["Overflow boxes"])];
    if !r["social_boxes"].is_none() { mons.push(("Social", &r["social_boxes"])); }          // optional rule: social condition monitor
    let mon: String = mons.iter()
        .map(|(nm, v)| format!("<tr><td class='k' width='12%'>{}</td><td style='font-size:13pt;letter-spacing:2px'>{}</td></tr>", esc(nm), "☐".repeat(v.num().max(0.0) as usize))).collect();
    parts += &format!("<table width=\"100%\" cellspacing=\"0\" cellpadding=\"3\">{mon}</table>");
    // the condition monitors of the character's vehicles, drones and Matrix devices (user's request, Dec 2026)
    let gmon: String = r["gear"].l().iter().zip(ch["gear"].l()).filter(|(g, _)| !g["cm"].is_none()).map(|(g, it)| {
        let label = it["label"].py().replace("None", "");
        let nm = if label.is_empty() { g["name"].py() } else { format!("{} ({label})", g["name"].py()) };
        format!("<tr><td class='k' width='30%'>{} <span class='small'>{}</span></td><td style='font-size:13pt;letter-spacing:2px'>{}</td></tr>",
                esc(&nm), if g["cm_kind"].s() == "Matrix" { "Matrix" } else { "damage" }, "☐".repeat(g["cm"].int().max(0) as usize))
    }).collect();
    if !gmon.is_empty() {
        parts += "<h2>Gear condition monitors</h2>";
        parts += &format!("<table width=\"100%\" cellspacing=\"0\" cellpadding=\"3\">{gmon}</table>");
    }
    // the game master's optional rules in use, with the figures some of them show
    if !r["gm_in_use"].l().is_empty() {
        parts += "<h2>Optional rules in use</h2>";
        parts += &format!("<p>{}</p>", r["gm_in_use"].l().iter().map(|t| esc(t.s())).collect::<Vec<_>>().join(" · "));
        let rows: Vec<Vec<String>> = r["gm_show"].l().iter().map(|x| vec![esc(x[0].s()), esc(x[1].s())]).collect();
        if !rows.is_empty() { parts += &table(&["Optional rule", ""], &rows, &[]); }
    }
    // skills
    let mut sk: Vec<Vec<String>> = vec![];
    for s in dt.skills.l() {
        let nm = s["name"].s();
        let x = &r["skills"][nm];
        let rank = if fin { &c["skills"][nm]["current"] } else { &x["rank"] };
        let pool = if fin { &c["skills"][nm]["pool"] } else { &x["pool"] };
        if (fin && *rank > 0) || (!fin && x["eff_rank"] > 0) {
            let r_txt = if fin || x["eff_rank"] == x["rank"] { num(rank) } else { format!("{} ({})", num(&x["eff_rank"]), escv(&x["augmented_by"])) };
            let spec_txt = if fin {          // career: specialization / expertise from the Karma log too
                let cs = &c["skills"][nm];
                let mut p = vec![];
                if cs["expertise"].truthy() { p.push(format!("{} (+3, expertise)", cs["expertise"].py())); }
                if cs["spec"].truthy() { p.push(format!("{} (+2)", cs["spec"].py())); }
                p.join(" · ")
            } else if x["spec"].truthy() { format!("{} (+2)", x["spec"].py()) } else { String::new() };
            // tailored pheromones (Core p.293): their dice on Con and Influence when the target can smell you
            let ph = if rules::PHEROMONE_SKILLS.contains(&nm) { rules::pheromone_bonus(ch, r).0 } else { 0 };
            let pool_txt = if ph > 0 { format!("<b>{}</b> <small>({} w/ pheromones)</small>", num(pool), pool.int() + ph) } else { format!("<b>{}</b>", num(pool)) };
            sk.push(vec![format!("<b>{}</b>", esc(nm)), escv(&s["linked"]), r_txt, pool_txt, esc(&spec_txt)]);
        }
    }
    parts += "<h2>Active skills</h2>";
    if sk.is_empty() { sk.push(vec![rules::DASH.into(), String::new(), String::new(), String::new(), String::new()]); }
    parts += &table(&["Skill", "Attribute", "Rank", "Dice pool", "Specialization / expertise"], &sk, &[]);
    let kn: Vec<Vec<String>> = ch["knowledge"].l().iter().filter(|k| k["name"].truthy())
        .map(|k| vec![escv(&k["name"]), escv(&k.get_or("type", V::from(""))), escv(&k.get_or("notes", V::from("")))]).collect();
    if !kn.is_empty() { parts += "<h2>Knowledge &amp; languages</h2>"; parts += &table(&["Skill", "Type", "Notes"], &kn, &[]); }
    // qualities
    let mut qs: Vec<Vec<String>> = r["racial"].l().iter().map(|q| vec![escv(&q["name"]), escv(&q["detail"]), "Racial".into(), "free".into()]).collect();
    for q in r["positive"].l() {
        qs.push(vec![format!("{}{}", escv(&q["name"]), if q["level"].truthy() && q["level"] > 1 { format!(" {}", num(&q["level"])) } else { String::new() }),
                     escv(&q["detail"]), "Positive".into(), format!("−{} Karma", num(&q["cost"]))]);
    }
    for q in r["negative"].l() {
        qs.push(vec![format!("{}{}", escv(&q["name"]), if q["level"].truthy() && q["level"] > 1 { format!(" {}", num(&q["level"])) } else { String::new() }),
                     escv(&q["detail"]), "Negative".into(), format!("+{} Karma", num(&q["bonus"]))]);
    }
    if !qs.is_empty() { parts += "<h2>Qualities</h2>"; parts += &table(&["Quality", "Detail", "Type", "Karma"], &qs, &[]); }
    // contacts
    // in play with Favor Points (Companion p.172; user's request, Dec 2026)
    let favors = fin && ch["contacts"].l().iter().any(|x| n(&x["favor"]).truthy());
    let cons: Vec<Vec<String>> = ch["contacts"].l().iter().filter(|x| x["name"].truthy())
        .map(|x| { let mut v = vec![escv(&x["name"]), escv(&x.get_or("role", V::from(""))), num(&n(&x["connection"])), num(&n(&x["loyalty"]))];
                   if favors { v.push(num(&n(&x["favor"]))); } v }).collect();
    if !cons.is_empty() { parts += "<h2>Contacts</h2>"; parts += &table(if favors { &["Name", "Role", "Connection", "Loyalty", "Favor points"] } else { &["Name", "Role", "Connection", "Loyalty"] }, &cons, &[]); }
    // Reputation and Heat (Core p.235-237), in play
    if fin && (n(&ch["career"]["reputation"]).truthy() || n(&ch["career"]["heat"]).truthy()) {
        let (rep, heat) = (n(&ch["career"]["reputation"]).int(), n(&ch["career"]["heat"]).int());
        parts += &format!("<p><b>Reputation</b> {rep} ({}) · <b>Heat</b> {heat}: {}</p>", esc(&rules::reputation_effect(rep)), esc(&rules::heat_effects(heat).join("; ")));
    }
    // weapons, armor, augmentations, other gear
    let g = r["gear"].l();
    let found = |x: &V| x["found"].truthy();
    let gw: Vec<&V> = g.iter().filter(|x| found(x) && ["Melee", "Ranged", "Implant Weapon"].contains(&x["cat"].s())).collect();
    let fitted: Vec<&V> = g.iter().filter(|x| found(x) && x["cat"].s() == "Weapon Accessory" && !x["on"].is_none()).collect();
    let mods: Vec<usize> = (0..g.len()).filter(|&i| found(&g[i]) && g[i]["cat"].s() == "Vehicle Mod" && !g[i]["on"].is_none()).collect();
    let in_list = |x: &V, l: &[&V]| l.iter().any(|y| *y == x);
    if !gw.is_empty() {
        parts += "<h2>Weapons</h2>";
        let mut rows = vec![];
        for (wi, x) in g.iter().enumerate() {
            if !in_list(x, &gw) { continue; }
            rows.push(vec![format!("<b>{}</b>{}", escv(&x["name"]), if x["worn"].truthy() { "" } else { " <span class='small'>(not in use)</span>" }), escv(&x["cat"]), qty_cell(ch, wi, x), escv(&x["dv"]), escv(&x["ar"]), small(&x["notes"]), small(&x["page"])]);
            for acc in fitted.iter().filter(|acc| acc["on"] == wi as i64) {          // its accessories, indented under it
                rows.push(vec![format!("&nbsp;&nbsp;&nbsp;↳ {}", escv(&acc["name"])), "Accessory".into(), num(&acc["qty"]), String::new(), String::new(), small(&acc["notes"]), small(&acc["page"])]);
            }
        }
        parts += &table(&["Weapon", "Category", "Qty", "DV", "AR (Close/Near/Medium/Far/Extreme)", "Stats", "Book / page"], &rows, &["22%", "10%", "5%", "8%", "15%", "", "11%"]);
    }
    let ga: Vec<&V> = g.iter().filter(|x| found(x) && ["Armor", "Armor Accessory"].contains(&x["cat"].s())).collect();
    if !ga.is_empty() {
        parts += "<h2>Armor</h2>";
        let rows: Vec<Vec<String>> = ga.iter().map(|x| vec![format!("<b>{}</b>{}", escv(&x["name"]), if !x["worn"].truthy() { " <span class='small'>(not worn)</span>" } else if x["dr_note"].s() == "not counted" { " <span class='small'>(not counted: armor doesn't stack)</span>" } else { "" }), if x["defense"].truthy() { format!("+{}", num(&x["defense"])) } else { String::new() },
                                                            small(&x["notes"]), small(&x["page"])]).collect();
        parts += &table(&["Armor", "Defense", "Stats", "Book / page"], &rows, &["30%", "10%", "", "11%"]);
    }
    let aug: Vec<&V> = g.iter().filter(|x| found(x) && rules::AUG_CATS.contains(&x["cat"].s())).collect();
    if !aug.is_empty() {
        parts += "<h2>Augmentations</h2>";
        let rows: Vec<Vec<String>> = aug.iter().map(|x| vec![format!("<b>{}</b>", escv(&x["name"])), if x["rating"].truthy() { num(&x["rating"]) } else { String::new() },
            if x["ess"].truthy() { strip0(fmt_fixed(x["ess"].num(), 2, false)) } else { String::new() }, small(&x["notes"]), small(&x["page"])]).collect();
        parts += &table(&["Augmentation", "Rating", "Essence", "Grade / notes", "Book / page"], &rows, &["30%", "8%", "8%", "", "11%"]);
    }
    let other: Vec<usize> = (0..g.len()).filter(|&i| {
        let x = &g[i];
        found(x) && !in_list(x, &gw) && !in_list(x, &ga) && !in_list(x, &aug) && !(!gw.is_empty() && in_list(x, &fitted)) && !mods.contains(&i)
    }).collect();
    if !other.is_empty() {
        parts += "<h2>Other gear</h2>";
        let mut rows = vec![];
        for &i in &other {
            let x = &g[i];
            let bond = if rules::bonded(&ch["gear"][i]) { " <span class='small'>(bonded)</span>" } else { "" };
            rows.push(vec![format!("<b>{}</b>{bond}", escv(&x["name"])), if x["rating"].truthy() { num(&x["rating"]) } else { String::new() }, qty_cell(ch, i, x), small(&x["notes"]), small(&x["page"])]);
            for &m in mods.iter().filter(|&&m| g[m]["on"] == i as i64) {          // a vehicle's / drone's mods, indented under it
                let y = &g[m];
                rows.push(vec![format!("&nbsp;&nbsp;&nbsp;↳ {}", escv(&y["name"])), if y["rating"].truthy() { num(&y["rating"]) } else { String::new() }, num(&y["qty"]), small(&y["notes"]), small(&y["page"])]);
            }
        }
        parts += &table(&["Item", "Rating", "Qty", "Notes", "Book / page"], &rows, &["30%", "8%", "6%", "", "11%"]);
    }
    let lsv = rules::lifestyles(ch);
    let in_use = rules::lifestyle_in_use(&lsv);
    for (li, l) in lsv.iter().enumerate().filter(|(_, l)| l["name"].truthy()) {          // every lifestyle (user's request, Dec 2026)
        parts += &format!("<p><b>Lifestyle:</b> {}{}, {} month(s) prepaid{}</p>", escv(&l["name"]),
                          if l["location"].truthy() { format!(" ({})", escv(&l["location"])) } else { String::new() }, num(&n(&l["months"])),
                          if li == in_use && lsv.len() > 1 { " (in use)" } else { "" });
    }
    // magic
    let mt = ch["magic_type"].s();
    if r["spells"].len() > 0 || r["powers"].len() > 0 || r["forms"].len() > 0 || !(mt.is_empty() || mt == "Mundane") {
        parts += "<h2>Magic &amp; resonance</h2>";
        let mut info = vec![];
        if ch["magic"]["tradition"].truthy() { info.push(format!("<b>Tradition:</b> {} · <b>Drain pool</b> {}", escv(&ch["magic"]["tradition"]), num(&r["drain_pool"]))); }
        if !r["fading_pool"].is_none() { info.push(format!("<b>Fading pool</b> {}", num(&r["fading_pool"]))); }
        if ch["magic"]["mentor"].truthy() {
            let side = if ch["magic"]["mentor_side"].truthy() { format!(" ({} advantage)", escv(&ch["magic"]["mentor_side"]).to_lowercase()) } else { String::new() };
            info.push(format!("<b>Mentor spirit:</b> {}{side}", escv(&ch["magic"]["mentor"])));
            // what it gives that applies, and the drawback's test (user's request, Dec 2026)
            let gifts: Vec<String> = rules::mentor_gifts(ch).into_iter().map(|g| esc(&g.text)).collect();
            if !gifts.is_empty() { info.push(gifts.join("; ")); }
            if r["mentor_status"].s() == "OK" {
                if let Some((a, b, th)) = rules::mentor_drawback_test(ch["magic"]["mentor"].s()) {
                    let fin = ch["career"]["finished"].truthy();
                    let av = |x: &str| if fin { r["career"]["attrs"][x]["augmented"].int() } else { r["attrs"][x]["augmented"].int() };
                    info.push(format!("<b>Drawback test</b> {a} + {b}{} {} dice", if th.is_empty() { String::new() } else { format!(" ({th})") }, av(&a) + av(&b)));
                }
            }
        }
        if !info.is_empty() { parts += &format!("<p>{}</p>", info.join(" · ")); }
        let gv = |x: &V, k: &str| escv(&x.get_or(k, V::from("")));
        if r["spells"].len() > 0 {
            let rows: Vec<Vec<String>> = r["spells"].l().iter().map(|s| vec![format!("<b>{}</b>", escv(&s["name"])), gv(s, "category"), gv(s, "type"), gv(s, "range"),
                                                                             gv(s, "duration"), gv(s, "drain"), gv(s, "damage")]).collect();
            parts += &table(&["Spell", "Category", "Type", "Range", "Duration", "Drain", "Damage"], &rows, &[]);
        }
        if r["formulas"].len() > 0 {
            let rows: Vec<Vec<String>> = r["formulas"].l().iter().map(|s| vec![format!("<b>{}</b>", escv(&s["name"])), gv(s, "category"), gv(s, "type"), gv(s, "drain")]).collect();
            parts += &table(&["Alchemical formula", "Category", "Type", "Drain"], &rows, &[]);
        }
        let preps = ch["magic"]["preparations"].l();
        if !preps.is_empty() {
            let rows: Vec<Vec<String>> = preps.iter().map(|p| vec![format!("<b>{}</b>", escv(&p["spell"])), num(&n(&p["potency"])), escv(&p["trigger"]), escv(&p["notes"])]).collect();
            parts += &table(&["Preparation", "Potency", "Trigger", "Notes"], &rows, &[]);
        }
        let spirits = ch["magic"]["spirits"].l();
        if !spirits.is_empty() {
            let rows: Vec<Vec<String>> = spirits.iter().map(|x| vec![format!("<b>{}</b>{}", escv(&x["type"]), if x["bound"].truthy() { " (bound)" } else { "" }), num(&n(&x["force"])),
                num(&n(&x["services"])), small(&V::from({
                    let f = n(&x["force"]).int();
                    let chosen: Vec<String> = x["optional"].l().iter().map(|c| c.py()).take(crate::gui::spirits::optional_count(f)).collect();
                    let mut t = vec![crate::gui::spirits::spirit_stats(x["type"].s(), f)];
                    t.extend(crate::gui::spirits::spirit_lines(x["type"].s(), f, &chosen));
                    t.join(" · ")
                }))]).collect();
            parts += &table(&["Spirit", "Force", "Services", "Stats"], &rows, &["16%", "8%", "9%", ""]);
        }
        let sprites = ch["magic"]["sprites"].l();
        if !sprites.is_empty() {
            let rows: Vec<Vec<String>> = sprites.iter().map(|x| vec![format!("<b>{}</b>{}", escv(&x["type"]), if x["registered"].truthy() { " (registered)" } else { "" }), num(&n(&x["level"])),
                num(&n(&x["tasks"])), small(&V::from(crate::gui::spirits::sprite_stats(x["type"].s(), n(&x["level"]).int())))]).collect();
            parts += &table(&["Sprite", "Level", "Tasks", "Stats"], &rows, &["16%", "8%", "9%", ""]);
        }
        if r["metamagics"].len() > 0 {
            let rows: Vec<Vec<String>> = r["metamagics"].l().iter().map(|m| vec![format!("<b>{}</b>", escv(&m["name"])), escv(&m["src"])]).collect();
            parts += &table(&[if mt == "Technomancer" { "Echo" } else { "Metamagic" }, "Book / page"], &rows, &[]);
        }
        if r["powers"].len() > 0 {
            let rows: Vec<Vec<String>> = r["powers"].l().iter().map(|p| vec![format!("<b>{}</b>", escv(&p["name"])), escv(&p["detail"]),
                if p["level"].truthy() { num(&p["level"]) } else { String::new() }, num(&p["pp"])]).collect();
            parts += &table(&["Adept power", "Detail", "Level", "PP"], &rows, &[]);
            // what they give in a situation (user's request, Jan 2027)
            let sits = rules::situational_powers(ch, r);
            if !sits.is_empty() {
                let rows: Vec<Vec<String>> = sits.iter().map(|x| vec![format!("<b>{}</b>", esc(&x.power)), esc(&x.short)]).collect();
                parts += &table(&["Situational power", "What it gives (not in the pools)"], &rows, &[]);
            }
        }
        if r["forms"].len() > 0 {
            let rows: Vec<Vec<String>> = r["forms"].l().iter().map(|f| vec![format!("<b>{}</b>", escv(&f["name"])), gv(f, "fade"), gv(f, "duration")]).collect();
            parts += &table(&["Complex form", "Fade", "Duration"], &rows, &[]);
        }
    }
    if r["martial_arts"].len() > 0 {
        parts += "<h2>Martial arts</h2>";
        let rows: Vec<Vec<String>> = r["martial_arts"].l().iter().map(|m| vec![format!("<b>{}</b>", escv(&m["style"])), escv(&m["signature"]), escv(&m.get_or("names", V::from("")))]).collect();
        parts += &table(&["Style", "Signature technique", "Other techniques"], &rows, &[]);
    }
    if ch["notes"].truthy() { parts += &format!("<h2>Notes</h2><p>{}</p>", escv(&ch["notes"]).replace('\n', "<br>")); }
    if !r["legal"].truthy() && !fin {
        let bad: Vec<String> = r["checks"].l().iter().filter(|x| x[1].s() != "OK").map(|x| format!("{}: {}", escv(&x[0]), escv(&x[1]))).collect();
        parts += &format!("<h2>Open issues</h2><p class='bad'>{}</p>", bad.join("<br>"));
    }
    parts += &format!("<p class='small'>Shadowrun 6E Character Builder {version}</p>");
    parts + "</body></html>"
}
