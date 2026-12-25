use super::{BuilderQueue, QueueStatus, QueuedJob};

impl BuilderQueue {
    pub(crate) fn status(&self) -> QueueStatus {
        QueueStatus {
            layer_jobs: self.layer_jobs,
            running: self.running.iter().map(light_job).collect(),
            waiting: self.waiting.iter().map(light_job).collect(),
            runners: self.runners.clone(),
            pending: self.pending_classification(),
            asked: self.asked.clone(),
            bases: self.bases.clone(),
            graph_needs: self.graph_needs.clone(),
            queued_at: self.queued_at.clone(),
        }
    }
}

fn light_job(job: &QueuedJob) -> QueuedJob {
    QueuedJob {
        id: job.id.clone(),
        kind: job.kind,
        root: job.root.clone(),
        folder: job.folder.clone(),
        paths: Vec::new(),
        also_roots: Vec::new(),
        attempt: job.attempt,
        not_before_ms: job.not_before_ms,
        graph: job.graph.clone(),
    }
}
