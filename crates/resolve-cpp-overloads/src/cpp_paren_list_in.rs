//! `cpp_paren_list_in`: the parenthesized list that follows a name in C++ text.

use std::sync::LazyLock;

use crate::is_cpp_word_char::is_cpp_word_char;
use regex::Regex;

/// What may stand between a name and its argument list: spaces and one `<int>` (fork `CPP_ARGUMENT_LIST_AHEAD`,
/// name-matcher.ts:33136).
static ARGUMENT_LIST_AHEAD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:<[^<>()]*>)?\s*\(").ok());

/// Where the `(` of the first `name` from `column` on that an argument list follows is, the name standing as a whole
/// word: no word character before it, except one before `column` itself (fork `cppOpeningParenAfter`,
/// name-matcher.ts:33138-33151). A name that does not start with a word character is found by a pattern that wants a
/// word boundary before it.
fn opening_paren_after(text: &str, column: usize, name: &str) -> Option<usize> {
    let from = text.get(column.min(text.len())..)?;
    if !name.chars().next().is_some_and(is_cpp_word_char) {
        let pattern = format!(r"(?-u:\b){}\s*(?:<[^<>()]*>)?\s*\(", regex::escape(name));
        let found = Regex::new(&pattern).ok()?.find(from)?;
        return Some(column + found.end() - 1);
    }
    let ahead = ARGUMENT_LIST_AHEAD.as_ref()?;
    let mut search = column;
    while let Some(offset) = text.get(search..).and_then(|t| t.find(name)) {
        let at = search + offset;
        // The name's first character is an ASCII word character, so the next search starts one byte on.
        search = at + 1;
        if at > column && text[..at].chars().next_back().is_some_and(is_cpp_word_char) {
            continue;
        }
        if let Some(list) = ahead.find(&text[at + name.len()..]) {
            return Some(at + name.len() + list.end() - 1);
        }
    }
    None
}

/// The `( … )` that follows `name` in `text` from byte `column` on, without its parentheses, its `(` and `)` balanced;
/// `None` when no list follows the name or it does not close (fork `cppParenListIn`, name-matcher.ts:33154-33163).
pub(crate) fn cpp_paren_list_in(text: &str, column: usize, name: &str) -> Option<String> {
    let open = opening_paren_after(text, column, name)?;
    let mut depth = 0usize;
    for (i, c) in text.bytes().enumerate().skip(open) {
        match c {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(text[open + 1..i].to_owned());
                }
            }
            _ => {}
        }
    }
    None
}
