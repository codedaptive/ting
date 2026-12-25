use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

pub(crate) static FAILING_CLOSES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub(crate) fn close_fails_at(path: &Path) -> bool {
    FAILING_CLOSES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|failing| failing == path)
}
