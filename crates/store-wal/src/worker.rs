use crate::heal_oversized_wal;
use crate::resolve_wal_heal_bytes;
use crate::WalHealReport;
use crate::WalHealThread;
use std::path::Path;
use std::sync::LazyLock;
use std::thread;

impl WalHealThread {
    /// No worker and no report; readers do no WAL maintenance.
    pub fn idle() -> Self {
        Self { thread: None }
    }
    /// Wait for the worker; an idle worker or a worker panic has no report.
    pub fn join(mut self) -> Option<WalHealReport> {
        self.thread.take()?.join().ok()
    }
    /// Use the writer's measurement without another read. A failed spawn leaves the next open to retry.
    pub fn start(path: &Path, threshold: u64, wal_bytes: u64) -> Self {
        if wal_bytes <= threshold {
            return Self::idle();
        }
        let path = path.to_path_buf();
        Self {
            thread: thread::Builder::new()
                .name("wal-heal".into())
                .spawn(move || heal_oversized_wal(&path, threshold))
                .ok(),
        }
    }
}

/// WAL heal threshold, defaulting to 64 MiB, read once per process from `CCTING_WAL_HEAL_MB`.
/// Killed writers can leave arbitrarily large WALs behind. The default is well above a healthy open's WAL
/// (a clean last close deletes it), yet small enough to reclaim that leftover disk use promptly.
pub static WAL_HEAL_THRESHOLD_BYTES: LazyLock<u64> =
    LazyLock::new(|| resolve_wal_heal_bytes(std::env::var("CCTING_WAL_HEAL_MB").ok().as_deref()));
