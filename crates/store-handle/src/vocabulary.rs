use crate::Store;
use graph_api::SegmentVocabReads;
use graph_data::GraphError;
use store_kit::StoreError;

impl Store {
    /// True when `name_segment_vocab` has no row (the fork's `isNameSegmentVocabEmpty`, queries.ts:1124): an index
    /// whose vocabulary was never filled, which `Store::heal_segment_vocab_if_empty_before` then fills. One row is read
    /// at most, and a reader may ask. A file without the table counts as empty, as in the fork: the Kit reports
    /// SQLite's "no such table" as `StorageError::BackendError`, and only that message is taken for it; any other
    /// error is returned.
    pub fn is_name_segment_vocab_empty(&self) -> Result<bool, StoreError> {
        store_vocab::is_name_segment_vocab_empty(self.db())
    }

    /// At most `limit` `(segment, name)` rows of `name_segment_vocab` whose key sorts after `after` (every row for
    /// `None`), in `(segment, name)` order, which the table's primary key serves. Start at `None` and pass the last
    /// pair of each page to get the next; an empty page is the end. A keyset seek on the key: a page starts at the
    /// key's segment, not at the first row, and never loads the vocabulary whole. The search crate calls it through
    /// `SegmentVocabReads` to read the vocabulary the fork reads in its segment queries (queries.ts
    /// `getSegmentNameCounts` and the reads beside it).
    ///
    /// There is no join to `nodes`: a row whose node is gone is still returned, because the fork counts such stale
    /// rows too and drops them only in the node checks that follow. A reader may call it. A file without the
    /// table reads as empty, as `Store::is_name_segment_vocab_empty` takes it: the Kit reports SQLite's "no such
    /// table" as `StorageError::BackendError`, and only that message is taken for it; any other error is returned.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`SegmentVocabReads for LayeredStore`).
    pub fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(SegmentVocabReads::name_segment_vocab_after(layer, after, limit)?);
        }
        store_vocab::name_segment_vocab_after(self.db(), after, limit)
    }

    /// Delete every `name_segment_vocab` row in one write transaction (the fork's `clearNameSegmentVocab`,
    /// queries.ts:1101): a full index of a fresh database is to call it at its start, and node writes of a segmentable
    /// kind fill the table again. A reader is refused (`StoreError::ReadOnly`). The vocabulary is not index content,
    /// so the content revision stays where it was.
    /// On an overlay write handle (`LayeredStore::into_store`) it empties the overlay's own vocabulary only; the base's
    /// rows stay, so the merged vocabulary (the union) still holds them.
    pub fn clear_name_segment_vocab(&self) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.overlay().clear_name_segment_vocab();
        }
        store_vocab::clear_name_segment_vocab(self.db())
    }

    /// Make the segment vocabulary usable on an index that may never have filled it (the fork's
    /// `healSegmentVocabIfEmpty`, index.ts:2817): `Ok(true)` when `name_segment_vocab` has rows already, or
    /// when it was empty and has been rebuilt from the graph here (also when no node has a segmentable name, or no such
    /// name gives a segment: nothing is written); `Ok(false)` when the graph has no nodes, so there is nothing to fill
    /// it from. An error from the first emptiness read answers `Ok(true)`, as the fork's `catch { return false }` there
    /// means "not empty". The caller holds the index lock, so no index or sync writes meanwhile; the store takes no
    /// lock of its own.
    ///
    /// `before_write` is called once, immediately before the write transaction of the first page where a name gives a
    /// segment, so a caller can set a mark of its own before any vocabulary row is written. It is never called when
    /// nothing is written: the vocabulary has rows, the graph has no nodes, no segmentable name gives a segment, or
    /// the first emptiness read errs. Its error stops the heal with nothing written and is returned. A page where no
    /// name gives a segment opens no write transaction, so a heal moves the revision (`Store::revision`; on an overlay
    /// write handle, the overlay's own) only when it writes a vocabulary row.
    ///
    /// The rebuild writes through a writer: this store when it is one; on a reader, a writer this opens at the same
    /// path (`Store::open_writer`) and closes after, on success or error (even when nothing is written), as the fork
    /// opens a connection of its own. It reads the distinct names of segmentable nodes in pages of up to `REBUILD_PAGE`
    /// node rows (`segmentable_names_after`; a page holds fewer names when names repeat) and writes each page's
    /// segments (`insert_name_segments`) in one write transaction when a name gives one, the fork's
    /// `insertNameSegmentsBatch`. On an overlay write handle (`LayeredStore::into_store`) it heals the overlay's own
    /// vocabulary only, never opening a writer and never writing the base
    /// (`LayeredStore::heal_segment_vocab_if_empty`).
    pub fn heal_segment_vocab_if_empty_before(
        &self,
        before_write: impl FnOnce() -> Result<(), StoreError>,
    ) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.heal_segment_vocab_if_empty(Box::new(before_write));
        }
        store_vocab::heal_segment_vocab_if_empty_before(self.db(), before_write)
    }

    /// In one write transaction, delete every `name_segment_vocab` row whose name no node of a segmentable kind
    /// carries (the fork's `pruneNameSegmentVocab`, queries.ts:1115, `name NOT IN (SELECT name FROM nodes WHERE
    /// kind NOT IN ('file', 'import'))`): a name deleted or renamed since it was written, or one only an import
    /// carries. A full index over an existing graph is to call it once everything is stored. The Kit has no subquery,
    /// so the segmentable node names are read here and the rest left to `delete_uncarried_vocab_names`; the rows left
    /// are those the fork's statement leaves. A reader is refused (`StoreError::ReadOnly`).
    /// On an overlay write handle (`LayeredStore::into_store`) it prunes the overlay's own vocabulary against the
    /// names of the merged view and never writes the base (`LayeredStore::prune_name_segment_vocab`).
    pub fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.prune_name_segment_vocab();
        }
        store_vocab::prune_name_segment_vocab(self.db())
    }
}

/// Calls the inherent method of the same name.
impl SegmentVocabReads for Store {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, GraphError> {
        Ok(Store::name_segment_vocab_after(self, after, limit)?)
    }
}
