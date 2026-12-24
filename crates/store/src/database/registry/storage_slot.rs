use persistence_kit::SqliteStorage;

pub(super) enum StorageSlot {
    Open(SqliteStorage),
    FailedCommit,
    Replaced,
}
