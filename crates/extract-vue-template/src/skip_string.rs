//! `skip_string`: the fork's `skipString` (`src/extraction/vue-template-calls.ts`).

/// The offset just past the `'…'` or `"…"` string whose quote is at `i` in `s` (a `js_view`), a `\` escaping the
/// next unit; `end` when it does not close before `end`.
pub(crate) fn skip_string(s: &[u8], i: usize, end: usize) -> usize {
    let quote = s[i];
    let mut k = i + 1;
    while k < end {
        if s[k] == b'\\' {
            k += 2;
        } else if s[k] == quote {
            return k + 1;
        } else {
            k += 1;
        }
    }
    end
}
