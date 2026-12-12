//! The translation layer (M1-13). UI text is looked up by key in a catalogue
//! (`locales/en.ftl`), so a Dutch catalogue can be added later without
//! touching the UI code.
//!
//! The catalogue uses the simple-message subset of Fluent syntax
//! (`key = text`, placeables `{ $name }`), so it can move to the `fluent`
//! crate unchanged if plurals or selectors are ever needed.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;

const EN: &str = include_str!("../locales/en.ftl");

fn catalogue() -> &'static HashMap<&'static str, &'static str> {
    static CATALOGUE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    CATALOGUE.get_or_init(|| parse(EN))
}

fn parse(text: &'static str) -> HashMap<&'static str, &'static str> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once(" = "))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect()
}

/// The text for `key`. A missing key shows the key itself (and fails the
/// catalogue test).
pub(crate) fn t(key: &'static str) -> &'static str {
    catalogue().get(key).copied().unwrap_or(key)
}

/// The text for `key` with `{ $name }` placeables filled in.
pub(crate) fn tf(key: &'static str, args: &[(&str, &dyn Display)]) -> String {
    let mut text = t(key).to_owned();
    for (name, value) in args {
        text = text.replace(&format!("{{ ${name} }}"), &value.to_string());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeables_are_filled_in() {
        assert_eq!(tf("scene-default-name", &[("n", &3)]), "Scene 3".to_owned());
    }

    /// Every key used in the source exists in the English catalogue.
    #[test]
    fn every_key_is_in_the_catalogue() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing = Vec::new();
        for entry in std::fs::read_dir(src).unwrap() {
            let path = entry.unwrap().path();
            let code = std::fs::read_to_string(&path).unwrap();
            for call in ["t(\"", "tf(\""] {
                for (i, _) in code.match_indices(call) {
                    let prev = code[..i].chars().last().unwrap_or(' ');
                    if prev.is_alphanumeric() || prev == '_' {
                        continue;
                    }
                    let rest = &code[i + call.len()..];
                    let key = &rest[..rest.find('"').unwrap()];
                    if !catalogue().contains_key(key) {
                        missing.push(format!("{}: {key}", path.display()));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "missing from en.ftl: {missing:#?}");
    }
}
