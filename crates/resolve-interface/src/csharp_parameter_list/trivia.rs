/// C# source with its comments and the contents of its string and character literals blanked, newlines kept.
/// `@"…"` and `$@"…"` escape a quote by doubling it; the others by a backslash, and end at a line's end.
pub(super) fn blank_csharp_trivia(text: &str) -> String {
    let t = text.as_bytes();
    let mut out = Vec::with_capacity(t.len());
    let blank = |out: &mut Vec<u8>, part: &[u8]| {
        out.extend(part.iter().map(|&c| if c == b'\n' { c } else { b' ' }));
    };
    let mut i = 0;
    while i < t.len() {
        let c = t[i];
        let next = t.get(i + 1).copied();
        if c == b'/' && matches!(next, Some(b'/' | b'*')) {
            let stop = if next == Some(b'/') {
                t[i..]
                    .iter()
                    .position(|&b| b == b'\n')
                    .map_or(t.len(), |p| i + p)
            } else {
                t[i + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .map_or(t.len(), |p| i + 2 + p + 2)
            };
            blank(&mut out, &t[i..stop]);
            i = stop;
            continue;
        }
        if c == b'"' || c == b'\'' {
            let before = |k: usize| i.checked_sub(k).map(|p| t[p]);
            let verbatim = c == b'"'
                && (before(1) == Some(b'@')
                    || (before(2) == Some(b'@') && before(1) == Some(b'$')));
            let mut j = i + 1;
            while j < t.len() {
                let escaped = if verbatim {
                    t[j] == b'"' && t.get(j + 1) == Some(&b'"')
                } else {
                    t[j] == b'\\'
                };
                if escaped {
                    j += 2;
                    continue;
                }
                if t[j] == c || (!verbatim && t[j] == b'\n') {
                    break;
                }
                j += 1;
            }
            out.push(c);
            blank(&mut out, &t[i + 1..j.min(t.len())]);
            out.extend(t.get(j));
            i = j + 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
