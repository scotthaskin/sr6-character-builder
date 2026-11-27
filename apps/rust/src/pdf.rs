//! The character sheet as a PDF, laid out from the sheet HTML (sheet::html_sheet) so there's one source of truth. Handles
//! the subset the sheet uses: <h1>, <h2>, <p>, <br>, <b>, <span class='small|ok|bad'>, <table>/<tr>/<th>/<td> with width="N%"
//! and class='k'; a cell full of ☐ becomes condition-monitor boxes. A4, the PDF standard fonts (Helvetica), no extra files.
use crate::pdf_metrics::{HELV, HELV_BOLD};

#[derive(Clone, Default)]
pub struct Run { pub text: String, pub bold: bool, pub small: bool, pub color: Option<(f32, f32, f32)> }
#[derive(Clone, Default)]
pub struct Cell { pub header: bool, pub key: bool, pub width: Option<f32>, pub runs: Vec<Run>, pub boxes: usize }
pub enum Block { H1(String), H2(String), P(Vec<Run>), Table(Vec<Vec<Cell>>) }

// ---------------------------------------------------------------- HTML subset -> blocks
fn unescape(s: &str) -> String { s.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#x27;", "'").replace("&amp;", "&") }
fn attr(tag: &str, name: &str) -> Option<String> {
    let re = regex::Regex::new(&format!(r#"{name}\s*=\s*["']([^"']*)["']"#)).unwrap();
    re.captures(tag).map(|c| c[1].to_string())
}

/// the sheet HTML as blocks (also drawn by the Character Sheet page)
pub fn parse(html: &str) -> Vec<Block> {
    let body = html.split("<body>").nth(1).unwrap_or(html).split("</body>").next().unwrap_or("");
    let re = regex::Regex::new(r"<[^>]+>|[^<]+").unwrap();
    let mut blocks = vec![];
    let (mut bold, mut small, mut color): (u32, u32, Vec<Option<(f32, f32, f32)>>) = (0, 0, vec![]);
    let mut span_kinds: Vec<&str> = vec![];
    let mut in_h1 = false; let mut in_h2 = false; let mut in_p = false;
    let mut text_buf = String::new();
    let mut runs: Vec<Run> = vec![];
    let mut table_depth = 0;
    let mut rows: Vec<Vec<Cell>> = vec![];
    let mut cell: Option<Cell> = None;
    let push_text = |t: &str, runs: &mut Vec<Run>, bold: u32, small: u32, color: &Vec<Option<(f32, f32, f32)>>| {
        runs.push(Run { text: unescape(t), bold: bold > 0, small: small > 0, color: color.iter().rev().find_map(|c| *c) });
    };
    for m in re.find_iter(body) {
        let tok = m.as_str();
        if !tok.starts_with('<') {
            if in_h1 || in_h2 { text_buf += &unescape(tok); }
            else if let Some(c) = cell.as_mut() { push_text(tok, &mut c.runs, bold, small, &color); }
            else if in_p { push_text(tok, &mut runs, bold, small, &color); }
            continue;
        }
        let lower = tok.to_lowercase();
        let name = lower.trim_start_matches("</").trim_start_matches('<').split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("").to_string();
        let closing = tok.starts_with("</");
        match (name.as_str(), closing) {
            ("h1", false) => { in_h1 = true; text_buf.clear(); }
            ("h1", true) => { in_h1 = false; blocks.push(Block::H1(text_buf.clone())); }
            ("h2", false) => { in_h2 = true; text_buf.clear(); }
            ("h2", true) => { in_h2 = false; blocks.push(Block::H2(text_buf.clone())); }
            ("p", false) => { in_p = true; runs.clear(); if tok.contains("'bad'") { color.push(Some((0.54, 0.0, 0.06))); bold += 1; span_kinds.push("pbad"); } else if tok.contains("'small'") { small += 1; span_kinds.push("psmall"); } else { span_kinds.push("p"); } }
            ("p", true) => {
                in_p = false;
                match span_kinds.pop() { Some("pbad") => { color.pop(); bold -= 1; } Some("psmall") => { small -= 1; } _ => {} }
                blocks.push(Block::P(std::mem::take(&mut runs)));
            }
            ("br", _) => { if let Some(c) = cell.as_mut() { c.runs.push(Run { text: "\n".into(), ..Default::default() }); } else { runs.push(Run { text: "\n".into(), ..Default::default() }); } }
            ("b", false) | ("strong", false) => bold += 1,
            ("b", true) | ("strong", true) => bold = bold.saturating_sub(1),
            ("span", false) => {
                if tok.contains("'small'") { small += 1; span_kinds.push("small"); }
                else if tok.contains("'ok'") { color.push(Some((0.12, 0.36, 0.17))); bold += 1; span_kinds.push("ok"); }
                else if tok.contains("'bad'") { color.push(Some((0.54, 0.0, 0.06))); bold += 1; span_kinds.push("bad"); }
                else { span_kinds.push("span"); }
            }
            ("span", true) => match span_kinds.pop() { Some("small") => small -= 1, Some("ok") | Some("bad") => { color.pop(); bold -= 1; } _ => {} },
            ("table", false) => { table_depth += 1; if table_depth == 1 { rows.clear(); } else if let Some(c) = cell.take() { let _ = c; } }
            ("table", true) => {
                table_depth -= 1;
                // a layout table holding tables side by side is flattened: its inner tables become blocks of their own
                if !rows.is_empty() && rows.iter().any(|r| !r.is_empty()) { blocks.push(Block::Table(std::mem::take(&mut rows))); }
                rows.clear();
            }
            ("tr", false) => rows.push(vec![]),
            ("td", false) | ("th", false) => {
                let w = attr(tok, "width").and_then(|w| w.trim_end_matches('%').parse::<f32>().ok());
                let style = attr(tok, "style").unwrap_or_default();
                if style.contains("border:none") { cell = None; continue; }          // layout cell: its content is a table of its own
                cell = Some(Cell { header: name == "th", key: tok.contains("'k'"), width: w, ..Default::default() });
                if name == "th" { bold += 1; }
            }
            ("td", true) | ("th", true) => {
                if name == "th" { bold = bold.saturating_sub(1); }
                if let Some(mut c) = cell.take() {
                    let all: String = c.runs.iter().map(|r| r.text.as_str()).collect();
                    if !all.is_empty() && all.chars().all(|ch| ch == '☐') { c.boxes = all.chars().count(); c.runs.clear(); }
                    if let Some(r) = rows.last_mut() { r.push(c); }
                }
            }
            _ => {}
        }
    }
    blocks
}

// ---------------------------------------------------------------- text
fn winansi(c: char) -> Option<u8> {
    let u = c as u32;
    if (32..127).contains(&u) || (160..=255).contains(&u) { return Some(u as u8); }
    Some(match c {
        '€' => 0x80, '‚' => 0x82, 'ƒ' => 0x83, '„' => 0x84, '…' => 0x85, '†' => 0x86, '‡' => 0x87, 'ˆ' => 0x88, '‰' => 0x89, 'Š' => 0x8A, '‹' => 0x8B, 'Œ' => 0x8C,
        'Ž' => 0x8E, '‘' => 0x91, '’' => 0x92, '“' => 0x93, '”' => 0x94, '•' => 0x95, '–' => 0x96, '—' => 0x97, '˜' => 0x98, '™' => 0x99, 'š' => 0x9A, '›' => 0x9B,
        'œ' => 0x9C, 'ž' => 0x9E, 'Ÿ' => 0x9F, _ => return None,
    })
}
/// text as WinAnsi bytes; characters outside it get a close substitute
fn encode(s: &str) -> Vec<u8> {
    let mut out = vec![];
    for c in s.chars() {
        if let Some(b) = winansi(c) { out.push(b); continue; }
        let sub = match c { '−' => "-", '↳' => ">", '≤' => "<=", '≥' => ">=", '✔' | '✓' => "", '⌈' | '⌉' => "", '→' => "->", '×' => "x", '÷' => "/", _ => "?" };
        out.extend(sub.bytes());
    }
    out
}
fn width(bytes: &[u8], bold: bool, size: f32) -> f32 {
    let t = if bold { &HELV_BOLD } else { &HELV };
    bytes.iter().map(|&b| if b >= 32 { t[(b - 32) as usize] as f32 } else { 0.0 }).sum::<f32>() * size / 1000.0
}

// ---------------------------------------------------------------- layout
const PW: f32 = 595.28;
const PH: f32 = 841.89;
const M: f32 = 34.0;          // 12 mm margins
const BODY: f32 = 9.0;
const SMALL: f32 = 7.5;

struct Doc { pages: Vec<String>, cur: String, y: f32 }
impl Doc {
    fn new() -> Doc { Doc { pages: vec![], cur: String::new(), y: PH - M } }
    fn need(&mut self, h: f32) { if self.y - h < M { self.pages.push(std::mem::take(&mut self.cur)); self.y = PH - M; } }
    fn finish(mut self) -> Vec<String> { self.pages.push(std::mem::take(&mut self.cur)); self.pages }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<(f32, f32, f32)>, stroke: Option<(f32, f32, f32)>) {
        if let Some((r, g, b)) = fill { self.cur += &format!("{r:.3} {g:.3} {b:.3} rg {x:.2} {y:.2} {w:.2} {h:.2} re f\n"); }
        if let Some((r, g, b)) = stroke { self.cur += &format!("{r:.3} {g:.3} {b:.3} RG 0.5 w {x:.2} {y:.2} {w:.2} {h:.2} re S\n"); }
    }
    fn text(&mut self, x: f32, y: f32, bytes: &[u8], bold: bool, size: f32, color: (f32, f32, f32)) {
        let mut s = String::new();
        for &b in bytes { match b { b'(' | b')' | b'\\' => { s.push('\\'); s.push(b as char); } 32..=126 => s.push(b as char), _ => s += &format!("\\{b:03o}") } }
        self.cur += &format!("BT {:.3} {:.3} {:.3} rg /{} {size} Tf {x:.2} {y:.2} Td ({s}) Tj ET\n", color.0, color.1, color.2, if bold { "F2" } else { "F1" });
    }
}

/// words of the runs wrapped to `w`: lines of (bytes, bold, size, color) pieces
fn wrap(runs: &[Run], w: f32, base: (bool, f32, (f32, f32, f32))) -> Vec<Vec<(Vec<u8>, bool, f32, (f32, f32, f32))>> {
    let mut lines = vec![vec![]];
    let mut x = 0.0;
    for r in runs {
        let (bold, size, color) = (r.bold || base.0, if r.small { SMALL } else { base.1 }, r.color.unwrap_or(if r.small { (0.27, 0.27, 0.27) } else { base.2 }));
        for (k, para) in r.text.split('\n').enumerate() {
            if k > 0 { lines.push(vec![]); x = 0.0; }
            for (j, word) in para.split(' ').enumerate() {
                let piece = if j > 0 { format!(" {word}") } else { word.to_string() };
                let mut b = encode(&piece);
                let wd = width(&b, bold, size);
                if x + wd > w && x > 0.0 {
                    lines.push(vec![]);
                    x = 0.0;
                    b = encode(word);
                }
                let wd = width(&b, bold, size);
                if !b.is_empty() { lines.last_mut().unwrap().push((b, bold, size, color)); }
                x += wd;
            }
        }
    }
    lines
}

fn draw_table(doc: &mut Doc, rows: &[Vec<Cell>]) {
    let ncol = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if ncol == 0 { return; }
    let total = PW - 2.0 * M;
    let pad = 3.0;
    // column widths: the given percentages, the rest shared by how much text each column has
    let mut fixed = vec![None; ncol];
    for r in rows { for (i, c) in r.iter().enumerate() { if let Some(w) = c.width { fixed[i] = Some(w / 100.0 * total); } } }
    let natural: Vec<f32> = (0..ncol).map(|i| rows.iter().filter_map(|r| r.get(i)).map(|c| {
        let t: String = c.runs.iter().map(|r| r.text.as_str()).collect();
        width(&encode(&t), c.header, BODY).min(220.0) + 2.0 * pad
    }).fold(20.0f32, f32::max)).collect();
    let used: f32 = fixed.iter().flatten().sum();
    let free_nat: f32 = (0..ncol).filter(|&i| fixed[i].is_none()).map(|i| natural[i]).sum();
    let widths: Vec<f32> = (0..ncol).map(|i| fixed[i].unwrap_or_else(|| if free_nat > 0.0 { (total - used).max(20.0) * natural[i] / free_nat } else { 20.0 })).collect();
    let scale = total / widths.iter().sum::<f32>().max(1.0);
    let widths: Vec<f32> = widths.iter().map(|w| w * scale).collect();
    for r in rows {
        let laid: Vec<_> = r.iter().enumerate().map(|(i, c)| {
            let fg = if c.header { (1.0, 1.0, 1.0) } else { (0.07, 0.07, 0.07) };
            wrap(&c.runs, widths[i] - 2.0 * pad, (c.header || c.key, BODY, fg))
        }).collect();
        let lh = BODY * 1.25;
        let h = r.iter().zip(&laid).map(|(c, l)| if c.boxes > 0 { 14.0 } else { l.len() as f32 * lh }).fold(lh, f32::max) + 2.0 * pad;
        doc.need(h);
        let mut x = M;
        for (i, c) in r.iter().enumerate() {
            let w = widths[i];
            let fill = if c.header { Some((0.12, 0.16, 0.27)) } else if c.key { Some((0.93, 0.94, 0.96)) } else { None };
            doc.rect(x, doc.y - h, w, h, fill, Some((0.72, 0.74, 0.78)));
            if c.boxes > 0 {          // condition monitor: one square per box
                for k in 0..c.boxes { doc.rect(x + pad + k as f32 * 12.0, doc.y - pad - 10.0, 9.0, 9.0, None, Some((0.1, 0.1, 0.1))); }
            } else {
                let mut ty = doc.y - pad - BODY;
                for line in &laid[i] {
                    let mut tx = x + pad;
                    for (b, bold, size, color) in line { doc.text(tx, ty, b, *bold, *size, *color); tx += width(b, *bold, *size); }
                    ty -= lh;
                }
            }
            x += w;
        }
        doc.y -= h;
    }
    doc.y -= 4.0;
}

/// The PDF file's bytes for the sheet HTML.
pub fn sheet_pdf(html: &str, title: &str, creator: &str) -> Vec<u8> {
    let mut doc = Doc::new();
    for b in parse(html) {
        match b {
            Block::H1(t) => { doc.need(26.0); let e = encode(&t); doc.text(M, doc.y - 18.0, &e, true, 18.0, (0.65, 0.16, 0.11)); doc.y -= 26.0; }
            Block::H2(t) => {
                doc.need(30.0);
                doc.y -= 6.0;
                doc.rect(M, doc.y - 16.0, PW - 2.0 * M, 16.0, Some((0.65, 0.16, 0.11)), None);
                let e = encode(&t);
                doc.text(M + 5.0, doc.y - 12.0, &e, true, 11.0, (1.0, 1.0, 1.0));
                doc.y -= 20.0;
            }
            Block::P(runs) => {
                let lines = wrap(&runs, PW - 2.0 * M, (false, BODY, (0.07, 0.07, 0.07)));
                for line in lines {
                    doc.need(BODY * 1.3);
                    let mut x = M;
                    for (b, bold, size, color) in &line { doc.text(x, doc.y - BODY, b, *bold, *size, *color); x += width(b, *bold, *size); }
                    doc.y -= BODY * 1.3;
                }
                doc.y -= 3.0;
            }
            Block::Table(rows) => draw_table(&mut doc, &rows),
        }
    }
    let pages = doc.finish();
    // ---- PDF objects: 1 catalog, 2 pages, 3 Helvetica, 4 Helvetica-Bold, 5 info, then per page: page + content
    let mut objs: Vec<Vec<u8>> = vec![];
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 6 + 2 * i)).collect();
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len()).into_bytes());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
    let pstr = |s: &str| { let b = encode(s); let mut o = String::from("("); for c in b { match c { b'(' | b')' | b'\\' => { o.push('\\'); o.push(c as char); } 32..=126 => o.push(c as char), _ => o += &format!("\\{c:03o}") } } o + ")" };
    objs.push(format!("<< /Title {} /Creator {} /Producer {} >>", pstr(title), pstr(creator), pstr(creator)).into_bytes());
    for (i, content) in pages.iter().enumerate() {
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PW} {PH}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>", 7 + 2 * i).into_bytes());
        let mut s = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        s.extend_from_slice(content.as_bytes());
        s.extend_from_slice(b"\nendstream");
        objs.push(s);
    }
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![];
    for (k, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", k + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets { out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}
