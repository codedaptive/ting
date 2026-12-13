//! `has_attribute`: the line-walk fallback of the test and entry-point rules (fork orphans.ts `hasAttribute`).

use regex::Regex;
use std::sync::LazyLock;

/// A line the walk passes over: blank, an attribute, or a comment.
static ATTRIBUTE_OR_COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:$|#\[|@|//|/\*|\*)").unwrap_or_else(|err| panic!("invalid attribute-line pattern: {err}"))
});

/// A comment line: `//` (and so `///`), `/*` or `*` first after whitespace. The walk passes over it but never reads
/// it as an attribute, so `// @Test` or `/// #[test]` marks nothing. A line inside a block comment that starts with
/// none of these is not seen as a comment.
static COMMENT_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?://|/\*|\*)").unwrap_or_else(|err| panic!("invalid comment pattern: {err}")));

/// How many lines the walk looks above a start line: a doc comment line plus a few stacked attributes.
const ATTRIBUTE_LOOKBACK: usize = 5;

/// Whether `lines[start_line - 1]` (`start_line` 1-based), or one of the lines just above it, matches `attr`: the walk
/// goes up over attribute, comment and blank lines, at most `ATTRIBUTE_LOOKBACK` of them, and stops at any other line.
/// A comment line is walked over, never matched. `attr` `None` (no attribute in this language) is false. A text
/// heuristic: a line holding `"#[test]"` in a string, or a one-line `#[test] fn a() {}` above `fn b() {}`, can mark
/// the wrong symbol.
pub fn has_attribute(lines: &[&str], start_line: u32, attr: Option<&Regex>) -> bool {
    let Some(attr) = attr else {
        return false;
    };
    let Some(at) = (start_line as usize).checked_sub(1) else {
        return false;
    };
    let marks = |line: &str| !COMMENT_LINE.is_match(line) && attr.is_match(line);
    if marks(lines.get(at).copied().unwrap_or("")) {
        return true;
    }
    for i in (at.saturating_sub(ATTRIBUTE_LOOKBACK)..at).rev() {
        let line = lines.get(i).copied().unwrap_or("");
        if !ATTRIBUTE_OR_COMMENT.is_match(line) {
            return false;
        }
        if marks(line) {
            return true;
        }
    }
    false
}
