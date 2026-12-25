use std::sync::{Arc, Mutex};

use super::poll_holds::poll_holds;
use super::dispatch_runners::dispatch_runners;
use super::queue_layer_builds_at_start::queue_layer_builds_at_start;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{BuilderService, BuilderServiceOptions};
use crate::{BuilderQueue, BuilderQueueError};
use ::store::registry::Registry;

pub(super) const DISPATCHER: &str = "tessera-builder-jobs";

impl BuilderService {

    pub fn start(options: BuilderServiceOptions) -> Result<BuilderService, BuilderQueueError> {
        let mut queue = BuilderQueue::open(&options.state_dir, options.clock.clone())?;
        let now = i64::try_from(options.clock.now_ms()).unwrap_or(i64::MAX);
        let registry = Registry::open_rebuilding(&options.state_dir, now)
            .map_err(|error| BuilderQueueError::Kit(format!("could not open the graph registry: {error}")))?;
        queue.set_layer_jobs(crate::queue::layer_jobs_from_env(options.env.as_ref()));
        for fault in queue.take_orphans() {
            options.fault_log.record(&fault);
        }
        let shared = Arc::new(ServiceShared::new(options, ServiceState::new(queue), registry));
        let spawn = |name: &str, body: fn(Arc<ServiceShared>)| {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || body(shared))
                .map_err(|e| BuilderQueueError::Kit(format!("could not start the builder's {name} thread: {e}")))
        };
        let mut threads = Vec::new();
        type Worker = fn(Arc<ServiceShared>);
        let workers: [(&str, Worker); 3] = [
            (DISPATCHER, dispatch_runners),
            ("tessera-builder-poll", poll_holds),
            ("tessera-builder-layers", |shared| queue_layer_builds_at_start(&shared)),
        ];
        for (name, body) in workers {
            match spawn(name, body) {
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
