//! `src` with ranges turned to spaces, line breaks kept (4fdda779 jsx-code.ts:109-125).

/// `blanks` holds start and end pairs, in order; a range starting before the previous one's end is skipped, as the
/// fork skips it. One space per char, so every char keeps its index.
pub fn blank_ranges(src: &[char], blanks: &[usize]) -> String {
    let mut out = src.to_vec();
    let mut from = 0;
    for pair in blanks.chunks_exact(2) {
        let (start, end) = (pair[0], pair[1]);
        if start < from {
            continue;
        }
        for c in &mut out[start..end] {
            if *c != '\r' && *c != '\n' {
                *c = ' ';
            }
        }
        from = end;
    }
    out.into_iter().collect()
}
