//! `identifier_len`: the fork's `/^[A-Za-z_$][\w$]*/` at the start of a text (4fdda779 frameworks/react.ts:1661,
//! 1703, 1747).

/// The length of the identifier at the start of `s` (`[A-Za-z_$][\w$]*`), 0 when none starts there.
pub fn identifier_len(s: &str) -> usize {
    let b = s.as_bytes();
    if !b
        .first()
        .is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_' || c == b'$')
    {
        return 0;
    }
    1 + b[1..]
        .iter()
        .take_while(|&&c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
        .count()
}
