//! `cargo xtask notices [--check]`: the third-party licences shown in About
//! ProBS → Licences, generated with cargo-about from `about.toml` and
//! `packaging/notices.hbs` into `crates/probs-app/assets/THIRD_PARTY_LICENSES.txt`.
//!
//! `--check` fails when the committed file is stale (CI runs it), so a new or
//! updated dependency cannot ship without its licence.

use std::process::Command;

use anyhow::{Context as _, Result, bail};

use crate::util::{Args, root};

/// The generated file, relative to the repo root.
pub const OUTPUT: &str = "crates/probs-app/assets/THIRD_PARTY_LICENSES.txt";

pub fn run(mut args: Args) -> Result<()> {
    let check = args.flag("--check");
    args.finish()?;

    let root = root();
    let out = Command::new("cargo")
        .current_dir(&root)
        .args([
            "about",
            "generate",
            "--manifest-path",
            "crates/probs-app/Cargo.toml",
            "--config",
            "about.toml",
            // Only the crate sources on disk: the same output on every machine.
            "--offline",
            "--locked",
            "--fail",
            "packaging/notices.hbs",
        ])
        .output()
        .context("could not run cargo-about: install it with `brew install cargo-about`")?;
    if !out.status.success() {
        bail!(
            "cargo about failed:\n{}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let generated = normalize(&String::from_utf8(out.stdout)?);
    let path = root.join(OUTPUT);
    let current = std::fs::read_to_string(&path).unwrap_or_default();

    if check {
        if current != generated {
            bail!("{OUTPUT} is out of date: run `cargo xtask notices` and commit the result");
        }
        println!("{OUTPUT} is up to date");
    } else if current == generated {
        println!("{OUTPUT} is unchanged");
    } else {
        std::fs::write(&path, generated)?;
        println!("wrote {OUTPUT}");
    }
    Ok(())
}

/// Unix line endings and no trailing spaces, whatever the crates ship.
fn normalize(text: &str) -> String {
    let mut out: String = text
        .replace("\r\n", "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn normalize_strips_crlf_and_trailing_spaces() {
        assert_eq!(super::normalize("a  \r\nb\n"), "a\nb\n");
    }
}
