use crate::merge::now_iso;
use crate::paths::{create_private_dir, record_path, registry_dir};
use ccsrv_lock::lockfile::{create_lock_file, is_process_alive, remove_lock_if_unchanged, snapshot_lock};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

/// The first pause on a held lock; `next_pause` doubles it from here.
const FIRST_PAUSE: Duration = Duration::from_millis(1);

/// One caller per process between taking a record lock and releasing it. The fork runs registry calls on one
/// thread (project-registry.ts:191-194); the builder serves each request on its own thread, and two threads of one
/// process would each read the other's live lock as this pid's leftover and both enter. Held, a lock file naming
/// this pid can only be a leftover, which is what `is_stale_record_lock` assumes.
static IN_PROCESS: Mutex<()> = Mutex::new(());

/// Runs `f` holding `canonical_root`'s record lock, `<record>.json.lock`, so two processes changing one root never
/// lose each other's bit or nonce. The lock is created in one step already complete (`create_lock_file`), its body
/// `<pid>\n<ISO 8601 time of the create>`. A lock judged stale (`is_stale_record_lock`, from one snapshot and the
/// file's mtime age) is removed only while it is still that very file (`remove_lock_if_unchanged`), and a lock
/// gone by the time it is looked at is tried again at once. Otherwise the thread sleeps with growing pauses until
/// `wait` has passed since the first attempt, then fails naming the lock. The lock is removed afterwards only if it
/// still holds this call's body. The whole call runs under a process-wide guard (`IN_PROCESS`), so callers in one
/// process take turns; the time spent waiting for the guard is not counted against `wait`. If `f` panics the lock
/// file stays, holding this pid: the next call in this process judges it stale and takes it over, while another
/// process sees a live pid, waits out `wait`, then fails. The guard itself is recovered from the panic.
pub fn with_record_lock<T>(
    state_dir: &Path,
    canonical_root: &str,
    wait: Duration,
    f: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    let _turn = IN_PROCESS.lock().unwrap_or_else(PoisonError::into_inner);
    create_private_dir(&registry_dir(state_dir))?;
    let mut name = record_path(state_dir, canonical_root).into_os_string();
    name.push(".lock");
    let lock = PathBuf::from(name);
    let deadline = Instant::now() + wait;
    let mut pause = FIRST_PAUSE;
    let body = loop {
        let body = format!("{}\n{}", std::process::id(), now_iso());
        if create_lock_file(&lock, &body)? {
            break body;
        }
        clear_if_stale(&lock);
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::other(format!(
                "The project registry record of {canonical_root} is locked by another process ({})",
                lock.display()
            )));
        }
        if !lock.exists() {
            continue;
        }
        std::thread::sleep(pause.min(left));
        pause = next_pause(pause);
    };
    let result = f();
    if snapshot_lock(&lock).ok().flatten().is_some_and(|now| now.raw == body) {
        let _ = std::fs::remove_file(&lock);
    }
    result
}

/// Removes `lock` when it is stale. An unreadable lock counts as held, and one whose mtime cannot be read is not
/// judged (the next create attempt decides). The fork reads the mtime only for a lock with no parseable pid.
fn clear_if_stale(lock: &Path) {
    let Ok(Some(snap)) = snapshot_lock(lock) else {
        return;
    };
    let Ok(modified) = std::fs::metadata(lock).and_then(|m| m.modified()) else {
        return;
    };
    let age = SystemTime::now().duration_since(modified).unwrap_or_default();
    if is_stale_record_lock(&snap.raw, age, std::process::id(), &is_process_alive) {
        remove_lock_if_unchanged(lock, &snap);
    }
}

/// Age past which a lock with no parseable pid may be taken over. On filesystems without hard links the lock is
/// empty between its exclusive create and its write; 10 s allows for that write before calling it abandoned.
const STALE_WITHOUT_PID: Duration = Duration::from_secs(10);

/// Whether a record lock reading `raw`, last written `age` ago, may be taken over. A parseable pid on the first
/// line (digits only, above 0, a u32) is judged without the age: `own_pid` or a pid `alive` says is gone is stale,
/// another live pid never is. `with_record_lock` lets one caller per process hold or take a record lock at a time,
/// so a lock naming this process's own pid, seen by that caller, is a leftover from a failed release. Without a parseable pid, the lock is stale once older than 10 s.
pub fn is_stale_record_lock(raw: &str, age: Duration, own_pid: u32, alive: &dyn Fn(u32) -> bool) -> bool {
    let first = raw.split('\n').next().unwrap_or_default();
    let pid = first.bytes().all(|b| b.is_ascii_digit()).then(|| first.parse::<u32>().ok()).flatten().filter(|&p| p > 0);
    match pid {
        Some(pid) => pid == own_pid || !alive(pid),
        None => age > STALE_WITHOUT_PID,
    }
}

/// The longest pause: a long wait looks ten times a second.
const LONGEST_PAUSE: Duration = Duration::from_millis(100);

/// The pause after `pause`: doubled, capped at 100 ms, so a lock freed after a short hold is taken within
/// milliseconds.
pub fn next_pause(pause: Duration) -> Duration {
    (pause * 2).min(LONGEST_PAUSE)
}

/// How long registering, pinning, unpinning or unregistering a root waits for the record lock: a live holder can be
/// descheduled for seconds under load, and teardown holds the lock across a git call bounded at 5 s and a recursive
/// index deletion (fork :137-150). The fork waits 2 s (`RECORD_LOCK_WAIT_MS`); this port waits longer for that reason.
pub(crate) const LOCK_WAIT: Duration = Duration::from_secs(30);
