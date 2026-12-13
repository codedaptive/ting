use crate::error::BuilderQueueError;
use crate::identity::new_job_id;
use crate::storage::builder_stream;
use queuekit::{wall_now_secs, DrainLease};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{mpsc, Arc, LazyLock, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// Keeps a queue registered until its heartbeat thread has released the Kit lease and stopped.
pub(crate) struct BuilderLease {
    pub(crate) key: PathBuf,
    pub(crate) held: &'static Mutex<HashSet<PathBuf>>,
    pub(crate) stop: Option<Sender<()>>,
    pub(crate) thread: Option<JoinHandle<()>>,
}

// One third of the TTL, matching the Kit's own 5 s heartbeat / 15 s TTL ratio.
const BUILDER_LEASE_HEARTBEAT: Duration = Duration::from_secs(1);

impl BuilderLease {
    /// Take the drain lease only if neither this process nor a fresh foreign lease holds the queue.
    /// `queue_file` must already exist; its canonical path identifies aliases of the same queue.
    pub(crate) fn take(queue_file: &Path) -> Result<Option<BuilderLease>, BuilderQueueError> {
        static HELD: LazyLock<Mutex<HashSet<std::path::PathBuf>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
        let key = queue_file.canonicalize().map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        if !HELD.lock().unwrap_or_else(|err| err.into_inner()).insert(key.clone()) {
            return Ok(None);
        }
        // The guard also removes the registration on every error after insertion.
        let mut guard = BuilderLease { key, held: &HELD, stop: None, thread: None };
        let lease = Arc::new(DrainLease::with_ttl(
            guard.key.parent().ok_or_else(|| BuilderQueueError::InvalidPath { path: queue_file.to_path_buf() })?,
            &builder_stream().0,
            format!("pid-{}-{}", std::process::id(), new_job_id("")),
            BUILDER_LEASE_TTL.as_secs_f64(),
        ));
        if !lease.try_acquire(wall_now_secs()) {
            return Ok(None);
        }
        let (stop, receive_stop) = mpsc::channel();
        let heartbeat_lease = lease.clone();
        match std::thread::Builder::new().name("builder-lease".into()).spawn(move || {
            while matches!(receive_stop.recv_timeout(BUILDER_LEASE_HEARTBEAT), Err(mpsc::RecvTimeoutError::Timeout)) {
                heartbeat_lease.heartbeat(wall_now_secs());
            }
            heartbeat_lease.release();
        }) {
            Ok(thread) => {
                guard.stop = Some(stop);
                guard.thread = Some(thread);
                Ok(Some(guard))
            }
            Err(err) => {
                lease.release();
                Err(BuilderQueueError::Kit(err.to_string()))
            }
        }
    }
}

impl Drop for BuilderLease {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.held.lock().unwrap_or_else(|err| err.into_inner()).remove(&self.key);
    }
}

/// A 3 s crash-recovery window allows a dead builder's lease to age within the client's worst-case 5 s restart
/// backoff, supporting the fork's 8 s up wait. `builder.pid` serializes cooperating builder processes even if a live
/// builder's lease lapses; the in-process guard refuses another local open. Callers outside `run_builder` must hold
/// `builder.pid`.
pub const BUILDER_LEASE_TTL: Duration = Duration::from_secs(3);
