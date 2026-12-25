// codechi:test zit
use std::sync::Arc;

use super::super::open_writer_handles::open_writer_handles;
use super::super::search_writer::SearchWriter;
use crate::search::corpus::corpus_test_support::{docs_of, kit_hits, node};
use crate::search::corpus::search_meta::SearchMeta;
use crate::search::corpus::sidecar_storage::sidecar_storage;
use crate::search::corpus::write_search_meta::write_search_meta;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use persistence_kit::{
    AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, Storage, StorageError, StorageObserver, StorageResult, StorageTransaction,
};

struct FailingStorage {
    inner: Arc<dyn Storage>,
    before_block: bool,
}

impl Storage for FailingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        if !self.before_block {
            self.inner.transaction(isolation, block)?;
        }
        Err(StorageError::BackendError { underlying: "injected failure".into() })
    }
}

fn writer_with_failure(sidecar: &std::path::Path, before_block: bool) -> SearchWriter {
    let mut handles = open_writer_handles(sidecar).unwrap();
    handles.storage = Arc::new(FailingStorage { inner: handles.storage.clone(), before_block });
    SearchWriter { sidecar: sidecar.into(), handles: Some(handles), batch: None, begin_meta: None, pending: Vec::new() }
}

#[test]
fn zit_changed_meta_rejects_batch_and_keeps_nothing() {
    let dir = TempDir::new("writer-conflicting-meta");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&[node("n1", "old", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("n2", "rejected", "a.ts")]).unwrap();
    let other = sidecar_storage(&writer.sidecar, 1.0).unwrap();
    write_search_meta(Storage::row_store(&other).as_ref(), &SearchMeta {
        documents: 2, total_tokens: 5, base_generation: 1, delta_generation: 1, store_revision: None,
        content_basis: false,
    }).unwrap();
    let error = writer.commit().unwrap_err();
    assert!(error.contains("changed under the batch"), "{error}");
    assert_eq!(docs_of(&writer.sidecar), [("n1".to_string(), "a.ts".to_string(), 5, 0)]);
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "rejected").is_empty());
    assert!(writer.batch.is_none());
    assert!(writer.begin_meta.is_none());
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_some());
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("n3", "accepted", "a.ts")]).unwrap();
    writer.commit().unwrap();
    assert_eq!(kit_hits(&dir.join("ccting-search-delta.db"), "accepted"), ["n3"]);
}

#[test]
fn zit_commit_failure_discards_handles_and_ends_batch() {
    let dir = TempDir::new("writer-failed-commit");
    let mut writer = writer_with_failure(&dir.join("ccting-search.db"), false);
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("n1", "word", "a.ts")]).unwrap();
    assert!(writer.commit().unwrap_err().starts_with("search sidecar: commit: "));
    assert!(writer.handles.is_none());
    assert!(writer.batch.is_none());
}

#[test]
fn zit_begin_failure_keeps_handles_and_keeps_no_delta_postings() {
    let dir = TempDir::new("writer-failed-begin");
    let mut writer = writer_with_failure(&dir.join("ccting-search.db"), true);
    writer.begin().unwrap();
    writer.replace_file("a.ts", &[node("n1", "rejected", "a.ts")]).unwrap();
    assert!(writer.commit().unwrap_err().starts_with("search sidecar: commit: "));
    assert!(writer.handles.is_some());
    assert!(writer.batch.is_none());
    assert!(kit_hits(&dir.join("ccting-search-delta.db"), "rejected").is_empty());
    writer.begin().unwrap();
    writer.abort_batch();
}
