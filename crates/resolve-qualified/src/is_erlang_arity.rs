//! `is_erlang_arity`: whether a text is an arity as Erlang names carry it.

/// One to three ASCII decimal digits (the fork's `\d{1,3}`, ASCII-only in JavaScript; name-matcher.ts:32731, 15304,
/// 15312; index.ts:1878).
pub(crate) fn is_erlang_arity(text: &str) -> bool {
    (1..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
}
