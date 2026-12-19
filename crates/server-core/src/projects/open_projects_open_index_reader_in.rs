use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use ::store::OverlayBase;
use std::path::Path;

impl OpenProjects {
    pub fn open_index_reader_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<Box<dyn OverlayBase>, String>> {
        let open = self.index_reader.as_ref()?;
        Some(open(&canonical_with_missing_tail(root), folder))
    }
}
