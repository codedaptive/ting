//! `go_normalize_type`: a Go type's text with its whitespace collapsed.

use std::sync::LazyLock;

use regex::Regex;

/// The fork's three rewrites, in order: any whitespace run to one space, none after `*` or `]`, none around `.`.
static REWRITES: LazyLock<Option<[(Regex, &str); 3]>> = LazyLock::new(|| {
    Some([
        (Regex::new(r"\s+").ok()?, " "),
        (Regex::new(r"([*\]])\s+").ok()?, "${1}"),
        (Regex::new(r"\s*\.\s*").ok()?, "."),
    ])
});

/// `text` trimmed, its whitespace runs collapsed to one space and dropped after `*` and `]` and around `.`:
/// `map[string]*model.Item` for `map[string] * model . Item` (fork `goNormalizeType`,
/// `src/resolution/name-matcher.ts:27628-27631`). Only trimmed if the patterns did not compile.
pub fn go_normalize_type(text: &str) -> String {
    let mut out = text.trim().to_string();
    for (pattern, with) in REWRITES.iter().flatten() {
        out = pattern.replace_all(&out, *with).into_owned();
    }
    out
}
