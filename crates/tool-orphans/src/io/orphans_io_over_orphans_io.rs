use super::OrphansIoOver;
use crate::orphans::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for OrphansIoOver<'_> {
    fn pre_image(&self, file: &ChangedFile) -> Option<String> {
        let path = file.old_path.as_deref().unwrap_or(&file.path);
        self.vcs.file_at_revision(self.root, &self.merge_base, path).ok().flatten()
    }

    fn source(&self, path: &str) -> Option<String> {
        (self.read)(path).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }

    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
