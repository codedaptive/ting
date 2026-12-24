use crate::database::{Store, StoreError, TruncateOutcome};

pub(super) fn checkpoint(store: &Store) -> Result<(), StoreError> {
    store.require_writer()?;
    match store.truncate_wal() {
        TruncateOutcome::Checkpointed => Ok(()),
        TruncateOutcome::Refused => Err(StoreError::NotCheckpointed {
            path: store.path().to_path_buf(),
        }),
    }
}
