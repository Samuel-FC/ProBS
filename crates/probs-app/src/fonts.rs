//! The UI fonts: Inter for text and JetBrains Mono for numbers and timecodes,
//! as in the mockups (ADR-014).
//!
//! Both are SIL OFL 1.1 and compiled into the binary. The files, their licence
//! texts and where they came from are in `assets/fonts/`. egui's own fonts stay
//! in each family as fallbacks, for symbols and icons the bundled fonts lack.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId};

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMonoNL-Regular.ttf");

/// Font names as registered in [`FontDefinitions::font_data`].
const INTER: &str = "Inter";
const INTER_SEMIBOLD_NAME: &str = "Inter SemiBold";
const MONO: &str = "JetBrains Mono NL";

/// The family name of the semibold UI font, for titles and emphasis.
const SEMIBOLD_FAMILY: &str = "semibold";

/// egui's `strong()` only brightens the colour; this is the real bold face.
pub(crate) fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD_FAMILY.into()))
}

/// The monospaced font, for numbers, versions and timecodes.
pub(crate) fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// egui's default fonts with ours in front of each family.
pub(crate) fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (INTER, INTER_REGULAR),
        (INTER_SEMIBOLD_NAME, INTER_SEMIBOLD),
        (MONO, JETBRAINS_MONO),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    let fallbacks = |family: &FontFamily, fonts: &FontDefinitions| {
        fonts.families.get(family).cloned().unwrap_or_default()
    };
    let proportional = fallbacks(&FontFamily::Proportional, &fonts);
    let monospace = fallbacks(&FontFamily::Monospace, &fonts);

    let chain = |first: &[&str], rest: &[String]| -> Vec<String> {
        first
            .iter()
            .map(|name| (*name).to_owned())
            .chain(rest.iter().cloned())
            .collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, chain(&[INTER], &proportional));
    fonts.families.insert(
        FontFamily::Name(SEMIBOLD_FAMILY.into()),
        chain(&[INTER_SEMIBOLD_NAME, INTER], &proportional),
    );
    // Inter after JetBrains Mono: a symbol missing from the mono font then
    // still matches the surrounding UI text.
    fonts
        .families
        .insert(FontFamily::Monospace, chain(&[MONO, INTER], &monospace));
    fonts
}

#[cfg(test)]
mod tests {
    use egui::FontFamily;

    use super::*;

    #[test]
    fn our_fonts_come_first_and_egui_fonts_stay_as_fallbacks() {
        let fonts = definitions();
        let family = |family: FontFamily| fonts.families[&family].clone();

        let proportional = family(FontFamily::Proportional);
        assert_eq!(proportional[0], INTER);
        assert!(proportional.len() > 1, "egui's fallbacks were dropped");

        assert_eq!(family(FontFamily::Monospace)[0], MONO);
        assert_eq!(
            family(FontFamily::Name(SEMIBOLD_FAMILY.into()))[0],
            INTER_SEMIBOLD_NAME
        );

        // Every name in every family must point at loaded font data.
        for names in fonts.families.values() {
            for name in names {
                assert!(fonts.font_data.contains_key(name), "{name} is not loaded");
            }
        }
    }
}
