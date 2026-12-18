use std::sync::Arc;
use std::thread;

use super::push_queue_places::push_queue_places;
use super::run_jobs::run_jobs;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::wait_for_jobs::wait_for_jobs;

pub(super) fn dispatch_runners(shared: Arc<ServiceShared>) {
    let mut state = shared.lock();
    while !state.stopping {
        let pending = state.queue.unclassified();
        let classified_batch = !pending.is_empty();
        if classified_batch {
            drop(state);
            let classified = crate::queue::classify_jobs(&shared.options.state_dir, pending);
            state = shared.lock();
            if state.stopping {
                break;
            }
            state.queue.record_runners(classified);
            shared.notify();
        }
        let ServiceState { queue, live_runners, .. } = &mut *state;
        for runner in queue.pending_runners(live_runners) {
            let worker = shared.clone();
            let key = runner.clone();
            let name = format!("tessera-builder-{:?}-{:?}", runner.lane, runner.repo);
            match thread::Builder::new().name(name).spawn(move || run_jobs(worker, key)) {
                Ok(handle) => {
                    state.runner_threads.retain(|thread| !thread.is_finished());
                    state.runner_threads.push(handle);
                    state.live_runners.insert(runner);
                    state.runners_left += 1;
                }
                Err(error) => {
                    drop(state);
                    shared.log(&format!("could not start builder runner: {error}"));
                    state = shared.lock();
                    break;
                }
            }
        }
        if classified_batch {
            drop(state);
            push_queue_places(&shared);
            state = shared.lock();
        } else if !state.stopping {
            state = wait_for_jobs(&shared, state);
        }
    }
    state.runners_left -= 1;
    state.runner_done = state.runners_left == 0;
    shared.notify();
}
