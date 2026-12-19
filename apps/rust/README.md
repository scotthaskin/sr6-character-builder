# Shadowrun 6E Character Builder: Rust version (Tauri window, TypeScript front end)

The reference implementation (third after a Python / PySide6 app and a C++ / Qt port, which were frozen at 0.3.1 and
aren't in this repository; mentions of `rules.py` / `gui.py` below refer to them). Reads `../../shared/sr6data.json`.

Status (built in stages, like the C++ port):
1. **Rules engine**: done. `src/rules.rs` ports `../python-qt/sr6/rules.py` (by way of `../cpp-qt/src/rules.cpp`);
   `src/value.rs` is a dynamic value `V` with Python semantics (int vs float, `round()`, `str()` of floats, `PySum` =
   Python 3.12+ `sum()`), value semantics (no shared references: build a dict fully before inserting it).
2. **Pages**: done, first with egui, then Slint, now (Nov 2026, the user's choice) **Tauri 2 with a TypeScript front end**.
   The pages stay plain Rust functions in immediate-mode style (`src/gui/pages.rs`, same structure as gui.py): they call
   `ui.label()`, `ui.spin()`, `ui.button()`... on `src/gui/ui.rs`'s `Ui`, which builds a tree (blocks of side-by-side
   columns > framed / plain panels > lines or grid rows > cells). `App::view()` (`src/gui/mod.rs`) turns the page, the
   top dialog, the summary strip and the page list into JSON (dropdown option lists in one shared table), and
   `web/src/main.ts` draws it as HTML: grids as tables, native dropdowns (typed-text ones as inputs with a datalist),
   number boxes, tooltips (`title`), the gear catalog / pickers as lists, the character sheet as the real sheet HTML in a
   frame, an HTML menu bar with the same shortcuts. A small virtual DOM patches the page in place, so a field being
   typed in keeps its focus. Every input cell has a running id (dialogs from `DLG_BASE`); the front end sends
   `event({t: "Edit", a: [id, text]})` / `Click` / `Dbl` / `List` / `ListDbl` and Rust runs the page function once more
   with that event pending, so the widget with that id applies it where the page code checks it. Commands
   (`src/gui/desktop.rs`): `view`, `event`, `menu`, `commit` (sent by the front end COMMIT_DELAY after the last change,
   for the career spending check); all answer with the whole view, run one after another (a promise chain), and are
   async so the file dialogs (tauri-plugin-dialog) can block. Clipboard: tauri-plugin-clipboard-manager. Closing with
   unsaved changes asks first (CloseRequested → the save question, `refresh` event).
3. **Sheet, exports, packaging**: done. `src/sheet.rs` (sheet HTML), `src/foundry.rs` (Foundry VTT export for shadowrun6-eden, untested) and `src/roll20.rs` match the Python app exactly
   (checked against the Python app by the parity test until the freeze). `src/pdf.rs` lays the sheet HTML out as an A4 PDF itself (standard Helvetica fonts, metrics
   in `src/pdf_metrics.rs`); the Character Sheet page draws the same blocks; Print opens the HTML sheet in the browser.
   `build_all.sh` bumps the version in `Cargo.toml`, builds the front end once, then runs the spreadsheet comparison + interaction
   tests (profile `quick`: no LTO, opt-level 1) and both platform builds (thin LTO) at the same time, each in its own
   target folder (`target/host`, `target/win`, `target/linux`: cargo locks a target folder, so a shared one made them
   wait for each other), and copies the programs only when all three succeed (about 2 min; 6.5 min with empty
   folders):
   - `build_windows.sh`: one self-contained `SR6CharacterBuilder.exe` (16 MB), cross-compiled for the MSVC target with
     cargo-xwin (Microsoft CRT / Windows SDK libraries downloaded into `.toolchain/xwin`; the build accepts their license
     with `XWIN_ACCEPT_LICENSE=1`, as the user chose) and rust-lld, so the WebView2 loader is linked in statically;
     icon and version info through MinGW's windres (`RC_x86_64_pc_windows_msvc`). Only system DLLs. Needs the
     WebView2 runtime (built into Windows 10 / 11; Wine has none, so under Wine it starts and reports that).
   - `build_linux.sh`: one `SR6CharacterBuilder` binary (14 MB) for glibc 2.28+ (cargo-zigbuild) that needs GTK 3
     and WebKitGTK 4.1 at run time (`libwebkit2gtk-4.1-0`: Ubuntu 22.04+, Debian 12+, Fedora 36+).
   Both end in `<repo>/target/rust/<platform>/`.

## Build and test

Everything is in `.toolchain/` (git-ignored, no sudo):

```bash
T=.toolchain; curl -sSf -o $T/rustup-init https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init && chmod +x $T/rustup-init
RUSTUP_HOME=$T/rustup CARGO_HOME=$T/cargo $T/rustup-init -y --no-modify-path --profile minimal --default-toolchain 1.93.1 --target x86_64-pc-windows-msvc
python3 -m venv $T/venv && $T/venv/bin/pip install ziglang cargo-zigbuild cargo-xwin
curl -sSfO https://nodejs.org/dist/latest-v22.x/node-v22.23.5-linux-x64.tar.xz && tar xf node-v22*.tar.xz -C $T && mv $T/node-v22*-linux-x64 $T/node
tools/setup_linux_sys.sh          # pkg-config stand-in + links to the installed GTK / WebKitGTK libraries (no -dev packages here)
```
`build.rs` builds the front end (`web/`: TypeScript 5.9 checked with `tsc --noEmit`, bundled by esbuild into
`web/dist/`) with that Node, then tauri-build embeds it (`tauri.conf.json`, `capabilities/`).
The Windows build also uses MinGW's windres (`gcc-mingw-w64-x86-64`, already here) and `llvm-rc` (LLVM 21, here).

```bash
export RUSTUP_HOME=$PWD/.toolchain/rustup PATH=$PWD/.toolchain/linux-sys/bin:$PWD/.toolchain/cargo/bin:$PATH
cargo build --profile quick
../../builder/venv/bin/python tests/test_vs_spreadsheet.py 40 1 target/quick/sr6compute   # rules vs the LibreOffice-calculated spreadsheet
cargo test --profile quick --lib         # drives the app through its widgets and dialogs (the front end's event path, no window)
GDK_BACKEND=x11 xvfb-run -a target/quick/SR6CharacterBuilder [file.sr6]   # see below
```

To look at the window under Xvfb, set `GDK_BACKEND=x11`: GTK otherwise opens on the desktop's Wayland socket
(`$XDG_RUNTIME_DIR/wayland-0`) even without `WAYLAND_DISPLAY`, i.e. on the real screen. Screenshots: `import -window
root`; driving it: xdotool (give the window X focus first).

This is the reference app (the Python and C++ apps are frozen since Nov 2026): a formula change in `builder/build.py` /
`career.py` needs the same change in `src/rules.rs`, checked by `tests/test_vs_spreadsheet.py` (0 differences). Where the
old Python code called `sum()`, `pysum()` / `PySum` keeps the float results identical.