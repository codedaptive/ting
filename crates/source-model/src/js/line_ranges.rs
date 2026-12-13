//! `line_ranges`: the fork's `text.split('\n')`, as offsets.

/// The `[start, end)` offsets of each line of `view`, split at `\n` (excluded); a `\r` stays on its line, as in
/// JavaScript's `split('\n')`. A text ending in `\n` has an empty last line; an empty text has one empty line.
pub fn line_ranges(view: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, &b) in view.iter().enumerate() {
        if b == b'\n' {
            out.push((start, i));
            start = i + 1;
        }
    }
    out.push((start, view.len()));
    out
}
