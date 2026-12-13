//! `js_receiver_matcher`: reads a TypeScript or JavaScript receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;
use regex::Regex;

/// JavaScript's `[\w.$]`: its `\w` is ASCII-only.
const TYPE_CHARS: &str = r"[A-Za-z0-9_.$]";

/// A dependency-injection call that hands back an instance of the class it is given (fork name-matcher.ts:22761-22768).
const INJECT: &str = r"(?:inject|(?:this\.)?(?:[A-Za-z0-9_$#]+\.)*createInstance)";

/// The fork's `TS_ANNOTATED_TYPE` (name-matcher.ts:22735) without its leading `[A-Z]` class: type arguments are kept
/// only when brackets follow, and then captured whole with them (`Item<K>[]`, `Element["ids"]`).
const ANNOTATED_TAIL: &str =
    r"(?:(?:\s*<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*\[[^\]]*\])?";

/// Whether the code after a dependency-injection match takes a member of the call's value: before the next `;`, a `)`
/// followed by `?.`, `.` or `[` (the fork's look-ahead `(?![^;]*\)\s*(?:\?\.|\.|\[))`, which Rust's regex lacks).
/// Then the value is that member's (`createInstance(TestServiceAccessor).filesConfigurationService`), not the class's.
fn takes_member(rest: &str) -> bool {
    let statement = rest.split(';').next().unwrap_or(rest);
    statement.match_indices(')').any(|(at, _)| {
        let after = statement[at + 1..].trim_start();
        after.starts_with('.') || after.starts_with("?.") || after.starts_with('[')
    })
}

/// The first match of a dependency-injection pattern on the line whose call is not followed by a member.
fn injected(pattern: &Regex, line: &str) -> Option<String> {
    pattern
        .captures_iter(line)
        .find(|c| c.get(0).is_some_and(|m| !takes_member(&line[m.end()..])))
        .map(|c| c[1].to_string())
}

/// The raw types a TS/JS line declares `receiver` with, one per fork pattern that matches, in the fork's order
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22754-22782): `receiver = new Type`, `receiver =
/// inject<Type>(…)` or `createInstance<Type>(…)`, `receiver = inject(Type…)` or `createInstance(Type, …)`, and
/// `receiver: Type` (a local annotation or a typed parameter). `None` when the receiver cannot form a pattern. Each
/// capture is the written type (`foo.Bar`, `Item[]`), not yet normalized.
pub fn js_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let assigned = format!(r"{b}{r}{b}\s*=\s*");
    let constructed =
        cached_regex(&format!(r"{assigned}new\s+([A-Za-z_$]{TYPE_CHARS}*)"))?;
    let generic = cached_regex(&format!(
        r"{assigned}{INJECT}\s*<\s*([A-Z]{TYPE_CHARS}*)[^;=(){{}}]*>\s*\("
    ))?;
    let given = cached_regex(&format!(r"{assigned}{INJECT}\s*\(\s*([A-Z]{TYPE_CHARS}*)"))?;
    let annotated =
        cached_regex(&format!(r"{b}{r}{b}\s*:\s*([A-Z]{TYPE_CHARS}*{ANNOTATED_TAIL})"))?;
    Some(move |line: &str| {
        let mut found = Vec::new();
        if let Some(c) = constructed.captures(line) {
            found.push(c[1].to_string());
        }
        found.extend(injected(&generic, line));
        found.extend(injected(&given, line));
        if let Some(c) = annotated.captures(line) {
            found.push(c[1].to_string());
        }
        found
    })
}
