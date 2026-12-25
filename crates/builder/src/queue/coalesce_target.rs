use super::QueuedJob;

pub(super) fn coalesce_target<'a>(waiting: &'a [QueuedJob], job: &QueuedJob) -> Option<&'a QueuedJob> {
    waiting.iter().find(|other| match (&other.graph, &job.graph) {
        (Some(theirs), Some(ours)) => theirs.key() == ours.key(),
        (None, None) => {
            other.kind == job.kind && other.root == job.root && other.folder == job.folder
                && other.also_roots.iter().all(|root| job.also_roots.contains(root))
                && job.also_roots.iter().all(|root| other.also_roots.contains(root))
        }
        _ => false,
    })
}
