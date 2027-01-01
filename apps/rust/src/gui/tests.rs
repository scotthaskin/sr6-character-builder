//! Interaction tests: the app driven through its widgets and dialogs, the same way the window does (each widget found by
//! its text, then an edit / click event with its id), without opening a window. cargo test --release
use super::*;
use crate::l;

fn setup() { if !rules::loaded() { rules::load_data_text(include_str!("../../../../shared/sr6data.json")).unwrap(); } }
/// the cells shown now (the top dialog if one is open, else the page)
fn shown(app: &mut App) -> Ui { if app.dialogs.is_empty() { app.page_pass(None) } else { app.dialog_pass(None).unwrap() } }
fn find(app: &mut App, text: &str) -> i32 {
    let ui = shown(app);
    let c = ui.cells().into_iter().find(|c| c.text == text && c.id != 0).cloned();
    c.unwrap_or_else(|| panic!("no widget {text:?}")).id
}
fn find_starts(app: &mut App, text: &str) -> i32 {
    let ui = shown(app);
    let c = ui.cells().into_iter().find(|c| c.text.starts_with(text) && c.id != 0).cloned();
    c.unwrap_or_else(|| panic!("no widget {text:?}")).id
}
fn click(app: &mut App, text: &str) { let id = find(app, text); app.event(Ev::Click(id)); app.view(); }
fn tick(app: &mut App, text: &str) { let id = find_starts(app, text); app.event(Ev::Edit(id, "1".into())); app.view(); }
fn commit(app: &mut App) { app.commit_now(); app.view(); }

#[test]
fn example_is_legal_and_pages_draw() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    assert!(app.r["legal"].truthy());
    for p in 0..PAGES.len() { app.page = p; let ui = app.page_pass(None); assert!(!ui.cells().is_empty(), "page {p} draws"); }
}

#[test]
fn knowledge_row_added_with_button() {
    setup();
    let mut app = App::new(None);
    app.page = 2;
    let n0 = app.ch["knowledge"].len();
    // a picker of the suggestions, with free-form entry (user's request, Dec 2026)
    click(&mut app, "Add knowledge skill…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Picker { .. })));
    // the Show: All / Knowledge / Language switch (user's request, Dec 2026)
    let count = |app: &mut App| shown(app).cells().iter().find_map(|c| c.text.strip_suffix(" shown").and_then(|n| n.parse::<usize>().ok())).unwrap();
    let all = count(&mut app);
    click(&mut app, "Language");
    assert_eq!(count(&mut app), rules::language_suggestions().len());
    click(&mut app, "Knowledge");
    assert_eq!(count(&mut app), all - rules::language_suggestions().len());
    click(&mut app, "All");
    assert_eq!(count(&mut app), all);
    let search = shown(&mut app).cells().iter().find(|c| c.kind == ui::K_EDIT && c.on).unwrap().id;
    app.event(Ev::Edit(search, "Underwater Basket Weaving".into())); app.view();
    click(&mut app, "Add \u{201c}Underwater Basket Weaving\u{201d} as a knowledge skill");
    assert!(app.dialogs.is_empty());
    assert_eq!(app.ch["knowledge"].len(), n0 + 1);
    assert_eq!(app.ch["knowledge"][n0]["name"].s(), "Underwater Basket Weaving");
    assert_eq!(app.ch["knowledge"][n0]["type"].s(), "Knowledge");
    // a language from the list comes in as a Language; typed text "as a language" too
    let lang = rules::language_suggestions()[0].clone();
    pages::picked(&mut app, PickFor::Knowledge, vec![lang.clone()]);
    assert_eq!(app.ch["knowledge"][n0 + 1]["type"].s(), "Language");
    pages::picked_custom(&mut app, PickFor::Knowledge, 1, "Or'zet".into());
    assert_eq!(app.ch["knowledge"][n0 + 2]["type"].s(), "Language");
    // the row's name box still takes any text
    app.after_change();
    let ui = app.page_pass(None);
    let id = ui.cells().iter().filter(|c| c.kind == ui::K_COMBO && c.on).find(|c| c.value == "Underwater Basket Weaving").unwrap().id;
    app.event(Ev::Edit(id, "Sperethiel".into()));
    assert_eq!(app.ch["knowledge"][n0]["name"].s(), "Sperethiel");
    // the books' other knowledge skills are suggested (Small Unit Tactics, Firing Squad p.86)
    assert!(rules::knowledge_suggestions().iter().any(|k| k == "Small Unit Tactics"));
    // any name typed beside the button, without the picker
    let n1 = app.ch["knowledge"].len();
    let ui = app.page_pass(None);
    let id = ui.cells().iter().find(|c| c.kind == ui::K_EDIT && c.text == "e.g. Seattle Gangs").map(|c| c.id).unwrap();
    app.event(Ev::Edit(id, "Ghoul Hangouts".into()));
    app.after_change(); app.page_pass(None);
    click(&mut app, "Add as knowledge");
    assert_eq!(app.ch["knowledge"].len(), n1 + 1);
    assert_eq!(app.ch["knowledge"][n1]["name"].s(), "Ghoul Hangouts");
    assert_eq!(app.ch["knowledge"][n1]["type"].s(), "Knowledge");
    assert!(app.st.kn_new.is_empty());
}

#[test]
fn number_box_arrows_and_typing() {
    setup();
    let mut app = App::new(None);
    app.page = 4;
    // the Add contact dialog: name and role needed
    click(&mut app, "Add contact…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Contact { .. })));
    let add = find(&mut app, "Add");
    assert!(!shown(&mut app).cells().iter().find(|c| c.id == add).unwrap().enabled, "Add needs a name and a role");
    let edits: Vec<i32> = shown(&mut app).cells().iter().filter(|c| (c.kind == ui::K_EDIT || c.kind == ui::K_COMBO) && c.on).map(|c| c.id).collect();
    app.event(Ev::Edit(edits[0], "Jimmy".into())); app.view();
    app.event(Ev::Edit(edits[1], "Fixer".into())); app.view();
    click(&mut app, "Add");
    assert!(app.dialogs.is_empty());
    assert_eq!(app.ch["contacts"][0]["name"].s(), "Jimmy");
    assert_eq!(app.ch["contacts"][0]["role"].s(), "Fixer");
    let ui = app.page_pass(None);
    let id = ui.cells().iter().find(|c| c.kind == ui::K_SPIN).unwrap().id;          // the first contact's Connection
    app.event(Ev::Edit(id, "▴".into()));
    assert_eq!(app.ch["contacts"][0]["connection"].int(), 2);
    app.event(Ev::Edit(id, "5".into()));
    assert_eq!(app.ch["contacts"][0]["connection"].int(), 5);
    app.event(Ev::Edit(id, "▾".into()));
    assert_eq!(app.ch["contacts"][0]["connection"].int(), 4);
}

#[test]
fn finish_creation_then_career_spending() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 9;
    // finish creation through the dialog: needs the "can't be undone" box
    tick(&mut app, "Creation finished");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Finish { .. })));
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    assert!(app.career(), "creation finished");
    assert!(!app.ch["career"]["carry_karma"].blank(), "carry-over frozen");
    commit(&mut app);
    // earn Karma, then raise an attribute: the spending question appears; No puts it back, Yes keeps it
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "run", "earned" => 100, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.after_change();
    commit(&mut app);
    let k0 = app.r["career"]["karma"]["available"].clone();
    let body = app.r["career"]["attrs"]["Body"]["current"].int();
    app.log_raise("Attribute", "Body", V::Int(body + 1), "test", "");
    app.after_change();
    commit(&mut app);
    assert!(matches!(app.dialogs.last(), Some(Dlg::Ask { title, .. }) if title == "Spend Karma / nuyen?"));
    click(&mut app, "No");
    assert_eq!(app.r["career"]["karma"]["available"], k0, "No puts it back");
    app.log_raise("Attribute", "Body", V::Int(body + 1), "test", "");
    app.after_change();
    commit(&mut app);
    click(&mut app, "Yes");
    let cost = (body + 1) * 5;
    assert_eq!(app.r["career"]["karma"]["available"], &k0 - cost, "Yes spends 5 x the new rating");
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body + 1);
    // undo goes back to before the raise; redo forward again
    app.menu("undo");
    assert_eq!(app.r["career"]["karma"]["available"], k0, "undo");
    app.menu("redo");
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body + 1, "redo");
    // raising through the Attributes page's box logs it too
    app.page = 1;
    let ui = app.page_pass(None);
    let id = ui.cells().iter().filter(|c| c.kind == ui::K_SPIN && c.enabled && c.num == body + 1).next().unwrap().id;
    app.event(Ev::Edit(id, "▴".into()));
    commit(&mut app);
    click(&mut app, "Yes");
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body + 2, "raised on the page");
    // can't go below zero: an unaffordable change is refused and put back
    let avail = app.r["career"]["karma"]["available"].int();
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "x", "earned" => "", "type" => "Other", "what" => "", "from" => "", "to" => "", "override" => avail + 50});
    app.after_change();
    commit(&mut app);
    assert!(matches!(app.dialogs.last(), Some(Dlg::Message { title, .. }) if title == "Can't afford this"));
    click(&mut app, "OK");
    assert_eq!(app.r["career"]["karma"]["available"].int(), avail, "refused");
    // Work for the Man: 1 Karma -> 2,000¥, no second question
    app.page = 9;
    let (k1, n1) = (app.r["career"]["karma"]["available"].clone(), app.r["career"]["nuyen"]["balance"].clone());
    click(&mut app, "Work for the Man / Work for the People…");
    click(&mut app, "Do it");
    commit(&mut app);
    assert!(app.dialogs.is_empty(), "the dialog was the confirmation");
    assert_eq!(app.r["career"]["karma"]["available"], &k1 - 1);
    assert_eq!(app.r["career"]["nuyen"]["balance"], &n1 + 2000);
}

#[test]
fn picker_adds_a_quality() {
    setup();
    let mut app = App::new(None);
    app.page = 3;
    click(&mut app, "Add positive quality…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Picker { .. })));
    let ui = app.dialog_pass(None).unwrap();
    let search = ui.cells().iter().find(|c| c.kind == ui::K_EDIT).unwrap().id;
    app.event(Ev::Edit(search, "Analytical Mind".into()));
    let ui = app.dialog_pass(None).unwrap();
    let k = ui.lists[1].iter().position(|r| r.cols[0] == "Analytical Mind").expect("listed");
    app.event(Ev::ListDbl(1, k as i32));          // double click adds it
    assert!(app.dialogs.is_empty());
    assert!(app.ch["positive"].l().iter().any(|q| q["name"].s() == "Analytical Mind"));
}

#[test]
fn gear_catalog_opens_and_adds() {
    setup();
    let mut app = App::new(None);
    app.page = 6;
    let ui = app.page_pass(None);
    let k = ui.lists[0].iter().position(|r| r.cols[0] == "Armor").unwrap();
    app.event(Ev::List(0, k as i32, false));          // open the Armor tab
    let ui = app.page_pass(None);
    let area = ui.lists[0].iter().position(|r| r.level == 1).unwrap();
    app.event(Ev::List(0, area as i32, false));          // and its first area
    let ui = app.page_pass(None);
    let item = ui.lists[0].iter().position(|r| r.level == 2).unwrap();
    let name = ui.lists[0][item].cols[0].clone();
    app.event(Ev::ListDbl(0, item as i32));
    assert_eq!(app.ch["gear"].last()["name"].s(), name);
}

#[test]
fn save_and_reopen() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    let dir = std::env::temp_dir().join(format!("sr6rust{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("razor.sr6").to_string_lossy().to_string();
    app.path = Some(p.clone());
    assert!(app.save());
    let snap = snapshot(&app.ch);
    let b = App::new(Some(p));
    assert_eq!(snapshot(&b.ch), snap);
    assert_eq!(b.r["checks"], app.r["checks"]);
}

#[test]
fn saved_by_name_and_id() {
    // a save gives every catalog reference its id; opening finds the item by id, else by name, else by an old name
    setup();
    let mut ch = rules::example_character();
    let gun = ch["gear"].l().iter().find(|g| g["name"].s() == "Ares Predator VI").map(|g| g["name"].py()).unwrap_or_else(|| ch["gear"].at(0)["name"].py());
    let gun_id = rules::catalog_id("gear", &gun).expect("example gear has an id");
    ch["magic"].set("spells", l!["Stunbolt"]);
    let saved = rules::with_ids(&ch);
    assert!(saved["gear"].l().iter().all(|g| g["id"].is_str() && g["id"].s().len() == 36), "every gear row saved with its UUID");
    assert!(saved["positive"].l().iter().chain(saved["negative"].l()).all(|q| q["id"].is_str()));
    assert_eq!(saved["magic"]["spell_ids"].at(0).s(), rules::catalog_id("spells", "Stunbolt").unwrap());
    // opening: ids dropped, names unchanged
    let mut back = saved.clone();
    rules::resolve_ids(&mut back);
    assert_eq!(crate::gui::snapshot(&back), crate::gui::snapshot(&ch));
    // a name the data no longer has, but its id: found by the id
    let mut f = saved.clone();
    let i = f["gear"].l().iter().position(|g| g["name"].s() == gun).unwrap();
    f["gear"].lm()[i].set("name", "Some name from an older version");
    rules::resolve_ids(&mut f);
    assert_eq!(f["gear"].at(i)["name"].s(), gun);
    assert!(!f["gear"].at(i).has("id"));
    let _ = gun_id;
    // a file from before ids, holding renamed and merged items: found by their old names; an accessory follows its host
    let mut old = rules::new_character();
    old["gear"].push(d! {"name" => "Taser/Stun Gun", "rating" => 0, "qty" => 1});
    old["gear"].push(d! {"name" => "Gladius 998TI", "rating" => 0, "qty" => 1});
    old["gear"].push(d! {"name" => "Laser sight", "rating" => 0, "qty" => 1, "contents" => "Taser/Stun Gun"});
    rules::resolve_ids(&mut old);
    assert_eq!(old["gear"].at(0)["name"].s(), "Horizon-Flynn Defense-Com Taser/Stun Gun");
    assert_eq!(old["gear"].at(1)["name"].s(), "Saab Gladius 998TI");
    assert_eq!(old["gear"].at(2)["contents"].s(), "Horizon-Flynn Defense-Com Taser/Stun Gun");
    // designs: a vehicle design's base and mods, a deck design's case and built-ins
    let mut des = rules::new_character();
    des.set("vehicle_designs", l![d! {"name" => "V", "base" => "Gladius 998TI", "mods" => l![d! {"name" => "Nitro Boost", "rating" => 0, "qty" => 1}]}]);
    des.set("deck_designs", l![d! {"name" => "D", "case" => "Keytar Case", "builtins" => l![d! {"name" => "SHADOW Microdeck Watchman", "rating" => 0}]}]);
    let s2 = rules::with_ids(&des);
    assert!(s2["deck_designs"].at(0)["case_id"].is_str());
    rules::resolve_ids(&mut des);
    assert_eq!(des["vehicle_designs"].at(0)["base"].s(), "Saab Gladius 998TI");
    assert_eq!(des["deck_designs"].at(0)["builtins"].at(0)["name"].s(), "Microdeck Watchman");
    // a name nobody knows stays as it was
    let mut odd = rules::new_character();
    odd["gear"].push(d! {"name" => "Homebrew gizmo", "rating" => 0, "qty" => 1});
    assert!(rules::with_ids(&odd)["gear"].at(0).get("id").is_none());
    rules::resolve_ids(&mut odd);
    assert_eq!(odd["gear"].at(0)["name"].s(), "Homebrew gizmo");
}

#[test]
fn sheet_pdf_is_a_pdf() {
    setup();
    let ch = rules::example_character();
    let r = rules::compute(&ch);
    let html = crate::sheet::html_sheet(&ch, &r, "test");
    let pdf = crate::pdf::sheet_pdf(&html, "Razor", "test");
    assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n") && pdf.len() > 20000);
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("(Razor)") && text.contains("/Count "), "title and pages");
}

#[test]
fn view_is_json_for_the_front_end() {
    // every page (and an open dialog) turns into the JSON the TypeScript side draws; dropdown options go in one table
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    for p in 0..PAGES.len() {
        app.page = p;
        let shown = app.page_shown(p);          // the example is Mundane: no Magic & Resonance page
        let v = app.view();
        assert_eq!(v["page"], if shown { p } else { 0 });
        assert!(v["blocks"].as_array().is_some_and(|b| !b.is_empty()), "page {p}");
    }
    app.page = 0;
    let v = app.view();
    let metatype = v["opts"].as_array().unwrap().iter().any(|o| o.as_array().unwrap().iter().any(|x| x == "Ork"));
    assert!(metatype, "metatype options in the table");
    app.menu("about");
    assert!(app.view()["dialog"]["title"].is_string());
}

#[test]
fn front_end_events_parse() {
    // the shapes web/src/main.ts sends (type Ev there)
    let p = |s: &str| serde_json::from_str::<Ev>(s).unwrap();
    assert_eq!(p(r#"{"t":"Edit","a":[5,"x"]}"#), Ev::Edit(5, "x".into()));
    assert_eq!(p(r#"{"t":"Click","a":7}"#), Ev::Click(7));
    assert_eq!(p(r#"{"t":"Dbl","a":7}"#), Ev::Dbl(7));
    assert_eq!(p(r#"{"t":"List","a":[0,3,true]}"#), Ev::List(0, 3, true));
    assert_eq!(p(r#"{"t":"ListDbl","a":[1,2]}"#), Ev::ListDbl(1, 2));
}

#[test]
fn capacity_hosts() {
    // Core p.245: ware with a [Capacity] cost sits in a cyberlimb / cybereyes ... (no Essence) and the host can't overfill
    setup();
    let blank = |name: &str, rating: V, contents: &str| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                              "contents" => contents, "label" => "", "in_play" => false};
    let mut ch = rules::example_character();
    let (e, a) = ("Cybereyes 2", "Cyberlimb: Arm (synthetic)");
    ch["gear"] = crate::l![blank(e, V::from(""), ""), blank("Flare compensation", V::from(""), e), blank("Low-light vision (eye)", V::from(""), e),
                    blank(a, V::from(""), ""), blank("Cyberlimb armor", V::Int(3), a), blank("Cyberlimb gyromount", V::from(""), a),
                    blank("Microscopic lenses", V::from(""), "")];
    let r = rules::compute(&ch);
    let g = |i: usize| r["gear"][i].clone();
    assert_eq!((g(0)["cap_used"].int(), g(0)["cap_max"].int()), (3, 4));
    assert_eq!(g(1)["status"].s(), "OK");
    assert_eq!(g(1)["ess"].num(), 0.0, "in the eyes: no Essence");
    // on its own: Essence; with cybereyes it belongs in them (user's ruling, Dec 2026)
    assert!(g(6)["ess"].num() > 0.0 && g(6)["status"].s().starts_with("You have cybereyes"), "{}", g(6)["status"].py());
    assert_eq!((g(3)["cap_used"].int(), g(3)["cap_max"].int()), (11, 8));
    assert_eq!(g(4)["status"].s(), "Not enough Capacity in Cyberlimb: Arm (synthetic) (11 of 8 used)");
    // Bulk modification 4 adds Capacity: 11 of 12 fits
    ch["gear"].push(blank("Bulk modification", V::Int(4), a));
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][3]["cap_max"].int(), 12);
    assert_eq!(r["gear"][4]["status"].s(), "OK");
    // a name that isn't ware with Capacity
    ch["gear"][6]["contents"] = V::from("Katana");
    assert_eq!(rules::compute(&ch)["gear"][6]["status"].s(), "No ware with Capacity named Katana");
}

#[test]
fn picker_sorts_numerically() {
    // clicking the Karma header sorts the quality picker by value (2 < 10), again reverses it
    setup();
    let mut app = App::new(None);
    app.page = 3;
    click(&mut app, "Add positive quality…");
    let karma = |app: &mut App| -> Vec<f64> {
        let ui = app.dialog_pass(None).unwrap();
        ui.lists[1].iter().map(|r| r.cols[1].replace(',', "").parse::<f64>().unwrap_or(f64::NAN)).collect()
    };
    app.event(Ev::List(1, -2, false));          // header 1 = Karma
    let k = karma(&mut app);
    let nums: Vec<f64> = k.iter().copied().filter(|x| !x.is_nan()).collect();
    assert!(nums.len() > 100 && nums.windows(2).all(|w| w[0] <= w[1]), "ascending by value");
    assert!(nums.iter().any(|&x| x >= 10.0) && nums[0] < 10.0, "10 isn't sorted before 2");
    app.event(Ev::List(1, -2, false));
    let nums: Vec<f64> = karma(&mut app).into_iter().filter(|x| !x.is_nan()).collect();
    assert!(nums.windows(2).all(|w| w[0] >= w[1]), "second click: descending");
}

#[test]
fn contacts_must_be_complete() {
    // a contact row needs a name, a role, Connection and Loyalty before creation can be finished
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    assert!(app.r["legal"].truthy());
    let contacts_check = |r: &V| r["checks"].l().iter().find(|c| c[0].s() == "Contacts").unwrap()[1].py();
    for (name, role, con, loy, st) in [("", "Fixer", 2, 2, "Needs a name"), ("Joe", "", 2, 2, "Needs a role"), ("Joe", "Fixer", 0, 2, "Connection and Loyalty at least 1")] {
        let mut ch = app.ch.clone();
        ch["contacts"] = V::list();
        ch["contacts"].push(d! {"name" => name, "role" => role, "connection" => con, "loyalty" => loy});
        let r = rules::compute(&ch);
        assert_eq!(r["contacts"].last()["status"].s(), st);
        assert_eq!(contacts_check(&r), "See Contacts");
        assert!(!r["legal"].truthy(), "can't finish creation");
        assert!(rules::finish_check(&r, 0).0.iter().any(|(t, _)| t == "Contacts"), "blocks finishing");
    }
    let mut ch = app.ch.clone();
    ch["contacts"].push(d! {"name" => "", "role" => "", "connection" => "", "loyalty" => ""});          // an empty row doesn't count
    assert_eq!(contacts_check(&rules::compute(&ch)), "OK");
    // all Charisma x 6 points must be spent (Core p.67): an empty list isn't legal
    let mut ch = app.ch.clone();
    ch["contacts"] = V::list();
    let r = rules::compute(&ch);
    assert_eq!(contacts_check(&r), format!("Unspent 0/{}", r["contact_avail"].py()));
    assert!(!r["legal"].truthy());
}

#[test]
fn knowledge_names_follow_type() {
    // a Knowledge row suggests knowledge skills only, a language row (Language / Specialist / Expert / Native) languages only
    setup();
    let mut app = App::new(None);
    app.page = 2;
    app.ch["knowledge"] = crate::l![d! {"name" => "", "type" => "Knowledge", "notes" => ""}, d! {"name" => "", "type" => "Native Language", "notes" => ""}];
    app.after_change();
    let ui = app.page_pass(None);
    let mut combos: Vec<&ui::Cell> = ui.cells().into_iter().filter(|c| c.kind == ui::K_COMBO && c.on).collect();
    combos.retain(|c| c.opts.iter().any(|o| o == "English" || o == "Arcana"));
    assert_eq!(combos.len(), 2);
    assert!(combos[0].opts.contains(&"Arcana".to_string()) && !combos[0].opts.contains(&"English".to_string()), "knowledge row: no languages");
    assert!(combos[1].opts.contains(&"English".to_string()) && !combos[1].opts.contains(&"Arcana".to_string()), "language row: only languages");
}

#[test]
fn custom_fit_rating() {
    // Rating 2 to the higher of Strength and Agility; 7,000¥ per point of each above 2, counted up to the Rating (Body Shop p.44-45)
    setup();
    let mut ch = rules::example_character();
    let (st, ag) = rules::custom_fit_attrs(&ch, false);
    let (st, ag) = (st.int(), ag.int());
    let mx = st.max(ag);
    assert!(mx > 2);
    let blank = |name: &str, rating: V, contents: &str| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                             "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![blank("Cyberlimb: Arm (obvious)", V::from(""), "Left"), blank(rules::CUSTOM_FIT, V::Int(mx), "Cyberlimb: Arm (obvious)")];
    let r = rules::compute(&ch);
    let cost = |r: i64| 7000 * ((r.min(st) - 2).max(0) + (r.min(ag) - 2).max(0));
    assert_eq!((r["gear"][1]["status"].py(), r["gear"][1]["unit"].num()), ("OK".to_string(), cost(mx) as f64));
    ch["gear"][1]["rating"] = V::Int(2);
    let r = rules::compute(&ch);
    assert_eq!((r["gear"][1]["status"].py(), r["gear"][1]["unit"].num()), ("OK".to_string(), 0.0), "Rating 2: nothing above 2");
    for bad in [1, mx + 1] {
        ch["gear"][1]["rating"] = V::Int(bad);
        assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), format!("Rating 2-{mx} (the higher of Strength and Agility)"));
    }
    // a new row starts at a full fit
    let mut app = App::new(None);
    app.ch = ch.clone();
    app.after_change();
    assert_eq!(super::pages::start_rating_pub(&app, &rules::data().gear[rules::CUSTOM_FIT]).int(), mx);
}

#[test]
fn limbs_have_a_side() {
    // arms and legs: Left or Right instead of a quantity
    setup();
    let mut ch = rules::example_character();
    let limb = |side: &str, qty: V| d! {"name" => "Cyberlimb: Arm (synthetic)", "rating" => "", "qty" => qty, "grade" => "", "capacity" => false,
                                         "contents" => side, "label" => "", "in_play" => false};
    let st = |ch: &V| rules::compute(ch)["gear"].last()["status"].py();
    ch["gear"].push(limb("", V::from("")));
    assert_eq!(st(&ch), "Choose Left or Right");
    *ch["gear"].lm().last_mut().unwrap() = limb("Up", V::from(""));
    assert_eq!(st(&ch), "Left or Right");
    *ch["gear"].lm().last_mut().unwrap() = limb("Left", V::Int(2));
    assert_eq!(st(&ch), "One limb per row (no quantity)");
    *ch["gear"].lm().last_mut().unwrap() = limb("Right", V::from(""));
    assert_eq!(st(&ch), "OK");
    assert!(rules::compute(&ch)["gear"].last()["notes"].s().starts_with("Right side. "));
}

#[test]
fn capacity_items_fit_their_body_part() {
    // Body Shop p.46: eye gear in cybereyes, hand gear in a hand / forearm / arm ...; the host dropdown lists only those
    setup();
    assert!(rules::cap_fits("Flare compensation", "Cybereyes 2") && !rules::cap_fits("Flare compensation", "Cyberlimb: Arm (obvious)"));
    assert!(rules::cap_fits("Hand razors", "Cyberlimb: Forearm (obvious)") && !rules::cap_fits("Hand razors", "Cyberlimb: Leg (obvious)"));
    assert!(rules::cap_fits("Commlink implant", "Cyberlimb: Skull (synthetic)") && !rules::cap_fits("Spider eyes", "Cybereyes 3"));
    let mut app = App::new(None);
    let g = |name: &str, contents: &str| d! {"name" => name, "rating" => "", "qty" => "", "grade" => "", "capacity" => false,
                                             "contents" => contents, "label" => "", "in_play" => false};
    app.ch["gear"] = crate::l![g("Cybereyes 2", ""), g("Cyberlimb: Arm (obvious)", "Left"), g("Flare compensation", "Cyberlimb: Arm (obvious)")];
    app.after_change();
    assert_eq!(app.r["gear"][2]["status"].s(), "Goes in cybereyes, not Cyberlimb: Arm (obvious)");
    app.page = 6;
    let ui = app.page_pass(None);
    let flare_hosts = ui.cells().into_iter().filter(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Cybereyes 2")).map(|c| c.opts.as_ref().clone()).next().unwrap();
    assert!(flare_hosts.contains(&"Cybereyes 2".to_string()));
    assert!(flare_hosts.contains(&"Cyberlimb: Arm (obvious)".to_string()), "the host it's on now stays listed");
    app.ch["gear"][2]["contents"] = V::from("");
    app.after_change();
    let ui = app.page_pass(None);
    let flare_hosts = ui.cells().into_iter().filter(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Cybereyes 2")).map(|c| c.opts.as_ref().clone()).next().unwrap();
    assert!(!flare_hosts.contains(&"Cyberlimb: Arm (obvious)".to_string()), "an arm isn't offered for eye gear");
}

#[test]
fn one_limb_per_side_one_pair_of_eyes() {
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, side: &str, qty: V| d! {"name" => name, "rating" => "", "qty" => qty, "grade" => "", "capacity" => false,
                                                  "contents" => side, "label" => "", "in_play" => false};
    let st = |ch: &V| -> Vec<String> { rules::compute(ch)["gear"].l().iter().map(|r| r["status"].py()).collect() };
    ch["gear"] = crate::l![it("Cyberlimb: Arm (obvious)", "Left", V::from("")), it("Cyberlimb: Hand (synthetic)", "Left", V::from(""))];
    assert!(st(&ch).iter().all(|s| s == "Only one left arm (an arm includes its forearm and hand)"));
    ch["gear"][1]["contents"] = V::from("Right");
    assert!(st(&ch).iter().all(|s| s == "OK" || s.starts_with("Avail")), "left arm + right hand is fine: {:?}", st(&ch));
    ch["gear"] = crate::l![it("Lower body replacement", "", V::from("")), it("Cyberlimb: Foot (obvious)", "Left", V::from(""))];
    assert_eq!(st(&ch)[0], "Replaces both legs: no other leg parts");
    ch["gear"] = crate::l![it("Cybereyes 2", "", V::Int(2))];
    assert_eq!(st(&ch)[0], "One pair (no quantity)");
    ch["gear"] = crate::l![it("Cybereyes 2", "", V::from("")), it("Cybereyes 4", "", V::from(""))];
    assert!(st(&ch).iter().all(|s| s == "Only one pair of cybereyes"));
    assert!(rules::is_pair("Cyberears 1") && !rules::is_pair("Cyberlimb: Arm (obvious)"));
    // one cybertorso, one cyberskull
    ch["gear"] = crate::l![it("Cyberlimb: Torso (obvious)", "", V::from("")), it("Cyberlimb: Torso (synthetic)", "", V::from(""))];
    assert!(st(&ch).iter().all(|s| s == "Only one cybertorso"));
    ch["gear"] = crate::l![it("Cyberlimb: Skull (synthetic)", "", V::Int(2))];
    assert_eq!(st(&ch)[0], "Only one cyberskull");
    assert!(rules::is_single("Cyberlimb: Skull (obvious)"));
}

#[test]
fn cyberlimbs_have_strength_and_agility() {
    // Core p.289: a full limb has Strength 2 and Agility 2, raised by attribute increases; custom fitted it starts at the
    // user's unaugmented values (Body Shop p.44-45), and goes at most 4 above them
    setup();
    let mut ch = rules::example_character();
    let (st, ag) = rules::custom_fit_attrs(&ch, false);
    let (st, ag) = (st.int(), ag.int());
    let it = |name: &str, contents: &str, rating: V| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    let arm = "Cyberlimb: Arm (obvious)";
    ch["gear"] = crate::l![it(arm, "Left", V::from("")), it(rules::LIMB_INC[0].1, arm, V::Int(1))];
    let r = rules::compute(&ch);
    assert!(r["gear"][0]["notes"].s().contains("Strength 3, Agility 2."), "{}", r["gear"][0]["notes"].s());
    ch["gear"].lm().push(it(rules::CUSTOM_FIT, arm, V::Int(st.max(ag))));
    let r = rules::compute(&ch);
    assert!(r["gear"][0]["notes"].s().contains(&format!("Strength {}, Agility {}.", st.max(2) + 1, ag.max(2))), "{}", r["gear"][0]["notes"].s());
    ch["gear"][1]["rating"] = V::Int(5);
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), format!("Limb Strength {}: at most {} (your Strength + 4)", st.max(2) + 5, st + 4));
    ch["gear"] = crate::l![it("Cyberlimb: Hand (obvious)", "Left", V::from(""))];
    assert!(!rules::compute(&ch)["gear"][0]["notes"].s().contains("Strength"), "a partial limb has no Strength or Agility");
}

#[test]
fn gear_in_ware_has_its_grade() {
    setup();
    let mut ch = rules::example_character();
    let it = |name: &str, contents: &str, grade: &str| d! {"name" => name, "rating" => "", "qty" => "", "grade" => grade, "capacity" => false,
                                                            "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![it("Cybereyes 2", "", "Alphaware"), it("Flare compensation", "Cybereyes 2", "")];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "Must be the same grade as Cybereyes 2 (Alphaware)");
    ch["gear"][1]["grade"] = V::from("Alphaware");
    assert!(rules::compute(&ch)["gear"][1]["status"].py() != "Must be the same grade as Cybereyes 2 (Alphaware)");
    // fitting it in the app copies the host's grade
    ch["gear"] = crate::l![it("Cybereyes 2", "", "Betaware"), it("Flare compensation", "", "")];
    let k = rules::attach_accessory(&mut ch, 1, 0);
    assert_eq!(ch["gear"][k]["grade"].py(), "Betaware");
    // custom fitting has no grade, and doesn't take the limb's
    let arm = "Cyberlimb: Arm (obvious)";
    ch["gear"] = crate::l![it(arm, "Left", "Alphaware"), it(rules::CUSTOM_FIT, "", "")];
    let k = rules::attach_accessory(&mut ch, 1, 0);
    assert_eq!(ch["gear"][k]["grade"].py(), "");
    ch["gear"][k]["rating"] = V::Int(2);
    assert_eq!(rules::compute(&ch)["gear"][k]["status"].py(), "OK");
    ch["gear"][k]["grade"] = V::from("Alphaware");
    assert_eq!(rules::compute(&ch)["gear"][k]["status"].py(), "Custom fitting has no grade");
}

#[test]
fn lifestyle_at_least_one_month() {
    setup();
    let mut ch = rules::example_character();
    let life = |ch: &V| rules::compute(ch)["checks"].l().iter().find(|c| c[0].s() == "Lifestyle (at least 1 month)").unwrap()[1].py();
    assert_eq!(life(&ch), "OK");
    ch["months"] = V::Int(0);
    assert_eq!(life(&ch), "Prepay at least 1 month");
    ch["lifestyle"] = V::from("");
    assert_eq!(life(&ch), "No lifestyle");
    assert_eq!(rules::compute(&ch)["checks"][22][0].py(), "Lifestyle (at least 1 month)", "the Gear page reads it by position");
}

#[test]
fn gear_table_order() {
    // the user's order first (unknown and repeated titles ignored), then the rest in the default order
    let o = super::pages::gear_order(&["Vehicles".into(), "Nope".into(), "Armor".into(), "Vehicles".into()]);
    assert_eq!(o.len(), 16);
    assert_eq!(&o[..4], &[14, 5, 0, 1]);
    assert_eq!(super::pages::gear_order(&[]), (0..16).collect::<Vec<_>>());
}

#[test]
fn collapse_empty_gear_tables() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 6;
    app.view();
    click(&mut app, "Empty tables to end");
    let closed = app.settings.gear_closed.clone();
    assert!(closed.contains(&"Geneware".to_string()), "{closed:?}");
    assert!(!closed.contains(&"Weapons".to_string()) && !closed.contains(&"Armor".to_string()), "{closed:?}");
    // the empty tables go to the bottom, in their order
    let o = super::pages::gear_order(&app.settings.gear_order);
    let first_empty = o.iter().position(|&k| closed.iter().any(|c| *c == ["Cyberlimbs", "Cyberware", "Bioware", "Geneware", "Weapons", "Armor", "Commlinks", "Cyberdecks",
                                         "Software", "Electronics", "ID", "Tools", "Drugs", "Magical", "Vehicles", "Other gear"][k])).unwrap();
    assert_eq!(o.len() - first_empty, closed.len(), "{:?}", app.settings.gear_order);
}

#[test]
fn bought_gear_is_revealed() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 6;
    app.settings.gear_closed = vec!["Drugs".into()];
    app.view();
    app.st.g_sel = Some("Jazz".into());
    let id = find(&mut app, "Add selected item");
    app.event(Ev::Click(id));
    assert!(!app.settings.gear_closed.contains(&"Drugs".to_string()), "its table opens");
    let v = app.view().to_string();          // the window's next view scrolls to the new row
    assert_eq!(v.matches("\"reveal\":true").count(), 1);
    assert!(v[..v.find("\"reveal\":true").unwrap()].rfind("\"text\":\"Jazz\"").is_some());
    assert!(!app.view().to_string().contains("\"reveal\":true"), "only once");
}

#[test]
fn undo_last_purchase_and_karma_spend() {
    // career mode: the last purchase / Karma spend can be undone (later unrelated edits stay) until the next pay day
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 9;
    tick(&mut app, "Creation finished");
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    commit(&mut app);
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "run", "earned" => 100, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.ch["career"]["nuyen_log"].push(d! {"date" => "", "desc" => "pay", "income" => 50000, "expense" => ""});
    app.after_change();
    commit(&mut app);
    assert!(app.last_purchase("nuyen").is_none() && app.last_purchase("karma").is_none());
    // buy gear (price dialog, then the spending question)
    let (n0, ngear) = (app.r["career"]["nuyen"]["balance"].clone(), app.ch["gear"].len());
    app.page = 6;
    app.view();
    app.st.g_sel = Some("Jazz".into());
    click(&mut app, "Add selected item");
    click(&mut app, "OK");
    commit(&mut app);
    click(&mut app, "Yes");
    assert_eq!(app.ch["gear"].len(), ngear + 1);
    assert_eq!(app.last_purchase("nuyen").unwrap()["what"].py(), "Bought Jazz");
    // raise an attribute with Karma
    let k0 = app.r["career"]["karma"]["available"].clone();
    let body = app.r["career"]["attrs"]["Body"]["current"].int();
    app.log_raise("Attribute", "Body", V::Int(body + 1), "test", "");
    app.after_change();
    commit(&mut app);
    click(&mut app, "Yes");
    assert!(app.last_purchase("karma").unwrap()["what"].py().contains("Body"));
    // an unrelated edit afterwards stays
    app.ch["notes"] = V::from("kept");
    app.after_change();
    commit(&mut app);
    // undo the purchase from the Gear page: the Jazz goes, the Body raise and the note stay
    click(&mut app, "Undo last purchase");
    assert_eq!(app.ch["gear"].len(), ngear, "{:?}", app.dialogs.len());
    assert_eq!(app.r["career"]["nuyen"]["balance"], n0);
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body + 1);
    assert_eq!(app.ch["notes"].py(), "kept");
    assert!(app.last_purchase("nuyen").is_none());
    // undo the Karma spend from the Attributes page
    app.page = 1;
    app.view();
    click(&mut app, "Undo last Karma spend");
    assert_eq!(app.r["career"]["karma"]["available"], k0);
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body);
    // a pay day locks earlier spending: raise again, earn Karma, nothing to undo
    app.log_raise("Attribute", "Body", V::Int(body + 1), "test", "");
    app.after_change();
    commit(&mut app);
    click(&mut app, "Yes");
    assert!(app.last_purchase("karma").is_some());
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "run 2", "earned" => 10, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.after_change();
    commit(&mut app);
    assert!(app.last_purchase("karma").is_none(), "pay day");
    // lock by hand: buy again, then Lock purchases… (asks first) adds 0¥ / 0 Karma rows and nothing can be undone
    app.page = 6;
    app.view();
    app.st.g_sel = Some("Jazz".into());
    click(&mut app, "Add selected item");
    click(&mut app, "OK");
    commit(&mut app);
    click(&mut app, "Yes");
    assert!(app.last_purchase("nuyen").is_some());
    let (nl, kl) = (app.ch["career"]["nuyen_log"].len(), app.ch["career"]["karma_log"].len());
    click(&mut app, "Lock purchases…");
    click(&mut app, "Cancel");
    assert!(app.last_purchase("nuyen").is_some(), "Cancel keeps it");
    click(&mut app, "Lock purchases…");
    click(&mut app, "Lock");
    commit(&mut app);
    assert!(app.last_purchase("nuyen").is_none() && app.last_purchase("karma").is_none());
    assert_eq!((app.ch["career"]["nuyen_log"].len(), app.ch["career"]["karma_log"].len()), (nl + 1, kl + 1));
    let st = app.r["career"]["karma_rows"].last()["status"].py();
    assert!(st == "OK" || st.is_empty(), "the 0 Karma row reads fine: {st:?}");
    assert!(app.dialogs.is_empty());
}

#[test]
fn purchase_patches() {
    use super::purchases::{diff, revert};
    let b = d! {"gear" => crate::l![d! {"name" => "A", "qty" => 1}], "notes" => "x"};
    let a = d! {"gear" => crate::l![d! {"name" => "A", "qty" => 2}, d! {"name" => "B", "qty" => ""}], "notes" => "x"};
    // two rows changed at once: the list is replaced as a whole
    let p = diff(&b, &a).unwrap();
    assert_eq!(revert(&a, &p).unwrap(), b);
    // a row added: removed again even after its label was edited; other edits stay
    let a2 = d! {"gear" => crate::l![d! {"name" => "A", "qty" => 1}, d! {"name" => "B", "qty" => ""}], "notes" => "x"};
    let p = diff(&b, &a2).unwrap();
    let mut cur = a2.clone();
    cur["gear"][1].set("label", "mine");
    cur.set("notes", "y");
    let r = revert(&cur, &p).unwrap();
    assert_eq!(r["gear"].len(), 1);
    assert_eq!(r["notes"].py(), "y");
    // a changed value that was changed again: refused
    let a3 = d! {"gear" => crate::l![d! {"name" => "A", "qty" => 3}], "notes" => "x"};
    let p = diff(&b, &a3).unwrap();
    let mut cur = a3.clone();
    cur["gear"][0].set("qty", 4);
    assert!(revert(&cur, &p).is_err());
}

#[test]
fn gear_order_saved_with_character() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 6;
    app.settings.gear_order = vec!["Vehicles".into(), "Armor".into()];
    app.settings.gear_closed = vec!["Drugs".into()];
    app.view();
    click(&mut app, "Save order for character");
    assert!(app.dirty, "the file has changed");
    assert_eq!(app.ch["gear_view"]["order"][0].py(), "Vehicles");
    assert_eq!(app.ch["gear_view"]["order"].len(), 16);
    let p = std::env::temp_dir().join("sr6_gear_view_test.sr6").to_string_lossy().to_string();
    rules::save(&app.ch, &p, "test").unwrap();
    // another order in the window; opening the file brings the character's back, Default order too
    app.settings.gear_order.clear();
    app.settings.gear_closed.clear();
    app.open_path(&p);
    assert_eq!(app.settings.gear_order[..2], ["Vehicles".to_string(), "Armor".to_string()]);
    assert_eq!(app.settings.gear_closed, vec!["Drugs".to_string()]);
    app.settings.gear_order.clear();
    app.page = 6;
    app.view();
    click(&mut app, "Default order");
    assert_eq!(app.settings.gear_order[0], "Vehicles");
    let _ = std::fs::remove_file(&p);
}

#[test]
fn spending_locks_until_answered() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 9;
    tick(&mut app, "Creation finished");
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    commit(&mut app);
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "run", "earned" => 100, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.ch["career"]["nuyen_log"].push(d! {"date" => "", "desc" => "pay", "income" => 50000, "expense" => ""});
    app.after_change();
    commit(&mut app);
    // buying: OK in the price dialog brings the spending question at once
    app.page = 6;
    app.view();
    app.st.g_sel = Some("Jazz".into());
    click(&mut app, "Add selected item");
    click(&mut app, "OK");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Ask { title, .. }) if title == "Spend Karma / nuyen?"), "asked right away");
    click(&mut app, "Yes");
    // a raise typed / stepped in a box waits; more steps in the same box are fine, anything else asks first and is dropped
    app.page = 1;
    let body = app.r["career"]["attrs"]["Body"]["current"].int();
    let ui = app.page_pass(None);
    let id = ui.cells().iter().filter(|c| c.kind == ui::K_SPIN && c.enabled && c.num == body).next().unwrap().id;
    app.event(Ev::Edit(id, "▴".into()));
    app.view();
    assert!(app.dialogs.is_empty(), "typing waits");
    let gear_before = app.ch["gear"].len();
    app.page = 6;
    app.view();
    app.st.g_sel = Some("Jazz".into());
    let add = find(&mut app, "Add selected item");
    app.event(Ev::Click(add));
    assert!(matches!(app.dialogs.last(), Some(Dlg::Ask { title, .. }) if title == "Spend Karma / nuyen?"), "the waiting raise is asked about first");
    click(&mut app, "Yes");
    assert_eq!(app.ch["gear"].len(), gear_before, "the click that hit the lock was dropped");
    assert_eq!(app.r["career"]["attrs"]["Body"]["current"].int(), body + 1);
}

#[test]
fn custom_deck_builder() {
    use super::deck;
    setup();
    // the design: core 3 (9 core slots), attack 4 and sleaze 3 (2 + 1 slots), 2 internal slots (2), reality filter (2): 7 of 9
    let mut d = deck::blank();
    for (k, v) in [("core", 3), ("attack", 4), ("sleaze", 3), ("internal", 2), ("reality", 1), ("jacks", 2), ("hardening", 1)] { d.set(k, v); }
    d.set("name", "Ghostwire");
    let s = deck::summary(&d, false);
    assert_eq!((s.dr, s.slots_max, s.programs, s.cap, s.cap_max), (3, 9, 5, 3, 4));
    assert_eq!(s.slots, 7.0);
    // 15,000 core + 8,000 attack + 6,000 sleaze + 4,000 slots + 10,000 filter + 500 jacks + 1,000 hardening + 100 case
    assert_eq!(s.cost, 44_600.0);
    assert!(s.problems.is_empty(), "{:?}", s.problems);
    // the running total down the builder ends at the summary's cost and core slots
    let run = deck::running(&d);
    assert_eq!((run.last().unwrap().3, run.last().unwrap().4), (s.cost, s.slots));
    let core = run.iter().find(|x| x.0 == "core").unwrap();
    assert_eq!((core.1, core.3), (15_000.0, 15_100.0), "core 3 = 15,000¥, after the 100¥ case (no cyberhack)");
    d.set("turbo", 3);
    assert!(deck::summary(&d, false).problems.iter().any(|p| p.starts_with("Too many parts")));
    d.set("turbo", 0);
    // the keytar case (Capacity 10), gonzo hardening (2), a shock shield at Rating 2 (6 Capacity, 750 + 500¥) and a built-in
    // accessory (its Rating or 2): 2 + 6 + 2 = 10 of 10, and the parts cost what the data says
    let mut k = d.clone();
    k.set("case", "Keytar Case"); k.set("jacks", 0); k.set("hardening", 0); k.set("gonzo", 1); k.set("shock", 1); k.set("shock_r", 2);
    k.set("builtins", crate::l![d! {"name" => "Trid projector", "rating" => 0}]);
    let ks = deck::summary(&k, false);
    assert_eq!((ks.cap, ks.cap_max), (10, 10), "{:?}", ks.problems);
    assert!(ks.problems.is_empty(), "{:?}", ks.problems);
    let trid = rules::data().gear["Trid projector"]["cost"].num();
    assert_eq!(ks.cost, 15_000.0 + 8_000.0 + 6_000.0 + 4_000.0 + 10_000.0 + 2_000.0 + 2_000.0 + 1_250.0 + trid);
    assert_eq!(deck::running(&k).last().unwrap().3, ks.cost);
    k.set("hardening", 1);
    assert!(deck::summary(&k, false).problems.iter().any(|p| p.starts_with("Gonzo hardening already")));
    k.set("case", "Gonzo Case");
    assert!(deck::summary(&k, false).problems.iter().any(|p| p.starts_with("Case mods need")));
    // a cyberhack (Hack & Slash p.34): on its own, Rating 2 = 40,000¥ in a briefcase (Capacity 4 with a cyberhack)
    let mut h = deck::blank();
    for (f, v) in [("core", 0), ("hack", 2)] { h.set(f, v); }
    h.set("case", "Briefcase");
    let hs = deck::summary(&h, false);
    assert!(hs.problems.is_empty(), "{:?}", hs.problems);
    assert_eq!((hs.cost, hs.cap_max), (40_000.0 + 200.0, 4));
    h.set("case", "Commlink Case");
    assert!(deck::summary(&h, false).problems.iter().any(|p| p.contains("can't hold a cyberhack")));
    h.set("case", "RCC Case"); h.set("core", 2); h.set("attack", 2); h.set("sleaze", 2);
    assert!(deck::summary(&h, false).problems.iter().any(|p| p.starts_with("An RCC case with a cyberhack")));
    h.set("case", "Gonzo Case");
    assert!(deck::summary(&h, false).rows.iter().any(|r| r.0 == "Gonzo Case (cyberhack)"), "the cyberhack version of the gonzo case (5,000¥)");
    let mut none = deck::blank(); none.set("core", 0);
    assert!(deck::summary(&none, false).problems.iter().any(|p| p.starts_with("Nothing to build")));
    // at creation: buy with nuyen; the parts become gear rows labelled with the deck's name, priced by the rules
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 6;
    app.view();
    let n0 = app.r["nuyen"]["remaining"].num();
    let rows0 = app.ch["gear"].len();
    app.dialogs.push(super::Dlg::Deck { d: d.clone() });
    app.view();
    click(&mut app, "Save design");
    assert_eq!(app.ch["deck_designs"][0]["name"].py(), "Ghostwire");
    if n0 >= 44_600.0 {
        click(&mut app, "Buy");
        assert!(app.dialogs.is_empty());
        let added: Vec<V> = app.ch["gear"].l()[rows0..].to_vec();
        assert_eq!(added.len(), 8);
        assert!(added.iter().all(|g| g["label"].py() == "Ghostwire"));
        assert_eq!(n0 - app.r["nuyen"]["remaining"].num(), 44_600.0);
        let st: Vec<String> = app.r["gear"].l()[rows0..].iter().map(|g| g["status"].py()).collect();
        assert!(st.iter().all(|s| s == "OK" || s.starts_with("Avail")), "{st:?}");
    } else {
        assert!(app.view().to_string().contains("Not enough nuyen"), "can't afford it: Buy is refused");
        click(&mut app, "Close");
    }
    // in career mode: part of it with Karma (4,000¥ each), the rest in nuyen on the core row
    app.page = 9; app.view();
    tick(&mut app, "Creation finished");
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    commit(&mut app);
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "run", "earned" => 50, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.ch["career"]["nuyen_log"].push(d! {"date" => "", "desc" => "pay", "income" => 100000, "expense" => ""});
    app.after_change();
    commit(&mut app);
    let (k0, b0) = (app.r["career"]["karma"]["available"].int(), app.r["career"]["nuyen"]["balance"].num());
    let mut d2 = d.clone();
    d2.set("name", "Ghostwire II");
    d2.set("karma", 5);
    let rows1 = app.ch["gear"].len();
    app.dialogs.push(super::Dlg::Deck { d: d2 });
    app.view();
    click(&mut app, "Buy");
    commit(&mut app);
    assert!(app.dialogs.is_empty(), "the dialog was the confirmation");
    assert_eq!(app.r["career"]["karma"]["available"].int(), k0 - 5);
    assert_eq!(b0 - app.r["career"]["nuyen"]["balance"].num(), 44_600.0 - 20_000.0);
    assert_eq!(app.ch["gear"][rows1]["paid"].int(), 24_600);
}

#[test]
fn armor_capacity() {
    // Core p.266: armor mods use the Capacity of the armor they're fitted to; they only go into armor
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: V| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    let j = "Armor jacket";          // Capacity 8
    ch["gear"] = crate::l![it(j, "", V::from("")), it("Armor mod: Chemical seal", j, V::from("")), it("Mystic Weave", j, V::Int(1))];
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][0]["cap_used"].int(), 8);
    assert!(r["gear"][1]["status"].py() != "Not enough Capacity in Armor jacket (8 of 8 used)");
    ch["gear"][2]["rating"] = V::Int(2);
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][2]["status"].py(), "Not enough Capacity in Armor jacket (10 of 8 used)");
    // not into ware, and ware's hosts don't list armor
    ch["gear"] = crate::l![it("Cybereyes 3", "", V::from("")), it("Holster", "Cybereyes 3", V::from(""))];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "No armor with Capacity named Cybereyes 3");
    let only_armor = d! {"gear" => crate::l![it(j, "", V::from(""))]};
    assert!(rules::host_choices(&only_armor, rules::CAPACITY).is_empty(), "ware can't go into armor");
    assert_eq!(rules::host_choices(&only_armor, rules::ARMOR_CAP).len(), 1);
}

#[test]
fn deck_design_name_and_loading() {
    use super::deck;
    struct TF(String);
    impl super::Files for TF {
        fn open(&self, _: &str) -> Option<String> { Some(self.0.clone()) }
        fn save(&self, _: &str, _: &str, _: &str, _: &str) -> Option<String> { Some(self.0.clone()) }
        fn copy(&self, _: &str) {}
    }
    setup();
    let mut app = App::new(None);
    app.page = 6;
    app.dialogs.push(super::Dlg::Deck { d: deck::blank() });
    assert!(app.view().to_string().contains("A name is needed to save the design or buy the deck"), "the name field says it's needed");
    // saved in the character: listed under "Load saved design", and picking it loads it
    let mut d = deck::blank();
    d.set("name", "Ghostwire"); d.set("core", 3); d.set("attack", 4);
    app.ch.set("deck_designs", crate::l![d.clone()]);
    app.dialogs.clear();
    app.dialogs.push(super::Dlg::Deck { d: deck::blank() });
    let ui = app.dialog_pass(None).unwrap();
    let dd = ui.cells().into_iter().find(|c| c.opts.iter().any(|o| o == "Ghostwire")).map(|c| c.id).expect("saved design listed");
    app.event(Ev::Edit(dd, "Ghostwire".into()));
    let v = app.view().to_string();
    assert!(!v.contains("A name is needed"), "loaded: it has a name");
    assert!(matches!(app.dialogs.last(), Some(super::Dlg::Deck { d }) if d["core"].int() == 3 && d["attack"].int() == 4));
    // to a file and back into a fresh builder
    let p = std::env::temp_dir().join("sr6_deck_design_test.json").to_string_lossy().to_string();
    app.files = Some(Box::new(TF(p.clone())));
    click(&mut app, "Save to file…");
    assert!(std::fs::read_to_string(&p).unwrap().contains("Ghostwire"));
    app.dialogs.clear();
    app.dialogs.push(super::Dlg::Deck { d: deck::blank() });
    app.view();
    click(&mut app, "Load from file…");
    assert!(matches!(app.dialogs.last(), Some(super::Dlg::Deck { d }) if d["name"].py() == "Ghostwire" && d["core"].int() == 3));
    let _ = std::fs::remove_file(&p);
}

#[test]
fn commlink_upgrades_and_hacks() {
    // Hack & Slash p.43-44: upgrades add to a commlink within its limits; a hack repurposes it (one per commlink, no upgrades)
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    let e = "Erika Elite";          // Device Rating 4, D/F 2/1
    assert_eq!(rules::comm_stats(&rules::data().gear[e]), (4, 2, 1));
    ch["gear"] = crate::l![d! {"name" => e, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false},
                           it("Securelink", e, 1), it("Stealthlink", e, 2)];
    let r = rules::compute(&ch);
    assert!(r["gear"][0]["notes"].s().contains("Securelink: +1 Firewall vs Hack actions. Stealthlink: Sleaze 2 (stealth only)."), "{}", r["gear"][0]["notes"].s());
    ch["gear"][1]["rating"] = V::Int(2);
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "Rating at most 1 (the commlink's Firewall)");
    ch["gear"].lm().push(it("Agent Box", e, 4));
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][2]["status"].py(), "Erika Elite has been hacked: it takes no upgrades");
    assert_eq!(r["gear"][3]["status"].py(), "OK");
}

#[test]
fn agents_on_a_deck_or_agent_box() {
    // Hack & Slash p.60: an agent runs on a cyberdeck (Rating up to its Device Rating) or an agent box (up to the box's Rating),
    // one per deck or box; an agent named nowhere is just owned
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    let (deck, e) = ("Erika MCD-6", "Erika Elite");          // Device Rating 1; a commlink with Device Rating 4
    ch["gear"] = crate::l![it(deck, "", 0), it(e, "", 0), it("Agent", "", 3)];
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][2]["status"].py(), "OK");
    assert_eq!(r["gear"][2]["total"].num(), 4500.0);          // Rating x 1,500
    // the host dropdown offers the deck and the commlink, not the agent itself
    let hosts: Vec<String> = rules::host_choices(&ch, rules::AGENT).into_iter().map(|x| x.0).collect();
    assert!(hosts.contains(&deck.to_string()) && hosts.contains(&e.to_string()) && hosts.len() == 2, "{hosts:?}");
    ch["gear"][2]["contents"] = V::from(deck);
    assert_eq!(rules::compute(&ch)["gear"][2]["status"].py(), "Rating at most 1 (the cyberdeck's Device Rating)");
    ch["gear"][2]["contents"] = V::from(e);
    assert_eq!(rules::compute(&ch)["gear"][2]["status"].py(), "Erika Elite isn't an agent box (hack it into one first)");
    ch["gear"].lm().push(it("Agent Box", e, 4));
    assert_eq!(rules::compute(&ch)["gear"][2]["status"].py(), "OK");
    ch["gear"].lm().push(it("Agent", e, 1));
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][4]["status"].py(), "Erika Elite runs only one agent at a time");
    // a custom deck's Core counts as the deck, its Rating as the Device Rating
    ch["gear"] = crate::l![it("Core", "", 2), it("Agent", "Core", 2)];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "OK");
}

#[test]
fn devices_in_implants() {
    // user's request (Dec 2026): a commlink in a commlink implant, a cyberdeck in a cyberdeck implant (Core p.283-284), an RCC
    // in RCC headware (Double Clutch p.145), a medkit in a built-in medkit (Body Shop p.44); an implant needs one and holds one
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![it("Commlink implant", "", 0), it("Hermes Ikon", "", 0)];
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][0]["status"].py(), "Holds no commlink");
    assert_eq!(r["gear"][1]["status"].py(), "OK", "a commlink not in an implant is just carried");
    // in it: both OK, the commlink's price as listed (the grade prices only the implant), notes on both
    ch["gear"][1]["contents"] = V::from("Commlink implant");
    ch["gear"][0]["grade"] = V::from("Alphaware");
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][0]["status"].py(), "OK");
    assert_eq!(r["gear"][1]["status"].py(), "OK");
    assert_eq!(r["gear"][0]["unit"].num(), 2400.0, "2,000 x 1.2");
    assert_eq!(r["gear"][1]["unit"].num(), rules::data().gear["Hermes Ikon"]["cost"].num(), "the commlink's own price");
    assert!(r["gear"][0]["notes"].s().contains("Holds: Hermes Ikon (Device Rating 5)") && r["gear"][0]["notes"].s().contains("sim module"), "{}", r["gear"][0]["notes"].py());
    assert!(r["gear"][1]["notes"].s().contains("On: Commlink implant"));
    // a low Device Rating commlink: a note, not an error (Core p.283 says 'generally')
    ch["gear"][1]["name"] = V::from("Meta Link");
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][1]["status"].py(), "OK");
    assert!(r["gear"][0]["notes"].s().contains("usually aren't implanted"));
    // two commlinks in it: both flagged; the wrong implant: no such implant
    ch["gear"].lm().push(it("Hermes Ikon", "Commlink implant", 0));
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][2]["status"].py(), "Commlink implant holds only one commlink");
    ch["gear"][2]["contents"] = V::from("Cyberdeck implant");
    assert_eq!(rules::compute(&ch)["gear"][2]["status"].py(), "No commlink implant named Cyberdeck implant");
    // a cyberdeck, an RCC, a medkit in theirs
    ch["gear"] = crate::l![it("Cyberdeck implant", "", 0), it("Erika MCD-6", "Cyberdeck implant", 0), it("RCC headware", "", 0),
                           it("RCC: Scratch-built junk", "RCC headware", 0), it("Built-in medkit", "", 0), it("Medkit", "Built-in medkit", 3)];
    let r = rules::compute(&ch);
    for k in 0..6 { assert_eq!(r["gear"][k]["status"].py(), "OK", "row {k}: {}", ch["gear"][k]["name"].py()); }
    assert_eq!(r["gear"][2]["ess"].num(), 0.3, "RCC headware: Essence 0.3");
    // an implanted commlink's upgrade stays with it: the Gear page's table is the outermost host's
    let mut ch = rules::new_character();
    ch["gear"] = crate::l![it("Hermes Ikon", "", 0), it("Armorlink", "Hermes Ikon", 2), it("Commlink implant", "", 0)];
    let row = rules::attach_accessory(&mut ch, 0, 2);
    let names: Vec<String> = ch["gear"].l().iter().map(|x| x["name"].py()).collect();
    assert_eq!(names, ["Commlink implant", "Hermes Ikon", "Armorlink"], "the commlink and its upgrade under the implant");
    assert_eq!(row, 1);
    let on = rules::mounted_on(&ch);
    assert_eq!(rules::root_host(&on, 2), 0, "the upgrade's outermost host is the implant");
    let r = rules::compute(&ch);
    for k in 0..3 { assert_eq!(r["gear"][k]["status"].py(), "OK", "row {k}"); }
    // Roll20: the implanted commlink is still a Matrix device
    let x = crate::roll20::export(&ch, &r);
    assert!(x.py().contains("Hermes Ikon") && x["matrixItems"].l().iter().any(|m| m["name"].s() == "Hermes Ikon"), "commlink in the Matrix list");
    // the Gear page: a medkit's Skill / contents dropdown is about the built-in medkit, greyed out until there is one
    let mut app = App::new(None);
    app.ch["gear"] = crate::l![it("Medkit", "", 3)];
    app.after_change();
    app.page = 6;
    let tips = |app: &mut App| shown(app).cells().iter().filter(|c| c.tip.contains("built-in medkit") || c.tip.contains("Built-in medkit"))
        .map(|c| (c.tip.clone(), c.enabled)).collect::<Vec<_>>();
    let t = tips(&mut app);
    assert!(t.len() == 1 && !t[0].1 && t[0].0.contains("first add a Built-in medkit") && !t[0].0.contains("glasses"), "{t:?}");
    app.ch["gear"].push(it("Built-in medkit", "", 0)); app.after_change();
    let t = tips(&mut app);
    assert!(t.len() == 1 && t[0].1 && t[0].0.starts_with("The Built-in medkit this medkit is in (Body Shop p.44"), "{t:?}");
    // every kind of Skill / contents control has its own hover text (user's request, Dec 2026)
    app.ch["gear"] = crate::l![it("Cyberlimb: Arm (obvious)", "Left", 0), it("Skill hardwires", "Firearms", 1), it("Reflex recorder (Skill)", "Athletics", 0),
        it(rules::GO_ATTR, "Body", 0), it(rules::GO_SKILL, "Firearms", 0), it("Fake SIN", "", 2), it("Fake license", "", 2), it("Auto-injector", "", 0),
        it("Katana", "Firearms", 0), it("Silencer/suppressor", "", 0), it("Hermes Ikon", "", 0), it("Agent", "", 1), it("Autosoft", "", 1),
        it("Activesoft", "", 1), it("Armorlink", "", 1), it("Armor mod: Chemical seal", "", 0), it("Vision mod: Smartlink", "", 0), it("Low-light vision (eye)", "", 0)];
    app.after_change();
    let all: Vec<String> = shown(&mut app).cells().iter().map(|c| c.tip.clone()).collect();
    for want in ["Which side this limb is on", "these hardwires are for", "this recorder is for", "metatype maximum this raises", "whose maximum this raises",
                 "The name on this fake SIN", "The fake SIN this license is on", "What the license is for", "The drug or toxin loaded", "takes nothing here",
                 "The weapon this accessory", "The Commlink implant this commlink is in", "agent box", "this program runs on", "The skilljack this skillsoft",
                 "The commlink this upgrade", "The armor or helmet this modification", "this enhancement is fitted to", "The cyberlimb, cybereyes"] {
        assert!(all.iter().any(|t| t.contains(want)), "no hover text with {want:?}");
    }
    assert!(!all.iter().any(|t| t.contains("fitted to\"") || t == "The weapon this is fitted to"), "no old category-based text");
    // skill and attribute names carry their own hover text with the Core page (user's request, Dec 2026)
    app.page = 2;
    let tips: Vec<String> = shown(&mut app).cells().iter().map(|c| c.tip.clone()).collect();
    for s in rules::data().skills.l() {
        let n = s["name"].py();
        assert!(tips.iter().any(|t| t.starts_with(&format!("{n}: ")) && t.contains("(Core p.9")), "skill {n}");
    }
    app.page = 1;
    let tips: Vec<String> = shown(&mut app).cells().iter().map(|c| c.tip.clone()).collect();
    for a in &rules::data().all_attrs { assert!(tips.iter().any(|t| t.starts_with(&format!("{a}: ")) && t.contains("(Core p.3")), "attribute {a}"); }
}

#[test]
fn programs_in_slots_and_skillsofts_on_a_skilljack() {
    // programs run in program slots (deck Programs, RCC Data Processing, drone Pilot / 2 up); autosofts on a deck need an Autosoft
    // Host (Hack & Slash p.57); skillsofts on a skilljack (Core p.284); anything not running is just owned
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: i64, qty: i64| d! {"name" => name, "rating" => rating, "qty" => qty, "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    let deck = "Erika MCD-6";          // Programs 2
    ch["gear"] = crate::l![it(deck, "", 0, 1), it("Cyberprogram: Bomb Kit", deck, 0, 1), it("Agent", deck, 1, 1)];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "OK");
    ch["gear"][1]["qty"] = V::Int(2);
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][1]["status"].py(), "Not enough program slots in Erika MCD-6 (3 of 2 used)");
    assert_eq!(r["gear"][2]["status"].py(), "Not enough program slots in Erika MCD-6 (3 of 2 used)");
    assert_eq!(r["gear"][1]["total"].num(), 500.0);          // a program isn't priced per host item
    ch["gear"] = crate::l![it(deck, "", 0, 1), it("Autosoft", deck, 3, 1)];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "Run an Autosoft Host on Erika MCD-6 first (Hack & Slash p.57)");
    ch["gear"].lm().push(it(rules::AUTOSOFT_HOST, deck, 0, 1));
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "OK");
    // a drone with Pilot 2: one slot; the host dropdown offers it
    ch["gear"] = crate::l![it("MCT Gnat", "", 0, 1), it("Autosoft", "", 2, 2)];
    assert!(rules::host_choices(&ch, rules::PROGRAM).iter().any(|x| x.0 == "MCT Gnat"));
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "OK");
    ch["gear"][1]["contents"] = V::from("MCT Gnat");
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "Not enough program slots in MCT Gnat (2 of 1 used)");
    // skillsofts: Rating up to the skilljack's, all together up to its Rating x 4
    ch["gear"] = crate::l![it("Skilljack", "", 2, 1), it("Activesoft", "Skilljack", 3, 1)];
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(), "Rating at most 2 (the skilljack's Rating)");
    ch["gear"][1]["rating"] = V::Int(2);
    ch["gear"].lm().push(it("Knowsoft", "Skilljack", 0, 7));
    assert_eq!(rules::compute(&ch)["gear"][1]["status"].py(),
               "Skillsofts on Skilljack: Rating 9, at most 8 (skilljack Rating x 4 with its wireless bonus, x 2 without)");
}

#[test]
fn custom_vehicle_builder() {
    use super::vehicle;
    setup();
    let mut v = vehicle::blank();
    v.set("name", "Getaway car");
    v.set("base", "Ford Americar");
    v.set("mods", crate::l![d! {"name" => "Improved Handling", "rating" => 1, "qty" => 1}, d! {"name" => "Standard weapon mount", "rating" => 0, "qty" => 1}]);
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    // the rules engine prices and checks the design: 16,000 + 18,000 + 2,500
    let c = vehicle::computed(&app.ch, &v, false);
    assert_eq!(c.len(), 3);
    assert!(c.iter().all(|x| x["status"].s() == "OK" || x["status"].s().starts_with("Avail")), "{:?}", c.iter().map(|x| x["status"].py()).collect::<Vec<_>>());
    assert_eq!(c.iter().map(|x| x["total"].num()).sum::<f64>(), 36_500.0);
    assert!(c[0]["vstats"].s().contains("Hand"), "handling changed: {}", c[0]["vstats"].s());
    // the running totals: each mod's slots / hardpoints, and the vehicle's room (Body 11 per category, Body / 3 hardpoints)
    let mut tmp = app.ch.clone();
    tmp["gear"] = V::List(vehicle::rows(&v, false));
    let mounted = rules::mounted_on(&tmp);
    let (cat, sl, hp) = rules::vmod_use(&tmp, 1, 0, &mounted);
    assert_eq!((cat.as_str(), sl.num(), hp.num()), ("Chassis", 2.0, 0.0), "Improved Handling 1: 2 Chassis slots");
    assert!(rules::vmod_use(&tmp, 2, 0, &mounted).2.num() > 0.0, "a weapon mount uses a hardpoint");
    let (body, free) = rules::vehicle_room(&tmp, 0, &mounted);
    assert_eq!((body, free.num()), (11, 3.0));
    // the rows: the vehicle labelled with the design's name, the mods fitted to it
    let rows = vehicle::rows(&v, false);
    assert_eq!((rows[0]["label"].py(), rows[1]["contents"].py()), ("Getaway car".to_string(), "Ford Americar".to_string()));
    // bought in play: all the price on the vehicle row
    app.page = 9; app.view();
    tick(&mut app, "Creation finished");
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    commit(&mut app);
    app.ch["career"]["nuyen_log"].push(d! {"date" => "", "desc" => "pay", "income" => 100000, "expense" => ""});
    app.after_change();
    commit(&mut app);
    let (b0, n0) = (app.r["career"]["nuyen"]["balance"].num(), app.ch["gear"].len());
    app.page = 6;
    app.dialogs.push(super::Dlg::Vehicle { d: v.clone() });
    app.view();
    click(&mut app, "Buy");
    commit(&mut app);
    assert!(app.dialogs.is_empty());
    assert_eq!(app.ch["gear"].len(), n0 + 3);
    assert_eq!(b0 - app.r["career"]["nuyen"]["balance"].num(), 36_500.0);
}

#[test]
fn designed_vehicle_priced_by_bav() {
    // a vehicle designed from scratch is worked out by ShadowrunBAV (bav-core): price, Availability, stats, problems
    setup();
    let cat = bav_core::Catalog::builtin();
    let mut des = bav_core::Design::default();
    des.name = "Test buggy".into();
    des.chassis = cat.chassis[0].id.clone();
    des.powertrain = cat.powertrain.iter().find(|p| p.medium == cat.chassis[0].kind).map(|p| p.id.clone()).unwrap_or(cat.powertrain[0].id.clone());
    des.console = cat.console[0].id.clone();
    let rep = bav_core::evaluate(&des, cat).unwrap();
    let dv = V::from_json(&serde_json::to_value(&des).unwrap());
    let mut ch = rules::new_character();
    ch["gear"] = crate::l![d! {"name" => rules::DESIGNED, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "",
                                "label" => "Test buggy", "in_play" => false, "design" => dv}];
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][0]["unit"].num(), rep.total_cost as f64);
    assert!(r["gear"][0]["notes"].s().starts_with("Name: Test buggy. Designed: "), "{}", r["gear"][0]["notes"].s());
    assert!(rep.problems.is_empty() == (r["gear"][0]["status"].s() == "OK" || r["gear"][0]["status"].s().starts_with("Avail")), "{:?} {}", rep.problems, r["gear"][0]["status"].s());
    // without a design it's the spreadsheet's 0¥ placeholder
    ch["gear"][0].remove_key("design");
    assert_eq!(rules::compute(&ch)["gear"][0]["unit"].num(), 0.0);
}

#[test]
fn vehicle_builder_design_from_scratch() {
    setup();
    let cat = bav_core::Catalog::builtin();
    let mut des = bav_core::Design::default();
    des.chassis = cat.chassis[0].id.clone();
    des.powertrain = cat.powertrain.iter().find(|p| p.medium == cat.chassis[0].kind).map(|p| p.id.clone()).unwrap_or(cat.powertrain[0].id.clone());
    des.console = cat.console[0].id.clone();
    let price = bav_core::evaluate(&des, cat).unwrap().total_cost;
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 9; app.view();
    tick(&mut app, "Creation finished");
    tick(&mut app, "I understand this can't be undone");
    click(&mut app, "Finish creation");
    commit(&mut app);
    app.ch["career"]["nuyen_log"].push(d! {"date" => "", "desc" => "pay", "income" => price + 10000, "expense" => ""});
    app.after_change();
    commit(&mut app);
    let b0 = app.r["career"]["nuyen"]["balance"].num();
    let mut v = super::vehicle::blank();
    v.set("name", "Scratch buggy"); v.set("mode", "scratch"); v.set("scratch", super::vehicle_design::to_v(&des));
    app.page = 6;
    app.dialogs.push(super::Dlg::Vehicle { d: v });
    let view = app.view().to_string();
    assert!(view.contains("Design from scratch"), "the mode switch is shown");
    click(&mut app, "Save design");
    assert_eq!(app.ch["vehicle_designs"][0]["mode"].py(), "scratch", "a saved design keeps its mode");
    click(&mut app, "Buy");
    commit(&mut app);
    assert!(app.dialogs.is_empty());
    let row = app.ch["gear"].last().clone();
    assert_eq!((row["name"].py(), row["label"].py()), (rules::DESIGNED.to_string(), "Scratch buggy".to_string()));
    assert!(row["design"].is_dict());
    assert_eq!(b0 - app.r["career"]["nuyen"]["balance"].num(), price as f64);
}

#[test]
fn design_running_totals_add_up() {
    // the design form's running totals end at ShadowrunBAV's totals: Build Points line by line = base points, the vehicle's
    // price + the mods installed afterward = the total (built-in mods are in the price, as Build Points)
    let cat = bav_core::Catalog::builtin();
    let mut des = bav_core::Design::default();
    des.chassis = cat.chassis[0].id.clone();
    des.powertrain = cat.powertrain.iter().find(|p| p.medium == cat.chassis[0].kind).map(|p| p.id.clone()).unwrap_or(cat.powertrain[0].id.clone());
    des.console = cat.console[0].id.clone();
    let accessory = cat.mods.iter().find(|m| m.book.is_none() && m.rating_min.is_none() && m.is_accessory()).unwrap();
    let other = cat.mods.iter().find(|m| m.book.is_none() && m.rating_min.is_none() && !m.is_accessory() && m.id != accessory.id).unwrap();
    des.mods.push(bav_core::design::InstalledMod { id: accessory.id.clone(), count: 1, ..Default::default() });
    des.mods.push(bav_core::design::InstalledMod { id: other.id.clone(), count: 1, built_in: true, ..Default::default() });
    let r = bav_core::evaluate(&des, cat).unwrap();
    assert_eq!(r.build_points.iter().map(|l| l.points).sum::<i32>(), r.base_points);
    let after: i64 = r.mods.lines.iter().filter(|m| !m.built_in).map(|m| m.price).sum();
    assert_eq!(r.cost + after, r.total_cost);
}

#[test]
fn rulebook_pdfs_menu() {
    // without the user's PDFs a quality shows its book and page; the File menu lists what was found and searches again
    setup();
    let mut app = App::new(None);
    app.menu("books");
    assert!(matches!(app.dialogs.last(), Some(super::Dlg::Message { title, text }) if title == "Rulebook PDFs" && text.contains("Folder searched")));
    app.dialogs.clear();
    app.menu("rebooks");
    assert!(matches!(app.dialogs.last(), Some(super::Dlg::Message { title, .. }) if title == "Rulebook PDFs"));
    let q = rules::data().data["qualities"].l().iter().find(|q| q["name"].s() == "Catlike").unwrap().clone();
    let html = super::pages::quality_detail_pub(&q);
    assert!(html.contains("See Core (HK) p.") && html.contains("next to the program"), "{html}");
    // spells, powers, complex forms, gear and martial arts styles point to their page too (pages from builder/find_pages.py)
    let spell = rules::data().data["spells"].l().iter().find(|x| x["name"].s() == "Acid Stream").unwrap().clone();
    assert_eq!(spell["page"].py(), "132");
    assert!(super::pages::book_html("Core (HK)", "132", "Acid Stream").contains("See Core (HK) p.132."));
    assert!(super::pages::book_html("Firing Squad", "", "Aikido").contains("See Firing Squad."));
}


#[test]
fn magic_priority_e_makes_mundane() {
    // choosing E for the Magic / Resonance priority sets the Magic / Resonance type to Mundane (it can be changed after)
    setup();
    let mut app = App::new(None);
    app.ch.set("magic_type", "Adept");
    app.after_change();
    app.page = 0;
    let ui = shown(&mut app);
    let cells: Vec<_> = ui.cells().into_iter().cloned().collect();
    let at = cells.iter().position(|c| c.text == "Magic / Resonance (rating)").expect("magic priority row");
    let id = cells[at + 1..].iter().find(|c| c.id != 0).unwrap().id;
    app.event(Ev::Edit(id, "C".into())); app.view();
    assert_eq!(app.ch["magic_type"].py(), "Adept", "another letter leaves the type alone");
    app.event(Ev::Edit(id, "E".into())); app.view();
    assert_eq!(app.ch["priorities"]["magic"].py(), "E");
    assert_eq!(app.ch["magic_type"].py(), "Mundane");
    // the other way: choosing Mundane sets the magic priority to E; under Priority a category that had E gets its letter
    app.ch.set("magic_type", "Adept");
    app.ch["priorities"].set("magic", "B");
    app.ch["priorities"].set("resources", "E");
    app.after_change(); app.view();
    let ui = shown(&mut app);
    let cells: Vec<_> = ui.cells().into_iter().cloned().collect();
    let at = cells.iter().position(|c| c.text == "Magic / Resonance type").expect("type row");
    let tid = cells[at + 1..].iter().find(|c| c.id != 0).unwrap().id;
    app.event(Ev::Edit(tid, "Mundane".into())); app.view();
    assert_eq!((app.ch["priorities"]["magic"].py(), app.ch["priorities"]["resources"].py()), ("E".into(), "B".into()));
    // Point Buy has no letters: left alone
    app.ch.set("method", "Point Buy"); app.ch.set("magic_type", "Adept"); app.ch["priorities"].set("magic", "C");
    app.after_change(); app.view();
    app.event(Ev::Edit(tid, "Mundane".into())); app.view();
    assert_eq!(app.ch["priorities"]["magic"].py(), "C");
    // leaving E blanks a Mundane type; leaving Mundane blanks priority E
    app.ch.set("method", "Priority"); app.ch.set("magic_type", "Mundane"); app.ch["priorities"].set("magic", "E");
    app.after_change(); app.page = 0; app.view();
    app.event(Ev::Edit(id, "B".into())); app.view();
    assert_eq!((app.ch["priorities"]["magic"].py(), app.ch["magic_type"].py()), ("B".into(), "".into()));
    app.ch.set("magic_type", "Adept"); app.ch["priorities"].set("magic", "E"); app.after_change(); app.view();
    app.event(Ev::Edit(id, "C".into())); app.view();
    assert_eq!(app.ch["magic_type"].py(), "Adept", "a type chosen deliberately stays");
    app.ch.set("magic_type", "Mundane"); app.ch["priorities"].set("magic", "E"); app.after_change(); app.view();
    app.event(Ev::Edit(tid, "Adept".into())); app.view();
    assert_eq!((app.ch["magic_type"].py(), app.ch["priorities"]["magic"].py()), ("Adept".into(), "".into()));
    // a Mundane's Magic & Resonance page is greyed out
    app.ch.set("method", "Point Buy"); app.ch.set("magic_type", "Mundane"); app.after_change();
    app.page = 5;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text.starts_with("Mundane: no magic or resonance")));
    assert!(ui.cells().iter().filter(|c| c.id != 0 && c.text != "Undo last Karma spend" && c.text != "Lock purchases…").all(|c| !c.enabled), "everything disabled");
    app.ch.set("magic_type", "Adept"); app.after_change();
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.id != 0 && c.enabled), "an Adept's page works");
}

#[test]
fn gear_rating_kept_in_range() {
    setup();
    let mut app = App::new(None);
    app.ch["gear"].push(d! {"name" => "Medkit, advanced", "rating" => 3, "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => "", "in_play" => false});
    app.after_change();
    app.page = 6;
    app.view();
    let spin = |app: &mut App| { let ui = app.page_pass(None); ui.cells().iter().find(|c| c.kind == ui::K_SPIN && c.hi == 6 && c.lo == 1).map(|c| c.id) };
    let id = spin(&mut app).expect("a Rating box limited to 1-6");
    app.event(Ev::Edit(id, "9".into())); app.view();
    assert_eq!(app.ch["gear"][0]["rating"].int(), 6, "typed above the maximum: the maximum");
    let id = spin(&mut app).unwrap();
    app.event(Ev::Edit(id, "0".into())); app.view();
    assert_eq!(app.ch["gear"][0]["rating"].int(), 1, "below the minimum: the minimum");
}

#[test]
fn quantity_always_one() {
    setup();
    assert!(rules::is_qty_one("Adapsin Therapy") && rules::is_qty_one("Fake SIN") && !rules::is_qty_one("Datajack") && !rules::is_qty_one("Medkit"));
    let mut app = App::new(None);
    let row = |n: &str, q: i64| d! {"name" => n, "rating" => 0, "qty" => q, "grade" => "", "capacity" => "", "contents" => "", "label" => "", "in_play" => false};
    app.ch["gear"].push(row("Adapsin Therapy", 1));
    app.ch["gear"].push(row("Datajack", 2));
    app.after_change();
    assert_eq!(app.r["gear"][0]["status"].s(), "OK");
    assert_eq!(app.r["gear"][1]["status"].s(), "OK", "a datajack keeps its quantity");
    // the Gear page draws a quantity box for the datajack only
    app.page = 6;
    app.view();
    let spins = app.page_pass(None).cells().iter().filter(|c| c.kind == ui::K_SPIN && c.hi == 999).count();
    assert_eq!(spins, 1);
    app.ch["gear"][0].set("qty", 2);
    app.after_change();
    assert_eq!(app.r["gear"][0]["status"].s(), "One per row (no quantity)");
}

#[test]
fn split_one_off_a_stack() {
    setup();
    let mut app = App::new(None);
    let row = |n: &str, q: i64, c: &str| d! {"name" => n, "rating" => "", "qty" => q, "grade" => "", "capacity" => "", "contents" => c, "label" => "", "in_play" => false};
    app.ch["gear"].push(row("Ares Predator VI", 3, ""));
    app.ch["gear"].push(row("Laser sight", 1, "Ares Predator VI"));
    app.ch["gear"].push(row("Ammo: Rifle, APDS (10 rounds)", 5, ""));          // nothing to customize: no split button
    app.after_change();
    assert!(rules::customizable(&app.ch["gear"][0]) && rules::customizable(&app.ch["gear"][1]) && !rules::customizable(&app.ch["gear"][2]));
    let total = app.r["gear_cost"].clone();
    // the button shows on the stack only
    app.page = 6;
    app.view();
    assert_eq!(app.page_pass(None).cells().iter().filter(|c| c.text == "⇲").count(), 1, "the pistols only, not the ammo");
    let id = find(&mut app, "⇲");
    app.event(Ev::Click(id)); app.view();
    let names: Vec<String> = app.ch["gear"].l().iter().map(|x| format!("{} x{}", x["name"].py(), x["qty"].py())).collect();
    assert_eq!(names, ["Ares Predator VI x2", "Laser sight x1", "Ares Predator VI x1", "Laser sight x1", "Ammo: Rifle, APDS (10 rounds) x5"], "the copy goes after the original's accessories, with its own copy of them");
    assert_eq!(rules::mounted_on(&app.ch).get(&1), Some(&0), "the laser sight stays on the original");
    assert_eq!(rules::mounted_on(&app.ch).get(&3), Some(&2), "and the copy has its own");
    assert_eq!(app.st.o_sel, Some(2), "the new row is selected");
    assert_eq!(app.r["gear_cost"], total, "same total");
    // what was paid in play is shared out
    let mut ch = app.ch.clone();
    ch["gear"][0].set("paid", 1001);
    let k = pages::split_one(&mut ch, 0).0;
    assert_eq!((ch["gear"][0]["qty"].int(), ch["gear"][0]["paid"].int(), ch["gear"][k]["paid"].int()), (1, 501, 500));
}

#[test]
fn fit_to_a_stack_and_merge() {
    setup();
    let mut app = App::new(None);
    let row = |n: &str, q: i64, c: &str| d! {"name" => n, "rating" => "", "qty" => q, "grade" => "", "capacity" => "", "contents" => c, "label" => "", "in_play" => false};
    app.ch["gear"].push(row("Ares Predator VI", 3, ""));
    app.after_change();
    let unit = |app: &App, k: usize| app.r["gear"][k]["unit"].num();
    // buying a silencer with the stack selected asks; "On all 3" fits one on each, priced 3 times
    app.page = 6; app.view();
    app.st.o_sel = Some(0); app.st.g_sel = Some("Silencer/suppressor".into());
    click(&mut app, "Add selected item");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Ask { title, .. }) if title == "Fit to a stack"));
    click(&mut app, "On all 3");
    assert_eq!(rules::mounted_on(&app.ch).get(&1), Some(&0));
    assert_eq!(app.r["gear"][1]["total"].num(), unit(&app, 1) * 3.0, "one silencer per pistol");
    // a laser sight with "Split one off": the pistol taken off the stack has the silencer too, and the laser sight
    app.st.o_sel = Some(0); app.st.g_sel = Some("Laser sight".into());
    click(&mut app, "Add selected item");
    click(&mut app, "Split one off");
    let names: Vec<String> = app.ch["gear"].l().iter().map(|x| format!("{} x{}", x["name"].py(), x["qty"].py())).collect();
    assert_eq!(names, ["Ares Predator VI x2", "Silencer/suppressor x1", "Ares Predator VI x1", "Silencer/suppressor x1", "Laser sight x1"]);
    let total = app.r["gear_cost"].clone();
    // rows that differ (the laser sight) can't be merged; take it off and they're identical again
    let ui = app.page_pass(None);
    assert_eq!(ui.cells().iter().filter(|c| c.text == "⇱").count(), 0);
    app.ch["gear"].lm().remove(4); app.after_change(); app.view();
    let id = find(&mut app, "⇱");
    app.event(Ev::Click(id)); app.view();
    let names: Vec<String> = app.ch["gear"].l().iter().map(|x| format!("{} x{}", x["name"].py(), x["qty"].py())).collect();
    assert_eq!(names, ["Ares Predator VI x3", "Silencer/suppressor x1"], "merged back, with one silencer row");
    assert!(app.r["gear_cost"] < total, "the laser sight is gone");
    // split, then merge: the same rows and the same total
    let before = app.ch["gear"].clone();
    let (k, _) = pages::split_one(&mut app.ch, 0);
    assert_eq!(pages::merge_rows(&mut app.ch, k), Some(0));
    assert_eq!(app.ch["gear"], before);
    // bought in play: the prices paid are shared out by a split and added up again by a merge
    for (k, p) in [(0usize, 7001i64), (1, 1502)] { app.ch["gear"][k].set("in_play", true); app.ch["gear"][k].set("paid", p); }
    let before = app.ch["gear"].clone();
    let (k, _) = pages::split_one(&mut app.ch, 0);
    assert_eq!((app.ch["gear"][0]["paid"].int(), app.ch["gear"][1]["paid"].int(), app.ch["gear"][k]["paid"].int(), app.ch["gear"][k + 1]["paid"].int()), (4668, 1002, 2333, 500));
    pages::merge_rows(&mut app.ch, k);
    assert_eq!(app.ch["gear"], before);
}

#[test]
fn only_worn_armor_counts() {
    setup();
    let mut app = App::new(None);
    let row = |n: &str| d! {"name" => n, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false};
    for n in ["Armor jacket", "Lined coat", "Helmet"] { app.ch["gear"].push(row(n)); }
    app.after_change();
    assert_eq!(app.r["armor_defense"].int(), 5, "no choice saved: worn (jacket 4 + helmet 1)");
    // jacket and coat both worn: the jacket sets Defense Rating, the coat is marked not counted (and the page says so)
    assert_eq!(app.r["gear"][0]["dr_note"].s(), "used");
    assert_eq!(app.r["gear"][1]["dr_note"].s(), "not counted");
    assert_eq!(app.r["gear"][2]["dr_note"].s(), "adds", "a helmet adds to it");
    // the Armor table has a Worn box per row; unticking the jacket leaves the coat as the best body armor
    app.page = 6; app.view();
    let ui = app.page_pass(None);
    let texts: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    assert!(texts.iter().any(|t| t == "used for DR") && texts.iter().any(|t| t == "not counted") && texts.iter().any(|t| t == "adds to DR"));
    let boxes: Vec<i32> = ui.cells().iter().filter(|c| c.kind == ui::K_CHECK && c.enabled && c.tip.contains("only what's worn counts")).map(|c| c.id).collect();
    assert_eq!(boxes.len(), 3);
    app.event(Ev::Edit(boxes[0], "0".into())); app.view();
    assert!(!rules::is_worn(&app.ch["gear"][0]));
    assert_eq!(app.r["armor_defense"].int(), 4, "coat 3 + helmet 1");
    assert!(app.r["gear"][0]["dr_note"].is_none(), "not worn: no note");
    assert_eq!(app.r["gear"][1]["dr_note"].s(), "used", "the only body armor worn is used");
    assert!(app.r["derived_how"]["Defense Rating (Body + armor)"].s().contains("Armor jacket +4: not counted (not worn)"));
    // a shield counts only while in use (Weapons table: In use box)
    app.ch["gear"].push(row("Riot shield")); app.after_change();
    assert_eq!(app.r["armor_defense"].int(), 6, "coat 3 + helmet 1 + shield 2");
    assert_eq!(app.r["gear"][3]["dr_note"].s(), "adds");
    app.view();
    let ui = app.page_pass(None);
    let b = ui.cells().iter().find(|c| c.kind == ui::K_CHECK && c.enabled && c.tip.starts_with("In use")).map(|c| c.id).expect("In use box");
    app.event(Ev::Edit(b, "0".into())); app.view();
    assert_eq!(app.r["armor_defense"].int(), 4, "shield not in use");
    assert!(app.r["derived_how"]["Defense Rating (Body + armor)"].s().contains("Riot shield +2: not counted (not in use)"));
}

#[test]
fn one_of_each_dr_item_worn() {
    setup();
    let mut app = App::new(None);
    let row = |n: &str| d! {"name" => n, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false};
    for n in ["Helmet", "Ballistic Mask", "Riot shield", "Ballistic shield"] { app.ch["gear"].push(row(n)); }
    app.after_change();
    let st = |app: &App, i: usize| app.r["gear"][i]["status"].py();
    assert_eq!(st(&app, 0), "Only one helmet or ballistic mask can be worn (they don't stack)", "the mask doesn't stack with a helmet (Firing Squad p.47)");
    assert_eq!(st(&app, 2), "OK", "two shields may count (Body Shop p.49)");
    // a deployed wrist shield is a third: all three flagged; retracted it's fine and adds nothing
    app.ch["gear"].push(d! {"name" => "Wrist shield", "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    app.after_change();
    // three count by default (the game master's ruling): all three add
    for i in [2, 3, 4] { assert_eq!(st(&app, i), "OK"); }
    assert_eq!((app.r["gear"][2]["dr_note"].py(), app.r["gear"][3]["dr_note"].py(), app.r["gear"][4]["dr_note"].py()),
               ("adds".into(), "adds".into(), "adds".into()));
    // set to two (Body Shop p.49): the wrist shield (+4) and the first hand shield (+2); no error
    let dr3 = app.r["armor_defense"].int();
    app.ch.set("shield_max", 2); app.after_change();
    for i in [2, 3, 4] { assert_eq!(st(&app, i), "OK"); }
    assert_eq!((app.r["gear"][2]["dr_note"].py(), app.r["gear"][3]["dr_note"].py(), app.r["gear"][4]["dr_note"].py()),
               ("adds".into(), "not counted".into(), "adds".into()));
    assert_eq!(app.r["armor_defense"].int(), dr3 - 2);
    let dr_out = app.r["armor_defense"].int();
    app.ch["gear"][4].set("worn", false); app.after_change();
    assert_eq!(st(&app, 4), "OK");
    assert_eq!(app.r["armor_defense"].int(), dr_out - 2, "retracted: the two hand shields count (+2 +2) instead of +4 +2");
    assert!(app.r["derived_how"]["Defense Rating (Body + armor)"].s().contains("Wrist shield +4: not counted (not deployed)"));
    // owning a spare is fine: take one of each off
    app.ch["gear"][0].set("worn", false); app.ch["gear"][3].set("worn", false); app.after_change();
    for i in 0..5 { assert_eq!(st(&app, i), "OK"); }
    // one wrist shield per arm
    app.ch["gear"].push(d! {"name" => "Cyberlimb: Arm (obvious)", "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "Left", "label" => "", "in_play" => false});
    app.ch["gear"][4].set("contents", "Cyberlimb: Arm (obvious)");
    app.ch["gear"].push(d! {"name" => "Wrist shield", "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => "Cyberlimb: Arm (obvious)", "label" => "", "in_play" => false, "worn" => false});
    app.after_change();
    assert_eq!(st(&app, 4), "Only one wrist shield per arm (Body Shop p.49)");
    assert_eq!(st(&app, 6), "Only one wrist shield per arm (Body Shop p.49)");
    // two worn in one row
    app.ch["gear"].lm().truncate(5); app.ch["gear"][4].set("contents", "");
    app.ch["gear"][1].set("qty", 2); app.after_change();
    assert_eq!(st(&app, 1), "Only one helmet or ballistic mask can be worn (they don't stack)");
}

#[test]
fn going_mundane_removes_magic() {
    // choosing Mundane / priority E removes the magic (giving back its cost), asking first if there is any (user's request, Dec 2026)
    setup();
    let mut app = App::new(None);
    app.ch.set("magic_type", "Full Magician"); app.ch["priorities"].set("magic", "B");
    app.ch["magic"].set("tradition", rules::TRADITIONS[0]);
    app.ch["magic"]["spells"].push("Manabolt");
    app.ch["skills"]["Sorcery"].set("pts", 4);
    app.ch["skills"]["Astral"].set("pts", 2);
    app.ch["attributes"]["Magic/Resonance"].set("adj", 2);
    app.ch["attributes"]["Body"].set("pts", 3);
    app.ch["positive"].push(d! {"name" => "Mentor Spirit", "detail" => "", "level" => "", "override" => ""});
    app.ch["positive"].push(d! {"name" => "Astral Chameleon", "detail" => "", "level" => "", "override" => ""});
    app.ch["gear"].push(d! {"name" => "Power focus", "rating" => 1, "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    app.after_change();
    assert_eq!(app.r["gear"][0]["status"].py(), "OK", "a magician may have a focus");
    app.page = 0;
    let ui = shown(&mut app);
    let cells: Vec<_> = ui.cells().into_iter().cloned().collect();
    let at = cells.iter().position(|c| c.text == "Magic / Resonance (rating)").expect("magic priority row");
    let id = cells[at + 1..].iter().find(|c| c.id != 0).unwrap().id;
    app.event(Ev::Edit(id, "E".into())); app.view();
    let asked = match app.dialogs.last() { Some(Dlg::Ask { title, text, .. }) if title == "Make the character Mundane?" => text.clone(), _ => panic!("asked first") };
    for w in ["1 spell", "Tradition", "Sorcery skill", "Astral skill", "Points / Karma in Magic / Resonance", "Quality: Mentor Spirit"] { assert!(asked.contains(w), "{w} in {asked}"); }
    assert_eq!(app.ch["priorities"]["magic"].py(), "B", "nothing changes until answered");
    click(&mut app, "Cancel");
    assert_eq!((app.ch["priorities"]["magic"].py(), app.ch["magic_type"].py()), ("B".into(), "Full Magician".into()));
    assert_eq!(app.ch["magic"]["spells"].l().len(), 1);
    app.event(Ev::Edit(id, "E".into())); app.view();
    click(&mut app, "Make Mundane");
    assert_eq!((app.ch["priorities"]["magic"].py(), app.ch["magic_type"].py()), ("E".into(), "Mundane".into()));
    assert!(app.ch["magic"]["spells"].l().is_empty() && !app.ch["magic"]["tradition"].truthy());
    assert_eq!((app.ch["skills"]["Sorcery"]["pts"].int(), app.ch["skills"]["Astral"]["pts"].int()), (0, 0));
    assert_eq!(app.ch["attributes"]["Magic/Resonance"]["adj"].int(), 0);
    assert_eq!(app.ch["attributes"]["Body"]["pts"].int(), 3, "other things stay");
    let names: Vec<String> = app.ch["positive"].l().iter().map(|q| q["name"].py()).collect();
    assert_eq!(names, vec!["Astral Chameleon".to_string()], "the magic-only quality goes, one anyone may take stays");
    assert_eq!(app.ch["gear"].l().len(), 1, "gear is kept");
    assert_eq!(app.r["gear"][0]["status"].py(), "Foci only work for the Awakened");
    // a magic-only quality added back is flagged
    app.ch["positive"].push(d! {"name" => "Focused Concentration", "detail" => "", "level" => 1, "override" => ""});
    app.after_change();
    assert_eq!(app.r["positive"][1]["status"].py(), "Needs Magic or Resonance");
    // a stack of two shields in use: both count (+2 each)
    let dr0 = app.r["armor_defense"].int();
    app.ch["gear"].push(d! {"name" => "Riot shield", "rating" => "", "qty" => 2, "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    app.after_change();
    assert_eq!(app.r["armor_defense"].int(), dr0 + 4);
    app.ch["gear"][1].set("qty", 3); app.after_change();
    assert_eq!(app.r["armor_defense"].int(), dr0 + 6, "three count by default (the game master's ruling)");
    app.ch["gear"][1].set("qty", 4); app.after_change();
    assert_eq!(app.r["gear"][1]["status"].py(), "OK", "a fourth isn't an error");
    assert_eq!(app.r["armor_defense"].int(), dr0 + 6, "but only three count");
    assert_eq!(app.r["gear"][1]["dr_note"].py(), "adds (3 of 4 count)");
    app.ch.set("shield_max", 2); app.ch["gear"][1].set("qty", 3); app.after_change();
    assert_eq!(app.r["armor_defense"].int(), dr0 + 4, "set to two: only two count");
    assert_eq!(app.r["gear"][1]["dr_note"].py(), "adds (2 of 3 count)");
    assert!(app.r["derived_how"]["Defense Rating (Body + armor)"].s().contains("Riot shield x3 +4 (2 of 3 count"));
    // at most two wrist shields (game master's ruling), deployed or not
    let ws = |arm: &str| d! {"name" => "Wrist shield", "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => arm, "label" => "", "in_play" => false, "worn" => false};
    app.ch["gear"].push(ws("")); app.ch["gear"].push(ws("")); app.after_change();
    assert_eq!(app.r["gear"][2]["status"].py(), "OK");
    app.ch["gear"].push(ws("")); app.after_change();
    for i in [2, 3, 4] { assert_eq!(app.r["gear"][i]["status"].py(), "At most 2 wrist shields (game master's ruling)"); }
    app.ch.set("shield_max", "");
    app.ch["gear"].lm().truncate(1); app.ch["positive"].lm().truncate(1); app.after_change();
    assert!(rules::magic_to_remove(&app.ch).is_empty());
    // nothing magic: no question; an Astral Explorer keeps the Astral skill and Magic points (Deus ex Arcana p.116)
    app.ch.set("magic_type", "Adept"); app.ch["priorities"].set("magic", "C");
    app.ch["positive"].push(d! {"name" => "Astral Explorer", "detail" => "", "level" => 1});
    app.ch["skills"]["Astral"].set("pts", 2); app.ch["attributes"]["Magic/Resonance"].set("adj", 1);
    app.after_change(); app.view();
    let n0 = app.dialogs.len();
    app.event(Ev::Edit(id, "E".into())); app.view();
    assert_eq!(app.dialogs.len(), n0, "nothing to remove: no question");
    assert_eq!(app.ch["magic_type"].py(), "Mundane");
    assert_eq!((app.ch["skills"]["Astral"]["pts"].int(), app.ch["attributes"]["Magic/Resonance"]["adj"].int()), (2, 1));
    // the Skills page doesn't show a Mundane the skills they can't have (user's request, Dec 2026); Astral stays for an Explorer
    app.page = 2;
    let has = |app: &mut App, t: &str| shown(app).cells().iter().any(|c| c.text == t);
    assert!(!has(&mut app, "Sorcery") && !has(&mut app, "Tasking") && has(&mut app, "Astral") && has(&mut app, "Firearms"));
    app.ch["positive"].lm().clear(); app.ch["skills"]["Astral"].set("pts", 0); app.after_change();
    assert!(!has(&mut app, "Astral"), "no Explorer: Astral hidden too");
    app.ch["skills"]["Sorcery"].set("pts", 1); app.after_change();
    assert!(has(&mut app, "Sorcery"), "a skill with points in it (an older file) still shows, so it can be fixed");
    app.ch.set("magic_type", "Full Magician"); app.ch["skills"]["Sorcery"].set("pts", 0); app.after_change();
    assert!(has(&mut app, "Sorcery") && !has(&mut app, "Tasking"), "a magician: no technomancer skill");
    // the Magic & Resonance page isn't listed for a Mundane, can't be opened, and a Mundane on it goes to the first page
    let navp = |app: &mut App| app.view()["nav"].as_array().unwrap().iter().map(|n| n["p"].as_u64().unwrap() as usize).collect::<Vec<_>>();
    assert!(navp(&mut app).contains(&MAGIC_PAGE));
    app.page = MAGIC_PAGE; app.view();
    app.ch.set("magic_type", "Mundane"); app.after_change();
    assert_eq!(app.view()["page"], 0, "moved off the hidden page");
    assert!(!navp(&mut app).contains(&MAGIC_PAGE) && navp(&mut app).contains(&(MAGIC_PAGE + 1)), "{:?}", navp(&mut app));
    app.menu(&format!("page:{MAGIC_PAGE}"));
    assert_eq!(app.page, 0, "page:5 refused");
    app.menu(&format!("page:{}", MAGIC_PAGE + 1));
    assert_eq!(app.page, MAGIC_PAGE + 1, "the pages after it keep their numbers");
}

/// Damage Resistance (soak, Core p.105): Body; bone lacing / density add against physical damage only; Stone Bones +1 die; the game
/// master's ruling `soak_armor` (off by default) rolls the armor part of Defense Rating instead of Body when it's above 0
#[test]
fn soak_body_and_armor_ruling() {
    setup();
    let mut ch = rules::new_character();
    ch.set("metatype", "Human");
    ch["attributes"]["Body"].set("adj", 0); ch["attributes"]["Body"].set("pts", 3);
    let row = |n: &str, r: V| d! {"name" => n, "rating" => r, "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false};
    let soak = |ch: &V| { let r = rules::compute(ch); (r["derived"]["Damage Resistance vs Physical (soak)"].int(), r["derived"]["Damage Resistance vs Stun (soak)"].int(),
                                                       r["attrs"]["Body"]["augmented"].int(), r["armor_defense"].int()) };
    let (p, s, body, _) = soak(&ch);
    assert_eq!((p, s), (body, body), "by the book: Body");
    ch["gear"].push(row("Bone lacing (titanium)", V::from("")));
    ch["gear"].push(row("Armor jacket", V::from("")));
    ch["positive"].push(d! {"name" => "Stone Bones", "detail" => "", "level" => "", "override" => ""});
    let (p, s, body, _) = soak(&ch);
    assert_eq!((p, s), (body + 3, body + 1), "titanium lacing +2 vs physical only, Stone Bones +1 both");
    ch.set("soak_armor", true);
    let (p, s, _, armor) = soak(&ch);
    assert!(armor > 0);
    assert_eq!((p, s), (armor - 2 + 3, armor - 2 + 1), "the ruling: armor's DR instead of Body (not the lacing's own +2, Core p.287)");
    assert!(rules::compute(&ch)["derived_how"]["Damage Resistance vs Physical (soak)"].s().contains("game master's ruling"));
    ch["gear"][1].set("worn", false);
    let (p, _, body, armor) = soak(&ch);
    assert_eq!((armor, p), (2, body + 3), "no armor worn: back to Body (bone lacing's +2 Defense isn't armor)");
}

/// The game master's optional rules (builder/gm_rules.py; user's request, Dec 2026): all off by default; Turn all on / off; the
/// rules that change the build (condition monitors, Loyalty 0 contacts, Group Membership, alternate SIN qualities, banned options,
/// expanded specializations) and the figures the "show" rules add
#[test]
fn gm_optional_rules() {
    setup();
    let mut ch = rules::new_character();
    ch.set("metatype", "Human");
    ch["attributes"]["Body"].set("adj", 0); ch["attributes"]["Body"].set("pts", 5);          // Body 6
    let r = rules::compute(&ch);
    let n_rules = rules::gm_rules().len();
    assert!(n_rules == 20 && r["gm_in_use"].l().is_empty() && r["gm_show"].l().is_empty(), "all off by default");
    assert_eq!(r["derived"]["Physical boxes"].int(), 11, "8 + 6/2");
    let karma0 = r["karma"]["remaining"].clone();
    // Turn all on / Turn all off
    pages::set_all_gm(&mut ch, true, None);
    let r = rules::compute(&ch);
    assert_eq!(r["gm_in_use"].l().len(), n_rules);
    assert_eq!(r["derived"]["Physical boxes"].int(), 12, "alternative condition monitors: 6 + Body");
    assert!(r["derived_how"]["Physical boxes"].s().contains("optional rule"));
    assert!(r["gm_show"].l().iter().any(|x| x[0].s() == "Bleeding threshold" && x[1].s().contains("more than 6")));
    assert!(r["gm_show"].l().iter().any(|x| x[0].s() == "Social condition monitor" && x[1].s().starts_with("9 boxes")), "8 + Willpower 1 ÷ 2");
    assert!(crate::sheet::html_sheet(&ch, &r, "test").contains(">Social<"), "printed sheet: Social boxes");
    pages::set_all_gm(&mut ch, false, None);
    assert!(rules::compute(&ch)["gm_in_use"].l().is_empty());
    // the books' rules and the house rules turned on apart
    let n_book = rules::gm_rules().iter().filter(|g| g["origin"].s() == "book").count();
    assert!(n_book > 10 && n_book < n_rules);
    pages::set_all_gm(&mut ch, true, Some("book"));
    let r = rules::compute(&ch);
    assert_eq!(r["gm_in_use"].l().len(), n_book);
    assert_eq!(r["derived"]["Physical boxes"].int(), 11, "alternative condition monitors are a house rule: still off");
    pages::set_all_gm(&mut ch, true, Some("house"));
    pages::set_all_gm(&mut ch, false, Some("book"));
    assert_eq!(rules::compute(&ch)["gm_in_use"].l().len(), n_rules - n_book);
    pages::set_all_gm(&mut ch, false, None);
    // unrestricted skill ranks: no maximum in play (only Karma)
    ch["skills"]["Athletics"].set("pts", 6);
    ch["career"].set("finished", true);
    ch["career"].set("karma_log", V::List(vec![d! {"date" => "", "reason" => "run", "earned" => 200, "type" => "Active skill", "what" => "Athletics", "from" => "", "to" => 10, "override" => ""}]));
    let kst = |ch: &V| rules::compute(ch)["career"]["karma_rows"][0]["status"].py();
    assert!(kst(&ch).starts_with("Above skill max"));
    pages::set_gm(&mut ch, "unrestricted_skills", true);
    assert_eq!(kst(&ch), "OK");
    let r = rules::compute(&ch);
    let tip = rules::career_raise(&ch, &r, "skill", "Athletics").2;
    assert!(tip.starts_with("Up: 11 costs 55"), "rank 10 can go on up: {tip}");
    pages::set_all_gm(&mut ch, false, None);
    ch["career"].set("finished", false); ch["career"].set("karma_log", V::list()); ch["skills"]["Athletics"].set("pts", 0);
    // one rule at a time; with every rule on from a file (gm_all), switching one off keeps the others
    ch.set("gm_all", true);
    pages::set_gm(&mut ch, "bleeding", false);
    let r = rules::compute(&ch);
    assert_eq!(r["gm_in_use"].l().len(), n_rules - 1);
    pages::set_all_gm(&mut ch, false, None);
    // Loyalty 0 contacts: 1 Karma each, no contact points, up to Charisma + 2
    ch["contacts"].push(d! {"name" => "Barkeep", "role" => "bar", "connection" => 1, "loyalty" => 0});
    let st = |ch: &V| rules::compute(ch)["contacts"][0]["status"].py();
    assert_eq!(st(&ch), "Connection and Loyalty at least 1");
    pages::set_gm(&mut ch, "loyalty0", true);
    let r = rules::compute(&ch);
    assert_eq!((st(&ch), r["contact_pts"].int()), ("OK".to_string(), 0));
    assert_eq!(&karma0 - &r["karma"]["remaining"], V::Int(1), "1 Karma");
    for i in 0..4 { ch["contacts"].push(d! {"name" => format!("L{i}"), "role" => "x", "connection" => 1, "loyalty" => 0}); }
    assert_eq!(st(&ch), "At most Charisma + 2 Loyalty 0 contacts", "Charisma 1: at most 3");
    ch.set("contacts", V::list());
    // Group Membership: needs its rule; 2 Karma per level off each initiation grade
    ch.set("magic_type", "Adept"); ch.set("initiation", 2);
    let cost = |ch: &V| rules::compute(ch)["init_cost"].int();
    assert_eq!(cost(&ch), 23);
    ch["positive"].push(d! {"name" => "Group Membership", "detail" => "", "level" => 2, "override" => ""});
    let qst = |ch: &V| rules::compute(ch)["positive"][0]["status"].py();
    assert!(qst(&ch).starts_with("Optional rule"));
    pages::set_gm(&mut ch, "group_membership", true);
    assert_eq!((qst(&ch), cost(&ch)), ("OK".to_string(), 23 - 2 * 2 * 2));
    // banned options: Infected flagged
    ch["positive"].push(d! {"name" => "Infected: Ghoul", "detail" => "", "level" => "", "override" => ""});
    let ist = |ch: &V| rules::compute(ch)["positive"][1]["status"].py();
    assert!(!ist(&ch).starts_with("Banned"));
    pages::set_gm(&mut ch, "banned_options", true);
    assert!(ist(&ch).starts_with("Banned"));
    let nst = |ch: &V| rules::compute(ch)["negative"][0]["status"].py();
    // Criminal SINner (alternate SIN qualities): 3 more contact points
    ch.set("negative", V::List(vec![d! {"name" => "SINner (Criminal)", "detail" => "", "level" => "", "override" => ""}]));
    assert!(nst(&ch).starts_with("Optional rule"));
    let avail0 = rules::compute(&ch)["contact_avail"].int();
    pages::set_gm(&mut ch, "alt_sin", true);
    assert_eq!((nst(&ch), rules::compute(&ch)["contact_avail"].int()), ("OK".to_string(), avail0 + 3));
}

#[test]
fn generate_page_choices() {
    // Generate Character page: archetype dropdown or Random; the character's name, concept, metatype, magic type and creation
    // method with their Random buttons (the Identity page's rows); the settings generation follows
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch.set("prime", true);
    app.after_change();
    app.page = PAGES.len() - 1;
    assert_eq!(PAGES[app.page], "Generate Character");
    let ui = shown(&mut app);
    let texts: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    assert!(texts.iter().any(|t| t == "Prime runner: Yes, starting Karma 100"), "prime runner shown");
    assert!(texts.iter().any(|t| t.starts_with("Optional rules on: none")));
    assert!(texts.iter().any(|t| t == "Character name") && !texts.iter().any(|t| t == "Player"), "identity rows, no player");
    let randoms: Vec<i32> = ui.cells().iter().filter(|c| c.text == "Random" && c.id != 0).map(|c| c.id).collect();
    assert_eq!(randoms.len(), 6, "archetype, name, concept, metatype, magic type, method");
    app.event(Ev::Click(randoms[0])); app.view();
    assert!(app.st.gen_arch.unwrap() < super::generate::ARCHETYPES.len());
    let name = app.ch["name"].py();
    app.event(Ev::Click(randoms[1])); app.view();
    assert_ne!(app.ch["name"].py(), name, "a random name here too");
    assert_eq!(app.st.name_hist, vec![name.clone()], "the same Undo history as the Identity page");
    let ui = shown(&mut app);
    let combo_with = |o: &str| ui.cells().iter().find(|c| c.kind == super::ui::K_COMBO && c.opts.iter().any(|x| x == o)).map(|c| c.id).expect(o);
    let (arch, method) = (combo_with(&super::generate::label(3)), combo_with("Point Buy"));
    app.event(Ev::Edit(arch, super::generate::label(3))); app.view();
    assert_eq!(app.st.gen_arch, Some(3));
    app.event(Ev::Edit(method, "Point Buy".into())); app.view();
    assert_eq!(app.ch["method"].s(), "Point Buy", "the character's own creation method");
    app.page = 0;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.kind == super::ui::K_COMBO && c.value == "Point Buy"), "and the Identity page shows it");
    assert_eq!(super::generate::label(0), "Adept (Core p.81)");
    assert_eq!(super::generate::label(36), "Occult Investigator (not from a book)");
}

#[test]
fn runner_name_words() {
    // names.rs: 21 categories of at least 50 words (lists may grow), each word in one category only
    use super::names::*;
    assert_eq!(CATEGORIES.len(), 21);
    let mut seen = std::collections::HashSet::new();
    for (title, ws) in CATEGORIES {
        assert!(ws.len() >= 50, "{title}");
        for w in ws.iter() { assert!(seen.insert(w.to_lowercase()), "{w} twice"); }
    }
    assert!(is_book_handle("Steel") && !is_book_handle("Steel Moth") && MATERIALS.contains(&"Steel"), "a handle can still be a word");
}

#[test]
fn random_name_and_undo() {
    // Identity page: Random puts a runner name in the name box; Undo goes back, up to 10 names
    setup();
    let mut app = App::new(None);
    app.ch.set("name", "Original");
    app.after_change();
    app.page = 0;
    let mut seen = vec!["Original".to_string()];
    for _ in 0..12 {
        click(&mut app, "Random");
        let n = app.ch["name"].py();
        assert!(!n.is_empty() && !seen.contains(&n), "a new name each time: {n}");
        assert!(!super::names::is_book_handle(&n));
        seen.push(n);
    }
    assert_eq!(app.st.name_hist.len(), pages::NAME_HISTORY, "the last 10 kept");
    for k in 0..10 { click(&mut app, "Undo"); assert_eq!(app.ch["name"].py(), seen[11 - k]); }
    assert!(app.st.name_hist.is_empty());
    let id = find(&mut app, "Undo");
    let ui = shown(&mut app);
    assert!(!ui.cells().iter().find(|c| c.id == id).unwrap().enabled, "nothing more to undo");
    assert_eq!(app.ch["name"].py(), seen[2], "10 back from the 12th name");
    // many names: one word or two, from all categories
    let names: Vec<String> = (0..300).map(|_| super::names::random_name(&[])).collect();
    assert!(names.iter().any(|n| n.contains(' ')) && names.iter().any(|n| !n.contains(' ')));
    let distinct: std::collections::HashSet<_> = names.iter().collect();
    assert!(distinct.len() > 280, "varied: {}", distinct.len());
    // creation finished: no Random / Undo beside the name (on either page); the name can still be typed
    app.ch["career"].set("finished", true);
    app.after_change();
    for p in [0, PAGES.len() - 1] {
        app.page = p;
        let ui = shown(&mut app);
        assert!(!ui.cells().iter().any(|c| c.text == "Undo"), "page {p}: no Undo");
        assert_eq!(ui.cells().iter().filter(|c| c.text == "Random" && c.id != 0).count(), if p == 0 { 0 } else { 4 }, "page {p}");          // the Generate page: no method row in play
    }
}

#[test]
fn random_identity_choices() {
    // Generate page: Random beside concept / role, metatype, magic type and creation method (no undo for these); the
    // Identity page has only the name's Random; the Generate page is hidden from the navigation for now
    setup();
    let mut app = App::new(None);
    let randoms = |app: &mut App| -> Vec<i32> { shown(app).cells().iter().filter(|c| c.text == "Random" && c.id != 0).map(|c| c.id).collect() };
    app.page = 0;
    assert_eq!(randoms(&mut app).len(), 1, "Identity page: the name's Random only");
    // no Magic / Resonance type yet: Magic & Resonance and Transhumanism are both listed
    // (not Life Path: its page isn't listed)
    assert!(app.view()["nav"].as_array().unwrap().len() == SHOWN_PAGES && SHOWN_PAGES == PAGES.len() - 1, "every page but Life Path");
    app.page = PAGES.len() - 1;
    assert_eq!(randoms(&mut app).len(), 6, "archetype, name, concept, metatype, magic type, method");
    let names: Vec<&str> = super::generate::ARCHETYPES.iter().map(|a| a.0).collect();
    app.ch["priorities"].set("metatype", "A");          // Priority A: metatypes available at A only
    app.after_change();
    for _ in 0..20 {
        let ids = randoms(&mut app);
        let (concept, meta, method) = (app.ch["concept"].py(), app.ch["metatype"].py(), app.ch["method"].py());
        app.event(Ev::Click(ids[2])); app.view();
        assert!(names.contains(&app.ch["concept"].s()) && app.ch["concept"].py() != concept, "an archetype, a new one");
        app.ch.set("method", if rules::METHODS.contains(&method.as_str()) && method != "Point Buy" && method != "Life Path" { method.as_str() } else { "Priority" });          // Point Buy, Life Path: any metatype
        app.after_change();
        let method = app.ch["method"].py();
        let ids = randoms(&mut app);
        app.event(Ev::Click(ids[3])); app.view();
        let m = app.ch["metatype"].py();
        assert!(m != meta && !rules::data().metatype[m.as_str()]["A"].is_none(), "{m} at priority A");
        let ids = randoms(&mut app);
        app.event(Ev::Click(ids[5])); app.view();
        assert!(rules::METHODS.contains(&app.ch["method"].s()) && app.ch["method"].py() != method);
    }
    // magic type: goes through the same steps as the dropdown (Mundane with nothing to remove just happens)
    app.ch.set("method", "Priority");
    app.after_change();
    let mut kinds = std::collections::HashSet::new();
    for _ in 0..40 {
        let ids = randoms(&mut app);
        let was = app.ch["magic_type"].py();
        app.event(Ev::Click(ids[4])); app.view();
        let now = app.ch["magic_type"].py();
        assert!(now != was && rules::magic_types().contains(&now), "{was} -> {now}");
        if was == "Mundane" && app.ch["priorities"]["magic"].s() == "E" { panic!("priority E left on a magic type"); }
        kinds.insert(now);
    }
    assert!(kinds.len() >= 5, "several types: {kinds:?}");
}

#[test]
fn creation_only_text_hidden_in_career() {
    // totals and help that only mean something while building the character aren't shown once creation is finished
    // (user's request, Dec 2026)
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch.set("magic_type", "Full Magician");
    app.after_change();
    let page_has = |app: &mut App, p: usize, t: &str| { app.page = p; shown(app).cells().iter().any(|c| c.text.contains(t)) };
    let lines: [(usize, &str); 12] = [(0, "Method total:"), (1, "Attribute points used / available:"), (2, "Skill points used / available"), (2, "extra Karma"),
        (3, "qualities · cost"), (4, "Points used / available"), (5, "Allowed"), (6, "Nuyen available"), (5, "Karma cost:"),
        (5, "Karma cost:"), (8, "Karma remaining"), (9, "Finish creation once")];
    for (p, t) in lines { assert!(page_has(&mut app, p, t), "creation: page {p} shows {t:?}"); }
    app.ch["career"].set("finished", true);
    app.after_change();
    for (p, t) in lines { assert!(!page_has(&mut app, p, t), "career: page {p} still shows {t:?}"); }
    for (p, t) in [(1, "In play (Core p.69)"), (2, "In play (Core p.69)"), (6, "Nuyen balance"), (8, "Karma available"), (9, "Log Karma earned")] {
        assert!(page_has(&mut app, p, t), "career: page {p} shows {t:?}");
    }
}

#[test]
fn condition_monitors_of_gear() {
    // vehicles / drones: Body / 2 + 8 (Core p.201); Matrix devices: Device Rating / 2 rounded up + 8 (Core p.174) (user's request, Dec 2026)
    setup();
    let mut ch = rules::new_character();
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![it("Transys Avalon", "", 0), it("Erika MCD-6", "", 0), it("Core", "", 3), it("RCC: Proteus Poseidon", "", 0),
                           it("Dodge Scoot", "", 0), it("Increased Structural Integrity", "Dodge Scoot", 2), it("Katana", "", 0)];
    let r = rules::compute(&ch);
    let cm = |k: usize| (r["gear"][k]["cm_kind"].py(), r["gear"][k]["cm"].int());
    assert_eq!(cm(0), ("Matrix".into(), 11), "Device Rating 6: 3 + 8");
    assert_eq!(cm(1), ("Matrix".into(), 9), "Device Rating 1: 1 + 8");
    assert_eq!(cm(2), ("Matrix".into(), 10), "a custom deck's Core: its Rating");
    assert_eq!(cm(3), ("Matrix".into(), 11), "an RCC");
    let body = rules::data().gear["Dodge Scoot"]["stats"].s().split("Body ").nth(1).unwrap().split(|c: char| !c.is_ascii_digit()).next().unwrap().parse::<i64>().unwrap() + 2;
    assert_eq!(cm(4), ("damage".into(), (body + 1) / 2 + 8), "a vehicle: Body with Increased Structural Integrity");
    assert!(r["gear"][5]["cm"].is_none() && r["gear"][6]["cm"].is_none(), "mods and weapons have none");
    assert!(r["gear"][0]["notes"].s().contains("Matrix condition monitor 11"));
    let html = crate::sheet::html_sheet(&ch, &r, "test");
    assert!(html.contains("Gear condition monitors") && html.contains(&"☐".repeat(11)));
}

#[test]
fn condition_page_tracks_damage() {
    // the Condition page (user's request, Dec 2026): Physical / Stun / Overflow with the Core p.38 rules, and gear monitors
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = PAGES.iter().position(|p| *p == "Condition").unwrap();
    assert!(app.page_shown(app.page), "listed in the navigation");
    app.view();
    assert!(app.ch["condition"].is_none(), "opening the page changes nothing");
    let (pm, sm) = (app.r["derived"]["Physical boxes"].int(), app.r["derived"]["Stun boxes"].int());
    // Stun past a full monitor becomes Physical, Physical past a full monitor becomes Overflow
    app.st.c_amount = sm + 2;
    click(&mut app, "Stun");
    assert_eq!((app.ch["condition"]["stun"].int(), app.ch["condition"]["physical"].int()), (sm, 2));
    let r = app.r.clone();
    condition::take(&mut app.ch, &r, pm, true);
    assert_eq!((app.ch["condition"]["physical"].int(), app.ch["condition"]["overflow"].int()), (pm, 2));
    app.after_change();
    let cells: Vec<String> = shown(&mut app).cells().iter().map(|c| c.text.clone()).collect();
    assert!(cells.iter().any(|t| t.starts_with("Dying")), "Overflow: dying");
    click(&mut app, "Heal all");
    assert_eq!((app.ch["condition"]["stun"].int(), app.ch["condition"]["physical"].int(), app.ch["condition"]["overflow"].int()), (0, 0, 0));
    // wound modifier: a full row of three on each monitor is -2; High Pain Tolerance -1; a damage compensator ignores boxes
    let mut ch = rules::new_character();          // (the example has High Pain Tolerance)
    assert_eq!(condition::wound_modifier(&ch, 3, 3).0, 2);
    assert_eq!(condition::wound_modifier(&ch, 8, 2).0, 2);
    ch["positive"].push(d! {"name" => "High Pain Tolerance", "detail" => "", "level" => "", "override" => ""});
    assert_eq!(condition::wound_modifier(&ch, 3, 3).0, 1);
    ch["gear"].push(d! {"name" => "Damage compensator", "rating" => 2, "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    assert_eq!(condition::wound_modifier(&ch, 3, 3).0, 0, "ignores 2 boxes: one row left, less 1");
    ch["positive"].lm().pop();
    ch["negative"].push(d! {"name" => "Low Pain Tolerance", "detail" => "", "level" => "", "override" => ""});
    assert_eq!(condition::wound_modifier(&ch, 6, 6).0, 4, "one box ignored on each track: 5 and 5 = 2 rows, doubled");
    // a commlink's Matrix monitor: -1 per 3 boxes, bricked when full
    app.ch["gear"].push(d! {"name" => "Transys Avalon", "rating" => 0, "qty" => "", "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    let k = app.ch["gear"].len() - 1;
    app.ch["gear"][k].set("damage", 6);
    app.after_change();
    let cells: Vec<String> = shown(&mut app).cells().iter().map(|c| c.text.clone()).collect();
    assert!(cells.iter().any(|t| t == "-2 on tests using it"), "{cells:?}");
    app.ch["gear"][k].set("damage", 11);
    app.after_change();
    let cells: Vec<String> = shown(&mut app).cells().iter().map(|c| c.text.clone()).collect();
    assert!(cells.iter().any(|t| t.starts_with("Bricked")));
}

#[test]
fn matrix_page_pools_and_agents() {
    // the Matrix page (user's request, Dec 2026): skill + attribute for each Matrix action (Core p.180-184), defense pools with
    // the persona's attributes, and an agent's pools (Hack & Slash p.60: its Rating as skills and attributes)
    setup();
    let mut app = App::new(None);
    let mut ch = rules::new_character();
    ch.set("manual", true);
    for a in ["Logic", "Intuition", "Willpower", "Charisma", "Reaction"] { ch["attributes"][a].set("set", 5); }
    ch["skills"]["Cracking"].set("set", 4);
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![it("Erika MCD-6", "", 0), it("Cyberjack 2", "", 0), it("Agent", "Erika MCD-6", 1)];
    app.ch = ch; app.after_change();
    let (ch, r) = (app.ch.clone(), app.r.clone());
    assert_eq!(matrix::pool(&ch, &r, "Cracking", "Logic"), Some(9));
    assert_eq!(matrix::pool(&ch, &r, "Electronics", "Intuition"), Some(4), "untrained: the attribute - 1");
    let (at, sl, dp, fw, dr, _) = matrix::persona(&ch, &r);
    assert_eq!((at, sl, dp, fw, dr), (4, 3, 5, 4, 1), "deck A/S 4/3, cyberjack D/F 5/4");
    app.page = PAGES.iter().position(|p| *p == "Matrix").unwrap();
    assert!(app.page_shown(app.page));
    let cells: Vec<String> = shown(&mut app).cells().iter().map(|c| c.text.clone()).collect();
    assert!(app.ch["matrix"].is_none(), "opening the page changes nothing");
    for want in ["Brute Force", "Data Spike", "Tarpit", "Willpower + Firewall", "Agent (Rating 1) · on Erika MCD-6", "Teamwork hits", "Attack Rating"] {
        assert!(cells.iter().any(|t| t.contains(want)), "page shows {want:?}");
    }
    assert!(cells.iter().any(|t| t.starts_with("Matrix initiative: AR 10 + 1D6 · VR cold sim 10 + 3D6")), "cyberjack +1D6 in VR");
    // an override and a technomancer's living persona (Charisma, Intuition, Logic, Willpower)
    app.ch.set("matrix", d! {"firewall" => 7});
    assert_eq!(matrix::persona(&app.ch, &app.r).3, 7);
    app.ch.set("matrix", V::None);
    app.ch.set("magic_type", "Technomancer"); app.after_change();
    let p = matrix::persona(&app.ch, &app.r);
    assert_eq!((p.0, p.1, p.2, p.3), (5, 5, 5, 5));
}

#[test]
fn surge_collective_adds_racial_qualities_and_karma() {
    // SURGE collectives (user's request, Dec 2026; Sixth World Companion p.117): chosen with the metatype, cost their Karma,
    // and their qualities are racial rows after the metatype's
    setup();
    let mut app = App::new(None);
    let mut ch = rules::new_character();
    ch.set("metatype", "Human");
    app.ch = ch; app.after_change();
    let (k0, n0) = (app.r["karma"]["remaining"].int(), app.r["racial"].l().len());
    app.ch.set("collective", "Kali-Ani"); app.after_change();
    assert_eq!(app.r["karma"]["remaining"].int(), k0 - 15, "Kali-Ani costs 15 Karma");
    let racial = app.r["racial"].l();
    assert_eq!(racial.len(), n0 + 6);
    let shiva = racial.iter().find(|q| q["name"].s() == "Shiva Arms").expect("Shiva Arms is racial");
    assert_eq!((shiva["level"].int(), shiva["type"].s(), shiva["page"].s()), (3, "Positive", "Companion p.126"));
    assert!(racial.iter().any(|q| q["name"].s() == "Unusual Hair" && q["detail"].s() == "Bright Red or Ebony Black"));
    // every collective's qualities are in the data (so each row has its type, page and effect)
    for c in rules::data().collective.d().unwrap().values() {
        for q in c["qualities"].l() { assert!(rules::data().quality.has(q["name"].s()), "{}: {}", c["name"].py(), q["name"].py()); }
    }
    // the Identity page and the printed sheet show it
    app.page = 0;
    let cells: Vec<String> = shown(&mut app).cells().iter().map(|c| c.text.clone()).collect();
    assert!(cells.iter().any(|t| t == "SURGE collective"), "beside the metatype");
    assert!(shown(&mut app).cells().iter().any(|c| c.opts.iter().any(|o| o.starts_with("Kali-Ani")) && c.text == "optional"), "a grey \"optional\" blank entry");
    let opts: Vec<String> = shown(&mut app).cells().iter().filter(|c| c.opts.iter().any(|o| o.starts_with("Kali-Ani"))).flat_map(|c| c.opts.iter().cloned()).collect();
    assert!(opts.contains(&"Anubis\u{1f}8 Karma · usually Elf, human".to_string()), "each option's hover text gives its Karma");
    assert!(cells.iter().any(|t| t.starts_with("SURGE collective Kali-Ani (Indus; Companion p.117)")));
    assert!(crate::sheet::html_sheet(&app.ch, &app.r, "test").contains("Kali-Ani"));
    // not a quality: the six-quality count and the creation checks don't change
    app.ch.set("collective", ""); app.after_change();
    assert_eq!(app.r["karma"]["remaining"].int(), k0);
}

#[test]
fn attributes_columns_and_bad_rows() {
    // column order and a red row for a bad status (user's request, Dec 2026)
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = 1;
    let items = |app: &mut App| -> Vec<serde_json::Value> {
        let v = app.view();
        let mut out = vec![];
        for b in v["blocks"].as_array().unwrap() { for c in b["cols"].as_array().unwrap() { for p in c["panels"].as_array().unwrap() {
            for it in p["items"].as_array().unwrap() { if it["table"].as_bool() == Some(true) { out.push(it.clone()); } } } } }
        out
    };
    let rows = items(&mut app);
    let head: Vec<&str> = rows[0]["cells"].as_array().unwrap().iter().map(|c| c["text"].as_str().unwrap()).collect();
    assert_eq!(head, ["Attribute", "Augmented Rating", "Rating", "Effective Max", "Attribute pts", "Metatype Adj pts", "Karma ranks", "Max Mod",
                      "Aug bonus", "Metatype Max", "Base", "Karma cost", "Other bonus", "Status"]);
    assert!(rows.iter().all(|r| r["bad"].as_bool() == Some(false)), "the example has no bad attribute");
    // Max Mod (column 8) is plain text on every row, Edge and Magic/Resonance too
    for r in &rows[1..] {
        let mm = r["cells"].as_array().unwrap().iter().find(|c| c["gcol"].as_i64() == Some(7)).unwrap();
        assert_eq!(mm["kind"].as_i64(), Some(0), "{}", r["cells"][0]["text"]);
    }
    // Charisma far above its maximum: its row turns red (and Agility's: two at max), the rows with an OK status don't
    app.ch["attributes"]["Charisma"]["pts"] = V::Int(9);
    app.after_change();
    let rows = items(&mut app);
    let bad: Vec<&str> = rows.iter().filter(|r| r["bad"].as_bool() == Some(true))
        .map(|r| r["cells"][0]["text"].as_str().unwrap()).collect();
    assert!(bad.contains(&"Charisma") && !bad.contains(&"Body"), "{bad:?}");
    for r in &rows[1..] {
        let st = r["cells"].as_array().unwrap().last().unwrap()["text"].as_str().unwrap();
        assert_eq!(r["bad"].as_bool() == Some(true), !st.is_empty() && st != rules::DASH && !st.starts_with("OK"), "{st}");
    }
    // in play: the creation columns (points, Karma ranks, Karma cost) aren't shown, on the Skills page either
    app.ch["career"]["finished"] = V::Bool(true);
    app.after_change();
    let rows = items(&mut app);
    let head: Vec<&str> = rows[0]["cells"].as_array().unwrap().iter().map(|c| c["text"].as_str().unwrap()).collect();
    assert_eq!(head, ["Attribute", "Augmented Rating", "Rating", "Effective Max", "Max Mod", "Aug bonus", "Metatype Max", "Base", "Other bonus", "Status"]);
    assert!(rows[1..].iter().all(|r| r["cells"].as_array().unwrap().len() == head.len()));
    app.menu("page:2");
    let rows = items(&mut app);
    let head: Vec<&str> = rows[0]["cells"].as_array().unwrap().iter().map(|c| c["text"].as_str().unwrap()).collect();
    assert!(!head.contains(&"Karma cost") && !head.contains(&"Karma +ranks") && head.contains(&"Augmented by"), "{head:?}");
    let g = rows[0]["grid"].clone();
    assert!(rows[1..].iter().filter(|r| r["grid"] == g).all(|r| r["cells"].as_array().unwrap().len() == head.len()), "cells match the headers");
}

#[test]
fn foundry_export_of_the_example_character() {
    // the Foundry export (untested in Foundry itself): a Player actor in the shadowrun6-eden system's layout
    setup();
    let mut ch = rules::example_character();
    let it = |n: &str, c: &str, r: i64, l: &str| crate::d!{"name" => n, "rating" => r, "qty" => 1, "grade" => "", "capacity" => "", "contents" => c, "label" => l};
    let mut g = ch["gear"].clone();
    for x in [it("Fake SIN", "", 4, "Jane Doe"), it("Fake license", "Jane Doe", 4, "Firearms")] { g.push(x); }
    ch["gear"] = g;
    let r = rules::compute(&ch);
    let x = crate::foundry::export(&ch, &r);
    let back = V::parse(&crate::foundry::export_text(&ch, &r)).expect("valid JSON");
    assert_eq!(back, x, "round trip");
    assert_eq!(x["type"].s(), "Player");
    assert_eq!(x["name"], ch["name"]);
    let sys = &x["system"];
    // attributes: base + mod = the augmented rating
    for (a, k) in [("Body", "bod"), ("Agility", "agi"), ("Reaction", "rea"), ("Strength", "str"), ("Willpower", "wil"), ("Logic", "log"), ("Intuition", "int"), ("Charisma", "cha")] {
        let at = &sys["attributes"][k];
        assert_eq!((&at["base"] + &at["mod"]).int(), r["attrs"][a]["augmented"].int(), "{a}");
        assert_eq!(at["base"].int(), r["attrs"][a]["rating"].int(), "{a} base");
    }
    assert_eq!(sys["edge"]["max"].int(), r["attrs"]["Edge"]["augmented"].int());
    // all 19 skill keys, ranks as the builder's
    assert_eq!(sys["skills"].len(), 19);
    assert_eq!(sys["skills"]["firearms"]["points"].int(), r["skills"]["Firearms"]["eff_rank"].int());
    for (k, v) in sys["skills"].d().unwrap() {
        let sp = v["specialization"].s();
        assert!(sp.is_empty() || sp.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{k}: spec key {sp}");
    }
    let items = x["items"].l();
    let types: std::collections::BTreeSet<&str> = items.iter().map(|i| i["type"].s()).collect();
    for t in types.iter() {
        assert!(["gear", "focus", "quality", "skill", "spell", "adeptpower", "complexform", "contact", "lifestyle", "sin", "martialartstyle", "martialarttech"].contains(t), "item type {t}");
    }
    // gear types and subtypes are the system's keys
    let subtypes: &[(&str, &[&str])] = &[
        ("WEAPON_FIREARMS", &["TASERS", "HOLDOUTS", "PISTOLS_LIGHT", "MACHINE_PISTOLS", "PISTOLS_HEAVY", "SUBMACHINE_GUNS", "SHOTGUNS", "RIFLE_ASSAULT", "RIFLE_HUNTING", "RIFLE_SNIPER", "LMG", "MMG", "HMG", "ASSAULT_CANNON"]),
        ("WEAPON_RANGED", &["BOWS", "CROSSBOWS", "THROWING"]), ("WEAPON_SPECIAL", &["LAUNCHERS", "THROWERS", "DMSO", "DART", "OTHER_SPECIAL"]),
        ("WEAPON_CLOSE_COMBAT", &["BLADES", "CLUBS", "WHIPS", "UNARMED", "OTHER_CLOSE"]), ("ARMOR", &["ARMOR_BODY", "ARMOR_HELMET", "ARMOR_SHIELD", "ARMOR_SOCIAL", "ARMOR_CLOTHES"]),
        ("ARMOR_ADDITION", &[""]), ("ACCESSORY", &["ACCESSORY"]), ("AMMUNITION", &["AMMUNITION", "ROCKETS", "MISSILES", "EXPLOSIVES", "GRENADES"]),
        ("BIOWARE", &["BIOWARE_STANDARD", "BIOWARE_CULTURED"]), ("BIOLOGY", &["BIOTECH", "SLAP_PATCHES"]), ("CHEMICALS", &["DRUGS", "TOXINS"]),
        ("CYBERWARE", &["CYBER_HEADWARE", "CYBERJACK", "CYBER_BODYWARE", "CYBER_EYEWARE", "CYBER_EARWARE", "CYBER_IMPLANT_WEAPON", "CYBER_LIMBS", "COMMLINK", "CYBERDECK"]),
        ("ELECTRONICS", &["COMMLINK", "CYBERDECK", "ELECTRONIC_ACCESSORIES", "RIGGER_CONSOLE", "RFID", "ID_CREDIT"]), ("GENETICS", &["AUGMENTICS", "TRANSGENICS"]),
        ("MAGICAL", &["MAGICAL_FORMULA", "MAGIC_SUPPLIES", "MAGIC_LODGE"]), ("NANOWARE", &["NANO_CYBERWARE", "NANOTECH_KIT"]),
        ("SOFTWARE", &["AUTOSOFT", "BASIC_PROGRAM", "HACKING_PROGRAM", "SKILLSOFT", "OTHER_PROGRAMS"]), ("SURVIVAL", &["SURVIVAL_GEAR"]), ("TOOLS", &["TOOLS"]),
        ("VEHICLES", &["BIKES", "CARS", "TRUCKS", "VANS", "BOATS", "SHIPS", "SUBMARINES", "FIXED_WING", "ROTORCRAFT", "VTOL", "LTAV", "GRAV", "SPECIAL_VEHICLES"]),
        ("DRONE_MICRO", &["GROUND", "AIR", "AQUATIC"]), ("DRONE_MINI", &["GROUND", "AIR", "AQUATIC"]), ("DRONE_SMALL", &["GROUND", "AIR", "AQUATIC", "ANTHRO"]),
        ("DRONE_MEDIUM", &["GROUND", "AIR", "AQUATIC", "ANTHRO"]), ("DRONE_LARGE", &["GROUND", "AIR", "AQUATIC", "ANTHRO"])];
    let mut ess = 0.0;
    for i in items.iter().filter(|i| i["type"].s() == "gear") {
        let (t, st) = (i["system"]["type"].s(), i["system"]["subtype"].s());
        let ok = subtypes.iter().find(|(a, _)| *a == t).map(|(_, l)| l.contains(&st)).unwrap_or(false);
        assert!(ok, "{}: {t} / {st}", i["name"].py());
        ess += i["system"]["essence"].num();
    }
    assert!((6.0 - ess - r["essence"].num()).abs() < 0.001, "the system's Essence (6 less the gear's) = ours: {ess} vs {}", r["essence"].py());
    // a weapon: skill, damage, five Attack Ratings
    let gun = items.iter().find(|i| i["system"]["type"].s() == "WEAPON_FIREARMS").expect("a firearm");
    assert_eq!(gun["system"]["skill"].s(), "firearms");
    assert_eq!(gun["system"]["attackRating"].len(), 5);
    assert!(gun["system"]["dmg"].int() > 0);
    // at most one body armor counts toward Defense Rating
    let counted = items.iter().filter(|i| i["system"]["subtype"].s() == "ARMOR_BODY" && i["system"]["usedForPool"].truthy()).count();
    assert!(counted <= 1);
    // the fake SIN carries its license; the lifestyle sits on it
    let sin = items.iter().find(|i| i["type"].s() == "sin" && i["name"].s() == "Jane Doe").expect("the added SIN");
    assert_eq!(sin["system"]["quality"].s(), "SUPERFICIALLY_PLAUSIBLE");
    assert!(sin["system"]["description"].s().contains("Firearms"));
    let first_sin = items.iter().find(|i| i["type"].s() == "sin").unwrap()["name"].py();
    if ch["lifestyle"].truthy() { assert!(items.iter().any(|i| i["type"].s() == "lifestyle" && i["system"]["sin"].py() == first_sin)); }
    assert!(sys["notes"].s().contains("untested"));
    let kind = |n: &str| items.iter().find(|i| i["name"].s() == n).map(|i| (i["system"]["type"].py(), i["system"]["subtype"].py()));
    assert_eq!(kind("Helmet"), Some(("ARMOR".into(), "ARMOR_HELMET".into())));
    assert_eq!(kind("Datajack"), Some(("CYBERWARE".into(), "CYBER_HEADWARE".into())), "a datajack isn't a Matrix cyberjack");
    assert_eq!(kind("Medkit"), Some(("BIOLOGY".into(), "BIOTECH".into())));
}

/// View > Classic interface: the Chummer-style tabs draw every tab with the summary panel, Ctrl-style tab switching
/// skips Magic for a Mundane, and switching back gives the page list (user's request, Dec 2026)
#[test]
fn classic_interface_tabs() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.classic = false;
    app.menu("classic_toggle");
    assert!(app.classic);
    for k in 0..classic::TABS.len() {
        app.menu(&format!("ctab:{k}"));
        let v = app.view();
        if classic::tab_shown(&app, k) { assert_eq!(v["classic"]["tab"], k, "tab {k}"); }
        assert!(!v["blocks"].as_array().unwrap().is_empty() || k == 13, "tab {k} is empty");          // 13: the Character Sheet
        assert!(v["classic"]["side"].as_array().is_some_and(|s| !s.is_empty()), "summary panel");
        assert!(v["classic"]["status"][0].as_str().unwrap().starts_with("Karma: "));
    }
    // the Common tab holds the attributes; a change there is the same character
    app.menu("ctab:0");
    assert!(app.page_pass(None).cells().iter().any(|c| c.text == "Attributes" || c.text.starts_with("Attribute")));
    // a Mundane has no Magic tab: asking for it stays where it was
    app.ch["magic_type"] = V::from("Mundane");
    app.after_change();
    app.menu("ctab:3");
    let v = app.view();
    assert_ne!(v["classic"]["tab"], 3);
    assert!(v["classic"]["tabs"].as_array().unwrap().iter().all(|t| t["i"] != 3));
    app.menu("classic_toggle");
    let v = app.view();
    assert!(!app.classic && v["classic"].is_null() && !v["nav"].as_array().unwrap().is_empty());
}

/// classic interface, gear tabs: a tree of what the character has, Add… opens the Select dialog (OK closes it,
/// Add & More keeps it open), Add to selected fits to the selected item, the detail pane has the row's boxes
#[test]
fn classic_gear_tabs_and_select_dialog() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.classic = true;
    app.menu("ctab:5");          // Cyberware and Bioware
    let v = app.view();
    let tree: Vec<String> = v["list"].as_array().unwrap().iter().map(|r| r["cols"][0].as_str().unwrap().to_string()).collect();
    assert!(tree.iter().any(|t| t.starts_with("Cyberware (")), "{tree:?}");
    assert!(tree.iter().any(|t| t.starts_with("Wired reflexes")), "{tree:?}");
    // pick Wired reflexes in the tree: the detail pane shows its row on its side (the Grade box among them)
    let k = tree.iter().position(|t| t.starts_with("Wired reflexes")).unwrap();
    app.event(Ev::List(0, k as i32, false)); app.view();
    let i = app.st.o_sel.unwrap();
    assert!(app.ch["gear"][i]["name"].s().starts_with("Wired reflexes"));
    let ui = app.page_pass(None);
    assert!(ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).any(|it| it.vert), "detail pane drawn on its side");
    // Add ware…: the Select dialog lists ware only; Add & More keeps it open, OK closes it
    let n0 = app.ch["gear"].len();
    click(&mut app, "Add ware…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Select(_))));
    let d = app.view();
    let rows = d["dialog"]["list"].as_array().unwrap();
    let k = rows.iter().position(|r| r["cols"][0] == "Datajack").expect("Datajack listed");
    assert!(!rows.iter().any(|r| r["cols"][0] == "Ares Predator VI"), "only ware");
    app.event(Ev::List(1, k as i32, false)); app.view();
    click(&mut app, "Add & More");
    assert_eq!(app.ch["gear"].len(), n0 + 1);
    assert!(matches!(app.dialogs.last(), Some(Dlg::Select(_))), "still open");
    click(&mut app, "OK");
    assert_eq!(app.ch["gear"].len(), n0 + 2);
    assert!(app.dialogs.is_empty());
    // Street Gear > Weapons: Add to selected fits an accessory to the selected weapon
    app.menu("ctab:6");
    app.st.c_sub = 2;
    let w = (0..app.ch["gear"].len()).find(|&j| app.ch["gear"][j]["name"].s() == "Ares Predator VI").expect("a Predator");
    app.st.o_sel = Some(w);
    click(&mut app, "Add to selected…");
    let d = app.view();
    let rows = d["dialog"]["list"].as_array().unwrap();
    let k = rows.iter().position(|r| r["cols"][0].as_str().unwrap().starts_with("Laser sight")).expect("an accessory for the pistol");
    app.event(Ev::List(1, k as i32, false)); app.view();
    click(&mut app, "OK");
    let on = rules::mounted_on(&app.ch);
    let a = app.ch["gear"].len() - 1;
    let a = (0..=a).rev().find(|&j| app.ch["gear"][j]["name"].s().starts_with("Laser sight")).unwrap();
    assert_eq!(on.get(&a), Some(&w), "fitted to the pistol");
}

/// classic interface, Common and Magic tabs: qualities and spells / powers / forms as trees with a detail pane and Add buttons
#[test]
fn classic_quality_and_magic_trees() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.classic = true;
    app.menu("ctab:0");
    let v = app.view();
    let tree: Vec<String> = v["list"].as_array().unwrap().iter().map(|r| r["cols"][0].as_str().unwrap().to_string()).collect();
    assert!(tree.iter().any(|t| t.starts_with("Positive (")) && tree.iter().any(|t| t.starts_with("Negative (")) && tree.iter().any(|t| t.starts_with("Racial")), "{tree:?}");
    let k = tree.iter().position(|t| t.starts_with("Positive (")).unwrap() + 1;
    app.event(Ev::List(0, k as i32, false)); app.view();
    assert_eq!(app.st.q_sel.as_ref().map(|x| x.0.as_str()), Some("positive"));
    let n0 = app.ch["negative"].len();
    click(&mut app, "Delete");
    assert_eq!(app.ch["positive"].len() + 1, rules::example_character()["positive"].len(), "removed");
    click(&mut app, "Add negative…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Select(_))), "the Select window");
    let d = app.view();
    let rows = d["dialog"]["list"].as_array().unwrap();
    assert!(rows.len() > 20);
    app.event(Ev::List(1, 0, false)); app.view();
    click(&mut app, "Add & More");
    assert_eq!(app.ch["negative"].len(), n0 + 1, "added");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Select(_))), "still open");
    click(&mut app, "Cancel");
    assert!(app.dialogs.is_empty());
    // an adept: Magic tab lists powers (no spells), Add power… opens the picker, a picked power shows in the tree and its pane
    app.ch["magic_type"] = V::from("Adept");
    app.after_change();
    app.menu("ctab:3");
    pages::picked(&mut app, PickFor::Powers, vec!["Improved Reflexes".into()]);
    app.after_change();
    let v = app.view();
    let tree: Vec<String> = v["list"].as_array().unwrap().iter().map(|r| r["cols"][0].as_str().unwrap().to_string()).collect();
    assert!(tree.iter().any(|t| t.starts_with("Adept powers (")) && !tree.iter().any(|t| t.starts_with("Spells")), "{tree:?}");
    let k = tree.iter().position(|t| t.starts_with("Improved Reflexes")).expect("the power");
    app.event(Ev::List(0, k as i32, false)); app.view();
    assert_eq!(app.st.c_msel, Some(("powers".into(), app.ch["magic"]["powers"].len() - 1)));
    click(&mut app, "Add power…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Select(_))));
    app.dialogs.clear();
    // right click: a context menu with Delete; using it removes the power and closes the menu
    let np = app.ch["magic"]["powers"].len();
    app.event(Ev::ListMenu(0, k as i32)); app.view();
    assert!(app.st.c_popup);
    let ui = app.page_pass(None);
    assert!(ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).any(|p| p.popup), "popup drawn");
    let del = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).filter(|p| p.popup).flat_map(|p| &p.items).flat_map(|i| &i.cells)
        .find(|c| c.text == "Delete").map(|c| c.id).unwrap();
    app.event(Ev::Click(del)); app.view();
    assert_eq!(app.ch["magic"]["powers"].len(), np - 1);
    assert!(!app.st.c_popup, "closed");
    // any other event closes a context menu
    pages::picked(&mut app, PickFor::Powers, vec!["Killing Hands".into()]);
    app.after_change(); app.view();
    app.event(Ev::ListMenu(0, 1)); app.view();
    assert!(app.st.c_popup);
    app.event(Ev::List(0, 1, false)); app.view();
    assert!(!app.st.c_popup);
    // Contacts tab: a card per contact; Karma and Nuyen: the logs as sub-tabs
    app.menu("ctab:2");
    let nc = app.ch["contacts"].len();
    let ui = app.page_pass(None);
    let cards = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).filter(|p| p.framed).count();
    assert!(cards >= nc, "{cards} cards for {nc} contacts");
    click(&mut app, "Add contact…");          // opens the Add contact dialog
    assert!(matches!(app.dialogs.last(), Some(Dlg::Contact { .. })));
    app.dialogs.clear();
    app.menu("ctab:11");
    click(&mut app, "Spent on other pages");
    assert_eq!(app.st.c_sub2, 1);
    click(&mut app, "Karma and Nuyen log");
    click(&mut app, "Add log entry");
    assert_eq!(app.ch["career"]["karma_log"].len(), 1);
}

/// the Career page's combined Karma and nuyen log: a line's Karma and nuyen parts are rows of the two logs sharing an entry number;
/// typing into the missing part adds it, emptying a part of a line that has the other removes it, Work for the Man is one line
#[test]
fn combined_karma_and_nuyen_log() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();          // creation not finished: no spending questions (the log works the same)
    app.ch["career"]["karma_log"] = l![d!{"date" => "", "reason" => "Old run", "earned" => 5, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""}];
    app.ch["career"]["nuyen_log"] = l![d!{"date" => "", "desc" => "Old pay", "income" => 1000, "expense" => ""}];
    app.after_change();
    app.mark_saved();
    app.menu("page:9");
    // an older file's rows: a line each, Karma log first
    assert_eq!(pages::log_entries(&app.ch), vec![(Some(0), None), (None, Some(0))]);
    // the line's cells: date, reason, Karma earned, Karma spent, income, expense, status, remove
    let line = |app: &mut App, reason: &str| -> Vec<i32> {
        let ui = app.page_pass(None);
        let it = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items)
            .find(|i| i.cells.get(1).map(|c| c.value == reason).unwrap_or(false)).expect("the line").clone();
        it.cells.iter().map(|c| c.id).collect()
    };
    // income typed on the Karma-only line: a nuyen row with the line's entry number
    let ids = line(&mut app, "Old run");
    app.event(Ev::Edit(ids[4], "2000".into())); app.view();
    assert_eq!(app.ch["career"]["nuyen_log"].len(), 2);
    let e = app.ch["career"]["karma_log"][0]["entry"].int();
    assert!(e > 0 && app.ch["career"]["nuyen_log"][1]["entry"].int() == e);
    assert_eq!(app.ch["career"]["nuyen_log"][1]["desc"].s(), "Old run");
    assert_eq!(pages::log_entries(&app.ch), vec![(Some(0), Some(1)), (None, Some(0))], "the line kept its place");
    // the reason changed on the line: both parts
    let ids = line(&mut app, "Old run");
    app.event(Ev::Edit(ids[1], "Dock job".into())); app.view();
    assert_eq!(app.ch["career"]["nuyen_log"][1]["desc"].s(), "Dock job");
    // the Karma part emptied: it goes, the nuyen part stays
    let ids = line(&mut app, "Dock job");
    app.event(Ev::Edit(ids[2], "".into())); app.view();
    assert_eq!(app.ch["career"]["karma_log"].len(), 0);
    assert_eq!(app.ch["career"]["nuyen_log"].len(), 2);
    // Add log entry: a new line at the bottom; Work for the Man: one line with both parts
    click(&mut app, "Add log entry");
    assert_eq!(pages::log_entries(&app.ch).last(), Some(&(Some(0), None)));
    // Karma spent typed on a line: an amount ("Other" with the amount as its cost)
    app.ch["career"]["karma_log"][0].set("reason", "Bribe");
    app.after_change();
    let ids = line(&mut app, "Bribe");
    app.event(Ev::Edit(ids[3], "3".into())); app.view();
    assert_eq!((app.ch["career"]["karma_log"][0]["type"].s(), app.ch["career"]["karma_log"][0]["override"].int()), ("Other", 3));
    // a raise from another page: its reason says what was bought; it's listed read-only under "Spent on other pages", not in the log
    app.log_raise("Attribute", "Body", V::Int(7), "Raised on the Attributes page", "");
    app.after_change();
    let k = app.ch["career"]["karma_log"].len() - 1;
    assert_eq!(app.ch["career"]["karma_log"][k]["reason"].s(), "Body to 7: Raised on the Attributes page");
    let ui = app.page_pass(None);
    let items: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).cloned().collect();
    assert!(!items.iter().any(|i| i.cells.iter().any(|c| c.value.starts_with("Body to 7"))), "not an editable line");
    let it = items.iter().find(|i| i.cells.get(1).map(|c| c.text.starts_with("Body to 7")).unwrap_or(false)).expect("listed read-only");
    assert!(it.cells.iter().all(|c| c.kind == crate::gui::ui::K_TEXT));
    assert_eq!((it.cells[2].text.as_str(), it.cells[3].text.as_str()), ("Attributes", "-35"));
    assert!(!items.iter().any(|i| i.cells.iter().any(|c| c.text.starts_with("Current ratings"))));
    app.ch["career"]["karma_log"].lm().remove(k);
    app.after_change();
    pages::convert_done(&mut app, true);
    app.after_change();
    let last = *pages::log_entries(&app.ch).last().unwrap();
    assert!(last.0.is_some() && last.1.is_some(), "{last:?}");
    // removing a line removes both parts
    let why = app.ch["career"]["karma_log"][last.0.unwrap()]["reason"].py();
    let ids = line(&mut app, &why);
    let (nk, nn) = (app.ch["career"]["karma_log"].len(), app.ch["career"]["nuyen_log"].len());
    app.event(Ev::Click(ids[7])); app.view();
    assert_eq!((app.ch["career"]["karma_log"].len(), app.ch["career"]["nuyen_log"].len()), (nk - 1, nn - 1));
}

/// manual entry's Karma now / Total Karma earned / Nuyen now: shown until creation is finished, then hidden (the values are fixed)
#[test]
fn manual_entry_amounts_hidden_in_career() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["manual"] = V::Bool(true);
    app.after_change();
    app.menu("page:0");
    let shown = |app: &mut App| { let ui = app.page_pass(None);
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).any(|c| c.text == "Karma now") };
    assert!(shown(&mut app));
    let has = |app: &mut App, t: &str| { let ui = app.page_pass(None);
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).any(|c| c.text.starts_with(t)) };
    assert!(has(&mut app, "Manual entry") && has(&mut app, "Prime runner") && has(&mut app, "Maximums:"));
    app.ch["career"]["finished"] = V::Bool(true);
    app.after_change();
    assert!(!shown(&mut app));
    // the manual entry and prime runner choices are hidden too (user's request, Dec 2026)
    assert!(!has(&mut app, "Manual entry") && !has(&mut app, "Prime runner") && !has(&mut app, "For a character already in play"));
    // the creation method and the priorities are hidden; metatype, SURGE and Magic / Resonance type are greyed out
    assert!(!has(&mut app, "Creation method") && !has(&mut app, "Priorities") && has(&mut app, "Metatype"));
    assert!(!has(&mut app, "Maximums:") && !has(&mut app, "Adjustment points by priority"), "the metatype description is hidden");
    let ui = app.page_pass(None);
    let combos: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells)
        .filter(|c| c.kind == crate::gui::ui::K_COMBO).collect();
    assert!(combos.len() >= 3 && combos.iter().take(3).all(|c| !c.enabled), "metatype, SURGE, Magic / Resonance type locked");
    // contacts' Points column, the magic overview's priority rating and the gear catalog's Avail 6 filter aren't shown in play
    for (p, t) in [(4, "Points"), (5, "Priority rating (free picks)"), (6, "Avail ≤ 6 only")] {
        app.page = p;
        assert!(!has(&mut app, t), "page {p}: {t}");
    }
}

/// the Physical / Stun / Overflow monitors: hovering the Condition page's track or the Summary's label shows how the boxes were worked out
#[test]
fn condition_monitor_hover_shows_the_working() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["attributes"]["Willpower"]["pts"] = V::Int(1);          // Willpower 2: 8 + 1 = 9 boxes
    app.ch["attributes"]["Willpower"]["adj"] = V::Int(0);
    app.ch["attributes"]["Willpower"]["karma"] = V::Int(0);
    app.after_change();
    assert_eq!(app.r["attrs"]["Willpower"]["augmented"].int(), 2);
    assert_eq!(app.r["derived"]["Stun boxes"].int(), 9);
    let tips = |app: &mut App, page: usize| -> Vec<(String, String)> { app.page = page; let ui = app.page_pass(None);
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells)
            .map(|c| (c.text.clone(), c.tip.clone())).collect() };
    let cond = tips(&mut app, 11);
    for (t, how) in [("Physical", "8 + Body ÷ 2"), ("Stun", "8 + 1 (Willpower 2 ÷ 2) = 9"), ("Overflow", "Body × 2")] {
        assert!(cond.iter().any(|(x, tip)| x == t && tip.contains(how)), "Condition page {t}");
    }
    let sum = tips(&mut app, 8);
    assert!(sum.iter().any(|(x, tip)| x == "Stun boxes" && tip.contains("= 9")), "Summary label");
    // the optional rule (alternative condition monitors): 6 + Willpower = 8, and the hover says so
    app.ch["gm_rules"].set("alt_monitors", true);
    app.after_change();
    assert_eq!(app.r["derived"]["Stun boxes"].int(), 8);
    let cond = tips(&mut app, 11);
    assert!(cond.iter().any(|(x, tip)| x == "Stun" && tip.contains("optional rule") && tip.contains("= 8")));
}

/// Advanced options: initiation and submersion are two entries, only the one the character can use is shown (both greyed out with no
/// type chosen, neither for a Mundane); both keep the one stored grade
#[test]
fn initiation_and_submersion_entries() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.page = 5;          // on the Magic page (moved from Advanced options, Dec 2026)
    let groups = |app: &mut App| -> Vec<(String, bool)> { let ui = app.page_pass(None);
        let cells: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).cloned().collect();
        let mut out = vec![];
        for (k, c) in cells.iter().enumerate() {
            for t in ["Initiation (", "Submersion ("] {
                if c.text.starts_with(t) {          // the grade box after the title: enabled or not
                    let spin = cells[k..].iter().find(|x| x.kind == crate::gui::ui::K_SPIN).unwrap();
                    out.push((t.trim_end_matches(" (").to_string(), spin.enabled));
                }
            }
        }
        out };
    let set = |app: &mut App, t: &str| { app.ch.set("magic_type", t); app.after_change(); };
    set(&mut app, "Mundane");
    assert!(groups(&mut app).is_empty(), "a Mundane sees neither");
    set(&mut app, "Full Magician");
    assert_eq!(groups(&mut app), vec![("Initiation".to_string(), true)]);
    set(&mut app, "Adept");
    assert_eq!(groups(&mut app), vec![("Initiation".to_string(), true)]);
    set(&mut app, "Technomancer");
    assert_eq!(groups(&mut app), vec![("Submersion".to_string(), true)]);
    set(&mut app, "");
    assert_eq!(groups(&mut app), vec![("Initiation".to_string(), false), ("Submersion".to_string(), false)], "no type yet: both greyed out");
    // a technomancer's submersion grade is the stored grade, priced and checked as before
    set(&mut app, "Technomancer");
    app.ch.set("initiation", 1);
    app.after_change();
    assert_eq!((app.r["init_kind"].s(), app.r["init_cost"].int()), ("Submersion", 11));
    // not on Advanced options any more
    app.page = 7;
    let ui = app.page_pass(None);
    assert!(!ui.cells().iter().any(|c| c.text.starts_with("Submersion (") || c.text.starts_with("Initiation (")));
}

/// the priorities table: hovering a category lists what each letter gives
#[test]
fn priority_category_hover_lists_each_letter() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch.set("metatype", "Elf");
    app.after_change();
    app.page = 0;
    let ui = app.page_pass(None);
    let cells: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).cloned().collect();
    let tip = |label: &str| cells.iter().find(|c| c.text == label).map(|c| c.tip.clone()).unwrap();
    let t = tip("Attributes (points)");
    assert!(t.contains("A: 24 points") && t.contains("E: 2 points"), "{t}");
    assert!(tip("Skills (points)").contains("A: 32 points"));
    assert!(tip("Resources (nuyen)").contains("A: 450,000¥"));
    let t = tip("Metatype (adjustment pts)");
    assert!(t.contains("A: Dwarf, Ork, Troll 13") && t.contains("C: Human, Elf, Dwarf, Ork, Troll 9") && t.contains("Elf (yours): A —, B 11"), "{t}");
    let t = tip("Magic / Resonance (rating)");
    assert!(t.contains("Aspected Magician 5") && t.contains("E: Mundane only"), "{t}");
}

/// actions per combat round (Core p.40): 1 Major + 1 Minor, plus 1 Minor per Initiative die, on the Summary, Condition and Matrix pages
#[test]
fn actions_per_combat_round() {
    setup();
    assert_eq!(rules::combat_actions(1, false), "1 Major + 2 Minor");
    assert_eq!(rules::combat_actions(3, false), "1 Major + 4 Minor");
    // a turn starts with at most 5 Minor Actions (Core p.107); 6 with the optional rule (Companion p.151)
    assert_eq!(rules::combat_actions(4, false), "1 Major + 5 Minor");
    assert_eq!(rules::combat_actions(5, false), "1 Major + 5 Minor (+1 before your turn)");
    assert_eq!(rules::combat_actions(5, true), "1 Major + 6 Minor");
    let mut app = App::new(None);
    app.ch = rules::example_character();          // wired reflexes 2: 3D6
    app.after_change();
    assert_eq!(rules::init_dice(&app.r), 3);
    let texts = |app: &mut App, page: usize| -> Vec<(String, String)> { app.page = page; let ui = app.page_pass(None);
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells)
            .map(|c| (c.text.clone(), c.tip.clone())).collect() };
    let sum = texts(&mut app, 8);
    assert!(sum.iter().any(|(t, tip)| t == "1 Major + 4 Minor" && tip.contains("3D6")), "Summary");
    let cond = texts(&mut app, 11);
    assert!(cond.iter().any(|(t, _)| t == "1 Major + 4 Minor"), "Condition page");
    let mx = texts(&mut app, 10);
    assert!(mx.iter().any(|(t, _)| t.starts_with("Actions per combat round: AR 1 Major + 2 Minor · VR cold sim 1 Major + 3 Minor")), "Matrix page");
}

/// career mode: a right-hand panel beside every page (Karma, nuyen, condition, combat, attributes); its damage boxes edit the same values
/// as the Condition page; not shown during creation
#[test]
fn career_side_panel() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    assert!(app.side_pass(None).is_none(), "not during creation");
    assert!(app.view()["side"].is_null());
    app.ch["career"]["finished"] = V::Bool(true);
    app.after_change();
    for p in [0, 6, 9] {
        app.page = p;
        let v = app.view();
        assert!(v["side"].is_array(), "page {p}");
    }
    let ui = app.side_pass(None).unwrap();
    let cells: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).cloned().collect();
    for t in ["Physical", "Stun", "Wound modifier", "Initiative", "Actions", "Defense Rating", "Agility", "Composure"] {
        assert!(cells.iter().any(|c| c.text == t), "{t}");
    }
    // Karma, nuyen and Essence are in the bar at the top: not repeated in the panel (user's request, Dec 2026)
    assert!(!cells.iter().any(|c| c.text == "In play" || c.text == "Karma available" || c.text == "Total Karma earned"));
    assert!(cells.iter().any(|c| c.text == "1 Major + 4 Minor"));
    // the Stun box: 3 damage, shown on the Condition page too
    let k = cells.iter().position(|c| c.text == "Stun").unwrap();
    let spin = cells[k..].iter().find(|c| c.kind == crate::gui::ui::K_SPIN).unwrap().id;
    assert!(spin >= SIDE_BASE);
    app.event(Ev::Edit(spin, "3".into())); app.view();
    assert_eq!(app.ch["condition"]["stun"].int(), 3);
    app.page = 11;
    let ui = app.page_pass(None);
    assert!(ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).any(|c| c.text.starts_with("■■■ □")));
}

/// powers bought for one attribute or skill offer a list: Attribute Boost the Physical attributes, Improved Ability the combat /
/// other skills
#[test]
fn power_detail_lists() {
    setup();
    assert_eq!(pages::power_choices("Attribute Boost (Attribute)", 1).unwrap(), vec!["Body", "Agility", "Reaction", "Strength"]);
    let c = pages::power_choices("Improved Ability (Combat skill)", 1).unwrap();
    assert_eq!(c, vec!["Close Combat", "Exotic Weapons", "Firearms"]);
    let o = pages::power_choices("Improved Ability (Other skill)", 1).unwrap();
    assert!(o.contains(&"Athletics".to_string()) && o.contains(&"Sorcery".to_string()) && !o.contains(&"Firearms".to_string()));
    assert!(pages::power_choices("Killing Hands", 1).is_none());
    assert_eq!(pages::power_choices("Improved Mental Attribute", 1).unwrap(), vec!["Willpower", "Logic", "Intuition", "Charisma"]);
    assert_eq!(pages::power_choices("Power Throw", 2).unwrap(), vec!["+2 DV, +0 AR", "+1 DV, +2 AR", "+0 DV, +4 AR"]);
    assert_eq!(pages::power_choices("Elemental Missile (Element) (Weapon)", 1).unwrap().len(), 36);
    // every power is either given a list or takes nothing
    let with: Vec<String> = rules::data().power.keys().into_iter().filter(|x| pages::power_choices(x, 1).is_some()).collect();
    assert_eq!(with.len(), 12, "{with:?}");
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["magic_type"] = V::from("Adept");
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Improved Ability (Combat skill)", "detail" => "", "level" => 1});
    app.after_change();
    app.page = 5;
    let ui = app.page_pass(None);
    let cells: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).collect();
    assert!(cells.iter().any(|c| c.kind == crate::gui::ui::K_COMBO && c.opts.iter().any(|o| o == "Exotic Weapons")), "a dropdown on the Magic page");
}

/// the Magic page hides what the Magic / Resonance type can't use; anything already entered stays, with a note, so it can be removed
#[test]
fn magic_page_hides_what_the_type_cant_use() {
    setup();
    let texts = |app: &mut App| -> Vec<String> { app.page = 5; let ui = app.page_pass(None);
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).map(|c| c.text.clone()).collect() };
    let mut app = App::new(None);
    app.ch = rules::new_character();
    let all = texts(&mut app);          // no type yet: everything
    for t in ["Spells", "Adept powers", "Complex forms", "Tradition (magicians)", "Fading pool (WIL + LOG)", "Mystic adept: Magic put into powers", "Add spells…"] { assert!(all.contains(&t.to_string()), "{t}"); }
    app.ch["magic_type"] = V::from("Adept"); app.after_change();
    let t = texts(&mut app);
    for x in ["Adept powers", "Add adept powers…", "Mentor spirit"] { assert!(t.contains(&x.to_string()), "adept: {x}"); }
    for x in ["Spells", "Add spells…", "Complex forms", "Tradition (magicians)", "Drain pool (WIL + tradition attr.)", "Fading pool (WIL + LOG)", "Mystic adept: Magic put into powers"] {
        assert!(!t.contains(&x.to_string()), "adept: {x}");
    }
    // a spell left from before: the table stays, with a note and no Add button
    app.ch["magic"]["spells"].push(V::from("Manabolt")); app.after_change();
    let t = texts(&mut app);
    assert!(t.contains(&"Spells".to_string()) && t.contains(&"Manabolt".to_string()) && !t.contains(&"Add spells…".to_string()));
    assert!(t.iter().any(|x| x == "An Adept can't use spells: remove them."));
    app.ch["magic_type"] = V::from("Technomancer"); app.ch["magic"]["spells"] = V::List(vec![]); app.after_change();
    let t = texts(&mut app);
    assert!(t.contains(&"Complex forms".to_string()) && t.contains(&"Fading pool (WIL + LOG)".to_string()));
    assert!(!t.contains(&"Adept powers".to_string()) && !t.contains(&"Mentor spirit".to_string()) && !t.contains(&"Spells".to_string()));
    app.ch["magic_type"] = V::from("Mystic Adept"); app.after_change();
    let t = texts(&mut app);
    for x in ["Spells", "Adept powers", "Mystic adept: Magic put into powers", "Tradition (magicians)"] { assert!(t.contains(&x.to_string()), "mystic: {x}"); }
    assert!(!t.contains(&"Complex forms".to_string()));
}

/// Martial Arts has its own page, listed right after Contacts; the other pages keep their numbers
#[test]
fn martial_arts_page() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    let nav: Vec<String> = app.view()["nav"].as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap().to_string()).collect();
    let k = nav.iter().position(|t| t == "Gear").unwrap();
    assert_eq!(nav[k + 1], "Martial Arts", "user's order (Dec 2026): after Gear");
    assert_eq!(PAGES[4], "Contacts"); assert_eq!(PAGES[6], "Gear");
    let texts = |app: &mut App, p: usize| -> Vec<String> { app.page = p; app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect() };
    let c = texts(&mut app, 4);
    assert!(!c.iter().any(|t| t == "Martial Arts" || t == "Add martial art style…"), "not on the Contacts page");
    app.menu(&format!("page:{MARTIAL_PAGE}"));
    assert_eq!(app.page, MARTIAL_PAGE);
    let m = texts(&mut app, MARTIAL_PAGE);
    assert!(m.iter().any(|t| t == "Martial Arts") && m.iter().any(|t| t == "Add martial art style…"));
}

/// Lifestyle has its own page after Gear: several lifestyles, a location each; the cost adds up; the first one is mirrored into the
/// single lifestyle fields; older files' one lifestyle is read as a row
#[test]
fn lifestyles_page() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();          // one lifestyle, the older way
    app.after_change();
    let nav: Vec<String> = app.view()["nav"].as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap().to_string()).collect();
    let k = nav.iter().position(|t| t == "Martial Arts").unwrap();
    assert_eq!(nav[k + 1], "Lifestyle", "user's order (Dec 2026): after Martial Arts");
    let one = app.r["nuyen"]["lifestyle"].clone();
    assert_eq!(rules::lifestyles(&app.ch).len(), 1);
    app.page = 6;
    assert!(!app.page_pass(None).cells().iter().any(|c| c.text == "Months prepaid:"), "not on the Gear page");
    app.page = LIFESTYLE_PAGE;
    let ui = app.page_pass(None);
    let add = ui.cells().iter().find(|c| c.text == "Add lifestyle").unwrap().id;
    app.event(Ev::Click(add)); app.view();
    let mut ls = rules::lifestyles(&app.ch);
    assert_eq!(ls.len(), 2);
    ls[1].set("name", "Low (10 LP)"); ls[1].set("months", 2); ls[1].set("location", "Hamburg");
    ls[0].set("location", "Seattle, Redmond");
    pages::set_lifestyles(&mut app.ch, ls);
    app.after_change();
    assert_eq!(app.r["nuyen"]["lifestyle"], &one + 4000);
    assert_eq!(app.ch["lifestyle"], app.ch["lifestyles"][0]["name"]);
    assert_eq!(app.r["lifestyles"][1]["location"].s(), "Hamburg");
    assert_eq!(rules::compute(&app.ch)["checks"][22][1].s(), "OK");
    let sheet = crate::sheet::html_sheet(&app.ch, &app.r, "x");
    assert!(sheet.contains("Hamburg") && sheet.contains("Seattle, Redmond"));
    // a row without months fails the creation check
    let mut ls = rules::lifestyles(&app.ch); ls[1].set("months", 0); pages::set_lifestyles(&mut app.ch, ls); app.after_change();
    assert_eq!(app.r["checks"][22][1].s(), "Prepay at least 1 month");
}

/// changing the Magic / Resonance type removes (after asking) what the new type can't have; what it cost comes back
#[test]
fn changing_magic_type_removes_what_it_cant_have() {
    setup();
    let mut ch = rules::new_character();
    ch.set("magic_type", "Mystic Adept");
    ch["magic"]["spells"].push(V::from("Manabolt"));
    ch["magic"]["powers"].push(crate::d! {"name" => "Killing Hands", "detail" => "", "level" => ""});
    ch["magic"].set("tradition", "Hermetic (Logic)"); ch["magic"].set("mystic_pp", 2);
    ch["skills"]["Sorcery"].set("pts", 3);
    ch["skills"]["Astral"].set("pts", 1);
    let plan = rules::type_plan(&ch, "Adept");
    for x in ["1 spell", "Tradition: Hermetic (Logic)", "Magic put into powers: 2", "Sorcery skill"] { assert!(plan.contains(&x.to_string()), "{x}: {plan:?}"); }
    assert!(!plan.iter().any(|x| x.contains("adept power") || x.contains("Astral")), "an Adept keeps powers and Astral: {plan:?}");
    assert!(rules::type_plan(&ch, "Mystic Adept").is_empty());
    // through the Identity page: asks, Cancel keeps everything, Change type removes it
    let mut app = App::new(None);
    app.ch = ch.clone(); app.after_change();
    let before = app.r["karma"]["remaining"].clone();
    app.page = 0;
    let ui = app.page_pass(None);
    let id = ui.cells().iter().find(|c| c.kind == crate::gui::ui::K_COMBO && c.value == "Mystic Adept").unwrap().id;
    app.event(Ev::Edit(id, "Adept".into()));
    assert_eq!(app.ch["magic_type"].s(), "Mystic Adept", "put back until confirmed");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Ask { .. })));
    app.dialogs.clear();
    pages::change_type(&mut app, "Adept"); app.after_change();
    assert_eq!(app.ch["magic_type"].s(), "Adept");
    assert!(app.ch["magic"]["spells"].l().is_empty() && !app.ch["magic"]["tradition"].truthy() && rules::n(&app.ch["magic"]["mystic_pp"]) == 0);
    assert_eq!(app.ch["magic"]["powers"].len(), 1);
    assert_eq!(rules::n(&app.ch["skills"]["Sorcery"]["pts"]), 0);
    assert_eq!(rules::n(&app.ch["skills"]["Astral"]["pts"]), 1);
    let _ = before;
    // to a Technomancer: powers, Astral go too; nothing to ask goes straight through
    let plan = rules::type_plan(&app.ch, "Technomancer");
    assert!(plan.contains(&"1 adept power".to_string()) && plan.contains(&"Astral skill".to_string()));
    let mut c2 = rules::new_character(); c2.set("magic_type", "Full Magician");
    assert!(rules::type_plan(&c2, "Technomancer").is_empty());
}

/// adept powers are listed A-Z, on the Magic page and in the Add adept powers picker
#[test]
fn adept_powers_a_to_z() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    for nm in ["Wall Running", "Combat Sense", "Killing Hands"] { app.ch["magic"]["powers"].push(crate::d! {"name" => nm, "detail" => "", "level" => ""}); }
    app.after_change();
    app.page = 5;
    let ui = app.page_pass(None);
    let names: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).filter(|t| ["Wall Running", "Combat Sense", "Killing Hands"].contains(&t.as_str())).collect();
    assert_eq!(names, vec!["Combat Sense", "Killing Hands", "Wall Running"]);
    assert_eq!(app.ch["magic"]["powers"][0]["name"].s(), "Wall Running", "stored order unchanged");
    let add = ui.cells().iter().find(|c| c.text == "Add adept powers…").unwrap().id;
    app.event(Ev::Click(add));
    match app.dialogs.last() {
        Some(Dlg::Picker { picker, .. }) => {
            let ns: Vec<String> = picker.rows.iter().map(|r| r["name"].py().to_lowercase()).collect();
            let mut sorted = ns.clone(); sorted.sort();
            assert_eq!(ns.first(), sorted.first()); assert_eq!(ns.last(), sorted.last());
            assert!(ns.windows(2).filter(|w| w[0] > w[1]).count() == 0, "picker A-Z");
        }
        _ => panic!("picker"),
    }
}

/// Add martial art style opens a picker (A-Z, styles already taken left out); picking adds the rows
#[test]
fn martial_arts_picker() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.after_change();
    app.page = MARTIAL_PAGE;
    let ui = app.page_pass(None);
    let add = ui.cells().iter().find(|c| c.text == "Add martial art style…").unwrap().id;
    app.event(Ev::Click(add));
    let first = match app.dialogs.last() { Some(Dlg::Picker { picker, .. }) => picker.rows[0]["name"].py(), _ => panic!("picker") };
    assert!(app.ch["martial_arts"].l().is_empty(), "nothing added until picked");
    app.dialogs.clear();
    pages::picked(&mut app, PickFor::MartialArts, vec![first.clone()]);
    assert_eq!(app.ch["martial_arts"][0]["style"].py(), first);
    app.after_change();
    let ui = app.page_pass(None);
    let add = ui.cells().iter().find(|c| c.text == "Add martial art style…").unwrap().id;
    app.event(Ev::Click(add));
    match app.dialogs.last() { Some(Dlg::Picker { picker, .. }) => assert!(!picker.rows.iter().any(|r| r["name"].py() == first), "taken style left out"), _ => panic!() }
}

/// adept power levels: a level box only for powers bought per level, up to a stated maximum (none: no limit but power points); a
/// single-level power taken twice is flagged; picking a per-level power already there adds a level
#[test]
fn adept_power_levels() {
    setup();
    let dt = rules::data();
    assert_eq!(dt.power["Improved Reflexes"]["max"].int(), 4);
    assert_eq!(dt.power["Combat Sense"]["max"].int(), rules::NO_MAX);
    assert_eq!(dt.power["Killing Hands"]["max"].int(), 1);
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    pages::picked(&mut app, PickFor::Powers, vec!["Killing Hands".into(), "Combat Sense".into(), "Improved Reflexes".into()]);
    pages::picked(&mut app, PickFor::Powers, vec!["Combat Sense".into(), "Improved Reflexes".into()]);
    let pw = app.ch["magic"]["powers"].clone();
    assert_eq!(pw.len(), 3, "a level added, no second row");
    assert_eq!(rules::n(&pw[1]["level"]).int(), 2);
    assert_eq!(rules::n(&pw[2]["level"]).int(), 2);
    // a single-level power: a second row, flagged
    pages::picked(&mut app, PickFor::Powers, vec!["Killing Hands".into()]);
    app.after_change();
    assert_eq!(app.r["powers"][0]["status"].s(), "OK");
    assert_eq!(app.r["powers"][3]["status"].s(), "Already taken: a second one adds nothing");
    // ... but not when the detail differs (Improved Sense for another sense)
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Improved Sense", "detail" => "Sight", "level" => ""});
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Improved Sense", "detail" => "Hearing", "level" => ""});
    app.after_change();
    assert_eq!(app.r["powers"][5]["status"].s(), "OK");
    // a per-level power bought for an attribute: a new row once the first has one
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Attribute Boost (Attribute)", "detail" => "Agility", "level" => 1});
    pages::picked(&mut app, PickFor::Powers, vec!["Attribute Boost (Attribute)".into()]);
    assert_eq!(app.ch["magic"]["powers"].len(), 8);
    // the page: no level box for a single-level power; Combat Sense's box goes past 6
    app.after_change();
    app.page = 5;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == rules::DASH && c.tip.contains("One level only")));
    let k = app.ch["magic"]["powers"].l().iter().position(|p| p["name"].s() == "Combat Sense").unwrap();
    app.ch["magic"]["powers"][k].set("level", 9); app.after_change();
    assert_eq!(app.r["powers"][k]["status"].s(), "OK", "no max stated");
    let r = app.ch["magic"]["powers"].l().iter().position(|p| p["name"].s() == "Improved Reflexes").unwrap();
    app.ch["magic"]["powers"][r].set("level", 5); app.after_change();
    assert_eq!(app.r["powers"][r]["status"].s(), "Max level 4");
}

/// initiation raises the Magic maximum at creation (Core p.166); an adept's grades taken as power points add power points (p.168)
#[test]
fn initiation_raises_magic_max_and_power_points() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    app.ch["attributes"]["Magic/Resonance"].set("karma", 3);          // Magic 3 or more: grade 2 allowed
    app.after_change();
    let mx = app.r["attrs"]["Magic/Resonance"]["eff_max"].int();
    let pp = rules::n(&app.r["pp_allowed"]).num();
    app.ch.set("initiation", 2);
    app.after_change();
    assert_eq!(app.r["attrs"]["Magic/Resonance"]["eff_max"].int(), mx + 2);
    app.ch.set("init_pp", 1);
    app.after_change();
    assert_eq!(rules::n(&app.r["pp_allowed"]).num(), pp + 1.0);
    assert_eq!(app.r["init_status"].s(), "OK");
    app.ch.set("init_pp", 3);
    app.after_change();
    assert_eq!(app.r["init_status"].s(), "More power points than grades");
    // a magician gets no power points from it; changing to one removes them
    assert!(rules::type_plan(&app.ch, "Full Magician").iter().any(|x| x.contains("power points")));
    rules::clear_for_type(&mut app.ch, "Full Magician");
    assert_eq!(rules::n(&app.ch["init_pp"]).int(), 0);
    // the box is on the Magic page for an adept
    app.ch.set("magic_type", "Adept"); app.after_change();
    app.page = 5;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "· Grades taken as power points"));
}

/// Magic above 6 only with Karma: priority and adjustment points stop at the maximum before initiation (user's ruling, Dec 2026)
#[test]
fn magic_above_six_only_with_karma() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("method", "Priority");
    app.ch.set("metatype", "Human");
    app.ch.set("magic_type", "Adept");
    app.ch["priorities"].set("magic", "A");
    app.ch.set("initiation", 1);
    app.after_change();
    let m = &app.r["attrs"]["Magic/Resonance"];
    let need = 7 - m["base"].int();          // to Magic 7
    // to 7 with adjustment points: refused
    app.ch["attributes"]["Magic/Resonance"].set("adj", need);
    app.after_change();
    assert_eq!(app.r["attrs"]["Magic/Resonance"]["status"].s(), "Above 6 only with Karma");
    // to 6 with adjustment points, the 7th with Karma: fine
    app.ch["attributes"]["Magic/Resonance"].set("adj", need - 1);
    app.ch["attributes"]["Magic/Resonance"].set("karma", 1);
    app.after_change();
    assert_eq!(app.r["attrs"]["Magic/Resonance"]["rating"].int(), 7);
    assert_eq!(app.r["attrs"]["Magic/Resonance"]["status"].s(), "OK");
}


/// metamagics on the Magic page: one per initiate grade less an adept's grades taken as power points; who may learn each; once only
#[test]
fn metamagics_on_the_magic_page() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    app.ch["attributes"]["Magic/Resonance"].set("karma", 3);
    app.ch.set("initiation", 3);
    app.ch.set("init_pp", 1);
    pages::picked(&mut app, PickFor::Metamagics, vec!["Masking".into(), "Adept Centering".into(), "Quickening".into(), "Masking".into()]);
    app.after_change();
    let st: Vec<String> = app.r["metamagics"].l().iter().map(|m| m["status"].py()).collect();
    assert_eq!(st[0], "OK");
    assert_eq!(st[1], "OK");
    assert_eq!(st[2], "Magicians only (spellcasting / summoning)");
    assert_eq!(st[3], "Already learned (once only)");
    assert_eq!(app.r["metamagics_allowed"].int(), 2);
    app.ch["magic"].set("metamagics", crate::l![crate::d! {"name" => "Masking"}, crate::d! {"name" => "Adept Centering"}, crate::d! {"name" => "Item Attunement"}]);
    app.after_change();
    assert_eq!(app.r["metamagics"][2]["status"].s(), "More metamagics than grades allow");
    // the page shows the section with the power-point box and the Add button
    app.page = 5;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "Initiation: metamagics"));
    assert!(ui.cells().iter().any(|c| c.text == "Add metamagic…"));
    // a magician loses the adept ones when changing type; going Mundane removes them all
    assert!(rules::type_plan(&app.ch, "Full Magician").iter().any(|x| x == "Metamagic: Adept Centering"));
    rules::clear_for_type(&mut app.ch, "Full Magician");
    assert_eq!(app.ch["magic"]["metamagics"].len(), 1);
    rules::clear_magic(&mut app.ch);
    assert_eq!(app.ch["magic"]["metamagics"].len(), 0);
}

/// an adept's Magic raised in play adds a power point (Core p.156); a mystic adept's doesn't
#[test]
fn adept_magic_raised_in_play_adds_power_points() {
    setup();
    let mut ch = rules::new_character();
    ch.set("magic_type", "Adept");
    ch["attributes"]["Magic/Resonance"].set("karma", 3);
    let r0 = rules::compute(&ch);
    let pp0 = rules::n(&r0["pp_allowed"]).num();
    let mag = r0["attrs"]["Magic/Resonance"]["rating"].int();
    ch["career"].set("finished", true);
    ch["career"]["karma_log"].push(crate::d! {"earned" => 100});
    ch["career"]["karma_log"].push(crate::d! {"type" => "Attribute", "what" => "Magic/Resonance", "to" => mag + 1});
    let r = rules::compute(&ch);
    assert_eq!(r["career"]["attrs"]["Magic/Resonance"]["current"].int(), mag + 1, "raise logged");
    assert_eq!(rules::n(&r["pp_allowed"]).num(), pp0 + 1.0);
    ch.set("magic_type", "Mystic Adept");
    let r = rules::compute(&ch);
    assert_eq!(r["pp_in_play"], V::None);
}

/// Interface menu: Original (the page list) or Classic, each by its own command
#[test]
fn interface_menu_original_and_classic() {
    setup();
    let mut app = App::new(None);
    app.menu("interface:classic");
    assert!(app.classic);
    app.menu("interface:classic");
    assert!(app.classic, "choosing the one in use keeps it");
    app.menu("interface:original");
    assert!(!app.classic);
}

/// each Missions limit can be left out: its status is "—" and it no longer blocks
#[test]
fn missions_limits_one_by_one() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    app.ch["attributes"]["Magic/Resonance"].set("karma", 7);          // Magic 7 at creation
    app.ch.set("initiation", 1);
    app.after_change();
    let st = |app: &App, t: &str| app.r["missions"].l().iter().find(|m| m["limit"].s() == t).unwrap()["status"].py();
    assert_eq!(st(&app, "Magic / Resonance rating"), "Over Missions max");
    app.ch.set("missions_skip", crate::l!["Magic / Resonance rating"]);
    app.after_change();
    assert_eq!(st(&app, "Magic / Resonance rating"), rules::DASH);
    assert_eq!(st(&app, "Initiation grade"), "OK");
    // the Extras page has a Use box per limit
    app.page = 7;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "Use"));
}

/// the Transhumanism page: listed for a Mundane (or no type yet), hidden for any other type; Advanced options no longer has it;
/// choosing a magic type removes the grade
#[test]
fn transhumanism_page() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Mundane");
    app.after_change();
    assert!(app.page_shown(TRANSHUMAN_PAGE) && !app.page_shown(MAGIC_PAGE));
    app.page = TRANSHUMAN_PAGE;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text.starts_with("Transhumanism (")));
    app.page = 7;
    let ui = app.page_pass(None);
    assert!(!ui.cells().iter().any(|c| c.text.starts_with("Transhumanism (")), "moved off Advanced options");
    app.ch.set("transhuman", 2);
    assert!(rules::type_plan(&app.ch, "Adept").iter().any(|x| x == "Transhumanism grade 2"));
    rules::clear_for_type(&mut app.ch, "Adept");
    assert_eq!(rules::n(&app.ch["transhuman"]).int(), 0);
    app.ch.set("magic_type", "Adept");
    app.after_change();
    assert!(!app.page_shown(TRANSHUMAN_PAGE));
    app.page = TRANSHUMAN_PAGE;
    assert_eq!(app.view()["page"], 0, "moved off a page that isn't shown");
}

/// an aspected magician has only one of Sorcery / Conjuring / Enchanting; an adept needs Astral Perception for the Astral skill
#[test]
fn magic_skills_by_type() {
    setup();
    let mut ch = rules::new_character();
    ch.set("magic_type", "Aspected Magician");
    ch["skills"]["Sorcery"].set("pts", 3);
    let st = |ch: &V, s: &str| rules::compute(ch)["skills"][s]["status"].py();
    assert_eq!(st(&ch, "Sorcery"), "OK");
    ch["skills"]["Conjuring"].set("pts", 2);
    assert_eq!(st(&ch, "Sorcery"), rules::ASPECT_MSG);
    assert_eq!(st(&ch, "Conjuring"), rules::ASPECT_MSG);
    ch.set("magic_type", "Full Magician");
    assert_eq!(st(&ch, "Conjuring"), "OK");
    let mut ch = rules::new_character();
    ch.set("magic_type", "Adept");
    ch["skills"]["Astral"].set("pts", 2);
    assert_eq!(st(&ch, "Astral"), rules::ASTRAL_PERC_MSG);
    ch["magic"]["powers"].push(crate::d! {"name" => "Astral Perception", "detail" => "", "level" => ""});
    assert_eq!(st(&ch, "Astral"), "OK");
}

/// the Skills page hides every skill the type can't have: magicians' skills for others, Tasking but for technomancers, an aspected
/// magician's other two, Astral for an adept without Astral Perception
#[test]
fn skills_page_hides_impossible_skills() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.page = 2;
    let rows = |app: &mut App| -> Vec<String> { app.after_change(); let ui = app.page_pass(None);
        ["Sorcery", "Conjuring", "Enchanting", "Astral", "Tasking"].iter().filter(|n| ui.cells().iter().any(|c| c.text == **n)).map(|n| n.to_string()).collect() };
    assert_eq!(rows(&mut app).len(), 5, "no type yet: all shown");
    app.ch.set("magic_type", "Technomancer");
    assert_eq!(rows(&mut app), vec!["Tasking"]);
    app.ch.set("magic_type", "Adept");
    assert!(rows(&mut app).is_empty());
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Astral Perception", "detail" => "", "level" => ""});
    assert_eq!(rows(&mut app), vec!["Astral"]);
    app.ch.set("magic_type", "Aspected Magician");
    assert_eq!(rows(&mut app).len(), 4);
    app.ch["skills"]["Conjuring"].set("pts", 2);
    assert_eq!(rows(&mut app), vec!["Conjuring", "Astral"]);
}

/// the Lifestyle page marks the lifestyle in use: it sets the healing modifier and is mirrored into the single lifestyle field
#[test]
fn lifestyle_in_use() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    pages::set_lifestyles(&mut app.ch, vec![crate::d! {"name" => "Low", "months" => 1, "location" => "Seattle"},
                                            crate::d! {"name" => "High", "months" => 1, "location" => "Hamburg"}]);
    app.after_change();
    assert!(app.r["lifestyles"][0]["in_use"].truthy(), "none marked: the first");
    app.page = LIFESTYLE_PAGE;
    let ui = app.page_pass(None);
    let radio = ui.cells().iter().filter(|c| c.kind == crate::gui::ui::K_RADIO).nth(1).unwrap().id;
    app.page_pass(Some(crate::gui::ui::Ev::Click(radio)));
    app.after_change();
    assert!(app.r["lifestyles"][1]["in_use"].truthy() && !app.r["lifestyles"][0]["in_use"].truthy());
    assert_eq!(app.ch["lifestyle"].s(), "High", "the one in use is mirrored");
    // Pay a month for all: one more month each; in play also a nuyen log expense
    click(&mut app, "Pay a month for all");
    assert_eq!(rules::lifestyles(&app.ch).iter().map(|l| rules::n(&l["months"]).int()).collect::<Vec<_>>(), vec![2, 2]);
    app.ch["career"].set("finished", true);
    app.after_change();
    let monthly = app.r["lifestyles"][0]["monthly"].int() + app.r["lifestyles"][1]["monthly"].int();
    click(&mut app, "Pay a month for all");
    let e = app.ch["career"]["nuyen_log"].l().last().unwrap().clone();
    assert_eq!((e["expense"].int(), e["from_page"].s()), (monthly, "Lifestyle"));
}

/// repairing a vehicle, drone or device in play asks what it cost; the cost goes on the nuyen log
#[test]
fn repair_asks_the_cost() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch["gear"].push(crate::d! {"name" => "Hermes Ikon", "rating" => "", "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => "", "damage" => 4});
    app.ch["career"].set("finished", true);
    app.after_change();
    app.page = 11;
    click(&mut app, "Repair");
    assert!(matches!(app.dialogs.last(), Some(crate::gui::Dlg::Price { .. })), "in play a repair asks the cost");
    let then = match app.dialogs.pop() { Some(crate::gui::Dlg::Price { then, .. }) => then, _ => unreachable!() };
    pages::price_done(&mut app, then, 500);
    assert_eq!(rules::n(&app.ch["gear"][0]["damage"]).int(), 0);
    let e = app.ch["career"]["nuyen_log"].l().last().unwrap().clone();
    assert_eq!((e["expense"].int(), e["desc"].py()), (500, "Repaired Hermes Ikon".to_string()));
}

/// the career side panel's Combat box lists the weapons with their dice pools; the Gear page's Combat panel checkbox leaves one out
#[test]
fn side_panel_weapon_pools() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["career"].set("finished", true);
    app.after_change();
    let ws = rules::weapon_pools(&app.ch, &app.r);
    assert!(!ws.is_empty(), "the example character has weapons");
    let w = &ws[0];
    let sk = w["skill"].py();
    assert_eq!(w["pool"], app.r["career"]["skills"][sk.as_str()]["pool"]);
    assert!(w["how"].py().contains("dice"));
    let ui = app.side_pass(None).unwrap();
    let cells: Vec<_> = ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).cloned().collect();
    assert!(cells.iter().any(|c| c.text == w["name"].py()), "listed in the panel");
    // the Gear page's checkbox: leave it out
    app.page = 6;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "Combat panel"));
    let row = w["row"].int() as usize;
    app.ch["gear"][row].set("combat", false);
    app.after_change();
    assert!(!rules::weapon_pools(&app.ch, &app.r).iter().any(|x| x["row"].int() as usize == row));
    // its own section, with the AR; left out when no weapon is listed
    let side = |app: &mut App| -> Vec<String> { let ui = app.side_pass(None).unwrap();
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).map(|c| c.text.clone()).collect() };
    let ar = crate::gui::side::ar_shown(&app, &app.r.clone(), &rules::weapon_pools(&app.ch, &app.r)[0]).0;
    let t = side(&mut app);
    assert!(t.contains(&"Weapons".to_string()) && t.contains(&"AR".to_string()) && t.contains(&ar));
    let (up, _) = rules::unarmed_pool(&app.ch, &app.r);
    assert_eq!(up, app.r["career"]["skills"]["Close Combat"]["pool"], "unarmed: Close Combat + Agility");
    assert!(t.contains(&"Unarmed".to_string()) && t.contains(&"Unarmed Attack Rating".to_string()), "unarmed in Weapons, its AR also in Combat");
    for k in 0..app.ch["gear"].len() { app.ch["gear"][k].set("combat", false); }
    app.after_change();
    let t = side(&mut app);
    assert!(t.contains(&"Weapons".to_string()) && t.contains(&"Unarmed".to_string()), "unarmed always listed");
    // the AR worked out: a knife's thrown range to 20 m; the Bates-Brown boots' Strength x 2
    for n in ["Combat/survival knife", "Bates-Brown Combat Boots"] { app.ch["gear"].push(crate::d! {"name" => n, "qty" => 1}); }
    app.after_change();
    let ws = rules::weapon_pools(&app.ch, &app.r);
    let rr = app.r.clone();
    let k = ws.iter().find(|w| w["name"].s().starts_with("Combat/survival knife")).unwrap();
    let (a, h) = crate::gui::side::ar_shown(&app, &rr, k);
    assert_eq!(a, "8 / 2*"); assert!(h.contains("maximum range 20 m"), "{h}");
    let b = ws.iter().find(|w| w["name"].s().starts_with("Bates-Brown")).unwrap();
    let st = crate::gui::matrix::attr(&app.ch, &rr, "Strength");
    assert_eq!(crate::gui::side::ar_shown(&app, &rr, b).0, (st * 2).to_string());
}

/// a weapon mounted on a vehicle or drone: Engineering + Logic for the character; a drone's autopilot Targeting autosoft + Sensor
#[test]
fn weapons_mounted_on_vehicles() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["career"].set("finished", true);
    let row = |n: &str| crate::d! {"name" => n, "rating" => "", "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => ""};
    app.ch["gear"].push(row("GM-Nissan Doberman"));
    let mut w = row("Ares Alpha"); w.set("mount", "GM-Nissan Doberman");
    app.ch["gear"].push(w);
    app.after_change();
    let find = |app: &App| rules::weapon_pools(&app.ch, &app.r).into_iter().find(|x| x["name"].py().contains("(on GM-Nissan Doberman)")).unwrap();
    let m = find(&app);
    assert_eq!(m["skill"].py(), "Engineering");
    assert_eq!(m["pool"], app.r["career"]["skills"]["Engineering"]["pool"]);
    assert_eq!(m["drone_pool"].int(), 2, "no autosoft: Sensor 3 - 1");
    let mut a = row("Autosoft"); a.set("rating", 3); a.set("contents", "GM-Nissan Doberman");
    app.ch["gear"].push(a);
    app.after_change();
    assert_eq!(find(&app)["drone_pool"].int(), 6, "autosoft 3 + Sensor 3");
    app.page = 6;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "Mounted on"));
}

/// the navigation follows the user's order (Dec 2026)
#[test]
fn navigation_order() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Mundane");
    app.after_change();
    let nav: Vec<String> = app.view()["nav"].as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap().to_string()).collect();
    assert_eq!(nav, ["Identity & Priorities", "Attributes", "Qualities", "Skills", "Gear", "Martial Arts", "Lifestyle", "Contacts", "Transhumanism",
                     "Matrix", "Condition", "Actions", "Career", "Advanced Options", "Summary & Validation", "Character Sheet", "Generate Character"], "a Mundane: no Magic & Resonance");
    // Life Path: its page right after Identity & Priorities
    app.ch.set("method", "Life Path");
    app.after_change();
    let nav: Vec<String> = app.view()["nav"].as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap().to_string()).collect();
    assert_eq!(&nav[..3], ["Identity & Priorities", "Life Path", "Attributes"]);
}

/// Save as starts from the current file's folder and name; with no file yet, from the character's name
#[test]
fn save_as_uses_the_current_file_name() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("name", "Wraith");
    app.path = None;
    assert!(app.save_as_start().1 == "Wraith.sr6");
    app.path = Some("/some/folder/my runner v2.sr6".into());
    assert_eq!(app.save_as_start(), ("/some/folder".to_string(), "my runner v2.sr6".to_string()));
}

/// the Interface menu shows / hides the side panel: in play on by default, during creation off by default, each remembered
#[test]
fn side_panel_hidden_from_the_interface_menu() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["career"].set("finished", true);
    app.after_change();
    assert!(app.view()["side"].is_array() && app.view()["sideShown"] == true);
    app.menu("side_panel");
    assert!(app.view()["side"].is_null() && app.view()["sideShown"] == false, "hidden");
    app.menu("side_panel");
    assert!(app.view()["side"].is_array(), "shown again");
    // during creation: off by default; switched on there it stays on there, and play keeps its own setting
    app.settings.side_creation = false;
    app.ch["career"].set("finished", false); app.after_change();
    assert!(app.view()["side"].is_null() && app.view()["sideShown"] == false, "off during creation by default");
    app.menu("side_panel");
    assert!(app.view()["side"].is_array() && app.settings.side_creation, "on during creation");
    app.ch["career"].set("finished", true); app.after_change();
    app.menu("side_panel");
    assert!(app.view()["side"].is_null(), "off in play");
    app.ch["career"].set("finished", false); app.after_change();
    assert!(app.view()["side"].is_array(), "creation's own setting followed");
}

/// a skill's specialization box has a hover: the chosen specialization's meaning, or every one's
#[test]
fn specialization_hover() {
    setup();
    let t = pages::spec_tip("Firearms", "Pistols (Heavy)");
    assert!(t.contains("heavy pistols") && t.contains("+2 dice") && t.contains("Core p.95"), "{t}");
    for s in rules::data().skills.l() {          // every specialization in the data has its own text
        for sp in s["specs"].l() { assert!(pages::spec_tip(s["name"].s(), sp.s()).contains(". +2"), "{} / {}", s["name"].py(), sp.py()); }
    }
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.page = 2;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.tip.contains("Choose one:") && c.tip.contains("Sneaking")), "blank: lists them all");
}

/// the Actions page lists the Major then the Minor Actions; a ticked one shows in the side panel's Common Actions section
#[test]
fn actions_page_and_common_actions() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["career"].set("finished", true);
    app.after_change();
    assert!(app.view()["nav"].as_array().unwrap().iter().any(|n| n["text"] == "Actions"));
    app.page = ACTIONS_PAGE;
    let ui = app.page_pass(None);
    let texts: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    let (maj, min) = (texts.iter().position(|t| t == "Major Actions").unwrap(), texts.iter().position(|t| t == "Minor Actions").unwrap());
    assert!(maj < min && texts.iter().position(|t| t == "Sprint").unwrap() < min && texts.iter().position(|t| t == "Dodge").unwrap() > min);
    // each table sorts on its own: Minor by When puts the Anytime ones first, the Major table keeps the book order
    app.st.act_sort[1] = (2, false);
    let t2: Vec<String> = app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect();
    let k = t2.iter().position(|t| t == "Minor Actions").unwrap();
    assert!(t2[k..].iter().position(|t| t == "Avoid Incoming").unwrap() < t2[k..].iter().position(|t| t == "Drop Prone").unwrap());
    assert!(t2.iter().position(|t| t == "Assist").unwrap() < t2.iter().position(|t| t == "Use Skill").unwrap());
    app.st.act_sort[1] = (0, false);
    let side = |app: &mut App| -> Vec<String> { let ui = app.side_pass(None).unwrap();
        ui.blocks.iter().flat_map(|b| &b.cols).flat_map(|c| &c.panels).flat_map(|p| &p.items).flat_map(|i| &i.cells).map(|c| c.text.clone()).collect() };
    assert!(!side(&mut app).contains(&"Common Actions".to_string()), "none ticked: no section");
    // only what the character can use (the example is a full magician without a drone)
    app.ch.set("magic_type", "Full Magician"); app.after_change();
    let texts2: Vec<String> = app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect();
    assert!(texts2.iter().any(|t| t == "Cast Spell"));
    app.ch.set("magic_type", "Adept"); app.after_change();
    let t3: Vec<String> = app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect();
    assert!(!t3.iter().any(|t| t == "Cast Spell" || t == "Astral Projection" || t == "Summon Spirit") && t3.iter().any(|t| t == "Cleanse"));
    app.ch.set("magic_type", "Mundane"); app.after_change();
    let t3: Vec<String> = app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect();
    assert!(!t3.iter().any(|t| t == "Cleanse" || t == "Shift Perception") && t3.iter().any(|t| t.starts_with("Not listed:")));
    app.ch = rules::example_character(); app.ch["career"].set("finished", true); app.after_change();
    // tick Dodge (off by default)
    let k = texts.iter().position(|t| t == "Dodge").unwrap();
    let cb = ui.cells()[..k].iter().rev().find(|c| c.kind == crate::gui::ui::K_CHECK).unwrap().id;
    app.page_pass(Some(crate::gui::ui::Ev::Edit(cb, "1".into())));
    app.after_change();
    assert_eq!(app.ch["common_actions"], crate::l!["Dodge"]);
    let t = side(&mut app);
    assert!(t.contains(&"Common Actions".to_string()) && t.contains(&"Dodge".to_string()) && t.contains(&"Minor".to_string()));
    // the dice it gives: Reaction + Intuition + Athletics
    let (v, how) = crate::gui::actions::dice(&app, "Dodge").unwrap();
    assert!(t.contains(&v) && how.contains("Athletics"), "{v} {how}");
    assert!(crate::gui::actions::dice(&app, "Attack").unwrap().1.contains("Unarmed"));
}

/// Improved Ability (Core p.158) boosts the skill in its Detail by its level, up to 1.5 x the rank (rounded up), with at least one rank;
/// every adept power has its page (user's request, Dec 2026)
#[test]
fn improved_ability_boosts_the_skill() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    app.ch["skills"]["Firearms"].set("pts", 4);
    app.ch["skills"]["Close Combat"].set("pts", 1);
    app.ch["magic"].set("powers", crate::l![crate::d! {"name" => "Improved Ability (Combat skill)", "detail" => "Firearms", "level" => 3},
        crate::d! {"name" => "Improved Ability (Combat skill)", "detail" => "Close Combat", "level" => 2},
        crate::d! {"name" => "Improved Ability (Other skill)", "detail" => "Athletics", "level" => 1}]);
    app.after_change();
    let sk = &app.r["skills"];
    assert_eq!((sk["Firearms"]["ia_boost"].int(), sk["Firearms"]["eff_rank"].int()), (2, 6), "4 x 1.5 = 6: +2 of the 3 levels");
    assert_eq!(sk["Close Combat"]["eff_rank"].int(), 2, "1 x 1.5 rounded up = 2");
    assert_eq!(sk["Firearms"]["pool"].int(), 6 + sk["Firearms"]["attr"].int());
    assert!(sk["Firearms"]["augmented_by"].s().contains("Improved Ability +2"));
    assert_eq!(sk["Athletics"]["ia_boost"].int(), 0);
    assert_eq!(app.r["powers"][2]["status"].s(), "Needs a rank in the skill");
    assert!(rules::data().power.d().unwrap().values().all(|p| p["page"].int() > 0), "every power has its page");
}

/// adept powers applied as the books have them (user's request, Dec 2026): attribute powers at most 1.5 x the attribute, Improved
/// Reflexes not with other boosts, prerequisites, Mystic Armor, Penetrating Strike, Lie Detector, Sustenance, Multitasking, Pain
/// Resistance, Combat Sense / Side Step, weapon powers
#[test]
fn adept_powers_applied() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("magic_type", "Adept");
    app.ch.set("metatype", "Human");
    app.ch["attributes"]["Agility"].set("pts", 1);           // Agility 2
    let pw = |n: &str, d: &str, l: i64| crate::d! {"name" => n, "detail" => d, "level" => l};
    app.ch["magic"].set("powers", crate::l![pw("Improved Physical Attribute", "Agility", 3), pw("Elemental Strike (Element)", "Fire", 0),
        pw("Mystic Armor", "", 2), pw("Penetrating Strike", "", 1), pw("Lie Detector", "", 2), pw("Sustenance", "", 0), pw("Multitasking", "", 0),
        pw("Pain Resistance", "", 2), pw("Combat Sense", "", 1), pw("Side Step", "", 1), pw("Enhanced Accuracy", "", 0), pw("Critical Strike", "", 1),
        pw("Multi-Targeting", "", 1), pw("Kinesics Mastery", "", 1)]);
    app.ch.set("lifestyle", "Squatter (5 LP)"); app.ch.set("months", 2);
    app.ch.set("gear", crate::l![crate::d! {"name" => "Combat/survival knife", "qty" => 1}]);
    app.after_change();
    let r = app.r.clone();
    assert_eq!(r["attrs"]["Agility"]["augmented"].int(), 3, "Agility 2: at most 3 (1.5 x 2)");
    let st = |i: usize| r["powers"][i]["status"].py();
    assert_eq!(st(1), "Needs Killing Hands");
    assert_eq!(st(12), "Needs Improved Reflexes");
    assert_eq!(st(13), "Needs Kinesics");
    let d = &r["derived"];
    let body = r["attrs"]["Body"]["augmented"].int();
    assert_eq!(d["Defense Rating (Body + armor)"].int(), body + 2, "Mystic Armor 2");
    assert!(r["derived_how"]["Defense Rating (Body + armor)"].s().contains("Mystic Armor +2"));
    assert_eq!(d["Attack Rating, unarmed"].int(), r["attrs"]["Reaction"]["augmented"].int() + r["attrs"]["Strength"]["augmented"].int() + 1);
    assert_eq!(d["Judge Intentions (WIL+INT)"].int(), r["attrs"]["Willpower"]["augmented"].int() + r["attrs"]["Intuition"]["augmented"].int() + 2);
    assert_eq!(r["lifestyles"][0]["monthly"].int(), 250, "Sustenance: 500 - 250");
    assert_eq!(rules::extra_minor(&app.ch), 2);
    assert_eq!(rules::combat_actions_x(1, false, 2), "1 Major + 4 Minor");
    assert_eq!(super::condition::wound_modifier(&app.ch, 5, 0).0, 1, "Pain Resistance 2: 5 boxes count as 3");
    let (block, how) = super::actions::dice(&app, "Block").unwrap();
    assert!(how.contains("Combat Sense") && how.contains("Side Step"), "{how}");
    let (avoid, _) = super::actions::dice(&app, "Avoid Incoming").unwrap();
    assert!(block.parse::<i64>().unwrap() > 0 && avoid.parse::<i64>().unwrap() > 0);
    let w = &rules::weapon_pools(&app.ch, &r)[0];
    assert_eq!(w["dv"].s(), "4P", "Critical Strike +1");
    assert_eq!(super::side::ar_shown(&app, &r, w).0, "11 / 5*", "Enhanced Accuracy +2, Penetrating Strike +1");
    // Improved Reflexes with wired reflexes; Multi-Targeting above the Improved Reflexes levels; Kinesics present
    app.ch["magic"].set("powers", crate::l![pw("Improved Reflexes", "", 1), pw("Multi-Targeting", "", 2), pw("Kinesics", "", 0), pw("Kinesics Mastery", "", 1)]);
    app.ch.set("gear", crate::l![crate::d! {"name" => "Wired reflexes 1", "qty" => 1}]);
    app.after_change();
    assert_eq!(app.r["powers"][0]["status"].s(), "Can't be combined with other Initiative or Reaction boosts");
    assert_eq!(app.r["powers"][1]["status"].s(), "At most 1 levels (your Improved Reflexes)");
    assert_eq!(app.r["powers"][3]["status"].s(), "OK");
    // throwing: Power Throw at most double, one level with Missile Mastery
    assert_eq!(rules::add_dv("2P", 1, 3), "5P");
    // the side panel's Defense test: Reaction + Intuition + Combat Sense
    let (dt, how) = super::actions::defense_test(&app);
    assert_eq!(dt, app.r["attrs"]["Reaction"]["augmented"].int() + app.r["attrs"]["Intuition"]["augmented"].int());
    assert!(how.contains("With Block"));
    assert_eq!(rules::data().power["Attribute Boost (Attribute)"]["max"].int(), 6);
}

/// a quantity is never shown empty (user's request, Dec 2026): a row with no quantity shows 1, and a new row stores 1
#[test]
fn quantity_shows_one() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch.set("gear", crate::l![crate::d! {"name" => "Ares Predator VI", "rating" => "", "qty" => "", "grade" => ""}]);
    app.after_change();
    app.page = 6;
    let ui = app.page_pass(None);
    let q = ui.cells().iter().filter(|c| c.kind == ui::K_SPIN).map(|c| (c.value.clone(), c.lo)).collect::<Vec<_>>();
    assert!(q.iter().any(|(v, lo)| v == "1" && *lo == 1), "{q:?}");
    assert!(!q.iter().any(|(v, _)| v.is_empty()), "no empty quantity: {q:?}");
}

/// ammunition bought in packs of 10 counted down one round at a time (user's request, Dec 2026)
#[test]
fn ammunition_rounds_left() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    let ammo = "Ammo: Heavy Pistol/SMG, Regular (10 rounds)";
    app.ch.set("gear", crate::l![crate::d! {"name" => ammo, "rating" => "", "qty" => 3, "grade" => ""}]);
    app.after_change();
    assert_eq!(rules::rounds_per_pack(ammo), Some(10));
    assert_eq!(rules::rounds_left(&app.ch["gear"][0]), Some((30, 30)), "blank = every round");
    app.page = 6;
    click(&mut app, "−1");
    assert_eq!(rules::rounds_left(&app.ch["gear"][0]), Some((29, 30)));
    super::pages::set_gear_num(&mut app, 0, "qty", 4);
    assert_eq!(rules::rounds_left(&app.ch["gear"][0]), Some((39, 40)), "a pack bought adds 10");
    super::pages::set_gear_num(&mut app, 0, "qty", 1);
    assert_eq!(rules::rounds_left(&app.ch["gear"][0]), Some((9, 10)), "3 full packs gone: the 9 loose rounds stay");
    app.after_change();
    app.ch["gear"][0].set("rounds", 7); app.after_change();
    assert!(crate::sheet::html_sheet(&app.ch, &app.r, "t").contains("7 of 10 rounds left"));
    assert_eq!(rules::rounds_per_pack("Ares Predator VI"), None);
}

/// in play, more of a creation row (ammo packs) can be bought: the extra packs are paid in play, the creation cost stays (user's request, Dec 2026)
#[test]
fn buy_more_of_creation_gear_in_play() {
    setup();
    let ammo = "Ammo: Heavy Pistol/SMG, Regular (10 rounds)";
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["gear"].push(crate::d! {"name" => ammo, "rating" => "", "qty" => 2, "grade" => "", "rounds" => 15});
    app.after_change();
    let k = app.ch["gear"].len() - 1;
    let (cost0, unit) = (app.r["gear_cost"].clone(), app.r["gear"][k]["unit"].clone());
    app.ch["career"].set("finished", true); let r0 = rules::compute(&app.ch); rules::freeze_carry(&mut app.ch, &r0);
    app.after_change(); app.mark_saved();
    let play0 = app.r["gear_play_cost"].clone();
    let lim = rules::career_gear_limits(&app.ch, &app.r, k);
    assert!(lim["qty"][1].int() > 2, "creation ammo can go up in play: {:?}", lim["qty"].py());
    super::pages::set_gear_num(&mut app, k, "qty", 3);
    app.after_change();
    assert_eq!(app.ch["gear"][k]["play_qty"].int(), 1);
    assert_eq!(app.r["gear_cost"], cost0, "the creation cost stays");
    assert_eq!(app.r["gear_play_cost"], &play0 + &unit, "the extra pack is paid in play");
    assert_eq!(rules::rounds_left(&app.ch["gear"][k]), Some((25, 30)), "its rounds are added");
    // gear with something fitted stays locked
    let w = (0..app.ch["gear"].len()).find(|&h| rules::mounted_on(&app.ch).values().any(|&x| x == h)).unwrap();
    let lw = rules::career_gear_limits(&app.ch, &app.r, w);
    assert_eq!(lw["qty"][0], lw["qty"][1]);
}

/// a spell / complex form learned in play costs 5 Karma on the Karma log (Core p.69), asked like any spending; the creation count
/// doesn't limit it (user's request, Dec 2026)
#[test]
fn spells_learned_in_play_cost_karma() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch.set("magic_type", "Full Magician");
    app.ch["career"].set("finished", true); let r0 = rules::compute(&app.ch); rules::freeze_carry(&mut app.ch, &r0);
    app.ch["career"]["karma_log"].push(crate::d! {"date" => "", "reason" => "run", "earned" => 50, "type" => "", "what" => "", "from" => "", "to" => "", "override" => ""});
    app.after_change(); app.mark_saved();
    let k0 = app.r["career"]["karma"]["available"].clone();
    let allowed = app.r["spells_allowed"].int() as usize;
    let names: Vec<String> = rules::data().spell.d().unwrap().keys().take(allowed + 2).cloned().collect();
    super::pages::picked(&mut app, PickFor::Spells, names.clone());
    app.after_change();
    assert_eq!(app.ch["magic"]["spells"].len(), names.len());
    assert_eq!(&k0 - &app.r["career"]["karma"]["available"], V::Int(5 * names.len() as i64), "5 Karma each");
    assert!(app.ch["career"]["karma_log"].l().iter().any(|e| e["type"].s() == "Spell" && e["what"].s() == names[0]));
    assert_ne!(app.r["magic_status"].s(), "Too many spells", "the creation count doesn't limit spells learned in play");
}

/// Life Path (Sixth World Companion p.31-48; user's request, Dec 2026): the book's example street samurai (p.48) comes out as printed
fn life_path_example() -> V {
    use crate::{d, l};
    let mut ch = rules::new_character();
    for (k, v) in [("name", "Example troll"), ("metatype", "Troll"), ("magic_type", "Mundane"), ("method", "Life Path")] { ch.set(k, v); }
    let q = |n: &str| d! {"name" => n, "detail" => "", "level" => "", "override" => ""};
    ch.set("positive", l![q("Toughness"), q("Muscles"), q("High Pain Tolerance")]);
    ch.set("negative", l![q("Uneducated"), q("Bounty")]);
    let m = |name: &str, picks: V, quality: &str| d! {"name" => name, "picks" => picks, "quality" => quality};
    ch.set("lifepath", d! {"nationality" => "UCAS", "born_q" => l!["Toughness"], "grow_skills" => l!["Athletics", "Close Combat", "Perception", "Stealth"],
        "grow_area" => "Seattle", "grow_q" => l!["Uneducated"], "coming_skill" => "Firearms", "coming_attr" => "Agility", "coming_attr2" => "Reaction",
        "coming_contact" => "Mafia Don", "coming_q" => l!["Muscles"],
        "modules" => l![
            m("Ganger", l![l!["Reaction"], l!["Firearms"], l!["Stealth"]], ""),
            m("Organized Crime", l![l!["Body"], l!["Firearms"], l!["Athletics"], l!["Edge"]], ""),
            m("Mentor", l![l!["Intuition"], l!["Reaction"], l!["Close Combat"]], ""),
            m("Event: a lucrative theft", l![l!["Reaction"]], "Bounty"),
            m("Guide", l![l!["Intuition"], l!["Athletics"], l!["Stealth"]], ""),
            m("Ganger", l![l!["Body"], l!["Close Combat"], l!["Stealth"]], ""),
            m("Event: body pushed to its limits", l![l!["Body"], l!["Intuition"], l!["Edge"]], "High Pain Tolerance"),
            m("Military", l![l!["Body"], l!["Strength"], l!["Close Combat"]], "")]});
    let c = |name: &str, role: &str, cl: i64, types: V| d! {"name" => name, "role" => role, "connection" => cl, "loyalty" => cl, "types" => types};
    ch.set("contacts", l![c("Mafia Don", "Fixer", 5, l!["Street", "Criminal"]), c("Street Doc", "Street doc", 7, l!["Medical", "Street"]),
                           c("Corporate Secretary", "Secretary", 1, l!["Corporate"])]);
    ch.set("knowledge", l![d! {"name" => "English", "type" => "Native Language"}, d! {"name" => "Seattle Area Knowledge", "type" => "Knowledge"},
        d! {"name" => "Seattle Gangs", "type" => "Knowledge"}, d! {"name" => "Seattle Underworld", "type" => "Knowledge"},
        d! {"name" => "Seattle Streets", "type" => "Knowledge"}, d! {"name" => "Small Unit Tactics", "type" => "Knowledge"},
        d! {"name" => "Seattle Wilderness", "type" => "Knowledge"}]);
    ch
}

#[test]
fn life_path_book_example() {
    setup();
    let ch = life_path_example();
    let r = rules::compute(&ch);
    assert_eq!(r["lifepath"]["status"].s(), "OK", "{:?}", r["lifepath"]["problems"].py());
    let rating = |a: &str| r["attrs"][a]["rating"].int();
    assert_eq!([rating("Body"), rating("Agility"), rating("Reaction"), rating("Strength"), rating("Willpower"), rating("Logic"), rating("Intuition"), rating("Charisma"), rating("Edge")],
               [7, 5, 5, 3, 1, 1, 4, 1, 4], "the example's attributes (p.48)");
    let rank = |s: &str| r["skills"][s]["rank"].int();
    assert_eq!([rank("Athletics"), rank("Close Combat"), rank("Firearms"), rank("Perception"), rank("Stealth")], [4, 5, 6, 2, 5]);
    assert_eq!(r["gives"]["resources"].int(), 225000);
    assert_eq!(r["contact_karma"].int(), 0, "the module points pay for all three contacts");
    assert_eq!(r["lp_contact_unspent"].int(), 0);
    assert!(r["contacts"].l().iter().all(|c| c["status"].s() == "OK"), "{:?}", r["contacts"].py());
    assert_eq!(r["know_free"].int(), 6);
    assert_eq!(r["know_status"].s(), "OK");
    // 50 Karma, less the qualities; the example then raises Willpower to 3 and Strength to 4 (45 Karma)
    let k = &r["karma"];
    assert_eq!(k["attributes"].int(), 0);
    let checks: Vec<(String, String)> = r["checks"].l().iter().map(|c| (c[0].py(), c[1].py())).collect();
    assert_eq!(checks.last().unwrap().0, "Life Path");
    for (t, s) in &checks { if !["Karma", "Nuyen", "Lifestyle (at least 1 month)", "Gear", "Quality rows", "Missions limits (if Missions play)"].contains(&t.as_str()) { assert_eq!(s, "OK", "{t}"); } }
    let mut ch2 = ch.clone();
    ch2["attributes"]["Willpower"].set("karma", 2);
    ch2["attributes"]["Strength"].set("karma", 1);
    let r2 = rules::compute(&ch2);
    assert_eq!(r2["karma"]["attributes"].int(), 45, "Willpower 1 to 3 (25) and Strength 3 to 4 (20), as in the example");
    assert_eq!(r2["attrs"]["Strength"]["rating"].int(), 4);
    // a ninth module, a module taken three times, a missing choice: problems
    let mut ch3 = ch.clone();
    ch3["lifepath"]["modules"].push(crate::d! {"name" => "Ganger", "picks" => crate::l![], "quality" => ""});
    let r3 = rules::compute(&ch3);
    assert!(r3["lifepath"]["problems"].l().iter().any(|p| p.s().contains("Taken more than twice")));
    assert!(r3["lifepath"]["problems"].l().iter().any(|p| p.s().contains("Choose 8 adult modules")));
    // contacts above Charisma paid with Karma instead of points: not allowed; within Charisma: 1 Karma per point
    let mut ch4 = ch.clone();
    ch4["contacts"].push(crate::d! {"name" => "Bartender", "role" => "Bartender", "connection" => 1, "loyalty" => 1, "types" => crate::l!["Street"]});
    let r4 = rules::compute(&ch4);
    assert!(r4["contacts"].l().iter().any(|c| c["status"].s().contains("No contact points")), "{:?}", r4["contacts"].py());
}

/// the Life Path pages (user's request, Dec 2026): its page listed only for Life Path, the priorities replaced by a note, a module added with
/// the picker and its choices drawn, the point columns gone, contacts with types
#[test]
fn life_path_pages() {
    setup();
    let mut app = App::new(None);
    app.ch = life_path_example();
    app.after_change();
    assert!(app.page_shown(LIFEPATH_PAGE));
    app.page = LIFEPATH_PAGE;
    let ui = shown(&mut app);
    let texts: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    assert!(texts.iter().any(|t| t == "8 of 8 chosen"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "+1 to Body, Agility, Reaction, Strength"), "Ganger's first choice");
    assert!(texts.iter().any(|t| t.starts_with("BOD 7 · AGI 5 · REA 5")));
    // the priorities aren't shown on the Identity page
    app.page = 0;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text == "Open the Life Path page"));
    assert!(!ui.cells().iter().any(|c| c.text == "Priorities"));
    // Attributes: no point columns; Skills: the Life Path rank column
    app.page = 1;
    let ui = shown(&mut app);
    assert!(!ui.cells().iter().any(|c| c.text == "Attribute pts" || c.text == "Metatype Adj pts"));
    app.page = 2;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text == "Life Path") && !ui.cells().iter().any(|c| c.text == "Skill pts"));
    // Contacts: types and the Karma column
    app.page = 4;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text == "Type 2") && ui.cells().iter().any(|c| c.text == "Karma"));
    // the picker adds modules; removing one leaves seven and a problem
    app.ch["lifepath"]["modules"].lm().pop();
    app.after_change();
    super::pages::picked(&mut app, PickFor::LifeModules, vec!["Military".into()]);
    app.after_change();
    assert_eq!(app.ch["lifepath"]["modules"].len(), 8);
    assert!(app.r["lifepath"]["slots"][7]["status"].s().starts_with("Choose"), "its choices aren't made yet");
    // another method: no Life Path page, back on Identity
    app.ch.set("method", "Priority");
    app.after_change();
    app.page = LIFEPATH_PAGE;
    app.view();
    assert_eq!(app.page, 0);
    assert!(!app.page_shown(LIFEPATH_PAGE));
    // a Priority character isn't changed by Life Path (no "Life Path" check)
    assert!(app.r["checks"].l().iter().all(|c| c[0].s() != "Life Path"));
}

/// Life Path magic (Companion p.31): a magician's free spells = Magic, more at 5 Karma up to Magic x 2; an aspected magician starts at Magic 2
#[test]
fn life_path_spells() {
    setup();
    let mut ch = life_path_example();
    ch.set("magic_type", "Aspected Magician");
    let r = rules::compute(&ch);
    assert_eq!(r["attrs"]["Magic/Resonance"]["rating"].int(), 2);
    assert_eq!(r["attrs"]["Edge"]["rating"].int(), 3, "no mundane +1 Edge");
    let names: Vec<String> = rules::data().spell.d().unwrap().keys().take(3).cloned().collect();
    for nm in &names { ch["magic"]["spells"].push(nm.as_str()); }
    let r = rules::compute(&ch);
    assert_eq!(r["lp_free_spells"].int(), 2);
    assert_eq!(r["magic_karma"].int(), 5, "one spell past the free two");
    assert_eq!(r["spells_allowed"].int(), 4);
    assert_eq!(r["magic_status"].s(), "OK");
}

/// the printed sheet lists the life modules
#[test]
fn life_path_on_the_sheet() {
    setup();
    let ch = life_path_example();
    let r = rules::compute(&ch);
    let html = crate::sheet::html_sheet(&ch, &r, "test");
    assert!(html.contains("<b>Life Path</b>") && html.contains("Organized Crime"), "the modules on the sheet");
}

/// Life Path's opening modules (user's request, Dec 2026): nationality suggestions with their language (adds the native language),
/// home-area suggestions (adds its Area Knowledge), notes that qualities and the Coming of Age contact are made on their own pages
#[test]
fn life_path_opening_suggestions() {
    setup();
    let mut app = App::new(None);
    app.ch = life_path_example();
    app.ch["lifepath"].set("nationality", "");
    app.ch["lifepath"].set("grow_area", "");
    app.ch["knowledge"] = V::list();
    app.after_change();
    app.page = LIFEPATH_PAGE;
    let ui = shown(&mut app);
    let nat = ui.cells().into_iter().find(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "UCAS (English)")).cloned().expect("nationality suggestions");
    assert!(ui.cells().iter().any(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Seattle (UCAS)")), "area suggestions with their nation");
    assert!(ui.cells().iter().any(|c| c.text.contains("Choose from the qualities on the Qualities page")));
    assert!(ui.cells().iter().any(|c| c.text.starts_with("Choose one of your contacts (create them on the Contacts page)")));
    // a suggestion keeps the nation's name; the button adds its language as the native language
    app.event(Ev::Edit(nat.id, "Tír Tairngire (Sperethiel)".into())); app.view();
    assert_eq!(app.ch["lifepath"]["nationality"].s(), "Tír Tairngire");
    click(&mut app, "Add Sperethiel as the native language");
    assert!(app.ch["knowledge"].l().iter().any(|k| k["name"].s() == "Sperethiel" && k["type"].s() == "Native Language"));
    // typed text is kept as typed; the area's knowledge skill is added by its button
    let ui = shown(&mut app);
    let area = ui.cells().into_iter().find(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Seattle (UCAS)")).cloned().unwrap();
    // a suggestion keeps the area's name, its nation shown beside it
    app.event(Ev::Edit(area.id, "Seattle (UCAS)".into())); app.view();
    assert_eq!(app.ch["lifepath"]["grow_area"].s(), "Seattle");
    assert!(shown(&mut app).cells().iter().any(|c| c.text == "in UCAS"));
    app.event(Ev::Edit(area.id, "Redmond Barrens".into())); app.view();
    click(&mut app, "Add Redmond Barrens Knowledge");
    assert!(app.ch["knowledge"].l().iter().any(|k| k["name"].s() == "Redmond Barrens Knowledge" && k["type"].s() == "Knowledge"));
    // with no qualities or contacts yet, the notes say to make them first
    app.ch["positive"] = V::list(); app.ch["negative"] = V::list(); app.ch["contacts"] = V::list();
    app.after_change();
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text.contains("Add the qualities on the Qualities page first")));
    assert!(ui.cells().iter().any(|c| c.text.starts_with("Create the contact on the Contacts page first")));
}

/// only a quality taken for something has a Detail box (user's request, Dec 2026; QUAL_DETAIL): the others are greyed out, a stray detail
/// from an older file stays editable
#[test]
fn quality_detail_only_where_taken() {
    setup();
    let mut app = App::new(None);
    app.ch["positive"] = crate::l![d! {"name" => "Toughness", "detail" => "", "level" => 1, "override" => ""},
                                   d! {"name" => "Home Ground", "detail" => "", "level" => 1, "override" => ""},
                                   d! {"name" => "Ambidextrous", "detail" => "old note", "level" => 1, "override" => ""}];
    app.after_change();
    app.page = 3;
    let ui = shown(&mut app);
    let edits: Vec<&ui::Cell> = ui.cells().into_iter().filter(|c| c.kind == ui::K_EDIT).collect();
    let home = edits.iter().find(|c| c.text == "neighborhood or host").expect("Home Ground's detail, with what goes there");
    assert!(home.enabled);
    let stray = edits.iter().find(|c| c.value == "old note").expect("the stray detail");
    assert!(stray.enabled, "a stray detail can still be cleared");
    // A-Z: Ambidextrous, Home Ground, Toughness: Toughness's box is the last one and greyed out
    let last = edits.iter().filter(|c| c.text.is_empty() && c.value.is_empty()).last().expect("Toughness's box");
    assert!(!last.enabled, "a quality not taken for anything has no detail");
    // every quality in the list exists
    let dt = rules::data();
    for k in dt.data["qual_detail"].d().unwrap().keys() { assert!(dt.quality.has(k), "{k}"); }
}

/// Life Path: a pick taking an attribute or skill past its maximum flags every pick that raised it (user's request, Dec 2026)
#[test]
fn life_path_picks_past_the_maximum() {
    setup();
    let mut ch = life_path_example();
    assert!(rules::compute(&ch)["lifepath"]["slots"].l().iter().all(|s| s["over"].is_none()), "the book's example is within its limits");
    // the troll's Agility is already at its maximum 5 (Coming of Age); Ganger and Guide add +1 each
    ch["lifepath"]["modules"][0]["picks"][0] = crate::l!["Agility"];
    ch["lifepath"]["modules"][4]["picks"][0] = crate::l!["Agility"];
    // Firearms is at 6 (Coming of Age 4, Ganger, Organized Crime); the second Ganger takes it to 7
    ch["lifepath"]["modules"][5]["picks"][1] = crate::l!["Firearms"];
    let r = rules::compute(&ch);
    let slots = r["lifepath"]["slots"].l();
    let flagged = |i: usize, k: i64, what: &str| slots[i]["over"].l().iter().any(|o| o[0].int() == k && o[2].s().starts_with(what));
    assert!(flagged(0, 0, "Agility 7: above its maximum 5") && flagged(4, 0, "Agility 7"), "{:?}", slots[0]);
    assert!(flagged(0, 1, "Firearms 7: above its maximum 6") && flagged(1, 1, "Firearms 7") && flagged(5, 1, "Firearms 7"), "{:?}", slots[1]);
    assert!(slots[0]["status"].s().starts_with("Agility 7"), "the slot's status");
    let probs: Vec<String> = r["lifepath"]["problems"].l().iter().map(|p| p.py()).collect();
    assert!(probs.iter().any(|p| p.starts_with("Agility 7: above its maximum 5: change one of the picks that raise it (module 1 (Ganger), module 5 (Guide))")), "{probs:?}");
    assert_ne!(r["lifepath"]["status"].s(), "OK");
    // the page shows the flag beside the pick
    let mut app = App::new(None);
    app.ch = ch;
    app.after_change();
    app.page = LIFEPATH_PAGE;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().filter(|c| c.text == "Agility 7: above its maximum 5").count() >= 2);
}

/// contacts' names have Random / Undo like the character's (user's request, Dec 2026): each row its own history, the Add contact
/// dialog too (its history goes with the new row)
#[test]
fn contact_name_random_and_undo() {
    setup();
    let mut app = App::new(None);
    app.ch["contacts"] = crate::l![d! {"name" => "Mafia Don", "role" => "Fixer", "connection" => 1, "loyalty" => 1}];
    app.after_change();
    app.page = 4;
    let ui = shown(&mut app);
    let randoms: Vec<i32> = ui.cells().iter().filter(|c| c.text == "Random").map(|c| c.id).collect();
    assert_eq!(randoms.len(), 1, "one per contact row");
    app.event(Ev::Click(randoms[0])); app.view();
    let n1 = app.ch["contacts"][0]["name"].py();
    assert_ne!(n1, "Mafia Don");
    assert_eq!(app.st.contact_name_hist[&0], vec!["Mafia Don".to_string()]);
    assert!(app.st.name_hist.is_empty(), "the character's own history isn't touched");
    click(&mut app, "Undo");
    assert_eq!(app.ch["contacts"][0]["name"].s(), "Mafia Don");
    // the Add contact dialog
    click(&mut app, "Add contact…");
    click(&mut app, "Random");
    let n2 = match app.dialogs.last() { Some(Dlg::Contact { c }) => c["name"].py(), _ => panic!("the dialog") };
    assert!(!n2.is_empty());
    let ui = shown(&mut app);
    let role = ui.cells().into_iter().find(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Fixer")).cloned().unwrap();
    app.event(Ev::Edit(role.id, "Fixer".into())); app.view();
    click(&mut app, "Add");
    assert_eq!(app.ch["contacts"][1]["name"].s(), n2);
    assert_eq!(app.st.contact_name_hist[&1], vec![String::new()], "Undo on the new row goes back to the blank name");
}

/// Life Path contacts say how they're paid (user's request, Dec 2026): each module's points and the Karma for the rest, and a table
/// of every module's points, used and left
#[test]
fn life_path_contacts_paid_with() {
    setup();
    let mut ch = life_path_example();
    let r = rules::compute(&ch);
    let don = &r["contacts"][0];
    assert!(don["lp_from"].l().iter().any(|x| x[0].s() == "Coming of Age" && x[1].int() == 4), "{:?}", don["lp_from"]);
    assert_eq!(don["lp_paid"].s(), "10 points from 4 modules");
    assert!(don["lp_how"].s().contains("Paid with: Coming of Age 4, Ganger (module 1) 2"), "{:?}", don["lp_how"]);
    assert_eq!(r["contacts"][2]["lp_paid"].s(), "2 points: Military (module 8)");
    assert!(don["lp_how"].s().starts_with("Connection 5 + Loyalty 5 = 10 points (2 to buy the contact at 1 / 1, 8 to raise the ratings)"));
    let srcs = r["lp_contact_sources"].l();
    assert_eq!(srcs.iter().map(|x| x["used"].int()).sum::<i64>(), 26, "every point used");
    assert!(srcs.iter().any(|x| x["module"].s() == "Ganger (module 1)" && x["types"].s() == "Criminal, Street"));
    assert!(srcs.iter().any(|x| x["module"].s() == "Coming of Age" && x["types"].s() == "only Mafia Don"));
    // with Charisma 3 the secretary's Loyalty 2 and Connection 2 are 2 points no module has left: Karma
    ch["attributes"]["Charisma"].set("karma", 2);
    ch["contacts"][2].set("connection", 2); ch["contacts"][2].set("loyalty", 2);
    let r = rules::compute(&ch);
    assert_eq!(r["contacts"][2]["lp_karma"].int(), 2);
    assert!(r["contacts"][2]["lp_paid"].s().ends_with("Karma 2"), "{:?}", r["contacts"][2]["lp_paid"]);
    // the page shows them
    let mut app = App::new(None);
    app.ch = ch;
    app.after_change();
    app.page = 4;
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text == "Paid with") && ui.cells().iter().any(|c| c.text == "For contacts of type"));
    assert!(ui.cells().iter().any(|c| c.text.ends_with("Karma 2")));
}

/// Interface > Experimental features (user's request, Dec 2026; off whenever the app starts, not saved): Life Path is hidden while it's off (a Life Path
/// character keeps its method and page); the Generate Character page is always listed, last (out of experimental, Dec 2026)
#[test]
fn experimental_features_menu() {
    setup();
    let mut app = App::new(None);
    assert!(!app.settings.experimental && app.view()["experimental"] == false, "off by default");
    // off whenever the app starts (user's request, Dec 2026): a saved "on" is ignored and it's never written
    let saved = crate::value::V::parse(r#"{"experimental": true, "lastdir": "/x"}"#).unwrap();
    let st = super::Settings::from_value(&saved);
    assert!(!st.experimental && st.lastdir == "/x", "starts off even if a file says on");
    let mut on = super::Settings::from_value(&saved); on.experimental = true;
    assert!(!on.to_value().has("experimental"), "not saved");
    // the Generate page's choices aren't kept between runs either (user's request, Dec 2026)
    let saved = crate::value::V::parse(r#"{"gen": {"batch": 7}}"#).unwrap();
    let mut st = super::Settings::from_value(&saved);
    assert!(st.gen.is_none(), "a saved generator setting is ignored");
    st.gen = crate::value::V::parse(r#"{"batch": 7}"#).unwrap();
    assert!(!st.to_value().has("gen"), "the generator's choices aren't saved");
    let methods = |app: &mut App| -> Vec<String> {
        app.page = 0;
        let ui = shown(app);
        ui.cells().into_iter().find(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Sum-to-Ten")).map(|c| c.opts.to_vec()).unwrap()
    };
    assert!(methods(&mut app).contains(&"Life Path".to_string()), "Life Path is offered with experimental features off (out of experimental, Jan 2027)");
    let nav = |app: &mut App| -> Vec<String> { app.view()["nav"].as_array().unwrap().iter().map(|n| n["text"].as_str().unwrap().to_string()).collect() };
    assert_eq!(nav(&mut app).last().unwrap(), "Generate Character", "the Generate page is listed, last, with experimental features off");
    app.menu(&format!("page:{GENERATE_PAGE}"));
    assert_eq!(app.page, GENERATE_PAGE);
    // on: Life Path is there too
    app.menu("experimental");
    assert!(app.settings.experimental && app.view()["experimental"] == true);
    assert!(methods(&mut app).contains(&"Life Path".to_string()));
    assert_eq!(nav(&mut app).last().unwrap(), "Generate Character", "listed last");
    // off again: a Life Path character keeps Life Path and its page
    app.menu("experimental");
    app.view();
    app.ch = life_path_example();
    app.after_change();
    assert!(methods(&mut app).contains(&"Life Path".to_string()) && app.page_shown(LIFEPATH_PAGE), "an existing Life Path character stays editable");
}

#[test]
fn generated_characters_are_legal_and_usable() {
    // Generate Character (gen.rs): every archetype makes a legal character, with every gear row OK (programs on a deck / RCC
    // with free slots, agents on an agent box or deck, ammunition for a weapon carried); the same seed makes the same one
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    assert_eq!(arches.len(), super::generate::ARCHETYPES.len());
    for ai in 0..arches.len() {
        assert_eq!(arches[ai]["name"].py(), super::generate::ARCHETYPES[ai].0);
        for seed in [1u64, 7] {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64);
            let out = super::gen::generate(&base, &o, seed);
            assert!(out.problems.is_empty(), "{} seed {seed}: {:?}", arches[ai]["name"].py(), out.problems);
            let r = rules::compute(&out.ch);
            assert!(r["legal"].truthy(), "{} seed {seed}", arches[ai]["name"].py());
            for (i, g) in r["gear"].l().iter().enumerate() { assert_eq!(g["status"].py(), "OK", "{} seed {seed}: {}", arches[ai]["name"].py(), out.ch["gear"][i]["name"].py()); }
            for g in out.ch["gear"].l() { assert!(g.d().unwrap().keys().all(|k| !k.starts_with('_')), "private marks removed"); }
            // a program, agent or autosoft always runs on something
            for g in out.ch["gear"].l() {
                let k = rules::acc_kind(g["name"].s());
                if k.as_deref() == Some(rules::PROGRAM) || k.as_deref() == Some(rules::AGENT) { assert!(g["contents"].truthy(), "{}: {} runs on nothing", arches[ai]["name"].py(), g["name"].py()); }
            }
        }
    }
    let mut o = super::gen::default_opts(); o.set("arch", 3);
    let (a, b) = (super::gen::generate(&base, &o, 42), super::gen::generate(&base, &o, 42));
    assert_eq!(a.ch.to_json(None), b.ch.to_json(None), "same seed, same character");
}

#[test]
fn generate_with_must_include() {
    // Must include: an Agent Rating 4 on a Commlink gets a commlink of Device Rating 4+ with an Agent Box (Hack & Slash p.43, p.60);
    // a skillsoft gets a skilljack; a quality, a skill rank and a spell are taken
    setup();
    let base = rules::new_character();
    let mut o = super::gen::default_opts();
    o.set("arch", 6);          // Street Samurai: no deck
    o.set("force", crate::l![
        crate::d!{"kind" => "Gear", "name" => "Agent", "rating" => 4, "qty" => 1, "on" => "Commlink", "detail" => ""},
        crate::d!{"kind" => "Gear", "name" => "Activesoft", "rating" => 2, "qty" => 1, "on" => "Any", "detail" => "Piloting"},
        crate::d!{"kind" => "Quality", "name" => "Ambidextrous", "rating" => "", "qty" => 1, "on" => "", "detail" => ""},
        crate::d!{"kind" => "Skill", "name" => "Piloting", "rating" => 3, "qty" => 1, "on" => "", "detail" => ""}]);
    for seed in [1u64, 2, 3] {
        let out = super::gen::generate(&base, &o, seed);
        assert!(out.problems.is_empty(), "seed {seed}: {:?}", out.problems);
        let ch = &out.ch;
        let r = rules::compute(ch);
        let gear = ch["gear"].l();
        let agent = gear.iter().find(|g| g["name"].s() == "Agent").expect("agent");
        assert_eq!(agent["rating"].int(), 4);
        let host = gear.iter().find(|g| g["name"].py() == agent["contents"].py()).expect("agent's host");
        assert_eq!(rules::data().gear[host["name"].s()]["cat"].s(), "Commlink");
        assert!(rules::comm_stats(&rules::data().gear[host["name"].s()]).0 >= 4, "Device Rating 4 or more");
        assert!(gear.iter().any(|g| g["name"].s() == "Agent Box" && g["contents"].py() == host["name"].py()), "with an agent box");
        let soft = gear.iter().find(|g| g["name"].s() == "Activesoft").expect("skillsoft");
        assert_eq!(soft["contents"].s(), "Skilljack");
        assert!(ch["positive"].l().iter().any(|q| q["name"].s() == "Ambidextrous"));
        assert!(r["skills"]["Piloting"]["rank"].num() >= 3.0);
        for (i, g) in r["gear"].l().iter().enumerate() { assert_eq!(g["status"].py(), "OK", "{}", gear[i]["name"].py()); }
    }
    // the On choices: a kind or any item that can hold it
    let hosts = super::gen::host_choices("Agent");
    assert!(hosts.iter().any(|h| h == "Commlink") && hosts.iter().any(|h| h == "Cyberdeck"));
}

#[test]
fn generate_page_makes_a_character() {
    setup();
    let mut app = App::new(None);
    app.settings.experimental = true;
    app.page = super::GENERATE_PAGE;
    app.st.gen_arch = Some(3);
    super::generate::opts(&mut app).set("seed", "5");
    let before = app.ch.clone();
    super::generate::generate_one(&mut app);
    assert_eq!(app.ch["concept"].s(), "Decker");
    assert!(app.r["legal"].truthy() && app.dirty);
    assert!(app.st.gen_report[0].starts_with('+'), "{:?}", app.st.gen_report);
    let ui = shown(&mut app);
    let undo = ui.cells().iter().find(|c| c.text == "Undo generate / reset").map(|c| c.id).expect("undo");
    assert!(ui.cells().iter().any(|c| c.text == "Must include"));
    app.event(Ev::Click(undo)); app.view();
    assert_eq!(app.ch.to_json(None), before.to_json(None), "Undo puts the character back");
    // Reset to defaults (asks first): options, Must include, archetype and seed back to the defaults, the character fields on the
    // page cleared (method Priority); Undo brings them back
    super::generate::generate_one(&mut app);
    super::generate::opts(&mut app).set("focus", "Generalist");
    super::generate::opts(&mut app)["force"].push(d! {"kind" => "Skill", "name" => "Piloting", "rating" => 3, "qty" => 1, "on" => "", "detail" => ""});
    app.ch.set("method", "Sum-to-Ten");
    let generated = app.ch.to_json(None);
    assert!(app.ch["name"].truthy() && app.ch["metatype"].truthy() && app.ch["magic_type"].truthy());
    let reset = shown(&mut app).cells().iter().find(|c| c.text == "Reset to defaults").map(|c| c.id).expect("reset button");
    app.event(Ev::Click(reset)); app.view();
    assert!(matches!(app.dialogs.last(), Some(super::Dlg::Ask { .. })), "asks first");
    app.dialogs.clear();
    super::generate::reset(&mut app);
    assert_eq!(app.settings.gen.to_json(None), super::gen::default_opts().to_json(None));
    assert_eq!(app.st.gen_arch, None);
    for k in ["name", "concept", "metatype", "collective", "magic_type"] { assert_eq!(app.ch[k].s(), "", "{k} cleared"); }
    assert_eq!(app.ch["method"].s(), "Priority");
    let ui = shown(&mut app);
    let undo = ui.cells().iter().find(|c| c.text == "Undo generate / reset").map(|c| c.id).expect("undo after reset");
    app.event(Ev::Click(undo)); app.view();
    assert_eq!(app.ch.to_json(None), generated, "Undo brings the character fields back");
}

#[test]
fn generate_heavy_augmentation_and_ware_kinds() {
    // Heavy: ware for the archetype's work down to about Essence 1, the money spent (at most 5,000¥ left), still legal for every
    // archetype; the archetype's own ware isn't dropped for clashing extras; ware kinds left out aren't bought
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    for ai in 0..arches.len() {
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", "Heavy");
        let out = super::gen::generate(&base, &o, 3);
        assert!(out.problems.is_empty(), "{}: {:?}", arches[ai]["name"].py(), out.problems);
    }
    let mut o = super::gen::default_opts(); o.set("arch", 6); o.set("aug", "Heavy");          // Street Samurai
    let out = super::gen::generate(&base, &o, 1);
    let r = rules::compute(&out.ch);
    assert!(r["essence"].num() < 2.0, "Essence {}", r["essence"].py());
    assert!(r["nuyen"]["remaining"].num() <= 5000.0);
    for nm in ["Wired reflexes 1", "Dermal plating", "Muscle replacement"] { assert!(out.ch["gear"].l().iter().any(|g| g["name"].s() == nm), "{nm} kept"); }
    o.set("ware_off", crate::l!["Bioware"]);
    let out = super::gen::generate(&base, &o, 1);
    assert!(out.problems.is_empty(), "{:?}", out.problems);
    assert!(!out.ch["gear"].l().iter().any(|g| rules::data().gear[g["name"].s()]["cat"].s() == "Bioware"), "no bioware");
    assert!(out.ch["gear"].l().iter().any(|g| rules::data().gear[g["name"].s()]["cat"].s() == "Cyberware"), "cyberware still");
    // better grades with spare nuyen on More gear: the ware fitted in a host (smartlink in cybereyes) takes the host's grade
    let mut o = super::gen::default_opts(); o.set("arch", 6); o.set("nuyen", "More gear"); o.set("grade_min", "Alphaware");
    for seed in 1..=4u64 {
        let out = super::gen::generate(&base, &o, seed);
        assert!(out.problems.is_empty(), "seed {seed}: {:?}", out.problems);
        let r = rules::compute(&out.ch);
        for (i, g) in r["gear"].l().iter().enumerate() { assert_eq!(g["status"].py(), "OK", "seed {seed}: {}", out.ch["gear"][i]["name"].py()); }
    }
}

#[test]
fn generate_archetype_and_concept_in_sync() {
    setup();
    let mut app = App::new(None);
    app.settings.experimental = true;
    app.page = super::GENERATE_PAGE;
    super::generate::set_arch(&mut app, Some(3));
    assert_eq!(app.ch["concept"].s(), "Decker", "choosing the archetype fills in the concept");
    app.ch.set("concept", "face");
    shown(&mut app);
    assert_eq!(app.st.gen_arch, Some(4), "typing an archetype's name as the concept chooses it");
    app.ch.set("concept", "Retired wageslave");
    shown(&mut app);
    assert_eq!(app.st.gen_arch, None, "any other concept: Any");
    super::generate::set_arch(&mut app, None);
    assert_eq!(app.ch["concept"].s(), "");
    // generating with Any: the concept and the archetype match afterwards
    super::generate::opts(&mut app).set("seed", "9");
    super::generate::generate_one(&mut app);
    shown(&mut app);
    let a = app.st.gen_arch.expect("an archetype");
    assert_eq!(app.ch["concept"].s(), super::generate::ARCHETYPES[a].0);
}

/// Generate N to a folder (up to 10,000; user's request, Dec 2026): runs in the background with a progress line and Stop; the
/// files are saved, the report comes when it's finished; the Generate page is out of experimental
#[test]
fn generate_batch_in_the_background() {
    use std::sync::atomic::Ordering::Relaxed;
    setup();
    let dir = std::env::temp_dir().join(format!("sr6-batch-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = App::new(None);
    assert!(!app.settings.experimental);
    app.page = GENERATE_PAGE;
    super::generate::opts(&mut app).set("batch", 50_000);
    assert!(shown(&mut app).cells().iter().any(|c| c.text == "Generate 10000 to a folder…"), "at most 10,000");
    // the work itself: 3 characters saved, all legal
    let b = std::sync::Arc::new(super::generate::Batch { total: 3, done: Default::default(), legal: Default::default(), stop: Default::default(),
                                                        finished: Default::default(), report: Default::default() });
    app.st.gen_batch = Some(b.clone());
    assert!(app.pending(), "the front end keeps redrawing while it runs");
    let ui = shown(&mut app);
    assert!(ui.cells().iter().any(|c| c.text.starts_with("Generating: 0 of 3")), "progress shown");
    assert!(ui.cells().iter().any(|c| c.text == "Stop"));
    let o = super::generate::opts(&mut app).clone();
    let mut o = o; o.set("batch_pdf", true);          // and a PDF of each (user's request, Dec 2026)
    super::generate::run_batch(&b, &app.ch.clone(), &o, 11, dir.to_str().unwrap());
    let files: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
    assert_eq!(files.iter().filter(|f| f.ends_with(".sr6")).count(), 3, "{files:?}");
    assert_eq!(files.iter().filter(|f| f.ends_with(".pdf")).count(), 3, "{files:?}");
    for f in files.iter().filter(|f| f.ends_with(".pdf")) { assert!(std::fs::read(dir.join(f)).unwrap().starts_with(b"%PDF")); }
    assert_eq!((b.done.load(Relaxed), b.legal.load(Relaxed)), (3, 3));
    shown(&mut app);
    assert!(app.st.gen_batch.is_none() && !app.pending());
    assert!(app.st.gen_report[0].starts_with("+3 of 3 legal characters saved"), "{:?}", app.st.gen_report);
    // stopped: what's saved stays
    let b = std::sync::Arc::new(super::generate::Batch { total: 10_000, done: Default::default(), legal: Default::default(), stop: Default::default(),
                                                        finished: Default::default(), report: Default::default() });
    b.stop.store(true, Relaxed);
    super::generate::run_batch(&b, &app.ch.clone(), &o, 20, dir.to_str().unwrap());
    assert_eq!(b.done.load(Relaxed), 0);
    assert!(b.report.lock().unwrap()[0].contains("stopped after 0 of 10000"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Generate Character options (user's requests, Dec 2026): "Attributes at least" (every attribute but Magic / Resonance at
/// least that, up to one below its maximum), the augmentation level Maximize (as much ware as possible) and qualities Many
#[test]
fn generate_attribute_minimum_and_maximize() {
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    let t = std::time::Instant::now();
    let mut ess = vec![];
    for ai in 0..arches.len() {
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("attr_min", 3);
        let out = super::gen::generate(&base, &o, 5);
        assert!(out.problems.is_empty(), "{}: {:?}", arches[ai]["name"].py(), out.problems);
        let r = rules::compute(&out.ch);
        for a in rules::data().attrs.iter().filter(|a| a.as_str() != "Magic/Resonance") {
            let x = &r["attrs"][a.as_str()];
            assert!(x["rating"].int() >= 3.min(x["eff_max"].int() - 1), "{} {a} {}", arches[ai]["name"].py(), x["rating"].py());
        }
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", "Maximize");
        let out = super::gen::generate(&base, &o, 5);
        assert!(out.problems.is_empty(), "Maximize {}: {:?}", arches[ai]["name"].py(), out.problems);
        let r = rules::compute(&out.ch);
        for (i, g) in r["gear"].l().iter().enumerate() { assert!(g["status"].s() == "OK" || g["status"].s().is_empty(), "{}: {} {}", arches[ai]["name"].py(), out.ch["gear"][i]["name"].py(), g["status"].py()); }
        if arches[ai]["magic"].s() == "Mundane" { ess.push((arches[ai]["name"].py(), r["essence"].num(), r["nuyen"]["remaining"].num())); }
    }
    println!("Maximize mundane Essence: {ess:?}; {:?} for all", t.elapsed());
    // down to about Essence 0.1, unless the money ran out first (a month of the lifestyle stays paid)
    for (nm, e, left) in &ess { assert!(*e < 1.5 || *left < 10_000.0, "{nm}: Essence {e}, {left}¥ left"); }
    // Many qualities: more than Several, still legal
    for ai in 0..arches.len() {
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("quals", "Many");
        let out = super::gen::generate(&base, &o, 2);
        assert!(out.problems.is_empty(), "Many {}: {:?}", arches[ai]["name"].py(), out.problems);
        assert!(out.ch["positive"].len() + out.ch["negative"].len() >= 4, "{}: {} qualities", arches[ai]["name"].py(), out.ch["positive"].len() + out.ch["negative"].len());
    }
    // spare Karma on a positive quality, skills and attributes (user's request, Dec 2026)
    let mut raised = 0;
    for ai in 0..arches.len() {
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("karma", "Positive quality, skills and attributes"); o.set("quals", "None");
        let out = super::gen::generate(&base, &o, 4);
        assert!(out.problems.is_empty(), "Karma {}: {:?}", arches[ai]["name"].py(), out.problems);
        let r = rules::compute(&out.ch);
        assert!(r["karma"]["remaining"].num() <= 5.0 || out.ch["positive"].len() > 0, "{}: Karma {} left", arches[ai]["name"].py(), r["karma"]["remaining"].py());
        if out.ch["attributes"].d().unwrap().values().any(|a| a["karma"].int() > 0) { raised += 1; }
    }
    assert!(raised > 0, "attributes raised with Karma too");
    // spare nuyen on More gear of a chosen kind (user's request, Dec 2026): some of that kind bought, still legal
    let areas_of = |k: &str| -> Vec<&str> { match k {
        "Weapons" => vec!["Blades", "Clubs", "Pistols", "Rifles", "Guns", "Shotguns", "Machine", "Tasers", "Bows", "Throwing", "Weapons"],
        "Armor" => vec!["Armor", "Shields"], "Matrix and electronics" => vec!["Commlinks", "Cyberdecks", "Electronics", "Software"],
        "Vehicles and drones" => vec!["Bikes", "Cars", "Trucks", "Boats", "Rotorcraft", "Fixed-wing", "drones", "Drones"], _ => vec!["Tools", "Misc"] } };
    for kind in ["Weapons", "Armor", "Matrix and electronics", "Vehicles and drones", "Tools and survival", "Augmentation"] {
        // the Street Samurai; for Augmentation the Face (the samurai's own ware already takes the Essence Normal allows)
        let ai = if kind == "Augmentation" { arches.l().iter().position(|a| a["name"].s() == "Face").unwrap() as i64 } else { 6 };
        let mut o = super::gen::default_opts(); o.set("arch", ai); o.set("nuyen", "More gear"); o.set("gear_kind", kind);
        let out = super::gen::generate(&base, &o, 3);
        assert!(out.problems.is_empty(), "{kind}: {:?}", out.problems);
        let note = out.notes.iter().find(|x| x.starts_with(&format!("Spare nuyen on {}", kind.to_lowercase()))).unwrap_or_else(|| panic!("{kind}: {:?}", out.notes));
        if kind == "Augmentation" { assert!(note.contains(": added "), "{note}"); } else {
            let first = note.split(": added ").nth(1).unwrap().split(", ").next().unwrap();
            let area = rules::data().gear[first]["area"].py();
            assert!(areas_of(kind).iter().any(|a| area.contains(a)), "{kind}: {first} is in {area}");
        }
    }
    // focus attribute and skill (user's request, Dec 2026): the attribute at its maximum, the skill at 6, the metatype with the
    // highest maximum when it isn't kept
    let mut short = vec![];
    for ai in 0..arches.len() {
        for (fa, fs) in [("Agility", "Firearms"), ("Strength", "Close Combat"), ("Charisma", "Influence")] {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("focus_attr", fa); o.set("focus_skill", fs);
            let out = super::gen::generate(&base, &o, 7);
            assert!(out.problems.is_empty(), "focus {} {fa}/{fs}: {:?}", arches[ai]["name"].py(), out.problems);
            let r = rules::compute(&out.ch);
            let x = &r["attrs"][fa];
            assert!(x["rating"].int() >= x["eff_max"].int() - 1 && r["skills"][fs]["rank"].int() >= 5, "{} {fa} {} {fs} {}", arches[ai]["name"].py(), x["rating"].py(), r["skills"][fs]["rank"].py());
            if x["rating"].int() < x["eff_max"].int() || r["skills"][fs]["rank"].int() < 6 {
                short.push(format!("{} {fa} {}/{} {fs} {}", arches[ai]["name"].py(), x["rating"].py(), x["eff_max"].py(), r["skills"][fs]["rank"].py()));
            }
            if fa == "Strength" { let m = &rules::data().metatype[out.ch["metatype"].s()]; assert!(m["Strength"].int() >= 9, "{}: {}", arches[ai]["name"].py(), out.ch["metatype"].py()); }
        }
    }
    println!("focus short: {short:?}");          // short by one when the last step costs more Karma than is left (Strength 10: 50)
    // Edge kept between at least / at most (user's request, Dec 2026): legal; 7 / 7 reaches the metatype's maximum (or above the
    // archetype's usual Edge), with the highest-Edge metatype; at most 1 leaves it at the start unless the adjustment points can
    // go nowhere else (a note says so); 3-4 lands in the range or says why not; "Fits the archetype" ticked = as before
    let best_edge = rules::data().data["metatypes"].l().iter().map(|m| m["Edge"].int()).max().unwrap();
    for ai in 0..arches.len() {
        for (lo, hi) in [(1, 1), (7, 7), (3, 4)] {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64);
            o.set("edge_fit", false); o.set("edge_min", lo); o.set("edge_max", hi);
            let out = super::gen::generate(&base, &o, 8);
            let name = arches[ai]["name"].py();
            assert!(out.problems.is_empty(), "Edge {lo}-{hi} {name}: {:?}", out.problems);
            let e = &rules::compute(&out.ch)["attrs"]["Edge"];
            let (rt, noted) = (e["rating"].int(), |w: &str| out.notes.iter().any(|x| x.contains(w)));
            if lo == 7 {
                let mut o2 = super::gen::default_opts(); o2.set("arch", ai as i64);
                let usual = rules::compute(&super::gen::generate(&base, &o2, 8).ch)["attrs"]["Edge"]["rating"].int();
                assert!(rt > usual || rt >= e["eff_max"].int(), "{name}: Edge {rt} of {} (usually {usual})", e["eff_max"].py());
                if rt < e["eff_max"].int() - 1 { println!("Edge maximum short: {name} {rt} of {}", e["eff_max"].py()); }
                assert_eq!(rules::data().metatype[out.ch["metatype"].s()]["Edge"].int(), best_edge, "{name}: {}", out.ch["metatype"].py());
            } else {
                assert!(rt <= hi || noted("can go nowhere else"), "{name}: Edge {rt}, at most {hi}");
                assert!(rt >= lo || noted("below its"), "{name}: Edge {rt}, at least {lo}");
            }
        }
    }
    // more than points can pay: Karma, and a problem when even that isn't enough
    let mut o = super::gen::default_opts(); o.set("arch", 6); o.set("attr_min", 6);
    let out = super::gen::generate(&base, &o, 5);
    assert!(out.problems.iter().any(|p| p.starts_with("Attributes at least 6")) || out.notes.iter().any(|p| p.contains("only one attribute")), "{:?}", out.problems);
}

/// with cybereyes (cyberears), eye (ear) ware goes into their Capacity, not on its own with Essence (user's ruling, Dec 2026)
#[test]
fn eye_and_ear_ware_in_cybereyes_and_cyberears() {
    setup();
    let g = |n: &str, c: &str| crate::d! {"name" => n, "rating" => "", "qty" => "", "grade" => "", "capacity" => false, "contents" => c, "in_play" => false};
    let st = |ch: &V, i: usize| rules::compute(ch)["gear"][i]["status"].py();
    let mut ch = rules::new_character();
    ch.set("gear", crate::l![g("Low-light vision (eye)", ""), g("Orientation system", "")]);
    assert_eq!(st(&ch, 0), "OK", "no cybereyes: on its own is fine");
    assert_eq!(st(&ch, 1), "OK");
    ch["gear"].push(g("Cybereyes 2", "")); ch["gear"].push(g("Cyberears 2", ""));
    assert!(st(&ch, 0).starts_with("You have cybereyes: eye ware goes in their Capacity"), "{}", st(&ch, 0));
    assert!(st(&ch, 1).starts_with("You have cyberears: ear ware goes in their Capacity"), "{}", st(&ch, 1));
    ch["gear"][0].set("contents", "Cybereyes 2"); ch["gear"][1].set("contents", "Cyberears 2");
    assert_eq!(st(&ch, 0), "OK"); assert_eq!(st(&ch, 1), "OK");
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][0]["ess"].num(), 0.0, "no Essence in the host");
    // the generator puts eye ware into the cybereyes it has
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    for ai in 0..arches.len() {
        let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", "Maximize");
        let out = super::gen::generate(&base, &o, 9);
        assert!(out.problems.is_empty(), "{}: {:?}", arches[ai]["name"].py(), out.problems);
    }
}

/// the generator spends nothing on ware that gives nothing (user's request, Dec 2026): attribute augmentation tops out at +4
/// (Wired reflexes 1 with Reaction enhancers 4: the fourth adds nothing), Initiative at 5D6
#[test]
fn generator_buys_no_useless_ware() {
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    let sig = |r: &V| -> Vec<i64> { let mut v: Vec<i64> = rules::data().attrs.iter().map(|a| r["attrs"][a.as_str()]["augmented"].int()).collect(); v.push(rules::init_dice(r)); v };
    let t = std::time::Instant::now();
    for aug in ["Normal", "Heavy", "Maximize"] {
        for ai in 0..arches.len() {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", aug);
            let out = super::gen::generate(&base, &o, 11);
            assert!(out.problems.is_empty(), "{aug} {}: {:?}", arches[ai]["name"].py(), out.problems);
            let r = rules::compute(&out.ch);
            let s0 = sig(&r);
            for i in 0..out.ch["gear"].len() {
                let it = &out.ch["gear"][i];
                let g = &rules::data().gear[it["name"].s()];
                if !(rules::AUG_CATS.contains(&g["cat"].s()) && (g["battr"].truthy() || g["ib"].num() > 0.0)) { continue; }
                let rt = it["rating"].int();
                if g["rmax"].int() > 0 && rt > g["rmin"].int().max(1) {
                    let mut c = out.ch.clone(); c["gear"][i].set("rating", rt - 1);
                    assert_ne!(sig(&rules::compute(&c)), s0, "{aug} {}: {} Rating {rt} could be lower", arches[ai]["name"].py(), it["name"].py());
                }
                let mut c = out.ch.clone(); c["gear"].lm().remove(i);
                if !out.ch["gear"].l().iter().any(|x| rules::is_accessory(x) && x["contents"].s() == it["name"].s()) {
                    assert_ne!(sig(&rules::compute(&c)), s0, "{aug} {}: {} adds nothing", arches[ai]["name"].py(), it["name"].py());
                }
            }
        }
    }
    println!("useless-ware check: {:?}", t.elapsed());
}

#[test]
fn generate_ware_grades_variety_and_leftover() {
    // user's request, Dec 2026: ware from used to deltaware within an at least / at most range, more varied ware (geneware too, not
    // cybereyes every time) and little money left over
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    let ware = |nm: &str| rules::WARE_CATS.contains(&rules::data().gear[nm]["cat"].s());
    for (lo, hi) in [("Alphaware", "Betaware"), ("Used", "Used"), ("Deltaware", "Deltaware")] {
        for ai in 0..arches.len() {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", "Heavy"); o.set("grade_min", lo); o.set("grade_max", hi);
            let out = super::gen::generate(&base, &o, 3);
            let name = arches[ai]["name"].py();
            assert!(out.problems.is_empty(), "{lo}-{hi} {name}: {:?}", out.problems);
            let r = rules::compute(&out.ch);
            let range: Vec<&str> = super::gen::GRADES.iter().copied().skip_while(|g| *g != lo).take_while(|g| *g != hi).chain([hi]).collect();
            for (i, g) in out.ch["gear"].l().iter().enumerate() {
                assert_eq!(r["gear"][i]["status"].py(), "OK", "{lo}-{hi} {name}: {}", g["name"].py());
                if ware(g["name"].s()) { assert!(range.contains(&rules::grade_of(g).as_str()), "{lo}-{hi} {name}: {} is {}", g["name"].py(), rules::grade_of(g)); }
            }
        }
    }
    // any grade (the default): a spread of grades, geneware, cybereyes on fewer than half, little money left
    let (mut grades, mut eyes, mut gene, mut n, mut lefts) = (std::collections::BTreeSet::new(), 0, 0, 0, vec![]);
    for ai in 0..arches.len() {
        for seed in 1..=2u64 {
            let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", "Heavy");
            let out = super::gen::generate(&base, &o, seed);
            assert!(out.problems.is_empty(), "{}: {:?}", arches[ai]["name"].py(), out.problems);
            n += 1;
            let g = out.ch["gear"].l();
            for x in g { if ware(x["name"].s()) { grades.insert(rules::grade_of(x)); } }
            if g.iter().any(|x| x["name"].s().starts_with("Cybereyes")) { eyes += 1; }
            if g.iter().any(|x| rules::data().gear[x["name"].s()]["cat"].s() == "Geneware") { gene += 1; }
            lefts.push(rules::compute(&out.ch)["nuyen"]["remaining"].num());
        }
    }
    assert_eq!(grades.len(), 5, "{grades:?}");
    assert!(eyes * 2 < n, "cybereyes on {eyes} of {n}");
    assert!(gene * 4 > n, "geneware on {gene} of {n}");
    lefts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(lefts[lefts.len() / 2] <= 1000.0, "median left {}", lefts[lefts.len() / 2]);
    assert!(lefts.iter().all(|x| *x >= 0.0 && *x <= 5000.0), "{lefts:?}");
}

#[test]
fn generate_eyes_make_sense() {
    // user's request, Dec 2026: cybereyes only when worth it: holding the mods for the natural vision they replace (elf / ork low-light,
    // dwarf / troll thermographic) and at least two mods, one beyond that; no implant copying natural vision; cybereyes not a given
    setup();
    let base = rules::new_character();
    let arches = super::gen::archetypes();
    let (mut n, mut eyes) = (0, 0);
    for aug in ["Normal", "Heavy", "Maximize"] {
        for ai in 0..arches.len() {
            for seed in 1..=2u64 {
                let mut o = super::gen::default_opts(); o.set("arch", ai as i64); o.set("aug", aug);
                let out = super::gen::generate(&base, &o, seed);
                let who = format!("{aug} {} seed {seed} ({})", arches[ai]["name"].py(), out.ch["metatype"].py());
                assert!(out.problems.is_empty(), "{who}: {:?}", out.problems);
                let racial = rules::data().metatype[out.ch["metatype"].s()]["racial"].py().to_lowercase();
                let mut nat = vec![];
                if racial.contains("low-light") { nat.push("Low-light vision (eye)"); }
                if racial.contains("thermographic") { nat.push("Thermographic vision (eye)"); }
                let g = out.ch["gear"].l();
                n += 1;
                match g.iter().find(|x| x["name"].s().starts_with("Cybereyes")) {
                    Some(h) => {
                        eyes += 1;
                        let host = h["name"].py();
                        let fitted: Vec<String> = g.iter().filter(|x| x["contents"].py() == host && rules::is_accessory(x)).map(|x| x["name"].py()).collect();
                        for m in &nat { assert!(fitted.iter().any(|f| f == m), "{who}: {host} without {m}: {fitted:?}"); }
                        assert!(fitted.len() >= 2 && fitted.iter().any(|f| !nat.contains(&f.as_str())), "{who}: {host} with {fitted:?}");
                    }
                    None => {
                        for m in &nat { assert!(!g.iter().any(|x| x["name"].s() == *m), "{who}: {m} copies natural vision"); }
                    }
                }
                if racial.contains("low-light") { assert!(!g.iter().any(|x| x["name"].s() == "Cat's eyes"), "{who}: Cat's eyes copy natural low-light"); }
            }
        }
    }
    println!("cybereyes on {eyes} of {n}");
    assert!(eyes * 3 < n, "cybereyes on {eyes} of {n}");
}

#[test]
fn life_path_quality_counts() {
    // user's request, Dec 2026: a button to the Qualities page beside every quality choice, and how many qualities each module takes,
    // with "none" made clear (Sixth World Companion p.32: Born This Way 1-2, Growing Up none-2, Coming of Age 1-2)
    setup();
    let mut app = App::new(None);
    app.ch = life_path_example();
    app.after_change();
    app.page = LIFEPATH_PAGE;
    let ui = shown(&mut app);
    let texts: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    assert!(texts.iter().filter(|t| *t == "Qualities page…").count() >= 4, "summary + three opening modules");
    assert!(texts.iter().any(|t| t.starts_with("Take 1 or 2 (not none). Two = one positive and one negative.")), "Born This Way");
    assert!(texts.iter().any(|t| t.starts_with("Optional: none, 1 or 2.")), "Growing Up");
    assert!(texts.iter().any(|t| t.starts_with("Take 1 or 2 (not none), positive or negative.")), "Coming of Age");
    assert!(texts.iter().any(|t| t.starts_with("Qualities: 3 positive, 2 negative (5 of at most 6")), "{texts:?}");
    // a quality chosen in one slot isn't offered in the others (user's request, Dec 2026): Toughness (Born This Way), Uneducated
    // (Growing Up) and Muscles (Coming of Age) never share a list; High Pain Tolerance, not chosen, is offered
    // (every quality of the example is chosen somewhere, so each list offers only its own choice)
    let quals = ["Toughness", "Uneducated", "Muscles", "High Pain Tolerance", "Bounty"];
    let lists: Vec<Vec<String>> = ui.cells().iter().filter(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| quals.contains(&o.as_str()))).map(|c| c.opts.to_vec()).collect();
    assert!(lists.len() >= 4, "the quality dropdowns: {}", lists.len());
    for l in &lists { assert!(quals.iter().filter(|q| l.iter().any(|o| o == *q)).count() <= 1, "{l:?}"); }
    assert!(lists.iter().any(|l| l.iter().any(|o| o == "Toughness")), "its own slot keeps it");
    // the Growing Up skills likewise: Athletics is offered only in its own dropdown
    let grow: Vec<Vec<String>> = ui.cells().iter().filter(|c| c.kind == ui::K_COMBO && c.opts.len() >= 6 && c.opts.len() < 12 && c.opts.iter().any(|o| o == "Influence") && c.opts.iter().any(|o| o == "Electronics")).map(|c| c.opts.to_vec()).collect();
    assert_eq!(grow.len(), 4, "the Growing Up skill dropdowns");
    assert_eq!(grow.iter().filter(|l| l.iter().any(|o| o == "Athletics")).count(), 1, "{grow:?}");
    assert!(texts.iter().filter(|t| *t == "Contacts page…").count() >= 2, "beside the contact points and the Coming of Age contact");
    click(&mut app, "Qualities page…");
    assert_eq!(app.page, QUALITIES_PAGE);
    app.page = LIFEPATH_PAGE;
    click(&mut app, "Contacts page…");
    assert_eq!(app.page, CONTACTS_PAGE);
    let probs = |app: &App| -> Vec<String> { app.r["lifepath"]["problems"].l().iter().map(|p| p.py()).collect() };
    // Growing Up may have none; Born This Way and Coming of Age may not
    app.ch["lifepath"].set("grow_q", l![]);
    app.after_change();
    assert!(!probs(&app).iter().any(|p| p.starts_with("Growing Up")), "{:?}", probs(&app));
    app.ch["lifepath"].set("born_q", l![]);
    app.ch["lifepath"].set("coming_q", l![]);
    app.after_change();
    assert!(probs(&app).iter().any(|p| p.starts_with("Born This Way: choose")) && probs(&app).iter().any(|p| p.starts_with("Coming of Age: choose")));
    // Coming of Age may take two of one kind; Born This Way may not
    app.ch["lifepath"].set("coming_q", l!["Muscles", "High Pain Tolerance"]);
    app.ch["lifepath"].set("born_q", l!["Toughness", "Muscles"]);
    app.after_change();
    assert!(!probs(&app).iter().any(|p| p.starts_with("Coming of Age")), "{:?}", probs(&app));
    assert!(probs(&app).iter().any(|p| p.starts_with("Born This Way: two qualities must be one positive and one negative")));
}

#[test]
fn life_module_picker_by_what_it_gives() {
    // user's request, Dec 2026: the Add module picker sorts by a chosen attribute or skill: modules giving it first, the most first
    setup();
    let mut app = App::new(None);
    app.ch = life_path_example();
    app.ch["lifepath"]["modules"].lm().pop();
    app.after_change();
    app.page = LIFEPATH_PAGE;
    click(&mut app, "Add module…");
    let ui = shown(&mut app);
    let by = ui.cells().into_iter().find(|c| c.kind == ui::K_COMBO && c.opts.iter().any(|o| o == "Any") && c.opts.iter().any(|o| o == "Cracking")).cloned().expect("the Modules that give dropdown");
    app.event(Ev::Edit(by.id, "Cracking".into())); app.view();
    let ui = shown(&mut app);
    let gives = |nm: &str| -> bool { rules::data().data["lifepath"]["modules"].l().iter().find(|m| m["name"].s() == nm)
        .map(|m| m["choose"].l().iter().any(|c| c[2].l().iter().any(|o| o.s() == "Cracking" || o.s() == "*skill"))).unwrap_or(false) };
    let names: Vec<String> = ui.lists[1].iter().map(|r| r.cols[0].clone()).collect();
    let k = names.iter().position(|n| !gives(n)).unwrap();
    assert!(k >= 3, "several modules give Cracking: {:?}", &names[..k]);
    assert!(names[k..].iter().all(|n| !gives(n)), "the givers come first: {names:?}");
    assert!(ui.cells().iter().any(|c| c.text.contains(&format!("give Cracking"))));
}

#[test]
fn many_talents_and_many_skills() {
    // Companion p.134 (user's request, Dec 2026): two attributes / skills at their maximum instead of one
    setup();
    let mut ch = rules::example_character();
    let r = rules::compute(&ch);
    let a1 = "Logic";
    for a in [a1] { let need = r["attrs"][a]["eff_max"].int() - r["attrs"][a]["rating"].int(); let k = ch["attributes"][a]["karma"].int(); ch["attributes"][a].set("karma", k + need); }
    let s1 = "Perception";
    for sk in [s1] { let need = 6 - r["skills"][sk]["rank"].int(); let k = ch["skills"][sk]["karma"].int(); ch["skills"][sk].set("karma", k + need); }
    let check = |r: &V, name: &str| r["checks"].l().iter().find(|c| c[0].s() == name).map(|c| c[1].py()).unwrap();
    let r = rules::compute(&ch);
    assert!(r["attrs_at_max"].int() >= 2 && r["skills_at_max"].int() >= 2, "{} {}", r["attrs_at_max"].py(), r["skills_at_max"].py());
    assert_ne!(check(&r, "One attribute at max"), "OK");
    assert_ne!(check(&r, "One skill at max"), "OK");
    assert!(r["attrs"][a1]["status"].s().starts_with("Only one attribute at max"));
    assert!(r["skills"][s1]["status"].s().starts_with("Only one skill at max"));
    let q = |n: &str| crate::d! {"name" => n, "detail" => "", "level" => "", "override" => ""};
    ch["positive"].lm().push(q("Many Talents"));
    ch["positive"].lm().push(q("Many Skills"));
    let r = rules::compute(&ch);
    assert_eq!((r["attrs_at_max"].int(), r["skills_at_max"].int()), (2, 2), "the example has one of each at max of its own");
    assert_eq!(check(&r, "One attribute at max"), "OK"); assert_eq!(r["attrs"][a1]["status"].s(), "OK");
    assert_eq!(check(&r, "One skill at max"), "OK"); assert_eq!(r["skills"][s1]["status"].s(), "OK");
    // a third is still too many
    let k = ch["attributes"]["Willpower"]["karma"].int();
    ch["attributes"]["Willpower"].set("karma", k + r["attrs"]["Willpower"]["eff_max"].int() - r["attrs"]["Willpower"]["rating"].int());
    let r = rules::compute(&ch);
    assert!(r["attrs_at_max"].int() >= 3);
    assert_ne!(check(&r, "One attribute at max"), "OK");
}

#[test]
fn limit_and_limb_qualities_applied() {
    // user's request, Dec 2026: Limited Attributes / Skills, Trust Issues (Companion p.138), Fast Friend (Smooth Operations p.162),
    // Cyber Singularity Seeker / Redliner (Body Shop p.168), Metagenic (Attribute) Improvement (Companion p.120)
    setup();
    let q = |n: &str, d: &str| crate::d! {"name" => n, "detail" => d, "level" => "", "override" => ""};
    let check = |r: &V, name: &str| r["checks"].l().iter().find(|c| c[0].s() == name).map(|c| c[1].py()).unwrap();
    let base = rules::example_character();
    let r0 = rules::compute(&base);
    assert_eq!((check(&r0, "One attribute at max"), check(&r0, "One skill at max")), ("OK".into(), "OK".into()));
    // Limited Attributes / Skills: the example's one attribute and one skill at max are now too many
    let mut ch = base.clone();
    ch["negative"].lm().push(q("Limited Attributes", ""));
    ch["negative"].lm().push(q("Limited Skills", ""));
    let r = rules::compute(&ch);
    assert_eq!(check(&r, "One attribute at max"), "1 at max");
    assert_eq!(check(&r, "One skill at max"), "1 skills at max");
    assert!(r["attrs"].d().unwrap().values().any(|a| a["status"].s() == "No attribute at max (Limited Attributes)"));
    assert!(r["skills"].d().unwrap().values().any(|a| a["status"].s() == "No skill at max (Limited Skills)"));
    // Trust Issues: Loyalty above 3 flagged
    let mut ch = base.clone();
    ch["negative"].lm().push(q("Trust Issues", ""));
    ch["contacts"][0].set("loyalty", 4);
    let r = rules::compute(&ch);
    assert_eq!(r["contacts"][0]["status"].s(), "Loyalty at most 3 (Trust Issues)");
    // Fast Friend: each contact's Loyalty point above 1 costs nothing at creation; needs Charisma 2
    let mut ch = base.clone();
    ch["positive"].lm().push(q("Fast Friend", ""));
    let r = rules::compute(&ch);
    let n2 = base["contacts"].l().iter().filter(|c| c["loyalty"].int() >= 2).count() as i64;
    assert!(n2 > 0);
    assert_eq!(r["contact_pts"].int(), r0["contact_pts"].int() - n2);
    let fs = |r: &V| r["positive"].l().iter().find(|x| x["name"].s() == "Fast Friend").unwrap()["status"].py();
    assert_eq!(fs(&r), "OK");
    let mut low = ch.clone();
    for k in ["pts", "adj", "karma"] { low["attributes"]["Charisma"].set(k, 0); }
    let r = rules::compute(&low);
    assert_eq!(r["attrs"]["Charisma"]["rating"].int(), 1);
    assert_eq!(fs(&r), "Needs Charisma 2 or more");
    // Cyber Singularity Seeker / Redliner: pairs of full cyberarms / cyberlegs
    let mut ch = base.clone();
    ch["gear"] = crate::l![];
    let limb = |n: &str, side: &str| crate::d! {"name" => n, "rating" => 0, "qty" => 1, "grade" => "", "contents" => side, "label" => ""};
    ch["gear"].lm().push(limb("Cyberlimb: Arm (obvious)", "Left"));
    ch["positive"].lm().push(q("Cyber Singularity Seeker", ""));
    ch["positive"].lm().push(q("Redliner", ""));
    let wp = |ch: &V| rules::compute(ch)["attrs"]["Willpower"]["aug"].int();
    let w0 = { let mut c = ch.clone(); c["gear"] = crate::l![]; wp(&c) };
    assert_eq!(wp(&ch), w0, "one arm isn't a pair");
    ch["gear"].lm().push(limb("Cyberlimb: Arm (synthetic)", "right"));
    assert_eq!(wp(&ch), w0 + 1);
    let r = rules::compute(&ch);
    assert_eq!((r["gear"][0]["limb_str"].int(), r["gear"][0]["limb_agi"].int()), (3, 3), "Redliner: a paired limb 2 + 1");
    ch["gear"].lm().push(limb("Lower body replacement", ""));
    assert_eq!(wp(&ch), w0 + 2, "the lower body replacement is a pair of legs");
    let r = rules::compute(&ch);
    assert_eq!(r["gear"][1]["limb_str"].int(), 4, "at most +2");
    ch["positive"].lm().retain(|x| x["name"].s() != "Redliner");
    assert_eq!(rules::compute(&ch)["gear"][1]["limb_str"].int(), 2);
    // Metagenic (Attribute) Improvement: +1 max, with Exceptional
    let mut ch = base.clone();
    let m0 = r0["attrs"]["Body"]["eff_max"].int();
    ch["positive"].lm().push(q("Metagenic (Attribute) Improvement", "Body"));
    assert_eq!(rules::compute(&ch)["attrs"]["Body"]["eff_max"].int(), m0 + 1);
    ch["positive"].lm().push(q("Exceptional (Attribute)", "Body"));
    assert_eq!(rules::compute(&ch)["attrs"]["Body"]["eff_max"].int(), m0 + 2);
}

#[test]
fn pheromones_on_con_and_influence() {
    setup();
    // Tailored pheromones (Core p.293): + Rating on Con / Influence pools, within the +4 augmentation cap with Alpha Factor
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    assert_eq!(rules::pheromone_bonus(&app.ch, &app.r).0, 0);
    app.ch["gear"].push(d! {"name" => "Tailored pheromones", "rating" => 4, "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => ""});
    app.after_change();
    let (b, how) = rules::pheromone_bonus(&app.ch, &app.r);
    let other = app.r["attrs"]["Charisma"]["augmented"].int() - app.r["attrs"]["Charisma"]["rating"].int();
    assert_eq!(b, 4.min(4 - other));
    assert!(how.contains("Con and Influence"));
    app.ch["gear"].push(d! {"name" => "Alpha Factor", "rating" => "", "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => ""});
    app.after_change();
    let other2 = app.r["attrs"]["Charisma"]["augmented"].int() - app.r["attrs"]["Charisma"]["rating"].int();
    assert_eq!(other2, other + 1);
    assert_eq!(rules::pheromone_bonus(&app.ch, &app.r).0, (4 - other2).min(4));
    assert!(rules::pheromone_bonus(&app.ch, &app.r).1.contains("at most +4"));
    // shown beside the Influence pool on the Skills page and on the printed sheet
    app.page = 2;
    let ui = app.page_pass(None);
    let want = format!("{} w/ pheromones", app.r["skills"]["Influence"]["pool"].int() + rules::pheromone_bonus(&app.ch, &app.r).0);
    assert!(ui.cells().iter().any(|c| c.text.contains(&want)), "{want}");
    app.ch["skills"]["Influence"]["pts"] = V::Int(2);          // the sheet lists skills with a rank
    app.after_change();
    assert!(crate::sheet::html_sheet(&app.ch, &app.r, "test").contains("w/ pheromones"));
}

#[test]
fn combat_maneuvers_on_the_actions_page() {
    // Firing Squad p.86-89: the eleven maneuvers, the leader's roll, Combat Commander and Command Presence
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = ACTIONS_PAGE;
    let texts = |app: &mut App| -> Vec<String> { app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect() };
    let t = texts(&mut app);
    for m in actions::MANEUVERS.iter() { assert!(t.iter().any(|x| x == m.0), "{}", m.0); }
    assert!(t.iter().any(|x| x.contains("don't have the Small Unit Tactics")));
    let logic = actions::maneuver_pool(&app).unwrap();
    assert!(logic.1.starts_with("Influence + Logic"));
    // Small Unit Tactics and Combat Commander: Influence + Charisma with the Leadership specialization
    app.ch["knowledge"].push(d! {"name" => "Small Unit Tactics", "type" => "Knowledge", "notes" => ""});
    app.ch["positive"].push(d! {"name" => "Combat Commander", "detail" => "", "level" => "", "override" => ""});
    app.ch["skills"]["Influence"]["spec"] = V::from("Leadership");
    app.after_change();
    let (p, how) = actions::maneuver_pool(&app).unwrap();
    assert!(how.contains("Influence + Charisma") && how.contains("+2 Leadership specialization"), "{how}");
    assert_eq!(p, crate::gui::matrix::pool(&app.ch, &app.r, "Influence", "Charisma").unwrap() + 2);
    let t = texts(&mut app);
    assert!(t.iter().any(|x| x == "You have Small Unit Tactics."));
    assert!(t.iter().any(|x| x.starts_with("Combat Commander")));
    // Command Presence lowers the thresholds by 2
    assert_eq!(actions::lower_threshold("3"), "1 (was 3)");
    assert_eq!(actions::lower_threshold("2 (with cover), 3 (without)"), "1 (with cover), 1 (without) (was 2 (with cover), 3 (without))");
    assert_eq!(actions::lower_threshold("Special"), "Special");
}

#[test]
fn contact_loyalty_up_to_twelve() {
    // Loyalty runs 1-12 like Connection (Core p.51): the box allows it, the rules judge it (at creation: at most Charisma, p.67)
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["contacts"][0]["loyalty"] = V::Int(9);
    app.after_change();
    app.page = 4;
    let ui = app.page_pass(None);
    let boxes: Vec<i64> = ui.cells().iter().filter(|c| c.kind == ui::K_SPIN && c.num == 9).map(|c| c.hi).collect();
    assert_eq!(boxes, vec![12]);
    // above the example's Charisma: flagged at creation, not stopped by the box
    assert!(app.r["attrs"]["Charisma"]["rating"].int() < 9);
    assert_eq!(app.r["contacts"][0]["status"].s(), "Rating above Charisma");
}

#[test]
fn burn_edge_and_buy_it_back() {
    // Core p.48: burning Edge lowers it by 1 for good, even to 0; buying it back is 5 x the new rating
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.ch["career"]["finished"] = V::Bool(true);
    app.after_change();
    let start = app.r["career"]["attrs"]["Edge"]["current"].int();
    assert!(start >= 1);
    let k0 = app.r["career"]["karma"]["available"].clone();
    // burn every point: each a Burn Edge row costing nothing
    for _ in 0..start { pages::burn_edge(&mut app); app.after_change(); }
    assert_eq!(app.r["career"]["attrs"]["Edge"]["current"].int(), 0);
    assert_eq!(app.r["career"]["karma"]["available"], k0);
    // one more can't be burned
    pages::burn_edge(&mut app); app.after_change();
    assert_eq!(app.r["career"]["karma_rows"].l().last().unwrap()["status"].s(), "No Edge left to burn");
    app.ch["career"]["karma_log"].lm().pop(); app.after_change();
    // the button is greyed out at 0
    app.page = 1;
    let ui = app.page_pass(None);
    assert!(ui.cells().iter().any(|c| c.text == "Burn a point of Edge…" && !c.enabled));
    // buy it back: 0 -> 1 costs 5, 1 -> 2 another 10
    app.ch["career"]["karma_log"].push(d! {"date" => "", "reason" => "", "earned" => "", "type" => "Attribute", "what" => "Edge", "from" => "", "to" => 2, "override" => ""});
    app.after_change();
    let row = app.r["career"]["karma_rows"].l().last().unwrap().clone();
    assert_eq!((row["from"].int(), row["used"].int(), row["status"].s()), (0, 15, "OK"));
    assert_eq!(app.r["career"]["attrs"]["Edge"]["current"].int(), 2);
}

#[test]
fn edge_boosts_and_actions_on_the_actions_page() {
    // Core p.46-48: every Edge Boost, Edge Action and use of burning Edge is listed
    setup();
    let mut app = App::new(None);
    app.ch = rules::example_character();
    app.after_change();
    app.page = ACTIONS_PAGE;
    let t: Vec<String> = app.page_pass(None).cells().iter().map(|c| c.text.clone()).collect();
    for b in actions::EDGE_BOOSTS.iter().chain(actions::EDGE_BOOSTS_5.iter()) { assert!(t.iter().any(|x| x == b.0), "{}", b.0); }
    for a in actions::EDGE_ACTIONS.iter() { assert!(t.iter().any(|x| x == a.0), "{}", a.0); }
    for b in actions::BURN_USES.iter() { assert!(t.iter().any(|x| x == b.0), "{}", b.0); }
    let e = app.r["attrs"]["Edge"]["rating"].int();
    assert!(t.iter().any(|x| x.starts_with(&format!("Your Edge rating is {e}"))));
    // the Core table "Edge Actions by cost": 4 at 1 Edge, 4 at 2, 2 at 4, 2 at 5
    let n = |c: i64| actions::EDGE_ACTIONS.iter().filter(|a| a.1 == c).count();
    assert_eq!((n(1), n(2), n(4), n(5)), (4, 4, 2, 2));
}

#[test]
fn metagenic_qualities_need_a_surge_collective() {
    // Companion p.118-130: metagenic qualities are for changelings only, so a SURGE collective must be chosen (user's request,
    // Dec 2026); "No collective" (p.118) has no qualities or Karma of its own
    setup();
    let mut app = App::new(None);
    let mut ch = rules::new_character();
    ch.set("metatype", "Human");
    let q = |n: &str| d!{"name" => n, "detail" => "", "level" => "", "override" => ""};
    ch.set("positive", l![q("Celerity"), q("Ambidextrous")]);
    ch.set("negative", l![q("Hairless")]);
    app.ch = ch; app.after_change();
    let st = |app: &App, k: &str, i: usize| app.r[k][i]["status"].py();
    let msg = rules::data().data["metagenic_msg"].py();
    assert_eq!(st(&app, "positive", 0), msg);
    assert_eq!(st(&app, "negative", 0), msg);
    assert_eq!(st(&app, "positive", 1), "OK", "an ordinary quality isn't affected");
    assert!(rules::is_metagenic("360 Degree Sight") && !rules::is_metagenic("Low-Light Vision") && !rules::is_metagenic("Infected: Ghoul"));
    let k0 = app.r["karma"]["remaining"].int();
    let n0 = app.r["racial"].l().len();
    app.ch.set("collective", "No collective"); app.after_change();
    assert_eq!(st(&app, "positive", 0), "OK");
    assert_eq!(st(&app, "negative", 0), "OK");
    assert_eq!(app.r["karma"]["remaining"].int(), k0, "no Karma of its own");
    assert_eq!(app.r["racial"].l().len(), n0, "no qualities of its own");
    app.ch.set("collective", "Monolith"); app.after_change();
    assert_eq!(st(&app, "positive", 0), "OK");
    // 360 Degree Sight (p.123): 5 Karma, 10 for level 2
    app.ch.set("positive", l![d!{"name" => "360 Degree Sight", "detail" => "", "level" => 2, "override" => ""}]); app.after_change();
    assert_eq!((app.r["positive"][0]["status"].py(), app.r["positive"][0]["cost"].int()), ("OK".to_string(), 10));
    // a random changeling's metagenic qualities: at most 30 Karma, positive costs and negative bonuses added (Companion p.118)
    app.ch.set("collective", "No collective");
    app.ch.set("positive", l![q("Celerity"), q("Granite"), q("Ambidextrous")]);          // 5 + 15
    app.ch.set("negative", l![q("Neoteny")]);                                            // 10: 30 in all
    app.after_change();
    assert_eq!((st(&app, "positive", 0), st(&app, "negative", 0)), ("OK".to_string(), "OK".to_string()), "30 is allowed");
    app.ch.set("negative", l![q("Neoteny"), q("Hairless")]); app.after_change();       // + 4 = 34
    let over = "Metagenic qualities at most 30 Karma with no collective (now 34; Companion p.118)";
    assert_eq!((st(&app, "positive", 1), st(&app, "negative", 1)), (over.to_string(), over.to_string()));
    assert_eq!(st(&app, "positive", 2), "OK", "an ordinary quality doesn't count");
    app.ch.set("collective", "Monolith"); app.after_change();
    assert_eq!(st(&app, "positive", 1), "OK", "a collective's changeling isn't capped");
    app.page = 0;
    let _ = shown(&mut app);
}

/// the Add quality picker lists the qualities the character can't take in red, with the reason as hover text, and doesn't pick them
/// (user's request, Dec 2026)
#[test]
fn quality_picker_marks_what_cant_be_taken() {
    setup();
    let mut app = App::new(None);
    let mut ch = rules::new_character();
    ch.set("metatype", "Human"); ch.set("magic_type", "Mundane");
    ch["positive"].push(d!{"name" => "Ambidextrous", "detail" => "", "level" => "", "override" => ""});
    app.ch = ch; app.after_change();
    app.page = QUALITIES_PAGE;
    click(&mut app, "Add positive quality…");
    let why = |app: &App, n: &str| match app.dialogs.last() {
        Some(Dlg::Picker { picker, .. }) => picker.rows.iter().find(|r| r["name"].s() == n).map(|r| if r["_why"].is_str() { r["_why"].py() } else { String::new() }).unwrap_or_default(),
        _ => panic!("picker") };
    assert_eq!(why(&app, "Celerity"), rules::data().data["metagenic_msg"].py());
    assert_eq!(why(&app, "Mentor Spirit"), "Awakened only (needs Magic)");
    assert_eq!(why(&app, "Ambidextrous"), "Already taken");
    assert_eq!(why(&app, "Guts"), "", "one it can take");
    // drawn red with the reason as hover text; clicking it selects nothing, a good one is selected
    let ui = app.dialog_pass(None).unwrap();
    let row = ui.lists[1].iter().position(|r| r.cols[0] == "Celerity").unwrap();
    assert!(ui.lists[1][row].bad && ui.lists[1][row].tip == why(&app, "Celerity"));
    assert!(!ui.lists[1].iter().find(|r| r.cols[0] == "Guts").unwrap().bad);
    assert!(ui.cells().iter().any(|c| c.text.contains("in red can't be taken now")));
    app.event(Ev::ListDbl(1, row as i32));
    assert!(!app.ch["positive"].l().iter().any(|q| q["name"].s() == "Celerity"), "a double click doesn't add it");
    let sel = |app: &App| match app.dialogs.last() { Some(Dlg::Picker { picker, .. }) => picker.selected.clone(), _ => vec![] };
    app.event(Ev::List(1, row as i32, false));
    assert!(sel(&app).is_empty(), "nor does a click select it");
    let ui = app.dialog_pass(None).unwrap();
    let good = ui.lists[1].iter().position(|r| r.cols[0] == "Guts").unwrap();
    app.event(Ev::List(1, good as i32, false));
    assert_eq!(sel(&app).len(), 1);
    // the button hides the ones that can't be taken, and shows them again (user's request, Dec 2026)
    let all = app.dialog_pass(None).unwrap().lists[1].len();
    click(&mut app, "Hide the ones you can't take");
    let ui = app.dialog_pass(None).unwrap();
    assert!(ui.lists[1].iter().all(|r| !r.bad) && ui.lists[1].len() < all && ui.lists[1].iter().any(|r| r.cols[0] == "Guts"));
    assert!(ui.cells().iter().any(|c| c.text.contains("that can't be taken now hidden")));
    click(&mut app, "Show the ones you can't take");
    assert_eq!(app.dialog_pass(None).unwrap().lists[1].len(), all);
    // the reasons match the status a row would get: every quality refused for a status reason reads a problem when added anyway
    let base = app.ch.clone();
    for q in rules::data().data["qualities"].l() {
        let nm = q["name"].s();
        let Some(w) = rules::quality_unavailable(&base, &app.r, nm) else { continue };
        if w.starts_with("Already") || w.starts_with("Six") || w.starts_with("Net") || w.starts_with("Not enough") { continue; }
        let key = if q["type"].s() == "Positive" { "positive" } else { "negative" };
        let mut c = base.clone();
        c[key].push(d!{"name" => nm, "detail" => "", "level" => "", "override" => ""});
        let r = rules::compute(&c);
        let st = r[key].l().last().unwrap()["status"].py();
        assert!(st != "OK", "{nm}: refused ({w}) but its status is OK");
    }
    // creation limits: a sixth... seventh quality, and in play the Karma for a positive one
    let mut c = base.clone();
    for nm in ["Guts", "Catlike", "Toughness", "Juryrigger", "Gearhead"] { c["positive"].push(d!{"name" => nm, "detail" => "", "level" => "", "override" => ""}); }
    let r = rules::compute(&c);
    assert_eq!(rules::quality_unavailable(&c, &r, "Analytical Mind").as_deref(), Some("Six qualities already (Core p.66)"));
}

fn has_text(app: &mut App, t: &str) -> bool { shown(app).cells().iter().any(|c| c.text.contains(t)) }
fn magic_char(mt: &str) -> V {
    let mut ch = rules::new_character();
    ch.set("magic_type", mt);
    ch["attributes"]["Magic/Resonance"].set("adj", 4);
    ch
}

/// mentor spirits (user's request, Dec 2026): a dropdown with a status; the adept advantage's free power costs no power points, Snake's
/// two knowledge picks are free, and the spreadsheet's Magic tab works the same (C10, E61)
#[test]
fn mentor_spirits_free_power_and_knowledge() {
    setup();
    let mut app = App::new(None);
    app.ch = magic_char("Adept");
    app.ch["magic"].set("mentor", "Bear");
    app.ch["magic"]["powers"].push(crate::d! {"name" => "Rapid Healing", "detail" => "", "level" => 1});
    app.after_change();
    assert_eq!(app.r["mentor_status"].s(), "Take the Mentor Spirit quality (Core p.73)");
    assert!(app.r["pp_used"] > 0, "no quality: the power is paid for");
    app.ch["positive"].push(crate::d! {"name" => "Mentor Spirit", "detail" => "", "level" => "", "override" => ""});
    app.after_change();
    assert_eq!(app.r["mentor_status"].s(), "OK");
    assert_eq!(rules::n(&app.r["pp_used"]).num(), 0.0, "Bear's Rapid Healing is free for an adept");
    app.page = MAGIC_PAGE;
    assert!(has_text(&mut app, "Mentor spirit: Bear (Core p.163)"), "the mentor's box");
    assert!(has_text(&mut app, "Drawback"));
    // a mystic adept chooses the side; the free power only with the adept side
    app.ch.set("magic_type", "Mystic Adept"); app.ch["magic"].set("mystic_pp", 2);
    app.after_change();
    assert_eq!(app.r["mentor_status"].s(), "Mystic adepts: choose the magician or adept advantage");
    app.ch["magic"].set("mentor_side", "Magician"); app.after_change();
    assert!(app.r["pp_used"] > 0, "the magician side: no free power");
    app.ch["magic"].set("mentor_side", "Adept"); app.after_change();
    assert_eq!(rules::n(&app.r["pp_used"]).num(), 0.0);
    // Snake: two free knowledge picks
    let logic = app.r["know_free"].int();
    app.ch["magic"].set("mentor", "Snake"); app.after_change();
    assert_eq!(app.r["know_free"].int(), logic + 2);
    // a technomancer can't have one; a typed name gets no rules
    app.ch["magic"].set("mentor", "Old Fred"); app.after_change();
    assert_eq!(app.r["mentor_status"].s(), "Not in list (no rules applied)");
    let mut ch = app.ch.clone();
    rules::clear_for_type(&mut ch, "Technomancer");
    assert!(!ch["magic"]["mentor"].truthy() && !ch["magic"]["mentor_side"].truthy(), "a technomancer has no mentor");
}

/// rituals are spells of category Ritual; alchemical formulas are learned like spells and count with them; preparations are noted in play
#[test]
fn rituals_formulas_and_preparations() {
    setup();
    let dt = rules::data();
    let rituals: Vec<&V> = dt.data["spells"].l().iter().filter(|s| s["category"].s() == "Ritual").collect();
    assert!(rituals.len() >= 20 && rituals.iter().any(|s| s["name"].s() == "Ward" && s["drain"].s() == "Threshold 6"));
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.ch["magic"]["spells"].push("Ward");
    app.ch["magic"]["formulas"].push("Heal");
    app.after_change();
    assert_eq!(app.r["spells_chosen"].int(), 2, "a ritual and a formula count with the spells");
    app.page = MAGIC_PAGE;
    assert!(has_text(&mut app, "Alchemical formulas"));
    click(&mut app, "Add alchemical formulas…");
    assert!(matches!(app.dialogs.last(), Some(crate::gui::Dlg::Picker { target: crate::gui::PickFor::Formulas, .. })));
    app.dialogs.clear();
    // in play: a formula costs 5 Karma on the Karma log; preparations can be added
    app.ch["career"].set("finished", true); app.after_change();
    pages::picked(&mut app, crate::gui::PickFor::Formulas, vec!["Fireball".into()]);
    let e = app.ch["career"]["karma_log"].l().last().unwrap().clone();
    assert_eq!((e["type"].s(), e["what"].s()), ("Spell", "Fireball"));
    click(&mut app, "Add preparation");
    assert_eq!(app.ch["magic"]["preparations"].len(), 1);
    assert!(crate::sheet::html_sheet(&app.ch, &rules::compute(&app.ch), "test").contains("Alchemical formula"));
    // changing to an adept removes formulas and preparations, listed in the question
    assert!(rules::type_plan(&app.ch, "Adept").iter().any(|x| x.contains("alchemical formula")));
}

/// echoes (Core p.195, Hack & Slash p.67-69): technomancers only, one per submersion grade, some needing others first
#[test]
fn echoes_for_technomancers() {
    setup();
    let mut app = App::new(None);
    app.ch = magic_char("Technomancer");
    app.ch.set("initiation", 2);
    app.ch["magic"]["metamagics"].push(crate::d! {"name" => "Aura Link"});
    app.after_change();
    assert_eq!(app.r["metamagics"][0]["status"].s(), "Needs Skinlink");
    app.ch["magic"]["metamagics"].push(crate::d! {"name" => "Skinlink"});
    app.after_change();
    assert_eq!(app.r["metamagics"][0]["status"].s(), "OK");
    app.ch["magic"]["metamagics"].push(crate::d! {"name" => "Centering"});
    app.after_change();
    assert_ne!(app.r["metamagics"][2]["status"].s(), "OK", "a metamagic isn't an echo");
    app.page = MAGIC_PAGE;
    assert!(has_text(&mut app, "Submersion: echoes"));
    click(&mut app, "Add echo…");
    match app.dialogs.last() { Some(crate::gui::Dlg::Picker { picker, .. }) => assert!(picker.rows.iter().all(|m| m["who"].s() == "technomancer")), _ => panic!("picker") }
    // an echo on a magician
    let mut ch = magic_char("Full Magician");
    ch["magic"]["metamagics"].push(crate::d! {"name" => "Skinlink"});
    assert_eq!(rules::compute(&ch)["metamagics"][0]["status"].s(), "Echoes: technomancers only (needs Resonance)");
}

/// Polyglot and Scholastic Mage (user's request, Dec 2026): cheaper extra knowledge picks; Scholastic Mage may pay with nuyen; a Polyglot
/// language in play on the Karma log
#[test]
fn polyglot_and_scholastic_mage_prices() {
    setup();
    let mut ch = rules::new_character();
    ch["attributes"]["Logic"].set("pts", 0);
    let free = rules::compute(&ch)["know_free"].int();
    for i in 0..free { ch["knowledge"].push(crate::d! {"name" => format!("K{i}"), "type" => "Knowledge"}); }
    ch["knowledge"].push(crate::d! {"name" => "Japanese", "type" => "Language"});
    ch["knowledge"].push(crate::d! {"name" => "Arcana", "type" => "Knowledge"});
    assert_eq!(rules::compute(&ch)["know_karma"].int(), 6, "two extra picks at 3");
    ch["positive"].push(crate::d! {"name" => "Polyglot", "detail" => "", "level" => "", "override" => ""});
    assert_eq!(rules::compute(&ch)["know_karma"].int(), 5, "free picks on the knowledge skills; the language 2 with Polyglot");
    ch.set("magic_type", "Full Magician");
    ch["positive"].push(crate::d! {"name" => "Scholastic Mage", "detail" => "", "level" => "", "override" => ""});
    assert_eq!(rules::compute(&ch)["know_karma"].int(), 4);
    ch.set("kn_nuyen_picks", 1);
    let r = rules::compute(&ch);
    assert_eq!((r["know_karma"].int(), r["know_nuyen"].int()), (2, 1000));
    assert_eq!(r["nuyen"]["gear"].int(), r["gear_cost"].int() + 1000, "the nuyen is spent at creation");
    // Polyglot in play: a new language 2 Karma per rank, raising one 1 per rank
    ch["career"].set("finished", true);
    ch["career"]["karma_log"].push(crate::d! {"date" => "", "reason" => "", "earned" => "", "type" => "Language (Polyglot)", "what" => "Or'zet", "from" => "", "to" => 2, "override" => ""});
    ch["career"]["karma_log"].push(crate::d! {"date" => "", "reason" => "", "earned" => "", "type" => "Language (Polyglot)", "what" => "Or'zet", "from" => "", "to" => 4, "override" => ""});
    let rows = rules::compute(&ch)["career"]["karma_rows"].clone();
    assert_eq!((rows[0]["used"].int(), rows[1]["used"].int(), rows[1]["status"].s()), (4, 2, "OK"));
}

/// focus bonding (Core p.153-154; user's request, Dec 2026): Karma = Force x 2 / 3 / 6, on the creation budget or the Karma log in play;
/// at most Magic bonded foci, each Force up to Magic, total Force up to Magic x 5
#[test]
fn focus_bonding_karma_and_limits() {
    setup();
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.ch["gear"].push(crate::d! {"name" => "Power focus", "rating" => 2, "qty" => 1, "grade" => "", "capacity" => "", "contents" => "", "label" => ""});
    app.after_change();
    let before = app.r["karma"]["other_costs"].int();
    app.page = 6;
    assert!(has_text(&mut app, "Bonded"), "the Gear page's Bonded column");
    app.ch["gear"][0].set("bonded", true); app.after_change();
    assert_eq!(app.r["karma"]["other_costs"].int(), before + 12, "Power focus Force 2: 12 Karma");
    let magic = rules::n(&app.r["magic_now"]).int();
    app.ch["gear"][0].set("rating", magic + 1); app.after_change();
    assert!(app.r["gear"][0]["status"].s().starts_with("Force above your Magic"));
    app.ch["gear"][0].set("rating", 1); app.ch["gear"][0].set("qty", magic + 1); app.after_change();
    assert!(app.r["gear"][0]["status"].s().starts_with("More bonded foci than your Magic"));
    // a Mundane's focus: the Awakened check first
    app.ch["gear"][0].set("qty", 1);
    app.ch.set("magic_type", "Mundane"); app.after_change();
    assert_eq!(app.r["gear"][0]["status"].s(), "Foci only work for the Awakened");
    // in play: bonding logs the Karma
    app.ch.set("magic_type", "Full Magician");
    app.ch["gear"][0].set("bonded", false);
    app.ch["career"].set("finished", true); app.after_change();
    let n0 = app.ch["career"]["karma_log"].len();
    let ui = shown(&mut app);
    let id = ui.cells().iter().find(|c| c.kind == crate::gui::ui::K_CHECK && c.tip.starts_with("Bonded:")).map(|c| c.id).expect("bonded checkbox");
    app.event(Ev::Edit(id, "1".into())); app.view();
    assert_eq!(app.ch["career"]["karma_log"].len(), n0 + 1);
    let e = app.ch["career"]["karma_log"].l().last().unwrap().clone();
    assert_eq!((e["type"].s(), e["override"].int(), e["from_page"].s()), ("Other", 6, "Gear"));
}

/// spirits and sprites in play (user's request, Dec 2026): stats from Force / Level and the limits
#[test]
fn spirits_and_sprites_tracked() {
    setup();
    assert!(crate::gui::spirits::spirit_stats("Air", 4).starts_with("B 2 A 7 R 8 S 1 W 4"));
    assert!(crate::gui::spirits::sprite_stats("Data", 3).starts_with("A 2 S 3 D 7 F 4 · Init 10+4D6"));
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.ch["career"].set("finished", true);
    app.after_change();
    app.page = MAGIC_PAGE;
    click(&mut app, "Add spirit");
    assert_eq!(app.ch["magic"]["spirits"].len(), 1);
    let magic = rules::n(&app.r["magic_now"]).int();
    app.ch["magic"]["spirits"][0].set("force", magic * 3 + 1);
    app.after_change();
    assert!(has_text(&mut app, "Active spirits' Force above Magic × 3"));
    let mut app = App::new(None);
    app.ch = magic_char("Technomancer");
    app.ch["career"].set("finished", true);
    app.after_change();
    app.page = MAGIC_PAGE;
    click(&mut app, "Add sprite");
    click(&mut app, "Add sprite");
    assert!(has_text(&mut app, "Only one unregistered sprite at a time"));
    assert!(crate::sheet::html_sheet(&app.ch, &rules::compute(&app.ch), "test").contains("Sprite"));
}

/// contact Favor Points (Sixth World Companion p.172-174; user's request, Dec 2026): bought with Karma or nuyen, spent on Loyalty
#[test]
fn contact_favor_points() {
    setup();
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch["contacts"].push(crate::d! {"name" => "Mags", "role" => "Fixer", "connection" => 3, "loyalty" => 2});
    app.ch["career"].set("finished", true);
    app.after_change();
    app.page = CONTACTS_PAGE;
    click(&mut app, "+1 Karma");
    assert_eq!(rules::n(&app.ch["contacts"][0]["favor"]).int(), 1);
    assert_eq!(app.ch["career"]["karma_log"].l().last().unwrap()["override"].int(), 1);
    click(&mut app, "+1 3,000¥");
    assert_eq!(app.ch["career"]["nuyen_log"].l().last().unwrap()["expense"].int(), 3000);
    app.ch["contacts"][0].set("favor", 3);
    click(&mut app, "Loyalty +1");
    assert_eq!((rules::n(&app.ch["contacts"][0]["loyalty"]).int(), rules::n(&app.ch["contacts"][0]["favor"]).int()), (3, 0));
}

/// Reputation and Heat on the Career page (Core p.235-237; user's request, Dec 2026)
#[test]
fn reputation_and_heat() {
    setup();
    assert_eq!(rules::heat_effects(2), vec!["No effect (0-3)".to_string()]);
    assert_eq!(rules::heat_effects(12).len(), 3);
    assert!(rules::reputation_effect(10).starts_with("+10"));
    let mut app = App::new(None);
    app.ch = rules::new_character();
    app.ch["career"].set("finished", true);
    app.ch["career"].set("heat", 5);
    app.after_change();
    app.page = 9;
    assert!(has_text(&mut app, "Law enforcement responds 25% faster"));
    click(&mut app, "Pay a bribe (1,000¥)");
    assert_eq!(rules::n(&app.ch["career"]["heat"]).int(), 4);
    assert_eq!(app.ch["career"]["nuyen_log"].l().last().unwrap()["expense"].int(), 1000);
}

/// the mentor spirit's Edge Boost discounts and dice, and its drawback test (user's request, Dec 2026)
#[test]
fn mentor_edge_boosts_and_drawback_test() {
    setup();
    for (m, a, b) in rules::MENTOR_EDGE.iter() {
        assert!(rules::mentor_data(m).is_some(), "{m}");
        for t in a.iter().chain(b.iter()) {
            if let Some(x) = t.strip_prefix("skill:").or(t.strip_prefix("pick:")) {
                for sk in x.split(':').next().unwrap().split('|') { assert!(rules::data().skill.has(sk), "{m}: {sk}"); }
            }
            if let Some(c) = t.strip_prefix("spell:") { let c = c.split(':').next().unwrap(); assert!(rules::data().data["spells"].l().iter().any(|s| s["category"].s() == c), "{m}: {c}"); }
        }
    }
    for (m, _, _) in rules::MENTOR_DICE.iter() { assert!(rules::mentor_data(m).is_some(), "{m}"); }
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.ch["positive"].push(crate::d! {"name" => "Mentor Spirit", "detail" => "", "level" => "", "override" => ""});
    app.ch["magic"].set("mentor", "Cat");
    app.after_change();
    assert_eq!(app.r["mentor_status"].s(), "OK");
    let g = rules::mentor_gifts(&app.ch);
    assert!(g.iter().any(|x| x.kind == "pick"), "Cat: Athletics or Stealth still to choose");
    assert!(g.iter().any(|x| x.kind == "spell" && x.target == "Illusion"), "a magician's Illusion spells");
    app.ch["magic"].set("mentor_choice", "Stealth"); app.after_change();
    assert_eq!(rules::mentor_notes(&app.ch, "skill", "Stealth"), vec!["Edge Boosts \u{2212}1 (mentor: Cat)".to_string()]);
    assert!(rules::mentor_notes(&app.ch, "skill", "Athletics").is_empty());
    // shown on the pages
    app.page = MAGIC_PAGE;
    assert!(has_text(&mut app, "Edge Boosts cost 1 less on Stealth tests"));
    assert!(has_text(&mut app, "Willpower + Charisma (3)"), "the drawback test");
    app.page = 2;
    assert!(has_text(&mut app, "Edge Boosts \u{2212}1 (mentor: Cat)"), "beside the skill");
    app.page = crate::gui::ACTIONS_PAGE;
    assert!(has_text(&mut app, "With your mentor") && has_text(&mut app, "Your mentor spirit (Cat)"));
    // an adept gets no magician advantage; a mystic adept only with the magician side
    app.ch.set("magic_type", "Adept"); app.after_change();
    assert!(!rules::mentor_gifts(&app.ch).iter().any(|x| x.kind == "spell"));
    app.ch.set("magic_type", "Mystic Adept"); app.ch["magic"].set("mystic_pp", 2); app.ch["magic"].set("mentor_side", "Magician"); app.after_change();
    assert!(rules::mentor_gifts(&app.ch).iter().any(|x| x.kind == "spell"));
    // Eagle: summoning spirits of air; the Red Bear: dice on Combat spells
    app.ch["magic"].set("mentor", "Eagle"); app.after_change();
    assert_eq!(rules::mentor_notes(&app.ch, "summon", "Air").len(), 1);
    app.ch["magic"].set("mentor", "The Red Bear"); app.after_change();
    assert_eq!(rules::mentor_notes(&app.ch, "spell", "Combat"), vec!["+1 dice (mentor: The Red Bear)".to_string()]);
    // in play, the side panel gives the drawback test's dice
    app.ch["magic"].set("mentor", "Wolf");
    app.ch["career"].set("finished", true); app.after_change();
    let ui = app.side_pass(None).unwrap();
    assert!(ui.cells().iter().any(|c| c.text == "Mentor drawback test"));
    let (a, b, th) = rules::mentor_drawback_test("Wolf").unwrap();
    assert_eq!((a.as_str(), b.as_str(), th.as_str()), ("Willpower", "Charisma", "3"));
    assert!(crate::sheet::html_sheet(&app.ch, &app.r, "test").contains("Drawback test"));
    // changing type to one without a mentor clears the skill choice too
    let mut ch = app.ch.clone();
    rules::clear_magic(&mut ch);
    assert!(!ch["magic"]["mentor_choice"].truthy());
}

/// spirits' skills, powers, optional powers, weaknesses and attacks; sprites' powers explained (user's request, Dec 2026)
#[test]
fn spirit_and_sprite_details() {
    setup();
    use crate::gui::spirits::*;
    for (t, _, _) in SPIRITS.iter() {
        let info = spirit_info(t).unwrap();
        for p in info.powers.iter().chain(info.optional.iter()) { assert!(!power_tip(t, 4, p).is_empty(), "{t}: {p}"); }
        for w in info.weak { assert!(!weakness_tip(t, 4, w).is_empty(), "{t}: {w}"); }
        for (_, _, need) in info.attacks { assert!(need.is_empty() || info.optional.contains(need), "{t}: {need}"); }
    }
    for (_, _, _, _, powers) in SPRITES.iter() { for p in powers.split(", ") { assert!(!sprite_power_tip(p, 3).is_empty(), "{p}"); } }
    assert_eq!((optional_count(2), optional_count(3), optional_count(6)), (0, 1, 2));
    let lines = spirit_lines("Air", 4, &[]);
    assert!(lines.iter().any(|l| l.starts_with("Engulf (Air): DV 6S")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.starts_with("Elemental Attack")), "only when chosen");
    let lines = spirit_lines("Air", 4, &["Elemental Attack (Cold)".to_string()]);
    assert!(lines.iter().any(|l| l.starts_with("Elemental Attack (Cold): DV 4P (Cold), AR 8/6/—/—/—")), "{lines:?}");
    assert!(spirit_lines("Beasts", 5, &[]).iter().all(|l| !l.starts_with("Claws")));
    assert!(power_tip("Fire", 6, "Guard").contains("up to 6 people"));
    assert!(weakness_tip("Fire", 2, "Vulnerability (fire extinguishers)").contains("add 3"));
    // the Magic page in play: a Force 6 spirit has two optional power choices; they're stored on the row
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.ch["career"].set("finished", true);
    app.ch["magic"].set("spirits", crate::l![crate::d! {"type" => "Water", "force" => 6, "services" => 2, "bound" => false, "notes" => ""}]);
    app.after_change();
    app.page = MAGIC_PAGE;
    assert!(has_text(&mut app, "Optional powers") && has_text(&mut app, "Weaknesses"));
    assert!(app.ch["magic"]["spirits"][0].get("optional").is_none(), "drawing changes nothing");
    app.ch["magic"]["spirits"][0].set("optional", crate::l!["Elemental Attack (Cold)", "Guard"]);
    app.after_change();
    assert!(has_text(&mut app, "Elemental Attack (Cold): DV 6P (Cold)"));
    let html = crate::sheet::html_sheet(&app.ch, &app.r, "test");
    assert!(html.contains("Skills (rank 6)") && html.contains("Guard"));
}

/// the mentor spirit is chosen in a picker whose columns (what followers, magicians and adepts get, the drawback test) can be
/// sorted (user's request, Dec 2026)
#[test]
fn mentor_picker_columns() {
    setup();
    assert_eq!(rules::mentor_columns("Sea"), ("Athletics (swimming)".to_string(), "Summoning Water spirits".to_string()));
    assert_eq!(rules::mentor_columns("Cat").0, "Athletics or Stealth");
    assert_eq!(rules::mentor_columns("Snake").0, "2 free knowledge skills");
    assert_eq!(rules::mentor_columns("The Red Bear").1, "+1 die: Combat spells; +1 die: Health spells");
    let mut app = App::new(None);
    app.ch = magic_char("Full Magician");
    app.after_change();
    app.page = MAGIC_PAGE;
    click(&mut app, "Choose…");
    let n = rules::data().data["mentors"].len();
    match app.dialogs.last() {
        Some(Dlg::Picker { picker, target: crate::gui::PickFor::Mentor }) => {
            assert_eq!(picker.rows.len(), n);
            assert!(picker.columns.iter().any(|c| c.1 == "drawback_test") && picker.columns.iter().any(|c| c.1 == "mage_on"));
            let cat = picker.rows.iter().find(|r| r["name"].s() == "Cat").unwrap();
            assert_eq!(cat["adept_on"].s(), "Traceless Walk");
            assert!(cat["_tip"].s().contains("Drawback test: Willpower + Charisma (3)"));
        }
        _ => panic!("no mentor picker"),
    }
    // sorting by the Magicians column groups the same values together
    app.event(Ev::List(1, -3, false));
    let ui = app.dialog_pass(None).unwrap();
    let col: Vec<String> = ui.lists[1].iter().map(|r| r.cols[2].clone()).collect();
    let mut sorted = col.clone(); sorted.sort_by(|a, b| crate::gui::widgets::sort_key(&V::from(a.as_str())).partial_cmp(&crate::gui::widgets::sort_key(&V::from(b.as_str()))).unwrap());
    assert_eq!(col, sorted, "sorted by the Magicians column");
    app.dialogs.clear();
    app.ch["magic"].set("mentor_choice", "Stealth");
    pages::picked(&mut app, crate::gui::PickFor::Mentor, vec!["Eagle".into()]);
    assert_eq!(app.ch["magic"]["mentor"].s(), "Eagle");
    assert!(!app.ch["magic"]["mentor_choice"].truthy(), "another mentor: the old skill choice goes");
    app.after_change();
    assert!(has_text(&mut app, "Change…") && has_text(&mut app, "Clear"));
    click(&mut app, "Clear");
    assert!(!app.ch["magic"]["mentor"].truthy());
}

/// situational adept powers (user's request, Jan 2027): shown beside the skills, weapons, Edge and in the side panel, never added to the pools
#[test]
fn situational_adept_powers_shown() {
    setup();
    let mut app = App::new(None);
    app.ch = magic_char("Adept");
    app.ch["skills"]["Athletics"].set("pts", 3);
    app.ch["skills"]["Firearms"].set("pts", 3);
    app.after_change();
    let athletics = app.r["skills"]["Athletics"]["pool"].int();
    for (p, l, d) in [("Great Leap", 2, ""), ("Hip Shooter", 2, ""), ("Danger Sense", 1, ""), ("Enhanced Perception", 1, ""), ("Improved Sense", 1, "Sight"),
                      ("Kinesics", 1, ""), ("Kinesics Mastery", 1, ""), ("Nail Driver", 1, "")] {
        app.ch["magic"]["powers"].push(crate::d! {"name" => p, "detail" => d, "level" => l});
    }
    app.ch["gear"].push(crate::d! {"name" => "Ares Predator VI", "rating" => 0, "qty" => 1, "grade" => "", "capacity" => false, "contents" => "", "label" => "", "in_play" => false});
    app.after_change();
    assert_eq!(app.r["skills"]["Athletics"]["pool"].int(), athletics, "not added to the pool");
    let sits = rules::situational_powers(&app.ch, &app.r);
    let strength = app.r["attrs"]["Strength"]["augmented"].int();
    let gl = sits.iter().find(|s| s.power == "Great Leap").unwrap();
    assert_eq!(gl.short, format!("{} jumping", athletics - app.r["attrs"]["Agility"]["augmented"].int() + strength + 2));
    assert!(sits.iter().any(|s| s.power == "Improved Sense" && s.short == "+1 Edge (sight)"));
    assert!(sits.iter().any(|s| s.power == "Kinesics" && s.short.contains("2 times")), "Kinesics Mastery adds a time");
    assert!(rules::situational_for_skill(&sits, "Perception").len() == 2);
    let gun = app.r["gear"].l().iter().find(|g| g["name"].s() == "Ares Predator VI").unwrap().clone();
    let ws = rules::weapon_situational(&app.ch, &gun, "Firearms", false, 9);
    assert!(ws.iter().any(|w| w.0 == "Hip Shooter" && w.1 == 2) && ws.iter().any(|w| w.0 == "Nail Driver" && w.1 == 1));
    assert!(rules::weapon_situational(&app.ch, &gun, "Firearms", true, 9).is_empty(), "not on a mounted weapon");
    app.page = 2;
    assert!(has_text(&mut app, "Great Leap:"), "beside the skill");
    app.page = crate::gui::ACTIONS_PAGE;
    assert!(has_text(&mut app, "Edge from your adept powers") && has_text(&mut app, "Surprise test"));
    app.ch["career"].set("finished", true); app.after_change();
    let ui = app.side_pass(None).unwrap();
    let cells: Vec<String> = ui.cells().iter().map(|c| c.text.clone()).collect();
    assert!(cells.iter().any(|t| t == "Adept powers (situational)"));
    assert!(cells.iter().any(|t| t.starts_with("Ares Predator VI — ") && t.contains("w/ Hip Shooter")), "{cells:?}");
    assert!(crate::sheet::html_sheet(&app.ch, &app.r, "test").contains("Situational power"));
}

/// the Matrix page's modifiers (user's request, Jan 2027): wounds, the device's Matrix damage and a situational modifier on every pool;
/// wounds aren't taken off damage resistance or agents; the side panel's pools lose the wound modifier too
#[test]
fn matrix_modifiers_applied() {
    setup();
    let mut app = App::new(None);
    let mut ch = rules::new_character();
    ch.set("manual", true);
    for a in ["Logic", "Intuition", "Willpower", "Charisma", "Reaction", "Body"] { ch["attributes"][a].set("set", 5); }
    ch["skills"]["Cracking"].set("set", 4);
    let it = |name: &str, contents: &str, rating: i64| d! {"name" => name, "rating" => rating, "qty" => "", "grade" => "", "capacity" => false,
                                                          "contents" => contents, "label" => "", "in_play" => false};
    ch["gear"] = crate::l![it("Hermes Ikon", "", 0), it("Erika MCD-6", "", 0), it("Agent", "Erika MCD-6", 1)];
    app.ch = ch; app.after_change();
    assert_eq!(matrix::persona_device(&app.ch), Some(1), "the cyberdeck");
    assert_eq!(matrix::modifiers(&app.ch, &app.r).0 + matrix::modifiers(&app.ch, &app.r).1, 0, "unhurt");
    app.ch.set("condition", d! {"physical" => 3, "stun" => 3});          // two rows: −2
    app.ch["gear"][1].set("damage", 7);                                    // −2
    app.ch.set("matrix", d! {"situational" => 1});
    app.after_change();
    let (w, dm, sit, how) = matrix::modifiers(&app.ch, &app.r);
    assert_eq!((w, dm, sit), (-2, -2, 1), "{how:?}");
    app.page = PAGES.iter().position(|p| *p == "Matrix").unwrap();
    let ui = shown(&mut app);
    let cells = ui.cells();
    // Brute Force: Cracking 4 + Logic 5 = 9, −2 −2 +1 = 6
    assert!(cells.iter().any(|c| c.text == "6" && c.tip.contains("Cracking + Logic = 9") && c.tip.contains("wound modifier") && c.tip.contains("+1 situational")));
    // biofeedback: Willpower 5, no wounds (damage resistance) and no device: 5 + 1
    assert!(cells.iter().any(|c| c.text == "6" && c.tip.starts_with("Resist biofeedback: Willpower = 5") && !c.tip.contains("wound")));
    // an agent: Rating 1 × 2 = 2, the device's damage and the situational modifier only: 2 − 2 + 1 = 1
    assert!(cells.iter().any(|c| c.text == "1" && c.tip.starts_with("Rating 1 × 2 = 2") && !c.tip.contains("wound")));
    // the agent takes damage only from the device it runs on: damage on the commlink (not its host) leaves it alone
    app.ch["gear"][1].set("damage", 0); app.ch["gear"][0].set("damage", 9); app.after_change();
    assert_eq!(matrix::agent_damage(&app.ch, Some(1)).0, 0);
    assert_eq!(matrix::agent_damage(&app.ch, Some(0)).0, -3);
    assert_eq!(matrix::agent_damage(&app.ch, None).0, 0, "not running");
    let ui2 = shown(&mut app);
    let cells = ui2.cells();
    assert!(cells.iter().any(|c| c.text == "3" && c.tip.starts_with("Rating 1 × 2 = 2") && !c.tip.contains("Matrix damage")), "2 + 1 situational");
    app.ch["gear"][1].set("damage", 7); app.ch["gear"][0].set("damage", 0); app.after_change();
    // switched off on the page
    app.ch["matrix"].set("no_wounds", true); app.ch["matrix"].set("no_device_damage", true); app.after_change();
    assert_eq!(matrix::modifiers(&app.ch, &app.r).0 + matrix::modifiers(&app.ch, &app.r).1, 0);
    assert_eq!(matrix::persona(&app.ch, &app.r).3, 0, "the modifier keys don't override the persona");
    // the side panel: the Defense test and the actions' dice lose the wound modifier
    app.ch["career"].set("finished", true); app.after_change();
    let (v, h) = crate::gui::actions::defense_test(&app);
    assert_eq!(v, 10 - 2, "{h}");
    app.ch.set("common_actions", crate::l!["Dodge"]); app.after_change();
    let (d, _) = crate::gui::actions::dice(&app, "Dodge").unwrap();
    assert!(d.ends_with("(−2)"), "{d}");
    assert_eq!(crate::gui::condition::minus_wounds("8–12", 2), "6–10");
}

/// a changeling with no collective (Companion p.118; user's request, Jan 2027): the Identity page's metagenic section, its picker (only
/// metagenic qualities, by category, red past 30 Karma) and the random roll opening it on a category; older saves' "Random (no collective)"
#[test]
fn no_collective_metagenic_picker_and_roll() {
    setup();
    // Natural Venom (Companion p.119) is there, priced by level = its Karma; the heading read as a quality is gone and an old save finds 360 Degree Sight
    assert_eq!(rules::data().data["metagenic_cat"]["Natural Venom"].s(), "Beneficial Secretions and Spittle");
    assert!(!rules::data().quality.has("Metagenic Morphisms"));
    let mut old = rules::new_character();
    old["positive"].push(crate::d! {"name" => "Metagenic Morphisms", "id" => rules::data().data["catalog_ids"]["qualities"]["alias"]["Metagenic Morphisms"].clone(), "detail" => "", "level" => 2, "override" => ""});
    rules::resolve_ids(&mut old);
    assert_eq!(old["positive"][0]["name"].s(), "360 Degree Sight");
    let dt = rules::data();
    for k in ["Positive", "Negative"] {
        assert_eq!(dt.data["metagenic_cats"][k].len(), 6);
        for c in dt.data["metagenic_cats"][k].l() { assert!(dt.data["metagenic"].l().iter().any(|q| dt.data["metagenic_cat"][q.s()] == *c), "{}", c.py()); }
    }
    assert!(dt.data["metagenic"].l().iter().all(|q| dt.data["metagenic_cat"][q.s()].truthy()));
    // an older file's name opens as "No collective"
    let mut ch = rules::new_character();
    ch.set("collective", "Random (no collective)");
    rules::resolve_ids(&mut ch);
    assert_eq!(ch["collective"].s(), "No collective");
    let mut app = App::new(None);
    ch.set("metatype", "Human");
    app.ch = ch; app.after_change();
    app.page = 0;
    assert!(has_text(&mut app, "Metagenic qualities: 0 of 30 Karma") && has_text(&mut app, "None taken yet."));
    click(&mut app, "Add metagenic quality…");
    match app.dialogs.last() {
        Some(Dlg::Picker { picker, target: crate::gui::PickFor::Metagenic }) => {
            assert_eq!(picker.rows.len(), dt.data["metagenic"].len(), "only the metagenic qualities");
            assert_eq!(picker.filter.as_ref().unwrap().2, 0, "all categories");
            assert!(picker.rows.iter().all(|r| r["category"].truthy()));
        }
        _ => panic!("no metagenic picker"),
    }
    app.dialogs.clear();
    // picking goes into the right block; the total counts positive costs and negative bonuses
    pages::picked(&mut app, crate::gui::PickFor::Metagenic, vec!["Granite".into()]);
    pages::picked(&mut app, crate::gui::PickFor::Metagenic, vec!["Neoteny".into()]);
    app.after_change();
    assert_eq!(app.ch["positive"].l().last().unwrap()["name"].s(), "Granite");
    assert_eq!(app.ch["negative"].l().last().unwrap()["name"].s(), "Neoteny");
    assert!(has_text(&mut app, "Metagenic qualities: 25 of 30 Karma"));
    // the picker marks what would go past 30 (Celerity 5 fits, Metagenic (Attribute) Improvement 15 doesn't)
    pages::open_metagenic_picker(&mut app, Some("Metagenic Morphisms".into()));
    match app.dialogs.last() {
        Some(Dlg::Picker { picker, .. }) => {
            let f = picker.filter.as_ref().unwrap();
            assert_eq!(f.1[f.2], "Metagenic Morphisms", "opened on the category");
            let row = |n: &str| picker.rows.iter().find(|r| r["name"].s() == n).unwrap().clone();
            assert!(!row("Celerity")["_why"].truthy());
            assert!(row("Metagenic (Attribute) Improvement")["_why"].s().contains("past 30 Karma"));
        }
        _ => panic!(),
    }
    app.dialogs.clear();
    // the roll: a category of the right kind, shown, and the picker open on it
    for _ in 0..12 {
        click(&mut app, "Roll a random trait");
        let roll = app.st.meta_roll.clone();
        let Some(Dlg::Picker { picker, .. }) = app.dialogs.last() else { panic!("no picker after the roll") };
        let f = picker.filter.as_ref().unwrap();
        let cat = f.1[f.2].clone();
        let a: usize = roll.split(' ').nth(1).unwrap().parse().unwrap();
        let kind = if a % 2 == 1 { "Positive" } else { "Negative" };
        assert!(dt.data["metagenic_cats"][kind].l().iter().any(|c| c.s() == cat), "{roll}");
        assert!(roll.ends_with(&cat));
        app.dialogs.clear();
    }
    // another collective: no section
    app.ch.set("collective", "Monolith"); app.after_change();
    assert!(!has_text(&mut app, "Roll a random trait"));
}

/// Natural Venom's options chosen in a dialog (Companion p.119; user's request, Jan 2027): the level = their Karma, the choices in Detail
#[test]
fn natural_venom_chooser() {
    setup();
    // the book's example: Injected and Spat, 1 Turn, Power 6, Stun = 18 Karma
    let v = pages::venom_parse("Injected + Spat, 1 Turn, Power 6, Stun");
    assert_eq!(pages::venom_cost(&v), (18, 6));
    assert_eq!(pages::venom_detail(&v), "Injected + Spat, 1 Turn, Power 6, Stun");
    let mut app = App::new(None);
    app.ch["positive"].push(crate::d! {"name" => "Natural Venom", "detail" => "", "level" => "", "override" => ""});
    app.after_change();
    app.page = crate::gui::QUALITIES_PAGE;
    click(&mut app, "Choose…");
    assert!(matches!(app.dialogs.last(), Some(Dlg::Venom { i: 0, .. })));
    tick(&mut app, "Injected (1)");
    tick(&mut app, "Spat (5)");
    assert!(has_text(&mut app, "You don't have the Fangs quality yet"), "a warning, not a block");
    let spin = shown(&mut app).cells().into_iter().find(|c| c.kind == ui::K_SPIN).unwrap().id;
    app.event(Ev::Edit(spin, "3".into())); app.view();          // 3 power levels = Power 6
    assert!(has_text(&mut app, "Karma 18 · Power 6"));
    click(&mut app, "OK");
    assert!(app.dialogs.is_empty());
    app.after_change();
    assert_eq!(app.ch["positive"][0]["detail"].s(), "Injected + Spat, 1 Turn, Power 6, Stun");
    assert_eq!(app.ch["positive"][0]["level"].int(), 18);
    assert_eq!(rules::n(&app.r["positive"][0]["cost"]).int(), 18);
    // opening it again reads the Detail back
    click(&mut app, "Choose…");
    assert!(has_text(&mut app, "Karma 18 · Power 6"));
}
