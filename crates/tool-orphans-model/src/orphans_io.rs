//! `OrphansIo`: what `find_orphans` reads besides the index (fork orphans.ts `OrphansIO`).

use super::SearchHits;
use tool_support::queries_shared::ChangedFile;

/// The pre-image and working-tree text of a file, and the text-mention search.
pub trait OrphansIo {
    /// The file's text at the merge base (at `old_path`, else `path`), or `None` when it cannot be read.
    fn pre_image(&self, file: &ChangedFile) -> Option<String>;
    /// The file's current text, by project-relative path, or `None` when it cannot be read.
    fn source(&self, path: &str) -> Option<String>;
    /// Every indexed file searched for the regex `pattern`, keeping at most `max_hits` hits, one per matching
    /// line. `Err` when the search could not run; its text is the failure message.
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String>;
}
