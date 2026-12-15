use crate::options::BuilderClientOptions;
use crate::restart::supervise;
use crate::spawn_builder::spawn_builder;
use crate::state::ClientShared;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;
use watch_sync_errors::WatchSyncError;

/// The only thing the server uses to cause an index write. `start` runs the builder (`<PROGRAM_NAME> builder`, which
/// calls `run_builder`) as a child and keeps it running: a builder that exits for any reason but `stop` is started
/// again after a backoff, and every root this client still holds, or was told is being built, is asked for again so the
/// new builder holds it as the old one did. A request while the builder is down waits for the next one (at most the
/// up wait) and then answers as if it had failed: `ensure` answers `none`, `caught_up` and `release` return, and
/// `sync`, `sync_paths` and `clean_up_queue` fail. The builder exits once its stdin closes (this client stopped or
/// this process gone), after its running job gets the builder's exit grace.
pub struct BuilderClient {
    pub(crate) shared: Arc<ClientShared>,
    /// The restart thread, joined by `stop`.
    pub(crate) supervisor: Mutex<Option<JoinHandle<()>>>,
}

impl BuilderClient {
    /// Starts the builder child now and the thread that restarts it until `stop`. Never fails: a builder that cannot
    /// be started is logged and tried again after the backoff, and requests meanwhile answer as failed.
    pub fn start(options: BuilderClientOptions) -> BuilderClient {
        let shared = Arc::new(ClientShared::new(options));
        spawn_builder(&shared, &mut shared.lock());
        let supervising = shared.clone();
        let supervisor =
            std::thread::Builder::new().name("tessera-builder-supervisor".into()).spawn(move || supervise(supervising));
        let supervisor = match supervisor {
            Ok(handle) => Some(handle),
            Err(e) => {
                shared.log(&format!("could not start the index builder's restart thread: {e}"));
                None
            }
        };
        BuilderClient { shared, supervisor: Mutex::new(supervisor) }
    }
}

impl BuilderClient {
    /// The fork's `stop`: nothing restarts any more and the builder's stdin is closed. The client waits up to the
    /// stop wait for the child, then joins its supervisor; a child still running is left to exit on its own. Pending
    /// requests without an answer fail with "the index builder was stopped", and later ones fail at once. Idempotent.
    pub fn stop(&self) {
        let shared = &self.shared;
        let mut state = shared.lock();
        state.stopping = true;
        state.restart_at = None;
        let stdin = state.child.as_mut().and_then(|child| child.stdin.take());
        drop(stdin);
        shared.notify();
        let deadline = Instant::now() + shared.options.timings.stop_wait;
        while state.child.is_some() {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            state = shared.wait(state, deadline - now);
        }
        for answer in state.pending.values_mut().filter(|answer| answer.is_none()) {
            *answer = Some(Err(WatchSyncError::Failed("the index builder was stopped".into())));
        }
        drop(state);
        shared.notify();
        let supervisor = self.supervisor.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(handle) = supervisor {
            let _ = handle.join();
        }
    }
}

impl Drop for BuilderClient {
    /// `stop`: the builder's stdin closes and it exits after its grace; nothing restarts it.
    fn drop(&mut self) {
        self.stop();
    }
}

impl BuilderClient {
    /// The fork's `pid`: the running builder's pid, `None` while it restarts or after `stop`.
    pub fn pid(&self) -> Option<u32> {
        self.shared.lock().child.as_ref().map(|child| child.pid)
    }
}
