//! `DartCode`: a Dart file's code as the chain reader reads it.

/// A Dart file's code with comments and string contents blanked (`blank_dart_code`), the byte offset where each line
/// starts, and the files of its library it names: its `part`s and the file it is `part of` (fork `DartCode`,
/// `name-matcher.ts:5453`). Paths are project-relative.
#[derive(Debug)]
pub struct DartCode {
    pub text: String,
    pub line_starts: Vec<usize>,
    pub parts: Vec<String>,
    pub part_of: Option<String>,
}
