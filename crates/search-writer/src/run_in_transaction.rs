//! `run_in_transaction`: one PersistenceKit transaction on a file's storage.

use persistence_kit::{IsolationLevel, RowStore, Storage, StorageError};

/// Run `block` in one serializable transaction on `storage`, handing it the transaction's row store: `Ok` from the
/// block commits, an error rolls back. On SQLite the transaction takes the write lock when it starts and holds it
/// until it ends, and its row store runs on the same connection as `storage.row_store()`.
///
/// The Kit carries only its own error type, so the block's error goes through it as a `StorageError` and its
/// original text is kept here: a failure is `Block` with exactly that text, `Begin` when the block never ran, and
/// `Commit` when the block succeeded and the transaction still failed.
pub(super) fn run_in_transaction(
    storage: &dyn Storage,
    block: &mut dyn FnMut(&dyn RowStore) -> Result<(), String>,
) -> Result<(), TransactionFailure> {
    let mut ran = false;
    let mut failed = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        ran = true;
        block(tx.row_store().as_ref()).map_err(|err| {
            let underlying = err.clone();
            failed = Some(err);
            StorageError::BackendError { underlying }
        })
    });
    match (outcome, failed) {
        (Ok(()), _) => Ok(()),
        (Err(_), Some(err)) => Err(TransactionFailure::Block(err)),
        (Err(err), None) if ran => Err(TransactionFailure::Commit(err.to_string())),
        (Err(err), None) => Err(TransactionFailure::Begin(err.to_string())),
    }
}

/// Why `run_in_transaction` did not commit, each with its error text: the transaction could not start (the block
/// never ran), the block returned an error (the Kit rolled the transaction back), or the block succeeded and the
/// commit failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TransactionFailure {
    /// The Kit's error from starting the transaction.
    Begin(String),
    /// The block's own error, exactly as it returned it.
    Block(String),
    /// The Kit's error from committing after the block succeeded.
    Commit(String),
}
