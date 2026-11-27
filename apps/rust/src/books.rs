//! The user's own rulebook PDFs. This project ships no book text: when the PDF of a book sits in the same folder as the
//! program, the app finds it (by looking inside: the title stored in the file, or the words on its first pages, so the
//! file name doesn't matter) and reads an entry's text from it while the program runs, for the user's eyes only. Nothing
//! read from a PDF is saved. Without the PDF the app shows the book and page instead ("See Core (HK) p.72.").
use lopdf::Document;
use pdf_extract::{MediaBox, OutputDev, OutputError, Transform};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A rulebook: its short name in our data (`src`), words that identify it (in its stored title or on its first pages,
/// lower case, all of them must appear), and the PDF page of printed page 1 minus 1 (the cover page shifts the numbers).
pub struct Book { pub src: &'static str, pub title: &'static str, pub words: &'static [&'static str], pub offset: u32 }

pub const BOOKS: &[Book] = &[
    Book { src: "Core (HK)", title: "Core Rulebook (City Edition: Hong Kong)", words: &["core rulebook", "hong kong"], offset: 1 },
    Book { src: "Companion", title: "Sixth World Companion", words: &["sixth world companion"], offset: 1 },
    Book { src: "Body Shop", title: "Body Shop", words: &["body shop"], offset: 1 },
    Book { src: "Firing Squad", title: "Firing Squad", words: &["firing squad"], offset: 1 },
    Book { src: "Street Wyrd", title: "Street Wyrd", words: &["street wyrd"], offset: 1 },
    Book { src: "Double Clutch", title: "Double Clutch", words: &["double clutch"], offset: 1 },
    Book { src: "Hack & Slash", title: "Hack & Slash", words: &["hack", "slash"], offset: 1 },
    Book { src: "Deadly Arts", title: "Deadly Arts", words: &["deadly arts"], offset: 1 },
    Book { src: "No Future", title: "No Future", words: &["no future"], offset: 1 },
    Book { src: "Power Plays", title: "Power Plays", words: &["power plays"], offset: 1 },
    Book { src: "Lifestyles", title: "Lifestyles of the Shadowy & Infamous", words: &["lifestyles of the shadowy"], offset: 1 },
    Book { src: "Gun Rack", title: "Gun Rack", words: &["gun rack"], offset: 0 },
    Book { src: "Deus ex Arcana", title: "Deus ex Arcana", words: &["deus ex arcana"], offset: 1 },
    Book { src: "Smooth Operations", title: "Smooth Operations", words: &["smooth operations"], offset: 1 },
    Book { src: "Shoot Straight", title: "Shoot Straight", words: &["shoot straight"], offset: 1 },
    Book { src: "Null Value", title: "Null Value", words: &["null value"], offset: 1 },
    Book { src: "Wild Life", title: "Wild Life", words: &["wild life"], offset: 1 },
    Book { src: "Missions", title: "Shadowrun Missions Guide", words: &["missions"], offset: 1 },
];

/// A PDF found in the folder and the book it is.
#[derive(Clone, Debug)]
pub struct Found { pub path: PathBuf, pub src: &'static str, pub title: &'static str, pub pages: usize }

/// The folder searched: the program's own folder, or `SR6_BOOKS_DIR` if set (tests, running from source).
pub fn books_dir() -> PathBuf {
    if let Ok(d) = std::env::var("SR6_BOOKS_DIR") { return PathBuf::from(d); }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default()
}

fn match_books(text: &str) -> Vec<&'static Book> {
    let t = text.to_lowercase();
    BOOKS.iter().filter(|b| b.words.iter().all(|w| t.contains(w))).collect()
}

/// Which book a PDF could be: by the title stored in the file (`by_title` true), else by the words on its first three
/// pages (all books named there, best first: an introduction often names other books too).
pub fn candidates(path: &Path) -> Option<(Vec<&'static Book>, bool, usize)> {
    let mut doc = Document::load(path).ok()?;
    let pages = doc.get_pages().len();
    let title = doc.trailer.get(b"Info").ok().and_then(|i| i.as_reference().ok()).and_then(|r| doc.get_object(r).ok())
        .and_then(|o| o.as_dict().ok()).and_then(|d| d.get(b"Title").ok()).and_then(|t| t.as_str().ok())
        .map(|b| String::from_utf8_lossy(b).to_string()).unwrap_or_default();
    let by_title = match_books(&title);
    if !by_title.is_empty() { return Some((by_title, true, pages)); }
    let first: String = (1..=3.min(pages as u32)).map(|p| page_lines(&mut doc, p).into_iter().map(|l| l.text).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" ");
    let low = first.to_lowercase();
    let mut c = match_books(&first);
    c.sort_by_key(|b| b.words.iter().filter_map(|w| low.find(w)).min().unwrap_or(usize::MAX));   // the book named first
    if c.is_empty() { None } else { Some((c, false, pages)) }
}

/// Every rulebook PDF in the folder (the first one found for each book), in BOOKS order.
pub fn scan(dir: &Path) -> Vec<Found> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x.eq_ignore_ascii_case("pdf")).unwrap_or(false)).collect()).unwrap_or_default();
    files.sort();
    // books known by their stored title first; a PDF known only by its first pages takes the first book it names
    // that no other PDF is (the Missions Guide has no title, and its introduction names the Companion)
    let looked: Vec<(PathBuf, Vec<&'static Book>, bool, usize)> = files.into_iter().filter_map(|f| candidates(&f).map(|(c, t, p)| (f, c, t, p))).collect();
    let mut out: Vec<Found> = vec![];
    for pass in [true, false] {
        for (f, c, t, p) in &looked {
            if *t != pass { continue; }
            if let Some(b) = c.iter().find(|b| !out.iter().any(|o| o.src == b.src)) {
                out.push(Found { path: f.clone(), src: b.src, title: b.title, pages: *p });
            }
        }
    }
    out.sort_by_key(|f| BOOKS.iter().position(|b| b.src == f.src));
    out
}

// ---- reading a page: characters with their positions, put back into columns and lines ----

struct Ch { x: f64, y: f64, size: f64, w: f64, s: String, run: usize }
#[derive(Default)]
struct Grab { chars: Vec<Ch>, w: f64, h: f64, x0: f64, top: f64, run: usize }
impl OutputDev for Grab {
    fn begin_page(&mut self, _n: u32, mb: &MediaBox, _a: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        self.w = mb.urx - mb.llx; self.h = mb.ury - mb.lly; self.x0 = mb.llx; self.top = mb.ury; Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn output_character(&mut self, trm: &Transform, width: f64, _sp: f64, fs: f64, ch: &str) -> Result<(), OutputError> {
        let size = fs * (trm.m11.powi(2) + trm.m12.powi(2)).sqrt();
        // a new run starts where the next character isn't just to the right of the last one on the same baseline
        if let Some(l) = self.chars.last() {
            if (l.y - trm.m32).abs() > size * 0.3 || trm.m31 < l.x - size * 0.1 || trm.m31 > l.x + l.w + size * 2.0 { self.run += 1; }
        }
        self.chars.push(Ch { x: trm.m31, y: trm.m32, size, w: width * size, s: ch.to_string(), run: self.run });
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_line(&mut self) -> Result<(), OutputError> { Ok(()) }
}

/// pdf-extract draws text shown with `Tj` / `TJ` but skips the other two text operators, `'` (next line, then show) and
/// `"` (set word / character spacing, next line, then show), so lines drawn with them went missing. Before a page is
/// read they're rewritten (in memory only) as the same steps with operators it knows.
fn fix_page(doc: &mut Document, page: u32) {
    use lopdf::content::{Content, Operation};
    let Some(&id) = doc.get_pages().get(&page) else { return };
    let Ok(data) = doc.get_page_content(id) else { return };
    let Ok(mut c) = Content::decode(&data) else { return };
    if !c.operations.iter().any(|o| o.operator == "'" || o.operator == "\"") { return; }
    let mut ops = Vec::with_capacity(c.operations.len() + 16);
    for o in std::mem::take(&mut c.operations) {
        match o.operator.as_str() {
            "'" => { ops.push(Operation::new("T*", vec![])); ops.push(Operation::new("Tj", o.operands)); }
            "\"" if o.operands.len() == 3 => {
                ops.push(Operation::new("Tw", vec![o.operands[0].clone()]));
                ops.push(Operation::new("Tc", vec![o.operands[1].clone()]));
                ops.push(Operation::new("T*", vec![]));
                ops.push(Operation::new("Tj", vec![o.operands[2].clone()]));
            }
            _ => ops.push(o),
        }
    }
    c.operations = ops;
    // only if the rewritten page reads back (an inline image, say, may not survive re-encoding)
    if let Ok(enc) = c.encode() { if Content::decode(&enc).is_ok() { let _ = doc.change_page_content(id, enc); } }
}

/// A line of text with its font size and how far down the page it sits (0 = top, 1 = bottom).
#[derive(Clone, Debug)]
pub struct Line { pub text: String, pub size: f64, pub down: f64 }

pub fn page_lines(doc: &mut Document, page: u32) -> Vec<Line> {
    fix_page(doc, page);
    let mut g = Grab::default();
    // a page pdf-extract can't read gives no lines (it can panic on unusual content: that mustn't take the app down)
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pdf_extract::output_doc_page(&*doc, &mut g, page).is_ok()));
    if !matches!(read, Ok(true)) || g.w <= 0.0 { return vec![]; }
    // the gutter: the widest strip between 30% and 70% of the width that the fewest characters cover, counting only
    // body text and headings (a full-width table in small print or big decorative lettering would fill the gutter)
    let mut sizes: HashMap<i64, usize> = HashMap::new();
    for c in &g.chars { *sizes.entry((c.size * 2.0).round() as i64).or_default() += 1; }
    let body = sizes.into_iter().max_by_key(|x| x.1).map(|x| x.0 as f64 / 2.0).unwrap_or(0.0);
    let n = 400usize;
    let mut cover = vec![0u32; n];
    for c in g.chars.iter().filter(|c| c.size > body - 1.5 && c.size < body * 2.5) {
        let a = (((c.x - g.x0) / g.w) * n as f64).clamp(0.0, n as f64 - 1.0) as usize;
        let b = (((c.x - g.x0 + c.w.max(c.size * 0.3)) / g.w) * n as f64).clamp(0.0, n as f64 - 1.0) as usize;
        for k in a..=b.max(a) { cover[k] += 1; }
    }
    let low = (n * 3 / 10..n * 7 / 10).map(|k| cover[k]).min().unwrap_or(0);
    let (mut best, mut bs, mut run, mut rs) = (0, n / 2, 0, 0);
    for k in n * 3 / 10..n * 7 / 10 {
        if cover[k] <= low { if run == 0 { rs = k; } run += 1; if run > best { best = run; bs = rs; } } else { run = 0; }
    }
    let mid = g.x0 + if best > 0 { (bs as f64 + best as f64 / 2.0) / n as f64 * g.w } else { g.w / 2.0 };
    let mut out = vec![];
    for col in 0..2 {
        let mut cs: Vec<&Ch> = g.chars.iter().filter(|c| (c.x >= mid) == (col == 1)).collect();
        cs.sort_by(|a, b| b.y.total_cmp(&a.y).then(a.x.total_cmp(&b.x)));
        let mut lines: Vec<(f64, f64, Vec<&Ch>)> = vec![];          // baseline, size, characters
        for c in cs {
            match lines.iter_mut().find(|l| (l.0 - c.y).abs() < c.size * 0.4 && (l.1 - c.size).abs() < 0.6) {
                Some(l) => l.2.push(c),
                None => lines.push((c.y, c.size, vec![c])),
            }
        }
        lines.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (y, size, l) in lines {
            // runs that overlap on this line (a sidebar laid over the text) become separate lines
            let mut runs: Vec<(usize, f64, f64)> = vec![];
            for c in &l {
                match runs.iter_mut().find(|r| r.0 == c.run) { Some(r) => { r.1 = r.1.min(c.x); r.2 = r.2.max(c.x + c.w); } None => runs.push((c.run, c.x, c.x + c.w)) }
            }
            let mut subs: Vec<Vec<(usize, f64, f64)>> = vec![];
            for r in runs {
                match subs.iter_mut().find(|s| s.iter().all(|o| r.2 <= o.1 + 0.5 || r.1 >= o.2 - 0.5)) { Some(s) => s.push(r), None => subs.push(vec![r]) }
            }
            for sub in subs {
                let mut cs: Vec<&&Ch> = l.iter().filter(|c| sub.iter().any(|r| r.0 == c.run)).collect();
                cs.sort_by(|a, b| a.x.total_cmp(&b.x));
                let mut s = String::new();
                let mut end = f64::MIN;
                for c in cs {
                    if end > f64::MIN && c.x - end > c.size * 0.2 && !s.ends_with(' ') { s.push(' '); }
                    s += &c.s;
                    end = c.x + c.w;
                }
                let t = clean(s.trim());
                if !t.is_empty() { out.push(Line { text: t, size, down: (g.top - y) / g.h.max(1.0) }); }
            }
        }
    }
    out
}

/// ligatures and tabs as plain text
fn clean(s: &str) -> String {
    s.replace('\u{FB00}', "ff").replace('\u{FB01}', "fi").replace('\u{FB02}', "fl").replace('\u{FB03}', "ffi").replace('\u{FB04}', "ffl")
        .replace('\t', " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c { 'à' | 'á' | 'â' | 'ä' | 'ã' => 'a', 'ç' => 'c', 'è' | 'é' | 'ê' | 'ë' => 'e', 'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o', 'ù' | 'ú' | 'û' | 'ü' => 'u', 'ñ' => 'n', '’' => '\'', _ => c }).filter(|c| c.is_alphanumeric()).collect()
}

/// the names to look for: the whole name, then without a bracketed part ("Aptitude (Skill)" -> "Aptitude"), then the
/// part after a colon ("Infected: Ghoul" -> "Ghoul")
fn name_forms(name: &str) -> Vec<String> {
    let mut v = vec![norm(name)];
    if let Some(i) = name.find('(') { v.push(norm(&name[..i])); }
    if let Some(i) = name.rfind(':') { v.push(norm(&name[i + 1..])); }
    // variants described under one heading: "Cyberjack 3" -> "Cyberjack", "Cortex bomb, area" -> "Cortex bomb"
    let base = name.split('(').next().unwrap_or(name).trim();
    let unnumbered = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '-');
    if unnumbered.len() > 3 && unnumbered.len() < base.len() { v.push(norm(unnumbered)); }
    if let Some(i) = base.find(',') { if i > 3 { v.push(norm(&base[..i])); } }
    // the implanted version described under the device's own heading: "Commlink implant" -> "Commlink"
    if let Some(d) = base.strip_suffix(" implant") { v.push(norm(d)); }
    v.retain(|x| !x.is_empty());
    let mut seen = HashSet::new();
    v.retain(|x| seen.insert(x.clone()));
    v
}

/// The text of an entry: the heading that matches `name` on `printed_page` (or the next page) down to the next heading
/// of its size. Lines between paragraphs are joined, hyphenated line breaks re-joined; bullets start a new line.
/// `stops`: the other entries' names in this book (normalised): an entry also ends at a line that is one of them (gear and
/// spell names are often bold body text, not bigger headings, and pdf-extract doesn't say which font is bold).
pub fn entry_in(doc: &mut Document, offset: u32, printed_page: u32, name: &str, stops: &HashSet<String>) -> Option<String> {
    let first = printed_page + offset;
    // the listed page and its neighbours first (a heading at the foot of one page can have its text on the next); then,
    // for an item whose page is a table, up to 8 pages before and 4 after (descriptions usually come before the table)
    entry_near(doc, first, 1, 1, name, stops).or_else(|| entry_near(doc, first, 8, 4, name, stops))
}

fn entry_near(doc: &mut Document, first: u32, before: u32, after: u32, name: &str, stops: &HashSet<String>) -> Option<String> {
    let pages = doc.get_pages().len() as u32;
    let mut lines: Vec<Line> = vec![];
    let mut on: Vec<u32> = vec![];          // which page each line is on
    for p in first.saturating_sub(before).max(1)..=(first + after).min(pages) { let l = page_lines(doc, p); on.extend(std::iter::repeat(p).take(l.len())); lines.extend(l); }
    if lines.is_empty() { return None; }
    // body text size: the size with the most characters
    let mut by: HashMap<i64, usize> = HashMap::new();
    for l in &lines { *by.entry((l.size * 2.0).round() as i64).or_default() += l.text.len(); }
    let body = by.into_iter().max_by_key(|x| x.1).map(|x| x.0 as f64 / 2.0).unwrap_or(9.0);
    let forms = name_forms(name);
    // the heading: a line bigger than the body text (or, failing that, any line) whose words are the name, nearest page
    // first (the listed one, then before, then after); it may carry a level range or a note in brackets ("Built Tough
    // (1 to 4)"), or a stray letter from the other column
    // singular or plural ("Cyberjack" under "Cyberjacks")
    let same = |n: String, f: &str| n == f || (n.len() > 4 && (n.strip_suffix('s') == Some(f) || f.strip_suffix('s') == Some(n.as_str())));
    let is_name = |t: &str, f: &str| same(norm(t), f) || t.find('(').map(|k| same(norm(&t[..k]), f)).unwrap_or(false)
        || t.rsplit_once(' ').map(|(h, last)| last.chars().count() == 1 && norm(h) == f).unwrap_or(false);
    let find = |p: u32, big: bool| forms.iter().find_map(|f| (0..lines.len()).find(|&i| on[i] == p && (!big || lines[i].size > body + 0.3) && is_name(&lines[i].text, f)));
    let mut order: Vec<u32> = vec![first];
    for k in 1..=before.max(after) { if k <= before && first > k { order.push(first - k); } if k <= after { order.push(first + k); } }
    let start = match order.iter().find_map(|&p| find(p, true)).or_else(|| order.iter().find_map(|&p| find(p, false))) {
        Some(s) => s,
        None => return run_in(&lines, &on, &order, &forms, body, stops),
    };
    let hsize = lines[start].size;
    // a heading can run on to a second line ("Spirit/Sprite Affinity" / "(select classification)")
    let mut from = start + 1;
    while from < lines.len() && (lines[from].size - hsize).abs() < 0.3 && lines[from].text.starts_with(|c: char| c == '(' || c.is_lowercase()) { from += 1; }
    let (text, skipped) = collect(&lines[from..], body, hsize, None, stops, &forms)?;
    // text shared with the entries under it is only taken if it names this one ("Acid Stream is a single-target spell")
    // or the skipped headings are the same family ("Animate Metal", "Animate Plastic", "Animate Stone"): otherwise an
    // entry without text of its own would take the next entry's
    let first_word = |t: &str| norm(t.split_whitespace().next().unwrap_or(""));
    let family = !skipped.is_empty() && skipped.iter().all(|h| first_word(h) == first_word(name) && first_word(name).len() > 3);
    if !skipped.is_empty() && !family && !forms.iter().any(|f| norm(&text).contains(f.as_str())) { return None; }
    Some(text)
}

/// An entry whose name starts its paragraph ("I'm Into It: There are …", Body Shop): from that line to the next
/// such name or heading.
fn run_in(lines: &[Line], on: &[u32], pages: &[u32], forms: &[String], body: f64, stops: &HashSet<String>) -> Option<String> {
    let lead = |t: &str| t.find(':').filter(|&k| k > 1 && k < 60).map(|k| norm(&t[..k]));
    let start = pages.iter().find_map(|&p| forms.iter().find_map(|f| (0..lines.len()).find(|&i| on[i] == p && lead(&lines[i].text).as_deref() == Some(f.as_str()))))?;
    let first = lines[start].text.split_once(':').map(|x| x.1.trim().to_string()).unwrap_or_default();
    let (mut text, _) = collect(&lines[start + 1..], body, body + 0.31, Some(&lead), stops, forms)?;
    if !first.is_empty() { text = if text.is_empty() { first } else if first.ends_with('-') { format!("{}{}", &first[..first.len() - 1], text) } else { format!("{first} {text}") }; }
    Some(text)
}

/// lines joined into an entry's text, up to the next heading of size `hsize` (or a line `next` says starts another entry)
/// (and the headings skipped to reach it: text shared by several entries)
fn collect(lines: &[Line], body: f64, hsize: f64, next: Option<&dyn Fn(&str) -> Option<String>>, stops: &HashSet<String>, own: &[String]) -> Option<(String, Vec<String>)> {
    // a line that is (only) another entry's name, maybe with a bracketed part: that entry starts there
    let other = |t: &str| t.len() < 70 && !t.ends_with('.') && {
        let n = norm(t);
        let short = t.find('(').map(|k| norm(&t[..k])).unwrap_or_default();
        (stops.contains(&n) && !own.contains(&n)) || (!short.is_empty() && stops.contains(&short) && !own.contains(&short))
    };
    let mut text = String::new();
    let mut shared: Vec<String> = vec![];
    for l in lines {
        // page numbers, running heads (small print, or all capitals: "CHARACTER CREATION"); a page number's big print
        // doesn't make it the next heading
        let caps = l.text.chars().any(|c| c.is_alphabetic()) && !l.text.chars().any(|c| c.is_lowercase()) && l.text.len() > 3;
        // decorative lettering (several times the body size, laid over the page) isn't a heading either
        if l.size < body - 1.2 || l.size > body * 3.0 || l.text.chars().all(|c| c.is_ascii_digit()) || caps { continue; }
        if l.size > body + 0.3 && l.size >= hsize - 0.3 {
            // entries that share one text: their headings (each with only a stat block) come one after another before
            // it (Core's spells: "Acid Stream", its stats, "Toxic Wave", its stats, then the text): skip up to 3
            if text.is_empty() && shared.len() < 3 { shared.push(l.text.clone()); continue; }
            break;                                                               // the next entry
        }
        let t = l.text.as_str();
        if let Some(nx) = next { if nx(t).is_some() && t.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { break; } }
        if !text.is_empty() && other(t) { break; }
        if t.starts_with('•') || t.starts_with('●') { if !text.is_empty() { text.push('\n'); } }
        else if text.ends_with('-') && t.starts_with(|c: char| c.is_lowercase()) { text.pop(); text += t; continue; }
        else if !text.is_empty() && !text.ends_with('\n') { text.push(' '); }
        text += t;
        if text.len() > 4000 { break; }
    }
    let text = text.trim().to_string();
    if text.is_empty() { None } else { Some((text, shared)) }
}

/// The books found at start (or with File > Reacquire PDFs), the document open now (one at a time) and the entries
/// read so far (so a page drawn again doesn't read the PDF again).
pub struct Library { pub found: Vec<Found>, pub dir: PathBuf, open: Option<(PathBuf, Document)>, cache: HashMap<String, Option<String>>,
                     stops: HashMap<String, HashSet<String>> }

impl Library {
    pub fn scan_dir(dir: PathBuf) -> Library { Library { found: scan(&dir), dir, open: None, cache: HashMap::new(), stops: HashMap::new() } }
    pub fn book(&self, src: &str) -> Option<&Found> { self.found.iter().find(|f| f.src == src) }
    /// an entry's text from the user's PDF of `src`, or None (no PDF, or the entry wasn't found on that page)
    pub fn entry(&mut self, src: &str, page: &str, name: &str) -> Option<String> {
        let key = format!("{src}|{page}|{name}");
        if let Some(v) = self.cache.get(&key) { return v.clone(); }
        let f = self.book(src)?.path.clone();
        let p: u32 = page.trim().parse().ok()?;
        let offset = BOOKS.iter().find(|b| b.src == src).map(|b| b.offset).unwrap_or(1);
        if self.open.as_ref().map(|o| o.0 != f).unwrap_or(true) { self.open = Document::load(&f).ok().map(|d| (f.clone(), d)); }
        let stops = self.stops.entry(src.to_string()).or_insert_with(|| book_names(src));
        let v = self.open.as_mut().and_then(|(_, d)| entry_in(d, offset, p, name, stops));
        self.cache.insert(key, v.clone());
        v
    }
}

/// every entry name our data has for a book (normalised, also without a bracketed part), across all kinds of data
fn book_names(src: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    if !crate::rules::loaded() { return out; }
    let d = &crate::rules::data().data;
    for k in ["gear", "qualities", "spells", "powers", "forms", "martial_arts", "metatypes"] {
        for x in d[k].l() {
            if x["src"].py() != src { continue; }
            let n = x["name"].py();
            out.insert(norm(&n));
            if let Some(i) = n.find('(') { let s = norm(&n[..i]); if s.len() > 3 { out.insert(s); } }
        }
    }
    out
}

static LIB: Mutex<Option<Library>> = Mutex::new(None);

/// look for the books again (at start, and File > Reacquire PDFs)
pub fn rescan() { let lib = Library::scan_dir(books_dir()); if let Ok(mut l) = LIB.lock() { *l = Some(lib); } }
/// an entry's text from the user's PDF, if they have that book next to the program
pub fn entry(src: &str, page: &str, name: &str) -> Option<String> { LIB.lock().ok()?.as_mut()?.entry(src, page, name) }
/// whether the user's PDF of a book was found
pub fn have(src: &str) -> Option<&'static str> { LIB.lock().ok()?.as_ref()?.book(src).map(|f| f.title) }
/// the list shown by File > Rulebook PDFs…
pub fn report() -> String {
    let g = LIB.lock();
    let Some(lib) = g.as_ref().ok().and_then(|l| l.as_ref()) else { return "The folder hasn't been searched yet.".into() };
    let mut t = format!("Folder searched (the program's folder):\n{}\n\n", lib.dir.display());
    if lib.found.is_empty() { t += "No rulebook PDFs found.\n"; }
    else {
        t += &format!("Found {} rulebook PDF{}:\n", lib.found.len(), if lib.found.len() == 1 { "" } else { "s" });
        for f in &lib.found { t += &format!("• {} ({} pages): {}\n", f.title, f.pages, f.path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()); }
    }
    let missing: Vec<&str> = BOOKS.iter().filter(|b| lib.book(b.src).is_none()).map(|b| b.title).collect();
    if !missing.is_empty() { t += &format!("\nNot found: {}.\n", missing.join(", ")); }
    t += "\nPut your own PDFs of the books in this folder (any file name: each is recognised by what's inside) and use \
          File > Reacquire PDFs. The text of a quality is then read from your copy when you look at it; nothing from \
          the books is stored.";
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Object, Stream};

    /// a two-page PDF: a cover, then a page with a heading (13 pt) and an entry (10.5 pt), titled like a rulebook
    fn sample_pdf(path: &Path, title: &str) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font = doc.add_object(dictionary! {"Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"});
        let res = doc.add_object(dictionary! {"Font" => dictionary! {"F1" => font}});
        let text = |lines: &[(f64, f64, &str)]| {
            let mut ops = vec![];
            for (size, y, t) in lines {
                ops.push(Operation::new("BT", vec![]));
                ops.push(Operation::new("Tf", vec!["F1".into(), (*size as f32).into()]));
                ops.push(Operation::new("Td", vec![(50f32).into(), (*y as f32).into()]));
                ops.push(Operation::new("Tj", vec![Object::string_literal(*t)]));
                ops.push(Operation::new("ET", vec![]));
            }
            Content { operations: ops }.encode().unwrap()
        };
        let mut kids = vec![];
        for lines in [vec![(20.0, 700.0, "Cover")],
                      vec![(13.0, 740.0, "Night Owl"), (10.5, 720.0, "You see well in the dark and sleep by day."),
                           (10.5, 706.0, "Cost: 3 Karma"), (13.0, 680.0, "Early Bird"), (10.5, 660.0, "The opposite.")]] {
            let c = doc.add_object(Stream::new(dictionary! {}, text(&lines)));
            kids.push(Object::from(doc.add_object(dictionary! {"Type" => "Page", "Parent" => pages_id, "Contents" => c, "Resources" => res,
                                                               "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()]})));
        }
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! {"Type" => "Pages", "Kids" => kids, "Count" => 2}));
        let catalog = doc.add_object(dictionary! {"Type" => "Catalog", "Pages" => pages_id});
        let info = doc.add_object(dictionary! {"Title" => Object::string_literal(title)});
        doc.trailer.set("Root", catalog);
        doc.trailer.set("Info", info);
        doc.save(path).unwrap();
    }

    #[test]
    fn finds_books_and_reads_entries() {
        let dir = std::env::temp_dir().join(format!("sr6books{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        sample_pdf(&dir.join("whatever name.pdf"), "Shadowrun: Body Shop (Core Augmentation Book)");
        sample_pdf(&dir.join("not a rulebook.pdf"), "Holiday photos");
        std::fs::write(dir.join("broken.pdf"), b"not a pdf").unwrap();
        let mut lib = Library::scan_dir(dir.clone());
        assert_eq!(lib.found.iter().map(|f| f.src).collect::<Vec<_>>(), vec!["Body Shop"], "known by what's inside, not the file name");
        // printed page 1 = the PDF's second page (the cover comes first)
        assert_eq!(lib.entry("Body Shop", "1", "Night Owl").as_deref(), Some("You see well in the dark and sleep by day. Cost: 3 Karma"));
        assert_eq!(lib.entry("Body Shop", "1", "Night Owl (Diurnal)").as_deref(), Some("You see well in the dark and sleep by day. Cost: 3 Karma"));
        assert_eq!(lib.entry("Body Shop", "1", "Early Bird").as_deref(), Some("The opposite."));
        assert_eq!(lib.entry("Body Shop", "1", "Missing"), None);
        assert_eq!(lib.entry("Core (HK)", "1", "Night Owl"), None, "no PDF of that book");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
