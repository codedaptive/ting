//! `destructurings`: the destructuring declarations of the code.

use std::sync::OnceLock;

use regex::bytes::Regex;

use resolve_dart_blocks::Brackets;
use resolve_dart_lexer::skip_space;
use crate::starts_free::starts_free;

/// Every destructuring declaration of `code` (fork `bindLocals`' third pattern, `dart-local-scope.ts:352-360`):
/// `final (a, b) = …`, `var Point(:x, :y) = …`. Each is the offset of its `final` / `var` and of the pattern's
/// paired brackets, an `=` (not `==` or `=>`) within the three characters after the close. The fork's lookbehind
/// `(?<![\w$.])`, which Rust's regex lacks, is checked at each match; a match it refuses is looked for again one byte
/// on.
pub(crate) fn destructurings(code: &[u8], b: &Brackets) -> Vec<(usize, usize, usize)> {
    static DECLARATION: OnceLock<Regex> = OnceLock::new();
    let declaration =
        DECLARATION.get_or_init(|| Regex::new(r"(?-u)(?:final|var)\s*(?:[A-Z][\w$]*\s*)?[(\[{]").expect("valid regex"));
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(m) = declaration.find_at(code, from) {
        if !starts_free(code, m.start()) {
            from = m.start() + 1;
            continue;
        }
        from = m.end();
        let open = m.end() - 1;
        let Some(close) = b.index_at(open).and_then(|k| b.partner[k]).map(|k| b.at[k]) else {
            continue;
        };
        if assigns(&code[close + 1..code.len().min(close + 4)]) {
            found.push((m.start(), open, close));
        }
    }
    found
}

/// The fork's `/^\s*=(?![=>])/` on the three characters after a pattern's close.
fn assigns(window: &[u8]) -> bool {
    let at = skip_space(window, 0);
    window.get(at) == Some(&b'=') && !matches!(window.get(at + 1), Some(b'=' | b'>'))
}
