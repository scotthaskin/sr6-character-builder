//! Developer tool (not part of the app): proposes book headings for items whose own name isn't found in the user's PDFs
//! (our data names often differ from the book's: "Cyberlimb: Arm (obvious)"). For each such item it scores the headings
//! on and around its page by shared words and keeps the best one that, read as the name, gives text. Prints JSON lines
//! {kind, name, src, page, heading, hpage, score} for review; the kept pairs go into builder/item_aliases.json (names and
//! page numbers only), which export_data.py adds to the data as book_name / book_page.
//! Usage (from apps/rust): cargo run --profile quick --bin find_aliases -- <folder with your PDFs> > aliases.jsonl
use sr6::books::{self, Library, BOOKS};
use std::collections::HashMap;

fn toks(s: &str) -> Vec<String> {
    const STOP: &[&str] = &["the", "and", "with", "for", "per", "each", "rating", "rounds", "round"];
    let mut v: Vec<String> = vec![];
    for w in s.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        let w = if w.len() > 3 { w.strip_suffix('s').unwrap_or(w) } else { w };
        if w.len() >= 3 && !STOP.contains(&w) && !v.iter().any(|x| x == w) { v.push(w.to_string()); }
    }
    v
}

fn score(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() || b.is_empty() { return 0.0; }
    let m = |x: &String, y: &String| x == y || (x.len() >= 4 && y.len() >= 4 && (x.starts_with(y.as_str()) || y.starts_with(x.as_str())));
    let common = a.iter().filter(|x| b.iter().any(|y| m(x, y))).count() as f64;
    2.0 * common / (a.len() + b.len()) as f64
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("folder with your PDFs"));
    sr6::rules::load_data_text(&std::fs::read_to_string("../../shared/sr6data.json").unwrap()).unwrap();
    let mut lib = Library::scan_dir(dir);
    let found = lib.found.clone();
    let mut docs: HashMap<String, lopdf::Document> = HashMap::new();
    let data = &sr6::rules::data().data;
    for kind in ["gear", "qualities", "spells", "powers", "forms", "martial_arts"] {
        for it in data[kind].l() {
            let (name, src, page) = (it["name"].py(), it["src"].py(), it["page"].py());
            let Some(f) = found.iter().find(|f| f.src == src) else { continue };
            let Ok(p) = page.trim().parse::<u32>() else { continue };
            if lib.entry(&src, &page, &name).is_some() { continue; }
            let off = BOOKS.iter().find(|b| b.src == src).map(|b| b.offset).unwrap_or(1);
            let doc = docs.entry(src.clone()).or_insert_with(|| lopdf::Document::load(&f.path).unwrap());
            let stops = books::book_names(&src);
            let first = p + off;
            let n = doc.get_pages().len() as u32;
            // headings on the listed page and up to 8 before / 4 after: lines bigger than the body text
            let mut heads: Vec<(f64, u32, String)> = vec![];
            for pg in first.saturating_sub(8).max(1)..=(first + 4).min(n) {
                let lines = books::page_lines(doc, pg);
                let mut by: HashMap<i64, usize> = HashMap::new();
                for l in &lines { *by.entry((l.size * 2.0).round() as i64).or_default() += l.text.len(); }
                let body = by.into_iter().max_by_key(|x| x.1).map(|x| x.0 as f64 / 2.0).unwrap_or(9.0);
                for l in lines.iter().filter(|l| l.size > body + 0.3 && l.size < body * 3.0 && l.text.len() >= 3 && l.text.len() < 60) {
                    let s = score(&toks(&name), &toks(&l.text));
                    if s >= 0.5 { heads.push((s - (pg as f64 - first as f64).abs() * 0.001, pg - off, l.text.clone())); }
                }
            }
            heads.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (s, hp, h) in heads {
                if h.trim().eq_ignore_ascii_case(name.trim()) { continue; }
                if let Some(e) = books::entry_in(doc, off, hp, &h, &stops) {
                    if e.section.is_none() {
                        println!("{}", serde_json::json!({"kind": kind, "name": name, "src": src, "page": p, "heading": h, "hpage": hp, "score": (s * 100.0).round() / 100.0}));
                        break;
                    }
                }
            }
        }
    }
}
