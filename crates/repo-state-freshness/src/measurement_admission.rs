//! Serialize owner/join/reject decisions and sample deadlines only after releasing the registry lock.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::{MeasurementRegistry, RegistryState};
use super::measurement_root::measurement_root;
use super::measurement_stop::MeasurementStop;

pub(super) enum Admission {
    Unknown,
    Joined(Arc<MeasurementPending>),
    Owner {
        pending: Arc<MeasurementPending>,
        receive: Receiver<Answer>,
        start: Instant,
        wall: Instant,
    },
}

pub(super) fn measurement_admission(
    registry: &'static MeasurementRegistry,
    root: &Path,
    database: &Path,
    timeout: Duration,
    clock: &(dyn Fn() -> Instant + Sync),
    work: impl FnOnce(&SyncSender<Answer>, &MeasurementStop) -> Answer + Send + 'static,
) -> Admission {
    let Ok(root) = measurement_root(root) else {
        return Admission::Unknown;
    };
    let owner = {
        let mut state = lock_for_admission(registry);
        if state.ending {
            return Admission::Unknown;
        }
        if let Some((_, pending)) = state.pending.iter().find(|(key, _)| *key == root) {
            #[cfg(any(debug_assertions, feature = "test-support"))]
            pending
                .waiters
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return Admission::Joined(pending.clone());
        }
        admit_owner(&mut state, root, database, timeout, work)
    };
    // Caller clocks can block or re-enter another root, so sampling stays outside the registry lock.
    let wall = Instant::now();
    let start = clock();
    match owner {
        Some((pending, receive)) => Admission::Owner {
            pending,
            receive,
            start,
            wall,
        },
        None => Admission::Unknown,
    }
}

/// A blocking, poison-recovering acquire of `state`. It tries first because the `WouldBlock` branch is the one
/// observable point where a caller met a held lock, so tests can prove the caller waited for it; production
/// takes the same path.
fn lock_for_admission(registry: &MeasurementRegistry) -> MutexGuard<'_, RegistryState> {
    match registry.state.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => {
            #[cfg(any(debug_assertions, feature = "test-support"))]
            registry
                .contended
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            registry
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        }
    }
}

fn admit_owner(
    state: &mut RegistryState,
    root: PathBuf,
    database: &Path,
    timeout: Duration,
    work: impl FnOnce(&SyncSender<Answer>, &MeasurementStop) -> Answer + Send + 'static,
) -> Option<(Arc<MeasurementPending>, Receiver<Answer>)> {
    if timeout.is_zero() {
        return None;
    }
    while let Some(index) = state
        .live
        .iter()
        .position(|(_, handle)| handle.as_ref().is_some_and(|h| h.is_finished()))
    {
        if let Some(handle) = state.live.swap_remove(index).1 {
            let _ = handle.join();
        }
    }
    // Timed-out workers still occupy the fork's two slots until their native calls and final delivery exit.
    if state.live.len() >= 2 {
        return None;
    }
    let pending = Arc::new(MeasurementPending::new(database.to_path_buf()));
    let worker_pending = pending.clone();
    let (send, receive) = mpsc::sync_channel(0);
    let handle = std::thread::Builder::new()
        .name("index-freshness".into())
        .spawn(move || {
            let stop = &worker_pending.stop;
            if stop.requested() {
                return;
            }
            let answer = work(&send, stop);
            if !stop.requested() {
                let _ = send.send(answer);
            }
        })
        .ok()?;
    state.pending.push((root, pending.clone()));
    state.live.push((pending.clone(), Some(handle)));
    Some((pending, receive))
}
