//! `template_end`: the end of a JavaScript template literal (fork 4fdda779, tier-synthesizer.ts:96-119).

/// Byte index of the backtick closing the template that opens at `open`, stepping over escapes and `${…}`
/// substitutions (a template nested in one included); `s.len()` when it never closes (4fdda779 :96-119).
pub(crate) fn template_end(s: &str, open: usize) -> usize {
    let b = s.as_bytes();
    let mut i = open + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'`' => return i,
            b'$' if b.get(i + 1) == Some(&b'{') => i = substitution_end(s, i + 1),
            _ => {}
        }
        i += 1;
    }
    b.len()
}

/// Index of the `}` closing the substitution whose `{` is at `open`; `s.len()` when it never closes.
fn substitution_end(s: &str, open: usize) -> usize {
    let b = s.as_bytes();
    let mut depth = 0;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            b'`' => i = template_end(s, i),
            _ => {}
        }
        i += 1;
    }
    i
}
