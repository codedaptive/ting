//! `follows_declared_name`: the fork's `followsDeclaredName`.

use super::{is_cpp_keyword, is_cpp_type_keyword};
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;

/// Whether the identifier ending at `code[last]` is a name a declaration declares: it has a lowercase letter, is no
/// keyword, and follows a type (a type name, a type keyword, `*`, `&`, a template's `>`, or `const`/`volatile`
/// after a pointer or reference).
pub(crate) fn follows_declared_name(code: &[u8], last: usize) -> bool {
    let mut start = last;
    while start > 0 && is_word(code[start - 1]) {
        start -= 1;
    }
    let name = &code[start..=last];
    let identifier = |w: &[u8]| w.first().is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_');
    if !identifier(name) || !name.iter().any(u8::is_ascii_lowercase) || is_cpp_keyword(name) {
        return false;
    }
    let Some(i) = before_spaces(code, start) else { return false };
    match code[i] {
        b'*' | b'&' => return true,
        b'>' => return i == 0 || code[i - 1] != b'-',
        c if !is_word(c) => return false,
        _ => {}
    }
    let mut j = i;
    while j > 0 && is_word(code[j - 1]) {
        j -= 1;
    }
    let before = &code[j..=i];
    if before == b"const" || before == b"volatile" {
        return before_spaces(code, j).is_some_and(|k| matches!(code[k], b'*' | b'&'));
    }
    if is_cpp_type_keyword(before) {
        return true;
    }
    identifier(before) && !is_cpp_keyword(before)
}

/// The offset of the last non-space unit before `at`, or None when only spaces precede it.
fn before_spaces(code: &[u8], at: usize) -> Option<usize> {
    (0..at).rev().find(|&i| !is_js_space(code[i]))
}
