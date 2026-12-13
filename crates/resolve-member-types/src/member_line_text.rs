//! `member_line_text`: one line of a class body with its literals and comments cleaned out.

use std::sync::OnceLock;

use regex::Regex;

/// A string or character literal.
fn literal() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).expect("valid regex"))
}

/// A `/* … */` comment closed on the same line.
fn block_comment() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"/\*.*?\*/").expect("valid regex"))
}

/// The code of line `raw` (fork `classMemberLines`' per-line step), given whether a `/*` comment is
/// open at its start: string and character contents emptied to `""`, one-line `/* … */` comments
/// as a space, and a `//` comment or a `/*` left open cut off. With it, whether a comment is open
/// at the next line's start. `None` when the open comment does not close on this line, so the line
/// holds no code and the comment stays open.
pub(crate) fn member_line_text(raw: &str, in_comment: bool) -> Option<(String, bool)> {
    let raw = if in_comment {
        &raw[raw.find("*/")? + 2..]
    } else {
        raw
    };
    let text = literal().replace_all(raw, "\"\"");
    let text = block_comment().replace_all(&text, " ");
    let mut text = match text.find("//") {
        Some(at) => text[..at].to_string(),
        None => text.into_owned(),
    };
    let Some(open) = text.find("/*") else {
        return Some((text, false));
    };
    text.truncate(open);
    Some((text, true))
}
