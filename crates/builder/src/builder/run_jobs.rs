use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::catch_job_panic::catch_job_panic;
use super::catch_up_layers_after::catch_up_layers_after;
use super::catch_up_layers_owed::catch_up_layers_owed;
use super::finish_job::finish_job;
use super::finish_route::finish_route;
use super::hold_key::HoldKey;
use super::job_clock::JobClock;
use super::job_deadline::job_deadline;
use super::push_queue_places::push_queue_places;
use super::record_deadline_failure::record_deadline_failure;
use super::run_job::run_job;
use super::service_shared::ServiceShared;
use super::job_gate_wait::job_gate_wait;
use super::service_state::ServiceState;
use super::wait_for_jobs::wait_for_jobs;
use super::JobEvent;
use super::settled_chain::settled_chain;
use crate::registry::{project_layer_of, ProjectKind};
use crate::{JobKind, QueuedJob, Runner};

fn catch_up_chain(state_dir: &Path, job: &QueuedJob) -> Option<String> {
    let layer = project_layer_of(state_dir, Path::new(&job.root))?;
    if layer.kind != ProjectKind::Overlay {
        return None;
    }
    settled_chain(state_dir, Path::new(&layer.base), job.folder.as_deref())
}

fn overlay_stop<'a>(shared: &ServiceShared, job: &QueuedJob, stopped: Option<&'a str>) -> Option<&'a str> {
    stopped.filter(|_| {
        project_layer_of(&shared.options.state_dir, Path::new(&job.root))
            .is_some_and(|layer| layer.kind == ProjectKind::Overlay)
    })
}

fn still_needed(state: &ServiceState, runner: &Runner) -> bool {
    state.queue.has_runner(runner) || state.holds.iter().any(|(key, hold)| {
        !hold.closed && key.root == runner.root && key.folder == runner.folder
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
        let cancel = Arc::new(AtomicBool::new(false));
        state.cancellations.insert(job.id.clone(), cancel.clone());
        state.job_clocks.insert(job.id.clone(), JobClock {
            kind: job.kind,
            root: job.root.clone(),
            started_ms: shared.options.clock.now_ms(),
            deadline: job_deadline(job.kind, &shared.options.timing),
            ended: false,
            stopped_ms: None,
            stop: None,
        });
        if matches!(job.kind, JobKind::Seed | JobKind::ColdBuild) {
            state.layer_failures.remove(&HoldKey { root: job.root.clone(), folder: job.folder.clone() });
        }
        drop(state);
        push_queue_places(&shared);
        shared.job_line(&JobEvent::Start { kind: job.kind, root: job.root.clone() });
        job_gate_wait(&shared, &cancel);
        let catch_up_over = (job.kind == JobKind::CatchUp).then(|| catch_up_chain(&shared.options.state_dir, &job));
        let outcome = catch_job_panic(&job, || {
            if cancel.load(Ordering::Acquire) { Ok(None) } else { run_job(&shared, &job) }
        });
        let stopped = shared.lock().job_clocks.remove(&job.id).and_then(|clock| clock.stop);
        let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
        let error = if stopped.is_some() {
            stopped.clone()
        } else {
            outcome.as_ref().err().and_then(|error| {
                (!shared.lock().base_moving.contains(&key)).then(|| error.message().to_string())
            })
        };
        shared.job_line(&JobEvent::End { kind: job.kind, root: job.root.clone(), error });
        let stop = overlay_stop(&shared, &job, stopped.as_deref());
        state = shared.lock();
        let owed = catch_up_layers_owed(
            &finish_route(stopped.is_some(), state.base_moving.contains(&key), job.kind),
            outcome.is_ok(),
        );
        if let (Some(chain), Some(hold)) = (catch_up_over, state.holds.get_mut(&key)) {
            hold.catch_up_over = chain;
        }
        let mut notes = finish_job(&mut state, &job, outcome, stopped.as_deref());
        notes.extend(stop.and_then(|text| record_deadline_failure(&mut state, &job, text)));
        if owed {
            drop(state);
            catch_up_layers_after(&shared, &job);
            state = shared.lock();
        }
        shared.notify();
        if !notes.is_empty() {
            drop(state);
            notes.iter().for_each(|line| shared.log(line));
            state = shared.lock();
        }
    }
}
