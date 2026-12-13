//! `line_number`: the fork's `MyBatisExtractor.getLineNumber`; one more than the `\n`s before an offset, as the SFC
//! extractors count lines.

/// The 1-based line holding `offset`, given the text's `line_starts`: the number of lines that start at or before
/// it (the fork's binary search gives the same). An offset past the end is on the last line.
pub fn line_number(starts: &[usize], offset: usize) -> u32 {
    let line = starts.partition_point(|&start| start <= offset).max(1);
    u32::try_from(line).unwrap_or(u32::MAX)
}
