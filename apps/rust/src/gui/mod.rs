//! The desktop app's state and behaviour: menus, career-mode spending confirmation / undo, dialogs. Counterpart of the
//! App class and dialogs in apps/python-qt/sr6/gui.py. The pages are drawn by plain functions through `ui::Ui` from the
//! character (`ch`); after a change `r = rules::compute(ch)` runs once, and in career mode a pause of COMMIT_DELAY
//! (timed by the front end) checks the spending. The window is Tauri with a TypeScript front end (desktop.rs, web/).
#[cfg(not(target_arch = "wasm32"))]
pub mod desktop;
pub mod pages;
pub mod ui;
pub mod widgets;
pub mod purchases;
pub mod deck;
pub mod vehicle;
pub mod vehicle_design;
pub mod generate;
pub mod gen;
pub mod condition;
pub mod matrix;
pub mod names;
pub mod side;
pub mod actions;
pub mod classic;
pub mod lifepath_ui;
pub mod spirits;
#[cfg(test)]
mod tests;

use crate::d;
use crate::rules;
use crate::value::*;
use std::time::Duration;
use web_time::Instant;          // std's Instant doesn't run in a browser (WebAssembly); web_time's is the same on the desktop
use ui::{Ev, Ui};
use widgets::*;

pub const APP_NAME: &str = "Shadowrun 6E Character Builder";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const COMMIT_DELAY: Duration = Duration::from_millis(700);
pub const WORK_RATE: i64 = 2000;          // Shadowrun Missions Guide v2.4 p.20: 1 Karma <-> 2,000¥
/// the pages listed in the navigation and the Go menu: the last one (Generate Character, in progress) is hidden for now
/// (user's request, Dec 2026: hidden, not removed)
pub const SHOWN_PAGES: usize = 18;          // pages listed (all but the Generate page)
/// the Generate Character page (index in PAGES): listed only with Interface > Experimental features (user's request, Dec 2026)
pub const GENERATE_PAGE: usize = 18;
/// the Magic & Resonance page (index in PAGES); not shown for a Mundane (user's request, Dec 2026)
pub const MAGIC_PAGE: usize = 5;
/// the Qualities page (the Life Path page links to it)
pub const QUALITIES_PAGE: usize = 3;
/// the Contacts page (the Life Path page links to it)
pub const CONTACTS_PAGE: usize = 4;
pub const PAGES: [&str; 19] = ["Identity & Priorities", "Attributes", "Skills", "Qualities", "Contacts", "Magic & Resonance",
                               "Gear", "Advanced Options", "Summary & Validation", "Career", "Matrix", "Condition", "Character Sheet", "Martial Arts", "Lifestyle",
                               "Transhumanism", "Actions", "Life Path", "Generate Character"];
/// the Martial Arts page (index in PAGES; user's request, Dec 2026: its own page, listed after Contacts). Added at the end so the
/// other pages keep their numbers (and Ctrl+number shortcuts)
pub const MARTIAL_PAGE: usize = 13;
/// the order of the pages in the navigation and the Go menu
/// the Lifestyle page (user's request, Dec 2026: its own page after Gear), added at the end like Martial Arts
pub const LIFESTYLE_PAGE: usize = 14;
/// the Transhumanism page (user's request, Dec 2026: its own page, moved from Advanced options; hidden for anyone with a Magic /
/// Resonance type other than Mundane), listed where Magic & Resonance is (only one of the two is shown once a type is chosen)
pub const TRANSHUMAN_PAGE: usize = 15;
/// the Actions page (user's request, Dec 2026: the Major and Minor Actions, actions.rs), listed after Condition
pub const ACTIONS_PAGE: usize = 16;
/// the Life Path page (user's request, Dec 2026: Sixth World Companion p.31-48, lifepath_ui.rs), listed right after Identity &
/// Priorities and shown only while the creation method is Life Path
pub const LIFEPATH_PAGE: usize = 17;
// user's order (Dec 2026): Identity, Attributes, Qualities, Skills, Magic, Gear, Martial Arts, Lifestyle, Contacts, Transhumanism, Matrix,
// Condition, Career, Advanced Options, Summary & Validation, Character Sheet
pub const NAV_ORDER: [usize; 18] = [0, LIFEPATH_PAGE, 1, 3, 2, 5, 6, MARTIAL_PAGE, LIFESTYLE_PAGE, 4, TRANSHUMAN_PAGE, 10, 11, ACTIONS_PAGE, 9, 7, 8, 12];
pub const DLG_BASE: i32 = 1_000_000;          // dialog widget ids start here (page widgets below)
pub const SIDE_BASE: i32 = 2_000_000;          // the career side panel's widget ids (side.rs)

/// canonical JSON (sorted keys), like json.dumps(ch, sort_keys=True)
pub fn snapshot(v: &V) -> String {
    match v {
        V::Dict(d) => {
            let mut ks: Vec<&String> = d.keys().collect();
            ks.sort();
            format!("{{{}}}", ks.iter().map(|k| format!("{}: {}", serde_json::to_string(k).unwrap(), snapshot(&d[*k]))).collect::<Vec<_>>().join(", "))
        }
        V::List(l) => format!("[{}]", l.iter().map(snapshot).collect::<Vec<_>>().join(", ")),
        _ => v.to_json(None),
    }
}

#[derive(Clone)]
pub enum Next { New, Open, OpenPath(String), Example, Quit, Restart }

/// What a dialog button does
#[derive(Clone)]
pub enum Act {
    Nothing,
    AcceptSpend,
    PutBack,
    LockPurchases,
    /// the Generate Character page's choices back to their defaults (user's request, Dec 2026)
    ResetGenerator,
    /// burn a point of Edge (Core p.48; user's request, Dec 2026): a Burn Edge row on the Karma log
    BurnEdge,
    RemoveQuality(String, usize),
    GearRemove { i: usize, with_fitted: Option<bool> },
    FitRow { i: usize, host: usize, split: bool },
    BuyFitted { name: String, host: usize, split: bool },
    GoMundane(bool),
    ChangeType(String),
    SaveThen(Next),
    DiscardThen(Next),
    /// the updater (desktop): download and install this version / open a web page / restart into the new version
    UpdateNow(String),
    OpenUrl(String),
    Restart,
}

pub enum PriceThen { Buy { name: String, host: Option<usize> }, Sell { gone: Vec<usize>, paid: V, name: String },
                     /// repairing a vehicle, drone or device on the Condition page (user's request, Dec 2026): the cost goes on the nuyen log
                     Repair { row: usize, name: String } }
pub enum PickFor { Quality(String), Metagenic, Spells, Formulas, Mentor, Powers, Forms, MartialArts, Knowledge, Metamagics, LifeModules }

pub enum Dlg {
    Message { title: String, text: String },
    Ask { title: String, text: String, buttons: Vec<(String, Act)> },
    Picker { picker: Picker, target: PickFor },
    Price { title: String, text: String, label: String, amount: i64, none: bool, none_label: String, then: PriceThen },
    Convert { to_nuyen: bool },
    Finish { conv: i64, sure: bool },
    SpecName { skill: String, opts: Vec<String>, name: String },
    Deck { d: V },
    Vehicle { d: V },
    /// Add contact (user's request, Dec 2026): name, role, Connection, Loyalty
    Contact { c: V },
    /// the classic interface's Select dialog (classic.rs)
    Select(classic::Select),
    /// Natural Venom's options (Companion p.119; user's request, Jan 2027): the quality row (positive, index) and the choices
    Venom { i: usize, v: V },
}

#[derive(Default)]
pub struct Settings { pub recent: Vec<String>, pub lastdir: String,
                      /// Gear page: the user's order of the gear tables, and the collapsed ones (by title)
                      pub gear_order: Vec<String>, pub gear_closed: Vec<String>,
                      /// look for a newer release when the program starts (Help menu; on unless switched off)
                      pub check_updates: bool,
                      /// the classic interface (Chummer-style tabs, classic.rs) instead of the page list (View menu)
                      pub classic: bool,
                      /// the original interface's career side panel hidden (Interface menu; user's request, Dec 2026; never the Classic one)
                      pub side_hidden: bool,
                      /// the side panel during creation (user's request, Dec 2026: off by default there, on in play; each remembered)
                      pub side_creation: bool,
                      /// experimental features shown (Interface menu; user's request, Dec 2026): off whenever the app starts, not saved
                      /// (user's request, Dec 2026); the Life Path creation
                      /// method (the Generate Character page was too until it moved out, Dec 2026)
                      pub experimental: bool,
                      /// the Generate Character page's choices (gen.rs default_opts(); user's request, Dec 2026)
                      pub gen: V }
fn settings_path() -> std::path::PathBuf {
    if cfg!(target_arch = "wasm32") { return "/local/rust-app.json".into(); }          // the browser's local storage
    let base = std::env::var("APPDATA").or_else(|_| std::env::var("XDG_CONFIG_HOME")).unwrap_or_else(|_| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
    std::path::Path::new(&base).join("SR6Builder").join("rust-app.json")
}
impl Settings {
    /// the settings from the file's contents; experimental features always start off and the Generate page's choices at their
    /// defaults (user's requests, Dec 2026: neither is saved; an older file's keys are ignored)
    pub(crate) fn from_value(v: &V) -> Settings {
        let strs = |k: &str| v[k].l().iter().map(|x| x.py()).collect::<Vec<String>>();
        Settings { recent: strs("recent"), lastdir: v["lastdir"].s().to_string(), gear_order: strs("gear_order"), gear_closed: strs("gear_closed"),
                   check_updates: v["check_updates"].is_none() || v["check_updates"].truthy(), classic: v["classic"].truthy(), side_hidden: v["side_hidden"].truthy(), side_creation: v["side_creation"].truthy(), experimental: false, gen: V::None }
    }
    fn load() -> Settings {
        if cfg!(test) { return Settings::default(); }          // tests don't read the user's settings either
        let v = crate::fsx::read_to_string(&settings_path().to_string_lossy()).ok().and_then(|t| V::parse(&t).ok()).unwrap_or(V::None);
        Settings::from_value(&v)
    }
    /// what's written to the file (experimental features and the Generate page's choices aren't)
    pub(crate) fn to_value(&self) -> V {
        let l = |x: &Vec<String>| V::List(x.iter().map(V::from).collect());
        d! {"recent" => l(&self.recent), "lastdir" => self.lastdir.as_str(), "gear_order" => l(&self.gear_order), "gear_closed" => l(&self.gear_closed), "check_updates" => self.check_updates, "classic" => self.classic, "side_hidden" => self.side_hidden, "side_creation" => self.side_creation}
    }
    pub(crate) fn save(&self) {
        if cfg!(test) { return; }          // tests don't touch the user's settings
        let p = settings_path();
        let v = self.to_value();
        let _ = crate::fsx::write(&p.to_string_lossy(), v.to_json(Some(1)));
    }
}

/// Per-page UI state (search boxes, catalog selection)
#[derive(Default)]
pub struct PageState {
    pub q_search: String,
    pub kn_new: String,          // the Skills page's "any name" box for a new knowledge skill / language
    pub sp_search: String, pub pw_search: String, pub cf_search: String,
    pub g_search: String, pub g_type: String, pub g_avail: bool, pub g_sel: Option<String>, pub g_sort: Option<(usize, bool)>, pub g_open: std::collections::HashSet<String>, pub o_collapse_empty: bool, pub o_jump: bool, pub undo_req: Option<String>,
    pub o_search: String, pub o_type: String, pub o_sel: Option<usize>,
    pub q_sel: Option<(String, usize)>,
    pub meta_roll: String,          // the last "Roll a random trait" result (Identity page, no collective)
    pub gen_arch: Option<usize>,          // Generate Character page
    /// the character open before the last Generate or Reset to defaults (the Generate page's Undo): (character, file, unsaved changes)
    pub gen_prev: Option<(V, Option<String>, bool)>,
    /// the last generation's report: lines starting "+" (legal), "!" (a problem), else a note
    pub gen_report: Vec<String>,
    /// a batch being generated in the background (Generate N to a folder…)
    pub gen_batch: Option<std::sync::Arc<generate::Batch>>,
    /// Actions page: each table's sort (column: 0 book order, 1 name, 2 when, 3 page; descending?), Major and Minor apart
    pub act_sort: [(usize, bool); 2],
    pub c_amount: i64,          // Condition page: damage to take
    pub c_tab: usize,          // classic interface: the open tab (classic::TABS)
    pub c_sub: usize,          // classic interface: Street Gear's open sub-tab (classic::STREET)
    pub o_only: Option<usize>,
    pub m_head: bool,
    pub part: u8,          // contacts / career page: draw only a part (classic interface; 0 = all)
    pub c_sub2: usize,          // classic Karma and Nuyen tab: the open sub-tab
    pub c_popup: bool, pub c_popup_new: bool,          // classic interface: a context menu is open / was opened in this pass          // magic page: only the overview and limits (the classic interface's Magic tab)
    pub c_msel: Option<(String, usize)>,          // classic Magic tab: the selected spell / power / form ("spells" / "powers" / "forms", index)          // gear page: draw only this row, on its side (the classic interface's detail pane)
    pub name_hist: Vec<String>,          // names the Random button replaced, last one last (at most pages::NAME_HISTORY)
    /// the same for each contact row (by row; cleared when a row is removed or another character opened) and the Add contact dialog
    pub contact_name_hist: std::collections::HashMap<usize, Vec<String>>,
    pub dlg_name_hist: Vec<String>,
}

/// What the window provides: file dialogs, the clipboard (tests run without one)
pub trait Files: Send {
    fn open(&self, dir: &str) -> Option<String>;
    /// open a file of one kind (e.g. a ShadowrunBAV design, "bav"); by default the general open dialog
    fn open_kind(&self, dir: &str, _filter: &str, _ext: &str) -> Option<String> { self.open(dir) }
    fn save(&self, dir: &str, name: &str, filter: &str, ext: &str) -> Option<String>;
    /// choose a folder (the Generate page's batch); none where there's no folder dialog
    fn pick_dir(&self, _dir: &str) -> Option<String> { None }
    fn copy(&self, text: &str);
}

pub struct App {
    pub ch: V,
    pub r: V,
    last_ch: V,
    pub path: Option<String>,
    pub dirty: bool,
    pub page: usize,
    pub dialogs: Vec<Dlg>,
    pub st: PageState,
    pub book_orders: Vec<Vec<String>>,
    pub(crate) settings: Settings,
    pub status_msg: String,
    pub status_at: Option<Instant>,
    // career mode: spending confirmation and undo (back to the last save)
    changed_at: Option<Instant>,
    history: Vec<String>,
    hist_pos: usize,
    accepted: String,
    accepted_r: V,
    saved_snap: String,
    pub preconfirmed: bool,
    /// the box being typed in (career mode: typing on in it doesn't trigger the spending question)
    pending_id: Option<i32>,
    pub allow_close: bool,
    pub clipboard: Option<String>,
    pub files: Option<Box<dyn Files>>,
    /// a file to open (what kind: description, extension) and what to do with it once picked (`pick_file`)
    pub pending_open: Option<(String, String, Box<dyn FnOnce(&mut App, String) + Send>)>,
    /// set when the program should end (Quit, or closing after the save question)
    pub quit: bool,
    /// the classic interface (Chummer-style tabs, classic.rs) instead of the page list; View menu, kept in the settings
    pub classic: bool,
}

impl App {
    pub fn new(path: Option<String>) -> App {
        let dt = rules::data();
        let mut lifes: Vec<&V> = dt.data["lifestyles"].l().iter().collect();
        lifes.sort_by(|a, b| a["cost"].partial_cmp(&b["cost"]).unwrap_or(std::cmp::Ordering::Equal));
        let book_orders = vec![dt.all_attrs.clone(), dt.skills.l().iter().map(|s| s["name"].py()).collect(), lifes.iter().map(|l| l["name"].py()).collect(),
            dt.data["grades"].l().iter().map(|g| g["name"].py()).collect(), dt.data["metatypes"].l().iter().map(|m| m["name"].py()).collect(),
            rules::magic_types(), strs(&rules::METHODS), rules::adv_types(), strs(&["Points", "Karma"]), strs(&rules::KNOWLEDGE_TYPES)];
        crate::books::rescan();          // the user's rulebook PDFs next to the program
        let ch = rules::new_character();
        let r = rules::compute(&ch);
        let mut app = App { last_ch: ch.clone(), ch, r, path: None, dirty: false, page: 0, dialogs: vec![], st: PageState::default(), book_orders,
            settings: Settings::load(), status_msg: String::new(), status_at: None, changed_at: None, history: vec![], hist_pos: 0, accepted: String::new(), accepted_r: V::None,
            saved_snap: String::new(), preconfirmed: false, pending_id: None, allow_close: false, clipboard: None, files: None, pending_open: None, quit: false, classic: false };
        app.classic = app.settings.classic;
        app.mark_saved();
        if let Some(p) = path { app.open_path(&p); }
        app
    }

    pub fn az(&self, items: &[String]) -> Vec<String> { az(items, &self.book_orders) }
    pub fn career(&self) -> bool { self.ch["career"]["finished"].truthy() }
    pub fn msg(&mut self, text: &str) { self.status_msg = text.to_string(); self.status_at = Some(Instant::now()); }
    pub fn info(&mut self, title: &str, text: &str) { self.dialogs.push(Dlg::Message { title: title.into(), text: text.into() }); }

    /// Karma log entry for a purchase made on another page (the log works out the cost); detail names a specialization
    pub fn log_raise(&mut self, typ: &str, what: &str, to: V, reason: &str, detail: &str) {
        // the reason names what was bought (the log shows only the amounts)
        let thing = if what.is_empty() { typ.to_string() } else { what.to_string() };
        let to_part = if to.truthy() && !matches!(typ, "Positive quality" | "Remove negative quality") { format!(" to {}", to.py()) } else { String::new() };
        let reason = if reason.starts_with("Specialization:") || reason.starts_with("Expertise:") { format!("{what} {reason}") } else { format!("{thing}{to_part}: {reason}") };
        let mut e = d! {"date" => "", "reason" => reason, "earned" => "", "type" => typ, "what" => what, "from" => "", "to" => to, "override" => ""};
        if !detail.is_empty() { e.set("detail", detail); }
        pages::log_add(&mut self.ch, Some(e), None);
    }

    fn recompute(&mut self) {
        self.r = rules::compute(&self.ch);
        self.last_ch = self.ch.clone();
    }

    // ---------------- career mode: spending confirmation and undo ----------------
    fn reset_history(&mut self) {
        let snap = snapshot(&self.ch);
        self.history = vec![snap.clone()];
        self.hist_pos = 0;
        self.accepted = snap;
        self.accepted_r = self.r.clone();
    }
    pub fn mark_saved(&mut self) {
        self.changed_at = None;
        self.saved_snap = snapshot(&self.ch);
        self.reset_history();
    }
    fn spent(r: &V) -> (V, V) { (r["career"]["karma"]["spent"].clone(), &r["career"]["nuyen"]["expenses"] + &r["career"]["nuyen"]["gear"]) }

    /// After a pause following a change, in career mode: refuse it if Karma or nuyen would go below zero, ask before
    /// spending (No puts it back), then record it as an undo step. In creation the state just becomes the new baseline.
    fn commit_change(&mut self) {
        let snap = snapshot(&self.ch);
        if snap == self.accepted { return; }
        let (old, r) = (self.accepted_r.clone(), self.r.clone());
        if !(r["career"]["finished"].truthy() && old["career"]["finished"].truthy()) { self.reset_history(); return; }
        let (ka0, ka1) = (old["career"]["karma"]["available"].clone(), r["career"]["karma"]["available"].clone());
        let (nb0, nb1) = (old["career"]["nuyen"]["balance"].clone(), r["career"]["nuyen"]["balance"].clone());
        let ((k0, n0), (k1, n1)) = (Self::spent(&old), Self::spent(&r));
        let pre = std::mem::take(&mut self.preconfirmed);
        let mut neg = vec![];
        if ka1 < 0 && ka1 < ka0 {
            neg.push(if k1 > k0 { format!("It costs {} Karma but only {} Karma is available ({} short).", num(&(&k1 - &k0)), num(&vmax(&V::Int(0), &ka0)), num(&-&ka1)) }
                     else { format!("Karma would drop to {}.", num(&ka1)) });
        }
        if nb1 < 0 && nb1 < nb0 {
            neg.push(if n1 > n0 { format!("It costs {} but only {} is available ({} short).", money(&(&n1 - &n0)), money(&vmax(&V::Int(0), &nb0)), money(&-&nb1)) }
                     else { format!("Nuyen would drop to {}.", money(&nb1)) });
        }
        if !neg.is_empty() {          // career mode can't go below zero: refused and put back
            let acc = self.accepted.clone();
            self.restore(&acc);
            self.info("Can't afford this", &format!("Can't afford this change:\n\n{}\n\nKarma and nuyen can't go below zero in career mode, so the change has been put back.",
                neg.iter().map(|x| format!("• {x}")).collect::<Vec<_>>().join("\n")));
            return;
        }
        if (k1 > k0 || n1 > n0) && !pre {
            let mut lines = vec![];
            if k1 > k0 { lines.push(format!("• Spend {} Karma: Karma {} → {}", num(&(&k1 - &k0)), num(&ka0), num(&ka1))); }
            if n1 > n0 { lines.push(format!("• Spend {}: Nuyen {} → {}", money(&(&n1 - &n0)), money(&nb0), money(&nb1))); }
            self.dialogs.push(Dlg::Ask { title: "Spend Karma / nuyen?".into(), text: format!("This change will:\n\n{}\n\nMake the change?", lines.join("\n")),
                buttons: vec![("Yes".into(), Act::AcceptSpend), ("No".into(), Act::PutBack)] });
            return;
        }
        self.accept_current();
    }
    fn accept_current(&mut self) {
        self.record_purchase();
        let snap = snapshot(&self.ch);
        self.history.truncate(self.hist_pos + 1);
        self.history.push(snap.clone());
        self.hist_pos = self.history.len() - 1;
        self.accepted = snap;
        self.accepted_r = self.r.clone();
    }
    fn restore(&mut self, snap: &str) {          // a recorded state, without asking or recording it again
        self.changed_at = None;
        self.ch = rules::normalize(V::parse(snap).unwrap_or_else(|_| rules::new_character()));
        self.recompute();
        self.accepted = snap.to_string();
        self.accepted_r = self.r.clone();
        self.dirty = snap != self.saved_snap;
    }
    /// career mode: keep a change that spent nuyen / Karma on the undo list; a pay day (more income / Karma earned) clears that kind
    fn record_purchase(&mut self) {
        let (old_r, r) = (&self.accepted_r, &self.r);
        if !(r["career"]["finished"].truthy() && old_r["career"]["finished"].truthy()) { return; }
        let Ok(old) = V::parse(&self.accepted) else { return; };
        let ((k0, n0), (k1, n1)) = (Self::spent(old_r), Self::spent(r));
        let paid_n = r["career"]["nuyen"]["income"] > old_r["career"]["nuyen"]["income"];
        let paid_k = r["career"]["karma"]["earned"] > old_r["career"]["karma"]["earned"];
        let mut list: Vec<V> = self.ch["career"]["purchases"].l().to_vec();
        list.retain(|e| !((paid_n && e["kind"].s() == "nuyen") || (paid_k && e["kind"].s() == "karma")));
        for (kind, more, amount) in [("karma", k1 > k0, &k1 - &k0), ("nuyen", n1 > n0, &n1 - &n0)] {
            if !more { continue; }
            if let Some(p) = purchases::diff(&purchases::strip(&old), &purchases::strip(&self.ch)) {
                list.push(crate::d! {"kind" => kind, "amount" => amount, "what" => purchases::describe(&self.ch, &p), "patch" => p});
            }
        }
        self.ch["career"].set("purchases", V::List(list));
    }
    /// the character's own gear table order / collapsed tables (saved with "Save order for character"), if it has one:
    /// becomes the window's; returns whether it had one
    pub(crate) fn apply_gear_view(&mut self) -> bool {
        let gv = &self.ch["gear_view"];
        if !gv.is_dict() { return false; }
        self.settings.gear_order = gv["order"].l().iter().map(|x| x.py()).collect();
        self.settings.gear_closed = gv["closed"].l().iter().map(|x| x.py()).collect();
        self.settings.save();
        true
    }
    /// lock what was bought / spent so far (a pay day by hand): nothing before it can be undone; a 0¥ and a 0 Karma
    /// row on the logs show where
    pub(crate) fn lock_purchases(&mut self) {
        self.ch["career"].set("purchases", V::list());
        pages::log_add(&mut self.ch, Some(crate::d! {"date" => "", "reason" => "Karma spending locked", "earned" => 0, "type" => "", "what" => "", "from" => "", "to" => "", "override" => "", "from_page" => "Lock"}),
                       Some(crate::d! {"date" => "", "desc" => "Purchases locked", "income" => 0, "expense" => "", "from_page" => "Lock"}));
        self.after_change();
        self.msg("Purchases and Karma spending locked: they can no longer be undone");
    }
    /// the last purchase ("nuyen") or Karma spend ("karma") that can still be undone
    pub fn last_purchase(&self, kind: &str) -> Option<V> {
        if !self.career() { return None; }
        self.ch["career"]["purchases"].l().iter().rev().find(|e| e["kind"].s() == kind).cloned()
    }
    /// undo the last purchase / Karma spend: its patch backwards on the current character (a change of its own, Edit > Undo can redo it)
    pub(crate) fn undo_purchase(&mut self, kind: &str) {
        if !self.dialogs.is_empty() { return; }
        if self.changed_at.take().is_some() && snapshot(&self.ch) != self.accepted { self.commit_change(); if !self.dialogs.is_empty() { return; } }
        let list: Vec<V> = self.ch["career"]["purchases"].l().to_vec();
        let Some(idx) = list.iter().rposition(|e| e["kind"].s() == kind) else { return; };
        let e = list[idx].clone();
        match purchases::revert(&purchases::strip(&self.ch), &e["patch"]) {
            Ok(mut new) => {
                // the same change may be on the list for both kinds (it spent nuyen and Karma): both go
                let rest: Vec<V> = list.into_iter().filter(|x| x["patch"] != e["patch"]).collect();
                new["career"].set("purchases", V::List(rest));
                self.ch = new;
                self.changed_at = None;
                self.recompute();
                self.accept_current();
                self.dirty = snapshot(&self.ch) != self.saved_snap;
                let back = if kind == "nuyen" { money(&e["amount"]) } else { format!("{} Karma", num(&e["amount"])) };
                self.msg(&format!("Undone: {} ({back} back)", e["what"].py()));
            }
            Err(why) => self.info("Can't undo", &format!("Can't undo \"{}\": {why}.\n\nEdit > Undo goes back step by step since the last save.", e["what"].py())),
        }
    }
    fn can_undo(&self) -> bool { self.career() && self.hist_pos > 0 }
    fn can_redo(&self) -> bool { self.career() && self.hist_pos + 1 < self.history.len() }
    pub(crate) fn undo(&mut self) {
        if !self.career() || !self.dialogs.is_empty() { return; }
        if self.changed_at.take().is_some() && snapshot(&self.ch) != self.accepted { self.commit_change(); if !self.dialogs.is_empty() { return; } }
        if self.hist_pos > 0 { self.hist_pos -= 1; let s = self.history[self.hist_pos].clone(); self.restore(&s); }
    }
    pub(crate) fn redo(&mut self) {
        if self.can_redo() && self.dialogs.is_empty() { self.hist_pos += 1; let s = self.history[self.hist_pos].clone(); self.restore(&s); }
    }
    /// the pause after a change is over: check the spending (the front end calls this COMMIT_DELAY after the last
    /// change, again while a dialog is open; the tests call it directly)
    pub fn commit_now(&mut self) {
        if self.changed_at.is_none() || !self.dialogs.is_empty() { return; }
        self.changed_at = None;
        self.commit_change();
    }
    /// a change waits for commit_now
    /// (also while a batch is generated in the background: the front end's commit timer then redraws the progress)
    pub fn pending(&self) -> bool { self.changed_at.is_some() || self.st.gen_batch.is_some() }

    // ---------------- files ----------------
    pub fn start_dir_pub(&self) -> String { self.start_dir() }
    fn start_dir(&self) -> String { if self.settings.lastdir.is_empty() { std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default() } else { self.settings.lastdir.clone() } }
    fn add_recent(&mut self, p: &str) {
        self.settings.recent.retain(|x| x != p);
        self.settings.recent.insert(0, p.to_string());
        self.settings.recent.truncate(8);
        if let Some(dir) = std::path::Path::new(p).parent() { self.settings.lastdir = dir.to_string_lossy().into(); }
        self.settings.save();
    }
    pub fn open_path(&mut self, p: &str) {
        match rules::load(p) {
            Ok(ch) => {
                self.ch = ch;
                self.st.name_hist.clear(); self.st.contact_name_hist.clear();
                self.path = Some(crate::fsx::save_path(p));          // in a browser: Save downloads it again
                self.dirty = false;
                self.add_recent(p);
                self.recompute();
                if rules::freeze_carry(&mut self.ch, &self.r) { self.recompute(); }          // a career file from before carry-over was recorded
                self.mark_saved();
                self.apply_gear_view();
            }
            Err(e) => self.info(APP_NAME, &format!("Couldn't open {p}:\n{e}")),
        }
    }
    pub(crate) fn save(&mut self) -> bool {
        let Some(p) = self.path.clone() else { return self.save_as(); };
        match rules::save(&self.ch, &p, APP_VERSION) {
            Ok(()) => { self.dirty = false; self.mark_saved(); self.msg(&format!("Saved {p}")); true }
            Err(e) => { self.info(APP_NAME, &format!("Couldn't save {p}:\n{e}")); false }
        }
    }
    /// the folder and file name Save as offers: the current file's (user's request, Dec 2026), or with no file yet the character's
    /// name in the last folder used
    pub(crate) fn save_as_start(&self) -> (String, String) {
        if let Some(p) = self.path.as_ref() {
            let pp = std::path::Path::new(p);
            if let (Some(dir), Some(name)) = (pp.parent(), pp.file_name()) {
                return (dir.to_string_lossy().into(), name.to_string_lossy().into());
            }
        }
        let base = if self.ch["name"].truthy() { self.ch["name"].py() } else { "character".into() }.trim().replace(['/', '\\'], "-");
        (self.start_dir(), format!("{base}.sr6"))
    }
    fn save_as(&mut self) -> bool {
        let (dir, name) = self.save_as_start();
        let Some(mut p) = self.files.as_ref().and_then(|f| f.save(&dir, &name, "Shadowrun 6E character", "sr6")) else { return false; };
        if std::path::Path::new(&p).extension().is_none() { p += ".sr6"; }
        self.path = Some(p.clone());
        self.add_recent(&p);
        self.save()
    }
    fn go(&mut self, next: Next) {
        match next {
            Next::New => { self.st.name_hist.clear(); self.st.contact_name_hist.clear(); self.ch = rules::new_character(); self.path = None; self.dirty = false; self.recompute(); self.mark_saved(); }
            Next::Example => { self.st.name_hist.clear(); self.st.contact_name_hist.clear(); self.ch = rules::example_character(); self.path = None; self.dirty = true; self.recompute(); self.reset_history(); }
            Next::Open => self.pick_file("Shadowrun 6E character", "sr6", |a, p| a.open_path(&p)),
            Next::OpenPath(p) => self.open_path(&p),
            Next::Quit => { self.allow_close = true; self.quit = true; }
            Next::Restart => {
                #[cfg(not(target_arch = "wasm32"))]
                match crate::update::restart() {
                    Ok(()) => { self.allow_close = true; self.quit = true; }
                    Err(e) => self.info(APP_NAME, &format!("Couldn't start the new version ({e}). Close this window and start it again.")),
                }
            }
        }
        self.st.o_sel = None;
        self.st.q_sel = None;
    }
    fn maybe_save_then(&mut self, next: Next) {
        if !self.dirty { self.go(next); return; }
        self.dialogs.push(Dlg::Ask { title: APP_NAME.into(), text: "Save changes to this character?".into(),
            buttons: vec![("Save".into(), Act::SaveThen(next.clone())), ("Discard".into(), Act::DiscardThen(next)), ("Cancel".into(), Act::Nothing)] });
    }

    // ---------------- dialog actions ----------------
    fn act(&mut self, a: Act) {
        match a {
            Act::Nothing => {}
            Act::AcceptSpend => self.accept_current(),
            Act::LockPurchases => self.lock_purchases(),
            Act::ResetGenerator => generate::reset(self),
            Act::BurnEdge => pages::burn_edge(self),
            Act::GoMundane(via_priority) => pages::go_mundane(self, via_priority),
            Act::ChangeType(t) => pages::change_type(self, &t),
            Act::PutBack => { let acc = self.accepted.clone(); self.restore(&acc); self.msg("Change put back: nothing was spent"); }
            Act::RemoveQuality(key, i) => { self.ch[key.as_str()].lm().remove(i); }
            Act::GearRemove { i, with_fitted } => pages::gear_remove_price(self, i, with_fitted),
            Act::FitRow { i, host, split } => pages::fit_row(self, i, host, split),
            Act::BuyFitted { name, host, split } => pages::buy_fitted(self, &name, host, split),
            Act::SaveThen(next) => { if self.save() { self.go(next); } }
            Act::DiscardThen(next) => self.go(next),
            #[cfg(not(target_arch = "wasm32"))]
            Act::UpdateNow(v) => { crate::update::start_install(v.clone()); self.msg(&format!("Downloading version {v}…")); }
            Act::OpenUrl(u) => { let _ = crate::fsx::open_external(&u); }
            Act::Restart => self.maybe_save_then(Next::Restart),
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }

    /// the top dialog (drawn, or handling its event)
    fn show_dialog(&mut self, ui: &mut Ui) {
        let Some(top) = self.dialogs.pop() else { return; };
        let mut keep: Option<Dlg> = None;
        let mut action: Option<Act> = None;
        match top {
            Dlg::Select(mut sel) => {
                let before = self.dialogs.len();
                if classic::select_dialog(self, ui, &mut sel) {
                    // Add & More: stays open, under a dialog the buying opened (the price in career mode, on all / split one)
                    if self.dialogs.len() > before { self.dialogs.insert(before, Dlg::Select(sel)); } else { keep = Some(Dlg::Select(sel)); }
                }
            }
            Dlg::Message { title, text } => {
                ui.title = title.clone();
                ui.para(&text);
                let close = ui.button("OK").clicked();
                if !close { keep = Some(Dlg::Message { title, text }); }
            }
            Dlg::Ask { title, text, buttons } => {
                ui.title = title.clone();
                ui.para(&text);
                ui.horizontal(|ui| { for (label, a) in &buttons { if ui.button(label).clicked() { action = Some(a.clone()); } } });
                if action.is_none() { keep = Some(Dlg::Ask { title, text, buttons }); }
            }
            Dlg::Picker { mut picker, target } => match picker.show(ui) {
                PickerResult::Open => keep = Some(Dlg::Picker { picker, target }),
                PickerResult::Cancel => {}
                PickerResult::Add(names) => pages::picked(self, target, names),
                PickerResult::Custom(k, text) => pages::picked_custom(self, target, k, text),
            },
            Dlg::Price { title, text, label, mut amount, mut none, none_label, then } => {
                let mut done: Option<bool> = None;
                ui.title = title.clone();
                ui.width = 480.0;
                html_label(ui, &text);
                ui.horizontal(|ui| {
                    ui.label(&label);
                    ui.enabled(!none, |ui| { if let Some(v) = ui.spin_w(amount, 0, 999_999_999, false, 150.0) { amount = v; } });
                    ui.label("¥");
                });
                ui.checkbox(&mut none, &none_label);
                ui.horizontal(|ui| { if ui.button("OK").clicked() { done = Some(true); } if ui.button("Cancel").clicked() { done = Some(false); } });
                match done {
                    None => keep = Some(Dlg::Price { title, text, label, amount, none, none_label, then }),
                    Some(false) => {}
                    Some(true) => pages::price_done(self, then, if none { 0 } else { amount }),
                }
            }
            Dlg::Convert { mut to_nuyen } => {
                let (k, nu) = (self.r["career"]["karma"]["available"].clone(), self.r["career"]["nuyen"]["balance"].clone());
                let mut done: Option<bool> = None;
                ui.title = "Work for the Man / Work for the People".into();
                ui.width = 540.0;
                ui.hint("Shadowrun Missions Guide v2.4 p.20: once between adventures you may Work for the Man (trade 1 Karma for 2,000¥) or Work for the \
                         People (trade 2,000¥ for 1 Karma); at most 1 Karma each time. It's a downtime activity, so do it only once between adventures.");
                ui.radio(&mut to_nuyen, true, "Work for the Man: 1 Karma → 2,000¥");
                ui.radio(&mut to_nuyen, false, "Work for the People: 2,000¥ → 1 Karma");
                let ok = if to_nuyen { k >= 1 } else { nu >= WORK_RATE };
                let (k1, n1) = if to_nuyen { (&k - 1, &nu + WORK_RATE) } else { (&k + 1, &nu - WORK_RATE) };
                if ok { ui.label(format!("Karma {} → {} · Nuyen {} → {}", num(&k), num(&k1), money(&nu), money(&n1))); }
                else { ui.colored(if to_nuyen { "Not enough Karma (needs 1)" } else { "Not enough nuyen (needs 2,000¥)" }, BAD_FG, true); }
                ui.horizontal(|ui| {
                    if ui.button_e(ok, "Do it").clicked() { done = Some(true); }
                    if ui.button("Cancel").clicked() { done = Some(false); }
                });
                match done { None => keep = Some(Dlg::Convert { to_nuyen }), Some(false) => {}, Some(true) => pages::convert_done(self, to_nuyen) }
            }
            Dlg::Finish { conv, sure } => match pages::finish_dialog(self, ui, conv, sure) {
                (Some(c), s) => keep = Some(Dlg::Finish { conv: c, sure: s }),
                (None, _) => {}
            },
            Dlg::Deck { mut d } => if let deck::Done::Open = deck::show(self, ui, &mut d) { keep = Some(Dlg::Deck { d }); },
            Dlg::Vehicle { mut d } => if let vehicle::Done::Open = vehicle::show(self, ui, &mut d) { keep = Some(Dlg::Vehicle { d }); },
            Dlg::Venom { i, mut v } => if pages::venom_dialog(self, ui, i, &mut v) { keep = Some(Dlg::Venom { i, v }); },
            Dlg::Contact { mut c } => {
                let mut done: Option<bool> = None;
                let career = self.career();
                ui.title = "Add contact".into();
                ui.width = 600.0;          // room for the name's Random / Undo (user's request, Dec 2026)
                let cha = rules::n(&self.r["attrs"]["Charisma"]["augmented"]).int();
                ui.grid(false, |ui| {
                    ui.label("Name");
                    ui.horizontal(|ui| {
                        text(ui, &mut c["name"], "who they are", 240.0); ui.focus_last();
                        pages::name_buttons(ui, &mut c["name"], &mut self.st.dlg_name_hist, "A random name for the contact");
                    });
                    ui.end_row();
                    ui.label("Role"); combo_edit(ui, "crole", &mut c["role"], &[vec![String::new()], pages::CONTACT_ROLES.iter().map(|x| x.to_string()).collect()].concat(), 300.0); ui.end_row();
                    ui.label("Connection"); int(ui, &mut c["connection"], 1, 12, false); ui.end_row();
                    let lpm = crate::lifepath::is_lp(&self.ch);
                    ui.label("Loyalty"); int(ui, &mut c["loyalty"], 1, 12, false); ui.end_row();
                    if lpm {          // Life Path: the contact's types (Companion p.31)
                        let opts = [vec![String::new()], crate::lifepath::contact_types()].concat();
                        let mut ts: Vec<V> = c["types"].l().to_vec();
                        while ts.len() < 2 { ts.push(V::from("")); }
                        let before = ts.clone();
                        ui.label("Type"); combo(ui, "ct1", &mut ts[0], &opts, 200.0); ui.end_row();
                        ui.label("Second type"); combo(ui, "ct2", &mut ts[1], &opts, 200.0); ui.end_row();
                        if ts != before { c.set("types", V::List(ts.into_iter().filter(|x| x.truthy()).collect())); }
                    }
                });
                if !career && crate::lifepath::is_lp(&self.ch) {
                    ui.hint("Life Path: the modules' contact points pay for contacts of their types; the Contacts page shows what's left and the Karma.");
                } else if !career {          // the creation budget (Core p.67): Charisma x 6 points, neither rating above Charisma
                    let pts = rules::n(&c["connection"]) + rules::n(&c["loyalty"]);
                    let left = &(&self.r["contact_avail"] - &self.r["contact_pts"]) - &pts;
                    ui.label(format!("Points: {} · left after adding: {} of {}", num(&pts), num(&left), num(&self.r["contact_avail"])));
                    if left < 0 { ui.colored("More than the contact points left", WARN_FG, false); }
                    if rules::n(&c["connection"]).int() > cha || rules::n(&c["loyalty"]).int() > cha { ui.colored(format!("Neither rating may be above your Charisma ({cha}) at creation"), WARN_FG, false); }
                } else { ui.hint("Contacts are earned and improved in play: no points are spent."); }
                let ok = c["name"].py().trim().len() > 0 && c["role"].py().trim().len() > 0;
                ui.horizontal(|ui| {
                    if ui.button_e(ok, "Add").tip(if ok { "Add the contact" } else { "Every contact needs a name and a role" }).clicked() { done = Some(true); }
                    if ui.button("Cancel").clicked() { done = Some(false); }
                });
                match done {
                    None => keep = Some(Dlg::Contact { c }),
                    Some(false) => {}
                    Some(true) => {          // the names Random replaced go with the new row, for its Undo
                        let i = self.ch["contacts"].len();
                        self.ch["contacts"].push(c);
                        let h = std::mem::take(&mut self.st.dlg_name_hist);
                        self.st.contact_name_hist.insert(i, h);
                    }
                }
            }
            Dlg::SpecName { skill, opts, mut name } => {
                let mut done: Option<bool> = None;
                ui.title = format!("{skill}: specialization");
                ui.width = 440.0;
                ui.label("Specialization (5 Karma; pick or type one):");
                let mut v = V::from(name.clone());
                if combo_edit(ui, "specname", &mut v, &opts, 320.0) { name = v.py(); }
                ui.tip_last(&pages::spec_box_tip(&skill, &opts, name.trim()));
                ui.horizontal(|ui| {
                    if ui.button_e(!name.trim().is_empty(), "OK").clicked() { done = Some(true); }
                    if ui.button("Cancel").clicked() { done = Some(false); }
                });
                match done {
                    None => keep = Some(Dlg::SpecName { skill, opts, name }),
                    Some(false) => {}
                    Some(true) => { let nm = name.trim().to_string(); self.log_raise("Specialization", &skill, V::from(""), &format!("Specialization: {nm} (Skills page)"), &nm); }
                }
            }
        }
        if let Some(k) = keep { self.dialogs.push(k); }
        if let Some(a) = action { self.act(a); }
    }

    // ---------------- menus ----------------
    pub fn menu(&mut self, m: &str) {
        if !self.dialogs.is_empty() { return; }
        match m {
            "new" => self.maybe_save_then(Next::New),
            "open" => self.maybe_save_then(Next::Open),
            "save" => { self.save(); }
            "saveas" => { self.save_as(); }
            "example" => self.maybe_save_then(Next::Example),
            "pdf" | "html" | "roll20" | "foundry" | "print" | "rules" => pages::export(self, m),
            // Interface menu: show / hide the original interface's career side panel (user's request, Dec 2026; an app setting)
            // the side panel's setting for the current mode: creation (off by default) or play (on by default), each remembered
            "side_panel" => { if self.career() { self.settings.side_hidden = !self.settings.side_hidden; } else { self.settings.side_creation = !self.settings.side_creation; }
                              self.settings.save(); }
            "books" => { let t = crate::books::report(); self.info("Rulebook PDFs", &t); }
            "rebooks" => { crate::books::rescan(); let t = crate::books::report(); self.info("Rulebook PDFs", &t); }
            // Interface menu: experimental features (user's request, Dec 2026): for this run only, off whenever the app starts
            "experimental" => { self.settings.experimental = !self.settings.experimental; }
            "quit" => self.maybe_save_then(Next::Quit),
            "undo" => self.undo(),
            "redo" => self.redo(),
            #[cfg(not(target_arch = "wasm32"))]
            "update_check" => { crate::update::start_check(APP_VERSION, true); self.msg("Checking for updates…"); }
            // Interface menu (user's request, Dec 2026): the Original interface (the page list) or the Classic (Chummer-style) one;
            // classic_toggle switches (older front ends, tests)
            "classic_toggle" | "interface:original" | "interface:classic" => {
                self.classic = match m { "interface:original" => false, "interface:classic" => true, _ => !self.classic };
                self.settings.classic = self.classic;
                self.settings.save();
                self.msg(if self.classic { "Classic interface" } else { "Original interface" });
            }
            "update_toggle" => {
                self.settings.check_updates = !self.settings.check_updates;
                self.settings.save();
                self.msg(if self.settings.check_updates { "The program will check for updates when it starts" } else { "The program won't check for updates when it starts" });
            }
            "about" => {
                let dd = &rules::data().data;
                let t = format!("{APP_NAME}\nVersion {APP_VERSION} (Rust / Tauri with a TypeScript front end)\n\nCharacter creation and career tracking for Shadowrun, Sixth World, using the \
                    same rules and data as the spreadsheet builder.\n\nData: {} gear items, {} qualities, {} spells, {} adept powers, {} complex forms, {} metatypes, \
                    extracted from the rulebook PDFs (Core Rulebook City Editions: Hong Kong and Berlin, and supplements).\n\nCharacter files (.sr6) are plain JSON.\n\n\
                    Vehicles designed from scratch use ShadowrunBAV's rules (bav-core, github.com/reverend0/ShadowrunBAV), \
                    MIT License, Copyright (c) 2026 reverend0.",
                    dd["gear"].len(), dd["qualities"].len(), dd["spells"].len(), dd["powers"].len(), dd["forms"].len(), dd["metatypes"].len());
                self.info(APP_NAME, &t);
            }
            _ => {
                if let Some(k) = m.strip_prefix("ctab:").and_then(|x| x.parse::<usize>().ok()) { classic::go_tab(self, k); }
                else if let Some(p) = m.strip_prefix("recent:") { self.maybe_save_then(Next::OpenPath(p.to_string())); }
                else if let Some(k) = m.strip_prefix("page:").and_then(|x| x.parse::<usize>().ok()) { if self.page_shown(k) { self.page = k; } }
            }
        }
    }

    // ---------------- passes ----------------
    /// the page drawn, with an optional pending event
    pub fn page_pass(&mut self, ev: Option<Ev>) -> Ui {
        let mut ui = Ui::new(0, ev);
        if self.classic { classic::show(self, &mut ui); } else { pages::show(self, &mut ui); }
        ui
    }
    /// the right-hand panel, in career mode only, in the page-list interface (side.rs; user's request, Dec 2026; the classic
    /// interface has its own side panel)
    /// whether the original interface's side panel is shown: in play unless switched off, during creation only if switched on (user's
    /// request, Dec 2026); never the Classic interface's (that has its own)
    pub fn side_shown(&self) -> bool { if self.career() { !self.settings.side_hidden } else { self.settings.side_creation } }
    pub fn side_pass(&mut self, ev: Option<Ev>) -> Option<Ui> {
        if self.classic || !self.side_shown() { return None; }
        let mut ui = Ui::new(SIDE_BASE, ev);
        side::show(self, &mut ui);
        Some(ui)
    }
    pub fn dialog_pass(&mut self, ev: Option<Ev>) -> Option<Ui> {
        if self.dialogs.is_empty() { return None; }
        let mut ui = Ui::new(DLG_BASE, ev);
        self.show_dialog(&mut ui);
        Some(ui)
    }
    /// an edit / click from the window
    pub fn event(&mut self, ev: Ev) {
        let in_side = ev.id() >= SIDE_BASE;
        let in_dialog = (ev.id() >= DLG_BASE && !in_side) || ev.id() == -2;
        let typing = matches!(ev, Ev::Edit(..));
        // career mode: a purchase / Karma spend waiting for its question locks the page: anything but more typing in
        // the same box first asks about it, and is dropped (user's choice, Nov 2026)
        if self.dialogs.is_empty() && !in_dialog && self.spend_pending() && !(typing && self.pending_id == Some(ev.id())) {
            self.changed_at = None;
            self.commit_change();
            if !self.dialogs.is_empty() { self.msg("Confirm or cancel the purchase first"); return; }
        }
        let id = ev.id();
        if !self.dialogs.is_empty() { if in_dialog { self.dialog_pass(Some(ev)); } }
        else if in_side { self.side_pass(Some(ev)); }
        else if !in_dialog { self.page_pass(Some(ev)); }
        self.after_change();
        self.pending_id = if typing { Some(id) } else { None };
        // a click that spends (buy, a button, OK in the price dialog) asks right away; typing waits for the pause
        if !typing && self.dialogs.is_empty() && self.spend_pending() { self.changed_at = None; self.commit_change(); }
    }
    /// career mode: the current change (not yet accepted) spends Karma or nuyen
    fn spend_pending(&self) -> bool {
        if !self.career() || self.changed_at.is_none() || !self.accepted_r["career"]["finished"].truthy() { return false; }
        let ((k0, n0), (k1, n1)) = (Self::spent(&self.accepted_r), Self::spent(&self.r));
        k1 > k0 || n1 > n0
    }
    /// after a change: recompute, then (career mode) check the spending once typing pauses
    /// what the updater has come to (src/update.rs), as a dialog
    #[cfg(not(target_arch = "wasm32"))]
    fn update_news(&mut self) {
        use crate::update::Event;
        let Some(e) = crate::update::take_event() else { return };
        let (title, text, buttons) = match e {
            Event::Available { version, page } => ("Update available".to_string(),
                format!("Version {version} is available (you have {APP_VERSION}).\n\nUpdate now downloads it from GitHub, checks it against the \
                         release's checksums and puts it in place of this program; then restart to use it. Your characters aren't touched."),
                vec![("Update now".to_string(), Act::UpdateNow(version)), ("Release notes".into(), Act::OpenUrl(page)), ("Later".into(), Act::Nothing)]),
            Event::UpToDate => ("Check for updates".into(), format!("You have the newest version ({APP_VERSION})."), vec![("OK".into(), Act::Nothing)]),
            Event::Installed { version } => ("Update installed".into(),
                format!("Version {version} is in place. Restart now to use it (you're asked to save first if there are unsaved changes)."),
                vec![("Restart now".into(), Act::Restart), ("Later".into(), Act::Nothing)]),
            Event::Failed { what, page } => ("Update".into(), what, vec![("Release page".into(), Act::OpenUrl(page)), ("OK".into(), Act::Nothing)]),
        };
        self.msg("");
        self.dialogs.push(Dlg::Ask { title, text, buttons });
    }

    /// Open a file of one kind, then `then(app, path)`. Picking it happens after the current event (a dialog being drawn
    /// is off the dialog stack until then): on the desktop the file dialog opens at once (`after_change`); in a browser
    /// the page shows its file picker and calls back (`web.rs`).
    pub fn pick_file(&mut self, kind: &str, ext: &str, then: impl FnOnce(&mut App, String) + Send + 'static) {
        self.pending_open = Some((kind.to_string(), ext.to_string(), Box::new(then)));
    }
    /// the file was picked (`path`): carry on with what asked for it
    pub fn file_picked(&mut self, path: String) {
        if let Some((_, _, then)) = self.pending_open.take() { then(self, path); }
    }
    pub fn after_change(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((kind, ext, then)) = self.pending_open.take() {
            let dir = self.start_dir();
            let picked = self.files.as_ref().and_then(|f| if ext == "sr6" { f.open(&dir) } else { f.open_kind(&dir, &kind, &ext) });
            if let Some(p) = picked { then(self, p); }
        }
        if self.ch != self.last_ch {
            self.recompute();
            self.dirty = true;
            self.changed_at = Some(Instant::now());
        }
        if let Some(t) = self.clipboard.take() { if let Some(f) = &self.files { f.copy(&t); } }
    }

    /// everything the window shows, as JSON for the front end
    /// a page listed in the navigation / Go menu (the Generate page always, last: out of experimental since Dec 2026, user's request),
    /// not Magic & Resonance for a Mundane
    pub fn page_shown(&self, k: usize) -> bool {
        let mt = self.ch["magic_type"].s();
        NAV_ORDER.contains(&k) && !(k == MAGIC_PAGE && mt == "Mundane") && !(k == TRANSHUMAN_PAGE && !(mt.is_empty() || mt == "Mundane"))
            && !(k == LIFEPATH_PAGE && !crate::lifepath::is_lp(&self.ch))
            || k == GENERATE_PAGE
    }
    /// the creation methods offered (Life Path was experimental until Jan 2027)
    pub fn methods(&self) -> Vec<String> {
        rules::METHODS.iter().map(|m| m.to_string()).collect()          // Life Path out of experimental (user's request, Jan 2027)
    }
    pub fn view(&mut self) -> serde_json::Value {
        if (self.page == MAGIC_PAGE || self.page == TRANSHUMAN_PAGE || self.page == LIFEPATH_PAGE || self.page == GENERATE_PAGE) && !self.page_shown(self.page) { self.page = 0; }          // became Mundane (or opened one) there
        use serde_json::json;
        #[cfg(not(target_arch = "wasm32"))]
        self.update_news();
        let mut page = self.page_pass(None);
        if self.ch != self.last_ch { self.after_change(); page = self.page_pass(None); }          // a page that filled in a default
        let mut dlg = self.dialog_pass(None);
        let mut side = self.side_pass(None);
        let (mut table, mut index) = (vec![], std::collections::HashMap::new());
        ui::intern_opts(&mut page.blocks, &mut table, &mut index);
        if let Some(sd) = &mut side { ui::intern_opts(&mut sd.blocks, &mut table, &mut index); }
        if let Some(d) = &mut dlg { ui::intern_opts(&mut d.blocks, &mut table, &mut index); }
        let title = format!("{}{} — {APP_NAME} {APP_VERSION}", self.path.as_ref().map(|p| std::path::Path::new(p).file_name().unwrap().to_string_lossy().to_string()).unwrap_or("Untitled".into()),
                            if self.dirty { " *" } else { "" });
        let r = &self.r;
        let legal = r["legal"].truthy();
        let status = if legal { if r["career"]["finished"].truthy() { "In play" } else { "Legal" } } else { "Not legal yet" };
        let (k, nu) = if r["career"]["finished"].truthy() { (r["career"]["karma"]["available"].clone(), r["career"]["nuyen"]["balance"].clone()) }
                      else { (r["karma"]["remaining"].clone(), r["nuyen"]["remaining"].clone()) };
        let mut right = vec![format!("Karma {}", num(&k)), format!("Nuyen {}", money(&nu)), format!("Essence {}", ess(&r["essence"]))];
        if self.ch["method"].s() == "Point Buy" { right.push(format!("CP {}/100", num(&r["cp_total"]))); }
        let dash = |v: &V| if v.truthy() { v.py() } else { rules::DASH.to_string() };
        let name = format!("{}  ·  {}  ·  {}", if self.ch["name"].truthy() { self.ch["name"].py() } else { "Unnamed runner".into() }, dash(&self.ch["metatype"]), dash(&self.ch["magic_type"]));
        let nav: Vec<serde_json::Value> = NAV_ORDER.iter().copied().chain([GENERATE_PAGE]).filter(|&i| self.page_shown(i)).map(|i| json!({"text": PAGES[i], "p": i, "bad": pages::issues(i, r)})).collect();
        let status_msg = match self.status_at { Some(t) if t.elapsed() < Duration::from_secs(5) => self.status_msg.clone(), _ => String::new() };
        let mut cside = if self.classic { Some(classic::side(self)) } else { None };
        if let Some(sd) = &mut cside { ui::intern_opts(&mut sd.blocks, &mut table, &mut index); }
        let classic = if self.classic { classic::view_extra(self, cside.as_ref().map(|s| &s.blocks)) } else { serde_json::Value::Null };
        json!({
            "classic": classic,
            "title": title, "name": name, "right": right, "legal": legal, "status": status, "msg": status_msg,
            "nav": nav, "page": self.page, "blocks": page.blocks, "list": page.lists[0],
            "side": side.as_ref().map(|sd| json!(sd.blocks)),
            "dialog": dlg.as_ref().map(|d| json!({"title": d.title, "width": d.width, "blocks": d.blocks, "list": d.lists[1]})),
            "opts": table.iter().map(|o| o.as_ref().clone()).collect::<Vec<_>>(),
            "recent": self.settings.recent, "canUndo": self.can_undo(), "sideShown": self.side_shown(), "checkUpdates": self.settings.check_updates, "canRedo": self.can_redo(), "experimental": self.settings.experimental,
            "pending": self.pending(), "commitMs": COMMIT_DELAY.as_millis() as u64,
        })
    }
}
