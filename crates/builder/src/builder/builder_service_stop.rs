use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::builder_service_start::DISPATCHER;
use super::cut_short_faults::cut_short_faults;
use super::hold_key::HoldKey;
use super::join_runners::join_runners;
use super::release_hold::release_hold;
#[cfg(any(test, feature = "test-support"))]
use super::stop_grace_record::record_stop_grace;
use super::stop_watch::stop_watch;
use super::BuilderService;

pub(super) const HOLD_TEARDOWN: Duration = Duration::from_secs(2);

impl BuilderService {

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
        for kill in state.workers.values() {
            kill();
        }
        let teardown_deadline = Instant::now() + HOLD_TEARDOWN;
        let running = state.queue.state().running;
        cut_short_faults(&running, &state.job_clocks, self.shared.options.clock.now_ms(), &*self.shared.options.fault_log);
        let busy: Vec<HoldKey> = running
            .into_iter()
            .flat_map(|job| {
                std::iter::once(job.root).chain(job.also_roots)
                    .map(move |root| HoldKey { root, folder: job.folder.clone() })
            })
            .collect();
        let keys: Vec<HoldKey> = state.holds.keys().filter(|key| !busy.contains(key)).cloned().collect();

        let watches: Vec<_> = state.holds.values_mut().filter_map(|hold| {
            drop(hold.lineage.take());
            hold.watch.take()
        }).collect();
        let runner_done = state.runner_done;
        let runner_threads = std::mem::take(&mut state.runner_threads);
        drop(state);
        let threads = std::mem::take(&mut *self.threads.lock().unwrap_or_else(|e| e.into_inner()));
        let shared = self.shared.clone();
        let (finished, done) = mpsc::channel();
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

            if runner_done {
                join_runners(&shared, runner_threads);
            }
            let joined = threads
                .into_iter()
                .filter(|handle| runner_done || handle.thread().name() != Some(DISPATCHER))
                .map(|handle| {
                    let _ = handle.join();
                })
                .count();
            let _ = finished.send(());
            #[cfg(any(test, feature = "test-support"))]
            {
                shared.lock().teardown_done = true;
                shared.notify();
            }
            joined
        });
        *self.teardown.lock().unwrap_or_else(|e| e.into_inner()) = Some(teardown);
        let teardown_wait = teardown_deadline.saturating_duration_since(Instant::now());
        #[cfg(any(test, feature = "test-support"))]
        record_stop_grace(grace, teardown_wait);
        let _ = done.recv_timeout(teardown_wait);
        teardown_deadline
    }
}
