//! Whether an answer line is a line of source.

/// True for a line of quoted source as explore and node print it: its line number, a tab, then the line.
pub fn is_source_line(line: &str) -> bool {
    line.split_once('\t').is_some_and(|(number, _)| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}
