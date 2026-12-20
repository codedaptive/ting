use std::collections::HashSet;

use persistence_kit::TypedValue;

use super::JOB_STARTS;
use super::pick_next::pick_next;
use super::{BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {
    pub(crate) fn lease_checked(
        &mut self,
        runner: &Runner,
        blocked: &HashSet<(String, Option<String>)>,
    ) -> Option<QueuedJob> {
        if self.closed || self.running.iter().any(|job| &self.runners[&job.id] == runner) {
            return None;
        }
        let index = pick_next(
            &self.waiting, &self.running, &self.runners, runner, self.clock.now_ms(),
            |job| self.bases.get(&job.id).is_some_and(|base| blocked.contains(&(base.clone(), job.folder.clone()))),
        )?;
        let job = self.waiting.remove(index);
        if self.asked.remove(&job.id) {
            self.persist_asked(&job.id);
        }
        if let Ok(started_ms) = i64::try_from(self.clock.now_ms()) {
            let _ = self.starts.upsert(
                JOB_STARTS,
                [
                    ("id".into(), TypedValue::Text(job.id.clone())),
                    ("root".into(), TypedValue::Text(job.root.clone())),
                    ("started_ms".into(), TypedValue::Int(started_ms)),
                ].into(),
                &["id".into()],
            );
        }
        self.running.push(job.clone());
        Some(job)
    }
}
