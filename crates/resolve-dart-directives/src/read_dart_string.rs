//! `read_dart_string`: a Dart string literal's value.

/// The string literal at byte `i` — `'…'`, `"…"`, triple-quoted or raw (`r'…'`) — as its value and the index past
/// it, or `None` when none starts there or it never closes (fork `readString`, `dart-libraries.ts:113-150`). An escape
/// keeps the character after its backslash; an interpolation `${…}` adds nothing to the value. A single-quoted
/// literal ends at a newline with no value.
pub(crate) fn read_dart_string(src: &str, mut i: usize) -> Option<(String, usize)> {
    let b = src.as_bytes();
    let raw = b.get(i) == Some(&b'r') && matches!(b.get(i + 1), Some(b'\'' | b'"'));
    if raw {
        i += 1;
    }
    let quote = *b.get(i).filter(|&&q| q == b'\'' || q == b'"')?;
    let triple = [quote; 3];
    let close: &[u8] = if b[i..].starts_with(&triple) { &triple } else { &triple[..1] };
    let mut j = i + close.len();
    let mut value = String::new();
    while j < b.len() {
        if b[j..].starts_with(close) {
            return Some((value, j + close.len()));
        }
        match b[j] {
            b'\n' if close.len() == 1 => return None,
            b'\\' if !raw => match src.get(j + 1..).and_then(|rest| rest.chars().next()) {
                Some(escaped) => {
                    value.push(escaped);
                    j += 1 + escaped.len_utf8();
                }
                None => j += 2,
            },
            b'$' if !raw && b.get(j + 1) == Some(&b'{') => j = past_interpolation(src, j + 2),
            _ => {
                let c = src.get(j..).and_then(|rest| rest.chars().next())?;
                value.push(c);
                j += c.len_utf8();
            }
        }
    }
    None
}

/// The index past the `}` closing an interpolation whose body starts at `j`, the strings inside it skipped.
fn past_interpolation(src: &str, mut j: usize) -> usize {
    let b = src.as_bytes();
    let mut depth = 1;
    while j < b.len() && depth > 0 {
        if let Some((_, end)) = read_dart_string(src, j) {
            j = end;
            continue;
        }
        match b[j] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        j += 1;
    }
    j
}
