use std::path::Path;

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;

impl SearchWriter {
    pub fn open(search_path: &Path) -> Result<SearchWriter, String> {
        admit_writer_sidecar(search_path)?;
        Ok(SearchWriter {
            sidecar: search_path.to_path_buf(),
            handles: None,
            batch: None,
            begin_meta: None,
            pending: Vec::new(),
        })
    }
}
