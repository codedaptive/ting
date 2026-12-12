use super::new_job_id::new_job_id;
use super::{BuildSize, BuilderQueue, BuilderQueueError, JobKind, QueuedJob};

impl BuilderQueue {
    pub fn enqueue_cold_build(
        &mut self,
        root: &str,
        folder: Option<&str>,
        size: BuildSize,
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        self.submit(QueuedJob {
            id: new_job_id(root),
            kind: JobKind::ColdBuild,
            root: root.to_string(),
            folder: folder.map(str::to_string),
            paths: Vec::new(),
            also_roots: Vec::new(),
            attempt: 0,
            not_before_ms: 0,
            size,
        })
    }
}
