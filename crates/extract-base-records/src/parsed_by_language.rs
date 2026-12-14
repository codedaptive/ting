//! `parsed_by_language`: parsed files per language (`Store::parsed_file_counts`), for the languages expected to yield
//! symbols.

use ::shared_model::Language;

use crate::yields_symbols;

/// `(language name, parsed)` from the store's `(language, files, parsed)` counts, in input order, keeping only the
/// languages `yields_symbols` accepts (the fork's `yieldsSymbols`, `src/extraction/grammars.ts`).
pub fn parsed_by_language(counts: Vec<(Language, usize, usize)>) -> Vec<(String, usize)> {
    counts
        .into_iter()
        .filter(|(language, _, _)| yields_symbols(*language))
        .map(|(language, _, parsed)| (language.as_str().to_string(), parsed))
        .collect()
}
