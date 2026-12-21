use std::path::Path;

use super::hold_key::HoldKey;
use super::status_view::StatusView;
use super::QueuePlace;
use crate::{JobKind, QueuedJob};

impl StatusView {
    pub(super) fn sync_place(&self, key: &HoldKey, dir: &Path) -> Option<QueuePlace> {
        let queue = self.queue.classified(dir);
        let matches_sync = |job: &QueuedJob| {
            job.root == key.root && job.folder == key.folder
                && matches!(job.kind, JobKind::Sync | JobKind::CatchUp | JobKind::WatchSync)
        };
        if queue.running.iter().any(matches_sync) {
            return Some(QueuePlace::Running);
        }
        let job = queue.waiting.iter().find(|job| matches_sync(job))?;
        Some(QueuePlace::Queued {
            jobs_ahead: crate::queue::jobs_ahead(&queue.waiting, &queue.runners, &job.id).unwrap_or(0),
            cold_builds_ahead: 0,
        })
    }
}
