//! `accessor_tails`: where a Dart accessor declaration's name ends.

use shared_text::is_js_whitespace as is_js_space;

/// The text after each `<keyword> <name>` in `head` that the fork's `^[^={;]*?\b<keyword>\s+<name>` matches (its
/// getter and setter tests, `name-matcher.ts:6272` and `:6287`): the keyword starts a word, whitespace follows it,
/// then `name`, and no `=`, `{` or `;` comes before it, so a body's or an initializer's text is never read as the
/// declaration. The callers test what follows `name`.
pub(crate) fn accessor_tails<'a>(head: &'a str, keyword: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    let cut = head.find(['=', '{', ';']).unwrap_or(head.len());
    head[..cut].match_indices(keyword).filter_map(move |(at, _)| {
        let starts_word = !head[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        let rest = &head[at + keyword.len()..];
        let spaced = rest.trim_start_matches(is_js_space);
        (starts_word && spaced.len() < rest.len()).then(|| spaced.strip_prefix(name)).flatten()
    })
}
