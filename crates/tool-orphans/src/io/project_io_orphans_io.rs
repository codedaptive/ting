use super::ProjectIo;
use crate::orphans::{OrphansIo, SearchHits};
use tool_support::folder::view_file_bytes;
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for ProjectIo<'_> {
    fn pre_image(&self, _file: &ChangedFile) -> Option<String> {
        None
    }

    fn source(&self, path: &str) -> Option<String> {
        let bytes = view_file_bytes(self.project, self.top, path).ok().flatten()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
