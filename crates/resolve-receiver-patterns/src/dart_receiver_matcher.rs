//! `dart_receiver_matcher`: reads a Dart receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// JavaScript's `[\w.]`: its `\w` is ASCII-only.
const TYPE_CHARS: &str = r"[A-Za-z0-9_.]";

/// The raw types a Dart line declares `receiver` with, one per fork Dart pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22877-22884), in the fork's order: `receiver = Type(` (a
/// constructor call, PascalCase only, so `p.Context(` declares nothing), and `Type receiver` followed by `=`, `;`, `,`
/// or `)` (a typed local, field or parameter). `None` when the receiver cannot form a pattern. Each capture is the
/// written type, not yet normalized; the second pattern's capture starts at its first capital, so `p.Context ctx,`
/// captures `Context`.
pub fn dart_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}{r}{b}\s*=\s*([A-Z]{TYPE_CHARS}*)\s*\("),
        format!(r"{b}([A-Z]{TYPE_CHARS}*)\s+{r}{b}\s*[=;,)]"),
    ]
    .iter()
    .map(|p| cached_regex(p))
    .collect::<Option<Vec<_>>>()?;
    Some(move |line: &str| {
        patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
