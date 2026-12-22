use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::catch_job_panic::catch_job_panic;
use super::catch_up_layers_after::catch_up_layers_after;
use super::catch_up_layers_owed::catch_up_layers_owed;
use super::catch_up_pin::catch_up_pin;
use super::drop_gone_job::drop_gone_job;
use super::drop_gone_roots::drop_gone_roots;
use super::finish_job::finish_job;
use super::finish_route::finish_route;
use super::hold_key::HoldKey;
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use super::push_queue_places::push_queue_places;
use super::run_job::run_job;
use super::service_shared::ServiceShared;
use super::job_gate_wait::job_gate_wait;
use super::service_state::ServiceState;
use super::wait_for_jobs::wait_for_jobs;
use super::JobEvent;
use crate::{JobKind, Runner};

fn still_needed(state: &ServiceState, runner: &Runner) -> bool {
    state.queue.has_runner(runner) || state.holds.iter().any(|(key, hold)| {
        !hold.closed && state.queue.repo_of(&key.root) == Some(runner.repo.as_str())
    })
}

struct RunnerExit<'a> {
    shared: &'a ServiceShared,
    runner: &'a Runner,
}

impl Drop for RunnerExit<'_> {
    fn drop(&mut self) {
        let mut state = self.shared.lock();
        state.live_runners.remove(self.runner);
        state.runners_left -= 1;
        state.runner_done = state.runners_left == 0;
        self.shared.notify();
    }
}

pub(super) fn run_jobs(shared: Arc<ServiceShared>, runner: Runner) {
    let _exit = RunnerExit { shared: &shared, runner: &runner };
    let mut state = shared.lock();
    while !state.stopping {
        state = drop_gone_roots(&shared, state);
        let (checked, blocked) = super::wait_for_bases::wait_for_bases(&shared, state, &runner);
        state = checked;
        let Some(blocked) = blocked else { continue };
        let Some(job) = state.queue.lease_checked(&runner, &blocked) else {
            if !still_needed(&state, &runner) {
                break;
            }
            state = wait_for_jobs(&shared, state);
            continue;
        };
        let (checked, dropped) = drop_gone_job(&shared, state, &job);
        state = checked;
        if dropped {
            continue;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        state.cancellations.insert(job.id.clone(), cancel.clone());
        state.job_clocks.insert(job.id.clone(), JobClock {
            kind: job.kind,
            root: job.root.clone(),
            started_ms: shared.options.clock.now_ms(),
            deadline: job_deadline(job.kind, &shared.options.timing),
            stopped_ms: None,
            stop: None,
        });
        drop(state);
        push_queue_places(&shared);
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        job_gate_wait(&shared, &cancel);
        let catch_up_over = (job.kind == JobKind::CatchUp).then(|| catch_up_pin(&shared.options.state_dir, &job));
        let outcome = catch_job_panic(&job, || {
            if cancel.load(Ordering::Acquire) { Ok(None) } else { run_job(&shared, &job) }
        });
        let stopped = shared.lock().job_clocks.remove(&job.id).and_then(|clock| clock.stop);
        let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
        let error = if stopped.is_some() {
            stopped.clone()
        } else if cancel.load(Ordering::Acquire) {
            Some("cancelled by overlay registration".to_string())
        } else {
            outcome.as_ref().err().and_then(|error| {
                (!shared.lock().base_moving.contains(&key)).then(|| error.message().to_string())
            })
        };
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        state = shared.lock();
        let owed = catch_up_layers_owed(
            &finish_route(stopped.is_some(), state.cancelled(&job.id), state.base_moving.contains(&key), job.kind),
            outcome.is_ok(),
        );
        if let (Some(pin), Some(hold)) = (catch_up_over, state.holds.get_mut(&key)) {
            hold.catch_up_over = pin;
        }
        let mut notes = finish_job(&mut state, &job, outcome, stopped.as_deref());
        notes.extend(super::queue_follow_up_sync::queue_follow_up_sync(&mut state, &job));
        if owed {
            drop(state);
            catch_up_layers_after(&shared, &job);
            state = shared.lock();
        }
        if stopped.is_none() && cancel.load(Ordering::Acquire) {
            state.dropping.insert(key.clone());
            drop(state);
            super::discard_cancelled::discard_cancelled(&shared, &key);
            state = shared.lock();
            state.dropping.remove(&key);
        }
        shared.notify();
        if !notes.is_empty() {
            drop(state);
            notes.iter().for_each(|line| shared.log(line));
            state = shared.lock();
        }
    }
    drop(drop_gone_roots(&shared, state));
}
