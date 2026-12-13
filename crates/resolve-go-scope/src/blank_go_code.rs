//! `blank_go_code`: Go source with comments and string contents blanked.

/// `src` with its comments and the contents of its strings and runes turned to spaces, newlines kept (fork
/// `blankGoCode`, `src/resolution/name-matcher.ts:3721-3762`). Each blanked character becomes as many spaces as it
/// has UTF-8 bytes, so every byte offset and line of `src` stays where it was.
pub fn blank_go_code(src: &str) -> String {
    let ranges = blanked_ranges(src.as_bytes());
    let mut out = String::with_capacity(src.len());
    let mut range = ranges.iter().peekable();
    for (i, ch) in src.char_indices() {
        while range.next_if(|&&(_, to)| to <= i).is_some() {}
        match range.peek() {
            Some(&&(from, _)) if from <= i && ch != '\n' => (0..ch.len_utf8()).for_each(|_| out.push(' ')),
            _ => out.push(ch),
        }
    }
    out
}

/// The byte ranges to blank, in order: a `//` comment to its line's end, a `/* */` comment whole, and the inside of
/// a raw string, an interpreted string or a rune (fork lines 3733-3758). An unterminated one runs to the end; an
/// interpreted string or rune also ends at its line's end.
fn blanked_ranges(src: &[u8]) -> Vec<(usize, usize)> {
    let find = |from: usize, needle: &[u8]| {
        src.get(from..)
            .and_then(|rest| rest.windows(needle.len()).position(|w| w == needle))
            .map(|at| from + at)
    };
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        match c {
            b'/' if src.get(i + 1) == Some(&b'/') => {
                let end = find(i, b"\n").unwrap_or(src.len());
                ranges.push((i, end));
                i = end;
            }
            b'/' if src.get(i + 1) == Some(&b'*') => {
                let end = find(i + 2, b"*/").map_or(src.len(), |at| at + 2);
                ranges.push((i, end));
                i = end;
            }
            b'`' => {
                let end = find(i + 1, b"`").unwrap_or(src.len());
                ranges.push((i + 1, end));
                i = end + 1;
            }
            b'"' | b'\'' => {
                let mut j = i + 1;
                while j < src.len() {
                    match src[j] {
                        b'\\' => j += 2,
                        d if d == c || d == b'\n' => break,
                        _ => j += 1,
                    }
                }
                let end = j.min(src.len());
                ranges.push((i + 1, end));
                i = end + 1;
            }
            _ => i += 1,
        }
    }
    ranges
}
