//! `dart_simple_type_name`: the simple name a Dart type is written as.

use resolve_dart_lexer::is_word_char;
use shared_text::is_js_whitespace as is_js_space;

/// The simple name a Dart type is written as: `Foo` for `p.Foo<Bar>?` (fork `dartSimpleTypeName`,
/// `name-matcher.ts:5581-5584`). The text from its first `<` drops, every `?` drops, and the last `.`-separated part,
/// trimmed, is the name; `None` when that is no identifier (`[A-Za-z_$][\w$]*`).
pub fn dart_simple_type_name(text: &str) -> Option<String> {
    let head: String = text[..text.find('<').unwrap_or(text.len())].chars().filter(|&c| c != '?').collect();
    let name = head.trim_matches(is_js_space).rsplit('.').next()?.trim_matches(is_js_space);
    let first = name.bytes().next()?;
    (!first.is_ascii_digit() && name.bytes().all(is_word_char)).then(|| name.to_owned())
}
