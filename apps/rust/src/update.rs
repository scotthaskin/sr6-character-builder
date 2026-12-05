//! Updating the desktop app from its GitHub releases (user's choice, Dec 2026: "Option A"). After the window opens (if
//! Help > Check for updates at start is on) and on Help > Check for updates now, a background thread asks GitHub for the
//! latest release. If it's newer, the app offers it: Update now downloads this platform's file of that release, checks it
//! against the release's SHA256SUMS.txt, and swaps it in for the running program (Windows can't overwrite a running
//! .exe, so that one is renamed out of the way first and removed at the next start); then Restart now. Nothing is
//! installed without asking. The web app doesn't use this (it's always the version served).
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const REPO: &str = "scotthaskin/sr6-character-builder";

/// what the update check / download has come to; the app shows it (`take_event`) and the page is redrawn (`notify`)
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// a newer release: its version and page
    Available { version: String, page: String },
    /// this is the newest (only reported for a check asked for by hand)
    UpToDate,
    /// downloaded, checked and in place: restart to use it
    Installed { version: String },
    /// something went wrong (a check at start stays quiet about it)
    Failed { what: String, page: String },
}

static EVENT: Mutex<Option<Event>> = Mutex::new(None);
static NOTIFY: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);
static BUSY: Mutex<bool> = Mutex::new(false);

/// how the window gets told to draw again when the background work is done
pub fn set_notify(f: impl Fn() + Send + 'static) { if let Ok(mut n) = NOTIFY.lock() { *n = Some(Box::new(f)); } }
/// the latest news for the app, once
pub fn take_event() -> Option<Event> { EVENT.lock().ok()?.take() }
fn post(e: Event) {
    if let Ok(mut x) = EVENT.lock() { *x = Some(e); }
    if let Ok(n) = NOTIFY.lock() { if let Some(f) = n.as_ref() { f(); } }
}
fn busy(on: bool) -> bool {
    let mut b = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    if on && *b { return false; }
    *b = on;
    true
}

/// "v0.4.10" / "0.4.10" -> [0, 4, 10]
pub fn parse_version(v: &str) -> Vec<u64> { v.trim().trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect() }
pub fn newer(remote: &str, current: &str) -> bool { parse_version(remote) > parse_version(current) }

/// this platform's file in a release, if there is one
pub fn asset_name(version: &str) -> Option<String> {
    if cfg!(windows) { Some(format!("SR6CharacterBuilder-{version}-windows.exe")) }
    else if cfg!(target_os = "linux") { Some(format!("SR6CharacterBuilder-{version}-linux.tar.gz")) }
    else { None }
}

/// the checksum listed for `file` in a SHA256SUMS.txt
pub fn sum_for(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|l| { let (h, n) = l.split_once(char::is_whitespace)?; (n.trim().trim_start_matches('*') == file).then(|| h.trim().to_lowercase()) })
}
pub fn sha256_hex(data: &[u8]) -> String { Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect() }

fn get(url: &str) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    let agent = ureq::AgentBuilder::new().tls_connector(std::sync::Arc::new(native_tls::TlsConnector::new().map_err(|e| e.to_string())?)).build();
    #[cfg(not(windows))]
    let agent = ureq::AgentBuilder::new().build();
    let resp = agent.get(url).set("User-Agent", "SR6CharacterBuilder-update-check").set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(120)).call().map_err(|e| e.to_string())?;
    let mut buf = vec![];
    resp.into_reader().take(200 << 20).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

/// the latest release: (version, its page, its files by name -> download address)
fn latest() -> Result<(String, String, Vec<(String, String)>), String> {
    let j: Value = serde_json::from_slice(&get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))?).map_err(|e| e.to_string())?;
    let version = j["tag_name"].as_str().ok_or("no release found")?.trim_start_matches('v').to_string();
    let page = j["html_url"].as_str().unwrap_or("").to_string();
    let assets = j["assets"].as_array().map(|a| a.iter().filter_map(|x| Some((x["name"].as_str()?.to_string(), x["browser_download_url"].as_str()?.to_string()))).collect()).unwrap_or_default();
    Ok((version, page, assets))
}

pub fn releases_page() -> String { format!("https://github.com/{REPO}/releases/latest") }

/// ask GitHub in the background; `by_hand`: also report "up to date" and errors
pub fn start_check(current: &'static str, by_hand: bool) {
    if !busy(true) { return; }
    std::thread::spawn(move || {
        let e = match latest() {
            Ok((v, page, _)) if newer(&v, current) => Some(Event::Available { version: v, page }),
            Ok(_) => by_hand.then_some(Event::UpToDate),
            Err(e) => by_hand.then(|| Event::Failed { what: format!("Couldn't check for updates: {e}"), page: releases_page() }),
        };
        busy(false);
        if let Some(e) = e { post(e); }
    });
}

/// download, check and put the new version in place of this program, in the background
pub fn start_install(version: String) {
    if !busy(true) { return; }
    std::thread::spawn(move || {
        let r = download(&version).and_then(|bin| install_at(&std::env::current_exe().map_err(|e| e.to_string())?, &bin));
        busy(false);
        post(match r {
            Ok(()) => Event::Installed { version },
            Err(e) => Event::Failed { what: format!("Couldn't update to {version}: {e}\n\nYou can download it from the release page instead."), page: releases_page() },
        });
    });
}

fn download(version: &str) -> Result<Vec<u8>, String> {
    let name = asset_name(version).ok_or("there's no download for this system in the release")?;
    let (v, _, assets) = latest()?;
    if v != version { return Err(format!("the latest release is now {v}")); }
    let url = |n: &str| assets.iter().find(|a| a.0 == n).map(|a| a.1.clone());
    let file = get(&url(&name).ok_or(format!("{name} isn't in the release"))?)?;
    let sums = String::from_utf8_lossy(&get(&url("SHA256SUMS.txt").ok_or("the release has no SHA256SUMS.txt")?)?).to_string();
    let want = sum_for(&sums, &name).ok_or(format!("{name} isn't listed in SHA256SUMS.txt"))?;
    if sha256_hex(&file) != want { return Err("the download doesn't match its checksum (it was damaged or changed): not installed".into()); }
    if name.ends_with(".tar.gz") { unpack(&file) } else { Ok(file) }
}

/// the program out of the Linux .tar.gz
fn unpack(tgz: &[u8]) -> Result<Vec<u8>, String> {
    let mut ar = tar::Archive::new(flate2::read::GzDecoder::new(tgz));
    for e in ar.entries().map_err(|e| e.to_string())? {
        let mut e = e.map_err(|e| e.to_string())?;
        if e.path().map(|p| p.file_name().map(|n| n == "SR6CharacterBuilder").unwrap_or(false)).unwrap_or(false) {
            let mut v = vec![];
            e.read_to_end(&mut v).map_err(|e| e.to_string())?;
            return Ok(v);
        }
    }
    Err("the archive has no SR6CharacterBuilder in it".into())
}

/// where a replaced Windows program is moved to (removed at the next start)
fn old_path(exe: &Path) -> PathBuf { exe.with_extension("old.exe") }

/// put `bin` in place of the program at `exe` (written next to it first, so a failure leaves the old one as it was)
pub fn install_at(exe: &Path, bin: &[u8]) -> Result<(), String> {
    let dir = exe.parent().ok_or("no folder")?;
    let new = dir.join(".SR6CharacterBuilder.update");
    std::fs::write(&new, bin).map_err(|e| format!("can't write in {} ({e})", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755));
    }
    if cfg!(windows) {
        let old = old_path(exe);
        let _ = std::fs::remove_file(&old);
        std::fs::rename(exe, &old).map_err(|e| { let _ = std::fs::remove_file(&new); format!("can't replace the program ({e})") })?;
        if let Err(e) = std::fs::rename(&new, exe) { let _ = std::fs::rename(&old, exe); return Err(format!("can't replace the program ({e})")); }
    } else {
        std::fs::rename(&new, exe).map_err(|e| { let _ = std::fs::remove_file(&new); format!("can't replace the program ({e})") })?;
    }
    Ok(())
}

/// at start: remove what a Windows update left behind
pub fn clean_up() { if let Ok(exe) = std::env::current_exe() { let _ = std::fs::remove_file(old_path(&exe)); } }

/// start the (new) program again; the caller then quits
pub fn restart() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_compare() {
        assert!(newer("v0.4.10", "0.4.9") && newer("0.5.0", "0.4.99") && !newer("0.4.7", "0.4.7") && !newer("v0.4.6", "0.4.7"));
    }
    #[test]
    fn checksums_and_names() {
        let sums = "aa11  SR6CharacterBuilder-0.4.8-windows.exe\nBB22  SR6CharacterBuilder-0.4.8-linux.tar.gz\n";
        assert_eq!(sum_for(sums, "SR6CharacterBuilder-0.4.8-linux.tar.gz").as_deref(), Some("bb22"));
        assert_eq!(sum_for(sums, "nope"), None);
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        if cfg!(target_os = "linux") { assert_eq!(asset_name("0.4.8").as_deref(), Some("SR6CharacterBuilder-0.4.8-linux.tar.gz")); }
    }
    #[test]
    fn replaces_the_program_in_place() {
        let dir = std::env::temp_dir().join(format!("sr6upd{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("SR6CharacterBuilder");
        std::fs::write(&exe, b"old").unwrap();
        install_at(&exe, b"new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert!(!dir.join(".SR6CharacterBuilder.update").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn unpacks_the_linux_archive() {
        let mut tgz = vec![];
        {
            let gz = flate2::write::GzEncoder::new(&mut tgz, flate2::Compression::fast());
            let mut b = tar::Builder::new(gz);
            let mut h = tar::Header::new_gnu();
            h.set_size(4); h.set_mode(0o755); h.set_cksum();
            b.append_data(&mut h, "SR6CharacterBuilder", &b"prog"[..]).unwrap();
            b.into_inner().unwrap().finish().unwrap();
        }
        assert_eq!(unpack(&tgz).unwrap(), b"prog");
    }
}
