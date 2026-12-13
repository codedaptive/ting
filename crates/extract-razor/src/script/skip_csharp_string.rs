//! `skip_csharp_string`: the fork's `skipString` in `src/extraction/razor-script.ts`.

/// Past a C# string or character literal at `at`, or its unescaped newline or the input's end.
pub(crate) fn skip_csharp_string(s: &[u8], at: usize) -> usize {
    let quote = s[at];
    let verbatim = at > 0 && s[at - 1] == b'@';
    let mut i = at + 1;
    while i < s.len() {
        match s[i] {
            b'\\' if !verbatim => i += 1,
            c if c == quote => {
                if verbatim && s.get(i + 1) == Some(&quote) {
                    i += 1;
                } else {
                    return i + 1;
                }
            }
            b'\n' if !verbatim => return i,
            _ => {}
        }
        i += 1;
    }
    s.len()
}
