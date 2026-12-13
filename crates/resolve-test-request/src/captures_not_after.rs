//! `captures_not_after`: a global regex scan with a negative look-behind, which the `regex` crate lacks (fork
//! 4fdda779, tier-synthesizer.ts:924-925, 939).

use regex::{Captures, Regex};

/// Each match of `re` in `s`, left to right and not overlapping, whose start does not follow an ASCII word byte or
/// one of `banned`: JavaScript's `(?<![\w…])` before the whole pattern. A refused start is retried one character
/// later, as JavaScript's scan would. `re` must not match the empty string.
pub(crate) fn captures_not_after<'h>(re: &Regex, s: &'h str, banned: &[u8]) -> Vec<Captures<'h>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(caps) = re.captures_at(s, at) {
        let whole = caps.get_match().range();
        let refused = s.as_bytes()[..whole.start]
            .last()
            .is_some_and(|&c| c.is_ascii_alphanumeric() || c == b'_' || banned.contains(&c));
        if refused {
            at = whole.start + s[whole.start..].chars().next().map_or(1, char::len_utf8);
        } else {
            at = whole.end;
            out.push(caps);
        }
    }
    out
}
