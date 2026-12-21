use super::QueuedJob;

pub(super) fn coalesce_target<'a>(waiting: &'a [QueuedJob], job: &QueuedJob) -> Option<&'a QueuedJob> {
    if job.kind.is_maintenance() {
        return None;
    }
    waiting.iter().find(|other| {
        other.kind == job.kind && other.root == job.root && other.folder == job.folder
            && other.also_roots.iter().all(|root| job.also_roots.contains(root))
            && job.also_roots.iter().all(|root| other.also_roots.contains(root))
    })
}
