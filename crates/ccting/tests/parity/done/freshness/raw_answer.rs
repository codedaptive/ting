//! A raw answer file (bin/lib.sh's capture form) in its parts. A type with no behaviour has no sibling test;
//! split_raw's tests prove how it is filled.

/// The streams of one captured answer, each a list of lines, with the raw file's line numbers kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAnswer {
    /// The answer's stdout, line 1 of the file first.
    pub stdout: Vec<String>,
    /// The answer's stderr, the lines after `--- stderr ---`; empty when there is none.
    pub stderr: Vec<String>,
    /// The 1-based line of the file that holds `stderr[0]`.
    pub stderr_line: usize,
}
