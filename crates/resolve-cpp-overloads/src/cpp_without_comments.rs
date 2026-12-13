//! `cpp_without_comments`: C++ text with each comment blanked to one space.

/// `text` with each `//` and `/* */` comment replaced by one space, the `\n` ending a line comment kept; string and
/// character literals, which end at their closing quote or the line's end, are kept whole (fork `cppWithoutComments`,
/// name-matcher.ts:33166-33189).
pub(crate) fn cpp_without_comments(text: &str) -> String {
    if !text.contains('/') {
        return text.to_owned();
    }
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'"' || c == b'\'' {
            let mut j = i + 1;
            while j < b.len() && b[j] != c && b[j] != b'\n' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            out.extend_from_slice(&b[i..(j + 1).min(b.len())]);
            i = j;
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            // Resume at the line's `\n`, which is kept.
            i = text[i..].find('\n').map_or(b.len(), |end| i + end - 1);
            out.push(b' ');
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i = text.get(i + 2..).and_then(|t| t.find("*/")).map_or(b.len(), |end| i + 2 + end + 1);
            out.push(b' ');
        } else {
            out.push(c);
        }
        i += 1;
    }
    // Every byte is copied in order or a whole comment replaced, so the output is the input's UTF-8 with comments cut.
    String::from_utf8_lossy(&out).into_owned()
}
