use queuekit::{ObservationStatus, QueueBackend};

use super::builder_stream::builder_stream;
use super::coalesce_target::coalesce_target;
use super::graph_runner::graph_runner;
use super::merged_paths::merged_paths;
use super::queued_job_from_kit::queued_job_from_kit;
use super::{BuilderQueue, BuilderQueueError, JobKind, QueuedJob};

impl BuilderQueue {
    pub(super) fn intake(&mut self) -> Result<(), BuilderQueueError> {
        #[cfg(test)]
        if self.unclaimed && self.fail_submit_at == Some(self.submits) {
            self.fail_submit_at = None;
            return Err(BuilderQueueError::Kit("injected submit failure".into()));
        }
        let claimed = self.kit_call(|backend| backend.drain_available_for_stream(&builder_stream(), usize::MAX))?;
        for (row, _session) in claimed {
            let stamp = (row.submitted_at.physical_time, row.submitted_at.logical_count);
            self.last_stamp = self.last_stamp.max(stamp);
            match queued_job_from_kit(&row) {
                None => self.retire(&row.id.0, ObservationStatus::Blocked)?,
                Some(job) => self.claim_job(job, stamp)?,
            }
        }
        self.unclaimed = false;
        self.order_asked();
        Ok(())
    }

    fn claim_job(&mut self, job: QueuedJob, stamp: (i64, i32)) -> Result<(), BuilderQueueError> {
        let target = coalesce_target(&self.waiting, &job)
            .or_else(|| job.graph.as_ref().and_then(|_| coalesce_target(&self.running, &job)));
        let Some(target) = target else {
            self.queued_at.insert(job.id.clone(), stamp);
            if let Some(graph) = &job.graph {
                self.runners.insert(job.id.clone(), graph_runner(graph));
            }
            self.waiting.push(job);
            return Ok(());
        };
        let id = target.id.clone();
        self.absorbed_by.insert(job.id.clone(), id.clone());
        if let Some(graph) = &job.graph {
            self.joined_branches.entry(id.clone()).or_default().push(graph.branch.clone());
            self.joined.entry(id).or_default().push(job.id);
            return Ok(());
        }
        if let Some(waiting) = self.waiting.iter_mut().find(|item| item.id == id) {
            waiting.not_before_ms = waiting.not_before_ms.max(job.not_before_ms);
            waiting.attempt = waiting.attempt.max(job.attempt);
            if job.kind == JobKind::WatchSync {
                if let Some(paths) = merged_paths(&waiting.paths, &job.paths) {
                    waiting.paths = paths;
                    self.joined.entry(id).or_default().push(job.id);
                    return Ok(());
                }
            }
        }
        self.retire(&job.id, ObservationStatus::Done)
    }
}
