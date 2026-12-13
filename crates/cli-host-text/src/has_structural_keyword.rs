//! `has_structural_keyword`: the fork's `hasStructuralKeyword`.

use std::sync::OnceLock;

use regex::Regex;

use super::structural_stems::STRUCTURAL_STEMS;
use super::structural_unsegmented::STRUCTURAL_UNSEGMENTED;
use super::structural_words::STRUCTURAL_WORDS;

/// The fork bounds keywords with `(?<![\p{L}\p{N}_])` and `(?![\p{L}\p{N}_])`: JavaScript's `\b` is ASCII-only and
/// can never bound "où" (fork #1126). Rust's regex has no lookaround, so the boundary is a consumed character or
/// the start (end) of the text; `is_match` asks whether any match exists, which is what the lookarounds decide. The
/// class stays outside the case-insensitive group so case folding cannot widen it; a combining mark is not in it.
const NOT_WORD_BEFORE: &str = r"(?:^|[^\p{L}\p{N}_])";
const NOT_WORD_AFTER: &str = r"(?:[^\p{L}\p{N}_]|$)";

/// Whether `prompt` holds an explicit structural keyword in any of the fork's ~29 languages: an exact word, a stem at
/// the start of a word (both case-insensitive), or a substring of an unsegmented script (case-sensitive). A keyword
/// is a strong signal on its own, so the hook fires on it without checking the graph.
pub fn has_structural_keyword(prompt: &str) -> bool {
    static WORDS: OnceLock<Regex> = OnceLock::new();
    static STEMS: OnceLock<Regex> = OnceLock::new();
    static UNSEGMENTED: OnceLock<Regex> = OnceLock::new();
    let words = WORDS.get_or_init(|| {
        Regex::new(&format!(
            "{NOT_WORD_BEFORE}(?i:{}){NOT_WORD_AFTER}",
            STRUCTURAL_WORDS.join("|")
        ))
        .expect("valid regex")
    });
    let stems = STEMS.get_or_init(|| {
        Regex::new(&format!("{NOT_WORD_BEFORE}(?i:{})", STRUCTURAL_STEMS.join("|"))).expect("valid regex")
    });
    let unsegmented =
        UNSEGMENTED.get_or_init(|| Regex::new(&STRUCTURAL_UNSEGMENTED.join("|")).expect("valid regex"));
    words.is_match(prompt) || stems.is_match(prompt) || unsegmented.is_match(prompt)
}
