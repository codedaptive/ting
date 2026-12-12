use std::path::Path;

use super::coalesce_target::coalesce_target;
use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};
use ::shared::git::canonical_path;

impl BuilderQueue {

    pub fn enqueue_with_also_roots(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
        also_roots: &[String],
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        if let Some(shared) = coalesce_target(&self.waiting, kind, root, folder) {
            return Ok(shared.id.clone());
        }
        self.submit(QueuedJob {
            id: new_job_id(root),
            kind,
            root: root.to_string(),
            folder: folder.map(str::to_string),
            paths: paths.to_vec(),
            also_roots: also_roots
                .iter()
                .map(|other| canonical_path(Path::new(other)).to_string_lossy().into_owned())
                .collect(),
            attempt: 0,
            not_before_ms: 0,
            size: crate::BuildSize::Large,
        })
    }
}
