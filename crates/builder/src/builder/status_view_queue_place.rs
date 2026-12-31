use std::path::Path;

use super::hold_key::HoldKey;
use super::status_view::StatusView;
use super::QueuePlace;
use crate::queue::{cold_builds_ahead, jobs_ahead, QueueStatus};
use crate::{read_writer_lock_in, JobKind, QueuedJob};
use ::host_lock::writer::WRITER_LOCK_FILE;

impl StatusView {
    pub(super) fn queue_place(&self, key: &HoldKey, overlay: bool, dir: &Path) -> Option<QueuePlace> {
        let queue = self.queue.classified(dir);
        let matches_key = |job: &QueuedJob| job.root == key.root && job.folder == key.folder;
        if overlay {
            let open = queue.waiting.iter().find(|job| job.kind == JobKind::Open && matches_key(job));
            if let Some(place) = open.and_then(|job| queued_place(&queue, &job.id)) {
                return Some(place);
            }
        }
        let build = queue
            .running
            .iter()
            .chain(&queue.waiting)
            .find(|job| job.kind == JobKind::ColdBuild && matches_key(job))?;
        let place = queued_place(&queue, &build.id);
        if !self.rebuild_jobs.contains(&build.id) {
            return Some(place.unwrap_or(QueuePlace::Running));
        }
        if !overlay || self.owed.contains(key) || place.is_none() {
            return Some(QueuePlace::NotQueued);
        }
        let writer = read_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
        if writer.is_some_and(|lock| lock.pid == std::process::id()) {
            return Some(QueuePlace::NotQueued);
        }
        place
    }
}

fn queued_place(queue: &QueueStatus, id: &str) -> Option<QueuePlace> {
    let all = jobs_ahead(&queue.waiting, &queue.running, &queue.runners, queue.layer_jobs, id)?;
    let cold_builds_ahead = cold_builds_ahead(&queue.waiting, &queue.runners, id).unwrap_or(0);
    Some(QueuePlace::Queued { jobs_ahead: all.saturating_sub(cold_builds_ahead), cold_builds_ahead })
}
