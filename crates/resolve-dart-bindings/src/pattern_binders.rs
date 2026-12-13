//! `pattern_binders`: the names a destructuring pattern binds.

use resolve_dart_lexer::is_dart_reserved;
use crate::free_words::free_words;
use crate::is_ident_start::is_ident_start;
use resolve_dart_lexer::skip_space;

/// The names a destructuring pattern binds (fork `patternBinders`, `dart-local-scope.ts:316-323`): `(a, b)`,
/// `Point(:x, y: final py)`, `{'k': v}`, and of `[x, ...rest]` only `x`, as the fork's lookbehind refuses a word after
/// a dot. A word is a binder unless a `:` or `(` follows it (a field name or a type's pattern) or, past blanks, a word
/// or `(` (a type before its variable); `_` and reserved words never are.
pub(crate) fn pattern_binders(pattern: &[u8]) -> Vec<&[u8]> {
    free_words(pattern)
        .into_iter()
        .filter(|&(start, end)| {
            let after = skip_space(pattern, end);
            let next = pattern.get(after).copied();
            let named = matches!(next, Some(b':' | b'('));
            let typed = after > end && next.is_some_and(|c| is_ident_start(c) || c == b'(');
            let name = &pattern[start..end];
            !named && !typed && name != b"_" && !is_dart_reserved(name)
        })
        .map(|(start, end)| &pattern[start..end])
        .collect()
}
