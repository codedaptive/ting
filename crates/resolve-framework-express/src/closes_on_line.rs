//! Whether a quote closes on its own line (fork 4fdda779 src/resolution/frameworks/express.ts:421-429).

/// Whether the quote byte at `i` has an unescaped matching quote before the next `\n`. A `\` skips the byte after it,
/// even a `\n`, as the fork's loop does.
pub(crate) fn closes_on_line(s: &str, i: usize) -> bool {
    let b = s.as_bytes();
    let Some(&q) = b.get(i) else {
        return false;
    };
    let mut k = i + 1;
    while k < b.len() && b[k] != b'\n' {
        if b[k] == b'\\' {
            k += 1;
        } else if b[k] == q {
            return true;
        }
        k += 1;
    }
    false
}
