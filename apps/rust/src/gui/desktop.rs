//! The window: Tauri 2 with the TypeScript front end in web/ (built into web/dist and embedded in the program). The
//! front end calls four commands, each answering with the whole view (App::view): `view`, `event` (an edit / click on a
//! widget, by id), `menu` and `commit` (sent COMMIT_DELAY after the last change). File dialogs run on Tauri's worker
//! threads (the commands are async), so they can block.
use super::*;
use std::sync::Mutex;
use tauri::{Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

struct Shared(Mutex<App>);

/// file dialogs and the clipboard, through the Tauri plugins
struct Host { h: tauri::AppHandle }
impl Files for Host {
    fn open(&self, dir: &str) -> Option<String> {
        self.h.dialog().file().set_directory(dir).add_filter("Shadowrun 6E character", &["sr6"]).add_filter("JSON", &["json"])
            .blocking_pick_file().and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string())
    }
    fn open_kind(&self, dir: &str, filter: &str, ext: &str) -> Option<String> {
        self.h.dialog().file().set_directory(dir).add_filter(filter, &[ext])
            .blocking_pick_file().and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string())
    }
    fn save(&self, dir: &str, name: &str, filter: &str, ext: &str) -> Option<String> {
        self.h.dialog().file().set_directory(dir).set_file_name(name).add_filter(filter, &[ext])
            .blocking_save_file().and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string())
    }
    fn pick_dir(&self, dir: &str) -> Option<String> {
        self.h.dialog().file().set_directory(dir).blocking_pick_folder().and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string())
    }
    fn copy(&self, text: &str) { let _ = self.h.clipboard().write_text(text); }
}

/// the answer to every command: the view, with the window title set and the program ended if asked
fn answer(app: &mut App, h: &tauri::AppHandle) -> serde_json::Value {
    let v = app.view();
    if let Some(w) = h.get_webview_window("main") {
        let t = v["title"].as_str().unwrap_or(APP_NAME);
        if w.title().map(|x| x != t).unwrap_or(true) { let _ = w.set_title(t); }
    }
    if app.quit { h.exit(0); }
    v
}
fn with_app(st: &tauri::State<'_, Shared>, h: &tauri::AppHandle, f: impl FnOnce(&mut App)) -> serde_json::Value {
    let mut a = st.0.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut a);
    answer(&mut a, h)
}

#[tauri::command]
async fn view(st: tauri::State<'_, Shared>, h: tauri::AppHandle) -> Result<serde_json::Value, String> { Ok(with_app(&st, &h, |_| {})) }
#[tauri::command]
async fn event(ev: Ev, st: tauri::State<'_, Shared>, h: tauri::AppHandle) -> Result<serde_json::Value, String> { Ok(with_app(&st, &h, |a| a.event(ev))) }
#[tauri::command]
async fn menu(m: String, st: tauri::State<'_, Shared>, h: tauri::AppHandle) -> Result<serde_json::Value, String> {
    Ok(with_app(&st, &h, |a| { a.menu(&m); a.after_change(); }))
}
#[tauri::command]
async fn commit(st: tauri::State<'_, Shared>, h: tauri::AppHandle) -> Result<serde_json::Value, String> { Ok(with_app(&st, &h, |a| a.commit_now())) }

/// Open the window and run until it's closed
pub fn run(path: Option<String>) {
    let app = App::new(path);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Shared(Mutex::new(app)))
        .setup(|a| {
            let h = a.handle().clone();
            let st = a.state::<Shared>();
            let mut app = st.0.lock().unwrap();
            app.files = Some(Box::new(Host { h: h.clone() }));
            // updates (src/update.rs): tidy up after one, then look for a newer release in the background
            crate::update::clean_up();
            let hh = h.clone();
            crate::update::set_notify(move || { let _ = hh.emit("refresh", ()); });
            if app.settings.check_updates && !cfg!(debug_assertions) && std::env::var("SR6_NO_UPDATE_CHECK").is_err() {
                crate::update::start_check(APP_VERSION, false);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![view, event, menu, commit])
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                let st = w.state::<Shared>();
                let mut a = st.0.lock().unwrap_or_else(|e| e.into_inner());
                if a.dirty && !a.allow_close {          // unsaved changes: ask first (Save / Discard / Cancel)
                    api.prevent_close();
                    if a.dialogs.is_empty() { a.menu("quit"); }
                    let _ = w.emit("refresh", ());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("couldn't start the window");
}
