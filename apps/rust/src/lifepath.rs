//! Life Path character creation (Sixth World Companion p.31-48; user's request, Dec 2026). App only: the spreadsheet doesn't do it.
//!
//! The modules give the starting ratings: `compute()` uses `lifepath(ch)`'s attributes and skills as each row's base (attribute, skill
//! and adjustment points aren't used; creation Karma raises them as with the other methods), its nuyen as the resources and its
//! knowledge picks instead of Logic. Qualities stay on the Qualities page (a module slot records which one it gave), knowledge skills on
//! the Skills page. Contacts carry types; `contact_flow()` checks the module points could have paid for them (the rest is Karma, 1 per
//! rating point, only up to Charisma).
//!
//! Character field `lifepath` = {nationality, born_q: [..], grow_skills: [4], grow_area, grow_q: [..], coming_skill, coming_attr,
//! coming_attr2, coming_contact, coming_q: [..], modules: [{name, picks: [[..] per choice], quality, flavor}]}
use crate::d;
use crate::rules::{data, n};
use crate::value::V;

pub const METHOD: &str = "Life Path";
pub const ATTRS8: [&str; 8] = ["Body", "Agility", "Reaction", "Strength", "Willpower", "Logic", "Intuition", "Charisma"];
pub const PHYSICAL: [&str; 4] = ["Body", "Agility", "Reaction", "Strength"];
pub const MENTAL: [&str; 4] = ["Willpower", "Logic", "Intuition", "Charisma"];
/// what the Coming of Age's best attribute gains (p.32)
pub const COMING_BONUS: i64 = 5;

pub fn is_lp(ch: &V) -> bool { ch["method"].s() == METHOD }
pub fn lp_data() -> &'static V { &data().data["lifepath"] }
pub fn module(name: &str) -> Option<&'static V> { lp_data()["modules"].l().iter().find(|m| m["name"].s() == name) }
pub fn contact_types() -> Vec<String> { lp_data()["contact_types"].l().iter().map(|x| x.py()).collect() }
pub fn growing_skills() -> Vec<String> { lp_data()["growing_skills"].l().iter().map(|x| x.py()).collect() }
/// Born This Way's nationality suggestions: (nation, its main language)
pub fn nationalities() -> Vec<(String, String)> { lp_data()["nationalities"].l().iter().map(|x| (x[0].py(), x[1].py())).collect() }
/// Growing Up's area suggestions
/// (area, the nation it lies in); an older data file with plain names gives a blank nation
pub fn home_areas() -> Vec<(String, String)> { lp_data()["home_areas"].l().iter().map(|x| if x.is_list() { (x[0].py(), x[1].py()) } else { (x.py(), String::new()) }).collect() }
pub fn adult_count() -> usize { lp_data()["adult_modules"].int().max(1) as usize }

fn magician(t: &str) -> bool { matches!(t, "Full Magician" | "Aspected Magician" | "Mystic Adept") }
fn awakened(t: &str) -> bool { magician(t) || t == "Adept" }

/// a module's restriction met by the Magic / Resonance type
pub fn req_ok(req: &str, mtype: &str) -> bool {
    match req { "adept" => matches!(mtype, "Adept" | "Mystic Adept"), "awakened" => awakened(mtype), "emerged" => mtype == "Technomancer", _ => true }
}
pub fn req_label(req: &str) -> &'static str {
    match req { "adept" => "Adepts only", "awakened" => "Awakened only", "emerged" => "Emerged only", _ => "" }
}

/// the drain attribute besides Willpower (Logic for a "(Logic)" tradition, else Charisma)
fn drain_attr(ch: &V) -> &'static str { if ch["magic"]["tradition"].s().contains("(Logic)") { "Logic" } else { "Charisma" } }

/// what an option token stands for: the values a pick may take (attribute / skill names, or "NUYEN")
pub fn option_values(ch: &V, opt: &str) -> Vec<String> {
    let mtype = ch["magic_type"].s();
    let skills: Vec<String> = data().skills.l().iter().map(|s| s["name"].py()).collect();
    let mut all_attr: Vec<String> = ATTRS8.iter().map(|x| x.to_string()).collect();
    all_attr.push("Edge".into());
    if awakened(mtype) { all_attr.push("Magic".into()); }
    if mtype == "Technomancer" { all_attr.push("Resonance".into()); }
    let out: Vec<String> = match opt {
        "*skill" => skills,
        "*attribute" => all_attr,
        "*physical" => PHYSICAL.iter().map(|x| x.to_string()).collect(),
        "*mental" => MENTAL.iter().map(|x| x.to_string()).collect(),
        "*drain" => vec![drain_attr(ch).to_string()],
        o => vec![o.to_string()],
    };
    out.into_iter().filter(|v| value_ok(ch, v).is_none()).collect()
}

/// why a picked value can't be had by this character (None = fine): Magic needs the Awakened, Resonance the Emerged, the Magic /
/// Resonance skills their type (Core p.93-97)
pub fn value_ok(ch: &V, v: &str) -> Option<String> {
    let mtype = ch["magic_type"].s();
    match v {
        "Magic" if !awakened(mtype) => return Some("Magic needs the Awakened".into()),
        "Resonance" if mtype != "Technomancer" => return Some("Resonance needs a technomancer".into()),
        _ => {}
    }
    if let Some(s) = data().skills.l().iter().find(|s| s["name"].s() == v) {
        match s["req"].s() {
            "MAG" if !magician(mtype) => return Some(format!("{v} needs a magician")),
            "AST" if !awakened(mtype) => return Some(format!("{v} needs the Awakened")),
            "RES" if mtype != "Technomancer" => return Some(format!("{v} needs a technomancer")),
            _ => {}
        }
    }
    None
}

pub fn pick_label(v: &str, amt: i64) -> String { if v == "NUYEN" { "+25,000¥".into() } else { format!("+{amt} {v}") } }

/// a choice's options as the book lists them ("+1 to Agility, Body or Reaction")
pub fn choice_label(c: &V) -> String {
    let amt = c[1].int();
    let names: Vec<String> = c[2].l().iter().map(|o| match o.s() {
        "*skill" => "any skill".into(), "*attribute" => "any attribute".into(), "*physical" => "any physical attribute".into(),
        "*mental" => "any mental attribute".into(), "*drain" => "your other drain attribute".into(), "NUYEN" => "25,000¥".into(), x => x.to_string() }).collect();
    let cnt = c[0].int();
    format!("{}+{amt} to {}", if cnt > 1 { format!("{cnt} different: ") } else { String::new() }, names.join(", "))
}

/// Life Path results: starting attributes and skills, nuyen, knowledge picks, contact point sources, the slots' statuses, problems
pub fn lifepath(ch: &V) -> V {
    let dt = data();
    let lp = &ch["lifepath"];
    let mtype = ch["magic_type"].py();
    let meta = dt.metatype.get(ch["metatype"].s()).clone();
    let mmax = |a: &str| -> i64 { if meta.is_none() { 6 } else { n(&meta[a]).int() } };
    let mut problems: Vec<String> = vec![];
    // Born This Way (p.32): 1, or 2 where the metatype's maximum is above 6; Magic / Resonance by type; Edge +1 if neither
    let mut attrs = V::dict();
    for a in ATTRS8.iter().chain(["Edge"].iter()) { attrs.set(a, if mmax(a) > 6 { 2 } else { 1 }); }
    let mag = match mtype.as_str() { "Full Magician" | "Mystic Adept" | "Adept" | "Technomancer" => 1, "Aspected Magician" => 2, _ => 0 };
    attrs.set("Magic/Resonance", mag);
    if mtype == "Mundane" { attrs.set("Edge", attrs["Edge"].int() + 1); }
    if mtype.is_empty() { problems.push("Born This Way: choose Mundane, Awakened or Emerged (the Magic / Resonance type)".into()); }
    if meta.is_none() { problems.push("Born This Way: choose a metatype".into()); }
    let add_attr = |attrs: &mut V, a: &str, amt: i64| {
        let k = if a == "Magic" || a == "Resonance" { "Magic/Resonance" } else { a };
        if attrs.has(k) { let v = attrs[k].int() + amt; attrs.set(k, v); }
    };
    // what raised each attribute / skill (user's request, Dec 2026: every pick taking one past its maximum is flagged): name ->
    // [{slot, choice, pick}] for module picks, [{opening}] for Coming of Age's second attribute
    let mut contrib = V::dict();
    let note = |contrib: &mut V, k: &str, e: V| {
        let k = if k == "Magic" || k == "Resonance" { "Magic/Resonance" } else { k };
        if !contrib.has(k) { contrib.set(k, V::list()); }
        contrib[k].push(e);
    };
    let mut skills = V::dict();
    let add_skill = |skills: &mut V, s: &str, amt: i64| { let v = skills.get_or(s, V::Int(0)).int() + amt; skills.set(s, v); };
    let mut nuyen: i64 = lp_data()["coming_nuyen"].int();
    let mut know: i64 = 0;
    let mut sources: Vec<V> = vec![];
    // Growing Up (p.32): four of the listed skills at rank 2, the [Area] Knowledge of where you grew up
    let grow: Vec<String> = lp["grow_skills"].l().iter().map(|x| x.py()).filter(|x| !x.is_empty()).collect();
    let gs = growing_skills();
    if grow.len() != 4 || grow.iter().any(|s| !gs.contains(s)) || (1..grow.len()).any(|i| grow[..i].contains(&grow[i])) {
        problems.push("Growing Up: choose four different skills from the list".into());
    }
    for s in &grow { if gs.contains(s) { skills.set(s, 2); } }
    know += 1;          // [Area] Knowledge
    // Coming of Age (p.32): a skill at rank 4 (6 if it was one of Growing Up's), the best attribute +5 (set to its maximum if that's
    // lower, and another attribute +1), 25,000¥, one contact of any type with 4 points
    let cs = lp["coming_skill"].py();
    if cs.is_empty() { problems.push("Coming of Age: choose your strongest skill".into()); }
    else if let Some(e) = value_ok(ch, &cs) { problems.push(format!("Coming of Age: {e}")); }
    else { skills.set(&cs, if grow.contains(&cs) { 6 } else { 4 }); }
    let ca = lp["coming_attr"].py();
    if !ATTRS8.contains(&ca.as_str()) { problems.push("Coming of Age: choose your best attribute (not Edge, Magic or Resonance)".into()); }
    else {
        let base = attrs[ca.as_str()].int();
        if base + COMING_BONUS > mmax(&ca) {
            attrs.set(&ca, mmax(&ca));
            let c2 = lp["coming_attr2"].py();
            if !ATTRS8.contains(&c2.as_str()) || c2 == ca { problems.push(format!("Coming of Age: {ca}'s maximum is {}: choose another attribute for +1", mmax(&ca))); }
            else { add_attr(&mut attrs, &c2, 1); note(&mut contrib, &c2, d! {"opening" => "Coming of Age"}); }
        } else { attrs.set(&ca, base + COMING_BONUS); }
    }
    sources.push(d! {"module" => "Coming of Age", "points" => lp_data()["coming_contact"].clone(), "types" => crate::l!["Any"], "event" => false,
                     "only" => lp["coming_contact"].clone()});
    // the opening modules' qualities (p.32): Born This Way one or two, one positive and one negative if two; Growing Up none, one or
    // two ("may also choose"), one of each if two; Coming of Age one or two, positive or negative (no pairing rule there: our reading)
    let pos_names: Vec<String> = ch["positive"].l().iter().map(|q| q["name"].py()).collect();
    let neg_names: Vec<String> = ch["negative"].l().iter().map(|q| q["name"].py()).collect();
    let kind_of = |q: &str| -> &str { if pos_names.iter().any(|x| x == q) { "pos" } else if neg_names.iter().any(|x| x == q) { "neg" } else { "" } };
    for (key, label) in [("born_q", "Born This Way"), ("grow_q", "Growing Up"), ("coming_q", "Coming of Age")] {
        let qs: Vec<String> = lp[key].l().iter().map(|x| x.py()).filter(|x| !x.is_empty()).collect();
        let pair = key != "coming_q";
        if qs.is_empty() { if key != "grow_q" { problems.push(format!("{label}: choose one or two qualities (add them on the Qualities page)")); } }
        else if qs.iter().any(|q| kind_of(q).is_empty()) { problems.push(format!("{label}: a quality that isn't on the Qualities page")); }
        else if qs.len() > 2 { problems.push(format!("{label}: at most two qualities")); }
        else if pair && qs.len() == 2 && kind_of(&qs[0]) == kind_of(&qs[1]) { problems.push(format!("{label}: two qualities must be one positive and one negative")); }
    }
    // the adult modules (p.32): exactly eight, one may be taken twice
    let mods = lp["modules"].l();
    let mut slots: Vec<V> = vec![];
    for (i, m) in mods.iter().enumerate() {
        let nm = m["name"].py();
        let mut st = String::new();
        let mut slot_nuyen = 0;
        let Some(md) = module(&nm) else {
            slots.push(d! {"name" => nm.as_str(), "status" => if nm.is_empty() { "Choose a module" } else { "Not in list" }, "nuyen" => 0});
            { problems.push(format!("Module {}: {}", i + 1, if nm.is_empty() { "choose a module" } else { "not in list" })); }
            continue;
        };
        let times = mods.iter().filter(|x| x["name"].s() == nm).count();
        let twice = { let mut seen: Vec<&str> = vec![]; let mut d_ = 0; for x in mods { if mods.iter().filter(|y| y["name"].s() == x["name"].s()).count() > 1 && !seen.contains(&x["name"].s()) { seen.push(x["name"].s()); d_ += 1; } } d_ };
        if !req_ok(md["req"].s(), &mtype) { st = req_label(md["req"].s()).to_string(); }
        else if times > 2 { st = "Taken more than twice".into(); }
        else if times == 2 && twice > 1 { st = "Only one module may be taken twice".into(); }
        // the choices
        for (k, c) in md["choose"].l().iter().enumerate() {
            let cnt = c[0].int() as usize;
            let amt = c[1].int();
            let picks: Vec<String> = m["picks"][k].l().iter().map(|x| x.py()).filter(|x| !x.is_empty()).collect();
            let mut allowed: Vec<String> = vec![];
            for o in c[2].l() { for v in option_values(ch, o.s()) { if !allowed.contains(&v) { allowed.push(v); } } }
            if picks.len() < cnt { if st.is_empty() { st = format!("Choose {}", choice_label(c)); } }
            else if picks.iter().any(|p| !allowed.contains(p)) { if st.is_empty() { let bad = picks.iter().find(|p| !allowed.contains(p)).unwrap(); st = value_ok(ch, bad).unwrap_or(format!("{bad} isn't one of the choices")); } }
            else if (1..picks.len()).any(|j| picks[..j].contains(&picks[j])) { if st.is_empty() { st = "Each pick must be different".into(); } }
            for (j, p) in picks.iter().take(cnt).enumerate() {
                if !allowed.contains(p) { continue; }
                if p != "NUYEN" { note(&mut contrib, p, d! {"slot" => i, "choice" => k, "pick" => j}); }
                if p == "NUYEN" { slot_nuyen += 25000; }
                else if ATTRS8.contains(&p.as_str()) || p == "Edge" || p == "Magic" || p == "Resonance" { add_attr(&mut attrs, p, amt); }
                else { add_skill(&mut skills, p, amt); }
            }
        }
        // the quality an event gives (p.32): must / may, positive / negative
        let q = m["quality"].py();
        let qual = md["qual"].py();
        if st.is_empty() && !qual.is_empty() && qual != "obsession" && qual != "None" {
            let (must, want) = qual.split_once(':').unwrap_or(("may", "either"));
            let kd = if q.is_empty() { "" } else { kind_of(&q) };
            if q.is_empty() && must == "must" { st = format!("Take a {} quality", if want == "neg" { "negative" } else { "positive or negative" }); }
            else if !q.is_empty() && kd.is_empty() { st = "Its quality isn't on the Qualities page".into(); }
            else if !q.is_empty() && want != "either" && kd != want { st = format!("Its quality must be {}", if want == "neg" { "negative" } else { "positive" }); }
        } else if st.is_empty() && !q.is_empty() && (qual.is_empty() || qual == "None") { st = "This module gives no quality".into(); }
        slot_nuyen += n(&md["nuyen"]).int();
        nuyen += slot_nuyen;
        know += n(&md["know"]).int();
        if n(&md["cp"]) > 0 {
            sources.push(d! {"module" => nm.as_str(), "slot" => i + 1, "points" => md["cp"].clone(), "types" => if md["kind"].s() == "event" { crate::l!["Any"] } else { md["ctypes"].clone() },
                             "event" => md["kind"].s() == "event", "only" => ""});
        }
        if !st.is_empty() { problems.push(format!("Module {} ({nm}): {st}", i + 1)); }
        slots.push(d! {"name" => nm.as_str(), "status" => if st.is_empty() { "OK".to_string() } else { st }, "nuyen" => slot_nuyen});
    }
    let want = adult_count();
    if mods.len() != want { problems.push(format!("Choose {want} adult modules ({} so far)", mods.len())); }
    // Magic / Resonance no higher than 6 (p.31) and every other maximum: rules::compute checks them with the maxima (flag_over)
    d! {"attrs" => attrs, "skills" => skills, "contrib" => contrib, "nuyen" => nuyen, "know" => know, "sources" => V::List(sources), "slots" => V::List(slots),
        "problems" => V::List(problems.iter().map(|p| V::from(p.as_str())).collect()),
        "status" => if problems.is_empty() { "OK".to_string() } else { problems[0].clone() }}
}

/// contact points (p.31): each contact costs Connection + Loyalty points (2 buy it at 1 / 1, 1 per rating point after); the points of a
/// module go to contacts sharing one of its types (events: upgrades only, any type; Coming of Age: its one contact, any type); what
/// the points don't cover is Karma, 1 per point, and Karma can't raise a rating above Charisma. A max flow finds how much the points
/// cover. Returns (per contact: (points covered, Karma, problem), unspent points).
/// what the contact points did (user's request, Dec 2026: explain points vs Karma): per contact the points from each source
/// (source index, points), and per source the points used
pub struct FlowUse { pub per_contact: Vec<Vec<(usize, i64)>>, pub per_source: Vec<i64> }

pub fn contact_flow(contacts: &[V], sources: &[V], charisma: i64) -> (Vec<(i64, i64, String)>, i64) {
    let (out, unspent, _) = contact_flow_use(contacts, sources, charisma);
    (out, unspent)
}

pub fn contact_flow_use(contacts: &[V], sources: &[V], charisma: i64) -> (Vec<(i64, i64, String)>, i64, FlowUse) {
    let m = contacts.len();
    let k = sources.len();
    // nodes: 0 = S, 1..=k sources, then each contact's buy and up node, last = T
    let (s, t) = (0, 1 + k + 2 * m);
    let nn = t + 1;
    let mut cap = vec![vec![0i64; nn]; nn];
    let buy = |j: usize| 1 + k + 2 * j;
    let up = |j: usize| 2 + k + 2 * j;
    let types_of = |c: &V| -> Vec<String> { c["types"].l().iter().map(|x| x.py()).filter(|x| !x.is_empty()).collect() };
    let mut need_up = vec![0i64; m];
    let mut must_up = vec![0i64; m];
    for (j, c) in contacts.iter().enumerate() {
        let (con, loy) = (n(&c["connection"]).int().max(0), n(&c["loyalty"]).int().max(0));
        need_up[j] = (con + loy - 2).max(0);
        must_up[j] = ((con - charisma).max(0) + (loy - charisma).max(0)).min(need_up[j]);
    }
    for (i, src) in sources.iter().enumerate() {
        cap[s][1 + i] = n(&src["points"]).int();
        let any = src["types"].l().iter().any(|x| x.s() == "Any");
        let st: Vec<String> = src["types"].l().iter().map(|x| x.py()).collect();
        let only = src["only"].py();
        for (j, c) in contacts.iter().enumerate() {
            if !only.is_empty() && c["name"].py() != only { continue; }
            if !only.is_empty() || any || types_of(c).iter().any(|x| st.contains(x)) {
                if !src["event"].truthy() { cap[1 + i][buy(j)] = 99; }
                cap[1 + i][up(j)] = 99;
            }
        }
    }
    // phase 1: what must come from points (buying each contact, ratings above Charisma); phase 2: the rest, as far as points go
    for j in 0..m { cap[buy(j)][t] = 2; cap[up(j)][t] = must_up[j]; }
    let mut flow = vec![vec![0i64; nn]; nn];
    let augment = |cap: &Vec<Vec<i64>>, flow: &mut Vec<Vec<i64>>| loop {
        let mut prev = vec![usize::MAX; nn];
        prev[s] = s;
        let mut q = std::collections::VecDeque::from([s]);
        while let Some(u) = q.pop_front() {
            for v in 0..nn { if prev[v] == usize::MAX && cap[u][v] - flow[u][v] > 0 { prev[v] = u; q.push_back(v); } }
        }
        if prev[t] == usize::MAX { break; }
        let mut b = i64::MAX; let mut v = t;
        while v != s { let u = prev[v]; b = b.min(cap[u][v] - flow[u][v]); v = u; }
        let mut v = t;
        while v != s { let u = prev[v]; flow[u][v] += b; flow[v][u] -= b; v = u; }
    };
    augment(&cap, &mut flow);
    let buy_ok: Vec<bool> = (0..m).map(|j| flow[buy(j)][t] >= 2).collect();
    let must_ok: Vec<bool> = (0..m).map(|j| flow[up(j)][t] >= must_up[j]).collect();
    for j in 0..m { cap[up(j)][t] = need_up[j]; }
    augment(&cap, &mut flow);
    let supply: i64 = (0..k).map(|i| cap[s][1 + i]).sum();
    let used: i64 = (0..k).map(|i| flow[s][1 + i]).sum();
    let out = (0..m).map(|j| {
        let covered = flow[buy(j)][t] + flow[up(j)][t];
        let karma = need_up[j] - flow[up(j)][t];
        let c = &contacts[j];
        let prob = if types_of(c).is_empty() { "Needs a contact type (Life Path)".to_string() }
            else if !buy_ok[j] { "No contact points of its type left to buy it (2)".into() }
            else if !must_ok[j] { format!("Ratings above Charisma ({charisma}) need contact points, not Karma") }
            else { String::new() };
        (covered, karma, prob)
    }).collect();
    let per_contact = (0..m).map(|j| (0..k).filter_map(|i| { let p = flow[1 + i][buy(j)].max(0) + flow[1 + i][up(j)].max(0); (p > 0).then_some((i, p)) }).collect()).collect();
    let per_source = (0..k).map(|i| flow[s][1 + i]).collect();
    (out, supply - used, FlowUse { per_contact, per_source })
}

/// a source's label: the module and its place ("Ganger (module 1)"; Coming of Age as it is)
pub fn source_label(src: &V) -> String {
    if src["slot"].truthy() { format!("{} (module {})", src["module"].py(), src["slot"].py()) } else { src["module"].py() }
}

/// attributes and skills the modules take past their maximum (user's request, Dec 2026): `over` = [(name, value, max)]; every pick
/// that raised one gets `over` = [[choice, pick, message]] on its slot (and the slot's status, if it had none), and a problem names
/// the modules, so the life path can't be finished until one of them is changed
pub fn flag_over(lpr: &mut V, over: &[(String, i64, i64)]) {
    let mut probs: Vec<String> = lpr["problems"].l().iter().map(|p| p.py()).collect();
    for (nm, val, mx) in over {
        let what = if nm == "Magic/Resonance" { "Magic / Resonance".to_string() } else { nm.clone() };
        let msg = format!("{what} {val}: above its maximum {mx}");
        let mut where_: Vec<String> = vec![];
        for e in lpr["contrib"][nm.as_str()].l().to_vec() {
            if e["opening"].truthy() { where_.push(e["opening"].py()); continue; }
            let i = e["slot"].int() as usize;
            if i >= lpr["slots"].len() { continue; }
            let slot = &mut lpr["slots"][i];
            if !slot.has("over") { slot.set("over", V::list()); }
            slot["over"].push(crate::l![e["choice"].clone(), e["pick"].clone(), msg.as_str()]);
            if slot["status"].s() == "OK" { slot.set("status", msg.as_str()); }
            let lbl = format!("module {} ({})", i + 1, slot["name"].py());
            if !where_.contains(&lbl) { where_.push(lbl); }
        }
        probs.push(format!("{msg}: change one of the picks that raise it ({})", if where_.is_empty() { "none from the modules".to_string() } else { where_.join(", ") }));
    }
    let st = probs.first().cloned().unwrap_or("OK".into());
    lpr.set("problems", V::List(probs.iter().map(|p| V::from(p.as_str())).collect()));
    lpr.set("status", st.as_str());
}
