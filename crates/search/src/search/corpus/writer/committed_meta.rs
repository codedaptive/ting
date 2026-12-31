//! `SearchWriter::committed_meta`: the sidecar's committed meta row, the read `stamped` and
//! `stamped_content_revision` share.

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use crate::search::corpus::read_search_meta::read_search_meta;
use crate::search::corpus::search_meta::SearchMeta;

impl SearchWriter {
    /// The `search_meta` row as last committed, `None` when there is no corpus yet; what an open batch holds is not
    /// read. With the writer's connections open it reads through them; with none open (no write since `open`, or
    /// after `discard` or a failed commit) it reads the sidecar read-only (`admit_writer_sidecar`), creating no sidecar
    /// and writing nothing but SQLite's own crash recovery, and refuses a sidecar a newer Ting wrote.
    pub(super) fn committed_meta(&mut self) -> Result<Option<SearchMeta>, String> {
        match self.handles.as_ref() {
            Some(handles) => read_search_meta(handles.rows.as_ref()),
            None => match admit_writer_sidecar(&self.sidecar)? {
                Some(storage) => read_search_meta(storage.row_store().as_ref()),
                None => Ok(None),
            },
        }
    }
}
