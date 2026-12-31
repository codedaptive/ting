// codechi:test rit
use super::synced_fresh_wait::synced_fresh_wait;
use super::FreshWait;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct BoundSync {
    clock: Arc<AtomicU64>,
    calls: Mutex<Vec<(PathBuf, Duration)>>,
}

impl FreshSync for BoundSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        panic!("sync_now must not be called")
    }

    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        self.calls.lock().unwrap().push((root.to_path_buf(), within));
        self.clock.fetch_add(u64::try_from(within.as_millis()).unwrap(), Ordering::SeqCst);
        Err(FreshSyncError::Failed("the index builder did not answer within 1000 ms".into()))
    }
}

struct RetryingSync {
    withins: Mutex<Vec<Duration>>,
}

impl FreshSync for RetryingSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        panic!("sync_now must not be called")
    }

    fn sync_within(&self, _: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        let mut withins = self.withins.lock().unwrap();
        withins.push(within);
        if withins.len() == 1 {
            Err(FreshSyncError::LockContended("held".into()))
        } else {
            Ok(1)
        }
    }
}

#[test]
fn zut_sync_within_that_answers_at_the_bound_ends_timed_out() {
    let clock = Arc::new(AtomicU64::new(100));
    let sync = BoundSync { clock: Arc::clone(&clock), calls: Mutex::new(Vec::new()) };
    let result = synced_fresh_wait(
        Path::new("/fake/root"),
        &mut || Some(2),
        Some(&sync),
        1000,
        30,
        &|| clock.load(Ordering::SeqCst),
        &mut |_| panic!("sleep must not be called"),
    );

    assert_eq!(result, FreshWait { pending: Some(2), waited_ms: 1000, timed_out: true, sync_error: None });
    assert_eq!(*sync.calls.lock().unwrap(), vec![(PathBuf::from("/fake/root"), Duration::from_millis(1000))]);
}

#[test]
fn zut_sync_within_gets_the_time_left_each_round() {
    let clock = Cell::new(0);
    let sync = RetryingSync { withins: Mutex::new(Vec::new()) };
    let result = synced_fresh_wait(
        Path::new("/fake/root"),
        &mut || if sync.withins.lock().unwrap().len() < 2 { Some(2) } else { Some(0) },
        Some(&sync),
        100,
        30,
        &|| clock.get(),
        &mut |ms| clock.set(clock.get() + ms),
    );

    assert_eq!(*sync.withins.lock().unwrap(), vec![Duration::from_millis(100), Duration::from_millis(70)]);
    assert_eq!(result, FreshWait { pending: Some(0), waited_ms: 30, timed_out: false, sync_error: None });
}

#[test]
fn zut_no_handle_only_measures() {
    let clock = Cell::new(0);
    let result = synced_fresh_wait(
        Path::new("/fake/root"),
        &mut || Some(3),
        None,
        100,
        30,
        &|| clock.get(),
        &mut |_| panic!("sleep must not be called"),
    );

    assert_eq!(result, FreshWait {
        pending: Some(3),
        waited_ms: 0,
        timed_out: false,
        sync_error: Some("this session holds the index read-only".into()),
    });
}
