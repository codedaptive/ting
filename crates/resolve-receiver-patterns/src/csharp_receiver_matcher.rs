//! `csharp_receiver_matcher`: reads a C# receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// A type's optional type arguments and array ranks (fork `TYPE_ARGS`, name-matcher.ts:22444).
const TYPE_ARGS: &str = r"(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*(?:\[[\s,]*\]\s*)*";

/// JavaScript's `[\w.]`: its `\w` is ASCII-only.
const TYPE_CHARS: &str = r"[A-Za-z0-9_.]";

/// The raw types a C# line declares `receiver` with, one per fork C# pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22812-22818), in the fork's order: `receiver = new Type`;
/// `Type receiver` (type arguments, array ranks and a `?` allowed) followed by `=`, `;`, `,` or `)`, a capitalized
/// type only; `foreach (Type receiver in`; and a keyword type (`int year = 0`, `string s;`, `foreach (char c in`).
/// `None` when the receiver cannot form a pattern. Each capture is the written type, not yet normalized.
pub fn csharp_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}{r}{b}\s*=\s*new\s+([A-Za-z_]{TYPE_CHARS}*)"),
        format!(r"{b}([A-Z]{TYPE_CHARS}*)\s*{TYPE_ARGS}\??\s+{r}{b}\s*[=;,)]"),
        format!(r"{b}foreach\s*\(\s*([A-Z]{TYPE_CHARS}*)\s*{TYPE_ARGS}\??\s+{r}\s+in{b}"),
        format!(
            r"{b}(bool|byte|sbyte|char|decimal|double|float|int|uint|long|ulong|short|ushort|string)\??\s+{r}{b}\s*(?:[=;,)]|in{b})"
        ),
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
