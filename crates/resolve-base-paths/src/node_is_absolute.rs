//! `node_is_absolute`: Node's `path.isAbsolute` on either platform's rule.

/// Whether Node's `path.isAbsolute` calls `text` absolute: `path.posix.isAbsolute` when `win32` is false (a leading
/// `/`), `path.win32.isAbsolute` when it is true (a leading `/` or `\`, or an ASCII drive letter, `:` and a separator,
/// so `C:x` is not absolute). The fork runs the host's rule, so callers pass `cfg!(windows)`. Rust's
/// `Path::is_absolute` differs on Windows, where `/usr/include` has no drive and is not absolute.
pub fn node_is_absolute(text: &str, win32: bool) -> bool {
    let bytes = text.as_bytes();
    if !win32 {
        return bytes.first() == Some(&b'/');
    }
    let separator = |b: &u8| *b == b'/' || *b == b'\\';
    match bytes {
        [first, ..] if separator(first) => true,
        [drive, b':', third, ..] => drive.is_ascii_alphabetic() && separator(third),
        _ => false,
    }
}
