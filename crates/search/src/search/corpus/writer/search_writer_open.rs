use std::path::Path;

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use ::store::location::search_index_file_path;

impl SearchWriter {
    pub fn open(db_path: &Path) -> Result<SearchWriter, String> {
        let sidecar = search_index_file_path(db_path);
        admit_writer_sidecar(&sidecar)?;
        Ok(SearchWriter {
            sidecar,
            handles: None,
            batch: None,
            begin_meta: None,
            pending: Vec::new(),
        })
    }
}
