//! `SearchWriter::stamped`.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// The revision the last committed stamp wrote, whichever call wrote it (`stamp`, or `stamp_content_revision`
    /// for a `Store::content_revision` stamp; the basis marker is not consulted), read from the sidecar: `None` when
    /// none was written since the last rebuild, or there is no corpus yet. A stamp held by an open batch is not read
    /// until its `commit`. It reads through the writer's connections, or read-only with none open
    /// (`committed_meta`), and refuses a sidecar a newer Ting wrote.
    pub fn stamped(&mut self) -> Result<Option<u64>, String> {
        Ok(self.committed_meta()?.and_then(|meta| meta.store_revision))
    }
}
