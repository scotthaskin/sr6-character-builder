//! Small helpers shared by the pages (counterpart of apps/python-qt/sr6/widgets.py): number formats, A-Z order,
//! widgets bound to a character value, the searchable picker and the detail texts.
use super::ui::*;
use crate::rules::n;
use crate::value::*;
use std::rc::Rc;

pub use super::ui::{BAD_BG, BAD_FG, OK_BG, OK_FG, WARN_FG};

pub fn money(v: &V) -> String { if v.is_num() { format!("{}¥", fmt_fixed(v.num(), 0, true)) } else { v.py() } }
pub fn num(v: &V) -> String { num_p(v, None) }
pub fn num_p(v: &V, places: Option<usize>) -> String {
    match v {
        V::None => String::new(),
        V::Str(s) if s.is_empty() => String::new(),
        V::Float(x) => {
            let strip = |mut s: String| { if s.contains('.') { while s.ends_with('0') { s.pop(); } if s.ends_with('.') { s.pop(); } } s };
            if let Some(p) = places { return strip(fmt_fixed(*x, p, false)); }
            if x.is_finite() && *x == x.floor() { return (*x as i64).to_string(); }
            strip(fmt_fixed(*x, 5, false))
        }
        _ => v.py(),
    }
}
pub fn ess(v: &V) -> String {
    if v.blank() { return String::new(); }
    if vround(v, 2) == vround(v, 5) { return fmt_fixed(v.num(), 2, false); }
    let mut s = fmt_fixed(v.num(), 5, false);
    while s.ends_with('0') { s.pop(); }
    s
}
pub fn ival(v: &V) -> i64 { n(v).int() }

pub const X: &str = "×";          // remove button (in every font, unlike ✕)

/// A text field bound to a value (string); returns true when edited
pub fn text(ui: &mut Ui, v: &mut V, hint_text: &str, width: f32) -> bool {
    let mut s = if v.is_none() { String::new() } else { v.py() };
    if ui.text_s(&mut s, hint_text, width) { *v = V::Str(s); true } else { false }
}
/// A date field bound to a value (YYYY-MM-DD text; older free-text dates stay a text field); returns true when edited
pub fn date(ui: &mut Ui, v: &mut V) -> bool {
    let hit = text(ui, v, "", 130.0);
    ui.date_last();
    hit
}
/// An integer box bound to a value. Returns true when edited.
pub fn int(ui: &mut Ui, v: &mut V, lo: i64, hi: i64, blank_zero: bool) -> bool {
    let x = ival(v);
    if let Some(nv) = ui.spin_w(x, lo.min(x), hi.max(x), blank_zero, 84.0) { *v = V::Int(nv); true } else { false }
}
/// An integer box that only reports the new value (career mode: the value isn't stored, the change is logged)
pub fn int_value(ui: &mut Ui, cur: i64, lo: i64, hi: i64, tip: &str) -> Option<i64> { int_value_b(ui, cur, lo, hi, tip, false) }
pub fn int_value_b(ui: &mut Ui, cur: i64, lo: i64, hi: i64, tip: &str, blank_zero: bool) -> Option<i64> {
    let r = ui.spin_w(cur, lo, hi.max(lo), blank_zero, 84.0);
    if !tip.is_empty() { ui.tip_last(tip); }
    r
}
/// hover text for the cell just added
pub fn set_tip(ui: &mut Ui, tip: &str) { ui.tip_last(tip); }
pub fn check(ui: &mut Ui, v: &mut V, label: &str) -> bool {
    let mut b = v.truthy();
    if ui.checkbox(&mut b, label) { *v = V::Bool(b); true } else { false }
}

/// Natural A-Z order ("Street (2 LP)" before "Street (10 LP)"); lists made only of entries from one of `book_orders`
/// keep that order. A blank entry stays first.
pub fn az(items: &[String], book_orders: &[Vec<String>]) -> Vec<String> {
    let mut seen = vec![];
    for x in items { if !seen.contains(x) { seen.push(x.clone()); } }
    let (blank, mut rest): (Vec<String>, Vec<String>) = seen.into_iter().partition(|x| x.is_empty());
    for order in book_orders {
        if !rest.is_empty() && rest.iter().all(|x| order.contains(x)) {
            rest.sort_by_key(|x| order.iter().position(|y| y == x).unwrap_or(0));
            return blank.into_iter().chain(rest).collect();
        }
    }
    rest.sort_by_key(|s| nat_key(s));
    blank.into_iter().chain(rest).collect()
}

/// Natural A-Z sort key: case-insensitive, numbers by value ("Street (2 LP)" before "Street (10 LP)")
pub fn nat_key(s: &str) -> Vec<(i32, i64, String)> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"(\d+)").unwrap());
    let lower = s.to_lowercase();
    let mut parts: Vec<(i32, i64, String)> = vec![];
    let mut pos = 0;
    for m in re.find_iter(&lower) {
        if m.start() > pos { parts.push((1, 0, lower[pos..m.start()].to_string())); }
        parts.push((0, m.as_str().parse().unwrap_or(0), String::new()));
        pos = m.end();
    }
    if pos < lower.len() { parts.push((1, 0, lower[pos..].to_string())); }
    parts
}

/// A dropdown bound to a value; returns true when changed
pub fn combo(ui: &mut Ui, _id: impl std::hash::Hash, v: &mut V, items: &[String], width: f32) -> bool {
    let cur = if v.is_none() { String::new() } else { v.py() };
    if let Some(x) = ui.dropdown(&cur, Rc::new(items.to_vec()), width, false) { *v = V::Str(x); true } else { false }
}
/// A dropdown that also takes typed text (e.g. specializations, lifestyles)
pub fn combo_edit(ui: &mut Ui, _id: impl std::hash::Hash, v: &mut V, items: &[String], width: f32) -> bool {
    let cur = if v.is_none() { String::new() } else { v.py() };
    if let Some(x) = ui.dropdown(&cur, Rc::new(items.to_vec()), width, true) { *v = V::Str(x); true } else { false }
}
pub fn strs(xs: &[&str]) -> Vec<String> { xs.iter().map(|s| s.to_string()).collect() }

/// State of the searchable picker (qualities, spells, powers, forms): rows, (header, key) columns, chosen names
pub struct Picker {
    pub title: String,
    pub rows: Vec<V>,
    pub columns: Vec<(String, String)>,
    pub multi: bool,
    pub search: String,
    pub selected: Vec<usize>,
    pub detail: fn(&V) -> String,
    /// sorted by this column (header click), descending when true
    pub sort: Option<(usize, bool)>,
    /// free-form entry (user's request, Dec 2026): one button per label, adding the search text as typed ("as a language", …)
    pub custom: Vec<String>,
    /// a switch between kinds of row (user's request, Dec 2026: knowledge skills / languages): the column it filters on, the choices
    /// (the first, "All", shows every row) and the one chosen
    pub filter: Option<(String, Vec<String>, usize)>,
    /// rows that give something first (user's request, Dec 2026: life modules by an attribute or skill): the row key holding a dict
    /// name -> how much, the choices (the first, "Any", sorts nothing) and the one chosen
    pub by: Option<(String, Vec<String>, usize)>,
    /// rows that can't be picked ("_why") left out of the list (user's request, Dec 2026: a button in the quality picker)
    pub hide_bad: bool,
    /// column widths in pixels (empty = the first 300, the others 110)
    pub widths: Vec<f32>,
}

/// Sort key for a list cell: numbers (also "1,250¥", "12.5") by value before text, text in natural A-Z order
pub fn sort_key(v: &V) -> (u8, f64, Vec<(i32, i64, String)>) {
    if v.is_num() { return (0, v.num(), vec![]); }
    let t = v.py();
    let clean: String = t.chars().filter(|c| !matches!(c, ',' | '¥' | ' ')).collect();
    match clean.parse::<f64>() { Ok(x) if !clean.is_empty() => (0, x, vec![]), _ => (1, 0.0, nat_key(&t)) }
}
/// a header label with the sort direction shown
pub fn sort_label(h: &str, k: usize, sort: Option<(usize, bool)>) -> String {
    match sort { Some((c, desc)) if c == k => format!("{h} {}", if desc { "▼" } else { "▲" }), _ => h.to_string() }
}
/// click on header k: sort by it, or reverse when it's already the sort column
pub fn sort_click(sort: &mut Option<(usize, bool)>, k: usize) { *sort = match *sort { Some((c, d)) if c == k => Some((c, !d)), _ => Some((k, false)) }; }
pub enum PickerResult { Open, Cancel, Add(Vec<String>), Custom(usize, String) }

impl Picker {
    pub fn show(&mut self, ui: &mut Ui) -> PickerResult {
        let mut res = PickerResult::Open;
        ui.title = self.title.clone();
        ui.width = 940.0;
        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.text_s(&mut self.search, "Type part of a name, category or book…", 520.0);
            ui.focus_last();
        });
        if let Some((_, opts, cur)) = &mut self.filter {
            let mut pick = None;
            ui.horizontal(|ui| {
                ui.label("Show:");
                for (k, o) in opts.iter().enumerate() { let mut on = *cur == k; if ui.radio(&mut on, true, o) { pick = Some(k); } }
            });
            if let Some(k) = pick { *cur = k; self.selected.clear(); }
        }
        if let Some((_, opts, cur)) = &mut self.by {
            ui.horizontal(|ui| {
                ui.label("Modules that give:");
                if let Some(v) = ui.dropdown(&opts[*cur], std::rc::Rc::new(opts.clone()), 220.0, false) { if let Some(k) = opts.iter().position(|o| *o == v) { *cur = k; } }
                ui.hint("they come first, the most first; the rest follow");
            });
        }
        let flt = self.filter.as_ref().filter(|f| f.2 > 0).map(|f| (f.0.clone(), f.1[f.2].clone()));
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(String::from).collect();
        let mut shown: Vec<usize> = (0..self.rows.len()).filter(|&i| {
            if let Some((col, val)) = &flt { if self.rows[i][col.as_str()].py() != *val { return false; } }
            let hay: String = self.columns.iter().map(|(_, k)| self.rows[i][k.as_str()].py().to_lowercase()).collect::<Vec<_>>().join(" ");
            words.iter().all(|w| hay.contains(w))
        }).collect();
        if let Some((c, desc)) = self.sort {          // header click: by that column (numbers by value), stable
            let key = &self.columns[c].1;
            shown.sort_by(|&a, &b| {
                let o = sort_key(&self.rows[a][key.as_str()]).partial_cmp(&sort_key(&self.rows[b][key.as_str()])).unwrap_or(std::cmp::Ordering::Equal);
                if desc { o.reverse() } else { o }
            });
        }
        let mut giving = None;
        if let Some((key, opts, cur)) = &self.by {
            if *cur > 0 {
                let what = &opts[*cur];
                let amt = |i: usize| -> f64 { let v = &self.rows[i][key.as_str()][what.as_str()]; if v.is_num() { v.num() } else { -1.0 } };
                shown.sort_by(|&a, &b| amt(b).partial_cmp(&amt(a)).unwrap_or(std::cmp::Ordering::Equal));          // stable: the order within stays
                giving = Some((shown.iter().filter(|&&i| amt(i) >= 0.0).count(), what.clone()));
            }
        }
        let n_bad = shown.iter().filter(|&&i| self.rows[i]["_why"].is_str()).count();
        if self.hide_bad { shown.retain(|&i| !self.rows[i]["_why"].is_str()); }
        let count = match giving { Some((k, w)) => format!("{} shown, {k} give {w}", shown.len()), None => format!("{} shown", shown.len()) };
        let mut flip = false;
        ui.horizontal(|ui| {
            ui.label(if n_bad > 0 && !self.hide_bad { format!("{count}; {n_bad} in red can't be taken now (hover one for why)") }
                     else if n_bad > 0 { format!("{count}; {n_bad} that can't be taken now hidden") } else { count });
            if n_bad > 0 || self.hide_bad {
                flip = ui.button(if self.hide_bad { "Show the ones you can't take" } else { "Hide the ones you can't take" })
                    .tip(if self.hide_bad { "List the rows you can't pick now as well, in red with the reason as hover text" } else { "Leave the red rows (the ones you can't pick now) out of the list" }).clicked();
            }
        });
        if flip { self.hide_bad = !self.hide_bad; self.selected.retain(|&i| !self.rows[i]["_why"].is_str()); }
        let widths: Vec<f32> = self.columns.iter().enumerate().map(|(k, _)| self.widths.get(k).copied().unwrap_or(if k == 0 { 300.0 } else { 110.0 })).collect();
        // a row with "_why" can't be picked (user's request, Dec 2026: qualities the character can't take): red, its hover the reason
        let why = |i: usize| -> String { let w = &self.rows[i]["_why"]; if w.is_str() { w.py() } else { String::new() } };
        let rows: Vec<Row> = shown.iter().map(|&i| Row {
            cols: self.columns.iter().map(|(_, k)| { let v = &self.rows[i][k.as_str()]; if v.is_str() { v.py() } else { num(v) } }).collect(),
            selected: self.selected.contains(&i), bad: !why(i).is_empty(),
            tip: if why(i).is_empty() { self.rows[i]["_tip"].py() } else { why(i) }, ..Default::default() }).collect();          // "_tip": a row's own hover
        let hit = ui.list(1, rows, &widths, 340.0, 900.0);
        ui.text_last(&self.columns.iter().enumerate().map(|(k, (h, _))| sort_label(h, k, self.sort)).collect::<Vec<_>>().join("\t"));          // column headers (click to sort)
        if let Some(ListHit::Header(k)) = hit { if k < self.columns.len() { sort_click(&mut self.sort, k); } }
        if let Some(ListHit::Row(k, ctrl, dbl)) = hit {
            if let Some(&i) = shown.get(k) {
                if !why(i).is_empty() {}          // can't be picked
                else if dbl { self.selected = vec![i]; res = PickerResult::Add(vec![self.rows[i]["name"].py()]); }
                else if self.multi && ctrl { if self.selected.contains(&i) { self.selected.retain(|x| *x != i); } else { self.selected.push(i); } }
                else { self.selected = vec![i]; }
            }
        }
        if let Some(&i) = self.selected.last() { html_label(ui, &(self.detail)(&self.rows[i])); }
        ui.horizontal(|ui| {
            if ui.button_e(!self.selected.is_empty(), "Add").clicked() {
                let mut s = self.selected.clone(); s.sort();
                res = PickerResult::Add(s.iter().map(|&i| self.rows[i]["name"].py()).collect());
            }
            if ui.button("Cancel").clicked() { res = PickerResult::Cancel; }
            if self.multi { ui.muted("Ctrl-click to pick several."); }
        });
        if !self.custom.is_empty() {          // not in the list: add what was typed in the search box
            let typed = self.search.trim().to_string();
            ui.horizontal(|ui| {
                ui.label("Not in the list?");
                for (k, label) in self.custom.iter().enumerate() {
                    let t = if typed.is_empty() { format!("Add what you type {label}") } else { format!("Add \u{201c}{typed}\u{201d} {label}") };
                    if ui.button_e(!typed.is_empty(), &t).tip("Type the name in the search box above").clicked() { res = PickerResult::Custom(k, typed.clone()); }
                }
            });
        }
        res
    }
}
/// set the width of the cell just added
pub fn set_w(ui: &mut Ui, w: f32) { ui.w_last(w); }

/// The detail texts (<h3>, <p>, <b>, <i>); the front end keeps only those tags
pub fn html_label(ui: &mut Ui, html: &str) { if !html.trim().is_empty() { ui.rich(html, 0.0); } }
