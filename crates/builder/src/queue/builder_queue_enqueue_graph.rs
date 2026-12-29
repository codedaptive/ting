use super::new_job_id::new_job_id;
use super::{BuilderQueue, BuilderQueueError, GraphTarget, JobKind, QueuedJob};

impl BuilderQueue {
    pub fn enqueue_graph(
        &mut self,
        target: &GraphTarget,
        root_from_nothing: bool,
        folder_root: &str,
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        if let Some(id) = self.graph_job(&target.key()) {
            if self.graph_branches(&id).contains(&target.branch) {
                return Ok(id);
            }
        }
        self.submit(QueuedJob {
            id: new_job_id(&target.dir),
            kind: if root_from_nothing { JobKind::BuildRootGraph } else { JobKind::PrepareGraph },
            root: target.dir.clone(),
            folder: Some(folder_root.to_owned()),
            paths: Vec::new(),
            attempt: 0,
            not_before_ms: 0,
            graph: Some(target.clone()),
        })
    }
}
