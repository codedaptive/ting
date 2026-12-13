//! `rust_tuple_receiver`: a receiver ending in a parenthesized list, not a function or macro call.

use resolve_base_cache::owned_captures;

/// A comma at the outer parentheses' own depth makes a tuple, unless a callee or macro immediately precedes it.
pub(crate) fn rust_tuple_receiver(text: &str) -> bool {
    let src = text.trim_end().trim_end_matches('.').trim_end();
    if !src.ends_with(')') {
        return false;
    }
    let mut depth = 0;
    let mut comma = false;
    for (i, ch) in src.char_indices().rev() {
        match ch {
            ')' | ']' | '}' => depth += 1,
            '(' | '[' | '{' => {
                depth -= 1;
                if depth == 0 {
                    return comma && owned_captures(r"[A-Za-z0-9_$>\])!?]\s*$", &src[..i]).is_none();
                }
            }
            ',' if depth == 1 => comma = true,
            _ => {}
        }
    }
    false
}
