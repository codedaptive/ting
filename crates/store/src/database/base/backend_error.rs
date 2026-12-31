use persistence_kit::StorageError;

pub(in crate::database) fn backend_error(error: impl std::fmt::Display) -> StorageError {
    StorageError::BackendError { underlying: error.to_string() }
}
