use persistence_kit::{BulkWriteOptions, Storage, StorageError};

pub(super) fn merge_window(
    storage: &dyn Storage,
    dropped: &[&str],
    block: &mut dyn FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let mut failure = None;
    let result =
        storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
            storage.with_indices_dropped(dropped, &mut || {
                block().map_err(|error| {
                    failure = Some(error);
                    StorageError::BackendError {
                        underlying: "search base shard merge failed".into(),
                    }
                })
            })
        });
    match failure {
        Some(error) => Err(error),
        None => result.map_err(|error| error.to_string()),
    }
}
