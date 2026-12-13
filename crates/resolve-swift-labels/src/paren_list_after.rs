//! `paren_list_after`: the parenthesised list that follows a name in a file.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;

use crate::call_site_text::call_site_text;

/// The `( … )` that first follows `name` in `text`, without its parentheses (fork `cppParenListIn`): `name`, an
/// optional generic argument list, then `(`; `None` when no such `(` or it never closes. The gaps are JavaScript `\s`
/// (U+FEFF counts, U+0085 does not).
fn paren_list_in(text: &str, name: &str) -> Option<String> {
    // Built from the name, compiled once per pattern through `cached_regex`. The fork's `\s` is JavaScript's (as
    // `is_js_space` in frameworks/object_literal/is_js_space.rs), so the gaps add U+FEFF and drop U+0085.
    let pattern = format!(
        r"(?-u:\b){}[\s\x{{FEFF}}&&[^\x{{85}}]]*(?:<[^<>()]*>)?[\s\x{{FEFF}}&&[^\x{{85}}]]*\(",
        regex::escape(name)
    );
    let open = cached_regex(&pattern)?.find(text)?.end() - 1;
    let mut depth = 0usize;
    for (i, ch) in text[open..].char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(text[open + 1..open + i].to_string());
            }
        }
    }
    None
}

/// The balanced `( … )` after `name`, read from line `line` (1-based) at UTF-16 column `column` of `file` over up to a
/// dozen lines (`call_site_text`), without its parentheses (fork `cppParenListAfter`); `None` when the file cannot be
/// read or holds no such list.
pub(crate) fn paren_list_after(
    file: &str,
    line: u32,
    column: u32,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    paren_list_in(&call_site_text(file, line, column, ctx)?, name)
}
