//! The web app: the same engine and pages as the desktop app, compiled to WebAssembly and run in a browser. The page
//! (web/src/main.ts, built by web/build_web.sh) loads this module, starts it with the rules data, and then sends the
//! same four commands as the desktop window (view, event, menu, commit) through `call`. Each answer is the view plus
//! what only the browser can do: a file the app asked to open (the page shows a file picker, puts the file in with
//! `stage` and answers "picked"), downloads and new tabs (fsx's outbox), settings for local storage, and clipboard text.
use crate::gui::{ui::Ev, App, Files};
use crate::rules;
use serde_json::json;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(s: &str);
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static CLIP: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// what the browser provides: saving is a download (fsx), the clipboard is the page's; opening goes through pick_file
struct Browser;
impl Files for Browser {
    fn open(&self, _dir: &str) -> Option<String> { None }
    fn save(&self, _dir: &str, name: &str, _filter: &str, _ext: &str) -> Option<String> {
        Some(format!("/download/{}", name.rsplit(['/', '\\']).next().unwrap_or(name)))
    }
    fn copy(&self, text: &str) { CLIP.with(|c| *c.borrow_mut() = Some(text.to_string())); }
}

/// a file the user picked, or a setting kept in local storage (`/local/…`), before `start`
#[wasm_bindgen]
pub fn stage(path: &str, data: &[u8]) { crate::fsx::stage(path, data.to_vec()); }

/// the user's rulebook PDFs: forget the ones chosen before
#[wasm_bindgen]
pub fn pdfs_clear() { crate::books::clear(); }
/// a rulebook PDF the user chose, its bytes staged at `path` (/pdf/<name>): the book's title, or "" if it isn't one
#[wasm_bindgen]
pub fn pdf_add(path: &str) -> String { crate::books::add_pdf(path).unwrap_or("").to_string() }

/// start the app with the rules data (shared/sr6data.json)
#[wasm_bindgen]
pub fn start(data: &str) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| error(&format!("SR6 Character Builder: {info}"))));
    rules::load_data_text(data).map_err(|e| JsValue::from_str(&e))?;
    let mut app = App::new(None);
    app.files = Some(Box::new(Browser));
    APP.with(|a| *a.borrow_mut() = Some(app));
    Ok(())
}

/// one command (view / event / menu / commit / picked / unpicked) and its answer: {view, web: {pick, out, clipboard, dirty,
/// need_pdf}} (need_pdf: a rulebook PDF to hand over with `stage` before drawing again)
#[wasm_bindgen]
pub fn call(cmd: &str, arg: &str) -> String {
    APP.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(app) = guard.as_mut() else { return json!({"error": "not started"}).to_string() };
        match cmd {
            "event" => match serde_json::from_str::<Ev>(arg) { Ok(ev) => app.event(ev), Err(e) => error(&format!("bad event {arg}: {e}")) },
            "menu" => { app.menu(arg); app.after_change(); }
            "commit" => app.commit_now(),
            "picked" => { app.file_picked(arg.to_string()); app.after_change(); }
            "unpicked" => { app.pending_open = None; }
            _ => {}
        }
        let view = app.view();
        let pick = app.pending_open.as_ref().map(|(kind, ext, _)| json!({"kind": kind, "ext": ext}));
        let out: Vec<serde_json::Value> = crate::fsx::take_outbox().into_iter()
            .map(|(action, name, data)| json!({"action": action, "name": name, "b64": base64(&data)})).collect();
        let clipboard = CLIP.with(|c| c.borrow_mut().take());
        let need_pdf = crate::books::take_need();
        json!({"view": view, "web": {"pick": pick, "out": out, "clipboard": clipboard, "dirty": app.dirty, "need_pdf": need_pdf}}).to_string()
    })
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}
