//! `is_go_type_keyword`: whether a word is a Go keyword that starts a type.

/// The fork's `GO_TYPE_KEYWORDS` (`src/resolution/name-matcher.ts:3343`): a word that begins a type, never a name.
pub fn is_go_type_keyword(word: &str) -> bool {
    matches!(word, "chan" | "func" | "interface" | "map" | "struct")
}
