//! `unquote_c`: the name inside a C-quoted path from a git patch header (fork diff.ts:412-462).

/// The name inside the C-quoted path that opens `raw`, or `None` when `raw` is not one git writes: no opening
/// quote, no closing quote, or an escape git does not produce. git quotes a path holding `"`, `\` or a control
/// character in patch headers even with `core.quotePath=false`, while `--name-status -z` never quotes, so a header
/// is decoded to match the name-status path. The escapes are git's (`unquote_c_style` in git's quote.c): the named
/// ones, and `\NNN`, three octal digits for one byte with a first digit of at most 3. `raw` is walked as UTF-8
/// bytes (`"` and `\` never occur inside a multi-byte character) and the decoded bytes are read as UTF-8, invalid
/// sequences replaced. What follows the closing quote is dropped.
pub(crate) fn unquote_c(raw: &str) -> Option<String> {
    let src = raw.as_bytes();
    if src.first() != Some(&b'"') {
        return None;
    }
    let mut out = Vec::new();
    let mut i = 1;
    while let Some(&b) = src.get(i) {
        if b == b'"' {
            return Some(String::from_utf8_lossy(&out).into_owned());
        }
        if b != b'\\' {
            out.push(b);
            i += 1;
            continue;
        }
        if let Some(named) = src.get(i + 1).copied().and_then(named_escape) {
            out.push(named);
            i += 2;
            continue;
        }
        out.push(octal_byte(src.get(i + 1..i + 4)?)?);
        i += 4;
    }
    None
}

/// The byte one of git's named C escapes stands for.
fn named_escape(e: u8) -> Option<u8> {
    match e {
        b'a' => Some(0x07),
        b'b' => Some(0x08),
        b't' => Some(0x09),
        b'n' => Some(0x0a),
        b'v' => Some(0x0b),
        b'f' => Some(0x0c),
        b'r' => Some(0x0d),
        b'"' => Some(b'"'),
        b'\\' => Some(b'\\'),
        _ => None,
    }
}

/// The byte three octal digits spell, or `None` when they are not octal or the first exceeds 3.
fn octal_byte(digits: &[u8]) -> Option<u8> {
    let first_fits = digits.first().is_some_and(|d| (b'0'..=b'3').contains(d));
    let all_octal = digits.iter().all(|d| (b'0'..=b'7').contains(d));
    (first_fits && all_octal).then(|| digits.iter().fold(0, |acc, d| (acc << 3) | (d - b'0')))
}
