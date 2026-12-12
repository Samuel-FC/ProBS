//! Build automation for ProBS, run as `cargo xtask <task>` (alias in
//! `.cargo/config.toml`). Packaging steps live here instead of in shell scripts
//! so they run the same on the dev Mac and in CI. See `docs/RELEASING.md`.

use std::process::ExitCode;

const HELP: &str = "\
Usage: cargo xtask <task>

Tasks:
  bundle                     Build target/dist/ProBS.app (M0-05)
  dist --version <version>   Build the dmg, updater zip and minisign signature (M0-06)
  help                       Show this message";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some(task @ "bundle") => not_yet(task, "M0-05"),
        Some(task @ "dist") => not_yet(task, "M0-06"),
        Some(other) => {
            eprintln!("error: unknown task `{other}`\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

/// Reports a task that is planned but not built yet, and fails so no script
/// mistakes it for a success.
fn not_yet(task: &str, card: &str) -> ExitCode {
    eprintln!("error: `cargo xtask {task}` is not implemented yet (Trello card {card})");
    ExitCode::FAILURE
}
