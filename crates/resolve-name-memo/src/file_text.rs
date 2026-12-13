//! `FileText`: a file's text and its lines, as `ExactNameMemo` keeps them.

/// The text of a file as read, and its lines: split at `\n`, each without a trailing `\r` (as `file_lines` splits
/// them), so `lines[i]` is line `i + 1`.
#[derive(Debug)]
pub struct FileText {
    pub text: String,
    pub lines: Vec<String>,
}
