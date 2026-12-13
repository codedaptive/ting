//! `for_head_names`: the variables a `for` head declares.

use std::sync::OnceLock;

use regex::bytes::Regex;

use crate::pattern_binders::pattern_binders;
use resolve_dart_lexer::trim_space;

/// The variables a `for` head declares (fork `forHeadNames`, `dart-local-scope.ts:301-314`): `final x in xs`,
/// `var (a, b) in pairs`, `var i = 0, j = n; …`. The patterns are the fork's, their classes ASCII as JavaScript's are.
pub(crate) fn for_head_names(head: &[u8]) -> Vec<&[u8]> {
    static LOOP: OnceLock<Regex> = OnceLock::new();
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    static DECLARED: OnceLock<Regex> = OnceLock::new();
    static INIT: OnceLock<Regex> = OnceLock::new();
    let each = LOOP.get_or_init(|| Regex::new(r"(?-u)^([^;]*?)\bin\b").expect("valid regex"));
    if let Some(each) = each.captures(head).and_then(|c| c.get(1)) {
        let decl = trim_space(each.as_bytes());
        let pattern = PATTERN.get_or_init(|| {
            Regex::new(r"(?-u)^(?:final|var)\s*(?:[\w$.]+\s*)?([(\[{][\s\S]*)$").expect("valid regex")
        });
        if let Some(binders) = pattern.captures(decl).and_then(|c| c.get(1)) {
            return pattern_binders(binders.as_bytes());
        }
        let declared = DECLARED.get_or_init(|| {
            Regex::new(r"(?-u)^(?:(?:final|var|const)\s+(?:[\w$.]+\s*\??\s+)?|[\w$.]+\s*\??\s+)([A-Za-z_$][\w$]*)$")
                .expect("valid regex")
        });
        return declared.captures(decl).and_then(|c| c.get(1)).map(|name| name.as_bytes()).into_iter().collect();
    }
    let init = &head[..head.iter().position(|&c| c == b';').unwrap_or(head.len())];
    let declares = INIT.get_or_init(|| {
        Regex::new(r"(?-u)^\s*(?:(?:final|var|const|late)\b|[\w$.]+\s*\??\s+[A-Za-z_$][\w$]*\s*=)")
            .expect("valid regex")
    });
    if !declares.is_match(init) {
        return Vec::new();
    }
    assigned_names(init)
}

/// Every name an initializer assigns: `(?:^|,|\s)([A-Za-z_$][\w$]*)\s*=(?![=>])` (fork `:313`), the lookahead (which
/// Rust's regex lacks) checked after each candidate; a candidate it refuses is looked for again one byte on.
fn assigned_names(init: &[u8]) -> Vec<&[u8]> {
    static ASSIGNED: OnceLock<Regex> = OnceLock::new();
    let assigned = ASSIGNED.get_or_init(|| Regex::new(r"(?-u)(?:^|,|\s)([A-Za-z_$][\w$]*)\s*=").expect("valid regex"));
    let mut names = Vec::new();
    let mut from = 0;
    while let Some(found) = assigned.captures_at(init, from) {
        let (Some(whole), Some(name)) = (found.get(0), found.get(1)) else {
            break;
        };
        if matches!(init.get(whole.end()), Some(b'=' | b'>')) {
            from = whole.start() + 1;
            continue;
        }
        names.push(name.as_bytes());
        from = whole.end();
    }
    names
}
