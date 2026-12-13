use crate::Store;
use shared::FileRecord;
use shared::Node;
use store_kit::StoreError;
use store_graph_adapter::native::FileReads;
use store_graph_adapter::native::FileWrites;
use store_graph_adapter::native::IndexLayer;
use store_types::BatchReport;
use store_types::ReplaceReport;
use store_types::StoreBatch;

impl Store {
    /// The record of the file at `path`, or `None` (the fork's `getFileByPath`; the primary key).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        if let Some(layer) = self.layer() {
            return FileReads::file_by_path(layer, path);
        }
        store_reads::file_by_path(self.db(), path)
    }

    /// `(path, content_hash)` of every file, ordered by path, reading only those two columns: what a sync compares
    /// against the hashes on disk (the fork's `getStaleFiles` reads whole records for the same).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        if let Some(layer) = self.layer() {
            return FileReads::file_hashes(layer);
        }
        store_reads::file_hashes(self.db())
    }

    /// Every file record, ordered by path (the fork's `getAllFiles`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        if let Some(layer) = self.layer() {
            return FileReads::all_files(layer);
        }
        store_reads::all_files(self.db())
    }

    /// The COBOL `file` nodes whose name is `member` followed by a dot and an extension, ignoring ASCII case on both
    /// sides (`member.cpy`, `MEMBER.CBL`), ordered by file path (the fork's `getCobolFilesByStem`).
    /// Every such name lowered sorts in the half-open range [`member.`, `member/`) because `/` is the byte after
    /// `.`, so this is a range seek on `idx_nodes_name_lower`, then a kind and language check.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads
    /// for LayeredStore`).
    pub fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer() {
            return FileReads::cobol_files_by_stem(layer, member);
        }
        store_reads::cobol_files_by_stem(self.db(), member)
    }

    /// The greatest file `indexed_at`, or `None` when no files are indexed (the fork's `getLastIndexedAt`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`IndexLayer for LayeredStore`).
    pub fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        if let Some(layer) = self.layer() {
            return IndexLayer::last_indexed_at(layer);
        }
        store_reads::last_indexed_at(self.db())
    }

    /// Write `batch` in one transaction: all of it or, on an error, none of it. The builder writes one file's
    /// extraction per batch, which keeps each hold on SQLite's write lock short for readers (design note, section
    /// 6). Nodes replace a stored id and add the segment vocabulary rows of their segmentable names; edges keep a stored duplicate;
    /// references are stored pending; file records replace a stored path (`write_rows`). The batch does not delete a file's earlier rows: `delete_file_rows`
    /// does that first, or `replace_file_rows` does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        if let Some(layer) = self.layer() {
            return FileWrites::write_batch(layer, batch);
        }
        store_writes::write_batch(self.db(), batch)
    }

    /// Write `batch` as `Store::write_batch` does and set each (key, value) of `metadata` as `Store::set_metadata`
    /// does, stamped `updated_at`, in one write transaction: all of it or, on an error, none of it. A reader is
    /// `StoreError::ReadOnly`. Like `write_batch`, `Store::revision` moves once per call; the content revision moves
    /// only when the batch changes index content (metadata is not content, so an empty batch moves only the
    /// revision). For a sync that records the revision it landed beside the rows that land it (server spec rule 11).
    /// On an overlay write handle (`LayeredStore::into_store`) the rows and metadata go to the overlay only, in one
    /// overlay transaction (`LayeredStore::write_batch_with_metadata`).
    pub fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.write_batch_with_metadata(batch, metadata, updated_at);
        }
        store_writes::write_batch_with_metadata(self.db(), batch, metadata, updated_at)
    }

    /// Delete every row of each file in `paths` (as `delete_file_rows`, in the order given), then write `batch` (as
    /// `write_batch`), all in one transaction: all of it or, on an error, none of it. A reader therefore sees each
    /// file either as it was or as the batch writes it, never absent or half-written in between, and the revision
    /// moves once. One path and its bundle is a sync's one-file replace; several paths and their bundles gathered
    /// in one batch is the per-batch replace (sync's `files_per_batch`); the advised bound is at most 200 files
    /// per batch, which `write_batch` does not enforce. `batch` may hold rows of files not in `paths` (a new file
    /// has nothing to delete), and a path with nothing stored deletes nothing.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        if let Some(layer) = self.layer() {
            return FileWrites::replace_file_rows(layer, paths, batch);
        }
        store_writes::replace_file_rows(self.db(), paths, batch)
    }

    /// Delete the file at `path` and everything that hangs off its nodes, in one transaction: edges from or to them,
    /// references from them, the nodes and their BM25 counts, the file record (`delete_rows_of_file`). Returns the
    /// number of nodes deleted; a path with nothing stored deletes nothing and returns 0. A file that is written
    /// again right after is `Store::replace_file_rows`, which does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return FileWrites::delete_file_rows(layer, path);
        }
        store_writes::delete_file_rows(self.db(), path)
    }
}
