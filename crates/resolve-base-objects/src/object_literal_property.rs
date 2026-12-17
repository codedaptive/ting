//! `object_literal_property`: the own property of an object literal that names a member (fork
//! name-matcher.ts:15511).

use regex::Regex;
use std::sync::LazyLock;

use super::holder_extent::holder_extent;
use super::line_at::line_at;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::is_plain_identifier;
use resolve_base_text::rust_byte_column;
use ::shared_model::Node;

/// The holder's own declarator up to its literal's `{`, through `Object.freeze(` or `Object.seal(` and any `(` (fork
/// name-matcher.ts:15520).
static OPEN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[^=]*=\s*(?:(?:Object\.(?:freeze|seal)\s*)?\(\s*)*\{"));

/// A member's key after an `async`, `get` or `set` word (fork name-matcher.ts:15546, its optional group taken).
static PREFIXED_KEY: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r#"^(?:async|get|set)\s+\*?\s*(?:([A-Za-z_$][0-9A-Za-z_$]*)|['"]([^'"\\]*)['"])"#)
});

/// A member's key with no such word (fork name-matcher.ts:15546, its optional group skipped).
static BARE_KEY: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\*?\s*(?:([A-Za-z_$][0-9A-Za-z_$]*)|['"]([^'"\\]*)['"])"#));

/// A member's key and the offset its text goes on from (fork name-matcher.ts:15546): a name or a quoted string,
/// followed, after any space, by `:`, `(`, `<`, `,`, `=` or the end. The fork's lookahead is checked by hand, the
/// `regex` crate having none; the prefixed form is tried first, as the fork's greedy optional group is.
fn key_of(text: &str) -> Option<(&str, usize)> {
    [&PREFIXED_KEY, &BARE_KEY].into_iter().find_map(|pattern| {
        let m = pattern.as_ref().ok()?.captures(text)?;
        let whole = m.get(0)?;
        let rest = text[whole.end()..].trim_start();
        let follows = rest.is_empty() || rest.starts_with([':', '(', '<', ',', '=']);
        follows.then_some((m.get(1).or(m.get(2))?.as_str(), whole.end()))
    })
}

/// The `[start, end)` offsets of each top-level member of the literal opened just before `start` in `code`, up to
/// its closing `}` (fork name-matcher.ts:15523-15540). A literal never closed ends at its last `,`.
fn member_spans(code: &str, mut start: usize) -> Vec<(usize, usize)> {
    let mut members = Vec::new();
    let mut depth: i64 = 0;
    for (i, byte) in code.bytes().enumerate().skip(start) {
        match byte {
            b'{' | b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'}' if depth == 0 => {
                members.push((start, i));
                break;
            }
            b'}' => depth -= 1,
            b',' if depth == 0 => {
                members.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
    }
    members
}

/// The own property of `container`'s object literal that names `member` (fork `objectLiteralProperty`,
/// name-matcher.ts:15511-15560), as the fork's three answers: `None` (its `undefined`) when the holder's text cannot
/// be read or holds no `= {` of its own; `Some(None)` (its `null`) when no own property names `member`; else the
/// property's binding and a test of whether a node starts inside the property's text. The binding is the name the
/// property's value is, for a shorthand `{ getUser }` (the member itself) or a pair `{ getUser: fetchUser }`; `None`
/// for any other value. The last such property wins; a spread or a computed key after it drops it. Offsets are
/// bytes into the holder's text, node columns read as UTF-16 units.
pub fn object_literal_property(
    container: &Node,
    member: &str,
    ctx: &dyn ResolutionContext,
) -> Option<Option<(Option<String>, impl Fn(&Node) -> bool)>> {
    let (lines, extent, code) = holder_extent(container, ctx)?;
    let open = OPEN.as_ref().ok()?.find(&code)?;
    let mut selected = None;
    for (start, end) in member_spans(&code, open.end()) {
        let text = extent.get(start..end).unwrap_or("").trim();
        if text.starts_with("...") || text.starts_with('[') {
            selected = None;
            continue;
        }
        let Some((key, key_end)) = key_of(text).filter(|(key, _)| *key == member) else {
            continue;
        };
        let value = text[key_end..].trim();
        let binding = if value.is_empty() {
            Some(key.to_owned())
        } else {
            value.strip_prefix(':').map(str::trim_start).filter(|v| is_plain_identifier(v)).map(str::to_owned)
        };
        selected = Some((start, end, binding));
    }
    let Some((start, end, binding)) = selected else {
        return Some(None);
    };
    let origin = rust_byte_column(line_at(&lines, container.start_line), container.start_column);
    let first_line = container.start_line;
    let contains = move |node: &Node| {
        let column = rust_byte_column(line_at(&lines, node.start_line), node.start_column);
        let above: usize = (first_line..node.start_line).map(|line| line_at(&lines, line).len() + 1).sum();
        (above + column)
            .checked_sub(origin)
            .is_some_and(|at| at >= start && at < end)
    };
    Some(Some((binding, contains)))
}
