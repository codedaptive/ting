use std::path::Path;

use super::inspection_hang_bounds::HANG_LAST_RESORT;
use super::wait_until;

pub(super) fn inspection_started(state: &Path, role: &str) -> bool {
    wait_until(HANG_LAST_RESORT.as_secs(), || state.join(format!("{role}.pid")).exists())
}
