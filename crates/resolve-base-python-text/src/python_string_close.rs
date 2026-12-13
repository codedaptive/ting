//! Where a Python string literal opened at one character closes.

/// For the string literal whose quote is at `chars[at]`, the index where its closing quote starts (at or past the
/// end when it never closes) and the quote's length: 3 for a triple quote, else 1 (the fork's scan, written out
/// alike in `pythonExprScan`, `pythonConditionalArms` and `pythonBlankStrings`, name-matcher.ts:27942-27945,
/// :27980-27982 and :28079-28081). A backslash skips the character after it.
pub fn python_string_close(chars: &[char], at: usize) -> (usize, usize) {
    let c = chars[at];
    let q = if chars.get(at..at + 3) == Some(&[c, c, c][..]) { 3 } else { 1 };
    let mut j = at + q;
    while j < chars.len() && chars.get(j..j + q).is_none_or(|s| s.iter().any(|&x| x != c)) {
        j += if chars[j] == '\\' { 2 } else { 1 };
    }
    (j, q)
}
