//! `OrphansIo` for `ProjectIo`; `OrphansIoOver` reads its current text through this impl.

use super::ProjectIo;
use tool_orphans_model::{OrphansIo, SearchHits};

impl OrphansIo for ProjectIo<'_> {
    /// Always None: a Xiu answer reads no diff, so there is no merge-base text.
    fn pre_image(&self, _path: &str) -> Option<String> {
        None
    }

    /// The file's current text, read only when its real location is inside the root (fork
    /// `validatePathWithinRoot`): a path leading outside, a missing file or a failed read is `None`. Invalid UTF-8
    /// is replaced with U+FFFD, as the fork's `readFileSync(_, 'utf8')` decodes it.
    fn source(&self, path: &str) -> Option<String> {
        let real = self.sources.path_within_root(self.root, path)?;
        let bytes = self.sources.read_unbounded_source(&real).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The `search` closure's answer for `pattern` and `max_hits`, unchanged.
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
