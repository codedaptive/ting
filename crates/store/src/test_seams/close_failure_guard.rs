use std::path::PathBuf;
use std::sync::PoisonError;

use super::failing_closes::FAILING_CLOSES;

pub struct CloseFailureGuard(pub(super) PathBuf);

impl Drop for CloseFailureGuard {
    fn drop(&mut self) {
        let mut failing = FAILING_CLOSES.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = failing.iter().position(|path| *path == self.0) {
            failing.remove(index);
        }
    }
}
