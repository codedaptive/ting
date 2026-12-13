//! Drive the same notifications and deadlines as the worker, with an injected OS watch.

mod delivery;
mod folders;
mod failures;
mod locks;
mod scope;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use notify::{Event, EventKind, RecursiveMode, WatcherKind};
use notify::event::{ModifyKind, CreateKind};
use shared::test_support::TempDir;
use watcher_events::{WatchState, SharedStatus, WatchStartError};
use watcher_bursts::ChangeSet;
use watcher_policy::WatchOptions;

const MS: fn(u64) -> Duration = Duration::from_millis;
type Emitted = Arc<Mutex<Vec<ChangeSet>>>;

fn start(root: &Path, options: WatchOptions, recursive: bool, cap: usize) -> (WatchState, Emitted, Arc<SharedStatus>) {
    let emitted: Emitted = Arc::default();
    let sink = emitted.clone();
    let shared = Arc::new(SharedStatus::default());
    let state = WatchState::new(root, &options, Box::new(move |set| sink.lock().unwrap().push(set)),
        shared.clone(), recursive, cap);
    (state, emitted, shared)
}

fn state_for(root: &Path, debounce: Duration) -> (WatchState, Emitted) {
    let (state, emitted, _) = start(root, WatchOptions { debounce, ..Default::default() }, false, 100);
    (state, emitted)
}

fn change(state: &mut WatchState, root: &Path, rel: &str, created: bool, now: Instant) {
    let kind = if created { EventKind::Create(CreateKind::File) } else { EventKind::Modify(ModifyKind::Any) };
    state.handle_event(event(kind, &[root.join(rel)]), now);
}

/// An event of `kind` on `paths`.
fn event(kind: EventKind, paths: &[PathBuf]) -> notify::Result<Event> {
    Ok(Event { kind, paths: paths.to_vec(), attrs: Default::default() })
}

/// An I/O error with OS code `code`, as `notify` reports a failed watch.
fn os_error(code: i32) -> notify::Error {
    notify::Error::io(std::io::Error::from_raw_os_error(code))
}

/// A fake OS watch: records what it watches and unwatches, and fails a watch with `fail(path)` when that says so.
struct FakeWatcher {
    log: Arc<Mutex<Vec<String>>>,
    fail: Box<dyn Fn(&Path) -> Option<notify::Error> + Send>,
}

fn fake_watcher(fail: impl Fn(&Path) -> Option<notify::Error> + Send + 'static) -> (Box<FakeWatcher>, Arc<Mutex<Vec<String>>>) {
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    (Box::new(FakeWatcher { log: log.clone(), fail: Box::new(fail) }), log)
}

impl notify::Watcher for FakeWatcher {
    fn new<F: notify::EventHandler>(_: F, _: notify::Config) -> notify::Result<Self> {
        Ok(FakeWatcher { log: Arc::default(), fail: Box::new(|_| None) })
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        if let Some(error) = (self.fail)(path) {
            return Err(error);
        }
        self.log.lock().unwrap().push(format!("watch {} {mode:?}", path.display()));
        Ok(())
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.log.lock().unwrap().push(format!("unwatch {}", path.display()));
        Ok(())
    }

    fn kind() -> WatcherKind {
        WatcherKind::NullWatcher
    }
}
