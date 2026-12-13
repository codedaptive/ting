//! `language_line`: one line of the status `Languages` section.

/// `- {language}: {files}`, with ` ({parsed} with symbols)` added when `parsed` is known and differs from
/// `files`, as the fork's `handleStatus` prints each language.
pub(super) fn language_line(language: &str, files: usize, parsed: Option<usize>) -> String {
    match parsed {
        Some(parsed) if parsed != files => format!("- {language}: {files} ({parsed} with symbols)"),
        _ => format!("- {language}: {files}"),
    }
}
