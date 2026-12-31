// codechi:test rit
use std::sync::Arc;

use super::run_in_transaction::run_in_transaction;
use super::transaction_failure::TransactionFailure;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_schema::search_schema;
use persistence_kit::{
    inmemory::InMemoryStorage, AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowKey,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageError, StorageObserver,
    StorageResult, StorageTransaction, TypedValue,
};

fn storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(RowKey::nil());
    storage.open(&search_schema()).unwrap();
    storage
}

struct FailingStorage {
    inner: InMemoryStorage,
    fail_begin: bool,
}

impl Storage for FailingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Storage::row_store(&self.inner) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { Storage::blob_store(&self.inner) }
    fn audit_log(&self) -> Arc<dyn AuditLog> { Storage::audit_log(&self.inner) }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        assert_eq!(isolation, IsolationLevel::Serializable);
        if self.fail_begin {
            return Err(StorageError::BackendUnavailable { reason: "begin broke".into() });
        }
        self.inner.transaction(isolation, &mut |tx| {
            block(tx)?;
            Err(StorageError::BackendUnavailable { reason: "commit broke".into() })
        })
    }
}

#[test]
fn zut_success_commits_inserted_row() {
    let storage = storage();
    let result = run_in_transaction(&storage, &mut |rows| {
        rows.insert("search_docs", doc_row("n1", "a.ts", 2, DocTier::Base)).map_err(|e| e.to_string())?;
        Ok(())
    });
    assert_eq!(result, Ok(()));
    let found = Storage::row_store(&storage).query("search_docs", None, &[], None, None).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].get("node_id"), Some(&TypedValue::Text("n1".into())));
    assert_eq!(found[0].get("file_path"), Some(&TypedValue::Text("a.ts".into())));
    assert_eq!(found[0].get("length"), Some(&TypedValue::Int(2)));
    assert_eq!(found[0].get("tier"), Some(&TypedValue::Int(0)));
}

#[test]
fn zut_block_error_is_exact_and_rolls_back_insert() {
    let storage = storage();
    let result = run_in_transaction(&storage, &mut |rows| {
        rows.insert("search_docs", doc_row("n1", "a.ts", 2, DocTier::Base)).map_err(|e| e.to_string())?;
        Err("block failed: exact text".into())
    });
    assert_eq!(result, Err(TransactionFailure::Block("block failed: exact text".into())));
    assert_eq!(Storage::row_store(&storage).count("search_docs", None).unwrap(), 0);
}

#[test]
fn zut_begin_error_does_not_run_block() {
    let storage = FailingStorage { inner: storage(), fail_begin: true };
    let mut calls = 0;
    let result = run_in_transaction(&storage, &mut |_| { calls += 1; Ok(()) });
    assert_eq!(calls, 0);
    assert_eq!(result, Err(TransactionFailure::Begin("backend unavailable: begin broke".into())));
}

#[test]
fn zut_commit_error_runs_block_once() {
    let storage = FailingStorage { inner: storage(), fail_begin: false };
    let mut calls = 0;
    let result = run_in_transaction(&storage, &mut |_| { calls += 1; Ok(()) });
    assert_eq!(calls, 1);
    assert_eq!(result, Err(TransactionFailure::Commit("backend unavailable: commit broke".into())));
}
