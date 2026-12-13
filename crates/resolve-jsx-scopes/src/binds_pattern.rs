//! `binds_pattern`: whether a `{` or `[` opens a pattern that binds its names (4fdda779
//! callback-synthesizer.ts:2370-2371, 2462-2491).

use std::sync::LazyLock;

use regex::Regex;

use resolve_jsx_syntax::byte_at;
use crate::enclosing_opener::enclosing_opener;
use resolve_jsx_syntax::is_id_char;
use crate::matching_closer::matching_closer;
use resolve_jsx_syntax::skip_space;
use crate::word_ending_at::word_ending_at;
use crate::key_opens_element::key_opens_element;
use crate::opens_parameters::opens_parameters;

/// After a declaration's pattern: its type, then a `require(…)` or `import(…)` value (the fork's sticky
/// `IMPORTED_VALUE`, anchored here).
static IMPORTED_VALUE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?::[^=;]*)?=\s*(?:await\s+)?(?:require|import)\s*\(")
});

/// Whether the `{` or `[` at `opener` opens a pattern that binds: a declaration's, unless it declares an import,
/// or a parameter list's, itself or through the patterns it nests in (at most eight deep).
pub(crate) fn binds_pattern(code: &str, opener: isize, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let p = skip_space(code, opener - 1, -1);
    match byte_at(code, p) {
        Some(b'(') => opens_parameters(code, p),
        Some(b'[') => binds_pattern(code, p, depth + 1),
        Some(b',') => {
            let q = enclosing_opener(code, p - 1);
            match byte_at(code, q) {
                Some(b'(') => opens_parameters(code, q),
                Some(b'[') => binds_pattern(code, q, depth + 1),
                _ => false,
            }
        }
        // `{ key: { … } }` nests a pattern; `props: {` and `}: {` annotate a type.
        Some(b':') => {
            let q = enclosing_opener(code, p - 1);
            key_opens_element(code, p) && byte_at(code, q) == Some(b'{') && binds_pattern(code, q, depth + 1)
        }
        c if is_id_char(c) => {
            matches!(word_ending_at(code, p), "const" | "let" | "var") && !declares_import(code, opener)
        }
        _ => false,
    }
}

/// Whether the declaration pattern at `opener` has no closer near, or its value is a `require(…)` or `import(…)`.
fn declares_import(code: &str, opener: isize) -> bool {
    let close = matching_closer(code, opener);
    let rest = usize::try_from(close + 1)
        .ok()
        .filter(|_| close >= 0)
        .and_then(|after| code.get(after..));
    rest.is_none_or(|rest| IMPORTED_VALUE.as_ref().is_ok_and(|re| re.is_match(rest)))
}
