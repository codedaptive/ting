//! `extension_language`: one lookup in `EXTENSION_MAP`.

use super::EXTENSION_MAP;
use shared_model::Language;

/// The language `EXTENSION_MAP` gives a lowercase, dotted extension, if any.
pub(super) fn extension_language(ext: &str) -> Option<Language> {
    EXTENSION_MAP
        .iter()
        .find(|(known, _)| *known == ext)
        .map(|(_, language)| *language)
}
