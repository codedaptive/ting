//! `SearchWriter::stamped`.

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use search_sidecar::read_search_meta;
use search_sidecar::SearchMeta;

impl SearchWriter {
    /// The revision the last committed stamp wrote, whichever call wrote it (`stamp`, or `stamp_content_revision`
    /// for a `Store::content_revision` stamp; the basis marker is not consulted), read from the sidecar: `None` when
    /// none was written since the last rebuild, or there is no corpus yet. A stamp held by an open batch is not read
    /// until its `commit`. It reads through the writer's connections, or read-only with none open
    /// (`committed_meta`), and refuses a sidecar a newer Tessera wrote.
    pub fn stamped(&mut self) -> Result<Option<u64>, String> {
        Ok(self.committed_meta()?.and_then(|meta| meta.store_revision))
    }

    /// The `Store::content_revision` the last committed stamp wrote: the stamp only when its basis marker is set
    /// (`stamp_content_revision` wrote it), `None` after a plain `stamp`, since the last rebuild, with no corpus yet,
    /// and in a sidecar older than format 4. A stamp held by an open batch is not read until its `commit`. It reads
    /// like `stamped` (`committed_meta`), with no connections open creating no sidecar and writing nothing but SQLite's
    /// own crash recovery, and refuses a sidecar a newer Tessera wrote.
    pub fn stamped_content_revision(&mut self) -> Result<Option<u64>, String> {
        Ok(self
            .committed_meta()?
            .filter(|meta| meta.content_basis)
            .and_then(|meta| meta.store_revision))
    }

    /// The `search_meta` row as last committed, `None` when there is no corpus yet; what an open batch holds is not
    /// read. With the writer's connections open it reads through them; with none open (no write since `open`, or
    /// after `discard` or a failed commit) it reads the sidecar read-only (`admit_writer_sidecar`), creating no sidecar
    /// and writing nothing but SQLite's own crash recovery, and refuses a sidecar a newer Tessera wrote.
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
