use super::ProjectIo;
use crate::orphans::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for ProjectIo<'_> {
    fn pre_image(&self, _file: &ChangedFile) -> Option<String> {
        None
    }

    fn source(&self, path: &str) -> Option<String> {
        let path = graph::disk::path_within_root_in(self.files, self.root, path)?;
        let bytes = self.files.read_file(&path, u64::MAX).ok()?.bytes?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
