// Builds the TypeScript front end (web/ -> web/dist, with the Node in .toolchain/node or on PATH), then lets
// tauri-build embed it, plus the Windows icon and version info (tauri.conf.json).
use std::path::Path;
use std::process::Command;

fn main() {
    // the web app (WebAssembly) has no window to embed into: its page is built by web/build_web.sh
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") { return; }
    for p in ["web/src", "web/classic.css", "web/index.html", "web/style.css", "web/package.json", "web/tsconfig.json", "tauri.conf.json", "capabilities"] {
        println!("cargo:rerun-if-changed={p}");
    }
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let node_bin = Path::new(&dir).join(".toolchain/node/bin");
    let path = format!("{}:{}", node_bin.display(), std::env::var("PATH").unwrap_or_default());
    let npm = |args: &[&str]| {
        let ok = Command::new("npm").args(args).current_dir(Path::new(&dir).join("web")).env("PATH", &path).status().map(|s| s.success()).unwrap_or(false);
        assert!(ok, "npm {} failed in web/ (Node 22 is needed: see README.md)", args.join(" "));
    };
    println!("cargo:rerun-if-env-changed=SR6_WEB_BUILT");
    if std::env::var("SR6_WEB_BUILT").is_err() {          // build_all.sh builds it once before the parallel builds
        if !Path::new(&dir).join("web/node_modules").exists() { npm(&["ci", "--no-audit", "--no-fund"]); }
        npm(&["run", "build", "--silent"]);
    }
    tauri_build::build();
}
