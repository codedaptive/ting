//! `line_end`: where a line of a span ends (4fdda779 callback-synthesizer.ts:2353-2361).

/// The byte offset of the `\n` that ends the `index`th line of `src`, counted from 0; `src.len()` when that line is
/// the last.
pub(crate) fn line_end(src: &str, index: usize) -> usize {
    src.match_indices('\n')
        .nth(index)
        .map_or(src.len(), |(at, _)| at)
}
