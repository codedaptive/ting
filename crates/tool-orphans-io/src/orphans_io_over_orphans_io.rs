//! `OrphansIo` for `OrphansIoOver`.

use super::{OrphansIoOver, ProjectIo};
use tool_orphans_model::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for OrphansIoOver<'_> {
    /// The file at the merge base, at its old path for a rename; a file git has no text for, or a failed read, is
    /// `None` (the fork's `git show` answering null).
    fn pre_image(&self, file: &ChangedFile) -> Option<String> {
        let path = file.old_path.as_deref().unwrap_or(&file.path);
        self.vcs.file_at_revision(self.root, &self.merge_base, path).ok().flatten()
    }

    /// The file's current text, as `ProjectIo` reads it under the same root.
    fn source(&self, path: &str) -> Option<String> {
        ProjectIo { root: self.root, search: self.search }.source(path)
    }

    /// The `search` closure's answer for `pattern` and `max_hits`, unchanged.
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
