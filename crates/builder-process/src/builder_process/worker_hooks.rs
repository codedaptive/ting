#[cfg(any(test, feature = "test-support"))]
use ::builder::{WorkerJob, WorkerReservations};
#[cfg(any(test, feature = "test-support"))]
use std::sync::Arc;

#[derive(Default)]
pub struct WorkerHooks {
    #[cfg(any(test, feature = "test-support"))]
    pub before_job: Option<Arc<dyn Fn(&WorkerJob, &dyn WorkerReservations) + Send + Sync>>,
}
