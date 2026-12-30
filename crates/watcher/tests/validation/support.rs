//! Throwaway folders and a started watcher for the watcher's validation tests. `temp_tree`, `write` and `watch`
//! mirror the same helpers in crates/ccting/tests/sync/support.rs.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Once;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::watcher::ChangeSet;
use ::watcher::FileWatcher;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
static GIT_ENV: Once = Once::new();

/// Hang guard for real file events under machine load, not a delivery or sync bound under test. A loaded
/// FSEvents service can deliver nothing for over a minute; waits return as soon as their event arrives.
pub const FILE_EVENT_HANG_GUARD: Duration = Duration::from_secs(600);

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
    _dir: TempDir,
}

/// A fresh empty folder, canonical (macOS temp folders sit behind a symlink, and the watcher reports real paths).
/// Also points git at the null device once per process: an empty global config without a scratch file to own.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let dir = TempDir::new(&format!("sync-{name}"));
    TempTree { root: dir.path.clone(), _dir: dir }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// A watcher on `root` with `debounce`, the policy fixed to "on" whatever the machine's environment says, and its
/// change sets delivered on the returned channel.
pub fn watch(root: &Path, debounce: Duration) -> (FileWatcher, Receiver<ChangeSet>) {
    let (send, sets) = mpsc::channel();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let options = WatchOptions { debounce, probe, ..WatchOptions::default() };
    let watcher = FileWatcher::start(root, options, move |set| {
        let _ = send.send(set);
    })
    .unwrap();
    (watcher, sets)
}

/// The paths a change set asks to read again (`added` and `changed`), sorted. macOS's create flag is only a hint
/// (see `ChangeSet`), so live tests check this union rather than which list a path landed in.
pub fn read_again(set: &ChangeSet) -> Vec<String> {
    let mut paths: Vec<String> = set.added.iter().chain(&set.changed).cloned().collect();
    paths.sort();
    paths
}

/// The cap on each of `first_named_with_probes`'s two retries, counted separately: re-applies of the test's step
/// after `SILENCE_WAIT` with no change set, and probe files after nameless rescans. Each is a fresh write the OS must
/// report, so a fourth nameless rescan in a row, after three probes, is a watcher that never names, not one dropped
/// burst.
const MAX_PROBES: usize = 3;

/// How long `next_reapplying` waits before it applies the test's step again: a re-apply cadence, not a delivery
/// bound. A change set that arrives later still counts; only the hang guard, or a closed channel, ends the asserted
/// wait.
const SILENCE_WAIT: Duration = Duration::from_secs(5);

/// The failure message when no change set arrives: the hang guard expired, or the watcher's channel closed.
const NO_SET: &str = "a change set before the file-event hang guard expires";

/// The next change set, waited on (never slept for) under `FILE_EVENT_HANG_GUARD`, not a delivery bound.
pub fn next(sets: &Receiver<ChangeSet>) -> ChangeSet {
    sets.recv_timeout(FILE_EVENT_HANG_GUARD).expect(NO_SET)
}

/// The next change set. While `*reapplied` is under `MAX_PROBES`, each `SILENCE_WAIT` that delivers none calls
/// `reapply` and adds one to `*reapplied`; past that cap it waits as `next` does, under the hang guard.
pub fn next_reapplying(sets: &Receiver<ChangeSet>, reapplied: &mut usize, reapply: impl Fn()) -> ChangeSet {
    while *reapplied < MAX_PROBES {
        match sets.recv_timeout(SILENCE_WAIT) {
            Ok(set) => return set,
            Err(RecvTimeoutError::Timeout) => {
                reapply();
                *reapplied += 1;
                eprintln!("reapply {reapplied}: no change set within {SILENCE_WAIT:?}; the step was applied again");
            }
            Err(RecvTimeoutError::Disconnected) => panic!("{NO_SET}"),
        }
    }
    next(sets)
}

/// The first change set that names a path (in `added`, `changed` or `removed`), with the probe files written while
/// waiting for it. Each wait is `next_reapplying`'s with one re-apply count for the whole call: silence calls
/// `reapply`, the test's own step again, at most `MAX_PROBES` times, and re-applies are not listed as probes because
/// they touch only the test's own paths. A set that names nothing must be a full rescan: FSEvents
/// coalesces or drops its history under load (notify reports MustScanSubDirs as a rescan of the folder), the
/// watcher sets `full_rescan` (crates/watcher/src/watcher/watch_state_handle_event.rs:44-48) and names nothing for a
/// known folder (watch_state_handle_path.rs:28-32), and the dropped file's own event never comes: `ChangeSet`'s
/// "the OS dropped events" (change_set.rs:13-15). After each such set this writes a new file `src/probe{n}.rs` under
/// the watched subfolder and waits again, at most `MAX_PROBES` times: a watcher that answers every probe with a
/// nameless rescan fails at that cap, and one that stays silent past the re-applies fails at the hang guard.
pub fn first_named_with_probes(
    sets: &Receiver<ChangeSet>,
    root: &Path,
    reapply: impl Fn(),
) -> (ChangeSet, Vec<String>) {
    let mut probes = Vec::new();
    let mut reapplied = 0;
    loop {
        let set = next_reapplying(sets, &mut reapplied, &reapply);
        if !(set.added.is_empty() && set.changed.is_empty() && set.removed.is_empty()) {
            return (set, probes);
        }
        assert!(set.full_rescan, "a set that names nothing must be a full rescan: {set:?}");
        assert!(probes.len() < MAX_PROBES, "no path named after {MAX_PROBES} probes, only rescans: {set:?}");
        let probe = format!("src/probe{}.rs", probes.len());
        write(root, &probe, "fn p() {}");
        eprintln!("outcome: the OS dropped events; rescan-only set, probe {probe} written: {set:?}");
        probes.push(probe);
    }
}

/// Checks a set from `first_named_with_probes`. With no probes the test's own event was named, so the set reads
/// again exactly `read` and removes exactly `removed`. With probes the OS dropped that event, so every path named
/// must be one of the test's paths or a probe; probes are new files, read again and never removed.
pub fn assert_named(set: &ChangeSet, probes: &[String], read: &[&str], removed: &[&str]) {
    if probes.is_empty() {
        eprintln!("outcome: the test's own paths were named, full_rescan {}: {set:?}", set.full_rescan);
        assert_eq!(read_again(set), read, "{set:?}");
        assert_eq!(set.removed, removed, "{set:?}");
        return;
    }
    eprintln!("outcome: named after {} probe(s), full_rescan {}: {set:?}", probes.len(), set.full_rescan);
    for path in read_again(set) {
        let known = read.contains(&path.as_str()) || probes.contains(&path);
        assert!(known, "{path} is neither the test's nor a probe: {set:?}");
    }
    for path in &set.removed {
        assert!(removed.contains(&path.as_str()), "{path} is not an expected removal: {set:?}");
    }
}
