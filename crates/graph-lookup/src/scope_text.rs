//! The text rules a symbol query is read by: scope separators, arity suffixes, file extensions.

use std::sync::OnceLock;

use regex::Regex;

fn cached(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("a fixed pattern"))
}

/// The scope separators: `::`, `.` and `/`.
pub(super) fn separators() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    cached(&RE, r"::|[./]")
}

/// The parts of `text` between separators, empty ones dropped.
pub(super) fn scope_parts(text: &str) -> Vec<&str> {
    separators().split(text).filter(|p| !p.is_empty()).collect()
}

/// An Erlang arity spelling at the end (`fn/3`): the text before it and the arity.
pub(super) fn split_arity(text: &str) -> Option<(&str, &str)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let caps = cached(&RE, r"^(.+)/(\d{1,3})$").captures(text)?;
    Some((caps.get(1)?.as_str(), caps.get(2)?.as_str()))
}

/// The arity a qualified name ends with (`start/0` gives `0`).
pub(super) fn trailing_arity(text: &str) -> Option<&str> {
    static RE: OnceLock<Regex> = OnceLock::new();
    cached(&RE, r"/(\d{1,3})$")
        .captures(text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
}

/// `text` without a trailing arity.
pub(super) fn without_arity(text: &str) -> &str {
    match trailing_arity(text) {
        Some(arity) => &text[..text.len() - arity.len() - 1],
        None => text,
    }
}

/// `text` without its last extension (`product-card.liquid` gives `product-card`; `.bashrc` gives ``).
pub(super) fn without_extension(text: &str) -> &str {
    match text.rfind('.') {
        Some(dot) if dot + 1 < text.len() => &text[..dot],
        _ => text,
    }
}

/// Every scope separator rewritten to `.`, so a query and a stored qualified name written in different
/// conventions compare directly: extractors join hierarchy with `::`, users type the language's own spelling
/// (`Session.request`, `stage_apply::run`, `pkg/mod.Fn`), and a PHP namespace keeps its `\`.
pub(super) fn canonical_scope(text: &str) -> String {
    text.replace("::", ".").replace(['/', '\\'], ".")
}
