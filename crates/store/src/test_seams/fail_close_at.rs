use std::path::Path;
use std::sync::PoisonError;

use super::failing_closes::FAILING_CLOSES;
use super::CloseFailureGuard;

pub fn fail_close_at(db_path: &Path) -> CloseFailureGuard {
    FAILING_CLOSES.lock().unwrap_or_else(PoisonError::into_inner).push(db_path.to_path_buf());
    CloseFailureGuard(db_path.to_path_buf())
}
