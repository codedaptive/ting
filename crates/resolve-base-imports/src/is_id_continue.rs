//! `is_id_continue`: can this character continue a JavaScript identifier?

use std::sync::OnceLock;
use regex::Regex;

/// `$`, `_`, a zero-width (non-)joiner or a Unicode `ID_Continue` character: what `[$‌‍\p{ID_Continue}]`
/// accepts.
pub(super) fn is_id_continue(c: char) -> bool {
    static ID_CONTINUE: OnceLock<Regex> = OnceLock::new();
    if matches!(c, '$' | '_' | '\u{200c}' | '\u{200d}') {
        return true;
    }
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    ID_CONTINUE
        .get_or_init(|| Regex::new(r"^\p{ID_Continue}$").expect("static pattern"))
        .is_match(c.encode_utf8(&mut [0; 4]))
}

/// `$`, `_` or a Unicode `ID_Start` character: what the fork's `[$_\p{ID_Start}]` accepts.
pub(super) fn is_id_start(c: char) -> bool {
    static ID_START: OnceLock<Regex> = OnceLock::new();
    if c == '$' || c == '_' {
        return true;
    }
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    ID_START
        .get_or_init(|| Regex::new(r"^\p{ID_Start}$").expect("static pattern"))
        .is_match(c.encode_utf8(&mut [0; 4]))
}

/// The byte offset after the identifier starting at `i` (greedy), or `None` when none starts there.
pub(super) fn ident_end(s: &str, i: usize) -> Option<usize> {
    let mut chars = s[i..].char_indices();
    let (_, first) = chars.next()?;
    if !is_id_start(first) {
        return None;
    }
    let mut end = i + first.len_utf8();
    for (offset, c) in chars {
        if !is_id_continue(c) {
            return Some(i + offset);
        }
        end = i + offset + c.len_utf8();
    }
    Some(end)
}

/// False when the character before `i` is `$`, `.` or an identifier character: `foo.import`, `$import`, `reimport`
/// are no statement. The fork's `(?<![$.\p{ID_Continue}])`.
pub(super) fn boundary_before(s: &str, i: usize) -> bool {
    s[..i]
        .chars()
        .next_back()
        .is_none_or(|c| c != '.' && !is_id_continue(c))
}

/// JavaScript's `\s` (and what `String.prototype.trim` strips), spelled out because Rust's `\s` is Unicode
/// White_Space: that adds U+0085 and leaves out U+FEFF.
pub(super) const JS_SPACE: &str = r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

/// The byte offset of the first non-whitespace character at or after `i`.
pub(super) fn skip_whitespace(s: &str, i: usize) -> usize {
    let rest = &s[i..];
    i + (rest.len() - rest.trim_start().len())
}
