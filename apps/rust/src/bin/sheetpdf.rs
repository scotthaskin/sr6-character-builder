//! Test aid: sheetpdf character.sr6 out.pdf (and out.html) without the window
use sr6::{pdf, rules, sheet};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    rules::load_data_text(include_str!("../../../../shared/sr6data.json")).unwrap();
    let ch = if a[1] == "example" { rules::example_character() } else { rules::load(&a[1]).unwrap() };
    let r = rules::compute(&ch);
    let html = sheet::html_sheet(&ch, &r, "test");
    std::fs::write(format!("{}.html", a[2]), &html).unwrap();
    std::fs::write(&a[2], pdf::sheet_pdf(&html, ch["name"].s(), "test")).unwrap();
}
