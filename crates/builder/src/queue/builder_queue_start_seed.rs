use super::{BuilderQueue, JobKind, QueuedJob};

impl BuilderQueue {
    pub(crate) fn start_seed(&mut self, id: &str, source: &str) -> Option<QueuedJob> {
        if !self.hold_also_root(id, source) {
            return None;
        }
        mark_seed(&mut self.running, id)
    }
}

pub(super) fn mark_seed(running: &mut [QueuedJob], id: &str) -> Option<QueuedJob> {
    let job = running.iter_mut().find(|job| job.id == id)?;
    job.kind = JobKind::Seed;
    Some(job.clone())
}
