use std::sync::{Arc, Mutex};

use super::poll_holds::poll_holds;
use super::run_jobs::run_jobs;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{BuilderService, BuilderServiceOptions};
use crate::{BuilderQueue, Runner};
use crate::BuilderQueueError;

impl BuilderService {

    pub fn start(options: BuilderServiceOptions) -> Result<BuilderService, BuilderQueueError> {
        let queue = BuilderQueue::open(&options.state_dir, options.clock.clone())?;
        let main_threads = options.machine.cores().max(1);
        let mut state = ServiceState::new(queue);
        state.runners_left = main_threads + 1;
        let shared = Arc::new(ServiceShared::new(options, state));
        let spawn = |name: &str, body: fn(Arc<ServiceShared>)| {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || body(shared))
                .map_err(|e| BuilderQueueError::Kit(format!("could not start the builder's {name} thread: {e}")))
        };
        let mut threads = Vec::new();
        type Worker = fn(Arc<ServiceShared>);
        let mut workers: Vec<(String, Worker)> = vec![("tessera-builder-poll".into(), poll_holds)];
        for i in 0..main_threads {
            workers.push((format!("tessera-builder-jobs-{i}"), |shared| run_jobs(shared, Runner::Main)));
        }
        workers.push(("tessera-builder-sync".into(), |shared| run_jobs(shared, Runner::Second)));
        for (name, body) in workers {
            match spawn(&name, body) {
                Ok(thread) => threads.push(thread),
                Err(error) => {
                    shared.lock().stopping = true;
                    shared.notify();
                    for thread in threads {
                        let _ = thread.join();
                    }
                    return Err(error);
                }
            }
        }
        Ok(BuilderService {
            shared,
            threads: Mutex::new(threads),
            teardown: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            teardown_joined: std::sync::OnceLock::new(),
        })
    }
}
