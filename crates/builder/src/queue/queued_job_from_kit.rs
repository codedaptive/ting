//! `queued_job_from_kit`: a QueueKit job read back as a builder job.

use queuekit::Job;

use super::QueuedJob;

/// The builder job `job`'s payload holds, with the Kit's id; None when the payload is not one (a row some other
/// writer put in the file, or one a later Ting wrote with a kind this one does not know).
pub(super) fn queued_job_from_kit(job: &Job) -> Option<QueuedJob> {
    let mut queued: QueuedJob = serde_json::from_slice(&job.payload).ok()?;
    queued.id = job.id.0.clone();
    Some(queued)
}
