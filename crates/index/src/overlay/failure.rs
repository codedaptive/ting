use super::OverlayError;
use std::path::Path;
use ::store::StoreError;

pub(super) fn failure(path: &Path, err: impl ToString) -> OverlayError {
    OverlayError::Store(StoreError::Unreadable { path: path.to_owned(), reason: err.to_string() })
}
