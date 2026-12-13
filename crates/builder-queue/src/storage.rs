use crate::error::BuilderQueueError;
use crate::queue::BuilderQueue;
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueError, QueueKit, StreamId};
use std::path::Path;
use std::sync::Arc;

impl BuilderQueue {
    /// Run `call` on the queue's backend. On a failure the connection is replaced before the error is returned, as a
    /// safeguard: PersistenceKit rolls back a failed `COMMIT` itself (`nest_commit`),
    /// but if that rollback failed too, SQLite's transaction stays open and keeps the file's write lock. Dropping the
    /// old connection closes it, which rolls the open transaction back. The table already exists, so the fresh
    /// connection skips `open_schema` (it writes, and would wait on that very lock if the old connection were still
    /// open). When no fresh connection can be made, the old one stays, with its transaction if one is still open.
    pub(crate) fn kit_call<T>(
        &mut self,
        call: impl FnOnce(&PersistenceKitBackend) -> Result<T, QueueError>,
    ) -> Result<T, BuilderQueueError> {
        call(self.kit.backend()).map_err(|err| {
            if let Ok(storage) = connect_queue_file(&self.path) {
                self.kit = QueueKit::new(PersistenceKitBackend::new(storage));
            }
            BuilderQueueError::Kit(err.to_string())
        })
    }
}

/// A QueueKit queue connected to the file at `path`, with the Kit's table created or migrated.
pub(crate) fn open_kit(path: &Path) -> Result<QueueKit<PersistenceKitBackend>, BuilderQueueError> {
    let storage = connect_queue_file(path)?;
    PersistenceKitBackend::open_schema(storage.as_ref()).map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(QueueKit::new(PersistenceKitBackend::new(storage)))
}

/// How long a queue call waits for SQLite's lock. Only the builder holding the drain lease writes the file, so a
/// wait means a stuck process, not contention.
const QUEUE_BUSY_TIMEOUT_SECS: f64 = 5.0;

/// A connection to the queue file at `path`; the Kit creates the file and its folder when missing. Nothing is
/// written yet (QueueKit's table is opened by `open_kit`).
pub(crate) fn connect_queue_file(path: &Path) -> Result<Arc<dyn Storage>, BuilderQueueError> {
    let text = path.to_str().ok_or_else(|| BuilderQueueError::InvalidPath { path: path.to_path_buf() })?;
    let backend = BackendConfiguration::Sqlite { path: text.to_string(), busy_timeout_secs: QUEUE_BUSY_TIMEOUT_SECS };
    let storage = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(Arc::new(storage))
}

/// The one stream of the queue file. QueueKit names the drain lease after it (`ccting-builder.drain.lease`), which
/// sits in the state folder beside the queue file, so it carries Ting's name too.
pub(crate) fn builder_stream() -> StreamId {
    StreamId("ccting-builder".to_string())
}
