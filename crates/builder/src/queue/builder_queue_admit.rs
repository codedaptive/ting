use std::path::Path;

use super::{BuilderQueueError, JobKind, QueuedJob, MAINTENANCE_ROOT};
use crate::OverCeiling;

pub(super) fn builder_queue_admit(
    job: &QueuedJob,
    depth: &dyn Fn(&Path) -> Option<usize>,
) -> Result<(), BuilderQueueError> {
    let root = match job.kind {
        JobKind::PrepareGraph | JobKind::BuildRootGraph => job
            .folder
            .as_deref()
            .filter(|folder| !folder.is_empty())
            .ok_or_else(|| BuilderQueueError::Kit("graph job has no folder".into()))?,
        _ if job.root == MAINTENANCE_ROOT => return Ok(()),
        _ => job.root.as_str(),
    };
    if let Some(levels) = depth(Path::new(root)) {
        return Err(BuilderQueueError::Kit(OverCeiling { root: root.into(), levels }.message()));
    }
    Ok(())
}
