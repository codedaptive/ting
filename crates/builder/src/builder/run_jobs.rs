use std::sync::Arc;
use std::time::Duration;

use super::catch_job_panic::catch_job_panic;
use super::finish_job::finish_job;
use super::push_queue_places::push_queue_places;
use super::run_job::run_job;
use super::service_shared::ServiceShared;
use super::JobEvent;
use crate::Runner;

const IDLE_RECHECK: Duration = Duration::from_secs(1);

pub(super) fn run_jobs(shared: Arc<ServiceShared>, runner: Runner) {
    let mut state = shared.lock();
    while !state.stopping {
        let Some(job) = state.queue.lease(runner) else {
            let now = shared.options.clock.now_ms();
            let wait = state
                .queue
                .ready_at()
                .filter(|&at| at > now)
                .map_or(IDLE_RECHECK, |at| Duration::from_millis(at - now));
            state = shared.wait(state, wait);
            continue;
        };
        drop(state);
        push_queue_places(&shared);
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        let outcome = catch_job_panic(&job, || run_job(&shared, &job));
        let error = outcome.as_ref().err().map(|e| e.message().to_string());
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        state = shared.lock();
        let notes = finish_job(&mut state, &job, outcome);
        shared.notify();
        if !notes.is_empty() {
            drop(state);
            notes.iter().for_each(|line| shared.log(line));
            state = shared.lock();
        }
    }
    state.runners_left -= 1;
    state.runner_done = state.runners_left == 0;
    shared.notify();
}
