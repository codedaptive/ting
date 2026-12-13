use crate::error::BuilderQueueError;
use crate::identity::new_job_id;
use crate::job::{JobKind, QueuedJob};
use crate::queue::BuilderQueue;
use shared_paths::canonical_path;
use std::path::Path;

impl BuilderQueue {
    /// Queue a `kind` job on `root` and its index folder `folder` (`None`: the default folder; `paths`: what a
    /// `WatchSync` syncs, relative to `root`; empty otherwise) and return the id of the job that will do it:
    /// `enqueue_with_also_roots` with no other roots, so it shares a waiting `Sync` of the same root and folder,
    /// writes every other job into the queue file, can return a `Kit` error after the write, and returns
    /// `Stopping` on a closed queue.
    pub fn enqueue(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
    ) -> Result<String, BuilderQueueError> {
        self.enqueue_with_also_roots(kind, root, folder, paths, &[])
    }
}

impl BuilderQueue {
    /// Queue a `kind` job on `root` and its index folder `folder` (`None`: the default folder; `paths`: what a
    /// `WatchSync` syncs, relative to `root`; empty otherwise) that also reads `also_roots`, kept canonical so a
    /// release finds it however a root is spelled later; return the id of the job that will do it. A `Sync` of a
    /// root and folder that already have one waiting returns that job's id and writes nothing (the fork's
    /// coalescing, keyed by root and folder); every other call writes a job into the queue file, where it waits
    /// until it is leased or a later builder runs it. A `Kit` error can come after the write
    /// (`submit`): the job then runs anyway, so enqueuing again on an error can queue it twice. A closed queue
    /// returns `Stopping` without coalescing or writing (4fdda779 queue.ts:100).
    pub fn enqueue_with_also_roots(
        &mut self,
        kind: JobKind,
        root: &str,
        folder: Option<&str>,
        paths: &[String],
        also_roots: &[String],
    ) -> Result<String, BuilderQueueError> {
        if self.closed {
            return Err(BuilderQueueError::Stopping);
        }
        if let Some(shared) = coalesce_target(&self.waiting, kind, root, folder) {
            return Ok(shared.id.clone());
        }
        self.submit(QueuedJob {
            id: new_job_id(root),
            kind,
            root: root.to_string(),
            folder: folder.map(str::to_string),
            paths: paths.to_vec(),
            also_roots: also_roots
                .iter()
                .map(|other| canonical_path(Path::new(other)).to_string_lossy().into_owned())
                .collect(),
            attempt: 0,
            not_before_ms: 0,
        })
    }
}

impl BuilderQueue {
    /// Write `job` under the next stamp (`write`), then claim it into the waiting list (`intake`), returning its id.
    /// Written before it is claimed, a job is in the file before any caller is told its id. An error from the claim
    /// comes after the write: the job stays in the file, flagged unclaimed, and the next lease (or submit, or the
    /// next builder to open the file) claims it and runs it, so a caller that enqueues again on that error can queue
    /// it twice.
    pub(crate) fn submit(&mut self, job: QueuedJob) -> Result<String, BuilderQueueError> {
        let id = self.write(job)?;
        self.intake()?;
        Ok(id)
    }
}

/// The waiting `Sync` of `root` under `folder` a new `Sync` of the same root and folder joins instead of queuing a
/// second, as the fork's `sync:<root>` coalesce key does, with the index folder added to the key (SPEC rule 39): a
/// sync of the root under another folder syncs another index, so it waits as its own job. Only waiting jobs are
/// shared: a running sync may already have read past the change the caller wants seen, so a sync asked for while
/// one runs waits as its own job. Other kinds never coalesce (a watch sync carries its own paths, a catch-up its
/// own retry count).
pub(crate) fn coalesce_target<'a>(
    waiting: &'a [QueuedJob],
    kind: JobKind,
    root: &str,
    folder: Option<&str>,
) -> Option<&'a QueuedJob> {
    if kind != JobKind::Sync {
        return None;
    }
    waiting.iter().find(|job| job.kind == JobKind::Sync && job.root == root && job.folder.as_deref() == folder)
}
