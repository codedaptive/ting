//! `split_camel_humps`: the fork's `replace(/([a-z])([A-Z])/g, '$1 $2')`, shared by `name_match_bonus` and
//! `extract_search_terms`.

/// `text` with a space put between every ASCII lowercase letter and an ASCII uppercase letter right after it
/// (`getUserName` → `get User Name`). Only ASCII letters count, as in the fork's regex.
pub(super) fn split_camel_humps(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut prev: Option<char> = None;
    for c in text.chars() {
        if prev.is_some_and(|p| p.is_ascii_lowercase()) && c.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(c);
        prev = Some(c);
    }
    out
}
