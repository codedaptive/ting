//! `dart_group_close`: the `)` closing a `(`.

/// How far the `)` is looked for, in bytes (the fork's 8000 UTF-16 units: the same on ASCII). It bounds the walk to
/// one argument list, however long.
const REACH: usize = 8000;

/// The byte offset of the `)` closing the `(` at `open` (fork `dartGroupClose`, `name-matcher.ts:6057-6064`); `None`
/// when it is not within `REACH`.
pub fn dart_group_close(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0i64;
    for k in (open..bytes.len()).take_while(|k| k - open < REACH) {
        match bytes[k] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}
