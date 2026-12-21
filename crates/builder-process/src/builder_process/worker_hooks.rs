use ::builder::{WorkerJob, WorkerReservations};
use std::sync::Arc;

#[derive(Default)]
pub struct WorkerHooks {
    pub before_job: Option<Arc<dyn Fn(&WorkerJob, &dyn WorkerReservations) + Send + Sync>>,
}
