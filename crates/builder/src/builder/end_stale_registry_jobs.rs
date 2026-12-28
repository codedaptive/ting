use std::path::Path;

use crate::BuilderQueueError;
use ::store::registry::Registry;

pub fn end_stale_registry_jobs(state_dir: &Path, now_ms: i64) -> Result<usize, BuilderQueueError> {
    let registry = Registry::open_rebuilding(state_dir, now_ms)
        .map_err(|error| BuilderQueueError::Kit(format!("could not open the graph registry: {error}")))?;
    registry.end_stale_jobs(&[])
        .map_err(|error| BuilderQueueError::Kit(format!("could not end stale registry jobs: {error}")))
}
