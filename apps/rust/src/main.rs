//! Shadowrun 6E Character Builder, Rust version: a Tauri window with a TypeScript front end (web/). The rules data is
//! built into the program.
#![cfg_attr(windows, windows_subsystem = "windows")]
use sr6::rules;

static DATA: &str = include_str!("../../../shared/sr6data.json");

fn main() {
    rules::load_data_text(DATA).expect("built-in rules data");
    let path = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    sr6::gui::desktop::run(path);
}
