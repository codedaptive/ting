//! `SearchWriter::stamped_content_revision`.

use super::search_writer::SearchWriter;

impl SearchWriter {
    /// The `Store::content_revision` the last committed stamp wrote: the stamp only when its basis marker is set
    /// (`stamp_content_revision` wrote it), `None` after a plain `stamp`, since the last rebuild, with no corpus yet,
    /// and in a sidecar older than format 4. A stamp held by an open batch is not read until its `commit`. It reads
    /// like `stamped` (`committed_meta`), with no connections open creating no sidecar and writing nothing but SQLite's
    /// own crash recovery, and refuses a sidecar a newer Ting wrote.
    pub fn stamped_content_revision(&mut self) -> Result<Option<u64>, String> {
        Ok(self
            .committed_meta()?
            .filter(|meta| meta.content_basis)
            .and_then(|meta| meta.store_revision))
    }
}
