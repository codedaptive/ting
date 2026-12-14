//! `OrphansIoOver`: the `OrphansIo` one orphans call reads through (fork index.ts `runOrphans`'s `io`).

use tool_orphans_model::SearchHits;
use std::path::Path;
use ccvcslib::{Revision, Vcs};

/// The pre-image from `vcs` at `merge_base`, the current text from the files under `root`, and the text-mention
/// search through `search` (pattern, hit cap). Owns nothing but the merge-base id.
pub struct OrphansIoOver<'a> {
    pub vcs: &'a dyn Vcs,
    pub sources: &'a dyn source_api::SourceRead,
    pub root: &'a Path,
    pub merge_base: Revision,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
