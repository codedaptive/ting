//! `identifier_at`: the Dart identifier starting at a byte index.

/// The identifier `[A-Za-z_$][\w$]*` starting at byte `i` of `src` (fork `IDENTIFIER`, `dart-libraries.ts:79`, a
/// sticky pattern), or `None`. Its characters are ASCII, as JavaScript's `\w` is.
pub fn identifier_at(src: &str, i: usize) -> Option<&str> {
    let b = src.as_bytes();
    let first = *b.get(i)?;
    if !(first.is_ascii_alphabetic() || first == b'_' || first == b'$') {
        return None;
    }
    let len = b[i..].iter().take_while(|&&c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$').count();
    src.get(i..i + len)
}
