//! `looks_like_objc`: whether a `.h` file holds Objective-C.

use shared_text::utf16_prefix;

/// The Objective-C directives a header declares classes and protocols with.
const OBJC_DIRECTIVES: [&str; 4] = ["@interface", "@implementation", "@protocol", "@synthesize"];

/// The fork's `looksLikeObjc`: one of those directives, as a whole word (`/@(?:interface|...)\b/`), in the first
/// 8192 UTF-16 units.
pub(super) fn looks_like_objc(source: &str) -> bool {
    let sample = utf16_prefix(source, 8192);
    OBJC_DIRECTIVES.iter().any(|directive| {
        sample.match_indices(directive).any(|(at, _)| {
            let next = sample[at + directive.len()..].bytes().next();
            !next.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
    })
}
