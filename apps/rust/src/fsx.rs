//! File access for both builds. The desktop app uses the file system. The web app (WebAssembly in a browser) has none:
//! there, files live in memory, and paths say what happens to them:
//! - `/upload/<name>`: a file the user picked in the browser (put there by `stage()`, read by the app);
//! - `/download/<name>`: writing one hands it to the browser as a download;
//! - `/open/<name>`: writing one opens it in a new browser tab (the printable sheet);
//! - `/local/<name>`: kept in the browser's local storage (settings), restored at start with `stage()`.
//! What the browser has to do is collected in an outbox (`take_outbox()`), sent with each answer.

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn read_to_string(p: &str) -> std::io::Result<String> { std::fs::read_to_string(p) }
    pub fn read(p: &str) -> std::io::Result<Vec<u8>> { std::fs::read(p) }
    pub fn write(p: &str, data: impl AsRef<[u8]>) -> std::io::Result<()> {
        if let Some(d) = std::path::Path::new(p).parent() { if !d.as_os_str().is_empty() { let _ = std::fs::create_dir_all(d); } }
        std::fs::write(p, data)
    }
    pub fn rename(from: &str, to: &str) -> std::io::Result<()> { std::fs::rename(from, to) }
    /// let go of a file read into memory (web app only)
    pub fn remove(_p: &str) {}
    /// where a file that was opened is saved again
    pub fn save_path(opened: &str) -> String { opened.to_string() }
    /// open a file with the system's browser / viewer
    pub fn open_external(p: &str) -> std::io::Result<()> {
        #[cfg(windows)] { std::process::Command::new("cmd").args(["/C", "start", "", p]).spawn().map(|_| ()) }
        #[cfg(target_os = "macos")] { std::process::Command::new("open").arg(p).spawn().map(|_| ()) }
        #[cfg(not(any(windows, target_os = "macos")))] { std::process::Command::new("xdg-open").arg(p).spawn().map(|_| ()) }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use std::collections::HashMap;
    use std::io::{Error, ErrorKind};
    use std::sync::Mutex;

    static STORE: Mutex<Option<HashMap<String, Vec<u8>>>> = Mutex::new(None);
    /// what the browser has to do: (action "download" / "open" / "store", name or path, contents)
    static OUTBOX: Mutex<Vec<(String, String, Vec<u8>)>> = Mutex::new(Vec::new());

    fn with<R>(f: impl FnOnce(&mut HashMap<String, Vec<u8>>) -> R) -> R {
        let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
        f(g.get_or_insert_with(HashMap::new))
    }
    fn name_of(p: &str) -> String { p.rsplit('/').next().unwrap_or(p).to_string() }

    pub fn read(p: &str) -> std::io::Result<Vec<u8>> {
        with(|s| s.get(p).cloned()).ok_or_else(|| Error::new(ErrorKind::NotFound, format!("{} isn't open", name_of(p))))
    }
    pub fn read_to_string(p: &str) -> std::io::Result<String> {
        String::from_utf8(read(p)?).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }
    pub fn write(p: &str, data: impl AsRef<[u8]>) -> std::io::Result<()> {
        let data = data.as_ref().to_vec();
        let mut out = OUTBOX.lock().unwrap_or_else(|e| e.into_inner());
        if p.ends_with(".tmp") { drop(out); with(|s| { s.insert(p.to_string(), data); }); return Ok(()); }   // saved, then renamed
        if p.starts_with("/download/") { out.push(("download".into(), name_of(p), data)); }
        else if p.starts_with("/open/") { out.push(("open".into(), name_of(p), data)); }
        else {
            if p.starts_with("/local/") { out.push(("store".into(), p.to_string(), data.clone())); }
            with(|s| { s.insert(p.to_string(), data); });
        }
        Ok(())
    }
    pub fn remove(p: &str) { with(|s| { s.remove(p); }); }
    pub fn rename(from: &str, to: &str) -> std::io::Result<()> {
        let data = with(|s| s.remove(from)).ok_or_else(|| Error::new(ErrorKind::NotFound, from.to_string()))?;
        write(to, data)
    }
    pub fn save_path(opened: &str) -> String {
        match opened.strip_prefix("/upload/") { Some(n) => format!("/download/{n}"), None => opened.to_string() }
    }
    pub fn open_external(_p: &str) -> std::io::Result<()> { Ok(()) }          // writing to /open/ already opens it
    /// a file the user picked (or a setting restored from local storage)
    pub fn stage(path: &str, data: Vec<u8>) { with(|s| { s.insert(path.to_string(), data); }); }
    pub fn take_outbox() -> Vec<(String, String, Vec<u8>)> { std::mem::take(&mut *OUTBOX.lock().unwrap_or_else(|e| e.into_inner())) }
}

pub use imp::*;
