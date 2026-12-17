//! `fts_phrases`: the phrase list the fork's `searchNodesFTS` builds from the query text (queries.ts:2150-2158).

use shared_text::is_js_whitespace;

/// The terms of the FTS query for `text`, in order: every `::` read as whitespace (a Rust/C++/Ruby qualifier, #173),
/// the FTS5 specials `' " * ( ) : ^` removed, split on whitespace, empty terms and the boolean operators
/// `AND OR NOT NEAR` (any ASCII case) dropped. The fork matches each term as the prefix phrase `"term"*` and ORs
/// them; an empty list means no FTS query (no candidates).
///
/// A term may hold no FTS5 token at all (`->`, `-`): it is kept, as the fork keeps it. FTS5 reads such a phrase as
/// matching nothing, without an error, so the other terms still match (R4 of the design note, probed on SQLite 3.54's
/// FTS5; the fork's built CLI was not available to probe).
pub fn fts_phrases(text: &str) -> Vec<String> {
    let cleaned: String = text
        .replace("::", " ")
        .chars()
        .filter(|c| !matches!(c, '\'' | '"' | '*' | '(' | ')' | ':' | '^'))
        .collect();
    cleaned
        .split(is_js_whitespace)
        .filter(|term| !term.is_empty())
        .filter(|term| {
            !["AND", "OR", "NOT", "NEAR"]
                .iter()
                .any(|op| term.eq_ignore_ascii_case(op))
        })
        .map(str::to_string)
        .collect()
}
