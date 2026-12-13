//! `pascal_receiver_matcher`: reads a Pascal receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// JavaScript's `\w`: ASCII-only.
const WORD: &str = r"[A-Za-z0-9_]";

/// The raw types a Pascal line declares `receiver` with, one per fork Pascal pattern that matches, in the fork's
/// order (`buildLocalReceiverTypePatterns`, name-matcher.ts:22914-22918): `receiver: Type` (a `var` local or a
/// parameter) and `receiver := Type.Create` (a constructed local). With `listed`, the calling routine's own lines,
/// a third pattern reads the receiver in a name list, `receiver, other: Type` (name-matcher.ts:23603). Case-sensitive,
/// as the fork's patterns are, though Pascal is not: `lg: tlogger` declares nothing. `None` when the receiver cannot
/// form a pattern. Each capture is the written type, not yet normalized.
pub(crate) fn pascal_receiver_matcher(receiver: &str, listed: bool) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let mut patterns = vec![
        format!(r"{b}{r}{b}\s*:\s*([A-Z]{WORD}*)"),
        format!(r"{b}{r}{b}\s*:=\s*([A-Z][A-Za-z0-9_.]*)\.Create{b}"),
    ];
    if listed {
        patterns.push(format!(r"{b}{r}{b}(?:\s*,\s*[A-Za-z_]{WORD}*)+\s*:\s*([A-Z]{WORD}*)"));
    }
    let patterns = patterns.iter().map(|p| cached_regex(p)).collect::<Option<Vec<_>>>()?;
    Some(move |line: &str| {
        patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
