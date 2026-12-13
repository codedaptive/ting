//! `SearchWriter::stamp`.

use super::search_writer::SearchWriter;
use search_sidecar::read_search_meta;
use search_sidecar::write_search_meta;
use search_sidecar::SearchMeta;

impl SearchWriter {
    /// Record that the sidecar matches the store at `revision`, naming no counter as its basis: the marker is cleared,
    /// so `stamped` answers `revision` while `stamped_content_revision` answers `None` (only `stamp_content_revision`
    /// records a `Store::content_revision` stamp). Inside a batch the stamp is held and written by `commit`, so a
    /// dropped batch keeps the previous stamp; outside one it is written at once, in its own statement. A batch
    /// committed without a stamp keeps the previous one, and a rebuild clears it: neither then claims a revision it
    /// was not told.
    ///
    /// An error, writing nothing, for a revision past `i64::MAX` (SQLite's largest integer), and outside a batch for a
    /// sidecar with no corpus yet (no rebuild and no commit): a stamp there would make a reader take an empty corpus
    /// for a real one.
    pub fn stamp(&mut self, revision: u64) -> Result<(), String> {
        self.write_stamp(revision, false)
    }

    /// Record that the sidecar matches the store at `content_revision` (`Store::content_revision`) and mark the stamp
    /// as taken from that counter, so `stamped_content_revision` answers it. Inside a batch the stamp and marker are
    /// held and written by `commit`, so a dropped batch keeps the previous ones; outside one they are written at once,
    /// in their own statement. A batch committed without a stamp keeps the previous one, a later `stamp` clears the
    /// marker, and a rebuild clears both.
    ///
    /// An error, writing nothing, for a revision past `i64::MAX` (SQLite's largest integer), and outside a batch for a
    /// sidecar with no corpus yet (no rebuild and no commit): a stamp there would make a reader take an empty corpus
    /// for a real one.
    pub fn stamp_content_revision(&mut self, content_revision: u64) -> Result<(), String> {
        self.write_stamp(content_revision, true)
    }

    /// Set the stamp to `revision` and its basis marker to `content_basis`: held in the open batch for `commit` to
    /// write, or, outside a batch, written at once in its own statement. An error, writing nothing, for a revision past
    /// `i64::MAX` (SQLite's largest integer), and outside a batch for a sidecar with no corpus yet (no rebuild and no
    /// commit): a stamp there would make a reader take an empty corpus for a real one.
    pub(super) fn write_stamp(&mut self, revision: u64, content_basis: bool) -> Result<(), String> {
        if i64::try_from(revision).is_err() {
            return Err(format!(
                "search sidecar: store revision {revision} is past SQLite's integers"
            ));
        }
        if let Some(batch) = self.batch.as_mut() {
            batch.store_revision = Some(revision);
            batch.content_basis = content_basis;
            return Ok(());
        }
        let rows = self.handles()?.rows.as_ref();
        let meta = read_search_meta(rows)?.ok_or_else(|| {
            "search sidecar: nothing to stamp before the first rebuild or commit".to_string()
        })?;
        let stamped = SearchMeta {
            store_revision: Some(revision),
            content_basis,
            ..meta
        };
        write_search_meta(rows, &stamped)
    }
}
