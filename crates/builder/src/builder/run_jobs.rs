use std::sync::Arc;
use std::time::Duration;

use super::admits_another_cold_build::admits_another_cold_build;
use super::catch_job_panic::catch_job_panic;
use super::finish_job::finish_job;
use super::push_queue_places::push_queue_places;
use super::run_job::run_job;
use super::sample_peak::sample_peak;
use super::service_state::ServiceState;
use super::service_shared::ServiceShared;
use super::JobEvent;
use crate::{QueuedJob, Runner};

const PEAK_SAMPLE: Duration = Duration::from_millis(250);
const IDLE_RECHECK: Duration = Duration::from_secs(1);

fn measurement_generation(state: &mut ServiceState, runner: Runner, job: &QueuedJob) -> Option<u64> {
    if !job.kind.is_cold() {
        return None;
    }
    state.cold_starts += 1;
    if runner != Runner::Main {
        return None;
    }
    let running = state.queue.state().running;
    running.iter().all(|other| other.id == job.id || !other.kind.is_cold()).then_some(state.cold_starts)
}

pub(super) fn run_jobs(shared: Arc<ServiceShared>, runner: Runner) {
    let machine = shared.options.machine.clone();
    let mut state = shared.lock();
    while !state.stopping {
        let peak = state.peak;
        let Some(job) = state.queue.lease_beside(runner, |running| {
            admits_another_cold_build(running, machine.cores(), machine.available_memory(), peak)
        }) else {
            let now = shared.options.clock.now_ms();
            let wait = state
                .queue
                .ready_at()
                .filter(|&at| at > now)
                .map_or(IDLE_RECHECK, |at| Duration::from_millis(at - now));
            state = shared.wait(state, wait);
            continue;
        };
        let generation = measurement_generation(&mut state, runner, &job);
        drop(state);
        push_queue_places(&shared);
        let baseline = generation.map(|generation| (generation, machine.resident_memory()));
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        let run = || catch_job_panic(&job, || run_job(&shared, &job));
        let (outcome, measurement) = match baseline {
            Some((generation, start)) => {
                let (outcome, highest) = sample_peak(&*machine, PEAK_SAMPLE, run);
                (outcome, Some((generation, highest.saturating_sub(start))))
            }
            None => (run(), None),
        };
        let error = outcome.as_ref().err().map(|e| e.message().to_string());
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        state = shared.lock();
        if let Some((_, delta)) = measurement.filter(|(generation, _)| *generation == state.cold_starts) {
            state.peak = Some(state.peak.unwrap_or(0).max(delta));
        }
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
