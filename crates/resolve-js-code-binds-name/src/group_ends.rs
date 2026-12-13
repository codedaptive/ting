//! `group_ends`: `group_end` at every offset of a text, as one table (4fdda779 name-matcher.ts:14024-14026:
//! PARAM_BRACE, PARAM_BRACKET).

/// `group_end(t, p, open, close)` for every `p`, read from the end of `t` in one pass. `group_end` scans from `p + 1`
/// at depth one, enters depth two at an opener, returns to depth one past a closer there, and gives `None` at a third
/// opener or the text's end. So with `f[k]` the answer of a depth-one scan from `k` and `g[k]` that of a depth-two
/// scan, both `None` at the end: `f[k]` is `k + 1` at a closer, `g[k + 1]` at an opener, else `f[k + 1]`; `g[k]` is
/// `f[k + 1]` at a closer, `None` at an opener, else `g[k + 1]`. Entry `p` holds `f[p + 1]`; past the table, `None`.
pub(crate) fn group_ends(t: &[u8], open: u8, close: u8) -> Vec<Option<usize>> {
    let mut ends = vec![None; t.len()];
    let (mut f, mut g) = (None, None);
    for k in (0..t.len()).rev() {
        ends[k] = f;
        (f, g) = match t[k] {
            b if b == close => (Some(k + 1), f),
            b if b == open => (g, None),
            _ => (f, g),
        };
    }
    ends
}
