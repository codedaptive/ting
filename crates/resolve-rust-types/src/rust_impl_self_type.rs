//! `rust_impl_self_type`: the implementing path and arguments after an impl's own generics.

use crate::rust_path_head::rust_path_head;
use resolve_rust_tokens::angle_close;

/// The impl's self path and whether it names a reference, as in the fork's `rustImplSelfType`.
pub fn rust_impl_self_type(header: &str) -> Option<(Vec<String>, String, String, bool)> {
    let mut text = crate::rust_before_where::rust_before_where(header)
        .trim()
        .strip_prefix("impl")?
        .trim();
    if text.starts_with('<') {
        text = text
            .get(angle_close(text.as_bytes(), 0, text.len())? + 1..)?
            .trim();
    }
    // The fork's `\bfor\s+`: the keyword alone, any whitespace after it (a newline or tab too), so `Platform` or
    // `forge` is no `for`. The match is ASCII, so `i + 3` is a UTF-8 boundary.
    let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    let keyword = text.match_indices("for").map(|(i, _)| i).find(|&i| {
        text.as_bytes()
            .get(i.wrapping_sub(1))
            .is_none_or(|c| !word(c))
            && text[i + 3..].starts_with(char::is_whitespace)
    });
    if let Some(i) = keyword {
        text = text[i + 3..].trim();
    }
    let by_ref = text.starts_with('&');
    if by_ref {
        text = text.strip_prefix('&')?.trim_start();
        if text.starts_with('\'') {
            text = text
                .trim_start_matches('\'')
                .trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_')
                .trim_start();
        }
        text = text.strip_prefix("mut ").unwrap_or(text).trim_start();
    }
    let (path, name, args) = rust_path_head(text)?;
    Some((path, name, args, by_ref))
}
