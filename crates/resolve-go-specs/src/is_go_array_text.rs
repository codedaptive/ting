//! `is_go_array_text`: whether a Go type's text is an array type.

/// Whether `text` is an array type, `[4]T` or `[N]T`, not a slice's `[]T` (fork `/^\[[^\]]/`,
/// `src/resolution/name-matcher.ts:27581, 27607, 27615`).
pub fn is_go_array_text(text: &str) -> bool {
    text.starts_with('[') && text.as_bytes().get(1).is_some_and(|&c| c != b']')
}
