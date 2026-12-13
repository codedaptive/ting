pub(crate) const TAB: u16 = 9;
pub(crate) const LF: u16 = 10;
pub(crate) const CR: u16 = 13;
pub(crate) const SPACE: u16 = 32;
pub(crate) const DOLLAR: u16 = 36;
pub(crate) const AMP: u16 = 38;
pub(crate) const QUOTE: u16 = 39;
pub(crate) const LPAREN: u16 = 40;
pub(crate) const RPAREN: u16 = 41;
pub(crate) const STAR: u16 = 42;
pub(crate) const COMMA: u16 = 44;
pub(crate) const DOT: u16 = 46;
pub(crate) const SLASH: u16 = 47;
pub(crate) const COLON: u16 = 58;
pub(crate) const SEMI: u16 = 59;
pub(crate) const LT: u16 = 60;
pub(crate) const EQ: u16 = 61;
pub(crate) const GT: u16 = 62;
pub(crate) const AT: u16 = 64;
pub(crate) const LBRACKET: u16 = 91;
pub(crate) const RBRACKET: u16 = 93;
pub(crate) const LBRACE: u16 = 123;
pub(crate) const RBRACE: u16 = 125;

/// The first index at or after `from` where `needle` starts, or `None` (JavaScript's -1). A `from` past the end
/// finds nothing.
pub(crate) fn index_of(s: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    s[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// The last index at or before `from` where `needle` starts, or `None` (JavaScript's -1). JavaScript clamps a
/// negative `from` to 0, so a caller passes `i.saturating_sub(k)` for its `i - k`, and a `from` past the end to the
/// end.
pub(crate) fn last_index_of(s: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    let top = s.len().checked_sub(needle.len())?.min(from);
    (0..=top).rev().find(|&k| &s[k..k + needle.len()] == needle)
}

/// The code unit at `i`, or 0 past either end. JavaScript gives NaN there, which no test of the pre-parse matches;
/// 0 matches none of them either (no character class it reads holds NUL), so an index one before the start can be
/// passed as `i.wrapping_sub(1)`.
pub(crate) fn unit_at(s: &[u16], i: usize) -> u16 {
    s.get(i).copied().unwrap_or(0)
}

/// Whether `c` is the whitespace the scan skips: space, tab, line feed or carriage return only.
pub(crate) fn is_space(c: u16) -> bool {
    c == SPACE || c == TAB || c == LF || c == CR
}
