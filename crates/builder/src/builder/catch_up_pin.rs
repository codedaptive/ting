use std::path::Path;

use super::settled_pin::settled_pin;
use crate::registry::{project_layer_of, ProjectKind};
use crate::QueuedJob;

pub(super) fn catch_up_pin(state_dir: &Path, job: &QueuedJob) -> Option<u64> {
    let layer = project_layer_of(state_dir, Path::new(&job.root))?;
    if layer.kind != ProjectKind::Overlay {
        return None;
    }
    settled_pin(state_dir, Path::new(&layer.base), job.folder.as_deref())
}
