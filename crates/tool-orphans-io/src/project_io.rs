//! `ProjectIo`: the `OrphansIo` a Xiu answer reads through, the project's files and the indexed-text search with no
//! diff behind it.

use tool_orphans_model::SearchHits;
use std::path::Path;

/// The current text from the files under `root` and the text-mention search through `search` (pattern, hit cap).
/// It has no merge base: its `pre_image` is always None, since the Xiu answers read no diff.
pub struct ProjectIo<'a> {
    pub sources: &'a dyn source_api::SourceRead,
    pub root: &'a Path,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
