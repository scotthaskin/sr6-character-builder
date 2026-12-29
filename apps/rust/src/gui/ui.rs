//! Immediate-mode page builder. The pages are plain functions that call `ui.label(..)`, `ui.int(..)`, `ui.button(..)`
//! and so on; each call adds a cell to a tree of blocks (side-by-side columns) > panels (framed groups) > lines / grid
//! rows > cells, which goes to the TypeScript front end (web/src/main.ts) as JSON and is drawn there as HTML. Every
//! input cell gets a running id; when the front end reports an edit or click, the page function runs once more with
//! that event pending, and the widget with the matching id applies it and returns true, exactly where the page code
//! expects it.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::rc::Rc;

pub const K_TEXT: i32 = 0;
pub const K_EDIT: i32 = 1;
pub const K_MULTI: i32 = 2;
pub const K_SPIN: i32 = 3;
pub const K_COMBO: i32 = 4;
pub const K_CHECK: i32 = 5;
pub const K_BUTTON: i32 = 6;
pub const K_SELECT: i32 = 7;
pub const K_SPACE: i32 = 8;
pub const K_SEP: i32 = 9;
pub const K_LIST: i32 = 10;
pub const K_RICH: i32 = 11;
pub const K_RADIO: i32 = 12;
pub const K_HTML: i32 = 13;

pub const FG: u32 = 0xff1a1a1a;
pub const OK_BG: u32 = 0xffd5f0dc;
pub const OK_FG: u32 = 0xff1e5b2c;
pub const BAD_BG: u32 = 0xfff8d0d0;
pub const BAD_FG: u32 = 0xff8a0010;
pub const WARN_FG: u32 = 0xff9a5b00;
pub const MUTED: u32 = 0xff808080;
pub const HINT: u32 = 0xff6e6e6e;
pub const SHEET_RED: u32 = 0xffa5281b;

/// An event from the window: the id of the cell that drew the widget (JSON: {"t": "Edit", "a": [id, "text"]})
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "t", content = "a")]
pub enum Ev { Edit(i32, String), Click(i32), Dbl(i32), List(i32, i32, bool), ListDbl(i32, i32), /// a right click on a list row (the classic interface's context menus)
    ListMenu(i32, i32) }
impl Ev {
    pub fn id(&self) -> i32 { match self { Ev::Edit(i, _) | Ev::Click(i) | Ev::Dbl(i) => *i, Ev::List(l, _, _) | Ev::ListDbl(l, _) | Ev::ListMenu(l, _) => -1 - *l } }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Cell {
    pub kind: i32,
    pub id: i32,
    pub text: String,
    pub rich: String,
    pub value: String,
    pub num: i64,
    pub lo: i64,
    pub hi: i64,
    pub on: bool,
    pub enabled: bool,
    pub tip: String,
    pub w: f32,
    pub fg: u32,
    pub bg: u32,
    pub bold: bool,
    pub italic: bool,
    pub size: f32,
    pub wrap: bool,
    pub sym: bool,
    /// a text field holding a date: the front end shows a date control (when the value is blank or YYYY-MM-DD)
    pub date: bool,
    #[serde(skip)]
    pub opts: Rc<Vec<String>>,
    /// index of `opts` in the view's option table (-1: none)
    pub oi: i32,
    pub cols: Vec<f32>,
    /// grid column (cells drawn together share one)
    pub gcol: i32,
    /// the front end scrolls this cell into view (e.g. gear just bought)
    pub reveal: bool,
}
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Item { pub stripe: bool, pub cells: Vec<Cell>, /// grid number (0: a plain line); rows of one grid line up
    pub grid: i32, /// a data table (striped grid: drawn with cell lines and a header row) rather than a label / value form
    pub table: bool, /// the row's status is bad: the front end shades the whole row red
    pub bad: bool, /// a table drawn on its side: each column becomes a row (header, then the value; the classic interface's detail pane)
    pub vert: bool }
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Panel { pub title: String, pub framed: bool, pub items: Vec<Item>, #[serde(skip)] open: bool, /// a context menu: drawn where the mouse was right-clicked
    pub popup: bool }
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Col { pub panels: Vec<Panel>, pub stretch: bool }
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Block { pub cols: Vec<Col>, #[serde(skip)] flow: bool }
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Row { pub mark: String, pub cols: Vec<String>, pub level: i32, pub selected: bool, pub bold: bool, pub italic: bool, pub tip: String,
    /// can't be chosen: shown in red, the tip says why
    pub bad: bool }

/// what was clicked in a list
#[derive(Clone, Debug, PartialEq)]
pub enum ListHit { Row(usize, bool, bool), Header(usize), /// right click on a row
    Menu(usize) }

struct GridState { new_row: bool, rows: usize, striped: bool, col: i32, id: i32 }

/// Rough text width for laying out grid columns (the window's default font is 13px)
pub fn text_w(t: &str, bold: bool, size: f32) -> f32 {
    let longest = t.lines().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    longest * size * if bold { 0.64 } else { 0.6 } + 6.0
}

/// What a widget call returns: whether it was clicked / changed in this pass; `.tip()` sets the hover text
pub struct Resp<'u> { ui: &'u mut Ui, hit: bool, dbl: bool }
impl<'u> Resp<'u> {
    pub fn tip(self, t: &str) -> Self { if let Some(c) = self.ui.last_cell() { c.tip = t.to_string(); } self }
    pub fn reveal(self, on: bool) -> Self { if on { if let Some(c) = self.ui.last_cell() { c.reveal = true; } } self }
    pub fn clicked(&self) -> bool { self.hit }
    pub fn changed(&self) -> bool { self.hit }
    pub fn double_clicked(&self) -> bool { self.dbl }
}

pub struct Ui {
    pub ev: Option<Ev>,
    /// a drawing pass (no event to handle): what the window will show
    pub drawing: bool,
    pub blocks: Vec<Block>,
    next: i32,
    enabled: bool,
    in_side: bool,
    in_group: bool,
    line: usize,
    line_new: bool,
    grid: Option<GridState>,
    grids: i32,
    pub lists: [Vec<Row>; 2],
    /// dialog title / width (dialog builders)
    pub title: String,
    pub width: f32,
    /// tables drawn now are shown on their side (Item.vert)
    pub vert: bool,
}

impl Ui {
    pub fn new(first_id: i32, ev: Option<Ev>) -> Ui {
        Ui { drawing: ev.is_none(), ev, blocks: vec![], next: first_id, enabled: true, in_side: false, in_group: false, line: 0, line_new: false, grid: None, grids: 0,
             lists: [vec![], vec![]], title: String::new(), width: 560.0, vert: false }
    }
    fn id(&mut self) -> i32 { self.next += 1; self.next }
    pub fn next_id(&self) -> i32 { self.next }
    fn take(&mut self, id: i32) -> Option<Ev> { if self.ev.as_ref().map(|e| e.id()) == Some(id) { self.ev.take() } else { None } }

    fn panel(&mut self) -> &mut Panel {
        if !self.in_side && !self.in_group {
            if !self.blocks.last().map_or(false, |b| b.flow) {
                self.blocks.push(Block { cols: vec![Col { panels: vec![Panel { open: true, ..Default::default() }], stretch: true }], flow: true });
            }
            return self.blocks.last_mut().unwrap().cols[0].panels.last_mut().unwrap();
        }
        let in_group = self.in_group;
        let b = self.blocks.last_mut().unwrap();
        if b.cols.is_empty() { b.cols.push(Col::default()); }
        let col = b.cols.last_mut().unwrap();
        if in_group { return col.panels.last_mut().unwrap(); }
        if !col.panels.last().map_or(false, |p| !p.framed && p.open) { col.panels.push(Panel { open: true, ..Default::default() }); }
        col.panels.last_mut().unwrap()
    }
    fn last_cell(&mut self) -> Option<&mut Cell> {
        let p = self.panel();
        p.items.last_mut().and_then(|i| i.cells.last_mut())
    }
    fn push(&mut self, mut c: Cell) {
        c.enabled = c.enabled && self.enabled;
        if c.fg == 0 { c.fg = FG; }
        if c.size == 0.0 { c.size = 13.0; }
        let (in_line, new_line) = (self.line > 0, self.line_new);
        let mut new_row = false;
        let mut stripe = false;
        let mut gid = 0;
        let mut table = false;
        if let Some(g) = &mut self.grid {
            c.gcol = g.col;
            gid = g.id;
            table = g.striped;
            if self.line == 0 { g.col += 1; }
            if g.new_row { new_row = true; g.new_row = false; stripe = g.striped && g.rows % 2 == 1; }
        }
        let grid = self.grid.is_some();
        let vert = self.vert;
        self.line_new = false;
        let p = self.panel();
        if grid { if new_row || p.items.is_empty() { p.items.push(Item { stripe, cells: vec![], grid: gid, table, bad: false, vert }); } }
        else if !in_line || new_line || p.items.is_empty() { p.items.push(Item::default()); }
        p.items.last_mut().unwrap().cells.push(c);
    }

    // ---------------- containers ----------------
    /// widgets side by side
    pub fn horizontal<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R {
        if self.line == 0 && self.grid.is_none() { self.line_new = true; }
        self.line += 1;
        let r = f(self);
        self.line -= 1;
        if self.line == 0 { if let Some(g) = &mut self.grid { g.col += 1; } }
        r
    }
    /// a table: cells go in rows (end_row), the columns line up
    pub fn grid(&mut self, striped: bool, f: impl FnOnce(&mut Ui)) {
        self.grids += 1;
        self.grid = Some(GridState { new_row: true, rows: 0, striped, col: 0, id: self.grids });
        f(self);
        self.grid = None;
    }
    /// Shade the current grid row red (its status is bad); call before end_row
    pub fn bad_row(&mut self) {
        if self.grid.is_none() { return; }
        if let Some(i) = self.panel().items.last_mut() { i.bad = true; }
    }
    pub fn end_row(&mut self) {
        if let Some(g) = &mut self.grid { if !g.new_row { g.rows += 1; } else { g.rows += 1; } g.new_row = true; g.col = 0; }
    }
    pub fn enabled<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
        let was = self.enabled;
        self.enabled = was && on;
        let r = f(self);
        self.enabled = was;
        r
    }
    /// a framed group (panel); side by side with others inside `side`
    pub fn group(&mut self, f: impl FnOnce(&mut Ui)) { self.group_t("", f) }
    /// a context menu (buttons, one per line): the front end shows it where the mouse was right-clicked
    pub fn popup(&mut self, f: impl FnOnce(&mut Ui)) {
        self.group_t("", f);
        if let Some(p) = self.blocks.last_mut().and_then(|b| b.cols.last_mut()).and_then(|c| c.panels.last_mut()) { p.popup = true; }
    }
    pub fn group_t(&mut self, title: &str, f: impl FnOnce(&mut Ui)) {
        if self.in_group { f(self); return; }
        // a group on its own takes the page width (so stacked groups line up); side by side they size to their content
        if !self.in_side { self.blocks.push(Block { cols: vec![Col { panels: vec![], stretch: true }], flow: false }); }
        let b = self.blocks.last_mut().unwrap();
        if b.cols.is_empty() { b.cols.push(Col::default()); }
        b.cols.last_mut().unwrap().panels.push(Panel { title: title.into(), framed: true, open: true, items: vec![], popup: false });
        self.in_group = true;
        f(self);
        self.in_group = false;
        if let Some(p) = self.blocks.last_mut().unwrap().cols.last_mut().unwrap().panels.last_mut() { p.open = false; }
    }
    /// columns side by side: call `col` inside for each column
    pub fn side(&mut self, f: impl FnOnce(&mut Ui)) {
        if self.in_side || self.in_group { f(self); return; }
        self.blocks.push(Block { cols: vec![], flow: false });
        self.in_side = true;
        f(self);
        self.in_side = false;
    }
    pub fn col(&mut self, f: impl FnOnce(&mut Ui)) { self.col_s(false, f) }
    pub fn col_s(&mut self, stretch: bool, f: impl FnOnce(&mut Ui)) {
        if !self.in_side || self.in_group { f(self); return; }
        self.blocks.last_mut().unwrap().cols.push(Col { panels: vec![], stretch });
        f(self);
    }

    // ---------------- text ----------------
    fn text_cell(&mut self, t: &str, fg: u32, bg: u32, bold: bool, italic: bool, size: f32, wrap: bool) {
        let w = if wrap && self.grid.is_none() { 0.0 } else { text_w(t, bold, size).min(560.0) + if bg != 0 { 12.0 } else { 0.0 } };
        self.push(Cell { kind: K_TEXT, text: t.into(), fg, bg, bold, italic, size, wrap: wrap && self.grid.is_none(), w, enabled: true, ..Default::default() });
    }
    pub fn label(&mut self, t: impl AsRef<str>) -> Resp<'_> { self.text_cell(t.as_ref(), FG, 0, false, false, 13.0, false); Resp { ui: self, hit: false, dbl: false } }
    pub fn strong(&mut self, t: impl AsRef<str>) -> Resp<'_> { self.text_cell(t.as_ref(), FG, 0, true, false, 13.0, false); Resp { ui: self, hit: false, dbl: false } }
    pub fn italic(&mut self, t: impl AsRef<str>) { self.text_cell(t.as_ref(), FG, 0, false, true, 13.0, false); }
    pub fn colored(&mut self, t: impl AsRef<str>, fg: u32, bold: bool) { self.text_cell(t.as_ref(), fg, 0, bold, false, 13.0, false); }
    pub fn sized(&mut self, t: impl AsRef<str>, size: f32, fg: u32, bold: bool) { self.text_cell(t.as_ref(), fg, 0, bold, false, size, false); }
    /// a wrapping paragraph (full width)
    pub fn para(&mut self, t: impl AsRef<str>) { self.text_cell(t.as_ref(), FG, 0, false, false, 13.0, true); }
    pub fn para_c(&mut self, t: impl AsRef<str>, fg: u32, bold: bool, italic: bool) { self.text_cell(t.as_ref(), fg, 0, bold, italic, 13.0, true); }
    pub fn hint(&mut self, t: impl AsRef<str>) { self.text_cell(t.as_ref(), HINT, 0, false, true, 13.0, true); }
    pub fn muted(&mut self, t: impl AsRef<str>) { self.text_cell(t.as_ref(), MUTED, 0, false, true, 13.0, false); }
    pub fn heading(&mut self, t: impl AsRef<str>) { self.text_cell(t.as_ref(), FG, 0, true, false, 20.0, false); }
    /// Status text: green when OK, red otherwise, plain for "" / "—"
    pub fn status(&mut self, t: &str) {
        if t.is_empty() || t == crate::rules::DASH { self.label(t); return; }
        let (bg, fg) = if t.starts_with("OK") { (OK_BG, OK_FG) } else { (BAD_BG, BAD_FG) };
        self.text_cell(t, fg, bg, true, false, 13.0, false);
        if let Some(c) = self.last_cell() { c.tip = t.into(); }
    }
    pub fn banner(&mut self, t: &str, fg: u32, bg: u32, size: f32) {
        self.push(Cell { kind: K_TEXT, text: t.into(), fg, bg, bold: true, size, w: 0.0, enabled: true, ..Default::default() });
    }
    /// a little HTML (h3, p, b, i: the front end keeps only those)
    pub fn rich(&mut self, html: &str, w: f32) { self.push(Cell { kind: K_RICH, rich: html.into(), w, enabled: true, ..Default::default() }); }
    /// a whole HTML document shown in a frame (the character sheet)
    pub fn html(&mut self, html: &str) { self.push(Cell { kind: K_HTML, rich: html.into(), w: 0.0, enabled: true, ..Default::default() }); }
    /// symbols (boxes etc.) in the embedded symbol font
    pub fn symbols(&mut self, t: &str) {
        self.push(Cell { kind: K_TEXT, text: t.into(), sym: true, size: 15.0, w: t.chars().count() as f32 * 10.0 + 4.0, enabled: true, ..Default::default() });
    }
    pub fn separator(&mut self) { self.push(Cell { kind: K_SEP, w: 0.0, enabled: true, ..Default::default() }); }
    pub fn space(&mut self, w: f32) { self.push(Cell { kind: K_SPACE, w, enabled: true, ..Default::default() }); }

    // ---------------- inputs ----------------
    pub fn text_s(&mut self, s: &mut String, hint: &str, width: f32) -> bool {
        let id = self.id();
        let mut hit = false;
        if let Some(Ev::Edit(_, v)) = self.take(id) { *s = v; hit = true; }
        self.push(Cell { kind: K_EDIT, id, value: s.clone(), text: hint.into(), w: width, enabled: true, ..Default::default() });
        hit
    }
    pub fn multiline(&mut self, s: &mut String, hint: &str, rows: i64) -> bool {
        let id = self.id();
        let mut hit = false;
        if let Some(Ev::Edit(_, v)) = self.take(id) { *s = v; hit = true; }
        self.push(Cell { kind: K_MULTI, id, value: s.clone(), text: hint.into(), num: rows, w: 0.0, enabled: true, ..Default::default() });
        hit
    }
    pub fn spin(&mut self, cur: i64, lo: i64, hi: i64) -> Option<i64> { self.spin_w(cur, lo, hi, false, 84.0) }
    /// a whole-number box; blank_zero shows 0 as empty (and an emptied box means 0)
    pub fn spin_w(&mut self, cur: i64, lo: i64, hi: i64, blank_zero: bool, width: f32) -> Option<i64> {
        let id = self.id();
        let hi = hi.max(lo);
        let mut out = None;
        if let Some(Ev::Edit(_, v)) = self.take(id) {
            let t = v.trim();
            let x = match t { "▴" => Some(cur + 1), "▾" => Some(cur - 1), "" if blank_zero || lo <= 0 => Some(0.max(lo)), _ => t.parse::<i64>().ok() };
            if let Some(x) = x { let x = x.clamp(lo, hi); if x != cur { out = Some(x); } }
        }
        let shown = out.unwrap_or(cur);
        let value = if blank_zero && shown == 0 { String::new() } else { shown.to_string() };
        self.push(Cell { kind: K_SPIN, id, num: shown, value, lo, hi, w: width, enabled: true, ..Default::default() });
        out
    }
    pub fn dropdown(&mut self, cur: &str, items: Rc<Vec<String>>, width: f32, editable: bool) -> Option<String> {
        let id = self.id();
        let mut out = None;
        if let Some(Ev::Edit(_, v)) = self.take(id) { if v != cur { out = Some(v); } }
        self.push(Cell { kind: K_COMBO, id, value: out.clone().unwrap_or(cur.into()), opts: items, on: editable, w: width, enabled: true, ..Default::default() });
        out
    }
    pub fn checkbox(&mut self, b: &mut bool, label: &str) -> bool {
        let id = self.id();
        let mut hit = false;
        if let Some(Ev::Edit(_, v)) = self.take(id) { let nb = v == "1"; if nb != *b { *b = nb; hit = true; } }
        let w = if label.is_empty() { 28.0 } else { text_w(label, false, 13.0) + 34.0 };
        self.push(Cell { kind: K_CHECK, id, text: label.into(), on: *b, w, enabled: true, ..Default::default() });
        hit
    }
    pub fn radio(&mut self, b: &mut bool, val: bool, label: &str) -> bool {
        let id = self.id();
        let hit = matches!(self.take(id), Some(Ev::Click(_)));
        if hit { *b = val; }
        self.push(Cell { kind: K_RADIO, id, text: label.into(), on: *b == val, w: text_w(label, false, 13.0) + 26.0, enabled: true, ..Default::default() });
        hit
    }
    pub fn button(&mut self, label: &str) -> Resp<'_> { self.button_e(true, label) }
    pub fn button_e(&mut self, enabled: bool, label: &str) -> Resp<'_> {
        let id = self.id();
        let hit = enabled && self.enabled && matches!(self.take(id), Some(Ev::Click(_)));
        self.push(Cell { kind: K_BUTTON, id, text: label.into(), w: text_w(label, false, 13.0) + 30.0, enabled, ..Default::default() });
        Resp { ui: self, hit, dbl: false }
    }
    /// a selectable text (click / double click)
    pub fn selectable(&mut self, selected: bool, t: &str, bold: bool) -> Resp<'_> {
        let id = self.id();
        let e = self.take(id);
        let (hit, dbl) = (matches!(e, Some(Ev::Click(_)) | Some(Ev::Dbl(_))), matches!(e, Some(Ev::Dbl(_))));
        self.push(Cell { kind: K_SELECT, id, text: t.into(), on: selected, bold, w: text_w(t, bold, 13.0).min(560.0) + 10.0, enabled: true, ..Default::default() });
        Resp { ui: self, hit, dbl }
    }
    /// a scrolling list (which = 0 on a page, 1 in a dialog): a row click (row, ctrl held, double click) or a header click
    pub fn list(&mut self, which: usize, rows: Vec<Row>, widths: &[f32], height: f32, width: f32) -> Option<ListHit> {
        let lid = -1 - which as i32;
        let mut out = None;
        if self.ev.as_ref().map(|e| e.id()) == Some(lid) {
            match self.ev.take() {
                Some(Ev::List(_, r, _)) if r < 0 => out = Some(ListHit::Header((-r - 1) as usize)),
                Some(Ev::List(_, r, ctrl)) => out = Some(ListHit::Row(r as usize, ctrl, false)),
                Some(Ev::ListDbl(_, r)) if r >= 0 => out = Some(ListHit::Row(r as usize, false, true)),
                Some(Ev::ListMenu(_, r)) if r >= 0 => out = Some(ListHit::Menu(r as usize)),
                _ => {}
            }
        }
        self.lists[which] = rows;
        self.push(Cell { kind: K_LIST, num: which as i64, lo: height as i64, cols: widths.to_vec(), w: width, enabled: true, ..Default::default() });
        out
    }

    pub fn tip_last(&mut self, t: &str) { if let Some(c) = self.last_cell() { c.tip = t.to_string(); } }
    /// a list's column headers (tab-separated) or a cell's text, for the cell just added
    pub fn text_last(&mut self, t: &str) { if let Some(c) = self.last_cell() { c.text = t.to_string(); } }
    pub fn w_last(&mut self, w: f32) { if let Some(c) = self.last_cell() { c.w = w; } }
    /// the text field just added takes the keyboard focus when it appears
    /// the text field just added holds a date (a date control in the window)
    pub fn date_last(&mut self) { if let Some(c) = self.last_cell() { if c.kind == K_EDIT { c.date = true; } } }
    pub fn focus_last(&mut self) { if let Some(c) = self.last_cell() { if c.kind == K_EDIT { c.on = true; } } }

    /// every cell (tests: find a widget by its text)
    pub fn cells(&self) -> Vec<&Cell> {
        self.blocks.iter().flat_map(|b| b.cols.iter()).flat_map(|c| c.panels.iter()).flat_map(|p| p.items.iter()).flat_map(|i| i.cells.iter()).collect()
    }
}

// ============================================================================================== to the front end
/// Put every dropdown's option list in one table (identical lists once) and point the cells at it
pub fn intern_opts(blocks: &mut [Block], table: &mut Vec<Rc<Vec<String>>>, index: &mut HashMap<Vec<String>, i32>) {
    for b in blocks { for c in &mut b.cols { for p in &mut c.panels { for it in &mut p.items { for cell in &mut it.cells {
        if cell.kind != K_COMBO { cell.oi = -1; continue; }
        let k = match index.get(cell.opts.as_ref()) {
            Some(k) => *k,
            None => { let k = table.len() as i32; table.push(cell.opts.clone()); index.insert(cell.opts.as_ref().clone(), k); k }
        };
        cell.oi = k;
    } } } } }
}
