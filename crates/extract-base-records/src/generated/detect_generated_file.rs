//! `detect_generated_file`: the `generated` flag the index stores for a file.

use super::has_generated_header;
use ::shared_files::is_generated_file;
use ::shared_files::is_minified_content;

/// The fork's `detectGeneratedFile`: the path convention, a banner in the header, or an unnamed minified script.
/// Decided once at index time, while the content is in memory; a relevance hint for ranking, not a filter.
pub fn detect_generated_file(file_path: &str, content: &str) -> bool {
    is_generated_file(file_path) || has_generated_header(content) || is_minified_content(file_path, content)
}
