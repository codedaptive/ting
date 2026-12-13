//! `has_flow_pragma`: whether a JavaScript file is Flow-typed.

use std::sync::LazyLock;

use regex::Regex;

use shared_text::utf16_prefix;

/// A leading `#!` line, which comes before any comment.
static SHEBANG: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\A#![^\n]*\n").ok());

/// The run of comments (and the whitespace between them, a BOM included, as JavaScript's `\s` includes it) the
/// file opens with. These patterns are fixed literals; one that did not compile would match nothing.
static LEADING_COMMENTS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\A(?:[\s\x{FEFF}]*(?://[^\n]*|/\*[\s\S]*?\*/))*").ok());

/// `@flow` / `@noflow` as whole tags. `(?-u:\b)` is the ASCII word boundary JavaScript's `\b` is.
static FLOW: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"@flow(?-u:\b)").ok());
static NOFLOW: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"@noflow(?-u:\b)").ok());

/// The fork's `hasFlowPragma`: the leading comments of the file's first 4096 UTF-16 units (after a `#!` line) carry
/// `@flow` and not `@noflow`. `detect_language` then reads the file with the TSX grammar, since the JavaScript
/// grammar cannot read Flow's annotations.
pub fn has_flow_pragma(source: &str) -> bool {
    let head = utf16_prefix(source, 4096);
    let head = SHEBANG
        .as_ref()
        .and_then(|re| re.find(head))
        .map_or(head, |shebang| &head[shebang.end()..]);
    let lead = LEADING_COMMENTS
        .as_ref()
        .and_then(|re| re.find(head))
        .map_or("", |m| m.as_str());
    FLOW.as_ref().is_some_and(|re| re.is_match(lead)) && !NOFLOW.as_ref().is_some_and(|re| re.is_match(lead))
}
