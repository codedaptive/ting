use crate::service::BuilderService;
#[cfg(feature = "test-support")]
use crate::teardown::record_stop_grace;
use builder_holds::{release_hold, stop_watch, HoldKey};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// The hold teardown's one bound (4fdda779 service.ts:201-202), shared with the process's reply drain.
pub(crate) const HOLD_TEARDOWN: Duration = Duration::from_secs(2);

impl BuilderService {
    /// Stops leasing and wakes every waiter at once, then gives the running job `grace` to finish. Queued jobs
    /// stay in the queue file for the next builder, but their waiters fail with the stopping error.
    ///
    /// Watchers stop, non-busy holds release, and threads join off-thread under one two-second bound. A teardown
    /// that times out continues in the background, as the fork's Promise.race does (4fdda779 service.ts:197-206).
    /// The busy holds are the running job's root and the roots in its `also_roots` (a seed's source, whose index it
    /// reads), in the job's folder: each is left held, retaining any writer.pid it owns, and logged; a cold build releases its own
    /// rebuild.pid when it ends. The runner is not joined unless done. Returns the teardown deadline so the process
    /// can drain replies within that same window. Idempotent: a second stop, including
    /// Drop's stop after explicit stop, returns at once without logging or starting teardown.
    ///
    /// The teardown thread's handle is kept in the service before stop returns; nothing waits on it here. A test
    /// waits for the teardown's end with `await_teardown`, which joins that handle. In tests the effective stop also
    /// hands its grace and the teardown wait it gives to `record_stop_grace` (read with `take_stop_graces`); a
    /// repeated stop hands nothing.
    pub fn stop(&self, grace: Duration) -> Instant {
        let deadline = Instant::now() + grace;
        let mut state = self.shared.lock();
        if state.stopped {
            return Instant::now();
        }
        state.stopped = true;
        state.stopping = true;
        state.queue.close();
        self.shared.notify();
        while !state.runner_done && Instant::now() < deadline {
            state = self.shared.wait(state, deadline.saturating_duration_since(Instant::now()));
        }
        let teardown_deadline = Instant::now() + HOLD_TEARDOWN;
        let busy: Vec<HoldKey> = state
            .queue
            .state()
            .running
            .map(|job| {
                let roots = [vec![job.root], job.also_roots].concat();
                roots.into_iter().map(|root| HoldKey { root, folder: job.folder.clone() }).collect()
            })
            .unwrap_or_default();
        let keys: Vec<HoldKey> = state.holds.keys().filter(|key| !busy.contains(key)).cloned().collect();
        // Take the busy roots' watchers too, so the surviving job cannot keep a watch alive after stop.
        let watches: Vec<_> = state.holds.values_mut().filter_map(|hold| hold.watch.take()).collect();
        let runner_done = state.runner_done;
        drop(state);
        let threads = std::mem::take(&mut *self.threads.lock().unwrap_or_else(|e| e.into_inner()));
        let shared = self.shared.clone();
        let (finished, done) = mpsc::channel();
        #[cfg(feature = "test-support")]
        let teardown_done = self.teardown_done.clone();
        let teardown = std::thread::spawn(move || {
            for key in busy {
                shared.log(&format!("{} is left held: its job is still running", key.root));
            }
            for watch in watches {
                stop_watch(&shared, watch);
            }
            for key in keys {
                release_hold(&shared, &key, true);
            }
            // The runner is first; a job beyond grace finishes on its own, so its thread is not joined.
            let joined = threads
                .into_iter()
                .enumerate()
                .filter(|(index, _)| *index > 0 || runner_done)
                .map(|(_, handle)| {
                    let _ = handle.join();
                })
                .count();
            let _ = finished.send(());
            #[cfg(feature = "test-support")]
            {
                let _state = shared.lock();
                let _ = teardown_done.set(());
                shared.notify();
            }
            joined
        });
        *self.teardown.lock().unwrap_or_else(|e| e.into_inner()) = Some(teardown);
        let teardown_wait = teardown_deadline.saturating_duration_since(Instant::now());
        #[cfg(feature = "test-support")]
        record_stop_grace(grace, teardown_wait);
        let _ = done.recv_timeout(teardown_wait);
        teardown_deadline
    }
}
