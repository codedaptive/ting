//! `test_file_label`: the marker a file view's header carries for a test file.

use ::shared_files::is_test_path;

/// `" · test file"` for a path `is_test_path` calls a test, else empty: the fork's `handleFileView` puts this label
/// right after the bold path in every file-view header, so a reader knows the file is a test before reading it.
pub fn test_file_label(path: &str) -> &'static str {
    if is_test_path(path) {
        " · test file"
    } else {
        ""
    }
}
