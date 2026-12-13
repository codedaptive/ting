//! `line_starts`: the fork's `MyBatisExtractor.computeLineStarts`, and the `lineStarts` of
//! `VueExtractor.extractTemplateCalls`.

/// The offset each line of `view` starts at: 0, then one past every `\n` (a `\r` alone does not end a line).
pub fn line_starts(view: &[u8]) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(view.iter().enumerate().filter(|(_, &b)| b == b'\n').map(|(i, _)| i + 1));
    starts
}
