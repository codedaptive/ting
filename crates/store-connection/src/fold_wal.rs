use crate::Database;
use persistence_kit::Storage;
use store_kit::StoreError;
use store_wal::storage_wal_bytes;
use store_wal::TruncateOutcome;

impl Database {
    /// Fold the WAL into the database and truncate it to zero bytes, on a writer only (a reader gets
    /// `StoreError::ReadOnly`). It runs `Storage::with_bulk_writes` on an empty block, so the bracket's close does
    /// the fold and leaves the resting auto-checkpoint in force. Inside an open bulk bracket (`Database::with_cold_build`)
    /// it does nothing, and that bracket's close folds. A bracket that fails to open or close returns
    /// `StoreError::Kit`.
    ///
    /// A connection holding a read transaction makes the checkpoint stop short after the writer's busy timeout, and
    /// it still returns `Ok`: check `Database::wal_size_bytes` for the result. Store readers (`Database::open_reader`) hold
    /// no read transaction between calls, so a caller can fold at any point where none of its readers is mid-call.
    /// Call it outside any write transaction.
    pub fn fold_wal(&self) -> Result<(), StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let result = storage.with_bulk_writes(&mut || Ok(()));
        drop(storage);
        result.map_err(StoreError::Kit)
    }
}

impl Database {
    /// Run the Kit's TRUNCATE checkpoint on a writer, stopping before VACUUM.
    ///
    /// `Checkpointed` means the checkpoint ran; it may have been busy, so it does not mean the WAL is empty.
    /// `Refused` means the result did not establish that the checkpoint ran. A reader runs no Kit maintenance;
    /// an open write transaction, insufficient disk capacity or another Kit refusal prevents the checkpoint.
    /// An unexpected successful maintenance result is also classified as `Refused`.
    ///
    /// For a writer, takes the store's connection lock, so it never overlaps the connection swap inside
    /// `Database::reconnect`. It may run just before the swap on the old connection, or just after it on the new
    /// one before that connection's Kit `open`; both are safe. It does not serialise with row-handle work
    /// (that is how an open transaction makes it `Refused`). Overlapping the writer's heal thread
    /// (own connection) is safe.
    pub fn truncate_wal(&self) -> TruncateOutcome {
        if self.require_writer().is_err() {
            return TruncateOutcome::Refused;
        }
        let connection = self.lock_connection();
        store_wal::truncate_wal(&connection.storage)
    }
}

impl Database {
    /// The WAL size as the Kit reports it, reconstructed from whole frames and page size.
    /// Missing statistics or a statistics error mean zero; a header-only WAL also reports zero.
    pub fn wal_size_bytes(&self) -> u64 {
        storage_wal_bytes(&self.lock_connection().storage)
    }
}
