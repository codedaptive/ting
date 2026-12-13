//! `number_source_lines`: source with Read's line numbers.

/// The fork's `numberSourceLines`: each line of `slice` (split on `\n`) as `<n>\t<line>`, counting from
/// `first_line_number`, the shape the Read tool gives (no padding).
pub fn number_source_lines(slice: &str, first_line_number: u32) -> String {
    slice
        .split('\n')
        .enumerate()
        .map(|(i, line)| format!("{}\t{line}", first_line_number as usize + i))
        .collect::<Vec<_>>()
        .join("\n")
}
