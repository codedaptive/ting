//! `bare_call_receiver`: what a call recorded by its bare name is written on (fork `name-matcher.ts:4325-4357`).

use regex::Regex;
use std::sync::LazyLock;

use crate::is_js_global_self::is_js_global_self;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::is_plain_identifier;
use crate::written_receiver::WrittenReceiver;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// A `this`/`super` member chain ending the head, after a character that cannot continue it.
static THIS_CHAIN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:^|[^0-9A-Za-z_$.#])((?:this|super)(?:\s*\??\.\s*#?[0-9A-Za-z_$]+)+)$"));

/// A head that ends in `this`, `self`, `super` or `Self` as a whole word.
static ON_SELF: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:^|[^0-9A-Za-z_$.])(?:this|self|super|Self)$"));

/// A head that ends in a `super(…)` call.
static SUPER_CALL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:^|[^0-9A-Za-z_$.])super\s*\([^()]*\)$"));

/// Where the fork's call pattern (`:4330`) first matches in `text`. The `regex` crate has no lookbehind, so the
/// `(?<![\w$])` before the name is checked by hand at each place the name is written.
fn call_at(text: &str, call: &Regex, name: &str) -> Option<usize> {
    text.match_indices(name).map(|(at, _)| at).find(|&at| {
        !text[..at].chars().next_back().is_some_and(is_js_word_char) && call.is_match(&text[at..])
    })
}

/// The text the fork searches (`:4337-4345`): the reference's line from its column, or the line and the 7 after it
/// joined when the line holds no call or holds the name before the call; with the call's offset in it.
fn call_text(r: &UnresolvedRef, ctx: &dyn ResolutionContext, call: &Regex) -> Option<(String, usize)> {
    let source = ctx.read_file(&r.file_path)?;
    let first = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let span: Vec<&str> = source
        .split('\n')
        .skip(first)
        .take(8)
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let line = span.first().copied().unwrap_or("");
    let text = &line[rust_byte_column(line, r.column)..];
    let name = r.reference_name.as_str();
    if let Some(at) = call_at(text, call, name).filter(|&at| text.find(name) == Some(at)) {
        return Some((text.to_owned(), at));
    }
    let joined = span.join("\n");
    let text = &joined[rust_byte_column(&joined, r.column)..];
    Some((text.to_owned(), call_at(text, call, name)?))
}

/// The fork's `head.slice(-40)`: the last 40 UTF-16 units, never splitting a character.
fn last_forty(head: &str) -> &str {
    let mut units = 0;
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| {
            units += c.len_utf16();
            units <= 40
        })
        .last()
        .map_or(head.len(), |(at, _)| at);
    &head[start..]
}

/// The members a `this.`/`super.` head names before the method (fork `:4354-4355`): `this?.a.#b` gives `["a", "#b"]`,
/// with whitespace and `?` dropped; any other head gives none.
fn this_links(head: &str) -> Option<Vec<String>> {
    let chain = THIS_CHAIN.as_ref().ok()?;
    let Some(found) = chain.captures(head) else {
        return Some(Vec::new());
    };
    Some(
        found[1]
            .split('.')
            .skip(1)
            .map(|link| link.chars().filter(|c| !c.is_whitespace() && *c != '?').collect())
            .collect(),
    )
}

/// What a `calls` reference to a plain identifier is written on: receiver `"globalThis.self"` for a JS `self` the
/// file uses only as the browser's global object (`is_js_global_self`); `"self"` for `this.`, `self.`, `Self.`,
/// `super.` or `super(…).`; otherwise the receiver's last 40 UTF-16 units, with the `this`/`super` field `links`.
/// `None` for a call written bare or not found within the reference's line and the 7 after it.
/// `UnresolvedRef.column` is read as UTF-16 units, as the fork's string slice does, through `rust_byte_column`.
pub fn bare_call_receiver(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<WrittenReceiver> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_plain_identifier(&r.reference_name) {
        return None;
    }
    let call = cached_regex(&format!(
        r"^{}\s*(?:<[^<>()]*>|\[(?:[^\[\]]|\[[^\[\]]*\])*\])?\s*[({{]",
        regex::escape(&r.reference_name)
    ))?;
    let (text, at) = call_text(r, ctx, &call)?;
    let before = text[..at].trim_end();
    let before = before.strip_suffix('.')?;
    let head = before.strip_suffix('?').unwrap_or(before).trim_end();
    let written = |receiver: &str, links: Vec<String>| Some(WrittenReceiver { receiver: receiver.to_owned(), links });
    if is_js_global_self(head, r, ctx) {
        return written("globalThis.self", Vec::new());
    }
    let on_self = ON_SELF.as_ref().ok()?;
    let super_call = SUPER_CALL.as_ref().ok()?;
    if on_self.is_match(head) || super_call.is_match(head) {
        return written("self", Vec::new());
    }
    written(last_forty(head), this_links(head)?)
}
