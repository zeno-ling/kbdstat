//! kbdstat — local keyboard "hotzone" analyzer.
//! `kbdstat run`    capture evdev key presses (positional only, never content)
//! `kbdstat report` analyze and print layout suggestions

mod capture;
mod report;
mod store;

use anyhow::Result;
use std::path::PathBuf;

fn state_path() -> PathBuf {
    let state = std::env::var("XDG_STATE_HOME")
        .unwrap_or_else(|_| format!("{}/.local/state", std::env::var("HOME").unwrap_or_default()));
    PathBuf::from(state).join("kbdstat/counts.json")
}

fn main() -> Result<()> {
    let cmd = std::env::args().nth(1).unwrap_or_default();
    match cmd.as_str() {
        "run" => capture::run(&state_path()),
        "report" => {
            report::print(&store::Store::load(&state_path())?.counts);
            Ok(())
        }
        _ => {
            eprintln!("usage: kbdstat run|report");
            std::process::exit(2);
        }
    }
}
