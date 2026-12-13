//! `lua_receiver_matcher`: reads a Lua or Luau receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;
use regex::Regex;

/// JavaScript's `\w`: ASCII-only.
const WORD: &str = r"[A-Za-z0-9_]";

/// Whether the text after an annotation's type opens one of Lua's call forms, `(args)`, `"s"`, `'s'`, `[[s]]` or
/// `{t}`: then the `receiver:Type` shape is a method call, not an annotation.
fn opens_call(after: &str) -> bool {
    after
        .trim_start()
        .starts_with(['(', '{', '"', '\'', '['])
}

/// The raw types a Lua or Luau line declares `receiver` with, one per fork pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22893-22908), in the fork's order: `receiver = Type.new`,
/// `receiver = Type(` (a callable table) and a Luau annotation or typed parameter `receiver: Type` (a dotted type
/// allowed). Lua's method call has the annotation's shape, so a type followed by a call form is no type: `lg:Log()`
/// declares nothing. The fork writes that gate as a lookahead, `(?![\w.]|\s*[({"'\[])`, which Rust's regex lacks: the
/// greedy capture is read and rejected when a call form follows it (its `[\w.]` alternative means a shorter capture
/// never passes), and the search goes on from the next position, as JavaScript's `exec` does. `None` when the receiver
/// cannot form a pattern. Each capture is the written type (`Test.TestContext`), not yet normalized.
pub fn lua_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}{r}{b}\s*=\s*([A-Z]{WORD}*)\.new{b}"),
        format!(r"{b}{r}{b}\s*=\s*([A-Z]{WORD}*)\s*\("),
    ]
    .iter()
    .map(|p| cached_regex(p))
    .collect::<Option<Vec<_>>>()?;
    let annotation = cached_regex(&format!(r"{b}{r}{b}\s*:\s*([A-Z][A-Za-z0-9_.]*)"))?;
    Some(move |line: &str| {
        let mut found: Vec<String> = patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect();
        found.extend(annotated_type(&annotation, line));
        found
    })
}

/// The first `annotation` match whose type no call form follows, trying each later start as JavaScript's `exec`
/// would after its lookahead fails.
fn annotated_type(annotation: &Regex, line: &str) -> Option<String> {
    let mut at = 0;
    loop {
        let c = annotation.captures_at(line, at)?;
        let ty = c.get(1)?;
        if !opens_call(&line[ty.end()..]) {
            return Some(ty.as_str().to_string());
        }
        let start = c.get(0)?.start();
        at = start + line[start..].chars().next()?.len_utf8();
    }
}
