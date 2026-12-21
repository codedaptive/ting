use std::process::Child;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::build_failure::BuildFailure;
use super::drive_worker::drive_worker;
use super::service_shared::ServiceShared;
use super::spawn_worker::spawn_worker;
use super::{WorkerCommand, WorkerJob, WorkerOutcome};
use ::index::{IndexProgress, IndexResult};

struct Worker<'a> {
    child: Arc<Mutex<Child>>,
    shared: &'a ServiceShared,
    id: &'a str,
    completed: bool,
}

impl Drop for Worker<'_> {
    fn drop(&mut self) {
        loop {
            let mut child = self.child.lock().unwrap_or_else(|e| e.into_inner());
            if !self.completed {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => {
                    drop(child);
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => self.completed = false,
            }
        }
        self.shared.lock().workers.remove(self.id);
    }
}

pub(super) fn run_in_worker(
    shared: &ServiceShared,
    command: &WorkerCommand,
    job: WorkerJob,
    report: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, BuildFailure> {
    let WorkerJob::ColdBuild { id, root, .. } = &job;
    let missing = format!("the worker for the cold build of {} ended without an outcome", root.display());
    let id = id.clone();
    let (child, input, lines) = spawn_worker(command).map_err(|error| BuildFailure {
        message: format!("could not start the cold build worker: {error}"),
        warnings: vec![],
    })?;
    let child = Arc::new(Mutex::new(child));
    let mut worker = Worker { child: child.clone(), shared, id: &id, completed: false };
    let mut input = input;
    let mut state = shared.lock();
    let outcome = if state.stopped || state.job_clocks.get(&id).is_some_and(|clock| clock.ended) {
        drop(state);
        None
    } else {
        state.workers.insert(id.clone(), Box::new(move || {
            let _ = child.lock().unwrap_or_else(|e| e.into_inner()).kill();
        }));
        drop(state);
        drive_worker(job, lines, &mut input, &*shared.options.reservations, report, cancel)
    };
    drop(input);
    worker.completed = outcome.is_some();
    drop(worker);
    match outcome {
        Some(WorkerOutcome::Built { result }) => Ok(result.into()),
        Some(WorkerOutcome::Failed { message, warnings }) => Err(BuildFailure { message, warnings }),
        None => Err(BuildFailure {
            message: shared.lock().job_clocks.get(&id).and_then(|clock| clock.stop.clone()).unwrap_or(missing),
            warnings: vec![],
        }),
    }
}
