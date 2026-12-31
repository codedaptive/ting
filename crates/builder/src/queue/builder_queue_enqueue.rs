use super::coalesce_target::coalesce_target;
use super::merged_paths::merged_paths;
use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};

impl BuilderQueue {
    pub fn enqueue(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        let job = QueuedJob {
            id: new_job_id(root),
            kind,
            root: root.to_string(),
            folder: folder.map(str::to_string),
            paths: paths.to_vec(),
            attempt: 0,
            not_before_ms: 0,
            graph: None,
        };
        if let Some(shared) = coalesce_target(&self.waiting, &job) {
            if kind != JobKind::WatchSync || merged_paths(&shared.paths, paths).is_none() {
                return Ok(shared.id.clone());
            }
        }
        self.submit(job)
    }
}
