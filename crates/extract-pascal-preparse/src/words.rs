use super::units::{is_space, unit_at, AMP};

/// Whether `c` continues an identifier: an ASCII letter or digit, `_` or any non-ASCII unit (not `&`).
pub(crate) fn is_ident_part(c: u16) -> bool {
    (65..=90).contains(&c) || (97..=122).contains(&c) || c == 95 || (48..=57).contains(&c) || c >= 128
}

/// Whether `c` starts an identifier: an ASCII letter, `_`, `&` (Delphi's keyword escape) or any non-ASCII unit.
pub(crate) fn is_ident_start(c: u16) -> bool {
    (65..=90).contains(&c) || (97..=122).contains(&c) || c == 95 || c == AMP || c >= 128
}

/// The index after the identifier characters that run from `i`.
pub(crate) fn word_end(s: &[u16], mut i: usize) -> usize {
    while i < s.len() && is_ident_part(s[i]) {
        i += 1;
    }
    i
}

/// The units from `from` to `to`, lowercased the way JavaScript's `toLowerCase` does: full Unicode case mapping, so
/// the Kelvin sign (U+212A) becomes an ASCII `k` and `pac\u{212A}ed` reads as `packed`. The pre-parse slices at
/// identifier boundaries, which never split a surrogate pair of a well-formed source.
pub(crate) fn lower_slice(s: &[u16], from: usize, to: usize) -> String {
    String::from_utf16_lossy(&s[from..to]).to_lowercase()
}

/// The word starting at `i`, lowercased, or empty when no word starts there.
pub(crate) fn lower_word_at(s: &[u16], i: usize) -> String {
    if !is_ident_start(unit_at(s, i)) {
        return String::new();
    }
    lower_slice(s, i, word_end(s, i + 1))
}

/// The start of the identifier that ends at `i` (its `&` escape included), or `None` when none does: no identifier
/// unit before `i`, or a run that starts with a digit.
pub(crate) fn word_start_before(s: &[u16], i: usize) -> Option<usize> {
    let mut k = i;
    while k > 0 && is_ident_part(unit_at(s, k - 1)) {
        k -= 1;
    }
    if k == i {
        return None;
    }
    if k > 0 && s[k - 1] == AMP {
        k -= 1;
    }
    is_ident_start(s[k]).then_some(k)
}

/// The start of the `class` word right before index `i`, past whitespace only, or `None`.
pub(crate) fn class_before(s: &[u16], i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 && is_space(s[j - 1]) {
        j -= 1;
    }
    let w = j.checked_sub(5)?;
    let starts_word = w == 0 || !is_ident_part(s[w - 1]);
    (starts_word && lower_slice(s, w, j) == "class").then_some(w)
}

/// Whether `word`, lowercased, starts a routine header.
pub(crate) fn is_routine_keyword(word: &str) -> bool {
    matches!(word, "procedure" | "function" | "constructor" | "destructor" | "operator")
}
