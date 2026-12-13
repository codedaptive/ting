//! `OrphansIo` for `ProjectIo`; `OrphansIoOver` reads its current text through this impl.
//!
//! Tested through `project_io_tests.rs` (`project_io_reads_no_pre_image_no_missing_file_and_forwards_search`) and, for
//! a real file, `orphans_io_over_orphans_io_tests.rs` (`mod integration`, `source_reads_a_file_inside_the_root`).

use super::ProjectIo;
use tool_orphans_model::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for ProjectIo<'_> {
    /// Always None: a Xiu answer reads no diff, so there is no merge-base text.
    fn pre_image(&self, _file: &ChangedFile) -> Option<String> {
        None
    }

    /// The file's current text, read only when its real location is inside the root (fork
    /// `validatePathWithinRoot`): a path leading outside, a missing file or a failed read is `None`. Invalid UTF-8
    /// is replaced with U+FFFD, as the fork's `readFileSync(_, 'utf8')` decodes it.
    fn source(&self, path: &str) -> Option<String> {
        let bytes = std::fs::read(graph::disk::path_within_root(self.root, path)?).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The `search` closure's answer for `pattern` and `max_hits`, unchanged.
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
